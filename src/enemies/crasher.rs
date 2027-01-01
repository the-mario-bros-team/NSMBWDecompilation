//! `daEnCrasher_c`: 38 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;

/// Module data at `0x80B2_C858`.
const SPEED_SIDES: usize = 0x80B2_C858;
/// Module data at `0x8042_C1A4`.
const MAIN_SIDE_ANGLES: usize = 0x8042_C1A4;
/// Module data at `0x80B2_C8C4`.
const ZERO: usize = 0x80B2_C8C4;
/// Module data at `0x80B2_C974`.
const PROXIMITY: usize = 0x80B2_C974;
/// Module data at `0x80B2_C960`.
const EIGHTY: usize = 0x80B2_C960;
/// Module data at `0x80B2_C978`.
const LATERAL_CLAMP: usize = 0x80B2_C978;
/// Module data at `0x80B2_C8BC`.
const TWO: usize = 0x80B2_C8BC;
/// Module data at `0x80B2_C97C`.
const RECOIL: usize = 0x80B2_C97C;
/// Module data at `0x80B2_C868`.
const ANGLE_SIDES: usize = 0x80B2_C868;
/// Module data at `0x80B2_C980`.
const ATTACK_RATE: usize = 0x80B2_C980;
/// Module data at `0x80B2_C984`.
const DAMAGE_STEP: usize = 0x80B2_C984;
/// Module data at `0x80B2_C860`.
const TURN_SPEEDS: usize = 0x80B2_C860;
/// Module data at `0x80B2_C8C8`.
const HALF: usize = 0x80B2_C8C8;
/// Module data at `0x80B2_C8D0`.
const ATTACK_RECORD: usize = 0x80B2_C8D0;
/// Module data at `0x80B2_C8F0`.
const CHILD_PLACE: usize = 0x80B2_C8F0;
/// Module data at `0x80B2_C8A4`.
const ONE: usize = 0x80B2_C8A4;
/// Module data at `0x80B2_C8F8`.
const REVERSE: usize = 0x80B2_C8F8;
/// Module data at `0x80B2_C958`.
const RUN_BLEND: usize = 0x80B2_C958;
/// Module data at `0x80B4_2850`.
const CLIP_NAMES: usize = 0x80B4_2850;
/// Module data at `0x80B2_C944`.
const CLIP_MODES: usize = 0x80B2_C944;
/// Module data at `0x80B7_101C`.
const SOUND_READY: usize = 0x80B7_101C;
/// Module data at `0x80B7_0FF8`.
const SOUND_IDS: usize = 0x80B7_0FF8;
/// Module data at `0x80B2_C95C`.
const SHAPE_Z: usize = 0x80B2_C95C;
/// Module data at `0x80B2_C8B4`.
const VOLUME_EXTENT: usize = 0x80B2_C8B4;
/// Module data at `0x80B2_C86C`.
const ANGLE_STEPS: usize = 0x80B2_C86C;
/// Module data at `0x80B2_C964`.
const BLEND_STEP: usize = 0x80B2_C964;
/// Module data at `0x80B2_C968`.
const BLEND_LOW: usize = 0x80B2_C968;
/// Module data at `0x80B2_C96C`.
const BLEND_LOW_CLAMP: usize = 0x80B2_C96C;
/// Module data at `0x80B2_C970`.
const BLEND_HIGH: usize = 0x80B2_C970;
/// Module data at `0x80B2_C8A4`.
const F32_80B2C8A4: usize = 0x80B2_C8A4;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DBaseActor, DEn, DaEnCrasher, DaEnCrasherChild, DaEnCrasherEvent, DaEnCrasherEventArg, DaEnCrasherEventHeader};

/// daEnCrasher_c::StateID_Walk (states.txt).
const STATE_CRASHER_WALK: usize = 0x80B7_0DC8;
/// daEnCrasher_c::StateID_Turn (states.txt).
const STATE_CRASHER_TURN: usize = 0x80B7_0E08;
/// daEnCrasher_c::StateID_Wait (states.txt).
const STATE_CRASHER_WAIT: usize = 0x80B7_0E48;
/// daEnCrasher_c::StateID_AttackJump (states.txt).
const STATE_CRASHER_ATTACK_JUMP: usize = 0x80B7_0E88;
/// daEnCrasher_c::StateID_AttackWalk (states.txt).
const STATE_CRASHER_ATTACK_WALK: usize = 0x80B7_0EC8;
/// daEnCrasher_c::StateID_ChangeWalkWait (states.txt).
const STATE_CRASHER_CHANGE_WALK_WAIT: usize = 0x80B7_0F08;
/// daEnCrasher_c::StateID_Damege (states.txt).
const STATE_CRASHER_DAMAGE: usize = 0x80B7_0F48;
/// daEnCrasher_c::StateID_DieFumi (states.txt).
const STATE_CRASHER_DIE_FUMI: usize = 0x80B7_0F84;
/// daEnCrasher_c::StateID_DieFall (states.txt).
const STATE_CRASHER_DIE_FALL: usize = 0x80B7_0FC4;
/// Model archive name string "crasher".
const STR_CRASHER: usize = 0x80B4_2818;
/// Model archive file name "g3d_crasher_brres".
const STR_G3D_CRASHER_BRRES: usize = 0x80B4_2804;
/// Module data at `0x80B7_0E08`.
const STATE_TURN: usize = 0x80B7_0E08;
/// Module data at `0x80B7_0DC8`.
const STATE_WALK: usize = 0x80B7_0DC8;
/// Module data at `0x80B7_0E88`.
const STATE_ATTACK_JUMP: usize = 0x80B7_0E88;
/// Module data at `0x80B7_0E48`.
const STATE_WAIT: usize = 0x80B7_0E48;
/// Module data at `0x80B7_0EC8`.
const STATE_ATTACK_WALK: usize = 0x80B7_0EC8;
/// Module data at `0x80B7_0F08`.
const STATE_CHANGE_WALK_WAIT: usize = 0x80B7_0F08;
/// Module data at `0x80B4_2868`.
const VTABLE_80B42868: u32 = 0x80B4_2868;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9518`.
const VTABLE_80329518: u32 = 0x8032_9518;
/// Module data at `0x8035_7BF4`.
const STATE_80357BF4: u32 = 0x8035_7BF4;
/// Module data at `0x8035_7BB4`.
const STATE_80357BB4: u32 = 0x8035_7BB4;
/// Module data at `0x8042_9D60`.
const DATA_80429D60: usize = 0x8042_9D60;
/// Module data at `0x80B7_0F48`.
const STATE_DAMAGE: usize = 0x80B7_0F48;
/// Module data at `0x8042_A310`.
const DATA_8042A310: usize = 0x8042_A310;
/// Module data at `0x8042_9FB0`.
const DATA_80429FB0: usize = 0x8042_9FB0;
/// Module data at `0x8042_9D5C`.
const DATA_80429D5C: usize = 0x8042_9D5C;


/// `Walk` entry: bind the `walk` clip and seed the wander timer.
///
/// # Original
/// - Ghidra: `FUN_80a48b20` at `0x80A48B20` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48b20_FUN_80a48b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip, writes `+0xE8`, `+0x688` and `+0x696`, and draws one
/// random number.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the guard, the per-side speed and the random timer are literal.
pub unsafe fn da_en_crasher_initialize_state_walk(actor: usize) {
    let crasher = DaEnCrasher::at(actor);
    if crasher.clip_slot() != 0 {
        platform::in_frame(crate::platform::rel(0x80A4_8520u32), || crasher_bind_clip_by_slot_80a48520(actor, 0));
    }

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(SPEED_SIDES) + w109_side(actor) * 4));

    let random = call1(D_GAME_COM_RND_INT, 0x40);
    crasher.set_wander_timer(((random & 0x3F) + 0x60) as u16);
    crasher.set_unk_696(0);
}

/// `Walk` frame: steer along the side angle, clamp laterally and pick the next
/// state.
///
/// The base motion runs, the side angle is stepped, a ground contact zeroes the
/// vertical speed and switches to `Turn`. A target that is in `AttackWalk`
/// inside the `240.0`/`80.0` proximity also turns. The actor is clamped to
/// `+0x678 +/- 48.0`; reaching either bound turns as well. When the `+0x688`
/// wander timer expires and the target is in `AttackWalk`, a fresh `0x20..0x5F`
/// timer is drawn and the actor waits; otherwise the timer is decremented. The
/// model slot steps last.
///
/// # Original
/// - Ghidra: `FUN_80a48ba0` at `0x80A48BA0` (596 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48ba0_FUN_80a48ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0xAC`, `+0xEC`, `+0x688`, `+0x102`; may switch state.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the `+0x394` query's role is
/// inferred from [`crasher_is_attack_state_on_frame_0_or_12_80a487e0`], which uses the same shape.
pub unsafe fn da_en_crasher_execute_state_walk(actor: usize) {
    let act = DActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    platform::in_frame(crate::platform::rel(0x80A4_8A20u32), || crasher_step_angle_y_toward_80a48a20(
        actor,
        read_i16(MAIN_SIDE_ANGLES + w109_side(actor) * 2) as i32,
        0x400,
    ));

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
    }
    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        w109_set_state(actor, crate::platform::rel(STATE_TURN));
    }

    if call3_f64_f64(
        D_EN_AREA_XY_CHECK,
        read_f32(crate::platform::rel(PROXIMITY)) as f64,
        read_f32(crate::platform::rel(EIGHTY)) as f64,
        actor as u32,
    ) != 0
    {
        // observed 0x80A48C6C/0x80A48C94: the query is `r31+0x10` (Walk) and the
        // write `r31+0xD0` (AttackJump).
        if w109_matches(actor, crate::platform::rel(STATE_WALK)) != 0 {
            w109_set_state(actor, crate::platform::rel(STATE_ATTACK_JUMP));
        }
    }

    let clamp = read_f32(crate::platform::rel(LATERAL_CLAMP));
    let center = crasher.clamp_center();
    let low = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() <= center - clamp;
    if low {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(center - clamp);
    }
    let high = center + clamp <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    if high {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(center + clamp);
    }
    if low || high {
        if w109_matches(actor, crate::platform::rel(STATE_WALK)) != 0 {
            w109_set_state(actor, crate::platform::rel(STATE_TURN));
        }
    }

    if crasher.wander_timer() == 0 {
        if w109_matches(actor, crate::platform::rel(STATE_WALK)) != 0 {
            let random = call1(D_GAME_COM_RND_INT, 0x40);
            crasher.set_wander_timer(((random & 0x3F) + 0x20) as u16);
            w109_set_state(actor, crate::platform::rel(STATE_WAIT));
        }
    } else {
        let left = crasher.wander_timer().wrapping_sub(1);
        crasher.set_wander_timer(left);
    }

    invoke_slot(crasher.anim_holder_addr() as usize, 0x1C);
}

