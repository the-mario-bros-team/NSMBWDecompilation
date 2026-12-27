//! `daEnKiller_c`: 55 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DBaseActor, DEn, DaEnKiller, FBase, KillerContact, KillerModelNode, KillerReference};

/// `lfs` widening of a single to a double register: bit-exact, so a
/// signalling NaN keeps its payload (the host `as f64` would quiet it).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - the PowerPC `lfs` conversion for an all-ones exponent.
#[inline]
fn lfs_f64(value: f32) -> f64 {
    if value.is_nan() {
        let bits = value.to_bits() as u64;
        f64::from_bits(((bits & 0x8000_0000) << 32) | 0x7FF0_0000_0000_0000 | ((bits & 0x007F_FFFF) << 29))
    } else {
        value as f64
    }
}

/// The float 0.0, used for zero speeds, angles and offsets.
const ZERO: usize = 0x80B2_F6A0;
/// The float 1.0, the default scale.
const ONE: usize = 0x80B2_F6A4;
/// The float -0.125, the vertical speed target set at spawn.
const SPAWN_TARGET_SPEED_Y: usize = 0x80B2_F6A8;
/// The float 16.0, the height drop per loop level.
const LEVEL_HEIGHT_STEP: usize = 0x80B2_F6B4;
/// Module data at `0x80B5_3A6C`.
const STR_CMNSPARK: usize = 0x80B5_3A6C;
/// Module data at `0x80B7_4CD0`.
const STATE_SEARCHMAGM: usize = 0x80B7_4CD0;
/// Module data at `0x80B7_4C10`.
const STATE_MAGMOVE: usize = 0x80B7_4C10;
/// Module data at `0x80B7_4C90`.
const STATE_SEARCHMOVE: usize = 0x80B7_4C90;
/// Module data at `0x80B7_4C50`.
const STATE_MOVE: usize = 0x80B7_4C50;
/// Module data at `0x80B5_3998`.
const PTR_MODEL_NAMES: usize = 0x80B5_3998;
/// Module data at `0x80B5_39D0`.
const PTR_ARCHIVES: usize = 0x80B5_39D0;
/// Module data at `0x80B5_39D8`.
const PTR_MODEL_LOOKUP: usize = 0x80B5_39D8;
/// Module data at `0x80B5_39E0`.
const STR_SEARCH: usize = 0x80B5_39E0;
/// Module data at `0x80B5_39E8`.
const STR_MAGKILLERSMOKE: usize = 0x80B5_39E8;
/// Module data at `0x80B5_3A00`.
const STR_SEARCHKILLER: usize = 0x80B5_3A00;
/// Module data at `0x80B5_3A40`.
const STR_SPLASH_IN_L: usize = 0x80B5_3A40;
/// Module data at `0x80B5_3A54`.
const STR_SPLASH_OUT_L: usize = 0x80B5_3A54;
/// Module data at `0x80B5_3A14`.
const STR_SPLASH_IN_R: usize = 0x80B5_3A14;
/// Module data at `0x80B5_3A28`.
const STR_SPLASH_OUT_R: usize = 0x80B5_3A28;
/// Module data at `0x80B2_F6F4`.
const DATA_80B2F6F4: usize = 0x80B2_F6F4;
/// Module data at `0x8042_A310`.
const DATA_EXT_8042A310: usize = 0x8042_A310;
/// Module data at `0x80B2_F6F8`.
const DATA_80B2F6F8: usize = 0x80B2_F6F8;
/// Module data at `0x80B5_3974`.
const STR_WM_MR_HARDHIT: u32 = 0x80B5_3974;
/// Module data at `0x8042_9D5C`.
const PTR_80429D5C: usize = 0x8042_9D5C;


/// `daEnKiller_c` `MagMove` middle handler: carry, roll and model commit.
///
/// The state restarts the `+0x868` splash animator on the last frame of the
/// `+0xA0A` countdown, then runs the shared sub-object step [`bullet_bill_set_speed_x_from_target_scaled_in_water_80aa92b0`]. The position pair advances
/// by `+0xE8`/`+0xEC`; when `+0x9E0` (resp. `+0x9E4`) is `1` the matching
/// accumulated coordinate `+0x988` (resp. `+0x98C`) is used as an offset from
/// the reference point at `0x80429E00` instead, which is the "carried by the
/// player" mode. The shared roll step [`bullet_bill_step_scale_z_pos_z_and_roll_80aa8d30`], the tail, the model
/// body [`bullet_bill_dispatch_contact_nodes_80aa8470`], the animator's `+0x0C` slot and the `+0x8C4` render
/// block follow.
///
/// The record table at `0x80B53D18` installs this address at record `+0x20`
/// of the `StateID_MagMove` record (`0x80B74C10`).
///
/// # Original
/// - Ghidra: `FUN_80aa9790` at `0x80AA9790` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9790_FUN_80aa9790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0x988`, `+0x98C`, the animation and render
/// holders, and calls into `0x80AA8470`.
///
/// # Safety
/// The reference object at `0x80429E00`, the holders and the animator must be
/// live.
///
/// # Confidence
/// high - the two carry branches, the shared calls and the two vtable slots are
/// literal; `0x80AA8470` is called by address because its own export is
/// GQR-damaged.
pub unsafe fn da_en_killer_execute_state_mag_move(this: usize) {
    let killer = DaEnKiller::at(this);
    if crate::game::layouts::DaEnKiller::at(this as usize).track_countdown() == 1 {
        call1(W107_FN_800DAE80, killer.splash_addr());
    }

    bullet_bill_set_speed_x_from_target_scaled_in_water_80aa92b0(this);

    let reference = platform::read_u32(W107_SCENE_REFERENCE) as usize;
    let scene = KillerReference::at(reference as usize);
    if crate::game::layouts::DaEnKiller::at(this as usize).carry_x() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).carried_x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DaEnKiller::at(this as usize).set_carried_x(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(carried + scene.origin_x());
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    if crate::game::layouts::DaEnKiller::at(this as usize).carry_y() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).carried_y() - crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        crate::game::layouts::DaEnKiller::at(this as usize).set_carried_y(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(scene.origin_y() - carried);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }

    platform::in_frame(crate::platform::rel(0x80AA_8D30u32), || bullet_bill_step_scale_z_pos_z_and_roll_80aa8d30(this));
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || bullet_bill_probe_sides_and_spawn_smoke_80aa95e0(this));
    noop_80aa9720(this);
    call1(crate::platform::rel(W107_FN_80AA8470), this as u32);
    invoke_slot(killer.splash_addr() as usize, 0x0C);
    call1(D_CC_CLEAR, killer.render_block_addr());
}

/// `daEnKiller_c` `Move` middle handler: spin, impact spark and roll.
///
/// The state commits the pending track on the `+0x148` holder on the last
/// frame of the `+0xA0A` countdown, then runs [`bullet_bill_set_speed_x_from_target_scaled_in_water_80aa92b0`]. While `+0x9CC` is set, the x speed
/// `+0xE8` is halved and - when `+0x9D0` is clear and arming spin mode `1`
/// moves `+0x9D8` to `2` - the `Wm_ob_cmnspark` effect is raised at
/// `(+0x9AC, +0x9B0, +0xB4)` together with sound `0x1BF`, and `+0x9D8` drops
/// back to `1`. The position pair then advances and the shared roll step,
/// tail and the `+0x544`/`+0x5C0` animation slots are serviced.
///
/// The record table at `0x80B53D3C` installs this address at record `+0x20`
/// of the `StateID_Move` record (`0x80B74C50`).
///
/// # Original
/// - Ghidra: `FUN_80aa9900` at `0x80AA9900` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9900_FUN_80aa9900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0x9D8`, `+0xE8`, `+0xAC`, `+0xB0`; raises one effect and one
/// sound.
///
/// # Safety
/// The holders, the effect spawner and the sound manager must be live.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the roles of `+0x9CC`,
/// `+0x9D0` and `+0x9D8` are inferred from the spin helpers of section 71,
/// which write the same word.
pub unsafe fn da_en_killer_execute_state_move(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if crate::game::layouts::DaEnKiller::at(this as usize).track_countdown() == 1 {
        call1(D_CC_ENTRY, act.cc().addr);
    }

    bullet_bill_set_speed_x_from_target_scaled_in_water_80aa92b0(this);

    if crate::game::layouts::DaEnKiller::at(this as usize).spin_request() != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).speed().x() * read_f32(crate::platform::rel(W107_F32_HALF)));
        if crate::game::layouts::DaEnKiller::at(this as usize).spin_previous() == 0 {
            bullet_bill_arm_spin_mode_80aa8c30(this, 1);
            if crate::game::layouts::DaEnKiller::at(this as usize).unk_9d8() == 2 {
                crate::game::layouts::DaEnKiller::at(this as usize).set_unk_9d8(1);
                let mut point = crate::platform::GuestLocal::new( [
                    crate::game::layouts::DaEnKiller::at(this as usize).meet_x(),
                    crate::game::layouts::DaEnKiller::at(this as usize).meet_y(),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
                ]);
                call5(
                    M_EF_CREATE_EFFECT,
                    crate::platform::rel(STR_CMNSPARK) as u32,
                    0,
                    point.as_mut_ptr() as u32,
                    0,
                    0,
                );
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
                call4(
                    SND_OBJCT_CMN_EMY_START_SOUND,
                    platform::read_u32(W107_SOUND_MANAGER),
                    0x1BF,
                    position.as_mut_ptr() as u32,
                    0,
                );
            }
        }
    }

    let reference = platform::read_u32(W107_SCENE_REFERENCE) as usize;
    let scene = KillerReference::at(reference as usize);
    if crate::game::layouts::DaEnKiller::at(this as usize).carry_x() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).carried_x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DaEnKiller::at(this as usize).set_carried_x(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(carried + scene.origin_x());
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    if crate::game::layouts::DaEnKiller::at(this as usize).carry_y() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).carried_y() - crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        crate::game::layouts::DaEnKiller::at(this as usize).set_carried_y(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(scene.origin_y() - carried);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }

    platform::in_frame(crate::platform::rel(0x80AA_8C60u32), || bullet_bill_step_spin_and_pos_z_countdown_80aa8c60(this));
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || bullet_bill_probe_sides_and_spawn_smoke_80aa95e0(this));
    noop_80aa9720(this);
}

/// `daEnKiller_c` `SearchMove` middle handler: countdown, spin and lane run.
///
/// The `+0xA02` countdown ticks first. A non-zero `+0x9CC` arms spin mode `1`
/// (when `+0x9D0` is clear) and reports `1` to the movement step. When the
/// countdown has run out, `0x80AA93F0` runs the lane movement and a non-zero
/// result arms spin mode `2`, followed by [`bullet_bill_advance_pending_turn_80aa92e0`]; otherwise the last
/// countdown frame lowers `+0xB4` to `1564.0 - 16.0 * +0x9F0` and the actor
/// runs at the per-side speed from `0x80B2F5C8` in `+0xE8`/`+0xF4`.
///
/// The record table at `0x80B53D60` installs this address at record `+0x20`
/// of the `StateID_SearchMove` record (`0x80B74C90`).
///
/// # Original
/// - Ghidra: `FUN_80aa9ae0` at `0x80AA9AE0` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9ae0_FUN_80aa9ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0xA02`, `+0x9D4`, `+0x9FC`, `+0xA14`, `+0xB4`, `+0xE8` and
/// `+0xF4`, and services three holders.
///
/// # Safety
/// The actor must be live and `0x80AA93F0` callable.
///
/// # Confidence
/// medium - the branches and every store are literal; `0x80AA93F0` is called by
/// address because its export keeps GQR artefacts and removed blocks.
pub unsafe fn da_en_killer_execute_state_search_move(this: usize) {
    let killer = DaEnKiller::at(this);
    let countdown = crate::game::layouts::DaEnKiller::at(this as usize).lane_countdown() as i16;
    if countdown != 0 {
        crate::game::layouts::DaEnKiller::at(this as usize)
            .set_lane_countdown((countdown - 1) as u16);
    }

    let mut armed = 0u32;
    if crate::game::layouts::DaEnKiller::at(this as usize).spin_request() != 0 {
        armed = 1;
        if crate::game::layouts::DaEnKiller::at(this as usize).spin_previous() == 0 {
            platform::in_frame(crate::platform::rel(0x80AA_8C30u32), || {
                bullet_bill_arm_spin_mode_80aa8c30(this, 1)
            });
        }
    }

    if (crate::game::layouts::DaEnKiller::at(this as usize).lane_countdown() as i16) == 0 {
        if call2(crate::platform::rel(W107_FN_80AA93F0), this as u32, armed) != 0 {
            platform::in_frame(crate::platform::rel(0x80AA_8C30u32), || {
                bullet_bill_arm_spin_mode_80aa8c30(this, 2)
            });
        }
        crate::platform::call1(crate::platform::rel(0x80AA_92E0usize), this as u32);
    } else {
        if (crate::game::layouts::DaEnKiller::at(this as usize).lane_countdown() as i16) == 1 {
            let level =
                w90_u32_to_f32(crate::game::layouts::DaEnKiller::at(this as usize).loop_count());
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .set_z(
                    read_f32(crate::platform::rel(W107_F32_HEIGHT_LOW))
                        - read_f32(crate::platform::rel(W107_F32_LEVEL_STEP)) * level,
                );
        }
        let speed =
            crate::game::layouts::AgTblW107SideSpeeds::at(crate::platform::rel(W107_SIDE_SPEEDS))
                .item_0_f32(crate::game::layouts::DActor::at(this as usize).facing() as usize);
        crate::game::layouts::DBaseActor::at(this as usize)
            .speed()
            .set_x(speed);
        crate::game::layouts::DBaseActor::at(this as usize)
            .speed_target()
            .set_x(speed);
        call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    }

    platform::in_frame(crate::platform::rel(0x80AA_8B00u32), || {
        bullet_bill_step_spin_mode_80aa8b00(this)
    });
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || {
        bullet_bill_probe_sides_and_spawn_smoke_80aa95e0(this)
    });
    platform::in_frame(crate::platform::rel(0x80AA_9720u32), || noop_80aa9720(this));
    invoke_slot(killer.killer_anim_addr() as usize, 0x14);
    invoke_slot(killer.model_record_addr() as usize, 0x1C);
}

