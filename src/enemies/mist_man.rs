//! `daEnMistMan_c`: 31 functions.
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
pub unsafe fn da_en_mist_man_initialize_state_wait(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9020u32), || fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B305F4)) as f64,
        this,
        crate::platform::rel(W102_STR_80B59C94) as u32,
        0,
    ));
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
pub unsafe fn da_en_mist_man_execute_state_wait(this: usize) {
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
pub unsafe fn da_en_mist_man_initialize_state_mist_st(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9230u32), || fn_80ac9230(read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64, this));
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
pub unsafe fn da_en_mist_man_initialize_state_mist(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_92A0u32), || fn_80ac92a0(read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64, this));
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
pub unsafe fn da_en_mist_man_initialize_state_mist_ed(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9310u32), || fn_80ac9310(read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64, this));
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
pub unsafe fn da_en_mist_man_initialize_state_fumi_dmg(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9020u32), || fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64,
        this,
        crate::platform::rel(EN114_STR_80B59D58) as u32,
        1,
    ));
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
pub unsafe fn da_en_mist_man_execute_state_fumi_dmg(this: usize) {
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
pub unsafe fn da_en_mist_man_initialize_state_vanish(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9020u32), || fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64,
        this,
        crate::platform::rel(W102_STR_80B59CA0) as u32,
        1,
    ));
    platform::in_frame(crate::platform::rel(0x80AC_90B0u32), || fn_80ac90b0(this, crate::platform::rel(W102_STR_80B59CA0) as u32, 1));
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
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set; the
        // callee reads both.
        call6_f64x2(
            EN114_FN_800E20A0,
            read_f32(EN114_DAT_8042CC88) as f64,
            read_f32(EN114_DAT_8042CC8C) as f64,
            platform::read_u32(EN114_DAT_8042A050),
            this as u32,
            crate::game::layouts::DEn::at(this as usize).death_unk_428(),
            crate::game::layouts::DEn::at(this as usize).death_killer_slot() as i8 as i32 as u32,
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
pub unsafe fn da_en_mist_man_execute_state_vanish(this: usize) {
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
pub unsafe fn da_en_mist_man_initialize_state_ice_break(this: usize) {
    // observed 0x80ACA03C..0x80ACA080: both conversions pass the `li r29,0` zero
    // against the 0x43300000_80000000 bias at 0x80B30608, so the rate is 0.0.
    let rate = 0.0f64;
    platform::in_frame(crate::platform::rel(0x80AC_9020u32), || fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B30544)) as f64,
        this,
        crate::platform::rel(W102_STR_80B59CA0) as u32,
        1,
    ));
    platform::in_frame(crate::platform::rel(0x80AC_90B0u32), || fn_80ac90b0(this, crate::platform::rel(W102_STR_80B59CA0) as u32, 1));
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
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set; the
        // callee reads both.
        call6_f64x2(
            EN114_FN_800E20A0,
            read_f32(EN114_DAT_8042CC88) as f64,
            read_f32(EN114_DAT_8042CC8C) as f64,
            platform::read_u32(EN114_DAT_8042A050),
            this as u32,
            crate::game::layouts::DEn::at(this as usize).death_unk_428(),
            crate::game::layouts::DEn::at(this as usize).death_killer_slot() as i8 as i32 as u32,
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
pub unsafe fn da_en_mist_man_execute_state_ice_break(this: usize) {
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
/// branch at `0x80AC978C` tests the `mullw.` product of the yaw before and
/// after the angle write (`r29` latched at `0x80AC96DC`), not the new sign.
pub unsafe fn da_en_mist_man_execute_state_mist_st(this: usize) {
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
    // observed 0x80AC96DC: the previous yaw is latched into `r29` before the call.
    let previous_yaw = crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i16 as i32;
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

    // observed 0x80AC9788/0x80AC978C: `mullw. r0,r29,r0` then `bc 12,1`
    // skips the block when the product is positive, so it runs for
    // `prev_yaw * yaw <= 0`.
    let yaw = crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i16 as i32;
    if previous_yaw.wrapping_mul(yaw) <= 0 {
        // observed: the frame 0x80168080 returns is still in f1 for 0x80AC9230.
        let frame = call1_ret_f32(W130_FN_80168080, (this + 0x584) as u32);
        platform::in_frame(crate::platform::rel(0x80AC_9230u32), || fn_80ac9230(frame as f64, this));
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
pub unsafe fn da_en_mist_man_execute_state_mist_ed(this: usize) {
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
        // observed: the frame is still in f1 for 0x80AC9310.
        let frame = call1_ret_f32(W131_FN_80168080, (this + 0x584) as u32);
        platform::in_frame(crate::platform::rel(0x80AC_9310u32), || fn_80ac9310(frame as f64, this));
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
/// `0x80B59D08`/`0x80B59D18` descriptor tables and the two three-float vectors
/// built from `+0x604`/`+0x608`/`+0x610`/`+0x614` plus `5500.0`. The `+0x5F0`
/// countdown then selects the breath-end token at or below zero, or the
/// `0x80B59D28` descriptor through `+0x628` at 25 and above.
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
/// `0x80B59Dxx` objects are effect name strings; the
/// `+0xA0` slot contract is not established anywhere in the module.
pub unsafe fn da_en_mist_man_execute_state_mist(this: usize) {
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
        // observed: the frame is still in f1 for 0x80AC92A0.
        let frame = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
        platform::in_frame(crate::platform::rel(0x80AC_92A0u32), || fn_80ac92a0(frame as f64, this));
    }

    // The original's stack slots: `r1 + 8`, `r1 + 0x1C` and `r1 + 0x10`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 8]);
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

    let mut haze = crate::platform::GuestLocal::at_frame(0x1C, [0f32; 3]);
    haze[0] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_610();
    haze[1] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_614();
    haze[2] = read_f32(crate::platform::rel(W145_F32_80B305F8));
    let haze_holder = this + 0x878;
    let haze_vtable = platform::read_u32(haze_holder) as usize;
    let haze_call = platform::read_u32(haze_vtable + 0xA0) as usize;
    call6(
        haze_call,
        haze_holder as u32,
        // observed: `lis r30,0x80b6; addi r30,r30,-0x6390` is 0x80B59C70
        // (+0x98, +0xA8, +0xB8), not 0x80B69C70.
        crate::platform::rel(0x80B5_9D08u32),
        0,
        haze.as_ptr() as u32,
        0,
        0,
    );

    let mut float = crate::platform::GuestLocal::at_frame(0x10, [0f32; 3]);
    float[0] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_604();
    float[1] = crate::game::layouts::DaEnMistMan::at(this as usize).unk_608();
    float[2] = read_f32(crate::platform::rel(W145_F32_80B305F8));
    let float_holder = this + 0x9A0;
    let float_vtable = platform::read_u32(float_holder) as usize;
    let float_call = platform::read_u32(float_vtable + 0xA0) as usize;
    call6(
        float_call,
        float_holder as u32,
        crate::platform::rel(0x80B5_9D18u32),
        0,
        float.as_ptr() as u32,
        0,
        0,
    );

    let remaining = crate::game::layouts::DaEnMistMan::at(this as usize).unk_5f0().wrapping_sub(1);
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f0(remaining);
    let remaining = remaining as i32;
    if remaining <= 0 {
        // observed: `lwz r12,0x60(r27)`: the actor's vtable at `+0x60`.
        let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B75EF0));
    } else if remaining >= 0x19 {
        let holder = this + 0x628;
        let vtable = platform::read_u32(holder) as usize;
        let slot = platform::read_u32(vtable + 0xA0) as usize;
        call6(
            slot,
            holder as u32,
            crate::platform::rel(0x80B5_9D28u32),
            0,
            (this + 0x5F8) as u32,
            (this + 0x100) as u32,
            0,
        );
    }
}


/// `Entry` step of the `0xBE0`-byte huhu actor.
///
/// Binds the model first, writes the scale `1.3` and the two bounds
/// (`16.0`, `80.0`/`128.0`), takes the per-side facing from the `+-20`
/// degree table, copies the low spawn bit into `+0x624`, initialises the
/// `+0x1EC` controller and the `+0x148` animation record, rebuilds the
/// matrix through [`fn_80ac84d0`], spawns effect `0x148` with scale `0x30`
/// (or `0x10` when the spawn bit is clear), copies the class word into the
/// effect's `+0x9A4C` and enters the `0x80B75EB0` state.
///
/// # Original
/// - Ghidra: `FUN_80ac8140` at `0x80AC8140` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8140_FUN_80ac8140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the freshly allocated actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0xD0..+0xD8`, `+0xDC..+0xE4`, `+0x318..+0x32C`, `+0x348`,
/// `+0x102`, `+0x624`, `+0x5F4` and `+0x36D`, starts clips, rebuilds the
/// matrix and spawns one effect.
///
/// # Safety
/// `this` must be the object returned by [`da_en_mist_man_c_class_init`] and the effect and
/// archive managers must be live.
///
/// # Confidence
/// medium - every store and call is literal; the field roles are named from
/// the bound/scale values, and the binders at `0x80AC82B0`/`0x80AC84D0`
/// take `this` implicitly through `r3` in the export.
pub unsafe fn fn_80ac8140(this: usize) -> u32 {
    // observed: 0x80AC82B0 is printed with no arguments; `this` is still in
    // r3 at the call site.
    call1(crate::platform::rel(0x80AC_82B0), this as u32);

    let scale = read_f32(crate::platform::rel(W102_DAT_80B30504));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(scale);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(scale);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(scale);

    let zero = read_f32(crate::platform::rel(W102_DAT_80B30544));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(f32::from_bits(0));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(f32::from_bits(0));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(f32::from_bits(0));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(W102_DAT_80B30548)));
    crate::game::layouts::DActor::at(this as usize).unk_328().set_x(read_f32(W102_DAT_8042BB08));
    crate::game::layouts::DActor::at(this as usize).unk_328().set_y(read_f32(W102_DAT_8042BB0C));

    let side = call2(W102_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(W102_SIDE_ANGLE_SMALL) + side as usize * 2)) as i16);
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_624(platform::read_u32(this + 4) & 1);
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_5f4(0);

    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(read_f32(crate::platform::rel(W102_DAT_80B3054C)));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(zero);

    call5(
        W102_FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        crate::platform::rel(W102_DAT_80B30510) as u32,
        0,
        0,
    );
    call3(
        W102_FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W102_DAT_80B3051C) as u32,
    );
    call1(W102_FN_8008C330, (this + 0x148) as u32);
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(2);

    call1(crate::platform::rel(0x80AC_84D0), this as u32);

    let effect_scale = if crate::game::layouts::DaEnMistMan::at(this as usize).unk_624() != 0 {
        0x30
    } else {
        0x10
    };
    let effect = call5(
        W102_FN_80064610,
        0x148,
        effect_scale,
        (this + 0xAC) as u32,
        0,
        0,
    );
    if effect != 0 {
        platform::write_u32(effect as usize + 0x9A4C, platform::read_u32(this));
    }

    let vtable = platform::read_u32(this + crate::game::layouts::DaEnMistMan::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        crate::platform::rel(W102_STATE_80B75EB0) as u32,
    );
    1
}

