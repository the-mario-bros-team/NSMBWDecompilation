//! `daEnMistMan_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Starts the `wait` clip and arms the `0xB4`-frame timer at `+0x5EC`.
///
/// # Original
/// - Ghidra: `FUN_80ac9380` at `0x80AC9380` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9380_FUN_80ac9380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`/`+0x544`/`+0x584` must be bound.
///
/// # Side effects
/// Binds the `wait` clip and writes `+0x5EC`.
///
/// # Safety
/// `this` must be a live actor with the model bound.
///
/// # Confidence
/// high - the name word, the rate and the timer value are literal.
pub unsafe fn fn_80ac9380(this: usize) {
    fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B305F4)) as f64,
        this,
        crate::platform::rel(W102_STR_80B59C94) as u32,
        0,
    );
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5ec(0xB4);
}

/// Per-frame step of the huhu actor: facing, breath effects and the timer.
///
/// Runs the two base steps, clears the vertical speed when the controller is
/// released, recomputes the side and the `+-20` degree facing, spawns the
/// `Wm_en_huhuhaze` and `Wm_en_huhufloat` effects from the `+0x5F8` double
/// snapshot, and counts `+0x5EC` down to the `0x80B75E70` state switch.
///
/// # Original
/// - Ghidra: `FUN_80ac93e0` at `0x80AC93E0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac93e0_FUN_80ac93e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x348`, `+0x102` and `+0x5EC`, and spawns two effects
/// through the `+0x878`/`+0x9A0` sub-object vtables.
///
/// # Safety
/// `this` must be live with both sub-objects constructed.
///
/// # Confidence
/// medium - every call, vector and store is literal; the two effect vectors
/// mix two captured coordinates with the `5500.0` default z.
pub unsafe fn fn_80ac93e0(this: usize) {
    let holder = this + 0x544;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(holder_vtable + 0x1C) as usize, holder as u32);
    call1(W102_FN_8006CDE0, this as u32);
    call1(W102_FN_800955F0, this as u32);

    if call1(W102_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W102_DAT_80B30544)));
    }

    let side = call2(W102_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    let turned = call3(
        W102_FN_8015F4F0,
        (this + 0x102) as u32,
        read_i16(crate::platform::rel(W102_SIDE_ANGLE_SMALL) + side as usize * 2) as i32 as u32,
        0x400,
    );

    // observed: local_1c holds {+0x610, +0x614, 5500.0} and is passed to the
    // +0x878 haze object; local_28 holds {+0x604, +0x608, 5500.0}.
    let haze_point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_610().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_614().to_bits(),
        platform::read_u32(crate::platform::rel(W102_DAT_80B305F8)),
    ]);
    let haze_vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_878() as usize;
    call6(
        platform::read_u32(haze_vtable + 0xA0) as usize,
        (this + 0x878) as u32,
        crate::platform::rel(W102_STR_80B59D08) as u32,
        0,
        haze_point.as_ptr() as u32,
        0,
        0,
    );

    let float_point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_604().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_608().to_bits(),
        platform::read_u32(crate::platform::rel(W102_DAT_80B305F8)),
    ]);
    let float_vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_9a0() as usize;
    call6(
        platform::read_u32(float_vtable + 0xA0) as usize,
        (this + 0x9A0) as u32,
        crate::platform::rel(W102_STR_80B59D18) as u32,
        0,
        float_point.as_ptr() as u32,
        0,
        0,
    );

    let timer = (crate::game::layouts::DaEnMistMan::at(this as usize).unk_5ec() as i32) - 1;
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5ec((timer) as u32);
    if timer < 1 && turned != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W102_STATE_80B75E70) as u32,
        );
    }
}

