//! E1 GKI buffer pools and event masks. Field layout follows src/runtime/input.rs.
//! Every call, failed guard and loop branch returns to the dispatcher. Only
//! the current block's live registers supply its pool and header addresses.

use super::{compare, store, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

mod native;

const DEPTH: u32 = 0x803a_52c8;
const MASK_END: u32 = 0x803a_531c;
const FREE_BASE: u32 = DEPTH + 0x3_0000;
const EVENTS: u32 = 0x803c_dad0;
const GUARD: u32 = 0xddba_ddba;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_6fb0, 10) => (0x0e80_aa10_a9e7_c656, enter::<true>),
        (0x801f_6ff8, 4) => (0x149e_dc22_a15b_744e, begin_search),
        (0x801f_7008, 10) => (0xa5d8_5f3f_f201_f869, check_size),
        (0x801f_7030, 4) => (0x3baa_75d5_f0de_547d, search_limit::<true>),
        (0x801f_7034, 3) => (0x8c78_71e7_400f_56e0, search_limit::<false>),
        (0x801f_7040, 3) => (0x2f04_61d9_f5c6_0140, check_fit),
        (0x801f_7070, 4) => (0x08f9_ab8d_cae8_d364, begin_allocation),
        (0x801f_7080, 8) => (0xce7a_bf75_6028_94be, check_exclusion),
        (0x801f_70a0, 6) => (0x24eb_1b1a_1ec7_8e2d, check_capacity),
        (0x801f_70b8, 5) => (0x5c17_870c_55a3_5bae, pop_head),
        (0x801f_70d4, 7) => (0xb5bb_2e56_957d_9dd1, increment_used),
        (0x801f_70f0, 3) => (0x61e4_a6cf_b2f7_9d16, raise_high_water),
        (0x801f_7100, 8) => (0x0df0_77d2_5925_5560, mark_allocated),
        (0x801f_7120, 4) => (0x022b_7648_5c70_90a5, allocation_limit::<true>),
        (0x801f_7124, 3) => (0x178a_7bf7_0621_5358, allocation_limit::<false>),
        (0x801f_7138, 6) => (0x0280_b9c9_e958_a81e, leave::<true>),
        (0x801f_7150, 11) => (0x88f5_800a_ea79_b474, enter_indexed::<false>),
        (0x801f_7188, 7) => (0xda0f_1971_7254_628e, pool_capacity),
        (0x801f_71a4, 5) => (0xcb3e_eda7_64a2_b05d, pop_indexed),
        (0x801f_71c0, 7) => (0xb5bb_2e56_957d_9dd1, increment_indexed),
        (0x801f_71dc, 3) => (0x61e7_dacf_b2fa_2b49, raise_indexed),
        (0x801f_71ec, 8) => (0xff95_73db_44d4_3a87, mark_indexed),
        (0x801f_7220, 6) => (0x0280_b9c9_e958_a81e, leave::<true>),
        (0x801f_7240, 8) => (0xa9e3_e5ce_76b2_6350, enter::<false>),
        (0x801f_7260, 3) => (0x51c7_6d12_a085_8252, locate_header),
        (0x801f_7274, 3) => (0x08fe_a9c6_d750_1ec7, check_pool::<true>),
        (0x801f_7280, 7) => (0xd9f2_a7c5_15e1_59c8, pool_size),
        (0x801f_72a0, 3) => (0x81ed_bcb2_ef24_12a7, locate_guard),
        (0x801f_72b4, 9) => (0xa752_2b94_8a1b_ee95, check_guard),
        (0x801f_72f0, 3) => (0x36d1_7657_46dc_b676, check_state),
        (0x801f_7314, 3) => (0x127f_19c3_6919_3cca, check_pool::<false>),
        (0x801f_733c, 9) => (0x2231_c6a8_7664_4753, load_tail),
        (0x801f_7360, 2) => (0x6d44_3678_92ff_c30b, link_previous),
        (0x801f_736c, 9) => (0x9390_3e61_38b9_7e48, mark_free),
        (0x801f_7390, 3) => (0x70d8_f038_d1b4_f51b, decrement_used),
        (0x801f_739c, 5) => (0x9c74_ea87_8186_0f2a, leave::<false>),
        (0x801f_8670, 9) => (0xf5ab_7d73_f65d_856d, enter_indexed::<true>),
        (0x801f_86a0, 22) => (0xf53e_46cf_512c_bf61, send_event),
        (0x801f_86f8, 7) => (0x1aeb_5ca2_dd2c_e4c6, leave_event),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// GKI_getbuf and GKI_freebuf index the same 16-byte records from
// different bases. The native records recheck the mirror at entry.
struct Pool {
    head: u32,
    tail: u32,
    size: u32,
    capacity: u32,
    used: u32,
    high: u32,
}

impl Pool {
    fn at(head: u32) -> Self {
        Self {
            head,
            tail: head.wrapping_add(4),
            size: head.wrapping_add(8),
            capacity: head.wrapping_add(10),
            used: head.wrapping_add(12),
            high: head.wrapping_add(14),
        }
    }

    fn for_get(base: u32) -> Self {
        Self::at(base.wrapping_sub(0x7674))
    }

    fn for_free(base: u32) -> Self {
        Self::at(base.wrapping_sub(0x7620))
    }

    fn size(&self, mem: &Mem) -> Option<u32> {
        native::access(mem, self, |q| u32::from(q.size)).or_else(|| half(mem, self.size))
    }
}

struct Header {
    next: u32,
    pool: u32,
    owner: u32,
    state: u32,
}

impl Header {
    fn at(block: u32) -> Self {
        Self {
            next: block,
            pool: block.wrapping_add(4),
            owner: block.wrapping_add(5),
            state: block.wrapping_add(6),
        }
    }
}

fn half(mem: &Mem, addr: u32) -> Option<u32> {
    Some(u16::from_be_bytes(mem.ram(addr, 2)?.try_into().ok()?) as u32)
}

