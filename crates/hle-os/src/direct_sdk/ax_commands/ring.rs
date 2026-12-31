//! AX remote output cursors. Read a fresh value after each dispatch and
//! keep the intermediate signed result and carry available to the caller.
use super::{compare, sda, store, word, Cpu, Mem};
use guest_cpu::XER_CA;

const READ: u32 = 0x5104;
const WRITE: u32 = 0x5100;
const SIZE: u32 = 0x50fc;

pub(super) fn lead<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let write = word(m, sda(c, WRITE))?;
    let end = write.wrapping_sub(36);
    c.gpr[R] = end;
    c.xer = (c.xer & !XER_CA) | if write >= 36 { XER_CA } else { 0 };
    compare(c, (end as i32).cmp(&0));
    Some(c.pc + if (end as i32) < 0 { 12 } else { 20 })
}

pub(super) fn distance<const R: usize, const WRAPPED: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut end = c.gpr[R];
    if WRAPPED {
        end = end.wrapping_add(word(m, sda(c, SIZE))?);
    }
    let read = word(m, sda(c, READ))?;
    let count = end.wrapping_sub(read);
    c.gpr[0] = read;
    c.gpr[R] = count;
    compare(c, (count as i32).cmp(&0));
    Some(match (R, (count as i32) < 0) {
        (3, false) => c.lr & !3,
        (3, true) => 0x801a_2040,
        (_, false) => 0x801a_2148,
        (_, true) => 0x801a_2140,
    })
}

pub(super) fn wrap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = word(m, sda(c, SIZE))?;
    c.gpr[0] = size;
    c.gpr[3] = c.gpr[3].wrapping_add(size);
    Some(c.lr & !3)
}

pub(super) fn clamp<const WRAPPED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if WRAPPED {
        let size = word(m, sda(c, SIZE))?;
        c.gpr[0] = size;
        c.gpr[4] = c.gpr[4].wrapping_add(size);
    }
    let order = (c.gpr[3] as i32).cmp(&(c.gpr[4] as i32));
    compare(c, order);
    Some(if order.is_gt() {
        0x801a_2150
    } else {
        0x801a_2154
    })
}

struct Cursor {
    position: u32,
    size: u32,
}

impl Cursor {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        Some(Self {
            position: word(m, sda(c, READ))?,
            size: word(m, sda(c, SIZE))?,
        })
    }
}

pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cursor = Cursor::read(c, m)?;
    let next = cursor.position.wrapping_add(c.gpr[3]);
    m.write_u32(sda(c, READ), next).unwrap();
    c.gpr[0] = next;
    c.gpr[4] = cursor.size;
    let order = (next as i32).cmp(&(cursor.size as i32));
    compare(c, order);
    Some(if order.is_lt() {
        c.lr & !3
    } else {
        0x801a_216c
    })
}

pub(super) fn rewind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = c.gpr[0].wrapping_sub(c.gpr[4]);
    store(m, sda(c, READ), next)?;
    c.gpr[0] = next;
    Some(c.lr & !3)
}

#[test]
fn captured_cursor_survives_ram_and_wrapping_is_a_separate_store() {
    let mut c = Cpu::new();
    c.gpr[13] = 0x8001_0000;
    c.gpr[3] = 6;
    c.lr = 0x8002_0003;
    let cursor = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        m.write_u32(sda(&c, READ), 177).unwrap();
        m.write_u32(sda(&c, SIZE), 180).unwrap();
        let before = Cursor::read(&c, &m).unwrap();
        assert_eq!(commit(&mut c, &mut m), Some(0x801a_216c));
        assert_eq!(word(&m, sda(&c, READ)), Some(183));
        assert_eq!(rewind(&mut c, &mut m), Some(0x8002_0000));
        assert_eq!(word(&m, sda(&c, READ)), Some(3));
        before
    };
    assert_eq!((cursor.position, cursor.size), (177, 180));
}
