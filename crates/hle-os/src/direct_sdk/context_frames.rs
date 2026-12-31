//! E1 OS context publication, save, clear and initialization.
//! Share the layout in threads.rs, but return at each decoded boundary.
//! The owner, mode and saved registers can change between blocks.

use super::{compare, fingerprint, store, word, Native};
use crate::threads::{
    self, CONTEXT_INIT_ZERO_OFFSETS, CURRENT_CONTEXT, FPU_OWNER, INSTALL_CONTEXT, PHYSICAL_CONTEXT,
    SAVED_CONTEXT_BYTES,
};
use guest_cpu::{Cpu, MSR_FP, MSR_FP_FORCE};
use guest_mem::Mem;

const OWNED: u32 = INSTALL_CONTEXT + 28;
const FOREIGN: u32 = INSTALL_CONTEXT + 56;
const GET: u32 = 0x801a_cda0;
const SAVE: u32 = 0x801a_cdb0;
const CLEAR: u32 = 0x801a_cf80;
const RELEASE: u32 = CLEAR + 28;
const INIT: u32 = 0x801a_cfb0;
const INIT_TAIL: u32 = INIT + 128;
const FIRST_FILL: usize = 22;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (INSTALL_CONTEXT, 7) => (0xd6dd_f102_fc05_dea5, publish),
        (OWNED, 7) => (0x4dc9_4de6_aaa8_3276, install::<true>),
        (FOREIGN, 8) => (0x83b0_a5cd_e039_8133, install::<false>),
        (GET, 3) => (0x5b57_ce24_3dc3_92fa, current),
        (SAVE, 32) => (0xa337_2c43_d7cb_29e1, save),
        (CLEAR, 7) => (0x0ca6_9136_e7b8_2e8c, clear),
        (RELEASE, 2) => (0xc4a2_9dbf_b958_755f, release),
        (INIT, 32) => (0x0215_7e16_f9fa_7e4f, initialize),
        (INIT_TAIL, 15) => (0x54f9_63f5_7bdd_d97c, finish_init),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

struct ContextPointers {
    current: u32,
    owner: u32,
}

impl ContextPointers {
    fn publish(mem: &mut Mem, current: u32) -> Option<Self> {
        let physical = current & 0x3fff_ffff;
        // These fixed slots are disjoint. Check all three before either store.
        mem.ram(PHYSICAL_CONTEXT, 4)?;
        mem.ram(CURRENT_CONTEXT, 8)?;
        mem.write_u32(CURRENT_CONTEXT, current).unwrap();
        mem.write_u32(PHYSICAL_CONTEXT, physical).unwrap();
        let owner = word(mem, FPU_OWNER).unwrap();
        Some(Self { current, owner })
    }
}

fn publish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pointers = ContextPointers::publish(mem, cpu.gpr[3])?;
    cpu.gpr[4] = 0x8000_0000;
    cpu.gpr[5] = pointers.owner;
    // Compare the original guest pointers, even for aliases of the same frame.
    compare(cpu, (pointers.owner as i32).cmp(&(pointers.current as i32)));
    Some(if pointers.current == pointers.owner {
        OWNED
    } else {
        FOREIGN
    })
}

fn install<const OWNER: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let slot = cpu.gpr[3].wrapping_add(0x19c);
    let saved = word(mem, slot)?;
    let live = (cpu.msr & !MSR_FP_FORCE) | 2;
    let (saved, live) = if OWNER {
        (saved | MSR_FP, live)
    } else {
        (saved & !MSR_FP, live & !MSR_FP)
    };
    store(mem, slot, saved)?;
    cpu.gpr[6] = live;
    cpu.msr = live;
    // The foreign path ends at isync. The return is a separate dispatch.
    Some(if OWNER { cpu.lr & !3 } else { FOREIGN + 32 })
}

fn current(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = word(mem, CURRENT_CONTEXT)?;
    Some(cpu.lr & !3)
}

fn save(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    mem.ram(cpu.gpr[3], SAVED_CONTEXT_BYTES)?;
    threads::write_context_save(mem, cpu, cpu.msr & !MSR_FP_FORCE);
    cpu.gpr[0] = 1;
    cpu.gpr[3] = 0;
    Some(cpu.lr & !3)
}

