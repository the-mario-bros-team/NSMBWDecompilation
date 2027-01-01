//! DVD record and callback ordering against live guest memory.
extern crate std;

use super::super::{
    dvd_fast_open_801ca990, dvd_queue_insert_801cfab0, dvd_queue_list_init_801cfa70,
    dvd_queue_pop_801cfb20, DVD_QUEUE_HEADS, SDA_DVD_FST, SDA_DVD_FST_COUNT, SDA_DVD_SECTOR_SHIFT,
};
use super::*;
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, Mmio, NullMmio};
use std::{boxed::Box, cell::RefCell, rc::Rc, string::String, vec::Vec};

const BASE: usize = 0x9000_3000;
const TABLE: usize = 0x8000_8000;
const MIRROR: usize = 0x4000_0000;

fn session() -> Session {
    Session::start_with_native(&[], false, true, direct_sdk::select).unwrap()
}

#[test]
fn open_offset_store_can_redirect_the_file_table() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        platform::write_u32(SDA_DVD_FST_COUNT, 2);
        platform::write_u32(SDA_DVD_FST, TABLE as u32);
        platform::write_u32(TABLE + 12 + 4, BASE as u32);
        platform::write_u32(TABLE + 12 + 8, 99);
        platform::write_u32(BASE + 12 + 8, 123);
        let info = (SDA_DVD_FST - 48) | MIRROR;
        assert_eq!(dvd_fast_open_801ca990(1, info), 1);
        assert_eq!(File::at(info).offset(), BASE as u32);
        assert_eq!(File::at(info).size(), 123);
    });
}

#[test]
fn open_uses_six_shift_bits_and_preserves_the_command_links() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        platform::write_u32(SDA_DVD_FST_COUNT, 1);
        platform::write_u32(SDA_DVD_FST, TABLE as u32);
        platform::write_u32(TABLE + 4, 0x8444_2220);
        platform::write_u32(TABLE + 8, 0x800);
        Links::at(BASE).set_next(77);
        for shift in 0..128u32 {
            platform::write_u32(SDA_DVD_SECTOR_SHIFT, shift);
            assert_eq!(dvd_fast_open_801ca990(0, BASE), 1);
            let file = File::at(BASE | MIRROR);
            assert_eq!(
                file.offset(),
                0x8444_2220u32.checked_shr(shift & 63).unwrap_or(0)
            );
            assert_eq!(file.size(), 0x800);
            assert_eq!(Links::at(BASE).next(), 77);
        }
    });
}

#[test]
fn inquiry_keeps_offset_and_the_two_callbacks_are_independent() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        let cmd = Command::at(BASE);
        cmd.prepare(0x9000_4000, Some((65, 27)), 0x1234);
        let file = File::at(BASE | MIRROR);
        file.set_callback(99);
        cmd.set_transfer_size(77);
        cmd.set_transferred(65);
        cmd.prepare(0x9000_8000, None, 0x4567);
        assert_eq!((cmd.command(), cmd.length(), cmd.offset()), (14, 32, 27));
        assert_eq!((cmd.transfer_size(), cmd.transferred()), (77, 0));
        assert_eq!(cmd.callback(), 0x4567);
        assert_eq!(file.callback(), 99);
        let words = file.words();
        for (i, value) in words.into_iter().enumerate() {
            assert_eq!(value, platform::read_u32(BASE + 4 * i));
        }
        platform::write_u32(BASE + 60, 0x123);
        let fst = FstBuffer::at(BASE);
        assert_eq!((fst.address(), fst.capacity()), (99, 0x123));
    });
}

#[test]
fn short_command_and_device_operations_are_single_words() {
    type Events = Rc<RefCell<Vec<(u32, u32, Option<u32>)>>>;
    struct Device(Events);
    impl Mmio for Device {
        fn read(&mut self, addr: u32, width: u32) -> u32 {
            self.0.borrow_mut().push((addr, width, None));
            33
        }
        fn write(&mut self, addr: u32, width: u32, value: u32) {
            self.0.borrow_mut().push((addr, width, Some(value)));
        }
    }
    let _session = session();
    let calls = Events::default();
    let mut mem = Mem::new(Box::new(Device(calls.clone())));
    platform::with_guest_memory(&mut mem, || unsafe {
        let cmd = Command::at(0x8180_0000 - 16);
        cmd.set_state(u32::MAX);
        assert_eq!(cmd.state(), u32::MAX);
        assert_eq!(File::at(0xcc00_0000).callback(), 33);
        Links::at(0xcc00_0000).set_prev(77);
        assert_eq!(Command::at(0xcc00_0000).length(), 33);
    });
    assert_eq!(
        calls.borrow().as_slice(),
        &[
            (0xcc00_0038, 4, None),
            (0xcc00_0004, 4, Some(77)),
            (0xcc00_0014, 4, None)
        ]
    );
}

struct Runtime {
    mem: Mem,
    msr: u32,
    restored: Vec<(u32, u32)>,
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
        None
    }

    fn call_registers(
        &mut self,
        addr: u32,
        args: &[u32],
        _: &[f64],
    ) -> Result<GuestCallResult, String> {
        let old = self.msr;
        match addr {
            0x801a_9b20 => {}
            0x801a_9b30 => {
                self.msr = args[0];
                if self.msr & 0x8000 != 0 {
                    self.restored.push((
                        self.mem.read_u32(BASE as u32).unwrap(),
                        self.mem.read_u32(BASE as u32 + 4).unwrap(),
                    ));
                }
            }
            _ => panic!("unexpected call {addr:#x}"),
        }
        Ok(GuestCallResult {
            r3: old,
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
fn queue_rereads_an_aliased_tail_and_clears_links_after_restore() {
    let _session = session();
    let mut rt = Runtime {
        mem: Mem::new(Box::new(NullMmio)),
        msr: 0x8000,
        restored: Vec::new(),
    };
    platform::with_guest_runtime(&mut rt, || unsafe {
        dvd_queue_list_init_801cfa70();
        let queue = Links::at(DVD_QUEUE_HEADS);
        queue.set_prev((DVD_QUEUE_HEADS | MIRROR) as u32 + 4);
        assert_eq!(dvd_queue_insert_801cfab0(0, BASE), 1);
        assert_eq!(Links::at(BASE).prev(), BASE as u32);
        dvd_queue_list_init_801cfa70();
        assert_eq!(dvd_queue_insert_801cfab0(0, BASE), 1);
        assert_eq!(dvd_queue_pop_801cfb20(), BASE);
        assert_eq!((Links::at(BASE).next(), Links::at(BASE).prev()), (0, 0));
    });
    let head = DVD_QUEUE_HEADS as u32;
    assert_eq!(rt.restored.last(), Some(&(head, head)));
}
