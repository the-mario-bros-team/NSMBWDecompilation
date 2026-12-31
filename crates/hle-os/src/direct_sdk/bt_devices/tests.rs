//! Check device list records, report framing and late fault behavior.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const CONTROL: u32 = 0x9001_0200;
const EVENT: u32 = 0x8004_0200;
const BUFFER: u32 = 0x8003_0400;
const SDA: u32 = 0x8005_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, CONTROL, EVENT, BUFFER, DM, HID, SDA - 0x6000] {
        m.mark_code(addr, 12288).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        8,
        9,
        10,
        11,
        12,
        13,
        255,
        0x1710,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let ctrl = CONTROL + n;
    let event = EVENT + n;
    let buffer = BUFFER + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = ctrl;
    c.gpr[4] = event;
    c.gpr[5] = v;
    c.gpr[6] = event;
    c.gpr[7] = v;
    c.gpr[8] = buffer;
    c.gpr[12] = ctrl;
    c.gpr[13] = SDA;
    c.gpr[27] = v;
    c.gpr[28] = ctrl;
    c.gpr[29] = ctrl;
    c.gpr[30] = ctrl;
    c.gpr[31] = event;
    for off in (0..=324).step_by(4) {
        m.write_u32(sp + off, seed.rotate_left(off)).unwrap();
    }
    for addr in [ctrl, event, buffer] {
        for off in (0..=92).step_by(4) {
            m.write_u32(addr + off, seed.wrapping_add(off)).unwrap();
        }
        m.write_u16(addr, v as u16).unwrap();
        for off in [1, 8, 9, 10, 18, 19, 21, 22, 27, 77] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        m.write_u16(addr + 16, v as u16).unwrap();
    }
    m.write_u32(event + 12, buffer).unwrap();
    m.write_u32(HID + 0x224, seed).unwrap();
    m.write_u32(DM + 80, seed).unwrap();
    m.write_u8(DM + 77, v as u8).unwrap();
    m.write_u8(SDA - 0x4ae8, v as u8).unwrap();
    for off in [0x5da0, 0x5da4, 0x5da8] {
        m.write_u32(SDA - off, buffer).unwrap();
    }
    m.write_u8(0x802f_6ec4 + (v & 255) * 3, v as u8).unwrap();
    match pc & 0xffff {
        0xc398 => c.gpr[6] = v,
        0xc59c | 0xc630 | 0xca3c | 0xcc88 | 0xccc0 | 0xcec0 | 0xcf88 | 0xcff0 | 0xdeac | 0xef30
        | 0xf190 | 0xf560 => c.gpr[3] = v,
        0xc638 | 0xc63c | 0xc64c | 0xc674 | 0xdee0 | 0xf3c4 => c.gpr[29] = v,
        0xccc8 => {
            c.gpr[28] = i;
            if i >= 32 {
                c.gpr[29] = (SDA - 0x5da8 + 3 - 6 - i) | MIRROR;
            }
        }
        0xd310 => {
            c.gpr[29] = i % 2;
            m.write_u8(ctrl + (v & 255) * 3 + i % 2, v as u8).unwrap();
        }
        0xd344 => c.gpr[29] = v,
        0xdeb4 => c.gpr[31] = ctrl - 0x1948,
        0xe60c | 0xe734 => c.gpr[4] = v,
        0xe660 if i >= 32 => c.gpr[29] = (HID + 0x22d - 22 + n) | MIRROR,
        0xe6f4 if i >= 32 => c.gpr[29] = (event + 0x224 - 26 + n) | MIRROR,
        0xe7ec if i >= 32 => {
            c.gpr[4] = (sp - 28) | MIRROR;
            c.gpr[3] = sp - 24;
        }
        0xeec0 if i >= 32 => c.gpr[4] = (sp - 26 + n) | MIRROR,
        0xef38 if i >= 32 => c.gpr[31] = (sp + 8 + n) | MIRROR,
        0xf140 if i >= 32 => c.gpr[4] = (sp - 32 + n) | MIRROR,
        0xf3cc => {
            c.gpr[29] = i % 9;
            m.write_u32(0x8034_7c28 + (i % 9) * 4, seed).unwrap();
        }
        0xf550 => c.gpr[31] = v,
        0xf568 if i >= 32 => c.gpr[3] = (sp + n) | MIRROR,
        _ => {}
    }
    m.clear_dirty();
    c
}
fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for j in 0..32 {
            assert_eq!(c.gpr[j], expected.gpr[j], "r{j} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_links() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("801fc61c\t"));
    recorded(
        0x801f_c398..0x801f_ce70,
        if multi { 42 } else { 38 },
        memory,
        select,
        differential,
    )
}
#[test]
fn recorded_manager() {
    recorded(0x801f_ce70..0x801f_de58, 35, memory, select, differential)
}
#[test]
fn recorded_slots() {
    recorded(0x801f_de58..0x801f_eec0, 29, memory, select, differential)
}
#[test]
fn recorded_messages() {
    recorded(0x801f_eec0..0x801f_f5a0, 28, memory, select, differential)
}

#[test]
fn slots_cover_sixteen_devices_without_overwriting_padding() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[29] = EVENT;
    c.gpr[31] = HIGH;
    c.pc = 0x801f_deb4;
    m.ram_mut(HID, 0x230).unwrap().fill(0x5a);
    m.write_u32(EVENT + 48, 0x1234).unwrap();
    assert_eq!(slots::first(&mut c, &mut m), Some(0x801f_df34));
    assert_eq!(slots::tail::<9>(&mut c, &mut m), Some(0x801f_dee0));
    c.pc = 0x801f_dee0;
    assert_eq!(slots::second(&mut c, &mut m), Some(0x801f_df60));
    assert_eq!(slots::tail::<20>(&mut c, &mut m), Some(0x801f_df94));
    for i in 0..16 {
        let base = HID + i * 32;
        assert_eq!(byte(&m, base + 34), Some(i));
        assert_eq!(byte(&m, base + 38), Some(255));
        assert_eq!(byte(&m, base + 44), Some(1));
        assert_eq!(byte(&m, base + 45), Some(0x5a));
        assert_eq!(byte(&m, HID + 0x214 + i), Some(16));
    }
    assert_eq!(word(&m, HID + 0x224), Some(0x1234));
}
#[test]
fn data_reads_post_save_pointer_through_ram_mirror() {
    let mut m = memory();
    let mut c = setup(0x801f_e7ec, 0, &mut m);
    c.gpr[4] = (STACK - 28) | MIRROR;
    m.write_u32(STACK - 16, END).unwrap();
    m.write_u16(STACK + 2, 12).unwrap();
    assert_eq!(device::data(&mut c, &mut m), Some(0x801f_6a00));
    assert_eq!(c.gpr[5], 12);
    assert_eq!(word(&m, STACK - 8), Some(STACK));
}
#[test]
fn invalid_final_access_declines_entire_block() {
    let mut m = memory();
    let mut c = setup(0x801f_e7ec, 0, &mut m);
    m.write_u32(EVENT + 12, END - 5).unwrap();
    decline(device::data, &mut c, &mut m);
    c.gpr[4] = END - 19;
    decline(message::write, &mut c, &mut m);
    c.gpr[3] = END - 15;
    decline(message::send, &mut c, &mut m);
    c.gpr[3] = END - 9;
    decline(manager::visibility, &mut c, &mut m);
    c.gpr[31] = END - 0x224 - 0x1948;
    decline(slots::first, &mut c, &mut m);
    c.gpr[31] = END - 0x224;
    decline(device::notify, &mut c, &mut m);
    c.gpr[28] = 0;
    m.write_u32(SDA - 0x5da8, END - 1).unwrap();
    decline(links::mark, &mut c, &mut m);
    c.gpr[30] = END - 0x21b;
    c.gpr[31] = CONTROL;
    decline(slots::tail::<20>, &mut c, &mut m);
}
#[test]
fn completion_reads_last_word_after_overlapping_stores() {
    let mut m = memory();
    let mut c = setup(0x801f_f568, 0, &mut m);
    c.gpr[3] = STACK | MIRROR;
    c.gpr[30] = 0x1234_5678;
    assert_eq!(message::send(&mut c, &mut m), Some(SEND));
    assert_eq!(word(&m, STACK + 12), Some(0x1234_5678));
}
