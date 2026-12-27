//! `daEnPuku_c`, the Cheep Cheep, including the spiked one
//! (`pukupuku_toge`).
//!
//! Start at [`construct_puku`] (`classInit`), [`register_puku_states`] (the
//! fifteen `daEnPuku_c::StateID_*` states) and [`build_model_pukupuku`] /
//! [`build_model_pukupuku_toge`] (the two models). Each state has an entry, an execute and an
//! exit function; the steering helpers they share are between `0x80AE7600`
//! and `0x80AE8F40`. The class layout is
//! `layouts/enemies-ag/daEnPuku_c.json`.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{AgOwnerChainNode, CheepCheepPointSource, CheepCheepStage, DActor, DBaseActor, DEn, DaEnPuku, FBase};

/// `daEnPuku_c::StateID_SrcSwim`.
const STATE_ID_SRC_SWIM: usize = 0x80B7_7210;
/// `daEnPuku_c::StateID_HellSrcReturn`.
const STATE_ID_HELL_SRC_RETURN: usize = 0x80B7_7290;
/// `daEnPuku_c::StateID_WaterMove`.
const STATE_ID_WATER_MOVE: usize = 0x80B7_7350;
/// `daEnPuku_c::StateID_LrSwim`.
const STATE_ID_LR_SWIM: usize = 0x80B7_7390;
/// `daEnPuku_c::StateID_LrTurnSwim`.
const STATE_ID_LR_TURN_SWIM: usize = 0x80B7_73D0;
/// `daEnPuku_c::StateID_LrSrcSwim`.
const STATE_ID_LR_SRC_SWIM: usize = 0x80B7_7410;
/// `daEnPuku_c::StateID_EscapeSwim`.
const STATE_ID_ESCAPE_SWIM: usize = 0x80B7_7450;
/// Per-facing x speed pairs, one pair for each speed mode 0..3 (0.5, 0.25, 0.4, 0.15).
const SIDE_SPEED_X: usize = 0x80B3_0F18;
/// Per-facing x speed while returning (0.5 / -0.5).
const RETURN_SPEED_X: usize = 0x80B3_0F48;
/// `f32` 0.0.
const ZERO: usize = 0x80B3_0FD8;
/// `f32` 2.0.
const TWO: usize = 0x80B3_0FE0;
/// `f32` 1.5: low limit of the squash.
const SQUASH_LOW: usize = 0x80B3_0FE4;
/// `f32` 1.0.
const ONE: usize = 0x80B3_0FE8;
/// `f32` 0.25: squash change per frame.
const SQUASH_STEP: usize = 0x80B3_0FF0;
/// `f32` 16.0, kept below the stage ceiling.
const CEILING_INSET: usize = 0x80B3_0FF4;
/// `f32` 0.5.
const HALF: usize = 0x80B3_1010;
/// Constant word of the hit record (0x80357BF4).
const CONTACT_DESC_A: usize = 0x80B3_1048;
/// -1 word of the hit record.
const CONTACT_DESC_NONE: usize = 0x80B3_1050;
/// `f32` 5500.0: z word of the contact record.
const RECORD_Z: usize = 0x80B3_1058;
/// `f32` 9.0: effect y offset, mode 2.
const EFFECT_Y_MODE2: usize = 0x80B3_1080;
/// `f32` 1.2.
const EFFECT_W_DEFAULT: usize = 0x80B3_1084;
/// `f32` 15.6: effect y offset, mode 1.
const EFFECT_Y_MODE1: usize = 0x80B3_1088;
/// `f32` 1.8.
const EFFECT_W_MODE1: usize = 0x80B3_108C;
/// `f32` 10.4: effect y offset, other modes.
const EFFECT_Y_DEFAULT: usize = 0x80B3_1090;
/// `f32` 96.0: contact range.
const NEAR_RANGE: usize = 0x80B3_109C;
/// `f32` 6.0.
const SQUASH_SPEED_Y: usize = 0x80B3_10A0;
/// `f32` 8.0.
const SQUASH_SPEED_X: usize = 0x80B3_10A4;
/// `f32` 0.125: scale decay per frame.
const SQUASH_DECAY: usize = 0x80B3_10A8;
/// Tilt step pair, free ramp (-0.0625 / 0.0625).
const TILT_STEP_FREE: usize = 0x80B3_10B0;
/// Tilt limit pair of TILT_STEP_FREE (-0.25 / 0.25).
const TILT_LIMIT_FREE: usize = 0x80B3_10B8;
/// Tilt step pair, clamped ramp (-0.109375 / 0.109375).
const TILT_STEP_CLAMPED: usize = 0x80B3_10C0;
/// Tilt limit pair of TILT_STEP_CLAMPED (-0.375 / 0.375).
const TILT_LIMIT_CLAMPED: usize = 0x80B3_10C8;
/// Tilt step pair, free ramp, speed modes 1 and 3 (-0.078125 / 0.078125).
const TILT_STEP_FREE_13: usize = 0x80B3_10D0;
/// Tilt limit pair of TILT_STEP_FREE_13 (-0.0625 / 0.0625).
const TILT_LIMIT_FREE_13: usize = 0x80B3_10D8;
/// `f32` 104.0: reach of the water-move check.
const REACH: usize = 0x80B3_10E0;
/// `f32` 13.0.
const SIDE_BAND: usize = 0x80B3_10E8;
/// `f32` 0.75: pursuit velocity scale.
const STEER_SCALE: usize = 0x80B3_10EC;
/// `f32` 0.8.
const PURSUIT_RADIUS: usize = 0x80B3_10F0;
/// `f32` 256.0.
const ATTACK_REACH: usize = 0x80B3_10F4;
/// Per-side x direction (1.0 / -1.0).
const SIDE_DIR_X: usize = 0x80B3_10F8;
/// `f32` 192.0: reach of the rise/descend band.
const BAND_REACH: usize = 0x80B3_1100;
/// `f32` 64.0.
const BIAS_UP: usize = 0x80B3_1108;
/// `f32` -64.0.
const BIAS_DOWN: usize = 0x80B3_110C;
/// `f32` 88.0.
const TURN_BAND: usize = 0x80B3_1110;
/// `f32` 1/256.
const YAW_TO_TURN: usize = 0x80B3_1124;
/// Clip event range passed to dEn_c (2 words).
const CLIP_EVENTS_A: usize = 0x80B3_0F10;
/// Second clip event range.
const CLIP_EVENTS_C: usize = 0x80B3_1094;
/// Vtable of the texture pattern animation.
const ANM_TEX_PAT_VTABLE: usize = 0x8032_9548;
/// The class vtable, stored at +0x60.
const VTABLE: usize = 0x80B6_09E0;
/// Vtable of the body animation.
const ANM_CHR_VTABLE: usize = 0x80B3_30E0;
/// "g3d/pukupuku.brres".
const MODEL_PATH: usize = 0x80B6_0990;
/// "pukupuku".
const MODEL_NAME: usize = 0x80B6_09A4;
/// "swim".
const CLIP_SWIM: usize = 0x80B6_09B0;
/// "g3d/pukupuku_toge.brres".
const TOGE_MODEL_PATH: usize = 0x80B6_09B8;
/// "pukupuku_toge".
const TOGE_MODEL_NAME: usize = 0x80B6_09D0;
use super::common_ag::*;


/// State entry: restore the saved side and restart the `swim` clip at once.
///
/// Sets the pending flag `+0xE9A`, copies the saved facing byte from `+0xEB1`
/// to `+0x348`, restarts the `+0x584` animation with blend `1.0` and zeroes the
/// `+0x5C0` timeline.
///
/// # Original
/// - Ghidra: `FUN_80ae85a0` at `0x80AE85A0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae85a0_FUN_80ae85a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the saved side byte.
///
/// # Side effects
/// Writes `+0xE9A`, `+0x348` and restarts two animations.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - both calls, the copy and the flag are literal.
pub unsafe fn da_en_puku_initialize_state_hell_src_return(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    puku.set_clip_pending(1);
    act.set_facing(puku.saved_side());
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE)) as f64, // 1.0
        puku.anm_chr_addr(),
    );
    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        read_f32(crate::platform::rel(ZERO)) as f64, // 0.0
        puku.anm_tex_pat_addr(),
        0,
    );
}

/// State entry: reset the movement triple and clear the pending clip flag.
///
/// Calls [`set_mode_speed`] with `slot = 0` (primary speed triple) and clears
/// `+0xE9A`.
///
/// # Original
/// - Ghidra: `FUN_80ae8ca0` at `0x80AE8CA0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8ca0_FUN_80ae8ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor to reset.
///
/// # Side effects
/// Writes the three speeds and the pending word.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - two statements, both literal.
pub unsafe fn da_en_puku_initialize_state_lr_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    set_mode_speed(actor, 0);
    puku.set_clip_pending(0);
}

/// State entry: restart the `+0x584` animation with blend `2.0` and arm the
/// four-second cooldown at `+0xEC4` (`0xB4` frames).
///
/// # Original
/// - Ghidra: `FUN_80ae8ef0` at `0x80AE8EF0` (64 bytes)
/// - Extent: `stwu` prologue at `0x80AE8EF0` to the final `blr` at
///   `0x80AE8F2C`, 64 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8ef0_FUN_80ae8ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the animation holder.
///
/// # Side effects
/// Restarts one animation and writes `+0xEC4`.
///
/// # Safety
/// The animation holder must be live.
///
/// # Confidence
/// high - the blend constant `0x80B30FE0` (2.0) and `0xB4` are literal.
pub unsafe fn da_en_puku_initialize_state_lr_src_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(TWO)) as f64, // 2.0
        puku.anm_chr_addr(),
    );
    puku.set_escape_cooldown(0xB4);
}

/// Per-frame water-move step: aim, advance the base position, refresh the
/// latches and advance the model.
///
/// The normalised velocity triple at `+0xE8` is blended into the yaw with
/// [`blend_yaw_toward`] at rate `0x200`; the base update `0x800955F0` runs, then
/// the clip latches [`clip_latch_a`], the spin arming [`arm_spin`], the
/// ceiling clamp [`clamp_to_ceiling`], the matrix virtual slot `+0x1C` on `+0x544`
/// and finally the shared timer step `0x80AE6560`.
///
/// # Original
/// - Ghidra: `FUN_80ae90c0` at `0x80AE90C0` (152 bytes)
/// - Extent: `stwu` prologue at `0x80AE90C0` to the final `blr` at
///   `0x80AE9154` (the `bcctr` at `0x80AE9138` is an in-body virtual call),
///   152 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae90c0_FUN_80ae90c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor in the water-move state.
///
/// # Side effects
/// Updates the yaw, position, speeds and the model transform.
///
/// # Safety
/// `actor` and its model holder must be live.
///
/// # Confidence
/// medium - every call is explicit; `0x80AE6560`'s export is a
/// `halt_baddata` stub, so it is invoked by address as the original does.
pub unsafe fn da_en_puku_execute_state_escape_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let body = DBaseActor::at(actor);
    let mut direction = crate::platform::GuestLocal::new( [
        body.speed().x().to_bits(),
        body.speed().y().to_bits(),
        platform::read_u32(crate::platform::rel(ZERO)),
    ]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, direction.as_mut_ptr() as usize, 0x200));
    call1(D_EN_POS_MOVE, actor as u32);
    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || clip_latch_a(actor));
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || arm_spin(actor));
    clamp_to_ceiling(actor);

    let holder = puku.model_addr() as usize;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    // unknown: 0x80AE6560 (88 bytes) is a `halt_baddata` export; the original
    // calls it last for its `+0xE60` timer side effect.
    call1(crate::platform::rel(0x80AE_6560), actor as u32);
}

