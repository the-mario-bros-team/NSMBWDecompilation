//! Ready-queue selection for E1 dispatch_threads in src/runtime/os.rs.
//! Every idle poll, context operation and switch hook ends its own block.
//! Reobserve RAM after every dispatch, including returns from the switch hook.

use super::records::Context;
use super::{
    compare, next_thread, queue_head, queue_tail, run_priority, run_tail, store, word, Cpu, Mem,
    Native, Thread, Waiter, XER_CA,
};

const ENTER: u32 = 0x801b_4ea0;
const LOCKED: u32 = 0x801b_4ec4;
const CURRENT: u32 = 0x801b_4ed0;
const MISMATCH: u32 = 0x801b_4ee0;
const PRESENT: u32 = 0x801b_4ee8;
const RUNNING: u32 = 0x801b_4ef0;
const FORCE: u32 = 0x801b_4efc;
const PRIORITY: u32 = 0x801b_4f04;
const KEEP: u32 = 0x801b_4f18;
const REQUEUE: u32 = 0x801b_4f20;
const EMPTY: u32 = 0x801b_4f4c;
const APPEND: u32 = 0x801b_4f54;
const FIRST: u32 = 0x801b_4f58;
const FLAGS: u32 = 0x801b_4f8c;
const SAVE: u32 = 0x801b_4f98;
const SAVED: u32 = 0x801b_4fa0;
const RESUME: u32 = 0x801b_4fa8;
const MASK: u32 = 0x801b_4fb0;
const IDLE: u32 = 0x801b_4fbc;
const CLEAR: u32 = 0x801b_4fd4;
const SPIN: u32 = 0x801b_4ff0;
const POLL: u32 = 0x801b_5000;
const SNAPSHOT: u32 = 0x801b_500c;
const PICK: u32 = 0x801b_5018;
const LAST: u32 = 0x801b_5044;
const UNLINK: u32 = 0x801b_504c;
const HEAD: u32 = 0x801b_5050;
const REMOVE: u32 = 0x801b_505c;
const SWITCH: u32 = 0x801b_5074;
const INSTALL: u32 = 0x801b_509c;
const LOAD: u32 = 0x801b_50a8;
const FINISH: u32 = 0x801b_50b4;
const GET_CONTEXT: u32 = 0x801b_4ecc;
const ENABLE: u32 = 0x801b_4fe8;
const DISABLE: u32 = 0x801b_4ffc;
const CURRENT_THREAD: u32 = 0x8000_00e4;
const IDLE_CONTEXT: u32 = 0x8038_ed50;
const QUEUES: u32 = 0x8038_ec50;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTER, 9) => (0x0878_701d_267b_6ab7, enter),
        (LOCKED, 2) => (0x0574_ae72_71e4_2718, stay),
        (CURRENT, 4) => (0xd70d_801c_7049_c8b3, current),
        (MISMATCH, 2) => (0x0574_da72_71e4_71dc, stay),
        (PRESENT, 2) => (0xf08c_8def_64de_b96d, present),
        (RUNNING, 3) => (0x1ed9_084f_88cd_e660, running),
        (FORCE, 2) => (0x61f8_5a89_1894_52ed, force),
        (PRIORITY, 5) => (0xa21e_8106_8ac9_1b68, priority),
        (KEEP, 2) => (0x0575_2272_71e4_ec34, stay),
        (REQUEUE, 11) => (0x3e54_4235_83f5_510d, requeue),
        (EMPTY, 2) => (0xc81c_8cf7_ce08_2f84, empty),
        (APPEND, 17) => (0x8641_dd58_7b5b_c963, append::<true>),
        (FIRST, 16) => (0x9d0b_e9dc_132c_23d9, append::<false>),
        (FLAGS, 3) => (0xa97a_56b7_ceeb_3423, flags),
        (SAVE, 2) => (0x5889_9812_995f_63cc, save),
        (SAVED, 2) => (0xd773_04b6_4e46_f2f7, saved),
        (RESUME, 2) => (0x0574_9272_71e3_f784, stay),
        (MASK, 3) => (0x316f_07e9_0516_25cc, mask::<IDLE, PICK>),
        (IDLE, 6) => (0x205c_3428_a354_e121, idle),
        (CLEAR, 5) => (0x51a2_65c0_7cd1_f66f, clear),
        (SPIN, 3) => (0x4df0_95ec_89c7_f586, mask::<SPIN, DISABLE>),
        (POLL, 3) => (0x4df0_adec_89c8_1e4e, mask::<ENABLE, SNAPSHOT>),
        (SNAPSHOT, 3) => (0xdd2f_431d_d6fc_59a0, snapshot),
        (PICK, 11) => (0x1e45_286d_4706_52b4, pick),
        (LAST, 2) => (0xe8bc_d2a9_55d2_aa08, last),
        (UNLINK, 4) => (0xe042_9a61_4759_b0e8, unlink::<true>),
        (HEAD, 3) => (0x04bd_ee5d_52fa_8130, unlink::<false>),
        (REMOVE, 16) => (0x8857_bcaf_c8c2_f69e, switch::<true>),
        (SWITCH, 10) => (0xdd55_68d5_0169_f8ab, switch::<false>),
        (INSTALL, 3) => (0x4d30_bc15_484f_01eb, install),
        (LOAD, 2) => (0x6a1e_ce28_ea19_29f4, load),
        (FINISH, 6) => (0x0280_b9c9_e958_a81e, super::finish),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

