//! `daEnBigPileUnder_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Initialises the actor as block-family variant 3 (type byte `+0x6A6 = 3`).
///
/// The two records are the `+y` pair `0x80B2B330`/`0x80B2B354` and the float
/// block is `0x80B2B378` (`-16.0, 16.0, -1.0, 1.0`). Unlike the first two
/// variants there is **no** `0x80167B20` animation blend in the export, so none
/// is emitted here.
///
/// # Original
/// - Ghidra: `FUN_80a17ad0` at `0x80A17AD0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17ad0_FUN_80a17ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor created by [`fn_80a17150`].
///
/// # Side effects
/// Rebuilds two record lists, writes five words and resets both lists.
///
/// # Safety
/// `this` must be a live actor; both list owners must be initialised.
///
/// # Confidence
/// high - both record pointers, the type byte and the four copied words are
/// literal; the absence of the blend call matches the export.
pub unsafe fn fn_80a17ad0(this: usize) {
    call3(
        FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B330) as u32,
    );
    call3(
        FN_8008C3E0,
        (this + 0x608) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B354) as u32,
    );

    platform::write_u8(this + 0x6A6, 3);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(W68_PARAM_80B2B378) + index * 4),
        );
    }

    call1(FN_8008C330, (this + 0x148) as u32);
    call1(FN_8008C330, (this + 0x608) as u32);
}

/// Destructor of block-family variant 3; byte-identical to [`fn_80a17550`].
///
/// # Original
/// - Ghidra: `FUN_80a17ca0` at `0x80A17CA0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17ca0_FUN_80a17ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor to tear down; zero is accepted and returned unchanged.
/// - `mode`: positive values also free the actor's memory.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys five sub-objects and may free the actor.
///
/// # Safety
/// `this` must be a live actor; every holder must still be initialised.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80a17550`].
pub unsafe fn fn_80a17ca0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(FN_8008C260, (this + 0x608) as u32, 0xFFFF_FFFF);
        call2(FN_801676A0, (this + 0x5B8) as u32, 0xFFFF_FFFF);
        call2(FN_80166A70, (this + 0x588) as u32, 0xFFFF_FFFF);
        call2(FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, this as u32, 0);
        if mode > 0 {
            call1(FN_80162920, this as u32);
        }
    }
    this
}
