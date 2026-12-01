//! `daEnBigPileLeft_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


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
pub unsafe fn fn_80a17150() -> usize {
    let base = call1(FN_801628C0, 0x6D0) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, 0x8030_1BF8);
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        platform::write_u32(base + 0x584, 0);
        platform::write_u32(base + 0x588, DAT_803295D8);
        platform::write_u32(base + 0x58C, 0);
        platform::write_u32(base + 0x590, 0);
        call1(FN_8016A5E0, (base + 0x594) as u32);
        platform::write_u32(base + 0x588, DAT_80329548);
        platform::write_u32(base + 0x5B0, 0);
        platform::write_u32(base + 0x5B4, 0);
        platform::write_u32(base + 0x5B8, DAT_803295D8);
        platform::write_u32(base + 0x5BC, 0);
        platform::write_u32(base + 0x5C0, 0);
        call1(FN_8016A5E0, (base + 0x5C4) as u32);
        platform::write_u32(base + 0x5B8, DAT_80329578 as u32);
        platform::write_u32(base + 0x5E0, 0);
        call1(FN_8008C200, (base + 0x608) as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(W68_VT_80B368F8) as u32);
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
/// high - both record pointers, the type byte, the four copied words and the
/// blend call are literal, and the copied values were read from the REL image.
pub unsafe fn fn_80a17230(this: usize) {
    call3(
        FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B208) as u32,
    );
    call3(
        FN_8008C3E0,
        (this + 0x608) as u32,
        this as u32,
        crate::platform::rel(W68_REC_80B2B22C) as u32,
    );

    platform::write_u8(this + 0x6A6, 2);
    for (index, offset) in [0x648usize, 0x64C, 0x650, 0x654].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(W68_PARAM_80B2B250) + index * 4),
        );
    }

    call1(FN_8008C330, (this + 0x148) as u32);
    call1(FN_8008C330, (this + 0x608) as u32);
    call3_f64(
        FN_80167B20,
        read_f32(crate::platform::rel(W68_PARAM_80B2B250)) as f64,
        (this + 0x5B8) as u32,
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
pub unsafe fn fn_80a17550(this: usize, mode: i32) -> usize {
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
