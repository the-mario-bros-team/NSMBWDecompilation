//! AX boot and DSP task publication. Keep one buffer-clear iteration per
//! dispatch, so polls and watched writes happen at their original boundaries.
use super::{call, compare, half, restore, save, sda, store, word, Cpu, Mem, FLUSH, MODE, SCRATCH};

const TASK: u32 = 0x8037_cd00;
const MIX: u32 = 0x8037_bfa0;
const OUTPUT_MODE: u32 = 0x50f8;
const DMA: u32 = 0x50d0;
const STARTED: u32 = 0x50e0;

pub(super) fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const CONFIG: u32 = 0x8032_e440;
    m.ram(sda(c, 0x5130), 36)?;
    for (offset, value) in [
        (MODE, 0),
        (0x5110, 0),
        (0x5114, SCRATCH),
        (0x5120, 1),
        (0x5124, CONFIG),
    ] {
        m.write_u32(sda(c, offset), value).unwrap();
    }
    m.write_u16(sda(c, 0x5128), 10).unwrap();
    for off in [0x512a, 0x512c, 0x512e, 0x5130] {
        m.write_u16(sda(c, off), 0x8000).unwrap();
    }
    c.gpr[0] = 0x8000;
    c.gpr[3..8].copy_from_slice(&[10, CONFIG, 1, SCRATCH, 0]);
    Some(c.lr & !3)
}

pub(super) fn check_level(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let level = c.gpr[3];
    compare(c, level.cmp(&0x8000));
    Some(if level > 0x8000 {
        0x801a_18f8
    } else {
        0x801a_1900
    })
}

pub(super) fn set_level(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = sda(c, 0x512a);
    m.ram(addr, 2)?;
    m.write_u16(addr, c.gpr[3] as u16).unwrap();
    Some(c.lr & !3)
}

struct TaskConfig {
    rate: u32,
    init: u32,
    resume: u32,
}

impl TaskConfig {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        Some(Self {
            rate: half(m, sda(c, 0x61c4))?,
            init: half(m, sda(c, 0x61c8))?,
            resume: half(m, sda(c, 0x61c6))?,
        })
    }
}

pub(super) fn task(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const CODE: u32 = 0x8032_f400;
    const WORK: u32 = TASK + 0x60;
    let latch = sda(c, STARTED);
    m.ram(latch, 4)?;
    m.ram(sda(c, 0x61c8), 6)?;
    m.ram(TASK, 28)?;
    save::<2>(c, m, 16)?;
    let config = TaskConfig::read(c, m).unwrap();
    m.write_u32(TASK + 4, 0).unwrap();
    m.write_u32(latch, 0).unwrap();
    m.write_u32(TASK + 16, config.rate).unwrap();
    m.write_u32(TASK + 12, CODE).unwrap();
    m.write_u32(TASK + 20, 0).unwrap();
    m.write_u32(TASK + 24, WORK).unwrap();
    c.gpr[0] = config.resume;
    c.gpr[3] = sda(c, 0x50f0);
    c.gpr[4..13].copy_from_slice(&[
        0x801a_1cd0,
        0x801a_1cc0,
        0x801a_1c60,
        0x801a_1c50,
        config.init,
        0xcd2,
        64,
        WORK,
        0,
    ]);
    c.gpr[30] = CODE;
    c.gpr[31] = TASK;
    Some(0x801a_1d60)
}

pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fields = c.gpr[31].wrapping_add(0x1c);
    let flag = sda(c, 0x50e4);
    m.ram(fields, 28)?;
    m.ram(flag, 4)?;
    m.write_u32(fields, c.gpr[10]).unwrap();
    m.write_u32(fields + 4, c.gpr[9]).unwrap();
    m.write_u16(fields + 8, c.gpr[8] as u16).unwrap();
    m.write_u16(fields + 10, c.gpr[0] as u16).unwrap();
    for i in 0..4 {
        m.write_u32(fields + 12 + i as u32 * 4, c.gpr[7 - i])
            .unwrap();
    }
    m.write_u32(flag, c.gpr[12]).unwrap();
    call(c, 0x801b_4b20, 40)
}

pub(super) fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] as i32;
    compare(c, value.cmp(&0));
    Some(if value == 0 { 0x801a_1d94 } else { 0x801a_1d98 })
}

pub(super) fn schedule(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = TASK;
    call(c, 0x801d_5810, 12)
}

pub(super) fn started(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, sda(c, STARTED))?;
    c.gpr[0] = value;
    compare(c, (value as i32).cmp(&0));
    Some(if value == 0 { 0x801a_1da8 } else { 0x801a_1db4 })
}

