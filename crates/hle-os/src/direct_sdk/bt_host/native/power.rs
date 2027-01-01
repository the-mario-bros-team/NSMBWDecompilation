//! E1 keeps two client requests and the selected mode per connection.
//! A callback can rewrite the pending link, source or next listener.
use super::*;

pub(in crate::direct_sdk) const POOL: u32 = BTM + 0x4cc;
pub(in crate::direct_sdk) const SIZE: u32 = 34;
pub(in crate::direct_sdk) const ACTIVE: u32 = BTM + 0x564;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Request {
    max: u16,
    min: u16,
    attempt: u16,
    timeout: u16,
    mode: u8,
    padding: u8,
}

impl Request {
    fn decode(b: &[u8]) -> Self {
        Self {
            max: u16::from_be_bytes([b[0], b[1]]),
            min: u16::from_be_bytes([b[2], b[3]]),
            attempt: u16::from_be_bytes([b[4], b[5]]),
            timeout: u16::from_be_bytes([b[6], b[7]]),
            mode: b[8],
            padding: b[9],
        }
    }
    fn tail(self) -> u16 {
        u16::from_be_bytes([self.mode, self.padding])
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(super) struct Power {
    requests: [Request; 2],
    selected: Request,
    interval: u16,
    state: u8,
    changed: u8,
}

unsafe extern "C" {
    fn ogws_btm_pm_sm_alloc(p: &mut Power);
    fn ogws_btm_set_power_mode(p: &mut Power, id: u8, req: &Request);
    fn ogws_btm_pm_reset(c: &mut Controller);
    fn ogws_btm_pm_send(c: &mut Controller, link: u8, id: u8);
    fn ogws_btm_pm_pending(p: &mut Power);
    fn ogws_btm_pm_complete(c: &mut Controller);
    fn ogws_btm_pm_proc_mode_change(p: &mut Power, mode: u8, interval: u16);
}

fn power<R>(m: &Mem, p: u32, mut f: impl FnMut(&mut Power) -> R) -> R {
    index(m, p, POOL, SIZE)
        .and_then(|i| with_native_state(|h: &mut Manager| f(&mut h.modes[i])))
        .unwrap_or_else(|| f(&mut Power::default()))
}

pub(in crate::direct_sdk) fn allocate(m: &mut Mem, p: u32) -> Option<()> {
    let dst = p.wrapping_add(32);
    m.ram(dst, 1)?;
    let state = power(m, p, |s| {
        // The separate E1 clear has returned. Import any intervening edits
        // to the real record without requiring a full synthetic descriptor.
        if let Some(b) = m.ram(p, SIZE as usize) {
            s.requests = [Request::decode(b), Request::decode(&b[10..])];
            s.selected = Request::decode(&b[20..]);
            s.interval = u16::from_be_bytes([b[30], b[31]]);
            s.changed = b[33];
        }
        // SAFETY: operates on one owned mode record.
        unsafe { ogws_btm_pm_sm_alloc(s) };
        s.state
    });
    m.write_u8(dst, state).ok()
}

pub(in crate::direct_sdk) fn mode(m: &Mem, p: u32) -> Option<u32> {
    let mode = byte(m, p.wrapping_add(8))? as u8;
    if let Some(d) = offset(m, p, POOL, 10) {
        let i = d / SIZE as usize;
        let field = d % SIZE as usize;
        if i < 4 && matches!(field, 0 | 10 | 20) {
            with_native_state(|h: &mut Manager| {
                let s = &mut h.modes[i];
                let req = if field == 20 {
                    &mut s.selected
                } else {
                    &mut s.requests[field / 10]
                };
                req.mode = mode;
            });
        }
    }
    Some(mode.into())
}

pub(in crate::direct_sdk) fn install(
    m: &mut Mem,
    p: u32,
    src: u32,
    id: u32,
) -> Option<(u32, u32, u32, u32)> {
    let dst = p.wrapping_add(id.wrapping_mul(10));
    m.ram(p.wrapping_add(32), 2)?;
    let input = Request::decode(&transfer::<10, 4>(m, src, dst)?);
    // Never truncate an out-of-range ID into a registered client. E1
    // still copies ten bytes to its computed address for such a call.
    let id = id.min(2) as u8;
    let (req, changed) = power(m, p, |s| {
        // SAFETY: disjoint records, C bounds-checks the client index.
        unsafe { ogws_btm_set_power_mode(s, id, &input) };
        (
            s.requests.get(id as usize).copied().unwrap_or(input),
            s.changed,
        )
    });
    let tail = req.tail();
    for (i, v) in [req.max, req.min, req.attempt, req.timeout, tail]
        .into_iter()
        .enumerate()
    {
        m.write_u16(dst + 2 * i as u32, v).unwrap();
    }
    m.write_u8(p.wrapping_add(33), changed).unwrap();
    Some((state(m, p).unwrap(), tail.into(), req.attempt.into(), dst))
}

pub(in crate::direct_sdk) fn state(m: &Mem, p: u32) -> Option<u32> {
    let live = byte(m, p.wrapping_add(32))? as u8;
    Some(power(m, p, |s| sync(&mut s.state, live).into()))
}

pub(in crate::direct_sdk) fn changed(m: &Mem, p: u32) -> Option<u32> {
    let live = byte(m, p.wrapping_add(33))? as u8;
    Some(power(m, p, |s| sync(&mut s.changed, live).into()))
}

pub(in crate::direct_sdk) fn set_changed(m: &mut Mem, p: u32, v: u32) -> Option<()> {
    put(m, p.wrapping_add(33), v)?;
    power(m, p, |s| s.changed = v as u8);
    Some(())
}

pub(in crate::direct_sdk) fn change(m: &mut Mem, base: u32, mode: u8, interval: u16) -> Option<()> {
    let p = base.wrapping_add(0x4cc);
    let dst = p.wrapping_add(30);
    m.ram(dst, 3)?;
    let (state, period) = power(m, p, |s| {
        // SAFETY: only the owned slot's state and interval are written.
        unsafe { ogws_btm_pm_proc_mode_change(s, mode, interval) };
        (s.state, s.interval)
    });
    m.write_u8(dst + 2, state).unwrap();
    m.write_u16(dst, period).ok()
}

pub(in crate::direct_sdk) fn wait(m: &mut Mem, base: u32) -> Option<()> {
    let p = base.wrapping_add(0x4cc);
    let dst = p.wrapping_add(32);
    m.ram(dst, 1)?;
    let state = power(m, p, |s| {
        // SAFETY: the status handler changes only this owned record.
        unsafe { ogws_btm_pm_pending(s) };
        s.state
    });
    m.write_u8(dst, state).ok()
}

pub(in crate::direct_sdk) fn pending(m: &Mem, base: u32) -> Option<u32> {
    let value = byte(m, base.wrapping_add(0x564))? as u8;
    Some(controller(m, base, |c| sync(&mut c.pending, value).into()))
}

pub(in crate::direct_sdk) fn source(m: &Mem) -> Option<u32> {
    let value = byte(m, ACTIVE + 1)? as u8;
    Some(controller(m, BTM, |c| sync(&mut c.source, value).into()))
}

pub(in crate::direct_sdk) fn submit(m: &mut Mem, link: u8, id: u8) -> Option<()> {
    m.ram(ACTIVE, 2)?;
    let (link, source) = controller(m, BTM, |c| {
        // SAFETY: both indices are stored as bytes, never dereferenced.
        unsafe { ogws_btm_pm_send(c, link, id) };
        (c.pending, c.source)
    });
    m.write_u8(ACTIVE, link).unwrap();
    m.write_u8(ACTIVE + 1, source).ok()
}

pub(in crate::direct_sdk) fn complete(m: &mut Mem) -> Option<()> {
    m.ram(ACTIVE, 1)?;
    let next = controller(m, BTM, |c| {
        // SAFETY: only the pending index changes after notification.
        unsafe { ogws_btm_pm_complete(c) };
        c.pending
    });
    m.write_u8(ACTIVE, next).ok()
}

fn listener<R>(m: &Mem, base: u32, mut f: impl FnMut(&mut Listener) -> R) -> R {
    offset(m, base, BTM, 1)
        .filter(|&d| d == 0 || d == 8)
        .and_then(|d| with_native_state(|h: &mut Manager| f(&mut h.controller.listeners[d / 8])))
        .unwrap_or_else(|| f(&mut Listener::default()))
}

pub(in crate::direct_sdk) fn mask(m: &Mem, base: u32) -> Option<u32> {
    let live = byte(m, base.wrapping_add(0x558))? as u8;
    Some(listener(m, base, |l| sync(&mut l.mask, live).into()))
}

pub(in crate::direct_sdk) fn listener_callback(m: &Mem, base: u32) -> Option<u32> {
    let live = word(m, base.wrapping_add(0x554))?;
    Some(listener(m, base, |l| sync(&mut l.callback, live)))
}

pub(in crate::direct_sdk) fn reset(m: &mut Mem) -> Option<()> {
    m.ram(BTM + 0x558, 13)?;
    let (first, next, second) = controller(m, BTM, |c| {
        // SAFETY: C clears two masks and the index. Callback handles
        // and the pending ID remain unchanged.
        unsafe { ogws_btm_pm_reset(c) };
        (c.listeners[0].mask, c.pending, c.listeners[1].mask)
    });
    m.write_u8(BTM + 0x558, first).unwrap();
    m.write_u8(ACTIVE, next).unwrap();
    m.write_u8(BTM + 0x560, second).ok()
}
