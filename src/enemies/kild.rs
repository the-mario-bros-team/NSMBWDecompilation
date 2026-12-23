//! `daEnKild_c`, the Bullet Bill cannon (24 functions).
//!
//! States: `Wait` fires on a delay ([`da_en_kild_execute_state_wait`]); `Slide` is the cannon whose barrel moves down
//! and up ([`da_en_kild_initialize_state_slide`], [`da_en_kild_execute_state_slide`]); `Fall` breaks it into sections that tumble away
//! ([`da_en_kild_initialize_state_fall`], [`da_en_kild_execute_state_fall`]). Start at [`kild_create_models_by_size_type_80aabef0`] (models), then [`kild_try_fire_shot_80aad010`]
//! (firing).
//!
//! `size_type` 1 is built from `segment_count` sections, 2 has one, anything else is the
//! `killer_mag_houdai` model. Fields: `layouts/enemies-hz/daEnKild_c.json`.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{GlobalScene80429e00C241};
use super::common_ag::*;
use crate::game::layouts::{Ang3, DActor, DBaseActor, DEn, DaEnKild, FBase, Vec3};
use crate::platform::rel;

// Constants the code reads from the module's data (values in the comments), and the addresses of
// its strings.
const ZERO: usize = W125_F32_80B2F8B4; // 0.0
const ZERO_SEED: usize = W125_F32_80B2F894; // 0.0 in the file image
const F32_32: usize = W125_F32_80B2F89C; // 32.0
const F16: usize = W125_F32_80B2F8A4; // 16.0
const HALF: usize = W125_F32_80B2F8AC; // 0.5
const F8: usize = W125_F32_80B2F8B0; // 8.0
const ONE_SIXTEENTH: usize = W125_F32_80B2F8B8; // 0.0625
const ONE: usize = W129_DAT_80B2F8BC; // 1.0
const NEG_8: usize = W129_DAT_80B2F8D0; // -8.0
const F64: usize = W125_F32_80B2F8D8; // 64.0
const HEIGHT_TABLE: usize = W125_F32_80B2F8E8; // f32[3] = 48.0, 40.0, 24.0 by size_type
const F24: usize = W125_F32_80B2F8F4; // 24.0
const FOUR: usize = W125_F32_80B2F8F8; // 4.0
const PARKED_Z: usize = W125_F32_80B2F8FC; // 3000.0
const U32_BIAS: usize = W125_F64_80B2F8E0; // 2^52 (double)
const I32_BIAS: usize = W125_F64_80B2F900; // 2^52 + 2^31 (double)
const SWAY_TABLE: usize = W146_F32_80B2F908; // f32[8] = -7, 7, -6, 6, -6.5, 6.5, -7.5, 7.5
const FALL_SPEED_TABLE: usize = W146_F32_80B2F928; // f32[4] = 4.0, 3.5, 3.0, 4.5
const SEED_TABLE: usize = W146_F32_80B2F938; // f32[2] = 0.0625, -0.0625 by side
const FALL_DECAY: usize = W146_F32_80B2F940; // 0.21875
const FALL_LIMIT: usize = W146_F32_80B2F944; // -4.0
const PATH_ARCHIVE: usize = W107_STR_HOUDAI_ARCHIVE; // "g3d/killer_houdai.brres"
const MODEL_HOUDAI: usize = W107_STR_HOUDAI; // "killer_houdai"
const MODEL_HOUDAI_A: usize = W107_STR_HOUDAI_A; // "killer_houdai_a"
const CLIP_SHOT: usize = W107_STR_SHOT; // "shot"
const MODEL_HOUDAI_B: usize = W107_STR_HOUDAI_B; // "killer_houdai_b"
const MODEL_HOUDAI_C: usize = W107_STR_HOUDAI_C; // "killer_houdai_c"
const PATH_MAG_ARCHIVE: usize = W107_STR_MAG_HOUDAI_ARCHIVE; // "g3d/killer_mag_houdai.brres"
const MODEL_MAG_HOUDAI: usize = W107_STR_MAG_HOUDAI; // "killer_mag_houdai"
const EFFECT_MAG_SHOT_RIGHT: usize = W125_NAME_80B540E8; // "Wm_en_mgkillershot_r"
const EFFECT_MAG_SHOT_LEFT: usize = W125_NAME_80B54100; // "Wm_en_mgkillershot_l"

impl DaEnKild {
    /// Position of falling segment `index`.
    unsafe fn segment_pos(&self, index: usize) -> Vec3 {
        Vec3 { addr: self.segment_pos_addr() + 12 * index as u32 }
    }

    /// Speed of falling segment `index`.
    unsafe fn segment_speed(&self, index: usize) -> Vec3 {
        Vec3 { addr: self.segment_speed_addr() + 12 * index as u32 }
    }

    /// Angle of falling segment `index`.
    unsafe fn segment_angle(&self, index: usize) -> Ang3 {
        Ang3 { addr: self.segment_angle_addr() + 6 * index as u32 }
    }

    /// Model object of segment `index`.
    unsafe fn segment_model(&self, index: usize) -> usize {
        self.segment_models_addr() as usize + 0x40 * index
    }
}

/// The three halfwords of an angle, read in order.
unsafe fn angle_words(angle: Ang3) -> [u16; 3] {
    [angle.x() as u16, angle.y() as u16, angle.z() as u16]
}

/// `executeState_Wait`: tries to fire ([`kild_try_fire_shot_80aad010`]) and, when a shot came out, arms `timer_0`
/// with
/// 32 frames; then ticks the shot animation ([`kild_step_shot_anim_if_in_flight_80aad6d0`]).
///
/// # Original
/// - Ghidra: `FUN_80aad770` at `0x80AAD770` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad770_FUN_80aad770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x500 = 0x20` when a shot was spawned and runs the holder tick.
///
/// # Safety
/// Same requirements as [`kild_try_fire_shot_80aad010`].
///
/// # Confidence
/// high - the call order, return test and store are literal.
pub unsafe fn da_en_kild_execute_state_wait(actor: usize) {
    if platform::in_frame(rel(0x80AA_D010u32), || kild_try_fire_shot_80aad010(actor)) != 0 {
        DEn::at(actor).set_timer_0(0x20);
    }
    platform::in_frame(rel(0x80AA_D6D0u32), || kild_step_shot_anim_if_in_flight_80aad6d0(actor));
}

/// `initializeState_Slide`: snapshots the actor's position and scale for the section under the
/// barrel
/// and sets `slide_wait` to 2.
///
/// # Original
/// - Ghidra: `FUN_80aad7c0` at `0x80AAD7C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad7c0_FUN_80aad7c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six words at `+0xDC8`, `+0xE2C` and the fields touched by
/// [`kild_set_snapshot_y_and_scale_80aacd20`].
///
/// # Safety
/// `actor` must be live through `+0xE2C`.
///
/// # Confidence
/// high - the six copies and the constant are literal.
pub unsafe fn da_en_kild_initialize_state_slide(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let kild = DaEnKild::at(actor);
    kild.snapshot_pos().set_x(pos.x());
    kild.snapshot_pos().set_y(pos.y());
    kild.snapshot_pos().set_z(pos.z());
    kild.snapshot_scale().set_x(DBaseActor::at(actor).scale().x());
    kild.snapshot_scale().set_y(DBaseActor::at(actor).scale().y());
    kild.snapshot_scale().set_z(DBaseActor::at(actor).scale().z());
    kild_set_snapshot_y_and_scale_80aacd20(actor);
    kild.set_slide_wait(2);
}

