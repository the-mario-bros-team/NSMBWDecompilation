//! GKI arena descriptors and chained free blocks.
use super::*;

struct Pool {
    index: u32,
    aligned: u32,
    stride: u32,
    count: u32,
    arena: u32,
}
pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let aligned = c.gpr[4].wrapping_add(3) & !3;
    let pool = Pool {
        index: c.gpr[3] & 255,
        aligned,
        stride: aligned.wrapping_add(12) & 0xffff,
        count: c.gpr[5],
        arena: c.gpr[6],
    };
    let table = CONTROL + pool.index * 4;
    let record = CONTROL + pool.index * 16;
    let total = pool.stride.wrapping_mul(pool.count);
    let stride_field = CONTROL + pool.index * 2 - 0x759c;
    m.ram(table - 0x75e4, 40)?;
    m.ram(record - 0x7674, 16)?;
    m.ram(stride_field, 2)?;
    m.write_u32(table - 0x75e4, pool.arena).unwrap();
    m.write_u32(table - 0x75c0, pool.arena.wrapping_add(total))
        .unwrap();
    m.write_u16(stride_field, pool.stride as u16).unwrap();
    for (i, value) in [pool.aligned, pool.count, 0, 0].into_iter().enumerate() {
        m.write_u16(record - 0x766c + 2 * i as u32, value as u16)
            .unwrap();
    }
    m.write_u32(record - 0x7674, pool.arena).unwrap();
    c.gpr[7] = 0;
    c.gpr[4] = 0;
    c.gpr[9] = aligned;
    c.gpr[25] = table;
    c.gpr[26] = aligned.wrapping_add(12);
    c.gpr[8] = pool.stride;
    c.gpr[12] = aligned & 0xffff;
    c.gpr[10] = ARENA;
    c.gpr[11] = record;
    c.gpr[0] = pool.index * 16;
    c.gpr[24] = total;
    branch(
        c,
        (pool.count as i32).cmp(&0),
        pool.count == 0,
        0x801f_6cb4,
        116,
    )
}
pub(super) fn large(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[5];
    c.gpr[11] = count.wrapping_add(0xfff8);
    branch(c, count.cmp(&8), count <= 8, 0x801f_6c68, 16)
}
pub(super) fn groups(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[11] & 0xffff;
    c.gpr[12] = n;
    c.gpr[27] = 0xddbb_0000;
    c.gpr[11] = (n + 7) >> 3;
    c.gpr[24] = 0xf0;
    c.gpr[26] = MARKER;
    c.gpr[25] = 0;
    c.ctr = c.gpr[11];
    branch(c, n.cmp(&0), n == 0, 0x801f_6c68, 40)
}

struct Block {
    base: u32,
    trailer: u32,
    link: u32,
    next: u32,
}
struct Header {
    tag: u8,
    pool: u8,
    status: u8,
    marker: u32,
}
impl Header {
    fn live(c: &Cpu, reg: usize) -> Self {
        Self {
            tag: c.gpr[reg] as u8,
            pool: c.gpr[3] as u8,
            status: c.gpr[reg + 1] as u8,
            marker: c.gpr[reg + 2],
        }
    }
    fn write(&self, m: &mut Mem, blocks: &[Block]) -> Option<()> {
        for b in blocks {
            m.ram(b.base.wrapping_add(4), 3)?;
            m.ram(b.trailer, 4)?;
            m.ram(b.link, 4)?;
        }
        for b in blocks {
            let fields = b.base.wrapping_add(4);
            m.write_u8(fields + 1, self.tag).unwrap();
            m.write_u8(fields, self.pool).unwrap();
            m.write_u8(fields + 2, self.status).unwrap();
            m.write_u32(b.trailer, self.marker).unwrap();
            m.write_u32(b.link, b.next).unwrap();
        }
        Some(())
    }
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let stride = c.gpr[8];
    let size = c.gpr[9];
    let addr = |i: u32| c.gpr[6].wrapping_add(i.wrapping_mul(stride));
    let blocks: [Block; 3] = std::array::from_fn(|i| {
        let base = addr(i as u32);
        Block {
            base,
            trailer: base.wrapping_add(size).wrapping_add(8),
            link: base,
            next: base.wrapping_add(stride),
        }
    });
    Header::live(c, 24).write(m, &blocks)?;
    let addresses: [u32; 8] = std::array::from_fn(|i| addr(i as u32 + 1));
    for (i, reg) in [18, 19, 20, 21, 22, 23, 4, 6].into_iter().enumerate() {
        c.gpr[reg] = addresses[i];
    }
    for (i, reg) in [27, 28, 31, 30, 29, 12, 11].into_iter().enumerate() {
        c.gpr[reg] = addresses[i].wrapping_add(size);
    }
    c.gpr[7] = c.gpr[7].wrapping_add(8);
    Some(c.pc + 128)
}
pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let blocks = [
        (20, 31, 19, 21),
        (21, 30, 20, 22),
        (22, 29, 21, 23),
        (23, 12, 22, 4),
        (4, 11, 23, 6),
    ]
    .map(|(base, trailer, prev, next)| Block {
        base: c.gpr[base],
        trailer: c.gpr[trailer].wrapping_add(8),
        link: c.gpr[prev].wrapping_add(c.gpr[8]),
        next: c.gpr[next],
    });
    Header::live(c, 24).write(m, &blocks)?;
    repeat(c, 0x801f_6b80, 104)
}
pub(super) fn remainder(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let filled = c.gpr[7] & 0xffff;
    let count = c.gpr[5];
    c.gpr[12] = filled;
    c.gpr[31] = MARKER;
    c.gpr[11] = count.wrapping_sub(filled);
    c.gpr[29] = 0xf0;
    c.gpr[30] = 0;
    c.ctr = c.gpr[11];
    branch(c, filled.cmp(&count), filled >= count, 0x801f_6cb4, 36)
}
pub(super) fn single(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[6];
    let payload_end = base.wrapping_add(c.gpr[9]);
    let next = base.wrapping_add(c.gpr[8]);
    Header::live(c, 29).write(
        m,
        &[Block {
            base,
            trailer: payload_end.wrapping_add(8),
            link: base,
            next,
        }],
    )?;
    c.gpr[5] = payload_end;
    c.gpr[4] = base;
    c.gpr[7] = c.gpr[7].wrapping_add(1);
    c.gpr[6] = next;
    repeat(c, 0x801f_6c8c, 40)
}
pub(super) fn end(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[10].wrapping_add(HIGH).wrapping_add(c.gpr[0]);
    let slot = base.wrapping_sub(0x7670);
    m.ram(slot, 4)?;
    store(m, c.gpr[4], 0)?;
    m.write_u32(slot, c.gpr[4]).unwrap();
    c.gpr[3] = base;
    c.gpr[5] = 0;
    c.gpr[11] = c.gpr[1].wrapping_add(64);
    call(c, 0x802d_cd9c, c.pc + 28)
}
