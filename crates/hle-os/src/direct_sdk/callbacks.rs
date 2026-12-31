//! Checked E1 member-call frames. See src/resource/registry.rs::run_pack
//! and f_base_common_pack. The callbacks themselves can sleep. Return to the
//! dispatcher at every block boundary, including the split descriptor copy.

use super::{compare, store, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

const COMMON: u32 = 0x8016_1cc0;
const MEMBER: u32 = 0x802d_cbfc;
const TABLE: u32 = 0x8032_9350;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (signature, run): (u64, Native) = match (pc, words.len()) {
        (COMMON, 12) => (0xc2ec_35c2_8244_5172, enter),
        (0x8016_1cf0, 4) => (0x1d6e_0656_d03d_91a1, probe_result),
        (0x8016_1d00, 3) => (0x9c72_0dea_e6ef_8cd8, invoke),
        (0x8016_1d0c, 4) => (0x5acd_224e_6667_5940, call_result),
        (0x8016_1d1c, 2) => (0x354d_19c0_66d9_a0fc, argument::<3>),
        (0x8016_1d24, 2) => (0x6977_13ad_6e22_37c5, compare_one),
        (0x8016_1d2c, 2) => (0x3f52_3115_ff07_a56f, argument::<2>),
        (0x8016_1d34, 2) => (0x4c56_4bbb_18fb_392a, argument::<1>),
        (0x8016_1d3c, 4) => (0x9f89_a3ff_0e8b_2778, finish::<true>),
        (0x8016_1d40, 3) => (0x7373_0511_a508_0ae0, finish::<false>),
        (0x8016_1d4c, 10) => (0x153f_4881_a861_2b37, restore::<32>),
        (0x8016_2020, 32) => (0x38f3_5c5b_9d96_e167, stage::<0x24>),
        (0x8016_2120, 32) => (0xd5dc_d2f7_c776_274f, stage::<0x48>),
        (0x8016_2220, 32) => (0xb597_6c8d_4bba_6ad7, stage::<0x6c>),
        (0x8016_20a0, 2) => (0x7004_8d42_7524_ef07, dispatch),
        (0x8016_21a0, 2) => (0x701c_4d42_7539_1428, dispatch),
        (0x8016_22a0, 2) => (0x7018_d142_7536_0b9d, dispatch),
        (0x8016_20a8 | 0x8016_21a8 | 0x8016_22a8, 8) => (0x1e47_d808_4e65_f21a, restore::<64>),
        _ => return None,
    };
    (super::fingerprint(words) == signature).then_some(run)
}

// The full frame and saved LR must be RAM before the first write. Each
// store still passes through Mem to notify code and data observers in order.
fn save(cpu: &Cpu, mem: &mut Mem, size: u32) -> Option<u32> {
    let top = cpu.gpr[1];
    let sp = top.wrapping_sub(size);
    mem.ram(sp, size as usize + 8)?;
    mem.write_u32(sp, top).unwrap();
    mem.write_u32(top + 4, cpu.lr).unwrap();
    for i in 0..4 {
        mem.write_u32(top - 4 * (i + 1), cpu.gpr[31 - i as usize])
            .unwrap();
    }
    Some(sp)
}

fn restore<const SIZE: u32>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let top = cpu.gpr[1].wrapping_add(SIZE);
    let saved = mem.ram(top.wrapping_sub(16), 16)?.as_chunks::<4>().0;
    let lr = word(mem, top.wrapping_add(4))?;
    if SIZE == 32 {
        cpu.gpr[3] = cpu.gpr[31];
    }
    for (r, bytes) in cpu.gpr[28..].iter_mut().zip(saved) {
        *r = u32::from_be_bytes(*bytes);
    }
    cpu.gpr[0] = lr;
    cpu.gpr[1] = top;
    cpu.lr = lr;
    Some(lr & !3)
}

struct MemberArguments {
    main: [u32; 3],
    before: [u32; 3],
    after: [u32; 3],
}

impl MemberArguments {
    fn load(mem: &Mem, table: u32) -> Self {
        // All three fixed tables are in MEM1. Read after saving the frame
        // and before copying any argument, even if the stack aliases it.
        let bytes = mem.ram(table, 36).unwrap().as_chunks::<4>().0;
        let member = |i: usize| std::array::from_fn(|j| u32::from_be_bytes(bytes[i + j]));
        Self {
            main: member(0),
            before: member(3),
            after: member(6),
        }
    }
}

fn stage<const OFFSET: u32>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = save(cpu, mem, 64)?;
    let args = MemberArguments::load(mem, TABLE + OFFSET);
    let r = &mut cpu.gpr;
    r[1] = sp;
    r[4] = sp + 32;
    r[5] = sp + 20;
    r[6] = sp + 8;
    r[7] = TABLE + OFFSET;
    r[28] = TABLE;
    r[29..32].copy_from_slice(&args.after);
    r[12] = args.before[0];
    r[11] = args.before[1];
    r[10] = args.before[2];
    r[9] = args.main[0];
    r[8] = args.main[1];
    r[0] = args.main[2];
    for (i, value) in args
        .after
        .into_iter()
        .chain(args.before)
        .chain(args.main)
        .take(8)
        .enumerate()
    {
        mem.write_u32(sp + 8 + 4 * i as u32, value).unwrap();
    }
    Some(cpu.pc + 128)
}

