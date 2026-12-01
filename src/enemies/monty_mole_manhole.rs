//! `daEnManholeChoropu_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Sets the throw timer from the `Disappear` predicate and releases the effects.
///
/// # Original
/// - Ghidra: `FUN_80abe790` at `0x80ABE790` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe790_FUN_80abe790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Writes the `+0x5F8` timer (`1` when the `+0x394` sub-object reports the
/// `0x80B75818` state, `90` otherwise); when `+0x6FC == 2` or `+0x524 == 0`
/// it releases `+0x148` and `+0x608` and clears `+0x6FC`.
///
/// # Safety
/// The `+0x394` sub-object and both effect subsystems must be live.
///
/// # Confidence
/// medium - both virtual calls and every store are literal; `0x80B75818` is the
/// `StateID_Disappear` entry word from the class table.
pub unsafe fn fn_80abe790(actor: usize) {
    let sub = actor + 0x394;
    let sub_vtable = platform::read_u32(sub) as usize;
    let object = call1(platform::read_u32(sub_vtable + 0x2C) as usize, sub as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let matched = call2(
        platform::read_u32(object_vtable + 0x14) as usize,
        object as u32,
        crate::platform::rel(W120_STATE_80B75818) as u32,
    );
    platform::write_u32(actor + 0x5F8, if matched == 0 { 1 } else { 0x5A });

    if platform::read_i32(actor + 0x6FC) == 2 || platform::read_u8(actor + 0x524) == 0 {
        call1(W120_FN_8008C380, (actor + 0x148) as u32);
        call1(W120_FN_8007F900, (actor + 0x608) as u32);
        platform::write_u32(actor + 0x6FC, 0);
    }
}

/// Steps the throw hold and enters `StateID_Hide` when its timer expires.
///
/// # Original
/// - Ghidra: `FUN_80abe840` at `0x80ABE840` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe840_FUN_80abe840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Runs the `+0x548` holder's `+0x1C` slot and the `+0x608` step, decrements
/// `+0x5F8`, and switches to `0x80B756D8` at zero.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - the slot, the decrement and the switch are literal.
pub unsafe fn fn_80abe840(actor: usize) {
    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W120_FN_8007FDA0, (actor + 0x608) as u32);
    let remaining = platform::read_i32(actor + 0x5F8) - 1;
    platform::write_i32(actor + 0x5F8, remaining);
    if remaining < 1 {
        switch_state(actor, crate::platform::rel(W120_STATE_80B756D8));
    }
}

