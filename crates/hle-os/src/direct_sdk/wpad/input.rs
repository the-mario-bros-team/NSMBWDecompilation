//! WPAD input state shared by HID report publication, radio measurement,
//! button combination and motion filtering. A callback can change any
//! field, so each operation samples its own operands at the E1 boundary.
use super::Mem;
use guest_cpu::direct::with_native_state;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Input {
    index: u8,
    quality: u8,
    duration: u8,
    sensitivity: u8,
    copies: u16,
    combo: u16,
    same_acc: u16,
    same_dpd: u16,
}

unsafe extern "C" {
    fn ogws_wpad_reset_filter(p: &mut Input);
    fn ogws_wpad_reset_radio(p: &mut Input);
    fn ogws_wpad_completed(input: &Input) -> u8;
    fn ogws_wpad_copy_out(input: &mut Input);
    fn ogws_wpad_combine(input: &mut Input, pressed: u16);
    fn ogws_wpad_publish(input: &mut Input, average: u16);
    fn ogws_wpad_dwell(input: &mut Input);
    fn ogws_wpad_quality(input: &mut Input, bad: u8, reset: u8);
    fn ogws_wpad_button_changed(lhs: u16, rhs: u16) -> u8;
    fn ogws_wpad_decay(input: &mut Input, dpd: u8, period: u16);
}

#[derive(Default)]
struct Channels {
    ports: [Option<(usize, Input)>; 4],
}

// Bound storage to four physical controller blocks. A descriptor that
// crosses a RAM edge can supply some operations but cannot own a slot.
fn access<R>(m: &Mem, control: u32, f: impl Fn(&mut Input) -> R) -> R {
    m.view()
        .offset(control, 0x986)
        .and_then(|key| {
            with_native_state(|channels: &mut Channels| {
                let ports = &mut channels.ports;
                let index = ports
                    .iter()
                    .position(|p| p.is_some_and(|(k, _)| k == key))
                    .unwrap_or_else(|| {
                        ports.rotate_right(1);
                        ports[0] = Some((key, Input::default()));
                        0
                    });
                f(&mut ports[index].as_mut().unwrap().1)
            })
        })
        .unwrap_or_else(|| f(&mut Input::default()))
}

pub(in crate::direct_sdk) const SELECTOR: u32 = 0x8c8;
const QUALITY: u32 = 0x8cd;
const DURATION: u32 = 0x8ce;
const SENSITIVITY: u32 = 0x983;
const COPIES: u32 = 0x984;

fn half(m: &Mem, addr: u32) -> Option<u16> {
    Some(u16::from_be_bytes(m.ram(addr, 2)?.try_into().unwrap()))
}

pub(in crate::direct_sdk) fn reset_filter(m: &Mem, control: u32) -> (u16, u16, u16) {
    access(m, control, |p| {
        // SAFETY: C clears only the three native input counters.
        unsafe { ogws_wpad_reset_filter(p) };
        (p.combo, p.same_acc, p.same_dpd)
    })
}

// The timeouts block has checked all destinations. Preserve the unrelated
// byte stores between duration and sensitivity, in E1 instruction order.
pub(in crate::direct_sdk) fn reset_radio(m: &mut Mem, control: u32, fill: u16) {
    let p = access(m, control, |p| {
        // SAFETY: C initializes the owned radio state, retaining no pointer.
        unsafe { ogws_wpad_reset_radio(p) };
        if fill != 0 {
            p.duration = fill as u8;
            p.sensitivity = fill as u8;
            p.copies = fill;
        }
        *p
    });
    m.write_u8(control + QUALITY, p.quality).unwrap();
    m.write_u8(control + DURATION, p.duration).unwrap();
    m.write_u8(control + 0x8cf, fill as u8).unwrap();
    m.write_u8(control + 0x982, fill as u8).unwrap();
    m.write_u8(control + SENSITIVITY, p.sensitivity).unwrap();
    m.write_u16(control + COPIES, p.copies).unwrap();
}

pub(in crate::direct_sdk) fn connected(m: &mut Mem, control: u32) {
    let value = access(m, control, |p| {
        p.sensitivity = 100;
        p.sensitivity
    });
    m.write_u8(control + SENSITIVITY, value).unwrap();
}

pub(in crate::direct_sdk) fn index(m: &Mem, control: u32, active: bool) -> Option<u32> {
    let observed = m.ram(control.wrapping_add(SELECTOR), 1)?[0];
    Some(access(m, control, |p| {
        p.index = observed;
        // SAFETY: only the current receive index is read.
        u32::from(if active {
            p.index
        } else {
            unsafe { ogws_wpad_completed(p) }
        })
    }))
}

