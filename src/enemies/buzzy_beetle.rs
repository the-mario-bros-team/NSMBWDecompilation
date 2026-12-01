//! `daEnMet_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Entry step: rebinds the clip pair only when the owner object satisfies all
/// four region tests, then seeds the side speed, the angle and the `+0x77C`
/// record index.
///
/// # Original
/// - Ghidra: `FUN_80ac5650` at `0x80AC5650` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5650_FUN_80ac5650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being re-entered.
///
/// # Side effects
/// May rebind `+0x83C` from `+0x7FC` (two blends), and always writes `+0xE8`,
/// `+0x102` and `+0x77C`.
///
/// # Safety
/// The owner object at `+0x394` and the `+0x7F8`/`+0x7FC`/`+0x83C` holders must
/// be valid.
///
/// # Confidence
/// medium - the four region words, the two blend constants and every store are
/// literal; the region predicates' meaning is inferred from the shared
/// `0x8035xxxx` block.
pub unsafe fn fn_80ac5650(this: usize) {
    let mut matches = true;
    for region in [
        crate::platform::rel(EN84_DAT_80B75C30),
        EN84_DAT_80353B24,
        EN84_DAT_80353AE4,
        EN84_DAT_80353AA4,
    ] {
        let owner_vtable = platform::read_u32(this + 0x394) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, (this + 0x394) as u32) as usize;
        let object_vtable = platform::read_u32(object) as usize;
        let contains = platform::read_u32(object_vtable + 0x18) as usize;
        if call2(contains, object as u32, region as u32) == 0 {
            matches = false;
            break;
        }
    }

    if matches {
        let mut clip = call2(FN_8023A0B0, (this + 0x7F8) as u32, crate::platform::rel(EN84_STR_80B5928C) as u32);
        let mut clip_word = crate::platform::GuestLocal::new( [clip]);
        call4(
            FN_801651F0,
            (this + 0x83C) as u32,
            (this + 0x7FC) as u32,
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            FN_80169F80,
            read_f32(crate::platform::rel(EN84_FLOAT_80B3042C)) as f64,
            (this + 0x7FC) as u32,
            (this + 0x83C) as u32,
        );
        call2_f64(
            FN_801680E0,
            read_f32(crate::platform::rel(EN84_FLOAT_80B303F8)) as f64,
            (this + 0x83C) as u32,
        );
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_TBL_80B303E0) + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(EN84_TBL_8042C1A4 + side * 2)) as i16);
    platform::write_u32(this + 0x77C, 1);
}

/// Per-frame step of the `met` actor: tracks the contact bit, keeps the
/// `+0x44C` counter advancing while airborne, and re-enters `0x80B75C30` on
/// input or when [`fn_80ac5220`] reports ground.
///
/// # Original
/// - Ghidra: `FUN_80ac57e0` at `0x80AC57E0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac57e0_FUN_80ac57e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder slot `+0x1C`, runs the frame helpers, writes
/// `+0xEC`/`+0x44C` and may switch state.
///
/// # Safety
/// `this`, the `+0x7FC` holder, the `+0x1EC` controller and the probe layer
/// must be valid.
///
/// # Confidence
/// medium - every call, offset and comparison is literal; the roles of `+0x45D`
/// and `+0x44C` are inferred from their guards.
pub unsafe fn fn_80ac57e0(this: usize) {
    release_via_slot(this + 0x7FC, 0x1C);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let previous = call1(FN_80070CB0, (this + 0x1EC) as u32);
    call1(FN_80096F60, this as u32);
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    let contact = call1(FN_80070CB0, (this + 0x1EC) as u32);
    if contact == 0 {
        if previous != 0 && platform::read_u8(this + 0x45D) == 0 {
            if crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= read_f32(crate::platform::rel(EN84_FLOAT_80B303F4)) {
                let raised = crate::game::layouts::DEn::at(this as usize).unk_44c().x() + crate::game::layouts::DActor::at(this as usize).unk_310().x();
                crate::game::layouts::DEn::at(this as usize).unk_44c().set_x(raised);
            }
        }
    } else if call1(EN84_FN_8006A200, 1) == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN84_FLOAT_80B303F4)));
    } else {
        let probe = call4_f64x2(
            FN_80075270,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
            (read_f32(crate::platform::rel(EN84_FLOAT_80B303FC)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y()) as f64,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            0,
        );
        if platform::read_u8(this + 0x45D) == 0 || probe == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN84_FLOAT_80B30434)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN84_FLOAT_80B303F8)));
        }
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 || fn_80ac5220(this) != 0 {
        switch_state(this, crate::platform::rel(EN84_DAT_80B75C30));
    }
}

