//! The state machine pieces actors are built from (`sLib`).
//!
//! A state ID (`sStateID_c`) is a numbered name such as
//! `"dActorState_c::StateID_Wait"`; a method runner (`sStateMethod_c`) calls
//! the current state's initialize, execute and finalize methods. `sPhase_c`
//! runs a list of loading steps across frames. The actor classes that use them
//! are in `actor_state.rs` and `actor_multi_state.rs`.
//!
//! Start at [`state_descriptor_init`] and [`run_task_list`]. The functions came
//! from `src/game/path.rs` and `src/game/task.rs` (docs/LAYOUT.md); constants
//! they share are still there.

#![allow(unused_imports)]

pub use from_path::*;

/// The functions that came from `src/game/path.rs`.
mod from_path {
    use crate::game::path::*;


/// Destructs an `sStateIDChkIf_c` (nothing to release), freeing it when
/// `release` is positive.
///
/// Returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8000FE90` at `0x8000FE90` (64 bytes)
/// - Symbol: `sStateIDChkIf_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8000fe90_FUN_8000fe90.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`, so callers can chain the release.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// A non-null `this` with a positive `release` must be a heap object that
/// `0x802B9280` can free.
///
/// # Confidence
/// high - the two guards and the return are exact; the body is identical to
/// `0x8000FBF0` in `game::actor`.
pub unsafe fn s_state_id_chk_if_dtor(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}

/// Destructs an `sStateIDChk_c`, freeing it when `release` is positive.
///
/// Returns
/// `this`.
///
/// # Original
/// - Ghidra: `FUN_8000FED0` at `0x8000FED0` (64 bytes)
/// - Symbol: `sStateIDChk_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8000fed0_FUN_8000fed0.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// Same contract as [`s_state_id_chk_if_dtor`].
///
/// # Confidence
/// high - byte-identical to [`s_state_id_chk_if_dtor`].
pub unsafe fn s_state_id_chk_dtor(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}

/// Destructs an `sStateMethodUsr_FI_c` (the method runner with three member
/// callbacks), freeing it when `release` is positive.
///
/// Returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8000FF10` at `0x8000FF10` (88 bytes)
/// - Symbol: `sStateMethodUsr_FI_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8000ff10_FUN_8000ff10.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this, 0)` whenever `this` is non-null, then
/// `0x802B9280(this)` when `release > 0`.
///
/// # Safety
/// `this` must be a valid object for `0x8015F9F0` and, when freed, for
/// `0x802B9280`.
///
/// # Confidence
/// high - both calls and the signed guard are explicit.
pub unsafe fn s_state_method_usr_fi_dtor(this: usize, release: i32) -> usize {
    if this != 0 {
        call2(FN_8015F9F0, this as u32, 0);
        if release > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Destructs an `sStateIf_c`, freeing it when `release` is positive.
///
/// Returns
/// `this`.
///
/// # Original
/// - Ghidra: `FUN_8000FFB0` at `0x8000FFB0` (64 bytes)
/// - Symbol: `sStateIf_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8000ffb0_FUN_8000ffb0.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// Same contract as [`s_state_id_chk_if_dtor`].
///
/// # Confidence
/// high - byte-identical to [`s_state_id_chk_if_dtor`].
pub unsafe fn s_state_if_dtor(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}
}

pub use from_task::*;

/// The functions that came from `src/game/task.rs`.
mod from_task {
    use crate::game::layouts::{SPhaseCHeader};
    use crate::game::layouts::{SStateIDC, SStateMethodC};
    use crate::game::layouts::{SStateID};
    use crate::game::layouts::{SStateMethod};
    use crate::game::task::*;


/// Runs a phase's steps (`sPhase_c::callMethod`) from where it stopped last
/// time: each step returns 1 when done; the first other result is returned and
/// that step is retried next call.
///
/// Returns 2 when all steps are done.
///
/// # Original
/// - Ghidra: `FUN_8015f620` at `0x8015f620` (164 bytes)
/// - Symbol: `sPhase_c::callMethod(void*)`
/// - Evidence: `work/ghidra/main-gb/export/8015f620_FUN_8015f620.c`
///
/// # Arguments
/// * `header` - task-list header; layout (observed in `0x8015F600`):
///   `+0x0` table pointer, `+0x4` entry count (`u16`), `+0x6` current index
///   (`u16`).
/// * `arg` - forwarded to every task function.
///
/// # Returns
/// The first non-`1` task result, or `2` when the list is exhausted/empty.
///
/// # Side effects
/// Advances the `u16` index at `header+0x6` for each task that returns `1`.
///
/// # Safety
/// `header` must be readable/writable; the table must hold `count` valid
/// function pointers taking one integer argument.
///
/// # Confidence
/// high - header layout confirmed by `8015f600_FUN_8015f600.c`, which
/// initialises exactly these three fields.
pub unsafe fn run_task_list(header: usize, arg: u32) -> i32 {
    if SPhaseCHeader::at(header).unk_6() >= SPhaseCHeader::at(header).unk_4() {
        return 2;
    }
    loop {
        let index = SPhaseCHeader::at(header).unk_6();
        let table = SPhaseCHeader::at(header).unk_0() as usize;
        let task = read_word(table, index as usize * 4) as usize;
        let result = platform::call1(task, arg) as i32;
        if result != 1 {
            return result;
        }
        // The step may have changed the header, so both fields are read again.
        let next = SPhaseCHeader::at(header).unk_6().wrapping_add(1);
        let count = SPhaseCHeader::at(header).unk_4();
        SPhaseCHeader::at(header).set_unk_6(next);
        if next >= count {
            return 2;
        }
    }
}

/// Whether two state IDs are the same state: their `number()`s (virtual slot
/// `+0x24`) are equal.
///
/// # Original
/// - Ghidra: `FUN_8015f850` at `0x8015f850` (104 bytes)
/// - Symbol: `sStateID_c::isEqual(const sStateIDIf_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/8015f850_FUN_8015f850.c`
///
/// # Arguments
/// * `a`, `b` - objects with a vtable; slot `+0x24` returns an integer key.
///
/// # Returns
/// `1` when the keys are equal, `0` otherwise.
///
/// # Side effects
/// Two virtual calls (considered read-only).
///
/// # Safety
/// Both objects must be live and expose vtable slot `+0x24`.
///
/// # Confidence
/// high - `countLeadingZeros(x - y) >> 5` is exactly `x == y`; the original
/// evaluates `b` first, then `a`, which is preserved.
pub unsafe fn keys_equal(a: usize, b: usize) -> u32 {
    let key_b = vcall0(b, 0x24);
    let key_a = vcall0(a, 0x24);
    key_b.wrapping_sub(key_a).leading_zeros() >> 5
}

/// Constructs an `sStateID_c` with a name like `"dActorState_c::StateID_Wait"`
/// and gives it the next state number.
///
/// A null name gets number 0, the "no
/// state" ID.
///
/// # Original
/// - Ghidra: `FUN_8015f7c0` at `0x8015F7C0` (52 bytes)
/// - Symbol: `sStateID_c::__ct(const char*)`
/// - Evidence: `work/ghidra/main-gb/export/8015f7c0_FUN_8015f7c0.c`
///
/// # Arguments
/// * `this` - writable descriptor (three words).
/// * `name` - name/string pointer; `0` means "unnamed" and keeps id `0`.
///
/// # Returns
/// Nothing (the id is written to `this + 8`).
///
/// # Side effects
/// Writes `+0x00` vtable `0x80328A18`, `+0x04` name, `+0x08` id; increments
/// `0x8042A360` when `name != 0`.
///
/// # Safety
/// `this` must be writable for 0x0C bytes.
///
/// # Confidence
/// high - the counter increment and the `name == 0` bypass are explicit.
pub unsafe fn state_descriptor_init(this: usize, name: u32) {
    SStateIDC::at(this).set_unk_0(VTABLE_STATE_DESCRIPTOR);
    SStateID::at(this).set_name(name);

    let id = if name == 0 {
        0
    } else {
        let next = platform::read_i32(G_STATE_DESCRIPTOR_COUNTER).wrapping_add(1);
        platform::write_i32(G_STATE_DESCRIPTOR_COUNTER, next);
        next
    };
    SStateID::at(this).set_number(id as u32);
}

/// Destructs an `sStateID_c`, freeing it when `free` is positive.
///
/// # Original
/// - Ghidra: `FUN_8015f800` at `0x8015F800` (64 bytes)
/// - Symbol: `sStateID_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8015f800_FUN_8015f800.c`
///
/// # Arguments
/// * `this` - object or `0`.
/// * `free` - `> 0` asks `0x802B9280` to free the block.
///
/// # Returns
/// `this`, so the caller can chain the release.
///
/// # Side effects
/// Possible `0x802B9280(this)` free.
///
/// # Safety
/// `this` must be live or `0`.
///
/// # Confidence
/// medium - Ghidra prints `FUN_802b9280()` with no argument; `r3` still holds
/// `this`, so it is passed here (`// inferred:`).
pub unsafe fn state_descriptor_release(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// The state's number (`sStateID_c::number`).
///
/// # Original
/// - Ghidra: `FUN_8015f930` at `0x8015F930` (8 bytes)
/// - Symbol: `sStateID_c::number() const`
/// - Evidence: `work/ghidra/main-gb/export/8015f930_FUN_8015f930.c`
///
/// # Arguments
/// * `this` - descriptor object.
///
/// # Returns
/// The word at `this + 8`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable.
///
/// # Confidence
/// high - single load.
pub unsafe fn state_descriptor_id(this: usize) -> u32 {
    SStateID::at(this).number()
}

/// Constructs an `sStateMethod_c`, the state machine runner: it keeps the ID
/// checker, the state factory and the initial state ID.
///
/// # Original
/// - Ghidra: `FUN_8015f9a0` at `0x8015F9A0` (72 bytes)
/// - Symbol: `sStateMethod_c::__ct(sStateIDChkIf_c&, sStateFctIf_c&, const sStateIDIf_c&)`
/// - Evidence: `work/ghidra/main-gb/export/8015f9a0_FUN_8015f9a0.c`
///
/// # Arguments
/// * `this` - writable object (0x24 bytes).
/// * `name` - the ID checker (`+0x04`).
/// * `value` - the state factory (`+0x08`).
/// * `sub` - the initial state ID (`+0x14` and `+0x1C`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the vtable `0x80328A40`, clears `+0x0C..+0x10`, writes
/// `DAT_80377A04` at `+0x18` and zero at `+0x20`.
///
/// # Safety
/// `this` must be writable for 0x24 bytes.
///
/// # Confidence
/// high - the byte/word split is visible in the C's pointer arithmetic.
pub unsafe fn state_object_init(this: usize, name: u32, value: u32, sub: u32) {
    SStateMethod::at(this).set_unk_4(name);
    SStateMethodC::at(this).set_unk_0(VTABLE_STATE_OBJECT);
    SStateMethod::at(this).set_unk_8(value);
    SStateMethod::at(this).set_unk_c(0);
    SStateMethod::at(this).set_unk_d(0);
    SStateMethod::at(this).set_unk_e(0);
    SStateMethod::at(this).set_unk_f(0);
    SStateMethod::at(this).set_unk_10(0);
    SStateMethod::at(this).set_unk_14(sub);
    SStateMethod::at(this).set_unk_18(STATE_OBJECT_SUB);
    SStateMethod::at(this).set_unk_1c(sub);
    SStateMethod::at(this).set_unk_20(0);
}

/// Destructs an `sStateMethod_c`, freeing it when `free` is positive.
///
/// # Original
/// - Ghidra: `FUN_8015f9f0` at `0x8015F9F0` (64 bytes)
/// - Symbol: `sStateMethod_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8015f9f0_FUN_8015f9f0.c`
///
/// # Arguments
/// * `this` - object or `0`.
/// * `free` - `> 0` asks `0x802B9280` to free the block.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Possible `0x802B9280(this)` free.
///
/// # Safety
/// `this` must be live or `0`.
///
/// # Confidence
/// medium - same dropped-argument call shape as
/// [`state_descriptor_release`]; `this` is passed in `r3` (`// inferred:`).
pub unsafe fn state_object_release(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}
}

