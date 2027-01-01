//! Live E1 message FIFOs. The two wait queues are still owned by the
//! scheduler. Keep the descriptor and payload visible to other callers.
use super::{word, Mem};
use crate::{message_queue::MessageQueue, threads::WaitQueueId};
use guest_cpu::direct::with_native_state;
use std::collections::HashMap;

// Bound host allocations even if a guest keeps changing queue addresses
// or presents overlapping buffers. Larger queues use the scalar ABI path.
const MAX_QUEUES: usize = 256;
const MAX_WORDS: u32 = 4096;

#[derive(Default)]
struct Rings(HashMap<usize, Ring>);

struct Ring {
    buffer: u32,
    capacity: u32,
    first: u32,
    fifo: MessageQueue,
}

impl Ring {
    fn import(key: usize, buffer: u32, capacity: u32, first: u32, used: u32, data: &[u8]) -> Self {
        let mut fifo = MessageQueue::new(
            capacity,
            WaitQueueId(key as u32),
            WaitQueueId(key as u32 + 8),
        )
        .unwrap();
        for i in 0..used {
            let at = ((first + i) % capacity) as usize * 4;
            fifo.try_push(u32::from_be_bytes(data[at..at + 4].try_into().unwrap()));
        }
        Self {
            buffer,
            capacity,
            first,
            fifo,
        }
    }

    fn used(&self) -> u32 {
        self.fifo.words().len() as u32
    }
}

fn overlaps(a: usize, n: usize, b: usize, m: usize) -> bool {
    a < b + m && b < a + n
}

pub(super) fn reset(m: &Mem, q: u32) {
    if let Some(key) = m.view().offset(q, 32) {
        with_native_state(|rings: &mut Rings| {
            rings.0.remove(&key);
        });
    }
}

// Reconcile at the ABI boundary. Raw stores and a restored snapshot can
// replace a message without changing the descriptor or a watch counter.
// Only the head can be observed by this call. Check later words as they
// reach the front, before allowing the Rust FIFO to supply their value.
fn transfer<T>(
    m: &Mem,
    q: u32,
    output: Option<u32>,
    apply: impl FnOnce(&mut Ring) -> Option<T>,
) -> Option<T> {
    let view = m.view();
    let key = view.offset(q, 32)?;
    let buffer = word(m, q + 16)?;
    let capacity = word(m, q + 20)?;
    let first = word(m, q + 24)?;
    let used = word(m, q + 28)?;
    if capacity > MAX_WORDS || first >= capacity || used > capacity {
        return None;
    }
    let bytes = capacity as usize * 4;
    let base = view.offset(buffer, bytes)?;
    if overlaps(key, 32, base, bytes) {
        return None;
    }
    if let Some(out) = output {
        let dst = view.offset(out, 4)?;
        if overlaps(dst, 4, key, 32) || overlaps(dst, 4, base, bytes) {
            return None;
        }
    }
    let data = m.ram(buffer, bytes)?;
    with_native_state(|rings: &mut Rings| {
        let current = rings.0.get(&key).is_some_and(|ring| {
            ring.buffer == buffer
                && ring.capacity == capacity
                && ring.first == first
                && ring.used() == used
                && ring.fifo.words().front().is_none_or(|v| {
                    let at = first as usize * 4;
                    v.to_be_bytes() == data[at..at + 4]
                })
        });
        if current {
            return apply(rings.0.get_mut(&key)?);
        }
        if rings.0.len() >= MAX_QUEUES && !rings.0.contains_key(&key) {
            return None;
        }
        let mut ring = Ring::import(key, buffer, capacity, first, used, data);
        let result = apply(&mut ring)?;
        rings.0.insert(key, ring);
        Some(result)
    })?
}

pub(super) struct Enqueue {
    pub buffer: u32,
    pub slot: u32,
    pub used: u32,
}

pub(super) fn send(m: &Mem, q: u32, used: u32, capacity: u32, value: u32) -> Option<Enqueue> {
    transfer(m, q, None, |ring| {
        // Interrupts can change the descriptor after the space check.
        // The scalar path uses the old registers for slot selection.
        if ring.capacity != capacity || ring.used() != used || !ring.fifo.try_push(value) {
            return None;
        }
        let slot = ring.buffer + ((ring.first + used) % capacity) * 4;
        Some(Enqueue {
            buffer: ring.buffer,
            slot,
            used,
        })
    })
}

pub(super) struct Dequeue {
    pub value: u32,
    pub first: u32,
    pub capacity: u32,
    pub used: u32,
}

pub(super) fn receive(m: &Mem, q: u32, out: u32) -> Option<Dequeue> {
    transfer(m, q, Some(out), |ring| {
        let used = ring.used();
        let first = ring.first;
        let value = ring.fifo.try_pop()?;
        ring.first = (first + 1) % ring.capacity;
        Some(Dequeue {
            value,
            first,
            capacity: ring.capacity,
            used,
        })
    })
}

#[cfg(test)]
pub(super) fn contents(m: &Mem, q: u32) -> Option<Vec<u32>> {
    let key = m.view().offset(q, 32)?;
    with_native_state(|rings: &mut Rings| {
        Some(rings.0.get(&key)?.fifo.words().iter().copied().collect())
    })?
}
