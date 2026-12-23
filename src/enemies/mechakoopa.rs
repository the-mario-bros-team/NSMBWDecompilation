//! `daEnMechaKoopa_c`: 32 functions.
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
        // observed: `bl 0x80AC1CD0`, the body `probe_contact` repeats.
        let partner = crate::platform::in_frame(crate::platform::rel(0x80AC_1CD0u32), || probe_contact(this));
        if partner != 0 {
            let partner_behind = read_f32(partner + 0xAC) < crate::game::layouts::DBaseActor::at(this as usize).pos().x();
            // observed 0x80AC2F9C `cmpl r3,r0`: the 0/1 CR0.LT result is compared
            // against the raw facing byte, not against `side != 0`.
            if (partner_behind as u32) != side {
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
    platform::in_frame(crate::platform::rel(0x80AC_1D50u32), || fn_80ac1d50(this));
    if platform::in_frame(crate::platform::rel(0x80AC_1E10u32), || fn_80ac1e10(this)) == 0 {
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
    platform::in_frame(crate::platform::rel(0x80AC_1D50u32), || fn_80ac1d50(this));

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 {
        let next = (side ^ 1) as u8;
        crate::game::layouts::DActor::at(this as usize).set_facing(next);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(EN84_TBL_80B3022C) + next as usize * 2)) as i16);
        let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * -read_f32(crate::platform::rel(DAT_80B302B4));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    }

    if platform::in_frame(crate::platform::rel(0x80AC_1E10u32), || fn_80ac1e10(this)) == 0 {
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
    platform::in_frame(crate::platform::rel(0x80AC_1D00u32), || fn_80ac1d00(this));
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
    platform::in_frame(crate::platform::rel(0x80AC_1D50u32), || fn_80ac1d50(this));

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

    if platform::in_frame(crate::platform::rel(0x80AC_1E10u32), || fn_80ac1e10(this)) == 0 {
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


// ---------------------------------------------------------------------------
// Wave 69: `0x80AC0000` bucket continuation.
//
// Three state-descriptor skeletons and the actor constructors they front:
// `0x80AC4410..0x80AC47D0` (the `g3d/met.brres` actor family),
// `0x80AC6BA0..0x80AC6F80` (the `g3d/huhu.brres` actor) and
// `0x80ACD5E0..0x80ACD9A0` (the `net_walk` / rail-poly-child family).
// Each skeleton is the same five-entry shape seen in waves 46, 54, 55 and 68:
// two normalisers, N constant producers, the `+0x30` chain walker, the
// `:`-suffix name predicate and two 48-byte deleting-destructor forwarders.
// ---------------------------------------------------------------------------

/// First normaliser of the `0x80AC4410` state-descriptor skeleton.
///
/// When `descriptor` is non-null its name/vtable fields are reset through
/// `0x8015F800`, and a positive `mode` additionally runs `0x802B9280` on it.
/// This is the same skeleton entry as [`fn_80ac0280`] and [`fn_80a15870`].
///
/// # Original
/// - Ghidra: `FUN_80ac4410` at `0x80AC4410` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4410_FUN_80ac4410.c`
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
pub unsafe fn fn_80ac4410(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`fn_80ac4410`].
///
/// # Original
/// - Ghidra: `FUN_80ac4470` at `0x80AC4470` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4470_FUN_80ac4470.c`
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
/// Same as [`fn_80ac4410`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80ac4410`].
pub unsafe fn fn_80ac4470(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed state-descriptor pointer `0x80357BF4`.
///
/// The same word is returned by [`fn_80ac0370`] and is the descriptor used by
/// the `0x80A10000` bucket's brick family, so it is a shared base state rather
/// than a class-private one.
///
/// # Original
/// - Ghidra: `FUN_80ac44d0` at `0x80AC44D0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac44d0_FUN_80ac44d0.c`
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
pub unsafe fn fn_80ac44d0() -> u32 {
    0x8035_7BF4
}

/// Returns the fixed state-descriptor pointer `0x80352DB4`.
///
/// # Original
/// - Ghidra: `FUN_80ac44e0` at `0x80AC44E0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac44e0_FUN_80ac44e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80352DB4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80ac44e0() -> u32 {
    0x8035_2DB4
}

/// Walks the `+0x30` child chain while each child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`fn_80ac0460`].
///
/// # Original
/// - Ghidra: `FUN_80ac45d0` at `0x80AC45D0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac45d0_FUN_80ac45d0.c`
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
pub unsafe fn fn_80ac45d0(node: usize) -> usize {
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
/// - Ghidra: `FUN_80ac46b0` at `0x80AC46B0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac46b0_FUN_80ac46b0.c`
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
/// Both strings must be NUL-terminated; the export does not check the
/// `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn fn_80ac46b0(name_object: usize, other: usize) -> bool {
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

/// Deleting-destructor forwarder; the first of the skeleton's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80ac4770` at `0x80AC4770` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4770_FUN_80ac4770.c`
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
pub unsafe fn fn_80ac4770(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80ac4770`].
///
/// # Original
/// - Ghidra: `FUN_80ac47a0` at `0x80AC47A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac47a0_FUN_80ac47a0.c`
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
pub unsafe fn fn_80ac47a0(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Binds one `mecha_koopa` variant: archive, model node, two clips and the
/// two attack/animation holders.
///
/// Variant `variant` selects a clip-name pointer from `0x80B30210` and is
/// latched at `+0x5FC`. The `g3d/mecha_koopa.brres` model is built into
/// `+0x544`, the main holder is created at `+0x548`, and the two clip-driven
/// sub-objects are created at `+0x588` and `+0x5C0`.
///
/// # Original
/// - Ghidra: `FUN_80ac16d0` at `0x80AC16D0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac16d0_FUN_80ac16d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
/// * `variant` - index into the clip table `0x80B30210`.
///
/// # Side effects
/// Allocates one model and three holders; writes `+0x5FC`, `+0x544`, `+0x548`,
/// `+0x588` and `+0x5C0`.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid; `variant`
/// must be in range for the clip table.
///
/// # Confidence
/// high - both strings, the clip table, every holder offset and all six call
/// shapes are literal.
pub unsafe fn fn_80ac16d0(this: usize, variant: usize) {
    platform::write_u8(this + 0x5FC, variant as u8);
    call5(
        FN_800690C0,
        (this + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B58CF8) as u32,
        crate::platform::rel(STR_80B58CE0) as u32,
    );
    platform::write_u32(this + 0x544, model);

    let node = call2(FN_80239E30, (this + 0x544) as u32, crate::platform::rel(STR_80B58CF8) as u32);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x548) as u32,
        node_word.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BD0, (this + 0x548) as u32);

    let clip_name = platform::read_u32(crate::platform::rel(TBL_80B30210) + variant * 4);
    let clip_a = call2(FN_8023A0B0, (this + 0x544) as u32, clip_name);
    let mut body_a = crate::platform::GuestLocal::new( [node]);
    let mut clip_a_word = crate::platform::GuestLocal::new( [clip_a]);
    call5(
        FN_801650D0,
        (this + 0x588) as u32,
        body_a.as_mut_ptr() as u32,
        clip_a_word.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
    );

    let clip_b = call2(FN_8023A200, (this + 0x544) as u32, clip_name);
    let mut body_b = crate::platform::GuestLocal::new( [node]);
    let mut clip_b_word = crate::platform::GuestLocal::new( [clip_b]);
    call6(
        FN_80166830,
        (this + 0x5C0) as u32,
        body_b.as_mut_ptr() as u32,
        clip_b_word.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
        1,
    );
    call1(FN_800690E0, (this + 0x528) as u32);
}

/// Rebuilds the `mecha_koopa` actor's `+0x7C` matrix from its position,
/// angles and the owner object at `+0x394`.
///
/// The owner's vtable slot `+0x28` returns an object; its slot `+0x14` is
/// asked whether the actor is inside the region at `0x80B75A5C`. When it is,
/// `0x80097A20` overwrites the position from the snapshot at `+0x5EC`. The
/// matrix is then assembled from the three angles, combined with the basis
/// vector at `0x80B75978`, and finally inverted and applied to the holder at
/// `+0x548`.
///
/// # Original
/// - Ghidra: `FUN_80ac1920` at `0x80AC1920` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1920_FUN_80ac1920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Writes the position at `+0xAC`/`+0xB0`, the matrix at `+0x7C`, and the
/// three holders/transforms driven through `0x8016A170`, `0x8016A150` and
/// `0x8016A1A0`.
///
/// # Safety
/// `this`, its owner at `+0x394` and the holder at `+0x548` must be live; the
/// region object `0x80B75A5C` and the basis vector must be readable.
///
/// # Confidence
/// medium - every call and offset is literal; the semantics of the `+0x14`
/// predicate and of `0x80097A20` are inferred from the surrounding matrix
/// work.
pub unsafe fn fn_80ac1920(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);

    // `lwzu r12,0x394(r3)`: `+0x394` is an embedded object whose vtable is
    // its first word; it is passed as `this`.
    let owner = this + 0x394;
    let get_object = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let object = call1(get_object, owner as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let contains = platform::read_u32(object_vtable + 0x14) as usize;
    if call2(contains, object as u32, crate::platform::rel(DAT_80B75A5C) as u32) != 0 {
        let mut snapshot = crate::platform::GuestLocal::new( [0f32; 4]);
        call3(
            FN_80097A20,
            snapshot.as_mut_ptr() as u32,
            this as u32,
            (this + 0x5EC) as u32,
        );
        position[0] = snapshot[0];
        position[1] = snapshot[1];
        position[2] = snapshot[2];
        platform::write_f32(this + 0xAC, snapshot[0]);
        platform::write_f32(this + 0xB0, snapshot[1]);
    }

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    // `bl 0x801C0BD0` builds the translation into `+0x7C` first.
    call4_f64x3(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );
    // `lhz r0,0x12(r1)`: the Y rotation takes the second angle.
    let mut yaw = crate::platform::GuestLocal::new( [angles[1]]);
    call2(FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);

    let mut basis = crate::platform::GuestLocal::new( [0u32; 13]);
    call4_f64x3(
        FN_801C0BD0,
        platform::read_f32(crate::platform::rel(DAT_80B75978)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B7597C)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B75980)) as f64,
        basis.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (this + 0x7C) as u32,
        basis.as_mut_ptr() as u32,
        (this + 0x7C) as u32,
    );

    // `lhz r0,0x10(r1)`: the X rotation takes the first angle.
    let mut pitch = crate::platform::GuestLocal::new( [angles[0]]);
    call2(FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);

    let mut inverse = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        -(platform::read_f32(crate::platform::rel(DAT_80B75978)) as f64),
        -(platform::read_f32(crate::platform::rel(DAT_80B7597C)) as f64),
        -(platform::read_f32(crate::platform::rel(DAT_80B75980)) as f64),
        inverse.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (this + 0x7C) as u32,
        inverse.as_mut_ptr() as u32,
        (this + 0x7C) as u32,
    );

    call2(FN_8016A170, (this + 0x548) as u32, (this + 0x7C) as u32);
    call2(FN_8016A150, (this + 0x548) as u32, (this + 0xDC) as u32);
    call2(FN_8016A1A0, (this + 0x548) as u32, 0);
}

