//! Synthetic HID/ACL boundary checks and optional E1 CPU comparisons.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const EVENT: u32 = 0x8004_0200;
const BUFFER: u32 = 0x8003_0400;
const SDA: u32 = 0x8005_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, EVENT, BUFFER, HID, SDA - 0x6000] {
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
        10,
        11,
        12,
        15,
        16,
        255,
        0x170c,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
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
    c.gpr[3] = event;
    c.gpr[4] = buffer;
    c.gpr[5] = v;
    c.gpr[6] = v;
    c.gpr[12] = seed;
    c.gpr[13] = SDA;
    c.gpr[25] = v;
    c.gpr[26] = slot;
    c.gpr[27] = slot;
    c.gpr[28] = v;
    c.gpr[29] = slot;
    c.gpr[30] = event;
    c.gpr[31] = slot;
    for addr in [sp, event, slot, buffer] {
        for off in (0..=320).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        m.write_u16(addr, v as u16).unwrap();
        for off in [6, 16] {
            m.write_u16(addr + off, v as u16).unwrap();
        }
        for off in [28, 0x119, 0x11a] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
    }
    for off in [0x4c4, 0x4c6, 0x654] {
        m.write_u16(BTM + off, v as u16).unwrap();
    }
    for off in [0x636, 0x27c0] {
        m.write_u8(BTM + off, v as u8).unwrap();
    }
    m.write_u32(BTM + 0x4c8, seed).unwrap();
    m.write_u8(FIRST + 0x119, v as u8).unwrap();
    m.write_u8(HID + 40, v as u8).unwrap();
    m.write_u8(SDA - 0x4ae8, v as u8).unwrap();
    match pc {
        0x801f_fb84 => {
            let offset = (v & 255) * 2;
            let cell = if i >= 32 {
                (slot + 28) | MIRROR
            } else {
                buffer
            };
            m.write_u32(0x802f_702c + (v & 255) * 4, cell - offset)
                .unwrap();
            m.write_u8(cell + 1, seed as u8).unwrap();
            if i < 32 {
                m.write_u8(cell, v as u8).unwrap();
            }
        }
        0x801f_fbbc => m.write_u32(0x802f_6fb8 + 4 * (v & 255), seed).unwrap(),
        0x801f_fcc4 | 0x8020_0e68 if i >= 32 => c.gpr[3] = (sp - 16 + n) | MIRROR,
        0x801f_fd90 => {
            c.gpr[0] = i % 16;
            m.write_u8(HID + 0x214 + i % 16, v as u8).unwrap();
        }
        0x801f_ff98 => {
            c.gpr[29] = v;
            m.write_u8(buffer + (v & 255) * 32 + 40, v as u8).unwrap();
        }
        0x8020_0190 if i >= 32 => c.gpr[13] = ((sp - 32 + n) | MIRROR) + 0x4ae8,
        0x8020_06e8 if i >= 32 => c.gpr[1] = (FIRST + 0x119 + 16 - n) | MIRROR,
        0x8020_0ed0 if i >= 32 => c.gpr[3] = (slot + 0x110 - 5 + n) | MIRROR,
        0x8020_0fa0 if i >= 32 => c.gpr[31] = (BTM + 0x4c4 - 3 + n) | MIRROR,
        0x801f_f9ac => c.gpr[27] = v,
        0x8020_00cc | 0x8020_1014 => c.gpr[29] = v,
        0x8020_042c => c.gpr[25] = v,
        0x8020_0444 => c.gpr[26] = v,
        0x8020_0c7c => c.gpr[31] = v,
        0x8020_0b18 | 0x8020_1334 | 0x8020_0ec4 => c.gpr[4] = v,
        0x801f_f5dc | 0x801f_f7a0 | 0x801f_f838 | 0x801f_f934 | 0x801f_ff04 | 0x8020_0364
        | 0x8020_0474 | 0x8020_0c5c | 0x8020_0c90 | 0x8020_0f18 | 0x8020_0f98 | 0x8020_0ff4
        | 0x8020_1388 => c.gpr[3] = v,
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
fn recorded_requests() {
    recorded(0x801f_f5a0..0x801f_f970, 26, memory, select, differential)
}
#[test]
fn recorded_events() {
    recorded(0x801f_f970..0x8020_0270, 48, memory, select, differential)
}
#[test]
fn recorded_acl() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("80200354\t"));
    recorded(
        0x8020_0270..0x8020_0ad8,
        if multi { 31 } else { 27 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8020_0ad8..0x8020_1514,
        if multi { 54 } else { 46 },
        memory,
        select,
        differential,
    );
}
#[test]
fn transition_reloads_action_after_state_store() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[27] = SLOT;
    c.gpr[28] = 0x1701;
    c.pc = 0x801f_fb84;
    m.write_u8(SLOT + 28, 1).unwrap();
    m.write_u8(SLOT + 29, 12).unwrap();
    m.write_u32(0x802f_7030, (SLOT + 26) | MIRROR).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(events::transition(&mut c, &mut m), Some(0x801f_fbdc));
    assert_eq!(byte(&m, SLOT + 28), Some(12));
    assert_eq!(c.gpr[0], 12);
    assert_ne!(m.code_epoch(), epoch);
}
#[test]
fn feature_copy_observes_overlapping_writes() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = EVENT;
    c.gpr[31] = (EVENT + 4 - 0x110) | MIRROR;
    c.pc = 0x8020_0ed0;
    m.write_u8(EVENT + 3, 0x55).unwrap();
    m.write_u8(EVENT + 12, 0xaa).unwrap();
    assert_eq!(report::features(&mut c, &mut m), Some(FIND));
    assert_eq!(c.lr, 0x8020_0f18);
    assert_eq!(m.ram(EVENT + 4, 8).unwrap(), &[0x55; 8]);
    assert_eq!(byte(&m, EVENT + 12), Some(0xaa));
}
#[test]
fn report_and_link_have_distinct_byte_orders() {
    let mut m = memory();
    let mut c = Cpu::new();
    m.write_u16(EVENT + 1, 0x3412).unwrap();
    m.write_u16(SLOT, 0x1234).unwrap();
    m.write_u8(SLOT + 0x119, 1).unwrap();
    c.pc = 0x8020_0e9c;
    c.gpr[3] = EVENT;
    c.gpr[31] = SLOT;
    assert_eq!(report::handle(&mut c, &mut m), Some(0x8020_0ec4));
    assert_eq!(c.gpr[4], 0x1234);
    c.pc = 0x8020_0ec4;
    assert_eq!(report::matches(&mut c, &mut m), Some(0x8020_0ed0));
}
#[test]
fn late_faults_leave_everything_unchanged() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = EVENT;
    c.gpr[31] = END - 51;
    decline(request::post_enable, &mut c, &mut m);
    c.gpr[31] = END - 19;
    decline(request::post_write, &mut c, &mut m);
    decline(request::fields, &mut c, &mut m);
    c.gpr[31] = END - 0x11a;
    decline(links::install, &mut c, &mut m);
    c.gpr[29] = END - 0x11a;
    decline(report::role, &mut c, &mut m);
    c.gpr[31] = END - 0x117;
    decline(report::features, &mut c, &mut m);
    c.gpr[3] = END - 1;
    decline(events::receive, &mut c, &mut m);
    c.gpr[3] = 0xcc00_0000;
    decline(report::start, &mut c, &mut m);
    c.gpr[27] = SLOT;
    c.gpr[28] = 0;
    m.write_u8(SLOT + 28, 1).unwrap();
    m.write_u32(0x802f_7030, END - 1).unwrap();
    decline(events::transition, &mut c, &mut m);
}
