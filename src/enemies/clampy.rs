//! `daEnAkoya_c`: 43 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DAcPy, DActor, DBaseActor, DEn, DaEnAkoya, DaEnAkoyaContent};

/// The float 0.0, the at-rest speed value.
const ZERO: usize = 0x80B2_A854;
/// The float 3.0, the snap window for carried players.
const CARRY_SNAP: usize = 0x80B2_A850;
/// The float 17.0, height above the shell where carried players sit.
const CARRY_HEIGHT: usize = 0x80B2_A86C;
/// The float 2.0, distance a carried player is pulled per frame.
const CARRY_STEP: usize = 0x80B2_A870;
/// The float 24.0, added to the effect x in clampy_every_24_frames_call_80078470_80a01700.
const EFFECT_X_OFFSET: usize = 0x80B2_A860;
/// The float written to speed.y at launch and to speed_target.y on reset (+0xF8).
const LAUNCH_UP: usize = 0x80B2_A8A8;
/// The float written to +0x114 (gravity) on reset.
const SHELL_GRAVITY: usize = 0x80B2_A8A4;
/// The float duration of the first shell phase, stored as an integer in +0x900.
const SHELL_DURATION_1: usize = 0x80B3_2DD0;
/// The float duration of the second shell phase, stored as an integer in +0x900.
const SHELL_DURATION_2: usize = 0x80B3_2DD4;
/// The resource path g3d/shell_fish.brres.
const SHELL_MODEL_PATH: usize = 0x80B3_2DE4;
/// The model name shell_fish.
const SHELL_MODEL_NAME: usize = 0x80B3_2DFC;
/// The clip name close, bound to the +0x5C4 holder.
const CLIP_CLOSE: usize = 0x80B3_2E08;
/// Table of four clip-name pointers indexed by clampy_bind_shell_clip_by_index_80a01600.
const CLIP_NAMES: usize = 0x80B3_2E30;
/// The Wm_mr_sealandsmk_s effect name, played on a bounce.
const EFFECT_SEALANDSMK_S: usize = 0x80B3_2E3C;
/// The Wm_shellopen effect name, spawned at +0x8EC when the shell opens.
const EFFECT_SHELLOPEN: usize = 0x80B3_2E50;
/// Class vtable installed at +0x060 by the constructor.
const VTABLE_SHELL: usize = 0x80B3_2E60;
/// State ID VibrationMove (states.txt), entered after the bounces.
const STATE_VIBRATION_MOVE: usize = 0x80B6_E598;
/// State ID OpenWait (states.txt), entered when the open clip ends.
const STATE_OPEN_WAIT: usize = 0x80B6_E5D8;
/// State ID Close (states.txt).
const STATE_CLOSE: usize = 0x80B6_E658;
/// State ID CloseWait (states.txt).
const STATE_CLOSE_WAIT: usize = 0x80B6_E698;
/// State ID Open (states.txt), entered when the state timer runs out.
const STATE_OPEN: usize = 0x80B6_E6D8;
/// State ID AngleDown (states.txt), the damaged state.
const STATE_ANGLE_DOWN: usize = 0x80B6_E718;
/// State ID AngleFallDown (states.txt), entered past the launch limit.
const STATE_ANGLE_FALL_DOWN: usize = 0x80B6_E758;
/// Module data at `0x8042_9DD0`.
const PTR_80429DD0: usize = 0x8042_9DD0;


/// Selects the open clip and resets the rocking speeds of the shell actor.
///
/// The routine binds clip 1 through [`clampy_bind_shell_clip_by_index_80a01600`], advances the `+0x5C4`
/// holder with the current `+0x5EC` rate, then stores the three "at rest"
/// speeds at `+0xE8..+0xF0`, the vertical tilt at `+0xF8`, the extra word at
/// `+0x114` and clears the spin accumulator `+0x926`.
///
/// # Original
/// - Ghidra: `FUN_80a019c0` at `0x80A019C0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a019c0_FUN_80a019c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-binds an animation and writes eight fields.
///
/// # Safety
/// The animation holders must be valid and `actor` writable through `+0x926`.
///
/// # Confidence
/// high - all eight stores and the three constants are literal.
pub unsafe fn da_en_akoya_initialize_state_down_wait(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    platform::in_frame(crate::platform::rel(0x80A0_1600u32), || clampy_bind_shell_clip_by_index_80a01600(actor, 1));
    call2_f64(FANM_SET_FRAME, akoya.clip_rate() as f64, akoya.clip_addr());

    // observed: the three `DAT_80b2a8xx` words are copied verbatim.
    let rest = platform::read_u32(crate::platform::rel(ZERO));
    let tilt = platform::read_u32(crate::platform::rel(LAUNCH_UP));
    let extra = platform::read_u32(crate::platform::rel(SHELL_GRAVITY));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(extra));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(tilt));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(rest));
    akoya.set_spin_angle(0);
}

/// Main per-frame handler of the shell actor.
///
/// The frame runs five mutually exclusive modes selected by the input word from
/// `0x80096E60` and the shell status returned by [`clampy_probe_two_side_points_mask_80a01040`]:
///
/// 1. input bit 2 - switch to the "damaged" state `0x80B6E718` with a `1`/`2`
///    side byte;
/// 2. input bit 0 - fire the `Wm_mr_sealandsmk_s` effect, bounce up to three
///    times, then switch to `0x80B6E598`;
/// 3. `+0x908` non-zero - run the roll-angle stepper [`clampy_step_roll_angle_table_80a01900`];
/// 4. otherwise, while the launch speed `+0xEC` is at rest, spin `+0x926` by
///    `0x200` per frame and drive the rocking animation from a sine of that
///    angle;
/// 5. if the shell has stopped (`0x80A01690` or `+0x90C`), restore the launch
///    speed constant first.
///
/// # Original
/// - Ghidra: `FUN_80a01a90` at `0x80A01A90` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01a90_FUN_80a01a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the base actor updates, may spawn `Wm_mr_sealandsmk_s`, writes the
/// speed, angle and phase fields, and can switch state through `+0xD4`.
///
/// # Safety
/// The actor, its animation holders and its class vtable must be valid.
///
/// # Confidence
/// medium - the branches and stores are literal; Ghidra removed one
/// unreachable block at `0x80A01C74` and folded the signed-halfword to float
/// conversion into GQR noise, so the sine argument is reconstructed as
/// `(i16)angle as f32`.
pub unsafe fn da_en_akoya_execute_state_down_move(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    // observed: the export prints `FUN_80a01690()` without arguments, but the
    // actor is live in `r3` at the call.
    if platform::in_frame(crate::platform::rel(0x80A0_1690u32), || clampy_any_player_in_bg_press_80a01690(actor)) != 0 || akoya.stop_flag() != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A85C))));
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let mut status = platform::in_frame(crate::platform::rel(0x80A0_1040u32), || clampy_probe_two_side_points_mask_80a01040(actor)) as u8;
    let input = call1(D_EN_EN_BG_CHECK, actor as u32);

    if input & 4 != 0 {
        let side = if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() >= read_f32(crate::platform::rel(ZERO)) { 2 } else { 1 };
        crate::game::layouts::DActor::at(actor as usize).set_facing(side);
        switch_state(actor, crate::platform::rel(STATE_ANGLE_DOWN));
        return;
    }

    if input & 1 != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(ZERO)));
        // "Wm_mr_sealandsmk_s" seed effect at the actor position.
        call5(M_EF_CREATE_EFFECT, crate::platform::rel(EFFECT_SEALANDSMK_S as u32), 0, body.pos().addr, 0, 0);
        if status == 3 || status == 0 {
            let count = akoya.bounce_count().wrapping_add(1);
            akoya.set_bounce_count(count);
            if (count as i32) < 3 {
                if count == 1 {
                    akoya.set_roll_step_index(0);
                    let direction = if ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16) < 1 {
                        1
                    } else {
                        0
                    };
                    akoya.set_roll_direction(direction);
                    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8B4))));
                } else {
                    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8B8))));
                }
            } else {
                akoya.set_bounce_count(0);
                switch_state(actor, crate::platform::rel(STATE_VIBRATION_MOVE));
            }
        } else {
            crate::game::layouts::DActor::at(actor as usize).set_facing(status);
            switch_state(actor, crate::platform::rel(STATE_ANGLE_DOWN));
        }
        return;
    }

    if akoya.bounce_count() != 0 {
        platform::in_frame(crate::platform::rel(0x80A0_1900u32), || clampy_step_roll_angle_table_80a01900(actor));
        return;
    }

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(ZERO)) {
        let spun = akoya.spin_angle().wrapping_add(0x200);
        akoya.set_spin_angle(spun);
        let hit = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;

        // observed: `sth` to r1+8, then `psq_l f1,0(r4),1,qr3`; GQR3 is
        // 0x00050005 (u16), so the halfword converts unsigned.
        let angle = spun as f32 as f64;
        // observed: the product is rounded back to `f32` before the call.
        let argument = (read_f32(crate::platform::rel(0x80B2_A8BC)) as f64 * angle) as f32;
        let wave = call1_f64_ret_f32(MATH_SIN_F_IDX, argument as f64) as f64;
        let amplitude = read_f32(crate::platform::rel(0x80B2_A8B4)) as f64 * wave;
        let speed = if hit == 0 {
            amplitude as f32 + read_f32(crate::platform::rel(0x80B2_A8C0))
        } else {
            amplitude as f32 - read_f32(crate::platform::rel(0x80B2_A8C0))
        };
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);

        // observed: `fVar4 < fVar3` indexes the two halfword tables, with
        // `fVar4 = DAT_80b2a854` (the rest speed).
        let index = usize::from(read_f32(crate::platform::rel(ZERO)) < speed);
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16)
            .wrapping_add(platform::read_u16(crate::platform::rel(0x80B2_A8AC) + index * 2) as i16);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
        if angle > 0x2FF || angle < -0x2FF {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((platform::read_u16(crate::platform::rel(0x80B2_A8B0) + index * 2)) as i16);
        }
    }
}