/// Binds `g3d/huhu.brres` into the actor's model, animation and clip holders.
///
/// Observed: the model holder `+0x524` is opened with `0x800690C0`, the
/// archive is opened from `g3d/huhu.brres` and the `huhu` node, the model is
/// bound at `+0x540`/`+0x544`, the `wait` clip is attached to the `+0x584`
/// animator and played at rate `1.0`, and a `dead_02` clip is registered on
/// the `+0x5BC` owner and played with loop flag `1`.
///
/// # Original
/// - Ghidra: `FUN_80ac82b0` at `0x80AC82B0` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac82b0_FUN_80ac82b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524`, `+0x540`, `+0x544`, `+0x584` and `+0x5BC`
///   must already be constructed.
///
/// # Side effects
/// Loads the BRRES, binds the model and three clips and starts two of them.
///
/// # Safety
/// `this` must be the object returned by [`da_en_mist_man_c_class_init`] and the archive
/// manager must be initialised.
///
/// # Confidence
/// high - both resource names, both node words and every holder offset are
/// literal.
pub unsafe fn fn_80ac82b0(this: usize) {
    call5(
        W102_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W102_WORD_80377C48 as usize),
        0,
        0x20,
    );

    let archive = call3(
        W102_FN_800DF180,
        W102_WORD_8042A03C as u32,
        crate::platform::rel(W102_STR_80B59C8C) as u32,
        crate::platform::rel(W102_STR_80B59C7C) as u32,
    );
    crate::game::layouts::DaEnMistMan::at(this as usize).set_unk_540(archive);

    let model = call2(
        W102_FN_80239E30,
        (this + 0x540) as u32,
        crate::platform::rel(W102_STR_80B59C8C) as u32,
    );
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    call6(
        W102_FN_80169D90,
        (this + 0x544) as u32,
        model_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x128,
        1,
        0,
    );
    call1(W102_FN_80064BD0, (this + 0x544) as u32);

    let node = call2(
        W102_FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(W102_STR_80B59C94) as u32,
    );
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    call5(
        W102_FN_801650D0,
        (this + 0x584) as u32,
        model_word.as_mut_ptr() as u32,
        node_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
    );
    let mut clip_word = crate::platform::GuestLocal::new( [node]);
    call4(
        W102_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W102_FN_80169F80,
        read_f32(crate::platform::rel(W102_DAT_80B30550)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );

    let dead = call2(
        W102_FN_8023A190,
        (this + 0x540) as u32,
        crate::platform::rel(W102_STR_80B59CA0) as u32,
    );
    let mut dead_word = crate::platform::GuestLocal::new( [dead]);
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    call6(
        W102_FN_80165C30,
        (this + 0x5BC) as u32,
        model_word.as_mut_ptr() as u32,
        dead_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );

    let holder_vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_544() as usize;
    call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        (this + 0x544) as u32,
        (this + 0x5BC) as u32,
    );
    call3(W102_FN_80166340, (this + 0x5BC) as u32, 1, 0);
    call1(W102_FN_800690E0, (this + 0x524) as u32);
}

