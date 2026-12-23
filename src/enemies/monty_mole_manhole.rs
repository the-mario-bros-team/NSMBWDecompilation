//! `daEnManholeChoropu_c`: 41 functions.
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
    platform::in_frame(crate::platform::rel(0x80AB_DDC0u32), || fn_80abddc0(actor));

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
    platform::in_frame(crate::platform::rel(0x80AB_DDC0u32), || fn_80abddc0(actor));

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
    platform::in_frame(crate::platform::rel(0x80AB_DDC0u32), || fn_80abddc0(actor));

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

    let player = platform::in_frame(crate::platform::rel(0x80AB_DF80u32), || fn_80abdf80(actor));
    platform::write_i32(actor + 0x5F4, player);
    let spawned = platform::in_frame(crate::platform::rel(0x80AB_E3C0u32), || fn_80abe3c0(actor));
    platform::write_u32(actor + 0x5F0, spawned);
    platform::in_frame(crate::platform::rel(0x80AB_E630u32), || fn_80abe630(actor));
    let side = if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
        1
    } else {
        0
    };
    platform::in_frame(crate::platform::rel(0x80AB_E4A0u32), || fn_80abe4a0(actor, side, 0));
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
    platform::in_frame(crate::platform::rel(0x80AB_DDC0u32), || fn_80abddc0(actor));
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
                platform::in_frame(crate::platform::rel(0x80AB_E4A0u32), || fn_80abe4a0(actor, side, 1));
                platform::in_frame(crate::platform::rel(0x80AB_E450u32), || fn_80abe450(actor, side));
            }
        } else {
            platform::in_frame(crate::platform::rel(0x80AB_E4A0u32), || fn_80abe4a0(actor, side, 0));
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
    platform::in_frame(crate::platform::rel(0x80AB_DDC0u32), || fn_80abddc0(actor));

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
    if !(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= base)
        || platform::read_u8(actor + 0x6EC) == 0
    {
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
        platform::in_frame(crate::platform::rel(0x80AB_E4A0u32), || fn_80abe4a0(actor, side, 0));
    }
}


/// Registers the ten `daEnManholeChoropu_c` states.
///
/// Every name is truncated to two characters in the export, so the Rust keeps
/// the exact prefixes: `H_`, `Ap_`, `Se_`, `Ap_` (second), `At_`, `Di_`,
/// `Di_` (death variant), `Di_`, `Ea_`, `Ic_`. The first six share vtable
/// `0x80B586BC` and callback `0x80AC0280`; the last four use death vtable
/// `0x80B58688`, callback `0x80AC02E0`, and extra callbacks from
/// `0x80AC0340..0x80AC0370`.
///
/// # Original
/// - Ghidra: `FUN_80abfa90` at `0x80ABFA90` (2,028 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abfa90_FUN_80abfa90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates ten `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - ten `daEnManholeChoropu_c::StateID_*` strings, truncated by the
/// export but distinct.
pub unsafe fn register_manhole_choropu_states() {
    register_state(
        crate::platform::rel(0x80B7_56C8),
        crate::platform::rel(0x80B7_56D8),
        crate::platform::rel(0x80B5_84F8), // s__daEnManholeChoropu_c__StateID_H_ + 1
        crate::platform::rel(0x80B5_86BC),
        crate::platform::rel(0x80B5_8390),
        crate::platform::rel(0x80AC_0280),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5708),
        crate::platform::rel(0x80B7_5718),
        crate::platform::rel(0x80B5_851C), // StateID_Ap_
        crate::platform::rel(0x80B5_86BC),
        crate::platform::rel(0x80B5_83B4),
        crate::platform::rel(0x80AC_0280),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5748),
        crate::platform::rel(0x80B7_5758),
        crate::platform::rel(0x80B5_8548), // StateID_Se_
        crate::platform::rel(0x80B5_86BC),
        crate::platform::rel(0x80B5_83D8),
        crate::platform::rel(0x80AC_0280),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5788),
        crate::platform::rel(0x80B7_5798),
        crate::platform::rel(0x80B5_8570), // StateID_Ap_ (second)
        crate::platform::rel(0x80B5_86BC),
        crate::platform::rel(0x80B5_83FC),
        crate::platform::rel(0x80AC_0280),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_57C8),
        crate::platform::rel(0x80B7_57D8),
        crate::platform::rel(0x80B5_859C), // StateID_At_
        crate::platform::rel(0x80B5_86BC),
        crate::platform::rel(0x80B5_8420),
        crate::platform::rel(0x80AC_0280),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5808),
        crate::platform::rel(0x80B7_5818),
        crate::platform::rel(0x80B5_85C8), // StateID_Di_
        crate::platform::rel(0x80B5_86BC),
        crate::platform::rel(0x80B5_8444),
        crate::platform::rel(0x80AC_0280),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5848),
        crate::platform::rel(0x80B7_5854),
        crate::platform::rel(0x80B5_85F0), // StateID_Di_ (death variant)
        crate::platform::rel(0x80B5_8688),
        crate::platform::rel(0x80B5_8468),
        crate::platform::rel(0x80AC_02E0),
        Some(call0_ret_u32(crate::platform::rel(0x80AC_0370))),
    );
    register_state(
        crate::platform::rel(0x80B7_5888),
        crate::platform::rel(0x80B7_5894),
        crate::platform::rel(0x80B5_8618), // StateID_Di_
        crate::platform::rel(0x80B5_8688),
        crate::platform::rel(0x80B5_848C),
        crate::platform::rel(0x80AC_02E0),
        Some(call0_ret_u32(crate::platform::rel(0x80AC_0360))),
    );
    register_state(
        crate::platform::rel(0x80B7_58C8),
        crate::platform::rel(0x80B7_58D4),
        crate::platform::rel(0x80B5_8640), // StateID_Ea_
        crate::platform::rel(0x80B5_8688),
        crate::platform::rel(0x80B5_84B0),
        crate::platform::rel(0x80AC_02E0),
        Some(call0_ret_u32(crate::platform::rel(0x80AC_0350))),
    );
    register_state(
        crate::platform::rel(0x80B7_5908),
        crate::platform::rel(0x80B7_5914),
        crate::platform::rel(0x80B5_8664), // StateID_Ic_
        crate::platform::rel(0x80B5_8688),
        crate::platform::rel(0x80B5_84D4),
        crate::platform::rel(0x80AC_02E0),
        Some(call0_ret_u32(crate::platform::rel(0x80AC_0340))),
    );
}

