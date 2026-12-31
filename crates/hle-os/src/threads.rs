//! Opt-in cooperative dispatch on one guest CPU.

use crate::{
    os_state::read_count, sleep::SleepScheduler, AccountedLeaf, System, CURRENT_THREAD, SLICE,
};
use guest_cpu::{Cpu, CpuContext, Stop};
use guest_mem::snap::{Snap, Snapshot};
use guest_mem::Mem;
use std::{
    collections::{btree_map::Entry, BTreeMap, HashMap},
    hash::Hash,
};

const THREADS_TAG: &[u8; 4] = b"THR1";
const PARKED_THREADS_TAG: &[u8; 4] = b"THR2";
const WAIT_QUEUE_THREADS_TAG: &[u8; 4] = b"THR3";

pub(super) const CURRENT_CONTEXT: u32 = 0x8000_00d4;
pub(super) const PHYSICAL_CONTEXT: u32 = 0x8000_00c0;
pub(super) const FPU_OWNER: u32 = 0x8000_00d8;
pub(super) const SAVED_CONTEXT_BYTES: usize = 0x1c4;
pub(super) const INSTALL_CONTEXT: u32 = 0x801a_cd40;
#[rustfmt::skip]
pub(super) const INSTALL_CODE: &[u32] = &[
    0x3c808000, 0x906400d4, 0x546500be, 0x90a400c0, 0x80a400d8, 0x7c051800, 0x40820020,
    0x80c3019c, 0x60c62000, 0x90c3019c, 0x7cc000a6, 0x60c60002, 0x7cc00124, 0x4e800020,
    0x80c3019c, 0x54c604e2, 0x90c3019c, 0x7cc000a6, 0x54c604e2, 0x60c60002, 0x7cc00124,
    0x4c00012c, 0x4e800020,
];
pub(super) const CONTEXT_INSTALL_BOUND: u32 = (INSTALL_CODE.len() as u32 - 1) * 4;
pub(super) const CONTEXT_CLEAR_MAX_CYCLES: u64 = 9;
pub(super) const CONTEXT_INIT_ZERO_OFFSETS: [u32; 36] = [
    0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c,
    0x50, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x68, 0x6c, 0x70, 0x74, 0x78, 0x7c, 0x1a4, 0x1a8, 0x1ac,
    0x1b0, 0x1b4, 0x1b8, 0x1bc, 0x1c0,
];
const CONTEXT_INIT_PREFIX: [u32; 10] = [
    0x9083_0198, // stw r4,0x198(r3) (SRR0)
    0x90a3_0004, // stw r5,4(r3) (saved SP)
    0x3960_0000, // li r11,0
    0x616b_9032, // ori r11,r11,0x9032
    0x9163_019c, // stw r11,0x19c(r3) (SRR1)
    0x3800_0000, // li r0,0
    0x9003_0080, // stw r0,0x80(r3) (CR)
    0x9003_008c, // stw r0,0x8c(r3) (XER)
    0x9043_0008, // stw r2,8(r3) (SDA2)
    0x91a3_0034, // stw r13,0x34(r3) (SDA)
];
const CONTEXT_INIT_INSTRUCTIONS: usize =
    CONTEXT_INIT_PREFIX.len() + CONTEXT_INIT_ZERO_OFFSETS.len() + 1;
pub(super) const CONTEXT_INIT_MAX_CYCLES: u64 =
    CONTEXT_INIT_INSTRUCTIONS as u64 + CONTEXT_CLEAR_MAX_CYCLES;
const CONTEXT_SAVE_TAIL: [u32; 17] = [
    0x7c00_0026, // mfcr r0
    0x9003_0080, // stw r0,0x80(r3)
    0x7c08_02a6, // mflr r0
    0x9003_0084, // stw r0,0x84(r3)
    0x9003_0198, // stw r0,0x198(r3) (SRR0)
    0x7c00_00a6, // mfmsr r0
    0x9003_019c, // stw r0,0x19c(r3) (SRR1)
    0x7c09_02a6, // mfctr r0
    0x9003_0088, // stw r0,0x88(r3)
    0x7c01_02a6, // mfxer r0
    0x9003_008c, // stw r0,0x8c(r3)
    0x9023_0004, // stw r1,4(r3)
    0x9043_0008, // stw r2,8(r3)
    0x3800_0001, // li r0,1
    0x9003_000c, // stw r0,0xc(r3)
    0x3860_0000, // li r3,0
    0x4e80_0020, // blr
];
pub(super) const CONTEXT_SAVE_CYCLES: u64 = 1 + 2 * 7 + CONTEXT_SAVE_TAIL.len() as u64;

// The no-frame dolsdk2004 OSLoadContext matches the checked-in 216-byte
// listing. Only the relocated RAS address immediates may vary.
const CONTEXT_LOAD_CODE: [u32; 54] = [
    0x3c80_0000,
    0x80c3_0198,
    0x38a4_0000, // RAS begin and saved SRR0
    0x7c06_2840,
    0x4081_0018, // skip rewind when SRR0 <= begin
    0x3c80_0000,
    0x3804_0000,
    0x7c06_0040,
    0x4080_0008,
    0x90a3_0198, // RAS end and rewind
    0x8003_0000,
    0x8023_0004,
    0x8043_0008,
    0xa083_01a2,
    0x5485_07bd,
    0x4182_0014, // state
    0x5484_07fa,
    0xb083_01a2,
    0xb8a3_0014,
    0x4800_0008, // exception path
    0xb9a3_0034, // cooperative GPRs
    0x8083_01a8,
    0x7c91_e3a6,
    0x8083_01ac,
    0x7c92_e3a6,
    0x8083_01b0,
    0x7c93_e3a6,
    0x8083_01b4,
    0x7c94_e3a6,
    0x8083_01b8,
    0x7c95_e3a6,
    0x8083_01bc,
    0x7c96_e3a6,
    0x8083_01c0,
    0x7c97_e3a6, // restore GQR1 through GQR7
    0x8083_0080,
    0x7c8f_f120,
    0x8083_0084,
    0x7c88_03a6,
    0x8083_0088,
    0x7c89_03a6,
    0x8083_008c,
    0x7c81_03a6, // CR, LR, CTR, XER
    0x7c80_00a6,
    0x5484_045e,
    0x5484_07fa,
    0x7c80_0124, // mask MSR EE and RI
    0x8083_0198,
    0x7c9a_03a6,
    0x8083_019c,
    0x7c9b_03a6, // SRR0 and SRR1
    0x8083_0010,
    0x8063_000c,
    0x4c00_0064, // r4, r3, rfi
];

#[derive(Clone, Copy)]
pub(super) enum CurrentGuestRecord {
    Context,
    Thread,
}

impl CurrentGuestRecord {
    pub(super) const MAX_CYCLES: u64 = 3;

    /// Reads the live low-memory word through the verified SDK accessor.
    pub(super) fn read(self, mem: &Mem, entry: u32) -> Option<u32> {
        let slot = match self {
            Self::Context => CURRENT_CONTEXT,
            Self::Thread => CURRENT_THREAD,
        };
        let code = [
            0x3c60_8000,                   // lis r3,0x8000
            0x8063_0000 | (slot & 0xffff), // lwz r3,offset(r3)
            0x4e80_0020,                   // blr
        ]
        .map(u32::to_be_bytes);
        if entry & 3 != 0 || mem.ram(entry, 4 * code.len())?.as_chunks::<4>().0 != code {
            return None;
        }
        let pointer = mem.ram(slot, 4)?;
        Some(u32::from_be_bytes(pointer.try_into().unwrap()))
    }
}

pub(super) const BASE_PRIORITY_BLR: u32 = 4;
pub(super) const BASE_PRIORITY_CYCLES: u64 = 2;

/// Reads the base priority word through the verified E1 OSGetThreadPriority leaf.
pub(super) fn thread_base_priority(mem: &Mem, entry: u32, thread: u32) -> Option<u32> {
    const CODE: [u8; 8] = [
        0x80, 0x63, 0x02, 0xd4, // lwz r3,0x2d4(r3)
        0x4e, 0x80, 0x00, 0x20, // blr
    ];
    let address = thread.wrapping_add(0x2d4);
    if (entry | address) & 3 != 0 || mem.ram(entry, CODE.len())? != CODE {
        return None;
    }
    Some(u32::from_be_bytes(mem.ram(address, 4)?.try_into().ok()?))
}

pub(super) fn run_thread_base_priority(
    pc: u32,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
) -> AccountedLeaf {
    let Some(priority) = thread_base_priority(mem, pc, cpu.gpr[3]) else {
        return AccountedLeaf::Unsupported;
    };
    if end.saturating_sub(cpu.cycles) <= BASE_PRIORITY_CYCLES {
        return AccountedLeaf::Poll;
    }
    let mut returned = cpu.clone();
    returned.gpr[3] = priority;
    returned.pc = pc + BASE_PRIORITY_BLR;
    AccountedLeaf::finish(cpu, mem, returned, BASE_PRIORITY_CYCLES, 1)
}

pub(super) const THREAD_TERMINATED_BLR: u32 = 40;