/// Rebuilds the actor matrix and scale and refreshes the node snapshots.
///
/// The position `+0xAC..+0xB4` and rotation `+0x100..+0x104` are turned into
/// the matrix at `+0x7C` through `0x80064AF0`/`0x801C0BD0`, the three angles
/// are applied in the export's order (yaw, pitch, roll), the matrix and the
/// `1.3` scale are committed to the `+0x544` animation holder, and
/// [`fn_80ac8f70`] refreshes the `+0x5F8`/`+0x604`/`+0x610` snapshots.
///
/// # Original
/// - Ghidra: `FUN_80ac84d0` at `0x80AC84D0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac84d0_FUN_80ac84d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x7C` matrix is rebuilt.
///
/// # Side effects
/// Writes the `+0x7C` matrix, `+0xDC..+0xE4`, and the three snapshot vectors
/// through [`fn_80ac8f70`].
///
/// # Safety
/// `this` and the `+0x544` holder must be live.
///
/// # Confidence
/// high - every call and store is literal; the setter order is the export's
/// own and matches the convention used by [`da_en_gura_yuka_draw`].
pub unsafe fn fn_80ac84d0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        W102_FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        W102_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );

    // observed: the export feeds the three setters rotation[1], rotation[0]
    // and rotation[2] in that order.
    let mut yaw = crate::platform::GuestLocal::new( [rotation[1], 0]);
    call2(W102_FN_8016EDD0, (this + 0x7C) as u32, yaw.as_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [rotation[0], 0]);
    call2(W102_FN_8016ECB0, (this + 0x7C) as u32, pitch.as_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [rotation[2], 0]);
    call2(W102_FN_8016EEF0, (this + 0x7C) as u32, roll.as_ptr() as u32);

    call2(W102_FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let scale = read_f32(crate::platform::rel(W102_DAT_80B30504));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(scale);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(scale);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(scale);
    call2(W102_FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(W102_FN_8016A1A0, (this + 0x544) as u32, 0);
    call1(crate::platform::rel(0x80AC_8F70), this as u32);
}

/// Spawns the fifteen-word effect block at `+0x484` and schedules its
/// callback.
///
/// The block is `{1, x, y, z, 1.15, 1.0, 1.0, 0, ...}`; the listing stores the
/// three coordinates in `x, y, z` order. `0x800B8700` starts the effect and
/// `0x802DCA98` attaches `0x80A0B5A0` with lifetime `0x3C`.
///
/// # Original
/// - Ghidra: `FUN_80ac8640` at `0x80AC8640` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8640_FUN_80ac8640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose position seeds the block.
///
/// # Returns
/// The value returned by `0x800B8700` (the effect handle).
///
/// # Side effects
/// Allocates or starts an effect at `+0x484` and registers a callback.
///
/// # Safety
/// `this` must be live and the effect manager initialised.
///
/// # Confidence
/// medium - all fifteen words and both calls are literal; the meaning of the
/// six trailing zeros is not established by the export.
pub unsafe fn fn_80ac8640(this: usize) -> u32 {
    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[0] = 1;
    // observed 0x80AC8670/0x80AC8674/0x80AC8678 load f5/f4/f3 from +0xB4/+0xB0/+0xAC
    // and 0x80AC86CC/0x80AC86D0/0x80AC86D4 store f3/f4/f5 to the record at
    // +0x4/+0x8/+0xC, i.e. x, y, z.
    block[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    block[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits();
    block[3] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
    block[4] = platform::read_u32(crate::platform::rel(W102_DAT_80B30554));
    block[5] = platform::read_u32(crate::platform::rel(W102_DAT_80B30550));
    block[6] = platform::read_u32(crate::platform::rel(W102_DAT_80B30550));

    let result = call3(
        W102_FN_800B8700,
        (this + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        W102_FN_802DCA98,
        block.as_mut_ptr() as u32,
        crate::platform::rel(W102_CALLBACK_80A0B5A0),
        0x3C,
        1,
    );
    result
}

/// Builds the first pair-contact record at `+0x414..+0x432`.
///
/// The side byte comes from the `0x80064A30` test over both actors'
/// `X + 0xD0` terms and the type byte from the partner's `vtable + 0x6C`
/// accessor. The seven-word template is all zeros with the `0x80B75F30`
/// pointer and `-1` in the last two slots.
///
/// # Original
/// - Ghidra: `FUN_80ac8980` at `0x80AC8980` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8980_FUN_80ac8980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor that owns the record.
/// - `other`: the partner actor used for the side test and the type byte.
/// - `kind`: forwarded into `+0x428` unchanged.
///
/// # Side effects
/// Writes the nine-word record `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live; `other` must have a valid class vtable.
///
/// # Confidence
/// medium - every store and the two callees are literal; the record field
/// roles follow [`da_en_mecha_koopa_hit_callback_shell`], which builds the same layout.
pub unsafe fn fn_80ac8980(this: usize, other: usize, kind: u32) {
    let side = call2_f64_f64(
        W102_FN_80064A30,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x()) as f64,
        (read_f32(other + 0xAC) + read_f32(other + 0xD0)) as f64,
    ) as u8;

    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let accessor = platform::read_u32(other_vtable + 0x6C) as usize;
    let slot = platform::read_u8(call1(accessor, other as u32) as usize);

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B30588))));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B3058C))));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B30590))));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B30594))));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(W102_PTR_80B30598)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(kind);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(crate::platform::rel(W102_DAT_80B305A0)));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(slot);
}

