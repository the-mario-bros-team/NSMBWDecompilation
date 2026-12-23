//! daEnHnswich_c: the switch enemy in src/enemies/hnswich.rs, built from the Wm_ko_switch model (variant 4) or the Wm_ob_switch model (other variants).
//! Characters that touch it set its contact latch and per-character flags through the contact handlers hnswich_contact_record_toucher_and_try_bg_press_80a77540, hnswich_contact_record_toucher_80a77680 and hnswich_contact_set_slot_flag_or_toucher_speed_y_80a77760.
//! States: Wait, PushReserve, PushOn (cue and course command), PushWait (press input), MvOff (move-off with exit timer), DelWait, TimerDel and Del.
//! Start at da_en_hnswich_execute_state_push_on (the pushed-on step) and da_en_hnswich_execute_state_mv_off (the move-off step); the model build is hnswich_step_switch_effect_start_80a78000 and the setup is hnswich_build_switch_model_and_anims_80a771d0.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl80B2DD0C, Tbl80B2DD88, Tbl80B2DDCC, Tbl80B4BEE8, Tbl80B4BF28, Tbl80B4BF68, Tbl80B4BFD8, Tbl80B4BFEC};
use crate::game::enemies::*;
use crate::game::layouts::{DaEnHnswich};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DActorMultiState, DBaseActor, DEn, FBase};

/// `daPyMng_c::getYoshi( int )`.
const DA_PY_MNG_GET_YOSHI: usize = 0x8005_FA60;
/// `dBg_ctr_c::set( dActor_c*, const sBgSetInfo*, unsigned char, unsigned char, mVec3_c* )`.
const D_BG_CTR_SET: usize = 0x8007_FB10;
/// `dPSwManager_c::checkMove( void )`.
const D_P_SW_MANAGER_CHECK_MOVE: usize = 0x800D_87D0;
/// `m3d::anmTexSrt_c::getFrameMax( long ) const`.
const ANM_TEX_SRT_GET_FRAME_MAX: usize = 0x8016_7B80;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = DAT_80B2DD70;
const F_NEG_0_1875: usize = DAT_80B2DDC4;
const F_8: usize = DAT_80B2DD74;
const F_1: usize = W146_F32_80B2DD0C;
const STATE_DEL_WAIT: usize = W146_STATE_80B72EE8;
const STATE_PUSH_WAIT: usize = W146_STATE_80B72F28;
const F_NEG_2: usize = 0x80B2_DD9C;
const STATE_PUSH_WAIT_2: u32 = 0x80B7_2F28;
const F_6: usize = DAT_80B2DDA8;
const F_1_2: usize = DAT_80B2DD80;
const F_NEG_2_2: usize = DAT_80B2DD9C;
const F_NEG_3: usize = DAT_80B2DDA0;
const F_2: usize = DAT_80B2DDA4;
const STATE_WAIT: u32 = W130_TOKEN_80B72E28;
const STATE_PUSH_WAIT_3: u32 = W130_TOKEN_80B72F28;
const F_0_2: usize = W132_DAT_80B2DCFC;
const F_16: usize = W132_DAT_80B2DD78;
const F_24: usize = W132_DAT_80B2DDB0;
const F_0_3: usize = W132_DAT_80B2DCEC;
const F_NEG_24: usize = W136_DAT_80B2DDAC;
const F_34: usize = W136_DAT_80B2DDB4;
const F_NEG_8: usize = W136_DAT_80B2DD84;


/// Arms the physics block when phys_armed is set: it sets the gravity, zeroes the speed, and runs
/// the collision setup. For every variant but 4 it then selects the lower clip pair through
/// hnswich_select_clip_set_by_upper_80a77420.
///
/// # Original
/// - Ghidra: `FUN_80a77ec0` at `0x80A77EC0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77ec0_FUN_80a77ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the arming word at `+0x888` and the variant at
///   `+0x88C`.
///
/// # Side effects
/// Writes `+0x114`, `+0xE8`, `+0xEC` and the physics block; may rebind the
/// variant animation.
///
/// # Safety
/// The `+0x1EC` physics object and the variant animation object must be valid.
///
/// # Confidence
/// high - every store and the guard are explicit; the `+0x114` role is
/// `// inferred:` as a vertical speed.
pub unsafe fn da_en_hnswich_initialize_state_wait(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let zero = ro_u32(F_0);

    if sw.phys_armed() != 0 {
        body.set_gravity(ro_f32(F_NEG_0_1875));
        body.speed().set_x(f32::from_bits(zero));
        body.speed().set_y(f32::from_bits(zero));
        call5(
            D_BC_SET,
            act.bc().addr,
            actor as u32,
            rel(DAT_80B2DD40) as u32,
            0,
            0,
        );
    }

    if sw.variant() != 4 {
        call2(rel(FN_80A77420), actor as u32, 0);
    }
}

/// Per-frame dispatcher. For variant 4 it steps the mat_anm holder first. Side 0 runs hnswich_if_touch_latch_change_state_else_clear_timer_80a77970
/// and, when phys_armed is set, the base update and a speed clear on contact. Side 1 runs
/// hnswich_if_latched_copy_id_switch_state_80a779b0.
///
/// # Original
/// - Ghidra: `FUN_80a77f50` at `0x80A77F50` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77f50_FUN_80a77f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the variant at `+0x874` and the model variant at
///   `+0x88C`.
///
/// # Side effects
/// Up to three virtual calls and one write to `+0xEC`.
///
/// # Safety
/// The `+0x544`, `+0x5E8` and `+0x1EC` objects must be valid.
///
/// # Confidence
/// medium - the branch tree is explicit; the `+0x5E8` virtual call is printed
/// without arguments, so the actor offset is passed by inference.
pub unsafe fn da_en_hnswich_execute_state_wait(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if sw.variant() == 4 {
        // inferred: the object at +0x5E8 is the receiver of vtable +0x14.
        let holder = sw.mat_anm() as usize;
        call1(
            platform::read_u32(holder + 0x14) as usize,
            (actor + 0x5E8) as u32,
        );
    }

    let variant = sw.side() as i32;
    if variant == 0 {
        hnswich_if_touch_latch_change_state_else_clear_timer_80a77970(actor);
        if sw.phys_armed() != 0 {
            call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
            call1(D_EN_POS_MOVE, actor as u32);
            if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
                body.speed().set_y(ro_f32(F_0));
            }
        }
    } else if variant == 1 {
        hnswich_if_latched_copy_id_switch_state_80a779b0(actor);
    }
}

/// Loads the switch model in two steps. The first step asks the effect object to create the
/// Wm_ko_switch model (variant 4) or the Wm_ob_switch model (other variants); the second step polls
/// that load until it finishes.
///
/// # Original
/// - Ghidra: `FUN_80a78000` at `0x80A78000` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78000_FUN_80a78000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the mode at `+0x864`, the model object at `+0x614`
///   and the side/variant words at `+0x874`/`+0x88C`.
///
/// # Side effects
/// Creates or polls one model and writes `+0x864`.
///
/// # Safety
/// The `+0x614` object's vtable and the model names must be valid.
///
/// # Confidence
/// high - both modes and all six arguments are explicit; the mode word's
/// meaning is `// inferred:` from the two-step pattern.
pub unsafe fn hnswich_step_switch_effect_start_80a78000(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let mode = sw.model_step();
    if mode == 2 {
        return;
    }

    let vtable = platform::read_u32(sw.effect_addr() as usize) as usize;
    if mode == 0 {
        let mut params = GuestLocal::new([0i16; 3]);
        if (sw.side() as i32) == 1 {
            params[2] = -0x8000;
        }
        let name = if sw.variant() == 4 {
            rel(STR_WM_KO_SWITCH)
        } else {
            rel(STR_WM_OB_SWITCH)
        };
        call6(
            platform::read_u32(vtable + vslot::M_EF_EFFECT_CREATE_EFFECT) as usize,
            sw.effect_addr(),
            name as u32,
            0,
            sw.unk_850_addr(),
            params.as_ptr() as u32,
            0,
        );
        sw.set_model_step(1);
    } else if mode == 1 {
        let mut params = GuestLocal::new([0i16; 3]);
        if (sw.side() as i32) == 1 {
            params[2] = -0x8000;
        }
        let ready = call4(
            platform::read_u32(vtable + vslot::M_EF_EFFECT_FOLLOW) as usize,
            sw.effect_addr(),
            sw.unk_850_addr(),
            params.as_ptr() as u32,
            0,
        );
        if ready == 0 {
            sw.set_model_step(2);
        }
    }
}

