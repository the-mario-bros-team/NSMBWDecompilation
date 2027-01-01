//! E1 ios_ioctlv_80225770. Output descriptors are flushed before
//! inputs. Every call ends a block and may replace the descriptor table.

use super::{begin_frame, call, compare, end_frame, store, word, Cpu, Mem, Native, FLUSH};

const START: u32 = 0x8022_5770;
const OUTPUT: u32 = 0x8022_57c0;
const INPUT: u32 = 0x8022_581c;
const TABLE: u32 = 0x8022_5864;
const PUBLISH: u32 = 0x8022_588c;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (START, 5) => (0x74ba_b00b_20e0_474f, enter),
        (0x8022_5784, 5) => (0xb929_4bdd_f8da_c46c, request),
        (0x8022_57a0, 8) => (0x408f_c773_00d2_ba78, initialize),
        (0x8022_57c0, 6) => (0xb890_2b9f_dbe9_2370, flush::<true>),
        (0x8022_57d8, 5) => (0x444b_9cf6_a179_809e, reload::<true>),
        (0x8022_57ec, 2) => (0xcf05_d9ae_6f02_a29a, adjust::<5>),
        (0x8022_57f4, 7) => (0xd2d0_b512_3fa1_b67c, advance::<true, true>),
        (0x8022_57f8, 6) => (0x7c10_35fc_f88d_0474, advance::<true, false>),
        (0x8022_5804, 3) => (0xae56_4858_79c2_9b12, check::<true>),
        (0x8022_5810, 3) => (0xdaa3_b32b_a725_240d, inputs),
        (0x8022_581c, 5) => (0x77c7_b5b1_aa40_35f2, flush::<false>),
        (0x8022_5830, 4) => (0x5dcb_a585_37d9_86a2, reload::<false>),
        (0x8022_5840, 2) => (0x0048_cea5_178d_a1d5, adjust::<4>),
        (0x8022_5848, 7) => (0x2ed7_7c68_0157_0c51, advance::<false, true>),
        (0x8022_584c, 6) => (0x3f87_afc1_fcd2_1929, advance::<false, false>),
        (0x8022_5858, 3) => (0x3a8f_23da_1ba4_77b5, check::<false>),
        (0x8022_5864, 5) => (0xc5d1_34c4_2594_ce50, flush_table),
        (0x8022_5878, 2) => (0xf5dc_ee7b_c6c0_3b74, has_table),
        (0x8022_5880, 2) => (0xf5e8_5298_c80a_52c7, adjust::<30>),
        (0x8022_588c, 4) => (0x40f9_8519_51d4_aa52, publish),
        (0x8022_589c, 4) => (0x14e4_0812_7a44_b65a, finish),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

use super::records::{Request, Vector};

impl Vector {
    fn read(mem: &Mem, addr: u32) -> Option<Self> {
        if let Some(v) = Self::observe(mem, addr) {
            return Some(v);
        }
        Some(Self {
            address: word(mem, addr)?,
            length: word(mem, addr.wrapping_add(4))?,
        })
    }
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    begin_frame(cpu, mem)?;
    cpu.gpr[11] = cpu.gpr[1].wrapping_add(32);
    call(cpu, 0x802d_cd70, 0x8022_5784)
}

fn request(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = cpu.gpr[3];
    cpu.gpr[29] = ptr;
    cpu.gpr[30] = cpu.gpr[7];
    cpu.gpr[31] = 0;
    compare(cpu, (ptr as i32).cmp(&0));
    Some(if ptr == 0 { 0x8022_5798 } else { 0x8022_57a0 })
}

pub(super) fn initialize(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let start = cpu.gpr[3].wrapping_add(12);
    mem.ram(start, 16)?;
    for (i, value) in cpu.gpr[4..8].iter().enumerate() {
        mem.write_u32(start + 4 * i as u32, *value).unwrap();
    }
    Request::observe(mem, cpu.gpr[3]);
    cpu.gpr[26] = 0;
    cpu.gpr[27] = cpu.gpr[5] << 3;
    cpu.gpr[28] = 0;
    Some(0x8022_5804)
}

fn inputs(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[27] = 0;
    cpu.gpr[28] = 0;
    Some(0x8022_5858)
}

