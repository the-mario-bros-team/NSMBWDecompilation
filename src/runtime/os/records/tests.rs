//! OS thread and mutex ordering at interrupt, sleep and wake boundaries.
extern crate std;

use super::super::{
    init_mutex, lock_mutex, os_unlock_all_mutex, priority_from_mutexes, queue_insert_desc,
    run_queue_remove, sda, try_lock_mutex, CURRENT_THREAD, READY_MASK,
};
use super::*;
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, Mmio, NullMmio};
use std::{boxed::Box, cell::RefCell, rc::Rc, string::String, vec::Vec};

const TASK: u32 = 0x9000_2000;
const OTHER: u32 = 0x8000_4000;
const LOCK: u32 = 0x8000_8000;
const NEXT: u32 = LOCK + 0x40;
const MIRROR: u32 = 0x4000_0000;

fn session() -> Session {
    Session::start_with_native(&[], false, true, direct_sdk::select).unwrap()
}

#[test]
fn inherited_priority_uses_only_queue_heads_and_reloads_mirrors() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        let t = Thread::at(TASK as usize);
        t.set_base_priority(14);
        t.set_mutex_head(LOCK);
        Mutex::at(LOCK as usize).set_next(NEXT);
        Queue::at(NEXT as usize).set_head(OTHER);
        Thread::at(OTHER as usize).set_priority(8);
        assert_eq!(priority_from_mutexes(TASK as usize), 8);
        platform::write_u32(((OTHER | MIRROR) + 0x2d0) as usize, u32::MAX);
        assert_eq!(priority_from_mutexes(TASK as usize), -1);
        platform::write_u32((NEXT | MIRROR) as usize, 0);
        assert_eq!(priority_from_mutexes(TASK as usize), 14);
    });
}

#[test]
fn equal_priorities_keep_fifo_and_only_the_last_removal_clears_the_bit() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        let q = Queue::at(LOCK as usize);
        platform::write_u32(sda(READY_MASK), u32::MAX);
        for task in [TASK, OTHER] {
            let t = Thread::at(task as usize);
            t.set_priority(7);
            t.set_queue(LOCK);
            queue_insert_desc(LOCK as usize, task as usize);
        }
        assert_eq!((q.head(), q.tail()), (TASK, OTHER));
        run_queue_remove(TASK as usize);
        assert_eq!((q.head(), q.tail()), (OTHER, OTHER));
        assert_eq!(Thread::at(OTHER as usize).link_prev(), 0);
        assert_eq!(platform::read_u32(sda(READY_MASK)), u32::MAX);
        run_queue_remove(OTHER as usize);
        assert_eq!((q.head(), q.tail()), (0, 0));
        assert_eq!(platform::read_u32(sda(READY_MASK)), !(1 << 24));
    });
}

#[test]
fn devices_and_short_records_keep_the_exact_access_width_and_order() {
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
        let t = Thread::at(0x8180_0000 - 0x2ca);
        t.set_state(8);
        assert_eq!(t.state(), 8);
        let device = Thread::at(0xcc00_0000);
        assert_eq!(device.attr(), 33);
        device.set_state(2);
        Mutex::at(0xcc00_0000).acquire(Some(TASK));
    });
    assert_eq!(
        calls.borrow().as_slice(),
        &[
            (0xcc00_02ca, 2, None),
            (0xcc00_02c8, 2, Some(2)),
            (0xcc00_000c, 4, None),
            (0xcc00_0008, 4, Some(TASK)),
            (0xcc00_000c, 4, Some(34))
        ]
    );
}

struct Runtime {
    mem: Mem,
    calls: Vec<u32>,
    wakes: Vec<(u32, u32, u32)>,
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
        self.calls.push(addr);
        let result = match addr {
            0x801b_1140 => 1,
            0x801b_4b30 => TASK,
            0x801b_1180 => {
                assert_eq!(args[0], 1);
                0
            }
            0x801b_4e50 => {
                assert_eq!(&args[..2], &[OTHER, 11]);
                assert_eq!(self.mem.read_u32(TASK + 0x2f0), Ok(LOCK));
                0
            }
            0x801b_5c90 => {
                assert_eq!(args[0], LOCK);
                self.mem.write_u32((LOCK | MIRROR) + 8, 0).unwrap();
                self.mem.write_u32(TASK + 0x2f8, NEXT).unwrap();
                0
            }
            0x801b_5d80 => {
                let lock = args[0];
                assert_eq!(self.mem.read_u32(lock + 8), Ok(0));
                assert_eq!(self.mem.read_u32(lock + 12), Ok(0));
                self.wakes.push((
                    lock,
                    self.mem.read_u32(TASK + 0x2f4).unwrap(),
                    self.mem.read_u32(TASK + 0x2f8).unwrap(),
                ));
                0
            }
            _ => panic!("unexpected call {addr:#x}"),
        };
        Ok(GuestCallResult {
            r3: result,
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

fn runtime() -> Runtime {
    let mut mem = Mem::new(Box::new(NullMmio));
    mem.write_u32(CURRENT_THREAD as u32, OTHER).unwrap();
    Runtime {
        mem,
        calls: Vec::new(),
        wakes: Vec::new(),
    }
}

#[test]
fn lock_retries_after_sleep_and_uses_the_thread_returned_by_the_sdk() {
    let _session = session();
    let mut rt = runtime();
    platform::with_guest_runtime(&mut rt, || unsafe {
        init_mutex(LOCK as usize);
        let t = Thread::at(TASK as usize);
        t.set_priority(11);
        let lock = Mutex::at(LOCK as usize);
        lock.set_owner(OTHER);
        lock_mutex(LOCK as usize);
        assert_eq!((lock.owner(), lock.count(), lock.prev()), (TASK, 1, NEXT));
        assert_eq!(Mutex::at(NEXT as usize).next(), LOCK);
        assert_eq!((t.wait_mutex(), t.mutex_tail()), (0, LOCK));
    });
    assert_eq!(
        rt.calls,
        [
            0x801b_1140,
            0x801b_4b30,
            0x801b_4e50,
            0x801b_5c90,
            0x801b_1180
        ]
    );
}

#[test]
fn recursive_try_lock_does_not_relink_and_exit_wakes_after_unlinking() {
    let _session = session();
    let mut rt = runtime();
    platform::with_guest_runtime(&mut rt, || unsafe {
        for lock in [LOCK, NEXT, LOCK] {
            assert_eq!(try_lock_mutex(lock as usize), 1);
        }
        let first = Mutex::at(LOCK as usize);
        assert_eq!((first.count(), first.next(), first.prev()), (2, NEXT, 0));
        os_unlock_all_mutex(TASK as usize);
        assert_eq!(Mutex::at(NEXT as usize).prev(), 0);
    });
    assert_eq!(rt.wakes, [(LOCK, NEXT, NEXT), (NEXT, 0, 0)]);
}
