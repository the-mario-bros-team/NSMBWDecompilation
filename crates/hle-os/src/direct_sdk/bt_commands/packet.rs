//! Broadcom controller packets owned by one native session. BT_HDR is
//! big endian in E1 RAM. Commands and event data use Bluetooth wire order.
use super::{half, Mem};
use guest_cpu::direct::with_native_state;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

const CAPACITY: usize = 3 + u8::MAX as usize;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Header {
    event: u16,
    len: u16,
    offset: u16,
    layer: u16,
}

#[repr(C)]
struct Packet {
    header: Header,
    stream: [u8; CAPACITY],
}

impl Default for Packet {
    fn default() -> Self {
        Self {
            header: Header::default(),
            stream: [0; CAPACITY],
        }
    }
}

#[derive(Default)]
struct Slot {
    packet: Packet,
    // Name and vendor packets can be split between several copy loops.
    // This is the initialized prefix, independent of the declared length.
    used: usize,
}

#[derive(Default)]
struct Packets(HashMap<usize, Slot>);

unsafe extern "C" {
    fn ogws_hcic_command(
        packet: &mut Packet,
        opcode: u16,
        length: u16,
        params: *const u8,
        count: u8,
    );
    fn ogws_btu_opcode(packet: &Packet) -> u16;
    fn ogws_btu_event(packet: &Packet, code: &mut u8, length: &mut u8);
}

// Bound storage even for untrusted descriptors. A restored checkpoint or
// a recycled GKI buffer can replace a packet without changing its handle.
fn slot<R>(key: Option<usize>, mut op: impl FnMut(&mut Slot) -> R) -> R {
    key.and_then(|key| {
        with_native_state(|slots: &mut Packets| {
            if slots.0.len() >= 256 && !slots.0.contains_key(&key) {
                slots.0.clear();
            }
            op(slots.0.entry(key).or_default())
        })
    })
    .unwrap_or_else(|| op(&mut Slot::default()))
}

fn header(m: &Mem, base: u32) -> Option<Header> {
    m.ram(base, 8)?;
    Some(Header {
        event: half(m, base)?,
        len: half(m, base + 2)?,
        offset: half(m, base + 4)?,
        layer: half(m, base + 6)?,
    })
}

pub(super) fn command(
    m: &mut Mem,
    base: u32,
    opcode: u16,
    length: u16,
    params: &[u8],
    checked: usize,
) -> Option<u32> {
    let count = u8::try_from(params.len()).ok()?;
    m.ram(base, 11usize.checked_add(checked.max(params.len()))?)?;
    let initial = header(m, base)?;
    slot(m.view().offset(base, 8), |s| {
        s.packet.header = initial;
        // SAFETY: count bytes are readable even when the slice is empty.
        // C writes at most 3 + 255 bytes and keeps no pointers.
        unsafe { ogws_hcic_command(&mut s.packet, opcode, length, params.as_ptr(), count) };
        s.used = 3 + params.len();
        let h = s.packet.header;
        m.write_u16(base + 2, h.len).unwrap();
        m.write_u16(base + 4, h.offset).unwrap();
        for (i, &b) in s.packet.stream[..s.used].iter().enumerate() {
            m.write_u8(base + 8 + i as u32, b).unwrap();
        }
    });
    Some(base + 11)
}

// Only two bytes are required for a dispatch. Keep the full payload when
// available, without making a malformed length or a truncated tail fault.
fn receive<R>(m: &Mem, base: u32, addr: u32, mut op: impl FnMut(&Packet) -> R) -> Option<R> {
    let first = m.ram(addr, 2)?;
    let h = header(m, base).unwrap_or_default();
    let bytes = if (2..=CAPACITY).contains(&usize::from(h.len)) {
        m.ram(addr, usize::from(h.len)).unwrap_or(first)
    } else {
        first
    };
    Some(slot(m.view().offset(base, 8), |s| {
        let p = &mut s.packet;
        if p.header != h || s.used != bytes.len() || &p.stream[..s.used] != bytes {
            p.header = h;
            p.stream[..bytes.len()].copy_from_slice(bytes);
            s.used = bytes.len();
        }
        op(p)
    }))
}

// The copy hook runs separately. Pick up the destination only after it
// returns, so callbacks and aliased copies remain visible.
pub(in crate::direct_sdk) fn saved(m: &Mem, base: u32) {
    if let Some(h) = header(m, base) {
        let addr = base.wrapping_add(8 + u32::from(h.offset));
        if (2..=CAPACITY).contains(&usize::from(h.len)) {
            receive(m, base, addr, |_| ());
        }
    }
}

pub(in crate::direct_sdk) fn opcode(m: &Mem, base: u32, addr: u32) -> Option<u32> {
    // SAFETY: receive verified the two little-endian opcode bytes.
    receive(m, base, addr, |p| u32::from(unsafe { ogws_btu_opcode(p) }))
}

pub(in crate::direct_sdk) fn event(m: &Mem, base: u32, addr: u32) -> Option<(u32, u32)> {
    receive(m, base, addr, |p| {
        let (mut code, mut length) = (0, 0);
        // SAFETY: two verified bytes and two distinct writable outputs.
        unsafe { ogws_btu_event(p, &mut code, &mut length) };
        (u32::from(code), u32::from(length))
    })
}

#[repr(C)]
#[derive(Default)]
struct Window {
    queued: u16,
    credits: u16,
}

unsafe extern "C" {
    fn ogws_btu_refill(window: &mut Window) -> u32;
    fn ogws_btu_send(window: &mut Window) -> u32;
    fn ogws_btu_complete(window: &mut Window, credits: u8);
}

// E1 uses one local controller. Reload the counter after each interrupt
// or call, even when the packet occupies the same physical bytes.
fn window<T>(mut op: impl FnMut(&mut Window) -> T) -> T {
    with_native_state(&mut op).unwrap_or_else(|| op(&mut Window::default()))
}

pub(in crate::direct_sdk) fn credits(m: &Mem, addr: u32) -> Option<u32> {
    let observed = half(m, addr)?;
    Some(window(|w| {
        if w.credits != observed {
            w.credits = observed;
        }
        u32::from(w.credits)
    }))
}

pub(in crate::direct_sdk) fn refill(queued: u16) -> u32 {
    window(|w| {
        w.queued = queued;
        // SAFETY: C accesses only this host record and keeps no pointer.
        unsafe { ogws_btu_refill(w) }
    })
}

pub(in crate::direct_sdk) fn send(observed: u16) -> u32 {
    window(|w| {
        w.credits = observed;
        // SAFETY: only the exclusive host window is modified.
        unsafe { ogws_btu_send(w) }
    })
}

pub(in crate::direct_sdk) fn complete(credits: u8) -> u16 {
    window(|w| {
        // SAFETY: only the exclusive host window is modified.
        unsafe { ogws_btu_complete(w, credits) };
        w.credits
    })
}