/// `daEnKiller_c` `SearchMagM` middle handler: fly to the saved target.
///
/// While `+0xA19` is `0` the handler steers towards the target pair
/// `+0x9A0`/`+0x9A4`: the delta against `+0xAC`/`+0xB0` is normalised by
/// `0x80170A00` and stored as the speed `+0xE8`/`+0xEC` (with `+0xF0` zero).
/// Once both axes are within `1.0`, the position snaps to the target,
/// `+0xA19` becomes `1`, `+0xF4` takes the per-side speed sign and `+0x11C`
/// becomes `0.03125`. The `1` stage then decelerates `+0xEC` by `0.031` per
/// frame down to zero. The shared roll step, the tail, the model body, the
/// animator and the `+0x5EC` slot close the frame.
///
/// The record table at `0x80B53D84` installs this address at record `+0x20`
/// of the `StateID_SearchMagM` record (`0x80B74CD0`).
///
/// # Original
/// - Ghidra: `FUN_80aa9c70` at `0x80AA9C70` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9c70_FUN_80aa9c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0`, `+0xAC`, `+0xB0`, `+0xA19`, `+0xF4` and
/// `+0x11C`; services four holders.
///
/// # Safety
/// The target pair must have been seeded by [`bullet_bill_pick_side_and_seed_search_lane_80aa9630`]; the holders and
/// `0x80AA8470` must be valid.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the `+0xA19` values are
/// inferred to mean "still flying" (`0`) and "arrived" (`1`) from the snap
/// store. The three `* 1.0` multiplies in the export are no-ops and are
/// omitted.
pub unsafe fn da_en_killer_execute_state_search_mag_move(this: usize) {
    let killer = DaEnKiller::at(this);
    if crate::game::layouts::DaEnKiller::at(this as usize).track_countdown() == 1 {
        call1(W107_FN_800DAE80, killer.splash_addr());
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).arrived() == 0 {
        // The delta is the original's `sp+0x10` triple (0x80AA9CD0).
        let mut delta = crate::platform::GuestLocal::at_frame(0x10, [
            crate::game::layouts::DaEnKiller::at(this as usize).target_x() - crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DaEnKiller::at(this as usize).target_y() - crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            read_f32(crate::platform::rel(W107_F32_ZERO)),
        ]);
        call1(W107_FN_80170A00, delta.as_mut_ptr() as u32);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(delta[0]);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(delta[1]);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W107_F32_ZERO)));
        call1(D_BASE_ACTOR_POS_MOVE, this as u32);

        let distance_x = (crate::game::layouts::DaEnKiller::at(this as usize).target_x() - crate::game::layouts::DBaseActor::at(this as usize).pos().x()).abs();
        let distance_y = (crate::game::layouts::DaEnKiller::at(this as usize).target_y() - crate::game::layouts::DBaseActor::at(this as usize).pos().y()).abs();
        // 0x80AA9D4C: both distances are also stored at `sp+0x8`/`sp+0xC`.
        let distances = crate::platform::GuestLocal::at_frame(0x8, [distance_x, distance_y]);
        let _ = distances.as_ptr();
        let on_x = distance_x < read_f32(crate::platform::rel(W107_F32_ONE));
        let on_z = distance_y < read_f32(crate::platform::rel(W107_F32_ONE));
        if on_x && on_z {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnKiller::at(this as usize).target_x());
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaEnKiller::at(this as usize).target_y());
            crate::game::layouts::DaEnKiller::at(this as usize).set_arrived(1);
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(crate::game::layouts::AgTblW107SideSpeeds::at(crate::platform::rel(W107_SIDE_SPEEDS)).item_0_f32(crate::game::layouts::DActor::at(this as usize).facing() as usize));
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W107_ARRIVAL_RATE)));
        }
    } else if crate::game::layouts::DaEnKiller::at(this as usize).arrived() == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() != read_f32(crate::platform::rel(W107_F32_ZERO)) {
            let mut next = crate::game::layouts::DBaseActor::at(this as usize).speed().y() - read_f32(crate::platform::rel(W107_DECELERATION));
            if next <= read_f32(crate::platform::rel(W107_F32_ZERO)) {
                next = read_f32(crate::platform::rel(W107_F32_ZERO));
            }
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(next);
        }
        call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
        call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    }

    platform::in_frame(crate::platform::rel(0x80AA_8D30u32), || bullet_bill_step_scale_z_pos_z_and_roll_80aa8d30(this));
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || bullet_bill_probe_sides_and_spawn_smoke_80aa95e0(this));
    noop_80aa9720(this);
    call1(crate::platform::rel(W107_FN_80AA8470), this as u32);
    invoke_slot(killer.splash_addr() as usize, 0x0C);
    call1(D_CC_CLEAR, killer.render_block_addr());
    invoke_slot(killer.mag_anim_addr() as usize, 0x14);
}

/// Class-vtable slot `+0x184` of `daEnKiller_c`: the per-frame bookkeeping and
/// animation reset.
///
/// The slot runs the base bookkeeping `0x800A16A0`, then - when the arm flag
/// `+0xA0C` is set - stops the `+0x868` animator (`0x800DAED0`) and releases
/// the `+0x8C4` render block. In the `killer` variant (`+0x9F4 == 1`) the
/// speed triple `+0xDC`/`+0xE0`/`+0xE4` is reset to `1.0`. Finally, when
/// `+0x9EC == 1`, the frame of the active animation holder - `+0x5C0` for the
/// `killer` variant, `+0x5EC` otherwise - is set to `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80aa9e40` at `0x80AA9E40` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9e40_FUN_80aa9e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Stops the animator, releases the render block, writes `+0xDC..+0xE4` and
/// sets one animation frame.
///
/// # Safety
/// The animator, the render block and the two animation holders must be live.
///
/// # Confidence
/// medium - the branches, the three stores and the two `0x80166EF0`-
/// shaped calls are literal, but Ghidra prints the `f64` frame before the
/// holder instead of in `f1`; the two-argument call is modelled as
/// `(f64, holder, 0)` like every other `0x80166EF0` site in this file. The
/// `0x800A16A0` call is printed without arguments and receives `this` in `r3`
/// by the original calling convention.
pub unsafe fn da_en_killer_initialize_state_die_big_fall(this: usize) {
    let killer = DaEnKiller::at(this);
    call1(D_EN_INITIALIZE_STATE_DIE_FALL, this as u32);
    if crate::game::layouts::DaEnKiller::at(this as usize).arm_flag() != 0 {
        call1(D_RIDE_CTR_RELEASE, killer.splash_addr());
        call1(D_CC_RELEASE, killer.render_block_addr());
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 1 {
        let one = read_f32(crate::platform::rel(W107_F32_ONE));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
        let frame = read_f32(crate::platform::rel(W107_F32_ZERO)) as f64;
        if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 1 {
            call3_f64(ANM_TEX_PAT_SET_FRAME, frame, killer.killer_anim_addr(), 0);
        } else {
            // observed: this arm calls `bl 0x801662F0`, not 0x80166EF0.
            call3_f64(ANM_MAT_CLR_SET_FRAME, frame, killer.mag_anim_addr(), 0);
        }
    }
}


/// Registers the ten `daEnKiller_c` states.
///
/// States: `MagMove`, `Move`, `SearchMove`, `SearchMagM`, `DieBigFall`,
/// `DieGoal`, `EatOut`, `DieOther`, `DieFumi`, `DieFall`. The first four share
/// one vtable/callback pair; the six death/eaten states share a second pair
/// and each carries an extra callback word.
///
/// # Original
/// - Ghidra: `FUN_80aaa600` at `0x80AAA600` (2,060 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa600_FUN_80aaa600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates ten `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - ten distinct `daEnKiller_c::StateID_*` strings.
pub unsafe fn register_killer_states() {
    register_state(
        crate::platform::rel(0x80B7_4C00),
        crate::platform::rel(0x80B7_4C10),
        crate::platform::rel(0x80B5_3E80),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D18),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4C40),
        crate::platform::rel(0x80B7_4C50),
        crate::platform::rel(0x80B5_3EA0),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D3C),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4C80),
        crate::platform::rel(0x80B7_4C90),
        crate::platform::rel(0x80B5_3EBC),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D60),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4CC0),
        crate::platform::rel(0x80B7_4CD0),
        crate::platform::rel(0x80B5_3EE0),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D84),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4D00),
        crate::platform::rel(0x80B7_4D0C),
        crate::platform::rel(0x80B5_3F04),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3DA8),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AF20))),
    );
    register_state(
        crate::platform::rel(0x80B7_4D40),
        crate::platform::rel(0x80B7_4D4C),
        crate::platform::rel(0x80B5_3F28),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3DCC),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AF10))),
    );
    register_state(
        crate::platform::rel(0x80B7_4D80),
        crate::platform::rel(0x80B7_4D8C),
        crate::platform::rel(0x80B5_3F48),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3DF0),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AF00))),
    );
    register_state(
        crate::platform::rel(0x80B7_4DC0),
        crate::platform::rel(0x80B7_4DCC),
        crate::platform::rel(0x80B5_3F68),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3E14),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AEF0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4E00),
        crate::platform::rel(0x80B7_4E0C),
        crate::platform::rel(0x80B5_3F88),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3E38),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AEE0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4E40),
        crate::platform::rel(0x80B7_4E4C),
        crate::platform::rel(0x80B5_3FA8),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3E5C),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AED0))),
    );
}

/// Allocates and constructs a `0xA20`-byte `killer_mag` actor.
///
/// The body is the standard descriptor of this family: base constructor
/// `0x80094E80`, class vtable `0x80B53A80`, the model-holder context at
/// `+0x524`, the model record at `+0x544`, three animation holders at
/// `+0x584`/`+0x5C0`/`+0x5EC` (each rewritten from `0x803295D8` to a
/// concrete vtable), two `0x802D7AA0` helpers at `+0x618`/`+0x740`, the
/// animator at `+0x868` and the render block at `+0x8C4`.
///
/// This address, `0x80AA63E0`, `0x80AA6520` and `0x80AA6660` are four
/// byte-identical copies of the same constructor, installed for the four
/// spawn variants of the class.
///
/// # Original
/// - Ghidra: `FUN_80aa62a0` at `0x80AA62A0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa62a0_FUN_80aa62a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when `0x801628C0` fails. The export declares the
/// function `void`, but the allocator result is live in `r3`.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and the holder
/// initialisers.
///
/// # Safety
/// The allocator and every engine constructor must be callable; the class
/// vtable and the holder vtables must be readable.
///
/// # Confidence
/// high - every allocation, store and call is literal; the class label comes
/// from the model binder [`bullet_bill_killer_bind_model_and_search_clip_80aa86c0`].
pub unsafe fn da_en_killer_c_class_init() -> usize {
    let this = call1(F_BASE_NW, 0xA20) as usize;
    let killer = DaEnKiller::at(this as usize);
    if this != 0 {
        call1(D_EN_CT, this as u32);
        platform::write_u32(this + crate::game::layouts::DaEnKiller::OFFSET_VPTR, crate::platform::rel(W90_VTABLE_CLASS) as u32);
        call1(D_HEAP_ALLOCATOR_CT, killer.unk_524_addr());
        crate::game::layouts::DaEnKiller::at(this as usize).set_model_handle(0);
        call1(MDL_CT, killer.model_record_addr());
        call1(FANM_CT, (this + DaEnKiller::OFFSET_UNK_584) as u32);
        killer.set_unk_584(crate::platform::rel(W90_VTABLE_80B330E0) as u32);
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_5bc(0);
        platform::write_u32(killer.killer_anim_addr() as usize, W90_VTABLE_803295D8 as u32);
        killer.set_unk_5c4(0);
        killer.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, killer.unk_5cc_addr());
        platform::write_u32(killer.killer_anim_addr() as usize, W90_VTABLE_80329548 as u32);
        killer.set_unk_5e8(0);
        platform::write_u32(killer.mag_anim_addr() as usize, W90_VTABLE_803295D8 as u32);
        killer.set_unk_5f0(0);
        killer.set_unk_5f4(0);
        call1(M_ALLOCATOR_CT, killer.unk_5f8_addr());
        platform::write_u32(killer.mag_anim_addr() as usize, W90_VTABLE_80329518 as u32);
        killer.set_unk_614(0);
        call1(EFFECT_CT, killer.smoke_effect_addr());
        platform::write_u32(killer.smoke_effect_addr() as usize, W90_VTABLE_80329958 as u32);
        killer.set_unk_72c(0);
        killer.set_unk_730(0);
        killer.set_unk_734(0);
        killer.set_unk_735(0);
        killer.set_unk_738(0);
        killer.set_unk_73c(0);
        call1(EFFECT_CT, killer.search_effect_addr());
        platform::write_u32(killer.search_effect_addr() as usize, W90_VTABLE_80329958 as u32);
        killer.set_unk_854(0);
        killer.set_unk_858(0);
        killer.set_unk_85c(0);
        killer.set_unk_85d(0);
        killer.set_unk_860(0);
        killer.set_unk_864(0);
        call1(D_RIDE2_POINT_CT, killer.splash_addr());
        call1(D_CC_CT, killer.render_block_addr());
    }
    this
}

/// Tests whether a spawn slot id is still free.
///
/// The id is accepted when it is non-zero and not above the live count kept in
/// the shared counter block at `0x80429F10 + 0x148` (`u16`).
///
/// # Original
/// - Ghidra: `FUN_80aaa330` at `0x80AAA330` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa330_FUN_80aaa330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `slot` - candidate slot id.
///
/// # Returns
/// `1` when `0 < slot <= count`, `0` otherwise.
///
/// # Side effects
/// None; the counter block is only read.
///
/// # Safety
/// The block at `0x80429F10` must be mapped.
///
/// # Confidence
/// high - the two comparisons and the `u16` load are literal.
pub unsafe fn bullet_bill_is_index_nonzero_within_global_count_148_80aaa330(slot: u32) -> u32 {
    // `0x80429F10` holds a pointer to the counter block.
    if slot != 0 && slot <= platform::read_u16(platform::read_u32(W107_PLAYER_COUNTERS) as usize + 0x148) as u32 {
        return 1;
    }
    0
}

/// Spawns object `0x7F` when the requested slot is free.
///
/// The output flag is cleared first; when [`bullet_bill_is_index_nonzero_within_global_count_148_80aaa330`] accepts `slot` the
/// flag becomes `1` and `0x80064610` is asked for a `0x7F` object with the
/// actor and owner words. Otherwise the call is skipped and `0` is returned.
///
/// # Original
/// - Ghidra: `FUN_80aaa360` at `0x80AAA360` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa360_FUN_80aaa360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - first spawn argument (passed as `0x80064610`'s third word).
/// * `actor` - second spawn argument (passed second).
/// * `flag` - output byte; `1` when an object was created.
/// * `slot` - slot id tested against the live count.
///
/// # Returns
/// The object handle from `0x80064610`, or `0` when the slot was busy.
///
/// # Side effects
/// Writes the one-byte output flag and may create an object.
///
/// # Safety
/// `flag` must be writable and the object factory must be callable.
///
/// # Confidence
/// medium - the guard, the flag store and the five call arguments are literal;
/// the identity of object kind `0x7F` is not established.
pub unsafe fn bullet_bill_construct_actor_7f_if_index_out_of_range_80aaa360(owner: u32, actor: u32, flag: usize, slot: u32) -> u32 {
    platform::write_u8(flag, 0);
    if bullet_bill_is_index_nonzero_within_global_count_148_80aaa330(slot) == 0 {
        platform::write_u8(flag, 1);
        return call5(D_ACTOR_CONSTRUCT, 0x7F, actor, owner, 0, 0);
    }
    0
}

/// Spawns object `0x80` when the requested slot is free.
///
/// Byte-identical to [`bullet_bill_construct_actor_7f_if_index_out_of_range_80aaa360`] except for the object kind: `0x80`
/// instead of `0x7F`.
///
/// # Original
/// - Ghidra: `FUN_80aaa400` at `0x80AAA400` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa400_FUN_80aaa400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - first spawn argument (passed as `0x80064610`'s third word).
/// * `actor` - second spawn argument (passed second).
/// * `flag` - output byte; `1` when an object was created.
/// * `slot` - slot id tested against the live count.
///
/// # Returns
/// The object handle from `0x80064610`, or `0` when the slot was busy.
///
/// # Side effects
/// Writes the one-byte output flag and may create an object.
///
/// # Safety
/// `flag` must be writable and the object factory must be callable.
///
/// # Confidence
/// medium - only the object kind differs from [`bullet_bill_construct_actor_7f_if_index_out_of_range_80aaa360`].
pub unsafe fn bullet_bill_construct_actor_80_if_index_out_of_range_80aaa400(owner: u32, actor: u32, flag: usize, slot: u32) -> u32 {
    platform::write_u8(flag, 0);
    if bullet_bill_is_index_nonzero_within_global_count_148_80aaa330(slot) == 0 {
        platform::write_u8(flag, 1);
        return call5(D_ACTOR_CONSTRUCT, 0x80, actor, owner, 0, 0);
    }
    0
}

