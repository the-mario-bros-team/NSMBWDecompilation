//! Decoded-block cache for the interpreter: a straight run of guest code is
//! decoded once into handler calls, so running it again skips the
//! per-instruction fetch, address translation and first-level dispatch.
//! Guest memory counts writes to pages that hold decoded code; a block whose
//! pages were written since it was decoded (REL loading, relocation, code
//! patched by the game) is decoded again.

use guest_mem::Mem;

use crate::fast::{self, Handler};
use crate::{interp, Cpu, Stop};

/// Longest block, in instructions.
const MAX_LEN: usize = 32;
const PAGE_SIZE: u32 = 1 << guest_mem::CODE_PAGE_SHIFT;
const _: () = assert!(MAX_LEN <= (u8::MAX >> 1) as usize && MAX_LEN * 4 <= PAGE_SIZE as usize);
/// Direct-mapped block table, indexed by start address.
pub(crate) const SLOTS: usize = 1 << 16;
/// Decoded instructions kept before the whole cache is dropped.
const MAX_OPS: usize = 1 << 21;

#[derive(Clone, Copy)]
struct Slot {
    start: u32,
    first: u32,
    // The low bit records whether the last word is a polling branch.
    // Store it with the length to keep the slot at 16 bytes.
    len_branch: u8,
    /// Whether this block contains an instruction that needs the FPU. Kept
    /// with the decoded block so FPU-disabled runs do not rescan its words.
    has_fp: bool,
    /// First backing page and its write generation at decode time.
    page: u16,
    generation: u32,
}

const EMPTY: Slot = Slot {
    start: 1,
    first: 0,
    len_branch: 0,
    has_fp: false,
    page: 0,
    generation: 0,
};

/// Keep the word aligned while removing the four bytes of padding after
/// each word on 64-bit hosts. Read the handler by value, never by reference.
#[derive(Clone, Copy)]
#[repr(C, packed(4))]
struct Op(Handler, u32);

pub struct Blocks {
    slots: Vec<Slot>,
    bindings: crate::direct::Bindings,
    /// Only read for blocks that cross a page. Keeping this out of Slot
    /// fits four common lookups in a 64-byte cache line.
    next_generation: Vec<u32>,
    /// Decoded instructions in execution order.
    ops: Vec<Op>,
    /// Addresses the run loop must see as block starts.
    stops: Vec<u32>,
    pub built: u64,
    /// When set, every address a block was decoded at (the code profile
    /// `ppc-recomp` reads).
    pub starts: Option<std::collections::HashSet<u32>>,
}

fn handler(w: u32) -> Handler {
    if let Some(h) = fast::handler(w) {
        return h;
    }
    match w >> 26 {
        4 => interp::paired,
        19 => |c, _, w| interp::op19(c, w),
        31 => interp::op31,
        59 => |c, _, w| interp::fp_single(c, w),
        63 => |c, _, w| interp::fp_double(c, w),
        _ => interp::execute,
    }
}

/// Branches, `sc`, and the op-19 group (`bclr`, `bcctr`, `rfi`, `isync`).
fn ends_block(w: u32) -> bool {
    matches!(w >> 26, 16..=19)
}

impl Blocks {
    /// `stops`: addresses no block may run through (the caller checks them
    /// between blocks).
    pub fn new(stops: &[u32]) -> Self {
        let mut stops = stops.to_vec();
        stops.sort_unstable();
        stops.dedup();
        Self {
            slots: vec![EMPTY; SLOTS],
            bindings: crate::direct::Bindings::default(),
            next_generation: vec![0; SLOTS],
            ops: Vec::new(),
            stops,
            built: 0,
            starts: None,
        }
    }

    /// Adds instruction boundaries that the caller must see. A decoded
    /// block may already run through one of the new boundaries.
    pub fn add_stops(&mut self, stops: &[u32]) {
        let previous = self.stops.len();
        self.stops.extend_from_slice(stops);
        self.stops.sort_unstable();
        self.stops.dedup();
        if self.stops.len() != previous {
            self.clear();
        }
    }