/// `executeState_Slide`: the barrel goes down and up again. Phase 0 counts `slide_wait` out (firing
/// if
/// `launch_flags` bit 1 is set), phase 1 lowers `height` to `slide_bottom` after `timer_0`, phase 2
/// is
/// phase 0 for bit 0, phase 3 raises `height` to `slide_top`. The height then moves the lift
/// collision
/// and the snapshot.
///
/// # Original
/// - Ghidra: `FUN_80aad840` at `0x80AAD840` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad840_FUN_80aad840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE04`, `+0xE2C`, `+0xE38`, `+0x500`, `+0xE30` and the body
/// height; may spawn the slide effect through `0x80AAD490`.
///
/// # Safety
/// The body at `+0xA60` and the effect step must be valid.
///
/// # Confidence
/// high - all four phases, the two gate bits and the `8`-frame wait are
/// literal; only the role of `+0xE3F`'s bits is inferred.
pub unsafe fn da_en_kild_execute_state_slide(actor: usize) {
    let kild = DaEnKild::at(actor);
    if kild.slide_wait() != 0 {
        let left = kild.slide_wait() - 1;
        kild.set_slide_wait(left);
    }
    match kild.slide_phase() {
        0 => {
            if kild.slide_wait() == 0 {
                if kild.launch_flags() & 2 != 0 {
                    call1(rel(W125_FN_80AAD490), actor as u32);
                }
                kild.set_slide_phase(1);
                DEn::at(actor).set_timer_0(0x20);
            }
        }
        1 => {
            if DEn::at(actor).timer_0() == 0 {
                let next = kild.height() - kild.slide_speed();
                kild.set_height(next);
                if next < kild.slide_bottom() {
                    kild.set_height(kild.slide_bottom());
                    kild.set_slide_wait(8);
                    kild.set_slide_phase(2);
                }
            }
        }
        2 => {
            if kild.slide_wait() == 0 {
                if kild.launch_flags() & 1 != 0 {
                    call1(rel(W125_FN_80AAD490), actor as u32);
                }
                kild.set_slide_phase(3);
                DEn::at(actor).set_timer_0(0x20);
            }
        }
        3 => {
            if DEn::at(actor).timer_0() == 0 {
                let next = kild.height() + kild.slide_speed();
                kild.set_height(next);
                if kild.slide_top() <= next {
                    kild.set_height(kild.slide_top());
                    kild.set_slide_wait(8);
                    kild.set_slide_phase(0);
                }
            }
        }
        _ => {}
    }

    call2_f64(
        D_BG_CTR_SET_OFS_Y1,
        kild.height() as f64,
        kild.lift_collision_addr(),
    );
    kild_set_snapshot_y_and_scale_80aacd20(actor);
    kild.set_launch_latch(0);
    platform::in_frame(rel(0x80AA_D6D0u32), || kild_step_shot_anim_if_in_flight_80aad6d0(actor));
}

// --- 128c.6 `0x80AAD9B0` `daEnKild_c` segment fan ----------------------------

/// `initializeState_Fall`: breaks the cannon into its sections. Every section gets a place in the
/// column, a sideways speed (its direction from `side`) and a falling speed, and the tile behind it
/// is
/// cleared; the same is done for the base and the barrel. Arms the 600 frame `fall_timer`.
///
/// # Original
/// - Ghidra: `FUN_80aad9b0` at `0x80AAD9B0` (656 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad9b0_FUN_80aad9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnKild_c` actor; `+0xE20` the segment count, `+0xE3E` the
///   side byte, `+0xE0` the segment scale, `+0xAC`/`+0xB0`/`+0xB4` position,
///   `+0xBA0`/`+0xBA4`/`+0xBAC`/`+0xBB0` the body chain endpoints, `+0xC78`
///   ..`+0xC8C` the body sway pair, `+0xDF8` the sway seed, `+0xE36` the retire
///   timer, `+0xE3A` the fan latch, `+0x390` the state word.
///
/// # Side effects
/// Writes twelve bytes per segment, three tile commands outside the loop, and
/// starts the `+0xA60` pair splice.
///
/// # Safety
/// `this` must cover `+0xE20` twelve-byte records; the stage manager behind
/// `0x80429DD0` must be live.
///
/// # Confidence
/// high - the three table bases, the `[0, 4)` draw contract, the `0xFFF0` grid
/// snap and the `600` timer are literal; the receiver comes from `0x802DCD68`
/// in the export and is the entry `r3` here.
pub unsafe fn da_en_kild_initialize_state_fall(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let kild = DaEnKild::at(this);
    let x_bits = pos.x().to_bits();
    let x = pos.x();
    let scale = DBaseActor::at(this).scale().y();
    let spacing = ro_f32(F16);
    let mut top = pos.y() + spacing * scale;
    let gx = (((x - ro_f32(F8)) as i32) & 0xFFF0) as u32;
    let side = kild.side() as usize;

    kild.set_base_x(f32::from_bits(x_bits));
    kild.set_body_x(f32::from_bits(x_bits));

    let count = kild.segment_count();
    let mut index = 0usize;
    while (index & 0xFF) < count as usize {
        let sway = side + 2 * (call1(D_GAME_COM_RND_INT, 4) as usize & 0x7F);
        let segment = kild.segment_pos(index);
        let velocity = kild.segment_speed(index);
        segment.set_x(f32::from_bits(x_bits));
        segment.set_y(top);
        velocity.set_x(read_f32(rel(SWAY_TABLE) + sway * 4));
        let speed = call1(D_GAME_COM_RND_INT, 4) as usize;
        velocity.set_y(read_f32(rel(FALL_SPEED_TABLE) + speed * 4));

        let tile = (-(((16.0 + top) as i32) & !0xF) & 0xFFFF) as u32;
        call5(D_BG_BG_UNIT_CHANGE, platform::read_u32(DAT_80429DD0), gx, tile, 0, 0);
        top += spacing * scale;
        index += 1;
    }

    kild.set_base_y(top);
    let tile = (-(((16.0 + top) as i32) & !0xF) & 0xFFFF) as u32;
    call5(D_BG_BG_UNIT_CHANGE, platform::read_u32(DAT_80429DD0), gx, tile, 0, 0);
    top += spacing * scale;
    let tile = (-(((16.0 + top) as i32) & !0xF) & 0xFFFF) as u32;
    call5(D_BG_BG_UNIT_CHANGE, platform::read_u32(DAT_80429DD0), gx, tile, 0, 0);
    kild.set_body_y(top);

    let sway = side + 2 * (call1(D_GAME_COM_RND_INT, 4) as usize & 0x7F);
    kild.set_body_speed_x(read_f32(rel(SWAY_TABLE) + sway * 4));
    let sway = side + 2 * (call1(D_GAME_COM_RND_INT, 4) as usize & 0x7F);
    kild.set_base_speed_x(read_f32(rel(SWAY_TABLE) + sway * 4));
    let speed = call1(D_GAME_COM_RND_INT, 4) as usize;
    kild.set_body_speed_y(read_f32(rel(FALL_SPEED_TABLE) + speed * 4));
    let speed = call1(D_GAME_COM_RND_INT, 4) as usize;
    kild.set_base_speed_y(read_f32(rel(FALL_SPEED_TABLE) + speed * 4));

    kild.set_sway_seed(read_f32(rel(SEED_TABLE) + side * 4));
    kild.set_falling_seeded(true);
    kild.set_fall_timer(600);
    call1(D_BG_CTR_RELEASE, kild.lift_collision_addr());
    DActor::at(this).set_unk_390(true);
}

// --- 128c.7 `0x80AADC50` `daEnKild_c` follower integration -------------------

