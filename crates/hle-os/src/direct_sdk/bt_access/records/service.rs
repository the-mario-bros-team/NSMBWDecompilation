//! One BTM service table for registration, L2CAP and multiplexed access.
use super::{byte, half, index, sync, with_native_state, word, Database, Mem, BTM};

pub(in crate::direct_sdk) const TABLE: u32 = BTM + 0x1990;
pub(in crate::direct_sdk) const STRIDE: u32 = 60;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Service {
    pub protocol: u32,
    pub outgoing: u32,
    pub incoming: u32,
    pub port: u16,
    pub flags: u8,
    pub id: u8,
}

unsafe extern "C" {
    fn ogws_btm_set_service(s: &mut Service, port: u16, id: u8, protocol: u32);
    fn ogws_btm_set_channel(s: &mut Service, outgoing: u8, channel: u32);
    fn ogws_btm_publish_service(s: &mut Service, level: u8);
}

fn service<T>(m: &Mem, p: u32, mut f: impl FnMut(&mut Service) -> T) -> T {
    index(m, p, TABLE, STRIDE, 24)
        .and_then(|i| {
            with_native_state(|db: &mut Database| {
                db.runtime.services[i] = None;
                f(&mut db.services[i])
            })
        })
        .unwrap_or_else(|| f(&mut Service::default()))
}

pub(in crate::direct_sdk) fn set(
    m: &mut Mem,
    p: u32,
    port: u16,
    id: u8,
    protocol: u32,
) -> Option<()> {
    m.ram(p, 16)?;
    let s = service(m, p, |s| {
        // SAFETY: C only updates the three registration fields.
        unsafe { ogws_btm_set_service(s, port, id, protocol) };
        *s
    });
    m.write_u16(p + 12, s.port).unwrap();
    m.write_u8(p + 15, s.id).unwrap();
    m.write_u32(p, s.protocol).ok()
}

pub(in crate::direct_sdk) fn channel(
    m: &mut Mem,
    p: u32,
    outgoing: bool,
    channel: u32,
) -> Option<u32> {
    let flags = m.ram(p, 15)?[14];
    let s = service(m, p, |s| {
        sync(&mut s.flags, flags);
        // SAFETY: C updates only the selected channel and flags.
        unsafe { ogws_btm_set_channel(s, outgoing.into(), channel) };
        *s
    });
    if outgoing {
        m.write_u32(p + 4, s.outgoing).unwrap();
    } else {
        m.write_u32(p + 8, s.incoming).unwrap();
    }
    m.write_u8(p + 14, s.flags).unwrap();
    Some(s.flags.into())
}

pub(in crate::direct_sdk) fn publish(m: &mut Mem, p: u32, level: u8) -> Option<u32> {
    let dst = p.wrapping_add(14);
    let old = byte(m, dst)? as u8;
    let flags = service(m, p, |s| {
        sync(&mut s.flags, old);
        // SAFETY: only this host record's flags change.
        unsafe { ogws_btm_publish_service(s, level) };
        s.flags
    });
    m.write_u8(dst, flags).ok()?;
    Some(old.into())
}

pub(in crate::direct_sdk) fn flags(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(14))? as u8;
    Some(service(m, p, |s| sync(&mut s.flags, value).into()))
}

pub(in crate::direct_sdk) fn port(m: &Mem, p: u32) -> Option<u32> {
    let value = half(m, p.wrapping_add(12))?;
    Some(service(m, p, |s| sync(&mut s.port, value).into()))
}

pub(in crate::direct_sdk) fn id(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(15))? as u8;
    Some(service(m, p, |s| sync(&mut s.id, value).into()))
}

pub(in crate::direct_sdk) fn protocol(m: &Mem, p: u32) -> Option<u32> {
    let value = word(m, p)?;
    Some(service(m, p, |s| sync(&mut s.protocol, value)))
}

pub(in crate::direct_sdk) fn incoming(m: &Mem, p: u32) -> Option<u32> {
    let value = word(m, p.wrapping_add(8))?;
    Some(service(m, p, |s| sync(&mut s.incoming, value)))
}