/// Spawns the Wm_en_burst_s effect at the switch position, raised by a fixed amount unless the side
/// is 1, with the depth set to a fixed value.
///
/// # Original
/// - Ghidra: `FUN_80a78140` at `0x80A78140` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78140_FUN_80a78140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the position at `+0xAC` and the variant at `+0x874`.
///
/// # Side effects
/// Spawns one effect.
///
/// # Safety
/// The effect manager must be initialised.
///
/// # Confidence
/// high - the position, the offset and the null scale are explicit.
pub unsafe fn hnswich_spawn_burst_effect_at_pos_80a78140(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let body = DBaseActor::at(actor);
    let x = body.pos().x().to_bits();
    let mut y = body.pos().y();
    if (sw.side() as i32) != 1 {
        y += ro_f32(F_8);
    }
    let position = GuestLocal::new([x, y.to_bits(), platform::read_u32(rel(DAT_80B2DDC8))]);
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_BURST_S) as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Starts the push-on state. It plays a switch sound (a different one for variant 4) at the actor,
/// runs the collision step hnswich_set_bg_box_top_by_side_and_bg_ctr_set_80a77bb0, clears latch_timer and model_step, and for variants 3 and 4
/// schedules a cue effect using effect_id.
///
/// # Original
/// - Ghidra: `FUN_80a78220` at `0x80A78220` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78220_FUN_80a78220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the variant at `+0x88C` and the side byte at
///   `+0x8A8`.
///
/// # Side effects
/// One sound request, one untranslated state write, two word clears and one
/// effect schedule.
///
/// # Safety
/// The sound manager, the `+0x614` object and the effect manager must be valid.
///
/// # Confidence
/// high - every branch and argument is explicit; the two `0x8042CC88` words
/// are read as `f32` like the sibling wave-15 call site.
pub unsafe fn da_en_hnswich_initialize_state_push_on(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let body = DBaseActor::at(actor);
    let sound = platform::read_u32(MAP_SOUND);
    let mut point = GuestLocal::new([0u32; 2]);

    if sw.variant() == 4 {
        call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
        call4(SND_OBJCT_CMN_MAP_START_SOUND, sound, 0x28B, point.as_ptr() as u32, 0);
    } else {
        call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
        call4(SND_OBJCT_CMN_MAP_START_SOUND, sound, 0x28A, point.as_ptr() as u32, 0);
    }

    call1(rel(FN_80A77BB0), actor as u32);
    sw.set_latch_timer(0);
    sw.set_model_step(0);

    let variant = sw.variant();
    if variant == 3 {
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            6,
            (sw.effect_id() as i8 as i32) as u32,
        );
    } else if variant == 4 {
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            7,
            (sw.effect_id() as i8 as i32) as u32,
        );
    }
}

/// Delete-wait state. It runs the base update and the clip step. When the timer is zero and the
/// clip has finished, it switches to Del for variants 3 and 4 or deletes the actor for other
/// variants, unless reserve_flag is set, in which case it switches to TimerDel.
///
/// # Original
/// - Ghidra: `FUN_80a785e0` at `0x80A785E0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a785e0_FUN_80a785e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the timer at `+0x500`, the flag at `+0x878` and the
///   variant at `+0x88C`.
///
/// # Side effects
/// Two virtual steps, one retirement or state change.
///
/// # Safety
/// The holders and the class vtable must be valid.
///
/// # Confidence
/// medium - the branch tree is explicit; the `(variant - 3) < 2` unsigned test
/// and the `0x80064D10` retirement are `// inferred:` from their shapes.
pub unsafe fn da_en_hnswich_execute_state_del_wait(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let en = DEn::at(actor);
    platform::in_frame(rel(0x80A7_79E0u32), || hnswich_move_if_side0_armed_and_zero_speed_y_on_foot_hit_80a779e0(actor));
    platform::in_frame(rel(0x80A7_7E60u32), || hnswich_step_model_and_tex_anm_80a77e60(actor));

    if en.timer_0() == 0
        && call1(FANM_IS_STOP, sw.clip_anm_addr()) != 0
    {
        if sw.reserve_flag() == 0 {
            let variant = sw.variant() as u32;
            if variant.wrapping_sub(3) < 2 {
                switch_state(actor, rel(DESC_80B72FE8));
            } else {
                call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
            }
        } else {
            switch_state(actor, rel(DESC_80B72FA8));
        }
    }
}

/// Hides the switch and releases its collider and bg_ctr.
///
/// # Original
/// - Ghidra: `FUN_80a786a0` at `0x80A786A0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a786a0_FUN_80a786a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the holders at `+0x148` and `+0x754`.
///
/// # Side effects
/// One byte clear and two holder resets.
///
/// # Safety
/// Both holders must be initialised.
///
/// # Confidence
/// high for the body - every store and call is explicit. `// unknown:` the
/// class that owns it: `+0x754` is initialised by the `daEnHimanBros_c`
/// constructor `0x80A76450`, so this may be a HimanBros cleanup rather than a
/// `switch`-model one.
pub unsafe fn da_en_hnswich_initialize_state_del(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    body.set_draw_enabled(false);
    call1(D_CC_RELEASE, act.cc().addr);
    call1(D_BG_CTR_RELEASE, sw.bg_ctr_addr());
}

/// Push-wait state. It runs the base update and the clip step. When the water/ground flag is clear,
/// it switches to MvOff once the move-check reports clear and the clip has finished. Otherwise it
/// checks the shared pad masks for the arm chosen by arm_sel; when input matches it plays the cue
/// and switches to MvOff.
///
/// # Original
/// - Ghidra: `FUN_80a787d0` at `0x80A787D0` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a787d0_FUN_80a787d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the masks at `+0x358`/`+0x35C`, the sound id
///   at `+0x89E` and the class vtable at `+0x60`.
///
/// # Side effects
/// Two virtual steps, one input/rumble helper call and one state switch.
///
/// # Safety
/// The class vtable and the global mask pair must be mapped.
///
/// # Confidence
/// medium - the branch tree and masks are explicit; the seven-argument
/// `0x800E41C0` role is `// inferred:` from its argument shape.
pub unsafe fn da_en_hnswich_execute_state_push_wait(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    platform::in_frame(rel(0x80A7_79E0u32), || hnswich_move_if_side0_armed_and_zero_speed_y_on_foot_hit_80a779e0(actor));
    platform::in_frame(rel(0x80A7_7E60u32), || hnswich_step_model_and_tex_anm_80a77e60(actor));

    if platform::read_u8(actor + 0x355) == 0 {
        if call1(D_P_SW_MANAGER_CHECK_MOVE, platform::read_u32(DAT_8042A000)) == 0
            && call1(FANM_IS_STOP, sw.clip_anm_addr()) != 0
        {
            switch_state(actor, rel(DESC_80B72F68));
        }
    } else if sw.arm_sel() == 0 {
        let masks = platform::read_u32(DAT_8042A078) as usize;
        let low_mask = platform::read_u32(masks);
        let high_mask = platform::read_u32(masks + 4);
        if (platform::read_u32(actor + 0x35C) & high_mask) == 0
            && (platform::read_u32(act.unk_358_addr() as usize) & low_mask) == 0
        {
            call7_u32(
                FN_800E41C0,
                masks as u32,
                (sw.sfx_id() & 0xFF) as u32,
                0,
                0,
                0,
                0,
                0,
            );
            switch_state(actor, rel(DESC_80B72F68));
        }
    } else {
        let masks = platform::read_u32(DAT_8042A078) as usize;
        let low_mask = platform::read_u32(masks);
        let high_mask = platform::read_u32(masks + 4);
        if (platform::read_u32(actor + 0x35C) & high_mask) != 0
            || (platform::read_u32(act.unk_358_addr() as usize) & low_mask) != 0
        {
            call7_u32(
                FN_800E41C0,
                masks as u32,
                (sw.sfx_id() & 0xFF) as u32,
                0,
                1,
                0,
                0,
                0,
            );
            switch_state(actor, rel(DESC_80B72F68));
        }
    }
}

