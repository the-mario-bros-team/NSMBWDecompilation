//! daEnUnizoo_c: the Unizo enemy (unit urchin), a 0x670-byte dEn_c actor built by da_en_unizoo_c_class_init (no parameter, calls dEn_c ctor 0x80094E80).
//! It owns a model (body_mdl, brres unizo or unizoBig chosen by variant) with a chr animation and a texture-pattern holder.
//! States: Wait (0x80B78EB8), Udmove (0x80B78EF8) and Lrmove (0x80B78F38), entered from da_en_unizoo_create_80b16060; DieFall and IceBreakFall are the death states.
//! Per-frame flow: da_en_unizoo_execute is the move handler (defer, scale, node matrix, state-gated helpers); da_en_unizoo_execute_state_ice_break_fall is the band/yaw handler.
//! Start at da_en_unizoo_c_class_init (constructor) and da_en_unizoo_create_80b16060 (spawn-record setup and state entry); urchin_load_variant_model_and_anims_80b16ce0 binds the model and animations.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B6_9E34`.
const DATA_80B69E34: usize = 0x80B6_9E34;
/// Module data at `0x80B3_2354`.
const DATA_80B32354: usize = 0x80B3_2354;
/// Module data at `0x80B3_22DC`.
const DATA_80B322DC: usize = 0x80B3_22DC;
/// Module data at `0x80B3_22B4`.
const F32_80B322B4: usize = 0x80B3_22B4;
/// Module data at `0x80B3_2310`.
const F32_80B32310: usize = 0x80B3_2310;
/// Module data at `0x80B3_2338`.
const F32_80B32338: usize = 0x80B3_2338;
/// Module data at `0x80B3_2334`.
const F32_80B32334: usize = 0x80B3_2334;
/// Module data at `0x80B3_2350`.
const F32_80B32350: usize = 0x80B3_2350;
/// Module data at `0x80B3_233C`.
const F32_80B3233C: usize = 0x80B3_233C;
/// Module data at `0x80B3_2340`.
const F32_80B32340: usize = 0x80B3_2340;
/// Module data at `0x80B3_2344`.
const F32_80B32344: usize = 0x80B3_2344;
/// Module data at `0x80B3_2348`.
const F32_80B32348: usize = 0x80B3_2348;
/// Module data at `0x80B3_234C`.
const F32_80B3234C: usize = 0x80B3_234C;
/// Module data at `0x80B6_9E44`.
const F32_80B69E44: usize = 0x80B6_9E44;
/// Module data at `0x80B6_9E48`.
const F32_80B69E48: usize = 0x80B6_9E48;
/// Module data at `0x80B7_8EB8`.
const STATE_80B78EB8: u32 = 0x80B7_8EB8;
/// Module data at `0x80B7_8EF8`.
const STATE_80B78EF8: u32 = 0x80B7_8EF8;
/// Module data at `0x80B7_8F38`.
const STATE_80B78F38: u32 = 0x80B7_8F38;
/// Module data at `0x80B3_22C8`.
const F32_80B322C8: usize = 0x80B3_22C8;
/// Module data at `0x80B6_9E6C`.
const STR_80B69E6C: usize = 0x80B6_9E6C;
/// Module data at `0x80B3_22E0`.
const F32_80B322E0: usize = 0x80B3_22E0;
/// Module data at `0x80B6_9E70`.
const STR_80B69E70: usize = 0x80B6_9E70;
/// Module data at `0x8042_C1BC`.
const DATA_8042C1BC: usize = 0x8042_C1BC;
/// Module data at `0x8042_C1C0`.
const DATA_8042C1C0: usize = 0x8042_C1C0;
/// Module data at `0x8042_C1B8`.
const DATA_8042C1B8: usize = 0x8042_C1B8;
/// Module data at `0x80B3_2230`.
const TABLE_80B32230: usize = 0x80B3_2230;
/// Module data at `0x80B6_9E64`.
const DATA_80B69E64: usize = 0x80B6_9E64;
/// Module data at `0x80B6_9E66`.
const DATA_80B69E66: usize = 0x80B6_9E66;
/// Module data at `0x80B6_9E68`.
const DATA_80B69E68: usize = 0x80B6_9E68;
/// Module data at `0x80B6_9E6A`.
const DATA_80B69E6A: usize = 0x80B6_9E6A;
/// Module data at `0x8042_9D40`.
const PTR_80429D40: usize = 0x8042_9D40;
/// Module data at `0x80B6_A168`.
const VTABLE_80B6A168: u32 = 0x80B6_A168;
/// Module data at `0x80B6_A3E8`.
const VTABLE_80B6A3E8: u32 = 0x80B6_A3E8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: u32 = 0x8032_9548;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DActorMultiState, DBaseActor, DEn, DaEnUnizoo};
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_14: usize = DATA_80B69E34;
const F_0_3: usize = DATA_80B32354;
const F_0: usize = DATA_80B322DC;
const F_1: usize = F32_80B322B4;
const F_0_125: usize = F32_80B32310;
const F_66: usize = F32_80B32338;
const F_70: usize = F32_80B32334;
const F_0_02: usize = F32_80B32350;
const F_0_1: usize = F32_80B3233C;
const F_0_39: usize = F32_80B32340;
const F_0_78: usize = F32_80B32344;
const F_1_17: usize = F32_80B32348;
const F_1_56: usize = F32_80B3234C;
const F_1_2: usize = F32_80B69E44;
const F_1_3: usize = F32_80B69E48;
const STATE_WAIT: u32 = STATE_80B78EB8;
const STATE_UDMOVE: u32 = STATE_80B78EF8;
const STATE_LRMOVE: u32 = STATE_80B78F38;
const F_3: usize = F32_80B322C8;
const F_1_4: usize = 0x80B3_22B4;
const F_1_5: usize = 0x80B6_9E40;
const F_1_6: usize = 0x80B6_9E30;
const F_16: usize = 0x80B3_22B8;
const F_14_2: usize = 0x80B6_9E34;
const F_0_2: usize = 0x80B3_2280;
const F_0_4: usize = 0x80B3_2284;
const F_32: usize = 0x80B3_2288;
const F_16_2: usize = 0x80B3_228C;
const F_80: usize = 0x80B3_22BC;
const STATE_WAIT_2: u32 = 0x80B7_8EB8;
const STATE_UDMOVE_2: u32 = 0x80B7_8EF8;
const STATE_LRMOVE_2: u32 = 0x80B7_8F38;
const F_150: usize = 0x80B6_9E60;
const F_0_003906: usize = 0x80B3_22F0;
const F_1_5_2: usize = 0x80B6_9E4C;
const F_0_25: usize = 0x80B3_22E0;
const F_4: usize = 0x80B3_22F4;
const F_910_2: usize = 0x80B3_22F8;
const F_48: usize = 0x80B3_22FC;
const F_2000: usize = 0x80B6_9E50;
const F_48_2: usize = 0x80B6_9E54;
const F_2800: usize = 0x80B6_9E58;
const F_48_3: usize = 0x80B6_9E5C;
const F_1_7: usize = 0x80B6_9E44;
const STR_EYE: usize = STR_80B69E6C;
const F_0_25_2: usize = F32_80B322E0;
const STR_MOUTH: usize = STR_80B69E70;

/// `nw4r::g3d::ResMdl::GetResNode( unsigned long ) const`.
const RES_MDL_GET_RES_NODE_8023B300: usize = 0x8023_B300;
/// `nw4r::g3d::ChrAnmResult::GetTranslate( nw4r::math::VEC3* ) const`.
const CHR_ANM_RESULT_GET_TRANSLATE: usize = 0x8024_18B0;
/// `nw4r::g3d::ChrAnmResult::SetScale( const nw4r::math::VEC3* )`.
const CHR_ANM_RESULT_SET_SCALE: usize = 0x8024_1A00;
/// `nw4r::g3d::ChrAnmResult::SetTranslate( const nw4r::math::VEC3* )`.
const CHR_ANM_RESULT_SET_TRANSLATE: usize = 0x8024_1BE0;