/// `Turn` frame: aim to the side angle or fall back to `Walk`.
///
/// With `+0x65C` clear, the `main.dol` side pair is tested and a hit switches to
/// `Walk`; otherwise the side angle is stepped with `0x800`. The model slot
/// steps last.
///
/// # Original
/// - Ghidra: `FUN_80a48e40` at `0x80A48E40` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48e40_FUN_80a48e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0xEC`/`+0x102`; may switch state.
///
/// # Safety
/// The physics body and the class vtable must be live.
///
/// # Confidence
/// medium - both branches are literal; the angle helper's extra arguments are
/// restored from its other call sites.
pub unsafe fn da_en_crasher_execute_state_turn(actor: usize) {
    let act = DActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
    }
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);

    if crasher.unk_65c() == 0 {
        if call3(
            FN_80097B30,
            actor as u32,
            MAIN_SIDE_ANGLES as u32,
            (MAIN_SIDE_ANGLES + 4) as u32,
        ) != 0
        {
            w109_set_state(actor, crate::platform::rel(STATE_WALK));
        }
    } else {
        // observed 0x80A48E94: `lbz r0,0x6A2(r31)` - the side byte saved before
        // the flip at `0x80A48E00`, not the live `+0x348`.
        platform::in_frame(crate::platform::rel(0x80A4_8A20u32), || crasher_step_angle_y_toward_80a48a20(
            actor,
            read_i16(MAIN_SIDE_ANGLES + crasher.saved_side() as usize * 2) as i32,
            0x800,
        ));
    }

    invoke_slot(crasher.anim_holder_addr() as usize, 0x1C);
}

/// `Wait` entry: bind the `wait` clip and clear the wait phase.
///
/// # Original
/// - Ghidra: `FUN_80a48f20` at `0x80A48F20` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48f20_FUN_80a48f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and clears `+0x68A`, `+0x68C`, `+0x696`, `+0xE8`, `+0xEC`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder call and every store are literal.
pub unsafe fn da_en_crasher_initialize_state_wait(actor: usize) {
    let crasher = DaEnCrasher::at(actor);
    crasher.set_unk_696(0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
    platform::in_frame(crate::platform::rel(0x80A4_8520u32), || crasher_bind_clip_by_slot_80a48520(actor, 1));
    crasher.set_phase(0);
    crasher.set_phase_timer(0);
}

/// `Wait` frame: a four-phase look-around before returning to `Turn` or
/// `AttackJump`.
///
/// Phase `0` steps the tilt back to `0`. Phase `1` sweeps `+0x682` up in
/// `0x400` steps and drives `+0x680`; past `0x4000` it may arm `AttackJump`
/// (`+0x68C = 3`) when the target is inside the proximity and on the other
/// side, and `+0x680` follows the negative mirror. Phase `2` is the mirror
/// sweep. Phase `3` raises `+0x686`, clears `+0x6A1`/`+0x680` and switches to
/// `AttackJump`; any other phase clears the same pair and switches to `Turn`,
/// restoring the side byte afterwards. `+0x68A` gates the whole block and is
/// decremented while non-zero. The model slot steps last.
///
/// # Original
/// - Ghidra: `FUN_80a48f90` at `0x80A48F90` (672 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48f90_FUN_80a48f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes the tilt, `+0x680..+0x68C`, `+0x6A1`; may switch state.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// medium - the four phases and every constant are literal; the yaw
/// accumulator names and the `0x800978C0` proximity role are inferred.
pub unsafe fn da_en_crasher_execute_state_wait(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
    }
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);

    if crasher.phase_timer() == 0 {
        let phase = crasher.phase();
        if phase == 0 {
            let mut angle = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16); 8]);
            let reached = call3(S_LIB_CHASE_ANGLE, angle.as_mut_ptr() as u32, 0, 0x400);
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle[0]) as i16);
            if reached != 0 {
                crasher.set_phase(1);
                crasher.set_sweep(0);
                crasher.set_phase_timer(8);
                crasher.set_unk_6a1(1);
            }
        } else if phase == 1 {
            let sweep = crasher.sweep().wrapping_add(0x400);
            crasher.set_sweep(sweep);
            if sweep < 0x8000 {
                if sweep < 0x4001 {
                    crasher.set_unk_680(sweep);
                } else {
                    if call3_f64_f64(
                        D_EN_AREA_XY_CHECK,
                        read_f32(crate::platform::rel(PROXIMITY)) as f64,
                        read_f32(crate::platform::rel(EIGHTY)) as f64,
                        actor as u32,
                    ) != 0
                        && call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) == 0
                    {
                        crasher.set_phase(3);
                        crasher.set_phase_timer(0x20);
                    }
                    let mirror = (0x8000i32 + sweep as i32).wrapping_neg() as u16;
                    crasher.set_unk_680(mirror);
                }
            } else {
                crasher.set_unk_680(0);
                crasher.set_sweep(0);
                crasher.set_phase_timer(0x10);
                crasher.set_phase(2);
            }
        } else if phase == 2 {
            let sweep = crasher.sweep().wrapping_add(0x400);
            crasher.set_sweep(sweep);
            if sweep < 0x8000 {
                if sweep < 0x4001 {
                    crasher.set_unk_680(sweep.wrapping_neg());
                } else {
                    if call3_f64_f64(
                        D_EN_AREA_XY_CHECK,
                        read_f32(crate::platform::rel(PROXIMITY)) as f64,
                        read_f32(crate::platform::rel(EIGHTY)) as f64,
                        actor as u32,
                    ) != 0
                        && call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) != 0
                    {
                        crasher.set_phase(3);
                        crasher.set_phase_timer(0x20);
                    }
                    crasher.set_unk_680(0x8000u16.wrapping_add(sweep));
                }
            } else {
                crasher.set_unk_680(0);
                crasher.set_phase_timer(0x10);
                crasher.set_phase(4);
            }
        } else if phase == 3 {
            crasher.set_side_changed(1);
            crasher.set_unk_6a1(0);
            crasher.set_unk_680(0);
            w109_set_state(actor, crate::platform::rel(STATE_ATTACK_JUMP));
        } else {
            crasher.set_unk_6a1(0);
            crasher.set_unk_680(0);
            let side = crate::game::layouts::DActor::at(actor as usize).facing();
            w109_set_state(actor, crate::platform::rel(STATE_TURN));
            crate::game::layouts::DActor::at(actor as usize).set_facing(side);
        }
    } else {
        let left = crasher.phase_timer().wrapping_sub(1);
        crasher.set_phase_timer(left);
    }

    invoke_slot(crasher.anim_holder_addr() as usize, 0x1C);
}

