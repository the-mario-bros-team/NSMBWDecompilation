//! `daEnBigPileRight_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Initialises the actor as block-family variant 2 (type byte `+0x6A6 = 2`).
///
/// Same shape as [`fn_80a17230`] but with the mirrored records `0x80B2B298` and
/// `0x80B2B2BC` (the `-x` pair) and the float block `0x80B2B2E0`
/// (`16.0, -16.0, 1.0, -1.0`); the animation blend uses the first of those.
///
/// # Original
/// - Ghidra: `FUN_80a176d0` at `0x80A176D0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a176d0_FUN_80a176d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor created by [`fn_80a17150`].
///
/// # Side effects
/// Rebuilds two record lists, writes five words and applies one animation
/// blend.
///
/// # Safety
/// `this` must be a live actor; both list owners and the animation holder must
/// be initialised.
///
/// # Confidence
/// high - the export differs from [`fn_80a17230`] only in the four constant
/// addresses, all of which are literal.
pub unsafe fn fn_80a176d0(this: usize) {
    call3(
        FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B298) as u32,
    );
    call3(
        FN_8008C3E0,
        (this + 0x608) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B2BC) as u32,
    );

    platform::write_u8(this + 0x6A6, 2);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(W68_PARAM_80B2B2E0) + index * 4),
        );
    }

    call1(FN_8008C330, (this + 0x148) as u32);
    call1(FN_8008C330, (this + 0x608) as u32);
    call3_f64(
        FN_80167B20,
        read_f32(crate::platform::rel(W68_PARAM_80B2B2E0)) as f64,
        (this + 0x5B8) as u32,
        0,
    );
}

/// Destructor of block-family variant 2; byte-identical to [`fn_80a17550`].
///
/// # Original
/// - Ghidra: `FUN_80a17950` at `0x80A17950` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17950_FUN_80a17950.c`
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
pub unsafe fn fn_80a17950(this: usize, mode: i32) -> usize {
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
