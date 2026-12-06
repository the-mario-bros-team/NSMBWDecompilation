//! Verified mutations of the guest SDK's intrusive alarm queue.

use crate::{alarms::periodic_deadline, interrupts::InterruptMask, AccountedLeaf};
use guest_cpu::{Cpu, MSR_EE};
use guest_mem::Mem;
use std::ops::Range;

// The checked-in InsertAlarm, OSCancelAlarm and OSGetTime descriptions bound the guest
// code and document the queue, clock offset and two timer leaves below.
const CANCEL_BYTES: u32 = 280;
const CANCEL_ENTRY: u32 = 0x801a_b640;
const CANCEL_INTERNAL_ENTRY: u32 = 0x801a_ba90;
const CANCEL_INTERNAL_BYTES: u32 = 168;
const DISABLE_ENTRY: u32 = 0x801b_1140;
const RESTORE_ENTRY: u32 = 0x801b_1180;
const INSERT_ENTRY: u32 = 0x801a_b2f0;
const INSERT_BYTES: u32 = 592;
const SET_ONE_SHOT_BYTES: u32 = 112;
const SET_PERIODIC_BYTES: u32 = 132;
const TIME_BASE_ENTRY: u32 = 0x801b_5f80;
const ADJUSTED_CLOCK_ENTRY: u32 = 0x801b_5fb0;
const CLOCK_BYTES: u32 = 100;
const SYSTEM_TIME_ENTRY: u32 = 0x801b_6020;
const SYSTEM_TIME_BYTES: u32 = 88;
const SAVE_GPRS_ENTRY: u32 = 0x802d_cd70;
const SAVE_GPRS: [u32; 7] = [
    0x934b_ffe8,
    0x936b_ffec,
    0x938b_fff0,
    0x93ab_fff4,
    0x93cb_fff8,
    0x93eb_fffc,
    BLR,
];
const DIVISION_BYTES: u32 = 312;
const CLOCK_OFFSET: u32 = 0x8000_30d8;
const ALARM_BYTES: u32 = 0x30;
const TAG: u32 = 0x04;
const DEADLINE: u32 = 0x08;
const SDA_HEAD: u32 = 0x5000;
const PREV: u32 = 0x10;
const NEXT: u32 = 0x14;
const PERIOD: u32 = 0x18;
const START: u32 = 0x20;
const INTERNAL_OWNER: u32 = 0x28;
const BLR: u32 = 0x4e80_0020;
const READ_TIME_BASE: [u32; 6] = [
    0x7c6d_42e6, // mftbu r3
    0x7c8c_42e6, // mftb r4
    0x7cad_42e6, // mftbu r5
    0x7c03_2800, // cmpw r3,r5
    0x4082_fff0, // bne to the first read
    BLR,
];
pub(super) const TIME_BASE_RETURN_OFFSET: u32 = (READ_TIME_BASE.len() as u32 - 1) * 4;
const SET_DECREMENTER: [u32; 2] = [0x7c76_03a6, BLR]; // mtdec r3; blr

pub(super) const ALARM_USER_DATA_RETURN_OFFSET: u32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AlarmUserData {
    Set,
    Get,
}

impl AlarmUserData {
    pub(super) fn run(self, pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
        let (entry, instruction) = match self {
            Self::Set => (0x801a_ba70, 0x9083_0028), // stw r4,0x28(r3)
            Self::Get => (0x801a_ba80, 0x8063_0028), // lwz r3,0x28(r3)
        };
        let record = cpu.gpr[3];
        let Some(address) = record.checked_add(INTERNAL_OWNER) else {
            return AccountedLeaf::Unsupported;
        };
        if pc != entry || record == 0 || address & 3 != 0 {
            return AccountedLeaf::Unsupported;
        }
        let (Some(data), Some(return_code)) = (span(mem, address, 4), span(mem, cpu.lr & !3, 4))
        else {
            return AccountedLeaf::Unsupported;
        };
        if overlaps(&data, &return_code) {
            return AccountedLeaf::Unsupported;
        }
        let Some(blr) = exact_leaf(
            mem,
            pc,
            &[instruction, BLR],
            &[data, return_code],
            &|_, _| false,
        ) else {
            return AccountedLeaf::Unsupported;
        };
        if end.saturating_sub(cpu.cycles) <= 2 {
            return AccountedLeaf::Poll;
        }
        let mut next = cpu.clone();
        if self == Self::Get {
            next.gpr[3] = word(mem, address).expect("verified alarm user-data word");
        }
        next.cycles += 1;
        next.pc = blr;
        if next.step(mem).is_err() {
            return AccountedLeaf::Unsupported;
        }
        if self == Self::Set {
            mem.write_u32(address, cpu.gpr[4])
                .expect("verified alarm user-data store");
        }
        *cpu = next;
        AccountedLeaf::Retired(2)
    }
}

/// Samples the raw E1 OSGetTime words at their original retirement cycles.
pub(super) fn run_raw_time_base(pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
    let Some(return_code) = span(mem, cpu.lr & !3, 4) else {
        return AccountedLeaf::Unsupported;
    };
    if pc != TIME_BASE_ENTRY
        || exact_leaf(mem, pc, &READ_TIME_BASE, &[return_code], &|_, _| false).is_none()
    {
        return AccountedLeaf::Unsupported;
    }
    let mut next = cpu.clone();
    // One low-word rollover can occur during the read. The retry fits well
    // within the following low-word period.
    for _ in 0..2 {
        if end.saturating_sub(next.cycles) <= 5 {
            return AccountedLeaf::Poll;
        }
        for (register, shift) in [(3, 32), (4, 0), (5, 32)] {
            next.cycles += 1;
            next.gpr[register] = (next.timebase() >> shift) as u32;
        }
        next.tb_reads += 3;
        next.pc = pc + 12; // cmpw
        if next.step(mem).is_err() || next.step(mem).is_err() {
            return AccountedLeaf::Unsupported;
        }
        if next.pc == pc {
            continue;
        }
        if end.saturating_sub(next.cycles) <= 1 {
            return AccountedLeaf::Poll;
        }
        if next.pc != pc + TIME_BASE_RETURN_OFFSET || next.step(mem).is_err() {
            return AccountedLeaf::Unsupported;
        }
        let retired = next.cycles - cpu.cycles;
        *cpu = next;
        return AccountedLeaf::Retired(retired);
    }
    AccountedLeaf::Unsupported
}

