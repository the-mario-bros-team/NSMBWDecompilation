//! `daKoopaJrForCastleDemo_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the jump actor and starts the jump when the latch is set.
///
/// # Original
/// `FUN_806BC7E0`, `0x806bc7e0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bc7e0_FUN_806bc7e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; interface `+0x394`, latch `+0xC3C`.
///
/// # Returns
/// Always `1` (the state handler's "continue" result).
///
/// # Side effects
/// Refreshes interface virtual `+0x10` and calls [`fn_806bca10`] when `+0xC3C`
/// is nonzero.
///
/// # Safety
/// `actor` must be live and its interface initialised.
///
/// # Confidence
/// high - the virtual slot, latch and helper call are explicit.
pub unsafe fn fn_806bc7e0(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    if platform::read_u32(actor + 0xC3C) != 0 {
        fn_806bca10(actor);
    }
    1
}

/// Copies the local player's `Position_Jr` transform into the actor matrix.
///
/// # Original
/// `FUN_806BCA10`, `0x806bca10`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bca10_FUN_806bca10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; matrix `+0x7C`, scale `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When player `0x1B` exists, refreshes its `Position_Jr` bone through
/// `0x806BFE60`, copies twelve words from `+0x910..+0x93C` into the actor
/// matrix at `+0x7C..+0xA8`, and applies `0x8016F130`.
///
/// # Safety
/// `actor` must be live and the player/camera helpers initialised.
///
/// # Confidence
/// high - the twelve-word copy, helper call and null gate are explicit.
/// `0x806BFE60` is called with the player because Ghidra dropped that argument.
pub unsafe fn fn_806bca10(actor: usize) {
    let player = abi_call2!(0x8016_2D50, 0x1B, 0);
    if player != 0 {
        // observed: the C calls 0x806BFE60 with no visible argument; the
        // player object remains in r3.
        abi_call1!(crate::platform::rel(0x806B_FE60), player);

        let mut word = 0;
        while word < 12 {
            platform::write_u32(
                actor + 0x7C + word * 4,
                platform::read_u32(player as usize + 0x910 + word * 4),
            );
            word += 1;
        }
        abi_call2!(0x8016_F130, actor + 0x7C, actor + 0xAC);
    }
}

/// Binds the `prov` animation and copies the player variant byte.
///
/// # Original
/// `FUN_806BCC20`, `0x806bcc20`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bcc20_FUN_806bcc20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; model accessor `+0x600`, animation
///   `+0x604`/`+0x644`, variant `+0x348`, angle `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `0x807F69BC` (`prov`), applies the `3.0`/`1.0` playback constants,
/// stores `0x80096240(actor, +0xAC)` at `+0x348`, selects interface state
/// `0x4E3`, and copies the `main.dol` angle table entry to `+0x102`.
///
/// # Safety
/// `actor` must be live and the animation/model interface initialised.
///
/// # Confidence
/// high - the animation name, constants and angle-table lookup are explicit.
pub unsafe fn fn_806bcc20(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69BCu32))]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x644,
        actor + 0x604,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + 0x644) as u32,
    );

    let variant = abi_call2!(0x8009_6240, actor, actor + 0xAC) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(variant);
    vmethod1(actor + 0x544, 0x24, 0x4E3);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + variant as usize * 2)) as i16);
}

/// Advances the `prov` state machine.
///
/// # Original
/// `FUN_806BCCF0`, `0x806bccf0`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bccf0_FUN_806bccf0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; interface `+0x394`, animation `+0x604`/`+0x644`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the animation virtual `+0x1C`, runs the shared movement helpers,
/// clears the vertical speed when the collision query fires, applies the
/// `+0x40C` virtual result through `0x8009B980`, and selects state
/// `0x8082C908` when the animation finishes.
///
/// # Safety
/// `actor` must be live and both interfaces initialised.
///
/// # Confidence
/// high - every call and store is explicit.
pub unsafe fn fn_806bccf0(actor: usize) {
    vmethod0(actor + 0x604, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD74))));
    }
    let angle = actor_method0(actor, 0x40C) as u16 as i16;
    abi_call2!(0x8009_B980, actor, angle as i32 as u32);
    if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_C908));
    }
}

