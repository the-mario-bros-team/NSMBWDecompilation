//! `daEnGakeNoko_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Gabon `Appear`/`Move` handler: binds the `net_walk2` clip and seeds the
/// per-direction speed and animation rate.
///
/// # Original
/// - Ghidra: `FUN_80a60000` at `0x80A60000` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60000_FUN_80a60000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnGabon_c` instance; direction byte at `+0x348`.
///
/// # Side effects
/// Writes the actor's speed fields and animation state.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the call sequence and table indexing are explicit.
pub unsafe fn fn_80a60000(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(DAT_80B47D8C) as u32);

    let index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2D230) + index * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2D228) + index * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(speed);
}

/// Gabon `MoveEd` handler: identical body to [`fn_80a60000`].
///
/// The export shows the same 156-byte body at a second address, so both states
/// share the clip binding and per-direction speed seed.
///
/// # Original
/// - Ghidra: `FUN_80a601a0` at `0x80A601A0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a601a0_FUN_80a601a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the actor's speed fields and animation state.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the body is byte-for-byte the same shape as `0x80A60000`.
pub unsafe fn fn_80a601a0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(DAT_80B47D8C) as u32);

    let index = platform::read_u8(actor + 0x348) as usize;
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2D230) + index * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    write_f32(actor + 0xEC, speed);
    platform::write_u32(actor + 0xE8, platform::read_u32(crate::platform::rel(DAT_80B2D228) + index * 4));
    write_f32(actor + 0xF0, speed);
}

/// Gabon `Move` per-frame handler.
///
/// Lazily initialises the two probe tables at `0x80B71EB0`/`0x80B71EB4` from
/// `0x80B2D284`, `0x80B2D27C` and `0x80B2D288`, runs the base animation update
/// at `+0x1C`, then calls [`fn_80a5fe90`] with the direction-selected probe
/// pair. A zero result switches to `0x80B71DA0`.
///
/// # Original
/// - Ghidra: `FUN_80a60250` at `0x80A60250` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60250_FUN_80a60250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Initialises two BSS tables once, runs the base update and may switch state.
///
/// # Safety
/// The actor's animation holder and vtable must be valid.
///
/// # Confidence
/// high - the table indexing and state switch are explicit.
pub unsafe fn fn_80a60250(actor: usize) {
    if platform::read_u8(crate::platform::rel(DAT_80B71EA8)) == 0 {
        platform::write_u32(crate::platform::rel(DAT_80B71EB0), platform::read_u32(crate::platform::rel(DAT_80B2D284)));
        platform::write_u32(crate::platform::rel(DAT_80B71EB4), platform::read_u32(crate::platform::rel(DAT_80B2D27C)));
        platform::write_u32(crate::platform::rel(DAT_80B71EB8), platform::read_u32(crate::platform::rel(DAT_80B2D288)));
        platform::write_u32(crate::platform::rel(DAT_80B71EBC), platform::read_u32(crate::platform::rel(DAT_80B2D27C)));
        platform::write_u8(crate::platform::rel(DAT_80B71EA8), 1);
    }

    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_800955F0, actor as u32);

    let index = platform::read_u8(actor + 0x348) as usize;
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    position[0] = platform::read_u32(crate::platform::rel(DAT_80B71EB0) + index * 8);
    position[1] = platform::read_u32(crate::platform::rel(DAT_80B71EB4) + index * 8);

    if fn_80a5fe90(actor, position.as_mut_ptr() as usize) == 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        let switch_state = platform::read_u32(vtable + 0xD4) as usize;
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71DA0) as u32);
    }
}

/// Gabon `MoveEd` timer handler.
///
/// Runs the base animation update, decrements the counter at `+0x5F0`, and
/// switches to `0x80B71D60` when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a60360` at `0x80A60360` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60360_FUN_80a60360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Decrements an actor counter and may switch state.
///
/// # Safety
/// The actor's animation holder and vtable must be valid.
///
/// # Confidence
/// high - the loop and switch are explicit.
pub unsafe fn fn_80a60360(actor: usize) {
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);

    let timer = platform::read_i32(actor + 0x5F0) - 1;
    platform::write_u32(actor + 0x5F0, timer as u32);
    if timer < 1 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        let switch_state = platform::read_u32(vtable + 0xD4) as usize;
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71D60) as u32);
    }
}

/// Gabon `Appear`/`Attack` entry handler.
///
/// Sets a neutral speed, starts the short blend at `0x80B2D238`, arms the
/// thirty-frame timer and marks phase 1.
///
/// # Original
/// - Ghidra: `FUN_80a603d0` at `0x80A603D0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a603d0_FUN_80a603d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes four speed fields, the timer and the phase word.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn fn_80a603d0(actor: usize) {
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        (actor + 0x584) as u32,
    );

    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    write_f32(actor + 0xE8, speed);
    write_f32(actor + 0xEC, speed);
    write_f32(actor + 0xF0, speed);
    platform::write_u32(actor + 0x5F0, 0x1E);
    platform::write_u32(actor + 0x360, 1);
}

