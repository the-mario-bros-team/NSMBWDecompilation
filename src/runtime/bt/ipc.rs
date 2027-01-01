//! Runtime access to the IOS records shared with direct SDK blocks. Each
//! operand borrows guest memory independently. Callbacks, cache maintenance
//! and device writes can change any subsequent operand, including pointers.
#[cfg(not(feature = "guest-memory"))]
use super::{IPC_BLOCK_FREE, IPC_BLOCK_HEADER};
use super::{
    IPC_DEQUEUED, IPC_ENQUEUED, IPC_HEAP_FREE, IPC_HEAP_SIZE, IPC_HEAP_STRIDE, IPC_HEAP_TABLE,
    IPC_RING, IPC_RING_POP, IPC_RING_PUSH, IPC_RING_SLOTS,
};
use crate::platform;
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk;

#[cfg(all(feature = "guest-memory", test))]
mod tests;

// A record can straddle a bank boundary. Keep the original operand width
// and fault location when a complete host record cannot be imported.
macro_rules! view {
    ($name:ident, $host:ident) => {
        #[derive(Clone, Copy)]
        pub(super) struct $name(u32);

        impl $name {
            pub(super) fn at(base: usize) -> Self {
                Self(base as u32)
            }

            #[cfg(feature = "guest-memory")]
            fn read<T>(
                self,
                offset: usize,
                project: impl FnOnce(direct_sdk::$host) -> T,
                fallback: impl FnOnce(&mut guest_mem::Mem, u32) -> Result<T, guest_mem::Fault>,
            ) -> T {
                let addr = self.0.wrapping_add(offset as u32);
                platform::access_guest_memory(addr as usize, false, |m, a| {
                    match direct_sdk::$host::observe(m, self.0) {
                        Some(record) => Ok(project(record)),
                        None => fallback(m, a),
                    }
                })
            }

            #[cfg(feature = "guest-memory")]
            fn write(
                self,
                offset: usize,
                store: impl FnOnce(&mut guest_mem::Mem, u32) -> Result<(), guest_mem::Fault>,
            ) {
                let addr = self.0.wrapping_add(offset as u32);
                platform::access_guest_memory(addr as usize, true, |m, a| {
                    store(m, a)?;
                    direct_sdk::$host::observe(m, self.0);
                    Ok(())
                })
            }
        }
    };
}

macro_rules! get {
    ($name:ident $(($index:ident))?, $offset:expr, $field:ident $([$i:expr])?) => {
        get!($name $(($index))?, $offset, $field $([$i])?, u32, read_u32);
    };
    ($name:ident $(($index:ident))?, $offset:expr, $field:ident $([$i:expr])?, $ty:ty, $read:ident) => {
        pub(super) unsafe fn $name(self $(, $index: usize)?) -> $ty {
            #[cfg(feature = "guest-memory")]
            { self.read($offset, |r| r.$field $([$i])?, |m, a| m.$read(a)) }
            #[cfg(not(feature = "guest-memory"))]
            { platform::$read(self.0.wrapping_add(($offset) as u32) as usize) }
        }
    };
}

macro_rules! set {
    ($name:ident $(($index:ident))?, $offset:expr) => {
        set!($name $(($index))?, $offset, u32, write_u32);
    };
    ($name:ident $(($index:ident))?, $offset:expr, $ty:ty, $write:ident) => {
        pub(super) unsafe fn $name(self $(, $index: usize)?, value: $ty) {
            #[cfg(feature = "guest-memory")]
            self.write($offset, |m, a| m.$write(a, value));
            #[cfg(not(feature = "guest-memory"))]
            platform::$write(self.0.wrapping_add(($offset) as u32) as usize, value);
        }
    };
}

view!(Request, IpcRequest);
impl Request {
    get!(result, 4, result);
    get!(descriptor, 8, descriptor);
    get!(arg(i), 12 + 4 * i, args[i]);
    get!(callback, 32, callback);
    get!(context, 36, argument);
    get!(reboot, 40, reboot);
    set!(set_command, 0);
    set!(set_result, 4);
    set!(set_descriptor, 8);
    set!(set_arg(i), 12 + 4 * i);
    set!(set_callback, 32);
    set!(set_context, 36);
    set!(set_reboot, 40);

    pub(super) unsafe fn initialize(self, command: u32, fd: u32, callback: u32, context: u32) {
        #[cfg(feature = "guest-memory")]
        let (callback, context, reboot, command, fd) = {
            let r = direct_sdk::IpcRequest::new(command, fd, callback, context);
            (r.callback, r.argument, r.reboot, r.command, r.descriptor)
        };
        #[cfg(not(feature = "guest-memory"))]
        let reboot = 0;
        self.set_callback(callback);
        self.set_context(context);
        self.set_reboot(reboot);
        self.set_command(command);
        self.set_descriptor(fd);
    }
}

pub(super) fn buffer(address: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        direct_sdk::ipc_buffer(address)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        if address == 0 {
            0
        } else {
            address ^ 0x8000_0000
        }
    }
}