pub(in crate::direct_sdk) fn select_buffer(
    m: &mut Mem,
    control: u32,
    reset: Option<u8>,
) -> Option<u32> {
    let addr = control.wrapping_add(SELECTOR);
    let observed = m.ram(addr, 1)?[0];
    let next = access(m, control, |p| {
        p.index = observed;
        // SAFETY: C reads only the index. E1 publishes the completed buffer
        // by using that same opposite index as the next write position.
        p.index = reset.unwrap_or_else(|| unsafe { ogws_wpad_completed(p) });
        p.index
    });
    m.write_u8(addr, next).unwrap();
    Some(next.into())
}

pub(in crate::direct_sdk) fn copy_out(m: &mut Mem, control: u32) -> Option<u16> {
    let addr = control.wrapping_add(COPIES);
    let prior = half(m, addr)?;
    let next = access(m, control, |p| {
        p.copies = prior;
        // SAFETY: C increments only the native halfword after the callback.
        unsafe { ogws_wpad_copy_out(p) };
        p.copies
    });
    m.write_u16(addr, next).unwrap();
    Some(prior)
}

pub(in crate::direct_sdk) fn sample(m: &Mem, control: u32) -> Option<(u8, u16)> {
    let copies = half(m, control.wrapping_add(COPIES))?;
    let sensitivity = m.ram(control.wrapping_add(SENSITIVITY), 1)?[0];
    Some(access(m, control, |p| {
        p.copies = copies;
        p.sensitivity = sensitivity;
        (p.sensitivity, p.copies)
    }))
}

pub(in crate::direct_sdk) fn publish(m: &mut Mem, control: u32, value: u16) -> Option<u32> {
    let quality = m.ram(control.wrapping_add(QUALITY), 1)?[0];
    let sensitivity = control.wrapping_add(SENSITIVITY);
    let copies = control.wrapping_add(COPIES);
    m.ram(sensitivity, 1)?;
    m.ram(copies, 2)?;
    let result = access(m, control, |p| {
        p.quality = quality;
        // SAFETY: the C routine mutates the native sample, with no guest pointers.
        unsafe { ogws_wpad_publish(p, value) };
        *p
    });
    m.write_u8(sensitivity, result.sensitivity).unwrap();
    m.write_u16(copies, result.copies).unwrap();
    Some(result.quality.into())
}

pub(in crate::direct_sdk) fn dwell(m: &mut Mem, control: u32) -> Option<(u32, u32)> {
    let addr = control.wrapping_add(DURATION);
    let old = m.ram(addr, 1)?[0];
    let next = access(m, control, |p| {
        p.duration = old;
        // SAFETY: C increments one unsigned byte of the owned record.
        unsafe { ogws_wpad_dwell(p) };
        p.duration
    });
    m.write_u8(addr, next).unwrap();
    Some((old.into(), next.into()))
}

pub(in crate::direct_sdk) fn quality(
    m: &mut Mem,
    control: u32,
    good: bool,
    reset: u8,
) -> Option<()> {
    let addr = control.wrapping_add(QUALITY);
    m.ram(addr, 2)?;
    let (level, duration) = access(m, control, |p| {
        // SAFETY: C writes both fields without reading any previous state.
        unsafe { ogws_wpad_quality(p, u8::from(!good), reset) };
        (p.quality, p.duration)
    });
    m.write_u8(addr, level).unwrap();
    m.write_u8(addr + 1, duration).unwrap();
    Some(())
}

pub(super) fn combine(m: &mut Mem, control: u32, pressed: u16) -> Option<u16> {
    let addr = control.wrapping_add(0x912);
    let held = half(m, addr)?;
    let next = access(m, control, |p| {
        p.combo = held;
        // SAFETY: only the owned halfword is updated, with unsigned wrap.
        unsafe { ogws_wpad_combine(p, pressed) };
        p.combo
    });
    m.write_u16(addr, next).unwrap();
    Some(next)
}

pub(super) fn changed(lhs: u16, rhs: u16) -> u32 {
    // SAFETY: no pointers cross this boundary.
    unsafe { ogws_wpad_button_changed(lhs, rhs).into() }
}

pub(super) fn decay(m: &mut Mem, control: u32, dpd: bool, period: u16) -> Option<(u32, u32)> {
    let addr = control.wrapping_add(if dpd { 0x900 } else { 0x8fe });
    let old = half(m, addr)?;
    let remainder = access(m, control, |p| {
        if dpd {
            p.same_dpd = old;
        } else {
            p.same_acc = old;
        }
        // SAFETY: C touches only the selected counter. Zero period is
        // explicitly handled before either remainder operation.
        unsafe { ogws_wpad_decay(p, u8::from(dpd), period) };
        if dpd {
            p.same_dpd
        } else {
            p.same_acc
        }
    });
    m.write_u16(addr, remainder).unwrap();
    Some((u32::from(old) + 1, remainder.into()))
}