    fn clear(&mut self) {
        self.slots.fill(EMPTY);
        self.ops.clear();
    }

    /// Slot of the valid block at `pc`, decoding it if needed;
    /// `None` when `pc` is not in RAM.
    #[inline]
    fn lookup(&mut self, mem: &mut Mem, pc: u32) -> Option<Slot> {
        let slot = (pc >> 2) as usize & (SLOTS - 1);
        let s = self.slots[slot];
        if s.start == pc && mem.code_gen(u32::from(s.page)) == s.generation {
            // RAM mirrors preserve the page offset. A block fits in at
            // most two consecutive pages, both marked by mark_code.
            if (pc & (PAGE_SIZE - 1)) + u32::from(s.len_branch >> 1) * 4 <= PAGE_SIZE
                || mem.code_gen(u32::from(s.page) + 1) == self.next_generation[slot]
            {
                return Some(s);
            }
        }
        self.build(mem, pc, slot)
    }

    fn build(&mut self, mem: &mut Mem, pc: u32, slot: usize) -> Option<Slot> {
        if self.ops.len() + MAX_LEN > MAX_OPS {
            self.clear();
        }
        let first = self.ops.len();
        let mut at = pc;
        let mut has_fp = false;
        while let Some(b) = mem.ram(at, 4) {
            let w = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
            has_fp |= crate::is_fp(w);
            self.ops.push(Op(handler(w), w));
            at = at.wrapping_add(4);
            if ends_block(w)
                || self.ops.len() - first == MAX_LEN
                || self.stops.binary_search(&at).is_ok()
            {
                break;
            }
        }
        let len = self.ops.len() - first;
        if len == 0 {
            return None;
        }
        self.built += 1;
        if let Some(s) = &mut self.starts {
            s.insert(pc);
        }
        let pages = mem.mark_code(pc, len * 4)?;
        let page = u16::try_from(pages.0).ok()?;
        if pages.0 != pages.1 {
            self.next_generation[slot] = mem.code_gen(pages.1);
        }
        self.bindings.invalidate(slot);
        self.slots[slot] = Slot {
            start: pc,
            first: first as u32,
            len_branch: (len as u8) << 1 | u8::from(crate::is_branch(self.ops[first + len - 1].1)),
            has_fp,
            page,
            generation: mem.code_gen(pages.0),
        };
        Some(self.slots[slot])
    }
}

impl Cpu {
    /// Runs the block at PC (one instruction when PC is not in RAM) and
    /// returns how many instructions completed and whether the last was a
    /// branch ([`crate::is_branch`]). It stops after a taken branch or an
    /// exception; on an error PC points at the failing instruction, as with
    /// [`Cpu::step`].
    pub fn run_block(&mut self, mem: &mut Mem, blocks: &mut Blocks) -> Result<(u32, bool), Stop> {
        let start = self.pc;
        let Some(block) = blocks.lookup(mem, start) else {
            let branch = mem.read_u32(start).is_ok_and(crate::is_branch);
            self.step(mem)?;
            return Ok((1, branch));
        };
        // FPU off (after a thread switch): a block with an FP instruction
        // runs one step at a time so the instruction traps where it is.
        let first = block.first as usize;
        let len = (block.len_branch >> 1) as usize;
        let slot = (start >> 2) as usize & (SLOTS - 1);
        if self.msr & (crate::MSR_FP | crate::MSR_FP_FORCE) == 0 && block.has_fp {
            let branch = crate::is_branch(blocks.ops[first].1);
            self.step(mem)?;
            return Ok((1, branch));
        }
        let ops = &blocks.ops[first..first + len];
        if crate::direct::enabled() {
            crate::direct::dispatch(
                self,
                mem,
                Some((&mut blocks.bindings, slot)),
                ops.iter().map(|op| op.1),
                |cpu, mem| cpu.run_decoded(mem, ops),
            )?;
        } else {
            self.run_decoded(mem, ops)?;
        }
        Ok((len as u32, block.len_branch & 1 != 0))
    }