/// Verifies the read-only E1 OSIsThreadTerminated path against the live state.
pub(super) fn run_thread_terminated(
    pc: u32,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
) -> AccountedLeaf {
    use crate::ram_alarm_cancel::{arithmetic, plain, word};
    use crate::ram_thread_wake::effective_address;

    let Some(terminal) = pc.checked_add(THREAD_TERMINATED_BLR) else {
        return AccountedLeaf::Unsupported;
    };
    let Some(state_address) = cpu.gpr[3].checked_add(0x2c8) else {
        return AccountedLeaf::Unsupported;
    };
    if pc & 3 != 0
        || cpu.gpr[3] == 0
        || state_address & 1 != 0
        || mem.ram(pc, THREAD_TERMINATED_BLR as usize + 4).is_none()
    {
        return AccountedLeaf::Unsupported;
    }
    let Some(state) = mem.ram(state_address, 2) else {
        return AccountedLeaf::Unsupported;
    };
    let state = u16::from_be_bytes(state.try_into().unwrap());
    let terminated = u32::from(matches!(state, 0 | 8));

    let mut next = cpu.clone();
    let mut read_state = false;
    loop {
        if end.saturating_sub(next.cycles) <= 1 {
            return AccountedLeaf::Poll;
        }
        let current = next.pc;
        let Some(instruction) = word(mem, current) else {
            return AccountedLeaf::Unsupported;
        };
        if current == terminal {
            if instruction != 0x4e80_0020
                || !read_state
                || next.gpr[3] != terminated
                || next.gpr[1..3] != cpu.gpr[1..3]
                || next.gpr[13..] != cpu.gpr[13..]
                || next.lr != cpu.lr
                || next.msr != cpu.msr
                || next.step(mem).is_err()
            {
                return AccountedLeaf::Unsupported;
            }
            let retired = next.cycles - cpu.cycles;
            *cpu = next;
            return AccountedLeaf::Retired(retired);
        }
        if instruction >> 26 == 40 {
            if read_state || effective_address(&next, instruction) != state_address {
                return AccountedLeaf::Unsupported;
            }
            read_state = true;
        } else if !plain(instruction) && !arithmetic(instruction) {
            return AccountedLeaf::Unsupported;
        }
        if next.step(mem).is_err() || next.pc <= current || next.pc > terminal {
            return AccountedLeaf::Unsupported;
        }
    }
}

/// Both publications must be disjoint from the saved state, code and return.
fn install_inputs(cpu: &Cpu, mem: &Mem) -> Option<(u32, u32)> {
    use crate::ram_alarm_cancel::{reserve_span, word};

    let context = cpu.gpr[3];
    let return_to = cpu.lr & !3;
    if cpu.pc != INSTALL_CONTEXT || context == 0 || return_to == 0 {
        return None;
    }
    let mut protected = Vec::with_capacity(5);
    for (address, bytes) in [
        (INSTALL_CONTEXT, CONTEXT_INSTALL_BOUND + 4),
        (return_to, 4),
        (context, SAVED_CONTEXT_BYTES as u32),
        (PHYSICAL_CONTEXT, 4),
        (CURRENT_CONTEXT, 8),
    ] {
        reserve_span(mem, &mut protected, address, bytes)?;
    }
    Some((word(mem, FPU_OWNER)?, word(mem, context + 0x19c)?))
}

/// E1 OSSetCurrentContext compares raw pointers, even for RAM mirrors.
pub(super) fn run_e1_context_install(cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
    use guest_cpu::{MSR_FP, MSR_FP_FORCE};
    use std::cmp::Ordering;

    let Some((owner, saved)) = install_inputs(cpu, mem) else {
        return AccountedLeaf::Unsupported;
    };
    let code = mem.ram(INSTALL_CONTEXT, INSTALL_CODE.len() * 4).unwrap();
    if !code
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .eq(INSTALL_CODE.iter().copied())
    {
        return AccountedLeaf::Unsupported;
    }
    let context = cpu.gpr[3];
    // mfmsr hides the interpreter-only force bit. Both paths set RI, but
    // only a foreign owner clears live FP. isync retires as a guest no-op.
    let live = (cpu.msr & !MSR_FP_FORCE) | 2;
    let (saved, live, cycles, blr) = if owner == context {
        (saved | MSR_FP, live, 14, INSTALL_CONTEXT + 0x34)
    } else {
        (saved & !MSR_FP, live & !MSR_FP, 16, INSTALL_CONTEXT + 0x58)
    };
    if cpu.cycles.saturating_add(cycles) >= end {
        return AccountedLeaf::Poll;
    }
    mem.write_u32(CURRENT_CONTEXT, context).unwrap();
    mem.write_u32(PHYSICAL_CONTEXT, context & 0x3fff_ffff)
        .unwrap();
    mem.write_u32(context + 0x19c, saved).unwrap();
    cpu.gpr[4] = 0x8000_0000;
    cpu.gpr[5] = owner;
    cpu.gpr[6] = live;
    let cr0 = match (owner as i32).cmp(&(context as i32)) {
        Ordering::Less => 8,
        Ordering::Equal => 2,
        Ordering::Greater => 4,
    } | (cpu.xer >> 31);
    cpu.cr = (cpu.cr & 0x0fff_ffff) | (cr0 << 28);
    cpu.msr = live;
    cpu.cycles += cycles;
    cpu.finish_native_leaf(blr);
    AccountedLeaf::Retired(cycles)
}

/// Also accept the older owner-only sequence with physical publication first.
pub(super) fn run_context_install_owner(
    pc: u32,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
) -> AccountedLeaf {
    use crate::ram_alarm_cancel::{plain, word};
    use crate::ram_thread_wake::{effective_address, ram_store, Store};

    if pc != INSTALL_CONTEXT {
        return AccountedLeaf::Unsupported;
    }
    if word(mem, pc + 4) == Some(INSTALL_CODE[1]) {
        return run_e1_context_install(cpu, mem, end);
    }
    let context = cpu.gpr[3];
    let Some((owner, msr)) = install_inputs(cpu, mem) else {
        return AccountedLeaf::Unsupported;
    };
    if owner != context {
        return AccountedLeaf::Unsupported;
    }
    let saved_msr = context + 0x19c;
    let accesses = [
        (PHYSICAL_CONTEXT, Some(context & 0x3fff_ffff)),
        (CURRENT_CONTEXT, Some(context)),
        (FPU_OWNER, None),
        (saved_msr, None),
        (saved_msr, Some(msr | guest_cpu::MSR_FP)),
    ];
    let mut pending = accesses.into_iter();
    let code = pc..=pc + CONTEXT_INSTALL_BOUND;
    let mut next = cpu.clone();
    while code.contains(&next.pc) {
        if end.saturating_sub(next.cycles) <= 1 {
            return AccountedLeaf::Poll;
        }
        let current = next.pc;
        let Some(instruction) = word(mem, current) else {
            return AccountedLeaf::Unsupported;
        };
        let opcode = instruction >> 26;
        match opcode {
            32 | 36 => {
                let Some((address, value)) = pending.next() else {
                    return AccountedLeaf::Unsupported;
                };
                if effective_address(&next, instruction) != address
                    || ram_store(&next, mem, instruction)
                        != Some(value.map(|v| Store::Word(address, v)))
                    || (address == saved_msr && (instruction >> 16) & 31 != 3)
                    || (address == CURRENT_CONTEXT && (instruction >> 21) & 31 != 3)
                {
                    return AccountedLeaf::Unsupported;
                }
                if value.is_some() {
                    // These stores are disjoint from every fetch and load in
                    // the leaf. Commit them in guest order after the BLR.
                    next.pc += 4;
                    next.cycles += 1;
                    continue;
                }
            }
            19 if instruction == 0x4e80_0020 => {
                if pending.next().is_some()
                    || next.gpr[1..4] != cpu.gpr[1..4]
                    || next.gpr[13..] != cpu.gpr[13..]
                    || next.lr != cpu.lr
                    || next.msr != cpu.msr
                    || next.step(mem).is_err()
                {
                    return AccountedLeaf::Unsupported;
                }
                for (address, value) in accesses {
                    if let Some(value) = value {
                        Store::Word(address, value).apply(mem);
                    }
                }
                let retired = next.cycles - cpu.cycles;
                *cpu = next;
                return AccountedLeaf::Retired(retired);
            }
            _ if plain(instruction) => {}
            _ => return AccountedLeaf::Unsupported,
        }
        if next.step(mem).is_err() || next.pc <= current {
            return AccountedLeaf::Unsupported;
        }
    }
    AccountedLeaf::Unsupported
}

