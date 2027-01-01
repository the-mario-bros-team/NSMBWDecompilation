//! E1 IPC request submission, vector preparation and reply vectors.
//! Device calls, interrupt changes and cache maintenance return to dispatch.

use super::{compare, store, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

pub(super) mod queue;
pub(super) mod records;
use records::{Request, Vector};
mod submit;
#[cfg(test)]
mod validation;
mod vectors;

const FLUSH: u32 = 0x801a_c470;
const TABLE: u32 = 0x8022_44d0;
const INIT: u32 = 0x8022_44e8;
const FETCH: u32 = 0x8022_44f4;
const ADJUST: u32 = 0x8022_4504;
const NULL: u32 = 0x8022_450c;
const UPDATE: u32 = 0x8022_4510;
const ADVANCE: u32 = 0x8022_452c;
const CHECK: u32 = 0x8022_4534;
const DONE: u32 = 0x8022_4548;
const INVALIDATE: u32 = 0x801a_c440;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (TABLE, 6) => (0x507c_3d49_773c_965d, table),
        (INIT, 3) => (0x5a76_3c9a_8b8f_f841, init),
        (FETCH, 4) => (0x8b04_ff8d_9ff2_9625, fetch),
        (ADJUST, 2) => (0x98b2_c182_9245_7878, adjust),
        (NULL, 8) => (0x8cba_e1cd_5715_067c, update::<true>),
        (UPDATE, 7) => (0xab78_39ff_106b_1094, update::<false>),
        (ADVANCE, 7) => (0x24af_00a5_eb3a_54c4, bound::<true>),
        (CHECK, 5) => (0xac50_4a5e_bef8_ac24, bound::<false>),
        _ => return submit::select(pc, words).or_else(|| vectors::select(pc, words)),
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn call(cpu: &mut Cpu, target: u32, link: u32) -> Option<u32> {
    cpu.lr = link;
    cpu.calls += 1;
    Some(target)
}

fn begin_frame(cpu: &mut Cpu, mem: &mut Mem) -> Option<()> {
    let sp = cpu.gpr[1].wrapping_sub(32);
    mem.ram(sp, 40)?;
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(sp + 36, cpu.lr).unwrap();
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = sp;
    Some(())
}

fn end_frame(cpu: &mut Cpu, mem: &Mem) -> Option<u32> {
    let lr = word(mem, cpu.gpr[1].wrapping_add(36))?;
    cpu.gpr[0] = lr;
    cpu.gpr[1] = cpu.gpr[1].wrapping_add(32);
    cpu.lr = lr;
    Some(lr & !3)
}

struct VectorCounts {
    inputs: u32,
    total: u32,
}

impl VectorCounts {
    fn load(mem: &Mem, request: u32) -> Option<Self> {
        let inputs = Request::arg(mem, request, 1)?;
        let outputs = Request::arg(mem, request, 2)?;
        Some(Self {
            inputs,
            total: inputs.wrapping_add(outputs),
        })
    }
}

fn table(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let request = cpu.gpr[31];
    let counts = VectorCounts::load(mem, request)?;
    store(mem, request.wrapping_add(24), cpu.gpr[3])?;
    cpu.gpr[0] = counts.total;
    cpu.gpr[4] = counts.total << 3;
    cpu.lr = INIT;
    cpu.calls += 1;
    Some(INVALIDATE)
}

fn init(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[28] = 0;
    cpu.gpr[29] = 0;
    Some(CHECK)
}

fn bound<const STEP: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let counts = VectorCounts::load(mem, cpu.gpr[31])?;
    if STEP {
        cpu.gpr[28] = cpu.gpr[28].wrapping_add(1);
        cpu.gpr[29] = cpu.gpr[29].wrapping_add(8);
    }
    cpu.gpr[0] = counts.total;
    cpu.gpr[3] = counts.inputs;
    let order = cpu.gpr[28].cmp(&counts.total);
    compare(cpu, order);
    Some(if order.is_lt() { FETCH } else { DONE })
}

