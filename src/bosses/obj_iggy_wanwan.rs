//! `daObjIggyWanwan_c`: 43 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8070b550Descriptor};
use crate::game::layouts::{DActor, DBaseActor, DaObjIggyWanwan};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Binds the `magic_body` clip into the sled's second holder and resets motion.
///
/// # Original
/// - Ghidra: `FUN_8070cda0` at `0x8070CDA0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070cda0_FUN_8070cda0.c`
///
/// # Arguments
/// * `owner` - live sled actor; archive `+0x540`, holder `+0x544`, clip
///   `+0x584`, cached model `+0x5EC`, second holder `+0x5F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `magic_body`, ticks both holders, then clears the velocity pair and
/// the `+0x628` counter.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - every offset, the `magic_body` name and the constants are literal.
pub unsafe fn da_obj_iggy_wanwan_initialize_state_demo_wait(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B8u32))]); // "magic_body"
    DaObjIggyWanwan::at(owner as usize).set_tex_srt_res(model[0]);
    abi_call5!(
        0x8016_7800,
        owner + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );

    let zero = platform::read_f32(crate::platform::rel(0x807C_C900));
    DBaseActor::at(owner as usize).speed().set_x(zero);
    DBaseActor::at(owner as usize).speed().set_y(zero);
    DBaseActor::at(owner as usize).speed().set_z(zero);
    DBaseActor::at(owner as usize).set_accel(zero);
    DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    DaObjIggyWanwan::at(owner as usize).set_toggle(0);
}

/// Steps the sled's two holders and toggles the `+0x628` flip under the ground
/// timer.
///
/// # Original
/// - Ghidra: `FUN_8070ceb0` at `0x8070CEB0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070ceb0_FUN_8070ceb0.c`
///
/// # Arguments
/// * `owner` - live sled actor; holders `+0x544`/`+0x5C0`/`+0x5F0`, heading
///   `+0x104`, timer `+0xEC`, animation index `+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks each holder's `+0x14`/`+0x1C` slot, advances the heading through
/// `0x8015F4F0`, and flips the animation index on ground contact.
///
/// # Safety
/// `owner` must be live with all three holders initialised.
///
/// # Confidence
/// high - the virtual slots, the table read and the flip are literal.
pub unsafe fn da_obj_iggy_wanwan_execute_state_demo_wait(owner: usize) {
    vmethod0(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x1C);
    vmethod0(owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x14);
    vmethod0(owner + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM, 0x14);
    abi_call1!(0x8006_CDE0, owner);
    abi_call1!(0x8009_55F0, owner);
    abi_call3!(
        0x8015_F4F0,
        owner + DBaseActor::OFFSET_ANGLE + 0x4,
        platform::read_u16(crate::platform::rel(0x807C_C910) + DaObjIggyWanwan::at(owner as usize).toggle() as usize * 2)
            as i16 as i32 as u32,
        0x200
    );
    if DBaseActor::at(owner as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && platform::in_frame(crate::platform::rel(0x8070_C340u32), || emit_landing_effect_8070c340(owner))
    {
        DaObjIggyWanwan::at(owner as usize).set_toggle(DaObjIggyWanwan::at(owner as usize).toggle() ^ 1);
        DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9E4))));
    }
}

/// Re-binds the primary clip and clears the sled's motion pair.
///
/// # Original
/// - Ghidra: `FUN_8070cf90` at `0x8070CF90` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070cf90_FUN_8070cf90.c`
///
/// # Arguments
/// * `owner` - live sled actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`bind_secondary_anims_8070c7a0`], zeroes `+0xE8`/`+0xEC`/`+0xF0`/`+0x11C`, sets
/// `+0x114 = -0x807CC968` and clears `+0x628`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070c7a0()` prints no argument; the sibling binds all read the
/// actor's own archive, so the actor is forwarded here.
pub unsafe fn da_obj_iggy_wanwan_initialize_state_wait(owner: usize) {
    platform::in_frame(crate::platform::rel(0x8070_C7A0u32), || bind_secondary_anims_8070c7a0(owner));
    let zero = platform::read_f32(crate::platform::rel(0x807C_C900));
    DBaseActor::at(owner as usize).speed().set_x(zero);
    DBaseActor::at(owner as usize).speed().set_y(zero);
    DBaseActor::at(owner as usize).speed().set_z(zero);
    DBaseActor::at(owner as usize).set_accel(zero);
    DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    DaObjIggyWanwan::at(owner as usize).set_toggle(0);
}

/// Runs the sled's ground/effect helpers and toggles the animation index.
///
/// # Original
/// - Ghidra: `FUN_8070d000` at `0x8070D000` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d000_FUN_8070d000.c`
///
/// # Arguments
/// * `owner` - live sled actor; holders `+0x544`/`+0x5C0`, heading `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks both holders, runs [`emit_bite_effect_8070c410`] and [`play_sound_564_on_anim_frames_8070c4f0`], then the same
/// heading update and flip as [`da_obj_iggy_wanwan_execute_state_demo_wait`].
///
/// # Safety
/// `owner` must be live and both holders initialised.
///
/// # Confidence
/// high - the call order, table read and flip are literal.
pub unsafe fn da_obj_iggy_wanwan_execute_state_wait(owner: usize) {
    vmethod0(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x1C);
    vmethod0(owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x14);
    platform::in_frame(crate::platform::rel(0x8070_C410u32), || emit_bite_effect_8070c410(owner));
    platform::in_frame(crate::platform::rel(0x8070_C4F0u32), || play_sound_564_on_anim_frames_8070c4f0(owner));
    abi_call1!(0x8006_CDE0, owner);
    abi_call1!(0x8009_55F0, owner);
    abi_call3!(
        0x8015_F4F0,
        owner + DBaseActor::OFFSET_ANGLE + 0x4,
        platform::read_u16(crate::platform::rel(0x807C_C910) + DaObjIggyWanwan::at(owner as usize).toggle() as usize * 2)
            as i16 as i32 as u32,
        0x200
    );
    if DBaseActor::at(owner as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && platform::in_frame(crate::platform::rel(0x8070_C340u32), || emit_landing_effect_8070c340(owner))
    {
        DaObjIggyWanwan::at(owner as usize).set_toggle(DaObjIggyWanwan::at(owner as usize).toggle() ^ 1);
        DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9E4))));
    }
}

/// Re-binds the first animation set and applies the two scaled countdowns.
///
/// # Original
/// - Ghidra: `FUN_8070d0d0` at `0x8070D0D0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d0d0_FUN_8070d0d0.c`
///
/// # Arguments
/// * `owner` - live sled actor; speed flags `+0x6ED`/`+0x791`, countdown
///   `+0x794`, tilt `+0x114`, timer pair `+0x12C`/`+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`bind_chr_and_pat_anim_set_rate_8070c880`] and [`select_ground_heights_8070cd30`], writes the countdown and tilt,
/// clears the velocity pair, and decrements `+0x791` once.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070c880()` prints no argument and is forwarded the actor; all
/// offsets and constants are literal.
pub unsafe fn da_obj_iggy_wanwan_initialize_state_attack_ready(owner: usize) {
    platform::in_frame(crate::platform::rel(0x8070_C880u32), || bind_chr_and_pat_anim_set_rate_8070c880(owner));
    if DaObjIggyWanwan::at(owner as usize).unk_6ed() == 0 {
        DaObjIggyWanwan::at(owner as usize).set_unk_794(platform::read_f32(crate::platform::rel(0x807C_C938)) as i32 as u16);
        DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    } else {
        DaObjIggyWanwan::at(owner as usize).set_unk_794((platform::read_f32(crate::platform::rel(0x807C_C938)) / platform::read_f32(crate::platform::rel(0x807C_C924))) as i32 as u16);
        DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)) * platform::read_f32(crate::platform::rel(0x807C_C924)));
    }

    select_ground_heights_8070cd30(owner);
    let zero = platform::read_f32(crate::platform::rel(0x807C_C900));
    DBaseActor::at(owner as usize).speed().set_x(zero);
    DBaseActor::at(owner as usize).speed().set_y(zero);
    DBaseActor::at(owner as usize).speed().set_z(zero);
    DBaseActor::at(owner as usize).set_accel(zero);
    DaObjIggyWanwan::at(owner as usize).set_toggle(0);

    if DaObjIggyWanwan::at(owner as usize).remaining() != 0 {
        DaObjIggyWanwan::at(owner as usize).set_remaining(DaObjIggyWanwan::at(owner as usize).remaining() - 1);
        DaObjIggyWanwan::at(owner as usize).set_unk_794((platform::read_f32(crate::platform::rel(0x807C_C938)) / platform::read_f32(crate::platform::rel(0x807C_C97C))) as i32 as u16);
        DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)) * platform::read_f32(crate::platform::rel(0x807C_C97C)));
    }
}

/// Re-binds the first animation set and enters the landing state.
///
/// # Original
/// - Ghidra: `FUN_8070d6a0` at `0x8070D6A0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d6a0_FUN_8070d6a0.c`
///
/// # Arguments
/// * `owner` - live sled actor; flags `+0x791`/`+0x6ED`, timers
///   `+0xE8..+0xF4`, countdown `+0x794`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`bind_chr_and_pat_anim_mode_1_8070c970`], clears the timers and `+0x790`, sets `+0x794 = 8`, and
/// reports sound `0x562` or `0x563` from the position.
///
/// # Safety
/// `owner` must be live and the sound manager initialised.
///
/// # Confidence
/// medium - `FUN_8070c970()` prints no argument and is forwarded the actor.
pub unsafe fn da_obj_iggy_wanwan_initialize_state_attack(owner: usize) {
    platform::in_frame(crate::platform::rel(0x8070_C970u32), || bind_chr_and_pat_anim_mode_1_8070c970(owner));
    let zero = platform::read_u32(crate::platform::rel(0x807C_C900));
    DaObjIggyWanwan::at(owner as usize).set_toggle(0);
    DBaseActor::at(owner as usize).set_gravity(f32::from_bits(zero));
    DBaseActor::at(owner as usize).set_accel(f32::from_bits(zero));
    DaObjIggyWanwan::at(owner as usize).set_step_speed(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed().set_z(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed_target().set_x(f32::from_bits(zero));
    DaObjIggyWanwan::at(owner as usize).set_unk_790(0);
    DaObjIggyWanwan::at(owner as usize).set_unk_794(8);

    let manager = platform::read_u32(0x8042_9D5C);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    if DaObjIggyWanwan::at(owner as usize).remaining() == 0 && DaObjIggyWanwan::at(owner as usize).unk_6ed() == 0 {
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, owner + DBaseActor::OFFSET_POS);
        abi_call4!(0x8019_7F00, manager, 0x562, position.as_mut_ptr() as u32, 0);
    } else {
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, owner + DBaseActor::OFFSET_POS);
        abi_call4!(0x8019_7F00, manager, 0x563, position.as_mut_ptr() as u32, 0);
    }
}

