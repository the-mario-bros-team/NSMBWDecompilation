//! Task and state-list helpers: walk a task table, compare keys, step an angle.
//!
//! # What lives here
//!
//! Twenty generic engine helpers recovered from the `0x8015F200..0x8015F9F0`
//! cluster:
//!
//! | address | Rust function | role |
//! |---|---|---|
//! | `0x8015F200` | [`step_angle_toward`] | move a 16-bit value toward a target with a three-stage speed rule |
//! | `0x8015F340..0x8015F4F0` | [`step_short_clamped`], [`step_int_clamped`], [`step_int_clamped_b`], [`step_float_clamped`], [`step_short_clamped_wrap`] | fixed-step movers that report `1` on arrival |
//! | `0x8015F600` | [`task_list_init`] | seed the `{ table, u16 count, u16 index }` header |
//! | `0x8015F620` | [`run_task_list`] | call a `u16`-indexed function table until a task returns something other than `1` |
//! | `0x8015F6D0`/`0x8015F6E0` | [`task_callback`], [`invoke_task_callback`] | read and call the global task callback |
//! | `0x8015F7C0..0x8015F9F0` | [`state_descriptor_init`], [`state_descriptor_release`], [`state_descriptor_id`], [`state_object_init`], [`state_object_release`] | state-descriptor/state-object construct and release |
//! | `0x8015F840..0x8015F930` | [`is_state_id_number_zero_8015f840`], [`compare_state_ids_8015f8c0`], [`state_ids_differ_8015f8d0`], [`get_name_8015f920`] | `0x8032269C` slots 1/3/4/6: id predicate, comparison forwarders and the name getter |
//! | `0x8015F850` | [`keys_equal`] | compare two objects by the key from vtable slot `+0x24` |
//!
//! # Original address range
//!
//! `0x8015F200..0x8015F9F0` (20 functions, 1,384 bytes; the first three are
//! coverage band I of lane `r80140_80180` in
//! `docs/COVERAGE_r80140_80180.md`, the rest were added in wave 7). The first
//! three were promoted from `src/subsystems/r80140_80180.rs`, which now holds
//! no code. The local `read_word`/`read_half`/`write_half`/`vcall0` helpers
//! were added because this module is self-contained; the wave-7 functions still
//! call into `0x802B9280` and the `0x8015F2xx` cluster by absolute address.
//!
//! # Why it exists
//!
//! These are the smallest pieces of the game's task/state base: a task list is
//! just a header pointing at a table of `int (int)` functions, and the other
//! two helpers are integer/angle utilities that such tasks call. Splitting them
//! out of the address-range staging file makes the "what is a task" answer
//! readable in one place.
//!
//! # Task-list layout
//!
//! `// observed:` `0x8015F600` initialises exactly three header fields, which
//! is the layout [`run_task_list`] walks:
//!
//! | offset | width | meaning |
//! |---|---|---|
//! | `+0x00` | word | pointer to the task table |
//! | `+0x04` | `u16` | entry count |
//! | `+0x06` | `u16` | current index (advanced by the runner) |
//!
//! # Dependencies
//!
//! [`crate::platform`] - big-endian volatile loads/stores and indirect calls.
//! The WorldMap actors whose state machines use these helpers live in
//! [`crate::game::worldmap`]. The neighbouring constructors and destructors
//! `0x8015F7C0`, `0x8015F800`, `0x8015F9A0` and `0x8015F9F0` are translated in
//! the wave-7 section at the bottom of this file.
//!
//! # Start here
//!
//! [`run_task_list`] is the entry point: it shows the three-field header and
//! the table-of-functions calling convention. [`step_angle_toward`] is a
//! self-contained integer helper with no memory dependencies beyond its
//! output pointer, and [`keys_equal`] shows the vtable-key comparison used to
//! identify state objects.
//!
//! # Glossary
//!
//! * **task list** - a header `{ table, u16 count, u16 index }` whose table
//!   entries are called in order until one returns a value other than `1`.
//! * **vtable** - the first word of a C++ object; slot `+0x24` here returns an
//!   integer key for the object.
//! * **DOL** - the Wii executable container (`sys/main.dol`); its text starts
//!   at virtual `0x80004000`.
//!
//! # Confidence summary
//!
//! Thirteen of the sixteen functions are `high`: the task-runner loop, the
//! movers, the header initialiser and the constructors are reproduced
//! instruction-for-instruction.  [`step_float_clamped`] is `medium` (the
//! double/float cast chain and the `r2` zero constant are inferred from the
//! Ghidra prototype) and the two release routines are `medium` (Ghidra prints
//! the `0x802B9280` free call with no argument; `this` is passed in `r3`).
//! Only the label "angle" on [`step_angle_toward`] is inferred from its
//! fixed-point use.

