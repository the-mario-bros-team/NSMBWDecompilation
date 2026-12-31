//! Register a controller, look up its address, and move its node to the front.
use super::*;

const MEMCMP: u32 = 0x802d_f098;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<48, 28>(c, m)?;
    c.gpr[31] = STRINGS;
    c.gpr[30] = STATE;
    c.gpr[29] = c.gpr[3];
    call(c, DISABLE, c.pc + 52)
}
pub(super) fn lookup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = c.gpr[29];
    call(c, LOOKUP, c.pc + 12)
}
pub(super) fn add(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let record = c.gpr[3];
    c.gpr[29] = record;
    c.gpr[4] = record.wrapping_add(70);
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[3] = record.wrapping_add(64);
    call(c, 0x801f_d16c, c.pc + 24)
}
pub(super) fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[3];
    c.gpr[4] = c.gpr[3] & 255;
    trace(c, c.gpr[31].wrapping_add(0x97c), 16)
}
pub(super) fn name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[31].wrapping_add(0x268);
    c.gpr[5] = 16;
    call(c, MEMCMP, c.pc + 16)
}
pub(super) fn descriptor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(16);
    m.ram(addr, 8)?;
    m.write_u16(addr, 0xd9).unwrap();
    m.write_u32(addr + 4, c.gpr[31]).unwrap();
    c.gpr[0] = c.gpr[31];
    trace(c, c.gpr[31].wrapping_add(0x998), 24)
}
struct Registration {
    attributes: u16,
    protocol: u32,
    kind: u32,
}
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let base = c.gpr[29];
    let descriptor = word(m, sp.wrapping_add(16))?;
    let label = word(m, sp.wrapping_add(20))?;
    let dest = sp.wrapping_add(8);
    let attrs = base.wrapping_add(94);
    let kind = base.wrapping_add(87);
    m.ram(dest, 8)?;
    m.ram(attrs, 2)?;
    m.ram(kind, 2)?;
    // The descriptor includes the untouched padding after its type.
    m.write_u32(dest, descriptor).unwrap();
    m.write_u32(dest + 4, label).unwrap();
    let request = Registration {
        attributes: half(m, attrs).unwrap(),
        protocol: byte(m, kind).unwrap(),
        kind: byte(m, kind + 1).unwrap(),
    };
    c.gpr[4] = request.attributes.into();
    c.gpr[3] = base.wrapping_add(64);
    c.gpr[0] = label;
    c.gpr[7] = dest;
    c.gpr[5] = request.protocol;
    c.gpr[6] = request.kind;
    call(c, 0x801f_f808, c.pc + 40)
}
pub(super) fn category(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[29].wrapping_add(91))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x801f_45d0, 12)
}
pub(super) fn increment(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[30].wrapping_add(18);
    let n = byte(m, addr)?;
    put(m, addr, n + 1)?;
    c.gpr[3] = n;
    c.gpr[0] = n + 1;
    Some(0x801f_45ec)
}
pub(super) fn search(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = STATE;
    c.gpr[26] = c.gpr[3];
    c.gpr[28] = 0;
    call(c, DISABLE, c.pc + 20)
}
fn matching(c: &mut Cpu, a: u32, b: u32, size: u32) -> Option<u32> {
    c.gpr[3] = a;
    c.gpr[4] = b;
    c.gpr[5] = 6;
    call(c, MEMCMP, c.pc + size)
}
pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[31] = c.gpr[29].wrapping_add(MAIN + 64);
    c.gpr[30] = 0;
    matching(c, c.gpr[31], c.gpr[26], 28)
}
pub(super) fn compare_slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    matching(c, c.gpr[31], c.gpr[26], 16)
}
pub(super) fn found(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[30].wrapping_mul(STRIDE);
    c.gpr[3] = c.gpr[29].wrapping_add(c.gpr[0]);
    c.gpr[28] = c.gpr[3].wrapping_add(MAIN);
    Some(0x801f_480c)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[30].wrapping_add(1);
    c.gpr[31] = c.gpr[31].wrapping_add(STRIDE);
    let index = c.gpr[30] as i32;
    branch(c, index.cmp(&10), index < 10, 0x801f_47d4, 16)
}
pub(super) fn present(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[28] as i32;
    branch(c, ptr.cmp(&0), ptr != 0, 0x801f_4854, 8)
}
pub(super) fn leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    c.gpr[3] = c.gpr[28];
    call(c, 0x802d_cdbc, c.pc + 12)
}
pub(super) fn promote(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = STATE;
    c.gpr[27] = c.gpr[3];
    call(c, DISABLE, c.pc + 16)
}
fn match_records(c: &mut Cpu, a: u32, b: u32, size: u32) -> Option<u32> {
    matching(c, a.wrapping_add(64), b.wrapping_add(64), size)
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let record = word(m, c.gpr[30].wrapping_add(108))?;
    c.gpr[29] = c.gpr[3];
    c.gpr[28] = c.gpr[30];
    c.gpr[31] = 0;
    match_records(c, record, c.gpr[27], 32)
}
pub(super) fn probe(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let record = word(m, c.gpr[28].wrapping_add(108))?;
    match_records(c, record, c.gpr[27], 20)
}
pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[31].wrapping_mul(12);
    let node = c.gpr[30].wrapping_add(offset).wrapping_add(108);
    let head = word(m, c.gpr[30].wrapping_add(100))?;
    let record = word(m, head)?;
    let current = word(m, node)?;
    c.gpr[28] = offset;
    c.gpr[31] = node;
    match_records(c, record, current, 36)
}

