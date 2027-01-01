//! Native scheduler records shared by the OS entry points and E1 blocks.
//! Only copy plain RAM. Recheck the wire image at each observation so a
//! switch hook, another RAM view or a restored checkpoint can edit a field.
use super::super::ipc::records::observe;
use guest_mem::Mem;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Thread {
    pub state: u16,
    pub attr: u16,
    pub suspend: i32,
    pub priority: i32,
    pub base_priority: i32,
    pub retval: u32,
    pub queue: u32,
    pub link_next: u32,
    pub link_prev: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Queue {
    pub head: u32,
    pub tail: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Active {
    pub active_next: u32,
    pub active_prev: u32,
    pub stack_end: u32,
    pub stack_start: u32,
    pub error: u32,
    pub specific0: u32,
    pub specific1: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub fpscr: u32,
    pub srr1: u32,
    pub context_state: u16,
}

unsafe extern "C" {
    fn ogws_os_create_thread(thread: &mut Thread, priority: i32, attr: u16);
    fn ogws_os_init_thread(thread: &mut Thread);
    fn ogws_os_set_run(
        thread: &mut Thread,
        queue: &mut Queue,
        handle: u32,
        previous: u32,
        end: u32,
    );
    fn ogws_os_run_bit(value: u32, priority: u32) -> u32;
    fn ogws_os_effective_priority(best: i32, waiter: i32) -> i32;
}

impl Thread {
    /// Read the scheduling part of an OSThread, excluding its saved CPU state.
    ///
    /// # Original
    /// E1 0x801b4ea0, SelectThread.
    /// # Confidence
    /// Fields 0x2c8 through 0x2e7 are contiguous in E1 and ogws.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base.wrapping_add(0x2c8), |bytes: &[u8; 32]| {
            let [flags, suspend, priority, base, val, queue, next, prev] = bytes.as_chunks::<4>().0
            else {
                unreachable!()
            };
            Self {
                state: u16::from_be_bytes([flags[0], flags[1]]),
                attr: u16::from_be_bytes([flags[2], flags[3]]),
                suspend: i32::from_be_bytes(*suspend),
                priority: i32::from_be_bytes(*priority),
                base_priority: i32::from_be_bytes(*base),
                retval: u32::from_be_bytes(*val),
                queue: u32::from_be_bytes(*queue),
                link_next: u32::from_be_bytes(*next),
                link_prev: u32::from_be_bytes(*prev),
            }
        })
    }

    /// Prepare just the six initial scheduling fields. Leave existing links alone.
    ///
    /// # Original
    /// E1 0x801b5130, OSCreateThread and 0x801b4890, __OSThreadInit.
    /// # Confidence
    /// The boot thread starts running. Newly created threads start suspended.
    pub fn initialize(&mut self, entry: Option<(i32, u16)>) {
        // SAFETY: C receives a single exclusive host record, without guest pointers.
        unsafe {
            match entry {
                Some((priority, attr)) => ogws_os_create_thread(self, priority, attr),
                None => ogws_os_init_thread(self),
            }
        }
    }

    /// Finish SetRun using the tail saved before the preceding link store.
    ///
    /// # Original
    /// E1 0x801b4f58 and 0x801b5e0c.
    /// # Confidence
    /// Return only the three fields published in this block, in store order.
    pub fn append(handle: u32, previous: u32, end: u32) -> (u32, u32, u32) {
        let mut thread = Self::default();
        let mut queue = Queue::default();
        // SAFETY: only the three assigned fields of disjoint locals are used.
        unsafe { ogws_os_set_run(&mut thread, &mut queue, handle, previous, end) }
        (thread.link_prev, thread.link_next, queue.tail)
    }

    /// Compute the run mask contribution with the guest register width.
    ///
    /// # Original
    /// E1 0x801b4bf0, 0x801b4f58 and 0x801b5e0c.
    /// # Confidence
    /// The caller retains the PowerPC carry from subfic.
    pub fn run_bit(value: u32, priority: u32) -> u32 {
        // SAFETY: pure integer operation.
        unsafe { ogws_os_run_bit(value, priority) }
    }

    /// Include a held mutex's first waiter in the effective priority.
    ///
    /// # Original
    /// E1 0x801b4c60, __OSGetEffectivePriority.
    /// # Confidence
    /// The priority comparison is signed.
    pub fn inherit(best: i32, waiter: i32) -> i32 {
        // SAFETY: pure integer operation.
        unsafe { ogws_os_effective_priority(best, waiter) }
    }
}

impl Queue {
    /// Read a ready, wait, join or active queue without following its links.
    ///
    /// # Original
    /// E1 0x801b4b20, OSInitThreadQueue.
    /// # Confidence
    /// Both pointers are big-endian handles.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |bytes: &[u8; 8]| Self {
            head: u32::from_be_bytes(bytes[..4].try_into().unwrap()),
            tail: u32::from_be_bytes(bytes[4..].try_into().unwrap()),
        })
    }
}

impl Active {
    /// Read the active links, stack bounds and thread-local storage.
    ///
    /// # Original
    /// E1 0x801b5130, OSCreateThread.
    /// # Confidence
    /// The stack grows down from the higher address at 0x304.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base.wrapping_add(0x2fc), |bytes: &[u8; 28]| {
            let [next, prev, high, low, error, first, second] = bytes.as_chunks::<4>().0 else {
                unreachable!()
            };
            Self {
                active_next: u32::from_be_bytes(*next),
                active_prev: u32::from_be_bytes(*prev),
                stack_end: u32::from_be_bytes(*high),
                stack_start: u32::from_be_bytes(*low),
                error: u32::from_be_bytes(*error),
                specific0: u32::from_be_bytes(*first),
                specific1: u32::from_be_bytes(*second),
            }
        })
    }
}

impl Context {
    /// Read saved FP and exception flags for thread creation and selection.
    ///
    /// # Original
    /// E1 0x801b5130 and 0x801b4f8c.
    /// # Confidence
    /// The last field is a halfword following the saved mode.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base.wrapping_add(0x194), |bytes: &[u8; 16]| Self {
            fpscr: u32::from_be_bytes(bytes[..4].try_into().unwrap()),
            srr1: u32::from_be_bytes(bytes[8..12].try_into().unwrap()),
            context_state: u16::from_be_bytes([bytes[14], bytes[15]]),
        })
    }
}