// These are addresses only. Stores to the frame or through a thread may
// change a global before the next load, including through a RAM mirror.
struct Scheduler {
    lock: u32,
    hint: u32,
    mask: u32,
    handler: u32,
}

impl Scheduler {
    fn at(cpu: &Cpu) -> Self {
        let base = cpu.gpr[13];
        Self {
            lock: base.wrapping_sub(0x4f80),
            hint: base.wrapping_sub(0x4f7c),
            mask: base.wrapping_sub(0x4f78),
            handler: base.wrapping_sub(0x6150),
        }
    }
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let lock = Scheduler::at(cpu).lock;
    let sp = cpu.gpr[1].wrapping_sub(16);
    mem.ram(sp, 24)?;
    mem.ram(lock, 4)?;
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(sp + 20, cpu.lr).unwrap();
    mem.write_u32(sp + 12, cpu.gpr[31]).unwrap();
    mem.write_u32(sp + 8, cpu.gpr[30]).unwrap();
    let depth = word(mem, lock).unwrap() as i32;
    cpu.gpr[0] = depth as u32;
    cpu.gpr[1] = sp;
    cpu.gpr[30] = cpu.gpr[3];
    compare(cpu, depth.cmp(&0));
    Some(if depth > 0 { LOCKED } else { GET_CONTEXT })
}

fn stay(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = 0;
    Some(FINISH)
}

fn current(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let thread = word(mem, CURRENT_THREAD)?;
    cpu.gpr[4] = 0x8000_0000;
    cpu.gpr[5] = thread;
    compare(cpu, cpu.gpr[3].cmp(&thread));
    Some(if thread == cpu.gpr[3] {
        PRESENT
    } else {
        MISMATCH
    })
}

fn present(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let thread = cpu.gpr[5] as i32;
    compare(cpu, thread.cmp(&0));
    Some(if thread == 0 { MASK } else { RUNNING })
}

fn half(mem: &Mem, addr: u32) -> Option<u32> {
    Some(u16::from_be_bytes(mem.ram(addr, 2)?.try_into().ok()?) as u32)
}

fn running(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let state = Thread::observe(mem, cpu.gpr[5])
        .map(|t| t.state as u32)
        .or_else(|| half(mem, Waiter::at(cpu.gpr[5]).state))?;
    cpu.gpr[0] = state;
    compare(cpu, state.cmp(&2));
    Some(if state == 2 { FORCE } else { FLAGS })
}

fn force(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let forced = cpu.gpr[30] as i32;
    compare(cpu, forced.cmp(&0));
    Some(if forced == 0 { PRIORITY } else { REQUEUE })
}

fn priority(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let active = run_priority(mem, cpu.gpr[5])? as i32;
    let first = word(mem, Scheduler::at(cpu).mask)?.leading_zeros();
    cpu.gpr[0] = active as u32;
    cpu.gpr[3] = first;
    compare(cpu, active.cmp(&(first as i32)));
    Some(if active > first as i32 { REQUEUE } else { KEEP })
}

