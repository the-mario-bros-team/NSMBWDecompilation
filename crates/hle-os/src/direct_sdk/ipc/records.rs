//! Native IOS requests, vector descriptors and ISFS work buffers. Wire pointers
//! remain 32-bit handles. No memory loan spans an interrupt or an IOS call.
use super::{word, Mem};
use guest_cpu::direct::with_native_state;

pub(in crate::direct_sdk) mod heap;

unsafe extern "C" {
    fn ogws_ipc_initialize(out: *mut Request, fd: u32, command: u32, callback: u32, argument: u32);
    fn ogws_ipc_buffer(buf: u32) -> u32;
}

/// Convert a nullable buffer handle between CPU and IOS address spaces.
///
/// # Original
/// E1 0x80225770, IOS_Ioctlv.
/// # Confidence
/// Conversion uses the same high-bit adjustment in either direction.
pub fn buffer(address: u32) -> u32 {
    // SAFETY: pure arithmetic on a handle, never dereferenced by C.
    unsafe { ogws_ipc_buffer(address) }
}

// One slot per possible queued request. Keep the wire image too, since a
// device, callback, mirror write or checkpoint can change it behind our back.
struct Slot<R, const N: usize> {
    key: usize,
    bytes: [u8; N],
    record: R,
}

struct Bank<R, const N: usize> {
    slots: [Option<Slot<R, N>>; 16],
    next: usize,
}

impl<R, const N: usize> Default for Bank<R, N> {
    fn default() -> Self {
        Self {
            slots: [const { None }; 16],
            next: 0,
        }
    }
}

pub(in crate::direct_sdk) fn observe<R: Copy + 'static, const N: usize>(
    m: &Mem,
    base: u32,
    decode: impl Fn(&[u8; N]) -> R,
) -> Option<R> {
    let key = m.view().offset(base, N)?;
    let bytes: &[u8; N] = m.ram(base, N)?.try_into().ok()?;
    let value = with_native_state(|bank: &mut Bank<R, N>| {
        let index = bank
            .slots
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.key == key))
            .unwrap_or_else(|| {
                let index = bank.next;
                bank.next = (index + 1) % bank.slots.len();
                index
            });
        let entry = &mut bank.slots[index];
        if let Some(slot) = entry {
            if slot.bytes == *bytes {
                return slot.record;
            }
        }
        let record = decode(bytes);
        *entry = Some(Slot {
            key,
            bytes: *bytes,
            record,
        });
        record
    });
    Some(value.unwrap_or_else(|| decode(bytes)))
}

