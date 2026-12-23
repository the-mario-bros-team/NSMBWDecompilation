//! `daEnSlipPenguin2_c`: 59 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Switches the penguin to the attack entry state when it reaches the
/// playfield edge.
///
/// Facing `0` compares `x + 0x80B319DC` against the scene's low bound at
/// `0x80429E00+0x38`; facing `1` compares the high bound
/// (`+0x38 + +0x40`) against `x - 0x80B319DC`. On a hit the walk animation is
/// replayed and [`fn_80b01290`] performs the state switch.
///
/// # Original
/// - Ghidra: `FUN_80b01db0` at `0x80B01DB0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b01db0_FUN_80b01db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// May rebind the animation and switch state through [`fn_80b01290`].
///
/// # Safety
/// The scene bounds object and the actor must be valid.
///
/// # Confidence
/// high - both bounds and both facing branches are explicit.
pub unsafe fn fn_80b01db0(actor: usize) {
    let reference = platform::read_u32(0x8042_9E00) as usize;
    if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        if read_f32(crate::platform::rel(0x80B3_19DC)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
            <= read_f32(reference + 0x38)
        {
            platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                actor,
                0,
                0,
            ));
            platform::in_frame(crate::platform::rel(0x80B0_1290u32), || fn_80b01290(actor));
        }
    } else if read_f32(reference + 0x38) + read_f32(reference + 0x40)
        <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(0x80B3_19DC))
    {
        platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
            read_f32(crate::platform::rel(0x80B3_1928)) as f64,
            read_f32(crate::platform::rel(0x80B3_1924)) as f64,
            actor,
            0,
            0,
        ));
        platform::in_frame(crate::platform::rel(0x80B0_1290u32), || fn_80b01290(actor));
    }
}

/// Resets the penguin for the dive attack.
///
/// The vertical speed is overwritten with `0x80B319F8`, the attack animation
/// is replayed, the ice effect handle is created through [`fn_80b009e0`], and
/// the horizontal speed, pitch and dive timer (`+0x10B4 = 13`) are set from
/// the facing-indexed tables.
///
/// # Original
/// - Ghidra: `FUN_80b01e70` at `0x80B01E70` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b01e70_FUN_80b01e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor entering the dive attack.
///
/// # Side effects
/// Writes `+0xB4`, `+0xE8`, `+0xEC`, `+0xF0`, `+0x102` and `+0x10B4`; may
/// spawn effect `199`.
///
/// # Safety
/// The actor and the animation holders must be valid.
///
/// # Confidence
/// high - every constant, table index and store is explicit.
pub unsafe fn fn_80b01e70(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(read_f32(crate::platform::rel(0x80B3_19F8)));
    platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
        read_f32(crate::platform::rel(0x80B3_1928)) as f64,
        read_f32(crate::platform::rel(0x80B3_1924)) as f64,
        actor,
        0,
        0,
    ));
    // observed: the facing byte is latched before the effect call.
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    platform::in_frame(crate::platform::rel(0x80B0_09E0u32), || fn_80b009e0(actor));

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_1908) + facing * 4));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(crate::platform::rel(0x80B3_18F0) + facing * 2)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(0x80B3_18C0)));
    platform::write_u16(actor + 0x10B4, 0xD);
}

/// Advances the dive-attack animation and counts the dive timer down.
///
/// When `+0x10B4` reaches zero, [`fn_80b01290`] switches the actor out of the
/// dive state.
///
/// # Original
/// - Ghidra: `FUN_80b01f20` at `0x80B01F20` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b01f20_FUN_80b01f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor in the dive attack.
///
/// # Side effects
/// Advances the `+0x548` animation, runs the base update `0x800955F0` and may
/// switch state.
///
/// # Safety
/// The animation holder and the actor must be valid.
///
/// # Confidence
/// high - the vtable slot, timer and switch call are explicit.
pub unsafe fn fn_80b01f20(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(0x8009_55F0, actor as u32);

    let timer = (platform::read_u16(actor + 0x10B4) as i16).wrapping_sub(1);
    platform::write_u16(actor + 0x10B4, timer as u16);
    if timer == 0 {
        platform::in_frame(crate::platform::rel(0x80B0_1290u32), || fn_80b01290(actor));
    }
}

/// Sets the penguin up for the dive attack without the vertical kick.
///
/// This is the sibling of [`fn_80b01e70`]: it recreates the ice effect, sets
/// the facing speed/pitch only when the actor is not already committed to the
/// dive, stores `0x80B31A00` at `+0x114`, and clears the four mode bytes
/// `+0x10B7`, `+0x10B9`, `+0x10BA` and `+0x10BD`.
///
/// # Original
/// - Ghidra: `FUN_80b01f80` at `0x80B01F80` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b01f80_FUN_80b01f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor entering the attack state.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0`, `+0x102`, `+0x114` and four mode bytes;
/// may spawn effect `199`.
///
/// # Safety
/// The actor and the animation holders must be valid.
///
/// # Confidence
/// high - all stores and the effect call are explicit; Ghidra omits the effect
/// argument, recovered from [`fn_80b009e0`]'s only call shape.
pub unsafe fn fn_80b01f80(actor: usize) {
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;

    platform::in_frame(crate::platform::rel(0x80B0_09E0u32), || fn_80b009e0(actor));
    if platform::read_u8(actor + 0x10B8) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_1908) + facing * 4));
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(crate::platform::rel(0x80B3_18F0) + facing * 2)) as i16);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(0x80B3_18C0)));
    }

    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_1A00))));
    platform::write_u8(actor + 0x10B7, 0);
    platform::write_u8(actor + 0x10B9, 0);
    platform::write_u8(actor + 0x10BA, 0);
    platform::write_u8(actor + 0x10BD, 0);
}

/// Main per-frame handler for the penguin's walking/ice state.
///
/// Order of operations (all observed):
/// 1. advance the `+0x548` animation;
/// 2. if `+0x10BA` is set and `+0x588` reports a finished clip, replay the
///    idle animation and clear `+0x10BA`;
/// 3. while `+0x10B8` is set, bleed the forward speed toward zero;
/// 4. run the base update `0x8006CDE0` unless a cooldown (`+0x10BD`) or a
///    walk/air combination suppresses it, then `0x800955F0`;
/// 5. query the physics block `+0x1EC` through `0x80072BC0`, align the pitch
///    with [`fn_80b00d70`], and either coast/decelerate or emit the moving
///    sound `0x1F6` and clear the turn flags;
/// 6. query `0x8006FA40`; if the ground is reached, either play the turn
///    animation `6` and flip the facing, or (dive) blend the pitch back and
///    restore the facing speed;
/// 7. store the new moving flag at `+0x10BB`.
///
/// The mode bytes are read by several handlers in this block; the roles below
/// are inferred from their use:
/// * `+0x10B7` - "turn animation already requested";
/// * `+0x10B8` - "dive / committed turn";
/// * `+0x10B9` - "was walking";
/// * `+0x10BA` - "return to idle when the clip ends";
/// * `+0x10BB` - "moving snapshot";
/// * `+0x10BD` - "cooldown counter".
///
/// # Original
/// - Ghidra: `FUN_80b02040` at `0x80B02040` (864 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b02040_FUN_80b02040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor (the pointer arrives through the CodeWarrior
///   prologue thunk `0x802DCD74`, which Ghidra prints as a returning call).
///
/// # Side effects
/// Animation advances, base updates, a sound request `0x1F6`, several state
/// changes and many actor-field writes.
///
/// # Safety
/// The actor, its `+0x548`/`+0x588` holders and the physics block must be
/// valid; the effect manager at `0x80429D5C` must be initialised.
///
/// # Confidence
/// medium - control flow is complete; only the flag meanings are inferred.
pub unsafe fn fn_80b02040(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );

    if platform::read_u8(actor + 0x10BA) != 0
        && call1(0x8016_9020, (actor + 0x588) as u32) != 0
    {
        platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
            read_f32(crate::platform::rel(0x80B3_1928)) as f64,
            read_f32(crate::platform::rel(0x80B3_1924)) as f64,
            actor,
            0,
            0,
        ));
        platform::write_u8(actor + 0x10BA, 0);
    }

    // observed: dive commit bleeds the forward speed toward zero.
    if platform::read_u8(actor + 0x10B8) != 0 {
        let zero = read_f32(crate::platform::rel(0x80B3_18C0));
        let step = read_f32(crate::platform::rel(0x80B3_1A08));
        let mut speed;
        if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() + step;
            if zero <= speed {
                speed = zero;
            }
        } else {
            speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() - step;
            if speed <= zero {
                speed = zero;
            }
        }
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
    }

    if platform::read_u8(actor + 0x10BD) == 0
        && (platform::read_u8(actor + 0x10B8) == 0
            || platform::read_u8(actor + 0x10B9) == 0)
    {
        call1(0x8006_CDE0, actor as u32);
    }
    call1(0x8009_55F0, actor as u32);

    // observed: 0x80072BC0 returns the "airborne/grounded" word for +0x1EC.
    let grounded = call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    let moving = (grounded != 0) as u32;
    platform::in_frame(crate::platform::rel(0x80B0_0D70u32), || fn_80b00d70(actor, moving as i32));

    if moving == 0 {
        if platform::read_u8(actor + 0x10BB) == 0 {
            if platform::read_u8(actor + 0x10BD) != 0 {
                let timer = platform::read_u8(actor + 0x10BD);
                platform::write_u8(actor + 0x10BD, timer - 1);
            }
        } else {
            let mut dive = platform::read_u8(actor + 0x10B8);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
            if dive == 0 && platform::in_frame(crate::platform::rel(0x80B0_0BE0u32), || fn_80b00be0(actor)) != 0 {
                dive = 1;
            }
            if dive != 0 {
                platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                    read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                    read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                    actor,
                    4,
                    0,
                ));
                platform::write_u8(actor + 0x10B7, 1);
                platform::write_u8(actor + 0x10BA, 0);
            }
            platform::write_u8(actor + 0x10B9, 1);
            platform::write_u8(actor + 0x10BD, 10);
        }
    } else {
        let owner = platform::read_u32(actor);
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call5(
            0x8019_8660,
            platform::read_u32(0x8042_9D5C),
            0x1F6,
            owner,
            position.as_mut_ptr() as u32,
            0,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
        if platform::read_u8(actor + 0x10BB) == 0 {
            if platform::read_u8(actor + 0x10B7) != 0
                || platform::read_u8(actor + 0x10BA) != 0
            {
                platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                    read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                    read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                    actor,
                    0,
                    0,
                ));
            }
            platform::write_u8(actor + 0x10B7, 0);
            platform::write_u8(actor + 0x10BA, 0);
        }
        platform::write_u8(actor + 0x10BD, 0);
    }

    let contact = call2(0x8006_FA40, (actor + 0x1EC) as u32, 0);

    if platform::read_u8(actor + 0x10B8) == 0 {
        let mut turn = (contact != 0) as u32;
        if moving != 0 && platform::in_frame(crate::platform::rel(0x80B0_0C70u32), || fn_80b00c70(actor)) != 0 {
            turn = 1;
        }
        if turn != 0 {
            if platform::read_u8(actor + 0x10B7) == 0 {
                platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                    read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                    read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                    actor,
                    6,
                    1,
                ));
                platform::write_u8(actor + 0x10BA, 1);
            }
            let facing = crate::game::layouts::DActor::at(actor as usize).facing() ^ 1;
            crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
            if contact != 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_18C0)));
            }
            platform::write_u8(actor + 0x10B8, 1);
        }
    } else {
        let direction = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        // observed 0x80B022B0 / 0x80B0251C: `lhax` loads the halfword signed
        // (table entry 1 at 0x80B318F0 is 0xC000 = -0x4000).
        let pitch = platform::read_u16(crate::platform::rel(0x80B3_18F0) + direction * 2)
            as i16 as i32 as u32;
        if call3(0x8015_F4F0, (actor + 0x102) as u32, pitch as u32, 0x556) == 0 {
            if contact != 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_18C0)));
            }
        } else {
            platform::write_u8(actor + 0x10B8, 0);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_1908) + direction * 4)));
            platform::write_u8(actor + 0x10B9, 0);
        }
    }

    // observed: both final branches store the same snapshot byte. The
    // instruction pair is `neg`/`or` followed by `rlwinm r0,r0,1,31,31`, i.e.
    // the "any non-zero" test that Ghidra prints as two shifts.
    platform::write_u8(actor + 0x10BB, (grounded != 0) as u8);
}

