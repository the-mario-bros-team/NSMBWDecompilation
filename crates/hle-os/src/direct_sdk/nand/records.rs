//! NAND file and asynchronous command records. Keep addresses as 32-bit
//! handles and refresh after stores through either E1 memory mirror.
use super::{byte, word, Mem};
use crate::direct_sdk::ipc::records::observe;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File {
    pub fd: u32,
    pub original_fd: u32,
    pub access: u8,
    pub stage: u8,
    pub mark: u8,
}

fn field(b: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes(b[offset..offset + 4].try_into().unwrap())
}

impl File {
    /// Decode the two descriptors and safe transaction state.
    ///
    /// # Original
    /// E1 0x801D95B0, 0x801D9850 and NANDSimpleSafeOpen.
    /// # Confidence
    /// The two path buffers are owned by the caller and passed by address.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 0x8b]| Self {
            fd: field(b, 0),
            original_fd: field(b, 4),
            access: b[0x88],
            stage: b[0x89],
            mark: b[0x8a],
        })
    }

    pub(super) fn descriptor(m: &Mem, base: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|f| f.fd)
            .or_else(|| word(m, base))
    }

    pub(super) fn access(m: &Mem, base: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|f| u32::from(f.access))
            .or_else(|| byte(m, super::transaction::file(base).access))
    }

    pub(super) fn mark(m: &Mem, base: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|f| u32::from(f.mark))
            .or_else(|| byte(m, super::transaction::file(base).mark))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub callback: u32,
    pub file: u32,
    pub status: u32,
    pub attribute: u32,
    pub owner: u32,
    pub group: u32,
    pub other: u32,
    pub kind: u32,
}

impl Request {
    /// Observe the fields used by file, status and type completions.
    ///
    /// # Original
    /// E1 0x801D9320, 0x801D97D0 and 0x801D9F00.
    /// # Confidence
    /// The type output at 0x88 is a pointer in a command block. The same
    /// offset in a file record is a single access byte.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 0x8c]| Self {
            callback: field(b, 4),
            file: field(b, 8),
            status: field(b, 0x14),
            attribute: field(b, 0x20),
            owner: field(b, 0x24),
            group: field(b, 0x28),
            other: field(b, 0x2c),
            kind: field(b, 0x88),
        })
    }

    pub(super) fn callback(m: &Mem, base: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|r| r.callback)
            .or_else(|| word(m, base.wrapping_add(4)))
    }
}
