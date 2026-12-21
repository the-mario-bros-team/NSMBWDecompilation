//! `daEnBigPileUpper_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Initialises the actor as block-family variant 4 (type byte `+0x6A6 = 3`).
///
/// The two records are the `-y` pair `0x80B2B3B0`/`0x80B2B3D4` and the float
/// block is `0x80B2B3F8` (`-1.0, 1.0, -16.0, 16.0`). As in variant 3 there is no
/// `0x80167B20` blend in the export.
///
/// The matching destructor is `0x80A17FF0`, the first function of the next pass;
/// its export is byte-identical to [`fn_80a17ca0`].
///
/// # Original
/// - Ghidra: `FUN_80a17e20` at `0x80A17E20` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17e20_FUN_80a17e20.c`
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
pub unsafe fn fn_80a17e20(this: usize) {
    call3(
        FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B3B0) as u32,
    );
    call3(
        FN_8008C3E0,
        (this + 0x608) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B3D4) as u32,
    );

    platform::write_u8(this + 0x6A6, 3);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(W68_PARAM_80B2B3F8) + index * 4),
        );
    }

    call1(FN_8008C330, (this + 0x148) as u32);
    call1(FN_8008C330, (this + 0x608) as u32);
}

/// Releases the `daikonbou` actor's four holders and returns it.
///
/// # Original
/// - Ghidra: `FUN_80a17ff0` at `0x80A17FF0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17ff0_FUN_80a17ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; zero is accepted and returned unchanged.
/// - `mode`: when positive the base object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases `+0x608`, `+0x5B8`, `+0x588`, `+0x544` and `+0x524`, runs the base
/// teardown `0x80095130(this, 0)` and, for a positive mode, `0x80162920`.
///
/// # Safety
/// `this` must be a live actor with five initialised holders.
///
/// # Confidence
/// high - the five holder releases, the guard and the base teardown are
/// literal.
pub unsafe fn fn_80a17ff0(this: usize, mode: i32) -> u32 {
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
    this as u32
}
