//! BTA HID messages use BT_HDR plus native fields. E1 callers can
//! replace a queued buffer or individual
//! fields, even when the event and device handle stay the same.
use super::{half, header, live_header, slot, Header, Mem};
use crate::direct_sdk::{byte, word};

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq)]
pub(super) struct Enable {
    callback: u32,
    mask: u8,
}

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq)]
pub(in crate::direct_sdk) struct Command {
    pub kind: u8,
    pub parameter: u8,
    pub report: u8,
    pub length: u16,
    pub buffer: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq)]
pub(in crate::direct_sdk) struct Maintenance {
    pub attributes: u16,
    event: u16,
    pub subclass: u8,
    pub application: u8,
}

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq)]
pub(super) struct Callback {
    data: u32,
    buffer: u32,
}

#[derive(Default, Clone, Copy, PartialEq)]
pub(super) enum Body {
    #[default]
    Empty,
    Enable(Enable),
    Command(Command),
    Add(Maintenance),
    Callback(Callback),
}

unsafe extern "C" {
    fn ogws_bta_hh_enable(h: &mut Header, e: &mut Enable, mask: u8, callback: u32);
    fn ogws_bta_hh_send_data(h: &mut Header, cmd: &mut Command, handle: u16, data: u32);
    fn ogws_bta_hh_add(h: &mut Header, dev: &mut Maintenance, mask: u16, subclass: u8, app: u8);
    fn ogws_bta_hh_cback(h: &mut Header, cb: &mut Callback, event: u16, handle: u16, data: u32);
}

fn remember(m: &Mem, p: u32, h: Header, body: Body) -> Body {
    slot(m.view().offset(p, 8), |s| {
        if s.packet.header != h || s.hid != body {
            s.packet.header = h;
            s.hid = body;
        }
        s.used = 0;
        s.hid
    })
}

pub(in crate::direct_sdk) fn event(m: &Mem, p: u32) -> Option<u16> {
    match live_header(m, p) {
        Some(h) => Some(h.event),
        None => half(m, p),
    }
}

pub(in crate::direct_sdk) fn queue(m: &mut Mem, p: u32) -> Option<()> {
    m.ram(p, 2)?;
    if let Some(mut h) = header(m, p) {
        h.event = 0x170e;
        remember(m, p, h, Body::Empty);
    }
    m.write_u16(p, 0x170e).ok()
}

pub(in crate::direct_sdk) fn enable(m: &mut Mem, p: u32, mask: u8, callback: u32) -> Option<()> {
    m.ram(p, 52)?;
    let mut h = header(m, p)?;
    let mut e = Enable::default();
    // SAFETY: both outputs are distinct host locals. The callback is opaque.
    unsafe { ogws_bta_hh_enable(&mut h, &mut e, mask, callback) };
    remember(m, p, h, Body::Enable(e));
    m.write_u16(p, h.event).unwrap();
    m.write_u32(p + 48, e.callback).unwrap();
    m.write_u8(p + 8, e.mask).ok()
}

fn enabled(m: &Mem, p: u32) -> Option<Enable> {
    let h = header(m, p)?;
    let value = Enable {
        callback: word(m, p.wrapping_add(48))?,
        mask: byte(m, p.wrapping_add(8))? as u8,
    };
    match remember(m, p, h, Body::Enable(value)) {
        Body::Enable(e) => Some(e),
        _ => unreachable!(),
    }
}

pub(in crate::direct_sdk) fn enable_mask(m: &Mem, p: u32) -> Option<u32> {
    match enabled(m, p) {
        Some(e) => Some(e.mask.into()),
        None => byte(m, p.wrapping_add(8)),
    }
}

pub(in crate::direct_sdk) fn enable_callback(m: &Mem, p: u32) -> Option<u32> {
    match enabled(m, p) {
        Some(e) => Some(e.callback),
        None => word(m, p.wrapping_add(48)),
    }
}

pub(in crate::direct_sdk) fn post_write(
    m: &mut Mem,
    p: u32,
    handle: u16,
    payload: u32,
) -> Option<()> {
    m.ram(p, 20)?;
    let mut h = header(m, p)?;
    let mut cmd = Command::default();
    // SAFETY: C only fills the header and the owned command record.
    unsafe { ogws_bta_hh_send_data(&mut h, &mut cmd, handle, payload) };
    remember(m, p, h, Body::Command(cmd));
    m.write_u16(p, h.event).unwrap();
    m.write_u16(p + 6, h.layer).unwrap();
    m.write_u8(p + 8, cmd.kind).unwrap();
    m.write_u16(p + 12, cmd.length).unwrap();
    m.write_u8(p + 9, cmd.parameter).unwrap();
    m.write_u32(p + 16, cmd.buffer).unwrap();
    m.write_u8(p + 10, cmd.report).ok()
}

