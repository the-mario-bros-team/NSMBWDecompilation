//! One HID host per native session. Device and connection pointers in
//! E1 differ by 16 bytes. Resolve mirrors to the same slot, but never let
//! an interior pointer, another table or slot 16 overwrite a real device.
use super::{byte, half, word, Mem, POOL, STRIDE};
use crate::direct_sdk::btm;
use guest_cpu::direct::with_native_state;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Link {
    pub state: u8,
    pub flags: u8,
    pub control_id: u8,
    pub control: u16,
    pub interrupt: u16,
    pub mtu: u16,
    pub reason: u16,
}

#[derive(Clone, Copy, Default)]
pub struct Device {
    pub used: u8,
    pub attributes: u16,
    pub connected: u8,
    pub flag: u8,
    pub link: Link,
}

#[derive(Default)]
struct Host {
    devices: [Device; 16],
    epochs: [Option<u64>; 16],
    callback: u32,
}

unsafe extern "C" {
    fn ogws_hidh_control(link: &mut Link, cid: u16, id: u8);
    fn ogws_hidh_accept(link: &mut Link);
    fn ogws_hidh_interrupt(link: &mut Link, cid: u16);
    fn ogws_hidh_config(link: &mut Link, completed: u8) -> u8;
    fn ogws_hidh_congested(link: &Link) -> u8;
}

fn slot(m: &Mem, p: u32) -> Option<usize> {
    let view = m.view();
    let stride = STRIDE as usize;
    let delta = view.offset(p, stride)?.checked_sub(view.offset(POOL, 1)?)?;
    (delta % stride == 0 && delta / stride < 16).then_some(delta / stride)
}

/// Project a transport field from the same device the C link routines use.
/// # Original
/// E1's 16 HID records start at 0x803d4838 with a connection at +16.
/// # Confidence
/// Checked against both mirrors and the interrupt-channel table.
pub fn hid_transport<T: Copy>(
    m: &Mem,
    p: u32,
    epoch: u64,
    value: Option<T>,
    project: impl FnOnce(&mut Device) -> &mut T,
) -> Option<T> {
    let i = slot(m, p)?;
    with_native_state(|h: &mut Host| {
        let d = &mut h.devices[i];
        let stamp = &mut h.epochs[i];
        if *stamp != Some(epoch) {
            let b = m.ram(p, STRIDE as usize).unwrap();
            *d = Device {
                used: b[0],
                attributes: btm::half(b, 8),
                connected: b[10],
                flag: b[12],
                link: Link {
                    state: b[16],
                    flags: b[17],
                    control_id: b[18],
                    control: btm::half(b, 20),
                    interrupt: btm::half(b, 22),
                    mtu: btm::half(b, 24),
                    reason: btm::half(b, 26),
                },
            };
        }
        btm::field(project(d), value, stamp, epoch)
    })
}

// Reconcile just the inputs consumed at this dispatch boundary. A short
// descriptor still permits operations on its accessible fields.
fn device<R>(m: &Mem, p: u32, mut op: impl FnMut(&mut Device) -> R) -> R {
    slot(m, p)
        .and_then(|i| {
            with_native_state(|host: &mut Host| {
                host.epochs[i] = None;
                op(&mut host.devices[i])
            })
        })
        .unwrap_or_else(|| op(&mut Device::default()))
}

// Most loads observe the last SDK store. An external callback or snapshot
// restore can replace just one field through another view of the same RAM.
fn reconcile<T: Copy + Eq>(field: &mut T, live: T) -> T {
    if *field != live {
        *field = live;
    }
    *field
}

pub(in crate::direct_sdk) fn used(m: &Mem, p: u32) -> Option<u32> {
    let observed = byte(m, p)? as u8;
    Some(device(m, p, |d| reconcile(&mut d.used, observed).into()))
}

pub(in crate::direct_sdk) fn claim(m: &mut Mem, p: u32) -> Option<()> {
    m.ram(p, 1)?;
    device(m, p, |d| d.used = 1);
    m.write_u8(p, 1).ok()
}

pub(in crate::direct_sdk) fn clear(m: &mut Mem, p: u32, value: u8) {
    device(m, p, |d| {
        d.used = value;
        d.link.state = value;
    });
    m.write_u8(p, value).unwrap();
    m.write_u8(p + 16, value).unwrap();
}

pub(in crate::direct_sdk) fn connected(m: &Mem, p: u32) -> Option<u32> {
    let value = byte(m, p.wrapping_add(10))? as u8;
    Some(device(m, p, |d| reconcile(&mut d.connected, value).into()))
}

pub(in crate::direct_sdk) fn set_connected(m: &mut Mem, p: u32, value: u8) {
    device(m, p, |d| d.connected = value);
    m.write_u8(p + 10, value).unwrap();
}

