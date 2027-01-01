//! E1 block address translation for the two RAM banks. Calls enter at
//! physical addresses with translation off. Each isync ends a block.
use super::{return_from_interrupt, Cpu, Mem, MSR_FP_FORCE, SPR_SRR0, SPR_SRR1};

#[derive(Clone, Copy)]
struct Mapping {
    upper: u32,
    lower: u32,
}

impl Mapping {
    // Upper register encodes the effective base, length in 128 KiB
    // units and both validity bits. Lower holds physical base and WIMG/PP.
    fn ram(base: u32, mib: u32, attributes: u32) -> Self {
        Self {
            upper: base | ((mib * 8 - 1) << 2) | 3,
            lower: (base & 0x3fff_ffff) | attributes,
        }
    }

    fn prepare(self, c: &mut Cpu, reg: usize) {
        c.gpr[reg] = self.upper;
        c.gpr[reg + 1] = self.lower;
    }
}

pub(super) fn prepare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    const CACHED: u32 = 2;
    const GUARDED_UNCACHED: u32 = 0x2a;
    let (a, b, len) = match c.pc {
        0x001b_2740 => (
            Mapping::ram(0x8000_0000, 16, CACHED),
            Mapping::ram(0x8100_0000, 8, CACHED),
            40,
        ),
        0x001b_27c0 => (
            Mapping::ram(0x9000_0000, 32, CACHED),
            Mapping::ram(0xd000_0000, 64, GUARDED_UNCACHED),
            40,
        ),
        0x001b_2820 => (
            Mapping::ram(0x9200_0000, 16, CACHED),
            Mapping::ram(0x9300_0000, 4, CACHED),
            36,
        ),
        _ => return None,
    };
    if len == 40 {
        c.gpr[7] = 0;
    }
    a.prepare(c, 3);
    b.prepare(c, 5);
    Some(c.pc + len)
}

// The intermediate invalidation is internal to the block. Reload the
// live pair after each barrier, including the register used to clear it.
pub(super) fn install<const SPR: usize, const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.spr[SPR] = c.gpr[REG];
    c.spr[SPR + 1] = c.gpr[REG + 1];
    Some(c.pc + 16)
}

pub(super) fn clear<const SPR: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.spr[SPR..SPR + 2].fill(c.gpr[7]);
    Some(c.pc + 12)
}

pub(super) fn resume(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.spr[SPR_SRR1] = (c.msr & !MSR_FP_FORCE) | 0x30;
    c.spr[SPR_SRR0] = c.lr;
    c.gpr[3] = c.lr;
    Some(return_from_interrupt(c))
}
