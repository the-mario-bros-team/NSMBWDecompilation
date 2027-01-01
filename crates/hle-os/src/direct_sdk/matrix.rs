//! E1 affine transforms and orthographic projection.
use super::gx_transform::{available, double, emit, paired, single};
use super::wpad::call;
use super::{branch, word, Cpu, Mem, Native};
use guest_cpu::fp::{self, round_single as round};

#[cfg(test)]
mod tests;
mod vector;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_04d0, 11) => (0x9b5f_66fc_1d67_c960, identity),
        (0x801c_0500, 13) => (0x077d_9e23_e845_819b, copy),
        (0x801c_0970, 13) => (0x46cc_dba0_bd14_17b4, rotation),
        (0x801c_09a4, 3) => (0xf967_00e6_ee09_16b1, cosine),
        (0x801c_09b0, 5) => (0xe68f_0900_1631_aa17, trig),
        (0x801c_09c4, 10) => (0x5294_22d4_b41f_f90e, restore),
        (0x801c_09f0, 8) => (0x0c32_44cb_9d1d_43b6, axis),
        (0x801c_0a10, 2) => (0x0b24_e6ed_b239_c071, choose::<121, 0x801c_0a4c>),
        (0x801c_0a18, 2) => (0x9e84_af87_5a00_855c, choose::<122, 0x801c_0a78>),
        (0x801c_0a24, 10) => (0x948b_9619_64dd_b7c1, rotate_x),
        (0x801c_0a78, 10) => (0xc2dc_b187_d142_1ecf, rotate_z),
        (0x801c_0bd0, 13) => (0x24f8_7dde_f1a6_4b43, translate),
        (0x801c_0c10, 19) => (0xd83f_c18d_9d9b_47ee, apply),
        (0x801c_1160, 21) => (0xf0df_cd31_3eb3_bff9, vector::transform),
        (0x801c_1350, 32) => (0x3aeb_8f96_69c8_f180, orthographic),
        (0x801c_13d0, 6) => (0x1007_5c33_6e0d_1e9d, offsets),
        (0x801c_1470, 17) => (0x7dd1_039f_92b0_aed9, vector::normalize),
        (0x801c_14c0, 9) => (0xcf47_a8e9_d3bf_aa83, vector::magnitude),
        (0x801c_14e4, 8) => (0x494f_a446_77d8_d017, vector::length),
        (0x801c_1530, 15) => (0xbca3_7a34_3b54_f3a7, vector::cross),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

type Pair = [f64; 2];

// Keep the left NaN's sign and payload even if the host swaps operands.
fn product(a: f64, b: f64) -> f64 {
    round(if a.is_nan() { a } else { a * fp::force25(b) })
}
fn add(a: f64, b: f64) -> f64 {
    round(if a.is_nan() { a } else { a + b })
}

fn load(m: &Mem, addr: u32) -> Pair {
    [
        single(word(m, addr).unwrap()),
        single(word(m, addr + 4).unwrap()),
    ]
}
fn save(m: &mut Mem, addr: u32, value: Pair) {
    emit(m, addr, value[0]);
    emit(m, addr + 4, value[1]);
}

struct Basis {
    zero: f64,
    one: f64,
}
impl Basis {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        Some(Self {
            zero: single(word(m, c.gpr[2].wrapping_sub(0x4f4c))?),
            one: single(word(m, c.gpr[2].wrapping_sub(0x4f50))?),
        })
    }
}

fn identity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let b = Basis::read(c, m)?;
    let out = c.gpr[3];
    m.ram(out, 48)?;
    c.fpr[0] = [b.zero; 2];
    c.fpr[1] = [b.zero, b.one];
    c.fpr[2] = [b.one, b.zero];
    for (offset, index) in [(8, 0), (24, 0), (32, 0), (16, 1), (0, 2), (40, 2)] {
        save(m, out + offset, c.fpr[index]);
    }
    Some(c.lr & !3)
}

