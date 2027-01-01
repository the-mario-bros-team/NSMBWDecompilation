//! E1 OSLockMutex and OSUnlockMutex. See src/runtime/os.rs, OSMutexS and
//! OSThread in src/game/layouts.rs, and integer_sync::{ACQUIRE, RELEASE}.
//! Each branch ends a block, including the calls into interrupt and thread
//! code. The dispatcher owns retirement and the poll between blocks.

pub(super) mod native;
use super::OsThread;
use super::{compare, store, word, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;
use native::Action;

const OWNER: u32 = 0x08;
const COUNT: u32 = 0x0c;
const NEXT: u32 = 0x10;
const PREV: u32 = 0x14;
const PRIORITY: u32 = 0x2d0;
const WAIT_MUTEX: u32 = 0x2f0;
const MUTEX_HEAD: u32 = 0x2f4;
const MUTEX_TAIL: u32 = 0x2f8;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801b_2e60, 9) => (0x67de_e430_f24a_6c4e, enter::<28>),
        (0x801b_2e84, 2) => (0x5284_153c_3507_b892, current_thread::<29>),
        (0x801b_2e8c, 5) => (0x30ec_9f69_6a8f_e5ad, check_owner::<true>),
        (0x801b_2e94, 3) => (0xf00b_e99e_91d0_074f, check_owner::<false>),
        (0x801b_2ea0, 7) => (0x4aee_596e_3659_eac7, acquire),
        (0x801b_2ebc, 2) => (0xdc32_b7a7_7a7d_0072, first_mutex),
        (0x801b_2ec4, 6) => (0x70c7_ec7d_0aaf_39d8, append::<true>),
        (0x801b_2ec8, 5) => (0xb85c_d4cb_5cde_9116, append::<false>),
        (0x801b_2edc, 2) => (0xe266_11c4_3641_5c0f, check_recursive),
        (0x801b_2ee4, 4) => (0x28eb_491d_a4b0_ca8b, recursive),
        (0x801b_2ef4, 4) => (0x389b_4e8a_e95c_4322, contend),
        (0x801b_2f04, 2) => (0x504f_cfc0_e31d_4ae6, sleep),
        (0x801b_2f0c, 2) => (0x87ef_2146_4f31_2183, retry),
        (0x801b_2f14, 2) => (0x7bc0_9d42_763d_e7bf, restore_interrupts::<29>),
        (0x801b_2f1c, 8) => (0xf7c3_b1d8_64bf_511a, leave::<28>),
        (0x801b_2f40, 8) => (0x9283_a8ab_558b_0446, enter::<29>),
        (0x801b_2f60, 2) => (0xb88d_e808_ccd4_aa6b, current_thread::<31>),
        (0x801b_2f68, 4) => (0xceda_20c7_5674_0aad, check_unlock),
        (0x801b_2f78, 4) => (0x5780_22a6_9bf1_65c5, decrement),
        (0x801b_2f88, 4) => (0xc030_33ef_031f_0827, load_links),
        (0x801b_2f98, 2) => (0xb203_e0d4_0601_ec2e, unlink_tail),
        (0x801b_2fa4, 2) => (0x2dec_25e6_fb09_53c0, check_previous),
        (0x801b_2fac, 2) => (0xfdb2_622f_a85e_7662, unlink_head),
        (0x801b_2fb4, 7) => (0x3a99_3bf2_9539_a49d, release::<true>),
        (0x801b_2fb8, 6) => (0x0893_d50f_64b8_e0e6, release::<false>),
        (0x801b_2fd0, 2) => (0x5418_270b_d187_25cf, inherited_priority),
        (0x801b_2fd8, 3) => (0x4ce1_4cd8_0a36_98fa, wake::<true>),
        (0x801b_2fdc, 2) => (0x4529_e228_2041_77f6, wake::<false>),
        (0x801b_2fe4, 2) => (0x6a0d_fd3d_6980_2364, restore_interrupts::<31>),
        (0x801b_2fec, 7) => (0xedb9_05a6_9974_103e, leave::<29>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// Only the linking branch. The target still runs with the original MSR.
fn call(cpu: &mut Cpu, target: u32, resume: u32) -> Option<u32> {
    cpu.lr = resume;
    cpu.calls += 1;
    Some(target)
}

// FIRST is the register holding the mutex after the prologue.
fn enter<const FIRST: usize>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let frame = sp.wrapping_sub(0x20);
    mem.ram(frame, 0x28)?;
    mem.write_u32(frame, sp).unwrap();
    mem.write_u32(frame + 0x24, cpu.lr).unwrap();
    for reg in (FIRST..32).rev() {
        mem.write_u32(sp - 4 * (32 - reg as u32), cpu.gpr[reg])
            .unwrap();
    }
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = frame;
    cpu.gpr[FIRST] = cpu.gpr[3];
    let resume = if FIRST == 28 {
        0x801b_2e84
    } else {
        0x801b_2f60
    };
    call(cpu, 0x801b_1140, resume)
}

