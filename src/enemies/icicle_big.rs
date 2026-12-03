//! `daEnBigIcicle_c`: 30 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame handler for the "aim / launch" state: spawns the projectile
/// when none exists, otherwise watches for a player and switches to the launch
/// descriptor `0x80B6EFD8`.
///
/// # Original
/// - Ghidra: `FUN_80a12420` at `0x80A12420` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12420_FUN_80a12420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// May spawn one effect and may switch the actor state.
///
/// # Safety
/// The actor's vtable and the player lookups must be valid.
///
/// # Confidence
/// high - the two branches and the descriptor address are literal.
pub unsafe fn fn_80a12420(actor: usize) {
    if platform::read_u32(actor + 0x918) == 0 {
        platform::in_frame(crate::platform::rel(0x80A1_22F0u32), || fn_80a122f0(actor, platform::read_u32(actor + 0x9A4)));
        return;
    }

    if platform::read_u16(actor + 0x500) != 0 {
        return;
    }

    let ready = if platform::read_u32(actor + 0x9AC) == 0 {
        platform::in_frame(crate::platform::rel(0x80A1_2120u32), || fn_80a12120(actor)) != 0
    } else {
        platform::in_frame(crate::platform::rel(0x80A1_2240u32), || fn_80a12240(actor)) != 0
    };
    if ready {
        switch_state(actor, crate::platform::rel(0x80B6_EFD8));
    }
}

/// Marks the spawned projectile as "hit" through its `+0x9C0` word.
///
/// # Original
/// - Ghidra: `FUN_80a124d0` at `0x80A124D0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a124d0_FUN_80a124d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor holding the projectile id.
///
/// # Side effects
/// Writes `1` to the projectile's `+0x9C0` when the lookup succeeds.
///
/// # Safety
/// The id at `+0x918` must name a live object.
///
/// # Confidence
/// high - the lookup and the single store are literal.
pub unsafe fn fn_80a124d0(actor: usize) {
    let projectile = call1(FN_80162D00, platform::read_u32(actor + 0x918));
    if projectile != 0 {
        platform::write_u32(projectile as usize + 0x9C0, 1);
    }
}

/// Watches the spawned projectile; when it disappears the handler clears the
/// handle and either returns to the wait descriptor `0x80B6F018` or retires
/// the actor.
///
/// # Original
/// - Ghidra: `FUN_80a12520` at `0x80A12520` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12520_FUN_80a12520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Clears `+0x918`, then switches state or calls the retire helper.
///
/// # Safety
/// The id at `+0x918` and the actor vtable must be valid.
///
/// # Confidence
/// high - both branches and the descriptor address are literal.
pub unsafe fn fn_80a12520(actor: usize) {
    let handle = platform::read_u32(actor + 0x918);
    if handle != 0 && call1(FN_80162D00, handle) == 0 {
        platform::write_u32(actor + 0x918, 0);
        if platform::read_u32(actor + 0x9B4) == 0 {
            switch_state(actor, crate::platform::rel(0x80B6_F018));
        } else {
            call2(FN_80064D10, actor as u32, 1);
        }
    }
}

/// Growth step: ramps two scale channels towards the clamp constant by
/// `0x80B2AF50` per frame and switches to `0x80B6F098` once both have reached
/// it.
///
/// The export's `byte` counter counts how many of the two channels clamped on
/// this frame; the switch requires that both did.
///
/// # Original
/// - Ghidra: `FUN_80a12600` at `0x80A12600` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12600_FUN_80a12600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes `+0xDC`, `+0xE0`, `+0xE4` and may switch state.
///
/// # Safety
/// The actor's vtable must be valid when the switch is taken.
///
/// # Confidence
/// high - the clamp, the two channels and the switch threshold are literal.
pub unsafe fn fn_80a12600(actor: usize) {
    let ceiling = read_f32(crate::platform::rel(0x80B2_AEE4));
    let step = read_f32(crate::platform::rel(0x80B2_AF50));

    let mut x = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + step;
    let mut clamped: u8 = 0;
    if ceiling <= x {
        x = ceiling;
        clamped = 1;
    }

    let mut y = crate::game::layouts::DBaseActor::at(actor as usize).scale().y() + step;
    if ceiling <= y {
        y = ceiling;
        clamped = clamped.wrapping_add(1);
    }

    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(x);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(y);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(ceiling);

    if clamped > 1 {
        switch_state(actor, crate::platform::rel(0x80B6_F098));
    }
}

