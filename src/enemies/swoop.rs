//! `daEnBasa_c`: 33 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Starts the wait clip, unless the actor already carries state `0x80B6ED58`.
///
/// When the `+0x394` sub-object's `+0x2C` query does not report that state,
/// the `wait`/`eye_wait` clips are bound to the wait and eye holders with blend
/// `0.0` and speed `2.0`/`1.0`, and the eye controller is re-bound and
/// advanced.
///
/// # Original
/// - Ghidra: `FUN_80a0b910` at `0x80A0B910` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b910_FUN_80a0b910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Drives the wait and eye holders and re-reads `+0x714`.
///
/// # Safety
/// Both holders, the eye controller and the `+0x394` sub-object must be valid.
///
/// # Confidence
/// medium - the bind sequence is literal; the two virtual slots (`+0x2C`,
/// `+0x14`) and the state word are identified by shape only.
pub unsafe fn da_en_basa_initialize_state_wait(this: usize) {
    let sub = this + 0x394;
    let vtable = platform::read_u32(sub) as usize;
    let current = call1(platform::read_u32(vtable + 0x2C) as usize, sub as u32) as usize;
    if object_has_name(current, crate::platform::rel(W98_STATE_80B6ED58), 0x14) != 0 {
        return;
    }

    let clip = call2(W98_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W98_STR_CLIP_WAIT) as u32);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W98_FN_801651F0,
        (this + 0x5CC) as u32,
        (this + 0x54C) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC64)) as f64,
        (this + 0x54C) as u32,
        (this + 0x5CC) as u32,
    );
    call2_f64(
        W98_FN_801680E0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
        (this + 0x5CC) as u32,
    );

    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() == 0 {
        return;
    }
    let eye_clip = call2(W98_FN_8023A0B0, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_WAIT) as u32);
    let mut eye_clip_slot = crate::platform::GuestLocal::new( [eye_clip]);
    call4(
        W98_FN_801651F0,
        (this + 0x6DC) as u32,
        (this + 0x69C) as u32,
        eye_clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC64)) as f64,
        (this + 0x69C) as u32,
        (this + 0x6DC) as u32,
    );
    call2_f64(
        W98_FN_801680E0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
        (this + 0x6DC) as u32,
    );

    let track = call2(W98_FN_8023A200, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_WAIT) as u32);
    crate::game::layouts::DaEnBasa::at(this as usize).set_unk_714(track);
    let mut track_slot = crate::platform::GuestLocal::new( [track]);
    call5(
        W98_FN_80166BD0,
        (this + 0x718) as u32,
        (this + 0x69C) as u32,
        track_slot.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x69C) as u32,
        (this + 0x718) as u32,
    );
    call3_f64(
        W98_FN_80166F10,
        read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
        (this + 0x718) as u32,
        0,
    );
}

/// Per-frame fly handler: gates on the world query, advances both models, then
/// latches a player slot when it flies close and below it.
///
/// `0x800709C0(x, 24.0 + y, +0x38F, byte(+0x391), 0x859)` decides whether the
/// state runs. When it fails the hit record is refreshed through
/// [`fn_80a0b690`]. Otherwise the fly and eye holders step and
/// `0x80064740` returns a two-float target offset; a negative second float
/// inside the `80.0`/`128.0` radius commits the side byte, copies the target's
/// `+0x74C` byte and enters `0x80B6EC98`.
///
/// # Original
/// - Ghidra: `FUN_80a0ba80` at `0x80A0BA80` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ba80_FUN_80a0ba80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Steps the holders, may write `+0x348`/`+0x74C` and changes state.
///
/// # Safety
/// The holders, the class vtable and the player objects must be valid.
///
/// # Confidence
/// medium - the gate, the radius pair and the state change are literal; the
/// meaning of the two `0x80064740` floats is inferred from the sign test.
pub unsafe fn da_en_basa_execute_state_wait(this: usize) {
    let gate = call5_f64x2(
        W98_FN_800709C0,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        (read_f32(crate::platform::rel(W98_DAT_80B2AC30)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y()) as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        platform::read_u8(platform::read_u8(this + 0x391) as usize + W98_DAT_8042BB18) as u32,
        0x859,
    );
    if gate == 0 {
        platform::in_frame(crate::platform::rel(0x80A0_B690u32), || fn_80a0b690(this));
        return;
    }

    invoke_slot(this + 0x54C, 0x1C);
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        invoke_slot(this + 0x69C, 0x1C);
        invoke_slot(this + 0x718, 0x14);
    }

    let mut offset = crate::platform::GuestLocal::new( [0f32; 2]);
    let target = call2(W98_FN_80064740, this as u32, offset.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }
    let mut limit = read_f32(crate::platform::rel(W98_DAT_80B2AC88));
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        limit = read_f32(crate::platform::rel(W98_DAT_80B2AC8C));
    }
    if offset[1] < read_f32(crate::platform::rel(W98_DAT_80B2AC38)) && offset[0].abs() < limit {
        let side = if offset[0] < read_f32(crate::platform::rel(W98_DAT_80B2AC38)) {
            1
        } else {
            0
        };
        crate::game::layouts::DActor::at(this as usize).set_facing(side);
        let index = w89_class_slot(target, 0x6C) as usize;
        crate::game::layouts::DaEnBasa::at(this as usize).set_unk_74c(platform::read_u8(index));
        switch_state(this, crate::platform::rel(W98_STATE_80B6EC98));
    }
}

/// Unconditional twin of [`da_en_basa_initialize_state_wait`] that also arms state word
/// `+0x360 = 1`.
///
/// # Original
/// - Ghidra: `FUN_80a0bbe0` at `0x80A0BBE0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0bbe0_FUN_80a0bbe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Drives the wait and eye holders and writes `+0x360`.
///
/// # Safety
/// Both holders, the eye controller and the string table must be valid.
///
/// # Confidence
/// medium - the bind sequence is literal; the `+0x360` word's meaning is not
/// established.
pub unsafe fn da_en_basa_initialize_state_group_wait(this: usize) {
    let clip = call2(W98_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W98_STR_CLIP_WAIT) as u32);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W98_FN_801651F0,
        (this + 0x5CC) as u32,
        (this + 0x54C) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC64)) as f64,
        (this + 0x54C) as u32,
        (this + 0x5CC) as u32,
    );
    call2_f64(
        W98_FN_801680E0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
        (this + 0x5CC) as u32,
    );

    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        let eye_clip = call2(W98_FN_8023A0B0, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_WAIT) as u32);
        let mut eye_clip_slot = crate::platform::GuestLocal::new( [eye_clip]);
        call4(
            W98_FN_801651F0,
            (this + 0x6DC) as u32,
            (this + 0x69C) as u32,
            eye_clip_slot.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            W98_FN_80169F80,
            read_f32(crate::platform::rel(W98_DAT_80B2AC64)) as f64,
            (this + 0x69C) as u32,
            (this + 0x6DC) as u32,
        );
        call2_f64(
            W98_FN_801680E0,
            read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
            (this + 0x6DC) as u32,
        );

        let track = call2(W98_FN_8023A200, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_WAIT) as u32);
        crate::game::layouts::DaEnBasa::at(this as usize).set_unk_714(track);
        let mut track_slot = crate::platform::GuestLocal::new( [track]);
        call5(
            W98_FN_80166BD0,
            (this + 0x718) as u32,
            (this + 0x69C) as u32,
            track_slot.as_mut_ptr() as u32,
            0,
            0,
        );
        call3_f64(
            W98_FN_80169F80,
            read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
            (this + 0x69C) as u32,
            (this + 0x718) as u32,
        );
        call3_f64(
            W98_FN_80166F10,
            read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
            (this + 0x718) as u32,
            0,
        );
    }
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Starts the dive: binds the `eye_fall` clip, plays sound `0x1F0` and turns
/// the actor around.
///
/// The eye holder is re-bound to `eye_fall`, then a position record is built
/// from `+0xAC` and passed to the sound manager. Both eye blend setters are
/// cleared (the second pair runs even when `+0x750` is clear, exactly as in the
/// export), the heading `+0x102` becomes `0x8000` and the fall speed `+0x118`
/// becomes `-2.0`.
///
/// # Original
/// - Ghidra: `FUN_80a0bef0` at `0x80A0BEF0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0bef0_FUN_80a0bef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Emits sound `0x1F0`, writes `+0x102` and `+0x118`, drives the eye holder.
///
/// # Safety
/// The eye holder and the sound manager must be valid.
///
/// # Confidence
/// medium - the clip name, the sound id and the two stores are literal; the
/// `-2.0` word is quoted as raw data, its unit is not established.
pub unsafe fn da_en_basa_initialize_state_drop(this: usize) {
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        let clip = call2(W98_FN_8023A0B0, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_FALL) as u32);
        let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
        call4(
            W98_FN_801651F0,
            (this + 0x6DC) as u32,
            (this + 0x69C) as u32,
            clip_slot.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            W98_FN_80169F80,
            read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
            (this + 0x69C) as u32,
            (this + 0x6DC) as u32,
        );
        call2_f64(
            W98_FN_801680E0,
            read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
            (this + 0x6DC) as u32,
        );
    }

    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        W98_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W98_FN_80197F00,
        platform::read_u32(W98_DAT_80429D5C),
        0x1F0,
        position.as_mut_ptr() as u32,
        0,
    );

    call2_f64(
        W98_FN_80168FE0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x6DC) as u32,
    );
    call2_f64(
        W98_FN_801680E0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x6DC) as u32,
    );
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x8000 as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC90))));
}