/// Plays one animation and positions the penguin for the "ice ball" state.
///
/// # Original
/// - Ghidra: `FUN_80b023a0` at `0x80B023A0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b023a0_FUN_80b023a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Replays animation `2`, writes `+0x102` or `+0xE8`, then releases the ice
/// effect through [`fn_80b00b10`].
///
/// # Safety
/// The animation holders and effect handle must be valid.
///
/// # Confidence
/// high - every store and the release call are explicit.
pub unsafe fn fn_80b023a0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
        read_f32(crate::platform::rel(0x80B3_1928)) as f64,
        read_f32(crate::platform::rel(0x80B3_1924)) as f64,
        actor,
        2,
        1,
    ));

    if platform::read_u8(actor + 0x10B8) == 0 {
        let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(crate::platform::rel(0x80B3_18F0) + facing * 2)) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_18C0)));
    }

    platform::in_frame(crate::platform::rel(0x80B0_0B10u32), || fn_80b00b10(actor));
}

/// Per-frame handler for the sliding/approach state.
///
/// While the dive flag is clear, the forward speed is accelerated or braked
/// toward the facing limit; then the base updates and ground test run, a
/// landing flips the facing, and a finished `+0x588` clip switches the state
/// through the class vtable `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_80b02430` at `0x80B02430` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b02430_FUN_80b02430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Advances animation, writes `+0xE8`/`+0xEC`/`+0x102`/`+0x10B8`/`+0x10BB`,
/// and may switch state.
///
/// # Safety
/// The animation holders, physics block and class vtable must be valid.
///
/// # Confidence
/// high - the two speed clamps, the two ground tests and the state switch are
/// all explicit.
pub unsafe fn fn_80b02430(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );

    if platform::read_u8(actor + 0x10B8) == 0 {
        let mut speed;
        if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() + read_f32(crate::platform::rel(0x80B3_1A0C));
            if speed < read_f32(crate::platform::rel(0x80B3_18C4)) {
                speed = read_f32(crate::platform::rel(0x80B3_18C4));
            }
        } else {
            speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() - read_f32(crate::platform::rel(0x80B3_1A0C));
            if read_f32(crate::platform::rel(0x80B3_18C8)) < speed {
                speed = read_f32(crate::platform::rel(0x80B3_18C8));
            }
        }
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
    }

    call1(0x8006_CDE0, actor as u32);
    call1(0x8009_55F0, actor as u32);

    let grounded = call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    let moving = (grounded != 0) as i32;
    platform::in_frame(crate::platform::rel(0x80B0_0D70u32), || fn_80b00d70(actor, moving));
    if moving != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
    }

    if platform::read_u8(actor + 0x10B8) == 0 {
        let contact = call2(0x8006_FA40, (actor + 0x1EC) as u32, 0);
        if contact != 0 {
            platform::write_u8(actor + 0x10B8, 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_18C0)));
            let facing = crate::game::layouts::DActor::at(actor as usize).facing() ^ 1;
            crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
        }
    } else {
        let direction = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        // observed 0x80B022B0 / 0x80B0251C: `lhax` loads the halfword signed
        // (table entry 1 at 0x80B318F0 is 0xC000 = -0x4000).
        let pitch = platform::read_u16(crate::platform::rel(0x80B3_18F0) + direction * 2)
            as i16 as i32 as u32;
        if call3(0x8015_F4F0, (actor + 0x102) as u32, pitch as u32, 0x556) != 0 {
            platform::write_u8(actor + 0x10B8, 0);
        }
    }

    if call1(0x8016_9020, (actor + 0x588) as u32) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_8300),
        );
    }

    platform::write_u8(actor + 0x10BB, (grounded != 0) as u8);
}

/// Plays animation `1` and applies the facing pitch.
///
/// # Original
/// - Ghidra: `FUN_80b025c0` at `0x80B025C0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b025c0_FUN_80b025c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Rebinds the animation and calls [`fn_80b010b0`].
///
/// # Safety
/// The actor and its animation holders must be valid.
///
/// # Confidence
/// high - both calls and the clip index are explicit.
pub unsafe fn fn_80b025c0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
        read_f32(crate::platform::rel(0x80B3_1928)) as f64,
        read_f32(crate::platform::rel(0x80B3_1924)) as f64,
        actor,
        1,
        0,
    ));
    fn_80b010b0(actor);
}

/// Enters the launch/jump state: animation `5`, facing speed, pitch and no
/// roll.
///
/// # Original
/// - Ghidra: `FUN_80b02630` at `0x80B02630` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b02630_FUN_80b02630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Writes `+0xE8`, `+0x100` and `+0x102` from the facing-indexed tables.
///
/// # Safety
/// The actor and its animation holders must be valid.
///
/// # Confidence
/// high - the table bases and the three stores are explicit.
pub unsafe fn fn_80b02630(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
        read_f32(crate::platform::rel(0x80B3_1928)) as f64,
        read_f32(crate::platform::rel(0x80B3_1924)) as f64,
        actor,
        5,
        0,
    ));

    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let speed = platform::read_u32(crate::platform::rel(0x80B3_1A10) + facing * 4);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(crate::platform::rel(0x80B3_18F0) + facing * 2)) as i16);
}

/// Per-frame handler for the airborne/attack state.
///
/// The animation and base updates run first; while the physics block reports
/// motion the vertical speed is cleared and the ice trail is emitted. A ground
/// contact calls [`fn_80b00730`]; otherwise the handler waits for `+0xEA7`,
/// rebinds the model from `0x80B3192C` and switches state to `0x80B78300`.
///
/// # Original
/// - Ghidra: `FUN_80b026c0` at `0x80B026C0` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b026c0_FUN_80b026c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Advances animation, may emit the ice trail and may switch state.
///
/// # Safety
/// The animation holders, physics block and class vtable must be valid.
///
/// # Confidence
/// high - the branches, the two literals and the switch call are explicit.
pub unsafe fn fn_80b026c0(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(0x8006_CDE0, actor as u32);
    call1(0x8009_55F0, actor as u32);

    let grounded = call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
        platform::in_frame(crate::platform::rel(0x80B0_0FC0u32), || fn_80b00fc0(actor));
    }

    let contact = call2(0x8006_FA40, (actor + 0x1EC) as u32, 0);
    if contact == 0 {
        if platform::read_u8(actor + 0xEA7) == 0 {
            call3(
                0x8008_C3E0,
                (actor + 0x148) as u32,
                actor as u32,
                crate::platform::rel(0x80B3_192C),
            );
            call1(0x8007_F950, (actor + 0xEA8) as u32);
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_8300),
            );
        }
    } else {
        platform::in_frame(crate::platform::rel(0x80B0_0730u32), || fn_80b00730(actor));
    }

    platform::write_u8(actor + 0x10BB, (grounded != 0) as u8);
}

/// Enters the landing state: animation `5`, facing speed and pitch, roll
/// cleared and cooldown reset.
///
/// # Original
/// - Ghidra: `FUN_80b027d0` at `0x80B027D0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b027d0_FUN_80b027d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Writes `+0xE8`, `+0x100`, `+0x102` and `+0x10BD`.
///
/// # Safety
/// The actor and its animation holders must be valid.
///
/// # Confidence
/// high - all four stores and the clip index are explicit.
pub unsafe fn fn_80b027d0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
        read_f32(crate::platform::rel(0x80B3_1928)) as f64,
        read_f32(crate::platform::rel(0x80B3_1924)) as f64,
        actor,
        5,
        0,
    ));

    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_1908) + facing * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(crate::platform::rel(0x80B3_18F0) + facing * 2)) as i16);
    platform::write_u8(actor + 0x10BD, 0);
}

/// Per-frame handler for the walking/turning state.
///
/// The handler advances the animation, applies the base update while the
/// cooldown allows it, brakes or holds the vertical speed depending on the
/// moving snapshot, and then either replays the walk cycle and switches back to
/// `0x80B78280`, or refreshes the attack block through [`fn_80b00730`].
///
/// # Original
/// - Ghidra: `FUN_80b02860` at `0x80B02860` (376 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b02860_FUN_80b02860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Advances animation, may emit the ice trail, clears `+0xEC`, writes the
/// cooldown `+0x10BD`, the moving snapshot `+0x10BB` and may switch state.
///
/// # Safety
/// The animation holders, physics block and class vtable must be valid.
///
/// # Confidence
/// high - every branch and store is explicit.
pub unsafe fn fn_80b02860(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );

    if platform::read_u8(actor + 0x10BD) == 0 {
        call1(0x8006_CDE0, actor as u32);
    }
    call1(0x8009_55F0, actor as u32);

    let grounded = call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
        platform::write_u8(actor + 0x10BD, 0);
    } else if platform::read_u8(actor + 0x10BB) == 0 {
        let timer = platform::read_u8(actor + 0x10BD);
        if timer != 0 {
            platform::write_u8(actor + 0x10BD, timer - 1);
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_18C0)));
        platform::write_u8(actor + 0x10BD, 5);
    }

    let contact = call2(0x8006_FA40, (actor + 0x1EC) as u32, 0);
    if contact == 0 {
        if grounded != 0 {
            platform::in_frame(crate::platform::rel(0x80B0_0FC0u32), || fn_80b00fc0(actor));
        }
        if platform::read_u8(actor + 0xEA7) == 0 {
            call3(
                0x8008_C3E0,
                (actor + 0x148) as u32,
                actor as u32,
                crate::platform::rel(0x80B3_192C),
            );
            call1(0x8007_F950, (actor + 0xEA8) as u32);
            platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                actor,
                0,
                0,
            ));
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_8280),
            );
        }
    } else {
        platform::in_frame(crate::platform::rel(0x80B0_0730u32), || fn_80b00730(actor));
    }

    platform::write_u8(actor + 0x10BB, (grounded != 0) as u8);
}


// ---------------------------------------------------------------------------
// Class skeleton
// ---------------------------------------------------------------------------