/// Hit-state check: switches to the death descriptor `0x80B6F0D8` when the
/// `+0x9C0` hit flag is set, then runs the undecodable tail step.
///
/// # Original
/// - Ghidra: `FUN_80a126f0` at `0x80A126F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a126f0_FUN_80a126f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// May switch state, then calls `0x80A12110`.
///
/// # Safety
/// The actor vtable must be valid; `0x80A12110` is undecodable.
///
/// # Confidence
/// medium - the flag test and the descriptor are exact, but the tail call
/// target has no decodable body.
pub unsafe fn fn_80a126f0(actor: usize) {
    if platform::read_u32(actor + 0x9C0) != 0 {
        switch_state(actor, crate::platform::rel(0x80B6_F0D8));
    }
    // unknown: `0x80A12110` exports as undecodable instruction data (8 bytes);
    // the call site itself is explicit in the original.
    call1(crate::platform::rel(0x80A1_2110), actor as u32);
}

/// Vanish handler: ticks the model holder, switches to `0x80B6F118` when the
/// clip has finished, and requests the `0x2DB` disappearance sound.
///
/// # Original
/// - Ghidra: `FUN_80a12770` at `0x80A12770` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12770_FUN_80a12770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Calls a virtual holder step, may switch state, copies the `+0xAC` vector
/// to a stack buffer, emits one sound request and calls `0x80A12110`.
///
/// # Safety
/// The holders at `+0x548`/`+0x91C` must be valid; `0x80A12110` is undecodable.
///
/// # Confidence
/// medium - every visible call and argument is exact, the tail target is not
/// decodable and the `*actor` word's role is inferred.
pub unsafe fn fn_80a12770(actor: usize) {
    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);

    if call1(FN_80169020, (actor + 0x91C) as u32) != 0 {
        switch_state(actor, crate::platform::rel(0x80B6_F118));
    }

    let owner = platform::read_u32(actor);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call5(
        FN_80199390,
        platform::read_u32(0x8042_9D60),
        0x2DB,
        owner,
        position.as_mut_ptr() as u32,
        0,
    );

    // unknown: `0x80A12110` exports as undecodable instruction data (8 bytes).
    call1(crate::platform::rel(0x80A1_2110), actor as u32);
}

/// Re-entry initialiser for the falling big-icicle actor: resets the motion
/// words, the two timers and the spin state, then selects clip `1`.
///
/// # Original
/// - Ghidra: `FUN_80a12820` at `0x80A12820` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12820_FUN_80a12820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes fourteen motion/timer words, resets the holder at `+0x148` and calls
/// [`fn_80a12070`] with clip `1`.
///
/// # Safety
/// The actor and its holders must be initialised.
///
/// # Confidence
/// high - every store and the clip index are literal.
pub unsafe fn fn_80a12820(actor: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x80B2_AEE8));
    let damping = platform::read_u32(crate::platform::rel(0x80B2_AF14));
    let lift = platform::read_u32(crate::platform::rel(0x80B2_AF54));

    platform::write_u32(actor + 0x998, zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(damping));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(lift));

    call1(FN_8008C330, (actor + 0x148) as u32);

    platform::write_u32(actor + 0x9A8, 0x1E0);
    platform::write_u32(actor + 0x9C8, 0);
    platform::write_u32(actor + 0x9BC, 8);
    platform::write_u16(actor + 0x9DC, 0);
    platform::write_u32(actor + 0x9CC, 0);
    platform::write_u32(actor + 0x9D0, 0);

    platform::in_frame(crate::platform::rel(0x80A1_2070u32), || fn_80a12070(actor, 1));
}

