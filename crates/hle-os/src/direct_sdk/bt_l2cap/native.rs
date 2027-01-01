//! The E1 host has eight registered services, ten channels and four
//! links. Only the actual pool slots persist. An unaligned, truncated or
//! synthetic descriptor still gets the same field-level RAM checks.
use super::{byte, half, put, store, word, Mem, TRACE};
use guest_cpu::direct::with_native_state;

mod links;
pub mod runtime;
pub(in crate::direct_sdk) use links::*;

#[cfg(test)]
mod tests;

const SERVICES: u32 = TRACE + 0x650;
const CHANNELS: u32 = TRACE + 0x178;
const LINKS: u32 = TRACE + 8;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Service {
    pub active: u8,
    pub psm: u16,
    pub api: [u32; 10],
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Channel {
    pub state: u32,
    pub next: u32,
    pub owner: u32,
    pub service: u32,
    pub local_cid: u16,
    pub remote_cid: u16,
    pub mtu: u16,
    pub peer_mtu: u16,
    pub flush: u16,
    pub configured: u8,
    pub local_id: u8,
    pub remote_id: u8,
    pub active: u8,
}

#[derive(Default)]
struct Host {
    services: [Service; 8],
    channels: [Channel; 10],
    links: [Link; 4],
    window: Window,
    receiving: u32,
    views: runtime::Views,
}

unsafe extern "C" {
    fn ogws_l2c_invalid_psm(psm: u16) -> u8;
    fn ogws_l2c_allocate_rcb(service: &mut Service, psm: u16);
    fn ogws_l2c_register(service: &mut Service, table: &[u32; 10]);
    fn ogws_l2c_connect(channel: &mut Channel, id: u8, service: u32, cid: u16);
    fn ogws_l2c_config(channel: &mut Channel, completed: u8) -> u8;
}

// The two virtual aliases of a slot always have the same physical key.
// No RAM slice or host pointer survives the call.
fn index(m: &Mem, p: u32, pool: u32, stride: usize, count: usize) -> Option<usize> {
    let view = m.view();
    let delta = view.offset(p, stride)?.checked_sub(view.offset(pool, 1)?)?;
    (delta % stride == 0 && delta / stride < count).then_some(delta / stride)
}

fn service<R>(m: &Mem, p: u32, mut f: impl FnMut(&mut Service) -> R) -> R {
    index(m, p, SERVICES, 44, 8)
        .and_then(|i| {
            with_native_state(|host: &mut Host| {
                host.views.services[i] = None;
                f(&mut host.services[i])
            })
        })
        .unwrap_or_else(|| f(&mut Service::default()))
}

fn channel<R>(m: &Mem, p: u32, mut f: impl FnMut(&mut Channel) -> R) -> R {
    index(m, p, CHANNELS, 124, 10)
        .and_then(|i| {
            with_native_state(|host: &mut Host| {
                host.views.channels[i] = None;
                f(&mut host.channels[i])
            })
        })
        .unwrap_or_else(|| f(&mut Channel::default()))
}

// Reconcile the inputs of each operation. In particular, another SDK
// handler or a restored checkpoint can rewrite any field between calls.
fn sync<T: Copy + Eq>(field: &mut T, value: T) -> T {
    if *field != value {
        *field = value;
    }
    *field
}

pub(super) fn valid(psm: u32) -> bool {
    // SAFETY: the PSM is passed by value.
    unsafe { ogws_l2c_invalid_psm(psm as u16) == 0 }
}

pub(in crate::direct_sdk) fn registered(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p)? as u8;
    Some(service(m, p, |s| sync(&mut s.active, value).into()))
}

pub(in crate::direct_sdk) fn claim(m: &mut Mem, p: u32, psm: u16) -> Option<()> {
    m.ram(p, 4)?;
    let (used, psm) = service(m, p, |s| {
        // SAFETY: C updates the two fields of the selected host slot.
        unsafe { ogws_l2c_allocate_rcb(s, psm) };
        (s.active, s.psm)
    });
    m.write_u8(p, used).unwrap();
    m.write_u16(p + 2, psm).unwrap();
    Some(())
}

pub(in crate::direct_sdk) fn psm(m: &Mem, p: u32) -> Option<u16> {
    let id = half(m, p.wrapping_add(2))?;
    Some(service(m, p, |s| sync(&mut s.psm, id)))
}

pub(super) fn install(m: &mut Mem, p: u32, src: u32) -> Option<u32> {
    let dest = p.wrapping_add(4);
    let view = m.view();
    let from = view.offset(src, 40)?;
    let to = view.offset(dest, 40)?;
    let mut input: [u8; 40] = m.ram(src, 40)?.try_into().ok()?;
    let mut api = [0; 10];
    // E1 copies two words per step. For a forward overlap a completed
    // pair can replace bytes of the next pair, even across RAM mirrors.
    for i in (0..40).step_by(8) {
        api[i / 4] = u32::from_be_bytes(input[i..i + 4].try_into().unwrap());
        api[i / 4 + 1] = u32::from_be_bytes(input[i + 4..i + 8].try_into().unwrap());
        if to > from && to + i < from + 40 {
            let delta = to - from;
            input.copy_within(i..(i + 8).min(40 - delta), i + delta);
        }
    }
    let installed = service(m, p, |s| {
        // SAFETY: E1 has ten 32-bit callbacks. Both records are owned,
        // disjoint and the handles are never called from C.
        unsafe { ogws_l2c_register(s, &api) };
        s.api
    });
    for (i, value) in installed.into_iter().enumerate() {
        m.write_u32(dest + i as u32 * 4, value).unwrap();
    }
    Some(installed[8])
}