/// State-arm callback at `+0x08` of the move-state vtable `0x80B53FFC`.
///
/// The four `daEnKiller_c` move records (`MagMove`, `Move`, `SearchMove` and
/// `SearchMagM`) all store this address in their vtable's `+0x08` slot, which
/// [`register_killer_states`] installs.
///
/// A null state is returned untouched; otherwise `0x8015F800(state, 0)`
/// detaches it and a positive `count` also calls `0x802B9280(state)`.
///
/// # Original
/// - Ghidra: `FUN_80aaae10` at `0x80AAAE10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaae10_FUN_80aaae10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - the state object; may be null.
/// * `count` - only positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Detaches and, for a positive count, frees the state.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - the vtable slot is visible in the nine-word record tables at
/// `0x80B53D18..0x80B53DA8`, and the body is the module-wide arm shape.
pub unsafe fn s_f_state_id_da_en_killer_destruct(state: usize, count: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if count > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// State-arm callback at `+0x08` of the death-state vtable `0x80B53FC8`.
///
/// The six `daEnKiller_c` death records (`DieBigFall`, `DieGoal`, `EatOut`,
/// `DieOther`, `DieFumi` and `DieFall`) store this address in their vtable's
/// `+0x08` slot. The body is byte-identical to [`s_f_state_id_da_en_killer_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80aaae70` at `0x80AAAE70` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaae70_FUN_80aaae70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - the state object; may be null.
/// * `count` - only positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Detaches and, for a positive count, frees the state.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - the second death vtable at `0x80B53FC8` names this address at
/// `+0x08`, and the body matches [`s_f_state_id_da_en_killer_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_killer_destruct(state: usize, count: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if count > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Extra callback word of the `StateID_DieFall` record.
///
/// The body is a bare constant return. [`register_killer_states`] stores the
/// result in `+0x30` of the record at `0x80B74E4C`. The value `0x80357BF4` is a
/// `main.dol` address, so the word is a function pointer rather than data in
/// this REL.
///
/// # Original
/// - Ghidra: `FUN_80aaaed0` at `0x80AAAED0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaed0_FUN_80aaaed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function and the call site that
/// consumes it is literal.
pub unsafe fn return_data_80357bf4_80aaaed0() -> u32 {
    0x8035_7BF4
}

/// Extra callback word of the `StateID_DieFumi` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74E0C`.
///
/// # Original
/// - Ghidra: `FUN_80aaaee0` at `0x80AAAEE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaee0_FUN_80aaaee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357bb4_80aaaee0() -> u32 {
    0x8035_7BB4
}

/// Extra callback word of the `StateID_DieOther` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74DCC`.
///
/// # Original
/// - Ghidra: `FUN_80aaaef0` at `0x80AAAEF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaef0_FUN_80aaaef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357D74`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357d74_80aaaef0() -> u32 {
    0x8035_7D74
}

/// Extra callback word of the `StateID_EatOut` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74D8C`. It is the same
/// word that the Puku family uses for its own `EatOut` record.
///
/// # Original
/// - Ghidra: `FUN_80aaaf00` at `0x80AAAF00` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaf00_FUN_80aaaf00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80358104`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80358104_80aaaf00() -> u32 {
    0x8035_8104
}

/// Extra callback word of the `StateID_DieGoal` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74D4C`.
///
/// # Original
/// - Ghidra: `FUN_80aaaf10` at `0x80AAAF10` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaf10_FUN_80aaaf10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357D34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357d34_80aaaf10() -> u32 {
    0x8035_7D34
}

/// Extra callback word of the `StateID_DieBigFall` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74D0C`.
///
/// # Original
/// - Ghidra: `FUN_80aaaf20` at `0x80AAAF20` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaf20_FUN_80aaaf20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357c34_80aaaf20() -> u32 {
    0x8035_7C34
}

/// Five-level `+0x30` owner walk with recursion.
///
/// Starting at `this`, the function asks the object stored at `+0x30` whether
/// it satisfies vtable slot `+0x0C`. The first level that answers non-zero is
/// returned as the *current* node; otherwise the walk descends five times and
/// then recurses on the last owner. The result is therefore the closest
/// ancestor whose `+0x30` object accepts the predicate.
///
/// # Original
/// - Ghidra: `FUN_80aab010` at `0x80AAB010` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab010_FUN_80aab010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose owner chain is walked.
///
/// # Returns
/// The matching owner, or the recursive result of the rest of the chain.
///
/// # Side effects
/// One virtual call per visited level.
///
/// # Safety
/// Every `+0x30` pointer must be null-free and point at a readable vtable.
///
/// # Confidence
/// medium - the five unrolled tests and the recursive tail are literal; the
/// predicate is passed `this` in `r3` by the original calling convention, which
/// Ghidra does not print.
pub unsafe fn s_f_state_virtual_id_da_en_killer_super_id(this: usize) -> usize {
    let mut node = this;
    let mut level = 0;
    while level < 5 {
        let owner = AgOwnerChainNode::at(node as usize).owner() as usize;
        if invoke_slot(owner, 0x0C) != 0 {
            return node;
        }
        node = owner;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x80AA_B010u32), || {
        // observed 0x80AAB0C4: `lwz r3,0x30(r31)` — the recursive frame probes
        // from the next link, not the one it already tested.
        let next = AgOwnerChainNode::at(node as usize).owner() as usize;
        s_f_state_virtual_id_da_en_killer_super_id(next)
    })
}

/// `:`-suffix name predicate of the descriptor state vtables.
///
/// Both state vtables (`0x80B53FFC` and `0x80B53FC8`) install this address at
/// `+0x1C`. The candidate name `wanted` and the object's own name - fetched
/// through class slot `+0x20` - are each trimmed at the first `:`, and the two
/// suffixes are compared.
///
/// # Original
/// - Ghidra: `FUN_80aab0f0` at `0x80AAB0F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab0f0_FUN_80aab0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the state object; its name is fetched through `+0x20`.
/// * `wanted` - the full name to compare against.
///
/// # Returns
/// `true` when both suffixes after the colon are equal.
///
/// # Side effects
/// None; both strings are read only.
///
/// # Safety
/// Both names must be NUL-terminated strings.
///
/// # Confidence
/// high - `0x802E1C40` is the module-wide `strchr` and `0x802E1AB4` the
/// `strcmp` used by every other name predicate of this file.
pub unsafe fn s_f_state_id_da_en_killer_is_same_name(this: usize, wanted: usize) -> bool {
    let mut wanted = wanted;
    let colon = call2(STRRCHR, wanted as u32, 0x3A) as usize;
    if colon != 0 {
        wanted = colon + 1;
    }
    let name = invoke_slot(this, 0x20) as usize;
    let colon = call2(STRRCHR, name as u32, 0x3A) as usize;
    call2(STRCMP, (colon + 1) as u32, wanted as u32) == 0
}

/// Argument-swapping `0x802DCBFC` forwarder of the death-state vtable.
///
/// The death-state vtable `0x80B53FC8` installs this address at `+0x2C`. The
/// two incoming words are reshuffled to `(second, second, first)` before the
/// tail call.
///
/// # Original
/// - Ghidra: `FUN_80aab1b0` at `0x80AAB1B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab1b0_FUN_80aab1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal but the hidden `r12` this-adjust pointer of
/// the C export drops the hidden `r12` value, and the target's
/// role is not established.
pub unsafe fn s_f_state_id_da_en_killer_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping `0x802DCBFC` forwarder of the death-state vtable.
///
/// The death-state table `0x80B53FC8` names this address at `+0x30`; the
/// move-state table `0x80B53FFC` is one word shorter and carries only the
/// [`s_f_state_id_da_en_killer_execute_state`] copy. The two bodies are byte-identical.
///
/// # Original
/// - Ghidra: `FUN_80aab1e0` at `0x80AAB1E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab1e0_FUN_80aab1e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_killer_execute_state`]; only the slot differs.
pub unsafe fn s_f_state_id_da_en_killer_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Spawns object kind `0x81` with the caller's two words.
///
/// # Original
/// - Ghidra: `FUN_80aaa3e0` at `0x80AAA3E0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa3e0_FUN_80aaa3e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `owner`: the first caller word (`r3`), moved to the factory's third
///   argument.
/// - `actor`: the second caller word (`r4`), forwarded as the factory's second
///   argument.
///
/// # Returns
/// The created object, or `0`.
///
/// # Side effects
/// Tail-branches to `0x80064610(0x81, actor, owner, 0, 0)`.
///
/// # Safety
/// The factory must be usable with the caller's live words.
///
/// # Confidence
/// high - the argument shuffle, the kind and both zeros are literal; the
/// "shot spawn" name is inferred from the caller's slot/record handling, and
/// the operand order matches [`bullet_bill_construct_actor_7f_if_index_out_of_range_80aaa360`] (`0x7F`) and [`bullet_bill_construct_actor_80_if_index_out_of_range_80aaa400`]
/// (`0x80`).
pub unsafe fn forward_to_d_actor_construct_80aaa3e0(owner: u32, actor: u32) -> u32 {
    call5(D_ACTOR_CONSTRUCT, 0x81, actor, owner, 0, 0)
}

// --- 122b. the nine remaining class-B rows ---------------------------------

/// Spawns object kind `0x82`: the five-word sibling of [`forward_to_d_actor_construct_80aaa3e0`].
///
/// # Original
/// - Ghidra: `FUN_80aaa480` at `0x80AAA480` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa480_FUN_80aaa480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `owner`: the first caller word (`r3`), moved to the factory's third
///   argument.
/// - `actor`: the second caller word (`r4`).
///
/// # Returns
/// The created object, or `0`.
///
/// # Side effects
/// Tail-branches to `0x80064610(0x82, actor, owner, 0, 0)`.
///
/// # Safety
/// The factory must be usable with the caller's live words.
///
/// # Confidence
/// high - word-identical to [`forward_to_d_actor_construct_80aaa3e0`] except for the kind byte, and the
/// tail target is the same import addend `0x80064610`.
pub unsafe fn forward_to_d_actor_construct_80aaa480(owner: u32, actor: u32) -> u32 {
    call5(D_ACTOR_CONSTRUCT, 0x82, actor, owner, 0, 0)
}


