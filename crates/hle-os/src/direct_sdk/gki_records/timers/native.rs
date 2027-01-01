//! Session-owned Broadcom timer records. The Wii can replace one field
//! between any two blocks, including through an uncached alias or a save.
//! Refresh just the records named by the live registers. Never walk links.
use super::{word, Mem};
use guest_cpu::direct::with_native_state;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct List {
    pub first: u32,
    pub last: u32,
    pub total: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    pub next: u32,
    pub prev: u32,
    pub ticks: u32,
    pub event: u16,
    pub active: u8,
}

unsafe extern "C" {
    fn ogws_gki_init_timer_list(list: &mut List);
    fn ogws_gki_timer_append(
        list: &mut List,
        entry: &mut Entry,
        handle: u32,
        tail: Option<&mut Entry>,
    );
    fn ogws_gki_timer_prepend(list: &mut List, entry: &mut Entry, handle: u32, head: &mut Entry);
    fn ogws_gki_timer_adjust(next: &mut Entry, entry: &Entry);
    fn ogws_gki_timer_transfer(next: &mut Entry, entry: &Entry);
    fn ogws_gki_timer_reduce(list: &mut List, entry: &Entry);
    fn ogws_gki_timer_reset(entry: &mut Entry);
}

#[derive(Default)]
struct Records {
    lists: HashMap<usize, List>,
    entries: HashMap<usize, Entry>,
}

fn records<T>(mut op: impl FnMut(&mut Records) -> T) -> T {
    with_native_state(|r: &mut Records| {
        if r.lists.len() == 256 {
            r.lists.clear();
        }
        if r.entries.len() >= 255 {
            r.entries.clear();
        }
        op(r)
    })
    .unwrap_or_else(|| op(&mut Records::default()))
}

// Each block names at most two entries. Bound the space even for
// arbitrary addresses and leave room for both sides of a splice.
fn refresh<T: Copy + Eq>(table: &mut HashMap<usize, T>, (key, observed): (usize, T)) -> &mut T {
    let record = table.entry(key).or_insert(observed);
    if *record != observed {
        *record = observed;
    }
    record
}

fn read_list(m: &Mem, q: u32) -> Option<(usize, List)> {
    let key = m.view().offset(q, 12)?;
    Some((
        key,
        List {
            first: word(m, q)?,
            last: word(m, q + 4)?,
            total: word(m, q + 8)?,
        },
    ))
}

fn read_entry(m: &Mem, node: u32) -> Option<(usize, Entry)> {
    let key = m.view().offset(node, 23)?;
    Some((
        key,
        Entry {
            next: word(m, node)?,
            prev: word(m, node + 4)?,
            ticks: word(m, node + 12)?,
            event: super::half(m, node + 20)?,
            active: m.ram(node + 22, 1)?[0],
        },
    ))
}

pub(super) fn list(m: &Mem, q: u32, mut op: impl FnMut(&mut List)) -> Option<List> {
    let list = read_list(m, q)?;
    Some(records(|r| {
        let record = refresh(&mut r.lists, list);
        op(record);
        *record
    }))
}

pub(super) fn entry(m: &Mem, node: u32, mut op: impl FnMut(&mut Entry)) -> Option<Entry> {
    let entry = read_entry(m, node)?;
    Some(records(|r| {
        let record = refresh(&mut r.entries, entry);
        op(record);
        *record
    }))
}

pub(super) fn init(m: &Mem, q: u32) -> Option<List> {
    // SAFETY: C only writes the supplied host list.
    list(m, q, |list| unsafe { ogws_gki_init_timer_list(list) })
}

pub(super) fn reset(m: &Mem, node: u32) -> Option<Entry> {
    // SAFETY: C clears the links, ticks and flag in one owned host entry.
    entry(m, node, |e| unsafe { ogws_gki_timer_reset(e) })
}

pub(super) fn reduce(m: &Mem, q: u32, delay: u32) -> Option<u32> {
    let removed = Entry {
        ticks: delay,
        ..Entry::default()
    };
    // SAFETY: separate host records. The register holds the sampled delay.
    Some(
        list(m, q, |list| unsafe {
            ogws_gki_timer_reduce(list, &removed)
        })?
        .total,
    )
}

pub(super) fn change<const REMOVE: bool>(m: &Mem, next: u32, delay: u32) -> Option<(u32, u32)> {
    let current = Entry {
        ticks: delay,
        ..Entry::default()
    };
    let mut before = 0;
    let after = entry(m, next, |other| {
        before = other.ticks;
        // SAFETY: the sampled entry is separate even on a self-link.
        unsafe {
            if REMOVE {
                ogws_gki_timer_transfer(other, &current);
            } else {
                ogws_gki_timer_adjust(other, &current);
            }
        }
    })?;
    Some((before, after.ticks))
}

// Only an insertion writes multiple records before sampling the total.
// Overlapping records or an endpoint changed after the branch need E1's
// ordered loads and stores. Validate all destinations before changing any.
pub(super) fn insert<const FRONT: bool>(
    m: &Mem,
    q: u32,
    node: u32,
    neighbor: Option<u32>,
) -> Option<(List, Entry, Entry)> {
    let list = read_list(m, q)?;
    let new = read_entry(m, node)?;
    let overlaps = |key: usize| key < list.0 + 12 && list.0 < key + 23;
    if overlaps(new.0) {
        return None;
    }
    let old = if let Some(addr) = neighbor {
        let endpoint = if FRONT { list.1.first } else { list.1.last };
        let other = read_entry(m, addr)?;
        if overlaps(other.0) || other.0.abs_diff(new.0) < 23 || endpoint != addr {
            return None;
        }
        Some(other)
    } else if FRONT {
        return None;
    } else {
        None
    };
    records(|r| {
        let state = refresh(&mut r.lists, list);
        refresh(&mut r.entries, new);
        let (entry, mut other) = if let Some(old) = old {
            refresh(&mut r.entries, old);
            let [a, b] = r.entries.get_disjoint_mut([&new.0, &old.0]);
            (a?, b)
        } else {
            (r.entries.get_mut(&new.0)?, None)
        };
        // SAFETY: the list and disjoint entries are owned by this session.
        // The handle is an integer link, never a pointer into Wii memory.
        unsafe {
            if FRONT {
                ogws_gki_timer_prepend(state, entry, node, other.as_deref_mut()?);
            } else {
                ogws_gki_timer_append(state, entry, node, other.as_deref_mut());
            }
        }
        Some((*state, *entry, other.copied().unwrap_or_default()))
    })
}