fn fetch(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let entries = Request::arg(mem, cpu.gpr[31], 3)?;
    let value = Vector::address(mem, entries.wrapping_add(cpu.gpr[29]))?;
    cpu.gpr[3] = value;
    compare(cpu, (value as i32).cmp(&0));
    Some(if value == 0 { NULL } else { ADJUST })
}

fn adjust(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = cpu.gpr[3].wrapping_sub(0x8000_0000);
    Some(UPDATE)
}

fn update<const CLEAR: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let field = cpu.gpr[31].wrapping_add(24);
    let offset = cpu.gpr[29];
    let value = if CLEAR { 0 } else { cpu.gpr[0] };
    let mut bytes = Request::arg(mem, cpu.gpr[31], 3)?.to_be_bytes();
    let dst = u32::from_be_bytes(bytes).wrapping_add(offset);
    // The adjusted pointer is stored before the table base is reloaded.
    // Preview overlapping bytes to validate the new entry before writing.
    let read = mem.ram(field, 4)?.as_ptr().addr();
    let write = mem.ram(dst, 4)?.as_ptr().addr();
    if read.abs_diff(write) < 4 {
        let first = read.max(write);
        let end = read.min(write) + 4;
        bytes[first - read..end - read]
            .copy_from_slice(&value.to_be_bytes()[first - write..end - write]);
    }
    let entry = u32::from_be_bytes(bytes).wrapping_add(offset);
    mem.ram(entry, 8)?;
    mem.write_u32(dst, value).unwrap();
    cpu.gpr[0] = value;
    let vector = Vector::observe(mem, entry).unwrap();
    cpu.gpr[3] = vector.address;
    cpu.gpr[4] = vector.length;
    cpu.lr = ADVANCE;
    cpu.calls += 1;
    Some(INVALIDATE)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_SO};

    const REQUEST: u32 = 0x8000_3030;
    const FIELD: u32 = REQUEST + 24;
    const VECTORS: u32 = 0x9000_4ffd;

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for addr in [REQUEST, VECTORS] {
            mem.mark_code(addr, 64).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr.fill(0x7155_1123);
        cpu.gpr[29] = 0;
        cpu.gpr[31] = REQUEST;
        cpu.lr = 0x8123_4567;
        cpu.cr = 0xabcd_ef01;
        cpu.calls = 7;
        cpu.cycles = 98;
        cpu
    }

    #[test]
    fn rechecks_unsigned_bounds_after_each_cache_call() {
        let mut cpu = registers(TABLE);
        let mut mem = memory();
        cpu.gpr[3] = VECTORS;
        mem.write_u32(REQUEST + 16, u32::MAX).unwrap();
        mem.write_u32(REQUEST + 20, 3).unwrap();
        mem.write_u32(VECTORS, 0x2345).unwrap();
        mem.write_u32(VECTORS + 4, 9).unwrap();
        assert_eq!(table(&mut cpu, &mut mem), Some(INVALIDATE));
        assert_eq!((cpu.lr, cpu.gpr[4]), (INIT, 16));
        assert_eq!(init(&mut cpu, &mut mem), Some(CHECK));
        assert_eq!(bound::<false>(&mut cpu, &mut mem), Some(FETCH));
        assert_eq!(fetch(&mut cpu, &mut mem), Some(ADJUST));
        assert_eq!(adjust(&mut cpu, &mut mem), Some(UPDATE));
        let epoch = mem.code_epoch();
        assert_eq!(update::<false>(&mut cpu, &mut mem), Some(INVALIDATE));
        assert_eq!(mem.code_epoch(), epoch + 2);
        assert_eq!((cpu.lr, cpu.calls), (ADVANCE, 9));
        assert_eq!((cpu.gpr[3], cpu.gpr[4]), (0x8000_2345, 9));
        mem.write_u32(REQUEST + 20, 2).unwrap();
        assert_eq!(bound::<true>(&mut cpu, &mut mem), Some(DONE));
        assert_eq!((cpu.gpr[28], cpu.gpr[29]), (1, 8));
    }

    #[test]
    fn redirected_entry_uses_the_new_address_and_checks_both_words() {
        let mut mem = memory();
        let mut cpu = registers(UPDATE);
        mem.write_u32(FIELD, FIELD | 0x4000_0000).unwrap();
        for addr in [0xcc00_0000, 0x817f_fffc] {
            cpu.gpr[0] = addr;
            decline(update::<false>, &mut cpu, &mut mem);
        }
        cpu.gpr[0] = VECTORS;
        mem.write_u32(VECTORS, 23).unwrap();
        mem.write_u32(VECTORS + 4, 14).unwrap();
        assert_eq!(update::<false>(&mut cpu, &mut mem), Some(INVALIDATE));
        assert_eq!(word(&mem, FIELD), Some(VECTORS));
        assert_eq!((cpu.gpr[3], cpu.gpr[4]), (23, 14));
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| cpu.step(m));
        let values = [0, 1, 7, 8, 0x7fff_ffff, 0x8000_0000, 0xffff_fff8, u32::MAX];
        for i in 0..64 {
            let mut cpu = registers(pc);
            let (a, b) = (values[i / 8], values[i % 8]);
            cpu.gpr[28] = a;
            cpu.gpr[29] = b;
            cpu.gpr[3] = a;
            cpu.gpr[0] = b;
            cpu.xer = if i % 2 == 0 { XER_SO } else { 0 };
            let mut entries = VECTORS.wrapping_sub(b);
            if pc == UPDATE && i % 3 == 0 {
                entries = (FIELD | 0x4000_0000).wrapping_sub(b);
                cpu.gpr[0] = VECTORS.wrapping_sub(b);
            }
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(REQUEST + 16, a).unwrap();
                m.write_u32(REQUEST + 20, b).unwrap();
                m.write_u32(FIELD, entries).unwrap();
                m.write_u32(VECTORS, a).unwrap();
                m.write_u32(VECTORS + 4, b).unwrap();
                m.clear_dirty();
            }
            let mut expected = cpu.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut cpu, mem), Some(expected.pc));
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&cpu, &expected, mem, oracle);
        }
        if !matches!(pc, NULL | UPDATE | ADVANCE | CHECK) {
            return;
        }
        let mut cpu = registers(pc);
        if matches!(pc, ADVANCE | CHECK) {
            cpu.gpr[31] = 0x8180_0000 - 20;
        }
        for m in [&mut *mem, &mut *oracle] {
            m.write_u32(FIELD, 0x817f_fffc).unwrap();
            m.clear_dirty();
        }
        let mut expected = cpu.clone();
        let error = step(&mut expected, oracle);
        assert!(matches!(error, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == error);
        check(&cpu, &expected, mem, oracle);
    }

    #[test]
    fn partial_mirror_store_redirects_the_length_read() {
        let mut cpu = registers(UPDATE);
        let mut mem = memory();
        // The destination starts one byte into the block's own pointer.
        // Its high byte survives, while the low three come from the write.
        mem.write_u32(FIELD, (FIELD | 0x4000_0000) + 1).unwrap();
        mem.write_u32(0x8000_4ffd, 77).unwrap();
        mem.write_u32(0x8000_5001, 55).unwrap();
        cpu.gpr[0] = 0x004f_fd17;
        assert_eq!(update::<false>(&mut cpu, &mut mem), Some(INVALIDATE));
        assert_eq!(word(&mem, FIELD), Some(0xc000_4ffd));
        assert_eq!((cpu.gpr[3], cpu.gpr[4]), (77, 55));
    }

    #[test]
    fn recorded_vectors_match_steps_and_reject_patches() {
        recorded(TABLE..DONE, 8, memory, select, differential);
    }
}
