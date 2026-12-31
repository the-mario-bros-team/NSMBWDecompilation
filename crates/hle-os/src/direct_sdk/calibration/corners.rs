//! Four sensor corners. The first iteration reaches the block limit
//! between the two double loads. Later iterations stop before reloading X.
use super::angles::{add, available, double, mul, put, single};
use super::{compare, signed, Cpu, Mem};
use guest_cpu::fp::round_single as round;

struct Corner {
    x: u32,
    y: u32,
    dx: u32,
    dy: u32,
}

impl Corner {
    fn measure(
        m: &mut Mem,
        control: u32,
        expected_x: u32,
        expected_y: u32,
        scratch: u32,
    ) -> Option<Self> {
        let ref_x = signed(m, expected_x)?;
        let x = signed(m, control.wrapping_add(0x854))?;
        let y = signed(m, control.wrapping_add(0x856))?;
        m.ram(expected_y, 2)?;
        m.ram(scratch, 16)?;
        m.write_u32(scratch + 4, x ^ 0x8000_0000).unwrap();
        let ref_y = signed(m, expected_y).unwrap();
        m.write_u32(scratch + 12, y ^ 0x8000_0000).unwrap();
        Some(Self {
            x,
            y,
            dx: x.wrapping_sub(ref_x) ^ 0x8000_0000,
            dy: y.wrapping_sub(ref_y) ^ 0x8000_0000,
        })
    }
}

pub(super) fn measure<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let index = if FIRST { 0 } else { c.gpr[15] & 255 };
    let scratch = sp.wrapping_add(0x78);
    let control = c.gpr[28].wrapping_add(8 * index);
    let (x, y) = if FIRST {
        (sp.wrapping_add(16), sp.wrapping_add(8))
    } else {
        (c.gpr[17], c.gpr[16])
    };
    let (seed, bias) = if FIRST {
        (
            single(m, c.gpr[2].wrapping_sub(0x4d88))?,
            double(m, c.gpr[2].wrapping_sub(0x4d50))?,
        )
    } else {
        m.ram(c.gpr[21].wrapping_add(4 * index), 4)?;
        m.ram(c.gpr[20].wrapping_add(4 * index), 4)?;
        (0.0, c.fpr[29][0])
    };
    let point = Corner::measure(
        m,
        control,
        x.wrapping_add(2 * index),
        y.wrapping_add(2 * index),
        scratch,
    )?;
    if FIRST {
        c.gpr[21] = sp.wrapping_add(0x48);
        c.gpr[20] = sp.wrapping_add(0x38);
        c.gpr[17] = x;
        c.gpr[16] = y;
        c.gpr[15] = 0;
        c.fpr[31] = [seed; 2];
        c.fpr[30][0] = seed;
        c.fpr[29][0] = bias;
    }
    c.gpr[0] = point.dy;
    c.gpr[3] = c.gpr[31].wrapping_add(0x11c);
    c.gpr[4] = point.dx;
    c.gpr[5] = point.y ^ 0x8000_0000;
    c.gpr[6] = 4 * index;
    c.gpr[7] = point.x;
    c.gpr[8] = 2 * index;
    c.gpr[9] = point.y;
    let measured_x = double(m, scratch).unwrap();
    let measured_y = double(m, scratch + 8).unwrap();
    c.fpr[3] = [round(measured_x - bias); 2];
    c.fpr[2] = [round(measured_y - bias); 2];
    m.write_u32(scratch + 4, point.dx).unwrap();
    m.write_u32(scratch + 12, point.dy).unwrap();
    c.fpr[1][0] = double(m, scratch).unwrap();
    c.fpr[0][0] = measured_y;
    if !FIRST {
        accumulate(c, m, scratch + 8);
    }
    Some(c.pc + 128)
}

fn accumulate(c: &mut Cpu, m: &mut Mem, y_addr: u32) {
    let bias = c.fpr[29][0];
    let dx = round(c.fpr[1][0] - bias);
    let dy = round(double(m, y_addr).unwrap() - bias);
    put(m, c.gpr[21].wrapping_add(c.gpr[6]), c.fpr[3][0]);
    put(m, c.gpr[20].wrapping_add(c.gpr[6]), c.fpr[2][0]);
    c.fpr[0] = [dy; 2];
    c.fpr[1] = [dx; 2];
    c.fpr[2] = [round(c.fpr[2][0]); 2];
    c.fpr[30] = [add(c.fpr[30][0], dx); 2];
    c.fpr[31] = [add(c.fpr[31][0], dy); 2];
}

pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let y_addr = c.gpr[1].wrapping_add(0x80);
    m.ram(y_addr, 8)?;
    m.ram(c.gpr[21].wrapping_add(c.gpr[6]), 4)?;
    m.ram(c.gpr[20].wrapping_add(c.gpr[6]), 4)?;
    accumulate(c, m, y_addr);
    reload(c, m)
}

pub(super) fn reload(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[1] = [single(m, c.gpr[21].wrapping_add(c.gpr[6]))?; 2];
    c.cr |= 1 << 25;
    Some(0x801e_5b1c)
}

pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[15].wrapping_add(1);
    c.gpr[15] = index;
    compare(c, index.cmp(&4));
    Some(if index < 4 { 0x801e_5a94 } else { c.pc + 12 })
}

pub(super) fn center(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let slot = c.gpr[16];
    let x = c.gpr[30].wrapping_add(32);
    let y = c.gpr[30].wrapping_add(48);
    let cx = x.wrapping_add(slot);
    let cy = y.wrapping_add(slot);
    let work = c.gpr[1].wrapping_add(0x38);
    let offset_y = c.gpr[15].wrapping_add(slot);
    let seed = single(m, c.gpr[2].wrapping_sub(0x4d88))?;
    m.ram(cx, 4)?;
    m.ram(cy, 4)?;
    m.ram(work, 32)?;
    m.ram(offset_y, 4)?;
    let x0 = single(m, work + 16).unwrap();
    let dx = single(m, c.gpr[17].wrapping_add(slot))?;
    put(m, cy, seed);
    let y0 = single(m, work).unwrap();
    put(m, cx, seed);
    let dy = single(m, offset_y).unwrap();
    let x1 = single(m, work + 20).unwrap();
    let y1 = single(m, work + 4).unwrap();
    let start_y = single(m, cy).unwrap();
    let x2 = single(m, work + 24).unwrap();
    let shifted_x = add(x0, dx);
    let shifted_y = add(y0, dy);
    put(m, cx, add(round(seed), shifted_x));
    let start_x = single(m, cx).unwrap();
    let first_y = add(start_y, shifted_y);
    put(m, cy, first_y);
    let y2 = single(m, work + 8).unwrap();
    let x3 = single(m, work + 28).unwrap();
    c.gpr[20] = y;
    c.gpr[21] = x;
    c.gpr[3] = c.gpr[31].wrapping_add(0x1a4);
    c.fpr[0] = [shifted_y; 2];
    c.fpr[1] = [x3; 2];
    c.fpr[2] = [y2; 2];
    c.fpr[9] = [add(y1, dy); 2];
    c.fpr[10] = [add(x1, dx); 2];
    c.fpr[3] = [add(round(first_y), c.fpr[9][0]); 2];
    c.fpr[4] = [add(start_x, c.fpr[10][0]); 2];
    c.fpr[5] = [add(x3, dx); 2];
    c.fpr[7] = [add(y2, dy); 2];
    c.fpr[8] = [add(x2, dx); 2];
    c.fpr[11] = [dy; 2];
    c.fpr[12] = [shifted_x; 2];
    Some(c.pc + 128)
}

pub(super) fn scale(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let x = c.gpr[21].wrapping_add(c.gpr[16]);
    let y = c.gpr[20].wrapping_add(c.gpr[16]);
    let work = c.gpr[1].wrapping_add(0x38);
    let constant = c.gpr[2].wrapping_sub(0x4d84);
    m.ram(x, 4)?;
    m.ram(y, 4)?;
    m.ram(work, 32)?;
    m.ram(constant, 4)?;
    let f = &mut c.fpr;
    put(m, x, f[4][0]);
    let x1 = single(m, x).unwrap();
    put(m, y, f[3][0]);
    let y3 = single(m, work + 12).unwrap();
    let factor = single(m, constant).unwrap();
    put(m, x, add(x1, f[8][0]));
    let x2 = single(m, x).unwrap();
    f[6] = [add(round(f[3][0]), f[7][0]); 2];
    put(m, y, f[6][0]);
    put(m, work + 16, f[12][0]);
    put(m, x, add(x2, f[5][0]));
    let x3 = single(m, x).unwrap();
    f[4] = [add(y3, f[11][0]); 2];
    let total = add(round(f[6][0]), f[4][0]);
    put(m, y, total);
    put(m, work, f[0][0]);
    f[3] = [mul(x3, factor); 2];
    put(m, x, f[3][0]);
    put(m, work + 20, f[10][0]);
    f[1] = [single(m, x).unwrap(); 2];
    for (off, i) in [(4, 9), (24, 8), (8, 7), (28, 5), (12, 4)] {
        put(m, work + off, f[i][0]);
    }
    f[2] = [mul(round(total), factor); 2];
    put(m, y, f[2][0]);
    Some(c.pc + 128)
}