/// Starts the move-off sequence. When timer_mode is zero it resets the collider and the
/// per-character flags, then plays the exit cue and the burst; for variant 4 it sets the tex_anm
/// play mode instead. Otherwise it loads exit_timer from a per-mode table.
///
/// # Original
/// - Ghidra: `FUN_80a78940` at `0x80A78940` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78940_FUN_80a78940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the mode at `+0x890`, the variant at
///   `+0x88C` and the timer at `+0x8A4`.
///
/// # Side effects
/// Resets one holder, writes five halfwords, and may play a sound, rebind an
/// animation and spawn an effect.
///
/// # Safety
/// The animation holders and the sound manager must be valid.
///
/// # Confidence
/// high - both branches and every store are explicit; the sound id and effect
/// helper are already established by the wave-16 block.
pub unsafe fn da_en_hnswich_initialize_state_mv_off(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if sw.timer_mode() == 0 {
        call1(D_CC_ENTRY, act.cc().addr);
        sw.set_unk_894(0);
        sw.set_unk_896(0);
        sw.set_unk_898(0);
        sw.set_unk_89a(0);
        sw.set_exit_timer(0);

        let sound = platform::read_u32(MAP_SOUND);
        if sw.variant() == 4 {
            sw.set_tex_play_mode(3);
            call3(ANM_TEX_SRT_SET_PLAY_MODE, sw.tex_anm_addr(), 3, 0);
        } else {
            let mut point = GuestLocal::new([0u32; 2]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
            call4(SND_OBJCT_CMN_MAP_START_SOUND, sound, 0x28C, point.as_ptr() as u32, 0);
            platform::in_frame(rel(0x80A7_7420u32), || hnswich_select_clip_set_by_upper_80a77420(actor, 1));
            platform::in_frame(rel(0x80A7_8140u32), || hnswich_spawn_burst_effect_at_pos_80a78140(actor));
        }
    } else {
        let index = sw.timer_mode() as usize;
        sw.set_exit_timer(Tbl80B2DDCC::at(rel(DAT_80B2DDCC)).arr_0(index));
    }
}

/// Ends the move-off state. It releases the collider, runs the emitter setup hnswich_write_box_and_bg_ctr_set_80a778f0, and calls
/// the bg_ctr entry unless entry_skip is set.
///
/// # Original
/// - Ghidra: `FUN_80a78a20` at `0x80A78A20` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78a20_FUN_80a78a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object being torn down.
///
/// # Side effects
/// Two holder resets and one conditional release.
///
/// # Safety
/// The holders and the cleanup target must be valid.
///
/// # Confidence
/// high - the guard and all three calls are explicit; `0x80A778F0` is kept by
/// address because its export ends in `halt_baddata()`.
pub unsafe fn da_en_hnswich_finalize_state_mv_off(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);
    call1(rel(FN_80A778F0), actor as u32);
    if sw.entry_skip() == 0 {
        call1(D_BG_CTR_ENTRY, sw.bg_ctr_addr());
    }
}