fn save_frame(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let frame = sp.wrapping_sub(16);
    mem.ram(frame, 24)?;
    mem.write_u32(frame, sp).unwrap();
    mem.write_u32(frame + 20, cpu.lr).unwrap();
    mem.write_u32(frame + 12, cpu.gpr[31]).unwrap();
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = frame;
    Some(frame)
}

fn enter<const GET: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = save_frame(cpu, mem)?;
    let argument = cpu.gpr[3];
    compare(cpu, (argument as i32).cmp(&0));
    if GET {
        mem.write_u32(frame + 8, cpu.gpr[30]).unwrap();
        cpu.gpr[4] = DEPTH;
        cpu.gpr[30] = MASK_END;
        Some(if argument == 0 {
            0x801f_6fd8
        } else {
            0x801f_6ff8
        })
    } else {
        cpu.gpr[5] = 0x8034_73f8;
        Some(if argument == 0 {
            0x801f_72d8
        } else {
            0x801f_7260
        })
    }
}

fn leave<const GET: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = cpu.gpr[1];
    let lr = word(mem, frame.wrapping_add(20))?;
    let last = word(mem, frame.wrapping_add(12))?;
    if GET {
        cpu.gpr[30] = word(mem, frame.wrapping_add(8))?;
    }
    cpu.gpr[31] = last;
    cpu.gpr[0] = lr;
    cpu.gpr[1] = frame.wrapping_add(16);
    cpu.lr = lr;
    Some(lr & !3)
}

fn begin_search(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let base = cpu.gpr[30].wrapping_add(0x3_0000);
    let count = mem.ram(base.wrapping_sub(0x7579), 1)?[0];
    cpu.gpr[4] = base;
    cpu.gpr[5] = u32::from(count);
    cpu.gpr[31] = 0;
    Some(0x801f_7034)
}

fn ordered_pool(cpu: &Cpu, mem: &Mem) -> Option<u32> {
    let order = cpu.gpr[30].wrapping_add(0x3_0000 - 0x7582);
    Some(u32::from(
        mem.ram(order.wrapping_add(cpu.gpr[31] & 0xff), 1)?[0],
    ))
}

fn check_size(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let offset = ordered_pool(cpu, mem)? * 16 + 0x3_0000;
    let pool = Pool::for_get(cpu.gpr[30].wrapping_add(offset));
    let size = pool.size(mem)?;
    let order = cpu.gpr[3].cmp(&size);
    cpu.gpr[0] = size;
    cpu.gpr[4] = offset;
    compare(cpu, order);
    Some(if order.is_gt() {
        0x801f_7030
    } else {
        0x801f_7040
    })
}

// Only the index used for comparison is narrowed. The live iterator in
// r31 retains the full increment, including on entry after a split.
fn compare_index<const ADVANCE: bool>(cpu: &mut Cpu, count: u32) -> std::cmp::Ordering {
    if ADVANCE {
        cpu.gpr[31] = cpu.gpr[31].wrapping_add(1);
    }
    let index = cpu.gpr[31] & 0xff;
    cpu.gpr[0] = index;
    let order = index.cmp(&count);
    compare(cpu, order);
    order
}

fn search_limit<const ADVANCE: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = compare_index::<ADVANCE>(cpu, cpu.gpr[5]);
    Some(if order.is_lt() {
        0x801f_7008
    } else {
        0x801f_7040
    })
}

fn check_fit(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = compare_index::<false>(cpu, cpu.gpr[5]);
    Some(if order.is_eq() {
        0x801f_704c
    } else {
        0x801f_706c
    })
}

fn begin_allocation(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // GKI_disable has run. The order count may have changed.
    let base = cpu.gpr[30].wrapping_add(0x3_0000);
    let count = mem.ram(base.wrapping_sub(0x7579), 1)?[0];
    cpu.gpr[5] = 1;
    cpu.gpr[6] = base;
    cpu.gpr[7] = u32::from(count);
    Some(0x801f_7124)
}

fn allocation_limit<const ADVANCE: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = compare_index::<ADVANCE>(cpu, cpu.gpr[7]);
    Some(if order.is_lt() {
        0x801f_7080
    } else {
        0x801f_7130
    })
}

fn check_exclusion(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mask = half(mem, cpu.gpr[6].wrapping_sub(0x7584))?;
    let pool = ordered_pool(cpu, mem)?;
    let excluded = mask & cpu.gpr[5].checked_shl(pool & 63).unwrap_or(0);
    cpu.gpr[0] = excluded;
    cpu.gpr[3] = mask;
    cpu.gpr[4] = pool;
    compare(cpu, excluded.cmp(&0));
    Some(if excluded == 0 {
        0x801f_70a0
    } else {
        0x801f_7120
    })
}

fn enter_indexed<const EVENT: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = save_frame(cpu, mem)?;
    mem.write_u32(frame + 8, cpu.gpr[30]).unwrap();
    let index = cpu.gpr[3];
    if EVENT {
        cpu.gpr[30] = index;
        cpu.gpr[31] = cpu.gpr[4];
        compare(cpu, index.cmp(&8));
        Some(if index < 8 { 0x801f_869c } else { 0x801f_8694 })
    } else {
        cpu.gpr[4] = DEPTH;
        cpu.gpr[30] = MASK_END;
        cpu.gpr[31] = index;
        compare(cpu, index.cmp(&9));
        Some(if index < 9 { 0x801f_7184 } else { 0x801f_717c })
    }
}