/// `AttackJump` entry: bind the `run` clip and arm the jump.
///
/// # Original
/// - Ghidra: `FUN_80a49230` at `0x80A49230` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49230_FUN_80a49230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes `+0xE8`, `+0xEC`, `+0x638`, `+0x644`, `+0x670`,
/// `+0x696` and possibly `+0x65C`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder, the two speeds and the record words are literal.
pub unsafe fn da_en_crasher_initialize_state_attack_jump(actor: usize) {
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    crasher.set_unk_696(1);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(TWO)));
    platform::in_frame(crate::platform::rel(0x80A4_8520u32), || crasher_bind_clip_by_slot_80a48520(actor, 2));
    crasher.set_sound_countdown(0);
    crasher.set_unk_638(4);
    crasher.set_record_id(5);

    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr); // 80A49298 compares the whole word
    if crate::game::layouts::DActor::at(actor as usize).facing() as u32 == side {
        crasher.set_unk_65c(1);
    }
}

/// `AttackJump` frame: track the side, land into `AttackWalk` and recoil on a
/// forward hit.
///
/// A side change sets `+0x686` and clears `+0x65C`. A ground contact zeroes the
/// vertical speed and switches to `AttackWalk`; a positive `0x8006EF40` answer
/// sets `-2.0`. The side angle is then stepped, the pending side test is
/// consumed, the model slot steps and the strike-frame sound tick runs.
///
/// # Original
/// - Ghidra: `FUN_80a492d0` at `0x80A492D0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a492d0_FUN_80a492d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0x348`, `+0x686`, `+0x65C`, `+0xEC`, `+0x102`; may switch state and
/// play a sound.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// high - the side test, the ground/recoil branches and the two helper calls
/// are literal.
pub unsafe fn da_en_crasher_execute_state_attack_jump(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    let previous = crate::game::layouts::DActor::at(actor as usize).facing();
    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    if previous != side {
        crasher.set_side_changed(1);
        crasher.set_unk_65c(0);
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let grounded = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
        w109_set_state(actor, crate::platform::rel(STATE_ATTACK_WALK));
    }
    if call2(D_BC_CHECK_HEAD, act.bc().addr, grounded) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(RECOIL)));
    }
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);

    platform::in_frame(crate::platform::rel(0x80A4_8A20u32), || crasher_step_angle_y_toward_80a48a20(
        actor,
        read_i16(crate::platform::rel(ANGLE_SIDES) + w109_side(actor) * 2) as i32,
        0x400,
    ));
    platform::in_frame(crate::platform::rel(0x80A4_8970u32), || crasher_turn_while_side_changed_flag_80a48970(actor, 1));
    invoke_slot(crasher.anim_holder_addr() as usize, 0x1C);
    platform::in_frame(crate::platform::rel(0x80A4_8730u32), || crasher_play_sound_on_frame_0_or_12_80a48730(actor));
}

/// `AttackWalk` entry: bind the `run` clip and seed the attack timers.
///
/// # Original
/// - Ghidra: `FUN_80a493f0` at `0x80A493F0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a493f0_FUN_80a493f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes eight actor fields plus the animation clock.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder, the timers and the clock store are literal.
pub unsafe fn da_en_crasher_initialize_state_attack_walk(actor: usize) {
    let crasher = DaEnCrasher::at(actor);
    crasher.set_unk_696(1);
    crasher.set_attack_phase(read_f32(crate::platform::rel(ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
    crasher.set_clamp_clock(0);
    crasher.set_unk_69a(0x60);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(read_f32(crate::platform::rel(ATTACK_RATE)));
    platform::in_frame(crate::platform::rel(0x80A4_8520u32), || crasher_bind_clip_by_slot_80a48520(actor, 2));
    crasher.set_sound_countdown(0);
    call2_f64(
        BANM_SET_RATE,
        crasher.attack_phase() as f64,
        crasher.anim_clip_addr(),
    );
}

/// `AttackWalk` frame: the main attack step of `daEnCrasher_c`.
///
/// The actor is the incoming `r3` (`stw r0,0x644(r3)` before the save helper's
/// register is reused), and
/// `+0x644` receives the packed record id `0x11804101`. A side change arms the
/// `+0x69C` debounce, whose expiry flips `+0x348` and raises `+0x686`. The
/// `+0x690` and `+0x69A` clocks tick, the `+0x674` clamp step runs at zero
/// `+0x690`, `+0xF4` follows the side table and the base motion runs. Input
/// bit `0x100` reloads `+0x690 = 8`, clears `+0x674` and writes `+0xE8 = 0`,
/// `+0x69A = 0x30`. With `+0x686` clear, a target in `AttackWalk` that is
/// outside the proximity sets `+0x65C` and switches to `Walk` (no ground
/// contact) or `ChangeWalkWait` (contacted), latches `+0x678` and skips the
/// aim/test tail. The model slot steps, and the sound tick runs only when the
/// state did not change.
///
/// # Original
/// - Ghidra: `FUN_80a49490` at `0x80A49490` (692 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49490_FUN_80a49490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `actor` - the live `daEnCrasher_c` object (`r3`).
///
/// # Side effects
/// Writes about fifteen actor fields, may switch state, and requests sounds.
///
/// # Safety
/// `actor`, the physics body and the class vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the input-bit role is
/// inferred from the `0x100` test.
pub unsafe fn da_en_crasher_execute_state_attack_walk(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    crasher.set_record_id(0x1180_4101);

    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr); // 80A494D0 compares the whole word
    if side != act.facing() as u32 && crasher.side_debounce() == 0 {
        if platform::in_frame(crate::platform::rel(0x80A4_88B0u32), || crasher_screen_cull_check_80a488b0(actor)) == 0 {
            crasher.set_side_debounce(0x20);
        } else {
            crasher.set_side_debounce(1);
        }
    }

    if crasher.side_debounce() != 0 {
        let left = crasher.side_debounce().wrapping_sub(1);
        crasher.set_side_debounce(left);
        if left == 0 {
            let previous = act.facing();
            let now = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
            act.set_facing(now);
            if previous != now {
                crasher.set_side_changed(1);
            }
        }
    }

    if crasher.clamp_clock() != 0 {
        let left = crasher.clamp_clock().wrapping_sub(1);
        crasher.set_clamp_clock(left);
    }
    if crasher.unk_69a() == 0 {
        crasher.set_unk_69a(0x60);
    } else {
        let left = crasher.unk_69a().wrapping_sub(1);
        crasher.set_unk_69a(left);
    }

    if crasher.clamp_clock() == 0 {
        // observed: `lfs f1,0x164(r31)` loads the `0.125f` step as a single;
        // wave 155 passes it at f32 width because `crasher_raise_clip_rate_clamped_80a48940` consumes it
        // with `fadds`.
        let delta = read_f32(crate::platform::rel(DAMAGE_STEP));
        let _ = w155_call_fu(crate::platform::rel(W109_FN_80A48940), delta, actor as u32);
    }

    body.speed_target().set_x(read_f32(crate::platform::rel(TURN_SPEEDS) + w109_side(actor) * 4));
    if crasher.clamp_clock() == 0 {
        call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO)));
    }

    let flags = call2(D_BC_CHECK_WALL, act.bc().addr, 0);
    if flags != 0 {
        if flags & 0x100 != 0 {
            crasher.set_clamp_clock(8);
            crasher.set_attack_phase(read_f32(crate::platform::rel(ZERO)));
        }
        body.speed().set_x(read_f32(crate::platform::rel(ZERO)));
        crasher.set_unk_69a(0x30);
    }

    let mut switched = false;
    if crasher.side_changed() == 0
        && call3_f64_f64(
            D_EN_AREA_XY_CHECK,
            read_f32(crate::platform::rel(PROXIMITY)) as f64,
            read_f32(crate::platform::rel(EIGHTY)) as f64,
            actor as u32,
        ) == 0
        && w109_matches(actor, crate::platform::rel(STATE_ATTACK_WALK)) != 0
    {
        crasher.set_unk_65c(1);
        if flags == 0 {
            w109_set_state(actor, crate::platform::rel(STATE_WALK));
        } else {
            w109_set_state(actor, crate::platform::rel(STATE_CHANGE_WALK_WAIT));
        }
        switched = true;
        crasher.set_clamp_center(body.pos().x());
    }

    if !switched {
        platform::in_frame(crate::platform::rel(0x80A4_8A20u32), || crasher_step_angle_y_toward_80a48a20(
            actor,
            read_i16(crate::platform::rel(ANGLE_SIDES) + w109_side(actor) * 2) as i32,
            0x400,
        ));
        platform::in_frame(crate::platform::rel(0x80A4_8970u32), || crasher_turn_while_side_changed_flag_80a48970(actor, 1));
    }

    invoke_slot(crasher.anim_holder_addr() as usize, 0x1C);
    if !switched {
        platform::in_frame(crate::platform::rel(0x80A4_8730u32), || crasher_play_sound_on_frame_0_or_12_80a48730(actor));
    }
}

