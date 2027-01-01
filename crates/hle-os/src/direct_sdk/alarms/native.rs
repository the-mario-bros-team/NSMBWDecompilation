//! Session-owned OSAlarm records and the decrementer's active queue.
//! Handlers and links are 32-bit handles. Time is sampled by the caller,
//! which can restore RAM or run an interrupt between any two blocks.
use super::{ticks, word, Mem, FIRE, NEXT, PERIOD, PREV, START};
use guest_cpu::direct::with_native_state;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Alarm {
    pub fire: u64,
    pub period: u64,
    pub start: u64,
    pub handler: u32,
    pub prev: u32,
    pub next: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Queue {
    pub head: u32,
    pub tail: u32,
}

unsafe extern "C" {
    fn ogws_alarm_arm(alarm: &mut Alarm, start: u64, period: u64, count: u64, handler: u32);
    fn ogws_alarm_insert(alarm: &mut Alarm, iter: &mut Alarm, handle: u32, cursor: u32);
    fn ogws_alarm_append(queue: &mut Queue, alarm: &mut Alarm, handle: u32);
    fn ogws_alarm_remove_head(queue: &mut Queue, alarm: &Alarm);
    fn ogws_alarm_take(alarm: &mut Alarm) -> u32;
}

#[derive(Default)]
struct Alarms {
    queue: Queue,
    nodes: HashMap<usize, Alarm>,
}

fn records<R>(mut op: impl FnMut(&mut Alarms) -> R) -> R {
    with_native_state(|r: &mut Alarms| {
        // Leave room for a pair of fresh descriptors even after long
        // runs that reuse the same queue with different alarm addresses.
        if r.nodes.len() >= 511 {
            r.nodes.clear();
        }
        op(r)
    })
    .unwrap_or_else(|| op(&mut Alarms::default()))
}

fn read(m: &Mem, addr: u32) -> Option<(usize, Alarm)> {
    let index = m.view().offset(addr, 40)?;
    Some((
        index,
        Alarm {
            fire: ticks(m, addr + FIRE)?,
            period: ticks(m, addr + PERIOD)?,
            start: ticks(m, addr + START)?,
            handler: word(m, addr)?,
            prev: word(m, addr + PREV)?,
            next: word(m, addr + NEXT)?,
        },
    ))
}

impl Alarms {
    fn refresh(&mut self, (index, observed): (usize, Alarm)) -> &mut Alarm {
        let node = self.nodes.entry(index).or_insert(observed);
        if *node != observed {
            *node = observed;
        }
        node
    }

    fn reload(&mut self, observed: Queue) {
        if self.queue != observed {
            self.queue = observed;
        }
    }
}

fn descriptor(m: &Mem, base: u32) -> Option<Queue> {
    m.ram(base, 8)?;
    Some(Queue {
        head: word(m, base)?,
        tail: word(m, base + 4)?,
    })
}

pub(super) fn queue(m: &Mem, base: u32, mut op: impl FnMut(&mut Queue)) -> Option<Queue> {
    let q = descriptor(m, base)?;
    Some(records(|r| {
        r.reload(q);
        op(&mut r.queue);
        r.queue
    }))
}

pub(super) fn node(m: &Mem, addr: u32, mut op: impl FnMut(&mut Alarm)) -> Option<Alarm> {
    let observed = read(m, addr)?;
    Some(records(|r| {
        let a = r.refresh(observed);
        op(a);
        *a
    }))
}

// The partial block already has the start, period and elapsed count
// in registers. It can resume after an edit to the fields in memory.
pub(super) fn arm(m: &Mem, addr: u32, start: u64, period: u64, count: u64, handler: u32) -> Alarm {
    let publish = |a: &mut Alarm| {
        // SAFETY: C only writes the two fields of this owned alarm.
        unsafe { ogws_alarm_arm(a, start, period, count, handler) };
    };
    node(m, addr, publish).unwrap_or_else(|| {
        let mut short = Alarm::default();
        publish(&mut short);
        short
    })
}

pub(super) fn insert(m: &Mem, addr: u32, cursor: u32) -> Option<(Alarm, u32)> {
    let current = read(m, addr)?;
    let next = read(m, cursor)?;
    if current.0.abs_diff(next.0) < 40 {
        return None;
    }
    records(|r| {
        r.refresh(current);
        r.refresh(next);
        let [a, b] = r.nodes.get_disjoint_mut([&current.0, &next.0]);
        let (a, b) = (a?, b?);
        // SAFETY: the two exclusive records are disjoint and no guest
        // pointer is dereferenced by C.
        unsafe { ogws_alarm_insert(a, b, addr, cursor) };
        Some((*a, b.prev))
    })
}

// Queue stores may overlap the incoming record through another RAM mirror.
// Such cases must preserve scalar reads after each preceding store.
pub(super) fn update<const REMOVE: bool>(m: &Mem, base: u32, addr: u32) -> Option<(Queue, Alarm)> {
    let key = m.view().offset(base, 8)?;
    let q = descriptor(m, base)?;
    let a = read(m, addr)?;
    if key < a.0 + 40 && a.0 < key + 8 {
        return None;
    }
    records(|r| {
        r.reload(q);
        r.refresh(a);
        let node = r.nodes.get_mut(&a.0)?;
        // SAFETY: the host queue and alarm live in distinct storage.
        unsafe {
            if REMOVE {
                ogws_alarm_remove_head(&mut r.queue, node);
            } else {
                ogws_alarm_append(&mut r.queue, node, addr);
            }
        }
        Some((r.queue, *node))
    })
}

pub(super) fn take(m: &Mem, addr: u32) -> Option<(u32, u64)> {
    let mut handler = 0;
    let a = node(m, addr, |a| {
        // SAFETY: the handler is returned as an integer and cleared.
        handler = unsafe { ogws_alarm_take(a) };
    })?;
    Some((handler, a.period))
}