/// Gabon two-phase attack handler.
///
/// Phase 1 counts down `+0x5F0`; at zero it starts the `0x80B2D268` blend,
/// writes the `0x80B2D28C` vertical speed, rearms for sixty frames and moves to
/// phase 2. Phase 2 counts down again and switches to `0x80B71DA0`.
///
/// # Original
/// - Ghidra: `FUN_80a60440` at `0x80A60440` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60440_FUN_80a60440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Decrements counters, writes speed fields and may switch state.
///
/// # Safety
/// The animation holder and vtable must be valid.
///
/// # Confidence
/// high - both phases are explicit.
pub unsafe fn fn_80a60440(actor: usize) {
    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_800955F0, actor as u32);

    let phase = platform::read_i32(actor + 0x360);
    if phase == 1 {
        let timer = platform::read_i32(actor + 0x5F0) - 1;
        platform::write_u32(actor + 0x5F0, timer as u32);
        if timer < 1 {
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(DAT_80B2D268)) as f64,
                (actor + 0x584) as u32,
            );
            write_f32(actor + 0xE8, read_f32(crate::platform::rel(DAT_80B2D238)));
            write_f32(actor + 0xEC, read_f32(crate::platform::rel(DAT_80B2D28C)));
            write_f32(actor + 0xF0, read_f32(crate::platform::rel(DAT_80B2D238)));
            platform::write_u32(actor + 0x5F0, 0x3C);
            platform::write_u32(actor + 0x360, 2);
        }
    } else if phase == 2 {
        let timer = platform::read_i32(actor + 0x5F0) - 1;
        platform::write_u32(actor + 0x5F0, timer as u32);
        if timer < 1 {
            let vtable = platform::read_u32(actor + 0x60) as usize;
            let switch_state = platform::read_u32(vtable + 0xD4) as usize;
            call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71DA0) as u32);
        }
    }
}

/// Gabon `DieFumi`/`DieFall` entry handler.
///
/// Writes the neutral speed to all three axes, starts the long `0x80B2D290`
/// blend, then immediately resets it with `0x80B2D238`.
///
/// # Original
/// - Ghidra: `FUN_80a60520` at `0x80A60520` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60520_FUN_80a60520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes three speed fields and calls two blend helpers.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn fn_80a60520(actor: usize) {
    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    write_f32(actor + 0xE8, speed);
    write_f32(actor + 0xEC, speed);
    write_f32(actor + 0xF0, speed);
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(DAT_80B2D290)) as f64,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
        (actor + 0x584) as u32,
    );
}

/// Gabon `Attack` per-frame handler.
///
/// Runs the base updates, emits the `Wm_mr_sndbrakesmk` sound event at the
/// actor position with the `0x80B2D27C` vertical offset, and switches to
/// `0x80B71E20` when [`fn_80a5fe90`] reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80a60590` at `0x80A60590` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60590_FUN_80a60590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Emits a sound event and may switch state.
///
/// # Safety
/// The actor, its sound object and vtable must be valid.
///
/// # Confidence
/// high - the sound call arguments and state switch are explicit.
pub unsafe fn fn_80a60590(actor: usize) {
    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = platform::read_u32(actor + 0xAC);
    position[1] = (read_f32(crate::platform::rel(DAT_80B2D27C)) + read_f32(actor + 0xB0)).to_bits();
    position[2] = platform::read_u32(actor + 0xB4);

    let sound = platform::read_u32(actor + 0x5F4) as usize;
    let emit = platform::read_u32(sound + 0xA0) as usize;
    call6(
        emit,
        (actor + 0x5F4) as u32,
        crate::platform::rel(DAT_80B47DA0) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if fn_80a5fe90(actor, crate::platform::rel(DAT_80B47D98)) != 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        let switch_state = platform::read_u32(vtable + 0xD4) as usize;
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71E20) as u32);
    }
}

/// Gabon `Attack` follow-up handler.
///
/// Writes the neutral speed, starts the short `0x80B2D268` blend and sets a
/// twenty-five-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80a60670` at `0x80A60670` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60670_FUN_80a60670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes three speed fields, the timer and one blend.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn fn_80a60670(actor: usize) {
    let speed = read_f32(crate::platform::rel(DAT_80B2D238));
    write_f32(actor + 0xE8, speed);
    write_f32(actor + 0xEC, speed);
    write_f32(actor + 0xF0, speed);
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2D268)) as f64,
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x5F0, 0x19);
}