/// Releases a registration object of the rail actor.
///
/// # Original
/// - Ghidra: `FUN_80b03780` at `0x80B03780` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03780_FUN_80b03780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: registration object; may be null.
/// - `mode`: positive values run the extra release call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, for a positive `mode`, `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object.
///
/// # Confidence
/// high - the guard, the two calls and the return are the whole body.
pub unsafe fn fn_80b03780(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second copy of [`fn_80b03780`].
///
/// # Original
/// - Ghidra: `FUN_80b037e0` at `0x80B037E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b037e0_FUN_80b037e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: registration object; may be null.
/// - `mode`: positive values run the extra release call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Identical to [`fn_80b03780`].
///
/// # Safety
/// `state` must be null or a live object.
///
/// # Confidence
/// high - the export is byte-for-byte the same sequence as the sibling.
pub unsafe fn fn_80b037e0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Constant producer: returns the fixed data pointer `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80b03840` at `0x80B03840` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03840_FUN_80b03840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4` on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return constant is literal.
pub unsafe fn fn_80b03840() -> u32 {
    0x8035_7BF4
}

/// Second constant producer of the same class, returning `0x80357BB4`.
///
/// # Original
/// - Ghidra: `FUN_80b03850` at `0x80B03850` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03850_FUN_80b03850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4` on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return constant is literal.
pub unsafe fn fn_80b03850() -> u32 {
    0x8035_7BB4
}

/// Walks the `+0x30` child chain while each child's vtable slot `+0xC` reports
/// "not ready", returning the parent of the first ready child.
///
/// The export unrolls five checks and then recurses on the fifth child; that
/// is the compiler's form of the loop below. The shape is identical to
/// [`fn_80b1c4f0`].
///
/// # Original
/// - Ghidra: `FUN_80b03940` at `0x80B03940` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03940_FUN_80b03940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// One virtual call per link; nothing is written.
///
/// # Safety
/// Every `+0x30` link must address an object with a readable vtable.
///
/// # Confidence
/// high - the probe, the link dereference and the recursion are literal; the
/// `+0xC` slot's role is the same one established for [`fn_80b1c4f0`].
pub unsafe fn fn_80b03940(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this object's name equals `other` after both strings are
/// reduced to the part after their last `:`.
///
/// The object's name comes from its own vtable slot `+0x20`. `0x802E1C40` is
/// `strrchr`, so the comparison ignores the `daEn..._c:` class prefix that the
/// engine keeps on every state name.
///
/// # Original
/// - Ghidra: `FUN_80b03a20` at `0x80B03A20` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03a20_FUN_80b03a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object whose vtable slot `+0x20` returns its name string.
/// - `other`: the name string to compare against.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// One virtual call; nothing is written.
///
/// # Safety
/// Both strings must be NUL-terminated and `this` must expose a valid vtable.
///
/// # Confidence
/// medium - the two `strrchr` calls and the `strcmp` are literal, but the
/// `+0x20` name accessor is named from the sibling predicates rather than from
/// a symbol.
pub unsafe fn fn_80b03a20(this: usize, other: usize) -> bool {
    let mut rhs = other;
    let found = call2(FN_802E1C40, other as u32, 0x3A) as usize;
    if found != 0 {
        rhs = found + 1;
    }

    let vtable = platform::read_u32(this) as usize;
    let name = call1(platform::read_u32(vtable + 0x20) as usize, this as u32) as usize;
    let found = call2(FN_802E1C40, name as u32, 0x3A) as usize;

    // The export keeps the `+ 1` even when strrchr found nothing; the class
    // prefix is always present in practice.
    call2(FN_802E1AB4, (found + 1) as u32, rhs as u32) == 0
}

/// Deleting-destructor forwarder: calls `0x802DCBFC(second, second, first)`.
///
/// # Original
/// - Ghidra: `FUN_80b03ae0` at `0x80B03AE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03ae0_FUN_80b03ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: object passed as both the first and the second argument.
///
/// # Side effects
/// One call; the callee's effect is not established in this module.
///
/// # Safety
/// Both arguments must be acceptable to `0x802DCBFC`.
///
/// # Confidence
/// low - the argument order is literal, but the callee's role is unnamed and
/// the second argument is duplicated by the compiler.
pub unsafe fn fn_80b03ae0(first: usize, second: usize) {
    crate::game::bases::interface_call_thunk::<u32>(first as usize, second as u32, 0x18);
}

/// Second copy of [`fn_80b03ae0`].
///
/// # Original
/// - Ghidra: `FUN_80b03b10` at `0x80B03B10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03b10_FUN_80b03b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: object passed as both the first and the second argument.
///
/// # Side effects
/// Identical to [`fn_80b03ae0`].
///
/// # Safety
/// Both arguments must be acceptable to `0x802DCBFC`.
///
/// # Confidence
/// low - same reason as the sibling: the callee has no established name.
pub unsafe fn fn_80b03b10(first: usize, second: usize) {
    crate::game::bases::interface_call_thunk::<u32>(first as usize, second as u32, 0x24);
}


// ===========================================================================
// 11. Wave 9: the penguin2-model actor block
//
// This run covers 30 functions in `0x80B00050..0x80B01350`. The model setup at
// `0x80B002D0` loads the strings `penguin2`, `penguin` and
// `g3d/penguin2.brres` from the REL data section, so the block belongs to a
// penguin actor. The class name itself is not encoded in the export; every
// function therefore keeps its address name.
//
// The block is a complete gameplay slice:
//   * `0x80B00050..0x80B00280` are frame callbacks for the embedded ice
//     sub-object at `+0x5C4`;
//   * `0x80B002D0..0x80B00460` build and place the penguin model;
//   * `0x80B005E0..0x80B00880` install and resolve the attack hitbox;
//   * `0x80B009E0..0x80B00FC0` manage the spawned effect, animation matrix,
//     ground probes and list queries;
//   * `0x80B010B0..0x80B01350` are state helpers and the state initialiser.
//
// `0x80B00C70` is deliberately not translated: its export contains paired-
// single (GQR) quantisation noise, so its body is not a faithful source.
// ===========================================================================

/// Writes the ice sub-object's first state word and enters state 1.
///
/// # Original
/// - Ghidra: `FUN_80b00050` at `0x80B00050` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00050_FUN_80b00050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `ice` - embedded ice sub-object (the actor's `+0x5C4`).
///
/// # Side effects
/// Writes the `u16` at `+0x8E0` and the state byte at `+0x8E3`.
///
/// # Safety
/// `ice` must be a valid, writable sub-object.
///
/// # Confidence
/// high - both stores are explicit.
pub unsafe fn fn_80b00050(ice: usize) {
    platform::write_u16(ice + 0x8E0, 0x186);
    platform::write_u8(ice + 0x8E3, 1);
}

/// Moves the ice sub-object from state 1/2 to state 4.
///
/// # Original
/// - Ghidra: `FUN_80b00070` at `0x80B00070` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00070_FUN_80b00070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `ice` - embedded ice sub-object.
///
/// # Side effects
/// May write state byte `+0x8E3`.
///
/// # Safety
/// `ice` must be valid.
///
/// # Confidence
/// high - the `(state - 1) > 1` guard and the store are explicit.
pub unsafe fn fn_80b00070(ice: usize) {
    let state = platform::read_u8(ice + 0x8E3);
    if (state.wrapping_sub(1)) > 1 {
        return;
    }
    platform::write_u8(ice + 0x8E3, 4);
}

/// Moves the ice sub-object from state 1/2 to state 5 and rewrites its timer.
///
/// # Original
/// - Ghidra: `FUN_80b00090` at `0x80B00090` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00090_FUN_80b00090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `ice` - embedded ice sub-object.
///
/// # Side effects
/// May write `+0x8E0` (100) and `+0x8E3` (5).
///
/// # Safety
/// `ice` must be valid.
///
/// # Confidence
/// high - the guard and both stores are explicit.
pub unsafe fn fn_80b00090(ice: usize) {
    let state = platform::read_u8(ice + 0x8E3);
    if (state.wrapping_sub(1)) > 1 {
        return;
    }
    platform::write_u16(ice + 0x8E0, 100);
    platform::write_u8(ice + 0x8E3, 5);
}

/// Resolves an attack against one other actor and reports whether it hit.
///
/// The other actor must be in mode 1 (`+0x38C`) and its `+0x3D4` predicate must
/// accept the hit. [`fn_80b00880`] then performs the actual hit response.
///
/// # Original
/// - Ghidra: `FUN_80b000c0` at `0x80B000C0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b000c0_FUN_80b000c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor that owns the hitbox.
/// * `other` - candidate victim actor.
///
/// # Returns
/// `1` when the hit response ran, `0` otherwise.
///
/// # Side effects
/// May call [`fn_80b00880`] and the victim's `+0x3D4` predicate.
///
/// # Safety
/// Both actors and the victim's class vtable must be valid.
///
/// # Confidence
/// high - the mode test, predicate call and return values are explicit.
pub unsafe fn fn_80b000c0(actor: usize, other: usize) -> u32 {
    if platform::read_u8(other + 0x38C) == 1 {
        let vtable = platform::read_u32(other + 0x60) as usize;
        if call1(platform::read_u32(vtable + 0x3D4) as usize, other as u32) != 0 {
            platform::in_frame(crate::platform::rel(0x80B0_0880u32), || fn_80b00880(actor, other));
            return 1;
        }
    }
    0
}

/// Handles the `0x69` event on the penguin actor.
///
/// # Original
/// - Ghidra: `FUN_80b00140` at `0x80B00140` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00140_FUN_80b00140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor; only `+0x5C4` is used.
/// * `event` - event record whose `u16` at `+0x8` is the event id.
///
/// # Returns
/// `true` when the event id is `0x69`.
///
/// # Side effects
/// For event `0x69`, advances the ice sub-object with [`fn_80b00090`].
///
/// # Safety
/// `event` must be readable and `actor+0x5C4` writable.
///
/// # Confidence
/// high - the event id, sub-object offset and call are explicit.
pub unsafe fn fn_80b00140(actor: usize, event: usize) -> bool {
    let matches = platform::read_u16(event + 8) == 0x69;
    if matches {
        fn_80b00090(actor + 0x5C4);
    }
    matches
}

/// Frame callback: tries the attack response, otherwise falls back to the
/// generic event handler.
///
/// # Original
/// - Ghidra: `FUN_80b00180` at `0x80B00180` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00180_FUN_80b00180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
/// * `event` - event record.
///
/// # Side effects
/// May run the hit response or the ice event handler.
///
/// # Safety
/// Both actors must be valid.
///
/// # Confidence
/// medium - Ghidra prints `FUN_80b000c0()` without arguments; the two incoming
/// parameters are inferred from the sibling callbacks and the callee body.
pub unsafe fn fn_80b00180(actor: usize, event: usize) {
    let handled = platform::in_frame(crate::platform::rel(0x80B0_00C0u32), || fn_80b000c0(actor, event));
    if handled == 0 {
        platform::in_frame(crate::platform::rel(0x80B0_0140u32), || fn_80b00140(actor, event));
    }
}

/// Frame callback: reacts to a body hit by reversing speed and refreshing the
/// hitbox.
///
/// The victim's vtable `+0x6C` returns a pointer to a type byte. Types `0..3`
/// that also pass `0x80056CF0(victim, 0x1C)` are copied to `+0x38D`, the
/// horizontal speed is negated and [`fn_80b00730`] reinstalls the hitbox.
///
/// # Original
/// - Ghidra: `FUN_80b001d0` at `0x80B001D0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b001d0_FUN_80b001d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
/// * `event` - collision event; `+0x38C` is its mode and `+0x60` its vtable.
///
/// # Side effects
/// May write `+0x38D` and `+0xE8` and reinstall the hitbox.
///
/// # Safety
/// The event vtable and the `0x80056CF0` helper must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the meaning of type byte `+0x38D` and the
/// `0x1C` selector are inferred from the attack block.
pub unsafe fn fn_80b001d0(actor: usize, event: usize) {
    if platform::read_u8(event + 0x38C) == 1 {
        let vtable = platform::read_u32(event + 0x60) as usize;
        let kind_ptr = call1(platform::read_u32(vtable + 0x6C) as usize, event as u32) as usize;
        let kind = platform::read_u8(kind_ptr);
        if kind < 4 && call2(0x8005_6CF0, event as u32, 0x1C) != 0 {
            platform::write_u8(actor + 0x38D, kind);
            let speed = read_f32(actor + 0xE8);
            write_f32(actor + 0xE8, -speed);
            platform::in_frame(crate::platform::rel(0x80B0_0730u32), || fn_80b00730(actor));
            return;
        }
    }
    platform::in_frame(crate::platform::rel(0x80B0_0140u32), || fn_80b00140(actor, event));
}

/// Second frame callback with the same attack/event split as
/// [`fn_80b00180`].
///
/// # Original
/// - Ghidra: `FUN_80b00280` at `0x80B00280` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00280_FUN_80b00280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
/// * `event` - event record.
///
/// # Side effects
/// May run the hit response or the ice event handler.
///
/// # Safety
/// Both actors must be valid.
///
/// # Confidence
/// medium - the missing callee arguments are inferred as in
/// [`fn_80b00180`].
pub unsafe fn fn_80b00280(actor: usize, event: usize) {
    let handled = platform::in_frame(crate::platform::rel(0x80B0_00C0u32), || fn_80b000c0(actor, event));
    if handled == 0 {
        platform::in_frame(crate::platform::rel(0x80B0_0140u32), || fn_80b00140(actor, event));
    }
}

/// Builds the penguin model and its animation holders.
///
/// Observed assets: archive `penguin2`, model `penguin`, brres
/// `g3d/penguin2.brres` and the first animation from the table at
/// `0x80B318CC`. The model holder lives at `+0x544`, the animation holder at
/// `+0x548`/`+0x588`, and the ice sub-object at `+0x5C4`.
///
/// # Original
/// - Ghidra: `FUN_80b002d0` at `0x80B002D0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b002d0_FUN_80b002d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor whose model is being created.
///
/// # Side effects
/// Allocates/loads model assets, initialises holders and the ice sub-object.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, stores and helper calls are explicit.
pub unsafe fn fn_80b002d0(actor: usize) {
    // observed: reset the model holder at +0x528.
    call5(FN_800690C0, (actor + 0x528) as u32, 0xFFFF_FFFF, platform::read_u32(0x8037_7C48), 0, 0x20);

    let model = call3(
        FN_800DF180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80B6_5CBC),
        // "g3d/penguin2.brres" starts three bytes into the symbol.
        crate::platform::rel(0x80B6_5CA5) + 3,
    );
    platform::write_u32(actor + 0x544, model);

    let body = call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(0x80B6_5CC8));
    let mut model_name = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        FN_80169D90,
        (actor + 0x548) as u32,
        model_name.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x548) as u32);

    let animation = call2(FN_8023A0B0, (actor + 0x544) as u32, platform::read_u32(crate::platform::rel(0x80B3_18CC)));
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    let mut clip_slot = crate::platform::GuestLocal::new( [animation]);
    call5(
        FN_801650D0,
        (actor + 0x588) as u32,
        body_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );

    call2(crate::platform::rel(0x80AF_FAF0), (actor + 0x5C4) as u32, (actor + 0x528) as u32);
    call1(FN_800690E0, (actor + 0x528) as u32);
}

