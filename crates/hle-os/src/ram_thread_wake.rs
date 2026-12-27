//! Verifies bounded E1 SDK thread-queue changes and the handoff to the scheduler.

use crate::interrupts::InterruptMask;
use crate::ram_alarm_cancel::{
    arithmetic, plain, reserve_nested_internal_cancel, reserve_span, run_interrupt, stack_frame,
    unseen_leaf, verify_nested_internal_cancel, word,
};
use crate::ram_init::can_clear_pair;
use crate::ram_message::{RamMessage, CAPACITY, USED};
use crate::threads::{
    context_clear_inputs, CurrentGuestRecord, CONTEXT_CLEAR_MAX_CYCLES, FPU_OWNER,
};
use crate::CURRENT_THREAD;
use guest_cpu::{Cpu, MSR_EE};
use guest_mem::Mem;
use std::ops::Range;

// src/runtime/os.rs documents the SDK code range, E1 run queue table and TCB offsets.
const WAKE_BYTES: u32 = 244;
const SLEEP_BYTES: u32 = 236;
const EXIT_BYTES: u32 = 228;
const JOIN_BYTES: u32 = 320;
const DETACH_BYTES: u32 = 160;
const YIELD_BYTES: u32 = 60;
const CREATE_THREAD: u32 = 0x801b_5130;
const CREATE_BYTES: u32 = 620;
const CANCEL_THREAD: u32 = 0x801b_5490;
const CANCEL_BYTES: u32 = 468;
const INIT_CONTEXT: u32 = 0x801a_cfb0;
const INIT_CONTEXT_BYTES: u32 = 188;
const RESUME_BYTES: u32 = 660;
const SUSPEND_BYTES: u32 = 392;
const HEAP_ALLOC_MODE_BYTES: u32 = 88;
const HEAP_GROUP_BYTES: u32 = 80;
const PRIORITY_BYTES: u32 = 60;
const SET_PRIORITY_BYTES: u32 = 424;
const SCHEDULER_CONTROL_BYTES: u32 = 60;
const SWITCH_CALLBACK_BYTES: u32 = 112;
const CONDITION_WAIT_BYTES: u32 = 220;
const MUTEX_INIT_BYTES: u32 = 56;
const MESSAGE_SEND_BYTES: u32 = 200;
const MESSAGE_RECEIVE_BYTES: u32 = 220;
const MUTEX_LOCK_BYTES: u32 = 220;
const MUTEX_TRY_LOCK_BYTES: u32 = 188;
const MUTEX_UNLOCK_BYTES: u32 = 200;
const UNLOCK_ALL_MUTEXES: u32 = 0x801b_3010;
const UNLOCK_ALL_MUTEXES_BYTES: u32 = 108;
const ACTIVE_HEAD: u32 = 0x8000_00dc;
const ACTIVE_TAIL: u32 = 0x8000_00e0;
const CLEAR_CONTEXT: u32 = 0x801a_cf80;
const INIT_THREAD_QUEUE: u32 = 0x801b_4b20;
const CURRENT_THREAD_GETTER: u32 = 0x801b_4b30;
const DISABLE_SCHEDULER: u32 = 0x801b_4b70;
const DISABLE_INTERRUPTS: u32 = 0x801b_1140;
const RESTORE_INTERRUPTS: u32 = 0x801b_1180;
const UNSET_BYTES: u32 = 104;
const RUN_QUEUES: u32 = 0x8038_ec50;
const UNSET_RUN: u32 = 0x801b_4bf0;
const EFFECTIVE_PRIORITY: u32 = 0x801b_4c60;
const SET_EFFECTIVE_PRIORITY: u32 = 0x801b_4ca0;
const PROMOTE_THREAD: u32 = 0x801b_4e50;
const SLEEP_THREAD: u32 = 0x801b_5c90;
const WAKE_THREAD: u32 = 0x801b_5d80;
const SELECT_THREAD: u32 = 0x801b_4ea0;
// The interpreter must still see the later E1 idle-loop entry at 0x801b4ff0.
const SELECT_FORCED_BYTES: u32 = 0x801b_4ff0 - SELECT_THREAD;
const CURRENT_CONTEXT_GETTER: u32 = 0x801a_cda0;
const SAVE_CONTEXT: u32 = 0x801a_cdb0;
const SAVE_CONTEXT_BYTES: u32 = 128;
const RESCHEDULE: u32 = 0x801b_50d0;
const HINT_FROM_R13: u32 = 0x4f7c;
const SCHEDULER_COUNT_FROM_R13: u32 = 0x4f80;
const SWITCH_CALLBACK_FROM_R13: u32 = 0x6150;
const DEFAULT_SWITCH_CALLBACK: u32 = 0x801b_4810;
const STATE: u32 = 0x2c8;
const CONTEXT_FLAGS: u32 = 0x1a2;
const ATTR: u32 = 0x2ca;
const SUSPEND: u32 = 0x2cc;
const PRIORITY: u32 = 0x2d0;
const BASE_PRIORITY: u32 = 0x2d4;
const RETVAL: u32 = 0x2d8;
const QUEUE: u32 = 0x2dc;
const NEXT: u32 = 0x2e0;
const PREV: u32 = 0x2e4;
const JOIN_QUEUE: u32 = 0x2e8;
const WAIT_MUTEX: u32 = 0x2f0;
const OWNED_HEAD: u32 = 0x2f4;
const OWNED_TAIL: u32 = 0x2f8;
const ACTIVE_NEXT: u32 = 0x2fc;
const ACTIVE_PREV: u32 = 0x300;
pub(super) const THREAD_BYTES: u32 = 0x318;
const MUTEX_OWNER: u32 = 8;
const MUTEX_COUNT: u32 = 12;
const MUTEX_NEXT: u32 = 16;
const MUTEX_PREV: u32 = 20;
const MUTEX_BYTES: u32 = 24;
const BLR: u32 = 0x4e80_0020;
const READY: u16 = 1;
const RUNNING: u16 = 2;
const WAITING: u16 = 4;
const MORIBUND: u16 = 8;
const EXIT_TCB_READS: u8 = 0b11;
const ACTIVE_NEXT_READ: u8 = 1 << 2;
const ACTIVE_PREV_READ: u8 = 1 << 3;
const ACTIVE_HEAD_READ: u8 = 1 << 4;
const ACTIVE_TAIL_READ: u8 = 1 << 5;
const ACTIVE_LINK_READS: u8 = ACTIVE_NEXT_READ | ACTIVE_PREV_READ;
const JOIN_TCB_READS: u8 = 0b11;
const JOIN_RETVAL_READ: u8 = 1 << 6;
const RESUME_WAIT_BEFORE_PRIORITY: usize = 3;
const RESUME_WAIT_TCB_READS: u8 = 0b0011;
const RESUME_WAIT_ALL_READS: u8 = 0b1111;
const SUSPEND_WAIT_ALL_READS: u8 = 0b1111;
const WAIT_PRIORITY_UNLINK_LOADS: usize = 3;
const WAIT_PRIORITY_INSERT_STORES: usize = 4;
const WAIT_PRIORITY_OWNER_LOADS: usize = 2;
const CANCEL_WAIT_UNLINK_STORES: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Store {
    Word(u32, u32),
    Half(u32, u16),
}

impl Store {
    pub(super) fn address(self) -> u32 {
        match self {
            Self::Word(address, _) | Self::Half(address, _) => address,
        }
    }

    pub(super) fn width(self) -> u32 {
        match self {
            Self::Word(..) => 4,
            Self::Half(..) => 2,
        }
    }

