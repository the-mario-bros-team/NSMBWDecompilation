//! `daEnBigPileLeft_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DaEnBigPile, DaEnBigPileLeft};

/// Final vtable of daEnBigPileLeft_c, stored at +0x60 last.
const CLASS_VTABLE: usize = 0x80B3_68F8;
/// Module data at `0x80B2_B208`.
const REC_80B2B208: usize = 0x80B2_B208;
/// Module data at `0x80B2_B22C`.
const REC_80B2B22C: usize = 0x80B2_B22C;
/// Module data at `0x80B2_B250`.
const PARAM_80B2B250: usize = 0x80B2_B250;


/// Allocates and constructs one `0x6D0`-byte block actor, shared by the four
/// variants.
///
/// Observed layout: temporary class vtable `0x80301BF8` at `+0x060`, model block
/// at `+0x524`, owner object at `+0x544`, two polymorphic animation holders at
/// `+0x588` (inner object `+0x594`, final vtable `0x80329548`) and `+0x5B8`
/// (inner object `+0x5C4`, final vtable `0x80329578`), an `0x8008C200` object at
/// `+0x608`, and finally class vtable `0x80B368F8`. Every holder starts with the
/// `0x803295D8` vtable that `0x8016A5E0` later replaces.
///
/// # Original
/// - Ghidra: `FUN_80a17150` at `0x80A17150` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17150_FUN_80a17150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates `0x6D0` bytes and runs six sub-object constructors.
///
/// # Safety
/// The allocator and every sub-object constructor must be callable.
///
/// # Confidence
/// high - allocation size, both vtables of each holder, every offset and the
/// final class vtable are literal.
pub unsafe fn da_en_big_pile_left_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x6D0) as usize;
    let base_left = DaEnBigPileLeft::at(base as usize);
    let base_sup = DaEnBigPile::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, 0x8030_1BF8);
        call1(D_HEAP_ALLOCATOR_CT, base_sup.unk_524_addr());
        base_sup.set_unk_540(0);
        call1(MDL_CT, base_sup.unk_544_addr());
        base_sup.set_unk_584(0);
        platform::write_u32(base_sup.unk_588_addr() as usize, DAT_803295D8);
        base_left.set_unk_58c(0);
        base_left.set_unk_590(0);
        call1(M_ALLOCATOR_CT, base_left.unk_594_addr());
        platform::write_u32(base_sup.unk_588_addr() as usize, DAT_80329548);
        base_left.set_unk_5b0(0);
        base_sup.set_unk_5b4(0);
        platform::write_u32(base_sup.unk_5b8_addr() as usize, DAT_803295D8);
        base_left.set_unk_5bc(0);
        base_left.set_unk_5c0(0);
        call1(M_ALLOCATOR_CT, base_left.unk_5c4_addr());
        platform::write_u32(base_sup.unk_5b8_addr() as usize, DAT_80329578 as u32);
        base_left.set_unk_5e0(0);
        call1(D_CC_CT, base_left.record_list_addr());
        platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VTABLE) as u32);
    }
    base
}

/// Initialises the actor as block-family variant 1 (type byte `+0x6A6 = 2`).
///
/// Both record lists at `+0x148` and `+0x608` are rebuilt against the actor with
/// `0x8008C3E0` (records `0x80B2B208` and `0x80B2B22C`, i.e. the `+x` pair),
/// the four floats of `0x80B2B250` (`1.0, -1.0, 16.0, -16.0`) are copied to
/// `+0x648..+0x654`, both lists are reset with `0x8008C330`, and `0x80167B20`
/// blends the first of those floats into the `+0x5B8` animation.
///
/// # Original
/// - Ghidra: `FUN_80a17230` at `0x80A17230` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17230_FUN_80a17230.c`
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
/// high - both record pointers, the type byte, the four copied words and the
/// blend call are literal, and the copied values were read from the REL image.
pub unsafe fn big_pile_left_init_cc_and_params_80a17230(this: usize) {
    let act = DActor::at(this);
    let left = DaEnBigPileLeft::at(this);
    let sup = DaEnBigPile::at(this);
    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        crate::platform::rel(REC_80B2B208) as u32,
    );
    call3(
        D_CC_SET,
        left.record_list_addr(),
        this as u32,
        crate::platform::rel(REC_80B2B22C) as u32,
    );

    left.set_block_type(2);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(PARAM_80B2B250) + index * 4),
        );
    }

    call1(D_CC_ENTRY, act.cc().addr);
    call1(D_CC_ENTRY, left.record_list_addr());
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        read_f32(crate::platform::rel(PARAM_80B2B250)) as f64,
        sup.unk_5b8_addr(),
        0,
    );
}

/// Destructor of block-family variant 1: releases the five embedded objects in
/// reverse construction order.
///
/// Observed sequence: the `+0x608` list (`0x8008C260`), the `+0x5B8` animation
/// (`0x801676A0`), the `+0x588` holder (`0x80166A70`), the `+0x544` model holder
/// (`0x80169D20`), the `+0x524` model block (`0x80069060`), the base actor
/// (`0x80095130`), and finally the allocation itself when `mode > 0`.
///
/// # Original
/// - Ghidra: `FUN_80a17550` at `0x80A17550` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17550_FUN_80a17550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor to tear down; zero is accepted and returned unchanged.
/// - `mode`: positive values also free the actor's memory.
///
/// # Returns
/// `this`, as the export returns its first argument.
///
/// # Side effects
/// Destroys five sub-objects and may free the actor.
///
/// # Safety
/// `this` must be a live actor; every holder must still be initialised.
///
/// # Confidence
/// high - the five destructors, their order, the zero guard and the mode test
/// are literal.
pub unsafe fn da_en_big_pile_left_destruct(this: usize, mode: i32) -> usize {
    let left = DaEnBigPileLeft::at(this);
    let sup = DaEnBigPile::at(this);
    if this != 0 {
        call2(D_CC_DT, left.record_list_addr(), 0xFFFF_FFFF);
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