/// `executeState_Fall`: spins the falling sections by 0x1000 a frame and integrates them. Sideways
/// speeds drift by `sway_seed` and stop at zero, falling speeds drop by 0.21875 down to -4.0. The
/// actor
/// is removed when `fall_timer` runs out.
///
/// # Original
/// - Ghidra: `FUN_80aadc50` at `0x80AADC50` (628 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aadc50_FUN_80aadc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnKild_c` follower; `+0xD54`/`+0xD5A` the body angles,
///   `+0xBA0..+0xBB4` the body chain, `+0xC78..+0xC8C` its sway pair,
///   `+0xDF8` the sway seed, `+0xE20` the segment count, `+0xE36` the retire
///   timer, `+0x390` the retire flag, `+0xD60` the six-byte segment angles.
///
/// # Side effects
/// Integrates the position of the body and of every segment and may retire the
/// actor.
///
/// # Safety
/// `this` must cover `+0xE20` twelve-byte records.
///
/// # Confidence
/// high - the four constants and the two clamps are literal; `0x80AAD680` is
/// already translated with the same `(value, actor)` contract.
pub unsafe fn da_en_kild_execute_state_fall(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let kild = DaEnKild::at(this);
    let zero = ro_f32(ZERO);
    let decay = ro_f32(FALL_DECAY);
    let floor = ro_f32(FALL_LIMIT);
    let seed = kild.sway_seed();

    let angle = kild.body_angle();
    angle.set_z(angle.z().wrapping_add(0x1000));
    let angle = kild.base_angle();
    angle.set_z(angle.z().wrapping_add(0x1000));

    kild.set_body_speed_x(kild.body_speed_x() + seed);
    kild.set_base_speed_x(kild.base_speed_x() + seed);
    if kild_is_value_ge_zero_side0_else_le_zero_80aad680(kild.body_speed_x() as f64, this) != 0 {
        kild.set_body_speed_x(zero);
    }
    if kild_is_value_ge_zero_side0_else_le_zero_80aad680(kild.base_speed_x() as f64, this) != 0 {
        kild.set_base_speed_x(zero);
    }

    let speed = kild.body_speed_y() - decay;
    kild.set_body_speed_y(if speed <= floor { floor } else { speed });
    let speed = kild.base_speed_y() - decay;
    kild.set_base_speed_y(if speed <= floor { floor } else { speed });

    kild.set_body_x(kild.body_x() + kild.body_speed_x());
    kild.set_body_y(kild.body_y() + kild.body_speed_y());
    kild.set_body_z(kild.body_z() + kild.body_speed_z());
    kild.set_base_x(kild.base_x() + kild.base_speed_x());
    kild.set_base_y(kild.base_y() + kild.base_speed_y());
    kild.set_base_z(kild.base_z() + kild.base_speed_z());
    pos.set_x(kild.body_x());
    pos.set_y(kild.body_y());

    let count = kild.segment_count();
    let mut index = 0usize;
    while (index & 0xFF) < count as usize {
        let angle = kild.segment_angle(index);
        angle.set_z(angle.z().wrapping_add(0x1000));

        let segment = kild.segment_pos(index);
        let velocity = kild.segment_speed(index);
        let sway = velocity.x() + seed;
        velocity.set_x(sway);
        if kild_is_value_ge_zero_side0_else_le_zero_80aad680(sway as f64, this) != 0 {
            velocity.set_x(zero);
        }
        let speed = velocity.y() - decay;
        velocity.set_y(if speed <= floor { floor } else { speed });

        segment.set_x(segment.x() + velocity.x());
        segment.set_y(segment.y() + velocity.y());
        segment.set_z(segment.z() + velocity.z());
        index += 1;
    }

    if kild.fall_timer() != 0 {
        kild.set_fall_timer(kild.fall_timer() - 1);
    }
    if kild.fall_timer() == 0 {
        call2(D_ACTOR_DELETE_ACTOR, this as u32, (DActor::at(this).unk_390() as u8) as u32);
    }
}

/// Releases `record` and, for a positive `count`, frees it. Returns `record`.
///
/// # Original
/// - Ghidra: `FUN_80aae240` at `0x80AAE240` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae240_FUN_80aae240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `record` - the record to release; may be null.
/// - `count` - only positive values request the heap release.
///
/// # Returns
/// `record`, unchanged.
///
/// # Side effects
/// Detaches and, for a positive count, frees the record.
///
/// # Safety
/// `record` must be a live object or null.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_en_kild_destruct(record: usize, count: i32) -> usize {
    if record != 0 {
        call2(S_STATE_ID_DT, record as u32, 0);
        if count > 0 {
            call1(DL, record as u32);
        }
    }
    record
}

// --- 134c.3 `0x80AAE360` deleting-destructor forwarder -----------------------

/// Tail call into the deleting-destructor thunk with offset 0x18.
///
/// # Original
/// - Ghidra: `FUN_80aae360` at `0x80AAE360` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae360_FUN_80aae360.c`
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
pub unsafe fn s_f_state_id_da_en_kild_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 134c.4 `0x80AAE390` deleting-destructor forwarder -----------------------

/// Tail call into the deleting-destructor thunk with offset 0x24.
///
/// # Original
/// - Ghidra: `FUN_80aae390` at `0x80AAE390` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae390_FUN_80aae390.c`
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
pub unsafe fn s_f_state_id_da_en_kild_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Creates the models for the cannon's `size_type`: the segmented `killer_houdai` (1), the single
/// section one (2) or `killer_mag_houdai` (anything else).
///
/// # Original
/// - Ghidra: `FUN_80aabef0` at `0x80AABEF0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aabef0_FUN_80aabef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `killer_houdai` instance.
///
/// # Side effects
/// Resets and re-arms the holder context and loads one of three model sets.
///
/// # Safety
/// The holder context and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the three-way switch, the guard constant and both holder calls are
/// literal.
pub unsafe fn kild_create_models_by_size_type_80aabef0(this: usize) {
    let kild = DaEnKild::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        kild.allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    if kild.size_type() == 1 {
        platform::in_frame(rel(0x80AA_BF70u32), || kild_create_segmented_models_80aabf70(this));
    } else if kild.size_type() == 2 {
        platform::in_frame(rel(0x80AA_C110u32), || kild_create_single_segment_models_80aac110(this));
    } else {
        platform::in_frame(rel(0x80AA_C270u32), || kild_create_top_model_and_shot_anim_80aac270(this));
    }
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, kild.allocator_addr());
}

