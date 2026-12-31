//! GX sphere helper: saved floating registers, tessellation and strip outputs.
//! External trig calls and vertex format changes keep their own boundaries.
use super::*;
use fp::round_single as round;
const FRAME: u32 = 272;

struct SavedLanes {
    scalar: u64,
    high: u32,
}
impl SavedLanes {
    fn read(m: &Mem, addr: u32) -> Self {
        Self {
            scalar: double(m, addr).unwrap().to_bits(),
            high: word(m, addr + 12).unwrap(),
        }
    }
    fn restore(self) -> [f64; 2] {
        [f64::from_bits(self.scalar), single(self.high)]
    }
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(FRAME);
    m.ram(sp, 280)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    for i in (19..=31).rev() {
        let addr = sp + 64 + (i - 19) * 16;
        let [x, y] = c.fpr[i as usize];
        m.write_u64(addr, x.to_bits()).unwrap();
        emit(m, addr + 8, x);
        emit(m, addr + 12, y);
    }
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    c.gpr[11] = sp + 64;
    call(c, 0x802d_cd6c, c.pc + 124)
}
pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let base = c.gpr[1].wrapping_add(64);
    m.ram(base, 208)?;
    for i in (19..=31).rev() {
        c.fpr[i as usize] = SavedLanes::read(m, base + (i - 19) * 16).restore();
    }
    c.gpr[11] = base;
    call(c, 0x802d_cdb8, c.pc + 112)
}

pub(super) fn steps(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let base = c.gpr[2].wrapping_sub(0x4df8);
    m.ram(sp, 32)?;
    m.ram(base, 28)?;
    let (rows, cols) = (c.gpr[3], c.gpr[4]);
    m.write_u32(sp + 16, 0x4330_0000).unwrap();
    let bias = double(m, base + 16).unwrap();
    m.write_u32(sp + 20, rows).unwrap();
    let vertical = single(word(m, base + 4).unwrap());
    m.write_u32(sp + 28, cols).unwrap();
    let height = round(double(m, sp + 16).unwrap() - bias);
    m.write_u32(sp + 24, 0x4330_0000).unwrap();
    let horizontal = single(word(m, base + 24).unwrap());
    let width = round(double(m, sp + 24).unwrap() - bias);
    let radius = single(word(m, base).unwrap());
    c.fpr[4][0] = bias;
    c.fpr[2] = [vertical; 2];
    c.fpr[0] = [horizontal; 2];
    c.fpr[3] = [height; 2];
    c.fpr[1] = [width; 2];
    c.fpr[26] = [radius; 2];
    c.fpr[25] = [round(vertical / height); 2];
    c.fpr[24] = [round(horizontal / width); 2];
    c.gpr[25] = rows;
    c.gpr[26] = cols;
    c.gpr[0] = 0x4330_0000;
    c.gpr[3] = 13;
    c.gpr[4] = sp + 8;
    call(c, 0x801c_3e20, c.pc + 80)
}
pub(super) fn descriptors<const RESTORE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8039_0248;
    call(
        c,
        if RESTORE { 0x801c_3a30 } else { 0x801c_3fe0 },
        c.pc + 12,
    )
}
pub(super) fn formats<const RESTORE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 3;
    c.gpr[4] = 0x8039_0320;
    call(
        c,
        if RESTORE { 0x801c_4250 } else { 0x801c_4700 },
        c.pc + 16,
    )
}
pub(super) fn attribute<const ATTR: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = ATTR;
    c.gpr[4] = 1;
    call(c, 0x801c_37c0, c.pc + 12)
}
pub(super) fn layout<const ATTR: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3..8].copy_from_slice(&[3, ATTR, (ATTR != 10) as u32, 4, 0]);
    call(c, 0x801c_40b0, c.pc + 24)
}
pub(super) fn texture(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[0] = flag;
    branch(c, (flag as i32).cmp(&0), flag == 0, 0x801c_9204, 12)
}
pub(super) fn limits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let signed = double(m, c.gpr[2].wrapping_sub(0x4df0))?;
    let unsigned = double(m, c.gpr[2].wrapping_sub(0x4de8))?;
    c.fpr[28][0] = signed;
    c.fpr[30][0] = unsigned;
    c.gpr[0] = c.gpr[26].wrapping_add(1);
    c.gpr[30] = c.gpr[0] << 1;
    c.gpr[28] = 0;
    c.gpr[31] = DEVICE;
    Some(0x801c_93cc)
}