/// Entry step: rebinds the clip pair unconditionally, then seeds the side speed,
/// the angle, `+0x118`, `+0x114` and the `+0x77C` record index.
///
/// # Original
/// - Ghidra: `FUN_80ac5960` at `0x80AC5960` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5960_FUN_80ac5960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Rebinds `+0x83C`, zeroes `+0x874`, and writes `+0xE8`, `+0x102`, `+0x118`,
/// `+0x114` and `+0x77C`.
///
/// # Safety
/// The `+0x7F8`/`+0x7FC`/`+0x83C` holders must be bound.
///
/// # Confidence
/// high - the two blends, the three tables and every store are literal.
pub unsafe fn fn_80ac5960(this: usize) {
    let mut clip = call2(FN_8023A0B0, (this + 0x7F8) as u32, crate::platform::rel(EN84_STR_80B5928C) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x83C) as u32,
        (this + 0x7FC) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN84_FLOAT_80B3042C)) as f64,
        (this + 0x7FC) as u32,
        (this + 0x83C) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN84_FLOAT_80B303F8)) as f64,
        (this + 0x83C) as u32,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_TBL_80B303E0) + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(EN84_TBL_80B303DC) + side * 2)) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_FLOAT_80B303F4))));
    platform::write_u32(this + 0x874, 0);
    platform::write_u32(this + 0x77C, 2);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_DAT_80B30438))));
}

/// Approach step: keeps `+0x874` in step with the player mask and either starts
/// the knock-away ([`fn_80ac4c40`]) or returns to `0x80B75C70`.
///
/// # Original
/// - Ghidra: `FUN_80ac5a30` at `0x80AC5A30` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5a30_FUN_80ac5a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder, runs the frame helpers, writes `+0x874`,
/// `+0xEC`, the position block `+0xAC..+0xB4`, and may call [`fn_80ac4c40`] or
/// switch to `0x80B75C70`.
///
/// # Safety
/// `this`, the holder and the `+0x1EC` controller must be valid.
///
/// # Confidence
/// medium - every call and comparison is literal; the `+0x874` latch role and
/// the five-float probe block are inferred.
pub unsafe fn fn_80ac5a30(this: usize) {
    release_via_slot(this + 0x7FC, 0x1C);
    call1(EN84_FN_8006CE70, this as u32);
    call1(FN_800955F0, this as u32);
    call2(FN_8006EF40, (this + 0x1EC) as u32, 0);
    call2(EN84_FN_8006FA40, (this + 0x1EC) as u32, 0);

    let mut probe = crate::platform::GuestLocal::new( [0f32; 5]);
    let other = call2(FN_80064740, this as u32, probe.as_mut_ptr() as u32) as usize;

    let mask = crate::game::layouts::DActor::at(this as usize).bc().unk_88();
    if (mask & 0x3C00_0000) == 0 {
        if platform::read_u32(this + 0x874) == 0 {
            if other != 0 {
                fn_80ac4c40(this, other);
            }
        } else {
            platform::write_u32(this + 0x874, 0);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x().to_bits()));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y().to_bits()));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().z().to_bits()));
            switch_state(this, crate::platform::rel(EN84_DAT_80B75C70));
        }
    } else {
        platform::write_u32(this + 0x874, 1);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_FLOAT_80B303F4))));
        let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
        if (mask & (0x15u32 << side)) == 0 {
            if other != 0 && probe[0].abs() < read_f32(crate::platform::rel(EN84_FLOAT_80B3043C)) {
                fn_80ac4c40(this, other);
            }
        } else {
            switch_state(this, crate::platform::rel(EN84_DAT_80B75C70));
        }
    }
}

/// Chase step: picks the vertical speed from the press/ground/probe tests and
/// leaves for the object returned by the owner when the class `+0x2E4` slot
/// reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80ac5bc0` at `0x80AC5BC0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5bc0_FUN_80ac5bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder, runs the frame helpers, writes `+0xEC`, and may
/// switch state.
///
/// # Safety
/// `this`, the holder and the owner object at `+0x394` must be live.
///
/// # Confidence
/// medium - every call, constant and branch is literal; the `+0x2E4` slot's
/// meaning is inferred from its guard.
pub unsafe fn fn_80ac5bc0(this: usize) {
    release_via_slot(this + 0x7FC, 0x1C);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    if call1(FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        if call1(EN84_FN_8006A200, 1) == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN84_FLOAT_80B303F4)));
        } else if platform::read_u8(this + 0x45D) == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN84_FLOAT_80B30434)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN84_FLOAT_80B303F8)));
        }
    }

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(platform::read_u32(vtable + 0x2E4) as usize, this as u32) != 0 {
        let owner_vtable = platform::read_u32(this + 0x394) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, (this + 0x394) as u32);
        switch_state(this, object as usize);
    }
}

/// Idle step: clears the vertical speed on a player-mask hit and leaves for the
/// owner object when the class `+0x2E4` slot reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80ac5d00` at `0x80AC5D00` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5d00_FUN_80ac5d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder, runs the frame helpers, may write `+0xEC` and
/// may switch state.
///
/// # Safety
/// `this`, the holder and the owner object must be live.
///
/// # Confidence
/// high - the call order, the mask test and both stores are literal.
pub unsafe fn fn_80ac5d00(this: usize) {
    release_via_slot(this + 0x7FC, 0x1C);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3C00_0000) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN84_FLOAT_80B303F4)));
    }

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    if call1(platform::read_u32(vtable + 0x2E4) as usize, this as u32) != 0 {
        let owner_vtable = platform::read_u32(this + 0x394) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, (this + 0x394) as u32);
        switch_state(this, object as usize);
    }
}