/// Runs the roll-angle stepper and switches to `0x80B6E698` when it finishes.
///
/// # Original
/// - Ghidra: `FUN_80a01d50` at `0x80A01D50` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01d50_FUN_80a01d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May switch the actor state.
///
/// # Safety
/// The actor and its class vtable must be valid.
///
/// # Confidence
/// medium - the guard and switch are literal; Ghidra prints no argument for
/// `0x80A01900`, but the actor is live in `r3` at the call.
pub unsafe fn da_en_akoya_execute_state_vibration_move(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80A0_1900u32), || clampy_step_roll_angle_table_80a01900(actor)) != 0 {
        switch_state(actor, crate::platform::rel(STATE_CLOSE_WAIT));
    }
}

/// Arms the `+0x900` state timer with the constant shell duration.
///
/// # Original
/// - Ghidra: `FUN_80a01da0` at `0x80A01DA0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01da0_FUN_80a01da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x900`.
///
/// # Safety
/// `actor` must be writable through `+0x900`.
///
/// # Confidence
/// medium - the store is literal; the export casts the `f32` constant at
/// `0x80B32DD0` to `int`, so the duration is stored as its truncated integer
/// value.
pub unsafe fn da_en_akoya_initialize_state_open_wait(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    // observed: `(int)DAT_80b32dd0` - a float->int conversion of the constant.
    akoya.set_state_timer(read_f32(crate::platform::rel(SHELL_DURATION_1)) as i32 as u32);
}

/// Ends the shell's open animation and switches to `0x80B6E658`.
///
/// `0x80169020` reports whether the `+0x5C4` clip is still running; when it
/// has, the actor changes state and the `+0x544` holder is advanced through its
/// vtable slot `+0x1C`.
///
/// # Original
/// - Ghidra: `FUN_80a01e40` at `0x80A01E40` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01e40_FUN_80a01e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May switch state and advances the animation holder.
///
/// # Safety
/// The clip holder and the class vtables must be valid.
///
/// # Confidence
/// high - the guard, switch and vtable slot are literal.
pub unsafe fn da_en_akoya_execute_state_close_before(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    if call1(FANM_IS_STOP, akoya.clip_addr()) != 0 {
        switch_state(actor, crate::platform::rel(STATE_CLOSE));
    }
    let vtable = platform::read_u32(akoya.body_addr() as usize) as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, akoya.body_addr());
}

/// Resets the shell's rocking state and plays its open sound.
///
/// Binds clip 1, clears the two mode bytes `+0x932`/`+0x934`, clears the four
/// per-player bytes through [`clampy_clear_bytes_93c_to_93f_80a00ab0`], and requests sound `0x205` at the
/// actor position.
///
/// # Original
/// - Ghidra: `FUN_80a01eb0` at `0x80A01EB0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01eb0_FUN_80a01eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-binds an animation, clears five bytes and issues a sound request.
///
/// # Safety
/// The actor, its animation holders and the sound manager must be valid.
///
/// # Confidence
/// high - the binder, the two byte stores and the sound id are literal.
pub unsafe fn da_en_akoya_initialize_state_close(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(crate::platform::rel(0x80A0_1600u32), || clampy_bind_shell_clip_by_index_80a01600(actor, 1));
    akoya.set_anim_window_flag(0);
    akoya.set_release_done(0);
    clampy_clear_bytes_93c_to_93f_80a00ab0(actor);

    let sound = platform::read_u32(DAT_80429D5C);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(SND_OBJCT_CMN_EMY_START_SOUND, sound, 0x205, point.as_ptr() as u32, 0);
}

/// Per-frame handler of the shell's closing phase.
///
/// The shell-open ramp at `+0x8F8` is decremented while the animation frame is
/// below `0x80B2A8C4`. Two frame windows toggle the `+0x932` flag and the
/// `+0x824` animation holder; `+0x8C8`, the "shell shut" window at `0x80B2A8C8`
/// runs [`clampy_disable_shell_children_80a012f0`] and raises `+0x934`. When the `+0x5C4` clip reports
/// completion the handler calls [`clampy_fade_out_or_advance_players_in_state_2_80a00b80`] and switches to `0x80B6E698`,
/// and the `+0x544` holder is always advanced last.
///
/// # Original
/// - Ghidra: `FUN_80a01f40` at `0x80A01F40` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01f40_FUN_80a01f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the ramp and two mode bytes, re-binds/releases animations and may
/// switch state.
///
/// # Safety
/// The actor, its animation holders and the class vtable must be valid.
///
/// # Confidence
/// medium - the frame windows are literal, but Ghidra removed an unreachable
/// block at `0x80A020B8` and the two `double` promotions come from GQR noise.
pub unsafe fn da_en_akoya_execute_state_close(actor: usize) {
    let act = DActor::at(actor);
    let akoya = DaEnAkoya::at(actor);
    let frame = call1_ret_f32(BANM_GET_FRAME, akoya.clip_addr()) as f64;
    let rest = read_f32(crate::platform::rel(ZERO));

    if frame <= read_f32(crate::platform::rel(0x80B2_A8C4)) as f64 {
        let ramp = akoya.open_ramp() - read_f32(crate::platform::rel(0x80B2_A8B4));
        akoya.set_open_ramp(ramp);
        if ramp <= rest {
            akoya.set_open_ramp(rest);
        }
    }

    // observed: `(double)(float)((double)DAT_80b2a888 + DAT_80b32ddc)` - the
    // window upper bound is a rounded float sum; the later test compares the
    // unrounded `double` sum, so both are kept.
    let late_bound = read_f32(crate::platform::rel(0x80B2_A888)) as f64 + read_f32(crate::platform::rel(0x80B3_2DDC)) as f64;
    let window = late_bound as f32 as f64;
    if frame < read_f32(crate::platform::rel(0x80B3_2DDC)) as f64 || window <= frame {
        if late_bound <= frame && akoya.anim_window_flag() != 0 {
            platform::in_frame(crate::platform::rel(0x80A0_0AF0u32), || clampy_hide_eaten_players_and_advance_slots_80a00af0(actor));
            akoya.set_anim_window_flag(0);
            call1(D_CC_RELEASE, act.cc().addr);
            call2_f64(D_BG_CTR_SET_OFS_Y1, read_f32(crate::platform::rel(0x80B2_A858)) as f64, akoya.mesh_addr());
        }
    } else {
        if akoya.anim_window_flag() == 0 {
            akoya.set_anim_window_flag(1);
            call1(D_CC_ENTRY, act.cc().addr);
        }
        platform::in_frame(crate::platform::rel(0x80A0_0AF0u32), || clampy_hide_eaten_players_and_advance_slots_80a00af0(actor));
    }

    if read_f32(crate::platform::rel(0x80B2_A8C8)) as f64 <= frame && akoya.release_done() == 0 {
        platform::in_frame(crate::platform::rel(0x80A0_12F0u32), || clampy_disable_shell_children_80a012f0(actor));
        akoya.set_release_done(1);
    }

    if call1(FANM_IS_STOP, akoya.clip_addr()) != 0 {
        // observed: the image passes `actor` in `r3` (`mr r3,r30` right before
        // the call); the callee declares no parameter in the export.
        platform::in_frame(crate::platform::rel(0x80A0_0B80u32), || clampy_fade_out_or_advance_players_in_state_2_80a00b80(actor));
        switch_state(actor, crate::platform::rel(STATE_CLOSE_WAIT));
    }
    let vtable = platform::read_u32(akoya.body_addr() as usize) as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, akoya.body_addr());
}

/// Arms the `+0x900` timer with the second shell duration and clears the flag.
///
/// If `+0x932` is set the `+0x148` animation holder is stopped first.
///
/// # Original
/// - Ghidra: `FUN_80a020e0` at `0x80A020E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a020e0_FUN_80a020e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x900` and `+0x932`, may stop an animation.
///
/// # Safety
/// `actor` must be writable through `+0x932`.
///
/// # Confidence
/// medium - the stores are literal; the duration constant at `0x80B32DD4` is
/// converted from `f32` to `int` by the original code.
pub unsafe fn da_en_akoya_initialize_state_close_wait(actor: usize) {
    let act = DActor::at(actor);
    let akoya = DaEnAkoya::at(actor);
    akoya.set_state_timer(read_f32(crate::platform::rel(SHELL_DURATION_2)) as i32 as u32);
    if akoya.anim_window_flag() != 0 {
        call1(D_CC_RELEASE, act.cc().addr);
    }
    akoya.set_anim_window_flag(0);
}

/// Unwinds the roll angle and counts the `+0x900` timer down.
///
/// The roll angle at `+0x104` is stepped towards zero with the direction table
/// at `0x80B2A8CC`, and the angle is snapped to `0` once `0x802DE514` reports
/// magnitude below `0x201`. The base carry step [`W71_FN_80A00D00`] then runs,
/// the timer at `+0x900` decrements, and reaching zero switches to
/// `0x80B6E6D8`.
///
/// # Original
/// - Ghidra: `FUN_80a02150` at `0x80A02150` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02150_FUN_80a02150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x104` and `+0x900`, runs the base carry step and may switch state.
///
/// # Safety
/// The actor and its class vtable must be valid; `0x80A00D00` must be callable.
///
/// # Confidence
/// medium - every branch is literal, but `0x80A00D00` is an untranslated
/// sibling and `0x802DE514` is an untranslated magnitude helper.
pub unsafe fn da_en_akoya_execute_state_close_wait(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) != 0 {
        let direction = usize::from(((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16) > 0);
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16 as i32)
            + (platform::read_u16(crate::platform::rel(0x80B2_A8CC) + direction * 2) as i16 as i32);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
        if (call1(ABS, angle as i16 as i32 as u32) as i32) <= 0x200 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
        }
    }

    call1(crate::platform::rel(W71_FN_80A00D00), actor as u32);

    if akoya.state_timer() != 0 {
        let next = akoya.state_timer() - 1;
        akoya.set_state_timer(next);
    }
    if akoya.state_timer() == 0 {
        switch_state(actor, crate::platform::rel(STATE_OPEN));
    }
}

