//! `daEnBasa_c`: 9 functions.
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
pub unsafe fn fn_80a0b910(this: usize) {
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
pub unsafe fn fn_80a0ba80(this: usize) {
    let gate = call5_f64x2(
        W98_FN_800709C0,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        (read_f32(crate::platform::rel(W98_DAT_80B2AC30)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y()) as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        platform::read_u8(platform::read_u8(this + 0x391) as usize + W98_DAT_8042BB18) as u32,
        0x859,
    );
    if gate == 0 {
        fn_80a0b690(this);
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

/// Unconditional twin of [`fn_80a0b910`] that also arms state word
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
pub unsafe fn fn_80a0bbe0(this: usize) {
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
pub unsafe fn fn_80a0bef0(this: usize) {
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
pub unsafe fn fn_80a0bfe0(this: usize) {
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
            + (read_f32(W98_DAT_80429E00 + 0x3C) - read_f32(W98_DAT_80429E00 + 0x44));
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
pub unsafe fn fn_80a0c160(this: usize) {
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

    let side = fn_80a0b770(this) as u8;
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
pub unsafe fn fn_80a0c2d0(this: usize) {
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
            side = if read_f32(crate::platform::rel(W98_DAT_80B2AC38)) <= target_position[0] - self_position[0] {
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
pub unsafe fn fn_80a0c470(this: usize) {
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
pub unsafe fn fn_80a0bd20(this: usize) {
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
        let mut offset = crate::platform::GuestLocal::new( [0u32; 1]);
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
