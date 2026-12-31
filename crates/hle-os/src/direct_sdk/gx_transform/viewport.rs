//! Viewport coefficients, scissor bounds and matrix index registers.
use super::*;

struct Viewport {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    near: f64,
    far: f64,
    offset: f64,
    scale: f64,
}
impl Viewport {
    fn read(m: &Mem, gx: u32) -> Option<Self> {
        let addr = gx.wrapping_add(0x544);
        m.ram(addr, 32)?;
        let field = |off| single(word(m, addr + off).unwrap());
        Some(Self {
            left: field(0),
            top: field(4),
            width: field(8),
            height: field(12),
            near: field(16),
            far: field(20),
            offset: field(24),
            scale: field(28),
        })
    }
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let gx = state(c, m)?;
    let v = Viewport::read(m, gx)?;
    let half = single(word(m, c.gpr[2].wrapping_sub(0x4dd0))?);
    let bias = single(word(m, c.gpr[2].wrapping_sub(0x4dcc))?);
    let x = product(v.width, half);
    let y = product(v.height, half);
    let near = product(v.near, v.scale);
    let far = product(v.far, v.scale);
    let rs = fp::round_single;
    c.fpr[0] = [rs(far + v.offset); 2];
    c.fpr[1] = [rs(bias + rs(v.top + y)); 2];
    c.fpr[2] = [bias; 2];
    c.fpr[3] = [rs(bias + rs(v.left + x)); 2];
    c.fpr[4] = [rs(far - near); 2];
    c.fpr[5] = [y; 2];
    c.fpr[6] = [v.left; 2];
    c.fpr[7] = [product(-v.height, half); 2];
    c.fpr[8] = [x; 2];
    c.fpr[9] = [near; 2];
    c.fpr[10] = [far; 2];
    c.gpr[6] = gx;
    c.gpr[3] = 0x5_0000;
    c.gpr[4] = DEVICE;
    c.gpr[5] = 16;
    c.gpr[0] = 0x5_101a;
    xf(m, c.gpr[0]);
    for i in [8, 7, 4] {
        emit(m, FIFO, c.fpr[i][0]);
    }
    Some(c.pc + 128)
}
pub(super) fn end(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let dst = port(m, c.gpr[4], 4)?;
    for i in [3, 1, 0] {
        emit(m, dst, c.fpr[i][0]);
    }
    Some(c.lr & !3)
}
pub(super) fn set(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(0x544);
    let dirty = gx.wrapping_add(DIRTY);
    m.ram(addr, 24)?;
    m.ram(dirty, 4)?;
    for i in 0..6 {
        emit(m, addr + 4 * i, c.fpr[1 + i as usize][0]);
    }
    c.gpr[3] = gx;
    c.gpr[0] = mark(m, dirty, 1 << 28);
    Some(c.lr & !3)
}
struct Scissor {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}
impl Scissor {
    fn pack(old: u32, x: u32, y: u32) -> u32 {
        (old & !0x007f_f7ff) | ((x & 2047) << 12) | (y & 2047)
    }
}
pub(super) fn scissor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    m.ram(gx, 0x150)?;
    let left = c.gpr[3].wrapping_add(342);
    let top = c.gpr[4].wrapping_add(342);
    let rect = Scissor {
        left,
        top,
        right: left.wrapping_add(c.gpr[5]),
        bottom: top.wrapping_add(c.gpr[6]),
    };
    let a = Scissor::pack(word(m, gx + 0x148)?, rect.left, rect.top);
    let b = Scissor::pack(
        word(m, gx + 0x14c)?,
        rect.right.wrapping_sub(1),
        rect.bottom.wrapping_sub(1),
    );
    m.write_u32(gx + 0x148, a).unwrap();
    m.write_u32(gx + 0x14c, b).unwrap();
    bp(m, a);
    bp(m, b);
    m.write_u16(gx + 2, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3..10].copy_from_slice(&[b, 97, b, rect.bottom, DEVICE, gx, rect.left]);
    Some(c.lr & !3)
}
pub(super) fn offset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flag = gx.wrapping_add(2);
    m.ram(flag, 2)?;
    let x = (c.gpr[3].wrapping_add(342) >> 1) & 1023;
    let y = (c.gpr[4].wrapping_add(342) >> 1) & 1023;
    let value = 0x5900_0000 | x | (y << 10);
    bp(m, value);
    m.write_u16(flag, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = gx;
    c.gpr[4] = 89;
    c.gpr[5] = DEVICE;
    c.gpr[6] = value;
    Some(c.lr & !3)
}
pub(super) fn clip(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flag = gx.wrapping_add(2);
    m.ram(flag, 2)?;
    xf(m, 0x1005);
    m.write_u32(FIFO, c.gpr[3]).unwrap();
    m.write_u16(flag, 1).unwrap();
    c.gpr[6] = DEVICE;
    c.gpr[0] = 1;
    c.gpr[5] = 0x1005;
    c.gpr[4] = gx;
    Some(c.lr & !3)
}
pub(super) fn bank(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let attr = c.gpr[3] as i32;
    branch(c, attr.cmp(&5), attr >= 5, 0x801c_9dd4, 8)
}
pub(super) fn index<const HIGH: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let id = if HIGH { 64 } else { 48 };
    let reg = if HIGH { 0x1019 } else { 0x1018 };
    let value = word(m, gx.wrapping_add(if HIGH { 132 } else { 128 }))?;
    if HIGH {
        m.ram(gx.wrapping_add(2), 2)?;
    }
    m.write_u8(FIFO, 8).unwrap();
    m.write_u8(FIFO, id).unwrap();
    m.write_u32(FIFO, value).unwrap();
    xf(m, reg);
    m.write_u32(FIFO, value).unwrap();
    c.gpr[0] = value;
    c.gpr[6] = gx;
    c.gpr[5] = DEVICE;
    c.gpr[4] = value;
    c.gpr[3] = 16;
    if HIGH {
        marker(c, m)
    } else {
        Some(0x801c_9e0c)
    }
}
pub(super) fn marker(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[6].wrapping_add(2);
    m.ram(addr, 2)?;
    m.write_u16(addr, 1).unwrap();
    c.gpr[0] = 1;
    Some(c.lr & !3)
}
