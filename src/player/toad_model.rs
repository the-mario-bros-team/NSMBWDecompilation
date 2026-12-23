//! `dKinopioMdl_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DKinopioMdl};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800BD1E0
// ---------------------------------------------------------------------------

/// Returns the position record for the object's current layout mode.
///
/// Mode `2` selects `+0x824`, mode `3` selects `+0x850`, and every other value
/// falls back to `+0x668`.
///
/// # Original
/// - Ghidra: `FUN_800bd1e0` at `0x800BD1E0` (44 bytes)
/// - Symbol: `dKinopioMdl_c::getBodyTexAnm()`
/// - Evidence: `work/ghidra/main-gb/export/800bd1e0_FUN_800bd1e0.c`
/// - observed: `if (*(int *)(param_1 + 0x770) == 2) return param_1 + 0x824;`,
///   the `== 3` arm returning `param_1 + 0x850`, and
///   `return param_1 + 0x668;`.
///
/// # Arguments
/// - `this`: owner object; the mode word is at `+0x770`.
///
/// # Returns
/// Address of the selected `0x2C`-byte record (the stride is inferred from the
/// `0x850 - 0x824` gap).
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// high - the mode word and all three offsets are literal.
pub unsafe fn fn_800bd1e0(this: usize) -> usize {
    match DKinopioMdl::at(this).unk_770() {
        2 => this + 0x824,
        3 => this + 0x850,
        _ => this + 0x668,
    }
}

// ---------------------------------------------------------------------------
// 0x800BCB80
// ---------------------------------------------------------------------------

/// Constructs the large panel object and installs its embedded interfaces.
///
/// After the base constructor `0x800D2DD0` the object takes vtable
/// `0x80315EE8` and two interface pairs: `+0x824`/`+0x828`/`+0x82C` plus the
/// `+0x830` block, and `+0x850`/`+0x854`/`+0x858` plus the `+0x85C` block.
/// Each pair starts on `0x803295D8`, is initialised, and is then re-tagged
/// with `0x80329548`. The tail stores the `Kinopio` name pointer at `+0x778`
/// and the literal `0xF` at `+0x77C`.
///
/// # Original
/// - Ghidra: `FUN_800bcb80` at `0x800BCB80` (180 bytes)
/// - Symbol: `dKinopioMdl_c::__ct(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/800bcb80_FUN_800bcb80.c`
/// - observed: `FUN_800d2dd0();`, `*param_1 = &DAT_80315ee8;`,
///   `param_1[0x209] = &DAT_803295d8;`, the two
///   `FUN_8016a5e0(param_1 + 0x20c)` / `(param_1 + 0x217)` calls, the two
///   `= &DAT_80329548;` re-tags, `param_1[0x1de] = &PTR_s_Kinopio_802f0d80;`
///   and `param_1[0x1df] = 0xf;`.
///
/// # Arguments
/// - `this`: object to construct.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// One base-constructor call, five vtable stores, two block initialisers and
/// four counter clears.
///
/// # Safety
/// `this` must provide `0x880` writable bytes and the base constructor must
/// accept it in `r3`.
///
/// # Confidence
/// medium - every store is literal, but the base constructor is printed with no
/// explicit argument and is recovered from `r3`.
/// `player` is the incoming `r4`, live into the base constructor `0x800D2DD0`
/// (its `0x800D5330` keeps it: `mr r30,r4`).
pub unsafe fn fn_800bcb80(this: usize, player: u32) -> usize {
    platform::call2(W88_BASE_CTOR, this as u32, player);
    DKinopioMdl::at(this).set_unk_828(0);
    write_u32(this, W88_VT_80315EE8 as u32);
    DKinopioMdl::at(this).set_unk_824(W88_VT_803295D8 as u32);
    DKinopioMdl::at(this).set_unk_82c(0);
    platform::call1(W88_BLOCK_INIT, (this + 0x830) as u32);
    DKinopioMdl::at(this).set_unk_84c(0);
    DKinopioMdl::at(this).set_unk_824(W88_VT_80329548 as u32);
    DKinopioMdl::at(this).set_unk_850(W88_VT_803295D8 as u32);
    DKinopioMdl::at(this).set_unk_854(0);
    DKinopioMdl::at(this).set_unk_858(0);
    platform::call1(W88_BLOCK_INIT, (this + 0x85c) as u32);
    DKinopioMdl::at(this).set_unk_850(W88_VT_80329548 as u32);
    DKinopioMdl::at(this).set_unk_878(0);
    DKinopioMdl::at(this).set_unk_778(W88_TBL_KINOPIO as u32);
    DKinopioMdl::at(this).set_unk_77c(0xf);
    this
}
