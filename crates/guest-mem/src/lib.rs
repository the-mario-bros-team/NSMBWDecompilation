//! Guest memory for the Wii (Broadway) address space, big-endian.
//!
//! The game runs with the standard BAT setup, so effective addresses map as:
//!
//! | Effective | Physical | Backing |
//! |---|---|---|
//! | `0x80000000..0x81800000` (cached) / `0xC0000000..` (uncached) | `0x00000000..0x01800000` | MEM1, 24 MiB |
//! | `0x90000000..0x94000000` (cached) / `0xD0000000..` (uncached) | `0x10000000..0x14000000` | MEM2, 64 MiB |
//! | `0xCC000000..0xCE000000`, `0xC8000000..0xC9000000` | `0x0C000000..`, `0x08000000..` | hardware registers, EFB: [`Mmio`] |
//! | `0xE0000000..0xE0004000` | - | locked L1 cache used as scratch |
//!
//! Physical addresses are accepted too, because exception handlers run with
//! translation off. BATs are not modelled: the game never changes them.

mod flat;
pub mod snap;

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};

pub const MEM1_SIZE: usize = 24 << 20;
pub const MEM2_SIZE: usize = 64 << 20;
pub const LOCKED_CACHE_SIZE: usize = 16 << 10;

/// An access to an address with no backing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    pub addr: u32,
    pub write: bool,
}

/// Hardware registers and the EFB window. `size` is 1, 2 or 4 bytes.
pub trait Mmio {
    fn read(&mut self, addr: u32, size: u32) -> u32;
    fn write(&mut self, addr: u32, size: u32, value: u32);
}

/// Reads return 0 and writes are dropped.
pub struct NullMmio;

impl Mmio for NullMmio {
    fn read(&mut self, _addr: u32, _size: u32) -> u32 {
        0
    }
    fn write(&mut self, _addr: u32, _size: u32, _value: u32) {}
}

/// Offsets of the banks inside [`Mem::ram`].
const MEM2_BASE: usize = MEM1_SIZE;
const LOCKED_BASE: usize = MEM1_SIZE + MEM2_SIZE;

/// Size of the RAM bank at each high nibble, including physical and
/// uncached mirrors. Zero leaves devices, locked cache and holes to `locate_special`.
const BANK_BYTES: [u32; 16] = {
    let mut sizes = [0; 16];
    sizes[0x0] = MEM1_SIZE as u32;
    sizes[0x1] = MEM2_SIZE as u32;
    sizes[0x8] = MEM1_SIZE as u32;
    sizes[0x9] = MEM2_SIZE as u32;
    sizes[0xC] = MEM1_SIZE as u32;
    sizes[0xD] = MEM2_SIZE as u32;
    sizes
};

#[derive(Clone, Copy)]
enum Loc {
    Ram(usize),
    Mmio,
}

fn is_mmio_phys(p: u32) -> bool {
    (0x0C00_0000..0x0E00_0000).contains(&p) || (0x0800_0000..0x0900_0000).contains(&p)
}

/// Where `len` bytes at `addr` live; `None` if unmapped or straddling a boundary.
fn locate(addr: u32, len: usize) -> Option<Loc> {
    let prefix = (addr >> 28) as usize;
    let off = (addr & 0x0FFF_FFFF) as usize;
    let size = BANK_BYTES[prefix] as usize;
    if off < size {
        return (len <= size - off).then_some(Loc::Ram(off + (prefix & 1) * MEM2_BASE));
    }
    locate_special(addr, len)
}

/// Both range lookups and scalar accesses have already checked MEM1 and
/// MEM2. Neither device window overlaps either bank, even at its last byte.
fn locate_special(addr: u32, len: usize) -> Option<Loc> {
    let low = addr & 0x0FFF_FFFF;
    let off = low as usize;
    match addr >> 28 {
        0xC | 0x0 if is_mmio_phys(low) => Some(Loc::Mmio),
        0xE if off < LOCKED_CACHE_SIZE && len <= LOCKED_CACHE_SIZE - off => {
            Some(Loc::Ram(LOCKED_BASE + off))
        }
        _ => None,
    }
}

/// The RAM (MEM1, MEM2, locked cache), shared by [`Mem`] and any
/// [`RamView`]s so a reader on another thread keeps it alive. `ptr` is its
/// contiguous view; see [`flat`] for the guest-address views.
struct RamBuf {
    ptr: *mut u8,
    _backing: flat::Backing,
    /// Per 4 KiB page of RAM: [`PAGE_CODE`], [`PAGE_WATCHED`],
    /// [`PAGE_TRACKED`].
    flags: Box<[AtomicU8]>,
    /// Per [`CHUNK`] of RAM: bumped by every write to a watched page in it
    /// ([`RamView::chunk_gen`]).
    chunk_gen: Box<[AtomicU32]>,
}

/// A page holds decoded code: writes to it are counted ([`Mem::code_gen`]).
const PAGE_CODE: u8 = 1;
/// A reader on another thread caches something read from this page (the GX
/// thread: a large texture): writes to it bump its chunk's generation.
const PAGE_WATCHED: u8 = 2;
/// Writes to the page are recorded ([`Mem::track_writes`]).
const PAGE_TRACKED: u8 = 4;
/// Bytes per write generation of watched memory ([`RamView::chunk_gen`]).
pub const CHUNK: usize = 64 << 10;

// SAFETY: plain memory; see `RamView` for how it is shared between threads.
unsafe impl Send for RamBuf {}
unsafe impl Sync for RamBuf {}

/// Reading guest RAM by effective address.
pub trait Ram {
    /// RAM bytes at `addr`, or `None` for MMIO or unmapped addresses.
    fn ram(&self, addr: u32, len: usize) -> Option<&[u8]>;

    /// A view that can watch for writes ([`RamView::watch`]), when the
    /// reader is on another thread than the guest.
    fn view(&self) -> Option<&RamView> {
        None
    }
}

/// A read-only view of guest RAM for another thread (the GX thread).
///
/// The guest CPU keeps writing while a view reads, as the real GPU reads RAM
/// while the CPU runs: the emulator only lets the reader touch memory the
/// game has handed to the GPU (vertex arrays, textures), and synchronises at
/// the GPU's finish and token events, as the hardware does. Reads of bytes
/// being written at the same moment may see either value, but never memory
/// outside the allocation, which the view keeps alive.
#[derive(Clone)]
pub struct RamView {
    buf: std::sync::Arc<RamBuf>,
}