/// Per-frame dive handler: spins the heading, catches players below, and
/// falls back to the ground/state test.
///
/// The eye holder and controller step, the two base frame steps run, and the
/// heading `+0x102` advances by four times the `main.dol` halfword table entry
/// at `0x8042C1A8 + side*2`. A latched player within `40.0` below the actor, or
/// a cleared ground probe at `y - 56.0`, or the actor being at or under the
/// stage bound, all enter state `0x80B6ECD8`.
///
/// # Original
/// - Ghidra: `FUN_80a0bfe0` at `0x80A0BFE0` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0bfe0_FUN_80a0bfe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor in the dive state.
///
/// # Side effects
/// Writes `+0x102`, may change state.
///
/// # Safety
/// The holders and the player objects must be valid.
///
/// # Confidence
/// medium - every branch and the table read are literal; the dropped argument
/// of `0x8005F900` is inferred from [`fn_80a0b770`].
pub unsafe fn da_en_basa_execute_state_drop(this: usize) {
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        invoke_slot(this + 0x69C, 0x1C);
        invoke_slot(this + 0x718, 0x14);
    }
    call1(W98_FN_8006CE70, this as u32);
    call1(W98_FN_8006CD40, this as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let delta = read_i16(W98_TBL_8042C1A8 + side * 2).wrapping_mul(4);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(delta as u16)) as i16);

    let slot = crate::game::layouts::DaEnBasa::at(this as usize).unk_74c() as i8;
    if slot >= 0 {
        let target = call1(W98_FN_8005F900, (slot as i32) as u32) as usize;
        if target != 0
            && crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(target + 0xB0) <= read_f32(crate::platform::rel(W98_DAT_80B2AC94))
        {
            switch_state(this, crate::platform::rel(W98_STATE_80B6ECD8));
            return;
        }
    }

    let ground = call4_f64x2(
        W98_FN_80075270,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(crate::platform::rel(W98_DAT_80B2AC98))) as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        0,
    );
    if ground == 0 {
        let bound = read_f32(crate::platform::rel(W98_DAT_80B2AC98))
            + (read_f32(platform::read_u32(W98_DAT_80429E00) as usize + 0x3C) - read_f32(platform::read_u32(W98_DAT_80429E00) as usize + 0x44));
        if crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= bound {
            switch_state(this, crate::platform::rel(W98_STATE_80B6ECD8));
        }
    } else {
        switch_state(this, crate::platform::rel(W98_STATE_80B6ECD8));
    }
}

/// Entry of the fly state: binds `fly`/`eye_fly`, classifies the side and seeds
/// the motion words.
///
/// The fly holder takes the `fly` clip and the eye holder `eye_fly`. The side
/// byte from [`fn_80a0b770`] then selects the `+0xF4` word (`1.0`/`-1.0`), the
/// heading `+0x102` (`0x1560`/`-0x1560`), and the actor receives `+0x100 =
/// 0x4000`, `+0xEC = -2.0`, `+0x114 = -0.08`, `+0x11C = 0.03125` and zeroed
/// `+0xD0..+0xD8`, `+0x118`, `+0x168`. Sound `0x1F1` closes the entry.
///
/// # Original
/// - Ghidra: `FUN_80a0c160` at `0x80A0C160` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0c160_FUN_80a0c160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Writes the side byte and eleven motion words and emits sound `0x1F1`.
///
/// # Safety
/// The holders and the sound manager must be valid.
///
/// # Confidence
/// medium - every store and the table indices are literal; the two side tables
/// are reproduced through their addresses, not as invented values.
pub unsafe fn da_en_basa_initialize_state_fly(this: usize) {
    let clip = call2(W98_FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W98_STR_CLIP_FLY) as u32);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W98_FN_801651F0,
        (this + 0x604) as u32,
        (this + 0x58C) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x58C) as u32,
        (this + 0x604) as u32,
    );
    call2_f64(
        W98_FN_801680E0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
        (this + 0x604) as u32,
    );

    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        let eye_clip = call2(W98_FN_8023A0B0, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_FLY) as u32);
        let mut eye_clip_slot = crate::platform::GuestLocal::new( [eye_clip]);
        call4(
            W98_FN_801651F0,
            (this + 0x6DC) as u32,
            (this + 0x69C) as u32,
            eye_clip_slot.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            W98_FN_80169F80,
            read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
            (this + 0x69C) as u32,
            (this + 0x6DC) as u32,
        );
        call2_f64(
            W98_FN_801680E0,
            read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
            (this + 0x6DC) as u32,
        );
    }

    let side = platform::in_frame(crate::platform::rel(0x80A0_B770u32), || fn_80a0b770(this)) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC00) + side as usize * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(W98_DAT_80B2AC38)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0x4000) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(W98_DAT_80B2AC08) + side as usize * 2)) as i16);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(read_f32(crate::platform::rel(W98_DAT_80B2AC38)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC90))));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(read_f32(crate::platform::rel(W98_DAT_80B2AC38)));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(read_f32(crate::platform::rel(W98_DAT_80B2AC38)));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(read_f32(crate::platform::rel(W98_DAT_80B2AC38)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC9C))));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2ACA0))));

    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        W98_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W98_FN_80197F00,
        platform::read_u32(W98_DAT_80429D5C),
        0x1F1,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Per-frame dive descent: unwinds the `+0x100` angle, then re-picks the side
