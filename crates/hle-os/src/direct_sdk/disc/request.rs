//! Submission, drive status and cancellation of guest command blocks.
use super::*;

struct Request {
    kind: u32,
    buffer: u32,
    bytes: u32,
    position: Option<u32>,
    callback: u32,
}

impl Request {
    // The caller preflights the entire record before saving the frame.
    fn write(&self, m: &mut Mem, base: u32) {
        m.write_u32(base, self.kind).unwrap();
        m.write_u32(base + 16, self.buffer).unwrap();
        m.write_u32(base + 12, self.bytes).unwrap();
        if let Some(position) = self.position {
            m.write_u32(base + 8, position).unwrap();
        }
        m.write_u32(base + 24, 0).unwrap();
        m.write_u32(base + 32, self.callback).unwrap();
    }
}

pub(super) fn begin<const INQUIRY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let req = Request {
        kind: if INQUIRY { 14 } else { 1 },
        buffer: c.gpr[4],
        bytes: if INQUIRY { 32 } else { c.gpr[5] },
        position: (!INQUIRY).then_some(c.gpr[6]),
        callback: c.gpr[if INQUIRY { 5 } else { 7 }],
    };
    let block = c.gpr[3].wrapping_add(8);
    let invalidate = sda(c, 0x6064);
    m.ram(block, 36)?;
    m.ram(invalidate, 4)?;
    if INQUIRY {
        push::<16, 30>(c, m)?;
        c.gpr[7] = req.kind;
        c.gpr[6] = req.bytes;
        c.gpr[31] = c.gpr[3];
    } else {
        push::<32, 29>(c, m)?;
        c.gpr[9] = req.kind;
        c.gpr[31] = c.gpr[8];
        c.gpr[29] = c.gpr[3];
    }
    req.write(m, block);
    let flag = word(m, invalidate).unwrap() as i32;
    c.gpr[0] = flag as u32;
    let (target, size) = if INQUIRY {
        (0x801c_ee28, 68)
    } else {
        (0x801c_ed40, 76)
    };
    branch(c, flag.cmp(&0), flag == 0, target, size)
}

pub(super) fn invalidate<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = field(m, c.gpr[3], 24)?;
    let size = field(m, c.gpr[R], 20)?;
    c.gpr[3] = buffer;
    c.gpr[4] = size;
    call(c, 0x801a_c440, c.pc + 12)
}

pub(super) fn enqueue<const INQUIRY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd = c.gpr[if INQUIRY { 31 } else { 29 }];
    store(m, cmd.wrapping_add(12), 2)?;
    c.gpr[0] = 2;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = if INQUIRY { 2 } else { c.gpr[31] };
    c.gpr[4] = cmd;
    call(c, 0x801c_fab0, c.pc + 24)
}

pub(super) fn active<const INQUIRY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let current = word(m, sda(c, ACTIVE))? as i32;
    c.gpr[0] = current as u32;
    c.gpr[31] = c.gpr[3];
    branch(
        c,
        current.cmp(&0),
        current != 0,
        if INQUIRY { 0x801c_ee64 } else { 0x801c_ed7c },
        16,
    )
}

pub(super) fn lock<const CANCEL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    if CANCEL {
        c.gpr[30] = c.gpr[4];
    }
    c.gpr[29] = c.gpr[3];
    call(c, DISABLE, c.pc + if CANCEL { 36 } else { 32 })
}

pub(super) fn status<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = field(m, c.gpr[29], 12)? as i32;
    if FIRST {
        c.gpr[30] = c.gpr[3];
    }
    c.gpr[0] = state as u32;
    let value = if FIRST { 3 } else { 5 };
    let size = if FIRST { 16 } else { 12 };
    branch(c, state.cmp(&value), state != value, c.pc + size + 8, size)
}

pub(super) fn dummy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = word(m, sda(c, ACTIVE))?;
    let dummy = 0x8039_5850;
    c.gpr[31] = dummy;
    c.gpr[0] = active;
    branch(c, active.cmp(&dummy), active != dummy, 0x801c_ef2c, 20)
}

pub(super) fn report(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = field(m, c.gpr[29], 12)?;
    c.gpr[3] = c.gpr[30];
    call(c, RESTORE, c.pc + 12)
}

pub(super) fn drive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    call(c, DISABLE, c.pc + 24)
}

pub(super) fn paused(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, sda(c, 0x4d54))? as i32;
    c.gpr[0] = value as u32;
    c.gpr[31] = c.gpr[3];
    branch(c, value.cmp(&0), value == 0, 0x801c_ef90, 16)
}

pub(super) fn idle(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0;
    Some(0x801c_efd8)
}

pub(super) fn cancel_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = field(m, c.gpr[29], 12)?;
    let index = state.wrapping_add(1);
    c.gpr[4] = state;
    c.gpr[31] = c.gpr[3];
    c.gpr[0] = index;
    branch(c, index.cmp(&13), index > 13, 0x801c_f39c, 20)
}

pub(super) fn callback(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[12] = c.gpr[30];
    c.gpr[4] = c.gpr[29];
    c.gpr[3] = 0;
    c.ctr = c.gpr[30];
    call(c, c.ctr & !3, c.pc + 20)
}

pub(super) fn cancel(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[4] = 0x801c_f490;
    c.gpr[29] = c.gpr[3];
    call(c, 0x801c_f060, c.pc + 40)
}

pub(super) fn poll(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = field(m, c.gpr[29], 12)? as i32;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = 0x8034_0000;
    c.gpr[0] = state as u32;
    branch(c, state.cmp(&0), state == 0, 0x801c_f468, 20)
}