/// Creates the segmented cannon's models: barrel (with its `shot` animation), base, and one segment
/// model for each of `segment_count`.
///
/// # Original
/// - Ghidra: `FUN_80aabf70` at `0x80AABF70` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aabf70_FUN_80aabf70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); `this` is the incoming `r3`
///   (`mr r27,r3`).
///
/// # Arguments
/// * `this` - the platform actor, passed in `r3`.
///
/// # Side effects
/// Loads assets, fills `+0x544`/`+0x548`/`+0x54C..` and binds four holder
/// families.
///
/// # Safety
/// The resource manager and every holder must be valid; `+0xE20` must not
/// exceed the capacity of the `+0x54C` and `+0x60C` arrays.
///
/// # Confidence
/// medium - every asset name, offset and call is literal; the element stride is
/// read from the constructor of the class.
pub unsafe fn kild_create_segmented_models_80aabf70(this: usize) {
    let kild = DaEnKild::at(this);

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        rel(MODEL_HOUDAI) as u32,
        rel(PATH_ARCHIVE) as u32,
    );
    platform::write_u32(kild.res_file_addr() as usize, model);

    let node_a = call2(RES_FILE_GET_RES_MDL, kild.res_file_addr(), rel(MODEL_HOUDAI_A) as u32);
    let mut node_a_slot = GuestLocal::new([node_a]);
    call6(
        MDL_CREATE,
        kild.top_model_addr(),
        node_a_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kild.top_model_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, kild.res_file_addr(), rel(CLIP_SHOT) as u32);
    let mut body_slot = GuestLocal::new([node_a]);
    let mut clip_slot = GuestLocal::new([clip]);
    call5(
        ANM_CHR_CREATE,
        kild.shot_anim_addr(),
        body_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0,
    );
    let mut clip_ref = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        kild.shot_anim_addr(),
        kild.top_model_addr(),
        clip_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ONE) as f64,
        kild.top_model_addr(),
        kild.shot_anim_addr(),
    );

    platform::write_u32(kild.res_file_2_addr() as usize, model);
    let node_b = call2(RES_FILE_GET_RES_MDL, kild.res_file_2_addr(), rel(MODEL_HOUDAI_B) as u32);
    let mut node_b_slot = GuestLocal::new([node_b]);
    call6(
        MDL_CREATE,
        kild.base_model_addr(),
        node_b_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kild.base_model_addr());

    let variants = kild.segment_count();
    let mut index = 0u32;
    while index < variants {
        platform::write_u32(kild.segment_res_addr() as usize + index as usize * 4, model);
        let node_c = call2(
            RES_FILE_GET_RES_MDL,
            (kild.segment_res_addr() as usize + index as usize * 4) as u32,
            rel(MODEL_HOUDAI_C) as u32,
        );
        let mut node_c_slot = GuestLocal::new([node_c]);
        let record = kild.segment_models_addr() as usize + index as usize * 0x40;
        call6(
            MDL_CREATE,
            record as u32,
            node_c_slot.as_mut_ptr() as u32,
            kild.allocator_addr(),
            0x20,
            1,
            0,
        );
        call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, record as u32);
        index += 1;
    }
}

/// Creates the models of the cannon with exactly one segment.
///
/// # Original
/// - Ghidra: `FUN_80aac110` at `0x80AAC110` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac110_FUN_80aac110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); `this` is the incoming `r3`
///   (`mr r27,r3`).
///
/// # Arguments
/// * `this` - the platform actor, passed in `r3`.
///
/// # Side effects
/// Loads assets, fills `+0x544`/`+0x548`/`+0x54C` and binds three holders.
///
/// # Safety
/// The resource manager and every holder must be valid.
///
/// # Confidence
/// medium - every asset name and call is literal; the `0x25` length word is
/// reproduced as printed.
pub unsafe fn kild_create_single_segment_models_80aac110(this: usize) {
    let kild = DaEnKild::at(this);

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        rel(MODEL_HOUDAI) as u32,
        rel(PATH_ARCHIVE) as u32,
    );
    platform::write_u32(kild.res_file_addr() as usize, model);

    let node_a = call2(RES_FILE_GET_RES_MDL, kild.res_file_addr(), rel(MODEL_HOUDAI_A) as u32);
    let mut node_a_slot = GuestLocal::new([node_a]);
    call6(
        MDL_CREATE,
        kild.top_model_addr(),
        node_a_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kild.top_model_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, kild.res_file_addr(), rel(CLIP_SHOT) as u32);
    let mut body_slot = GuestLocal::new([node_a]);
    let mut clip_slot = GuestLocal::new([clip]);
    call5(
        ANM_CHR_CREATE,
        kild.shot_anim_addr(),
        body_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0,
    );
    let mut clip_ref = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        kild.shot_anim_addr(),
        kild.top_model_addr(),
        clip_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ONE) as f64,
        kild.top_model_addr(),
        kild.shot_anim_addr(),
    );

    platform::write_u32(kild.res_file_2_addr() as usize, model);
    let node_b = call2(RES_FILE_GET_RES_MDL, kild.res_file_2_addr(), rel(MODEL_HOUDAI_B) as u32);
    let mut node_b_slot = GuestLocal::new([node_b]);
    call6(
        MDL_CREATE,
        kild.base_model_addr(),
        node_b_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kild.base_model_addr());

    platform::write_u32(kild.segment_res_addr() as usize, model);
    let node_c = call2(RES_FILE_GET_RES_MDL, kild.segment_res_addr(), rel(MODEL_HOUDAI_C) as u32);
    let mut node_c_slot = GuestLocal::new([node_c]);
    call6(
        MDL_CREATE,
        kild.segment_models_addr(),
        node_c_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0x25,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kild.segment_models_addr());
}

/// Creates the `killer_mag_houdai` model and its `shot` animation.
///
/// # Original
/// - Ghidra: `FUN_80aac270` at `0x80AAC270` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac270_FUN_80aac270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the platform actor.
///
/// # Side effects
/// Loads assets and fills `+0x544` and the `+0x58C`/`+0xA0C` holders.
///
/// # Safety
/// The resource manager and every holder must be valid.
///
/// # Confidence
/// medium - every asset name, offset and call is literal; the missing
/// `0x80064BD0` finish call is reproduced as printed.
pub unsafe fn kild_create_top_model_and_shot_anim_80aac270(this: usize) {
    let kild = DaEnKild::at(this);
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        rel(MODEL_MAG_HOUDAI) as u32,
        rel(PATH_MAG_ARCHIVE) as u32,
    );
    platform::write_u32(kild.res_file_addr() as usize, model);

    let node = call2(
        RES_FILE_GET_RES_MDL,
        kild.res_file_addr(),
        rel(MODEL_MAG_HOUDAI) as u32,
    );
    let mut node_slot = GuestLocal::new([node]);
    call6(
        MDL_CREATE,
        kild.top_model_addr(),
        node_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0x20,
        1,
        0,
    );

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, kild.res_file_addr(), rel(CLIP_SHOT) as u32);
    let mut body_slot = GuestLocal::new([node]);
    let mut clip_slot = GuestLocal::new([clip]);
    call5(
        ANM_CHR_CREATE,
        kild.shot_anim_addr(),
        body_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        kild.allocator_addr(),
        0,
    );
    let mut clip_ref = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        kild.shot_anim_addr(),
        kild.top_model_addr(),
        clip_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(ONE) as f64,
        kild.top_model_addr(),
        kild.shot_anim_addr(),
    );
}

/// Places the `killer_mag_houdai` model at the actor with its angle and scale, and records where
/// node 2
/// (the muzzle) ended up in `muzzle_pos`.
///
/// # Original
/// - Ghidra: `FUN_80aacc00` at `0x80AACC00` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacc00_FUN_80aacc00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor with a live `+0x58C` holder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDE0..+0xDE8` and updates the holder matrix and its vtable slot.
///
/// # Safety
/// The holder, its node 2 and the matrix scratch must be valid; the caller
/// must be on a PowerPC target (or ABI-compatible host).
///
/// # Confidence
/// high - every field, constant and matrix call is literal in the export.
pub unsafe fn kild_place_top_model_and_record_node2_80aacc00(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let kild = DaEnKild::at(actor);
    let mut position = GuestLocal::new([
        pos.x(),
        pos.y(),
        pos.z(),
    ]);
    let mut rotation = GuestLocal::new(angle_words(DBaseActor::at(actor).angle()));
    // observed: 0x80064AF0 rotates the position triple in place.
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );

    let mut matrix = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        matrix.as_mut_ptr() as u32,
    );
    // observed: `+0x102` is yaw, `+0x100` is pitch; each setter takes the
    // halfword followed by a zero word on the stack.
    let yaw = GuestLocal::new([rotation[1] as u32, 0]);
    call2(
        M_MTX_YROT_M,
        matrix.as_mut_ptr() as u32,
        yaw.as_ptr() as u32,
    );
    let pitch = GuestLocal::new([rotation[0] as u32, 0]);
    call2(
        M_MTX_XROT_M,
        matrix.as_mut_ptr() as u32,
        pitch.as_ptr() as u32,
    );

    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        kild.top_model_addr(),
        matrix.as_mut_ptr() as u32,
    );
    call2(
        SCN_LEAF_SET_SCALE,
        kild.top_model_addr(),
        DBaseActor::at(actor).scale().addr,
    );
    call2(SCN_LEAF_CALC, kild.top_model_addr(), 0);

    let mut node = GuestLocal::new([0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        kild.top_model_addr(),
        2,
        node.as_mut_ptr() as u32,
    );
    // observed: a 3x4 matrix keeps its translation at +0x0C, +0x1C and +0x2C.
    kild.muzzle_pos().set_x(f32::from_bits(node[3]));
    kild.muzzle_pos().set_y(f32::from_bits(node[7]));
    kild.muzzle_pos().set_z(f32::from_bits(node[11]));

    call1(
        vmethod(kild.top_model_addr() as usize, 0, 0x14),
        kild.top_model_addr(),
    );
}