/// Enters the regular attack: `attack_*_st` at rate `0.0`, stop the motion,
/// emit sound event `0x226`.
///
/// # Original
/// - Ghidra: `FUN_80ac9540` at `0x80AC9540` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9540_FUN_80ac9540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0` and spawns sound event `0x226` at `+0xAC`.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - every call and store is literal; only the wrapper's `f64` rate is
/// restored from the `0.0` constant the sibling entries use.
pub unsafe fn fn_80ac9540(this: usize) {
    fn_80ac9230(read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64, this);
    let zero = read_f32(crate::platform::rel(W102_DAT_80B30544));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W102_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W102_FN_80197F00,
        platform::read_u32(W102_DAT_80429D5C),
        0x226,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Enters the mid attack: `attack_*_md` at rate `0.0`, stop the motion and
/// arm the `0xB4`-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80ac97f0` at `0x80AC97F0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac97f0_FUN_80ac97f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0x5F4`, `+0x5F0` and `+0x360`.
///
/// # Safety
/// `this` must be live with bound animation holders.
///
/// # Confidence
/// high - every store is literal; only the wrapper's `f64` rate is restored
/// from the `0.0` constant.
pub unsafe fn fn_80ac97f0(this: usize) {
    fn_80ac92a0(read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64, this);
    let zero = read_f32(crate::platform::rel(W102_DAT_80B30544));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f4(0);
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f0(0xB4);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Enters the end attack: `attack_*_ed` at rate `0.0` and stop the motion.
///
/// # Original
/// - Ghidra: `FUN_80ac9a40` at `0x80AC9A40` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9a40_FUN_80ac9a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`.
///
/// # Safety
/// `this` must be live with bound animation holders.
///
/// # Confidence
/// high - every store is literal; only the wrapper's `f64` rate is restored
/// from the `0.0` constant.
pub unsafe fn fn_80ac9a40(this: usize) {
    fn_80ac9310(read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64, this);
    let zero = read_f32(crate::platform::rel(W102_DAT_80B30544));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Enters the `dead_01` state of the huhu actor and plays sound `0x223`.
///
/// Binds `dead_01` through [`fn_80ac9020`], latches `+0x5F4`, spawns
/// `Wm_en_huhudamage01` at the `+0x5F8` snapshot, runs the `+0x148` velocity
/// helper, zeroes the three speed words and emits event `0x223` from `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80ac9c20` at `0x80AC9C20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9c20_FUN_80ac9c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Writes `+0x5F4` and `+0xE8..+0xF0`, spawns one effect and one sound.
///
/// # Safety
/// `this` must be live with the `+0x5` holders bound and the sound manager
/// at `+0x80429D5C` valid.
///
/// # Confidence
/// high - every call, store and the two constants are literal.
pub unsafe fn fn_80ac9c20(this: usize) {
    fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64,
        this,
        crate::platform::rel(EN114_STR_80B59D58) as u32,
        1,
    );
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f4(1);
    let point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_604().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_608().to_bits(),
        platform::read_u32(crate::platform::rel(W102_DAT_80B305F8)),
    ]);
    call5(
        W102_FN_8016C890,
        crate::platform::rel(EN114_STR_80B59D60) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
    call1(EN114_FN_8008C380, (this + 0x148) as u32);

    let zero = read_f32(crate::platform::rel(W102_DAT_80B30544));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W102_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W102_FN_80197F00,
        platform::read_u32(W102_DAT_80429D5C),
        0x223,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Advances the `+0x544` holder and retires the actor once `dead_01` ended.
///
/// # Original
/// - Ghidra: `FUN_80ac9d00` at `0x80AC9D00` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9d00_FUN_80ac9d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Advances the model holder and may call the retire path `0x80162510`.
///
/// # Safety
/// `this` must be live with `+0x544` and `+0x584` bound.
///
/// # Confidence
/// high - the vtable slot, the play test and the guarded call are literal.
pub unsafe fn fn_80ac9d00(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    if call1(EN114_FN_80169020, (this + 0x584) as u32) != 0 {
        call1(EN114_FN_80162510, this as u32);
    }
}

/// Enters the `dead_02` state, copies the contact record into the motion
/// words and plays sound `0x224`.
///
/// Binds `dead_02` on both holders, latches `+0x5F4`, runs the class hook
/// `vtable[0x98]`, copies `+0x414`/`+0x418`/`+0x41C`/`+0x420` into the
/// speed/lift words, sets `+0x459` from the contact side byte, re-derives the
/// side from the sign of `+0x102`, snaps the facing from the large per-side
/// table, and - only when the contact word at `+0x428` is set and the record's
/// `+0x431` byte is below `4` - runs the `0x800E20A0` damage effect.
///
/// # Original
/// - Ghidra: `FUN_80ac9d60` at `0x80AC9D60` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9d60_FUN_80ac9d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Writes `+0xE8..+0x11C`, `+0x348`, `+0x102`, `+0x459` and `+0x5F4`;
/// spawns `Wm_en_huhudamage02` and sound `0x224`.
///
/// # Safety
/// `this` must be live with both animation holders and the `+0xAC8` breath
/// sub-object constructed.
///
/// # Confidence
/// medium - every store and call is literal; the two floating-point arguments
/// of `0x800E20A0` are read as `f32` globals cast to `f64`, which is what the
/// export's `(double)` casts show.
pub unsafe fn fn_80ac9d60(this: usize) {
    fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64,
        this,
        crate::platform::rel(W102_STR_80B59CA0) as u32,
        1,
    );
    fn_80ac90b0(this, crate::platform::rel(W102_STR_80B59CA0) as u32, 1);
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f4(1);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x98) as usize, this as u32);

    let zero = read_f32(crate::platform::rel(W102_DAT_80B30544));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(crate::game::layouts::DEn::at(this as usize).death_speed_x().to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(crate::game::layouts::DEn::at(this as usize).death_speed_y().to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(crate::game::layouts::DEn::at(this as usize).death_fall_limit().to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(zero);
    crate::game::layouts::DEn::at(this as usize).set_unk_459(crate::game::layouts::DEn::at(this as usize).death_variant());
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(crate::game::layouts::DEn::at(this as usize).death_accel().to_bits()));

    if ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0 {
        crate::game::layouts::DActor::at(this as usize).set_facing(1);
    } else {
        crate::game::layouts::DActor::at(this as usize).set_facing(0);
    }
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(W102_SIDE_ANGLE_LARGE + side * 2)) as i16);

    if (crate::game::layouts::DEn::at(this as usize).death_unk_428() as i32) != -1 && crate::game::layouts::DEn::at(this as usize).death_killer_slot() < 4 {
        call4_f64x2(
            EN114_FN_800E20A0,
            read_f32(EN114_DAT_8042CC88) as f64,
            read_f32(EN114_DAT_8042CC8C) as f64,
            platform::read_u32(EN114_DAT_8042A050),
            this as u32,
        );
    }

    let point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_604().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_608().to_bits(),
        platform::read_u32(crate::platform::rel(W102_DAT_80B305F8)),
    ]);
    let slot = this + 0xAC8;
    let slot_vtable = platform::read_u32(slot) as usize;
    call6(
        platform::read_u32(slot_vtable + 0xA0) as usize,
        slot as u32,
        crate::platform::rel(EN114_STR_80B59D74) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W102_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W102_FN_80197F00,
        platform::read_u32(W102_DAT_80429D5C),
        0x224,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Frame step of the first `dead_02` variant: facing snap, breath effect and
/// retire test.
///
/// # Original
/// - Ghidra: `FUN_80ac9f10` at `0x80AC9F10` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9f10_FUN_80ac9f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Advances both holders, steps `+0x102` towards the `0x80B30600` limit with a
/// `0x600` step, pushes a point into the `+0xAC8` sub-object and may call the
/// retire path.
///
/// # Safety
/// `this` must be live with all three holders and `+0xAC8` constructed.
///
/// # Confidence
/// high - the vtable slots, the angle call and the guarded retire are literal.
pub unsafe fn fn_80ac9f10(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    let bank = this + 0x5BC;
    let bank_vtable = platform::read_u32(bank) as usize;
    call1(platform::read_u32(bank_vtable + 0x14) as usize, bank as u32);

    call3(
        W102_FN_8015F4F0,
        (this + 0x102) as u32,
        read_i16(crate::platform::rel(EN114_DAT_80B30600) + crate::game::layouts::DActor::at(this as usize).facing() as usize * 2) as i32 as u32,
        0x600,
    );

    let point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_604().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_608().to_bits(),
        platform::read_u32(crate::platform::rel(W102_DAT_80B305F8)),
    ]);
    let slot = this + 0xAC8;
    let slot_vtable = platform::read_u32(slot) as usize;
    call4(
        platform::read_u32(slot_vtable + 0xB0) as usize,
        slot as u32,
        point.as_ptr() as u32,
        0,
        0,
    );

    call1(W102_FN_8006CDE0, this as u32);
    call1(W102_FN_800955F0, this as u32);
    if call1(EN114_FN_80169020, (this + 0x584) as u32) != 0 {
        call1(EN114_FN_80162510, this as u32);
    }
}