/// Binds the second animation set and switches the actor into state `1`.
///
/// # Original
/// - Ghidra: `FUN_8070d9e0` at `0x8070D9E0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d9e0_FUN_8070d9e0.c`
///
/// # Arguments
/// * `owner` - live sled actor; timer `+0x6E4`, countdown `+0x794`, state
///   `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`bind_chr_and_pat_anim_set_rate_8070cb50`] and [`select_ground_heights_8070cd30`], clears the countdown and sets the
/// state word to `1`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070cb50()` prints no argument and is forwarded the actor.
pub unsafe fn da_obj_iggy_wanwan_initialize_state_attack_end(owner: usize) {
    platform::in_frame(crate::platform::rel(0x8070_CB50u32), || bind_chr_and_pat_anim_set_rate_8070cb50(owner));
    DaObjIggyWanwan::at(owner as usize).set_step_speed(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    select_ground_heights_8070cd30(owner);
    DaObjIggyWanwan::at(owner as usize).set_unk_794(0);
    DActor::at(owner as usize).set_action_state(1);
}

/// Advances the sled's three-state landing sequence.
///
/// # Original
/// - Ghidra: `FUN_8070da40` at `0x8070DA40` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070da40_FUN_8070da40.c`
///
/// # Arguments
/// * `owner` - live sled actor; state `+0x360`, countdown `+0x794`, position
///   `+0xAC`, target height `+0x638`, flags `+0x6EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In state `1` binds the fourth animation set and moves to state `2`; in state
/// `2` picks the forward speed and enters state `3`; in state `3` steps the
/// shared helpers and reports one of two interface events.
///
/// # Safety
/// `owner` must be live and the interface at `+0x60` initialised.
///
/// # Confidence
/// high - the three states, every constant and both event pointers are literal.
pub unsafe fn da_obj_iggy_wanwan_execute_state_attack_end(owner: usize) {
    vmethod0(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x1C);
    vmethod0(owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x14);
    platform::in_frame(crate::platform::rel(0x8070_C410u32), || emit_bite_effect_8070c410(owner));
    platform::in_frame(crate::platform::rel(0x8070_C4F0u32), || play_sound_564_on_anim_frames_8070c4f0(owner));
    step_blend_byte_8070c6d0(owner);

    let state = DActor::at(owner as usize).action_state() as i32;
    if state == 1 {
        if DaObjIggyWanwan::at(owner as usize).unk_794() == 0 {
            platform::in_frame(crate::platform::rel(0x8070_CC40u32), || bind_chr_and_pat_anim_set_rate_8070cc40(owner));
            DaObjIggyWanwan::at(owner as usize).set_unk_794(0);
            DActor::at(owner as usize).set_action_state(2);
        }
    } else if state == 2 {
        if DaObjIggyWanwan::at(owner as usize).unk_794() == 0 {
            let mut speed = platform::read_f32(crate::platform::rel(0x807C_CA38));
            if platform::read_f32(crate::platform::rel(0x807C_C900))
                < DaObjIggyWanwan::at(owner as usize).x_bound() - DBaseActor::at(owner as usize).pos().x()
            {
                speed = platform::read_f32(crate::platform::rel(0x807C_C9A8));
            }
            let speed = platform::read_f32(crate::platform::rel(0x807C_C970)) * speed;
            DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C974))));
            DBaseActor::at(owner as usize).speed().set_x(speed);
            DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C978)));
            DActor::at(owner as usize).set_action_state(3);
        }
    } else if state == 3 {
        abi_call1!(0x8006_CDE0, owner);
        abi_call1!(0x8009_55F0, owner);
        if platform::in_frame(crate::platform::rel(0x8070_C340u32), || emit_landing_effect_8070c340(owner)) {
            if DaObjIggyWanwan::at(owner as usize).unk_6ec() == 0 {
                actor_method1(owner, 0xD4, crate::platform::rel(0x8082_F5F0));
            } else {
                actor_method1(owner, 0xD4, crate::platform::rel(0x8082_F6B0));
            }
        }
    }
}

/// Binds the fourth animation set with the doubled tilt and countdown `/3`.
///
/// # Original
/// - Ghidra: `FUN_8070dbd0` at `0x8070DBD0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070dbd0_FUN_8070dbd0.c`
///
/// # Arguments
/// * `owner` - live sled actor; countdown `+0x794`, tilt `+0x114`, flag
///   `+0x791`, timer `+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`bind_chr_and_pat_anim_set_rate_8070ca60`], clears the velocity pair and `+0x628`, scales the tilt
/// by `0x807CC97C` and sets `+0x791 = 3`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070ca60()` prints no argument and is forwarded the actor.
pub unsafe fn da_obj_iggy_wanwan_initialize_state_change_direction(owner: usize) {
    platform::in_frame(crate::platform::rel(0x8070_CA60u32), || bind_chr_and_pat_anim_set_rate_8070ca60(owner));
    DBaseActor::at(owner as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    DaObjIggyWanwan::at(owner as usize).set_unk_794(platform::read_f32(crate::platform::rel(0x807C_C944)) as i32 as u16);
    DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    DBaseActor::at(owner as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    DBaseActor::at(owner as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)) * platform::read_f32(crate::platform::rel(0x807C_C97C)));
    DaObjIggyWanwan::at(owner as usize).set_toggle(0);
    DaObjIggyWanwan::at(owner as usize).set_remaining(3);
}

/// Clears the sled's motion pair and reports sound `0x56E`.
///
/// # Original
/// - Ghidra: `FUN_8070e120` at `0x8070E120` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070e120_FUN_8070e120.c`
///
/// # Arguments
/// * `owner` - live sled actor; position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0xE8`/`+0xEC`/`+0xF0`/`+0x11C`, sets `+0x114 = -0x807CC968`,
/// clears `+0x628` and reports sound `0x56E`.
///
/// # Safety
/// `owner` must be live and the sound manager initialised.
///
/// # Confidence
/// high - every store, the conversion and the four sound arguments are literal.
pub unsafe fn da_obj_iggy_wanwan_initialize_state_grow(owner: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_C900));
    DBaseActor::at(owner as usize).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(zero));
    DBaseActor::at(owner as usize).speed().set_z(f32::from_bits(zero));
    DBaseActor::at(owner as usize).set_accel(f32::from_bits(zero));
    DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    DaObjIggyWanwan::at(owner as usize).set_toggle(0);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, owner + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x56E,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Runs the sled's three holders and emits the `Wm_ig_wanwanbig` bite idle.
///
/// # Original
/// - Ghidra: `FUN_8070e1b0` at `0x8070E1B0` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070e1b0_FUN_8070e1b0.c`
///
/// # Arguments
/// * `owner` - live sled actor; holders `+0x544`/`+0x5C0`/`+0x5F0`, radius
///   `+0xDC`, heading `+0x104`, hit flag `+0xEC`, effect object `+0x798`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the holders, runs [`start_witchcraft_effect_8070c600`], rescales `+0xDC..+0xE4` through
/// `0x8015F470`, writes the two globals at `0x80805664`/`0x80805668`, and
/// either reports the bite event or plays `Wm_ig_wanwanbig`.
///
/// # Safety
/// `owner` must be live, all three holders and the effect object initialised.
///
/// # Confidence
/// medium - every call and offset is literal; the shared scale pair
/// `0x807CCA10`/`0x807CCA3C` and the two globals keep `// unknown:` roles.
pub unsafe fn da_obj_iggy_wanwan_execute_state_grow(owner: usize) {
    vmethod0(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x1C);
    vmethod0(owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x14);
    vmethod0(owner + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM, 0x14);
    abi_call1!(0x8006_CDE0, owner);
    abi_call1!(0x8009_55F0, owner);
    crate::platform::call1(crate::platform::rel(0x8070_C600usize), owner as u32);

    let mut radius = crate::platform::GuestLocal::new([DBaseActor::at(owner as usize).scale().x()]);
    let scaled = call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_CA18)),
        platform::read_f32(crate::platform::rel(0x807C_C988)),
        radius.as_mut_ptr() as u32,
    );
    DBaseActor::at(owner as usize).scale().set_x(radius[0]);
    DBaseActor::at(owner as usize).scale().set_y(radius[0]);
    DBaseActor::at(owner as usize).scale().set_z(radius[0]);

    // observed 0x8070E274/0x8070E27C/0x8070E280: CA3C * (CA10 * radius).
    let spread = platform::read_f32(crate::platform::rel(0x807C_CA3C))
        * (platform::read_f32(crate::platform::rel(0x807C_CA10)) * radius[0]);
    platform::write_f32(crate::platform::rel(0x8080_5664), spread);
    platform::write_f32(crate::platform::rel(0x8080_5668), spread);

    abi_call3!(
        0x8008_C3E0,
        owner + DActor::OFFSET_CC,
        owner,
        crate::platform::rel(0x8080_565Cu32)
    );
    abi_call3!(
        0x8015_F4F0,
        owner + DBaseActor::OFFSET_ANGLE + 0x4,
        platform::read_u16(
            crate::platform::rel(0x807C_C910)
                + DaObjIggyWanwan::at(owner as usize).toggle() as usize * 2
        ) as i16 as i32 as u32,
        0x200
    );
    if DBaseActor::at(owner as usize).speed().y()
        < platform::read_f32(crate::platform::rel(0x807C_C900))
        && platform::in_frame(crate::platform::rel(0x8070_C340u32), || {
            emit_landing_effect_8070c340(owner)
        })
    {
        DaObjIggyWanwan::at(owner as usize)
            .set_toggle(DaObjIggyWanwan::at(owner as usize).toggle() ^ 1);
        DBaseActor::at(owner as usize)
            .speed()
            .set_y(f32::from_bits(platform::read_u32(crate::platform::rel(
                0x807C_C9E4,
            ))));
    }

    // observed 0x8070E250..268: `neg`/`or`/`rlwinm 1,31,31` is the MWCC
    // `!= 0` idiom (the helper returns 0 or 1), not the sign bit.
    if scaled != 0 {
        actor_method1(owner, 0xD4, crate::platform::rel(0x8082_F5B0));
    } else {
        abi_call2!(0x8016_A1A0, owner + DaObjIggyWanwan::OFFSET_MODEL, 0);
        let mut matrix = crate::platform::GuestLocal::new([0u32; 13]);
        abi_call3!(
            0x8016_8180,
            owner + DaObjIggyWanwan::OFFSET_MODEL,
            0,
            matrix.as_mut_ptr() as u32
        );
        let method = ptr_at((DaObjIggyWanwan::at(owner).effect_798() as usize) + 0xA4);
        abi_call4!(
            method,
            owner + DaObjIggyWanwan::OFFSET_EFFECT_798,
            crate::platform::rel(0x8080_56F8u32), // observed: "Wm_ig_wanwanbig"
            0,
            matrix.as_mut_ptr() as u32
        );
    }
}