/// when the actor has levelled out and stopped.
///
/// The two base steps run after the eye and fly holders step. The angle
/// decreases by `0x400` and clamps at zero. At zero with `+0xEC == 0.0` the
/// side comes from the random source `0x800B2EE0(2)` unless a live player is
/// latched, in which case it is `0.0 <= player.x - this.x`. A changed side
/// enters state `0x80B6ED18`.
///
/// # Original
/// - Ghidra: `FUN_80a0c2d0` at `0x80A0C2D0` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0c2d0_FUN_80a0c2d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Writes `+0x100`, may write `+0x348` and changes state.
///
/// # Safety
/// The holders and the player objects must be valid.
///
/// # Confidence
/// medium - the clamp, the random pick and the comparison are literal; the
/// `+0x100` halfword is described as an angle because the same field feeds the
/// matrix builders, not because a name survives.
pub unsafe fn da_en_basa_execute_state_fly(this: usize) {
    invoke_slot(this + 0x58C, 0x1C);
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        invoke_slot(this + 0x69C, 0x1C);
        invoke_slot(this + 0x718, 0x14);
    }
    call1(W98_FN_8006CD90, this as u32);
    call1(W98_FN_8006CE70, this as u32);
    call1(W98_FN_8006CD40, this as u32);

    let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_sub(0x400);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);
    if angle < 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0) as i16);
    }

    if crate::game::layouts::DBaseActor::at(this as usize).angle().x() != 0 || crate::game::layouts::DBaseActor::at(this as usize).speed().y() != read_f32(crate::platform::rel(W98_DAT_80B2AC38)) {
        return;
    }

    let mut side = (call1(W98_FN_800B2EE0, 2) & 0xFF) as u8;
    let slot = crate::game::layouts::DaEnBasa::at(this as usize).unk_74c();
    if slot < 4 {
        let target = call1(W98_FN_8005F900, (slot as i8 as i32) as u32) as usize;
        if target != 0 {
            let mut target_position = crate::platform::GuestLocal::new( [0f32; 3]);
            let mut self_position = crate::platform::GuestLocal::new( [0f32; 3]);
            call2(
                W98_FN_8006CED0,
                target_position.as_mut_ptr() as u32,
                target as u32,
            );
            call2(
                W98_FN_8006CED0,
                self_position.as_mut_ptr() as u32,
                this as u32,
            );
            // observed 0x80A0C3D4..E8: `dx = target.x - self.x`, `cror 2,1,2`
            // and the `cntlzw` fold give side 1 only for dx > 0.
            side = if target_position[0] - self_position[0] <= read_f32(crate::platform::rel(W98_DAT_80B2AC38)) {
                0
            } else {
                1
            };
        }
    }
    if side != crate::game::layouts::DActor::at(this as usize).facing() {
        switch_state(this, crate::platform::rel(W98_STATE_80B6ED18));
    }
}

/// Steps the fly holder and the two base frame helpers.
///
/// # Original
/// - Ghidra: `FUN_80a0c470` at `0x80A0C470` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0c470_FUN_80a0c470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Three calls; the second base helper receives `this`.
///
/// # Safety
/// The `+0x58C` holder and the base helpers must be valid.
///
/// # Confidence
/// medium - the call order and the single-argument shapes are literal; the two
/// base helpers are identified by address only.
pub unsafe fn da_en_basa_execute_state_escape(this: usize) {
    call1(W98_FN_8006CE70, this as u32);
    call1(W98_FN_8006CD40, this as u32);
    invoke_slot(this + 0x58C, 0x1C);
}

/// Choropu-like appear handler.
///
/// # Original
/// - Ghidra: `FUN_80a0bd20` at `0x80A0BD20` (460 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a0bd20_FUN_80a0bd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the appear actor; `+0x360` is the two-state selector, `+0x75C`
///   the found object id, `+0x74C` the copied animation byte, `+0x348` the
///   direction byte and `+0x750` the optional child slot.
///
/// # Side effects
/// Runs the ground probe `0x800709C0` with the direction byte from the
/// `0x8042BB18` table, and in state 1 arms/aborts the appear while in state 2
/// copies the found object's `+0x74C` byte and refreshes `+0x348`.
///
/// # Safety
/// The `+0x54C`/`+0x69C`/`+0x718` vtable owners and the `0x8042BB18` table
/// must be live.
///
/// # Confidence
/// medium - the control flow and every offset are exact, but the indexed
/// direction byte comes from the `main.dol` table at `0x8042BB18`, so the
/// probe argument is only as exact as that table.
pub unsafe fn da_en_basa_execute_state_group_wait(this: usize) {
    let direction = platform::read_u8(
        W130_DAT_EXT_8042BB18 + platform::read_u8(this + 0x391) as usize,
    );
    let probe = call5_f64x2(
        W130_FN_800709C0,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W130_DAT_80B2AC30))) as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        direction as u32,
        0x859,
    );
    if probe == 0 {
        call1(crate::platform::rel(W130_FN_80A0B690), this as u32);
        return;
    }

    let vtable = crate::game::layouts::DaEnBasa::at(this as usize).unk_54c() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x54C) as u32);
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 {
        let vtable = crate::game::layouts::DaEnBasa::at(this as usize).unk_69c() as usize;
        let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x69C) as u32);
        let vtable = crate::game::layouts::DaEnBasa::at(this as usize).unk_718() as usize;
        let _ = call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x718) as u32);
    }

    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        // 0x80A0BDDC: first try to latch the found object.
        let found = call2(crate::platform::rel(W130_FN_80A0B8A0), this as u32, 0) as usize;
        if found != 0 {
            crate::game::layouts::DaEnBasa::at(this as usize).set_unk_75c(platform::read_u32(found));
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            return;
        }
        let mut offset = crate::platform::GuestLocal::new( [0f32; 2]);
        if call2(W130_FN_80064740, this as u32, offset.as_mut_ptr() as u32) == 0 {
            return;
        }
        if read_f32(offset.as_ptr() as usize).abs() < read_f32(crate::platform::rel(W130_DAT_80B2AC2C)) {
            w130_state_call(this, crate::platform::rel(W130_TOKEN_80B6EC58));
        }
        return;
    }
    if state == 2 {
        // 0x80A0BE5C: the found object resolves the appear.
        let other = call1(W130_FN_80162D00, crate::game::layouts::DaEnBasa::at(this as usize).unk_75c()) as usize;
        if other == 0 {
            w130_state_call(this, crate::platform::rel(W130_TOKEN_80B6EC58));
            return;
        }
        if call1(crate::platform::rel(W130_FN_80A0B7F0), this as u32) == 0 {
            return;
        }
        crate::game::layouts::DaEnBasa::at(this as usize).set_unk_74c(platform::read_u8(other + 0x74C));
        crate::game::layouts::DActor::at(this as usize).set_facing(call1(crate::platform::rel(W130_FN_80A0B770), this as u32) as u8);
        w130_state_call(this, crate::platform::rel(W130_TOKEN_80B6EC98));
    }
}


/// Frees one object of the `0x618`-byte descriptor family and returns it, so
/// the caller can chain the free.
///
/// # Original
/// - Ghidra: `FUN_80a0cf90` at `0x80A0CF90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0cf90_FUN_80a0cf90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base teardown `0x8015F800(this, 0)` and, for a positive `mode`, the
/// heap release `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal.
pub unsafe fn fn_80a0cf90(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN83_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN83_FN_802B9280, this as u32);
        }
    }
    this
}

