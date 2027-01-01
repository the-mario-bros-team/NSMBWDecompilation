//! Checked, profile-guided blocks for the direct Rust execution path.
//!
//! Scoped to the emulation thread so temporary CPUs and nested calls share
//! the same policy. This is host state, never part of a guest snapshot.
//! No borrow of the session survives a call to a memory device or a hook.

use crate::{Cpu, Stop};
use guest_mem::Mem;
use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::{self, Write};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Generated code for one complete decoded block, or one single step.
pub type Run = fn(&mut Cpu, &mut Mem) -> Result<(), Stop>;

/// A checked whole-block implementation. Return the next PC on success.
/// Leave PC and cycles to the dispatcher. A decline must have no effects.
pub type Native = fn(&mut Cpu, &mut Mem) -> Option<u32>;
type Select = fn(u32, &[u32]) -> Option<Native>;
type SelectStep = fn(u32, u32) -> Option<Step>;

/// A verified single instruction outside the generated tables. Operations
/// that can fault or take an exception must use the checked instruction path.
pub enum Step {
    Native(Native),
    Checked(Run),
}

#[derive(Clone, Copy, Default)]
struct Target {
    compiled: Option<Run>,
    native: Option<Native>,
}

/// Matched by exact start, length and words, including relocated code.
pub struct Entry {
    pub pc: u32,
    pub words: &'static [u32],
    pub run: Run,
}

/// Instruction counts exclude the failing instruction on a fault.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    pub compiled: u64,
    pub interpreted: u64,
    pub first_miss: Option<u32>,
}

#[derive(Default)]
struct State {
    id: u64,
    code: HashMap<u32, Vec<(&'static [u32], Target)>>,
    select: Option<Select>,
    step: Option<SelectStep>,
    records: HashMap<TypeId, Box<dyn Any>>,
    native_instructions: u64,
    counts: Option<HashMap<u32, Vec<(Box<[u32]>, u64)>>>,
    strict: bool,
    totals: Totals,
}

/// Side table for decoded slots. Reusing a CPU or a block cache in a new
/// session invalidates both native and compiled bindings.
#[derive(Default)]
pub(crate) struct Bindings {
    session: u64,
    runs: Vec<Option<Target>>,
}

impl Bindings {
    /// Called whenever the decoder replaces a slot, including after a clear.
    #[inline]
    pub(crate) fn invalidate(&mut self, slot: usize) {
        if let Some(run) = self.runs.get_mut(slot) {
            *run = None;
        }
    }