/// Floors the actor's pos.y against the band through urchin_step_position_in_band_and_flip_facing_80b173b0, sets cc_base to 14.0 and
/// refreshes the two holders.
///
/// # Original
/// - Ghidra: `FUN_80b177e0` at `0x80B177E0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b177e0_FUN_80b177e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xB0` is the coordinate, `+0x610` the state word.
///
/// # Side effects
/// Replaces `+0xB0` with `0x80B173B0(+0xB0)`, writes the `0x80B69E34` constant
/// into `+0x610` and runs [`urchin_refresh_tex_pat_and_model_80b16ee0`].
///
/// # Safety
/// The two holders that [`urchin_refresh_tex_pat_and_model_80b16ee0`] touches must be live.
///
/// # Confidence
/// high - the single float round-trip and the two stores are literal.
pub unsafe fn da_en_unizoo_execute_state_udmove(this: usize) {
    let unz = DaEnUnizoo::at(this);
    let body = DBaseActor::at(this);
    // observed 0x80B177F0..0x80B177F8: r3 is still `this`.
    let floored = crate::platform::guest_fn!(rel(W131_FN_80B173B0), fn(u32, f64) -> f32)(
        this as u32,
        body.pos().y() as f64,
    );
    body.pos().set_y(floored);
    unz.set_cc_base(ro_f32(F_14));
    call1(rel(W131_FN_80B16EE0), this as u32);
}

/// Floors the actor's pos.x against the band through urchin_step_position_in_band_and_flip_facing_80b173b0, sets cc_base to 14.0 and
/// refreshes the two holders.
///
/// # Original
/// - Ghidra: `FUN_80b17860` at `0x80B17860` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17860_FUN_80b17860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC` is the coordinate, `+0x610` the state word.
///
/// # Side effects
/// Replaces `+0xAC` with `0x80B173B0(+0xAC)`, writes the `0x80B69E34` constant
/// into `+0x610` and runs [`urchin_refresh_tex_pat_and_model_80b16ee0`].
///
/// # Safety
/// The two holders that [`urchin_refresh_tex_pat_and_model_80b16ee0`] touches must be live.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`da_en_unizoo_execute_state_udmove`] with `+0xAC`.
pub unsafe fn da_en_unizoo_execute_state_lrmove(this: usize) {
    let unz = DaEnUnizoo::at(this);
    let body = DBaseActor::at(this);
    // observed: r3 is still `this`, as in [`da_en_unizoo_execute_state_udmove`].
    let floored = crate::platform::guest_fn!(rel(W131_FN_80B173B0), fn(u32, f64) -> f32)(
        this as u32,
        body.pos().x() as f64,
    );
    body.pos().set_x(floored);
    unz.set_cc_base(ro_f32(F_14));
    call1(rel(W131_FN_80B16EE0), this as u32);
}

/// Resets the actor's motion to fixed values: runs the base tick, damps speed.x, keeps the yaw and
/// overwrites the velocity words and gravity with constants.
///
/// # Original
/// - Ghidra: `FUN_80b17cb0` at `0x80B17CB0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17cb0_FUN_80b17cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x102` the yaw, `+0xE8` the horizontal speed.
///
/// # Side effects
/// Saves the yaw, runs the untranslated base tick `0x800A16A0(this)`, damps
/// `+0xE8` by `0x80B32354`, restores the yaw and overwrites the six velocity
/// words `+0xEC..+0xFC` and `+0x114` with the `main.dol`/in-REL constants.
///
/// # Safety
/// The actor must be live and `0x800A16A0` must accept it as `r3`.
///
/// # Confidence
/// medium - every store is exact; `0x800A16A0` prints no arguments in the
/// export, so its `r3` is taken from the untouched incoming register.
pub unsafe fn da_en_unizoo_initialize_state_die_fall(this: usize) {
    let body = DBaseActor::at(this);
    let yaw = body.angle().y();
    call1(D_EN_INITIALIZE_STATE_DIE_FALL, this as u32);

    let factor = ro_f32(F_0_3);
    let speed = factor * body.speed().x();
    let a = ro_f32(F_0);
    let b = read_f32(DATA_8042C1BC);
    let c = read_f32(DATA_8042C1C0);
    let d = read_f32(DATA_8042C1B8);

    body.angle().set_y((yaw as u16) as i16);
    body.speed().set_x(speed);
    body.speed().set_y(b);
    body.speed().set_z(a);
    body.speed_target().set_x(a);
    body.speed_target().set_y(c);
    body.speed_target().set_z(a);
    body.set_gravity(d);
}

// --- 125p. `0x80B178B0` actor state initialiser ------------------------------

/// Initialises the actor's movement state: seeds the speed and acceleration constants, clamps the
/// 0x5C4 holder value into its band, passes the zero record to the 0x1EC holder, and arms the idle
/// timer, the idle biases and the idle direction.
///
/// # Original
/// - Ghidra: `FUN_80b178b0` at `0x80B178B0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b178b0_FUN_80b178b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5C4` the clamped sub-object, `+0x1EC` the holder
///   that receives the record.
///
/// # Side effects
/// Writes the whole seed block and four timer words; calls `0x80166EE0`,
/// `0x80166EF0`, `0x8006D090` and four `0x800B2EE0` draws.
///
/// # Safety
/// The `+0x5C4` sub-object and the `+0x1EC` holder must be live.
///
/// # Confidence
/// high - every store and both clamp bounds are literal; the two draws use the
/// same `0x800B2EE0(0x21)` shape as the neighbouring initialisers.
pub unsafe fn da_en_unizoo_initialize_state_ice_break_fall(this: usize) {
    let unz = DaEnUnizoo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let base = rel(TABLE_80B32230);
    unz.set_band_latch(0);
    body.set_gravity(read_f32(base + 0xF8));
    body.set_accel(read_f32(base + 0xAC));
    body.speed().set_x(read_f32(base + 0xAC));
    body.speed().set_y(read_f32(base + 0xAC));
    body.speed().set_z(read_f32(base + 0xAC));
    body.speed_target().set_x(read_f32(base + 0xAC));
    body.speed_target().set_y(read_f32(base + 0xFC));
    body.speed_target().set_z(read_f32(base + 0xAC));

    let value = w143_get_f32(unz.tex_anm_addr());
    let low = read_f32(base + 0x100);
    let high = read_f32(base + 0x104);
    if value < low || value > high {
        w143_set_f32(low, unz.tex_anm_addr());
    }

    let _ = call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        (base + 0xEC) as u32,
        0,
        0,
    );
    unz.set_band_defer(8);
    unz.set_yaw_step_on(0);
    unz.set_idle_dir(call1(D_GAME_COM_RND_INT, 2) as u8);
    let first = call1(D_GAME_COM_RND_INT, 0x21) as i32 as i16;
    unz.set_idle_x((first.wrapping_add(0x60) as u16) as i16);
    let second = call1(D_GAME_COM_RND_INT, 0x21) as i32 as i16;
    unz.set_idle_y((second.wrapping_add(0x80) as u16) as i16);
    unz.set_idle_timer(0xB4 as i32);
    unz.set_saved_yaw_x(0);
    unz.set_saved_yaw_y(0);
}

// --- 128c.2 `0x80B179D0` `daEnUnizoo_c` yaw select and scale decay ----------

