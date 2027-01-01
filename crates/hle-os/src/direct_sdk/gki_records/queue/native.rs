//! Broadcom queue records for one direct session. The guest can swap
//! queues at a checkpoint or splice links between the split E1 blocks.
//! Never follow an unfamiliar chain. Resume native ownership when empty.
use super::{word, Mem, QueueUpdate};
use guest_cpu::direct::with_native_state;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(super) struct Queue {
    pub first: u32,
    pub last: u32,
    pub count: u16,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(super) struct Header {
    pub next: u32,
    pub status: u8,
}

unsafe extern "C" {
    fn ogws_gki_init_q(q: &mut Queue);
    fn ogws_gki_enqueue(q: &mut Queue, data: u32, header: &mut Header, tail: &mut Header);
    fn ogws_gki_dequeue(q: &mut Queue, header: &mut Header);
}

#[derive(Default)]
struct Packets {
    queue: Queue,
    // Data handles are the keys. Links contain the corresponding header
    // handles (data - 8). No Wii address is dereferenced by C.
    headers: HashMap<u32, Header>,
}

#[derive(Default)]
struct Queues(HashMap<usize, Packets>);

pub(super) fn init(m: &Mem, base: u32) -> Queue {
    if let Some(key) = m.view().offset(base, 10) {
        with_native_state(|lists: &mut Queues| lists.0.remove(&key));
    }
    let mut q = Queue::default();
    // SAFETY: gki_buffer.c receives only an exclusive host BUFFER_Q.
    unsafe { ogws_gki_init_q(&mut q) };
    q
}

// Bound allocations for arbitrary RAM descriptors and malformed chains.
// A mismatched endpoint or link drops the host list. Aliasing records
// and partial headers always use the ordered ABI stores.
fn update(
    m: &Mem,
    q: &QueueUpdate,
    op: impl FnOnce(&mut Packets, u32) -> Option<Header>,
) -> Option<(Queue, Header)> {
    let view = m.view();
    let key = view.offset(q.base, 10)?;
    let block = view.offset(q.block, 8)?;
    if block < key + 10 && key < block + 8 {
        return None;
    }
    let first = word(m, q.base)?;
    let last = word(m, q.base + 4)?;
    with_native_state(|lists: &mut Queues| {
        if first == 0 && last == 0 && q.count == 0 {
            if lists.0.len() >= 256 && !lists.0.contains_key(&key) {
                return None;
            }
            let packets = lists.0.entry(key).or_default();
            packets.headers.clear();
            packets.queue = Queue::default();
        }
        let packets = lists.0.get_mut(&key)?;
        let state = packets.queue;
        if state.last == last && u32::from(state.count) == q.count {
            if let Some(header) = op(packets, first) {
                return Some((packets.queue, header));
            }
        }
        lists.0.remove(&key);
        None
    })?
}

pub(super) fn enqueue<const FIRST: bool>(
    m: &Mem,
    q: &QueueUpdate,
    data: u32,
) -> Option<(Queue, Header)> {
    update(m, q, |packets, first| {
        let state = &mut packets.queue;
        if state.first != first
            || FIRST != (first == 0)
            || data == 0
            || q.block == 0
            || data != q.block.wrapping_add(8)
            || packets.headers.len() >= 256
        {
            return None;
        }
        let view = m.view();
        let block = view.offset(q.block, 8)?;
        for &other in packets.headers.keys() {
            if block.abs_diff(view.offset(other.wrapping_sub(8), 8)?) < 8 {
                return None;
            }
        }
        let mut unused = Header::default();
        let tail = if FIRST {
            &mut unused
        } else {
            // E1's append already exposed the new link in RAM.
            if word(m, state.last.wrapping_sub(8))? != q.block {
                return None;
            }
            packets.headers.get_mut(&state.last)?
        };
        let mut header = Header::default();
        // SAFETY: three distinct, exclusive host records. C never retains
        // their addresses. The integer handle is used only for arithmetic.
        unsafe { ogws_gki_enqueue(state, data, &mut header, tail) };
        packets.headers.insert(data, header);
        Some(header)
    })
}

pub(super) fn dequeue<const LAST: bool>(m: &Mem, q: &QueueUpdate) -> Option<(Queue, Header)> {
    update(m, q, |packets, first| {
        let state = &mut packets.queue;
        let data = q.block.wrapping_add(8);
        if state.first != data {
            return None;
        }
        let mut header = packets.headers.remove(&data)?;
        // For a non-final pop E1 has already advanced the endpoint. Verify
        // the link as well, even when the count and tail are unchanged.
        let visible = if LAST {
            data
        } else {
            header.next.wrapping_add(8)
        };
        if first != visible || LAST != (header.next == 0) || word(m, q.block)? != header.next {
            return None;
        }
        // SAFETY: exclusive host descriptor and its removed first header.
        unsafe { ogws_gki_dequeue(state, &mut header) };
        Some(header)
    })
}