/// Six-entry animation/digit selector for the cursor-position screen.
///
/// # Original
/// - Ghidra: `FUN_8070D1F0` at `0x8070D1F0` (1200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d1f0_FUN_8070d1f0.c`
///
/// # Arguments
/// * `this` - selector screen: selection index at `+0x628`, mode at `+0x6E0`,
///   direction at `+0x6DC`, locks at `+0x6EC`/`+0x6ED`/`+0x791`, angle at
///   `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs five helper bodies, the `+0x104` animation start, the two index-driven
/// `0x8015F4F0`/`0x8015F560` key tests of the six arms, the `%6` mode advance
/// and one of the `0x8082F630`/`0x8082F6B0` cells.
///
/// # Safety
/// `this` must be a live screen object with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - the `0x4330` ladder converts the constant 1024 through the scaled
/// table, all six arms land on the same tail, and the `%6` uses the
/// `0x2AAAAAAB` magic the export shows.
pub unsafe fn da_obj_iggy_wanwan_execute_state_attack_ready(this: usize) {
    vmethod0(this + DaObjIggyWanwan::OFFSET_MODEL, 0x1C);
    vmethod0(this + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x14);
    abi_call1!(crate::platform::rel(0x8070_C410), this);
    abi_call1!(crate::platform::rel(0x8070_C4F0), this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    abi_call1!(crate::platform::rel(0x8070_C6D0), this);

    let index = DaObjIggyWanwan::at(this as usize).toggle() as usize;
    abi_call3!(
        0x8015_F4F0,
        this + DBaseActor::OFFSET_ANGLE + 0x4,
        platform::read_u16(crate::platform::rel(0x807C_C910) + index * 2) as i16 as i32,
        0x200
    );

    if DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && abi_call1!(crate::platform::rel(0x8070_C340), this) != 0
    {
        DaObjIggyWanwan::at(this as usize).set_toggle(DaObjIggyWanwan::at(this as usize).toggle() ^ 1);
        DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_C9E4)));
    }

    // observed: 1024.0 through the `0x4330` ladder, scaled by 1.5 or 2.0.
    let mut duration: i32 = 0x400;
    if DaObjIggyWanwan::at(this as usize).unk_6ed() != 0 {
        duration = (1024.0f32 * platform::read_f32(crate::platform::rel(0x807C_C924))) as i32 as i16 as i32;
    }
    if DaObjIggyWanwan::at(this as usize).remaining() != 0 {
        duration = (1024.0f32 * platform::read_f32(crate::platform::rel(0x807C_C97C))) as i32 as i16 as i32;
    }

    let direction = (DaObjIggyWanwan::at(this as usize).lane() as u32) as usize;
    let mode = (DaObjIggyWanwan::at(this as usize).cell() as u32);
    let mut pressed = 0u32;
    if mode == 0 {
        if direction == 0 {
            let a = abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, duration);
            let b = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908)) as i16 as i32,
                duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE,
                platform::read_u16(crate::platform::rel(0x807C_C90C) + direction * 2) as i16 as i32,
                duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908) + direction * 2) as i16 as i32,
                duration
            );
            pressed = a & b;
        }
    } else if mode == 1 {
        pressed = 1;
    } else if mode == 2 {
        if direction == 0 {
            let a = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE,
                platform::read_u16(crate::platform::rel(0x807C_C90E)) as i16 as i32,
                duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908)) as i16 as i32,
                duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, duration);
            let b = abi_call3!(
                0x8015_F560,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908) + direction * 2) as i16 as i32,
                -duration
            );
            pressed = a & b;
        }
    } else if mode == 3 {
        if direction == 0 {
            let a = abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, duration);
            let b = abi_call3!(
                0x8015_F560,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908) + (1 - direction) * 2) as i16 as i32,
                -duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(
                0x8015_F560,
                this + DBaseActor::OFFSET_ANGLE,
                platform::read_u16(crate::platform::rel(0x807C_C90C) + (1 - direction) * 2) as i16 as i32,
                -duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908) + direction * 2) as i16 as i32,
                duration
            );
            pressed = a & b;
        }
    } else if mode == 4 {
        pressed = 1;
    } else if mode == 5 {
        if direction == 0 {
            let a = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE,
                platform::read_u16(crate::platform::rel(0x807C_C90C)) as i16 as i32,
                duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908)) as i16 as i32,
                duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, duration);
            let b = abi_call3!(
                0x8015_F4F0,
                this + DBaseActor::OFFSET_ANGLE + 0x2,
                platform::read_u16(crate::platform::rel(0x807C_C908) + (1 - direction) * 2) as i16 as i32,
                duration
            );
            pressed = a & b;
        }
    }

    if DaObjIggyWanwan::at(this as usize).unk_6ec() == 0 {
        if DaObjIggyWanwan::at(this as usize).unk_794() == 0 && pressed != 0 {
            let current = DaObjIggyWanwan::at(this as usize).cell();
            let next = if direction == 0 {
                (current + 1) % 6
            } else {
                (current + 5) % 6
            };
            DaObjIggyWanwan::at(this as usize).set_cell(next as i32);
            DBaseActor::at(this as usize).angle().set_z((0x200) as i16);
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_F630));
        }
    } else {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_F6B0));
    }
}

/// Updates the fade byte, the direction flip and the six-way arm pose table.
///
/// # Original
/// - Ghidra: `FUN_8070dc70` at `0x8070DC70` (1196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070dc70_FUN_8070dc70.c`
///
/// # Arguments
/// * `this` - actor: matrix `+0x544`, view `+0x5C0`, fade byte `+0x792`,
///   direction `+0x6DC`, arm index `+0x6E0`, gate halfword `+0x794`, side word
///   `+0x628`, vertical speed `+0xEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes virtual `+0x1C` on `+0x544` and `+0x14` on `+0x5C0`, runs four
/// REL-local updates, advances or saturates the fade byte `+0x792`, writes the
/// two angle words at `+0x100`/`+0x102` from the `s16` tables at `0x807CC908` /
/// `0x807CC90C`, and when `+0x794` is exactly zero flips `+0x6DC`, steps
/// `+0x6E0` by `+1` or `+5` modulo six and posts `0x8082F630` through virtual
/// `+0xD4`.
///
/// # Safety
/// `this` must be a live actor whose `+0x544`/`+0x5C0` blocks and `+0x60` owner
/// hold valid vtables.
///
/// # Confidence
/// high - every arm of the export's six-way switch is reproduced literally,
/// including the arms that call `0x8015F560` (`F560`, mirroring) for the
/// *positive* direction; `T90C`/`T908` are the tables at `0x807CC90C` /
/// `0x807CC908`.
pub unsafe fn da_obj_iggy_wanwan_execute_state_change_direction(this: usize) {
    vmethod0(this + DaObjIggyWanwan::OFFSET_MODEL, 0x1C);
    vmethod0(this + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x14);
    abi_call1!(crate::platform::rel(0x8070_C410), this);
    abi_call1!(crate::platform::rel(0x8070_C4F0), this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    // observed: `lbz`/`cmpwi 253`/`bge` - the byte is zero-extended, so the test
    // is an unsigned `< 0xFD`.
    let fade = DaObjIggyWanwan::at(this as usize).fade();
    if fade < 0xFD {
        DaObjIggyWanwan::at(this as usize).set_fade(fade.wrapping_add(2));
        abi_call2!(crate::platform::rel(0x8070_C590), this, 0);
    } else {
        DaObjIggyWanwan::at(this as usize).set_fade(0xFF);
        abi_call2!(crate::platform::rel(0x8070_C590), this, 1);
    }

    // observed: `lhax` from 0x807CC910 with index `side * 2`; the table holds
    // {0x1800, -0x1800}.
    let side = DaObjIggyWanwan::at(this as usize).toggle() as i32;
    abi_call3!(
        0x8015_F4F0,
        this + DBaseActor::OFFSET_ANGLE + 0x4,
        s16_table(crate::platform::rel(0x807C_C910), side) as u32,
        0x200
    );

    if DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && abi_call1!(crate::platform::rel(0x8070_C340), this) != 0
    {
        DaObjIggyWanwan::at(this as usize).set_toggle(DaObjIggyWanwan::at(this as usize).toggle() ^ 1);
        DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9E4))));
    }

    let state = DaObjIggyWanwan::at(this as usize).cell();
    let dir = DaObjIggyWanwan::at(this as usize).lane();
    // observed: `subfic r0,r0,1` for the mirrored table index.
    let other = 1 - dir;
    match state {
        0 => {
            if dir == 0 {
                // observed: the element at 0x807CC90E is T90C[1].
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE,
                    s16_table(crate::platform::rel(0x807C_C90E), 0) as u32,
                    200
                );
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    200
                );
            }
        }
        1 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    200
                );
            }
        }
        2 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE,
                    s16_table(crate::platform::rel(0x807C_C90C), dir) as u32,
                    200
                );
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            }
        }
        3 => {
            if dir == 0 {
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE,
                    s16_table(crate::platform::rel(0x807C_C90C), dir) as u32,
                    0xFFFF_FF38
                );
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    200
                );
            }
        }
        4 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    200
                );
            } else {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    0xFFFF_FF38
                );
            }
        }
        5 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    200
                );
            } else {
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE,
                    s16_table(crate::platform::rel(0x807C_C90C), other) as u32,
                    0xFFFF_FF38
                );
                abi_call3!(
                    0x8015_F560,
                    this + DBaseActor::OFFSET_ANGLE + 0x2,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            }
        }
        _ => {}
    }

    // observed: `lhz r0,1940(r30)` / `cmpwi cr0,r0,0` / `bne` - a plain
    // equality test on the halfword, not a sign test.
    if DaObjIggyWanwan::at(this as usize).unk_794() == 0 {
        DaObjIggyWanwan::at(this as usize).set_unk_6ec(0);
        let next_dir = (DaObjIggyWanwan::at(this as usize).lane() as u32) ^ 1;
        DaObjIggyWanwan::at(this as usize).set_lane((next_dir) as i32);
        DBaseActor::at(this as usize).angle().set_z((0x200) as i16);
        // observed: 0x8070E094..0x8070E0E4 is the signed `% 6` magic
        // (`0x2AAAAAAB` + `mulhw`), which is Rust's `%` on `i32`.
        let step = if next_dir == 0 { 1 } else { 5 };
        DaObjIggyWanwan::at(this as usize).set_cell((((DaObjIggyWanwan::at(this as usize).cell()) + step) % 6) as i32);
        let method = actor_method(this, 0xD4);
        abi_call2!(method, this, crate::platform::rel(0x8082_F630u32));
    }
}