fn send_event(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // The mask stack, the depth byte and the event slots are disjoint.
    // A byte index can wrap on push and pop, including at depth 255.
    let task = cpu.gpr[30] as u8;
    let index = u32::from(task) * 2;
    let slot = EVENTS + index;
    let pending = half(mem, slot)? as u16;
    super::gki::save_mask(mem, cpu.gpr[3])?;
    let mask = native::event(task, pending, cpu.gpr[31] as u16);
    mem.write_u16(slot, mask).unwrap();
    // save_mask checked all reachable slots, including the wrapped one.
    let (offset, restored, _) = super::gki::restore_mask(mem).unwrap();
    cpu.gpr[0] = offset;
    cpu.gpr[3] = restored;
    cpu.gpr[4] = FREE_BASE + index;
    cpu.gpr[5] = DEPTH + offset;
    cpu.gpr[6] = DEPTH;
    cpu.gpr[7] = DEPTH & 0xffff_0000;
    cpu.lr = 0x801f_86f8;
    cpu.calls += 1;
    Some(0x801b_1180)
}

fn leave_event(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let next = leave::<true>(cpu, mem)?;
    cpu.gpr[3] = 0;
    Some(next)
}

fn pool_capacity(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let offset = (cpu.gpr[31] & 255) * 16;
    let base = cpu.gpr[30].wrapping_add(0x3_0000 + offset);
    let available = capacity(cpu, mem, base)?;
    cpu.gpr[31] = offset;
    Some(if available { 0x801f_71a4 } else { 0x801f_720c })
}

fn check_capacity(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let base = cpu.gpr[6].wrapping_add((cpu.gpr[4] & 0xff) * 16);
    Some(if capacity(cpu, mem, base)? {
        0x801f_70b8
    } else {
        0x801f_7120
    })
}

fn capacity(cpu: &mut Cpu, mem: &Mem, base: u32) -> Option<bool> {
    let pool = Pool::for_get(base);
    let (used, capacity) = native::access(mem, &pool, |q| (u32::from(q.used), u32::from(q.total)))
        .or_else(|| Some((half(mem, pool.used)?, half(mem, pool.capacity)?)))?;
    cpu.gpr[0] = capacity;
    cpu.gpr[3] = used;
    cpu.gpr[4] = base;
    compare(cpu, used.cmp(&capacity));
    Some(used < capacity)
}

fn pop_head(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let empty = unlink(cpu, mem, 30)?;
    Some(if empty { 0x801f_70cc } else { 0x801f_70d4 })
}

fn pop_indexed(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let empty = unlink(cpu, mem, 31)?;
    Some(if empty { 0x801f_71b8 } else { 0x801f_71c0 })
}

fn unlink(cpu: &mut Cpu, mem: &mut Mem, register: usize) -> Option<bool> {
    let pool = Pool::for_get(cpu.gpr[4]);
    let block = word(mem, pool.head)?;
    let next = word(mem, block)?;
    let block = native::access(mem, &pool, |q| q.unlink(next)).unwrap_or(block);
    mem.write_u32(pool.head, next).unwrap();
    cpu.gpr[0] = next;
    cpu.gpr[register] = block;
    compare(cpu, (next as i32).cmp(&0));
    Some(next == 0)
}

fn increment_used(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    Some(if increment(cpu, mem)? {
        0x801f_70f0
    } else {
        0x801f_70f8
    })
}

fn increment_indexed(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    Some(if increment(cpu, mem)? {
        0x801f_71dc
    } else {
        0x801f_71e4
    })
}

fn increment(cpu: &mut Cpu, mem: &mut Mem) -> Option<bool> {
    let pool = Pool::for_get(cpu.gpr[4]);
    mem.ram(pool.used, 4)?;
    let (used, high, raised) = native::access(mem, &pool, native::FreeQueue::increment)
        .unwrap_or_else(|| {
            let used = mem.read_u16(pool.used).unwrap().wrapping_add(1);
            let high = mem.read_u16(pool.high).unwrap();
            (used, high, used > high)
        });
    mem.write_u16(pool.used, used).unwrap();
    cpu.gpr[0] = u32::from(high);
    cpu.gpr[3] = u32::from(used);
    compare(cpu, used.cmp(&high));
    Some(raised)
}

fn call_enable(cpu: &mut Cpu, resume: u32) -> Option<u32> {
    cpu.lr = resume;
    cpu.calls += 1;
    Some(0x801f_8730)
}

fn raise_high_water(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    raise(cpu, mem, 0x801f_70fc)
}

fn raise_indexed(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    raise(cpu, mem, 0x801f_71e8)
}

fn raise(cpu: &mut Cpu, mem: &mut Mem, resume: u32) -> Option<u32> {
    let pool = Pool::for_get(cpu.gpr[4]);
    mem.ram(pool.used, 4)?;
    let used = native::access(mem, &pool, native::FreeQueue::raise)
        .unwrap_or_else(|| mem.read_u16(pool.used).unwrap());
    mem.write_u16(pool.high, used).unwrap();
    cpu.gpr[0] = u32::from(used);
    call_enable(cpu, resume)
}

fn mark_allocated(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    mark(cpu, mem, Header::at(cpu.gpr[30]), 0x801f_7138)
}

fn mark_indexed(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    mark(cpu, mem, Header::at(cpu.gpr[31]), 0x801f_7220)
}

fn mark(cpu: &mut Cpu, mem: &mut Mem, header: Header, next: u32) -> Option<u32> {
    mem.ram(header.next, 8)?;
    let allocated = native::allocated(cpu.gpr[3] as u8);
    mem.write_u8(header.owner, allocated.task).unwrap();
    mem.write_u8(header.state, allocated.status).unwrap();
    mem.write_u32(header.next, allocated.next).unwrap();
    mem.write_u8(header.next + 7, allocated.kind).unwrap();
    cpu.gpr[0] = allocated.kind.into();
    cpu.gpr[3] = header.next + 8;
    cpu.gpr[4] = allocated.status.into();
    Some(next)
}

fn locate_header(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let block = cpu.gpr[3].wrapping_sub(8);
    cpu.gpr[0] = block & 1;
    cpu.gpr[31] = block;
    compare(cpu, (block & 1).cmp(&0));
    Some(if block & 1 == 0 {
        0x801f_7274
    } else {
        0x801f_726c
    })
}