/// Checks the saved-context flags, FPU owner, and current `OSClearContext` leaf.
pub(super) fn context_clear_inputs(mem: &Mem, entry: u32, context: u32) -> Option<(u32, bool)> {
    if context == 0 || (entry | context) & 3 != 0 {
        return None;
    }
    let code = mem.ram(entry, CONTEXT_CLEAR_MAX_CYCLES as usize * 4)?;
    let words: &[[u8; 4]; 9] = code.as_chunks::<4>().0.try_into().ok()?;
    let words = words.map(u32::from_be_bytes);
    let zero = (words[7] >> 21) & 31;
    let base = (words[7] >> 16) & 31;
    // bne and bnelr skip the conditional owner store. Equality is the same
    // for cmpw and cmplw. Accounted PPC keeps their exact CR effects.
    if !matches!(words[6], 0x4082_0008 | 0x4c82_0020)
        || words[7..] != [0x9000_00d8 | zero << 21 | base << 16, 0x4e80_0020]
        || !matches!(zero, 0 | 4..=12)
        || !matches!(base, 4..=12)
        || zero == base
    {
        return None;
    }
    let prefix = &words[..5];
    let load = prefix
        .iter()
        .position(|word| word & !(31 << 21) == (0x8000_00d8 | base << 16))?;
    let owner = (prefix[load] >> 21) & 31;
    let compare = words[5] & !0x40;
    if !matches!(owner, 0 | 4..=12)
        || owner == base
        || owner == zero
        || ![0x7c03_0000 | owner << 11, 0x7c00_1800 | owner << 16].contains(&compare)
    {
        return None;
    }
    let at = |opcode| prefix.iter().position(|&word| word == opcode);
    let mode_store = at(0xb003_01a0 | zero << 21)?;
    let state_store = at(0xb003_01a2 | zero << 21)?;
    // The five distinct prefix instructions are two register initializers,
    // the two halfword stores, and the owner load. Check their dependencies.
    if at(0x3800_0000 | zero << 21)? >= mode_store
        || mode_store >= state_store
        || at(0x3c00_8000 | base << 21)? >= load
    {
        return None;
    }

    let flags = context.checked_add(0x1a0)?;
    let fields = mem.ram(flags, 4)?;
    let owner_word = mem.ram(FPU_OWNER, 4)?;
    if ram_overlap(fields, code) || ram_overlap(owner_word, code) || ram_overlap(fields, owner_word)
    {
        return None;
    }
    let owner = u32::from_be_bytes(owner_word.try_into().unwrap());
    Some((flags, owner == context))
}

/// Clears the saved mode and state and releases the FPU owner on raw pointer equality.
pub(super) fn clear_guest_context(mem: &mut Mem, entry: u32, context: u32) -> Option<u32> {
    let (flags, was_owner) = context_clear_inputs(mem, entry, context)?;
    write_context_clear(mem, flags, was_owner);
    Some(context)
}

fn write_context_clear(mem: &mut Mem, flags: u32, was_owner: bool) {
    mem.write_u16(flags, 0).expect("validated context mode");
    mem.write_u16(flags + 2, 0)
        .expect("validated context state");
    if was_owner {
        mem.write_u32(FPU_OWNER, 0).expect("validated FPU owner");
    }
}

fn ram_overlap(left: &[u8], right: &[u8]) -> bool {
    let left = left.as_ptr_range();
    let right = right.as_ptr_range();
    left.start.addr() < right.end.addr() && right.start.addr() < left.end.addr()
}

/// Checks the no-frame SDK initializer, its live tail target, and every RAM
/// span before the first store. The shape in dolsdk2004's `src/os/OSContext.c`
/// matches the checked-in saved-register layout and initializer length.
pub(super) fn context_init_inputs(
    mem: &Mem,
    entry: u32,
    context: u32,
    lr: u32,
) -> Option<(u32, bool)> {
    if context == 0 || (entry | context) & 3 != 0 {
        return None;
    }
    let body = mem.ram(entry, 4 * CONTEXT_INIT_INSTRUCTIONS)?;
    let (branch, prefix) = body.as_chunks::<4>().0.split_last()?;
    let branch = u32::from_be_bytes(*branch);
    let expected = CONTEXT_INIT_PREFIX
        .into_iter()
        .chain(CONTEXT_INIT_ZERO_OFFSETS.map(|at| 0x9003_0000 | at));
    if branch & 0xfc00_0003 != 0x4800_0000
        || !prefix.iter().copied().map(u32::from_be_bytes).eq(expected)
    {
        return None;
    }
    let branch_pc = entry.checked_add((prefix.len() * 4) as u32)?;
    let tail = branch_pc.wrapping_add_signed(((branch << 6) as i32) >> 6);
    let clear = mem.ram(tail, 4 * CONTEXT_CLEAR_MAX_CYCLES as usize)?;
    let context_bytes = mem.ram(context, SAVED_CONTEXT_BYTES)?;
    let owner = mem.ram(FPU_OWNER, 4)?;
    let return_word = mem.ram(lr & !3, 4)?;
    if [body, clear, owner, return_word]
        .into_iter()
        .any(|span| ram_overlap(context_bytes, span))
        || [body, clear]
            .into_iter()
            .any(|code| ram_overlap(code, return_word))
        || ram_overlap(body, owner)
        || ram_overlap(body, clear)
        || ram_overlap(owner, return_word)
    {
        return None;
    }
    context_clear_inputs(mem, tail, context)
}

/// Writes the initial saved register image using the live ABI arguments and SDA registers.
pub(super) fn init_guest_context(
    mem: &mut Mem,
    entry: u32,
    gpr: &[u32; 32],
    lr: u32,
) -> Option<u32> {
    let context = gpr[3];
    let (flags, was_owner) = context_init_inputs(mem, entry, context, lr)?;
    for (offset, value) in initial_context_words(gpr)
        .into_iter()
        .chain(CONTEXT_INIT_ZERO_OFFSETS.map(|offset| (offset, 0)))
    {
        mem.write_u32(context + offset, value)
            .expect("validated saved context");
    }
    write_context_clear(mem, flags, was_owner);
    Some(context)
}

/// The first seven saved words, in publication order before the zero fills.
pub(super) fn initial_context_words(gpr: &[u32; 32]) -> [(u32, u32); 7] {
    [
        (0x198, gpr[4]),
        (0x04, gpr[5]),
        (0x19c, 0x9032),
        (0x80, 0),
        (0x8c, 0),
        (0x08, gpr[2]),
        (0x34, gpr[13]),
    ]
}

/// Checks the no-frame `OSSaveContext` from dolsdk2004 and the checked-in
/// register-store listing. Declines physical aliases with executing code.
pub(super) fn context_save_inputs(mem: &Mem, entry: u32, cpu: &Cpu) -> Option<()> {
    let context = cpu.gpr[3];
    if context == 0 || (entry | context) & 3 != 0 {
        return None;
    }
    let code = mem.ram(entry, 4 * CONTEXT_SAVE_CYCLES as usize)?;
    let context_bytes = mem.ram(context, SAVED_CONTEXT_BYTES)?;
    let return_word = mem.ram(cpu.lr & !3, 4)?;
    let expected =
        std::iter::once(0xbda3_0034) // stmw r13,0x34(r3)
            .chain((1..8).flat_map(|i| [0x7c10_e2a6 | (i << 16), 0x9003_01a4 + 4 * i]))
            .chain(CONTEXT_SAVE_TAIL);
    if ram_overlap(context_bytes, code)
        || ram_overlap(context_bytes, return_word)
        || ram_overlap(code, return_word)
        || !code
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .eq(expected)
    {
        return None;
    }
    Some(())
}

/// Writes the saved register image from the CPU as it entered `OSSaveContext`.
pub(super) fn save_guest_context(mem: &mut Mem, entry: u32, cpu: &Cpu) -> Option<u32> {
    context_save_inputs(mem, entry, cpu)?;
    write_context_save(mem, cpu, cpu.msr);
    Some(0)
}

/// Write a validated cooperative frame with the caller's visible MSR.
pub(super) fn write_context_save(mem: &mut Mem, cpu: &Cpu, msr: u32) {
    let context = cpu.gpr[3];
    let mut save_word = |offset, value| {
        mem.write_u32(context + offset, value)
            .expect("validated saved context");
    };
    for (reg, &value) in cpu.gpr.iter().enumerate().skip(13) {
        save_word(4 * reg as u32, value);
    }
    for i in 1..8 {
        save_word(0x1a4 + 4 * i as u32, cpu.gqr(i));
    }
    for (offset, value) in [
        (0x80, cpu.cr),
        (0x84, cpu.lr),
        (0x198, cpu.lr),
        (0x19c, msr),
        (0x88, cpu.ctr),
        (0x8c, cpu.xer),
        (4, cpu.gpr[1]),
        (8, cpu.gpr[2]),
        (0xc, 1),
    ] {
        save_word(offset, value);
    }
}

/// An eligible `OSLoadContext` that restores a cooperative frame without
/// rewriting the frame. The full exception and RAS paths stay in PowerPC.
pub(super) struct CooperativeContextLoad {
    low: [u32; 5],
    nonvolatile: [u32; 19],
    gqr1_to_7: [u32; 7],
    cr: u32,
    lr: u32,
    ctr: u32,
    xer: u32,
    saved_pc: u32,
    saved_msr: u32,
    pub(super) rfi_pc: u32,
    pub(super) cycles: u64,
}