/// Binds the `wait` animation and flips the variant byte.
///
/// # Original
/// `FUN_806BCDB0`, `0x806bcdb0`, 152 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bcdb0_FUN_806bcdb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; model accessor `+0x600`, animation
///   `+0x604`/`+0x644`, variant `+0x348`, gravity `+0x114`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `0x807F69B4` (`wait`), applies `3.0`/`1.0`, XORs `+0x348` with `1`,
/// sets state `+0x360 = 1`, and copies the `-0.185` gravity constant from
/// `0x807CAD88` into `+0x114`.
///
/// # Safety
/// `actor` must be live and the animation interface initialised.
///
/// # Confidence
/// high - the name, constants and all three stores are explicit.
pub unsafe fn fn_806bcdb0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69B4u32))]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x644,
        actor + 0x604,
        clip.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + 0x644) as u32,
    );

    crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD88))));
}

/// Runs the main jump state machine (`jump_st`, `jumpA`, `jump_ed`).
///
/// # Original
/// `FUN_806BCE60`, `0x806bce60`, 1,088 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bce60_FUN_806bce60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; matrix `+0x7C`, position `+0xAC`,
///   speeds `+0xE8`/`+0xEC`, angle `+0x102`, gravity `+0x114`, collision
///   `+0x1EC`, state `+0x360`, interface `+0x544`, animation `+0x604`/`+0x644`,
///   countdown `+0xC48`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Handles states 1-4: starts the jump, binds `jump_st`, then `jumpA` and
/// `jump_ed`, copies the player's `Position_Jr` matrix, integrates the vertical
/// arc to estimate the descent time, and selects interface states `0x59E`,
/// `0x4E5`, `0x5A4` and `0x8082C948`.
///
/// # Safety
/// `actor` must be live; the player, collision and animation helpers must be
/// initialised. `0x806BFE60` is called with the player object because Ghidra
/// dropped that argument.
///
/// # Confidence
/// high - every state, store and constant is explicit. The nested do/while loop
/// is reproduced literally; the signed-integer conversion through
/// `0x807CAD90` is modelled as `i32 as f32`.
pub unsafe fn fn_806bce60(actor: usize) {
    vmethod0(actor + 0x604, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD74)));
    }

    let state = crate::game::layouts::DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call3!(0x8015_F4F0, actor + 0x102, 0x5600, 0xB00) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69C8u32))]);
        abi_call4!(
            0x8016_51F0,
            actor + 0x644,
            actor + 0x604,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_AD74)),
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_AD80)),
            (actor + 0x644) as u32,
        );
        crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
    } else if state == 3 {
        if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69D0u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + 0x644,
                actor + 0x604,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD74)),
                (actor + 0x604) as u32,
                (actor + 0x644) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + 0x644) as u32,
            );
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD54)));

            let player = abi_call2!(0x8016_2D50, 0x1B, 0);
            // observed: the C drops the player argument of 0x806BFE60.
            abi_call1!(crate::platform::rel(0x806B_FE60), player);
            let mut word = 0;
            while word < 12 {
                platform::write_u32(
                    actor + 0x7C + word * 4,
                    platform::read_u32(player as usize + 0x910 + word * 4),
                );
                word += 1;
            }

            // observed: 0x8016F130 writes three floats; the C reads only the
            // x/y pair from `local_30`/`local_2c`.
            let mut transform = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call2!(
                0x8016_F130,
                actor + 0x7C,
                transform.as_mut_ptr() as u32
            );
            let mut vertical_speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
            let mut height = crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
            let mut count = 0i32;
            let mut last;
            loop {
                loop {
                    last = count;
                    vertical_speed += crate::game::layouts::DBaseActor::at(actor as usize).gravity();
                    height += vertical_speed;
                    count = last + 1;
                    if !(platform::read_f32(crate::platform::rel(0x807C_AD74)) <= vertical_speed) {
                        break;
                    }
                }
                if !(transform[1] <= height) {
                    break;
                }
            }

            platform::write_u32(actor + 0xC48, 0x23);
            let denominator = (last + 3) as f32;
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x((transform[0] - crate::game::layouts::DBaseActor::at(actor as usize).pos().x()) / denominator);

            vmethod1(actor + 0x544, 0x24, 0x59E);
            vmethod1(actor + 0x544, 0x24, 0x4E5);
            abi_call1!(0x8009_C810, actor);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 4 {
        abi_call1!(0x8009_C860, actor);

        let player = abi_call2!(0x8016_2D50, 0x1B, 0);
        if player != 0 {
            // observed: the C drops the player argument of 0x806BFE60.
            abi_call1!(crate::platform::rel(0x806B_FE60), player);
            let mut word = 0;
            while word < 12 {
                platform::write_u32(
                    actor + 0x7C + word * 4,
                    platform::read_u32(player as usize + 0x910 + word * 4),
                );
                word += 1;
            }

            // observed: 0x8016F130 writes three floats; the C reads only the
            // x/y pair from `local_3c`/`local_38`.
            let mut transform = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call2!(
                0x8016_F130,
                actor + 0x7C,
                transform.as_mut_ptr() as u32
            );

            let countdown = platform::read_i32(actor + 0xC48) - 1;
            platform::write_i32(actor + 0xC48, countdown);
            if countdown == 0 {
                platform::write_u32(actor + 0xC44, 1);
            }

            if transform[0] < crate::game::layouts::DBaseActor::at(actor as usize).pos().x() {
                crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(transform[0]);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_AD74)));
            }
            if platform::read_f32(crate::platform::rel(0x807C_AD74)) == crate::game::layouts::DBaseActor::at(actor as usize).speed().x()
                && crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < transform[1]
            {
                crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(transform[1]);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD74)));

                let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69D8u32))]);
                abi_call4!(
                    0x8016_51F0,
                    actor + 0x644,
                    actor + 0x604,
                    clip.as_mut_ptr() as u32,
                    1
                );
                call_f32_u32x2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x807C_AD74)),
                    (actor + 0x604) as u32,
                    (actor + 0x644) as u32,
                );
                call_f32_u32(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x807C_AD80)),
                    (actor + 0x644) as u32,
                );
                abi_call1!(0x8009_C810, actor);
                vmethod1(actor + 0x544, 0x24, 0x5A4);
                actor_method1(actor, 0xD4, crate::platform::rel(0x8082_C948));
            }
        }
    }
}

