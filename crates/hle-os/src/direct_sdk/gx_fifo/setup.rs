//! FIFO installation. Check every pointer before touching the device.
use super::*;

struct Fifo {
    start: u32,
    end: u32,
    capacity: u32,
    high: u32,
    low: u32,
    read: u32,
    write: u32,
    count: u32,
}

impl Fifo {
    // The flag word moves first. A mirrored source may observe that store.
    fn install(m: &mut Mem, src: u32, dst: u32) -> Option<Self> {
        m.ram(src, 36)?;
        m.ram(dst, 36)?;
        let flags = word(m, src + 32)?;
        m.write_u32(dst + 32, flags).unwrap();
        let load = |off| word(m, src + off).unwrap();
        Some(Self {
            start: load(0),
            end: load(4),
            capacity: load(8),
            high: load(12),
            low: load(16),
            read: load(20),
            write: load(24),
            count: load(28),
        })
    }

    fn body(&self, m: &mut Mem, dst: u32) {
        for (index, value) in [
            self.end,
            self.capacity,
            self.high,
            self.low,
            self.read,
            self.write,
            self.count,
        ]
        .into_iter()
        .enumerate()
        {
            m.write_u32(dst + 4 + index as u32 * 4, value).unwrap();
        }
    }
}

// Check physical byte ranges so cached and uncached aliases agree. If a
// write could redirect a later pointer load, retry the original block.
fn stable(m: &Mem, slot: u32, writes: &[(u32, usize)]) -> Option<u32> {
    let ptr = m.ram(slot, 4)?.as_ptr_range();
    for &(addr, len) in writes {
        let dst = m.ram(addr, len)?.as_ptr_range();
        if dst.start < ptr.end && ptr.start < dst.end {
            return None;
        }
    }
    word(m, slot)
}

fn cp_window(c: &Cpu, m: &Mem, changes: &[(u32, usize)]) -> Option<u32> {
    let slot = sda(c, 0x4dec);
    let addr = stable(m, slot, changes)?;
    if addr != CP {
        stable(m, slot, &[(addr, 60)])?;
    }
    Some(addr)
}

fn device(m: &mut Mem, cp: u32, reg: u32, value: u32) {
    m.write_u16(cp + reg, value as u16).unwrap();
}

fn state(c: &Cpu, m: &Mem) -> Option<u32> {
    let gx = word(m, c.gpr[2].wrapping_sub(0x4ef8))?;
    m.ram(gx, 20)?;
    Some(gx)
}

fn control(m: &mut Mem, cp: u32, gx: u32, clear: u32, set: u32) -> u32 {
    let next = (word(m, gx + 8).unwrap() & !clear) | set;
    m.write_u32(gx + 8, next).unwrap();
    device(m, cp, 2, next);
    next
}

fn clear_status(m: &mut Mem, cp: u32, gx: u32) {
    let next = word(m, gx + 16).unwrap() | 3;
    m.write_u32(gx + 16, next).unwrap();
    device(m, cp, 4, next);
}

pub(super) fn lock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 8)
}

pub(super) fn unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + 8)
}

pub(super) fn cpu_arg(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3];
    let address = c.gpr[27] as i32;
    branch(c, address.cmp(&0), address != 0, 0x801c_2ebc, 12)
}

pub(super) fn cpu_copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, CPU_SET);
    m.ram(flag, 1)?;
    let fifo = Fifo::install(m, c.gpr[27], CPU)?;
    m.write_u32(CPU, fifo.start).unwrap();
    fifo.body(m, CPU);
    m.write_u8(flag, 1).unwrap();
    m.write_u8(CPU + 33, 1).unwrap();
    c.gpr[28] = BASE;
    c.gpr[29] = 1;
    c.gpr[31] = CPU;
    c.gpr[0] = fifo.count;
    c.gpr[3..10].copy_from_slice(&[
        fifo.write,
        fifo.read,
        fifo.low,
        fifo.high,
        fifo.capacity,
        fifo.end,
        fifo.start,
    ]);
    call(c, 0x801c_2d70, c.pc + 96)
}