/// Spawn initialiser and virtual entry `+0x08` of the `killer_mag` class.
///
/// The spawn kind word at `+0x8` is one of `0x7F`, `0x80`, `0x81` or the
/// default; it selects the sub-state `+0x9EC` and the model variant `+0x9F4`
/// (`0x7F` -> `(0, 1)`, `0x80` -> `(1, 1)`, `0x81` -> `(0, 0)`, default
/// `(1, 0)`). The normal variant arms the `+0x484` collision block with mode
/// 1; the `killer` variant arms it with mode 0, bumps the shared counter at
/// `0x80429F10 + 0x148` and sets bit `0x10000` of the collision mask
/// `+0x4FC`. [`bullet_bill_killer_bind_model_and_search_clip_80aa86c0`] then binds the model and clips.
///
/// The spawn word at `+0x4` is decoded into the variant nibble `+0x9DC`
/// (`& 0xF`), the two spawn bits `+0x9E0` (bit 20) and `+0x9E4` (bit 21),
/// the variant count `+0x9E8` (`nibble 12..15 + 1`) and the loop count
/// `+0x9F0` (bits 8..11).
///
/// # Original
/// - Ghidra: `FUN_80aa67a0` at `0x80AA67A0` (1,520 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa67a0_FUN_80aa67a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor. The export obtains it from the section prologue
///   fragment `0x802DCD74`; the Rust takes it as an argument.
///
/// # Returns
/// `1` on the normal path, or `2` when [`W90_FN_80AA9630`] rejects the
/// `killer` variant. The export prints the value through the `0x802DCDC0`
/// epilogue fragment.
///
/// # Side effects
/// Writes the whole initial field set, arms collision, starts animations,
/// raises the activation effect and switches to one of the four state
/// records.
///
/// # Safety
/// The actor, its model holders and the class vtable must be live; the REL
/// data tables cited above must be readable.
///
/// # Confidence
/// medium - every branch, store and call is literal, but several field roles
/// (`+0x4` spawn bits, `+0x318..+0x324` size pair, `+0x962..+0x974`) are
/// inferred from their consumers rather than printed by the export.
pub unsafe fn da_en_killer_create_80aa67a0(this: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let killer = DaEnKiller::at(this);
    // inferred: +0x8 is the spawn/kind word; these are the three handled ids.
    let kind = fbase.profile_name() as i16;
    if kind == 0x7F {
        crate::game::layouts::DaEnKiller::at(this as usize).set_sub_state(0);
        crate::game::layouts::DaEnKiller::at(this as usize).set_killer_variant(1);
    } else if kind == 0x80 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_sub_state(1);
        crate::game::layouts::DaEnKiller::at(this as usize).set_killer_variant(1);
    } else if kind == 0x81 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_sub_state(0);
        crate::game::layouts::DaEnKiller::at(this as usize).set_killer_variant(0);
    } else {
        crate::game::layouts::DaEnKiller::at(this as usize).set_sub_state(1);
        crate::game::layouts::DaEnKiller::at(this as usize).set_killer_variant(0);
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 0 {
        call4(D_ICE_MNG_SET_ICE_STATUS, killer.collision_addr(), 1, 1, 1);
    } else {
        call4(D_ICE_MNG_SET_ICE_STATUS, killer.collision_addr(), 0, 1, 1);
        // `lwz r4,0x80429F10` then `lhz`/`sth 0x148(r4)`: a field of the object.
        let counter = platform::read_u32(W90_PLAYER_COUNTERS) as usize + 0x148;
        platform::write_u16(counter, platform::read_u16(counter).wrapping_add(1));
        killer.set_collision_mask(killer.collision_mask() | 0x1_0000);
    }
    platform::in_frame(crate::platform::rel(0x80AA_86C0u32), || bullet_bill_killer_bind_model_and_search_clip_80aa86c0(this));

    let spawn = fbase.params();
    let variant = spawn & 0xF;
    killer.set_collision_mask(killer.collision_mask() | 2);
    crate::game::layouts::DaEnKiller::at(this as usize).set_variant(variant);
    crate::game::layouts::DaEnKiller::at(this as usize).set_carry_x((spawn >> 0x14) & 1);
    crate::game::layouts::DaEnKiller::at(this as usize).set_carry_y((spawn >> 0x15) & 1);
    crate::game::layouts::DaEnKiller::at(this as usize).set_variant_count(((spawn >> 0xC) & 0xF) + 1);
    crate::game::layouts::DaEnKiller::at(this as usize).set_loop_count((spawn >> 8) & 0xF);
    crate::game::layouts::DaEnKiller::at(this as usize).set_model_offset_x(read_f32(crate::platform::rel(ZERO))); // 0.0
    crate::game::layouts::DaEnKiller::at(this as usize).set_model_offset_y(read_f32(crate::platform::rel(ZERO))); // 0.0
    crate::game::layouts::DaEnKiller::at(this as usize).set_model_offset_z(read_f32(crate::platform::rel(ZERO))); // 0.0

    if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 0 {
        let level = spawn >> 0x1C;
        let scale = if level == 0 {
            read_f32(crate::platform::rel(ONE)) // 1.0
        } else {
            w90_u32_to_f32(level)
        };
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(scale);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(scale);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(scale);
        call3(
            D_CC_SET,
            act.cc().addr,
            this as u32,
            crate::platform::rel(W90_CLIP_EMPTY_A) as u32,
        );
        call1(D_CC_ENTRY, act.cc().addr);
        crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(crate::platform::rel(0x80B2_F5F0))); // 64.0
        crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(crate::platform::rel(0x80B2_F5F4))); // 48.0
        crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(crate::platform::rel(0x80B2_F5E8))); // 0.0
        crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(0x80B2_F5EC))); // 0.0
        crate::game::layouts::DActor::at(this as usize).set_unk_36d(0);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(read_f32(crate::platform::rel(ONE))); // 1.0
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(read_f32(crate::platform::rel(ONE))); // 1.0
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(read_f32(crate::platform::rel(ONE))); // 1.0
        call3(
            D_CC_SET,
            act.cc().addr,
            this as u32,
            crate::platform::rel(W90_CLIP_EMPTY_B) as u32,
        );
        if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
            call1(D_CC_ENTRY, act.cc().addr);
        }
        crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(crate::platform::rel(0x80B2_F5E0))); // 32.0
        crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(crate::platform::rel(0x80B2_F5E4))); // 16.0
        crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(crate::platform::rel(0x80B2_F5D8))); // 0.0
        crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(0x80B2_F5DC))); // 0.0
        crate::game::layouts::DaEnKiller::at(this as usize).set_roll_offset(0x100);
    }

    if variant == 0 || variant == 2 {
        if variant == 2 {
            crate::game::layouts::DActor::at(this as usize).set_facing(((spawn >> 4) & 0xF) as u8);
        } else {
            let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;
            crate::game::layouts::DActor::at(this as usize).set_facing(side);
        }
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let x_speed = crate::game::layouts::AgTblW90SideSpeeds::at(crate::platform::rel(W90_SIDE_SPEEDS)).item_0_f32((side) as usize);
        let zero = read_f32(crate::platform::rel(ZERO)); // 0.0
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(x_speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(x_speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(SPAWN_TARGET_SPEED_Y))); // -0.125
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(zero);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblW90SideAngles::at(crate::platform::rel(W90_SIDE_ANGLES)).item_0_u16((side) as usize)) as i16);
        if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 0 {
            crate::game::layouts::DaEnKiller::at(this as usize).set_descent_countdown(0x4A);
            crate::game::layouts::DaEnKiller::at(this as usize).set_smoke_countdown(0x40);
        } else {
            crate::game::layouts::DaEnKiller::at(this as usize).set_descent_countdown(8);
            crate::game::layouts::DaEnKiller::at(this as usize).set_height_countdown(0xE);
            crate::game::layouts::DaEnKiller::at(this as usize).set_smoke_countdown(8);
        }
    } else if variant == 1 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_lane_index(0xFFFF_FFFF);
        if call1(crate::platform::rel(W90_FN_80AA9630), this as u32) == 0 {
            // observed: LAB_80aa6d78 returns 2 without touching the record.
            return 2;
        }
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblW90SideAngles::at(crate::platform::rel(W90_SIDE_ANGLES)).item_0_u16((side) as usize)) as i16);
        // observed 0x80AA6AF4..0x80AA6B00: f3 (0xF5F8 = 0.0) -> +0x320, f2
        // (0xF5FC = 0.0) -> +0x324, f1 (0xF600 = 128.0) -> +0x318, f0
        // (0xF604 = 300.0) -> +0x31C.
        crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(crate::platform::rel(0x80B2_F600))); // 128.0
        crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(crate::platform::rel(0x80B2_F604))); // 300.0
        crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(crate::platform::rel(0x80B2_F5F8))); // 0.0
        crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(0x80B2_F5FC))); // 0.0
    } else if variant < 0xB {
        if variant == 3 || variant == 4 {
            crate::game::layouts::DActor::at(this as usize).set_facing((variant - 3) as u8);
        }
        let type_index = variant as usize;
        let x_speed = read_f32(crate::platform::rel(W90_TYPE_X_SPEEDS) + type_index * 4);
        let z_speed = read_f32(crate::platform::rel(W90_TYPE_Z_SPEEDS) + type_index * 4);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(x_speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(z_speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(ZERO))); // 0.0
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(x_speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(z_speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(crate::platform::rel(ZERO))); // 0.0
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0xC000 as u16) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((platform::read_u16(crate::platform::rel(W90_TYPE_ANGLES) + type_index * 2)) as i16);
        crate::game::layouts::DaEnKiller::at(this as usize).set_descent_countdown(0);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(crate::game::layouts::DBaseActor::at(this as usize).scale().y());
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 0 {
        if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
            w90_set_state(this, crate::platform::rel(STATE_SEARCHMAGM));
        } else {
            w90_set_state(this, crate::platform::rel(STATE_MAGMOVE));
        }
        platform::in_frame(crate::platform::rel(0x80AA_8950u32), || bullet_bill_init_record_868_from_facing_row_80aa8950(this));
        call3(
            D_CC_SET,
            killer.render_block_addr(),
            this as u32,
            crate::platform::rel(W90_CLIP_EMPTY_A) as u32,
        );
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_962(2);
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_964(platform::read_u8(W90_PORT_BYTE));
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_96c(read_f32(crate::platform::rel(ZERO))); // 0.0
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_970(read_f32(crate::platform::rel(0x80B2_F6AC))); // 26.0
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_974(read_f32(crate::platform::rel(0x80B2_F6B0))); // 30.0
        crate::game::layouts::DaEnKiller::at(this as usize).set_arm_flag(1);

        // observed: the export keeps four rotating locals; the branch at
        // +0x348 selects one of two three-word tails.
        let mut tail = [
            read_f32(crate::platform::rel(0x80B2_F6C8)), // 20.0
            read_f32(crate::platform::rel(0x80B2_F6CC)), // -24.0
            read_f32(crate::platform::rel(0x80B2_F6C0)), // 3.0
            read_f32(crate::platform::rel(0x80B2_F6C4)), // -10.0
        ];
        let head;
        if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
            head = read_f32(crate::platform::rel(0x80B2_F6D0)); // -16.0
            crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8e0(read_f32(crate::platform::rel(0x80B2_F6D4))); // 22.0
        } else {
            head = read_f32(crate::platform::rel(LEVEL_HEIGHT_STEP)); // 16.0
            crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8e0(read_f32(crate::platform::rel(0x80B2_F6B8))); // -22.0
            tail = [
                read_f32(crate::platform::rel(0x80B2_F6C0)), // 3.0
                read_f32(crate::platform::rel(0x80B2_F6C4)), // -10.0
                read_f32(crate::platform::rel(0x80B2_F6C8)), // 20.0
                read_f32(crate::platform::rel(0x80B2_F6CC)), // -24.0
            ];
        }
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8e4(read_f32(crate::platform::rel(ZERO))); // 0.0
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8e8(read_f32(crate::platform::rel(0x80B2_F6BC))); // 11.0
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8ec(read_f32(crate::platform::rel(ZERO))); // 0.0
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_968(head);
        let head_x = crate::game::layouts::DaEnKiller::at(this as usize).unk_968();
        let head_y = crate::game::layouts::DaEnKiller::at(this as usize).unk_96c();
        let head_z = crate::game::layouts::DaEnKiller::at(this as usize).unk_970();
        let head_w = crate::game::layouts::DaEnKiller::at(this as usize).unk_974();
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(head_x);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(head_y);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(head_z);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(head_w);
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_904(tail[0]);
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_908(tail[1]);
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_90c(tail[2]);
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_910(tail[3]);
        call1(D_CC_ENTRY, killer.render_block_addr());
    } else {
        if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
            w90_set_state(this, crate::platform::rel(STATE_SEARCHMOVE));
        } else {
            w90_set_state(this, crate::platform::rel(STATE_MOVE));
        }
        if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(read_f32(crate::platform::rel(0x80B2_F6DC))); // 2.0
        } else {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(read_f32(crate::platform::rel(0x80B2_F6D8))); // -2.0
        }
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(read_f32(crate::platform::rel(0x80B2_F6E0))); // 12.0
    }

    w90_class_call0(this, 0x2C);
    1
}

/// Commits the actor transform and refreshes the three cached model offsets.
///
/// The position `+0xAC..+0xB4` and the three halfword angles
/// `+0x100..+0x104` are converted in place by `0x80064AF0`, the `+0x7C`
/// matrix is rebuilt by `0x801C0BD0`, the three rotation helpers write the
/// yaw/pitch/roll of that matrix back, and the `+0x544` model record is
/// committed with the `+0xDC` scale vector. Finally `0x80168180` supplies the
/// current matrix and its translation column is cached at
/// `+0x994..+0x99C`.
///
/// # Original
/// - Ghidra: `FUN_80aa6fc0` at `0x80AA6FC0` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6fc0_FUN_80aa6fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor with position `+0xAC`, angles `+0x100`, matrix `+0x7C`,
///   model record `+0x544`, scale `+0xDC` and cache `+0x994`.
///
/// # Side effects
/// Rewrites the position and angle block in place, the `+0x7C` matrix, the
/// model record and the three cached offsets.
///
/// # Safety
/// The actor, the matrix scratch space and the model record must be live.
///
/// # Confidence
/// high - the conversion, the three rotation writes, the commit pair and the
/// matrix read are all literal.
pub unsafe fn bullet_bill_commit_transform_and_cache_model_offset_80aa6fc0(this: usize) {
    let body = DBaseActor::at(this);
    let killer = DaEnKiller::at(this);
    // Every local sits at the original's own slot (`sp+0x1C`, `+0x14`, `+0x10`,
    // `+0xC`, `+0x8`, `+0x28`): the caller's next guest calls read the bytes
    // this frame leaves behind.
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::at_frame(0x14, [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        lfs_f64(position[0]),
        lfs_f64(position[1]),
        lfs_f64(position[2]),
        body.matrix_addr(),
    );

    let mut middle = crate::platform::GuestLocal::at_frame(0x10, rotation[1]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        (middle.as_mut_ptr() as *mut u16) as u32,
    );
    let mut first = crate::platform::GuestLocal::at_frame(0xC, rotation[0]);
    call2(M_MTX_XROT_M, body.matrix_addr(), (first.as_mut_ptr() as *mut u16) as u32);
    let mut last = crate::platform::GuestLocal::at_frame(0x8, rotation[2]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), (last.as_mut_ptr() as *mut u16) as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, killer.model_record_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, killer.model_record_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, killer.model_record_addr(), 0);

    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x28, [0u32; 12]);
    call3(BMDL_GET_NODE_WORLD_MTX, killer.model_record_addr(), 0, matrix.as_mut_ptr() as u32);
    // observed: the translation column sits at word indices 3, 7 and 11.
    crate::game::layouts::DaEnKiller::at(this as usize).set_model_offset_x(f32::from_bits(matrix[3]));
    crate::game::layouts::DaEnKiller::at(this as usize).set_model_offset_y(f32::from_bits(matrix[7]));
    crate::game::layouts::DaEnKiller::at(this as usize).set_model_offset_z(f32::from_bits(matrix[11]));
}

/// Per-frame step of the `killer_mag` actor.
///
/// [`bullet_bill_commit_transform_and_cache_model_offset_80aa6fc0`] commits the transform, the three countdowns `+0xA08`,
/// `+0xA06` and `+0xA0A` are decremented, the embedded `+0x394` object runs
/// its virtual step `+0x10`, `0x80064F50(this, 0)` updates the actor mode and
/// the saved state word `+0x9CC` is moved to `+0x9D0` and cleared.
///
/// # Original
/// - Ghidra: `FUN_80aa6d90` at `0x80AA6D90` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6d90_FUN_80aa6d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor. The three countdowns and the `+0x394` sub-object are
///   the only fields it touches besides `+0x9CC`/`+0x9D0`.
///
/// # Returns
/// Always `1` (the export returns the word through `0x802DCDC0`).
///
/// # Side effects
/// Decrements three timers, runs the sub-object step, writes the mode word
/// and moves/clears the saved state.
///
/// # Safety
/// The actor, the `+0x394` vtable and the engine mode setter must be valid.
///
/// # Confidence
/// high - every call, timer and store is literal; only the two state words
/// are unnamed.
pub unsafe fn da_en_killer_execute(this: usize) -> u32 {
    // The `+0x394` step below reads stack bytes this callee's frame leaves.
    platform::in_frame(crate::platform::rel(0x80AA_6FC0u32), || bullet_bill_commit_transform_and_cache_model_offset_80aa6fc0(this));

    for offset in [0xA08usize, 0xA06, 0xA0A] {
        let value = read_i16(this + offset);
        if value != 0 {
            platform::write_u16(this + offset, (value - 1) as u16);
        }
    }

    // observed: +0x394 is an embedded object with its own vtable at +0x394.
    let vtable = platform::read_u32(this + STATE_MGR) as usize;
    call1(
        platform::read_u32(vtable + 0x10) as usize,
        (this + STATE_MGR) as u32,
    );
    call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 0);
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_previous(crate::game::layouts::DaEnKiller::at(this as usize).spin_request());
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_request(0);
    1
}

/// Reports a contact with a player, either as a normal touch or as damage.
///
/// The side-probe flag `+0x45D` selects the two paths: clear means "not
/// touching", so the actor is detached from the player through `0x80096700`;
/// set means the player is still in contact, so the character type from the
/// player's class slot `+0x6C` is added to the six-argument damage report
/// `0x800E20A0`.
///
/// # Original
/// - Ghidra: `FUN_80aa7570` at `0x80AA7570` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa7570_FUN_80aa7570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; only the flag at `+0x45D` is read.
/// * `player` - the player object the contact belongs to.
///
/// # Side effects
/// Either detaches the contact or emits a damage report with the two
/// `main.dol` doubles at `0x8042CC88`/`0x8042CC8C` and the global word at
/// `0x8042A050`.
///
/// # Safety
/// The player object and its class vtable must be live.
///
/// # Confidence
/// medium - the branch and both calls are literal, but the export prints no
/// operands for `0x80096700`, so the two arguments are the live `r3`/`r4`.
pub unsafe fn da_en_killer_fumi_score_set(this: usize, player: usize) {
    let en = DEn::at(this);
    let report_word = platform::read_u32(0x8042_A050);
    if !en.in_water() {
        // inferred: the export prints no operands; r3/r4 still hold the pair.
        call2(D_EN_FUMI_SCORE_SET, this as u32, player as u32);
    } else {
        // observed 0x80AA75CC `extsb r6,r0` before the 0x800E20A0 call.
        let kind = w90_player_kind(player) as i8 as i32 as u32;
        w90_call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            // observed: `lfs f1` / `lfs f2` (two f32s 4 bytes apart).
            read_f32(0x8042_CC88) as f64,
            read_f32(0x8042_CC8C) as f64,
            report_word,
            this as u32,
            1,
            kind,
        );
    }
}