/// Updates the section under the barrel after `height` changed: its y and its y scale,
/// `(height - 32) / 16`.
///
/// # Original
/// - Ghidra: `FUN_80aacd20` at `0x80AACD20` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacd20_FUN_80aacd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0xDCC` word and the `+0xDD8` float.
///
/// # Safety
/// `actor` must be live through `+0xE04`.
///
/// # Confidence
/// high - the two stores and the `32.0`/`0.0625` factors are literal.
pub unsafe fn kild_set_snapshot_y_and_scale_80aacd20(actor: usize) {
    let kild = DaEnKild::at(actor);
    let base = ro_f32(F32_32);
    kild.snapshot_pos().set_y(DBaseActor::at(actor).pos().y());
    let value = (kild.height() - base) * ro_f32(ONE_SIXTEENTH);
    kild.snapshot_scale().set_y(value);
}

/// Returns 1 when the cannon is close enough to the screen to fire: an x test widened by half the
/// visible width and, for the mag cannon unless `shot_variant` is 1, a y test too.
///
/// # Original
/// - Ghidra: `FUN_80aacd50` at `0x80AACD50` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacd50_FUN_80aacd50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// `1` when the actor is inside the band, `0` otherwise.
///
/// # Side effects
/// None; everything is read.
///
/// # Safety
/// The scene manager and the actor must be readable.
///
/// # Confidence
/// high - both branches and every comparison are literal.
pub unsafe fn kild_is_within_screen_band_80aacd50(actor: usize) -> u32 {
    let pos = DBaseActor::at(actor).pos();
    let kild = DaEnKild::at(actor);
    // `lwz r6,0x80429E00`: the fields are read through the scene pointer.
    let scene = platform::read_u32(W125_SCENE) as usize;
    let left = GlobalScene80429e00C241::at(scene).unk_38();
    let right = left + GlobalScene80429e00C241::at(scene).unk_40();
    let reach = ro_f32(HALF) * DActor::at(actor).visible_size().x();
    let x = pos.x();
    let mode = kild.size_type().wrapping_sub(1);
    if mode < 2 || kild.shot_variant() == 1 {
        return (left <= x + reach && x - reach <= right) as u32;
    }
    let margin = ro_f32(F16);
    let y = pos.y();
    (left - margin <= x + reach
        && x - reach <= right + margin
        && y <= GlobalScene80429e00C241::at(scene).unk_3c() + ro_f32(F32_32)
        && (GlobalScene80429e00C241::at(scene).unk_3c() - GlobalScene80429e00C241::at(scene).unk_44())
            - ro_f32(F64)
            <= y + DActor::at(actor).visible_size().y()) as u32
}

/// Returns the first free entry of the twenty `shots`, or -1.
///
/// # Original
/// - Ghidra: `FUN_80aace90` at `0x80AACE90` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aace90_FUN_80aace90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// The zero-based slot index, or `-1` when all twenty are occupied.
///
/// # Side effects
/// None; the table is only read.
///
/// # Safety
/// `actor` must be live through `+0xB90`.
///
/// # Confidence
/// high - the two passes and the `+0x28` stride are literal, and the flattened
/// loop covers the same twenty words.
pub unsafe fn kild_find_free_shot_slot_80aace90(actor: usize) -> i32 {
    let kild = DaEnKild::at(actor);
    for slot in 0..20 {
        if platform::read_u32(kild.shots_addr() as usize + slot * 4) == 0 {
            return slot as i32;
        }
    }
    -1
}

/// Clears every entry of `shots` whose object no longer exists.
///
/// # Original
/// - Ghidra: `FUN_80aacfa0` at `0x80AACFA0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacfa0_FUN_80aacfa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes the twenty `+0xB44` slots whose handle fails `0x80162D00`.
///
/// # Safety
/// Every stored handle must be a resolvable effect handle.
///
/// # Confidence
/// high - the loop bound and the release test are literal.
pub unsafe fn kild_clear_dead_shot_handles_80aacfa0(actor: usize) {
    let kild = DaEnKild::at(actor);
    for slot in 0..0x14 {
        // `lwz r3,0xB44(r30)`: the table starts at `+0xB44`.
        let handle = platform::read_u32(kild.shots_addr() as usize + slot * 4);
        if handle != 0 && call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) == 0 {
            platform::write_u32(kild.shots_addr() as usize + slot * 4, 0);
        }
    }
}

