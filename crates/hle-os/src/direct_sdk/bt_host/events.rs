//! Host event routing and state transitions.
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x8034_7ca0;
    c.gpr.copy_within(3..6, 27);
    c.gpr[30] = 0;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = 0;
    c.gpr[5] = 32;
    call(c, ZERO, c.pc + 40)
}
pub(super) fn level(c: &Cpu, m: &Mem) -> Option<u32> {
    byte(m, c.gpr[13].wrapping_sub(0x4ae8))
}
pub(super) fn trace<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = level(c, m)?;
    c.gpr[0] = v;
    branch(c, v.cmp(&5), v < 5, TARGET, 12)
}
pub(super) fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = level(c, m)?;
    c.gpr[30] = byte(m, c.gpr[27].wrapping_add(28))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v < 4, 0x801f_fb84, 16)
}
struct Transition {
    row: u32,
    offset: u32,
    next: u32,
}
impl Transition {
    fn read(m: &Mem, state: u32, event: u32) -> Option<Self> {
        let row = word(
            m,
            0x802f_7030u32.wrapping_add(byte(m, state)?.wrapping_sub(1) << 2),
        )?;
        let offset = (event & 255) * 2;
        let cell = row.wrapping_add(offset);
        m.ram(cell, 1)?;
        let next = byte(m, cell.wrapping_add(1))?;
        Some(Self { row, offset, next })
    }
}
pub(super) fn transition(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[27].wrapping_add(28);
    let entry = Transition::read(m, state, c.gpr[28])?;
    let cell = entry.row.wrapping_add(entry.offset);
    put(m, state, entry.next)?;
    // The updated state can alias the action byte, even via a RAM mirror.
    let action = byte(m, cell).unwrap();
    c.gpr[4] = entry.offset;
    c.gpr[3] = cell;
    c.gpr[28] &= 255;
    c.gpr[0] = action;
    c.gpr[5] = entry.row;
    branch(c, action.cmp(&12), action == 12, 0x801f_fbdc, 56)
}
pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = (c.gpr[0] & 255) * 4;
    let handler = word(m, 0x802f_6fb8 + offset)?;
    c.gpr[4] = c.gpr[29];
    c.gpr[0] = offset;
    c.gpr[3] = c.gpr[27];
    c.gpr[12] = handler;
    c.ctr = handler;
    call(c, handler & !3, c.pc + 32)
}
pub(super) fn changed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[27].wrapping_add(28))?;
    let old = c.gpr[30];
    c.gpr[3] = v;
    branch(c, old.cmp(&v), old == v, 0x801f_fcac, 12)
}
pub(super) fn receive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 2)?;
    push::<16, 30>(c, m)?;
    let v = u32::from(half(m, p).unwrap());
    c.gpr[0] = v;
    c.gpr[6] = 16;
    c.gpr[31] = 0;
    c.gpr[30] = p;
    branch(c, v.cmp(&0x170e), v == 0x170e, 0x801f_fd28, 44)
}
pub(super) fn opcode<const OP: u32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[0];
    let order = if OP == 0x170c {
        (v as i32).cmp(&(OP as i32))
    } else {
        v.cmp(&OP)
    };
    branch(c, order, (v == OP) == EQ, TARGET, 8)
}
pub(super) fn maintenance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[3].wrapping_add(16))?);
    c.gpr[0] = v;
    branch(c, v.cmp(&11), v != 11, 0x801f_fd6c, 12)
}
pub(super) fn find(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(8);
    call(c, 0x801f_fec4, c.pc + 8)
}
pub(super) fn index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[6] = c.gpr[3];
    Some(0x801f_fda0)
}
pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[3].wrapping_add(6))?);
    c.gpr[0] = v;
    branch(c, v.cmp(&16), v >= 16, 0x801f_fda0, 12)
}
pub(super) fn lookup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = HID.wrapping_add(c.gpr[0]);
    let v = byte(m, p.wrapping_add(0x214))?;
    c.gpr[3] = p;
    c.gpr[6] = v;
    c.gpr[0] = v;
    branch(c, v.cmp(&16), v == 16, 0x801f_fdc0, 28)
}
pub(super) fn check_index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[6] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&16), v == 16, 0x801f_fdc0, 12)
}
pub(super) fn control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = level(c, m)?;
    let p = HID + (c.gpr[6] & 255) * 32;
    c.gpr[3] = p;
    c.gpr[0] = v;
    c.gpr[31] = p + 16;
    branch(c, v.cmp(&5), v < 5, 0x801f_fde4, 32)
}
pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = half(m, c.gpr[30])?.into();
    c.gpr[3] = c.gpr[31];
    c.gpr[5] = c.gpr[30];
    call(c, 0x801f_f970, c.pc + 16)
}
pub(super) fn consumed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = pop::<16, 30>(c, m)?;
    c.gpr[3] = 1;
    Some(next)
}