/// `ChangeWalkWait` entry: bind the `walk` clip and hold it for four frames.
///
/// # Original
/// - Ghidra: `FUN_80a49750` at `0x80A49750` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49750_FUN_80a49750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes `+0x660`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder call and the timer store are literal.
pub unsafe fn da_en_crasher_initialize_state_change_walk_wait(actor: usize) {
    let crasher = DaEnCrasher::at(actor);
    platform::in_frame(crate::platform::rel(0x80A4_8520u32), || crasher_bind_clip_by_slot_80a48520(actor, 0));
    crasher.set_wait_timer(4);
}

/// `ChangeWalkWait` frame: hold the walk clip, then resume `Walk`.
///
/// # Original
/// - Ghidra: `FUN_80a497a0` at `0x80A497A0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a497a0_FUN_80a497a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0x660`, `+0xEC`, `+0x102`; may switch state.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// high - the timer, the ground probe and the switch are literal.
pub unsafe fn da_en_crasher_execute_state_change_walk_wait(actor: usize) {
    let act = DActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    invoke_slot(crasher.anim_holder_addr() as usize, 0x1C);

    if crasher.wait_timer() != 0 {
        let left = crasher.wait_timer() - 1;
        crasher.set_wait_timer(left);
    }

    platform::in_frame(crate::platform::rel(0x80A4_8A20u32), || crasher_step_angle_y_toward_80a48a20(
        actor,
        read_i16(MAIN_SIDE_ANGLES + w109_side(actor) * 2) as i32,
        0x400,
    ));
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
    }
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);

    if crasher.wait_timer() == 0 {
        w109_set_state(actor, crate::platform::rel(STATE_WALK));
    }
}

/// `Damege` entry: bind the `damage` clip and queue an eight-frame tail.
///
/// # Original
/// - Ghidra: `FUN_80a49860` at `0x80A49860` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49860_FUN_80a49860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes `+0x102`, `+0x69E`, `+0xE8`, `+0xEC`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder, the angle reset and the two speeds are literal.
pub unsafe fn da_en_crasher_initialize_state_damege(actor: usize) {
    let crasher = DaEnCrasher::at(actor);
    platform::in_frame(crate::platform::rel(0x80A4_8520u32), || crasher_bind_clip_by_slot_80a48520(actor, 3));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    crasher.set_damage_tail(8);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
}

/// `Damege` frame: wait out the damage tail, then attack back.
///
/// The base motion and the ground probe run (`+0xEC = 0` on contact). While the
/// animation holder and the owner pair still report a finished clip, `+0x69E`
/// ticks down; at zero the trail is cleared, `+0x65C` is set and the actor
/// switches to `AttackWalk`. The owner pair's `+0x14` slot and the model slot
/// step last.
///
/// # Original
/// - Ghidra: `FUN_80a498c0` at `0x80A498C0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a498c0_FUN_80a498c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x69E`, `+0x65C`; may switch state.
///
/// # Safety
/// Both animation objects and the class vtable must be live.
///
/// # Confidence
/// high - the three-part guard, the tail countdown and the switch are literal.
pub unsafe fn da_en_crasher_execute_state_damege(actor: usize) {
    let act = DActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(ZERO)));
    }

    if call1(FANM_IS_STOP, crasher.anim_clip_addr()) != 0
        && call2(ANM_MAT_CLR_IS_STOP, crasher.owner_pair_addr(), 0) != 0
    {
        if crasher.damage_tail() != 0 {
            let left = crasher.damage_tail().wrapping_sub(1);
            crasher.set_damage_tail(left);
        }
        if crasher.damage_tail() == 0 {
            call1(D_CC_ENTRY, act.cc().addr);
            crasher.set_unk_65c(1);
            w109_set_state(actor, crate::platform::rel(STATE_ATTACK_WALK));
        }
    }

    invoke_slot(crasher.owner_pair_addr() as usize, 0x14);
    invoke_slot(crasher.anim_holder_addr() as usize, 0x1C);
}


/// Registers the nine `daEnCrasher_c` states.
///
/// States: `Walk`, `Turn`, `Wait`, `AttackJum`, `AttackWal`, `ChangeWal`,
/// `Damege` (the game's spelling of "damage"), `DieFumi`, `DieFall`. The two
/// death states use a second vtable/callback pair and carry an extra callback
/// word.
///
/// # Original
/// - Ghidra: `FUN_80a49c60` at `0x80A49C60` (1,808 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49c60_FUN_80a49c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates nine `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - nine distinct `daEnCrasher_c::StateID_*` strings.
pub unsafe fn register_crasher_states() {
    register_state(
        crate::platform::rel(0x80B7_0DB8),
        crate::platform::rel(STATE_CRASHER_WALK),
        crate::platform::rel(0x80B4_2C44),
        crate::platform::rel(0x80B4_2D9C),
        crate::platform::rel(0x80B4_2B00),
        crate::platform::rel(0x80A4_A370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0DF8),
        crate::platform::rel(STATE_CRASHER_TURN),
        crate::platform::rel(0x80B4_2C60),
        crate::platform::rel(0x80B4_2D9C),
        crate::platform::rel(0x80B4_2B24),
        crate::platform::rel(0x80A4_A370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0E38),
        crate::platform::rel(STATE_CRASHER_WAIT),
        crate::platform::rel(0x80B4_2C7C),
        crate::platform::rel(0x80B4_2D9C),
        crate::platform::rel(0x80B4_2B48),
        crate::platform::rel(0x80A4_A370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0E78),
        crate::platform::rel(STATE_CRASHER_ATTACK_JUMP),
        crate::platform::rel(0x80B4_2C98),
        crate::platform::rel(0x80B4_2D9C),
        crate::platform::rel(0x80B4_2B6C),
        crate::platform::rel(0x80A4_A370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0EB8),
        crate::platform::rel(STATE_CRASHER_ATTACK_WALK),
        crate::platform::rel(0x80B4_2CBC),
        crate::platform::rel(0x80B4_2D9C),
        crate::platform::rel(0x80B4_2B90),
        crate::platform::rel(0x80A4_A370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0EF8),
        crate::platform::rel(STATE_CRASHER_CHANGE_WALK_WAIT),
        crate::platform::rel(0x80B4_2CE0),
        crate::platform::rel(0x80B4_2D9C),
        crate::platform::rel(0x80B4_2BB4),
        crate::platform::rel(0x80A4_A370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0F38),
        crate::platform::rel(STATE_CRASHER_DAMAGE),
        crate::platform::rel(0x80B4_2D08),
        crate::platform::rel(0x80B4_2D9C),
        crate::platform::rel(0x80B4_2BD8),
        crate::platform::rel(0x80A4_A370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0F78),
        crate::platform::rel(STATE_CRASHER_DIE_FUMI),
        crate::platform::rel(0x80B4_2D28),
        crate::platform::rel(0x80B4_2D68),
        crate::platform::rel(0x80B4_2BFC),
        crate::platform::rel(0x80A4_A3D0),
        Some(call0_ret_u32(crate::platform::rel(0x80A4_A440))),
    );
    register_state(
        crate::platform::rel(0x80B7_0FB8),
        crate::platform::rel(STATE_CRASHER_DIE_FALL),
        crate::platform::rel(0x80B4_2D48),
        crate::platform::rel(0x80B4_2D68),
        crate::platform::rel(0x80B4_2C20),
        crate::platform::rel(0x80A4_A3D0),
        Some(call0_ret_u32(crate::platform::rel(0x80A4_A430))),
    );
}

