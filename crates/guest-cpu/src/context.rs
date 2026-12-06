//! Cooperative task register state for the interpreter.

use crate::{Cpu, SPR_GQR0, SPR_SRR0, SPR_SRR1};
use guest_mem::snap::{Snap, Snapshot};
use std::mem::swap;

const GQR_COUNT: usize = 8;

/// The register state needed to suspend a cooperative guest task.
///
/// The active CPU owns the clock, decrementer, diagnostics, segment registers,
/// and SPRs outside the GQR and SRR sets.
#[derive(Clone, Default)]
pub struct CpuContext {
    pc: u32,
    cia: u32,
    gpr: [u32; 32],
    fpr: [[f64; 2]; 32],
    cr: u32,
    xer: u32,
    lr: u32,
    ctr: u32,
    msr: u32,
    fpscr: u32,
    gqr: [u32; GQR_COUNT],
    srr0: u32,
    srr1: u32,
}

impl Snapshot for CpuContext {
    fn snap(&mut self, data: &mut Snap) {
        data.tag(b"CTX ");
        guest_mem::snap!(data; self.pc, self.cia, self.gpr, self.fpr, self.cr, self.xer,
            self.lr, self.ctr, self.msr, self.fpscr, self.gqr, self.srr0, self.srr1);
    }
}

impl Cpu {
    /// Captures the current task registers at an instruction boundary.
    pub fn capture_context(&self) -> CpuContext {
        CpuContext {
            pc: self.pc,
            cia: self.cia,
            gpr: self.gpr,
            fpr: self.fpr,
            cr: self.cr,
            xer: self.xer,
            lr: self.lr,
            ctr: self.ctr,
            msr: self.msr,
            fpscr: self.fpscr,
            gqr: std::array::from_fn(|i| self.gqr(i)),
            srr0: self.spr[SPR_SRR0],
            srr1: self.spr[SPR_SRR1],
        }
    }

    /// Switches to a different task and returns the suspended outgoing context.
    /// The switch clears the active load reservation.
    #[must_use]
    pub fn switch_context(&mut self, mut next: CpuContext) -> CpuContext {
        swap(&mut self.pc, &mut next.pc);
        swap(&mut self.cia, &mut next.cia);
        swap(&mut self.gpr, &mut next.gpr);
        swap(&mut self.fpr, &mut next.fpr);
        swap(&mut self.cr, &mut next.cr);
        swap(&mut self.xer, &mut next.xer);
        swap(&mut self.lr, &mut next.lr);
        swap(&mut self.ctr, &mut next.ctr);
        swap(&mut self.msr, &mut next.msr);
        swap(&mut self.fpscr, &mut next.fpscr);
        self.spr[SPR_GQR0..SPR_GQR0 + GQR_COUNT].swap_with_slice(&mut next.gqr);
        swap(&mut self.spr[SPR_SRR0], &mut next.srr0);
        swap(&mut self.spr[SPR_SRR1], &mut next.srr1);
        self.reservation = None;
        next
    }
}