pub(in crate::direct_sdk) fn state(m: &Mem, p: u32) -> Option<u32> {
    let observed = byte(m, p.wrapping_add(16))? as u8;
    Some(device(m, p, |d| {
        reconcile(&mut d.link.state, observed).into()
    }))
}

pub(in crate::direct_sdk) fn channel(m: &Mem, p: u32, interrupt: bool) -> Option<u16> {
    let cid = half(m, p.wrapping_add(if interrupt { 22 } else { 20 }))?;
    Some(device(m, p, |d| {
        let field = if interrupt {
            &mut d.link.interrupt
        } else {
            &mut d.link.control
        };
        reconcile(field, cid)
    }))
}

pub(in crate::direct_sdk) fn control(m: &mut Mem, p: u32, cid: u16, id: u8) -> Option<()> {
    m.ram(p, 28)?;
    let link = device(m, p, |d| {
        // SAFETY: C changes only the owned connection and retains no pointer.
        unsafe { ogws_hidh_control(&mut d.link, cid, id) };
        d.link
    });
    m.write_u8(p + 17, link.flags).unwrap();
    m.write_u16(p + 20, link.control).unwrap();
    m.write_u8(p + 18, link.control_id).unwrap();
    m.write_u16(p + 26, link.reason).unwrap();
    m.write_u8(p + 16, link.state).unwrap();
    Some(())
}

pub(in crate::direct_sdk) fn accept(m: &mut Mem, p: u32, saved: u32) -> Option<(u8, u16)> {
    m.ram(p, 28)?;
    m.ram(saved.wrapping_add(20), 2)?;
    let link = device(m, p, |d| {
        d.link.control_id = m.ram(p + 18, 1).unwrap()[0];
        // SAFETY: the routine only updates state and reason.
        unsafe { ogws_hidh_accept(&mut d.link) };
        d.link
    });
    // The saved channel can alias either store through another mirror.
    m.write_u16(p + 26, link.reason).unwrap();
    let cid = channel(m, saved, false).unwrap();
    m.write_u8(p + 16, link.state).unwrap();
    Some((link.control_id, cid))
}

pub(in crate::direct_sdk) fn interrupt(m: &mut Mem, p: u32, cid: u16) -> Option<u32> {
    m.ram(p, 24)?;
    let link = device(m, p, |d| {
        // SAFETY: the exclusive record has the C tHID_CONN prefix layout.
        unsafe { ogws_hidh_interrupt(&mut d.link, cid) };
        d.link
    });
    m.write_u8(p + 16, link.state).unwrap();
    m.write_u16(p + 22, link.interrupt).unwrap();
    Some(link.state.into())
}

pub(super) fn reply(m: &mut Mem, link: u32, mtu: u16) {
    device(m, link.wrapping_sub(16), |d| d.link.mtu = mtu);
    m.write_u16(link.wrapping_add(8), mtu).unwrap();
}

pub(super) fn mtu(m: &Mem, p: u32) -> Option<u32> {
    let size = half(m, p.wrapping_add(24))?;
    Some(device(m, p, |d| reconcile(&mut d.link.mtu, size).into()))
}

pub(super) fn configure(m: &mut Mem, link: u32, bit: u8) -> Option<(u32, u32)> {
    let addr = link.wrapping_add(1);
    let flags = byte(m, addr)? as u8;
    let (next, mask) = device(m, link.wrapping_sub(16), |d| {
        reconcile(&mut d.link.flags, flags);
        // SAFETY: the C routine updates only this record's flag byte.
        let mask = unsafe { ogws_hidh_config(&mut d.link, bit) };
        (d.link.flags, mask)
    });
    if bit != 0 {
        m.write_u8(addr, next).unwrap();
    }
    Some((next.into(), mask.into()))
}

pub(super) fn busy(m: &Mem, p: u32) -> Option<u32> {
    let flags = byte(m, p.wrapping_add(17))? as u8;
    Some(device(m, p, |d| {
        reconcile(&mut d.link.flags, flags);
        // SAFETY: only the reconciled flag byte is read.
        u32::from(unsafe { ogws_hidh_congested(&d.link) })
    }))
}

pub(super) fn opened(m: &mut Mem, link: u32, p: u32) -> Option<()> {
    m.ram(link, 1)?;
    m.ram(p + 10, 1)?;
    device(m, link.wrapping_sub(16), |d| d.link.state = 4);
    m.write_u8(link, 4).unwrap();
    set_connected(m, p, 1);
    Some(())
}

pub(super) fn callback(m: &Mem) -> Option<u32> {
    let handle = word(m, POOL + 0x340)?;
    Some(
        with_native_state(|host: &mut Host| reconcile(&mut host.callback, handle))
            .unwrap_or(handle),
    )
}
