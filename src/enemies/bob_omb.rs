//! `daEnBomhei_c`: 34 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `stop` clip and the `Carry` release constants.
///
/// Three consecutive state queries (`AfterIce`, both `CannonHop` records) must
/// all answer non-zero before the `stop` clip is attached and blended at `2.0`
/// with a `1.0` clip weight. Afterwards the `0x80000` flag of `+0x4FC` is
/// cleared, `+0xE8` takes the per-side `Ã‚±0.5` word, `+0x38D` and `+0x284`
/// become `0xFF`, and `+0xB4` becomes `1500.0 + 16 * ((spawn >> 24) & 0xF)`.
///
/// # Original
/// - Ghidra: `FUN_80a285d0` at `0x80A285D0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a285d0_FUN_80a285d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May rebind the `+0x588` clip and writes `+0x4FC`, `+0xE8`, `+0x38D`,
/// `+0x284` and `+0xB4`.
///
/// # Safety
/// The animator, the model and the state objects must be live.
///
/// # Confidence
/// medium - the query chain, the clip name and the arm are literal; the
/// `+0x604` spawn block is named from its use.
pub unsafe fn fn_80a285d0(this: usize) {
    let animator_vtable = platform::read_u32(this + 0x394) as usize;

    let states = call1(
        platform::read_u32(animator_vtable + 0x2C) as usize,
        (this + 0x394) as u32,
    ) as usize;
    let state_vtable = platform::read_u32(states) as usize;
    if call2(
        platform::read_u32(state_vtable + 0x18) as usize,
        states as u32,
        crate::platform::rel(W105_STATE_AFTER_ICE),
    ) != 0
    {
        let states = call1(
            platform::read_u32(animator_vtable + 0x2C) as usize,
            (this + 0x394) as u32,
        ) as usize;
        let state_vtable = platform::read_u32(states) as usize;
        if call2(
            platform::read_u32(state_vtable + 0x18) as usize,
            states as u32,
            crate::platform::rel(W105_STATE_CANNON_HOP_A),
        ) != 0
        {
            let states = call1(
                platform::read_u32(animator_vtable + 0x2C) as usize,
                (this + 0x394) as u32,
            ) as usize;
            let state_vtable = platform::read_u32(states) as usize;
            if call2(
                platform::read_u32(state_vtable + 0x18) as usize,
                states as u32,
                crate::platform::rel(W105_STATE_CANNON_HOP_B),
            ) != 0
            {
                let clip = call2(
                    W105_FN_8023A0B0,
                    (this + 0x544) as u32,
                    crate::platform::rel(W105_STR_WALK) as u32,
                );
                let list = crate::platform::GuestLocal::new( [clip]);
                call4(
                    W105_FN_801651F0,
                    (this + 0x588) as u32,
                    (this + 0x548) as u32,
                    list.as_ptr() as u32,
                    0,
                );
                call3_f64(
                    W105_FN_80169F80,
                    2.0,
                    (this + 0x548) as u32,
                    (this + 0x588) as u32,
                );
                call2_f64(W105_FN_801680E0, 1.0, (this + 0x588) as u32);
            }
        }
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    platform::write_u32(this + 0x4FC, platform::read_u32(this + 0x4FC) & 0xFFFE_FFFF);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W105_TBL_80B2BA38) + side * 4));
    crate::game::layouts::DActor::at(this as usize).set_owner_player((0xFF as u8) as i8);
    let spawn = platform::read_u32(this + 4);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(W105_FLOAT_80B2BA40)) + 16.0 * ((spawn >> 24) & 0xF) as f32);
    platform::write_u8(this + 0x284, 0xFF);
}

/// `Turn` frame step: release the matrix holder, run the four motion passes and
/// switch to `Turn` when the actor's side button is pressed.
///
/// # Original
/// - Ghidra: `FUN_80a28760` at `0x80A28760` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a28760_FUN_80a28760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the `+0x548` holder's `+0x1C` slot, writes `+0xEC` on a ground hit
/// and may switch state.
///
/// # Safety
/// The holder, the ground probe and the class vtable must be live.
///
/// # Confidence
/// high - the six frame helpers, the `0x15 << side` mask and the `Turn` record
/// are literal.
pub unsafe fn fn_80a28760(this: usize) {
    release_via_slot(this + 0x548, 0x1C);
    call1(W105_FN_8006CDE0, this as u32);
    call1(W105_FN_800955F0, this as u32);
    call1(W105_FN_80096F60, this as u32);

    if call1(W105_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
    }
    call2(
        W105_FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(W105_FN_80097050, this as u32);
    call3_f64(
        W105_FN_80097170,
        1.0,
        this as u32,
        (this + 0xAC) as u32,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_TURN),
        );
    }
}

/// `Turn` completion step: ramp the yaw back to the per-side bound and return
/// to `Walk`.
///
/// The yaw at `+0x102` is stepped by `Ã‚±0x400` (table `0x80B2B934`). Once the
/// wrapped yaw reaches the per-side bound at `0x8042C1A4` the bound is stored
/// and the state becomes `Walk`. A ground hit inside `0x80070CB0` first
/// rewinds the `+0x588` clip and clears the vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80a28860` at `0x80A28860` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a28860_FUN_80a28860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102` and `+0xEC`, may rewind the `+0x588` clip and switches to
/// `Walk`.
///
/// # Safety
/// The holder, the probe and the class vtable must be live.
///
/// # Confidence
/// high - the angle step, the clamp and the state word are literal.
pub unsafe fn fn_80a28860(this: usize) {
    release_via_slot(this + 0x548, 0x1C);
    call1(W105_FN_8006CDE0, this as u32);
    call1(W105_FN_800955F0, this as u32);
    call1(W105_FN_80096F60, this as u32);

    if call1(W105_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        call2_f64(W105_FN_801680E0, 1.0, (this + 0x588) as u32);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
    }
    call2(
        W105_FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(W105_FN_80097050, this as u32);
    call3_f64(
        W105_FN_80097170,
        1.0,
        this as u32,
        (this + 0xAC) as u32,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let bound = platform::read_u16(DAT_8042C1A4 + side * 2) as i16 as i32;
    let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16)
        .wrapping_add(platform::read_u16(crate::platform::rel(W105_TBL_80B2B934) + side * 2)) as i16 as i32;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw as u16) as i16);

    if call1(W105_FN_802DE514, bound as u32) <= call1(W105_FN_802DE514, yaw as u32) {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((bound as u16) as i16);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_WALK),
        );
    }
}