/// Builds the `damage` animation binding for a `daEnCrasher_c` actor.
///
/// The function resets the actor's model holder at `+0x524`, allocates the
/// `crasher`/`g3d_crasher_brres` resources, binds the model and the
/// `damage` clip, then attaches the result to the holder at `+0x5BC`. It
/// finishes by applying two blend constants and releasing the model holder.
///
/// The stack frame is modelled explicitly because the original passes
/// overlapping pairs of local words to `0x801650D0` and `0x80165C30`; the
/// exact memory layout is observable in the Ghidra output.
///
/// # Original
/// - Ghidra: `FUN_80a48390` at `0x80A48390` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48390_FUN_80a48390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnCrasher_c` instance; model holder at `+0x524`.
///
/// # Side effects
/// Allocates resources, writes actor fields, and calls one virtual slot.
///
/// # Safety
/// `actor` must be a fully constructed crasher actor.
///
/// # Confidence
/// high - every call and store is explicit; the two blend constants are
/// `double` globals read with [`read_f64`].
pub unsafe fn crasher_bind_model_and_anims_80a48390(actor: usize) {
    let crasher = DaEnCrasher::at(actor);
    // 0x30 bytes of locals are addressed relative to this frame base; offsets
    // 0x14..0x28 are the exact Ghidra stack slots.
    let mut frame = crate::platform::GuestLocal::new( [0u32; 16]);
    let frame_base = frame.as_mut_ptr() as usize + 0x40;

    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        crasher.model_loader_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_CRASHER as u32), // "crasher"
        crate::platform::rel(STR_G3D_CRASHER_BRRES as u32), // "g3d_crasher_brres"
    );
    crasher.set_model(resource);

    let model = call2(RES_FILE_GET_RES_MDL, (actor + DaEnCrasher::OFFSET_MODEL) as u32, crate::platform::rel(STR_CRASHER as u32));
    platform::write_u32(frame_base - 0x18, model);

    call6(
        MDL_CREATE,
        crasher.anim_holder_addr(),
        (frame_base - 0x18) as u32,
        crasher.model_loader_addr(),
        0x128,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, crasher.anim_holder_addr());

    let damage_model = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnCrasher::OFFSET_MODEL) as u32, crate::platform::rel(0x80B4_2820));
    platform::write_u32(frame_base - 0x20, damage_model);
    platform::write_u32(frame_base - 0x1C, model);

    call5(
        ANM_CHR_CREATE,
        crasher.anim_clip_addr(),
        (frame_base - 0x1C) as u32,
        (frame_base - 0x20) as u32,
        crasher.model_loader_addr(),
        0,
    );
    platform::write_u32(frame_base - 0x14, damage_model);
    call4(
        ANM_CHR_SET_ANM,
        crasher.anim_clip_addr(),
        crasher.anim_holder_addr(),
        (frame_base - 0x14) as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2C8A4)) as f64,
        crasher.anim_holder_addr(),
        crasher.anim_clip_addr(),
    );

    let damage_animation = call2(RES_FILE_GET_RES_ANM_CLR, (actor + DaEnCrasher::OFFSET_MODEL) as u32, crate::platform::rel(0x80B4_2824));
    platform::write_u32(frame_base - 0x28, damage_animation);
    platform::write_u32(frame_base - 0x24, model);

    call6(
        ANM_MAT_CLR_CREATE,
        crasher.owner_pair_addr(),
        (frame_base - 0x24) as u32,
        (frame_base - 0x28) as u32,
        crasher.model_loader_addr(),
        0,
        1,
    );

    let vtable = platform::read_u32(crasher.anim_holder_addr() as usize) as usize;
    let update = platform::read_u32(vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize;
    call2(update, crasher.anim_holder_addr(), crasher.owner_pair_addr());

    call3(ANM_MAT_CLR_SET_PLAY_MODE, crasher.owner_pair_addr(), 1, 0);
    call3_f64(
        ANM_MAT_CLR_SET_FRAME,
        read_f32(crate::platform::rel(DAT_80B2C8C4)) as f64,
        crasher.owner_pair_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, crasher.model_loader_addr());
}

/// Allocates and constructs the `0x6A8`-byte actor.
///
/// The constructor follows the module-wide skeleton: allocate, run the base
/// constructor `0x80094E80`, install the class vtable `0x80B42868` at `+0x60`,
/// build the render holder `+0x524`, clear `+0x540`, initialise the embedded
/// object `+0x544` and the animation holder `+0x584` (temporary vtable
/// `0x80B330E0`), then the owner pair at `+0x5BC` (`0x803295D8`/`0x80329518`,
/// with `+0x5C0`/`+0x5C4`/`+0x5E4` cleared) around the `+0x5C8` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80a47450` at `0x80A47450` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a47450_FUN_80a47450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x6A8` bytes and initialises six sub-objects.
///
/// # Safety
/// The allocator, the base constructor and every sub-object constructor must be
/// callable.
///
/// # Confidence
/// high - the size, all vtables and every offset are literal.
pub unsafe fn da_en_crasher_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6A8) as usize;
    let crasher = DaEnCrasher::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B42868));
        call1(D_HEAP_ALLOCATOR_CT, crasher.model_loader_addr());
        crasher.set_model(0);
        call1(MDL_CT, crasher.anim_holder_addr());
        call1(FANM_CT, crasher.anim_clip_addr());
        platform::write_u32(crasher.anim_clip_addr() as usize, crate::platform::rel(VTABLE_80B330E0));
        platform::write_u32(crasher.owner_pair_addr() as usize, VTABLE_803295D8);
        crasher.set_unk_5c0(0);
        crasher.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, crasher.unk_5c8_addr());
        platform::write_u32(crasher.owner_pair_addr() as usize, VTABLE_80329518);
        crasher.set_unk_5e4(0);
    }
    actor
}

/// Deleting destructor of the state object in front of `alloc_crasher_actor`.
///
/// # Original
/// - Ghidra: `FUN_80a4a370` at `0x80A4A370` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a370_FUN_80a4a370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the object to destroy; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a valid object.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_id_da_en_crasher_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second deleting destructor of the same skeleton, 4 bytes longer.
///
/// The printed body is identical to [`s_f_state_id_da_en_crasher_destruct`]; the size difference comes
/// from the surrounding alignment, not from extra code.
///
/// # Original
/// - Ghidra: `FUN_80a4a3d0` at `0x80A4A3D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a3d0_FUN_80a4a3d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the object to destroy; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a valid object.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_en_crasher_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the first shared base-class state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a4a430` at `0x80A4A430` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a430_FUN_80a4a430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, an `fState` descriptor in `main.dol` data.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a4a430() -> u32 {
    STATE_80357BF4
}

/// Returns the second shared base-class state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a4a440` at `0x80A4A440` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a440_FUN_80a4a440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4`, an `fState` descriptor in `main.dol` data.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a4a440() -> u32 {
    STATE_80357BB4
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Each step reads the owner at `object + 0x30` and invokes the owner's `+0xC`
/// vtable slot. A non-zero answer returns the *current* object; five zero
/// answers fall through to a recursive call on the fifth owner, so the walk is
/// unbounded with a five-link inlining step.
///
/// # Original
/// - Ghidra: `FUN_80a4a530` at `0x80A4A530` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a530_FUN_80a4a530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the result of the
/// recursive walk.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five unrolled steps and the recursion are literal; the `+0xC`
/// slot's argument is inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_crasher_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3 with no printed
        // argument.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A4_A530u32), || s_f_state_virtual_id_da_en_crasher_super_id(current))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// Both strings are first trimmed to their last `:` (`0x3A`) through