/// Applies one attack animation to the penguin model.
///
/// `animation` selects a clip name from the pointer table at `0x80B318CC`.
/// The clip is attached to `+0x588`, blended with `rate`, and its playback
/// range is set from `blend` through `0x801680E0`.
///
/// # Original
/// - Ghidra: `FUN_80b003c0` at `0x80B003C0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b003c0_FUN_80b003c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `rate` - animation blend rate (Ghidra prints a `double`).
/// * `blend` - playback-range value (Ghidra prints a `double`).
/// * `actor` - penguin actor.
/// * `animation` - index into the attack clip-name table.
/// * `loop_flag` - forwarded to the animation binder.
///
/// # Side effects
/// Rebinds the clip, applies the blend and writes the animation state.
///
/// # Safety
/// The model/animation holders and the clip table must be valid.
///
/// # Confidence
/// high - every call argument and table index is explicit.
pub unsafe fn fn_80b003c0(rate: f64, blend: f64, actor: usize, animation: i32, loop_flag: u32) {
    let clip = platform::read_u32(crate::platform::rel(0x80B3_18CC) + animation as usize * 4);
    let clip_id = call2(FN_8023A0B0, (actor + 0x544) as u32, clip);
    let mut clip_ids = crate::platform::GuestLocal::new( [clip_id, 0, 0, 0]);
    call4(
        FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip_ids.as_mut_ptr() as u32,
        loop_flag,
    );
    call3_f64(FN_80169F80, rate, (actor + 0x548) as u32, (actor + 0x588) as u32);
    call2_f64(FN_801680E0, blend, (actor + 0x588) as u32);
}

/// Places the penguin model from the actor world position and rotation.
///
/// The position is copied from `+0xAC/+0xB0/+0xB4` and the rotation from
/// `+0x100/+0x102/+0x104`. Four rotations are then applied (roll `+0xE9C`,
/// yaw, pitch, roll) before the matrix is committed to the model holder at
/// `+0x548`.
///
/// # Original
/// - Ghidra: `FUN_80b00460` at `0x80B00460` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00460_FUN_80b00460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor with an initialised `+0x548` model.
///
/// # Side effects
/// Builds and multiplies five 3x4 matrices and updates the model transform.
///
/// # Safety
/// The model holder and the matrix scratch buffers must be valid.
///
/// # Confidence
/// high - every source field and matrix call is explicit.
pub unsafe fn fn_80b00460(actor: usize) {
    let x = read_f32(actor + 0xAC);
    let y = read_f32(actor + 0xB0);
    let z = read_f32(actor + 0xB4);
    let mut position = crate::platform::GuestLocal::new( [x, y, z]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    // observed: convert the world position + rotation into a matrix.
    call3(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        0x801C_0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        0x801C_0BD0,
        read_f32(actor + 0xE9C) as f64,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(0x801C_0540, (actor + 0x7C) as u32, scratch.as_ptr() as u32, (actor + 0x7C) as u32);

    let yaw = crate::platform::GuestLocal::new( [rotation[1], 0]);
    call2(0x8016_EDD0, (actor + 0x7C) as u32, yaw.as_ptr() as u32);

    call4_f64x3(
        0x801C_0BD0,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        read_f32(crate::platform::rel(0x80B3_196C)) as f64,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(0x801C_0540, (actor + 0x7C) as u32, scratch.as_ptr() as u32, (actor + 0x7C) as u32);

    let pitch = crate::platform::GuestLocal::new( [rotation[0], 0]);
    call2(0x8016_ECB0, (actor + 0x7C) as u32, pitch.as_ptr() as u32);

    call4_f64x3(
        0x801C_0BD0,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        read_f32(crate::platform::rel(0x80B3_196C)) as f64,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(0x801C_0540, (actor + 0x7C) as u32, scratch.as_ptr() as u32, (actor + 0x7C) as u32);

    let roll = crate::platform::GuestLocal::new( [rotation[2], 0]);
    call2(0x8016_EEF0, (actor + 0x7C) as u32, roll.as_ptr() as u32);

    call4_f64x3(
        0x801C_0BD0,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        read_f32(crate::platform::rel(0x80B3_1970)) as f64,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(0x801C_0540, (actor + 0x7C) as u32, scratch.as_ptr() as u32, (actor + 0x7C) as u32);

    call2(0x8016_A170, (actor + 0x548) as u32, (actor + 0x7C) as u32);
    call2(0x8016_A150, (actor + 0x548) as u32, (actor + 0xDC) as u32);
    call2(0x8016_A1A0, (actor + 0x548) as u32, 0);
}

/// Installs the default nine-word attack block and marks it active.
///
/// The block at `+0x414..+0x432` is copied from six engine data words and
/// three table-derived words. The direction flag at `+0x430` comes from
/// `clz(0 <= -speed)`, exactly as in the original.
///
/// # Original
/// - Ghidra: `FUN_80b005e0` at `0x80B005E0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b005e0_FUN_80b005e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor whose hitbox is being configured.
///
/// # Side effects
/// Writes `+0x414..+0x432` and no calls.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - the source constants, table index and byte extraction are explicit.
pub unsafe fn fn_80b005e0(actor: usize) {
    let facing = (read_f32(crate::platform::rel(0x80B3_18C0)) <= -read_f32(actor + 0xE8)) as u32;
    let leading = facing.leading_zeros();
    let table_index = ((leading >> 3) & 0x1FFF_FFFC) as usize;

    platform::write_u8(actor + 0x432, 1);
    platform::write_u32(actor + 0x414, platform::read_u32(0x8042_C1B0 + table_index));
    platform::write_u32(actor + 0x418, platform::read_u32(0x8042_C2D4));
    platform::write_u32(actor + 0x41C, platform::read_u32(0x8042_C2D8));
    platform::write_u32(actor + 0x420, platform::read_u32(0x8042_C2D0));
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(0x80B3_1988)));
    platform::write_u32(actor + 0x428, platform::read_u32(crate::platform::rel(0x80B3_198C)));
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(0x80B3_1990)));
    platform::write_u8(actor + 0x430, (leading >> 5) as u8);
    platform::write_u8(actor + 0x431, ((platform::read_u32(crate::platform::rel(0x80B3_1994)) >> 16) & 0xFF) as u8);
}

/// Reinstalls the hitbox through the class virtual slot `+0x15C`, then
/// refreshes the attack block.
///
/// # Original
/// - Ghidra: `FUN_80b006f0` at `0x80B006F0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b006f0_FUN_80b006f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Runs the `+0x15C` virtual method and [`fn_80b005e0`].
///
/// # Safety
/// The actor class vtable must be valid.
///
/// # Confidence
/// high - the slot and the follow-up call are explicit.
pub unsafe fn fn_80b006f0(actor: usize) {
    let vtable = platform::read_u32(actor + 0x60) as usize;
    call1(platform::read_u32(vtable + 0x15C) as usize, actor as u32);
    platform::in_frame(crate::platform::rel(0x80B0_05E0u32), || fn_80b005e0(actor));
}

/// Refreshes the attack block with a hit-type-dependent animation id.
///
/// Types `0..3` and `0x32` use `0x8009F6D0(actor+0x510)` as the attack id;
/// every other type uses `-1`. The nine-word block is then rewritten with
/// values from `0x80B319A8..0x80B319B0` and the `+0x38D` byte.
///
/// # Original
/// - Ghidra: `FUN_80b00730` at `0x80B00730` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00730_FUN_80b00730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor; `+0x10BC` gates the refresh.
///
/// # Side effects
/// Resets the model animation, may query `0x8009F6D0`, and writes
/// `+0x414..+0x432`.
///
/// # Safety
/// The actor and the animation holder at `+0x510` must be valid.
///
/// # Confidence
/// high - every branch, table read and store is explicit.
pub unsafe fn fn_80b00730(actor: usize) {
    if platform::read_u8(actor + 0x10BC) == 0 {
        call1(0x8007_F950, (actor + 0xEA8) as u32);

        let mut attack = 0xFFFF_FFFFu32;
        let kind = platform::read_u8(actor + 0x38D);
        if kind < 4 {
            attack = call1(0x8009_F6D0, (actor + 0x510) as u32);
        } else if kind == 0x32 {
            attack = call1(0x8009_F6D0, (actor + 0x510) as u32);
        }

        let facing = (read_f32(crate::platform::rel(0x80B3_18C0)) <= -read_f32(actor + 0xE8)) as u32;
        let leading = facing.leading_zeros();
        let table_index = ((leading >> 3) & 0x1FFF_FFFC) as usize;

        platform::write_u8(actor + 0x432, 1);
        platform::write_u32(actor + 0x414, platform::read_u32(0x8042_C1B0 + table_index));
        platform::write_u32(actor + 0x418, platform::read_u32(0x8042_C2D4));
        platform::write_u32(actor + 0x41C, platform::read_u32(0x8042_C2D8));
        platform::write_u32(actor + 0x420, platform::read_u32(0x8042_C2D0));
        platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(0x80B3_19A8)));
        platform::write_u32(actor + 0x428, attack);
        platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(0x80B3_19B0)));
        platform::write_u8(actor + 0x430, (leading >> 5) as u8);
        platform::write_u8(actor + 0x431, kind);
    }
}