// PSMTXCopy transfers one pair at a time. A store can change a later
// source pair, even if the two addresses use different RAM mirrors.
fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let src = c.gpr[3];
    let dst = c.gpr[4];
    m.ram(src, 48)?;
    m.ram(dst, 48)?;
    for (i, pair) in c.fpr[..6].iter_mut().enumerate() {
        let offset = i as u32 * 8;
        *pair = load(m, src + offset);
        save(m, dst + offset, *pair);
    }
    Some(c.lr & !3)
}

// The frame holds the low lane in double precision and a single-precision
// copy of both lanes. Restore the double after reading the pair.
fn rotation(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(48);
    m.ram(sp, 56)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp + 52, c.lr).unwrap();
    for (off, i) in [(32, 31), (16, 30)] {
        m.write_u64(sp + off, c.fpr[i][0].to_bits()).unwrap();
        save(m, sp + off + 8, c.fpr[i]);
    }
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    m.write_u32(sp + 8, c.gpr[30]).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    c.fpr[30][0] = c.fpr[1][0];
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, 0x802e_84c4, c.pc + 52)
}
fn cosine(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[31] = [round(c.fpr[1][0]); 2];
    c.fpr[1][0] = c.fpr[30][0];
    call(c, 0x802e_7fbc, c.pc + 12)
}
fn trig(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[2] = [round(c.fpr[1][0]); 2];
    c.gpr[3] = c.gpr[30];
    c.fpr[1][0] = c.fpr[31][0];
    c.gpr[4] = c.gpr[31] as i8 as u32;
    call(c, 0x801c_09f0, c.pc + 20)
}
fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let sp = c.gpr[1];
    m.ram(sp, 56)?;
    c.gpr[0] = word(m, sp + 52).unwrap();
    for (off, i) in [(32, 31), (16, 30)] {
        let lanes = load(m, sp + off + 8);
        c.fpr[i] = [double(m, sp + off).unwrap(), lanes[1]];
    }
    c.gpr[31] = word(m, sp + 12).unwrap();
    c.gpr[30] = word(m, sp + 8).unwrap();
    c.lr = c.gpr[0];
    c.gpr[1] = sp + 48;
    Some(c.lr & !3)
}
fn axis(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let b = Basis::read(c, m)?;
    let axis = c.gpr[4] | 32;
    let sine = round(c.fpr[1][0]);
    c.gpr[0] = axis;
    c.fpr[5] = [sine; 2];
    c.fpr[4] = [round(c.fpr[2][0]); 2];
    c.fpr[0] = [b.zero; 2];
    c.fpr[2] = [-sine; 2];
    c.fpr[1] = [b.one; 2];
    branch(c, axis.cmp(&120), axis == 120, 0x801c_0a24, 32)
}
fn choose<const AXIS: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0];
    branch(c, v.cmp(&AXIS), v == AXIS, TARGET, 8)
}
fn rotate_x(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let out = c.gpr[3];
    m.ram(out, 48)?;
    emit(m, out, c.fpr[1][0]);
    for off in [4, 12, 28] {
        save(m, out + off, c.fpr[0]);
    }
    emit(m, out + 44, c.fpr[0][0]);
    c.fpr[3] = [c.fpr[5][0], c.fpr[4][0]];
    c.fpr[1] = [c.fpr[4][0], c.fpr[2][0]];
    save(m, out + 36, c.fpr[3]);
    save(m, out + 20, c.fpr[1]);
    Some(c.lr & !3)
}
fn rotate_z(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let out = c.gpr[3];
    m.ram(out, 48)?;
    c.fpr[3] = [c.fpr[5][0], c.fpr[4][0]];
    c.fpr[2] = [c.fpr[4][0], c.fpr[2][0]];
    c.fpr[1] = [c.fpr[1][0], c.fpr[0][0]];
    for (offset, index) in [(8, 0), (24, 0), (32, 0), (16, 3), (0, 2), (40, 1)] {
        save(m, out + offset, c.fpr[index]);
    }
    Some(c.lr & !3)
}
fn translate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let b = Basis::read(c, m)?;
    let out = c.gpr[3];
    m.ram(out, 48)?;
    c.fpr[0] = [b.zero; 2];
    c.fpr[4] = [b.one; 2];
    emit(m, out + 12, c.fpr[1][0]);
    emit(m, out + 28, c.fpr[2][0]);
    save(m, out + 4, c.fpr[0]);
    save(m, out + 32, c.fpr[0]);
    for (off, index) in [(16, 0), (20, 4), (24, 0), (40, 4), (44, 3), (0, 4)] {
        emit(m, out + off, c.fpr[index][0]);
    }
    Some(c.lr & !3)
}
fn apply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let src = c.gpr[3];
    let out = c.gpr[4];
    m.ram(src, 48)?;
    m.ram(out, 48)?;
    c.fpr[4] = load(m, src);
    for (i, reg) in [(1, 5), (2, 7), (3, 8)] {
        let pair = load(m, src + 8 + (i as u32 - 1) * 16);
        let delta = round(c.fpr[i][0]);
        c.fpr[i] = [delta; 2];
        c.fpr[reg] = [round(pair[0]), add(delta, pair[1])];
    }
    // Later rows can overlap earlier stores through a RAM mirror.
    save(m, out, c.fpr[4]);
    c.fpr[6] = load(m, src + 16);
    save(m, out + 8, c.fpr[5]);
    c.fpr[9] = load(m, src + 32);
    for (off, reg) in [(16, 6), (24, 7), (32, 9), (40, 8)] {
        save(m, out + off, c.fpr[reg]);
    }
    Some(c.lr & !3)
}

