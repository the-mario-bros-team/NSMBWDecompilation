//! Application HID host. Its 16 devices and handle map are separate
//! from the lower HID transport pool. Guest addresses are never pointers.
use super::{byte, half, put, store, word, Mem, HID};
use guest_cpu::direct::with_native_state;
use std::ops::Range;

#[cfg(test)]
mod tests;

const FIRST: u32 = HID + 16;
const MAP: u32 = HID + 0x214;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Device {
    address: [u8; 6],
    attributes: u16,
    index: u8,
    subclass: u8,
    application: u8,
    handle: u8,
    used: u8,
    incoming: u8,
    opened: u8,
    mode: u8,
    state: u8,
}

#[repr(C)]
#[derive(Default)]
struct Control {
    callback: u32,
    map: [u8; 16],
    count: u8,
}

#[derive(Default)]
struct Host {
    devices: [Device; 16],
    control: Control,
}

unsafe extern "C" {
    fn ogws_bta_hh_init_device(d: &mut Device, index: u8, state: u8, invalid: u8);
    fn ogws_bta_hh_add_device_to_list(d: &mut Device, handle: u8, mask: u16, subclass: u8, app: u8);
    fn ogws_bta_hh_bind(c: &mut Control, handle: u8, index: u8);
    fn ogws_bta_hh_lookup(c: &Control, handle: u16) -> u8;
    fn ogws_bta_hh_transition(d: &mut Device, next: u8);
    fn ogws_bta_hh_open(c: &mut Control) -> u32;
}

fn offset(m: &Mem, p: u32, base: u32, len: usize) -> Option<usize> {
    let v = m.view();
    v.offset(p, len)?.checked_sub(v.offset(base, 1)?)
}

fn control<T>(mut f: impl FnMut(&mut Control) -> T) -> T {
    with_native_state(|h: &mut Host| f(&mut h.control))
        .unwrap_or_else(|| f(&mut Control::default()))
}

fn device<T>(m: &Mem, p: u32, mut f: impl FnMut(&mut Device) -> T) -> T {
    offset(m, p, FIRST, 32)
        .filter(|d| d % 32 == 0 && d / 32 < 16)
        .and_then(|d| with_native_state(|h: &mut Host| f(&mut h.devices[d / 32])))
        .unwrap_or_else(|| f(&mut Device::default()))
}

// A callback or raw guest store can replace one field without touching
// the others. Always reconcile just the inputs needed by the next block.
fn sync<T: Copy + Eq>(field: &mut T, value: T) -> T {
    if *field != value {
        *field = value;
    }
    *field
}

pub(super) fn enable(m: &mut Mem, base: u32, callback: u32) -> Option<()> {
    store(m, base.wrapping_add(0x224), callback)?;
    if offset(m, base, HID, 1) == Some(0) {
        // The previous dispatch cleared the table. The split loop below
        // will repopulate the device indices and the reverse map.
        with_native_state(|h: &mut Host| {
            *h = Host::default();
            h.control.callback = callback;
        });
    }
    Some(())
}

pub(in crate::direct_sdk) fn callback(m: &Mem, base: u32) -> Option<u32> {
    let value = word(m, base.wrapping_add(0x224))?;
    if offset(m, base, HID, 1) == Some(0) {
        return Some(control(|c| sync(&mut c.callback, value)));
    }
    Some(value)
}

// Each part of the unrolled loop validates all of its stores up front.
// Resume with the current registers, even in the middle of one device.
pub(super) fn initialize(
    m: &mut Mem,
    p: u32,
    fields: Range<usize>,
    index: u8,
    state: u8,
    invalid: u8,
) {
    let mut init = Device::default();
    // SAFETY: C prepares only this owned temporary record.
    unsafe { ogws_bta_hh_init_device(&mut init, index, state, invalid) };
    device(m, p, |d| {
        if fields.contains(&0) {
            d.state = init.state;
        }
        if fields.contains(&1) {
            d.handle = init.handle;
        }
        if fields.contains(&2) {
            d.index = init.index;
        }
    });
    for i in fields {
        let (off, value) = [(28, init.state), (22, init.handle), (18, init.index)][i];
        m.write_u8(p.wrapping_add(off), value).unwrap();
    }
}

pub(super) fn bind(m: &mut Mem, p: u32, index: u8) -> Option<()> {
    m.ram(p, 1)?;
    let value = if let Some(i @ 0..=15) = offset(m, p, MAP, 1) {
        control(|c| {
            // SAFETY: the physical offset identifies one of the 16 entries.
            unsafe { ogws_bta_hh_bind(c, i as u8, index) };
            c.map[i]
        })
    } else {
        index
    };
    m.write_u8(p, value).ok()
}