fn location<const OUT: bool>(cpu: &Cpu, mem: &Mem) -> Option<(u32, u32)> {
    let base = Request::arg(mem, cpu.gpr[29], 3)?;
    let offset = if OUT {
        cpu.gpr[27].wrapping_add(cpu.gpr[28])
    } else {
        cpu.gpr[28]
    };
    Some((base, offset))
}

pub(super) fn flush<const OUT: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let (base, offset) = location::<OUT>(cpu, mem)?;
    let v = Vector::read(mem, base.wrapping_add(offset))?;
    cpu.gpr[0] = if OUT { offset } else { base };
    cpu.gpr[3] = v.address;
    cpu.gpr[4] = v.length;
    call(cpu, FLUSH, if OUT { 0x8022_57d8 } else { 0x8022_5830 })
}

pub(super) fn reload<const OUT: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let (base, offset) = location::<OUT>(cpu, mem)?;
    let address = Vector::address(mem, base.wrapping_add(offset))?;
    compare(cpu, (address as i32).cmp(&0));
    Some(if OUT {
        cpu.gpr[3] = offset;
        cpu.gpr[4] = base;
        cpu.gpr[5] = address;
        if address == 0 {
            0x8022_57f4
        } else {
            0x8022_57ec
        }
    } else {
        cpu.gpr[3] = base;
        cpu.gpr[4] = address;
        if address == 0 {
            0x8022_5848
        } else {
            0x8022_5840
        }
    })
}

pub(super) fn adjust<const REG: usize>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = cpu.gpr[REG].wrapping_sub(0x8000_0000);
    Some(match REG {
        5 => 0x8022_57f8,
        4 => 0x8022_584c,
        _ => PUBLISH,
    })
}

fn bound<const OUT: bool>(cpu: &mut Cpu, count: u32) -> Option<u32> {
    let index = if OUT { 26 } else { 27 };
    cpu.gpr[if OUT { 0 } else { 4 }] = count;
    let order = cpu.gpr[index].cmp(&count);
    compare(cpu, order);
    Some(match (OUT, order.is_lt()) {
        (true, true) => OUTPUT,
        (true, false) => 0x8022_5810,
        (false, true) => INPUT,
        (false, false) => TABLE,
    })
}

fn check<const OUT: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let count = Request::arg(mem, cpu.gpr[29], if OUT { 2 } else { 1 })?;
    bound::<OUT>(cpu, count)
}

pub(super) fn advance<const OUT: bool, const NULL: bool>(
    cpu: &mut Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let count = cpu.gpr[29].wrapping_add(if OUT { 20 } else { 16 });
    mem.ram(count, 4)?;
    let dst = cpu.gpr[3].wrapping_add(cpu.gpr[if OUT { 4 } else { 28 }]);
    let value = if NULL { 0 } else { cpu.gpr[0] };
    store(mem, dst, value)?;
    // The pointer store may have changed the bound via a RAM mirror.
    let limit = Request::arg(mem, cpu.gpr[29], if OUT { 2 } else { 1 }).unwrap();
    let index = if OUT { 26 } else { 27 };
    cpu.gpr[0] = value;
    cpu.gpr[index] = cpu.gpr[index].wrapping_add(1);
    cpu.gpr[28] = cpu.gpr[28].wrapping_add(8);
    bound::<OUT>(cpu, limit)
}

fn flush_table(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // The input count is the result of the previous block's bound check.
    let outputs = Request::arg(mem, cpu.gpr[29], 2)?;
    let table = Request::arg(mem, cpu.gpr[29], 3)?;
    cpu.gpr[0] = outputs.wrapping_add(cpu.gpr[4]);
    cpu.gpr[3] = table;
    cpu.gpr[4] = cpu.gpr[0] << 3;
    call(cpu, FLUSH, 0x8022_5878)
}

fn has_table(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let table = cpu.gpr[30];
    compare(cpu, (table as i32).cmp(&0));
    Some(if table == 0 { 0x8022_5888 } else { 0x8022_5880 })
}

pub(super) fn publish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[29].wrapping_add(24), cpu.gpr[0])?;
    Request::observe(mem, cpu.gpr[29]);
    cpu.gpr[3] = cpu.gpr[31];
    cpu.gpr[11] = cpu.gpr[1].wrapping_add(32);
    call(cpu, 0x802d_cdbc, 0x8022_589c)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    end_frame(cpu, mem)
}