fn field(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Request {
    pub command: u32,
    pub result: u32,
    pub descriptor: u32,
    pub args: [u32; 5],
    pub callback: u32,
    pub argument: u32,
    pub reboot: u32,
}

// Reload the stack pointer after each individual callback store. Simulate
// overlapping bytes first so a bad second destination leaves no partial request.
fn reload(m: &Mem, src: u32, bytes: &mut [u8; 4], dst: u32, value: u32) -> Option<u32> {
    let input = m.ram(src, 4)?;
    for (i, b) in m.ram(dst, 4)?.iter().enumerate() {
        if let Some(j) = input.iter().position(|v| std::ptr::eq(v, b)) {
            bytes[j] = value.to_be_bytes()[i];
        }
    }
    Some(u32::from_be_bytes(*bytes))
}

impl Request {
    /// Prepare the five fields written after allocation.
    ///
    /// # Original
    /// E1 0x80224B50 and 0x80225500, inlined __ios_Ipc1.
    /// # Confidence
    /// The result, argument union and thread queue are left untouched in RAM.
    pub fn new(command: u32, fd: u32, callback: u32, argument: u32) -> Self {
        let mut request = Self::default();
        // SAFETY: repr(C) IPCRequestEx prefix. C retains no pointers.
        unsafe { ogws_ipc_initialize(&mut request, fd, command, callback, argument) };
        request
    }

    /// Import the IPCRequestEx prefix up to the thread queue.
    ///
    /// # Original
    /// E1 0x80224910, __ios_Ipc2.
    /// # Confidence
    /// A split record falls back to the individual operands.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 44]| Self {
            command: field(b, 0),
            result: field(b, 4),
            descriptor: field(b, 8),
            args: std::array::from_fn(|i| field(b, 12 + 4 * i)),
            callback: field(b, 32),
            argument: field(b, 36),
            reboot: field(b, 40),
        })
    }

    pub(in crate::direct_sdk) fn publish(self, m: &mut Mem, p: u32, out: u32) -> Option<u32> {
        m.ram(p, 36)?;
        let mut bytes = word(m, out)?.to_be_bytes();
        let first = reload(m, out, &mut bytes, p + 32, self.callback)?;
        let arg = first.wrapping_add(36);
        let second = reload(m, out, &mut bytes, arg, self.argument)?;
        let flags = second.wrapping_add(40);
        m.ram(flags, 4)?;
        m.write_u32(p + 32, self.callback).unwrap();
        m.write_u32(arg, self.argument).unwrap();
        m.write_u32(flags, self.reboot).unwrap();
        m.write_u32(p, self.command).unwrap();
        m.write_u32(p + 8, self.descriptor).unwrap();
        Self::observe(m, p);
        Some(second)
    }

    pub(super) fn arg(m: &Mem, base: u32, i: usize) -> Option<u32> {
        Self::observe(m, base)
            .map(|r| r.args[i])
            .or_else(|| word(m, base.wrapping_add(12 + 4 * i as u32)))
    }

    pub(in crate::direct_sdk) fn reboot(m: &Mem, base: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|r| r.reboot)
            .or_else(|| word(m, base.wrapping_add(40)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vector {
    pub address: u32,
    pub length: u32,
}

impl Vector {
    fn decode(b: &[u8]) -> Self {
        Self {
            address: field(b, 0),
            length: field(b, 4),
        }
    }

    /// Import a single IPCIOVector using its current RAM mapping.
    ///
    /// # Original
    /// E1 0x80225770, IOS_Ioctlv.
    /// # Confidence
    /// The table can move at each cache operation.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 8]| Self::decode(b))
    }

    pub(super) fn address(m: &Mem, base: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|v| v.address)
            .or_else(|| word(m, base))
    }
}

// Field names follow ogws src/revolution/FS/fs.c:54-132. The work buffer
// overlays the file permissions, vectors and aligned reply payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    pub vectors: [Vector; 4],
    pub permissions: [u8; 3],
    pub attr: u8,
    pub callback: u32,
    pub argument: u32,
    pub state: u32,
    pub outputs: [u32; 6],
}

impl Completion {
    /// Import the work buffer projections and asynchronous context.
    ///
    /// # Original
    /// E1 0x802265C0, _isfsFuncCb.
    /// # Confidence
    /// The last output is the other-permission handle at 0x120.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 0x124]| Self {
            vectors: std::array::from_fn(|i| Vector::decode(&b[8 * i..])),
            permissions: b[0x46..0x49].try_into().unwrap(),
            attr: b[0x49],
            callback: field(b, 0x100),
            argument: field(b, 0x104),
            state: field(b, 0x108),
            outputs: std::array::from_fn(|i| field(b, 0x10c + 4 * i)),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply {
    pub owner: u32,
    pub group: u16,
    pub count: u32,
    pub permissions: [u8; 3],
    pub attr: u8,
    pub files: u32,
}

impl Reply {
    /// Import the fields read from an aligned ISFS response.
    ///
    /// # Original
    /// E1 0x802265C0, directory, attribute and usage replies.
    /// # Confidence
    /// Caller selects the aligned base according to callback state.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 0x64]| Self {
            owner: field(b, 0),
            group: u16::from_be_bytes([b[4], b[5]]),
            count: field(b, 0x40),
            permissions: b[0x46..0x49].try_into().unwrap(),
            attr: b[0x49],
            files: field(b, 0x60),
        })
    }
}

#[cfg(test)]
mod tests;
