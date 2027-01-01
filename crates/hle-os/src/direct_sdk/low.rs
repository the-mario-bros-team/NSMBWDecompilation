//! E1 physical exception vectors and real-mode BAT setup.
use super::{compare, edits::Edits, fingerprint, word, Cpu, Mem, Native};
use guest_cpu::{MSR_FP_FORCE, SPR_HID0, SPR_SRR0, SPR_SRR1};

mod bat;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x500, 30) => (0x1ec3_e847_ed86_d8d4, enter::<4>),
        (0x800, 30) => (0x9941_efd6_4952_ad89, enter::<7>),
        (0x900, 30) => (0x8dca_0ffc_1972_8d18, enter::<8>),
        (0x588 | 0x888 | 0x988, 4) => (0x77d3_ba8c_8578_dd71, dispatch),
        (0xc00, 4) => (0x073e_c764_0765_76ca, syscall),
        (0xc10, 3) => (0x4ea5_b58d_b6cf_c141, syscall_return),
        (0x001b_2740, 10) => (0xf9a2_556a_af48_c0ed, bat::prepare),
        (0x001b_2768, 4) => (0x5a2a_a93b_74ac_8406, bat::install::<536, 3>),
        (0x001b_2778, 4) => (0xd788_6592_c5b6_aa1e, bat::install::<528, 3>),
        (0x001b_2788, 4) => (0x0ee2_4e82_eb4f_bcfa, bat::install::<540, 5>),
        (0x001b_2798, 4) => (0x6323_a38b_2289_3492, bat::install::<532, 5>),
        (0x001b_27a8 | 0x001b_287c, 6) => (0x2e52_28cc_8951_9401, bat::resume),
        (0x001b_27c0, 10) => (0xa63f_43ca_9b2a_2500, bat::prepare),
        (0x001b_27e8, 4) => (0xe61a_7aa2_07ff_554e, bat::install::<568, 3>),
        (0x001b_27f8, 3) => (0x9adb_e4b5_0a89_78d7, bat::clear::<560>),
        (0x001b_2804, 4) => (0x8450_5084_8ac9_7324, bat::install::<570, 5>),
        (0x001b_2814, 3) => (0x45b4_58f8_6df8_2dd3, bat::clear::<562>),
        (0x001b_2820, 9) => (0x0967_06b3_c905_0a15, bat::prepare),
        (0x001b_2844, 4) => (0xb4fa_a38f_7e5a_b532, bat::install::<572, 3>),
        (0x001b_2854, 3) => (0x0cf3_6a21_f8d9_d7df, bat::clear::<564>),
        (0x001b_2860, 4) => (0x060b_2a97_c63c_7f38, bat::install::<574, 5>),
        (0x001b_2870, 3) => (0xd07b_991e_be41_65a3, bat::clear::<566>),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

// The vector saves only the volatile arguments and control registers.
// The OS handler fills the rest of the interrupted context later.
struct ExceptionFrame {
    args: [u32; 3],
    control: [u32; 4],
    return_pc: u32,
    return_msr: u32,
}

impl ExceptionFrame {
    fn capture(c: &Cpu) -> Self {
        Self {
            args: [c.gpr[3], c.gpr[4], c.gpr[5]],
            control: [c.cr, c.lr, c.ctr, c.xer],
            return_pc: c.spr[SPR_SRR0],
            return_msr: c.spr[SPR_SRR1],
        }
    }

    fn publish(&self, m: &mut Mem) -> Option<u32> {
        let base = word(m, 0xc0)?;
        let mut writes = Edits::<10>::new();
        for (i, v) in self.args.into_iter().enumerate() {
            writes.stage(m, base.wrapping_add(12 + 4 * i as u32), 4, v)?;
        }
        let flags = base.wrapping_add(0x1a2);
        let state = u16::from_be_bytes(writes.read(m, flags)?);
        writes.stage(m, flags, 2, state | 2)?;
        for (i, v) in self.control.into_iter().enumerate() {
            writes.stage(m, base.wrapping_add(0x80 + 4 * i as u32), 4, v)?;
        }
        writes.stage(m, base.wrapping_add(0x198), 4, self.return_pc)?;
        writes.stage(m, base.wrapping_add(0x19c), 4, self.return_msr)?;
        // The saved registers can overlap the pointer through a RAM mirror.
        let current = u32::from_be_bytes(writes.read(m, 0xd4)?);
        writes.commit(m);
        Some(current)
    }
}

fn enter<const INDEX: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let frame = ExceptionFrame::capture(c);
    let current = frame.publish(m)?;
    let recoverable = frame.return_msr & 2;
    c.spr[272] = frame.args[1]; // SPRG0
    c.spr[SPR_SRR1] = (c.msr & !MSR_FP_FORCE) | 0x30;
    c.gpr[3] = INDEX;
    c.gpr[4] = current;
    c.gpr[5] = recoverable;
    compare(c, recoverable.cmp(&0));
    Some(c.pc + if recoverable != 0 { 0x88 } else { 0x78 })
}

fn return_from_interrupt(c: &mut Cpu) -> u32 {
    // Same writable MSR bits and alignment as guest_cpu::interp::op19.
    const RFI_MASK: u32 = 0x87c0_ff73;
    c.msr = (c.msr & !RFI_MASK) | (c.spr[SPR_SRR1] & RFI_MASK);
    c.spr[SPR_SRR0] & !3
}

fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handler = word(m, 0x3000 + (c.gpr[3] & 0xff) * 4)?;
    c.gpr[5] = handler;
    c.spr[SPR_SRR0] = handler;
    Some(return_from_interrupt(c))
}

fn syscall(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[9] = c.spr[SPR_HID0];
    c.gpr[10] = c.gpr[9] | 8;
    c.spr[SPR_HID0] = c.gpr[10];
    Some(c.pc + 16)
}

fn syscall_return(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.spr[SPR_HID0] = c.gpr[9];
    Some(return_from_interrupt(c))
}
