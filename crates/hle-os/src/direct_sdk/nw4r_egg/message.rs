//! EGG message lookup. Keep the split masks for the current search,
//! but reload the guest ID table on each iteration and after each call.
use super::super::push;
use super::*;

const WIDTHS: u32 = 0x802f_d2e8;
const MASKS: u32 = 0x802f_d300;

struct IdFormat {
    table: u32,
    offset: u32,
    bits: u32,
    group: u32,
    index: u32,
}

impl IdFormat {
    fn read(m: &Mem, resource: u32) -> Option<Self> {
        let table = word(m, resource.wrapping_add(16))?;
        let format = byte(m, table.wrapping_add(11))?;
        let offset = format * 8;
        Some(Self {
            table,
            offset,
            bits: word(m, WIDTHS + format * 4)?,
            group: word(m, MASKS + offset)?,
            index: word(m, MASKS + offset + 4)?,
        })
    }
}

fn get_message(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x802d_79a0, c.pc + 24)
}

fn text(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    // MsgRes::getMsg reads the data block after getMsgEntry returns. Its
    // offset is in bytes relative to the end of the block header.
    let data = word(m, c.gpr[31].wrapping_add(8))?;
    let offset = word(m, c.gpr[3])?;
    let target = pop::<16, 31>(c, m)?;
    c.gpr[4] = data;
    c.gpr[3] = data.wrapping_add(8).wrapping_add(offset);
    Some(target)
}

fn search(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fmt = IdFormat::read(m, c.gpr[3])?;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    c.gpr[25] = c.gpr[5];
    c.gpr[26] = 0;
    c.gpr[27] = 32u32.wrapping_sub(fmt.bits);
    carry(c, fmt.bits <= 32);
    c.gpr[28] = fmt.group;
    c.gpr[29] = fmt.index;
    c.gpr[0] = fmt.bits;
    c.gpr[3] = fmt.offset / 2;
    c.gpr[4] = MASKS + fmt.offset;
    c.gpr[6] = MASKS;
    c.gpr[7] = WIDTHS;
    c.gpr[8] = fmt.table;
    Some(0x802d_7a44)
}

fn fetch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[26] & 0xffff;
    call(c, 0x802d_7a80, c.pc + 12)
}

fn group(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    // SRW uses six shift bits. Counts 32 through 63 produce zero.
    let id = (c.gpr[3] & c.gpr[28])
        .checked_shr(c.gpr[27] & 63)
        .unwrap_or(0);
    c.gpr[0] = id;
    compare(c, c.gpr[31].cmp(&id));
    Some(if c.cr_bit(2) {
        0x802d_7a18
    } else {
        0x802d_7a40
    })
}

fn index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[3] & c.gpr[29];
    c.gpr[0] = id;
    compare(c, c.gpr[25].cmp(&id));
    Some(if c.cr_bit(2) {
        0x802d_7a24
    } else {
        0x802d_7a40
    })
}

fn entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let info = word(m, c.gpr[30].wrapping_add(4))?;
    let stride = u32::from(half(m, info.wrapping_add(10))?);
    let offset = stride * (c.gpr[26] & 0xffff);
    c.gpr[0] = offset;
    c.gpr[3] = info.wrapping_add(16).wrapping_add(offset);
    c.gpr[4] = info;
    Some(0x802d_7a5c)
}

fn more<const ADVANCE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cursor = c.gpr[26].wrapping_add(u32::from(ADVANCE));
    let index = cursor & 0xffff;
    let ids = word(m, c.gpr[30].wrapping_add(16))?;
    let count = u32::from(half(m, ids.wrapping_add(8))?);
    c.gpr[26] = cursor;
    c.gpr[3] = ids;
    c.gpr[4] = index;
    c.gpr[0] = count;
    compare(c, index.cmp(&count));
    Some(if index < count {
        0x802d_79fc
    } else {
        0x802d_7a58
    })
}

fn message_id(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ids = word(m, c.gpr[3].wrapping_add(16))?;
    let offset = (c.gpr[4] & 0xffff) * 4;
    let id = word(m, ids.wrapping_add(offset).wrapping_add(16))?;
    c.gpr[0] = offset;
    c.gpr[3] = id;
    Some(c.lr & !3)
}

pub(super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        (0x802d_7860, 6) => (0xd6e8_738d_78d9_2b8e, get_message),
        (0x802d_7878, 9) => (0x623c_bc9d_fc29_02f1, text),
        (0x802d_79a0, 5) => (0x494f_0307_2c40_d474, enter::<48, 0x802d_cd6c>),
        (0x802d_79b4, 18) => (0x6988_3f86_31c9_66f1, search),
        (0x802d_79fc, 3) => (0x47db_b0a7_6b6c_ecee, fetch),
        (0x802d_7a08, 4) => (0xc95b_0fda_b9c7_d8d2, group),
        (0x802d_7a18, 3) => (0xf261_e1a4_a297_57bc, index),
        (0x802d_7a24, 7) => (0x06fd_3f99_303b_fca5, entry),
        (0x802d_7a40, 6) => (0xbe26_517c_e24d_8887, more::<true>),
        (0x802d_7a44, 5) => (0x3bc8_306f_0ed1_37dd, more::<false>),
        (0x802d_7a5c, 2) => (0xf486_49aa_87ae_2a8f, leave::<48, 0x802d_cdb8>),
        (0x802d_7a64, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x802d_7a80, 5) => (0x6ce5_29d0_0ceb_5119, message_id),
        _ => return None,
    })
}