impl Ram for RamView {
    fn ram(&self, addr: u32, len: usize) -> Option<&[u8]> {
        match locate(addr, len)? {
            // SAFETY: `locate` keeps `off + len` inside the allocation, which
            // `buf` keeps alive; see the type's notes on concurrent writes.
            Loc::Ram(off) => Some(unsafe { std::slice::from_raw_parts(self.buf.ptr.add(off), len) }),
            Loc::Mmio => None,
        }
    }

    fn view(&self) -> Option<&RamView> {
        Some(self)
    }
}

/// Watched memory: what a reader on another thread uses to tell whether RAM
/// it read before has been written since, without reading it again.
///
/// The reader watches a [`CHUNK`] ([`RamView::watch`]); from then on every
/// write to it ([`Mem`]'s stores, [`Mem::ram_mut`]) bumps the chunk's
/// generation ([`RamView::chunk_gen`]). A write the guest made while the
/// watch was being set up may not count: it is visible to the reader once
/// the two threads have synchronised (a channel message each way), so what
/// the reader reads after that is current, and from then on any change
/// moves the generation. Stores relative to r1, r2 and r13 (stack and small
/// data, [`Mem::raw_write_u32`] and co.) are not counted.
impl RamView {
    /// Offset in RAM of `len` bytes at `addr`, if they are RAM.
    pub fn offset(&self, addr: u32, len: usize) -> Option<usize> {
        match locate(addr, len)? {
            Loc::Ram(off) => Some(off),
            Loc::Mmio => None,
        }
    }

    /// Starts counting writes to chunk `chunk` (RAM offset / [`CHUNK`]);
    /// returns whether it was not counted before.
    pub fn watch(&self, chunk: usize) -> bool {
        let pages = CHUNK >> CODE_PAGE_SHIFT;
        let mut new = false;
        let first = chunk.saturating_mul(pages);
        for f in self.buf.flags.iter().skip(first).take(pages) {
            new |= f.fetch_or(PAGE_WATCHED, Ordering::SeqCst) & PAGE_WATCHED == 0;
        }
        new
    }

    /// The write generation of watched chunk `chunk`: read it before reading
    /// the chunk's bytes.
    pub fn chunk_gen(&self, chunk: usize) -> u32 {
        self.buf.chunk_gen.get(chunk).map_or(0, |g| g.load(Ordering::Acquire))
    }
}

impl Ram for Mem {
    fn ram(&self, addr: u32, len: usize) -> Option<&[u8]> {
        Mem::ram(self, addr, len)
    }
}

pub struct Mem {
    /// MEM1, then MEM2, then the locked cache (`buf`'s bytes).
    ram: &'static mut [u8],
    buf: std::sync::Arc<RamBuf>,
    pub mmio: Box<dyn Mmio>,
    /// Per 4 KiB of `ram`: its flags (`buf.flags`: decoded code lives there,
    /// another thread watches it), and a generation bumped by every write
    /// to code in such a page (stores and [`Mem::ram_mut`]), so code caches
    /// can tell when to decode again.
    flags: &'static [AtomicU8],
    code_gen: Vec<u32>,
    /// Watched chunks [`Mem::ram_mut`] handed out since the last
    /// [`Mem::settle`]: their generations move again there, once the
    /// caller has written them.
    handed_out: Vec<u32>,
    /// One bit per [`CODE_LINE`] bytes of `ram`: decoded code lives there.
    /// A write to a code page that touches none of these lines (data next
    /// to code: the OS globals below the exception vectors, a module's data
    /// after its code) leaves the page's generation alone. Only the cold
    /// path reads it; `code` filters first.
    code_lines: Vec<u64>,
    /// Bumped with any code page's generation: unchanged means no code
    /// anywhere was written (recompiled code checks only this on a call).
    code_epoch: u32,
    /// RAM at every guest address it appears at (`flat` module), or null.
    flat: *mut u8,
    /// Per 4 KiB of `ram`: written since the last [`Mem::clear_dirty`].
    /// Empty until [`Mem::track_writes`].
    dirty: Box<[AtomicBool]>,
}

/// Granularity of code-write tracking.
pub const CODE_PAGE_SHIFT: u32 = 12;
/// Bytes per bit of `Mem::code_lines`.
const CODE_LINE: usize = 32;

impl Mem {
    pub fn new(mmio: Box<dyn Mmio>) -> Self {
        let size = MEM1_SIZE + MEM2_SIZE + LOCKED_CACHE_SIZE;
        let code_pages = size >> CODE_PAGE_SHIFT;
        let backing = flat::Backing::new();
        let (ptr, flat) = (backing.ptr, backing.flat);
        debug_assert!(size <= flat::SECTION_SIZE);
        let flags: Box<[AtomicU8]> = (0..code_pages).map(|_| AtomicU8::new(0)).collect();
        let chunk_gen = (0..size.div_ceil(CHUNK)).map(|_| AtomicU32::new(0)).collect();
        let buf = std::sync::Arc::new(RamBuf { ptr, _backing: backing, flags, chunk_gen });
        // SAFETY: `buf` owns the memory and the flags and lives as long as
        // `self`; the slices never leave `Mem` with the `'static` lifetime.
        let ram = unsafe { std::slice::from_raw_parts_mut(ptr, size) };
        let flags = unsafe { std::slice::from_raw_parts(buf.flags.as_ptr(), code_pages) };
        let code_lines = vec![0; (size / CODE_LINE).div_ceil(64)];
        Self {
            ram,
            buf,
            mmio,
            flags,
            code_gen: vec![0; code_pages],
            handed_out: Vec::new(),
            code_lines,
            code_epoch: 0,
            flat,
            dirty: Box::default(),
        }
    }

    /// Records from now on which 4 KiB pages of RAM are written, so two
    /// machines that were equal can be synced and compared by those pages
    /// alone (the lockstep checker). The first call marks every page as
    /// written. It also turns the flat mapping off for good: its stores
    /// ([`Mem::raw_write_u32`] and co.) would not be recorded.
    pub fn track_writes(&mut self) {
        if !self.dirty.is_empty() {
            return;
        }
        for f in self.flags {
            f.fetch_or(PAGE_TRACKED, Ordering::Relaxed);
        }
        self.dirty = (0..self.ram.len() >> CODE_PAGE_SHIFT).map(|_| AtomicBool::new(true)).collect();
        self.flat = std::ptr::null_mut();
    }

    /// Whether the page holding the RAM address `addr` may have been written
    /// since the last [`Mem::clear_dirty`]. Always true without
    /// [`Mem::track_writes`], and for addresses that are not RAM.
    pub fn is_dirty(&self, addr: u32) -> bool {
        match locate(addr, 1) {
            Some(Loc::Ram(off)) => self.dirty.get(off >> CODE_PAGE_SHIFT).is_none_or(|d| d.load(Ordering::Relaxed)),
            _ => true,
        }
    }