/// Initialises the jump actor for a fresh approach.
///
/// # Original
/// `FUN_806BD2A0`, `0x806bd2a0`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bd2a0_FUN_806bd2a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; variant `+0x348`, latches `+0xC3C`/`+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the `0x80096240(actor, +0xAC)` variant byte at `+0x348`, sets the
/// jump latch `+0xC3C` and state `+0x360` to `1`.
///
/// # Safety
/// `actor` must be live and the surface query initialised.
///
/// # Confidence
/// high - all three stores and the variant helper are explicit.
pub unsafe fn fn_806bd2a0(actor: usize) {
    let variant = abi_call2!(0x8009_6240, actor, actor + 0xAC) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(variant);
    platform::write_u32(actor + 0xC3C, 1);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Advances the `go`/`go_wait` approach state machine.
///
/// # Original
/// `FUN_806BD2F0`, `0x806bd2f0`, 540 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bd2f0_FUN_806bd2f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; animation `+0x604`/`+0x644`, variant `+0x348`,
///   angle `+0x102`, state `+0x360`, interface `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// States 1-4 bind `wait`, `go` and `go_wait`, rotate to the surface angle,
/// select interface states `0x4E6` and `0x5A4`, and hand control to the
/// player's `+0xD4` virtual with `0x8082CAC4`.
///
/// # Safety
/// `actor` must be live and the player/animation interfaces initialised.
///
/// # Confidence
/// high - every gate, animation name and state transition is explicit.
pub unsafe fn fn_806bd2f0(actor: usize) {
    vmethod0(actor + 0x604, 0x1C);

    let state = crate::game::layouts::DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69B4u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + 0x644,
                actor + 0x604,
                clip.as_mut_ptr() as u32,
                0
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD74)),
                (actor + 0x604) as u32,
                (actor + 0x644) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + 0x644) as u32,
            );
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        let variant = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        let target = platform::read_u16(0x8042_C1A4 + variant * 2) as i16 as i32;
        if abi_call3!(0x8015_F560, actor + 0x102, target as u32, 0xA00) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 3 {
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69E0u32))]);
        abi_call4!(
            0x8016_51F0,
            actor + 0x644,
            actor + 0x604,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_AD74)),
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_AD80)),
            (actor + 0x644) as u32,
        );
        crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
    } else if state == 4 {
        if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_AD98)),
            (actor + 0x644) as u32,
        ) != 0
        {
            vmethod1(actor + 0x544, 0x24, 0x4E6);
        }
        if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69E8u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + 0x644,
                actor + 0x604,
                clip.as_mut_ptr() as u32,
                0
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD74)),
                (actor + 0x604) as u32,
                (actor + 0x644) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + 0x644) as u32,
            );

            let player = abi_call2!(0x8016_2D50, 0x1B, 0);
            actor_method1(player as usize, 0xD4, crate::platform::rel(0x8082_CAC4));
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    }
}

