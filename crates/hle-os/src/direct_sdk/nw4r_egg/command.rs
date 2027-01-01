//! E1 NW4R command decoding and track variables. Callbacks and variable
//! length reads return to the dispatcher at each guest branch.
use super::super::{branch, push, store};
use super::*;

pub(super) mod table;

// Cursor stores precede byte reads. A stream can alias its own cursor
// (or a mirror), so publish only after the entire read succeeds.
struct Cursor {
    address: u32,
    next: u32,
    changes: Edits<2>,
}

impl Cursor {
    fn load(m: &Mem, address: u32) -> Option<Self> {
        Some(Self {
            address,
            next: word(m, address)?,
            changes: Edits::new(),
        })
    }

    fn take(&mut self, m: &Mem) -> Option<u32> {
        let current = self.next;
        self.next = current.wrapping_add(1);
        self.changes.stage(m, self.address, 4, self.next)?;
        let [value] = self.changes.read(m, current)?;
        Some(u32::from(value))
    }
}

fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let track = c.gpr[4];
    let mut cursor = Cursor::load(m, track.wrapping_add(32))?;
    let player = word(m, track.wrapping_add(196))?;
    let start = cursor.next;
    let command = cursor.take(m)?;
    cursor.changes.commit(m);
    c.gpr[25] = c.gpr[3];
    c.gpr[26] = track;
    c.gpr[27] = c.gpr[5];
    c.gpr[28] = command;
    c.gpr[29] = 1;
    c.gpr[30] = 0;
    c.gpr[31] = player;
    c.gpr[3] = 0;
    c.gpr[6] = cursor.next;
    c.gpr[7] = start;
    branch(c, command.cmp(&0xa2), command != 0xa2, 0x8026_e314, 52)
}

fn prefix<const VALUE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let cmd = c.gpr[28];
    branch(c, cmd.cmp(&VALUE), cmd != VALUE, TARGET, 8)
}

fn matches<const REG: usize, const VALUE: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG];
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}

fn signed<const REG: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}

fn at_least<const REG: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&VALUE), v >= VALUE, TARGET, 8)
}

fn classify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[28] & 0x80;
    c.gpr[5] = bit;
    branch(c, bit.cmp(&0), bit != 0, 0x8026_e48c, 8)
}

fn family(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let group = c.gpr[28] & 0xf0;
    c.gpr[5] = group;
    c.gpr[23] = 0;
    c.gpr[27] = 0;
    branch(c, group.cmp(&0x80), group == 0x80, 0x8026_e4d4, 20)
}

fn argument<const KIND: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let alternate = c.gpr[3] as i32;
    c.gpr[3] = c.gpr[25];
    c.gpr[4] = c.gpr[4].wrapping_add(32);
    c.gpr[5] = c.gpr[31];
    c.gpr[6] = c.gpr[26];
    c.gpr[7] = KIND;
    let next = if KIND == 3 { 0x8026_e51c } else { 0x8026_e8b8 };
    compare(c, alternate.cmp(&0));
    Some(if alternate == 0 { next + 4 } else { next })
}

fn wait(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[26].wrapping_add(68), c.gpr[3])?;
    Some(0x8026_e920)
}

fn extension(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut cursor = Cursor::load(m, c.gpr[4].wrapping_add(32))?;
    let start = cursor.next;
    let code = cursor.take(m)?;
    cursor.changes.commit(m);
    c.gpr[6] = start;
    c.gpr[24] = code;
    let group = code & 0xf0;
    c.gpr[5] = group;
    branch(c, group.cmp(&0xe0), group == 0xe0, 0x8026_e834, 28)
}

fn extended_argument(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut cursor = Cursor::load(m, c.gpr[4].wrapping_add(32))?;
    let arg = cursor.take(m)?;
    cursor.changes.commit(m);
    c.gpr[23] = arg;
    argument::<2>(c, m)
}

fn second_argument(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3] as i16 as u32;
    let execute = c.gpr[29] as i32;
    branch(c, execute.cmp(&0), execute == 0, 0x8026_e8f4, 12)
}

