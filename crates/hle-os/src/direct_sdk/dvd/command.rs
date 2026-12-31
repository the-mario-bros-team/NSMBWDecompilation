//! Checked command and completion ring operations. Input and output
//! buffers remain guest addresses passed to the existing IOS handler.
use super::*;

// Some guest stores can change the very next address calculation. Track
// an owned big-endian word through those stores without mutating RAM.
// Compare backing bytes rather than guest addresses to include mirrors.
struct PendingWord {
    address: u32,
    value: u32,
}

impl PendingWord {
    fn load(m: &Mem, address: u32) -> Option<Self> {
        Some(Self {
            address,
            value: word(m, address)?,
        })
    }
    fn overlay(&mut self, m: &Mem, address: u32, data: &[u8]) -> Option<()> {
        let field = m.ram(self.address, 4)?;
        let dest = m.ram(address, data.len())?;
        let mut bytes = self.value.to_be_bytes();
        for (i, b) in dest.iter().enumerate() {
            if let Some(j) = field.iter().position(|p| std::ptr::eq(p, b)) {
                bytes[j] = data[i];
            }
        }
        self.value = u32::from_be_bytes(bytes);
        Some(())
    }
}

struct Context {
    index: u32,
    offset: u32,
    address: u32,
}

impl Context {
    fn at(index: u32) -> Self {
        let offset = index.wrapping_mul(STRIDE);
        Self {
            index,
            offset,
            address: CONTEXTS.wrapping_add(offset),
        }
    }

    fn active(&self) -> u32 {
        self.address.wrapping_add(8)
    }

    // Caller checked both accesses, including all preceding stores.
    fn probe<const BASE: usize>(
        &self,
        c: &mut Cpu,
        m: &mut Mem,
        flag: usize,
        target: u32,
        next: u32,
    ) -> Option<u32> {
        m.write_u8(sda(c, BUSY), 1).unwrap();
        let active = byte(m, self.active()).unwrap();
        c.gpr[BASE - 1] = active;
        c.gpr[BASE] = self.address;
        c.gpr[BASE + 1] = CONTEXTS;
        c.gpr[BASE + 2] = self.offset;
        c.gpr[flag] = 1;
        let used = u32::from(active != 0);
        c.gpr[0] = used;
        branch(c, used.cmp(&1), used == 0, target, next)
    }
}

pub(super) fn inquiry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let mut index = PendingWord::load(m, sda(c, CONTEXT_INDEX))?;
    // The inline frame save precedes the context index load.
    for (addr, value) in [
        (top.wrapping_sub(16), top),
        (top.wrapping_add(4), c.lr),
        (top.wrapping_sub(4), c.gpr[31]),
        (top.wrapping_sub(8), c.gpr[30]),
    ] {
        index.overlay(m, addr, &value.to_be_bytes())?;
    }
    let ctx = Context::at(index.value);
    m.ram(sda(c, BUSY), 1)?;
    m.ram(ctx.active(), 1)?;
    push::<16, 30>(c, m)?;
    c.gpr[31] = MESSAGES;
    c.gpr[9] = ctx.index;
    ctx.probe::<6>(c, m, 10, 0x801d_24e4, 80)
}

pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let low = c.gpr[3] & 31;
    c.gpr[0] = low;
    c.gpr[31] = MESSAGES;
    branch(c, low.cmp(&0), low == 0, 0x801d_2f58, 36)
}

pub(super) fn read_context(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctx = Context::at(word(m, sda(c, CONTEXT_INDEX))?);
    m.ram(sda(c, BUSY), 1)?;
    m.ram(ctx.active(), 1)?;
    c.gpr[11] = ctx.index;
    ctx.probe::<8>(c, m, 12, 0x801d_2fac, 52)
}

pub(super) fn cover(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = sda(c, COMMAND_INDEX);
    m.ram(index, 4)?;
    push::<16, 30>(c, m)?;
    let previous = word(m, index).unwrap();
    let next = previous.wrapping_add(1);
    m.write_u32(index, next).unwrap();
    c.gpr[0] = next;
    c.gpr[31] = MESSAGES;
    c.gpr[4] = previous;
    branch(c, (next as i32).cmp(&4), (next as i32) < 4, 0x801d_3738, 48)
}

pub(super) fn cover_context(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = word(m, sda(c, COMMANDS))?;
    let tag = base.wrapping_add(c.gpr[0] << 5);
    let mut index = PendingWord::load(m, sda(c, CONTEXT_INDEX))?;
    index.overlay(m, tag, &[CLEAR as u8])?;
    let ctx = Context::at(index.value);
    m.ram(sda(c, BUSY), 1)?;
    m.ram(ctx.active(), 1)?;
    m.write_u8(tag, CLEAR as u8).unwrap();
    c.gpr[4] = ctx.index;
    ctx.probe::<6>(c, m, 9, 0x801d_379c, 68)
}