pub(in crate::direct_sdk) fn command(m: &Mem, p: u32) -> Option<Command> {
    let b = m.ram(p.wrapping_add(8), 12)?;
    let value = Command {
        kind: b[0],
        parameter: b[1],
        report: b[2],
        length: u16::from_be_bytes([b[4], b[5]]),
        buffer: u32::from_be_bytes(b[8..12].try_into().unwrap()),
    };
    let Some(h) = header(m, p) else {
        return Some(value);
    };
    match remember(m, p, h, Body::Command(value)) {
        Body::Command(cmd) => Some(cmd),
        _ => unreachable!(),
    }
}

pub(in crate::direct_sdk) fn kind(m: &Mem, p: u32) -> Option<u32> {
    match command(m, p) {
        Some(cmd) => Some(cmd.kind.into()),
        None => byte(m, p.wrapping_add(8)),
    }
}

pub(in crate::direct_sdk) fn parameter(m: &Mem, p: u32) -> Option<u32> {
    match command(m, p) {
        Some(cmd) => Some(cmd.parameter.into()),
        None => byte(m, p.wrapping_add(9)),
    }
}

pub(in crate::direct_sdk) fn add(
    m: &mut Mem,
    p: u32,
    mask: u16,
    subclass: u8,
    app: u8,
) -> Option<()> {
    m.ram(p, 20)?;
    let mut h = header(m, p)?;
    let mut dev = Maintenance::default();
    // SAFETY: C writes host fields only. The address and descriptor are
    // copied in separate E1 dispatches.
    unsafe { ogws_bta_hh_add(&mut h, &mut dev, mask, subclass, app) };
    remember(m, p, h, Body::Add(dev));
    m.write_u16(p, h.event).unwrap();
    m.write_u16(p + 16, dev.event).unwrap();
    m.write_u16(p + 6, h.layer).unwrap();
    m.write_u16(p + 14, dev.attributes).unwrap();
    m.write_u8(p + 18, dev.subclass).unwrap();
    m.write_u8(p + 19, dev.application).ok()
}

pub(in crate::direct_sdk) fn maintenance(m: &Mem, p: u32) -> Option<Maintenance> {
    let b = m.ram(p.wrapping_add(14), 6)?;
    let dev = Maintenance {
        attributes: u16::from_be_bytes([b[0], b[1]]),
        event: u16::from_be_bytes([b[2], b[3]]),
        subclass: b[4],
        application: b[5],
    };
    let Some(h) = header(m, p) else {
        return Some(dev);
    };
    match remember(m, p, h, Body::Add(dev)) {
        Body::Add(d) => Some(d),
        _ => unreachable!(),
    }
}

pub(in crate::direct_sdk) fn sub_event(m: &Mem, p: u32) -> Option<u16> {
    match maintenance(m, p) {
        Some(d) => Some(d.event),
        None => half(m, p.wrapping_add(16)),
    }
}

pub(in crate::direct_sdk) fn attributes(m: &Mem, p: u32) -> Option<u16> {
    match maintenance(m, p) {
        Some(d) => Some(d.attributes),
        None => half(m, p.wrapping_add(14)),
    }
}

pub(in crate::direct_sdk) fn send(
    m: &mut Mem,
    p: u32,
    event: u16,
    handle: u16,
    data: u32,
    saved: u32,
) -> Option<u32> {
    m.ram(p, 16)?;
    m.ram(saved, 4)?;
    let mut h = header(m, p)?;
    let mut cb = Callback::default();
    // SAFETY: both outputs are local, and no pointer is retained.
    unsafe { ogws_bta_hh_cback(&mut h, &mut cb, event, handle, data) };
    m.write_u16(p, h.event).unwrap();
    m.write_u16(p + 6, h.layer).unwrap();
    m.write_u32(p + 8, cb.data).unwrap();
    cb.buffer = word(m, saved).unwrap();
    m.write_u32(p + 12, cb.buffer).unwrap();
    remember(m, p, h, Body::Callback(cb));
    Some(cb.buffer)
}

pub(in crate::direct_sdk) fn callback_buffer(m: &Mem, p: u32) -> Option<u32> {
    let buffer = word(m, p.wrapping_add(12))?;
    if let (Some(h), Some(data)) = (header(m, p), word(m, p.wrapping_add(8))) {
        let cb = Callback { data, buffer };
        if let Body::Callback(c) = remember(m, p, h, Body::Callback(cb)) {
            return Some(c.buffer);
        }
    }
    Some(buffer)
}
