//! `daEnMechaKoopa_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Rebinds the actor to variant 0 when its owner object is inside the
/// `0x80B759E0` region, then refreshes the `+0xE8` speed from the side table.
///
/// # Original
/// - Ghidra: `FUN_80ac2dc0` at `0x80AC2DC0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2dc0_FUN_80ac2dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// May call the untranslated variant binder `0x80AC1800` and writes the `+0xE8`
/// speed word.
///
/// # Safety
/// The owner object at `+0x394`, its vtable slot `+0x2C` result and the object
/// vtable slot `+0x18` must be valid.
///
/// # Confidence
/// medium - the two vtable hops, the region word and the table read are literal;
/// the binder body is untranslated, so its float ABI is the one wave 55 used.
pub unsafe fn fn_80ac2dc0(this: usize) {
    let owner_vtable = platform::read_u32(this + 0x394) as usize;
    let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
    let object = call1(get_object, (this + 0x394) as u32) as usize;

    let object_vtable = platform::read_u32(object) as usize;
    let contains = platform::read_u32(object_vtable + 0x18) as usize;
    if call2(contains, object as u32, crate::platform::rel(EN84_DAT_80B759E0) as u32) != 0 {
        call5_f64x2(
            crate::platform::rel(FN_80AC1800),
            platform::read_f32(crate::platform::rel(DAT_80B30228)) as f64,
            platform::read_f32(crate::platform::rel(DAT_80B30224)) as f64,
            this as u32,
            0,
            0,
        );
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_TBL_80B30318) + side * 4)));
}

/// Per-frame step: releases the two clip holders, emits `0x20E` when the
/// `+0x588` clip position reaches the `0x80B30320` threshold, runs the frame
/// helpers, and turns toward a newly found partner every `0x28` frames.
///
/// The `+0x5FA` byte is a countdown. When it reaches zero it is reloaded with
/// `0x28` and the `0x80064740` probe (translated as [`fn_80ac1cd0`]) looks for
/// a partner; a partner on the opposite side of `+0xAC` then forces the state
/// switch even when the button mask is clear.
///
/// # Original
/// - Ghidra: `FUN_80ac2e70` at `0x80AC2E70` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2e70_FUN_80ac2e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases the `+0x5C0`/`+0x548` holders, may emit sound event `0x20E`, writes
/// `+0xEC`, `+0x5FA` and possibly switches to the `0x80B759E0` state.
///
/// # Safety
/// `this`, both holders, the `+0x1EC` controller and the sound manager must be
/// valid.
///
/// # Confidence
/// medium - every call, offset and the `0x28` reload are literal; the roles of
/// the `+0x588` threshold and of the contact probe are inferred.
pub unsafe fn fn_80ac2e70(this: usize) {
    release_via_slot(this + 0x5C0, 0x14);
    release_via_slot(this + 0x548, 0x1C);

    let clip = call1_ret_f32(FN_80168080, (this + 0x588) as u32);
    if read_f32(crate::platform::rel(EN84_FLOAT_80B30320)) == clip {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            FN_80197F00,
            platform::read_u32(DAT_80429D5C),
            0x20E,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);
    let contact = call1(FN_80070CB0, (this + 0x1EC) as u32);
    if contact != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B3027C))));
    }
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    let mut turn = (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0;

    let countdown = platform::read_u8(this + 0x5FA).wrapping_sub(1);
    platform::write_u8(this + 0x5FA, countdown);
    if countdown == 0 {
        platform::write_u8(this + 0x5FA, 0x28);
        let partner = probe_contact(this);
        if partner != 0 {
            let partner_behind = read_f32(partner + 0xAC) < crate::game::layouts::DBaseActor::at(this as usize).pos().x();
            if partner_behind != (side != 0) {
                turn = true;
            }
        }
    }

    if turn {
        switch_state(this, crate::platform::rel(EN84_DAT_80B759E0));
    }
}