/// Second `dead_02` entry: binds both holders, applies a converted integer
/// rate and re-seeds the facing.
///
/// The rate argument is the classic `0x4330000000000000 - x` conversion of the
/// word at `0x80B30608`, so the animator rate is a small integer that the
/// export renders as a double literal.
///
/// # Original
/// - Ghidra: `FUN_80ac9ff0` at `0x80AC9FF0` (460 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9ff0_FUN_80ac9ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Binds `dead_02` on both holders, writes `+0x5F4`, `+0x348`, `+0x102`,
/// spawns `Wm_en_huhudamage02` and sound `0x224`.
///
/// # Safety
/// `this` must be live with the `+0xAC8` sub-object constructed.
///
/// # Confidence
/// medium - the conversion, both rate calls and the effect are literal; the
/// integer source word's role is inferred from the conversion idiom.
pub unsafe fn fn_80ac9ff0(this: usize) {
    // observed: (double)(float)(0x4330000000000000 - DAT_80b30608)
    let rate = platform::read_u32(crate::platform::rel(EN114_DAT_80B30608)) as f32 as f64;
    fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64,
        this,
        crate::platform::rel(W102_STR_80B59CA0) as u32,
        1,
    );
    fn_80ac90b0(this, crate::platform::rel(W102_STR_80B59CA0) as u32, 1);
    call2_f64(W102_FN_80168FE0, rate, (this + 0x584) as u32);
    call3_f64(EN114_FN_801662F0, rate, (this + 0x5BC) as u32, 0);

    let blend = read_f32(crate::platform::rel(EN114_DAT_80B3050C)) as f64;
    call2_f64(W102_FN_801680E0, blend, (this + 0x584) as u32);
    call3_f64(W102_FN_80166310, blend, (this + 0x5BC) as u32, 0);

    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f4(1);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x98) as usize, this as u32);

    if ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0 {
        crate::game::layouts::DActor::at(this as usize).set_facing(1);
    } else {
        crate::game::layouts::DActor::at(this as usize).set_facing(0);
    }
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(W102_SIDE_ANGLE_LARGE + side * 2)) as i16);

    if (crate::game::layouts::DEn::at(this as usize).death_unk_428() as i32) != -1 && crate::game::layouts::DEn::at(this as usize).death_killer_slot() < 4 {
        call4_f64x2(
            EN114_FN_800E20A0,
            read_f32(EN114_DAT_8042CC88) as f64,
            read_f32(EN114_DAT_8042CC8C) as f64,
            platform::read_u32(EN114_DAT_8042A050),
            this as u32,
        );
    }

    let point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_604().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_608().to_bits(),
        platform::read_u32(crate::platform::rel(W102_DAT_80B305F8)),
    ]);
    let slot = this + 0xAC8;
    let slot_vtable = platform::read_u32(slot) as usize;
    call6(
        platform::read_u32(slot_vtable + 0xA0) as usize,
        slot as u32,
        crate::platform::rel(EN114_STR_80B59D74) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W102_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W102_FN_80197F00,
        platform::read_u32(W102_DAT_80429D5C),
        0x224,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Tail of the second `dead_02` variant: facing step and teardown.
///
/// # Original
/// - Ghidra: `FUN_80aca1d0` at `0x80ACA1D0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aca1d0_FUN_80aca1d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the huhu actor.
///
/// # Side effects
/// Advances both holders, steps `+0x102` towards the `0x80B30610` limit with a
/// `0x600` step, and calls `0x80064D10(this, 1)` once the animator stopped.
///
/// # Safety
/// `this` must be live with both holders bound.
///
/// # Confidence
/// high - both vtable slots, the angle call and the teardown are literal.
pub unsafe fn fn_80aca1d0(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    let bank = this + 0x5BC;
    let bank_vtable = platform::read_u32(bank) as usize;
    call1(platform::read_u32(bank_vtable + 0x14) as usize, bank as u32);

    call3(
        W102_FN_8015F4F0,
        (this + 0x102) as u32,
        read_i16(crate::platform::rel(EN114_DAT_80B30610) + crate::game::layouts::DActor::at(this as usize).facing() as usize * 2) as i32 as u32,
        0x600,
    );

    if call1(EN114_FN_80169020, (this + 0x584) as u32) != 0 {
        call2(EN114_FN_80064D10, this as u32, 1);
    }
}

/// Huhu breath/haze actor step.
///
/// # Original
/// - Ghidra: `FUN_80ac95d0` at `0x80AC95D0` (540 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ac95d0_FUN_80ac95d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Huhu actor; `+0x544` is the model holder, `+0x584` the
///   animation holder, `+0x628`/`+0x750`/`+0x878`/`+0x9A0` the four effect
///   slots, `+0x604..+0x614` the two haze positions and `+0x348` the direction
///   byte.
///
/// # Side effects
/// Runs the two base steps, spawns effect `0x148` when the `+0x584` blend
/// query succeeds, re-binds the four effect slots, writes the direction byte,
/// writes the direction-dependent angle to `+0x102`, and raises the retire
/// token when the animation holder reports an end.
///
/// # Safety
/// The four effect slot vtables, the `+0x584` holder and the sound manager
/// must be live.
///
/// # Confidence
/// high - all four strings, the `s16` pair and every call are literal. The
/// branch at `0x80AC978C` tests the sign of the second `lha` (`+0x102`), not
/// the dead `mullw` product that Ghidra reconstructed.
pub unsafe fn fn_80ac95d0(this: usize) {
    // 0x80AC9600: the model holder's per-frame slot.
    let vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_544() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x544) as u32);
    call1(W130_FN_8006CDE0, this as u32);
    call1(W130_FN_800955F0, this as u32);

    if call2_f64(
        W130_FN_801690E0,
        read_f32(crate::platform::rel(W130_DAT_80B305FC)) as f64,
        (this + 0x584) as u32,
    ) != 0
    {
        // 0x80AC9638: `r4` is 0x30 when `+0x624` is set, 0x10 otherwise.
        let mode = if crate::game::layouts::DaEnMistMan::at(this as usize).unk_624() != 0 { 0x30 } else { 0x10 };
        let effect = call5(W130_FN_80064610, 0x148, mode, (this + 0xAC) as u32, 0, 0) as usize;
        if effect != 0 {
            platform::write_u32(effect + 0x9A4C, platform::read_u32(this));
        }
    }

    // 0x80AC9698 / 0x80AC96C0: the two breath slots share the record at
    // `+0x5F8` and the angle block at `+0x100`.
    let vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_628() as usize;
    let _ = call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (this + 0x628) as u32,
        crate::platform::rel(W130_STR_WM_EN_HUHUBREATH),
        0,
        (this + 0x5F8) as u32,
        (this + 0x100) as u32,
        0,
    );
    let vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_750() as usize;
    let _ = call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (this + 0x750) as u32,
        crate::platform::rel(W130_STR_WM_EN_HUHUBREATHSTART),
        0,
        (this + 0x5F8) as u32,
        (this + 0x100) as u32,
        0,
    );

    if call1(W130_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W130_DAT_80B30544)));
    }

    // 0x80AC96E8: the contact byte selects the `+0x102` angle from the table.
    let direction = call2(W130_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(direction);
    let index = ((direction as u32) << 1) & 0x1FE;
    let angle = platform::read_u16(crate::platform::rel(W130_TABLE_80B30540) + index as usize) as i16 as i32;
    call3(W130_FN_8015F4F0, (this + 0x102) as u32, angle as u32, 0x400);

    // 0x80AC9708: two haze vectors; the second pair is `+0x610/+0x614`.
    let mut haze = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_610().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_614().to_bits(),
        platform::read_u32(crate::platform::rel(W130_DAT_80B305F8)),
    ]);
    let mut float = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_604().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_608().to_bits(),
        platform::read_u32(crate::platform::rel(W130_DAT_80B305F8)),
    ]);
    let vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_878() as usize;
    let _ = call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (this + 0x878) as u32,
        crate::platform::rel(W130_STR_WM_EN_HUHUSHAZE),
        0,
        haze.as_mut_ptr() as u32,
        0,
        0,
    );
    let vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_9a0() as usize;
    let _ = call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (this + 0x9A0) as u32,
        crate::platform::rel(W130_STR_WM_EN_HUHUHLOAT),
        0,
        float.as_mut_ptr() as u32,
        0,
        0,
    );

    if ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) <= 0 {
        call1(W130_FN_80168080, (this + 0x584) as u32);
        call1(crate::platform::rel(W130_FN_80AC9230), this as u32);
    }
    if call1(W130_FN_80169020, (this + 0x584) as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W130_TOKEN_80B75EB0));
    }
}

