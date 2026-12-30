//! E1 integer blocks of `axfx_delay_exp_callback` (src/audio/ax.rs).
//! Field offsets follow `AXFXDelayExp` in src/game/layouts.rs. The checked
//! E1 blocks determine which temporaries, loads and branches cross each
//! boundary. In particular, each block can run with independent input GPRs.

use super::Native;
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;
use std::cmp::Ordering;

const LOAD: u32 = 0x801a_5c8c;
const MIX: u32 = 0x801a_5d1c;
const ADVANCE: u32 = 0x801a_5d9c;
const FEEDBACK: u32 = 0x801a_5de8;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (LOAD, 11) => (0xbffb_734a_fc0b_8985, load),
        (MIX, 32) => (0x653d_8ad8_5b31_6aab, mix),
        (ADVANCE, 18) => (0x6bd0_6187_deb5_dc3e, advance),
        (FEEDBACK, 18) => (0x7840_8f8f_0b05_e766, feedback),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn word(mem: &Mem, addr: u32) -> Option<u32> {
    Some(u32::from_be_bytes(mem.ram(addr, 4)?.try_into().ok()?))
}

fn compare(cpu: &mut Cpu, order: Ordering) {
    let code = match order {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    cpu.cr = (cpu.cr & 0x0fff_ffff) | ((code | (cpu.xer >> 31)) << 28);
}

fn scale(value: u32) -> u32 {
    ((value as i32) >> 7) as u32
}

// Only the final srawi's carry survives. As in guest_cpu::fast::srawi,
// it depends on the discarded bits of the wrapped, signed input.
fn last_shift(cpu: &mut Cpu, value: u32) -> u32 {
    let carry = (value as i32) < 0 && value & 0x7f != 0;
    cpu.xer = (cpu.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    scale(value)
}

fn load(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let state = mem.ram(cpu.gpr[4], 0x4c)?.as_chunks::<4>().0;
    let [a, b, c, index] = [state[0], state[1], state[2], state[3]].map(u32::from_be_bytes);
    let extra = u32::from_be_bytes(state[0x48 / 4]);
    let offset = index << 2;
    let x = word(mem, a.wrapping_add(offset))?;
    let y = word(mem, b.wrapping_add(offset))?;
    let z = word(mem, c.wrapping_add(offset))?;

    cpu.gpr[20..24].copy_from_slice(&[c, b, a, offset]);
    cpu.gpr[28..31].copy_from_slice(&[z, y, x]);
    compare(cpu, (extra as i32).cmp(&0));
    Some(if extra == 0 { MIX } else { 0x801a_5cb8 })
}

fn mix(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let s = cpu.gpr[4];
    let state = mem.ram(s, 0x28)?.as_chunks::<4>().0;
    let field = |offset: usize| u32::from_be_bytes(state[offset / 4]);
    let dest = field(0).wrapping_add(field(0x0c) << 2);
    mem.ram(dest, 4)?;
    let blend = |input: u32, history: u32| {
        scale(
            cpu.gpr[24]
                .wrapping_mul(input)
                .wrapping_add(cpu.gpr[10].wrapping_mul(history)),
        )
    };
    let a = blend(word(mem, cpu.gpr[11])?, field(0x1c));
    let b = blend(word(mem, cpu.gpr[12])?, field(0x20));
    let c = blend(word(mem, cpu.gpr[31])?, field(0x24));
    let gain = last_shift(cpu, cpu.gpr[30].wrapping_mul(field(0x18)));

    // All ranges are proven RAM above. Keep scalar stores for code and
    // dirty tracking. Plane A can overwrite the index or the gain.
    mem.write_u32(s.wrapping_add(0x20), b).unwrap();
    mem.write_u32(s.wrapping_add(0x24), c).unwrap();
    mem.write_u32(s.wrapping_add(0x1c), a).unwrap();
    mem.write_u32(dest, a.wrapping_add(gain)).unwrap();
    cpu.gpr[21] = gain;
    cpu.gpr[22] = mem.read_u32(s.wrapping_add(0x0c)).unwrap();
    cpu.gpr[23] = mem.read_u32(s.wrapping_add(0x18)).unwrap();
    cpu.gpr[25] = c;
    cpu.gpr[26] = b;
    cpu.gpr[27] = cpu.gpr[29].wrapping_mul(cpu.gpr[23]);
    Some(ADVANCE)
}

// Plane B is stored before the guest loads the last plane pointer and
// index. Forward even partial writes through RAM mirrors into a local copy
// so a bad final address can still decline without making that first store.
fn pending_cursor(fields: &[u8], dest: &[u8], value: u32) -> (u32, u32) {
    let mut pair: [u8; 8] = fields.try_into().unwrap();
    let start = fields.as_ptr().addr();
    let out = dest.as_ptr().addr();
    if out < start + 8 && start < out + 4 {
        for (i, byte) in value.to_be_bytes().into_iter().enumerate() {
            if let Some(target) = pair.get_mut((out + i).wrapping_sub(start)) {
                *target = byte;
            }
        }
    }
    let pair = u64::from_be_bytes(pair);
    ((pair >> 32) as u32, pair as u32)
}

fn advance(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let s = cpu.gpr[4];
    let state = mem.ram(s.wrapping_add(4), 0x18)?;
    let plane_b = u32::from_be_bytes(*state.first_chunk::<4>()?);
    let dest_b = plane_b.wrapping_add(cpu.gpr[22] << 2);
    let b = cpu.gpr[26].wrapping_add(scale(cpu.gpr[27]));
    let (plane_c, index) = pending_cursor(&state[4..12], mem.ram(dest_b, 4)?, b);
    let offset = index << 2;
    let dest_c = plane_c.wrapping_add(offset);
    mem.ram(dest_c, 4)?;

    mem.write_u32(dest_b, b).unwrap();
    let gain = mem.read_u32(s.wrapping_add(0x18)).unwrap();
    let scaled = last_shift(cpu, cpu.gpr[28].wrapping_mul(gain));
    mem.write_u32(dest_c, cpu.gpr[25].wrapping_add(scaled))
        .unwrap();
    let length = mem.read_u32(s.wrapping_add(0x10)).unwrap();
    let next = index.wrapping_add(1);
    mem.write_u32(s.wrapping_add(0x0c), next).unwrap();
    cpu.gpr[22] = scaled;
    cpu.gpr[23] = plane_c;
    cpu.gpr[25] = length;
    cpu.gpr[26] = offset;
    cpu.gpr[27] = next;
    compare(cpu, next.cmp(&length));
    // The separate fall-through block resets the index on wrap.
    Some(if next < length { FEEDBACK } else { 0x801a_5de4 })
}

fn feedback(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let gain = cpu.gpr[4].wrapping_add(0x2c);
    mem.ram(gain, 0x24)?;
    for cursor in [11, 12, 31] {
        mem.ram(cpu.gpr[cursor], 4)?;
    }

    // Every store may affect the gain of the next channel or the final
    // auxiliary vector test. Re-read each field at its guest load point.
    for (cursor, sample) in [(11, 30), (12, 29), (31, 28)] {
        let product = cpu.gpr[sample].wrapping_mul(mem.read_u32(gain).unwrap());
        let value = if cursor == 31 {
            last_shift(cpu, product)
        } else {
            scale(product)
        };
        mem.write_u32(cpu.gpr[cursor], value).unwrap();
        cpu.gpr[cursor] = cpu.gpr[cursor].wrapping_add(4);
    }
    let aux = mem.read_u32(cpu.gpr[4].wrapping_add(0x4c)).unwrap();
    cpu.gpr[25] = aux;
    compare(cpu, (aux as i32).cmp(&0));
    Some(if aux == 0 { 0x801a_5e6c } else { 0x801a_5e30 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::snap::{Snap, Snapshot};

    const STATE: u32 = 0x8000_1000;
    const MIRROR: u32 = 0xc000_1000;
    const PLANES: [u32; 3] = [0x9000_1000, 0x9000_2000, 0x9000_3000];
    const INPUT: u32 = 0x8000_4000;
    const DEVICE: u32 = 0xcc00_0000;

    struct NoIo;

    impl guest_mem::Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected device read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected device write")
        }
    }

    fn fixture(mem: &mut Mem) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = LOAD;
        cpu.cycles = 37;
        cpu.cr = 0xf123_4567;
        cpu.xer = 0x8000_0042;
        cpu.gpr = std::array::from_fn(|i| i as u32 * 0x0707_0707);
        cpu.gpr[4] = STATE;
        cpu.gpr[10] = 64;
        cpu.gpr[22] = 0;
        cpu.gpr[24] = 64;
        for (i, reg) in [11, 12, 31].into_iter().enumerate() {
            let off = i as u32 * 4;
            cpu.gpr[reg] = INPUT + off;
            cpu.gpr[30 - i] = [-3, 128, -129][i] as u32;
            mem.write_u32(INPUT + off, [2, -8, 6][i] as u32).unwrap();
            mem.write_u32(PLANES[i], cpu.gpr[30 - i]).unwrap();
            mem.write_u32(STATE + off, PLANES[i]).unwrap();
            mem.write_u32(STATE + 0x1c + off, [3, 6, 8][i]).unwrap();
        }
        for (off, value) in [
            (0xc, 0),
            (0x10, 3),
            (0x18, 65),
            (0x2c, 64),
            (0x48, 0),
            (0x4c, 0),
        ] {
            mem.write_u32(STATE + off, value).unwrap();
        }
        cpu
    }

    fn snapshot(cpu: &Cpu) -> Vec<u8> {
        let mut data = Snap::saver();
        cpu.clone().snap(&mut data);
        data.into_bytes()
    }

    #[test]
    fn frame_preserves_block_boundaries_signed_products_and_write_tracking() {
        let mut mem = Mem::new(Box::new(NoIo));
        let mut cpu = fixture(&mut mem);
        let (page, _) = mem.mark_code(PLANES[0], 4).unwrap();
        mem.track_writes();
        mem.clear_dirty();
        assert_eq!(load(&mut cpu, &mut mem), Some(MIX));
        assert_eq!(cpu.cr, 0x3123_4567);
        assert_eq!(&cpu.gpr[20..24], &[PLANES[2], PLANES[1], PLANES[0], 0]);
        assert_eq!(&cpu.gpr[28..31], &[(-129i32) as u32, 128, (-3i32) as u32]);
        assert!(mem.dirty_pages().next().is_none());

        assert_eq!(mix(&mut cpu, &mut mem), Some(ADVANCE));
        assert_eq!(cpu.xer, 0xa000_0042);
        assert_eq!(cpu.gpr[21] as i32, -2);
        assert_eq!(&cpu.gpr[25..28], &[7, u32::MAX, 8320]);
        assert_eq!(
            [0x1c, 0x20, 0x24].map(|off| mem.read_u32(STATE + off).unwrap() as i32),
            [2, -1, 7]
        );
        assert_eq!(mem.code_gen(page), 1);
        assert!(mem.is_dirty(STATE) && mem.is_dirty(PLANES[0]) && !mem.is_dirty(PLANES[1]));

        assert_eq!(advance(&mut cpu, &mut mem), Some(FEEDBACK));
        assert_eq!(cpu.cr, 0x9123_4567);
        assert_eq!(mem.read_u32(STATE + 0x0c), Ok(1));
        assert_eq!(
            PLANES.map(|addr| mem.read_u32(addr).unwrap() as i32),
            [0, 64, -59]
        );
        assert_eq!(feedback(&mut cpu, &mut mem), Some(0x801a_5e6c));
        assert_eq!(
            [0, 4, 8].map(|off| mem.read_u32(INPUT + off).unwrap() as i32),
            [-2, 64, -65]
        );
        assert_eq!(
            [11, 12, 31].map(|i| cpu.gpr[i]),
            [INPUT + 4, INPUT + 8, INPUT + 12]
        );
        assert_eq!((cpu.pc, cpu.cycles), (LOAD, 37));
    }

    #[test]
    fn overlapping_stores_feed_later_loads_through_ram_mirrors() {
        let mut mem = Mem::new(Box::new(NoIo));
        let mut cpu = fixture(&mut mem);
        mem.write_u32(STATE, MIRROR + 0x18).unwrap();
        assert_eq!(mix(&mut cpu, &mut mem), Some(ADVANCE));
        assert_eq!((cpu.gpr[23], cpu.gpr[27]), (0, 0));

        // Half the B store changes the C pointer, half changes the index.
        mem.write_u32(STATE + 4, MIRROR + 10).unwrap();
        cpu.gpr[26] = 0x4010_0001;
        assert_eq!(advance(&mut cpu, &mut mem), Some(0x801a_5de4));
        assert_eq!(cpu.gpr[23], 0x9000_4010);
        assert_eq!(mem.read_u32(0x9004_4010), Ok(7));
        assert_eq!(mem.read_u32(STATE + 0x0c), Ok(0x1_0001));

        cpu.gpr[11] = MIRROR + 0x2c;
        cpu.gpr[12] = STATE + 0x2c;
        cpu.gpr[31] = MIRROR + 0x4c;
        cpu.gpr[28..31].copy_from_slice(&[(-128i32) as u32, 512, 256]);
        cpu.xer |= XER_CA;
        assert_eq!(feedback(&mut cpu, &mut mem), Some(0x801a_5e30));
        assert_eq!(cpu.gpr[25] as i32, -512);
        assert_eq!(cpu.xer, 0x8000_0042);
        assert_eq!(cpu.cr, 0x9123_4567);
    }

    #[test]
    fn rejects_invalid_ram_including_a_pointer_changed_by_a_pending_store() {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        let decline = |run: Native, mut cpu: Cpu, mem: &mut Mem| {
            mem.clear_dirty();
            let before = snapshot(&cpu);
            assert_eq!(run(&mut cpu, mem), None);
            assert!(snapshot(&cpu) == before);
            assert!(mem.dirty_pages().next().is_none());
        };
        let mut cpu = fixture(&mut mem);
        for handler in [load as Native, mix, advance, feedback] {
            cpu.gpr[4] = DEVICE;
            decline(handler, cpu.clone(), &mut mem);
        }
        cpu.gpr[4] = STATE;
        cpu.gpr[31] = 0x817f_fffe;
        decline(mix, cpu.clone(), &mut mem);
        decline(feedback, cpu.clone(), &mut mem);
        mem.write_u32(STATE + 8, DEVICE).unwrap();
        decline(load, cpu.clone(), &mut mem);
        mem.write_u32(STATE + 8, PLANES[2]).unwrap();
        mem.write_u32(STATE + 4, MIRROR + 8).unwrap();
        cpu.gpr[26] = DEVICE;
        cpu.gpr[27] = 0;
        decline(advance, cpu, &mut mem);
        assert_eq!(mem.read_u32(STATE + 8), Ok(PLANES[2]));
    }

    #[test]
    fn wraps_index_and_address_but_leaves_the_reset_to_the_next_block() {
        let mut mem = Mem::new(Box::new(NoIo));
        let mut cpu = fixture(&mut mem);
        mem.write_u32(STATE + 0x0c, u32::MAX).unwrap();
        mem.write_u32(STATE + 0x10, 1).unwrap();
        mem.write_u32(STATE + 8, PLANES[2] + 4).unwrap();
        assert_eq!(advance(&mut cpu, &mut mem), Some(FEEDBACK));
        assert_eq!(cpu.gpr[26], 0xffff_fffc);
        assert_eq!(mem.read_u32(STATE + 0x0c), Ok(0));
        assert_eq!(advance(&mut cpu, &mut mem), Some(0x801a_5de4));
        assert_eq!(mem.read_u32(STATE + 0x0c), Ok(1));
        assert_eq!(cpu.cr, 0x3123_4567);
    }

    fn example(mem: &mut Mem, pc: u32, case: u32) -> Cpu {
        let mut cpu = fixture(mem);
        cpu.pc = pc;
        let seed = case.wrapping_mul(0x9e37_79b9);
        cpu.xer ^= seed;
        for i in [10, 24, 25, 26, 27, 28, 29, 30] {
            cpu.gpr[i] ^= seed.rotate_left(i as u32);
        }
        mem.write_u32(STATE + 0x48, seed).unwrap();
        mem.write_u32(STATE + 0x4c, seed).unwrap();
        mem.write_u32(STATE + 0x18, seed ^ 65).unwrap();
        mem.write_u32(STATE + 0x10, [0, 1, 2, u32::MAX][case as usize % 4])
            .unwrap();
        mem.write_u32(
            STATE + 0x0c,
            [0, 1, u32::MAX, 0x8000_0000][case as usize % 4],
        )
        .unwrap();
        match (pc, case) {
            (MIX, 1..=3) => {
                mem.write_u32(STATE, MIRROR + 0x10).unwrap();
                cpu.gpr[11] = MIRROR + 0x24;
                cpu.gpr[31] = STATE + 0x1c;
            }
            (ADVANCE, 4..=7) => {
                let (off, value) = [(8, PLANES[2] + 1), (10, 0x4010_0001), (12, 2), (0x18, 129)]
                    [case as usize - 4];
                mem.write_u32(STATE + 4, MIRROR + off).unwrap();
                mem.write_u32(STATE + 8, MIRROR + 0x10).unwrap();
                cpu.gpr[26] = value;
                cpu.gpr[27] = 0;
            }
            (FEEDBACK, 1..=3) => {
                cpu.gpr[11] = MIRROR + 0x2c;
                cpu.gpr[12] = STATE + 0x2b + case;
                cpu.gpr[31] = MIRROR + 0x4c;
            }
            _ => {}
        }
        mem.clear_dirty();
        cpu
    }

    #[test]
    fn checked_profile_blocks_match_single_steps_when_available() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        assert!(profile.lines().next() == Some("ppc-direct-v1\tE1"));
        let mut mem = Mem::new(Box::new(NoIo));
        let mut oracle = Mem::new(Box::new(NoIo));
        mem.track_writes();
        oracle.track_writes();
        for pc in [LOAD, MIX, ADVANCE, FEEDBACK] {
            let prefix = format!("{pc:08x}\t");
            let mut words = profile
                .lines()
                .filter_map(|line| line.strip_prefix(&prefix))
                .map(|row| {
                    row.split('\t')
                        .skip(1)
                        .take(33)
                        .map(|w| u32::from_str_radix(w, 16).unwrap())
                        .collect::<Vec<_>>()
                })
                .find(|words| select(pc, words).is_some())
                .expect("missing E1 delay block");
            let run = select(pc, &words).unwrap();
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[1..]).is_none());
            for i in 0..words.len() {
                oracle.write_u32(pc + (i as u32 * 4), words[i]).unwrap();
                words[i] ^= 1;
                assert!(select(pc, &words).is_none());
                words[i] ^= 1;
            }

            for case in 0..16 {
                let mut cpu = example(&mut mem, pc, case);
                let mut reference = example(&mut oracle, pc, case);
                for _ in &words {
                    assert!(reference.step(&mut oracle).is_ok());
                }
                assert_eq!(run(&mut cpu, &mut mem), Some(reference.pc));
                assert_eq!(cpu.gpr, reference.gpr, "{pc:#x} case {case}");
                assert_eq!(cpu.hook_entry_regs(), reference.hook_entry_regs());
                // Restore the entry CIA, PC and cycles on the reference only.
                // The parent owns retirement, including these private fields.
                reference.finish_native_leaf(0);
                reference.pc = pc;
                reference.cycles -= words.len() as u64;
                assert!(snapshot(&cpu) == snapshot(&reference));
                assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
                for page in oracle.dirty_pages() {
                    assert!(mem.ram(page, 4096) == oracle.ram(page, 4096));
                }
            }
        }
    }
}