/// `daEnPuku_c` tilt ramp: steps `+0xEC` toward per-mode limits and commits it.
///
/// Runs only every eighth frame (`0x8042A200 & 7`). `+0xEA7` selects the free
/// ramp (mode 1/3 uses the `0x80B310D0`/`0x80B310D8` pair, every other mode
/// `0x80B310B0`/`0x80B310B8`) or the clamped ramp (`0x80B310C0` steps with
/// `0x80B310C8` limits). The phase byte `+0xEAF` advances on every exact hit.
/// When the pending word `+0xE9E` and `+0xEA7` are both clear the tilt resets
/// to zero. The final block normalises `(+0xE8, +0xEC, 0)` and blends the yaw,
/// and the `+0xE7C`/`+0xE80` pair re-anchors `+0xB0` from the table returned by
/// `0x80162590` at `+2000`.
///
/// # Original
/// - Ghidra: `FUN_80ae7f10` at `0x80AE7F10` (524 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7f10_FUN_80ae7f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes the tilt, the phase byte, `+0xB0` and the yaw.
///
/// # Safety
/// The actor and its animation holder `+0x544` must be live.
///
/// # Confidence
/// medium - every table index, clamp and call is literal; the `+2000` element
/// and the `+0xE7C`/`+0xE80` gate are inferred to be a height table.
pub unsafe fn da_en_puku_execute_state_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let body = DBaseActor::at(actor);
    let zero = read_f32(crate::platform::rel(ZERO)); // 0.0
    if (platform::read_u32(FRAME_COUNTER) & 7) == 0 {
        let phase = puku.tilt_phase();
        let index = (phase & 1) as usize;
        if puku.ramp_free() == 0 {
            let mode = puku.speed_mode();
            let (step, limit) = if mode == 1 || mode == 3 {
                (crate::platform::rel(TILT_STEP_FREE_13), crate::platform::rel(TILT_LIMIT_FREE_13))
            } else {
                (crate::platform::rel(TILT_STEP_FREE), crate::platform::rel(TILT_LIMIT_FREE))
            };
            let value = body.speed().y() + read_f32(step + index * 4);
            body.speed().set_y(value);
            if value == read_f32(limit + index * 4) {
                puku.set_tilt_phase(phase.wrapping_add(1));
            }
        } else {
            let value = body.speed().y() + read_f32(crate::platform::rel(TILT_STEP_CLAMPED) + index * 4);
            body.speed().set_y(value);
            let limit = read_f32(crate::platform::rel(TILT_LIMIT_CLAMPED) + index * 4);
            if phase & 1 == 0 {
                if value <= limit {
                    body.speed().set_y(limit);
                    puku.set_tilt_phase(phase.wrapping_add(1));
                }
            } else if limit <= value {
                body.speed().set_y(limit);
                puku.set_tilt_phase(phase.wrapping_add(1));
            }
        }
    }

    if puku.unk_e9e() == 0 && puku.ramp_free() == 0 {
        body.speed().set_y(zero);
    }

    if puku.steer_phase() == 0 {
        let mut direction = crate::platform::GuestLocal::new( [
            body.speed().x(),
            body.speed().y(),
            zero,
        ]);
        call1(0x8017_0A00, direction.as_mut_ptr() as u32);
        platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, direction.as_mut_ptr() as usize, 0x100));
        platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || arm_spin(actor));
    }

    if puku.unk_e7c() != 0 && puku.unk_e80() != 0 {
        body.speed().set_y(zero);
        let table = call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
        if table != 0 {
            let index = puku.height_index() as usize;
            // observed: the export adds 2000 (0x7D0) to the scaled index.
            body.pos().set_y(f32::from_bits(platform::read_u32(table + index * 4 + 2000)));
        }
    }

    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    call1(
        vmethod(puku.model_addr() as usize, 0, 0x1C),
        puku.model_addr(),
    );
    effect_timer_tick(actor);
}

/// `daEnPuku_c` facing step: chooses the side from the contact offset and
/// enters `WaterMove`.
///
/// The contact query fills `(x, y)`. Both must be inside the `88.0`/`96.0`
/// band (`0x80B31110`/`0x80B3109C`) before the side is taken from the sign of
/// `x` and the state changes to the `StateID_WaterMove` record at `0x80B77350`.
///
/// # Original
/// - Ghidra: `FUN_80ae8a10` at `0x80AE8A10` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8a10_FUN_80ae8a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0x348` and may change state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable and the contact query must be valid.
///
/// # Confidence
/// medium - the two thresholds, the sign test and the state word are literal;
/// the export converts both booleans through the `2^52` magic before testing
/// them against zero, which is the compiler's plain "flag != 0".
pub unsafe fn da_en_puku_execute_state_water_wait(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let mut probe = crate::platform::GuestLocal::new( [0f32; 2]);
    call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, probe.as_mut_ptr() as u32);
    let near = probe[0] <= read_f32(crate::platform::rel(TURN_BAND)) // 88.0
        && probe[1] <= read_f32(crate::platform::rel(NEAR_RANGE)); // 96.0
    if near {
        act.set_facing((probe[0] >= read_f32(crate::platform::rel(ZERO))) as u8);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_WATER_MOVE as u32),
        );
    }
    call1(
        vmethod(puku.model_addr() as usize, 0, 0x1C),
        puku.model_addr(),
    );
    effect_timer_tick(actor);
}

/// `daEnPuku_c` clamped tilt step with the motion commit.
///
/// The clamped ramp at `0x80B310C0`/`0x80B310C8` runs every eighth frame, then
/// `(+0xE8, +0xEC, 0)` is normalised, the yaw is blended at `0x100`, and the
/// motion, spin arm, ceiling clamp, player latch and holder tick follow.
///
/// # Original
/// - Ghidra: `FUN_80ae8b80` at `0x80AE8B80` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8b80_FUN_80ae8b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes the tilt and the yaw, then forwards to five module helpers.
///
/// # Safety
/// The actor and its holder must be live.
///
/// # Confidence
/// medium - the ramp and every call are literal; `0x8006CD90`'s role is not
/// named by the export and is kept as a distinct engine step.
pub unsafe fn da_en_puku_execute_state_water_move(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let body = DBaseActor::at(actor);
    let zero = read_f32(crate::platform::rel(ZERO)); // 0.0
    if (platform::read_u32(FRAME_COUNTER) & 7) == 0 {
        let phase = puku.tilt_phase();
        let index = (phase & 1) as usize;
        let value = body.speed().y() + read_f32(crate::platform::rel(TILT_STEP_CLAMPED) + index * 4);
        body.speed().set_y(value);
        let limit = read_f32(crate::platform::rel(TILT_LIMIT_CLAMPED) + index * 4);
        // observed: the turn-around stores `f1` (the stepped value) again, not
        // the limit - `0x80AE8BE8`/`0x80AE8C0C` are `stfs f1,+0xEC` after the
        // value was already committed at `0x80AE8BC8`; only the phase advances.
        if phase & 1 == 0 {
            if value <= limit {
                body.speed().set_y(value);
                puku.set_tilt_phase(phase.wrapping_add(1));
            }
        } else if limit <= value {
            body.speed().set_y(value);
            puku.set_tilt_phase(phase.wrapping_add(1));
        }
    }

    let mut direction = crate::platform::GuestLocal::at_frame(8, [body.speed().x(), body.speed().y(), zero]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, direction.as_mut_ptr() as usize, 0x100));
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || clip_latch_a(actor));
    clamp_to_ceiling(actor);
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || arm_spin(actor));
    call1(
        vmethod(puku.model_addr() as usize, 0, 0x1C),
        puku.model_addr(),
    );
    effect_timer_tick(actor);
}

/// `daEnPuku_c` edge/attack step: switches to `LrTurnSwim` or `LrSrcSwim`.
///
/// The x window comes from `+0x618..+0x620`: on side 0 the actor must be
/// beyond `+0x620 + +0x61C`, on side 1 beyond `+0x620 + +0x618`. In mode 2 a
/// live contact plus a failed damage-mask test selects `LrSrcSwim`
/// (`0x80B77410`); otherwise the window hit selects `LrTurnSwim`
/// (`0x80B773D0`).
///
/// # Original
/// - Ghidra: `FUN_80ae8cf0` at `0x80AE8CF0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8cf0_FUN_80ae8cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// May change state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable, the contact query and the player table must be valid.
///
/// # Confidence
/// medium - the window arithmetic and the three state words are literal; the
/// `+0x618..+0x620` triple is described by its use only.
pub unsafe fn da_en_puku_execute_state_lr_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_EN_POS_MOVE, actor as u32);
    let side = act.facing();
    let beyond = if side == 0 {
        puku.anchor_x() + puku.unk_61c() < body.pos().x()
    } else {
        body.pos().x() < puku.anchor_x() + puku.unk_618()
    };

    if puku.unk_e84() == 2 && platform::in_frame(crate::platform::rel(0x80AE_7A50u32), || contact_within_96(actor)) != 0 {
        if platform::in_frame(crate::platform::rel(0x80AE_7E90u32), || player_damage_mask_hit(actor, platform::read_u8(actor + DActor::OFFSET_UNK_354 + 1) as u32)) == 0 {
            call2(vmethod(actor, 0x60, 0xD4), actor as u32, crate::platform::rel(STATE_ID_LR_SRC_SWIM as u32));
        }
    } else if beyond {
        call2(vmethod(actor, 0x60, 0xD4), actor as u32, crate::platform::rel(STATE_ID_LR_TURN_SWIM as u32));
    }

    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || arm_spin(actor));
    call1(
        vmethod(puku.model_addr() as usize, 0, 0x1C),
        puku.model_addr(),
    );
    effect_timer_tick(actor);
}

/// `daEnPuku_c` escape/damage step: switches to `EscapeSwim` or `HellSrcRetur`.
///
/// The countdown `+0xEC4` is decremented, the clip latch [`clip_latch_a`] runs
/// and the damage-mask test decides between `EscapeSwim` (`0x80B77450`) and,
/// when a contact is within `0x80B310F0` and `0x80B310F4` allows it,
/// `HellSrcRetur` (`0x80B77290`).
///
/// # Original
/// - Ghidra: `FUN_80ae8f40` at `0x80AE8F40` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8f40_FUN_80ae8f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Decrements `+0xEC4` and may change state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable, the contact query and the player table must be valid.
///
/// # Confidence
/// medium - the two thresholds and every branch are literal; the export passes
/// a third argument to `FUN_80ae7e00` that the callee ignores.
pub unsafe fn da_en_puku_execute_state_lr_src_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let timer = puku.escape_cooldown();
    if timer != 0 {
        puku.set_escape_cooldown(timer - 1);
    }

    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || clip_latch_a(actor));
    // the `changeState` slot is looked up before the tests below.
    let switch_state = vmethod(actor, 0x60, 0xD4);
    if platform::in_frame(crate::platform::rel(0x80AE_7E90u32), || player_damage_mask_hit(actor, platform::read_u8(actor + DActor::OFFSET_UNK_354 + 1) as u32)) != 0 {
        call2(switch_state, actor as u32, crate::platform::rel(STATE_ID_ESCAPE_SWIM as u32));
    } else {
        // observed: `mr r4,r3` keeps 0x80AE7CA0's contact for 0x80AE7E00.
        let target = platform::in_frame(crate::platform::rel(0x80AE_7CA0u32), || pursue_contact(read_f32(crate::platform::rel(PURSUIT_RADIUS)) as f64, actor));
        if target == 0 {
            call2(switch_state, actor as u32, crate::platform::rel(STATE_ID_ESCAPE_SWIM as u32));
        } else if puku.escape_cooldown() == 0
            && platform::in_frame(crate::platform::rel(0x80AE_7E00u32), || contact_farther_than(read_f32(crate::platform::rel(ATTACK_REACH)) as f64, actor, target))
        {
            call2(switch_state, actor as u32, crate::platform::rel(STATE_ID_HELL_SRC_RETURN as u32));
        }
    }

    clamp_to_ceiling(actor);
    call1(
        vmethod(puku.model_addr() as usize, 0, 0x1C),
        puku.model_addr(),
    );
    effect_timer_tick(actor);
}

