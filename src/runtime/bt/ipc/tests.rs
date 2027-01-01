//! IOS callback ordering, guest mirrors, split records and heap arithmetic.
extern crate std;

use super::super::{ios_free, ios_ioctlv_80225770, isfs_func_cb, SDA_IPC_BLOCK_HEAP};
use super::*;
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, Mmio, NullMmio};
use std::{boxed::Box, cell::RefCell, rc::Rc, string::String, vec::Vec};

const BASE: u32 = 0x9001_1000;
const MIRROR: u32 = 0x4000_0000;
const TABLE: u32 = 0x8001_2000;
const OTHER: u32 = 0x8001_2400;

fn session() -> Session {
    Session::start_with_native(&[], false, true, direct_sdk::select).unwrap()
}

#[test]
fn reused_request_keeps_payload_and_reloads_mirrors() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    let mut other = Mem::new(Box::new(NullMmio));
    mem.ram_mut(BASE, 64).unwrap().fill(0xaa);
    platform::with_guest_memory(&mut mem, || unsafe {
        let r = Request(BASE);
        r.initialize(3, 7, 12, 31);
        assert_eq!(
            (r.descriptor(), r.callback(), r.context(), r.reboot()),
            (7, 12, 31, 0)
        );
        assert_eq!(r.result(), 0xaaaa_aaaa);
        for i in 0..5 {
            assert_eq!(r.arg(i), 0xaaaa_aaaa);
            r.set_arg(i, 123 + i as u32);
        }
        platform::write_u32((BASE | MIRROR) as usize + 20, 77);
        assert_eq!(r.arg(2), 77);
        platform::with_guest_memory(&mut other, || {
            assert_eq!(r.arg(2), 0);
            r.set_arg(2, 999);
        });
        assert_eq!(r.arg(2), 77);
        Request(0x817f_fff8).set_result(42);
        assert_eq!(Request(0x817f_fff8).result(), 42);
    });
    assert_eq!(mem.ram(BASE + 44, 20).unwrap(), &[0xaa; 20]);
    assert_eq!(
        direct_sdk::IpcRequest::observe(&mem, BASE).unwrap().args,
        [123, 124, 77, 126, 127]
    );
}

#[test]
fn full_ring_wrapping_counters_and_interrupt_reloads() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        for i in 0..16 {
            assert!(enqueue(BASE + i));
        }
        assert!(!enqueue(42));
        assert_eq!(front(), (0, BASE));
        platform::write_u32(IPC_RING_POP | MIRROR as usize, 15);
        advance(None);
        assert_eq!(front(), (0, BASE));
        advance(Some(6));
        assert_eq!(front(), (7, BASE + 7));
        assert_eq!(counts(), (16, 2));
        platform::write_u32(IPC_ENQUEUED, u32::MAX);
        platform::write_u32(IPC_DEQUEUED, u32::MAX);
        assert!(enqueue(0x1234));
        assert_eq!(counts(), (0, u32::MAX));
        assert!(!enqueue(33));
        advance(Some(15));
        assert_eq!(counts(), (0, 0));
        assert_eq!(front(), (0, 0x1234));
        platform::write_u32(IPC_RING_PUSH, 0x4000_0001);
        assert!(enqueue(0x9876));
        assert_eq!(platform::read_u32(IPC_RING + 4), 0x9876);
    });
}

#[test]
fn device_fields_are_single_operands_of_the_original_width() {
    type Events = Rc<RefCell<Vec<(u32, u32, Option<u32>)>>>;
    struct Device(Events);
    impl Mmio for Device {
        fn read(&mut self, a: u32, width: u32) -> u32 {
            self.0.borrow_mut().push((a, width, None));
            0x53
        }
        fn write(&mut self, a: u32, width: u32, value: u32) {
            self.0.borrow_mut().push((a, width, Some(value)));
        }
    }
    let _session = session();
    let calls = Events::default();
    let mut mem = Mem::new(Box::new(Device(calls.clone())));
    platform::with_guest_memory(&mut mem, || unsafe {
        let base = 0xcc00_0000;
        assert_eq!(FileReply(base).group(), 0x53);
        Completion(base).set_attr(0x45);
        assert_eq!(IoVector(base).translate(), 0x8000_0053);
        Request(base).set_reboot(1);
    });
    assert_eq!(
        calls.borrow().as_slice(),
        &[
            (0xcc00_0004, 2, None),
            (0xcc00_0049, 1, Some(0x45)),
            (0xcc00_0000, 4, None),
            (0xcc00_0000, 4, Some(0x8000_0053)),
            (0xcc00_0028, 4, Some(1)),
        ]
    );
}

struct Runtime {
    mem: Mem,
    flushes: Vec<(u32, u32)>,
}

impl Runtime {
    fn new() -> Self {
        Self {
            mem: Mem::new(Box::new(NullMmio)),
            flushes: Vec::new(),
        }
    }
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
        None
    }

    fn frame_base(&mut self) -> u32 {
        0x8006_0000
    }

    fn call_registers(
        &mut self,
        addr: u32,
        args: &[u32],
        _: &[f64],
    ) -> Result<GuestCallResult, String> {
        match addr {
            0x801a_c470 => {
                self.flushes.push((args[0], args[1]));
                if self.flushes.len() == 1 {
                    self.mem
                        .write_u32((TABLE + 8) | MIRROR, 0x9000_1234)
                        .unwrap();
                    self.mem.write_u32((BASE + 24) | MIRROR, OTHER).unwrap();
                }
            }
            0x801b_1140 | 0x801b_1180 => {}
            _ => panic!("unexpected call {addr:#x}"),
        }
        Ok(GuestCallResult {
            r3: 1,
            r4: 0,
            r5_r10: [0; 6],
            f1: 0.0,
        })
    }

    fn call_frame_with_scratch(
        &mut self,
        _: u32,
        _: &[GuestWord],
        _: &[f64],
        _: &[u8],
        _: &mut [u8],
    ) -> Result<GuestCallResult, String> {
        unreachable!()
    }
}

