//! Host FIFO order for the four E1 DVD command priorities.
use super::{word, Mem, HEADS};
use guest_cpu::direct::with_native_state;
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct Waiting(pub(super) [VecDeque<u32>; 4]);

pub(super) fn reset() {
    with_native_state(|lists: &mut Waiting| {
        for list in &mut lists.0 {
            list.clear();
        }
    });
}

// A checkpoint or guest interrupt can change the circular list between
// any two blocks. Do not walk an unfamiliar chain. Use the original
// ordered accesses until its sentinel is empty again.
fn access<T>(
    m: &Mem,
    head: u32,
    operation: impl FnOnce(&mut VecDeque<u32>) -> Option<T>,
) -> Option<T> {
    let offset = head.checked_sub(HEADS)?;
    if offset >= 32 || offset % 8 != 0 {
        return None;
    }
    let first = word(m, head)?;
    let last = word(m, head + 4)?;
    with_native_state(|lists: &mut Waiting| {
        let list = &mut lists.0[offset as usize / 8];
        if first != list.front().copied().unwrap_or(head)
            || last != list.back().copied().unwrap_or(head)
        {
            list.clear();
            if first != head || last != head {
                return None;
            }
        }
        operation(list)
    })?
}

pub(super) fn first(m: &Mem, head: u32) -> Option<u32> {
    access(m, head, |list| Some(list.front().copied().unwrap_or(head)))
}

pub(super) fn append(m: &Mem, head: u32, node: u32) -> Option<u32> {
    let view = m.view();
    let start = view.offset(node, 8)?;
    let base = view.offset(HEADS, 32)?;
    if start < base + 32 && base < start + 8 {
        return None;
    }
    access(m, head, |list| {
        // Bound native storage. Duplicates and partially overlapping
        // links need the scalar path even through a RAM mirror.
        if list.len() >= 256 {
            return None;
        }
        for &other in list.iter() {
            if start.abs_diff(view.offset(other, 8)?) < 8 {
                return None;
            }
        }
        let previous = list.back().copied().unwrap_or(head);
        list.push_back(node);
        Some(previous)
    })
}

pub(super) fn remove(m: &Mem, head: u32) -> Option<(u32, u32)> {
    access(m, head, |list| {
        let node = *list.front()?;
        let next = list.get(1).copied().unwrap_or(head);
        // The guest may replace only the successor, keeping both ends.
        if word(m, node)? != next {
            list.clear();
            return None;
        }
        list.pop_front();
        Some((node, next))
    })
}