/// Binds `throw_1`, plays sound `0x21F` and enters the throw phase.
///
/// # Original
/// - Ghidra: `FUN_80abe8b0` at `0x80ABE8B0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe8b0_FUN_80abe8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Attaches the clip with flag `1`, applies the `1.0`/`0.0` blend pair, emits
/// the `0x21F` sound at `+0xAC`, writes the `(0, 0.75, 0)` velocity triple and
/// sets `+0x360 = 1`.
///
/// # Safety
/// The model at `+0x544` and both holders must be bound.
///
/// # Confidence
/// high - every string, call, constant and store is literal.
pub unsafe fn fn_80abe8b0(actor: usize) {
    let clip = call2(
        W120_FN_8023A0B0,
        (actor + 0x544) as u32,
        crate::platform::rel(W120_STR_80B58090) as u32,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W120_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        W120_FN_801680E0,
        read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
        (actor + 0x588) as u32,
    );
    call3_f64(
        W120_FN_80169F80,
        read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    let mut sound_position = crate::platform::GuestLocal::new( [0u32; 5]);
    call2(
        W120_FN_8006A4B0,
        sound_position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        W120_FN_80197F00,
        platform::read_u32(W120_DAT_80429D5C),
        0x21F,
        sound_position.as_mut_ptr() as u32,
        0,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30138))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// `throw_1` step: raises the actor and enters `StateID_Search`.
///
/// # Original
/// - Ghidra: `FUN_80abe990` at `0x80ABE990` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe990_FUN_80abe990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Updates the side byte, turns `+0x102` toward the `0x8042C1A4` target, clamps
/// `+0xB0`, and switches to `0x80B75758` after the `0x14`-frame timer when the
/// turn finished.
///
/// # Safety
/// The holders, the effect driver and the physics helpers must be usable.
///
/// # Confidence
/// medium - every branch is literal; the state name comes from the class table
/// and the `0x8042C1A4` per-side angle table contents are not established.
pub unsafe fn fn_80abe990(actor: usize) {
    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W120_FN_8007FDA0, (actor + 0x608) as u32);
    fn_80abddc0(actor);

    let side = call2(W120_FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    let target =
        platform::read_u16(W120_TBL_8042C1A4 + side as usize * 2) as i16 as i32;
    let arrived = call3(
        W120_FN_8015F4F0,
        (actor + 0x102) as u32,
        target as u32,
        0x400,
    );

    if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 1 {
        call1(W120_FN_8006CD40, actor as u32);
        let limit = read_f32(crate::platform::rel(W120_DAT_80B3013C)) + read_f32(actor + 0x600);
        if limit <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y() {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(limit);
            platform::write_u32(actor + 0x5F8, 0x14);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
        if read_f32(crate::platform::rel(W120_DAT_80B30140)) + read_f32(actor + 0x600) <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y() {
            if platform::read_u8(actor + 0x524) == 0 {
                call1(W120_FN_8007F950, (actor + 0x608) as u32);
                call1(W120_FN_8008C330, (actor + 0x148) as u32);
                crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30110))));
                platform::write_u32(actor + 0x6FC, 1);
            } else {
                call1(W120_FN_8008C330, (actor + 0x148) as u32);
                crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30144))));
            }
        }
    } else if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 2 {
        let remaining = platform::read_i32(actor + 0x5F8) - 1;
        platform::write_i32(actor + 0x5F8, remaining);
        if remaining < 1 && arrived != 0 {
            switch_state(actor, crate::platform::rel(W120_STATE_80B75758));
        }
    }
}

