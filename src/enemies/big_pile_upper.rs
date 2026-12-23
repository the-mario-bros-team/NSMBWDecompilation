//! `daEnBigPileUpper_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DaEnBigPile, DaEnBigPileUpper};

/// Module data at `0x80B2_B3B0`.
const REC_80B2B3B0: usize = 0x80B2_B3B0;
/// Module data at `0x80B2_B3D4`.
const REC_80B2B3D4: usize = 0x80B2_B3D4;
/// Module data at `0x80B2_B3F8`.
const PARAM_80B2B3F8: usize = 0x80B2_B3F8;


/// Initialises the actor as block-family variant 4 (type byte `+0x6A6 = 3`).
///
/// The two records are the `-y` pair `0x80B2B3B0`/`0x80B2B3D4` and the float
/// block is `0x80B2B3F8` (`-1.0, 1.0, -16.0, 16.0`). As in variant 3 there is no
/// `0x80167B20` blend in the export.
///
/// The matching destructor is `0x80A17FF0`, the first function of the next pass;
/// its export is byte-identical to [`big_pile_under_destruct_and_free_80a17ca0`].
///
/// # Original
/// - Ghidra: `FUN_80a17e20` at `0x80A17E20` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17e20_FUN_80a17e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor created by [`da_en_big_pile_left_c_class_init`].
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
pub unsafe fn big_pile_upper_init_cc_and_params_80a17e20(this: usize) {
    let act = DActor::at(this);
    let upper = DaEnBigPileUpper::at(this);
    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        crate::platform::rel(REC_80B2B3B0) as u32,
    );
    call3(
        D_CC_SET,
        upper.record_list_addr(),
        this as u32,
        crate::platform::rel(REC_80B2B3D4) as u32,
    );

    upper.set_block_type(3);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(PARAM_80B2B3F8) + index * 4),
        );
    }

    call1(D_CC_ENTRY, act.cc().addr);
    call1(D_CC_ENTRY, upper.record_list_addr());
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
pub unsafe fn big_pile_upper_destruct_and_free_80a17ff0(this: usize, mode: i32) -> u32 {
    let sup = DaEnBigPile::at(this);
    let upper = DaEnBigPileUpper::at(this);
    if this != 0 {
        call2(D_CC_DT, upper.record_list_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, sup.unk_5b8_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_PAT_DT, sup.unk_588_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, sup.unk_544_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, sup.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this as u32
}
