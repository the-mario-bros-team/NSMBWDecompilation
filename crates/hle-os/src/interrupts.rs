//! Guarded SDK operations for the guest MSR's external interrupt enable bit.

use guest_cpu::{Cpu, MSR_EE};
use guest_mem::Mem;
use std::cmp::Ordering;

/// The three interrupt-level leaves in the generic DOL SDK.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterruptMask {
    Disable,
    Enable,
    Restore,
}

pub(super) const DISABLE: [u32; 5] = [
    0x7c60_00a6, // mfmsr r3
    0x5464_045e, // rlwinm r4,r3,0,17,15
    0x7c80_0124, // mtmsr r4
    0x5463_8ffe, // rlwinm r3,r3,17,31,31
    0x4e80_0020, // blr
];
pub(super) const ENABLE: [u32; 5] = [
    0x7c60_00a6, // mfmsr r3
    0x6064_8000, // ori r4,r3,0x8000
    0x7c80_0124, // mtmsr r4
    0x5463_8ffe, // rlwinm r3,r3,17,31,31
    0x4e80_0020, // blr
];
pub(super) const RESTORE: [u32; 9] = [
    0x2c03_0000, // cmpwi r3,0
    0x7c80_00a6, // mfmsr r4
    0x4182_000c, // beq disable
    0x6085_8000, // ori r5,r4,0x8000
    0x4800_0008, // b restore
    0x5485_045e, // disable: rlwinm r5,r4,0,17,15
    0x7ca0_0124, // restore: mtmsr r5
    0x5483_8ffe, // rlwinm r3,r4,17,31,31
    0x4e80_0020, // blr
];

pub(super) struct InterruptMaskPlan {
    operation: InterruptMask,
    pub(super) blr: u32,
    pub(super) cycles: u64,
    /// The final possible hardware poll before the BLR, measured from entry.
    pub(super) inner_poll: Option<u64>,
}

impl InterruptMask {
    pub(super) fn check(self, mem: &Mem, entry: u32, cpu: &Cpu) -> Option<InterruptMaskPlan> {
        let code = match self {
            Self::Disable => &DISABLE[..],
            Self::Enable => &ENABLE,
            Self::Restore => &RESTORE,
        };
        let bytes = mem.ram(entry, 4 * code.len())?;
        let return_to = cpu.lr & !3;
        let return_word = mem.ram(return_to, 4)?;
        if entry == 0
            || entry & 3 != 0
            || return_to == 0
            || bytes.as_ptr_range().contains(&return_word.as_ptr())
            || !bytes
                .as_chunks::<4>()
                .0
                .iter()
                .copied()
                .map(u32::from_be_bytes)
                .eq(code.iter().copied())
        {
            return None;
        }
        let (cycles, inner_poll) = match self {
            Self::Disable | Self::Enable => (5, None),
            Self::Restore if cpu.gpr[3] == 0 => (7, Some(3)),
            Self::Restore => (8, Some(5)),
        };
        Some(InterruptMaskPlan {
            operation: self,
            blr: entry.checked_add(4 * (code.len() as u32 - 1))?,
            cycles,
            inner_poll,
        })
    }
}

impl InterruptMaskPlan {
    /// Applies the leaf's CPU updates and executes its final BLR with the
    /// interpreter so the retired PC, LR masking and cycle count agree.
    pub(super) fn apply(&self, cpu: &Cpu, mem: &mut Mem) -> Option<Cpu> {
        let mut next = cpu.clone();
        self.update_registers(&mut next);
        next.pc = self.blr;
        next.cycles = cpu.cycles.checked_add(self.cycles)? - 1;
        next.step(mem).ok()?;
        Some(next)
    }

    /// Used only after checking that the entire leaf fits before the next poll.
    pub(super) fn apply_direct(&self, cpu: &mut Cpu) {
        self.update_registers(cpu);
        cpu.cycles += self.cycles;
        cpu.finish_native_leaf(self.blr);
    }

    fn update_registers(&self, cpu: &mut Cpu) {
        let old = cpu.msr;
        let enabled = match self.operation {
            InterruptMask::Disable => false,
            InterruptMask::Enable => true,
            InterruptMask::Restore => cpu.gpr[3] != 0,
        };
        let msr = (old & !MSR_EE) | if enabled { MSR_EE } else { 0 };
        if self.operation == InterruptMask::Restore {
            let cr0 = match (cpu.gpr[3] as i32).cmp(&0) {
                Ordering::Less => 8,
                Ordering::Equal => 2,
                Ordering::Greater => 4,
            } | (cpu.xer >> 31);
            cpu.cr = (cpu.cr & 0x0fff_ffff) | (cr0 << 28);
            cpu.gpr[4] = old;
            cpu.gpr[5] = msr;
        } else {
            cpu.gpr[4] = msr;
        }
        cpu.gpr[3] = u32::from(old & MSR_EE != 0);
        cpu.msr = msr;
    }
}
