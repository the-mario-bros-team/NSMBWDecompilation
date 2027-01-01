//! E1 alarm queue blocks from src/runtime/os.rs::insert_alarm and
//! src/subsystems/r80180_801c0.rs::run_due_alarm_801ab760. Calls, timer
//! reads, decrementer writes and context switches stay in generated code.
//! Recheck the native queue and alarm fields at each block boundary.

mod native;

use super::{compare, store, word, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;

const FIRE: u32 = 8;
const PREV: u32 = 0x10;
const NEXT: u32 = 0x14;
const PERIOD: u32 = 0x18;
const START: u32 = 0x20;
const SIGN: u32 = 1 << 31;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801a_b304, 12) => (0x9441_f7bb_7504_71d7, insert),
        (0x801a_b338, 11) => (0x7f10_cab3_1e0b_ae86, periodic_start),
        (0x801a_b380, 17) => (0x5baf_ce34_af91_8085, reschedule),
        (0x801a_b3c4, 8) => (0x8697_e08c_8963_ebfa, before_fire::<false>),
        (0x801a_b3e4, 7) => (0xaf40_51d3_2758_411e, splice),
        (0x801a_b400, 2) => (0xc045_bb05_8612_6022, link_prev::<3>),
        (0x801a_b410, 12) => (0x655e_c2fd_7fa1_e923, delay::<30, false>),
        (0x801a_b44c, 7) => (0x81f8_153e_844c_d72b, check_limit::<false>),
        (0x801a_b480, 3) => (0xffb9_47e2_b519_8fac, cursor::<true>),
        (0x801a_b484, 2) => (0x7530_e8ac_3ac8_e369, cursor::<false>),
        (0x801a_b48c, 8) => (0x9b6f_bf18_ed10_8032, append),
        (0x801a_b4ac, 2) => (0x9f92_7015_8ad0_6c06, link_prev::<4>),
        (0x801a_b4c0, 11) => (0xd5dd_81b7_3937_fa85, delay::<30, true>),
        (0x801a_b4f8, 7) => (0xe4f1_f013_d344_3d68, check_limit::<true>),
        (0x801a_b784, 5) => (0x80f3_7a2f_4704_e344, first),
        (0x801a_b7a0, 9) => (0x98c8_3674_fef1_fa71, before_fire::<true>),
        (0x801a_b83c, 4) => (0x8856_b4db_0e1e_d968, unlink),
        (0x801a_b84c, 4) => (0x915e_cfca_32d6_ef1b, clear_tail),
        (0x801a_b85c, 14) => (0x2963_d187_d5d6_b39c, take_handler::<true>),
        (0x801a_b864, 12) => (0x58fa_f646_6a35_14d1, take_handler::<false>),
        (0x801a_b8a8, 3) => (0x2af7_2969_ef1a_b4f6, next_head),
        (0x801a_b8b8, 12) => (0xd0a9_4178_7539_37f3, delay::<28, false>),
        (0x801a_b8f4, 7) => (0x81f8_153e_844c_d72b, check_limit::<false>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn queue(cpu: &Cpu) -> u32 {
    cpu.gpr[13].wrapping_sub(0x5000)
}

fn pair(hi: u32, lo: u32) -> u64 {
    (u64::from(hi) << 32) | u64::from(lo)
}

fn ticks(mem: &Mem, addr: u32) -> Option<u64> {
    Some(u64::from_be_bytes(mem.ram(addr, 8)?.try_into().ok()?))
}

fn carry(cpu: &mut Cpu, set: bool) {
    cpu.xer = (cpu.xer & !XER_CA) | if set { XER_CA } else { 0 };
}

// The signed 64-bit tests materialize a boolean. The final subtraction
// leaves CA set for no borrow, and CR0 describes the boolean, including SO.
fn less(cpu: &mut Cpu, dest: usize, result: bool) {
    cpu.gpr[dest] = u32::from(result);
    carry(cpu, !result);
    compare(cpu, cpu.gpr[dest].cmp(&0));
}

fn positive_period(cpu: &mut Cpu, period: u64, low_reg: usize) -> bool {
    let positive = (period as i64) > 0;
    cpu.gpr[0] = SIGN;
    cpu.gpr[low_reg] = period as u32;
    cpu.gpr[3] = (period as u32).wrapping_neg();
    less(cpu, 4, positive);
    positive
}

fn insert(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let alarm = cpu.gpr[3];
    let period = native::node(mem, alarm, |_| {})
        .map(|a| a.period)
        .or_else(|| ticks(mem, alarm.wrapping_add(PERIOD)))?;
    cpu.gpr[29] = 0;
    cpu.gpr[30] = alarm;
    cpu.gpr[31] = cpu.gpr[7];
    Some(if positive_period(cpu, period, 8) {
        0x801a_b334
    } else {
        0x801a_b3ac
    })
}

fn periodic_start(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let start = native::node(mem, cpu.gpr[30], |_| {})
        .map(|a| a.start)
        .or_else(|| ticks(mem, cpu.gpr[30].wrapping_add(START)))?;
    let now = pair(cpu.gpr[3], cpu.gpr[4]);
    let elapsed = (start as i64) < now as i64;
    cpu.gpr[0] = (start >> 32) as u32 ^ SIGN;
    cpu.gpr[5] = (start >> 32) as u32;
    cpu.gpr[6] = start as u32;
    cpu.gpr[27] = cpu.gpr[6];
    cpu.gpr[28] = cpu.gpr[5];
    less(cpu, 7, elapsed);
    Some(if elapsed { 0x801a_b364 } else { 0x801a_b3ac })
}

fn head_at(mem: &Mem, base: u32) -> Option<u32> {
    native::queue(mem, base, |_| {})
        .map(|q| q.head)
        .or_else(|| word(mem, base))
}

fn next_at(mem: &Mem, addr: u32) -> Option<u32> {
    native::node(mem, addr, |_| {})
        .map(|a| a.next)
        .or_else(|| word(mem, addr.wrapping_add(NEXT)))
}

fn deadline(mem: &Mem, addr: u32) -> Option<u64> {
    native::node(mem, addr, |_| {})
        .map(|a| a.fire)
        .or_else(|| ticks(mem, addr.wrapping_add(FIRE)))
}

fn reschedule(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[30];
    let head = queue(cpu);
    mem.ram(addr, 16)?;
    mem.ram(head, 4)?;

    // Period * (elapsed periods + 1). Keep the live high addend in r29
    // and the partial product in r3, even on an independent block entry.
    let count = pair(cpu.gpr[3], cpu.gpr[4]).wrapping_add(pair(cpu.gpr[29], 1));
    let product = u64::from(cpu.gpr[25]) * u64::from(count as u32);
    let partial = ((product >> 32) as u32).wrapping_add(cpu.gpr[26].wrapping_mul(count as u32));
    let start = pair(cpu.gpr[28], cpu.gpr[27]);
    let period = pair(cpu.gpr[26], cpu.gpr[25]);
    let alarm = native::arm(mem, addr, start, period, count, cpu.gpr[31]);
    let fire = alarm.fire;
    let overflow = fire < start;
    // The queue head may overlap any of these three tracked stores.
    mem.write_u32(addr, alarm.handler).unwrap();
    mem.write_u32(addr + FIRE + 4, alarm.fire as u32).unwrap();
    mem.write_u32(addr + FIRE, (alarm.fire >> 32) as u32)
        .unwrap();
    cpu.gpr[7] = head_at(mem, head).unwrap();
    cpu.gpr[3] = partial;
    cpu.gpr[4] = product as u32;
    cpu.gpr[5] = (fire >> 32) as u32;
    cpu.gpr[6] = fire as u32;
    cpu.gpr[0] = cpu.gpr[5] ^ SIGN;
    carry(cpu, overflow);
    Some(0x801a_b484)
}

fn before_fire<const DUE: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // The insertion cursor already carries its biased high word in r0.
    let (addr, hi, lo) = if DUE {
        (cpu.gpr[31], cpu.gpr[30] ^ SIGN, cpu.gpr[28])
    } else {
        (cpu.gpr[7], cpu.gpr[0], cpu.gpr[6])
    };
    let fire = deadline(mem, addr)?;
    let earlier = pair(hi, lo) < (fire ^ (1 << 63));
    cpu.gpr[0] = hi;
    cpu.gpr[3] = lo.wrapping_sub(fire as u32);
    cpu.gpr[5] = fire as u32;
    less(cpu, 4, earlier);
    Some(match (DUE, earlier) {
        (false, true) => 0x801a_b3e4,
        (false, false) => 0x801a_b480,
        (true, true) => 0x801a_b7c4,
        (true, false) => 0x801a_b83c,
    })
}