/// Runs the band and yaw handler each frame: waits out the defer counter, ramps the scale back
/// toward its floor, seeks the clip window, asks the terrain for its band and direction, and steps
/// the yaw through the band speed table or the idle sway.
///
/// # Original
/// - Ghidra: `FUN_80b179d0` at `0x80B179D0` (736 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b179d0_FUN_80b179d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnUnizoo_c` actor; `+0x644` defer counter, `+0x640` band
///   latch, `+0x648` angle-step latch, `+0x65C` saved direction, `+0x61C` angle
///   step, `+0xF4` signed yaw speed, `+0x100`/`+0x102` live facing angles,
///   `+0x664`/`+0x666` idle drift, `+0xDC`/`+0xE0`/`+0xE4` scale, `+0x11C` turn
///   rate.
///
/// # Side effects
/// Writes the scale triple, both facing angles and six bookkeeping words; may
/// seek the clip and call `0x80B17670`.
///
/// # Safety
/// The `+0x5C4` clip holder and its vtable must be constructed.
///
/// # Confidence
/// high - every branch, band value and immediate is literal; a band outside
/// `1..=4` uses the incoming f31, defaulting to zero without a register context.
pub unsafe fn da_en_unizoo_execute_state_ice_break_fall(this: usize) {
    da_en_unizoo_execute_state_ice_break_fall_with_f31(this, 0.0);
}

/// Preserves the incoming slope speed for bands outside the lookup table.
///
/// # Safety
/// The clip holder and vtable must be valid as for [`da_en_unizoo_execute_state_ice_break_fall`].
pub unsafe fn da_en_unizoo_execute_state_ice_break_fall_with_f31(this: usize, f31: f64) {
    let unz = DaEnUnizoo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if (unz.band_defer() as i32) != 0 {
        unz.set_band_defer(unz.band_defer().wrapping_sub(1));
    }
    if (unz.band_defer() as i32) != 0 {
        platform::call1(crate::platform::rel(0x80B1_74F0usize), this as u32);
        return;
    }

    if platform::call1(crate::platform::rel(0x80B1_74F0usize), this as u32) == 0 {
        let floor = ro_f32(F_1);
        if body.scale().x() != floor {
            let raw = body.scale().x() - ro_f32(F_0_125);
            let scale = if raw <= floor { floor } else { raw };
            body.scale().set_x(scale);
            body.scale().set_y(scale);
            body.scale().set_z(scale);
        }
    }

    let frame = w146_call2_ret_f32(W146_FN_80166EE0, unz.tex_anm_addr(), 0);
    if frame < ro_f32(F_66) || !(frame <= ro_f32(F_70)) {
        w141_vcall0(unz.tex_anm_addr(), 0x14);
    }

    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call1(D_EN_EN_BG_CHECK, this as u32) & 1 != 0 {
        let band = call1(D_BC_GET_SAKA_TYPE, act.bc().addr);
        let up = call1(D_BC_GET_SAKA_DIR, act.bc().addr);
        if band == 0 {
            if (unz.yaw_step_on() as i32) != 0 {
                let step = (unz.yaw_step() as u16);
                let angle = body.angle().y() as u16;
                if unz.saved_dir() == 0 {
                    body.angle().set_y((angle.wrapping_sub(step)) as i16);
                } else {
                    body.angle().set_y((angle.wrapping_add(step)) as i16);
                }
                unz.set_yaw_step_on(0 as u32);
            }
            body.set_accel(ro_f32(F_0_02));
            body.speed_target().set_x(ro_f32(F_0));
        } else {
            body.set_accel(ro_f32(F_0_1));
            // Outside 1..=4, r29 still holds the table base and f31 is live-in.
            let mut speed = f31 as f32;
            let mut step = rel(TABLE_80B32230) as u16;
            if band == 1 {
                speed = ro_f32(F_0_39);
                step = 0x120;
            } else if band == 2 {
                speed = ro_f32(F_0_78);
                step = 0x140;
            } else if band == 3 {
                speed = ro_f32(F_1_17);
                step = 0x160;
            } else if band == 4 {
                speed = ro_f32(F_1_56);
                step = 0x180;
            }
            if up != 0 {
                speed = -speed;
            }
            if (unz.band_latch() as i32) == 0 {
                unz.set_yaw_step_on(1 as u32);
                body.speed_target().set_x(speed);
                unz.set_yaw_step(step as i16);
                unz.set_saved_dir(up as i32);
            } else {
                if body.speed_target().x().abs() < speed.abs() {
                    body.speed_target().set_x(speed);
                    unz.set_yaw_step(step as i16);
                    unz.set_saved_dir(up as i32);
                }
                let angle = body.angle().y() as u16;
                let saved = (unz.yaw_step() as u16);
                if up == 0 {
                    body.angle().set_y((angle.wrapping_sub(saved)) as i16);
                } else {
                    body.angle().set_y((angle.wrapping_add(saved)) as i16);
                }
            }
        }
        unz.set_band_latch(1 as u32);
    }

    if (unz.yaw_step_on() as i32) == 0 {
        if (unz.band_latch() as i32) == 0 {
            let yaw = body.angle().x() as u16;
            body.angle()
                .set_x((yaw.wrapping_add((unz.idle_x() as u16))) as i16);
            let pitch = body.angle().y() as u16;
            let drift = (unz.idle_y() as u16);
            if unz.idle_dir() == 0 {
                body.angle().set_y((pitch.wrapping_sub(drift)) as i16);
            } else {
                body.angle().set_y((pitch.wrapping_add(drift)) as i16);
            }
        } else {
            crate::platform::call1(crate::platform::rel(0x80B1_7670usize), this as u32);
        }
    }
}


// ---------------------------------------------------------------------------
// 38a. Duplicate callback/helper pair (`0x80B18580..0x80B18910`)
// ---------------------------------------------------------------------------
//
// Byte-for-byte the same shapes as the wave-47 `iron_ball` helpers: the two
// constant producers return the same two data pointers (`0x80357BF4` and
// `0x80358004`, in swapped order here), and the five unrolled `+0x30` probes
// are the compiler's expansion of [`s_f_state_virtual_id_da_en_unizoo_super_id`]'s loop.

/// Registration/dispose callback for a state object: clears it and, when the mode is positive, runs
/// the extra dispose call.
///
/// # Original
/// - Ghidra: `FUN_80b18580` at `0x80B18580` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18580_FUN_80b18580.c`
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
/// high - the guard, the two calls and the return are literal in the export.
pub unsafe fn s_f_state_id_da_en_unizoo_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second copy of the registration/dispose callback s_f_state_id_da_en_unizoo_destruct.
///
/// # Original
/// - Ghidra: `FUN_80b185e0` at `0x80B185E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b185e0_FUN_80b185e0.c`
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
/// high - the export is the same sequence as [`s_f_state_id_da_en_unizoo_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_unizoo_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns a fixed data pointer.
///
/// # Original
/// - Ghidra: `FUN_80b18640` at `0x80B18640` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18640_FUN_80b18640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80358004_80b18640() -> u32 {
    0x8035_8004
}

/// Returns a second fixed data pointer.
///
/// # Original
/// - Ghidra: `FUN_80b18650` at `0x80B18650` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18650_FUN_80b18650.c`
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
pub unsafe fn return_data_80357bf4_80b18650() -> u32 {
    0x8035_7BF4
}

/// Walks a child chain of linked objects and returns the last object whose child reports ready.
///
/// # Original
/// - Ghidra: `FUN_80b18740` at `0x80B18740` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18740_FUN_80b18740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` field links to the next object in the chain.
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
/// medium - the loop and the dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_unizoo_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
}