/// Enters the `prov` approach state at the current surface angle.
///
/// # Original
/// `FUN_806BD510`, `0x806bd510`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bd510_FUN_806bd510.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; animation `+0x604`/`+0x644`, variant `+0x348`,
///   angle `+0x102`, interface `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `0x807F69BC` (`prov`), selects interface state `0x4E3`, notifies the
/// player's `+0xD4` virtual with `0x8082CAC4`, sets state `+0x360 = 1`, and
/// copies the `main.dol` angle-table entry to `+0x102`.
///
/// # Safety
/// `actor` must be live and the player/animation interfaces initialised.
///
/// # Confidence
/// high - the animation name, interface state and table lookup are explicit.
pub unsafe fn fn_806bd510(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69BCu32))]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x644,
        actor + 0x604,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + 0x644) as u32,
    );

    let variant = abi_call2!(0x8009_6240, actor, actor + 0xAC) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(variant);
    vmethod1(actor + 0x544, 0x24, 0x4E3);

    let player = abi_call2!(0x8016_2D50, 0x1B, 0);
    actor_method1(player as usize, 0xD4, crate::platform::rel(0x8082_CAC4));

    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + variant as usize * 2)) as i16);
}

/// Runs the `prov2` state and its six animation timing checks.
///
/// # Original
/// `FUN_806BD610`, `0x806bd610`, 456 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bd610_FUN_806bd610.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; animation `+0x604`/`+0x644`, interface
///   `+0x544`, state `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the animation and movement helpers, applies the `+0x40C` virtual
/// result through `0x8009B980`, binds `0x807F69F0` (`prov2`) in state 1,
/// selects interface states `0x4E4`/`0x5A4`, and hands state 2 to the player's
/// `+0xD4` virtual with `0x8082C9C8`.
///
/// # Safety
/// `actor` must be live and the player/animation interfaces initialised.
///
/// # Confidence
/// high - all six timing constants and every branch are explicit.
pub unsafe fn fn_806bd610(actor: usize) {
    vmethod0(actor + 0x604, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD74))));
    }
    let angle = actor_method0(actor, 0x40C) as u16 as i16;
    abi_call2!(0x8009_B980, actor, angle as i32 as u32);

    let state = crate::game::layouts::DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69F0u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + 0x644,
                actor + 0x604,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD84)),
                (actor + 0x604) as u32,
                (actor + 0x644) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + 0x644) as u32,
            );
            vmethod1(actor + 0x544, 0x24, 0x4E4);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_AD98)),
            (actor + 0x644) as u32,
        ) != 0
            || call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADA0)),
                (actor + 0x644) as u32,
            ) != 0
            || call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADA4)),
                (actor + 0x644) as u32,
            ) != 0
            || call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADA8)),
                (actor + 0x644) as u32,
            ) != 0
        {
            vmethod1(actor + 0x544, 0x24, 0x5A4);
        }
        if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
            actor_method1(actor, 0xD4, crate::platform::rel(0x8082_C9C8));
        }
    }
}

