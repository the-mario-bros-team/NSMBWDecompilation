//! Host OSMutex state and each thread's wait handle and held-lock queue.
//! RAM mirrors can be edited between blocks, including during a sleep.
//! Mutex wait queues and the scheduler remain with the thread routines.
use super::{Mem, OWNER, WAIT_MUTEX};
use guest_cpu::direct::with_native_state;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mutex {
    pub owner: u32,
    pub count: u32,
    pub next: u32,
    pub prev: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thread {
    pub waiting: u32,
    pub head: u32,
    pub tail: u32,
}

impl Mutex {
    /// Read a held lock without following its owner or links.
    ///
    /// # Original
    /// E1 0x801b2e60, OSLockMutex.
    /// # Confidence
    /// Ownership and link fields begin after the wait queue.
    pub fn observe(m: &Mem, addr: u32) -> Option<Self> {
        inspect(m, addr)
    }

    /// Apply the OS lock transition to a local copy.
    ///
    /// # Original
    /// E1 0x801b2e60 and 0x801b3080.
    /// # Confidence
    /// The caller publishes the owner before reading the held queue.
    pub fn acquire(&mut self, owner: Option<u32>) {
        // SAFETY: only the supplied host record is modified.
        unsafe {
            match owner {
                Some(thread) => ogws_os_lock(self, thread),
                None => ogws_os_recurse(self),
            }
        }
    }

    /// Decrement the recursion count, leaving the list intact.
    ///
    /// # Original
    /// E1 0x801b2f40, OSUnlockMutex.
    /// # Confidence
    /// The caller releases ownership only when the count reaches zero.
    pub fn decrement(&mut self) {
        // SAFETY: the C function writes only this host record.
        unsafe { ogws_os_unlock(self) }
    }
}

impl Thread {
    /// Read the waiting handle and the held mutex queue in one observation.
    ///
    /// # Original
    /// E1 0x801b3010, __OSUnlockAllMutex.
    /// # Confidence
    /// The list endpoints are adjacent to the waiting handle at 0x2f0.
    pub fn observe(m: &Mem, addr: u32) -> Option<Self> {
        owned(m, addr, |_| {})
    }
}

unsafe extern "C" {
    fn ogws_os_lock(mutex: &mut Mutex, thread: u32);
    fn ogws_os_recurse(mutex: &mut Mutex);
    fn ogws_os_unlock(mutex: &mut Mutex);
    fn ogws_os_append(
        mutex: &mut Mutex,
        thread: &mut Thread,
        tail: Option<&mut Mutex>,
        handle: u32,
        previous: u32,
    );
    fn ogws_os_release(mutex: &mut Mutex, prev: Option<&mut Mutex>, next: u32);
}

#[derive(Default)]
struct Records {
    locks: HashMap<usize, Mutex>,
    threads: HashMap<usize, Thread>,
}

fn records<R>(mut op: impl FnMut(&mut Records) -> R) -> R {
    with_native_state(|r: &mut Records| {
        // Two locks and one thread at most per transition.
        if r.locks.len() >= 1023 {
            r.locks.clear();
        }
        if r.threads.len() >= 128 {
            r.threads.clear();
        }
        op(r)
    })
    .unwrap_or_else(|| op(&mut Records::default()))
}

fn refresh<T: Copy + Eq>(table: &mut HashMap<usize, T>, (key, observed): (usize, T)) -> &mut T {
    let record = table.entry(key).or_insert(observed);
    if *record != observed {
        *record = observed;
    }
    record
}

fn lock(m: &Mem, addr: u32) -> Option<(usize, Mutex)> {
    let start = addr.wrapping_add(OWNER);
    let key = m.view().offset(start, 16)?;
    let [a, b, c, d] = m.ram(start, 16)?.as_chunks::<4>().0 else {
        return None;
    };
    Some((
        key,
        Mutex {
            owner: u32::from_be_bytes(*a),
            count: u32::from_be_bytes(*b),
            next: u32::from_be_bytes(*c),
            prev: u32::from_be_bytes(*d),
        },
    ))
}

fn thread(m: &Mem, addr: u32) -> Option<(usize, Thread)> {
    let start = addr.wrapping_add(WAIT_MUTEX);
    let key = m.view().offset(start, 12)?;
    let [a, b, c] = m.ram(start, 12)?.as_chunks::<4>().0 else {
        return None;
    };
    Some((
        key,
        Thread {
            waiting: u32::from_be_bytes(*a),
            head: u32::from_be_bytes(*b),
            tail: u32::from_be_bytes(*c),
        },
    ))
}

pub(super) fn owned(m: &Mem, addr: u32, mut op: impl FnMut(&mut Thread)) -> Option<Thread> {
    let observed = thread(m, addr)?;
    Some(records(|r| {
        let current = refresh(&mut r.threads, observed);
        op(current);
        *current
    }))
}

pub(super) fn inspect(m: &Mem, addr: u32) -> Option<Mutex> {
    let observed = lock(m, addr)?;
    Some(records(|r| *refresh(&mut r.locks, observed)))
}

pub(super) enum Action {
    Acquire(u32),
    Recurse,
    Unlock,
}

pub(super) fn change(m: &Mem, addr: u32, action: Action) -> Option<(u32, Mutex)> {
    let observed = lock(m, addr)?;
    Some(records(|r| {
        let current = refresh(&mut r.locks, observed);
        let count = current.count;
        match action {
            Action::Acquire(thread) => current.acquire(Some(thread)),
            Action::Recurse => current.acquire(None),
            Action::Unlock => current.decrement(),
        }
        (count, *current)
    }))
}

// Select only the two live handles. Do not follow an arbitrary stored link.
// The original scalar path handles partial mappings and overlapping fields.
fn pair(
    locks: &mut HashMap<usize, Mutex>,
    lock: (usize, Mutex),
    prev: Option<(usize, Mutex)>,
) -> Option<(&mut Mutex, Option<&mut Mutex>)> {
    if let Some(other) = prev {
        if lock.0.abs_diff(other.0) < 16 {
            return None;
        }
        refresh(locks, lock);
        refresh(locks, other);
        let [a, b] = locks.get_disjoint_mut([&lock.0, &other.0]);
        Some((a?, Some(b?)))
    } else {
        Some((refresh(locks, lock), None))
    }
}

pub(super) fn append<const LINKED: bool>(
    m: &Mem,
    addr: u32,
    thread_addr: u32,
    previous: u32,
) -> Option<(Mutex, Thread, u32)> {
    let current = lock(m, addr)?;
    let task = thread(m, thread_addr)?;
    let prev = if LINKED {
        Some(lock(m, previous)?)
    } else {
        None
    };
    let overlaps = |key: usize| key < task.0 + 12 && task.0 < key + 16;
    if overlaps(current.0) || prev.is_some_and(|(key, _)| overlaps(key)) {
        return None;
    }
    records(|r| {
        let (mutex, mut tail) = pair(&mut r.locks, current, prev)?;
        let t = refresh(&mut r.threads, task);
        // SAFETY: host records in separate maps, with disjoint mutexes.
        unsafe { ogws_os_append(mutex, t, tail.as_deref_mut(), addr, previous) };
        Some((*mutex, *t, tail.map_or(0, |other| other.next)))
    })
}

pub(super) fn release<const LINKED: bool>(
    m: &Mem,
    addr: u32,
    previous: u32,
    next: u32,
) -> Option<(u32, u32)> {
    let current = lock(m, addr)?;
    let prev = if LINKED {
        Some(lock(m, previous)?)
    } else {
        None
    };
    records(|r| {
        let (mutex, mut prev) = pair(&mut r.locks, current, prev)?;
        // SAFETY: pair checks both handles and returns distinct host records.
        unsafe { ogws_os_release(mutex, prev.as_deref_mut(), next) };
        Some((mutex.owner, prev.map_or(0, |other| other.next)))
    })
}