/// Second copy of the freeing helper; only the address differs.
///
/// # Original
/// - Ghidra: `FUN_80a0cff0` at `0x80A0CFF0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0cff0_FUN_80a0cff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Same two calls as [`fn_80a0cf90`].
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - byte-identical body to [`fn_80a0cf90`]; the export prints the same
/// guard and calls.
pub unsafe fn fn_80a0cff0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN83_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN83_FN_802B9280, this as u32);
        }
    }
    this
}

/// Returns the shared state-record word `0x80357BF4`.
///
/// The word lives in main.dol's data section. The same word is returned by
/// `0x80A059D0`, `0x80A0EF30`, `0x80A11270`, `0x80A13660` and several later
/// producers, so it is a single record reused by many state tables. Its fields
/// are `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_80a0d050` at `0x80A0D050` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d050_FUN_80a0d050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements; the function only materialises a constant.
///
/// # Confidence
/// high - the returned constant is the whole body.
pub unsafe fn fn_80a0d050() -> u32 {
    EN83_WORD_80357BF4
}

/// Returns the second shared state-record word `0x80357BB4`.
///
/// It is the sibling of `0x80357BF4` and is also returned by main.dol's
/// accessors `0x800268C0` and `0x80036640`. Fields are `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_80a0d060` at `0x80A0D060` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d060_FUN_80a0d060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the returned constant is the whole body.
pub unsafe fn fn_80a0d060() -> u32 {
    EN83_WORD_80357BB4
}