/// Move-off state step. It runs the base update and counts down exit_timer. At 1 it plays the exit
/// cue and the burst. At 0 it runs the clip step and, once the clip has finished and contact_flag
/// is clear, switches to Wait and sets layer_byte to 0xFF.
///
/// # Original
/// - Ghidra: `FUN_80a78a70` at `0x80A78A70` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78a70_FUN_80a78a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the timer at `+0x8A4`, the flag at `+0x89C`
///   and the class vtable at `+0x60`.
///
/// # Side effects
/// One countdown, at most one sound/effect pair, and one state switch.
///
/// # Safety
/// The animation holders and the class vtable must be valid.
///
/// # Confidence
/// high - the comma-expression in the export is kept as an unconditional
/// [`hnswich_call_virtual_3fc_on_flagged_slot_players_80a77820`] step guarded only by the timer test.
pub unsafe fn da_en_hnswich_execute_state_mv_off(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(rel(0x80A7_79E0u32), || hnswich_move_if_side0_armed_and_zero_speed_y_on_foot_hit_80a779e0(actor));

    if (sw.exit_timer() as i16) != 0 {
        let next = (sw.exit_timer() as i16).wrapping_sub(1);
        sw.set_exit_timer(next as u16);
    }

    if (sw.exit_timer() as i16) == 1 {
        if sw.entry_skip() == 0 {
            call1(D_CC_ENTRY, act.cc().addr);
        }
        sw.set_unk_894(0);
        sw.set_unk_896(0);
        sw.set_unk_898(0);
        sw.set_unk_89a(0);
        sw.set_exit_timer(0);

        let sound = platform::read_u32(MAP_SOUND);
        if sw.variant() == 4 {
            sw.set_tex_play_mode(3);
            call3(ANM_TEX_SRT_SET_PLAY_MODE, sw.tex_anm_addr(), 3, 0);
        } else {
            let mut point = GuestLocal::new([0u32; 2]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
            call4(SND_OBJCT_CMN_MAP_START_SOUND, sound, 0x28C, point.as_ptr() as u32, 0);
            platform::in_frame(rel(0x80A7_7420u32), || hnswich_select_clip_set_by_upper_80a77420(actor, 1));
            platform::in_frame(rel(0x80A7_8140u32), || hnswich_spawn_burst_effect_at_pos_80a78140(actor));
        }
    }

    if (sw.exit_timer() as i16) == 0 {
        platform::in_frame(rel(0x80A7_7820u32), || hnswich_call_virtual_3fc_on_flagged_slot_players_80a77820(actor));
        if sw.contact_flag() == 0 {
            platform::in_frame(rel(0x80A7_7E60u32), || hnswich_step_model_and_tex_anm_80a77e60(actor));
            if call1(FANM_IS_STOP, sw.clip_anm_addr()) != 0 {
                if sw.variant() == 4 {
                    sw.set_tex_play_mode(1);
                    call3(ANM_TEX_SRT_SET_PLAY_MODE, sw.tex_anm_addr(), 1, 0);
                }
                sw.set_layer_byte(0xFF);
                switch_state(actor, rel(DESC_80B72E28));
            }
        }
    }
}

/// Hides the switch and releases its collider and bg_ctr, the same as da_en_hnswich_initialize_state_del.
///
/// # Original
/// - Ghidra: `FUN_80a78700` at `0x80A78700` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78700_FUN_80a78700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Hnswich actor; `+0x148` is the collision area and `+0x754` the
///   list link.
///
/// # Side effects
/// `write_u8(+0x124, 0)`, `0x8008C380(this + 0x148)` and
/// `0x8007F950(this + 0x754)`.
///
/// # Safety
/// The actor, its collision area and the list node must be valid.
///
/// # Confidence
/// high - the four stores/arguments and both calls are literal; the sixteen
/// words are identical to the already translated [`da_en_hnswich_initialize_state_del`] apart from the
/// two `bl` displacements.
pub unsafe fn da_en_hnswich_initialize_state_timer_del(this: usize) {
    let sw = DaEnHnswich::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed: the original keeps a second entry even though the body is a copy
    // of 0x80A786A0; the repo convention is one Rust body per entry.
    body.set_draw_enabled(false);
    call1(D_CC_RELEASE, act.cc().addr);
    call1(D_BG_CTR_RELEASE, sw.bg_ctr_addr());
}

// --- 128c.10 `0x80A78350` `daEnHnswich_c` switch/course command --------------

/// Pushed-on state. Once the clip reaches its frame it sends the course command for course_mode
/// (using armed times 10), writes the layer byte to the shared layer slot, and plays the cue unless
/// it is suppressed. It then switches to DelWait when armed or reserve_flag is zero, and to
/// PushWait otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a78350` at `0x80A78350` (616 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78350_FUN_80a78350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnHnswich_c` actor; `+0x88C` the threshold index, `+0x884`
///   the command mode, `+0x87C`/`+0x880` the slot and direction, `+0x878` the
///   reserve flag, `+0x355` the layer flag, `+0x8A6` the layer byte, `+0x89E`
///   the effect id, `+0x85C`/`+0x86C` the two command words, `+0x844`/`+0x848`
///   the layer-effect floats.
///
/// # Side effects
/// Two step calls, one layer effect, up to three course commands, one sound cue
/// and one state switch.
///
/// # Safety
/// The class vtable and the four `main.dol` manager objects must be live.
///
/// # Confidence
/// high - every mode arm, both suppression tests and the two descriptors are
/// literal; `0x800B1100` is called with the same five-word shape as
/// [`execute_state_akoya_link_wait`].
pub unsafe fn da_en_hnswich_execute_state_push_on(this: usize) {
    let sw = DaEnHnswich::at(this);
    platform::in_frame(rel(0x80A7_79E0u32), || hnswich_move_if_side0_armed_and_zero_speed_y_on_foot_hit_80a779e0(this));
    platform::in_frame(rel(0x80A7_7E60u32), || hnswich_step_model_and_tex_anm_80a77e60(this));

    let frame = call1_ret_f32(BANM_GET_FRAME, sw.clip_anm_addr());
    let variant = sw.variant();
    if !(frame >= read_f32(rel(F_1) + variant as usize * 4)) {
        return;
    }

    let mut cue = false;

    if sw.reserve_flag() == 0 {
        call5_f64x2(
            FN_800B1100,
            sw.layer_fx_1() as f64,
            sw.layer_fx_2() as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
            1,
        );
    }

    let mode = sw.course_mode();
    if mode != 0 {
        cue = true;
        let value = ((sw.armed() as i32) * 10) as u32;
        if mode == 1 {
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 0, value);
        } else if mode == 2 {
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 1, value);
        } else if mode == 3 {
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 0, value);
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 1, value);
        }
    }

    if platform::read_u8(this + 0x355) != 0 {
        platform::write_u8(
            platform::read_u32(DAT_8042A078) as usize + 0x6C8,
            sw.layer_byte(),
        );
        let direction = if sw.arm_sel() == 0 { 1 } else { 0 };
        platform::call7(
            FN_800E41C0,
            platform::read_u32(DAT_8042A078),
            (sw.sfx_id() & 0xFF) as u32,
            sw.armed() & 0xFF,
            direction,
            0,
            sw.cmd_word_a(),
            sw.cmd_word_b(),
        );
        if (sw.armed() as i32) != 0 {
            cue = true;
        }
    }

    if (sw.cmd_word_b() as i32) != 0 {
        cue = false;
    }
    if platform::read_u32(W146_DAT_80429F80) & 8 != 0 {
        cue = false;
    }
    if cue {
        call2(
            W146_FN_8019BC50,
            platform::read_u32(W146_DAT_8042A4A8),
            8,
        );
    }

    if (sw.armed() as i32) == 0 {
        switch_state(this, rel(STATE_DEL_WAIT));
    } else if sw.reserve_flag() == 0 {
        switch_state(this, rel(STATE_DEL_WAIT));
    } else {
        switch_state(this, rel(STATE_PUSH_WAIT));
    }
}


// ===========================================================================
// 5. Contact damage
// ===========================================================================

/// Contact handler for the switch. When the touching actor is in state 1 or 2, it records the
/// character id in touch_id and layer_byte, sets char_kind and the touch latch, and, for side 1,
/// sets the other actor's speed and calls the damage helper when the sub-object test passes.
///
/// # Original
/// - Ghidra: `FUN_80a77540` at `0x80A77540` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77540_FUN_80a77540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` Ã¢-- enemy actor receiving the character-id bookkeeping.
/// * `other` Ã¢-- actor that touched it (player states 1 and 2 only).
///
/// # Side effects
/// Writes seven fields on `owner`, one speed field on `other`, and may call
/// the damage helper `0x80056370`.
///
/// # Safety
/// Both actors must be valid and their vtables/sub-objects mapped. The
/// `+0x8A9 + id` write assumes `id` is a small non-negative index (observed
/// range 0..2 after the `-1` -> 0 normalisation).
///
/// # Confidence
/// medium - the field flow and damage call are explicit; the class identity
/// and the exact meaning of the `+0x8A0` block are inferred.
pub unsafe fn hnswich_contact_record_toucher_and_try_bg_press_80a77540(owner: usize, other: usize) {
    let sw = DaEnHnswich::at(owner);
    let multi = DActorMultiState::at(owner);
    let state = DActor::at(other).kind();
    if state == 1 || state == 2 {
        let other_vtable = platform::read_u32(other + DActor::OFFSET_VPTR) as usize;
        let get_id = platform::read_u32(other_vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
        let id_ptr = call1(get_id, other as u32) as usize;
        let mut id = platform::read_u8(id_ptr) as i8;
        if id == -1 {
            id = 0;
        }

        // observed: the original re-reads the vtable pointer here rather than
        // reusing the one loaded for the id query.
        let other_vtable2 = platform::read_u32(other + DActor::OFFSET_VPTR) as usize;
        let get_mode = platform::read_u32(other_vtable2 + vslot::DA_PL_BASE_IS_ITEM_KINOPIO) as usize;
        let mode = call1(get_mode, other as u32);

        if mode == 0 {
            sw.set_layer_byte(id as u8);
        } else {
            sw.set_layer_byte(0);
        }
        sw.set_touch_id(id as u8);
        // observed: signed character index; -1 was normalised to 0 above.
        let flag_index = owner
            .wrapping_add(0x8A9)
            .wrapping_add(id as isize as usize);
        platform::write_u8(flag_index, if state == 2 { 1 } else { 0 });
        sw.set_touch_latch(1);

        if sw.side() == 1 {
            DBaseActor::at(other).speed().set_y(ro_f32(F_NEG_2));

            let sub_vtable = platform::read_u32(multi.state_mgr_addr() as usize) as usize;
            let get_sub = platform::read_u32(sub_vtable + 0x28) as usize;
            let sub = call1(get_sub, multi.state_mgr_addr()) as usize;

            let sub_vtable2 = platform::read_u32(sub) as usize;
            let test = platform::read_u32(sub_vtable2 + 0x14) as usize;
            let result = call2(test, sub as u32, rel(STATE_PUSH_WAIT_2));
            if result != 0 {
                call3(DA_PL_BASE_SET_BG_PRESS_REQ, other as u32, owner as u32, 2);
            }
        }
    }
}

/// Allocates and initialises one actor of this size: it runs the base constructor, sets the vtable
/// word, and constructs the heap allocator, the model and animation holders, the effect and the
/// bg_ctr. Returns zero if the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a76450` at `0x80A76450` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76450_FUN_80a76450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnHimanBros_c` state table.
pub unsafe fn alloc_himan_bros_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x8B0) as usize;
    let sw = DaEnHnswich::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(0x80B4_C090));
        call1(D_HEAP_ALLOCATOR_CT, sw.heap_addr());
        platform::write_u32(sw.res_file_addr() as usize, 0);
        call1(MDL_CT, sw.switch_mdl_addr());
        call1(FANM_CT, sw.clip_anm_addr());
        platform::write_u32(sw.clip_anm_addr() as usize, rel(0x80B3_30E0));
        platform::write_u32(sw.tex_anm_addr() as usize, 0x8032_95D8);
        sw.set_unk_5c0(0);
        sw.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, (actor + 0x5C8) as u32);
        platform::write_u32(sw.tex_anm_addr() as usize, 0x8032_9578);
        sw.set_unk_5e4(0);
        sw.set_mat_anm(0x8032_95D8);
        sw.set_unk_5ec(0);
        sw.set_unk_5f0(0);
        call1(M_ALLOCATOR_CT, (actor + 0x5F4) as u32);
        sw.set_mat_anm(0x8032_9518);
        sw.set_unk_610(0);
        call1(EFFECT_CT, sw.effect_addr());
        platform::write_u32(sw.effect_addr() as usize, rel(0x80B4_C310));
        call1(D_BG_CTR_CT, sw.bg_ctr_addr());
    }
    actor
}