/// Opens the shell: binds clip 0, plays `Wm_shellopen` and arms the two ramps.
///
/// The effect is spawned at `+0x8EC`. The four-word blocks at `+0x8C8` and
/// `+0x840` are initialised to the same four constants (rest, `0x80B2A8D0`,
/// `0x80B2A868`, `0x80B2A878`), the three mode bytes are cleared, `+0x904` is
/// zeroed and `+0x8FC` takes `0x80B2A858`.
///
/// # Original
/// - Ghidra: `FUN_80a02210` at `0x80A02210` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02210_FUN_80a02210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-binds an animation, spawns an effect and writes twelve words.
///
/// # Safety
/// The animation holders and the effect spawner must be valid.
///
/// # Confidence
/// high - every store and the effect name pointer are literal.
pub unsafe fn da_en_akoya_initialize_state_open(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    platform::in_frame(crate::platform::rel(0x80A0_1600u32), || clampy_bind_shell_clip_by_index_80a01600(actor, 0));
    // "Wm_shellopen" effect at `+0x8EC`.
    call5(M_EF_CREATE_EFFECT, crate::platform::rel(EFFECT_SHELLOPEN as u32), 0, (actor + DaEnAkoya::OFFSET_EFFECT_X) as u32, 0, 0);

    akoya.set_release_done(0);
    akoya.set_slots_cleared(0);
    akoya.set_anim_window_flag(0);

    let rest = platform::read_u32(crate::platform::rel(ZERO));
    let second = platform::read_u32(crate::platform::rel(0x80B2_A8D0));
    let third = platform::read_u32(crate::platform::rel(0x80B2_A868));
    let fourth = platform::read_u32(crate::platform::rel(0x80B2_A878));
    akoya.set_unk_8c8(rest);
    akoya.set_unk_8cc(second);
    akoya.set_unk_8d0(third);
    akoya.set_unk_8d4(fourth);
    akoya.set_unk_840(rest);
    akoya.set_unk_844(second);
    akoya.set_unk_848(third);
    akoya.set_unk_84c(fourth);

    akoya.set_sound_latch(0);
    akoya.set_unk_8fc(platform::read_u32(crate::platform::rel(0x80B2_A858)));
}

/// Main per-frame handler of the shell's open phase.
///
/// The routine ramps `+0x8F8` up to `0x80B2A85C` once the animation frame
/// passes `0x80B2A8D4`, runs three ascending frame windows, and drives the
/// `+0x824` clip plus the `+0x628` mesh. Window 2 copies the `+0x8C8` block
/// into `+0x840`; the last windows run the per-player clear helpers, release
/// the shell pair through [`clampy_reenable_shell_children_80a01450`], and switch to `0x80B6E5D8` when the
/// clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80a022d0` at `0x80A022D0` (608 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a022d0_FUN_80a022d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the ramp, the two parameter blocks and three mode bytes, issues one
/// sound request and may switch state.
///
/// # Safety
/// The actor, its animation holders and its class vtable must be valid.
///
/// # Confidence
/// medium - the six frame thresholds and all stores are literal; Ghidra
/// removed one unreachable block at `0x80A02510` and the `double` promotions
/// come from GQR noise.
pub unsafe fn da_en_akoya_execute_state_open(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    let frame = call1_ret_f32(BANM_GET_FRAME, akoya.clip_addr()) as f64;
    let one = read_f32(crate::platform::rel(0x80B2_A85C));

    if read_f32(crate::platform::rel(0x80B2_A8D4)) as f64 <= frame {
        let ramp = akoya.open_ramp() + read_f32(crate::platform::rel(0x80B2_A8D8));
        akoya.set_open_ramp(ramp);
        if one <= ramp {
            akoya.set_open_ramp(one);
        }
    }

    if read_f32(crate::platform::rel(0x80B2_A8DC)) as f64 <= frame
        && frame < read_f32(crate::platform::rel(0x80B2_A8E0)) as f64
        && akoya.anim_window_flag() == 0
    {
        call1(D_CC_ENTRY, akoya.anim_holder_addr());
        akoya.set_anim_window_flag(1);
    }

    if read_f32(crate::platform::rel(0x80B2_A8E0)) as f64 <= frame
        && frame < read_f32(crate::platform::rel(0x80B2_A8E4)) as f64
        && akoya.anim_window_flag() == 1
    {
        akoya.set_unk_8cc(platform::read_u32(crate::platform::rel(0x80B2_A8E8)));
        akoya.set_unk_8d4(platform::read_u32(crate::platform::rel(0x80B2_A8EC)));
        akoya.set_unk_840(akoya.unk_8c8());
        akoya.set_unk_844(platform::read_u32(crate::platform::rel(0x80B2_A8E8)));
        akoya.set_unk_848(akoya.unk_8d0());
        akoya.set_unk_84c(platform::read_u32(crate::platform::rel(0x80B2_A8EC)));
        akoya.set_anim_window_flag(2);
        call2_f64(D_BG_CTR_SET_OFS_Y1, read_f32(crate::platform::rel(EFFECT_X_OFFSET)) as f64, akoya.mesh_addr());
    }

    if read_f32(crate::platform::rel(0x80B2_A8E4)) as f64 <= frame && akoya.anim_window_flag() != 0 {
        call1(D_CC_RELEASE, akoya.anim_holder_addr());
        akoya.set_anim_window_flag(0);
    }

    if read_f32(crate::platform::rel(0x80B2_A8F0)) as f64 <= frame && akoya.sound_latch() == 0 {
        akoya.set_sound_latch(1);
        let sound = platform::read_u32(DAT_80429D5C);
        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
        call4(SND_OBJCT_CMN_EMY_START_SOUND, sound, 0x206, point.as_ptr() as u32, 0);
    }

    call1(crate::platform::rel(W71_FN_80A00D00), actor as u32);

    if read_f32(crate::platform::rel(0x80B3_2DE0)) as f64 <= frame && akoya.slots_cleared() == 0 {
        platform::in_frame(crate::platform::rel(0x80A0_0C10u32), || clampy_spit_out_players_in_state_3_80a00c10(actor));
        clampy_clear_bytes_93c_to_93f_80a00ab0(actor);
        clampy_clear_bytes_936_to_939_80a00a90(actor);
        clampy_clear_bytes_92e_to_931_80a00ad0(actor);
        akoya.set_slots_cleared(1);
    }

    if read_f32(crate::platform::rel(0x80B2_A8F4)) as f64 <= frame && akoya.release_done() == 0 {
        platform::in_frame(crate::platform::rel(0x80A0_1450u32), || clampy_reenable_shell_children_80a01450(actor));
        akoya.set_release_done(1);
    }

    if call1(FANM_IS_STOP, akoya.clip_addr()) != 0 {
        switch_state(actor, crate::platform::rel(STATE_OPEN_WAIT));
    }
    let vtable = platform::read_u32(akoya.body_addr() as usize) as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, akoya.body_addr());
}

/// Resets the shell to its rideable state.
///
/// Stops the `+0x628` mesh and the `+0x824` clip, drains the effect list through
/// [`clampy_delete_connected_child_list_80a015b0`], picks the launch speed from `0x80B2A8FC`/`0x80B2A8F8`
/// according to bit 1 of `+0x348`, and installs the `0x8006D090` controller on
/// `+0x728` with the three-word parameter block at `+0x818`.
///
/// # Original
/// - Ghidra: `FUN_80a02530` at `0x80A02530` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02530_FUN_80a02530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops two holds, drains a list, writes six fields and installs a controller.
///
/// # Safety
/// The actor, its holders and the controller must be valid.
///
/// # Confidence
/// high - every store, the side test and the controller arguments are literal.
pub unsafe fn da_en_akoya_initialize_state_angle_down(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    call1(D_BG_CTR_RELEASE, akoya.mesh_addr());
    call1(D_CC_RELEASE, akoya.anim_holder_addr());
    platform::in_frame(crate::platform::rel(0x80A0_15B0u32), || clampy_delete_connected_child_list_80a015b0(actor));

    let rest = platform::read_u32(crate::platform::rel(ZERO));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(rest));
    if crate::game::layouts::DActor::at(actor as usize).facing() & 2 == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8FC))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8F8))));
    }

    akoya.set_launch_latch(0);
    akoya.set_unk_81c(0x2_0000);
    akoya.set_unk_820(0);
    platform::write_u32(akoya.controller_params_addr() as usize, 0);
    call5(
        D_BC_SET,
        akoya.controller_addr(),
        actor as u32,
        0,
        0,
        akoya.controller_params_addr(),
    );
    akoya.set_bounce_latch(0);
}

