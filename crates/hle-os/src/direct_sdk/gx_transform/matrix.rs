//! Projection, position, normal and texture matrix uploads.
use super::*;

const PROJECTION: u32 = 0x528;

struct Matrix<const N: usize> {
    pairs: [[f64; 2]; N],
}
impl<const N: usize> Matrix<N> {
    fn read(m: &Mem, src: u32) -> Self {
        Self {
            pairs: std::array::from_fn(|i| {
                let addr = src + i as u32 * 8;
                [
                    single(word(m, addr).unwrap()),
                    single(word(m, addr + 4).unwrap()),
                ]
            }),
        }
    }
    fn write(self, c: &mut Cpu, m: &mut Mem, dst: u32, stream: bool) {
        for (i, pair) in self.pairs.into_iter().enumerate() {
            c.fpr[N - 1 - i] = pair;
            let addr = if stream { dst } else { dst + i as u32 * 8 };
            emit(m, addr, pair[0]);
            emit(m, addr + 4, pair[1]);
        }
    }
}
pub(super) fn send_projection(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(PROJECTION);
    m.ram(addr, 28)?;
    let data = Matrix::<3>::read(m, addr + 4);
    let mode = word(m, addr)?;
    xf(m, 0x0006_1020);
    data.write(c, m, FIFO, true);
    m.write_u32(FIFO, mode).unwrap();
    c.gpr[4] = DEVICE;
    c.gpr[0] = mode;
    c.gpr[3] = gx;
    c.gpr[5] = FIFO;
    Some(c.lr & !3)
}
pub(super) fn projection(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(PROJECTION);
    let src = c.gpr[3];
    let mode = c.gpr[4];
    m.ram(addr, 28)?;
    m.ram(src, 48)?;
    // The mode write can overlap the input matrix. Preserve the one-value
    // lookahead at each store rather than taking an early snapshot.
    let at = |m: &Mem, off| single(word(m, src + off).unwrap());
    let x = at(m, 0);
    m.write_u32(addr, mode).unwrap();
    let y = at(m, 20);
    emit(m, addr + 4, x);
    let z = at(m, 40);
    emit(m, addr + 12, y);
    let w = at(m, 44);
    emit(m, addr + 20, z);
    emit(m, addr + 24, w);
    c.gpr[5] = gx;
    c.fpr[1] = [z; 2];
    c.fpr[0] = [w; 2];
    branch(c, (mode as i32).cmp(&1), mode != 1, 0x801c_9884, 48)
}
pub(super) fn orthographic(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let src = c.gpr[3];
    let addr = c.gpr[5].wrapping_add(0x530);
    m.ram(src, 32)?;
    m.ram(addr, 12)?;
    let x = single(word(m, src + 12)?);
    emit(m, addr, x);
    let y = single(word(m, src + 28).unwrap());
    emit(m, addr + 8, y);
    c.fpr[0] = [y; 2];
    Some(0x801c_9894)
}
pub(super) fn dirty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[5].wrapping_add(DIRTY);
    m.ram(addr, 4)?;
    c.gpr[0] = mark(m, addr, 1 << 27);
    Some(c.lr & !3)
}
pub(super) fn vector_type(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let zero = single(word(m, c.gpr[2].wrapping_sub(0x4dd8))?);
    let mode = single(word(m, c.gpr[3])?);
    let code = fp::compare(zero, mode);
    c.fpr[1] = [zero; 2];
    c.fpr[0] = [mode; 2];
    c.cr = (c.cr & 0x0fff_ffff) | (code << 28);
    c.fpscr = (c.fpscr & !0xf000) | (code << 12);
    Some(if code != 2 { 0x801c_98c8 } else { 0x801c_98c0 })
}
pub(super) fn vector(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(PROJECTION);
    let src = c.gpr[3].wrapping_add(4);
    let dirty = gx.wrapping_add(DIRTY);
    m.ram(src, 24)?;
    m.ram(addr, 28)?;
    m.ram(dirty, 4)?;
    m.write_u32(addr, 1).unwrap();
    Matrix::<3>::read(m, src).write(c, m, addr + 4, false);
    c.gpr[4] = gx;
    c.gpr[0] = mark(m, dirty, 1 << 27);
    Some(c.lr & !3)
}

pub(super) fn upload<const NORMAL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let src = c.gpr[3];
    let index = c.gpr[4];
    m.ram(src, if NORMAL { 44 } else { 48 })?;
    let header = if NORMAL {
        index.wrapping_mul(3).wrapping_add(0x400) | 0x8_0000
    } else {
        (index << 2) | 0xb_0000
    };
    xf(m, header);
    if NORMAL {
        // Each normal row skips the translation component. The final scalar
        // is duplicated in the register, but has only one FIFO transaction.
        for i in 0..3 {
            let addr = src + 16 * i;
            let row = Matrix::<1>::read(m, addr).pairs[0];
            let z = single(word(m, addr + 8).unwrap());
            c.fpr[5 - 2 * i as usize] = row;
            c.fpr[4 - 2 * i as usize] = [z; 2];
            emit(m, FIFO, row[0]);
            emit(m, FIFO + 4, row[1]);
            emit(m, FIFO, z);
        }
    } else {
        Matrix::<6>::read(m, src).write(c, m, FIFO, true);
    }
    c.gpr[0] = header;
    c.gpr[5] = DEVICE;
    c.gpr[4] = FIFO;
    Some(c.lr & !3)
}
pub(super) fn current(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(128);
    let dirty = gx.wrapping_add(DIRTY);
    let value = (word(m, addr)? & !63) | (c.gpr[3] & 63);
    m.ram(dirty, 4)?;
    m.write_u32(addr, value).unwrap();
    c.gpr[4] = gx;
    c.gpr[0] = mark(m, dirty, 1 << 26);
    Some(c.lr & !3)
}
pub(super) fn bank(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[4];
    branch(c, id.cmp(&64), id < 64, 0x801c_9a98, 8)
}
pub(super) fn post(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[4].wrapping_sub(64);
    c.gpr[4] = c.gpr[0] << 2;
    c.gpr[7] = c.gpr[4].wrapping_add(0x500);
    Some(0x801c_9a9c)
}
pub(super) fn shape<const BASE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if BASE {
        c.gpr[7] = c.gpr[4] << 2;
    }
    let mode = c.gpr[5] as i32;
    branch(
        c,
        mode.cmp(&1),
        mode != 1,
        0x801c_9aac,
        if BASE { 12 } else { 8 },
    )
}
pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = c.gpr[5] as i32;
    c.gpr[6] = 11;
    c.gpr[4] = DEVICE;
    c.gpr[0] = c.gpr[7] | 0xb_0000;
    xf(m, c.gpr[0]);
    branch(c, mode.cmp(&0), mode != 0, 0x801c_9b0c, 40)
}
pub(super) fn payload(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let dst = port(m, c.gpr[4], 8)?;
    m.ram(c.gpr[3], 48)?;
    Matrix::<6>::read(m, c.gpr[3]).write(c, m, dst, true);
    c.gpr[4] = dst;
    Some(c.lr & !3)
}