/// Main per-frame handler of the falling big-icicle actor: landing check,
/// spin, one-shot smoke/sparkle effects and the three-phase fall animation.
///
/// When the ground probe at `+0x1EC` reports no contact the body either
/// switches to the landed descriptor `0x80B6F158` or runs the holder's
/// `+0x1C` step, then calls `0x80A12110`. While airborne it spawns the landing
/// smoke, the ice sparkle and the box-grain effects once, advances
/// [`fn_80a12370`], and drives the `+0x9D0` phase counter:
///
/// * phase 0 waits `+0x9BC` frames and moves to phase 1;
/// * phase 1 adds `+2` per frame to `+0x9DC`, subtracts it from `+0x9D4` and
///   bounces with the negated speed below `-0x1554`;
/// * phase 2 repeats with `+0x18` per frame and enters phase 3.
///
/// # Original
/// - Ghidra: `FUN_80a128d0` at `0x80A128D0` (740 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a128d0_FUN_80a128d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Many writes to the motion, tilt and phase fields, three one-shot effects,
/// one sound request and possibly a state switch.
///
/// # Safety
/// The actor's holders, vtable and data tables must be valid; `0x80A12110`
/// is undecodable.
///
/// # Confidence
/// high - the probe branch, the three effects, both phase ramps and their
/// limits are literal; only the `0x80A12110` tail is unknown.
pub unsafe fn fn_80a128d0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) == 0 {
        if platform::read_u32(actor + 0x9B8) != 2 && platform::read_u32(actor + 0x9CC) != 0 {
            switch_state(actor, crate::platform::rel(0x80B6_F158));
        }
        let holder = platform::read_u32(actor + 0x548) as usize;
        call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
        // unknown: `0x80A12110` exports as undecodable instruction data.
        call1(crate::platform::rel(0x80A1_2110), actor as u32);
        return;
    }

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B2_AEE8)));

    if platform::read_u32(actor + 0x9CC) == 0 {
        call5(FN_800D8C60, platform::read_u32(0x8042_A008), 0, 1, 0, 0);
        platform::write_u32(actor + 0x9CC, 1);
        platform::write_u32(actor + 0x9EC, 1);

        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(
            FN_80198C30,
            platform::read_u32(0x8042_9D60),
            0x2DC,
            position.as_mut_ptr() as u32,
            0,
        );

        let effect_position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(0x80B2_AEEC)),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        ]);

        // `s_VlWm_en_landsmoke_s_80b3567e + 2` skips the two-character scene
        // prefix; every effect name in this block starts with `Wm_`.
        let mut smoke_scale = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B2_AF58)); 3]);
        call5(
            FN_8016C890,
            crate::platform::rel(0x80B3_567E) + 2,
            0,
            effect_position.as_ptr() as u32,
            0,
            smoke_scale.as_mut_ptr() as u32,
        );

        let mut sparkle_scale = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B2_AF5C)); 3]);
        call5(
            FN_8016C890,
            crate::platform::rel(0x80B3_5694), // "Wm_ob_cmnicekira_"
            0,
            effect_position.as_ptr() as u32,
            0,
            sparkle_scale.as_mut_ptr() as u32,
        );

        let mut grain_scale = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B2_AF60)); 3]);
        call5(
            FN_8016C890,
            crate::platform::rel(0x80B3_56A8), // "Wm_ob_cmnboxgrain_"
            0,
            effect_position.as_ptr() as u32,
            0,
            grain_scale.as_mut_ptr() as u32,
        );
    }

    fn_80a12370(actor);

    if platform::read_u32(actor + 0x9EC) != 0 || platform::read_u32(actor + 0x99C) != 1 {
        return;
    }

    let phase = platform::read_u32(actor + 0x9D0);
    if phase == 0 {
        if platform::read_u32(actor + 0x9BC) != 0 {
            let wait = platform::read_u32(actor + 0x9BC) - 1;
            platform::write_u32(actor + 0x9BC, wait);
        }
        if platform::read_u32(actor + 0x9BC) == 0 {
            platform::write_u32(actor + 0x9D0, 1);
        }
    } else if phase == 1 {
        let speed = (platform::read_u16(actor + 0x9DC) as i16).wrapping_add(2);
        platform::write_u16(actor + 0x9DC, speed as u16);
        if speed > 0x7FF {
            platform::write_u16(actor + 0x9DC, 0x800);
        }

        let tilt = (platform::read_u16(actor + 0x9D4) as i16)
            .wrapping_sub(platform::read_u16(actor + 0x9DC) as i16);
        platform::write_u16(actor + 0x9D4, tilt as u16);
        if tilt < -0x1554 {
            platform::write_u16(actor + 0x9D4, 0xEAAB);
            platform::write_u32(actor + 0x9D0, 2);
            platform::write_u32(actor + 0x9E0, 0);
            platform::write_u32(actor + 0x9BC, 0);
            let bounce = (platform::read_u16(actor + 0x9DC) as i16).wrapping_neg();
            platform::write_u16(actor + 0x9DC, bounce as u16);
        }
        fn_80a12350(actor);
    } else if phase == 2 {
        let speed = (platform::read_u16(actor + 0x9DC) as i16).wrapping_add(0x18);
        platform::write_u16(actor + 0x9DC, speed as u16);
        if speed > 0x7FF {
            platform::write_u16(actor + 0x9DC, 0x800);
        }

        let tilt = (platform::read_u16(actor + 0x9D4) as i16)
            .wrapping_sub(platform::read_u16(actor + 0x9DC) as i16);
        platform::write_u16(actor + 0x9D4, tilt as u16);
        if tilt < -0x1554 {
            platform::write_u16(actor + 0x9D4, 0xEAAB);
            platform::write_u32(actor + 0x9D0, 3);
        }
        fn_80a12350(actor);
    }
}