/// Picks the meeting point of two actors' x/y positions.
///
/// Both members get their `+0x9D8` mode word set (`2` on the first, `1` on
/// the second). The meeting x is the lower of the two `+0xAC` values plus
/// half their distance; the meeting y is computed the same way from `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80aa7680` at `0x80AA7680` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa7680_FUN_80aa7680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - the actor whose `+0x9AC`/`+0x9B0` meeting point is written.
/// * `second` - the partner actor, read-only.
///
/// # Side effects
/// Writes `+0x9D8` on both actors and `+0x9AC`/`+0x9B0` on `first`.
///
/// # Safety
/// Both actors must be live. The export's first printed parameter is unused
/// and is therefore omitted from the signature.
///
/// # Confidence
/// medium - the two midpoint formulas are literal; the role of `+0x9D8` is
/// inferred from the two constant modes.
pub unsafe fn bullet_bill_mark_pair_and_store_point_past_max_coords_80aa7680(_this: usize, first: usize, second: usize) {
    let first_body = DBaseActor::at(first);
    let first_killer = DaEnKiller::at(first);
    let second_body = DBaseActor::at(second);
    let second_killer = DaEnKiller::at(second);
    let half = read_f32(crate::platform::rel(0x80B2_F700)); // 0.5
    first_killer.set_unk_9d8(2);
    second_killer.set_unk_9d8(1);

    let first_y = first_body.pos().y();
    let second_y = second_body.pos().y();
    let first_x = first_body.pos().x();
    let second_x = second_body.pos().x();

    let distance_x = (first_x - second_x).abs();
    // observed: `cror 2,1,2` at 0x80AA76E0: the first arm is taken on `>=`.
    first_killer.set_meet_x((if first_x >= second_x {
            second_x + half * distance_x
        } else {
            first_x + half * distance_x
        }).to_bits());
    let distance_y = (first_y - second_y).abs();
    first_killer.set_meet_y((if first_y >= second_y {
            second_y + half * distance_y
        } else {
            first_y + half * distance_y
        }).to_bits());
}

/// Arms the attack record for a hit from the actor's back side.
///
/// The record at `+0x414` is filled with the reversed lateral speed
/// (`-(+0xE8)`), the forward speed `+0xEC`, the five-word preset at
/// `0x80B2F730` (`-4.0`, `-0.1875`, `0x80357BB4`, `-1`, `-1`), the flipped
/// side byte `+0x348 ^ 1` and the constant kind byte `0xFF` taken from the
/// high half of `0x80B2F744`. The `+0x9C4` arm word and the `+0x432` valid
/// flag are both set.
///
/// # Original
/// - Ghidra: `FUN_80aa7b90` at `0x80AA7B90` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa7b90_FUN_80aa7b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose attack record is armed.
///
/// # Side effects
/// Writes eight words and two bytes of the `+0x414` record.
///
/// # Safety
/// The actor and the `0x80B2F730` table must be readable.
///
/// # Confidence
/// high - every load, store and mask is literal; only the record's consumer
/// is outside this lane.
pub unsafe fn bullet_bill_set_death_info_arm1_80aa7b90(this: usize) {
    crate::game::layouts::DaEnKiller::at(this as usize).set_attack_arm(1);
    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).speed().y().to_bits()));
    for (index, offset) in [0x41Cusize, 0x420, 0x424, 0x428, 0x42C].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(W90_ATTACK_WORDS_A) + index * 4),
        );
    }
    crate::game::layouts::DEn::at(this as usize).set_death_variant(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot((platform::read_u32(crate::platform::rel(W90_ATTACK_KIND_BYTE)) >> 16) as u8);
}

/// Arms the attack record for a hit from the actor's front side.
///
/// This is the sibling of [`bullet_bill_set_death_info_arm1_80aa7b90`]: the lateral speed keeps its sign,
/// the preset at `0x80B2F750` is the same five words, the side byte is
/// `+0x348` unchanged and the kind byte is the player's character type from
/// its class slot `+0x6C`.
///
/// # Original
/// - Ghidra: `FUN_80aa7c50` at `0x80AA7C50` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa7c50_FUN_80aa7c50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose attack record is armed.
/// * `player` - the player the record is aimed at.
///
/// # Side effects
/// Writes the `+0x414` record and the `+0x9C4` arm word.
///
/// # Safety
/// The player object and its class vtable must be live.
///
/// # Confidence
/// high - every store is literal; the character-type read is the same slot
/// used by the other attack helpers of this family.
pub unsafe fn bullet_bill_set_death_info_arm0_from_player_80aa7c50(this: usize, player: usize) {
    crate::game::layouts::DaEnKiller::at(this as usize).set_attack_arm(0);
    let kind = w90_player_kind(player);
    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).speed().y().to_bits()));
    for (index, offset) in [0x41Cusize, 0x420, 0x424, 0x428, 0x42C].iter().enumerate() {
        platform::write_u32(
            this + offset,
            platform::read_u32(crate::platform::rel(W90_ATTACK_WORDS_B) + index * 4),
        );
    }
    crate::game::layouts::DEn::at(this as usize).set_death_variant(crate::game::layouts::DActor::at(this as usize).facing());
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(kind);
}

/// Reacts to one player contact and rebuilds the attack record from it.
///
/// The comparison `0x80064A30(this.x + 0xD0, player.x + 0xD0)` returns the
/// side code stored at `+0x430`. The actor's `+0x90`/`+0x94` words plus the
/// constant `5500.0` are handed to `0x800954D0(actor, &vector)`; their roles
/// are not printed by the export. The player's combo counter at `+0x134` is
/// advanced through `0x80065B80` and clamped to `8`, and the record is
/// completed with one word from the `0x8042C1B0` side table, the three
/// `0x8042C2D0/D4/D8` globals, the two `0x80B2F778/F780` words and the
/// player's character type.
///
/// # Original
/// - Ghidra: `FUN_80aa7d30` at `0x80AA7D30` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa7d30_FUN_80aa7d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose `+0x414` record is written.
/// * `node` - one contact-list node; `+0x4` holds the player object.
///
/// # Side effects
/// Emits `0x800954D0`, advances the player combo counter and writes the whole
/// attack record.
///
/// # Safety
/// The node must belong to the actor's contact list and the player object must
/// be live.
///
/// # Confidence
/// medium - the branch, counter clamp and every store are literal; the roles
/// of `+0x90`/`+0x94` and of the `0x8042C1B0` table are inferred.
pub unsafe fn da_en_killer_hit_callback_shell(this: usize, other: usize, node: usize) {
    let contact = KillerContact::at(node);
    // observed: `lwz r27,4(r5)`: the player comes from `r5`; `r4` (kept in
    // r26) supplies the `+0x90`/`+0x94` pair below.
    let player = contact.object() as usize;
    let player_act = DActor::at(player as usize);
    let player_body = DBaseActor::at(player as usize);
    if player == 0 {
        return;
    }

    let side = w90_call2_f64x2(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x()) as f64,
        (player_body.pos().x() + player_body.center_offset().x()) as f64,
    );
    let kind = w90_player_kind(player);

    let mut vector = crate::platform::GuestLocal::new( [
        platform::read_u32(other + DBaseActor::OFFSET_MATRIX + 20),
        platform::read_u32(other + DBaseActor::OFFSET_MATRIX + 24),
        platform::read_u32(crate::platform::rel(0x80B2_F788)), // 5500.0
    ]);
    call2(D_EN_HITDAMAGE_EFFECT, this as u32, vector.as_mut_ptr() as u32);

    let mut combo = 0xFFFF_FFFFu32;
    if (kind as u32) < 4 {
        call3(
            D_ACTOR_SLIDE_COMBO_SE,
            player as u32,
            player_act.unk_134(),
            0,
        );
        let next = (player_act.unk_134() as i32) + 1;
        player_act.set_unk_134((next) as u32);
        if next > 7 {
            player_act.set_unk_134(8);
        }
        combo = player_act.unk_134();
    }

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(crate::game::layouts::AgTblW90SideWords::at(W90_SIDE_WORDS).item_0((side & 0xFF) as usize)));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(crate::game::layouts::AgTblW90GlobalTriple::at(W90_GLOBAL_TRIPLE).word_4()));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(crate::game::layouts::AgTblW90GlobalTriple::at(W90_GLOBAL_TRIPLE).word_8()));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(W90_GLOBAL_TRIPLE)));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(0x80B2_F778)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(combo);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(crate::platform::rel(0x80B2_F780)));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(kind);
}

/// Builds the attack record from a player the actor is currently touching.
///
/// The actor's virtual slot `+0x164` is invoked first, then the player's
/// position (`+0xAC`/`+0xB0`) plus the constant `5500.0` is submitted through
/// the actor's virtual slot `+0x20C`. `0x8009F690`/`0x8009F710` read the
/// player's action state into the record word at `+0x428`. The remaining
/// words are the side table at `0x8042C1B0`, the three `0x8042C2D0/D4/D8`
/// globals and the `0x80B2F7C0/F7C8` pair.
///
/// # Original
/// - Ghidra: `FUN_80aa8170` at `0x80AA8170` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8170_FUN_80aa8170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose record is written.
/// * `player` - the player in contact.
///
/// # Side effects
/// Two class-virtual calls, one action lookup and eight record stores.
///
/// # Safety
/// Both actors and their vtables must be live.
///
/// # Confidence
/// medium - the calls and stores are literal; the two record tails and the
/// `+0x20C` argument vector are interpreted from their consumers.
pub unsafe fn bullet_bill_build_player_hit_record_vslot164_80aa8170(this: usize, player: usize) {
    let killer = DaEnKiller::at(this);
    let player_body = DBaseActor::at(player);
    let side = w90_call2_f64x2(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x()) as f64,
        (player_body.pos().x() + player_body.center_offset().x()) as f64,
    );
    let kind = w90_player_kind(player);
    w90_class_call0(this, 0x164);

    let mut point = crate::platform::GuestLocal::new( [
        player_body.pos().x().to_bits(),
        player_body.pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x80B2_F788)), // 5500.0
    ]);
    call2(
        vmethod(this, VPTR, 0x20C),
        this as u32,
        point.as_mut_ptr() as u32,
    );

    let action = call1(D_EN_COMBO_CALC_PL_COMBO_CNT, player as u32);
    let value = call2(D_EN_COMBO_GET_COMBO_SCORE, killer.unk_510_addr(), action);

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(crate::game::layouts::AgTblW90SideWords::at(W90_SIDE_WORDS).item_0((side & 0xFF) as usize)));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(crate::game::layouts::AgTblW90GlobalTriple::at(W90_GLOBAL_TRIPLE).word_4()));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(crate::game::layouts::AgTblW90GlobalTriple::at(W90_GLOBAL_TRIPLE).word_8()));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(W90_GLOBAL_TRIPLE)));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(W90_ATTACK_TAIL_A)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(value);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(crate::game::layouts::AgTblW90AttackTailA::at(crate::platform::rel(W90_ATTACK_TAIL_A)).word_8());
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(kind);
}

/// Second copy of the player-driven attack record builder.
///
/// Identical to [`bullet_bill_build_player_hit_record_vslot164_80aa8170`] except for the actor's virtual slot
/// (`+0x158` instead of `+0x164`) and the record tail
/// (`0x80B2F7E0/F7E8` instead of `0x80B2F7C0/F7C8`). The export is reached
/// from [`bullet_bill_dispatch_contact_nodes_80aa8470`] when the player is not carrying the "grabbed" flag.
///
/// # Original
/// - Ghidra: `FUN_80aa82f0` at `0x80AA82F0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa82f0_FUN_80aa82f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose record is written.
/// * `player` - the player in contact.
///
/// # Side effects
/// Two class-virtual calls, one action lookup and eight record stores.
///
/// # Safety
/// Both actors and their vtables must be live.
///
/// # Confidence
/// medium - same reasoning as [`bullet_bill_build_player_hit_record_vslot164_80aa8170`]; the two differences are
/// literal in the export.
pub unsafe fn bullet_bill_build_player_hit_record_vslot158_80aa82f0(this: usize, player: usize) {
    let killer = DaEnKiller::at(this);
    let player_body = DBaseActor::at(player);
    let side = w90_call2_f64x2(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x()) as f64,
        (player_body.pos().x() + player_body.center_offset().x()) as f64,
    );
    let kind = w90_player_kind(player);
    w90_class_call0(this, 0x158);

    let mut point = crate::platform::GuestLocal::new( [
        player_body.pos().x().to_bits(),
        player_body.pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x80B2_F788)), // 5500.0
    ]);
    call2(
        vmethod(this, VPTR, 0x20C),
        this as u32,
        point.as_mut_ptr() as u32,
    );

    let action = call1(D_EN_COMBO_CALC_PL_COMBO_CNT, player as u32);
    let value = call2(D_EN_COMBO_GET_COMBO_SCORE, killer.unk_510_addr(), action);

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(crate::game::layouts::AgTblW90SideWords::at(W90_SIDE_WORDS).item_0((side & 0xFF) as usize)));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(crate::game::layouts::AgTblW90GlobalTriple::at(W90_GLOBAL_TRIPLE).word_4()));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(crate::game::layouts::AgTblW90GlobalTriple::at(W90_GLOBAL_TRIPLE).word_8()));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(W90_GLOBAL_TRIPLE)));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(W90_ATTACK_TAIL_B)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(value);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(crate::game::layouts::AgTblW90AttackTailB::at(crate::platform::rel(W90_ATTACK_TAIL_B)).word_8());
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(kind);
}