/// Copies the variant-selected word from `0x80B30280` into `+0x164`.
///
/// # Original
/// - Ghidra: `FUN_80ac1ae0` at `0x80AC1AE0` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1ae0_FUN_80ac1ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose variant byte lives at `+0x348`.
///
/// # Side effects
/// Writes one word at `+0x164`.
///
/// # Safety
/// `this` must be readable and the variant table must be in range.
///
/// # Confidence
/// high - the table base, index expression and store are literal.
pub unsafe fn fn_80ac1ae0(this: usize) {
    let variant = platform::read_u8(this + 0x348) as usize;
    platform::write_u32(
        this + 0x164,
        platform::read_u32(crate::platform::rel(TBL_80B30280) + variant * 4),
    );
}

/// Spawns the `Wm_en_comattack` effect at the actor's current transform.
///
/// The transform is read from the holder at `+0x548` into a scratch frame,
/// converted by `0x8016F130`, then handed to the effect system. The first call
/// also initialises the three scale words at `0x80B75B94` from
/// `0x80B30288` and latches `0x80B75B90`.
///
/// # Original
/// - Ghidra: `FUN_80ac1b00` at `0x80AC1B00` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1b00_FUN_80ac1b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Spawns effect `Wm_en_comattack`; may write the three scale words and the
/// latch at `0x80B75B90` on the first call.
///
/// # Safety
/// `this` and the holder at `+0x548` must be live.
///
/// # Confidence
/// high - the effect name, the latch logic and every offset are literal.
pub unsafe fn fn_80ac1b00(this: usize) {
    let mut frame = crate::platform::GuestLocal::new( [0u8; 56]);
    let mut transform = crate::platform::GuestLocal::new( [0u8; 16]);
    call3(
        FN_80168180,
        (this + 0x548) as u32,
        0,
        frame.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        frame.as_mut_ptr() as u32,
        transform.as_mut_ptr() as u32,
    );

    if platform::read_u8(crate::platform::rel(DAT_80B75B90)) == 0 {
        let scale = platform::read_u32(crate::platform::rel(DAT_80B30288));
        platform::write_u32(crate::platform::rel(DAT_80B75B94), scale);
        platform::write_u32(crate::platform::rel(DAT_80B75B98), scale);
        platform::write_u32(crate::platform::rel(DAT_80B75B9C), scale);
        platform::write_u8(crate::platform::rel(DAT_80B75B90), 1);
    }

    call5(
        FN_8016C890,
        crate::platform::rel(STR_80B58D08) as u32,
        0,
        transform.as_mut_ptr() as u32,
        0,
        crate::platform::rel(DAT_80B75B94) as u32,
    );
}