/// Sway step: turns the model yaw by `0x80` per frame and couples the tilt
/// word at `+0x9D4` to the direction word at `+0x99C`.
///
/// When `+0x9B8` is zero the body adds `0x80` to `+0x100`, applies `-0x100`
/// or `+0x100` to `+0x9D4` depending on `+0x99C`, and rebuilds the yaw words;
/// otherwise it subtracts `0x80` from `+0x100`. In both cases the holder at
/// `+0x548` gets its `+0x1C` step.
///
/// # Original
/// - Ghidra: `FUN_80a12be0` at `0x80A12BE0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12be0_FUN_80a12be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes `+0x100`, `+0x9D4`, the four yaw words via [`fn_80a12350`], and
/// calls one virtual holder step.
///
/// # Safety
/// The holder at `+0x548` must carry a valid vtable.
///
/// # Confidence
/// high - both arms, the two constants and the call are literal.
pub unsafe fn fn_80a12be0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if platform::read_u32(actor + 0x9B8) == 0 {
        let yaw = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16).wrapping_add(0x80);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw as u16) as i16);

        let tilt = if platform::read_u32(actor + 0x99C) == 1 {
            (platform::read_u16(actor + 0x9D4) as i16).wrapping_sub(0x100)
        } else {
            (platform::read_u16(actor + 0x9D4) as i16).wrapping_add(0x100)
        };
        platform::write_u16(actor + 0x9D4, tilt as u16);
        fn_80a12350(actor);
    } else {
        let yaw = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16).wrapping_sub(0x80);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((yaw as u16) as i16);
    }

    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
}

/// Damps the vertical speed at `+0xEC` by the constant at `0x80B2AF68`.
///
/// # Original
/// - Ghidra: `FUN_80a12c80` at `0x80A12C80` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12c80_FUN_80a12c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Runs the shared per-frame step and writes `+0xEC`.
///
/// # Safety
/// The actor must be a valid physics object.
///
/// # Confidence
/// high - the single multiply and the call are literal.
pub unsafe fn fn_80a12c80(actor: usize) {
    call1(FN_800A16A0, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * read_f32(crate::platform::rel(0x80B2_AF68)));
}


/// Allocates and constructs one falling big-icicle actor (size `0x9F0`).
///
/// Installs class vtable `0x80B356C0`, initialises the model holders at
/// `+0x528`/`+0x548`, clears the model handle at `+0x544`, builds the
/// four-element `0xE4`-byte holder array at `+0x588`, and initialises the
/// animation holder at `+0x91C` and the two-slot effect object at `+0x954`.
///
/// # Original
/// - Ghidra: `FUN_80a11560` at `0x80A11560` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11560_FUN_80a11560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x9F0` bytes and runs five sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - allocation size, vtable and every sub-object offset are explicit.
pub unsafe fn fn_80a11560() -> usize {
    let base = call1(FN_801628C0, 0x9F0) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_56C0));
        call1(FN_80069020, (base + 0x528) as u32);
        platform::write_u32(base + 0x544, 0);
        call1(FN_80169CD0, (base + 0x548) as u32);
        call5(
            FN_802DC9A0,
            (base + 0x588) as u32,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            4,
        );
        call1(FN_80168D10, (base + 0x91C) as u32);
        platform::write_u32(base + 0x91C, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(base + 0x954, 0x8032_95D8);
        platform::write_u32(base + 0x958, 0);
        platform::write_u32(base + 0x95C, 0);
        call1(FN_8016A5E0, (base + 0x960) as u32);
        platform::write_u32(base + 0x954, 0x8032_9578);
        platform::write_u32(base + 0x97C, 0);
    }
    base
}