fn requeue(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let t = Waiter::at(cpu.gpr[5]);
    let offset = run_priority(mem, cpu.gpr[5])? << 3;
    let queue = QUEUES.wrapping_add(offset);
    let tail = queue.wrapping_add(4);
    mem.ram(t.state, 2)?;
    mem.ram(t.queue, 4)?;
    mem.ram(tail, 4)?;
    mem.write_u16(t.state, 1).unwrap();
    mem.write_u32(t.queue, queue).unwrap();
    let previous = queue_tail(mem, queue).unwrap();
    cpu.gpr[0] = offset;
    cpu.gpr[3] = queue;
    cpu.gpr[4] = previous;
    compare(cpu, (previous as i32).cmp(&0));
    Some(if previous == 0 { EMPTY } else { APPEND })
}

fn empty(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[3], cpu.gpr[5])?;
    Some(FIRST)
}

// The guest subtracts the priority from 31 and uses a six-bit shift
// count. Priorities outside the usual 0..32 range still update carry.
fn priority_bit(cpu: &mut Cpu, priority: u32) -> u32 {
    cpu.xer = (cpu.xer & !XER_CA) | if priority <= 31 { XER_CA } else { 0 };
    Thread::run_bit(1, priority)
}

fn append<const LINK: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let thread = cpu.gpr[5];
    let t = Waiter::at(thread);
    let previous = cpu.gpr[4];
    let link = Waiter::at(previous).next;
    let s = Scheduler::at(cpu);
    let context = thread.wrapping_add(0x1a2);
    let fields = mem.ram(t.queue, 12)?;
    // A store through the previous thread could change the tail address.
    if LINK
        && fields
            .as_ptr()
            .addr()
            .abs_diff(mem.ram(link, 4)?.as_ptr().addr())
            < 4
    {
        return None;
    }
    let tail = run_tail(mem, thread)?;
    for addr in [tail, t.priority, s.mask, s.hint] {
        mem.ram(addr, 4)?;
    }
    mem.ram(context, 2)?;
    if LINK {
        mem.write_u32(link, thread).unwrap();
    }
    let (prev, next, last) = Thread::append(thread, previous, 0);
    mem.write_u32(t.prev, prev).unwrap();
    mem.write_u32(t.next, next).unwrap();
    mem.write_u32(tail, last).unwrap();
    let bit = priority_bit(cpu, run_priority(mem, thread).unwrap());
    let ready = word(mem, s.mask).unwrap();
    mem.write_u32(s.mask, ready | bit).unwrap();
    mem.write_u32(s.hint, 1).unwrap();
    cpu.gpr[3] = 1;
    cpu.gpr[4] = ready;
    flags(cpu, mem)
}

fn flags(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let bits = Context::observe(mem, cpu.gpr[5])
        .map(|ctx| ctx.context_state as u32)
        .or_else(|| half(mem, cpu.gpr[5].wrapping_add(0x1a2)))?
        & 2;
    cpu.gpr[0] = bits;
    compare(cpu, bits.cmp(&0));
    Some(if bits == 0 { SAVE } else { MASK })
}

fn call(cpu: &mut Cpu, target: u32, link: u32) -> Option<u32> {
    cpu.lr = link;
    cpu.calls += 1;
    Some(target & !3)
}

fn save(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[5];
    call(cpu, 0x801a_cdb0, SAVED)
}

fn saved(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = cpu.gpr[3] as i32;
    compare(cpu, result.cmp(&0));
    Some(if result == 0 { MASK } else { RESUME })
}

fn mask<const ZERO: u32, const NONZERO: u32>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let ready = word(mem, Scheduler::at(cpu).mask)?;
    cpu.gpr[0] = ready;
    compare(cpu, (ready as i32).cmp(&0));
    Some(if ready == 0 { ZERO } else { NONZERO })
}

fn handler(cpu: &mut Cpu, mem: &Mem, next: u32, link: u32) -> Option<u32> {
    let current = word(mem, CURRENT_THREAD)?;
    let target = word(mem, Scheduler::at(cpu).handler)?;
    cpu.gpr[3] = current;
    cpu.gpr[4] = next;
    cpu.gpr[12] = target;
    cpu.gpr[31] = 0x8000_0000;
    cpu.ctr = target;
    call(cpu, target, link)
}

