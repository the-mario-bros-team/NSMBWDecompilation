//! Native WPAD pending requests shared by __SendData, register replies,
//! acknowledgements and KPAD status callbacks. All addresses are handles.
use super::{word, Mem};
use guest_cpu::direct::with_native_state;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Command {
    pub id: u32,
    data: [u8; 21],
    data_pad: u8,
    pub length: u16,
    pub destination: u32,
    pub read_length: u16,
    read_pad: u16,
    pub address: u32,
    pub info: u32,
    pub callback: u32,
}

impl Command {
    /// Sample an entire WPAD slot when all 48 bytes are in RAM.
    ///
    /// # Original
    /// E1 0x801DDD20, WPAD command input.
    /// # Confidence
    /// A short record or device must be read one operand at a time.
    pub fn read(m: &Mem, src: u32) -> Option<Self> {
        Some(Self::decode(m.ram(src, 48)?.try_into().ok()?))
    }

    /// Import a copied command, including the two padding fields.
    ///
    /// # Original
    /// E1 0x801DEB70 and 0x801E0820, manager and disconnect copies.
    /// # Confidence
    /// Tests round-trip all twelve words with nonzero padding.
    pub fn decode(bytes: &[u8; 48]) -> Self {
        let half = |i: usize| u16::from_be_bytes(bytes[i..i + 2].try_into().unwrap());
        let field = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
        Self {
            id: field(0),
            data: bytes[4..25].try_into().unwrap(),
            data_pad: bytes[25],
            length: half(26),
            destination: field(28),
            read_length: half(32),
            read_pad: half(34),
            address: field(36),
            info: field(40),
            callback: field(44),
        }
    }