/// Binds the `killer_mag` / `killer` model and its `search` clip.
///
/// The variant flag `+0x9F4` indexes the model-name table `0x80B53998` and
/// the archive table `0x80B539D0`; the same flag indexes the lookup table
/// `0x80B539D8`. The sequence is the family's standard one: reset the
/// `+0x524` loader with `0x800690C0`, load the archive with `0x800DF180` into
/// `+0x540`, look the model up with `0x80239E30` and bind it to `+0x544` with
/// `0x80169D90` (animation id `0x23`, or `0x128` for the `killer_mag`
/// sub-state). When `+0x9EC` is set the `search` clip is bound to `+0x5C0`
/// (variant `killer`) or `+0x5EC` (variant `killer_mag`) and blended with
/// `1.0`. `0x800690E0` closes the loader.
///
/// # Original
/// - Ghidra: `FUN_80aa86c0` at `0x80AA86C0` (644 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa86c0_FUN_80aa86c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x9EC`, `+0x9F4` and the holder chain.
///
/// # Side effects
/// Loads the archive, binds model and clip holders and writes `+0x540`,
/// `+0x5BC`.
///
/// # Safety
/// The actor's holders must be initialised and the REL data tables readable.
///
/// # Confidence
/// high - the two asset names, the `search` clip and every call are printed
/// literally; only the animation ids are opaque constants.
pub unsafe fn bullet_bill_killer_bind_model_and_search_clip_80aa86c0(this: usize) {
    let killer = DaEnKiller::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        killer.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let variant = crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() as usize;
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(PTR_MODEL_NAMES) + variant * 4),
        platform::read_u32(crate::platform::rel(PTR_ARCHIVES) + variant * 4),
    );
    crate::game::layouts::DaEnKiller::at(this as usize).set_model_handle(model);

    let mut animation = 0x23u32;
    if variant == 0 && crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
        animation = 0x128;
    }
    let node = call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnKiller::OFFSET_MODEL_HANDLE) as u32,
        platform::read_u32(crate::platform::rel(PTR_MODEL_LOOKUP) + variant * 4),
    );
    let mut node_word = crate::platform::GuestLocal::new( node);
    call6(
        MDL_CREATE,
        killer.model_record_addr(),
        ((node_word.as_mut_ptr() as *mut u32)) as u32,
        killer.unk_524_addr(),
        animation,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, killer.model_record_addr());

    if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 1 && crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
        let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
            (this + DaEnKiller::OFFSET_MODEL_HANDLE) as u32,
            crate::platform::rel(STR_SEARCH) as u32,
        );
        let mut node_arg = crate::platform::GuestLocal::new( node);
        let mut clip_arg = crate::platform::GuestLocal::new( clip);
        call5(
            ANM_CHR_CREATE,
            (this + DaEnKiller::OFFSET_UNK_584) as u32,
            ((node_arg.as_mut_ptr() as *mut u32)) as u32,
            ((clip_arg.as_mut_ptr() as *mut u32)) as u32,
            killer.unk_524_addr(),
            0,
        );
        let mut single = crate::platform::GuestLocal::new( [clip]);
        call4(
            ANM_CHR_SET_ANM,
            (this + DaEnKiller::OFFSET_UNK_584) as u32,
            killer.model_record_addr(),
            single.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            read_f32(crate::platform::rel(ONE)) as f64, // 1.0
            killer.model_record_addr(),
            (this + DaEnKiller::OFFSET_UNK_584) as u32,
        );
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
        if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 1 {
            let clip = call2(
                RES_FILE_GET_RES_ANM_TEX_PAT,
                (this + DaEnKiller::OFFSET_MODEL_HANDLE) as u32,
                crate::platform::rel(STR_SEARCH) as u32,
            );
            crate::game::layouts::DaEnKiller::at(this as usize).set_unk_5bc(clip);
            let mut node_arg = crate::platform::GuestLocal::new( node);
            let mut clip_arg = crate::platform::GuestLocal::new( clip);
            call6(
                ANM_TEX_PAT_CREATE,
                killer.killer_anim_addr(),
                ((node_arg.as_mut_ptr() as *mut u32)) as u32,
                ((clip_arg.as_mut_ptr() as *mut u32)) as u32,
                killer.unk_524_addr(),
                0,
                1,
            );
            let mut single = crate::platform::GuestLocal::new( [clip]);
            call5(
                ANM_TEX_PAT_SET_ANM,
                killer.killer_anim_addr(),
                killer.model_record_addr(),
                single.as_mut_ptr() as u32,
                0,
                0,
            );
            let model_vtable = platform::read_u32(crate::game::layouts::DaEnKiller::at(this as usize).model_record_addr() as usize) as usize;
            call2(
                platform::read_u32(model_vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
                killer.model_record_addr(),
                killer.killer_anim_addr(),
            );
            call3_f64(
                ANM_TEX_PAT_SET_RATE,
                read_f32(crate::platform::rel(ONE)) as f64, // 1.0
                killer.killer_anim_addr(),
                0,
            );
            call3_f64(
                ANM_TEX_PAT_SET_FRAME,
                read_f32(crate::platform::rel(ONE)) as f64, // 1.0
                killer.killer_anim_addr(),
                0,
            );
        } else {
            let clip = call2(
                RES_FILE_GET_RES_ANM_CLR,
                (this + DaEnKiller::OFFSET_MODEL_HANDLE) as u32,
                crate::platform::rel(STR_SEARCH) as u32,
            );
            let mut node_arg = crate::platform::GuestLocal::new( node);
            let mut clip_arg = crate::platform::GuestLocal::new( clip);
            call6(
                ANM_MAT_CLR_CREATE,
                killer.mag_anim_addr(),
                ((node_arg.as_mut_ptr() as *mut u32)) as u32,
                ((clip_arg.as_mut_ptr() as *mut u32)) as u32,
                killer.unk_524_addr(),
                0,
                1,
            );
            let model_vtable = platform::read_u32(crate::game::layouts::DaEnKiller::at(this as usize).model_record_addr() as usize) as usize;
            call2(
                platform::read_u32(model_vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
                killer.model_record_addr(),
                killer.mag_anim_addr(),
            );
            call3(ANM_MAT_CLR_SET_PLAY_MODE, killer.mag_anim_addr(), 0, 0);
            call3_f64(
                ANM_MAT_CLR_SET_FRAME,
                read_f32(crate::platform::rel(ZERO)) as f64, // 0.0
                killer.mag_anim_addr(),
                0,
            );
        }
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, killer.unk_524_addr());
}

/// Fills the wall-foot splash state from the per-side angle row.
///
/// `0x800DB530` receives the four floats of row `+0x348` at `0x80B2F7F8`
/// (32 bytes per row, `36/8/12/28` for row 0) and writes the `+0x868` splash
/// record. The record's `+0x3C` limit is `0x200`, its port byte comes from
/// `0x80429D28`, its kind byte is `3`, and the `0xA0C` arm flag is set.
///
/// # Original
/// - Ghidra: `FUN_80aa8950` at `0x80AA8950` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8950_FUN_80aa8950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads the side byte `+0x348`.
///
/// # Side effects
/// Initialises the `+0x868` splash record and sets `+0xA0C`.
///
/// # Safety
/// The `0x80B2F7F8` table and the `+0x868` record must be valid.
///
/// # Confidence
/// high - the row arithmetic, the five calls and every store are literal.
pub unsafe fn bullet_bill_init_record_868_from_facing_row_80aa8950(this: usize) {
    let killer = DaEnKiller::at(this);
    let row = crate::platform::rel(0x80B2_F7F8) + crate::game::layouts::DActor::at(this as usize).facing() as usize * 0x10;
    call6_f64x4(
        W90_FN_800DB530,
        read_f32(row) as f64,
        read_f32(row + 4) as f64,
        read_f32(row + 8) as f64,
        read_f32(row + 12) as f64,
        killer.splash_addr(),
        this as u32,
    );
    crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8a4(0x200);
    crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8b2(platform::read_u8(W90_PORT_BYTE));
    crate::game::layouts::DaEnKiller::at(this as usize).set_unk_8ad(3);
    call1(W90_FN_800DAE80, killer.splash_addr());
    crate::game::layouts::DaEnKiller::at(this as usize).set_arm_flag(1);
}

/// Adds `0.0078125` per frame to the roll offset `+0xE4`, clamped to `+0xE0`.
///
/// # Original
/// - Ghidra: `FUN_80aa89f0` at `0x80AA89F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa89f0_FUN_80aa89f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor with the offset `+0xE4` and its limit `+0xE0`.
///
/// # Side effects
/// Writes `+0xE4`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the add, compare and clamp are literal.
pub unsafe fn bullet_bill_grow_scale_z_clamped_to_scale_y_80aa89f0(this: usize) {
    // observed: `lfd` of the double 0.0078125 at 0x80B2_F818, `fadd` (double)
    // and `frsp`; its first word read as an f32 would be 1.0.
    let next = (crate::game::layouts::DBaseActor::at(this as usize).scale().z() as f64 + read_f64(crate::platform::rel(0x80B2_F818))) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(next);
    // 0x80AA8A10: `cror eq, gt, eq; bnelr`, so an unordered (NaN) compare returns.
    if !(next >= crate::game::layouts::DBaseActor::at(this as usize).scale().y()) {
        return;
    }
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(crate::game::layouts::DBaseActor::at(this as usize).scale().y());
}

/// Advances the roll offset `+0xA12` towards or away from its limit.
///
/// When the roll angle `+0x104` is past `+0xFFF` on the side selected by
/// `side`, the offset is decremented by `step` and floored at `0`; otherwise
/// it is incremented by `step` and limited to `limit`.
///
/// # Original
/// - Ghidra: `FUN_80aa8a20` at `0x80AA8A20` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8a20_FUN_80aa8a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads angle `+0x104` and offset `+0xA12`.
/// * `side` - 0 compares against `+0xFFF`, any other value against `-0xFFF`.
/// * `limit` - upper bound of the offset.
/// * `step` - signed increment.
///
/// # Side effects
/// Writes `+0xA12`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - every compare and both clamps are literal.
pub unsafe fn bullet_bill_step_roll_offset_between_zero_and_limit_80aa8a20(this: usize, side: u32, limit: i32, step: i16) {
    let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().z();
    let past_limit = if side == 0 {
        angle > 0xFFF
    } else {
        angle < -0xFFF
    };

    if past_limit {
        let value = (crate::game::layouts::DaEnKiller::at(this as usize).roll_offset() as i16).wrapping_sub(step);
        crate::game::layouts::DaEnKiller::at(this as usize).set_roll_offset(value as u16);
        if value > 0 {
            return;
        }
        crate::game::layouts::DaEnKiller::at(this as usize).set_roll_offset(0);
    } else {
        let value = (crate::game::layouts::DaEnKiller::at(this as usize).roll_offset() as i16).wrapping_add(step);
        crate::game::layouts::DaEnKiller::at(this as usize).set_roll_offset(value as u16);
        if (value as i32) < limit {
            return;
        }
        crate::game::layouts::DaEnKiller::at(this as usize).set_roll_offset(limit as u16);
    }
}

/// Applies the roll offset `+0xA12` to the roll angle `+0x104`.
///
/// The direction flag `+0xA16` selects subtraction (`1`) or addition (`0`).
/// Once the offset reaches zero the direction flag flips, so the roll
/// oscillates between the two extremes.
///
/// # Original
/// - Ghidra: `FUN_80aa8aa0` at `0x80AA8AA0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8aa0_FUN_80aa8aa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0xA16` and `+0xA12`, writes `+0x104`.
///
/// # Side effects
/// Writes `+0x104` and, when the offset is used up, `+0xA16`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the two branches and the flag flip are literal.
pub unsafe fn bullet_bill_apply_roll_offset_or_flip_when_zero_80aa8aa0(this: usize) {
    let offset = crate::game::layouts::DaEnKiller::at(this as usize).roll_offset() as i16;
    if crate::game::layouts::DaEnKiller::at(this as usize).roll_direction() != 0 {
        let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_sub(offset);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);
        if offset != 0 {
            return;
        }
        crate::game::layouts::DaEnKiller::at(this as usize).set_roll_direction(0);
    } else {
        let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(offset);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);
        if offset != 0 {
            return;
        }
        crate::game::layouts::DaEnKiller::at(this as usize).set_roll_direction(1);
    }
}

/// Steps the spin state `+0x9D4`.
///
/// Modes `2` and `3` rotate by `0x800` per frame towards `0x10000` or
/// `0x20000`; mode `1` rotates towards `0xFFFF`. The rotation direction is
/// `+0xA17`. On completion the roll angle is restored from `+0xA14`, the
/// accumulator `+0x9FC` and the mode are cleared, and `+0x9D8` is cleared
/// only when the saved-state word `+0x9CC` is zero.
///
/// # Original
/// - Ghidra: `FUN_80aa8b00` at `0x80AA8B00` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8b00_FUN_80aa8b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor with the spin state.
///
/// # Returns
/// `1` when a spin is in progress or just finished, `0` for any other mode.
///
/// # Side effects
/// Writes `+0x104`, `+0x9FC`, `+0x9D4` and may write `+0x9D8`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the mode tests, the two limits and every store are literal.
pub unsafe fn bullet_bill_step_spin_mode_80aa8b00(this: usize) -> u32 {
    let mode = crate::game::layouts::DaEnKiller::at(this as usize).spin_mode();
    if mode.wrapping_sub(2) < 2 {
        let limit = if mode == 3 { 0x2_0000 } else { 0x1_0000 };
        crate::game::layouts::DaEnKiller::at(this as usize).set_spin_accumulator(crate::game::layouts::DaEnKiller::at(this as usize).spin_accumulator() + 0x800);
        let step = if crate::game::layouts::DaEnKiller::at(this as usize).spin_direction() == 0 {
            0x800i16
        } else {
            -0x800i16
        };
        let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(step);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);
        if crate::game::layouts::DaEnKiller::at(this as usize).spin_accumulator() >= limit {
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((crate::game::layouts::DaEnKiller::at(this as usize).spin_saved_angle()) as i16);
            crate::game::layouts::DaEnKiller::at(this as usize).set_spin_accumulator(0);
            crate::game::layouts::DaEnKiller::at(this as usize).set_spin_mode(0);
            if crate::game::layouts::DaEnKiller::at(this as usize).spin_request() == 0 {
                crate::game::layouts::DaEnKiller::at(this as usize).set_unk_9d8(0);
            }
        }
        return 1;
    }
    if mode == 1 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_spin_accumulator(crate::game::layouts::DaEnKiller::at(this as usize).spin_accumulator() + 0x800);
        let step = if crate::game::layouts::DaEnKiller::at(this as usize).spin_direction() == 0 {
            0x800i16
        } else {
            -0x800i16
        };
        let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_add(step);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);
        if crate::game::layouts::DaEnKiller::at(this as usize).spin_accumulator() > 0xFFFF {
            crate::game::layouts::DaEnKiller::at(this as usize).set_spin_accumulator(0);
            if crate::game::layouts::DaEnKiller::at(this as usize).spin_request() == 0 {
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((crate::game::layouts::DaEnKiller::at(this as usize).spin_saved_angle()) as i16);
                crate::game::layouts::DaEnKiller::at(this as usize).set_spin_mode(0);
                crate::game::layouts::DaEnKiller::at(this as usize).set_unk_9d8(0);
            }
        }
        return 1;
    }
    0
}

/// Arms spin mode `3` from the current roll angle.
///
/// # Original
/// - Ghidra: `FUN_80aa8c10` at `0x80AA8C10` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8c10_FUN_80aa8c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x104`, writes `+0x9D4`, `+0x9FC`,
///   `+0xA14` and `+0xA17`.
///
/// # Side effects
/// Writes the five spin fields.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - five literal stores.
pub unsafe fn bullet_bill_arm_spin_mode_3_80aa8c10(this: usize) {
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_mode(3);
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_accumulator(0);
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_saved_angle(crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16);
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_direction(0);
}

/// Arms an arbitrary spin mode from the current roll angle.
///
/// The request is ignored while `+0x9D4` is already non-zero. Otherwise the
/// mode is stored, the accumulator cleared, the roll angle saved to `+0xA14`
/// and the current direction `+0xA16` copied to `+0xA17`.
///
/// # Original
/// - Ghidra: `FUN_80aa8c30` at `0x80AA8C30` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8c30_FUN_80aa8c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose spin is armed.
/// * `mode` - the mode word written to `+0x9D4`.
///
/// # Side effects
/// Writes `+0x9D4`, `+0x9FC`, `+0xA14` and `+0xA17`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the guard and four stores are literal.
pub unsafe fn bullet_bill_arm_spin_mode_80aa8c30(this: usize, mode: u32) {
    if crate::game::layouts::DaEnKiller::at(this as usize).spin_mode() != 0 {
        return;
    }
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_mode(mode);
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_accumulator(0);
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_saved_angle(crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16);
    crate::game::layouts::DaEnKiller::at(this as usize).set_spin_direction(crate::game::layouts::DaEnKiller::at(this as usize).roll_direction());
}

/// Frame step that runs the spin and the low-height descent.
///
/// [`bullet_bill_step_spin_mode_80aa8b00`] advances an active spin; when nothing is spinning, the
/// armed flag `+0x9D4` is clear and the `+0xA08` timer is spent, the roll
/// pair [`bullet_bill_step_roll_offset_between_zero_and_limit_80aa8a20`]/[`bullet_bill_apply_roll_offset_or_flip_when_zero_80aa8aa0`] runs. The `+0xA00` countdown is then
/// decremented and, on its last frame, the height `+0xB4` becomes
/// `2564.0 - 16.0 * +0x9F0`.
///
/// # Original
/// - Ghidra: `FUN_80aa8c60` at `0x80AA8C60` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8c60_FUN_80aa8c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x9D4`, `+0xA08`, `+0xA16` and `+0x9F0`.
///
/// # Side effects
/// Runs the spin/roll steps and may write `+0xB4`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the guard chain, the countdown and the height formula are literal.
pub unsafe fn bullet_bill_step_spin_and_pos_z_countdown_80aa8c60(this: usize) {
    if bullet_bill_step_spin_mode_80aa8b00(this) == 0
        && crate::game::layouts::DaEnKiller::at(this as usize).spin_mode() == 0
        && (crate::game::layouts::DaEnKiller::at(this as usize).descent_countdown() as i16) == 0
    {
        bullet_bill_step_roll_offset_between_zero_and_limit_80aa8a20(this, crate::game::layouts::DaEnKiller::at(this as usize).roll_direction() as u32, 0x100, 0x10);
        bullet_bill_apply_roll_offset_or_flip_when_zero_80aa8aa0(this);
    }

    let countdown = crate::game::layouts::DaEnKiller::at(this as usize).height_countdown() as i16;
    if countdown != 0 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_height_countdown((countdown - 1) as u16);
    }
    // observed: `lhz r0,0xA00` again after the store, `cmplwi r0,1`.
    if crate::game::layouts::DaEnKiller::at(this as usize).height_countdown() == 1 {
        let level = w90_u32_to_f32(crate::game::layouts::DaEnKiller::at(this as usize).loop_count());
        let height = read_f32(crate::platform::rel(0x80B2_F820)) - read_f32(crate::platform::rel(LEVEL_HEIGHT_STEP)) * level; // 2564 - 16*level
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(height);
    }
}