// ---------------------------------------------------------------------------
// 18c. `switch`-model object handlers (`0x80A77820..0x80A786A0`)
// ---------------------------------------------------------------------------
//
// The class's state table is absent from the export, so its descriptors keep
// `DESC_` names. The per-object variant word is `+0x88C` (0..4); variant 4
// uses the `_ko` model and every other variant the `_ob` model.

/// Releases the four per-character effects. For each slot whose char_kind is not empty and whose
/// slot flag is set, it fetches the player or the second character and calls its blend slot with
/// fixed rates.
///
/// # Original
/// - Ghidra: `FUN_80a77820` at `0x80A77820` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77820_FUN_80a77820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose per-slot bytes are `+0x8A9..+0x8AC` and flags are
///   `+0x894..+0x89A`.
///
/// # Side effects
/// Four player lookups and up to four virtual blend calls.
///
/// # Safety
/// The player table and each fetched player's vtable must be valid.
///
/// # Confidence
/// medium - the loop is complete; the `0x802DCD74` return value is the hidden
/// actor argument and the blend slot's role is inferred.
pub unsafe fn hnswich_call_virtual_3fc_on_flagged_slot_players_80a77820(actor: usize) {
    let mut slot = 0usize;
    while slot < 4 {
        let kind = platform::read_u8(actor + 0x8A9 + slot);

        if kind != 0xFF && platform::read_u16(actor + 0x894 + slot * 2) != 0 {
            let player = if kind == 0 {
                call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize
            } else {
                call1(DA_PY_MNG_GET_YOSHI, slot as u32) as usize
            };
            let vtable = platform::read_u32(player + 0x60) as usize;
            call6_f64x2(
                platform::read_u32(vtable + 0x3FC) as usize,
                ro_f32(F_6) as f64,
                ro_f32(F_0) as f64,
                player as u32,
                1,
                0,
                0,
            );
        }

        slot += 1;
    }
    // observed: the epilogue save fragment 0x802DCDC0 is not a real call.
}

/// Latch step. When touch_latch is set it copies touch_id into effect_id and switches to
/// PushReserve. Otherwise it clears latch_timer.
///
/// # Original
/// - Ghidra: `FUN_80a77970` at `0x80A77970` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77970_FUN_80a77970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the latch at `+0x8A0`, the source byte at `+0x8A7`
///   and the timer at `+0x8A2`.
///
/// # Side effects
/// Writes `+0x8A8` or `+0x8A2`; may switch state.
///
/// # Safety
/// The class vtable must be valid.
///
/// # Confidence
/// medium - the body is complete, but the export warns that it could not
/// recover a jump table at `0x80A77998`; the visible indirect call is treated
/// as the state switch, which matches the sibling at [`hnswich_if_latched_copy_id_switch_state_80a779b0`].
pub unsafe fn hnswich_if_touch_latch_change_state_else_clear_timer_80a77970(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    if sw.touch_latch() != 0 {
        sw.set_effect_id(sw.touch_id());
        switch_state(actor, rel(DESC_80B72E68));
        return;
    }
    sw.set_latch_timer(0);
}

/// Latch step without the timer clear. When touch_latch is set it copies touch_id into effect_id
/// and switches to PushOn.
///
/// # Original
/// - Ghidra: `FUN_80a779b0` at `0x80A779B0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a779b0_FUN_80a779b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the latch at `+0x8A0` and the source byte at
///   `+0x8A7`.
///
/// # Side effects
/// Writes `+0x8A8`; may switch state.
///
/// # Safety
/// The class vtable must be valid.
///
/// # Confidence
/// medium - same unrecovered-jump-table warning as [`hnswich_if_touch_latch_change_state_else_clear_timer_80a77970`].
pub unsafe fn hnswich_if_latched_copy_id_switch_state_80a779b0(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    if sw.touch_latch() == 0 {
        return;
    }
    sw.set_effect_id(sw.touch_id());
    switch_state(actor, rel(DESC_80B72EA8));
}

/// Base update for side 0 when phys_armed is set. It steps the base update and the speed step, and
/// when the collision probe reports contact it clears the vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80a779e0` at `0x80A779E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a779e0_FUN_80a779e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the variant at `+0x874` and the arming word at
///   `+0x888`.
///
/// # Side effects
/// May write `+0xEC`.
///
/// # Safety
/// The `+0x1EC` physics object must be valid.
///
/// # Confidence
/// medium - complete flow; `0x8006CDE0` is printed without its actor argument
/// here, so r3 is assumed to still hold the actor (as at the other call
/// sites).
pub unsafe fn hnswich_move_if_side0_armed_and_zero_speed_y_on_foot_hit_80a779e0(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if (sw.side() as i32) == 0 && sw.phys_armed() != 0 {
        // observed: the export prints no arguments; r3 still holds the actor.
        call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        call1(D_EN_POS_MOVE, actor as u32);
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            body.speed().set_y(ro_f32(F_0));
        }
    }
}

/// Steps the switch model's animation holder. For variants other than 4 it also steps the tex_anm
/// holder.
///
/// # Original
/// - Ghidra: `FUN_80a77e60` at `0x80A77E60` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77e60_FUN_80a77e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the two holders at `+0x544` and `+0x5BC`.
///
/// # Side effects
/// Two virtual steps.
///
/// # Safety
/// Both holders' vtables must be valid.
///
/// # Confidence
/// high - both calls and the variant guard are explicit.
pub unsafe fn hnswich_step_model_and_tex_anm_80a77e60(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    call1(vmethod(sw.switch_mdl_addr() as usize, 0, 0x1C), sw.switch_mdl_addr());

    if sw.variant() != 4 {
        call1(
            vmethod(sw.tex_anm_addr() as usize, 0, 0x14),
            sw.tex_anm_addr(),
        );
    }
}