pub(in crate::direct_sdk) fn lookup(m: &Mem, handle: u32) -> Option<u32> {
    let value = byte(m, MAP.wrapping_add(handle))?;
    if handle >= 16 {
        return Some(value);
    }
    Some(control(|c| {
        sync(&mut c.map[handle as usize], value as u8);
        // SAFETY: C reads a bounded index from the owned map.
        unsafe { ogws_bta_hh_lookup(c, handle as u16).into() }
    }))
}

pub(in crate::direct_sdk) fn register(
    m: &mut Mem,
    p: u32,
    handle: u8,
    mask: u16,
    subclass: u8,
    app: u8,
) -> Option<()> {
    let b = m.ram(p, 25)?;
    let d = device(m, p, |d| {
        // The separate address copy has already returned.
        d.address.copy_from_slice(&b[8..14]);
        d.index = b[18];
        // SAFETY: the record is host-owned. The handle is just data.
        unsafe { ogws_bta_hh_add_device_to_list(d, handle, mask, subclass, app) };
        *d
    });
    m.write_u8(p + 22, d.handle).unwrap();
    m.write_u8(p + 24, d.used).unwrap();
    m.write_u16(p + 14, d.attributes).unwrap();
    m.write_u8(p + 19, d.subclass).unwrap();
    m.write_u8(p + 21, d.application).ok()
}

pub(in crate::direct_sdk) fn used(m: &Mem, p: u32) -> Option<u32> {
    let live = byte(m, p.wrapping_add(24))? as u8;
    Some(device(m, p, |d| sync(&mut d.used, live).into()))
}

pub(in crate::direct_sdk) fn state(m: &Mem, p: u32) -> Option<u32> {
    let live = byte(m, p.wrapping_add(28))? as u8;
    Some(device(m, p, |d| sync(&mut d.state, live).into()))
}

pub(in crate::direct_sdk) fn transition(m: &mut Mem, p: u32, next: u8) -> Option<()> {
    let dst = p.wrapping_add(28);
    m.ram(dst, 1)?;
    let state = device(m, p, |d| {
        // SAFETY: only the owned device's state changes.
        unsafe { ogws_bta_hh_transition(d, next) };
        d.state
    });
    m.write_u8(dst, state).ok()
}

pub(super) fn index(m: &Mem, p: u32) -> Option<u8> {
    let value = byte(m, p.wrapping_add(18))? as u8;
    Some(device(m, p, |d| sync(&mut d.index, value)))
}

pub(in crate::direct_sdk) fn handle(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(22))? as u8;
    Some(device(m, p, |d| sync(&mut d.handle, value).into()))
}

pub(super) fn application(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(21))? as u8;
    Some(device(m, p, |d| sync(&mut d.application, value).into()))
}

pub(super) fn mode(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(27))? as u8;
    Some(device(m, p, |d| sync(&mut d.mode, value).into()))
}

pub(super) fn open(m: &mut Mem, p: u32) -> Option<[u32; 5]> {
    let fields = p.wrapping_add(14);
    let count = byte(m, HID + 0x22d)? as u8;
    m.ram(fields, 9)?;
    let n = control(|c| {
        sync(&mut c.count, count);
        // SAFETY: C increments the byte and returns the full sum.
        unsafe { ogws_bta_hh_open(c) }
    });
    m.write_u8(HID + 0x22d, n as u8).unwrap();
    let b = m.ram(fields, 9).unwrap();
    let mask = half(m, fields).unwrap();
    Some(device(m, p, |d| {
        d.handle = b[8];
        d.subclass = b[5];
        d.attributes = mask;
        d.application = b[7];
        [
            n,
            d.handle.into(),
            d.subclass.into(),
            d.attributes.into(),
            d.application.into(),
        ]
    }))
}

pub(super) fn opened(m: &mut Mem, p: u32, base: u32) -> Option<u32> {
    m.ram(base.wrapping_add(0x224), 4)?;
    put(m, p.wrapping_add(26), 1)?;
    device(m, p, |d| d.opened = 1);
    // The opened flag can overwrite one byte of the callback.
    callback(m, base)
}

pub(super) fn finish(m: &mut Mem, p: u32) -> Option<()> {
    put(m, p.wrapping_add(25), 0)?;
    device(m, p, |d| d.incoming = 0);
    Some(())
}

pub(super) fn input(m: &Mem, p: u32) -> Option<[u32; 3]> {
    let b = m.ram(p.wrapping_add(19), 9)?;
    Some(device(m, p, |d| {
        d.mode = b[8];
        d.subclass = b[0];
        d.application = b[2];
        [d.mode.into(), d.subclass.into(), d.application.into()]
    }))
}
