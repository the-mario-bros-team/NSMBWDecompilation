//! IPC arena initialization, message registers and request completion.
use super::*;

const BUS: u32 = 0xcd00_0000;

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[13].wrapping_sub(0x4ae0);
    m.ram(p, 1)?;
    push::<16, 32>(c, m)?;
    let ready = byte(m, p).unwrap();
    c.gpr[0] = ready;
    branch(c, ready.cmp(&0), ready != 0, 0x8022_42dc, 24)
}

pub(super) fn cache(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4ad0), c.gpr[3])?;
    call(c, 0x801b_6610, c.pc + 8)
}

struct Arena {
    end: u32,
    frontier: u32,
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[13].wrapping_sub(0x4ae0);
    m.ram(p, 20)?;
    m.ram(c.gpr[1], 24)?;
    let arena = Arena {
        end: word(m, p + 16)?,
        frontier: c.gpr[3],
    };
    m.write_u32(p + 12, arena.frontier).unwrap();
    m.write_u32(p + 8, arena.end).unwrap();
    m.write_u32(p + 4, arena.frontier).unwrap();
    m.write_u8(p, 1).unwrap();
    c.gpr[4] = arena.end;
    finish::<16>(c, m)
}

// Use the existing hardware bus for message and control registers only.
// Decline any other index before accessing the device.
pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = c.gpr[3];
    if index > 2 {
        return None;
    }
    let offset = index * 4;
    c.gpr[3] = m.read_u32(BUS + offset).ok()?;
    c.gpr[0] = offset;
    Some(c.lr & !3)
}

pub(super) fn write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = c.gpr[3];
    if index > 1 {
        return None;
    }
    let offset = index * 4;
    m.write_u32(BUS + offset, c.gpr[4]).ok()?;
    c.gpr[0] = offset;
    c.gpr[3] = BUS;
    Some(c.lr & !3)
}

pub(super) fn get<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(OFFSET))?;
    Some(c.lr & !3)
}

pub(super) fn set(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4adc), c.gpr[3])?;
    Some(c.lr & !3)
}

pub(super) fn start_length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[3];
    Some(0x8022_439c)
}

pub(super) fn length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[5].wrapping_sub(c.gpr[3]);
    Some(c.lr & !3)
}

pub(super) fn reply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<736, 28>(c, m)?;
    c.gpr[3] = 2;
    c.gpr[30] = c.gpr[4];
    call(c, READ, c.pc + 40)
}

pub(super) fn message(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3] ^ 0x8000_0000;
    c.gpr[3] = 1;
    call(c, READ, c.pc + 12)
}

pub(super) fn control<const BIT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[3] & 0x30;
    c.gpr[3] = 1;
    c.gpr[4] = c.gpr[0] | BIT;
    call(c, WRITE, c.pc + 16)
}

pub(super) fn invalidate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u32(BUS + 48, IRQ).ok()?;
    c.gpr[3] = c.gpr[31];
    c.gpr[0] = IRQ;
    c.gpr[4] = 32;
    call(c, INVALIDATE, c.pc + 24)
}

pub(super) fn kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let command = word(m, c.gpr[31].wrapping_add(8))?;
    c.gpr[0] = command;
    branch(c, (command as i32).cmp(&6), command == 6, 0x8022_4480, 12)
}

pub(super) fn is_read(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[0] as i32;
    branch(c, kind.cmp(&3), kind == 3, 0x8022_444c, 8)
}

pub(super) fn other(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[0] as i32;
    branch(c, kind.cmp(&8), kind >= 8, 0x8022_457c, 8)
}

pub(super) fn buffer<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let p = word(m, c.gpr[31].wrapping_add(OFFSET))?;
    c.gpr[3] = p;
    branch(c, (p as i32).cmp(&0), p == 0, TARGET, 12)
}

pub(super) fn translate<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[3] ^ 0x8000_0000;
    Some(TARGET)
}

pub(super) fn read_reply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 16)?;
    m.write_u32(p + 12, c.gpr[0]).unwrap();
    let n = word(m, p + 4).unwrap();
    c.gpr[4] = n;
    branch(c, (n as i32).cmp(&0), n as i32 <= 0, 0x8022_457c, 16)
}

pub(super) fn read_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[31].wrapping_add(12))?;
    call(c, INVALIDATE, c.pc + 8)
}

struct Buffer {
    addr: u32,
    size: u32,
}
impl Buffer {
    fn load(m: &Mem, p: u32) -> Option<Self> {
        Some(Self {
            addr: word(m, p)?,
            size: word(m, p.wrapping_add(4))?,
        })
    }
    fn invalidate(self, c: &mut Cpu, resume: u32) -> Option<u32> {
        c.gpr[3] = self.addr;
        c.gpr[4] = self.size;
        call(c, INVALIDATE, resume)
    }
}

pub(super) fn ioctl<const NULL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(16);
    m.ram(p, 12)?;
    if NULL {
        c.gpr[0] = 0;
    }
    m.write_u32(p + 8, c.gpr[0]).unwrap();
    Buffer::load(m, p)
        .unwrap()
        .invalidate(c, c.pc + if NULL { 20 } else { 16 })
}

pub(super) fn output(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Buffer::load(m, c.gpr[31].wrapping_add(24))?.invalidate(c, c.pc + 12)
}

pub(super) fn vectors(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] ^= 0x8000_0000;
    Some(0x8022_44d0)
}

pub(super) fn waiting<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pending = word(m, c.gpr[13].wrapping_sub(0x4ac8))?;
    c.gpr[0] = pending;
    branch(c, (pending as i32).cmp(&0), pending == 0, TARGET, 12)
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = word(m, c.gpr[31].wrapping_add(32))?;
    c.gpr[0] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8022_45cc, 12)
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x801a_cf80, c.pc + 8)
}

pub(super) fn switch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x801a_cd40, c.pc + 8)
}

pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    let callback = word(m, p.wrapping_add(32))?;
    let code = word(m, p.wrapping_add(4))?;
    let arg = word(m, p.wrapping_add(36))?;
    c.gpr[12] = callback;
    c.gpr[3] = code;
    c.gpr[4] = arg;
    c.ctr = callback;
    call(c, callback & !3, c.pc + 20)
}

pub(super) fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801a_cd40, c.pc + 8)
}

pub(super) fn free(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x5d14))?;
    c.gpr[4] = c.gpr[31];
    call(c, 0x8022_60c0, c.pc + 12)
}

pub(super) fn wake(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(44);
    call(c, 0x801b_5d80, c.pc + 8)
}

pub(super) fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    call(c, READ, c.pc + 8)
}

pub(super) fn profile(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = word(m, c.gpr[31].wrapping_add(8))?;
    c.gpr[3] = c.gpr[31];
    call(c, 0x8022_6410, c.pc + 12)
}