fn check_pool<const FOR_SIZE: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let header = Header::at(cpu.gpr[31]);
    let pool = u32::from(mem.ram(header.pool, 1)?[0]);
    cpu.gpr[0] = pool;
    compare(cpu, pool.cmp(&9));
    // The size check and the final check have different failure paths.
    if FOR_SIZE {
        Some(if pool < 9 { 0x801f_7280 } else { 0x801f_729c })
    } else {
        Some(if pool < 9 { 0x801f_7338 } else { 0x801f_7320 })
    }
}

fn pool_size(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let base = FREE_BASE + (cpu.gpr[0] & 0xff) * 16;
    let pool = Pool::for_free(base);
    cpu.gpr[0] = pool.size(mem)?;
    cpu.gpr[4] = base;
    Some(0x801f_72a0)
}

fn locate_guard(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let end = cpu.gpr[3].wrapping_add(cpu.gpr[0]);
    cpu.gpr[0] = end & 1;
    cpu.gpr[4] = end;
    compare(cpu, (end & 1).cmp(&0));
    Some(if end & 1 == 0 {
        0x801f_72b4
    } else {
        0x801f_72ac
    })
}

fn check_guard(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let guard = word(mem, cpu.gpr[4])?;
    let corrupt = u32::from(guard != GUARD);
    cpu.gpr[0] = corrupt;
    cpu.gpr[3] = GUARD.wrapping_sub(guard);
    cpu.gpr[4] = guard;
    compare(cpu, corrupt.cmp(&0));
    Some(if corrupt == 0 {
        0x801f_72f0
    } else {
        0x801f_72d8
    })
}

fn check_state(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let header = Header::at(cpu.gpr[31]);
    let state = u32::from(mem.ram(header.state, 1)?[0]);
    cpu.gpr[0] = state;
    compare(cpu, state.cmp(&1));
    Some(if state == 1 { 0x801f_7314 } else { 0x801f_72fc })
}

fn load_tail(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // Read the pool id again after GKI_disable.
    let header = Header::at(cpu.gpr[31]);
    let offset = u32::from(mem.ram(header.pool, 1)?[0]) * 16;
    let base = FREE_BASE + offset;
    let pool = Pool::for_free(base);
    let tail = native::access(mem, &pool, |q| q.last).or_else(|| word(mem, pool.tail))?;
    cpu.gpr[0] = offset;
    cpu.gpr[3] = tail;
    cpu.gpr[4] = base;
    compare(cpu, (tail as i32).cmp(&0));
    Some(if tail == 0 { 0x801f_7368 } else { 0x801f_7360 })
}

fn link_previous(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[3], cpu.gpr[31])?;
    Some(0x801f_736c)
}

fn mark_free(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pool = Pool::for_free(cpu.gpr[4]);
    let header = Header::at(cpu.gpr[31]);
    mem.ram(header.next, 7)?;
    mem.ram(pool.used, 2)?;
    mem.ram(pool.tail, 4)?;
    let (tail, link, state, owner) = native::access(mem, &pool, |q| {
        let cleared = q.release(header.next);
        (q.last, cleared.next, cleared.status, cleared.task)
    })
    .unwrap_or((header.next, 0, 0, 0xf0));
    mem.write_u32(pool.tail, tail).unwrap();
    mem.write_u32(header.next, link).unwrap();
    mem.write_u8(header.state, state).unwrap();
    mem.write_u8(header.owner, owner).unwrap();
    // The header may overlap the used count, including via a RAM mirror.
    let used = u32::from(mem.read_u16(pool.used).unwrap());
    cpu.gpr[0] = owner.into();
    cpu.gpr[3] = used;
    compare(cpu, used.cmp(&0));
    Some(if used == 0 { 0x801f_7398 } else { 0x801f_7390 })
}

