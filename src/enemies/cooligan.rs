//! `daEnSlipPenguin2_c`: 20 functions.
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
        let pitch = platform::read_u16(crate::platform::rel(0x80B3_18F0) + direction * 2);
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
        let pitch = platform::read_u16(crate::platform::rel(0x80B3_18F0) + direction * 2);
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
    interface_call(first as usize, second as u32, 0x18);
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
    interface_call(first as usize, second as u32, 0x24);
}