struct Links {
    prev: u32,
    next: u32,
}
impl Links {
    fn read(m: &Mem, base: u32) -> Option<Self> {
        Some(Self {
            prev: word(m, base.wrapping_add(112))?,
            next: word(m, base.wrapping_add(116))?,
        })
    }
}
pub(super) fn unlink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30].wrapping_add(c.gpr[28]);
    let links = Links::read(m, base)?;
    let dest = links.prev.wrapping_add(8);
    let tail = after_store(m, c.gpr[30].wrapping_add(104), dest, links.next)?;
    let current = after_store(m, c.gpr[31], dest, links.next)?;
    let record = after_store(m, tail, dest, links.next)?;
    store(m, dest, links.next)?;
    c.gpr[28] = base;
    c.gpr[0] = links.next;
    c.gpr[6] = record;
    match_records(c, record, current, 44)
}
pub(super) fn relink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[28];
    let links = Links::read(m, base)?;
    let head = c.gpr[30].wrapping_add(100);
    let successor = links.next.wrapping_add(4);
    let forward = base.wrapping_add(116);
    let first = after_store(m, head, successor, links.prev)?;
    // The second head read observes both preceding stores. Resolve any
    // byte overlap with the forward link before validating the last pointer.
    let mut bytes = first.to_be_bytes();
    let src = m.ram(head, 4)?;
    for (i, b) in m.ram(forward, 4)?.iter().enumerate() {
        if let Some(j) = src.iter().position(|p| std::ptr::eq(p, b)) {
            bytes[j] = first.to_be_bytes()[i];
        }
    }
    let old = u32::from_be_bytes(bytes);
    let back = old.wrapping_add(4);
    m.ram(back, 4)?;
    m.write_u32(successor, links.prev).unwrap();
    m.write_u32(forward, first).unwrap();
    m.write_u32(back, c.gpr[31]).unwrap();
    m.write_u32(head, c.gpr[31]).unwrap();
    m.write_u32(base.wrapping_add(112), 0).unwrap();
    c.gpr[3] = old;
    c.gpr[0] = 0;
    Some(0x801f_4d24)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[31].wrapping_add(1);
    c.gpr[28] = c.gpr[28].wrapping_add(12);
    let index = c.gpr[31] as i32;
    branch(c, index.cmp(&10), index < 10, 0x801f_4c60, 16)
}
