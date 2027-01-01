//! Completed and active reports can point to the same physical controller
//! through two different RAM mirrors at consecutive interrupt boundaries.
use super::*;
use crate::direct_sdk::{
    checks::{check, NoIo},
    select,
};
use guest_cpu::{direct::Session, Cpu};

const CONTROL: u32 = 0x9000_1003;
const ALIAS: u32 = CONTROL | 0x4000_0000;

fn state(m: &Mem, control: u32) -> Input {
    let key = m.view().offset(control, 0x986).unwrap();
    with_native_state(|channels: &mut Channels| {
        channels
            .ports
            .iter()
            .flatten()
            .find(|(k, _)| *k == key)
            .unwrap()
            .1
    })
    .unwrap()
}

#[test]
fn completed_report_and_radio_follow_callback_edits() {
    assert_eq!(std::mem::size_of::<Input>(), 12);
    assert_eq!(std::mem::offset_of!(Input, copies), 4);
    assert_eq!(std::mem::offset_of!(Input, same_dpd), 10);
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(CONTROL, 0x986).unwrap();
    for channel in 0..4 {
        let control = CONTROL + channel * 0x1000;
        m.write_u8(control + SENSITIVITY, 75 + channel as u8)
            .unwrap();
        assert_eq!(copy_out(&mut m, control), Some(0));
        assert_eq!(sample(&m, control), Some((75 + channel as u8, 1)));
    }
    assert_eq!(select_buffer(&mut m, CONTROL, None), Some(1));
    m.write_u8(ALIAS + SELECTOR, 0xff).unwrap();
    assert_eq!(index(&m, CONTROL, true), Some(255));
    assert_eq!(index(&m, ALIAS, false), Some(0));
    assert_eq!(select_buffer(&mut m, ALIAS, None), Some(0));
    m.write_u16(ALIAS + COPIES, u16::MAX).unwrap();
    assert_eq!(copy_out(&mut m, CONTROL), Some(u16::MAX));
    assert_eq!(state(&m, ALIAS).copies, 0);
    m.write_u16(ALIAS + COPIES, 2).unwrap();
    assert_eq!(sample(&m, CONTROL), Some((75, 2)));
    m.write_u8(ALIAS + QUALITY, 1).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(publish(&mut m, CONTROL, 77), Some(1));
    assert_eq!(m.code_epoch(), epoch + 2);
    assert_eq!(sample(&m, ALIAS), Some((77, 0)));
    m.write_u8(ALIAS + DURATION, 255).unwrap();
    assert_eq!(dwell(&mut m, CONTROL), Some((255, 0)));
    m.write_u8(CONTROL + DURATION, 19).unwrap();
    assert_eq!(dwell(&mut m, ALIAS), Some((19, 20)));
    quality(&mut m, CONTROL, true, 0).unwrap();
    assert_eq!(m.ram(ALIAS + QUALITY, 2).unwrap(), [0, 0]);
    let p = state(&m, CONTROL);
    assert_eq!(
        (p.index, p.quality, p.duration, p.sensitivity, p.copies),
        (0, 0, 0, 77, 0)
    );
    for channel in 1..4 {
        let p = state(&m, CONTROL + channel * 0x1000);
        assert_eq!((p.sensitivity, p.copies), (75 + channel as u8, 1));
    }
    drop(session);
    let _next = Session::start_with_native(&[], false, true, select).unwrap();
    with_native_state(|r: &mut Channels| assert!(r.ports.iter().all(Option::is_none))).unwrap();
}

#[test]
fn short_controller_does_not_publish_a_partial_sample() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let control = 0x8180_0000 - COPIES - 1;
    m.write_u8(control + SENSITIVITY, 99).unwrap();
    m.clear_dirty();
    assert_eq!(publish(&mut m, control, 0), None);
    assert_eq!(copy_out(&mut m, control), None);
    assert_eq!(m.read_u8(control + SENSITIVITY).unwrap(), 99);
    assert!(m.dirty_pages().next().is_none());
    assert_eq!(select_buffer(&mut m, control, None), Some(1));
    assert_eq!(index(&m, control, false), Some(0));
    assert_eq!(select_buffer(&mut m, 0xcc00_0000, None), None);
    with_native_state(|r: &mut Channels| assert!(r.ports.iter().all(Option::is_none))).unwrap();
}

