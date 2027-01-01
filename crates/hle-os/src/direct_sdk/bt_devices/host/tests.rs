//! E1 host devices, callback routing and messages must agree across calls.
use super::*;
use crate::direct_sdk::{
    bt_commands::packet::{self, hh},
    checks::NoIo,
    select,
};
use guest_cpu::direct::Session;

const ALIAS: u32 = 0x4000_0000;
const EVENT: u32 = 0x9001_0200;
const BUFFER: u32 = 0x8003_0500;

#[test]
fn a_restored_device_and_reused_handle_do_not_replace_other_slots() {
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    enable(&mut m, HID, 0x8000_1277).unwrap();
    for i in 0..16 {
        let p = FIRST + i * 32;
        initialize(&mut m, p, 0..3, i as u8, 1, 255);
        m.ram_mut(p + 8, 6).unwrap().fill(i as u8);
        register(&mut m, p | ALIAS, 15 - i as u8, 0x8071, 9, 2).unwrap();
        let slot = index(&m, p).unwrap();
        bind(&mut m, (MAP + 15 - i) | ALIAS, slot).unwrap();
        assert_eq!(lookup(&m, 15 - i), Some(i));
        transition(&mut m, p, 3).unwrap();
        assert_eq!(state(&m, p | ALIAS), Some(3));
    }
    m.write_u8((FIRST + 28) | ALIAS, 2).unwrap();
    assert_eq!(state(&m, FIRST), Some(2));
    m.write_u8(MAP | ALIAS, 8).unwrap();
    assert_eq!(lookup(&m, 0), Some(8));
    bind(&mut m, MAP, 4).unwrap();
    assert_eq!(lookup(&m, 0), Some(4));
    assert_eq!(lookup(&m, 1), Some(14));
    m.write_u8(HID + 0x22d, 255).unwrap();
    assert_eq!(open(&mut m, FIRST), Some([256, 15, 9, 0x8071, 2]));
    assert_eq!(byte(&m, HID + 0x22d), Some(0));
    let alias = (HID + 0x225 - 26) | ALIAS;
    assert_eq!(opened(&mut m, alias, HID), Some(0x8001_1277));
    register(&mut m, FIRST + 1, 55, 0, 0, 0).unwrap();
    with_native_state(|h: &mut Host| {
        for (i, d) in h.devices.iter().enumerate() {
            assert_eq!(d.address, [i as u8; 6]);
            assert_eq!((d.handle, d.used, d.index), (15 - i as u8, 1, i as u8));
        }
        assert_eq!(h.control.map[0], 4);
        assert_eq!(h.control.callback, 0x8001_1277);
        assert_eq!(h.devices[0].state, 2);
    })
    .unwrap();
    drop(session);
    let _fresh = Session::start_with_native(&[], false, false, select).unwrap();
    with_native_state(|h: &mut Host| {
        assert!(h.devices.iter().all(|d| d.used == 0));
        assert_eq!(h.control.callback, 0);
    })
    .unwrap();
}

#[test]
fn same_buffer_reloads_replaced_message_fields_and_checks_short_records() {
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.write_u32(EVENT + 2, 0x2233_4455).unwrap();
    hh::enable(&mut m, EVENT, 8, 0x8000_1103).unwrap();
    assert_eq!(hh::enable_callback(&m, EVENT | ALIAS), Some(0x8000_1103));
    hh::add(&mut m, EVENT, 0x9876, 7, 1).unwrap();
    assert_eq!(hh::attributes(&m, EVENT | ALIAS), Some(0x9876));
    m.write_u8(EVENT + 11, 0x99).unwrap();
    hh::post_write(&mut m, EVENT | ALIAS, 0x1234, BUFFER).unwrap();
    assert_eq!(packet::report_layer(&m, EVENT), Some(0x1234));
    assert_eq!(word(&m, EVENT + 2), Some(0x2233_4455));
    assert_eq!(byte(&m, EVENT + 11), Some(0x99));
    m.write_u32(EVENT + 16, BUFFER + 7).unwrap();
    assert_eq!(hh::command(&m, EVENT | ALIAS).unwrap().buffer, BUFFER + 7);
    let data = hh::send(&mut m, EVENT, 0x1704, 3, BUFFER, (EVENT + 8) | ALIAS);
    assert_eq!(data, Some(BUFFER));
    assert_eq!(hh::callback_buffer(&m, EVENT), data);
    m.write_u32((EVENT + 12) | ALIAS, BUFFER + 8).unwrap();
    assert_eq!(hh::callback_buffer(&m, EVENT), Some(BUFFER + 8));
    const END: u32 = 0x8180_0000;
    m.clear_dirty();
    assert!(hh::enable(&mut m, END - 51, 2, 1).is_none());
    assert!(hh::post_write(&mut m, END - 19, 7, 8).is_none());
    assert!(hh::add(&mut m, END - 19, 1, 2, 3).is_none());
    assert!(hh::send(&mut m, EVENT, 1, 2, 3, END - 3).is_none());
    assert!(register(&mut m, END - 24, 1, 2, 3, 4).is_none());
    assert_eq!(m.dirty_pages().next(), None);
    assert_eq!(hh::queue(&mut m, END - 2), Some(()));
    assert_eq!(hh::event(&m, END - 2), Some(0x170e));
    assert_eq!(hh::enable_mask(&m, END - 9), Some(14));
    assert_eq!(hh::sub_event(&m, END - 18), Some(0x170e));
}

