//! E1 wait queue and ready list operations. See ram_thread_wake for
//! the thread fields and src/runtime/os.rs::wake_all for the transitions.
//! The interrupt mask, scheduler and restore calls are separate dispatches.

use super::{compare, store, word, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;

pub(super) mod records;
mod scheduler;
use records::{Queue, Thread};

const WAKE: u32 = 0x801b_5d80;
const BEGIN: u32 = 0x801b_5d9c;
const POP: u32 = 0x801b_5db8;
const LAST: u32 = 0x801b_5dc4;
const UNLINK: u32 = 0x801b_5dcc;
const READY: u32 = 0x801b_5dd0;
const ENQUEUE: u32 = 0x801b_5de4;
const EMPTY: u32 = 0x801b_5e00;
const APPEND: u32 = 0x801b_5e08;
const FIRST: u32 = 0x801b_5e0c;
const HEAD: u32 = 0x801b_5e38;
const HINT: u32 = 0x801b_5e44;
const SCHEDULE: u32 = 0x801b_5e50;
const RESTORE: u32 = 0x801b_5e58;
const FINISH: u32 = 0x801b_5e60;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (WAKE, 7) => (0x96d5_4b2d_585e_05c9, enter),
        (BEGIN, 6) => (0x57a3_4218_2b5e_4908, begin),
        (POP, 3) => (0xc42b_47ac_4823_7651, pop),
        (LAST, 2) => (0x7fc3_f49f_96e3_52b7, last),
        (READY, 5) => (0xf2e6_b07f_2ea0_8c1d, ready),
        (ENQUEUE, 7) => (0xcf22_7ebc_c148_cd17, enqueue),
        (EMPTY, 2) => (0xe312_ddbd_bd58_5b98, empty),
        (APPEND, 15) => (0x5ec6_c047_70f8_c6c5, append::<true>),
        (FIRST, 14) => (0x7e94_b873_4ad0_3ac3, append::<false>),
        (HEAD, 3) => (0xdb1c_c600_28b5_4613, head),
        (HINT, 3) => (0x8de9_5754_22ef_a1c1, hint),
        (SCHEDULE, 2) => (0xe89a_b876_66ee_bdd8, schedule),
        (RESTORE, 2) => (0x6aaa_b53d_6a05_9eae, restore),
        (FINISH, 6) => (0x0280_b9c9_e958_a81e, finish),
        _ => return scheduler::select(pc, words),
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// Read mutable fields in guest order. The queue may overlap the thread.
struct Waiter {
    state: u32,
    suspend: u32,
    priority: u32,
    queue: u32,
    next: u32,
    prev: u32,
}

impl Waiter {
    fn at(thread: u32) -> Self {
        Self {
            state: thread.wrapping_add(0x2c8),
            suspend: thread.wrapping_add(0x2cc),
            priority: thread.wrapping_add(0x2d0),
            queue: thread.wrapping_add(0x2dc),
            next: thread.wrapping_add(0x2e0),
            prev: thread.wrapping_add(0x2e4),
        }
    }
}

pub(super) fn queue_head(m: &Mem, queue: u32) -> Option<u32> {
    Queue::observe(m, queue)
        .map(|q| q.head)
        .or_else(|| word(m, queue))
}

pub(super) fn queue_tail(m: &Mem, queue: u32) -> Option<u32> {
    Queue::observe(m, queue)
        .map(|q| q.tail)
        .or_else(|| word(m, queue.wrapping_add(4)))
}

fn next_thread(m: &Mem, thread: u32) -> Option<u32> {
    Thread::observe(m, thread)
        .map(|t| t.link_next)
        .or_else(|| word(m, Waiter::at(thread).next))
}

pub(super) fn run_priority(m: &Mem, thread: u32) -> Option<u32> {
    Thread::observe(m, thread)
        .map(|t| t.priority as u32)
        .or_else(|| word(m, Waiter::at(thread).priority))
}

fn run_tail(m: &Mem, thread: u32) -> Option<u32> {
    let queue = Thread::observe(m, thread)
        .map(|t| t.queue)
        .or_else(|| word(m, Waiter::at(thread).queue))?;
    Some(queue.wrapping_add(4))
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1].wrapping_sub(16);
    mem.ram(sp, 24)?;
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(sp + 20, cpu.lr).unwrap();
    mem.write_u32(sp + 12, cpu.gpr[31]).unwrap();
    mem.write_u32(sp + 8, cpu.gpr[30]).unwrap();
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = sp;
    cpu.gpr[30] = cpu.gpr[3];
    cpu.lr = BEGIN;
    cpu.calls += 1;
    Some(0x801b_1140)
}