fn splice(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let alarm = cpu.gpr[30];
    let prev = alarm.wrapping_add(PREV);
    let cursor_prev = cpu.gpr[7].wrapping_add(PREV);
    let (original, previous) = if let Some((a, link)) = native::insert(mem, alarm, cpu.gpr[7]) {
        mem.write_u32(prev, a.prev).unwrap();
        mem.write_u32(cursor_prev, link).unwrap();
        mem.write_u32(prev + 4, a.next).unwrap();
        (a.prev, a.prev)
    } else {
        let original = word(mem, cursor_prev)?;
        mem.ram(prev, 8)?;
        mem.write_u32(prev, original).unwrap();
        mem.write_u32(cursor_prev, alarm).unwrap();
        // The links can partially overlap through a different RAM mirror.
        let previous = mem.read_u32(prev).unwrap();
        mem.write_u32(prev + 4, cpu.gpr[7]).unwrap();
        (original, previous)
    };
    cpu.gpr[0] = original;
    cpu.gpr[3] = previous;
    compare(cpu, (previous as i32).cmp(&0));
    Some(if previous == 0 {
        0x801a_b408
    } else {
        0x801a_b400
    })
}

fn link_prev<const REG: usize>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let next =
        native::node(mem, cpu.gpr[REG], |a| a.next = cpu.gpr[30]).map_or(cpu.gpr[30], |a| a.next);
    store(mem, cpu.gpr[REG].wrapping_add(NEXT), next)?;
    Some(0x801a_b528)
}