use crate::game::vslot;
use crate::game::layouts::SStateID;
pub(crate) use crate::platform;

/// Small-data anchor for this batch (`r13` at the game entry).
///
/// `0x800041C0` loads `0x8042F680` into `r13`; every SDA global below is
/// `SDA_BASE - displacement`.  Same constant as
/// [`crate::engine::startup::SDA_BASE`], re-exported here for readability.
pub(crate) const SDA_BASE: usize = crate::engine::startup::SDA_BASE;


// ===========================================================================
// Shared memory and ABI helpers
// ===========================================================================

/// Reads the 32-bit word at `base + offset`.
#[inline]
pub(crate) unsafe fn read_word(base: usize, offset: usize) -> u32 {
    platform::read_u32(base + offset)
}

/// Reads the big-endian 16-bit halfword at `base + offset`.
#[inline]
pub(crate) unsafe fn read_half(base: usize, offset: usize) -> u16 {
    platform::read_u16(base + offset)
}

/// Writes the big-endian 16-bit halfword `value` at `base + offset`.
#[inline]
pub(crate) unsafe fn write_half(base: usize, offset: usize, value: u16) {
    platform::write_u16(base + offset, value);
}

/// Calls virtual slot `slot` (a byte offset) with `this = this_arg`.
///
/// `this_arg` starts with the vtable pointer, matching the PowerPC C++ ABI
/// where an object's first word is its vtable.
#[inline]
pub(crate) unsafe fn vcall0(this_arg: usize, slot: usize) -> u32 {
    let vtable = read_word(this_arg, 0) as usize;
    let entry = read_word(vtable, slot) as usize;
    platform::call1(entry, this_arg as u32)
}

// ===========================================================================
// Wave 7: value stepping, task registration and state descriptors
// (`0x8015F340..0x8015F9F0`).
//
// The neighbouring 0x8015F2xx/0x8015F6xx helpers below all share one idea: a
// 16- or 32-bit value is walked toward a target by a fixed step, or a small
// object is registered in a table.  They are the generic building blocks the
// task tables above are made of.
// ===========================================================================

/// Callback pointer read by [`invoke_task_callback`]
/// (`r13 - 0x6278` = `0x80429408`).
///
/// `// unknown:` what installs it; no writer appears in this band.
pub(crate) const G_TASK_CALLBACK: usize = SDA_BASE - 0x6278;

/// Monotonic descriptor id counter (`r13 - 0x5320` = `0x8042A360`), `s32`.
pub(crate) const G_STATE_DESCRIPTOR_COUNTER: usize = SDA_BASE - 0x5320;

/// Vtable installed by [`state_descriptor_init`] (`DAT_80328A18`).
pub(crate) const VTABLE_STATE_DESCRIPTOR: u32 = 0x8032_8A18;

/// Vtable installed by [`state_object_init`] (`DAT_80328A40`).
pub(crate) const VTABLE_STATE_OBJECT: u32 = 0x8032_8A40;

/// Embedded sub-object pointer written by [`state_object_init`]
/// (`DAT_80377A04`).
pub(crate) const STATE_OBJECT_SUB: u32 = 0x8037_7A04;

/// `r2 - 0x5488` = `0x8042DBF8`: the float constant compared against the step
/// in [`step_float_clamped`].
///
/// `// inferred:` it holds `0.0f` - the routine refuses a zero step and
/// compares the overshoot product against it.  The value is loaded at run time,
/// so the comparison follows the image either way.
pub(crate) const FLOAT_ZERO: usize = 0x8042_DBF8;