/// Compares the name of an object with a given name after the last colon of each, and reports
/// whether they match.
///
/// # Original
/// - Ghidra: `FUN_80b18820` at `0x80B18820` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18820_FUN_80b18820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `name_object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `other` - candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export does not
/// check the `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established
/// `strrchr`/`strcmp`, but the `+0x20` name accessor is inferred from the
/// call shape.
pub unsafe fn s_f_state_id_da_en_unizoo_is_same_name(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(STRRCHR, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(STRRCHR, own_name, 0x3A);
    call2(STRCMP, own_colon + 1, tail) == 0
}

/// Forwards a destructor call through the interface descriptor at the first block of a state
/// object.
///
/// # Original
/// - Ghidra: `FUN_80b188e0` at `0x80B188E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b188e0_FUN_80b188e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_unizoo_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a destructor call through the second interface descriptor of a state object.
///
/// # Original
/// - Ghidra: `FUN_80b18910` at `0x80B18910` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18910_FUN_80b18910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_unizoo_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Moves an angle accumulator one step toward a target on the side chosen by direction, keeping it
/// within the limit and clamping the result at zero.
///
/// # Original
/// - Ghidra: `FUN_80b175b0` at `0x80B175B0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b175b0_FUN_80b175b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - receiver, forwarded but unused by the body.
/// - `direction` - when zero, the target moves towards the high side; any other
///   value mirrors the test.
/// - `threshold` - dead band around the target.
/// - `limit` - exclusive upper limit of the accumulator.
/// - `step` - signed increment.
/// - `value` - current value of the other axis.
/// - `out` - pointer to the `i16` accumulator.
///
/// # Side effects
/// Writes `*out`.
///
/// # Safety
/// `out` must point to a writable `i16`.
///
/// # Confidence
/// high - every branch and both clamps are literal; only the role of
/// `direction` is inferred from its two call sites.
pub unsafe fn urchin_ramp_value_between_zero_and_limit_80b175b0(
    this: usize,
    direction: i32,
    threshold: i32,
    limit: i32,
    step: i16,
    value: i32,
    out: usize,
) {
    let _ = this;
    let mut step = step;
    let mut towards_low = false;
    if direction == 0 {
        if threshold <= value {
            towards_low = true;
        }
    } else if value <= -threshold {
        towards_low = true;
    }
    if towards_low {
        step = (platform::read_u16(out) as i16).wrapping_sub(step);
        if step < 1 {
            step = 0;
        }
    } else {
        step = (platform::read_u16(out) as i16).wrapping_add(step);
        if limit <= step as i32 {
            step = limit as i16;
        }
    }
    platform::write_u16(out, step as u16);
}

/// Advances an angle accumulator by a signed delta in the direction stored in a toggle byte, and
/// flips that byte when the delta is zero.
///
/// # Original
/// - Ghidra: `FUN_80b17620` at `0x80B17620` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17620_FUN_80b17620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - receiver, forwarded but unused by the body.
/// - `delta` - signed increment applied to `*angle`.
/// - `toggle` - byte that selects the direction and is flipped on a zero step.
/// - `angle` - pointer to the `i16` accumulator.
///
/// # Side effects
/// Writes `*angle` and `*toggle`.
///
/// # Safety
/// Both pointers must be writable.
///
/// # Confidence
/// high - the two branches and the zero-step flips are literal.
pub unsafe fn urchin_advance_angle_by_toggle_delta_80b17620(this: usize, delta: i32, toggle: usize, angle: usize) {
    let _ = this;
    let mut direction = platform::read_u8(toggle);
    if direction == 0 {
        platform::write_u16(
            angle,
            (platform::read_u16(angle) as i16).wrapping_add(delta as i16) as u16,
        );
        if delta == 0 {
            direction = 1;
        }
    } else {
        platform::write_u16(
            angle,
            (platform::read_u16(angle) as i16).wrapping_sub(delta as i16) as u16,
        );
        if delta == 0 {
            direction = 0;
        }
    }
    platform::write_u8(toggle, direction);
}

/// Runs the idle sway for the actor's two facing angles: counts down the idle timer, saves the
/// angles when it reads one, and steps each angle with its toggle.
///
/// # Original
/// - Ghidra: `FUN_80b17670` at `0x80B17670` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17670_FUN_80b17670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x658` is its countdown, `+0x100`/`+0x102` its
///   two angles.
///
/// # Side effects
/// Writes the countdown, the two saved angles, both step accumulators and the
/// two live angles.
///
/// # Safety
/// `actor` must be a live actor with its angle block constructed.
///
/// # Confidence
/// medium - the arithmetic is literal; the semantic names of the two axes and
/// of the four limit words are inferred from the layout.
pub unsafe fn urchin_idle_sway_80b17670(actor: usize) {
    let unz = DaEnUnizoo::at(actor);
    let body = DBaseActor::at(actor);
    if ((unz.idle_timer() as u32) as i32) != 0 {
        unz.set_idle_timer((unz.idle_timer() as i32).wrapping_sub(1));
    }
    if ((unz.idle_timer() as u32) as i32) == 1 {
        unz.set_saved_yaw_x((body.angle().x() as u16) as i16);
        unz.set_saved_yaw_y((body.angle().y() as u16) as i16);
    }

    let mut value = GuestLocal::at_frame(8, [0u16; 1]);
    value[0] = body.angle().x() as u16;
    urchin_ramp_value_between_zero_and_limit_80b175b0(
        actor,
        unz.dir_x() as i32,
        ((unz.saved_yaw_x() as u16) as i16).wrapping_add(0x800) as i32,
        platform::read_u16(rel(DATA_80B69E64)) as i16 as i32,
        platform::read_u16(rel(DATA_80B69E66)) as i16,
        value[0] as i16 as i32,
        actor + DaEnUnizoo::OFFSET_SWAY_X,
    );
    urchin_advance_angle_by_toggle_delta_80b17620(
        actor,
        (unz.sway_x() as u16) as i16 as i32,
        actor + DaEnUnizoo::OFFSET_DIR_X,
        value.as_mut_ptr() as usize,
    );
    body.angle().set_x(value[0] as i16);

    value[0] = body.angle().y() as u16;
    urchin_ramp_value_between_zero_and_limit_80b175b0(
        actor,
        unz.dir_y() as i32,
        ((unz.saved_yaw_y() as u16) as i16).wrapping_add(0x200) as i32,
        platform::read_u16(rel(DATA_80B69E68)) as i16 as i32,
        platform::read_u16(rel(DATA_80B69E6A)) as i16,
        value[0] as i16 as i32,
        actor + DaEnUnizoo::OFFSET_SWAY_Y,
    );
    urchin_advance_angle_by_toggle_delta_80b17620(
        actor,
        (unz.sway_y() as u16) as i16 as i32,
        actor + DaEnUnizoo::OFFSET_DIR_Y,
        value.as_mut_ptr() as usize,
    );
    body.angle().set_y(value[0] as i16);
}

/// Refreshes the chr animation of the model and reports success.
///
/// # Original
/// - Ghidra: `FUN_80b16580` at `0x80B16580` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16580_FUN_80b16580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x54C` is the holder whose vtable is read.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls the holder's slot `+0x14` with `r3 = this + 0x54C` (`lwzu`).
///
/// # Safety
/// `+0x54C` must be a live holder.
///
/// # Confidence
/// high - the `lwzu`/`bctrl` sequence and the literal return are exact.
pub unsafe fn da_en_unizoo_draw_80b16580(this: usize) -> u32 {
    w131_vt(this + DaEnUnizoo::OFFSET_BODY_MDL, 0x14);
    1
}

/// Refreshes the tex-pattern holder when the gate is clear, then refreshes the model.
///
/// # Original
/// - Ghidra: `FUN_80b16ee0` at `0x80B16EE0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16ee0_FUN_80b16ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x628` is the gate word, `+0x5C4` and `+0x54C` the
///   two holders.
///
/// # Side effects
/// Calls `+0x5C4` slot `+0x14` with `r3 = this + 0x5C4` when `+0x628 == 0`, then
/// always calls `+0x54C` slot `+0x1C` with `r3 = this + 0x54C`.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// high - both `lwzu`/`lwz` receiver adjustments and the gate are literal.
pub unsafe fn urchin_refresh_tex_pat_and_model_80b16ee0(this: usize) {
    let unz = DaEnUnizoo::at(this);
    if unz.variant() == 0 {
        w131_vt(unz.tex_anm_addr() as usize, 0x14);
    }
    w131_vt(this + DaEnUnizoo::OFFSET_BODY_MDL, 0x1C);
}

/// Arms the reaction state once when the controller is present: sets the react and hover flags and
/// the react timer.
///
/// # Original
/// - Ghidra: `FUN_80b17340` at `0x80B17340` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17340_FUN_80b17340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x64C`/`+0x650`/`+0x654` are the three state words
///   and `+0x668` the flag byte.
///
/// # Side effects
/// When `0x800665A0(*(0x80429D40))` returns non-zero and `+0x64C` is still
/// zero, writes `+0x64C = 1`, `+0x650 = 1`, `+0x668 = 0` and `+0x654 = 2`.
///
/// # Safety
/// The controller pointer at `0x80429D40` must be live.
///
/// # Confidence
/// high - the guard and all four stores are literal.
pub unsafe fn urchin_arm_reaction_once_80b17340(this: usize) {
    let unz = DaEnUnizoo::at(this);
    let controller = call1(
        W131_FN_800665A0,
        platform::read_u32(PTR_80429D40),
    );
    if controller != 0 && unz.react_on() == 0 {
        unz.set_react_on(1);
        unz.set_hover_on(1);
        unz.set_hover_flip(0);
        unz.set_react_timer(2);
    }
}

/// Allocates the actor, runs the dEn_c constructor, installs its vtables, and creates the heap,
/// model, chr animation, texture-pattern holder and allocator.
///
/// # Original
/// - Ghidra: `FUN_80b15de0` at `0x80B15DE0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15de0_FUN_80b15de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - None; the allocator is called with the fixed size `0x670`.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Installs the `0x80B6A168` class vtable and the `0x80B6A3E8` `+0x524`
/// sub-object vtable, initialises the `+0x52C` holder, the `+0x54C` list and the
/// `+0x58C` animation holder, installs the two `+0x5C4` slot vtables and
/// initialises `+0x5D0`, then zeroes `+0x548` and `+0x5EC`.
///
/// # Safety
/// The allocator, `0x80094E80` and the four sub-object initialisers must be
/// available.
///
/// # Confidence
/// high - every vtable word and field is literal; `0x80094E80` takes `r3 =
/// actor` (set once by the allocator's return).
pub unsafe fn da_en_unizoo_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x670) as usize;
    let unizoo = DaEnUnizoo::at(actor as usize);
    if actor == 0 {
        return 0;
    }
    call1(D_EN_CT, actor as u32);
    platform::write_u32(actor + VPTR, rel(VTABLE_80B6A168));
    platform::write_u32(unizoo.unk_524_addr() as usize, rel(VTABLE_80B6A3E8));
    unizoo.set_unk_528(actor as u32);
    call1(D_HEAP_ALLOCATOR_CT, unizoo.heap_addr());
    unizoo.set_res_file(0);
    call1(MDL_CT, (actor + DaEnUnizoo::OFFSET_BODY_MDL) as u32);
    call1(FANM_CT, unizoo.chr_anm_addr());
    platform::write_u32(unizoo.chr_anm_addr() as usize, rel(VTABLE_80B330E0));
    platform::write_u32(unizoo.tex_anm_addr() as usize, VTABLE_803295D8);
    platform::write_u32(actor + DaEnUnizoo::OFFSET_TEX_ANM + 4, 0);
    platform::write_u32(actor + DaEnUnizoo::OFFSET_TEX_ANM + 8, 0);
    call1(M_ALLOCATOR_CT, (actor + DaEnUnizoo::OFFSET_TEX_ANM + 12) as u32);
    platform::write_u32(unizoo.tex_anm_addr() as usize, VTABLE_80329548);
    unizoo.set_unk_5ec(0);
    actor
}