/// Advances the carried-object trail actor by one step along its cell path.
///
/// The body refreshes the `+0x544` matrix and the `+0x5C0` view, ramps the speed
/// at `+0x6E4` (1.0, or 1.0 * 1.5 with the `+0x6ED` flag) up to 10.0, builds the
/// contact vector at `+0xE8` from the current cell, normalises it, advances the
/// position and snaps back to the cell when the remaining distance is below 10.0.
///
/// # Original
/// - Ghidra: `FUN_8070d790` at `0x8070D790` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d790_FUN_8070d790.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC..+0xB4`, direction `+0xE8..+0xF0`, speed
///   `+0x6E4`, per-frame delta `+0x6E8`, lane `+0x6DC`, cell `+0x6E0`, cells at
///   `+0x6F8 + 0x48*lane + 0x0C*cell`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x1C` on `+0x544`, `+0x14` on `+0x5C0`, virtual `+0xD4` with
/// `0x8082F670` when it snaps back, and calls `0x8070C6D0`, `0x80170980` and
/// `0x801C14C0`.
///
/// # Safety
/// `this` must be a live actor with initialised `+0x544`/`+0x5C0` blocks.
///
/// # Confidence
/// high - every guard, store and constant is in the instruction stream.
pub unsafe fn da_obj_iggy_wanwan_execute_state_attack(this: usize) {
    vmethod0(this + DaObjIggyWanwan::OFFSET_MODEL, 0x1C);
    vmethod0(this + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x14);
    abi_call1!(crate::platform::rel(0x8070_C6D0), this);

    if DaObjIggyWanwan::at(this as usize).unk_794() == 0 {
        DaObjIggyWanwan::at(this as usize).set_unk_790(1);
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_C92C)); // 1.0
    let speed = if DaObjIggyWanwan::at(this as usize).unk_6ed() == 0 {
        DaObjIggyWanwan::at(this as usize).step_speed() + one
    } else {
        DaObjIggyWanwan::at(this as usize).step_speed() + one * platform::read_f32(crate::platform::rel(0x807C_C924)) // 1.5
    };
    let limit = platform::read_f32(crate::platform::rel(0x807C_C928)); // 10.0
    DaObjIggyWanwan::at(this as usize).set_step_speed(if speed > limit { limit } else { speed });

    let lane = (DaObjIggyWanwan::at(this as usize).lane()) as usize;
    let cell = (DaObjIggyWanwan::at(this as usize).cell()) as usize;
    let base = this + lane * 0x48 + cell * 0x0C;
    let dx = platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_6F8) - DBaseActor::at(this as usize).pos().x();
    let dy = platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_6FC) - DBaseActor::at(this as usize).pos().y();
    let dz = platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_700) - DBaseActor::at(this as usize).pos().z();
    DBaseActor::at(this as usize).speed().set_x(dx);
    DBaseActor::at(this as usize).speed().set_y(dy);
    DBaseActor::at(this as usize).speed().set_z(dz);
    abi_call1!(0x8017_0980, this + DBaseActor::OFFSET_SPEED);

    let speed = DaObjIggyWanwan::at(this as usize).step_speed();
    let step_x = DBaseActor::at(this as usize).speed().x() * speed;
    let step_y = DBaseActor::at(this as usize).speed().y() * speed;
    let step_z = DBaseActor::at(this as usize).speed().z() * speed;
    let x = DBaseActor::at(this as usize).pos().x() + step_x;
    let y = DBaseActor::at(this as usize).pos().y() + step_y;
    let z = DBaseActor::at(this as usize).pos().z() + step_z;
    DBaseActor::at(this as usize).pos().set_x(x);
    DBaseActor::at(this as usize).pos().set_y(y);
    DBaseActor::at(this as usize).pos().set_z(z);

    let base = this + lane * 0x48 + cell * 0x0C;
    let delta = crate::platform::GuestLocal::new( [
        platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_6F8) - x,
        platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_6FC) - y,
        platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_700) - z,
    ]);
    if call_f32_1(0x801C_14C0, ((delta.as_ptr() as *const [f32; 3])) as u32) < limit {
        DBaseActor::at(this as usize).pos().set_x(platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_6F8));
        DBaseActor::at(this as usize).pos().set_y(platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_6FC));
        DBaseActor::at(this as usize).pos().set_z(platform::read_f32(base + DaObjIggyWanwan::OFFSET_UNK_700));
        abi_call2!(
            actor_method(this, 0xD4),
            this,
            crate::platform::rel(0x8082_F670u32)
        );
    }

    let grown = DaObjIggyWanwan::at(this as usize).scale_growth() + platform::read_f32(crate::platform::rel(0x807C_C950)); // 0.2
    let ceiling = platform::read_f32(crate::platform::rel(0x807C_C94C)); // 0.5
    DaObjIggyWanwan::at(this as usize).set_scale_growth(if grown > ceiling { ceiling } else { grown });
}


/// Allocates `0xB18` bytes and constructs the large actor whose class vtable is
/// `0x80805710`.
///
/// The body builds two `0x8016A5E0` blocks at `+0x5C0` and `+0x5F0`, an
/// interface group at `+0x69C`, a `0x802DC9A0` callback table at `+0x6F8`, and
/// three `0x802D7AA0` tag blocks at `+0x798`, `+0x8C0` and `+0x9E8`.
///
/// # Original
/// `FUN_8070B0A0`, `0x8070B0A0`, 536 bytes,
/// `work/ghidra/rel-d_basesNP/export/8070b0a0_FUN_8070b0a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the object is not returned.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80094E80`, `0x80069020` twice, `0x80169CD0`,
/// `0x80168D10`, `0x8016A5E0` twice, `0x8015FC90`, `0x802DC9A0`,
/// `0x802D7AA0` three times; writes `+0x60`, `+0x524..+0x6B4`,
/// `+0x798..+0xB0C`.
///
/// # Safety
/// The allocator, `0x80094E80` and the NW4R constructors must be initialised.
///
/// # Confidence
/// high - every call, branch-free store and constant is explicit; the class
/// identity is `// unknown:`.
pub unsafe fn da_obj_iggy_wanwan_c_class_init() -> usize {
    // observed: 0x802DCD74 is a compiler save/restore helper; omitted.
    // unknown: 0x801628C0 is the shared heap allocator used by this family.
    let object = abi_call1!(0x8016_28C0, 0xB18) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DaObjIggyWanwan::OFFSET_VPTR, crate::platform::rel(0x8080_5710));
        abi_call1!(0x8006_9020, object + DaObjIggyWanwan::OFFSET_ALLOCATOR_524);
        DaObjIggyWanwan::at(object).set_res_file(0);
        abi_call1!(0x8016_9CD0, object + DaObjIggyWanwan::OFFSET_MODEL);
        abi_call1!(0x8016_8D10, object + DaObjIggyWanwan::OFFSET_CHR_ANIM);
        platform::write_u32(object + DaObjIggyWanwan::OFFSET_CHR_ANIM, crate::platform::rel(0x807E_3E98));
        DaObjIggyWanwan::at(object).set_tex_pat_res(0);
        platform::write_u32(object + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x8032_95D8);
        DaObjIggyWanwan::at(object).set_unk_5c4(0);
        DaObjIggyWanwan::at(object).set_unk_5c8(0);
        abi_call1!(0x8016_A5E0, object + DaObjIggyWanwan::OFFSET_ALLOCATOR_5CC);
        platform::write_u32(object + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM, 0x8032_9548);

        DaObjIggyWanwan::at(object).set_unk_5e8(0);
        DaObjIggyWanwan::at(object).set_tex_srt_res(0);
        platform::write_u32(object + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM, 0x8032_95D8);
        DaObjIggyWanwan::at(object).set_unk_5f4(0);
        DaObjIggyWanwan::at(object).set_unk_5f8(0);
        abi_call1!(0x8016_A5E0, object + DaObjIggyWanwan::OFFSET_ALLOCATOR_5FC);
        platform::write_u32(object + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM, 0x8032_9578);

        let colour = platform::read_u32(crate::platform::rel(0x807C_C900));
        DaObjIggyWanwan::at(object).set_unk_618(0);
        DaObjIggyWanwan::at(object).set_unk_620(0);
        DaObjIggyWanwan::at(object).set_unk_624(0);
        DaObjIggyWanwan::at(object).set_x_bound(f32::from_bits(colour));
        DaObjIggyWanwan::at(object).set_unk_63c(colour);
        DaObjIggyWanwan::at(object).set_unk_640(colour);

        abi_call1!(0x8006_9020, object + DaObjIggyWanwan::OFFSET_ALLOCATOR_674);
        DaObjIggyWanwan::at(object).set_unk_690(0);
        DaObjIggyWanwan::at(object).set_unk_694(0);
        DaObjIggyWanwan::at(object).set_unk_698(object as u32);
        DaObjIggyWanwan::at(object).set_unk_69c(crate::platform::rel(0x8080_59C0));
        DaObjIggyWanwan::at(object).set_unk_6a0(crate::platform::rel(0x807D_1018));
        DaObjIggyWanwan::at(object).set_unk_6a4(crate::platform::rel(0x8080_59F0));
        DaObjIggyWanwan::at(object).set_unk_6a8(crate::platform::rel(0x8080_5A08));
        DaObjIggyWanwan::at(object).set_unk_6ac((object + DaObjIggyWanwan::OFFSET_ALLOCATOR_674) as u32);
        DaObjIggyWanwan::at(object).set_unk_6b0(0);
        abi_call4!(
            0x8015_FC90,
            object + DaObjIggyWanwan::OFFSET_UNK_6B4,
            object + DaObjIggyWanwan::OFFSET_UNK_6A0,
            object + DaObjIggyWanwan::OFFSET_UNK_6A4,
            0x8037_7A04
        );
        DaObjIggyWanwan::at(object).set_unk_69c(crate::platform::rel(0x8080_5990));
        // unknown: 0x802DC9A0 builds a callback table (stride 0xC, 0xC entries).
        abi_call5!(
            0x802D_C9A0,
            object + DaObjIggyWanwan::OFFSET_UNK_6F8,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0xC,
            0xC
        );

        abi_call1!(0x802D_7AA0, object + DaObjIggyWanwan::OFFSET_EFFECT_798);
        DaObjIggyWanwan::at(object).set_unk_8ac(0);
        DaObjIggyWanwan::at(object).set_unk_8b0(0);
        DaObjIggyWanwan::at(object).set_unk_8b4(0);
        DaObjIggyWanwan::at(object).set_unk_8b5(0);
        DaObjIggyWanwan::at(object).set_unk_8b8(0);
        DaObjIggyWanwan::at(object).set_unk_8bc(0);
        DaObjIggyWanwan::at(object).set_effect_798(0x8031_0ED8);

        abi_call1!(0x802D_7AA0, object + DaObjIggyWanwan::OFFSET_EFFECT_8C0);
        DaObjIggyWanwan::at(object).set_unk_9d4(0);
        DaObjIggyWanwan::at(object).set_unk_9d8(0);
        DaObjIggyWanwan::at(object).set_unk_9dc(0);
        DaObjIggyWanwan::at(object).set_unk_9dd(0);
        DaObjIggyWanwan::at(object).set_unk_9e0(0);
        DaObjIggyWanwan::at(object).set_unk_9e4(0);
        DaObjIggyWanwan::at(object).set_effect_8c0(0x8031_0ED8);

        abi_call1!(0x802D_7AA0, object + DaObjIggyWanwan::OFFSET_EFFECT_9E8);
        DaObjIggyWanwan::at(object).set_unk_afc(0);
        DaObjIggyWanwan::at(object).set_unk_b00(0);
        DaObjIggyWanwan::at(object).set_unk_b04(0);
        DaObjIggyWanwan::at(object).set_unk_b05(0);
        DaObjIggyWanwan::at(object).set_unk_b08(0);
        DaObjIggyWanwan::at(object).set_unk_b0c(0);
        DaObjIggyWanwan::at(object).set_effect_9e8(0x8031_0ED8);
    }
    // observed: 0x802DCDC0 is a compiler save/restore thunk; omitted.
    object // r3: the new actor, or 0 (`mr r3,r29`)
}