fn idle(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    handler(cpu, mem, 0, CLEAR)
}

fn clear(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[31].wrapping_add(0xe4), 0)?;
    cpu.gpr[0] = 0;
    cpu.gpr[3] = IDLE_CONTEXT;
    call(cpu, 0x801a_cd40, ENABLE)
}

fn snapshot(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = IDLE_CONTEXT;
    call(cpu, 0x801a_cf80, PICK)
}

fn pick(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let s = Scheduler::at(cpu);
    let first = word(mem, s.mask)?.leading_zeros();
    let offset = first << 3;
    let queue = QUEUES + offset;
    // The hint is cleared before loading the new head. Decline if that
    // could redirect the following link read, even through a RAM mirror.
    let slot = mem.ram(queue, 4)?;
    if slot
        .as_ptr()
        .addr()
        .abs_diff(mem.ram(s.hint, 4)?.as_ptr().addr())
        < 4
    {
        return None;
    }
    let head = queue_head(mem, queue)?;
    let link = Waiter::at(head).next;
    mem.ram(link, 4)?;
    mem.write_u32(s.hint, 0).unwrap();
    let next = next_thread(mem, head).unwrap();
    cpu.gpr[0] = offset;
    cpu.gpr[3] = queue;
    cpu.gpr[4] = 0;
    cpu.gpr[5] = first;
    cpu.gpr[6] = next;
    cpu.gpr[30] = head;
    compare(cpu, (next as i32).cmp(&0));
    Some(if next == 0 { LAST } else { UNLINK })
}

fn last(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[3].wrapping_add(4), cpu.gpr[4])?;
    Some(HEAD)
}

fn unlink<const LINK: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let next = cpu.gpr[6];
    let queue = cpu.gpr[3];
    mem.ram(queue, 4)?;
    if LINK {
        store(mem, Waiter::at(next).prev, cpu.gpr[4])?;
    }
    mem.write_u32(queue, next).unwrap();
    compare(cpu, (next as i32).cmp(&0));
    Some(if next == 0 { REMOVE } else { SWITCH })
}

fn switch<const LAST_READY: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let s = Scheduler::at(cpu);
    let next = cpu.gpr[30];
    let thread = Waiter::at(next);
    for addr in [thread.queue, CURRENT_THREAD, s.handler] {
        mem.ram(addr, 4)?;
    }
    mem.ram(thread.state, 2)?;
    if LAST_READY {
        let ready = word(mem, s.mask)?;
        let bit = priority_bit(cpu, cpu.gpr[5]);
        mem.write_u32(s.mask, ready & !bit).unwrap();
    }
    mem.write_u32(thread.queue, 0).unwrap();
    mem.write_u16(thread.state, 2).unwrap();
    cpu.gpr[0] = 2;
    handler(cpu, mem, next, INSTALL)
}

fn install(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[31].wrapping_add(0xe4), cpu.gpr[30])?;
    cpu.gpr[3] = cpu.gpr[30];
    call(cpu, 0x801a_cd40, LOAD)
}

fn load(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[30];
    call(cpu, 0x801a_ce30, 0x801b_50b0)
}

