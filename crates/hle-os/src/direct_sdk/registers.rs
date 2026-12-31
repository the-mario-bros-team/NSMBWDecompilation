//! E1 C++ runtime register saves and restores. As in src/runtime/cpp.rs,
//! each entry transfers a suffix of r14..r31 immediately below r11.

use super::Native;
use guest_cpu::Cpu;
use guest_mem::Mem;

const SAVE_RETURN: u32 = 0x802d_cd88;
const RESTORE_RETURN: u32 = 0x802d_cdd4;
const BLR: u32 = (19 << 26) | (20 << 21) | (16 << 1);

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (end, op, run): (_, _, Native) = match pc {
        0x802d_cd40..=0x802d_cd74 => (SAVE_RETURN, 36, save),
        0x802d_cd8c..=0x802d_cdc0 => (RESTORE_RETURN, 32, restore),
        _ => return None,
    };
    let (&last, transfers) = words.split_last()?;
    if last != BLR || pc & 3 != 0 || transfers.len() != ((end - pc) / 4) as usize {
        return None;
    }
    // Check every D-form field, including the base and signed displacement.
    for (i, &w) in transfers.iter().rev().enumerate() {
        if w >> 26 != op
            || (w >> 21) & 31 != 31 - i as u32
            || (w >> 16) & 31 != 11
            || w as i16 != -4 * (i as i16 + 1)
        {
            return None;
        }
    }
    Some(run)
}

fn save(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let bytes = SAVE_RETURN - cpu.pc;
    let start = cpu.gpr[11].wrapping_sub(bytes);
    let regs = &cpu.gpr[32 - bytes as usize / 4..];
    if mem.is_untracked_ram_range(start, bytes as usize) {
        let dst = mem.ram_mut(start, bytes as usize)?;
        for (word, reg) in dst.as_chunks_mut::<4>().0.iter_mut().zip(regs) {
            *word = reg.to_be_bytes();
        }
    } else {
        // Check the entire frame before writing. Watched and code pages
        // must see one notification per store in ascending address order.
        mem.ram(start, bytes as usize)?;
        for (i, &reg) in regs.iter().enumerate() {
            mem.write_u32(start + 4 * i as u32, reg).unwrap();
        }
    }
    Some(cpu.lr & !3)
}

fn restore(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let bytes = RESTORE_RETURN - cpu.pc;
    let src = mem.ram(cpu.gpr[11].wrapping_sub(bytes), bytes as usize)?;
    let regs = &mut cpu.gpr[32 - bytes as usize / 4..];
    for (reg, &word) in regs.iter_mut().zip(src.as_chunks::<4>().0) {
        *reg = u32::from_be_bytes(word);
    }
    Some(cpu.lr & !3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK};

    struct NoIo;
    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected device read");
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected device write");
        }
    }

    fn fixture(first: u32, saving: bool) -> (u32, Vec<u32>) {
        let op = if saving { 36u32 } else { 32 };
        let end = if saving { SAVE_RETURN } else { RESTORE_RETURN };
        let mut words = Vec::new();
        for r in first..32 {
            let offset = ((r as i32 - 32) * 4) as u16;
            words.push((op << 26) | (r << 21) | (11 << 16) | u32::from(offset));
        }
        words.push(BLR);
        (end - (32 - first) * 4, words)
    }

    fn snapshot(cpu: &Cpu) -> Vec<u8> {
        let mut data = Snap::saver();
        cpu.clone().snap(&mut data);
        data.into_bytes()
    }

    #[test]
    fn exact_entry_and_all_instruction_fields_are_required() {
        for saving in [false, true] {
            for first in 14..=27 {
                let (pc, mut words) = fixture(first, saving);
                assert!(select(pc, &words).is_some());
                assert!(select(pc + 1, &words).is_none());
                assert!(select(pc + 4, &words).is_none());
                assert!(select(pc, &words[1..]).is_none());
                for i in 0..words.len() {
                    for bit in 0..32 {
                        words[i] ^= 1 << bit;
                        assert!(select(pc, &words).is_none());
                        words[i] ^= 1 << bit;
                    }
                }
            }
        }
    }

    #[test]
    fn all_suffixes_match_steps_in_both_banks_and_watched_mirrors() {
        let mut mem = Mem::new(Box::new(NoIo));
        let mut oracle = Mem::new(Box::new(NoIo));
        const WATCH: u32 = 0x8001_0020;
        let view = mem.view();
        let chunk = view.offset(WATCH, 4).unwrap() / CHUNK;
        let reference = oracle.view();
        for m in [&mut mem, &mut oracle] {
            m.track_writes();
            m.mark_code(WATCH - 72, 72).unwrap();
            assert!(m.view().watch(chunk));
        }
        for saving in [false, true] {
            for first in 14..=27 {
                let (pc, words) = fixture(first, saving);
                let run = select(pc, &words).unwrap();
                for (i, &word) in words.iter().enumerate() {
                    oracle.write_u32(pc + 4 * i as u32, word).unwrap();
                }
                for frame in [WATCH, WATCH | 0x4000_0000, 0x9000_1003, 0x0180_0000] {
                    let mut cpu = Cpu::new();
                    cpu.pc = pc;
                    cpu.lr = 0x8000_1103;
                    cpu.ctr = 43;
                    cpu.gpr = std::array::from_fn(|i| frame ^ (i as u32 * 0x0707_0707));
                    cpu.gpr[11] = frame;
                    let mut expected = cpu.clone();
                    for m in [&mut mem, &mut oracle] {
                        for (i, b) in m.ram_mut(frame - 76, 76).unwrap().iter_mut().enumerate() {
                            *b = (i as u8).wrapping_mul(53);
                        }
                        m.clear_dirty();
                    }
                    for _ in &words {
                        assert!(expected.step(&mut oracle).is_ok());
                    }
                    assert_eq!(run(&mut cpu, &mut mem), Some(expected.pc));
                    assert_eq!((cpu.pc, cpu.cycles), (pc, 0));
                    cpu.finish_native_leaf(pc + 4 * (words.len() as u32 - 1));
                    cpu.cycles += words.len() as u64;
                    assert!(snapshot(&cpu) == snapshot(&expected));
                    assert_eq!(cpu.calls, expected.calls);
                    assert!(mem.ram(frame - 76, 76) == oracle.ram(frame - 76, 76));
                    assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
                    assert_eq!(view.chunk_gen(chunk), reference.chunk_gen(chunk));
                    let (a, b) = mem.mark_code(WATCH - 72, 72).unwrap();
                    for page in a..=b {
                        assert_eq!(mem.code_gen(page), oracle.code_gen(page));
                    }
                }
            }
        }
    }

    #[test]
    fn partial_ram_or_device_frame_declines_before_any_effect() {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for saving in [false, true] {
            let (pc, words) = fixture(14, saving);
            let run = select(pc, &words).unwrap();
            for frame in [0x8180_0004, 0xcc00_0090, 4] {
                let mut cpu = Cpu::new();
                cpu.pc = pc;
                cpu.gpr[11] = frame;
                cpu.gpr[14] = u32::MAX;
                mem.clear_dirty();
                let before = snapshot(&cpu);
                assert!(run(&mut cpu, &mut mem).is_none());
                assert!(snapshot(&cpu) == before);
                assert_eq!(mem.dirty_pages().count(), 0);
            }
        }
    }
}