/// Builds the switch model. It creates the heap, looks up the model, hatena and clip resources,
/// creates the model and the animations (the variant 4 mat_anm is made here too), commits them, and
/// adjusts the heap last.
///
/// # Original
/// - Ghidra: `FUN_80a771d0` at `0x80A771D0` (580 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a771d0_FUN_80a771d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the variant at `+0x88C`, the model holder at
///   `+0x524`, the animation holder at `+0x584` and the attack holder at
///   `+0x5E8`.
///
/// # Side effects
/// Resets and rebinds three animation holders and installs the model. Reads
/// three data pointer tables.
///
/// # Safety
/// Every pointer table entry must be a valid C string; the holders and the
/// model resource manager must be valid.
///
/// # Confidence
/// high - every lookup, branch and argument is explicit; the class label stays
/// `// inferred:` from the `switch` model names.
pub unsafe fn hnswich_build_switch_model_and_anims_80a771d0(actor: usize) {
    let sw = DaEnHnswich::at(actor);
    let variant = sw.variant() as usize;

    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        sw.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        Tbl80B4BEE8::at(rel(PTR_SWITCH_MODEL_80B4BEE8)).arr_0(variant),
        Tbl80B4BF28::at(rel(PTR_G3D_SWITCH_80B4BF28)).arr_0(variant),
    );
    platform::write_u32(sw.res_file_addr() as usize, model);

    let hatena = call2(
        RES_FILE_GET_RES_MDL,
        sw.res_file_addr(),
        Tbl80B4BF68::at(rel(PTR_SWITCH_HATENA_80B4BF68)).arr_0(variant),
    );

    let mut hatena_slot = GuestLocal::new([hatena]);
    call6(
        MDL_CREATE,
        sw.switch_mdl_addr(),
        hatena_slot.as_mut_ptr() as u32,
        sw.heap_addr(),
        Tbl80B2DD88::at(rel(DAT_80B2DD88)).arr_0(variant),
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, sw.switch_mdl_addr());

    let base_clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        sw.res_file_addr(),
        Tbl80B4BFD8::at(rel(PTR_DOWN_SWITCH_80B4BFD8)).arr_0(variant),
    );
    let mut base_slot = GuestLocal::new([base_clip]);
    let mut hatena_first = GuestLocal::new([hatena]);
    call5(
        ANM_CHR_CREATE,
        sw.clip_anm_addr(),
        hatena_first.as_mut_ptr() as u32,
        base_slot.as_mut_ptr() as u32,
        sw.heap_addr(),
        0,
    );

    if variant != 4 {
        let second_clip = call2(
            RES_FILE_GET_RES_ANM_TEX_SRT,
            sw.res_file_addr(),
            Tbl80B4BFEC::at(rel(PTR_DOWN_SWITCH_80B4BFEC)).arr_0(variant),
        );
        let mut second_slot = GuestLocal::new([second_clip]);
        let mut hatena_second = GuestLocal::new([hatena]);
        call6(
            ANM_TEX_SRT_CREATE,
            sw.tex_anm_addr(),
            hatena_second.as_mut_ptr() as u32,
            second_slot.as_mut_ptr() as u32,
            sw.heap_addr(),
            0,
            1,
        );
        let mut second_ref = GuestLocal::new([second_clip]);
        call5(
            ANM_TEX_SRT_SET_ANM,
            sw.tex_anm_addr(),
            sw.switch_mdl_addr(),
            second_ref.as_mut_ptr() as u32,
            0,
            1,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_1_2) as f64,
            sw.switch_mdl_addr(),
            sw.tex_anm_addr(),
        );
    }

    if variant == 4 {
        let attack_clip = call2(
            RES_FILE_GET_RES_ANM_CLR,
            sw.res_file_addr(),
            platform::read_u32(rel(RAM_80B4BF94)),
        );
        let mut attack_first = GuestLocal::new([hatena]);
        let mut attack_slot = GuestLocal::new([attack_clip]);
        call6(
            ANM_MAT_CLR_CREATE,
            (actor + 0x5E8) as u32,
            attack_first.as_mut_ptr() as u32,
            attack_slot.as_mut_ptr() as u32,
            sw.heap_addr(),
            0,
            1,
        );

        call2(
            vmethod(sw.switch_mdl_addr() as usize, 0, 0x18),
            sw.switch_mdl_addr(),
            (actor + 0x5E8) as u32,
        );

        let mut attack_ref = GuestLocal::new([attack_clip]);
        call5(
            ANM_MAT_CLR_SET_ANM,
            (actor + 0x5E8) as u32,
            sw.switch_mdl_addr(),
            attack_ref.as_mut_ptr() as u32,
            0,
            0,
        );
        call3_f64(
            ANM_MAT_CLR_SET_FRAME,
            ro_f32(F_0) as f64,
            (actor + 0x5E8) as u32,
            0,
        );
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, sw.heap_addr());
    let mut base_ref = GuestLocal::new([base_clip]);
    call4(
        ANM_CHR_SET_ANM,
        sw.clip_anm_addr(),
        sw.switch_mdl_addr(),
        base_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1_2) as f64,
        sw.switch_mdl_addr(),
        sw.clip_anm_addr(),
    );
}

/// Selects the lower or upper clip set. It rebinds clip_anm to the chosen clip and blends it, and
/// for variants other than 4 it also rebinds tex_anm and records the side in clip_side.
///
/// # Original
/// - Ghidra: `FUN_80a77420` at `0x80A77420` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77420_FUN_80a77420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the variant at `+0x88C`.
/// * `upper` - zero selects the lower clip tables; non-zero the upper ones.
///
/// # Side effects
/// Rebinds one or two animation holders and writes `+0x860` for variants
/// other than 4.
///
/// # Safety
/// The clip tables and the model holder must be valid.
///
/// # Confidence
/// high - the two table choices and the variant-4 guard are explicit.
pub unsafe fn hnswich_select_clip_set_by_upper_80a77420(actor: usize, upper: i32) {
    let sw = DaEnHnswich::at(actor);
    let variant = sw.variant() as usize;
    let clip_table = if upper == 0 {
        rel(PTR_DOWN_SWITCH_80B4BFD8)
    } else {
        rel(PTR_UP_SWITCH_80B4C034)
    };
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        sw.res_file_addr(),
        platform::read_u32(clip_table + variant * 4),
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        sw.clip_anm_addr(),
        sw.switch_mdl_addr(),
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1_2) as f64,
        sw.switch_mdl_addr(),
        sw.clip_anm_addr(),
    );

    if variant != 4 {
        let second_table = if upper == 0 {
            rel(PTR_DOWN_SWITCH_80B4BFEC)
        } else {
            rel(PTR_UP_SWITCH_80B4C048)
        };
        let second = call2(
            RES_FILE_GET_RES_ANM_TEX_SRT,
            sw.res_file_addr(),
            platform::read_u32(second_table + variant * 4),
        );
        let mut second_slot = GuestLocal::new([second]);
        call5(
            ANM_TEX_SRT_SET_ANM,
            sw.tex_anm_addr(),
            sw.switch_mdl_addr(),
            second_slot.as_mut_ptr() as u32,
            0,
            1,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_1_2) as f64,
            sw.switch_mdl_addr(),
            sw.tex_anm_addr(),
        );
        sw.set_unk_860(upper);
    }
}

