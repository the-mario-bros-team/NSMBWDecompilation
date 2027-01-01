//! Scheduling records, field order and the C transition boundaries.
use super::*;
use guest_cpu::direct::Session;
use guest_mem::NullMmio;

#[test]
fn creation_keeps_the_existing_run_links() {
    assert_eq!(core::mem::size_of::<Thread>(), 32);
    assert_eq!(core::mem::size_of::<Queue>(), 8);
    let mut t = Thread {
        queue: 7,
        link_next: 8,
        link_prev: 9,
        ..Thread::default()
    };
    t.initialize(Some((31, 0xfffe)));
    assert_eq!(
        (
            t.state,
            t.attr,
            t.suspend,
            t.priority,
            t.base_priority,
            t.retval
        ),
        (1, 0, 1, 31, 31, u32::MAX)
    );
    t.initialize(None);
    assert_eq!(
        (
            t.state,
            t.attr,
            t.suspend,
            t.priority,
            t.base_priority,
            t.retval
        ),
        (2, 1, 0, 16, 16, u32::MAX)
    );
    assert_eq!((t.queue, t.link_next, t.link_prev), (7, 8, 9));
    assert_eq!(Thread::append(3, 9, 21), (9, 21, 3));
}

#[test]
fn mask_handles_six_bit_counts_and_inherited_priorities_are_signed() {
    for priority in (0..128u32).chain([i32::MIN as u32, u32::MAX]) {
        for value in [0, 1, 0x1234_5678, u32::MAX] {
            let shift = 31u32.wrapping_sub(priority) & 63;
            assert_eq!(
                Thread::run_bit(value, priority),
                ((value as u64) << shift) as u32
            );
        }
    }
    assert_eq!(Thread::inherit(8, -1), -1);
    assert_eq!(Thread::inherit(-1, 8), -1);
    assert_eq!(Thread::inherit(9, 9), 9);
}

#[test]
fn same_session_reloads_mirrored_and_restored_records() {
    let _session = Session::start_with_native(&[], false, true, crate::direct_sdk::select).unwrap();
    let mut mem = Mem::new(Box::new(NullMmio));
    let t = 0x9000_7001;
    let other = t | 0x4000_0000;
    mem.write_u32(t + 0x2c8, 0x0002_0001).unwrap();
    mem.write_u32(t + 0x2d0, 31).unwrap();
    mem.write_u32(t + 0x2e0, t).unwrap();
    let saved = Thread::observe(&mem, t).unwrap();
    assert_eq!(
        (saved.state, saved.attr, saved.priority, saved.link_next),
        (2, 1, 31, t)
    );
    mem.write_u32(other + 0x2d0, u32::MAX).unwrap();
    assert_eq!(Thread::observe(&mem, t).unwrap().priority, -1);
    mem.write_u32(t + 0x2d0, 31).unwrap();
    assert_eq!(Thread::observe(&mem, other), Some(saved));
    mem.write_u32(t + 0x2e8, other).unwrap();
    assert_eq!(Queue::observe(&mem, other + 0x2e8).unwrap().head, other);
    mem.write_u32(other + 0x2fc, 19).unwrap();
    assert_eq!(Active::observe(&mem, t).unwrap().active_next, 19);
    mem.write_u16(t + 0x1a2, 3).unwrap();
    assert_eq!(Context::observe(&mem, other).unwrap().context_state, 3);
    assert!(Thread::observe(&mem, 0x8180_0000 - 0x2d4).is_none());
    assert!(Queue::observe(&mem, 0xcc00_0000).is_none());
}
