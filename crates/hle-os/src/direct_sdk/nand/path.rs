//! Guest path components and directory-relative names. The path strings
//! never become host paths. String calls and recursion retain their frames.
use super::*;

const CONVERT: u32 = 0x801d_a370;
const COMPARE: u32 = 0x802e_1ab4;

pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = 0;
    Some(0x801d_a29c)
}

pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[31])? as i8 as i32;
    c.gpr[0] = ch as u32;
    branch(c, ch.cmp(&47), ch != 47, 0x801d_a26c, 16)
}

pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    call(c, 0x802e_19f8, c.pc + 16)
}

pub(super) fn terminate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[28], 1)?;
    put(m, c.gpr[27].wrapping_add(c.gpr[30]), 0)?;
    m.write_u8(c.gpr[28], 0).unwrap();
    c.gpr[0] = 0;
    Some(0x801d_a2ac)
}

pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[30].wrapping_add(1);
    c.gpr[31] = c.gpr[31].wrapping_add(1);
    length(c, m)
}

pub(super) fn length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, STRLEN, 0x801d_a2a4)
}

pub(super) fn within(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = c.gpr[30].cmp(&c.gpr[3]);
    branch(c, order, !order.is_gt(), 0x801d_a21c, 8)
}

pub(super) fn convert(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<544, 29>(c, m)?;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = c.gpr[5];
    call(c, STRLEN, c.pc + 44)
}

pub(super) fn current(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    call(c, STRCPY, c.pc + 12)
}

struct PathBuffers {
    joined: u32,
    tail: u32,
    head: u32,
}

impl PathBuffers {
    fn at(sp: u32) -> Self {
        Self {
            joined: sp.wrapping_add(8),
            tail: sp.wrapping_add(0x108),
            head: sp.wrapping_add(0x188),
        }
    }
}

pub(super) fn split(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let b = PathBuffers::at(c.gpr[1]);
    c.gpr[5] = c.gpr[31];
    c.gpr[3] = b.head;
    c.gpr[4] = b.tail;
    call(c, 0x801d_a1f0, c.pc + 16)
}

pub(super) fn component<const NAME: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = PathBuffers::at(c.gpr[1]).head;
    c.gpr[4] = c.gpr[13].wrapping_sub(NAME);
    call(c, COMPARE, c.pc + 12)
}

pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, PathBuffers::at(c.gpr[1]).head)? as i8 as i32;
    c.gpr[0] = ch as u32;
    branch(c, ch.cmp(&0), ch == 0, 0x801d_a484, 12)
}

pub(super) fn root(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5ff4);
    call(c, COMPARE, c.pc + 12)
}

pub(super) fn join(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let b = PathBuffers::at(c.gpr[1]);
    c.gpr[5] = c.gpr[30];
    c.gpr[3] = b.joined;
    c.gpr[6] = b.head;
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5fe0);
    // The following variadic call has no floating-point arguments.
    c.cr &= !(1 << 25);
    Some(c.pc + 20)
}

pub(super) fn recurse(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let b = PathBuffers::at(c.gpr[1]);
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = b.joined;
    c.gpr[5] = b.tail;
    call(c, CONVERT, c.pc + 16)
}

pub(super) fn private(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[4] = STATE + 0xb0;
    c.gpr[5] = 8;
    call(c, STRNCMP, c.pc + 28)
}

pub(super) fn matches(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = finish::<16>(c, m)?;
    c.gpr[3] = u32::from(c.gpr[3] == 0);
    Some(target)
}

pub(super) fn absolute(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = c.gpr[4];
    call(c, STRLEN, c.pc + 36)
}

pub(super) fn slash<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[R])?;
    c.gpr[0] = ch;
    branch(c, ch.cmp(&47), ch != 47, c.pc + 20, 12)
}

pub(super) fn rooted(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    Some(0x801d_a734)
}

pub(super) fn relative(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    compare(c, 1.cmp(&0));
    Some(c.pc + 12)
}

pub(super) fn resolve(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = CURRENT_DIR;
    c.gpr[3] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    call(c, CONVERT, c.pc + 20)
}

pub(super) fn direct(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[31];
    call(c, STRCPY, c.pc + 12)
}

pub(super) fn measure(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, STRLEN, c.pc + 8)
}

pub(super) fn trailing(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let end = c.gpr[3].wrapping_add(c.gpr[30]);
    let ch = byte(m, end.wrapping_sub(1))?;
    c.gpr[4] = end;
    c.gpr[0] = ch;
    branch(c, ch.cmp(&47), ch != 47, 0x801d_a790, 16)
}