/// Destructor: releases the object at `+0x394`, the four holder-array entries
/// at `+0x588` and the two-slot effect object at `+0x954`, then retires the
/// actor.
///
/// # Original
/// - Ghidra: `FUN_80a11a10` at `0x80A11A10` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11a10_FUN_80a11a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Returns
/// `1`, the engine's "handled" value.
///
/// # Side effects
/// Calls three virtual destructors and `0x80064F50(actor, 0)`; frees the
/// holder array entries.
///
/// # Safety
/// `+0x394`, `+0x954` and every `+0x588` entry must contain valid vtables.
///
/// # Confidence
/// high - the guard, the four-step loop and the slot offsets are literal.
pub unsafe fn fn_80a11a10(actor: usize) -> u32 {
    let head = platform::read_u32(actor + 0x394) as usize;
    call1(platform::read_u32(head + 0x10) as usize, (actor + 0x394) as u32);

    if platform::read_u32(actor + 0x9A0) != 0 {
        let mut entry = actor + 0x588;
        let mut index = 0;
        while index < 4 {
            call1(FN_8007FDA0, entry as u32);
            index += 1;
            entry += 0xE4;
        }
        let tail = platform::read_u32(actor + 0x954) as usize;
        call1(platform::read_u32(tail + 0x14) as usize, (actor + 0x954) as u32);
    }

    call2(FN_80064F50, actor as u32, 0);
    1
}

/// Contact predicate used by the collision system: when the touching actor is
/// neither already dead nor already reacting, it is handed the contact.
///
/// # Original
/// - Ghidra: `FUN_80a11cb0` at `0x80A11CB0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11cb0_FUN_80a11cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor that owns the callback.
/// * `info` - contact record; `info+0x04` holds the other actor.
///
/// # Side effects
/// May call the contacted actor's `+0x3F4` virtual method with
/// `(victim, actor, 0)`.
///
/// # Safety
/// `info` must be readable and the other actor's vtable valid.
///
/// # Confidence
/// medium - the two vtable slots are explicit, their roles are inferred from
/// the zero-test-then-notify shape.
pub unsafe fn fn_80a11cb0(actor: usize, info: usize) {
    let other = platform::read_u32(info + 4) as usize;
    if other != 0 {
        let vtable = platform::read_u32(other + 0x60) as usize;
        if call1(platform::read_u32(vtable + 0x3F0) as usize, other as u32) == 0 {
            // observed: the export reloads the class vtable for this second
            // call, so the first virtual method may have changed it.
            let vtable = platform::read_u32(other + 0x60) as usize;
            call3(
                platform::read_u32(vtable + 0x3F4) as usize,
                other as u32,
                actor as u32,
                0,
            );
        }
    }
}

/// Thin wrapper that forwards a hit record to [`fn_80a11cb0`] and reports
/// success to the caller.
///
/// # Original
/// - Ghidra: `FUN_80a11e20` at `0x80A11E20` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11e20_FUN_80a11e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
/// * `_unused` - second callback argument; the export never reads it.
/// * `info` - contact record forwarded to [`fn_80a11cb0`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Same as [`fn_80a11cb0`].
///
/// # Safety
/// Same as [`fn_80a11cb0`].
///
/// # Confidence
/// high - the one forwarding call and the constant return are literal.
pub unsafe fn fn_80a11e20(actor: usize, _unused: u32, info: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80A1_1CB0u32), || fn_80a11cb0(actor, info));
    1
}

