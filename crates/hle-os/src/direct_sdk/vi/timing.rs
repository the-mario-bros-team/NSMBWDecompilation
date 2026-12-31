//! Timing lookup, VI reset and field timing registers.
use super::*;

pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[3];
    branch(c, mode.cmp(&34), mode > 34, 0x801b_c590, 8)
}
pub(super) fn record(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8034_00b0;
    Some(c.lr & !3)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = c.gpr[3];
    m.ram(BOOT, 4)?;
    push::<32, 30>(c, m)?;
    m.write_u32(BOOT, mode >> 2).unwrap();
    c.gpr[31] = mode & 3;
    c.gpr[30] = mode >> 2;
    c.gpr[4] = 0x8000_0000;
    call(c, 0x801b_c480, c.pc + 40)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(8);
    m.ram(addr, 4)?;
    Registers(VI).write(m, 2, 2);
    m.write_u32(addr, 0).unwrap();
    c.gpr[4] = DEVICE;
    c.gpr[0] = 0;
    Some(0x801b_c5ec)
}
pub(super) fn settle<const STEP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(8);
    let mut ticks = word(m, addr)?;
    if STEP {
        c.gpr[4] = ticks;
        ticks = ticks.wrapping_add(1);
        m.write_u32(addr, ticks).unwrap();
    }
    c.gpr[0] = ticks;
    compare(c, ticks.cmp(&1000));
    Some(if ticks < 1000 {
        0x801b_c5e0
    } else {
        0x801b_c5f8
    })
}

struct Horizontal {
    width: u16,
    sync: u16,
    start: u8,
    end: u8,
    blank: u16,
}
impl Horizontal {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        let data = m.ram(addr.wrapping_add(26), 8)?;
        Some(Self {
            width: u16::from_be_bytes([data[0], data[1]]),
            sync: u16::from_be_bytes([data[3], data[4]]),
            start: data[2],
            end: data[5],
            blank: u16::from_be_bytes([data[6], data[7]]),
        })
    }
}
pub(super) fn horizontal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let timing = Horizontal::read(m, c.gpr[3])?;
    let flag = get(c, m, 0x4e48)?;
    let regs = Registers(VI);
    regs.write(m, 2, 0);
    regs.write(m, 6, timing.width.into());
    regs.write(m, 4, timing.sync.into());
    regs.write(
        m,
        10,
        u32::from(timing.start) | (u32::from(timing.end) << 7),
    );
    regs.write(m, 8, u32::from(timing.blank) << 1);
    c.gpr[5] = DEVICE;
    c.gpr[0] = flag;
    c.gpr[4] = timing.start.into();
    branch(c, (flag as i32).cmp(&0), flag != 0, 0x801b_c65c, 80)
}
pub(super) fn vertical(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    m.ram(addr, 38)?;
    let bank = Registers::checked(m, c.gpr[5], 0x72, 0x74)?;
    bank.write(m, 0x72, byte(m, addr + 34).unwrap() | 0x8000);
    bank.write(m, 0x74, half(m, addr + 36).unwrap().into());
    let regs = Registers(VI);
    regs.write(m, 0, byte(m, addr).unwrap());
    let width = u32::from(half(m, addr + 2).unwrap()) * 2;
    let lines = |off| {
        width
            .wrapping_add(u32::from(half(m, addr + off).unwrap()))
            .wrapping_sub(2)
    };
    let first = lines(4);
    let second = lines(6);
    regs.write(m, 14, first);
    regs.write(m, 12, u32::from(half(m, addr + 8).unwrap()) + 2);
    let format = c.gpr[30];
    c.gpr[0] = if (1..=3).contains(&format) { format } else { 0 };
    c.gpr[4..11].copy_from_slice(&[DEVICE, second, 0x1001, 1, 0x2828, width, width]);
    carry(c, false);
    compare(c, c.gpr[31].cmp(&1));
    Some(c.pc + 128)
}
struct Burst {
    delay: u16,
    width: u8,
}
impl Burst {
    fn read(m: &Mem, addr: u32, i: u32) -> Self {
        Self {
            delay: half(m, addr + 16 + i * 2).unwrap(),
            width: byte(m, addr + 12 + i).unwrap() as u8,
        }
    }
    fn packed(&self) -> u32 {
        u32::from(self.width) | (u32::from(self.delay) << 5)
    }
}
pub(super) fn blanking(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    m.ram(addr, 28)?;
    let bank = Registers::checked(m, c.gpr[4], 0x10, 0x48)?;
    bank.write(m, 0x12, c.gpr[5]);
    bank.write(m, 0x10, u32::from(half(m, addr + 10).unwrap()) + 2);
    for (index, dst) in [(0, 0x16), (2, 0x14), (1, 0x1a), (3, 0x18)] {
        let burst = Burst::read(m, addr, index);
        bank.write(m, dst, burst.packed());
        c.gpr[9] = burst.width.into();
    }
    bank.write(m, 0x48, c.gpr[8]);
    bank.write(m, 0x36, c.gpr[7]);
    bank.write(m, 0x34, c.gpr[6]);
    c.gpr[5] = u32::from(half(m, addr + 24).unwrap() >> 1) + 1;
    c.gpr[3] = u32::from(half(m, addr + 26).unwrap()) + 1;
    Some(c.pc + 128)
}
pub(super) fn interrupt(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let regs = Registers::checked(m, c.gpr[4], 0x30, 0x32)?;
    regs.write(m, 0x32, c.gpr[3]);
    c.gpr[5] &= 65535;
    c.gpr[3] = c.gpr[5] | 0x1000;
    regs.write(m, 0x30, c.gpr[3]);
    Some(if c.cr & 0x4000_0000 != 0 {
        0x801b_c778
    } else {
        0x801b_c75c
    })
}
pub(super) fn control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let regs = Registers::checked(m, c.gpr[4], 2, 0x6c)?;
    c.gpr[3] = (c.gpr[0] << 8) | 1 | ((c.gpr[31] & 1) << 2);
    c.gpr[0] = 0;
    regs.write(m, 2, c.gpr[3]);
    regs.write(m, 0x6c, 0);
    Some(0x801b_c788)
}