    fn bind(&mut self, id: u64, slot: usize, target: Target) {
        if self.session != id {
            self.runs = vec![None; crate::blocks::SLOTS];
            self.session = id;
        }
        self.runs[slot] = Some(target);
    }
}

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// The guard cannot be moved to another thread or cloned.
#[must_use]
pub struct Session(PhantomData<Rc<()>>);

impl Session {
    /// Install the version's generated shards. Empty code is useful for
    /// collecting a baseline, and must still reject execution in strict mode.
    ///
    /// # Original
    /// Host policy shared by `Cpu::run_block` and `Cpu::step`.
    /// # Confidence
    /// The strict tests cover re-entry, scope exit and changed code.
    pub fn start(shards: &[&'static [Entry]], profile: bool, strict: bool) -> Result<Self, String> {
        Self::install(shards, profile, strict, None, None)
    }

    /// Bind native helpers to generated variants or directly to decoded
    /// blocks missing from the tables. The selector must verify the PC
    /// and every instruction. Single steps retain their exception checks.
    ///
    /// # Original
    /// Host dispatch for the version's direct blocks.
    /// # Confidence
    /// Both paths share the same live-word and cache-generation checks.
    pub fn start_with_native(
        shards: &[&'static [Entry]],
        profile: bool,
        strict: bool,
        select: fn(u32, &[u32]) -> Option<Native>,
    ) -> Result<Self, String> {
        Self::install(shards, profile, strict, Some(select), None)
    }

    /// Also recognize single instructions at unbound addresses. The step
    /// selector must check both the PC and the complete live instruction.
    ///
    /// # Original
    /// Direct dispatch for single-instruction blocks and Cpu::step.
    /// # Confidence
    /// A generated step takes precedence, including on a word mismatch.
    pub fn start_with_native_steps(
        shards: &[&'static [Entry]],
        profile: bool,
        strict: bool,
        select: fn(u32, &[u32]) -> Option<Native>,
        step: fn(u32, u32) -> Option<Step>,
    ) -> Result<Self, String> {
        Self::install(shards, profile, strict, Some(select), Some(step))
    }

    fn install(
        shards: &[&'static [Entry]],
        profile: bool,
        strict: bool,
        select: Option<Select>,
        step: Option<SelectStep>,
    ) -> Result<Self, String> {
        if enabled() {
            return Err("direct CPU session already active".into());
        }
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let mut state = State {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            counts: profile.then(HashMap::new),
            select,
            step,
            strict,
            ..State::default()
        };
        for entry in shards.iter().flat_map(|s| s.iter()) {
            let target = Target {
                compiled: Some(entry.run),
                native: if entry.words.len() > 1 {
                    select.and_then(|select| select(entry.pc, entry.words))
                } else {
                    None
                },
            };
            state
                .code
                .entry(entry.pc)
                .or_default()
                .push((entry.words, target));
        }
        STATE.set(Some(state));
        ACTIVE.set(true);
        Ok(Self(PhantomData))
    }

    /// Includes nested misses even if a higher-level body caught the stop.
    ///
    /// # Original
    /// Host counters for this thread's direct dispatch.
    /// # Confidence
    /// The stop address is latched before a fallback can run.
    pub fn totals(&self) -> Totals {
        STATE.with_borrow(|s| s.as_ref().unwrap().totals)
    }

    /// Instructions retired by native helpers, separate from both totals.
    ///
    /// # Original
    /// Host counters for this thread's direct dispatch.
    /// # Confidence
    /// A declined helper charges only the generated implementation.
    pub fn native_instructions(&self) -> u64 {
        STATE.with_borrow(|s| s.as_ref().unwrap().native_instructions)
    }

    /// A private, versioned input for ppc-recomp. Rows contain only the
    /// interpreted part. Expand a row at pc + 4*i to count individual PCs.
    ///
    /// # Original
    /// Input to `ppc-recomp --direct-profile`.
    /// # Confidence
    /// The split-block test checks a mixed profile byte for byte.
    pub fn write_profile(&self, version: &str, mut out: impl Write) -> io::Result<()> {
        STATE.with_borrow(|s| {
            let state = s.as_ref().unwrap();
            let Some(counts) = &state.counts else {
                return Err(io::Error::other("direct profiling is disabled"));
            };
            writeln!(out, "ppc-direct-v1\t{version}")?;
            let mut rows: Vec<_> = counts
                .iter()
                .flat_map(|(&pc, variants)| {
                    variants.iter().map(move |(words, hits)| (pc, words, hits))
                })
                .collect();
            rows.sort_unstable();
            for (pc, words, hits) in rows {
                write!(out, "{pc:08x}\t{hits}")?;
                for w in words {
                    write!(out, "\t{w:08x}")?;
                }
                writeln!(out)?;
            }
            out.flush()
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        ACTIVE.set(false);
        STATE.set(None);
    }
}

/// An active session must see any helper that would interpret guest code.
///
/// # Original
/// Host execution policy on the current emulation thread.
/// # Confidence
/// The guard sets and clears this flag together with the session state.
#[inline]
pub fn enabled() -> bool {
    ACTIVE.get()
}

/// Use host-owned records scoped to this native session, including its
/// nested calls. The closure must not reenter dispatch or access devices.
/// Native helpers must reconcile guest-visible data before using it.
///
/// # Original
/// Host storage only. A snapshot can replace guest RAM at any time.
/// # Confidence
/// Queue tests exercise guest writes and session exit.
pub fn with_native_state<T: Default + 'static, R>(f: impl FnOnce(&mut T) -> R) -> Option<R> {
    STATE.with_borrow_mut(|s| {
        let state = s.as_mut()?;
        state.select?;
        let records = state
            .records
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::<T>::default());
        Some(f(records.downcast_mut::<T>()?))
    })
}

// Only an unbound slot or single step needs a table lookup. A table
// entry of the same length still requires an exact match, even if the
// selector would otherwise recognize a patch at that address.
fn resolve(
    pc: u32,
    cache: Option<(&mut Bindings, usize)>,
    mut words: impl ExactSizeIterator<Item = u32> + Clone,
) -> Target {
    let (id, target, select) = STATE.with_borrow(|s| {
        let state = s.as_ref().unwrap();
        let mut select = state.select.map(|block| (block, state.step));
        if let Some(entries) = state.code.get(&pc) {
            for &(expected, target) in entries {
                if expected.len() == words.len() {
                    select = None;
                    if words.clone().eq(expected.iter().copied()) {
                        return (state.id, Some(target), None);
                    }
                }
            }
        }
        (state.id, None, select)
    });
    let target = target.unwrap_or_else(|| {
        let step = select.and_then(|(block, step)| match words.len() {
            0 => None,
            1 => step?(pc, words.next()?),
            _ => block(pc, &words.collect::<Vec<_>>()).map(Step::Native),
        });
        let mut target = Target::default();
        match step {
            Some(Step::Checked(run)) => target.compiled = Some(run),
            Some(Step::Native(run)) => target.native = Some(run),
            None => {}
        }
        target
    });
    if let Some((bindings, slot)) = cache {
        bindings.bind(id, slot, target);
    }
    target
}

fn record_interpreted(pc: u32, words: impl Iterator<Item = u32> + Clone, len: usize) {
    STATE.with_borrow_mut(|s| {
        let state = s.as_mut().unwrap();
        state.totals.interpreted += len as u64;
        if let Some(counts) = &mut state.counts {
            let variants = counts.entry(pc).or_default();
            for (seq, hits) in variants.iter_mut() {
                if seq.len() == len && words.clone().take(len).eq(seq.iter().copied()) {
                    *hits += 1;
                    return;
                }
            }
            variants.push((words.take(len).collect(), 1));
        }
    });
}

/// Resolve only after the ordinary cache, stop and FPU checks. A patched
/// instruction or a shorter block at a new hook must get a new decision.
pub(crate) fn dispatch(
    cpu: &mut Cpu,
    mem: &mut Mem,
    cache: Option<(&mut Bindings, usize)>,
    words: impl ExactSizeIterator<Item = u32> + Clone,
    fallback: impl FnOnce(&mut Cpu, &mut Mem) -> Result<(), Stop>,
) -> Result<(), Stop> {
    let pc = cpu.pc;
    // Check the latch even on a cache hit. Sessions
    // without generated code or a native selector can skip resolution.
    let (session, strict) = STATE.with_borrow(|s| {
        let state = s.as_ref().unwrap();
        if let Some(miss) = state.totals.first_miss {
            return Err(Stop::Interpreter { pc: miss });
        }
        let resolve = state.select.is_some() || !state.code.is_empty();
        Ok((resolve.then_some(state.id), state.strict))
    })?;
    let cached = match &cache {
        Some((bindings, slot)) if session == Some(bindings.session) => bindings.runs[*slot],
        _ => None,
    };
    let target = cached.or_else(|| session.map(|_| resolve(pc, cache, words.clone())));
    if let Some(native) = target.and_then(|t| t.native) {
        if let Some(next) = native(cpu, mem) {
            let len = words.len();
            cpu.cia = pc.wrapping_add((len as u32 - 1) * 4);
            cpu.pc = next;
            cpu.cycles += len as u64;
            STATE.with_borrow_mut(|s| {
                s.as_mut().unwrap().native_instructions += len as u64;
            });
            return Ok(());
        }
    }
    let run = target.and_then(|t| t.compiled);
    let result = match run {
        Some(compiled) => compiled(cpu, mem),
        None if strict => {
            let pc =
                STATE.with_borrow_mut(|s| *s.as_mut().unwrap().totals.first_miss.get_or_insert(pc));
            return Err(Stop::Interpreter { pc });
        }
        None => fallback(cpu, mem),
    };
    let len = match result {
        Ok(()) => words.len(),
        Err(stop) => (stop.pc().wrapping_sub(pc) as usize / 4).min(words.len()),
    };
    if run.is_some() {
        STATE.with_borrow_mut(|s| s.as_mut().unwrap().totals.compiled += len as u64);
    } else if len != 0 {
        record_interpreted(pc, words, len);
    }
    result
}

/// Inline the same checked operation as a single step, with the handler
/// and instruction fixed by ppc-recomp. Longer blocks have passed the
/// existing FPU gate. A single step can itself take an FPU exception.
///
/// # Original
/// The PC, cycle and exception rules of `Cpu::step` and `Cpu::run_block`.
/// # Confidence
/// Tests check the FPU exception and a fault in the middle of a block.
#[inline(always)]
pub fn instruction<const SINGLE: bool>(
    cpu: &mut Cpu,
    mem: &mut Mem,
    word: u32,
    handler: crate::fast::Handler,
) -> Result<(), Stop> {
    let pc = cpu.pc;
    cpu.cia = pc;
    cpu.pc = pc.wrapping_add(4);
    cpu.cycles += 1;
    if SINGLE && cpu.msr & (crate::MSR_FP | crate::MSR_FP_FORCE) == 0 && crate::is_fp(word) {
        cpu.exception(0x800, pc);
        return Ok(());
    }
    let result = handler(cpu, mem, word);
    if result.is_err() {
        cpu.pc = pc;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{blocks::Blocks, fast};
    use guest_mem::NullMmio;

    const PC: u32 = 0x8000_4000;
    const ADD: u32 = 0x3863_0001;
    const BLR: u32 = 0x4e80_0020;
    static CODE: &[Entry] = &[Entry {
        pc: PC,
        words: &[ADD, BLR],
        run: |c, m| {
            instruction::<false>(c, m, ADD, fast::addi)?;
            instruction::<false>(c, m, BLR, fast::bclr)
        },
    }];

    fn fixture() -> (Cpu, Mem, Blocks) {
        let mut c = Cpu::new();
        c.pc = PC;
        c.lr = PC + 24;
        let mut m = Mem::new(Box::new(NullMmio));
        m.write_u32(PC, ADD).unwrap();
        m.write_u32(PC + 4, BLR).unwrap();
        (c, m, Blocks::new(&[]))
    }

    fn select_add(pc: u32, words: &[u32]) -> Option<Native> {
        assert!(words.len() > 1);
        if pc != PC || words != [ADD, BLR] {
            return None;
        }
        Some(|cpu, _| {
            if cpu.gpr[3] == u32::MAX {
                return None;
            }
            cpu.gpr[3] += 1;
            Some(cpu.lr & !3)
        })
    }

    #[test]
    fn native_records_are_private_to_the_session_and_type() {
        let count = || {
            with_native_state(|n: &mut u32| {
                *n += 1;
                *n
            })
        };
        assert_eq!(count(), None);
        let plain = Session::start(&[], false, false).unwrap();
        assert_eq!(count(), None);
        drop(plain);
        for _ in 0..2 {
            let _native = Session::start_with_native(&[], false, true, select_add).unwrap();
            assert_eq!(count(), Some(1));
            assert_eq!(with_native_state(|n: &mut u64| *n), Some(0));
            assert_eq!(count(), Some(2));
        }
        assert_eq!(count(), None);
    }

    #[test]
    fn native_without_shards_obeys_patch_and_strict_guards() {
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start_with_native(&[], true, true, select_add).unwrap();
        for i in 1..=2 {
            c.pc = PC;
            assert_eq!(c.run_block(&mut m, &mut blocks), Ok((2, true)));
            assert_eq!((c.gpr[3], c.pc, c.cia), (i, c.lr, PC + 4));
        }
        assert_eq!(session.native_instructions(), 4);
        assert_eq!(session.totals(), Totals::default());
        c.pc = PC;
        m.write_u32(PC | 0x4000_0000, ADD + 1).unwrap();
        assert_eq!(
            c.run_block(&mut m, &mut blocks),
            Err(Stop::Interpreter { pc: PC })
        );
        assert_eq!((c.pc, c.cycles, c.gpr[3]), (PC, 4, 2));
        assert_eq!(session.totals().first_miss, Some(PC));
        assert_eq!(session.native_instructions(), 4);
    }

    #[test]
    fn live_decline_counts_only_the_fallback_and_rechecks_inputs() {
        for strict in [false, true] {
            let (mut c, mut m, mut blocks) = fixture();
            let session = Session::start_with_native(&[], true, strict, select_add).unwrap();
            c.run_block(&mut m, &mut blocks).unwrap();
            c.pc = PC;
            c.gpr[3] = u32::MAX;
            let result = c.run_block(&mut m, &mut blocks);
            let mut buf = Vec::new();
            session.write_profile("E1", &mut buf).unwrap();
            assert_eq!(session.totals().compiled, 0);
            assert_eq!(session.native_instructions(), 2);
            if strict {
                assert_eq!(result, Err(Stop::Interpreter { pc: PC }));
                assert_eq!((c.pc, c.gpr[3], c.cycles), (PC, u32::MAX, 2));
                assert_eq!(session.totals().interpreted, 0);
                assert_eq!(buf, b"ppc-direct-v1\tE1\n");
                c.gpr[3] = 0;
                assert_eq!(c.run_block(&mut m, &mut blocks), result);
                assert_eq!(c.cycles, 2);
            } else {
                assert_eq!(result, Ok((2, true)));
                assert_eq!((c.pc, c.gpr[3], c.cycles), (c.lr, 0, 4));
                assert_eq!(session.totals().interpreted, 2);
                assert_eq!(buf, b"ppc-direct-v1\tE1\n80004000\t1\t38630001\t4e800020\n");
                c.pc = PC;
                c.run_block(&mut m, &mut blocks).unwrap();
                assert_eq!(session.native_instructions(), 4);
            }
        }
    }

    #[test]
    fn partial_tables_keep_single_steps_and_new_stops_separate() {
        static STEP: &[Entry] = &[Entry {
            pc: PC,
            words: &[ADD],
            run: |c, m| instruction::<true>(c, m, ADD, fast::addi),
        }];
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start_with_native(&[STEP], false, true, select_add).unwrap();
        c.run_block(&mut m, &mut blocks).unwrap();
        assert_eq!(session.native_instructions(), 2);
        blocks.add_stops(&[PC + 4]);
        c.pc = PC;
        assert_eq!(c.run_block(&mut m, &mut blocks), Ok((1, false)));
        assert_eq!((c.gpr[3], c.pc, c.cycles), (2, PC + 4, 3));
        assert_eq!(session.totals().compiled, 1);
        assert_eq!(c.step(&mut m), Err(Stop::Interpreter { pc: PC + 4 }));
        assert_eq!(session.native_instructions(), 2);
    }

    #[test]
    fn nested_strict_miss_stops_an_already_bound_block() {
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start_with_native(&[CODE], false, true, |_, _| {
            Some(|c, m| {
                let mut nested = Cpu::new();
                nested.pc = PC + 4;
                assert_eq!(nested.step(m), Err(Stop::Interpreter { pc: PC + 4 }));
                c.gpr[3] = c.gpr[3].wrapping_add(1);
                Some(c.lr)
            })
        })
        .unwrap();
        assert_eq!(c.run_block(&mut m, &mut blocks), Ok((2, true)));
        c.pc = PC;
        assert_eq!(
            c.run_block(&mut m, &mut blocks),
            Err(Stop::Interpreter { pc: PC + 4 })
        );
        assert_eq!((blocks.built, c.pc, c.cycles, c.gpr[3]), (1, PC, 2, 1));
        assert_eq!(session.native_instructions(), 2);
        assert_eq!(session.totals().first_miss, Some(PC + 4));
    }

    #[test]
    fn empty_sessions_respect_strict_mode_with_a_previously_bound_slot() {
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start(&[CODE], false, true).unwrap();
        c.run_block(&mut m, &mut blocks).unwrap();
        drop(session);
        c.pc = PC;
        let strict = Session::start(&[], false, true).unwrap();
        assert_eq!(
            c.run_block(&mut m, &mut blocks),
            Err(Stop::Interpreter { pc: PC })
        );
        assert_eq!(strict.totals().first_miss, Some(PC));
        assert_eq!((c.pc, c.cycles, c.gpr[3]), (PC, 2, 1));
        drop(strict);
        let fallback = Session::start(&[], true, false).unwrap();
        assert_eq!(c.run_block(&mut m, &mut blocks), Ok((2, true)));
        assert_eq!(fallback.totals().interpreted, 2);
        assert_eq!(fallback.totals().compiled, 0);
        assert_eq!(blocks.built, 1);
    }

    #[test]
    fn native_success_decline_and_code_replacement_share_the_same_guard() {
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start_with_native(&[CODE], true, true, |pc, words| {
            assert_eq!((pc, words), (PC, &[ADD, BLR][..]));
            Some(|c, _| {
                if c.gpr[3] != 0 {
                    return None;
                }
                c.gpr[3] = 1;
                Some(c.lr)
            })
        })
        .unwrap();
        // A cached native target still has to check its inputs on every call.
        for result in 1..=2 {
            c.pc = PC;
            assert_eq!(c.run_block(&mut m, &mut blocks), Ok((2, true)));
            assert_eq!((c.gpr[3], c.pc, c.cia), (result, c.lr, PC + 4));
            assert_eq!(c.cycles, u64::from(result) * 2);
        }
        assert_eq!(blocks.built, 1);
        assert_eq!(session.native_instructions(), 2);
        assert_eq!(session.totals().compiled, 2);
        assert_eq!(session.totals().interpreted, 0);
        c.pc = PC;
        c.gpr[3] = 0;
        m.write_u32(PC | 0x4000_0000, ADD + 1).unwrap();
        assert_eq!(
            c.run_block(&mut m, &mut blocks),
            Err(Stop::Interpreter { pc: PC })
        );
        assert_eq!((c.gpr[3], c.pc, c.cycles), (0, PC, 4));
        assert_eq!(session.native_instructions(), 2);
        let mut out = Vec::new();
        session.write_profile("E1", &mut out).unwrap();
        assert_eq!(out, b"ppc-direct-v1\tE1\n");
    }

    #[test]
    fn strict_checks_mutated_words_before_retirement_and_latches_miss() {
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start(&[CODE], false, true).unwrap();
        assert!(Session::start(&[], false, false).is_err());
        assert_eq!(c.run_block(&mut m, &mut blocks), Ok((2, true)));
        assert_eq!((c.gpr[3], c.pc, c.cycles), (1, c.lr, 2));
        m.write_u32(0xc000_4000, ADD + 1).unwrap();
        c.pc = PC;
        let miss = Stop::Interpreter { pc: PC };
        assert_eq!(c.run_block(&mut m, &mut blocks), Err(miss));
        assert_eq!((c.pc, c.cycles, c.gpr[3]), (PC, 2, 1));
        c.pc = PC + 4;
        assert_eq!(c.step(&mut m), Err(miss));
        assert_eq!(
            session.totals(),
            Totals {
                compiled: 2,
                interpreted: 0,
                first_miss: Some(PC)
            }
        );
        drop(session);
        c.step(&mut m).unwrap();
        assert_eq!(c.pc, c.lr);
    }

    #[test]
    fn a_new_session_never_inherits_a_cached_binding() {
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start(&[CODE], false, true).unwrap();
        c.run_block(&mut m, &mut blocks).unwrap();
        c.pc = PC;
        c.run_block(&mut m, &mut blocks).unwrap();
        assert_eq!(blocks.built, 1);
        assert_eq!(session.totals().compiled, 4);
        drop(session);
        c.pc = PC;
        let different = Session::start(
            &[&[Entry {
                pc: PC + 4,
                words: &[BLR],
                run: |c, m| instruction::<true>(c, m, BLR, fast::bclr),
            }]],
            false,
            true,
        )
        .unwrap();
        assert_eq!(
            c.run_block(&mut m, &mut blocks),
            Err(Stop::Interpreter { pc: PC })
        );
        assert_eq!(different.totals().compiled, 0);
    }

    #[test]
    fn new_stop_splits_blocks_and_counts_only_uncompiled_instructions() {
        let (mut c, mut m, mut blocks) = fixture();
        let session = Session::start(&[CODE], true, false).unwrap();
        c.run_block(&mut m, &mut blocks).unwrap();
        blocks.add_stops(&[PC + 4]);
        for _ in 0..2 {
            c.pc = PC;
            assert_eq!(c.run_block(&mut m, &mut blocks), Ok((1, false)));
            c.step(&mut m).unwrap();
        }
        let mut buf = Vec::new();
        session.write_profile("E1", &mut buf).unwrap();
        assert_eq!(
            buf,
            b"ppc-direct-v1\tE1\n80004000\t2\t38630001\n80004004\t2\t4e800020\n"
        );
        assert_eq!(session.totals().interpreted, 4);
        assert_eq!(session.totals().compiled, 2);
    }

    #[test]
    fn compiled_single_step_honors_fpu_disable() {
        let (mut c, mut m, mut blocks) = fixture();
        const FADD: u32 = 0xfc22_10ee;
        static FP: &[Entry] = &[Entry {
            pc: PC,
            words: &[FADD],
            run: |c, m| instruction::<true>(c, m, FADD, |c, _, w| crate::interp::fp_double(c, w)),
        }];
        m.write_u32(PC, FADD).unwrap();
        let session = Session::start(&[FP], false, true).unwrap();
        assert_eq!(c.run_block(&mut m, &mut blocks), Ok((1, false)));
        assert_eq!((c.pc, c.cycles, c.exceptions), (0x800, 1, 1));
        assert_eq!(session.totals().compiled, 1);
    }

    #[test]
    fn fault_preserves_pc_and_only_counts_completed_prefix() {
        const LOAD: u32 = 0x8064_0000;
        static FAULT: &[Entry] = &[Entry {
            pc: PC,
            words: &[ADD, LOAD, BLR],
            run: |c, m| {
                instruction::<false>(c, m, ADD, fast::addi)?;
                instruction::<false>(c, m, LOAD, fast::lwz)?;
                instruction::<false>(c, m, BLR, fast::bclr)
            },
        }];
        for compiled in [false, true] {
            let (mut c, mut m, mut blocks) = fixture();
            c.gpr[4] = 0x7777_0000;
            m.write_u32(PC + 4, LOAD).unwrap();
            m.write_u32(PC + 8, BLR).unwrap();
            let session =
                Session::start(&[if compiled { FAULT } else { CODE }], true, compiled).unwrap();
            assert!(
                matches!(c.run_block(&mut m, &mut blocks), Err(Stop::Fault { pc, .. }) if pc == PC+4)
            );
            assert_eq!((c.pc, c.cycles, c.gpr[3]), (PC + 4, 2, 1));
            assert_eq!(session.totals().compiled, u64::from(compiled));
            assert_eq!(session.totals().interpreted, u64::from(!compiled));
        }
    }
}