/// Performs the actual hit response against a victim.
///
/// The victim is marked with `+0x10BC = 1`, its `+0x510` animation object is
/// asked for the hit id, and the attacker's `+0x6C` virtual method returns the
/// type byte stored at `+0x431`. Hit ids above 7 trigger
/// `0x800CE8C0(0x80429FB0)`.
///
/// # Original
/// - Ghidra: `FUN_80b00880` at `0x80B00880` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00880_FUN_80b00880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - attacker (low word of Ghidra's `undefined8` return).
/// * `other` - victim (high word).
///
/// # Side effects
/// Marks the victim, queries both animation objects, and writes the attack
/// block at the victim's `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be valid; the attacker's class vtable and the victim's
/// `+0x510` animation object must be readable.
///
/// # Confidence
/// medium - Ghidra splits the prologue-save return into two words; the
/// attacker/victim order is inferred from the only call site at `0x80B000C0`.
pub unsafe fn fn_80b00880(actor: usize, other: usize) {
    // observed 0x80B0089C/0x80B008A4/0x80B008B0: `stb r0,0x10bc(r3)` uses the entry
    // r3, the query runs on r4, and the animation object is `arg1+0x510`.
    platform::write_u8(actor + 0x10BC, 1);

    let hit_source = call1(0x8009_F630, other as u32);
    let hit_id = call2(0x8009_F710, (actor + 0x510) as u32, hit_source);
    if hit_id > 7 {
        call1(0x800C_E8C0, platform::read_u32(0x8042_9FB0));
    }

    let facing = (read_f32(crate::platform::rel(0x80B3_18C0)) <= -read_f32(actor + 0xE8)) as u32;
    let leading = facing.leading_zeros();
    // observed 0x80B008EC/0x80B008F4: the vtable read is on r26 (arg2).
    let vtable = platform::read_u32(other + 0x60) as usize;
    let kind_ptr = call1(platform::read_u32(vtable + 0x6C) as usize, other as u32) as usize;
    let kind = platform::read_u8(kind_ptr);
    let table_index = ((leading >> 5) * 4) as usize;

    // observed 0x80B00974..0x80B00998: every store in this block is on r29 = arg1.
    platform::write_u8(actor + 0x432, 1);
    platform::write_u32(actor + 0x414, platform::read_u32(0x8042_C1B0 + table_index));
    platform::write_u32(actor + 0x418, platform::read_u32(0x8042_C2D4));
    platform::write_u32(actor + 0x41C, platform::read_u32(0x8042_C2D8));
    platform::write_u32(actor + 0x420, platform::read_u32(0x8042_C2D0));
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(0x80B3_19C8)));
    platform::write_u32(actor + 0x428, hit_id);
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(0x80B3_19D0)));
    platform::write_u8(actor + 0x430, (leading >> 5) as u8);
    platform::write_u8(actor + 0x431, kind);
}

/// Spawns the ice trail effect once and stores its handle at `+0x5C0`.
///
/// # Original
/// - Ghidra: `FUN_80b009e0` at `0x80B009E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b009e0_FUN_80b009e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor with world position at `+0xAC`.
///
/// # Side effects
/// Calls `0x80064610(199, 0, position, 0, 0)` and stores the returned handle.
///
/// # Safety
/// The actor position must be readable and the effect system available.
///
/// # Confidence
/// high - the guard, effect id and handle store are explicit.
pub unsafe fn fn_80b009e0(actor: usize) {
    if platform::read_u32(actor + 0x5C0) == 0 {
        let effect = call5(0x8006_4610, 199, 0, (actor + 0xAC) as u32, 0, 0);
        if effect == 0 {
            platform::write_u32(actor + 0x5C0, 0);
        } else {
            platform::write_u32(actor + 0x5C0, platform::read_u32(effect as usize));
        }
    }
}

/// Copies animation matrix 3 from the penguin model onto the effect object.
///
/// # Original
/// - Ghidra: `FUN_80b00a50` at `0x80B00A50` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00a50_FUN_80b00a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor whose effect handle is at `+0x5C0`.
///
/// # Side effects
/// Resolves the effect handle and writes twelve words at `+0x7C..+0xA8`.
///
/// # Safety
/// The handle must resolve through `0x80162D00`.
///
/// # Confidence
/// high - the matrix index and the twelve-word copy are explicit.
pub unsafe fn fn_80b00a50(actor: usize) {
    let handle = platform::read_u32(actor + 0x5C0);
    if handle != 0 {
        let effect = call1(0x8016_2D00, handle) as usize;
        if effect != 0 {
            let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
            call3(
                0x8016_8180,
                (actor + 0x548) as u32,
                3,
                matrix.as_mut_ptr() as u32,
            );
            for (index, word) in matrix.iter().enumerate() {
                platform::write_u32(effect + 0x7C + index * 4, *word);
            }
        }
    }
}

/// Releases the ice effect handle and restores the effect facing.
///
/// # Original
/// - Ghidra: `FUN_80b00b10` at `0x80B00B10` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00b10_FUN_80b00b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor with an effect handle at `+0x5C0`.
///
/// # Side effects
/// Calls `0x8073A5C0(effect, facing)` when the handle resolves, then clears
/// `+0x5C0`.
///
/// # Safety
/// The handle must resolve through `0x80162D00`.
///
/// # Confidence
/// high - the resolve, direction test and store are explicit.
pub unsafe fn fn_80b00b10(actor: usize) {
    let handle = platform::read_u32(actor + 0x5C0);
    if handle != 0 {
        let effect = call1(0x8016_2D00, handle);
        if effect != 0 {
            let facing = (read_f32(crate::platform::rel(0x80B3_18C0)) <= read_f32(actor + 0xE8)) as u32;
            call2(crate::platform::rel(0x8073_A5C0), effect, facing.leading_zeros() >> 5);
        }
        platform::write_u32(actor + 0x5C0, 0);
    }
}

/// Retires the effect object referenced by `+0x5C0`.
///
/// # Original
/// - Ghidra: `FUN_80b00b90` at `0x80B00B90` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00b90_FUN_80b00b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor with an effect handle at `+0x5C0`.
///
/// # Side effects
/// Calls `0x80162510` on the resolved object and clears the handle.
///
/// # Safety
/// The handle must resolve through `0x80162D00`.
///
/// # Confidence
/// medium - Ghidra prints the retire call without arguments; the resolved
/// object is the only live receiver, so it is passed explicitly here.
pub unsafe fn fn_80b00b90(actor: usize) {
    let handle = platform::read_u32(actor + 0x5C0);
    if handle != 0 {
        let effect = call1(0x8016_2D00, handle);
        if effect != 0 {
            call1(0x8016_2510, effect);
        }
        platform::write_u32(actor + 0x5C0, 0);
    }
}

/// Probes the ground ahead of the penguin in its current facing direction.
///
/// The probe position is `x + table[+0x348] * 0x80B319D8`, `y - 0x80B3196C`.
/// Results `0`, `2`, `0x20` and `0x2000` count as clear ground.
///
/// # Original
/// - Ghidra: `FUN_80b00be0` at `0x80B00BE0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00be0_FUN_80b00be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Returns
/// `1` when the probe result is a clear-ground code, `0` otherwise.
///
/// # Safety
/// The ground query `0x80070BA0` and the actor must be valid.
///
/// # Confidence
/// high - the probe arithmetic and the four accepted codes are explicit.
pub unsafe fn fn_80b00be0(actor: usize) -> u32 {
    let direction = platform::read_u8(actor + 0x348) as usize;
    let probe = call3_f64_f64(
        0x8007_0BA0,
        (read_f32(actor + 0xAC) + read_f32(crate::platform::rel(0x80B3_19D8)) * read_f32(crate::platform::rel(0x80B3_18F8) + direction * 4)) as f64,
        (read_f32(actor + 0xB0) - read_f32(crate::platform::rel(0x80B3_196C))) as f64,
        platform::read_u8(actor + 0x38F) as u32,
    );
    if probe == 0 || probe == 2 || probe == 0x20 || probe == 0x2000 {
        1
    } else {
        0
    }
}

/// Aligns the actor pitch with the ground/heading, or clears it.
///
/// # Original
/// - Ghidra: `FUN_80b00d70` at `0x80B00D70` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00d70_FUN_80b00d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor; `+0x1EC` is its physics object.
/// * `align` - non-zero requests the heading-derived pitch.
///
/// # Side effects
/// Writes the pitch at `+0x100` through `0x8015F4F0`.
///
/// # Safety
/// The physics object and the angle helper must be valid.
///
/// # Confidence
/// high - the guard and the arithmetic shift are explicit.
pub unsafe fn fn_80b00d70(actor: usize, align: i32) {
    let value = if align == 0 {
        0
    } else {
        let heading = call2(0x8007_08C0, (actor + 0x1EC) as u32, platform::read_u8(actor + 0x348) as u32) as i16;
        (-(heading as i32)) >> 1
    };
    call3(0x8015_F4F0, (actor + 0x100) as u32, value as u32, 0x100);
}

/// Walks the linked list at `+0xEBC` and reports whether any live node has
/// both the player flag bits at `+0x10D4`.
///
/// # Original
/// - Ghidra: `FUN_80b00dd0` at `0x80B00DD0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00dd0_FUN_80b00dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor whose list head is at `+0xEBC`.
///
/// # Returns
/// `1` on a match, `0` when the list ends.
///
/// # Safety
/// Every list node and its `+4` actor must be readable.
///
/// # Confidence
/// high - both flag pairs and the `0x80075230` iterator are explicit.
pub unsafe fn fn_80b00dd0(actor: usize) -> u32 {
    let mut node = platform::read_u32(actor + 0xEBC) as usize;
    loop {
        if node == 0 {
            return 0;
        }
        let other = platform::read_u32(node + 4) as usize;
        if other != 0 && platform::read_u8(other + 0x38C) == 1 {
            let flags = platform::read_u32(other + 0x10D4);
            if (flags & 0x20 != 0 || flags & 0x80000 != 0)
                && (flags & 0x40 != 0 || flags & 0x100000 != 0)
            {
                return 1;
            }
        }
        node = call2(0x8007_5230, node as u32, (actor + 0xEA8) as u32) as usize;
    }
}

/// Walks the linked list at `+0xEB8` and reports whether any node has a live
/// player actor.
///
/// # Original
/// - Ghidra: `FUN_80b00e60` at `0x80B00E60` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00e60_FUN_80b00e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor whose list head is at `+0xEB8`.
///
/// # Returns
/// `1` when a live player is found, `0` otherwise.
///
/// # Safety
/// Every list node and its `+4` actor must be readable.
///
/// # Confidence
/// high - the node links and the mode byte are explicit.
pub unsafe fn fn_80b00e60(actor: usize) -> u32 {
    let mut node = platform::read_u32(actor + 0xEB8) as usize;
    loop {
        if node == 0 {
            return 0;
        }
        let other = platform::read_u32(node + 4);
        if other != 0 && platform::read_u8(other as usize + 0x38C) == 1 {
            return 1;
        }
        node = platform::read_u32(node + 0x70) as usize;
    }
}

/// Reinstalls the attack block when either nearby list holds a live player.
///
/// # Original
/// - Ghidra: `FUN_80b00ea0` at `0x80B00EA0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00ea0_FUN_80b00ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// May call [`fn_80b00730`].
///
/// # Safety
/// Both list walks must be valid.
///
/// # Confidence
/// high - the short-circuit order of the two list checks is explicit.
pub unsafe fn fn_80b00ea0(actor: usize) {
    let mut found = fn_80b00e60(actor);
    if found == 0 {
        found = platform::in_frame(crate::platform::rel(0x80B0_0DD0u32), || fn_80b00dd0(actor));
    }
    if found != 0 {
        platform::in_frame(crate::platform::rel(0x80B0_0730u32), || fn_80b00730(actor));
    }
}

