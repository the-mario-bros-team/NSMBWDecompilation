//! Display mode defaults, stack-backed arguments and initial channel state.
use super::*;

const BIAS: u32 = 0x4330_0000;
fn constant(c: &Cpu, offset: u32) -> u32 {
    c.gpr[2].wrapping_sub(offset)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let temp = c.gpr[1].wrapping_add(112);
    let colors = constant(c, 0x4eec);
    m.ram(temp, 12)?;
    m.ram(colors, 8)?;
    m.write_u32(temp, BIAS).unwrap();
    c.gpr[31] = word(m, colors).unwrap();
    m.write_u32(temp + 8, BIAS).unwrap();
    c.gpr[29] = word(m, colors + 4).unwrap();
    c.gpr[0] = BIAS;
    c.gpr[28] = 0x8034_0be0;
    c.gpr[30] = 0;
    call(c, 0x801b_e010, c.pc + 36)
}

pub(super) fn mode<const VALUE: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}

pub(super) fn standard(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = 0x8034_10a8;
    Some(0x801c_2358)
}

pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(28);
    store(m, slot, c.gpr[31])?;
    invoke(c, 0x801c_5ec0, &[slot, 0xff_ffff], 20)
}

pub(super) fn coordinate<const N: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    args(c, 0x801c_47d0, &[N, 1, N + 4, 60, 0, 125])
}

pub(super) fn array<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = word(m, constant(c, 0x4ef8))?;
    if FIRST {
        c.gpr[31] = 9;
    }
    invoke(
        c,
        0x801c_4780,
        &[c.gpr[31], gx, 0],
        if FIRST { 20 } else { 16 },
    )
}

pub(super) fn next<const LIMIT: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[31].wrapping_add(1);
    c.gpr[31] = i;
    // The attribute loop compares against the inclusive last attribute.
    let last = if LIMIT == 25 { 24 } else { LIMIT };
    branch(c, i.cmp(&last), i < LIMIT, TARGET, 12)
}

pub(super) fn format<const FIRST: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if FIRST {
        c.gpr[31] = 0;
    }
    invoke(
        c,
        0x801c_4250,
        &[c.gpr[31], c.gpr[28].wrapping_add(128)],
        if FIRST { 16 } else { 12 },
    )
}

pub(super) fn indirect<const N: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    args(c, 0x801c_5820, &[N, 0, 0])
}

pub(super) fn identity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(64);
    let off = word(m, constant(c, 0x4ef0))?;
    let diagonal = word(m, constant(c, 0x4ee4))?;
    m.ram(addr, 48)?;
    let mut matrix = [off; 12];
    for i in [0, 5, 10] {
        matrix[i] = diagonal;
    }
    for (i, value) in matrix.into_iter().enumerate() {
        m.write_u32(addr + i as u32 * 4, value).unwrap();
    }
    c.fpr[0] = single(off);
    c.fpr[1] = single(diagonal);
    invoke(c, 0x801c_9940, &[addr, 0], 68)
}

struct Dimensions {
    width: u32,
    height: u32,
}
impl Dimensions {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        let base = c.gpr[27];
        Some(Self {
            width: half(m, base.wrapping_add(4))?.into(),
            height: half(m, base.wrapping_add(6))?.into(),
        })
    }
}

fn double(m: &Mem, addr: u32) -> Option<f64> {
    Some(f64::from_be_bytes(m.ram(addr, 8)?.try_into().ok()?))
}

pub(super) fn viewport(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let width = u32::from(half(m, c.gpr[27].wrapping_add(4))?);
    let lines = u32::from(half(m, c.gpr[27].wrapping_add(8))?);
    let temp = c.gpr[1].wrapping_add(112);
    let off = constant(c, 0x4ef0);
    let diagonal = constant(c, 0x4ee4);
    let bias = constant(c, 0x4ed8);
    m.ram(temp, 16)?;
    m.ram(off, 4)?;
    m.ram(diagonal, 4)?;
    m.ram(bias, 8)?;
    // The mode and the conversion slots may share a RAM mirror.
    m.write_u32(temp + 4, width).unwrap();
    let origin = single(word(m, off).unwrap());
    m.write_u32(temp + 12, lines).unwrap();
    let adjustment = double(m, bias).unwrap();
    let x = double(m, temp).unwrap();
    let y = double(m, temp + 8).unwrap();
    c.gpr[3] = width;
    c.gpr[0] = lines;
    c.fpr[1] = origin;
    c.fpr[2][0] = origin[0];
    c.fpr[5][0] = origin[0];
    c.fpr[3] = [fp::round_single(x - adjustment); 2];
    c.fpr[4] = [fp::round_single(y - adjustment); 2];
    c.fpr[0][0] = y;
    c.fpr[6] = single(word(m, diagonal).unwrap());
    call(c, 0x801c_9c10, c.pc + 56)
}