/// Binds the `stop` clip and installs the per-side yaw, without touching the
/// effect offsets.
///
/// # Original
/// - Ghidra: `FUN_80a28980` at `0x80A28980` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a28980_FUN_80a28980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the `+0x588` clip, clears the `0x10000` flag of `+0x4FC` and writes
/// `+0x102`.
///
/// # Safety
/// The `+0x544` model, the `+0x548` matrix and the `+0x588` holder must be
/// live.
///
/// # Confidence
/// high - the binder sequence, the mask and the angle copy are literal.
pub unsafe fn fn_80a28980(this: usize) {
    let clip = call2(
        W105_FN_8023A0B0,
        (this + 0x544) as u32,
        crate::platform::rel(W105_STR_STOP) as u32,
    );
    let list = crate::platform::GuestLocal::new( [clip]);
    call4(
        W105_FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        list.as_ptr() as u32,
        0,
    );
    call3_f64(
        W105_FN_80169F80,
        2.0,
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    call2_f64(W105_FN_801680E0, 1.0, (this + 0x588) as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    platform::write_u32(this + 0x4FC, platform::read_u32(this + 0x4FC) & 0xFFFE_FFFF);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + side * 2)) as i16);
}

/// `Explode` approach step: motion passes, button-driven speed damping, the
/// `Wm_en_bombignition` effect and the countdown that fires the explosion.
///
/// # Original
/// - Ghidra: `FUN_80a28a30` at `0x80A28A30` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a28a30_FUN_80a28a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`/`+0xE8`, raises the ignition effect, decrements `+0x5EC` and
/// may switch to `Explode`.
///
/// # Safety
/// The holder, the probe, the effect owner and the class vtable must be live.
///
/// # Confidence
/// high - every mask, factor and store is literal.
pub unsafe fn fn_80a28a30(this: usize) {
    release_via_slot(this + 0x548, 0x1C);
    call1(W105_FN_8006CDE0, this as u32);
    call1(W105_FN_800955F0, this as u32);
    call1(W105_FN_80096F60, this as u32);

    if call1(W105_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        call4_f64_f64_f64(W105_FN_800957B0, 0.1875, 0.5, 0.5, this as u32);
    }
    call2(W105_FN_8006EF40, (this + 0x1EC) as u32, 0);
    call1(W105_FN_80097050, this as u32);

    let buttons = crate::game::layouts::DActor::at(this as usize).bc().unk_88();
    if (buttons & 0x3C00_0000) != 0 && 0.0 < crate::game::layouts::DBaseActor::at(this as usize).speed().y() {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-read_f32(crate::platform::rel(W105_FLOAT_80B2BA54)) * crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }
    if (buttons & 0x3F) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
    }

    let effect = platform::read_u32(this + 0x638) as usize;
    call6(
        platform::read_u32(effect + 0xA0) as usize,
        (this + 0x638) as u32,
        crate::platform::rel(W105_STR_BOMBIGNITION) as u32,
        0,
        (this + 0x62C) as u32,
        0,
        0,
    );

    let left = platform::read_i32(this + 0x5EC) - 1;
    platform::write_i32(this + 0x5EC, left);
    if left < 1 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_EXPLODE),
        );
    }
}

/// `Carry` entry: binds the `carry` clip, copies the carrier slot and arms the
/// carry speed block.
///
/// The carrier index `+0x38D` comes from the word at `+0x624`, `+0x391` is set
/// from player 0's `+0x1035` byte, and the `0x8042BB18` byte table supplies the
/// blend byte written to `+0x1E7` and `+0x2D1`. The position block
/// `+0x164..+0x170` is saved into `+0x610..+0x61C`, the flags at `+0x178` gain
/// `0x90`, the clip index at `+0x175` becomes `9` and the `0x800D98F0` reset
/// clears the `+0x2DC` pair.
///
/// # Original
/// - Ghidra: `FUN_80a28b60` at `0x80A28B60` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a28b60_FUN_80a28b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the `+0x588` clip and writes `+0x38D`, `+0x391`, `+0x1E7`,
/// `+0x2D1`, `+0x610..+0x61C`, `+0x178`, `+0x175`, `+0x2DC` and `+0x120`.
///
/// # Safety
/// The model holders, player 0 and the `0x8042BB18` table must be valid.
///
/// # Confidence
/// medium - the binder and every store are literal; the export prints
/// `0x8005F900` without an index, so slot 0 is used, matching the call sites
/// that pass an explicit index.
pub unsafe fn fn_80a28b60(this: usize) {
    let clip = call2(
        W105_FN_8023A0B0,
        (this + 0x544) as u32,
        crate::platform::rel(W105_STR_CARRY) as u32,
    );
    let list = crate::platform::GuestLocal::new( [clip]);
    call4(
        W105_FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        list.as_ptr() as u32,
        0,
    );
    call3_f64(
        W105_FN_80169F80,
        2.0,
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    call2_f64(W105_FN_801680E0, 1.0, (this + 0x588) as u32);

    crate::game::layouts::DActor::at(this as usize).set_owner_player((platform::read_u32(this + 0x624) as u8) as i8);

    let player = call1(W105_FN_8005F900, 0) as usize;
    platform::write_u8(
        this + 0x391,
        (platform::read_u8(player + 0x1035) != 1) as u8,
    );

    let flag = platform::read_u8(W105_TBL_8042BB18 + platform::read_u8(this + 0x391) as usize);
    platform::write_u32(this + 0x610, crate::game::layouts::DActor::at(this as usize).cc().unk_1c().to_bits());
    platform::write_u32(this + 0x614, crate::game::layouts::DActor::at(this as usize).cc().unk_20().to_bits());
    platform::write_u32(this + 0x618, crate::game::layouts::DActor::at(this as usize).cc().unk_24().to_bits());
    platform::write_u32(this + 0x61C, crate::game::layouts::DActor::at(this as usize).cc().unk_28().to_bits());
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(flag);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(flag);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 0x90);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    call2(W105_FN_800D98F0, (this + 0x2DC) as u32, 0);
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(crate::game::layouts::DBaseActor::at(this as usize).flags_120() & 0xFFFF_FFFD);
}

