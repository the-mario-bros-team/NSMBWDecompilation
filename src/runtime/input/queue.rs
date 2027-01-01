//! Runtime access to the two WPAD command queues and their 48-byte slots.
//! Keep a platform access for each operand. Callbacks can replace the backing
//! buffer and a memory loan can change between two fields of the same header.

use super::{platform, WPADControlBlock, MEMSET};
use crate::game::layouts::{WpadCommandBlock801ddd20 as Slot, WpadRingHeader801e4a40 as Header};
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk::{WpadCommand, WpadQueue};

#[cfg(all(test, feature = "guest-memory"))]
mod tests;

#[derive(Clone, Copy)]
pub(in crate::runtime) struct Ring(u32);

#[derive(Clone, Copy)]
pub(super) struct Command(pub u32);

// A device or a split record can still supply the requested scalar. Never
// issue the other loads on the bus just to construct a complete record.
macro_rules! field {
    ($get:ident, $ty:ty, $offset:expr, $read:ident, $record:path, $name:ident) => {
        #[inline]
        pub(in crate::runtime) unsafe fn $get(self) -> $ty {
            let addr = self.0.wrapping_add($offset as u32) as usize;
            #[cfg(feature = "guest-memory")]
            {
                platform::access_guest_memory(addr, false, |m, a| match $record(m, self.0) {
                    Some(record) => Ok(record.$name as $ty),
                    None => m.$read(a),
                })
            }
            #[cfg(not(feature = "guest-memory"))]
            platform::$read(addr)
        }
    };
}

macro_rules! store {
    ($set:ident, $ty:ty, $offset:expr, $write:ident) => {
        #[inline]
        unsafe fn $set(self, value: $ty) {
            let addr = self.0.wrapping_add($offset as u32) as usize;
            #[cfg(feature = "guest-memory")]
            platform::access_guest_memory(addr, true, |m, a| {
                m.$write(a, value)?;
                // Publish only after a successful store, including writes
                // through a mirror or a header that overlaps a command.
                WpadQueue::observe(m, self.0);
                Ok(())
            });
            #[cfg(not(feature = "guest-memory"))]
            platform::$write(addr, value)
        }
    };
}

impl Ring {
    pub(in crate::runtime) fn at(addr: usize) -> Self {
        Self(addr as u32)
    }

    pub(super) fn standard(control: usize) -> Self {
        Self::at(control + WPADControlBlock::OFFSET_UNK_160)
    }

    pub(super) fn extension(control: usize) -> Self {
        Self::at(control + WPADControlBlock::OFFSET_UNK_5EC)
    }

    field!(front, u8, 0, read_u8, WpadQueue::observe, front);
    field!(
        back,
        u8,
        Header::OFFSET_UNK_1,
        read_u8,
        WpadQueue::observe,
        back
    );
    field!(
        base,
        u32,
        Header::OFFSET_UNK_4,
        read_u32,
        WpadQueue::observe,
        base
    );
    field!(
        capacity,
        u32,
        Header::OFFSET_UNK_8,
        read_u32,
        WpadQueue::observe,
        capacity
    );
    store!(set_front, u8, 0, write_u8);
    store!(set_back, u8, Header::OFFSET_UNK_1, write_u8);
    store!(set_base, u32, Header::OFFSET_UNK_4, write_u32);
    store!(set_capacity, u32, Header::OFFSET_UNK_8, write_u32);

    pub(super) unsafe fn configure(self, base: u32, capacity: u32) {
        self.set_base(base);
        self.set_capacity(capacity);
    }

    pub(super) unsafe fn clear(self) {
        #[cfg(feature = "guest-memory")]
        let (front, back) = {
            let mut q = WpadQueue::default();
            q.clear();
            (q.front as u8, q.back as u8)
        };
        #[cfg(not(feature = "guest-memory"))]
        let (front, back) = (0, 0);
        self.set_front(front);
        self.set_back(back);
        platform::call3(MEMSET, self.base(), 0, self.capacity().wrapping_mul(48));
    }