/// First entry of the five-entry skeleton: normalises a state/name descriptor.
///
/// # Original
/// - Ghidra: `FUN_80ac0280` at `0x80AC0280` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0280_FUN_80ac0280.c`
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
pub unsafe fn fn_80ac0280(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`fn_80ac0280`].
///
/// # Original
/// - Ghidra: `FUN_80ac02e0` at `0x80AC02E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac02e0_FUN_80ac02e0.c`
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
/// Same as [`fn_80ac0280`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80ac0280`].
pub unsafe fn fn_80ac02e0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed descriptor pointer `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80ac0340` at `0x80AC0340` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0340_FUN_80ac0340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac0340() -> u32 {
    0x8035_8004
}

/// Returns the fixed descriptor pointer `0x80358084`.
///
/// # Original
/// - Ghidra: `FUN_80ac0350` at `0x80AC0350` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0350_FUN_80ac0350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358084`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac0350() -> u32 {
    0x8035_8084
}

/// Returns the fixed descriptor pointer `0x80357BB4`.
///
/// # Original
/// - Ghidra: `FUN_80ac0360` at `0x80AC0360` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0360_FUN_80ac0360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac0360() -> u32 {
    0x8035_7BB4
}

/// Returns the fixed descriptor pointer `0x80357BF4` (the same word as
/// [`fn_80a13660`]).
///
/// # Original
/// - Ghidra: `FUN_80ac0370` at `0x80AC0370` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0370_FUN_80ac0370.c`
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
pub unsafe fn fn_80ac0370() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`fn_80a13750`].
///
/// # Original
/// - Ghidra: `FUN_80ac0460` at `0x80AC0460` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0460_FUN_80ac0460.c`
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
pub unsafe fn fn_80ac0460(node: usize) -> usize {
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
/// - Ghidra: `FUN_80ac0540` at `0x80AC0540` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0540_FUN_80ac0540.c`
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
/// Both strings must be NUL-terminated; the export does not check the
/// `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn fn_80ac0540(name_object: usize, other: usize) -> bool {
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
/// - Ghidra: `FUN_80ac0600` at `0x80AC0600` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0600_FUN_80ac0600.c`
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
pub unsafe fn fn_80ac0600(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80ac0600`].
///
/// # Original
/// - Ghidra: `FUN_80ac0630` at `0x80AC0630` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0630_FUN_80ac0630.c`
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
pub unsafe fn fn_80ac0630(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// ---------------------------------------------------------------------------
// 101. `daEnManholeChoropu_c` model and throw block (`0x80ABD750..0x80ABF650`)
// ---------------------------------------------------------------------------
//
// One contiguous run of the `0x80AB0000` bucket. `register_manhole_choropu_states`
// (`0x80ABFA90`, translated in an earlier wave) already names the class and its
// ten states, so the descriptors this run passes to the vtable slot `+0xD4` can
// be tied to real state names:
//
//   0x80B756D8 = `StateID_Hide` entry          (record 0x80B756C8)
//   0x80B75718 = `StateID_AppearLittle` entry  (record 0x80B75708)
//   0x80B75758 = `StateID_Search` entry        (record 0x80B75748)
//   0x80B75798 = `StateID_AppearFull` entry    (record 0x80B75788)
//   0x80B757D8 = `StateID_Attack` entry        (record 0x80B757C8)
//   0x80B75818 = `StateID_Disappear` entry     (record 0x80B75808)
//
// Each fState record is 0x40 bytes and the registration hands the engine the
// `record + 0x10` word, which is exactly the pointer the state switch uses.
//
// The actor is `0x710` bytes: class vtable at `+0x60`, an animation holder at
// `+0x528`, the model resource at `+0x544`, the body matrix holder at `+0x548`,
// the clip-blend sub-object at `+0x588` (own vtable `0x80B330E0`), the effect
// driver at `+0x608`, the cached spawn point at `+0x6F0`, the throw target
// index at `+0x5F4`, the spawned object handle at `+0x5F0` and the throw phase
// word at `+0x360`. The five "throw" clips (`throw_1..throw_5`) are the
// arm-spanner attacks; `0x80ABE8B0..0x80ABF1A0` are their entry/step pairs.
//
// The bodies recover the actor from the `0x802DCD74` section prologue fragment
// where the export lost the argument; `0x802DCDC0` is the matching epilogue and
// is not a call.

/// Allocates and constructs one `0x710`-byte `daEnManholeChoropu_c` actor.
///
/// # Original
/// - Ghidra: `FUN_80abd750` at `0x80ABD750` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abd750_FUN_80abd750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Installs class vtable `0x80B580F8` at `+0x60`, initialises the holder at
/// `+0x528`, clears `+0x544`, resets the matrix holder `+0x548`, installs the
/// blend sub-object at `+0x588` (vtable `0x80B330E0`) and resets `+0x608`.
///
/// # Safety
/// The allocator, the base constructor and the three holder initialisers must
/// be usable.
///
/// # Confidence
/// medium - the sizes and stores are literal; the roles of `0x80069020`,
/// `0x80169CD0` and `0x80168D10` are inferred from the binder that follows.
pub unsafe fn fn_80abd750() -> usize {
    let actor = call1(W120_FN_801628C0, 0x710) as usize;
    if actor != 0 {
        call1(W120_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W120_VTABLE_80B580F8) as u32);
        call1(W120_FN_80069020, (actor + 0x528) as u32);
        platform::write_u32(actor + 0x544, 0);
        call1(W120_FN_80169CD0, (actor + 0x548) as u32);
        call1(W120_FN_80168D10, (actor + 0x588) as u32);
        platform::write_u32(actor + 0x588, crate::platform::rel(W120_VTABLE_80B330E0) as u32);
        call1(W120_FN_8007F7A0, (actor + 0x608) as u32);
    }
    actor
}

/// Loads `g3d/choropoo.brres` and binds the `choropoo`/`walk` clip pair.
///
/// # Original
/// - Ghidra: `FUN_80abd950` at `0x80ABD950` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abd950_FUN_80abd950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Resets and re-arms the holder at `+0x528`, stores the model resource at
/// `+0x544`, binds model id `0x20` to the body holder `+0x548` and the `walk`
/// animation to the blend holder `+0x588`.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be usable.
///
/// # Confidence
/// high - both asset strings, the clip name and all six calls are literal.
pub unsafe fn fn_80abd950(actor: usize) {
    call5(
        W120_FN_800690C0,
        (actor + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        W120_FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W120_STR_80B58048) as u32,
        crate::platform::rel(W120_STR_80B58034) as u32,
    );
    platform::write_u32(actor + 0x544, resource);

    let model = call2(
        W120_FN_80239E30,
        (actor + 0x544) as u32,
        crate::platform::rel(W120_STR_80B58048) as u32,
    );
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    call6(
        W120_FN_80169D90,
        (actor + 0x548) as u32,
        model_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(W120_FN_80064BD0, (actor + 0x548) as u32);

    let clip = call2(
        W120_FN_8023A0B0,
        (actor + 0x544) as u32,
        crate::platform::rel(W120_STR_80B58054) as u32,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        W120_FN_801650D0,
        (actor + 0x588) as u32,
        model_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );
    call1(W120_FN_800690E0, (actor + 0x528) as u32);
}

/// Releases both transform holders when the owning scene changed.
///
/// # Original
/// - Ghidra: `FUN_80abdb00` at `0x80ABDB00` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdb00_FUN_80abdb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; owner word at `+0x53C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// On a mismatch runs the `+0x10` slot of the holders at `+0x548` and `+0x588`.
///
/// # Safety
/// Both holders must hold objects whose `+0x10` slot is callable.
///
/// # Confidence
/// medium - the compare and both virtual calls are literal; `0x8016A5D0` is
/// inferred to be the current scene handle from the door sibling
/// [`fn_80af5280`], which uses the identical idiom.
pub unsafe fn fn_80abdb00(actor: usize) -> u32 {
    let scene = call0_ret_u32(W120_FN_8016A5D0);
    if platform::read_u32(actor + 0x53C) != scene {
        let holder = platform::read_u32(actor + 0x548) as usize;
        call1(platform::read_u32(holder + 0x10) as usize, (actor + 0x548) as u32);
        let blend = platform::read_u32(actor + 0x588) as usize;
        call1(platform::read_u32(blend + 0x10) as usize, (actor + 0x588) as u32);
    }
    1
}

/// Rebuilds the actor matrix from the position, the three angles and the
/// `+0xDC` scale triple, then commits it to the body holder.
///
/// # Original
/// - Ghidra: `FUN_80abdb70` at `0x80ABDB70` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdb70_FUN_80abdb70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and the three holder calls at `+0x548`.
///
/// # Safety
/// The holder at `+0x548` and the matrix scratch at `+0x7C` must be valid.
///
/// # Confidence
/// high - the position/angle reads, the matrix calls and the three holder
/// calls are all explicit.
pub unsafe fn fn_80abdb70(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    // observed: 0x80064AF0 converts the world position + rotation into the
    // scratch pair the matrix builder consumes.
    call3(
        W120_FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        W120_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    // observed: the middle angle goes to 0x8016EDD0, the first to 0x8016ECB0
    // and the third to 0x8016EEF0.
    let mut middle = crate::platform::GuestLocal::new( [rotation[1]]);
    call2(
        W120_FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle.as_mut_ptr() as u32,
    );
    let mut first = crate::platform::GuestLocal::new( [rotation[0]]);
    call2(
        W120_FN_8016ECB0,
        (actor + 0x7C) as u32,
        first.as_mut_ptr() as u32,
    );
    let mut third = crate::platform::GuestLocal::new( [rotation[2]]);
    call2(
        W120_FN_8016EEF0,
        (actor + 0x7C) as u32,
        third.as_mut_ptr() as u32,
    );

    call2(W120_FN_8016A170, (actor + 0x548) as u32, (actor + 0x7C) as u32);
    call2(W120_FN_8016A150, (actor + 0x548) as u32, (actor + 0xDC) as u32);
    call2(W120_FN_8016A1A0, (actor + 0x548) as u32, 0);
}

/// Copies the `manhole` node frame into the actor's cached matrix point.
///
/// # Original
/// - Ghidra: `FUN_80abdc50` at `0x80ABDC50` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdc50_FUN_80abdc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; body holder `+0x548`.
///
/// # Side effects
/// Writes the translation of the `manhole` node into `+0x6F0..+0x6F8`.
///
/// # Safety
/// The body holder must be bound and the node lookup must return a frame.
///
/// # Confidence
/// medium - the lookup, the `+0xC` frame word and the extraction are literal;
/// the `+0xC` field is only established as the node frame by its use.
pub unsafe fn fn_80abdc50(actor: usize) {
    let mut holder = crate::platform::GuestLocal::new( [call1(W120_FN_80168400, (actor + 0x548) as u32)]);
    let node = call2(
        W120_FN_8023B200,
        holder.as_mut_ptr() as u32,
        crate::platform::rel(W120_STR_80B58060) as u32,
    ) as usize;
    let frame = if node == 0 {
        0
    } else {
        platform::read_u32(node + 0xC)
    };
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 15]);
    call3(
        W120_FN_80168180,
        (actor + 0x548) as u32,
        frame,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        W120_FN_8016F130,
        matrix.as_mut_ptr() as u32,
        (actor + 0x6F0) as u32,
    );
}

/// Binds the `arm_spanner` clip selected by the side byte to `+0x5C0`.
///
/// # Original
/// - Ghidra: `FUN_80abdcc0` at `0x80ABDCC0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdcc0_FUN_80abdcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Copies the `arm_spanner_right` frame for side `0` and
/// `arm_spanner_left` for any other side into `+0x5C0..+0x5C8`.
///
/// # Safety
/// The body holder must be bound.
///
/// # Confidence
/// medium - the two names and the side test are literal; the `+0xC` node
/// frame is inferred from the sibling [`fn_80abdc50`].
pub unsafe fn fn_80abdcc0(actor: usize) {
    let mut holder = crate::platform::GuestLocal::new( [call1(W120_FN_80168400, (actor + 0x548) as u32)]);
    let name = if platform::read_u8(actor + 0x348) != 0 {
        crate::platform::rel(W120_STR_80B58068)
    } else {
        crate::platform::rel(W120_STR_80B5807C)
    };
    let node = call2(
        W120_FN_8023B200,
        holder.as_mut_ptr() as u32,
        name as u32,
    ) as usize;
    let frame = if node == 0 {
        0
    } else {
        platform::read_u32(node + 0xC)
    };
    call3(
        W120_FN_80168180,
        (actor + 0x548) as u32,
        frame,
        (actor + 0x5C0) as u32,
    );
}

/// Arms the effect driver and the render block on the first hide request.
///
/// # Original
/// - Ghidra: `FUN_80abddc0` at `0x80ABDDC0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abddc0_FUN_80abddc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// When `+0x524 == 0` and `+0x6FC == 0` it calls `0x8007F950(+0x608)`,
/// `0x8008C330(+0x148)`, writes `+0x168 = 11.5` and sets `+0x6FC = 1`.
///
/// # Safety
/// The actor must be live and both subsystems usable.
///
/// # Confidence
/// high - the guard, the two calls and the two stores are literal.
pub unsafe fn fn_80abddc0(actor: usize) {
    if platform::read_u8(actor + 0x524) == 0 && platform::read_i32(actor + 0x6FC) == 0 {
        call1(W120_FN_8007F950, (actor + 0x608) as u32);
        call1(W120_FN_8008C330, (actor + 0x148) as u32);
        platform::write_u32(actor + 0x168, platform::read_u32(crate::platform::rel(W120_DAT_80B30110)));
        platform::write_u32(actor + 0x6FC, 1);
    }
}

/// Collision callback: forwards the contact to one of two shape handlers.
///
/// # Original
/// - Ghidra: `FUN_80abdef0` at `0x80ABDEF0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdef0_FUN_80abdef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: shape/owner word, forwarded unchanged.
/// - `second`: contact word, forwarded in the `kind == 0` branch.
/// - `third`: contact record; its `+4` word is used in the `kind == 1` branch.
///
/// # Side effects
/// Calls `0x80095C80` for kind `0` and `0x800A0FB0(first, third[1])` for kind
/// `1`; other kinds do nothing.
///
/// # Safety
/// `third` must be readable when the kind is `1`.
///
/// # Confidence
/// medium - the dispatch is literal; the two callees and the record word have
/// no established names.
pub unsafe fn fn_80abdef0(first: u32, second: u32, third: usize) {
    let extra = platform::read_u32(third + 4);
    let kind = crate::platform::call4(W120_FN_800964A0, first, second, third as u32, 0);
    if kind == 0 {
        call3(W120_FN_80095C80, first, second, third as u32);
    } else if kind == 1 {
        call2(W120_FN_800A0FB0, first, extra);
    }
}

/// Picks the nearest player in front of the actor and returns its number.
///
/// # Original
/// - Ghidra: `FUN_80abdf80` at `0x80ABDF80` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abdf80_FUN_80abdf80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; side byte at `+0x348`.
///
/// # Returns
/// The `+0x6C` number of the nearest qualifying player, or `-1` when none
/// qualifies.
///
/// # Side effects
/// Four player lookups and one virtual call per qualifying candidate.
///
/// # Safety
/// The player table and each player's vtable must be valid.
///
/// # Confidence
/// medium - the loop, the bit mask and both signed comparisons are literal; the
/// export drops the receiver of the vtable `+0x6C` call and its `GQR0`/`ldexpf`
/// lines are paired-single artefacts that do not reach the comparisons.
pub unsafe fn fn_80abdf80(actor: usize) -> i32 {
    let mut best = read_f32(crate::platform::rel(W120_DAT_80B30114));
    let mut found = -1i32;
    let mut slot = 0u32;
    while slot < 4 {
        let player = call1(W120_FN_8005F900, slot) as usize;
        if player != 0
            && (platform::read_u8(W120_DAT_80429CA8) as u32 & ((1u64 << ((slot & 0xFF) & 63)) as u32)) != 0
        {
            let dx = read_f32(player + 0xAC) - read_f32(actor + 0xAC);
            let in_front = if platform::read_u8(actor + 0x348) == 0 {
                dx >= 0.0
            } else {
                dx <= 0.0
            };
            let distance = dx.abs();
            if in_front && distance < best {
                let vtable = platform::read_u32(player + 0x60) as usize;
                // observed: the export prints this virtual call without its
                // receiver; the player object is forwarded here.
                let number = call1(
                    platform::read_u32(vtable + 0x6C) as usize,
                    player as u32,
                ) as usize;
                found = platform::read_u8(number) as i8 as i32;
                best = distance;
            }
        }
        slot += 1;
    }
    found
}

/// Spawns effect `0x177` at the cached point and returns its handle.
///
/// # Original
/// - Ghidra: `FUN_80abe0b0` at `0x80ABE0B0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe0b0_FUN_80abe0b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Returns
/// The spawned object's first word, or `0` when the spawn failed.
///
/// # Side effects
/// Records `actor + 0` in the object's `+0x444` owner slot when it is empty.
///
/// # Safety
/// The actor must be live and the effect system available.
///
/// # Confidence
/// medium - the id, the owner store and the return are literal; the export
/// extracts the `+0x5C0` translation into a scratch buffer it never reads and
/// passes the cached `+0x6F0` point instead, which is kept as observed.
pub unsafe fn fn_80abe0b0(actor: usize) -> u32 {
    let mut translation = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        W120_FN_8016F130,
        (actor + 0x5C0) as u32,
        translation.as_mut_ptr() as u32,
    );
    let spawned = call5(
        W120_FN_80064610,
        0x177,
        0,
        (actor + 0x6F0) as u32,
        0,
        0,
    ) as usize;
    if spawned == 0 {
        return 0;
    }
    if platform::read_u32(spawned + 0x444) == 0 {
        platform::write_u32(spawned + 0x444, platform::read_u32(actor));
    }
    platform::read_u32(spawned)
}

/// Positions the child object selected by `+0x700` from the actor matrix.
///
/// # Original
/// - Ghidra: `FUN_80abe130` at `0x80ABE130` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe130_FUN_80abe130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
/// - `offset`: three words copied to the child's `+0xE8..+0xF0`.
///
/// # Side effects
/// Lazy-initialises the `+0x30`..`+0x34` angle constants, writes the child's
/// roll, position, `+0x410` flag, `+0x454` side and the `+0xE8` triple.
///
/// # Safety
/// The child handle at `+0x700` must be resolvable and `offset` readable.
///
/// # Confidence
/// medium - every read and store is literal; the constant offset triple and
/// the child field roles are inferred, and the second `0x8016F130` extraction
/// is unused in the export.
pub unsafe fn fn_80abe130(actor: usize, offset: usize) {
    if platform::read_u8(crate::platform::rel(W120_DAT_80B75948)) == 0 {
        platform::write_u32(crate::platform::rel(W120_DAT_80B75950), platform::read_u32(crate::platform::rel(W120_DAT_80B30118)));
        platform::write_u32(crate::platform::rel(W120_DAT_80B75954), platform::read_u32(crate::platform::rel(W120_DAT_80B30118)));
        platform::write_u32(crate::platform::rel(W120_DAT_80B75958), platform::read_u32(crate::platform::rel(W120_DAT_80B3011C)));
        platform::write_u32(crate::platform::rel(W120_DAT_80B7595C), platform::read_u32(crate::platform::rel(W120_DAT_80B30118)));
        platform::write_u8(crate::platform::rel(W120_DAT_80B75948), 1);
    }
    let child = call1(W120_FN_80162D00, platform::read_u32(actor + 0x700)) as usize;
    if child == 0 {
        return;
    }

    // observed: the first and third angle are rewritten with their own value;
    // only the middle angle changes.
    let yaw = platform::read_u16(child + 0x100);
    let roll = platform::read_u16(child + 0x104);
    platform::write_u16(child + 0x100, yaw);
    platform::write_u16(child + 0x102, platform::read_u16(actor + 0x102));
    platform::write_u16(child + 0x104, roll);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 15]);
    let mut middle = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x102)]);
    call2(
        W120_FN_8016ED10,
        matrix.as_mut_ptr() as u32,
        middle.as_mut_ptr() as u32,
    );
    let mut first = crate::platform::GuestLocal::new( [platform::read_u16(child + 0x100)]);
    call2(
        W120_FN_8016ECB0,
        matrix.as_mut_ptr() as u32,
        first.as_mut_ptr() as u32,
    );

    let mut offset_matrix = crate::platform::GuestLocal::new( [0u32; 15]);
    call4_f64x3(
        W120_FN_801C0BD0,
        read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
        read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
        read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
        offset_matrix.as_mut_ptr() as u32,
    );
    call3(
        W120_FN_801C0540,
        matrix.as_mut_ptr() as u32,
        offset_matrix.as_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut composed = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W120_FN_8016F130,
        matrix.as_mut_ptr() as u32,
        composed.as_mut_ptr() as u32,
    );
    // observed: the export extracts the `+0x5C0` translation into a buffer it
    // then ignores; the position below uses the composed matrix only.
    let mut unused = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        W120_FN_8016F130,
        (actor + 0x5C0) as u32,
        unused.as_mut_ptr() as u32,
    );

    write_f32(child + 0xAC, read_f32(actor + 0x6F0) + composed[0]);
    write_f32(child + 0xB0, read_f32(actor + 0x6F4) + composed[1]);
    write_f32(child + 0xB4, read_f32(actor + 0x6F8) + composed[2]);
    platform::write_u32(child + 0x410, 1);
    let side = if platform::read_u8(actor + 0x348) != 0 {
        1
    } else {
        0
    };
    platform::write_u32(child + 0x454, side);
    platform::write_u32(child + 0xE8, platform::read_u32(offset));
    platform::write_u32(child + 0xEC, platform::read_u32(offset + 4));
    platform::write_u32(child + 0xF0, platform::read_u32(offset + 8));
}