pub(super) fn rect<const TARGET: u32, const ORIGIN: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = Dimensions::read(c, m)?;
    if ORIGIN {
        args(c, TARGET, &[0, 0, size.width, size.height])
    } else {
        args(c, TARGET, &[size.width, size.height])
    }
}

pub(super) fn color<const CHANNEL: u32, const OFFSET: u32, const AMBIENT: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(OFFSET);
    store(m, slot, c.gpr[if AMBIENT { 30 } else { 29 }])?;
    invoke(
        c,
        if AMBIENT { 0x801c_6900 } else { 0x801c_69e0 },
        &[CHANNEL, slot],
        16,
    )
}

pub(super) fn image(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    args(
        c,
        0x801c_6d90,
        &[
            c.gpr[1].wrapping_add(32),
            c.gpr[28].wrapping_add(96),
            4,
            4,
            3,
            0,
            0,
            0,
        ],
    )
}

pub(super) fn texture<const N: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    args(c, 0x801c_74c0, &[c.gpr[1].wrapping_add(32), N])
}

pub(super) fn order<const N: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let values = if N < 8 {
        [N, N, N, 4]
    } else {
        [N, 255, 255, 255]
    };
    args(c, 0x801c_8790, &values)
}

pub(super) fn index<const TARGET: u32, const FIRST: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if FIRST {
        c.gpr[31] = 0;
    }
    let extra = if FIRST { 4 } else { 0 };
    c.gpr[3] = c.gpr[31];
    if TARGET == 0x801c_8560 {
        c.gpr[4] = 6;
        call(c, TARGET, c.pc + 12 + extra)
    } else {
        call(c, TARGET, c.pc + 8 + extra)
    }
}

pub(super) fn indirect_order<const N: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    args(c, 0x801c_7f40, &[N, 0, 0])
}

pub(super) fn fog(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(8);
    let first = word(m, constant(c, 0x4ee4))?;
    let off = constant(c, 0x4ef0);
    let third = constant(c, 0x4ee0);
    m.ram(off, 4)?;
    m.ram(third, 4)?;
    store(m, slot, c.gpr[30])?;
    c.fpr[2] = single(first);
    c.fpr[4][0] = c.fpr[2][0];
    c.fpr[1] = single(word(m, off).unwrap());
    c.fpr[3] = single(word(m, third).unwrap());
    invoke(c, 0x801c_8920, &[0, slot], 32)
}

pub(super) fn lines(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let twice = u32::from(half(m, c.gpr[27].wrapping_add(8))?) * 2;
    let height = u32::from(half(m, c.gpr[27].wrapping_add(16))?);
    c.gpr[0] = twice;
    c.gpr[3] = height;
    branch(c, height.cmp(&twice), height != twice, 0x801c_2a74, 20)
}

pub(super) fn field(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, c.gpr[27].wrapping_add(24))?;
    args(c, 0x801c_9030, &[flag, 0])
}

pub(super) fn scale(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let lines = u32::from(half(m, c.gpr[27].wrapping_add(8))?);
    let height = u32::from(half(m, c.gpr[27].wrapping_add(6))?);
    let temp = c.gpr[1].wrapping_add(112);
    let bias = constant(c, 0x4ed8);
    m.ram(temp, 16)?;
    m.ram(bias, 8)?;
    m.write_u32(temp + 4, lines).unwrap();
    let adjustment = double(m, bias).unwrap();
    m.write_u32(temp + 12, height).unwrap();
    let numerator = fp::round_single(double(m, temp).unwrap() - adjustment);
    let denominator = fp::round_single(double(m, temp + 8).unwrap() - adjustment);
    c.gpr[3] = lines;
    c.gpr[0] = height;
    c.fpr[2][0] = adjustment;
    c.fpr[1] = [fp::round_single(numerator / denominator); 2];
    c.fpr[0] = [denominator; 2];
    call(c, 0x801c_5df0, c.pc + 44)
}

pub(super) fn filter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = c.gpr[27];
    let enabled = byte(m, mode.wrapping_add(25))?;
    args(
        c,
        0x801c_5f40,
        &[enabled, mode.wrapping_add(26), 1, mode.wrapping_add(50)],
    )
}