// --- 125n. `0x80B174F0` five-step vertical ramp ------------------------------

/// Ramps the scale between 1.5 and 2.0 in steps of 0.25, alternating direction on each step, and
/// mirrors the value into the y and z scale; ends the ramp after six steps.
///
/// # Original
/// - Ghidra: `FUN_80b174f0` at `0x80B174F0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b174f0_FUN_80b174f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x638` the ramp gate, `+0x63C` the step counter and
///   `+0xDC` the ramped value.
///
/// # Returns
/// `1` while the ramp continues, `0` when the gate is clear or the counter
/// passes `5`.
///
/// # Side effects
/// Writes `+0xDC`, `+0xE0`, `+0xE4`, `+0x63C` and (on retirement) `+0x638`.
///
/// # Safety
/// None beyond `this`: the body only touches its own words and the shared
/// float block.
///
/// # Confidence
/// high - the two clamps, the parity test, the `6` comparison and all four
/// constants (`0.25`, `1.5`, `2.0`, `+0x638`) are literal.
pub unsafe fn urchin_ramp_scale_80b174f0(this: usize) -> u32 {
    let unz = DaEnUnizoo::at(this);
    let body = DBaseActor::at(this);
    let base = rel(TABLE_80B32230);
    if unz.ramp_on() == 0 {
        return 0;
    }

    let step = (unz.ramp_step() as u32);
    if step & 1 == 0 {
        let next = body.scale().x() + read_f32(base + 0xB0);
        body.scale().set_x(next);
        if next >= read_f32(base + 0xE8) {
            body.scale().set_x(read_f32(base + 0xE8));
            unz.set_ramp_step((step.wrapping_add(1)) as i32);
        }
    } else {
        let next = body.scale().x() - read_f32(base + 0xB0);
        body.scale().set_x(next);
        if next <= read_f32(base + 0xD8) {
            body.scale().set_x(read_f32(base + 0xD8));
            unz.set_ramp_step((step.wrapping_add(1)) as i32);
        }
    }

    let value = body.scale().x();
    body.scale().set_y(value);
    body.scale().set_z(value);
    // observed: `cmpwi r0,6` / `blt` (signed).
    if ((unz.ramp_step() as u32) as i32) > 5 {
        unz.set_ramp_on(0);
        return 0;
    }
    1
}

// --- 125q. `0x80B173B0` side-clamped vertical ramp ---------------------------

/// Clamps a vertical value against the actor's band, steps it toward the band edge it is on, and
/// flips the facing side when it hits the top or bottom edge; at the top in mode 1 it probes the
/// ground and raises a stage effect.
///
/// # Original
/// - Ghidra: `FUN_80b173b0` at `0x80B173B0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b173b0_FUN_80b173b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x604`/`+0x608` the band, `+0x60C` the direction
///   split, `+0x348` the side byte and `+0x628` the mode.
/// - `value`: the incoming `f1` (`r3` holds `this`; Ghidra swaps the two).
///
/// # Returns
/// The stepped value, `f1`.
///
/// # Side effects
/// Writes `+0x348`; in mode 1 it may run `0x80075270` and `0x80078410`.
///
/// # Safety
/// The scene manager `0x80429DD0` and the ground probe must be valid whenever
/// the top clamp fires in mode 1.
///
/// # Confidence
/// high - the band arithmetic, the `0.0625`/`0.125`/`0.5` constants and both
/// clamps are literal; the double-precision staging in the export only widens
/// the intermediate values.
pub unsafe fn urchin_step_position_in_band_and_flip_facing_80b173b0(this: usize, value: f32) -> f32 {
    let unz = DaEnUnizoo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let base = rel(TABLE_80B32230);
    let at_or_below = value <= unz.band_axis();
    let mut step = if at_or_below {
        value - unz.band_lo()
    } else {
        unz.band_hi() - value
    };
    step = step * read_f32(base + 0xDC) + read_f32(base + 0xE0);
    if step >= read_f32(base + 0x9C) {
        step = read_f32(base + 0x9C);
    }
    if act.facing() == 0 {
        step = -step;
    }
    let mut out = value + step;

    if at_or_below {
        let bottom = unz.band_lo();
        if out <= bottom {
            act.set_facing(1);
            out = bottom;
        }
    } else {
        let top = unz.band_hi();
        if out >= top {
            out = top;
            act.set_facing(0);
            if unz.variant() == 1 {
                let mut probe = crate::platform::GuestLocal::<f32>::new( 0.0f32);
                let _ = w143_ground_probe(
                    body.pos().x(),
                    body.pos().y() - read_f32(base + 0xE4),
                    act.layer() as u32,
                    (probe.as_mut_ptr() as *mut f32) as u32,
                );
                w143_stage_effect(
                    body.pos().x(),
                    *probe,
                    platform::read_u32(DAT_80429DD0),
                    4,
                );
            }
        }
    }

    out
}