#[test]
fn vector_flush_can_change_the_entry_and_redirect_the_next_table() {
    let _session = session();
    let mut rt = Runtime::new();
    for (a, v) in [
        (TABLE + 8, 0x8001_3000),
        (TABLE + 12, 4),
        (OTHER, 0x9001_4000),
        (OTHER + 4, 8),
    ] {
        rt.mem.write_u32(a, v).unwrap();
    }
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert_eq!(ios_ioctlv_80225770(BASE, 8, 1, 1, TABLE), 0);
        assert_eq!(IoVector(TABLE + 8).address(), 0x1000_1234);
        assert_eq!(IoVector(OTHER).address(), 0x1001_4000);
        assert_eq!(Request(BASE).arg(3), buffer(TABLE));
    });
    assert_eq!(
        rt.flushes.as_slice(),
        &[(0x8001_3000, 4), (0x9001_4000, 8), (OTHER, 16)]
    );
}

#[test]
fn first_attribute_output_can_replace_the_group_destination() {
    let _session = session();
    let mut rt = Runtime::new();
    platform::with_guest_runtime(&mut rt, || unsafe {
        let c = Completion(BASE);
        c.initialize(0, 0, 3);
        c.set_output(0, (BASE + 0x110) | MIRROR);
        for i in 1..6 {
            c.set_output(i, TABLE + 4 * i as u32);
        }
        let source = BASE as usize + 0x40;
        platform::write_u32(source, OTHER);
        platform::write_u16(source + 4, 0xbeef);
        platform::write_u32(source + 0x46, 0x0102_0304);
        platform::write_u32(SDA_IPC_BLOCK_HEAP, u32::MAX);
        assert_eq!(isfs_func_cb(0, BASE as usize), 0);
        assert_eq!(platform::read_u16(OTHER as usize), 0xbeef);
        assert_eq!(platform::read_u32(TABLE as usize + 4), 0);
        for (i, expected) in [4, 1, 2, 3].into_iter().enumerate() {
            assert_eq!(platform::read_u32(TABLE as usize + 8 + 4 * i), expected);
        }
    });
}

#[test]
fn overflowing_heap_end_rejects_payload_before_reading_the_chunk() {
    let _session = session();
    let mut rt = Runtime::new();
    platform::with_guest_runtime(&mut rt, || unsafe {
        let heap = Heap::slot(0);
        heap.set_start(0x9000_0000);
        heap.set_size(0x8000_0000);
        assert_eq!(ios_free(0, u32::MAX), (-4i32) as u32);
        heap.initialize(BASE, 0x200);
        assert_eq!(
            (heap.start(), heap.size(), heap.head()),
            (BASE, 0x200, BASE)
        );
        assert_eq!(
            (Chunk(BASE).magic(), Chunk(BASE).size()),
            (0xbabe_0000, 0x1f0)
        );
        assert_eq!(Chunk(BASE).padding(32), 16);
    });
}

#[test]
fn profile_uses_the_first_matching_pair_and_preserves_full_tables() {
    use super::super::{
        ip_ci_prof_ack, ip_ci_prof_init, ip_ci_prof_queue_req, ip_ci_prof_reply, IPC_CONTEXT_TABLE,
        IPC_REQUEST_TABLE, SDA_IPC_COMPLETIONS, SDA_IPC_INFLIGHT,
    };
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        ip_ci_prof_init();
        platform::write_u32(IPC_CONTEXT_TABLE | MIRROR as usize, 8);
        for i in 1..32 {
            ip_ci_prof_queue_req(BASE, i);
        }
        ip_ci_prof_queue_req(TABLE, 9);
        ip_ci_prof_ack();
        assert_eq!(platform::read_u32(SDA_IPC_INFLIGHT), 32);
        assert_eq!(platform::read_u32(SDA_IPC_COMPLETIONS), 31);
        assert_eq!(platform::read_u32(IPC_REQUEST_TABLE), 0);
        assert_eq!(platform::read_u32(IPC_CONTEXT_TABLE), 8);
        assert_eq!(platform::read_u32(IPC_REQUEST_TABLE + 124), BASE);
        assert_eq!(platform::read_u32(IPC_CONTEXT_TABLE + 124), 31);
        platform::write_u32((IPC_CONTEXT_TABLE + 8) | MIRROR as usize, 1);
        ip_ci_prof_reply(BASE, 1);
        assert_eq!(platform::read_u32(IPC_REQUEST_TABLE + 4), 0);
        assert_eq!(platform::read_u32(IPC_CONTEXT_TABLE + 4), u32::MAX);
        assert_eq!(platform::read_u32(IPC_REQUEST_TABLE + 8), BASE);
        ip_ci_prof_queue_req(OTHER, 0x41);
        ip_ci_prof_reply(OTHER, 0x42);
        assert_eq!(platform::read_u32(IPC_REQUEST_TABLE + 4), OTHER);
        assert_eq!(platform::read_u32(IPC_CONTEXT_TABLE + 4), 0x41);
    });
    let profile = direct_sdk::IpcProfile::observe(&mem).unwrap();
    assert_eq!(profile.pair(0), (0, 8));
    assert_eq!(profile.pair(1), (OTHER, 0x41));
    assert_eq!(profile.pair(2), (BASE, 1));
}
