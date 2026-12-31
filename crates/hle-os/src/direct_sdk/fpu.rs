//! E1 floating-point context transfers. The saved state follows
//! src/audio/ax.rs::os_load_fpu_context and fpu_context_snapshot.
//! The save routine receives its frame in r5 and the load routine in r4.

use super::{compare, fingerprint, Native};
use guest_cpu::{fp, Cpu, MSR_FP, MSR_FP_FORCE, SPR_HID2};
use guest_mem::Mem;

const VALID: u32 = 0x801a_cad0;
const STATUS: u32 = 0x801a_cadc;
const PAIRS: u32 = 0x801a_caf0;
const DOUBLES: u32 = 0x801a_cb70;
const LOADED: u32 = 0x801a_cbf0;
const SAVE: u32 = 0x801a_cc00;
const FINISH: u32 = 0x801a_cc80;
const SAVE_PAIRS: u32 = 0x801a_cca4;
const SAVED: u32 = 0x801a_cd24;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (VALID, 3) => (0x7afe_6345_ba4c_6cf9, valid),
        (STATUS, 5) => (0x94fe_7380_52bb_003a, status),
        (PAIRS, 32) => (0x0de4_73ec_fe89_82ce, load_pairs),
        (DOUBLES, 32) => (0x1ac1_5f0f_771d_d375, load_doubles),
        (SAVE, 32) => (0xe8d5_f5c5_85aa_585a, save),
        (FINISH, 9) => (0x6645_1fc0_94a0_4223, finish),
        (SAVE_PAIRS, 32) => (0xd14a_fb97_fea9_90ae, save_pairs),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

// Keep the two representations independent. Loading doubles only
// replaces lane zero, leaving the second paired lane intact.
struct Doubles([u64; 32]);
struct Singles([[u32; 2]; 32]);

impl Doubles {
    fn read(mem: &Mem, addr: u32) -> Option<Self> {
        let words: &[[u8; 8]; 32] = mem.ram(addr, 256)?.as_chunks::<8>().0.try_into().ok()?;
        Some(Self(words.map(u64::from_be_bytes)))
    }
    fn apply(self, cpu: &mut Cpu) {
        for (reg, bits) in cpu.fpr.iter_mut().zip(self.0) {
            reg[0] = f64::from_bits(bits);
        }
    }
}

impl Singles {
    fn read(mem: &Mem, addr: u32) -> Option<Self> {
        let pairs: &[[[u8; 4]; 2]; 32] = mem
            .ram(addr, 256)?
            .as_chunks::<4>()
            .0
            .as_chunks::<2>()
            .0
            .try_into()
            .ok()?;
        Some(Self(pairs.map(|pair| pair.map(u32::from_be_bytes))))
    }
    fn apply(self, cpu: &mut Cpu) {
        cpu.fpr = self
            .0
            .map(|pair| pair.map(|bits| f64::from_bits(fp::single_to_double(bits))));
    }
}

fn valid(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[4].wrapping_add(0x1a2);
    let bit = u32::from(u16::from_be_bytes(mem.ram(addr, 2)?.try_into().ok()?) & 1);
    cpu.gpr[5] = bit;
    compare(cpu, bit.cmp(&0));
    Some(if bit == 0 { LOADED } else { STATUS })
}

fn available(cpu: &Cpu) -> Option<()> {
    (cpu.msr & (MSR_FP | MSR_FP_FORCE) != 0).then_some(())
}

fn paired(cpu: &mut Cpu, reg: usize, off: u32, on: u32) -> Option<u32> {
    let enabled = (cpu.spr[SPR_HID2] >> 29) & 1;
    cpu.gpr[reg] = enabled;
    compare(cpu, enabled.cmp(&0));
    Some(if enabled == 0 { off } else { on })
}

fn status(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    available(cpu)?;
    let bits = u64::from_be_bytes(
        mem.ram(cpu.gpr[4].wrapping_add(0x190), 8)?
            .try_into()
            .ok()?,
    );
    cpu.fpr[0][0] = f64::from_bits(bits);
    cpu.fpscr = bits as u32;
    paired(cpu, 5, DOUBLES, PAIRS)
}