    pub(super) fn apply(self, mem: &mut Mem) {
        match self {
            Self::Word(address, value) => {
                mem.write_u32(address, value).expect("verified guest word")
            }
            Self::Half(address, value) => mem
                .write_u16(address, value)
                .expect("verified guest halfword"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum ThreadOperation {
    Wake,
    ConditionSignal,
    ConditionWaitRelease,
    Sleep,
    Yield,
    SelectForced,
    Create,
    Cancel,
    CancelSuspended,
    CancelReady,
    CancelWaiting,
    CancelRunning,
    CancelRunningDetached,
    CancelQueuedDetached,
    Exit,
    Join,
    Detach,
    Suspend,
    Resume,
    Priority,
    SchedulerDisable,
    SchedulerEnable,
    SwitchCallback,
    HeapAllocMode,
    HeapGroupId,
    MutexInit,
    MutexLock,
    MutexTryLock,
    MutexUnlock,
    MutexUnlockAll,
    MessageReceiveWake,
    MessageSendWake,
    MessageBlock(RamMessage),
}

#[derive(Clone, Copy)]
struct CancelOwnerPriority {
    mutex: u32,
    thread: u32,
    previous: u32,
    priority: u32,
}

#[derive(Clone, Copy)]
enum CancelTransition {
    Suspended,
    Ready(usize),
    Waiting {
        suspended: bool,
        owner_priority: Option<CancelOwnerPriority>,
    },
    Running,
}

#[derive(Clone, Copy)]
enum Path {
    Wake,
    Sleep {
        thread: u32,
    },
    Yield,
    SelectForced {
        thread: u32,
        lock: u32,
        queue: u32,
        hint: u32,
    },
    Create {
        context_args: [u32; 3],
    },
    Cancel {
        thread: u32,
        transition: CancelTransition,
        active_reads: u8,
    },
    Exit {
        thread: u32,
        active_reads: u8,
    },
    Join {
        thread: u32,
    },
    JoinReap {
        thread: u32,
        output: u32,
        reads: u8,
    },
    Detach {
        thread: u32,
        active_reads: u8,
    },
    Suspend {
        thread: u32,
        previous: u32,
        hint: Option<u32>,
    },
    SuspendReady {
        thread: u32,
        hint: u32,
    },
    SuspendWaiting {
        thread: u32,
        queue: u32,
        hint: u32,
    },
    ResumeReady {
        thread: u32,
        priority: u32,
    },
    ResumeClamp {
        thread: u32,
    },
    ResumeWaiting {
        thread: u32,
        priority: u32,
        hint: u32,
    },
    MaskedCount {
        previous: u32,
    },
    SwitchCallback {
        address: u32,
        result: u32,
    },
    HeapSetting {
        address: u32,
        result: u32,
    },
    PriorityReady {
        thread: u32,
        removal: usize,
    },
    PriorityWaiting {
        thread: u32,
        owner: u32,
    },
    MutexInit {
        mutex: u32,
    },
    Mutex {
        current: u32,
        result: Option<u32>,
    },
    MutexBlock {
        current: u32,
        mutex: u32,
        owner: u32,
        priority: u32,
    },
    MutexRelease {
        owner: u32,
        queue: u32,
        priority: Option<u32>,
        condition_wait: bool,
    },
    UnlockOwned {
        owner: u32,
        queue: u32,
    },
    MessageBlock {
        descriptor: u32,
        queue: u32,
        transfer: RamMessage,
    },
    MessageWake {
        queue: u32,
        transfer: RamMessage,
    },
}

pub(super) struct ThreadMutation {
    code: Range<u32>,
    thunk: Option<u32>,
    stack: Range<u32>,
    protected: Vec<Range<usize>>,
    stores: Vec<Store>,
    path: Path,
    mutex_priority_reads: Vec<u32>,
}

impl ThreadMutation {
    pub(super) fn check(
        operation: ThreadOperation,
        mem: &Mem,
        entry: u32,
        cpu: &Cpu,
    ) -> Option<Self> {
        let argument = cpu.gpr[3];
        let ret = cpu.lr & !3;
        let thunk = matches!(operation, ThreadOperation::ConditionSignal).then_some(entry);
        let entry = if thunk.is_some() { WAKE_THREAD } else { entry };
        let stack = stack_frame(mem, entry, cpu.gpr[1])?;
        let body_bytes = match operation {
            ThreadOperation::Wake | ThreadOperation::ConditionSignal => WAKE_BYTES,
            ThreadOperation::ConditionWaitRelease => CONDITION_WAIT_BYTES,
            ThreadOperation::Sleep => SLEEP_BYTES,
            ThreadOperation::Exit => EXIT_BYTES,
            ThreadOperation::Join => JOIN_BYTES,
            ThreadOperation::Detach => DETACH_BYTES,
            ThreadOperation::Yield => YIELD_BYTES,
            ThreadOperation::SelectForced if entry == SELECT_THREAD => SELECT_FORCED_BYTES,
            ThreadOperation::SelectForced => return None,
            ThreadOperation::Create if entry == CREATE_THREAD => CREATE_BYTES,
            ThreadOperation::Create => return None,
            ThreadOperation::Cancel
            | ThreadOperation::CancelSuspended
            | ThreadOperation::CancelReady
            | ThreadOperation::CancelWaiting
            | ThreadOperation::CancelRunning
            | ThreadOperation::CancelRunningDetached
            | ThreadOperation::CancelQueuedDetached
                if entry == CANCEL_THREAD =>
            {
                CANCEL_BYTES
            }
            ThreadOperation::Cancel
            | ThreadOperation::CancelSuspended
            | ThreadOperation::CancelReady
            | ThreadOperation::CancelWaiting
            | ThreadOperation::CancelRunning
            | ThreadOperation::CancelRunningDetached
            | ThreadOperation::CancelQueuedDetached => return None,
            ThreadOperation::Suspend => SUSPEND_BYTES,
            ThreadOperation::Resume => RESUME_BYTES,
            ThreadOperation::Priority => SET_PRIORITY_BYTES,
            ThreadOperation::SchedulerDisable | ThreadOperation::SchedulerEnable => {
                SCHEDULER_CONTROL_BYTES
            }
            ThreadOperation::SwitchCallback => SWITCH_CALLBACK_BYTES,
            ThreadOperation::HeapAllocMode => HEAP_ALLOC_MODE_BYTES,
            ThreadOperation::HeapGroupId => HEAP_GROUP_BYTES,
            ThreadOperation::MutexInit => MUTEX_INIT_BYTES,
            ThreadOperation::MutexLock => MUTEX_LOCK_BYTES,
            ThreadOperation::MutexTryLock => MUTEX_TRY_LOCK_BYTES,
            ThreadOperation::MutexUnlock => MUTEX_UNLOCK_BYTES,
            ThreadOperation::MutexUnlockAll => UNLOCK_ALL_MUTEXES_BYTES,
            ThreadOperation::MessageReceiveWake
            | ThreadOperation::MessageBlock(RamMessage::Receive) => MESSAGE_RECEIVE_BYTES,
            ThreadOperation::MessageSendWake | ThreadOperation::MessageBlock(RamMessage::Send) => {
                MESSAGE_SEND_BYTES
            }
            ThreadOperation::MessageBlock(RamMessage::Init) => return None,
        };
        let code = entry..entry.checked_add(body_bytes)?;
        let mut protected = Vec::new();
        let takes_zero = matches!(
            operation,
            ThreadOperation::SchedulerDisable
                | ThreadOperation::SchedulerEnable
                | ThreadOperation::SwitchCallback
                | ThreadOperation::Yield
                | ThreadOperation::Exit
        );
        if ret == 0 || (argument == 0 && !takes_zero) {
            return None;
        }
        for (address, size) in [(entry, body_bytes), (stack.start, stack.end - stack.start)] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        // The exit trampoline can be entered via the thread's own LR.
        if !matches!(operation, ThreadOperation::Exit) || ret != entry {
            reserve_span(mem, &mut protected, ret, 4)?;
        }
        if let Some(thunk) = thunk {
            reserve_span(mem, &mut protected, thunk, 4)?;
            if word(mem, thunk)? != condition_signal_branch(thunk) {
                return None;
            }
        }
        let mut mutex_priority_reads = Vec::new();
        let (path, stores) = match operation {
            ThreadOperation::MessageBlock(transfer) => {
                reserve_span(mem, &mut protected, CURRENT_THREAD, 4)?;
                let current = word(mem, CURRENT_THREAD)?;
                reserve_span(mem, &mut protected, current, THREAD_BYTES)?;
                if current == 0
                    || thread_state(mem, current)? != RUNNING
                    || word(mem, current + SUSPEND)? != 0
                    || word(mem, current + QUEUE)? != 0
                {
                    return None;
                }
                let queue = transfer.reserve_blocked_ring(mem, &cpu.gpr, &mut protected)?;
                queue_nodes(mem, &mut protected, queue, QueueKind::NonMutexWait)?;
                (
                    Path::MessageBlock {
                        descriptor: argument,
                        queue,
                        transfer,
                    },
                    Vec::new(),
                )
            }
            ThreadOperation::MessageReceiveWake | ThreadOperation::MessageSendWake => {
                reserve_span(mem, &mut protected, CURRENT_THREAD, 4)?;
                let current = word(mem, CURRENT_THREAD)?;
                reserve_span(mem, &mut protected, current, THREAD_BYTES)?;
                if current == 0 || thread_state(mem, current)? != RUNNING {
                    return None;
                }
                reserve_span(mem, &mut protected, RUN_QUEUES, 32 * 8)?;
                let transfer = if matches!(operation, ThreadOperation::MessageSendWake) {
                    RamMessage::Send
                } else {
                    RamMessage::Receive
                };
                let queue = argument.checked_add(transfer.wake_queue_offset()?)?;
                let stores = transfer.wake_stores(mem, &cpu.gpr, &mut protected)?;
                queue_nodes(mem, &mut protected, queue, QueueKind::NonMutexWait)?;
                (Path::MessageWake { queue, transfer }, stores)
            }
            ThreadOperation::SchedulerDisable | ThreadOperation::SchedulerEnable => {
                let address = cpu.gpr[13].checked_sub(SCHEDULER_COUNT_FROM_R13)?;
                reserve_span(mem, &mut protected, address, 4)?;
                let previous = word(mem, address)?;
                let count = if matches!(operation, ThreadOperation::SchedulerDisable) {
                    previous.wrapping_add(1)
                } else {
                    previous.wrapping_sub(1)
                };
                (
                    Path::MaskedCount { previous },
                    vec![Store::Word(address, count)],
                )
            }
            ThreadOperation::SwitchCallback => {
                let address = cpu.gpr[13].checked_sub(SWITCH_CALLBACK_FROM_R13)?;
                let callback = if argument == 0 {
                    DEFAULT_SWITCH_CALLBACK
                } else {
                    argument
                };
                reserve_span(mem, &mut protected, address, 4)?;
                reserve_span(mem, &mut protected, callback, 4)?;
                let previous = word(mem, address)?;
                let result = if previous == DEFAULT_SWITCH_CALLBACK {
                    0
                } else {
                    previous
                };
                (
                    Path::SwitchCallback { address, result },
                    vec![Store::Word(address, callback)],
                )
            }
            ThreadOperation::MutexInit => {
                reserve_span(mem, &mut protected, argument, 16)?;
                (
                    Path::MutexInit { mutex: argument },
                    [0, 4, MUTEX_OWNER, MUTEX_COUNT]
                        .into_iter()
                        .map(|offset| Store::Word(argument + offset, 0))
                        .collect(),
                )
            }
            ThreadOperation::HeapAllocMode | ThreadOperation::HeapGroupId => {
                reserve_span(mem, &mut protected, argument, 0x50)?;
                if word(mem, argument)? != u32::from_be_bytes(*b"EXPH") {
                    return None;
                }
                let allocation_mode = matches!(operation, ThreadOperation::HeapAllocMode);
                let address = argument + if allocation_mode { 0x4e } else { 0x4c };
                let old = u16::from_be_bytes(mem.ram(address, 2)?.try_into().ok()?);
                let input = cpu.gpr[4] as u16;
                let (value, result) = if allocation_mode {
                    ((old & !1) | (input & 1), old & 1)
                } else {
                    (input, old)
                };
                (
                    Path::HeapSetting {
                        address,
                        result: u32::from(result),
                    },
                    vec![Store::Half(address, value)],
                )
            }
            ThreadOperation::Yield => (Path::Yield, Vec::new()),
            ThreadOperation::SelectForced => select_forced_plan(mem, &mut protected, cpu)?,
            ThreadOperation::Create => create_thread_plan(mem, &mut protected, cpu)?,
            ThreadOperation::Cancel
            | ThreadOperation::CancelSuspended
            | ThreadOperation::CancelReady
            | ThreadOperation::CancelWaiting
            | ThreadOperation::CancelRunning
            | ThreadOperation::CancelRunningDetached
            | ThreadOperation::CancelQueuedDetached => cancel_thread_plan(
                mem,
                &mut protected,
                stack.start,
                cpu,
                operation,
                &mut mutex_priority_reads,
            )?,
            ThreadOperation::Suspend => suspend_stores(mem, &mut protected, argument, cpu.gpr[13])?,
            ThreadOperation::Join => {
                reserve_span(mem, &mut protected, argument, THREAD_BYTES)?;
                reserve_span(mem, &mut protected, CURRENT_THREAD, 4)?;
                let current = word(mem, CURRENT_THREAD)?;
                reserve_span(mem, &mut protected, current, THREAD_BYTES)?;
                let output = cpu.gpr[4];
                if output != 0 {
                    reserve_span(mem, &mut protected, output, 4)?;
                }
                let state = thread_state(mem, argument)?;
                if current == 0
                    || thread_state(mem, current)? != RUNNING
                    || word(mem, current + SUSPEND)? != 0
                    || word(mem, argument + STATE)? & 1 != 0
                    || word(mem, argument + JOIN_QUEUE)? != 0
                    || word(mem, argument + JOIN_QUEUE + 4)? != 0
                {
                    return None;
                }
                if state == MORIBUND {
                    let (active_reads, mut stores) = active_reap_stores(
                        mem,
                        &mut protected,
                        argument,
                        &[(current, THREAD_BYTES)],
                    )?;
                    let mut reads = JOIN_TCB_READS | active_reads;
                    if output != 0 {
                        stores.insert(0, Store::Word(output, word(mem, argument + RETVAL)?));
                        reads |= JOIN_RETVAL_READ;
                    }
                    (
                        Path::JoinReap {
                            thread: argument,
                            output,
                            reads,
                        },
                        stores,
                    )
                } else if matches!(state, READY | RUNNING | WAITING) {
                    (Path::Join { thread: argument }, Vec::new())
                } else {
                    return None;
                }
            }
            ThreadOperation::Exit => {
                reserve_span(mem, &mut protected, CURRENT_THREAD, 4)?;
                reserve_span(mem, &mut protected, FPU_OWNER, 4)?;
                reserve_span(mem, &mut protected, UNLOCK_ALL_MUTEXES, 4)?;
                let thread = word(mem, CURRENT_THREAD)?;
                if thread == 0 {
                    return None;
                }
                reserve_span(mem, &mut protected, thread, THREAD_BYTES)?;
                if thread_state(mem, thread)? != RUNNING
                    || word(mem, thread + SUSPEND)? != 0
                    || word(mem, thread + QUEUE)? != 0
                {
                    return None;
                }
                queue_nodes(
                    mem,
                    &mut protected,
                    thread + JOIN_QUEUE,
                    QueueKind::OrderedWait,
                )?;
                let (active_reads, stores) = if word(mem, thread + STATE)? & 1 != 0 {
                    active_reap_stores(mem, &mut protected, thread, &[])?
                } else {
                    (
                        0,
                        vec![
                            Store::Half(thread + STATE, MORIBUND),
                            Store::Word(thread + RETVAL, argument),
                        ],
                    )
                };
                (
                    Path::Exit {
                        thread,
                        active_reads,
                    },
                    stores,
                )
            }
            ThreadOperation::Detach => {
                reserve_span(mem, &mut protected, argument, THREAD_BYTES)?;
                let state = thread_state(mem, argument)?;
                if !matches!(state, READY | RUNNING | WAITING | MORIBUND) {
                    return None;
                }
                let joiners = queue_nodes(
                    mem,
                    &mut protected,
                    argument + JOIN_QUEUE,
                    QueueKind::OrderedWait,
                )?;
                let (active_reads, mut stores) = if state == MORIBUND {
                    if !joiners.is_empty() {
                        return None;
                    }
                    active_reap_stores(mem, &mut protected, argument, &[])?
                } else {
                    (0, Vec::new())
                };
                let address = argument + ATTR;
                let attributes = u16::from_be_bytes(mem.ram(address, 2)?.try_into().ok()?);
                stores.insert(0, Store::Half(address, attributes | 1));
                (
                    Path::Detach {
                        thread: argument,
                        active_reads,
                    },
                    stores,
                )
            }
            ThreadOperation::ConditionWaitRelease => {
                reserve_span(mem, &mut protected, argument, 8)?;
                if word(mem, argument)? != 0 || word(mem, argument + 4)? != 0 {
                    return None;
                }
                mutex_stores(
                    mem,
                    &mut protected,
                    cpu.gpr[4],
                    operation,
                    &mut mutex_priority_reads,
                )?
            }
            ThreadOperation::MutexLock
            | ThreadOperation::MutexTryLock
            | ThreadOperation::MutexUnlock => mutex_stores(
                mem,
                &mut protected,
                argument,
                operation,
                &mut mutex_priority_reads,
            )?,
            ThreadOperation::MutexUnlockAll if cpu.msr & MSR_EE == 0 => {
                unlock_owned_stores(mem, &mut protected, argument)?
            }
            ThreadOperation::Priority
                if cpu.msr & MSR_EE == 0
                    && mem.ram(argument, THREAD_BYTES as usize).is_some()
                    && thread_state(mem, argument)? == WAITING =>
            {
                waiting_priority_stores(
                    mem,
                    &mut protected,
                    argument,
                    cpu.gpr[4],
                    &mut mutex_priority_reads,
                )?
            }
            _ => {
                let hint = cpu.gpr[13].checked_sub(HINT_FROM_R13)?;
                reserve_span(mem, &mut protected, RUN_QUEUES, 32 * 8)?;
                reserve_span(mem, &mut protected, hint, 8)?;
                match operation {
                    ThreadOperation::Wake | ThreadOperation::ConditionSignal => (
                        Path::Wake,
                        wake_stores(mem, &mut protected, argument, hint)?,
                    ),
                    ThreadOperation::Sleep => sleep_stores(mem, &mut protected, argument, hint)?,
                    ThreadOperation::Resume => resume_stores(mem, &mut protected, argument, hint)?,
                    ThreadOperation::Priority if cpu.msr & MSR_EE == 0 => {
                        priority_stores(mem, &mut protected, argument, cpu.gpr[4], hint)?
                    }
                    _ => return None,
                }
            }
        };
        Some(Self {
            code,
            thunk,
            stack,
            protected,
            stores,
            path,
            mutex_priority_reads,
        })
    }

    // The dispatcher watches the entry span; verify checks a tail target separately.
    pub(super) fn terminal_bound(&self) -> u32 {
        self.thunk.unwrap_or(self.code.end - 4)
    }

    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        observed: impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        if let Path::Create { context_args } = self.path {
            return self.verify_create(cpu, mem, end, context_args);
        }
        if matches!(self.path, Path::Cancel { .. }) {
            return self.verify_cancel(cpu, mem, end, &observed);
        }
        if let Path::SelectForced {
            thread,
            lock,
            queue,
            hint,
        } = self.path
        {
            let reads = [
                (32, lock),
                (32, CURRENT_THREAD),
                (40, thread + STATE),
                (32, thread + PRIORITY),
                (32, queue + 4),
                (32, hint + 4),
                (40, thread + CONTEXT_FLAGS),
            ];
            return self.verify_select_forced(cpu, mem, end, thread, reads, &observed);
        }
        if let Some(thunk) = self.thunk {
            if cpu.pc != thunk
                || word(mem, thunk)? != condition_signal_branch(thunk)
                || observed(self.code.start, self.code.end - 4)
                || cpu.cycles.checked_add(1)? >= end
            {
                return None;
            }
            cpu.step(mem).ok()?;
            if cpu.pc != self.code.start {
                return None;
            }
        }
        let (initial_lr, initial_msr, initial_gpr) = (cpu.lr, cpu.msr, cpu.gpr);
        let mut masked = matches!(
            self.path,
            Path::PriorityReady { .. } | Path::PriorityWaiting { .. } | Path::UnlockOwned { .. }
        );
        let fixed_interrupt_leaves = matches!(
            self.path,
            Path::SuspendWaiting { .. } | Path::ResumeClamp { .. } | Path::MutexBlock { .. }
        );
        let mut restored = false;
        let mut checked_priority = false;
        let mut read_callback = false;
        let mut read_recursion = false;
        let mut initialized_queue = false;
        let mut read_attributes = false;
        let mut read_detach_state = false;
        let mut cleared_context = false;
        let mut prefix_reads = 0;
        let mut pending_thread = match self.path {
            Path::Sleep { thread } => Some(thread),
            Path::Mutex { current, .. } | Path::MutexBlock { current, .. } => Some(current),
            Path::MutexRelease { owner, .. } => Some(owner),
            _ => None,
        };
        let mut pending = self.stores.clone();
        let mut waiting_loads = self.mutex_priority_reads.iter().copied();
        let after_unlink_loads = waiting_loads
            .len()
            .saturating_sub(WAIT_PRIORITY_UNLINK_LOADS);
        let recursion_word = match self.path {
            Path::MutexRelease {
                queue,
                condition_wait: true,
                ..
            } => Some(queue + MUTEX_COUNT),
            _ => None,
        };
        let ordered_stores = matches!(
            self.path,
            Path::Suspend { .. }
                | Path::SuspendWaiting { .. }
                | Path::ResumeWaiting { .. }
                | Path::ResumeClamp { .. }
                | Path::JoinReap { .. }
                | Path::UnlockOwned { .. }
                | Path::PriorityWaiting { .. }
                | Path::MessageWake {
                    transfer: RamMessage::Send,
                    ..
                }
        ) || matches!(self.path, Path::Exit { active_reads, .. } | Path::Detach { active_reads, .. } if active_reads != 0);
        let mut stores = Vec::new();
        while self.code.contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                _ if plain(instruction) || arithmetic(instruction) => {}
                18 if instruction & 3 == 1 => {
                    if matches!(self.path, Path::PriorityWaiting { .. }) {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    if let Path::MutexInit { mutex } = self.path {
                        const QUEUE_TERMINAL: u32 = INIT_THREAD_QUEUE + 12;
                        const QUEUE_CYCLES: u64 = 4;
                        if initialized_queue
                            || cpu.pc != INIT_THREAD_QUEUE
                            || cpu.gpr[3] != mutex
                            || !can_clear_pair(mem, cpu.pc, mutex)
                            || cpu.cycles.checked_add(QUEUE_CYCLES)? >= end
                        {
                            return None;
                        }
                        unseen_leaf(mem, cpu.pc, QUEUE_TERMINAL, &self.protected, &observed)?;
                        if !crate::run_through(cpu, mem, QUEUE_TERMINAL, QUEUE_CYCLES)
                            || cpu.pc != pc + 4
                        {
                            return None;
                        }
                        stores.extend(pending.drain(..2));
                        initialized_queue = true;
                        continue;
                    }
                    if !masked {
                        if fixed_interrupt_leaves && cpu.pc != DISABLE_INTERRUPTS {
                            return None;
                        }
                        run_interrupt(
                            InterruptMask::Disable,
                            cpu,
                            mem,
                            end,
                            &self.protected,
                            &observed,
                        )?;
                        if cpu.pc != pc + 4 || cpu.msr & MSR_EE != 0 {
                            return None;
                        }
                        masked = true;
                        continue;
                    }
                    let removal = match self.path {
                        Path::PriorityReady { thread, removal } => {
                            if pending.len() != self.stores.len() {
                                return None;
                            }
                            Some((thread, removal))
                        }
                        Path::SuspendReady { thread, .. } if !pending.is_empty() => {
                            if prefix_reads != 0b011 || pending.len() + 1 != self.stores.len() {
                                return None;
                            }
                            Some((thread, pending.len()))
                        }
                        _ => None,
                    };
                    if let Some((thread, removal)) = removal {
                        if cpu.pc != UNSET_RUN || cpu.gpr[3] != thread {
                            return None;
                        }
                        let checked =
                            self.verify_unset_run(cpu, mem, end, &observed, &pending[..removal])?;
                        pending.drain(..removal);
                        stores.extend(checked);
                        if cpu.pc != pc + 4 {
                            return None;
                        }
                        continue;
                    }
                    if let Some(thread) = pending_thread.take() {
                        let terminal = CURRENT_THREAD_GETTER + 8;
                        let cycles = CurrentGuestRecord::MAX_CYCLES;
                        if cpu.pc != CURRENT_THREAD_GETTER
                            || CurrentGuestRecord::Thread.read(mem, cpu.pc)? != thread
                            || cpu.cycles.checked_add(cycles)? >= end
                        {
                            return None;
                        }
                        unseen_leaf(mem, cpu.pc, terminal, &self.protected, &observed)?;
                        if !crate::run_through(cpu, mem, terminal, cycles)
                            || cpu.pc != pc + 4
                            || cpu.gpr[3] != thread
                        {
                            return None;
                        }
                        continue;
                    }
                    if let Path::MutexRelease {
                        owner, priority, ..
                    } = self.path
                    {
                        if cpu.pc == EFFECTIVE_PRIORITY {
                            let priority = priority?;
                            if checked_priority
                                || pending != [Store::Word(owner + PRIORITY, priority)]
                                || cpu.gpr[3] != owner
                            {
                                return None;
                            }
                            verify_priority(
                                cpu,
                                mem,
                                end,
                                &self.protected,
                                &observed,
                                (
                                    owner,
                                    priority,
                                    PriorityLoads::AnyOrder(&self.mutex_priority_reads),
                                ),
                            )?;
                            if cpu.pc != pc + 4 {
                                return None;
                            }
                            checked_priority = true;
                            continue;
                        }
                        if checked_priority != priority.is_some() {
                            return None;
                        }
                    }
                    if let Path::Exit {
                        thread,
                        active_reads,
                    } = self.path
                    {
                        if !cleared_context {
                            if prefix_reads != 1 || cpu.msr != initial_msr & !MSR_EE {
                                return None;
                            }
                            verify_exit_context(
                                cpu,
                                mem,
                                end,
                                thread,
                                &self.protected,
                                &observed,
                                &mut stores,
                            )?;
                            if cpu.pc != pc + 4 {
                                return None;
                            }
                            cleared_context = true;
                            continue;
                        }
                        // Leave mutex cleanup, waking and thread selection to guest code.
                        return (cpu.pc == UNLOCK_ALL_MUTEXES
                            && cpu.gpr[3] == thread
                            && prefix_reads == (EXIT_TCB_READS | active_reads)
                            && pending.is_empty()
                            && cpu.msr == initial_msr & !MSR_EE
                            && cpu.gpr[1] == self.stack.start
                            && cpu.cycles < end)
                            .then_some(stores);
                    }
                    if let Path::Detach {
                        thread,
                        active_reads,
                    } = self.path
                    {
                        // Let the original wakeup call publish any ready threads
                        // and leave the interrupt restore to the guest epilogue.
                        return (cpu.pc == WAKE_THREAD
                            && cpu.gpr[3] == thread + JOIN_QUEUE
                            && read_attributes
                            && read_detach_state
                            && prefix_reads == active_reads
                            && pending.is_empty()
                            && cpu.msr & MSR_EE == 0
                            && cpu.gpr[1] == self.stack.start
                            && cpu.cycles < end)
                            .then_some(stores);
                    }
                    if let Path::MutexRelease { queue, .. } | Path::MessageWake { queue, .. } =
                        self.path
                    {
                        // PPC holds the scheduler before moving either condition
                        // or mutex waiters. A plain release goes directly to wake.
                        let expected = if recursion_word.is_some() {
                            cpu.pc == DISABLE_SCHEDULER
                        } else {
                            cpu.pc == WAKE_THREAD && cpu.gpr[3] == queue
                        };
                        return (expected
                            && pending.is_empty()
                            && cpu.msr & MSR_EE == 0
                            && cpu.gpr[1] == self.stack.start
                            && cpu.cycles < end)
                            .then_some(stores);
                    }
                    if let Path::UnlockOwned { queue, .. } = self.path {
                        // The checked prefix ends at the actual wake entry. The
                        // guest may schedule and then continue its release loop.
                        return (cpu.pc == WAKE_THREAD
                            && cpu.gpr[3] == queue
                            && prefix_reads == 0b11
                            && pending.is_empty()
                            && cpu.msr == initial_msr
                            && cpu.gpr[1] == self.stack.start
                            && cpu.cycles < end)
                            .then_some(stores);
                    }
                    if let Path::MutexBlock {
                        owner, priority, ..
                    } = self.path
                    {
                        // Retire the original BL. Inheritance and the suspended
                        // lock frame's sleep/retry path are guest responsibilities.
                        return (cpu.pc == PROMOTE_THREAD
                            && cpu.gpr[3] == owner
                            && cpu.gpr[4] == priority
                            && prefix_reads == 0b11
                            && pending.is_empty()
                            && cpu.msr == initial_msr & !MSR_EE
                            && cpu.gpr[1] == self.stack.start
                            && cpu.cycles < end)
                            .then_some(stores);
                    }
                    if matches!(
                        self.path,
                        Path::MaskedCount { .. }
                            | Path::SwitchCallback { .. }
                            | Path::HeapSetting { .. }
                            | Path::Mutex { .. }
                            | Path::JoinReap { .. }
                            | Path::Suspend { hint: None, .. }
                            | Path::ResumeClamp { .. }
                    ) || matches!(
                        self.path,
                        Path::ResumeWaiting { hint, .. }
                            | Path::SuspendReady { hint, .. }
                            | Path::SuspendWaiting { hint, .. }
                            if pending.is_empty() && word(mem, hint) == Some(0)
                    ) {
                        if restored
                            || !pending.is_empty()
                            || cpu.gpr[3] != u32::from(initial_msr & MSR_EE != 0)
                            || (fixed_interrupt_leaves && cpu.pc != RESTORE_INTERRUPTS)
                        {
                            return None;
                        }
                        run_interrupt(
                            InterruptMask::Restore,
                            cpu,
                            mem,
                            end,
                            &self.protected,
                            &observed,
                        )?;
                        if cpu.pc != pc + 4 || cpu.msr != initial_msr {
                            return None;
                        }
                        restored = true;
                        continue;
                    }
                    if cpu.pc == EFFECTIVE_PRIORITY {
                        let (thread, priority, written) = match self.path {
                            Path::ResumeReady { thread, priority } => (thread, priority, 1),
                            Path::ResumeWaiting {
                                thread, priority, ..
                            } if prefix_reads == RESUME_WAIT_TCB_READS => {
                                (thread, priority, RESUME_WAIT_BEFORE_PRIORITY)
                            }
                            _ => return None,
                        };
                        if checked_priority
                            || pending.len() + written != self.stores.len()
                            || pending.contains(&Store::Word(thread + SUSPEND, 0))
                            || cpu.gpr[3] != thread
                        {
                            return None;
                        }
                        verify_priority(
                            cpu,
                            mem,
                            end,
                            &self.protected,
                            &observed,
                            (thread, priority, PriorityLoads::AnyOrder(&[])),
                        )?;
                        if cpu.pc != pc + 4 {
                            return None;
                        }
                        checked_priority = true;
                        continue;
                    }
                    // Retire the original BL. System dispatches the sleep or
                    // selection, including any switch away from this frame.
                    let handoff = match self.path {
                        Path::Yield => cpu.pc == SELECT_THREAD && cpu.gpr[3] == 1,
                        Path::ResumeWaiting { hint, .. } => {
                            checked_priority
                                && prefix_reads == RESUME_WAIT_ALL_READS
                                && word(mem, hint)? != 0
                                && ((cpu.pc == SELECT_THREAD && cpu.gpr[3] == 0)
                                    || cpu.pc == RESCHEDULE)
                        }
                        Path::Suspend { hint: Some(_), .. } => {
                            prefix_reads & 0b11 == 0b11
                                && ((cpu.pc == SELECT_THREAD && cpu.gpr[3] == 0)
                                    || cpu.pc == RESCHEDULE)
                        }
                        Path::SuspendReady { hint, .. } => {
                            prefix_reads == 0b111
                                && word(mem, hint)? != 0
                                && ((cpu.pc == SELECT_THREAD && cpu.gpr[3] == 0)
                                    || cpu.pc == RESCHEDULE)
                        }
                        Path::SuspendWaiting { hint, .. } => {
                            prefix_reads == SUSPEND_WAIT_ALL_READS
                                && word(mem, hint)? != 0
                                && ((cpu.pc == SELECT_THREAD && cpu.gpr[3] == 0)
                                    || cpu.pc == RESCHEDULE)
                        }
                        Path::Join { thread } => {
                            cpu.pc == SLEEP_THREAD
                                && cpu.gpr[3] == thread + JOIN_QUEUE
                                && prefix_reads == 0b111
                        }
                        Path::MessageBlock {
                            queue, transfer, ..
                        } => {
                            let required_reads = if transfer == RamMessage::Send {
                                0b11
                            } else {
                                0b10
                            };
                            cpu.pc == SLEEP_THREAD
                                && cpu.gpr[3] == queue
                                && prefix_reads == required_reads
                        }
                        _ => {
                            (cpu.pc == SELECT_THREAD && cpu.gpr[3] == 0)
                                || (cpu.pc == RESCHEDULE
                                    && !matches!(self.path, Path::Sleep { .. }))
                        }
                    };
                    return (cpu.cycles < end
                        && handoff
                        && cpu.msr & MSR_EE == 0
                        && cpu.gpr[1] == self.stack.start
                        && pending.is_empty())
                    .then_some(stores);
                }
                31 | 32 | 36 | 37 | 40 | 42 | 44
                    if opcode != 31
                        || matches!(
                            (self.path, instruction & 0x7ff),
                            (Path::MessageWake { transfer: RamMessage::Receive, .. }, 46) // lwzx
                            | (Path::MessageWake { transfer: RamMessage::Send, .. }, 302) // stwx
                        ) =>
                {
                    if matches!(self.path, Path::Sleep { .. })
                        && opcode == 32
                        && effective_address(cpu, instruction) == CURRENT_THREAD
                        && (!masked || cpu.msr & MSR_EE != 0 || pending_thread.take().is_none())
                    {
                        return None;
                    }
                    if matches!(
                        self.path,
                        Path::Yield
                            | Path::Join { .. }
                            | Path::MessageBlock { .. }
                            | Path::Suspend { .. }
                            | Path::SuspendReady { .. }
                            | Path::SuspendWaiting { .. }
                            | Path::ResumeClamp { .. }
                            | Path::HeapSetting { .. }
                    ) {
                        let address = effective_address(cpu, instruction);
                        let field = match self.path {
                            Path::HeapSetting { address: field, .. }
                                if opcode == 40 && address == field && !pending.is_empty() =>
                            {
                                1
                            }
                            Path::Suspend { thread, .. }
                            | Path::SuspendReady { thread, .. }
                            | Path::SuspendWaiting { thread, .. }
                            | Path::ResumeClamp { thread }
                                if opcode == 32
                                    && address == thread + SUSPEND
                                    && pending.len() == self.stores.len() =>
                            {
                                1
                            }
                            Path::Suspend {
                                thread,
                                hint: Some(_),
                                ..
                            }
                            | Path::SuspendReady { thread, .. }
                            | Path::SuspendWaiting { thread, .. }
                                if opcode == 40
                                    && address == thread + STATE
                                    && pending.len() + 1 == self.stores.len() =>
                            {
                                2
                            }
                            Path::Suspend {
                                hint: Some(hint), ..
                            }
                            | Path::SuspendReady { hint, .. }
                                if opcode == 32 && address == hint && pending.is_empty() =>
                            {
                                4
                            }
                            Path::SuspendWaiting { thread, .. }
                                if opcode == 32
                                    && address == thread + WAIT_MUTEX
                                    && pending.is_empty() =>
                            {
                                8
                            }
                            Path::SuspendWaiting { hint, .. }
                                if opcode == 32
                                    && address == hint
                                    && pending.is_empty()
                                    && prefix_reads == 0b1011 =>
                            {
                                4
                            }
                            Path::Join { thread } if opcode == 40 && address == thread + ATTR => 1,
                            Path::Join { thread } if opcode == 40 && address == thread + STATE => 2,
                            Path::Join { thread }
                                if opcode == 32 && address == thread + JOIN_QUEUE =>
                            {
                                4
                            }
                            Path::MessageBlock {
                                descriptor,
                                transfer: RamMessage::Send,
                                ..
                            } if opcode == 32 && address == descriptor + CAPACITY => 1,
                            Path::MessageBlock { descriptor, .. }
                                if opcode == 32 && address == descriptor + USED =>
                            {
                                2
                            }
                            _ => 0,
                        };
                        if field == 0 {
                            // Non-stack stores in these paths are checked against the RAM plan below.
                            let allowed_access = match self.path {
                                Path::Suspend { .. } => matches!(opcode, 36 | 44),
                                Path::SuspendReady { thread, .. }
                                | Path::ResumeClamp { thread } => {
                                    opcode == 36 && address == thread + SUSPEND
                                }
                                Path::SuspendWaiting { thread, queue, .. } => {
                                    opcode == 36
                                        || (opcode == 32
                                            && masked
                                            && !restored
                                            && cpu.msr & MSR_EE == 0
                                            && [
                                                thread + QUEUE,
                                                thread + NEXT,
                                                thread + PREV,
                                                queue + 4,
                                            ]
                                            .contains(&address))
                                }
                                Path::HeapSetting { address: field, .. } => {
                                    opcode == 44 && address == field
                                }
                                _ => false,
                            };
                            if !allowed_access
                                && (!matches!(opcode, 32 | 36 | 37)
                                    || !self.stack.contains(&address)
                                    || address.checked_add(4)? > self.stack.end)
                            {
                                return None;
                            }
                        } else if !masked || cpu.msr & MSR_EE != 0 || prefix_reads & field != 0 {
                            return None;
                        }
                        prefix_reads |= field;
                    }
                    if let Path::JoinReap { thread, reads, .. } = self.path {
                        let address = effective_address(cpu, instruction);
                        match opcode {
                            40 if address == thread + ATTR && prefix_reads == 0 && masked => {
                                prefix_reads = 1;
                            }
                            40 if address == thread + STATE
                                && prefix_reads & 1 != 0
                                && !restored =>
                            {
                                if thread_state(mem, thread)? != MORIBUND {
                                    return None;
                                }
                                prefix_reads |= 2;
                            }
                            32 if self.stack.contains(&address)
                                && address.checked_add(4)? <= self.stack.end => {}
                            32 if prefix_reads & JOIN_TCB_READS == JOIN_TCB_READS && !restored => {
                                let read = if address == thread + RETVAL {
                                    JOIN_RETVAL_READ
                                } else {
                                    active_read_bit(thread, address)?
                                };
                                if reads & read == 0 || prefix_reads & read != 0 {
                                    return None;
                                }
                                prefix_reads |= read;
                            }
                            36 | 37 | 44 => {}
                            _ => return None,
                        }
                    }
                    if let Path::UnlockOwned { owner, queue } = self.path {
                        let address = effective_address(cpu, instruction);
                        match opcode {
                            32 if address == owner + OWNED_HEAD && prefix_reads == 0 => {
                                prefix_reads = 1;
                            }
                            32 if address == queue + MUTEX_NEXT && prefix_reads == 1 => {
                                prefix_reads = 0b11;
                            }
                            32 if self.stack.contains(&address)
                                && address.checked_add(4)? <= self.stack.end => {}
                            36 | 37 => {}
                            _ => return None,
                        }
                    }
                    if let Path::MutexBlock { current, mutex, .. } = self.path {
                        let address = effective_address(cpu, instruction);
                        match opcode {
                            32 if address == mutex + MUTEX_OWNER
                                && masked
                                && pending_thread.is_none()
                                && prefix_reads == 0 =>
                            {
                                prefix_reads = 1;
                            }
                            32 if address == current + PRIORITY
                                && prefix_reads == 1
                                && pending.is_empty() =>
                            {
                                prefix_reads = 0b11;
                            }
                            32 if self.stack.contains(&address)
                                && address.checked_add(4)? <= self.stack.end => {}
                            36 | 37 => {}
                            _ => return None,
                        }
                    }
                    if let Path::PriorityWaiting { thread, .. } = self.path {
                        let address = effective_address(cpu, instruction);
                        match opcode {
                            40 if address == thread + STATE && prefix_reads == 0 => {
                                prefix_reads = 1;
                            }
                            32 if self.stack.contains(&address)
                                && address.checked_add(4)? <= self.stack.end => {}
                            32 if prefix_reads == 1 => {
                                let during = if waiting_loads.len() > after_unlink_loads {
                                    self.stores.len() // unlink inputs
                                } else if waiting_loads.len() > WAIT_PRIORITY_OWNER_LOADS {
                                    WAIT_PRIORITY_INSERT_STORES // before reinsertion
                                } else {
                                    0 // return the raw owner after publishing the links
                                };
                                if pending.len() != during || waiting_loads.next() != Some(address)
                                {
                                    return None;
                                }
                            }
                            36 | 37 => {}
                            _ => return None,
                        }
                    }
                    if let Path::Exit {
                        thread,
                        active_reads,
                    } = self.path
                    {
                        let address = effective_address(cpu, instruction);
                        match opcode {
                            32 if address == CURRENT_THREAD && prefix_reads == 0 && masked => {
                                prefix_reads = 1;
                            }
                            40 if address == thread + ATTR
                                && prefix_reads == 1
                                && cleared_context =>
                            {
                                prefix_reads = EXIT_TCB_READS;
                            }
                            32 if self.stack.contains(&address)
                                && address.checked_add(4)? <= self.stack.end => {}
                            32 if prefix_reads & EXIT_TCB_READS == EXIT_TCB_READS => {
                                let read = active_read_bit(thread, address)?;
                                if active_reads & read == 0 || prefix_reads & read != 0 {
                                    return None;
                                }
                                prefix_reads |= read;
                            }
                            36 | 37 | 44 => {}
                            _ => return None,
                        }
                    }
                    if let Path::Detach {
                        thread,
                        active_reads,
                    } = self.path
                    {
                        let address = effective_address(cpu, instruction);
                        match opcode {
                            40 if masked && cpu.msr & MSR_EE == 0 => {
                                if address == thread + ATTR && !read_attributes {
                                    read_attributes = true;
                                } else if address == thread + STATE
                                    && read_attributes
                                    && pending.len() + 1 == self.stores.len()
                                    && !read_detach_state
                                {
                                    if (thread_state(mem, thread)? == MORIBUND)
                                        != (active_reads != 0)
                                    {
                                        return None;
                                    }
                                    read_detach_state = true;
                                } else {
                                    return None;
                                }
                            }
                            32 if self.stack.contains(&address)
                                && address.checked_add(4)? <= self.stack.end => {}
                            32 if read_detach_state => {
                                let read = active_read_bit(thread, address)?;
                                if active_reads & read == 0 || prefix_reads & read != 0 {
                                    return None;
                                }
                                prefix_reads |= read;
                            }
                            36 | 37 | 44 => {}
                            _ => return None,
                        }
                    }
                    if let Path::ResumeWaiting { thread, hint, .. } = self.path {
                        let address = effective_address(cpu, instruction);
                        let field = match opcode {
                            32 if address == thread + SUSPEND
                                && pending.len() == self.stores.len() =>
                            {
                                1
                            }
                            40 if address == thread + STATE
                                && pending.len() + 1 == self.stores.len() =>
                            {
                                2
                            }
                            32 if address == thread + WAIT_MUTEX && pending.is_empty() => 4,
                            32 if address == hint
                                && pending.is_empty()
                                && prefix_reads == 0b0111 =>
                            {
                                8
                            }
                            40 | 42 => return None,
                            _ => 0,
                        };
                        if field != 0
                            && (!masked
                                || restored
                                || cpu.msr & MSR_EE != 0
                                || prefix_reads & field != 0)
                        {
                            return None;
                        }
                        prefix_reads |= field;
                    }
                    if let Some(address) = recursion_word {
                        if opcode == 32 && effective_address(cpu, instruction) == address {
                            if pending.len() != self.stores.len()
                                || !masked
                                || cpu.msr & MSR_EE != 0
                            {
                                return None;
                            }
                            read_recursion = true;
                        }
                    }
                    if let Path::SwitchCallback { address, .. } = self.path {
                        if opcode == 32 {
                            let load = effective_address(cpu, instruction);
                            if load == address {
                                if read_callback || !masked || restored || cpu.msr & MSR_EE != 0 {
                                    return None;
                                }
                                read_callback = true;
                            } else if !self.stack.contains(&load)
                                || load.checked_add(4)? > self.stack.end
                            {
                                return None;
                            }
                        } else if matches!(opcode, 40 | 42) {
                            return None;
                        }
                    }
                    if let Some(store) = ram_store(cpu, mem, instruction)? {
                        if opcode == 37 && pc != self.code.start {
                            return None;
                        }
                        let address = store.address();
                        if !(self.stack.contains(&address)
                            && address + store.width() <= self.stack.end)
                        {
                            if matches!(self.path, Path::MutexInit { .. }) {
                                if !initialized_queue || pending.first() != Some(&store) {
                                    return None;
                                }
                                pending.remove(0);
                            } else {
                                let index = pending
                                    .iter()
                                    .position(|expected| expected.address() == address)?;
                                let required_reads = match self.path {
                                    Path::HeapSetting { .. } => 1,
                                    Path::MutexBlock { .. } => 1,
                                    Path::UnlockOwned { .. } => 0b11,
                                    Path::PriorityWaiting { .. } => {
                                        let loads = if pending.len() > WAIT_PRIORITY_INSERT_STORES {
                                            after_unlink_loads
                                        } else {
                                            WAIT_PRIORITY_OWNER_LOADS
                                        };
                                        if waiting_loads.len() != loads {
                                            return None;
                                        }
                                        1
                                    }
                                    Path::Exit { active_reads, .. } => {
                                        EXIT_TCB_READS | (active_reads & ACTIVE_LINK_READS)
                                    }
                                    Path::Detach {
                                        thread,
                                        active_reads,
                                    } if address != thread + ATTR => {
                                        if !read_detach_state {
                                            return None;
                                        }
                                        active_reads & ACTIVE_LINK_READS
                                    }
                                    Path::JoinReap { output, reads, .. } => {
                                        let copy_reads =
                                            reads & (JOIN_TCB_READS | JOIN_RETVAL_READ);
                                        if address == output {
                                            copy_reads
                                        } else {
                                            copy_reads | ACTIVE_LINK_READS
                                        }
                                    }
                                    Path::Suspend { thread, .. } if address == thread + SUSPEND => {
                                        0b01
                                    }
                                    Path::Suspend { .. } => 0b11,
                                    Path::SuspendReady { .. } | Path::ResumeClamp { .. } => 1,
                                    Path::SuspendWaiting { thread, .. }
                                        if address == thread + SUSPEND =>
                                    {
                                        1
                                    }
                                    Path::SuspendWaiting { .. } => 0b11,
                                    Path::ResumeWaiting { thread, .. }
                                        if address == thread + SUSPEND =>
                                    {
                                        1
                                    }
                                    Path::ResumeWaiting { .. } => {
                                        if !checked_priority
                                            && pending.len() + RESUME_WAIT_BEFORE_PRIORITY
                                                <= self.stores.len()
                                        {
                                            return None;
                                        }
                                        RESUME_WAIT_TCB_READS
                                    }
                                    _ => 0,
                                };
                                if !masked
                                    || cpu.msr & MSR_EE != 0
                                    || prefix_reads & required_reads != required_reads
                                    || pending_thread.is_some()
                                    || (matches!(self.path, Path::Detach { .. })
                                        && !read_attributes)
                                    || (ordered_stores && index != 0)
                                    || (recursion_word.is_some() && (!read_recursion || index != 0))
                                    || (matches!(self.path, Path::SwitchCallback { .. })
                                        && !read_callback)
                                    || pending.remove(index) != store
                                {
                                    return None;
                                }
                            }
                        }
                        stores.push(store);
                    }
                }
                19 if instruction == BLR => {
                    let expected = match self.path {
                        Path::MaskedCount { previous } if restored => Some(previous),
                        Path::Suspend {
                            previous,
                            hint: None,
                            ..
                        } if restored && prefix_reads == 1 => Some(previous),
                        Path::SuspendReady { .. } if restored && prefix_reads == 0b111 => Some(0),
                        Path::ResumeClamp { .. } if restored && prefix_reads == 1 => Some(0),
                        Path::SuspendWaiting { .. }
                            if restored && prefix_reads == SUSPEND_WAIT_ALL_READS =>
                        {
                            Some(0)
                        }
                        Path::HeapSetting { result, .. }
                            if restored && prefix_reads == 1 && pc == self.terminal_bound() =>
                        {
                            Some(result)
                        }
                        Path::SwitchCallback { result, .. }
                            if restored && read_callback && pc == self.terminal_bound() =>
                        {
                            Some(result)
                        }
                        Path::ResumeWaiting { .. }
                            if restored
                                && checked_priority
                                && prefix_reads == RESUME_WAIT_ALL_READS =>
                        {
                            Some(1)
                        }
                        Path::JoinReap { reads, .. } if restored && prefix_reads == reads => {
                            Some(1)
                        }
                        Path::PriorityReady { .. } => Some(0),
                        Path::PriorityWaiting { owner, .. }
                            if prefix_reads == 1 && waiting_loads.next().is_none() =>
                        {
                            Some(owner)
                        }
                        Path::MutexInit { .. } if initialized_queue => None,
                        Path::Mutex { result, .. } if pending_thread.is_none() && restored => {
                            result
                        }
                        _ => return None,
                    };
                    if !pending.is_empty()
                        || expected.is_some_and(|expected| cpu.gpr[3] != expected)
                        || cpu.gpr[1..3] != initial_gpr[1..3]
                        || cpu.gpr[13..] != initial_gpr[13..]
                        || cpu.msr != initial_msr
                        || cpu.lr != initial_lr
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return (cpu.cycles < end).then_some(stores);
                }
                _ => return None,
            }
            cpu.step(mem).ok()?;
        }
        None
    }

    /// Checks initialization through the original BL to OSInitContext.
    fn verify_create(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        context_args: [u32; 3],
    ) -> Option<Vec<Store>> {
        let (msr, sda) = (cpu.msr, cpu.gpr[13]);
        let mut pending = self.stores.iter().copied();
        let mut stores = Vec::new();
        while self.code.contains(&cpu.pc) && cpu.cycles.checked_add(1)? < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                _ if plain(instruction) || arithmetic(instruction) => {}
                18 if instruction & 3 == 1 => {
                    cpu.step(mem).ok()?;
                    return (cpu.pc == INIT_CONTEXT
                        && cpu.gpr[1] == self.stack.start
                        && cpu.gpr[3..6] == context_args
                        && cpu.gpr[13] == sda
                        && cpu.msr == msr
                        && pending.next().is_none())
                    .then_some(stores);
                }
                32 => {
                    let address = effective_address(cpu, instruction);
                    if !self.stack.contains(&address) || address.checked_add(4)? > self.stack.end {
                        return None;
                    }
                    ram_store(cpu, mem, instruction)?;
                }
                36 | 37 | 44 | 31 => {
                    let store = ram_store(cpu, mem, instruction)??;
                    let address = store.address();
                    if opcode == 37 && (pc != self.code.start || address != self.stack.start) {
                        return None;
                    }
                    let in_frame = self.stack.contains(&address)
                        && address.checked_add(store.width())? <= self.stack.end;
                    if !in_frame && pending.next() != Some(store) {
                        return None;
                    }
                    stores.push(store);
                }
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                return None;
            }
        }
        None
    }