/// `Carry` frame step: rebind `stop`, reset the slot counter and seed the carry
/// speed and yaw.
///
/// # Original
/// - Ghidra: `FUN_80a28f20` at `0x80A28F20` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a28f20_FUN_80a28f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the `+0x588` clip and writes `+0x11C`, `+0xE8`, `+0xF4`, `+0x102`,
/// the per-side `+0x504` word, `+0x175`.
///
/// # Safety
/// The holders and the angle table must be valid.
///
/// # Confidence
/// high - the word at `+0x11C` is the `0.0625` grid constant and every other
/// store is literal.
pub unsafe fn fn_80a28f20(this: usize) {
    let clip = call2(
        W105_FN_8023A0B0,
        (this + 0x544) as u32,
        crate::platform::rel(W105_STR_STOP) as u32,
    );
    let list = crate::platform::GuestLocal::new( [clip]);
    call4(
        W105_FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        list.as_ptr() as u32,
        0,
    );
    call3_f64(
        W105_FN_80169F80,
        2.0,
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    call2_f64(W105_FN_801680E0, 1.0, (this + 0x588) as u32);

    call1(W105_FN_80065CB0, this as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(W105_WORD_80B2BA30));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W105_TBL_80B2BA58) + side * 4));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(0.0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + side * 2)) as i16);
    let carry_slot = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i64;
    platform::write_u16((this as i64 + 0x504 + carry_slot * 2) as usize, 10);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    platform::in_frame(crate::platform::rel(0x80A2_8170u32), || fn_80a28170(this));
}

/// `Carry` release: zero the two speed words and clear the clip index.
///
/// # Original
/// - Ghidra: `FUN_80a29010` at `0x80A29010` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29010_FUN_80a29010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the `+0x134` slot counter, writes `+0x11C`/`+0xF4`/`+0x175` and
/// calls the damage-record normaliser at `0x80A281C0`.
///
/// # Safety
/// `this` must be live; the callee's own export is truncated (see below).
///
/// # Confidence
/// medium - the four stores are literal, but `0x80A281C0`'s export is a
/// `halt_baddata` stub, so its effect on the actor is unknown and the call is
/// kept by address.
pub unsafe fn fn_80a29010(this: usize) {
    call1(W105_FN_80065CB0, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(0.0);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(0.0);
    call1(crate::platform::rel(W105_FN_80A281C0), this as u32);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(0);
}

/// `Explode` frame step: the fullest of the actor's steps.
///
/// After the motion passes, a ground hit pushes the actor with
/// `0x800957B0(0.1875, 1.0, 0.5)` and, when the horizontal speed exceeds
/// `0.2`, spawns `Wm_en_landsmoke_s` at the actor's position and `z = 5500`.
/// The side button flips `+0x348`, reloads the yaw and halves the negated
/// x speed; the ignition effect is raised and `+0x5EC` counts down. At zero the
/// state becomes `Explode`, and a stopped actor falls back to `Sleep`.
///
/// # Original
/// - Ghidra: `FUN_80a29060` at `0x80A29060` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29060_FUN_80a29060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn the landing smoke, writes the speed block and `+0x348`/`+0x102`,
/// raises the ignition effect, decrements `+0x5EC` and may switch state.
///
/// # Safety
/// The holders, the probe, the effect owner and the sound/effect systems must be
/// live.
///
/// # Confidence
/// high - every helper, factor, mask and state word is literal.
pub unsafe fn fn_80a29060(this: usize) {
    release_via_slot(this + 0x548, 0x1C);
    call1(W105_FN_8006CD90, this as u32);
    call1(W105_FN_8006CDE0, this as u32);
    call1(W105_FN_800955F0, this as u32);
    let ground_word = call1(W105_FN_80096F60, this as u32);

    if call1(W105_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        call4_f64_f64_f64(W105_FN_800957B0, 0.1875, 1.0, 0.5, this as u32);
        if 0.2 < crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs() {
            let position = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
                read_f32(crate::platform::rel(W105_FLOAT_80B2B978)),
            ]);
            call5(
                W105_FN_8016C890,
                crate::platform::rel(W105_STR_LANDSMOKE) as u32,
                0,
                position.as_ptr() as u32,
                0,
                0,
            );
        }
    }

    call2(W105_FN_8006EF40, (this + 0x1EC) as u32, ground_word);
    call1(W105_FN_80097050, this as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 {
        let flipped = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + flipped as usize * 2)) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.5 * -crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }

    let effect = platform::read_u32(this + 0x638) as usize;
    call6(
        platform::read_u32(effect + 0xA0) as usize,
        (this + 0x638) as u32,
        crate::platform::rel(W105_STR_BOMBIGNITION) as u32,
        0,
        (this + 0x62C) as u32,
        0,
        0,
    );

    call3_f64(
        W105_FN_80097170,
        1.0,
        this as u32,
        (this + 0xAC) as u32,
    );

    let left = platform::read_i32(this + 0x5EC) - 1;
    platform::write_i32(this + 0x5EC, left);
    if left < 1 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_EXPLODE),
        );
    } else if crate::game::layouts::DBaseActor::at(this as usize).speed().x() == 0.0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_SLEEP),
        );
    }
}