impl CooperativeContextLoad {
    pub(super) fn check(mem: &Mem, entry: u32, context: u32) -> Option<Self> {
        if context == 0 || (entry | context) & 3 != 0 {
            return None;
        }
        let code = mem.ram(entry, 4 * CONTEXT_LOAD_CODE.len())?;
        let words: &[[u8; 4]; CONTEXT_LOAD_CODE.len()] = code.as_chunks::<4>().0.try_into().ok()?;
        let words = words.map(u32::from_be_bytes);
        for (index, (word, expected)) in words.into_iter().zip(CONTEXT_LOAD_CODE).enumerate() {
            let word = if matches!(index, 0 | 2 | 5 | 6) {
                word & 0xffff_0000
            } else {
                word
            };
            if word != expected {
                return None;
            }
        }

        let relocated = |hi: u32, lo: u32| (hi << 16).wrapping_add_signed(lo as i16 as i32);
        let ras_begin = relocated(words[0], words[2]);
        let ras_end = relocated(words[5], words[6]);
        if ras_begin >= ras_end || (ras_begin | ras_end) & 3 != 0 {
            return None;
        }
        let frame = mem.ram(context, SAVED_CONTEXT_BYTES)?;
        let word =
            |offset: usize| u32::from_be_bytes(frame[offset..offset + 4].try_into().unwrap());
        let saved_pc = word(0x198);
        let resume = mem.ram(saved_pc & !3, 4)?;
        let stack = word(4);
        let state = u16::from_be_bytes(frame[0x1a2..0x1a4].try_into().unwrap());
        if state & 2 != 0
            || stack & 7 != 0
            || mem.ram(stack.checked_sub(4)?, 4).is_none()
            || ram_overlap(frame, code)
            || ram_overlap(frame, resume)
            || ram_overlap(code, resume)
        {
            return None;
        }
        // The first branch skips five words. The later branch skips only the
        // rewrite. Both skip the four exception-path words.
        let cycles = if saved_pc <= ras_begin {
            45
        } else if saved_pc >= ras_end {
            49
        } else {
            return None;
        };
        Some(Self {
            low: std::array::from_fn(|i| word(4 * i)),
            nonvolatile: std::array::from_fn(|i| word(4 * (i + 13))),
            gqr1_to_7: std::array::from_fn(|i| word(0x1a8 + 4 * i)),
            cr: word(0x80),
            lr: word(0x84),
            ctr: word(0x88),
            xer: word(0x8c),
            saved_pc,
            saved_msr: word(0x19c),
            rfi_pc: entry.checked_add(4 * (CONTEXT_LOAD_CODE.len() as u32 - 1))?,
            cycles,
        })
    }

    /// Restores the cooperative registers, then retires the real RFI so its
    /// PC, MSR and instruction address follow the CPU's normal semantics.
    pub(super) fn restore(&self, cpu: &Cpu, mem: &mut Mem) -> Option<Cpu> {
        let mut next = cpu.clone();
        next.gpr[..5].copy_from_slice(&self.low);
        next.gpr[13..].copy_from_slice(&self.nonvolatile);
        next.gpr[5] = 0; // result of the exception-state bit test
        next.gpr[6] = self.saved_pc;
        next.spr[guest_cpu::SPR_GQR0 + 1..guest_cpu::SPR_GQR0 + 8].copy_from_slice(&self.gqr1_to_7);
        next.cr = self.cr;
        next.lr = self.lr;
        next.ctr = self.ctr;
        next.xer = self.xer;
        // As in the direct restore, mfmsr hides the host FP override
        // before the guest clears EE and RI and writes the MSR back.
        next.msr &= !(guest_cpu::MSR_FP_FORCE | guest_cpu::MSR_EE | 2);
        next.spr[guest_cpu::SPR_SRR0] = next.gpr[6];
        next.spr[guest_cpu::SPR_SRR1] = self.saved_msr;
        next.pc = self.rfi_pc;
        next.cycles = cpu.cycles.checked_add(self.cycles - 1)?;
        next.step(mem).ok()?;
        Some(next)
    }
}

/// The context currently installed on the CPU.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Dispatch<Id> {
    Running(Id),
    /// The caller's idle context is active. The caller owns time and interrupts.
    Idle,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ThreadSliceError {
    /// The dispatcher rejected the CPU's guest timebase sample.
    ClockRejected,
    /// The guest instruction stopped the interpreter.
    Guest(Stop),
}

impl System {
    /// Polls a caller-owned dispatcher paired with this CPU at an instruction
    /// boundary. A running task gets up to `instructions.min(SLICE)` ordinary
    /// interpreter steps, then the usual hardware and interrupt poll.
    ///
    /// An idle result leaves the caller's idle context and clock in place.
    /// The caller runs that context and services any idle interrupt before
    /// polling again for timed wakes, or queues a task with an explicit wake.
    ///
    /// On a guest stop, hardware advances to the reached clock while the
    /// faulting PC remains available. A zero budget polls pending interrupts
    /// for a running task without retrying the instruction.
    pub fn run_thread_slice<Id: Clone + Eq + Hash>(
        &mut self,
        threads: &mut GuestThreads<Id>,
        instructions: u64,
    ) -> Result<Dispatch<Id>, ThreadSliceError> {
        let dispatch = threads
            .dispatch(&mut self.cpu)
            .ok_or(ThreadSliceError::ClockRejected)?;
        if matches!(dispatch, Dispatch::Running(_)) {
            for _ in 0..instructions.min(SLICE) {
                if let Err(stop) = self.cpu.step(&mut self.mem) {
                    // Keep the stop visible before taking any pending interrupt.
                    self.slices.borrow_mut().advance(&self.cpu, &mut self.mem);
                    return Err(ThreadSliceError::Guest(stop));
                }
                self.steps += 1;
            }
            self.end_slice();
        }
        Ok(dispatch)
    }
}

/// A caller-assigned identifier for a cooperative wait queue.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct WaitQueueId(pub u32);

#[derive(Clone, Copy)]
enum Wait {
    Parked,
    Queue(WaitQueueId),
}

struct Task {
    priority: u32,
    wait: Option<Wait>,
    // The running task's registers live on the CPU.
    context: Option<CpuContext>,
}

/// Manages ready, sleeping and explicitly parked guest tasks at interpreter
/// instruction boundaries.
/// Drive the dispatcher with the same CPU and let the caller advance that CPU
/// and deliver interrupts. An idle result leaves the caller's idle context
/// active, so the previous task stays suspended.
pub struct GuestThreads<Id> {
    scheduler: SleepScheduler<Id>,
    tasks: HashMap<Id, Task>,
    // Members are kept in park order so a broadcast preserves FIFO ties.
    wait_queues: BTreeMap<WaitQueueId, Vec<Id>>,
    running: Option<Id>,
    idle: Option<CpuContext>,
}

impl<Id> GuestThreads<Id> {
    /// Starts idle at the current guest timebase. The first dispatch suspends
    /// the CPU's idle context.
    pub fn new(cpu: &Cpu) -> Self {
        Self {
            scheduler: SleepScheduler::new(cpu.timebase()),
            tasks: HashMap::new(),
            wait_queues: BTreeMap::new(),
            running: None,
            idle: None,
        }
    }
}

impl<Id: Clone + Ord + Snapshot> GuestThreads<Id> {
    /// Saves the dispatcher at the instruction boundary of a separate live
    /// CPU and RAM checkpoint. The CPU checkpoint supplies the active registers.
    pub fn save(&self) -> Vec<u8> {
        let mut data = Snap::saver();
        let has_parked = self.tasks.values().any(|task| task.wait.is_some());
        let has_wait_queues = !self.wait_queues.is_empty();
        data.tag(if has_wait_queues {
            WAIT_QUEUE_THREADS_TAG
        } else if has_parked {
            PARKED_THREADS_TAG
        } else {
            THREADS_TAG
        });
        let mut scheduler = self.scheduler.save();
        (scheduler.len() as u64).snap(&mut data);
        data.bytes(&mut scheduler);

        u8::from(self.running.is_some()).snap(&mut data);
        if let Some(mut id) = self.running.clone() {
            id.snap(&mut data);
            self.idle
                .clone()
                .expect("running task has parked idle registers")
                .snap(&mut data);
        }

        let mut tasks: Vec<_> = self.tasks.iter().collect();
        tasks.sort_unstable_by(|a, b| a.0.cmp(b.0));
        (tasks.len() as u64).snap(&mut data);
        for (id, task) in tasks {
            (id.clone(), task.priority).snap(&mut data);
            if has_parked {
                u8::from(task.wait.is_some()).snap(&mut data);
            }
            if let Some(mut context) = task.context.clone() {
                context.snap(&mut data);
            }
        }
        if has_wait_queues {
            (self.wait_queues.len() as u64).snap(&mut data);
            for (queue, ids) in &self.wait_queues {
                (queue.0, ids.len() as u64).snap(&mut data);
                for id in ids {
                    id.clone().snap(&mut data);
                }
            }
        }
        data.into_bytes()
    }
}