/// Spawns the `Wm_mr_hardhit` effect at the actor's current transform.
///
/// Same transform read as [`fn_80ac1b00`]; the effect has no shared scale
/// block, so the last argument is zero.
///
/// # Original
/// - Ghidra: `FUN_80ac1b90` at `0x80AC1B90` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1b90_FUN_80ac1b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Spawns effect `Wm_mr_hardhit`.
///
/// # Safety
/// `this` and the holder at `+0x548` must be live.
///
/// # Confidence
/// high - the effect name and both transform calls are literal.
pub unsafe fn fn_80ac1b90(this: usize) {
    let mut frame = crate::platform::GuestLocal::new( [0u8; 56]);
    let mut transform = crate::platform::GuestLocal::new( [0u8; 16]);
    call3(
        FN_80168180,
        (this + 0x548) as u32,
        0,
        frame.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        frame.as_mut_ptr() as u32,
        transform.as_mut_ptr() as u32,
    );
    call5(
        FN_8016C890,
        crate::platform::rel(STR_80B58D18) as u32,
        0,
        transform.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Fills the seven-word attack record at `+0x414..+0x432` from the template
/// at `0x80B30290`.
///
/// The record's last two bytes are the actor's variant (`+0x348`) and the
/// first byte returned by the holder's vtable slot `+0x6C`. The record is
/// marked active by the byte at `+0x432`.
///
/// # Original
/// - Ghidra: `FUN_80ac1bf0` at `0x80AC1BF0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1bf0_FUN_80ac1bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the record.
/// * `holder` - object whose vtable slot `+0x6C` returns the mode byte.
///
/// # Side effects
/// Writes seven words and three bytes starting at `+0x414`.
///
/// # Safety
/// `this` must be writable and `holder` must expose a readable vtable with a
/// valid slot `+0x6C`.
///
/// # Confidence
/// medium - every constant and store is literal; the meaning of the accessor
/// result is inferred from its position in the record.
pub unsafe fn fn_80ac1bf0(this: usize, holder: usize) {
    let variant = platform::read_u8(this + 0x348);
    let vtable = platform::read_u32(holder + 0x60) as usize;
    let accessor = platform::read_u32(vtable + 0x6C) as usize;
    let source = call1(accessor, holder as u32) as usize;
    let mode = platform::read_u8(source);

    platform::write_u8(this + 0x432, 1);
    platform::write_u32(this + 0x414, platform::read_u32(crate::platform::rel(DAT_80B30290)));
    platform::write_u32(this + 0x418, platform::read_u32(crate::platform::rel(DAT_80B30294)));
    platform::write_u32(this + 0x41C, platform::read_u32(crate::platform::rel(DAT_80B30298)));
    platform::write_u32(this + 0x420, platform::read_u32(crate::platform::rel(DAT_80B3029C)));
    platform::write_u32(this + 0x424, platform::read_u32(crate::platform::rel(DAT_80B302A0)));
    platform::write_u32(this + 0x428, platform::read_u32(crate::platform::rel(DAT_80B302A4)));
    platform::write_u32(this + 0x42C, platform::read_u32(crate::platform::rel(DAT_80B302A8)));
    platform::write_u8(this + 0x430, variant);
    platform::write_u8(this + 0x431, mode);
}

/// Runs the actor's landing/contact callback into an eight-byte scratch slot.
///
/// # Original
/// - Ghidra: `FUN_80ac1cd0` at `0x80AC1CD0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1cd0_FUN_80ac1cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor passed through to `0x80064740`.
///
/// # Side effects
/// Calls `0x80064740(this, &scratch)`.
///
/// # Safety
/// `this` must be acceptable to `0x80064740`.
///
/// # Confidence
/// medium - the call and scratch size are literal; the callee role is
/// inferred from its use in the state machine.
pub unsafe fn fn_80ac1cd0(this: usize) -> u32 {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_80064740, this as u32, scratch.as_mut_ptr() as u32)
}

/// Enters the `mecha_koopa` attack state: binds variant 1 through
/// `FUN_80ac1800` and arms the `0x1FF` countdown at `+0x5F8`.
///
/// # Original
/// - Ghidra: `FUN_80ac1d00` at `0x80AC1D00` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1d00_FUN_80ac1d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor entering the attack.
///
/// # Side effects
/// Calls the (untranslated) variant binder and writes the countdown at
/// `+0x5F8`.
///
/// # Safety
/// `this` must be a live actor; the binder contract is described at
/// [`FN_80AC1800`].
///
/// # Confidence
/// medium - the two constants and the store are literal; the binder body is
/// untranslated, so the float argument ABI is inferred.
pub unsafe fn fn_80ac1d00(this: usize) {
    call5_f64x2(
        crate::platform::rel(FN_80AC1800),
        platform::read_f32(crate::platform::rel(DAT_80B30228)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B30224)) as f64,
        this as u32,
        1,
        1,
    );
    platform::write_u16(this + 0x5F8, 0x1FF);
}

