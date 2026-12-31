//! Array and scalar lookup share the same reverse directory. The array
//! entry point saves one more register and checks the caller's size.
use super::*;

pub(super) fn array(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[31] = 0;
    call(c, DISABLE, c.pc + 20)
}

pub(super) fn destination(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    c.gpr[30] = c.gpr[3];
    let dest = c.gpr[27];
    branch(c, dest.cmp(&0), dest == 0, 0x801d_c75c, 16)
}

pub(super) fn scalar(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<64, 28>(c, m)?;
    c.gpr[30] = 0;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    call(c, DISABLE, c.pc + 44)
}

pub(super) fn limit<const ARRAY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = word(m, c.gpr[13].wrapping_sub(COUNT))?;
    c.gpr[0] = n;
    c.gpr[5] = BUFFER;
    if !ARRAY {
        c.gpr[31] = c.gpr[3];
    }
    let key = c.gpr[29];
    let next = if ARRAY { 20 } else { 24 };
    branch(c, key.cmp(&n), key >= n, c.pc + next + 56, next)
}

pub(super) fn bias(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = word(m, c.gpr[13].wrapping_sub(BIAS))?;
    c.gpr[3] = offset;
    branch(c, (offset as i32).cmp(&0), offset == 0, c.pc + 56, 12)
}

pub(super) fn slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let last = c.gpr[5].wrapping_add(c.gpr[3]);
    let offset = u32::from(half(m, last.wrapping_sub(c.gpr[29] << 1))?);
    c.gpr[0] = offset;
    c.gpr[3] = last;
    branch(c, offset.cmp(&0), offset == 0, c.pc + 44, 24)
}

pub(super) fn unpack(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[5];
    let offset = u32::from(half(m, addr.wrapping_add(c.gpr[0]))?);
    c.gpr[0] = offset;
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    c.gpr[3] = addr.wrapping_add(offset);
    call(c, UNPACK, c.pc + 16)
}

pub(super) fn variable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, c.gpr[1].wrapping_add(17))?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801d_c75c, 12)
}

pub(super) fn length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = word(m, c.gpr[1].wrapping_add(24))?;
    c.gpr[0] = size;
    branch(c, size.cmp(&c.gpr[28]), size != c.gpr[28], 0x801d_c75c, 12)
}

pub(super) fn kind<const TAG: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tag = byte(m, c.gpr[1].wrapping_add(16))?;
    c.gpr[0] = tag;
    branch(c, tag.cmp(&TAG), tag != TAG, c.pc + 32, 12)
}

struct Transfer {
    dest: u32,
    value: u32,
    size: u32,
}

pub(super) fn copy<const ARRAY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let request = Transfer {
        dest: if ARRAY { c.gpr[27] } else { c.gpr[28] },
        value: word(m, sp.wrapping_add(32))?,
        size: if ARRAY {
            c.gpr[28]
        } else {
            word(m, sp.wrapping_add(24))?
        },
    };
    c.gpr[3] = request.dest;
    c.gpr[4] = request.value;
    c.gpr[5] = request.size;
    call(c, COPY, c.pc + 16)
}

pub(super) fn success<const ARRAY: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[if ARRAY { 31 } else { 30 }] = 1;
    c.gpr[3] = c.gpr[if ARRAY { 30 } else { 31 }];
    call(c, RESTORE, c.pc + 12)
}

pub(super) fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(64);
    c.gpr[3] = c.gpr[31];
    call(c, 0x802d_cdc0, c.pc + 12)
}

pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let found = c.gpr[30];
    let target = pop::<64, 28>(c, m)?;
    c.gpr[3] = found;
    Some(target)
}