/// Binds `throw_2` and enters the throw phase.
///
/// # Original
/// - Ghidra: `FUN_80abeb00` at `0x80ABEB00` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abeb00_FUN_80abeb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Attaches the clip with flag `0`, applies the `1.0`/`0.0` blend pair and sets
/// `+0x360 = 1`.
///
/// # Safety
/// The model and both holders must be bound.
///
/// # Confidence
/// high - the string and all four calls are literal.
pub unsafe fn fn_80abeb00(actor: usize) {
    let clip = call2(
        W120_FN_8023A0B0,
        (actor + 0x544) as u32,
        crate::platform::rel(W120_STR_80B58098) as u32,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W120_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call2_f64(
        W120_FN_801680E0,
        read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
        (actor + 0x588) as u32,
    );
    call3_f64(
        W120_FN_80169F80,
        read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// `throw_2` step: waits `0x4B` frames and enters `StateID_AppearFull`.
///
/// # Original
/// - Ghidra: `FUN_80abeb90` at `0x80ABEB90` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abeb90_FUN_80abeb90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Updates the side byte and the `+0x102` turn, starts the `0x4B`-frame timer,
/// and switches to `0x80B75798` when the timer expires and the turn finished.
///
/// # Safety
/// The holders, the effect driver and the physics helpers must be usable.
///
/// # Confidence
/// high - the timer, the turn test and the switch are literal.
pub unsafe fn fn_80abeb90(actor: usize) {
    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W120_FN_8007FDA0, (actor + 0x608) as u32);
    fn_80abddc0(actor);

    let side = call2(W120_FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    let target =
        platform::read_u16(W120_TBL_8042C1A4 + side as usize * 2) as i16 as i32;
    let arrived = call3(
        W120_FN_8015F4F0,
        (actor + 0x102) as u32,
        target as u32,
        0x400,
    );

    if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 1 {
        platform::write_u32(actor + 0x5F8, 0x4B);
        crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
    } else if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 2 {
        let remaining = platform::read_i32(actor + 0x5F8) - 1;
        platform::write_i32(actor + 0x5F8, remaining);
        if remaining < 1 && arrived != 0 {
            switch_state(actor, crate::platform::rel(W120_STATE_80B75798));
        }
    }
}

/// Binds `throw_3`, plays sound `0x220` and seeds the two velocity triples.
///
/// # Original
/// - Ghidra: `FUN_80abec70` at `0x80ABEC70` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abec70_FUN_80abec70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0 = (0, 1.1, 0)`, `+0xF4..+0xFC = (0, 7, 0)`,
/// `+0x114 = -0.3`, clears `+0x6EC` and sets `+0x360 = 1`.
///
/// # Safety
/// The model and both holders must be bound.
///
/// # Confidence
/// high - every string, call, constant and store is literal.
pub unsafe fn fn_80abec70(actor: usize) {
    let clip = call2(
        W120_FN_8023A0B0,
        (actor + 0x544) as u32,
        crate::platform::rel(W120_STR_80B580A0) as u32,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W120_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        W120_FN_801680E0,
        read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
        (actor + 0x588) as u32,
    );
    call3_f64(
        W120_FN_80169F80,
        read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    let mut sound_position = crate::platform::GuestLocal::new( [0u32; 5]);
    call2(
        W120_FN_8006A4B0,
        sound_position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        W120_FN_80197F00,
        platform::read_u32(W120_DAT_80429D5C),
        0x220,
        sound_position.as_mut_ptr() as u32,
        0,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30148))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B3014C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30150))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    platform::write_u8(actor + 0x6EC, 0);
}

/// `throw_3` step: lowers the actor and enters `StateID_Attack`.
///
/// # Original
/// - Ghidra: `FUN_80abed70` at `0x80ABED70` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abed70_FUN_80abed70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Clamps `+0xB0` to `+0x600 + 14`, arms `+0x6EC`/`+0x118`, runs the two base
/// steps, and switches to `0x80B757D8` after the `0x0F`-frame timer.
///
/// # Safety
/// The holders and the physics helpers must be usable.
///
/// # Confidence
/// medium - the clamp, the flag and the timer are literal; the `+0x118` role
/// is unknown.
pub unsafe fn fn_80abed70(actor: usize) {
    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W120_FN_8007FDA0, (actor + 0x608) as u32);
    fn_80abddc0(actor);

    if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 1 {
        let mut limit = read_f32(crate::platform::rel(W120_DAT_80B30154)) + read_f32(actor + 0x600);
        if limit <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y() && platform::read_u8(actor + 0x6EC) == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(limit);
            platform::write_u8(actor + 0x6EC, 1);
            crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30128))));
        }
        call1(W120_FN_8006CD40, actor as u32);
        if platform::read_u8(actor + 0x6EC) != 0 {
            call1(W120_FN_8006CE70, actor as u32);
        }
        limit = read_f32(crate::platform::rel(W120_DAT_80B30154)) + read_f32(actor + 0x600);
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= limit && platform::read_u8(actor + 0x6EC) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(limit);
            platform::write_u32(actor + 0x5F8, 0x0F);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 2 {
        let remaining = platform::read_i32(actor + 0x5F8) - 1;
        platform::write_i32(actor + 0x5F8, remaining);
        if remaining < 1 {
            switch_state(actor, crate::platform::rel(W120_STATE_80B757D8));
        }
    }
}

