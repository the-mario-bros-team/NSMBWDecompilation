//! Checked E1 controller ring transfers. The layout and signed count
//! rules follow src/audio/ax.rs::ax_rmt_get_samples. Each copy yields
//! at the original branch. Cache maintenance stays outside this module.

use super::{compare, word, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;

const ENTRY: u32 = 0x801a_2050;
const ADD_SIZE: u32 = 0x801a_206c;
const SUB_READ: u32 = 0x801a_2074;
const WRAP_COUNT: u32 = 0x801a_2080;
const CLAMP: u32 = 0x801a_2088;
const LIMIT: u32 = 0x801a_2090;
const INIT: u32 = 0x801a_2094;
const COPY: u32 = 0x801a_20b8;
const WRAP: u32 = 0x801a_20d8;
const NEXT: u32 = 0x801a_20dc;
const INVALIDATE: u32 = 0x801a_20e0;
const RETURN: u32 = 0x801a_20fc;
const DATA: u32 = 0x8037_bfe0;
const STRIDE: u32 = 0x168;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTRY, 7) => (0xc896_cbf5_4785_c0a0, enter),
        (ADD_SIZE, 5) => (0xe4eb_0062_615d_f6b4, available::<true>),
        (SUB_READ, 3) => (0xc2b0_9827_e685_02ac, available::<false>),
        (WRAP_COUNT, 4) => (0x1405_69d0_6174_187d, clamp::<true>),
        (CLAMP, 2) => (0xacb7_f7e7_2da8_a365, clamp::<false>),
        (INIT, 9) => (0x0134_37ea_df39_259c, init),
        (COPY, 8) => (0x82f6_a4ab_3eb4_7179, copy),
        (WRAP, 2) => (0xf0da_bfee_bbea_023c, wrap),
        (INVALIDATE, 7) => (0x333f_7141_81f5_a478, invalidate),
        (RETURN, 6) => (0xf5bc_5a1d_146c_bc8b, finish),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// Only addresses survive a store. Both the caller's frame and the
// output buffer can alias the metadata, even through a RAM mirror.
struct Ring {
    read: u32,
    write: u32,
    size: u32,
}

impl Ring {
    fn at(cpu: &Cpu) -> Self {
        let read = cpu.gpr[13].wrapping_sub(0x5104);
        Self {
            read,
            write: read.wrapping_add(4),
            size: read.wrapping_add(8),
        }
    }
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let write = Ring::at(cpu).write;
    let sp = cpu.gpr[1].wrapping_sub(16);
    let lr = sp.wrapping_add(20);
    let saved = sp.wrapping_add(12);
    for addr in [sp, lr, saved, write] {
        mem.ram(addr, 4)?;
    }
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(lr, cpu.lr).unwrap();
    mem.write_u32(saved, cpu.gpr[31]).unwrap();
    let cursor = word(mem, write).unwrap();
    let end = cursor.wrapping_sub(36);
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = sp;
    cpu.gpr[6] = cursor;
    cpu.gpr[31] = end;
    cpu.xer = (cpu.xer & !XER_CA) | if cursor >= 36 { XER_CA } else { 0 };
    compare(cpu, (end as i32).cmp(&0));
    Some(if (end as i32) < 0 { ADD_SIZE } else { SUB_READ })
}

fn available<const WRAPPED: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let ring = Ring::at(cpu);
    let mut end = cpu.gpr[31];
    if WRAPPED {
        end = end.wrapping_add(word(mem, ring.size)?);
    }
    let read = word(mem, ring.read)?;
    let count = end.wrapping_sub(read);
    cpu.gpr[0] = read;
    cpu.gpr[31] = count;
    compare(cpu, (count as i32).cmp(&0));
    Some(if (count as i32) < 0 {
        WRAP_COUNT
    } else {
        CLAMP
    })
}

fn clamp<const WRAPPED: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    if WRAPPED {
        let size = word(mem, Ring::at(cpu).size)?;
        cpu.gpr[0] = size;
        cpu.gpr[31] = cpu.gpr[31].wrapping_add(size);
    }
    let order = (cpu.gpr[5] as i32).cmp(&(cpu.gpr[31] as i32));
    compare(cpu, order);
    Some(if order.is_gt() { LIMIT } else { INIT })
}

