//! Retrace history and the two timeout counters.
use super::*;

fn history(c: &Cpu) -> u32 {
    c.gpr[30].wrapping_add(0x148)
}
pub(super) fn query(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3..6].fill(0);
    call(c, 0x801b_6a40, c.pc + 16)
}
pub(super) fn start<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = history(c);
    m.ram(addr, 4)?;
    if CLEAR {
        check_words(c, m, &[0x4eb4, 0x4ea4])?;
        write(c, m, 0x4eb4, 0);
        write(c, m, 0x4ea4, 0);
    }
    c.gpr[3] = addr;
    c.ctr = 10;
    test(c, m)
}
pub(super) fn test(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = word(m, c.gpr[3])?;
    c.gpr[0] = entry;
    compare(c, (entry as i32).cmp(&0));
    Some(if entry == 0 { 0x801b_c174 } else { 0x801b_c180 })
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, history(c), 0)?;
    c.gpr[0] = 0;
    Some(0x801b_c188)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(4);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_c168 } else { 0x801b_c188 })
}
pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, history(c))?;
    c.gpr[0] = value;
    branch(c, (value as i32).cmp(&0), value == 0, 0x801b_c200, 12)
}
struct Counter {
    elapsed: u32,
    limit: u32,
}
impl Counter {
    fn read(c: &Cpu, m: &Mem, second: bool) -> Option<Self> {
        let (elapsed, limit) = if second {
            (0x4ea0, 0x4ea8)
        } else {
            (0x4ea4, 0x4eb0)
        };
        Some(Self {
            elapsed: get(c, m, elapsed)?,
            limit: get(c, m, limit)?,
        })
    }
    fn compare(&self, c: &mut Cpu) {
        c.gpr[3] = self.elapsed;
        c.gpr[0] = self.limit;
        compare(c, self.elapsed.cmp(&self.limit))
    }
}
pub(super) fn below<const SECOND: bool, const DEST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let counter = Counter::read(c, m, SECOND)?;
    counter.compare(c);
    Some(if counter.elapsed < counter.limit {
        DEST
    } else {
        c.pc + 16
    })
}
pub(super) fn cached<const RESET: bool, const SECOND: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let previous = get(c, m, if SECOND { 0x6104 } else { 0x6108 })?;
    let current = get(c, m, if SECOND { 0x4e24 } else { 0x4e20 })?;
    if RESET {
        let limit = get(c, m, 0x4eac)?;
        check_words(c, m, &[0x4ea4, 0x4ea0, 0x4eb0])?;
        write(c, m, 0x4ea4, 0);
        write(c, m, 0x4ea0, 0);
        write(c, m, 0x4eb0, limit);
    }
    c.gpr[3] = previous;
    c.gpr[0] = current;
    compare(c, (previous as i32).cmp(&(current as i32)));
    Some(match (SECOND, previous == current) {
        (true, true) => 0x801b_c338,
        (true, false) => 0x801b_c310,
        (false, true) => 0x801b_c284,
        (false, false) => 0x801b_c250,
    })
}
pub(super) fn expired<const RESET: bool, const SECOND: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut counter = Counter::read(c, m, SECOND)?;
    if RESET {
        if !SECOND {
            counter.limit = get(c, m, 0x4eac)?;
        }
        counter.elapsed = 0;
        write(c, m, if SECOND { 0x4ea0 } else { 0x4ea4 }, 0);
        if !SECOND {
            write(c, m, 0x4eb0, counter.limit);
        }
    }
    counter.compare(c);
    Some(match (SECOND, counter.elapsed != counter.limit) {
        (true, true) => 0x801b_c358,
        (true, false) => 0x801b_c348,
        (false, true) => 0x801b_c29c,
        (false, false) => 0x801b_c294,
    })
}
pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = history(c);
    m.ram(start, 40)?;
    check_words(
        c,
        m,
        &[
            0x4e2c, 0x4e30, 0x4e20, 0x4e24, 0x4eac, 0x4ea4, 0x6108, 0x6104,
        ],
    )?;
    write(c, m, 0x4e2c, 1);
    write(c, m, 0x4e30, 1);
    for i in 0..10 {
        m.write_u32(start + i * 4, 1).unwrap();
    }
    // Sample only after the history stores and before either cached word changes.
    let first = get(c, m, 0x4e20).unwrap();
    let second = get(c, m, 0x4e24).unwrap();
    let limit = get(c, m, 0x4eac).unwrap();
    let elapsed = get(c, m, 0x4ea4).unwrap();
    write(c, m, 0x6108, first);
    write(c, m, 0x6104, second);
    c.gpr[0] = elapsed;
    c.gpr[3] = limit;
    c.gpr[5] = first;
    c.gpr[4] = second;
    branch(c, limit.cmp(&elapsed), limit <= elapsed, 0x801b_c3c4, 88)
}
pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let limit = get(c, m, 0x4eac)?;
    store(m, sda(c, 0x4eb0), limit)?;
    c.gpr[0] = limit;
    c.gpr[11] = c.gpr[1].wrapping_add(752);
    call(c, 0x802d_cdbc, c.pc + 16)
}
