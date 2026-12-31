//! DSP interrupt entry and the recorded message paths. Keep the guest
//! context calls and indirect task callbacks separate.
use super::{call, compare, save, word, Cpu, Mem, ACTIVE, CONTROL, CURRENT, DEVICE, SEND};

const CLEAR: u32 = 0x801a_cf80;
const SWITCH: u32 = 0x801a_cd40;
const EXIT: u32 = 0x801d_5d98;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = save::<0x2e0>(c, m)?;
    let control = m.read_u16(CONTROL).unwrap();
    let ack = (control & 0xffd7) | 0x80;
    m.write_u16(CONTROL, ack).unwrap();
    c.gpr[0] = ack.into();
    c.gpr[6] = DEVICE;
    c.gpr[3] = sp + 8;
    c.gpr[31] = c.gpr[4];
    c.gpr[5] = control.into();
    call(c, CLEAR, c.pc + 52)
}

pub(super) fn switch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, SWITCH, c.pc + 8)
}

pub(super) fn flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let task = word(m, c.gpr[13].wrapping_sub(CURRENT))?;
    let flag = word(m, task.wrapping_add(8))? & 2;
    c.gpr[4] = task;
    c.gpr[0] = flag;
    compare(c, flag.cmp(&0));
    Some(if flag == 0 { 0x801d_5a00 } else { c.pc + 16 })
}

pub(super) fn message(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[3].wrapping_sub(0xdcd1_0000);
    c.gpr[0] = id;
    compare(c, id.cmp(&0));
    Some(if id == 0 { 0x801d_5a30 } else { c.pc + 12 })
}

pub(super) fn kind<const ID: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[0];
    compare(c, id.cmp(&ID));
    Some(if id == ID { TARGET } else { c.pc + 8 })
}

struct Callback {
    task: u32,
    target: u32,
}

impl Callback {
    fn read(m: &Mem, task: u32, offset: u32) -> Option<Self> {
        Some(Self {
            task,
            target: word(m, task.wrapping_add(offset))?,
        })
    }
}

pub(super) fn callback<const START: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[13].wrapping_sub(CURRENT);
    let task = word(m, slot)?;
    let offset = if START { 40 } else { 44 };
    m.ram(task.wrapping_add(offset), 4)?;
    if START {
        // A status store that redirects the current pointer needs the
        // compiled path. Compare physical slices to include RAM mirrors.
        let state = c.gpr[4];
        let dst = m.ram(state, 4)?.as_ptr_range();
        let src = m.ram(slot, 4)?.as_ptr_range();
        if dst.start < src.end && src.start < dst.end {
            return None;
        }
        m.write_u32(state, 1).unwrap();
        c.gpr[0] = 1;
    }
    // The status write can alias the callback itself.
    let handler = Callback::read(m, task, offset).unwrap();
    c.gpr[3] = handler.task;
    c.gpr[12] = handler.target;
    compare(c, (handler.target as i32).cmp(&0));
    Some(if handler.target == 0 {
        EXIT
    } else if START {
        0x801d_5a48
    } else {
        0x801d_5b58
    })
}

pub(super) fn invoke<const REQUEST: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if REQUEST {
        c.gpr[3] = c.gpr[4];
    }
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + if REQUEST { 12 } else { 8 })
}

pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pending = word(m, c.gpr[13].wrapping_sub(0x4c60))?;
    c.gpr[0] = pending;
    compare(c, (pending as i32).cmp(&0));
    Some(if pending == 0 { 0x801d_5b18 } else { c.pc + 12 })
}

pub(super) fn successor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[4].wrapping_add(56))?;
    c.gpr[0] = next;
    compare(c, (next as i32).cmp(&0));
    Some(if next != 0 { 0x801d_5ba0 } else { c.pc + 12 })
}

pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = word(m, c.gpr[13].wrapping_sub(ACTIVE))?;
    c.gpr[0] = active;
    compare(c, c.gpr[4].cmp(&active));
    Some(if c.gpr[4] != active {
        0x801d_5b64
    } else {
        c.pc + 12
    })
}

pub(super) fn resume(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0xcdd1_0003;
    call(c, SEND, c.pc + 12)
}

pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[4].wrapping_add(52))?;
    c.gpr[12] = target;
    compare(c, (target as i32).cmp(&0));
    Some(if target == 0 { EXIT } else { c.pc + 12 })
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, CLEAR, c.pc + 8)
}

pub(super) fn restore_context(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, SWITCH, c.pc + 8)
}