fn init(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let read = word(mem, Ring::at(cpu).read)?;
    let count = cpu.gpr[5];
    let offset = cpu.gpr[3].wrapping_mul(STRIDE);
    cpu.gpr[0] = offset;
    cpu.gpr[5] = DATA.wrapping_add(offset);
    cpu.gpr[7] = read;
    cpu.gpr[31] = count;
    cpu.ctr = count;
    compare(cpu, (count as i32).cmp(&0));
    Some(if (count as i32) > 0 { COPY } else { INVALIDATE })
}

fn copy(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let offset = cpu.gpr[7] << 1;
    let src = cpu.gpr[5].wrapping_add(offset);
    let dst = cpu.gpr[4];
    let size_addr = Ring::at(cpu).size;
    let sample = u16::from_be_bytes(mem.ram(src, 2)?.try_into().ok()?);
    mem.ram(dst, 2)?;
    mem.ram(size_addr, 4)?;
    mem.write_u16(dst, sample).unwrap();
    let size = word(mem, size_addr).unwrap();
    let cursor = cpu.gpr[7].wrapping_add(1);
    cpu.gpr[0] = size;
    cpu.gpr[4] = dst.wrapping_add(2);
    cpu.gpr[6] = offset;
    cpu.gpr[7] = cursor;
    let order = (cursor as i32).cmp(&(size as i32));
    compare(cpu, order);
    Some(if order.is_lt() { NEXT } else { WRAP })
}

fn wrap(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[7] = 0;
    cpu.ctr = cpu.ctr.wrapping_sub(1);
    Some(if cpu.ctr == 0 { INVALIDATE } else { COPY })
}