    pub(in crate::runtime) unsafe fn count(self) -> u32 {
        let front = self.front();
        let back = self.back();
        // __GetCmdNumber reads capacity only on the negative branch.
        pending(front, back, || self.capacity())
    }

    pub(in crate::runtime) unsafe fn source(self) -> u32 {
        let front = self.front() as i8 as i32;
        self.base().wrapping_add_signed(front * 48)
    }

    // The caller keeps interrupts masked through both guest calls. The
    // buffer and cursor can change on either side of the copy.
    pub(super) unsafe fn insert(self, source: u32, count: i8) -> bool {
        if self.capacity().wrapping_sub(1) == count as u32 {
            return false;
        }
        platform::call3(MEMSET, self.destination(), 0, 48);
        platform::call3(super::MEMCPY, self.destination(), source, 48);
        self.pushed();
        true
    }

    unsafe fn destination(self) -> u32 {
        let back = self.back() as i8 as i32;
        self.base().wrapping_add_signed(back * 48)
    }

    unsafe fn pushed(self) {
        let back = self.back();
        self.set_back(next(back, self.capacity(), true));
    }

    pub(in crate::runtime) unsafe fn pop(self) {
        platform::call3(MEMSET, self.source(), 0, 48);
        let front = self.front();
        self.set_front(next(front, self.capacity(), false));
    }
}

fn pending(front: u8, back: u8, capacity: impl FnOnce() -> u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        u32::from(WpadQueue::pending(front as i8, back as i8, capacity))
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let count = back.wrapping_sub(front) as i8;
        u32::from(if count < 0 {
            (count as u8).wrapping_add(capacity() as u8)
        } else {
            count as u8
        })
    }
}

fn next(cursor: u8, capacity: u32, back: bool) -> u8 {
    #[cfg(feature = "guest-memory")]
    {
        let mut q = WpadQueue {
            front: cursor as i8,
            back: cursor as i8,
            base: 0,
            capacity,
        };
        q.advance(back) as u8
    }
    #[cfg(not(feature = "guest-memory"))]
    if cursor as i8 as u32 == capacity.wrapping_sub(1) {
        0
    } else {
        cursor.wrapping_add(1)
    }
}

impl Command {
    field!(id, u32, 0, read_u32, WpadCommand::read, id);
    field!(
        length,
        u16,
        Slot::OFFSET_UNK_1A,
        read_u16,
        WpadCommand::read,
        length
    );
    field!(
        destination,
        u32,
        Slot::OFFSET_UNK_1C,
        read_u32,
        WpadCommand::read,
        destination
    );
    field!(
        read_length,
        u16,
        Slot::OFFSET_UNK_20,
        read_u16,
        WpadCommand::read,
        read_length
    );
    field!(
        address,
        u32,
        Slot::OFFSET_UNK_24,
        read_u32,
        WpadCommand::read,
        address
    );
    field!(
        info,
        u32,
        Slot::OFFSET_UNK_28,
        read_u32,
        WpadCommand::read,
        info
    );
    field!(
        callback,
        u32,
        Slot::OFFSET_UNK_2C,
        read_u32,
        WpadCommand::read,
        callback
    );
}

pub(in crate::runtime) fn copied_id(bytes: &[u8; 48]) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        WpadCommand::decode(bytes).id
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        u32::from_be_bytes(bytes[..4].try_into().unwrap())
    }
}

pub(super) fn copied_callback(bytes: &[u8; 48]) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        WpadCommand::decode(bytes).callback
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        u32::from_be_bytes(bytes[44..].try_into().unwrap())
    }
}

pub(super) fn rumble(byte: u8, enabled: bool) -> u8 {
    #[cfg(feature = "guest-memory")]
    {
        hle_os::direct_sdk::wpad_rumble(byte, enabled as u8)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        (byte & !1) | enabled as u8
    }
}