view!(IoVector, IpcVector);
impl IoVector {
    get!(address, 0, address);
    get!(length, 4, length);
    set!(set_address, 0);

    pub(super) unsafe fn translate(self) -> u32 {
        let adjusted = buffer(self.address());
        self.set_address(adjusted);
        adjusted
    }
}

view!(Completion, IsfsCompletion);
impl Completion {
    get!(callback, 0x100, callback);
    get!(context, 0x104, argument);
    get!(state, 0x108, state);
    get!(output(i), 0x10c + 4 * i, outputs[i]);
    set!(set_callback, 0x100);
    set!(set_context, 0x104);
    set!(set_state, 0x108);
    set!(set_output(i), 0x10c + 4 * i);
    set!(set_attr, 0x49, u8, write_u8);
    set!(set_permission(i), 0x46 + i, u8, write_u8);

    pub(super) unsafe fn initialize(self, callback: u32, context: u32, state: u32) {
        self.set_callback(callback);
        self.set_context(context);
        self.set_state(state);
    }

    pub(super) unsafe fn vector(self, index: usize, address: u32, length: u32) {
        let offset = 8 * index;
        #[cfg(feature = "guest-memory")]
        {
            let v = direct_sdk::IpcVector { address, length };
            self.write(offset, |m, a| m.write_u32(a, v.address));
            self.write(offset + 4, |m, a| m.write_u32(a, v.length));
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            let base = self.0.wrapping_add(offset as u32);
            platform::write_u32(base as usize, address);
            platform::write_u32(base.wrapping_add(4) as usize, length);
        }
    }
}

view!(FileReply, IsfsReply);
impl FileReply {
    pub(super) const COUNT: usize = 0x40;
    pub(super) const FILES: usize = 0x60;
    get!(owner, 0, owner);
    get!(group, 4, group, u16, read_u16);
    get!(count, Self::COUNT, count);
    get!(permission(i), 0x46 + i, permissions[i], u8, read_u8);
    get!(attr, 0x49, attr, u8, read_u8);
    get!(files, Self::FILES, files);
    set!(set_count, Self::COUNT);
}

view!(Heap, IpcHeap);
impl Heap {
    pub(super) fn slot(index: u32) -> Self {
        Self::at(IPC_HEAP_TABLE + index as usize * IPC_HEAP_STRIDE)
    }
    get!(start, 0, start);
    get!(size, IPC_HEAP_SIZE, size);
    get!(head, IPC_HEAP_FREE, head);
    set!(set_start, 0);
    set!(set_size, IPC_HEAP_SIZE);
    set!(set_head, IPC_HEAP_FREE);

    pub(super) unsafe fn initialize(self, base: u32, size: u32) {
        #[cfg(feature = "guest-memory")]
        let (base, size, head, magic, length, prev, next) = {
            let (h, c) = direct_sdk::IpcHeap::create(base, size);
            (h.start, h.size, h.head, c.magic, c.size, c.prev, c.next)
        };
        #[cfg(not(feature = "guest-memory"))]
        let (head, magic, length, prev, next) = (
            base,
            IPC_BLOCK_FREE,
            size.wrapping_sub(IPC_BLOCK_HEADER as u32),
            0,
            0,
        );
        self.set_start(base);
        self.set_size(size);
        self.set_head(head);
        Chunk(base).set_magic(magic);
        // A heap can alias its own descriptor through either RAM mirror.
        Chunk(self.head()).set_size(length);
        Chunk(self.head()).set_prev(prev);
        Chunk(self.head()).set_next(next);
    }
}

view!(Chunk, IpcChunk);
impl Chunk {
    get!(magic, 0, magic);
    get!(size, 4, size);
    get!(prev, 8, prev);
    get!(next, 12, next);
    set!(set_magic, 0);
    set!(set_size, 4);
    set!(set_prev, 8);
    set!(set_next, 12);

    pub(super) fn padding(self, align: u32) -> u32 {
        let mask = align.wrapping_sub(1);
        #[cfg(feature = "guest-memory")]
        {
            direct_sdk::IpcChunk::padding(self.0, align, mask)
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            mask & align.wrapping_sub(self.0.wrapping_add(IPC_BLOCK_HEADER as u32) & mask)
        }
    }
}

// Each access to the fixed ring is separate. In particular, do not keep
// a queue loan through a mailbox write or a profiling call.
#[cfg(feature = "guest-memory")]
unsafe fn queue_word(addr: usize, get: impl FnOnce(direct_sdk::IpcQueue) -> u32) -> u32 {
    platform::access_guest_memory(addr, false, |m, a| match direct_sdk::IpcQueue::observe(m) {
        Some(q) => Ok(get(q)),
        None => m.read_u32(a),
    })
}

macro_rules! queue {
    ($addr:expr, $q:ident => $field:expr) => {{
        #[cfg(feature = "guest-memory")]
        {
            queue_word($addr, |$q| $field)
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            platform::read_u32($addr)
        }
    }};
}