pub(super) fn linked<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let link = c.gpr[3] & 255;
    c.gpr[0] = link;
    branch(c, link.cmp(&0), link == 0, TARGET, 8)
}

// Only preflight register pointers that are read again after a store.
// Keep separate loads for the buffer fields in case a RAM mirror overlaps.
fn load_pi(c: &Cpu, m: &Mem, cp: u32, gx: u32, changes: &[(u32, usize)]) -> Option<u32> {
    let slot = sda(c, 0x4df0);
    let pi = stable(m, slot, changes)?;
    if pi != PI {
        stable(m, slot, &[(pi, 24)])?;
        stable(m, sda(c, 0x4dec), &[(pi, 24)])?;
    }
    if cp != CP {
        stable(m, slot, &[(cp, 60)])?;
    }
    stable(m, slot, &[(gx, 20)])?;
    Some(pi)
}

fn program_pi(m: &mut Mem, pi: u32, start: u32, record: u32) -> u32 {
    m.write_u32(pi + 12, start & 0x3fff_ffff).unwrap();
    let end = word(m, record + 4).unwrap();
    m.write_u32(pi + 16, end & 0x3fff_ffff).unwrap();
    let write = word(m, record + 24).unwrap();
    m.write_u32(pi + 20, write & WRITE_MASK).unwrap();
    write
}

pub(super) fn cpu_link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, LINK);
    let record = c.gpr[31];
    let start = c.gpr[28].wrapping_add(0x224);
    m.ram(start, 4)?;
    m.ram(record, 35)?;
    let changes = [(flag, 1), (record + 34, 1)];
    let gx = stable(m, c.gpr[2].wrapping_sub(0x4ef8), &changes)?;
    m.ram(gx, 20)?;
    let cp = cp_window(c, m, &[(flag, 1), (record + 34, 1), (gx, 20)])?;
    let pi = load_pi(c, m, cp, gx, &changes)?;
    // The start address is already in a register before the flag stores.
    let first = word(m, start)?;
    m.write_u8(flag, c.gpr[29] as u8).unwrap();
    m.write_u8(record + 34, c.gpr[29] as u8).unwrap();
    let write = program_pi(m, pi, first, record);
    clear_status(m, cp, gx);
    control(m, cp, gx, 8, 4);
    c.gpr[0] = control(m, cp, gx, 0, 16);
    c.gpr[3] = cp;
    c.gpr[4] = write;
    c.gpr[5] = gx;
    Some(c.pc + 128)
}

pub(super) fn unlink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, sda(c, LINK))?;
    put(m, c.gpr[31].wrapping_add(34), 0)?;
    c.gpr[0] = flag;
    c.gpr[4] = 0;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_2fd8, 20)
}

pub(super) fn cpu_detach<const LINKED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, LINK);
    let gx = state(c, m)?;
    let changes = [(gx, 20), (flag, 1)];
    let cp = cp_window(c, m, &changes)?;
    let pi = load_pi(c, m, cp, gx, &changes)?;
    m.ram(CPU, 28)?;
    if LINKED {
        let slot = c.gpr[2].wrapping_sub(0x4ef8);
        stable(m, slot, &changes)?;
        if cp != CP {
            stable(m, slot, &[(cp, 60)])?;
        }
        control(m, cp, gx, 16, 0);
        m.write_u8(flag, c.gpr[4] as u8).unwrap();
    }
    c.gpr[6] = control(m, cp, gx, 12, 0);
    let write = program_pi(m, pi, word(m, CPU).unwrap(), CPU);
    c.gpr[0] = write & WRITE_MASK;
    c.gpr[3] = pi;
    c.gpr[4] = write;
    c.gpr[5] = CPU;
    c.gpr[7] = gx;
    call(c, 0x801a_9b90, c.pc + if LINKED { 116 } else { 88 })
}

pub(super) fn disable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let cp = cp_window(c, m, &[(gx, 20)])?;
    control(m, cp, gx, 1, 0);
    c.gpr[0] = control(m, cp, gx, 12, 0);
    c.gpr[4] = cp;
    c.gpr[29] = gx;
    c.gpr[28] = c.gpr[3];
    let address = c.gpr[27] as i32;
    branch(c, address.cmp(&0), address != 0, 0x801c_30dc, 56)
}