/// Writes the actor position plus the `+0xB0` offset into a three-float
/// output vector.
///
/// # Original
/// - Ghidra: `FUN_80b00ef0` at `0x80B00EF0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00ef0_FUN_80b00ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `out` - pointer to three writable floats.
/// * `actor` - source actor.
///
/// # Side effects
/// Writes `out[0..3]`; `out[1]` is raised by `0x80B319E0`.
///
/// # Safety
/// `out` must cover three floats; `actor` must be readable.
///
/// # Confidence
/// high - all three stores and the one constant are explicit.
pub unsafe fn fn_80b00ef0(out: usize, actor: usize) {
    let x = platform::read_u32(actor + 0xAC);
    let y = read_f32(actor + 0xB0) + read_f32(crate::platform::rel(0x80B3_19E0));
    let z = platform::read_u32(actor + 0xB4);
    platform::write_u32(out, x);
    platform::write_u32(out + 8, z);
    write_f32(out + 4, y);
}

/// Installs the three frame callbacks used by the penguin's active state.
///
/// The controller block at `+0xEA8` receives a range derived from
/// `0x80B319E4 * 0x80B781E0 - 0x80B318B8`; the callbacks are
/// [`fn_80b001d0`], [`fn_80b00180`] and [`fn_80b00280`].
///
/// # Original
/// - Ghidra: `FUN_80b00f20` at `0x80B00F20` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00f20_FUN_80b00f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Registers the frame callbacks, writes `+0xF86` and `+0xF78`.
///
/// # Safety
/// The controller block at `+0xEA8` must be writable.
///
/// # Confidence
/// high - the four doubles, the callback addresses and the two trailing
/// stores are explicit.
pub unsafe fn fn_80b00f20(actor: usize) {
    let range = (read_f32(crate::platform::rel(0x80B3_19E4)) * read_f32(crate::platform::rel(0x80B7_81E0)) - read_f32(crate::platform::rel(0x80B3_18B8))) as f64;
    call12_f64x4(
        0x8007_FA40,
        -range,
        (read_f32(crate::platform::rel(0x80B7_81E4)) - read_f32(crate::platform::rel(0x80B3_18B8))) as f64,
        range,
        read_f32(crate::platform::rel(0x80B3_18C0)) as f64,
        (actor + 0xEA8) as u32,
        actor as u32,
        crate::platform::rel(0x80B0_01D0),
        crate::platform::rel(0x80B0_0180),
        crate::platform::rel(0x80B0_0280),
        1,
        0,
        0,
    );
    platform::write_u8(actor + 0xF86, platform::read_u8(actor + 0x38F));
    platform::write_u32(actor + 0xF78, 0x401);
}

/// Emits the ice/water trail effects from the current speed.
///
/// A second effect (`0x26F`) is always emitted unless `+0x10BB` is set. A
/// speed-dependent splash (`0x26E`) is emitted for speeds above zero, with the
/// count `|speed| * 0x80B319E8` clamped to `0x19`.
///
/// # Original
/// - Ghidra: `FUN_80b00fc0` at `0x80B00FC0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00fc0_FUN_80b00fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor with a world position at `+0xAC`.
///
/// # Side effects
/// Emits two effect/sound requests through `0x80198C30`/`0x801995A0`.
///
/// # Safety
/// The actor and the effect manager at `0x80429D60` must be valid.
///
/// # Confidence
/// high - the speed test, clamp and both effect ids are explicit.
pub unsafe fn fn_80b00fc0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    fn_80b00ef0(position.as_mut_ptr() as usize, actor);

    if platform::read_u8(actor + 0x10BB) == 0 {
        let mut copy = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(0x8006_A4B0, copy.as_mut_ptr() as u32, position.as_ptr() as u32);
        call4(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x26F,
            copy.as_mut_ptr() as u32,
            0,
        );
    }

    let mut speed = read_f32(actor + 0xE8);
    if speed < read_f32(crate::platform::rel(0x80B3_18C0)) {
        speed = -speed;
    }
    let mut count = (speed * read_f32(crate::platform::rel(0x80B3_19E8))) as i32;
    if count > 0 {
        if count > 0x19 {
            count = 0x19;
        }
        let mut copy = crate::platform::GuestLocal::new( [0u8; 16]);
        let owner = platform::read_u32(actor);
        call2(0x8006_A4B0, copy.as_mut_ptr() as u32, position.as_ptr() as u32);
        call6(
            0x8019_95A0,
            platform::read_u32(0x8042_9D60),
            0x26E,
            owner,
            copy.as_mut_ptr() as u32,
            (count as i16) as u32,
            0,
        );
    }
}

/// Applies the facing-dependent pitch (or zeroes pitch while diving).
///
/// # Original
/// - Ghidra: `FUN_80b010b0` at `0x80B010B0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b010b0_FUN_80b010b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Writes `+0xE8` or the `u16` pitch at `+0x102`.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - the two branches and both stores are explicit.
pub unsafe fn fn_80b010b0(actor: usize) {
    if platform::read_u8(actor + 0x10B8) != 0 {
        platform::write_u32(actor + 0xE8, platform::read_u32(crate::platform::rel(0x80B3_18C0)));
        return;
    }
    let direction = platform::read_u8(actor + 0x348) as usize;
    platform::write_u16(actor + 0x102, platform::read_u16(crate::platform::rel(0x80B3_18F0) + direction * 2));
}

/// Enables the actor renderer and switches to the next state.
///
/// # Original
/// - Ghidra: `FUN_80b01290` at `0x80B01290` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b01290_FUN_80b01290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor.
///
/// # Side effects
/// Calls `0x8008C330` on the render block and the state vtable `+0xD4` with
/// descriptor `0x80B78280`.
///
/// # Safety
/// The render block and the class vtable must be valid.
///
/// # Confidence
/// high - both calls and the state descriptor are explicit.
pub unsafe fn fn_80b01290(actor: usize) {
    call1(0x8008_C330, (actor + 0x148) as u32);
    let vtable = platform::read_u32(actor + 0x60) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        actor as u32,
        crate::platform::rel(0x80B7_8280),
    );
}

/// State initialiser for the penguin actor: model, physics, callbacks and the
/// first state choice.
///
/// The low two bits of the actor's spawn word at `+0x4` choose the initial
/// facing (`1` = left, `2` = right, other = ground probe). Bit 28 marks an
/// alternate spawn path that goes straight to the attack state. The routine
/// also resets the physics block, installs the frame callbacks from
/// [`fn_80b00f20`] and places the model with [`fn_80b00460`].
///
/// # Original
/// - Ghidra: `FUN_80b01350` at `0x80B01350` (676 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b01350_FUN_80b01350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor being initialised.
///
/// # Returns
/// `2` when the spawn counter saturates, otherwise `1`.
///
/// # Side effects
/// Initialises the model (+0x5C4), physics fields, renderer, frame callbacks
/// and model transform; may issue a state switch.
///
/// # Safety
/// The actor, its model holder, the scene reference object at `0x80429E00`
/// and the event manager at `0x80429F10` must be valid.
///
/// # Confidence
/// medium - the flow is explicit, but the state descriptor addresses and the
/// meaning of the spawn bits are inferred from this function alone.
pub unsafe fn fn_80b01350(actor: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80B0_02D0u32), || fn_80b002d0(actor));

    let zero = platform::read_u32(crate::platform::rel(0x80B3_18C0));
    let one = platform::read_u32(crate::platform::rel(0x80B3_18B8));
    let half = platform::read_u32(crate::platform::rel(0x80B3_196C));
    platform::write_u32(actor + 0xDC, one);
    platform::write_u32(actor + 0xE0, one);
    platform::write_u32(actor + 0xE4, one);
    platform::write_u32(actor + 0x320, zero);
    platform::write_u32(actor + 0x324, half);
    platform::write_u32(actor + 0x318, platform::read_u32(crate::platform::rel(0x80B3_19F0)));
    platform::write_u32(actor + 0x31C, platform::read_u32(crate::platform::rel(0x80B3_19F4)));
    platform::write_u32(actor + 0xD0, zero);
    platform::write_u32(actor + 0xD4, half);
    platform::write_u32(actor + 0xD8, zero);

    call5(
        0x8006_D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(0x80B3_1950),
        0,
        crate::platform::rel(0x80B3_195C),
    );
    call3(0x8008_C3E0, (actor + 0x148) as u32, actor as u32, crate::platform::rel(0x80B3_192C));
    platform::write_u32(actor + 0x5C0, 0);

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    fn_80b00ef0(position.as_mut_ptr() as usize, actor);
    call2(crate::platform::rel(0x80AF_FBF0), (actor + 0x5C4) as u32, position.as_ptr() as u32);
    platform::in_frame(crate::platform::rel(0x80B0_0F20u32), || fn_80b00f20(actor));

    let spawn = platform::read_u32(actor + 4);
    let alternate = (spawn >> 0x1C) & 1;
    let facing = spawn & 3;
    platform::write_u8(actor + 0x10B6, alternate.wrapping_neg().wrapping_shr(31) as u8);

    let reference = platform::read_u32(0x8042_9E00) as usize;
    if alternate == 0 {
        if facing == 1 {
            platform::write_u8(actor + 0x348, 0);
            if read_f32(actor + 0xAC) - read_f32(crate::platform::rel(0x80B3_19DC))
                < read_f32(reference + 0x38) + read_f32(reference + 0x40)
            {
                platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                    read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                    read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                    actor,
                    0,
                    0,
                ));
                platform::in_frame(crate::platform::rel(0x80B0_1290u32), || fn_80b01290(actor));
            } else {
                let vtable = platform::read_u32(actor + 0x60) as usize;
                call2(
                    platform::read_u32(vtable + 0xD4) as usize,
                    actor as u32,
                    crate::platform::rel(0x80B7_8200),
                );
            }
        } else if facing == 2 {
            platform::write_u8(actor + 0x348, 1);
            if read_f32(reference + 0x38)
                < read_f32(crate::platform::rel(0x80B3_19DC)) + read_f32(actor + 0xAC)
            {
                platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                    read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                    read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                    actor,
                    0,
                    0,
                ));
                platform::in_frame(crate::platform::rel(0x80B0_1290u32), || fn_80b01290(actor));
            } else {
                let vtable = platform::read_u32(actor + 0x60) as usize;
                call2(
                    platform::read_u32(vtable + 0xD4) as usize,
                    actor as u32,
                    crate::platform::rel(0x80B7_8200),
                );
            }
        } else {
            let direction = call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
            platform::write_u8(actor + 0x348, direction);
            platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                actor,
                0,
                0,
            ));
            platform::in_frame(crate::platform::rel(0x80B0_1290u32), || fn_80b01290(actor));
        }
    } else {
        if facing == 1 {
            platform::write_u8(actor + 0x348, 0);
        } else {
            platform::write_u8(actor + 0x348, 1);
        }
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_8240),
        );
    }

    platform::in_frame(crate::platform::rel(0x80B0_0460u32), || fn_80b00460(actor));
    platform::in_frame(crate::platform::rel(0x80B0_0A50u32), || fn_80b00a50(actor));

    if alternate != 0 {
        let events = platform::read_u32(0x8042_9F10) as usize;
        let counter = platform::read_u8(events + 0x170);
        if counter > 7 {
            platform::write_u8(events + 0x170, counter.wrapping_add(1));
            return 2;
        }
        platform::write_u8(events + 0x170, counter.wrapping_add(1));
    }
    1
}

// ---------------------------------------------------------------------------
// 12a. Penguin actor: probe, effect, collision and per-state handlers.
// ---------------------------------------------------------------------------