/// `CannonHop` entry: seed the upward speed and the per-side forward speed.
///
/// # Original
/// - Ghidra: `FUN_80a29240` at `0x80A29240` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29240_FUN_80a29240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed block, `+0x102`, `+0x114`, `+0x175` and the `+0x134` slot
/// counter.
///
/// # Safety
/// The angle table must be valid.
///
/// # Confidence
/// high - the three speed words and the angle copy are literal.
pub unsafe fn fn_80a29240(this: usize) {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W105_TBL_80B2BA68) + side * 4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(2.0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(0.0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + side * 2)) as i16);
    call1(W105_FN_80065CB0, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-0.1875);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
}

/// `CannonHop` release: clear the clip index.
///
/// # Original
/// - Ghidra: `FUN_80a292d0` at `0x80A292D0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a292d0_FUN_80a292d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the `+0x134` slot counter and writes `+0x175`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn fn_80a292d0(this: usize) {
    call1(W105_FN_80065CB0, this as u32);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(0);
}

/// `CannonHop` air step: motion passes, side turn and the `+0x360` phase gate.
///
/// Unlike [`fn_80a29060`] this step has no `0x8006CD90` pass, uses the ground
/// result word itself as the landing-smoke gate and mirrors the x speed without
/// the `0.5` factor.
///
/// # Original
/// - Ghidra: `FUN_80a29310` at `0x80A29310` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29310_FUN_80a29310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn the landing smoke, writes the speed block and `+0x348`/`+0x102`,
/// raises the ignition effect, decrements `+0x5EC` and may switch state.
///
/// # Safety
/// The holders, the probe, the effect owner and the effect system must be live.
///
/// # Confidence
/// high - every helper, factor, mask and state word is literal.
pub unsafe fn fn_80a29310(this: usize) {
    call1(W105_FN_8006CDE0, this as u32);
    call1(W105_FN_800955F0, this as u32);
    let ground_word = call1(W105_FN_80096F60, this as u32);

    if call1(W105_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        call4_f64_f64_f64(W105_FN_800957B0, 0.1875, 0.5, 0.5, this as u32);
    }
    call2(W105_FN_8006EF40, (this + 0x1EC) as u32, ground_word);
    call1(W105_FN_80097050, this as u32);

    if ground_word != 0 && 0.2 < crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs() {
        let position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            read_f32(crate::platform::rel(W105_FLOAT_80B2B978)),
        ]);
        call5(
            W105_FN_8016C890,
            crate::platform::rel(W105_STR_LANDSMOKE) as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 {
        let flipped = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + flipped as usize * 2)) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }

    let effect = platform::read_u32(this + 0x638) as usize;
    call6(
        platform::read_u32(effect + 0xA0) as usize,
        (this + 0x638) as u32,
        crate::platform::rel(W105_STR_BOMBIGNITION) as u32,
        0,
        (this + 0x62C) as u32,
        0,
        0,
    );

    call3_f64(
        W105_FN_80097170,
        1.0,
        this as u32,
        (this + 0xAC) as u32,
    );

    let left = platform::read_i32(this + 0x5EC) - 1;
    platform::write_i32(this + 0x5EC, left);
    if left < 1 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_EXPLODE),
        );
    } else if crate::game::layouts::DBaseActor::at(this as usize).speed().x() == 0.0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_SLEEP),
        );
    }
}

/// `Wakidashi` entry: seed the speed block and set the `+0x360` phase to 1.
///
/// # Original
/// - Ghidra: `FUN_80a29500` at `0x80A29500` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29500_FUN_80a29500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed block, `+0x102`, `+0x114`, `+0x175`, the `+0x134` slot
/// counter and `+0x360`.
///
/// # Safety
/// The angle table must be valid.
///
/// # Confidence
/// high - the table index, the three speed words and the phase store are
/// literal.
pub unsafe fn fn_80a29500(this: usize) {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W105_TBL_80B2BA78) + side * 4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(2.0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(0.0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + side * 2)) as i16);
    call1(W105_FN_80065CB0, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-0.1875);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// `Wakidashi` release: clear the clip index.
///
/// # Original
/// - Ghidra: `FUN_80a29590` at `0x80A29590` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29590_FUN_80a29590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the `+0x134` slot counter and writes `+0x175`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn fn_80a29590(this: usize) {
    call1(W105_FN_80065CB0, this as u32);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(0);
}

/// `Wakidashi` frame step: three-stage phase machine on `+0x360`.
///
/// Phase 1 waits for the first ground contact and then writes `1.0` to the
/// vertical speed and moves to phase 2; phase 2 waits for the next ground
/// contact and switches to `Explode`.
///
/// # Original
/// - Ghidra: `FUN_80a295d0` at `0x80A295D0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a295d0_FUN_80a295d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed block, `+0x348`/`+0x102`, `+0xEC`, `+0x360` and may switch
/// to `Explode`.
///
/// # Safety
/// The probe and the class vtable must be live.
///
/// # Confidence
/// high - the three phases, the `1.0` seed and the `Explode` word are literal.
pub unsafe fn fn_80a295d0(this: usize) {
    call1(W105_FN_8006CDE0, this as u32);
    call1(W105_FN_800955F0, this as u32);
    let ground = call1(W105_FN_80096F60, this as u32);
    call2(W105_FN_8006EF40, (this + 0x1EC) as u32, ground);
    call1(W105_FN_80097050, this as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << side)) != 0 {
        let flipped = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + flipped as usize * 2)) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }

    call3_f64(
        W105_FN_80097170,
        1.0,
        this as u32,
        (this + 0xAC) as u32,
    );

    let phase = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    if phase == 1 {
        if ground != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(1.0);
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if phase == 2 && ground != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W105_STATE_EXPLODE),
        );
    }
}

