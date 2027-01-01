//! Broadcom controller packets owned by one native session. BT_HDR is
//! big endian in E1 RAM. Commands and event data use Bluetooth wire order.
use super::{half, Mem};
use guest_cpu::direct::with_native_state;
use std::collections::HashMap;

pub(in crate::direct_sdk) mod hh;
pub(in crate::direct_sdk) mod l2cap;
pub mod runtime;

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
    hid: hh::Body,
    // Name and vendor packets can be split between several copy loops.
    // This is the initialized prefix, independent of the declared length.
    used: usize,
}

#[derive(Default)]
struct Packets(HashMap<usize, Slot>, Option<(usize, u64)>);

impl Packets {
    fn entry(&mut self, key: usize) -> &mut Slot {
        if self.0.len() >= 256 && !self.0.contains_key(&key) {
            self.0.clear();
        }
        self.0.entry(key).or_default()
    }
}

unsafe extern "C" {
    fn ogws_hcic_command(
        packet: &mut Packet,
        opcode: u16,
        length: u16,
        params: *const u8,
        count: u8,
    );
    fn ogws_btu_opcode(packet: &Packet) -> u16;
    fn ogws_hidh_receive(h: &mut Header, data: u8, parameter: &mut u8, report: &mut u8) -> u8;
    fn ogws_hidh_prepend(h: &mut Header, kind: u8, param: u32) -> u32;
    fn ogws_hidh_publish(h: &mut Header, copied: u32, extra: u32);
    fn ogws_btu_event(packet: &Packet, code: &mut u8, length: &mut u8);
}

// Bound storage even for untrusted descriptors. A restored checkpoint or
// a recycled GKI buffer can replace a packet without changing its handle.
fn slot<R>(key: Option<usize>, mut op: impl FnMut(&mut Slot) -> R) -> R {
    key.and_then(|key| {
        with_native_state(|slots: &mut Packets| {
            // Direct SDK calls can also touch overlapping packet views.
            slots.1 = None;
            op(slots.entry(key))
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

// A packet may have come from HCI or a guest copy. Only require the
// requested field when a descriptor straddles the end of RAM.
pub(in crate::direct_sdk) fn report_offset(m: &Mem, base: u32) -> Option<u16> {
    Some(match live_header(m, base) {
        Some(h) => h.offset,
        None => half(m, base.wrapping_add(4))?,
    })
}

pub(in crate::direct_sdk) fn report_length(m: &Mem, base: u32) -> Option<u16> {
    Some(match live_header(m, base) {
        Some(h) => h.len,
        None => half(m, base.wrapping_add(2))?,
    })
}

pub(in crate::direct_sdk) fn report_layer(m: &Mem, base: u32) -> Option<u16> {
    Some(match live_header(m, base) {
        Some(h) => h.layer,
        None => half(m, base.wrapping_add(6))?,
    })
}

fn live_header(m: &Mem, base: u32) -> Option<Header> {
    let live = header(m, base)?;
    Some(slot(m.view().offset(base, 8), |s| {
        if s.packet.header != live {
            s.packet.header = live;
            s.used = 0;
        }
        s.packet.header
    }))
}

// HID and HCI reuse GKI buffers. A change of offset or length invalidates
// the old stream prefix. The HID body may be larger than an HCI command.
fn report(m: &Mem, base: u32, h: Header) {
    slot(m.view().offset(base, 8), |s| {
        s.packet.header = h;
        s.used = 0;
    });
}

pub(in crate::direct_sdk) struct Indication {
    pub kind: u32,
    pub parameter: u32,
    pub report: u32,
    pub length: u32,
    pub offset: u32,
}

pub(in crate::direct_sdk) fn consume(m: &mut Mem, base: u32, data: u8) -> Option<Indication> {
    let mut h = match live_header(m, base) {
        Some(h) => h,
        None => Header {
            len: half(m, base.wrapping_add(2))?,
            offset: half(m, base.wrapping_add(4))?,
            ..Header::default()
        },
    };
    // E1 keeps the full arithmetic results in registers and truncates
    // only the two stores, including on a zero-length report.
    let length = u32::from(h.len).wrapping_sub(1);
    let offset = u32::from(h.offset) + 1;
    let (mut parameter, mut rep) = (0, 0);
    // SAFETY: the header and two output bytes are distinct host locals.
    let kind = unsafe { ogws_hidh_receive(&mut h, data, &mut parameter, &mut rep) };
    report(m, base, h);
    m.write_u16(base.wrapping_add(2), h.len).unwrap();
    m.write_u16(base.wrapping_add(4), h.offset).unwrap();
    Some(Indication {
        kind: kind.into(),
        parameter: parameter.into(),
        report: rep.into(),
        length,
        offset,
    })
}

pub(in crate::direct_sdk) fn prepend(
    m: &mut Mem,
    base: u32,
    kind: u8,
    param: u32,
) -> Option<(u32, u32)> {
    let mut h = header(m, base).unwrap_or_default();
    let field = base.wrapping_add(4);
    h.offset = half(m, field)?;
    // SAFETY: C adjusts the local offset, without touching the payload.
    let value = unsafe { ogws_hidh_prepend(&mut h, kind, param) };
    let dest = base.wrapping_add(8 + u32::from(h.offset));
    m.ram(dest, 1)?;
    report(m, base, h);
    m.write_u16(field, h.offset).unwrap();
    m.write_u8(dest, value as u8).unwrap();
    Some((dest, value))
}

pub(in crate::direct_sdk) fn publish(
    m: &mut Mem,
    base: u32,
    copied: u32,
    extra: u32,
) -> Option<()> {
    let field = base.wrapping_add(2);
    m.ram(field, 2)?;
    let mut h = live_header(m, base).unwrap_or_default();
    // SAFETY: C updates only the length in the owned header.
    unsafe { ogws_hidh_publish(&mut h, copied, extra) };
    report(m, base, h);
    m.write_u16(field, h.len).ok()
}

impl Packet {
    fn command(&mut self, opcode: u16, length: u16, params: &[u8]) {
        let count = u8::try_from(params.len()).unwrap();
        // SAFETY: count bytes are readable even when the slice is empty.
        // C writes at most 3 + 255 bytes and keeps no pointers.
        unsafe { ogws_hcic_command(self, opcode, length, params.as_ptr(), count) };
    }
}

pub(super) fn command(
    m: &mut Mem,
    base: u32,
    opcode: u16,
    length: u16,
    params: &[u8],
    checked: usize,
) -> Option<u32> {
    u8::try_from(params.len()).ok()?;
    m.ram(base, 11usize.checked_add(checked.max(params.len()))?)?;
    let initial = header(m, base)?;
    slot(m.view().offset(base, 8), |s| {
        s.packet.header = initial;
        s.packet.command(opcode, length, params);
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