fn current_thread<const SAVED_EE: usize>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[SAVED_EE] = cpu.gpr[3];
    call(cpu, 0x801b_4b30, cpu.pc + 8)
}

fn restore_interrupts<const SAVED_EE: usize>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[SAVED_EE];
    call(cpu, 0x801b_1180, cpu.pc + 8)
}

fn leave<const FIRST: usize>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1].wrapping_add(0x20);
    let len = 4 * (32 - FIRST);
    let saved = mem
        .ram(sp.wrapping_sub(len as u32), len + 8)?
        .as_chunks::<4>()
        .0;
    let lr = u32::from_be_bytes(*saved.last()?);
    for (reg, &value) in cpu.gpr[FIRST..].iter_mut().zip(saved) {
        *reg = u32::from_be_bytes(value);
    }
    cpu.gpr[0] = lr;
    cpu.gpr[1] = sp;
    cpu.lr = lr;
    Some(lr & !3)
}

fn check_owner<const INITIAL: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let owner = native::inspect(mem, cpu.gpr[28])
        .map(|m| m.owner)
        .or_else(|| word(mem, cpu.gpr[28].wrapping_add(OWNER)))?;
    if INITIAL {
        cpu.gpr[30] = cpu.gpr[3];
        cpu.gpr[31] = 0;
    }
    cpu.gpr[0] = owner;
    compare(cpu, (owner as i32).cmp(&0));
    Some(if owner == 0 { 0x801b_2ea0 } else { 0x801b_2edc })
}

fn acquire(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mutex = cpu.gpr[28];
    let thread = cpu.gpr[30];
    let tail = thread.wrapping_add(MUTEX_TAIL);
    mem.ram(tail, 4)?;
    let (owner, count) =
        if let Some((_, lock)) = native::change(mem, mutex, Action::Acquire(thread)) {
            (lock.owner, lock.count)
        } else {
            (
                thread,
                word(mem, mutex.wrapping_add(COUNT))?.wrapping_add(1),
            )
        };
    store(mem, mutex.wrapping_add(OWNER), owner)?;
    mem.write_u32(mutex.wrapping_add(COUNT), count).unwrap();
    // Either store can overlap the live tail through a RAM mirror.
    let previous = native::owned(mem, thread, |_| {})
        .map(|t| t.tail)
        .unwrap_or_else(|| mem.read_u32(tail).unwrap());
    cpu.gpr[0] = count;
    cpu.gpr[3] = previous;
    compare(cpu, (previous as i32).cmp(&0));
    Some(if previous == 0 {
        0x801b_2ebc
    } else {
        0x801b_2ec4
    })
}

fn first_mutex(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let head =
        native::owned(mem, cpu.gpr[30], |t| t.head = cpu.gpr[28]).map_or(cpu.gpr[28], |t| t.head);
    store(mem, cpu.gpr[30].wrapping_add(MUTEX_HEAD), head)?;
    Some(0x801b_2ec8)
}