/// `bubble` frame step that seeds the walk clip, the side byte and the speed
/// block of the `0x858`-byte `daEnBomhei_c` actor.
///
/// The spawn word `+0x04` selects everything: bit 1 chooses between the
/// `0x80096240` side query and `(~bit0)`, bits 0..1 index the two speed tables,
/// and the side byte indexes the halfword yaw clamp at `0x8042C1A4`.
///
/// # Original
/// - Ghidra: `FUN_80a296e0` at `0x80A296E0` (284 bytes)
/// - Extent: `0x80A296E0..0x80A297FC` (284 bytes), closing `blr` at `0x80A297F8`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a296e0_FUN_80a296e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `walk` to `+0x548`/`+0x588`, writes `+0x348`, `+0x102`,
/// `+0xE8..+0xF0`, `+0x4FC`, `+0x5F4`, `+0x178` and `+0x17C`.
///
/// # Safety
/// The model at `+0x544` and the two holders must be live.
///
/// # Confidence
/// high - every offset, table read and store is literal in the export.
pub unsafe fn fn_80a296e0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(W123_FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(W123_STR_WALK) as u32)]);
    call4(
        W123_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B9A4)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    call2_f64(
        W123_FN_801680E0,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B9A4)) as f64,
        (actor + 0x588) as u32,
    );

    let flags = platform::read_u32(actor + 4);
    if flags & 2 == 0 {
        crate::game::layouts::DActor::at(actor as usize).set_facing(call2(W123_FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(((flags & 1) ^ 1) as u8);
    }

    let index = ((flags & 3) * 4) as usize;
    let x_speed = platform::read_u32(crate::platform::rel(W123_TBL_80B2BA80) + index);
    let y_speed = platform::read_u32(crate::platform::rel(W123_TBL_80B2BA90) + index);
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(W123_TBL_8042C1A4 + side * 2)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(x_speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(y_speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2B93C))));
    platform::write_u32(actor + 0x4FC, platform::read_u32(actor + 0x4FC) | 0x1_0000);
    platform::write_u32(actor + 0x5F4, 0x20);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() & !8);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(crate::game::layouts::DActor::at(actor as usize).cc().unk_34() & !2);
}

/// `daEnBomhei_c` step that runs one holder tick and leaves `Walk` after the
/// `+0x5F4` countdown reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a29830` at `0x80A29830` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29830_FUN_80a29830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks `+0x548`, decrements `+0x5F4` and may switch to the `Walk` record.
///
/// # Safety
/// The `+0x548` holder, its vtable and the class vtable must be valid.
///
/// # Confidence
/// high - the slot, the countdown and the state word are literal.
pub unsafe fn fn_80a29830(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder_vtable + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W123_FN_8006CD40, actor as u32);
    let timer = platform::read_u32(actor + 0x5F4).wrapping_sub(1);
    platform::write_u32(actor + 0x5F4, timer);
    if timer == 0 {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W123_STATE_BOMBHEI_WALK),
        );
    }
}

/// `daEnBomhei_c` `Walk` entry variant with the `Turn`-style speed tables.
///
/// # Original
/// - Ghidra: `FUN_80a298a0` at `0x80A298A0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a298a0_FUN_80a298a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `walk`, writes `+0x114`, `+0xE8..+0xF0`, `+0x5FC` and `+0x360`, and
/// initialises the ground probe at `+0x1EC`.
///
/// # Safety
/// The model and holders must be live.
///
/// # Confidence
/// medium - the stores and calls are literal; the two table pairs are described
/// by their use (the export keeps them as raw `DAT_` words).
pub unsafe fn fn_80a298a0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(W123_FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(W123_STR_WALK) as u32)]);
    call4(
        W123_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B93C)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    call2_f64(
        W123_FN_801680E0,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B9A4)) as f64,
        (actor + 0x588) as u32,
    );

    let flags = platform::read_u32(actor + 4);
    let y_speed = platform::read_u32(crate::platform::rel(W123_TBL_80B2BAB0) + ((flags >> 4) & 4) as usize);
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let x_speed = platform::read_u32(
        crate::platform::rel(W123_TBL_80B2BAA0) + side * 4 + ((flags >> 3) & 8) as usize,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BA70))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(x_speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(y_speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2B93C))));
    call5(
        W123_FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(W123_MASK_80B2B8E0) as u32,
        crate::platform::rel(W123_MASK_80B2B8C8) as u32,
        crate::platform::rel(W123_MASK_80B2B8F8) as u32,
    );
    platform::write_u32(actor + 0x5FC, 8);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// `daEnBomhei_c` two-phase frame step that starts in mode 1 and reaches
/// `Turn` on the second ground contact.
///
/// # Original
/// - Ghidra: `FUN_80a299b0` at `0x80A299B0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a299b0_FUN_80a299b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks the holder, integrates motion, and switches to `Turn` or `Walk`.
///
/// # Safety
/// The holder, the probe and the class vtable must be valid.
///
/// # Confidence
/// high - every branch, store and state word is literal.
pub unsafe fn fn_80a299b0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder_vtable + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W123_FN_8006CDE0, actor as u32);
    call1(W123_FN_800955F0, actor as u32);

    if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
        call2(W123_FN_8006FA40, (actor + 0x1EC) as u32, 0);
        call2(W123_FN_8006EF40, (actor + 0x1EC) as u32, 0);
        let timer = platform::read_u32(actor + 0x5FC).wrapping_sub(1);
        platform::write_u32(actor + 0x5FC, timer);
        if (timer as i32) < 1 {
            call5(
                W123_FN_8006D090,
                (actor + 0x1EC) as u32,
                actor as u32,
                crate::platform::rel(W123_MASK_80B2B888) as u32,
                crate::platform::rel(W123_MASK_80B2B87C) as u32,
                crate::platform::rel(W123_MASK_80B2B898) as u32,
            );
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if crate::game::layouts::DActor::at(actor as usize).action_state() == 2 {
        if call1(W123_FN_80072BC0, (actor + 0x1EC) as u32) == 0 {
            if call2(W123_FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
                let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call2(
                    platform::read_u32(class_vtable + 0xD4) as usize,
                    actor as u32,
                    crate::platform::rel(W123_STATE_BOMBHEI_TURN),
                );
            }
        } else {
            call2_f64(
                W123_FN_801680E0,
                read_f32(crate::platform::rel(W123_FLOAT_80B2B938)) as f64,
                (actor + 0x588) as u32,
            );
            let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(class_vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W123_STATE_BOMBHEI_WALK),
            );
        }
    }
}

