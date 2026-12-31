//! Sample each side of the FIFO at its own interrupt boundary.
use super::*;

struct Producer {
    write: u32,
    wrapped: u8,
}

impl Producer {
    fn decode(value: u32) -> Self {
        Self {
            write: 0x8000_0000 | (value & WRITE_MASK),
            wrapped: ((value >> 29) & 1) as u8,
        }
    }
}

struct Consumer {
    read: u32,
    count: u32,
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x801b_1140, c.pc + 16)
}

pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, sda(c, CPU_SET))?;
    c.gpr[6] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_3320, 12)
}

pub(super) fn producer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pi = window(m, word(m, sda(c, 0x4df0))?, PI)?;
    let flag = sda(c, GPU_SET);
    m.ram(flag, 1)?;
    m.ram(CPU, 33)?;
    let cursor = Producer::decode(m.read_u32(pi + 20).unwrap());
    m.write_u32(CPU + 24, cursor.write).unwrap();
    m.write_u8(CPU + 32, cursor.wrapped).unwrap();
    let active = byte(m, flag).unwrap();
    c.gpr[5] = cursor.write;
    c.gpr[4] = CPU;
    c.gpr[0] = active;
    branch(c, active.cmp(&0), active == 0, 0x801c_335c, 48)
}

fn pair(m: &mut Mem, low: u32) -> u32 {
    let high = m.read_u16(low + 2).unwrap() as u32;
    (high << 16) | u32::from(m.read_u16(low).unwrap())
}

pub(super) fn consumer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cp = window(m, word(m, sda(c, 0x4dec))?, CP)?;
    let flag = sda(c, LINK);
    m.ram(flag, 1)?;
    m.ram(GPU, 32)?;
    let read = pair(m, cp + 56) ^ 0x8000_0000;
    m.write_u32(GPU + 20, read).unwrap();
    let count = pair(m, cp + 48);
    m.write_u32(GPU + 28, count).unwrap();
    let active = byte(m, flag).unwrap();
    c.gpr[7] = cp;
    c.gpr[4] = GPU;
    c.gpr[0] = active;
    c.gpr[5] = count;
    branch(c, active.cmp(&0), active == 0, 0x801c_339c, 60)
}

pub(super) fn sync(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gpu = Consumer {
        read: word(m, GPU + 20)?,
        count: word(m, GPU + 28)?,
    };
    let cpu = Producer {
        write: word(m, CPU + 24)?,
        wrapped: byte(m, CPU + 32)? as u8,
    };
    m.ram(GPU, 36)?;
    m.ram(CPU, 36)?;
    m.write_u32(CPU + 20, gpu.read).unwrap();
    m.write_u32(CPU + 28, gpu.count).unwrap();
    m.write_u32(GPU + 24, cpu.write).unwrap();
    m.write_u8(GPU + 32, cpu.wrapped).unwrap();
    c.gpr[8] = GPU;
    c.gpr[6] = CPU;
    c.gpr[7] = gpu.read;
    c.gpr[5] = gpu.count;
    c.gpr[4] = cpu.write;
    c.gpr[0] = cpu.wrapped.into();
    Some(0x801c_33cc)
}

pub(super) fn distance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let read = word(m, CPU + 20)?;
    let write = word(m, CPU + 24)?;
    let diff = write.wrapping_sub(read) as i32;
    store(m, CPU + 28, diff as u32)?;
    c.gpr[5] = CPU;
    c.gpr[4] = diff as u32;
    c.gpr[0] = write;
    branch(c, diff.cmp(&0), diff >= 0, 0x801c_33cc, 28)
}

pub(super) fn get(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, CPU_SET);
    m.ram(flag, 1)?;
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    let active = byte(m, flag).unwrap();
    c.gpr[0] = active;
    branch(c, active.cmp(&0), active != 0, 0x801c_3468, 32)
}

pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[31];
    m.ram(CPU, 36)?;
    m.ram(dest, 36)?;
    m.ram(c.gpr[1], 24)?;
    // Reload each pair in case the destination aliases a later source.
    for offset in [0, 8, 16, 24] {
        let first = word(m, CPU + offset).unwrap();
        let second = word(m, CPU + offset + 4).unwrap();
        m.write_u32(dest + offset + 4, second).unwrap();
        m.write_u32(dest + offset, first).unwrap();
        if offset == 24 {
            c.gpr[4] = first;
        }
    }
    let tail = word(m, CPU + 32).unwrap();
    m.write_u32(dest + 32, tail).unwrap();
    c.gpr[5] = CPU;
    c.gpr[3] = 1;
    pop::<16, 31>(c, m)
}

pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_add(28))?;
    Some(c.lr & !3)
}

pub(super) fn wrap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[3].wrapping_add(32))?;
    Some(c.lr & !3)
}