struct Projection {
    fill: f64,
    unit: f64,
    scale: f64,
    depth: f64,
}
fn orthographic(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let read = |off| word(m, c.gpr[2].wrapping_sub(off)).map(single);
    let p = Projection {
        fill: read(0x4f28)?,
        unit: read(0x4f30)?,
        scale: read(0x4f2c)?,
        depth: read(0x4f24)?,
    };
    let out = c.gpr[3];
    m.ram(out, 64)?;
    let [top, bottom, left, right, near, far] = [1, 2, 3, 4, 5, 6].map(|i| c.fpr[i][0]);
    let reciprocal = |span: f64| round(p.unit / round(span));
    let x = reciprocal(right - left);
    let y = reciprocal(top - bottom);
    let z = reciprocal(far - near);
    let sum = add(top, bottom);
    c.fpr[1] = [-sum, sum];
    c.fpr[2][0] = -add(right, left);
    for (i, v) in [
        (0, product(-far, z)),
        (3, product(p.scale, y)),
        (4, product(x, c.fpr[2][0])),
        (5, p.depth),
        (6, product(p.scale, x)),
        (7, z),
        (8, p.fill),
        (9, p.scale),
        (10, p.unit),
        (11, y),
        (12, x),
    ] {
        c.fpr[i] = [v; 2];
    }
    for off in [4, 8, 16, 24, 32, 36, 48, 52, 56] {
        emit(m, out + off, p.fill);
    }
    for (off, i) in [(60, 10), (0, 6), (44, 0), (20, 3)] {
        emit(m, out + off, c.fpr[i][0]);
    }
    Some(c.pc + 128)
}
fn offsets(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let out = c.gpr[3];
    m.ram(out, 44)?;
    c.fpr[2] = [product(c.fpr[11][0], c.fpr[1][0]); 2];
    c.fpr[1] = [product(c.fpr[5][0], c.fpr[7][0]); 2];
    for (off, i) in [(12, 4), (28, 2), (40, 1)] {
        emit(m, out + off, c.fpr[i][0]);
    }
    Some(c.lr & !3)
}
