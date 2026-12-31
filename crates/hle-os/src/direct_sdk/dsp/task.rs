//! Task insertion and boot. Fetch the requested field again after each
//! mailbox poll. The DSP or a callback may have changed it.
use super::{call, compare, half, save, store, word, Cpu, Mem, ACTIVE, CURRENT, SEND};

const BOOT: u32 = 0x801d_5f70;

pub(super) fn add(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = save::<16>(c, m)?;
    m.write_u32(sp + 8, c.gpr[30]).unwrap();
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 28)
}

pub(super) fn insert(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = c.gpr[30];
    call(c, 0x801d_6100, c.pc + 12)
}

pub(super) fn activate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let task = c.gpr[30];
    m.ram(task, 12)?;
    m.write_u32(task, 0).unwrap();
    m.write_u32(task + 8, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_1180, c.pc + 24)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = word(m, c.gpr[13].wrapping_sub(ACTIVE))?;
    c.gpr[0] = active;
    compare(c, c.gpr[30].cmp(&active));
    Some(if c.gpr[30] != active {
        0x801d_5864
    } else {
        c.pc + 12
    })
}

pub(super) fn boot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, BOOT, c.pc + 8)
}

struct TaskFrame {
    link: u32,
    saved30: u32,
    saved31: u32,
}

impl TaskFrame {
    fn read(m: &Mem, top: u32) -> Option<Self> {
        Some(Self {
            link: word(m, top.wrapping_add(4))?,
            saved30: word(m, top.wrapping_sub(8))?,
            saved31: word(m, top.wrapping_sub(4))?,
        })
    }
}

pub(super) fn finish<const ADD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1].wrapping_add(if ADD { 16 } else { 32 });
    let frame = TaskFrame::read(m, top)?;
    if ADD {
        c.gpr[3] = c.gpr[30];
    }
    c.gpr[0] = frame.link;
    c.gpr[1] = top;
    c.gpr[30] = frame.saved30;
    c.gpr[31] = frame.saved31;
    c.lr = frame.link;
    Some(frame.link & !3)
}

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = save::<32>(c, m)?;
    m.write_u32(sp + 24, c.gpr[30]).unwrap();
    c.gpr[31] = 0x8034_3458;
    c.gpr[30] = c.gpr[3];
    call(c, 0x801d_56f0, c.pc + 36)
}

pub(super) fn initial_mail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[1].wrapping_add(8), c.gpr[3])?;
    c.gpr[3] = 0x80f3_a001;
    call(c, SEND, c.pc + 16)
}

pub(super) fn command<const VALUE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VALUE;
    call(c, SEND, c.pc + 12)
}

pub(super) fn zero(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, SEND, c.pc + 8)
}

pub(super) fn load<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[30].wrapping_add(OFFSET))?;
    call(c, SEND, c.pc + 8)
}

pub(super) fn address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[30].wrapping_add(20))?;
    c.gpr[0] = addr;
    c.gpr[3] = addr & 0xffff;
    call(c, SEND, c.pc + 12)
}

pub(super) fn vector(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = half(m, c.gpr[30].wrapping_add(36))?.into();
    call(c, SEND, c.pc + 8)
}

pub(super) fn report<const FIELD: u32, const MSG: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let task = c.gpr[30];
    c.gpr[4] = match FIELD {
        0 => task,
        36 => half(m, task.wrapping_add(36))?.into(),
        _ => word(m, task.wrapping_add(FIELD))?,
    };
    c.gpr[3] = c.gpr[31].wrapping_add(MSG);
    c.cr &= !(1 << 25);
    Some(c.pc + 12)
}

pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = word(m, c.gpr[13].wrapping_sub(ACTIVE))?;
    c.gpr[5] = first;
    compare(c, (first as i32).cmp(&0));
    Some(if first != 0 { 0x801d_6170 } else { c.pc + 12 })
}

struct FirstTask {
    current: u32,
    tail: u32,
    active: u32,
    links: u32,
}

impl FirstTask {
    fn checked(m: &Mem, sda: u32, task: u32) -> Option<Self> {
        let tail = sda.wrapping_sub(0x4c54);
        let links = task.wrapping_add(56);
        m.ram(tail, 12)?;
        m.ram(links, 8)?;
        Some(Self {
            current: sda.wrapping_sub(CURRENT),
            tail,
            active: sda.wrapping_sub(ACTIVE),
            links,
        })
    }
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let task = c.gpr[3];
    let queue = FirstTask::checked(m, c.gpr[13], task)?;
    m.write_u32(queue.current, task).unwrap();
    m.write_u32(queue.tail, task).unwrap();
    m.write_u32(queue.active, task).unwrap();
    m.write_u32(queue.links + 4, 0).unwrap();
    m.write_u32(queue.links, 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
