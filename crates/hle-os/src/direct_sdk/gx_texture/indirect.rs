//! Indirect transform and scale registers. The three column commands
//! consume the 2x3 matrix in column order and split its exponent.
use super::*;

// A frame or RAM-backed port could change the pointer needed later.
// Decline such aliases before mutating either region.
fn stable_state(c: &Cpu, m: &Mem, addr: u32, len: usize) -> Option<u32> {
    let dst = m.ram(addr, len)?.as_ptr_range();
    let src = m.ram(slot(c), 4)?.as_ptr_range();
    if src.start < dst.end && dst.start < src.end {
        return None;
    }
    state(c, m)
}

pub(super) fn stage(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    let gx = stable_state(c, m, sp, 16)?;
    let flag = gx.wrapping_add(2);
    let alpha = word(m, top.wrapping_add(12))?;
    let chained = byte(m, top.wrapping_add(11))?;
    m.ram(flag, 2)?;
    let reg = c.gpr[3].wrapping_add(16);
    let command = (reg << 24)
        | (c.gpr[4] & 3)
        | ((c.gpr[5] & 3) << 2)
        | ((c.gpr[6] & 7) << 4)
        | ((alpha & 3) << 7)
        | ((c.gpr[7] & 15) << 9)
        | ((c.gpr[8] & 7) << 13)
        | ((c.gpr[9] & 7) << 16)
        | ((chained & 1) << 19)
        | ((c.gpr[10] & 1) << 20);
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    bp(m, command);
    m.write_u16(flag, 0).unwrap();
    c.gpr[31] = word(m, sp + 12).unwrap();
    c.gpr[12] = command;
    c.gpr[4] = reg;
    c.gpr[11] = DEVICE;
    c.gpr[0] = 0;
    c.gpr[5] = chained;
    c.gpr[3] = gx;
    Some(c.lr & !3)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(64);
    store(m, sp, c.gpr[1])?;
    let index = c.gpr[3].wrapping_sub(1);
    c.gpr[6] = index;
    c.gpr[1] = sp;
    branch(c, index.cmp(&2), index <= 2, 0x801c_7e3c, 16)
}

struct Matrix {
    columns: [[f64; 2]; 3],
}

impl Matrix {
    fn scaled(m: &Mem, src: u32, factor: f64) -> Option<Self> {
        m.ram(src, 24)?;
        let component = |off| product(factor, single(word(m, src + off).unwrap())[0]);
        Some(Self {
            columns: std::array::from_fn(|i| {
                let offset = i as u32 * 4;
                [component(offset), component(offset + 12)]
            }),
        })
    }
}

fn packed(x: u32, y: u32) -> u32 {
    (x & 0x7ff) | ((y & 0x7ff) << 11)
}