fn dispatch(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // The ninth word is live in r0 across the 32-instruction split.
    store(mem, cpu.gpr[1].wrapping_add(40), cpu.gpr[0])?;
    cpu.lr = cpu.pc + 8;
    cpu.calls += 1;
    Some(COMMON)
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = save(cpu, mem, 32)?;
    let r = &mut cpu.gpr;
    r[0] = cpu.lr;
    r[1] = sp;
    r[12] = r[5];
    r[28] = r[3];
    r[29] = r[4];
    r[30] = r[6];
    cpu.lr = 0x8016_1cf0;
    cpu.calls += 1;
    Some(MEMBER)
}

fn probe_result(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = cpu.gpr[3];
    cpu.gpr[31] = value;
    compare(cpu, (value as i32).cmp(&0));
    Some(if value == 0 { 0x8016_1d3c } else { 0x8016_1d00 })
}

fn invoke(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[28];
    cpu.gpr[12] = cpu.gpr[29];
    cpu.lr = 0x8016_1d0c;
    cpu.calls += 1;
    Some(MEMBER)
}

fn call_result(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = cpu.gpr[3];
    cpu.gpr[31] = value;
    compare(cpu, (value as i32).cmp(&0));
    Some(if value == 0 { 0x8016_1d1c } else { 0x8016_1d24 })
}

fn compare_one(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = cpu.gpr[3] as i32;
    compare(cpu, value.cmp(&1));
    Some(if value == 1 { 0x8016_1d2c } else { 0x8016_1d34 })
}

fn argument<const VALUE: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[4] = VALUE;
    Some(0x8016_1d40)
}