/// Contact handler for variant 4. It records the touching character id, char_kind, and the touch
/// latch the same way as hnswich_contact_record_toucher_and_try_bg_press_80a77540, but without the id normalisation and the damage call; for
/// side 1 it sets the other actor's speed.
///
/// # Original
/// - Ghidra: `FUN_80a77680` at `0x80A77680` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77680_FUN_80a77680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - enemy that stores the bookkeeping block.
/// * `other` - actor that touched it; only states 1 and 2 are handled.
///
/// # Side effects
/// Writes five fields on `actor`, one speed word on `other` and may invoke two
/// virtual methods on `other`.
///
/// # Safety
/// Both actors and their vtables must be valid; the id is used as a byte
/// index into `+0x8A9`.
///
/// # Confidence
/// high - every branch, store and virtual slot is explicit; the sibling
/// [`hnswich_contact_record_toucher_and_try_bg_press_80a77540`] corroborates the field meanings.
pub unsafe fn hnswich_contact_record_toucher_80a77680(actor: usize, other: usize) {
    let sw = DaEnHnswich::at(actor);
    let state = DActor::at(other).kind();
    if state == 1 || state == 2 {
        let other_vtable = platform::read_u32(other + DActor::OFFSET_VPTR) as usize;
        let get_id = platform::read_u32(other_vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
        let id_ptr = call1(get_id, other as u32) as usize;
        let id = platform::read_u8(id_ptr) as i8;

        let other_vtable2 = platform::read_u32(other + DActor::OFFSET_VPTR) as usize;
        let get_mode = platform::read_u32(other_vtable2 + vslot::DA_PL_BASE_IS_ITEM_KINOPIO) as usize;
        let mode = call1(get_mode, other as u32);

        if mode == 0 {
            sw.set_layer_byte(id as u8);
        } else {
            sw.set_layer_byte(0);
        }
        sw.set_touch_id(id as u8);
        let flag_index = actor
            .wrapping_add(0x8A9)
            .wrapping_add(id as isize as usize);
        platform::write_u8(flag_index, if state == 2 { 1 } else { 0 });
        sw.set_touch_latch(1);

        if sw.side() == 1 {
            DBaseActor::at(other).speed().set_y(ro_f32(F_NEG_2_2));
        }
    }
}

/// Contact handler for the per-character slot flags. For a touching actor in state 1 or 2 whose
/// slot is clear, it sets the slot, then for side 1 sets the other actor's speed, and otherwise
/// sets contact_flag. For state 3 it sets the other actor's speed.
///
/// # Original
/// - Ghidra: `FUN_80a77760` at `0x80A77760` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77760_FUN_80a77760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - collision record whose `+4` word is the enemy actor.
/// * `other` - collision record whose `+4` word is the touching actor.
///
/// # Side effects
/// Writes one per-id slot, one flag, and one speed word.
///
/// # Safety
/// Both records must have a valid actor pointer at `+4`; the id indexes the
/// `+0x894` halfword table.
///
/// # Confidence
/// high - the record indirection and all three paths are explicit; only the
/// collision-record role is `// inferred:` from the `+4` actor pointer.
pub unsafe fn hnswich_contact_set_slot_flag_or_toucher_speed_y_80a77760(owner: usize, other: usize) {
    let actor = platform::read_u32(owner + 4) as usize;
    let toucher = FBase::at(other).params() as usize;
    let state = DActor::at(toucher).kind();

    if state == 1 || state == 2 {
        let vtable = platform::read_u32(toucher + DActor::OFFSET_VPTR) as usize;
        let get_id = platform::read_u32(vtable + vslot::D_ACTOR_GET_PLR_NO_PTR) as usize;
        let id_ptr = call1(get_id, toucher as u32) as usize;
        let id = platform::read_u8(id_ptr) as i8;
        let slot = actor
            .wrapping_add(0x894)
            .wrapping_add((id as isize * 2) as usize);

        if platform::read_u16(slot) == 0 {
            if (DaEnHnswich::at(actor).side() as i32) == 1 {
                platform::write_u16(slot, 1);
                DBaseActor::at(toucher).speed().set_y(ro_f32(F_NEG_3));
            } else {
                platform::write_u16(slot, 1);
                DaEnHnswich::at(actor).set_contact_flag(1);
            }
        }
    } else if state == 3 {
        DBaseActor::at(toucher).speed().set_y(ro_f32(F_2));
    }
}

/// Engine state-record helper. It clears the state record through the engine, runs a second engine
/// callback when mode is positive, and returns the record.
///
/// # Original
/// - Ghidra: `FUN_80a792e0` at `0x80A792E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a792e0_FUN_80a792e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `mode` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - byte-for-byte the same flow as [`s_f_state_id_da_en_himan_bros_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_hnswich_destruct(state: usize, mode: u32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if (mode as i32) > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Forwards a state object's first destructor slot through the shared thunk.
///
/// # Original
/// - Ghidra: `FUN_80a79400` at `0x80A79400` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79400_FUN_80a79400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn s_f_state_id_da_en_hnswich_execute_state(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Forwards a state object's second destructor slot through the shared thunk.
///
/// # Original
/// - Ghidra: `FUN_80a79430` at `0x80A79430` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79430_FUN_80a79430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_hnswich_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn s_f_state_id_da_en_hnswich_finalize_state(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}

/// Pad gate. It reads the two pad masks for the arm chosen by arm_sel. With no matching input it
/// switches to Wait and returns 1. With input but armed clear it returns 2. Otherwise it sets the
/// level frame on clip_anm and the frame of tex_anm, runs hnswich_set_bg_box_top_by_side_and_bg_ctr_set_80a77bb0, switches to PushWait, and
/// returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a77c30` at `0x80A77C30` (548 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a77c30_FUN_80a77c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x880` selects the arm, `+0x87C` is the "armed"
///   word, `+0x88C` the level index, `+0x5AC` the fallback level and
///   `+0x5BC`/`+0x584` the two animation holders.
///
/// # Returns
/// `2` when the pad gate fired but `+0x87C` is clear, `1` otherwise.
///
/// # Side effects
/// Turns the actor off with the `0x80B72E28` token when the masked pad state is
/// empty, otherwise applies the level to both holders, runs the sibling step
/// `0x80A77BB0` and raises the `0x80B72F28` token.
///
/// # Safety
/// The `+0x60` class vtable, the two holders and the four `main.dol` pad words
/// must be live.
///
/// # Confidence
/// high - both arms and all six call shapes are literal. The `cntlzw` +
/// `rlwinm 27,5,31` + `srawi 31` triple in arm B is the compiler's zero test
/// (the mask is MSB-numbered, so the shift extracts bits 0..26 of the rotated
/// word); it reduces to `both == 0` with a zero sign word.
pub unsafe fn hnswich_check_pad_change_to_wait_or_push_wait_80a77c30(this: usize) -> i32 {
    let sw = DaEnHnswich::at(this);
    let pads = platform::read_u32(W130_PTR_8042A078) as usize;
    let pad0 = platform::read_u32(pads);
    let pad1 = platform::read_u32(pads + 4);

    if (sw.arm_sel() as u32) == 0 {
        // 0x80A77C54: arm A, two independent masked terms.
        let masked = (pad0 & platform::read_u32(W130_MASK_80429D20))
            | (pad1 & platform::read_u32(W130_MASK_80429D24));
        if masked == 0 {
            w130_state_call(this, rel(STATE_WAIT));
            return 1;
        }
    } else {
        // 0x80A77D40: arm B, `(pad0 | pad1) == 0` in the low term.
        let zero = if (pad0 | pad1) == 0 { 1u32 } else { 0 };
        let sign = ((zero as i32) >> 31) as u32;
        let masked = (zero & platform::read_u32(W130_MASK_80429D24))
            | (sign & platform::read_u32(W130_MASK_80429D20));
        if masked == 0 {
            w130_state_call(this, rel(STATE_WAIT));
            return 1;
        }
    }

    // 0x80A77C84 / 0x80A77D80: the duplicated shared action.
    if sw.armed() == 0 {
        return 2;
    }

    let index = sw.variant() as u32;
    if index == 4 {
        // observed: the four-arm level table is a five-entry `1.0` array, and
        // both `0x80167B20` calls pass `r4 = 0` (not the index).
        let level = Tbl80B2DD0C::at(rel(W130_TABLE_80B2DD0C)).arr_0(index as usize);
        call2_f64(FANM_SET_FRAME, level as f64, sw.clip_anm_addr());
        call3_f64(ANM_TEX_SRT_SET_FRAME, level as f64, sw.tex_anm_addr(), 0);
    } else {
        let level = sw.level();
        call2_f64(FANM_SET_FRAME, level as f64, sw.clip_anm_addr());
        let frames = call2_ret_f32(ANM_TEX_SRT_GET_FRAME_MAX, sw.tex_anm_addr(), 0);
        call3_f64(ANM_TEX_SRT_SET_FRAME, frames as f64, sw.tex_anm_addr(), 0);
    }
    call1(rel(W130_FN_80A77BB0), this as u32);
    w130_state_call(this, rel(STATE_PUSH_WAIT_3));
    1
}

/// Spawn initialiser. It sets the scale to one and the centre offset, creates the collider, selects
/// the scale block and contact callbacks by variant and side, copies the scale block, sets bg_scale
/// to one, and calls the bg_ctr entry.
///
/// # Original
/// - Ghidra: `FUN_80a77a50` at `0x80A77A50` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77a50_FUN_80a77a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawned lift; `+0x88C` the state word, `+0x874` the side
///   index, `+0x744..+0x750` the four scale words, `+0x738`/`+0x73C` the two
///   callback words and `+0x754` the released holder.
///
/// # Side effects
/// Writes the orientation extents, the state-selected scale block, its
/// `+0x164..+0x170` copy and the two callback words, then calls `0x8008C3E0`,
/// `0x80A778F0` and `0x8007F900`.
///
/// # Safety
/// The actor and its `+0x148` slot must be live.
///
/// # Confidence
/// medium - every store and table index is literal; the two callback roles and
/// the `+0x738`/`+0x73C` pairing are inferred from the state entry that uses
/// them.
pub unsafe fn hnswich_init_scale_collider_callbacks_80a77a50(this: usize) {
    let sw = DaEnHnswich::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let one = ro_f32(F_1_2);
    body.scale().set_x(one);
    body.scale().set_y(one);
    body.scale().set_z(one);
    body.center_offset().set_x(ro_f32(F_0));
    body.center_offset().set_y(ro_f32(F_8));
    body.center_offset().set_z(ro_f32(F_0));

    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        rel(W132_DAT_80B2DD4C) as u32,
    );

    let state = sw.variant() as u32;
    if state == 4 {
        sw.set_unk_744(ro_f32(F_0_2));
        sw.set_unk_748(ro_f32(F_16));
        sw.set_unk_74c(ro_f32(F_24));
        sw.set_unk_750(ro_f32(F_16));
    } else {
        let small = ro_f32(F_8);
        sw.set_unk_744(ro_f32(F_0_3));
        sw.set_unk_748(small);
        sw.set_unk_74c(small);
        sw.set_unk_750(small);
    }

    // 0x80A77AF8: the four-word scratch copy of the `+0x744` block.
    for index in 0..4 {
        let value = DaEnHnswich::at(this).arr_744(index);
        DaEnHnswich::at(this).set_arr_164(index, value);
    }

    sw.bg_scale().set_x(one);
    sw.bg_scale().set_y(one);
    sw.bg_scale().set_z(one);

    // 0x80A77B34: the side index is scaled by four and the state is re-read.
    let index = sw.side() as usize * 4;
    let (low_table, high_table) = if (sw.variant() as u32) == 4 {
        (rel(W132_TABLE_80B2DD30), rel(W132_TABLE_80B2DD38))
    } else {
        (rel(W132_TABLE_80B2DD20), rel(W132_TABLE_80B2DD28))
    };
    sw.set_contact_cb(platform::read_u32(low_table + index));
    sw.set_unk_73c(platform::read_u32(high_table + index));
    sw.set_unk_740(0);

    call1(rel(W132_FN_80A778F0), this as u32);
    call1(D_BG_CTR_ENTRY, sw.bg_ctr_addr());
}