/// Per-frame step that blends the `+0x102` angle toward the side table entry
/// and re-enters the `0x80B75B20` state when the blend completes.
///
/// Everything before the angle step is the same sequence as
/// [`fn_80ac2e70`]: release the two holders, emit `0x20E` on the `+0x588`
/// threshold, run the frame helpers and clear `+0xEC` on contact.
///
/// # Original
/// - Ghidra: `FUN_80ac3020` at `0x80AC3020` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3020_FUN_80ac3020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases both holders, may emit sound `0x20E`, writes `+0x102`/`+0xEC`, and
/// may switch to `0x80B75B20` with the object returned by the owner vtable.
///
/// # Safety
/// As [`fn_80ac2e70`]; the owner vtable slots `+0x2C` and `+0xD4` must exist.
///
/// # Confidence
/// medium - the call order and the `0x400` blend mode are literal; the meaning
/// of the `0x8015F4F0` completion result and of the handed-over object is
/// inferred.
pub unsafe fn fn_80ac3020(this: usize) {
    release_via_slot(this + 0x5C0, 0x14);
    release_via_slot(this + 0x548, 0x1C);

    let clip = call1_ret_f32(FN_80168080, (this + 0x588) as u32);
    if read_f32(crate::platform::rel(EN84_FLOAT_80B30320)) == clip {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            FN_80197F00,
            platform::read_u32(DAT_80429D5C),
            0x20E,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);
    let contact = call1(FN_80070CB0, (this + 0x1EC) as u32);
    if contact != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B3027C))));
    }
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target = platform::read_u16(crate::platform::rel(EN84_TBL_80B3022C) + side * 2) as i16 as i32 as u32;
    let reached = call3(FN_8015F4F0, (this + 0x102) as u32, target, 0x400);
    if reached != 0 {
        let owner_vtable = platform::read_u32(this + 0x394) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, (this + 0x394) as u32);
        switch_state(this, object as usize);
    }
}

/// Per-frame step that releases both holders, runs the shared transform helper
/// and the `0x80AC1D50` step, and leaves for `0x80B75B20` once the attack
/// countdown is spent.
///
/// # Original
/// - Ghidra: `FUN_80ac31a0` at `0x80AC31A0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac31a0_FUN_80ac31a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases `+0x5C0`/`+0x548`, runs [`fn_80ac1d50`], reads and decrements the
/// `+0x5F8` countdown through [`fn_80ac1e10`], and may switch state.
///
/// # Safety
/// `this` and both holders must be live.
///
/// # Confidence
/// high - only four calls, one helper and one guard; all are literal.
pub unsafe fn fn_80ac31a0(this: usize) {
    release_via_slot(this + 0x5C0, 0x14);
    release_via_slot(this + 0x548, 0x1C);
    call1(FN_8006CDE0, this as u32);
    fn_80ac1d50(this);
    if fn_80ac1e10(this) == 0 {
        switch_state(this, crate::platform::rel(EN84_DAT_80B75B20));
    }
}

/// Per-frame step that flips the side byte and negates the speed when the
/// attack buttons are pressed, then leaves for `0x80B75B20` (countdown spent)
/// or `0x80B75A20` (speed reached zero while the countdown runs).
///
/// # Original
/// - Ghidra: `FUN_80ac3650` at `0x80AC3650` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3650_FUN_80ac3650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Writes `+0x348`, `+0x102` and `+0xE8`; runs [`fn_80ac1d50`] and
/// [`fn_80ac1e10`]; may switch state once.
///
/// # Safety
/// `this` and both holders must be live; the `0x80B302B4` factor must be
/// readable.
///
/// # Confidence
/// medium - the mask, the flip, the angle table and the speed negation are
/// literal; the factor's gameplay meaning is inferred.
pub unsafe fn fn_80ac3650(this: usize) {
    release_via_slot(this + 0x5C0, 0x14);
    release_via_slot(this + 0x548, 0x1C);
    call1(EN84_FN_8006CD90, this as u32);
    call1(FN_8006CDE0, this as u32);
    fn_80ac1d50(this);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 {
        let next = (side ^ 1) as u8;
        crate::game::layouts::DActor::at(this as usize).set_facing(next);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(EN84_TBL_80B3022C) + next as usize * 2)) as i16);
        let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * -read_f32(crate::platform::rel(DAT_80B302B4));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    }

    if fn_80ac1e10(this) == 0 {
        switch_state(this, crate::platform::rel(EN84_DAT_80B75B20));
    } else if crate::game::layouts::DBaseActor::at(this as usize).speed().x() == read_f32(crate::platform::rel(DAT_80B3027C)) {
        switch_state(this, crate::platform::rel(EN84_DAT_80B75A20));
    }
}