/// `daEnBomhei_c` entry that binds `walk` at the `0.0`, `1.0`, `2.0` blend
/// weights and seeds the `Ã‚±1.25` per-side x speed.
///
/// # Original
/// - Ghidra: `FUN_80a29af0` at `0x80A29AF0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29af0_FUN_80a29af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `walk`, writes `+0x114`, `+0xE8..+0xF0`, `+0x5FC` and `+0x360`, and
/// initialises the ground probe.
///
/// # Safety
/// The model and holders must be live.
///
/// # Confidence
/// high - the three blend calls, the table pair and every store are literal.
pub unsafe fn fn_80a29af0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(W123_FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(W123_STR_WALK) as u32)]);
    call4(
        W123_FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B93C)) as f64,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    call2_f64(
        W123_FN_801680E0,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B938)) as f64,
        (actor + 0x588) as u32,
    );
    call2_f64(
        W123_FN_801680E0,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B9A4)) as f64,
        (actor + 0x588) as u32,
    );

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let x_speed = platform::read_u32(crate::platform::rel(W123_TBL_80B2BAB8) + side * 4);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BA70))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(x_speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BAC0))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2B93C))));
    platform::write_u32(actor + 0x5FC, 8);
    call5(
        W123_FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(W123_MASK_80B2B8E0) as u32,
        crate::platform::rel(W123_MASK_80B2B8C8) as u32,
        crate::platform::rel(W123_MASK_80B2B8F8) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Second copy of the two-phase `daEnBomhei_c` frame step; byte-identical to
/// [`fn_80a299b0`].
///
/// # Original
/// - Ghidra: `FUN_80a29bf0` at `0x80A29BF0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29bf0_FUN_80a29bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks the holder, integrates motion, and switches to `Turn` or `Walk`.
///
/// # Safety
/// The holder, the probe and the class vtable must be valid.
///
/// # Confidence
/// high - same literal sequence as [`fn_80a299b0`].
pub unsafe fn fn_80a29bf0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(platform::read_u32(holder_vtable + 0x1C) as usize, (actor + 0x548) as u32);
    call1(W123_FN_8006CDE0, actor as u32);
    call1(W123_FN_800955F0, actor as u32);

    if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
        call2(W123_FN_8006FA40, (actor + 0x1EC) as u32, 0);
        call2(W123_FN_8006EF40, (actor + 0x1EC) as u32, 0);
        let timer = platform::read_u32(actor + 0x5FC).wrapping_sub(1);
        platform::write_u32(actor + 0x5FC, timer);
        if (timer as i32) < 1 {
            call5(
                W123_FN_8006D090,
                (actor + 0x1EC) as u32,
                actor as u32,
                crate::platform::rel(W123_MASK_80B2B888) as u32,
                crate::platform::rel(W123_MASK_80B2B87C) as u32,
                crate::platform::rel(W123_MASK_80B2B898) as u32,
            );
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if crate::game::layouts::DActor::at(actor as usize).action_state() == 2 {
        if call1(W123_FN_80072BC0, (actor + 0x1EC) as u32) == 0 {
            if call2(W123_FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
                let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call2(
                    platform::read_u32(class_vtable + 0xD4) as usize,
                    actor as u32,
                    crate::platform::rel(W123_STATE_BOMBHEI_TURN),
                );
            }
        } else {
            call2_f64(
                W123_FN_801680E0,
                read_f32(crate::platform::rel(W123_FLOAT_80B2B938)) as f64,
                (actor + 0x588) as u32,
            );
            let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(class_vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W123_STATE_BOMBHEI_WALK),
            );
        }
    }
}

/// `daEnBomhei_c` entry that resets the `+0x5C0` clip position and starts mode
/// 1.
///
/// # Original
/// - Ghidra: `FUN_80a29d30` at `0x80A29D30` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29d30_FUN_80a29d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the clip position of `+0x5C0` and sets `+0x360 = 1`.
///
/// # Safety
/// The `+0x5C0` holder must be live.
///
/// # Confidence
/// high - the two calls and the store are the whole body.
pub unsafe fn fn_80a29d30(actor: usize) {
    call3_f64(
        W123_FN_801662F0,
        read_f32(crate::platform::rel(W123_FLOAT_80B2B93C)) as f64,
        (actor + 0x5C0) as u32,
        0,
    );
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// `daEnBomhei_c` `Turn` frame step: waits for the probe, rebinds `walk`, and
/// returns to `Walk` once the yaw has converged.
///
/// # Original
/// - Ghidra: `FUN_80a29d90` at `0x80A29D90` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a29d90_FUN_80a29d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes the speed block, rewrites `+0x348`, ticks `+0x548`, ramps `+0x102`
/// through `0x8015F4F0` and may switch to `Walk`.
///
/// # Safety
/// The holder and the probe must be live.
///
/// # Confidence
/// high - the phases, the ramp step `0x400` and the state word are literal; the
/// argument-less `0x8006CDE0` call receives the live actor, as everywhere else
/// in this file.
pub unsafe fn fn_80a29d90(actor: usize) {
    // inferred: Ghidra dropped the receiver of the first call; it is the actor.
    call1(W123_FN_8006CDE0, actor as u32);
    call1(W123_FN_800955F0, actor as u32);
    if call2(W123_FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
    }

    if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
        if call1(W123_FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
            let mut clip = crate::platform::GuestLocal::new( [call2(W123_FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(W123_STR_WALK) as u32)]);
            call4(
                W123_FN_801651F0,
                (actor + 0x588) as u32,
                (actor + 0x548) as u32,
                clip.as_mut_ptr() as u32,
                0,
            );
            call3_f64(
                W123_FN_80169F80,
                read_f32(crate::platform::rel(W123_FLOAT_80B2BAC4)) as f64,
                (actor + 0x548) as u32,
                (actor + 0x588) as u32,
            );
            call2_f64(
                W123_FN_801680E0,
                read_f32(crate::platform::rel(W123_FLOAT_80B2B938)) as f64,
                (actor + 0x588) as u32,
            );
            let zero = platform::read_u32(crate::platform::rel(W123_FLOAT_80B2B93C));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
            crate::game::layouts::DActor::at(actor as usize).set_facing(call2(W123_FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if crate::game::layouts::DActor::at(actor as usize).action_state() == 2 {
        let holder_vtable = platform::read_u32(actor + 0x548) as usize;
        call1(platform::read_u32(holder_vtable + 0x1C) as usize, (actor + 0x548) as u32);
        if call1(W123_FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2B93C))));
        }
        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        let target = platform::read_u16(W123_TBL_8042C1A4 + side * 2) as i16 as u32;
        if call3(W123_FN_8015F4F0, (actor + 0x102) as u32, target, 0x400) != 0 {
            let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(class_vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W123_STATE_BOMBHEI_WALK),
            );
        }
    }
}