pub(super) fn callback(m: &Mem, p: u32, offset: u32) -> Option<u32> {
    let handle = word(m, p.wrapping_add(offset))?;
    let i = offset.checked_sub(4)? as usize / 4;
    service(m, p, |s| Some(sync(s.api.get_mut(i)?, handle)))
}

pub(in crate::direct_sdk) fn connect(
    m: &mut Mem,
    p: u32,
    id: u8,
    service: u32,
    cid: u16,
) -> Option<()> {
    m.ram(p, 55)?;
    let c = channel(m, p, |c| {
        // SAFETY: C stores only the incoming ID, service handle and CID.
        unsafe { ogws_l2c_connect(c, id, service, cid) };
        *c
    });
    m.write_u8(p + 54, c.remote_id).unwrap();
    m.write_u32(p + 48, c.service).unwrap();
    m.write_u16(p + 22, c.remote_cid).unwrap();
    Some(())
}

pub(in crate::direct_sdk) fn active(m: &Mem, p: u32) -> Option<u32> {
    let used = byte(m, p)? as u8;
    Some(channel(m, p, |c| sync(&mut c.active, used).into()))
}

pub(in crate::direct_sdk) fn owner(m: &Mem, p: u32) -> Option<u32> {
    let link = word(m, p.wrapping_add(16))?;
    Some(channel(m, p, |c| sync(&mut c.owner, link)))
}

pub(super) fn registration(m: &Mem, p: u32) -> Option<u32> {
    let handle = word(m, p.wrapping_add(48))?;
    Some(channel(m, p, |c| sync(&mut c.service, handle)))
}

pub(super) fn state(m: &Mem, p: u32) -> Option<u32> {
    let live = word(m, p.wrapping_add(4))?;
    Some(channel(m, p, |c| sync(&mut c.state, live)))
}

pub(super) fn transition(m: &mut Mem, p: u32, state: u32) -> Option<()> {
    store(m, p.wrapping_add(4), state)?;
    channel(m, p, |c| c.state = state);
    Some(())
}

pub(in crate::direct_sdk) fn chain(m: &mut Mem, p: u32, next: u32) {
    channel(m, p, |c| c.next = next);
    m.write_u32(p + 8, next).unwrap();
}

pub(super) fn next(m: &Mem, p: u32) -> Option<u32> {
    let next = word(m, p.wrapping_add(8))?;
    Some(channel(m, p, |c| sync(&mut c.next, next)))
}

pub(in crate::direct_sdk) fn local_cid(m: &Mem, p: u32) -> Option<u16> {
    let id = half(m, p.wrapping_add(20))?;
    Some(channel(m, p, |c| sync(&mut c.local_cid, id)))
}

pub(in crate::direct_sdk) fn remote_cid(m: &Mem, p: u32) -> Option<u16> {
    let id = half(m, p.wrapping_add(22))?;
    Some(channel(m, p, |c| sync(&mut c.remote_cid, id)))
}

pub(in crate::direct_sdk) fn identifier(m: &Mem, p: u32, remote: bool) -> Option<u32> {
    let id = byte(m, p.wrapping_add(if remote { 54 } else { 53 }))? as u8;
    Some(channel(m, p, |c| {
        let field = if remote {
            &mut c.remote_id
        } else {
            &mut c.local_id
        };
        sync(field, id).into()
    }))
}

pub(in crate::direct_sdk) fn set_remote_id(m: &mut Mem, p: u32, id: u32) -> Option<()> {
    put(m, p.wrapping_add(54), id)?;
    channel(m, p, |c| c.remote_id = id as u8);
    Some(())
}

pub(super) fn mark(m: &mut Mem, p: u32, completed: u8) -> Option<(u32, u32)> {
    let addr = p.wrapping_add(52);
    let flags = byte(m, addr)? as u8;
    let (bits, other) = channel(m, p, |c| {
        sync(&mut c.configured, flags);
        // SAFETY: the configuration function changes only this record.
        let other = unsafe { ogws_l2c_config(c, completed) };
        (c.configured, other)
    });
    m.write_u8(addr, bits).unwrap();
    Some((bits.into(), other.into()))
}

pub(in crate::direct_sdk) fn set_mtu(m: &mut Mem, p: u32, mtu: u16) -> Option<()> {
    let field = p.wrapping_add(56);
    m.ram(field, 2)?;
    channel(m, p, |c| c.mtu = mtu);
    m.write_u16(field, mtu).ok()
}

pub(super) fn peer_mtu(m: &Mem, p: u32) -> Option<u16> {
    let mtu = half(m, p.wrapping_add(58))?;
    Some(channel(m, p, |c| sync(&mut c.peer_mtu, mtu)))
}

pub(in crate::direct_sdk) fn set_flush(m: &mut Mem, p: u32, timeout: u16) {
    channel(m, p, |c| c.flush = timeout);
    m.write_u16(p.wrapping_add(60), timeout).unwrap();
}
