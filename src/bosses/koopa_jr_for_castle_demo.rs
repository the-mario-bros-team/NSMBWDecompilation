//! `daKoopaJrForCastleDemo_c`: 24 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806be930Current, RecResultOf80162d50KoopaJrForCastleDemo};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DBaseActor, DaKoopaJrForCastleDemo};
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
/// Refreshes interface virtual `+0x10` and calls [`copy_ship_jr_bone_matrix_806bca10`] when `+0xC3C`
/// is nonzero.
///
/// # Safety
/// `actor` must be live and its interface initialised.
///
/// # Confidence
/// high - the virtual slot, latch and helper call are explicit.
pub unsafe fn execute_state_and_copy_matrix_806bc7e0(actor: usize) -> u32 {
    vmethod0(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_394, 0x10);
    if DaKoopaJrForCastleDemo::at(actor).unk_c3c() != 0 {
        platform::in_frame(crate::platform::rel(0x806B_CA10u32), || copy_ship_jr_bone_matrix_806bca10(actor));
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
pub unsafe fn copy_ship_jr_bone_matrix_806bca10(actor: usize) {
    let player = abi_call2!(0x8016_2D50, 0x1B, 0);
    if player != 0 {
        // observed: the C calls 0x806BFE60 with no visible argument; the
        // player object remains in r3.
        abi_call1!(crate::platform::rel(0x806B_FE60), player);

        let mut word = 0;
        while word < 12 {
            platform::write_u32(
                actor + DBaseActor::OFFSET_MATRIX + word * 4,
                platform::read_u32(player as usize + RecResultOf80162d50KoopaJrForCastleDemo::OFFSET_UNK_910 + word * 4),
            );
            word += 1;
        }
        abi_call2!(0x8016_F130, actor + DBaseActor::OFFSET_MATRIX, actor + DBaseActor::OFFSET_POS);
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
pub unsafe fn da_koopa_jr_for_castle_demo_initialize_state_provocate_on_floor(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69BCu32))]);
    abi_call4!(
        0x8016_51F0,
        actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
        actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );

    let variant = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS) as u8;
    DActor::at(actor as usize).set_facing(variant);
    vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E3, 0);
    DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + variant as usize * 2)) as i16);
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
pub unsafe fn da_koopa_jr_for_castle_demo_execute_state_provocate_on_floor(actor: usize) {
    vmethod0(actor + DaKoopaJrForCastleDemo::OFFSET_MODEL, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD74))));
    }
    let angle = actor_method0(actor, 0x40C) as u16 as i16;
    abi_call2!(0x8009_B980, actor, angle as i32 as u32);
    if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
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
pub unsafe fn da_koopa_jr_for_castle_demo_initialize_state_jump_on_ship(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69B4u32))]);
    abi_call4!(
        0x8016_51F0,
        actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
        actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
        clip.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );

    DActor::at(actor as usize).set_facing(DActor::at(actor as usize).facing() ^ 1);
    DActor::at(actor as usize).set_action_state(1);
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD88))));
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
pub unsafe fn da_koopa_jr_for_castle_demo_execute_state_jump_on_ship(actor: usize) {
    vmethod0(actor + DaKoopaJrForCastleDemo::OFFSET_MODEL, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD74)));
    }

    let state = DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call3!(0x8015_F4F0, actor + DBaseActor::OFFSET_ANGLE + 0x2, 0x5600, 0xB00) != 0 {
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69C8u32))]);
        abi_call4!(
            0x8016_51F0,
            actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
            actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_AD74)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_AD80)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        );
        DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
    } else if state == 3 {
        if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69D0u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
                actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD74)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD54)));

            let player = abi_call2!(0x8016_2D50, 0x1B, 0);
            // observed: the C drops the player argument of 0x806BFE60.
            abi_call1!(crate::platform::rel(0x806B_FE60), player);
            let mut word = 0;
            while word < 12 {
                platform::write_u32(
                    actor + DBaseActor::OFFSET_MATRIX + word * 4,
                    platform::read_u32(player as usize + RecResultOf80162d50KoopaJrForCastleDemo::OFFSET_UNK_910 + word * 4),
                );
                word += 1;
            }

            // observed: 0x8016F130 writes three floats; the C reads only the
            // x/y pair from `local_30`/`local_2c`.
            let mut transform = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call2!(
                0x8016_F130,
                actor + DBaseActor::OFFSET_MATRIX,
                transform.as_mut_ptr() as u32
            );
            let mut vertical_speed = DBaseActor::at(actor as usize).speed().y();
            let mut height = DBaseActor::at(actor as usize).pos().y();
            let mut count = 0i32;
            let mut last;
            loop {
                loop {
                    last = count;
                    vertical_speed += DBaseActor::at(actor as usize).gravity();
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

            DaKoopaJrForCastleDemo::at(actor).set_unk_c48(0x23);
            let denominator = (last + 3) as f32;
            DBaseActor::at(actor as usize).speed().set_x((transform[0] - DBaseActor::at(actor as usize).pos().x()) / denominator);

            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x59E, 0);
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E5, 0);
            abi_call1!(0x8009_C810, actor);
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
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
                    actor + DBaseActor::OFFSET_MATRIX + word * 4,
                    platform::read_u32(player as usize + RecResultOf80162d50KoopaJrForCastleDemo::OFFSET_UNK_910 + word * 4),
                );
                word += 1;
            }

            // observed: 0x8016F130 writes three floats; the C reads only the
            // x/y pair from `local_3c`/`local_38`.
            let mut transform = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call2!(
                0x8016_F130,
                actor + DBaseActor::OFFSET_MATRIX,
                transform.as_mut_ptr() as u32
            );

            let countdown = DaKoopaJrForCastleDemo::at(actor).unk_c48() - 1;
            DaKoopaJrForCastleDemo::at(actor).set_unk_c48(countdown);
            if countdown == 0 {
                DaKoopaJrForCastleDemo::at(actor).set_unk_c44(1);
            }

            if transform[0] < DBaseActor::at(actor as usize).pos().x() {
                DBaseActor::at(actor as usize).pos().set_x(transform[0]);
                DBaseActor::at(actor as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_AD74)));
            }
            if platform::read_f32(crate::platform::rel(0x807C_AD74)) == DBaseActor::at(actor as usize).speed().x()
                && DBaseActor::at(actor as usize).pos().y() < transform[1]
            {
                DBaseActor::at(actor as usize).pos().set_y(transform[1]);
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD74)));

                let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69D8u32))]);
                abi_call4!(
                    0x8016_51F0,
                    actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
                    actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
                    clip.as_mut_ptr() as u32,
                    1
                );
                call_f32_u32x2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x807C_AD74)),
                    (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
                    (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
                );
                call_f32_u32(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x807C_AD80)),
                    (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
                );
                abi_call1!(0x8009_C810, actor);
                vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x5A4, 0);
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
pub unsafe fn da_koopa_jr_for_castle_demo_initialize_state_provocate_on_ship(actor: usize) {
    let variant = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS) as u8;
    DActor::at(actor as usize).set_facing(variant);
    DaKoopaJrForCastleDemo::at(actor).set_unk_c3c(1);
    DActor::at(actor as usize).set_action_state(1);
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
pub unsafe fn da_koopa_jr_for_castle_demo_execute_state_provocate_on_ship(actor: usize) {
    vmethod0(actor + DaKoopaJrForCastleDemo::OFFSET_MODEL, 0x1C);

    let state = DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69B4u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
                actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
                clip.as_mut_ptr() as u32,
                0
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD74)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        let variant = DActor::at(actor as usize).facing() as usize;
        let target = platform::read_u16(0x8042_C1A4 + variant * 2) as i16 as i32;
        if abi_call3!(0x8015_F560, actor + DBaseActor::OFFSET_ANGLE + 0x2, target as u32, 0xA00) != 0 {
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 3 {
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69E0u32))]);
        abi_call4!(
            0x8016_51F0,
            actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
            actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_AD74)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_AD80)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        );
        DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
    } else if state == 4 {
        if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_AD98)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        ) != 0
        {
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E6, 0);
        }
        if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69E8u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
                actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
                clip.as_mut_ptr() as u32,
                0
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD74)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );

            let player = abi_call2!(0x8016_2D50, 0x1B, 0);
            actor_method1(player as usize, 0xD4, crate::platform::rel(0x8082_CAC4));
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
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
pub unsafe fn da_koopa_jr_for_castle_demo_initialize_state_provocate_on_floor_long(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69BCu32))]);
    abi_call4!(
        0x8016_51F0,
        actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
        actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );

    let variant = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS) as u8;
    DActor::at(actor as usize).set_facing(variant);
    vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E3, 0);

    let player = abi_call2!(0x8016_2D50, 0x1B, 0);
    actor_method1(player as usize, 0xD4, crate::platform::rel(0x8082_CAC4));

    DActor::at(actor as usize).set_action_state(1);
    DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + variant as usize * 2)) as i16);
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
pub unsafe fn da_koopa_jr_for_castle_demo_execute_state_provocate_on_floor_long(actor: usize) {
    vmethod0(actor + DaKoopaJrForCastleDemo::OFFSET_MODEL, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD74))));
    }
    let angle = actor_method0(actor, 0x40C) as u16 as i16;
    abi_call2!(0x8009_B980, actor, angle as i32 as u32);

    let state = DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69F0u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
                actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD84)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E4, 0);
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_AD9C)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        ) != 0
            || call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADA0)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            ) != 0
            || call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADA4)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            ) != 0
            || call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADA8)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            ) != 0
        {
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x5A4, 0);
        }
        if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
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
pub unsafe fn da_koopa_jr_for_castle_demo_initialize_state_angry(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69B4u32))]);
    abi_call4!(
        0x8016_51F0,
        actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
        actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
        clip.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AD84)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    DActor::at(actor as usize).set_action_state(1);
    DActor::at(actor as usize).set_facing(DActor::at(actor as usize).facing() ^ 1);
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
pub unsafe fn da_koopa_jr_for_castle_demo_execute_state_angry(actor: usize) {
    vmethod0(actor + DaKoopaJrForCastleDemo::OFFSET_MODEL, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD74))));
    }

    let state = DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call3!(0x8015_F4F0, actor + DBaseActor::OFFSET_ANGLE + 0x2, 0x5600, 0xB00) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69F8u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
                actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD84)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2 {
        if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_ADAC)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        ) != 0
        {
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E8, 0);
        } else if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_ADB0)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        ) != 0
        {
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E7, 0);
        } else if call_f32_u32(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x807C_ADB4)),
            (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
        ) == 0
            && call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADB8)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            ) == 0
            && call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADBC)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            ) == 0
        {
            if call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_ADC0)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            ) != 0
                || call_f32_u32(
                    0x8016_90E0,
                    platform::read_f32(crate::platform::rel(0x807C_ADC4)),
                    (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
                ) != 0
                || call_f32_u32(
                    0x8016_90E0,
                    platform::read_f32(crate::platform::rel(0x807C_ADC8)),
                    (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
                ) != 0
            {
                vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x5A4, 0);
            }
        } else {
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x59D, 0);
        }
        if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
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
pub unsafe fn da_koopa_jr_for_castle_demo_execute_state_fall_down(actor: usize) {
    vmethod0(actor + DaKoopaJrForCastleDemo::OFFSET_MODEL, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_AD74)));
    }

    let variant = DActor::at(actor as usize).facing() as usize;
    let target = platform::read_u16(0x8042_C1A4 + variant * 2) as i16 as i32;
    abi_call3!(0x8015_F4F0, actor + DBaseActor::OFFSET_ANGLE + 0x2, target as u32, 0xA00);

    let state = DActor::at(actor as usize).action_state();
    if state == 1 {
        if abi_call1!(0x8016_9020, actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69D0u32))]);
            abi_call4!(
                0x8016_51F0,
                actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
                actor + DaKoopaJrForCastleDemo::OFFSET_MODEL,
                clip.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(
                0x8016_9F80,
                platform::read_f32(crate::platform::rel(0x807C_AD84)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_AD80)),
                (actor + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
            );
            DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD58))));
            DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AD5C))));
            abi_call1!(0x8009_C810, actor);
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x59E, 0);
            vmethod2(actor + DaKoopaJrForCastleDemo::OFFSET_UNK_544, 0x24, 0x4E5, 0);
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
        }
    } else if state == 2
        && DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_AD74))
        && DBaseActor::at(actor as usize).pos().y()
            < DaKoopaJrForCastleDemo::at(actor).unk_780() - platform::read_f32(crate::platform::rel(0x807C_ADD0))
    {
        DaKoopaJrForCastleDemo::at(actor).set_unk_c40(1);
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
pub unsafe fn da_koopa_jr_for_castle_demo_da_koopa_jr_for_castle_demo_c(this: usize) -> usize {
    abi_call1!(0x8009_AD30, this);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x807F_6A00));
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
/// translated in [`load_kinopio_model_parts_806f9e20`], and the constants are the Ghidra symbols
/// `0x807CADCC` (5.0), `0x807CAD80` (1.0) and `0x807CAD60` (0.185).
pub unsafe fn da_koopa_jr_for_castle_demo_initialize_state_fall_down(this: usize) {
    let clip = abi_call2!(0x8023_A0B0, this + DaKoopaJrForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_69C8u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = clip;
    abi_call4!(
        0x8016_51F0,
        this + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM,
        this + DaKoopaJrForCastleDemo::OFFSET_MODEL,
        binding.as_mut_ptr(),
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_ADCC)),
        (this + DaKoopaJrForCastleDemo::OFFSET_MODEL) as u32,
        (this + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_AD80)),
        (this + DaKoopaJrForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    DActor::at(this as usize).set_action_state(1);
    DBaseActor::at(this as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_AD60)));
}