fn begin(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[31] = cpu.gpr[3];
    cpu.gpr[3] = 1;
    cpu.gpr[5] = 0x8038_ec50;
    cpu.gpr[6] = 0;
    Some(HEAD)
}

fn pop(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let next = next_thread(mem, cpu.gpr[8])?;
    cpu.gpr[4] = next;
    compare(cpu, (next as i32).cmp(&0));
    Some(if next == 0 { LAST } else { UNLINK })
}

fn last(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[30].wrapping_add(4), cpu.gpr[6])?;
    Some(READY)
}

fn ready(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let t = Waiter::at(cpu.gpr[8]);
    mem.ram(t.state, 2)?;
    mem.ram(t.suspend, 4)?;
    store(mem, cpu.gpr[30], cpu.gpr[4])?;
    mem.write_u16(t.state, cpu.gpr[3] as u16).unwrap();
    let suspend = Thread::observe(mem, cpu.gpr[8])
        .map(|thread| thread.suspend)
        .unwrap_or_else(|| word(mem, t.suspend).unwrap() as i32);
    cpu.gpr[0] = suspend as u32;
    compare(cpu, suspend.cmp(&0));
    Some(if suspend > 0 { HEAD } else { ENQUEUE })
}

fn enqueue(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let t = Waiter::at(cpu.gpr[8]);
    let offset = run_priority(mem, cpu.gpr[8])? << 3;
    let queue = cpu.gpr[5].wrapping_add(offset);
    let tail = queue.wrapping_add(4);
    mem.ram(tail, 4)?;
    store(mem, t.queue, queue)?;
    let previous = queue_tail(mem, queue).unwrap();
    cpu.gpr[0] = offset;
    cpu.gpr[4] = queue;
    cpu.gpr[7] = previous;
    compare(cpu, (previous as i32).cmp(&0));
    Some(if previous == 0 { EMPTY } else { APPEND })
}

fn empty(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[4], cpu.gpr[8])?;
    Some(FIRST)
}

fn append<const LINK: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let node = cpu.gpr[8];
    let t = Waiter::at(node);
    let previous = cpu.gpr[7];
    let link = Waiter::at(previous).next;
    // A write through the old tail could redirect the indirect tail
    // store. Leave that case to compiled dispatch, including RAM mirrors.
    let fields = mem.ram(t.queue, 12)?;
    if LINK
        && fields
            .as_ptr()
            .addr()
            .abs_diff(mem.ram(link, 4)?.as_ptr().addr())
            < 4
    {
        return None;
    }
    let tail = run_tail(mem, node)?;
    let mask = cpu.gpr[13].wrapping_sub(0x4f78);
    let hint = mask.wrapping_sub(4);
    let queue = cpu.gpr[30];
    for addr in [tail, t.priority, mask, hint, queue] {
        mem.ram(addr, 4)?;
    }
    if LINK {
        mem.write_u32(link, node).unwrap();
    }
    let (prev, next, last) = Thread::append(node, previous, cpu.gpr[6]);
    mem.write_u32(t.prev, prev).unwrap();
    mem.write_u32(t.next, next).unwrap();
    mem.write_u32(tail, last).unwrap();

    let priority = run_priority(mem, node).unwrap();
    let old = word(mem, mask).unwrap();
    let new = old | Thread::run_bit(cpu.gpr[3], priority);
    mem.write_u32(mask, new).unwrap();
    mem.write_u32(hint, cpu.gpr[3]).unwrap();
    cpu.gpr[0] = new;
    cpu.gpr[4] = old;
    cpu.xer = (cpu.xer & !XER_CA) | if priority <= 31 { XER_CA } else { 0 };
    Some(read_head(cpu, queue_head(mem, queue).unwrap()))
}

fn read_head(cpu: &mut Cpu, thread: u32) -> u32 {
    cpu.gpr[8] = thread;
    compare(cpu, (thread as i32).cmp(&0));
    if thread == 0 {
        HINT
    } else {
        POP
    }
}

fn head(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    Some(read_head(cpu, queue_head(mem, cpu.gpr[30])?))
}