fn append<const LINKED: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mutex = cpu.gpr[28];
    let previous = cpu.gpr[3];
    let tail = cpu.gpr[30].wrapping_add(MUTEX_TAIL);
    mem.ram(mutex.wrapping_add(NEXT), 8)?;
    mem.ram(tail, 4)?;
    let (prev, next, last, link) = native::append::<LINKED>(mem, mutex, cpu.gpr[30], previous)
        .map(|(lock, t, link)| (lock.prev, lock.next, t.tail, link))
        .unwrap_or((previous, 0, mutex, mutex));
    if LINKED {
        store(mem, previous.wrapping_add(NEXT), link)?;
    }
    mem.write_u32(mutex.wrapping_add(PREV), prev).unwrap();
    mem.write_u32(mutex.wrapping_add(NEXT), next).unwrap();
    mem.write_u32(tail, last).unwrap();
    cpu.gpr[0] = 0;
    Some(0x801b_2f14)
}

fn check_recursive(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = cpu.gpr[0].cmp(&cpu.gpr[30]);
    compare(cpu, order);
    Some(if order.is_eq() {
        0x801b_2ee4
    } else {
        0x801b_2ef4
    })
}

fn recursive(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[28].wrapping_add(COUNT);
    let (count, next) = native::change(mem, cpu.gpr[28], Action::Recurse)
        .map(|(old, lock)| (old, lock.count))
        .or_else(|| word(mem, addr).map(|n| (n, n.wrapping_add(1))))?;
    mem.write_u32(addr, next).unwrap();
    cpu.gpr[0] = next;
    cpu.gpr[3] = count;
    Some(0x801b_2f14)
}

fn contend(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mutex = cpu.gpr[28];
    let thread = cpu.gpr[30];
    let owner = mutex.wrapping_add(OWNER);
    let priority = thread.wrapping_add(PRIORITY);
    mem.ram(owner, 4)?;
    mem.ram(priority, 4)?;
    let waiting = native::owned(mem, thread, |t| t.waiting = mutex).map_or(mutex, |t| t.waiting);
    store(mem, thread.wrapping_add(WAIT_MUTEX), waiting)?;
    cpu.gpr[3] = mem.read_u32(owner).unwrap();
    cpu.gpr[4] = OsThread::observe(mem, thread)
        .map(|t| t.priority as u32)
        .unwrap_or_else(|| mem.read_u32(priority).unwrap());
    call(cpu, 0x801b_4e50, 0x801b_2f04)
}

fn sleep(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[28];
    call(cpu, 0x801b_5c90, 0x801b_2f0c)
}

fn retry(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let value = cpu.gpr[31];
    let waiting =
        native::owned(mem, cpu.gpr[30], |t| t.waiting = value).map_or(value, |t| t.waiting);
    store(mem, cpu.gpr[30].wrapping_add(WAIT_MUTEX), waiting)?;
    Some(0x801b_2e94)
}

fn check_unlock(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let owner = native::inspect(mem, cpu.gpr[29])
        .map(|m| m.owner)
        .or_else(|| word(mem, cpu.gpr[29].wrapping_add(OWNER)))?;
    let thread = cpu.gpr[3];
    cpu.gpr[0] = owner;
    cpu.gpr[30] = thread;
    compare(cpu, owner.cmp(&thread));
    Some(if owner == thread {
        0x801b_2f78
    } else {
        0x801b_2fe4
    })
}

