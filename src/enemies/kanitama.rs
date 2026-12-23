//! `daEnKanitama_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `daEnKanibo_c` actor (size `0x5B0`).
///
/// Installs class vtable `0x80B52580`, initialises the actor sub-object at
/// `+0x524`, zeroes `+0x540`, and constructs the embedded list at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80a9d990` at `0x80A9D990` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d990_FUN_80a9d990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and vtable are explicit; class identity comes from
/// the adjacent `daEnKanibo_c` state table.
pub unsafe fn alloc_kanibo_actor() -> usize {
    let base = call1(FN_801628C0, 0x5B0) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_2580));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
    }
    base
}

/// Rebuilds the `kanibo` rock actor's `+0x7C` matrix from its position and
/// three angles, then commits the `+0x544` holder.
///
/// The position is first rotated by the angles at `+0x100..+0x104`
/// (`0x80064AF0`), the matrix is built at `+0x7C` (`0x801C0BD0`), pitch, yaw
/// and roll are written, and the matrix plus the `+0xDC` scale vector are
/// committed to the holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80a9ddb0` at `0x80A9DDB0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ddb0_FUN_80a9ddb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor; position `+0xAC`, angles `+0x100`.
///
/// # Side effects
/// Rewrites `+0x7C` and the `+0x544` holder.
///
/// # Safety
/// `actor` and the `+0x544` holder must be live.
///
/// # Confidence
/// high - the rotation, the matrix build, the three angle stores and the three
/// holder calls are literal.
pub unsafe fn fn_80a9ddb0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    call3(
        W118_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        W118_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut value = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        W118_FN_8016EDD0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );
    let mut value = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        W118_FN_8016ECB0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );
    let mut value = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        W118_FN_8016EEF0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );

    call2(
        W118_FN_8016A170,
        (actor + 0x544) as u32,
        (actor + 0x7C) as u32,
    );
    call2(
        W118_FN_8016A150,
        (actor + 0x544) as u32,
        (actor + 0xDC) as u32,
    );
    call2(W118_FN_8016A1A0, (actor + 0x544) as u32, 0);
}

/// Binds `g3d/kanibo.brres` and the `kanibo_rock` clip to the rock actor.
///
/// The `+0x524` holder is reset through `0x800690C0` (size `0x20`, heap word
/// `0x80377C48`), the archive is loaded with `0x800DF180`, the resource is
/// stored at `+0x540`, the `kanibo_rock` model is bound to the `+0x544` body
/// holder with id `0x20`, and the holder is closed.
///
/// # Original
/// - Ghidra: `FUN_80a9de90` at `0x80A9DE90` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9de90_FUN_80a9de90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor.
///
/// # Side effects
/// Allocates/loads the model resource and initialises `+0x524`/`+0x540`/
/// `+0x544`.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, the id and every store are literal.
pub unsafe fn fn_80a9de90(actor: usize) {
    call5(
        W118_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        W118_FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W118_STR_80B52530) as u32,
        crate::platform::rel(W118_STR_80B5251C) as u32,
    );
    platform::write_u32(actor + 0x540, resource);

    let mut model = crate::platform::GuestLocal::new( [call2(
        W118_FN_80239E30,
        (actor + 0x540) as u32,
        crate::platform::rel(W118_STR_80B52538) as u32,
    )]);
    call6(
        W118_FN_80169D90,
        (actor + 0x544) as u32,
        model.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(W118_FN_80064BD0, (actor + 0x544) as u32);
    call1(W118_FN_800690E0, (actor + 0x524) as u32);
}

/// Breaks the rock: sound `0x2C7`, three `Wm_ob_cmn*` effects, then retires the
/// actor.
///
/// The sound and the first two effects use the actor position and the uniform
/// scale word `0x80B2F210`; the `Wm_ob_cmnrockpiece` effect is spawned without
/// a scale. The body ends with `0x80162510(actor)`.
///
/// # Original
/// - Ghidra: `FUN_80a9df40` at `0x80A9DF40` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9df40_FUN_80a9df40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor.
///
/// # Side effects
/// Plays one sound, spawns three effects and retires the actor.
///
/// # Safety
/// The sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// high - the sound id, the three names and the two argument shapes are
/// literal.
pub unsafe fn fn_80a9df40(actor: usize) {
    let manager = platform::read_u32(DAT_80429D60);
    let mut sound_position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        W118_FN_8006A4B0,
        sound_position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        W118_FN_80198C30,
        manager,
        0x2C7,
        sound_position.as_mut_ptr() as u32,
        0,
    );

    let point = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    let scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(W118_DAT_80B2F210)); 3]);
    call5(
        W118_FN_8016C890,
        crate::platform::rel(W118_STR_80B52544) as u32,
        0,
        point.as_ptr() as u32,
        0,
        scale.as_ptr() as u32,
    );
    call5(
        W118_FN_8016C890,
        crate::platform::rel(W118_STR_80B52558) as u32,
        0,
        point.as_ptr() as u32,
        0,
        scale.as_ptr() as u32,
    );
    call5(
        W118_FN_8016C890,
        crate::platform::rel(W118_STR_80B5256C) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
    call1(W118_FN_80162510, actor as u32);
}

/// Runs the rock's base frame step and adds the constant bob to `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80a9e090` at `0x80A9E090` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e090_FUN_80a9e090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor; height `+0xB0`.
/// - `other`: queried actor forwarded to `0x80065970` in `r4`; the base step
///   reads the other actor's `+0x14D8` owner transform.
///
/// # Side effects
/// Runs `0x80065970` and writes `+0xB0`.
///
/// # Safety
/// `actor` must be live and writable; `other` must be live.
///
/// # Confidence
/// medium - the add and the store are literal; the export prints the first call
/// without arguments, but the body passes `r3 = actor` and the untouched `r4`
/// (`work/wave234/laneB` disassembly of `0x80A9E090`).
pub unsafe fn fn_80a9e090(actor: usize, other: usize) {
    // observed: `0x80065970(actor, other)`; `r3` and `r4` reach the base step
    // unchanged.
    call2(W118_FN_80065970, actor as u32, other as u32);
    let height = read_f32(actor + 0xB0) + read_f32(crate::platform::rel(W118_DAT_80B2F220));
    write_f32(actor + 0xB0, height);
}

/// State callback: runs the break handler and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a9e2f0` at `0x80A9E2F0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e2f0_FUN_80a9e2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs [`fn_80a9df40`], which breaks and retires the actor.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the export prints the callee without arguments; the actor is passed
/// in `r3` (`// inferred:`).
pub unsafe fn fn_80a9e2f0(actor: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80A9_DF40u32), || fn_80a9df40(actor));
    1
}

/// Writes the two state bytes and tail-calls `0x800646E0` with `r4 = 3`.
///
/// # Original
/// - Ghidra: `FUN_80a9e0d0` at `0x80A9E0D0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e0d0_FUN_80a9e0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x175` is a `u8` mode and `+0x178` a `u32` id.
///
/// # Side effects
/// Writes `+0x175 = 9`, `+0x178 = 0x8F`, then calls `0x800646E0(this, 3)`.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// medium - the two stores and the tail call are literal; the role of
/// `0x800646E0` is not established.
pub unsafe fn fn_80a9e0d0(this: usize) -> u32 {
    platform::write_u8(this + 0x175, 9);
    platform::write_u32(this + 0x178, 0x8F);
    // observed: `li r4,3` immediately precedes the tail `b 0x800646E0`.
    call2(W135_FN_800646E0, this as u32, 3) as u32
}