/// Fires a Bullet Bill if the cooldown, the `shot_delay`, the screen test and a free `shots` entry
/// allow it. `aim_mode` picks the direction (0 asks where the player is), `shot_variant` which kind
/// of
/// shot is spawned. Plays the sound and effect and starts the shot animation. Returns 1 when it
/// fired.
///
/// # Original
/// - Ghidra: `FUN_80aad010` at `0x80AAD010` (1140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad010_FUN_80aad010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   seven `_restgpr_27` epilogue calls (`0x802DCDC0`), one per exit. The
///   `li r3,0`/`li r3,1` before each epilogue is the return value.
///
/// # Arguments
/// - `actor`: the `daEnKild_c` actor, passed in `r3` (`lhz r0,0x500(r3)`).
///
/// # Returns
/// `1` when the step ran to the effect tail, `0` for every early exit.
///
/// # Side effects
/// Writes a `+0xB44` slot, `+0xE34`, `+0xE1C` and `+0xA0C`; allocates a shot
/// through the two truncated `0x80AAA3E0`/`0x80AAA480` spawners and requests
/// sounds and effects.
///
/// # Safety
/// The state manager, the scene manager, the actor and the spawn helpers must
/// all be valid; the caller must run with the original ABI.
///
/// # Confidence
/// medium - every branch, table index and packed bit is literal; the two
/// `0x80AAA3E0`/`0x80AAA480` callees are truncated in the export and are
/// called by address, and the `2^52` pairs are modelled as the same
/// integer-to-double bias the rest of the file uses.
pub unsafe fn kild_try_fire_shot_80aad010(actor: usize) -> u32 {
    let pos = DBaseActor::at(actor).pos();
    let kild = DaEnKild::at(actor);
    if DEn::at(actor).timer_0() != 0 {
        return 0;
    }
    if platform::read_u8(platform::read_u32(W125_DAT_80429D48) as usize + 0xBCB) == 1 {
        return 0;
    }

    if kild.shot_delay() != 0 {
        let left = kild.shot_delay() - 1;
        kild.set_shot_delay(left);
    }
    if kild.shot_delay() != 0 {
        return 0;
    }
    if kild_is_within_screen_band_80aacd50(actor) == 0 {
        return 0;
    }

    let slot = kild_find_free_shot_slot_80aace90(actor);
    if slot == -1 {
        return 0;
    }
    let slot = slot as u32;
    let mode = kild.size_type();

    let mut x = pos.x();
    let mut y = pos.y()
        + read_f32(rel(HEIGHT_TABLE) + mode as usize * 4);
    // observed 0x80AAD0F8: `lwz r5,0xe0c` / `stw r5,0xe1c` re-arms the delay
    // after the shot position has been computed.
    kild.set_shot_delay(kild.shot_delay_reload());

    // observed: the `2^52` pair converts the unsigned slot index to a float.
    let slot_bias = f64::from_bits(0x4330_0000_0000_0000 | ((slot ^ 0x8000_0000) as u64));
    let mut z = -(ro_f32(F16)
        * (slot_bias - read_f64(rel(I32_BIAS))) as f32);
    if mode == 1 {
        z = pos.z() - ro_f32(F16);
    }
    if mode == 1 && kild.segment_count() != 0 {
        let count = kild.segment_count();
        let count_bias = f64::from_bits(0x4330_0000_0000_0000 | count as u64);
        y += ro_f32(F16)
            * ((count_bias - read_f64(rel(U32_BIAS))) as f32)
            * DBaseActor::at(actor).scale().y();
    }

    // inferred: `+0xE24` selects the shot side; mode 0 asks the player query,
    // modes 1 and 2 hard-code the right and left sides.
    let aim_mode = kild.aim_mode();
    let (side_word, side_right) = if aim_mode == 0 {
        let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, pos.addr) as u8;
        (0u32, side != 0)
    } else if aim_mode == 1 {
        (0x12u32, true)
    } else {
        (2u32, false)
    };
    let mut spawn_word =
        side_word | (slot << 8) | (FBase::at(actor).params() & 0x0030_0000);

    if mode == 0 {
        if ro_f32(ZERO_SEED) != ro_f32(ZERO) {
            let mut seed = ro_f32(ZERO_SEED) as u32;
            if seed == 0 {
                seed = 1;
            }
            spawn_word |= seed << 0x1C;
            let seed_bias =
                f64::from_bits(0x4330_0000_0000_0000 | ((seed ^ 0x8000_0000) as u64));
            y += ro_f32(F24)
                * ((seed_bias - read_f64(rel(I32_BIAS))) as f32);
        }
        if side_right {
            x -= ro_f32(FOUR);
        } else {
            x += ro_f32(FOUR);
        }
    }

    // observed: `addi r3,r1,0x28`; the 0x80AAA3xx/0x80AAA4xx spawners pass it to
    // 0x80064610, which keeps its address in a global (`0x80429D98`).
    let mut vector = crate::platform::GuestLocal::at_frame(0x28, [x, y, z]);
    if mode == 0 {
        let spawned = if kild.shot_variant() == 0 {
            // observed: only this arm moves the spawn behind the actor (0x80AAD264..0x80AAD278,
            // past the `bc 4,2` at 0x80AAD260).
            vector[2] = pos.z() - ro_f32(F64);
            call2(rel(W125_FN_80AAA3E0), vector.as_mut_ptr() as u32, spawn_word)
        } else {
            call2(
                rel(W125_FN_80AAA480),
                vector.as_mut_ptr() as u32,
                spawn_word | (kild.shot_variant_tag() << 0xC),
            )
        };
        if spawned != 0 {
            let record = platform::read_u32(spawned as usize);
            platform::write_u32(kild.shots_addr() as usize + slot as usize * 4, record);
            // observed: `addi r3,r1,0x20`, the 8 bytes 0x8006A4B0 fills.
            let mut echo = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u8; 8]);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                echo.as_mut_ptr() as u32,
                vector.as_ptr() as u32,
            );
            call4(
                SND_OBJCT_CMN_MAP_START_SOUND,
                platform::read_u32(W125_SOUND_80429D60),
                0x1C1,
                echo.as_mut_ptr() as u32,
                0,
            );
        }
    } else {
        // observed: `li r0,0` / `stb r0,0x8(r1)` before the spawn.
        let mut flag = crate::platform::GuestLocal::at_frame(8, [0u8; 1]);
        let limit = kild.shot_limit() & 0xFFFF;
        let spawned = if kild.shot_variant() == 0 {
            call4(
                rel(W125_FN_80AAA360),
                vector.as_mut_ptr() as u32,
                spawn_word,
                flag.as_mut_ptr() as u32,
                limit,
            )
        } else {
            call4(
                rel(W125_FN_80AAA400),
                vector.as_mut_ptr() as u32,
                spawn_word | (kild.shot_variant_tag() << 0xC),
                flag.as_mut_ptr() as u32,
                limit,
            )
        };
        if spawned == 0 {
            return 0;
        }
        let record = platform::read_u32(spawned as usize);
        platform::write_u32(kild.shots_addr() as usize + slot as usize * 4, record);
        // observed: `+0xE10` is read once; its two arms fill 8 bytes at
        // `r1 + 0x18` (sound 0x1BD) or `r1 + 0x10` (sound 0x1C4).
        let plain = kild.shot_variant() == 0;
        let mut echo = crate::platform::GuestLocal::at_frame_unwritten(if plain { 0x18 } else { 0x10 }, [0u8; 8]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            echo.as_mut_ptr() as u32,
            vector.as_ptr() as u32,
        );
        let sound = if plain {
            0x1BD
        } else {
            0x1C4
        };
        call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            platform::read_u32(W125_SOUND_80429D60),
            sound,
            echo.as_mut_ptr() as u32,
            0,
        );
    }

    vector[2] = ro_f32(PARKED_Z);
    if mode == 0 {
        let name = if side_right {
            rel(EFFECT_MAG_SHOT_RIGHT)
        } else {
            rel(EFFECT_MAG_SHOT_LEFT)
        };
        call5(
            M_EF_CREATE_EFFECT,
            name as u32,
            0,
            kild.muzzle_pos().addr,
            0,
            0,
        );
    } else {
        let nx = if side_right {
            pos.x() - ro_f32(F8)
        } else {
            ro_f32(F8) + pos.x()
        };
        let mut point = GuestLocal::new(*vector);
        point[0] = nx;
        call1(W125_FN_80094490, point.as_mut_ptr() as u32);
    }
    kild.set_shot_in_flight(1);
    // observed: `0.0` is the timer length handed to the `+0xA0C` slot.
    call2_f64(FANM_SET_FRAME, 0.0, kild.shot_anim_addr());
    1
}

/// Returns 1 when a sideways speed has crossed zero: `value >= 0` for `side` 0, `value <= 0`
/// otherwise.
///
/// # Original
/// - Ghidra: `FUN_80aad680` at `0x80AAD680` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad680_FUN_80aad680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `value` - the value to test; the export receives it as a `double`.
/// - `actor` - the `daEnKild_c` actor whose `+0xE3E` byte selects the sense.
///
/// # Returns
/// `1` when the selected comparison holds, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live through `+0xE3E`.
///
/// # Confidence
/// high - both comparisons and the threshold word are literal.
pub unsafe fn kild_is_value_ge_zero_side0_else_le_zero_80aad680(value: f64, actor: usize) -> u32 {
    let kild = DaEnKild::at(actor);
    let threshold = ro_f32(ZERO) as f64;
    if kild.side() == 0 {
        (threshold <= value) as u32
    } else {
        (value <= threshold) as u32
    }
}