fn decrement(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[29].wrapping_add(COUNT);
    let (count, carry) = native::change(mem, cpu.gpr[29], Action::Unlock)
        .map(|(old, lock)| (lock.count, old != 0))
        .or_else(|| word(mem, addr).map(|n| n.overflowing_add(u32::MAX)))?;
    mem.write_u32(addr, count).unwrap();
    cpu.gpr[0] = count;
    cpu.xer = (cpu.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    compare(cpu, (count as i32).cmp(&0));
    Some(if count == 0 { 0x801b_2f88 } else { 0x801b_2fe4 })
}

fn load_links(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mutex = cpu.gpr[29];
    let (next, prev) = if let Some(lock) = native::inspect(mem, mutex) {
        (lock.next, lock.prev)
    } else {
        let addr = mutex.wrapping_add(NEXT);
        mem.ram(addr, 8)?;
        (word(mem, addr)?, word(mem, addr + 4)?)
    };
    cpu.gpr[4] = next;
    cpu.gpr[5] = prev;
    compare(cpu, (next as i32).cmp(&0));
    Some(if next == 0 { 0x801b_2f98 } else { 0x801b_2fa0 })
}

fn unlink_tail(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let tail =
        native::owned(mem, cpu.gpr[3], |t| t.tail = cpu.gpr[5]).map_or(cpu.gpr[5], |t| t.tail);
    store(mem, cpu.gpr[3].wrapping_add(MUTEX_TAIL), tail)?;
    Some(0x801b_2fa4)
}

fn check_previous(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let prev = cpu.gpr[5];
    compare(cpu, (prev as i32).cmp(&0));
    Some(if prev == 0 { 0x801b_2fac } else { 0x801b_2fb4 })
}

fn unlink_head(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let head =
        native::owned(mem, cpu.gpr[3], |t| t.head = cpu.gpr[4]).map_or(cpu.gpr[4], |t| t.head);
    store(mem, cpu.gpr[3].wrapping_add(MUTEX_HEAD), head)?;
    Some(0x801b_2fb8)
}

pub(super) fn priorities(mem: &Mem, thread: u32) -> Option<(i32, i32)> {
    if let Some(t) = OsThread::observe(mem, thread) {
        return Some((t.priority, t.base_priority));
    }
    let p = thread.wrapping_add(PRIORITY);
    Some((word(mem, p)? as i32, word(mem, p.wrapping_add(4))? as i32))
}

fn release<const LINKED: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let owner = cpu.gpr[29].wrapping_add(OWNER);
    let priority = cpu.gpr[3].wrapping_add(PRIORITY);
    mem.ram(priority, 8)?;
    mem.ram(owner, 4)?;
    let (cleared, link) = native::release::<LINKED>(mem, cpu.gpr[29], cpu.gpr[5], cpu.gpr[4])
        .unwrap_or((0, cpu.gpr[4]));
    if LINKED {
        store(mem, cpu.gpr[5].wrapping_add(NEXT), link)?;
    }
    mem.write_u32(owner, cleared).unwrap();
    // Read both signed priorities only after unlinking and clearing owner.
    let (current, base) = priorities(mem, cpu.gpr[3]).unwrap();
    cpu.gpr[0] = base as u32;
    cpu.gpr[4] = current as u32;
    let order = current.cmp(&base);
    compare(cpu, order);
    Some(if order.is_lt() {
        0x801b_2fd0
    } else {
        0x801b_2fdc
    })
}

fn inherited_priority(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[30];
    call(cpu, 0x801b_4c60, 0x801b_2fd8)
}