fn cursor<const ADVANCE: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    if ADVANCE {
        cpu.gpr[7] = next_at(mem, cpu.gpr[7])?;
    }
    let current = cpu.gpr[7];
    compare(cpu, (current as i32).cmp(&0));
    Some(if current == 0 {
        0x801a_b48c
    } else {
        0x801a_b3c4
    })
}

fn append(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let alarm = cpu.gpr[30];
    let prev = alarm.wrapping_add(PREV);
    let head = queue(cpu);
    let tail = head.wrapping_add(4);
    mem.ram(prev, 8)?;
    mem.ram(tail, 4)?;
    let previous = if let Some((q, a)) = native::update::<false>(mem, head, alarm) {
        mem.write_u32(prev + 4, a.next).unwrap();
        mem.write_u32(tail, q.tail).unwrap();
        a.prev
    } else {
        mem.write_u32(prev + 4, 0).unwrap();
        let previous = mem.read_u32(tail).unwrap();
        mem.write_u32(tail, alarm).unwrap();
        previous
    };
    mem.write_u32(prev, previous).unwrap();
    cpu.gpr[3] = head;
    cpu.gpr[4] = previous;
    cpu.gpr[31] = 0;
    compare(cpu, (previous as i32).cmp(&0));
    Some(if previous == 0 {
        0x801a_b4b4
    } else {
        0x801a_b4ac
    })
}

// Use only the time returned in r3:r4. The empty-list path uses live r31
// in both halves of its comparison, even when it isn't zero on entry.
fn delay<const REG: usize, const EMPTY: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let fire = deadline(mem, cpu.gpr[REG])?;
    let diff = fire.wrapping_sub(pair(cpu.gpr[3], cpu.gpr[4]));
    let zero = if EMPTY { cpu.gpr[31] } else { 0 };
    let past = (diff as i64) < pair(zero, zero) as i64;
    cpu.gpr[0] = (diff as u32).wrapping_sub(zero);
    cpu.gpr[5] = (diff >> 32) as u32 ^ SIGN;
    cpu.gpr[7] = if EMPTY { diff as u32 } else { 0 };
    if !EMPTY {
        cpu.gpr[8] = diff as u32;
    }
    less(cpu, 6, past);
    let fallthrough = cpu.pc.wrapping_add(if EMPTY { 44 } else { 48 });
    Some(if past {
        fallthrough
    } else {
        fallthrough.wrapping_add(12)
    })
}

fn check_limit<const EMPTY: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (hi, lo) = if EMPTY {
        (cpu.gpr[31], cpu.gpr[7])
    } else {
        (cpu.gpr[7], cpu.gpr[8])
    };
    let below = pair(cpu.gpr[5], lo) < pair(hi ^ SIGN, SIGN);
    cpu.gpr[0] = lo.wrapping_sub(SIGN);
    cpu.gpr[4] = SIGN;
    less(cpu, 3, below);
    Some(cpu.pc.wrapping_add(if below { 28 } else { 40 }))
}

