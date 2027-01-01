//! E1 sends debit both a link and the controller. Completion callbacks
//! can run between the blocks which restore those counters.
use super::{
    byte, channel, half, index, put, store, sync, with_native_state, word, Channel, Host, Mem,
    LINKS, TRACE,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Link {
    pub state: u32,
    pub first: u32,
    pub handle: u16,
    pub flush: u16,
    pub quota: u16,
    pub remaining: u16,
    pub outstanding: u16,
    pub limit: u16,
    pub low: u16,
    pub high: u16,
    pub active: u8,
    pub role: u8,
    pub id: u8,
    pub congested: u8,
    pub received: u32,
}

#[repr(C)]
#[derive(Default)]
pub(super) struct Window {
    total: u16,
    remaining: u16,
}

unsafe extern "C" {
    fn ogws_l2c_allocate_lcb(link: &mut Link);
    fn ogws_l2c_config_request(channel: &mut Channel, link: &mut Link);
    fn ogws_l2c_buffers(window: &mut Window, total: u16);
    fn ogws_l2c_quota(link: &mut Link, quota: u16);
    fn ogws_l2c_send(link: &mut Link) -> u32;
    fn ogws_l2c_debit(window: &mut Window) -> u32;
    fn ogws_l2c_restore(link: &mut Link, count: u16);
    fn ogws_l2c_credit(window: &mut Window, count: u32) -> u32;
}

fn link<R>(m: &Mem, p: u32, mut f: impl FnMut(&mut Link) -> R) -> R {
    index(m, p, LINKS, 92, 4)
        .and_then(|i| {
            with_native_state(|host: &mut Host| {
                host.views.links[i] = None;
                f(&mut host.links[i])
            })
        })
        .unwrap_or_else(|| f(&mut Link::default()))
}

fn window<R>(m: &Mem, p: u32, mut f: impl FnMut(&mut Window) -> R) -> R {
    index(m, p, TRACE, 6, 1)
        .and_then(|_| with_native_state(|host: &mut Host| f(&mut host.window)))
        .unwrap_or_else(|| f(&mut Window::default()))
}

pub(in crate::direct_sdk) const CURRENT: u32 = TRACE + 0x7bc;

// Only the link being assembled changes on a new ACL header. An older
// packet on that link remains attached until the completion check.
pub(in crate::direct_sdk) fn receiving(m: &Mem) -> Option<u32> {
    let value = word(m, CURRENT)?;
    Some(with_native_state(|h: &mut Host| sync(&mut h.receiving, value)).unwrap_or(value))
}

pub(in crate::direct_sdk) fn set_receiving(m: &mut Mem, p: u32) {
    m.write_u32(CURRENT, p).unwrap();
    with_native_state(|h: &mut Host| h.receiving = p);
}

pub(in crate::direct_sdk) fn pending(m: &Mem, p: u32) -> Option<u32> {
    let value = word(m, p.wrapping_add(80))?;
    Some(link(m, p, |l| sync(&mut l.received, value)))
}

pub(in crate::direct_sdk) fn attach(m: &mut Mem, p: u32, packet: u32) -> Option<()> {
    store(m, p.wrapping_add(80), packet)?;
    link(m, p, |l| l.received = packet);
    Some(())
}

pub(in crate::direct_sdk) fn link_active(m: &Mem, p: u32) -> Option<u32> {
    let live = byte(m, p)? as u8;
    Some(link(m, p, |l| sync(&mut l.active, live).into()))
}

pub(in crate::direct_sdk) fn initialize(m: &mut Mem, p: u32) -> Option<u16> {
    m.ram(p, 90)?;
    m.ram(TRACE + 0x7b8, 4)?;
    let initial = link(m, p, |l| {
        *l = Link::default();
        // SAFETY: the owned record contains no host pointers.
        unsafe { ogws_l2c_allocate_lcb(l) };
        *l
    });
    m.write_u32(p + 4, initial.state).unwrap();
    m.write_u16(p + 40, initial.handle).unwrap();
    m.write_u32(p + 80, initial.received).unwrap();
    m.write_u16(p + 50, initial.flush).unwrap();
    m.write_u32(p + 32, p).unwrap();
    m.write_u16(p + 56, initial.outstanding).unwrap();
    let timeout = half(m, TRACE + 0x7ba).unwrap();
    m.write_u16(p + 88, timeout).unwrap();
    m.write_u8(p + 49, initial.id).unwrap();
    let active = half(m, TRACE + 0x7b8).unwrap();
    m.write_u16(TRACE + 0x7b8, active.wrapping_add(1)).unwrap();
    Some(active)
}

pub(in crate::direct_sdk) fn link_state(m: &Mem, p: u32) -> Option<u32> {
    let value = word(m, p.wrapping_add(4))?;
    Some(link(m, p, |l| sync(&mut l.state, value)))
}

pub(in crate::direct_sdk) fn set_link_state(m: &mut Mem, p: u32, state: u32) -> Option<()> {
    store(m, p.wrapping_add(4), state)?;
    link(m, p, |l| l.state = state);
    Some(())
}

pub(in crate::direct_sdk) fn head(m: &Mem, p: u32) -> Option<u32> {
    let value = word(m, p.wrapping_add(8))?;
    Some(link(m, p, |l| sync(&mut l.first, value)))
}

pub(in crate::direct_sdk) fn handle(m: &Mem, p: u32) -> Option<u16> {
    let value = half(m, p.wrapping_add(40))?;
    Some(link(m, p, |l| sync(&mut l.handle, value)))
}

pub(in crate::direct_sdk) fn set_handle(m: &mut Mem, p: u32, handle: u16) -> Option<()> {
    let field = p.wrapping_add(40);
    m.ram(field, 2)?;
    link(m, p, |l| l.handle = handle);
    m.write_u16(field, handle).ok()
}

pub(in crate::direct_sdk) fn role(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(48))? as u8;
    Some(link(m, p, |l| sync(&mut l.role, value).into()))
}