/// Returns the jump actor's current angle scaled by the `main.dol` facing table.
///
/// # Original
/// `FUN_806BE160`, `0x806be160`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806be160_FUN_806be160.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live jump actor; vtable `+0x60`, variant `+0x348`.
///
/// # Returns
/// The signed table byte at `0x8042C1A0 + variant` multiplied by the virtual
/// `+0x404` result, truncated to 16 bits and sign-extended.
///
/// # Side effects
/// Calls the `+0x404` virtual; no memory is written.
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - the table, multiplier and truncation are explicit. The C prints no
/// argument for the virtual; the Rust keeps that shape.
pub unsafe fn compute_facing_scaled_angle_806be160(actor: usize) -> i32 {
    let function = actor_method(actor, 0x404);
    let angle = abi_call1!(function, actor as u32) as u16 as i16;
    let variant = DActor::at(actor).facing() as usize;
    let facing = platform::read_u8(0x8042_C1A0 + variant) as i8 as i32;
    (facing * angle as i32) as i16 as i32
}

// ---------------------------------------------------------------------------
// Wave 118: `wendy` ring actor helpers (0x806BE930..0x806BEF30)
// ---------------------------------------------------------------------------

/// Walks at most five `+0x30` links and returns the last node that failed the
/// child probe.
///
/// Each level asks the *child* (`*(node + 0x30)`) through its vtable slot
/// `+0xC`; a non-zero answer stops the walk and the parent node is returned.
/// After five successful failures the walk recurses on the fifth child. The body
/// is identical to [`find_ancestor_with_child_80672e20`] apart from its address.
///
/// # Original
/// - Ghidra: `FUN_806be930` at `0x806BE930` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806be930_FUN_806be930.c`
///
/// # Arguments
/// * `node` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, the deepest node when the probe never
/// fires, or whatever the recursive call returns.
///
/// # Side effects
/// Five or more virtual calls; no stores.
///
/// # Safety
/// Every node must be a live object whose first word is a valid vtable.
///
/// # Confidence
/// medium - the unrolling and the recursion are literal; the export drops the
/// `this` argument of the `+0xC` call (it is `r3`, i.e. the child), and the
/// meaning of the probe is unknown.
pub unsafe fn find_chain_node_806be930(node: usize) -> usize {
    let mut current = node;
    let mut level = 0;
    while level < 5 {
        let child = Rec806be930Current::at(current).unk_30() as usize;
        // observed: Ghidra prints `(**(code **)(*child + 0xc))()` with no
        // arguments; the receiver is the child itself.
        if abi_call1!(object_method(child, 0x0C), child) != 0 {
            return current;
        }
        current = Rec806be930Current::at(current).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x806B_E930u32), || find_chain_node_806be930(current))
}

