//! `daEnMet_c`: 22 functions.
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
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 || platform::in_frame(crate::platform::rel(0x80AC_5220u32), || fn_80ac5220(this)) != 0 {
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
                platform::in_frame(crate::platform::rel(0x80AC_4C40u32), || fn_80ac4c40(this, other));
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
                platform::in_frame(crate::platform::rel(0x80AC_4C40u32), || fn_80ac4c40(this, other));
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


/// Allocates and constructs one `0x880`-byte actor of the `daEnTogeTekkyu_c`
/// object hierarchy.
///
/// The export calls the non-standard base constructor `0x80037EF0` - the same
/// one [`alloc_toge_tekkyu_actor`] uses - and installs vtable `0x80B592A8`.
/// It then initialises a model holder at `+0x7DC`, a model-pointer slot at
/// `+0x7F8`, an animation holder at `+0x7FC` and a `0x80B330E0` holder at
/// `+0x83C`. The binder at `0x80AC4B50` fills those holders from
/// `g3d/met.brres`, so this actor is a smaller sibling of the `0x9E0`-byte
/// `daEnTogeTekkyu_c` with the identical `+0x7DC..+0x83C` model layout.
///
/// # Original
/// - Ghidra: `FUN_80ac47d0` at `0x80AC47D0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac47d0_FUN_80ac47d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 when the allocator failed.
///
/// # Side effects
/// Allocates `0x880` bytes and runs the base constructor plus three holder
/// initialisers.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size, offset and store is literal; the base constructor's
/// receiver is inferred (Ghidra shows no visible argument), and the class
/// label comes from the shared layout, not from this export.
pub unsafe fn fn_80ac47d0() -> usize {
    let base = call1(FN_801628C0, 0x880) as usize;
    if base != 0 {
        // inferred: the exporter prints `func_0x80037ef0()` with no arguments;
        // the receiver is the freshly allocated object in r3, as in
        // `alloc_toge_tekkyu_actor`.
        call1(FN_80037EF0, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_92A8));
        call1(FN_80069020, (base + 0x7DC) as u32);
        platform::write_u32(base + 0x7F8, 0);
        call1(FN_80169CD0, (base + 0x7FC) as u32);
        call1(FN_80168D10, (base + 0x83C) as u32);
        platform::write_u32(base + 0x83C, crate::platform::rel(0x80B3_30E0));
    }
    base
}

/// First normaliser of the `0x80AC6BA0` state-descriptor skeleton.
///
/// Same body as [`fn_80ac4410`]: reset through `0x8015F800`, then release
/// through `0x802B9280` when `mode` is positive.
///
/// # Original
/// - Ghidra: `FUN_80ac6ba0` at `0x80AC6BA0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6ba0_FUN_80ac6ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn fn_80ac6ba0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`fn_80ac6ba0`].
///
/// # Original
/// - Ghidra: `FUN_80ac6c00` at `0x80AC6C00` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c00_FUN_80ac6c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same as [`fn_80ac6ba0`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80ac6ba0`].
pub unsafe fn fn_80ac6c00(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed state-descriptor pointer `0x80353AE4`.
///
/// The four producers of this skeleton return the shared `0x80353A6x`/
/// `0x80353B2x` base states; `0x80353AA4` and `0x80353B24` are also compared by
/// the `Wm_en_quicksand` block ([`fn_80ad0070`], [`fn_80ad10a0`]).
///
/// # Original
/// - Ghidra: `FUN_80ac6c60` at `0x80AC6C60` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c60_FUN_80ac6c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353AE4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac6c60() -> u32 {
    0x8035_3AE4
}

/// Returns the fixed state-descriptor pointer `0x80353B24`.
///
/// # Original
/// - Ghidra: `FUN_80ac6c70` at `0x80AC6C70` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c70_FUN_80ac6c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353B24`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac6c70() -> u32 {
    0x8035_3B24
}

/// Returns the fixed state-descriptor pointer `0x80353AA4`.
///
/// # Original
/// - Ghidra: `FUN_80ac6c80` at `0x80AC6C80` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c80_FUN_80ac6c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353AA4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac6c80() -> u32 {
    0x8035_3AA4
}

/// Returns the fixed state-descriptor pointer `0x80353A64`.
///
/// # Original
/// - Ghidra: `FUN_80ac6c90` at `0x80AC6C90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c90_FUN_80ac6c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353A64`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac6c90() -> u32 {
    0x8035_3A64
}