pub(in crate::direct_sdk) fn set_role(m: &mut Mem, p: u32, role: u32) -> Option<()> {
    put(m, p.wrapping_add(48), role)?;
    link(m, p, |l| l.role = role as u8);
    Some(())
}

// The frame save can change the owner. The caller resolves and checks
// both addresses against the post-save bytes before making any stores.
pub(in crate::direct_sdk) fn request(m: &mut Mem, p: u32, owner: u32) -> u32 {
    let counter = owner.wrapping_add(49);
    let old = byte(m, counter).unwrap();
    let mut peer = link(m, owner, |l| *l);
    peer.id = old as u8;
    let id = channel(m, p, |c| {
        c.owner = owner;
        // SAFETY: two distinct records, updated without reentering dispatch.
        unsafe { ogws_l2c_config_request(c, &mut peer) };
        c.local_id
    });
    link(m, owner, |l| l.id = peer.id);
    m.write_u8(counter, peer.id).unwrap();
    m.write_u8(p.wrapping_add(53), id).unwrap();
    old
}

pub(in crate::direct_sdk) fn flush(m: &Mem, p: u32) -> Option<u16> {
    let value = half(m, p.wrapping_add(50))?;
    Some(link(m, p, |l| sync(&mut l.flush, value)))
}

pub(in crate::direct_sdk) fn congested(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(65))? as u8;
    Some(link(m, p, |l| sync(&mut l.congested, value).into()))
}

pub(in crate::direct_sdk) fn buffers(m: &mut Mem, total: u16) -> Option<()> {
    m.ram(TRACE + 2, 4)?;
    let (total, free) = window(m, TRACE, |w| {
        // SAFETY: only the two controller credit fields are set.
        unsafe { ogws_l2c_buffers(w, total) };
        (w.total, w.remaining)
    });
    m.write_u16(TRACE + 2, total).unwrap();
    m.write_u16(TRACE + 4, free).unwrap();
    Some(())
}

pub(in crate::direct_sdk) fn total(m: &Mem) -> Option<u16> {
    let count = half(m, TRACE + 2)?;
    Some(window(m, TRACE, |w| sync(&mut w.total, count)))
}

pub(in crate::direct_sdk) fn available(m: &Mem, p: u32) -> Option<u16> {
    let count = half(m, p.wrapping_add(4))?;
    Some(window(m, p, |w| sync(&mut w.remaining, count)))
}

pub(in crate::direct_sdk) fn remaining(m: &Mem, p: u32) -> Option<u16> {
    let count = half(m, p.wrapping_add(54))?;
    Some(link(m, p, |l| sync(&mut l.remaining, count)))
}