/// `daEnPuku_c` water-move step: chase the contact, then hold the water band.
///
/// The contact query `0x80064740` decides the branch. Without a contact the
/// phase `+0xEAE` is forced to `2` (the return phase) and the speeds are
/// cleared through the per-side table `0x80B30F18`. With a contact, phase `0`
/// idles, phase `1` steers toward it (the normalised `contact - position`
/// vector is scaled by `0.75`) and phase `2` blends the yaw through
/// [`blend_yaw_from_speed`] and drops back to phase `0` once the blend moved.
///
/// The steering step also snaps to phase `2` when the contact is within `2.0`
/// of the actor, and when the actor leaves the `13.0` band on its own side.
/// Finally the `13.0`/`96.0` band with the `104.0` reach
/// ([`contact_in_band`]) enters phase `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae8140` at `0x80AE8140` (716 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8140_FUN_80ae8140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0xEAE`/`+0xEAF`, the speed triple `+0xE8..+0xF0`, the `+0xE5C`
/// cooldown, the position through `0x8006CD40` and the model holder `+0x544`.
///
/// # Safety
/// The actor, its class vtable and the holder at `+0x544` must be live.
///
/// # Confidence
/// medium - every call, table and branch is literal; `+0xEAE` is a three-valued
/// phase (0 = idle, 1 = contact, 2 = return) inferred from its transitions only.
pub unsafe fn da_en_puku_execute_state_src_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let zero = read_f32(crate::platform::rel(ZERO)); // 0.0
    let side = act.facing() as usize;

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;

    let mut no_contact = false;
    if contact == 0 {
        let phase = puku.steer_phase();
        if phase != 0 {
            if phase != 2 {
                body.speed().set_y(zero);
                body.speed().set_x(f32::from_bits(crate::game::layouts::AgTblSideSpeedX::at(crate::platform::rel(SIDE_SPEED_X)).item_0((side) as usize)));
                body.speed().set_z(zero);
                puku.set_tilt_phase(0);
            }
            puku.set_steer_phase(2);
        }
        no_contact = true;
    }

    let mut steered = false;
    if puku.steer_phase() != 0 {
        if puku.steer_phase() != 2 {
            let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
            call2(D_BASE_ACTOR_GET_CENTER_POS, world.as_mut_ptr() as u32, contact as u32);

            let mut delta = crate::platform::GuestLocal::new( [
                world[0] - body.pos().x(),
                world[1] - body.pos().y(),
                world[2] - body.pos().z(),
            ]);
            platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, delta.as_mut_ptr() as usize, 0x100));
            delta[2] = zero;
            call1(0x8017_0A00, delta.as_mut_ptr() as u32);

            let scale = read_f32(crate::platform::rel(STEER_SCALE)); // 0.75
            body.speed().set_x(delta[0] * scale);
            body.speed().set_y(delta[1] * scale);
            body.speed().set_z(zero);
            call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

            let snap = read_f32(crate::platform::rel(TWO)); // 2.0
            if (world[0] - body.pos().x()).abs() < snap
                && (world[1] - body.pos().y()).abs() < snap
            {
                puku.set_cooldown(8);
                puku.set_steer_phase(2);
            }
            clamp_to_ceiling(actor);

            let band = read_f32(crate::platform::rel(SIDE_BAND)); // 13.0
            if side == 0 {
                if world[0] <= body.pos().x() + band {
                    puku.set_steer_phase(2);
                }
            } else if body.pos().x() - band < world[0] {
                puku.set_steer_phase(2);
            }

            if puku.steer_phase() == 2 {
                body.speed().set_y(zero);
                body.speed().set_x(f32::from_bits(crate::game::layouts::AgTblSideSpeedX::at(crate::platform::rel(SIDE_SPEED_X)).item_0((side) as usize)));
                body.speed().set_z(zero);
                puku.set_tilt_phase(0);
            }

            call1(
                vmethod(puku.model_addr() as usize, 0, 0x1C),
                puku.model_addr(),
            );
            steered = true;
        } else if platform::in_frame(crate::platform::rel(0x80AE_79E0u32), || blend_yaw_from_speed(actor)) != 0 {
            puku.set_steer_phase(0);
        }
    }

    if !steered && !no_contact {
        let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(SIDE_BAND)), read_f32(crate::platform::rel(NEAR_RANGE))]); // 13.0, 96.0
        if platform::in_frame(crate::platform::rel(0x80AE_78A0u32), || contact_in_band(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(REACH))) != 0 {
            puku.set_steer_phase(1);
        }
    }
    if !steered {
        platform::in_frame(crate::platform::rel(0x80AE_7F10u32), || da_en_puku_execute_state_swim(actor));
        clamp_to_ceiling(actor);
    }
    effect_timer_tick(actor);
}

/// `daEnPuku_c` attack/escape step: runs only while the `+0xEC0` latch is
/// clear.
///
/// Both countdowns `+0xEC0` and `+0xEC4` are decremented first. While `+0xEC0`
/// is non-zero the body just ticks the shared motion step [`squash_ramp_step`].
/// When it reaches zero the `+0x584` clip restarts with blend `2.0`, the
/// damage-mask test [`player_damage_mask_hit`] or a failed 0.8-speed pursuit
/// ([`pursue_contact`]) enters `EscapeSwim` (`0x80B77450`), and otherwise a
/// contact beyond `256.0` ([`contact_farther_than`]) with `+0xEC4` expired enters
/// `HellSrcRetur` (`0x80B77290`).
///
/// # Original
/// - Ghidra: `FUN_80ae8440` at `0x80AE8440` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8440_FUN_80ae8440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Decrements two countdowns, restarts one clip, may change state through
/// virtual slot `+0xD4` and ticks the motion and holder steps.
///
/// # Safety
/// The actor vtable, the `+0x544` holder and the contact query must be valid.
///
/// # Confidence
/// medium - the sequence is literal; the export passes a third word
/// (`iVar1`) to `FUN_80ae7e00` that the reconstructed callee does not use, so
/// it is dropped here (the callee only reads `f1` and `r4`).
pub unsafe fn da_en_puku_execute_state_hell_src_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let latch = puku.attack_latch();
    if latch != 0 {
        puku.set_attack_latch(latch - 1);
    }
    let cooldown = puku.escape_cooldown();
    if cooldown != 0 {
        puku.set_escape_cooldown(cooldown - 1);
    }

    if puku.attack_latch() == 0 {
        call2_f64(
            BANM_SET_RATE,
            read_f32(crate::platform::rel(TWO)) as f64, // 2.0
            puku.anm_chr_addr(),
        );
        platform::in_frame(crate::platform::rel(0x80AE_7BF0u32), || squash_decay(actor));
        platform::in_frame(crate::platform::rel(0x80AE_7240u32), || clip_latch_a(actor));

        if platform::in_frame(crate::platform::rel(0x80AE_7E90u32), || player_damage_mask_hit(actor, platform::read_u8(actor + DActor::OFFSET_UNK_354 + 1) as u32)) != 0 {
            switch_state(actor, crate::platform::rel(STATE_ID_ESCAPE_SWIM)); // StateID_EscapeSwim
        } else {
            // observed: `mr r4,r3` keeps 0x80AE7CA0's contact for 0x80AE7E00.
            let target = platform::in_frame(crate::platform::rel(0x80AE_7CA0u32), || pursue_contact(read_f32(crate::platform::rel(PURSUIT_RADIUS)) as f64, actor));
            if target == 0 {
                // 0.8: the pursuit step found no contact.
                switch_state(actor, crate::platform::rel(STATE_ID_ESCAPE_SWIM)); // StateID_EscapeSwim
            } else if puku.escape_cooldown() == 0
                && platform::in_frame(crate::platform::rel(0x80AE_7E00u32), || contact_farther_than(read_f32(crate::platform::rel(ATTACK_REACH)) as f64, actor, target))
            {
                switch_state(actor, crate::platform::rel(STATE_ID_HELL_SRC_RETURN)); // StateID_HellSrcRetur
            }
        }

        clamp_to_ceiling(actor);
        call1(
            vmethod(puku.model_addr() as usize, 0, 0x1C),
            puku.model_addr(),
        );
        effect_timer_tick(actor);
    } else {
        squash_ramp_step(actor);
    }
}

/// `daEnPuku_c` turnaround step: counts the three "motion finished" conditions
/// and enters `SrcSwim` or `LrSwim` when all three hold.
///
/// The three tests are: the pending word `+0xE9A` still clear, the per-side
/// x direction from `0x80B310F8` blended by [`blend_yaw_toward`] with rate `0x100`,
/// and the clip latch [`squash_decay`]. On completion the speeds are reset
/// through `0x80B30F18`, `+0xE6C` is cleared, and `+0xE68 == 1` selects
/// `SrcSwim` (`0x80B77210`) while anything else selects `LrSwim`
/// (`0x80B77390`) and re-anchors `+0x620` at the current x.
///
/// # Original
/// - Ghidra: `FUN_80ae8610` at `0x80AE8610` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8610_FUN_80ae8610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0xE6C`, `+0x620` and may change state through
/// virtual slot `+0xD4`; ticks the holder and the shared timer step.
///
/// # Safety
/// The actor vtable and the `+0x544` holder must be live.
///
/// # Confidence
/// high - the three-way counter, both tables and both state words are literal.
pub unsafe fn da_en_puku_execute_state_hell_src_return(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || clip_latch_a(actor));

    let side = puku.saved_side() as usize;
    let mut done = (puku.clip_pending() == 0) as u8;

    let mut direction = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(SIDE_DIR_X) + side * 4), // 1.0 or -1.0
        read_f32(crate::platform::rel(ZERO)),            // 0.0
        read_f32(crate::platform::rel(ZERO)),            // 0.0
    ]);
    if platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, direction.as_mut_ptr() as usize, 0x100)) != 0 {
        done += 1;
    }
    if platform::in_frame(crate::platform::rel(0x80AE_7BF0u32), || squash_decay(actor)) != 0 {
        done += 1;
    }

    if done == 3 {
        let face = act.facing() as usize;
        body.speed().set_x(f32::from_bits(crate::game::layouts::AgTblSideSpeedX::at(crate::platform::rel(SIDE_SPEED_X)).item_0((face) as usize)));
        body.speed().set_y(read_f32(crate::platform::rel(ZERO)));
        body.speed().set_z(read_f32(crate::platform::rel(ZERO)));
        puku.set_speed_mode(0);

        if puku.unk_e68() == 1 {
            switch_state(actor, crate::platform::rel(STATE_ID_SRC_SWIM)); // StateID_SrcSwim
        } else {
            switch_state(actor, crate::platform::rel(STATE_ID_LR_SWIM)); // StateID_LrSwim
            puku.set_anchor_x(body.pos().x());
        }
    }

    call1(
        vmethod(puku.model_addr() as usize, 0, 0x1C),
        puku.model_addr(),
    );
    effect_timer_tick(actor);
}

/// `daEnPuku_c` rise/descend step: steers toward the contact with a `64.0`
/// vertical bias and keeps the `13.0`/`64.0` band with the `192.0` reach.
///
/// This is the sibling of [`da_en_puku_execute_state_src_swim`]: the same `+0xEAE` phase machine,
/// but the pursuit vector is `(contact.x - x, contact.y - y + 64.0, 0)` when
/// the actor already sits above the contact and `... - 64.0` when it does not.
/// The blended speed is scaled by `0.5` (`0x80B31010`) and the side table
/// `0x80B30F48` supplies the `0.5` return speed.
///
/// # Original
/// - Ghidra: `FUN_80ae8780` at `0x80AE8780` (620 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8780_FUN_80ae8780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes the phase, the speed triple, the `+0xE5C` cooldown, the position and
/// the model holder; ends with the shared timer step.
///
/// # Safety
/// The actor, its vtable and the `+0x544` holder must be live.
///
/// # Confidence
/// medium - every call and constant is literal; the `+0xEAE` phase meaning and
/// the `64.0` vertical bias are inferred from the arithmetic.
pub unsafe fn da_en_puku_execute_state_reverse_src_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let zero = read_f32(crate::platform::rel(ZERO)); // 0.0
    let side = act.facing() as usize;

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;

    let mut no_contact = false;
    if contact == 0 {
        let phase = puku.steer_phase();
        if phase != 0 {
            if phase != 2 {
                puku.set_cooldown(8);
                body.speed().set_x(f32::from_bits(crate::game::layouts::AgTblReturnSpeedX::at(crate::platform::rel(RETURN_SPEED_X)).item_0((side) as usize)));
                body.speed().set_y(zero);
                body.speed().set_z(zero);
                puku.set_tilt_phase(0);
            }
            puku.set_steer_phase(2);
        }
        no_contact = true;
    }

    let mut steered = false;
    if puku.steer_phase() != 0 {
        if puku.steer_phase() != 2 {
            let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
            call2(D_BASE_ACTOR_GET_CENTER_POS, world.as_mut_ptr() as u32, contact as u32);

            // The vertical leg targets `contact + 64.0` when the actor sits at or
            // above the contact, and `contact - 64.0` when it sits below it.
            let above = body.pos().y() - world[1];
            let bias = if 0.0 <= above {
                read_f32(crate::platform::rel(BIAS_UP)) // 64.0
            } else {
                read_f32(crate::platform::rel(BIAS_DOWN)) // -64.0
            };
            let vertical = bias - above;

            let mut delta = crate::platform::GuestLocal::new( [world[0] - body.pos().x(), vertical, zero]);
            platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, delta.as_mut_ptr() as usize, 0x100));
            call1(0x8017_0A00, delta.as_mut_ptr() as u32);

            let scale = read_f32(crate::platform::rel(HALF)); // 0.5
            body.speed().set_x(delta[0] * scale);
            body.speed().set_y(delta[1] * scale);
            body.speed().set_z(zero);
            call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

            let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(SIDE_BAND)), read_f32(crate::platform::rel(BIAS_UP))]); // 13.0, 64.0
            if platform::in_frame(crate::platform::rel(0x80AE_78A0u32), || contact_in_band(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(BAND_REACH))) == 0 {
                puku.set_steer_phase(2);
                puku.set_cooldown(8);
                body.speed().set_x(f32::from_bits(crate::game::layouts::AgTblReturnSpeedX::at(crate::platform::rel(RETURN_SPEED_X)).item_0((side) as usize)));
                body.speed().set_y(zero);
                body.speed().set_z(zero);
                puku.set_tilt_phase(0);
            }

            call1(
                vmethod(puku.model_addr() as usize, 0, 0x1C),
                puku.model_addr(),
            );
            steered = true;
        } else if platform::in_frame(crate::platform::rel(0x80AE_79E0u32), || blend_yaw_from_speed(actor)) != 0 {
            puku.set_steer_phase(0);
        }
    }

    if !steered && !no_contact {
        let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(SIDE_BAND)), read_f32(crate::platform::rel(BIAS_UP))]); // 13.0, 64.0
        if platform::in_frame(crate::platform::rel(0x80AE_78A0u32), || contact_in_band(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(BAND_REACH))) != 0 {
            puku.set_steer_phase(1);
        }
    }
    if !steered {
        platform::in_frame(crate::platform::rel(0x80AE_7F10u32), || da_en_puku_execute_state_swim(actor));
    }
    clamp_to_ceiling(actor);
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || arm_spin(actor));
    effect_timer_tick(actor);
}