/// Loads `g3d/wanwan_boss_iggy.brres` and its body parts.
///
/// # Original
/// `FUN_8070B7F0`, `0x8070B7F0`, 444 bytes,
/// `work/ghidra/rel-d_basesNP/export/8070b7f0_FUN_8070b7f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Iggy's chain-chomp object; accessor `+0x524`, resource
///   `+0x540`, model `+0x544`, animation `+0x584`, number `+0x5C0`, magic
///   `+0x5F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES (the export adds `+3` to the string symbol, so the literal
/// used here is `0x80805680`), binds `wanwan_boss_iggy`, attaches the
/// unnamed clip at `0x808056B0`, the number animation and `magic_body`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - all names and offsets are explicit.
pub unsafe fn load_wanwan_model_8070b7f0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjIggyWanwan::OFFSET_ALLOCATOR_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // observed: the C passes `s_YPg3d_..._8080567d + 3`; the effective string
    // address is 0x80805680.
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_569Cu32),
        crate::platform::rel(0x8080_5680u32)
    );
    DaObjIggyWanwan::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_569Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaObjIggyWanwan::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaObjIggyWanwan::OFFSET_ALLOCATOR_524,
        0x123,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + DaObjIggyWanwan::OFFSET_MODEL);

    let clip = abi_call2!(0x8023_A0B0, actor + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32));
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        clip_model.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DaObjIggyWanwan::OFFSET_ALLOCATOR_524,
        0
    );

    let number = abi_call2!(0x8023_A200, actor + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32));
    DaObjIggyWanwan::at(actor).set_tex_pat_res(number);
    let mut number_model = crate::platform::GuestLocal::new( [model]);
    let mut number_source = crate::platform::GuestLocal::new( [number]);
    abi_call6!(
        0x8016_6830,
        actor + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        number_model.as_mut_ptr() as u32,
        number_source.as_mut_ptr() as u32,
        actor + DaObjIggyWanwan::OFFSET_ALLOCATOR_524,
        0,
        1
    );
    let mut number_slot = crate::platform::GuestLocal::new( [DaObjIggyWanwan::at(actor).tex_pat_res()]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        actor + DaObjIggyWanwan::OFFSET_MODEL,
        number_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (actor + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);

    let magic = abi_call2!(0x8023_A270, actor + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B8u32));
    DaObjIggyWanwan::at(actor).set_tex_srt_res(magic);
    let mut magic_model = crate::platform::GuestLocal::new( [model]);
    let mut magic_source = crate::platform::GuestLocal::new( [magic]);
    abi_call6!(
        0x8016_7420,
        actor + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaObjIggyWanwan::OFFSET_ALLOCATOR_524,
        0,
        1
    );
    let mut magic_slot = crate::platform::GuestLocal::new( [DaObjIggyWanwan::at(actor).tex_srt_res()]);
    abi_call5!(
        0x8016_7800,
        actor + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM,
        actor + DaObjIggyWanwan::OFFSET_MODEL,
        magic_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (actor + DaObjIggyWanwan::OFFSET_TEX_SRT_ANIM) as u32);
    abi_call1!(0x8006_90E0, actor + DaObjIggyWanwan::OFFSET_ALLOCATOR_524);
}