fn finish<const CLEAR: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if CLEAR {
        cpu.gpr[4] = 0;
    }
    cpu.gpr[3] = cpu.gpr[28];
    cpu.gpr[12] = cpu.gpr[30];
    cpu.lr = 0x8016_1d4c;
    cpu.calls += 1;
    Some(MEMBER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, XER_CA, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const SP: u32 = 0x8000_3100;
    const EXEC: u32 = 0x8016_2120;

    struct NoIo;

    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected device read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected device write")
        }
    }

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for addr in [SP, TABLE, 0x9000_3100] {
            mem.mark_code(addr - 128, 512).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn snapshot(cpu: &Cpu) -> (Vec<u8>, u64, u64, u64) {
        let mut s = Snap::saver();
        cpu.clone().snap(&mut s);
        (s.into_bytes(), cpu.calls, cpu.exceptions, cpu.tb_reads)
    }

    fn registers(pc: u32, case: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.lr = 0x8123_4567;
        cpu.cr = 0xa5a5_1234;
        cpu.xer = XER_CA | if case & 1 == 1 { XER_SO } else { 0 };
        cpu.ctr = 99;
        cpu.calls = 19;
        cpu.cycles = 157;
        cpu.gpr = std::array::from_fn(|i| (case * 100 + i as u32).wrapping_mul(0x9e37_79b9));
        cpu.gpr[1] = SP;
        cpu.gpr[3] = [0, 1, 2, u32::MAX, 1 << 31, 0x7fff_ffff][(case / 2 % 6) as usize];
        cpu
    }

    #[test]
    fn reverse_copy_is_staged_before_a_watched_overlapping_store() {
        let mut mem = memory();
        let table = TABLE + 0x48;
        let view = mem.view();
        let chunk = view.offset(table, 4).unwrap() / CHUNK;
        view.watch(chunk);
        let mut cpu = registers(EXEC, 2);
        // Both destination and source start at the first member.
        let frame = (table | 0x4000_0000) - 8;
        cpu.gpr[1] = frame + 64;
        for i in 0..9 {
            mem.write_u32(table + 4 * i, i + 1).unwrap();
        }
        let generation = view.chunk_gen(chunk);
        let epoch = mem.code_epoch();
        assert_eq!(stage::<0x48>(&mut cpu, &mut mem), Some(EXEC + 128));
        assert_eq!(&cpu.gpr[4..7], &[frame + 32, frame + 20, frame + 8]);
        assert_eq!(cpu.gpr[0], 3);
        for (i, expected) in [7, 8, 9, 4, 5, 6, 1, 2, 9].into_iter().enumerate() {
            assert_eq!(word(&mem, table + i as u32 * 4), Some(expected));
        }
        assert_eq!(mem.code_epoch(), epoch + 14);
        assert_eq!(view.chunk_gen(chunk), generation + 14);
        cpu.gpr[0] = 42;
        cpu.pc = EXEC + 128;
        assert_eq!(dispatch(&mut cpu, &mut mem), Some(COMMON));
        assert_eq!(word(&mem, table + 32), Some(42));
        assert_eq!(cpu.lr, EXEC + 136);
        assert_eq!(cpu.calls, 20);
        assert_eq!(view.chunk_gen(chunk), generation + 15);
    }

    #[test]
    fn common_return_keeps_the_result_across_register_restore() {
        let mut mem = memory();
        let mut cpu = registers(COMMON, 1);
        let saved = cpu.gpr;
        assert_eq!(enter(&mut cpu, &mut mem), Some(MEMBER));
        assert_eq!(cpu.gpr[12], saved[5]);
        assert_eq!(cpu.lr, COMMON + 48);
        cpu.gpr[3] = u32::MAX;
        assert_eq!(probe_result(&mut cpu, &mut mem), Some(0x8016_1d00));
        assert_eq!(cpu.cr, 0x95a5_1234);
        cpu.gpr[4] = 77;
        assert_eq!(invoke(&mut cpu, &mut mem), Some(MEMBER));
        assert_eq!(cpu.gpr[4], 77);
        cpu.gpr[3] = 1;
        assert_eq!(call_result(&mut cpu, &mut mem), Some(0x8016_1d24));
        assert_eq!(compare_one(&mut cpu, &mut mem), Some(0x8016_1d2c));
        assert_eq!(argument::<2>(&mut cpu, &mut mem), Some(0x8016_1d40));
        assert_eq!(finish::<false>(&mut cpu, &mut mem), Some(MEMBER));
        assert_eq!(cpu.gpr[4], 2);
        cpu.gpr[3] = 0x1234;
        assert_eq!(restore::<32>(&mut cpu, &mut mem), Some(0x8123_4564));
        assert_eq!(cpu.lr, 0x8123_4567);
        assert_eq!(cpu.gpr[1], SP);
        assert_eq!(cpu.gpr[3], 1);
        assert_eq!(cpu.calls, 22);
        assert_eq!(&cpu.gpr[28..], &saved[28..]);
    }

    fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
        let before = snapshot(cpu);
        let epoch = mem.code_epoch();
        mem.clear_dirty();
        assert_eq!(run(cpu, mem), None);
        assert!(snapshot(cpu) == before);
        assert_eq!(mem.code_epoch(), epoch);
        assert_eq!(mem.dirty_pages().count(), 0);
    }

    #[test]
    fn late_bad_lr_and_device_stack_decline_before_any_change() {
        let mut mem = memory();
        let runs: [(Native, u32); 5] = [
            (enter, 0),
            (stage::<0x48>, 0),
            (dispatch, 40),
            (restore::<32>, 32),
            (restore::<64>, 64),
        ];
        for (run, delta) in runs {
            for top in [0x8180_0000, 0x9400_0000, 0xcc00_8000] {
                let mut cpu = registers(EXEC, 2);
                cpu.gpr[1] = top - delta;
                decline(run, &mut cpu, &mut mem);
            }
        }
    }

    fn check_state(cpu: &Cpu, mem: &Mem, expected: &Cpu, oracle: &Mem) {
        assert!(snapshot(cpu) == snapshot(expected));
        assert_eq!(mem.code_epoch(), oracle.code_epoch());
        assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
        for page in oracle.dirty_pages() {
            let size = 1 << CODE_PAGE_SHIFT;
            assert!(mem.ram(page, size) == oracle.ram(page, size));
        }
    }

    fn compare_steps(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
        for case in 0..48 {
            let mut cpu = registers(pc, case);
            cpu.gpr[1] = match case / 12 {
                0 => SP,
                1 => 0xd000_3101,
                2 => (TABLE | 0x4000_0000) + 0x24 + 4 * (case % 12),
                _ => TABLE + 0x6c + 4 * (case % 12),
            };
            for m in [&mut *mem, &mut *oracle] {
                for i in 0..64 {
                    m.write_u32(TABLE + i * 4, cpu.gpr[i as usize % 32] ^ i)
                        .unwrap();
                }
                for i in 0..18 {
                    m.write_u32(cpu.gpr[1] + i * 4, cpu.gpr[3] ^ i).unwrap();
                }
                m.clear_dirty();
            }
            let mut expected = cpu.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut cpu, mem), Some(expected.pc));
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_state(&cpu, mem, &expected, oracle);
        }

        let offset = match len {
            12 | 32 => 0,
            8 => 64,
            10 => 32,
            2 if matches!(pc, 0x8016_20a0 | 0x8016_21a0 | 0x8016_22a0) => 40,
            _ => return,
        };
        let mut cpu = registers(pc, 1);
        cpu.gpr[1] = 0x8180_0000 - offset;
        let mut expected = cpu.clone();
        oracle.clear_dirty();
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == fault);
        check_state(&cpu, mem, &expected, oracle);
    }

    #[test]
    fn recorded_frames_match_steps_and_reject_every_bit_patch() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).expect("direct profile unavailable");
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(COMMON..0x8016_22c8).contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            assert!(seen.insert(pc));
            for (i, &value) in words.iter().enumerate() {
                let addr = pc + 4 * i as u32;
                mem.write_u32(addr, value).unwrap();
                oracle.write_u32(addr, value).unwrap();
            }
            compare_steps(pc, words.len(), run, &mut mem, &mut oracle);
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
        assert_eq!(seen.len(), 20);
    }
}