/// `daEnPuku_c` turn-swim step: sets the x speed from the cosine of the
/// `+0x102` yaw and enters `LrSwim` when the turn latch fires.
///
/// The yaw halfword is scaled by `0.00390625` (`0x80B31124`), passed through
/// the cosine helper `0x80237BD0` and multiplied by `0.5` (`0x80B31010`).
///
/// # Original
/// - Ghidra: `FUN_80ae8e40` at `0x80AE8E40` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8e40_FUN_80ae8e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0xE8`, may change state through virtual slot `+0xD4`, then ticks
/// the motion step, the spin arm, the holder and the shared timer.
///
/// # Safety
/// The actor vtable and the `+0x544` holder must be live.
///
/// # Confidence
/// medium - the arithmetic, the helper and the state word are literal; the
/// export wraps the short-to-double conversion in paired-single (`GQR3`)
/// noise and then multiplies the raw halfword, which is what is reproduced.
pub unsafe fn da_en_puku_execute_state_lr_turn_swim(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let body = DBaseActor::at(actor);
    if platform::in_frame(crate::platform::rel(0x80AE_72B0u32), || clip_latch_b(actor)) != 0 {
        switch_state(actor, crate::platform::rel(STATE_ID_LR_SWIM)); // StateID_LrSwim
    }

    // `psq_l` through GQR3 (u16), then two `fmuls`.
    let angle = (body.angle().y() as u16) as f64;
    let cosine = call1_f64_ret_f64(
        MATH_SIN_F_IDX,
        platform::fmuls(read_f32(crate::platform::rel(YAW_TO_TURN)) as f64, angle) as f64,
    );
    body
        .speed()
        .set_x(platform::fmuls(read_f32(crate::platform::rel(HALF)) as f64, cosine));

    call1(D_EN_POS_MOVE, actor as u32);
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || arm_spin(actor));
    call1(
        vmethod(puku.model_addr() as usize, 0, 0x1C),
        puku.model_addr(),
    );
    effect_timer_tick(actor);
}


/// Registers the fifteen `daEnPuku_c` (Cheep Cheep) states.
///
/// States in link order: `Swim`, `SrcSwim`, `HellSrcSwim`, `HellSrcRetur`,
/// `ReverseSrcSw`, `WaterWait`, `WaterMove`, `LrSwim`, `LrTurnSwim`,
/// `LrSrcSwim`, `EscapeSwim`, `DieFall`, `DieOther`, `EatOut`, `Ice`.
/// The last four use the death vtable `0x80B61068` and callback `0x80AEA590`,
/// and each carries an extra callback word.
///
/// # Original
/// - Ghidra: `FUN_80ae9990` at `0x80AE9990` (2,968 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae9990_FUN_80ae9990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates fifteen `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - fifteen distinct `daEnPuku_c::StateID_*` strings.
pub unsafe fn register_puku_states() {
    register_state(
        crate::platform::rel(0x80B7_71C0),
        crate::platform::rel(0x80B7_71D0),
        crate::platform::rel(0x80B6_0E94), // s__daEnPuku_c__StateID_Swim_ + 1
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0C78),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7200),
        crate::platform::rel(STATE_ID_SRC_SWIM),
        crate::platform::rel(0x80B6_0EB0), // StateID_SrcSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0C9C),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7240),
        crate::platform::rel(0x80B7_7250),
        crate::platform::rel(0x80B6_0ED0), // StateID_HellSrcSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0CC0),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7280),
        crate::platform::rel(STATE_ID_HELL_SRC_RETURN),
        crate::platform::rel(0x80B6_0EF0), // StateID_HellSrcRetur (truncated)
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0CE4),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_72C0),
        crate::platform::rel(0x80B7_72D0),
        crate::platform::rel(0x80B6_0F14), // StateID_ReverseSrcSw (truncated)
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D08),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7300),
        crate::platform::rel(0x80B7_7310),
        crate::platform::rel(0x80B6_0F38), // StateID_WaterWait
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D2C),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7340),
        crate::platform::rel(STATE_ID_WATER_MOVE),
        crate::platform::rel(0x80B6_0F58), // StateID_WaterMove
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D50),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7380),
        crate::platform::rel(STATE_ID_LR_SWIM),
        crate::platform::rel(0x80B6_0F78), // StateID_LrSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D74),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_73C0),
        crate::platform::rel(STATE_ID_LR_TURN_SWIM),
        crate::platform::rel(0x80B6_0F94), // StateID_LrTurnSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D98),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7400),
        crate::platform::rel(STATE_ID_LR_SRC_SWIM),
        crate::platform::rel(0x80B6_0FB4), // StateID_LrSrcSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0DBC),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7440),
        crate::platform::rel(STATE_ID_ESCAPE_SWIM),
        crate::platform::rel(0x80B6_0FD4), // StateID_EscapeSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0DE0),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7480),
        crate::platform::rel(0x80B7_748C),
        crate::platform::rel(0x80B6_0FF4), // StateID_DieFall
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E04),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A620))),
    );
    register_state(
        crate::platform::rel(0x80B7_74C0),
        crate::platform::rel(0x80B7_74CC),
        crate::platform::rel(0x80B6_1010), // StateID_DieOther
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E28),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A610))),
    );
    register_state(
        crate::platform::rel(0x80B7_7500),
        crate::platform::rel(0x80B7_750C),
        crate::platform::rel(0x80B6_1030), // StateID_EatOut
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E4C),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A600))),
    );
    register_state(
        crate::platform::rel(0x80B7_7540),
        crate::platform::rel(0x80B7_754C),
        crate::platform::rel(0x80B6_1050), // StateID_Ice
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E70),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A5F0))),
    );
}

/// Allocating constructor of the 0xEC8-byte `pukupuku` actor.
///
/// Allocates `0xEC8` bytes, runs the base constructor, installs the class
/// vtable `0x80B609E0`, then initialises the model block (`+0x524`), the
/// matrix (`+0x544`), the first animation holder (`+0x584`, vtable
/// `0x80B330E0`), the two holder callbacks at `+0x5C0`/`+0x5C4`, and the
/// sub-object at `+0x5CC`. `+0x5C0` is written twice on purpose: first with
/// `0x803295D8`, then with `0x80329548` after the `+0x5CC` initialiser, which
/// is the class's "armed" state.
///
/// # Original
/// - Ghidra: `FUN_80ae5980` at `0x80AE5980` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5980_FUN_80ae5980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory and writes the whole construction skeleton.
///
/// # Safety
/// Must run with the REL image mapped at the synthetic base.
///
/// # Confidence
/// high - every store and call is literal; only the base constructor's
/// implicit `this` argument had to be restored (Ghidra prints none).
pub unsafe fn construct_puku() -> usize {
    let actor = call1(F_BASE_NW, 0xEC8) as usize;
    let puku = DaEnPuku::at(actor);
    if actor == 0 {
        return 0;
    }

    // inferred: the export prints no argument, but the fresh block is live in r3.
    call1(D_EN_CT, actor as u32);
    platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE) as u32);
    call1(D_HEAP_ALLOCATOR_CT, puku.heap_allocator_addr()); // model holder
    platform::write_u32(puku.res_file_addr() as usize, 0);
    call1(MDL_CT, puku.model_addr()); // matrix
    call1(FANM_CT, puku.anm_chr_addr()); // animation holder
    platform::write_u32(puku.anm_chr_addr() as usize, crate::platform::rel(ANM_CHR_VTABLE as u32));
    puku.set_anm_res(0);
    platform::write_u32(puku.anm_tex_pat_addr() as usize, ANM_BASE_VTABLE as u32);
    puku.set_unk_5c4(0);
    puku.set_unk_5c8(0);
    call1(M_ALLOCATOR_CT, puku.anm_allocator().addr); // sub-object
    platform::write_u32(puku.anm_tex_pat_addr() as usize, ANM_TEX_PAT_VTABLE as u32);
    puku.set_unk_5e8(0);
    actor
}

/// Ceiling clamp: pulls `+0xB0` down to the stage ceiling and reports whether
/// the actor had to be moved.
///
/// The ceiling is `0x80429DD0`'s stage object at `+0x8FEC4`, minus `16.0`
/// (`0x80B30FF4`), the same stage object family that the other enemy lanes use
/// for their height queries. `1` is returned only when the write happened.
///
/// # Original
/// - Ghidra: `FUN_80ae65c0` at `0x80AE65C0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae65c0_FUN_80ae65c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose altitude word lives at `+0xB0`.
///
/// # Returns
/// `1` when the actor was clamped, `0` otherwise.
///
/// # Side effects
/// Writes `+0xB0` when the clamp applies.
///
/// # Safety
/// The stage pointer at `0x80429DD0` must be non-null.
///
/// # Confidence
/// medium - the clamp and constant are literal; the `+0x8FEC4` element is
/// inferred to be the ceiling height from its use in the same expression.
pub unsafe fn clamp_to_ceiling(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let stage_obj = CheepCheepStage::at(stage as usize);
    let ceiling = stage_obj.unk_8fec4() - read_f32(crate::platform::rel(CEILING_INSET)); // - 16.0
    if ceiling <= body.pos().y() {
        body.pos().set_y(ceiling);
        return 1;
    }
    0
}

/// Compares two argument pairs and returns whether both halves match.
///
/// The first argument is unused in the original; the compare is
/// `(a == c) && (b == d)`.
///
/// # Original
/// - Ghidra: `FUN_80ae6600` at `0x80AE6600` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6600_FUN_80ae6600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `1` when both pairs match, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the two compares are the entire body.
pub unsafe fn cheep_cheep_compare_pairs_80ae6600(_unused: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    if a != c {
        return 0;
    }
    if b != d {
        return 0;
    }
    1
}

/// Seeds the eleven-word hit record at `+0x414..+0x433`.
///
/// The four float slots come in as `f64` arguments and are narrowed to `f32`.
/// The three trailing words are the fixed constant block `0x80B31028..30`
/// (`0x80357BF4`, `-1`, `-1`), the two mode bytes are stored in swapped order
/// (`+0x430` gets the seventh argument, `+0x431` the sixth), and `+0x432` is
/// set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae6880` at `0x80AE6880` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6880_FUN_80ae6880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `x`, `y`, `z`, `w`: the four attack-record floats.
/// - `actor`: record owner.
/// - `class_byte`: stored at `+0x431`.
/// - `side`: stored at `+0x430`.
///
/// # Side effects
/// Writes eleven words/b the record block.
///
/// # Safety
/// `actor` must be a live enemy actor.
///
/// # Confidence
/// high - every slot and constant is literal.
pub unsafe fn seed_hit_record(
    x: f64,
    y: f64,
    z: f64,
    w: f64,
    actor: usize,
    class_byte: u8,
    side: u8,
) {
    let en = DEn::at(actor);
    en.set_death_pending(1);
    en.set_death_speed_x(x as f32);
    en.set_death_speed_y(y as f32);
    en.set_death_fall_limit(z as f32);
    en.set_death_accel(w as f32);
    // observed: the constant block is 0x80357BF4, -1, -1.
    en.set_death_state(0x8035_7BF4);
    en.set_death_unk_428(0xFFFF_FFFF);
    en.set_death_unk_42c(0xFFFF_FFFF);
    en.set_death_variant(side);
    en.set_death_killer_slot(class_byte);
}

/// Clears the squash pivot at `+0xE54` to zero.
///
/// # Original
/// - Ghidra: `FUN_80ae6f00` at `0x80AE6F00` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6f00_FUN_80ae6f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the `+0xE54` float.
///
/// # Side effects
/// Writes one word.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - single store of `0x80B30FD8` (`0.0`).
pub unsafe fn clear_vertical_scale(actor: usize) {
    let puku = DaEnPuku::at(actor);
    puku.set_vertical_scale(read_f32(crate::platform::rel(ZERO)));
}

/// Water/terrain query for a point relative to the actor.
///
/// Calls the engine's 2-D region test `0x80075270(x, y, +0x38F, 0)` and turns
/// its result into a boolean. The C tail `(-r | r) >> 31` is exactly
/// `r != 0`.
///
/// # Original
/// - Ghidra: `FUN_80ae7160` at `0x80AE7160` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7160_FUN_80ae7160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor carrying the layer byte at `+0x38F`.
/// - `point`: pointer to two `f32` (x, y) in world space.
///
/// # Returns
/// `1` when `0x80075270` reports the point inside the region, else `0`.
///
/// # Side effects
/// None; the query is read-only.
///
/// # Safety
/// `point` must address two readable floats.
///
/// # Confidence
/// high - the call and the sign trick are explicit; only the callee's role is
/// inferred from its use as a region test.
pub unsafe fn point_in_layer(actor: usize, point: usize) -> u32 {
    let act = DActor::at(actor);
    let result = call2_f64_2u32(
        D_BC_CHECK_WATER,
        read_f32(point) as f64,
        read_f32(point + 4) as f64,
        act.layer() as u32,
        0,
    );
    (result != 0) as u32
}

