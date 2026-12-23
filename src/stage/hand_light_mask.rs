//! `dHandLightMask_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DHandLightMask};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CCD90
// ---------------------------------------------------------------------------

/// Constructs the mask row record.
///
/// Installs the `0x80317830` vtable, copies the three-word row descriptor twice
/// (to `+4..+0xC` and `+0x10..+0x18`), clears the two `u16` fields at `+0x1C`
/// and `+0x1E`, and seeds `+0x20`/`+0x24` from the `r2-0x6700` float.
///
/// # Original
/// - Ghidra: `FUN_800ccd90` at `0x800CCD90` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ccd90_FUN_800ccd90.c`
/// - observed: `*param_1 = &DAT_80317830;`, the six
///   `DAT_80377dc8/DAT_80377dcc/DAT_80377dd0` loads, the two `u16` clears and
///   `param_1[8] = uVar1; param_1[9] = uVar1; param_1[10] = 0;` plus the three
///   trailing zero words.
///
/// # Arguments
/// - `this`: record to build.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the whole `0x38`-byte record.
///
/// # Safety
/// `this` must be writable through `+0x37`.
///
/// # Confidence
/// high - every store and the vtable are literal; the descriptor's role is
/// inferred from the duplicated copy.
pub unsafe fn d_hand_light_mask_construct(this: usize) {
    let hand_light_mask = DHandLightMask::at(this);
    hand_light_mask.set_unk_0(W85_VT_80317830 as u32);
    let a = read_u32(W85_ROW_DESCRIPTOR);
    let b = crate::game::layouts::GlbW85RowDescriptorAt80377dc8::at(W85_ROW_DESCRIPTOR as usize).unk_4();
    let c = crate::game::layouts::GlbW85RowDescriptorAt80377dc8::at(W85_ROW_DESCRIPTOR as usize).unk_8();
    hand_light_mask.set_unk_4(a);
    hand_light_mask.set_unk_8(b);
    hand_light_mask.set_unk_c(c);
    hand_light_mask.set_unk_10(a);
    hand_light_mask.set_unk_14(b);
    hand_light_mask.set_unk_18(c);
    hand_light_mask.set_unk_1c(0);
    hand_light_mask.set_unk_1e(0);
    let zero = read_u32(W85_F_6700);
    hand_light_mask.set_unk_20(zero);
    hand_light_mask.set_unk_24(zero);
    hand_light_mask.set_unk_28(0);
    hand_light_mask.set_unk_2c(0);
    hand_light_mask.set_unk_30(0);
    hand_light_mask.set_unk_34(0);
}

// ---------------------------------------------------------------------------
// 0x800CCE00
// ---------------------------------------------------------------------------

/// Builds the two child records of a mask overlay.
///
/// Opens the `0x800`-byte mask stream on the `r13-0x4870` heap, allocates the
/// `0x34`-byte cave-mask record and the `0xc`-byte helper, binds the helper to
/// the record with `0x800CB490(...,1,5)` and closes the stream.
///
/// # Original
/// - Ghidra: `FUN_800cce00` at `0x800CCE00` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cce00_FUN_800cce00.c`
/// - observed: `FUN_8016a960(param_2,0x800,*(undefined4 *)(unaff_r13 + -0x4870),
///   s_daMask_c__m_allocator_80317818,0x20,0);`, the two
///   `FUN_802b9210(0x34)`/`(0xc)` allocations, `FUN_800cafd0(iVar1,
///   &DAT_80359c50)`, `FUN_800cb470();`,
///   `FUN_800cb490(uVar2,param_2,*(undefined4 *)(param_1 + 0x30),1,5);` and
///   `FUN_8016a9b0(param_2);`.
///
/// # Arguments
/// - `this`: mask overlay whose `+0x30`/`+0x28` slots receive the records.
/// - `archive`: mask archive handle.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Allocates two records and opens/closes the archive stream.
///
/// # Safety
/// `this` must be writable at `+0x28`/`+0x30` and the mask archive mounted.
///
/// # Confidence
/// high - the loader arguments, the two allocations and the five-word bind are
/// literal.
pub unsafe fn d_hand_light_mask_create(this: usize, archive: u32) -> u32 {
    let hand_light_mask = DHandLightMask::at(this);
    platform::call6(
        0x8016_A960,
        archive,
        0x800,
        read_u32(W93_G_MASK_HEAP),
        W93_S_MASK_ALLOC as u32,
        0x20,
        0,
    );
    let mut record = platform::call1(0x802B_9210, 0x34) as usize;
    if record != 0 {
        record = crate::platform::in_frame(0x800C_AFD0, || quad_construct(record, 0x8035_9C50));
    } else {
        record = 0;
    }
    hand_light_mask.set_unk_30(record as u32);
    let mut helper = platform::call1(0x802B_9210, 0xc) as usize;
    if helper != 0 {
        d_mask_construct(helper);
    } else {
        helper = 0;
    }
    hand_light_mask.set_unk_28(helper as u32);
    platform::call5(0x800C_B490, helper as u32, archive, record as u32, 1, 5);
    platform::call1(0x8016_A9B0, archive);
    1
}