/// Sets the emitter height for variants 0 and 1 from the variant and the kind, then calls the
/// bg_ctr set with the box, the layer and bg_scale.
///
/// # Original
/// - Ghidra: `FUN_80a77bb0` at `0x80A77BB0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77bb0_FUN_80a77bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x874` is the variant, `+0x88C` the type, `+0x72C` the
///   height, `+0x728` resp. `+0x838` the two emitter records, `+0x38F` the
///   count word and `+0x754` the emitter receiver.
///
/// # Returns
/// The emitter's result (`0x8007FB10` is reached by a plain `b`).
///
/// # Side effects
/// Writes `+0x72C` for variants 0 and 1 only, then emits.
///
/// # Safety
/// The emitter records and the actor must be live.
///
/// # Confidence
/// high - all four constants and both `cmpli` compare against `4`; the six
/// argument registers are recovered from the six instructions the export lost.
pub unsafe fn hnswich_set_bg_box_top_by_side_and_bg_ctr_set_80a77bb0(this: usize) -> u32 {
    let sw = DaEnHnswich::at(this);
    let act = DActor::at(this);
    let variant = sw.side();
    if variant == 0 {
        let step = if (sw.variant() as u32) == 4 {
            rel(W136_DAT_80B2DDB8)
        } else {
            rel(W136_DAT_80B2DDBC)
        };
        sw.set_unk_72c(read_f32(step));
    } else if variant == 1 {
        let step = if (sw.variant() as u32) == 4 {
            rel(W136_DAT_80B2DDC0)
        } else {
            rel(F_8)
        };
        sw.set_unk_72c(read_f32(step));
    }

    call6(
        D_BG_CTR_SET,
        sw.bg_ctr_addr(),
        this as u32,
        (this + 0x728) as u32,
        3,
        act.layer() as u32,
        sw.bg_scale().addr,
    )
}

/// Writes the four-float box for the kind and calls the bg_ctr set with the box, the layer and
/// bg_scale.
///
/// # Original
/// - Ghidra: `FUN_80a778f0` at `0x80A778F0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a778f0_FUN_80a778f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x88C` is the type, `+0x728..+0x734` the box, `+0x38F` the
///   count word, `+0x838` the second emitter record and `+0x754` the receiver.
///
/// # Returns
/// The emitter's result (`0x8007FB10` is reached by a plain `b`).
///
/// # Side effects
/// Writes the box in the order `+0x728`, `+0x730`, `+0x72C`, `+0x734`, then
/// emits.
///
/// # Safety
/// The emitter records must be live.
///
/// # Confidence
/// high - all seven constants are in this REL image and the store order matches
/// the four `lfs` loads; the export stops at `halt_baddata` before the tail,
/// whose six instructions are plain code.
pub unsafe fn hnswich_write_box_and_bg_ctr_set_80a778f0(this: usize) -> u32 {
    let sw = DaEnHnswich::at(this);
    let act = DActor::at(this);
    let type4 = (sw.variant() as u32) == 4;
    if type4 {
        sw.set_unk_728(ro_f32(F_NEG_24));
        sw.set_unk_730(ro_f32(F_24));
        sw.set_unk_72c(ro_f32(F_34));
        sw.set_unk_734(ro_f32(F_0));
    } else {
        sw.set_unk_728(ro_f32(F_NEG_8));
        sw.set_unk_730(ro_f32(F_8));
        sw.set_unk_72c(ro_f32(F_16));
        sw.set_unk_734(ro_f32(F_0));
    }

    call6(
        D_BG_CTR_SET,
        sw.bg_ctr_addr(),
        this as u32,
        (this + 0x728) as u32,
        3,
        act.layer() as u32,
        sw.bg_scale().addr,
    )
}
