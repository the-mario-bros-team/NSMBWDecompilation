//! Perspective fog, coefficient packing and frame restoration.
use super::super::transport::finish;
use super::*;

fn available(c: &Cpu) -> Option<()> {
    (c.msr & (guest_cpu::MSR_FP | guest_cpu::MSR_FP_FORCE) != 0).then_some(())
}
fn constant(c: &Cpu, m: &Mem, offset: u32) -> Option<[f64; 2]> {
    let bits = word(m, c.gpr[2].wrapping_sub(offset))?;
    Some([f64::from_bits(fp::single_to_double(bits)); 2])
}
fn double(m: &Mem, addr: u32) -> Option<f64> {
    Some(f64::from_be_bytes(m.ram(addr, 8)?.try_into().ok()?))
}
fn product(a: f64, b: f64) -> f64 {
    fp::round_single(a * fp::force25(b))
}

struct FogFrame {
    registers: [u32; 4],
    scalar: u64,
    pair: [u32; 2],
}
impl FogFrame {
    fn capture(c: &Cpu) -> Self {
        let lanes = c.fpr[31].map(f64::to_bits);
        Self {
            registers: c.gpr[28..32].try_into().unwrap(),
            scalar: lanes[0],
            pair: lanes.map(fp::double_to_single),
        }
    }
    fn save(&self, m: &mut Mem, sp: u32) {
        m.write_u64(sp + 48, self.scalar).unwrap();
        m.write_u32(sp + 56, self.pair[0]).unwrap();
        m.write_u32(sp + 60, self.pair[1]).unwrap();
        for (i, v) in self.registers.iter().enumerate().rev() {
            m.write_u32(sp + 32 + 4 * i as u32, *v).unwrap();
        }
    }
    fn reload(m: &Mem, sp: u32) -> Self {
        let read = |off| word(m, sp + off).unwrap();
        Self {
            registers: std::array::from_fn(|i| read(32 + i as u32 * 4)),
            scalar: double(m, sp + 48).unwrap().to_bits(),
            pair: [read(56), read(60)],
        }
    }
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    if c.gqr(0) & 7 >= 4 {
        return None;
    }
    let top = c.gpr[1];
    let sp = top.wrapping_sub(64);
    m.ram(sp, 72)?;
    let frame = FogFrame::capture(c);
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    frame.save(m, sp);
    let projection = (c.gpr[3] >> 3) & 1;
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    c.gpr[31] = c.gpr[3] & 7;
    c.gpr[30] = projection;
    c.gpr[29] = c.gpr[4];
    branch(c, projection.cmp(&0), projection == 0, 0x801c_899c, 52)
}
fn test(c: &mut Cpu, left: usize, right: usize) -> u32 {
    let code = fp::compare(c.fpr[left][0], c.fpr[right][0]);
    c.cr = (c.cr & 0x0fff_ffff) | (code << 28);
    c.fpscr = (c.fpscr & !0xf000) | (code << 12);
    code
}
pub(super) fn planes(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    Some(if test(c, 4, 3) == 2 {
        0x801c_89ac
    } else {
        0x801c_89a4
    })
}
pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    Some(if test(c, 2, 1) != 2 {
        0x801c_89bc
    } else {
        0x801c_89ac
    })
}
pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let zero = constant(c, m, 0x4e48)?;
    let factor = constant(c, m, 0x4e40)?;
    c.fpr[3] = zero;
    c.fpr[4] = factor;
    c.fpr[31][0] = zero[0];
    Some(0x801c_89d8)
}
pub(super) fn perspective(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let half = constant(c, m, 0x4e40)?;
    let unit = double(m, c.gpr[2].wrapping_sub(0x4e38))?;
    let [start, end, near, far] = [1, 2, 3, 4].map(|i: usize| c.fpr[i][0]);
    let depth = fp::round_single(far - near);
    let span = fp::round_single(end - start);
    let divisor = product(depth, span);
    c.fpr[2] = [span; 2];
    c.fpr[3] = [fp::round_single(product(far, near) / divisor); 2];
    c.fpr[4] = [fp::round_single(far / depth); 2];
    c.fpr[31] = [fp::round_single(start / span); 2];
    c.fpr[1] = half;
    c.fpr[0] = [unit, divisor];
    c.gpr[28] = 0;
    Some(0x801c_89f0)
}
pub(super) fn constants(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let half = constant(c, m, 0x4e40)?;
    let unit = double(m, c.gpr[2].wrapping_sub(0x4e38))?;
    c.fpr[1] = half;
    c.fpr[0][0] = unit;
    c.gpr[28] = 0;
    Some(0x801c_89f0)
}
pub(super) fn normalize<const STEP: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    if STEP {
        c.fpr[4] = [product(c.fpr[4][0], c.fpr[1][0]); 2];
        c.gpr[28] = c.gpr[28].wrapping_add(1);
    }
    Some(if test(c, 4, 0) == 4 {
        0x801c_89e8
    } else {
        0x801c_89f8
    })
}
pub(super) fn limits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let threshold = double(m, c.gpr[2].wrapping_sub(0x4e28))?;
    let scale = constant(c, m, 0x4e30)?;
    let zero = constant(c, m, 0x4e48)?;
    c.fpr[0][0] = threshold;
    c.fpr[2] = scale;
    c.fpr[1] = zero;
    Some(0x801c_8a10)
}
pub(super) fn condition(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    // The integer test replaces CR0 but the floating result survives in FPSCR.
    let greater = (test(c, 4, 1) >> 2) & 1;
    c.gpr[0] = greater;
    branch(c, greater.cmp(&0), greater == 0, 0x801c_8a28, 16)
}
pub(super) fn less(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    Some(if test(c, 4, 0) == 8 {
        0x801c_8a08
    } else {
        0x801c_8a28
    })
}
pub(super) fn scale(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let factor = constant(c, m, 0x4e20)?;
    let bias = c.gpr[2].wrapping_sub(0x4e18);
    let sp = c.gpr[1];
    m.ram(sp, 24)?;
    m.ram(bias, 8)?;
    let shift = c.gpr[28].wrapping_add(1) & 63;
    let bits = 1u32.checked_shl(shift).unwrap_or(0) ^ 0x8000_0000;
    m.write_u32(sp + 16, 0x4330_0000).unwrap();
    let offset = double(m, bias).unwrap();
    m.write_u32(sp + 20, bits).unwrap();
    let divisor = fp::round_single(double(m, sp + 16).unwrap() - offset);
    let coefficient = fp::round_single(c.fpr[3][0] / divisor);
    m.write_u32(sp + 12, fp::double_to_single(coefficient.to_bits()))
        .unwrap();
    c.gpr[0] = 0x4330_0000;
    c.gpr[3] = bits;
    c.fpr[0] = [coefficient; 2];
    c.fpr[1] = [product(factor[0], c.fpr[4][0]); 2];
    c.fpr[2][0] = offset;
    call(c, 0x802d_cc4c, 0x801c_8a64)
}
pub(super) fn submit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    m.ram(sp, 16)?;
    m.ram(c.gpr[29], 4)?;
    bp(m, 0xef00_0000 | (c.gpr[3] & 0xff_ffff));
    m.write_u8(FIFO, 97).unwrap();
    m.write_u32(sp + 8, fp::double_to_single(c.fpr[31][0].to_bits()))
        .unwrap();
    m.write_u32(FIFO, 0xf000_0000 | (c.gpr[28].wrapping_add(1) & 31))
        .unwrap();
    c.gpr[0] = word(m, c.gpr[29]).unwrap();
    c.gpr[6] = word(m, sp + 12).unwrap();
    c.gpr[9] = word(m, sp + 8).unwrap();
    c.gpr[7] = 0xee00_0000 | (c.gpr[6] >> 12);
    bp(m, c.gpr[7]);
    c.gpr[8] = (c.gpr[9] >> 12) & 0x7_ffff;
    c.gpr[3] = 0xee;
    c.gpr[4] = DEVICE;
    c.gpr[5] = 97;
    Some(c.pc + 128)
}
pub(super) fn finish_frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    if (c.gqr(0) >> 16) & 7 >= 4 {
        return None;
    }
    let sp = c.gpr[1];
    m.ram(sp, 72)?;
    let dst = port(m, c.gpr[4])?;
    let param = 0xf100_0000
        | (c.gpr[8] & 0x7_ffff)
        | ((c.gpr[9] >> 12) & 0x8_0000)
        | ((c.gpr[30] & 1) << 20)
        | ((c.gpr[31] & 7) << 21);
    let color = 0xf200_0000 | (c.gpr[0] >> 8);
    // The payload overwrites all four bytes after the header.
    let gx = if dst == FIFO {
        state(c, m)?
    } else {
        after_store(m, slot(c), dst, param)?
    };
    let marker = Marker::checked(m, gx)?;
    for value in [param, color] {
        m.write_u8(dst, c.gpr[5] as u8).unwrap();
        m.write_u32(dst, value).unwrap();
    }
    marker.clear(m);
    let frame = FogFrame::reload(m, sp);
    c.gpr[6] = color;
    c.gpr[7] = 0xf1;
    c.gpr[8] = param;
    c.gpr[3] = gx;
    c.gpr[28..32].copy_from_slice(&frame.registers);
    c.fpr[31] = [
        f64::from_bits(frame.scalar),
        f64::from_bits(fp::single_to_double(frame.pair[1])),
    ];
    finish::<64>(c, m)
}
pub(super) fn adjust(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let v = 0xe800_0000 | (c.gpr[4].wrapping_add(342) & 1023) | ((c.gpr[3] & 1) << 10);
    bp(m, v);
    marker.clear(m);
    c.gpr[3] = gx;
    c.gpr[4] = 0xe8;
    c.gpr[5] = DEVICE;
    c.gpr[6] = v;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