pub(super) fn gpu_copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, GPU_SET);
    let cp = cp_window(c, m, &[(GPU, 36), (flag, 1)])?;
    let fifo = Fifo::install(m, c.gpr[27], GPU)?;
    fifo.body(m, GPU);
    m.write_u8(flag, 1).unwrap();
    m.write_u8(GPU + 34, 1).unwrap();
    m.write_u32(GPU, fifo.start).unwrap();
    device(m, cp, 32, fifo.start);
    device(m, cp, 36, word(m, GPU + 4).unwrap());
    let count = word(m, GPU + 28).unwrap();
    device(m, cp, 48, count);
    c.gpr[0] = count;
    c.gpr[3..11].copy_from_slice(&[
        BASE,
        cp,
        fifo.write,
        fifo.read,
        fifo.low,
        fifo.high,
        fifo.capacity,
        fifo.start,
    ]);
    c.gpr[31] = 1;
    c.gpr[30] = GPU;
    Some(c.pc + 128)
}

pub(super) fn pointers(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let record = c.gpr[30];
    let base = c.gpr[3].wrapping_add(0x200);
    m.ram(record, 32)?;
    m.ram(base, 4)?;
    let first = window(m, c.gpr[4], CP)?;
    let cp = if first == CP {
        cp_window(c, m, &[])?
    } else {
        cp_window(c, m, &[(first, 60)])?
    };
    device(m, first, 52, word(m, record + 24).unwrap());
    for (reg, off) in [(56, 20), (40, 12), (44, 16)] {
        device(m, cp, reg, word(m, record + off).unwrap());
    }
    device(m, cp, 34, (word(m, base).unwrap() >> 16) & 0x3fff);
    device(m, cp, 38, (word(m, record + 4).unwrap() >> 16) & 0x3fff);
    let count = word(m, record + 28).unwrap();
    device(m, cp, 50, count >> 16);
    for (reg, off) in [(54, 24), (58, 20)] {
        device(m, cp, reg, (word(m, record + off).unwrap() >> 16) & 0x3fff);
    }
    // Arithmetic shift of the signed count sets CA on lost one bits.
    let carry = (count as i32) < 0 && count & 0xffff != 0;
    c.xer = (c.xer & !guest_cpu::XER_CA) | (u32::from(carry) << 29);
    c.gpr[0] = word(m, record + 12).unwrap();
    c.gpr[4] = cp;
    c.gpr[3] = cp;
    Some(c.pc + 128)
}

pub(super) fn limits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cp = cp_window(c, m, &[])?;
    let low = c.gpr[30].wrapping_add(16);
    m.ram(low, 4)?;
    device(m, cp, 42, c.gpr[0] >> 16);
    c.gpr[0] = word(m, low).unwrap() >> 16;
    device(m, cp, 46, c.gpr[0]);
    c.gpr[3] = cp;
    call(c, 0x801a_9b90, c.pc + 32)
}

pub(super) fn gpu_link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, LINK);
    let dest = c.gpr[30].wrapping_add(33);
    let gx = c.gpr[29];
    let cp = cp_window(c, m, &[(flag, 1), (dest, 1), (gx, 12)])?;
    m.write_u8(flag, c.gpr[31] as u8).unwrap();
    m.write_u8(dest, c.gpr[31] as u8).unwrap();
    control(m, cp, gx, 8, 4);
    c.gpr[0] = control(m, cp, gx, 0, 16);
    c.gpr[3] = cp;
    Some(0x801c_3274)
}

pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let saved = c.gpr[29];
    let cp = cp_window(c, m, &[(saved, 12), (gx, 20)])?;
    device(m, cp, 2, word(m, saved + 8).unwrap() & !0x22);
    device(m, cp, 2, word(m, saved + 8).unwrap());
    clear_status(m, cp, gx);
    c.gpr[0] = control(m, cp, saved, 0, 1);
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = cp;
    c.gpr[5] = gx;
    call(c, 0x801b_1180, c.pc + 84)
}