/// While `shot_in_flight` is set: clears it once the shot animation has finished, and steps the
/// barrel
/// model.
///
/// # Original
/// - Ghidra: `FUN_80aad6d0` at `0x80AAD6D0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad6d0_FUN_80aad6d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0xE34` and invokes the holder's `+0x1C` slot.
///
/// # Safety
/// The `+0x58C` holder and its vtable must be live.
///
/// # Confidence
/// high - the guard, the timer test and the virtual slot are literal.
pub unsafe fn kild_step_shot_anim_if_in_flight_80aad6d0(actor: usize) {
    let kild = DaEnKild::at(actor);
    if kild.shot_in_flight() != 0 {
        if call1(FANM_IS_STOP, kild.shot_anim_addr()) != 0 {
            kild.set_shot_in_flight(0);
        }
        call1(
            vmethod(kild.top_model_addr() as usize, 0, 0x1C),
            kild.top_model_addr(),
        );
    }
}

/// Draws the falling cannon: every segment, the base and the barrel, each at its own position and
/// angle.
///
/// # Original
/// - Ghidra: `FUN_80aac870` at `0x80AAC870` (900 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac870_FUN_80aac870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xE20` is the slot count, `+0xBB8..+0xBC4` the
///   per-slot positions (stride `0xC`), `+0xD5C..+0xD60` the per-slot angles
///   (stride `6`).
///
/// # Side effects
/// Rebuilds the model matrix of every `+0x60C` slot (stride `0x40`), then the
/// one-shot `+0x5CC` and `+0x58C` objects, using the orientation triple at
/// `+0xDC/+0xE0/+0xE4`.
///
/// # Safety
/// The actor and all model nodes must be live; `0x80064AF0` writes into the
/// caller-provided position array, which is a local here.
///
/// # Confidence
/// high - the loop, the three blocks and every constant offset are literal in
/// the export.
pub unsafe fn kild_draw_models_at_own_pos_and_angle_80aac870(this: usize) {
    let kild = DaEnKild::at(this);
    let scale_xyz = [
        DBaseActor::at(this).scale().x(),
        DBaseActor::at(this).scale().y(),
        DBaseActor::at(this).scale().z(),
    ];
    let count = kild.segment_count();
    let mut i: u32 = 0;
    while (i & 0xFF) < count {
        let index = (i & 0xFF) as usize;
        let segment = kild.segment_pos(index);
        let mut pos = GuestLocal::new([segment.x(), segment.y(), 0.0f32]);
        let mut rot = GuestLocal::new(angle_words(kild.segment_angle(index)));
        call3(
            D_ACTOR_CHANGE_POS_ANGLE,
            pos.as_mut_ptr() as u32,
            rot.as_mut_ptr() as u32,
            1,
        );
        let obj = kild.segment_model(index);
        w129_slot_grounded(this, obj, *pos, rot[1], &scale_xyz);
        i = i.wrapping_add(1);
    }

    // 0x80AAC9EC: the single `+0x5CC` object, same recipe.
    let mut pos = GuestLocal::new([kild.base_x(), kild.base_y(), 0.0f32]);
    let mut rot = GuestLocal::new(angle_words(kild.base_angle()));
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        pos.as_mut_ptr() as u32,
        rot.as_mut_ptr() as u32,
        1,
    );
    w129_slot_grounded(this, kild.base_model_addr() as usize, *pos, rot[1], &scale_xyz);

    // 0x80AACAE0: the `+0x58C` object, positions `0xBA0/0xBA4`, angles
    // `0xD50/0xD52/0xD54`.
    let mut pos = GuestLocal::new([kild.body_x(), kild.body_y(), 0.0f32]);
    let mut rot = GuestLocal::new(angle_words(kild.body_angle()));
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        pos.as_mut_ptr() as u32,
        rot.as_mut_ptr() as u32,
        1,
    );
    w129_slot_grounded(this, kild.top_model_addr() as usize, *pos, rot[1], &scale_xyz);
}