/// Builds the second pair-contact record at `+0x414..+0x432`.
///
/// Same seven-word shape as [`fn_80ac8980`], but with the
/// `0x80B305A8..0x80B305C0` template, the `0x80B75F70` pointer, and `-1` in
/// both `+0x428` and `+0x42C`.
///
/// # Original
/// - Ghidra: `FUN_80ac8a90` at `0x80AC8A90` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8a90_FUN_80ac8a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor that owns the record.
/// - `other`: the partner actor used for the side test and the type byte.
///
/// # Side effects
/// Writes the nine-word record `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live; `other` must have a valid class vtable.
///
/// # Confidence
/// medium - every store and the two callees are literal; the record field
/// roles follow [`da_en_mecha_koopa_hit_callback_shell`].
pub unsafe fn fn_80ac8a90(this: usize, other: usize) {
    let side = call2_f64_f64(
        W102_FN_80064A30,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x()) as f64,
        (read_f32(other + 0xAC) + read_f32(other + 0xD0)) as f64,
    ) as u8;

    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let accessor = platform::read_u32(other_vtable + 0x6C) as usize;
    let slot = platform::read_u8(call1(accessor, other as u32) as usize);

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B305A8))));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B305AC))));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B305B0))));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B305B4))));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(W102_PTR_80B305B8)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(0xFFFF_FFFF);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(crate::platform::rel(W102_DAT_80B305C0)));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(slot);
}