pub(super) fn convert(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let factor = constant(c, m, 0x4e50)?;
    let matrix = Matrix::scaled(m, c.gpr[4], factor[0])?;
    let sp = c.gpr[1];
    m.ram(sp, 32)?;
    c.fpr[6] = factor;
    for (i, &v) in matrix.columns.iter().flatten().enumerate() {
        let reg = 5 - i;
        // The first two conversions write only the low lane. Subsequent
        // products were computed directly in the destination pair.
        if reg <= 3 {
            c.fpr[reg] = [v; 2];
        }
        if reg != 0 {
            c.fpr[reg][0] = f64::from_bits(fp::to_int_bits(v, 1));
        }
    }
    for i in 0..3 {
        m.write_u64(sp + 8 + 8 * i, c.fpr[5 - i as usize][0].to_bits())
            .unwrap();
    }
    let x = word(m, sp + 12).unwrap();
    let y = word(m, sp + 20).unwrap();
    c.gpr[0] = y;
    c.gpr[10] = c.gpr[6].wrapping_mul(3);
    c.gpr[9] = c.gpr[5].wrapping_add(17);
    c.gpr[7] = DEVICE;
    c.gpr[8] = 97;
    c.gpr[5] = packed(x, y);
    c.gpr[4] = c.gpr[10].wrapping_add(6);
    Some(c.pc + 128)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let dst = port(m, c.gpr[7])?;
    let gx = stable_state(c, m, sp, 56)?;
    if dst != FIFO {
        stable_state(c, m, dst, 4)?;
    }
    let marker = gx.wrapping_add(2);
    m.ram(marker, 2)?;
    let cmd = c.gpr[8] as u8;
    let exp = c.gpr[9];
    let reg = c.gpr[10];
    let first = tag((c.gpr[5] & 0x3f_ffff) | ((exp & 3) << 22), c.gpr[4]);
    m.write_u64(sp + 32, c.fpr[2][0].to_bits()).unwrap();
    m.write_u8(dst, cmd).unwrap();
    let x = word(m, sp + 28).unwrap();
    m.write_u32(dst, first).unwrap();
    let y = word(m, sp + 36).unwrap();
    m.write_u64(sp + 40, c.fpr[1][0].to_bits()).unwrap();
    let last = fp::to_int_bits(c.fpr[0][0], 1);
    m.write_u64(sp + 48, last).unwrap();
    let u = word(m, sp + 44).unwrap();
    m.write_u8(dst, cmd).unwrap();
    let v = word(m, sp + 52).unwrap();
    let second = tag(packed(x, y) | (((exp >> 2) & 3) << 22), reg.wrapping_add(7));
    let third = tag(packed(u, v) | (((exp >> 4) & 3) << 22), reg.wrapping_add(8));
    m.write_u32(dst, second).unwrap();
    send(m, dst, cmd.into(), third);
    m.write_u16(marker, 0).unwrap();
    c.fpr[0][0] = f64::from_bits(last);
    c.gpr[5] = third;
    c.gpr[3] = gx;
    c.gpr[6] = second;
    c.gpr[0] = 0;
    c.gpr[4] = reg.wrapping_add(8);
    c.gpr[1] = sp.wrapping_add(64);
    Some(c.pc + 128)
}

pub(super) fn scale<const INDEX: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(0x178 + 4 * (INDEX / 2));
    let reg = 37 + INDEX / 2;
    let offset = (INDEX & 1) * 8;
    let fields = (c.gpr[4] & 15) | ((c.gpr[5] & 15) << 4);
    let next = tag(
        (word(m, addr)? & !(255 << offset)) | (fields << offset),
        reg,
    );
    let reloaded = if INDEX == 3 {
        let base = after_store(m, slot(c), addr, next)?;
        m.ram(base.wrapping_add(2), 2)?;
        base
    } else {
        DEVICE
    };
    m.write_u32(addr, next).unwrap();
    bp(m, next);
    c.gpr[8] = gx;
    c.gpr[6] = reg;
    c.gpr[3] = reloaded;
    c.gpr[7] = next;
    if INDEX == 3 {
        m.write_u16(reloaded.wrapping_add(2), 0).unwrap();
        c.gpr[0] = 0;
        Some(c.lr & !3)
    } else {
        c.gpr[0] = next;
        Some(0x801c_8030)
    }
}

pub(super) fn finish_scale(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = gx.wrapping_add(2);
    m.ram(marker, 2)?;
    m.write_u16(marker, 0).unwrap();
    c.gpr[3] = gx;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(0x254);
    let flags = gx.wrapping_add(DIRTY);
    let next = (word(m, addr)? & !0x70000) | ((c.gpr[3] & 7) << 16);
    let pending = word(m, flags)? | 6;
    m.write_u32(addr, next).unwrap();
    m.write_u32(flags, pending).unwrap();
    c.gpr[4] = gx;
    c.gpr[0] = pending;
    Some(c.lr & !3)
}

pub(super) fn direct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    m.write_u32(c.gpr[1] + 8, 0).unwrap();
    m.write_u32(c.gpr[1] + 12, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4..11].fill(0);
    call(c, 0x801c_7d90, c.pc + 56)
}
