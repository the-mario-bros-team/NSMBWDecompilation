//! `dMarioMdl_c`, the player model for Mario and Luigi.
//!
//! It builds on the common player model (`dPlayerMdl_c`, constructed by
//! `0x800D2DD0`) and adds the choice of head. Start at [`d_mario_mdl_ctor`], the
//! constructor; [`d_mario_mdl_set_head_id`] picks the head.

#![allow(unused_imports)]

use crate::game::layouts::{DMarioMdlC};
use crate::game::layouts::{DMarioMdl};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CAA10
// ---------------------------------------------------------------------------

/// `setHeadID`: selects the head model (`+0x86C`); head 1 also sets bit 0 of
/// `+0x17C`.
///
/// While the global at `0x80429CE8` is set, character 0 is forced to
/// head 1 with that bit clear.
///
/// # Original
/// - Ghidra: `FUN_800caa10` at `0x800CAA10` (92 bytes)
/// - Symbol: `dMarioMdl_c::setHeadID(dMarioMdl_c::HeadType_e)`
/// - Evidence: `work/ghidra/main-gb/export/800caa10_FUN_800caa10.c`
/// - observed: the `*(int *)(unaff_r13 + -0x5998) != 0` guard with
///   `*(char *)(param_1 + 0x151) == '\0'`, the `+0x86C = 1` and
///   `+0x17C &= 0xfffffffe` arm, then `+0x86C = param_2` and the
///   `& 0xfffffffe`/`| 1` pair.
///
/// # Arguments
/// - `this`: lift object.
/// - `state`: requested state word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x86C` and bit `0` of `+0x17C`.
///
/// # Safety
/// `this` must be writable through `+0x86F`.
///
/// # Confidence
/// high - the guard, the two fields and the bit operations are literal.
pub unsafe fn d_mario_mdl_set_head_id(this: usize, state: i32) {
    let cave = read_u32(W85_G_CAVE_ACTIVE);
    if cave != 0 && DMarioMdl::at(this).character() == 0 {
        DMarioMdl::at(this).set_head_id(1);
        DMarioMdl::at(this).set_unk_17c(DMarioMdl::at(this).unk_17c() & 0xffff_fffe);
        return;
    }
    DMarioMdl::at(this).set_head_id(state as u32);
    if state == 1 {
        DMarioMdl::at(this).set_unk_17c(DMarioMdl::at(this).unk_17c() | 1);
    } else {
        DMarioMdl::at(this).set_unk_17c(DMarioMdl::at(this).unk_17c() & 0xffff_fffe);
    }
}

// ---------------------------------------------------------------------------
// 0x800CA060
// ---------------------------------------------------------------------------

/// Constructs a `dMarioMdl_c` for player `player` and returns it.
///
/// # Original
/// - Ghidra: `FUN_800ca060` at `0x800CA060` (192 bytes)
/// - Symbol: `dMarioMdl_c::__ct(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/800ca060_FUN_800ca060.c`
/// - observed: `*param_1 = &DAT_803175e0;`, `param_1[0x209] = 0;`,
///   `FUN_802dc9a0(param_1 + 0x20a,FUN_8016a2f0,FUN_8016a340,0xc,2);`,
///   `FUN_8016a5e0(param_1 + 0x213);`, the `&PTR_s_Mario_802f1080 +
///   (uint)*(byte *)((int)param_1 + 0x151) * 0xe` row and `param_1[0x1df] = 0x10`.
///
/// # Arguments
/// - `this`: record to build.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Allocates the `0xc`-stride array and writes the record header.
///
/// # Safety
/// `this` must be writable for `0x874` bytes.
///
/// # Confidence
/// high - the vtable, the array-builder arguments and every word store are
/// literal; only the two pivot tables' roles are unknown.
/// `player` is the incoming `r4`, live into the base constructor `0x800D2DD0`
/// (its `0x800D5330` keeps it: `mr r30,r4`).
pub unsafe fn d_mario_mdl_ctor(this: usize, player: u32) -> usize {
    platform::call2(0x800D_2DD0, this as u32, player);
    DMarioMdlC::at(this).set_unk_0(0x8031_75E0);
    DMarioMdl::at(this).set_unk_824(0);
    platform::call5(
        0x802D_C9A0,
        (this + 0x828) as u32,
        0x8016_A2F0,
        0x8016_A340,
        0xc,
        2,
    );
    DMarioMdl::at(this).set_unk_844(0);
    DMarioMdl::at(this).set_unk_840(0x8032_95D8);
    DMarioMdl::at(this).set_unk_848(0);
    platform::call1(0x8016_A5E0, (this + 0x84C) as u32);
    DMarioMdl::at(this).set_unk_840(0x8032_9548);
    DMarioMdl::at(this).set_unk_868(0);
    DMarioMdl::at(this).set_head_id(0);
    DMarioMdl::at(this).set_unk_870(0);
    // observed: `&PTR_s_Mario_802f1080 + byte * 0xe` in Ghidra's `int *`
    // arithmetic, i.e. `0x38` bytes per row.
    let row = W93_CHARACTER_ROWS + DMarioMdl::at(this).character() as usize * 0x38;
    DMarioMdl::at(this).set_character_name(row as u32);
    DMarioMdl::at(this).set_unk_77c(0x10);
    this
}

// ---------------------------------------------------------------------------
// 0x800CA120
// ---------------------------------------------------------------------------

/// Destructs a `dMarioMdl_c`, freeing it when `size` is positive.
///
/// # Original
/// - Ghidra: `FUN_800ca120` at `0x800CA120` (128 bytes)
/// - Symbol: `dMarioMdl_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800ca120_FUN_800ca120.c`
/// - observed: `if (param_1 != 0) { FUN_80166a70(param_1 + 0x840,0xffffffff);
///   FUN_802dca98(param_1 + 0x828,FUN_8016a340,0xc,2); FUN_800d30e0(param_1,0);
///   if (0 < param_2) { FUN_802b9280(param_1); } } return param_1;`
///
/// # Arguments
/// - `this`: record to release (`0` is accepted).
/// - `size`: when positive, the record is freed as well.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the embedded array and the pivot block; may free `this`.
///
/// # Safety
/// `this` must be a record built by [`d_mario_mdl_ctor`] (or `0`).
///
/// # Confidence
/// high - the guard and all four calls with their literal arguments are
/// printed in the export.
pub unsafe fn d_mario_mdl_dtor(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(0x8016_6A70, (this + 0x840) as u32, 0xffff_ffff);
        platform::call4(0x802D_CA98, (this + 0x828) as u32, 0x8016_A340, 0xc, 2);
        platform::call2(0x800D_30E0, this as u32, 0);
        if size > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CA1A0
// ---------------------------------------------------------------------------

/// `initialize`: initializes the common player model, then selects head 0.
///
/// # Original
/// - Ghidra: `FUN_800ca1a0` at `0x800CA1A0` (56 bytes)
/// - Symbol: `dMarioMdl_c::initialize()`
/// - Evidence: `work/ghidra/main-gb/export/800ca1a0_FUN_800ca1a0.c`
/// - observed: `FUN_800d3280();` and `FUN_800caa10(param_1,0);`.
///
/// # Arguments
/// - `this`: lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the cave overlay (`0x800D3280`) and sets the lift state to idle.
///
/// # Safety
/// `this` must be a lift object.
///
/// # Confidence
/// high - both calls are literal; `0x800CAA10` is already translated here.
pub unsafe fn d_mario_mdl_initialize(this: usize) {
    platform::call1(0x800D_3280, this as u32);
    d_mario_mdl_set_head_id(this, 0);
}