fn first(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let head = head_at(mem, queue(cpu))?;
    cpu.gpr[28] = cpu.gpr[4];
    cpu.gpr[30] = cpu.gpr[3];
    cpu.gpr[31] = head;
    compare(cpu, (head as i32).cmp(&0));
    Some(if head == 0 { 0x801a_b798 } else { 0x801a_b7a0 })
}

fn unlink(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let next = native::update::<true>(mem, queue(cpu), cpu.gpr[31])
        .map(|(q, _)| q.head)
        .or_else(|| next_at(mem, cpu.gpr[31]))?;
    store(mem, queue(cpu), next)?;
    cpu.gpr[3] = next;
    compare(cpu, (next as i32).cmp(&0));
    Some(if next == 0 { 0x801a_b84c } else { 0x801a_b85c })
}

fn clear_tail(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let head = queue(cpu);
    let tail = native::queue(mem, head, |q| q.tail = 0).map_or(0, |q| q.tail);
    store(mem, head.wrapping_add(4), tail)?;
    cpu.gpr[0] = 0;
    cpu.gpr[3] = head;
    Some(0x801a_b864)
}

fn take_handler<const HAS_NEXT: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[31];
    mem.ram(addr, 0x20)?;
    if HAS_NEXT {
        let prev = native::node(mem, cpu.gpr[3], |a| a.prev = 0).map_or(0, |a| a.prev);
        store(mem, cpu.gpr[3].wrapping_add(PREV), prev)?;
    }
    // Clearing the successor's link may have changed either field.
    let (handler, period) = native::take(mem, addr).unwrap_or_else(|| {
        (
            mem.read_u32(addr).unwrap(),
            ticks(mem, addr + PERIOD).unwrap(),
        )
    });
    mem.write_u32(addr, 0).unwrap();
    cpu.gpr[30] = handler;
    cpu.gpr[6] = 0;
    Some(if positive_period(cpu, period, 5) {
        0x801a_b894
    } else {
        0x801a_b8a8
    })
}