/// Rebinds the `wait` animation and flips the variant byte.
///
/// # Original
/// `FUN_806BD7E0`, `0x806bd7e0`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bd7e0_FUN_806bd7e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; animation `+0x604`/`+0x644`, variant `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `0x807F69B4` (`wait`), applies `3.0`/`1.0`, sets state `+0x360 = 1`
/// and XORs the variant byte at `+0x348` with `1`.
///
/// # Safety
/// `actor` must be live and the animation interface initialised.
///
/// # Confidence
/// high - the animation name, constants and both stores are explicit.
pub unsafe fn fn_806bd7e0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69B4u32))]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x644,
        actor + 0x604,
        clip.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + 0x644) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
}

/// Runs the `shock` state and its nested landing checks.
///
/// # Original
/// `FUN_806BD880`, `0x806bd880`, 576 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bd880_FUN_806bd880.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; animation `+0x604`/`+0x644`, angle `+0x102`,
///   interface `+0x544`, state `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State 1 starts `0x807F69F8` (`shock`); state 2 maps the animation times
/// `10`, `91`, `103`, `123`, `143`, `120`, `140` and `160` to interface
/// states `0x4E8`, `0x4E7`, `0x59D` and `0x5A4`, then hands the finish to the
/// actor's `+0xD4` virtual with `0x8082CA08`.
///
/// # Safety
/// `actor` must be live and the animation interface initialised.
///
/// # Confidence
/// high - every constant, short-circuit test and interface state is explicit.
pub unsafe fn fn_806bd880(actor: usize) {
    vmethod0(actor + 0x604, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD74))));
    }

    let state = crate::game::layouts::DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call3!(0x8015_F4F0, actor + 0x102, 0x5600, 0xB00) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69F8u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + 0x644,
                actor + 0x604,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD84)),
                (actor + 0x604) as u32,
                (actor + 0x644) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + 0x644) as u32,
            );
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_ADAC)),
            (actor + 0x644) as u32,
        ) != 0
        {
            vmethod1(actor + 0x544, 0x24, 0x4E8);
        } else if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_ADB0)),
            (actor + 0x644) as u32,
        ) != 0
        {
            vmethod1(actor + 0x544, 0x24, 0x4E7);
        } else if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_ADB4)),
            (actor + 0x644) as u32,
        ) == 0
            && call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADB8)),
                (actor + 0x644) as u32,
            ) == 0
            && call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADBC)),
                (actor + 0x644) as u32,
            ) == 0
        {
            if call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADC0)),
                (actor + 0x644) as u32,
            ) != 0
                || call_f32_u32(
                    0x8016_90E0,
                    platform::read_f32(crate::platform::rel(0x807C_ADC4)),
                    (actor + 0x644) as u32,
                ) != 0
                || call_f32_u32(
                    0x8016_90E0,
                    platform::read_f32(crate::platform::rel(0x807C_ADC8)),
                    (actor + 0x644) as u32,
                ) != 0
            {
                vmethod1(actor + 0x544, 0x24, 0x5A4);
            }
        } else {
            vmethod1(actor + 0x544, 0x24, 0x59D);
        }
        if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
            actor_method1(actor, 0xD4, crate::platform::rel(0x8082_CA08));
        }
    }
}