/// Moves an `i32` toward `target` by at most `step`, returning `1` on arrival.
///
/// # Original
/// - Ghidra: `FUN_8015f3c0` at `0x8015F3C0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f3c0_FUN_8015f3c0.c`
/// - Thunk: `0x8015F3B0` jumps here (four bytes).
///
/// # Arguments
/// * `value` - in/out 32-bit value.
/// * `target` - value to reach.
/// * `step` - magnitude added per call; `0` disables the update.
///
/// # Returns
/// `1` when the value is at the target after the update, `0` otherwise.
///
/// # Side effects
/// Writes the updated value through `value`.
///
/// # Safety
/// `value` must be a valid writable pointer.
///
/// # Confidence
/// high - straightforward integer loop; wrapping arithmetic matches PPC.
pub unsafe fn step_int_clamped(value: *mut i32, target: i32, step: i32) -> u32 {
    let current = platform::read_u32(value as usize) as i32;
    if current == target {
        return 1;
    }

    let mut delta = step;
    if delta != 0 {
        if target < current {
            delta = delta.wrapping_neg();
        }
        let next = current.wrapping_add(delta);
        platform::write_u32(value as usize, (next) as u32);
        if delta.wrapping_mul(next.wrapping_sub(target)) >= 0 {
            platform::write_u32(value as usize, (target) as u32);
            return 1;
        }
    }
    0
}

/// Second `i32` copy of [`step_int_clamped`].
///
/// `// observed:` the body is byte-for-byte the same logic as `0x8015F3C0`.
/// The two entries exist because the original has two `i32` call sites; the
/// four-byte thunk at `0x8015F410` jumps here.
///
/// # Original
/// - Ghidra: `FUN_8015f420` at `0x8015F420` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f420_FUN_8015f420.c`
/// - Thunk: `0x8015F410` jumps here (four bytes).
///
/// # Arguments
/// * `value` - in/out 32-bit value.
/// * `target` - value to reach.
/// * `step` - magnitude added per call; `0` disables the update.
///
/// # Returns
/// `1` when the value is at the target after the update, `0` otherwise.
///
/// # Side effects
/// Writes the updated value through `value`.
///
/// # Safety
/// `value` must be a valid writable pointer.
///
/// # Confidence
/// high - identical to the previous body.
pub unsafe fn step_int_clamped_b(value: *mut i32, target: i32, step: i32) -> u32 {
    let current = platform::read_u32(value as usize) as i32;
    if current == target {
        return 1;
    }

    let mut delta = step;
    if delta != 0 {
        if target < current {
            delta = delta.wrapping_neg();
        }
        let next = current.wrapping_add(delta);
        platform::write_u32(value as usize, (next) as u32);
        if delta.wrapping_mul(next.wrapping_sub(target)) >= 0 {
            platform::write_u32(value as usize, (target) as u32);
            return 1;
        }
    }
    0
}

/// Moves an `f32` toward `target` by `step`, returning `1` on arrival.
///
/// In plain English: the value and the target are compared in double
/// precision; when the step is not the zero constant, add it (negated when the
/// target is below), store the single-precision result and snap to the target
/// once the signed overshoot product is non-negative.
///
/// # Original
/// - Ghidra: `FUN_8015f480` at `0x8015F480` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015f480_FUN_8015f480.c`
/// - Thunk: `0x8015F470` jumps here (four bytes).
///
/// # Arguments
/// * `target` - value to reach (double register `f1`).
/// * `step` - magnitude added per call (double register `f2`); compared against
///   [`FLOAT_ZERO`].
/// * `value` - in/out single-precision value (first integer argument, `r3`).
///
/// # Returns
/// `1` when the value is at the target after the update, `0` otherwise.
///
/// # Side effects
/// Writes the updated value through `value`.
///
/// # Safety
/// `value` must be a valid writable pointer; the float constant at
/// `0x8042DBF8` must be readable.
///
/// # Confidence
/// medium - the cast chain is reproduced exactly, but the register split
/// (two float arguments + one pointer) is inferred from the Ghidra prototype
/// and the `r2` constant load.
pub unsafe fn step_float_clamped(target: f64, step: f64, value: *mut f32) -> u32 {
    let zero = platform::read_f32(FLOAT_ZERO);

    let current = platform::read_f32(value as usize);
    if current as f64 == target {
        return 1;
    }

    if step != zero as f64 {
        let mut delta = step;
        if target < current as f64 {
            delta = -delta;
        }

        // observed: `(float)((double)current + step)` is stored first.
        let next = ((current as f64) + delta) as f32;
        platform::write_f32(value as usize, next);

        // observed: `(float)(step * (double)(float)((double)next - target))`,
        // i.e. `fmuls` on the overshoot (the multiplier keeps 25 bits).
        let overshoot = ((next as f64) - target) as f32;
        let product = platform::fmuls(delta, overshoot as f64);
        if zero <= product {
            platform::write_f32(value as usize, target as f32);
            return 1;
        }
    }
    0
}