/// `0x802E1C40`, then compared by `0x802E1AB4`. The object's own name comes
/// from its `+0x20` vtable slot.
///
/// # Original
/// - Ghidra: `FUN_80a4a610` at `0x80A4A610` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a610_FUN_80a4a610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose vtable supplies the name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// Two vtable/string calls; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the trim-then-compare shape is literal; the two `main.dol`
/// callees are named only by their role.
pub unsafe fn s_f_state_id_da_en_crasher_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(STRRCHR, own as u32, 0x3A);

    call2(STRCMP, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the crasher-family skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4a6d0` at `0x80A4A6D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a6d0_FUN_80a4a6d0.c`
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
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn s_f_state_id_da_en_crasher_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, byte-identical to [`s_f_state_id_da_en_crasher_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a4a700` at `0x80A4A700` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a700_FUN_80a4a700.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_crasher_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_crasher_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Event responder that re-arms the attack when the actor is struck.
///
/// For an event whose record id at `+0x08` is `0x1A2` the function moves the
/// event owner (`*(other + 0x04)`) along x by half of the event value at
/// `other + 0x5C`. If [`crasher_is_attack_state_on_frame_0_or_12_80a487e0`] reports the strike frame, it calls
/// `0x806550B0(owner, value >= 0.0)`; a non-zero answer raises sound `0x2D1`
/// at the actor and the actor is re-armed (`+0x66C = 4`, `+0x690 = 8`,
/// `+0x674 = +0xE8 = 0.0`, `+0x69A = 0x30`). The base event handler
/// `0x80096060` runs last.
///
/// # Original
/// - Ghidra: `FUN_80a47b90` at `0x80A47B90` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a47b90_FUN_80a47b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
/// * `other` - the second event word; `+0x04` is the owner and `+0x5C` the
///   event value.
/// * `event` - the event record; `+0x04` points at the record header whose
///   `+0x08` half-word is the event id.
///
/// # Side effects
/// Moves the event owner, may play a sound and writes five actor fields.
///
/// # Safety
/// All three pointers must be live; the export's `GQR` conversion blocks are
/// discarded artefacts and do not affect the control flow.
///
/// # Confidence
/// medium - every branch, offset and constant is literal; the two callees'
/// roles are inferred from their argument shapes.
pub unsafe fn crasher_handle_event_1a2_then_forward_80a47b90(actor: usize, other: usize, event: u32) {
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    let event_arg = DaEnCrasherEventArg::at(other);
    let event_view = DaEnCrasherEvent::at(event as usize);
    let owner = event_view.header() as usize;
    let event_header = DaEnCrasherEventHeader::at(owner as usize);
    if event_header.event_id() == 0x1A2 {
        let value = event_arg.value();
        let holder = event_arg.owner() as usize;
        let holder_body = DBaseActor::at(holder as usize);
        holder_body.pos().set_x(holder_body.pos().x() + read_f32(crate::platform::rel(HALF)) * value);

        if platform::in_frame(crate::platform::rel(0x80A4_87E0u32), || crasher_is_attack_state_on_frame_0_or_12_80a487e0(actor)) != 0 {
            let accepted = call2(
                crate::platform::rel(W109_FN_806550B0),
                owner as u32,
                // 0x80A47C0C `bge`: only a value below zero gives 0.
                u32::from(!(value < read_f32(crate::platform::rel(ZERO)))),
            );
            if accepted != 0 {
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                // 0x80A47C2C: the sound object is loaded before the conversion.
                let sound = platform::read_u32(DATA_80429D60);
                call2(
                    D_AUDIO_CVT_SND_OBJCT_POS,
                    position.as_mut_ptr() as u32,
                    body.pos().addr,
                );
                call4(
                    SND_OBJCT_CMN_MAP_START_SOUND,
                    sound,
                    0x2D1,
                    position.as_mut_ptr() as u32,
                    0,
                );
            }

            let zero = read_f32(crate::platform::rel(ZERO));
            crasher.set_unk_66c(4);
            crasher.set_clamp_clock(8);
            crasher.set_attack_phase(zero);
            body.speed().set_x(zero);
            crasher.set_unk_69a(0x30);
        }
    }

    call3(W109_FN_80096060, actor as u32, other as u32, event);
}

/// Binds the `dead` clip (slot `4`).
///
/// # Original
/// - Ghidra: `FUN_80a47cb0` at `0x80A47CB0` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a47cb0_FUN_80a47cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - forwarded to [`crasher_bind_clip_by_slot_80a48520`].
///
/// # Side effects
/// Rebinds the animation holder.
///
/// # Safety
/// Same requirements as [`crasher_bind_clip_by_slot_80a48520`].
///
/// # Confidence
/// high - the single call is the whole body.
pub unsafe fn forward_to_80a48520_80a47cb0(actor: usize) {
    crasher_bind_clip_by_slot_80a48520(actor, 4);
}

/// Copies the attack record from the child actor.
///
/// The child's `+0x60` slot `+0x6C` supplies a byte (its side). The template
/// `0x80B2C8D0` (`0, 0, -4.0, -0.1875, DieFumi record, -1, -1`) is copied into
/// `+0x414..+0x42C`, the actor's own side goes to `+0x430`, the child's side to
/// `+0x431` and `+0x432` is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80a47cc0` at `0x80A47CC0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a47cc0_FUN_80a47cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor; `+0x654` is the child.
///
/// # Side effects
/// Writes eight words and three bytes of the attack record.
///
/// # Safety
/// The child and its vtable must be live and the `+0x6C` slot must return a
/// readable byte pointer.
///
/// # Confidence
/// medium - the template copy and both side stores are literal; the `+0x6C`
/// slot's receiver is inferred from the surrounding child calls.
pub unsafe fn crasher_init_attack_record_with_child_slot_80a47cc0(actor: usize) {
    let act = DActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    let en = DEn::at(actor);
    let child = crasher.child() as usize;
    let side = call1(vmethod(child, VPTR, 0x6C), child as u32) as usize;
    let child_side = platform::read_u8(side);

    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(platform::read_u32(crate::platform::rel(ATTACK_RECORD))));
    en.set_death_speed_y(f32::from_bits(crate::game::layouts::AgTblAttackRecord::at(crate::platform::rel(ATTACK_RECORD)).word_4()));
    en.set_death_fall_limit(f32::from_bits(crate::game::layouts::AgTblAttackRecord::at(crate::platform::rel(ATTACK_RECORD)).word_8()));
    en.set_death_accel(f32::from_bits(crate::game::layouts::AgTblAttackRecord::at(crate::platform::rel(ATTACK_RECORD)).word_c()));
    en.set_death_state(crate::game::layouts::AgTblAttackRecord::at(crate::platform::rel(ATTACK_RECORD)).word_10());
    en.set_death_unk_428(crate::game::layouts::AgTblAttackRecord::at(crate::platform::rel(ATTACK_RECORD)).word_14());
    en.set_death_unk_42c(crate::game::layouts::AgTblAttackRecord::at(crate::platform::rel(ATTACK_RECORD)).word_18());
    en.set_death_variant(act.facing());
    en.set_death_killer_slot(child_side);
}

/// Releases the child after an attack, or bounces the actor back to `Damege`.
///
/// The `+0x68E` counter is incremented. Below `3` the child's animation index
/// selects a sound and the actor switches to `Damege` with a `0x11` bounce.
/// From the third hit on, the child is released through `0x800A1C80`, the
/// record is copied by [`crasher_init_attack_record_with_child_slot_80a47cc0`], the trail is cleared and the `dead`
/// clip is bound. The child then runs its `+0x3FC` placement slot and gets
/// `+/-1.0` on `+0x10C`/`+0xE8` from the x comparison; `+0x6A0` and `+0x654`
/// are cleared.
///
/// # Original
/// - Ghidra: `FUN_80a47d90` at `0x80A47D90` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a47d90_FUN_80a47d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Calls into the child, switches state, plays sounds and writes about a dozen
/// fields.
///
/// # Safety
/// The child's vtable and the animation holders must be live.
///
/// # Confidence
/// high - the counter, both branches, the record copy and the `+/-1.0` choice
/// are literal.
pub unsafe fn crasher_count_hit_damage_or_die_and_throw_child_80a47d90(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    let count = crasher.hit_count().wrapping_add(1);
    crasher.set_hit_count(count);

    if count < 3 {
        platform::in_frame(crate::platform::rel(0x80A4_8620u32), || crasher_play_indexed_sound_from_child_80a48620(actor, crasher.child() as usize));
        w109_set_state(actor, crate::platform::rel(STATE_DAMAGE));
        crasher.set_unk_692(0x11);
    } else {
        call2(
            D_EN_SET_DEATH_SOUND_SLIP,
            actor as u32,
            crasher.child(),
        );
        platform::in_frame(crate::platform::rel(0x80A4_7CC0u32), || crasher_init_attack_record_with_child_slot_80a47cc0(actor));
        call1(D_CC_RELEASE, act.cc().addr);
        forward_to_80a48520_80a47cb0(actor);
    }

    let child = crasher.child() as usize;
    let child_body = DBaseActor::at(child as usize);
    call6_f64x2(
        vmethod(child, VPTR, 0x3FC),
        (read_f32(crate::platform::rel(CHILD_PLACE)) + read_f32(DATA_8042A310)) as f64,
        child_body.forward_speed() as f64,
        child as u32,
        1,
        0,
        0,
    );

    let mut facing = read_f32(crate::platform::rel(ONE));
    if child_body.pos().x() < body.pos().x() {
        facing = read_f32(crate::platform::rel(REVERSE));
    }
    child_body.set_forward_speed(facing);
    child_body.speed().set_x(facing);

    crasher.set_unk_6a0(0);
    crasher.set_child(0);
}

/// Frame hook that always reports success.
///
/// # Original
/// - Ghidra: `FUN_80a47eb0` at `0x80A47EB0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a47eb0_FUN_80a47eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// One call to `0x800A08D0`; its role is unknown.
///
/// # Safety
/// The hook must be callable with no argument.
///
/// # Confidence
/// high - the call and the constant return are the whole body.
pub unsafe fn da_en_crasher_hit_callback_fire(this: u32, r4: u32, r5: u32) -> u32 {
    // r3..r5 reach 0x800A08D0 unchanged (it reads r3 and r5).
    platform::call3(W109_FN_800A08D0, this, r4, r5);
    1
}

/// Binds one of the five crasher clips.
///
/// The slot selects the name from `0x80B42850` and the attach mode from
/// `0x80B2C944`. A `walk` to `run` switch (or the reverse) uses the `4.0` blend
/// from `0x80B2C958`; every other switch uses `1.0`. The clip is looked up on
/// the model at `+0x540`, attached to the model record at `+0x544` with the
/// mode, blended with `0x80169F80` and reset with `1.0` through `0x801680E0`.
/// A `damage` bind additionally resets the owner pair at `+0x5BC` with `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a48520` at `0x80A48520` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48520_FUN_80a48520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
/// * `slot` - `0` walk, `1` wait, `2` run, `3` damage, `4` dead.
///
/// # Side effects
/// Rebinds `+0x584`/`+0x544`, writes `+0x658`, and may reset `+0x5BC`.
///
/// # Safety
/// The model and animation holders must be live; `slot` must be `0..=4`.
///
/// # Confidence
/// high - the slot table, the walk/run blend rule and every call are literal;
/// the export's `GQR` blocks are discarded conversion artefacts.
pub unsafe fn crasher_bind_clip_by_slot_80a48520(actor: usize, slot: u32) {
    let crasher = DaEnCrasher::at(actor);
    let previous = crasher.clip_slot();
    let mut blend = read_f32(crate::platform::rel(ONE));
    if (previous == 0 && slot == 2) || (previous == 2 && slot == 0) {
        blend = read_f32(crate::platform::rel(RUN_BLEND));
    }

    let name = crate::game::layouts::AgTblClipNames::at(crate::platform::rel(CLIP_NAMES)).item_0(slot as usize);
    let mut clip = crate::platform::GuestLocal::new( [call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnCrasher::OFFSET_MODEL) as u32, name)]);
    let mode = crate::game::layouts::AgTblClipModes::at(crate::platform::rel(CLIP_MODES)).item_0(slot as usize);
    call4(
        ANM_CHR_SET_ANM,
        crasher.anim_clip_addr(),
        crasher.anim_holder_addr(),
        clip.as_mut_ptr() as u32,
        mode,
    );
    call3_f64(
        MDL_SET_ANM,
        blend as f64,
        crasher.anim_holder_addr(),
        crasher.anim_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE)) as f64,
        crasher.anim_clip_addr(),
    );

    if slot == 3 {
        call3_f64(
            ANM_MAT_CLR_SET_FRAME,
            read_f32(crate::platform::rel(ZERO)) as f64,
            crasher.owner_pair_addr(),
            0,
        );
    }

    crasher.set_clip_slot(slot);
}