fn invalidate(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let size = word(mem, Ring::at(cpu).size)?;
    let offset = cpu.gpr[3].wrapping_mul(STRIDE);
    cpu.gpr[0] = size;
    cpu.gpr[3] = DATA.wrapping_add(offset);
    cpu.gpr[4] = size << 1;
    cpu.gpr[5] = offset;
    cpu.lr = RETURN;
    cpu.calls += 1;
    Some(0x801a_c440)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let lr = word(mem, sp.wrapping_add(20))?;
    let saved = word(mem, sp.wrapping_add(12))?;
    cpu.gpr[0] = lr;
    cpu.gpr[1] = sp.wrapping_add(16);
    cpu.gpr[3] = cpu.gpr[31];
    cpu.gpr[31] = saved;
    cpu.lr = lr;
    Some(lr & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_SO};

    const META: u32 = 0x8000_3000;
    const SP: u32 = 0x9000_2001;
    const OUT: u32 = 0x8000_5fff;

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for address in [META, SP, OUT] {
            mem.mark_code(address - 32, 64).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr.fill(0xaaaa_5555);
        cpu.gpr[1] = SP;
        cpu.gpr[3] = 2;
        cpu.gpr[4] = OUT;
        cpu.gpr[5] = DATA;
        cpu.gpr[7] = 0;
        cpu.gpr[13] = META + 0x5104;
        cpu.cr = 0x7654_3210;
        cpu.xer = XER_SO | XER_CA;
        cpu.lr = 0x8123_4567;
        cpu.cycles = 87;
        cpu.calls = 11;
        cpu
    }

    #[test]
    fn frame_alias_reads_the_saved_cursor_and_restores_the_caller() {
        let mut mem = memory();
        let mut cpu = registers(ENTRY);
        cpu.gpr[1] = (META | 0x4000_0000) + 8;
        cpu.gpr[31] = 35;
        let sp = cpu.gpr[1];
        let epoch = mem.code_epoch();
        assert_eq!(enter(&mut cpu, &mut mem), Some(ADD_SIZE));
        assert_eq!(mem.code_epoch(), epoch + 3);
        assert_eq!(word(&mem, META + 4), Some(35));
        assert_eq!(cpu.gpr[31], u32::MAX);
        assert_eq!(cpu.xer, XER_SO);
        assert_eq!(cpu.cr, 0x9654_3210);
        assert_eq!(finish(&mut cpu, &mut mem), Some(0x8123_4564));
        assert_eq!((cpu.gpr[1], cpu.gpr[31], cpu.gpr[3]), (sp, 35, u32::MAX));
    }

    #[test]
    fn wrapped_transfer_observes_new_size_and_keeps_the_cache_call() {
        let mut mem = memory();
        let mut cpu = registers(COPY);
        cpu.gpr[4] = (META | 0x4000_0000) + 10;
        cpu.gpr[7] = 4;
        cpu.ctr = 1;
        mem.write_u32(META + 8, 180).unwrap();
        mem.write_u16(DATA + 8, 5).unwrap();
        let epoch = mem.code_epoch();
        assert_eq!(copy(&mut cpu, &mut mem), Some(WRAP));
        assert_eq!(mem.code_epoch(), epoch + 1);
        assert_eq!(cpu.gpr[0], 5);
        assert_eq!(cpu.cr, 0x3654_3210);
        assert_eq!(wrap(&mut cpu, &mut mem), Some(INVALIDATE));
        assert_eq!((cpu.gpr[7], cpu.ctr), (0, 0));
        assert_eq!(invalidate(&mut cpu, &mut mem), Some(0x801a_c440));
        assert_eq!((cpu.gpr[3], cpu.gpr[4]), (DATA + 2 * STRIDE, 10));
        assert_eq!((cpu.lr, cpu.calls), (RETURN, 12));
    }

    #[test]
    fn bad_metadata_and_device_buffers_decline_before_any_store() {
        let mut mem = memory();
        for addr in [0x817f_ffff, 0xcc00_0000] {
            let mut cpu = registers(ENTRY);
            cpu.gpr[13] = addr + 0x5100;
            decline(enter, &mut cpu, &mut mem);
            cpu.gpr[13] = addr + 0x50fc;
            decline(copy, &mut cpu, &mut mem);
            let mut cpu = registers(COPY);
            cpu.gpr[4] = addr;
            decline(copy, &mut cpu, &mut mem);
            cpu.gpr[4] = OUT;
            cpu.gpr[5] = addr;
            decline(copy, &mut cpu, &mut mem);
        }
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| cpu.step(m));
        let limits = [
            0,
            1,
            35,
            36,
            180,
            i32::MAX as u32,
            i32::MIN as u32,
            u32::MAX,
        ];
        for i in 0..64 {
            let mut cpu = registers(pc);
            let (a, b) = (limits[i / 8], limits[i % 8]);
            cpu.gpr[3] = a;
            cpu.gpr[7] = b;
            cpu.gpr[31] = a;
            cpu.gpr[5] = if pc == COPY {
                DATA.wrapping_sub(b << 1)
            } else {
                b
            };
            cpu.gpr[4] = [OUT, DATA | 0x4000_0000, META + 9, META + 10][i % 4];
            if i % 3 == 0 {
                cpu.gpr[1] = (META | 0x4000_0000) + 8;
            }
            cpu.ctr = b;
            cpu.xer = if i % 2 == 0 { XER_SO } else { XER_CA };
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(META, b).unwrap();
                m.write_u32(META + 4, a).unwrap();
                m.write_u32(META + 8, a).unwrap();
                m.write_u16(DATA, 0x8801).unwrap();
                m.write_u32(cpu.gpr[1] + 20, b).unwrap();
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
        let mut cpu = registers(pc);
        match pc {
            ENTRY => cpu.gpr[13] = 0x8180_5100,
            COPY => cpu.gpr[13] = 0x8180_50fc,
            RETURN => cpu.gpr[1] = 0x8180_0000 - 20,
            _ => return,
        }
        let mut expected = cpu.clone();
        oracle.clear_dirty();
        let error = step(&mut expected, oracle);
        assert!(matches!(error, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == error);
        check(&cpu, &expected, mem, oracle);
    }

    #[test]
    fn recorded_ring_blocks_match_steps_and_reject_patches() {
        recorded(ENTRY..0x801a_2120, 10, memory, select, differential);
    }
}