/// Frees a sled sub-object; identical shape to the other registered releases.
///
/// # Original
/// - Ghidra: `FUN_8070b300` at `0x8070B300` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b300_FUN_8070b300.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - positive to release the object storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280` for `free > 0`.
///
/// # Safety
/// `object` must be null or a live object.
///
/// # Confidence
/// medium - the guard and the free test are literal, but the export prints
/// `0x802B9280` with no argument and the `object` receiver is supplied here.
pub unsafe fn free_when_flagged_8070b300(object: usize, free: i32) -> usize {
    if object != 0 && 0 < free {
        // observed: the export drops the free argument.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Releases the `+0x18` member of a sled sub-object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8070b340` at `0x8070B340` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b340_FUN_8070b340.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - positive to release the object storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0` on `+0x18` and, for `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object.
///
/// # Confidence
/// high - the guard, the member release and the signed free test are literal.
pub unsafe fn destroy_member_object_8070b340(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if 0 < free {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Second instantiation of [`destroy_member_object_8070b340`]; the byte stream is identical.
///
/// # Original
/// - Ghidra: `FUN_8070b3a0` at `0x8070B3A0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b3a0_FUN_8070b3a0.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - positive to release the object storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0` on `+0x18` and, for `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object.
///
/// # Confidence
/// high - the body matches [`destroy_member_object_8070b340`] store for store.
pub unsafe fn destroy_member_object_8070b3a0(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if 0 < free {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Refreshes the colour of the three sled rail slots and returns `1`.
///
/// Steps the rail-effect interface at `+0x674`, ticks the holder at `+0x544`
/// unless the actor is in mode `2`, copies the three per-slot colours with the
/// shared alpha byte `+0x792` forced into the first channel, and writes the
/// two-channel record at index `0` with the alpha byte `+0x61C`.
///
/// # Original
/// - Ghidra: `FUN_8070bad0` at `0x8070BAD0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070bad0_FUN_8070bad0.c`
///
/// # Arguments
/// * `owner` - live sled actor; mode byte `+0x36C`, interface `+0x674`,
///   holder `+0x544`, alpha bytes `+0x61C`/`+0x792`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Six colour-buffer calls and one holder tick.
///
/// # Safety
/// `owner` must be live and both interfaces initialised.
///
/// # Confidence
/// medium - the loops and the two `CONCAT` patches are literal; the channel
/// meaning of the patched byte is `// inferred:` from the alpha-copy shape.
pub unsafe fn update_model_colors_8070bad0(owner: usize) -> u32 {
    abi_call1!(0x800B_91D0, owner + DaObjIggyWanwan::OFFSET_ALLOCATOR_674);
    if DActor::at(owner as usize).unk_36c() != 2 {
        vmethod0(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x14);
    }

    let mut slot = 0usize;
    while slot < 2 {
        let mut colour = crate::platform::GuestLocal::new( [0u8; 4]);
        abi_call4!(
            0x8000_D5B0,
            colour.as_mut_ptr() as u32,
            owner + DaObjIggyWanwan::OFFSET_MODEL,
            slot,
            3
        );
        // observed: CONCAT13 patches the first byte of the big-endian word.
        colour[0] = DaObjIggyWanwan::at(owner as usize).fade();
        abi_call5!(
            0x8016_8880,
            owner + DaObjIggyWanwan::OFFSET_MODEL,
            slot,
            3,
            colour.as_ptr() as u32,
            0
        );
        slot += 1;
    }

    let mut record = crate::platform::GuestLocal::new( [0u8; 4]);
    abi_call4!(0x8000_D5B0, record.as_mut_ptr() as u32, owner + DaObjIggyWanwan::OFFSET_MODEL, 0, 2);
    // observed: CONCAT31 patches the last byte of the big-endian word.
    record[3] = DaObjIggyWanwan::at(owner as usize).unk_61c();
    abi_call5!(
        0x8016_8880,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        0,
        2,
        record.as_ptr() as u32,
        0
    );
    1
}

/// Rebuilds the sled transform from the *adjusted* position and angle triple.
///
/// Samples the position `+0xAC..+0xB4` and the angles `+0x100..+0x104` into a
/// local block, runs the placement helper `0x80064AF0` over them, rebuilds the
/// `+0x7C` matrix, applies the three angles, pushes the matrix and the scale
/// `+0xDC + 0x6E8` into the holder at `+0x544` and commits the frame.
///
/// # Original
/// - Ghidra: `FUN_8070bce0` at `0x8070BCE0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070bce0_FUN_8070bce0.c`
///
/// # Arguments
/// * `owner` - live sled actor; position `+0xAC`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, holder `+0x544`, scale `+0xDC`, offset `+0x6E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix and the holder transform.
///
/// # Safety
/// `owner` must be live with writable matrix and holder storage.
///
/// # Confidence
/// high - the placement helper, the three angle setters and the uniform scale
/// triple are all literal.
pub unsafe fn rebuild_adjusted_transform_8070bce0(owner: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(owner).pos().x(),
        DBaseActor::at(owner).pos().y(),
        DBaseActor::at(owner).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(owner).angle().x() as u16),
        (DBaseActor::at(owner).angle().y() as u16),
        (DBaseActor::at(owner).angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (owner + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, owner + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, owner + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, owner + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, owner + DaObjIggyWanwan::OFFSET_MODEL, owner + DBaseActor::OFFSET_MATRIX);
    let scale = DBaseActor::at(owner).scale().x() + DaObjIggyWanwan::at(owner).scale_growth();
    let uniform = crate::platform::GuestLocal::new( [scale; 3]);
    abi_call2!(0x8016_A150, owner + DaObjIggyWanwan::OFFSET_MODEL, uniform.as_ptr() as u32);
    abi_call2!(0x8016_A1A0, owner + DaObjIggyWanwan::OFFSET_MODEL, 0);
}

/// Recomputes the sled's model-space reference point and rotation axis.
///
/// Rebuilds the holder transform at `+0x544`, samples it into the 52-byte block
/// at `+0x650`, then rotates the local axis `(-0x807CC934, 0x807CC900,
/// 0x807CC900)` by that matrix into `+0x638`.
///
/// # Original
/// - Ghidra: `FUN_8070bde0` at `0x8070BDE0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070bde0_FUN_8070bde0.c`
///
/// # Arguments
/// * `owner` - live sled actor; holder `+0x544`, transform `+0x650`, axis
///   `+0x638`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 52-byte block at `+0x650` and the axis at `+0x638`.
///
/// # Safety
/// `owner` must be live and the holder initialised.
///
/// # Confidence
/// medium - the three calls are literal; the axis constants are read from
/// `.sdata` because their values are not printed, and the role of the vector is
/// `// inferred:` from the rotate call.
pub unsafe fn compute_reference_axis_8070bde0(owner: usize) {
    abi_call1!(0x8016_8400, owner + DaObjIggyWanwan::OFFSET_MODEL);

    let mut transform = crate::platform::GuestLocal::new( [0u8; 52]);
    abi_call3!(
        0x8016_8180,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        0,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_F130, transform.as_mut_ptr() as u32, owner + DaObjIggyWanwan::OFFSET_UNK_650);

    let axis = crate::platform::GuestLocal::new( [
        -platform::read_f32(crate::platform::rel(0x807C_C934)),
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        platform::read_f32(crate::platform::rel(0x807C_C900)),
    ]);
    abi_call3!(
        0x801C_1160,
        transform.as_mut_ptr() as u32,
        axis.as_ptr() as u32,
        owner + DaObjIggyWanwan::OFFSET_X_BOUND
    );
}

/// Drops the sled's current target once its reach step reports completion.
///
/// # Original
/// - Ghidra: `FUN_8070be60` at `0x8070BE60` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070be60_FUN_8070be60.c`
///
/// # Arguments
/// * `owner` - live sled actor; target pointer `+0x620`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x620` when [`step_angle_y_to_limit_8070beb0`] reports the limit was reached.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// medium - the guard and the clear are literal; the export prints
/// `FUN_8070beb0()` without its argument, which is supplied here.
pub unsafe fn clear_flag_620_when_angle_step_done_8070be60(owner: usize) {
    if DaObjIggyWanwan::at(owner).unk_620() != 0 && platform::in_frame(crate::platform::rel(0x8070_BEB0u32), || step_angle_y_to_limit_8070beb0(owner)) {
        DaObjIggyWanwan::at(owner).set_unk_620(0);
    }
}

/// Raises the sled until it reaches its recorded height limit.
///
/// Adds the vertical increment `0x807CC9DC` to `+0xB4` and the per-variant
/// halfword step from the `0x807CC904` table (indexed by the byte at `+0x348`)
/// to `+0x102`, then compares the wrapped angle against the per-variant limit in
/// the `0x807CC908` table. When the limit is reached it snaps both fields.
///
/// # Original
/// - Ghidra: `FUN_8070beb0` at `0x8070BEB0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070beb0_FUN_8070beb0.c`
///
/// # Arguments
/// * `owner` - live sled actor; variant byte `+0x348`, angle `+0x102`, height
///   `+0xB4`.
///
/// # Returns
/// `true` when the limit was reached and the fields were snapped.
///
/// # Side effects
/// Writes `+0x102` and `+0xB4`; the snap writes `0x807CC9CC` into `+0xB4`.
///
/// # Safety
/// `owner` must be live and the two tables readable.
///
/// # Confidence
/// medium - every constant and both tables are literal; `0x802DE514` is
/// `// inferred:` to be the halfword angle wrapper from the compare-then-snap
/// shape, and the physical unit of the per-variant values is `// unknown:`.
pub unsafe fn step_angle_y_to_limit_8070beb0(owner: usize) -> bool {
    let index = DActor::at(owner).facing() as usize;
    let step = platform::read_u16(crate::platform::rel(0x807C_C904) + index * 2) as i16;
    let limit = platform::read_u16(crate::platform::rel(0x807C_C908) + index * 2) as i16;

    let height = DBaseActor::at(owner).pos().z() + platform::read_f32(crate::platform::rel(0x807C_C9DC));
    let angle = ((DBaseActor::at(owner).angle().y() as u16) as i16).wrapping_add(step);
    DBaseActor::at(owner).angle().set_y((angle as u16) as i16);
    DBaseActor::at(owner).pos().set_z(height);

    let wrapped_angle = abi_call1!(0x802D_E514, angle as i32 as u32) as u16 as i16;
    let wrapped_limit = abi_call1!(0x802D_E514, limit as i32 as u32) as u16 as i16;
    let reached = wrapped_limit <= wrapped_angle;
    if reached {
        DBaseActor::at(owner).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9CC))));
        DBaseActor::at(owner).angle().set_y((limit as u16) as i16);
    }
    reached
}

/// Binds the sled's motion model and completes the clip/scale setup.
///
/// # Original
/// - Ghidra: `FUN_8070c060` at `0x8070C060` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c060_FUN_8070c060.c`
///
/// # Arguments
/// * `owner` - live sled actor; model holder `+0x540`, animation holder
///   `+0x544`, clip `+0x584`, cached model `+0x5BC`, secondary clip `+0x5C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Replaces the model, the clip and the secondary clip, and ticks the holder.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - the sequence, the `0x808056B0` model name and every scale constant
/// are literal.
pub unsafe fn bind_motion_model_8070c060(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    DaObjIggyWanwan::at(owner as usize).set_tex_pat_res(model[0]);
    abi_call5!(
        0x8016_6BD0,
        owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
}

/// Emits the `Wm_en_landsmoke` landing effect when the sled touches down.
///
/// Tests `+0xB0 - radius <= +0x788`, where the radius is the scaled height
/// `0x807CCA10 * +0xDC`. On contact it snaps `+0xB0`, builds the effect position
/// and a size triple scaled by `+0xDC / 0x807CCA18`, and emits the effect.
///
/// # Original
/// - Ghidra: `FUN_8070c340` at `0x8070C340` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c340_FUN_8070c340.c`
///
/// # Arguments
/// * `owner` - live sled actor; position `+0xAC`, height `+0xB0`, radius source
///   `+0xDC`, ground limit `+0x788`.
///
/// # Returns
/// `true` when the ground contact test succeeded.
///
/// # Side effects
/// On contact writes `+0xB0` and emits `Wm_en_landsmoke` (`0x808056C8`).
///
/// # Safety
/// `owner` must be live and the effect system initialised.
///
/// # Confidence
/// medium - the test, the snap and the five-argument emit are literal; the
/// three `.sdata` floats are unnamed, so their units are `// inferred:`.
pub unsafe fn emit_landing_effect_8070c340(owner: usize) -> bool {
    let radius = platform::read_f32(crate::platform::rel(0x807C_CA10)) * DBaseActor::at(owner).scale().x();
    let limit = DaObjIggyWanwan::at(owner).floor_y();
    let contact = DBaseActor::at(owner).pos().y() - radius <= limit;

    if contact {
        let scale = DBaseActor::at(owner).scale().x() / platform::read_f32(crate::platform::rel(0x807C_CA18));
        DBaseActor::at(owner).pos().set_y(limit + radius);

        let position = crate::platform::GuestLocal::new( [
            DBaseActor::at(owner).pos().x(),
            limit,
            platform::read_f32(crate::platform::rel(0x807C_CA14)),
        ]);
        // observed: `local_18` is a three-float size triple built from the same
        // blend of the two `.sdata` floats for all three components.
        let size = platform::read_f32(crate::platform::rel(0x807C_C98C)) * scale
            + platform::read_f32(crate::platform::rel(0x807C_C990)) * (platform::read_f32(crate::platform::rel(0x807C_C9A8)) - scale);
        let size = crate::platform::GuestLocal::new( [size; 3]);

        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x8080_56C8u32), // observed: "Wm_en_landsmoke"
            0,
            position.as_ptr() as u32,
            0,
            size.as_ptr() as u32
        );
    }
    contact
}

/// Fat-tick of the sled's model frame: normalises the three basis columns of the
/// sampled holder matrix and re-emits the `Wm_ig_bite` event.
///
/// # Original
/// - Ghidra: `FUN_8070c410` at `0x8070C410` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c410_FUN_8070c410.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it is the actor (and is the `r3` of the
///   following `0x8070BCE0` call), and the epilogue `bl` passes nothing.
///
/// # Arguments
/// - `actor`: the sled actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the model transform, normalises the three 3-vectors and dispatches
/// `Wm_ig_bite` (`0x808056D8`) through the effect interface at `+0x8C0`.
///
/// # Safety
/// `actor` must be live with its `+0x544` holder and `+0x8C0` interface
/// initialised.
///
/// # Confidence
/// medium - the matrix walk, the three normalize calls and the six-argument
/// dispatch are literal; the export declares the function `void`.
pub unsafe fn emit_bite_effect_8070c410(actor: usize) {
    platform::in_frame(crate::platform::rel(0x8070_BCE0u32), || rebuild_adjusted_transform_8070bce0(actor));

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    abi_call3!(
        0x8016_8180,
        actor + DaObjIggyWanwan::OFFSET_MODEL,
        0,
        matrix.as_mut_ptr() as u32
    );

    let mut column = 0usize;
    while column < 3 {
        let mut vector = crate::platform::GuestLocal::new( [matrix[column], matrix[column + 4], matrix[column + 8]]);
        abi_call1!(0x8017_0980, vector.as_mut_ptr() as u32);
        matrix[column] = vector[0];
        matrix[column + 4] = vector[1];
        matrix[column + 8] = vector[2];
        column += 1;
    }

    let method = ptr_at((DaObjIggyWanwan::at(actor).effect_8c0() as usize) + 0xA4);
    abi_call4!(
        method,
        actor + DaObjIggyWanwan::OFFSET_EFFECT_8C0,
        crate::platform::rel(0x8080_56D8u32), // observed: "Wm_ig_bite"
        0,
        matrix.as_mut_ptr() as u32
    );
}

/// Emits the sled's impact effect when one of three hit animations is active.
///
/// # Original
/// - Ghidra: `FUN_8070c4f0` at `0x8070C4F0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c4f0_FUN_8070c4f0.c`
///
/// # Arguments
/// * `owner` - live sled actor; clip `+0x584`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts the position and reports effect `0x564` to the manager at
/// `0x80429D5C` when any of the three clip ids is playing.
///
/// # Safety
/// `owner` must be live and the effect manager initialised.
///
/// # Confidence
/// medium - the three probes and the effect call are literal; the three clip
/// ids are `.sdata` floats whose units are `// inferred:` from the compare call.
pub unsafe fn play_sound_564_on_anim_frames_8070c4f0(owner: usize) {
    let hit = call_f32_u32(0x8016_90E0, platform::read_f32(crate::platform::rel(0x807C_CA1C)), (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32)
        != 0
        || call_f32_u32(0x8016_90E0, platform::read_f32(crate::platform::rel(0x807C_CA20)), (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32) != 0
        || call_f32_u32(0x8016_90E0, platform::read_f32(crate::platform::rel(0x807C_CA24)), (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32) != 0;

    if hit {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, owner + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_7F00,
            platform::read_u32(0x8042_9D5C),
            0x564,
            position.as_mut_ptr() as u32,
            0
        );
    }
}

/// Reports one sled event (id `0x565`) with the actor's packed identity.
///
/// # Original
/// - Ghidra: `FUN_8070c590` at `0x8070C590` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c590_FUN_8070c590.c`
///
/// # Arguments
/// * `actor` - sled actor; the first word is forwarded as the event identity and
///   `+0xAC` is the position.
/// * `value` - halfword payload passed through to the event.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reports event `0x565` to the manager at `0x80429D5C`.
///
/// # Safety
/// `actor` must be live and the manager initialised.
///
/// # Confidence
/// medium - the six arguments and the `+0x2B` word offset are literal; the
/// meaning of the actor's first word is `// unknown:`.
pub unsafe fn play_sound_565_8070c590(actor: usize, value: i16) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call6!(
        0x8019_8870,
        platform::read_u32(0x8042_9D5C),
        0x565,
        platform::read_u32(actor),
        position.as_mut_ptr() as u32,
        value as i32 as u32,
        0
    );
}

/// Starts the sled's `Wm_ob_witchcraft` spell effect.
///
/// # Original
/// - Ghidra: `FUN_8070c600` at `0x8070C600` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c600_FUN_8070c600.c`
///
/// # Arguments
/// * `owner` - live sled actor; position `+0xAC`, effect interface `+0x9E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits `Wm_ob_witchcraft` (`0x808056E4`), writes the three-word size triple and
/// sets the effect scale through slot `+0x2C`.
///
/// # Safety
/// `owner` must be live and `+0x9E8` must hold the effect interface.
///
/// # Confidence
/// medium - the three slots and their arguments are literal; the third position
/// word comes from `0x807CCA14`, whose value is not printed.
pub unsafe fn start_witchcraft_effect_8070c600(owner: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(owner).pos().x(),
        DBaseActor::at(owner).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_CA14)),
    ]);
    let method = ptr_at((DaObjIggyWanwan::at(owner).effect_9e8() as usize) + 0xA0);
    abi_call6!(
        method,
        owner + DaObjIggyWanwan::OFFSET_EFFECT_9E8,
        crate::platform::rel(0x8080_56E4u32), // observed: "Wm_ob_witchcraft"
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );

    let size = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_C9B8)),
        platform::read_f32(crate::platform::rel(0x807C_C9B8)),
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
    ]);
    let set_size = ptr_at((DaObjIggyWanwan::at(owner).effect_9e8() as usize) + 0x74);
    abi_call4!(
        set_size,
        owner + DaObjIggyWanwan::OFFSET_EFFECT_9E8,
        size.as_ptr() as u32,
        0,
        3
    );

    let set_scale = ptr_at((DaObjIggyWanwan::at(owner).effect_9e8() as usize) + 0x2C);
    call_f32_u32x2(
        set_scale,
        platform::read_f32(crate::platform::rel(0x807C_C994)),
        (owner + DaObjIggyWanwan::OFFSET_EFFECT_9E8) as u32,
        3,
    );
}