// ===========================================================================
// Wave 292 lane D (`_D292`) - four open slots of the 0x8032269C state vtable
// ===========================================================================
//
// `0x8032269C` is the 12-slot main-DOL vtable installed on the eight
// `dGoalManager_c` state records built by [`crate::game::worldmap::sinit_d_goal_manager_cpp`]
// (`0x8010B96C: addi r30,r30,0x269C`, stored at record `+0x00`). Its two header
// words are zero (`0x8032269C`, `0x803226A0`), the method array is
// `0x803226A4..0x803226D4` (12 words, 48 bytes), and the next word is the data
// constant `0x02CF02CF`, so the run has no zero terminator. Slot `n` sits at
// vtable offset `0x08 + 4n`.
//
// The base table is `0x80328A18`, installed by [`state_descriptor_init`]
// (`0x8015F7C0`): the derived table keeps slots 1, 2, 3, 4, 6 and 7 unchanged
// and overrides slot 0 (`0x8010BF30`), slot 5 (`0x8010BF90`) and the four
// previously empty slots 8..11 (`0x8010B860`, `0x8010B830`, `0x8010B800`,
// `0x8010C020`). The four bodies below are the inherited half that lives in
// this module; the worldmap half is under the same wave tag in
// `src/game/worldmap.rs`.
//
// Seven targets were open before this pass; four were prologue-shaped
// (`0x8015F8D0` here and `0x8010BF90`/`0x8010B800`/`0x8010C020` in
// `game::worldmap`). The four here are two 16-byte leaves, one 52-byte wrapper
// and one 8-byte getter.

// ---------------------------------------------------------------------------
// slot 1 - 0x8015F840
// ---------------------------------------------------------------------------

/// Reports whether a state descriptor has no assigned id.
///
/// In plain English: [`state_descriptor_init`] only takes a counter value when
/// the name pointer is non-null, so a descriptor whose `+0x08` word is still
/// zero was created without a name. The body folds `cntlzw(id) >> 5`, which is
/// `1` exactly for `id == 0`.
///
/// # Original (untabled)
/// - Address: `0x8015F840`, 16 B (`0x8015F840..0x8015F850`; the next word is
///   the already-translated [`keys_equal`])
/// - Table: slot 1 of `0x8032269C`, vtable offset `+0x0C`
/// - Not in `functions.tsv`; no Ghidra export
/// - observed: `80030008 lwz r0,8(r3)` / `7c000034 cntlzw r0,r0` /
///   `5403d97e rlwinm r3,r0,27,5,31` / `4e800020 bclr 20,0`
///
/// # Arguments
/// * `this` - state descriptor; `+0x08` is the id written by
///   [`state_descriptor_init`].
///
/// # Returns
/// `1` when the id is zero, `0` otherwise.
///
/// # Side effects
/// None; the body is a single load.
///
/// # Safety
/// `this` must be readable through `+0x0B`.
///
/// # Confidence
/// high - `cntlzw(x) >> 5` is the canonical `x == 0` predicate and the
/// `rlwinm` mask is literal.
pub unsafe fn is_state_id_number_zero_8015f840(this: usize) -> u32 {
    let id = SStateID::at(this).number();
    id.leading_zeros() >> 5
}

// ---------------------------------------------------------------------------
// slot 3 - 0x8015F8C0
// ---------------------------------------------------------------------------