fn load_pairs(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    available(cpu)?;
    if (cpu.gqr(0) >> 16) & 7 >= 4 {
        return None;
    }
    Singles::read(mem, cpu.gpr[4].wrapping_add(0x1c8))?.apply(cpu);
    Some(DOUBLES)
}

fn load_doubles(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    available(cpu)?;
    Doubles::read(mem, cpu.gpr[4].wrapping_add(0x90))?.apply(cpu);
    Some(LOADED)
}

fn save(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    available(cpu)?;
    let frame = cpu.gpr[5];
    let flags = frame.wrapping_add(0x1a2);
    let start = frame.wrapping_add(0x90);
    let state = u16::from_be_bytes(mem.ram(flags, 2)?.try_into().ok()?) | 1;
    // The block ends after f28. Do not pre-read f29..f31.
    mem.ram(start, 29 * 8)?;
    mem.write_u16(flags, state).unwrap();
    for i in 0..29 {
        mem.write_u64(start + 8 * i as u32, cpu.fpr[i][0].to_bits())
            .unwrap();
    }
    cpu.gpr[3] = state.into();
    Some(FINISH)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    available(cpu)?;
    let start = cpu.gpr[5].wrapping_add(0x90);
    mem.ram(start, 264)?;
    for i in 29..32 {
        mem.write_u64(start + 8 * i as u32, cpu.fpr[i][0].to_bits())
            .unwrap();
    }
    mem.write_u64(start + 256, 0xfff8_0000_0000_0000 | cpu.fpscr as u64)
        .unwrap();
    // The earlier store of f0 belongs to a different block.
    cpu.fpr[0][0] = f64::from_bits(mem.read_u64(start).unwrap());
    paired(cpu, 3, SAVED, SAVE_PAIRS)
}

