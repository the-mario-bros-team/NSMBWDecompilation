//! `daEnYajirushi_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0x550`-byte actor of the `0x80B29xxx` block.
///
/// # Original
/// - Ghidra: `FUN_80b29dd0` at `0x80B29DD0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29dd0_FUN_80b29dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x550` bytes, runs the base actor constructor, installs the BSS
/// vtable `0x80B6DF28` at `+0x60`, initialises `+0x524`, clears `+0x540` and
/// constructs the owner object at `+0x544`.
///
/// # Safety
/// The allocator and both base constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable, the three field offsets and the four calls are
/// literal.
pub unsafe fn da_en_yajirushi_c_class_init() -> usize {
    let base = call1(FN_801628C0, 0x0550) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(W129_VT_80B6DF28));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_8016A2F0, (base + 0x544) as u32);
    }
    base
}


/// `arrow` model binder.
///
/// # Original
/// - Ghidra: `FUN_80b29ee0` at `0x80B29EE0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29ee0_FUN_80b29ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x524` is the archive chunk, `+0x540` the model,
///   `+0x544` the node holder.
///
/// # Side effects
/// Loads `g3d/arrow.brres`, binds the `arrow` node with size `0x20`, and commits
/// the holder through `0x8016A3A0`.
///
/// # Safety
/// The archive handle at `0x8042A038` must be live.
///
/// # Confidence
/// high - both strings and all six calls are literal.
pub unsafe fn fn_80b29ee0(this: usize) {
    call5(
        W137_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W137_PTR_80377C48),
        0,
        0x20,
    );
    let archive = platform::read_u32(W137_PTR_8042A038);
    let model = call3(
        W137_FN_800DF180,
        archive + 4,
        crate::platform::rel(W137_STR_ARROW) as u32,
        crate::platform::rel(W137_STR_ARROW_BRRES) as u32,
    );
    platform::write_u32(this + 0x540, model);
    let mut node = crate::platform::GuestLocal::new(call2(
        W137_FN_80239E30,
        (this + 0x540) as u32,
        crate::platform::rel(W137_STR_ARROW) as u32,
    ));
    call6(
        W137_FN_8016A3A0,
        (this + 0x544) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(W137_FN_80064BF0, (this + 0x544) as u32);
    call1(W137_FN_800690E0, (this + 0x524) as u32);
}

/// Rebuilds the `+0x7C` matrix and commits it to the `+0x544` holder.
///
/// # Original
/// - Ghidra: `FUN_80b2a070` at `0x80B2A070` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b2a070_FUN_80b2a070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xAC..+0xB4` is the position, `+0x100..+0x104` the
///   halfword angle triple.
///
/// # Side effects
/// Folds position and angles through `0x80064AF0`, builds the matrix at `+0x7C`
/// with `0x801C0BD0`, applies the middle/first/third angles, and commits the
/// matrix plus `+0xDC` to the `+0x544` holder.
///
/// # Safety
/// The actor, its angle triple and the holder must be valid.
///
/// # Confidence
/// high - the body is the same flow already translated as [`fn_80a5b620`];
/// every call and store is explicit.
pub unsafe fn fn_80b2a070(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0xAC),
        platform::read_u32(this + 0xB0),
        platform::read_u32(this + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);

    let _ = call3(
        W137_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    let _ = call4_f64x3(
        W137_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + 0x7C) as u32,
    );

    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    let _ = call2(
        W137_FN_8016EDD0,
        (this + 0x7C) as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    let _ = call2(
        W137_FN_8016ECB0,
        (this + 0x7C) as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    let _ = call2(
        W137_FN_8016EEF0,
        (this + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    let _ = call2(W137_FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let _ = call2(W137_FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    let _ = call2(W137_FN_8016A1A0, (this + 0x544) as u32, 0);
}