/// Copies the three `+0x100` node positions into `+0x5F8`, `+0x604` and
/// `+0x610`.
///
/// Observed: for node ids `10`, `0` and `4` the node matrix is fetched with
/// `0x80168180`, translated by `(0.0, 0.0, 7.0)`, multiplied in place and
/// reduced to its position with `0x8016F130`. The result feeds the two breath
/// effects and the contact record.
///
/// # Original
/// - Ghidra: `FUN_80ac8f70` at `0x80AC8F70` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8f70_FUN_80ac8f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` is the animation holder.
///
/// # Side effects
/// Updates the animation and writes three vectors of three floats.
///
/// # Safety
/// `this` must be live and the `+0x544` holder bound.
///
/// # Confidence
/// medium - every call is literal; that `0x8016F130` keeps only the position
/// triple is taken from its `main.dol` export.
pub unsafe fn fn_80ac8f70(this: usize) {
    call1(W102_FN_80168400, (this + 0x544) as u32);

    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    call3(
        W102_FN_80168180,
        (this + 0x544) as u32,
        10,
        matrix.as_mut_ptr() as u32,
    );
    let zero = read_f32(crate::platform::rel(W102_DAT_80B30544));
    let mut offset = crate::platform::GuestLocal::new( [0f32; 12]);
    call4_f64_f64_f64(
        W102_FN_801C0BD0,
        zero as f64,
        zero as f64,
        read_f32(crate::platform::rel(W102_DAT_80B305CC)) as f64,
        offset.as_mut_ptr() as u32,
    );
    // observed: 0x801C0540 writes its product back over the first matrix, so
    // both arguments point at the same scratch block.
    let matrix_ptr = matrix.as_mut_ptr() as u32;
    let offset_ptr = offset.as_mut_ptr() as u32;
    call3(W102_FN_801C0540, matrix_ptr, offset_ptr, matrix_ptr);
    call2(W102_FN_8016F130, matrix_ptr, (this + 0x5F8) as u32);

    call3(
        W102_FN_80168180,
        (this + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(W102_FN_8016F130, matrix.as_mut_ptr() as u32, (this + 0x604) as u32);

    call3(
        W102_FN_80168180,
        (this + 0x544) as u32,
        4,
        matrix.as_mut_ptr() as u32,
    );
    call2(W102_FN_8016F130, matrix.as_mut_ptr() as u32, (this + 0x610) as u32);
}

/// Binds one named node as a clip on the `+0x584` animator and plays it.
///
/// Observed: the node word is looked up in the `+0x540` model, attached with
/// `0x801651F0`, played through `0x80169F80` at the caller's rate, and then
/// blended with `0x801680E0` at `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80ac9020` at `0x80AC9020` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9020_FUN_80ac9020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: playback rate, passed in `f1` and preserved by the export.
/// - `this`: the actor; `+0x540`, `+0x544` and `+0x584` must be bound.
/// - `node_name`: the clip name word looked up in the model.
/// - `flags`: forwarded to `0x801651F0` as its fourth argument.
///
/// # Side effects
/// Attaches and starts one clip; blends the animator.
///
/// # Safety
/// `this` must be live and the model bound.
///
/// # Confidence
/// medium - every call is literal; the name argument of `0x8023A0B0` is
/// dropped by the export and recovered from the unused `param_3`.
pub unsafe fn fn_80ac9020(rate: f64, this: usize, node_name: u32, flags: u32) {
    let node = call2(W102_FN_8023A0B0, (this + 0x540) as u32, node_name);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call4(
        W102_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        node_word.as_mut_ptr() as u32,
        flags,
    );
    call3_f64(
        W102_FN_80169F80,
        rate,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        W102_FN_801680E0,
        read_f32(crate::platform::rel(W102_DAT_80B30550)) as f64,
        (this + 0x584) as u32,
    );
}

/// Registers one named animation on the `+0x5BC` owner and plays it.
///
/// The twin of [`fn_80ac9020`] for the second animation bank: the node is
/// looked up in `+0x540`, registered with `0x80165FD0`, handed to the
/// `+0x544` holder vtable, and played with `0x80166310` at rate `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80ac90b0` at `0x80AC90B0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac90b0_FUN_80ac90b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`, `+0x544` and `+0x5BC` must be bound.
/// - `node_name`: the animation name word looked up in the model.
/// - `flags`: forwarded to `0x80165FD0` as its fifth argument.
///
/// # Side effects
/// Registers and starts one animation.
///
/// # Safety
/// `this` must be live and the model bound.
///
/// # Confidence
/// medium - every call is literal; the name argument of `0x8023A190` is
/// dropped by the export and recovered from the unused `param_2`.
pub unsafe fn fn_80ac90b0(this: usize, node_name: u32, flags: u32) {
    let anim = call2(W102_FN_8023A190, (this + 0x540) as u32, node_name);
    let mut anim_word = crate::platform::GuestLocal::new( [anim]);
    call5(
        W102_FN_80165FD0,
        (this + 0x5BC) as u32,
        (this + 0x544) as u32,
        anim_word.as_mut_ptr() as u32,
        0,
        flags,
    );
    let holder_vtable = crate::game::layouts::DaEnMistMan::at(this as usize).unk_544() as usize;
    call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        (this + 0x544) as u32,
        (this + 0x5BC) as u32,
    );
    call3_f64(
        W102_FN_80166310,
        read_f32(crate::platform::rel(W102_DAT_80B30550)) as f64,
        (this + 0x5BC) as u32,
        0,
    );
}

/// Starts the `attack_*_st` clip and applies the caller's rate.
///
/// # Original
/// - Ghidra: `FUN_80ac9230` at `0x80AC9230` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9230_FUN_80ac9230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: the animator rate handed to `0x80168FE0`.
/// - `this`: the actor; `+0x102` selects the side.
///
/// # Side effects
/// Binds and starts one attack clip, then sets its rate.
///
/// # Safety
/// `this` must be a live actor with bound animation holders.
///
/// # Confidence
/// medium - the table, the index expression and both calls are literal; the
/// `f64` rate is dropped from the Ghidra call site and restored by the caller.
pub unsafe fn fn_80ac9230(rate: f64, this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9020u32), || fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B305F0)) as f64,
        this,
        platform::read_u32(crate::platform::rel(W102_ATTACK_ST) + w102_attack_index(this)),
        1,
    ));
    call2_f64(W102_FN_80168FE0, rate, (this + 0x584) as u32);
}