/// Walks up to five `+0x30` chain links, testing a virtual predicate on each,
/// and recurses when all five predicates return zero.
///
/// Per link: read the child at `current + 0x30`, load its vtable, call the
/// method at vtable `+0x0C` with the child as receiver. A non-zero answer
/// returns the *current* object; otherwise the walk advances and the next link
/// is tested. After five zero answers the function recurses on the last
/// child's own `+0x30` word.
///
/// This is the same five-link window as [`fn_80a05ac0`] and
/// [`fn_80a08260`].
///
/// # Original
/// - Ghidra: `FUN_80a0d150` at `0x80A0D150` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d150_FUN_80a0d150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The last object whose predicate returned non-zero, or the recursive result
/// past the five-link window.
///
/// # Side effects
/// Calls virtual methods; performs no writes of its own.
///
/// # Safety
/// Every `+0x30` link and its vtable must be readable; the recursion depth is
/// bounded only by the chain length.
///
/// # Confidence
/// high - the five unrolled checks, the predicate slot and the recursion are
/// literal.
pub unsafe fn fn_80a0d150(mut object: usize) -> usize {
    // observed: five inlined predicate checks followed by one recursion.
    for _ in 0..5 {
        let child = platform::read_u32(object + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = child;
    }
    platform::in_frame(crate::platform::rel(0x80A0_D150u32), || fn_80a0d150(object))
}

/// Compares the part of `name` after its last `:` with the part of the
/// object's virtual name after its last `:`.
///
/// Observed order:
///
/// 1. search `':'` in `name` with `0x802E1C40(name, 0x3A)`; when found, advance
///    one byte past it;
/// 2. fetch the object's name through virtual slot `+0x20`;
/// 3. search `':'` in that string;
/// 4. compare the two suffixes with `0x802E1AB4` and report equality.
///
/// The callee names are not printed by this export; the colon arithmetic and
/// the compare match the same helper pair used by [`da_en_buku_post_delete`].
///
/// # Original
/// - Ghidra: `FUN_80a0d230` at `0x80A0D230` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d230_FUN_80a0d230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through virtual slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string-helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable readable. When
/// the second search finds no colon the original still adds one to the null
/// result; that oddity is preserved.
///
/// # Confidence
/// medium - the control flow is explicit, but the string-helper identities are
/// inferred from their use.
pub unsafe fn fn_80a0d230(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(EN83_FN_802E1C40, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(EN83_FN_802E1C40, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(EN83_FN_802E1AB4, (second + 1) as u32, rhs as u32) == 0
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80a0d2f0` at `0x80A0D2F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d2f0_FUN_80a0d2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn fn_80a0d2f0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the 48-byte argument-swapping forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a0d320` at `0x80A0D320` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d320_FUN_80a0d320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80a0d2f0`]; only the address differs.
pub unsafe fn fn_80a0d320(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Allocates the `0x8A8`-byte `basabasa` actor and installs class vtable
/// `0x80B348E8`.
///
/// The body allocates, runs the base constructor, then initialises the
/// `+0x524` model block, the three animation holders (`+0x54C`, `+0x58C`,
/// `+0x69C`), the three clip records (`+0x5CC`, `+0x604`, `+0x6DC`), the three
/// animation controllers (`+0x640`, `+0x670`, `+0x718`), the `+0x77C`
/// sub-object, and clears the state, side, latch and eye fields.
///
/// # Original
/// - Ghidra: `FUN_80a0a3c0` at `0x80A0A3C0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a3c0_FUN_80a0a3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDBC` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair.
///
/// # Returns
/// The new actor, or `0` when the allocator fails. `mr r3,r27` before
/// `_restgpr_26` publishes the allocation as the return value.
///
/// # Side effects
/// Allocates `0x8A8` bytes, registers the actor and writes the class word.
///
/// # Safety
/// The allocator, the registration pair and every initialiser must be callable.
///
/// # Confidence
/// high - the size, the class vtable and all three initialiser groups are
/// literal.
pub unsafe fn da_en_basa_c_class_init() -> usize {
    let object = call1(W98_FN_801628C0, 0x8A8) as usize;
    if object != 0 {
        call1(W98_FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(W98_VT_80B348E8));
        call1(W98_FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        platform::write_u32(object + 0x544, 0);
        platform::write_u32(object + 0x548, 0);
        call1(W98_FN_80169CD0, (object + 0x54C) as u32);
        call1(W98_FN_80169CD0, (object + 0x58C) as u32);
        call1(W98_FN_80168D10, (object + 0x5CC) as u32);
        platform::write_u32(object + 0x5CC, crate::platform::rel(W98_VT_80B330E0));
        call1(W98_FN_80168D10, (object + 0x604) as u32);
        platform::write_u32(object + 0x604, crate::platform::rel(W98_VT_80B330E0));
        platform::write_u32(object + 0x63C, 0);
        platform::write_u32(object + 0x640, W98_VT_803295D8);
        platform::write_u32(object + 0x644, 0);
        platform::write_u32(object + 0x648, 0);
        call1(W98_FN_8016A5E0, (object + 0x64C) as u32);
        platform::write_u32(object + 0x640, W98_VT_80329548);
        platform::write_u32(object + 0x668, 0);
        platform::write_u32(object + 0x66C, 0);
        platform::write_u32(object + 0x670, W98_VT_803295D8);
        platform::write_u32(object + 0x674, 0);
        platform::write_u32(object + 0x678, 0);
        call1(W98_FN_8016A5E0, (object + 0x67C) as u32);
        platform::write_u32(object + 0x670, W98_VT_80329548);
        platform::write_u32(object + 0x698, 0);
        call1(W98_FN_80169CD0, (object + 0x69C) as u32);
        call1(W98_FN_80168D10, (object + 0x6DC) as u32);
        platform::write_u32(object + 0x6DC, crate::platform::rel(W98_VT_80B330E0));
        platform::write_u32(object + 0x714, 0);
        platform::write_u32(object + 0x718, W98_VT_803295D8);
        platform::write_u32(object + 0x71C, 0);
        platform::write_u32(object + 0x720, 0);
        call1(W98_FN_8016A5E0, (object + 0x724) as u32);
        platform::write_u32(object + 0x718, W98_VT_80329548);
        platform::write_u32(object + 0x740, 0);
        platform::write_u8(object + 0x74C, 0xFF);
        platform::write_u32(object + 0x75C, 0);
        call1(W98_FN_802D7AA0, (object + 0x77C) as u32);
        platform::write_u32(object + 0x77C, W98_VT_80329958);
        platform::write_u32(object + 0x890, 0);
        platform::write_u32(object + 0x894, 0);
        platform::write_u8(object + 0x898, 0);
        platform::write_u8(object + 0x899, 0);
        platform::write_u32(object + 0x89C, 0);
        platform::write_u32(object + 0x8A0, 0);
    }
    object
}

/// Loads all three models of the actor behind one `0x800690C0` reset.
///
/// The reset covers `+0x524`; the three binders then run in order (wait model,
/// fly model, eye model) and the model block is finished.
///
/// # Original
/// - Ghidra: `FUN_80a0a6c0` at `0x80A0A6C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a6c0_FUN_80a0a6c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Resets the model block, loads the three models and finishes the block.
///
/// # Safety
/// The actor's model block and the resource manager must be initialised.
///
/// # Confidence
/// medium - the three binder calls are literal; the reset arguments
/// (`0xFFFFFFFF`, the `0x80377C48` word, `0x20`) are engine data whose roles
/// are not established.
pub unsafe fn fn_80a0a6c0(this: usize) {
    call5(
        W98_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W98_DAT_80377C48),
        0,
        0x20,
    );
    platform::in_frame(crate::platform::rel(0x80A0_A730u32), || fn_80a0a730(this));
    platform::in_frame(crate::platform::rel(0x80A0_A8A0u32), || fn_80a0a8a0(this));
    platform::in_frame(crate::platform::rel(0x80A0_AA10u32), || fn_80a0aa10(this));
    call1(W98_FN_800690E0, (this + 0x524) as u32);
}

/// Loads the wait model `basabasa` and binds its `basabasa_wait`/`wait` clip.
///
/// The model goes to `+0x540`; the animation holder `+0x54C`, the clip record
/// `+0x5CC`, the animation word `+0x63C` and the controller `+0x640` are all
/// filled from it. The final controller rate is `0.0` for a zero `+0x750` and
/// `1.0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a0a730` at `0x80A0A730` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a730_FUN_80a0a730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with an initialised `+0x524` model block.
///
/// # Side effects
/// Allocates the wait model and writes `+0x540`, `+0x54C`, `+0x5CC`, `+0x63C`
/// and `+0x640`.
///
/// # Safety
/// The resource manager and the animation holders must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the clip and animation names are
/// read from the module's string table, while the internal roles of
/// `0x80166830`/`0x80166BD0` are inferred from their argument shapes.
pub unsafe fn fn_80a0a730(this: usize) {
    let model = call3(
        W98_FN_800DF180,
        platform::read_u32(W98_DAT_8042A038) + 4,
        crate::platform::rel(W98_STR_BASABASA) as u32,
        crate::platform::rel(W98_STR_BASABASA_BRRES) as u32,
    );
    crate::game::layouts::DaEnBasa::at(this as usize).set_unk_540(model);

    let animation = call2(
        W98_FN_80239E30,
        (this + 0x540) as u32,
        crate::platform::rel(W98_STR_BASABASA_WAIT) as u32,
    );
    let mut animation_slot = crate::platform::GuestLocal::new( [animation]);
    call6(
        W98_FN_80169D90,
        (this + 0x54C) as u32,
        animation_slot.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(W98_FN_80064BD0, (this + 0x54C) as u32);

    let clip = call2(W98_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W98_STR_CLIP_WAIT) as u32);
    // observed 0x80A0A7C4 `stw r31,0x14(r1)` stores the 0x80239E30 animation
    // into the first pointer's slot; the pair is animation then clip.
    let mut animation_and_clip = crate::platform::GuestLocal::new( [animation, clip]);
    call5(
        W98_FN_801650D0,
        (this + 0x5CC) as u32,
        animation_and_clip.as_mut_ptr() as u32,
        (animation_and_clip.as_mut_ptr() as u32) + 4,
        (this + 0x524) as u32,
        0,
    );

    let track = call2(
        W98_FN_8023A200,
        (this + 0x540) as u32,
        crate::platform::rel(W98_STR_BASABASA_WAIT) as u32,
    );
    crate::game::layouts::DaEnBasa::at(this as usize).set_unk_63c(track);
    let mut animation_and_track = crate::platform::GuestLocal::new( [animation, track]);
    let mut track_slot = crate::platform::GuestLocal::new( [track]);
    call6(
        W98_FN_80166830,
        (this + 0x640) as u32,
        animation_and_track.as_mut_ptr() as u32,
        track_slot.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    call5(
        W98_FN_80166BD0,
        (this + 0x640) as u32,
        (this + 0x54C) as u32,
        track_slot.as_mut_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x54C) as u32,
        (this + 0x640) as u32,
    );
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() == 0 {
        call3_f64(
            W98_FN_80166EF0,
            read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
            (this + 0x640) as u32,
            0,
        );
    } else {
        call3_f64(
            W98_FN_80166EF0,
            read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
            (this + 0x640) as u32,
            0,
        );
    }
    call3_f64(
        W98_FN_80166F10,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x640) as u32,
        0,
    );
}

/// Loads the fly model and binds its `basabasa_fly`/`fly` clip.
///
/// Same shape as [`fn_80a0a730`] with the model at `+0x544`, the holder at
/// `+0x58C`, the clip record at `+0x604` and the controller at `+0x670`.
///
/// # Original
/// - Ghidra: `FUN_80a0a8a0` at `0x80A0A8A0` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a8a0_FUN_80a0a8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Allocates a second model resource and writes `+0x544`, `+0x58C`, `+0x604`,
/// `+0x66C` and `+0x670`.
///
/// # Safety
/// The resource manager and the animation holders must be valid.
///
/// # Confidence
/// medium - the body is the fly twin of [`fn_80a0a730`]; the `0x8023A200`
/// lookup literally reads `+0x540` (the wait model) rather than the `+0x544`
/// model it just stored, and that quirk is reproduced as observed.
pub unsafe fn fn_80a0a8a0(this: usize) {
    let model = call3(
        W98_FN_800DF180,
        platform::read_u32(W98_DAT_8042A038) + 4,
        crate::platform::rel(W98_STR_BASABASA) as u32,
        crate::platform::rel(W98_STR_BASABASA_BRRES) as u32,
    );
    crate::game::layouts::DaEnBasa::at(this as usize).set_unk_544(model);

    let animation = call2(
        W98_FN_80239E30,
        (this + 0x544) as u32,
        crate::platform::rel(W98_STR_BASABASA_FLY) as u32,
    );
    let mut animation_slot = crate::platform::GuestLocal::new( [animation]);
    call6(
        W98_FN_80169D90,
        (this + 0x58C) as u32,
        animation_slot.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(W98_FN_80064BD0, (this + 0x58C) as u32);

    let clip = call2(W98_FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W98_STR_CLIP_FLY) as u32);
    let mut animation_and_clip = crate::platform::GuestLocal::new( [animation, clip]);
    call5(
        W98_FN_801650D0,
        (this + 0x604) as u32,
        animation_and_clip.as_mut_ptr() as u32,
        (animation_and_clip.as_mut_ptr() as u32) + 4,
        (this + 0x524) as u32,
        0,
    );

    // observed: the export reads `+0x540` here, not the `+0x544` model.
    let track = call2(
        W98_FN_8023A200,
        (this + 0x540) as u32,
        crate::platform::rel(W98_STR_BASABASA_FLY) as u32,
    );
    crate::game::layouts::DaEnBasa::at(this as usize).set_unk_66c(track);
    let mut animation_and_track = crate::platform::GuestLocal::new( [animation, track]);
    let mut track_slot = crate::platform::GuestLocal::new( [track]);
    call6(
        W98_FN_80166830,
        (this + 0x670) as u32,
        animation_and_track.as_mut_ptr() as u32,
        track_slot.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    call5(
        W98_FN_80166BD0,
        (this + 0x670) as u32,
        (this + 0x58C) as u32,
        track_slot.as_mut_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x58C) as u32,
        (this + 0x670) as u32,
    );
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() == 0 {
        call3_f64(
            W98_FN_80166EF0,
            read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
            (this + 0x670) as u32,
            0,
        );
    } else {
        call3_f64(
            W98_FN_80166EF0,
            read_f32(crate::platform::rel(W98_DAT_80B2AC34)) as f64,
            (this + 0x670) as u32,
            0,
        );
    }
    call3_f64(
        W98_FN_80166F10,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x670) as u32,
        0,
    );
}

/// Loads the eye model `basa_eye_light` and binds its `eye_wait` clip.
///
/// The model goes to `+0x548`, the holder to `+0x69C`, the clip record to
/// `+0x6DC` and the controller to `+0x718`. Unlike the two other binders this
/// one ends with the clip-range call `0x8016A2A0(holder, -1, 0x8C)`.
///
/// # Original
/// - Ghidra: `FUN_80a0aa10` at `0x80A0AA10` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0aa10_FUN_80a0aa10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Allocates the eye model and writes `+0x548`, `+0x69C`, `+0x6DC`, `+0x714`
/// and `+0x718`.
///
/// # Safety
/// The resource manager and the eye holder must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the `-1`/`0x8C` range arguments of
/// `0x8016A2A0` are engine values whose meaning is not established.
pub unsafe fn fn_80a0aa10(this: usize) {
    let model = call3(
        W98_FN_800DF180,
        platform::read_u32(W98_DAT_8042A038) + 4,
        crate::platform::rel(W98_STR_BASABASA) as u32,
        crate::platform::rel(W98_STR_BASABASA_BRRES) as u32,
    );
    crate::game::layouts::DaEnBasa::at(this as usize).set_unk_548(model);

    let animation = call2(W98_FN_80239E30, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_MODEL) as u32);
    let mut animation_slot = crate::platform::GuestLocal::new( [animation]);
    call6(
        W98_FN_80169D90,
        (this + 0x69C) as u32,
        animation_slot.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(W98_FN_80064BD0, (this + 0x69C) as u32);

    let clip = call2(W98_FN_8023A0B0, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_WAIT) as u32);
    let mut animation_and_clip = crate::platform::GuestLocal::new( [animation, clip]);
    call5(
        W98_FN_801650D0,
        (this + 0x6DC) as u32,
        animation_and_clip.as_mut_ptr() as u32,
        (animation_and_clip.as_mut_ptr() as u32) + 4,
        (this + 0x524) as u32,
        0,
    );

    let track = call2(W98_FN_8023A200, (this + 0x548) as u32, crate::platform::rel(W98_STR_EYE_WAIT) as u32);
    crate::game::layouts::DaEnBasa::at(this as usize).set_unk_714(track);
    let mut animation_and_track = crate::platform::GuestLocal::new( [animation, track]);
    let mut track_slot = crate::platform::GuestLocal::new( [track]);
    call6(
        W98_FN_80166830,
        (this + 0x718) as u32,
        animation_and_track.as_mut_ptr() as u32,
        track_slot.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    call3(W98_FN_8016A2A0, (this + 0x69C) as u32, 0xFFFF_FFFF, 0x8C);
}

/// Places the fly model from the actor position and the three halfword angles.
///
/// The matrix at `+0x7C` is rebuilt from `+0xAC..+0xB4` (`0x80064AF0` +
/// `0x801C0BD0`), rotated by `+0x102`, offset by `8.0`, rotated by `+0x100`,
/// offset by `-8.0`, rotated by `+0x104`, and committed to the `+0x54C` holder.
/// The two position copies at `+0x770`/`+0x764` are refreshed, then the eye
/// model is placed when `+0x750` is set and `+0x390` is clear: if the actor
/// carries state `0x80B6EC98` the eye copies the fly model's matrix, otherwise
/// it is put at `(x, y + 16.0, 7250.0)` with the opposite heading and roll
/// `0x8000`.
///
/// # Original
/// - Ghidra: `FUN_80a0adc0` at `0x80A0ADC0` (548 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0adc0_FUN_80a0adc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with live `+0x54C` and `+0x69C` holders.
///
/// # Side effects
/// Rebuilds the `+0x7C` matrix, writes both model holders, reads `+0x390`,
/// `+0x394`, `+0x750`, and calls the `+0x394` sub-object twice.
///
/// # Safety
/// The holders, the matrix scratch and the `+0x394` sub-object must be valid.
///
/// # Confidence
/// medium - the matrix sequence and the two branches are literal; the
/// `+0x394` sub-object slot `+0x28` and the state test are identified by shape
/// only.
pub unsafe fn fn_80a0adc0(this: usize) {
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z();
    let mut position = crate::platform::GuestLocal::new( [x, y, z]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    // observed: convert the world position + rotation into a matrix.
    call3(
        W98_FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        W98_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );

    let mut yaw = crate::platform::GuestLocal::new( [rotation[1], 0]);
    call2(W98_FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        W98_FN_801C0BD0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC3C)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        W98_FN_801C0540,
        (this + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    let mut pitch = crate::platform::GuestLocal::new( [rotation[0], 0]);
    call2(W98_FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);

    call4_f64x3(
        W98_FN_801C0BD0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC40)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        W98_FN_801C0540,
        (this + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    let mut roll = crate::platform::GuestLocal::new( [rotation[2], 0]);
    call2(W98_FN_8016EEF0, (this + 0x7C) as u32, roll.as_mut_ptr() as u32);

    call2(W98_FN_8016A170, (this + 0x54C) as u32, (this + 0x7C) as u32);
    call2(W98_FN_8016A150, (this + 0x54C) as u32, (this + 0xDC) as u32);
    call2(W98_FN_8016A1A0, (this + 0x54C) as u32, 0);

    platform::in_frame(crate::platform::rel(0x80A0_B210u32), || fn_80a0b210(this));
    platform::in_frame(crate::platform::rel(0x80A0_B260u32), || fn_80a0b260(this));

    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 && platform::read_u8(this + 0x390) == 0 {
        let sub = this + 0x394;
        let vtable = platform::read_u32(sub) as usize;
        let query = call1(platform::read_u32(vtable + 0x28) as usize, sub as u32) as usize;
        let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
        if object_has_name(query, crate::platform::rel(W98_STATE_80B6EC98), 0x14) != 0 {
            call3(
                W98_FN_80168180,
                (this + 0x54C) as u32,
                2,
                matrix.as_mut_ptr() as u32,
            );
            // observed 0x80A0AF50/0x80A0AF54: the module constant at
            // `0x80B2AC44` (`0x6C` off the `0x80B2ABD8` base) is stored into
            // word 11 of the 48-byte matrix before it is copied out.
            matrix[11] = read_f32(crate::platform::rel(W98_DAT_80B2AC44));
        } else {
            call4_f64x3(
                W98_FN_801C0BD0,
                x as f64,
                (read_f32(crate::platform::rel(W98_DAT_80B2AC48)) + y) as f64,
                read_f32(crate::platform::rel(W98_DAT_80B2AC44)) as f64,
                matrix.as_mut_ptr() as u32,
            );
            let mut opposite = crate::platform::GuestLocal::new( [rotation[1].wrapping_sub(0x8000), 0]);
            call2(
                W98_FN_8016EDD0,
                matrix.as_mut_ptr() as u32,
                opposite.as_mut_ptr() as u32,
            );
            let mut half = crate::platform::GuestLocal::new( [0x8000u16, 0]);
            call2(
                W98_FN_8016EEF0,
                matrix.as_mut_ptr() as u32,
                half.as_mut_ptr() as u32,
            );
        }
        call2(W98_FN_8016A170, (this + 0x69C) as u32, matrix.as_ptr() as u32);
        call2(W98_FN_8016A150, (this + 0x69C) as u32, (this + 0xDC) as u32);
        call2(W98_FN_8016A1A0, (this + 0x69C) as u32, 0);
    }
}

/// Places the wait model and, when enabled, the eye model.
///
/// Same matrix sequence as [`fn_80a0adc0`] with the `4.0`/`-4.0` offsets, the
/// `+0x58C` holder and the `+0x770` position refresh. The eye branch runs only
/// when `+0x750` is set and `+0x390` is clear; it copies the wait model's
/// matrix and places the eye at `(x, y + 16.0, 7250.0)`.
///
/// # Original
/// - Ghidra: `FUN_80a0b080` at `0x80A0B080` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b080_FUN_80a0b080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with live `+0x58C` and `+0x69C` holders.
///
/// # Side effects
/// Rebuilds the `+0x7C` matrix and writes both holders.
///
/// # Safety
/// The holders and the matrix scratch must be valid.
///
/// # Confidence
/// medium - the sequence is literal; the reason the eye branch has no state
/// test here (unlike [`fn_80a0adc0`]) is not established.
pub unsafe fn fn_80a0b080(this: usize) {
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z();
    let mut position = crate::platform::GuestLocal::new( [x, y, z]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        W98_FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        W98_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );

    let mut yaw = crate::platform::GuestLocal::new( [rotation[1], 0]);
    call2(W98_FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        W98_FN_801C0BD0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC4C)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        W98_FN_801C0540,
        (this + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    let mut pitch = crate::platform::GuestLocal::new( [rotation[0], 0]);
    call2(W98_FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);

    call4_f64x3(
        W98_FN_801C0BD0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC50)) as f64,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        W98_FN_801C0540,
        (this + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    let mut roll = crate::platform::GuestLocal::new( [rotation[2], 0]);
    call2(W98_FN_8016EEF0, (this + 0x7C) as u32, roll.as_mut_ptr() as u32);

    call2(W98_FN_8016A170, (this + 0x58C) as u32, (this + 0x7C) as u32);
    call2(W98_FN_8016A150, (this + 0x58C) as u32, (this + 0xDC) as u32);
    call2(W98_FN_8016A1A0, (this + 0x58C) as u32, 0);

    platform::in_frame(crate::platform::rel(0x80A0_B2B0u32), || fn_80a0b2b0(this));

    if crate::game::layouts::DaEnBasa::at(this as usize).unk_750() != 0 && platform::read_u8(this + 0x390) == 0 {
        let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
        call3(
            W98_FN_80168180,
            (this + 0x58C) as u32,
            0,
            matrix.as_mut_ptr() as u32,
        );
        // observed 0x80A0B1CC/0x80A0B1D4: the module constant at `0x80B2AC44`
        // (`0x6C` off the `0x80B2ABD8` base) patches word 11 of the 48-byte
        // matrix before the copy.
        matrix[11] = read_f32(crate::platform::rel(W98_DAT_80B2AC44));
        call2(W98_FN_8016A170, (this + 0x69C) as u32, matrix.as_ptr() as u32);
        call2(W98_FN_8016A150, (this + 0x69C) as u32, (this + 0xDC) as u32);
        call2(W98_FN_8016A1A0, (this + 0x69C) as u32, 0);
    }
}

/// Copies the wait holder's joint-0 matrix into the actor's `+0x770` scratch.
///
/// # Original
/// - Ghidra: `FUN_80a0b210` at `0x80A0B210` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b210_FUN_80a0b210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Reads the `+0x54C` holder and writes 48 bytes at `+0x770`.
///
/// # Safety
/// The holder and the `+0x770` scratch must be valid.
///
/// # Confidence
/// medium - the two calls are literal; the role of `+0x770` is inferred from
/// its use as a matrix source in the same family.
pub unsafe fn fn_80a0b210(this: usize) {
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 52]);
    call3(
        W98_FN_80168180,
        (this + 0x54C) as u32,
        0,
        scratch.as_mut_ptr() as u32,
    );
    call2(
        W98_FN_8016F130,
        scratch.as_mut_ptr() as u32,
        (this + 0x770) as u32,
    );
}

/// Copies the wait holder's joint-2 matrix into the actor's `+0x764` scratch.
///
/// # Original
/// - Ghidra: `FUN_80a0b260` at `0x80A0B260` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b260_FUN_80a0b260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Reads the `+0x54C` holder at slot `2` and writes 48 bytes at `+0x764`.
///
/// # Safety
/// The holder and the `+0x764` scratch must be valid.
///
/// # Confidence
/// medium - the two calls are literal; the meaning of the slot-2 matrix is not
/// established.
pub unsafe fn fn_80a0b260(this: usize) {
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 52]);
    call3(
        W98_FN_80168180,
        (this + 0x54C) as u32,
        2,
        scratch.as_mut_ptr() as u32,
    );
    call2(
        W98_FN_8016F130,
        scratch.as_mut_ptr() as u32,
        (this + 0x764) as u32,
    );
}

/// Copies the fly holder's joint-0 matrix into the actor's `+0x770` scratch.
///
/// # Original
/// - Ghidra: `FUN_80a0b2b0` at `0x80A0B2B0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b2b0_FUN_80a0b2b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Side effects
/// Reads the `+0x58C` holder and writes 48 bytes at `+0x770`.
///
/// # Safety
/// The holder and the `+0x770` scratch must be valid.
///
/// # Confidence
/// medium - the two calls are literal; the role of `+0x770` is inferred.
pub unsafe fn fn_80a0b2b0(this: usize) {
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 52]);
    call3(
        W98_FN_80168180,
        (this + 0x58C) as u32,
        0,
        scratch.as_mut_ptr() as u32,
    );
    call2(
        W98_FN_8016F130,
        scratch.as_mut_ptr() as u32,
        (this + 0x770) as u32,
    );
}