#[test]
fn all_sixteen_devices_and_recycled_packets_match_e1_in_one_session() {
    use crate::direct_sdk::checks::check;
    use guest_cpu::Cpu;

    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    const STACK: u32 = 0x8002_0800;
    const HIGH: u32 = 0x803d_0000;
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        for addr in [STACK - 256, HID, EVENT, BUFFER] {
            m.mark_code(addr, 4096).unwrap();
        }
        m.write_u16(BUFFER + 2, 17).unwrap();
        m.write_u16(BUFFER + 4, 6).unwrap();
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let mut blocks = std::collections::HashMap::new();
    for line in std::fs::read_to_string(path).unwrap().lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x801f_de58..0x8020_0124).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        if let Some(run) = select(pc, &words) {
            for mem in [&mut m, &mut oracle] {
                for (i, w) in words.iter().enumerate() {
                    mem.write_u32(pc + 4 * i as u32, *w).unwrap();
                }
            }
            blocks.insert(pc, (words.len(), run));
        }
    }
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut c = Cpu::new();
    for i in 0..16 {
        let p = FIRST + 32 * i;
        let handle = 15 - i;
        let mut step = |pc, inputs: &[(usize, u32)]| {
            let &(count, run) = &blocks[&pc];
            c.pc = pc;
            c.gpr[1] = STACK;
            for &(r, value) in inputs {
                c.gpr[r] = value;
            }
            for mem in [&mut m, &mut oracle] {
                match pc {
                    0x801f_ef38 => mem.write_u8(STACK + 8, handle as u8).unwrap(),
                    0x8020_00cc => mem.ram_mut(p + 8, 6).unwrap().fill(i as u8),
                    0x801f_fb84 => {
                        // The action aliases the device state. The new
                        // state must be published before loading the action.
                        mem.write_u32(0x802f_7030, (p + 20) | ALIAS).unwrap();
                        mem.write_u8(p + 29, 3).unwrap();
                    }
                    0x801f_e6f4 => mem
                        .write_u32((HID + 0x224) | ALIAS, 0x8000_1003 + 4 * i)
                        .unwrap(),
                    0x801f_f140 => mem.write_u32((EVENT + 16) | ALIAS, BUFFER + i).unwrap(),
                    0x801f_f568 => mem.write_u32(STACK + 8, BUFFER | ALIAS).unwrap(),
                    _ => {}
                }
            }
            let mut expected = c.clone();
            m.clear_dirty();
            oracle.clear_dirty();
            for _ in 0..count {
                expected.step(&mut oracle).unwrap();
            }
            assert_eq!(run(&mut c, &mut m), Some(expected.pc), "{pc:x} slot {i}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= count as u64;
            check(&c, &expected, &m, &oracle);
        };
        if i == 0 {
            step(0x801f_f5f4, &[(31, EVENT), (29, 6), (30, 0x8000_1203)]);
            step(0x801f_de94, &[(29, EVENT | ALIAS)]);
            step(0x801f_deb4, &[(31, HIGH | ALIAS)]);
            step(0x801f_df34, &[]);
            step(0x801f_dee0, &[]);
            step(0x801f_df60, &[]);
            step(0x801f_df94, &[]);
            step(0x801f_ff84, &[]);
        }
        step(0x801f_ff98, &[(4, HID | ALIAS), (29, i)]);
        step(
            0x801f_f850,
            &[(31, EVENT), (27, 0xa000 + i), (28, 5), (29, 4)],
        );
        step(0x801f_fd50, &[(3, EVENT | ALIAS)]);
        step(0x801f_ef14, &[(30, p)]);
        step(0x801f_ef20, &[(31, EVENT | ALIAS)]);
        step(0x801f_ef38, &[(31, EVENT), (30, p)]);
        step(
            0x8020_00cc,
            &[
                (26, p | ALIAS),
                (27, handle),
                (28, 0xa000 + i),
                (29, 0),
                (30, 5),
                (31, 4),
            ],
        );
        step(0x801f_ef60, &[(30, p)]);
        step(0x801f_eff0, &[(31, EVENT)]);
        step(0x801f_fd90, &[(0, handle)]);
        step(0x801f_fb08, &[(13, STACK + 0x4ae8), (27, p)]);
        step(0x801f_fb84, &[(28, 0x1704), (27, p | ALIAS)]);
        step(0x801f_fbdc, &[]);
        step(0x801f_e660, &[(29, p)]);
        step(0x801f_e688, &[]);
        step(0x801f_e698, &[]);
        step(0x801f_e6f4, &[(31, HID | ALIAS)]);
        step(0x801f_e710, &[(29, p)]);
        step(0x801f_e784, &[(30, p)]);
        step(0x801f_f04c, &[]);
        step(0x801f_f060, &[(27, i), (29, HID | ALIAS)]);
        step(0x801f_f074, &[]);
        step(0x801f_f080, &[(31, i % 4)]);
        step(0x801f_f0ec, &[(31, 4)]);
        step(0x801f_f7b8, &[(31, EVENT), (29, handle), (30, BUFFER)]);
        step(0x801f_f140, &[(3, p), (4, EVENT | ALIAS)]);
        step(0x801f_f21c, &[]);
        step(0x801f_f250, &[]);
        step(0x801f_f284, &[]);
        step(0x801f_f290, &[]);
        step(0x801f_f2a0, &[]);
        step(
            0x801f_f568,
            &[(3, EVENT), (31, 0x1704), (28, handle), (30, i)],
        );
        step(0x801f_fcc4, &[(3, EVENT | ALIAS)]);
        step(0x801f_fd84, &[(3, EVENT)]);
        step(0x801f_fd90, &[]);
        step(0x801f_fde4, &[(31, p), (30, EVENT)]);
        step(0x801f_e7ec, &[(3, p | ALIAS), (4, EVENT)]);
        step(0x801f_f94c, &[(31, EVENT)]);
    }
}
