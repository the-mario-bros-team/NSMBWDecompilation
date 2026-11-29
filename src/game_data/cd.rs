//! `dCd_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs`, `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8008EBE0
// ---------------------------------------------------------------------------

/// Destroys and frees the four stage objects.
///
/// The pointer in [`G_STAGE_OBJECTS`] is cleared first, then the array of four
/// 0x3B0-byte objects is destroyed through Metrowerks `__destroy_arr` with
/// [`STAGE_OBJECT_DTOR`], and the array itself is freed with [`DELETE_ONE`].
/// A null pointer is a no-op.
///
/// # Original
/// - Ghidra: `FUN_8008ebe0` at `0x8008EBE0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008ebe0_FUN_8008ebe0.c`
/// - observed: `iVar1 = *(r13-0x57E8); if (iVar1 != 0) { *(r13-0x57E8) = 0;
///   FUN_802dca98(iVar1,FUN_8008eba0,0x3b0,4); FUN_802b9280(iVar1); }`.
///
/// # Side effects
/// Clears [`G_STAGE_OBJECTS`] and frees the stage-object array.
///
/// # Safety
/// Either no stage objects exist, or the pointer is a live four-element array
/// allocated as a single block.
///
/// # Confidence
/// high - the null test, clear-before-destroy order and both calls are observed.
pub unsafe fn stage_objects_release() {
    let objects = read_u32(G_STAGE_OBJECTS) as usize;
    if objects != 0 {
        write_u32(G_STAGE_OBJECTS, 0);
        platform::call4(
            DESTROY_ARRAY,
            objects as u32,
            STAGE_OBJECT_DTOR as u32,
            0x3b0,
            4,
        );
        platform::call1(DELETE_ONE, objects as u32);
    }
}
}

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005EE70 - stage record by slot index
// ---------------------------------------------------------------------------

/// Returns the `0x3B0`-byte record for `index`, or `0` when its `+0x2C` word is
/// clear.
///
/// # Original
/// - Ghidra: `FUN_8005EE70` at `0x8005EE70` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005ee70_FUN_8005ee70.c`
///
/// # Arguments
/// - `index`: record index (the export does not mask it).
///
/// # Returns
/// `table + index * 0x3B0`, or `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// [`W18_STAGE_TABLE_80429E98`] must hold a readable record table long enough
/// for `index`.
///
/// # Confidence
/// high - this is the indexed form of the host-side `w18_stage_record` helper
/// already used at `0x8004E8xx`.
pub unsafe fn fn_8005ee70(index: usize) -> usize {
    let table = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize;
    let record = table + index * W88_RECORD_STRIDE;
    if platform::read_u32(record + 0x2C) != 0 {
        record
    } else {
        0
    }
}
}

