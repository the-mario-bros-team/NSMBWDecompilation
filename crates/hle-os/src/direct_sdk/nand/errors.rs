//! Error translation takes one pair at a time. Keep the loop branches
//! visible so a resume can observe modified source or stack words.
use super::*;
const TABLE: u32 = 0x802f_6b38;
const PAIRS: u32 = 41;
const LOCAL: u32 = 0x140;

struct ErrorPair {
    code: u32,
    mapped: u32,
}

impl ErrorPair {
    fn read(m: &Mem, src: u32) -> Option<Self> {
        Some(Self {
            code: word(m, src)?,
            mapped: word(m, src.wrapping_add(4))?,
        })
    }
    fn write(self, c: &mut Cpu, m: &mut Mem, src: u32, dst: u32) -> Option<u32> {
        m.ram(dst, 8)?;
        m.write_u32(dst, self.code).unwrap();
        m.write_u32(dst + 4, self.mapped).unwrap();
        c.gpr[4] = self.code;
        c.gpr[0] = self.mapped;
        c.gpr[5] = src.wrapping_add(4);
        c.gpr[6] = dst + 4;
        c.ctr = c.ctr.wrapping_sub(1);
        Some(if c.ctr != 0 { 0x801d_a5b8 } else { 0x801d_a5cc })
    }
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TABLE, 8)?;
    aligned::<768, 63, 29>(c, m)?;
    c.gpr[31] = STATE;
    c.gpr[29] = c.gpr[3];
    c.ctr = PAIRS;
    // The complete destination is in the checked frame. Read after saving
    // registers because the caller's stack can overlap the fixed table.
    let first = ErrorPair::read(m, TABLE).unwrap();
    first.write(c, m, TABLE, c.gpr[1] + LOCAL)
}

pub(super) fn pair(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[5].wrapping_add(4);
    let dst = c.gpr[6].wrapping_add(4);
    ErrorPair::read(m, src)?.write(c, m, src, dst)
}

pub(super) fn sign(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0;
    c.gpr[4] = 0;
    let rc = c.gpr[3] as i32;
    branch(c, rc.cmp(&0), rc < 0, 0x801d_a5e4, 16)
}

pub(super) fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    Some(0x801d_a6b8)
}

pub(super) fn lookup<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = if FIRST {
        c.gpr[1].wrapping_add(LOCAL)
    } else {
        c.gpr[5]
    };
    let value = word(m, base.wrapping_add(c.gpr[4]))?;
    if FIRST {
        c.gpr[5] = base;
        c.ctr = PAIRS;
    }
    c.gpr[0] = value;
    let order = (c.gpr[3] as i32).cmp(&(value as i32));
    compare(c, order);
    Some(if order.is_eq() {
        0x801d_a5fc
    } else {
        0x801d_a668
    })
}

pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[29] as i32;
    branch(c, v.cmp(&-23), v >= -23, 0x801d_a654, 8)
}

pub(super) fn mapped(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[30].wrapping_add(1) << 2;
    let addr = c.gpr[1].wrapping_add(LOCAL).wrapping_add(offset);
    let value = word(m, addr)?;
    compare(c, (c.gpr[29] as i32).cmp(&-100));
    c.gpr[0] = offset;
    c.gpr[3] = value;
    Some(0x801d_a6b8)
}

pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[30].wrapping_add(2);
    c.gpr[4] = c.gpr[4].wrapping_add(8);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801d_a5f0 } else { c.pc + 12 })
}