fn next_head(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let head = head_at(mem, queue(cpu))?;
    cpu.gpr[28] = head;
    compare(cpu, (head as i32).cmp(&0));
    Some(if head == 0 { 0x801a_b924 } else { 0x801a_b8b4 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const ALARM: u32 = 0x8000_2000;
    const MIRROR: u32 = 0xc000_2000;
    const OTHER: u32 = 0x9000_4000;
    const HEAD: u32 = 0x8001_3000;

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
        for addr in [ALARM, OTHER, HEAD] {
            mem.mark_code(addr, 48).unwrap();
            let view = mem.view();
            view.watch(view.offset(addr, 48).unwrap() / CHUNK);
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32, seed: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| seed.rotate_left(i as u32) ^ (i as u32 * 0x0707_0707));
        cpu.gpr[3] = ALARM;
        cpu.gpr[4] = OTHER;
        cpu.gpr[7] = OTHER;
        cpu.gpr[13] = HEAD + 0x5000;
        cpu.gpr[28] = ALARM;
        cpu.gpr[30] = ALARM;
        cpu.gpr[31] = ALARM;
        cpu.cr = seed ^ 0x1234_5678;
        cpu.xer = seed ^ XER_SO ^ XER_CA;
        cpu.lr = !seed;
        cpu.ctr = seed;
        cpu.msr = seed;
        cpu.calls = 9;
        cpu.cycles = 73;
        cpu.tb_reads = 12;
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
    fn periodic_deadline_wraps_and_observes_the_head_after_publication() {
        let mut mem = memory();
        let mut cpu = registers(0x801a_b304, 0);
        mem.write_u64(ALARM + PERIOD, 3).unwrap();
        mem.write_u64(ALARM + START, u64::MAX - 1).unwrap();
        assert_eq!(insert(&mut cpu, &mut mem), Some(0x801a_b334));
        assert_eq!((cpu.gpr[30], cpu.gpr[31]), (ALARM, OTHER));
        assert_eq!((cpu.cr_field(0), cpu.xer), (5, XER_SO));
        cpu.gpr[3] = 0;
        cpu.gpr[4] = 0;
        assert_eq!(periodic_start(&mut cpu, &mut mem), Some(0x801a_b364));
        cpu.gpr[25] = 3;
        cpu.gpr[26] = 0;
        cpu.gpr[13] = MIRROR + FIRE + 4 + 0x5000;
        let epoch = mem.code_epoch();
        assert_eq!(reschedule(&mut cpu, &mut mem), Some(0x801a_b484));
        assert_eq!(mem.read_u32(ALARM), Ok(OTHER));
        assert_eq!(mem.read_u64(ALARM + FIRE), Ok(1));
        assert_eq!(cpu.gpr[7], 1);
        assert_eq!(cpu.xer, XER_SO | XER_CA);
        assert_eq!(mem.code_epoch(), epoch + 3);
        assert_eq!((cpu.cycles, cpu.tb_reads, cpu.calls), (73, 12, 9));
    }

    #[test]
    fn timer_checks_stop_at_the_generated_branches() {
        let mut mem = memory();
        for (delta, target) in [
            (u64::MAX, 0x801a_b8e8),
            (0, 0x801a_b910),
            (0x7fff_ffff, 0x801a_b910),
            (0x8000_0000, 0x801a_b91c),
            (1 << 32, 0x801a_b91c),
        ] {
            let mut cpu = registers(0x801a_b8b8, 0);
            cpu.gpr[3] = 0;
            cpu.gpr[4] = u32::MAX;
            mem.write_u64(ALARM + FIRE, delta.wrapping_add(u32::MAX as u64))
                .unwrap();
            let mut next = delay::<28, false>(&mut cpu, &mut mem);
            if next == Some(0x801a_b8f4) {
                cpu.pc = 0x801a_b8f4;
                next = check_limit::<false>(&mut cpu, &mut mem);
            }
            assert_eq!(next, Some(target));
            assert_eq!((cpu.cycles, cpu.tb_reads, cpu.calls), (73, 12, 9));
        }
    }

    #[test]
    fn queue_links_reread_overlapping_mirrors_and_notify_each_store() {
        let mut mem = memory();
        let mut cpu = registers(0x801a_b3e4, 0);
        cpu.gpr[7] = MIRROR + 2;
        mem.write_u32(MIRROR + PREV + 2, 0x0123_4567).unwrap();
        let view = mem.view();
        let chunk = view.offset(ALARM, 32).unwrap() / CHUNK;
        let generation = view.chunk_gen(chunk);
        let epoch = mem.code_epoch();
        mem.clear_dirty();
        assert_eq!(splice(&mut cpu, &mut mem), Some(0x801a_b400));
        assert_eq!((cpu.gpr[0], cpu.gpr[3]), (0x0123_4567, 0x0123_8000));
        assert_eq!(mem.read_u32(ALARM + NEXT), Ok(MIRROR + 2));

        cpu.gpr[13] = MIRROR + NEXT - 4 + 0x5000;
        assert_eq!(append(&mut cpu, &mut mem), Some(0x801a_b4b4));
        assert_eq!(mem.read_u32(ALARM + NEXT), Ok(ALARM));
        assert_eq!(mem.read_u32(ALARM + PREV), Ok(0));
        assert_eq!(mem.dirty_pages().count(), 1);
        assert_eq!(mem.code_epoch(), epoch + 6);
        assert_eq!(view.chunk_gen(chunk), generation + 6);
    }

    #[test]
    fn expiry_observes_unlink_and_the_live_period() {
        let mut mem = memory();
        let mut cpu = registers(0x801a_b784, 0);
        mem.write_u32(HEAD, ALARM).unwrap();
        mem.write_u32(ALARM, OTHER).unwrap();
        mem.write_u32(ALARM + NEXT, MIRROR - PREV).unwrap();
        mem.write_u64(ALARM + FIRE, pair(cpu.gpr[3], cpu.gpr[4]))
            .unwrap();
        mem.write_u64(ALARM + PERIOD, 1).unwrap();
        assert_eq!(first(&mut cpu, &mut mem), Some(0x801a_b7a0));
        assert_eq!(before_fire::<true>(&mut cpu, &mut mem), Some(0x801a_b83c));
        assert_eq!(unlink(&mut cpu, &mut mem), Some(0x801a_b85c));
        assert_eq!(mem.read_u32(HEAD), Ok(MIRROR - PREV));
        assert_eq!(take_handler::<true>(&mut cpu, &mut mem), Some(0x801a_b894));
        assert_eq!(cpu.gpr[30], 0);
        mem.write_u32(HEAD, OTHER).unwrap();
        assert_eq!(next_head(&mut cpu, &mut mem), Some(0x801a_b8b4));
        assert_eq!(cpu.gpr[28], OTHER);
        mem.write_u32(ALARM, OTHER).unwrap();
        mem.write_u64(ALARM + PERIOD, 1 << 63).unwrap();
        assert_eq!(take_handler::<false>(&mut cpu, &mut mem), Some(0x801a_b8a8));
        assert_eq!(cpu.gpr[30], OTHER);
        assert_eq!(mem.read_u32(ALARM), Ok(0));
        assert_eq!((cpu.cr_field(0), cpu.xer), (3, XER_SO | XER_CA));
    }

    // Each input pointer and the end of its last required word, relative
    // to its base. Queue offsets use r13 below, as in the guest.
    const RANGES: &[(u32, Native, usize, i32)] = &[
        (0x801a_b304, insert, 3, 32),
        (0x801a_b338, periodic_start, 30, 40),
        (0x801a_b380, reschedule, 30, 16),
        (0x801a_b380, reschedule, 13, -0x4ffc),
        (0x801a_b3c4, before_fire::<false>, 7, 16),
        (0x801a_b3e4, splice, 7, 20),
        (0x801a_b3e4, splice, 30, 24),
        (0x801a_b400, link_prev::<3>, 3, 24),
        (0x801a_b410, delay::<30, false>, 30, 16),
        (0x801a_b480, cursor::<true>, 7, 24),
        (0x801a_b48c, append, 30, 24),
        (0x801a_b48c, append, 13, -0x4ff8),
        (0x801a_b4ac, link_prev::<4>, 4, 24),
        (0x801a_b4c0, delay::<30, true>, 30, 16),
        (0x801a_b784, first, 13, -0x4ffc),
        (0x801a_b7a0, before_fire::<true>, 31, 16),
        (0x801a_b83c, unlink, 31, 24),
        (0x801a_b83c, unlink, 13, -0x4ffc),
        (0x801a_b84c, clear_tail, 13, -0x4ff8),
        (0x801a_b85c, take_handler::<true>, 3, 20),
        (0x801a_b85c, take_handler::<true>, 31, 32),
        (0x801a_b864, take_handler::<false>, 31, 32),
        (0x801a_b8a8, next_head, 13, -0x4ffc),
        (0x801a_b8b8, delay::<28, false>, 28, 16),
    ];

    fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
        let original = cpu.clone();
        let epoch = mem.code_epoch();
        assert!(run(cpu, mem).is_none());
        check_cpu(cpu, &original);
        assert!(mem.dirty_pages().next().is_none());
        assert_eq!(mem.code_epoch(), epoch);
    }

    #[test]
    fn devices_and_truncated_ranges_decline_before_mutation() {
        let mut mem = memory();
        for &(pc, run, reg, end) in RANGES {
            for limit in [0xcc00_1000u32, 0x8180_0001, 0x9400_0001, 0xe000_4001] {
                let mut cpu = registers(pc, 37);
                cpu.gpr[reg] = limit.wrapping_sub_signed(end);
                decline(run, &mut cpu, &mut mem);
            }
            assert!(select(pc, &[]).is_none() && select(pc, &[0]).is_none());
        }
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        let mut cpu = registers(pc, seed);
        let times = [
            0,
            1,
            0x7fff_ffff,
            0x8000_0000,
            0xffff_ffff,
            1 << 32,
            (1 << 63) - 1,
            1 << 63,
            u64::MAX,
            pair(seed, !seed),
        ];
        let time = times[case % times.len()];
        let now = if case < times.len() {
            time
        } else {
            pair(!seed, seed)
        };
        let link = [0, OTHER, 1, u32::MAX][case % 4];
        mem.write_u32(HEAD, link).unwrap();
        mem.write_u32(HEAD + 4, link).unwrap();
        for addr in [ALARM, OTHER] {
            mem.write_u32(addr, !seed).unwrap();
            mem.write_u64(addr + FIRE, time).unwrap();
            mem.write_u32(addr + PREV, link).unwrap();
            mem.write_u32(addr + NEXT, link).unwrap();
            mem.write_u64(addr + PERIOD, time).unwrap();
            mem.write_u64(addr + START, time).unwrap();
        }
        if matches!(
            pc,
            0x801a_b338 | 0x801a_b380 | 0x801a_b410 | 0x801a_b4c0 | 0x801a_b784 | 0x801a_b8b8
        ) {
            cpu.gpr[3] = (now >> 32) as u32;
            cpu.gpr[4] = now as u32;
        }
        // Include independently entered blocks with noncanonical register
        // pairs and partially overlapping fields through the uncached mirror.
        let offset = (case % 7) as u32;
        match pc {
            0x801a_b380 => {
                cpu.gpr[28] = seed;
                cpu.gpr[31] = !seed;
                if case >= 10 {
                    cpu.gpr[13] = MIRROR + 0x5000 + (case as u32 - 10) * 2;
                }
            }
            0x801a_b3c4 => {
                cpu.gpr[0] = (now >> 32) as u32 ^ SIGN;
                cpu.gpr[6] = now as u32;
            }
            0x801a_b3e4 if case >= 10 => cpu.gpr[7] = MIRROR + offset - 3,
            0x801a_b44c | 0x801a_b4f8 | 0x801a_b8f4 => {
                let high = if case < 10 { 0 } else { seed };
                cpu.gpr[5] = (time >> 32) as u32 ^ SIGN;
                if pc == 0x801a_b4f8 {
                    cpu.gpr[31] = high;
                    cpu.gpr[7] = time as u32;
                } else {
                    cpu.gpr[7] = high;
                    cpu.gpr[8] = time as u32;
                }
            }
            0x801a_b484 => cpu.gpr[7] = link,
            0x801a_b48c if case >= 10 => cpu.gpr[13] = MIRROR + 0x5000 + PREV + offset - 5,
            0x801a_b4c0 => cpu.gpr[31] = if case < 10 { 0 } else { seed },
            0x801a_b7a0 => {
                cpu.gpr[30] = (now >> 32) as u32;
                cpu.gpr[28] = now as u32;
            }
            0x801a_b83c if case >= 10 => cpu.gpr[13] = MIRROR + 0x5000 + NEXT + offset - 3,
            0x801a_b85c => {
                cpu.gpr[3] = match case {
                    0..=4 => OTHER,
                    5..=9 => MIRROR - PREV + offset,
                    _ => MIRROR + PERIOD - PREV + offset,
                }
            }
            _ => {}
        }
        mem.clear_dirty();
        cpu
    }

    fn check_writes(mem: &Mem, oracle: &Mem) {
        assert_eq!(mem.code_epoch(), oracle.code_epoch());
        for addr in [ALARM, OTHER, HEAD] {
            let view = mem.view();
            let chunk = view.offset(addr, 4).unwrap() / CHUNK;
            assert_eq!(view.chunk_gen(chunk), oracle.view().chunk_gen(chunk));
        }
        assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
        for page in oracle.dirty_pages() {
            let size = 1 << CODE_PAGE_SHIFT;
            assert!(mem.ram(page, size) == oracle.ram(page, size));
        }
    }

    fn compare_steps(mem: &mut Mem, oracle: &mut Mem, pc: u32, len: usize, run: Native) {
        let steps = |cpu: &mut Cpu, ram: &mut Mem| (0..len).try_for_each(|_| cpu.step(ram));
        for case in 0..20 {
            let mut cpu = example(pc, case, mem);
            let mut expected = example(pc, case, oracle);
            assert!(steps(&mut expected, oracle).is_ok());
            assert!(run(&mut cpu, mem) == Some(expected.pc));
            // Undo only the dispatcher's retirement on the reference.
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }

        // A late fault must leave even the successful prefix to fallback.
        for &(_, _, reg, end) in RANGES.iter().filter(|entry| entry.0 == pc) {
            mem.clear_dirty();
            oracle.clear_dirty();
            let mut cpu = registers(pc, 42);
            cpu.gpr[reg] = 0x8180_0001u32.wrapping_sub_signed(end);
            let mut expected = cpu.clone();
            let fault = steps(&mut expected, oracle);
            assert!(matches!(fault, Err(Stop::Fault { .. })));
            decline(run, &mut cpu, mem);
            assert!(steps(&mut cpu, mem) == fault);
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }
    }

    #[test]
    fn recorded_e1_blocks_match_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x801a_b2f0..0x801a_b540).contains(&pc)
                && !(0x801a_b760..0x801a_b9e0).contains(&pc)
            {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|field| u32::from_str_radix(field, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                for ram in [&mut mem, &mut oracle] {
                    ram.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                }
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(&mut mem, &mut oracle, pc, words.len(), run);
        }
        assert_eq!(seen.len(), 23);
    }
}