    /// Checks the cancellation prefix up to the next original guest mutation.
    fn verify_cancel(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        observed: &impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        let Path::Cancel {
            thread,
            transition,
            active_reads,
        } = self.path
        else {
            return None;
        };
        let (msr, sda) = (cpu.msr, cpu.gpr[13]);
        let ready_removal = match transition {
            CancelTransition::Ready(count) => count,
            _ => 0,
        };
        let owner_priority = match transition {
            CancelTransition::Waiting { owner_priority, .. } => owner_priority,
            _ => None,
        };
        let reprioritize = owner_priority.filter(|owner| owner.previous != owner.priority);
        let clear_call = 2 + usize::from(ready_removal != 0 || owner_priority.is_some());
        let cleanup_call = clear_call + 1;
        let mut reads = vec![(2, 40, thread + STATE, 0)];
        let (prefix_stores, reads_before_store) = match transition {
            CancelTransition::Waiting { suspended, .. } => {
                for offset in [QUEUE, NEXT, PREV] {
                    reads.push((2, 32, thread + offset, 0));
                }
                let reads_before_store = reads.len();
                reads.push((2, 32, thread + SUSPEND, CANCEL_WAIT_UNLINK_STORES));
                if !suspended {
                    reads.push((2, 32, thread + WAIT_MUTEX, CANCEL_WAIT_UNLINK_STORES));
                }
                (CANCEL_WAIT_UNLINK_STORES, reads_before_store)
            }
            CancelTransition::Running => (1, reads.len()),
            CancelTransition::Suspended | CancelTransition::Ready(_) => {
                reads.push((2, 32, thread + SUSPEND, 0));
                (0, 0)
            }
        };
        let mut reads_before_priority = 0;
        if let Some(owner) = owner_priority {
            reads.extend([
                (2, 32, owner.mutex + MUTEX_OWNER, prefix_stores),
                (2, 32, owner.thread + SUSPEND, prefix_stores),
            ]);
            reads_before_priority = reads.len();
            reads.push((3, 32, owner.thread + PRIORITY, prefix_stores));
        }
        let clear_reads = reads.len();
        reads.push((cleanup_call, 40, thread + ATTR, prefix_stores));
        if active_reads != 0 {
            for offset in [ACTIVE_NEXT, ACTIVE_PREV] {
                reads.push((cleanup_call, 32, thread + offset, prefix_stores));
            }
            let mut writes = prefix_stores;
            if active_reads & ACTIVE_TAIL_READ != 0 {
                writes += 1; // successor backlink
                reads.push((cleanup_call, 32, ACTIVE_TAIL, writes));
            }
            if active_reads & ACTIVE_HEAD_READ != 0 {
                writes += 2; // tail and predecessor forward link
                reads.push((cleanup_call, 32, ACTIVE_HEAD, writes));
            }
        }
        let tail_stores = &self.stores[ready_removal + prefix_stores..];
        let mut read_count = 0;
        let mut calls = 0;
        let mut prefix_written = 0;
        let mut tail_written = 0;
        let mut rejoined_cleanup = false;
        let mut stores = Vec::new();
        while self.code.contains(&cpu.pc) && cpu.cycles.checked_add(1)? < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                _ if plain(instruction) || arithmetic(instruction) => {}
                18 if instruction & 3 == 1 && cpu.gpr[1] == self.stack.start => {
                    cpu.step(mem).ok()?;
                    let argument = match calls {
                        2 => owner_priority.map_or(thread, |owner| owner.thread),
                        3 => reprioritize.map_or(thread, |owner| owner.thread),
                        _ => thread,
                    };
                    if calls > 0 && (cpu.msr != msr & !MSR_EE || cpu.gpr[3] != argument) {
                        return None;
                    }
                    match calls {
                        0 if cpu.pc == DISABLE_INTERRUPTS => {
                            run_interrupt(
                                InterruptMask::Disable,
                                cpu,
                                mem,
                                end,
                                &self.protected,
                                observed,
                            )?;
                            if cpu.msr != msr & !MSR_EE
                                || cpu.gpr[3] != u32::from(msr & MSR_EE != 0)
                            {
                                return None;
                            }
                        }
                        1 if cpu.gpr[13] == sda => {
                            let (alarm_stores, handed_off) =
                                verify_nested_internal_cancel(cpu, mem, end, observed)?;
                            stores.extend(
                                alarm_stores
                                    .into_iter()
                                    .map(|(address, value)| Store::Word(address, value)),
                            );
                            if handed_off {
                                return (cpu.gpr[13] == sda).then_some(stores);
                            }
                        }
                        2 if cpu.pc == EFFECTIVE_PRIORITY
                            && read_count == reads_before_priority
                            && prefix_written == prefix_stores
                            && cpu.gpr[13] == sda =>
                        {
                            let owner = owner_priority?;
                            verify_priority(
                                cpu,
                                mem,
                                end,
                                &self.protected,
                                observed,
                                (
                                    owner.thread,
                                    owner.priority,
                                    PriorityLoads::Exact(&self.mutex_priority_reads),
                                ),
                            )?;
                        }
                        2 if ready_removal != 0
                            && read_count == clear_reads
                            && cpu.pc == UNSET_RUN =>
                        {
                            let planned = &self.stores[..ready_removal];
                            let checked =
                                self.verify_unset_run(cpu, mem, end, observed, planned)?;
                            if checked.as_slice() != planned {
                                return None;
                            }
                            stores.extend(checked);
                        }
                        3 if reprioritize.is_some() => {
                            let owner = reprioritize?;
                            if cpu.pc != SET_EFFECTIVE_PRIORITY
                                || cpu.lr != pc + 4
                                || cpu.gpr[4] != owner.priority
                                || cpu.gpr[13] != sda
                                || read_count != clear_reads
                                || prefix_written != prefix_stores
                                || word(mem, owner.thread + PRIORITY)? != owner.previous
                            {
                                return None;
                            }
                            return (cpu.cycles < end).then_some(stores);
                        }
                        call if call == clear_call
                            && read_count == clear_reads
                            && prefix_written == prefix_stores =>
                        {
                            verify_exit_context(
                                cpu,
                                mem,
                                end,
                                thread,
                                &self.protected,
                                observed,
                                &mut stores,
                            )?
                        }
                        call if call == cleanup_call
                            && cpu.pc == UNLOCK_ALL_MUTEXES
                            && tail_written == tail_stores.len()
                            && read_count == reads.len()
                            && cpu.gpr[13] == sda =>
                        {
                            return Some(stores);
                        }
                        _ => return None,
                    }
                    if cpu.pc != pc + 4 {
                        return None;
                    }
                    calls += 1;
                    continue;
                }
                32 | 40 => {
                    ram_store(cpu, mem, instruction)?;
                    let address = effective_address(cpu, instruction);
                    let bytes = if opcode == 32 { 4 } else { 2 };
                    if !self.stack.contains(&address)
                        || address.checked_add(bytes)? > self.stack.end
                    {
                        let writes = prefix_written + tail_written;
                        if reads.get(read_count) != Some(&(calls, opcode, address, writes)) {
                            return None;
                        }
                        read_count += 1;
                    }
                }
                36 | 37 | 44 => {
                    let store = ram_store(cpu, mem, instruction)??;
                    let address = store.address();
                    if opcode == 37 && (pc != self.code.start || address != self.stack.start) {
                        return None;
                    }
                    let in_frame = self.stack.contains(&address)
                        && address.checked_add(store.width())? <= self.stack.end;
                    if !in_frame {
                        if calls == 2
                            && read_count == reads_before_store
                            && prefix_written < prefix_stores
                            && self.stores.get(prefix_written) == Some(&store)
                        {
                            prefix_written += 1;
                        } else if calls == cleanup_call
                            && tail_stores.get(tail_written) == Some(&store)
                            && reads.get(read_count).is_none_or(|&(_, _, _, writes)| {
                                writes > prefix_written + tail_written
                            })
                        {
                            tail_written += 1;
                        } else {
                            return None;
                        }
                    }
                    stores.push(store);
                }
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                // The detached arm can branch back to the shared cleanup
                // after all unlink stores and the DEAD state have retired.
                if rejoined_cleanup
                    || active_reads == 0
                    || tail_written != tail_stores.len()
                    || cpu.pc == pc
                    || opcode != 18
                    || instruction & 3 != 0
                {
                    return None;
                }
                rejoined_cleanup = true;
            }
        }
        None
    }

    /// Retire the checked enqueue and its real call to save the incumbent.
    /// The guest owns the save and every subsequent scheduling decision.
    fn verify_select_forced(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        thread: u32,
        reads: [(u32, u32); 7],
        observed: &impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        // Each publication waits for the loads that select its destination/value.
        let required_reads = [3, 4, 5, 5, 5, 5, 6, 6];
        let (msr, sda) = (cpu.msr, cpu.gpr[13]);
        let mut context_checked = false;
        let (mut read_count, mut published) = (0, 0);
        let mut stores = Vec::new();
        while self.code.contains(&cpu.pc) && cpu.cycles.checked_add(1)? < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                _ if plain(instruction) || arithmetic(instruction) => {}
                18 if instruction & 3 == 1 && cpu.gpr[1] == self.stack.start => {
                    cpu.step(mem).ok()?;
                    match cpu.pc {
                        CURRENT_CONTEXT_GETTER if !context_checked && read_count == 1 => {
                            const CYCLES: u64 = CurrentGuestRecord::MAX_CYCLES;
                            const BLR: u32 = CURRENT_CONTEXT_GETTER + 8;
                            if observed(CURRENT_CONTEXT_GETTER, BLR)
                                || CurrentGuestRecord::Context.read(mem, cpu.pc)? != thread
                                || cpu.cycles.checked_add(CYCLES)? >= end
                                || !crate::run_through(cpu, mem, BLR, CYCLES)
                                || cpu.pc != pc + 4
                                || cpu.gpr[3] != thread
                            {
                                return None;
                            }
                            context_checked = true;
                        }
                        SAVE_CONTEXT if context_checked && cpu.gpr[3] == thread => {
                            return (read_count == reads.len()
                                && published == self.stores.len()
                                && cpu.msr == msr
                                && cpu.gpr[13] == sda)
                                .then_some(stores);
                        }
                        _ => return None,
                    }
                    continue;
                }
                32 | 40 | 42 => {
                    ram_store(cpu, mem, instruction)?;
                    let address = effective_address(cpu, instruction);
                    let width = if opcode == 32 { 4 } else { 2 };
                    if !self.stack.contains(&address)
                        || address.checked_add(width)? > self.stack.end
                    {
                        if (read_count != 0 && !context_checked)
                            || reads.get(read_count) != Some(&(opcode, address))
                            || (read_count == reads.len() - 1 && published != self.stores.len())
                        {
                            return None;
                        }
                        read_count += 1;
                    }
                }
                36 | 37 | 44 | 31 => {
                    let store = ram_store(cpu, mem, instruction)??;
                    let address = store.address();
                    if opcode == 37 && (pc != self.code.start || address != self.stack.start) {
                        return None;
                    }
                    if !self.stack.contains(&address)
                        || address.checked_add(store.width())? > self.stack.end
                    {
                        if self.stores.get(published) != Some(&store)
                            || read_count < *required_reads.get(published)?
                        {
                            return None;
                        }
                        published += 1;
                    }
                    stores.push(store);
                }
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                return None;
            }
        }
        None
    }

    fn verify_unset_run(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        observed: &impl Fn(u32, u32) -> bool,
        planned: &[Store],
    ) -> Option<Vec<Store>> {
        let code = UNSET_RUN..UNSET_RUN + UNSET_BYTES;
        let (lr, msr, gpr) = (cpu.lr, cpu.msr, cpu.gpr);
        let mut pending = planned.to_vec();
        let mut stores = Vec::with_capacity(planned.len());
        unseen_leaf(mem, code.start, code.end - 4, &self.protected, observed)?;
        while code.contains(&cpu.pc) && cpu.cycles.checked_add(1)? < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            match instruction >> 26 {
                32 | 36 | 40 | 42 => {
                    if let Some(store) = ram_store(cpu, mem, instruction)? {
                        let index = pending
                            .iter()
                            .position(|expected| expected.address() == store.address())?;
                        if pending.remove(index) != store {
                            return None;
                        }
                        stores.push(store);
                    }
                }
                _ if plain(instruction) || arithmetic(instruction) => {}
                19 if instruction == BLR => {
                    if !pending.is_empty()
                        || cpu.gpr[1..3] != gpr[1..3]
                        || cpu.gpr[13..] != gpr[13..]
                        || cpu.lr != lr
                        || cpu.msr != msr
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return Some(stores);
                }
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                return None;
            }
        }
        None
    }
}

