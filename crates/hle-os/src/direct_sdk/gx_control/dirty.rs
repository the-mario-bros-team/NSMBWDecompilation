//! Submit the dirty flags captured on entry. Each callback and loop
//! iteration retains its original continuation and scheduling boundary.
use super::*;

fn empty(c: &mut Cpu, bits: u32, target: u32, bytes: u32) -> Option<u32> {
    branch(c, (bits as i32).cmp(&0), bits == 0, target, bytes)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = frame_pointer(c, m, 16, state_slot(c))?;
    let flags = gx.wrapping_add(DIRTY);
    m.ram(flags, 4)?;
    push::<16, 30>(c, m)?;
    c.gpr[31] = gx;
    c.gpr[30] = word(m, flags).unwrap();
    c.gpr[0] = c.gpr[30] & 1;
    empty(c, c.gpr[0], 0x801c_5318, 36)
}

pub(super) fn test<const IN: usize, const OUT: usize, const MASK: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[OUT] = c.gpr[IN] & MASK;
    empty(c, c.gpr[OUT], TARGET, 8)
}

pub(super) fn mode<const CONTINUE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let value = word(m, gx.wrapping_add(MODE))?;
    let sent = gx.wrapping_add(2);
    m.ram(sent, 2)?;
    bp(m, value);
    m.write_u16(sent, 0).unwrap();
    c.gpr[4] = DEVICE;
    c.gpr[5] = gx;
    c.gpr[3] = value;
    if CONTINUE {
        c.gpr[0] = c.gpr[30] & 8;
        empty(c, c.gpr[0], 0x801c_5358, 40)
    } else {
        c.gpr[0] = 0;
        Some(c.lr & !3)
    }
}

struct Transfer {
    port: u32,
    command: u8,
}

impl Transfer {
    fn checked(c: &Cpu, m: &Mem) -> Option<Self> {
        let port = c.gpr[3].wrapping_sub(0x8000);
        if port != FIFO {
            m.ram(port, 4)?;
        }
        Some(Self {
            port,
            command: c.gpr[4] as u8,
        })
    }
    fn write(&self, m: &mut Mem, reg: u32, value: u32) {
        m.write_u8(self.port, self.command).unwrap();
        m.write_u32(self.port, reg).unwrap();
        m.write_u32(self.port, value).unwrap();
    }
    // A RAM-backed port can overlap the value loaded after the header.
    fn load(&self, m: &mut Mem, reg: u32, src: u32) -> u32 {
        m.write_u8(self.port, self.command).unwrap();
        m.write_u32(self.port, reg).unwrap();
        let value = word(m, src).unwrap();
        m.write_u32(self.port, value).unwrap();
        value
    }
}

const XF: Transfer = Transfer {
    port: FIFO,
    command: 16,
};
const CHANNELS: u32 = 0x0100_f000;

pub(super) fn color<const INDEX: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let color = word(m, c.gpr[31].wrapping_add(0xa8 + INDEX * 4))?;
    XF.write(m, 0x100a + INDEX, color);
    c.gpr[3] = DEVICE;
    if INDEX == 3 {
        c.gpr[0] = color;
        c.gpr[7] = c.gpr[30] & CHANNELS;
        empty(c, c.gpr[7], TARGET, 40)
    } else {
        c.gpr[0] = c.gpr[4] & (0x200 << INDEX);
        empty(c, c.gpr[0], TARGET, 36)
    }
}

pub(super) fn channels(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = c.gpr[30] & CHANNELS;
    empty(c, c.gpr[7], 0x801c_548c, 12)
}

pub(super) fn register<const TEXTURE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (mask, target) = if TEXTURE {
        c.gpr[6] = 0x1040;
        (c.gpr[8] & 0x0200_0000, 0x801c_54c0)
    } else {
        c.gpr[6] = 0x100e;
        (c.gpr[7] & 0x0100_0000, 0x801c_5448)
    };
    c.gpr[0] = mask;
    empty(c, mask, target, 12)
}

pub(super) fn header<const TEXTURE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = c.gpr[31];
    let mode = word(m, gx.wrapping_add(MODE))?;
    c.gpr[3] = DEVICE;
    c.gpr[4] = 16;
    if TEXTURE {
        XF.write(m, 0x103f, mode & 15);
        c.gpr[0] = 0x103f;
        c.gpr[5] = mode;
        c.gpr[7] = gx;
        c.gpr[8] = (c.gpr[8] >> 16) & 255;
        Some(0x801c_5510)
    } else {
        XF.write(m, 0x1009, (mode >> 4) & 7);
        c.gpr[0] = 0x1009;
        c.gpr[5] = gx;
        c.gpr[7] = (c.gpr[7] >> 12) & 15;
        Some(0x801c_5484)
    }
}

pub(super) fn channel<const SEND: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if SEND {
        let transfer = Transfer::checked(c, m)?;
        let src = c.gpr[5].wrapping_add(0xb8);
        m.ram(src, 4)?;
        c.gpr[0] = transfer.load(m, c.gpr[6], src);
    }
    c.gpr[7] >>= 1;
    c.gpr[5] = c.gpr[5].wrapping_add(4);
    c.gpr[6] = c.gpr[6].wrapping_add(1);
    let mask = c.gpr[7];
    branch(
        c,
        mask.cmp(&0),
        mask != 0,
        0x801c_5460,
        if SEND { 36 } else { 20 },
    )
}

pub(super) fn pending<const R: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bits = c.gpr[R] as i32;
    branch(c, bits.cmp(&0), bits != 0, TARGET, 8)
}

pub(super) fn has_coordinate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[8] & 1;
    c.gpr[5] = c.gpr[6].wrapping_add(16);
    empty(c, c.gpr[0], 0x801c_5504, 12)
}

pub(super) fn coordinate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let transfer = Transfer::checked(c, m)?;
    let source = c.gpr[7].wrapping_add(0xc8);
    let post = c.gpr[7].wrapping_add(0xe8);
    m.ram(source, 4)?;
    m.ram(post, 4)?;
    transfer.load(m, c.gpr[6], source);
    c.gpr[0] = transfer.load(m, c.gpr[5], post);
    c.gpr[8] >>= 1;
    c.gpr[6] = c.gpr[6].wrapping_add(1);
    c.gpr[7] = c.gpr[7].wrapping_add(4);
    let mask = c.gpr[8];
    branch(c, mask.cmp(&0), mask != 0, 0x801c_54d8, 52)
}

pub(super) fn matrix<const INDEX: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = INDEX;
    call(c, 0x801c_9d90, c.pc + 8)
}

pub(super) fn clear<const SENT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dirty = c.gpr[31].wrapping_add(DIRTY);
    m.ram(dirty, 4)?;
    m.ram(c.gpr[1], 24)?;
    if SENT {
        let flag = c.gpr[31].wrapping_add(2);
        m.ram(flag, 2)?;
        m.write_u16(flag, 1).unwrap();
    }
    m.write_u32(dirty, 0).unwrap();
    pop::<16, 30>(c, m)
}