/// Frees one object and returns it, without the null guard of
/// [`fn_80a0a240`].
///
/// # Original
/// - Ghidra: `FUN_80a0b5a0` at `0x80A0B5A0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b5a0_FUN_80a0b5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to release; may be null.
/// - `mode` - when positive, the heap release runs.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// For a non-null `this` and positive `mode`, calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// medium - the guard and the release are literal; the argument of
/// `0x802B9280` is dropped by the decompiler here (the sibling copies pass
/// `this`).
pub unsafe fn fn_80a0b5a0(this: usize, mode: i32) -> usize {
    if this != 0 && mode > 0 {
        call1(W98_FN_802B9280, this as u32);
    }
    this
}

/// Switches the fly model to the `fly` clip and resets the dive heading.
///
/// Binds the `+0x604` record to the `+0x58C` holder with blend `0.0`, sets the
/// holder speed to `2.0`, clears the `+0x100` angle and installs the
/// side-selected halfword heading at `+0x102`.
///
/// # Original
/// - Ghidra: `FUN_80a0b5e0` at `0x80A0B5E0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b5e0_FUN_80a0b5e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor whose fly model is loaded.
///
/// # Side effects
/// Writes `+0x100` and `+0x102` and drives the fly holder.
///
/// # Safety
/// The fly model, the `+0x604` record and the holder must be valid.
///
/// # Confidence
/// medium - the bind sequence is literal; the heading table's two entries
/// (`0x1560`, `-0x1560`) are raw angle units, not degrees.
pub unsafe fn fn_80a0b5e0(this: usize) {
    let clip = call2(W98_FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W98_STR_CLIP_FLY) as u32);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W98_FN_801651F0,
        (this + 0x604) as u32,
        (this + 0x58C) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W98_FN_80169F80,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x58C) as u32,
        (this + 0x604) as u32,
    );
    call2_f64(
        W98_FN_801680E0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC38)) as f64,
        (this + 0x604) as u32,
    );
    call2_f64(
        W98_FN_80168FE0,
        read_f32(crate::platform::rel(W98_DAT_80B2AC64)) as f64,
        (this + 0x604) as u32,
    );
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0) as i16);
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(W98_DAT_80B2AC08) + side * 2)) as i16);
}