/// Binds `g3d/obj_turara_rakka_Big.brres`, its `obj_turara_rakka_Big` node,
/// the `gura_anim` clip and a second material clip to the actor.
///
/// The body resets the holder at `+0x528`, loads and binds the model at
/// `+0x544` to the holder at `+0x548` (capacity `0x224`), attaches the clip
/// through `+0x91C`, binds a second animation object at `+0x954`, applies the
/// shared blend constant and finishes the holder.
///
/// # Original
/// - Ghidra: `FUN_80a11ee0` at `0x80A11EE0` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11ee0_FUN_80a11ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor with its holders initialised.
///
/// # Side effects
/// Allocates the model, writes `+0x544`, binds both holders and both clips,
/// and applies two animation blends.
///
/// # Safety
/// The holders and the `obj_turara_rakka_Big` resources must exist.
///
/// # Confidence
/// high - both resource names, the node name, the clip name and every
/// argument are explicit.
pub unsafe fn fn_80a11ee0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80B3_563C), // "obj_turara_rakka_Big"
        crate::platform::rel(0x80B3_561C), // "g3d/obj_turara_rakka_Big.brres"
    );
    platform::write_u32(actor + 0x544, model);

    let body = call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(0x80B3_563C));
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    call6(
        FN_80169D90,
        (actor + 0x548) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x548) as u32);

    let animation = call2(FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(0x80B3_5654)); // "gura_anim"
    let mut body_ids = crate::platform::GuestLocal::new( [body]);
    let mut animation_ids = crate::platform::GuestLocal::new( [animation]);
    call5(
        FN_801650D0,
        (actor + 0x91C) as u32,
        body_ids.as_mut_ptr() as u32,
        animation_ids.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );

    let mut clip_id = crate::platform::GuestLocal::new( [animation]);
    call4(
        FN_801651F0,
        (actor + 0x91C) as u32,
        (actor + 0x548) as u32,
        clip_id.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_AEE4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x91C) as u32,
    );

    let material = call2(FN_8023A270, (actor + 0x544) as u32, crate::platform::rel(0x80B3_563C));
    let mut material_body = crate::platform::GuestLocal::new( [body]);
    let mut material_ids = crate::platform::GuestLocal::new( [material]);
    call6(
        FN_80167420,
        (actor + 0x954) as u32,
        material_body.as_mut_ptr() as u32,
        material_ids.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
        1,
    );

    let mut material_clip = crate::platform::GuestLocal::new( [material]);
    call5(
        FN_80167800,
        (actor + 0x954) as u32,
        (actor + 0x548) as u32,
        material_clip.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_AEE4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x954) as u32,
    );
    call3_f64(
        FN_80167B20,
        read_f32(crate::platform::rel(0x80B2_AEE4)) as f64,
        (actor + 0x954) as u32,
        0,
    );
    call1(FN_800690E0, (actor + 0x528) as u32);
}

/// Selects one `gura_anim` clip by index and rebinds it on the animation
/// holder, then records the index at `+0x9E8`.
///
/// # Original
/// - Ghidra: `FUN_80a12070` at `0x80A12070` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12070_FUN_80a12070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
/// * `clip_index` - index into the clip-name table at `0x80B35678`.
///
/// # Side effects
/// Rebinds `+0x91C`, applies the blend/rate constants and writes `+0x9E8`.
///
/// # Safety
/// `clip_index` must be inside the table bounds; the holders must be valid.
///
/// # Confidence
/// medium - the table and the two parallel data arrays are explicit, the
/// clip names themselves are only named `gura_anim` in the export.
pub unsafe fn fn_80a12070(actor: usize, clip_index: u32) {
    let index = clip_index as usize;
    let animation = call2(
        FN_8023A0B0,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(0x80B3_5678) + index * 4),
    );

    let mut clip_id = crate::platform::GuestLocal::new( [animation]);
    call4(
        FN_801651F0,
        (actor + 0x91C) as u32,
        (actor + 0x548) as u32,
        clip_id.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x80B2_AF20) + index * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_AEE4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x91C) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(0x80B2_AEE4)) as f64,
        (actor + 0x91C) as u32,
    );
    platform::write_u32(actor + 0x9E8, clip_index);
}

/// Tests whether any active player sits within `0x80B2AEA0` of this actor on
/// the X axis.
///
/// Slots are enabled by the byte mask at `0x80429CA8`; a slot with no player
/// object is skipped. The loop inspects at most four slots.
///
/// # Original
/// - Ghidra: `FUN_80a12120` at `0x80A12120` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12120_FUN_80a12120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor; only its `+0xAC` X is read.
///
/// # Returns
/// `1` when one present player is within reach, otherwise `0`.
///
/// # Side effects
/// Four clamped player lookups; no memory is written.
///
/// # Safety
/// `0x8005F900` must return a valid player actor or zero.
///
/// # Confidence
/// medium - the slot mask and the reach comparison are explicit; the reach
/// constant's value lives in the relocated data image.
pub unsafe fn fn_80a12120(actor: usize) -> u32 {
    let reach = read_f32(crate::platform::rel(0x80B2_AEA0));
    let mut bit: u8 = 1;
    let mut index: i32 = 0;
    loop {
        let mut near = false;
        if (bit & platform::read_u8(0x8042_9CA8)) != 0 {
            let player = call1(FN_8005F900, index as u32);
            if player != 0 {
                let delta = (read_f32(player as usize + 0xAC) - read_f32(actor + 0xAC)).abs();
                if !(reach < delta) {
                    near = true;
                }
            }
        }
        if near {
            return 1;
        }
        index += 1;
        bit = bit.wrapping_shl(1);
        if index > 3 {
            return 0;
        }
    }
}