/// Places the child with the constant `(0, 1.5, 2)` offset triple.
///
/// # Original
/// - Ghidra: `FUN_80abe2d0` at `0x80ABE2D0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe2d0_FUN_80abe2d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Calls [`fn_80abe130`] with the `0x80B300F4`, `0x80B30120`, `0x80B30124`
/// words.
///
/// # Safety
/// The child handle at `+0x700` must be resolvable.
///
/// # Confidence
/// high - the two identical local triples and the single call are literal.
pub unsafe fn fn_80abe2d0(actor: usize) {
    let mut offset = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(W120_DAT_80B300F4)),
        platform::read_u32(crate::platform::rel(W120_DAT_80B30120)),
        platform::read_u32(crate::platform::rel(W120_DAT_80B30124)),
    ]);
    platform::in_frame(crate::platform::rel(0x80AB_E130u32), || fn_80abe130(actor, offset.as_mut_ptr() as usize));
}

/// Places the child with an offset triple selected by the sign of `+0xE8`.
///
/// # Original
/// - Ghidra: `FUN_80abe320` at `0x80ABE320` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe320_FUN_80abe320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor.
///
/// # Side effects
/// Calls [`fn_80abe130`] with `+0xE8` `== 0`, `> 0` or `< 0` selecting the
/// `+0x30` word and the x partner; the z word is always
/// `0x80B30124` (`2.0`).
///
/// # Safety
/// The child handle at `+0x700` must be resolvable.
///
/// # Confidence
/// high - the three-way compare and the three constant words are literal; the
/// export's fourth local is a dead stack store.
pub unsafe fn fn_80abe320(actor: usize) {
    let height = read_f32(actor + 0xE8);
    let zero = read_f32(crate::platform::rel(W120_DAT_80B300F4));
    let (x, y);
    if height <= zero {
        if zero <= height {
            x = zero.to_bits();
            y = platform::read_u32(crate::platform::rel(W120_DAT_80B3010C));
        } else {
            x = platform::read_u32(crate::platform::rel(W120_DAT_80B30128));
            y = platform::read_u32(crate::platform::rel(W120_DAT_80B30120));
        }
    } else {
        x = platform::read_u32(crate::platform::rel(W120_DAT_80B30124));
        y = platform::read_u32(crate::platform::rel(W120_DAT_80B30120));
    }
    let offset = crate::platform::GuestLocal::new( [x, y, platform::read_u32(crate::platform::rel(W120_DAT_80B30124))]);
    platform::in_frame(crate::platform::rel(0x80AB_E130u32), || fn_80abe130(actor, offset.as_ptr() as usize));
}

