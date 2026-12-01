//! `daEnRotBlock_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `test_lift` actor constructor body.
///
/// Runs the base constructor, installs class vtable `0x80B63988`, resets the
/// model holder at `+0x524` and the animation holder at `+0x544`, primes the
/// motion helper at `+0x55C` and clears the tracked target word at `+0x640`.
/// The matching allocator is not in this address block.
///
/// # Original
/// - Ghidra: `FUN_80af57a0` at `0x80AF57A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af57a0_FUN_80af57a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - freshly allocated `test_lift` object.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base constructor and three sub-object initialisers, and writes
/// `+0x60`, `+0x524`, `+0x540`, `+0x544`, `+0x55C` and `+0x640`.
///
/// # Safety
/// `this` must be a writable object of at least the class size.
///
/// # Confidence
/// high - every initialiser and store is literal; only the callee names are
/// unknown.
pub unsafe fn fn_80af57a0(this: usize) -> usize {
    call1(FN_80094E80, this as u32);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x80B6_3988));
    call1(FN_80069020, (this + 0x524) as u32);
    platform::write_u32(this + 0x540, 0);
    call1(FN_8016A2F0, (this + 0x544) as u32);
    call1(FN_8007F7A0, (this + 0x55C) as u32);
    platform::write_u32(this + 0x640, 0);
    this
}

/// Acquires the door/lift target and enters the `daEnRotBlock_c` `Move` state.
///
/// Finds a player through [`fn_80af5e50`], snapshots its position through
/// [`fn_80af5ee0`], then calls the class vtable slot `+0xD4` with the
/// `daEnRotBlock_c::StateID_Move` descriptor at `0x80B77BB0`.
///
/// # Original
/// - Ghidra: `FUN_80af5be0` at `0x80AF5BE0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5be0_FUN_80af5be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotBlock_c` actor.
///
/// # Side effects
/// Writes the snapshot fields through [`fn_80af5ee0`] and may switch state.
///
/// # Safety
/// `this` must be a live actor with a class vtable at `+0x60`.
///
/// # Confidence
/// medium - the descriptor identity is established by the state table; the
/// export prints [`fn_80af5e50`] without an argument, so the receiver is
/// passed explicitly here.
pub unsafe fn fn_80af5be0(this: usize) {
    let target = fn_80af5e50(this);
    if target != 0 {
        fn_80af5ee0(this, target);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(platform::read_u32(vtable + 0xD4) as usize, this as u32, crate::platform::rel(0x80B7_7BB0));
    }
}

// --- 135b.7 `0x80AF5C60` `daEnRotBlock_c` guide-angle placement --------------

/// Places the `daEnRotBlock_c` lift on a pivot around its guide object.
///
/// The guide is resolved from `+0x640`. Its `+0x104` angle plus a quarter turn
/// is written into the actor's `+0x104`, widened as an unsigned halfword and
/// scaled by `1/256` into turns; `0x80237C40` and `0x80237BD0` then return the
/// cosine and sine of the same turns. The layout is the guide position plus a
/// radius `(+0x644`, `+0x648)` rotated by that angle, minus the offset triple
/// `(+0xD0, +0xD4, +0xD8)`; z only receives `- +0xD8`.
///
/// # Original
/// - Ghidra: `FUN_80af5c60` at `0x80AF5C60` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5c60_FUN_80af5c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the lift; `+0x640` the guide id, `+0x644`/`+0x648` the two radius
///   components, `+0x100`/`+0x104` its angles.
///
/// # Side effects
/// Writes `+0x104`, `+0xAC`, `+0xB0` and `+0xB4`.
///
/// # Safety
/// The guide id must resolve and the actor must be live.
///
/// # Confidence
/// high - both trig calls, the two `qr3` widens and the four-term placement are
/// literal; the second `psq_l` re-loads the identical stack halfword, so both
/// functions consume the same turns.
pub unsafe fn fn_80af5c60(this: usize) {
    let guide = call1(FN_80162D00, platform::read_u32(this + 0x640)) as usize;
    let guide_x = read_f32(guide + 0xAC);
    let guide_y = read_f32(guide + 0xB0);

    let angle = (platform::read_u16(guide + 0x104) as i16).wrapping_add(0x4000);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);

    // observed: `sth r30,10(r1)` + `psq_l f1,0(r1+10),3,1` and the second
    // `sth r30,8(r1)` + `psq_l f1,0(r1+8),3,1`; both are `(f32)(u16)angle`.
    let turns = (angle as u16) as f32 * read_f32(crate::platform::rel(W153_F32_80B31460));
    let cosine = w141_cos16(turns);
    let sine = w141_sin16(turns);

    let radius_x = read_f32(this + 0x644);
    let radius_z = read_f32(this + 0x648);

    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() - crate::game::layouts::DBaseActor::at(this as usize).center_offset().z());
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x((guide_x + radius_x * cosine - radius_z * sine) - crate::game::layouts::DBaseActor::at(this as usize).center_offset().x());
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((guide_y + radius_x * sine + radius_z * cosine) - crate::game::layouts::DBaseActor::at(this as usize).center_offset().y());
}