    /// The address of every 4 KiB page of RAM written since the last
    /// [`Mem::clear_dirty`]; none without [`Mem::track_writes`].
    pub fn dirty_pages(&self) -> impl Iterator<Item = u32> + '_ {
        self.dirty.iter().enumerate().filter(|(_, d)| d.load(Ordering::Relaxed)).map(|(page, _)| {
            let off = page << CODE_PAGE_SHIFT;
            match off {
                _ if off < MEM2_BASE => 0x8000_0000 + off as u32,
                _ if off < LOCKED_BASE => 0x9000_0000 + (off - MEM2_BASE) as u32,
                _ => 0xE000_0000 + (off - LOCKED_BASE) as u32,
            }
        })
    }

    /// Forgets the recorded writes.
    pub fn clear_dirty(&self) {
        for d in self.dirty.iter() {
            d.store(false, Ordering::Relaxed);
        }
    }

    /// Whether guest addresses map straight to host memory ([`Mem::raw_read_u32`] and co.).
    pub fn is_flat(&self) -> bool {
        !self.flat.is_null()
    }

    /// `N` bytes at `addr`, which the caller knows is RAM (recompiled code:
    /// stack and small-data accesses), with no lookup and no error to
    /// handle: an address with nothing mapped faults (an access violation).
    /// Without the flat mapping, the checked path, out of line, and an
    /// address with no RAM panics.
    #[inline(always)]
    fn raw_read<const N: usize>(&mut self, addr: u32) -> [u8; N] {
        if self.flat.is_null() {
            return self.raw_read_checked(addr);
        }
        // SAFETY: the reservation spans every 32-bit address, so this stays
        // inside it (bar the last N-1 bytes of the address space, which no
        // stack or small-data access reaches); RAM is mapped there, and
        // anything else faults (access violation) instead of reading other
        // memory.
        unsafe { self.flat.add(addr as usize).cast::<[u8; N]>().read_unaligned() }
    }

    /// Like [`Mem::raw_read`]. It does not count writes to code pages:
    /// stacks and small data hold no code.
    #[inline(always)]
    fn raw_write<const N: usize>(&mut self, addr: u32, bytes: [u8; N]) {
        if self.flat.is_null() {
            return self.raw_write_checked(addr, bytes);
        }
        // SAFETY: as in `raw_read`.
        unsafe { self.flat.add(addr as usize).cast::<[u8; N]>().write_unaligned(bytes) };
    }

    #[cold]
    #[inline(never)]
    fn raw_read_checked<const N: usize>(&mut self, addr: u32) -> [u8; N] {
        self.read_n(addr).unwrap_or_else(|_| panic!("stack or small-data read at {addr:#010x}: no RAM there"))
    }

    #[cold]
    #[inline(never)]
    fn raw_write_checked<const N: usize>(&mut self, addr: u32, bytes: [u8; N]) {
        self.write_n(addr, bytes).unwrap_or_else(|_| panic!("stack or small-data write at {addr:#010x}: no RAM there"))
    }

    #[inline(always)]
    pub fn raw_read_u8(&mut self, addr: u32) -> u8 {
        self.raw_read::<1>(addr)[0]
    }
    #[inline(always)]
    pub fn raw_read_u16(&mut self, addr: u32) -> u16 {
        u16::from_be_bytes(self.raw_read(addr))
    }
    #[inline(always)]
    pub fn raw_read_u32(&mut self, addr: u32) -> u32 {
        u32::from_be_bytes(self.raw_read(addr))
    }
    #[inline(always)]
    pub fn raw_read_u64(&mut self, addr: u32) -> u64 {
        u64::from_be_bytes(self.raw_read(addr))
    }
    #[inline(always)]
    pub fn raw_write_u8(&mut self, addr: u32, v: u8) {
        self.raw_write(addr, [v])
    }
    #[inline(always)]
    pub fn raw_write_u16(&mut self, addr: u32, v: u16) {
        self.raw_write(addr, v.to_be_bytes())
    }
    #[inline(always)]
    pub fn raw_write_u32(&mut self, addr: u32, v: u32) {
        self.raw_write(addr, v.to_be_bytes())
    }
    #[inline(always)]
    pub fn raw_write_u64(&mut self, addr: u32, v: u64) {
        self.raw_write(addr, v.to_be_bytes())
    }

    /// A read-only view of RAM for another thread.
    pub fn view(&self) -> RamView {
        RamView { buf: self.buf.clone() }
    }

    /// A write touched `ram[off..off + len]`: bump any code page and watched
    /// chunk in it.
    #[inline(always)]
    fn wrote(&mut self, off: usize, len: usize) {
        let (a, b) = (off >> CODE_PAGE_SHIFT, (off + len.max(1) - 1) >> CODE_PAGE_SHIFT);
        // SAFETY: `off + len` lies within `ram`, and `flags` has an entry per
        // 4 KiB of it.
        if unsafe { self.flags.get_unchecked(a).load(Ordering::Relaxed) | self.flags.get_unchecked(b).load(Ordering::Relaxed) } != 0 {
            self.wrote_flagged(off, len, false);
        }
    }

    /// `ram[off..off + len]` was written (or, `handed_out`, is about to be,
    /// by [`Mem::ram_mut`]'s caller): bump each code page whose code lines
    /// it touched, and each watched chunk in it.
    #[cold]
    #[inline(never)]
    fn wrote_flagged(&mut self, off: usize, len: usize, handed_out: bool) {
        let end = (off + len.max(1)).min(self.ram.len());
        if off >= end {
            return;
        }
        let page = 1usize << CODE_PAGE_SHIFT;
        for p in off >> CODE_PAGE_SHIFT..=(end - 1) >> CODE_PAGE_SHIFT {
            let flags = self.flags[p].load(Ordering::Relaxed);
            if flags & PAGE_TRACKED != 0 {
                // Only pages of a `Mem` with `dirty` carry the flag.
                self.dirty[p].store(true, Ordering::Relaxed);
            }
            if flags & PAGE_WATCHED != 0 {
                let chunk = p * page / CHUNK;
                self.buf.chunk_gen[chunk].fetch_add(1, Ordering::Release);
                if handed_out && self.handed_out.last() != Some(&(chunk as u32)) {
                    self.handed_out.push(chunk as u32);
                }
            }
            if flags & PAGE_CODE != 0 && self.has_code_line(off.max(p * page), end.min((p + 1) * page)) {
                self.code_gen[p] = self.code_gen[p].wrapping_add(1);
                self.code_epoch = self.code_epoch.wrapping_add(1);
            }
        }
    }

    /// Whether any byte of `ram[from..to]` (non-empty) is in a code line.
    fn has_code_line(&self, from: usize, to: usize) -> bool {
        let (first, last) = (from / CODE_LINE, (to - 1) / CODE_LINE);
        let mut l = first;
        while l <= last {
            let word = self.code_lines[l / 64] >> (l % 64);
            let n = (64 - l % 64).min(last - l + 1);
            let mask = if n == 64 { u64::MAX } else { (1 << n) - 1 };
            if word & mask != 0 {
                return true;
            }
            l += n;
        }
        false
    }

    /// Watched memory [`Mem::ram_mut`] handed out since the last call has
    /// been written by now: its generations move again, so a reader that
    /// read it between the hand-out and the write reads it again. Call it
    /// once per field, before the GX thread is sent more work.
    pub fn settle(&mut self) {
        for c in self.handed_out.drain(..) {
            self.buf.chunk_gen[c as usize].fetch_add(1, Ordering::Release);
        }
    }

    /// Marks the `len` bytes at `addr` as code and returns their first and
    /// last code page (indices for [`Mem::code_gen`]), or `None` outside RAM.
    pub fn mark_code(&mut self, addr: u32, len: usize) -> Option<(u32, u32)> {
        let Some(Loc::Ram(off)) = locate(addr, len) else { return None };
        let (a, b) = (off >> CODE_PAGE_SHIFT, (off + len.max(1) - 1) >> CODE_PAGE_SHIFT);
        for f in &self.flags[a..=b] {
            f.fetch_or(PAGE_CODE, Ordering::Relaxed);
        }
        for l in off / CODE_LINE..=(off + len.max(1) - 1) / CODE_LINE {
            self.code_lines[l / 64] |= 1 << (l % 64);
        }
        Some((a as u32, b as u32))
    }

    /// A 64-bit hash of all of RAM (MEM1, MEM2, the locked cache), for
    /// checking that two machines in lockstep still agree.
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &c in self.ram.as_chunks::<8>().0 {
            h = (h ^ u64::from_le_bytes(c))
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .rotate_left(23);
        }
        h
    }

    /// The write generation of code page `page`.
    #[inline(always)]
    pub fn code_gen(&self, page: u32) -> u32 {
        self.code_gen.get(page as usize).copied().unwrap_or(0)
    }

    /// Changes whenever any code page's generation does.
    #[inline(always)]
    pub fn code_epoch(&self) -> u32 {
        self.code_epoch
    }

    /// Bit 28 selects MEM2 for every mirror. Compute the backing offset
    /// independently of the bounds lookup, including for dependent reads.
    #[inline(always)]
    fn fast<const N: usize>(addr: u32) -> Option<usize> {
        const { assert!(matches!(N, 1 | 2 | 4 | 8)) };
        let prefix = (addr >> 28) as usize;
        let offset = (addr & 0x0FFF_FFFF) as usize;
        (offset + N <= BANK_BYTES[prefix] as usize).then_some(offset + (prefix & 1) * MEM2_BASE)
    }

    /// RAM bytes at `addr`, or `None` for MMIO or unmapped addresses.
    pub fn ram(&self, addr: u32, len: usize) -> Option<&[u8]> {
        match locate(addr, len)? {
            Loc::Ram(off) => Some(&self.ram[off..off + len]),
            Loc::Mmio => None,
        }
    }

    /// Returns the byte length up to the first NUL or `limit`, whichever comes first.
    ///
    /// A zero limit returns `Some(0)` for any address. A nonzero search
    /// returns `None` for MMIO or unmapped addresses, or if it cannot
    /// reach a NUL or the limit within its starting RAM bank.
    pub fn strnlen_ram(&self, addr: u32, limit: usize) -> Option<usize> {
        if limit == 0 {
            return Some(0);
        }
        let tail = self.ram_to_bank_end(addr)?;
        let available = tail.len().min(limit);
        tail[..available]
            .iter()
            .position(|&byte| byte == 0)
            .or_else(|| (available == limit).then_some(limit))
    }

    /// Borrows the bytes from a RAM address through the end of its bank.
    pub fn ram_to_bank_end(&self, addr: u32) -> Option<&[u8]> {
        let Loc::Ram(off) = locate(addr, 1)? else {
            return None;
        };
        let bank_end = if off < MEM2_BASE {
            MEM2_BASE
        } else if off < LOCKED_BASE {
            LOCKED_BASE
        } else {
            self.ram.len()
        };
        Some(&self.ram[off..bank_end])
    }

    /// Compares two `len`-byte ranges lexicographically as unsigned bytes.
    ///
    /// Returns `None` unless both full ranges lie in RAM within their
    /// respective banks. Empty ranges compare equal at any address.
    pub fn compare_ram(&self, lhs: u32, rhs: u32, len: usize) -> Option<std::cmp::Ordering> {
        if len == 0 {
            return Some(std::cmp::Ordering::Equal);
        }
        if len > MEM2_SIZE {
            return None;
        }
        Some(self.ram(lhs, len)?.cmp(self.ram(rhs, len)?))
    }

    pub fn ram_mut(&mut self, addr: u32, len: usize) -> Option<&mut [u8]> {
        match locate(addr, len)? {
            Loc::Ram(off) => {
                // Bulk writes (DMA, IOS replies, dcbz) count as writes to
                // any code or watched memory there.
                let (a, b) = (off >> CODE_PAGE_SHIFT, (off + len.max(1) - 1) >> CODE_PAGE_SHIFT);
                if self.flags[a..=b].iter().any(|f| f.load(Ordering::Relaxed) != 0) {
                    self.wrote_flagged(off, len, true);
                }
                Some(&mut self.ram[off..off + len])
            }
            Loc::Mmio => None,
        }
    }

    /// Whether a nonempty RAM range has neither watched nor decoded-code pages.
    pub fn is_untracked_ram_range(&self, addr: u32, len: usize) -> bool {
        if len == 0 || len > MEM2_SIZE {
            return false;
        }
        let Some(Loc::Ram(off)) = locate(addr, len) else {
            return false;
        };
        let first = off >> CODE_PAGE_SHIFT;
        let last = (off + len - 1) >> CODE_PAGE_SHIFT;
        self.flags[first..=last].iter().all(|f| f.load(Ordering::Relaxed) & !PAGE_TRACKED == 0)
    }

    /// Copies two disjoint RAM ranges, tracking writes across the destination.
    ///
    /// Returns false without touching memory if a range overlaps, crosses a
    /// bank boundary, or is outside RAM. An empty copy always succeeds.
    pub fn copy_ram_nonoverlapping(&mut self, dst: u32, src: u32, len: usize) -> bool {
        if len == 0 {
            return true;
        }
        if len > MEM2_SIZE {
            return false;
        }
        let (Some(Loc::Ram(dst)), Some(Loc::Ram(src))) = (locate(dst, len), locate(src, len)) else {
            return false;
        };
        if src < dst + len && dst < src + len {
            return false;
        }
        self.ram.copy_within(src..src + len, dst);
        self.wrote_flagged(dst, len, false);
        true
    }

    /// Moves bytes between RAM ranges, including overlapping mirrors.
    ///
    /// Tracks writes across the destination. Returns false without touching
    /// memory if either range crosses a bank boundary or is outside RAM.
    /// An empty move always succeeds.
    pub fn move_ram(&mut self, dst: u32, src: u32, len: usize) -> bool {
        if len == 0 {
            return true;
        }
        if len > MEM2_SIZE {
            return false;
        }
        let (Some(Loc::Ram(dst)), Some(Loc::Ram(src))) = (locate(dst, len), locate(src, len))
        else {
            return false;
        };
        self.ram.copy_within(src..src + len, dst);
        self.wrote_flagged(dst, len, false);
        true
    }

    /// Fills a RAM range with `value`, tracking writes across the destination.
    ///
    /// Returns false without touching memory if the range crosses a bank
    /// boundary or is outside RAM. An empty fill always succeeds.
    pub fn fill_ram(&mut self, dst: u32, value: u8, len: usize) -> bool {
        if len == 0 {
            return true;
        }
        if len > MEM2_SIZE {
            return false;
        }
        let Some(Loc::Ram(dst)) = locate(dst, len) else {
            return false;
        };
        self.ram[dst..dst + len].fill(value);
        self.wrote_flagged(dst, len, false);
        true
    }

    #[inline(always)]
    fn read_n<const N: usize>(&mut self, addr: u32) -> Result<[u8; N], Fault> {
        match Self::fast::<N>(addr) {
            // SAFETY: `fast` returns offsets of N bytes inside one RAM bank.
            Some(o) => Ok(unsafe { self.ram.as_ptr().add(o).cast::<[u8; N]>().read_unaligned() }),
            None => self.read_slow(addr),
        }
    }

    #[cold]
    #[inline(never)]
    fn read_slow<const N: usize>(&mut self, addr: u32) -> Result<[u8; N], Fault> {
        match locate_special(addr, N) {
            Some(Loc::Ram(off)) => Ok(self.ram[off..off + N].try_into().unwrap()),
            Some(Loc::Mmio) if N <= 4 => {
                let v = self.mmio.read(addr, N as u32);
                let bytes = v.to_be_bytes();
                Ok(bytes[4 - N..].try_into().unwrap())
            }
            _ => Err(Fault { addr, write: false }),
        }
    }

    #[inline(always)]
    fn write_n<const N: usize>(&mut self, addr: u32, bytes: [u8; N]) -> Result<(), Fault> {
        match Self::fast::<N>(addr) {
            Some(o) => {
                // SAFETY: `fast` returns offsets of N bytes inside one RAM bank.
                unsafe { self.ram.as_mut_ptr().add(o).cast::<[u8; N]>().write_unaligned(bytes) };
                self.wrote(o, N);
                Ok(())
            }
            None => self.write_slow(addr, bytes),
        }
    }

    #[cold]
    #[inline(never)]
    fn write_slow<const N: usize>(&mut self, addr: u32, bytes: [u8; N]) -> Result<(), Fault> {
        match locate_special(addr, N) {
            Some(Loc::Ram(off)) => {
                self.ram[off..off + N].copy_from_slice(&bytes);
                self.wrote(off, N);
                Ok(())
            }
            Some(Loc::Mmio) if N <= 4 => {
                let mut v = [0u8; 4];
                v[4 - N..].copy_from_slice(&bytes);
                self.mmio.write(addr, N as u32, u32::from_be_bytes(v));
                Ok(())
            }
            _ => Err(Fault { addr, write: true }),
        }
    }

    #[inline(always)]
    pub fn read_u8(&mut self, addr: u32) -> Result<u8, Fault> {
        Ok(self.read_n::<1>(addr)?[0])
    }
    #[inline(always)]
    pub fn read_u16(&mut self, addr: u32) -> Result<u16, Fault> {
        Ok(u16::from_be_bytes(self.read_n(addr)?))
    }
    #[inline(always)]
    pub fn read_u32(&mut self, addr: u32) -> Result<u32, Fault> {
        Ok(u32::from_be_bytes(self.read_n(addr)?))
    }
    #[inline(always)]
    pub fn read_u64(&mut self, addr: u32) -> Result<u64, Fault> {
        Ok(u64::from_be_bytes(self.read_n(addr)?))
    }
    #[inline(always)]
    pub fn write_u8(&mut self, addr: u32, v: u8) -> Result<(), Fault> {
        self.write_n(addr, [v])
    }
    #[inline(always)]
    pub fn write_u16(&mut self, addr: u32, v: u16) -> Result<(), Fault> {
        self.write_n(addr, v.to_be_bytes())
    }
    #[inline(always)]
    pub fn write_u32(&mut self, addr: u32, v: u32) -> Result<(), Fault> {
        self.write_n(addr, v.to_be_bytes())
    }
    #[inline(always)]
    pub fn write_u64(&mut self, addr: u32, v: u64) -> Result<(), Fault> {
        self.write_n(addr, v.to_be_bytes())
    }
}