/// Starts the `attack_*_md` clip; the `md` twin of [`fn_80ac9230`].
///
/// # Original
/// - Ghidra: `FUN_80ac92a0` at `0x80AC92A0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac92a0_FUN_80ac92a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: the animator rate handed to `0x80168FE0`.
/// - `this`: the actor; `+0x102` selects the side.
///
/// # Side effects
/// Binds and starts one attack clip, then sets its rate.
///
/// # Safety
/// `this` must be a live actor with bound animation holders.
///
/// # Confidence
/// medium - identical to [`fn_80ac9230`] except for the table and the `0`
/// flag.
pub unsafe fn fn_80ac92a0(rate: f64, this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9020u32), || fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B305F0)) as f64,
        this,
        platform::read_u32(crate::platform::rel(W102_ATTACK_MD) + w102_attack_index(this)),
        0,
    ));
    call2_f64(W102_FN_80168FE0, rate, (this + 0x584) as u32);
}

/// Starts the `attack_*_ed` clip; the `ed` twin of [`fn_80ac9230`].
///
/// # Original
/// - Ghidra: `FUN_80ac9310` at `0x80AC9310` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac9310_FUN_80ac9310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: the animator rate handed to `0x80168FE0`.
/// - `this`: the actor; `+0x102` selects the side.
///
/// # Side effects
/// Binds and starts one attack clip, then sets its rate.
///
/// # Safety
/// `this` must be a live actor with bound animation holders.
///
/// # Confidence
/// medium - identical to [`fn_80ac9230`] except for the table.
pub unsafe fn fn_80ac9310(rate: f64, this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_9020u32), || fn_80ac9020(
        read_f32(crate::platform::rel(W102_DAT_80B305F0)) as f64,
        this,
        platform::read_u32(crate::platform::rel(W102_ATTACK_ED) + w102_attack_index(this)),
        1,
    ));
    call2_f64(W102_FN_80168FE0, rate, (this + 0x584) as u32);
}