/// Compares the actor's name with `name` after trimming both at the first `:`.
///
/// The argument is advanced past its `:`; the actor name is fetched through the
/// vtable slot `+0x20` and trimmed the same way before `0x802E1AB4` compares
/// the two strings. The body is identical to [`compare_name_suffix_80672f00`] apart from its
/// address.
///
/// # Original
/// - Ghidra: `FUN_806bea10` at `0x806BEA10` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bea10_FUN_806bea10.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the vtable slot must return a C string.
///
/// # Confidence
/// medium - both library helpers are identified only by argument shape
/// (`0x802E1C40` scans for `:`; `0x802E1AB4` is the name compare used by
/// [`compare_name_suffix_80672f00`]); the export also adds one to a null `strchr` result, which
/// is kept literally.
pub unsafe fn compare_actor_name_806bea10(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Allocates `0xC50` bytes and constructs the object on success.
///
/// # Original
/// - Ghidra: `FUN_806bc610` at `0x806BC610` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc610_FUN_806bc610.c`
///
/// # Arguments
/// None; the allocator is called by absolute address.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801628C0(0xC50)` and, when it returns non-null, [`da_koopa_jr_for_castle_demo_da_koopa_jr_for_castle_demo_c`].
///
/// # Safety
/// The allocator must be initialised.
///
/// # Confidence
/// high - the literal size, null test and constructor call are literal.
pub unsafe fn da_koopa_jr_for_castle_demo_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0xC50);
    if object != 0 {
        platform::in_frame(crate::platform::rel(0x806B_C640u32), || da_koopa_jr_for_castle_demo_da_koopa_jr_for_castle_demo_c(object as usize));
    }
    object as usize // r3: the new actor (the constructor returns it), or 0
}