fn clear(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let context = cpu.gpr[3];
    let flags = context.wrapping_add(0x1a0);
    mem.ram(flags, 4)?;
    mem.ram(FPU_OWNER, 4)?;
    mem.write_u16(flags, 0).unwrap();
    mem.write_u16(flags + 2, 0).unwrap();
    let owner = word(mem, FPU_OWNER).unwrap();
    cpu.gpr[0] = owner;
    cpu.gpr[4] = 0x8000_0000;
    cpu.gpr[5] = 0;
    // Clear compares the context to the owner as unsigned pointers.
    compare(cpu, context.cmp(&owner));
    Some(if owner == context {
        RELEASE
    } else {
        cpu.lr & !3
    })
}

fn release(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[4].wrapping_add(0xd8), cpu.gpr[5])?;
    Some(cpu.lr & !3)
}

fn initialize(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = cpu.gpr[3];
    mem.ram(frame, 0x1a0)?;
    for (offset, value) in threads::initial_context_words(&cpu.gpr) {
        mem.write_u32(frame + offset, value).unwrap();
    }
    for &offset in &CONTEXT_INIT_ZERO_OFFSETS[..FIRST_FILL] {
        mem.write_u32(frame + offset, 0).unwrap();
    }
    cpu.gpr[0] = 0;
    cpu.gpr[11] = 0x9032;
    Some(INIT_TAIL)
}