// --- 125r. `0x80B171B0` timer, effect and hover step -------------------------

/// Runs the actor's two effect timers, emits the periodic stage effects, and ramps the hover height
/// up and down in mode 1.
///
/// # Original
/// - Ghidra: `FUN_80b171b0` at `0x80B171B0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b171b0_FUN_80b171b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x624` the effect timer, `+0x64C`/`+0x654` the second
///   timer pair, `+0x650`/`+0x668` the hover gate and its flip, `+0x628` the
///   mode, `+0x5F8`/`+0x5FC` the effect position.
///
/// # Side effects
/// Writes the four timer/flip words and `+0x614`; runs [`urchin_arm_reaction_once_80b17340`] and up to
/// two `0x80078470` stage effects.
///
/// # Safety
/// The scene manager `0x80429DD0` and the actor must be live.
///
/// # Confidence
/// medium - both timer machines, the `0x40` reload and the `0.05`/`1.5`/`1.0`
/// ramp are literal; `0x80078470` is an unnamed stage helper, so its effect
/// role is inferred from the same call shape in the neighbouring bodies.
pub unsafe fn urchin_run_effect_timers_and_mouth_scale_cycle_80b171b0(this: usize) {
    let unz = DaEnUnizoo::at(this);
    platform::in_frame(rel(0x80B1_7340u32), || urchin_arm_reaction_once_80b17340(this));

    if unz.fx_timer() != 0 {
        unz.set_fx_timer(unz.fx_timer().wrapping_sub(1));
    }
    if unz.fx_timer() == 0 {
        unz.set_fx_timer(0x40);
        let kind = if unz.variant() == 1 {
            3
        } else {
            1
        };
        let _ = call5_f64x2(
            FN_80078470,
            unz.fx_x() as f64,
            unz.fx_y() as f64,
            platform::read_u32(DAT_80429DD0),
            kind,
            1,
        );
    }

    if unz.react_on() != 0 {
        if unz.react_timer() != 0 {
            unz.set_react_timer(unz.react_timer().wrapping_sub(1));
        }
        if unz.react_timer() != 0 {
            let kind = if unz.variant() == 1 {
                3
            } else {
                1
            };
            let _ = call5_f64x2(
                FN_80078470,
                unz.fx_x() as f64,
                unz.fx_y() as f64,
                platform::read_u32(DAT_80429DD0),
                kind,
                10,
            );
            if unz.react_timer() == 1 {
                unz.set_react_on(0);
                unz.set_react_timer(0);
            }
        }
    }

    let base = rel(TABLE_80B32230);
    if unz.hover_on() != 0 && unz.variant() == 1 {
        if unz.hover_flip() == 0 {
            let next = unz.mouth_scale() + read_f32(base + 0xD4);
            unz.set_mouth_scale(next);
            if next >= read_f32(base + 0xD8) {
                unz.set_mouth_scale(read_f32(base + 0xD8));
                unz.set_hover_flip(1);
            }
        } else {
            let next = unz.mouth_scale() - read_f32(base + 0xD4);
            unz.set_mouth_scale(next);
            if next <= read_f32(base + 0x84) {
                unz.set_mouth_scale(read_f32(base + 0x84));
                unz.set_hover_on(0);
                unz.set_hover_flip(0);
            }
        }
    }
}

// --- 128c.5 `0x80B162C0` Unizo move handler ---------------------------------

/// Runs the Unizo move handler: defers while its counter runs, sets the animation rates, updates
/// the collision size from the scale, commits the node matrix, runs the timer and effect helper
/// when the state allows, and always ends with the screen-out check.
///
/// # Original
/// - Ghidra: `FUN_80b162c0` at `0x80B162C0` (704 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b162c0_FUN_80b162c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Unizo actor; `+0x394` the state machine, `+0x58C` the blend
///   holder, `+0x5C4` the animation holder, `+0x610` the base speed,
///   `+0xDC`/`+0xE0` the scale pair, `+0x628` the mode word, `+0x634` the defer
///   counter, `+0x16C`/`+0x170` the two output speeds.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Two animation calls, one state-machine step and the two step helpers.
///
/// # Safety
/// The `+0x394` machine, both holders and their vtables must be constructed.
///
/// # Confidence
/// high - the export recovers the whole body; the three descriptor probes and
/// both `3.0` products are literal.
pub unsafe fn da_en_unizoo_execute(this: usize) -> u32 {
    let unz = DaEnUnizoo::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if (unz.defer_timer() as i32) != 0 {
        unz.set_defer_timer(((unz.defer_timer() as i32) - 1) as u32);
    }

    if (unz.variant() as i32) == 0 {
        call2_f64(
            BANM_SET_RATE,
            ro_f32(F_1_2) as f64,
            unz.chr_anm_addr(),
        );
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(F_1_2) as f64,
            unz.tex_anm_addr(),
            0,
        );
    } else {
        call2_f64(
            BANM_SET_RATE,
            ro_f32(F_1_3) as f64,
            unz.chr_anm_addr(),
        );
    }

    w141_vcall0(multi.state_mgr_addr(), 0x10);

    let first = w146_state_is(this, rel(STATE_WAIT)) != 0
        || w146_state_is(this, rel(STATE_UDMOVE)) != 0;
    if first || w146_state_is(this, rel(STATE_LRMOVE)) != 0 {
        call1(rel(W146_FN_80B16F40), this as u32);
    }

    let scale = ro_f32(F_3);
    let base = unz.cc_base();
    if (unz.variant() as i32) == 1 {
        // observed: `base * +0xE0` first, then `scale *`.
        act.cc().set_unk_28(scale * (base * body.scale().y()));
        act.cc().set_unk_24(scale * (base * body.scale().x()));
    } else {
        act.cc().set_unk_28(base * body.scale().y());
        act.cc().set_unk_24(base * body.scale().x());
    }

    call1(rel(W146_FN_80B16BA0), this as u32);

    if w146_state_is(this, rel(STATE_WAIT)) != 0
        || w146_state_is(this, rel(STATE_UDMOVE)) != 0
        || w146_state_is(this, rel(STATE_LRMOVE)) != 0
    {
        platform::in_frame(rel(0x80B1_71B0u32), || urchin_run_effect_timers_and_mouth_scale_cycle_80b171b0(this));
    }

    call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 0);
    1
}

// --- 129b.7 `0x80B16060` `0x11D`-variant initialiser ------------------------