/// One frame of the shell's launch ramp.
///
/// The yaw at `+0x104` is stepped towards the facing side by `0x60`, the
/// `+0x924` counter also advances by `0x60`, and past `0x1FFF` the routine arms
/// the launch speeds, rocks both angles through [`clampy_rock_angle_x_step_80a01760`] and
/// [`clampy_rock_angle_y_step_80a01830`], and inverts the forward speed on the first terrain contact
/// reported by `0x80072CB0`. Past `0x3FFF` the actor switches to
/// `0x80B6E758`.
///
/// # Original
/// - Ghidra: `FUN_80a02600` at `0x80A02600` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02600_FUN_80a02600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle, the two counters, the three speeds and `+0x914`, and may
/// switch state.
///
/// # Safety
/// The actor and its class vtable must be valid.
///
/// # Confidence
/// medium - every threshold and store is literal; `0x80072CB0` is an
/// untranslated contact query whose `bool` result is used to flip the speed.
pub unsafe fn da_en_akoya_execute_state_angle_down(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_EN_POS_MOVE, actor as u32);

    if crate::game::layouts::DActor::at(actor as usize).facing() & 2 == 0 {
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16 as i32) - 0x60;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
    } else {
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16 as i32) + 0x60;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
    }

    let timer = akoya.launch_counter().wrapping_add(0x60);
    akoya.set_launch_counter(timer);

    if timer > 0x1FFF {
        if akoya.launch_latch() == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(LAUNCH_UP))));
            if crate::game::layouts::DActor::at(actor as usize).facing() & 2 == 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8B4))));
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A900))));
            }
            akoya.set_launch_latch(1);
        }

        clampy_rock_angle_x_step_80a01760(actor, akoya.yaw_rock_phase() as u32, 0x80, 8);
        clampy_rock_angle_y_step_80a01830(actor, akoya.pitch_rock_phase() as u32, 0x10, 4);

        if akoya.bounce_latch() == 0
            && call2(D_BC_CHECK_WALL_ENM, akoya.controller_addr(), body.speed().addr) != 0
        {
            akoya.set_bounce_latch(1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    }

    if akoya.launch_counter() > 0x3FFF {
        switch_state(actor, crate::platform::rel(STATE_ANGLE_FALL_DOWN));
    }
}

/// Per-frame handler of the shell's ride phase.
///
/// Keeps the two rocking angles running, and on the first terrain contact from
/// `0x80072CB0` inverts the forward speed so the shell bounces back.
///
/// # Original
/// - Ghidra: `FUN_80a02760` at `0x80A02760` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02760_FUN_80a02760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the base actor update, may invert `+0xE8` and writes both rocking
/// angles.
///
/// # Safety
/// The actor and the contact query must be valid.
///
/// # Confidence
/// medium - the guard and both rocking calls are literal; the contact helper
/// `0x80072CB0` is untranslated.
pub unsafe fn da_en_akoya_execute_state_angle_fall_down(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_EN_POS_MOVE, actor as u32);
    if akoya.bounce_latch() == 0
        && call2(D_BC_CHECK_WALL_ENM, akoya.controller_addr(), body.speed().addr) != 0
    {
        akoya.set_bounce_latch(1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
    }
    clampy_rock_angle_x_step_80a01760(actor, akoya.yaw_rock_phase() as u32, 0x80, 8);
    clampy_rock_angle_y_step_80a01830(actor, akoya.pitch_rock_phase() as u32, 0x10, 4);
}


// ---------------------------------------------------------------------------
// 13a. Base-enemy framework (`0x80A00280..0x80A00EB0`).
// ---------------------------------------------------------------------------

/// Allocates and constructs the base enemy object (size `0x940`).
///
/// The constructor installs the class vtable `0x80B32E60` at `+0x060`, the
/// usual `+0x524` sub-object, two `0x80169CD0` owners at `+0x544`/`+0x584`,
/// the `0x80B330E0` holder at `+0x5C4`, a `0x803295D8`/`0x80329578` pair at
/// `+0x5FC`, an `0x8016A5E0` sub-object at `+0x608`, an animation object at
/// `+0x628` and two more embedded objects at `+0x728`/`+0x824`.
///
/// # Original
/// - Ghidra: `FUN_80a00280` at `0x80A00280` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00280_FUN_80a00280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates heap memory, runs the base constructors and writes the fields
/// listed above.
///
/// # Safety
/// Must run with the `main.dol` allocator and REL data mapped at the synthetic
/// addresses; the returned object is uninitialised apart from the written
/// fields.
///
/// # Confidence
/// high - the allocation size and every store are explicit; only the concrete
/// enemy class that reuses this base is not established.
pub unsafe fn da_en_akoya_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x940) as usize;
    let base_akoya = DaEnAkoya::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(VTABLE_SHELL as u32));
        call1(D_HEAP_ALLOCATOR_CT, base_akoya.unk_524_addr());
        base_akoya.set_model(0);
        call1(MDL_CT, base_akoya.body_addr());
        call1(MDL_CT, base_akoya.unk_584_addr());
        call1(FANM_CT, base_akoya.clip_addr());
        platform::write_u32(base_akoya.clip_addr() as usize, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(base_akoya.second_clip_addr() as usize, 0x8032_95D8);
        base_akoya.set_unk_600(0);
        base_akoya.set_unk_604(0);
        call1(M_ALLOCATOR_CT, base_akoya.unk_608_addr());
        platform::write_u32(base_akoya.second_clip_addr() as usize, 0x8032_9578);
        base_akoya.set_unk_624(0);
        call1(D_BG_CTR_CT, base_akoya.mesh_addr());
        call1(D_BC_CT, base_akoya.controller_addr());
        call1(D_CC_CT, base_akoya.anim_holder_addr());
    }
    base
}

/// Base-enemy state callback: releases the state and optionally runs the
/// second engine callback.
///
/// Calls `0x80168D80(state, 0)` whenever `state` is non-null and then calls
/// `0x802B9280(state)` only when `mode` is positive. The state pointer is
/// returned unchanged, matching the other callbacks in this module.
///
/// # Original
/// - Ghidra: `FUN_80a00360` at `0x80A00360` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00360_FUN_80a00360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks, the second only for a positive `mode`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard, call order and `> 0` test are explicit.
pub unsafe fn clampy_destroy_frame_anim_80a00360(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FANM_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Runs the `+0x544` sub-object's vtable `+0x14` slot.
///
/// Ghidra prints the virtual call with no arguments. As in
/// [`snake_block_call_vslot10_on_model_and_anims_80b04060`], the receiver is the sub-object itself, so it is passed in
/// `r3` explicitly. The handler always reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80a00690` at `0x80A00690` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00690_FUN_80a00690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One virtual call on `actor+0x544`.
///
/// # Safety
/// The `+0x544` holder must expose a valid vtable.
///
/// # Confidence
/// high - the slot and receiver are explicit; only the slot name is unknown.
pub unsafe fn da_en_akoya_draw(actor: usize) -> u32 {
    let akoya = DaEnAkoya::at(actor);
    let vtable = platform::read_u32(akoya.body_addr() as usize) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        akoya.body_addr(),
    );
    1
}

/// Base-enemy update helper: advances the animation, updates the `+0x824`
/// object and releases the four per-player effect slots.
///
/// # Original
/// - Ghidra: `FUN_80a006c0` at `0x80A006C0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a006c0_FUN_80a006c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Advances `+0x628`, updates `+0x824`, then calls [`clampy_spit_out_flagged_players_80a00c90`] which may
/// release up to four per-player effects.
///
/// # Safety
/// Both embedded objects and every player slot must be valid.
///
/// # Confidence
/// high - the two calls and the delegate call are explicit.
pub unsafe fn da_en_akoya_do_delete(actor: usize) -> u32 {
    let akoya = DaEnAkoya::at(actor);
    call1(D_BG_CTR_RELEASE, akoya.mesh_addr());
    call1(D_CC_RELEASE, akoya.anim_holder_addr());
    platform::in_frame(crate::platform::rel(0x80A0_0C90u32), || clampy_spit_out_flagged_players_80a00c90(actor));
    1
}

/// Base-enemy contact-damage responder.
///
/// The responder only acts when the other participant reports player state
/// `1` at `+0x38C` and the actor's `+0xEC` is below `0x80B2A854`. It asks the
/// other participant's vtable `+0x3D4` whether the hit is blocked; if not, it
/// applies damage through `0x80056370(other, actor, 2)`. When the hit is
/// blocked but `0x80070CB0(other+0x1EC)` reports contact, the actor's
/// `+0x90C` is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80a00710` at `0x80A00710` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00710_FUN_80a00710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the enemy that owns the responder.
/// * `other` - the participant that touched it.
///
/// # Side effects
/// May damage `other` or set `actor+0x90C`.
///
/// # Safety
/// `other` must be a live player object; the original reads `+0x38C` before
/// the null test, so a null `other` is not accepted.
///
/// # Confidence
/// high - the branch order and every call/store are explicit; the meaning of
/// `+0x90C` is inferred from its use as a one-shot flag.
pub unsafe fn clampy_contact_press_or_stop_flag_80a00710(actor: usize, other: usize) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    let other_obj = DActor::at(other);
    if other_obj.kind() == 1
        && other != 0
        && body.speed().y() < read_f32(crate::platform::rel(ZERO))
    {
        let blocked = call1(vmethod(other, VPTR, 0x3D4), other as u32);
        if blocked == 0 {
            call3(DA_PL_BASE_SET_BG_PRESS_REQ, other as u32, actor as u32, 2);
        } else if call1(D_BC_IS_FOOT, other_obj.bc().addr) != 0 {
            akoya.set_stop_flag(1);
        }
    }
}

/// Rebuilds the actor matrix from its position and angles, then snapshots two
/// animation matrices into `+0x8E0` and `+0x8EC`.
///
/// The position at `+0xAC..+0xB4` and the angles at `+0x100..+0x104` are
/// rotated through `0x80064AF0`, the matrix is built at `+0x7C`, and the
/// holder at `+0x544` receives it together with the vector at
/// `+0x464..+0x46C`. Two matrices (indices 6 and 5) are then read from the
/// holder; words 3, 7 and 11 of each are the translation components copied to
/// `+0x8E0..+0x8E8` and `+0x8EC..+0x8F4`.
///
/// # Original
/// - Ghidra: `FUN_80a00940` at `0x80A00940` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00940_FUN_80a00940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, commits it to `+0x544`, and writes six floats
/// for the two snapshots.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the stack matrix in Ghidra is a 12-word 3x4 matrix; words 3, 7 and
/// 11 correspond exactly to the three locals copied in the export.
pub unsafe fn clampy_commit_body_matrix_and_snapshot_nodes_80a00940(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    let en = DEn::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);

    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    call4_f64x3(
        PSMTX_TRANS,
        x as f64,
        y as f64,
        z as f64,
        body.matrix_addr(),
    );

    // observed: 0x8016EDD0 receives the middle angle, 0x8016ECB0 the first
    // and 0x8016EEF0 the third.
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, akoya.body_addr(), body.matrix_addr());
    let mut vector = crate::platform::GuestLocal::new( [
        en.boyo_scale().x().to_bits(),
        en.boyo_scale().y().to_bits(),
        en.boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        akoya.body_addr(),
        vector.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, akoya.body_addr(), 0);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        akoya.body_addr(),
        6,
        matrix.as_mut_ptr() as u32,
    );
    akoya.set_unk_8e0(matrix[3]);
    akoya.set_unk_8e4(matrix[7]);
    akoya.set_unk_8e8(matrix[11]);

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        akoya.body_addr(),
        5,
        matrix.as_mut_ptr() as u32,
    );
    akoya.set_effect_x(f32::from_bits(matrix[3]));
    akoya.set_effect_y(f32::from_bits(matrix[7]));
    akoya.set_unk_8f4(matrix[11]);
}