/// Frame step of the normal (non-`killer`) variant.
///
/// While `+0x9EC` is zero the roll offset ramps through [`bullet_bill_grow_scale_z_clamped_to_scale_y_80aa89f0`],
/// then on the last `+0xA08` frame the height `+0xB4` becomes
/// `1564.0 - 16.0 * +0x9F0`. The roll angle `+0x104` then turns by `0x200`
/// per frame in the direction of `+0x348`.
///
/// # Original
/// - Ghidra: `FUN_80aa8d30` at `0x80AA8D30` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8d30_FUN_80aa8d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x9EC`, `+0xA08`, `+0x9F0` and `+0x348`.
///
/// # Side effects
/// Writes the roll fields and `+0xB4`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the three guards, the height formula and the turn are literal.
pub unsafe fn bullet_bill_step_scale_z_pos_z_and_roll_80aa8d30(this: usize) {
    if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 0 {
        if crate::game::layouts::DaEnKiller::at(this as usize).descent_countdown() < 0x32 {
            bullet_bill_grow_scale_z_clamped_to_scale_y_80aa89f0(this);
        }
        if (crate::game::layouts::DaEnKiller::at(this as usize).descent_countdown() as i16) == 0 {
            let level = w90_u32_to_f32(crate::game::layouts::DaEnKiller::at(this as usize).loop_count());
            let height = read_f32(crate::platform::rel(0x80B2_F824)) - read_f32(crate::platform::rel(LEVEL_HEIGHT_STEP)) * level;
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(height); // 1564 - 16*level
        }
    }

    let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().z();
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle.wrapping_add(0x200) as u16) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle.wrapping_sub(0x200) as u16) as i16);
    }
}

/// Raises the death smoke and the search effect at the model matrix.
///
/// The model handle is resolved through `0x80168400` and `0x8023B2A0`, its
/// `+0xC` node supplies the matrix index for `0x80168180`, and the resulting
/// translation feeds both effects. In the `killer_mag` variant the
/// `Wm_en_magkillersmoke` effect is raised at the matrix; with `+0x9EC` set,
/// `Wm_en_searchkiller` follows with the angle `+0x100 - 0x4000`. In the
/// `killer` variant the translation is scaled by `0.1`, or by `0.06` once the
/// shared counter at `0x80429F10 + 0x148` reaches `8`, and only the search
/// effect is raised.
///
/// # Original
/// - Ghidra: `FUN_80aa8df0` at `0x80AA8DF0` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8df0_FUN_80aa8df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x9EC`, `+0x9F4`, `+0x100` and the model
///   holders `+0x544`/`+0x618`/`+0x740`.
///
/// # Side effects
/// Two matrix reads and up to two effect emissions.
///
/// # Safety
/// The holders and their vtables must be live.
///
/// # Confidence
/// medium - every call and vector component is literal; the `0x80094420`
/// scale is inferred from its position between the two effect branches.
pub unsafe fn bullet_bill_emit_smoke_and_search_effects_80aa8df0(this: usize) {
    let killer = DaEnKiller::at(this);
    let handle = call1(BMDL_GET_RES_MDL, killer.model_record_addr());
    let mut handle_word = crate::platform::GuestLocal::new( handle);
    let node = call2(
        RES_MDL_GET_RES_NODE_8023B2A0,
        ((handle_word.as_mut_ptr() as *mut u32)) as u32,
        0,
    ) as usize;
    let model_node = KillerModelNode::at(node as usize);
    let slot = if node == 0 {
        0
    } else {
        model_node.matrix_index()
    };

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        killer.model_record_addr(),
        slot,
        matrix.as_mut_ptr() as u32,
    );
    let mut point = crate::platform::GuestLocal::new( [matrix[3], matrix[7], matrix[11]]);

    if crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 0 {
        let holder = killer.smoke_effect_addr() as usize;
        let vtable = platform::read_u32(holder) as usize;
        call4(
            platform::read_u32(vtable + 0xA4) as usize,
            holder as u32,
            crate::platform::rel(STR_MAGKILLERSMOKE) as u32,
            0,
            matrix.as_mut_ptr() as u32,
        );
        if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
            let mut angles = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_sub(0x4000) as u16,
                (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
                0u16,
            ]);
            let holder = killer.search_effect_addr() as usize;
            let vtable = platform::read_u32(holder) as usize;
            call6(
                platform::read_u32(vtable + 0xA0) as usize,
                holder as u32,
                crate::platform::rel(STR_SEARCHKILLER) as u32,
                0,
                point.as_mut_ptr() as u32,
                angles.as_mut_ptr() as u32,
                0,
            );
        }
    } else {
        let mut scale = read_f32(crate::platform::rel(0x80B2_F6F0)); // 0.1
        // `lwz r3,0x80429F10` then `lhz r0,0x148(r3)`: a field of the object.
        if platform::read_u16(platform::read_u32(W90_PLAYER_COUNTERS) as usize + 0x148) >= 8 {
            scale = read_f32(crate::platform::rel(0x80B2_F838)); // 0.06
        }
        w90_call1_f64(W90_FN_80094420, scale as f64, point.as_mut_ptr() as u32);
        if crate::game::layouts::DaEnKiller::at(this as usize).sub_state() == 1 {
            let mut angles = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_sub(0x4000) as u16,
                (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
                0u16,
            ]);
            let holder = killer.search_effect_addr() as usize;
            let vtable = platform::read_u32(holder) as usize;
            call6(
                platform::read_u32(vtable + 0xA0) as usize,
                holder as u32,
                crate::platform::rel(STR_SEARCHKILLER) as u32,
                0,
                point.as_mut_ptr() as u32,
                angles.as_mut_ptr() as u32,
                0,
            );
        }
    }
}

/// Probes both sides of the actor and raises the matching wall-foot splash.
///
/// The two probes sit at `x +- radius`, where the radius is `21.0` for the
/// `killer_mag` variant and `8.0` for the `killer` variant; both use the
/// actor's y and layer `+0x38F`. The `mask` of successful sides is compared
/// with the previous frame's `+0xA18` and, when it changed to exactly one
/// side, one of the four `Wm_en_wfsplash_*` effects is raised at that side's
/// point and sound `0x285` is requested.
///
/// # Original
/// - Ghidra: `FUN_80aa8fe0` at `0x80AA8FE0` (620 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8fe0_FUN_80aa8fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x9F4`, `+0xAC`, `+0xB0`, `+0x348`,
///   `+0x38F`, `+0x45D` and `+0xA18`.
///
/// # Returns
/// `1` when the actor was standing on the side opposite to its facing
/// direction, `0` otherwise.
///
/// # Side effects
/// Writes `+0x45D` and `+0xA18`, raises one splash effect and one sound.
///
/// # Safety
/// The ground probe and the effect spawner must be callable.
///
/// # Confidence
/// medium - the probes, the mask and the four effect names are literal; the
/// GQR/paired-single prologue of the export writes two locals that are never
/// read and is omitted, and the returned side flag is inferred from the two
/// `+0x348` tests.
pub unsafe fn bullet_bill_probe_water_sides_and_splash_80aa8fe0(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    // observed: the prologue's GQR0/paired-single block fills two stack
    // locals that the body never reads; it carries no observable work.
    let small = crate::game::layouts::DaEnKiller::at(this as usize).killer_variant() == 0;
    let radius = if small {
        read_f32(crate::platform::rel(0x80B2_F83C)) // 21.0
    } else {
        read_f32(crate::platform::rel(0x80B2_F840)) // 8.0
    };
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let layer = crate::game::layouts::DActor::at(this as usize).layer() as u32;

    let left_x = x - radius;
    let right_x = x + radius;
    // 0x80AA9048..0x80AA9074: both probe points are frame slots (`sp+0x18`
    // left, `sp+0x10` right) cleared to the module's 0.0 before the probes.
    let zero = read_f32(crate::platform::rel(W107_F32_ZERO));
    let cleared = crate::platform::GuestLocal::at_frame(0x10, [zero; 4]);
    let _ = cleared.as_ptr();
    let mut left_y = zero;
    let mut right_y = zero;
    let mut mask = 0u8;
    let mut side_flag = 0u32;
    crate::game::layouts::DEn::at(this as usize).set_in_water(false);

    // 0x80AA9094: `clrlwi.` + `bne` skips on an odd facing, so the left
    // probe flags facing-right (even) and the right probe flags facing-left
    // (0x80AA90E8 `beq`). `+0xB0` and `+0x38F` are reloaded after each call.
    if call4_f64x2(D_BC_CHECK_WATER, left_x as f64, y as f64, layer, 0) != 0 {
        left_y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        let left = crate::platform::GuestLocal::at_frame(0x18, [left_x, left_y]);
        let _ = left.as_ptr();
        mask |= 1;
        crate::game::layouts::DEn::at(this as usize).set_in_water(true);
        if (crate::game::layouts::DActor::at(this as usize).facing() & 1) == 0 {
            side_flag = 1;
        }
    }
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let layer = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    if call4_f64x2(D_BC_CHECK_WATER, right_x as f64, y as f64, layer, 0) != 0 {
        right_y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        let right = crate::platform::GuestLocal::at_frame(0x10, [right_x, right_y]);
        let _ = right.as_ptr();
        mask |= 2;
        crate::game::layouts::DEn::at(this as usize).set_in_water(true);
        if (crate::game::layouts::DActor::at(this as usize).facing() & 1) != 0 {
            side_flag = 1;
        }
    }

    if mask != 0 && mask != 3 {
        // 0x80AA9104: the effect z (5500.0) is stored at `sp+0x28` before the
        // previous-mask test.
        let depth = crate::platform::GuestLocal::at_frame(0x28, read_f32(crate::platform::rel(0x80B2_F788)));
        let _ = depth.as_ptr();
    }
    if mask != 0 && mask != 3 && mask != crate::game::layouts::DaEnKiller::at(this as usize).side_mask_previous() {
        let facing = crate::game::layouts::DActor::at(this as usize).facing();
        let (name, point) = if facing == 0 {
            if mask == 2 {
                (crate::platform::rel(STR_SPLASH_IN_L), [right_x, right_y])
            } else {
                (crate::platform::rel(STR_SPLASH_OUT_L), [left_x, left_y])
            }
        } else if mask == 1 {
            (crate::platform::rel(STR_SPLASH_IN_R), [left_x, left_y])
        } else {
            (crate::platform::rel(STR_SPLASH_OUT_R), [right_x, right_y])
        };

        // The effect point is the `sp+0x20` pair; its z is the `sp+0x28` word.
        let mut effect_point = crate::platform::GuestLocal::at_frame(0x20, point);
        call5(
            M_EF_CREATE_EFFECT,
            name as u32,
            0,
            effect_point.as_mut_ptr() as u32,
            0,
            0,
        );
        let mut sound_point = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            sound_point.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(W90_SOUND_MANAGER),
            0x285,
            sound_point.as_mut_ptr() as u32,
            0,
        );
    }

    crate::game::layouts::DaEnKiller::at(this as usize).set_side_mask_previous(mask);
    side_flag
}

/// Probes the ground under the actor and snaps it down on a hit.
///
/// # Original
/// - Ghidra: `FUN_80aa9250` at `0x80AA9250` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9250_FUN_80aa9250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; the probe uses `+0xAC`, `+0xB0` and `+0x38F`.
///
/// # Returns
/// `1` when the probe hit, `0` otherwise.
///
/// # Side effects
/// On a hit, `0x80097770` snaps the actor to the ground point.
///
/// # Safety
/// The ground probe must be callable.
///
/// # Confidence
/// high - the probe arguments and the single guarded call are literal.
pub unsafe fn bullet_bill_clamp_speed_if_in_water_80aa9250(this: usize) -> u32 {
    let hit = call4_f64x2(
        D_BC_CHECK_WATER,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        0,
    );
    if hit == 1 {
        call1(W90_FN_80097770, this as u32);
        1
    } else {
        0
    }
}

/// Selects the lateral speed from the forward speed and the contact flag.
///
/// With `+0x45D` set the lateral speed `+0xE8` becomes `0.4 * +0xF4`;
/// otherwise `+0xE8` is copied from `+0xF4` unchanged.
///
/// # Original
/// - Ghidra: `FUN_80aa92b0` at `0x80AA92B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa92b0_FUN_80aa92b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x45D` and `+0xF4`, writes `+0xE8`.
///
/// # Side effects
/// Writes `+0xE8`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - both branches are literal, including the `0.4` factor.
pub unsafe fn bullet_bill_set_speed_x_from_target_scaled_in_water_80aa92b0(this: usize) {
    let en = DEn::at(this);
    if en.in_water() {
        let value = read_f32(crate::platform::rel(0x80B2_F844)) * crate::game::layouts::DBaseActor::at(this as usize).speed_target().x(); // 0.4 * forward
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(value);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).speed_target().x().to_bits()));
    }
}

/// Advances a pending angle turn armed through `+0x9BC`.
///
/// When `+0x9BC` is set, `0x80097B30` is asked to turn the actor towards the
/// side angle pair `0x80B2F5C0` by the step pair `0x80B2F5C4`; a non-zero
/// result clears the arm word. The function then reports whether the turn has
/// finished.
///
/// # Original
/// - Ghidra: `FUN_80aa92e0` at `0x80AA92E0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa92e0_FUN_80aa92e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads and writes `+0x9BC`.
///
/// # Returns
/// `1` when no turn is pending (or it just finished), `0` while it runs.
///
/// # Side effects
/// May clear `+0x9BC` and writes the actor angle through `0x80097B30`.
///
/// # Safety
/// The turn helper must be callable.
///
/// # Confidence
/// medium - the two calls and the arm word are literal; the exact angle
/// semantics of `0x80097B30` are inferred from the two table arguments.
pub unsafe fn bullet_bill_advance_pending_turn_80aa92e0(this: usize) -> u32 {
    if crate::game::layouts::DaEnKiller::at(this as usize).turn_pending() != 0 {
        let done = call3(
            W90_FN_80097B30,
            this as u32,
            crate::platform::rel(W90_SIDE_ANGLES) as u32,
            crate::platform::rel(W90_SIDE_STEPS) as u32,
        );
        if done != 0 {
            crate::game::layouts::DaEnKiller::at(this as usize).set_turn_pending(0);
        }
        if crate::game::layouts::DaEnKiller::at(this as usize).turn_pending() == 0 {
            return 1;
        }
    }
    0
}

