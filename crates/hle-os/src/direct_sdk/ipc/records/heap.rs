//! IOS heap descriptors and free list entries shared by the allocator and
//! the request callbacks. The handle fields have E1 width on all hosts.
use super::{field, observe, Mem};
use crate::direct_sdk::word;

unsafe extern "C" {
    fn ogws_ipc_heap(desc: *mut Heap, first: *mut Chunk, base: u32, size: u32);
    fn ogws_ipc_padding(chunk: u32, align: u32, mask: u32) -> u32;
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heap {
    pub start: u32,
    reserved: u32,
    pub size: u32,
    pub head: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub magic: u32,
    pub size: u32,
    pub prev: u32,
    pub next: u32,
}

impl Heap {
    /// Stage a descriptor and the initial free chunk.
    ///
    /// # Original
    /// E1 0x80225E48, iosCreateHeap.
    /// # Confidence
    /// The caller skips the reserved descriptor word when publishing.
    pub fn create(base: u32, size: u32) -> (Self, Chunk) {
        let mut desc = Self::default();
        let mut first = Chunk::default();
        // SAFETY: independent repr(C) records, no retained pointers.
        unsafe { ogws_ipc_heap(&mut desc, &mut first, base, size) };
        (desc, first)
    }

    /// Read the complete IPCHeapDesc at a table slot.
    ///
    /// # Original
    /// E1 0x803D9F40, eight 16-byte descriptors.
    /// # Confidence
    /// All four words are decoded at the guest width.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 16]| {
            let [start, reserved, size, head] = std::array::from_fn(|i| field(b, i * 4));
            Self {
                start,
                reserved,
                size,
                head,
            }
        })
    }
}

impl Chunk {
    /// Read one IPCHeapChunk without walking its links.
    ///
    /// # Original
    /// E1 0x80225F48, __iosAlloc.
    /// # Confidence
    /// The same representation is used for alignment headers.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 16]| {
            let [magic, size, prev, next] = std::array::from_fn(|i| field(b, i * 4));
            Self {
                magic,
                size,
                prev,
                next,
            }
        })
    }

    pub(in crate::direct_sdk) fn length(m: &Mem, base: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|c| c.size)
            .or_else(|| word(m, base.wrapping_add(4)))
    }

    /// Compute the alignment gap before a payload using the saved mask.
    ///
    /// # Original
    /// E1 0x80225F48 and 0x80225FAC, best-fit search and split.
    /// # Confidence
    /// The saved mask can differ from align - 1 at a direct block entry.
    pub fn padding(chunk: u32, align: u32, mask: u32) -> u32 {
        // SAFETY: all three parameters are unsigned values.
        unsafe { ogws_ipc_padding(chunk, align, mask) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn heap_setup_uses_guest_width_even_at_the_address_limit() {
        assert_eq!(size_of::<Heap>(), 16);
        assert_eq!(size_of::<Chunk>(), 16);
        let (h, c) = Heap::create(0xffff_ffe0, 8);
        assert_eq!((h.start, h.size, h.head), (0xffff_ffe0, 8, 0xffff_ffe0));
        assert_eq!(
            (c.magic, c.size, c.prev, c.next),
            (0xbabe_0000, 0xffff_fff8, 0, 0)
        );
        assert_eq!(Chunk::padding(0xffff_fff8, 32, 31), 24);
        assert_eq!(Chunk::padding(0xffff_fff8, 32, 7), 0);
    }
}