fn condition_signal_branch(entry: u32) -> u32 {
    // The E1 condition signal aliases OSWakeupThread without setting LR.
    0x4800_0000 | (WAKE_THREAD.wrapping_sub(entry) & 0x03ff_fffc)
}

// Validates a supported RAM access and returns its write, if any.
pub(super) fn ram_store(cpu: &Cpu, mem: &Mem, instruction: u32) -> Option<Option<Store>> {
    let opcode = instruction >> 26;
    let address = if opcode == 31 {
        let base = ((instruction >> 16) & 31) as usize;
        let index = ((instruction >> 11) & 31) as usize;
        (if base == 0 { 0 } else { cpu.gpr[base] }).wrapping_add(cpu.gpr[index])
    } else {
        effective_address(cpu, instruction)
    };
    let width = if opcode >= 40 { 2 } else { 4 };
    if address & (width - 1) != 0 || mem.ram(address, width as usize).is_none() {
        return None;
    }
    let value = cpu.gpr[(instruction >> 21) as usize & 31];
    Some(match opcode {
        31 if instruction & 0x7ff == 151 * 2 => Some(Store::Word(address, value)),
        36 | 37 => Some(Store::Word(address, value)),
        44 => Some(Store::Half(address, value as u16)),
        _ => None,
    })
}

