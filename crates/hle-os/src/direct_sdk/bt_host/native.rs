//! Bluetooth manager records shared across connection, controller and
//! power callbacks. A session owns four physical links. Reload inputs
//! after guest writes or checkpoint restores, including through aliases.
use super::{byte, half, put, word, Mem, BTM, FIRST, STRIDE};
use crate::direct_sdk::btm;
use guest_cpu::direct::with_native_state;

mod power;
pub(in crate::direct_sdk) use power::*;
#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Link {
    pub handle: u16,
    pub packets: u16,
    pub restore: u16,
    pub timeout: u16,
    pub features: [u8; 8],
    pub active: u8,
    pub role: u8,
    pub switch_role: u8,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Listener {
    callback: u32,
    mask: u8,
}

#[repr(C)]
#[derive(Default)]
struct Controller {
    callback: u32,
    policy: u16,
    timeout: u16,
    supported: u16,
    reason: u8,
    version: u8,
    features: [u8; 8],
    listeners: [Listener; 2],
    pending: u8,
    source: u8,
}

#[derive(Default, Clone, Copy)]
pub struct Remote {
    pub clock: u16,
    pub manufacturer: u16,
    pub subversion: u16,
    pub version: u8,
}

#[derive(Default)]
struct Manager {
    remote: [Remote; 4],
    epochs: [Option<u64>; 4],
    controller: Controller,
    links: [Link; 4],
    modes: [power::Power; 4],
}

unsafe extern "C" {
    fn ogws_btm_acl_init(c: &mut Controller);
    fn ogws_btm_acl_created(link: &mut Link, handle: u16, role: u8);
    fn ogws_btm_remote_features(link: &mut Link, features: &[u8; 8]);
    fn ogws_btm_local_features(c: &mut Controller, features: &[u8; 8]);
    fn ogws_btm_supported(c: &Controller, mask: u16) -> u16;
    fn ogws_btm_extended(base: u16, mask: u16) -> u16;
}

// Interior pointers and partial records are usable by individual E1
// operations but never own a slot in the pool.
fn offset(m: &Mem, p: u32, base: u32, size: usize) -> Option<usize> {
    let view = m.view();
    view.offset(p, size)?.checked_sub(view.offset(base, 1)?)
}

fn index(m: &Mem, p: u32, base: u32, stride: u32) -> Option<usize> {
    let stride = stride as usize;
    let delta = offset(m, p, base, stride)?;
    (delta % stride == 0 && delta / stride < 4).then_some(delta / stride)
}

fn link<R>(m: &Mem, p: u32, mut f: impl FnMut(&mut Link) -> R) -> R {
    index(m, p, FIRST, STRIDE)
        .and_then(|i| {
            with_native_state(|h: &mut Manager| {
                h.epochs[i] = None;
                f(&mut h.links[i])
            })
        })
        .unwrap_or_else(|| f(&mut Link::default()))
}

/// Project the fields shared by runtime ACL lookups and native BTM callbacks.
/// # Original
/// E1 uses four 0x11c-byte records starting at 0x803d1bac.
/// # Confidence
/// Checked with both aliases and all four slots in handle and count lookups.
pub fn acl_link<T: Copy>(
    m: &Mem,
    p: u32,
    epoch: u64,
    value: Option<T>,
    project: impl for<'a> FnOnce(&'a mut Link, &'a mut Remote) -> &'a mut T,
) -> Option<T> {
    let i = index(m, p, FIRST, STRIDE)?;
    with_native_state(|h: &mut Manager| {
        let link = &mut h.links[i];
        let info = &mut h.remote[i];
        let stamp = &mut h.epochs[i];
        if *stamp != Some(epoch) {
            let b = m.ram(p, STRIDE as usize).unwrap();
            *link = Link {
                handle: btm::half(b, 0),
                packets: btm::half(b, 2),
                restore: btm::half(b, 4),
                timeout: btm::half(b, 0x10e),
                features: b[0x110..0x118].try_into().unwrap(),
                active: b[0x119],
                role: b[0x11a],
                switch_role: b[0x11b],
            };
            *info = Remote {
                clock: btm::half(b, 6),
                manufacturer: btm::half(b, 0x10a),
                subversion: btm::half(b, 0x10c),
                version: b[0x118],
            };
        }
        btm::field(project(link, info), value, stamp, epoch)
    })
}