/// Installs the default hit record at `+0x414` and marks it active.
///
/// The first word comes from the `main.dol` table at `0x8042C1B0`, indexed by
/// the nearest-player byte returned by `0x80096240`. The next six words are the
/// actor's own template at `0x80B2AC6C..+0x80`; `+0x430` stores the player
/// byte and `+0x431` the high byte of the word at `0x80B2AC84`.
///
/// # Original
/// - Ghidra: `FUN_80a0b690` at `0x80A0B690` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b690_FUN_80a0b690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor with a writable `+0x414..+0x432` block.
///
/// # Side effects
/// Writes the nine-word hit record; no calls with observable output.
///
/// # Safety
/// `this` must be writable and the player table must be mapped.
///
/// # Confidence
/// medium - every store and the table index are literal; the record layout is
/// the one already documented for [`install_default_attack_block`], but its field meanings are
/// still unresolved.
pub unsafe fn fn_80a0b690(this: usize) {
    let index = call2(W98_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(platform::read_u32(W98_TBL_8042C1B0 + index as usize * 4)));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC6C))));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC70))));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC74))));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC78)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC7C)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(crate::platform::rel(W98_DAT_80B2AC80)));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(index);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot((platform::read_u32(crate::platform::rel(W98_DAT_80B2AC84)) >> 16) as u8);
}