/// Spawns effect `0x174 + side` at the `+0x5C0` translation.
///
/// # Original
/// - Ghidra: `FUN_80abe3c0` at `0x80ABE3C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe3c0_FUN_80abe3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; side byte at `+0x348`.
///
/// # Returns
/// The spawned object's first word, or `0` when the spawn failed.
///
/// # Side effects
/// Records `actor + 0` in the object's `+0x444` owner slot when it is empty.
///
/// # Safety
/// The actor must be live and the effect system available.
///
/// # Confidence
/// medium - the translation, the side-dependent id and the owner store are
/// literal; the two effect ids have no established meaning.
pub unsafe fn fn_80abe3c0(actor: usize) -> u32 {
    let side = platform::read_u8(actor + 0x348);
    let mut translation = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        W120_FN_8016F130,
        (actor + 0x5C0) as u32,
        translation.as_mut_ptr() as u32,
    );
    let spawned = call5(
        W120_FN_80064610,
        0x174,
        (side as u32) + 0x10,
        translation.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    if spawned == 0 {
        return 0;
    }
    if platform::read_u32(spawned + 0x444) == 0 {
        platform::write_u32(spawned + 0x444, platform::read_u32(actor));
    }
    platform::read_u32(spawned)
}

/// Sets the child's `+0x434` flag and `+0x454` word.
///
/// # Original
/// - Ghidra: `FUN_80abe450` at `0x80ABE450` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe450_FUN_80abe450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; child handle at `+0x5F0`.
/// - `value`: word stored at the child's `+0x454`.
///
/// # Side effects
/// Writes `1` to `+0x434` and `value` to `+0x454` of the child.
///
/// # Safety
/// The handle at `+0x5F0` must be resolvable.
///
/// # Confidence
/// high - the guard and the two stores are the whole body.
pub unsafe fn fn_80abe450(actor: usize, value: u32) {
    let child = call1(W120_FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;
    if child != 0 {
        platform::write_u32(child + 0x434, 1);
        platform::write_u32(child + 0x454, value);
    }
}

/// Positions the child from the composed rotation and the `+0x5C0` offset.
///
/// # Original
/// - Ghidra: `FUN_80abe4a0` at `0x80ABE4A0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe4a0_FUN_80abe4a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; the incoming `r4` word of the export's
///   `0x802DCD74` pair is the `value` argument.
/// - `value`: copied to the child's `+0x454`; `0` selects the `(-2, 4, 0)`
///   offset triple, any other value `(1, 1, 0)`.
/// - `mode`: `0` copies the actor's `+0x102` roll to the child, any other value
///   clears the child's roll.
///
/// # Side effects
/// Writes the child's three angles, its position and `+0x454`.
///
/// # Safety
/// The child handle at `+0x5F0` must be resolvable.
///
/// # Confidence
/// medium - the stores and the two offset triples are visible, but the export
/// drops the arguments of `0x801C0BD0` in the `value == 0` branch and its
/// stack locals are the recovered arguments.
pub unsafe fn fn_80abe4a0(actor: usize, value: u32, mode: i32) {
    let child = call1(W120_FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;
    if child == 0 {
        return;
    }
    platform::write_u32(child + 0x454, value);

    let yaw = platform::read_u16(child + 0x100);
    let roll = platform::read_u16(child + 0x104);
    let middle = if mode == 0 {
        platform::read_u16(actor + 0x102)
    } else {
        0
    };
    platform::write_u16(child + 0x100, yaw);
    platform::write_u16(child + 0x102, middle);
    platform::write_u16(child + 0x104, roll);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 15]);
    let mut middle_angle = crate::platform::GuestLocal::new( [middle]);
    call2(
        W120_FN_8016ED10,
        matrix.as_mut_ptr() as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [yaw]);
    call2(
        W120_FN_8016ECB0,
        matrix.as_mut_ptr() as u32,
        first_angle.as_mut_ptr() as u32,
    );

    let mut offset_matrix = crate::platform::GuestLocal::new( [0u32; 15]);
    if value == 0 {
        call4_f64x3(
            W120_FN_801C0BD0,
            read_f32(crate::platform::rel(W120_DAT_80B30128)) as f64,
            read_f32(crate::platform::rel(W120_DAT_80B30108)) as f64,
            read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
            offset_matrix.as_mut_ptr() as u32,
        );
    } else {
        call4_f64x3(
            W120_FN_801C0BD0,
            read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
            read_f32(crate::platform::rel(W120_DAT_80B300EC)) as f64,
            read_f32(crate::platform::rel(W120_DAT_80B300F4)) as f64,
            offset_matrix.as_mut_ptr() as u32,
        );
    }
    call3(
        W120_FN_801C0540,
        matrix.as_mut_ptr() as u32,
        offset_matrix.as_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut translation = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W120_FN_8016F130,
        matrix.as_mut_ptr() as u32,
        translation.as_mut_ptr() as u32,
    );
    let mut base = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W120_FN_8016F130,
        (actor + 0x5C0) as u32,
        base.as_mut_ptr() as u32,
    );
    write_f32(child + 0xAC, base[0] + translation[0]);
    write_f32(child + 0xB0, base[1] + translation[1]);
    write_f32(child + 0xB4, base[2] + translation[2]);
}