/// Gabon delayed attack handler.
///
/// While `+0x5F0` is positive it only decrements. At zero it starts the long
/// `0x80B2D290` blend and resets it with `0x80B2D238`, then emits the
/// `Wm_mr_sndbrakesmk` event. Finally a successful [`fn_80a5fe90`] probe with
/// the `0x80B47DB4`/`0x80B47DB8` offsets switches to `0x80B71E20`.
///
/// # Original
/// - Ghidra: `FUN_80a606e0` at `0x80A606E0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a606e0_FUN_80a606e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Decrements a counter, writes blends, emits a sound event and may switch
/// state.
///
/// # Safety
/// The actor, sound object and vtable must be valid.
///
/// # Confidence
/// high - the branch structure and call arguments are explicit.
pub unsafe fn fn_80a606e0(actor: usize) {
    // inferred: Ghidra prints no argument, but the holder is still live in r3.
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if platform::read_i32(actor + 0x5F0) < 1 {
        call2_f64(
            FN_80168FE0,
            read_f32(crate::platform::rel(DAT_80B2D290)) as f64,
            (actor + 0x584) as u32,
        );
        call2_f64(
            FN_801680E0,
            read_f32(crate::platform::rel(DAT_80B2D238)) as f64,
            (actor + 0x584) as u32,
        );

        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        position[0] = platform::read_u32(actor + 0xAC);
        position[1] = (read_f32(crate::platform::rel(DAT_80B2D27C)) + read_f32(actor + 0xB0)).to_bits();
        position[2] = platform::read_u32(actor + 0xB4);

        let sound = platform::read_u32(actor + 0x5F4) as usize;
        let emit = platform::read_u32(sound + 0xA0) as usize;
        call6(
            emit,
            (actor + 0x5F4) as u32,
            crate::platform::rel(DAT_80B47DA0) as u32,
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    } else {
        let timer = platform::read_i32(actor + 0x5F0) - 1;
        platform::write_u32(actor + 0x5F0, timer as u32);
    }

    if fn_80a5fe90(actor, crate::platform::rel(DAT_80B47DB4)) != 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        let switch_state = platform::read_u32(vtable + 0xD4) as usize;
        call2(switch_state, actor as u32, crate::platform::rel(DAT_80B71E20) as u32);
    }
}

/// Gabon `Attack` recovery handler.
///
/// Starts the `0x80B2D288` blend and arms a sixty-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80a60800` at `0x80A60800` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a60800_FUN_80a60800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Calls one blend helper and writes the timer.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - both operations are explicit.
pub unsafe fn fn_80a60800(actor: usize) {
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(DAT_80B2D288)) as f64,
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x5F0, 0x3C);
}

/// Flips the actor's side and lateral speed when the lateral probe misses.
///
/// # Original
/// - Ghidra: `FUN_80a600b0` at `0x80A600B0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a600b0_FUN_80a600b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` the side byte, `+0xE8` the lateral speed,
///   `+0x5B8` a per-side mode byte, `+0x544` the animation holder.
///
/// # Side effects
/// Lazily fills the shared `0x80B71E98` table from in-REL constants, updates
/// the holder and the base object, probes the two side-selected offsets and,
/// on a miss, flips `+0x348`, negates `+0xE8` and writes the side's mode byte.
///
/// # Safety
/// The `+0x544` holder must be live; the shared table is written before it is
/// read, so no external datum is needed.
///
/// # Confidence
/// medium - every store, the side arithmetic and the probe call are literal;
/// the roles of `+0xE8` (lateral speed) and `+0x5B8` (per-side mode) are
/// inferred from the values written.
pub unsafe fn fn_80a600b0(this: usize) {
    if platform::read_u8(crate::platform::rel(W133_BSS_80B71E90)) == 0 {
        write_f32(crate::platform::rel(W133_BSS_80B71E98), read_f32(crate::platform::rel(W133_DAT_80B2D278)));
        write_f32(crate::platform::rel(W133_BSS_80B71E98) + 4, read_f32(crate::platform::rel(W133_DAT_80B2D27C)));
        write_f32(crate::platform::rel(W133_BSS_80B71E98) + 8, read_f32(crate::platform::rel(W133_DAT_80B2D280)));
        write_f32(crate::platform::rel(W133_BSS_80B71E98) + 12, read_f32(crate::platform::rel(W133_DAT_80B2D27C)));
        platform::write_u8(crate::platform::rel(W133_BSS_80B71E90), 1);
    }

    w131_vt(this + 0x544, 0x1C);
    call1(W132_FN_800955F0, this as u32);

    // observed: the two probe floats are the side's 8-byte stride entry.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let mut pair = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(W133_BSS_80B71E98) + side * 8),
        read_f32(crate::platform::rel(W133_BSS_80B71E98) + side * 8 + 4),
    ]);
    let pair_ptr = pair.as_mut_ptr();
    let hit = call3(
        crate::platform::rel(W133_FN_80A5FE90),
        this as u32,
        pair_ptr as u32,
        (pair_ptr as usize + 4) as u32,
    );
    if hit == 0 {
        let flipped = (side as u8) ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
        let mode = platform::read_u32(crate::platform::rel(W133_TABLE_80B2D230) + flipped as usize * 4);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
        crate::game::layouts::DaEnGakeNoko::at(this as usize).set_unk_5b8(mode as u8);
    }
}