pub(in crate::direct_sdk) fn outstanding(m: &Mem, p: u32) -> Option<u16> {
    let count = half(m, p.wrapping_add(56))?;
    Some(link(m, p, |l| sync(&mut l.outstanding, count)))
}

pub(in crate::direct_sdk) fn set_outstanding(m: &mut Mem, p: u32, value: u16) -> Option<()> {
    let field = p.wrapping_add(56);
    m.ram(field, 2)?;
    link(m, p, |l| l.outstanding = value);
    m.write_u16(field, value).ok()
}

pub(in crate::direct_sdk) fn quota(m: &Mem, p: u32) -> Option<u16> {
    let count = half(m, p.wrapping_add(52))?;
    Some(link(m, p, |l| sync(&mut l.quota, count)))
}

pub(in crate::direct_sdk) fn set_quota(m: &mut Mem, p: u32, quota: u16) -> Option<()> {
    let field = p.wrapping_add(52);
    m.ram(field, 4)?;
    let (max, left) = link(m, p, |l| {
        // SAFETY: C touches only the two counters in the native link.
        unsafe { ogws_l2c_quota(l, quota) };
        (l.quota, l.remaining)
    });
    m.write_u16(field, max).unwrap();
    m.write_u16(field + 2, left).unwrap();
    Some(())
}

pub(in crate::direct_sdk) fn thresholds(m: &mut Mem, p: u32, limit: u16, low: u16, high: u16) {
    link(m, p, |l| {
        l.limit = limit;
        l.low = low;
        l.high = high;
    });
    let dst = p.wrapping_add(58);
    m.write_u16(dst, limit).unwrap();
    m.write_u16(dst + 2, low).unwrap();
    m.write_u16(dst + 4, high).unwrap();
}

pub(in crate::direct_sdk) fn limit(m: &Mem, p: u32, high: bool) -> Option<u16> {
    let value = half(m, p.wrapping_add(if high { 62 } else { 58 }))?;
    Some(link(m, p, |l| {
        sync(if high { &mut l.high } else { &mut l.limit }, value)
    }))
}

pub(in crate::direct_sdk) fn send(m: &mut Mem, p: u32) -> Option<(u32, u32, u32)> {
    let field = p.wrapping_add(54);
    m.ram(field, 4)?;
    m.ram(TRACE + 4, 2)?;
    let remaining = half(m, field)?;
    let outstanding = half(m, field + 2)?;
    let (before_truncation, left, load) = link(m, p, |l| {
        sync(&mut l.remaining, remaining);
        sync(&mut l.outstanding, outstanding);
        // SAFETY: only this native link's two counters are changed.
        let next = unsafe { ogws_l2c_send(l) };
        (next, l.remaining, l.outstanding)
    });
    m.write_u16(field, left).unwrap();
    m.write_u16(field + 2, load).unwrap();
    // A malformed link may alias the global window through another mirror.
    let global = half(m, TRACE + 4).unwrap();
    let (next, stored) = window(m, TRACE, |w| {
        sync(&mut w.remaining, global);
        // SAFETY: C debits the owned controller window.
        let next = unsafe { ogws_l2c_debit(w) };
        (next, w.remaining)
    });
    m.write_u16(TRACE + 4, stored).unwrap();
    Some((before_truncation, global.into(), next))
}

pub(in crate::direct_sdk) fn restore(m: &mut Mem, p: u32, done: u16) -> Option<(u16, u16)> {
    let field = p.wrapping_add(52);
    m.ram(field, 4)?;
    let remaining = half(m, field + 2)?;
    let max = half(m, field)?;
    let count = link(m, p, |l| {
        sync(&mut l.quota, max);
        sync(&mut l.remaining, remaining);
        // SAFETY: only the owned link's credit count is updated.
        unsafe { ogws_l2c_restore(l, done) };
        l.remaining
    });
    m.write_u16(field + 2, count).unwrap();
    Some((count, max))
}

pub(in crate::direct_sdk) fn credit(m: &mut Mem, p: u32, done: u32) -> Option<u32> {
    let field = p.wrapping_add(4);
    let remaining = half(m, field)?;
    let (next, stored) = window(m, p, |w| {
        sync(&mut w.remaining, remaining);
        // SAFETY: C credits the host window, retaining the E1 register width.
        let next = unsafe { ogws_l2c_credit(w, done) };
        (next, w.remaining)
    });
    m.write_u16(field, stored).unwrap();
    Some(next)
}