/// Walks the `+0x30` child chain while each child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// Byte-identical to [`fn_80ac45d0`].
///
/// # Original
/// - Ghidra: `FUN_80ac6d80` at `0x80AC6D80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6d80_FUN_80ac6d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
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
pub unsafe fn fn_80ac6d80(node: usize) -> usize {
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
/// Byte-identical to [`fn_80ac46b0`].
///
/// # Original
/// - Ghidra: `FUN_80ac6e60` at `0x80AC6E60` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6e60_FUN_80ac6e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated.
///
/// # Confidence
/// medium - the two library calls are the module's established `strrchr`/
/// `strcmp`; the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn fn_80ac6e60(name_object: usize, other: usize) -> bool {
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

/// Deleting-destructor forwarder; the first of this skeleton's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80ac6f20` at `0x80AC6F20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6f20_FUN_80ac6f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80ac6f20(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80ac6f20`].
///
/// # Original
/// - Ghidra: `FUN_80ac6f50` at `0x80AC6F50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6f50_FUN_80ac6f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80ac6f50(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Binds `g3d/met.brres` to the actor: model holder `+0x7F8`, animation holder
/// `+0x7FC` and the clip-driven second holder `+0x83C`.
///
/// The model name is the word at `0x80B5926C` and the archive path the export
/// prints as `s_g3d_met_brres_80b59270`. The clip name at `0x80B5928C` is
/// looked up in that model and bound together with the model node.
///
/// # Original
/// - Ghidra: `FUN_80ac4b50` at `0x80AC4B50` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4b50_FUN_80ac4b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the three holders.
///
/// # Side effects
/// Allocates one model, writes `+0x7F8`, `+0x7FC` and `+0x83C`, and opens and
/// closes the `+0x7DC` resource holder.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the archive path, the node name, every holder offset and all six call
/// shapes are literal.
pub unsafe fn fn_80ac4b50(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x7DC) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN84_DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(EN84_DAT_8042A038) + 4,
        crate::platform::rel(EN84_DAT_80B5926C) as u32,
        crate::platform::rel(EN84_STR_80B59270) as u32,
    );
    platform::write_u32(this + 0x7F8, model);

    let node = call2(FN_80239E30, (this + 0x7F8) as u32, crate::platform::rel(EN84_DAT_80B5926C) as u32);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x7FC) as u32,
        node_word.as_mut_ptr() as u32,
        (this + 0x7DC) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (this + 0x7FC) as u32);

    let mut clip = call2(FN_8023A0B0, (this + 0x7F8) as u32, crate::platform::rel(EN84_STR_80B5928C) as u32);
    // observed: the export passes `&local_24` (the node word) as the body array
    // and `&local_28` (clip, node) as the clip array.
    let mut body = crate::platform::GuestLocal::new( [node, node]);
    let mut clip_pair = crate::platform::GuestLocal::new( [clip, node]);
    call5(
        FN_801650D0,
        (this + 0x83C) as u32,
        body.as_mut_ptr() as u32,
        clip_pair.as_mut_ptr() as u32,
        (this + 0x7DC) as u32,
        0,
    );
    call1(FN_800690E0, (this + 0x7DC) as u32);
}

/// Knocks the actor away from `other`: drops it slightly, faces it, clears the
/// speed block, copies the player byte and enters the `0x80353A64` state.
///
/// # Original
/// - Ghidra: `FUN_80ac4c40` at `0x80AC4C40` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4c40_FUN_80ac4c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being knocked away.
/// * `other` - attacker whose X position picks the side and whose vtable slot
///   `+0x6C` yields the player byte.
///
/// # Side effects
/// Writes `+0x7C4`, `+0x77C`, `+0xB0`, `+0x348`, the `+0xE8..+0xFC` block,
/// `+0x38D`, `+0x178`, `+0x175`, `+0x284`, four `+0x6x0` flag words; emits
/// sound `0x1BC`; switches to `0x80353A64`.
///
/// # Safety
/// Both actors must be live and `other` must expose the `+0x6C` accessor.
///
/// # Confidence
/// medium - every store and constant is literal; the roles of `+0x7C4` and the
/// four `0xFFF3FFFF` masks are inferred from their use in the sibling steps.
pub unsafe fn fn_80ac4c40(this: usize, other: usize) {
    platform::write_u8(this + 0x7C4, 1);
    platform::write_u32(this + 0x77C, 0);
    let dropped = read_f32(this + 0xB0) - read_f32(crate::platform::rel(EN84_FLOAT_80B303F8));
    write_f32(this + 0xB0, dropped);

    let behind = read_f32(this + 0xAC) > read_f32(other + 0xAC);
    platform::write_u8(this + 0x348, behind as u8);

    let zero = platform::read_u32(crate::platform::rel(EN84_FLOAT_80B303F4));
    platform::write_u32(this + 0xE8, zero);
    platform::write_u32(this + 0xEC, zero);
    platform::write_u32(this + 0xF0, zero);
    platform::write_u32(this + 0xF4, zero);
    platform::write_u32(this + 0xF8, platform::read_u32(crate::platform::rel(EN84_DAT_80B3040C)));
    platform::write_u32(this + 0xFC, zero);

    let vtable = platform::read_u32(other + 0x60) as usize;
    let accessor = platform::read_u32(vtable + 0x6C) as usize;
    let source = call1(accessor, other as u32) as usize;
    let slot = platform::read_u8(source);

    platform::write_u8(this + 0x38D, slot);
    platform::write_u32(this + 0x178, platform::read_u32(this + 0x178) | 0xA0);
    platform::write_u8(this + 0x175, 9);
    platform::write_u8(this + 0x284, slot);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x1BC,
        position.as_mut_ptr() as u32,
        0,
    );

    switch_state(this, EN84_DAT_80353A64);

    platform::write_u32(this + 0x614, platform::read_u32(this + 0x614) & 0xFFF3_FFFF);
    platform::write_u32(this + 0x620, platform::read_u32(this + 0x620) & 0xFFF3_FFFF);
    platform::write_u32(this + 0x630, platform::read_u32(this + 0x630) & 0xFFF3_FFFF);
    platform::write_u32(this + 0x640, platform::read_u32(this + 0x640) & 0xFFF3_FFFF);

    let player = platform::read_u8(this + 0x38D);
    platform::write_u8(this + 0x284, player);
    platform::write_u8(this + 0x38D, 0xFF);
}

