//! Host ABI, request publication and overlapping destinations.
use super::*;
use crate::direct_sdk::{checks::NoIo, select, IpcQueue};
use guest_cpu::direct::Session;

#[test]
fn ogws_layouts_and_nullable_buffers() {
    use std::mem::{offset_of, size_of};
    assert_eq!(size_of::<Request>(), 44);
    assert_eq!(offset_of!(Request, callback), 32);
    assert_eq!(offset_of!(Request, reboot), 40);
    assert_eq!(size_of::<IpcQueue>(), 80);
    assert_eq!(offset_of!(IpcQueue, slots), 16);
    assert_eq!(buffer(0), 0);
    assert_eq!(buffer(0x8000_0000), 0);
    assert_eq!(buffer(0x9000_0010), 0x1000_0010);
    assert_eq!(buffer(0x1000_0010), 0x9000_0010);
    let mut q = IpcQueue {
        write: u32::MAX,
        ..Default::default()
    };
    assert_eq!(q.enqueue(42), None);
    assert_eq!(q.submitted, 0);
}

#[test]
fn publication_preserves_result_arguments_and_thread_queue() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let p = 0x9000_1000;
    let out = 0x8000_1020;
    m.write_u32(out, p).unwrap();
    for i in 0..16 {
        m.write_u32(p + 4 * i, 100 + i).unwrap();
    }
    let request = Request::new(6, 8, 12, 14);
    assert_eq!(request.publish(&mut m, p, out), Some(p));
    assert_eq!(
        Request::observe(&m, p),
        Some(Request {
            command: 6,
            descriptor: 8,
            callback: 12,
            argument: 14,
            reboot: 0,
            result: 101,
            args: [103, 104, 105, 106, 107],
        })
    );
    for i in 11..16 {
        assert_eq!(word(&m, p + 4 * i), Some(100 + i));
    }
    m.raw_write_u32(p | 0x4000_0000, 4);
    assert_eq!(Request::observe(&m, p).unwrap().command, 4);
    assert_eq!(Request::observe(&m, p | 0x4000_0000).unwrap().command, 4);
    assert_eq!(
        with_native_state(|bank: &mut Bank<Request, 44>| bank.next),
        Some(1)
    );
}

#[test]
fn callback_store_can_redirect_the_next_destination_or_decline() {
    let mut m = Mem::new(Box::new(NoIo));
    let p = 0x8000_2000;
    let alias = (p + 32) | 0x4000_0000;
    let redirected = 0x9000_4000;
    m.write_u32(p + 32, p).unwrap();
    assert_eq!(
        Request::new(1, 0, 0xcc00_0000, 99).publish(&mut m, p, alias),
        None
    );
    assert_eq!(word(&m, alias), Some(p));
    let r = Request::new(5, 10, redirected, 99);
    assert_eq!(r.publish(&mut m, p, alias), Some(redirected));
    assert_eq!(word(&m, redirected + 36), Some(99));
    assert_eq!(word(&m, p + 36), Some(0));
    assert_eq!(word(&m, p + 8), Some(10));
}
