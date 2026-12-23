//! `daFarBG_HIO_c`: 2 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DaFarBGHIO, FBase};
use crate::game::worldmap::*;


/// Initialises the `0x80`-byte screen/matrix record.
///
/// Writes the three `1.0` scale words, the two zero translation words, the
/// `0xFFFF` sentinel at `+0x24`, the two packed colour words at `+0x34` and
/// `+0x38`, then fills the `0x40`-byte flag tail with `1`.
///
/// # Original
/// - Ghidra: `FUN_80115A90` at `0x80115A90` (392 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115a90_FUN_80115a90.c`
///
/// # Arguments
/// * `record` - writable `0x80`-byte record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x00..+0x7F` as shown in the export.
///
/// # Safety
/// `record .. record + 0x80` must be writable.
///
/// # Confidence
/// high - every store, the two-entry loop and its `0x20`-byte stride are
/// literal.
pub unsafe fn da_far_bg_hio_construct(record: usize) {
    let far_bghio = DaFarBGHIO::at(record);
    FBase::at(record).set_id(platform::read_u32(W89_R2_5C20_ONE));
    FBase::at(record).set_params(platform::read_u32(W89_R2_5C20_ONE));
    crate::game::layouts::RecDaFarBgHioConstructRecord::at(record as usize).set_profile_name( platform::read_u32(W89_R2_5C20_ONE));
    crate::game::layouts::RecDaFarBgHioConstructRecord::at(record as usize).set_update_request( platform::read_u32(W89_R2_5C1C_ZERO));
    crate::game::layouts::RecDaFarBgHioConstructRecord::at(record as usize).set_manager( platform::read_u32(W89_R2_5C1C_ZERO));
    far_bghio.set_unk_14(platform::read_u32(W89_R2_5C20_ONE));
    for offset in 0x18..0x24 {
        crate::game::layouts::RecDaFarBgHioConstructRecord::at(record as usize).set_unk_0(offset, 0);
    }
    far_bghio.set_unk_24(0xFFFF);
    far_bghio.set_unk_26(0);
    far_bghio.set_unk_27(0);
    far_bghio.set_unk_28(0);
    far_bghio.set_unk_29(0);
    far_bghio.set_unk_2c(0);
    far_bghio.set_unk_30(0);
    far_bghio.set_unk_34(0xFFC8_9600);
    far_bghio.set_unk_38(0x053C_3200);
    far_bghio.set_unk_3c(0);
    far_bghio.set_unk_3d(0);
    far_bghio.set_unk_3e(0);
    for block in 0..2 {
        for index in 0..0x20 {
            crate::game::layouts::RecDaFarBgHioConstructRecord::at(record as usize).unk_3f(block).set_unk_3f(index, 1);
        }
    }
}

/// Releases an object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8011A410` at `0x8011A410` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011a410_FUN_8011a410.c`
///
/// # Arguments
/// * `object` - object to release; `0` is allowed.
/// * `free` - when positive, the allocator free runs (printed with no
///   argument by Ghidra).
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280`.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guard and the free call are literal.
pub unsafe fn da_far_bg_hio_destruct(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        platform::call1(FUN_802B9280, object as u32);
    }
    object
}