fn controller<R>(m: &Mem, base: u32, mut f: impl FnMut(&mut Controller) -> R) -> R {
    offset(m, base, BTM, 1)
        .filter(|&d| d == 0)
        .and_then(|_| with_native_state(|h: &mut Manager| f(&mut h.controller)))
        .unwrap_or_else(|| f(&mut Controller::default()))
}

fn sync<T: Copy + Eq>(field: &mut T, value: T) -> T {
    if *field != value {
        *field = value;
    }
    *field
}

// Project E1's forward copies into a disjoint C input. Only stores
// from an earlier load group can affect a byte that is yet to be read.
fn transfer<const N: usize, const GROUP: usize>(m: &Mem, src: u32, dst: u32) -> Option<[u8; N]> {
    let mut bytes: [u8; N] = m.ram(src, N)?.try_into().ok()?;
    m.ram(dst, N)?;
    if let Some(delta) = offset(m, dst, src, N) {
        for i in delta..N {
            if (i - delta) / GROUP < i / GROUP {
                bytes[i] = bytes[i - delta];
            }
        }
    }
    Some(bytes)
}

pub(super) fn init(m: &mut Mem) -> Option<()> {
    m.ram(BTM + 0x4c6, 2)?;
    m.ram(BTM + 0x27bf, 1)?;
    let (timeout, reason) = controller(m, BTM, |c| {
        // SAFETY: only the two nonzero defaults of the owned record change.
        unsafe { ogws_btm_acl_init(c) };
        (c.timeout, c.reason)
    });
    m.write_u16(BTM + 0x4c6, timeout).unwrap();
    m.write_u8(BTM + 0x27bf, reason).ok()
}

pub(super) fn create(m: &mut Mem, p: u32, handle: u16, role: u8) -> Option<()> {
    m.ram(p, 0x11b)?;
    let l = link(m, p, |l| {
        // SAFETY: the connection record contains no guest pointers.
        unsafe { ogws_btm_acl_created(l, handle, role) };
        *l
    });
    m.write_u8(p + 0x119, l.active).unwrap();
    m.write_u16(p, l.handle).unwrap();
    m.write_u8(p + 0x11a, l.role).unwrap();
    m.write_u16(p + 4, l.restore).ok()
}

pub(in crate::direct_sdk) fn active(m: &Mem, p: u32) -> Option<u32> {
    let used = byte(m, p.wrapping_add(0x119))? as u8;
    Some(link(m, p, |l| sync(&mut l.active, used).into()))
}

pub(in crate::direct_sdk) fn handle(m: &Mem, p: u32) -> Option<u16> {
    let handle = half(m, p)?;
    Some(link(m, p, |l| sync(&mut l.handle, handle)))
}

pub(in crate::direct_sdk) fn switch_role(m: &Mem, p: u32) -> Option<u32> {
    let state = byte(m, p.wrapping_add(0x11b))? as u8;
    Some(link(m, p, |l| sync(&mut l.switch_role, state).into()))
}

pub(super) fn remote_features(m: &mut Mem, p: u32, src: u32) -> Option<u32> {
    let dst = p.wrapping_add(0x110);
    let input = transfer::<8, 1>(m, src, dst)?;
    let features = link(m, p, |l| {
        // SAFETY: both disjoint feature arrays have eight bytes.
        unsafe { ogws_btm_remote_features(l, &input) };
        l.features
    });
    for (i, b) in features.into_iter().enumerate() {
        m.write_u8(dst + i as u32, b).unwrap();
    }
    Some(features[7].into())
}

pub(super) fn set_timeout(m: &mut Mem, p: u32, timeout: u16) -> Option<u32> {
    let dst = p.wrapping_add(0x10e);
    m.ram(dst, 2)?;
    let role = byte(m, p.wrapping_add(0x11a))? as u8;
    m.write_u16(dst, timeout).unwrap();
    Some(link(m, p, |l| {
        l.timeout = timeout;
        sync(&mut l.role, role).into()
    }))
}