/// Walks up to four ground probes ahead of the penguin.
///
/// Each probe uses `x + direction_step * n` and a `y` offset of
/// `0x80B3196C`; hit code `0x20` means "step up", so `y` is raised by
/// `0x80B319DC` and the same column is probed again. Codes `0`, `2` and
/// `0x2000` count as valid ground. Any other code reports an obstacle.
///
/// The export carries paired-single noise around this body (`ldexpf` calls and
/// a fake `GQR0` argument). The instruction stream is a plain single-precision
/// loop; the noise is omitted. This is the helper that
/// [`fn_80b02040`] calls on the turn branch.
///
/// # Original
/// - Ghidra: `FUN_80b00c70` at `0x80B00C70` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b00c70_FUN_80b00c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor; `+0xAC`/`+0xB0` is its world position and
///   `+0x348` the facing index into `0x80B318F8`.
///
/// # Returns
/// `1` when an obstacle code appears within four probes, `0` otherwise.
///
/// # Side effects
/// Four or fewer ground queries through `0x80070BA0`; no writes.
///
/// # Safety
/// The actor must be readable and the ground query available.
///
/// # Confidence
/// medium - the loop is exact; the paired-single noise only hides the ABI of
/// the `0x80070BA0` query, which is called with the same adapter as
/// [`fn_80b00be0`].
pub unsafe fn fn_80b00c70(actor: usize) -> u32 {
    let mut x = read_f32(actor + 0xAC);
    let mut y = read_f32(actor + 0xB0) + read_f32(crate::platform::rel(0x80B3_196C));
    let step_x = read_f32(crate::platform::rel(0x80B3_18F8) + platform::read_u8(actor + 0x348) as usize * 4);
    let step_y = read_f32(crate::platform::rel(0x80B3_19DC));
    let mut probes = 0u32;

    loop {
        let probe = call3_f64_f64(
            0x8007_0BA0,
            x as f64,
            y as f64,
            platform::read_u8(actor + 0x38F) as u32,
        );
        if probe == 0x20 {
            y += step_y;
        } else if probe != 0 && probe != 2 && probe != 0x2000 {
            return 1;
        }

        probes += 1;
        x += step_x;
        if probes > 3 {
            return 0;
        }
    }
}

/// Copies the penguin's animation matrix 0 through `0x8016F130` and hands the
/// result to the sweat-effect emitter at `+0xF8C`.
///
/// The string argument is `Wm_en_sweat` (`0x80B65CD0`), so the virtual `+0xA0`
/// slot creates one sweat effect anchored to the copied matrix.
///
/// # Original
/// - Ghidra: `FUN_80b012e0` at `0x80B012E0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b012e0_FUN_80b012e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor with a model at `+0x548` and an effect owner at
///   `+0xF8C`.
///
/// # Side effects
/// Reads one animation matrix, converts it and emits an effect through the
/// `+0xF8C` vtable.
///
/// # Safety
/// The model, the 52-byte matrix scratch and the effect owner must be valid.
///
/// # Confidence
/// high - the two helpers, the string and the six-argument virtual call are
/// explicit.
pub unsafe fn fn_80b012e0(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    let mut prepared = crate::platform::GuestLocal::new( [0u8; 16]);
    call3(
        0x8016_8180,
        (actor + 0x548) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        0x8016_F130,
        matrix.as_mut_ptr() as u32,
        prepared.as_mut_ptr() as u32,
    );

    let vtable = platform::read_u32(actor + 0xF8C) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (actor + 0xF8C) as u32,
        // "Wm_en_sweat"
        crate::platform::rel(0x80B6_5CD0),
        0,
        prepared.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Handles a contact/collision record for the penguin.
///
/// The penguin enters the reaction only while its controller is in state
/// `0x80B782C0`, `0x80B78300` or `0x80B78280`. The third state also inspects
/// the colliding actor: when that actor has kind word `+0x8 == 0xC6` and is
/// currently in `0x80B782C0` or `0x80B78300`, it is handed to
/// [`fn_80b006f0`] and the penguin does nothing else.
///
/// The reaction itself depends on `+0x10B8` (dive commit) and on the other
/// object's `+0x5C` value versus zero: the penguin turns around, zeroes its
/// forward speed and sets the dive commit. `0x80095C10` is called when no
/// early return happened.
///
/// # Original
/// - Ghidra: `FUN_80b017a0` at `0x80B017A0` (636 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b017a0_FUN_80b017a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - penguin actor (`+0x394` controller, `+0x10B8`, `+0x348`).
/// * `other` - the other collision participant; only `+0x5C` is read.
/// * `record` - collision record; `record+4` is the colliding actor.
///
/// # Side effects
/// May call [`fn_80b006f0`], [`fn_80b003c0`] and `0x80095C10`; writes the
/// facing byte, the forward speed and the dive/turn flags.
///
/// # Safety
/// Both actors, the record and the controller/state vtables must be valid.
///
/// # Confidence
/// high - the instruction stream resolves the two prologue-lost pointers:
/// `r3` is the penguin and `r4` is the other participant.
pub unsafe fn fn_80b017a0(actor: usize, other: usize, record: usize) {
    let in_first = state_has_name(controller_state(actor + 0x394), crate::platform::rel(0x80B7_82C0)) != 0;
    let in_second = if in_first {
        false
    } else {
        state_has_name(controller_state(actor + 0x394), crate::platform::rel(0x80B7_8300)) != 0
    };
    let in_third = if in_first || in_second {
        false
    } else {
        state_has_name(controller_state(actor + 0x394), crate::platform::rel(0x80B7_8280)) != 0
    };

    // observed: LAB_80b01840 - reaction states only turn the penguin around.
    if in_first || in_second {
        if platform::read_u8(actor + 0x10B8) == 0
            && ((platform::read_u8(actor + 0x348) == 1
                && read_f32(crate::platform::rel(0x80B3_18C0)) < read_f32(other + 0x5C))
                || (platform::read_u8(actor + 0x348) == 0
                    && read_f32(other + 0x5C) < read_f32(crate::platform::rel(0x80B3_18C0))))
        {
            let facing = platform::read_u8(actor + 0x348) ^ 1;
            platform::write_u8(actor + 0x10B8, 1);
            write_f32(actor + 0xE8, read_f32(crate::platform::rel(0x80B3_18C0)));
            platform::write_u8(actor + 0x348, facing);
            // observed 0x80B01898: `b 0x80B01A04`, past the shared call.
            return;
        }
    } else if in_third {
        // observed: the third state inspects the colliding actor first.
        let target = platform::read_u32(record + 4) as usize;
        if platform::read_u16(target + 8) == 0xC6 {
            let target_first =
                state_has_name(controller_state(target + 0x394), crate::platform::rel(0x80B7_82C0)) != 0;
            let target_second = if target_first {
                false
            } else {
                state_has_name(controller_state(target + 0x394), crate::platform::rel(0x80B7_8300)) != 0
            };
            // observed: only `beq` (compare == 0) reaches LAB_80b01960, so the
            // hitbox refresh runs only when one of the two names matches.
            if target_first || target_second {
                platform::in_frame(crate::platform::rel(0x80B0_06F0u32), || fn_80b006f0(target));
                return;
            }
        }

        // observed: LAB_80b01960 - the third state's own reaction.
        if platform::read_u8(actor + 0x10B8) != 0 {
            write_f32(actor + 0xE8, read_f32(crate::platform::rel(0x80B3_18C0)));
            return;
        }
        if (platform::read_u8(actor + 0x348) == 1
            && read_f32(crate::platform::rel(0x80B3_18C0)) < read_f32(other + 0x5C))
            || (platform::read_u8(actor + 0x348) == 0
                && read_f32(other + 0x5C) < read_f32(crate::platform::rel(0x80B3_18C0)))
        {
            if platform::read_u8(actor + 0x10B7) == 0 {
                platform::in_frame(crate::platform::rel(0x80B0_03C0u32), || fn_80b003c0(
                    read_f32(crate::platform::rel(0x80B3_1928)) as f64,
                    read_f32(crate::platform::rel(0x80B3_1924)) as f64,
                    actor,
                    6,
                    1,
                ));
                platform::write_u8(actor + 0x10BA, 1);
            }
            let facing = platform::read_u8(actor + 0x348) ^ 1;
            platform::write_u8(actor + 0x348, facing);
            write_f32(actor + 0xE8, read_f32(crate::platform::rel(0x80B3_18C0)));
            platform::write_u8(actor + 0x10B8, 1);
            return;
        }
    }

    // observed: shared tail for every non-returning path.
    call3(0x8009_5C10, actor as u32, other as u32, record as u32);
}

/// Six-state `+0x8E3` timer machine with trajectory drift.
///
/// # Original
/// - Ghidra: `FUN_80affc90` at `0x80AFFC90` (788 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80affc90_FUN_80affc90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x8E3` is the phase byte, `+0x8E0` the phase timer,
///   `+0x8CC..+0x8DC` the drift block.
/// - `pos`: the current position, copied verbatim into `+0x8C0..+0x8C8`.
///
/// # Side effects
/// Seeds the trajectory from the `(ext)` block `0x80B781C8..0x80B781EC` in
/// phase 1, clips the `+0x74` animation word and re-raises the `0x26A`/effects
/// in phases 2/4/5, then commits `+0x74` and the `+0x48` slot.
///
/// # Safety
/// The actor, the `+0x48` holder vtable and the `+0x74` animation holder must
/// be live; `pos` must hold three readable floats.
///
/// # Confidence
/// medium - the control flow, the masks and every offset are literal, but the
/// seven trajectory floats live in `main.dol` and are cited by address only.
pub unsafe fn fn_80affc90(this: usize, pos: *const f32) {
    let position = pos as usize;
    write_f32(this + 0x8C0, read_f32(position));
    write_f32(this + 0x8C4, read_f32(position + 4));
    write_f32(this + 0x8C8, read_f32(position + 8));

    let phase = platform::read_u8(this + 0x8E3);
    if phase == 1 {
        if platform::read_u16(this + 0x8E0) == 0x186 {
            call3(W129_FN_80167B60, (this + 0x48) as u32, 0, 0);
            call3_f64(
                W129_FN_80169F80,
                read_f32(crate::platform::rel(W129_DAT_80B318B8)) as f64,
                (this + 4) as u32,
                (this + 0x48) as u32,
            );
            call2(W129_FN_800B8250, (this + 0x74) as u32, 0);
            call2(W129_FN_800B8250, (this + 0x74) as u32, 1);
            write_f32(this + 0x8CC, read_f32(crate::platform::rel(W129_DAT_EXT_80B781C8)));
            write_f32(this + 0x8D0, read_f32(crate::platform::rel(W129_DAT_EXT_80B781CC)));
            write_f32(this + 0x8D4, read_f32(crate::platform::rel(W129_DAT_EXT_80B781D0)));
            write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
            write_f32(this + 0x8DC, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
            platform::write_u8(this + 0x8E2, 1);
            let mut local = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(W129_FN_8006A4B0, local.as_mut_ptr() as u32, position as u32);
            call4(
                W129_FN_80198C30,
                platform::read_u32(W129_PTR_80429D60),
                0x26A,
                local.as_ptr() as u32,
                0,
            );
        }
        let next = platform::read_u16(this + 0x8E0).wrapping_sub(1);
        platform::write_u16(this + 0x8E0, next);
        if next == 0 {
            platform::write_u16(this + 0x8E0, 0x5A);
            platform::write_u8(this + 0x8E3, 2);
        }
    } else if phase == 2 {
        let timer = platform::read_u16(this + 0x8E0);
        let next = timer.wrapping_sub(1);
        platform::write_u16(this + 0x8E0, next);
        if timer == 1 {
            // 0x80AFFDD8: release the `+0x74` bit 1 and rewind the clip.
            let word = platform::read_u32(this + 0x74) & 0xFFFF_FFFD;
            platform::write_u32(this + 0x74, word);
            call2(W129_FN_800B8250, (this + 0x74) as u32, 3);
            call1(W129_FN_800B82D0, (this + 0x74) as u32);
            write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
            platform::write_u16(this + 0x8E0, 0x14);
            platform::write_u8(this + 0x8E2, 0);
            platform::write_u8(this + 0x8E3, 3);
            call1(crate::platform::rel(W129_FN_80AFFA50), position as u32);
        } else if next & 1 != 0 {
            write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
        } else if next & 2 != 0 {
            write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C4)));
        } else {
            write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C8)));
        }
    } else if phase == 3 {
        let next = platform::read_u16(this + 0x8E0).wrapping_sub(1);
        platform::write_u16(this + 0x8E0, next);
        if next == 0 {
            platform::write_u8(this + 0x8E3, 0);
        }
    } else if phase == 4 {
        let word = platform::read_u32(this + 0x74) & 0xFFFF_FFFD;
        platform::write_u32(this + 0x74, word);
        call2(W129_FN_800B8250, (this + 0x74) as u32, 2);
        call1(W129_FN_800B82D0, (this + 0x74) as u32);
        write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
        platform::write_u8(this + 0x8E2, 0);
        platform::write_u8(this + 0x8E3, 0);
        call1(crate::platform::rel(W129_FN_80AFFA50), position as u32);
    } else if phase == 5 {
        if platform::read_u16(this + 0x8E0) == 0x64 {
            let word = platform::read_u32(this + 0x74) & 0xFFFF_FFFD;
            platform::write_u32(this + 0x74, word);
            call2(W129_FN_800B8250, (this + 0x74) as u32, 4);
            write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
            write_f32(this + 0x8DC, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
            call1(crate::platform::rel(W129_FN_80AFFAA0), position as u32);
        }
        // 0x80AFFEEC: the drift is applied on every phase-5 frame.
        write_f32(
            this + 0x8CC,
            read_f32(this + 0x8CC) - read_f32(crate::platform::rel(W129_DAT_EXT_80B781D4)),
        );
        write_f32(
            this + 0x8D0,
            read_f32(this + 0x8D0) - read_f32(crate::platform::rel(W129_DAT_EXT_80B781D8)),
        );
        let z = read_f32(this + 0x8D4) - read_f32(crate::platform::rel(W129_DAT_EXT_80B781DC));
        write_f32(
            this + 0x8DC,
            read_f32(this + 0x8DC) + read_f32(crate::platform::rel(W129_DAT_EXT_80B781EC)),
        );
        write_f32(this + 0x8D4, z);
        let next = platform::read_u16(this + 0x8E0).wrapping_sub(1);
        platform::write_u16(this + 0x8E0, next);
        if next == 0 {
            write_f32(this + 0x8D8, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
            write_f32(this + 0x8DC, read_f32(crate::platform::rel(W129_DAT_80B318C0)));
            platform::write_u8(this + 0x8E2, 0);
            platform::write_u8(this + 0x8E3, 0);
        }
    }

    // 0x80AFFF5C: common tail.
    if platform::read_u8(this + 0x8E2) != 0 {
        let vtable = platform::read_u32(this + 0x48) as usize;
        let _ = call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x48) as u32);
    }
    call1(W129_FN_800B8110, (this + 0x74) as u32);
}