/// Allocates the `0xBE0`-byte huhu actor and initialises its holders.
///
/// The block is built in one pass: class vtable `0x80B59D88` at `+0x60`, the
/// `+0x524` model holder, the `+0x544` animation holder, the `+0x584`
/// animator bank (`0x80B330E0`) with the `0x803295D8`/`0x80329518` interface
/// pair at `+0x5BC`, the embedded owner pair at `+0x5C8`, and the five
/// `0x128`-byte breath sub-objects at `+0x628`, `+0x750`, `+0x878`, `+0x9A0`
/// and `+0xAC8`. Every slot but the last also gets its six-word tail cleared;
/// the last only gets the `0x80B4C310` vtable.
///
/// # Original
/// - Ghidra: `FUN_80ac7fd0` at `0x80AC7FD0` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7fd0_FUN_80ac7fd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates `0xBE0` bytes and initialises the whole object graph.
///
/// # Safety
/// The allocator and the `main.dol` sub-object constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable and every store are literal.
pub unsafe fn da_en_mist_man_c_class_init() -> usize {
    // observed: 0x802DCD74/0x802DCDC0 are the section prologue/epilogue
    // fragments, not functions; they only save and restore the frame.
    let object = call1(FN_801628C0, 0xBE0) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(W102_VT_80B59D88));

        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(W102_FN_80169CD0, (object + 0x544) as u32);
        call1(W102_FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(W102_VT_80B330E0));
        platform::write_u32(object + 0x5BC, W102_WORD_803295D8);
        platform::write_u32(object + 0x5C0, 0);
        platform::write_u32(object + 0x5C4, 0);
        call1(W102_FN_8016A5E0, (object + 0x5C8) as u32);
        platform::write_u32(object + 0x5BC, W102_WORD_80329518);
        platform::write_u32(object + 0x5E4, 0);

        let breath = object + 0x628;
        call1(W102_FN_802D7AA0, breath as u32);
        platform::write_u32(breath, W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        let breath = object + 0x750;
        call1(W102_FN_802D7AA0, breath as u32);
        platform::write_u32(breath, W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        let breath = object + 0x878;
        call1(W102_FN_802D7AA0, breath as u32);
        platform::write_u32(breath, W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        let breath = object + 0x9A0;
        call1(W102_FN_802D7AA0, breath as u32);
        platform::write_u32(breath, W102_WORD_80329958);
        w102_clear_breath_tail(breath);

        // observed: the fifth slot ends 0x118 bytes before the block does,
        // so the compiler emits only the vtable store for it.
        let breath = object + 0xAC8;
        call1(W102_FN_802D7AA0, breath as u32);
        platform::write_u32(breath, crate::platform::rel(W102_VT_80B4C310));
    }
    object // r3: the new actor, or 0 (`mr r3,r29`)
}

/// Detaches one chain link and, for a positive count, re-arms it.
///
/// The same 88-byte body appears again at `0x80ACE3C0`; both are the tail of a
/// five-entry state-descriptor skeleton that waves 55 and 84 installed.
///
/// # Original
/// - Ghidra: `FUN_80aca9a0` at `0x80ACA9A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aca9a0_FUN_80aca9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the link to detach; may be null.
/// - `count`: only a positive value re-arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - the null guard, both calls and the identity return are literal.
pub unsafe fn fn_80aca9a0(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(EN114_FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(EN114_FN_802B9280, node as u32);
        }
    }
    node
}