/// Per-frame step with an angle-flip sign test and two effect records.
///
/// # Original
/// - Ghidra: `FUN_80ac9aa0` at `0x80AC9AA0` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9aa0_FUN_80ac9aa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544`/`+0x584` the holders, `+0x348` the side byte,
///   `+0x102` the yaw, `+0x1EC` a body object, `+0x878`/`+0x9A0` two effect
///   emitters and `+0x604..+0x618` two three-float positions.
///
/// # Side effects
/// Runs the base steps, zeroes `+0xEC` on body contact, stores the queried side
/// and starts the per-side turn, emits both effect records at z `5500.0`, and
/// when the old/new yaw product is `<= 0` resets the animation and runs
/// `0x80AC9310`.
///
/// # Safety
/// The actor, both holders and both effect emitters must be live.
///
/// # Confidence
/// medium - every call, token and record word is literal; the emitter and
/// position roles are inferred from the call shapes.
pub unsafe fn fn_80ac9aa0(this: usize) {
    w131_vt(this + 0x544, 0x1C);
    call1(W131_FN_8006CDE0, this as u32);
    call1(W131_FN_800955F0, this as u32);

    if call1(W131_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W131_DAT_80B30544)));
    }

    let previous_yaw = crate::game::layouts::DBaseActor::at(this as usize).angle().y();
    let side = (call2(W131_FN_80096240, this as u32, (this + 0xAC) as u32) & 0xFF) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    let target = read_i16(crate::platform::rel(W131_TABLE_80B30540) + side as usize * 2);
    call3(
        W131_FN_8015F4F0,
        (this + 0x102) as u32,
        target as i32 as u32,
        0x400,
    );

    // 0x80AC9B50: first effect record, from `+0x610/+0x614`.
    let mut first = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_610().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_614().to_bits(),
        platform::read_u32(crate::platform::rel(W131_DAT_80B305F8)),
    ]);
    w131_emit_effect(this + 0x878, crate::platform::rel(W131_TOKEN_80B59D08), first.as_mut_ptr() as u32);

    // 0x80AC9B84: second effect record, from `+0x604/+0x608`.
    let mut second = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_604().to_bits(),
        crate::game::layouts::DaEnMistMan::at(this as usize).unk_608().to_bits(),
        platform::read_u32(crate::platform::rel(W131_DAT_80B305F8)),
    ]);
    w131_emit_effect(this + 0x9A0, crate::platform::rel(W131_TOKEN_80B59D18), second.as_mut_ptr() as u32);

    // 0x80AC9BB4 `mullw.` - the product of the old and new yaw.
    let product = (previous_yaw as i32).wrapping_mul(crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i32);
    if product <= 0 {
        call1(W131_FN_80168080, (this + 0x584) as u32);
        call1(crate::platform::rel(W131_FN_80AC9310), this as u32);
    }

    if call1(W131_FN_80169020, (this + 0x584) as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W131_TOKEN_80B75E30));
    }
}