/// Selects the movement speed for the current mode and facing side.
///
/// Four `(+x, -x)` pairs live at `0x80B30F18` (0.5), `0x80B30F20` (0.25),
/// `0x80B30F28` (0.4) and `0x80B30F30` (0.15); the mode at `+0xE6C` picks the
/// table and the side byte at `+0x348` picks the entry. With `slot == 0` the
/// value goes to the x speed `+0xE8` and the y/z speeds are cleared; otherwise
/// it goes to the alternate speed `+0xF4`.
///
/// # Original
/// - Ghidra: `FUN_80ae71a0` at `0x80AE71A0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae71a0_FUN_80ae71a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with `+0xE6C` (mode) and `+0x348` (side).
/// - `slot`: 0 for the primary triple, non-zero for `+0xF4`.
///
/// # Side effects
/// Writes speed words only.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the four tables, the index and the stores are literal; the table
/// values were read from the REL image.
pub unsafe fn set_mode_speed(actor: usize, slot: u32) {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let side = act.facing() as usize;
    let table = match puku.speed_mode() {
        0 => crate::platform::rel(SIDE_SPEED_X),
        1 => crate::platform::rel(0x80B3_0F20),
        2 => crate::platform::rel(0x80B3_0F28),
        _ => crate::platform::rel(0x80B3_0F30),
    };
    let value = platform::read_u32(table + side * 4);
    if slot == 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO)));
        body.speed().set_z(read_f32(crate::platform::rel(ZERO)));
        body.speed().set_x(f32::from_bits(value));
    } else {
        body.speed_target().set_x(f32::from_bits(value));
    }
}

/// Latches the "start swim" clip event and reports it once.
///
/// Requires the pending flag `+0xE9A` to be non-zero and the animation query
/// `0x80097B30(actor, 0x80B30F10, 0x80B30F14)` to report the event. On success
/// it clears `+0xE9A` and returns `1`, so the caller sees the edge only once.
///
/// # Original
/// - Ghidra: `FUN_80ae7240` at `0x80AE7240` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7240_FUN_80ae7240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the pending word at `+0xE9A`.
///
/// # Returns
/// `1` on the frame the event fires, otherwise `0`.
///
/// # Side effects
/// Clears `+0xE9A` when the event fires.
///
/// # Safety
/// The actor's animation object must be valid.
///
/// # Confidence
/// medium - the guard and the latch are literal; the two-word clip range at
/// `0x80B30F10` is passed by address and its meaning is inferred.
pub unsafe fn clip_latch_a(actor: usize) -> u32 {
    let puku = DaEnPuku::at(actor);
    if puku.clip_pending() == 0 {
        return 0;
    }
    if call3(0x8009_7B30, actor as u32, crate::platform::rel(CLIP_EVENTS_A as u32), crate::platform::rel(0x80B3_0F14)) == 0 {
        return 0;
    }
    puku.set_clip_pending(0);
    1
}

/// Second clip latch, identical to [`clip_latch_a`] but with the range word
/// `0x80B31094` instead of `0x80B30F14`.
///
/// # Original
/// - Ghidra: `FUN_80ae72b0` at `0x80AE72B0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae72b0_FUN_80ae72b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the pending word at `+0xE9A`.
///
/// # Returns
/// `1` on the frame the event fires, otherwise `0`.
///
/// # Side effects
/// Clears `+0xE9A` when the event fires.
///
/// # Safety
/// The actor's animation object must be valid.
///
/// # Confidence
/// medium - as `0x80AE7240`; only the range word differs.
pub unsafe fn clip_latch_b(actor: usize) -> u32 {
    let puku = DaEnPuku::at(actor);
    if puku.clip_pending() == 0 {
        return 0;
    }
    if call3(0x8009_7B30, actor as u32, crate::platform::rel(CLIP_EVENTS_A as u32), crate::platform::rel(CLIP_EVENTS_C as u32)) == 0 {
        return 0;
    }
    puku.set_clip_pending(0);
    1
}

/// Builds the `pukupuku` model, its body clip and its animation holders.
///
/// Loads `g3d/pukupuku.brres` under the name `pukupuku` (`0x80B60990` /
/// `0x80B609A4`), binds it to the model holder at `+0x544` with animation id
/// `0x23`, binds the `swim` clip (`0x80B609B0`) to `+0x584`, applies blend
/// `1.0`, then binds the second animation into `+0x5C0` and stores its handle
/// at `+0x5BC`.
///
/// # Original
/// - Ghidra: `FUN_80ae7320` at `0x80AE7320` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7320_FUN_80ae7320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose model block starts at `+0x524`.
///
/// # Side effects
/// Allocates a model plus two animation holders; writes `+0x540`, `+0x544`,
/// `+0x584`, `+0x5BC`, `+0x5C0`.
///
/// # Safety
/// The resource manager at `0x8042A038` and the holder at `+0x524` must be
/// valid.
///
/// # Confidence
/// high - both asset strings, the clip name and every holder store are
/// explicit.
pub unsafe fn build_model_pukupuku(actor: usize) {
    let puku = DaEnPuku::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        puku.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        // "pukupuku"
        crate::platform::rel(MODEL_NAME as u32),
        // "g3d/pukupuku.brres"
        crate::platform::rel(MODEL_PATH as u32),
    );
    platform::write_u32(puku.res_file_addr() as usize, model);

    let body = call2(RES_FILE_GET_RES_MDL, puku.res_file_addr(), crate::platform::rel(MODEL_NAME as u32));
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        MDL_CREATE,
        puku.model_addr(),
        body_slot.as_mut_ptr() as u32,
        puku.heap_allocator_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, puku.model_addr());

    // "swim"
    let swim = call2(RES_FILE_GET_RES_ANM_CHR, puku.res_file_addr(), crate::platform::rel(CLIP_SWIM as u32));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut swim_slot = crate::platform::GuestLocal::new( [swim]);
    call5(
        ANM_CHR_CREATE,
        puku.anm_chr_addr(),
        body_ref.as_mut_ptr() as u32,
        swim_slot.as_mut_ptr() as u32,
        puku.heap_allocator_addr(),
        0,
    );
    call4(
        ANM_CHR_SET_ANM,
        puku.anm_chr_addr(),
        puku.model_addr(),
        swim_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ONE)) as f64, // 1.0
        puku.model_addr(),
        puku.anm_chr_addr(),
    );

    let anim = call2(RES_FILE_GET_RES_ANM_TEX_PAT, puku.res_file_addr(), crate::platform::rel(MODEL_NAME as u32));
    puku.set_anm_res(anim);
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut anim_slot = crate::platform::GuestLocal::new( [anim]);
    call6(
        ANM_TEX_PAT_CREATE,
        puku.anm_tex_pat_addr(),
        body_ref.as_mut_ptr() as u32,
        anim_slot.as_mut_ptr() as u32,
        puku.heap_allocator_addr(),
        0,
        1,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, puku.heap_allocator_addr());
}

/// Builds the spiky `pukupuku_toge` model, its clips and its holders.
///
/// Same shape as [`build_model_pukupuku`] with `g3d/pukupuku_toge.brres` under the name
/// `pukupuku_toge` (`0x80B609B8` / `0x80B609D0`) and the `swim` clip for the
/// `+0x584` holder. It additionally binds the look-at holder `+0x5C0` to the
/// model (vtable slot `+0x18`), then zeroes both animation timelines with
/// `0x80166EF0`/`0x80166F10`.
///
/// # Original
/// - Ghidra: `FUN_80ae7470` at `0x80AE7470` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7470_FUN_80ae7470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose model block starts at `+0x524`.
///
/// # Side effects
/// Allocates a model plus two animation holders; writes `+0x540`, `+0x544`,
/// `+0x584`, `+0x5BC`, `+0x5C0` and joins the holder to the model.
///
/// # Safety
/// The resource manager at `0x8042A038` and the holder at `+0x524` must be
/// valid.
///
/// # Confidence
/// high - both asset strings, the clip name and every holder store are
/// explicit.
pub unsafe fn build_model_pukupuku_toge(actor: usize) {
    let puku = DaEnPuku::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        puku.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        // "pukupuku_toge"
        crate::platform::rel(TOGE_MODEL_NAME as u32),
        // "g3d/pukupuku_toge.brres"
        crate::platform::rel(TOGE_MODEL_PATH as u32),
    );
    platform::write_u32(puku.res_file_addr() as usize, model);

    let body = call2(RES_FILE_GET_RES_MDL, puku.res_file_addr(), crate::platform::rel(TOGE_MODEL_NAME as u32));
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        MDL_CREATE,
        puku.model_addr(),
        body_slot.as_mut_ptr() as u32,
        puku.heap_allocator_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, puku.model_addr());

    // "swim"
    let swim = call2(RES_FILE_GET_RES_ANM_CHR, puku.res_file_addr(), crate::platform::rel(CLIP_SWIM as u32));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut swim_slot = crate::platform::GuestLocal::new( [swim]);
    call5(
        ANM_CHR_CREATE,
        puku.anm_chr_addr(),
        body_ref.as_mut_ptr() as u32,
        swim_slot.as_mut_ptr() as u32,
        puku.heap_allocator_addr(),
        0,
    );
    call4(
        ANM_CHR_SET_ANM,
        puku.anm_chr_addr(),
        puku.model_addr(),
        swim_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ONE)) as f64, // 1.0
        puku.model_addr(),
        puku.anm_chr_addr(),
    );

    let anim = call2(RES_FILE_GET_RES_ANM_TEX_PAT, puku.res_file_addr(), crate::platform::rel(TOGE_MODEL_NAME as u32));
    puku.set_anm_res(anim);
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut anim_slot = crate::platform::GuestLocal::new( [anim]);
    call6(
        ANM_TEX_PAT_CREATE,
        puku.anm_tex_pat_addr(),
        body_ref.as_mut_ptr() as u32,
        anim_slot.as_mut_ptr() as u32,
        puku.heap_allocator_addr(),
        0,
        1,
    );

    let mut handle = crate::platform::GuestLocal::new( [puku.anm_res()]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        puku.anm_tex_pat_addr(),
        puku.model_addr(),
        handle.as_mut_ptr() as u32,
        0,
        1,
    );
    let holder = puku.model_addr() as usize;
    call2(
        vmethod(holder, 0, 0x18),
        holder as u32,
        puku.anm_tex_pat_addr(),
    );
    call3_f64(ANM_TEX_PAT_SET_FRAME, read_f32(crate::platform::rel(ZERO)) as f64, puku.anm_tex_pat_addr(), 0);
    call3_f64(ANM_TEX_PAT_SET_RATE, read_f32(crate::platform::rel(ZERO)) as f64, puku.anm_tex_pat_addr(), 0);
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, puku.heap_allocator_addr());
}

/// Pushes the current position into the 256-entry trail history.
///
/// The history is two parallel `u32` arrays: `+0x62C` holds x and `+0xA2C`
/// holds y, indexed by the 16-bit cursor at `+0xE8E` and wrapping at `0x100`.
/// Samples are only recorded in states `4` and `5` (the `+0xE68` word). The
/// byte at `+0xEAD` is a plain countdown that is decremented when non-zero.
///
/// # Original
/// - Ghidra: `FUN_80ae7620` at `0x80AE7620` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7620_FUN_80ae7620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor owning the trail arrays.
///
/// # Side effects
/// Writes two history words, advances the cursor and decrements `+0xEAD`.
///
/// # Safety
/// The array bounds rely on `+0xE8E` staying below `0x100`, which the code
/// enforces itself.
///
/// # Confidence
/// high - the two array bases, the cursor wrap and the state gate are literal.
pub unsafe fn trail_push(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let body = DBaseActor::at(actor);
    let countdown = puku.trail_countdown();
    if countdown != 0 {
        puku.set_trail_countdown(countdown - 1);
    }

    let state = puku.unk_e68() as i32;
    if ((state - 4) as u32) < 2 {
        let index = puku.trail_cursor() as usize;
        platform::write_u32(puku.trail_x_addr() as usize + index * 4, body.pos().x().to_bits());
        platform::write_u32(puku.trail_y_addr() as usize + index * 4, body.pos().y().to_bits());
        let next = puku.trail_cursor().wrapping_add(1);
        puku.set_trail_cursor(next);
        if next > 0xFF {
            puku.set_trail_cursor(0);
        }
    }
}

/// Empty virtual hook: the original body is a bare `return`.
///
/// # Original
/// - Ghidra: `FUN_80ae76b0` at `0x80AE76B0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae76b0_FUN_80ae76b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// None.
///
/// # Safety
/// Nothing is dereferenced.
///
/// # Confidence
/// high - the export is a single `return`.
pub unsafe fn noop_80ae76b0() {}