// The high word comes from the caller's frame, including any intervening writes.
fn convert(m: &mut Mem, addr: u32, low: u32, bias: f64) -> f64 {
    m.write_u32(addr + 4, low).unwrap();
    round(double(m, addr).unwrap() - bias)
}
pub(super) fn latitude(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let src = c.gpr[1].wrapping_add(16);
    m.ram(src, 8)?;
    let bits = c.gpr[28] ^ 0x8000_0000;
    let index = convert(m, src, bits, c.fpr[28][0]);
    let value = product(index, c.fpr[25][0]);
    c.gpr[0] = bits;
    c.fpr[0] = [index; 2];
    c.fpr[20] = [value; 2];
    c.fpr[1][0] = value;
    c.fpr[21] = [round(value + c.fpr[25][0]); 2];
    call(c, 0x802e_84c4, c.pc + 32)
}
pub(super) fn angle<const DST: usize, const NEXT: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let factor = round(c.fpr[1][0]);
    c.fpr[0] = [factor; 2];
    c.fpr[1][0] = c.fpr[NEXT][0];
    c.fpr[DST] = [product(c.fpr[26][0], factor); 2];
    call(
        c,
        if DST == 23 { 0x802e_84c4 } else { 0x802e_7fbc },
        c.pc + 16,
    )
}
pub(super) fn strip(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let factor = round(c.fpr[1][0]);
    c.fpr[0] = [factor; 2];
    c.fpr[20] = [product(c.fpr[26][0], factor); 2];
    c.gpr[5] = c.gpr[30] & 65535;
    c.gpr[3] = 0x98;
    c.gpr[4] = 3;
    call(c, 0x801c_5570, c.pc + 24)
}
pub(super) fn normals(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let flag = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[29] = flag;
    c.gpr[27] = 0;
    c.fpr[29] = [round(c.fpr[20][0] / c.fpr[26][0]); 2];
    c.fpr[31] = [round(c.fpr[21][0] / c.fpr[26][0]); 2];
    Some(0x801c_93c0)
}
pub(super) fn longitude(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let src = c.gpr[1].wrapping_add(24);
    m.ram(src, 8)?;
    let bits = c.gpr[27] ^ 0x8000_0000;
    let index = convert(m, src, bits, c.fpr[28][0]);
    let value = product(index, c.fpr[24][0]);
    c.gpr[0] = bits;
    c.fpr[0] = [index; 2];
    c.fpr[19] = [value; 2];
    c.fpr[1][0] = value;
    call(c, 0x802e_7fbc, c.pc + 28)
}
pub(super) fn sine(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[27] = [round(c.fpr[1][0]); 2];
    c.fpr[1][0] = c.fpr[19][0];
    call(c, 0x802e_84c4, c.pc + 12)
}

struct Vertex {
    position: [f64; 3],
    normal: [f64; 3],
}
impl Vertex {
    fn send(c: &mut Cpu, m: &mut Mem, dst: u32, second: bool) {
        let radial = c.fpr[if second { 23 } else { 22 }][0];
        let x = product(c.fpr[27][0], radial);
        let y = product(c.fpr[4][0], radial);
        let radius = c.fpr[26][0];
        let vertex = Self {
            position: [x, y, c.fpr[if second { 21 } else { 20 }][0]],
            normal: [
                round(x / radius),
                round(y / radius),
                c.fpr[if second { 31 } else { 29 }][0],
            ],
        };
        c.fpr[1] = [y; 2];
        c.fpr[0] = [vertex.normal[1]; 2];
        for v in vertex.position.into_iter().chain(vertex.normal) {
            emit(m, dst, v);
        }
    }
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let dst = port(m, c.gpr[31], 4)?;
    c.fpr[4] = [round(c.fpr[1][0]); 2];
    Vertex::send(c, m, dst, false);
    let flag = c.gpr[29] as i32;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_9344, 52)
}
pub(super) fn coords<const SECOND: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let dst = port(m, c.gpr[31], 4)?;
    let sp = c.gpr[1];
    m.ram(sp, 32)?;
    let x = c.gpr[27] ^ 0x8000_0000;
    let y = c.gpr[28].wrapping_add(SECOND as u32) ^ 0x8000_0000;
    let cols = convert(m, sp + 24, c.gpr[26], c.fpr[30][0]);
    let col = convert(m, sp + 16, x, c.fpr[28][0]);
    let rows = convert(m, sp + 24, c.gpr[25], c.fpr[30][0]);
    let row = convert(m, sp + 16, y, c.fpr[28][0]);
    let u = round(col / cols);
    let v = round(row / rows);
    emit(m, dst, u);
    emit(m, dst, v);
    c.gpr[3] = x;
    c.gpr[0] = y;
    c.fpr[2] = [u; 2];
    c.fpr[3] = [col; 2];
    if SECOND {
        Vertex::send(c, m, dst, true);
        let flag = c.gpr[29] as i32;
        branch(c, flag.cmp(&0), flag == 0, 0x801c_93bc, 124)
    } else {
        c.fpr[0] = [v; 2];
        c.fpr[1] = [row; 2];
        c.gpr[27] = c.gpr[27].wrapping_add(1);
        column(c, m)
    }
}
pub(super) fn column(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = (c.gpr[27] as i32).cmp(&(c.gpr[26] as i32));
    compare(c, order);
    Some(if order.is_gt() {
        0x801c_93c8
    } else {
        0x801c_929c
    })
}
pub(super) fn row<const INCREMENT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INCREMENT {
        c.gpr[28] = c.gpr[28].wrapping_add(1);
    }
    let order = (c.gpr[28] as i32).cmp(&(c.gpr[25] as i32));
    compare(c, order);
    Some(if order.is_lt() {
        0x801c_9220
    } else {
        0x801c_93d4
    })
}