/// First of the two 48-byte state-destructor forwarders of the chain block.
///
/// The visible call is `0x802DCBFC(param_2, param_2, param_1)`; the stub also
/// consumes a hidden `r12` this-adjustment pointer that the export cannot
/// express, exactly like the five forwarders of wave 13.
///
/// # Original
/// - Ghidra: `FUN_80acaac0` at `0x80ACAAC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acaac0_FUN_80acaac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80acaac0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second of the two 48-byte state-destructor forwarders.
///
/// Byte-for-byte the same body as [`fn_80acaac0`].
///
/// # Original
/// - Ghidra: `FUN_80acaaf0` at `0x80ACAAF0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acaaf0_FUN_80acaaf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80acaac0`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80acaaf0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 132b.12 `0x80AC8850` side-based hit-record builder ---------------------

/// Builds the seven-word `+0x414..+0x432` hit record from the actor's side.
///
/// `0x80064A30` classifies the two velocity-adjusted x positions and returns the
/// side code; entry `+0x414` is `(table[side] + 0.4 * *(f32 *)(other+0xE8)) *
/// scale` with the `{+1.0, -1.0}` table at `0x80B30558`, and the remaining words
/// are the fixed template (`2.0`, `-6.0`, `-0.1875`, the `0x80B75F30` object,
/// the caller's `param`, `-1`), then the side byte, the tracked object's vtable
/// `+0x6C` player byte and the activation flag `1`.
///
/// # Original
/// - Ghidra: `FUN_80ac8850` at `0x80AC8850` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac8850_FUN_80ac8850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the record owner; `+0xAC`/`+0xD0` x and x-velocity, `+0x414` the
///   record base.
/// - `other`: the tracked actor; `+0xAC`/`+0xD0` its x pair, `+0xE8` its x speed,
///   `+0x60` vtable.
/// - `param`: stored verbatim at `+0x428`.
/// - `scale`: incoming multiplier (the export loses it as `extraout_f1`).
///
/// # Side effects
/// Writes the nine record words at `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live; `other`'s vtable slot `+0x6C` must return a
/// readable byte.
///
/// # Confidence
/// medium - the record, the template words and the multiply order are literal,
/// but `docs/SPEC_WAVE149_ENEMIES.md` attributes the speed to `this+0xE8`; the
/// raw stream (`lfs f0,0xE8(r28)`, `r28 = r4`) reads `other+0xE8`, which is what
/// this body does.
pub unsafe fn fn_80ac8850(this: usize, other: usize, param: u32, scale: f32) {
    // observed: f1 = this.x + this.vx, f2 = other.x + other.vx.
    let side = call2_f64_f64(
        FN_80064A30,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x()) as f64,
        (read_f32(other + 0xAC) + read_f32(other + 0xD0)) as f64,
    ) as u8;

    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let player_ptr = call1(
        platform::read_u32(other_vtable + 0x6C) as usize,
        other as u32,
    ) as usize;
    let player = platform::read_u8(player_ptr);

    let base = read_f32(crate::platform::rel(0x80B3_0558) + (side as usize) * 4);
    let value = (base + read_f32(crate::platform::rel(0x80B3_0580)) * read_f32(other + 0xE8)) * scale;

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(value);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(read_f32(crate::platform::rel(0x80B3_0564)));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(read_f32(crate::platform::rel(0x80B3_0568)));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(read_f32(crate::platform::rel(0x80B3_056C)));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(0x80B3_0570)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(param);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(0xFFFF_FFFF);
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(player);
}