/// Plays the sound assigned to the child's animation index.
///
/// The nine ids `0x174..0x17A, 0x17A, 0x17A` are stored once into `0x80B70FF8`
/// (guarded by `0x80B7101C`). The child's signed byte at `+0x1080` minus one is
/// clamped to `0..=8`; indices above `6` first cancel the handle at
/// `0x80429FB0`. The selected id is played at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a48620` at `0x80A48620` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48620_FUN_80a48620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor (sound position).
/// * `child` - the attacking child; its `+0x1080` byte is the animation index.
///
/// # Side effects
/// Fills nine BSS words on the first call and requests one sound.
///
/// # Safety
/// Both objects must be live and the sound handle readable.
///
/// # Confidence
/// high - the table, the clamp and the play call are literal.
pub unsafe fn crasher_play_indexed_sound_from_child_80a48620(actor: usize, child: usize) {
    let child_obj = DaEnCrasherChild::at(child);
    if platform::read_u8(crate::platform::rel(SOUND_READY)) == 0 {
        platform::write_u32(crate::platform::rel(SOUND_IDS), 0x174);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_4(0x175);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_8(0x176);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_c(0x177);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_10(0x178);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_14(0x179);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_18(0x17A);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_1c(0x17A);
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).set_word_20(0x17A);
        platform::write_u8(crate::platform::rel(SOUND_READY), 1);
    }

    let raw = (child_obj.unk_1080() as i8 as i32) - 1;
    let mut index = raw as u32;
    if index > 8 {
        index = 8;
    }
    if index > 6 {
        call1(D_MULTI_MNG_SET_CLAP_SE, platform::read_u32(DATA_80429FB0));
    }

    let mut object_position = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut sound_position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        object_position.as_mut_ptr() as u32,
        actor as u32,
    );
    // 0x80A486DC: the sound object is loaded between the two calls.
    let sound = platform::read_u32(DATA_80429D5C);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        sound_position.as_mut_ptr() as u32,
        object_position.as_mut_ptr() as u32,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        crate::game::layouts::AgTblSoundIds::at(crate::platform::rel(SOUND_IDS)).item_0(index as usize),
        sound_position.as_mut_ptr() as u32,
        0,
    );
}

/// Plays sound `0x218` whenever the clip reaches frame `0` or `12`.
///
/// The `+0x670` countdown is decremented first. The `0x80168080` frame query
/// must return `0` or `12` and the countdown must have reached `0`; the sound
/// is then requested at the actor position and the countdown is reloaded with
/// `8`.
///
/// # Original
/// - Ghidra: `FUN_80a48730` at `0x80A48730` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48730_FUN_80a48730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0x670` and may request a sound.
///
/// # Safety
/// The animation holder at `+0x584` must be live.
///
/// # Confidence
/// high - the frames, the countdown and the sound id are literal.
pub unsafe fn crasher_play_sound_on_frame_0_or_12_80a48730(actor: usize) {
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    let timer = crasher.sound_countdown();
    if timer != 0 {
        crasher.set_sound_countdown(timer - 1);
    }

    let frame = call1_ret_f32(BANM_GET_FRAME, crasher.anim_clip_addr()) as i32;
    if (frame == 0 || frame == 0xC) && crasher.sound_countdown() == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        // 0x80A48794: the sound object is loaded before the conversion.
        let sound = platform::read_u32(DATA_80429D5C);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            sound,
            0x218,
            position.as_mut_ptr() as u32,
            0,
        );
        crasher.set_sound_countdown(8);
    }
}

/// Reports whether the actor is on a strike frame of an attack state.
///
/// The target object at `+0x394` must currently match either the `AttackJump`
/// or the `AttackWalk` record, and the current clip frame must be `0` or `12`.
///
/// # Original
/// - Ghidra: `FUN_80a487e0` at `0x80A487E0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a487e0_FUN_80a487e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Returns
/// `1` on a strike frame of an attack state, `0` otherwise.
///
/// # Side effects
/// Four vtable queries; no writes.
///
/// # Safety
/// The `+0x394` object, its inner object and the animation holder must be live.
///
/// # Confidence
/// high - both state tests and the two strike frames are literal.
pub unsafe fn crasher_is_attack_state_on_frame_0_or_12_80a487e0(actor: usize) -> u32 {
    let crasher = DaEnCrasher::at(actor);
    if w109_matches(actor, crate::platform::rel(STATE_ATTACK_JUMP)) == 0
        && w109_matches(actor, crate::platform::rel(STATE_ATTACK_WALK)) == 0
    {
        return 0;
    }

    let frame = call1_ret_f32(BANM_GET_FRAME, crasher.anim_clip_addr()) as i32;
    if frame != 0 && frame != 0xC {
        return 0;
    }
    1
}