fn finish_init(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = cpu.gpr[3];
    mem.ram(frame, SAVED_CONTEXT_BYTES)?;
    // The caller may have resumed here with a different r0.
    for &offset in &CONTEXT_INIT_ZERO_OFFSETS[FIRST_FILL..] {
        mem.write_u32(frame + offset, cpu.gpr[0]).unwrap();
    }
    Some(CLEAR)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, SPR_GQR0};
    use guest_mem::CHUNK;
    const FRAME: u32 = 0x8001_f000;
    const END: u32 = 0x8180_0000;

    fn memory() -> Mem {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(FRAME, SAVED_CONTEXT_BYTES).unwrap();
        m
    }
    fn registers(pc: u32, seed: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.cycles = 34;
        cpu.gpr = std::array::from_fn(|i| seed.wrapping_add(i as u32 * 123));
        cpu.gpr[3] = FRAME;
        cpu.gpr[4] = 0x8000_0000;
        cpu.msr = seed;
        cpu.lr = seed.rotate_left(13);
        cpu.cr = !seed;
        cpu.xer = seed;
        cpu.ctr = seed.rotate_right(7);
        for i in 0..8 {
            cpu.spr[SPR_GQR0 + i] = seed ^ (i as u32 * 33);
        }
        cpu
    }

    #[test]
    fn ownership_uses_raw_pointers_and_reloads_the_frame() {
        let mut m = memory();
        let mut c = registers(INSTALL_CONTEXT, MSR_FP | MSR_FP_FORCE);
        m.write_u32(FPU_OWNER, FRAME | 0x4000_0000).unwrap();
        assert_eq!(publish(&mut c, &mut m), Some(FOREIGN));
        assert_eq!(word(&m, CURRENT_CONTEXT), Some(FRAME));
        assert_eq!(word(&m, PHYSICAL_CONTEXT), Some(FRAME & 0x3fff_ffff));
        c.gpr[3] = FRAME + 4;
        m.write_u32(FRAME + 0x1a0, MSR_FP | 17).unwrap();
        assert_eq!(install::<false>(&mut c, &mut m), Some(FOREIGN + 32));
        assert_eq!(word(&m, FRAME + 0x1a0), Some(17));
        assert_eq!(c.msr, 2);
    }

    #[test]
    fn clear_compares_raw_addresses_in_unsigned_order() {
        let mut m = memory();
        let mut c = registers(CLEAR, 0);
        m.write_u32(FPU_OWNER, FRAME).unwrap();
        c.gpr[3] = FRAME | 0x4000_0000;
        assert_eq!(clear(&mut c, &mut m), Some(c.lr & !3));
        assert_eq!(c.cr_field(0), 4);
        assert_eq!(word(&m, FPU_OWNER), Some(FRAME));
    }

    #[test]
    fn save_tracks_stores_and_hides_the_forced_fp_bit() {
        let mut m = memory();
        let mut c = registers(SAVE, MSR_FP_FORCE | MSR_FP);
        let view = m.view();
        let chunk = view.offset(FRAME, SAVED_CONTEXT_BYTES).unwrap() / CHUNK;
        view.watch(chunk);
        let before = view.chunk_gen(chunk);
        assert_eq!(save(&mut c, &mut m), Some(c.lr & !3));
        assert_eq!(view.chunk_gen(chunk), before + 35);
        assert_eq!(word(&m, FRAME + 0x19c), Some(MSR_FP));
        assert_eq!(word(&m, FRAME + 0x0c), Some(1));
        assert_eq!(c.gpr[3], 0);
    }

    #[test]
    fn init_keeps_clear_separate_and_rejects_short_frames() {
        let mut m = memory();
        let mut c = registers(INIT, 84);
        m.write_u32(FPU_OWNER, FRAME).unwrap();
        assert_eq!(initialize(&mut c, &mut m), Some(INIT_TAIL));
        c.gpr[0] = 55;
        assert_eq!(finish_init(&mut c, &mut m), Some(CLEAR));
        assert_eq!(word(&m, FRAME + 0x1c0), Some(55));
        assert_eq!(word(&m, FPU_OWNER), Some(FRAME));
        assert_eq!(clear(&mut c, &mut m), Some(RELEASE));
        assert_eq!(word(&m, FPU_OWNER), Some(FRAME));
        assert_eq!(release(&mut c, &mut m), Some(c.lr & !3));
        assert_eq!(word(&m, FPU_OWNER), Some(0));
        for base in [END - 0x19c, 0xcc00_0000] {
            c.gpr[3] = base;
            decline(initialize, &mut c, &mut m);
            decline(finish_init, &mut c, &mut m);
            decline(save, &mut c, &mut m);
        }
    }

    fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
        let step = |c: &mut Cpu, b: &mut Mem| (0..len).try_for_each(|_| c.step(b));
        for i in 0..128u32 {
            let seed = i.wrapping_mul(0x9e37_79b9);
            let mut c = registers(pc, seed);
            let frame = match i % 4 {
                0 => FRAME,
                1 => FRAME | 0x4000_0000,
                2 => FRAME & 0x3fff_ffff,
                _ => FRAME + 1,
            };
            c.gpr[3] = frame;
            let owner = match i % 5 {
                0 => frame,
                1 => frame ^ 0x4000_0000,
                2 => 0,
                _ => seed,
            };
            if pc == CLEAR && i % 8 == 7 {
                c.gpr[3] = FPU_OWNER - 0x1a0;
            }
            for b in [&mut *m, &mut *oracle] {
                b.write_u32(FPU_OWNER, owner).unwrap();
                b.write_u32(CURRENT_CONTEXT, frame).unwrap();
                b.ram_mut(FRAME, SAVED_CONTEXT_BYTES + 1)
                    .unwrap()
                    .fill(seed as u8);
                b.clear_dirty();
            }
            let mut expected = c.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            assert!(
                c.gpr == expected.gpr && c.msr == expected.msr && c.cr == expected.cr,
                "state {pc:x} case {i}"
            );
            check(&c, &expected, m, oracle);
        }
        let mut c = registers(pc, 42);
        match pc {
            SAVE | INIT_TAIL => c.gpr[3] = END - 0x1c0,
            CLEAR => c.gpr[3] = END - 0x1a2,
            INIT | OWNED | FOREIGN => c.gpr[3] = END - 0x19c,
            RELEASE => c.gpr[4] = END - 0xd8,
            _ => return,
        }
        m.clear_dirty();
        oracle.clear_dirty();
        let mut expected = c.clone();
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })));
        decline(run, &mut c, m);
        assert!(step(&mut c, m) == fault);
        check(&c, &expected, m, oracle);
    }

    #[test]
    fn recorded_frames_match_steps_and_reject_patches() {
        recorded(
            INSTALL_CONTEXT..0x801a_d06c,
            9,
            memory,
            select,
            differential,
        );
    }
}