/// Returns the shared object at `0x8035_7874`.
///
/// # Original
/// - Ghidra: `FUN_806be840` at `0x806BE840` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806be840_FUN_806be840.c`
///
/// # Returns
/// `0x8035_7874`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80357874_806be840() -> u32 {
    0x8035_7874
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806be780` at `0x806BE780` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806be780_FUN_806be780.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0`, and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x8015_F800`.
///
/// # Confidence
/// high - identical word sequence to [`s_f_state_virtual_id_da_kazan_mgr_destruct`]; the `bl` displacements
/// resolve to `0x8015_F800` and `0x802B_9280`.
pub unsafe fn destroy_object_806be780(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Deleting destructor with a doubled null test before the teardown.
///
/// # Original
/// - Ghidra: `FUN_806be7e0` at `0x806BE7E0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806be7e0_FUN_806be7e0.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0`, and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x8015_F800`.
///
/// # Confidence
/// high - the 92-byte extent carries the same redundant `beq` on `r3`
/// (`4182000c` at `0x806BE804`) as [`delete_destructor_806bc2b0`]; reachable behaviour matches
/// [`s_f_state_virtual_id_da_kazan_mgr_destruct`].
pub unsafe fn destroy_object_806be7e0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806bead0` at `0x806BEAD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bead0_FUN_806bead0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806bead0` at `0x806BEAD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bead0_FUN_806bead0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806bead0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806beb00` at `0x806BEB00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806beb00_FUN_806beb00.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806beb00` at `0x806BEB00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806beb00_FUN_806beb00.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_806beb00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