fn wake<const UPDATE_PRIORITY: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    if UPDATE_PRIORITY {
        store(mem, cpu.gpr[30].wrapping_add(PRIORITY), cpu.gpr[3])?;
    }
    cpu.gpr[3] = cpu.gpr[29];
    call(cpu, 0x801b_5d80, 0x801b_2fe4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{MSR_EE, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const MUTEX: u32 = 0x8000_2000;
    const MIRROR: u32 = 0xc000_2000;
    const THREAD: u32 = 0x9000_3000;
    const OTHER: u32 = 0x8000_4000;
    const SP: u32 = 0x8000_5000;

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
        for (addr, len) in [
            (SP - 32, 72),
            (MUTEX, 24),
            (THREAD + PRIORITY, 44),
            (OTHER, 24),
        ] {
            mem.mark_code(addr, len).unwrap();
        }
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| (i as u32 + 1) * 0x0707_0707);
        cpu.gpr[1] = SP;
        cpu.gpr[3] = THREAD;
        cpu.gpr[5] = OTHER;
        cpu.gpr[28] = MUTEX;
        cpu.gpr[29] = MUTEX;
        cpu.gpr[30] = THREAD;
        cpu.lr = 0x8000_1103;
        cpu.msr = MSR_EE;
        cpu.cr = 0xf123_4567;
        cpu.xer = XER_SO | XER_CA;
        cpu.ctr = 41;
        cpu.cycles = 73;
        cpu.calls = 17;
        cpu
    }

    fn check_cpu(cpu: &Cpu, expected: &Cpu) {
        let snapshot = |state: &Cpu| {
            let mut data = Snap::saver();
            state.clone().snap(&mut data);
            data.into_bytes()
        };
        assert_eq!(cpu.gpr, expected.gpr);
        assert_eq!(cpu.hook_entry_regs(), expected.hook_entry_regs());
        assert_eq!(cpu.calls, expected.calls);
        assert_eq!(cpu.exceptions, expected.exceptions);
        assert!(snapshot(cpu) == snapshot(expected));
    }

    #[test]
    fn frames_preserve_saved_registers_and_stop_at_disable_interrupts() {
        let mut mem = memory();
        for (pc, first, resume, start, end) in [
            (
                0x801b_2e60,
                28,
                0x801b_2e84,
                enter::<28> as Native,
                leave::<28> as Native,
            ),
            (0x801b_2f40, 29, 0x801b_2f60, enter::<29>, leave::<29>),
        ] {
            let mut cpu = registers(pc);
            cpu.gpr[3] = MUTEX;
            cpu.gpr[first] = OTHER;
            let before = cpu.clone();
            mem.clear_dirty();
            let epoch = mem.code_epoch();
            assert_eq!(start(&mut cpu, &mut mem), Some(0x801b_1140));
            assert_eq!(cpu.gpr[1], SP - 32);
            assert_eq!(cpu.gpr[first], MUTEX);
            assert_eq!((cpu.lr, cpu.calls, cpu.msr), (resume, 18, MSR_EE));
            assert_eq!(mem.read_u32(SP - 32), Ok(SP));
            assert_eq!(mem.read_u32(SP + 4), Ok(before.lr));
            assert_eq!(mem.code_epoch(), epoch + 2 + 32 - first as u32);
            assert_eq!(mem.dirty_pages().count(), 2);
            cpu.gpr[first..].fill(0);
            assert_eq!(end(&mut cpu, &mut mem), Some(before.lr & !3));
            let mut expected = before;
            expected.gpr[0] = expected.lr;
            expected.calls += 1;
            check_cpu(&cpu, &expected);
        }
    }

    #[test]
    fn first_acquisition_and_final_release_link_and_unlink_the_owner_list() {
        let mut mem = memory();
        let mut cpu = registers(0x801b_2e8c);
        assert_eq!(check_owner::<true>(&mut cpu, &mut mem), Some(0x801b_2ea0));
        assert_eq!(acquire(&mut cpu, &mut mem), Some(0x801b_2ebc));
        assert_eq!(first_mutex(&mut cpu, &mut mem), Some(0x801b_2ec8));
        assert_eq!(append::<false>(&mut cpu, &mut mem), Some(0x801b_2f14));
        assert_eq!(mem.read_u32(THREAD + MUTEX_HEAD), Ok(MUTEX));
        assert_eq!(mem.read_u32(THREAD + MUTEX_TAIL), Ok(MUTEX));
        assert_eq!(mem.read_u32(MUTEX + OWNER), Ok(THREAD));
        assert_eq!(mem.read_u32(MUTEX + COUNT), Ok(1));

        cpu.gpr[3] = THREAD;
        assert_eq!(check_unlock(&mut cpu, &mut mem), Some(0x801b_2f78));
        assert_eq!(decrement(&mut cpu, &mut mem), Some(0x801b_2f88));
        assert_eq!(load_links(&mut cpu, &mut mem), Some(0x801b_2f98));
        assert_eq!(unlink_tail(&mut cpu, &mut mem), Some(0x801b_2fa4));
        assert_eq!(check_previous(&mut cpu, &mut mem), Some(0x801b_2fac));
        assert_eq!(unlink_head(&mut cpu, &mut mem), Some(0x801b_2fb8));
        assert_eq!(release::<false>(&mut cpu, &mut mem), Some(0x801b_2fdc));
        assert_eq!(mem.read_u32(THREAD + MUTEX_HEAD), Ok(0));
        assert_eq!(mem.read_u32(THREAD + MUTEX_TAIL), Ok(0));
        assert_eq!(mem.read_u32(MUTEX + OWNER), Ok(0));
        assert_eq!(mem.read_u32(MUTEX + COUNT), Ok(0));
    }

    #[test]
    fn current_owner_recurses_and_last_release_tracks_carry() {
        let mut mem = memory();
        let mut cpu = registers(0x801b_2e8c);
        mem.write_u32(MUTEX + OWNER, THREAD).unwrap();
        mem.write_u32(MUTEX + COUNT, 1).unwrap();
        assert_eq!(check_owner::<true>(&mut cpu, &mut mem), Some(0x801b_2edc));
        assert_eq!((cpu.gpr[0], cpu.gpr[30], cpu.gpr[31]), (THREAD, THREAD, 0));
        assert_eq!(cpu.cr, 0x9123_4567);
        assert_eq!(check_recursive(&mut cpu, &mut mem), Some(0x801b_2ee4));
        assert_eq!(recursive(&mut cpu, &mut mem), Some(0x801b_2f14));
        assert_eq!((cpu.gpr[3], cpu.gpr[0]), (1, 2));
        cpu.gpr[3] = THREAD;
        assert_eq!(check_unlock(&mut cpu, &mut mem), Some(0x801b_2f78));
        cpu.xer = XER_SO;
        for (count, next, cr, ca) in [
            (1, 0x801b_2fe4, 5, XER_CA),
            (0, 0x801b_2f88, 3, XER_CA),
            (u32::MAX, 0x801b_2fe4, 9, 0),
        ] {
            assert_eq!(decrement(&mut cpu, &mut mem), Some(next));
            assert_eq!(mem.read_u32(MUTEX + COUNT), Ok(count));
            assert_eq!(
                (cpu.gpr[0], cpu.cr_field(0), cpu.xer),
                (count, cr, XER_SO | ca)
            );
        }
    }

    #[test]
    fn contention_and_wake_return_to_the_original_thread_calls() {
        let mut mem = memory();
        let mut cpu = registers(0x801b_2f68);
        mem.write_u32(MUTEX + OWNER, OTHER).unwrap();
        mem.write_u32(MUTEX, OTHER).unwrap();
        mem.write_u32(THREAD + PRIORITY, 5).unwrap();
        mem.clear_dirty();
        assert_eq!(check_unlock(&mut cpu, &mut mem), Some(0x801b_2fe4));
        assert_eq!(check_recursive(&mut cpu, &mut mem), Some(0x801b_2ef4));
        assert_eq!(mem.dirty_pages().next(), None);
        assert_eq!(contend(&mut cpu, &mut mem), Some(0x801b_4e50));
        assert_eq!(mem.read_u32(THREAD + WAIT_MUTEX), Ok(MUTEX));
        assert_eq!((cpu.lr, cpu.gpr[3], cpu.gpr[4]), (0x801b_2f04, OTHER, 5));
        assert_eq!(sleep(&mut cpu, &mut mem), Some(0x801b_5c90));
        assert_eq!((cpu.lr, cpu.gpr[3]), (0x801b_2f0c, MUTEX));
        cpu.gpr[3] = 9;
        assert_eq!(wake::<true>(&mut cpu, &mut mem), Some(0x801b_5d80));
        assert_eq!(mem.read_u32(THREAD + PRIORITY), Ok(9));
        assert_eq!((cpu.lr, cpu.gpr[3]), (0x801b_2fe4, MUTEX));
        assert_eq!((cpu.msr, cpu.calls), (MSR_EE, 20));
        assert_eq!(mem.read_u32(MUTEX), Ok(OTHER));
        assert_eq!(mem.read_u32(MUTEX + OWNER), Ok(OTHER));
    }

    #[test]
    fn overlapping_mirrors_observe_scalar_store_order_and_notifications() {
        let mut mem = memory();
        let mut cpu = registers(0x801b_2ea0);
        let view = mem.view();
        let chunk = view.offset(MUTEX, 24).unwrap() / CHUNK;
        mem.write_u32(MUTEX + COUNT, 0x0123_4567).unwrap();
        view.watch(chunk);
        let generation = view.chunk_gen(chunk);
        let epoch = mem.code_epoch();
        mem.clear_dirty();
        cpu.gpr[30] = MIRROR + OWNER + 2 - MUTEX_TAIL;
        assert_eq!(acquire(&mut cpu, &mut mem), Some(0x801b_2ec4));
        assert_eq!(cpu.gpr[3], (cpu.gpr[30] << 16) | 0x0123);
        assert_eq!(cpu.gpr[0], 0x0123_4568);
        cpu.gpr[3] = MIRROR + OWNER - PRIORITY;
        cpu.gpr[5] = MIRROR + OWNER + 2 - NEXT;
        cpu.gpr[4] = 0xaabb_ccdd;
        assert_eq!(release::<true>(&mut cpu, &mut mem), Some(0x801b_2fdc));
        assert_eq!((cpu.gpr[4], cpu.gpr[0]), (0, 0xccdd_4568));
        assert_eq!(mem.read_u32(MUTEX + OWNER), Ok(0));
        assert_eq!(mem.dirty_pages().count(), 1);
        assert_eq!(mem.code_epoch(), epoch + 4);
        assert_eq!(view.chunk_gen(chunk), generation + 4);
    }

    #[test]
    fn invalid_ranges_and_devices_decline_before_any_mutation() {
        let mut mem = memory();
        let cases: &[(Native, usize, u32)] = &[
            (enter::<28>, 1, 0x817f_fffc),
            (enter::<29>, 1, 0xcc00_0020),
            (leave::<28>, 1, 0x93ff_ffdb),
            (leave::<29>, 1, 0x817f_ffdc),
            (check_owner::<true>, 28, 0xcc00_0000),
            (check_owner::<false>, 28, 0x817f_fff6),
            (acquire, 28, 0x817f_fff4),
            (acquire, 28, 0xffff_fff4),
            (acquire, 30, 0xcc00_0000),
            (first_mutex, 30, 0x817f_fff0),
            (append::<true>, 3, 0xcc00_0000),
            (append::<true>, 28, 0x817f_ffea),
            (append::<false>, 30, 0x9400_0000),
            (recursive, 28, 0xcc00_0000),
            (contend, 28, 0xcc00_0000),
            (contend, 30, 0x8180_0000 - WAIT_MUTEX),
            (retry, 30, 0xcc00_0000),
            (check_unlock, 29, 0xcc00_0000),
            (decrement, 29, 0x817f_fff2),
            (load_links, 29, 0x817f_ffec),
            (unlink_tail, 3, 0xcc00_0000),
            (unlink_head, 3, 0x9400_0000),
            (release::<true>, 5, 0xcc00_0000),
            (release::<true>, 29, 0x8180_0000),
            (release::<true>, 3, 0x9400_0000 - PRIORITY - 4),
            (release::<false>, 3, 0xcc00_0000),
            (wake::<true>, 30, 0xcc00_0000),
        ];
        mem.clear_dirty();
        let epoch = mem.code_epoch();
        for &(run, reg, addr) in cases {
            let mut cpu = registers(0x801b_2e60);
            cpu.gpr[reg] = addr;
            let before = cpu.clone();
            assert_eq!(run(&mut cpu, &mut mem), None);
            check_cpu(&cpu, &before);
            assert_eq!(mem.dirty_pages().next(), None);
            assert_eq!(mem.code_epoch(), epoch);
        }
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let mut cpu = registers(pc);
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        cpu.cr ^= seed;
        cpu.xer ^= seed;
        cpu.lr ^= seed;
        cpu.msr ^= seed & MSR_EE;
        let owner = [0, THREAD, OTHER, u32::MAX][case % 4];
        let count = [0, 1, 2, u32::MAX, 0x8000_0000, 0x8000_0001][case % 6];
        cpu.gpr[0] = owner;
        cpu.gpr[4] = seed;
        cpu.gpr[5] = [0, OTHER, 1, MUTEX][case % 4];
        cpu.gpr[31] = seed.rotate_left(11);
        if pc < 0x801b_2f40 {
            cpu.gpr[29] = seed.rotate_left(17);
        } else {
            cpu.gpr[28] = seed.rotate_left(13);
        }
        for (addr, value) in [
            (MUTEX + OWNER, owner),
            (MUTEX + COUNT, count),
            (MUTEX + NEXT, seed),
            (MUTEX + PREV, cpu.gpr[5]),
            (THREAD + PRIORITY, seed),
            (THREAD + PRIORITY + 4, count),
            (THREAD + MUTEX_TAIL, owner),
        ] {
            mem.write_u32(addr, value).unwrap();
        }
        for offset in (0x10..=0x24).step_by(4) {
            mem.write_u32(SP + offset, seed.wrapping_add(offset))
                .unwrap();
        }
        // Inputs at a block boundary need not agree with earlier register
        // assignments. Include partial and full aliases through MEM1 mirrors.
        match (pc, case) {
            (0x801b_2e8c | 0x801b_2e94 | 0x801b_2f68 | 0x801b_2fd0, _) => {
                cpu.gpr[30] = seed.rotate_left(9);
            }
            (0x801b_2ea0, 4..=8) => cpu.gpr[30] = MIRROR + OWNER - MUTEX_TAIL + case as u32 - 4,
            (0x801b_2ec4 | 0x801b_2ec8, 4..=8) => {
                cpu.gpr[3] = MIRROR + case as u32 - 6;
                cpu.gpr[30] = MIRROR + NEXT + 2 - MUTEX_TAIL;
            }
            (0x801b_2ef4, 4..=8) => cpu.gpr[30] = MIRROR + OWNER - WAIT_MUTEX + case as u32 - 6,
            (0x801b_2fb4 | 0x801b_2fb8, 4..=8) => {
                cpu.gpr[3] = MIRROR + OWNER - PRIORITY + case as u32 - 6;
                cpu.gpr[5] = MIRROR + OWNER + 2 - NEXT;
            }
            _ => {}
        }
        mem.clear_dirty();
        cpu
    }

    #[test]
    fn recorded_e1_blocks_match_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut native = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x801b_2e60..0x801b_3010).contains(&pc) {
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
                for mem in [&mut native, &mut oracle] {
                    mem.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                }
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            for case in 0..12 {
                let mut cpu = example(pc, case, &mut native);
                let mut reference = example(pc, case, &mut oracle);
                for _ in &words {
                    assert!(reference.step(&mut oracle).is_ok());
                }
                assert_eq!(
                    run(&mut cpu, &mut native),
                    Some(reference.pc),
                    "{pc:#x} case {case}"
                );
                // Undo only retirement on the reference CPU.
                reference.finish_native_leaf(0);
                reference.pc = pc;
                reference.cycles -= words.len() as u64;
                check_cpu(&cpu, &reference);
                assert_eq!(native.code_epoch(), oracle.code_epoch());
                assert!(native.dirty_pages().eq(oracle.dirty_pages()));
                for page in oracle.dirty_pages() {
                    let size = 1 << CODE_PAGE_SHIFT;
                    assert!(native.ram(page, size) == oracle.ram(page, size));
                }
            }
        }
        assert_eq!(seen.len(), 30);
    }
}