/// Binds `throw_4_left_hand`/`throw_4_right_hand` and starts the grab.
///
/// # Original
/// - Ghidra: `FUN_80abeeb0` at `0x80ABEEB0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abeeb0_FUN_80abeeb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; side byte at `+0x348`.
///
/// # Side effects
/// Stores the nearest player index at `+0x5F4`, the spawned object at `+0x5F0`,
/// writes the child target, sets `+0x704 = 1` and `+0x360 = 1`.
///
/// # Safety
/// The model, both holders, the player table and the effect system must be
/// usable.
///
/// # Confidence
/// medium - every call and store is literal; the roles of `+0x5F4`/`+0x5F0`
/// come from the two helpers that produce them.
pub unsafe fn fn_80abeeb0(actor: usize) {
    let name = if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
        crate::platform::rel(W120_STR_80B580A8)
    } else {
        crate::platform::rel(W120_STR_80B580BC)
    };
    let clip = call2(W120_FN_8023A0B0, (actor + 0x544) as u32, name as u32);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W120_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        W120_FN_801680E0,
        read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
        (actor + 0x588) as u32,
    );
    call3_f64(
        W120_FN_80169F80,
        read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );

    let player = fn_80abdf80(actor);
    platform::write_i32(actor + 0x5F4, player);
    let spawned = fn_80abe3c0(actor);
    platform::write_u32(actor + 0x5F0, spawned);
    fn_80abe630(actor);
    let side = if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
        1
    } else {
        0
    };
    fn_80abe4a0(actor, side, 0);
    platform::write_u8(actor + 0x704, 1);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// `throw_4` step: follows the clip and enters `StateID_Disappear`.
///
/// # Original
/// - Ghidra: `FUN_80abef90` at `0x80ABEF90` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abef90_FUN_80abef90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Reads the `+0x588` clip frame, either re-seats the child (frames below
/// `47.0`) or updates its flags, and switches to `0x80B75818` after the
/// 10-frame timer.
///
/// # Safety
/// The clip holders and the child handle must be usable.
///
/// # Confidence
/// medium - the frame compare and both branches are literal; the two engine
/// queries and the child writes are inferred from their position.
pub unsafe fn fn_80abef90(actor: usize) {
    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W120_FN_8007FDA0, (actor + 0x608) as u32);
    fn_80abddc0(actor);
    let side = if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
        1
    } else {
        0
    };

    if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 1 {
        platform::write_u8(actor + 0x704, 0);
        let frame = call1_ret_f32(W120_FN_80168080, (actor + 0x588) as u32) as f64;
        if read_f32(crate::platform::rel(W120_DAT_80B30158)) as f64 <= frame {
            let reached = call2_f64(
                W120_FN_801690E0,
                read_f32(crate::platform::rel(W120_DAT_80B30158)) as f64,
                (actor + 0x588) as u32,
            );
            if reached == 0 {
                if call1(W120_FN_80169020, (actor + 0x588) as u32) != 0 {
                    platform::write_u32(actor + 0x5F8, 10);
                    crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
                }
            } else {
                fn_80abe4a0(actor, side, 1);
                fn_80abe450(actor, side);
            }
        } else {
            fn_80abe4a0(actor, side, 0);
            platform::write_u8(actor + 0x704, 1);
        }
    } else if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 2 {
        let remaining = platform::read_i32(actor + 0x5F8) - 1;
        platform::write_i32(actor + 0x5F8, remaining);
        if remaining < 1 {
            switch_state(actor, crate::platform::rel(W120_STATE_80B75818));
        }
    }
}

/// Binds `throw_5` and seeds the fifth velocity pair.
///
/// # Original
/// - Ghidra: `FUN_80abf0e0` at `0x80ABF0E0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abf0e0_FUN_80abf0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Applies the `1.2` clip rate, writes `+0xE8..+0xF0 = (0, 0.75, 0)`,
/// `+0xF4..+0xFC = (0, 5, 0)`, `+0x114 = -0.1875` and clears `+0x6EC`.
///
/// # Safety
/// The model and both holders must be bound.
///
/// # Confidence
/// high - every string, call, constant and store is literal.
pub unsafe fn fn_80abf0e0(actor: usize) {
    let clip = call2(
        W120_FN_8023A0B0,
        (actor + 0x544) as u32,
        crate::platform::rel(W120_STR_80B580D0) as u32,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W120_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        W120_FN_801680E0,
        read_f32(crate::platform::rel(W120_DAT_80B3015C)) as f64,
        (actor + 0x588) as u32,
    );
    call3_f64(
        W120_FN_80169F80,
        read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30138))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30160))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B3013C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B300F4))));
    platform::write_u8(actor + 0x6EC, 0);
}