pub(super) fn task_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    restore::<2>(c, m, 16)
}

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(sda(c, OUTPUT_MODE), 44)?;
    m.ram(MIX + 0x8e0, 36)?;
    save::<1>(c, m, 32)?;
    for (off, value) in [(DMA, 0), (0x50d4, 0), (OUTPUT_MODE, c.gpr[3]), (0x50e8, 0)] {
        m.write_u32(sda(c, off), value).unwrap();
    }
    c.gpr[31] = MIX;
    c.gpr[0] = 32;
    c.ctr = 32;
    c.gpr[4] = 0;
    c.gpr[5] = MIX + 0x8e0;
    clear::<9, 5, 0>(c, m)
}

pub(super) fn clear<const WORDS: usize, const DEST: usize, const START: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let addr = if START == 0 {
        c.gpr[DEST]
    } else {
        c.gpr[31].wrapping_add(if WORDS == 8 { 0x5e0 } else { 0x40 })
    };
    m.ram(addr, WORDS * 4)?;
    if START != 0 {
        c.ctr = START;
        c.gpr[0] = START;
        c.gpr[3] = 0;
    }
    for i in 0..WORDS {
        m.write_u32(addr + i as u32 * 4, c.gpr[DEST - 1]).unwrap();
    }
    c.gpr[DEST] = addr.wrapping_add(WORDS as u32 * 4);
    c.ctr = c.ctr.wrapping_sub(1);
    let (repeat, done) = match WORDS {
        9 => (0x801a_1e08, 0x801a_1e34),
        8 => (0x801a_1e50, 0x801a_1e78),
        _ => (0x801a_1e94, 0x801a_1ec4),
    };
    Some(if c.ctr != 0 { repeat } else { done })
}

pub(super) fn sync<const OFFSET: u32, const LEN: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(OFFSET);
    c.gpr[4] = LEN;
    call(c, FLUSH, 12)
}

pub(super) fn register(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x801a_1ba0;
    call(c, 0x8019_f0b0, 12)
}

pub(super) fn ring(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, sda(c, OUTPUT_MODE))?;
    let out = c.gpr[1].wrapping_add(8);
    let read = sda(c, 0x5104);
    m.ram(out, 16)?;
    m.ram(read, 12)?;
    let first = c.gpr[31].wrapping_add(0x40);
    let routes = [
        first,
        first.wrapping_add(0x168),
        first.wrapping_add(0x2d0),
        first.wrapping_add(0x438),
    ];
    for (i, v) in routes.into_iter().enumerate() {
        m.write_u32(out + i as u32 * 4, v).unwrap();
    }
    m.write_u32(read, 18).unwrap();
    m.write_u32(read + 4, 18).unwrap();
    m.write_u32(read + 8, 180).unwrap();
    c.gpr[0] = routes[3];
    c.gpr[3..8].copy_from_slice(&[180, 18, routes[2], routes[1], routes[0]]);
    compare(c, mode.cmp(&1));
    Some(if mode == 1 { 0x801a_1f20 } else { 0x801a_1f38 })
}

pub(super) fn prime(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0x5e0);
    c.gpr[4] = c.gpr[31].wrapping_add(0xa60);
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    call(c, 0x801a_0e90, 20)
}

pub(super) fn dma_mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, sda(c, OUTPUT_MODE))?;
    let addr = sda(c, 0x50dc);
    m.ram(addr, 8)?;
    m.write_u32(addr + 4, 1).unwrap();
    m.write_u32(addr, 0).unwrap();
    c.gpr[0] = mode;
    c.gpr[3] = 0;
    c.gpr[4] = 1;
    compare(c, mode.cmp(&1));
    Some(if mode == 1 { 0x801a_1f68 } else { 0x801a_1f90 })
}

pub(super) fn dma(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = word(m, sda(c, DMA))?;
    let base = c.gpr[31].wrapping_add(0x8e0);
    c.gpr[0] = base;
    c.gpr[3] = base.wrapping_add(index.wrapping_mul(0x180));
    c.gpr[4] = 0x180;
    call(c, 0x8019_f100, 24)
}

pub(super) fn exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1].wrapping_add(28), 12)?;
    store(m, sda(c, 0x5108), 0)?;
    restore::<1>(c, m, 32)
}

#[test]
fn task_fields_are_owned_and_preserve_the_two_halfwords() {
    let config = {
        let mut c = Cpu::new();
        c.gpr[13] = 0x8001_0000;
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        m.write_u16(sda(&c, 0x61c4), 32).unwrap();
        m.write_u16(sda(&c, 0x61c8), 0x1234).unwrap();
        m.write_u16(sda(&c, 0x61c6), 0xabcd).unwrap();
        TaskConfig::read(&c, &m).unwrap()
    };
    assert_eq!(
        (config.rate, config.init, config.resume),
        (32, 0x1234, 0xabcd)
    );
}
