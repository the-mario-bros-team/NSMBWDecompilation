//! BTM session records shared by device allocation, ACL feature scans,
//! service registration and access callbacks. E1 still passes RAM
//! addresses to string, address and payload copies.
use super::{byte, half, put, store, word, Mem, BTM};
use guest_cpu::direct::with_native_state;

pub mod runtime;
pub(in crate::direct_sdk) mod service;
#[cfg(test)]
mod tests;

pub(in crate::direct_sdk) const TABLE: u32 = BTM + 0x1f30;
pub(in crate::direct_sdk) const STRIDE: u32 = 0x88;
const NEXT_ID: u32 = BTM + 0x1974;
const API: u32 = BTM + 0x190c;
const NAMES: u32 = BTM + 0x192c;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Peer {
    pub service: u32,
    pub callback: u32,
    pub context: u32,
    pub timestamp: u32,
    pub trusted: [u32; 2],
    pub handle: u16,
    pub clock: u16,
    pub flags: u8,
    pub features: [u8; 8],
    pub state: u8,
    pub origin: u8,
    pub required: u8,
    pub key_pending: u8,
    pub unk_84: u8,
    pub unk_85: u8,
}

#[derive(Default)]
struct Database {
    peers: [Peer; 16],
    services: [service::Service; 24],
    runtime: runtime::Views,
    next_id: u32,
    callbacks: [u32; 6],
    name_listeners: [u32; 2],
    mode: u8,
}

unsafe extern "C" {
    fn ogws_btm_alloc_dev(d: &mut Peer);
    fn ogws_btm_timestamp(d: &mut Peer, seq: u32) -> u32;
    fn ogws_btm_add_device(d: &mut Peer);
    fn ogws_btm_access_request(
        d: &mut Peer,
        flags: u8,
        origin: u8,
        callback: u32,
        context: u32,
        mx: u8,
    );
    fn ogws_btm_connected(d: &mut Peer, handle: u16);
    fn ogws_btm_name_known(d: &mut Peer);
    fn ogws_btm_auth_complete(d: &mut Peer);
    fn ogws_btm_update_clock_offset(d: &mut Peer, offset: u32) -> u32;
    fn ogws_btm_procedure_complete(d: &mut Peer);
}

// Only a real, aligned entry owns a slot. Map both E1 aliases by physical
// offset. Partial descriptors must still work for individual field accesses.
fn index(m: &Mem, p: u32, table: u32, stride: u32, count: usize) -> Option<usize> {
    let view = m.view();
    let n = stride as usize;
    let off = view.offset(p, n)?.checked_sub(view.offset(table, 1)?)?;
    (off % n == 0 && off / n < count).then_some(off / n)
}

fn peer<T>(m: &Mem, p: u32, mut f: impl FnMut(&mut Peer) -> T) -> T {
    index(m, p, TABLE, STRIDE, 16)
        .and_then(|i| {
            with_native_state(|db: &mut Database| {
                db.runtime.peers[i] = None;
                f(&mut db.peers[i])
            })
        })
        .unwrap_or_else(|| f(&mut Peer::default()))
}

// A callback or restored snapshot can change any individual field. The
// RAM write generation excludes raw stores, so check the consumed inputs.
fn sync<T: Copy + Eq>(field: &mut T, live: T) -> T {
    if *field != live {
        *field = live;
    }
    *field
}

pub(in crate::direct_sdk) fn flags(m: &Mem, p: u32) -> Option<u32> {
    let live = byte(m, p.wrapping_add(0x76))? as u8;
    Some(peer(m, p, |d| sync(&mut d.flags, live).into()))
}

pub(in crate::direct_sdk) fn allocate(m: &mut Mem, p: u32) -> Option<()> {
    m.ram(p, 0x86)?;
    let d = peer(m, p, |d| {
        // The record clear returned in the previous dispatch.
        *d = Peer::default();
        // SAFETY: the caller owns the record. C retains no references.
        unsafe { ogws_btm_alloc_dev(d) };
        *d
    });
    m.write_u8(p + 0x76, d.flags).unwrap();
    m.write_u8(p + 0x85, d.unk_85).ok()
}

pub(in crate::direct_sdk) fn set_handle(m: &mut Mem, p: u32, handle: u16) -> Option<()> {
    let dst = p.wrapping_add(24);
    m.ram(dst, 2)?;
    m.write_u16(dst, handle).ok()?;
    peer(m, p, |d| d.handle = handle);
    Some(())
}

