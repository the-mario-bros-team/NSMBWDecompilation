//! VI initialization and filter coefficient publication.
use super::*;

const FILTER: u32 = 0x8034_0254;
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = get(c, m, 0x6118)?;
    call(c, 0x801a_b1c0, c.pc + 8)
}
pub(super) fn enabled(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, 0x4ec0), 1)?;
    let value = Registers(VI).read(m, 2) & 1;
    c.gpr[0] = value;
    c.gpr[3] = DEVICE;
    branch(c, value.cmp(&0), value != 0, 0x801b_c7e8, 24)
}
pub(super) fn setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x801b_c5a0, c.pc + 8)
}
struct Coefficients {
    low: u32,
    high: u32,
}
impl Coefficients {
    fn read(m: &Mem, addr: u32) -> Self {
        Self {
            low: half(m, addr).unwrap().into(),
            high: half(m, addr + 2).unwrap().into(),
        }
    }
    fn packed(&self) -> u32 {
        self.low | (self.high << 8)
    }
    fn split(&self) -> u32 {
        self.low | ((self.high << 10) & 0xfc00)
    }
    fn continuation(&self, third: u16) -> u32 {
        (self.high >> 6) | (u32::from(third) << 4)
    }
}

pub(super) fn coefficients(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    check_words(
        c,
        m,
        &[
            COUNT, 0x4e84, 0x4e88, 0x4e74, 0x4e78, 0x4e90, 0x4e80, 0x4e18, 0x4e1c,
        ],
    )?;
    m.ram(FILTER, 12)?;
    write(c, m, COUNT, 0);
    let a = Coefficients::read(m, FILTER);
    for off in [
        0x4e84, 0x4e88, 0x4e74, 0x4e78, 0x4e90, 0x4e80, 0x4e18, 0x4e1c,
    ] {
        write(c, m, off, 0);
    }
    let regs = Registers(VI);
    regs.write(m, 0x4e, a.split());
    regs.write(m, 0x4c, a.continuation(half(m, FILTER + 4).unwrap()));
    let b = Coefficients::read(m, FILTER + 6);
    regs.write(m, 0x52, b.split());
    c.gpr[0] = b.continuation(half(m, FILTER + 10).unwrap());
    c.gpr[3] = FILTER;
    c.gpr[4] = b.high >> 6;
    c.gpr[5] = b.low;
    c.gpr[6] = a.high;
    c.gpr[29] = 0;
    c.gpr[30] = DEVICE;
    carry(c, false);
    Some(c.pc + 128)
}
pub(super) fn middle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    m.ram(addr, 34)?;
    let regs = Registers::checked(m, c.gpr[30], 0x50, 0x5e)?;
    regs.write(m, 0x50, c.gpr[0]);
    let pair = Coefficients::read(m, addr + 12);
    regs.write(m, 0x56, pair.split());
    regs.write(m, 0x54, pair.continuation(half(m, addr + 16).unwrap()));
    for (off, dest) in [(18, 0x5a), (22, 0x58), (26, 0x5e), (30, 0x5c)] {
        let pair = Coefficients::read(m, addr + off);
        regs.write(m, dest, pair.packed());
        c.gpr[4] = pair.packed();
        c.gpr[5] = pair.low;
    }
    c.gpr[0] = 640;
    carry(c, false);
    Some(c.pc + 128)
}
pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    m.ram(addr, 50)?;
    let regs = Registers::checked(m, c.gpr[30], 0x60, 0x70)?;
    for (off, dest) in [(34, 0x62), (38, 0x60), (42, 0x66), (46, 0x64)] {
        let pair = Coefficients::read(m, addr + off);
        regs.write(m, dest, pair.packed());
        c.gpr[3] = pair.packed();
        c.gpr[4] = pair.high;
        c.gpr[5] = pair.low;
    }
    regs.write(m, 0x70, c.gpr[0]);
    call(c, 0x801d_d230, c.pc + 88)
}
pub(super) fn offsets(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = sda(c, 0x4e94);
    m.ram(dst, 4)?;
    m.ram(BOOT, 4)?;
    let regs = Registers::checked(m, c.gpr[30], 2, 2)?;
    let lines = c.gpr[3] as i8 as i32 as u32;
    m.write_u16(dst, lines as u16).unwrap();
    m.write_u16(dst + 2, c.gpr[29] as u16).unwrap();
    c.gpr[24] = word(m, BOOT).unwrap();
    c.gpr[29] = regs.read(m, 2);
    c.gpr[0] = lines;
    c.gpr[3] = 0x8000_0000;
    call(c, 0x801b_1140, c.pc + 28)
}
pub(super) fn clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bit = Registers::checked(m, c.gpr[30], 0x6c, 0x6c)?.read(m, 0x6c) & 1;
    c.gpr[0] = bit;
    branch(c, bit.cmp(&1), bit != 1, 0x801b_c974, 16)
}
pub(super) fn field(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bit = (Registers::checked(m, c.gpr[30], 2, 2)?.read(m, 2) >> 2) & 1;
    c.gpr[4] = bit;
    c.gpr[0] = bit.wrapping_neg();
    c.gpr[27] = bit;
    call(c, 0x801b_1180, c.pc + 24)
}
pub(super) fn display(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let format = (c.gpr[29] >> 8) & 3;
    let boot = c.gpr[24];
    m.ram(DISPLAY + 36, 8)?;
    m.write_u32(DISPLAY + 36, c.gpr[27]).unwrap();
    m.write_u32(DISPLAY + 40, format).unwrap();
    c.gpr[3] = DISPLAY;
    c.gpr[0] = format;
    branch(c, boot.cmp(&5), boot == 5, 0x801b_c9b8, 28)
}
pub(super) fn lookup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let format = word(m, DISPLAY + 40)?;
    let field = word(m, DISPLAY + 36)?;
    let diff = format.wrapping_sub(3);
    let sign = !(diff | diff.wrapping_neg());
    carry(c, sign >> 31 != 0 && sign & 0x7fff_ffff != 0);
    let code = if format == 3 { 0 } else { format };
    c.gpr[30] = 0x8039_0000;
    c.gpr[31] = DISPLAY;
    c.gpr[5] = format;
    c.gpr[0] = field;
    c.gpr[4] = diff;
    c.gpr[3] = (code << 2).wrapping_add(field);
    call(c, 0x801b_c480, c.pc + 48)
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    check_words(c, m, &[CALLBACK, 0x4e44])?;
    let regs = Registers(VI);
    for off in [0x30, 0x34] {
        let pending = regs.read(m, off) & 0x7fff;
        regs.write(m, off, pending);
        c.gpr[0] = pending;
    }
    write(c, m, CALLBACK, c.gpr[29]);
    write(c, m, 0x4e44, c.gpr[29]);
    c.gpr[5] = DEVICE;
    c.gpr[4] = 0x801b_bbd0;
    c.gpr[3] = 24;
    call(c, 0x801b_11b0, c.pc + 52)
}
pub(super) fn unmask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 128;
    call(c, 0x801b_1590, c.pc + 8)
}
pub(super) fn shutdown(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8034_0340;
    call(c, 0x801b_32d0, c.pc + 12)
}
pub(super) fn timers(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = get(c, m, 0x4e20)?;
    let initial = [
        (0x4eb0, 18000),
        (0x4eac, 18000),
        (0x4ea8, 108000),
        (0x4ea4, 0),
        (0x4ea0, 0),
        (0x4e28, 0),
        (0x4eb4, 1),
        (0x4e9c, 0),
    ];
    for (off, _) in initial {
        m.ram(sda(c, off), 4)?;
    }
    for (off, v) in initial {
        write(c, m, off, v);
    }
    c.gpr[3] = 0;
    c.gpr[4] = 18000;
    c.gpr[0] = value;
    c.gpr[27] = 1;
    call(c, 0x801d_d3f0, c.pc + 64)
}
pub(super) fn check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let byte = c.gpr[3] & 255;
    c.gpr[0] = byte;
    branch(c, byte.cmp(&0), byte != 0, 0x801b_ccbc, 8)
}
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let previous = get(c, m, 0x4e24)?;
    store(m, sda(c, 0x4e20), 0)?;
    write(c, m, 0x4e24, 0);
    c.gpr[27] = 0;
    c.gpr[0] = 0;
    c.gpr[3] = previous;
    call(c, 0x801c_0020, c.pc + 24)
}