/// Steps the sled's blend byte towards its target value.
///
/// When the byte at `+0x791` is set the whole event body runs immediately;
/// otherwise `+0x792` steps by three towards `0x80` (when `+0x6ED` is set) or
/// zero, and snaps on the final step.
///
/// # Original
/// - Ghidra: `FUN_8070c6d0` at `0x8070C6D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c6d0_FUN_8070c6d0.c`
///
/// # Arguments
/// * `owner` - live sled actor; flag bytes `+0x6ED`/`+0x791`, blend byte
///   `+0x792`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call [`play_sound_565_8070c590`] and writes `+0x792`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - the two guards, the signed target and the byte step are literal.
pub unsafe fn step_blend_byte_8070c6d0(owner: usize) {
    if DaObjIggyWanwan::at(owner).remaining() != 0 {
        play_sound_565_8070c590(owner, 1);
        return;
    }

    let target: i8 = if DaObjIggyWanwan::at(owner).unk_6ed() != 0 {
        -0x80
    } else {
        0
    };
    let value = DaObjIggyWanwan::at(owner).fade();
    // observed: the C casts `target + 3` to a byte before the unsigned compare.
    let stepped = target.wrapping_add(3) as u8;
    if stepped < value {
        DaObjIggyWanwan::at(owner).set_fade(value - 3);
    } else {
        DaObjIggyWanwan::at(owner).set_fade(target as u8);
    }
}

/// Derives the sled's lateral offset from the first basis column of its model.
///
/// # Original
/// - Ghidra: `FUN_8070c720` at `0x8070C720` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c720_FUN_8070c720.c`
///
/// # Arguments
/// * `owner` - live sled actor; holder `+0x544`, output `+0x164`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x164` from the normalised first column scaled by `0x807CC998`.
///
/// # Safety
/// `owner` must be live and the holder initialised.
///
/// # Confidence
/// medium - the sample, the normalize call and the scaled store are literal; the
/// semantic role of the column's x component is `// inferred:`.
pub unsafe fn derive_lateral_offset_8070c720(owner: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u32; 13]);
    abi_call3!(
        0x8016_8180,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        0,
        transform.as_mut_ptr() as u32
    );

    // observed: the C copies element 0 of each of the three 4-word columns.
    let mut column = crate::platform::GuestLocal::new( [transform[0], transform[4], transform[8]]);
    abi_call1!(0x8017_0980, column.as_mut_ptr() as u32);
    DBaseActor::at(owner).set_unk_164(f32::from_bits(column[0]) * platform::read_f32(crate::platform::rel(0x807C_C998)));
}

/// Binds the sled's secondary model and its two scales.
///
/// Same body as [`bind_motion_model_8070c060`] but starting from frame `0` and finishing with
/// the secondary scale `0x807CC9A8` instead of the primary one.
///
/// # Original
/// - Ghidra: `FUN_8070c7a0` at `0x8070C7A0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c7a0_FUN_8070c7a0.c`
///
/// # Arguments
/// * `owner` - live sled actor; model holder `+0x540`, animation holder
///   `+0x544`, clip `+0x584`, cached model `+0x5BC`, secondary clip `+0x5C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Replaces the model, the clip and the secondary clip, then ticks the holder.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - the sequence and every constant are literal; only the `0x808056B0`
/// model name is unreadable in the C.
pub unsafe fn bind_secondary_anims_8070c7a0(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    DaObjIggyWanwan::at(owner as usize).set_tex_pat_res(model[0]);
    abi_call5!(
        0x8016_6BD0,
        owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);
    // 0x8070C84C: `lfs f1, -0x3658(r31)` is the word at 0x807CC9A8, not the zero at 0x807CC900.
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
}

/// Binds the sled's primary clip with animation table `0` and scale `0x807CC96C`.
///
/// # Original
/// - Ghidra: `FUN_8070c880` at `0x8070C880` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c880_FUN_8070c880.c`
///
/// # Arguments
/// * `owner` - live sled actor; archive `+0x540`, holder `+0x544`, clip
///   `+0x584`, cached model `+0x5BC`, secondary clip `+0x5C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Replaces the clip and the secondary clip, writes `+0x5BC` and ticks both
/// holders.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - the sequence and the `0x808056B0` name are literal; only the two
/// `.sdata` scale constants are unnamed.
pub unsafe fn bind_chr_and_pat_anim_set_rate_8070c880(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C96C)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    DaObjIggyWanwan::at(owner as usize).set_tex_pat_res(model[0]);
    abi_call5!(
        0x8016_6BD0,
        owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    call_f32_u32(
        0x8016_80A0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
    );
}