/// `daEnBomhei_c` `Explode` entry: two effects, the `0x1CC` sound and the
/// `+0x164..+0x184` blast record.
///
/// # Original
/// - Ghidra: `FUN_80a2a020` at `0x80A2A020` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2a020_FUN_80a2a020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns `Wm_en_explosion` and `Wm_en_bombheibreak`, submits sound `0x1CC`,
/// writes the blast record, raises the actor by `8.0`, and rebuilds the model
/// through [`fn_80a282c0`].
///
/// # Safety
/// The effect manager, the sound manager and the actor must be live.
///
/// # Confidence
/// medium - all stores and the two effect names are literal; the `+0x184`
/// callback word points at a label inside [`fn_80a284d0`]'s range and its role
/// is not established by the export.
pub unsafe fn fn_80a2a020(actor: usize) {
    call5(
        W123_FN_8016C890,
        crate::platform::rel(W123_STR_WM_EN_EXPLOSION) as u32,
        0,
        (actor + 0x62C) as u32,
        0,
        0,
    );
    call5(
        W123_FN_8016C890,
        crate::platform::rel(W123_STR_WM_EN_BOMBHEIBREAK) as u32,
        0,
        (actor + 0x62C) as u32,
        0,
        0,
    );

    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(W123_FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        W123_FN_80197F00,
        platform::read_u32(W123_DAT_80429D5C),
        0x1CC,
        point.as_mut_ptr() as u32,
        0,
    );

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let yaw = platform::read_u16(W123_TBL_8042C1A4 + side * 2);
    let zero = platform::read_u32(crate::platform::rel(W123_FLOAT_80B2B93C));
    let eighteen = platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BAC8));
    let raised = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(W123_FLOAT_80B2B944));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_1c(f32::from_bits(zero));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(f32::from_bits(zero));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(f32::from_bits(eighteen));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(f32::from_bits(eighteen));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() | 0xCF);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(0);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_38(crate::game::layouts::DActor::at(actor as usize).cc().unk_38() | 1);
    // unknown: callback label inside fn_80a284d0's range.
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_3c(crate::platform::rel(W123_WORD_80A28590));
    platform::write_u32(actor + 0x5EC, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(raised);
    platform::in_frame(crate::platform::rel(0x80A2_82C0u32), || fn_80a282c0(actor));
}

/// `daEnBomhei_c` spawn initialiser: three random halfword angles over
/// `-0x4000..+0x3000`, then a reset of the `+0x148` record.
///
/// # Original
/// - Ghidra: `FUN_80a2a180` at `0x80A2A180` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2a180_FUN_80a2a180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBomhei_c` instance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`, `+0x102`, `+0x104` and resets `+0x148`.
///
/// # Safety
/// The record at `+0x148` must be initialised.
///
/// # Confidence
/// high - the three identical random ranges and the reset call are literal.
pub unsafe fn fn_80a2a180(actor: usize) {
    let roll = (call1(W123_FN_800B2EE0, 9) as i16)
        .wrapping_mul(0x1000)
        .wrapping_add(-0x4000);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((roll as u16) as i16);
    let yaw = (call1(W123_FN_800B2EE0, 9) as i16)
        .wrapping_mul(0x1000)
        .wrapping_add(-0x4000);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw as u16) as i16);
    let pitch = (call1(W123_FN_800B2EE0, 9) as i16)
        .wrapping_mul(0x1000)
        .wrapping_add(-0x4000);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((pitch as u16) as i16);
    call1(W123_FN_8008C380, (actor + 0x148) as u32);
}


