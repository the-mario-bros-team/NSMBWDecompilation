//! Display-list FIFO state and context switching at the original call boundaries.
use super::*;
const BUFFER: u32 = 0x8039_04d0;
const SAVE: u32 = 0x5f9;
const ACTIVE: u32 = 0x5f8;

struct ListBuffer {
    base: u32,
    size: u32,
    last: u32,
}
impl ListBuffer {
    fn new(base: u32, size: u32) -> Self {
        Self {
            base,
            size,
            last: base.wrapping_add(size).wrapping_sub(4),
        }
    }
    fn write(&self, m: &mut Mem, dst: u32) -> Option<()> {
        m.ram(dst, 32)?;
        for (offset, value) in [
            (0, self.base),
            (4, self.last),
            (8, self.size),
            (28, 0),
            (20, self.base),
            (24, self.base),
        ] {
            m.write_u32(dst + offset, value).unwrap();
        }
        Some(())
    }
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let dirty = word(m, gx.wrapping_add(DIRTY))?;
    c.gpr[0] = dirty;
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = BUFFER;
    c.gpr[30] = gx;
    c.gpr[31] = BUFFER;
    branch(c, (dirty as i32).cmp(&0), dirty == 0, 0x801c_94ac, 36)
}
pub(super) fn save_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, c.gpr[30].wrapping_add(SAVE))?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_94c8, 12)
}
pub(super) fn save(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(128);
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = 0x600;
    call(c, 0x8000_4364, c.pc + 16)
}
pub(super) fn record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[30].wrapping_add(ACTIVE);
    m.ram(flag, 1)?;
    let buffer = ListBuffer::new(c.gpr[27], c.gpr[28]);
    buffer.write(m, c.gpr[29])?;
    m.write_u8(flag, 1).unwrap();
    c.gpr[4] = buffer.last;
    c.gpr[3] = 0;
    c.gpr[0] = 1;
    call(c, 0x801c_4ad0, c.pc + 48)
}
pub(super) fn switch<const R: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[R].wrapping_add(OFF);
    call(c, TARGET, c.pc + 8)
}
pub(super) fn end(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = BUFFER;
    call(c, 0x801c_4ad0, c.pc + 12)
}
pub(super) fn restore_fifo(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = c.gpr[30].wrapping_add(0x680);
    call(c, 0x801c_2e70, c.pc + 12)
}
pub(super) fn restore_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flag = byte(m, gx.wrapping_add(SAVE))?;
    c.gpr[29] = gx;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_95a8, 16)
}
pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flags = word(m, gx.wrapping_add(8))?;
    c.gpr[28] = gx;
    c.gpr[27] = c.gpr[3];
    c.gpr[26] = flags;
    c.gpr[3] = gx;
    c.gpr[4] = c.gpr[30].wrapping_add(128);
    c.gpr[5] = 0x600;
    call(c, 0x8000_4364, c.pc + 28)
}
pub(super) fn restore_flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[28].wrapping_add(8), c.gpr[26])?;
    c.gpr[3] = c.gpr[27];
    call(c, 0x801b_1180, c.pc + 12)
}
pub(super) fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[29].wrapping_add(ACTIVE), 0)?;
    let overflow = c.gpr[31] & 255;
    c.gpr[0] = 0;
    branch(c, overflow.cmp(&0), overflow != 0, 0x801c_95c4, 16)
}