/// Initialises the actor's variant from its spawn record: picks the variant, sets the scale, the
/// band edges, the collision and the visible box, then enters the matching initial state.
///
/// # Original
/// - Ghidra: `FUN_80b16060` at `0x80B16060` (608 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16060_FUN_80b16060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+8` variant word, `+4` descriptor, `+0x618` slot,
///   `+0x148` render block.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the variant flag, side/slot fields, colour triple, span and render
/// scale, and switches state through `+0xD4`.
///
/// # Safety
/// `this` must be the allocated actor and `0x80B16CE0` callable.
///
/// # Confidence
/// high - every store and call is literal. The raw stream resolves the three
/// state descriptors to `0x80B78EB8/0x80B78EF8/0x80B78F38` (the specification
/// page prints `0x80B68Exx`; the `lis 0x80B7` + `addi -0x7158` pair at
/// `0x80B1607C/0x80B16098` wins).
pub unsafe fn da_en_unizoo_create_80b16060(this: usize) -> u32 {
    let unz = DaEnUnizoo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    unz.set_variant(0);
    if unz.unk_8() == 0x11D {
        unz.set_variant(1);
    }

    let word = unz.unk_4();
    act.set_facing(((word >> 8) & 0xF) as u8);
    let variant = (word >> 4) & 0xF;
    unz.set_axis_sel(word & 0xF);
    unz.set_mouth_scale(ro_f32(F_1_4));

    call1(rel(0x80B1_6CE0), this as u32);

    let is_variant = unz.variant() == 1;
    let colour = if is_variant {
        ro_f32(F_1_5)
    } else {
        ro_f32(F_1_6)
    };
    body.scale().set_x(colour);
    body.scale().set_y(colour);
    body.scale().set_z(colour);
    if !is_variant {
        call4(D_ICE_MNG_SET_ICE_STATUS, unz.unk_484_addr(), 2, 0, 5);
    }

    let half_span = ro_f32(F_16);
    let axis = if unz.axis_sel() == 0 {
        body.pos().y()
    } else {
        body.pos().x()
    };
    unz.set_band_axis(axis);
    unz.set_band_lo(axis - half_span * variant as f32);
    unz.set_band_hi(axis + half_span * variant as f32);

    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        rel(0x80B3_2290),
    );
    act.cc().set_unk_9e(1);
    call1(D_CC_ENTRY, act.cc().addr);

    if unz.variant() == 1 {
        act.cc().set_unk_38(act.cc().unk_38() | 0x100);
    }

    unz.set_cc_base(ro_f32(F_14_2));
    act.visible_offset().set_x(ro_f32(F_0_2));
    act.visible_offset().set_y(ro_f32(F_0_4));
    act.visible_size().set_x(ro_f32(F_32));
    act.visible_size().set_y(ro_f32(F_16_2));
    let scale = ro_f32(F_80) + read_f32(0x8042_BB08);
    act.set_unk_340(scale);
    act.set_unk_344(scale);
    act.set_unk_36d(0);

    if variant == 0 {
        unz.set_axis_sel(2);
        switch_state(this, rel(STATE_WAIT_2 as usize));
    } else if unz.axis_sel() == 0 {
        switch_state(this, rel(STATE_UDMOVE_2 as usize));
    } else {
        switch_state(this, rel(STATE_LRMOVE_2 as usize));
    }
    1
}

// --- 129b.9 `0x80B16F40` angle to travel-vector step ------------------------

/// Turns the vector to the target into the two facing angles: far targets are chased back to level,
/// near targets get angle steps and an eye velocity from the yaw.
///
/// # Original
/// - Ghidra: `FUN_80b16f40` at `0x80B16F40` (560 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16f40_FUN_80b16f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x628` variant flag, `+0x102`/`+0x100` angles,
///   `+0x5F0`/`+0x5F4` velocity words.
///
/// # Side effects
/// Writes the two velocity words and the two angle bytes; may zero them.
///
/// # Safety
/// `0x80064740`, `0x8006CED0` and `this` must be live.
///
/// # Confidence
/// high - both `qr3` sites are `(f32)(u16)` and the six ratio constants are
/// literal words in this REL.
pub unsafe fn urchin_turn_toward_nearest_player_80b16f40(this: usize) {
    let unz = DaEnUnizoo::at(this);
    let body = DBaseActor::at(this);
    let mut vec = GuestLocal::at_frame_unwritten(0x18, [0u32; 2]);
    let target = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, vec.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }

    if unz.variant() == 0 {
        let mut conv = GuestLocal::at_frame_unwritten(0x20, [0u32; 3]);
        call2(D_BASE_ACTOR_GET_CENTER_POS, conv.as_mut_ptr() as u32, target as u32);
        let dy = (f32::from_bits(conv[1]) - body.pos().y()).abs();
        let dx = (f32::from_bits(conv[0]) - body.pos().x()).abs();
        let distance = call1_f64_ret_f64(MATH_SQRT, (dx * dx + dy * dy) as f64) as f32;
        if distance.abs() > ro_f32(F_150) {
            let mut pitch = GuestLocal::at_frame(0xE, (body.angle().y() as u16) as i16);
            call3(
                S_LIB_CHASE_ANGLE,
                ((pitch.as_mut_ptr() as *mut i16)) as u32,
                0,
                0x100,
            );
            body.angle().set_y((*pitch as u16) as i16);
            let mut heading = GuestLocal::at_frame(0xE, (body.angle().x() as u16) as i16);
            call3(
                S_LIB_CHASE_ANGLE,
                ((heading.as_mut_ptr() as *mut i16)) as u32,
                0,
                0x100,
            );
            body.angle().set_x((*heading as u16) as i16);
            return;
        }
    }

    let yaw = call2_f64_f64(
        C_M_ATAN2S,
        -(f32::from_bits(vec[0]) as f64),
        f32::from_bits(vec[1]) as f64,
    ) as i16;
    let unit = ro_f32(F_0_003906);
    let phase = (yaw as u16) as f32 * unit;
    let sine = w147_sin16(phase);
    unz.set_eye_dy(ro_f32(F_1_5_2) * ro_f32(F_0_25) * (ro_f32(F_4) * sine));
    let cosine = w147_cos16((yaw as u16) as f32 * ro_f32(F_0_003906));
    unz.set_eye_dx(ro_f32(F_4) * cosine);

    let variant = unz.variant() == 1;
    let (wrap, numerator, denominator) = if variant {
        (
            0x100,
            ro_f32(F_910_2),
            ro_f32(F_48),
        )
    } else {
        (
            0x80,
            ro_f32(F_2000),
            ro_f32(F_48_2),
        )
    };
    let step = ((f32::from_bits(vec[0]) * numerator) / denominator) as i32;
    let mut pitch = GuestLocal::at_frame(0xC, (body.angle().y() as u16) as i16);
    call3(
        S_LIB_CHASE_ANGLE,
        ((pitch.as_mut_ptr() as *mut i16)) as u32,
        step as i16 as u32,
        wrap,
    );
    body.angle().set_y((*pitch as u16) as i16);

    let (wrap2, numerator2, denominator2) = if unz.variant() == 1 {
        (
            0x100,
            ro_f32(F_910_2),
            ro_f32(F_48),
        )
    } else {
        (
            0x80,
            ro_f32(F_2800),
            ro_f32(F_48_3),
        )
    };
    let step = ((-f32::from_bits(vec[1]) * numerator2) / denominator2) as i32;
    let mut heading = GuestLocal::at_frame(0xC, (body.angle().x() as u16) as i16);
    call3(
        S_LIB_CHASE_ANGLE,
        ((heading.as_mut_ptr() as *mut i16)) as u32,
        step as i16 as u32,
        wrap2,
    );
    body.angle().set_x((*heading as u16) as i16);
}

// --- 130b.9 `0x80B16CE0` `unizo` / `unizoBig` binder ------------------------