type Store = (u32, u32);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AlarmOperation {
    Cancel,
    CancelInternal,
    Insert,
    SetOneShot,
    SetPeriodic,
    ReadAdjustedClock,
}

enum Rearm {
    None,
    Deadline(u64),
    Ticks(u32),
    Complete,
}

#[derive(Clone, Default)]
struct QueueMutation {
    stores: Vec<Store>,
    rearm: Option<u64>,
    extra_tail_store: Option<Store>,
}

enum QueuePlan {
    Ready(QueueMutation),
    Periodic {
        start: u64,
        period: u64,
    },
    Setup(AlarmSetup),
    CancelInternal {
        reads: Vec<u32>,
        target: Option<u32>,
    },
    ReadAdjustedClock,
}

struct AlarmSetup {
    time: u64,
    period: Option<u64>,
    handler: u32,
}

#[derive(PartialEq, Eq)]
struct ClockScope {
    entry: u32,
    stack: Range<u32>,
    standalone: bool,
}

pub(super) struct AlarmMutation {
    operation: AlarmOperation,
    code: Range<u32>,
    stack: Range<u32>,
    protected: Vec<Range<usize>>,
    queue: QueuePlan,
}

impl AlarmMutation {
    pub(super) fn check(
        operation: AlarmOperation,
        mem: &Mem,
        entry: u32,
        cpu: &Cpu,
    ) -> Option<Self> {
        let (alarm, sp) = (cpu.gpr[3], cpu.gpr[1]);
        let return_to = cpu.lr & !3;
        if entry == 0 || return_to == 0 || (entry | sp) & 3 != 0 {
            return None;
        }
        let stack = stack_frame(mem, entry, sp)?;
        let code_bytes = match operation {
            AlarmOperation::Cancel => CANCEL_BYTES,
            AlarmOperation::CancelInternal => CANCEL_INTERNAL_BYTES,
            AlarmOperation::Insert => INSERT_BYTES,
            AlarmOperation::SetOneShot => SET_ONE_SHOT_BYTES,
            AlarmOperation::SetPeriodic => SET_PERIODIC_BYTES,
            AlarmOperation::ReadAdjustedClock if entry == ADJUSTED_CLOCK_ENTRY => CLOCK_BYTES,
            AlarmOperation::ReadAdjustedClock => return None,
        };
        let code = entry..entry.checked_add(code_bytes)?;
        let mut protected = Vec::new();
        for (address, length) in [
            (code.start, code_bytes),
            (return_to, 4),
            (stack.start, stack.end - stack.start),
        ] {
            reserve_span(mem, &mut protected, address, length)?;
        }
        if !matches!(
            operation,
            AlarmOperation::CancelInternal | AlarmOperation::ReadAdjustedClock
        ) {
            if alarm == 0 {
                return None;
            }
            reserve_span(mem, &mut protected, alarm, ALARM_BYTES)?;
        }
        let queue = match operation {
            AlarmOperation::Cancel if word(mem, alarm)? == 0 => {
                QueuePlan::Ready(QueueMutation::default())
            }
            AlarmOperation::Cancel => {
                QueuePlan::Ready(cancel_stores(mem, &mut protected, cpu.gpr[13], alarm)?)
            }
            AlarmOperation::CancelInternal => {
                prepare_cancel_internal(mem, &mut protected, cpu.gpr[13], alarm)?
            }
            AlarmOperation::Insert => prepare_insert(mem, &mut protected, cpu, alarm)?,
            AlarmOperation::ReadAdjustedClock => {
                reserve_span(mem, &mut protected, CLOCK_OFFSET, 8)?;
                // Validate helper aliases against live RAM before making the
                // shadow copy used by the existing clock verifier.
                let mut spans = protected.clone();
                for (helper, bytes) in [
                    (DISABLE_ENTRY, 20),
                    (TIME_BASE_ENTRY, TIME_BASE_RETURN_OFFSET + 4),
                    (RESTORE_ENTRY, 36),
                ] {
                    reserve_span(mem, &mut spans, helper, bytes)?;
                }
                QueuePlan::ReadAdjustedClock
            }
            AlarmOperation::SetOneShot | AlarmOperation::SetPeriodic => {
                let time = pair(cpu.gpr[5], cpu.gpr[6]);
                let (period, handler) = if operation == AlarmOperation::SetPeriodic {
                    let period = pair(cpu.gpr[7], cpu.gpr[8]);
                    if !(1..=i64::MAX as u64).contains(&period) {
                        return None;
                    }
                    (Some(period), cpu.gpr[9])
                } else {
                    (None, cpu.gpr[7])
                };
                if time > i64::MAX as u64 || handler == 0 || word(mem, alarm)? != 0 {
                    return None;
                }
                reserve_span(mem, &mut protected, handler, 4)?;
                reserve_span(mem, &mut protected, cpu.gpr[13].checked_sub(SDA_HEAD)?, 8)?;
                reserve_span(mem, &mut protected, INSERT_ENTRY, INSERT_BYTES)?;
                QueuePlan::Setup(AlarmSetup {
                    time,
                    period,
                    handler,
                })
            }
        };
        Some(Self {
            operation,
            code,
            stack,
            protected,
            queue,
        })
    }

    pub(super) fn terminal_bound(&self) -> u32 {
        self.code.end - 4
    }

