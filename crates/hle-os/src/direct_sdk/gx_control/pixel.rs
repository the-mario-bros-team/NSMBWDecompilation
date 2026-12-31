//! Pixel-engine register updates and draw-completion synchronization.
use super::*;

const DONE: u32 = 0x4da0;
const PE: u32 = 0x4de8;

fn sda(c: &Cpu, offset: u32) -> u32 {
    c.gpr[13].wrapping_sub(offset)
}

struct PixelEngine {
    base: u32,
}

impl PixelEngine {
    fn checked(m: &Mem, base: u32) -> Option<Self> {
        if base != 0xcc00_1000 {
            m.ram(base, 12)?;
        }
        Some(Self { base })
    }
    fn load(c: &Cpu, m: &Mem) -> Option<Self> {
        Self::checked(m, word(m, sda(c, PE))?)
    }
    fn read(&self, m: &mut Mem, offset: u32) -> u32 {
        m.read_u16(self.base + offset).unwrap().into()
    }
    fn write(&self, m: &mut Mem, offset: u32, value: u32) {
        m.write_u16(self.base + offset, value as u16).unwrap();
    }
    fn acknowledge(&self, m: &mut Mem, bits: u32) {
        let control = self.read(m, 10);
        self.write(m, 10, control | bits);
    }
}

pub(super) fn draw(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    call(c, 0x801b_1140, c.pc + 28)
}

pub(super) fn signal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flags = word(m, gx.wrapping_add(DIRTY))? as i32;
    bp(m, 0x4500_0002);
    c.gpr[5] = DEVICE;
    c.gpr[0] = flags as u32;
    c.gpr[4] = 0x4500_0000;
    c.gpr[29] = gx;
    c.gpr[30] = c.gpr[3];
    branch(c, flags.cmp(&0), flags == 0, 0x801c_4eec, 44)
}

pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, sda(c, DONE), c.gpr[31])?;
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + 12)
}

pub(super) fn lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[29].wrapping_add(2);
    m.ram(dst, 2)?;
    m.write_u16(dst, c.gpr[31] as u16).unwrap();
    call(c, 0x801b_1140, c.pc + 8)
}

pub(super) fn saved(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3];
    Some(0x801c_4f3c)
}

pub(super) fn queue<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = sda(c, 0x4da8);
    call(c, TARGET, c.pc + 8)
}

pub(super) fn waiting(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, sda(c, DONE))?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_4f34, 12)
}

pub(super) fn unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + 8)
}

pub(super) fn alpha(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    let value = (c.gpr[3] << 8) | (c.gpr[4] & 255);
    pe.write(m, 6, value);
    c.gpr[5] = pe.base;
    c.gpr[4] = value;
    Some(c.lr & !3)
}

pub(super) fn read_mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    let value = (c.gpr[3] & 3) | 4;
    pe.write(m, 8, value);
    c.gpr[4] = pe.base;
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn update<const BIT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    let value = (pe.read(m, 2) & !(1 << BIT)) | ((c.gpr[3] & 1) << BIT);
    pe.write(m, 2, value);
    c.gpr[4] = pe.base;
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn blend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    let kind = c.gpr[3] as i32;
    c.gpr[7] = pe.base;
    c.gpr[0] = 0;
    c.gpr[9] = pe.read(m, 2);
    branch(c, kind.cmp(&1), kind == 1, 0x801c_500c, 20)
}

pub(super) fn logic(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[3] as i32;
    branch(c, kind.cmp(&3), kind != 3, 0x801c_5010, 8)
}

struct BlendMode {
    source: u32,
    destination: u32,
    operation: u32,
}

impl BlendMode {
    fn pack(self, prior: u32, flags: u32) -> u32 {
        0x4100_0000
            | (prior & 0x00ff_001c)
            | flags
            | ((self.source & 7) << 8)
            | ((self.destination & 7) << 5)
            | ((self.operation & 15) << 12)
    }
}

pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    let mode = BlendMode {
        source: c.gpr[4],
        destination: c.gpr[5],
        operation: c.gpr[6],
    };
    let subtract = c.gpr[3].wrapping_sub(3).leading_zeros();
    let logic = c.gpr[3].wrapping_sub(2).leading_zeros();
    let flags = (c.gpr[0] & 1) | ((subtract & 32) << 6) | ((logic & 32) >> 4);
    let value = mode.pack(c.gpr[9], flags);
    pe.write(m, 2, value);
    c.gpr[7] = logic;
    c.gpr[8] = subtract;
    c.gpr[9] = value;
    c.gpr[0] = 65;
    c.gpr[3] = pe.base;
    Some(c.lr & !3)
}

pub(super) fn destination(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    let value = ((c.gpr[3] & 1) << 8) | (c.gpr[4] & 255);
    pe.write(m, 4, value);
    c.gpr[5] = pe.base;
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn depth(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    let value = (c.gpr[3] & 1) | ((c.gpr[4] & 7) << 1) | ((c.gpr[5] & 1) << 4);
    pe.write(m, 0, value);
    c.gpr[6] = pe.base;
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn interrupt(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = frame_pointer(c, m, 736, sda(c, PE))?;
    let pe = PixelEngine::checked(m, base)?;
    let callback = sda(c, 0x4d9c);
    let flag = sda(c, DONE);
    m.ram(callback, 4)?;
    m.ram(flag, 1)?;
    push::<736, 31>(c, m)?;
    pe.acknowledge(m, 8);
    let handler = word(m, callback).unwrap() as i32;
    m.write_u8(flag, 1).unwrap();
    c.gpr[0] = handler as u32;
    c.gpr[3] = 1;
    c.gpr[31] = c.gpr[4];
    c.gpr[5] = base;
    branch(c, handler.cmp(&0), handler == 0, 0x801c_5264, 56)
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[3] = 18;
    c.gpr[4] = 0x801c_5120;
    call(c, 0x801b_11b0, c.pc + 28)
}

pub(super) fn handler(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 19;
    c.gpr[4] = 0x801c_5200;
    call(c, 0x801b_11b0, c.pc + 16)
}

pub(super) fn unmask<const MASK: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = MASK;
    call(c, 0x801b_1590, c.pc + 8)
}

pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pe = PixelEngine::load(c, m)?;
    m.ram(c.gpr[1].wrapping_add(20), 4)?;
    pe.acknowledge(m, 15);
    c.gpr[3] = pe.base;
    finish::<16>(c, m)
}