impl<Id: Clone + Default + Eq + Hash + Snapshot> GuestThreads<Id> {
    /// Restores beside the live CPU and RAM from the same instruction boundary.
    /// The caller pairs the checkpoints and uses the same task ID encoding.
    pub fn restore(bytes: Vec<u8>, cpu: &Cpu) -> Result<Self, String> {
        let byte_len = bytes.len();
        let mut data = Snap::loader(bytes);
        let mut tag = [0; 4];
        data.bytes(&mut tag);
        let (has_parked, has_wait_queues) = match &tag {
            THREADS_TAG => (false, false),
            PARKED_THREADS_TAG => (true, false),
            WAIT_QUEUE_THREADS_TAG => (true, true),
            _ => return Err("unsupported guest thread snapshot".into()),
        };
        let mut scheduler = vec![0; read_count(&mut data, byte_len)?];
        data.bytes(&mut scheduler);
        let scheduler = SleepScheduler::restore(scheduler)?;
        if !scheduler.accepts_clock(cpu.timebase()) {
            return Err("CPU clock does not match the guest thread snapshot".into());
        }

        let mut active = 0u8;
        active.snap(&mut data);
        let (running, idle) = match active {
            0 => (None, None),
            1 => {
                let mut id = Id::default();
                let mut idle = CpuContext::default();
                id.snap(&mut data);
                idle.snap(&mut data);
                (Some(id), Some(idle))
            }
            _ => return Err("invalid running state in guest thread snapshot".into()),
        };

        let count = read_count(&mut data, byte_len / 4)?;
        let mut tasks = HashMap::new();
        let mut expected_queued = 0;
        for _ in 0..count {
            let mut entry = (Id::default(), 0u32);
            entry.snap(&mut data);
            let (id, priority) = entry;
            let is_running = running.as_ref() == Some(&id);
            let mut parked = 0u8;
            if has_parked {
                parked.snap(&mut data);
            }
            let wait = match parked {
                0 => None,
                1 if !is_running => Some(Wait::Parked),
                _ => return Err("invalid parked state in guest thread snapshot".into()),
            };
            let context = if is_running {
                None
            } else {
                let mut context = CpuContext::default();
                context.snap(&mut data);
                Some(context)
            };
            expected_queued += usize::from(!is_running && wait.is_none());
            if tasks
                .insert(
                    id,
                    Task {
                        priority,
                        wait,
                        context,
                    },
                )
                .is_some()
            {
                return Err("duplicate task in guest thread snapshot".into());
            }
        }
        let mut wait_queues = BTreeMap::new();
        if has_wait_queues {
            let count = read_count(&mut data, tasks.len())?;
            for _ in 0..count {
                let mut queue = WaitQueueId(0);
                queue.0.snap(&mut data);
                let members = read_count(&mut data, tasks.len())?;
                if members == 0 {
                    return Err("empty wait queue in guest thread snapshot".into());
                }
                let mut ids = Vec::new();
                for _ in 0..members {
                    let mut id = Id::default();
                    id.snap(&mut data);
                    let task = tasks
                        .get_mut(&id)
                        .filter(|task| matches!(task.wait, Some(Wait::Parked)))
                        .ok_or("wait queue member is missing, duplicated or unparked")?;
                    task.wait = Some(Wait::Queue(queue));
                    ids.push(id);
                }
                if wait_queues.insert(queue, ids).is_some() {
                    return Err("duplicate wait queue in guest thread snapshot".into());
                }
            }
        }
        data.finish()?;

        if running.as_ref().is_some_and(|id| !tasks.contains_key(id)) {
            return Err("running task is missing from the guest thread snapshot".into());
        }
        let mut queued = 0;
        for (id, priority) in scheduler.queued() {
            if running.as_ref() == Some(id)
                || tasks
                    .get(id)
                    .filter(|task| task.wait.is_none())
                    .map(|task| task.priority)
                    != Some(priority)
            {
                return Err("queued task conflicts with guest thread snapshot metadata".into());
            }
            queued += 1;
        }
        if queued != expected_queued {
            return Err("suspended task is missing from the guest thread queues".into());
        }
        Ok(Self {
            scheduler,
            tasks,
            wait_queues,
            running,
            idle,
        })
    }
}

impl<Id: Clone + Eq + Hash> GuestThreads<Id> {
    /// Queues a new task at the requested priority. Returns false for duplicate IDs.
    pub fn register_ready(&mut self, id: Id, priority: u32, context: CpuContext) -> bool {
        if self.tasks.contains_key(&id) || !self.scheduler.enqueue_ready(id.clone(), priority) {
            return false;
        }
        self.tasks.insert(
            id,
            Task {
                priority,
                wait: None,
                context: Some(context),
            },
        );
        true
    }

    /// Promotes due sleepers and dispatches when idle. A running task keeps the
    /// CPU until it yields, sleeps or exits. A rejected clock sample returns None.
    pub fn dispatch(&mut self, cpu: &mut Cpu) -> Option<Dispatch<Id>> {
        self.scheduler.advance_to(cpu.timebase())?;
        Some(match &self.running {
            Some(id) => Dispatch::Running(id.clone()),
            None => self.select_next(cpu),
        })
    }

    /// Promotes due sleepers at a caller-selected instruction boundary. A
    /// strictly higher-priority ready task replaces the running task. With
    /// `force`, the running task also queues behind ready peers of equal
    /// priority. A rejected clock sample changes nothing.
    pub fn reschedule(&mut self, cpu: &mut Cpu, force: bool) -> Option<Dispatch<Id>> {
        self.scheduler.advance_to(cpu.timebase())?;
        if let Some(id) = &self.running {
            let priority = self.tasks[id].priority;
            let higher_ready = self
                .scheduler
                .next_ready_priority()
                .is_some_and(|ready_priority| ready_priority < priority);
            if !force && !higher_ready {
                return Some(Dispatch::Running(id.clone()));
            }
            self.scheduler.enqueue_ready(id.clone(), priority);
        }
        Some(self.select_next(cpu))
    }

    /// Enqueues the running task behind its ready peers then picks the next task.
    /// A yield that picks the same task keeps its live CPU and reservation.
    pub fn yield_current(&mut self, cpu: &mut Cpu) -> Option<Dispatch<Id>> {
        self.running.as_ref()?;
        self.reschedule(cpu, true)
    }

    /// Sleeps the running task for `delay` ticks from the current guest time.
    /// A rejected deadline or clock sample leaves the dispatcher unchanged.
    pub fn sleep_current(&mut self, cpu: &mut Cpu, delay: u64) -> Option<Dispatch<Id>> {
        let id = self.running.as_ref()?.clone();
        let priority = self.tasks[&id].priority;
        if !self.scheduler.sleep_at(cpu.timebase(), id, delay, priority) {
            return None;
        }
        Some(self.select_next(cpu))
    }

    /// Suspends the running task until an explicit wake and selects the next
    /// ready task. A rejected clock sample leaves the dispatcher unchanged.
    pub fn park_current(&mut self, cpu: &mut Cpu) -> Option<Dispatch<Id>> {
        self.park(cpu, Wait::Parked)
    }

    /// Parks the running task on the caller's queue, then selects a ready task.
    /// Either a broadcast on that queue or an individual wake can wake it.
    /// Returns `None` if no task is running or the clock sample is rejected.
    pub fn park_current_on(&mut self, cpu: &mut Cpu, queue: WaitQueueId) -> Option<Dispatch<Id>> {
        self.park(cpu, Wait::Queue(queue))
    }

    fn park(&mut self, cpu: &mut Cpu, wait: Wait) -> Option<Dispatch<Id>> {
        let id = self.running.as_ref()?;
        self.scheduler.advance_to(cpu.timebase())?;
        if let Wait::Queue(queue) = wait {
            self.wait_queues.entry(queue).or_default().push(id.clone());
        }
        self.tasks.get_mut(id).expect("running task exists").wait = Some(wait);
        Some(self.select_next(cpu))
    }

    /// Queues a parked or sleeping task at its registered priority and cancels
    /// any pending timer for it. Returns false for ready, running or unknown IDs.
    /// The caller controls when to sample the clock and dispatch a ready task.
    pub fn wake(&mut self, id: &Id) -> bool {
        let Some(task) = self.tasks.get_mut(id) else {
            return false;
        };
        if (task.wait.is_some() || self.scheduler.cancel_sleep(id))
            && self.scheduler.enqueue_ready(id.clone(), task.priority)
        {
            if let Some(Wait::Queue(queue)) = task.wait.take() {
                if let Entry::Occupied(mut entry) = self.wait_queues.entry(queue) {
                    let ids = entry.get_mut();
                    ids.retain(|member| member != id);
                    if ids.is_empty() {
                        entry.remove();
                    }
                }
            }
            return true;
        }
        false
    }

    /// Wakes all members of this queue and returns how many became ready.
    /// The existing ready queue keeps its priority order and FIFO ties.
    /// A broadcast to an empty queue has no effect on future parks.
    pub fn wake_all(&mut self, queue: WaitQueueId) -> usize {
        let Some(ids) = self.wait_queues.remove(&queue) else {
            return 0;
        };
        ids.into_iter().filter(|id| self.wake(id)).count()
    }

    /// Removes the running task permanently and picks the next ready task.
    pub fn exit_current(&mut self, cpu: &mut Cpu) -> Option<Dispatch<Id>> {
        let id = self.running.as_ref()?;
        self.scheduler.advance_to(cpu.timebase())?;
        self.tasks.remove(id);
        Some(self.select_next(cpu))
    }