/// Clears the four per-player bytes at `+0x936..+0x939`.
///
/// The export writes the four bytes individually; the Rust keeps the four
/// stores rather than collapsing them into a word write.
///
/// # Original
/// - Ghidra: `FUN_80a00a90` at `0x80A00A90` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00a90_FUN_80a00a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - four explicit stores.
pub unsafe fn clampy_clear_bytes_936_to_939_80a00a90(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    akoya.set_unk_936(0);
    akoya.set_unk_937(0);
    akoya.set_unk_938(0);
    akoya.set_unk_939(0);
}

/// Clears the four per-player bytes at `+0x93C..+0x93F`.
///
/// # Original
/// - Ghidra: `FUN_80a00ab0` at `0x80A00AB0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00ab0_FUN_80a00ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - four explicit stores.
pub unsafe fn clampy_clear_bytes_93c_to_93f_80a00ab0(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    akoya.set_unk_93c(0);
    akoya.set_unk_93d(0);
    akoya.set_unk_93e(0);
    akoya.set_unk_93f(0);
}

/// Clears the four per-player bytes at `+0x92E..+0x931`.
///
/// # Original
/// - Ghidra: `FUN_80a00ad0` at `0x80A00AD0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00ad0_FUN_80a00ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - four explicit stores.
pub unsafe fn clampy_clear_bytes_92e_to_931_80a00ad0(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    akoya.set_unk_92e(0);
    akoya.set_unk_92f(0);
    akoya.set_unk_930(0);
    akoya.set_unk_931(0);
}

/// Advances slots in state `1` at `+0x93C` to state `2` and starts their
/// per-player effects.
///
/// For each of four player slots, a byte value of `1` becomes `2`; when the
/// player object exists, `0x8013E630()` and `0x8013E7C0(player)` are called.
///
/// # Original
/// - Ghidra: `FUN_80a00af0` at `0x80A00AF0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00af0_FUN_80a00af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes up to four state bytes and starts up to four effects.
///
/// # Safety
/// The actor and player table must be valid.
///
/// # Confidence
/// medium - the loop and calls are explicit; the exact effect is unknown, so
/// the slot roles are described by their state values only.
pub unsafe fn clampy_hide_eaten_players_and_advance_slots_80a00af0(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        let slot = actor + index + crate::game::layouts::DaEnAkoya::OFFSET_UNK_93C;
        if platform::read_u8(slot) == 1 {
            platform::write_u8(slot, 2);
            let player = call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize;
            if player != 0 {
                call1(D_AC_PY_SET_EAT_DIE_HIDE, player as u32);
                call1(D_AC_PY_SET_EAT_DIE_SCREAM_VOICE, player as u32);
            }
        }
        index += 1;
    }
}

/// Polls the four per-player slots at `+0x93C`.
///
/// A slot in state `2` whose player reports `+0x2A80 == 0` moves to state `3`
/// and sets `+0x92E`; otherwise the effect is released through `0x8013E6C0`
/// and the slot returns to `0`.
///
/// # Original
/// - Ghidra: `FUN_80a00b80` at `0x80A00B80` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00b80_FUN_80a00b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`FN_802DCD70`) and the
///   `_restgpr_26` epilogue call (`FN_802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` is the incoming object.
///
/// # Arguments
/// * `base` - the effect owner, incoming `r3`.
///
/// # Side effects
/// May release effects and writes the slot/flag bytes.
///
/// # Safety
/// `base` and every player object must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the `+0x2A80` flag and the slot states are
/// inferred from this loop only.
pub unsafe fn clampy_fade_out_or_advance_players_in_state_2_80a00b80(base: usize) {
    let mut index = 0usize;
    while index < 4 {
        let slot = base + index;
        if platform::read_u8(slot + DaEnAkoya::OFFSET_UNK_93C) == 2 {
            let player = call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize;
            let player_obj = DAcPy::at(player as usize);
            if player != 0 {
                if player_obj.unk_2a80() == 0 {
                    platform::write_u8(slot + DaEnAkoya::OFFSET_UNK_93C, 3);
                    platform::write_u8(slot + DaEnAkoya::OFFSET_UNK_92E, 1);
                } else {
                    call1(D_AC_PY_SET_EAT_DIE_FADE_OUT, player as u32);
                    platform::write_u8(slot + DaEnAkoya::OFFSET_UNK_93C, 0);
                }
            }
        }
        index += 1;
    }
}

/// Returns slots in state `3` at `+0x93C` to state `0` and releases their
/// effects.
///
/// # Original
/// - Ghidra: `FUN_80a00c10` at `0x80A00C10` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00c10_FUN_80a00c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes up to four state bytes and releases up to four effects.
///
/// # Safety
/// The actor and player table must be valid.
///
/// # Confidence
/// medium - the loop and calls are explicit; the state meaning is inferred
/// from the neighbouring loops.
pub unsafe fn clampy_spit_out_players_in_state_3_80a00c10(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        let slot = actor + index + crate::game::layouts::DaEnAkoya::OFFSET_UNK_93C;
        if platform::read_u8(slot) == 3 {
            platform::write_u8(slot, 0);
            let player = call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize;
            if player != 0 {
                call1(D_AC_PY_SET_EAT_DIE_SPIT_OUT, player as u32);
            }
        }
        index += 1;
    }
}

/// Releases every non-zero per-player effect slot.
///
/// # Original
/// - Ghidra: `FUN_80a00c90` at `0x80A00C90` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00c90_FUN_80a00c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Releases up to four effects; the slot bytes are not changed here.
///
/// # Safety
/// The actor and player table must be valid.
///
/// # Confidence
/// medium - the loop and call are explicit; the slot state is only tested for
/// non-zero.
pub unsafe fn clampy_spit_out_flagged_players_80a00c90(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        if crate::game::layouts::DaEnAkoya::at(actor).unk_93c_at_u8(index as usize) != 0 {
            let player = call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize;
            if player != 0 {
                call1(D_AC_PY_SET_EAT_DIE_SPIT_OUT, player as u32);
            }
        }
        index += 1;
    }
}

/// Binds the `shell_fish` model and its two clips to the base enemy.
///
/// The model is loaded as `g3d/shell_fish.brres` under the name `shell_fish`
/// (`0x80B32DFC`/`0x80B32DE4`). The body holder at `+0x544` receives
/// animation id `0x224`, the `close` clip (`0x80B32E08`) is bound at
/// `+0x5C4`, and the second clip is bound at `+0x5FC` through `0x80167420`.
/// The two blend calls use `0x80B2A85C` (first) and `0x80B2A854` (second).
///
/// # Original
/// - Ghidra: `FUN_80a00eb0` at `0x80A00EB0` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00eb0_FUN_80a00eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object whose model container is at `+4`.
///
/// # Side effects
/// Allocates the model, writes `+0x540`, `+0x5C4`, `+0x5FC`, and binds two
/// animation holders.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - the asset strings, holder offsets and binder call shapes are
/// explicit.
pub unsafe fn clampy_bind_shell_fish_model_and_clips_80a00eb0(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        akoya.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        // "shell_fish"
        crate::platform::rel(SHELL_MODEL_NAME as u32),
        // "g3d/shell_fish.brres"
        crate::platform::rel(SHELL_MODEL_PATH as u32),
    );
    akoya.set_model(model);

    let body = call2(RES_FILE_GET_RES_MDL, (actor + DaEnAkoya::OFFSET_MODEL) as u32, crate::platform::rel(SHELL_MODEL_NAME as u32));
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    call6(
        MDL_CREATE,
        akoya.body_addr(),
        body_slot.as_mut_ptr() as u32,
        akoya.unk_524_addr(),
        0x224,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, akoya.body_addr());

    // "close"
    let close = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnAkoya::OFFSET_MODEL) as u32, crate::platform::rel(CLIP_CLOSE as u32));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut close_slot = crate::platform::GuestLocal::new( [close]);
    call5(
        ANM_CHR_CREATE,
        akoya.clip_addr(),
        body_ref.as_mut_ptr() as u32,
        close_slot.as_mut_ptr() as u32,
        akoya.unk_524_addr(),
        0,
    );
    let mut close_ptr = crate::platform::GuestLocal::new( [close]);
    call4(
        ANM_CHR_SET_ANM,
        akoya.clip_addr(),
        akoya.body_addr(),
        close_ptr.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(0x80B2_A85C)) as f64,
        akoya.body_addr(),
        akoya.clip_addr(),
    );

    let clip = call2(RES_FILE_GET_RES_ANM_TEX_SRT, (actor + DaEnAkoya::OFFSET_MODEL) as u32, crate::platform::rel(SHELL_MODEL_NAME as u32));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call6(
        ANM_TEX_SRT_CREATE,
        akoya.second_clip_addr(),
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        akoya.unk_524_addr(),
        0,
        1,
    );
    let mut clip_ptr = crate::platform::GuestLocal::new( [clip]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        akoya.second_clip_addr(),
        akoya.body_addr(),
        clip_ptr.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(0x80B2_A85C)) as f64,
        akoya.body_addr(),
        akoya.second_clip_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        read_f32(crate::platform::rel(ZERO)) as f64,
        akoya.second_clip_addr(),
        0,
    );

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, akoya.unk_524_addr());
}