fn decrement_used(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pool = Pool::for_free(cpu.gpr[4]);
    mem.ram(pool.used, 2)?;
    let used = native::access(mem, &pool, |q| q.decrement(cpu.gpr[3]))
        .unwrap_or_else(|| cpu.gpr[3].wrapping_sub(1));
    mem.write_u16(pool.used, used as u16).unwrap();
    cpu.gpr[0] = used;
    call_enable(cpu, 0x801f_739c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, MSR_EE, XER_CA, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const SP: u32 = 0x8000_5000;
    const BLOCK: u32 = 0x9000_3000;
    const OTHER: u32 = 0x8000_7000;
    const POOL: u32 = 0x803c_dca8;
    const ORDER: u32 = 0x803c_dd9a;
    const GET_BASE: u32 = MASK_END + 0x3_0000;

    struct NoIo;

    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected device read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected device write")
        }
    }

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for (addr, len) in [(SP - 16, 48), (BLOCK, 16), (OTHER, 16), (POOL, 32)] {
            mem.mark_code(addr, len).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers() -> Cpu {
        let mut cpu = Cpu::new();
        cpu.gpr = std::array::from_fn(|i| (i as u32 + 1) * 0x0707_0707);
        cpu.gpr[1] = SP;
        cpu.gpr[3] = OTHER;
        cpu.gpr[4] = GET_BASE;
        cpu.gpr[6] = GET_BASE;
        cpu.gpr[30] = MASK_END;
        cpu.gpr[31] = BLOCK;
        cpu.cr = 0xf123_4567;
        cpu.xer = XER_SO | XER_CA;
        cpu.lr = 0x8000_1103;
        cpu.ctr = 17;
        cpu.msr = MSR_EE;
        cpu.calls = 7;
        cpu.cycles = 31;
        cpu
    }

    fn check_cpu(cpu: &Cpu, expected: &Cpu) {
        let snapshot = |state: &Cpu| {
            let mut data = Snap::saver();
            state.clone().snap(&mut data);
            data.into_bytes()
        };
        assert!(snapshot(cpu) == snapshot(expected));
        assert_eq!(cpu.calls, expected.calls);
        assert_eq!(cpu.exceptions, expected.exceptions);
        assert_eq!(cpu.tb_reads, expected.tb_reads);
    }

    #[test]
    fn native_records_match_allocation_and_event_steps_in_a_session() {
        let _session =
            guest_cpu::direct::Session::start_with_native(&[], false, false, select).unwrap();
        recorded_e1_blocks_match_steps_and_reject_patches();
        recorded_indexed_pool_and_event_blocks_match_steps();
        allocation_and_release_reread_fields_across_interrupt_calls();
        mirrored_queue_fields_keep_scalar_store_order_and_notifications();
        devices_and_partial_records_decline_without_effects();
        event_mask_wraps_depth_and_preserves_both_watched_writes();
    }

    #[test]
    fn allocation_and_release_reread_fields_across_interrupt_calls() {
        let mut mem = memory();
        let mut cpu = registers();
        mem.write_u8(ORDER + 9, 1).unwrap();
        mem.write_u16(POOL + 8, 64).unwrap();
        mem.write_u16(POOL + 10, 2).unwrap();
        mem.write_u32(POOL, BLOCK).unwrap();
        mem.write_u32(BLOCK, OTHER).unwrap();
        mem.write_u32(BLOCK + 4, 0x00f0_00ff).unwrap();
        cpu.gpr[3] = 64;
        assert_eq!(enter::<true>(&mut cpu, &mut mem), Some(0x801f_6ff8));
        assert_eq!(begin_search(&mut cpu, &mut mem), Some(0x801f_7034));
        assert_eq!(search_limit::<false>(&mut cpu, &mut mem), Some(0x801f_7008));
        assert_eq!(check_size(&mut cpu, &mut mem), Some(0x801f_7040));
        assert_eq!(check_fit(&mut cpu, &mut mem), Some(0x801f_706c));
        mem.write_u8(ORDER + 9, 2).unwrap();
        assert_eq!(begin_allocation(&mut cpu, &mut mem), Some(0x801f_7124));
        assert_eq!(cpu.gpr[7], 2);
        assert_eq!(
            allocation_limit::<false>(&mut cpu, &mut mem),
            Some(0x801f_7080)
        );
        assert_eq!(check_exclusion(&mut cpu, &mut mem), Some(0x801f_70a0));
        assert_eq!(check_capacity(&mut cpu, &mut mem), Some(0x801f_70b8));
        assert_eq!(pop_head(&mut cpu, &mut mem), Some(0x801f_70d4));
        assert_eq!(mem.read_u32(POOL), Ok(OTHER));
        assert_eq!(increment_used(&mut cpu, &mut mem), Some(0x801f_70f0));
        assert_eq!(raise_high_water(&mut cpu, &mut mem), Some(0x801f_8730));
        assert_eq!((cpu.lr, cpu.calls, cpu.msr), (0x801f_70fc, 8, MSR_EE));
        assert_eq!(mem.read_u32(POOL + 12), Ok(0x0001_0001));
        assert_eq!(mem.read_u32(BLOCK), Ok(OTHER));
        cpu.gpr[3] = 0x105;
        assert_eq!(mark_allocated(&mut cpu, &mut mem), Some(0x801f_7138));
        assert_eq!(mem.read_u32(BLOCK), Ok(0));
        assert_eq!(mem.read_u32(BLOCK + 4), Ok(0x0005_0100));
        assert_eq!(leave::<true>(&mut cpu, &mut mem), Some(0x8000_1100));
        assert_eq!((cpu.gpr[1], cpu.gpr[3]), (SP, BLOCK + 8));

        mem.write_u32(BLOCK + 8 + 64, GUARD).unwrap();
        assert_eq!(enter::<false>(&mut cpu, &mut mem), Some(0x801f_7260));
        assert_eq!(locate_header(&mut cpu, &mut mem), Some(0x801f_7274));
        assert_eq!(check_pool::<true>(&mut cpu, &mut mem), Some(0x801f_7280));
        assert_eq!(pool_size(&mut cpu, &mut mem), Some(0x801f_72a0));
        assert_eq!(locate_guard(&mut cpu, &mut mem), Some(0x801f_72b4));
        assert_eq!(check_guard(&mut cpu, &mut mem), Some(0x801f_72f0));
        assert_eq!(check_state(&mut cpu, &mut mem), Some(0x801f_7314));
        assert_eq!(check_pool::<false>(&mut cpu, &mut mem), Some(0x801f_7338));
        mem.write_u8(BLOCK + 4, 1).unwrap();
        mem.write_u32(POOL + 16 + 4, OTHER).unwrap();
        mem.write_u16(POOL + 16 + 12, 3).unwrap();
        assert_eq!(load_tail(&mut cpu, &mut mem), Some(0x801f_7360));
        assert_eq!(link_previous(&mut cpu, &mut mem), Some(0x801f_736c));
        assert_eq!(mem.read_u32(OTHER), Ok(BLOCK));
        assert_eq!(mem.read_u32(POOL + 16 + 4), Ok(OTHER));
        assert_eq!(mark_free(&mut cpu, &mut mem), Some(0x801f_7390));
        assert_eq!(mem.read_u32(POOL + 16 + 4), Ok(BLOCK));
        assert_eq!(mem.read_u32(BLOCK + 4), Ok(0x01f0_0000));
        assert_eq!(decrement_used(&mut cpu, &mut mem), Some(0x801f_8730));
        assert_eq!((cpu.lr, cpu.calls, cpu.msr), (0x801f_739c, 9, MSR_EE));
        assert_eq!(mem.read_u16(POOL + 16 + 12), Ok(2));
        assert_eq!(mem.read_u16(POOL + 12), Ok(1));
        assert_eq!(leave::<false>(&mut cpu, &mut mem), Some(0x8000_1100));
        assert_eq!((cpu.gpr[1], cpu.cycles), (SP, 31));
    }

    #[test]
    fn diagnostics_and_exhaustion_return_to_separate_blocks() {
        let mut mem = memory();
        let mut cpu = registers();
        cpu.gpr[3] = 0;
        assert_eq!(enter::<true>(&mut cpu, &mut mem), Some(0x801f_6fd8));
        assert_eq!(enter::<false>(&mut cpu, &mut mem), Some(0x801f_72d8));
        cpu.gpr[31] = u32::MAX;
        cpu.gpr[5] = 0;
        assert_eq!(search_limit::<true>(&mut cpu, &mut mem), Some(0x801f_7040));
        assert_eq!(check_fit(&mut cpu, &mut mem), Some(0x801f_704c));
        cpu.gpr[7] = 1;
        assert_eq!(
            allocation_limit::<true>(&mut cpu, &mut mem),
            Some(0x801f_7130)
        );
        cpu.gpr[31] = BLOCK;
        cpu.gpr[4] = BLOCK + 8;
        mem.write_u8(BLOCK + 4, 9).unwrap();
        mem.write_u8(BLOCK + 6, 2).unwrap();
        mem.clear_dirty();
        assert_eq!(check_guard(&mut cpu, &mut mem), Some(0x801f_72d8));
        assert_eq!(check_state(&mut cpu, &mut mem), Some(0x801f_72fc));
        assert_eq!(check_pool::<false>(&mut cpu, &mut mem), Some(0x801f_7320));
        assert_eq!(cpu.cr, 0x3123_4567);
        assert_eq!((cpu.calls, cpu.xer), (7, XER_SO | XER_CA));
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn mirrored_queue_fields_keep_scalar_store_order_and_notifications() {
        let mut mem = memory();
        let mut cpu = registers();
        let view = mem.view();
        let chunk = view.offset(POOL, 16).unwrap() / CHUNK;
        view.watch(chunk);
        let generation = view.chunk_gen(chunk);
        let epoch = mem.code_epoch();
        cpu.gpr[4] = FREE_BASE;
        cpu.gpr[31] = (POOL + 7) | 0x4000_0000;
        assert_eq!(mark_free(&mut cpu, &mut mem), Some(0x801f_7390));
        assert_eq!(mem.read_u32(POOL + 4), Ok(cpu.gpr[31] & !255));
        assert_eq!(cpu.gpr[3], 0xf000);
        cpu.gpr[31] = (POOL + 12) | 0x4000_0000;
        assert_eq!(mark_free(&mut cpu, &mut mem), Some(0x801f_7398));
        assert_eq!(cpu.gpr[3], 0);
        assert_eq!(view.chunk_gen(chunk), generation + 8);
        assert_eq!(mem.code_epoch(), epoch + 8);
        assert_eq!(mem.dirty_pages().count(), 1);
    }

    fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
        let before = cpu.clone();
        let epoch = mem.code_epoch();
        assert!(run(cpu, mem).is_none());
        check_cpu(cpu, &before);
        assert_eq!(mem.code_epoch(), epoch);
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn devices_and_partial_records_decline_without_effects() {
        let mut mem = memory();
        let io = 0xcc00_0000;
        let end = 0x8180_0000;
        let cases: &[(Native, usize, u32)] = &[
            (enter::<true>, 1, end - 4),
            (enter::<false>, 1, io + 16),
            (leave::<true>, 1, io),
            (leave::<false>, 1, end - 23),
            (begin_search, 30, io - 0x3_0000 + 0x7579),
            (check_size, 30, io - 0x3_0000 + 0x7582),
            (begin_allocation, 30, io - 0x3_0000 + 0x7579),
            (check_exclusion, 30, io - 0x3_0000 + 0x7582),
            (check_exclusion, 6, io + 0x7584),
            (check_capacity, 6, io),
            (pop_head, 4, io + 0x7674),
            (increment_used, 4, end - 2 + 0x7668),
            (raise_high_water, 4, end - 2 + 0x7668),
            (mark_allocated, 30, end - 7),
            (check_pool::<true>, 31, io - 4),
            (check_pool::<false>, 31, end - 4),
            (check_guard, 4, io),
            (check_state, 31, end - 6),
            (load_tail, 31, io),
            (link_previous, 3, io),
            (mark_free, 31, end - 6),
            (mark_free, 4, end - 1 + 0x7614),
            (mark_free, 4, io + 0x761c),
            (decrement_used, 4, io + 0x7614),
        ];
        for &(run, reg, value) in cases {
            let mut cpu = registers();
            cpu.gpr[reg] = value;
            decline(run, &mut cpu, &mut mem);
        }
        mem.write_u32(POOL, io).unwrap();
        mem.clear_dirty();
        decline(pop_head, &mut registers(), &mut mem);
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let mut cpu = registers();
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        let value = [
            0,
            1,
            2,
            8,
            9,
            15,
            16,
            31,
            32,
            63,
            64,
            65,
            255,
            256,
            0x8000_0000,
            u32::MAX,
        ][case];
        let offset = case as u32 & 3;
        let block = BLOCK + offset;
        let used = [0, 1, 2, u16::MAX][case % 4];
        let next = [0, OTHER, BLOCK, u32::MAX][case % 4];
        let pool_id = value & 255;
        cpu.pc = pc;
        cpu.cr ^= seed;
        cpu.xer ^= seed;
        cpu.lr ^= seed;
        cpu.ctr ^= seed;
        cpu.msr ^= seed & MSR_EE;
        cpu.gpr[1] += offset;
        cpu.gpr[3] = value;
        cpu.gpr[4] += offset;
        cpu.gpr[5] = [0, 1, 2, u32::MAX][case % 4];
        cpu.gpr[6] += offset;
        cpu.gpr[7] = [1, 0, 2, 3][case % 4];
        cpu.gpr[30] += offset;
        cpu.gpr[31] = value;
        match pc {
            0x801f_6fb0 | 0x801f_7240 => {
                cpu.gpr[30] = seed;
                cpu.gpr[31] = !seed;
            }
            0x801f_6ff8 | 0x801f_7070 => mem.write_u8(ORDER + 9 + offset, seed as u8).unwrap(),
            0x801f_7008 => {
                mem.write_u8(ORDER + offset + pool_id, pool_id as u8)
                    .unwrap();
                mem.write_u16(POOL + offset + pool_id * 16 + 8, used)
                    .unwrap();
            }
            0x801f_7080 => {
                cpu.gpr[5] = if case % 3 == 0 { seed } else { 1 };
                cpu.gpr[6] += 0x2000;
                mem.write_u16(ORDER + offset + 0x2000 - 2, 0xffff).unwrap();
                mem.write_u8(ORDER + offset + pool_id, pool_id as u8)
                    .unwrap();
            }
            0x801f_70a0 => {
                cpu.gpr[4] = value;
                let head = POOL + offset + pool_id * 16;
                mem.write_u16(head + 12, used).unwrap();
                mem.write_u16(head + 10, 1).unwrap();
            }
            0x801f_70b8 => {
                let head = POOL + offset;
                let first = if case < 8 {
                    block
                } else {
                    (head + case as u32 - 11) | 0x4000_0000
                };
                mem.write_u32(first, next).unwrap();
                mem.write_u32(head, first).unwrap();
            }
            0x801f_70d4 | 0x801f_70f0 => {
                mem.write_u16(POOL + offset + 12, used).unwrap();
                mem.write_u16(POOL + offset + 14, 1).unwrap();
            }
            0x801f_7100 => {
                cpu.gpr[30] = block;
                mem.write_u64(block, u64::MAX).unwrap();
            }
            0x801f_7138 | 0x801f_739c => {
                for n in [8, 12, 20] {
                    mem.write_u32(cpu.gpr[1] + n, seed ^ n).unwrap();
                }
            }
            0x801f_7274 | 0x801f_7314 | 0x801f_733c => {
                cpu.gpr[31] = block;
                mem.write_u8(block + 4, pool_id as u8).unwrap();
                mem.write_u32(POOL + pool_id * 16 + 4, next).unwrap();
            }
            0x801f_7280 => {
                cpu.gpr[0] = value;
                mem.write_u16(POOL + pool_id * 16 + 8, seed as u16).unwrap();
            }
            0x801f_72a0 => cpu.gpr[0] = seed,
            0x801f_72b4 => {
                cpu.gpr[4] = block;
                let guard = [GUARD, GUARD + 1, GUARD ^ 0x8000_0000, seed][case % 4];
                mem.write_u32(block, guard).unwrap();
            }
            0x801f_72f0 => {
                cpu.gpr[31] = block;
                mem.write_u8(block + 6, value as u8).unwrap();
            }
            0x801f_7360 => cpu.gpr[3] = block,
            0x801f_736c => {
                cpu.gpr[4] = FREE_BASE + offset;
                let head = POOL + offset;
                cpu.gpr[31] = if case < 4 {
                    block
                } else {
                    (head + case as u32 - 2) | 0x4000_0000
                };
                mem.write_u16(head + 12, used).unwrap();
            }
            0x801f_7390 => cpu.gpr[4] = FREE_BASE + offset,
            0x801f_7030 | 0x801f_7034 | 0x801f_7040 | 0x801f_7120 | 0x801f_7124 | 0x801f_7260 => {}
            _ => unreachable!(),
        }
        mem.clear_dirty();
        cpu
    }

    fn check_writes(mem: &Mem, oracle: &Mem) {
        assert_eq!(mem.code_epoch(), oracle.code_epoch());
        assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
        for page in oracle.dirty_pages() {
            let size = 1 << CODE_PAGE_SHIFT;
            assert!(mem.ram(page, size) == oracle.ram(page, size));
        }
    }

    fn compare_steps(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
        for case in 0..16 {
            let mut cpu = example(pc, case, mem);
            let mut expected = example(pc, case, oracle);
            assert!(step(&mut expected, oracle).is_ok());
            assert!(run(&mut cpu, mem) == Some(expected.pc));
            // Only the dispatcher retires the block. Undo its effects on
            // the reference, including the private CIA (initially zero).
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }

        // The first access succeeds but a later one faults. Retrying the
        // original block must reproduce the exact fault and completed prefix.
        let end = 0x8180_0000;
        let (reg, invalid) = match pc {
            0x801f_6fb0 | 0x801f_7240 => (1, end - 4),
            0x801f_7008 => (30, 0x8000_0000 - 0x3_0000 + 0x7582),
            0x801f_7080 => (30, end - 0x3_0000 + 0x7582),
            0x801f_70a0 => (6, 0x8000_0000 + 0x7668),
            0x801f_70b8 => (4, OTHER + 0x7674),
            0x801f_70d4 | 0x801f_70f0 => (4, end - 2 + 0x7668),
            0x801f_7100 => (30, end - 7),
            0x801f_7138 => (1, 0x8000_0000 - 12),
            0x801f_736c => (4, end - 1 + 0x7614),
            0x801f_739c => (1, 0x8000_0000 - 16),
            _ => return,
        };
        let mut cpu = example(pc, 0, mem);
        let mut expected = example(pc, 0, oracle);
        if pc == 0x801f_70b8 {
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(OTHER, end - 3).unwrap();
                m.clear_dirty();
            }
        }
        cpu.gpr[reg] = invalid;
        expected.gpr[reg] = invalid;
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == fault);
        check_cpu(&cpu, &expected);
        check_writes(mem, oracle);
    }

    #[test]
    fn recorded_e1_blocks_match_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).expect("direct profile unavailable");
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x801f_6fb0..0x801f_7150).contains(&pc)
                && !(0x801f_7240..0x801f_73b0).contains(&pc)
            {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(words.len() > 1);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                for m in [&mut mem, &mut oracle] {
                    m.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                }
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(pc, words.len(), run, &mut mem, &mut oracle);
        }
        assert_eq!(seen.len(), 29);
    }

    #[test]
    fn indexed_pool_watches_use_live_headers_and_reject_partial_records() {
        let mut mem = memory();
        let mut cpu = registers();
        cpu.gpr[31] = 0x100;
        mem.write_u32(POOL, BLOCK).unwrap();
        mem.write_u16(POOL + 10, 1).unwrap();
        mem.write_u32(BLOCK, POOL).unwrap();
        assert_eq!(pool_capacity(&mut cpu, &mut mem), Some(0x801f_71a4));
        assert_eq!(pop_indexed(&mut cpu, &mut mem), Some(0x801f_71c0));
        assert_eq!(word(&mem, POOL), Some(POOL));
        assert_eq!(cpu.gpr[31], BLOCK);
        assert_eq!(increment_indexed(&mut cpu, &mut mem), Some(0x801f_71dc));
        assert_eq!(raise_indexed(&mut cpu, &mut mem), Some(0x801f_8730));
        assert_eq!(cpu.lr, 0x801f_71e8);
        assert_eq!(half(&mem, POOL + 14), Some(1));
        cpu.gpr[3] = 0x4321;
        cpu.gpr[31] = OTHER;
        assert_eq!(mark_indexed(&mut cpu, &mut mem), Some(0x801f_7220));
        assert_eq!(mem.ram(OTHER + 5, 3).unwrap(), &[0x21, 1, 0]);
        assert_eq!(word(&mem, BLOCK), Some(POOL));
        mem.clear_dirty();
        cpu.gpr[31] = 0x817f_fff9;
        decline(mark_indexed, &mut cpu, &mut mem);
        cpu.gpr[4] = 0x8180_0000 + 0x7666;
        decline(increment_indexed, &mut cpu, &mut mem);
        cpu.gpr[1] = 0x817f_fffc;
        decline(enter_indexed::<false>, &mut cpu, &mut mem);
        decline(enter_indexed::<true>, &mut cpu, &mut mem);
        cpu.gpr[1] = 0xcc00_0100;
        decline(leave_event, &mut cpu, &mut mem);
    }

    #[test]
    fn event_mask_wraps_depth_and_preserves_both_watched_writes() {
        let mut mem = memory();
        let view = mem.view();
        let chunk = view.offset(DEPTH, 1).unwrap() / CHUNK;
        view.watch(chunk);
        let mut cpu = registers();
        cpu.gpr[30] = 0x107;
        cpu.gpr[31] = 0xaabb_0060;
        let mask = cpu.gpr[3];
        mem.write_u8(DEPTH, 255).unwrap();
        mem.write_u16(EVENTS + 14, 0x8101).unwrap();
        let generation = view.chunk_gen(chunk);
        assert_eq!(send_event(&mut cpu, &mut mem), Some(0x801b_1180));
        assert_eq!(cpu.gpr[3], mask);
        assert_eq!(cpu.lr, 0x801f_86f8);
        assert_eq!(word(&mem, DEPTH + 1024), Some(mask));
        assert_eq!(mem.read_u8(DEPTH), Ok(255));
        assert_eq!(half(&mem, EVENTS + 14), Some(0x8161));
        let same = |addr| u32::from(view.offset(addr, 1).unwrap() / CHUNK == chunk);
        assert_eq!(
            view.chunk_gen(chunk),
            generation + 2 + same(DEPTH + 1024) + same(EVENTS + 14)
        );
    }

    #[test]
    fn recorded_indexed_pool_and_event_blocks_match_steps() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).expect("direct profile unavailable");
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x801f_7150..0x801f_7240).contains(&pc)
                && !(0x801f_8670..0x801f_8714).contains(&pc)
            {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            assert!(seen.insert(pc));
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[1..]).is_none());
            for i in 0..words.len() {
                for m in [&mut mem, &mut oracle] {
                    m.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                }
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            for case in 0..32u32 {
                let mut cpu = registers();
                cpu.pc = pc;
                let seed = case.wrapping_mul(0x9e37_79b9);
                let depth = [0, 1, 254, 255][case as usize % 4];
                cpu.xer = if case & 1 == 0 { XER_CA } else { XER_SO };
                cpu.gpr[3] = [0, 1, 7, 8, 9, 255, u32::MAX, seed][case as usize % 8];
                cpu.gpr[30] = if pc == 0x801f_86a0 { seed } else { MASK_END };
                let slot = EVENTS + (cpu.gpr[30] & 255) * 2;
                cpu.gpr[31] = match pc {
                    0x801f_7188 => seed,
                    0x801f_71ec => (BLOCK + (case & 3)) | 0x4000_0000,
                    _ => !seed,
                };
                let record = if pc == 0x801f_7188 {
                    POOL + (seed & 255) * 16
                } else {
                    POOL
                };
                for m in [&mut mem, &mut oracle] {
                    m.write_u8(DEPTH, depth).unwrap();
                    m.write_u16(slot, seed as u16).unwrap();
                    m.write_u32(record, BLOCK | 0x4000_0000).unwrap();
                    m.write_u32(BLOCK, if case % 3 == 0 { 0 } else { seed })
                        .unwrap();
                    m.write_u16(record + 10, case as u16).unwrap();
                    m.write_u16(record + 12, [0, 1, 65535, seed as u16][case as usize % 4])
                        .unwrap();
                    m.write_u16(record + 14, case as u16).unwrap();
                    m.write_u32(SP + 20, seed).unwrap();
                    m.clear_dirty();
                }
                let mut expected = cpu.clone();
                for _ in &words {
                    assert!(expected.step(&mut oracle).is_ok());
                }
                assert_eq!(run(&mut cpu, &mut mem), Some(expected.pc));
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= words.len() as u64;
                check_cpu(&cpu, &expected);
                check_writes(&mem, &oracle);
            }
        }
        assert_eq!(seen.len(), 10);
    }
}