/// Tail-forwards the identity comparison to vtable slot 2.
///
/// The four instructions reload the object's vtable, take `+0x10` (slot 2,
/// [`keys_equal`]) and `bcctr 20,0` without link, so both arguments reach the
/// callee unchanged and its result is this slot's result.
///
/// # Original (untabled)
/// - Address: `0x8015F8C0`, 16 B (`0x8015F8C0..0x8015F8D0`)
/// - Table: slot 3 of `0x8032269C`, vtable offset `+0x14`
/// - Not in `functions.tsv`; no Ghidra export
/// - observed: `81830000 lwz r12,0(r3)` / `818c0010 lwz r12,0x10(r12)` /
///   `7d8903a6 mtctr r12` / `4e800420 bcctr 20,0`
///
/// # Arguments
/// * `this` - left state descriptor.
/// * `other` - right state descriptor.
///
/// # Returns
/// `1` when the two ids are equal, `0` otherwise.
///
/// # Side effects
/// Only the callee's effects.
///
/// # Safety
/// Both objects must expose vtable slot `+0x10` and accept the two arguments.
///
/// # Confidence
/// high - the slot offset and the link-less `bcctr` are literal.
pub unsafe fn compare_state_ids_8015f8c0(this: usize, other: usize) -> u32 {
    let vtable = platform::read_u32(this + SStateID::OFFSET_VPTR) as usize;
    let compare = platform::read_u32(vtable + vslot::S_STATE_ID_IS_EQUAL) as usize;
    platform::call2(compare, this as u32, other as u32)
}

// ---------------------------------------------------------------------------
// slot 4 - 0x8015F8D0
// ---------------------------------------------------------------------------

/// Returns the negation of the slot-2 identity comparison.
///
/// In plain English: the body calls vtable slot 2 ([`keys_equal`]) with both
/// arguments and folds the result with `cntlzw(x) >> 5`, so equal ids report
/// `0` and different ids report `1`.
///
/// # Original (untabled)
/// - Address: `0x8015F8D0`, 52 B (`0x8015F8D0..0x8015F904`; three zero words,
///   then the 8-byte base slot-5 body `0x8015F910`, two zero words and the
///   already-translated [`get_name_8015f920`])
/// - Table: slot 4 of `0x8032269C`, vtable offset `+0x18`
/// - Not in `functions.tsv`; no Ghidra export
/// - observed: `9421fff0 stwu sp,-16(sp)` / `7c0802a6 mflr r0` /
///   `90010014 stw r0,0x14(sp)` / `81830000 lwz r12,0(r3)` /
///   `818c0010 lwz r12,0x10(r12)` / `7d8903a6 mtctr r12` /
///   `4e800421 bcctr 20,0l` / `7c600034 cntlzw r0,r3` /
///   `5403d97e rlwinm r3,r0,27,5,31` / `4e800020 bclr 20,0`
///
/// # Arguments
/// * `this` - left state descriptor.
/// * `other` - right state descriptor.
///
/// # Returns
/// `0` when the two ids are equal, `1` otherwise.
///
/// # Side effects
/// Only the callee's effects.
///
/// # Safety
/// Both objects must expose vtable slot `+0x10` and accept the two arguments.
///
/// # Confidence
/// high - the call, the negation fold and the frame are literal.
pub unsafe fn state_ids_differ_8015f8d0(this: usize, other: usize) -> u32 {
    let vtable = platform::read_u32(this + SStateID::OFFSET_VPTR) as usize;
    let compare = platform::read_u32(vtable + vslot::S_STATE_ID_IS_EQUAL) as usize;
    let equal = platform::call2(compare, this as u32, other as u32);
    equal.leading_zeros() >> 5
}

// ---------------------------------------------------------------------------
// slot 6 - 0x8015F920
// ---------------------------------------------------------------------------

/// Reads the descriptor's name pointer.
///
/// # Original (untabled)
/// - Address: `0x8015F920`, 8 B (`0x8015F920..0x8015F928`; two zero words
///   then the already-translated [`state_descriptor_id`] at `0x8015F930`)
/// - Table: slot 6 of `0x8032269C`, vtable offset `+0x20`
/// - Not in `functions.tsv`; no Ghidra export
/// - observed: `80630004 lwz r3,4(r3)` / `4e800020 bclr 20,0`
///
/// # Arguments
/// * `this` - state descriptor.
///
/// # Returns
/// The word at `this + 4`, the name pointer stored by
/// [`state_descriptor_init`].
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable through `+0x07`.
///
/// # Confidence
/// high - a single load and `blr`.
pub unsafe fn get_name_8015f920(this: usize) -> u32 {
    SStateID::at(this).name()
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::actors::base::state::*;
#[allow(unused_imports)]
pub use crate::framework::function_chain::*;
#[allow(unused_imports)]
pub use crate::framework::s_lib::*;
#[allow(unused_imports)]
pub use crate::framework::s_printf::*;
