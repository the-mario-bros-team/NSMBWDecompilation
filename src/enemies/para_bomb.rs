//! `daEnParaBomhei_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `para_drop` state of the parachute.
///
/// The `para_drop` clip is bound to the `+0x7A4` holder over the `+0x764`
/// model, blended at weight `0.0` and then forced to `1.0`; the velocity block
/// is cleared and `+0xEC` starts at `-0.4`. The `+0x818` scale vector is set to
/// `1.0`, the lean state is reset to direction `0` with a `0x110` delta and the
/// yaw `+0x102` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80adc920` at `0x80ADC920` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc920_FUN_80adc920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip, writes the velocity, scale and lean words.
///
/// # Safety
/// The model at `+0x760` must be loaded and the holders bound.
///
/// # Confidence
/// high - the clip name, every constant and every store are literal.
pub unsafe fn fn_80adc920(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0,
        (this + 0x760) as u32,
        crate::platform::rel(W111_PARA_DROP_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x7A4) as u32,
        (this + 0x764) as u32,
        ((clip.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        0.0,
        (this + 0x764) as u32,
        (this + 0x7A4) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_ONE))), (this + 0x7A4) as u32);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_DOWN)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    write_f32(this + 0x818, read_f32(crate::platform::rel(W111_ONE)));
    write_f32(this + 0x81C, read_f32(crate::platform::rel(W111_ONE)));
    write_f32(this + 0x820, read_f32(crate::platform::rel(W111_ONE)));
    platform::write_u8(this + 0x7E0, 0);
    platform::write_u16(this + 0x7E2, 0x110);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// Frame step of the deployed parachute.
///
/// The `+0x764` holder is ticked, the lean/yaw stepper [`fn_80adc5f0`] runs, the
/// new roll is pushed into the history ring, and `+0xAC` is rebuilt from the
/// base x `+0x824` plus `14.0 * roll / 4096.0`. [`fn_80adc720`] then springs the
/// height, the base physics step runs, and the yaw/pitch pair is copied to
/// `+0x7E8`/`+0x7EA` (the pitch is the negated quarter of the `+0x800` sway).
/// A contact on the `+0x1EC` body switches the actor to `0x80B76C68`.
///
/// # Original
/// - Ghidra: `FUN_80adca00` at `0x80ADCA00` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adca00_FUN_80adca00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Ticks the holder, rewrites `+0xAC`/`+0xEC`, copies two angles and may change
/// state.
///
/// # Safety
/// The holder at `+0x764` and the physics body at `+0x1EC` must be live.
///
/// # Confidence
/// medium - every store and the ground probe are literal; the `f64` argument of
/// [`fn_80adc720`] is the `+0xAC` value left in `f1` by the store above it, as
/// the export prints the call without an argument.
pub unsafe fn fn_80adca00(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x764) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x764) as u32,
    );

    fn_80adc5f0(this);
    fn_80adc790(this, crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16);

    let roll = f64::from(crate::game::layouts::DBaseActor::at(this as usize).angle().z());
    let x = read_f32(this + 0x824)
        + read_f32(crate::platform::rel(W111_PARA_ROLL_SWING))
            * ((roll as f32) / read_f32(crate::platform::rel(W111_PARA_ROLL_SPAN)));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);

    fn_80adc720(f64::from(x), this);

    call1(FN_800955F0, this as u32);
    platform::write_u16(this + 0x7E8, crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16);
    platform::write_u16(
        this + 0x7EA,
        (read_i16(this + 0x800) >> 2).wrapping_neg() as u16,
    );
    call3_f64(FN_80097170, f64::from(read_f32(crate::platform::rel(W111_ONE))), this as u32, (this + 0xAC) as u32);

    if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76C68));
    }
}

/// Enters the `para_receive` state of the parachute.
///
/// The `para_receive` clip is bound with the "loop once" flag `1`, blended at
/// `0.0` and then forced to `1.0`. The velocity block, both angles and the
/// pitch/roll pair are cleared, and `+0x7DC` is set so that
/// [`fn_80adc440`] starts refreshing the holder matrix.
///
/// # Original
/// - Ghidra: `FUN_80adcb00` at `0x80ADCB00` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adcb00_FUN_80adcb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip and clears the velocity, angle and lean words.
///
/// # Safety
/// The model at `+0x760` must be loaded.
///
/// # Confidence
/// high - the clip name, the flag and every store are literal.
pub unsafe fn fn_80adcb00(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0,
        (this + 0x760) as u32,
        crate::platform::rel(W111_PARA_RECEIVE_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x7A4) as u32,
        (this + 0x764) as u32,
        ((clip.as_mut_ptr() as *mut u32)) as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        0.0,
        (this + 0x764) as u32,
        (this + 0x7A4) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_ONE))), (this + 0x7A4) as u32);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    platform::write_u16(this + 0x7E8, 0);
    platform::write_u16(this + 0x7EA, 0);
    platform::write_u32(this + 0x7DC, 1);
}

/// Frame step while the parachute is still attached.
///
/// The `+0x764` holder is ticked, the three base steps run, and a non-zero
/// `0x80070CB0` answer on the `+0x1EC` body clears the vertical speed. The
/// position is then snapped with a `1.0` ground probe, and a finished
/// `para_receive` clip (`0x80169020` on `+0x7A4`) clears `+0x7DC` and switches
/// the actor to `0x80B76CA8`.
///
/// # Original
/// - Ghidra: `FUN_80adcbc0` at `0x80ADCBC0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adcbc0_FUN_80adcbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// May clear `+0xEC`, writes the position and may change state.
///
/// # Safety
/// The holders and the physics body must be live.
///
/// # Confidence
/// high - the four calls, the `+0xEC` store and both branches are literal.
pub unsafe fn fn_80adcbc0(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x764) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x764) as u32,
    );

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);

    if call1(FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    }

    call3_f64(FN_80097170, f64::from(read_f32(crate::platform::rel(W111_ONE))), this as u32, (this + 0xAC) as u32);

    if call1(FN_80169020, (this + 0x7A4) as u32) != 0 {
        platform::write_u32(this + 0x7DC, 0);
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76CA8));
    }
}

/// Enters the `walk` state of the parachute.
///
/// The `walk` clip is bound to the `+0x588` holder over the `+0x548` model and
/// blended at `2.0`, then forced to `1.0`. The deploy latch is cleared, the
/// side byte is refreshed with the base direction query `0x80096240` and the
/// roll and velocity block are cleared.
///
/// # Original
/// - Ghidra: `FUN_80adcc80` at `0x80ADCC80` (176 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80adcc80_FUN_80adcc80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip, writes `+0x7DC`, `+0x348`, `+0x104` and the velocity block.
///
/// # Safety
/// The model at `+0x760` and the `+0x548` record must be bound.
///
/// # Confidence
/// high - the clip name, the weight and every store are literal.
pub unsafe fn fn_80adcc80(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0,
        (this + 0x760) as u32,
        crate::platform::rel(W111_PARA_WALK_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        ((clip.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        f64::from(read_f32(crate::platform::rel(W111_PARA_WALK_WEIGHT))),
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_ONE))), (this + 0x588) as u32);

    platform::write_u32(this + 0x7DC, 0);
    let side = call2(FN_80096240, this as u32, (this + 0xAC) as u32);
    crate::game::layouts::DActor::at(this as usize).set_facing(side as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_PARA_ZERO)));
}
