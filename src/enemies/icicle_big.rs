//! `daEnBigIcicle_c`: 10 functions.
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
        fn_80a122f0(actor, platform::read_u32(actor + 0x9A4));
        return;
    }

    if platform::read_u16(actor + 0x500) != 0 {
        return;
    }

    let ready = if platform::read_u32(actor + 0x9AC) == 0 {
        fn_80a12120(actor) != 0
    } else {
        fn_80a12240(actor) != 0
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

    fn_80a12070(actor, 1);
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