pub(in crate::direct_sdk) fn timestamp(m: &mut Mem, p: u32) -> Option<u32> {
    let dst = p.wrapping_add(12);
    m.ram(dst, 4)?;
    let live = word(m, NEXT_ID)?;
    let seq = with_native_state(|db: &mut Database| sync(&mut db.next_id, live)).unwrap_or(live);
    let (stamp, next) = peer(m, p, |d| {
        // SAFETY: C increments an unsigned counter and writes the host field.
        let next = unsafe { ogws_btm_timestamp(d, seq) };
        (d.timestamp, next)
    });
    m.write_u32(dst, stamp).unwrap();
    m.write_u32(NEXT_ID, next).unwrap();
    with_native_state(|db: &mut Database| db.next_id = next);
    Some(stamp)
}

pub(in crate::direct_sdk) fn trust(m: &mut Mem, p: u32, src: u32) -> Option<u32> {
    let dst = p.wrapping_add(16);
    m.ram(src, 8)?;
    m.ram(dst, 8)?;
    let mut mask = [0; 2];
    // The first store can overwrite the second input.
    for (i, field) in mask.iter_mut().enumerate() {
        let off = 4 * i as u32;
        *field = word(m, src + off).unwrap();
        m.write_u32(dst + off, *field).unwrap();
    }
    peer(m, p, |d| d.trusted = mask);
    Some(mask[1])
}

pub(in crate::direct_sdk) fn feature(m: &Mem, p: u32, i: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(0x77).wrapping_add(i))?;
    if i >= 8 {
        return Some(value);
    }
    Some(peer(m, p, |d| {
        sync(&mut d.features[i as usize], value as u8).into()
    }))
}

pub(in crate::direct_sdk) enum Update {
    Payload,
    Named,
    Authenticated,
}

pub(in crate::direct_sdk) fn mark(m: &mut Mem, p: u32, update: Update) -> Option<u32> {
    let dst = p.wrapping_add(0x76);
    let current = byte(m, dst)? as u8;
    let flags = peer(m, p, |d| {
        sync(&mut d.flags, current);
        // SAFETY: these transitions only update the owned flags byte.
        unsafe {
            match update {
                Update::Payload => ogws_btm_add_device(d),
                Update::Named => ogws_btm_name_known(d),
                Update::Authenticated => ogws_btm_auth_complete(d),
            }
        }
        d.flags
    });
    m.write_u8(dst, flags).ok()?;
    Some(flags.into())
}

pub(super) fn assign(m: &mut Mem, p: u32) -> Option<(u32, u32)> {
    m.ram(p, 0x86)?;
    let id = timestamp(m, p)?;
    peer(m, p, |d| d.unk_85 = 1);
    m.write_u8(p + 0x85, 1).unwrap();
    Some((id.wrapping_add(1), required(m, p).unwrap()))
}

pub(super) fn connect(m: &mut Mem, p: u32, handle: u16) -> Option<u32> {
    let flags = m.ram(p, 0x77)?[0x76];
    let d = peer(m, p, |d| {
        sync(&mut d.flags, flags);
        // SAFETY: both fields are in the owned peer.
        unsafe { ogws_btm_connected(d, handle) };
        *d
    });
    m.write_u16(p + 24, d.handle).unwrap();
    m.write_u8(p + 0x76, d.flags).unwrap();
    Some(d.flags.into())
}

pub(super) fn reset_name(m: &mut Mem, p: u32) -> Option<u32> {
    m.ram(p, 0x85)?;
    m.write_u8(p + 0x84, 0).unwrap();
    peer(m, p, |d| d.unk_84 = 0);
    flags(m, p)
}

pub(super) fn clock(m: &mut Mem, p: u32, value: u32) -> Option<u32> {
    let dst = p.wrapping_add(26);
    m.ram(dst, 2)?;
    let (full, clock) = peer(m, p, |d| {
        // SAFETY: C updates a single halfword in this record.
        let full = unsafe { ogws_btm_update_clock_offset(d, value) };
        (full, d.clock)
    });
    m.write_u16(dst, clock).ok()?;
    Some(full)
}

pub(super) fn handle(m: &Mem, p: u32) -> Option<u16> {
    let value = half(m, p.wrapping_add(24))?;
    Some(peer(m, p, |d| sync(&mut d.handle, value)))
}

pub(super) fn state(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(0x7f))? as u8;
    Some(peer(m, p, |d| sync(&mut d.state, value).into()))
}

pub(super) fn set_state(m: &mut Mem, p: u32, state: u32) -> Option<()> {
    put(m, p.wrapping_add(0x7f), state)?;
    peer(m, p, |d| d.state = state as u8);
    Some(())
}

