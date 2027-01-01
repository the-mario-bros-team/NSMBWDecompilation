//! GKI's eight wait timers and the countdown and reload for timers 0 and 1.
//! Startup is split partway through task five. The second block can be
//! resumed alone with a different fill value or destination.
use super::{word, Mem, GKI, HIGH};
use guest_cpu::direct::with_native_state;

const BASE: u32 = GKI + HIGH;
const TABLE: u32 = BASE - 0x77c0;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Tasks {
    until_expiry: u32,
    original: u32,
    slots: [[u32; 8]; 5],
}

unsafe extern "C" {
    fn ogws_gki_timers_init(tasks: &mut Tasks);
    fn ogws_gki_stop_timer1(tasks: &mut Tasks, id: u8);
}

fn tasks(mut op: impl FnMut(&mut Tasks)) -> Tasks {
    let update = |t: &mut Tasks| {
        op(t);
        *t
    };
    with_native_state(update).unwrap_or_else(|| {
        let mut local = Tasks::default();
        op(&mut local);
        local
    })
}

fn fill(m: &mut Mem, base: u32, range: std::ops::Range<usize>, values: &Tasks) -> Option<()> {
    let addr = |i: usize| {
        base.wrapping_sub(0x77c0)
            .wrapping_add(((i % 5) * 32 + (i / 5) * 4) as u32)
    };
    for i in range.clone() {
        m.ram(addr(i), 4)?;
    }
    for i in range {
        m.write_u32(addr(i), values.slots[i % 5][i / 5]).unwrap();
    }
    Some(())
}

pub(super) fn init(m: &mut Mem) -> Option<()> {
    m.ram(TABLE - 8, 168)?;
    // SAFETY: C initializes all five arrays in this session's host record.
    let t = tasks(|t| unsafe { ogws_gki_timers_init(t) });
    m.write_u32(TABLE - 8, t.until_expiry).unwrap();
    m.write_u32(TABLE - 4, t.original).unwrap();
    fill(m, BASE, 0..26, &t)
}

pub(super) fn finish(m: &mut Mem, base: u32, v: u32) -> Option<()> {
    let mut values = Tasks::default();
    if base == BASE {
        values = tasks(|t| {
            for i in 26..40 {
                t.slots[i % 5][i / 5] = v;
            }
        });
    } else {
        values.slots = [[v; 8]; 5];
    }
    fill(m, base, 26..40, &values)
}

pub(super) fn stop(m: &mut Mem, id: u8) -> Option<u32> {
    let base = BASE + u32::from(id) * 4;
    let i = usize::from(id);
    let timer = base - 0x7760;
    m.ram(timer, 36)?;
    let (reload, count) = if i < 8 {
        let old = (word(m, timer + 32)?, word(m, timer)?);
        let t = tasks(|t| {
            t.slots[4][i] = old.0;
            t.slots[3][i] = old.1;
            // SAFETY: both indices are in range and C retains no pointers.
            unsafe { ogws_gki_stop_timer1(t, id) };
        });
        (t.slots[4][i], t.slots[3][i])
    } else {
        // Invalid task IDs still perform the two original ABI writes.
        (0, 0)
    };
    m.write_u32(timer + 32, reload).unwrap();
    m.write_u32(timer, count).unwrap();
    Some(base)
}

#[test]
fn split_startup_and_stop_only_change_the_expected_slots() {
    use crate::direct_sdk::{checks::NoIo, gki_records::select};
    use guest_cpu::direct::Session;
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let slot = |i: u32| TABLE + (i % 5) * 32 + (i / 5) * 4;
    for i in 0..40 {
        m.write_u32(slot(i), 17).unwrap();
    }
    init(&mut m).unwrap();
    for i in 0..40 {
        assert_eq!(word(&m, slot(i)), Some(if i < 26 { 0 } else { 17 }));
    }
    m.write_u32(slot(25), 123).unwrap();
    finish(&mut m, BASE, 55).unwrap();
    assert_eq!(word(&m, slot(25)), Some(123));
    for i in 26..40 {
        assert_eq!(word(&m, slot(i)), Some(55));
    }
    for id in 0..8 {
        let offset = 5 * u32::from(id);
        for i in 1..5 {
            m.write_u32(slot(offset + i), i).unwrap();
        }
        stop(&mut m, id).unwrap();
        for i in 1..5 {
            assert_eq!(word(&m, slot(offset + i)), Some(if i < 3 { i } else { 0 }));
        }
        let t = tasks(|_| {});
        assert_eq!((t.slots[3][id as usize], t.slots[4][id as usize]), (0, 0));
    }
}
