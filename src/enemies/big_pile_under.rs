//! `daEnBigPileUnder_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DaEnBigPile, DaEnBigPileUnder};

/// Module data at `0x80B2_B330`.
const REC_80B2B330: usize = 0x80B2_B330;
/// Module data at `0x80B2_B354`.
const REC_80B2B354: usize = 0x80B2_B354;
/// Module data at `0x80B2_B378`.
const PARAM_80B2B378: usize = 0x80B2_B378;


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
pub unsafe fn big_pile_under_init_cc_and_params_80a17ad0(this: usize) {
    let act = DActor::at(this);
    let under = DaEnBigPileUnder::at(this);
    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        crate::platform::rel(REC_80B2B330) as u32,
    );
    call3(
        D_CC_SET,
        under.record_list_addr(),
        this as u32,
        crate::platform::rel(REC_80B2B354) as u32,
    );

    under.set_block_type(3);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(PARAM_80B2B378) + index * 4),
        );
    }

    call1(D_CC_ENTRY, act.cc().addr);
    call1(D_CC_ENTRY, under.record_list_addr());
}

/// Destructor of block-family variant 3; byte-identical to [`da_en_big_pile_left_destruct`].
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
/// high - the instruction sequence is identical to [`da_en_big_pile_left_destruct`].
pub unsafe fn big_pile_under_destruct_and_free_80a17ca0(this: usize, mode: i32) -> usize {
    let sup = DaEnBigPile::at(this);
    let under = DaEnBigPileUnder::at(this);
    if this != 0 {
        call2(D_CC_DT, under.record_list_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, sup.unk_5b8_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_PAT_DT, sup.unk_588_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, sup.unk_544_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, sup.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}