    fn select_next(&mut self, cpu: &mut Cpu) -> Dispatch<Id> {
        let next = self.scheduler.pick_ready();
        if next != self.running {
            let context = match &next {
                Some(id) => self
                    .tasks
                    .get_mut(id)
                    .and_then(|task| task.context.take())
                    .expect("a ready task has a saved CPU context"),
                None => self
                    .idle
                    .take()
                    .expect("a running task suspended the idle context"),
            };
            let outgoing = cpu.switch_context(context);
            if let Some(id) = self.running.take() {
                if let Some(task) = self.tasks.get_mut(&id) {
                    task.context = Some(outgoing);
                }
            } else {
                self.idle = Some(outgoing);
            }
            self.running = next;
        }
        match &self.running {
            Some(id) => Dispatch::Running(id.clone()),
            None => Dispatch::Idle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Dispatch, GuestThreads, WaitQueueId};
    use guest_cpu::{Cpu, CpuContext, CYCLES_PER_TICK};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mem, NullMmio};

    const FIRST: u32 = 0x8000_1000;
    const SECOND: u32 = 0x8000_1100;
    const IDLE: u32 = 0x8000_1200;

    fn write_program(mem: &mut Mem, pc: u32, words: &[u32]) {
        for (i, &word) in words.iter().enumerate() {
            mem.write_u32(pc + 4 * i as u32, word).unwrap();
        }
    }

    #[test]
    fn cooperative_restore_owns_registers_and_matches_both_ras_branches() {
        use super::{CooperativeContextLoad, CONTEXT_LOAD_CODE};
        use guest_cpu::{MSR_EE, MSR_FP, MSR_FP_FORCE};

        let entry = 0x8000_4000;
        let frame = 0x8000_6000;
        let mut code = CONTEXT_LOAD_CODE;
        for (i, part) in [(0, 0x8000), (2, 0x2000), (5, 0x8000), (6, 0x2010)] {
            code[i] = (code[i] & 0xffff_0000) | part;
        }
        let mut rfi_only = Mem::new(Box::new(NullMmio));
        for (resume, cycles) in [(0x8000_2000, 45), (0x8000_2010, 49)] {
            for msr in [MSR_EE, MSR_FP, MSR_FP_FORCE | MSR_EE] {
                let mut cpu = Cpu::new();
                cpu.pc = entry;
                cpu.msr = msr;
                cpu.cycles = 321;
                cpu.gpr.fill(0xabab_abab);
                cpu.gpr[3] = frame;
                let mut expected = cpu.clone();
                let load = {
                    let mut mem = Mem::new(Box::new(NullMmio));
                    write_program(&mut mem, entry, &code);
                    for off in (0..super::SAVED_CONTEXT_BYTES as u32).step_by(4) {
                        mem.write_u32(frame + off, 0x7777_0000 + off).unwrap();
                    }
                    mem.write_u32(frame + 4, 0x8001_0000).unwrap();
                    mem.write_u32(frame + 0x198, resume).unwrap();
                    mem.write_u16(frame + 0x1a2, 0).unwrap();
                    let checked = CooperativeContextLoad::check(&mem, entry, frame).unwrap();
                    for _ in 0..cycles {
                        assert!(expected.step(&mut mem).is_ok());
                    }
                    checked
                };
                assert_eq!(load.cycles, cycles);
                assert_eq!(expected.pc, resume);
                rfi_only
                    .write_u32(load.rfi_pc, *code.last().unwrap())
                    .unwrap();
                let mut restored = load.restore(&cpu, &mut rfi_only).unwrap();
                let mut actual = Snap::saver();
                let mut reference = Snap::saver();
                restored.snap(&mut actual);
                expected.snap(&mut reference);
                assert!(
                    actual.into_bytes() == reference.into_bytes(),
                    "resume {resume:x}, msr {msr:x}"
                );
            }
        }
    }

    #[test]
    fn accounted_e1_context_install_matches_ppc_with_live_fp_and_ee() {
        use super::{
            run_context_install_owner, AccountedLeaf, FPU_OWNER, INSTALL_CODE, INSTALL_CONTEXT,
        };
        use guest_cpu::{MSR_EE, MSR_FP};

        let mut mem = Mem::new(Box::new(NullMmio));
        write_program(&mut mem, INSTALL_CONTEXT, INSTALL_CODE);
        for owner in [FIRST, SECOND, FIRST ^ 0x4000_0000] {
            mem.write_u32(FPU_OWNER, owner).unwrap();
            let mut cpu = Cpu::new();
            cpu.pc = INSTALL_CONTEXT;
            cpu.lr = IDLE;
            cpu.gpr[3] = FIRST;
            cpu.msr = MSR_FP | MSR_EE | 0x1030;
            let mut original = cpu.clone();
            let seed = |mem: &mut Mem| {
                mem.write_u32(0x8000_00d4, 0).unwrap();
                mem.write_u32(0x8000_00c0, 0).unwrap();
                mem.write_u32(FIRST + 0x19c, 0xb032).unwrap();
            };
            let observe = |mem: &mut Mem| {
                [0x8000_00d4, 0x8000_00c0, FPU_OWNER, FIRST + 0x19c]
                    .map(|a| mem.read_u32(a).unwrap())
            };
            seed(&mut mem);
            let cycles = if owner == FIRST { 14 } else { 16 };
            for _ in 0..cycles {
                original.step(&mut mem).unwrap();
            }
            let expected = observe(&mut mem);
            seed(&mut mem);
            assert!(matches!(
                run_context_install_owner(INSTALL_CONTEXT, &mut cpu, &mut mem, 100),
                AccountedLeaf::Retired(n) if n == cycles
            ));
            assert!(crate::same_cpu_state(&mut original, &mut cpu));
            assert_eq!(observe(&mut mem), expected);
        }
    }

    fn task(pc: u32, stack: u32, initial: u32) -> CpuContext {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr[1] = stack;
        cpu.gpr[3] = initial;
        cpu.capture_context()
    }

    fn write_stack_task(mem: &mut Mem, pc: u32, addend: u32) {
        write_program(
            mem,
            pc,
            &[
                0x9421_fff0,          // stwu r1,-16(r1)
                0x3863_0000 | addend, // addi r3,r3,addend
                0x9061_0008,          // stw r3,8(r1)
                0x3863_0001,          // addi r3,r3,1
                0x9061_000c,          // stw r3,12(r1)
            ],
        );
    }