// ---------------------------------------------------------------------------
// 14a. Callback and helpers around the `bakubaku` model binder.
// ---------------------------------------------------------------------------

/// Generic `fState` callback: clears the state, then runs the second engine
/// callback when `mode` is positive.
///
/// The body is identical to the three callbacks translated in wave 11. The
/// export contains no state table that stores this address, so the owning
/// class is not recoverable; the address sits immediately before the
/// `0x528`-byte actor constructor at `0x80A032D0`.
///
/// # Original
/// - Ghidra: `FUN_80a03150` at `0x80A03150` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03150_FUN_80a03150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard, call order and `> 0` test are explicit.
pub unsafe fn s_f_state_id_da_en_akoya_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Probes two points beside the actor and returns the two-hit bit mask.
///
/// The export reads `x - 0x80B2A874`, probes the ground/height helper
/// `0x80070BA0`, and falls back to the equality helper `0x80070BF0` when the
/// first probe reports "no hit". The x coordinate is advanced by
/// `0x80B2A878` for the second probe, and the loop masks the accumulating bit
/// with `0x7F` before shifting, so at most the low two bits survive.
///
/// # Original
/// - Ghidra: `FUN_80a01040` at `0x80A01040` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01040_FUN_80a01040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: shell actor; x/y read from `+0xAC`/`+0xB0`.
///
/// # Returns
/// Bit 0 set when the first probe hit, bit 1 when the second probe hit.
///
/// # Side effects
/// None; both callees are pure queries.
///
/// # Safety
/// `actor` must be readable through `+0xB0` and both callees must be valid.
///
/// # Confidence
/// medium - the probe loop and constants are literal, but Ghidra's GQR noise
/// shows the two `f32` values were promoted to `double`; the callee roles are
/// inferred from the surrounding base-enemy probe code.
pub unsafe fn clampy_probe_two_side_points_mask_80a01040(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    // observed: `0x80B2A874` is subtracted from x once, `0x80B2A878` is the
    // per-step x increment.
    // observed: `fsubs` and `fadds`: x stays a single.
    let step = read_f32(crate::platform::rel(0x80B2_A878));
    let mut x = body.pos().x() - read_f32(crate::platform::rel(0x80B2_A874));
    let y = body.pos().y() as f64;

    let mut mask = 0u32;
    let mut bit = 1u32;
    let mut index = 0;
    while index < 2 {
        if call3_f64_f64(D_BC_GET_UNIT_TYPE, x as f64, y, 0) != 0 {
            mask |= bit;
        } else if call3_f64_f64(D_BC_GET_UNIT_KIND, x as f64, y, 0) != 0 {
            mask |= bit;
        }
        index += 1;
        x += step;
        bit = (bit & 0x7F) << 1;
    }
    mask
}

/// Spawns the shell actor selected by the owner's `+0x933` mode byte.
///
/// The owner is the incoming `actor` (`r3`, saved into `r27` by the
/// `_savegpr_27` prologue). Modes 1..4 pick one of two entry words
/// from the halfword table at `0x80B2A880`, patch the spawn flags
/// (`0x10000000` for mode 1, `0xF000007` for mode 3, `0xD` for mode 2) and
/// then stamp a mode-specific byte on the new actor. Mode 2 additionally
/// shifts x by `0x80B2A88C` and spawns the second half of the pair, whose
/// handle lands at `+0x8DC`.
///
/// # Original
/// - Ghidra: `FUN_80a01120` at `0x80A01120` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01120_FUN_80a01120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and both `0x802DCDC0`
///   exit calls; they are the `_savegpr_27`/`_restgpr_27` pair. The actor is
///   the incoming `r3`, read at `lbz r4,0x933(r3)` before the save.
///
/// # Arguments
/// - `actor`: the spawning enemy, which is also the owner whose `+0x933` mode
///   byte selects the variant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates one or two actors, writes `+0x8D8`/`+0x8DC` on the owner and
/// touches spawn-position and mode bytes on each spawned actor.
///
/// # Safety
/// The owner object, the spawn table and `0x80064680` must be valid; the
/// spawned actors must be writable through the cited offsets.
///
/// # Confidence
/// medium - every store and the three flag words are literal; the mode bytes
/// are named by their effect only, and the spawn table's contents were not
/// decoded.
pub unsafe fn clampy_spawn_content_by_mode_80a01120(actor: usize) {
    let owner = actor;
    let owner_act = DActor::at(owner as usize);
    let owner_akoya = DaEnAkoya::at(owner as usize);
    let mut mode = owner_akoya.spawn_mode();
    if mode == 0 {
        return;
    }

    // observed: the three floats at +0x8E0 are copied to the stack and used as
    // the spawn position; `mode` selects the per-mode nudges below.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        owner_akoya.unk_8e0(),
        owner_akoya.unk_8e4(),
        owner_akoya.unk_8e8(),
    ]);
    let mut flags = owner_akoya.spawn_flags();
    if mode == 1 {
        flags |= 0x1000_0000;
        let y = f32::from_bits(position[1]) + read_f32(crate::platform::rel(0x80B2_A878));
        position[1] = y.to_bits();
    } else if mode == 3 {
        flags = 0x0F00_0007;
    } else if mode == 2 {
        flags = 0xD;
        let x = f32::from_bits(position[0]) + read_f32(crate::platform::rel(0x80B2_A874));
        position[0] = x.to_bits();
        let y = f32::from_bits(position[1]) + read_f32(crate::platform::rel(0x80B2_A888));
        position[1] = y.to_bits();
    }

    let kind = platform::read_u16(crate::platform::rel(0x80B2_A880) + (mode as usize - 1) * 2);
    let spawned = call6(
        D_ACTOR_CONSTRUCT_80064680,
        kind as u32,
        owner as u32,
        flags,
        position.as_mut_ptr() as u32,
        0,
        owner_act.layer() as u32,
    ) as usize;
    let spawned_body = DBaseActor::at(spawned as usize);
    let spawned_content = DaEnAkoyaContent::at(spawned as usize);
    if spawned == 0 {
        return;
    }

    // observed: the mode byte is re-read after the spawn call.
    mode = owner_akoya.spawn_mode();
    owner_akoya.set_shell_handle(platform::read_u32(spawned));
    if mode == 1 {
        spawned_content.set_unk_6c6(1);
        if owner_act.layer() == 1 {
            // observed: the three position words are copied back unchanged
            // except for z, which is raised by `0x80B2A858`.
            // observed: the copy goes through the stack position (`r1 + 8`).
            let x = spawned_body.pos().x().to_bits();
            let y = spawned_body.pos().y().to_bits();
            let z = spawned_body.pos().z() + read_f32(crate::platform::rel(0x80B2_A858));
            position[0] = x;
            position[1] = y;
            position[2] = z.to_bits();
            spawned_body.pos().set_x(f32::from_bits(x));
            spawned_body.pos().set_y(f32::from_bits(y));
            spawned_body.pos().set_z(z);
        }
    } else if mode == 2 {
        spawned_content.set_unk_a9b(1);
        // observed: `(puVar5 + 0x2A6)` on an `undefined4 *` is byte offset
        // 0xA98, the second of the pair's two flag bytes.
        spawned_content.set_unk_a98(0);

        let x = f32::from_bits(position[0]) - read_f32(crate::platform::rel(0x80B2_A88C));
        position[0] = x.to_bits();
        let second = call6(
            D_ACTOR_CONSTRUCT_80064680,
            kind as u32,
            owner as u32,
            flags,
            position.as_mut_ptr() as u32,
            0,
            owner_act.layer() as u32,
        ) as usize;
        let second_content = DaEnAkoyaContent::at(second as usize);
        if second != 0 {
            owner_akoya.set_second_shell_handle(platform::read_u32(second));
            second_content.set_unk_a9b(1);
            second_content.set_unk_a98(1);
        }
    } else if mode == 3 {
        spawned_content.set_unk_e01(1);
    } else if mode == 4 {
        spawned_content.set_unk_8ae(1);
    }
}

/// Releases the shell actor recorded at `+0x8D8` and the optional second one.
///
/// The class `+0x933` byte selects which child flag is cleared before the child
/// is unlinked: `+0x6C5` for mode 1, `+0xA9A` for mode 2 (both handles),
/// `+0xE00` for mode 3 and `+0x8AD` for mode 4. A live child is resolved
/// through `0x80162D00`, and a null result clears the handle.
///
/// # Original
/// - Ghidra: `FUN_80a012f0` at `0x80A012F0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a012f0_FUN_80a012f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the class flags on the children and may zero `+0x8D8`/`+0x8DC`.
///
/// # Safety
/// Every resolved child must be writable at the cited offsets.
///
/// # Confidence
/// medium - the mode switch and flags are literal; `0x80162D00` is an
/// untranslated engine sibling whose handle-to-object role is inferred.
pub unsafe fn clampy_disable_shell_children_80a012f0(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let handle = akoya.shell_handle();
    if handle != 0 {
        let mode = akoya.spawn_mode();
        if mode == 1 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_6c5(1);
                call1(D_CC_RELEASE, DActor::at(child as usize).cc().addr);
            }
        } else if mode == 2 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_a9a(1);
            }
            let second = call1(F_MANAGER_SEARCH_BASE_BY_ID, akoya.second_shell_handle()) as usize;
            let second_content = DaEnAkoyaContent::at(second as usize);
            if second == 0 {
                akoya.set_second_shell_handle(0);
            } else {
                second_content.set_unk_a9a(1);
            }
        } else if mode == 3 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_e00(1);
                call1(D_CC_RELEASE, DActor::at(child as usize).cc().addr);
            }
        } else if mode == 4 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_8ad(1);
                call1(D_BG_CTR_RELEASE, DaEnAkoyaContent::at(child as usize).unk_754_addr());
            }
        }
    }
    if akoya.second_shell_handle() != 0 {
        // observed: Ghidra prints no argument, but the live handle is `+0x8DC`.
        let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, akoya.second_shell_handle()) as usize;
        if child == 0 {
            akoya.set_second_shell_handle(0);
        } else {
            DaEnAkoyaContent::at(child as usize).set_unk_a9a(1);
        }
    }
}

