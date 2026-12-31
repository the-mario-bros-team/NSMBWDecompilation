//! Verify the controller manager against single stepping on private E1 recordings.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;
const CTRL: u32 = 0x9001_0081;
const SP: u32 = 0x8003_0000;
const SDA: u32 = 0x8006_0000;
const SLOT: u32 = 0x8007_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [CTRL, SP - 0x200, SDA - 0x4c00, SLOT] {
        m.mark_code(addr, 0x1000).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let values = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        127,
        128,
        255,
        60000,
        u32::MAX,
        (-2i32) as u32,
        0x8000_0000,
        0x7fff_ffff,
        seed,
    ];
    let v = values[i as usize % 16];
    c.gpr = std::array::from_fn(|k| seed.wrapping_add(k as u32 * 431));
    c.pc = pc;
    c.lr = seed ^ 0x8004_0003;
    c.ctr = seed;
    c.xer = !seed;
    c.cr = seed;
    c.calls = 3;
    c.cycles = 5;
    c.gpr[0] = v;
    c.gpr[1] = SP;
    c.gpr[3] = v;
    c.gpr[4] = v;
    c.gpr[13] = SDA;
    c.gpr[17] = v;
    c.gpr[18] = CTRL;
    c.gpr[20] = i % 4;
    c.gpr[21] = SLOT + 16;
    c.gpr[22] = SLOT + 17;
    c.gpr[23] = SLOT;
    c.gpr[24] = CTRL;
    c.gpr[25] = CTRL;
    c.gpr[26] = i % 3;
    c.gpr[27] = CTRL;
    c.gpr[28] = 0x8000_0000;
    c.gpr[29] = if i % 3 == 0 { 0 } else { seed };
    match pc & 65535 {
        0xec5c | 0xec6c | 0xec84 => c.gpr[17] = 0x8000_0000,
        0xeea4 | 0xef18 | 0xefc8 => c.gpr[25] = v,
        0xf1a8 | 0xf21c | 0xf2cc => c.gpr[24] = v,
        0xee0c | 0xf110 if i % 3 != 0 => {
            c.gpr[23] = (SP | 0x4000_0000) + if pc == 0x801d_ee0c { 0x138 } else { 0xa8 } + i % 8
        }
        0xed30 if i % 3 == 1 => c.gpr[13] = (CTRL | 0x4000_0000) + 0x8d8 + 0x4bca,
        _ => {}
    }
    let slot = if pc == 0x801d_f3d0 && i < 48 {
        (SP | 0x4000_0000) + 0x18 + i - 0x8d0
    } else {
        CTRL
    };
    m.write_u32(SLOT, slot).unwrap();
    m.write_u32(TABLE, CTRL).unwrap();
    m.write_u32(SLOT + 16, seed).unwrap();
    m.write_u32(CTRL + 0x8d8, v).unwrap();
    m.write_u32(CTRL + 0x8bc, v).unwrap();
    m.write_u8(CTRL + 0x8c0, v as u8).unwrap();
    m.write_u64(CTRL + 0x908, (u64::from(seed) << 32) | u64::from(!seed))
        .unwrap();
    m.write_u32(0x8000_00f8, seed).unwrap();
    m.write_u8(0x8000_31a2, v as u8).unwrap();
    m.write_u8(SDA - 0x4bcc, if i % 2 == 0 { v as u8 } else { !v as u8 })
        .unwrap();
    m.write_u8(SDA - 0x4bca, v as u8).unwrap();
    m.write_u16(SDA - 0x4c0a, v as u16).unwrap();
    m.write_u32(SDA - 0x4bd4, v).unwrap();
    m.write_u32(SDA - 0x5e8c, v).unwrap();
    for offset in [CURSORS_160, CURSORS_5EC] {
        let base = CTRL + offset;
        m.write_u8(base, v as u8).unwrap();
        m.write_u8(base + 1, seed as u8).unwrap();
        m.write_u32(base + 4, !seed).unwrap();
        let next = (v as i8 as u32).wrapping_add(1);
        m.write_u32(
            base + 8,
            [next, seed, 0, next ^ 0x8000_0000][(i / 16) as usize],
        )
        .unwrap();
    }
    for index in 0..122 {
        m.write_u32(SP + 4 * index, seed ^ (index * 211)).unwrap();
    }
    if i % 2 == 0 {
        m.write_u32(SP + 0x108, 18).unwrap();
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |c: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| c.step(mem));
    for i in 0..64 {
        let mut c = example(pc, i, m);
        let mut expected = example(pc, i, oracle);
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for r in 0..32 {
            assert_eq!(c.gpr[r], expected.gpr[r], "r{r} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 1, m);
    example(pc, 1, oracle);
    match pc & 65535 {
        0xeb70 => c.gpr[1] = END - 4,
        0xeba0 | 0xebac | 0xebd8 | 0xec34 | 0xec6c | 0xec84 | 0xec90 | 0xecac | 0xecd8 | 0xece0
        | 0xecf8 | 0xed30 => c.gpr[13] = END + 0x4bd4 + 0x2000,
        0xec5c => c.gpr[17] = END,
        0xedbc | 0xefdc | 0xf014 | 0xf034 => c.gpr[24] = END - CURSORS_5EC - 1,
        0xedf4 => c.gpr[1] = END - 0x108,
        0xee0c | 0xf110 | 0xee8c | 0xf190 => c.gpr[23] = END - 3,
        0xee74 | 0xf178 => c.gpr[27] = END - 0x8c0,
        0xee94 | 0xf198 => c.gpr[18] = END - 0x8bc,
        0xeeac => c.gpr[1] = END - 0x194,
        0xf1b0 => c.gpr[1] = END - 0x104,
        0xf068 => c.gpr[22] = END,
        0xf0b4 | 0xf0d8 | 0xf2e0 | 0xf2f4 | 0xf318 | 0xf338 => c.gpr[25] = END - CURSORS_160 - 1,
        0xf228 => c.gpr[28] = END,
        0xf3b8 => c.gpr[23] = END,
        0xf3d0 => c.gpr[1] = END - 0x74,
        0xf45c | 0xf46c => c.gpr[21] = END,
        0xf53c => c.gpr[1] = END - 0x1e4,
        _ => return,
    }
    let mut expected = c.clone();
    let fault = step(&mut expected, oracle);
    assert!(matches!(fault, Err(Stop::Fault { .. })), "fault {pc:x}");
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == fault);
    check(&c, &expected, m, oracle);
}

#[test]
fn manager_blocks_match_cpu_and_reject_patches() {
    recorded(0x801d_eb70..0x801d_f550, 76, memory, select, differential);
}

#[test]
fn signed_entry_and_message_outlive_guest_ram() {
    let (entry, msg) = {
        let mut m = memory();
        m.write_u8(CTRL, 255).unwrap();
        m.write_u32(CTRL + 4, 32).unwrap();
        m.write_u32(CTRL + 44, 99).unwrap();
        (
            RingEntry::read(&m, CTRL).unwrap(),
            Message::read(&m, CTRL).unwrap(),
        )
    };
    assert_eq!(entry.address(), u32::MAX - 15);
    assert_eq!((msg.0[0], msg.0[1], msg.0[11]), (0xff00_0000, 32, 99));
}

#[test]
fn slot_is_reloaded_between_the_first_and_second_message_stores() {
    let mut m = memory();
    let mut c = example(0x801d_ee0c, 0, &mut m);
    let start = SP + 0x108;
    let out = start + SIZE;
    c.gpr[23] = (out | 0x4000_0000) + 2;
    m.write_u32(start, 0x1234_abcd).unwrap();
    m.write_u32(start + 4, 0x9876_5432).unwrap();
    m.write_u32(out + 4, 0x5678_8765).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(stage::<true>(&mut c, &mut m), Some(DISABLE));
    assert_eq!(c.gpr[27], 0xabcd_5678);
    assert_eq!(m.read_u32(out + 4), Ok(0x9876_5432));
    assert_eq!(m.code_epoch(), epoch + 12);
}

#[test]
fn configuration_declines_a_redirected_slot_and_faults_before_mutation() {
    let mut m = memory();
    let mut c = example(0x801d_ed30, 0, &mut m);
    c.gpr[13] = (TABLE | 0x4000_0000) + 0x4bca - 1;
    decline(configured, &mut c, &mut m);
    c.gpr[13] = SDA;
    m.write_u32(TABLE, 0xcc00_0000).unwrap();
    decline(configured, &mut c, &mut m);
    c.gpr[23] = 0xcc00_0000;
    decline(idle, &mut c, &mut m);
}

#[test]
fn nonempty_queues_branch_to_clear_after_the_second_count() {
    let mut m = memory();
    for (pc, target) in [(0x801d_f000, 0x801d_f014), (0x801d_f304, 0x801d_f318)] {
        let mut c = example(pc, 0, &mut m);
        assert_eq!(pending_clear(&mut c, &mut m), Some(pc + 8));
        for count in [1, u32::MAX] {
            c.gpr[17] = count;
            assert_eq!(pending_clear(&mut c, &mut m), Some(target));
        }
    }
}

#[test]
fn queue_clear_reloads_the_header_after_the_consumer() {
    let mut m = memory();
    let mut c = example(0x801d_f0d8, 0, &mut m);
    let base = CTRL + CURSORS_160;
    assert_eq!(fetch::<false>(&mut c, &mut m), Some(0x8000_4364));
    m.write_u8(base, 2).unwrap();
    m.write_u32(base + 4, 0x8000_0100).unwrap();
    c.pc = 0x801d_f318;
    assert_eq!(clear::<false>(&mut c, &mut m), Some(0x8000_46b4));
    assert_eq!(&c.gpr[3..6], &[0x8000_0160, 0, 48]);
}