/// RAM's bytes. Loading counts as a write to every code page, so decoded
/// blocks are decoded again.
impl snap::Snapshot for Mem {
    fn snap(&mut self, s: &mut snap::Snap) {
        s.tag(b"RAM ");
        s.bytes(self.ram);
        if s.loading() {
            for d in self.dirty.iter() {
                d.store(true, Ordering::Relaxed);
            }
            for g in &mut self.code_gen {
                *g = g.wrapping_add(1);
            }
            self.code_epoch = self.code_epoch.wrapping_add(1);
            for g in self.buf.chunk_gen.iter() {
                g.fetch_add(1, Ordering::Release);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct UnexpectedMmio;

    impl Mmio for UnexpectedMmio {
        fn read(&mut self, _addr: u32, _size: u32) -> u32 {
            panic!("unexpected MMIO read");
        }

        fn write(&mut self, _addr: u32, _size: u32, _value: u32) {
            panic!("unexpected MMIO write");
        }
    }

    /// Raw accesses (the flat views) and checked ones (the contiguous view)
    /// see the same bytes at every mirror.
    #[test]
    fn flat_views_alias_ram() {
        let mut m = Mem::new(Box::new(NullMmio));
        #[cfg(any(windows, target_os = "linux", target_os = "android"))]
        assert!(m.is_flat(), "the flat mapping should work on this system");
        m.write_u32(0x8000_1230, 0x1122_3344).unwrap();
        for a in [0x0000_1230, 0x8000_1230, 0xC000_1230] {
            assert_eq!(m.raw_read_u32(a), 0x1122_3344, "{a:#x}");
        }
        m.raw_write_u64(0xD100_0008, 0x0102_0304_0506_0708);
        assert_eq!(m.read_u64(0x9100_0008), Ok(0x0102_0304_0506_0708));
        assert_eq!(m.ram(0x1100_0008, 2), Some(&[1u8, 2][..]));
        m.raw_write_u16(0xE000_0010, 0xBEEF);
        assert_eq!(m.read_u16(0xE000_0010), Ok(0xBEEF));
        // Two machines do not share memory.
        let mut other = Mem::new(Box::new(NullMmio));
        assert_eq!(other.raw_read_u32(0x8000_1230), 0);
    }

    #[test]
    fn only_writes_to_code_lines_count() {
        let mut m = Mem::new(Box::new(NullMmio));
        let (p, _) = m.mark_code(0x8000_0100, 8).unwrap();
        let (g, e) = (m.code_gen(p), m.code_epoch());
        // Data in the same page, below and above the code's lines.
        m.write_u32(0x8000_00F8, 1).unwrap();
        m.write_u32(0x8000_0140, 1).unwrap();
        m.ram_mut(0x8000_0000, 0x100).unwrap().fill(0);
        assert_eq!((m.code_gen(p), m.code_epoch()), (g, e));
        // The code itself, through a mirror, a straddling store and DMA.
        m.write_u32(0xC000_0104, 1).unwrap();
        assert_eq!(m.code_gen(p), g + 1);
        m.write_u64(0x8000_00FC, 1).unwrap();
        assert_eq!(m.code_gen(p), g + 2);
        m.ram_mut(0x0000_0000, 0x1000).unwrap()[0] = 1;
        assert_eq!(m.code_gen(p), g + 3);
        assert_ne!(m.code_epoch(), e);
    }

    #[test]
    fn copy_ram_tracks_writes_to_interior_code_pages() {
        let mut m = Mem::new(Box::new(NullMmio));
        let src = 0x9000_0000;
        let dst = 0xc000_2000;
        let data = m.ram_mut(src, 0x2010).unwrap();
        data[0] = 0x12;
        data[0x1001] = 0x34;
        data[0x200f] = 0x56;
        let (page, _) = m.mark_code(0x8000_3000, 4).unwrap();
        let generation = m.code_gen(page);

        assert!(m.copy_ram_nonoverlapping(dst, src, 0x2010));
        assert_eq!(m.read_u8(0x8000_2000), Ok(0x12));
        assert_eq!(m.read_u8(0x8000_3001), Ok(0x34));
        assert_eq!(m.read_u8(0x8000_400f), Ok(0x56));
        assert_eq!(m.code_gen(page), generation + 1);
    }

    #[test]
    fn copy_ram_declines_aliases_and_invalid_ranges_without_writing() {
        let mut m = Mem::new(Box::new(NullMmio));
        let addr = 0x8000_1000;
        m.write_u32(addr, 0x1122_3344).unwrap();

        assert!(!m.copy_ram_nonoverlapping(addr + 1, 0xc000_1000, 3));
        assert!(!m.copy_ram_nonoverlapping(addr, 0xcc00_0000, 4));
        assert!(!m.copy_ram_nonoverlapping(addr, 0x817f_ffff, 4));
        assert!(!m.copy_ram_nonoverlapping(addr + 4, addr, usize::MAX));
        assert!(m.copy_ram_nonoverlapping(u32::MAX, u32::MAX, 0));
        assert_eq!(m.read_u32(addr), Ok(0x1122_3344));
    }

    #[test]
    fn move_ram_preserves_overlapping_source_bytes_in_both_directions() {
        let mut m = Mem::new(Box::new(NullMmio));
        let base = 0x8000_1000;
        let mirror = 0xc000_1000;
        let data = [0, 1, 2, 3, 4, 5, 6, 7];

        for (dst, src, expected) in [
            (base + 2, base, [0, 1, 0, 1, 2, 3, 6, 7]),
            (base, base + 2, [2, 3, 4, 5, 4, 5, 6, 7]),
            (mirror + 2, base, [0, 1, 0, 1, 2, 3, 6, 7]),
            (base, mirror + 2, [2, 3, 4, 5, 4, 5, 6, 7]),
            (mirror, base, data),
        ] {
            m.ram_mut(base, data.len()).unwrap().copy_from_slice(&data);
            assert!(m.move_ram(dst, src, 4));
            assert_eq!(m.ram(base, data.len()).unwrap(), &expected);
        }
    }

    #[test]
    fn move_and_fill_track_interior_destination_pages_and_preserve_neighbors() {
        let mut m = Mem::new(Box::new(NullMmio));
        let src = 0x9003_0000;
        let dst = 0xc003_0000;
        let len = 3 * CHUNK;
        let src_interior = src + CHUNK as u32;
        let dst_interior = dst + CHUNK as u32;
        m.write_u8(src_interior, 0x34).unwrap();
        m.write_u8(dst - 1, 0x12).unwrap();
        m.write_u8(dst + len as u32, 0x56).unwrap();

        let view = m.view();
        let src_chunk = view.offset(src_interior, 1).unwrap() / CHUNK;
        let dst_chunk = view.offset(dst_interior, 1).unwrap() / CHUNK;
        view.watch(src_chunk);
        view.watch(dst_chunk);
        let (src_page, _) = m.mark_code(src_interior, 1).unwrap();
        let (dst_page, _) = m.mark_code(dst_interior, 1).unwrap();

        assert!(m.move_ram(dst, src, len));
        assert_eq!(m.read_u8(dst_interior), Ok(0x34));
        assert_eq!(m.code_gen(dst_page), 1);
        assert_eq!(m.code_epoch(), 1);
        let moved = view.chunk_gen(dst_chunk);
        assert!(moved > 0);

        assert!(m.fill_ram(dst, 0xa7, len));
        assert!(m.ram(dst, len).unwrap().iter().all(|&byte| byte == 0xa7));
        assert_eq!(m.read_u8(dst - 1), Ok(0x12));
        assert_eq!(m.read_u8(dst + len as u32), Ok(0x56));
        assert_eq!(m.code_gen(dst_page), 2);
        assert_eq!(m.code_epoch(), 2);
        assert!(view.chunk_gen(dst_chunk) > moved);
        assert_eq!(m.code_gen(src_page), 0);
        assert_eq!(view.chunk_gen(src_chunk), 0);
    }

    #[test]
    fn move_and_fill_handle_invalid_and_empty_ranges_without_accessing_memory() {
        let mut m = Mem::new(Box::new(UnexpectedMmio));
        let ram = 0x8000_1000;
        let end = 0x817f_fffe;
        let mmio = 0xcc00_0000;
        m.write_u32(ram, 0x1122_3344).unwrap();
        m.write_u16(end, 0x7788).unwrap();
        m.mark_code(ram, 4).unwrap();
        m.mark_code(end, 2).unwrap();
        let view = m.view();
        let first_chunk = view.offset(ram, 4).unwrap() / CHUNK;
        let last_chunk = view.offset(end, 2).unwrap() / CHUNK;
        view.watch(first_chunk);
        view.watch(last_chunk);

        for addr in [mmio, end, u32::MAX] {
            assert!(!m.move_ram(ram, addr, 4));
            assert!(!m.move_ram(addr, ram, 4));
            assert!(!m.fill_ram(addr, 0xff, 4));
        }
        assert!(!m.move_ram(ram, ram, usize::MAX));
        assert!(!m.fill_ram(ram, 0xff, usize::MAX));

        assert!(m.move_ram(ram, u32::MAX, 0));
        assert!(m.move_ram(mmio, ram, 0));
        assert!(m.fill_ram(ram, 0xff, 0));
        assert!(m.fill_ram(u32::MAX, 0xff, 0));
        assert_eq!(m.read_u32(ram), Ok(0x1122_3344));
        assert_eq!(m.read_u16(end), Ok(0x7788));
        assert_eq!(m.code_epoch(), 0);
        assert_eq!(view.chunk_gen(first_chunk), 0);
        assert_eq!(view.chunk_gen(last_chunk), 0);
    }

    #[test]
    fn strnlen_ram_stops_at_nul_or_limit_within_a_bank() {
        let mut m = Mem::new(Box::new(UnexpectedMmio));
        let addr = 0x8000_0100;
        let mirror = 0xc000_0100;
        m.ram_mut(addr, 4)
            .unwrap()
            .copy_from_slice(&[0xff, b'A', 0, b'B']);
        assert_eq!(m.strnlen_ram(addr, 4), Some(2));
        assert_eq!(m.strnlen_ram(mirror, 1), Some(1));
        assert_eq!(m.strnlen_ram(mirror + 2, 2), Some(0));

        let page_end = 0x803f_fffe;
        m.write_u32(page_end, 0xaabb_cc00).unwrap();
        assert_eq!(m.strnlen_ram(page_end, 4), Some(3));

        for end in [0x817f_fffe, 0x93ff_fffe, 0xe000_3ffe] {
            m.write_u16(end, 0xab00).unwrap();
            assert_eq!(m.strnlen_ram(end, usize::MAX), Some(1));
            m.write_u16(end, 0xabcd).unwrap();
            assert_eq!(m.strnlen_ram(end, 2), Some(2));
            assert_eq!(m.strnlen_ram(end, 3), None);
            assert_eq!(m.strnlen_ram(end + 2, 1), None);
        }
    }

    #[test]
    fn compare_ram_uses_unsigned_bytes_and_validates_both_ranges() {
        use std::cmp::Ordering::{Equal, Greater, Less};

        let mut m = Mem::new(Box::new(UnexpectedMmio));
        let lhs = 0x8000_0100;
        let rhs = 0x9000_0100;
        m.ram_mut(lhs, 3).unwrap().copy_from_slice(&[0, 0x80, 0]);
        m.ram_mut(rhs, 3).unwrap().copy_from_slice(&[0, 0x7f, 0xff]);
        assert_eq!(m.compare_ram(lhs, rhs, 1), Some(Equal));
        assert_eq!(m.compare_ram(lhs, rhs, 3), Some(Greater));
        assert_eq!(m.compare_ram(rhs, lhs, 3), Some(Less));
        assert_eq!(m.compare_ram(lhs, 0xc000_0100, 3), Some(Equal));

        let end = 0x817f_fffe;
        m.write_u16(end, 0xabcd).unwrap();
        assert_eq!(m.compare_ram(lhs, end, 2), Some(Less));
        assert_eq!(m.compare_ram(lhs, end, 3), None);
        assert_eq!(m.compare_ram(end, lhs, 3), None);
        assert_eq!(m.compare_ram(lhs, rhs, usize::MAX), None);
    }

    #[test]
    fn ram_string_operations_skip_empty_ranges_and_decline_non_ram() {
        let m = Mem::new(Box::new(UnexpectedMmio));
        let ram = 0x8000_0100;
        for non_ram in [0xcc00_0000, 0x0800_0000, u32::MAX] {
            assert_eq!(m.strnlen_ram(non_ram, 0), Some(0));
            assert_eq!(m.strnlen_ram(non_ram, 1), None);
            assert_eq!(
                m.compare_ram(non_ram, non_ram, 0),
                Some(std::cmp::Ordering::Equal)
            );
            assert_eq!(m.compare_ram(non_ram, ram, 1), None);
            assert_eq!(m.compare_ram(ram, non_ram, 1), None);
        }
    }

    #[test]
    fn range_lookup_checks_the_entire_span_in_each_bank() {
        for prefix in 0u32..16 {
            let addr = prefix << 28;
            let (base, len) = match prefix {
                0 | 8 | 12 => (0, MEM1_SIZE),
                1 | 9 | 13 => (MEM2_BASE, MEM2_SIZE),
                14 => (LOCKED_BASE, LOCKED_CACHE_SIZE),
                _ => {
                    assert!(locate(addr, 0).is_none());
                    assert!(locate(addr, 1).is_none());
                    continue;
                }
            };
            let last = addr + len as u32 - 1;
            assert!(matches!(locate(addr, len), Some(Loc::Ram(n)) if n == base));
            assert!(matches!(locate(last, 1), Some(Loc::Ram(n)) if n == base + len - 1));
            assert!(matches!(locate(last, 0), Some(Loc::Ram(_))));
            assert!(locate(last, 2).is_none());
            assert!(locate(last, usize::MAX).is_none());
            assert!(locate(last + 1, 0).is_none());
        }
        for addr in [0x0800_0000, 0x0C00_0000, 0xC800_0000, 0xCC00_0000] {
            assert!(matches!(locate(addr, 4), Some(Loc::Mmio)));
        }
    }

    #[test]
    fn bank_offsets_match_checked_mapping_at_each_mirror_and_boundary() {
        fn check<const N: usize>(addr: u32) {
            let expected = match locate(addr, N) {
                Some(Loc::Ram(offset)) if offset < LOCKED_BASE => Some(offset),
                _ => None,
            };
            assert_eq!(Mem::fast::<N>(addr), expected, "{addr:#010x} size {N}");
        }
        for prefix in 0..16u32 {
            for edge in 0..64u32 {
                let base = (prefix << 28) | (edge << 22);
                for addr in base.saturating_sub(8)..=base + 8 {
                    check::<1>(addr);
                    check::<2>(addr);
                    check::<4>(addr);
                    check::<8>(addr);
                }
            }
        }
        check::<8>(u32::MAX);

        let mut m = Mem::new(Box::new(UnexpectedMmio));
        m.track_writes();
        for base in [0x8040_0000, 0x9040_0000] {
            m.clear_dirty();
            let word = 0x0102_0304_0506_0708;
            m.write_u64(base - 3, word).unwrap();
            assert_eq!(m.read_u64((base ^ 0x4000_0000) - 3), Ok(word));
            assert_eq!(m.read_u64((base ^ 0x8000_0000) - 3), Ok(word));
            assert_eq!(m.dirty_pages().collect::<Vec<_>>(), [base - 4096, base]);
        }
    }

    #[test]
    fn mirrors_share_backing() {
        let mut m = Mem::new(Box::new(NullMmio));
        m.write_u32(0x8000_1000, 0x1122_3344).unwrap();
        assert_eq!(m.read_u32(0xC000_1000), Ok(0x1122_3344));
        assert_eq!(m.read_u32(0x0000_1000), Ok(0x1122_3344));
        assert_eq!(m.read_u16(0x8000_1002), Ok(0x3344));
        m.write_u64(0x9000_0008, 0x0102_0304_0506_0708).unwrap();
        assert_eq!(m.read_u8(0xD000_000F), Ok(8));
        assert_eq!(m.read_u32(0x1000_0008), Ok(0x0102_0304));
    }

    #[test]
    fn bounds_and_unmapped_fault() {
        let mut m = Mem::new(Box::new(NullMmio));
        assert!(m.read_u32(0x817F_FFFC).is_ok());
        assert_eq!(m.read_u32(0x817F_FFFE), Err(Fault { addr: 0x817F_FFFE, write: false }));
        assert!(m.read_u32(0x8180_0000).is_err());
        assert!(m.write_u8(0xA000_0000, 1).is_err());
        assert!(m.read_u64(0xCC00_0000).is_err(), "64-bit MMIO is not a thing");
    }

    #[test]
    fn mmio_routes_by_size() {
        struct Echo(Vec<(u32, u32, u32)>);
        impl Mmio for Echo {
            fn read(&mut self, addr: u32, size: u32) -> u32 {
                addr.wrapping_add(size)
            }
            fn write(&mut self, addr: u32, size: u32, value: u32) {
                self.0.push((addr, size, value));
            }
        }
        let mut m = Mem::new(Box::new(Echo(Vec::new())));
        assert_eq!(m.read_u16(0xCC00_2000), Ok(0x2002));
        assert_eq!(m.read_u32(0x0D00_0000), Ok(0x0D00_0004));
        m.write_u16(0xCD00_0004, 0xBEEF).unwrap();
        assert!(m.ram(0xCC00_0000, 4).is_none());
    }

    #[test]
    fn scalar_accesses_only_forward_device_addresses_and_supported_widths() {
        use std::cell::RefCell;
        use std::rc::Rc;

        #[derive(Default)]
        struct Trace {
            reads: Vec<(u32, u32)>,
            writes: Vec<(u32, u32, u32)>,
        }
        struct Port(Rc<RefCell<Trace>>);
        impl Mmio for Port {
            fn read(&mut self, addr: u32, size: u32) -> u32 {
                self.0.borrow_mut().reads.push((addr, size));
                0xabcd_1234
            }
            fn write(&mut self, addr: u32, size: u32, value: u32) {
                self.0.borrow_mut().writes.push((addr, size, value));
            }
        }
        let trace = Rc::new(RefCell::new(Trace::default()));
        let mut mem = Mem::new(Box::new(Port(trace.clone())));
        for base in [0x0800_0000, 0x0c00_8000, 0xc800_0000, 0xcc00_8000] {
            mem.write_u8(base, 0xab).unwrap();
            mem.write_u16(base, 0x1234).unwrap();
            mem.write_u32(base, 0xabcd_1234).unwrap();
            assert_eq!(mem.read_u8(base), Ok(0x34));
            assert_eq!(mem.read_u16(base), Ok(0x1234));
            assert_eq!(mem.read_u32(base), Ok(0xabcd_1234));
            assert!(mem.write_u64(base, 1).is_err());
            assert!(mem.read_u64(base).is_err());
            let mut log = trace.borrow_mut();
            assert_eq!(log.reads, [(base, 1), (base, 2), (base, 4)]);
            assert_eq!(
                log.writes,
                [(base, 1, 0xab), (base, 2, 0x1234), (base, 4, 0xabcd_1234)]
            );
            log.reads.clear();
            log.writes.clear();
        }
        for addr in [
            0x017f_fffe,
            0x93ff_fffe,
            0x8800_0000,
            0x8c00_8000,
            0xe000_3ffe,
        ] {
            assert_eq!(mem.read_u32(addr), Err(Fault { addr, write: false }));
            assert_eq!(mem.write_u32(addr, 7), Err(Fault { addr, write: true }));
        }
        mem.write_u32(0xe000_3ffc, 7).unwrap();
        assert_eq!(mem.read_u32(0xe000_3ffc), Ok(7));
        assert!(trace.borrow().reads.is_empty());
        assert!(trace.borrow().writes.is_empty());
    }

    #[test]
    fn tracked_writes_mark_their_pages() {
        let mut m = Mem::new(Box::new(NullMmio));
        assert!(m.is_dirty(0x8000_0000));
        m.track_writes();
        assert!(m.is_dirty(0x9000_0000));
        m.clear_dirty();
        // Across a page boundary, through the flat accessor, a bulk
        // hand-out and a fill.
        m.write_u32(0x8000_1FFE, 1).unwrap();
        assert!(m.is_dirty(0x8000_1000) && m.is_dirty(0x8000_2000) && !m.is_dirty(0x8000_3000));
        m.clear_dirty();
        m.raw_write_u32(0x9000_4000, 1);
        m.ram_mut(0x8000_5000, 1).unwrap()[0] = 1;
        assert!(m.fill_ram(0x8000_7000, 1, 4));
        for addr in [0x9000_4000u32, 0x8000_5000, 0x8000_7000] {
            assert!(m.is_dirty(addr), "{addr:#x}");
        }
        assert!(!m.is_dirty(0x8000_1000));
        // Tracking alone does not make a range "watched".
        assert!(m.is_untracked_ram_range(0x8000_0000, 32));
    }
}