fn save_pairs(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    available(cpu)?;
    if cpu.gqr(0) & 7 >= 4 {
        return None;
    }
    let start = cpu.gpr[5].wrapping_add(0x1c8);
    mem.ram(start, 256)?;
    for (i, reg) in cpu.fpr.iter().flatten().enumerate() {
        mem.write_u32(start + 4 * i as u32, fp::double_to_single(reg.to_bits()))
            .unwrap();
    }
    Some(SAVED)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, SPR_GQR0};
    use guest_mem::CHUNK;

    const FRAME: u32 = 0x8004_0000;
    const END: u32 = 0x8180_0000;

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        mem.mark_code(FRAME, 0x300).unwrap();
        mem
    }

    fn registers(pc: u32, i: u32) -> Cpu {
        let mut c = Cpu::new();
        c.pc = pc;
        c.cycles = 77;
        c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
        c.xer = i.rotate_right(2);
        c.cr = 0xb132_4567 ^ i;
        c.fpscr = i.wrapping_mul(0xe5ce_1283);
        c.spr[SPR_HID2] = (i & 1) << 29;
        c.spr[SPR_GQR0] = ((i & 3) << 16) | ((i >> 2) & 3);
        let frame = FRAME + (i >> 4 & 3);
        c.gpr[4] = frame;
        c.gpr[5] = frame | 0x4000_0000;
        let bits = [
            0,
            1,
            0x8000_0000_0000_0000,
            0x7ff0_0000_0000_0012,
            0x7ff0_0000_0000_0000,
            0xfff8_abcd_ffff_1234,
            0x37f0_0000_0000_0000,
            0x3ff1_2345_6789_abcd,
        ];
        c.fpr = std::array::from_fn(|j| {
            std::array::from_fn(|k| f64::from_bits(bits[(j + i as usize + k) % 8]))
        });
        c
    }

    #[test]
    fn owned_banks_restore_distinct_lanes_after_frame_release() {
        let mut c = registers(PAIRS, 2);
        let (singles, doubles) = {
            let mut m = memory();
            m.write_u32(FRAME + 0x1c8, 0x3f80_0000).unwrap();
            m.write_u32(FRAME + 0x1cc, 0x8000_0000).unwrap();
            m.write_u64(FRAME + 0x90, 0x7ff0_0000_0000_0012).unwrap();
            (
                Singles::read(&m, FRAME + 0x1c8).unwrap(),
                Doubles::read(&m, FRAME + 0x90).unwrap(),
            )
        };
        singles.apply(&mut c);
        assert_eq!(c.fpr[0][0], 1.0);
        doubles.apply(&mut c);
        assert_eq!(c.fpr[0][0].to_bits(), 0x7ff0_0000_0000_0012);
        assert_eq!(c.fpr[0][1].to_bits(), (-0.0f64).to_bits());
    }

    #[test]
    fn watch_each_lane_and_reload_f0_across_boundaries() {
        let mut c = registers(SAVE, 1);
        let mut m = memory();
        let view = m.view();
        let chunk = view.offset(FRAME, 0x2c8).unwrap() / CHUNK;
        view.watch(chunk);
        let before = view.chunk_gen(chunk);
        assert_eq!(save(&mut c, &mut m), Some(FINISH));
        assert_eq!(view.chunk_gen(chunk), before + 30);
        m.write_u64(FRAME + 0x90, 0x8000_0000_0000_0000).unwrap();
        c.fpr[31][0] = 42.0;
        assert_eq!(finish(&mut c, &mut m), Some(SAVE_PAIRS));
        assert_eq!(c.fpr[0][0].to_bits(), (-0.0f64).to_bits());
        assert_eq!(m.read_u64(FRAME + 0x188), Ok(42.0f64.to_bits()));
        let before = view.chunk_gen(chunk);
        assert_eq!(save_pairs(&mut c, &mut m), Some(SAVED));
        assert_eq!(view.chunk_gen(chunk), before + 64);
        assert_eq!(m.read_u32(FRAME + 0x1c8), Ok(0x8000_0000));
    }

    #[test]
    fn decline_suspended_fpu_integer_quantization_and_device_frames() {
        let mut m = memory();
        for run in [
            status as Native,
            load_pairs,
            load_doubles,
            save,
            finish,
            save_pairs,
        ] {
            let mut c = registers(STATUS, 0);
            c.msr = 0;
            decline(run, &mut c, &mut m);
            c.msr = MSR_FP;
            c.gpr[4] = 0xcc00_0000;
            c.gpr[5] = 0xcc00_0000;
            decline(run, &mut c, &mut m);
        }
        for tag in 4..=7 {
            let mut c = registers(PAIRS, 2);
            c.spr[SPR_GQR0] = tag << 16 | tag;
            decline(load_pairs, &mut c, &mut m);
            decline(save_pairs, &mut c, &mut m);
        }
    }

    fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
        let step = |c: &mut Cpu, b: &mut Mem| (0..len).try_for_each(|_| c.step(b));
        for i in 0..64 {
            let mut c = registers(pc, i);
            for b in [&mut *m, &mut *oracle] {
                for (j, byte) in b.ram_mut(FRAME, 0x300).unwrap().iter_mut().enumerate() {
                    *byte = (j as u8).wrapping_mul(71).wrapping_add(i as u8);
                }
                b.clear_dirty();
            }
            let mut expected = c.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut c, m), Some(expected.pc), "block {pc:x} case {i}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            assert!(
                c.gpr == expected.gpr && c.cr == expected.cr && c.fpscr == expected.fpscr,
                "state {pc:x} case {i}"
            );
            check(&c, &expected, m, oracle);
        }
        let mut c = registers(pc, 0);
        let offset = match pc {
            VALID | SAVE => 0x1a2,
            STATUS | FINISH => 0x190,
            PAIRS | SAVE_PAIRS => 0x2c0,
            DOUBLES => 0x188,
            _ => unreachable!(),
        };
        c.gpr[if pc < SAVE { 4 } else { 5 }] = END - offset;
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
    fn recorded_fpu_frames_match_steps_and_reject_patches() {
        recorded(VALID..0x801a_cd30, 7, memory, select, differential);
    }
}