/// Draws the segmented cannon standing: the segments stacked upward from the actor, then the base
/// and,
/// one step above, the barrel with `top_scale`.
///
/// # Original
/// - Ghidra: `FUN_80aac360` at `0x80AAC360` (680 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac360_FUN_80aac360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the spread starts at `+0xB0 + 16 * +0xE0` and grows by
///   the same amount per `+0x60C` slot.
///
/// # Side effects
/// Emits every `+0x60C` slot, the `+0x5CC` object, and the scaled `+0x58C`
/// object (which uses the `0xDBC/0xDC0/0xDC4` scale instead of the orientation
/// concat).
///
/// # Safety
/// The actor and every model node must be live.
///
/// # Confidence
/// high - the emitter is a straight-line sequence; only the `+0xE0` spread
/// increment is repeated, and that repetition is literal in the export.
pub unsafe fn kild_draw_models_stacked_from_actor_pos_80aac360(this: usize) {
    let kild = DaEnKild::at(this);
    let scale_xyz = [
        DBaseActor::at(this).scale().x(),
        DBaseActor::at(this).scale().y(),
        DBaseActor::at(this).scale().z(),
    ];
    let step = ro_f32(F16) * DBaseActor::at(this).scale().y();
    let mut spread = DBaseActor::at(this).pos().y() + step;

    let count = kild.segment_count();
    let mut i: u32 = 0;
    while (i & 0xFF) < count {
        let index = (i & 0xFF) as usize;
        let pos = [
            DBaseActor::at(this).pos().x(),
            spread,
            DBaseActor::at(this).pos().z(),
        ];
        let obj = kild.segment_model(index);
        w129_slot_trans_yaw(obj, pos, DBaseActor::at(this).angle().y() as u16, &scale_xyz);
        spread += step;
        i = i.wrapping_add(1);
    }

    // 0x80AAC674: the `+0x5CC` object.
    let pos = [DBaseActor::at(this).pos().x(), spread, DBaseActor::at(this).pos().z()];
    w129_slot_trans_yaw(kild.base_model_addr() as usize, pos, DBaseActor::at(this).angle().y() as u16, &scale_xyz);

    // 0x80AAC4D4: the `+0x58C` object with its scale matrix and Z offset.
    let scale = [
        kild.top_scale().x(),
        kild.top_scale().y(),
        kild.top_scale().z(),
    ];
    let z = DBaseActor::at(this).pos().z() - ro_f32(ONE);
    spread += step;
    let mut mtx = GuestLocal::new([0u32; 12]);
    let mut tmp = GuestLocal::new([0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        DBaseActor::at(this).pos().x() as f64,
        spread as f64,
        z as f64,
        mtx.as_mut_ptr() as u32,
    );
    call4_f64_f64_f64(
        PSMTX_SCALE,
        scale[0] as f64,
        scale[1] as f64,
        scale[2] as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut yaw = GuestLocal::new([DBaseActor::at(this).angle().y() as u16]);
    call2(M_MTX_YROT_M, mtx.as_mut_ptr() as u32, yaw.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        ro_f32(ZERO) as f64,
        ro_f32(F8) as f64,
        ro_f32(ZERO) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut pitch = GuestLocal::new([DBaseActor::at(this).angle().x() as u16]);
    call2(M_MTX_XROT_M, mtx.as_mut_ptr() as u32, pitch.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        ro_f32(ZERO) as f64,
        ro_f32(NEG_8) as f64,
        ro_f32(ZERO) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, kild.top_model_addr(), mtx.as_ptr() as u32);
    call2(SCN_LEAF_CALC, kild.top_model_addr(), 0);
    let _ = call1(vmethod(kild.top_model_addr() as usize, 0, 0x14), kild.top_model_addr());
}

/// Draws the one-segment cannon: base and barrel at the sliding `height`, and the segment under
/// them
/// from the snapshot.
///
/// # Original
/// - Ghidra: `FUN_80aac610` at `0x80AAC610` (596 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac610_FUN_80aac610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the spread is `+0xB0 + (+0xE04 - 32)`.
///
/// # Side effects
/// Emits the `+0x5CC`, `+0x58C` and `+0x60C` nodes. The `+0x58C` node skips the
/// orientation concat and uses the `0xDBC/0xDC0/0xDC4` scale instead; the
/// `+0x60C` node is positioned from `0xDC8/0xDCC/0xDD0`.
///
/// # Safety
/// The actor and its three model nodes must be live.
///
/// # Confidence
/// high - the asymmetric absence of `0x8016A150` in the `+0x58C` block is
/// literal (only the identity call follows the copy).
pub unsafe fn kild_draw_base_top_at_height_and_snapshot_segment_80aac610(this: usize) {
    let kild = DaEnKild::at(this);
    let scale_xyz = [
        DBaseActor::at(this).scale().x(),
        DBaseActor::at(this).scale().y(),
        DBaseActor::at(this).scale().z(),
    ];
    let mut spread = DBaseActor::at(this).pos().y()
        + (kild.height() - ro_f32(F32_32));

    // 0x80AAC674: the `+0x5CC` object.
    let pos = [DBaseActor::at(this).pos().x(), spread, DBaseActor::at(this).pos().z()];
    w129_slot_trans_yaw(kild.base_model_addr() as usize, pos, DBaseActor::at(this).angle().y() as u16, &scale_xyz);

    // 0x80AAC6C4: the scaled `+0x58C` object.
    let scale = [
        kild.top_scale().x(),
        kild.top_scale().y(),
        kild.top_scale().z(),
    ];
    let z = DBaseActor::at(this).pos().z() - ro_f32(ONE);
    spread += ro_f32(F16);
    let mut mtx = GuestLocal::new([0u32; 12]);
    let mut tmp = GuestLocal::new([0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        DBaseActor::at(this).pos().x() as f64,
        spread as f64,
        z as f64,
        mtx.as_mut_ptr() as u32,
    );
    call4_f64_f64_f64(
        PSMTX_SCALE,
        scale[0] as f64,
        scale[1] as f64,
        scale[2] as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut yaw = GuestLocal::new([DBaseActor::at(this).angle().y() as u16]);
    call2(M_MTX_YROT_M, mtx.as_mut_ptr() as u32, yaw.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        ro_f32(ZERO) as f64,
        ro_f32(F8) as f64,
        ro_f32(ZERO) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut pitch = GuestLocal::new([DBaseActor::at(this).angle().x() as u16]);
    call2(M_MTX_XROT_M, mtx.as_mut_ptr() as u32, pitch.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        ro_f32(ZERO) as f64,
        ro_f32(NEG_8) as f64,
        ro_f32(ZERO) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, kild.top_model_addr(), mtx.as_ptr() as u32);
    call2(SCN_LEAF_CALC, kild.top_model_addr(), 0);
    let _ = call1(vmethod(kild.top_model_addr() as usize, 0, 0x14), kild.top_model_addr());

    // 0x80AAC7C8: the `+0x60C` object, positioned from `0xDC8/0xDCC/0xDD0`.
    let scale_xyz = [
        kild.snapshot_scale().x(),
        kild.snapshot_scale().y(),
        kild.snapshot_scale().z(),
    ];
    let pos = [
        kild.snapshot_pos().x(),
        kild.snapshot_pos().y(),
        kild.snapshot_pos().z(),
    ];
    w129_slot_trans_yaw(kild.segment_models_addr() as usize, pos, DBaseActor::at(this).angle().y() as u16, &scale_xyz);
}

// --- 134b.2 `0x80AAD490` shot/slide launch -----------------------------------

/// The Slide state's shot: like [`kild_try_fire_shot_80aad010`] but from the sliding barrel's height, with one kind
/// of
/// shot. Returns 1 when it fired.
///
/// # Original
/// - Ghidra: `FUN_80aad490` at `0x80AAD490` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad490_FUN_80aad490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnKild_c` actor; `+0xE18` height index, `+0xE04` launch
///   height, `+0xE24` variant mode, `+0xE30` latch and `+0xB44` the twenty
///   shot slots.
///
/// # Returns
/// `1` when a shot was spawned, `0` on every early exit.
///
/// # Side effects
/// Spawns the shot object, writes its handle into `+0xB44`, queues sound
/// `0x1BD`, fires the follow-up probe, sets `+0xE34 = 1` and starts the
/// `+0xA0C` timer.
///
/// # Safety
/// `actor` must be live through `+0xE34`; the scene and sound managers must be
/// initialised.
///
/// # Confidence
/// high - the three sibling calls, the packed variant word, the height table
/// and every store are literal in the export.
pub unsafe fn kild_try_fire_shot_at_height_offset_80aad490(actor: usize) -> u32 {
    let pos = DBaseActor::at(actor).pos();
    let kild = DaEnKild::at(actor);
    if kild_is_within_screen_band_80aacd50(actor) == 0 {
        return 0;
    }
    if kild.launch_latch() != 0 {
        return 0;
    }
    let slot = kild_find_free_shot_slot_80aace90(actor);
    if slot == -1 {
        return 0;
    }
    let slot_word = slot as u32;

    // observed: `addi r3,r1,0x18`; 0x80AAA360 passes it to 0x80064610, which
    // keeps its address in a global (`0x80429D98`).
    let mut point = crate::platform::GuestLocal::at_frame(0x18, [0f32; 3]);
    point[0] = pos.x();
    point[1] = pos.y()
        + read_f32(
            rel(HEIGHT_TABLE) + kild.size_type() as usize * 4,
        )
        + (kild.height() - ro_f32(F32_32));
    point[2] = pos.z() - ro_f32(F16);

    let mode = kild.aim_mode();
    let (variant, left) = if mode == 0 {
        (
            0u32,
            call2(D_EN_GET_PL_L_RFLAG, actor as u32, pos.addr) & 0xFF,
        )
    } else if mode == 1 {
        (0x12u32, 1u32)
    } else {
        (2u32, 0u32)
    };

    let zero = crate::platform::GuestLocal::<u8>::at_frame(8, 0u8);
    let point_ptr = point.as_mut_ptr() as u32;
    let zero_ptr = (zero.as_ptr() as *const u8) as usize;
    let handle = platform::in_frame(rel(0x80AA_A360u32), || bullet_bill_construct_actor_7f_if_index_out_of_range_80aaa360(
        point_ptr,
        variant | (slot_word << 8),
        zero_ptr,
        0x14,
    ));
    if handle == 0 {
        return 0;
    }
    // observed: `lwz r4,0x0(r3)` at 0x80AAD5D8: the slot keeps the word the spawner's result
    // points at, not the pointer.
    platform::write_u32(kild.shots_addr() as usize + slot as usize * 4, platform::read_u32(handle as usize));

    // observed: `addi r3,r1,0x10`, the 8 bytes 0x8006A4B0 fills.
    let mut sound = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u8; 8]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        sound.as_mut_ptr() as u32,
        pos.addr,
    );
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(W125_SOUND_80429D60),
        0x1BD,
        sound.as_mut_ptr() as u32,
        0,
    );

    point[0] = if left != 0 {
        pos.x() - ro_f32(F8)
    } else {
        ro_f32(F8) + pos.x()
    };
    point[2] = ro_f32(PARKED_Z);
    call1(W125_FN_80094490, point.as_mut_ptr() as u32);

    kild.set_shot_in_flight(1);
    call2_f64(
        FANM_SET_FRAME,
        ro_f32(ZERO) as f64,
        kild.shot_anim_addr(),
    );
    1
}