pub(super) fn origin(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(0x80))? as u8;
    Some(peer(m, p, |d| sync(&mut d.origin, value).into()))
}

pub(super) fn pending(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(0x82))? as u8;
    Some(peer(m, p, |d| sync(&mut d.key_pending, value).into()))
}

pub(super) fn required(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(0x81))? as u8;
    Some(peer(m, p, |d| sync(&mut d.required, value).into()))
}

pub(super) fn complete(m: &mut Mem, p: u32) -> Option<()> {
    let dst = p.wrapping_add(0x81);
    let live = byte(m, dst)? as u8;
    let value = peer(m, p, |d| {
        sync(&mut d.required, live);
        // SAFETY: only the owned requirements byte changes.
        unsafe { ogws_btm_procedure_complete(d) };
        d.required
    });
    m.write_u8(dst, value).ok()
}

pub(super) fn bind(m: &mut Mem, p: u32, service: u32) -> Option<()> {
    store(m, p, service)?;
    peer(m, p, |d| d.service = service);
    Some(())
}

pub(super) struct Request {
    pub callback: u32,
    pub context: u32,
    pub origin: u8,
    pub required: u8,
}

pub(super) fn request<const MX: bool>(m: &mut Mem, p: u32, req: Request) -> Option<u32> {
    let b = m.ram(p, 0x82)?;
    let d = peer(m, p, |d| {
        sync(&mut d.flags, b[0x76]);
        // SAFETY: guest handles are opaque integers. C writes only the peer.
        unsafe {
            ogws_btm_access_request(
                d,
                req.required,
                req.origin,
                req.callback,
                req.context,
                MX.into(),
            )
        };
        *d
    });
    // The two paths publish the same fields in different orders.
    let write_callback = |m: &mut Mem| {
        m.write_u32(p + 4, d.callback).unwrap();
        m.write_u32(p + 8, d.context).unwrap();
    };
    if !MX {
        write_callback(m);
    }
    m.write_u8(p + 0x81, d.required).unwrap();
    m.write_u8(p + 0x80, d.origin).unwrap();
    if MX {
        write_callback(m);
        m.write_u8(p + 0x76, d.flags).unwrap();
    }
    Some(d.flags.into())
}

pub(super) fn callback(m: &Mem, p: u32) -> Option<u32> {
    let value = word(m, p.wrapping_add(4))?;
    Some(peer(m, p, |d| sync(&mut d.callback, value)))
}

pub(super) fn context(m: &Mem, p: u32) -> Option<u32> {
    let value = word(m, p.wrapping_add(8))?;
    Some(peer(m, p, |d| sync(&mut d.context, value)))
}

pub(super) fn clear(m: &mut Mem, p: u32) -> Option<()> {
    store(m, p.wrapping_add(4), 0)?;
    peer(m, p, |d| d.callback = 0);
    Some(())
}

pub(in crate::direct_sdk) fn register(m: &mut Mem, src: u32) -> Option<[u32; 6]> {
    m.ram(src, 24)?;
    m.ram(API, 24)?;
    let mut callbacks = [0; 6];
    // Each pair is read before either word is stored. A later pair
    // can overlap an earlier destination through the uncached alias.
    for (i, pair) in callbacks.chunks_exact_mut(2).enumerate() {
        let off = 8 * i as u32;
        pair[0] = word(m, src + off).unwrap();
        pair[1] = word(m, src + off + 4).unwrap();
        m.write_u32(API + off, pair[0]).unwrap();
        m.write_u32(API + off + 4, pair[1]).unwrap();
    }
    with_native_state(|db: &mut Database| db.callbacks = callbacks);
    Some(callbacks)
}

pub(super) fn listener(m: &Mem, p: u32) -> Option<u32> {
    let live = word(m, p)?;
    let value = if let Some(i) = index(m, p, API, 4, 6) {
        with_native_state(|db: &mut Database| sync(&mut db.callbacks[i], live))
    } else if let Some(i) = index(m, p, NAMES, 4, 2) {
        with_native_state(|db: &mut Database| sync(&mut db.name_listeners[i], live))
    } else {
        None
    };
    Some(value.unwrap_or(live))
}

pub(super) fn mode(m: &Mem) -> Option<u32> {
    let live = byte(m, BTM + 0x1978)? as u8;
    Some(
        with_native_state(|db: &mut Database| sync(&mut db.mode, live))
            .unwrap_or(live)
            .into(),
    )
}

pub(super) fn set_mode(m: &mut Mem, mode: u32) -> Option<()> {
    put(m, BTM + 0x1978, mode)?;
    with_native_state(|db: &mut Database| db.mode = mode as u8);
    Some(())
}
