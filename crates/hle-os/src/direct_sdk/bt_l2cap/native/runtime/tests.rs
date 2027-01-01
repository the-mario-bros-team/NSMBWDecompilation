//! Direct Broadcom calls and native runtime loans share physical E1 slots.
use super::*;
use crate::direct_sdk::bt_l2cap::native;
use crate::direct_sdk::{bt_commands::packet::l2cap, checks::NoIo, select};
use guest_cpu::direct::Session;

const ALIAS: u32 = 0x4000_0000;

#[test]
fn callbacks_and_direct_calls_replace_the_current_loan() {
    let mut m = Mem::new(Box::new(NoIo));
    let l = LINKS + 3 * 92;
    let c = CHANNELS + 9 * 124;
    let s = SERVICES + 7 * 44;
    assert!(channel(&m, c, 0, false, |_, _| ()).is_none());
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let handle = |m: &Mem, p, e| link(m, p, e, false, |r, _| r.handle).unwrap();
    assert_eq!(handle(&m, l, 1), 0);
    m.write_u16(l + 40, 0x23).unwrap();
    assert_eq!(handle(&m, l | ALIAS, 1), 0);
    assert_eq!(handle(&m, l | ALIAS, 2), 0x23);
    native::set_handle(&mut m, l, 0x568).unwrap();
    assert_eq!(handle(&m, l | ALIAS, 2), 0x568);

    assert_eq!(channel(&m, c, 2, false, |v, _| v.remote_id), Some(0));
    native::connect(&mut m, c | ALIAS, 0x1a, s, 0x42).unwrap();
    assert_eq!(
        channel(&m, c, 2, false, |v, _| (
            v.remote_id,
            v.service,
            v.remote_cid
        )),
        Some((0x1a, s, 0x42))
    );
    assert_eq!(service(&m, s, 2, false, |r| r.active), Some(0));
    native::claim(&mut m, s | ALIAS, 0x13).unwrap();
    assert_eq!(
        service(&m, s, 2, false, |r| (r.active, r.psm)),
        Some(allocate(0x13))
    );
    m.write_u8(l + 49, 0xff).unwrap();
    m.write_u8(c + 53, 0xbb).unwrap();
    assert_eq!(native::request(&mut m, c, l), 255);
    assert_eq!(link(&m, l, 2, false, |v, _| v.id), Some(0));
    assert_eq!(channel(&m, c, 2, false, |v, _| v.local_id), Some(0));
    assert!(link(&m, l + 1, 2, false, |_, _| ()).is_none());
    assert!(channel(&m, c + 124, 2, false, |_, _| ()).is_none());
    assert!(service(&m, s + 44, 2, false, |_| ()).is_none());
    assert!(application(&m, 0x817f_fffc, 2, false, |_| ()).is_none());
}

#[test]
fn application_and_service_observe_both_directions_of_registration() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let gap = 0x803d_43c4;
    for i in 0..10 {
        m.write_u32(gap + i * 4, 0x80100000 + i).unwrap();
    }
    let table = application(&m, gap | ALIAS, 5, false, |a| *a).unwrap();
    assert_eq!(service(&m, SERVICES, 5, false, |r| r.api), Some([0; 10]));
    assert_eq!(native::install(&mut m, SERVICES, gap), Some(table[8]));
    assert_eq!(application(&m, SERVICES + 4, 5, false, |v| *v), Some(table));
    m.write_u32((SERVICES | ALIAS) + 36, 0x8012_3456).unwrap();
    application(&m, SERVICES + 4, 5, true, |_| ()).unwrap();
    assert_eq!(
        service(&m, SERVICES, 6, false, |r| r.api[8]),
        Some(0x8012_3456)
    );
    assert_eq!(native::callback(&m, SERVICES, 36), Some(0x8012_3456));
    assert_eq!(application(&m, gap, 6, false, |v| *v), Some(table));
}

#[test]
fn signal_prefix_and_psm_rule_match_the_direct_paths() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let p = 0x9000_1001;
    for psm in 0..=u16::MAX {
        assert_eq!(valid_psm(u32::from(psm)), psm & 0x101 == 1);
    }
    for handle in [0, 1, 0x0fff, 0x2000, 0xffff] {
        for len in [0, 1, 255, 256, 0xfff4, 0xfffc, 0xffff] {
            let (offset, total, wire) = signal_header(handle, len, 4, 0xd1);
            assert_eq!((offset, total), (0, len.wrapping_add(12)));
            assert_eq!(&wire[..2], &(handle | 0x2000).to_le_bytes());
            assert_eq!(&wire[2..4], &len.wrapping_add(8).to_le_bytes());
            assert_eq!(&wire[4..6], &len.wrapping_add(4).to_le_bytes());
            assert_eq!(&wire[6..10], &[1, 0, 4, 0xd1]);
            assert_eq!(&wire[10..], &len.to_le_bytes());
            l2cap::signal(&mut m, p, handle, len, 4, 0xd1).unwrap();
            assert_eq!(m.ram(p + 8, 12).unwrap(), &wire);
        }
    }
}