/// Resolves object id `500` through [`FN_80162D50`]; returns zero when the
/// id is not currently registered.
///
/// # Original
/// - Ghidra: `FUN_80a12200` at `0x80A12200` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12200_FUN_80a12200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The registered object, or 0.
///
/// # Side effects
/// One engine lookup.
///
/// # Safety
/// The lookup must be callable from this context.
///
/// # Confidence
/// medium - the constant id and the null check are literal, the object class
/// behind id 500 is not established.
pub unsafe fn fn_80a12200() -> u32 {
    call2(FN_80162D50, 500, 0)
}

/// Tests whether object `500` is close enough in X to this actor's current
/// aim timer.
///
/// The allowed distance is `0x80B2AF28 * (timer + 8)`, where the timer is the
/// word at `+0x9B0`; the `+0x43300000` pair in the export is the compiler's
/// unsigned-to-float conversion, reproduced here with `as f32`.
///
/// # Original
/// - Ghidra: `FUN_80a12240` at `0x80A12240` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12240_FUN_80a12240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Returns
/// `1` when the target lies inside the widening window, otherwise `0`.
///
/// # Side effects
/// One object lookup; no memory is written.
///
/// # Safety
/// The object returned by [`fn_80a12200`] must be readable at `+0x7A0`.
///
/// # Confidence
/// medium - the comparison and the scale are explicit; the timer role and the
/// target's `+0x7A0` field are inferred.
pub unsafe fn fn_80a12240(actor: usize) -> u32 {
    let target = platform::in_frame(crate::platform::rel(0x80A1_2200u32), || fn_80a12200());
    if target != 0 {
        let target_x = read_f32(target as usize + 0x7A0);
        let delta = (target_x - read_f32(actor + 0xAC)).abs();
        let window =
            read_f32(crate::platform::rel(0x80B2_AF28)) * platform::read_u32(actor + 0x9B0).wrapping_add(8) as f32;
        if delta <= window {
            return 1;
        }
    }
    0
}

/// Spawns the falling-icicle projectile effect and records its handle at
/// `+0x918`.
///
/// The effect id is `0x229`; the second argument encodes the owning mode in
/// the top byte, sets bit `0x10000000`, and carries the low word of the
/// actor's `+0x04` field, exactly as the export builds it.
///
/// # Original
/// - Ghidra: `FUN_80a122f0` at `0x80A122F0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a122f0_FUN_80a122f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
/// * `mode` - packed into the top byte of the effect argument.
///
/// # Side effects
/// Allocates one effect; stores its first word at `+0x918` when non-null.
///
/// # Safety
/// The effect spawner and the actor's `+0x38F` byte must be valid.
///
/// # Confidence
/// medium - every argument is literal; the effect id's meaning is inferred
/// from the cluster.
pub unsafe fn fn_80a122f0(actor: usize, mode: u32) {
    let effect = call6(
        FN_80064680,
        0x229,
        actor as u32,
        (mode << 24) | 0x1000_0000 | platform::read_u32(actor + 4),
        (actor + 0xAC) as u32,
        0,
        platform::read_u8(actor + 0x38F) as u32,
    );
    if effect != 0 {
        platform::write_u32(actor + 0x918, platform::read_u32(effect as usize));
    }
}

/// Rebuilds the four yaw words from the base yaw at `+0x9D4`.
///
/// The base angle is copied to the model yaw `+0x104` and the copy at
/// `+0x9D6`, then two offsets of `Ã‚±0x0E00` are written to `+0x9D8`/`+0x9DA`.
///
/// # Original
/// - Ghidra: `FUN_80a12350` at `0x80A12350` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12350_FUN_80a12350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes four 16-bit angle fields.
///
/// # Safety
/// The actor must be writable through `+0x9DA`.
///
/// # Confidence
/// high - the four stores and both offsets are literal.
pub unsafe fn fn_80a12350(actor: usize) {
    let yaw = platform::read_u16(actor + 0x9D4) as i16;
    platform::write_u16(actor + 0x104, yaw as u16);
    platform::write_u16(actor + 0x9D6, yaw as u16);
    platform::write_u16(actor + 0x9D8, yaw.wrapping_add(0x0E00) as u16);
    platform::write_u16(actor + 0x9DA, yaw.wrapping_sub(0x0E00) as u16);
}