/// Binds the sled's primary clip with animation table `1`.
///
/// # Original
/// - Ghidra: `FUN_8070c970` at `0x8070C970` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070c970_FUN_8070c970.c`
///
/// # Arguments
/// * `owner` - live sled actor; same layout as [`bind_chr_and_pat_anim_set_rate_8070c880`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`bind_chr_and_pat_anim_set_rate_8070c880`], but with table index `1` and scale `0x807CC900`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - only the table index and one constant differ from
/// [`bind_chr_and_pat_anim_set_rate_8070c880`], and both are literal.
pub unsafe fn bind_chr_and_pat_anim_mode_1_8070c970(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    DaObjIggyWanwan::at(owner as usize).set_tex_pat_res(model[0]);
    abi_call5!(
        0x8016_6BD0,
        owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        // 0x8070C9FC: `li r7, 1`; the four siblings pass 0 here.
        1
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    call_f32_u32(
        0x8016_80A0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
    );
}

/// Binds the sled's primary clip with animation table `0` and scale `0x807CC9A8`.
///
/// # Original
/// - Ghidra: `FUN_8070ca60` at `0x8070CA60` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070ca60_FUN_8070ca60.c`
///
/// # Arguments
/// * `owner` - live sled actor; same layout as [`bind_chr_and_pat_anim_set_rate_8070c880`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`bind_chr_and_pat_anim_set_rate_8070c880`], with the primary scale `0x807CC9A8`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - the single differing constant is literal.
pub unsafe fn bind_chr_and_pat_anim_set_rate_8070ca60(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    DaObjIggyWanwan::at(owner as usize).set_tex_pat_res(model[0]);
    abi_call5!(
        0x8016_6BD0,
        owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    call_f32_u32(
        0x8016_80A0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
    );
}

/// Binds the sled's primary clip with table `0` and both scales `0x807CC900`.
///
/// # Original
/// - Ghidra: `FUN_8070cb50` at `0x8070CB50` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070cb50_FUN_8070cb50.c`
///
/// # Arguments
/// * `owner` - live sled actor; same layout as [`bind_chr_and_pat_anim_set_rate_8070c880`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`bind_chr_and_pat_anim_set_rate_8070c880`], with the primary scale `0x807CC900`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - the single differing constant is literal.
pub unsafe fn bind_chr_and_pat_anim_set_rate_8070cb50(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    DaObjIggyWanwan::at(owner as usize).set_tex_pat_res(model[0]);
    abi_call5!(
        0x8016_6BD0,
        owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    call_f32_u32(
        0x8016_80A0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
    );
}

/// Binds the sled's primary clip with table `0` and scale `0x807CC95C`.
///
/// # Original
/// - Ghidra: `FUN_8070cc40` at `0x8070CC40` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070cc40_FUN_8070cc40.c`
///
/// # Arguments
/// * `owner` - live sled actor; same layout as [`bind_chr_and_pat_anim_set_rate_8070c880`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`bind_chr_and_pat_anim_set_rate_8070c880`], with the primary scale `0x807CC95C`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - the single differing constant is literal.
pub unsafe fn bind_chr_and_pat_anim_set_rate_8070cc40(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + DaObjIggyWanwan::OFFSET_CHR_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        name.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_MODEL) as u32,
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C95C)),
        (owner + DaObjIggyWanwan::OFFSET_CHR_ANIM) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, owner + DaObjIggyWanwan::OFFSET_RES_FILE, crate::platform::rel(0x8080_56B0u32))]);
    DaObjIggyWanwan::at(owner).set_tex_pat_res(model[0]);
    abi_call5!(
        0x8016_6BD0,
        owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM,
        owner + DaObjIggyWanwan::OFFSET_MODEL,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + DaObjIggyWanwan::OFFSET_MODEL, 0x18, (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    call_f32_u32(
        0x8016_80A0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + DaObjIggyWanwan::OFFSET_TEX_PAT_ANIM) as u32,
    );
}

/// Selects the sled's two cached ground heights for the current side and entry.
///
/// # Original
/// - Ghidra: `FUN_8070cd30` at `0x8070CD30` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070cd30_FUN_8070cd30.c`
///
/// # Arguments
/// * `owner` - live sled actor; side index `+0x6DC`, entry `+0x6E0`, heights
///   `+0x6F0`/`+0x6F4`, cached limits `+0x788`/`+0x78C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both cached limits from one of the two heights.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - both guards and all four stores are literal.
pub unsafe fn select_ground_heights_8070cd30(owner: usize) {
    let entry = (DaObjIggyWanwan::at(owner).cell() as u32);
    let side = DaObjIggyWanwan::at(owner).lane();

    DaObjIggyWanwan::at(owner).set_floor_y(f32::from_bits(if entry < 3 {
            DaObjIggyWanwan::at(owner).unk_6f0().to_bits()
        } else {
            DaObjIggyWanwan::at(owner).unk_6f4().to_bits()
        }));

    // observed: the C's compound test is a three-way side/entry classification.
    let first = side != 0 || (entry != 1 && entry != 2);
    let second = side != 1 || entry > 1;
    DaObjIggyWanwan::at(owner).set_unk_78c(f32::from_bits(if first && second {
            DaObjIggyWanwan::at(owner).unk_6f4().to_bits()
        } else {
            DaObjIggyWanwan::at(owner).unk_6f0().to_bits()
        }));
}

/// Builds the 12-point vertex block of a round obstacle and registers its area.
///
/// Expands the object centre `(this+0x668, this+0x66C)` into twelve
/// `(x, y, 1500.0)` points at `+0x6F8`, records the scalars `+0x6F0`/`+0x6F4`,
/// hands the block to the `+0x674` sub-object constructor with a 48-byte element
/// size, seeds its own position from vertex 3, patches the REL-resident collision
/// descriptor `0x8080565C` (both radius words to `12.15`) and registers the
/// collision area at `+0x148`.
///
/// # Original
/// - Ghidra: `FUN_8070b550` at `0x8070B550` (668 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070b550_FUN_8070b550.c`
///
/// # Arguments
/// * `this` - obstacle actor; centre `+0x668`/`+0x66C`, sub-object `+0x674`,
///   vertex block `+0x6F8`, collision area `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 40 floats into the actor, runs the sub-object constructor, mutates the
/// REL data at `0x8080565C` (`+8`/`+0xC`) and registers the collision area.
///
/// # Safety
/// `this` must be a live actor and `0x8080565C` writable REL data.
///
/// # Confidence
/// high - all 40 stored floats, the `48` element size, the vertex-3 seed and the
/// `12.15` patch are literal. `observed:` the twelve stack stores of the same
/// 36 floats (`r1+0x08..r1+0x94`) are dead - no path reads them - and are the
/// by-value struct copy the compiler emitted, so they are omitted here.
pub unsafe fn build_vertex_block_8070b550(this: usize) {
    let x = DaObjIggyWanwan::at(this as usize).unk_668();
    let y = DaObjIggyWanwan::at(this as usize).unk_66c();

    // observed: each letter is one float register from the export; `h` is the
    // compiler's average `(a + b) * 0.5`, not a reuse of `x`.
    let a = 36.0f32 + (x - 176.0);
    let b = (176.0f32 + x) - 36.0;
    let c = x - 112.0;
    let d = 8.0f32 + y;
    let e = y - 88.0;
    let f = 36.0f32 + d;
    let g = 112.0f32 + x;
    let h = (a + b) * 0.5;
    let i = 20.0f32 + c;
    let j = 10.0f32 + f;
    let k = 10.0f32 + g;
    let l = 10.0f32 + h;
    let n = 36.0f32 + e;
    let o = c - 10.0;
    let p = h - 10.0;
    let q = g - 20.0;

    DaObjIggyWanwan::at(this as usize).set_unk_6f0(d);
    DaObjIggyWanwan::at(this as usize).set_unk_6f4(e);

    let z = 1500.0f32;
    // observed: points 9..11 repeat points 3..5 in the shipped data.
    let pts = [
        (i, j),
        (l, f),
        (k, f),
        (b, n),
        (l, n),
        (a, n),
        (o, f),
        (p, f),
        (q, j),
        (b, n),
        (l, n),
        (a, n),
    ];
    let mut v = this + DaObjIggyWanwan::OFFSET_UNK_6F8;
    for (px, py) in pts.iter() {
        platform::write_f32(v, *px);
        platform::write_f32(v + 4, *py);
        platform::write_f32(v + 8, z);
        v += 12;
    }

    abi_call2!(0x800B_9050, this + DaObjIggyWanwan::OFFSET_ALLOCATOR_674, 0x30);

    DaObjIggyWanwan::at(this as usize).set_lane(0);
    DaObjIggyWanwan::at(this as usize).set_cell(3);
    // observed: `r6 = this + 3 * 12` then read at `+0x6F8`, i.e. vertex index 3.
    let v3 = this + DaObjIggyWanwan::OFFSET_UNK_6F8 + 3 * 12;
    DBaseActor::at(this as usize).pos().set_x(platform::read_f32(v3));
    DBaseActor::at(this as usize).pos().set_y(platform::read_f32(v3 + 4));
    DBaseActor::at(this as usize).pos().set_z(platform::read_f32(v3 + 8));
    DBaseActor::at(this as usize).pos().set_x(platform::read_f32(v3) - 16.0);

    let y1 = DaObjIggyWanwan::at(this as usize).unk_6f4();
    DaObjIggyWanwan::at(this as usize).set_floor_y(y1);
    DaObjIggyWanwan::at(this as usize).set_unk_78c(y1);
    DaObjIggyWanwan::at(this as usize).set_step_speed(0.0);
    DaObjIggyWanwan::at(this as usize).set_scale_growth(0.0);
    DaObjIggyWanwan::at(this as usize).set_unk_b10(0);
    DaObjIggyWanwan::at(this as usize).set_unk_6ec(0);
    DaObjIggyWanwan::at(this as usize).set_unk_6ed(0);
    DaObjIggyWanwan::at(this as usize).set_unk_790(0);
    DaObjIggyWanwan::at(this as usize).set_remaining(0);
    DaObjIggyWanwan::at(this as usize).set_fade(0);
    DaObjIggyWanwan::at(this as usize).set_unk_61c(0);

    // observed: 0x8080565C is real REL data (segment 4), not BSS; the two radius
    // words at +8/+0xC are overwritten in place.
    let descriptor = crate::platform::rel(0x8080_565Cusize);
    Rec8070b550Descriptor::at(descriptor).set_unk_8(12.15);
    Rec8070b550Descriptor::at(descriptor).set_unk_c(12.15);
    abi_call3!(0x8008_C3E0, this + DActor::OFFSET_CC, this, descriptor);
    DActor::at(this as usize).cc().set_unk_9e(1);
    abi_call1!(0x8008_C330, this + DActor::OFFSET_CC);
}

/// Deleting destructor: `0x8015F800(this, 0)`, then the allocator release.
///
/// Byte-identical to [`destroy_state_object_80706bd0`] and [`delete_clear_state_807082d0`]; the class it belongs
/// to is still `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_8070f0f0` at `0x8070F0F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f0f0_FUN_8070f0f0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `free` - caller delete flag; positive releases the storage.
///
/// # Returns
/// `this`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be `0` or a live object owned by the `0x802B9280` allocator.
///
/// # Confidence
/// high - byte-identical body to [`destroy_state_object_80706bd0`]; only the `bl` displacements
/// differ.
pub unsafe fn destroy_object_8070f0f0(this: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8070f210` at `0x8070F210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f210_FUN_8070f210.c`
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
/// - Ghidra: `FUN_8070f210` at `0x8070F210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f210_FUN_8070f210.c`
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
pub unsafe fn call_interface_slot_18_8070f210(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8070f240` at `0x8070F240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f240_FUN_8070f240.c`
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
/// - Ghidra: `FUN_8070f240` at `0x8070F240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070f240_FUN_8070f240.c`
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
pub unsafe fn call_interface_slot_24_8070f240(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