/// Loads the model resource for the variant and binds its model, animation and texture-pattern
/// holders at their clip and animation tables.
///
/// # Original
/// - Ghidra: `FUN_80b16ce0` at `0x80B16CE0` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16ce0_FUN_80b16ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x628` variant word (0 or 1), `+0x52C` fixed-size
///   holder, `+0x548` resource, `+0x54C` model, `+0x58C` animation,
///   `+0x5C4` texture-pattern holder.
///
/// # Side effects
/// Loads the brres resource and binds five holders; no other state.
///
/// # Safety
/// The archive global and all five holders must be valid.
///
/// # Confidence
/// high - the five pointer tables, the two bind kinds and both rates were read
/// from the cited addresses; the only `bctrl` is the model's own `+0x18` slot.
pub unsafe fn urchin_load_variant_model_and_anims_80b16ce0(this: usize) {
    let unz = DaEnUnizoo::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        unz.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let variant = unz.variant() as usize;
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        platform::read_u32(rel(0x80B6_9E90) + variant * 4),
        platform::read_u32(rel(0x80B6_9EC0) + variant * 4),
    );
    unz.set_res_file(resource);

    let mut clip = GuestLocal::new([0u32; 1]);
    clip[0] = call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnUnizoo::OFFSET_RES_FILE) as u32,
        platform::read_u32(rel(0x80B6_9EC8) + variant * 4),
    );
    call6(
        MDL_CREATE,
        (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32,
        clip.as_ptr() as usize as u32,
        unz.heap_addr(),
        platform::read_u32(rel(0x80B3_22E8) + variant * 4),
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32);
    if variant == 1 {
        call2(MDL_SET_CALLBACK, (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32, unz.unk_524_addr());
    }

    let mut animation = GuestLocal::new([0u32; 1]);
    animation[0] = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + DaEnUnizoo::OFFSET_RES_FILE) as u32,
        platform::read_u32(rel(0x80B6_9ED8) + variant * 4),
    );
    call5(
        ANM_CHR_CREATE,
        unz.chr_anm_addr(),
        clip.as_ptr() as usize as u32,
        animation.as_ptr() as usize as u32,
        unz.heap_addr(),
        0,
    );
    call4(
        ANM_CHR_SET_ANM,
        unz.chr_anm_addr(),
        (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32,
        animation.as_ptr() as usize as u32,
        0,
    );
    w148_call_f_u32x2(
        0x8016_9F80,
        ro_f32(F_1_4),
        (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32,
        unz.chr_anm_addr(),
    );

    if variant == 0 {
        let mut pattern = GuestLocal::new([0u32; 1]);
        pattern[0] = call2(
            RES_FILE_GET_RES_ANM_TEX_PAT,
            (this + DaEnUnizoo::OFFSET_RES_FILE) as u32,
            platform::read_u32(rel(0x80B6_9EE0)),
        );
        call6(
            ANM_TEX_PAT_CREATE,
            unz.tex_anm_addr(),
            clip.as_ptr() as usize as u32,
            pattern.as_ptr() as usize as u32,
            unz.heap_addr(),
            0,
            1,
        );
        call5(
            ANM_TEX_PAT_SET_ANM,
            unz.tex_anm_addr(),
            (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32,
            pattern.as_ptr() as usize as u32,
            0,
            0,
        );
        let vtable = unz.body_mdl() as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32,
            unz.tex_anm_addr(),
        );
        w148_call_f_u32x2(
            0x8016_6EF0,
            ro_f32(F_1_4),
            unz.tex_anm_addr(),
            0,
        );
        w148_call_f_u32x2(
            0x8016_6F10,
            ro_f32(F_1_7),
            unz.tex_anm_addr(),
            0,
        );
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, unz.heap_addr());
}

// --- 133b.16 `0x80B16BA0` node matrix commit ---------------------------------

/// Commits the actor's position, the three angles and the scale to its transform nodes, then
/// samples the node's translation into the effect position.
///
/// # Original
/// - Ghidra: `FUN_80b16ba0` at `0x80B16BA0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16ba0_FUN_80b16ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7C` layout node, `+0x54C` animation node, `+0x628`
///   the two-animation selector, `+0x5F8..0x600` the sampled translation.
///
/// # Side effects
/// Rebuilds `+0x7C`, copies it into `+0x54C`, starts one animation and writes
/// the three sampled floats.
///
/// # Safety
/// Both nodes and the `+0x54C` holder must be constructed before the first call.
///
/// # Confidence
/// medium - the call order, the matrix words 3/7/11 and the `+0x628` select are
/// literal and match [`clampy_commit_body_matrix_and_snapshot_nodes_80a00940`]'s identical sequence; the argument roles of
/// `0x80064AF0` are `// inferred:` from that sibling.
pub unsafe fn urchin_commit_pose_transform_80b16ba0(this: usize) {
    let unz = DaEnUnizoo::at(this);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let mut position = GuestLocal::new([
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    let mut angles = GuestLocal::new([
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

    // observed: x, y, z take the address of their `s16` copy on the stack.
    let mut first_angle = GuestLocal::new([angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first_angle.as_mut_ptr() as u32,
    );
    let mut middle_angle = GuestLocal::new([angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = GuestLocal::new([angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32, body.matrix_addr());
    let mut scale = GuestLocal::new([
        en.boyo_scale().x().to_bits(),
        en.boyo_scale().y().to_bits(),
        en.boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32, 0);

    let animation = if unz.variant() == 1 {
        2
    } else {
        1
    };
    let mut matrix = GuestLocal::new([0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (this + DaEnUnizoo::OFFSET_BODY_MDL) as u32,
        animation,
        matrix.as_mut_ptr() as u32,
    );
    unz.set_fx_x(f32::from_bits(matrix[3]));
    unz.set_fx_y(f32::from_bits(matrix[7]));
    unz.set_fx_z(f32::from_bits(matrix[11]));
}

// --- 135b.3 `0x80B16A80` `daEnUnizoo_c` eye/mouth offset writer --------------

/// Offsets the eye node by the eye velocity and, in variant 1, writes the mouth node scale from the
/// mouth scale.
///
/// # Original
/// - Ghidra: `FUN_80b16a80` at `0x80B16A80` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16a80_FUN_80b16a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnUnizoo_c` owner; `+4` is the actor.
/// - `_r4`: never read by the body. It is kept so call sites stay
///   register-compatible.
/// - `holder`: the node-transform object the getter/setters act on.
/// - `node_index`: index handed to `0x8023B300`.
///
/// # Side effects
/// Writes the node translation twice (once per branch that matches).
///
/// # Safety
/// `holder` and the resolved node must be live; `this + 4` must point at the
/// actor.
///
/// # Confidence
/// high - six direct calls, both literal node names and the `0.25f` bias are
/// present in the raw stream, including the swapped `+0x5F4`/`+0x5F0` order.
pub unsafe fn urchin_node_callback_eye_mouth_80b16a80(this: usize, _r4: u32, holder: usize, node_index: u32) {
    let unizoo = DaEnUnizoo::at(this);
    let node = crate::platform::call2(RES_MDL_GET_RES_NODE_8023B300, node_index, _r4) as usize;
    let name_offset = platform::read_u32(node + 8);
    let name = if name_offset != 0 {
        node.wrapping_add(name_offset as usize)
    } else {
        0
    };

    if call2(STRCMP, name as u32, rel(STR_EYE) as u32) == 0 {
        let mut translation = GuestLocal::new([0f32; 3]);
        call2(
            CHR_ANM_RESULT_GET_TRANSLATE,
            holder as u32,
            translation.as_mut_ptr() as u32,
        );
        let actor = unizoo.unk_4() as usize;
        // observed: x takes `0.25 + [+0x5F4]`, y takes `[+0x5F0]`; the two
        // fields are swapped relative to the obvious x-then-y order.
        translation[0] += ro_f32(F_0_25_2) + DaEnUnizoo::at(actor as usize).eye_dx();
        translation[1] += DaEnUnizoo::at(actor as usize).eye_dy();
        call2(
            CHR_ANM_RESULT_SET_TRANSLATE,
            holder as u32,
            translation.as_ptr() as u32,
        );
    }

    let actor = unizoo.unk_4() as usize;
    if DaEnUnizoo::at(actor as usize).variant() == 1 {
        let name_offset = platform::read_u32(node + 8);
        let second_name = if name_offset != 0 {
            node.wrapping_add(name_offset as usize)
        } else {
            0
        };
        if call2(STRCMP, second_name as u32, rel(STR_MOUTH) as u32) == 0 {
            let value = DaEnUnizoo::at(actor as usize).mouth_scale();
            let translation = GuestLocal::new([value, value, value]);
            call2(
                CHR_ANM_RESULT_SET_SCALE,
                holder as u32,
                translation.as_ptr() as u32,
            );
        }
    }
}