pub(super) unsafe fn counts() -> (u32, u32) {
    (
        queue!(IPC_ENQUEUED, q => q.submitted),
        queue!(IPC_DEQUEUED, q => q.consumed),
    )
}

fn slot(index: u32) -> usize {
    (IPC_RING as u32).wrapping_add(index.wrapping_mul(4)) as usize
}

pub(super) unsafe fn front() -> (u32, u32) {
    let pop = queue!(IPC_RING_POP, q => q.read);
    let addr = slot(pop);
    let request = if pop < IPC_RING_SLOTS {
        queue!(addr, q => q.slots[pop as usize])
    } else {
        platform::read_u32(addr)
    };
    (pop, request)
}

pub(super) unsafe fn enqueue(request: u32) -> bool {
    let (submitted, consumed) = counts();
    // Retain the E1 capacity probe, including noncanonical counter values.
    let d = submitted.wrapping_sub(consumed);
    let probe = if submitted < consumed {
        d
    } else {
        (d | !IPC_RING_SLOTS).wrapping_sub(d.wrapping_sub(IPC_RING_SLOTS) >> 1) >> 31
    };
    if probe != 0 {
        return false;
    }
    let write = queue!(IPC_RING_PUSH, q => q.write);
    let scalar = || {
        (
            write.wrapping_add(1) & (IPC_RING_SLOTS - 1),
            submitted.wrapping_add(1),
        )
    };
    #[cfg(feature = "guest-memory")]
    let (next, count) = {
        let mut q = direct_sdk::IpcQueue {
            write,
            submitted,
            ..Default::default()
        };
        match q.enqueue(request) {
            Some(_) => (q.write, q.submitted),
            None => scalar(),
        }
    };
    #[cfg(not(feature = "guest-memory"))]
    let (next, count) = scalar();
    platform::write_u32(slot(write), request);
    platform::write_u32(IPC_RING_PUSH, next);
    platform::write_u32(IPC_ENQUEUED, count);
    true
}

pub(super) unsafe fn advance(saved: Option<u32>) {
    let consumed = queue!(IPC_DEQUEUED, q => q.consumed);
    // The interrupt handler reloads the index after publishing the count.
    // Both synchronous send paths keep the earlier index in a register.
    if let Some(read) = saved {
        #[cfg(feature = "guest-memory")]
        let (count, next) = {
            let mut q = direct_sdk::IpcQueue {
                read,
                consumed,
                ..Default::default()
            };
            q.advance();
            (q.consumed, q.read)
        };
        #[cfg(not(feature = "guest-memory"))]
        let (count, next) = (consumed.wrapping_add(1), read.wrapping_add(1) & 15);
        platform::write_u32(IPC_DEQUEUED, count);
        platform::write_u32(IPC_RING_POP, next);
    } else {
        platform::write_u32(IPC_DEQUEUED, consumed.wrapping_add(1));
        let read = queue!(IPC_RING_POP, q => q.read);
        platform::write_u32(IPC_RING_POP, read.wrapping_add(1) & 15);
    }
}

const FREE: (u32, u32) = (0, u32::MAX);

unsafe fn publish(index: usize, (request, descriptor): (u32, u32)) {
    platform::write_u32(super::IPC_REQUEST_TABLE + index * 4, request);
    platform::write_u32(super::IPC_CONTEXT_TABLE + index * 4, descriptor);
}

pub(super) unsafe fn clear_profile() {
    #[cfg(feature = "guest-memory")]
    let profile = direct_sdk::IpcProfile::cleared();
    for i in 0..super::IPC_TABLE_SLOTS as usize {
        #[cfg(feature = "guest-memory")]
        publish(i, profile.pair(i));
        #[cfg(not(feature = "guest-memory"))]
        publish(i, FREE);
    }
}

// Both arrays are fixed MEM1 globals. No device or callback can intervene
// in the scan. Release the loan before either store, including on a miss.
unsafe fn replace(old: (u32, u32), new: (u32, u32)) {
    #[cfg(feature = "guest-memory")]
    {
        let profile = platform::access_guest_memory(super::IPC_REQUEST_TABLE, false, |m, _| {
            Ok(direct_sdk::IpcProfile::observe(m))
        });
        if let Some(mut profile) = profile {
            if let Some(i) = profile.replace(old, new) {
                publish(i, profile.pair(i));
            }
            return;
        }
    }
    for i in 0..super::IPC_TABLE_SLOTS as usize {
        if platform::read_u32(super::IPC_REQUEST_TABLE + 4 * i) == old.0
            && platform::read_u32(super::IPC_CONTEXT_TABLE + 4 * i) == old.1
        {
            publish(i, new);
            return;
        }
    }
}

pub(super) unsafe fn track(request: u32, descriptor: u32) {
    replace(FREE, (request, descriptor));
}

pub(super) unsafe fn complete(request: u32, descriptor: u32) {
    replace((request, descriptor), FREE);
}