/// Arms the spin: when a player is available and no spin is pending, the
/// accumulator `+0xE74` starts at `0` with step `0x800`.
///
/// `0x800665A0` is called with the global player table at `0x80429D40` and
/// returns non-zero when a player exists (the argument is implicit in the
/// Ghidra output).
///
/// # Original
/// - Ghidra: `FUN_80ae76c0` at `0x80AE76C0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae76c0_FUN_80ae76c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the pending flag `+0xEA2`.
///
/// # Side effects
/// Writes `+0xEA2`, `+0xE74` and `+0xE78`.
///
/// # Safety
/// The player table must be initialised.
///
/// # Confidence
/// medium - the guard and stores are literal; the callee's role is inferred
/// from the player-table argument.
pub unsafe fn arm_spin(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let player = call1(0x8006_65A0, platform::read_u32(PLAYER_MANAGER));
    if player != 0 && puku.spin_pending() == 0 {
        puku.set_spin_pending(1);
        puku.set_spin_acc(0);
        puku.set_spin_step(0x800);
    }
}

/// Advances the spin, or cancels it when the tracked object disappears.
///
/// The sub-object at `+0x394` exposes slot `+0x28` (a target pointer), whose
/// own slot `+0x14` is a type test against `0x80358004`. If the test reports a
/// match the spin is abandoned (`+0xEA2 = 0`). Otherwise, while the spin is
/// pending, the step `+0xE78` is ramped down by `0x200` once the accumulator
/// passes `0xDFFF` (clamped at `0x200`), the accumulator is advanced, the yaw
/// at `+0x104` is rotated by the step, and everything resets when the
/// accumulator passes `0xFFFF`.
///
/// # Original
/// - Ghidra: `FUN_80ae7720` at `0x80AE7720` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7720_FUN_80ae7720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the spin accumulator.
///
/// # Side effects
/// Writes the yaw, the accumulator, the step and the pending flag.
///
/// # Safety
/// The target object at `+0x394` and its vtable must be live.
///
/// # Confidence
/// medium - the virtual slots and `0x80358004` are explicit, but the target
/// class is not named by the export.
pub unsafe fn advance_spin(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let body = DBaseActor::at(actor);
    let holder = actor + STATE_MGR;
    let target = call1(
        vmethod(holder, 0, 0x28),
        holder as u32,
    ) as usize;
    let found = call2(
        vmethod(target, 0, 0x14),
        target as u32,
        0x8035_8004,
    );
    if found != 0 {
        puku.set_spin_pending(0);
        return;
    }
    if puku.spin_pending() == 0 {
        return;
    }

    let mut step = puku.spin_step() as i32;
    if puku.spin_acc() > 0xDFFF {
        step -= 0x200;
        puku.set_spin_step(step as u32);
        if (step as i16) < 0x201 {
            step = 0x200;
            puku.set_spin_step(0x200);
        }
    }

    let total = puku.spin_acc().wrapping_add(step as u32);
    puku.set_spin_acc(total);
    let yaw = (body.angle().z() as u16).wrapping_add(step as u16);
    body.angle().set_z((yaw) as i16);
    if total > 0xFFFF {
        body.angle().set_z(0);
        puku.set_spin_acc(0);
        puku.set_spin_pending(0);
    }
}

/// Blends the yaw at `+0x100` toward a direction vector.
///
/// The target angle is `atan2(x, z)` (`0x801611C0`), shifted by `-0x4000` on
/// side 0 and by `+0x4000` after mirroring z on side 1. The blended angle is
/// written back through `0x8015F4F0(yaw, target, step)`, whose status return
/// is forwarded to the caller (the export keeps no return statement, so the
/// value is the callee's result).
///
/// # Original
/// - Ghidra: `FUN_80ae7810` at `0x80AE7810` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7810_FUN_80ae7810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the facing byte `+0x348` and yaw `+0x100`.
/// - `vector`: pointer to two `f32` (x, z) in world space.
/// - `step`: blend rate handed to `0x8015F4F0`.
///
/// # Returns
/// The status word of `0x8015F4F0` (non-zero when the blend moved).
///
/// # Side effects
/// Writes `+0x100`.
///
/// # Safety
/// `vector` must address two readable floats.
///
/// # Confidence
/// high - the mirrored angle, the two shifts and the blend call are literal;
/// the return is inferred from the caller's use as a flag.
pub unsafe fn blend_yaw_toward(actor: usize, vector: usize, step: u32) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let x = read_f32(vector);
    let z = read_f32(vector + 4);
    let target = if act.facing() == 0 {
        (call2_f64_f64(C_M_ATAN2S, x as f64, z as f64) as i16).wrapping_sub(0x4000)
    } else {
        (call2_f64_f64(C_M_ATAN2S, x as f64, -(z as f64)) as i16).wrapping_add(0x4000)
    };

    let mut yaw = crate::platform::GuestLocal::new( [(body.angle().x() as u16)]);
    let result = call3(S_LIB_CHASE_ANGLE, yaw.as_mut_ptr() as u32, target as u32, step);
    body.angle().set_x((yaw[0]) as i16);
    result
}

/// Side-aware overlap band test against the player position.
///
/// `half` points at `(half_width, half_height)` and `offsets` at the signed
/// pair `(+behind, -behind)`. On side 0 the horizontal band is
/// `[x + half_width, x + offsets[0]]`; on side 1 it is
/// `[x + offsets[side], x - half_width]`. The vertical band is always
/// `y +/- half_height`, and the `+0xE5C` cooldown must have expired.
///
/// # Original
/// - Ghidra: `FUN_80ae78a0` at `0x80AE78A0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae78a0_FUN_80ae78a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the facing byte `+0x348`.
/// - `contact`: forwarded to the position query (unused in the comparison).
/// - `half`: two `f32`: horizontal half width, vertical half height.
/// - `offsets`: two `f32`: positive and negative reach.
///
/// # Returns
/// `1` when the player position lies inside the band and the cooldown is over.
///
/// # Side effects
/// Decrements `+0xE5C`.
///
/// # Safety
/// Both pointers must address two readable floats.
///
/// # Confidence
/// medium - the arithmetic and every comparison are literal; the position
/// query's two output slots are assigned as x and y by their compared fields.
pub unsafe fn contact_in_band(
    actor: usize,
    contact: u32,
    half: usize,
    offsets: usize,
) -> u32 {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if puku.cooldown() != 0 {
        let timer = puku.cooldown() - 1;
        puku.set_cooldown(timer);
    }

    let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
    // observed: `0x80AE78DC` calls `0x8006CED0` with the incoming `r4`
    // (the contact pointer), not with the actor.
    call2(D_BASE_ACTOR_GET_CENTER_POS, world.as_mut_ptr() as u32, contact);

    let x = body.pos().x();
    let side = act.facing() as usize;
    let (lower, upper) = if side == 0 {
        (x + read_f32(half), x + read_f32(offsets))
    } else {
        (x + read_f32(offsets + side * 4), x - read_f32(half))
    };
    let reach = read_f32(half + 4);
    let y = body.pos().y();

    let inside = lower <= world[0]
        && world[0] <= upper
        && y - reach <= world[1]
        && world[1] <= y + reach;
    if inside && puku.cooldown() == 0 {
        return 1;
    }
    0
}

/// Normalises the `(x, z)` velocity and blends the yaw toward it, reporting
/// whether the blend moved.
///
/// The velocity triple is built from `+0xE8`, `+0xEC` and `0.0`, normalised by
/// `0x80170A00`, then handed to [`blend_yaw_toward`] with rate `0x100`.
///
/// # Original
/// - Ghidra: `FUN_80ae79e0` at `0x80AE79E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae79e0_FUN_80ae79e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the velocity triple at `+0xE8`.
///
/// # Returns
/// `1` when [`blend_yaw_toward`] reports movement, else `0`.
///
/// # Side effects
/// Writes the yaw through [`blend_yaw_toward`].
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the normalise call, the rate and the boolean fold are literal.
pub unsafe fn blend_yaw_from_speed(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let mut direction = crate::platform::GuestLocal::new( [
        body.speed().x().to_bits(),
        body.speed().y().to_bits(),
        platform::read_u32(crate::platform::rel(ZERO)),
    ]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    let result = platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, direction.as_mut_ptr() as usize, 0x100));
    (result != 0) as u32
}

/// Contact proximity test: is a contact actor within `96.0` of the actor's
/// centre in the horizontal plane?
///
/// The contact is found with `0x80064740`, its world position read with
/// `0x8006CED0`, and the distance computed by the double `sqrt` at
/// `0x802BE470`.
///
/// # Original
/// - Ghidra: `FUN_80ae7a50` at `0x80AE7A50` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7a50_FUN_80ae7a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the centre at `+0xAC`/`+0xB0`.
///
/// # Returns
/// `1` when a contact exists and its horizontal distance is at most `96.0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be a live actor with a valid contact query.
///
/// # Confidence
/// high - the threshold `0x80B3109C` (96.0) and every call are literal.
pub unsafe fn contact_within_96(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    if contact == 0 {
        return 0;
    }

    let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, world.as_mut_ptr() as u32, contact as u32);
    let dx = world[0] - body.pos().x();
    let dy = world[1] - body.pos().y();
    let distance = call1_f64_ret_f64(MATH_SQRT, (dx * dx + dy * dy) as f64) as f32;
    (distance.abs() <= read_f32(crate::platform::rel(NEAR_RANGE))) as u32
}

/// Squash/stretch ramp over phases `0..=5`.
///
/// The scale at `+0xDC` moves toward `2.0` in even phases and back toward
/// `1.5` in odd phases in `0.25` steps; `+0xE0`/`+0xE4` mirror it. The vertical
/// and horizontal speeds `+0x170`/`+0x16C` are set from `6.0` and `8.0`; after
/// six phases the ramp clears `+0xEB4` and returns `0`, otherwise it returns
/// `1` so the caller keeps the squash alive.
///
/// # Original
/// - Ghidra: `FUN_80ae7b00` at `0x80AE7B00` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7b00_FUN_80ae7b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the ramp state at `+0xEB4`/`+0xEB8`.
///
/// # Returns
/// `0` when the ramp finished, `1` while it continues.
///
/// # Side effects
/// Writes the scale, the two mirror copies and the two speeds.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - both clamps, the six-phase limit and the two factors are literal.
pub unsafe fn squash_ramp_step(actor: usize) -> u32 {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let low = read_f32(crate::platform::rel(SQUASH_LOW)); // 1.5
    let high = read_f32(crate::platform::rel(TWO)); // 2.0
    if puku.squash_active() == 0 {
        return 0;
    }

    let mut phase = puku.squash_phase();
    let mut scale = body.scale().x();
    if phase & 1 == 0 {
        scale += read_f32(crate::platform::rel(SQUASH_STEP)); // 0.25
        body.scale().set_x(scale);
        if high <= scale {
            body.scale().set_x(high);
            phase += 1;
            puku.set_squash_phase(phase);
        }
    } else {
        scale -= read_f32(crate::platform::rel(SQUASH_STEP));
        body.scale().set_x(scale);
        if scale <= low {
            body.scale().set_x(low);
            phase += 1;
            puku.set_squash_phase(phase);
        }
    }

    let scale = body.scale().x();
    body.scale().set_y(scale);
    body.scale().set_z(scale);

    // observed: `cmpwi r0,6` / `blt` (signed).
    if (puku.squash_phase() as i32) > 5 {
        puku.set_squash_active(0);
        act.cc().set_unk_28(read_f32(crate::platform::rel(SQUASH_SPEED_Y)) * scale);
        act.cc().set_unk_24(read_f32(crate::platform::rel(SQUASH_SPEED_X)) * scale);
        return 0;
    }

    act.cc().set_unk_28(read_f32(crate::platform::rel(SQUASH_SPEED_Y)) * scale);
    act.cc().set_unk_24(read_f32(crate::platform::rel(SQUASH_SPEED_X)) * scale);
    1
}

/// Decays the squash back to `1.0` and commits the two scale speeds.
///
/// If [`squash_ramp_step`] reports that the ramp finished, the scale at `+0xDC` is
/// shaved by `0.125` per frame down to `1.0` and copied to `+0xE0`/`+0xE4`.
/// The speeds are always recomputed: `+0x170 = 6.0 * +0xE0` and
/// `+0x16C = 8.0 * +0xDC`. The return value is whether the scale reached
/// `1.0` exactly.
///
/// # Original
/// - Ghidra: `FUN_80ae7bf0` at `0x80AE7BF0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7bf0_FUN_80ae7bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the scale block.
///
/// # Returns
/// `1` when the scale is exactly `1.0` after the step, else `0`.
///
/// # Side effects
/// Writes the scale, its mirror and the two speeds.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the deca step, the floor and both factors are literal.
pub unsafe fn squash_decay(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let one = read_f32(crate::platform::rel(ONE)); // 1.0
    if squash_ramp_step(actor) == 0 && one != body.scale().x() {
        let mut scale = body.scale().x() - read_f32(crate::platform::rel(SQUASH_DECAY)); // 0.125
        if scale <= one {
            scale = one;
        }
        body.scale().set_x(scale);
        body.scale().set_y(scale);
        body.scale().set_z(scale);
    }

    act.cc().set_unk_28(read_f32(crate::platform::rel(SQUASH_SPEED_Y)) * body.scale().y());
    act.cc().set_unk_24(read_f32(crate::platform::rel(SQUASH_SPEED_X)) * body.scale().x());
    (one == body.scale().x()) as u32
}