fn active_read_bit(thread: u32, address: u32) -> Option<u8> {
    Some(match address {
        ACTIVE_HEAD => ACTIVE_HEAD_READ,
        ACTIVE_TAIL => ACTIVE_TAIL_READ,
        _ if address == thread + ACTIVE_NEXT => ACTIVE_NEXT_READ,
        _ if address == thread + ACTIVE_PREV => ACTIVE_PREV_READ,
        _ => return None,
    })
}

/// Validates active-list membership and plans the ordered stores that free the thread.
fn active_reap_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    reserved_tcbs: &[(u32, u32)],
) -> Option<(u8, Vec<Store>)> {
    reserve_span(mem, protected, ACTIVE_HEAD, 8)?;
    let (head, tail) = (word(mem, ACTIVE_HEAD)?, word(mem, ACTIVE_TAIL)?);
    let (mut current, mut previous) = (head, 0);
    let mut neighbors = None;
    for _ in 0..128 {
        if current == 0 {
            break;
        }
        if current != thread {
            // A TCB may already be part of the verified run/wait queue.
            // Reuse its protected bytes only for the same raw pointer.
            let covered = reserved_tcbs
                .iter()
                .find_map(|&(address, size)| (address == current).then_some(size))
                .unwrap_or(0);
            if covered < THREAD_BYTES {
                if covered != 0 {
                    mem.ram(current, THREAD_BYTES as usize)?;
                }
                reserve_span(
                    mem,
                    protected,
                    current.checked_add(covered)?,
                    THREAD_BYTES - covered,
                )?;
                if !matches!(
                    thread_state(mem, current)?,
                    READY | RUNNING | WAITING | MORIBUND
                ) {
                    return None;
                }
            }
        }
        let next = word(mem, current + ACTIVE_NEXT)?;
        if word(mem, current + ACTIVE_PREV)? != previous {
            return None;
        }
        if current == thread && neighbors.replace((previous, next)).is_some() {
            return None;
        }
        (previous, current) = (current, next);
    }
    if current != 0 || previous != tail {
        return None;
    }
    let (previous, next) = neighbors?;
    let mut reads = ACTIVE_LINK_READS;
    let mut stores = Vec::with_capacity(5);
    if next != 0 {
        stores.push(Store::Word(next + ACTIVE_PREV, previous));
        reads |= ACTIVE_TAIL_READ;
    }
    stores.push(Store::Word(
        ACTIVE_TAIL,
        if next == 0 { previous } else { tail },
    ));
    if previous != 0 {
        stores.push(Store::Word(previous + ACTIVE_NEXT, next));
        reads |= ACTIVE_HEAD_READ;
    }
    stores.push(Store::Word(
        ACTIVE_HEAD,
        if previous == 0 { next } else { head },
    ));
    stores.push(Store::Half(thread + STATE, 0));
    Some((reads, stores))
}

fn verify_exit_context(
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    thread: u32,
    protected: &[Range<usize>],
    observed: &impl Fn(u32, u32) -> bool,
    stores: &mut Vec<Store>,
) -> Option<()> {
    if cpu.pc != CLEAR_CONTEXT || cpu.gpr[3] != thread {
        return None;
    }
    let (flags, owner) = context_clear_inputs(mem, CLEAR_CONTEXT, thread)?;
    let last = CLEAR_CONTEXT + (CONTEXT_CLEAR_MAX_CYCLES as u32 - 1) * 4;
    unseen_leaf(mem, CLEAR_CONTEXT, last, protected, observed)?;
    let (terminal, cycles) = if owner {
        (last, CONTEXT_CLEAR_MAX_CYCLES)
    } else if word(mem, CLEAR_CONTEXT + 24)? == 0x4c82_0020 {
        (CLEAR_CONTEXT + 24, CONTEXT_CLEAR_MAX_CYCLES - 2)
    } else {
        (last, CONTEXT_CLEAR_MAX_CYCLES - 1)
    };
    if cpu.cycles.checked_add(cycles)? >= end || !crate::run_through(cpu, mem, terminal, cycles) {
        return None;
    }
    stores.extend([Store::Half(flags, 0), Store::Half(flags + 2, 0)]);
    if owner {
        stores.push(Store::Word(FPU_OWNER, 0));
    }
    Some(())
}

enum PriorityLoads<'a> {
    AnyOrder(&'a [u32]),
    Exact(&'a [u32]),
}

fn verify_priority(
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    protected: &[Range<usize>],
    observed: &impl Fn(u32, u32) -> bool,
    input: (u32, u32, PriorityLoads<'_>),
) -> Option<()> {
    let (thread, priority, loads) = input;
    let code = EFFECTIVE_PRIORITY..EFFECTIVE_PRIORITY + PRIORITY_BYTES;
    let (lr, msr, gpr) = (cpu.lr, cpu.msr, cpu.gpr);
    let mut base_read = false;
    let mut owned_read = false;
    let mut read_count = 0;
    unseen_leaf(mem, code.start, code.end - 4, protected, observed)?;
    while code.contains(&cpu.pc) && cpu.cycles.checked_add(1)? < end {
        let pc = cpu.pc;
        let instruction = word(mem, pc)?;
        match instruction >> 26 {
            32 => {
                let address = effective_address(cpu, instruction);
                if let PriorityLoads::Exact(reads) = loads {
                    if reads.get(read_count) != Some(&address) {
                        return None;
                    }
                    read_count += 1;
                }
                if address == thread + BASE_PRIORITY {
                    base_read = true;
                } else if address == thread + OWNED_HEAD {
                    owned_read = true;
                } else if matches!(loads, PriorityLoads::AnyOrder(reads) if !reads.contains(&address))
                {
                    return None;
                }
            }
            _ if plain(instruction) || arithmetic(instruction) => {}
            19 if instruction == BLR => {
                if !base_read
                    || !owned_read
                    || matches!(loads, PriorityLoads::Exact(reads) if read_count != reads.len())
                    || cpu.gpr[3] != priority
                    || cpu.gpr[1..3] != gpr[1..3]
                    || cpu.gpr[13..] != gpr[13..]
                    || cpu.lr != lr
                    || cpu.msr != msr
                {
                    return None;
                }
                return cpu.step(mem).ok();
            }
            _ => return None,
        }
        cpu.step(mem).ok()?;
        if cpu.pc <= pc && matches!(loads, PriorityLoads::AnyOrder([])) {
            return None;
        }
    }
    None
}

pub(super) fn effective_address(cpu: &Cpu, instruction: u32) -> u32 {
    let base = (instruction >> 16) as usize & 31;
    (if base == 0 { 0 } else { cpu.gpr[base] }).wrapping_add_signed(instruction as i16 as i32)
}

fn sleep_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    queue: u32,
    hint: u32,
) -> Option<(Path, Vec<Store>)> {
    reserve_span(mem, protected, CURRENT_THREAD, 4)?;
    let thread = word(mem, CURRENT_THREAD)?;
    if thread == 0 {
        return None;
    }
    reserve_span(mem, protected, thread, THREAD_BYTES)?;
    reserve_span(mem, protected, queue, 8)?;
    let priority = word(mem, thread + PRIORITY)?;
    if thread_state(mem, thread)? != RUNNING
        || word(mem, thread + SUSPEND)? != 0
        || word(mem, thread + QUEUE)? != 0
        || priority >= 32
    {
        return None;
    }
    let waiting = queue_nodes(mem, protected, queue, QueueKind::OrderedWait)?;
    let index = waiting
        .iter()
        .position(|node| node.priority > priority)
        .unwrap_or(waiting.len());
    let next = waiting.get(index).map_or(0, |node| node.address);
    let previous = index.checked_sub(1).map_or(0, |i| waiting[i].address);
    let previous_link = if previous == 0 {
        queue
    } else {
        previous + NEXT
    };
    let next_link = if next == 0 { queue + 4 } else { next + PREV };
    Some((
        Path::Sleep { thread },
        vec![
            Store::Half(thread + STATE, WAITING),
            Store::Word(thread + QUEUE, queue),
            Store::Word(thread + NEXT, next),
            Store::Word(thread + PREV, previous),
            Store::Word(previous_link, thread),
            Store::Word(next_link, thread),
            Store::Word(hint, 1),
        ],
    ))
}

fn wake_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    queue: u32,
    hint: u32,
) -> Option<Vec<Store>> {
    reserve_span(mem, protected, queue, 8)?;
    let waiting = queue_nodes(mem, protected, queue, QueueKind::Waiting)?;
    if !waiting.iter().any(|node| !node.suspended) {
        return None;
    }
    let mut bits = word(mem, hint + 4)?;
    let mut tails = [None; 32];
    let mut stores = Vec::new();
    for (index, node) in waiting.iter().enumerate() {
        let thread = node.address;
        let successor = waiting.get(index + 1).map_or(0, |next| next.address);
        stores.extend([
            Store::Word(
                if successor == 0 {
                    queue + 4
                } else {
                    successor + PREV
                },
                0,
            ),
            Store::Word(queue, successor),
            Store::Half(thread + STATE, READY),
        ]);
        if !node.suspended {
            let priority = node.priority;
            let tail = match tails[priority as usize] {
                Some(tail) => tail,
                None => ready_tail(mem, protected, priority, bits)?,
            };
            bits |= 1 << (31 - priority);
            append_ready(&mut stores, thread, priority, tail, hint, bits);
            tails[priority as usize] = Some(thread);
        }
    }
    Some(stores)
}