#[cfg(test)]
mod tests {
    use super::super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_SO};

    const SP: u32 = 0x8000_8010;
    const GLOBALS: u32 = 0x8001_4000;
    const THREAD: u32 = 0x9002_0001;
    const OTHER: u32 = 0x9003_0000;
    const QUEUE: u32 = 0x8000_6000;
    const END: u32 = 0x8180_0000;

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for (addr, size) in [
            (0x8000_0000, 512),
            (SP - 16, 64),
            (GLOBALS - 0x6200, 0x1400),
            (THREAD, 1024),
            (OTHER, 1024),
            (QUEUE, 64),
            (QUEUES, 1024),
            (END - 1024, 1024),
        ] {
            mem.mark_code(addr, size).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr.fill(0x8030_0000);
        cpu.gpr[1] = SP;
        cpu.gpr[3] = QUEUE;
        cpu.gpr[4] = OTHER;
        cpu.gpr[5] = THREAD;
        cpu.gpr[6] = OTHER;
        cpu.gpr[13] = GLOBALS;
        cpu.gpr[30] = THREAD;
        cpu.gpr[31] = 0x8000_0000;
        cpu.lr = 0x8123_4567;
        cpu.cr = 0xf765_4321;
        cpu.xer = XER_CA | XER_SO;
        cpu.calls = 12;
        cpu.cycles = 23;
        cpu
    }

    #[test]
    fn idle_polls_and_context_calls_return_to_dispatch() {
        let mut cpu = registers(SPIN);
        let mut mem = memory();
        let s = Scheduler::at(&cpu);
        mem.write_u32(s.handler, 0x8123_4567).unwrap();
        mem.write_u32(CURRENT_THREAD, THREAD).unwrap();
        assert_eq!(idle(&mut cpu, &mut mem), Some(0x8123_4564));
        assert_eq!(
            (cpu.gpr[3], cpu.gpr[4], cpu.ctr, cpu.lr),
            (THREAD, 0, 0x8123_4567, CLEAR)
        );
        assert_eq!(clear(&mut cpu, &mut mem), Some(0x801a_cd40));
        assert_eq!(word(&mem, CURRENT_THREAD), Some(0));
        assert_eq!(mask::<SPIN, DISABLE>(&mut cpu, &mut mem), Some(SPIN));
        mem.write_u32(s.mask, 1).unwrap();
        assert_eq!(mask::<SPIN, DISABLE>(&mut cpu, &mut mem), Some(DISABLE));
        mem.write_u32(s.mask, 0).unwrap();
        assert_eq!(mask::<ENABLE, SNAPSHOT>(&mut cpu, &mut mem), Some(ENABLE));
        assert_eq!(
            (cpu.lr, cpu.calls, cpu.pc, cpu.cycles),
            (ENABLE, 14, SPIN, 23)
        );
    }

    #[test]
    fn requeue_and_pick_last_thread_update_links_and_mask() {
        let mut mem = memory();
        let mut cpu = registers(REQUEUE);
        let t = Waiter::at(THREAD);
        let s = Scheduler::at(&cpu);
        mem.write_u32(t.priority, 31).unwrap();
        mem.write_u32(s.handler, 0x8000_1234).unwrap();
        mem.write_u16(THREAD + 0x1a2, 2).unwrap();
        assert_eq!(requeue(&mut cpu, &mut mem), Some(EMPTY));
        assert_eq!(empty(&mut cpu, &mut mem), Some(FIRST));
        assert_eq!(append::<false>(&mut cpu, &mut mem), Some(MASK));
        assert_eq!(word(&mem, s.mask), Some(1));
        assert_eq!(word(&mem, s.hint), Some(1));
        let q = QUEUES + 31 * 8;
        assert_eq!(word(&mem, q), Some(THREAD));
        assert_eq!(word(&mem, q + 4), Some(THREAD));
        assert_eq!(pick(&mut cpu, &mut mem), Some(LAST));
        assert_eq!(word(&mem, s.hint), Some(0));
        assert_eq!(last(&mut cpu, &mut mem), Some(HEAD));
        assert_eq!(unlink::<false>(&mut cpu, &mut mem), Some(REMOVE));
        assert_eq!(switch::<true>(&mut cpu, &mut mem), Some(0x8000_1234));
        assert_eq!(word(&mem, s.mask), Some(0));
        assert_eq!(word(&mem, t.queue), Some(0));
        assert_eq!(half(&mem, t.state), Some(2));
        assert_eq!(word(&mem, q), Some(0));
        assert_eq!(word(&mem, q + 4), Some(0));
        assert_eq!(cpu.lr, INSTALL);
    }

    #[test]
    fn indirect_writes_and_devices_decline_before_mutating() {
        let mut mem = memory();
        let mut cpu = registers(APPEND);
        let t = Waiter::at(THREAD);
        mem.write_u32(t.queue, QUEUE).unwrap();
        cpu.gpr[4] = (t.queue - 0x2e0) | 0x4000_0000;
        decline(append::<true>, &mut cpu, &mut mem);
        mem.write_u32(t.queue, 0xcc00_0000).unwrap();
        decline(append::<false>, &mut cpu, &mut mem);
        cpu.gpr[13] = (QUEUES + 0x4f7c) | 0x4000_0000;
        mem.write_u32(QUEUES + 4, 0x8000_0000).unwrap();
        decline(pick, &mut cpu, &mut mem);
        cpu.gpr[13] = 0xcc00_6150;
        decline(switch::<false>, &mut cpu, &mut mem);
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| cpu.step(m));
        let limits = [0, 1, 2, 31, 32, 63, 0x8000_0000, u32::MAX];
        let t = Waiter::at(THREAD);
        for i in 0..64 {
            let mut cpu = registers(pc);
            let (a, b) = (limits[i / 8], limits[i % 8]);
            cpu.xer = [0, XER_SO, XER_CA, XER_CA | XER_SO][i % 4];
            if matches!(pc, CURRENT | SAVED) {
                cpu.gpr[3] = a;
            }
            if matches!(pc, PRESENT | REMOVE | SWITCH) {
                cpu.gpr[5] = b;
            }
            if pc == FORCE {
                cpu.gpr[30] = b;
            }
            if pc == HEAD {
                cpu.gpr[6] = a;
            }
            if pc == UNLINK && i % 2 == 1 {
                cpu.gpr[3] = Waiter::at(OTHER).prev | 0x4000_0000;
            }
            if pc == ENTER && i % 2 == 1 {
                cpu.gpr[13] = SP + 4 + 0x4f80;
            }
            if matches!(pc, REMOVE | SWITCH) && i % 2 == 1 {
                cpu.gpr[13] = (t.queue + 0x6150) | 0x4000_0000;
            }
            let s = Scheduler::at(&cpu);
            let q = QUEUES + b.leading_zeros() * 8;
            let tail = [QUEUE + 4, t.priority, s.mask, t.queue][i % 4];
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(CURRENT_THREAD, b).unwrap();
                m.write_u32(s.lock, b).unwrap();
                m.write_u32(s.mask, b).unwrap();
                m.write_u32(s.handler, a).unwrap();
                m.write_u32(q, THREAD).unwrap();
                m.write_u16(THREAD + 0x1a2, a as u16).unwrap();
                m.write_u16(t.state, b as u16).unwrap();
                m.write_u32(t.next, a).unwrap();
                m.write_u32(t.queue, tail - 4).unwrap();
                m.write_u32(t.priority, if pc == REQUEUE { a & 31 } else { a })
                    .unwrap();
                m.write_u32(QUEUES + 8 * (a & 31) + 4, b).unwrap();
                m.write_u32(SP + 20, b).unwrap();
                m.clear_dirty();
            }
            let mut expected = cpu.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(
                run(&mut cpu, mem),
                Some(expected.pc),
                "block {pc:x} case {i}"
            );
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&cpu, &expected, mem, oracle);
        }
        let mut cpu = registers(pc);
        match pc {
            ENTER => cpu.gpr[1] = END - 4,
            PRIORITY => cpu.gpr[5] = END - 0x2d0,
            REQUEUE => cpu.gpr[5] = END - 0x2dc,
            APPEND | FIRST => cpu.gpr[5] = END - 0x2e4,
            IDLE => cpu.gpr[13] = END + 0x6150,
            PICK => {}
            UNLINK => cpu.gpr[3] = END,
            REMOVE | SWITCH => cpu.gpr[13] = 0x8000_5000,
            FINISH => cpu.gpr[1] = END - 20,
            _ => return,
        }
        for m in [&mut *mem, &mut *oracle] {
            if pc == PICK {
                m.write_u32(Scheduler::at(&cpu).mask, 0x8000_0000).unwrap();
            }
            m.write_u32(QUEUES, END - 0x2e0).unwrap();
            m.write_u32(END - 12, 0).unwrap();
            m.clear_dirty();
        }
        let mut expected = cpu.clone();
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })), "block {pc:x}");
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == fault);
        check(&cpu, &expected, mem, oracle);
    }

    #[test]
    fn recorded_scheduler_operations_match_steps_and_reject_patches() {
        recorded(
            ENTER..0x801b_50d0,
            32,
            memory,
            super::super::select,
            differential,
        );
    }
}