/// Computes the aim angle to a two-float target and stores it.
///
/// The solver `0x801611C0` is called with `(x, y)` or `(x, -y)` depending on
/// the side byte `+0x348`, then the result is biased by `-0x4000` or
/// `+0x4000`. `0x8015F4F0` blends that angle with the current `+0x100` and
/// the returned angle is stored back to `+0x100`.
///
/// # Original
/// - Ghidra: `FUN_80aa9350` at `0x80AA9350` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9350_FUN_80aa9350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; reads `+0x348` and `+0x100`.
/// * `target` - pointer to the two floats the aim is computed from.
/// * `context` - forwarded word, role unknown.
///
/// # Returns
/// The computed angle as a signed 32-bit value (the export returns the
/// `short` promoted through `int`).
///
/// # Side effects
/// Writes `+0x100`.
///
/// # Safety
/// `target` must point to two readable floats.
///
/// # Confidence
/// medium - the two solver calls, the `+-0x4000` bias and the angle store are
/// literal; the role of `context` is not printed.
pub unsafe fn bullet_bill_aim_angle_toward_target_80aa9350(this: usize, target: usize, context: u32) -> i32 {
    let angle = if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        (w90_call2_f64x2(
            C_M_ATAN2S,
            read_f32(target) as f64,
            read_f32(target + 4) as f64,
        ) as i16)
            .wrapping_sub(0x4000)
    } else {
        (w90_call2_f64x2(
            C_M_ATAN2S,
            read_f32(target) as f64,
            -read_f32(target + 4) as f64,
        ) as i16)
            .wrapping_add(0x4000)
    };

    let mut angles = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16), 0, 0, 0, 0, 0]);
    call3(
        S_LIB_CHASE_ANGLE,
        angles.as_mut_ptr() as u32,
        angle as i32 as u32,
        context,
    );
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angles[0]) as i16);
    angle as i32
}

/// Shared tail of the four `daEnKiller_c` move-state handlers.
///
/// Probes both sides of the actor through [`bullet_bill_probe_water_sides_and_splash_80aa8fe0`]. When that probe
/// reports that the actor is *not* standing on the side opposite to its facing
/// direction, and the countdown `+0xA06` has run out, the death smoke and the
/// search effect of [`bullet_bill_emit_smoke_and_search_effects_80aa8df0`] are raised.
///
/// # Original
/// - Ghidra: `FUN_80aa95e0` at `0x80AA95E0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa95e0_FUN_80aa95e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// The probe writes `+0x45D` and `+0xA18`; the smoke helper raises up to two
/// effects and one sound.
///
/// # Safety
/// The probe helpers, the model holders and the effect system must be valid.
///
/// # Confidence
/// high - the guard and the two calls are literal.
pub unsafe fn bullet_bill_probe_sides_and_spawn_smoke_80aa95e0(this: usize) {
    let stood_opposite = platform::in_frame(crate::platform::rel(0x80AA_8FE0u32), || bullet_bill_probe_water_sides_and_splash_80aa8fe0(this));
    if (crate::game::layouts::DaEnKiller::at(this as usize).smoke_countdown() as i16) == 0 && stood_opposite == 0 {
        platform::in_frame(crate::platform::rel(0x80AA_8DF0u32), || bullet_bill_emit_smoke_and_search_effects_80aa8df0(this));
    }
}

/// Picks the side towards the nearest player and seeds the search lane.
///
/// With no player in range, the side byte `+0x348` is refreshed from the
/// position alone and `0` is returned. Otherwise the side becomes `1` when the
/// player is at least `40.0` to the left of the actor, the lane scan
/// `0x800A79A0` supplies a player index and a ground/lane coordinate, and the
/// target triple is seeded: `+0x9A0` is the actor x moved by `+-40.0`,
/// `+0x9A4` the scanned coordinate plus `8.0`, and `+0x9A8` the unchanged
/// `+0xB4`. `+0x9C8` receives the index.
///
/// This is the predicate section 71 already called by address as
/// `W90_FN_80AA9630`.
///
/// # Original
/// - Ghidra: `FUN_80aa9630` at `0x80AA9630` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9630_FUN_80aa9630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Returns
/// `1` when a lane was found, `0` otherwise.
///
/// # Side effects
/// Writes `+0x348`, `+0x9A0`, `+0x9A4`, `+0x9A8` and `+0x9C8`.
///
/// # Safety
/// The player search, the lane scan and the object at `0x80429F10` must be
/// valid.
///
/// # Confidence
/// medium - the two branches, both tables and every store are literal, but the
/// exact role of `0x800A79A0` (and therefore of the coordinate it writes) is
/// not established in this run; the pair `+0x9A0`/`+0x9A4` is described by its
/// use in [`da_en_killer_execute_state_search_mag_move`], which subtracts it from `+0xAC`/`+0xB0`.
pub unsafe fn bullet_bill_pick_side_and_seed_search_lane_80aa9630(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    // Both locals are the original's frame slots: `sp+0x10` and `sp+0x8`.
    let mut probe = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
    let player = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, probe.as_mut_ptr() as u32) as usize;
    let player_body = DBaseActor::at(player as usize);
    if player == 0 {
        let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8;
        crate::game::layouts::DActor::at(this as usize).set_facing(side);
        return 0;
    }

    // 0x80AA9688: `fcmpo` + `bge` picks side 1 unless `x - 40 < player x`.
    let side = if !(crate::game::layouts::DBaseActor::at(this as usize).pos().x() - read_f32(crate::platform::rel(W107_SEARCH_DISTANCE))
        < player_body.pos().x())
    {
        1u8
    } else {
        0u8
    };
    crate::game::layouts::DActor::at(this as usize).set_facing(side);

    let mut lane = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0f32; 1]);
    let index = w107_lane_scan(lfs_f64(player_body.pos().y()), side, lane.as_mut_ptr() as u32);
    if index == -1 {
        return 0;
    }

    crate::game::layouts::DaEnKiller::at(this as usize).set_target_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + read_f32(crate::platform::rel(W107_SEARCH_X) + side as usize * 4));
    crate::game::layouts::DaEnKiller::at(this as usize).set_target_y(read_f32(crate::platform::rel(W107_SEARCH_HEIGHT)) + lane[0]);
    crate::game::layouts::DaEnKiller::at(this as usize).set_target_z(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits()));
    crate::game::layouts::DaEnKiller::at(this as usize).set_lane_index(index as u32);
    1
}

/// Empty per-state hook of the `daEnKiller_c` move records.
///
/// The body is a bare `return`. All four move-state handlers call it in their
/// shared tail, so a later pass can fill the slot in one place.
///
/// # Original
/// - Ghidra: `FUN_80aa9720` at `0x80AA9720` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9720_FUN_80aa9720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor; unused by the original.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the export body is empty.
pub unsafe fn noop_80aa9720(_this: usize) {}

/// Node-list contact dispatcher with the `Wm_mr_hardhit` effect.
///
/// # Original
/// - Ghidra: `FUN_80aa8470` at `0x80AA8470` (592 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa8470_FUN_80aa8470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner actor; `+0x878` is the head of the contact node list,
///   whose `+4` is the collided object and `+0xC` the next node.
///
/// # Side effects
/// Dispatches each node by the object's `+0x38C` class byte, spawns
/// `Wm_mr_hardhit` for a class-1 node with damage, and reports the `0x160`
/// effect record.
///
/// # Safety
/// The node list and every object's `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the list walk, the class tests and the call sites are literal; the
/// `f30` term at `0x8042A310` and the `0x80429D5C` pointer live in `main.dol`
/// and are cited by address only.
pub unsafe fn bullet_bill_dispatch_contact_nodes_80aa8470(this: usize) {
    let body = DBaseActor::at(this);
    let scale = read_f32(crate::platform::rel(DATA_80B2F6F4)) + read_f32(DATA_EXT_8042A310);
    let factor = read_f32(crate::platform::rel(DATA_80B2F6F8));

    let mut node = crate::game::layouts::DaEnKiller::at(this as usize).contact_head() as usize;
    while node != 0 {
        let obj = KillerContact::at(node as usize).object() as usize;
        let hit_obj = DActor::at(obj as usize);
        let obj_fbase = FBase::at(obj as usize);
        let class = hit_obj.kind();

        if class == 1 || class == 2 {
            if call2(DA_PL_BASE_IS_STATUS, obj as u32, 0x1C) != 0 {
                if hit_obj.kind() == 1
                    && call1(DA_PL_BASE_IS_MAME_ACTION, obj as u32) != 0
                {
                    call5(
                        D_EF_CREATE_EFFECT_CHANGE,
                        crate::platform::rel(STR_WM_MR_HARDHIT),
                        0,
                        body.pos().addr,
                        0,
                        0,
                    );
                    call2(W129_FN_80096710, this as u32, obj as u32);
                    call2(D_EN_FUMI_SCORE_SET, this as u32, obj as u32);
                    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
                    call2(D_BASE_ACTOR_GET_CENTER_POS, record.as_mut_ptr() as u32, this as u32);
                    let mut local = crate::platform::GuestLocal::new( [0u32; 2]);
                    call2(
                        D_AUDIO_CVT_SND_OBJCT_POS,
                        local.as_mut_ptr() as u32,
                        record.as_ptr() as u32,
                    );
                    call4(
                        SND_OBJCT_CMN_EMY_START_SOUND,
                        platform::read_u32(PTR_80429D5C),
                        0x160,
                        local.as_ptr() as u32,
                        0,
                    );
                    call2(crate::platform::rel(W129_FN_80AA7C50), this as u32, obj as u32);
                } else {
                    call2(crate::platform::rel(W129_FN_80AA82F0), this as u32, obj as u32);
                }
                return;
            }

            if call2(DA_PL_BASE_IS_STATUS, obj as u32, 0x1F) != 0 {
                call2(crate::platform::rel(W129_FN_80AA8170), this as u32, obj as u32);
            } else if hit_obj.kind() == 1
                && call1(DA_PL_BASE_IS_MAME_ACTION, obj as u32) != 0
            {
                // 0x80AA85D8: the hard-hit vtable call with the scaled `f1`.
                let _ = call6_f64x2(
                    vmethod(obj, VPTR, 0x3FC),
                    (scale * factor) as f64,
                    read_f32(crate::platform::rel(ZERO)) as f64,
                    obj as u32,
                    1,
                    0,
                    0,
                );
            } else {
                call2(W129_FN_80096710, this as u32, obj as u32);
                call2(W129_FN_80096910, this as u32, obj as u32);
                call2(D_EN_FUMI_SCORE_SET, this as u32, obj as u32);
                call2(crate::platform::rel(W129_FN_80AA7C50), this as u32, obj as u32);
                return;
            }
        } else if class == 3 {
            if obj_fbase.profile_name() != 0x3C {
                call2(crate::platform::rel(W129_FN_80AA7C50), this as u32, obj as u32);
                return;
            }
        } else if class == 0 {
            let _ = call1(vmethod(this, VPTR, 0x224), this as u32);
        }

        node = KillerContact::at(node as usize).next() as usize;
    }
}

/// Side-flip steering with the `+0x348` facing latch.
///
/// While `+0x9C0` counts down the actor steers through the `+0x9A0` vector.
/// When it reaches zero the octant returned by `0x80096240` is compared with the
/// `+0x348` side byte: equal means "facing the target", so `0x80AA9350`
/// re-aims the direction and the velocity pair `+0xE8`/`+0xEC` is rebuilt as
/// `(Ã‚±cos, -sin)`; different means the side byte is rewritten and the
/// "facing changed" marker `+0x9BC` is set.
///
/// # Original
/// - Ghidra: `FUN_80aa93f0` at `0x80AA93F0` (496 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa93f0_FUN_80aa93f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side byte, `+0xAC` the position,
///   `+0x9C0` the retarget countdown, `+0x9A0` the last direction, `+0xE8`/
///   `+0xEC`/`+0xF0` the velocity and `+0xD0`/`+0xD4`/`+0xD8` the position bias.
///
/// # Returns
/// `1` when the facing changed this frame (the side byte was rewritten), else
/// `0`.
///
/// # Side effects
/// Updates the position bias-relative delta vector, the velocity pair and the
/// `+0x9A0` shadow copy; re-arms `+0x9C0` to `0x28` (40 frames) inside the
/// unit-radius neighbourhood.
///
/// # Safety
/// The actor must be live; `+0x394`-style vtables are not touched, but the two
/// in-module callees ([`bullet_bill_aim_angle_toward_target_80aa9350`]) must be valid.
///
/// # Confidence
/// high - the words and the export agree. Note that the specification's prose
/// (`docs/SPEC_WAVE140_ENEMIES.md` rank 4) names a `+0xA4E` write and a first
/// `sin`/`cos` pair that the shipped body does **not** contain; this port
/// follows the words, which write no `+0xA4E` and negate the `sin` term of
/// `+0xEC`.
pub unsafe fn bullet_bill_steer_toward_target_and_flip_side_80aa93f0(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    // observed: `0x80064740(this, r1+0x10)`; only the return value is used.
    let mut probe = crate::platform::GuestLocal::new( [0.0f32; 8]);
    let target = call2(
        D_ACTOR_SEARCH_NEAR_PLAYER,
        this as u32,
        probe.as_mut_ptr() as u32,
    );
    if target == 0 {
        let _ = call1(D_BASE_ACTOR_POS_MOVE, this as u32);
        return 0;
    }
    let target = target as usize;

    // observed: the delta is taken against the *biased* target
    // `(target + this->bias) - this->pos`; the third component is a literal 0.0
    // (`0x80B2F6A0`).
    let delta = crate::platform::GuestLocal::new( [
        (DBaseActor::at(target as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x()) - crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        (DBaseActor::at(target as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y()) - crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        0.0f32,
    ]);

    let facing = {
        let f = crate::platform::guest_fn!(D_EN_GET_PL_L_RFLAG, fn(u32, u32) -> u32);
        (f(this as u32, body.pos().addr) & 0xFF) as u8
    };
    let dist_sq = w141_len_sq(delta.as_ptr());

    if crate::game::layouts::DaEnKiller::at(this as usize).retarget_countdown() != 0 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_retarget_countdown(crate::game::layouts::DaEnKiller::at(this as usize).retarget_countdown() - 1);
    }

    let mut result = 0u32;
    if crate::game::layouts::DaEnKiller::at(this as usize).retarget_countdown() == 0 {
        if crate::game::layouts::DActor::at(this as usize).facing() == facing {
            let angle = platform::in_frame(crate::platform::rel(0x80AA_9350u32), || bullet_bill_aim_angle_toward_target_80aa9350(this, delta.as_ptr() as usize, 0xE0)) as i16;
            // observed: `0x80B2F848` is the per-actor 1/256 angle scale.
            let cos = w141_cos16(angle as u16 as f32 * (1.0 / 256.0));
            let sin = w141_sin16(angle as u16 as f32 * (1.0 / 256.0));
            let vx = if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
                -cos
            } else {
                cos
            };
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(vx);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-sin);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(0.0);
            crate::game::layouts::DaEnKiller::at(this as usize).set_target_x(vx);
            crate::game::layouts::DaEnKiller::at(this as usize).set_target_y(-sin);
            crate::game::layouts::DaEnKiller::at(this as usize).set_target_z(0.0);
        } else {
            crate::game::layouts::DActor::at(this as usize).set_facing(facing);
            crate::game::layouts::DaEnKiller::at(this as usize).set_turn_pending(1);
            result = 1;
        }
    } else {
        let _ = platform::in_frame(crate::platform::rel(0x80AA_9350u32), || bullet_bill_aim_angle_toward_target_80aa9350(this, this + DaEnKiller::OFFSET_TARGET_X, 0xE0));
    }

    let _ = call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    // observed: `fcmpo` against `0x80B2F6A4` (`1.0`).
    if dist_sq < 1.0 && crate::game::layouts::DaEnKiller::at(this as usize).retarget_countdown() == 0 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_retarget_countdown(0x28);
    }
    result
}