/// Plans the ownership mutation up to the original wakeup call.
/// Plans the first mutex release in the masked thread-exit cleanup.
fn unlock_owned_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    owner: u32,
) -> Option<(Path, Vec<Store>)> {
    reserve_span(mem, protected, owner, THREAD_BYTES)?;
    reserve_span(mem, protected, WAKE_THREAD, 4)?;
    if !matches!(thread_state(mem, owner)?, 0 | MORIBUND) {
        return None;
    }
    let queue = word(mem, owner + OWNED_HEAD)?;
    if queue == 0 {
        return None;
    }
    let next = word(mem, queue.checked_add(MUTEX_NEXT)?)?;
    let mut node = queue;
    let mut previous = 0;
    for _ in 0..64 {
        if node == 0 {
            break;
        }
        reserve_span(mem, protected, node, MUTEX_BYTES)?;
        if !same_mutex(mem, word(mem, node + MUTEX_PREV)?, previous)
            || word(mem, node + MUTEX_OWNER)? != owner
            || !(1..=i32::MAX as u32).contains(&word(mem, node + MUTEX_COUNT)?)
        {
            return None;
        }
        previous = node;
        node = word(mem, node + MUTEX_NEXT)?;
    }
    if node != 0 || !same_mutex(mem, previous, word(mem, owner + OWNED_TAIL)?) {
        return None;
    }

    let head_waiter = word(mem, queue)?;
    let attached_queue = if head_waiter == 0 {
        queue
    } else {
        let attached_queue = word(mem, head_waiter.checked_add(QUEUE)?)?;
        if !same_mutex(mem, attached_queue, queue) {
            return None;
        }
        attached_queue
    };
    queue_nodes(mem, protected, attached_queue, QueueKind::MutexWait)?;

    let clear_link = if next == 0 {
        owner + OWNED_TAIL
    } else {
        next + MUTEX_PREV
    };
    Some((
        Path::UnlockOwned { owner, queue },
        vec![
            Store::Word(clear_link, 0),
            Store::Word(owner + OWNED_HEAD, next),
            Store::Word(queue + MUTEX_COUNT, 0),
            Store::Word(queue + MUTEX_OWNER, 0),
        ],
    ))
}

/// OSTryLockMutex always returns to the caller, including on a busy mutex.
/// The accounted validator also verifies the other owner's list in that case.
pub(super) fn direct_try_lock_stores(
    mem: &Mem,
    cpu: &Cpu,
    protected: &mut Vec<Range<usize>>,
) -> Option<(Vec<Store>, u64, u32)> {
    let mutex = cpu.gpr[3];
    if mutex == 0 {
        return None;
    }
    let (path, stores) = mutex_stores(
        mem,
        protected,
        mutex,
        ThreadOperation::MutexTryLock,
        &mut Vec::new(),
    )?;
    let Path::Mutex {
        current,
        result: Some(result),
    } = path
    else {
        return None;
    };
    let cycles = if result == 0 {
        41
    } else if word(mem, mutex + MUTEX_OWNER)? == current {
        45
    } else {
        52 + u64::from(word(mem, current + OWNED_TAIL)? == 0)
    };
    Some((stores, cycles, result))
}

/// The direct path must never block, inherit priority, or enter the scheduler.
/// Reuse the accounted list walk and its mirror-aware overlap checks.
pub(super) fn direct_mutex_stores(
    mem: &Mem,
    cpu: &Cpu,
    protected: &mut Vec<Range<usize>>,
    lock: bool,
) -> Option<(Vec<Store>, u64, bool)> {
    let mutex = cpu.gpr[3];
    let thread = word(mem, CURRENT_THREAD)?;
    mem.ram(thread, THREAD_BYTES as usize)?;
    mem.ram(mutex, MUTEX_BYTES as usize)?;
    let owner = word(mem, mutex + MUTEX_OWNER)?;
    let base = word(mem, thread + BASE_PRIORITY)?;
    if thread == 0
        || mutex == 0
        || (owner != 0 && owner != thread)
        || base >= 32
        || word(mem, thread + PRIORITY)? != base
        || word(mem, mutex)? != 0
        || word(mem, mutex + 4)? != 0
    {
        return None;
    }
    let operation = if lock {
        ThreadOperation::MutexLock
    } else {
        ThreadOperation::MutexUnlock
    };
    let (path, stores) = mutex_stores(mem, protected, mutex, operation, &mut Vec::new())?;
    // Counts include Disable, GetCurrentThread, Restore and the final BLR.
    let (cycles, wake) = match path {
        Path::Mutex { .. } if !lock => (42, false),
        Path::Mutex { .. } if owner == thread => (47, false),
        Path::Mutex { .. } => (54 + u64::from(word(mem, thread + OWNED_TAIL)? == 0), false),
        Path::MutexRelease { priority: None, .. } => {
            let hint = cpu.gpr[13].checked_sub(HINT_FROM_R13)?;
            reserve_span(mem, protected, hint, 4)?;
            if word(mem, hint)? != 0 {
                return None;
            }
            // Unlinking each end takes one extra branch. OSWakeupThread
            // visits an empty queue and skips SelectThread.
            let cycles = 97
                + u64::from(word(mem, mutex + MUTEX_NEXT)? == 0)
                + u64::from(word(mem, mutex + MUTEX_PREV)? == 0);
            (cycles, true)
        }
        _ => return None,
    };
    Some((stores, cycles, wake))
}

fn mutex_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    mutex: u32,
    operation: ThreadOperation,
    priority_reads: &mut Vec<u32>,
) -> Option<(Path, Vec<Store>)> {
    reserve_span(mem, protected, CURRENT_THREAD, 4)?;
    let thread = word(mem, CURRENT_THREAD)?;
    if thread == 0 {
        return None;
    }
    reserve_span(mem, protected, thread, THREAD_BYTES)?;
    mem.ram(mutex, MUTEX_BYTES as usize)?;
    if mutex & 3 != 0 || thread_state(mem, thread)? != RUNNING {
        return None;
    }

    let owner = word(mem, mutex + MUTEX_OWNER)?;
    let count = word(mem, mutex + MUTEX_COUNT)?;
    let try_lock = matches!(operation, ThreadOperation::MutexTryLock);
    let lock = !matches!(
        operation,
        ThreadOperation::MutexUnlock | ThreadOperation::ConditionWaitRelease
    );
    let contended =
        matches!(operation, ThreadOperation::MutexLock) && owner != 0 && owner != thread;
    let busy = (try_lock || contended) && owner != 0 && owner != thread;
    let list_owner = if busy {
        reserve_span(mem, protected, owner, THREAD_BYTES)?;
        let state = thread_state(mem, owner)?;
        if !matches!(state, READY | WAITING) || (contended && state != READY) {
            return None;
        }
        owner
    } else {
        thread
    };
    let condition_wait = matches!(operation, ThreadOperation::ConditionWaitRelease);
    let new_count = match (lock, owner, count) {
        (true, 0, 0) => 1,
        (true, _, count) if busy && (1..=i32::MAX as u32).contains(&count) => count,
        (true, owner, count) if owner == thread && (1..i32::MAX as u32).contains(&count) => {
            count + 1
        }
        (false, owner, count) if owner == thread && (1..=i32::MAX as u32).contains(&count) => {
            if condition_wait {
                0
            } else {
                count - 1
            }
        }
        _ => return None,
    };

    let final_release = !lock && new_count == 0;
    let (wait_head, wait_tail) = (word(mem, mutex)?, word(mem, mutex + 4)?);
    if wait_head != 0 || wait_tail != 0 {
        if !(final_release || (try_lock && owner != 0)) || wait_head == 0 || wait_tail == 0 {
            return None;
        }
        // Existing waiters may use another RAM mirror of the unlock argument.
        let queue = word(mem, wait_head.checked_add(QUEUE)?)?;
        if !same_mutex(mem, queue, mutex) {
            return None;
        }
        queue_nodes(mem, protected, queue, QueueKind::MutexWait)?;
    }
    let mut priority = if final_release {
        let base = word(mem, thread + BASE_PRIORITY)?;
        let effective = word(mem, thread + PRIORITY)?;
        if base >= 32 || effective > base {
            return None;
        }
        (effective < base).then_some(base)
    } else {
        None
    };
    let mut node = word(mem, list_owner + OWNED_HEAD)?;
    let tail = word(mem, list_owner + OWNED_TAIL)?;
    let mut previous = 0;
    let mut found = false;
    for _ in 0..64 {
        if node == 0 {
            break;
        }
        reserve_span(mem, protected, node, MUTEX_BYTES)?;
        if !same_mutex(mem, word(mem, node + MUTEX_PREV)?, previous)
            || word(mem, node + MUTEX_OWNER)? != list_owner
            || !(1..=i32::MAX as u32).contains(&word(mem, node + MUTEX_COUNT)?)
        {
            return None;
        }
        if same_mutex(mem, node, mutex) {
            found = true;
        } else if let Some(priority) = priority.as_mut() {
            inherit_mutex_head(mem, protected, node, priority, priority_reads)?;
        }
        previous = node;
        node = word(mem, node + MUTEX_NEXT)?;
    }
    if node != 0 || !same_mutex(mem, previous, tail) || found != (owner != 0) {
        return None;
    }

    if contended {
        let priority = word(mem, thread + PRIORITY)?;
        if priority >= 32
            || word(mem, owner + PRIORITY)? >= 32
            || word(mem, owner + SUSPEND)? != 0
            || word(mem, thread + SUSPEND)? != 0
            || word(mem, thread + QUEUE)? != 0
            || word(mem, thread + WAIT_MUTEX)? != 0
        {
            return None;
        }
        reserve_span(mem, protected, PROMOTE_THREAD, 4)?;
        return Some((
            Path::MutexBlock {
                current: thread,
                mutex,
                owner,
                priority,
            },
            vec![Store::Word(thread + WAIT_MUTEX, mutex)],
        ));
    }
    if busy {
        return Some((
            Path::Mutex {
                current: thread,
                result: Some(0),
            },
            Vec::new(),
        ));
    }
    let mut stores = vec![Store::Word(mutex + MUTEX_COUNT, new_count)];
    if final_release {
        let prev = word(mem, mutex + MUTEX_PREV)?;
        let next = word(mem, mutex + MUTEX_NEXT)?;
        stores.extend([
            Store::Word(
                if next == 0 {
                    thread + OWNED_TAIL
                } else {
                    next + MUTEX_PREV
                },
                prev,
            ),
            Store::Word(
                if prev == 0 {
                    thread + OWNED_HEAD
                } else {
                    prev + MUTEX_NEXT
                },
                next,
            ),
            Store::Word(mutex + MUTEX_OWNER, 0),
        ]);
        if let Some(priority) = priority {
            stores.push(Store::Word(thread + PRIORITY, priority));
        }
        return Some((
            Path::MutexRelease {
                owner: thread,
                queue: mutex,
                priority,
                condition_wait,
            },
            stores,
        ));
    }
    if owner == 0 {
        reserve_span(mem, protected, mutex, MUTEX_BYTES)?;
        stores.extend([
            Store::Word(mutex + MUTEX_OWNER, thread),
            Store::Word(
                if tail == 0 {
                    thread + OWNED_HEAD
                } else {
                    tail + MUTEX_NEXT
                },
                mutex,
            ),
            Store::Word(mutex + MUTEX_PREV, tail),
            Store::Word(mutex + MUTEX_NEXT, 0),
            Store::Word(thread + OWNED_TAIL, mutex),
        ]);
    }
    Some((
        Path::Mutex {
            current: thread,
            result: try_lock.then_some(1),
        },
        stores,
    ))
}

fn same_mutex(mem: &Mem, first: u32, second: u32) -> bool {
    first == second
        || (first != 0
            && second != 0
            && (first | second) & 3 == 0
            && mem
                .ram(first, MUTEX_BYTES as usize)
                .zip(mem.ram(second, MUTEX_BYTES as usize))
                .is_some_and(|(first, second)| first.as_ptr() == second.as_ptr()))
}

fn inherit_mutex_head(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    mutex: u32,
    priority: &mut u32,
    reads: &mut Vec<u32>,
) -> Option<()> {
    reads.push(mutex);
    let (head, tail) = (word(mem, mutex)?, word(mem, mutex + 4)?);
    if head == 0 {
        reads.push(mutex + MUTEX_NEXT);
        return (tail == 0).then_some(());
    }
    reserve_span(mem, protected, head, THREAD_BYTES)?;
    let waiter_priority = word(mem, head + PRIORITY)?;
    if tail == 0
        || thread_state(mem, head)? != WAITING
        || word(mem, head + PREV)? != 0
        || !same_mutex(mem, word(mem, head + QUEUE)?, mutex)
        || waiter_priority > 32
    {
        return None;
    }
    reads.extend([head + PRIORITY, mutex + MUTEX_NEXT]);
    *priority = (*priority).min(waiter_priority);
    Some(())
}