/// Runs the `jumpA` launch state.
///
/// # Original
/// `FUN_806BDB70`, `0x806bdb70`, 404 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bdb70_FUN_806bdb70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; animation `+0x604`/`+0x644`, angle `+0x102`,
///   speeds `+0xE8`/`+0xEC`, state `+0x360`, interface `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the stored surface angle, binds `0x807F69D0` (`jumpA`) in state 1,
/// sets the launch speeds `2.0`/`3.0`, selects interface states `0x59E`/`0x4E5`,
/// and raises the `+0xC40` landing latch in state 2.
///
/// # Safety
/// `actor` must be live and the animation interface initialised.
///
/// # Confidence
/// high - every gate, speed constant and state transition is explicit.
pub unsafe fn fn_806bdb70(actor: usize) {
    vmethod0(actor + 0x604, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD74)));
    }

    let variant = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let target = platform::read_u16(0x8042_C1A4 + variant * 2) as i16 as i32;
    abi_call3!(0x8015_F4F0, actor + 0x102, target as u32, 0xA00);

    let state = crate::game::layouts::DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call1!(0x8016_9020, actor + 0x644) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + 0x600, crate::platform::rel(0x807F_69D0u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + 0x644,
                actor + 0x604,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD84)),
                (actor + 0x604) as u32,
                (actor + 0x644) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + 0x644) as u32,
            );
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD58))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD5C))));
            abi_call1!(0x8009_C810, actor);
            vmethod1(actor + 0x544, 0x24, 0x59E);
            vmethod1(actor + 0x544, 0x24, 0x4E5);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2
        && crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_AD74))
        && crate::game::layouts::DBaseActor::at(actor as usize).pos().y()
            < platform::read_f32(actor + 0x780) - platform::read_f32(crate::platform::rel(0x807C_ADD0))
    {
        platform::write_u32(actor + 0xC40, 1);
    }
}

/// Runs the base constructor and installs the `0x807F6A00` vtable.
///
/// # Original
/// - Ghidra: `FUN_806bc640` at `0x806BC640` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc640_FUN_806bc640.c`
///
/// # Arguments
/// * `this` - freshly allocated `0xC50`-byte object.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls `0x8009AD30(this)` and writes the vtable to `+0x60`.
///
/// # Safety
/// `this` must be a live `0xC50`-byte allocation.
///
/// # Confidence
/// high - `r31` preserves `this`, the base call and the `+0x60` store are
/// literal.
pub unsafe fn fn_806bc640(this: usize) -> usize {
    abi_call1!(0x8009_AD30, this);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_6A00));
    this
}

/// Binds the `jump_st` animation and starts its upward motion.
///
/// Looks the `jump_st` clip up on the model holder at `+0x600`, copies it into
/// the animation slot `+0x644` with `0x801651F0`, applies motion time `5.0`
/// with `0x80169F80`, and sets the playback rate `1.0` with `0x801680E0`.
///
/// # Original
/// - Ghidra: `FUN_806bdac0` at 0x806BDAC0 (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bdac0_FUN_806bdac0.c`
///
/// # Arguments
/// * `this` - actor; clip source `+0x600`, pending slot `+0x604`, animation
///   `+0x644`, flag word `+0x360`, lean speed `+0x114`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x360 = 1` and `+0x114 = -0.185`, and binds the animation clip.
///
/// # Safety
/// `this` must be live and the resource at `+0x600` constructed.
///
/// # Confidence
/// medium - every call, constant and store is literal; the clip/animation roles
/// follow the identical `0x8023A0B0`/`0x801651F0`/`0x80169F80` sequence already
/// translated in [`fn_806f9e20`], and the constants are the Ghidra symbols
/// `0x807CADCC` (5.0), `0x807CAD80` (1.0) and `0x807CAD60` (0.185).
pub unsafe fn fn_806bdac0(this: usize) {
    let clip = abi_call2!(0x8023_A0B0, this + 0x600, crate::platform::rel(0x807F_69C8u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = clip;
    abi_call4!(
        0x8016_51F0,
        this + 0x644,
        this + 0x604,
        binding.as_mut_ptr(),
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_ADCC)),
        (this + 0x604) as u32,
        (this + 0x644) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (this + 0x644) as u32,
    );
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_AD60)));
}