/// Main per-frame step of the `mecha_koopa` actor: updates the controller,
/// checks the ground contact and emits sound event `0x20B` while the vertical
/// speed at `+0xEC` exceeds the threshold.
///
/// # Original
/// - Ghidra: `FUN_80ac1d50` at `0x80AC1D50` (192 bytes)
/// - Extent: `0x80AC1D50..0x80AC1E10` (192 bytes), closing `blr` at `0x80AC1E0C`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1d50_FUN_80ac1d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `mecha_koopa` actor.
///
/// # Side effects
/// Runs `0x800955F0`/`0x800957B0`/`0x80096F60`/`0x80097050` frame helpers,
/// advances the controller at `+0x1EC`, and may emit one sound event.
///
/// # Safety
/// `this`, the controller at `+0x1EC` and the sound manager at `0x80429D5C`
/// must be valid.
///
/// # Confidence
/// medium - every call, offset and the threshold comparison is literal; the
/// frame-helper roles are inferred from their position.
pub unsafe fn fn_80ac1d50(this: usize) {
    call1(FN_800955F0, this as u32);
    let saved = call1(FN_80096F60, this as u32);
    call4_f64x3(
        FN_800957B0,
        platform::read_f32(crate::platform::rel(DAT_80B302B0)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B302B4)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B302B4)) as f64,
        this as u32,
    );

    let contact = call1(FN_80070CB0, (this + 0x1EC) as u32);
    if contact != 0
        && platform::read_f32(crate::platform::rel(DAT_80B3027C)) < platform::read_f32(this + 0xEC)
    {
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
    }
    call2(FN_8006EF40, (this + 0x1EC) as u32, saved);
    call1(FN_80097050, this as u32);
}