/// Binds the `g3d/ice.brres` model and the `ice_C1` node plus its `AnmTexSrt`
/// handle.
///
/// # Original
/// - Ghidra: `FUN_80affaf0` at `0x80AFFAF0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80affaf0_FUN_80affaf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the model block; `+0x00` receives the model, `+0x04` the model
///   record, `+0x44` the texture animation, `+0x48` the child group.
/// - `owner`: forwarded to both binder calls, never dereferenced here.
///
/// # Side effects
/// Loads the model, resolves `ice_C1`, binds and finishes the model record,
/// then builds and commits the `AnmTexSrt` child group.
///
/// # Safety
/// The archive manager at `0x8042A038` and the holder behind `owner` must be
/// live.
///
/// # Confidence
/// high - the loader's `(archive, name, path)` order, both string arguments and
/// all seven calls are literal. The two `attack_*` strings of the same block
/// are deliberately not emitted: this body never references them.
pub unsafe fn fn_80affaf0(this: usize, owner: usize) {
    let model = call3(
        W132_FN_800DF180,
        platform::read_u32(W132_PTR_8042A038) + 4,
        crate::platform::rel(W133_STR_ICE),
        crate::platform::rel(W133_STR_G3D_ICE),
    );
    platform::write_u32(this, model);

    let node = call2(W132_FN_80239E30, this as u32, crate::platform::rel(W133_STR_ICE_C1));
    let mut node_slot = crate::platform::GuestLocal::new( [node]);
    call6(
        W132_FN_80169D90,
        (this + 4) as u32,
        node_slot.as_mut_ptr() as u32,
        owner as u32,
        0x24,
        1,
        0,
    );
    call1(W132_FN_80064BF0, (this + 4) as u32);

    let srt = call2(W133_FN_8023A270, this as u32, crate::platform::rel(W133_STR_ICE_C1));
    platform::write_u32(this + 0x44, srt);

    let mut srt_slot = crate::platform::GuestLocal::new( [srt]);
    let mut node_copy = crate::platform::GuestLocal::new( [node]);
    call6(
        W133_FN_80167420,
        (this + 0x48) as u32,
        node_copy.as_mut_ptr() as u32,
        srt_slot.as_mut_ptr() as u32,
        owner as u32,
        0,
        1,
    );

    let mut srt_copy = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x44)]);
    call5(
        W133_FN_80167800,
        (this + 0x48) as u32,
        (this + 4) as u32,
        srt_copy.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Emits effect `0x26C` at a position copied from the argument.
///
/// # Original
/// - Ghidra: `FUN_80affa50` at `0x80AFFA50` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80affa50_FUN_80affa50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `position`: `Vec3` to copy into the effect argument buffer.
///
/// # Side effects
/// Copies the vector and calls `0x80198C30([0x80429D60], 0x26C, &copy, 0)`.
///
/// # Safety
/// `position` must be a readable `Vec3` and the effect system live.
///
/// # Confidence
/// high - the copy, the id and the four argument registers are literal.
pub unsafe fn fn_80affa50(position: usize) {
    let mut copy = crate::platform::GuestLocal::new( [0u32; 3]);
    let _ = call2(
        W136_FN_8006A4B0,
        copy.as_mut_ptr() as u32,
        position as u32,
    );
    let _ = call4(
        W136_FN_80198C30,
        platform::read_u32(W136_PTR_80429D60),
        0x26C,
        copy.as_ptr() as u32,
        0,
    );
}

/// Emits effect `0x26B` at a position copied from the argument.
///
/// # Original
/// - Ghidra: `FUN_80affaa0` at `0x80AFFAA0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80affaa0_FUN_80affaa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `position`: `Vec3` to copy into the effect argument buffer.
///
/// # Side effects
/// Copies the vector and calls `0x80198C30([0x80429D60], 0x26B, &copy, 0)`.
///
/// # Safety
/// `position` must be a readable `Vec3` and the effect system live.
///
/// # Confidence
/// high - the body differs from [`fn_80affa50`] only in the effect id.
pub unsafe fn fn_80affaa0(position: usize) {
    let mut copy = crate::platform::GuestLocal::new( [0u32; 3]);
    let _ = call2(
        W136_FN_8006A4B0,
        copy.as_mut_ptr() as u32,
        position as u32,
    );
    let _ = call4(
        W136_FN_80198C30,
        platform::read_u32(W136_PTR_80429D60),
        0x26B,
        copy.as_ptr() as u32,
        0,
    );
}

/// Seeds the `+0x8C0` matrix pair and the `+0x8CC` frame triple.
///
/// # Original
/// - Ghidra: `FUN_80affbf0` at `0x80AFFBF0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80affbf0_FUN_80affbf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x74` is the transform sub-object, `+0x8C0` receives the
///   copied point, `+0x8CC` the frame triple and `+0x8E2`/`+0x8E3` the two flags.
/// - `source`: three-float point copied into `+0x8C0`.
///
/// # Side effects
/// Sets the `+0x74` transform, writes `+0x8C0..+0x8DC` and clears both flags.
///
/// # Safety
/// `source` must be a readable `Vec3`.
///
/// # Confidence
/// medium - the stores and the `0x800B80E0` call are literal; the three words at
/// `0x80B781C8` live in BSS, so they are copied at run time rather than
/// transcribed.
pub unsafe fn fn_80affbf0(this: usize, source: usize) {
    let _ = call3(W136_FN_800B80E0, (this + 0x74) as u32, 2, 0);

    let x = read_f32(source);
    let y = read_f32(source + 4);
    let z = read_f32(source + 8);
    let zero = read_f32(crate::platform::rel(W136_DAT_80B318C0));

    write_f32(this + 0x8C0, x);
    write_f32(this + 0x8C4, y);
    write_f32(this + 0x8C8, z);
    platform::write_u32(this + 0x8CC, platform::read_u32(crate::platform::rel(W136_DAT_80B781C8)));
    platform::write_u32(this + 0x8D0, platform::read_u32(crate::platform::rel(W136_DAT_80B781CC)));
    platform::write_u32(this + 0x8D4, platform::read_u32(crate::platform::rel(W136_DAT_80B781D0)));
    write_f32(this + 0x8D8, zero);
    write_f32(this + 0x8DC, zero);
    platform::write_u8(this + 0x8E2, 0);
    platform::write_u8(this + 0x8E3, 0);
}

/// Rebuilds the `+0x8C0` frame pair into the `+4` matrix holder when the flag is
/// set.
///
/// # Original
/// - Ghidra: `FUN_80afffb0` at `0x80AFFFB0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afffb0_FUN_80afffb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x8E2` is the gate, `+0x8C0`/`+0x8D8` the two points,
///   `+0x8CC` the frame vector and `+4` the matrix holder.
///
/// # Side effects
/// Builds two 3x4 matrices, merges them, hands the result to the holder and
/// dispatches its slot `+0x14`.
///
/// # Safety
/// The holder at `+4` and its vtable must be live.
///
/// # Confidence
/// high - the two `0x801C0BD0` triples, the merge order (`from`, `to`, `from`),
/// the two holder writes and the virtual slot are literal.
pub unsafe fn fn_80afffb0(this: usize) {
    if platform::read_u8(this + 0x8E2) == 0 {
        return;
    }

    let mut from = crate::platform::GuestLocal::new( [0u32; 12]);
    let mut to = crate::platform::GuestLocal::new( [0u32; 12]);

    let _ = call4_f64x3(
        FN_801C0BD0,
        read_f32(this + 0x8C0) as f64,
        read_f32(this + 0x8C4) as f64,
        read_f32(this + 0x8C8) as f64,
        from.as_mut_ptr() as u32,
    );
    let _ = call4_f64x3(
        FN_801C0BD0,
        read_f32(this + 0x8D8) as f64,
        read_f32(this + 0x8DC) as f64,
        read_f32(crate::platform::rel(W136_DAT_80B318C0)) as f64,
        to.as_mut_ptr() as u32,
    );

    let _ = call3(
        W136_FN_801C0540,
        from.as_mut_ptr() as u32,
        to.as_ptr() as u32,
        from.as_mut_ptr() as u32,
    );
    let _ = call2(FN_8016A170, (this + 4) as u32, from.as_ptr() as u32);
    let _ = call2(FN_8016A150, (this + 4) as u32, (this + 0x8CC) as u32);

    let vtable = platform::read_u32(this + 4) as usize;
    let _ = call1(platform::read_u32(vtable + 0x14) as usize, (this + 4) as u32);
}