/// Tests a `256.0` x `80.0` volume against the actor's shape record.
///
/// The shape record is `{+0x320, +0x324, 32.0, 0.5 * +0x31C}` and the query
/// `0x800B56E0(position, shape, extent, +0x349)` reports a hit. The result is
/// normalised to `0`/`1`.
///
/// # Original
/// - Ghidra: `FUN_80a488b0` at `0x80A488B0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a488b0_FUN_80a488b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Returns
/// `1` when the volume query reports a hit, `0` otherwise.
///
/// # Side effects
/// One engine query; no actor writes.
///
/// # Safety
/// The position and shape record must be readable.
///
/// # Confidence
/// medium - the block layout and the call are literal; the query's semantics
/// and the two byte flags are inferred from its arguments.
pub unsafe fn crasher_screen_cull_check_80a488b0(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut shape = crate::platform::GuestLocal::new( [0u32; 4]);
    shape[0] = act.visible_offset().x().to_bits();
    shape[1] = act.visible_offset().y().to_bits();
    shape[2] = platform::read_u32(crate::platform::rel(SHAPE_Z));
    shape[3] = (read_f32(crate::platform::rel(HALF)) * act.visible_size().y()).to_bits();

    let mut extent = crate::platform::GuestLocal::new( [0u32; 4]);
    let volume_x = platform::read_u32(crate::platform::rel(VOLUME_EXTENT));
    let volume_y = platform::read_u32(crate::platform::rel(EIGHTY));
    extent[0] = volume_x;
    extent[1] = volume_x;
    extent[2] = volume_y;
    extent[3] = volume_y;

    let hit = call4(
        D_ACTOR_SCREEN_CULL_CHECK,
        body.pos().addr,
        shape.as_mut_ptr() as u32,
        extent.as_mut_ptr() as u32,
        act.unk_349() as u32,
    );
    (hit != 0) as u32
}

/// Consumes a pending side-angle correction.
///
/// With `+0x686` set, the per-side pair (`0x8042C1A4`/`0x8042C1A8` for side
/// `0`, `0x80B2C868`/`0x80B2C86C` for side `1`) is tested through
/// `0x80097B30`; a non-zero answer clears `+0x686` and reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80a48970` at `0x80A48970` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48970_FUN_80a48970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
/// * `side` - `0` uses the `main.dol` pair, any other value the local pair.
///
/// # Returns
/// `1` when the test succeeded and the flag was cleared, `0` otherwise.
///
/// # Side effects
/// May clear `+0x686`.
///
/// # Safety
/// The chosen pair must be readable as two `s16` words.
///
/// # Confidence
/// high - both pairs, the guard and the flag write are literal.
pub unsafe fn crasher_turn_while_side_changed_flag_80a48970(actor: usize, side: i32) -> u32 {
    let crasher = DaEnCrasher::at(actor);
    if crasher.side_changed() != 0 {
        let hit = if side == 0 {
            call3(
                FN_80097B30,
                actor as u32,
                MAIN_SIDE_ANGLES as u32,
                (MAIN_SIDE_ANGLES + 4) as u32,
            )
        } else {
            call3(
                FN_80097B30,
                actor as u32,
                crate::platform::rel(ANGLE_SIDES) as u32,
                crate::platform::rel(ANGLE_STEPS) as u32,
            )
        };
        if hit != 0 {
            crasher.set_side_changed(0);
            return 1;
        }
    }
    0
}

/// Steps the `+0x102` tilt towards a target angle.
///
/// The target and step are passed by the callers; the export prints the call as
/// one-argument because Ghidra dropped the two integer arguments. The flag
/// `+0x65C` is cleared when the step reports that the target was reached, and
/// the resulting angle is always written back.
///
/// # Original
/// - Ghidra: `FUN_80a48a20` at `0x80A48A20` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48a20_FUN_80a48a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
/// * `target` - target angle in 1/65536 turns.
/// * `step` - per-call angle step.
///
/// # Side effects
/// Writes `+0x102` and may clear `+0x65C`.
///
/// # Safety
/// The angle slot at `+0x102` must be readable.
///
/// # Confidence
/// medium - the body is literal; the two extra arguments are restored from the
/// three call sites, which all pass an angle and a step.
pub unsafe fn crasher_step_angle_y_toward_80a48a20(actor: usize, target: i32, step: u32) {
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    if crasher.unk_65c() != 0 {
        let mut angle = crate::platform::GuestLocal::new( [(body.angle().y() as u16); 10]);
        let reached = call3(
            S_LIB_CHASE_ANGLE,
            angle.as_mut_ptr() as u32,
            target as u32,
            step,
        );
        if reached != 0 {
            crasher.set_unk_65c(0);
        }
        body.angle().set_y((angle[0]) as i16);
    }
}

/// Advances the two-step walk-blend scalar at `+0xE0`.
///
/// Phase `0` moves the scalar down by `0.075` and clamps it to `0.7`; phase `1`
/// moves it up and clamps it to `1.0`. A phase change is counted in `+0x664`,
/// which stops the function once it passes `1`.
///
/// # Original
/// - Ghidra: `FUN_80a48a80` at `0x80A48A80` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48a80_FUN_80a48a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0xE0` and `+0x664`.
///
/// # Safety
/// The scalar and the step index must be initialised.
///
/// # Confidence
/// high - the odd/even split, both clamps and the step counter are literal.
pub unsafe fn crasher_step_scale_y_down_then_up_80a48a80(actor: usize) {
    let body = DBaseActor::at(actor);
    let crasher = DaEnCrasher::at(actor);
    let step = crasher.blend_step();
    if (step as i32) > 1 {
        return;
    }

    let mut finished = false;
    if step & 1 == 0 {
        let lowered = body.scale().y() - read_f32(crate::platform::rel(BLEND_STEP));
        body.scale().set_y(lowered);
        if lowered <= read_f32(crate::platform::rel(BLEND_LOW)) {
            finished = true;
            body.scale().set_y(read_f32(crate::platform::rel(BLEND_LOW_CLAMP)));
        }
    } else {
        let raised = body.scale().y() + read_f32(crate::platform::rel(BLEND_STEP));
        body.scale().set_y(raised);
        if read_f32(crate::platform::rel(BLEND_HIGH)) <= raised {
            finished = true;
            body.scale().set_y(read_f32(crate::platform::rel(ONE)));
        }
    }

    if finished {
        crasher.set_blend_step(step.wrapping_add(1));
    }
}

// --- 137d.2 `0x80A48940` `daEnCrasher_c` `+0x674` clamped accumulator -------

/// Adds `delta` to the attack-walk phase at `+0x674`, clamps it to `1.0f` and
/// hands the clamped value to the `+0x584` holder's rate setter.
///
/// The comparison is `fcmpo` + `cror 2,1,2` + `bne`, i.e. the store happens
/// when the new value is `>= 1.0f`; for an unordered (NaN) value the `cror`
/// leaves `CR0.EQ` clear and the store is skipped, which is what Rust's `>=`
/// does. The value is re-loaded after the clamp, so the setter always sees the
/// clamped number. The tail target is `0x801680E0` (the rate setter), not
/// `0x80168FE0`; `ANALYSIS_WAVE127_ENEMIES.md` records the wrong one.
///
/// # Original
/// - Ghidra: `FUN_80a48940` at `0x80A48940` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48940_FUN_80a48940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Crasher actor; `+0x674` accumulator, `+0x584` holder.
/// - `delta`: the per-frame step. The single caller [`da_en_crasher_execute_state_attack_walk`] passes
///   `0.125f` loaded with `lfs`; the port passes it at `f32` width, matching
///   the `fadds`/`stfs` pair.
///
/// # Side effects
/// Writes `+0x674` and tail-branches to `0x801680E0(rate, this + 0x584)`.
///
/// # Safety
/// The actor and the `+0x584` holder must be live.
///
/// # Confidence
/// high - the add, the `>=` clamp body and the `f32` setter call are literal;
/// only the callee's name is inferred from its callers.
pub unsafe fn crasher_raise_clip_rate_clamped_80a48940(this: usize, delta: f32) {
    let crasher = DaEnCrasher::at(this);
    // observed: `lfs f2,0x674` / `fadds f1,f2,f1` / `stfs f1,0x674`.
    let value = crasher.attack_phase() + delta;
    crasher.set_attack_phase(value);
    let ceiling = read_f32(crate::platform::rel(F32_80B2C8A4));
    if value >= ceiling {
        crasher.set_attack_phase(ceiling);
    }
    // observed: `lfs f1,0x674` after the clamp, then `addi r3,r3,0x584` and
    // `b 0x801680E0`.
    let rate = crasher.attack_phase();
    let _ = w155_call_fu(BANM_SET_RATE, rate, crasher.anim_clip_addr());
}
