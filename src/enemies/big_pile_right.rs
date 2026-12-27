//! `daEnBigPileRight_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DaEnBigPile, DaEnBigPileRight};

/// Module data at `0x80B2_B298`.
const REC_80B2B298: usize = 0x80B2_B298;
/// Module data at `0x80B2_B2BC`.
const REC_80B2B2BC: usize = 0x80B2_B2BC;
/// Module data at `0x80B2_B2E0`.
const PARAM_80B2B2E0: usize = 0x80B2_B2E0;


/// Initialises the actor as block-family variant 2 (type byte `+0x6A6 = 2`).
///
/// Same shape as [`big_pile_left_init_cc_and_params_80a17230`] but with the mirrored records `0x80B2B298` and
/// `0x80B2B2BC` (the `-x` pair) and the float block `0x80B2B2E0`
/// (`16.0, -16.0, 1.0, -1.0`); unlike the left variant, the animation blend uses the
/// third of those (`lfs f1,0x50(r31)` = `0x80B2B2E8`, `1.0`).
///
/// # Original
/// - Ghidra: `FUN_80a176d0` at `0x80A176D0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a176d0_FUN_80a176d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor created by [`da_en_big_pile_left_c_class_init`].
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
/// high - the listing differs from [`big_pile_left_init_cc_and_params_80a17230`] in the four constant
/// addresses and in the blend's float offset (`0x50`, not `0x48`), all literal.
pub unsafe fn big_pile_right_init_cc_and_params_80a176d0(this: usize) {
    let act = DActor::at(this);
    let right = DaEnBigPileRight::at(this);
    let sup = DaEnBigPile::at(this);
    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        crate::platform::rel(REC_80B2B298) as u32,
    );
    call3(
        D_CC_SET,
        right.record_list_addr(),
        this as u32,
        crate::platform::rel(REC_80B2B2BC) as u32,
    );

    right.set_block_type(2);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(PARAM_80B2B2E0) + index * 4),
        );
    }

    call1(D_CC_ENTRY, act.cc().addr);
    call1(D_CC_ENTRY, right.record_list_addr());
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        read_f32(crate::platform::rel(PARAM_80B2B2E0) + 8) as f64,
        sup.unk_5b8_addr(),
        0,
    );
}

/// Destructor of block-family variant 2; byte-identical to [`da_en_big_pile_left_destruct`].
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
/// high - the instruction sequence is identical to [`da_en_big_pile_left_destruct`].
pub unsafe fn big_pile_right_destruct_and_free_80a17950(this: usize, mode: i32) -> usize {
    let right = DaEnBigPileRight::at(this);
    let sup = DaEnBigPile::at(this);
    if this != 0 {
        call2(D_CC_DT, right.record_list_addr(), 0xFFFF_FFFF);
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