/// `throw_5` step: snaps to the ground, spawns the landing smoke and hides.
///
/// # Original
/// - Ghidra: `FUN_80abf1a0` at `0x80ABF1A0` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abf1a0_FUN_80abf1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Clamps `+0xB0`, may release `+0x148`/`+0x608`, and on the final descent
/// raises the `Wm_en_landsmoke` effect, plays sound `0x221` and switches to
/// `0x80B756D8`.
///
/// # Safety
/// The clip holders, the effect system and the physics helpers must be usable.
///
/// # Confidence
/// medium - every branch and store is literal; the six-word smoke argument
/// block mixes the `+0x5FC` word with two image floats whose roles are inferred.
pub unsafe fn fn_80abf1a0(actor: usize) {
    let holder = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W120_FN_8007FDA0, (actor + 0x608) as u32);
    fn_80abddc0(actor);

    let limit = read_f32(crate::platform::rel(W120_DAT_80B30154)) + read_f32(actor + 0x600);
    if limit <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y() && platform::read_u8(actor + 0x6EC) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(limit);
        platform::write_u8(actor + 0x6EC, 1);
        crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(W120_DAT_80B30128))));
    }
    call1(W120_FN_8006CD40, actor as u32);
    if platform::read_u8(actor + 0x6EC) != 0 {
        call1(W120_FN_8006CE70, actor as u32);
    }

    let base = read_f32(actor + 0x600);
    if base < crate::game::layouts::DBaseActor::at(actor as usize).pos().y() || platform::read_u8(actor + 0x6EC) == 0 {
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= read_f32(crate::platform::rel(W120_DAT_80B30108)) + base
            && platform::read_u8(actor + 0x524) == 0
        {
            call1(W120_FN_8008C380, (actor + 0x148) as u32);
            call1(W120_FN_8007F900, (actor + 0x608) as u32);
            platform::write_u32(actor + 0x6FC, 0);
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(base);
        if call1(W120_FN_80169020, (actor + 0x588) as u32) != 0 {
            let mut origin = crate::platform::GuestLocal::new( [0u32; 3]);
            origin[0] = platform::read_u32(actor + 0x5FC);
            origin[1] = (read_f32(crate::platform::rel(W120_DAT_80B30164)) + base).to_bits();
            origin[2] = platform::read_u32(crate::platform::rel(W120_DAT_80B30168));
            let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(W120_DAT_80B30120)); 3]);
            call5(
                W120_FN_8016C890,
                crate::platform::rel(W120_STR_80B580D8) as u32,
                0,
                origin.as_mut_ptr() as u32,
                0,
                scale.as_mut_ptr() as u32,
            );
            let mut sound_position = crate::platform::GuestLocal::new( [0u32; 5]);
            call2(
                W120_FN_8006A4B0,
                sound_position.as_mut_ptr() as u32,
                (actor + 0xAC) as u32,
            );
            call4(
                W120_FN_80197F00,
                platform::read_u32(W120_DAT_80429D5C),
                0x221,
                sound_position.as_mut_ptr() as u32,
                0,
            );
            switch_state(actor, crate::platform::rel(W120_STATE_80B756D8));
        }
    }
}

/// Per-frame hook: re-seats the child while the `+0x704` flag is set.
///
/// # Original
/// - Ghidra: `FUN_80abf650` at `0x80ABF650` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abf650_FUN_80abf650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Calls `0x800A81E0` and, when `+0x704 != 0`, [`fn_80abe4a0`] with mode `0`.
///
/// # Safety
/// The actor and the child handle must be live.
///
/// # Confidence
/// medium - the guard and the call are literal; `0x800A81E0` has no
/// established name.
pub unsafe fn fn_80abf650(actor: usize) {
    call1(W120_FN_800A81E0, actor as u32);
    if platform::read_u8(actor + 0x704) != 0 {
        let side = if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
            1
        } else {
            0
        };
        fn_80abe4a0(actor, side, 0);
    }
}