fn suspend_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    sda: u32,
) -> Option<(Path, Vec<Store>)> {
    mem.ram(thread, THREAD_BYTES as usize)?;
    let previous = word(mem, thread + SUSPEND)?;
    if previous >= i32::MAX as u32 {
        return None;
    }

    let mut stores = vec![Store::Word(thread + SUSPEND, previous + 1)];
    let state = if previous == 0 {
        Some(thread_state(mem, thread)?)
    } else {
        None
    };
    if state == Some(WAITING) {
        let hint = sda.checked_sub(HINT_FROM_R13)?;
        return suspend_waiting_stores(mem, protected, thread, hint, stores);
    }
    if state == Some(READY) {
        let hint = sda.checked_sub(HINT_FROM_R13)?;
        reserve_span(mem, protected, RUN_QUEUES, 32 * 8)?;
        reserve_span(mem, protected, hint, 8)?;
        let (_, removal, _) = ready_removal_stores(mem, protected, thread, hint)?;
        // The verified calls use shadow RAM. Check aliasing against the
        // helper using these live spans before copying the machine.
        unseen_leaf(
            mem,
            UNSET_RUN,
            UNSET_RUN + UNSET_BYTES - 4,
            protected,
            &|_, _| false,
        )?;
        stores.extend(removal);
        return Some((Path::SuspendReady { thread, hint }, stores));
    }

    reserve_span(mem, protected, thread, THREAD_BYTES)?;
    let hint = if let Some(state) = state {
        let hint = sda.checked_sub(HINT_FROM_R13)?;
        reserve_span(mem, protected, hint, 4)?;
        reserve_span(mem, protected, CURRENT_THREAD, 4)?;
        let current = word(mem, CURRENT_THREAD)?;
        let record = |address| mem.ram(address, THREAD_BYTES as usize).map(<[u8]>::as_ptr);
        if current == 0
            || current & 3 != 0
            || record(current)? != record(thread)?
            || state != RUNNING
            || word(mem, thread + QUEUE)? != 0
        {
            return None;
        }
        stores.extend([Store::Word(hint, 1), Store::Half(thread + STATE, READY)]);
        Some(hint)
    } else {
        None
    };
    Some((
        Path::Suspend {
            thread,
            previous,
            hint,
        },
        stores,
    ))
}

fn suspend_waiting_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    hint: u32,
    mut stores: Vec<Store>,
) -> Option<(Path, Vec<Store>)> {
    let queue = word(mem, thread + QUEUE)?;
    if queue == 0 || word(mem, thread + OWNED_HEAD)? != 0 || word(mem, thread + OWNED_TAIL)? != 0 {
        return None;
    }
    reserve_span(mem, protected, hint, 8)?;
    reserve_span(mem, protected, CURRENT_THREAD, 4)?;
    reserve_span(mem, protected, RUN_QUEUES, 32 * 8)?;
    reserve_span(mem, protected, queue, 8)?;
    let waiting = queue_nodes(mem, protected, queue, QueueKind::NonMutexWait)?;
    let index = waiting.iter().position(|node| node.address == thread)?;
    let previous = index.checked_sub(1).map_or(0, |i| waiting[i].address);
    let next = waiting.get(index + 1).map_or(0, |node| node.address);
    let tail = if next == 0 {
        previous
    } else {
        waiting.last()?.address
    };
    let link = |previous| {
        if previous == 0 {
            queue
        } else {
            previous + NEXT
        }
    };

    interrupt_leaves_disjoint(mem, protected)?;
    stores.extend([
        Store::Word(if next == 0 { queue + 4 } else { next + PREV }, previous),
        Store::Word(link(previous), next),
        Store::Word(thread + PRIORITY, 32),
        Store::Word(link(tail), thread),
        Store::Word(thread + PREV, tail),
        Store::Word(thread + NEXT, 0),
        Store::Word(queue + 4, thread),
    ]);
    Some((
        Path::SuspendWaiting {
            thread,
            queue,
            hint,
        },
        stores,
    ))
}

fn interrupt_leaves_disjoint(mem: &Mem, protected: &[Range<usize>]) -> Option<()> {
    // The exact E1 leaves are checked again against loaded PPC in the
    // shadow. Check physical overlap using the live spans.
    for (entry, last) in [(DISABLE_INTERRUPTS, 16), (RESTORE_INTERRUPTS, 32)] {
        unseen_leaf(mem, entry, entry + last, protected, &|_, _| false)?;
    }
    Some(())
}

fn resume_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    hint: u32,
) -> Option<(Path, Vec<Store>)> {
    let previous = word(mem, thread.checked_add(SUSPEND)?)?;
    let state = thread_state(mem, thread)?;
    if previous == 0 && matches!(state, READY | RUNNING | WAITING) {
        reserve_span(mem, protected, thread, THREAD_BYTES)?;
        interrupt_leaves_disjoint(mem, protected)?;
        let count = thread + SUSPEND;
        return Some((
            Path::ResumeClamp { thread },
            vec![Store::Word(count, u32::MAX), Store::Word(count, 0)],
        ));
    }
    if !matches!(state, READY | WAITING) || !(1..=i32::MAX as u32).contains(&previous) {
        return None;
    }
    if previous == 1 && state == WAITING {
        return resume_waiting_stores(mem, protected, thread, hint);
    }
    reserve_span(mem, protected, thread, OWNED_TAIL + 4)?;
    let mut stores = vec![Store::Word(thread + SUSPEND, previous - 1)];
    if previous > 1 {
        return Some((Path::MaskedCount { previous }, stores));
    }
    if state != READY
        || word(mem, thread + OWNED_HEAD)? != 0
        || word(mem, thread + OWNED_TAIL)? != 0
    {
        return None;
    }
    let priority = word(mem, thread + BASE_PRIORITY)?;
    if priority >= 32 {
        return None;
    }
    // A broadcast can leave a suspended ready thread's old wait-queue pointer.
    // Check that queue for reciprocity and physical disjointness from this TCB.
    let old_queue = word(mem, thread + QUEUE)?;
    if old_queue != 0 {
        reserve_span(mem, protected, old_queue, 8)?;
        queue_nodes(mem, protected, old_queue, QueueKind::Waiting)?;
    }
    let bits = word(mem, hint + 4)?;
    let tail = ready_tail(mem, protected, priority, bits)?;
    stores.push(Store::Word(thread + PRIORITY, priority));
    append_ready(
        &mut stores,
        thread,
        priority,
        tail,
        hint,
        bits | (1 << (31 - priority)),
    );
    Some((Path::ResumeReady { thread, priority }, stores))
}

fn resume_waiting_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    hint: u32,
) -> Option<(Path, Vec<Store>)> {
    let queue = word(mem, thread + QUEUE)?;
    if queue == 0 {
        return None;
    }
    reserve_span(mem, protected, queue, 8)?;
    let mut waiting = queue_nodes(mem, protected, queue, QueueKind::NonMutexWait)?;
    // OSSuspendThread parks a waiter at priority 32 at the tail. The
    // eligible target has no owned mutexes to recalculate or propagate.
    let target = waiting.pop()?;
    if target.address != thread
        || target.priority != 32
        || word(mem, thread + OWNED_HEAD)? != 0
        || word(mem, thread + OWNED_TAIL)? != 0
    {
        return None;
    }
    let priority = word(mem, thread + BASE_PRIORITY)?;
    if priority >= 32 {
        return None;
    }

    let old_previous = waiting.last().map_or(0, |node| node.address);
    let link = |previous| {
        if previous == 0 {
            queue
        } else {
            previous + NEXT
        }
    };
    let mut stores = vec![
        Store::Word(thread + SUSPEND, 0),
        Store::Word(queue + 4, old_previous),
        Store::Word(link(old_previous), 0),
        Store::Word(thread + PRIORITY, priority),
    ];
    let index = waiting.partition_point(|node| node.priority <= priority);
    stores.extend(insert_waiter_stores(queue, &waiting, index, thread));
    Some((
        Path::ResumeWaiting {
            thread,
            priority,
            hint,
        },
        stores,
    ))
}

fn insert_waiter_stores(
    queue: u32,
    waiting: &[ThreadNode],
    index: usize,
    thread: u32,
) -> [Store; 4] {
    let previous = index
        .checked_sub(1)
        .map_or(0, |index| waiting[index].address);
    let link = if previous == 0 {
        queue
    } else {
        previous + NEXT
    };
    if let Some(next) = waiting.get(index).map(|node| node.address) {
        [
            Store::Word(thread + NEXT, next),
            Store::Word(thread + PREV, previous),
            Store::Word(next + PREV, thread),
            Store::Word(link, thread),
        ]
    } else {
        [
            Store::Word(link, thread),
            Store::Word(thread + PREV, previous),
            Store::Word(thread + NEXT, 0),
            Store::Word(queue + 4, thread),
        ]
    }
}

fn waiting_priority_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    priority: u32,
    reads: &mut Vec<u32>,
) -> Option<(Path, Vec<Store>)> {
    let queue = word(mem, thread + QUEUE)?;
    let mutex = word(mem, thread + WAIT_MUTEX)?;
    if queue == 0 || !same_mutex(mem, mutex, queue) {
        return None;
    }
    reserve_span(mem, protected, queue, MUTEX_BYTES)?;
    let mut waiting = queue_nodes(mem, protected, queue, QueueKind::MutexWait)?;
    let index = waiting.iter().position(|node| node.address == thread)?;
    let current = waiting.remove(index);
    if current.suspended || priority >= 32 || priority == current.priority {
        return None;
    }
    let owner = word(mem, mutex + MUTEX_OWNER)?;
    reserve_span(mem, protected, owner, THREAD_BYTES)?;
    if owner == 0
        || !matches!(thread_state(mem, owner)?, READY | RUNNING | WAITING)
        || !(1..=i32::MAX as u32).contains(&word(mem, mutex + MUTEX_COUNT)?)
    {
        return None;
    }

    let previous = index
        .checked_sub(1)
        .map_or(0, |index| waiting[index].address);
    let next = waiting.get(index).map_or(0, |node| node.address);
    reads.extend([thread + QUEUE, thread + NEXT, thread + PREV]);
    let mut stores = vec![
        Store::Word(if next == 0 { queue + 4 } else { next + PREV }, previous),
        Store::Word(
            if previous == 0 {
                queue
            } else {
                previous + NEXT
            },
            next,
        ),
        Store::Word(thread + PRIORITY, priority),
    ];
    let index = waiting.partition_point(|node| node.priority <= priority);
    reads.extend([thread + QUEUE, thread + PRIORITY, queue]);
    for node in &waiting[..index] {
        reads.extend([node.address + PRIORITY, node.address + NEXT]);
    }
    if let Some(next) = waiting.get(index) {
        reads.extend([next.address + PRIORITY, next.address + PREV]);
    } else {
        reads.push(queue + 4);
    }
    reads.extend([thread + WAIT_MUTEX, mutex + MUTEX_OWNER]);
    stores.extend(insert_waiter_stores(queue, &waiting, index, thread));
    Some((Path::PriorityWaiting { thread, owner }, stores))
}

fn priority_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    priority: u32,
    hint: u32,
) -> Option<(Path, Vec<Store>)> {
    if priority >= 32 || word(mem, thread.checked_add(PRIORITY)?)? == priority {
        return None;
    }
    let (bits, mut stores, _) = ready_removal_stores(mem, protected, thread, hint)?;
    let removal = stores.len();
    let tail = ready_tail(mem, protected, priority, bits)?;
    stores.push(Store::Word(thread + PRIORITY, priority));
    append_ready(
        &mut stores,
        thread,
        priority,
        tail,
        hint,
        bits | (1 << (31 - priority)),
    );
    Some((Path::PriorityReady { thread, removal }, stores))
}

fn ready_removal_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    thread: u32,
    hint: u32,
) -> Option<(u32, Vec<Store>, Vec<ThreadNode>)> {
    mem.ram(thread, (PREV + 4) as usize)?;
    let previous = word(mem, thread + PRIORITY)?;
    if thread & 3 != 0
        || previous >= 32
        || thread_state(mem, thread)? != READY
        || word(mem, thread + SUSPEND)? != 0
    {
        return None;
    }
    let old_queue = RUN_QUEUES + previous * 8;
    let old_bit = 1 << (31 - previous);
    let mut bits = word(mem, hint + 4)?;
    if word(mem, thread + QUEUE)? != old_queue || bits & old_bit == 0 {
        return None;
    }
    let old = queue_nodes(mem, protected, old_queue, QueueKind::Ready(previous))?;
    let mut stores = Vec::from(queue_removal_stores(old_queue, &old, thread)?);
    if old.len() == 1 {
        bits &= !old_bit;
        stores.push(Store::Word(hint + 4, bits));
    }
    stores.push(Store::Word(thread + QUEUE, 0));
    Some((bits, stores, old))
}

fn queue_removal_stores(queue: u32, nodes: &[ThreadNode], thread: u32) -> Option<[Store; 2]> {
    let index = nodes.iter().position(|node| node.address == thread)?;
    let previous_link = index.checked_sub(1).map_or(0, |index| nodes[index].address);
    let next_link = nodes.get(index + 1).map_or(0, |node| node.address);
    Some([
        Store::Word(
            if next_link == 0 {
                queue + 4
            } else {
                next_link + PREV
            },
            previous_link,
        ),
        Store::Word(
            if previous_link == 0 {
                queue
            } else {
                previous_link + NEXT
            },
            next_link,
        ),
    ])
}

