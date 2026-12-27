//! Read-only special registers at native-hook entry.
//!
//! The hook entry point passes only `r0..r31` and `f0..f31`. The registers a
//! body also needs (`LR`, `CR`, `MSR`, `FPSCR`, `CTR`, `XER`, `DAR`, `DSISR`)
//! are published here, per thread, for the duration of the body: by `hle-os`
//! when it runs a body live or in the lockstep shadow, and by a checker such as
//! `diff-test` through [`set_hook_entry`] before it calls a body directly.

use guest_cpu::HookEntryRegs;
use std::cell::Cell;

std::thread_local! {
    static ENTRY: Cell<HookEntryRegs> = const { Cell::new(HookEntryRegs {
        lr: 0, cr: 0, msr: 0, fpscr: 0, ctr: 0, xer: 0, dar: 0, dsisr: 0, hid2: 0, wpar: 0, gqr: [0; 8],
    }) };
}

/// Publishes `regs` as the hook-entry registers; returns the previous value
/// so a nested body can restore it.
pub fn set_hook_entry(regs: HookEntryRegs) -> HookEntryRegs {
    ENTRY.with(|e| e.replace(regs))
}

/// All hook-entry special registers.
pub fn hook_entry() -> HookEntryRegs {
    ENTRY.with(Cell::get)
}

pub fn hook_entry_lr() -> u32 {
    hook_entry().lr
}
pub fn hook_entry_cr() -> u32 {
    hook_entry().cr
}
pub fn hook_entry_msr() -> u32 {
    hook_entry().msr
}
pub fn hook_entry_fpscr() -> u32 {
    hook_entry().fpscr
}
pub fn hook_entry_ctr() -> u32 {
    hook_entry().ctr
}
pub fn hook_entry_xer() -> u32 {
    hook_entry().xer
}
pub fn hook_entry_dar() -> u32 {
    hook_entry().dar
}
pub fn hook_entry_dsisr() -> u32 {
    hook_entry().dsisr
}

pub fn hook_entry_hid2() -> u32 {
    hook_entry().hid2
}
pub fn hook_entry_wpar() -> u32 {
    hook_entry().wpar
}
/// GQR`idx` at entry. Panics if `idx >= 8`.
pub fn hook_entry_gqr(idx: usize) -> u32 {
    hook_entry().gqr[idx]
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Cpu, SPR_DAR, SPR_DSISR, SPR_GQR0, SPR_HID2, SPR_WPAR};

    fn cpu() -> Cpu {
        let mut cpu = Cpu::new();
        cpu.lr = 0x8000_1234;
        cpu.cr = 0x2800_0042;
        cpu.msr = 0x0000_9032;
        cpu.fpscr = 0x0000_4000;
        cpu.ctr = 0x8010_0000;
        cpu.xer = 0x2000_0004;
        cpu.spr[SPR_DAR] = 0xCC00_8000;
        cpu.spr[SPR_DSISR] = 0x0800_0000;
        cpu.spr[SPR_HID2] = 0xA000_0000;
        cpu.spr[SPR_WPAR] = 0x0C00_8000;
        for i in 0..8 {
            cpu.spr[SPR_GQR0 + i] = 0x0007_0000 + i as u32;
        }
        cpu
    }

    #[test]
    fn cpu_exposes_dar_dsisr_and_the_entry_set() {
        let cpu = cpu();
        assert_eq!(cpu.dar(), 0xCC00_8000);
        assert_eq!(cpu.dsisr(), 0x0800_0000);
        let r = cpu.hook_entry_regs();
        assert_eq!((r.hid2, r.wpar), (0xA000_0000, 0x0C00_8000));
        assert_eq!(r.gqr, std::array::from_fn(|i| 0x0007_0000 + i as u32));
        let r = cpu.hook_entry_regs();
        assert_eq!(
            (r.lr, r.cr, r.msr, r.fpscr, r.ctr, r.xer, r.dar, r.dsisr),
            (0x8000_1234, 0x2800_0042, 0x9032, 0x4000, 0x8010_0000, 0x2000_0004, 0xCC00_8000, 0x0800_0000)
        );
    }

    #[test]
    fn every_getter_reads_the_published_value_and_restores() {
        let outer = set_hook_entry(cpu().hook_entry_regs());
        assert_eq!(outer, HookEntryRegs::default());
        assert_eq!(hook_entry_lr(), 0x8000_1234);
        assert_eq!(hook_entry_cr(), 0x2800_0042);
        assert_eq!(hook_entry_msr(), 0x9032);
        assert_eq!(hook_entry_fpscr(), 0x4000);
        assert_eq!(hook_entry_ctr(), 0x8010_0000);
        assert_eq!(hook_entry_xer(), 0x2000_0004);
        assert_eq!(hook_entry_dar(), 0xCC00_8000);
        assert_eq!(hook_entry_dsisr(), 0x0800_0000);
        assert_eq!(hook_entry_hid2(), 0xA000_0000);
        assert_eq!(hook_entry_wpar(), 0x0C00_8000);
        for i in 0..8 {
            assert_eq!(hook_entry_gqr(i), 0x0007_0000 + i as u32);
        }
        set_hook_entry(outer);
        assert_eq!(hook_entry(), HookEntryRegs::default());
    }

    #[test]
    fn entry_is_per_thread() {
        set_hook_entry(cpu().hook_entry_regs());
        std::thread::spawn(|| assert_eq!(hook_entry(), HookEntryRegs::default())).join().unwrap();
        set_hook_entry(HookEntryRegs::default());
    }
}