/// Decrements the attack countdown at `+0x5F8` and switches to phase 2 when it
/// reaches `0x61`.
///
/// While the new count is below `0x61`, sound event `0x20C` is emitted with
/// the actor id and position.
///
/// # Original
/// - Ghidra: `FUN_80ac1e10` at `0x80AC1E10` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1e10_FUN_80ac1e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose countdown is advanced.
///
/// # Returns
/// The decremented count (`old - 1` as a 32-bit value).
///
/// # Side effects
/// Writes `+0x5F8`, may emit one sound event and may call the variant binder
/// [`FN_80AC1800`] with `(2, 0)`.
///
/// # Safety
/// `this` must be a live actor and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// medium - the arithmetic, the `0x61` boundary and the event id are literal;
/// the binder body is untranslated.
pub unsafe fn fn_80ac1e10(this: usize) -> u32 {
    // observed 0x80AC1E30/0x80AC1E34/0x80AC1EA4: `lhz`, `addi r0,r29,-1`,
    // and the return is the full 32-bit `old - 1`, so keep it as `u32`.
    let old = platform::read_u16(this + 0x5F8) as u32;
    let next = old.wrapping_sub(1);
    platform::write_u16(this + 0x5F8, next as u16);

    let sound = platform::read_u32(DAT_80429D5C);
    if next < 0x61 {
        let actor_id = platform::read_u32(this);
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call5(
            FN_80198660,
            sound,
            0x20C,
            actor_id,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    if old == 0x61 {
        call5_f64x2(
            crate::platform::rel(FN_80AC1800),
            platform::read_f32(crate::platform::rel(DAT_80B30228)) as f64,
            platform::read_f32(crate::platform::rel(DAT_80B30224)) as f64,
            this as u32,
            2,
            0,
        );
    }
    next
}

/// Fills the attack record from the second template and the system constants.
///
/// The actor's current position plus the offset at `+0xD0`/`+0xD4` is copied
/// into a three-word record and handed to `0x800954D0`; sound event `0x17B`
/// follows. The seven-word record at `+0x414` is then assembled from the
/// variant table at `0x8042C1B0`, three system words at `0x8042C2D0..D8`, the
/// four-word template at `0x80B302C8..D4`, and the variant byte.
///
/// # Original
/// - Ghidra: `FUN_80ac1ed0` at `0x80AC1ED0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1ed0_FUN_80ac1ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the record.
///
/// # Side effects
/// Writes the record at `+0x414..+0x432` and emits one sound event.
///
/// # Safety
/// `this` must be writable, the variant byte in range for `0x8042C1B0`, and
/// the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// medium - every table base and store is literal; the record field roles are
/// inferred from the template layout.
pub unsafe fn fn_80ac1ed0(this: usize) {
    let x = platform::read_f32(this + 0xAC) + platform::read_f32(this + 0xD0);
    let y = platform::read_f32(this + 0xB0) + platform::read_f32(this + 0xD4);
    let mut record = crate::platform::GuestLocal::new( [x.to_bits(), y.to_bits(), platform::read_u32(crate::platform::rel(DAT_80B302D8))]);
    call2(FN_800954D0, this as u32, record.as_mut_ptr() as u32);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x17B,
        position.as_mut_ptr() as u32,
        0,
    );

    let variant = platform::read_u8(this + 0x348) as usize;
    platform::write_u8(this + 0x432, 1);
    platform::write_u32(
        this + 0x414,
        platform::read_u32(TBL_8042C1B0 + variant * 4),
    );
    platform::write_u32(this + 0x418, platform::read_u32(DAT_8042C2D4));
    platform::write_u32(this + 0x41C, platform::read_u32(DAT_8042C2D8));
    platform::write_u32(this + 0x420, platform::read_u32(DAT_8042C2D0));
    platform::write_u32(this + 0x424, platform::read_u32(crate::platform::rel(DAT_80B302C8)));
    platform::write_u32(this + 0x428, platform::read_u32(crate::platform::rel(DAT_80B302CC)));
    platform::write_u32(this + 0x42C, platform::read_u32(crate::platform::rel(DAT_80B302D0)));
    platform::write_u8(this + 0x430, variant as u8);
    platform::write_u8(
        this + 0x431,
        (platform::read_u32(crate::platform::rel(DAT_80B302D4)) >> 16) as u8,
    );
}

/// Reports the actor as a contact to every player that owns it and refreshes
/// its animation holders when the animation generation changed.
///
/// The loop walks the four player slots through `0x8005F900`. When a slot's
/// linked object (`+0x2A78`, resolved by `0x80162D00`) is this actor,
/// `0x8012E510` is told about the pair. Afterwards the generation word from
/// `0x8016A5D0` is compared with `+0x53C`; a mismatch releases the `+0x588`,
/// `+0x548` and `+0x5C0` holders through their `+0x10` slot. The export never
/// stores the new generation back, so `+0x53C` is left untouched.
///
/// # Original
/// - Ghidra: `FUN_80ac2220` at `0x80AC2220` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2220_FUN_80ac2220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor whose contact is reported.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May call `0x8012E510` once per owning player and releases up to three
/// holders.
///
/// # Safety
/// `this` must be a live actor; the player table behind `0x8005F900`, the
/// `+0x588`/`+0x548`/`+0x5C0` holders and their vtables must be valid.
///
/// # Confidence
/// medium - the four-slot loop, the owner comparison and all three release
/// slots are literal; the player/contact roles of `0x8012E510` and `0x80162D00`
/// are inferred from their call shape.
pub unsafe fn fn_80ac2220(this: usize) -> u32 {
    let mut index = 0usize;
    while index < 4 {
        let player = call1(FN_8005F900, index as u32) as usize;
        if player != 0 {
            let owner = call1(FN_80162D00, platform::read_u32(player + 0x2A78)) as usize;
            if owner == this {
                call2(EN84_FN_8012E510, player as u32, this as u32);
            }
        }
        index += 1;
    }

    let generation = call0_ret_u32(EN84_FN_8016A5D0);
    if platform::read_u32(this + 0x53C) != generation {
        release_via_slot(this + 0x588, 0x10);
        release_via_slot(this + 0x548, 0x10);
        release_via_slot(this + 0x5C0, 0x10);
    }
    1
}

/// Copies the controlling player's slot byte into `+0x38D`, clears the three
/// `+0x5EC..+0x5F4` floats and re-enters the `0x80B75A5C` state.
///
/// The player object is reached through the `other` actor's vtable slot
/// `+0x6C`, whose result points at a byte the export reads directly; that byte
/// is the same player/colour index stored at `+0x38D` by [`fn_80ac4c40`].
///
/// # Original
/// - Ghidra: `FUN_80ac2370` at `0x80AC2370` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2370_FUN_80ac2370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `mecha_koopa` actor being initialised.
/// * `other` - object whose `+0x60` vtable slot `+0x6C` yields the slot byte.
///
/// # Side effects
/// Writes `+0x38D`, `+0x5EC`, `+0x5F0`, `+0x5F4` and switches the actor to the
/// `0x80B75A5C` region through the class vtable slot `+0xD4`.
///
/// # Safety
/// `this` must be writable and `other` must expose a readable vtable whose
/// slot `+0x6C` returns a readable pointer.
///
/// # Confidence
/// medium - every store and both vtable slots are literal; the identity of the
/// `+0x6C` accessor result is inferred from its single-byte read.
pub unsafe fn fn_80ac2370(this: usize, other: usize) {
    let vtable = platform::read_u32(other + 0x60) as usize;
    let accessor = platform::read_u32(vtable + 0x6C) as usize;
    let source = call1(accessor, other as u32) as usize;
    let slot = platform::read_u8(source);

    let zero = platform::read_u32(crate::platform::rel(DAT_80B3027C));
    platform::write_u8(this + 0x38D, slot);
    platform::write_u32(this + 0x5EC, zero);
    platform::write_u32(this + 0x5F0, zero);
    platform::write_u32(this + 0x5F4, zero);

    switch_state(this, crate::platform::rel(DAT_80B75A5C));
}

/// Builds the pair-contact record at `+0x414..+0x432` from the frame owner and
/// the partner object at `+0x4`.
///
/// This is the pair-driven twin of [`fn_80ac1ed0`]: the same seven-word record
/// and the same tables (`0x8042C1B0`, `0x8042C2D0..D8`) are used, but the
/// variant byte comes from the `0x80064A30` side test over the two actors'
/// `X + 0xD0` terms, and `+0x428` holds either the `0x8009F710` slot word or
/// `-1`. The target index from `0x80026C00` selects between the slot branch
/// (fewer than four targets remain) and an `0x17B` sound event with the
/// partner's position. The trailing `_local_24` quadword the export builds is
/// never read; it is recorded as `// dead:` in the body.
///
/// # Original
/// - Ghidra: `FUN_80ac2a50` at `0x80AC2A50` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac2a50_FUN_80ac2a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`), whose
///   pretended 64-bit return was split into owner/token, and the `_restgpr_25`
///   epilogue call (`0x802DCDB8`). `r3`, `r4` and `r5` are the incoming owner,
///   token and record owner (`mr r28,r3`, `mr r26,r4`, `lwz r25,4(r5)`); the
///   `li r3,1` before the epilogue is the return.
///
/// # Arguments
/// * `owner` - the frame owner (`r3`).
/// * `token` - the frame token (`r4`).
/// * `this` - actor that owns the record at `+0x414` (`r5`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x80026CA0` once, may advance `other + 0x134` and call
/// `0x80065B80`/`0x8009F710`, or emit sound event `0x17B`; writes the whole
/// `+0x414..+0x432` record.
///
/// # Safety
/// `this` must be writable, the frame owner and `*(this + 4)` must be live
/// actors, and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// medium - every store, table base and call is literal; the record field roles
/// are taken from [`fn_80ac1ed0`] and the `0x80026C00`/`0x80065B80` semantics
/// are inferred from the branch they guard.
pub unsafe fn fn_80ac2a50(owner: usize, token: u32, this: usize) -> u32 {
    let partner = platform::read_u32(this + 4) as usize;

    let side = call2_f64_f64(
        FN_80064A30,
        (read_f32(owner + 0xAC) + read_f32(owner + 0xD0)) as f64,
        (read_f32(partner + 0xAC) + read_f32(partner + 0xD0)) as f64,
    ) as u8;

    let target = call2(EN84_FN_80026C00, owner as u32, partner as u32);
    call3(EN84_FN_80026CA0, owner as u32, token, partner as u32);

    let mut slot = 0xFFFF_FFFFu32;
    if target < 4 {
        call3(
            EN84_FN_80065B80,
            partner as u32,
            platform::read_u32(partner + 0x134),
            (platform::read_u32(owner + 0x510) == 2) as u32,
        );
        let next = platform::read_u32(partner + 0x134).wrapping_add(1);
        platform::write_u32(partner + 0x134, next);
        if next as i32 >= 8 {
            platform::write_u32(partner + 0x134, 8);
        }
        slot = call2(
            EN84_FN_8009F710,
            (owner + 0x510) as u32,
            platform::read_u32(partner + 0x134),
        );
    } else {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (owner + 0xAC) as u32,
        );
        call4(
            FN_80197F00,
            platform::read_u32(DAT_80429D5C),
            0x17B,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    platform::write_u8(owner + 0x432, 1);
    platform::write_u32(owner + 0x414,
        platform::read_u32(TBL_8042C1B0 + side as usize * 4),
    );
    platform::write_u32(owner + 0x418, platform::read_u32(DAT_8042C2D4));
    platform::write_u32(owner + 0x41C, platform::read_u32(DAT_8042C2D8));
    platform::write_u32(owner + 0x420, platform::read_u32(DAT_8042C2D0));
    platform::write_u32(owner + 0x424, platform::read_u32(crate::platform::rel(EN84_DAT_80B30308)));
    platform::write_u32(owner + 0x428, slot);
    platform::write_u32(owner + 0x42C, platform::read_u32(crate::platform::rel(EN84_DAT_80B30310)));
    platform::write_u8(owner + 0x430, side);
    platform::write_u8(owner + 0x431, target as u8);
    // dead: the export also packs `DAT_80B30314` and the two bytes above into a
    // quadword local that nothing reads.
    1
}

// --- 135b.2 `0x80AC1800` `daEnMechaKoopa_c` clip binder ----------------------

/// Binds one `daEnMechaKoopa_c` clip variant into the four holder layers.
///
/// `variant` indexes the four names `walk`, `damage`, `sign` and `recover`
/// through the table at `0x80B30210`; it is also stored at `+0x5FC`. The chr
/// chain binds into `+0x588` over the shared holder `+0x548`, then the tex-pat
/// chain binds the same name into `+0x5C0` over the same `+0x548`. The two
/// blend rates are `rate` (chr) and `0.0` (tex-pat); the two frame setters
/// receive `frame`.
///
/// # Original
/// - Ghidra: `FUN_80ac1800` at `0x80AC1800` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac1800_FUN_80ac1800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` the animation bank, `+0x548` the shared
///   holder, `+0x588` the chr element, `+0x5C0` the tex-pat element.
/// - `variant`: `0..3`, the entry of the name table.
/// - `loop_flag`: forwarded as the fifth/sixth argument of both binders.
/// - `rate`: chr blend rate.
/// - `frame`: frame written into both holders.
///
/// # Side effects
/// Rebinds both holder chains, sets `+0x5FC` and writes two animation frames.
///
/// # Safety
/// The four holders and the animation bank must be constructed.
///
/// # Confidence
/// high - eight direct calls, the four-entry table and both float constants
/// are literal; the only judgement call is naming `variant`, which the table
/// supplies.
pub unsafe fn fn_80ac1800(
    this: usize,
    variant: u32,
    loop_flag: u32,
    rate: f32,
    frame: f32,
) {
    // observed: `rlwinm r0,r4,2,0,29` then `lwzx` over `0x80B30210`.
    let name = platform::read_u32(crate::platform::rel(TBL_80B30210) + variant as usize * 4);
    platform::write_u8(this + 0x5FC, variant as u8);

    let mut chr = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (this + 0x544) as u32, name)]);
    call4(
        FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        chr.as_mut_ptr() as u32,
        loop_flag,
    );
    call3_f64(
        FN_80169F80,
        rate as f64,
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    w142_set_anim_rate((this + 0x588) as u32, frame);

    let mut pat = crate::platform::GuestLocal::new( [call2(FN_8023A200, (this + 0x544) as u32, name)]);
    call5(
        FN_80166BD0,
        (this + 0x5C0) as u32,
        (this + 0x548) as u32,
        pat.as_mut_ptr() as u32,
        0,
        loop_flag,
    );
    let zero = read_f32(crate::platform::rel(DAT_80B3027C));
    call3_f64(
        FN_80169F80,
        zero as f64,
        (this + 0x548) as u32,
        (this + 0x5C0) as u32,
    );
    call3_f64(FN_80166EF0, zero as f64, (this + 0x5C0) as u32, 0);
    call3_f64(FN_80166F10, frame as f64, (this + 0x5C0) as u32, 0);
}