    /// Confirms the taken PPC path, each store and the optional DEC rearm
    /// against the host queue mutation and timer calculation.
    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        observed: impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        let (initial_lr, initial_gpr, initial_msr) = (cpu.lr, cpu.gpr, cpu.msr);
        let cancelling = self.operation == AlarmOperation::Cancel;
        let (mut queue, mut periodic) = match &self.queue {
            QueuePlan::Ready(queue) => (queue.clone(), None),
            QueuePlan::Periodic { start, period } => {
                (QueueMutation::default(), Some((*start, *period)))
            }
            QueuePlan::Setup(setup) => {
                return self.verify_setup(cpu, mem, end, setup, &observed);
            }
            QueuePlan::CancelInternal { reads, target } => {
                return self.verify_cancel_internal(cpu, mem, end, reads, *target, &observed);
            }
            QueuePlan::ReadAdjustedClock => {
                let mut scope = Some(ClockScope {
                    entry: self.code.start,
                    stack: self.stack.clone(),
                    standalone: true,
                });
                let mut protected = self.protected.clone();
                let mut stores = Vec::new();
                verify_clock(
                    cpu,
                    mem,
                    end,
                    &mut protected,
                    &mut scope,
                    &mut stores,
                    &observed,
                )?;
                return Some(stores);
            }
        };
        let periodic_insert = periodic.is_some();
        let mut interrupts = u8::from(!cancelling);
        let mut rearm = queue.rearm.map_or(Rearm::None, Rearm::Deadline);
        let mut division = None;
        let mut wrote_queue = false;
        let mut stores = Vec::new();
        let mut protected = self.protected.clone();
        let mut clock = None;
        while self.code.contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                _ if plain(instruction) || (periodic_insert && arithmetic(instruction)) => {}
                18 if instruction & 3 == 1 => {
                    cpu.step(mem).ok()?;
                    match (interrupts, &rearm) {
                        (0, _) => {
                            run_interrupt(
                                InterruptMask::Disable,
                                cpu,
                                mem,
                                end,
                                &protected,
                                &observed,
                            )?;
                            interrupts = 1;
                        }
                        (1, _) if periodic.is_some() && cpu.gpr[1] == self.stack.start => {
                            let (start, period) = periodic.take()?;
                            let now = verify_clock(
                                cpu,
                                mem,
                                end,
                                &mut protected,
                                &mut clock,
                                &mut stores,
                                &observed,
                            )?;
                            if now > i64::MAX as u64 {
                                return None;
                            }
                            let deadline = periodic_deadline(now, start, period)?;
                            if deadline > i64::MAX as u64 {
                                return None;
                            }
                            if now > start {
                                division = Some((now - start, period));
                            }
                            queue = insert_stores(
                                mem,
                                &mut protected,
                                initial_gpr[13],
                                initial_gpr[3],
                                initial_gpr[7],
                                deadline,
                            )?;
                            rearm = queue.rearm.map_or(Rearm::None, Rearm::Deadline);
                        }
                        (1, _) if !wrote_queue && division.is_some() => {
                            let (elapsed, period) = division.take()?;
                            verify_division(cpu, mem, end, &protected, &observed, elapsed, period)?;
                        }
                        (1, Rearm::Deadline(deadline))
                            if queue.stores.len() == usize::from(cancelling)
                                && cpu.msr & MSR_EE == 0
                                && cpu.gpr[1] == self.stack.start =>
                        {
                            let now = verify_clock(
                                cpu,
                                mem,
                                end,
                                &mut protected,
                                &mut clock,
                                &mut stores,
                                &observed,
                            )?;
                            let delta = deadline.wrapping_sub(now) as i64;
                            rearm = Rearm::Ticks(delta.clamp(0, i32::MAX as i64) as u32);
                        }
                        (1, Rearm::Ticks(ticks))
                            if cpu.gpr[3] == *ticks && cpu.msr & MSR_EE == 0 =>
                        {
                            let blr =
                                exact_leaf(mem, cpu.pc, &SET_DECREMENTER, &protected, &observed)?;
                            run_leaf(cpu, mem, end, blr, SET_DECREMENTER.len() as u64)?;
                            rearm = Rearm::Complete;
                        }
                        (1, Rearm::None | Rearm::Complete)
                            if cancelling
                                && queue.stores.is_empty()
                                && cpu.gpr[3] == u32::from(initial_msr & MSR_EE != 0) =>
                        {
                            run_interrupt(
                                InterruptMask::Restore,
                                cpu,
                                mem,
                                end,
                                &protected,
                                &observed,
                            )?;
                            interrupts = 2;
                        }
                        _ => return None,
                    }
                    if cpu.pc != pc + 4 {
                        return None;
                    }
                    continue;
                }
                32 | 36 | 37 => {
                    let address = word_address(cpu, mem, instruction)?;
                    if opcode != 32 {
                        let source = (instruction >> 21) as usize & 31;
                        let actual = (address, cpu.gpr[source]);
                        if opcode == 37 && pc != self.code.start {
                            return None;
                        }
                        if self.stack.contains(&address) {
                            stores.push(actual);
                        } else {
                            if interrupts != 1 || cpu.msr & MSR_EE != 0 {
                                return None;
                            }
                            if cancelling {
                                if matches!(rearm, Rearm::Ticks(_))
                                    || (matches!(rearm, Rearm::Deadline(_))
                                        && queue.stores.len() == 1)
                                    || queue.stores.first() != Some(&actual)
                                {
                                    return None;
                                }
                                stores.push(queue.stores.remove(0));
                            } else if let Some(index) =
                                queue.stores.iter().position(|&expected| actual == expected)
                            {
                                stores.push(queue.stores.swap_remove(index));
                                wrote_queue = true;
                            } else if matches!(rearm, Rearm::Deadline(_))
                                && queue.extra_tail_store == Some(actual)
                            {
                                stores.push(queue.extra_tail_store.take()?);
                            } else {
                                return None;
                            }
                        }
                    }
                }
                19 if instruction == BLR => {
                    if interrupts != 1 + u8::from(cancelling)
                        || periodic.is_some()
                        || !queue.stores.is_empty()
                        || !matches!(rearm, Rearm::None | Rearm::Complete)
                        || cpu.lr != initial_lr
                        || cpu.gpr[1..3] != initial_gpr[1..3]
                        || cpu.gpr[13..] != initial_gpr[13..]
                        || cpu.msr != initial_msr
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return (cpu.cycles < end).then_some(stores);
                }
                _ => return None,
            }
            cpu.step(mem).ok()?;
            // Only insertion traverses the list in a loop. The slice budget
            // bounds steps through the body even when its code was modified.
            if cancelling && cpu.pc <= pc {
                return None;
            }
        }
        None
    }

    /// Retires the masked list walk up to the first original cancellation.
    /// The guest keeps the prefetched next link, performs the cancellation
    /// and owns the rest of the loop.
    fn verify_cancel_internal(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        reads: &[u32],
        target: Option<u32>,
        observed: &impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        let (lr, gpr, msr) = (cpu.lr, cpu.gpr, cpu.msr);
        let mut remaining_reads = reads.iter().copied();
        let mut stores = Vec::new();
        let mut calls = 0;
        while self.code.contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            match instruction >> 26 {
                _ if plain(instruction) => {}
                18 if instruction & 3 == 1 && cpu.gpr[1] == self.stack.start => {
                    cpu.step(mem).ok()?;
                    match (calls, cpu.pc) {
                        (0, DISABLE_ENTRY) => {
                            run_interrupt(
                                InterruptMask::Disable,
                                cpu,
                                mem,
                                end,
                                &self.protected,
                                observed,
                            )?;
                            if cpu.msr != msr & !MSR_EE {
                                return None;
                            }
                        }
                        (1, CANCEL_ENTRY)
                            if cpu.msr == msr & !MSR_EE
                                && target == Some(cpu.gpr[3])
                                && remaining_reads.next().is_none() =>
                        {
                            return (cpu.cycles < end).then_some(stores);
                        }
                        (1, RESTORE_ENTRY)
                            if target.is_none()
                                && cpu.msr == msr & !MSR_EE
                                && cpu.gpr[3] == u32::from(msr & MSR_EE != 0)
                                && remaining_reads.next().is_none() =>
                        {
                            run_interrupt(
                                InterruptMask::Restore,
                                cpu,
                                mem,
                                end,
                                &self.protected,
                                observed,
                            )?;
                            if cpu.msr != msr {
                                return None;
                            }
                        }
                        _ => return None,
                    }
                    if cpu.pc != pc + 4 {
                        return None;
                    }
                    calls += 1;
                    continue;
                }
                32 => {
                    let address = word_address(cpu, mem, instruction)?;
                    if !self.stack.contains(&address)
                        && (calls != 1 || remaining_reads.next() != Some(address))
                    {
                        return None;
                    }
                }
                46 => {
                    let address = word_address(cpu, mem, instruction)?;
                    let words = 32 - ((instruction >> 21) & 31);
                    if !self.stack.contains(&address)
                        || address.checked_add(4 * words)? > self.stack.end
                    {
                        return None;
                    }
                }
                opcode @ (36 | 37 | 47) => {
                    if opcode == 37 && pc != self.code.start {
                        return None;
                    }
                    let address = word_address(cpu, mem, instruction)?;
                    append_stack_stores(cpu, instruction, address, &self.stack, &mut stores)?;
                }
                19 if instruction == BLR && calls == 2 => {
                    if cpu.lr != lr || cpu.gpr[1..3] != gpr[1..3] || cpu.gpr[13..] != gpr[13..] {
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

    /// Retires the public wrapper's original handoff under masked interrupts.
    fn verify_setup(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        setup: &AlarmSetup,
        observed: &impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        let (alarm, sda, msr) = (cpu.gpr[3], cpu.gpr[13], cpu.msr);
        let period = setup.period.unwrap_or(0);
        let mut pending = vec![
            (alarm + PERIOD, (period >> 32) as u32),
            (alarm + PERIOD + 4, period as u32),
        ];
        let mut stores = Vec::new();
        let mut protected = self.protected.clone();
        let mut clock = None;
        let mut deadline = None;
        let mut converted_low = None;
        let mut saved_gprs = false;
        let mut calls = 0;
        while self.code.contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            match instruction >> 26 {
                _ if plain(instruction) => {}
                18 if instruction & 3 == 1 && cpu.gpr[1] == self.stack.start => {
                    cpu.step(mem).ok()?;
                    if calls == 0
                        && setup.period.is_some()
                        && !saved_gprs
                        && cpu.pc == SAVE_GPRS_ENTRY
                    {
                        let top = self.stack.end.checked_sub(8)?;
                        let first = top.checked_sub(24)?;
                        if cpu.gpr[11] != top || first < self.stack.start + 8 {
                            return None;
                        }
                        let blr = exact_leaf(mem, cpu.pc, &SAVE_GPRS, &protected, observed)?;
                        stores.extend((26..32).map(|r| (first + 4 * (r as u32 - 26), cpu.gpr[r])));
                        run_leaf(cpu, mem, end, blr, SAVE_GPRS.len() as u64)?;
                        if cpu.pc != pc + 4 {
                            return None;
                        }
                        saved_gprs = true;
                        continue;
                    }
                    match calls {
                        0 => run_interrupt(
                            InterruptMask::Disable,
                            cpu,
                            mem,
                            end,
                            &protected,
                            observed,
                        )?,
                        1 if pending.is_empty() => {
                            if setup.period.is_some() {
                                let start = verify_system_time(
                                    cpu,
                                    mem,
                                    end,
                                    setup.time,
                                    &mut protected,
                                    &mut stores,
                                    observed,
                                )?;
                                pending.extend([
                                    (alarm + START, (start >> 32) as u32),
                                    (alarm + START + 4, start as u32),
                                ]);
                                converted_low = Some(start as u32);
                                deadline = Some(0);
                            } else {
                                let now = verify_clock(
                                    cpu,
                                    mem,
                                    end,
                                    &mut protected,
                                    &mut clock,
                                    &mut stores,
                                    observed,
                                )?;
                                let fire = now.checked_add(setup.time)?;
                                if fire > i64::MAX as u64 {
                                    return None;
                                }
                                deadline = Some(fire);
                            }
                        }
                        2 => {
                            return (cpu.pc == INSERT_ENTRY
                                && pending.is_empty()
                                && cpu.gpr[3] == alarm
                                && converted_low.is_none_or(|low| cpu.gpr[4] == low)
                                && cpu.gpr[7] == setup.handler
                                && cpu.gpr[13] == sda
                                && Some(pair(cpu.gpr[5], cpu.gpr[6])) == deadline
                                && cpu.msr == msr & !MSR_EE
                                && cpu.cycles < end)
                                .then_some(stores);
                        }
                        _ => return None,
                    }
                    if cpu.pc != pc + 4 {
                        return None;
                    }
                    calls += 1;
                    continue;
                }
                32 if self.stack.contains(&word_address(cpu, mem, instruction)?) => {}
                opcode @ (36 | 37 | 47) => {
                    let address = word_address(cpu, mem, instruction)?;
                    if opcode == 37 && pc != self.code.start {
                        return None;
                    }
                    if self.stack.contains(&address) {
                        append_stack_stores(cpu, instruction, address, &self.stack, &mut stores)?;
                    } else {
                        if opcode != 36 || !matches!(calls, 1 | 2) || cpu.msr & MSR_EE != 0 {
                            return None;
                        }
                        let source = (instruction >> 21) as usize & 31;
                        let actual = (address, cpu.gpr[source]);
                        let index = pending.iter().position(|&store| store == actual)?;
                        stores.push(pending.swap_remove(index));
                    }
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

/// Checks the SDK conversion of a raw start against the cached OS offset.
fn verify_system_time(
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    raw_start: u64,
    protected: &mut Vec<Range<usize>>,
    stores: &mut Vec<Store>,
    observed: &impl Fn(u32, u32) -> bool,
) -> Option<u64> {
    if cpu.pc != SYSTEM_TIME_ENTRY || cpu.msr & MSR_EE != 0 || register_pair(cpu) != raw_start {
        return None;
    }
    let code = SYSTEM_TIME_ENTRY..SYSTEM_TIME_ENTRY + SYSTEM_TIME_BYTES;
    let (lr, gpr, msr) = (cpu.lr, cpu.gpr, cpu.msr);
    let stack = stack_frame(mem, code.start, cpu.gpr[1])?;
    if observed(code.start, code.end - 4) {
        return None;
    }
    reserve_span(mem, protected, code.start, SYSTEM_TIME_BYTES)?;
    reserve_span(mem, protected, stack.start, gpr[1] - stack.start)?;
    reserve_span(mem, protected, CLOCK_OFFSET, 8)?;
    let start = raw_start.checked_add(double_word(mem, CLOCK_OFFSET)?)?;
    if start > i64::MAX as u64 {
        return None;
    }

    let mut calls = 0;
    let mut offset_reads = 0;
    while code.contains(&cpu.pc) && cpu.cycles < end {
        let pc = cpu.pc;
        let instruction = word(mem, pc)?;
        match instruction >> 26 {
            _ if plain(instruction) => {}
            18 if instruction & 3 == 1 && cpu.gpr[1] == stack.start => {
                cpu.step(mem).ok()?;
                match calls {
                    0 => run_interrupt(InterruptMask::Disable, cpu, mem, end, protected, observed)?,
                    1 if offset_reads == 3 && cpu.gpr[3] == 0 => {
                        run_interrupt(InterruptMask::Restore, cpu, mem, end, protected, observed)?;
                    }
                    _ => return None,
                }
                if cpu.pc != pc + 4 {
                    return None;
                }
                calls += 1;
                continue;
            }
            32 => {
                let address = word_address(cpu, mem, instruction)?;
                if !stack.contains(&address) {
                    if calls != 1 || !(CLOCK_OFFSET..CLOCK_OFFSET + 8).contains(&address) {
                        return None;
                    }
                    offset_reads |= 1 << ((address - CLOCK_OFFSET) / 4);
                }
            }
            46 => {
                let address = word_address(cpu, mem, instruction)?;
                let registers = 32 - ((instruction >> 21) & 31);
                if !stack.contains(&address) || address.checked_add(4 * registers)? > stack.end {
                    return None;
                }
            }
            opcode @ (36 | 37 | 47) => {
                let address = word_address(cpu, mem, instruction)?;
                if opcode == 37 && pc != code.start {
                    return None;
                }
                append_stack_stores(cpu, instruction, address, &stack, stores)?;
            }
            19 if instruction == BLR => {
                if calls != 2
                    || register_pair(cpu) != start
                    || cpu.lr != lr
                    || cpu.gpr[1..3] != gpr[1..3]
                    || cpu.gpr[13..] != gpr[13..]
                    || cpu.msr != msr
                {
                    return None;
                }
                cpu.step(mem).ok()?;
                return (cpu.cycles < end).then_some(start);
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

fn append_stack_stores(
    cpu: &Cpu,
    instruction: u32,
    address: u32,
    stack: &Range<u32>,
    stores: &mut Vec<Store>,
) -> Option<()> {
    let first = (instruction >> 21) as usize & 31;
    let count = if instruction >> 26 == 47 {
        32 - first
    } else {
        1
    };
    if !stack.contains(&address) || address.checked_add(4 * count as u32)? > stack.end {
        return None;
    }
    stores.extend((0..count).map(|i| (address + 4 * i as u32, cpu.gpr[first + i])));
    Some(())
}

fn verify_clock(
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    protected: &mut Vec<Range<usize>>,
    scope: &mut Option<ClockScope>,
    stores: &mut Vec<Store>,
    observed: &impl Fn(u32, u32) -> bool,
) -> Option<u64> {
    let entry = cpu.pc;
    let code = entry..entry.checked_add(CLOCK_BYTES)?;
    let (lr, gpr, msr) = (cpu.lr, cpu.gpr, cpu.msr);
    let stack = stack_frame(mem, entry, gpr[1])?;
    let standalone = scope.as_ref().is_some_and(|clock| clock.standalone);
    // The standalone caller already checked the wrapper's observed range.
    if !standalone && observed(entry, code.end - 4) {
        return None;
    }
    let current = ClockScope {
        entry,
        stack: stack.clone(),
        standalone,
    };
    if let Some(previous) = scope {
        if *previous != current {
            return None;
        }
    } else {
        reserve_span(mem, protected, entry, CLOCK_BYTES)?;
        // The nested frame borrows its caller's linkage area above r1.
        reserve_span(mem, protected, stack.start, gpr[1] - stack.start)?;
        reserve_span(mem, protected, CLOCK_OFFSET, 8)?;
        *scope = Some(current);
    }
    let offset = double_word(mem, CLOCK_OFFSET)?;
    let interrupt_level = u32::from(standalone && msr & MSR_EE != 0);
    let mut calls = 0;
    let mut offset_reads = 0;
    let mut sampled = None;
    while code.contains(&cpu.pc) && cpu.cycles < end {
        let pc = cpu.pc;
        let instruction = word(mem, pc)?;
        match instruction >> 26 {
            _ if plain(instruction) => {}
            18 if instruction & 3 == 1 => {
                cpu.step(mem).ok()?;
                if standalone
                    && (cpu.gpr[1] != stack.start
                        || [DISABLE_ENTRY, TIME_BASE_ENTRY, RESTORE_ENTRY].get(calls)
                            != Some(&cpu.pc))
                {
                    return None;
                }
                match calls {
                    0 => run_interrupt(InterruptMask::Disable, cpu, mem, end, protected, observed)?,
                    1 => sampled = Some(read_time_base(cpu, mem, end, protected, observed)?),
                    2 if offset_reads == 3 && cpu.gpr[3] == interrupt_level => {
                        run_interrupt(InterruptMask::Restore, cpu, mem, end, protected, observed)?;
                    }
                    _ => return None,
                }
                if cpu.pc != pc + 4 {
                    return None;
                }
                if standalone
                    && calls == 0
                    && (cpu.msr != msr & !MSR_EE || cpu.gpr[3] != interrupt_level)
                {
                    return None;
                }
                calls += 1;
                continue;
            }
            32 => {
                let address = word_address(cpu, mem, instruction)?;
                if !stack.contains(&address) {
                    if calls != 2 || !(CLOCK_OFFSET..CLOCK_OFFSET + 8).contains(&address) {
                        return None;
                    }
                    let bit = 1 << ((address - CLOCK_OFFSET) / 4);
                    if standalone && offset_reads & bit != 0 {
                        return None;
                    }
                    offset_reads |= bit;
                }
            }
            36 | 37 => {
                let address = word_address(cpu, mem, instruction)?;
                if !stack.contains(&address) || (instruction >> 26 == 37 && pc != entry) {
                    return None;
                }
                let source = (instruction >> 21) as usize & 31;
                stores.push((address, cpu.gpr[source]));
            }
            19 if instruction == BLR => {
                let now = sampled?.wrapping_add(offset);
                if calls != 3
                    || register_pair(cpu) != now
                    || cpu.lr != lr
                    || cpu.gpr[1..3] != gpr[1..3]
                    || cpu.gpr[13..] != gpr[13..]
                    || cpu.msr != msr
                {
                    return None;
                }
                cpu.step(mem).ok()?;
                return (cpu.cycles < end).then_some(now);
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

fn verify_division(
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    protected: &[Range<usize>],
    observed: &impl Fn(u32, u32) -> bool,
    elapsed: u64,
    period: u64,
) -> Option<()> {
    let (lr, gpr) = (cpu.lr, cpu.gpr);
    if register_pair(cpu) != elapsed || pair(gpr[5], gpr[6]) != period {
        return None;
    }
    let bounds = cpu.pc..cpu.pc.checked_add(DIVISION_BYTES)?;
    let mut last = bounds.start;
    while bounds.contains(&cpu.pc) && cpu.cycles.checked_add(1)? < end {
        last = last.max(cpu.pc);
        let word = word(mem, cpu.pc)?;
        if word == BLR {
            unseen_leaf(mem, bounds.start, last, protected, observed)?;
            if register_pair(cpu) != elapsed / period
                || cpu.lr != lr
                || cpu.gpr[1..3] != gpr[1..3]
                || cpu.gpr[13..] != gpr[13..]
            {
                return None;
            }
            return cpu.step(mem).ok();
        }
        // The SDK's signed and unsigned division helpers operate only on
        // registers. The guest supplies all scratch, branch and timing effects.
        if !plain(word) && !arithmetic(word) {
            return None;
        }
        cpu.step(mem).ok()?;
    }
    None
}

fn read_time_base(
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    protected: &[Range<usize>],
    observed: &impl Fn(u32, u32) -> bool,
) -> Option<u64> {
    let blr = exact_leaf(mem, cpu.pc, &READ_TIME_BASE, protected, observed)?;
    // The exact loop reads TBU twice and retries once if TBL crossed a wrap.
    for _ in 0..11 {
        if cpu.cycles.checked_add(1)? >= end {
            return None;
        }
        let returning = cpu.pc == blr;
        cpu.step(mem).ok()?;
        if returning {
            return Some(register_pair(cpu));
        }
    }
    None
}

pub(super) fn run_interrupt(
    operation: InterruptMask,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    protected: &[Range<usize>],
    observed: &impl Fn(u32, u32) -> bool,
) -> Option<()> {
    let entry = cpu.pc;
    let helper = operation.check(mem, entry, cpu)?;
    unseen_leaf(mem, entry, helper.blr, protected, observed)?;
    run_leaf(cpu, mem, end, helper.blr, helper.cycles)
}

fn run_leaf(cpu: &mut Cpu, mem: &mut Mem, end: u64, blr: u32, cycles: u64) -> Option<()> {
    (cpu.cycles.checked_add(cycles)? < end && crate::run_through(cpu, mem, blr, cycles))
        .then_some(())
}

fn exact_leaf(
    mem: &Mem,
    entry: u32,
    instructions: &[u32],
    protected: &[Range<usize>],
    observed: &impl Fn(u32, u32) -> bool,
) -> Option<u32> {
    let blr = entry.checked_add((instructions.len() as u32 - 1) * 4)?;
    unseen_leaf(mem, entry, blr, protected, observed)?;
    for (address, instruction) in (entry..=blr).step_by(4).zip(instructions) {
        if word(mem, address)? != *instruction {
            return None;
        }
    }
    Some(blr)
}

pub(super) fn unseen_leaf(
    mem: &Mem,
    entry: u32,
    blr: u32,
    protected: &[Range<usize>],
    observed: &impl Fn(u32, u32) -> bool,
) -> Option<()> {
    let code = span(mem, entry, blr.checked_sub(entry)? + 4)?;
    (!observed(entry, blr) && protected.iter().all(|other| !overlaps(other, &code))).then_some(())
}

pub(super) fn plain(instruction: u32) -> bool {
    match instruction >> 26 {
        8 | 10..=15 | 20 | 21 | 23..=29 => true, // integer and condition register operations
        16 | 18 => instruction & 3 == 0,         // relative branches
        31 => {
            matches!(
                (instruction >> 1) & 0x3ff,
                0 | 8 | 10 | 32 | 136 | 138 | 444
            ) || matches!(instruction & 0xfc1f_ffff, 0x7c08_02a6 | 0x7c08_03a6)
        }
        _ => false,
    }
}

pub(super) fn arithmetic(instruction: u32) -> bool {
    match instruction >> 26 {
        7 => true, // mulli
        31 => {
            matches!(
                (instruction >> 1) & 0x3ff,
                11 | 24
                    | 26
                    | 28
                    | 40
                    | 60
                    | 75
                    | 104
                    | 124
                    | 200
                    | 202
                    | 232
                    | 234
                    | 235
                    | 266
                    | 284
                    | 316
                    | 412
                    | 459
                    | 476
                    | 491
                    | 536
                    | 792
                    | 824
            ) || matches!(
                instruction & 0xfc1f_ffff,
                0x7c01_02a6 | 0x7c01_03a6 | 0x7c09_02a6 | 0x7c09_03a6 // XER or CTR
            )
        }
        _ => false,
    }
}

fn word_address(cpu: &Cpu, mem: &Mem, instruction: u32) -> Option<u32> {
    let base = (instruction >> 16) as usize & 31;
    let address =
        (if base == 0 { 0 } else { cpu.gpr[base] }).wrapping_add_signed(instruction as i16 as i32);
    (address & 3 == 0 && mem.ram(address, 4).is_some()).then_some(address)
}

fn prepare_cancel_internal(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    sda: u32,
    owner: u32,
) -> Option<QueuePlan> {
    let queue = sda.checked_sub(SDA_HEAD)?;
    reserve_span(mem, protected, queue, 8)?;
    reserve_span(mem, protected, CANCEL_ENTRY, CANCEL_BYTES)?;
    let (mut node, tail) = (word(mem, queue)?, word(mem, queue.checked_add(4)?)?);
    let mut reads = vec![queue];
    let (mut previous, mut target) = (0, None);
    for _ in 0..64 {
        if node == 0 {
            break;
        }
        reserve_span(mem, protected, node, ALARM_BYTES)?;
        if word(mem, node)? == 0 || word(mem, node.checked_add(PREV)?)? != previous {
            return None;
        }
        let next_word = node.checked_add(NEXT)?;
        if target.is_none() {
            let tag_word = node.checked_add(TAG)?;
            reads.extend([next_word, tag_word]);
            if word(mem, tag_word)? == u32::MAX {
                let owner_word = node.checked_add(INTERNAL_OWNER)?;
                reads.push(owner_word);
                if word(mem, owner_word)? == owner {
                    target = Some(node);
                }
            }
        }
        (previous, node) = (node, word(mem, next_word)?);
    }
    (node == 0 && previous == tail).then_some(QueuePlan::CancelInternal { reads, target })
}

/// Keeps the nested alarm walk's frame and queue disjoint from outer state.
pub(super) fn reserve_nested_internal_cancel(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    caller_sp: u32,
    sda: u32,
    owner: u32,
    allow_nonempty: bool,
) -> Option<()> {
    let queue = sda.checked_sub(SDA_HEAD)?;
    let stack = stack_frame(mem, CANCEL_INTERNAL_ENTRY, caller_sp)?;
    for (address, bytes) in [
        (stack.start, caller_sp - stack.start),
        (CANCEL_INTERNAL_ENTRY, CANCEL_INTERNAL_BYTES),
        (DISABLE_ENTRY, 20),
        (RESTORE_ENTRY, 36),
    ] {
        reserve_span(mem, protected, address, bytes)?;
    }
    if allow_nonempty && word(mem, queue)? != 0 {
        prepare_cancel_internal(mem, protected, sda, owner)?;
        return Some(());
    }
    reserve_span(mem, protected, queue, 8)?;
    (double_word(mem, queue)? == 0).then_some(())
}

/// Verifies the nested alarm walk and reports a handoff to guest cancellation.
pub(super) fn verify_nested_internal_cancel(
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    observed: &impl Fn(u32, u32) -> bool,
) -> Option<(Vec<Store>, bool)> {
    if cpu.pc != CANCEL_INTERNAL_ENTRY || observed(cpu.pc, cpu.pc + CANCEL_INTERNAL_BYTES - 4) {
        return None;
    }
    let alarm = AlarmMutation::check(AlarmOperation::CancelInternal, mem, cpu.pc, cpu)?;
    let QueuePlan::CancelInternal { reads, target } = &alarm.queue else {
        return None;
    };
    let stores = alarm.verify_cancel_internal(cpu, mem, end, reads, *target, observed)?;
    Some((stores, target.is_some()))
}

pub(super) fn stack_frame(mem: &Mem, entry: u32, sp: u32) -> Option<Range<u32>> {
    let first = word(mem, entry)?;
    let size = -(first as i16 as i32);
    if first >> 16 != 0x9421 || !(8..=64).contains(&size) || size & 7 != 0 {
        return None;
    }
    Some(sp.checked_sub(size as u32)?..sp.checked_add(8)?)
}

fn cancel_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    sda: u32,
    alarm: u32,
) -> Option<QueueMutation> {
    let queue = sda.checked_sub(SDA_HEAD)?;
    let tail_word = queue.checked_add(4)?;
    reserve_span(mem, protected, queue, 8)?;
    let (head, tail) = (word(mem, queue)?, word(mem, tail_word)?);
    let (prev, next) = (word(mem, alarm + PREV)?, word(mem, alarm + NEXT)?);
    if !contains_alarm(mem, head, tail, alarm)? {
        return None;
    }
    for node in [prev, next].into_iter().filter(|&node| node != 0) {
        reserve_span(mem, protected, node, ALARM_BYTES)?;
    }
    let successor_link = if next == 0 { tail_word } else { next + PREV };
    let predecessor_link = if prev == 0 { queue } else { prev + NEXT };
    let rearm = if prev == 0 && next != 0 {
        Some(double_word(mem, next + DEADLINE)?)
    } else {
        None
    };
    Some(QueueMutation {
        stores: vec![(successor_link, prev), (predecessor_link, next), (alarm, 0)],
        rearm,
        extra_tail_store: None,
    })
}

fn prepare_insert(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    cpu: &Cpu,
    alarm: u32,
) -> Option<QueuePlan> {
    let deadline = pair(cpu.gpr[5], cpu.gpr[6]);
    let handler = cpu.gpr[7];
    if cpu.msr & MSR_EE != 0 || deadline > i64::MAX as u64 || handler == 0 || word(mem, alarm)? != 0
    {
        return None;
    }
    reserve_span(mem, protected, handler, 4)?;
    let period = double_word(mem, alarm + PERIOD)?;
    if period == 0 {
        return Some(QueuePlan::Ready(insert_stores(
            mem,
            protected,
            cpu.gpr[13],
            alarm,
            handler,
            deadline,
        )?));
    }
    let start = double_word(mem, alarm + START)?;
    // OSSetPeriodicAlarm and the DEC exception both enter with zero absolute
    // deadline words. The SDK clock and deadline must stay in the nonnegative
    // range of signed arithmetic.
    (deadline == 0 && period <= i64::MAX as u64 && start <= i64::MAX as u64)
        .then_some(QueuePlan::Periodic { start, period })
}

fn insert_stores(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    sda: u32,
    alarm: u32,
    handler: u32,
    deadline: u64,
) -> Option<QueueMutation> {
    let head_slot = sda.checked_sub(SDA_HEAD)?;
    let tail_slot = head_slot.checked_add(4)?;
    reserve_span(mem, protected, head_slot, 8)?;
    let (mut node, tail) = (word(mem, head_slot)?, word(mem, tail_slot)?);
    let (mut previous, mut previous_deadline) = (0, 0);
    let mut before = None;
    for _ in 0..64 {
        if node == 0 {
            break;
        }
        // Reserving the whole record also rejects cycles and mirrored aliases.
        reserve_span(mem, protected, node, ALARM_BYTES)?;
        let fire = double_word(mem, node + DEADLINE)?;
        if word(mem, node)? == 0
            || word(mem, node + PREV)? != previous
            || fire < previous_deadline
            || fire > i64::MAX as u64
        {
            return None;
        }
        if fire > deadline && before.is_none() {
            before = Some((previous, node));
        }
        (previous, previous_deadline) = (node, fire);
        node = word(mem, node + NEXT)?;
    }
    if node != 0 || previous != tail {
        return None;
    }
    let (prev, next) = before.unwrap_or((tail, 0));
    let successor_link = if next == 0 { tail_slot } else { next + PREV };
    let predecessor_link = if prev == 0 { head_slot } else { prev + NEXT };
    Some(QueueMutation {
        stores: vec![
            (alarm, handler),
            (alarm + DEADLINE, (deadline >> 32) as u32),
            (alarm + DEADLINE + 4, deadline as u32),
            (alarm + PREV, prev),
            (alarm + NEXT, next),
            (successor_link, alarm),
            (predecessor_link, alarm),
        ],
        rearm: (prev == 0).then_some(deadline),
        // The source assigns tail twice when inserting into an empty queue.
        extra_tail_store: (tail == 0).then_some((tail_slot, alarm)),
    })
}

fn contains_alarm(mem: &Mem, head: u32, tail: u32, alarm: u32) -> Option<bool> {
    let (mut node, mut prev, mut found) = (head, 0, false);
    for _ in 0..64 {
        if node == 0 || node & 3 != 0 {
            return None;
        }
        // Keep the field offsets in the same RAM bank as the node.
        mem.ram(node, ALARM_BYTES as usize)?;
        if word(mem, node)? == 0 || word(mem, node + PREV)? != prev {
            return None;
        }
        let next = word(mem, node + NEXT)?;
        found |= node == alarm;
        if next == 0 {
            return Some(found && node == tail);
        }
        (prev, node) = (node, next);
    }
    None
}

pub(super) fn word(mem: &Mem, address: u32) -> Option<u32> {
    Some(u32::from_be_bytes(mem.ram(address, 4)?.try_into().unwrap()))
}

fn double_word(mem: &Mem, address: u32) -> Option<u64> {
    Some(u64::from_be_bytes(mem.ram(address, 8)?.try_into().unwrap()))
}

fn register_pair(cpu: &Cpu) -> u64 {
    pair(cpu.gpr[3], cpu.gpr[4])
}

fn pair(high: u32, low: u32) -> u64 {
    (u64::from(high) << 32) | u64::from(low)
}

fn span(mem: &Mem, address: u32, length: u32) -> Option<Range<usize>> {
    let pointers = mem.ram(address, length as usize)?.as_ptr_range();
    Some(pointers.start.addr()..pointers.end.addr())
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

pub(super) fn reserve_span(
    mem: &Mem,
    protected: &mut Vec<Range<usize>>,
    address: u32,
    length: u32,
) -> Option<()> {
    if address & 3 != 0 {
        return None;
    }
    let range = span(mem, address, length)?;
    if protected.iter().any(|other| overlaps(other, &range)) {
        return None;
    }
    protected.push(range);
    Some(())
}
