//! `dKinopioMdl_c`, the player model for the Toads.
//!
//! It builds on the common player model (`dPlayerMdl_c`, constructed by
//! `0x800D2DD0`) and holds two texture animations of its own. Start at
//! [`d_kinopio_mdl_ctor`], the constructor.

#![allow(unused_imports)]

use crate::game::layouts::{DKinopioMdlC};
use crate::game::layouts::{DKinopioMdl};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800BD1E0
// ---------------------------------------------------------------------------

/// `getBodyTexAnm`: the body texture animation chosen by the word at `+0x770`:
/// 2 gives the one at `+0x824`, 3 the one at `+0x850`, anything else `+0x668`.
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
pub unsafe fn d_kinopio_mdl_get_body_tex_anm(this: usize) -> usize {
    match DKinopioMdl::at(this).unk_770() {
        2 => this + 0x824,
        3 => this + 0x850,
        _ => this + 0x668,
    }
}

// ---------------------------------------------------------------------------
// 0x800BCB80
// ---------------------------------------------------------------------------

/// Constructs a `dKinopioMdl_c` for player `player` and returns it.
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
pub unsafe fn d_kinopio_mdl_ctor(this: usize, player: u32) -> usize {
    platform::call2(W88_BASE_CTOR, this as u32, player);
    DKinopioMdl::at(this).set_unk_828(0);
    DKinopioMdlC::at(this).set_unk_0(W88_VT_80315EE8 as u32);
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
    DKinopioMdl::at(this).set_character_name(W88_TBL_KINOPIO as u32);
    DKinopioMdl::at(this).set_unk_77c(0xf);
    this
}