    #[test]
    fn interpreted_tasks_yield_sleep_and_resume_with_distinct_stacks() {
        const FIRST_STACK: u32 = 0x8000_3000;
        const SECOND_STACK: u32 = 0x8000_4000;
        let mut mem = Mem::new(Box::new(NullMmio));
        write_stack_task(&mut mem, FIRST, 3);
        write_stack_task(&mut mem, SECOND, 6);
        write_program(&mut mem, IDLE, &[0x4800_0000]); // b .
        let mut cpu = Cpu::new();
        cpu.pc = IDLE;
        cpu.gpr[1] = 0x8000_5000;
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(1, 5, task(FIRST, FIRST_STACK, 20)));
        assert!(threads.register_ready(2, 5, task(SECOND, SECOND_STACK, 30)));
        assert!(threads.register_ready(3, 1, cpu.capture_context()));
        assert!(!threads.register_ready(1, 0, cpu.capture_context()));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(3)));
        assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Running(1)));

        cpu.step(&mut mem).unwrap();
        cpu.step(&mut mem).unwrap();
        assert_eq!(threads.yield_current(&mut cpu), Some(Dispatch::Running(2)));
        assert_eq!(cpu.pc, SECOND);
        cpu.step(&mut mem).unwrap();
        cpu.step(&mut mem).unwrap();
        assert_eq!(
            threads.sleep_current(&mut cpu, 2),
            Some(Dispatch::Running(1))
        );
        assert_eq!(cpu.pc, FIRST + 8);
        cpu.step(&mut mem).unwrap();
        assert_eq!(threads.sleep_current(&mut cpu, 1), Some(Dispatch::Idle));
        assert_eq!((cpu.pc, cpu.gpr[1], cpu.cycles), (IDLE, 0x8000_5000, 5));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Idle));
        assert_eq!(mem.read_u32(FIRST_STACK - 8), Ok(23));
        assert_eq!(mem.read_u32(SECOND_STACK - 8), Ok(0));

        while cpu.cycles < CYCLES_PER_TICK {
            cpu.step(&mut mem).unwrap();
        }
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        assert_eq!((cpu.pc, cpu.gpr[1]), (FIRST + 12, FIRST_STACK - 16));
        cpu.step(&mut mem).unwrap();
        cpu.step(&mut mem).unwrap();
        assert_eq!(mem.read_u32(FIRST_STACK - 4), Ok(24));
        assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Idle));
        assert_eq!(cpu.cycles, CYCLES_PER_TICK + 2);

        while cpu.cycles < 2 * CYCLES_PER_TICK {
            cpu.step(&mut mem).unwrap();
        }
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(2)));
        assert_eq!((cpu.pc, cpu.gpr[1]), (SECOND + 8, SECOND_STACK - 16));
        for _ in 0..3 {
            cpu.step(&mut mem).unwrap();
        }
        assert_eq!(mem.read_u32(FIRST_STACK - 16), Ok(FIRST_STACK));
        assert_eq!(mem.read_u32(SECOND_STACK - 16), Ok(SECOND_STACK));
        assert_eq!(mem.read_u32(SECOND_STACK - 8), Ok(36));
        assert_eq!(mem.read_u32(SECOND_STACK - 4), Ok(37));
        assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Idle));
        assert_eq!((cpu.pc, cpu.cycles), (IDLE, 2 * CYCLES_PER_TICK + 3));
        assert!(threads.register_ready(2, 5, task(SECOND, SECOND_STACK, 1)));
    }

    #[test]
    fn sole_yield_preserves_a_live_reservation() {
        const SHARED: u32 = 0x8000_2000;
        let mut mem = Mem::new(Box::new(NullMmio));
        write_program(&mut mem, FIRST, &[0x7c60_2028, 0x7ca0_212d]); // lwarx; stwcx.
        mem.write_u32(SHARED, 10).unwrap();
        let mut task = Cpu::new();
        task.pc = FIRST;
        task.gpr[4] = SHARED;
        task.gpr[5] = 20;
        let mut cpu = Cpu::new();
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(1, 1, task.capture_context()));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        cpu.step(&mut mem).unwrap();
        assert_eq!(threads.yield_current(&mut cpu), Some(Dispatch::Running(1)));
        assert_eq!((cpu.pc, cpu.cycles), (FIRST + 4, 1));
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.cr_field(0), 2);
        assert_eq!(mem.read_u32(SHARED), Ok(20));
    }

    #[test]
    fn rejected_sleep_and_stale_samples_leave_the_dispatcher_unchanged() {
        let mut cpu = Cpu::new();
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(1u32, 1, task(FIRST, 0x8000_3000, 0)));
        assert!(threads.register_ready(2, 1, task(SECOND, 0x8000_4000, 0)));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        assert_eq!(
            threads.sleep_current(&mut cpu, 1),
            Some(Dispatch::Running(2))
        );

        cpu.cycles = CYCLES_PER_TICK;
        let pending = threads.scheduler.save();
        assert_eq!(threads.sleep_current(&mut cpu, u64::MAX), None);
        assert_eq!(threads.scheduler.save(), pending);
        assert_eq!((cpu.pc, cpu.cycles), (SECOND, CYCLES_PER_TICK));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(2)));

        cpu.cycles = 0;
        let ready = threads.scheduler.save();
        assert_eq!(threads.sleep_current(&mut cpu, 1), None);
        assert_eq!(threads.yield_current(&mut cpu), None);
        let before_park = threads.save();
        assert_eq!(threads.park_current(&mut cpu), None);
        assert_eq!(threads.park_current_on(&mut cpu, WaitQueueId(1)), None);
        assert_eq!(threads.save(), before_park);
        assert_eq!(threads.scheduler.save(), ready);
        assert_eq!(cpu.pc, SECOND);
        cpu.cycles = CYCLES_PER_TICK;
        assert_eq!(threads.yield_current(&mut cpu), Some(Dispatch::Running(1)));
    }

    #[test]
    fn explicit_wakes_keep_priority_and_fifo_and_cancel_pending_timers() {
        let mut cpu = Cpu::new();
        let mut threads = GuestThreads::new(&cpu);
        assert_eq!(threads.park_current(&mut cpu), None);
        assert!(threads.register_ready(1, 1, task(FIRST, 0, 0)));
        assert!(threads.register_ready(2, 5, task(SECOND, 0, 0)));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        assert_eq!(threads.park_current(&mut cpu), Some(Dispatch::Running(2)));
        assert_eq!(threads.sleep_current(&mut cpu, 2), Some(Dispatch::Idle));
        assert!(threads.register_ready(3, 5, task(FIRST, 0, 0)));
        assert!(threads.register_ready(4, 0, task(SECOND, 0, 0)));
        assert!(threads.wake(&2));
        assert!(threads.wake(&1));
        for id in [1, 2, 3, 99] {
            assert!(!threads.wake(&id));
        }
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(4)));
        assert!(!threads.wake(&4));
        for id in [1, 3, 2] {
            assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Running(id)));
        }

        assert_eq!(threads.park_current(&mut cpu), Some(Dispatch::Idle));
        cpu.cycles = 2 * CYCLES_PER_TICK;
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Idle));
        assert!(threads.wake(&2));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(2)));
        assert_eq!(threads.sleep_current(&mut cpu, 1), Some(Dispatch::Idle));

        assert!(threads.register_ready(4, 5, task(SECOND, 0, 0)));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(4)));
        cpu.cycles = 3 * CYCLES_PER_TICK;
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(4)));
        assert!(!threads.wake(&2));
        assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Running(2)));
        assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Idle));
        assert!(!threads.wake(&2));
    }

    #[test]
    fn broadcasts_place_waiters_by_priority_and_park_order() {
        let main = WaitQueueId(4);
        let other = WaitQueueId(5);
        let mut cpu = Cpu::new();
        let mut threads = GuestThreads::new(&cpu);
        for id in [30u32, 20, 60, 50] {
            assert!(threads.register_ready(id, 5, cpu.capture_context()));
        }
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(30)));
        assert_eq!(
            threads.park_current_on(&mut cpu, main),
            Some(Dispatch::Running(20))
        );
        assert_eq!(
            threads.park_current_on(&mut cpu, main),
            Some(Dispatch::Running(60))
        );
        assert_eq!(
            threads.park_current_on(&mut cpu, main),
            Some(Dispatch::Running(50))
        );
        assert_eq!(
            threads.park_current_on(&mut cpu, other),
            Some(Dispatch::Idle)
        );

        assert!(threads.register_ready(10, 1, cpu.capture_context()));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(10)));
        assert_eq!(
            threads.park_current_on(&mut cpu, main),
            Some(Dispatch::Idle)
        );
        assert!(threads.register_ready(40, 5, cpu.capture_context()));
        assert!(threads.wake(&60));
        assert!(!threads.wake(&60));
        assert_eq!(threads.wake_all(main), 3);
        assert_eq!(threads.wake_all(main), 0);
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(10)));
        for id in [40, 60, 30, 20] {
            assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Running(id)));
        }
        assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Idle));

        assert!(threads.wake(&50));
        assert_eq!(threads.wake_all(other), 0);
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(50)));
        assert_eq!(threads.exit_current(&mut cpu), Some(Dispatch::Idle));
        assert!(threads.register_ready(50, 5, cpu.capture_context()));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(50)));
        assert_eq!(threads.park_current(&mut cpu), Some(Dispatch::Idle));
        assert_eq!(&threads.save()[..4], b"THR2");
        assert_eq!(threads.wake_all(other), 0);
        assert!(threads.wake(&50));
    }

    #[test]
    fn checkpoint_rejects_waiters_in_multiple_queues_or_outside_parked_state() {
        let first = WaitQueueId(1);
        let second = WaitQueueId(2);
        let mut cpu = Cpu::new();
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(7u32, 5, cpu.capture_context()));
        assert!(threads.register_ready(8, 5, cpu.capture_context()));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(7)));
        assert_eq!(
            threads.park_current_on(&mut cpu, first),
            Some(Dispatch::Running(8))
        );
        assert!(GuestThreads::<u32>::restore(threads.save(), &cpu).is_ok());

        for entries in [vec![7], vec![8], vec![99], Vec::new()] {
            threads.wait_queues.insert(second, entries);
            assert!(GuestThreads::<u32>::restore(threads.save(), &cpu).is_err());
        }
        threads.wait_queues.remove(&second);
        let mut truncated = threads.save();
        truncated.pop();
        assert!(GuestThreads::<u32>::restore(truncated, &cpu).is_err());
    }

    #[test]
    fn checkpoint_resumes_a_running_and_a_sleeping_task_on_the_same_machine_clock() {
        const FIRST_STACK: u32 = 0x8000_3000;
        const SECOND_STACK: u32 = 0x8000_4000;
        let mut cpu = Cpu::new();
        cpu.pc = IDLE;
        cpu.gpr[1] = 0x8000_5000;
        let mut mem = Mem::new(Box::new(NullMmio));
        write_stack_task(&mut mem, FIRST, 3);
        write_stack_task(&mut mem, SECOND, 6);
        write_program(&mut mem, IDLE, &[0x4800_0000]); // b .
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(1u32, 5, task(FIRST, FIRST_STACK, 20)));
        assert!(threads.register_ready(2, 5, task(SECOND, SECOND_STACK, 30)));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        for _ in 0..3 {
            cpu.step(&mut mem).unwrap();
        }
        assert_eq!(
            threads.sleep_current(&mut cpu, 2),
            Some(Dispatch::Running(2))
        );
        cpu.step(&mut mem).unwrap();
        cpu.step(&mut mem).unwrap();
        assert_eq!((cpu.pc, cpu.cycles), (SECOND + 8, 5));

        let mut machine = Snap::saver();
        cpu.snap(&mut machine);
        mem.snap(&mut machine);
        let saved = threads.save();
        assert_eq!(&saved[..4], b"THR1");
        let mut restored_cpu = Cpu::new();
        let mut restored_mem = Mem::new(Box::new(NullMmio));
        let mut machine = Snap::loader(machine.into_bytes());
        restored_cpu.snap(&mut machine);
        restored_mem.snap(&mut machine);
        machine.finish().unwrap();
        let mut restored_threads =
            GuestThreads::<u32>::restore(saved.clone(), &restored_cpu).unwrap();
        assert_eq!(restored_threads.save(), saved);

        for (cpu, mem, threads) in [
            (&mut cpu, &mut mem, &mut threads),
            (&mut restored_cpu, &mut restored_mem, &mut restored_threads),
        ] {
            assert_eq!(threads.dispatch(cpu), Some(Dispatch::Running(2)));
            assert_eq!(threads.sleep_current(cpu, 1), Some(Dispatch::Idle));
            assert_eq!((cpu.pc, cpu.gpr[1], cpu.cycles), (IDLE, 0x8000_5000, 5));
            while cpu.cycles < CYCLES_PER_TICK {
                cpu.step(mem).unwrap();
            }
            assert_eq!(threads.dispatch(cpu), Some(Dispatch::Running(2)));
            assert_eq!(cpu.pc, SECOND + 8);
            for _ in 0..3 {
                cpu.step(mem).unwrap();
            }
            assert_eq!(threads.exit_current(cpu), Some(Dispatch::Idle));
            while cpu.cycles < 2 * CYCLES_PER_TICK {
                cpu.step(mem).unwrap();
            }
            assert_eq!(threads.dispatch(cpu), Some(Dispatch::Running(1)));
            assert_eq!(cpu.pc, FIRST + 12);
            cpu.step(mem).unwrap();
            cpu.step(mem).unwrap();
            assert_eq!(threads.exit_current(cpu), Some(Dispatch::Idle));
            assert_eq!(
                (cpu.pc, cpu.cycles, cpu.timebase()),
                (IDLE, 2 * CYCLES_PER_TICK + 2, 2)
            );
            assert_eq!(mem.read_u32(FIRST_STACK - 4), Ok(24));
            assert_eq!(mem.read_u32(SECOND_STACK - 4), Ok(37));
        }
        for stack in [FIRST_STACK, SECOND_STACK] {
            assert_eq!(restored_mem.ram(stack - 16, 16), mem.ram(stack - 16, 16));
        }
        assert_eq!(restored_threads.save(), threads.save());
    }

    #[test]
    fn checkpoint_resumes_parked_and_timed_tasks_with_distinct_stacks() {
        const FIRST_STACK: u32 = 0x8000_3000;
        const SECOND_STACK: u32 = 0x8000_4000;
        let mut cpu = Cpu::new();
        cpu.pc = IDLE;
        let mut mem = Mem::new(Box::new(NullMmio));
        write_stack_task(&mut mem, FIRST, 3);
        write_stack_task(&mut mem, SECOND, 6);
        write_program(&mut mem, IDLE, &[0x4800_0000]); // b .
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(1u32, 5, task(FIRST, FIRST_STACK, 20)));
        assert!(threads.register_ready(2, 5, task(SECOND, SECOND_STACK, 30)));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        for _ in 0..3 {
            cpu.step(&mut mem).unwrap();
        }
        assert_eq!(threads.park_current(&mut cpu), Some(Dispatch::Running(2)));
        for _ in 0..3 {
            cpu.step(&mut mem).unwrap();
        }
        assert_eq!(threads.sleep_current(&mut cpu, 1), Some(Dispatch::Idle));
        assert_eq!((cpu.pc, cpu.cycles), (IDLE, 6));

        let mut machine = Snap::saver();
        cpu.snap(&mut machine);
        mem.snap(&mut machine);
        let saved = threads.save();
        assert_eq!(&saved[..4], b"THR2");
        let mut restored_cpu = Cpu::new();
        let mut restored_mem = Mem::new(Box::new(NullMmio));
        let mut machine = Snap::loader(machine.into_bytes());
        restored_cpu.snap(&mut machine);
        restored_mem.snap(&mut machine);
        machine.finish().unwrap();
        let mut restored_threads =
            GuestThreads::<u32>::restore(saved.clone(), &restored_cpu).unwrap();
        assert_eq!(restored_threads.save(), saved);

        for (cpu, mem, threads) in [
            (&mut cpu, &mut mem, &mut threads),
            (&mut restored_cpu, &mut restored_mem, &mut restored_threads),
        ] {
            assert_eq!(threads.dispatch(cpu), Some(Dispatch::Idle));
            while cpu.cycles < CYCLES_PER_TICK {
                cpu.step(mem).unwrap();
            }
            assert_eq!(threads.dispatch(cpu), Some(Dispatch::Running(2)));
            assert_eq!((cpu.pc, cpu.gpr[1]), (SECOND + 12, SECOND_STACK - 16));
            assert!(!threads.wake(&2));
            assert!(threads.wake(&1));
            assert!(!threads.wake(&1));
            assert_eq!(threads.dispatch(cpu), Some(Dispatch::Running(2)));
            cpu.step(mem).unwrap();
            cpu.step(mem).unwrap();
            assert_eq!(threads.exit_current(cpu), Some(Dispatch::Running(1)));
            assert_eq!((cpu.pc, cpu.gpr[1]), (FIRST + 12, FIRST_STACK - 16));
            cpu.step(mem).unwrap();
            cpu.step(mem).unwrap();
            assert_eq!(threads.exit_current(cpu), Some(Dispatch::Idle));
            assert_eq!(
                (cpu.pc, cpu.cycles, cpu.timebase()),
                (IDLE, CYCLES_PER_TICK + 4, 1)
            );
            assert_eq!(mem.read_u32(FIRST_STACK - 4), Ok(24));
            assert_eq!(mem.read_u32(SECOND_STACK - 4), Ok(37));
        }
        for stack in [FIRST_STACK, SECOND_STACK] {
            assert_eq!(restored_mem.ram(stack - 16, 16), mem.ram(stack - 16, 16));
        }
        assert_eq!(restored_threads.save(), threads.save());
    }

    #[test]
    fn checkpoint_rejects_parked_tasks_in_active_or_timed_state() {
        let mut cpu = Cpu::new();
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(1u32, 1, task(FIRST, 0, 0)));
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        assert_eq!(threads.park_current(&mut cpu), Some(Dispatch::Idle));
        let mut truncated = threads.save();
        truncated.pop();
        assert!(GuestThreads::<u32>::restore(truncated, &cpu).is_err());

        // Simulate conflicting wake metadata in the scheduler checkpoint.
        assert!(threads.scheduler.sleep_after(1, 1, 1));
        assert!(GuestThreads::<u32>::restore(threads.save(), &cpu).is_err());

        // Mark the same task active while the per-task parked flag remains set.
        threads.running = Some(1);
        threads.idle = Some(cpu.capture_context());
        threads.tasks.get_mut(&1).unwrap().context = None;
        assert!(threads.scheduler.cancel_sleep(&1));
        let mut bad_flag = threads.save();
        assert!(GuestThreads::<u32>::restore(bad_flag.clone(), &cpu).is_err());
        *bad_flag.last_mut().unwrap() = 2;
        assert!(GuestThreads::<u32>::restore(bad_flag, &cpu).is_err());
    }

    #[test]
    fn checkpoint_sorts_task_metadata_and_keeps_the_ready_order() {
        let mut cpu = Cpu::new();
        cpu.pc = IDLE;
        let mut first = GuestThreads::new(&cpu);
        let mut second = GuestThreads::new(&cpu);
        for (threads, entries) in [
            (&mut first, [(4u32, 3, FIRST), (2, 1, SECOND)]),
            (&mut second, [(2, 1, SECOND), (4, 3, FIRST)]),
        ] {
            for (id, priority, pc) in entries {
                assert!(threads.register_ready(id, priority, task(pc, 0, 0)));
            }
        }
        let saved = first.save();
        assert_eq!(saved, second.save());
        let mut restored = GuestThreads::<u32>::restore(saved, &cpu).unwrap();
        assert_eq!(restored.dispatch(&mut cpu), Some(Dispatch::Running(2)));
        assert_eq!(cpu.pc, SECOND);
        assert_eq!(restored.exit_current(&mut cpu), Some(Dispatch::Running(4)));
        assert_eq!(cpu.pc, FIRST);
        assert_eq!(restored.exit_current(&mut cpu), Some(Dispatch::Idle));
        assert_eq!(cpu.pc, IDLE);
    }

    #[test]
    fn checkpoint_rejects_truncated_conflicting_and_stale_state() {
        let mut cpu = Cpu::new();
        cpu.cycles = CYCLES_PER_TICK;
        let mut threads = GuestThreads::new(&cpu);
        assert!(threads.register_ready(1u32, 1, task(FIRST, 0, 0)));
        assert!(GuestThreads::<u32>::restore(threads.save(), &cpu).is_ok());
        assert!(GuestThreads::<u32>::restore(threads.save(), &Cpu::new()).is_err());
        let mut truncated = threads.save();
        truncated.pop();
        assert!(GuestThreads::<u32>::restore(truncated, &cpu).is_err());

        threads.tasks.get_mut(&1).unwrap().priority = 2;
        assert!(GuestThreads::<u32>::restore(threads.save(), &cpu).is_err());
        threads.tasks.get_mut(&1).unwrap().priority = 1;
        assert_eq!(threads.dispatch(&mut cpu), Some(Dispatch::Running(1)));
        assert!(threads.scheduler.enqueue_ready(1, 1));
        assert!(GuestThreads::<u32>::restore(threads.save(), &cpu).is_err());
        assert_eq!(threads.scheduler.pick_ready(), Some(1));
        threads.tasks.remove(&1);
        assert!(GuestThreads::<u32>::restore(threads.save(), &cpu).is_err());
    }
}
