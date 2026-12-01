//! `daEnSakasaTogezo_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the upside-down `walk` state: rebinds the clip when the object
/// belongs to the `0x80B77CF0` group, then seeds the side speed and angle.
///
/// # Original
/// - Ghidra: `FUN_80af9290` at `0x80AF9290` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9290_FUN_80af9290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// May rebind the `walk` clip on `+0x83C`, and writes `+0x102`, `+0x100`,
/// `+0xE8`, `+0xEC`, `+0xF0`, `+0x9D4`, `+0x77C` and `+0x114`.
///
/// # Safety
/// The owner object at `+0x394` and its `+0x2C` resolve slot must be live.
///
/// # Confidence
/// medium - every value and call is literal; the state identity is inferred
/// from the clip name and the two halfword angle writes.
pub unsafe fn fn_80af9290(this: usize) {
    let owner_vtable = platform::read_u32(this + 0x394) as usize;
    let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
    let object = call1(get_object, (this + 0x394) as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let contains = platform::read_u32(object_vtable + 0x18) as usize;
    if call2(contains, object as u32, crate::platform::rel(EN88_WORD_80B77CF0) as u32) != 0 {
        let clip = call2(
            EN88_FN_8023A0B0,
            (this + 0x7F8) as u32,
            crate::platform::rel(EN88_STR_80B647F4) as u32,
        );
        let mut clip_word = crate::platform::GuestLocal::new( [clip]);
        call4(
            EN88_FN_801651F0,
            (this + 0x83C) as u32,
            (this + 0x7FC) as u32,
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            EN88_FN_80169F80,
            read_f32(crate::platform::rel(EN88_FLOAT_80B31598)) as f64,
            (this + 0x7FC) as u32,
            (this + 0x83C) as u32,
        );
        call2_f64(
            EN88_FN_801680E0,
            read_f32(crate::platform::rel(EN88_FLOAT_80B3159C)) as f64,
            (this + 0x83C) as u32,
        );
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(EN88_TBL_80B31570) + side * 2)) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0x8000 as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(EN88_TBL_8042B6B0 + side * 4)));
    let zero = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    let alternate = if (platform::read_u32(this + 4) >> 0x10) & 1 == 0 {
        1
    } else {
        0
    };
    platform::write_u32(this + 0x9D4, alternate);
    platform::write_u32(this + 0x77C, 3);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B315A0))));
}

/// Frame step of the upside-down walk state: tracks the contact/ground state
/// and either enters the slide or returns to `0x80B77CF0`.
///
/// # Original
/// - Ghidra: `FUN_80af93c0` at `0x80AF93C0` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af93c0_FUN_80af93c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Runs the base updates and the holder step, reads the `0x80064740` probe,
/// may call [`fn_80af8cd0`], and dispatches `0x80B77CF0`.
///
/// # Safety
/// The holder at `+0x7FC`, the `+0x1EC` controller and the probe layer must
/// be valid.
///
/// # Confidence
/// medium - every call and comparison is literal; `0x80075CA0`'s output is
/// used only as a ground height, which is inferred from the two-float
/// signature.
pub unsafe fn fn_80af93c0(this: usize) {
    if platform::read_u32(this + 0x9D4) == 0 {
        let manager = platform::read_u32(DAT_80429D40) as usize;
        if platform::read_u32(manager + 0x3C) != 0 {
            return;
        }
        platform::write_u32(this + 0x9D4, 1);
    }
    release_via_slot(this + 0x7FC, 0x1C);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let mut surface = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let probe = call2(
        FN_80064740,
        this as u32,
        surface.as_mut_ptr() as u32,
    ) as usize;
    if probe == 0 || read_f32(crate::platform::rel(EN88_FLOAT_80B315B0)) <= surface[0].abs() {
        let grounded = call2(FN_8006EF40, (this + 0x1EC) as u32, 0);
        if grounded != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C))));
        }
        let hit = call1(FN_80097050, this as u32);
        if hit == 0 {
            if grounded == 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C))));
                switch_state(this, crate::platform::rel(EN88_WORD_80B77CF0));
            } else {
                let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
                let mut point = crate::platform::GuestLocal::new( [
                    crate::game::layouts::DBaseActor::at(this as usize).pos().x() + read_f32(crate::platform::rel(EN88_TBL_80B315A8) + side * 4),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN88_FLOAT_80B315B4)),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
                ]);
                let mut ground = crate::platform::GuestLocal::new( [0.0f32; 2]);
                let found = call4(
                    EN88_FN_80075CA0,
                    point.as_mut_ptr() as u32,
                    ground.as_mut_ptr() as u32,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                    1,
                );
                if found == 0
                    || read_f32(crate::platform::rel(EN88_FLOAT_80B315B4)) < ground[0] - point[1]
                {
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C))));
                    switch_state(this, crate::platform::rel(EN88_WORD_80B77CF0));
                }
            }
        } else {
            switch_state(this, crate::platform::rel(EN88_WORD_80B77CF0));
        }
    } else {
        fn_80af8cd0(this, probe);
    }
}

/// Frame step of the upside-down turn state: runs the base updates, then
/// returns to `0x80B77CB0` when the `+0x2E4` test reports the turn is done.
///
/// # Original
/// - Ghidra: `FUN_80af95d0` at `0x80AF95D0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af95d0_FUN_80af95d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Steps the `+0x7FC` holder, runs the three base updates, writes `+0xE8`
/// and dispatches `0x80B77CB0`.
///
/// # Safety
/// The `+0x7FC` holder, `+0x1EC` controller and `+0x60` vtable must be valid.
///
/// # Confidence
/// medium - every call and offset is literal; the `+0x2E4` slot's meaning is
/// inferred from the state change it guards.
pub unsafe fn fn_80af95d0(this: usize) {
    release_via_slot(this + 0x7FC, 0x1C);
    call1(FN_80096F60, this as u32);
    call2(FN_8006EF40, (this + 0x1EC) as u32, crate::game::layouts::DActor::at(this as usize).bc().unk_88());
    call1(FN_80097050, this as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let finished = call1(platform::read_u32(vtable + 0x2E4) as usize, this as u32);
    if finished != 0 {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(EN88_TBL_8042B6B0 + side * 4)));
        switch_state(this, crate::platform::rel(EN88_WORD_80B77CB0));
    }
}
