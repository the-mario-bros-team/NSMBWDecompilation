//! Exercise the same host objects through C and the runtime projections.
use super::*;
use crate::direct_sdk::{
    acl_link, bt_host::native as acl, bt_reports::native as reports, checks::NoIo, hid_transport,
    select,
};
use guest_cpu::direct::Session;

const LINK: u32 = 0x803d_1bac;
const DEVICE: u32 = 0x803d_4838;
const ALIAS: u32 = 0x4000_0000;

#[test]
fn direct_sdk_invalidates_only_the_touched_slots_even_with_a_stable_loan() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let state = |m: &Mem, p| hid_application(m, p, 5, None, |d, _| &mut d.state);
    let entry = |m: &Mem| hid_control(m, MAP - 4, 5, None, |c, _| &mut c.map[15]);
    let channel = |m: &Mem| hid_transport(m, DEVICE, 5, None, |d| &mut d.link.control);
    let handle = |m: &Mem| acl_link(m, LINK, 5, None, |l, _| &mut l.handle);
    assert_eq!(state(&m, FIRST), Some(0));
    assert_eq!(entry(&m), Some(0));
    assert_eq!(channel(&m), Some(0));
    assert_eq!(handle(&m), Some(0));
    transition(&mut m, FIRST | ALIAS, 3).unwrap();
    bind(&mut m, (MAP + 15) | ALIAS, 9).unwrap();
    reports::control(&mut m, DEVICE | ALIAS, 0x507, 4).unwrap();
    m.write_u16(LINK | ALIAS, 0x889).unwrap();
    acl::active(&m, LINK | ALIAS).unwrap();
    assert_eq!(state(&m, FIRST), Some(3));
    assert_eq!(entry(&m), Some(9));
    assert_eq!(channel(&m), Some(0x507));
    assert_eq!(handle(&m), Some(0x889));

    // A changed byte with no epoch or SDK notification stays invisible
    // until the next loan. A different slot cannot evict this one.
    m.write_u8(FIRST + 28, 4).unwrap();
    transition(&mut m, FIRST + 32, 2).unwrap();
    assert_eq!(state(&m, FIRST | ALIAS), Some(3));
    assert_eq!(
        hid_application(&m, FIRST, 6, None, |d, _| &mut d.state),
        Some(4)
    );
}

#[test]
fn projections_require_a_session_and_a_complete_aligned_table_entry() {
    let m = Mem::new(Box::new(NoIo));
    assert_eq!(
        hid_application(&m, FIRST, 1, None, |d, _| &mut d.used),
        None
    );
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    for p in [
        FIRST - 32,
        FIRST + 8,
        FIRST + 14,
        FIRST + 16 * 32,
        0x817f_fff0,
    ] {
        assert_eq!(hid_application(&m, p, 1, None, |d, _| &mut d.used), None);
    }
    for p in [DEVICE + 16, DEVICE + 16 * 52, FIRST] {
        assert_eq!(hid_transport(&m, p, 1, None, |d| &mut d.used), None);
    }
    for p in [LINK + 2, LINK + 4 * 0x11c, DEVICE] {
        assert_eq!(acl_link(&m, p, 1, None, |l, _| &mut l.active), None);
    }
    assert_eq!(hid_control(&m, MAP, 1, None, |c, _| &mut c.count), None);
}