/// Writes the player position into the child's `+0x438` target when the player
/// stands on the side selected by the `0x8042C1A0` byte.
///
/// # Original
/// - Ghidra: `FUN_80abe630` at `0x80ABE630` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abe630_FUN_80abe630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the manhole choropu actor; target index at `+0x5F4`, child
///   handle at `+0x5F0`.
///
/// # Side effects
/// Lazy-initialises the `+0x60`..`+0x74` angle constants and, when the test
/// passes, copies the player's `0x8006CED0` world point into the child's
/// `+0x438..+0x440`.
///
/// # Safety
/// The target index must be `< 4` or `-1`, and the child handle resolvable.
///
/// # Confidence
/// medium - the one-sided comparison and the store are literal; the export
/// computes a `+0xAC + table[side]` local it never reads, and
/// `0x8042C1A0` is a `main.dol` byte table whose contents are not established.
pub unsafe fn fn_80abe630(actor: usize) {
    if platform::read_u8(crate::platform::rel(W120_DAT_80B75960)) == 0 {
        platform::write_u32(crate::platform::rel(W120_DAT_80B75968), platform::read_u32(crate::platform::rel(W120_DAT_80B30118)));
        platform::write_u32(crate::platform::rel(W120_DAT_80B7596C), platform::read_u32(crate::platform::rel(W120_DAT_80B30118)));
        platform::write_u32(crate::platform::rel(W120_DAT_80B75970), platform::read_u32(crate::platform::rel(W120_DAT_80B3011C)));
        platform::write_u32(crate::platform::rel(W120_DAT_80B75974), platform::read_u32(crate::platform::rel(W120_DAT_80B30118)));
        platform::write_u8(crate::platform::rel(W120_DAT_80B75960), 1);
    }
    let child = call1(W120_FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;
    if child == 0 {
        return;
    }
    let slot = platform::read_i32(actor + 0x5F4);
    if slot < 0 {
        return;
    }
    let player = call1(W120_FN_8005F900, slot as u32) as usize;
    if player == 0 {
        return;
    }
    // observed: the Metrowerks `0x43300000`/`2^52` pair in the export is the
    // signed-byte-to-double conversion; it reduces to the sign-extended byte.
    let side = platform::read_u8(actor + 0x348) as usize;
    let scale = platform::read_u8(W120_TBL_8042C1A0 + side) as i8 as f32;
    let dx = read_f32(player + 0xAC) - read_f32(actor + 0xAC);
    if 0.0 <= dx * scale {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        call2(W120_FN_8006CED0, position.as_mut_ptr() as u32, player as u32);
        platform::write_u32(child + 0x438, position[0]);
        platform::write_u32(child + 0x43C, position[1]);
        platform::write_u32(child + 0x440, position[2]);
    }
}