pub(super) fn default_timeout(m: &Mem) -> Option<u16> {
    let live = half(m, BTM + 0x4c6)?;
    Some(controller(m, BTM, |c| sync(&mut c.timeout, live)))
}

pub(super) fn callback(m: &Mem) -> Option<u32> {
    let live = word(m, BTM + 0x4c8)?;
    Some(controller(m, BTM, |c| sync(&mut c.callback, live)))
}

pub(super) const POLICY: u32 = BTM + 0x4c4;

pub(super) fn policy(m: &Mem, p: u32) -> Option<u16> {
    let live = half(m, p)?;
    Some(controller(m, p.wrapping_sub(0x4c4), |c| {
        sync(&mut c.policy, live)
    }))
}

pub(in crate::direct_sdk) fn enable_policy(m: &mut Mem, bit: u16) -> Option<u16> {
    let mask = policy(m, POLICY)? | bit;
    controller(m, BTM, |c| c.policy = mask);
    m.write_u16(POLICY, mask).unwrap();
    Some(mask)
}

pub(super) fn set_packets(m: &mut Mem, p: u32, mask: u16) -> Option<u16> {
    let dst = p.wrapping_add(2);
    m.ram(dst, 2)?;
    m.ram(POLICY, 2)?;
    link(m, p, |l| l.packets = mask);
    m.write_u16(dst, mask).unwrap();
    policy(m, POLICY)
}

pub(in crate::direct_sdk) fn local_features(m: &mut Mem, base: u32, src: u32) -> Option<[u8; 8]> {
    let dst = base.wrapping_add(0x640);
    m.ram(src, 8)?;
    m.ram(dst, 22)?;
    m.write_u8(dst + 14, 5).unwrap();
    let input = transfer::<8, 1>(m, src, dst).unwrap();
    let (features, supported) = controller(m, base, |c| {
        // SAFETY: the controller and complete eight-byte input are disjoint.
        unsafe { ogws_btm_local_features(c, &input) };
        (c.features, c.supported)
    });
    for (i, b) in features.into_iter().enumerate() {
        m.write_u8(dst + i as u32, b).unwrap();
    }
    m.write_u16(dst + 20, supported).unwrap();
    Some(features)
}

pub(in crate::direct_sdk) fn feature(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p)? as u8;
    let Some(i @ 0..=7) = offset(m, p, BTM + 0x640, 1) else {
        return Some(value.into());
    };
    Some(controller(m, BTM, |c| {
        sync(&mut c.features[i], value).into()
    }))
}

pub(in crate::direct_sdk) fn set_supported(m: &mut Mem, base: u32, mask: u16) -> Option<()> {
    let dst = base.wrapping_add(0x654);
    m.ram(dst, 2)?;
    controller(m, base, |c| c.supported = mask);
    m.write_u16(dst, mask).ok()
}

pub(in crate::direct_sdk) fn set_version(m: &mut Mem, base: u32, version: u8) -> Option<()> {
    put(m, base.wrapping_add(0x636), version.into())?;
    controller(m, base, |c| c.version = version);
    Some(())
}

pub(in crate::direct_sdk) fn version(m: &Mem) -> Option<u32> {
    let level = byte(m, BTM + 0x636)? as u8;
    Some(controller(m, BTM, |c| sync(&mut c.version, level).into()))
}

pub(super) fn packet_types(m: &Mem) -> Option<(u32, u32, u32)> {
    let supported = half(m, BTM + 0x654)?;
    let level = version(m)?;
    let base = controller(m, BTM, |c| {
        sync(&mut c.supported, supported);
        // SAFETY: the C function reads only this controller's packet mask.
        unsafe { ogws_btm_supported(c, supported) }
    });
    Some((level, supported.into(), base.into()))
}

pub(super) fn extended(base: u32, mask: u32) -> u32 {
    // SAFETY: both masks are passed by value.
    unsafe { ogws_btm_extended(base as u16, mask as u16).into() }
}