/// Re-enables the shell actor pair recorded at `+0x8D8`/`+0x8DC`.
///
/// This is the exact inverse of [`clampy_disable_shell_children_80a012f0`]: the same mode switch clears
/// the child flags (`+0x6C5`, `+0xA9A`, `+0xE00`, `+0x8AD`) and re-runs the
/// matching animation reset (`0x8008C330` or `0x8007F900`). The two bodies
/// differ only in the stored constants, which is why the lane keeps both.
///
/// # Original
/// - Ghidra: `FUN_80a01450` at `0x80A01450` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01450_FUN_80a01450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the class flags on the children and may zero the two handles.
///
/// # Safety
/// Every resolved child must be writable at the cited offsets.
///
/// # Confidence
/// medium - byte-identical shape to [`clampy_disable_shell_children_80a012f0`] with the constants
/// flipped; the engine sibling `0x80162D00` is untranslated.
pub unsafe fn clampy_reenable_shell_children_80a01450(actor: usize) {
    let akoya = DaEnAkoya::at(actor);
    let handle = akoya.shell_handle();
    if handle != 0 {
        let mode = akoya.spawn_mode();
        if mode == 1 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_6c5(0);
                call1(D_CC_ENTRY, DActor::at(child as usize).cc().addr);
            }
        } else if mode == 2 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_a9a(0);
            }
            let second = call1(F_MANAGER_SEARCH_BASE_BY_ID, akoya.second_shell_handle()) as usize;
            let second_content = DaEnAkoyaContent::at(second as usize);
            if second == 0 {
                akoya.set_second_shell_handle(0);
            } else {
                second_content.set_unk_a9a(0);
            }
        } else if mode == 3 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_e00(0);
                call1(D_CC_ENTRY, DActor::at(child as usize).cc().addr);
            }
        } else if mode == 4 {
            let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
            if child == 0 {
                akoya.set_shell_handle(0);
            } else {
                DaEnAkoyaContent::at(child as usize).set_unk_8ad(0);
                call1(D_BG_CTR_ENTRY, DaEnAkoyaContent::at(child as usize).unk_754_addr());
            }
        }
    }
    if akoya.second_shell_handle() != 0 {
        // observed: Ghidra prints no argument, but the live handle is `+0x8DC`.
        let child = call1(F_MANAGER_SEARCH_BASE_BY_ID, akoya.second_shell_handle()) as usize;
        if child == 0 {
            akoya.set_second_shell_handle(0);
        } else {
            DaEnAkoyaContent::at(child as usize).set_unk_a9a(0);
        }
    }
}

/// Drains the engine's effect list by freeing every node.
///
/// `0x801625B0` returns the list head, `0x80162510` frees one node and
/// `0x801625D0` returns the next node of the argument.
///
/// # Original
/// - Ghidra: `FUN_80a015b0` at `0x80A015B0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a015b0_FUN_80a015b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the list head is fetched from the engine.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Frees every node of the list.
///
/// # Safety
/// The engine list must be well formed; the export advances to the next node
/// *after* the free call, which is only sound if the engine keeps the link.
///
/// # Confidence
/// medium - the traversal and free are literal; the three `0x801625xx`
/// helpers are untranslated and their roles are inferred from the call shape.
pub unsafe fn clampy_delete_connected_child_list_80a015b0(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        // observed: the export frees the node before reading its successor.
        call1(F_BASE_DELETE_REQUEST, node as u32);
        node = call1(W71_FN_801625D0, node as u32) as usize;
    }
}

/// Binds one of the two shell clips to the actor's animation holder.
///
/// The clip name pointer comes from the four-entry table at `0x80B32E30`.
/// `0x8023A0B0` resolves it against the model holder at `+0x540`, and
/// `0x801651F0` attaches it to `+0x5C4` blended with the rate from the word
/// table at `0x80B2A890`. Both blend calls use `0x80B2A85C`.
///
/// # Original
/// - Ghidra: `FUN_80a01600` at `0x80A01600` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01600_FUN_80a01600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
/// - `index`: 0 selects the closed clip, 1 the open clip (from the evidence).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5C4` and advances the animation holder at `+0x544`.
///
/// # Safety
/// The model holder at `+0x540` must already exist; the tables must be
/// readable.
///
/// # Confidence
/// medium - the table indices and both binders are literal, but the clip
/// names themselves live in the data section and were not decoded.
pub unsafe fn clampy_bind_shell_clip_by_index_80a01600(actor: usize, index: usize) {
    let akoya = DaEnAkoya::at(actor);
    // observed: `PTR_DAT_80b32e30` is a four-entry array of clip-name pointers.
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnAkoya::OFFSET_MODEL) as u32,
        crate::game::layouts::AgTblClipNames::at(crate::platform::rel(CLIP_NAMES)).item_0(index),
    );
    let mut record = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        akoya.clip_addr(),
        akoya.body_addr(),
        record.as_mut_ptr() as u32,
        crate::game::layouts::AgTbl80b2a890::at(crate::platform::rel(0x80B2_A890)).item_0(index),
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(0x80B2_A85C)) as f64,
        akoya.body_addr(),
        akoya.clip_addr(),
    );
    call2_f64(BANM_SET_RATE, read_f32(crate::platform::rel(0x80B2_A85C)) as f64, akoya.clip_addr());
}

/// Reports whether any of the four players overlaps this actor.
///
/// The loop walks player indices 0..3 through `0x8005F900` and stops at the
/// first player that `0x800563C0` accepts. A null player slot is skipped.
///
/// # Original
/// - Ghidra: `FUN_80a01690` at `0x80A01690` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01690_FUN_80a01690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor passed to the overlap test.
///
/// # Returns
/// `1` when a player matches, `0` after all four slots were tried.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both engine helpers must be valid.
///
/// # Confidence
/// medium - the loop bounds and result values are literal; the overlap
/// predicate `0x800563C0` is an untranslated engine sibling.
pub unsafe fn clampy_any_player_in_bg_press_80a01690(actor: usize) -> u32 {
    let mut index = 0u32;
    while index <= 3 {
        let player = call1(DA_PY_MNG_GET_PLAYER, index) as usize;
        if player != 0 && call2(DA_PL_BASE_IS_BG_PRESS, player as u32, actor as u32) != 0 {
            return 1;
        }
        index += 1;
    }
    0
}

/// Rocks one angle axis back and forth by a step, clamped at both ends.
///
/// The routine keeps a signed step in `+0x928`, adds or subtracts it from the
/// yaw at `+0x100` depending on the phase byte `+0x93A`, and flips that phase
/// when the step has decayed to zero. `side == 0` uses the positive yaw limit
/// `0x4FF`, any other value the negative limit `-0x4FF`.
///
/// # Original
/// - Ghidra: `FUN_80a01760` at `0x80A01760` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01760_FUN_80a01760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor; angles at `+0x100`/`+0x928`.
/// - `side`: selects the yaw limit (`0` = positive).
/// - `limit`: upper clamp for the step.
/// - `step`: amount added to or removed from the step each frame.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`, `+0x928` and `+0x93A`.
///
/// # Safety
/// `actor` must be writable through `+0x93A`.
///
/// # Confidence
/// high - every branch, clamp and store is literal in the export.
pub unsafe fn clampy_rock_angle_x_step_80a01760(actor: usize, side: u32, limit: i32, step: i16) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    let mut step = step as i32;
    let mut clamp_back = false;
    if side == 0 {
        if (body.angle().x()) > 0x4FF {
            clamp_back = true;
        }
    } else if (body.angle().x()) < -0x4FF {
        clamp_back = true;
    }

    if clamp_back {
        step = (akoya.yaw_rock_step() as i16 as i32) - step;
        akoya.set_yaw_rock_step(step as u16);
        // observed: `extsh.` of the stored halfword before each test.
        if (step as i16 as i32) < 1 {
            akoya.set_yaw_rock_step(0);
        }
    } else {
        step = (akoya.yaw_rock_step() as i16 as i32) + step;
        akoya.set_yaw_rock_step(step as u16);
        if limit <= step as i16 as i32 {
            akoya.set_yaw_rock_step(limit as u16);
        }
    }

    if akoya.yaw_rock_phase() == 0 {
        let angle = (body.angle().x() as i32)
            + (akoya.yaw_rock_step() as i16 as i32);
        body.angle().set_x((angle) as i16);
        if akoya.yaw_rock_step() == 0 {
            akoya.set_yaw_rock_phase(1);
        }
    } else {
        let angle = (body.angle().x() as i32)
            - (akoya.yaw_rock_step() as i16 as i32);
        body.angle().set_x((angle) as i16);
        if akoya.yaw_rock_step() == 0 {
            akoya.set_yaw_rock_phase(0);
        }
    }
}

