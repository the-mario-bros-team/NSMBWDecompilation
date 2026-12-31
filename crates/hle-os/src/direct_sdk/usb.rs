//! E1 USB trace frame, following src/runtime/input.rs::usb_log.
//! The floating-point save and reporting calls remain separate blocks.

use super::{compare, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

const ENTER: u32 = 0x801e_e9a0;
const SAVE_FP: u32 = 0x801e_e9b8;
const ARGUMENTS: u32 = 0x801e_e9d8;
const REPORT: u32 = 0x801e_ea04;
const RETURN: u32 = 0x801e_ea34;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTER, 6) => (0xa049_cfad_358d_448a, enter),
        (ARGUMENTS, 11) => (0x2df4_f607_9c59_4adc, arguments),
        (RETURN, 5) => (0x3b58_b34e_e1b7_345a, finish),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

struct TraceFrame {
    sp: u32,
    saved_format: u32,
    link: u32,
}
impl TraceFrame {
    fn at(sp: u32) -> Self {
        Self {
            sp,
            saved_format: sp.wrapping_add(124),
            link: sp.wrapping_add(132),
        }
    }
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let f = TraceFrame::at(cpu.gpr[1].wrapping_sub(128));
    mem.ram(f.sp, 136)?;
    mem.write_u32(f.sp, cpu.gpr[1]).unwrap();
    mem.write_u32(f.link, cpu.lr).unwrap();
    mem.write_u32(f.saved_format, cpu.gpr[31]).unwrap();
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = f.sp;
    cpu.gpr[31] = cpu.gpr[3];
    Some(if cpu.cr_bit(6) { SAVE_FP } else { ARGUMENTS })
}

fn arguments(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // Sample the gate before the argument stores, even if a stack
    // mirror aliases the byte. Disabled logging still writes the frame.
    let gate = mem.ram(cpu.gpr[13].wrapping_sub(0x4b58), 1)?[0] as u32;
    let args = cpu.gpr[1].wrapping_add(8);
    mem.ram(args, 32)?;
    for (i, &value) in cpu.gpr[3..=10].iter().enumerate() {
        mem.write_u32(args + 4 * i as u32, value).unwrap();
    }
    cpu.gpr[0] = gate;
    compare(cpu, gate.cmp(&0));
    Some(if gate == 0 { RETURN } else { REPORT })
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let f = TraceFrame::at(cpu.gpr[1]);
    let link = word(mem, f.link)?;
    let saved = word(mem, f.saved_format)?;
    cpu.gpr[0] = link;
    cpu.gpr[31] = saved;
    cpu.gpr[1] = f.sp.wrapping_add(128);
    cpu.lr = link;
    Some(link & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_SO};
    const SP: u32 = 0x9000_8031;
    const END: u32 = 0x8180_0000;
    fn memory() -> Mem {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(SP - 128, 320).unwrap();
        m.mark_code(END - 256, 256).unwrap();
        m.clear_dirty();
        m
    }
    fn registers(pc: u32) -> Cpu {
        let mut c = Cpu::new();
        c.pc = pc;
        c.gpr = std::array::from_fn(|i| 0x9123_4000 + i as u32);
        c.gpr[1] = SP;
        c.gpr[13] = SP + 0x4b58 + 8;
        c.cr = 0x1034_5678;
        c.lr = 0x8123_4567;
        c.xer = XER_SO;
        c.cycles = 41;
        c
    }

    #[test]
    fn disabled_trace_still_saves_arguments_and_restores_link() {
        let mut c = registers(ENTER);
        let mut m = memory();
        let saved = c.gpr[31];
        assert_eq!(enter(&mut c, &mut m), Some(ARGUMENTS));
        c.gpr[13] = ((SP - 128 + 8) | 0x4000_0000) + 0x4b58;
        assert_eq!(arguments(&mut c, &mut m), Some(RETURN));
        for i in 0..8 {
            assert_eq!(word(&m, SP - 128 + 8 + i * 4), Some(c.gpr[3 + i as usize]));
        }
        assert_eq!(finish(&mut c, &mut m), Some(0x8123_4564));
        assert_eq!((c.gpr[1], c.gpr[31], c.lr), (SP, saved, 0x8123_4567));
    }

    #[test]
    fn trace_never_touches_device_arguments() {
        let mut c = registers(ARGUMENTS);
        let mut m = memory();
        c.gpr[13] = 0xcc00_4b58;
        decline(arguments, &mut c, &mut m);
        c.gpr[1] = 0xcc00_0100;
        decline(enter, &mut c, &mut m);
        decline(finish, &mut c, &mut m);
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
        for i in 0..64u32 {
            let mut c = registers(pc);
            c.cr ^= (i & 1) << 25;
            c.xer = if i & 2 == 0 { XER_SO } else { 0 };
            c.gpr[3] = i.rotate_right(6);
            let gate = SP + 8 + (i % 32);
            c.gpr[13] = (gate | 0x4000_0000) + 0x4b58;
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(SP + 132, i.wrapping_mul(0x8123_4567)).unwrap();
                m.write_u32(SP + 124, !i).unwrap();
                m.write_u8(gate, (i * 4) as u8).unwrap();
                m.clear_dirty();
            }
            let mut expected = c.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut c, mem), Some(expected.pc));
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&c, &expected, mem, oracle);
        }
        let mut c = registers(pc);
        c.gpr[1] = match pc {
            ENTER => END - 4,
            ARGUMENTS => END - 36,
            RETURN => END - 132,
            _ => unreachable!(),
        };
        let mut expected = c.clone();
        mem.clear_dirty();
        oracle.clear_dirty();
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })));
        decline(run, &mut c, mem);
        assert!(step(&mut c, mem) == fault);
        check(&c, &expected, mem, oracle);
    }

    #[test]
    fn recorded_usb_frames_match_steps_and_reject_patches() {
        recorded(ENTER..0x801e_ea48, 3, memory, select, differential);
    }
}