    // The manager and speaker copies include both padding fields and keep
    // several of the words live in registers at the lock boundary.
    pub(in crate::direct_sdk) fn words(self) -> [u32; 12] {
        let mut words = [0; 12];
        words[0] = self.id;
        for (dest, bytes) in words[1..6].iter_mut().zip(self.data.chunks_exact(4)) {
            *dest = u32::from_be_bytes(bytes.try_into().unwrap());
        }
        words[6] = u32::from(self.data[20]) << 24
            | u32::from(self.data_pad) << 16
            | u32::from(self.length);
        words[7] = self.destination;
        words[8] = u32::from(self.read_length) << 16 | u32::from(self.read_pad);
        words[9..].copy_from_slice(&[self.address, self.info, self.callback]);
        words
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    pub deadline: u64,
    pub destination: u32,
    pub address: u32,
    pub error: u32,
    pub callback: u32,
    pub info: u32,
    pub length: u16,
    pub busy: u8,
    pub id: u8,
    pub delayed: u8,
}

unsafe extern "C" {
    fn ogws_wpad_reset_command(p: &mut Pending);
    fn ogws_wpad_reset_read(p: &mut Pending, now: u64);
    fn ogws_wpad_read_request(p: &mut Pending, command: &Command);
    fn ogws_wpad_status_request(p: &mut Pending, command: &Command);
    fn ogws_wpad_schedule(p: &mut Pending, command: &Command, id: u8);
    fn ogws_wpad_deadline(p: &mut Pending, now: u64, ticks: u32);
    fn ogws_wpad_rumble(flags: u8, rumble: u8) -> u8;
}

#[derive(Default)]
struct Requests([Option<(usize, Pending)>; 4]);

// Reconcile all fields on entry. An interrupt or a restored checkpoint
// can change the active read without changing the controller pointer.
fn record<R>(m: &Mem, control: u32, op: impl Fn(&mut Pending) -> R) -> Option<R> {
    let start = control.wrapping_add(0x850);
    let bytes = m.ram(start, 0x138)?;
    let key = m.view().offset(start, 0x138)?;
    let field = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
    let mut actual = Pending {
        info: field(0),
        callback: field(0x4c),
        busy: bytes[0x70],
        deadline: u64::from_be_bytes(bytes[0xb8..0xc0].try_into().unwrap()),
        delayed: bytes[0xc0],
        destination: field(0x124),
        address: field(0x128),
        error: field(0x12c),
        length: u16::from_be_bytes([bytes[0x130], bytes[0x131]]),
        id: bytes[0x137],
    };
    Some(
        with_native_state(|requests: &mut Requests| {
            let slots = &mut requests.0;
            let i = slots
                .iter()
                .position(|s| s.is_some_and(|(k, _)| k == key))
                .unwrap_or_else(|| {
                    slots.rotate_right(1);
                    slots[0] = Some((key, actual));
                    0
                });
            let value = &mut slots[i].as_mut().unwrap().1;
            if *value != actual {
                *value = actual;
            }
            op(value)
        })
        .unwrap_or_else(|| op(&mut actual)),
    )
}

impl Pending {
    /// Sample the same outstanding request as the direct acknowledgement path.
    ///
    /// # Original
    /// E1 0x801DDD20 and 0x801E7380, WPAD status and register requests.
    /// # Confidence
    /// Reimports on callbacks and uses the shared record for RAM mirrors.
    pub fn observe(m: &Mem, control: u32) -> Option<Self> {
        record(m, control, |pending| *pending)
    }
}

// An E1 block can run on a partial controller at a RAM edge. Only require
// the individual bytes it will actually use. Never cache a partial record.
fn update(m: &Mem, ctrl: u32, op: impl Fn(&mut Pending)) -> Pending {
    record(m, ctrl, |p| {
        op(p);
        *p
    })
    .unwrap_or_else(|| {
        let mut local = Pending::default();
        op(&mut local);
        local
    })
}

// The caller has checked the entire controller prefix. Keep the initial
// clears separate from the timeout reset after the second clock read.
pub(in crate::direct_sdk) fn reset_command(m: &Mem, ctrl: u32) -> (u32, u32, u8) {
    // SAFETY: the C routine only clears native handles and the busy flag.
    let p = update(m, ctrl, |p| unsafe { ogws_wpad_reset_command(p) });
    (p.info, p.callback, p.busy)
}

pub(in crate::direct_sdk) fn reset_read(m: &mut Mem, ctrl: u32, now: u64, fill: u32) {
    let p = update(m, ctrl, |p| {
        // SAFETY: the clock is a scalar value. No C callback can run here.
        unsafe { ogws_wpad_reset_read(p, now) };
        if fill != 0 {
            // A resumed block can carry a nonzero fill register.
            p.delayed = fill as u8;
            p.destination = fill;
            p.address = fill;
            p.length = fill as u16;
            p.error = fill;
        }
    });
    m.write_u32(ctrl + 0x90c, p.deadline as u32).unwrap();
    m.write_u32(ctrl + 0x908, (p.deadline >> 32) as u32)
        .unwrap();
    m.write_u8(ctrl + 0x910, p.delayed).unwrap();
    m.write_u8(ctrl + 0x8c9, fill as u8).unwrap();
    m.write_u32(ctrl + 0x8c4, fill).unwrap();
    m.write_u32(ctrl + 0x974, p.destination).unwrap();
    m.write_u32(ctrl + 0x978, p.address).unwrap();
    m.write_u16(ctrl + 0x980, p.length).unwrap();
    m.write_u32(ctrl + 0x97c, p.error).unwrap();
}

pub(in crate::direct_sdk) fn destination(m: &Mem, ctrl: u32) -> Option<u32> {
    record(m, ctrl, |p| p.destination).or_else(|| word(m, ctrl.wrapping_add(0x974)))
}
pub(in crate::direct_sdk) fn address(m: &Mem, ctrl: u32) -> Option<u32> {
    record(m, ctrl, |p| p.address).or_else(|| word(m, ctrl.wrapping_add(0x978)))
}
pub(in crate::direct_sdk) fn length(m: &Mem, ctrl: u32) -> Option<u16> {
    record(m, ctrl, |p| p.length).or_else(|| half(m, ctrl.wrapping_add(0x980)))
}
pub(in crate::direct_sdk) fn error(m: &Mem, ctrl: u32) -> Option<u32> {
    record(m, ctrl, |p| p.error).or_else(|| word(m, ctrl.wrapping_add(0x97c)))
}
pub(in crate::direct_sdk) fn callback(m: &Mem, ctrl: u32) -> Option<u32> {
    record(m, ctrl, |p| p.callback).or_else(|| word(m, ctrl.wrapping_add(0x89c)))
}
pub(in crate::direct_sdk) fn info(m: &Mem, ctrl: u32) -> Option<u32> {
    record(m, ctrl, |p| p.info).or_else(|| word(m, ctrl.wrapping_add(0x850)))
}
pub(in crate::direct_sdk) fn busy(m: &Mem, ctrl: u32) -> Option<u32> {
    record(m, ctrl, |p| u32::from(p.busy))
        .or_else(|| Some(m.ram(ctrl.wrapping_add(0x8c0), 1)?[0].into()))
}
pub(in crate::direct_sdk) fn report_id(m: &Mem, ctrl: u32) -> Option<u32> {
    record(m, ctrl, |p| u32::from(p.id))
        .or_else(|| Some(m.ram(ctrl.wrapping_add(0x987), 1)?[0].into()))
}
pub(in crate::direct_sdk) fn deadline(m: &Mem, ctrl: u32) -> Option<u64> {
    record(m, ctrl, |p| p.deadline).or_else(|| {
        Some(u64::from_be_bytes(
            m.ram(ctrl.wrapping_add(0x908), 8)?.try_into().unwrap(),
        ))
    })
}

fn half(m: &Mem, addr: u32) -> Option<u16> {
    Some(u16::from_be_bytes(m.ram(addr, 2)?.try_into().unwrap()))
}

// Readback uses the E1 store order when the controller overlaps the
// incoming command. No whole-command snapshot is valid in that case.
pub(in crate::direct_sdk) fn request(m: &mut Mem, ctrl: u32, src: u32) -> Option<u32> {
    let dest = ctrl.wrapping_add(0x974);
    let window = src.wrapping_add(28);
    let a = m.view().offset(window, 12)?;
    let b = m.view().offset(dest, 14)?;
    if a < b + 14 && b < a + 12 {
        m.write_u32(dest + 8, 0).unwrap();
        let addr = word(m, window + 8).unwrap();
        m.write_u32(dest + 4, addr).unwrap();
        let size = half(m, window + 4).unwrap();
        m.write_u16(dest + 12, size).unwrap();
        let value = word(m, window).unwrap();
        m.write_u32(dest, value).unwrap();
        let _ = record(m, ctrl, |_| ());
        return Some(value);
    }
    let command = Command::read(m, src).unwrap_or_else(|| Command {
        destination: word(m, window).unwrap(),
        read_length: half(m, window + 4).unwrap(),
        address: word(m, window + 8).unwrap(),
        ..Command::default()
    });
    // SAFETY: typed, nonoverlapping records. The C code assigns handles only.
    let p = update(m, ctrl, |p| unsafe { ogws_wpad_read_request(p, &command) });
    m.write_u32(dest + 8, p.error).unwrap();
    m.write_u32(dest + 4, p.address).unwrap();
    m.write_u16(dest + 12, p.length).unwrap();
    m.write_u32(dest, p.destination).unwrap();
    Some(p.destination)
}

pub(in crate::direct_sdk) fn status(m: &mut Mem, ctrl: u32, src: u32, status: u32) -> Option<u32> {
    let dest = ctrl.wrapping_add(0x850);
    let state = ctrl.wrapping_add(0x8bc);
    let field = src.wrapping_add(40);
    m.ram(field, 4)?;
    m.ram(dest, 4)?;
    m.ram(state, 5)?;
    m.write_u32(state, status).unwrap();
    let command = Command::read(m, src).unwrap_or_else(|| Command {
        info: word(m, field).unwrap(),
        ..Command::default()
    });
    // SAFETY: the C call reads one host command, never the status buffer.
    let p = update(m, ctrl, |p| unsafe {
        ogws_wpad_status_request(p, &command)
    });
    m.write_u32(dest, p.info).unwrap();
    m.write_u8(state + 4, p.busy).unwrap();
    Some(p.info)
}

pub(in crate::direct_sdk) fn schedule(
    m: &mut Mem,
    ctrl: u32,
    src: u32,
    id: u8,
    mark: Option<u32>,
) -> Option<u32> {
    let field = src.wrapping_add(44);
    let target = ctrl.wrapping_add(0x89c);
    let kind = ctrl.wrapping_add(0x987);
    m.ram(field, 4)?;
    m.ram(target, 4)?;
    m.ram(kind, 1)?;
    if let Some(addr) = mark {
        // This store can modify the callback through the other RAM mirror.
        let byte = m.ram(addr, 1)?[0];
        m.write_u8(addr, byte | 2).unwrap();
    }
    let command = Command::read(m, src).unwrap_or_else(|| Command {
        callback: word(m, field).unwrap(),
        ..Command::default()
    });
    // SAFETY: C copies the handle and report ID into native storage.
    let p = update(m, ctrl, |p| unsafe { ogws_wpad_schedule(p, &command, id) });
    m.write_u32(target, p.callback).unwrap();
    m.write_u8(kind, p.id).unwrap();
    Some(p.callback)
}

pub(in crate::direct_sdk) fn arm(m: &mut Mem, ctrl: u32, now: u64, ticks: u32) -> Option<u64> {
    let dst = ctrl.wrapping_add(0x908);
    m.ram(dst, 9)?;
    // SAFETY: only the exclusive native deadline and delay flag change.
    let p = update(m, ctrl, |p| unsafe { ogws_wpad_deadline(p, now, ticks) });
    m.write_u32(dst + 4, p.deadline as u32).unwrap();
    m.write_u32(dst, (p.deadline >> 32) as u32).unwrap();
    m.write_u8(dst + 8, p.delayed).unwrap();
    Some(p.deadline)
}

/// Apply the motor flag to the outgoing payload byte.
///
/// # Original
/// E1 0x801DDD20, ogws WPAD.c report flags.
/// # Confidence
/// All flag bytes are checked with the motor both on and off.
pub fn rumble(flags: u8, bit: u8) -> u8 {
    // SAFETY: the native packet flags are passed and returned by value.
    unsafe { ogws_wpad_rumble(flags, bit) }
}

pub(in crate::direct_sdk) fn clear_callback(m: &mut Mem, ctrl: u32) -> Option<()> {
    let dst = ctrl.wrapping_add(0x89c);
    m.ram(dst, 4)?;
    let p = update(m, ctrl, |p| p.callback = 0);
    m.write_u32(dst, p.callback).ok()
}

pub(in crate::direct_sdk) fn clear_info(m: &mut Mem, ctrl: u32) {
    // The caller preflights this word and its overlap with the channel table.
    let p = update(m, ctrl, |p| p.info = 0);
    m.write_u32(ctrl.wrapping_add(0x850), p.info).unwrap();
}

pub(in crate::direct_sdk) fn clear_busy(m: &mut Mem, ctrl: u32) {
    // The caller checked this byte before the optional callback store.
    let p = update(m, ctrl, |p| p.busy = 0);
    m.write_u8(ctrl.wrapping_add(0x8c0), p.busy).unwrap();
}

pub(in crate::direct_sdk) fn fail(m: &mut Mem, ctrl: u32) {
    let p = update(m, ctrl, |p| p.error = u32::MAX);
    m.write_u32(ctrl.wrapping_add(0x97c), p.error).unwrap();
}