/// Tests whether the player at `+0x355` carries the damage bit for this
/// actor.
///
/// `0x802DD1EC(0, 1, player - 1)` builds a 64-bit mask, and two globals at
/// `0x8042A078`/`0x8042A07C` are ANDed against its high and low halves
/// respectively. A non-zero result means the player's attack record covers
/// this actor.
///
/// # Original
/// - Ghidra: `FUN_80ae7e90` at `0x80AE7E90` (96 bytes)
/// - Extent: `0x80AE7E90..0x80AE7EF0` (96 bytes), closing `blr` at `0x80AE7EEC`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7e90_FUN_80ae7e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: unused by the export (the player index carries the information).
/// - `player`: one-based player slot; `0` disables the test.
///
/// # Returns
/// `1` when any bit of the mask is set, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player table must be initialised.
///
/// # Confidence
/// medium - the mask halves and the AND/OR are literal; the exact meaning of
/// the two globals is inferred from the damage context.
pub unsafe fn player_damage_mask_hit(_actor: usize, player: u32) -> u32 {
    if player == 0 {
        return 0;
    }
    let mask = call3_u64(SHL2I, 0, 1, player - 1);
    let masks = platform::read_u32(0x8042_A078) as usize;
    let low_global = platform::read_u32(masks);
    let high_global = platform::read_u32(masks + 4);
    let hit = (high_global & (mask as u32)) != 0 || (low_global & ((mask >> 32) as u32)) != 0;
    hit as u32
}

// ---------------------------------------------------------------------------
// 85a. `daEnPuku_c` state-descriptor skeleton (`0x80AEA530..0x80AEA8E0`)
// ---------------------------------------------------------------------------
//
// `register_puku_states` pushes each of its fifteen records through these
// helpers: the eleven normal states use the callback at `0x80AEA530`, the four
// death states the copy at `0x80AEA590` plus an extra callback word produced at
// `0x80AEA5F0..0x80AEA620`.

/// Registration callback shared by the eleven non-death `daEnPuku_c` records.
///
/// Same two-call shape as [`s_f_state_virtual_id_da_en_pata_destruct`]: `0x8015F800(state, 0)` on a non-null
/// state, then `0x802B9280(state)` when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80aea530` at `0x80AEA530` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea530_FUN_80aea530.c`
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
/// Calls two engine helpers.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - the body is byte-for-byte the module-wide callback shape.
pub unsafe fn state_register_callback(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

// 0x80AEA590 (92 bytes) is the second copy of that callback, installed by the
// four death records (vtable 0x80B61068). It is byte-identical to
// `state_register_callback`, so it is deliberately not duplicated here; see the wave-104
// coverage doc.

/// Extra callback word of the `StateID_Ice` record.
///
/// # Original
/// - Ghidra: `FUN_80aea5f0` at `0x80AEA5F0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea5f0_FUN_80aea5f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80358004`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function; `register_puku_states`
/// stores its result as the `Ice` record's tenth word.
pub unsafe fn return_data_80358004_80aea5f0() -> u32 {
    0x8035_8004
}

/// Extra callback word of the `StateID_EatOut` record.
///
/// # Original
/// - Ghidra: `FUN_80aea600` at `0x80AEA600` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea600_FUN_80aea600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80358104`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function.
pub unsafe fn return_data_80358104_80aea600() -> u32 {
    0x8035_8104
}

/// Extra callback word of the `StateID_DieOther` record.
///
/// # Original
/// - Ghidra: `FUN_80aea610` at `0x80AEA610` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea610_FUN_80aea610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80357D74`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function.
pub unsafe fn return_data_80357d74_80aea610() -> u32 {
    0x8035_7D74
}

/// Extra callback word of the `StateID_DieFall` record.
///
/// # Original
/// - Ghidra: `FUN_80aea620` at `0x80AEA620` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea620_FUN_80aea620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function.
pub unsafe fn return_data_80357bf4_80aea620() -> u32 {
    0x8035_7BF4
}

/// Walks up to five `+0x30` child links while a vtable predicate returns zero.
///
/// The five probes are the compiler's unrolling: each step loads the child at
/// `+0x30`, calls its vtable slot `+0x0C`, and keeps the current node when the
/// predicate is non-zero. When all five fail the walker recurses on the next
/// child.
///
/// # Original
/// - Ghidra: `FUN_80aea710` at `0x80AEA710` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea710_FUN_80aea710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first node of the chain.
///
/// # Returns
/// The node whose child failed the predicate, or the recursive result.
///
/// # Side effects
/// Up to six virtual predicate calls per level.
///
/// # Safety
/// Every reachable child and its vtable must be valid.
///
/// # Confidence
/// medium - the five-step unrolling and the recursion are explicit; the
/// predicate's meaning is not named by the export.
pub unsafe fn walk_child_links(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        if call1(vmethod(child, 0, 0xC), child as u32) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(crate::platform::rel(0x80AE_A710u32), || walk_child_links(current))
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The object's name comes from virtual slot `+0x20`; both names are cut at
/// their first `:` with `0x802E1C40` and compared with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80aea7f0` at `0x80AEA7F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea7f0_FUN_80aea7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object providing a name through virtual slot `+0x20`.
/// * `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string helpers.
///
/// # Safety
/// Both strings must be NUL-terminated; the object and its vtable must be
/// valid. The original adds one to the second search result even when it is
/// null; that oddity is preserved.
///
/// # Confidence
/// medium - the flow is explicit; the string helpers are identified by use.
pub unsafe fn s_f_state_id_da_en_puku_is_same_name(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(STRRCHR, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let own_name = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let second = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    call2(STRCMP, (second + 1) as u32, rhs as u32) == 0
}

/// First 48-byte deleting-destructor forwarder of the Puku death records.
///
/// # Original
/// - Ghidra: `FUN_80aea8b0` at `0x80AEA8B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea8b0_FUN_80aea8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn s_f_state_id_da_en_puku_execute_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Second 48-byte deleting-destructor forwarder, identical to
/// [`s_f_state_id_da_en_puku_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80aea8e0` at `0x80AEA8E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea8e0_FUN_80aea8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AEA8B0`.
pub unsafe fn s_f_state_id_da_en_puku_finalize_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}

// ---------------------------------------------------------------------------
// 85c. `daEnPuku_c` damage, effect and pursuit steps
// ---------------------------------------------------------------------------

/// `daEnPuku_c` 64-frame stage-effect timer.
///
/// Decrements `+0xE60`; when it reaches zero it is reloaded with `0x40` and the
/// stage effect at `0x80078470` is requested with the stage pointer
/// `0x80429DD0`, a kind that is `2` for mode `+0xE84 == 1` and `1` otherwise,
/// the two floats `+0x60C`/`+0x610` and a final `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae6560` at `0x80AE6560` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6560_FUN_80ae6560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance; timer at `+0xE60`.
///
/// # Side effects
/// Writes the timer and calls the stage-effect helper.
///
/// # Safety
/// The stage pointer at `0x80429DD0` must be live.
///
/// # Confidence
/// medium - the export truncates at the tail with `halt_baddata`; the missing
/// call was recovered from the instruction words at `0x80AE6584..0x80AE65B4`
/// (mode load, `0x40` reload, kind select, two `lfs`, stage pointer, `bl` to
/// `0x80078470`), whose callee is not named anywhere in the exports.
pub unsafe fn effect_timer_tick(actor: usize) {
    let puku = DaEnPuku::at(actor);
    let timer = puku.effect_timer();
    if timer != 0 {
        puku.set_effect_timer(timer - 1);
    }
    if puku.effect_timer() != 0 {
        return;
    }

    puku.set_effect_timer(0x40);
    let kind = if puku.unk_e84() == 1 {
        2
    } else {
        1
    };
    // unknown: 0x80078470 is a stage helper with no export row.
    let request = crate::platform::guest_fn!(0x8007_8470usize, fn(u32, u32, f64, f64, u32) -> u32);
    request(
        platform::read_u32(0x8042_9DD0),
        kind,
        puku.effect_pos().x() as f64,
        puku.effect_pos().y() as f64,
        1,
    );
}

/// `daEnPuku_c` damage step: sound, hit record and the per-side speed.
///
/// The side comes from the sign of the contact's x speed `+0xE8`
/// (`clz(0.0 <= v) >> 5` in the C is exactly `v < 0`). The body then requests
/// the `0x17B` sound at the actor position, builds the `+0x414` hit record
/// through [`seed_hit_record`] with the per-side speed from `0x80B30F18`, and
/// returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae6d70` at `0x80AE6D70` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6d70_FUN_80ae6d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
/// * `_unused` - the export's second word, never read.
/// * `contact` - attacker; `+0x4` is the player object pointer.
///
/// # Returns
/// `1` (the exported constant result).
///
/// # Side effects
/// Requests a sound, spawns the contact spark and fills `+0x414..+0x432`.
///
/// # Safety
/// `contact` and the player object must be live; the player table must be
/// initialised.
///
/// # Confidence
/// medium - every call and offset is literal; the `0x17B` id and the
/// `0x80B30F18` speed table are identified by their use, and the class byte is
/// the first byte of the contact's name.
pub unsafe fn damage_step(actor: usize, _unused: u32, contact: usize) -> u32 {
    let act = DActor::at(actor);
    let contact_fbase = FBase::at(contact);
    let body = DBaseActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);

    let other = contact_fbase.params() as usize;
    let other_body = DBaseActor::at(other as usize);
    // observed: clz(0.0 <= v) >> 5 selects 1 exactly when v < 0.
    let side = (other_body.speed().x() < read_f32(crate::platform::rel(ZERO))) as u32;

    call5(
        D_ACTOR_MNG_CREATE_UP_COIN,
        platform::read_u32(PLAYER_MANAGER),
        body.pos().addr,
        side ^ 1,
        1,
        0,
    );

    let name = call1(
        vmethod(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    let class_byte = platform::read_u8(name);
    call6_f64x2(
        D_SCORE_MNG_SCORE_SET,
        read_f32(0x8042_CC88) as f64,
        read_f32(0x8042_CC8C) as f64,
        platform::read_u32(0x8042_A050),
        actor as u32,
        1,
        // observed 0x80AE6E18 `extsb r6,r0` at this call only; the second use of
        // `class_byte` is zero-extended in the listing.
        class_byte as i8 as i32 as u32,
    );

    let mut effect = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, effect.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x17B,
        effect.as_mut_ptr() as u32,
        0,
    );

    // The class byte is asked for a second time (0x80AE6E4C).
    let class_byte = platform::read_u8(call1(vmethod(other, 0x60, 0x6C), other as u32) as usize);
    seed_hit_record(
        crate::game::layouts::AgTblSideSpeedX::at(crate::platform::rel(SIDE_SPEED_X)).item_0_f32(side as usize) as f64,
        read_f32(0x8042_C1BC) as f64,
        read_f32(0x8042_C1C0) as f64,
        read_f32(0x8042_C1B8) as f64,
        actor,
        class_byte,
        side as u8,
    );
    1
}

/// `daEnPuku_c` effect spawner: a fifteen-word block at the actor position.
///
/// The mode at `+0xE84` selects the y offset and the fourth word: mode 2 uses
/// `9.0`/`1.2` (`0x80B31080`/`0x80B31084`), mode 1 uses `15.6`/`1.8`
/// (`0x80B31088`/`0x80B3108C`), anything else `10.4`/`1.2`
/// (`0x80B31090`/`0x80B31084`). Only the non-2 modes clear the angle `+0x104`
/// and the pending word `+0xEA2`. The block is `[0, x, y, z, w, w, w, 0...]`
/// and is handed to the effect spawner `0x800B8700` and the scroll-callback
/// registrar `0x802DCA98` with callback `0x80A0B5A0` and lifetime `0x3C`.
///
/// # Original
/// - Ghidra: `FUN_80ae6f10` at `0x80AE6F10` (436 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6f10_FUN_80ae6f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance; block at `+0x484`.
///
/// # Returns
/// The word returned by `0x800B8700`.
///
/// # Side effects
/// Fills the stack block, spawns the effect and registers its callback.
///
/// # Safety
/// The effect system must be initialised.
///
/// # Confidence
/// medium - the three mode rows and every word are literal; the repeated
/// fourth word is copied three times by the original and its role is unknown.
pub unsafe fn spawn_effect_block(actor: usize) -> u32 {
    let puku = DaEnPuku::at(actor);
    let body = DBaseActor::at(actor);
    let mode = puku.unk_e84();
    let x = body.pos().x();
    let z = body.pos().z();
    let (y, w) = if mode == 2 {
        (
            body.pos().y() - read_f32(crate::platform::rel(EFFECT_Y_MODE2)), // 9.0
            read_f32(crate::platform::rel(EFFECT_W_DEFAULT)),                          // 1.2
        )
    } else if mode == 1 {
        // observed: both non-2 rows clear the angle and the pending word.
        body.angle().set_z(0);
        puku.set_spin_pending(0);
        (
            body.pos().y() - read_f32(crate::platform::rel(EFFECT_Y_MODE1)), // 15.6
            read_f32(crate::platform::rel(EFFECT_W_MODE1)),                          // 1.8
        )
    } else {
        body.angle().set_z(0);
        puku.set_spin_pending(0);
        (
            body.pos().y() - read_f32(crate::platform::rel(EFFECT_Y_DEFAULT)), // 10.4
            read_f32(crate::platform::rel(EFFECT_W_DEFAULT)),                          // 1.2
        )
    };

    let zero = platform::read_u32(crate::platform::rel(ZERO));
    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[1] = x.to_bits();
    block[2] = y.to_bits();
    block[3] = z.to_bits();
    block[4] = w.to_bits();
    block[5] = w.to_bits();
    block[6] = w.to_bits();
    for word in block.iter_mut().skip(7) {
        *word = zero;
    }

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        puku.unk_484_addr(),
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        block.as_mut_ptr() as u32,
        crate::platform::rel(0x80A0_B5A0),
        0x3C,
        1,
    );
    result
}

/// `daEnPuku_c` pursuit step: aim at the contact, set the speed and turn.
///
/// The contact's position is offset by the actor's `+0xD0..+0xD8` triple, the
/// direction is normalised, the yaw is blended at rate `0x200` only when the
/// side already matches, and the resulting direction scaled by `scale` is
/// stored in `+0xE8`/`+0xEC`. A side change sets the pending flag `+0xE9A`
/// instead of blending. The contact pointer is returned.
///
/// # Original
/// - Ghidra: `FUN_80ae7ca0` at `0x80AE7CA0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7ca0_FUN_80ae7ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `scale` - speed multiplier handed in as an `f64`.
/// * `actor` - `daEnPuku_c` instance.
///
/// # Returns
/// The contact object, or `0` when none is present.
///
/// # Side effects
/// Writes the side, `+0xE9A`, `+0xE8..+0xF0`, then calls `0x8006CD40`.
///
/// # Safety
/// The contact query and the actor vectors must be valid.
///
/// # Confidence
/// medium - the direction algebra and every call are literal; the
/// `+0xD0..+0xD8` triple is inferred to be the contact offset because it is
/// added to the contact position.
pub unsafe fn pursue_contact(scale: f64, actor: usize) -> usize {
    let puku = DaEnPuku::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    let contact_body = DBaseActor::at(contact as usize);
    if contact == 0 {
        return 0;
    }

    let offset_x = body.center_offset().x();
    let offset_y = body.center_offset().y();
    let offset_z = body.center_offset().z();
    let target_x = contact_body.pos().x() + offset_x;
    let target_y = contact_body.pos().y() + offset_y;
    let target_z = contact_body.pos().z() + offset_z;

    let mut direction = crate::platform::GuestLocal::new( [
        (target_x - body.pos().x()) + offset_x,
        (target_y - body.pos().y()) + offset_y,
        read_f32(crate::platform::rel(ZERO)), // 0.0
    ]);

    let side = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
    if act.facing() == side {
        platform::in_frame(crate::platform::rel(0x80AE_7810u32), || blend_yaw_toward(actor, direction.as_mut_ptr() as usize, 0x200));
    } else {
        act.set_facing(side);
        puku.set_clip_pending(1);
    }

    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    body.speed().set_x(direction[0] * scale as f32);
    body.speed().set_y(direction[1] * scale as f32);
    body.speed().set_z(read_f32(crate::platform::rel(ZERO))); // 0.0
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    contact
}

/// Reports whether the actor is farther than `radius` from its contact
/// position.
///
/// The position comes from `0x8006CED0`, the horizontal distance from the
/// double `sqrt` at `0x802BE470`.
///
/// # Original
/// - Ghidra: `FUN_80ae7e00` at `0x80AE7E00` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7e00_FUN_80ae7e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `radius` - threshold distance, passed as an `f64`.
/// * `actor` - `daEnPuku_c` instance.
///
/// # Returns
/// `true` when `radius <= distance`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// medium - the arithmetic and comparison are literal; the `unaff_GQR0`
/// block only loads the two floats written by `0x8006CED0`, so it is omitted.
pub unsafe fn contact_farther_than(radius: f64, actor: usize, target: usize) -> bool {
    let body = DBaseActor::at(actor);
    let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
    // observed: `addi r3,r1,16` with `r4` (the target) passed straight
    // through; the distance is from that centre to this actor's position.
    call2(D_BASE_ACTOR_GET_CENTER_POS, world.as_mut_ptr() as u32, target as u32);
    let dx = world[0] - body.pos().x();
    let dy = world[1] - body.pos().y();
    let distance = call1_f64_ret_f64(MATH_SQRT, (dx * dx + dy * dy) as f64);
    radius <= distance
}

// ---------------------------------------------------------------------------
// 103a. The afterimage/history emitter (`0x80AEA590..0x80AEB3D0`)
// ---------------------------------------------------------------------------
//
// One actor keeps a trail of `0x9F`-class effects behind it. The shared slots,
// all `// inferred:` from their use in this block only:
//
// - `+0x3D0 + 4*i` - the sixteen effect handles, `+0x828` the next free slot;
// - `+0x814` - the sample count handed to the emitters;
// - `+0x818` - the number of live samples of the fan emitters;
// - `+0x81C` - the mirror flag (0 mirrors along `-x`, non-zero along `+x`);
// - `+0x820` - the vertical mode (0 halves the table offset, non-zero keeps it);
// - `+0x824` - selects the second effect-record variant (`0x10001000`);
// - `+0x38F` - the byte forwarded to the spawn as its sixth argument.
//
// `0x80B31158` holds the seventeen signed spacings `0, +-32, +-64, ... +-256`
// that the fan emitters walk.

/// Deleting destructor of the trail actor: releases the engine part and frees.
///
/// `0x8015F800(actor, 0)` always runs for a non-null actor; `0x802B9280` only
/// when the `delete this` flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80aea590` at `0x80AEA590` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea590_FUN_80aea590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer; may be null.
/// * `free` - non-zero to release the memory after the sub-objects.
///
/// # Returns
/// The `actor` pointer, as the C++ deleting-destructor ABI expects.
///
/// # Side effects
/// Calls the engine release helper and, when `free > 0`, the allocator free.
///
/// # Safety
/// A non-null `actor` must be a live instance of this class.
///
/// # Confidence
/// high - the guard, both calls and the returned pointer are literal.
pub unsafe fn s_f_state_virtual_id_da_en_puku_destruct(actor: usize, free: u32) -> usize {
    if actor != 0 {
        call2(S_STATE_ID_DT, actor as u32, 0);
        if (free as i32) > 0 {
            call1(DL, actor as u32);
        }
    }
    actor
}

/// `pukupuku` matrix refresh using the actor's `+0xE54` vertical scale.
///
/// # Original
/// - Ghidra: `FUN_80ae63d0` at `0x80AE63D0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae63d0_FUN_80ae63d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` position, `+0x100..+0x104` angles,
///   `+0xE54` scale, `+0x7C` scratch matrix, `+0x544` render holder and
///   `+0x464..+0x46C` the offset vector.
///
/// # Side effects
/// Applies yaw, a `(0, +scale, 0)` translate, pitch, a `(0, -scale, 0)`
/// translate and roll, copies the matrix into `+0x544`, publishes the offset,
/// then writes the translation column of a four-row read-back into
/// `+0x60C..+0x614`.
///
/// # Safety
/// The actor and its render holder must be live.
///
/// # Confidence
/// high - the translate/rotation order, both scale signs and the three
/// `+0x0C/+0x1C/+0x2C` read-back slots are literal in the export.
pub unsafe fn refresh_matrix(this: usize) {
    let puku = DaEnPuku::at(this);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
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

    call4_f64_f64_f64(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        body.matrix_addr(),
    );

    w130_rotate(body.matrix_addr() as usize, M_MTX_YROT_M, angles[1]);

    let scale = puku.vertical_scale();
    let mut scale_up = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        read_f32(crate::platform::rel(ZERO)) as f64,
        scale as f64,
        read_f32(crate::platform::rel(ZERO)) as f64,
        scale_up.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scale_up.as_ptr() as u32,
        body.matrix_addr(),
    );

    w130_rotate(body.matrix_addr() as usize, M_MTX_XROT_M, angles[0]);

    let mut scale_down = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        read_f32(crate::platform::rel(ZERO)) as f64,
        -scale as f64,
        read_f32(crate::platform::rel(ZERO)) as f64,
        scale_down.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scale_down.as_ptr() as u32,
        body.matrix_addr(),
    );

    w130_rotate(body.matrix_addr() as usize, M_MTX_ZROT_M, angles[2]);

    call2(SCN_LEAF_SET_LOCAL_MTX, puku.model_addr(), body.matrix_addr());

    let mut offset = crate::platform::GuestLocal::new( [
        en.boyo_scale().x().to_bits(),
        en.boyo_scale().y().to_bits(),
        en.boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        puku.model_addr(),
        offset.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, puku.model_addr(), 0);
    call3(SCN_LEAF_SET_OPTION, puku.model_addr(), 2, 1);

    // 0x80AE6520: the read-back lands at r1+0x98; words 3, 7 and 11 are the
    // three translation rows.
    let mut rows = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        puku.model_addr(),
        3,
        rows.as_mut_ptr() as u32,
    );
    puku.effect_pos().set_x(f32::from_bits(rows[3]));
    puku.effect_pos().set_y(f32::from_bits(rows[7]));
    puku.effect_pos().set_z(f32::from_bits(rows[11]));
}