#[test]
fn filter_and_combo_wrap_at_the_guest_store() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    for (index, (value, period)) in [
        (0, 0),
        (65535, 0),
        (65535, 3),
        (65534, 65535),
        (65535, 65535),
        (8, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let dpd = index % 2 == 0;
        let addr = CONTROL + if dpd { 0x900 } else { 0x8fe };
        m.write_u16(addr, value).unwrap();
        let next = u32::from(value) + 1;
        let r = next.checked_rem(u32::from(period)).unwrap_or(next) as u16;
        assert_eq!(decay(&mut m, ALIAS, dpd, period), Some((next, r.into())));
        let p = state(&m, CONTROL);
        assert_eq!(if dpd { p.same_dpd } else { p.same_acc }, r);
        assert_eq!(m.read_u16(addr).unwrap(), r);
    }
    m.write_u16(CONTROL + 0x912, 65530).unwrap();
    assert_eq!(combine(&mut m, ALIAS, 10), Some(4));
    assert_eq!(state(&m, CONTROL).combo, 4);
}

#[test]
fn input_dispatch_matches_cpu_with_a_live_session() {
    use crate::direct_sdk::{checks::recorded, Native};
    const PCS: [u32; 9] = [
        0x801d_e05c,
        0x801d_e128,
        0x801d_e30c,
        0x801d_e988,
        0x801d_ea0c,
        0x801d_f70c,
        0x801e_1cc0,
        0x801e_1da0,
        0x801e_6cb8,
    ];
    fn memory() -> Mem {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(CONTROL, 0x986).unwrap();
        m
    }

    fn compare_block(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
        for v in [0u16, 1, 2, 254, 255, 600, 601, 65535] {
            let mut c = Cpu::new();
            c.pc = pc;
            c.gpr[3] = ALIAS;
            c.gpr[4] = CONTROL + 0xa0;
            c.gpr[5] = ALIAS + 0x40;
            c.gpr[7] = CONTROL;
            c.gpr[8] = v.into();
            c.gpr[13] = 0x8000_7000;
            c.gpr[27] = CONTROL;
            c.gpr[28] = v.into();
            c.gpr[29] = CONTROL;
            c.gpr[31] = ALIAS;
            for mem in [&mut *m, &mut *oracle] {
                mem.write_u32(CONTROL, CONTROL).unwrap();
                mem.write_u16(CONTROL + 0xa0, v).unwrap();
                mem.write_u16(CONTROL + 0x40, 1).unwrap();
                mem.write_u8(CONTROL + SELECTOR, v as u8).unwrap();
                mem.write_u16(CONTROL + COPIES, v).unwrap();
                mem.write_u16(CONTROL + 0x912, v).unwrap();
                mem.write_u16(CONTROL + 0x8fe, v).unwrap();
                mem.write_u16(CONTROL + 0x900, !v).unwrap();
                mem.write_u16(c.gpr[13] - 0x5e80, v % 3).unwrap();
                mem.write_u16(c.gpr[13] - 0x5e7e, v % 17).unwrap();
                mem.clear_dirty();
            }
            let mut expected = c.clone();
            for _ in 0..len {
                expected.step(oracle).unwrap();
            }
            assert_eq!(run(&mut c, m), Some(expected.pc), "{pc:x} {v}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&c, &expected, m, oracle);
        }
    }

    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    recorded(
        PCS[0]..PCS[8] + 4,
        PCS.len(),
        memory,
        |pc, words| {
            if PCS.contains(&pc) {
                select(pc, words)
            } else {
                None
            }
        },
        compare_block,
    );
}

#[test]
fn reset_keeps_filter_and_radio_clock_boundaries_separate() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(CONTROL, 0x986).unwrap();
    combine(&mut m, CONTROL, 600).unwrap();
    decay(&mut m, CONTROL, false, 10).unwrap();
    decay(&mut m, CONTROL, true, 8).unwrap();
    copy_out(&mut m, CONTROL).unwrap();
    connected(&mut m, CONTROL);
    assert_eq!(reset_filter(&m, ALIAS), (0, 0, 0));
    let before = state(&m, CONTROL);
    assert_eq!((before.sensitivity, before.copies), (100, 1));
    let epoch = m.code_epoch();
    reset_radio(&mut m, ALIAS, 0);
    assert_eq!(m.code_epoch(), epoch + 6);
    assert_eq!(
        state(&m, CONTROL),
        Input {
            quality: 1,
            ..Input::default()
        }
    );
    reset_radio(&mut m, ALIAS, 0x1234);
    let p = state(&m, CONTROL);
    assert_eq!((p.duration, p.sensitivity, p.copies), (0x34, 0x34, 0x1234));
    assert_eq!(sample(&m, CONTROL), Some((0x34, 0x1234)));
    connected(&mut m, CONTROL);
    assert_eq!(sample(&m, ALIAS), Some((100, 0x1234)));
}