/// Contact predicate: asks `other` for its attack slot, then turns the actor
/// toward it when the pair is not already facing each other.
///
/// `other`'s vtable slot `+0x3F4` decides whether the contact applies at all
/// (returning 0 means "no"). The region test at `0x80353A64` must then fail
/// (the export treats a zero result as "inside"), and the `0x80064A30` side
/// code must disagree with `+0x348`; the `+0x7C4` flag inverts that comparison.
///
/// # Original
/// - Ghidra: `FUN_80ac4ee0` at `0x80AC4EE0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4ee0_FUN_80ac4ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that may turn.
/// * `other` - attacker whose vtable decides whether the contact applies.
///
/// # Returns
/// `1` when the contact applied, `0` when `other` rejected it.
///
/// # Side effects
/// May write `+0x348`, `+0x102`, `+0xE8` and `+0xF4`.
///
/// # Safety
/// Both actors and `other`'s class vtable must be live; the two side tables
/// must be readable.
///
/// # Confidence
/// medium - the argument slits and every table read are literal; the inverted
/// region test is taken from the `-uVar | uVar` idiom and the `+0x7C4` role is
/// inferred from [`fn_80ac4c40`].
pub unsafe fn fn_80ac4ee0(this: usize, other: usize) -> u32 {
    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let contact = platform::read_u32(other_vtable + 0x3F4) as usize;
    if call3(contact, other as u32, this as u32, 0) == 0 {
        return 0;
    }

    let owner_vtable = platform::read_u32(this + 0x394) as usize;
    let get_object = platform::read_u32(owner_vtable + 0x28) as usize;
    let object = call1(get_object, (this + 0x394) as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let inside = call2(
        platform::read_u32(object_vtable + 0x14) as usize,
        object as u32,
        EN84_DAT_80353A64 as u32,
    );

    if inside == 0 {
        let side = call2_f64_f64(
            FN_80064A30,
            (read_f32(other + 0xAC) + read_f32(other + 0xD0)) as f64,
            (read_f32(this + 0xAC) + read_f32(this + 0xD0)) as f64,
        ) as u8;

        let facing = platform::read_u8(this + 0x348);
        let armed = platform::read_u8(this + 0x7C4) != 0;
        if (!armed && facing != side) || (armed && facing == side) {
            let next = facing ^ 1;
            platform::write_u8(this + 0x348, next);
            let table = if armed {
                crate::platform::rel(EN84_TBL_80B303DC)
            } else {
                EN84_TBL_8042C1A4
            };
            platform::write_u16(
                this + 0x102,
                platform::read_u16(table + next as usize * 2),
            );
            let speed = -read_f32(this + 0xE8);
            write_f32(this + 0xE8, speed);
            let drift = -read_f32(this + 0xF4);
            write_f32(this + 0xF4, drift);
        }
    }
    1
}

/// Ground predicate: probes the ground one step to the side of the actor and
/// reports whether the probe returned status `3`.
///
/// The export's `countLeadingZeros((probe & 0xFF) - 3) >> 5` is the compiler's
/// branch-free `(probe & 0xFF) == 3`.
///
/// # Original
/// - Ghidra: `FUN_80ac5220` at `0x80AC5220` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5220_FUN_80ac5220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose side offset, height and layer are probed.
///
/// # Returns
/// `1` when the probe status is `3`, `0` otherwise.
///
/// # Side effects
/// None beyond the probe itself.
///
/// # Safety
/// The actor's layer byte `+0x38F` must be a valid probe layer.
///
/// # Confidence
/// medium - the probe call and the side table are literal; the status value
/// `3` is the module-wide "ground hit" code used by [`fn_80a6cab0`].
pub unsafe fn fn_80ac5220(this: usize) -> u32 {
    let side = platform::read_u8(this + 0x348) as usize;
    let probe = call4_f64x2(
        FN_80075270,
        (read_f32(this + 0xAC) + read_f32(crate::platform::rel(EN84_TBL_80B30418) + side * 4)) as f64,
        (read_f32(this + 0xB0) - read_f32(crate::platform::rel(EN84_FLOAT_80B30420))) as f64,
        platform::read_u8(this + 0x38F) as u32,
        0,
    );
    let shifted = (probe & 0xFF).wrapping_sub(3);
    shifted.leading_zeros() >> 5
}

/// Spawns the fifteen-word effect block below the actor and returns the commit
/// result.
///
/// The block is seeded once per process into the three `12`-byte records at
/// `0x80B75DA4` (guarded by the `0x80B75DA0` byte) and copied from record
/// `+0x77C` on every call. Words `+0x00..+0x0C` carry the spawn point, `+0x10`
/// the selected record, and the last eight words the shared
/// `0x80B303F4` word.
///
/// # Original
/// - Ghidra: `FUN_80ac53e0` at `0x80AC53E0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac53e0_FUN_80ac53e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the record and the `0x80B75DA4` table.
///
/// # Returns
/// The word `0x800B8700` returns for the commit (`uVar2` in the export).
///
/// # Side effects
/// Seeds nine words at `0x80B75DA4..0x80B75DC4` on first use, then calls
/// `0x800B8700` and `0x802DCA98`.
///
/// # Safety
/// `this` must be live and its record index `+0x77C` in `0..2`.
///
/// # Confidence
/// medium - the table seed, the record copy and both calls are literal; the
/// field roles inside the block are inferred from their position.
pub unsafe fn fn_80ac53e0(this: usize) -> u32 {
    if platform::read_u8(crate::platform::rel(EN84_DAT_80B75DA0)) == 0 {
        platform::write_u32(
            crate::platform::rel(EN84_DAT_80B75DA4),
            platform::read_u32(crate::platform::rel(EN84_FLOAT_80B303F8)),
        );
        platform::write_u32(
            crate::platform::rel(EN84_DAT_80B75DA4) + 4,
            platform::read_u32(crate::platform::rel(EN84_FLOAT_80B30424)),
        );
        platform::write_u32(
            crate::platform::rel(EN84_DAT_80B75DA4) + 8,
            platform::read_u32(crate::platform::rel(EN84_FLOAT_80B303F8)),
        );
        let shared = platform::read_u32(crate::platform::rel(EN84_FLOAT_80B30428));
        platform::write_u32(crate::platform::rel(EN84_DAT_80B75DA4) + 0x0C, shared);
        platform::write_u32(crate::platform::rel(EN84_DAT_80B75DA4) + 0x10, shared);
        platform::write_u32(crate::platform::rel(EN84_DAT_80B75DA4) + 0x14, shared);
        platform::write_u32(crate::platform::rel(EN84_DAT_80B75DA4) + 0x18, shared);
        platform::write_u32(crate::platform::rel(EN84_DAT_80B75DA4) + 0x1C, shared);
        platform::write_u32(crate::platform::rel(EN84_DAT_80B75DA4) + 0x20, shared);
        platform::write_u8(crate::platform::rel(EN84_DAT_80B75DA0), 1);
    }

    let index = platform::read_u32(this + 0x77C) as usize;
    let record = crate::platform::rel(EN84_DAT_80B75DA4) + index * 0xC;

    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[1] = read_f32(this + 0xAC).to_bits();
    block[2] = (read_f32(this + 0xB0) - read_f32(crate::platform::rel(EN84_FLOAT_80B3042C))).to_bits();
    block[3] = read_f32(this + 0xB4).to_bits();
    block[4] = platform::read_u32(record);
    block[5] = platform::read_u32(record + 4);
    block[6] = platform::read_u32(record + 8);
    let shared = platform::read_u32(crate::platform::rel(EN84_FLOAT_80B303F4));
    let mut fill = 7usize;
    while fill < 15 {
        block[fill] = shared;
        fill += 1;
    }

    let result = call3(
        EN84_FN_800B8700,
        (this + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        EN84_FN_802DCA98,
        block.as_mut_ptr() as u32,
        crate::platform::rel(EN84_LB_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}