fn hint(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let value = word(mem, cpu.gpr[13].wrapping_sub(0x4f7c))?;
    cpu.gpr[0] = value;
    compare(cpu, (value as i32).cmp(&0));
    Some(if value == 0 { RESTORE } else { SCHEDULE })
}

fn schedule(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = 0;
    cpu.lr = RESTORE;
    cpu.calls += 1;
    Some(0x801b_4ea0)
}

fn restore(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[31];
    cpu.lr = FINISH;
    cpu.calls += 1;
    Some(0x801b_1180)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    // The three saved words share one frame. Check it once and do
    // not update registers until the entire restore is available.
    let frame = mem.ram(sp.wrapping_add(8), 16)?;
    let lr = u32::from_be_bytes(frame[12..16].try_into().unwrap());
    let r31 = u32::from_be_bytes(frame[4..8].try_into().unwrap());
    let r30 = u32::from_be_bytes(frame[..4].try_into().unwrap());
    cpu.gpr[0] = lr;
    cpu.gpr[1] = sp.wrapping_add(16);
    cpu.gpr[30] = r30;
    cpu.gpr[31] = r31;
    cpu.lr = lr;
    Some(lr & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_SO};

    const WAIT: u32 = 0x8000_4000;
    const RUN: u32 = 0x8000_5000;
    const NODE: u32 = 0x9000_6001;
    const OLD: u32 = 0x9000_7000;
    const SP: u32 = 0x8000_8ff0;
    const MASK: u32 = 0x8000_a020;

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for addr in [WAIT, RUN, NODE, OLD, SP, MASK] {
            mem.mark_code(addr - 32, 1024).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr.fill(0x9222_1234);
        cpu.gpr[1] = SP;
        cpu.gpr[3] = 1;
        cpu.gpr[4] = RUN;
        cpu.gpr[5] = RUN;
        cpu.gpr[6] = 0;
        cpu.gpr[7] = OLD;
        cpu.gpr[8] = NODE;
        cpu.gpr[13] = MASK + 0x4f78;
        cpu.gpr[30] = WAIT;
        cpu.cr = 0x7654_3210;
        cpu.xer = XER_SO | XER_CA;
        cpu.lr = 0x8123_4567;
        cpu.cycles = 87;
        cpu.calls = 11;
        cpu
    }

    #[test]
    fn one_waiter_moves_to_the_right_queue_before_the_scheduler_call() {
        let mut cpu = registers(WAKE);
        let mut mem = memory();
        cpu.gpr[3] = WAIT;
        let t = Waiter::at(NODE);
        mem.write_u32(WAIT, NODE).unwrap();
        mem.write_u32(WAIT + 4, NODE).unwrap();
        mem.write_u32(t.priority, 3).unwrap();
        assert_eq!(enter(&mut cpu, &mut mem), Some(0x801b_1140));
        assert_eq!(cpu.lr, BEGIN);
        cpu.gpr[3] = 0x8000;
        assert_eq!(begin(&mut cpu, &mut mem), Some(HEAD));
        assert_eq!(head(&mut cpu, &mut mem), Some(POP));
        assert_eq!(pop(&mut cpu, &mut mem), Some(LAST));
        assert_eq!(last(&mut cpu, &mut mem), Some(READY));
        assert_eq!(ready(&mut cpu, &mut mem), Some(ENQUEUE));
        assert_eq!(enqueue(&mut cpu, &mut mem), Some(EMPTY));
        assert_eq!(empty(&mut cpu, &mut mem), Some(FIRST));
        let epoch = mem.code_epoch();
        assert_eq!(append::<false>(&mut cpu, &mut mem), Some(HINT));
        assert_eq!(mem.code_epoch(), epoch + 4);
        assert_eq!(mem.read_u16(t.state), Ok(1));
        assert_eq!(word(&mem, WAIT), Some(0));
        assert_eq!(word(&mem, WAIT + 4), Some(0));
        let queue = 0x8038_ec50 + 3 * 8;
        assert_eq!(word(&mem, t.queue), Some(queue));
        assert_eq!(word(&mem, queue), Some(NODE));
        assert_eq!(word(&mem, queue + 4), Some(NODE));
        assert_eq!(word(&mem, MASK), Some(1 << 28));
        assert_eq!(hint(&mut cpu, &mut mem), Some(SCHEDULE));
        assert_eq!(schedule(&mut cpu, &mut mem), Some(0x801b_4ea0));
        assert_eq!(cpu.lr, RESTORE);
        assert_eq!(restore(&mut cpu, &mut mem), Some(0x801b_1180));
        assert_eq!((cpu.gpr[3], cpu.lr), (0x8000, FINISH));
        assert_eq!(finish(&mut cpu, &mut mem), Some(0x8123_4564));
        assert_eq!((cpu.gpr[1], cpu.calls), (SP, 14));
    }

    #[test]
    fn suspended_thread_observes_the_aliased_wait_queue_store() {
        let mut cpu = registers(READY);
        let mut mem = memory();
        cpu.gpr[30] = Waiter::at(NODE).suspend | 0x4000_0000;
        cpu.gpr[4] = 1;
        assert_eq!(ready(&mut cpu, &mut mem), Some(HEAD));
        assert_eq!(cpu.gpr[0], 1);
        assert_eq!(cpu.cr, 0x5654_3210);
        assert_eq!(word(&mem, MASK), Some(0));
    }

    #[test]
    fn redirected_or_inaccessible_tail_declines_before_linking() {
        let mut mem = memory();
        let t = Waiter::at(NODE);
        let mut cpu = registers(APPEND);
        mem.write_u32(t.queue, RUN).unwrap();
        for i in 1..8 {
            cpu.gpr[7] = (NODE | 0x4000_0000) - i;
            decline(append::<true>, &mut cpu, &mut mem);
        }
        cpu.gpr[7] = OLD;
        for target in [0xcc00_0000, 0x817f_fffc] {
            mem.write_u32(t.queue, target).unwrap();
            decline(append::<true>, &mut cpu, &mut mem);
        }
        mem.write_u32(t.queue, RUN).unwrap();
        cpu.gpr[30] = 0xcc00_0000;
        decline(append::<true>, &mut cpu, &mut mem);
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| cpu.step(m));
        let t = Waiter::at(NODE);
        let limits = [0, 1, 31, 32, 63, 64, i32::MIN as u32, u32::MAX];
        for i in 0..64 {
            let mut cpu = registers(pc);
            let (a, b) = (limits[i / 8], limits[i % 8]);
            cpu.xer = if i % 2 == 0 { XER_SO } else { XER_CA };
            cpu.gpr[3] = a;
            cpu.gpr[6] = b;
            cpu.gpr[30] = [WAIT, MASK - 4, MASK, t.suspend | 0x4000_0000][i % 4];
            let tail = [RUN + 4, t.queue, t.priority, MASK][i / 2 % 4];
            cpu.gpr[5] = (tail - 4).wrapping_sub(a << 3);
            cpu.gpr[7] = [0, OLD, OLD | 0x4000_0000, NODE][i % 4];
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(WAIT, b).unwrap();
                m.write_u32(MASK, a).unwrap();
                m.write_u32(MASK - 4, b).unwrap();
                m.write_u32(t.suspend, b).unwrap();
                m.write_u32(t.queue, tail - 4).unwrap();
                m.write_u32(t.priority, a).unwrap();
                m.write_u32(t.next, b).unwrap();
                m.write_u32(RUN + 4, b).unwrap();
                m.write_u32(SP + 20, b).unwrap();
                m.clear_dirty();
            }
            let mut expected = cpu.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut cpu, mem), Some(expected.pc));
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&cpu, &expected, mem, oracle);
        }
        let mut cpu = registers(pc);
        let end = 0x8180_0000;
        match pc {
            WAKE => cpu.gpr[1] = end - 4,
            READY => cpu.gpr[8] = end - 0x2cc,
            ENQUEUE => cpu.gpr[5] = end - 4,
            APPEND | FIRST => cpu.gpr[30] = end,
            FINISH => cpu.gpr[1] = end - 20,
            _ => return,
        }
        for m in [&mut *mem, &mut *oracle] {
            m.write_u32(t.queue, RUN).unwrap();
            m.write_u32(t.priority, 0).unwrap();
            m.clear_dirty();
        }
        let mut expected = cpu.clone();
        let error = step(&mut expected, oracle);
        assert!(matches!(error, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == error);
        check(&cpu, &expected, mem, oracle);
    }

    #[test]
    fn recorded_wake_blocks_match_steps_and_reject_patches() {
        recorded(WAKE..0x801b_5e80, 14, memory, select, differential);
    }
}