// --- 131b.4 `0x80AE69E0` pair-contact record builder, template B ------------

/// Fills one contact record from a partner actor and a two-float source point.
///
/// The side byte is [`da_en_iga_kuribo_execute_state_jump`]'s sibling test: `0x80064A30` over
/// `actors.x + +0xD0`. The record is written from the `0x80B30F18` per-side
/// word, the three `0x8042C1B8..C0` geometry constants, the two `0x80B31048`
/// template words and the `0x8009F630` slot. `+0x431` receives the partner's
/// `+0x6C` accessor byte.
///
/// # Original
/// - Ghidra: `FUN_80ae69e0` at `0x80AE69E0` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae69e0_FUN_80ae69e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the record owner; `+0x414..+0x432` is the record.
/// - `point_src`: source of the `+0x90`/`+0x94` position pair.
/// - `pair`: record whose `+4` is the partner actor.
///
/// # Returns
/// Always `1` (`li r3,1` at `0x80AE6B48`, kept through `_restgpr`).
///
/// # Side effects
/// Copies the position into the owner through `0x800954D0`, applies the side
/// animation code and writes the nine record words.
///
/// # Safety
/// The partner actor, its vtable and `point_src` must be live.
///
/// # Confidence
/// high - every offset, both template blocks and the slot call are literal; the
/// side byte is not bounds-checked in the original either.
pub unsafe fn fill_contact_record(this: usize, point_src: usize, pair: usize) -> u32 {
    let point_source = CheepCheepPointSource::at(point_src);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let partner = platform::read_u32(pair + 4) as usize;
    let partner_body = DBaseActor::at(partner as usize);
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (body.pos().x() + body.center_offset().x()) as f64,
        (partner_body.pos().x() + partner_body.center_offset().x()) as f64,
    ) as u8;

    // The first query runs before the effect even though its result is discarded.
    call1(vmethod(partner, VPTR, 0x6C), partner as u32);
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, point_source.unk_90());
    platform::write_u32(base + 4, point_source.unk_94());
    platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(RECORD_Z)));
    call2(D_EN_HITDAMAGE_EFFECT, this as u32, base as u32);

    let code = call1(
        vmethod(partner, VPTR, 0x3E8),
        partner as u32,
    );
    call3(D_ACTOR_SLIDE_COMBO_SE, partner as u32, code as i8 as u32, 0);

    let state = platform::read_u32(crate::platform::rel(CONTACT_DESC_A));
    let none = platform::read_u32(crate::platform::rel(CONTACT_DESC_NONE));
    let speed_x = crate::game::layouts::AgTblSideSpeedX::at(crate::platform::rel(SIDE_SPEED_X)).item_0(side as usize);
    let speed_y = platform::read_u32(0x8042_C1BC);
    let fall_limit = platform::read_u32(0x8042_C1C0);
    let accel = platform::read_u32(0x8042_C1B8);
    let slot = call1(D_EN_COMBO_CALC_PL_STAR_CNT, partner as u32);
    let killer = platform::read_u32(pair + 4);
    let class = call1(vmethod(killer as usize, VPTR, 0x6C), killer) as usize;
    let killer_slot = platform::read_u8(class);

    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(speed_x));
    en.set_death_speed_y(f32::from_bits(speed_y));
    en.set_death_fall_limit(f32::from_bits(fall_limit));
    en.set_death_accel(f32::from_bits(accel));
    en.set_death_state(state);
    en.set_death_unk_428(slot);
    en.set_death_unk_42c(none);
    en.set_death_variant(side);
    en.set_death_killer_slot(killer_slot);
    1
}