/// Registers the fourteen `daEnBomhei_c` (Bob-omb) states.
///
/// States, in link order: `Walk`, `Sleep`, `Carry`, `Slide`, `Kick`,
/// `KickBom`, `Wakidashi` (cannon spawn), `Explode`, `Turn`,
/// `CannonHop_*` (two variants), `AfterIce`, `InIceLump`, `EatOut`.
/// `Carry` and `EatOut` use a different state vtable and callback and carry an
/// extra callback word; the other twelve share one vtable/callback pair.
///
/// # Original
/// - Ghidra: `FUN_80a2a350` at `0x80A2A350` (2,748 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2a350_FUN_80a2a350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates fourteen `fState` records and link nodes, and pushes them onto the
/// global state list.
///
/// # Safety
/// Writable BSS/data; parameter blocks and name strings must be readable.
///
/// # Confidence
/// high - fourteen distinct `daEnBomhei_c::StateID_*` strings.
pub unsafe fn register_bomhei_states() {
    register_state(
        crate::platform::rel(0x80B6_FB18),
        crate::platform::rel(0x80B6_FB28),
        crate::platform::rel(0x80B3_B3A8),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B1B0),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FB58),
        crate::platform::rel(0x80B6_FB68),
        crate::platform::rel(0x80B3_B3C4),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B1D4),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FB98),
        crate::platform::rel(0x80B6_FBA4),
        crate::platform::rel(0x80B3_B3E0),
        crate::platform::rel(0x80B3_B568),
        crate::platform::rel(0x80B3_B1F8),
        crate::platform::rel(0x80A2_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80A2_AEE0))),
    );
    register_state(
        crate::platform::rel(0x80B6_FBD8),
        crate::platform::rel(0x80B6_FBE8),
        crate::platform::rel(0x80B3_B3FC),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B21C),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FC18),
        crate::platform::rel(0x80B6_FC28),
        crate::platform::rel(0x80B3_B418),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B240),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FC58),
        crate::platform::rel(0x80B6_FC68),
        crate::platform::rel(0x80B3_B434),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B264),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FC98),
        crate::platform::rel(0x80B6_FCA8),
        crate::platform::rel(0x80B3_B458),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B288),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FCD8),
        crate::platform::rel(0x80B6_FCE8),
        crate::platform::rel(0x80B3_B478),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B2AC),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FD18),
        crate::platform::rel(0x80B6_FD28),
        crate::platform::rel(0x80B3_B498),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B2D0),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FD58),
        crate::platform::rel(0x80B6_FD68),
        crate::platform::rel(0x80B3_B4B4),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B2F4),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FD98),
        crate::platform::rel(0x80B6_FDA8),
        crate::platform::rel(0x80B3_B4DC),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B318),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FDD8),
        crate::platform::rel(0x80B6_FDE8),
        crate::platform::rel(0x80B3_B504),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B33C),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FE18),
        crate::platform::rel(0x80B6_FE28),
        crate::platform::rel(0x80B3_B528),
        crate::platform::rel(0x80B3_B59C),
        crate::platform::rel(0x80B3_B360),
        crate::platform::rel(0x80A2_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_FE58),
        crate::platform::rel(0x80B6_FE64),
        crate::platform::rel(0x80B3_B548),
        crate::platform::rel(0x80B3_B568),
        crate::platform::rel(0x80B3_B384),
        crate::platform::rel(0x80A2_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80A2_AED0))),
    );
}

/// Deleting destructor of the `daEnBomhei_c` state skeleton.
///
/// Same guard/teardown shape as the other skeletons in this file:
/// `0x8015F800(state, 0)` clears the record and a positive `mode` also releases
/// the storage through `0x802B9280`. `register_bomhei_states` passes this
/// address as the destructor of eleven of its fourteen records.
///
/// # Original
/// - Ghidra: `FUN_80a2ae10` at `0x80A2AE10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ae10_FUN_80a2ae10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the state record being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn fn_80a2ae10(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second deleting destructor of the same skeleton, 4 bytes longer.
///
/// The printed body is identical to [`fn_80a2ae10`]; the size difference is
/// alignment padding. This is the destructor of the three records whose
/// fourth argument is `0x80B3B568` (including `Carry`).
///
/// # Original
/// - Ghidra: `FUN_80a2ae70` at `0x80A2AE70` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ae70_FUN_80a2ae70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the state record being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - same literal sequence as [`fn_80a2ae10`].
pub unsafe fn fn_80a2ae70(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the shared `main.dol` word `0x80358104`.
///
/// The same word is produced by the other skeletons' first constant producer,
/// so it names no individual class.
///
/// # Original
/// - Ghidra: `FUN_80a2aed0` at `0x80A2AED0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2aed0_FUN_80a2aed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358104`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn fn_80a2aed0() -> u32 {
    DAT_80358104 as u32
}

/// Returns the constant `0x80352DB4` (`main.dol`).
///
/// `register_bomhei_states` stores this word as the "extra" member of the
/// `Carry` record, so it is a shared descriptor rather than a per-class one.
///
/// # Original
/// - Ghidra: `FUN_80a2aee0` at `0x80A2AEE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2aee0_FUN_80a2aee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80352DB4`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn fn_80a2aee0() -> u32 {
    W92_STATE_80352DB4
}

/// Walks the `+0x30` owner chain of the `daEnBomhei_c` state skeleton.
///
/// Five unrolled steps invoke the `+0xC` slot of `owner = *(object + 0x30)`;
/// when all five report zero the function re-enters on the fifth owner itself
/// (`// observed:` the export recurses on the checked object, not on a sixth
/// link). Same algorithm as [`fn_80a54dc0`].
///
/// # Original
/// - Ghidra: `FUN_80a2afd0` at `0x80A2AFD0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2afd0_FUN_80a2afd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the recursive result.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the slot argument is
/// inferred from the live `r3`.
pub unsafe fn fn_80a2afd0(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        step += 1;
        if step == 5 {
            // observed: the export re-enters on the fifth owner itself.
            return platform::in_frame(crate::platform::rel(0x80A2_AFD0u32), || fn_80a2afd0(owner));
        }
        current = owner;
    }
    current
}

/// Compares the `daEnBomhei_c` skeleton object's `:`-suffixed name with a
/// candidate.
///
/// Both strings are trimmed at their first `:` (`0x3A`) by `0x802E1C40`; the
/// object's own name comes from its `+0x20` vtable slot and the two suffixes
/// are compared with `0x802E1AB4`. Same trim-then-compare shape as
/// [`fn_80a54ea0`].
///
/// # Original
/// - Ghidra: `FUN_80a2b0b0` at `0x80A2B0B0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b0b0_FUN_80a2b0b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the two `main.dol` callee roles are inferred.
pub unsafe fn fn_80a2b0b0(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(FN_802E1C40, own as u32, 0x3A);

    call2(FN_802E1AB4, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the `daEnBomhei_c` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a2b170` at `0x80A2B170` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b170_FUN_80a2b170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - only the argument reshuffle is certain.
pub unsafe fn fn_80a2b170(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second forwarder of the same skeleton, identical to [`fn_80a2b170`].
///
/// # Original
/// - Ghidra: `FUN_80a2b1a0` at `0x80A2B1A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b1a0_FUN_80a2b1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80a2b170`].
pub unsafe fn fn_80a2b1a0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}
