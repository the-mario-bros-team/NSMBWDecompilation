//! `dHeapAllocator_c`: 4 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80069020 - constructor: base ctor plus the +0x10 vtable
// ---------------------------------------------------------------------------

/// Runs the base constructor and installs the `0x8030EFF8` vtable at `+0x10`.
///
/// The base constructor `0x8016A740` already stores `0x803296A8` at `+0x10`;
/// this entry overwrites it immediately, which makes `0x80069020` the derived
/// constructor of that pair.
///
/// # Original
/// - Ghidra: `FUN_80069020` at `0x80069020` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069020_FUN_80069020.c`
/// - observed: `bclr 20,0` at `0x80069058`, so the 60-byte `functions.tsv` size
///   is the real extent; `0x8006905C..0x80069060` is padding.
/// - observed: `lis r4,0x8031; addi r4,r4,-4104` = `0x8030EFF8`.
/// - observed: 19 `bl` sites reach this constructor.
///
/// # Arguments
/// - `this`: object being constructed; `+0x10` must be writable.
///
/// # Returns
/// `this`, as the `mr r3,r31` before the store leaves it in `r3`.
///
/// # Side effects
/// `0x8016A740(this)` and one store at `+0x10`.
///
/// # Safety
/// `this` must be a live object accepted by `0x8016A740`.
///
/// # Confidence
/// high - the base call, the vtable word and the returned register are literal.
pub unsafe fn fn_80069020(this: usize) -> usize {
    platform::call1(FN_8016A740_F, this as u32);
    platform::write_u32(this + 0x10, VTABLE_8030EFF8_F);
    this
}

// ---------------------------------------------------------------------------
// 0x80069060 - release an object, then free it when asked
// ---------------------------------------------------------------------------

/// Resets the base part of an object and frees it when `count > 0`.
///
/// `0x8016A780(this, 0)` re-installs the base vtable at `+0x10`, calls
/// `0x8016A880` and runs `0x8016A630(this, 0)`; a positive `count` then hands
/// `this` to the allocator `0x802B9280`. The object pointer is returned
/// unchanged on every path, including the null one.
///
/// # Original
/// - Ghidra: `FUN_80069060` at `0x80069060` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069060_FUN_80069060.c`
/// - observed: `bclr 20,0` at `0x800690B0` - the last two instructions are
///   `0x800690AC lwz r30,0x8(r1)` and the `blr`, so the 88-byte `functions.tsv`
///   size is the real extent (`0x800690B8..0x800690C0` is padding).
/// - observed: the count test is `cmpi cr7,r31,0` + `bc 4,1`, i.e. "skip when
///   `count <= 0`", which is the export's `0 < param_2` guard.
///
/// # Arguments
/// - `this`: object to release; `0` skips everything.
/// - `count`: signed; a positive value frees `this` after the reset.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// `0x8016A780(this, 0)` and, when `count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object accepted by `0x8016A780`.
///
/// # Confidence
/// high - both guards, both calls and the returned register are literal.
pub unsafe fn fn_80069060(this: usize, count: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8016A780_F, this as u32, 0);
        if count > 0 {
            platform::call1(FN_802B9280_D, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800690C0 - five-argument forwarder with a computed sixth argument
// ---------------------------------------------------------------------------

/// Forwards five arguments to `0x8016A7F0`, appending a "not the `-1` mask"
/// flag as the sixth.
///
/// `r8` is built from `r4`: `1` unless `r4 + 0x10000 == 0xFFFF`, i.e. unless
/// `r4 == 0xFFFFFFFF`. The callee really does take six words (`0x8016A7F0`
/// moves `r8` into `r31` and passes it as `r7` to `0x8016E630`), so the flag is
/// part of its contract and not a stray register.
///
/// This is the "clear/allocate a scratch block" entry that the HUD and stage
/// modules call as `0x800690C0(list, -1, 0x80377C48, 0, 0x20)`.
///
/// # Original
/// - Ghidra: `FUN_800690c0` at `0x800690C0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800690c0_FUN_800690c0.c`
/// - observed: the body is `addis`/`li`/`cmpli`/`bne`/`ori` then `b 0x8016A7F0`,
///   which is a tail branch, so the 24-byte size is the real extent.
/// - observed: the export prints `FUN_8016a7f0()` with no arguments and drops
///   the computed `r8`; the raw stream carries both.
///
/// # Arguments
/// - `a0`..`a4`: `r3..r7`, forwarded unchanged.
///
/// # Returns
/// Nothing. The `b` forwards `r3` if the callee returns one, but `0x8016A7F0`
/// is `void` in the export, so none is claimed here.
///
/// # Side effects
/// Whatever `0x8016A7F0` does.
///
/// # Safety
/// The five arguments must be accepted by `0x8016A7F0`.
///
/// # Confidence
/// high - five instructions plus a tail branch, all literal.
pub unsafe fn fn_800690c0(a0: u32, a1: u32, a2: u32, a3: u32, a4: u32) {
    let extra = (a1 != 0xFFFF_FFFF) as u32;
    platform::call6(FN_8016A7F0_F, a0, a1, a2, a3, a4, extra);
}

// ---------------------------------------------------------------------------
// 0x800690E0 - one-instruction tail branch to 0x8016A8E0
// ---------------------------------------------------------------------------

/// Tail-branches to `0x8016A8E0` with its argument unchanged.
///
/// `0x8016A8E0` is the "detach/release a scratch block" half of the pair opened
/// by [`fn_800690c0`]; every caller in the image reaches it through this
/// four-byte thunk, and this module already formats the same target as
/// [`W92_MODEL_FLUSH_8016A8E0`].
///
/// # Original
/// - Ghidra: `FUN_800690e0` at `0x800690E0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800690e0_thunk_FUN_8016a8e0.c`
/// - observed: the only instruction is `b 0x8016A8E0` at `0x800690E0`, followed
///   by padding up to `0x800690F0`, so the 4-byte `functions.tsv` size is the
///   real extent. Ghidra named the row `thunk_FUN_8016a8e0` and printed the
///   inlined body of the target, which is why the export looks 60 lines long.
///
/// # Arguments
/// - `arg`: `r3`, forwarded unchanged.
///
/// # Returns
/// The word `0x8016A8E0` leaves in `r3`.
///
/// # Side effects
/// Whatever `0x8016A8E0` does.
///
/// # Safety
/// `arg` must be accepted by `0x8016A8E0`.
///
/// # Confidence
/// high - a single `b`, and the target is the documented detach entry of the
/// `0x800690C0` pair.
pub unsafe fn fn_800690e0(arg: u32) -> u32 {
    platform::call1(W92_MODEL_FLUSH_8016A8E0, arg)
}