// --- 127b.14 `0x80AC9870` learner breathe/haze effect step -------------------

/// Runs the learner's breathe timer and spawns the haze, float and breath
/// effects.
///
/// The `+0x544` holder advances, then a ground probe of `+0x1EC` clears the
/// vertical speed. The facing is re-derived through `0x80096240` and the turn
/// angle steps by `s16[0x80B30540 + facing*2]`; when the sign of the angle
/// product flips, `0x80AC92A0` runs. SE `0x225` follows. Two six-argument
/// vtable calls (`+0x878` and `+0x9A0`, slot `0xA0`) receive the
/// `0x80B69D08`/`0x80B69D18` descriptor tables and the two three-float vectors
/// built from `+0x604`/`+0x608`/`+0x610`/`+0x614` plus `5500.0`. The `+0x5F0`
/// countdown then selects the breath-end token at or below zero, or the
/// `0x80B69D28` descriptor through `+0x628` at 25 and above.
///
/// # Original
/// - Ghidra: `FUN_80ac9870` at `0x80AC9870` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9870_FUN_80ac9870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x102` the turn angle, `+0x1EC` the ground slot,
///   `+0x5F0` the breathe countdown, `+0x604..0x614` the two effect anchors.
///
/// # Side effects
/// Emits SE `0x225`, spawns up to three effect records, writes `+0x348`,
/// `+0x102`, `+0xEC` and `+0x5F0`, and may switch state through vtable `+0xD4`.
///
/// # Safety
/// Both effect holders, the `+0x544` holder and the vtable must be live.
///
/// # Confidence
/// medium - every offset, argument and table address is literal, but the three
/// `0x80B69Dxx` objects are function-pointer tables, not name strings, and the
/// `+0xA0` slot contract is not established anywhere in the module.
pub unsafe fn fn_80ac9870(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    if call1(W145_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W145_F32_80B30544)));
    }

    let previous = crate::game::layouts::DBaseActor::at(this as usize).angle().y();
    let facing = call2(FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(facing);
    let step = read_i16(crate::platform::rel(W145_TABLE_80B30540) + (facing as usize) * 2) as u32;
    call3(0x8015_F4F0, (this + 0x102) as u32, step, 0x400);

    let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().y();
    if (previous as i32).wrapping_mul(angle as i32) <= 0 {
        let _ = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
        call1(crate::platform::rel(W145_FN_80AC92A0), this as u32);
    }

    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call5(
        W145_FN_80198660,
        platform::read_u32(DAT_80429D5C),
        0x225,
        platform::read_u32(this),
        position.as_mut_ptr() as u32,
        0,
    );

    let mut haze = crate::platform::GuestLocal::new( [0f32; 3]);
    haze[0] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_610();
    haze[1] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_614();
    haze[2] = read_f32(crate::platform::rel(W145_F32_80B305F8));
    let haze_holder = this + 0x878;
    let haze_vtable = platform::read_u32(haze_holder) as usize;
    let haze_call = platform::read_u32(haze_vtable + 0xA0) as usize;
    call6(
        haze_call,
        haze_holder as u32,
        crate::platform::rel(W145_DAT_80B69D08),
        0,
        haze.as_ptr() as u32,
        0,
        0,
    );

    let mut float = crate::platform::GuestLocal::new( [0f32; 3]);
    float[0] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_604();
    float[1] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_608();
    float[2] = read_f32(crate::platform::rel(W145_F32_80B305F8));
    let float_holder = this + 0x9A0;
    let float_vtable = platform::read_u32(float_holder) as usize;
    let float_call = platform::read_u32(float_vtable + 0xA0) as usize;
    call6(
        float_call,
        float_holder as u32,
        crate::platform::rel(W145_DAT_80B69D18),
        0,
        float.as_ptr() as u32,
        0,
        0,
    );

    let remaining = crate::game::layouts::DaEnMistMan::at(this as usize).unk_5f0().wrapping_sub(1);
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f0(remaining);
    let remaining = remaining as i32;
    if remaining <= 0 {
        w141_vcall(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B75EF0));
    } else if remaining >= 0x19 {
        let holder = this + 0x628;
        let vtable = platform::read_u32(holder) as usize;
        let slot = platform::read_u32(vtable + 0xA0) as usize;
        call6(
            slot,
            holder as u32,
            crate::platform::rel(W145_DAT_80B69D28),
            0,
            (this + 0x5F8) as u32,
            (this + 0x100) as u32,
            0,
        );
    }
}