/// Classifies which side of the latched player the actor is on.
///
/// With `+0x74C` negative the engine's nearest-player byte is used. Otherwise
/// the latched slot is looked up; a missing player falls back to the same
/// byte, and a live player gives `0` when `this.x <= player.x` and `1`
/// otherwise, exactly the `clz(0.0 <= dx) >> 5` expression of the original.
///
/// # Original
/// - Ghidra: `FUN_80a0b770` at `0x80A0B770` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b770_FUN_80a0b770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Returns
/// The side byte: `0` when the player is to the right, `1` otherwise.
///
/// # Side effects
/// One player lookup and, on the slow path, one nearest-player query.
///
/// # Safety
/// The actor and the returned player must be readable.
///
/// # Confidence
/// medium - the comparison and the `clz` are literal; the naming of the side
/// as left/right follows [`da_en_basa_initialize_state_fly`], which stores `1.0`/`-1.0` from the
/// same index.
pub unsafe fn fn_80a0b770(this: usize) -> u32 {
    let slot = crate::game::layouts::DaEnBasa::at(this as usize).unk_74c() as i8;
    if slot < 0 {
        return call2(W98_FN_80096240, this as u32, (this + 0xAC) as u32) & 0xFF;
    }
    let target = call1(W98_FN_8005F900, (slot as i32) as u32) as usize;
    if target == 0 {
        return call2(W98_FN_80096240, this as u32, (this + 0xAC) as u32) & 0xFF;
    }
    // observed 0x80A0B7BC..D8: f1 = player.x, f0 = this.x, `cror 2,1,2` then
    // the `cntlzw` fold returns 1 exactly when player.x > this.x.
    if read_f32(target + 0xAC) <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
        0
    } else {
        1
    }
}

/// Latches the player slot from the current target when it carries the
/// expected state.
///
/// `+0x75C` is resolved through `0x80162D00`; the resulting actor's
/// `+0x394` sub-object is asked for its state and that state must carry
/// `0x80B6EC58`. When it does, the target's `+0x74C` byte is copied to this
/// actor and the function reports success.
///
/// # Original
/// - Ghidra: `FUN_80a0b7f0` at `0x80A0B7F0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b7f0_FUN_80a0b7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `basabasa` actor.
///
/// # Returns
/// `1` when the slot was latched, `0` otherwise.
///
/// # Side effects
/// May write `+0x74C` and performs two virtual calls.
///
/// # Safety
/// The target handle, the target actor and its `+0x394` vtable must be valid.
///
/// # Confidence
/// medium - the guards and the copy are literal; the argument of the dropped
/// `+0x28` virtual call is inferred from the identical call in
/// [`fn_80a0adc0`].
pub unsafe fn fn_80a0b7f0(this: usize) -> u32 {
    let handle = crate::game::layouts::DaEnBasa::at(this as usize).unk_75c();
    if handle != 0 {
        let target = call1(W98_FN_80162D00, handle) as usize;
        if target != 0 {
            let sub = target + 0x394;
            let vtable = platform::read_u32(sub) as usize;
            let query = call1(platform::read_u32(vtable + 0x28) as usize, sub as u32) as usize;
            if object_has_name(query, crate::platform::rel(W98_STATE_80B6EC58), 0x14) == 0 {
                crate::game::layouts::DaEnBasa::at(this as usize).set_unk_74c(platform::read_u8(target + 0x74C));
                return 1;
            }
        }
    }
    0
}

// --- The eleven specification bodies ----------------------------------------

/// Walks the `0x83` class list until a node matches this actor.
///
/// # Original
/// - Ghidra: `FUN_80a0b8a0` at `0x80A0B8A0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0b8a0_FUN_80a0b8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x754` class word is matched.
/// - `cursor`: lookup cursor; `0` starts the walk.
///
/// # Returns
/// The first node whose `+0x754` matches and whose `+0x758` is non-zero, or `0`.
///
/// # Side effects
/// Calls `0x80162D50(0x83, cursor)`; recurses with `cursor = found`.
///
/// # Safety
/// `this` must be live and the class list must be walkable.
///
/// # Confidence
/// high - the guard, both loads and the recursive `bl` (with `r4 = found`) are
/// literal in the export.
pub unsafe fn fn_80a0b8a0(this: usize, cursor: usize) -> usize {
    let found = call2(W137_FN_80162D50, 0x83, cursor as u32) as usize;
    if found == 0 {
        return 0;
    }
    if crate::game::layouts::DaEnBasa::at(this as usize).unk_754() == platform::read_u32(found + 0x754)
        && platform::read_u32(found + 0x758) != 0
    {
        return found;
    }
    platform::in_frame(crate::platform::rel(0x80A0_B8A0u32), || fn_80a0b8a0(this, found))
}
