//! E1 thread and mutex fields. Keep scalar guest stores ordered even when
//! the preceding load came from a complete native record. Only RAM can
//! supply a whole record. Short mappings and devices keep the original width.
use crate::platform;
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk;

#[cfg(all(test, feature = "guest-memory"))]
mod tests;

#[derive(Clone, Copy)]
pub(super) struct Thread(u32);
#[derive(Clone, Copy)]
pub(super) struct Queue(u32);
#[derive(Clone, Copy)]
pub(super) struct Mutex(u32);

macro_rules! fields {
    ($view:ident, $host:ident, $ty:ty, $read:ident, $write:ident;
        $( $field:ident = $offset:literal $(, get $get:ident)? $(, set $set:ident)?; )+) => {
        impl $view {
            $(
                $(pub(super) unsafe fn $get(self) -> $ty {
                    let address = self.0.wrapping_add($offset) as usize;
                    #[cfg(feature = "guest-memory")]
                    {
                        platform::access_guest_memory(address, false, |m, addr| {
                            match direct_sdk::$host::observe(m, self.0) {
                                Some(record) => Ok(record.$field),
                                None => m.$read(addr).map(|v| v as $ty),
                            }
                        })
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    { platform::$read(address) as $ty }
                })?

                $(pub(super) unsafe fn $set(self, value: $ty) {
                    let address = self.0.wrapping_add($offset) as usize;
                    #[cfg(feature = "guest-memory")]
                    platform::access_guest_memory(address, true, |m, addr| {
                        m.$write(addr, value as _)?;
                        direct_sdk::$host::observe(m, self.0);
                        Ok(())
                    });
                    #[cfg(not(feature = "guest-memory"))]
                    platform::$write(address, value as _);
                })?
            )+
        }
    }
}

fields!(Queue, OsQueue, u32, read_u32, write_u32;
    head = 0, get head, set set_head;
    tail = 4, get tail, set set_tail;
);

fields!(Mutex, OsMutex, u32, read_u32, write_u32;
    owner = 8, get owner, set set_owner;
    count = 0xc, get count, set set_count;
    next = 0x10, get next, set set_next;
    prev = 0x14, get prev, set set_prev;
);

fields!(Thread, OsThread, u16, read_u16, write_u16;
    state = 0x2c8, get state, set set_state;
    attr = 0x2ca, get attr, set set_attr;
);
fields!(Thread, OsThread, i32, read_u32, write_u32;
    suspend = 0x2cc, get suspend, set set_suspend;
    priority = 0x2d0, get priority, set set_priority;
    base_priority = 0x2d4, get base_priority, set set_base_priority;
);
fields!(Thread, OsThread, u32, read_u32, write_u32;
    retval = 0x2d8, get retval, set set_retval;
    queue = 0x2dc, get queue, set set_queue;
    link_next = 0x2e0, get link_next, set set_link_next;
    link_prev = 0x2e4, get link_prev, set set_link_prev;
);
fields!(Thread, OsThreadLocks, u32, read_u32, write_u32;
    waiting = 0x2f0, get wait_mutex, set set_wait_mutex;
    head = 0x2f4, get mutex_head, set set_mutex_head;
    tail = 0x2f8, get mutex_tail, set set_mutex_tail;
);
fields!(Thread, OsActive, u32, read_u32, write_u32;
    active_next = 0x2fc, get active_next, set set_active_next;
    active_prev = 0x300, get active_prev, set set_active_prev;
    stack_end = 0x304, set set_stack_end;
    stack_start = 0x308, get stack_start, set set_stack_start;
    error = 0x30c, set set_error;
    specific0 = 0x310, set set_specific0;
    specific1 = 0x314, set set_specific1;
);
fields!(Thread, OsThreadContext, u16, read_u16, write_u16;
    context_state = 0x1a2, get context_state, set set_context_state;
);
fields!(Thread, OsThreadContext, u32, read_u32, write_u32;
    fpscr = 0x194, set set_fpscr;
    srr1 = 0x19c, get srr1, set set_srr1;
);

impl Queue {
    pub(super) fn at(base: usize) -> Self {
        Self(base as u32)
    }
}

impl Thread {
    pub(super) const OFFSET_JOIN_HEAD: usize = 0x2e8;

    pub(super) fn at(base: usize) -> Self {
        Self(base as u32)
    }

    pub(super) fn join(self) -> Queue {
        Queue(self.0.wrapping_add(Self::OFFSET_JOIN_HEAD as u32))
    }

    // The context owner may save registers outside the scheduler. Only
    // initialize the four-byte register slots touched by OSCreateThread.
    pub(super) unsafe fn set_entry(self, lr: u32, arg: u32) {
        platform::write_u32(self.0.wrapping_add(0x84) as usize, lr);
        platform::write_u32(self.0.wrapping_add(0x0c) as usize, arg);
    }

    pub(super) unsafe fn fill_fp_registers(self) {
        for index in 0..64 {
            platform::write_u32(self.0.wrapping_add(0x90 + index * 4) as usize, u32::MAX);
            platform::write_u32(self.0.wrapping_add(0x1c8 + index * 4) as usize, u32::MAX);
        }
    }

    pub(super) unsafe fn initialize(self, entry: Option<(i32, u16)>) {
        #[cfg(feature = "guest-memory")]
        let (state, attr, base, priority, suspend, value) = {
            let mut init = direct_sdk::OsThread::default();
            init.initialize(entry);
            (
                init.state,
                init.attr,
                init.base_priority,
                init.priority,
                init.suspend,
                init.retval,
            )
        };
        #[cfg(not(feature = "guest-memory"))]
        let (state, attr, base, priority, suspend, value) = match entry {
            Some((prio, attr)) => (1, attr & 1, prio, prio, 1, u32::MAX),
            None => (2, 1, 16, 16, 0, u32::MAX),
        };
        self.set_state(state);
        self.set_attr(attr);
        self.set_base_priority(base);
        self.set_priority(priority);
        self.set_suspend(suspend);
        self.set_retval(value);
    }

    pub(super) unsafe fn append(self, queue: Queue, previous: u32) {
        #[cfg(feature = "guest-memory")]
        let (prev, next, tail) = direct_sdk::OsThread::append(self.0, previous, 0);
        #[cfg(not(feature = "guest-memory"))]
        let (prev, next, tail) = (previous, 0, self.0);
        self.set_link_prev(prev);
        self.set_link_next(next);
        queue.set_tail(tail);
    }

    pub(super) fn run_bit(priority: u32) -> u32 {
        #[cfg(feature = "guest-memory")]
        {
            direct_sdk::OsThread::run_bit(1, priority)
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            1u32.checked_shl(31u32.wrapping_sub(priority) & 63)
                .unwrap_or(0)
        }
    }

    pub(super) fn inherit(best: i32, priority: i32) -> i32 {
        #[cfg(feature = "guest-memory")]
        {
            direct_sdk::OsThread::inherit(best, priority)
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            best.min(priority)
        }
    }
}

impl Mutex {
    pub(super) fn at(base: usize) -> Self {
        Self(base as u32)
    }

    pub(super) unsafe fn acquire(self, owner: Option<u32>) {
        let count = self.count();
        #[cfg(feature = "guest-memory")]
        let next = {
            let mut lock = direct_sdk::OsMutex {
                count,
                ..Default::default()
            };
            lock.acquire(owner);
            lock.count
        };
        #[cfg(not(feature = "guest-memory"))]
        let next = count.wrapping_add(1);
        if let Some(thread) = owner {
            self.set_owner(thread);
        }
        self.set_count(next);
    }

    // Both locking entry points test ownership before reading the count.
    // The tail must be read after the owner and count stores, even for aliases.
    pub(super) unsafe fn try_acquire(self, current: u32) -> bool {
        let owner = self.owner();
        if owner != 0 {
            if owner != current {
                return false;
            }
            self.acquire(None);
            return true;
        }
        self.acquire(Some(current));
        let thread = Thread(current);
        let previous = thread.mutex_tail();
        if previous == 0 {
            thread.set_mutex_head(self.0);
        } else {
            Mutex(previous).set_next(self.0);
        }
        self.set_prev(previous);
        self.set_next(0);
        thread.set_mutex_tail(self.0);
        true
    }

    pub(super) unsafe fn decrement(self) -> u32 {
        let count = self.count();
        #[cfg(feature = "guest-memory")]
        let next = {
            let mut lock = direct_sdk::OsMutex {
                count,
                ..Default::default()
            };
            lock.decrement();
            lock.count
        };
        #[cfg(not(feature = "guest-memory"))]
        let next = count.wrapping_sub(1);
        self.set_count(next);
        next
    }
}