    /// Interpret a complete block only after direct dispatch has declined it.
    #[inline]
    fn run_decoded(&mut self, mem: &mut Mem, ops: &[Op]) -> Result<(), Stop> {
        let mut pc = self.pc;
        // Every instruction that can redirect the PC ends the block.
        // Keep the different branch targets out of the common dispatch
        // site, but still retire each instruction at its own PC and cycle.
        let (&Op(handler, word), prefix) = ops.split_last().unwrap();
        for &Op(handler, word) in prefix {
            let next = pc.wrapping_add(4);
            self.cia = pc;
            self.pc = next;
            self.cycles += 1;
            // Common straight-line operations in the direct replay. Use
            // the same checked handlers for RAM, MMIO and faults.
            let result = match word >> 26 {
                14 => fast::addi(self, mem, word),
                32 => fast::lwz(self, mem, word),
                36 => fast::stw(self, mem, word),
                _ => handler(self, mem, word),
            };
            if let Err(e) = result {
                self.pc = pc;
                return Err(e);
            }
            debug_assert_eq!(self.pc, next);
            pc = next;
        }
        self.cia = pc;
        self.pc = pc.wrapping_add(4);
        self.cycles += 1;
        let result = match word >> 26 {
            16 => fast::bc(self, mem, word),
            18 => fast::b(self, mem, word),
            19 if (word >> 1) & 1023 == 16 => fast::bclr(self, mem, word),
            _ => handler(self, mem, word),
        };
        if let Err(e) = result {
            self.pc = pc;
            return Err(e);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::NullMmio;

    /// `addi r3, r3, imm` then `blr`.
    fn put(mem: &mut Mem, at: u32, imm: u16) {
        mem.write_u32(at, (14 << 26) | (3 << 21) | (3 << 16) | u32::from(imm)).unwrap();
        mem.write_u32(at + 4, 0x4E80_0020).unwrap();
    }

    fn run(cpu: &mut Cpu, mem: &mut Mem, blocks: &mut Blocks, at: u32) -> u32 {
        cpu.pc = at;
        cpu.gpr[3] = 0;
        cpu.lr = 0x8000_1000;
        cpu.run_block(mem, blocks).unwrap();
        cpu.gpr[3]
    }

    #[test]
    fn cached_poll_flag_follows_the_last_word_and_new_stops() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut blocks = Blocks::new(&[]);
        let mut cpu = Cpu::new();
        let start = 0x8000_4ffc;
        let last = start + 4 * (MAX_LEN as u32 - 1);
        let nop = 24 << 26;
        for i in 0..MAX_LEN as u32 {
            mem.write_u32(start + 4 * i, nop).unwrap();
        }
        cpu.lr = start;
        // A full block may end in a branch or an ordinary instruction.
        // Patch only the second page, through the uncached mirror.
        for (tail, branch) in [(nop, false), (0x4e80_0020, true), (nop, false)] {
            mem.write_u32(last | 0x4000_0000, tail).unwrap();
            let built = blocks.built;
            for _ in 0..2 {
                cpu.pc = start;
                let result = cpu.run_block(&mut mem, &mut blocks).unwrap();
                assert_eq!(result, (MAX_LEN as u32, branch));
                assert_eq!(blocks.built, built + 1);
            }
        }
        mem.write_u32(last, 0x4e80_0020).unwrap();
        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (32, true));
        blocks.add_stops(&[last]);
        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (31, false));
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (1, true));
    }

    #[test]
    fn block_endings_and_faults_match_single_steps() {
        use guest_mem::snap::{Snap, Snapshot};

        let start = 0x8000_4000;
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut blocks = Blocks::new(&[start + 8]);
        // An unconditional branch, conditional links, register targets,
        // a system call, a fall-through and faults in either slot.
        for (first, last) in [
            (0x3860_0001, 0x4800_0008),
            (0x3860_0001, 0x4182_0009),
            (0x3860_0001, 0x4200_0008),
            (0x3860_0001, 0x4E80_0021),
            (0x3860_0001, 0x4E80_0420),
            (0x3860_0001, 0x4400_0002),
            (0x3860_0001, 0x3883_0001),
            (0x8064_0000, 0x4800_0008),
            (0x3860_0001, 0x8064_0000),
            (0x0FE0_0000, 0x4800_0008),
        ] {
            mem.write_u32(start, first).unwrap();
            mem.write_u32(start + 4, last).unwrap();
            for (cr, ctr) in [(0, 1), (0x2000_0000, 8)] {
                let init = || {
                    let mut cpu = Cpu::new();
                    cpu.pc = start;
                    cpu.lr = start + 33;
                    cpu.cr = cr;
                    cpu.ctr = ctr;
                    cpu.gpr[4] = 0x7777_0000;
                    cpu
                };
                let (mut reference, mut cpu) = (init(), init());
                let expected = reference
                    .step(&mut mem)
                    .and_then(|()| reference.step(&mut mem))
                    .map(|()| (2, crate::is_branch(last)));
                assert_eq!(cpu.run_block(&mut mem, &mut blocks), expected);
                let (mut a, mut b) = (Snap::saver(), Snap::saver());
                reference.snap(&mut a);
                cpu.snap(&mut b);
                assert!(a.into_bytes() == b.into_bytes(), "{first:08x} {last:08x}");
                assert_eq!(reference.calls, cpu.calls);
            }
        }
    }

    #[test]
    fn dependent_word_loads_match_single_steps_including_faults() {
        use guest_mem::snap::{Snap, Snapshot};

        let mut mem = Mem::new(Box::new(NullMmio));
        let start = 0x8000_4000;
        let mut blocks = Blocks::new(&[]);
        // lwz r4,-4(r4) followed by lwz r3,0(r4) and blr.
        mem.write_u32(start, 0x8084_fffc).unwrap();
        mem.write_u32(start + 4, 0x8064_0000).unwrap();
        mem.write_u32(start + 8, 0x4e80_0020).unwrap();
        mem.write_u32(0x9000_0100, 0x1234_5678).unwrap();
        for target in [0x9000_0100, 0xd000_0100, 0xcc00_1000, 0x7777_0000] {
            mem.write_u32(0x8000_0200, target).unwrap();
            let init = || {
                let mut cpu = Cpu::new();
                cpu.pc = start;
                cpu.gpr[4] = 0x8000_0204;
                cpu.lr = start + 16;
                cpu
            };
            let (mut reference, mut cpu) = (init(), init());
            let expected = (0..3)
                .try_for_each(|_| reference.step(&mut mem))
                .map(|()| (3, true));
            assert_eq!(cpu.run_block(&mut mem, &mut blocks), expected);
            let (mut a, mut b) = (Snap::saver(), Snap::saver());
            reference.snap(&mut a);
            cpu.snap(&mut b);
            assert_eq!(a.into_bytes(), b.into_bytes());
        }
    }

    #[test]
    fn immediate_add_and_word_store_match_single_steps() {
        use guest_mem::snap::{Snap, Snapshot};

        struct Echo(u32);
        impl guest_mem::Mmio for Echo {
            fn read(&mut self, addr: u32, size: u32) -> u32 {
                assert_eq!((addr, size), (0xcc00_1000, 4));
                self.0
            }
            fn write(&mut self, addr: u32, size: u32, value: u32) {
                assert_eq!((addr, size), (0xcc00_1000, 4));
                self.0 = value;
            }
        }

        let start = 0x8000_4000;
        let mut mem = Mem::new(Box::new(Echo(0)));
        let mut blocks = Blocks::new(&[]);
        // addi r3,r4,-7 (or li r3,-7), stw r3,-4(r5), lwz r6,-4(r5), blr.
        mem.write_u32(start + 4, 0x9065_fffc).unwrap();
        mem.write_u32(start + 8, 0x80c5_fffc).unwrap();
        mem.write_u32(start + 12, 0x4e80_0020).unwrap();
        let targets = [
            0x8000_0200,
            0x9000_0100,
            0xd000_0100,
            0xcc00_1000,
            0x7777_0000,
        ];
        for add in [0x3864_fff9, 0x3860_fff9] {
            mem.write_u32(start, add).unwrap();
            for dest in targets {
                let init = || {
                    let mut cpu = Cpu::new();
                    cpu.pc = start;
                    cpu.lr = start + 16;
                    cpu.gpr[0] = 99;
                    cpu.gpr[4] = 5;
                    cpu.gpr[5] = dest + 4;
                    cpu
                };
                let (mut reference, mut cpu) = (init(), init());
                let expected = (0..4)
                    .try_for_each(|_| reference.step(&mut mem))
                    .map(|()| (4, true));
                let word = mem.read_u32(dest);
                if expected.is_ok() {
                    assert_eq!(word, Ok(reference.gpr[3]));
                    mem.write_u32(dest, 0).unwrap();
                }
                assert_eq!(cpu.run_block(&mut mem, &mut blocks), expected);
                assert_eq!(mem.read_u32(dest), word);
                let (mut a, mut b) = (Snap::saver(), Snap::saver());
                reference.snap(&mut a);
                cpu.snap(&mut b);
                assert_eq!(a.into_bytes(), b.into_bytes());
            }
        }
    }

    #[test]
    fn decoded_integer_prefix_preserves_flags_and_overflow() {
        use guest_mem::snap::{Snap, Snapshot};

        let start = 0x8000_4000;
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut blocks = Blocks::new(&[]);
        mem.write_u32(start + 4, 0x4182_0010).unwrap(); // beq
        let regs = (31 << 26) | (3 << 21) | (4 << 16) | (5 << 11);
        let or = regs | (444 << 1);
        let add = regs | (266 << 1);
        let rotate = (21 << 26) | (3 << 21) | (4 << 16) | (31 << 11) | (27 << 6) | (4 << 1);
        for word in [
            or,
            or | 1,
            add,
            add | 1,
            add | 0x400,
            add | 0x401,
            rotate,
            rotate | 1,
            0x2c04_ffff, // cmpwi cr0,r4,-1
            0x2f84_8000, // cmpwi cr7,r4,-32768
        ] {
            mem.write_u32(start, word).unwrap();
            for x in [0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_8000, u32::MAX] {
                let init = || {
                    let mut cpu = Cpu::new();
                    cpu.pc = start;
                    cpu.cr = 0x2154_6789;
                    cpu.xer = x & 0xe000_0000;
                    cpu.gpr[3] = x;
                    cpu.gpr[4] = x;
                    cpu.gpr[5] = 1;
                    cpu
                };
                let (mut reference, mut cpu) = (init(), init());
                reference.step(&mut mem).unwrap();
                reference.step(&mut mem).unwrap();
                assert_eq!(cpu.run_block(&mut mem, &mut blocks), Ok((2, true)));
                let (mut a, mut b) = (Snap::saver(), Snap::saver());
                reference.snap(&mut a);
                cpu.snap(&mut b);
                assert_eq!(a.into_bytes(), b.into_bytes(), "{word:#010x} {x:#010x}");
            }
        }
    }

    #[test]
    fn word_multiply_and_immediate_shift_match_single_steps() {
        let start = 0x8000_4000;
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut blocks = Blocks::new(&[]);
        mem.write_u32(start + 4, 0x4e80_0020).unwrap(); // blr
        let mut check = |word| {
            mem.write_u32(start, word).unwrap();
            let inputs = [
                0,
                1,
                0x7fff_ffff,
                0x8000_0000,
                0x8000_0001,
                u32::MAX - 1,
                u32::MAX,
            ];
            for x in inputs {
                for xer in [0, 0xe000_0000] {
                    let init = || {
                        let mut cpu = Cpu::new();
                        cpu.pc = start;
                        cpu.lr = start + 16;
                        cpu.cr = 0xa987_6543;
                        cpu.xer = xer;
                        cpu.gpr[3] = x;
                        cpu.gpr[4] = !x;
                        cpu.gpr[5] = 3;
                        cpu
                    };
                    let (mut reference, mut cpu) = (init(), init());
                    reference.step(&mut mem).unwrap();
                    reference.step(&mut mem).unwrap();
                    assert_eq!(cpu.run_block(&mut mem, &mut blocks), Ok((2, true)));
                    assert_eq!(cpu.gpr, reference.gpr, "{word:#010x} {x:#010x}");
                    assert_eq!(cpu.xer, reference.xer, "{word:#010x} {x:#010x}");
                    assert_eq!(cpu.cr, reference.cr, "{word:#010x} {x:#010x}");
                }
            }
        };
        for a in [3, 4] {
            let regs = (31 << 26) | (3 << 21) | (a << 16);
            for flags in [0, 1, 0x400, 0x401] {
                check(regs | (5 << 11) | (235 << 1) | flags);
            }
            for shift in 0..32 {
                for rc in [0, 1] {
                    check(regs | (shift << 11) | (824 << 1) | rc);
                }
            }
        }
    }

    #[test]
    fn overlapping_blocks_keep_each_word_with_its_handler() {
        use guest_mem::snap::{Snap, Snapshot};

        let start = 0x8000_4000;
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut blocks = Blocks::new(&[start + 4 * MAX_LEN as u32]);
        // Mix inline addi, decoded ori and addis, and generic xori.
        let words = [0x3863_0001, 0x6063_0040, 0x6863_0010, 0x3c63_0001];
        for i in 0..MAX_LEN {
            mem.write_u32(start + 4 * i as u32, words[i % words.len()])
                .unwrap();
        }
        for _ in 0..2 {
            for offset in 0..MAX_LEN {
                let mut cpu = Cpu::new();
                cpu.pc = start + 4 * offset as u32;
                cpu.gpr[3] = 0xfffe_ffff;
                let mut reference = cpu.clone();
                for _ in offset..MAX_LEN {
                    reference.step(&mut mem).unwrap();
                }
                let n = (MAX_LEN - offset) as u32;
                assert_eq!(cpu.run_block(&mut mem, &mut blocks), Ok((n, false)));
                let (mut a, mut b) = (Snap::saver(), Snap::saver());
                reference.snap(&mut a);
                cpu.snap(&mut b);
                assert_eq!(a.into_bytes(), b.into_bytes(), "length {n}");
            }
            assert_eq!(blocks.built, MAX_LEN as u64);
        }
    }

    #[test]
    fn rewritten_code_is_decoded_again() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut cpu = Cpu::new();
        let mut blocks = Blocks::new(&[]);
        let at = 0x8000_4000;
        put(&mut mem, at, 1);
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, at), 1);
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, at), 1);
        assert_eq!(blocks.built, 1, "the second run reuses the block");
        // A store through the uncached mirror.
        mem.write_u32(0xC000_4000, (14 << 26) | (3 << 21) | (3 << 16) | 2).unwrap();
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, at), 2);
        // A bulk write (DMA, disc read).
        let code = mem.ram_mut(0x0000_4000, 4).unwrap();
        code.copy_from_slice(&((14u32 << 26) | (3 << 21) | (3 << 16) | 3).to_be_bytes());
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, at), 3);
        // Writes to other pages leave the block alone.
        mem.write_u32(0x8000_8000, 0).unwrap();
        let built = blocks.built;
        run(&mut cpu, &mut mem, &mut blocks, at);
        assert_eq!(blocks.built, built);
    }

    #[test]
    fn added_stop_splits_an_already_decoded_block() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut cpu = Cpu::new();
        let start = 0x8000_4000;
        let mut blocks = Blocks::new(&[start + 8]);
        for (offset, word) in [(0, 0x3860_0001), (4, 0x3880_0002), (8, 0x4800_0000)] {
            mem.write_u32(start + offset, word).unwrap();
        }
        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (2, false));
        blocks.add_stops(&[start + 4]);
        cpu.pc = start;
        cpu.gpr[4] = 0;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (1, false));
        assert_eq!((cpu.pc, cpu.gpr[3], cpu.gpr[4]), (start + 4, 1, 0));
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (1, false));
        assert_eq!((cpu.pc, cpu.gpr[4]), (start + 8, 2));
    }

    #[test]
    fn duplicate_stops_are_deduplicated_without_invalidating_blocks() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut cpu = Cpu::new();
        let start = 0x8000_5000;
        let mut blocks = Blocks::new(&[start + 8, start + 4, start + 4]);
        for (offset, word) in [(0, 0x3860_0001), (4, 0x3880_0002), (8, 0x38A0_0003)] {
            mem.write_u32(start + offset, word).unwrap();
        }

        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (1, false));
        assert_eq!(blocks.stops, [start + 4, start + 8]);
        let built = blocks.built;

        blocks.add_stops(&[start + 8, start + 4, start + 4]);
        assert_eq!(blocks.built, built);
        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (1, false));
        assert_eq!(
            blocks.built, built,
            "duplicate stops preserve the decoded block"
        );
    }

    #[test]
    fn decoded_fp_metadata_tracks_code_rewrites_and_fpu_traps_at_first_fp() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut cpu = Cpu::new();
        let start = 0x8000_6000;
        let mut blocks = Blocks::new(&[start + 12]);
        // addi, then an FP operation (fadd), then another integer op.
        mem.write_u32(start, 0x3860_0001).unwrap();
        mem.write_u32(start + 4, 0xFC22_10EE).unwrap();
        mem.write_u32(start + 8, 0x38A0_0002).unwrap();
        cpu.pc = start;
        assert!(matches!(
            cpu.run_block(&mut mem, &mut blocks),
            Ok((1, false))
        ));
        assert!(blocks.slots[(start >> 2) as usize & (SLOTS - 1)].has_fp);
        assert_eq!(cpu.pc, start + 4);

        // Replacing that instruction invalidates the block and its metadata.
        mem.write_u32(start + 4, 0x3880_0003).unwrap();
        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks), Ok((3, false)));
        assert!(!blocks.slots[(start >> 2) as usize & (SLOTS - 1)].has_fp);
        assert_eq!(cpu.gpr[4], 3);
        assert_eq!(cpu.gpr[5], 2);
    }

    #[test]
    fn colliding_blocks_keep_their_own_page_checks() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut cpu = Cpu::new();
        let start = 0x9000_4ffc;
        let other = start + 4 * SLOTS as u32;
        let mut blocks = Blocks::new(&[start + 8, other + 4]);
        mem.write_u32(start, 0x3860_0001).unwrap();
        mem.write_u32(start + 4, 0x3863_0002).unwrap();
        mem.write_u32(other, 0x3860_0004).unwrap();
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, start), 3);
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, other), 4);
        // The second block ends exactly at the boundary. A write to the
        // following page must not force it to decode again.
        mem.mark_code(other + 4, 4).unwrap();
        mem.write_u32(other + 4, 0x3860_0005).unwrap();
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, other), 4);
        assert_eq!(blocks.built, 2);
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, start), 3);
        mem.write_u32(0xd000_5000, 0x3863_0006).unwrap();
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, start), 7);
        mem.write_u32(0x1000_4ffc, 0x3860_0002).unwrap();
        assert_eq!(run(&mut cpu, &mut mem, &mut blocks, start), 8);
        assert_eq!(blocks.built, 5);
        assert_eq!(std::mem::size_of::<Slot>(), 16);
    }

    #[test]
    fn cross_page_block_checks_both_code_generations() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut cpu = Cpu::new();
        let start = 0x8000_4FFC;
        let mut blocks = Blocks::new(&[start + 8]);
        mem.write_u32(start, 0x3860_0001).unwrap();
        mem.write_u32(start + 4, 0x3880_0002).unwrap();
        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (2, false));
        let built = blocks.built;

        // Rewrite the instruction on the second code page through its mirror.
        mem.write_u32(0xC000_5000, 0x3880_0003).unwrap();
        cpu.pc = start;
        assert_eq!(cpu.run_block(&mut mem, &mut blocks).unwrap(), (2, false));
        assert_eq!(blocks.built, built + 1);
        assert_eq!(cpu.gpr[4], 3);
    }
}