/// Rocks the pitch axis (`+0x102`) with the same shape as [`clampy_rock_angle_x_step_80a01760`].
///
/// The limits are `0x1FF`/`-0x1FF`, the phase byte is `+0x93B` and the step
/// accumulator is the halfword at `+0x92A`.
///
/// # Original
/// - Ghidra: `FUN_80a01830` at `0x80A01830` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01830_FUN_80a01830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
/// - `side`: selects the pitch limit (`0` = positive).
/// - `limit`: upper clamp for the step.
/// - `step`: amount added to or removed from the step each frame.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102`, `+0x92A` and `+0x93B`.
///
/// # Safety
/// `actor` must be writable through `+0x93B`.
///
/// # Confidence
/// high - every branch, clamp and store is literal in the export.
pub unsafe fn clampy_rock_angle_y_step_80a01830(actor: usize, side: u32, limit: i32, step: i16) {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    let mut step = step as i32;
    let mut clamp_back = false;
    if side == 0 {
        if (body.angle().y()) > 0x1FF {
            clamp_back = true;
        }
    } else if (body.angle().y()) < -0x1FF {
        clamp_back = true;
    }

    if clamp_back {
        step = (akoya.pitch_rock_step() as i16 as i32) - step;
        akoya.set_pitch_rock_step(step as u16);
        // observed: `extsh.` of the stored halfword before each test.
        if (step as i16 as i32) < 1 {
            akoya.set_pitch_rock_step(0);
        }
    } else {
        step = (akoya.pitch_rock_step() as i16 as i32) + step;
        akoya.set_pitch_rock_step(step as u16);
        if limit <= step as i16 as i32 {
            akoya.set_pitch_rock_step(limit as u16);
        }
    }

    if akoya.pitch_rock_phase() == 0 {
        let angle = (body.angle().y() as i32)
            + (akoya.pitch_rock_step() as i16 as i32);
        body.angle().set_y((angle) as i16);
        if akoya.pitch_rock_step() == 0 {
            akoya.set_pitch_rock_phase(1);
        }
    } else {
        let angle = (body.angle().y() as i32)
            - (akoya.pitch_rock_step() as i16 as i32);
        body.angle().set_y((angle) as i16);
        if akoya.pitch_rock_step() == 0 {
            akoya.set_pitch_rock_phase(0);
        }
    }
}

/// Steps the roll angle (`+0x104`) towards a target by an angle-step table.
///
/// `+0x92C` is the step index (0 or 1); `+0x92D` inverts the table sign.
/// `0x8015F4F0` is the engine's angle stepper and returns non-zero on arrival.
/// On arrival the index advances and the function reports completion once it
/// has passed 1.
///
/// # Original
/// - Ghidra: `FUN_80a01900` at `0x80A01900` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01900_FUN_80a01900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// `1` when both angle steps have completed, otherwise `0`.
///
/// # Side effects
/// Writes `+0x104`, `+0x92C` and `+0x92D`.
///
/// # Safety
/// `actor` must be writable through `+0x92D`.
///
/// # Confidence
/// medium - the loop bound, table index and result values are literal; the
/// angle-stepper role of `0x8015F4F0` is inferred from its call shape.
pub unsafe fn clampy_step_roll_angle_table_80a01900(actor: usize) -> u32 {
    let akoya = DaEnAkoya::at(actor);
    let body = DBaseActor::at(actor);
    let index = akoya.roll_step_index();
    if index >= 2 {
        return 1;
    }

    let mut angle = crate::platform::GuestLocal::at_frame(8, [(body.angle().z() as u16)]);
    let mut step = platform::read_u16(crate::platform::rel(0x80B2_A8A0) + index as usize * 2) as i16 as i32;
    if akoya.roll_direction() == 0 {
        step = (-step) as i16 as i32;
    }
    let arrived = call3(S_LIB_CHASE_ANGLE, angle.as_mut_ptr() as u32, step as u32, 0x40) != 0;

    let mut result = 0;
    if arrived {
        let next = akoya.roll_step_index().wrapping_add(1);
        akoya.set_roll_step_index(next);
        if next > 1 {
            result = 1;
        }
    }
    body.angle().set_z((angle[0]) as i16);
    result
}

/// `0x802DCBFC` forwarder with the three-register shuffle `(second, second,
/// first)` and the hidden `r12 = second + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80a03270` at `0x80A03270` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03270_FUN_80a03270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the state word, moved into `r5`.
/// - `second`: the object word, moved into `r3` and left in `r4`; its `+0x18`
///   word is the hidden `r12` this-adjust pointer.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both words must be valid for the target helper.
///
/// # Confidence
/// medium - the shuffle and the `addi r12, r5, 0x18` are literal; the hidden
/// `r12` is modelled by `interface_call`, which reads the embedded descriptor.
pub unsafe fn s_f_state_id_da_en_akoya_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second `0x802DCBFC` forwarder, byte-identical to [`s_f_state_id_da_en_akoya_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a032a0` at `0x80A032A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a032a0_FUN_80a032a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the state word.
/// - `second`: the object word; the hidden `r12` is `second + 0x18`.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both words must be valid for the target helper.
///
/// # Confidence
/// medium - the instruction sequence is identical to [`s_f_state_id_da_en_akoya_execute_state`].
pub unsafe fn s_f_state_id_da_en_akoya_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// 24-frame effect timer with a `24.0` x offset.
///
/// Same countdown polarity as [`kopone_tick_light_effect_timer_80ab1830`], but the effect x is
/// `24.0 + *(f32*)(this + 0x8EC)` and the layer argument is the literal `3`.
///
/// # Original
/// - Ghidra: `FUN_80a01700` at `0x80A01700` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01700_FUN_80a01700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x918` is the countdown, `+0x8EC`/`+0x8F0` the
///   effect position.
///
/// # Side effects
/// Writes `+0x918`, then tail-branches to `0x80078470` with
/// `f1 = 24.0 + *(f32*)(this+0x8EC)`, `f2 = *(f32*)(this+0x8F0)`,
/// `r3 = *(u32*)0x80429DD0`, `r4 = 3`, `r5 = 1`.
///
/// # Safety
/// The actor and the effect manager must be live.
///
/// # Confidence
/// high - the ten instructions are decoded from the ELF and agree with the
/// truncated export up to the `li r0,24` reload; the `3` layer is literal even
/// though other callers of `0x80078470` use `0`/`1`/`2`.
pub unsafe fn clampy_every_24_frames_call_80078470_80a01700(this: usize) {
    let akoya = DaEnAkoya::at(this);
    let timer = akoya.effect_timer();
    if timer != 0 {
        akoya.set_effect_timer(timer - 1);
    }
    if akoya.effect_timer() != 0 {
        return;
    }

    akoya.set_effect_timer(24);
    // observed: `lis r4,0x80B3` + `lfs -0x57A0(r4)` resolves to 0x80B2A860.
    let x = read_f32(crate::platform::rel(EFFECT_X_OFFSET)) + akoya.effect_x();
    let y = akoya.effect_y();
    let manager = platform::read_u32(PTR_80429DD0);
    let _ = w139_call5_f32x2(W139_FN_80078470, x, y, manager, 3, 1);
}

// --- 133b.1 `0x80A00D00` `daEnBuku_c` four-player carry ---------------------

/// Pulls each marked player two units toward the actor and snaps it on arrival.
///
/// The marker table is the four bytes at `+0x92E`: only slots holding `1` are
/// processed. For each one the player object from `0x8005F900(slot)` is pulled
/// along the normalised vector from the player's `x`/`y` to the actor's
/// `x`/`y + 17.0` (z component `0.0`) by `2.0` units. When both axis distances
/// to the target fall below `3.0`, the marker is cleared and the player is
/// snapped exactly onto `(x, y + 17.0, z of the actor)`; otherwise only `x`
/// and `y` are written and the player keeps its own `z`.
///
/// # Original
/// - Ghidra: `FUN_80a00d00` at `0x80A00D00` (424 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00d00_FUN_80a00d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrying actor; `+0x92E..0x931` the four carry markers,
///   `+0xAC`/`+0xB0`/`+0xB4` its position.
///
/// # Side effects
/// Writes the position of up to four player objects and clears their carry
/// markers. Constants come from `0x80B2A850` (`3.0`), `0x80B2A854` (`0.0`),
/// `0x80B2A86C` (`17.0`) and `0x80B2A870` (`2.0`).
///
/// # Safety
/// A marker of `1` must correspond to a live player slot: the retail body does
/// not null-check the result of `0x8005F900`.
///
/// # Confidence
/// medium - the loop, the normalise call, the `2.0` pull and the `3.0` snap
/// window are literal in the export; the four-byte marker table and the
/// `17.0` carry height are `// inferred:` roles from the caller.
pub unsafe fn clampy_pull_marked_players_to_actor_80a00d00(this: usize) {
    let body = DBaseActor::at(this);
    let snap = read_f32(crate::platform::rel(CARRY_SNAP));
    let carry = read_f32(crate::platform::rel(CARRY_HEIGHT));
    let step = read_f32(crate::platform::rel(CARRY_STEP));

    for slot in 0..4usize {
        if crate::game::layouts::DaEnAkoya::at(this).unk_92e_at_u8(slot) != 1 {
            continue;
        }
        let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
        let player_body = DBaseActor::at(player as usize);

        let mut direction = crate::platform::GuestLocal::new( [
            body.pos().x() - player_body.pos().x(),
            (body.pos().y() + carry) - player_body.pos().y(),
            read_f32(crate::platform::rel(ZERO)),
        ]);
        call1(0x8017_0A00, direction.as_mut_ptr() as u32);

        let next_x = player_body.pos().x() + step * direction[0];
        let next_y = player_body.pos().y() + step * direction[1];
        let target_y = body.pos().y() + carry;

        let (x, y, z) = if (body.pos().x() - next_x).abs() < snap
            && (target_y - next_y).abs() < snap
        {
            crate::game::layouts::DaEnAkoya::at(this).set_unk_92e_at_u8(slot, 0);
            (body.pos().x(), target_y, body.pos().z())
        } else {
            // observed: the pull arm leaves the player's z untouched.
            (next_x, next_y, player_body.pos().z())
        };

        player_body.pos().set_x(x);
        player_body.pos().set_y(y);
        player_body.pos().set_z(z);
    }
}