// Each entry point uses different live registers for the callback,
// in-use flag and cursor. The indexed and direct stores can alias.
pub(super) fn claim<
    const BASE: usize,
    const CALLBACK_REG: usize,
    const FLAG: usize,
    const INDEX: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let callback = c.gpr[BASE + 1].wrapping_add(c.gpr[BASE + 2]);
    let state = c.gpr[BASE].wrapping_add(4);
    let cursor = sda(c, CONTEXT_INDEX);
    let next = c.gpr[INDEX].wrapping_add(1);
    m.ram(state, 5)?;
    m.ram(cursor, 4)?;
    store(m, callback, c.gpr[CALLBACK_REG])?;
    m.write_u32(state, c.gpr[FLAG]).unwrap();
    m.write_u8(state + 4, c.gpr[FLAG] as u8).unwrap();
    m.write_u32(cursor, next).unwrap();
    c.gpr[0] = next;
    branch(c, (next as i32).cmp(&4), (next as i32) < 4, c.pc + 36, 28)
}

pub(super) fn advance<const IS_READ: bool, const WRAP: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let addr = sda(c, COMMAND_INDEX);
    let previous = word(m, addr)?;
    let next = previous.wrapping_add(1);
    let base = if IS_READ { 6 } else { 4 };
    let ctx = Context::at(c.gpr[base + 5]);
    if IS_READ {
        let count = sda(c, LAST_READ);
        m.ram(count, 4)?;
        if WRAP {
            store(m, sda(c, CONTEXT_INDEX), 0)?;
        }
        m.write_u32(count, c.gpr[4]).unwrap();
    }
    m.write_u32(addr, next).unwrap();
    c.gpr[base] = previous;
    c.gpr[base + 1] = CONTEXTS;
    c.gpr[base + 2] = ctx.offset;
    c.gpr[0] = next;
    c.gpr[30] = ctx.address;
    let target = if IS_READ { 0x801d_3020 } else { 0x801d_2554 };
    compare(c, (next as i32).cmp(&4));
    Some(if (next as i32) < 4 {
        target
    } else {
        target - 8
    })
}

struct CommandRing {
    base: PendingWord,
    index: PendingWord,
}

impl CommandRing {
    fn slot(&self) -> u32 {
        self.base.value.wrapping_add(self.index.value << 5)
    }
    fn overlay(&mut self, m: &Mem, addr: u32, data: &[u8]) -> Option<()> {
        self.base.overlay(m, addr, data)?;
        self.index.overlay(m, addr, data)
    }
}

struct ReadCommand {
    tag: u32,
    length: u32,
    offset: u32,
}

impl ReadCommand {
    // The first slot uses the live argument. The remaining two use
    // independent reloads that can be redirected by the earlier stores.
    fn plan(c: &Cpu, m: &Mem, wrap: bool) -> Option<Self> {
        let mut ring = CommandRing {
            base: PendingWord::load(m, sda(c, COMMANDS))?,
            index: PendingWord::load(m, sda(c, COMMAND_INDEX))?,
        };
        let tag = if wrap {
            ring.index.value = 0;
            ring.base.value
        } else {
            ring.base.value.wrapping_add(c.gpr[0] << 5)
        };
        ring.overlay(m, tag, &[READ as u8])?;
        let length = ring.slot().wrapping_add(4);
        ring.overlay(m, length, &c.gpr[4].to_be_bytes())?;
        let offset = ring.slot().wrapping_add(8);
        m.ram(offset, 4)?;
        Some(Self {
            tag,
            length,
            offset,
        })
    }
}

pub(super) fn submit<const OP: u32, const WRAP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = sda(c, COMMAND_INDEX);
    let table = sda(c, COMMANDS);
    let handle = sda(c, HANDLE);
    m.ram(index, 4)?;
    m.ram(handle, 4)?;
    let base = word(m, table)?;
    let output = c.gpr[3];
    let length = c.gpr[4];
    if OP == READ {
        let cmd = ReadCommand::plan(c, m, WRAP)?;
        if WRAP {
            m.write_u32(index, 0).unwrap();
        }
        m.write_u8(cmd.tag, READ as u8).unwrap();
        m.write_u32(cmd.length, length).unwrap();
        m.write_u32(cmd.offset, c.gpr[5]).unwrap();
    } else if OP == INQUIRY {
        put(m, base.wrapping_add(c.gpr[0] << 5), INQUIRY)?;
    } else {
        c.gpr[30] = Context::at(c.gpr[4]).address;
    }
    // IOS receives the final slot and device handle, after all writes.
    let offset = word(m, index).unwrap() << 5;
    let slot = word(m, table).unwrap().wrapping_add(offset);
    c.gpr[0] = offset;
    c.gpr[3] = word(m, handle).unwrap();
    c.gpr[4] = OP;
    c.gpr[5] = slot;
    c.gpr[6] = STRIDE;
    c.gpr[7] = if OP == CLEAR { 0 } else { output };
    c.gpr[8] = match OP {
        READ => length,
        INQUIRY => STRIDE,
        _ => 0,
    };
    c.gpr[9] = COMPLETION;
    c.gpr[10] = c.gpr[30];
    let resume = if OP == READ { 0x801d_308c } else { c.pc + 68 };
    call(c, 0x8022_5500, resume)
}

pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = pop::<16, 30>(c, m)?;
    c.gpr[3] = 1;
    Some(target)
}

pub(super) fn ack(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(c.lr & !3)
}