/// Spin step: advances the wobble counter and the base yaw while the effect
/// at `+0x9EC` is alive.
///
/// The first entry latches the "spinning" marker `2` at `+0x500`, bumps the
/// wobble index at `+0x9E0` and reloads the blend word at `+0x998` from the
/// two-word table at `0x80B2AF38`. Every call then adds one entry of the
/// eight-entry signed-angle table at `0x80B2AF40` to `+0x9D4`; after sixteen
/// entries the spin ends and the effect word is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a12370` at `0x80A12370` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12370_FUN_80a12370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the falling big-icicle actor.
///
/// # Side effects
/// Writes `+0x500`, `+0x998`, `+0x9E0`, `+0x9E4`, `+0x9D4` and `+0x9EC`, then
/// calls [`fn_80a12350`].
///
/// # Safety
/// The actor must be writable and both data tables readable.
///
/// # Confidence
/// high - the tables, the sixteen-entry limit and every store are literal.
pub unsafe fn fn_80a12370(actor: usize) {
    if platform::read_u32(actor + 0x9EC) == 0 {
        return;
    }

    if platform::read_u16(actor + 0x500) == 0 {
        platform::write_u16(actor + 0x500, 2);
        let step = platform::read_u32(actor + 0x9E0).wrapping_add(1);
        platform::write_u32(actor + 0x9E0, step);
        platform::write_u32(
            actor + 0x998,
            platform::read_u32(crate::platform::rel(0x80B2_AF38) + ((step as usize * 4) & 4)),
        );
    }

    let old = platform::read_u32(actor + 0x9E4);
    let count = old.wrapping_add(1);
    let delta = platform::read_u16(crate::platform::rel(0x80B2_AF40) + ((old as usize & 7) * 2)) as i16;
    platform::write_u32(actor + 0x9E4, count);

    let yaw = (platform::read_u16(actor + 0x9D4) as i16).wrapping_add(delta);
    platform::write_u16(actor + 0x9D4, yaw as u16);

    if count as i32 > 0xF {
        platform::write_u32(actor + 0x998, platform::read_u32(crate::platform::rel(0x80B2_AEE8)));
        platform::write_u32(actor + 0x9EC, 0);
        platform::write_u16(actor + 0x9D4, 0);
    }

    fn_80a12350(actor);
}

/// Normalises a state/name descriptor: builds its name object and, for a
/// positive mode, hands it to the engine's second callback.
///
/// Byte-for-byte the same body as [`fn_80a111b0`]; this is the first entry of
/// the next actor block in the `0x80A10000` bucket.
///
/// # Original
/// - Ghidra: `FUN_80a135a0` at `0x80A135A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a135a0_FUN_80a135a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn fn_80a135a0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`fn_80a135a0`]; the export contains the same
/// five instructions at both addresses.
///
/// # Original
/// - Ghidra: `FUN_80a13600` at `0x80A13600` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13600_FUN_80a13600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80a135a0`].
pub unsafe fn fn_80a13600(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed descriptor pointer `0x80357BF4` in the `main.dol` data
/// section.
///
/// # Original
/// - Ghidra: `FUN_80a13660` at `0x80A13660` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13660_FUN_80a13660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80a13660() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`fn_80a11360`].
///
/// # Original
/// - Ghidra: `FUN_80a13750` at `0x80A13750` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13750_FUN_80a13750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80a13750(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this actor's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a13830` at `0x80A13830` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13830_FUN_80a13830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `name_object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `other` - candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export does not
/// check the `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn fn_80a13830(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(FN_802E1C40, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

/// Deleting-destructor forwarder; one of the block's two 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80a138f0` at `0x80A138F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a138f0_FUN_80a138f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a138f0(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80a138f0`].
///
/// # Original
/// - Ghidra: `FUN_80a13920` at `0x80A13920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13920_FUN_80a13920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a13920(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Tail-calls `0x800944C0` on the `+0x98C` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80a12110` at `0x80A12110` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a12110_FUN_80a12110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x98C` is forwarded as the callee's `r3`.
///
/// # Side effects
/// Calls `0x800944C0(this + 0x98C)`.
///
/// # Safety
/// The actor and its `+0x98C` sub-object must be live.
///
/// # Confidence
/// medium - the `addi r3,r3,0x98C` and the import addend `0x800944C0` are
/// exact; the callee has no export, so its role is not established.
pub unsafe fn fn_80a12110(this: usize) {
    let _ = call1(W140_FN_800944C0, (this + 0x98C) as u32);
}