/// Enters the attack state: sets the `+0x120` busy bit, emits sound `0x20A`,
/// seeds the whole `+0xE8..+0x178` block and re-arms the variant through
/// [`fn_80ac1d00`].
///
/// # Original
/// - Ghidra: `FUN_80ac3770` at `0x80AC3770` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3770_FUN_80ac3770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Writes `+0x120`, `+0xE8`, `+0xEC`, `+0xF0`, `+0x102`, `+0x114`, `+0x134`,
/// `+0x175`, `+0x178` and calls [`fn_80ac1d00`].
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - every constant, table base and store is literal; only the `0x90`
/// flag bits' meaning is unknown.
pub unsafe fn fn_80ac3770(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(crate::game::layouts::DBaseActor::at(this as usize).flags_120() | 4);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x20A,
        position.as_mut_ptr() as u32,
        0,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_TBL_80B30340) + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_DAT_80B30348))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B3027C))));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(EN84_TBL_80B3022C) + side * 2)) as i16);
    crate::game::layouts::DActor::at(this as usize).set_unk_134(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN84_DAT_80B3034C))));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 0x90);
    fn_80ac1d00(this);
}

/// Per-frame step that emits `0x20B` on a button press, turns the actor around
/// and clears the `+0x38D` player byte on either terminal transition.
///
/// # Original
/// - Ghidra: `FUN_80ac3870` at `0x80AC3870` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3870_FUN_80ac3870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases both holders, may emit sound `0x20B`, writes `+0x348`, `+0x102`,
/// `+0xE8` and `+0x38D`, and may switch to `0x80B75B20`/`0x80B75A20`.
///
/// # Safety
/// As [`fn_80ac3650`].
///
/// # Confidence
/// medium - the mask, the flip and the two transitions are literal; the `0xFF`
/// written to `+0x38D` is an "unset" marker inferred from [`fn_80ac2370`].
pub unsafe fn fn_80ac3870(this: usize) {
    release_via_slot(this + 0x5C0, 0x14);
    release_via_slot(this + 0x548, 0x1C);
    call1(FN_8006CDE0, this as u32);
    fn_80ac1d50(this);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            FN_80197F00,
            platform::read_u32(DAT_80429D5C),
            0x20B,
            position.as_mut_ptr() as u32,
            0,
        );

        let next = (side ^ 1) as u8;
        crate::game::layouts::DActor::at(this as usize).set_facing(next);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(EN84_TBL_80B3022C) + next as usize * 2)) as i16);
        let speed = -crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    }

    if fn_80ac1e10(this) == 0 {
        crate::game::layouts::DActor::at(this as usize).set_owner_player((0xFF as u8) as i8);
        switch_state(this, crate::platform::rel(EN84_DAT_80B75B20));
    } else if crate::game::layouts::DBaseActor::at(this as usize).speed().x() == read_f32(crate::platform::rel(DAT_80B3027C)) {
        crate::game::layouts::DActor::at(this as usize).set_owner_player((0xFF as u8) as i8);
        switch_state(this, crate::platform::rel(EN84_DAT_80B75A20));
    }
}

/// Leaves the attack state: clears the `+0x120` busy bit, emits sound `0x20D`
/// and re-arms variant 3 through `0x80AC1800`.
///
/// # Original
/// - Ghidra: `FUN_80ac39c0` at `0x80AC39C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac39c0_FUN_80ac39c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Writes `+0x120`, emits sound `0x20D`, and calls the untranslated binder.
///
/// # Safety
/// `this` must be live and the sound manager valid.
///
/// # Confidence
/// high - the mask clear, the event id and the binder arguments are literal.
pub unsafe fn fn_80ac39c0(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(crate::game::layouts::DBaseActor::at(this as usize).flags_120() & 0xFFFF_FFFB);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x20D,
        position.as_mut_ptr() as u32,
        0,
    );

    call5_f64x2(
        crate::platform::rel(FN_80AC1800),
        platform::read_f32(crate::platform::rel(DAT_80B30228)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B30224)) as f64,
        this as u32,
        3,
        1,
    );
}

/// Per-frame step that leaves for `0x80B759A0` once the `+0x588` holder
/// reports a phase change.
///
/// # Original
/// - Ghidra: `FUN_80ac3a60` at `0x80AC3A60` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac3a60_FUN_80ac3a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor.
///
/// # Side effects
/// Releases both holders, runs the shared frame helpers and may switch state.
///
/// # Safety
/// `this` and both holders must be live.
///
/// # Confidence
/// medium - the call order is literal; the `0x80169020` result role is inferred
/// from its guard.
pub unsafe fn fn_80ac3a60(this: usize) {
    release_via_slot(this + 0x5C0, 0x14);
    release_via_slot(this + 0x548, 0x1C);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);
    let contact = call1(FN_80070CB0, (this + 0x1EC) as u32);
    if contact != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B3027C))));
    }
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    if call1(EN84_FN_80169020, (this + 0x588) as u32) != 0 {
        switch_state(this, crate::platform::rel(EN84_DAT_80B759A0));
    }
}