fn dispatch<const EXTENDED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handler = Dispatch::read(m, c.gpr[25], 8)?;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = if EXTENDED {
        c.gpr[0] = c.gpr[28] << 8;
        c.gpr[0].wrapping_add(c.gpr[24])
    } else {
        c.gpr[28]
    };
    c.gpr[6] = c.gpr[23];
    c.gpr[7] = c.gpr[27];
    handler.invoke_at(c, if EXTENDED { 40 } else { 36 })
}

fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb0, c.pc + 12)
}

fn execute(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let bias = 0x4330_0000u32;
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, bias)?;
    let player = u32::from_be_bytes(fields.read(m, c.gpr[4].wrapping_add(196))?);
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, bias)?;
    fields.commit(m);
    c.gpr[0] = bias;
    c.gpr[25] = c.gpr[6];
    c.gpr[27] = player;
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[7];
    c.gpr[31] = c.gpr[4].wrapping_add(28);
    let cmd = c.gpr[5];
    branch(c, cmd.cmp(&255), cmd > 255, 0x8026_efa4, 40)
}

fn command_index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[5].wrapping_sub(0x81);
    c.gpr[0] = index;
    branch(c, index.cmp(&124), index > 124, 0x8026_f28c, 12)
}

fn jump(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[0] << 2;
    let target = word(m, 0x8034_ecd8u32.wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[3] = target;
    c.ctr = target;
    Some(target & !3)
}

fn extended_limit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[5];
    branch(c, code.cmp(&0xffff), code > 0xffff, 0x8026_f28c, 8)
}

fn variable_group(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[5] & 0xf0;
    c.gpr[0] = kind;
    c.gpr[26] = c.gpr[5] & 0xff;
    c.gpr[30] = 0;
    branch(c, kind.cmp(&0x80), kind == 0x80, 0x8026_efc8, 20)
}

fn local_variable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[25];
    call(c, 0x8027_1ce0, c.pc + 12)
}

fn variable_result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3] as i32;
    c.gpr[30] = c.gpr[3];
    branch(c, ptr.cmp(&0), ptr == 0, 0x8026_f28c, 12)
}

fn set_variable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[30], 2)?;
    m.write_u16(c.gpr[30], c.gpr[29] as u16).unwrap();
    Some(0x8026_f28c)
}

fn read_argument(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let kind = c.gpr[7] as i32;
    branch(c, kind.cmp(&1), kind == 1, 0x8026_f310, 28)
}

fn read_half(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut cursor = Cursor::load(m, c.gpr[4])?;
    let high = cursor.take(m)?;
    let low = cursor.take(m)?;
    cursor.changes.commit(m);
    c.gpr[0] = cursor.next;
    c.gpr[5] = high;
    c.gpr[3] = (high << 8) | low;
    Some(0x8026_f428)
}

fn read_variable<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut cursor = Cursor::load(m, c.gpr[4])?;
    let octet = cursor.take(m)?;
    cursor.changes.commit(m);
    let prefix = if FIRST { 0 } else { c.gpr[3] << 7 };
    let data = octet & 0x7f;
    c.gpr[0] = data;
    c.gpr[3] = prefix | data;
    c.gpr[5] = octet;
    compare(c, (octet & 0x80).cmp(&0));
    Some(if octet & 0x80 != 0 {
        0x8026_f350
    } else {
        0x8026_f374
    })
}

fn parse(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let track = c.gpr[3];
    let parser = word(m, track.wrapping_add(204))?;
    c.gpr[0] = track;
    c.gpr[3] = parser;
    c.gpr[5] = c.gpr[4];
    c.gpr[4] = track;
    Some(0x8026_e2b0)
}

fn variable_address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[4] << 1;
    c.gpr[0] = offset;
    c.gpr[3] = c.gpr[3].wrapping_add(offset).wrapping_add(320);
    Some(c.lr & !3)
}

fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handler = Dispatch::read(m, c.gpr[30], 12)?;
    c.gpr[4] = c.gpr[31];
    handler.invoke_at(c, 24)
}

fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] as i32;
    branch(c, value.cmp(&1), value != 1, 0x8027_33ec, 8)
}

fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = pop::<16, 30>(c, m)?;
    c.gpr[3] = 1;
    Some(next)
}