fn cancel_thread_plan(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    caller_sp: u32,
    cpu: &Cpu,
    operation: ThreadOperation,
    priority_reads: &mut Vec<u32>,
) -> Option<(Path, Vec<Store>)> {
    let thread = cpu.gpr[3];
    mem.ram(thread, THREAD_BYTES as usize)?;
    let state = thread_state(mem, thread)?;
    let target_detached = word(mem, thread + STATE)? & 1 != 0;
    let unified = matches!(operation, ThreadOperation::Cancel);
    let operation = if unified {
        match (state, target_detached) {
            (READY | WAITING, true) => ThreadOperation::CancelQueuedDetached,
            (READY, false) if (word(mem, thread + SUSPEND)? as i32) > 0 => {
                ThreadOperation::CancelSuspended
            }
            (READY, false) => ThreadOperation::CancelReady,
            (WAITING, false) => ThreadOperation::CancelWaiting,
            (RUNNING, false) => ThreadOperation::CancelRunning,
            (RUNNING, true) => ThreadOperation::CancelRunningDetached,
            _ => return None,
        }
    } else {
        operation
    };
    let queued_detached = matches!(operation, ThreadOperation::CancelQueuedDetached);
    let detached = matches!(operation, ThreadOperation::CancelRunningDetached) || queued_detached;
    let mut reserved_tcbs = Vec::new();
    for (address, bytes) in [
        (FPU_OWNER, 4),
        (CURRENT_THREAD, 4),
        (UNLOCK_ALL_MUTEXES, UNLOCK_ALL_MUTEXES_BYTES),
    ] {
        reserve_span(mem, protected, address, bytes)?;
    }
    if !detached {
        reserve_span(mem, protected, ACTIVE_HEAD, 8)?;
    }
    let current = word(mem, CURRENT_THREAD)?;
    if matches!(
        operation,
        ThreadOperation::CancelRunning | ThreadOperation::CancelRunningDetached
    ) {
        if current != thread {
            return None;
        }
    } else if current != 0 {
        reserve_span(mem, protected, current, THREAD_BYTES)?;
        if queued_detached {
            if thread_state(mem, current)? != RUNNING
                || word(mem, current + SUSPEND)? != 0
                || word(mem, current + QUEUE)? != 0
            {
                return None;
            }
            reserved_tcbs.push((current, THREAD_BYTES));
        }
    } else if queued_detached {
        return None;
    }
    if target_detached != detached {
        return None;
    }
    let (transition, mut stores) = match operation {
        ThreadOperation::CancelSuspended | ThreadOperation::CancelQueuedDetached
            if state == READY && (word(mem, thread + SUSPEND)? as i32) > 0 =>
        {
            if word(mem, thread + QUEUE)? != 0 {
                return None;
            }
            reserve_span(mem, protected, thread, THREAD_BYTES)?;
            (CancelTransition::Suspended, Vec::new())
        }
        ThreadOperation::CancelReady | ThreadOperation::CancelQueuedDetached if state == READY => {
            let hint = cpu.gpr[13].checked_sub(HINT_FROM_R13)?;
            reserve_span(mem, protected, RUN_QUEUES, 32 * 8)?;
            reserve_span(mem, protected, hint, 8)?;
            let (_, removal, ready) = ready_removal_stores(mem, protected, thread, hint)?;
            // Run queue validation reserved the context and run links.
            reserve_span(
                mem,
                protected,
                thread + JOIN_QUEUE,
                THREAD_BYTES - JOIN_QUEUE,
            )?;
            if queued_detached {
                reserved_tcbs.extend(ready.iter().map(|node| (node.address, PREV + 4)));
            }
            (CancelTransition::Ready(removal.len()), removal)
        }
        ThreadOperation::CancelWaiting | ThreadOperation::CancelQueuedDetached
            if state == WAITING =>
        {
            let hint = cpu.gpr[13].checked_sub(HINT_FROM_R13)?;
            let queue = word(mem, thread + QUEUE)?;
            if queue == 0 {
                return None;
            }
            let suspended = (word(mem, thread + SUSPEND)? as i32) > 0;
            let mutex = word(mem, thread + WAIT_MUTEX)?;
            let mutex_wait = unified && mutex != 0;
            let (kind, queue_bytes) = if mutex_wait {
                (QueueKind::MutexWait, MUTEX_BYTES)
            } else {
                (QueueKind::NonMutexWait, 8)
            };
            reserve_span(mem, protected, RUN_QUEUES, 32 * 8)?;
            reserve_span(mem, protected, hint, 8)?;
            reserve_span(mem, protected, queue, queue_bytes)?;
            let waiters = queue_nodes(mem, protected, queue, kind)?;
            let mut stores = Vec::from(queue_removal_stores(queue, &waiters, thread)?);
            stores.push(Store::Word(thread + QUEUE, 0));
            let owner_priority = if mutex_wait && !suspended {
                let owner = word(mem, mutex + MUTEX_OWNER)?;
                if owner == 0
                    || current == 0
                    || thread_state(mem, current)? != RUNNING
                    || word(mem, current + SUSPEND)? != 0
                    || word(mem, current + QUEUE)? != 0
                {
                    return None;
                }
                let owner_state = thread_state(mem, owner)?;
                match owner_state {
                    RUNNING if owner == current => {}
                    READY => {
                        let (_, _, old_queue) = ready_removal_stores(mem, protected, owner, hint)?;
                        let prefix = PREV + 4;
                        reserve_span(mem, protected, owner + prefix, THREAD_BYTES - prefix)?;
                        reserved_tcbs.extend(old_queue.iter().map(|node| {
                            (
                                node.address,
                                if node.address == owner {
                                    THREAD_BYTES
                                } else {
                                    prefix
                                },
                            )
                        }));
                    }
                    WAITING => {
                        reserve_waiting_owner(mem, protected, owner, current, &mut reserved_tcbs)?;
                    }
                    _ => return None,
                }
                let remaining_head = waiters.iter().find(|node| node.address != thread);
                let (previous, priority) = cancel_owner_priority(
                    mem,
                    protected,
                    owner,
                    queue,
                    remaining_head,
                    priority_reads,
                    &mut reserved_tcbs,
                )?;
                if previous != priority {
                    reserve_span(mem, protected, SET_EFFECTIVE_PRIORITY, SET_PRIORITY_BYTES)?;
                    if owner_state == READY {
                        let bits = word(mem, hint + 4)?;
                        let destination = ready_queue_nodes(mem, protected, priority, bits)?;
                        reserved_tcbs
                            .extend(destination.iter().map(|node| (node.address, PREV + 4)));
                    }
                }
                Some(CancelOwnerPriority {
                    mutex,
                    thread: owner,
                    previous,
                    priority,
                })
            } else {
                None
            };
            if queued_detached {
                reserved_tcbs.extend(waiters.iter().map(|node| (node.address, THREAD_BYTES)));
            }
            (
                CancelTransition::Waiting {
                    suspended,
                    owner_priority,
                },
                stores,
            )
        }
        ThreadOperation::CancelRunning | ThreadOperation::CancelRunningDetached
            if state == RUNNING =>
        {
            if word(mem, thread + SUSPEND)? != 0 || word(mem, thread + QUEUE)? != 0 {
                return None;
            }
            let hint = cpu.gpr[13].checked_sub(HINT_FROM_R13)?;
            reserve_span(mem, protected, thread, THREAD_BYTES)?;
            reserve_span(mem, protected, RUN_QUEUES, 32 * 8)?;
            reserve_span(mem, protected, hint, 8)?;
            (CancelTransition::Running, vec![Store::Word(hint, 1)])
        }
        _ => return None,
    };
    let active_reads = if detached {
        if word(mem, thread + JOIN_QUEUE)? != 0 || word(mem, thread + JOIN_QUEUE + 4)? != 0 {
            return None;
        }
        let (reads, unlink) = active_reap_stores(mem, protected, thread, &reserved_tcbs)?;
        stores.extend(unlink);
        reads
    } else {
        stores.push(Store::Half(thread + STATE, MORIBUND));
        0
    };
    queue_nodes(mem, protected, thread + JOIN_QUEUE, QueueKind::OrderedWait)?;
    let mut spans = protected.clone();
    reserve_span(
        mem,
        &mut spans,
        CLEAR_CONTEXT,
        CONTEXT_CLEAR_MAX_CYCLES as u32 * 4,
    )?;
    reserve_nested_internal_cancel(mem, &mut spans, caller_sp, cpu.gpr[13], thread, unified)?;
    if matches!(transition, CancelTransition::Ready(_)) {
        reserve_span(mem, &mut spans, UNSET_RUN, UNSET_BYTES)?;
    }
    Some((
        Path::Cancel {
            thread,
            transition,
            active_reads,
        },
        stores,
    ))
}

fn reserve_waiting_owner(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    owner: u32,
    current: u32,
    reserved_tcbs: &mut Vec<(u32, u32)>,
) -> Option<()> {
    let queue = word(mem, owner.checked_add(QUEUE)?)?;
    let mutex = word(mem, owner.checked_add(WAIT_MUTEX)?)?;
    if queue == 0 || !same_mutex(mem, mutex, queue) {
        return None;
    }
    // This must be a separate lock from the canceled waiter's mutex.
    reserve_span(mem, protected, queue, MUTEX_BYTES)?;
    if word(mem, mutex + MUTEX_OWNER)? != current
        || !(1..=i32::MAX as u32).contains(&word(mem, mutex + MUTEX_COUNT)?)
    {
        return None;
    }
    let waiters = queue_nodes(mem, protected, queue, QueueKind::MutexWait)?;
    if !waiters
        .iter()
        .any(|node| node.address == owner && !node.suspended)
    {
        return None;
    }
    reserved_tcbs.extend(waiters.iter().map(|node| (node.address, THREAD_BYTES)));
    Some(())
}

fn cancel_owner_priority(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    owner: u32,
    queue: u32,
    remaining_head: Option<&ThreadNode>,
    reads: &mut Vec<u32>,
    reserved_tcbs: &mut Vec<(u32, u32)>,
) -> Option<(u32, u32)> {
    let mut priority = word(mem, owner + BASE_PRIORITY)?;
    let previous_priority = word(mem, owner + PRIORITY)?;
    if priority >= 32 || previous_priority >= 32 {
        return None;
    }
    reads.extend([owner + BASE_PRIORITY, owner + OWNED_HEAD]);
    let mut mutex = word(mem, owner + OWNED_HEAD)?;
    let tail = word(mem, owner + OWNED_TAIL)?;
    let mut previous = 0;
    let mut found = false;
    for _ in 0..64 {
        if mutex == 0 {
            break;
        }
        let removed_here = same_mutex(mem, mutex, queue);
        if removed_here {
            if found {
                return None;
            }
            found = true;
        } else {
            reserve_span(mem, protected, mutex, MUTEX_BYTES)?;
        }
        if word(mem, mutex + MUTEX_OWNER)? != owner
            || !(1..=i32::MAX as u32).contains(&word(mem, mutex + MUTEX_COUNT)?)
            || !same_mutex(mem, word(mem, mutex + MUTEX_PREV)?, previous)
        {
            return None;
        }
        if removed_here {
            // The guest helper runs after the target is unlinked.
            reads.push(mutex);
            if let Some(head) = remaining_head {
                reads.push(head.address + PRIORITY);
                priority = priority.min(head.priority);
            }
            reads.push(mutex + MUTEX_NEXT);
        } else {
            inherit_mutex_head(mem, protected, mutex, &mut priority, reads)?;
            let head = word(mem, mutex)?;
            if head != 0 {
                if !same_mutex(mem, word(mem, head + WAIT_MUTEX)?, mutex) {
                    return None;
                }
                reserved_tcbs.push((head, THREAD_BYTES));
            }
        }
        previous = mutex;
        mutex = word(mem, mutex + MUTEX_NEXT)?;
    }
    (found && mutex == 0 && same_mutex(mem, previous, tail))
        .then_some((previous_priority, priority))
}

fn create_thread_plan(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    cpu: &Cpu,
) -> Option<(Path, Vec<Store>)> {
    let [thread, entry, _, top, size, priority, attributes]: [u32; 7] =
        cpu.gpr[3..10].try_into().ok()?;
    let stack_base = top.checked_sub(size)?;
    let stack = (top & !7).checked_sub(8)?;
    if priority > 31 || entry == 0 || stack < stack_base {
        return None;
    }
    for (address, bytes) in [
        (thread, THREAD_BYTES),
        (stack_base, size),
        (entry, 4),
        (INIT_CONTEXT, INIT_CONTEXT_BYTES),
        (ACTIVE_HEAD, 8),
    ] {
        reserve_span(mem, protected, address, bytes)?;
    }
    Some((
        Path::Create {
            context_args: [thread, entry, stack],
        },
        vec![
            Store::Half(thread + STATE, READY),
            Store::Half(thread + ATTR, (attributes & 1) as u16),
            Store::Word(thread + BASE_PRIORITY, priority),
            Store::Word(thread + PRIORITY, priority),
            Store::Word(thread + SUSPEND, 1),
            Store::Word(thread + RETVAL, u32::MAX),
            Store::Word(thread + WAIT_MUTEX, 0),
            Store::Word(thread + JOIN_QUEUE + 4, 0),
            Store::Word(thread + JOIN_QUEUE, 0),
            Store::Word(thread + OWNED_TAIL, 0),
            Store::Word(thread + OWNED_HEAD, 0),
            Store::Word(stack, 0),
            Store::Word(stack + 4, 0),
        ],
    ))
}

fn select_forced_plan(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    cpu: &Cpu,
) -> Option<(Path, Vec<Store>)> {
    if cpu.gpr[3] != 1 || cpu.msr & MSR_EE != 0 {
        return None;
    }
    let thread = word(mem, CURRENT_THREAD)?;
    let lock = cpu.gpr[13].checked_sub(SCHEDULER_COUNT_FROM_R13)?;
    let hint = cpu.gpr[13].checked_sub(HINT_FROM_R13)?;
    for (address, size) in [
        (lock, 12),
        (RUN_QUEUES, 32 * 8),
        (CURRENT_THREAD, 4),
        (0x8000_00d4, 4),
        (CURRENT_CONTEXT_GETTER, 12),
        (SAVE_CONTEXT, SAVE_CONTEXT_BYTES),
        (thread, THREAD_BYTES),
    ] {
        reserve_span(mem, protected, address, size)?;
    }
    if thread == 0
        || word(mem, lock)? != 0
        || CurrentGuestRecord::Context.read(mem, CURRENT_CONTEXT_GETTER)? != thread
        || thread_state(mem, thread)? != RUNNING
        || word(mem, thread + SUSPEND)? != 0
        || word(mem, thread + QUEUE)? != 0
        || u16::from_be_bytes(mem.ram(thread + CONTEXT_FLAGS, 2)?.try_into().ok()?) & 2 != 0
    {
        return None;
    }
    let priority = word(mem, thread + PRIORITY)?;
    if priority >= 32 {
        return None;
    }
    let bits = word(mem, hint + 4)?;
    let tail = ready_tail(mem, protected, priority, bits)?;
    if tail == 0 {
        return None;
    }
    let queue = RUN_QUEUES + priority * 8;
    let mut stores = vec![Store::Half(thread + STATE, READY)];
    append_ready(&mut stores, thread, priority, tail, hint, bits);
    Some((
        Path::SelectForced {
            thread,
            lock,
            queue,
            hint,
        },
        stores,
    ))
}

fn ready_tail(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    priority: u32,
    bits: u32,
) -> Option<u32> {
    let ready = ready_queue_nodes(mem, protected, priority, bits)?;
    Some(ready.last().map_or(0, |node| node.address))
}

fn ready_queue_nodes(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    priority: u32,
    bits: u32,
) -> Option<Vec<ThreadNode>> {
    let ready = queue_nodes(
        mem,
        protected,
        RUN_QUEUES + priority * 8,
        QueueKind::Ready(priority),
    )?;
    ((bits & (1 << (31 - priority)) == 0) == ready.is_empty()).then_some(ready)
}

fn append_ready(
    stores: &mut Vec<Store>,
    thread: u32,
    priority: u32,
    tail: u32,
    hint: u32,
    bits: u32,
) {
    let queue = RUN_QUEUES + priority * 8;
    stores.extend([
        Store::Word(thread + QUEUE, queue),
        Store::Word(if tail == 0 { queue } else { tail + NEXT }, thread),
        Store::Word(thread + PREV, tail),
        Store::Word(thread + NEXT, 0),
        Store::Word(queue + 4, thread),
        Store::Word(hint + 4, bits),
        Store::Word(hint, 1),
    ]);
}

struct ThreadNode {
    address: u32,
    priority: u32,
    suspended: bool,
}

enum QueueKind {
    Ready(u32),
    Waiting,
    MutexWait,
    NonMutexWait,
    OrderedWait,
}

fn queue_nodes(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    queue: u32,
    kind: QueueKind,
) -> Option<Vec<ThreadNode>> {
    let mut thread = word(mem, queue)?;
    let tail = word(mem, queue + 4)?;
    let (expected_state, ready_priority, bytes) = match kind {
        QueueKind::Ready(priority) => (READY, Some(priority), PREV + 4),
        QueueKind::Waiting | QueueKind::OrderedWait => (WAITING, None, PREV + 4),
        QueueKind::MutexWait | QueueKind::NonMutexWait => (WAITING, None, THREAD_BYTES),
    };
    let mutex_wait = matches!(kind, QueueKind::MutexWait);
    let non_mutex_wait = matches!(kind, QueueKind::NonMutexWait);
    let thread_wait = matches!(kind, QueueKind::OrderedWait);
    let ordered_wait = mutex_wait || non_mutex_wait || thread_wait;
    let mut previous = 0;
    let mut previous_priority = 0;
    let mut nodes = Vec::new();
    while thread != 0 && nodes.len() < 32 {
        reserve_span(mem, protected, thread, bytes)?;
        let state = thread_state(mem, thread)?;
        let priority = word(mem, thread + PRIORITY)?;
        let suspend = word(mem, thread + SUSPEND)?;
        let attached_queue = word(mem, thread + QUEUE)?;
        let same_queue = attached_queue == queue
            || ((non_mutex_wait || thread_wait)
                && attached_queue != 0
                && (attached_queue & 3) == 0
                && mem.ram(attached_queue, 8)?.as_ptr() == mem.ram(queue, 8)?.as_ptr());
        if state != expected_state
            || !same_queue
            || word(mem, thread + PREV)? != previous
            || (priority >= 32 && !(ordered_wait && priority == 32 && suspend != 0))
            || suspend > i32::MAX as u32
            || ready_priority.is_some_and(|ready| ready != priority || suspend != 0)
            || (ordered_wait && priority < previous_priority)
            || (mutex_wait && !same_mutex(mem, word(mem, thread + WAIT_MUTEX)?, queue))
            || (non_mutex_wait && word(mem, thread + WAIT_MUTEX)? != 0)
        {
            return None;
        }
        nodes.push(ThreadNode {
            address: thread,
            priority,
            suspended: suspend != 0,
        });
        previous = thread;
        previous_priority = priority;
        thread = word(mem, thread + NEXT)?;
    }
    (thread == 0 && previous == tail).then_some(nodes)
}

pub(super) fn is_running_thread(mem: &Mem, thread: u32) -> bool {
    mem.ram(thread, THREAD_BYTES as usize).is_some()
        && thread_state(mem, thread) == Some(RUNNING)
        && word(mem, thread + SUSPEND) == Some(0)
        && word(mem, thread + QUEUE) == Some(0)
}

fn thread_state(mem: &Mem, thread: u32) -> Option<u16> {
    Some(u16::from_be_bytes(
        mem.ram(thread + STATE, 2)?.try_into().ok()?,
    ))
}
