//! `daEnIbaramushi_c`: 51 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;

/// Module data at `0x80B2_DE58`.
const TABLE_80B2DE58: usize = 0x80B2_DE58;
/// Module data at `0x80B2_DE38`.
const TABLE_80B2DE38: usize = 0x80B2_DE38;
/// Module data at `0x80B2_E160`.
const F32_80B2E160: usize = 0x80B2_E160;
/// Module data at `0x80B2_DE24`.
const F32_80B2DE24: usize = 0x80B2_DE24;
/// Module data at `0x80B2_DE28`.
const F32_80B2DE28: usize = 0x80B2_DE28;
/// Module data at `0x80B2_DE48`.
const CLIP_END_80B2DE48: usize = 0x80B2_DE48;
/// Module data at `0x80B2_DE44`.
const F32_80B2DE44: usize = 0x80B2_DE44;
/// Module data at `0x80B2_DE20`.
const F32_80B2DE20: usize = 0x80B2_DE20;
/// Module data at `0x80B2_E158`.
const F32_80B2E158: usize = 0x80B2_E158;
/// Module data at `0x80B2_E154`.
const F32_80B2E154: usize = 0x80B2_E154;
/// Module data at `0x80B7_3028`.
const DESC_80B73028: usize = 0x80B7_3028;
/// Module data at `0x80B2_DE28`.
const F32_80B2DE28_DE28: usize = 0x80B2_DE28;
/// Module data at `0x80B2_DE40`.
const F32_80B2DE40: usize = 0x80B2_DE40;
/// Module data at `0x80B2_DFB0`.
const TABLE_80B2DFB0: usize = 0x80B2_DFB0;
/// Module data at `0x80B2_DFC0`.
const TABLE_END_80B2DFC0: usize = 0x80B2_DFC0;
/// Module data at `0x80B2_DDFC`.
const F32_80B2DDFC: usize = 0x80B2_DDFC;
/// Module data at `0x80B2_DE00`.
const F32_80B2DE00: usize = 0x80B2_DE00;
/// Module data at `0x80B2_E10C`.
const F32_80B2E10C: usize = 0x80B2_E10C;
/// Module data at `0x80B2_DE04`.
const F32_80B2DE04: usize = 0x80B2_DE04;
/// Module data at `0x80B2_E060`.
const F32_80B2E060: usize = 0x80B2_E060;
/// Module data at `0x80B2_E0B8`.
const F32_80B2E0B8: usize = 0x80B2_E0B8;
/// Module data at `0x80B2_E050`.
const F32_80B2E050: usize = 0x80B2_E050;
/// Module data at `0x80B2_DE20`.
const F32_80B2DE20_DE20: usize = 0x80B2_DE20;
/// Module data at `0x80B2_E0BC`.
const F32_80B2E0BC: usize = 0x80B2_E0BC;
/// Module data at `0x80B2_E09C`.
const U32_80B2E09C: usize = 0x80B2_E09C;
/// Module data at `0x80B2_E0D8`.
const F32_80B2E0D8: usize = 0x80B2_E0D8;
/// Module data at `0x80B2_E100`.
const U8_80B2E100: usize = 0x80B2_E100;
use super::common_ag::*;
use crate::game::layouts::{AgContactRecord, AgHolder, AgOwnerChainNode, AgPlacementRow, DActor, DBaseActor, DaEnIbaramushi, DaEnIbaramushiBox, DaEnIbaramushiMotion, DaEnIbaramushiSmoke, FBase};

/// The float 0.0 (neutral value for rates, speeds and angles).
const ZERO: usize = 0x80B2_DE20;
/// The float 1.0.
const ONE: usize = 0x80B2_DE28;
/// The float 45.0, the clip rate when a walk clip starts.
const CLIP_RATE_45: usize = 0x80B2_DE40;
/// The float 40.0, the single timing entry the timing cursor starts on.
const TIMING_40: usize = 0x80B2_DE44;
/// Table of 36 eight-byte {start, end} walk clip records.
const CLIP_RECORDS: usize = 0x80B2_DE58;
/// Per-side, per-pair collision box index table.
const BOX_INDEX_TABLE: usize = 0x80B2_DE38;
/// End address of PART_TABLE.
const PART_TABLE_END: usize = 0x80B2_DFC0;
/// Model node ids for the placement rows, four per group.
const NODE_GROUPS: usize = 0x80B2_E068;
/// Float lift per sub-state, indexed by ladder_row_b.
const LIFT_TABLE: usize = 0x80B2_E0C0;
/// Byte table read by ibaramushi_step_height_or_flip_facing_80a7ab90 at stride two per side.
const SIDE_STATE_TABLE: usize = 0x80B2_E0CC;
/// Byte table giving the band written to ladder_row_a.
const PLACE_BAND_TABLE: usize = 0x80B2_E0D4;
/// The float 64.0 multiplied by the scale in ibaramushi_placement_x_from_sides_80a7a860.
const PLACEMENT_STEP: usize = 0x80B2_E0B4;
/// The float 5.0, the scale used by the node transform in ibaramushi_rebuild_placement_rows_and_node21_80a7a170.
const NODE_SCALE: usize = 0x80B2_E088;
/// The floats +1.0 and -1.0 per side.
const SIDE_SIGNS: usize = 0x80B2_E090;
/// The float 32.0 used by ibaramushi_set_speed_from_clip_rate_80a7a2c0.
const SPEED_SCALE: usize = 0x80B2_E098;
/// The float 4.0, the x offset of the ground probes.
const PROBE_OFFSET: usize = 0x80B2_E050;
/// The float 16.0, the height step between ground rows.
const GROUND_ROW_STEP: usize = 0x80B2_E0BC;
/// Flag byte: the shared smoke scales were seeded.
const SMOKE_SEEDED: usize = 0x80B7_3158;
/// The three shared smoke scale floats.
const SMOKE_SCALES: usize = 0x80B7_315C;
/// The model name ibaramushi.
const MODEL_NAME: usize = 0x80B4_C864;
/// The resource path g3d_ibaramushi_brres.
const MODEL_PATH: usize = 0x80B4_C84C;
/// The Wm_en_landsmoke_s effect name, spawned on landing.
const EFFECT_LANDSMOKE: usize = 0x80B4_C8A4;
/// Class vtable installed at +0x060 by the constructor.
const VTABLE_IBARAMUSHI: usize = 0x80B4_C8B8;
/// Helper vtable installed at +0xE74 by the constructor.
const HELPER_VTABLE: usize = 0x80B4_CB38;
/// Module data at `0x80B2_E168`.
const DATA_80B2E168: usize = 0x80B2_E168;
/// Module data at `0x80B2_E16C`.
const DATA_80B2E16C: usize = 0x80B2_E16C;
/// Module data at `0x80B2_E058`.
const DATA_80B2E058: usize = 0x80B2_E058;
/// Module data at `0x8042_9D40`.
const PTR_80429D40: usize = 0x8042_9D40;


/// Binds the `wait_A_LmRm` clip and enters the walking holder state.
///
/// The clip is selected by `side * 5 + variant` from the table at
/// `0x80B2DF78`, attached to `+0x584`, blended with `1.0`, and the holder's
/// `+0x1C` update is run. The rate is set to `1.0`, the state byte at
/// `+0xEA8` becomes 3, and the actor's vtable `+0x9C` runs before the matrix
/// is rebuilt.
///
/// # Original
/// - Ghidra: `FUN_80a7bb00` at `0x80A7BB00` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bb00_FUN_80a7bb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xEB0`-byte actor with side byte `+0xEA1` and type `+0xEA4`.
///
/// # Side effects
/// Rebinds one animation, advances the holder, writes state byte 3 and
/// rebuilds the matrix.
///
/// # Safety
/// The model, animation holder and clip table must be valid.
///
/// # Confidence
/// high - the table index, blend values and vtable slots are explicit; the
/// clip-table role is inferred from the `wait_A_LmRm` string family.
pub unsafe fn da_en_ibaramushi_initialize_state_wait(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    let side = crate::game::layouts::DaEnIbaramushi::at(actor as usize).ladder_pair() as usize;
    let variant = crate::game::layouts::DaEnIbaramushi::at(actor as usize).clip_variant() as usize;
    let clip_name = platform::read_u32(crate::platform::rel(PTR_WAIT_A_LMRM_80B2DF78) + (side * 5 + variant) * 4);
    let mut clip_slot = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + crate::game::layouts::DaEnIbaramushi::OFFSET_MODEL) as u32,
        clip_name,
    )]);
    call4(
        ANM_CHR_SET_ANM,
        ibara.walk_clip_addr(),
        ibara.node_holder_addr(),
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(DAT_80B2DE28)) as f64,
        ibara.node_holder_addr(),
        ibara.walk_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(DAT_80B2DDF8)) as f64,
        ibara.walk_clip_addr(),
    );

    let holder_vtable = platform::read_u32(crate::game::layouts::DaEnIbaramushi::at(actor as usize).node_holder_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize,
        ibara.node_holder_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(DAT_80B2DE20)) as f64,
        ibara.walk_clip_addr(),
    );
    crate::game::layouts::DaEnIbaramushi::at(actor as usize).set_unk_ea8(3);

    call1(
        vmethod(actor, VPTR, 0x9C),
        actor as u32,
    );
    platform::in_frame(crate::platform::rel(0x80A7_A030u32), || ibaramushi_rebuild_model_matrix_80a7a030(actor));
    call1(crate::platform::rel(FN_80A7A170), actor as u32);
}

/// Per-frame walk handler of the `0xEB0`-byte actor.
///
/// The body first runs the animation update at [`ibaramushi_advance_damage_clips_80a79df0`]. When the
/// footstep byte `+0xE9A` is set and the `+0xEA0` cooldown is clear, it arms a
/// `0x10`-frame cooldown, selects the `0x0800`/`0xF800` turn step from
/// `+0xEA1`, runs the side update, and plays footstep `0x1E1` through
/// [`ibaramushi_play_footstep_sound_80a7ae80`]. It then advances the walk clip at `+0x584` or, when the
/// `+0xE9E` countdown is active, decrements that countdown and rebuilds the
/// matrix.
///
/// # Original
/// - Ghidra: `FUN_80a7bbf0` at `0x80A7BBF0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bbf0_FUN_80a7bbf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xEB0`-byte actor with the walk clip at `+0x584`.
///
/// # Side effects
/// May write the cooldown, angle and timer fields; runs the holder update,
/// may play a sound and may switch to `0x80B73068`.
///
/// # Safety
/// The model, animation holders and vtable must be valid.
///
/// # Confidence
/// high - all branches, the two timer bytes and the state switch are explicit.
pub unsafe fn da_en_ibaramushi_execute_state_wait(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    platform::in_frame(crate::platform::rel(0x80A7_9DF0u32), || ibaramushi_advance_damage_clips_80a79df0(actor));

    if crate::game::layouts::DaEnIbaramushi::at(actor as usize).footstep() != 0 && crate::game::layouts::DaEnIbaramushi::at(actor as usize).footstep_cooldown() == 0 {
        crate::game::layouts::DaEnIbaramushi::at(actor as usize).set_footstep_cooldown(0x10);
        let step = if crate::game::layouts::DaEnIbaramushi::at(actor as usize).ladder_pair() != 0 {
            0xF800u16
        } else {
            0x0800u16
        };
        crate::game::layouts::DaEnIbaramushi::at(actor as usize).set_walk_step(step);
        platform::in_frame(crate::platform::rel(0x80A7_9CC0u32), || ibaramushi_set_damage_clip_by_index_80a79cc0(actor, 0, 1));
        platform::in_frame(crate::platform::rel(0x80A7_AE80u32), || ibaramushi_play_footstep_sound_80a7ae80(actor));
    }

    if crate::game::layouts::DaEnIbaramushi::at(actor as usize).turn_countdown() == 0 {
        call2_f64(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(DAT_80B2DDF8)) as f64,
            ibara.walk_clip_addr(),
        );
        if call1(FANM_IS_STOP, ibara.walk_clip_addr()) == 0 {
            let holder_vtable = platform::read_u32(crate::game::layouts::DaEnIbaramushi::at(actor as usize).node_holder_addr() as usize) as usize;
            call1(
                platform::read_u32(holder_vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize,
                ibara.node_holder_addr(),
            );
            platform::in_frame(crate::platform::rel(0x80A7_A030u32), || ibaramushi_rebuild_model_matrix_80a7a030(actor));
            call1(crate::platform::rel(FN_80A7A170), actor as u32);
        } else if call1(crate::platform::rel(FN_80A7ACA0), actor as u32) == 0 {
            call2_f64(
                FANM_SET_FRAME,
                platform::read_f32(crate::platform::rel(DAT_80B2DE20)) as f64,
                ibara.walk_clip_addr(),
            );
            platform::in_frame(crate::platform::rel(0x80A7_A030u32), || ibaramushi_rebuild_model_matrix_80a7a030(actor));
            call1(crate::platform::rel(FN_80A7A170), actor as u32);
        } else {
            call2(
                vmethod(actor, VPTR, 0xD4),
                actor as u32,
                crate::platform::rel(DESC_80B73068) as u32,
            );
        }
    } else {
        crate::game::layouts::DaEnIbaramushi::at(actor as usize).set_turn_countdown(crate::game::layouts::DaEnIbaramushi::at(actor as usize).turn_countdown().wrapping_sub(1));
        platform::in_frame(crate::platform::rel(0x80A7_A030u32), || ibaramushi_rebuild_model_matrix_80a7a030(actor));
        call1(crate::platform::rel(FN_80A7A170), actor as u32);
    }
}

/// Selects one `walk_st_*`/`walk_ed_*` clip pair from the in-REL table.
///
/// # Original
/// - Ghidra: `FUN_80a7bd30` at `0x80A7BD30` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bd30_FUN_80a7bd30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side, `+0xEA1..+0xEA3` the three
///   sub-state bytes, `+0x540` the model, `+0x544` the node holder and
///   `+0x584` the animation holder.
///
/// # Side effects
/// Computes the table entry as `0x80B2DE58 + side*0x90 + ea1*0x48 +
/// ea2*0x18 + ea3*8`, stores the `walk_ed_*` word's address in `+0x614`,
/// binds and starts the clip at rate `45.0`, refreshes `+0xE9B`/`+0xE9C`/
/// `+0xEA6`/`+0x618`, and clears the `+0xEA8` bit of the selected index.
///
/// # Safety
/// The model and both holders must be live.
///
/// # Confidence
/// medium - the index arithmetic is literal (`mulli 0x90/0x48/0x18`, `slwi 3`);
/// the field roles come from the sibling `pukupuku` block.
pub unsafe fn da_en_ibaramushi_initialize_state_walk(this: usize) {
    let ibara = DaEnIbaramushi::at(this);
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let sub1 = crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_pair() as usize;
    let sub2 = crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_row_a() as usize;
    let sub3 = crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_row_b() as usize;

    let entry = crate::platform::rel(TABLE_80B2DE58) + side * 0x90 + sub1 * 0x48 + sub2 * 0x18 + sub3 * 0x08;
    let clip = platform::read_u32(entry);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_clip_name_cursor((entry + 4) as u32);

    let anim = call2(RES_FILE_GET_RES_ANM_CHR, (this + crate::game::layouts::DaEnIbaramushi::OFFSET_MODEL) as u32, clip);
    let mut attach = crate::platform::GuestLocal::at_frame(8, [anim]);
    call4(
        ANM_CHR_SET_ANM,
        ibara.walk_clip_addr(),
        ibara.node_holder_addr(),
        attach.as_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ONE)) as f64,
        ibara.node_holder_addr(),
        ibara.walk_clip_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE)) as f64,
        ibara.walk_clip_addr(),
    );
    w131_vt(ibara.node_holder_addr() as usize, 0x1C);
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(ZERO)) as f64,
        ibara.walk_clip_addr(),
    );

    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_frame_restart_pending(0);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(0);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_clip_steps(crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea5());
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_timing_cursor(crate::platform::rel(TIMING_40) as u32);

    let rate = read_f32(crate::platform::rel(CLIP_RATE_45));
    call2_f64(crate::platform::rel(W131_FN_80A7A2C0), rate as f64, this as u32);
    call2_f64(crate::platform::rel(W131_FN_80A7A360), rate as f64, this as u32);

    // 0x80A7BE54: `lbzx` from the per-side index table, then clear that bit.
    let side = crate::game::layouts::DActor::at(this).facing() as usize;
    let sub1 = ibara.ladder_pair() as usize;
    let index = platform::read_u8(crate::platform::rel(TABLE_80B2DE38) + side * 2 + sub1);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea8() & !1u8.checked_shl(index as u32 & 63).unwrap_or(0));
    call1(
        D_CC_RELEASE,
        (this + crate::game::layouts::DaEnIbaramushi::OFFSET_BOX_LIST + index as usize * 0xA4) as u32,
    );
    call1(crate::platform::rel(W131_FN_80A7A030), this as u32);
    call1(crate::platform::rel(W131_FN_80A7A170), this as u32);
}

// --- 126b.3 `0x80A7C600` `daEnIbaramushi_c` sway -----------------------------

/// Advances the sway phase and publishes the antiphase `1.0 +/- 0.125*sin`
/// scale pair.
///
/// The state step runs first ([`ibaramushi_advance_damage_clips_80a79df0`]), then `+0xE98` advances by `0x800`
/// (1/8 turn) and the heading `+0x100` by `0x300`. Four shared updates follow
/// (`0x8006CDE0`, [`d_en_pos_move`] through the stage helper, `0x80097170` with
/// unit weight at `this+0xAC`, and the sine envelope [`ibaramushi_advance_sine_envelope_80a79630`] on
/// `this+0xE64`). The freshly written phase then drives
/// `+0x6AC = 1.0 + t` and `+0x6B0 = 1.0 - t`.
///
/// # Original
/// - Ghidra: `FUN_80a7c600` at `0x80A7C600` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7c600_FUN_80a7c600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnIbaramushi_c` actor; `+0xE98` the `s16` sway phase,
///   `+0x100` the `s16` heading, `+0xE64` the envelope record.
///
/// # Side effects
/// Writes `+0xE98`, `+0x100`, `+0x6AC`, `+0x6B0` and the envelope record; calls
/// the five helpers above and `0x80237BD0`.
///
/// # Safety
/// The actor and its `+0xE64` envelope record must be live.
///
/// # Confidence
/// high - the `0x800`/`0x300` steps, the unit-weight call, the `0.125` amplitude
/// and both `1.0` bases are literal; the `qr3` load is the pinned u16 widen.
pub unsafe fn da_en_ibaramushi_execute_state_die_fumi_fall(this: usize) {
    let body = DBaseActor::at(this);
    let ibara = DaEnIbaramushi::at(this);
    platform::in_frame(crate::platform::rel(0x80A7_9DF0u32), || ibaramushi_advance_damage_clips_80a79df0(this));

    let phase = (crate::game::layouts::DaEnIbaramushi::at(this as usize).sway_phase() as i16).wrapping_add(0x800);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_sway_phase(phase as u16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_add(0x300) as u16) as i16);

    let _ = call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    let _ = call1(D_EN_POS_MOVE, this as u32);
    let _ = call3_f64(DO_STUFF_AND_MARK_DEAD, 1.0, this as u32, body.pos().addr);
    platform::in_frame(crate::platform::rel(0x80A7_9630u32), || ibaramushi_advance_sine_envelope_80a79630(ibara.envelope_addr() as usize));

    let sway = read_f32(crate::platform::rel(F32_80B2E160))
        * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(F32_80B2DE24)));
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_sway_scale_plus(read_f32(crate::platform::rel(F32_80B2DE28)) + sway);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_sway_scale_minus(read_f32(crate::platform::rel(F32_80B2DE28)) - sway);
}

/// Advances the `0xEB0` walker's clip chain for one frame.
///
/// The actor carries two parallel clip cursors: `+0x614` walks a list of clip
/// names and `+0x618` walks the matching frame-time floats. Both point into the
/// shipped tables at `0x80B2DE58` (36 eight-byte `{start, end}` clip records)
/// and `0x80B2DE44` (the single `40.0` timing entry, terminated by the address
/// `0x80B2DE48`). The record is selected by four bytes:
///
/// ```text
/// index = +0x348 * 18 + +0xEA1 * 9 + old(+0xEA3) * 3 + old(+0xEA2)
/// ```
///
/// which is the byte arithmetic `0x24`/`0x12`/`6`/`2` of the export multiplied
/// by the record size. The body also:
///
/// * on entry to the state (`+0xE9A != 0 && +0xEA0 == 0`) seeds `+0xEA0 = 0x10`,
///   the `+0xE92` halfword step and, when the clip pointer is already at the end
///   marker, plays the landing sound `0x1E2`, the `Wm_en_landsmoke_s` effect and
///   advances the pair/row ladder (`+0xEA1` toggle, `+0xEA2`/`+0xEA3` swap,
///   `+0x348` flip) before rebinding the animation;
/// * while `+0xE9E == 0`, runs the clip/landing machine `+0xEA6` times, which
///   either plays the next name of the current list, or, once the timing cursor
///   reaches the end marker, asks [`ibaramushi_step_height_or_flip_facing_80a7ab90`] whether the ladder can advance
///   and rebinds the start clip of the newly selected record;
/// * otherwise counts `+0xE9E` down and only refreshes the matrix.
///
/// # Original
/// - Ghidra: `FUN_80a7bec0` at `0x80A7BEC0` (1464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bec0_FUN_80a7bec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_19` prologue call (`0x802DCD54`); `r3` is
///   the incoming walker (`mr r23,r3`), not a helper return.
///
/// # Arguments
/// - `this`: the `0xEB0`-byte walker, passed in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x5B8`, `+0x614`/`+0x618`, `+0xE80`, `+0xE8`,
/// `+0xE92`, `+0xE9B..+0xE9E`, `+0xEA0..+0xEA3`, `+0xEA6` and `+0xEA8`; rebinds
/// animations through `0x801651F0`/`0x80169F80`/`0x801680E0`/`0x80168FE0`,
/// runs the holder's `+0x1C` and the actor's `+0x9C`/`+0xD4` virtual slots,
/// plays sound `0x1E2` and spawns `Wm_en_landsmoke_s`.
///
/// # Safety
/// The actor must be a constructed `0xEB0`-byte walker whose `0x540`/`0x544`/
/// `0x584` holders and `+0x618` clip cursor are valid, and the `+0xD1C`
/// collision boxes (stride `0xA4`) must be initialised.
///
/// # Confidence
/// medium - all 366 instructions decode and every table, name list, sound id
/// and constant was re-read from the image; the meaning of the `+0xE92` step and
/// of the `+0xEA0`/`+0xEA1`/`+0xEA2`/`+0xEA3` ladder is read from this body's
/// use only, and the `+0x618` end marker doubles as the address of `0.25f`.
pub unsafe fn da_en_ibaramushi_execute_state_walk(this: usize) {
    let body = DBaseActor::at(this);
    let ibara = DaEnIbaramushi::at(this);
    crate::platform::call1(crate::platform::rel(0x80A7_9DF0usize), this as u32);

    // observed: `lbz r24,0xEA6` - the loop count of the clip machine.
    let frames = crate::game::layouts::DaEnIbaramushi::at(this as usize).clip_steps();
    let mut mode = frames;

    if crate::game::layouts::DaEnIbaramushi::at(this as usize).footstep() != 0
        && crate::game::layouts::DaEnIbaramushi::at(this as usize).footstep_cooldown() == 0
    {
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_footstep_cooldown(0x10);
        // observed: `addi r5,r0,2048` / `addi r5,r0,-2048` by the `+0xEA1` bit.
        let mut step: i32 =
            if crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_pair() != 0 {
                -0x800
            } else {
                0x800
            };
        // observed: `cmpl` of `+0x618` against `0x80B2DE48`.
        let at_end = crate::game::layouts::DaEnIbaramushi::at(this as usize).timing_cursor()
            as usize
            == crate::platform::rel(CLIP_END_80B2DE48);
        if at_end {
            step = -step;
        }
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_walk_step(step as u16);

        if at_end {
            // observed: `lbz r0,0xE9B` / `beq` / the `+0xE80` frame restart.
            if crate::game::layouts::DaEnIbaramushi::at(this as usize).frame_restart_pending() != 0
            {
                call2_f64(
                    FANM_SET_FRAME,
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).frame_restart() as f64,
                    ibara.walk_clip_addr(),
                );
                crate::game::layouts::DaEnIbaramushi::at(this as usize)
                    .set_frame_restart_pending(0);
            }
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_5b8(3);
            // observed: `addi r3,r3,1` / `rlwinm r3,r3,0,31,31`.
            let pair = crate::game::layouts::DaEnIbaramushi::at(this as usize)
                .ladder_pair()
                .wrapping_add(1)
                & 1;
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_pair(pair);
            // observed: the `+0x348` toggle, then the `+0xEA2`/`+0xEA3` swap.
            if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
                crate::game::layouts::DActor::at(this as usize).set_facing(1);
            } else {
                crate::game::layouts::DActor::at(this as usize).set_facing(0);
            }
            let old_a2 = crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_row_a();
            let old_a3 = crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_row_b();
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_b(old_a2);
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_a(old_a3);
            // observed: `mulli 144` / `mulli 72` / `mulli 24` / `rlwinm 3`.
            let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            let index = side * 18 + pair as usize * 9 + old_a3 as usize * 3 + old_a2 as usize;
            // `+0x614` starts on the *end* name of the record (record + 4).
            crate::game::layouts::DaEnIbaramushi::at(this as usize)
                .set_clip_name_cursor((crate::platform::rel(CLIP_RECORDS) + index * 8 + 4) as u32);
            crate::game::layouts::DaEnIbaramushi::at(this as usize)
                .set_timing_cursor(crate::platform::rel(F32_80B2DE44) as u32);
            crate::platform::guest_fn!(crate::platform::rel(0x80A7_A2C0usize), fn(f64, usize))(
                read_f32(crate::platform::rel(F32_80B2DE44)) as f64,
                this,
            );
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(1);
            // observed: the `(side, pair)` collision-box bit and its `0xA4` box.
            let bit =
                platform::read_u8(crate::platform::rel(BOX_INDEX_TABLE) + side * 2 + pair as usize);
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(
                crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea8()
                    & !1u8.checked_shl(bit as u32 & 63).unwrap_or(0),
            );
            call1(
                D_CC_RELEASE,
                (this + crate::game::layouts::DaEnIbaramushi::OFFSET_BOX_LIST + bit as usize * 0xA4)
                    as u32,
            );
        } else {
            mode = 2;
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_clip_steps(2);
        }

        crate::platform::call3(crate::platform::rel(0x80A7_9CC0usize), this as u32, 0, 1);
        crate::platform::call1(crate::platform::rel(0x80A7_AE80usize), this as u32);
    }

    if crate::game::layouts::DaEnIbaramushi::at(this as usize).turn_countdown() == 0 {
        let neutral = read_f32(crate::platform::rel(F32_80B2DE20));
        let smoke_scale = read_f32(crate::platform::rel(F32_80B2E158));
        let smoke_lift = read_f32(crate::platform::rel(F32_80B2E154));

        let mut remaining = mode as u32;
        loop {
            // observed: the landing block is gated by `+0xE9B`, the `+0xE7C`
            // countdown and the clip pointer being exactly at the end marker.
            if crate::game::layouts::DaEnIbaramushi::at(this as usize).frame_restart_pending() == 0
                && !(crate::platform::call1(crate::platform::rel(0x80A7_A3C0usize), this as u32)
                    != 0)
                && crate::game::layouts::DaEnIbaramushi::at(this as usize).timing_cursor() as usize
                    == crate::platform::rel(CLIP_END_80B2DE48)
            {
                // observed: `lfs f1,+0xE80` / `bl 0x80168080` / `stfs +0xE80`.
                let frame = call1_ret_f32(BANM_GET_FRAME, ibara.walk_clip_addr());
                crate::game::layouts::DaEnIbaramushi::at(this as usize).set_frame_restart(frame);
                crate::game::layouts::DBaseActor::at(this as usize)
                    .speed()
                    .set_x(neutral);
                crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(3);
                // observed: `lwz r12,0x60` / `lwz r12,0x9C` / `mtspr 9`.
                call1(vmethod(this, VPTR, 0x9C), this as u32);
                crate::game::layouts::DaEnIbaramushi::at(this as usize)
                    .set_frame_restart_pending(1);
                // observed: `lwz r19,-25252(0x80530000)` = `_DAT_80429D5C`.
                let sound = platform::read_u32(DAT_80429D5C);
                let mut point = crate::platform::GuestLocal::new([0u32; 3]);
                call2(
                    D_AUDIO_CVT_SND_OBJCT_POS,
                    point.as_mut_ptr() as u32,
                    body.pos().addr,
                );
                call4(
                    SND_OBJCT_CMN_EMY_START_SOUND,
                    sound,
                    0x1E2,
                    point.as_mut_ptr() as u32,
                    0,
                );
                // observed: the smoke point is the `(side, pair)` `0x688` record
                // with its y biased by `0x80B2E154`.
                let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
                let pair =
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_pair() as usize;
                let bit =
                    platform::read_u8(crate::platform::rel(BOX_INDEX_TABLE) + side * 2 + pair);
                let record = this + bit as usize * 0xC + 0x688;
                let mut smoke = crate::platform::GuestLocal::new([0u32; 3]);
                write_f32(smoke.as_mut_ptr() as usize, read_f32(record));
                write_f32(
                    smoke.as_mut_ptr() as usize + 4,
                    DaEnIbaramushiSmoke::at(record as usize).y() - smoke_lift,
                );
                write_f32(
                    smoke.as_mut_ptr() as usize + 8,
                    DaEnIbaramushiSmoke::at(record as usize).z(),
                );
                // observed: `lbu 0x80B73158` seeds the three shared scales once.
                if platform::read_u8(crate::platform::rel(SMOKE_SEEDED)) == 0 {
                    write_f32(crate::platform::rel(SMOKE_SCALES), smoke_scale);
                    crate::game::layouts::AgTblSmokeScales::at(crate::platform::rel(SMOKE_SCALES))
                        .set_word_4_f32(smoke_scale);
                    crate::game::layouts::AgTblSmokeScales::at(crate::platform::rel(SMOKE_SCALES))
                        .set_word_8_f32(smoke_scale);
                    platform::write_u8(crate::platform::rel(SMOKE_SEEDED), 1);
                }
                call5(
                    M_EF_CREATE_EFFECT,
                    crate::platform::rel(EFFECT_LANDSMOKE) as u32,
                    0,
                    smoke.as_mut_ptr() as u32,
                    0,
                    crate::platform::rel(SMOKE_SCALES) as u32,
                );
            }

            // observed: `bl 0x8006CD40` then `bl 0x80169020(+0x584)`.
            call1(D_BASE_ACTOR_POS_MOVE, this as u32);
            let busy = call1(FANM_IS_STOP, ibara.walk_clip_addr());
            if busy == 0 {
                // observed: the holder's `+0x1C` slot, then the matrix pair.
                let holder = platform::read_u32(
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).node_holder_addr()
                        as usize,
                ) as usize;
                call1(
                    AgHolder::at(holder as usize).unk_1c() as usize,
                    ibara.node_holder_addr(),
                );
                crate::platform::call1(crate::platform::rel(0x80A7_A030usize), this as u32);
                crate::platform::call1(crate::platform::rel(0x80A7_A170usize), this as u32);
            } else {
                let cursor = crate::game::layouts::DaEnIbaramushi::at(this as usize).timing_cursor()
                    as usize;
                if cursor >= crate::platform::rel(CLIP_END_80B2DE48) {
                    // observed: `bl 0x80A7AB90` and the `+0xD4` refusal path.
                    if crate::platform::call1(crate::platform::rel(0x80A7_AB90usize), this as u32)
                        == 0
                    {
                        w157_set_state(this, crate::platform::rel(DESC_80B73028));
                    } else {
                        // observed: the start name of the current record, the
                        // `1` flag, and the `45.0`/`40.0` blend pair.
                        let side =
                            crate::game::layouts::DActor::at(this as usize).facing() as usize;
                        let pair = crate::game::layouts::DaEnIbaramushi::at(this as usize)
                            .ladder_pair() as usize;
                        let old_a2 = crate::game::layouts::DaEnIbaramushi::at(this as usize)
                            .ladder_row_a() as usize;
                        let old_a3 = crate::game::layouts::DaEnIbaramushi::at(this as usize)
                            .ladder_row_b() as usize;
                        let index = side * 18 + pair * 9 + old_a2 * 3 + old_a3;
                        let record = crate::platform::rel(CLIP_RECORDS) + index * 8;
                        let name = platform::read_u32(record);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize)
                            .set_clip_name_cursor((record + 4) as u32);
                        let mut clip = crate::platform::GuestLocal::at_frame(
                            8,
                            call2(
                                RES_FILE_GET_RES_ANM_CHR,
                                (this + crate::game::layouts::DaEnIbaramushi::OFFSET_MODEL) as u32,
                                name,
                            ),
                        );
                        call4(
                            ANM_CHR_SET_ANM,
                            ibara.walk_clip_addr(),
                            ibara.node_holder_addr(),
                            (clip.as_mut_ptr() as *mut u32) as u32,
                            1,
                        );
                        call3_f64(
                            MDL_SET_ANM,
                            read_f32(crate::platform::rel(F32_80B2DE28_DE28)) as f64,
                            ibara.node_holder_addr(),
                            ibara.walk_clip_addr(),
                        );
                        call2_f64(
                            BANM_SET_RATE,
                            read_f32(crate::platform::rel(F32_80B2DE28_DE28)) as f64,
                            ibara.walk_clip_addr(),
                        );
                        let holder = platform::read_u32(
                            crate::game::layouts::DaEnIbaramushi::at(this as usize)
                                .node_holder_addr() as usize,
                        ) as usize;
                        call1(
                            AgHolder::at(holder as usize).unk_1c() as usize,
                            ibara.node_holder_addr(),
                        );
                        call2_f64(FANM_SET_FRAME, neutral as f64, ibara.walk_clip_addr());
                        crate::game::layouts::DaEnIbaramushi::at(this as usize)
                            .set_frame_restart_pending(0);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(0);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_clip_steps(
                            crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea5(),
                        );
                        crate::game::layouts::DaEnIbaramushi::at(this as usize)
                            .set_timing_cursor(crate::platform::rel(F32_80B2DE44) as u32);
                        crate::platform::guest_fn!(
                            crate::platform::rel(0x80A7_A2C0usize),
                            fn(f64, usize)
                        )(
                            read_f32(crate::platform::rel(F32_80B2DE40)) as f64, this
                        );
                        crate::platform::guest_fn!(
                            crate::platform::rel(0x80A7_A360usize),
                            fn(f64, usize)
                        )(
                            read_f32(crate::platform::rel(F32_80B2DE40)) as f64, this
                        );
                        let bit = platform::read_u8(
                            crate::platform::rel(BOX_INDEX_TABLE) + side * 2 + pair,
                        );
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(
                            crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea8()
                                & !1u8.checked_shl(bit as u32 & 63).unwrap_or(0),
                        );
                        call1(
                            D_CC_RELEASE,
                            (this
                                + crate::game::layouts::DaEnIbaramushi::OFFSET_BOX_LIST
                                + bit as usize * 0xA4) as u32,
                        );
                        crate::platform::call1(crate::platform::rel(0x80A7_A030usize), this as u32);
                        crate::platform::call1(crate::platform::rel(0x80A7_A170usize), this as u32);
                    }
                    // Both paths branch to the epilogue, skipping the r24 decrement.
                    return;
                } else {
                    // observed: play the next name of the current list.
                    let name_cursor = crate::game::layouts::DaEnIbaramushi::at(this as usize)
                        .clip_name_cursor() as usize;
                    crate::game::layouts::DaEnIbaramushi::at(this as usize)
                        .set_clip_name_cursor((name_cursor + 4) as u32);
                    let name = platform::read_u32(name_cursor);
                    let mut clip = crate::platform::GuestLocal::at_frame(
                        0xC,
                        call2(
                            RES_FILE_GET_RES_ANM_CHR,
                            (this + crate::game::layouts::DaEnIbaramushi::OFFSET_MODEL) as u32,
                            name,
                        ),
                    );
                    call4(
                        ANM_CHR_SET_ANM,
                        ibara.walk_clip_addr(),
                        ibara.node_holder_addr(),
                        (clip.as_mut_ptr() as *mut u32) as u32,
                        1,
                    );
                    call3_f64(
                        MDL_SET_ANM,
                        read_f32(crate::platform::rel(F32_80B2DE28_DE28)) as f64,
                        ibara.node_holder_addr(),
                        ibara.walk_clip_addr(),
                    );
                    call2_f64(
                        BANM_SET_RATE,
                        read_f32(crate::platform::rel(F32_80B2DE28_DE28)) as f64,
                        ibara.walk_clip_addr(),
                    );
                    let holder = platform::read_u32(
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).node_holder_addr()
                            as usize,
                    ) as usize;
                    call1(
                        AgHolder::at(holder as usize).unk_1c() as usize,
                        ibara.node_holder_addr(),
                    );
                    if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9c() == 0 {
                        call2_f64(FANM_SET_FRAME, neutral as f64, ibara.walk_clip_addr());
                    }
                    // observed: `lfs f28,0(r19)` / `addi r0,r19,4` / `stw +0x618`.
                    let frame = read_f32(cursor);
                    crate::game::layouts::DaEnIbaramushi::at(this as usize)
                        .set_timing_cursor((cursor + 4) as u32);
                    crate::platform::guest_fn!(
                        crate::platform::rel(0x80A7_A2C0usize),
                        fn(f64, usize)
                    )(frame as f64, this);
                    crate::platform::guest_fn!(
                        crate::platform::rel(0x80A7_A360usize),
                        fn(f64, usize)
                    )(frame as f64, this);
                    if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9c() != 0 {
                        let _ = (crate::platform::call1(
                            crate::platform::rel(0x80A7_A3C0usize),
                            this as u32,
                        ) != 0);
                    }
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(0);
                    crate::platform::call1(crate::platform::rel(0x80A7_A030usize), this as u32);
                    crate::platform::call1(crate::platform::rel(0x80A7_A170usize), this as u32);
                }
            }

            // observed: `addic. r24,r24,-1` / `bc 4,2` back to the block entry.
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    } else {
        // observed: `addi r0,r3,-1` / `stb` then only the matrix pair.
        let next = crate::game::layouts::DaEnIbaramushi::at(this as usize)
            .turn_countdown()
            .wrapping_sub(1);
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_turn_countdown(next);
        crate::platform::call1(crate::platform::rel(0x80A7_A030usize), this as u32);
        crate::platform::call1(crate::platform::rel(0x80A7_A170usize), this as u32);
    }
}


/// Binds both damage animation clips used by the `ibaramushi` actor.
///
/// Observed sequence: reset the model holder at `+0x524`, allocate
/// `ibaramushi`/`g3d_ibaramushi_brres`, bind the `wait_A_LmRm` model pair, then
/// bind the `damage` clip into the holders at `+0x5BC` and `+0x5E8`. The
/// final byte at `+0xEA7` is set to `0xFF` (no damage-state index selected).
///
/// The stack frame is modelled explicitly for the same reason as
/// [`crasher_bind_model_and_anims_80a48390`]: the original passes overlapping local-word pairs.
///
/// # Original
/// - Ghidra: `FUN_80a79b60` at `0x80A79B60` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79b60_FUN_80a79b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- ibaramushi actor; model holder at `+0x524`.
///
/// # Side effects
/// Allocates resources, writes actor fields, and calls two virtual slots.
///
/// # Safety
/// `actor` must be a fully constructed ibaramushi actor.
///
/// # Confidence
/// high - every call and store is explicit; the class name comes from the
/// resource strings in the export.
pub unsafe fn ibaramushi_bind_model_and_damage_clips_80a79b60(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    let mut frame = crate::platform::GuestLocal::new( [0u32; 16]);
    let frame_base = frame.as_mut_ptr() as usize + 0x40;

    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        ibara.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(MODEL_NAME as u32), // "ibaramushi"
        crate::platform::rel(MODEL_PATH as u32), // "g3d_ibaramushi_brres"
    );
    ibara.set_model(resource);

    let model = call2(RES_FILE_GET_RES_MDL, (actor + DaEnIbaramushi::OFFSET_MODEL) as u32, crate::platform::rel(MODEL_NAME as u32));
    platform::write_u32(frame_base - 0x20, model);

    call6(
        MDL_CREATE,
        ibara.node_holder_addr(),
        (frame_base - 0x20) as u32,
        ibara.unk_524_addr(),
        0x227,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, ibara.node_holder_addr());

    let wait_animation = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnIbaramushi::OFFSET_MODEL) as u32, crate::platform::rel(0x80B4_C870));
    platform::write_u32(frame_base - 0x28, wait_animation);
    platform::write_u32(frame_base - 0x24, model);
    call5(
        ANM_CHR_CREATE,
        ibara.walk_clip_addr(),
        (frame_base - 0x24) as u32,
        (frame_base - 0x28) as u32,
        ibara.unk_524_addr(),
        0,
    );

    // `PTR_s_damage_80b2dfa0` is a pointer variable; the value stored there is
    // the "damage" string address.
    let damage_name = platform::read_u32(crate::platform::rel(PTR_S_DAMAGE_80B2DFA0));
    let damage_animation = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (actor + DaEnIbaramushi::OFFSET_MODEL) as u32, damage_name);
    platform::write_u32(frame_base - 0x30, damage_animation);
    platform::write_u32(frame_base - 0x2C, model);
    call6(
        ANM_TEX_PAT_CREATE,
        ibara.damage_clip_a_addr(),
        (frame_base - 0x2C) as u32,
        (frame_base - 0x30) as u32,
        ibara.unk_524_addr(),
        0,
        1,
    );

    let second_animation = call2(RES_FILE_GET_RES_ANM_TEX_SRT, (actor + DaEnIbaramushi::OFFSET_MODEL) as u32, damage_name);
    platform::write_u32(frame_base - 0x38, second_animation);
    platform::write_u32(frame_base - 0x34, model);
    call6(
        ANM_TEX_SRT_CREATE,
        ibara.damage_clip_b_addr(),
        (frame_base - 0x34) as u32,
        (frame_base - 0x38) as u32,
        ibara.unk_524_addr(),
        0,
        1,
    );

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, ibara.unk_524_addr());
    ibara.set_damage_index(0xFF);
}

/// Switches the ibaramushi actor to one of its indexed damage animations.
///
/// `index` selects an entry from the clip-name table at `0x80B2DFA0`, stores
/// the index at `+0xEA7`, binds the clip to the two animation holders at
/// `+0x5BC` and `+0x5E8`, and advances each holder through virtual slot
/// `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80a79cc0` at `0x80A79CC0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79cc0_FUN_80a79cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- ibaramushi actor.
/// * `index` Ã¢-- damage-clip index; also stored as a byte at `+0xEA7`.
/// * `param_3` Ã¢-- fourth argument forwarded unchanged to both bind helpers.
///
/// # Side effects
/// Writes the damage index, binds two animations, and calls two virtual slots.
///
/// # Safety
/// `index` must address a valid entry in the clip table, and `actor` must be
/// fully constructed.
///
/// # Confidence
/// high - the table read, index store, bind calls and virtual calls are all
/// explicit; the meaning of `param_3` is unresolved.
pub unsafe fn ibaramushi_set_damage_clip_by_index_80a79cc0(actor: usize, index: i32, param_3: u32) {
    let ibara = DaEnIbaramushi::at(actor);
    let name = platform::read_u32(crate::platform::rel(PTR_S_DAMAGE_80B2DFA0) + index as usize * 4);
    ibara.set_damage_index(index as u8);

    // The export declares `local_14[2]` but only writes element 0; the second
    // word is left uninitialised. It is zeroed here so the translation is
    // deterministic.
    let mut first = crate::platform::GuestLocal::new( [0u32; 2]);
    first[0] = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (actor + DaEnIbaramushi::OFFSET_MODEL) as u32, name);
    call5(
        ANM_TEX_PAT_SET_ANM,
        ibara.damage_clip_a_addr(),
        ibara.node_holder_addr(),
        first.as_mut_ptr() as u32,
        0,
        param_3,
    );

    let vtable = platform::read_u32(ibara.node_holder_addr() as usize) as usize;
    let update = platform::read_u32(vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize;
    call2(update, ibara.node_holder_addr(), ibara.damage_clip_a_addr());

    let mut second = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_TEX_SRT, (actor + DaEnIbaramushi::OFFSET_MODEL) as u32, name));
    call5(
        ANM_TEX_SRT_SET_ANM,
        ibara.damage_clip_b_addr(),
        ibara.node_holder_addr(),
        ((second.as_mut_ptr() as *mut u32)) as u32,
        0,
        param_3,
    );

    let vtable = platform::read_u32(ibara.node_holder_addr() as usize) as usize;
    let update = platform::read_u32(vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize;
    call2(update, ibara.node_holder_addr(), ibara.damage_clip_b_addr());
}

// ---------------------------------------------------------------------------
// 18d. `0xEB0`-byte actor constructor (`0x80A79460`)
// ---------------------------------------------------------------------------

/// Allocates and constructs one `0xEB0`-byte actor.
///
/// Observed layout: class vtable `0x80B4C8B8` at `+0x060`, a model block at
/// `+0x524`, a model holder at `+0x544`, an animation holder at `+0x584`
/// rewritten to `0x80B330E0`, two `0x803295D8`/`0x80329548` and
/// `0x803295D8`/`0x80329578` pairs around `+0x5BC` and `+0x5E8`, an animation
/// node at `+0x614`, four containers through `0x802DC9A0` at `+0x628`,
/// `+0x688`, `+0x6B4` and `+0xD1C`, and a self-referential helper at
/// `+0xE74`/`+0xE78`.
///
/// `// inferred:` this is the constructor of the `switch`-model block that
/// starts at `0x80A771D0`; the export does not name the class, so the Rust
/// keeps the address name.
///
/// # Original
/// - Ghidra: `FUN_80a79460` at `0x80A79460` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79460_FUN_80a79460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor, four container
/// constructors and six holder initialisers.
///
/// # Safety
/// The allocator, the constructors and the container constructors must be
/// callable.
///
/// # Confidence
/// high for the construction flow - every store and argument is explicit;
/// medium for the class label, which is only adjacent-block evidence.
pub unsafe fn da_en_ibaramushi_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0xEB0) as usize;
    let ibara = DaEnIbaramushi::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_IBARAMUSHI as u32)); // class vtable
        call1(D_HEAP_ALLOCATOR_CT, ibara.unk_524_addr());
        ibara.set_model(0);
        call1(MDL_CT, ibara.node_holder_addr());
        call1(FANM_CT, ibara.walk_clip_addr());
        platform::write_u32(ibara.walk_clip_addr() as usize, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(ibara.damage_clip_a_addr() as usize, 0x8032_95D8);
        ibara.set_unk_5c0(0);
        ibara.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, ibara.unk_5c8_addr());
        platform::write_u32(ibara.damage_clip_a_addr() as usize, 0x8032_9548);
        ibara.set_unk_5e4(0);
        platform::write_u32(ibara.damage_clip_b_addr() as usize, 0x8032_95D8);
        ibara.set_unk_5ec(0);
        ibara.set_unk_5f0(0);
        call1(M_ALLOCATOR_CT, ibara.unk_5f4_addr());
        platform::write_u32(ibara.damage_clip_b_addr() as usize, 0x8032_9578);
        ibara.set_unk_610(0);
        // observed: the original goes straight from `stw r29,0x610(r28)` to the
        // first 0x802DC9A0 call; it neither constructs nor stores a vtable at
        // `+0x614`.
        call5(
            CONSTRUCT_ARRAY,
            ibara.placement_rows_addr(),
            crate::platform::rel(DAT_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0xC,
            8,
        );
        call5(
            CONSTRUCT_ARRAY,
            ibara.smoke_points_addr(),
            crate::platform::rel(DAT_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0xC,
            2,
        );
        // 0x8008C200/0x8008C260 are the ctor/dtor pair of the 0xA4-byte list
        // elements; both bodies are outside this lane.
        call5(
            CONSTRUCT_ARRAY,
            ibara.record_groups_addr(),
            0x8008_C200,
            0x8008_C260,
            0xA4,
            10,
        );
        call5(
            CONSTRUCT_ARRAY,
            ibara.box_list_addr(),
            0x8008_C200,
            0x8008_C260,
            0xA4,
            2,
        );
        ibara.set_unk_e74(crate::platform::rel(HELPER_VTABLE as u32)); // helper vtable
        ibara.set_unk_e78(actor as u32);
    }
    actor
}

/// Initialises one eight-byte motion record to neutral.
///
/// The record's `+4` word becomes the `f32` zero at `0x80B2DE20` and its
/// `+10` byte becomes 0. The caller then fills `+0` and `+8` with a table
/// entry through [`ibaramushi_motion_record_bind_table_entry_80a79720`].
///
/// # Original
/// - Ghidra: `FUN_80a79610` at `0x80A79610` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79610_FUN_80a79610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `record` - eight-byte motion record.
///
/// # Side effects
/// Writes one word and one byte.
///
/// # Safety
/// `record` must be writable for at least 11 bytes.
///
/// # Confidence
/// high - two explicit stores.
pub unsafe fn ibaramushi_motion_record_reset_80a79610(record: usize) {
    let motion = DaEnIbaramushiMotion::at(record);
    motion.set_value(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DE20))));
    motion.set_mode(0);
}

/// Binds one eight-byte motion record to a table entry.
///
/// The record's mode byte becomes 1, its `+0` word becomes
/// `0x80B2DE10 + index * 8`, and the `u16` at `+8` is copied from
/// `0x80B2DE14 + index * 8`. `// inferred:` the record is a per-index
/// placement/angle descriptor; the stride of eight bytes comes from the
/// export's two constants.
///
/// # Original
/// - Ghidra: `FUN_80a79720` at `0x80A79720` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79720_FUN_80a79720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `record` - eight-byte motion record.
/// * `index` - entry index into the eight-byte table.
///
/// # Side effects
/// Writes one byte, one word and one halfword.
///
/// # Safety
/// `record` must be writable for 11 bytes; `index` must stay inside the
/// table.
///
/// # Confidence
/// medium - the stores are literal, but the table record layout is inferred
/// from the two addresses.
pub unsafe fn ibaramushi_motion_record_bind_table_entry_80a79720(record: usize, index: i32) {
    let motion = DaEnIbaramushiMotion::at(record);
    motion.set_mode(1);
    platform::write_u32(
        record,
        (crate::platform::rel(DAT_80B2DE10) as u32).wrapping_add((index as u32).wrapping_mul(8)),
    );
    let table_offset = (index as usize).wrapping_mul(8);
    motion.set_table_u16(platform::read_u16(crate::platform::rel(DAT_80B2DE14) + table_offset));
}

/// Stops both animation slots while the actor is in a low state.
///
/// When `+0xEA7` is below 3 the body calls slot `+0x14` on the `+0x5BC`
/// object and on the `+0x5E8` object. `// inferred:` the first call's receiver
/// is the object at `+0x5BC`; Ghidra prints the call without arguments, but
/// the sibling call passes `+0x5E8` explicitly.
///
/// # Original
/// - Ghidra: `FUN_80a79d90` at `0x80A79D90` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79d90_FUN_80a79d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xEB0`-byte actor with the two animation objects.
///
/// # Side effects
/// Up to two virtual calls.
///
/// # Safety
/// Both animation vtables must be valid.
///
/// # Confidence
/// medium - flow is explicit; the first receiver is inferred from the object
/// address.
pub unsafe fn ibaramushi_call_vslot14_on_damage_clips_if_low_index_80a79d90(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    if ibara.damage_index() < 3 {
        let lower_vtable = platform::read_u32(ibara.damage_clip_a_addr() as usize) as usize;
        call1(
            platform::read_u32(lower_vtable + 0x14) as usize,
            ibara.damage_clip_a_addr(),
        );
        let upper_vtable = platform::read_u32(ibara.damage_clip_b_addr() as usize) as usize;
        call1(
            platform::read_u32(upper_vtable + 0x14) as usize,
            ibara.damage_clip_b_addr(),
        );
    }
}

/// Advances the actor's two animation slots and handles their completion.
///
/// [`ibaramushi_call_vslot14_on_damage_clips_if_low_index_80a79d90`] runs first. The `+0xEA6` mode then selects one of three
/// paths:
///
/// * mode below 2 with `+0xEA7 == 2`: stop both clips and write `0xFF` to
///   `+0xEA7`;
/// * mode below 2 with `+0xEA7` below 3: wait until both
///   `0x80166F20`/`0x80167B50` report completion, then enter state 2;
/// * mode 2 or above: enter state 2 immediately.
///
/// # Original
/// - Ghidra: `FUN_80a79df0` at `0x80A79DF0` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79df0_FUN_80a79df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xEB0`-byte actor with the mode at `+0xEA6` and the animation
///   phase at `+0xEA7`.
///
/// # Side effects
/// May stop two clips and switch to state 2 through [`ibaramushi_set_damage_clip_by_index_80a79cc0`].
///
/// # Safety
/// Both animation objects must be valid.
///
/// # Confidence
/// high - the three modes, both animation queries and the state call are
/// explicit.
pub unsafe fn ibaramushi_advance_damage_clips_80a79df0(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    platform::in_frame(crate::platform::rel(0x80A7_9D90u32), || ibaramushi_call_vslot14_on_damage_clips_if_low_index_80a79d90(actor));

    if ibara.clip_steps() < 2 {
        if ibara.damage_index() == 2 {
            call2(ANM_TEX_PAT_RELEASE_ANM, ibara.damage_clip_a_addr(), 0);
            call2(ANM_TEX_SRT_RELEASE_ANM, ibara.damage_clip_b_addr(), 0);
            ibara.set_damage_index(0xFF);
        }
    } else if ibara.damage_index() < 3 {
        if call2(ANM_TEX_PAT_IS_STOP, ibara.damage_clip_a_addr(), 0) != 0
            && call2(ANM_TEX_SRT_IS_STOP, ibara.damage_clip_b_addr(), 0) != 0
        {
            platform::in_frame(crate::platform::rel(0x80A7_9CC0u32), || ibaramushi_set_damage_clip_by_index_80a79cc0(actor, 2, 0));
        }
    } else {
        platform::in_frame(crate::platform::rel(0x80A7_9CC0u32), || ibaramushi_set_damage_clip_by_index_80a79cc0(actor, 2, 0));
    }
}

/// Initialises the twelve embedded list records of the `0xEB0` actor.
///
/// The actor arrives in `r3` (`mr r24,r3`; the first store form is
/// `addi r3,r3,0x148`). The body initialises `+0x148`, then walks two groups of
/// records starting at `+0x6B4`:
///
/// * three records per group use the descriptor at `0x80B2DFE4`, set bit
///   `0x100` in the flags at `+0x38`, and are reset with `0x8008C330`;
/// * two further records per group use `0x80B2E008` and set `+0x18 = 1`;
/// * the two records at `+0xD1C` use `0x80B2E02C` and set the same flag bit,
///   but are not reset here.
///
/// # Original
/// - Ghidra: `FUN_80a79ec0` at `0x80A79EC0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79ec0_FUN_80a79ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`); the
///   `_restgpr_24` epilogue (`0x802DCDB4`) was never modelled. The actor is the
///   incoming `r3` (`mr r24,r3`), not a helper return.
///
/// # Arguments
/// - `actor`: the `0xEB0` actor, passed in `r3`.
///
/// # Side effects
/// Initialises twelve 0xA4-byte records and resets their list owners.
///
/// # Safety
/// The `r3` actor must be the live `0xEB0` actor and all record ranges must be
/// mapped.
///
/// # Confidence
/// medium - every bound and store is explicit; the actor getter is opaque and
/// the record roles are inferred from their offsets.
pub unsafe fn ibaramushi_init_cc_and_box_records_80a79ec0(actor: usize) {
    let act = DActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    call3(
        D_CC_SET,
        act.cc().addr,
        actor as u32,
        crate::platform::rel(PART_TABLE_END as u32),
    );
    call1(D_CC_ENTRY, act.cc().addr);

    let mut group = ibara.record_groups_addr() as usize;
    while group < ibara.box_list_addr() as usize {
        let mut record = group;
        while record < group + 0x1EC {
            call3(D_CC_SET, record as u32, actor as u32, crate::platform::rel(0x80B2_DFE4));
            let flags = DaEnIbaramushiBox::at(record as usize).flags() | 0x100;
            DaEnIbaramushiBox::at(record as usize).set_flags(flags);
            call1(D_CC_ENTRY, record as u32);
            record += 0xA4;
        }
        while record < group + 0x334 {
            call3(D_CC_SET, record as u32, actor as u32, crate::platform::rel(0x80B2_E008));
            DaEnIbaramushiBox::at(record as usize).set_unk_18(1);
            call1(D_CC_ENTRY, record as u32);
            record += 0xA4;
        }
        group += 0x334;
    }

    let mut record = ibara.box_list_addr() as usize;
    while record < ibara.envelope_addr() as usize {
        call3(D_CC_SET, record as u32, actor as u32, crate::platform::rel(0x80B2_E02C));
        let flags = DaEnIbaramushiBox::at(record as usize).flags() | 0x100;
        DaEnIbaramushiBox::at(record as usize).set_flags(flags);
        record += 0xA4;
    }
}

/// Chooses the actor's side byte from its spawn flags.
///
/// The low two bits of the word at `+4` select: 0 asks `0x80096240` for the
/// side from the actor position and stores its byte at `+0x348`; 1 forces
/// side 0; 2 forces side 1; 3 leaves the byte unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a79fc0` at `0x80A79FC0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79fc0_FUN_80a79fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the spawn flags at `+4` and the position at `+0xAC`.
///
/// # Side effects
/// May write the side byte at `+0x348`.
///
/// # Safety
/// The actor must be mapped.
///
/// # Confidence
/// high - the mask and the three stores are explicit.
pub unsafe fn ibaramushi_set_facing_from_spawn_flags_80a79fc0(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    match fbase.params() & 3 {
        0 => {
            let side = call2(
                D_EN_GET_PL_L_RFLAG,
                actor as u32,
                body.pos().addr,
            ) as u8;
            act.set_facing(side);
        }
        1 => act.set_facing(0),
        2 => act.set_facing(1),
        _ => {}
    }
}

/// Builds the actor matrix from its position, angles and segment offset.
///
/// The body:
///
/// 1. lets `0x80064AF0` adjust the position/angle pair;
/// 2. builds the matrix at `+0x7C` from the position;
/// 3. installs the middle, first and third angle through
///    `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`;
/// 4. builds the negated `+0x6A0` offset matrix and multiplies it into `+0x7C`;
/// 5. commits the matrix to `+0x544` and writes the scale vector
///    `(+0xDC * +0x6AC, +0xE0 * +0x6B0, +0xE4)`.
///
/// # Original
/// - Ghidra: `FUN_80a7a030` at `0x80A7A030` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a030_FUN_80a7a030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with position `+0xAC`, angles `+0x100`, matrix `+0x7C`,
///   holder `+0x544`, offset `+0x6A0` and scale `+0xDC`/`+0xE0`.
///
/// # Side effects
/// Writes the 3x4 matrix at `+0x7C`, commits it to `+0x544`, and writes three
/// scale words.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the same stack-matrix sequence is already proven by
/// [`clampy_commit_body_matrix_and_snapshot_nodes_80a00940`]; every constant and call is explicit.
pub unsafe fn ibaramushi_rebuild_model_matrix_80a7a030(actor: usize) {
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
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

    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        -(ibara.delta_x() as f64),
        -(ibara.delta_y() as f64),
        -(ibara.delta_z() as f64),
        offset.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        offset.as_ptr() as u32,
        body.matrix_addr(),
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, ibara.node_holder_addr(), body.matrix_addr());

    let mut scale = crate::platform::GuestLocal::new( [0u32; 3]);
    scale[0] = (body.scale().x() * ibara.sway_scale_plus()).to_bits();
    scale[1] = (body.scale().y() * ibara.sway_scale_minus()).to_bits();
    scale[2] = body.scale().z().to_bits();
    call2(
        SCN_LEAF_SET_SCALE,
        ibara.node_holder_addr(),
        scale.as_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, ibara.node_holder_addr(), 0);
}

/// Copies the actor's horizontal velocity difference into `+0x164`/`+0x168`.
///
/// `+0x164` is `+0x61C - +0xAC`; `+0x168` is `+0x620 - +0xB0`. `// inferred:`
/// these are the per-frame movement deltas used by the segment layout.
///
/// # Original
/// - Ghidra: `FUN_80a7a430` at `0x80A7A430` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a430_FUN_80a7a430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the current position at `+0xAC` and the target at
///   `+0x61C`.
///
/// # Side effects
/// Writes two floats.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - two explicit subtractions.
pub unsafe fn ibaramushi_store_target_offsets_to_cc_80a7a430(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    act.cc().set_unk_1c(ibara.target_x() - body.pos().x());
    act.cc().set_unk_20(ibara.target_y() - body.pos().y());
}

/// Writes the segment offsets for the two `+0x688` positions.
///
/// For each 12-byte source position below `+0x6A0` the body writes the
/// relative X to `+0x1C` and `15.0 + relative Y` to `+0x20` of the matching
/// 0xA4-byte record starting at `+0xD1C`.
///
/// # Original
/// - Ghidra: `FUN_80a7a5a0` at `0x80A7A5A0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a5a0_FUN_80a7a5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the source table at `+0x688` and the records at
///   `+0xD1C`.
///
/// # Side effects
/// Writes two floats per source entry.
///
/// # Safety
/// Both ranges must be mapped; the loop bound is `+0x6A0`.
///
/// # Confidence
/// high - the pointer walk and both stores are explicit.
pub unsafe fn ibaramushi_write_smoke_point_offsets_to_boxes_80a7a5a0(actor: usize) {
    let body = DBaseActor::at(actor);
    let y_offset = read_f32(crate::platform::rel(DAT_80B2E0B0));
    let mut source = (actor as u32).wrapping_add(DaEnIbaramushi::OFFSET_SMOKE_POINTS as u32);
    let mut record = (actor as u32).wrapping_add(DaEnIbaramushi::OFFSET_BOX_LIST as u32);
    let end = (actor as u32).wrapping_add(DaEnIbaramushi::OFFSET_DELTA_X as u32);
    loop {
        DaEnIbaramushiBox::at(record as usize).set_rel_x(read_f32(source as usize) - body.pos().x());
        DaEnIbaramushiBox::at(record as usize).set_rel_y(y_offset + (DaEnIbaramushiSmoke::at(source as usize).y() - body.pos().y()));
        source = source.wrapping_add(0xC);
        record = record.wrapping_add(0xA4);
        if source >= end {
            break;
        }
    }
}

/// Recomputes the actor's delta and both segment layouts.
///
/// Calls [`ibaramushi_store_target_offsets_to_cc_80a7a430`], the segment writer [`ibaramushi_place_boxes_along_placement_rows_80a7a460`],
/// and [`ibaramushi_write_smoke_point_offsets_to_boxes_80a7a5a0`]. `// observed:` the export calls `0x80A7A430` without
/// an argument and `0x80A7A460` with `param_1`; Ghidra dropped the first
/// argument, but both bodies use the actor in `r3`.
///
/// # Original
/// - Ghidra: `FUN_80a7a600` at `0x80A7A600` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a600_FUN_80a7a600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor shared by the three steps.
///
/// # Side effects
/// Writes the delta pair and both segment tables.
///
/// # Safety
/// The actor and all segment ranges must be mapped.
///
/// # Confidence
/// high - the three calls are explicit; only the dropped argument is noted.
pub unsafe fn ibaramushi_recompute_delta_and_segments_80a7a600(actor: usize) {
    ibaramushi_store_target_offsets_to_cc_80a7a430(actor);
    call1(crate::platform::rel(FN_80A7A460), actor as u32);
    ibaramushi_write_smoke_point_offsets_to_boxes_80a7a5a0(actor);
}

/// Releases the two tail records of the `0xEB0` actor.
///
/// Walks `+0xD1C..+0xE64` in 0xA4-byte steps and resets each record with
/// `0x8008C380`.
///
/// # Original
/// - Ghidra: `FUN_80a7a640` at `0x80A7A640` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a640_FUN_80a7a640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning the two tail records.
///
/// # Side effects
/// Up to two holder resets.
///
/// # Safety
/// Both records must be initialised.
///
/// # Confidence
/// high - the bound and the call are explicit.
pub unsafe fn ibaramushi_release_tail_box_records_80a7a640(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    let mut record = ibara.box_list_addr() as usize;
    while record < ibara.envelope_addr() as usize {
        call1(D_CC_RELEASE, record as u32);
        record += 0xA4;
    }
}

/// Converts the forward test into a two-step segment placement.
///
/// `0x80A7A860(param_2)` returns the variant's forward offset (a `float` in
/// `f1`). The body packs `{offset, (float)param_1}` and asks `0x80A7A8C0` to
/// place the segment; when that returns less than one it runs the fallback
/// `0x80A7AA00` with the same pair.
///
/// `// observed:` Ghidra prints `0x80A7A860` as returning `double`; the value
/// is a single-precision result promoted by the decompiler, so the Rust uses
/// [`call1_ret_f32`].
///
/// # Original
/// - Ghidra: `FUN_80a7ab30` at `0x80A7AB30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ab30_FUN_80a7ab30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - second placement coordinate.
/// * `param_2` - actor/variant word passed to all three callees.
///
/// # Side effects
/// May write segment placement fields through the two helpers.
///
/// # Safety
/// `param_2` must be the live actor and the helpers must accept the pair.
///
/// # Confidence
/// medium - the float return and the pair layout are inferred from the export
/// types; the control flow itself is explicit.
pub unsafe fn ibaramushi_probe_ground_rows_up_then_down_80a7ab30(param_1: f64, param_2: u32) -> u32 {
    let offset = call1_ret_f32(crate::platform::rel(FN_80A7A860), param_2);
    let pair = crate::platform::GuestLocal::new( [offset.to_bits(), (param_1 as f32).to_bits()]);
    let placed = call2(crate::platform::rel(FN_80A7A8C0), param_2, pair.as_ptr() as u32);
    if (placed as i32) < 1 {
        call2(crate::platform::rel(FN_80A7AA00), param_2, pair.as_ptr() as u32)
    } else {
        placed
    }
}

/// Plays footstep sound `0x1E1` at the actor position.
///
/// The fourth argument is the inverted high bit of the `+0xEAA` byte
/// (`(ushort)(-(uint)byte >> 31)`), i.e. 1 when the byte is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80a7ae80` at `0x80A7AE80` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ae80_FUN_80a7ae80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with position `+0xAC` and flag `+0xEAA`.
///
/// # Side effects
/// Builds a sound position and plays one sound.
///
/// # Safety
/// The sound manager and the actor position must be valid.
///
/// # Confidence
/// high - the flag expression and the five arguments are literal.
pub unsafe fn ibaramushi_play_footstep_sound_80a7ae80(actor: usize) {
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    let sound = platform::read_u32(DAT_80429D5C);
    let flag_byte = ibara.footstep_flag();
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    let flag = (0u32.wrapping_sub(flag_byte as u32) >> 31) as u16;
    call5(
        FN_80198290,
        sound,
        0x1E1,
        point.as_ptr() as u32,
        flag as u32,
        0,
    );
}

/// Runs the actor's vtable slot `+0x98` and reports success.
///
/// `// inferred:` the slot is the actor's reset/attach hook; Ghidra prints the
/// call without arguments, so the actor is passed as the receiver.
///
/// # Original
/// - Ghidra: `FUN_80a7b680` at `0x80A7B680` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7b680_FUN_80a7b680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose class vtable is at `+0x60`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// One virtual call.
///
/// # Safety
/// The class vtable and slot must be valid.
///
/// # Confidence
/// medium - the return is explicit; the receiver and role are inferred.
pub unsafe fn da_en_ibaramushi_do_delete(actor: usize) -> u32 {
    call1(vmethod(actor, VPTR, 0x98), actor as u32);
    1
}

/// Releases the embedded list records of the `0xEB0`-byte actor.
///
/// The body releases the holder at `+0x148`, then two groups of five
/// `0xA4`-byte records at `+0x6B4..+0xD1C`, then the two tail records at
/// `+0xD1C..+0xE64` whose presence is selected by the bit mask at `+0xEA8`.
///
/// # Original
/// - Ghidra: `FUN_80a7a700` at `0x80A7A700` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a700_FUN_80a7a700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the actor is the incoming `r3`
///   (`mr r27,r3`, `addi r3,r3,0x148`).
///
/// # Arguments
/// - `actor`: the `0xEB0`-byte owner, passed in `r3`.
///
/// # Side effects
/// Releases up to thirteen embedded holders.
///
/// # Safety
/// The `r3` actor must be the live object and all records must be initialised.
///
/// # Confidence
/// medium - every loop bound and release call is explicit; the object pointer is
/// the incoming `r3`, which the save helper preserves in `r27`.
pub unsafe fn ibaramushi_enter_cc_records_by_mask_80a7a700(actor: usize) {
    let act = DActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    call1(D_CC_ENTRY, act.cc().addr);

    let mut group = ibara.record_groups_addr() as usize;
    while group < ibara.box_list_addr() as usize {
        let mut record = group;
        while record < group + 0x334 {
            call1(D_CC_ENTRY, record as u32);
            record += 0xA4;
        }
        group += 0x334;
    }

    let mut mask = crate::game::layouts::DaEnIbaramushi::at(actor as usize).unk_ea8();
    let mut record = ibara.box_list_addr() as usize;
    while record < ibara.envelope_addr() as usize {
        if (mask & 1) != 0 {
            call1(D_CC_ENTRY, record as u32);
        }
        record += 0xA4;
        mask >>= 1;
    }
}

/// Resets the ten embedded list records of the `0xEB0`-byte actor.
///
/// Two groups of five `0xA4`-byte records at `+0x6B4..+0xD1C` are reset with
/// `0x8008C2C0`.
///
/// # Original
/// - Ghidra: `FUN_80a7a7a0` at `0x80A7A7A0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a7a0_FUN_80a7a7a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose records start at `+0x6B4`.
///
/// # Side effects
/// Ten reset callbacks.
///
/// # Safety
/// The actor and all ten records must be valid.
///
/// # Confidence
/// high - both loop bounds and the record stride are explicit.
pub unsafe fn ibaramushi_clear_group_records_80a7a7a0(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    let mut group = ibara.record_groups_addr() as usize;
    while group < ibara.box_list_addr() as usize {
        let mut record = group;
        while record < group + 0x334 {
            call1(D_CC_CLEAR, record as u32);
            record += 0xA4;
        }
        group += 0x334;
    }
}

/// Resets the two tail list records of the `0xEB0`-byte actor.
///
/// The records at `+0xD1C..+0xE64` are reset with `0x8008C2C0`.
///
/// # Original
/// - Ghidra: `FUN_80a7a810` at `0x80A7A810` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a810_FUN_80a7a810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose tail records start at `+0xD1C`.
///
/// # Side effects
/// Two reset callbacks.
///
/// # Safety
/// The actor and its two tail records must be valid.
///
/// # Confidence
/// high - the range and stride are explicit.
pub unsafe fn ibaramushi_clear_tail_box_records_80a7a810(actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    let mut record = ibara.box_list_addr() as usize;
    while record < ibara.envelope_addr() as usize {
        call1(D_CC_CLEAR, record as u32);
        record += 0xA4;
    }
}

/// Copies the target position into the actor position and resets its speeds.
///
/// The deltas `target - position` are stored at `+0x6A0..+0x6A8`, the target
/// triple at `+0x61C..+0x624` becomes the new position at `+0xAC..+0xB4`, and
/// the four speed words at `+0x318..+0x324` are reset to `128.0` (two) and
/// `0.0` (two).
///
/// # Original
/// - Ghidra: `FUN_80a7b370` at `0x80A7B370` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7b370_FUN_80a7b370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with position `+0xAC` and target position `+0x61C`.
///
/// # Side effects
/// Six floating-point writes and four speed writes.
///
/// # Safety
/// The actor must be valid.
///
/// # Confidence
/// high - every load, subtraction and store is explicit; the constants are
/// read from the REL image.
pub unsafe fn ibaramushi_move_to_target_and_reset_visible_80a7b370(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    ibara.set_delta_x(ibara.target_x() - body.pos().x());
    ibara.set_delta_y(ibara.target_y() - body.pos().y());
    ibara.set_delta_z(ibara.target_z() - body.pos().z());
    body.pos().set_x(ibara.target_x());
    body.pos().set_y(ibara.target_y());
    body.pos().set_z(ibara.target_z());

    act.visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DE20))));
    act.visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DE20))));
    act.visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E144))));
    act.visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E144))));
}

/// Registration callback for the first adjacent state record.
///
/// Clears the state through `0x8015F800` and, for a positive mode, releases
/// it through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a7cf70` at `0x80A7CF70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7cf70_FUN_80a7cf70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record; zero is returned unchanged.
/// * `mode` - positive values run the release helper.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - the flow is explicit and identical to [`fixation_icicle_state_dtor_80a5ba10`].
pub unsafe fn release_object_and_free_80a7cf70(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Registration callback for the second adjacent state record.
///
/// Byte-for-byte the same flow as [`release_object_and_free_80a7cf70`].
///
/// # Original
/// - Ghidra: `FUN_80a7cfd0` at `0x80A7CFD0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7cfd0_FUN_80a7cfd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record; zero is returned unchanged.
/// * `mode` - positive values run the release helper.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - the flow is explicit and identical to [`release_object_and_free_80a7cf70`].
pub unsafe fn s_f_state_virtual_id_da_en_ibaramushi_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Walks up to five child links while a vtable predicate returns zero.
///
/// Each step reads the child at `+0x30`, calls vtable slot `+0x0C` on it, and
/// stops when the predicate is non-zero. If five consecutive nodes fail, the
/// search recurses on the next child.
///
/// # Original
/// - Ghidra: `FUN_80a7d130` at `0x80A7D130` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d130_FUN_80a7d130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first node of the chain.
///
/// # Returns
/// The last node whose child failed the predicate, or the recursive result.
///
/// # Side effects
/// Up to five virtual predicate calls per level.
///
/// # Safety
/// Every reachable child and its vtable must be valid.
///
/// # Confidence
/// medium - the five-step unrolling is explicit; the recursion terminates at
/// a parent/owner query whose name is outside this lane.
pub unsafe fn s_f_state_virtual_id_da_en_ibaramushi_super_id(node: usize) -> usize {
    let mut current = node;
    for _ in 0..4 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }

    let child = AgOwnerChainNode::at(current as usize).owner() as usize;
    let vtable = platform::read_u32(child) as usize;
    if call1(platform::read_u32(vtable + 0xC) as usize, child as u32) != 0 {
        return current;
    }
    platform::in_frame(crate::platform::rel(0x80A7_D130u32), || s_f_state_virtual_id_da_en_ibaramushi_super_id(AgOwnerChainNode::at(current as usize).owner() as usize))
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The body is the same predicate as [`s_f_state_id_da_en_fire_snake_is_same_name`]: `strrchr` on both names
/// followed by `strcmp` on the suffixes.
///
/// # Original
/// - Ghidra: `FUN_80a7d210` at `0x80A7D210` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d210_FUN_80a7d210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose first word is a vtable.
/// * `state_name` - NUL-terminated state name.
///
/// # Returns
/// `true` when the suffixes match.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both strings must be valid and the vtable slot `+0x20` must return a
/// string pointer.
///
/// # Confidence
/// medium - the flow is explicit; the state-name role is inferred from the
/// adjacent `daEnIcicle_c` block.
pub unsafe fn s_f_state_id_da_en_ibaramushi_is_same_name(object: usize, state_name: usize) -> bool {
    let mut suffix = state_name as u32;
    let colon = call2(STRRCHR, state_name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = (colon + 1) as u32;
    }

    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix) == 0
}

// ---------------------------------------------------------------------------
// 102c. `0xEB0` actor placement helpers (`0x80A7A170..0x80A7AEF0`)
// ---------------------------------------------------------------------------

/// Recomputes the eight placement rows and the node-21 position.
///
/// The body:
///
/// 1. refreshes the model holder `0x80168400(actor + 0x544)`;
/// 2. for both node groups of `0x80B2E068`, reads each of the four node
///    matrices with `0x80168180` and writes its translation into the rows at
///    `+0x628` (stride `0xC`); the fourth node of each group also gets a
///    `0x801C1160` transform with the scale `{5.0, 0.0, 0.0}` into the
///    `+0x688` block (stride `0xC`);
/// 3. reads node `0x15` into `+0x61C` and stores the three deltas
///    `node - actor` at `+0xD0..+0xD8`.
///
/// # Original
/// - Ghidra: `FUN_80a7a170` at `0x80A7A170` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a170_FUN_80a7a170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the model holder at `+0x544` and the position at
///   `+0xAC`.
///
/// # Side effects
/// Writes nine three-word records, one extra transform block and `+0xD0..+0xD8`.
///
/// # Safety
/// The holder and every node id must be valid for the model, and the buffers
/// at `+0x61C..+0x6A0` must be writable.
///
/// # Confidence
/// medium - the two nested loops and every offset are literal; the export
/// recovers the actor through the `0x802DCD68` prologue, so the actor is taken
/// as an argument, and the `0x801C1160` scale role is `// inferred:`.
pub unsafe fn ibaramushi_rebuild_placement_rows_and_node21_80a7a170(actor: usize) {
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    call1(BMDL_GET_RES_MDL, ibara.node_holder_addr());

    let mut buffer = crate::platform::GuestLocal::new( [0u32; 22]);
    let mut row = ibara.placement_rows_addr() as usize;
    let mut extra = ibara.smoke_points_addr() as usize;
    let mut ids = crate::platform::rel(NODE_GROUPS);

    while extra < actor + DaEnIbaramushi::OFFSET_DELTA_X {
        let mut slot = 0;
        let mut destination = row;
        let mut cursor = ids;
        while slot < 4 {
            let id = platform::read_u32(cursor);
            cursor += 4;

            call3(
                BMDL_GET_NODE_WORLD_MTX,
                ibara.node_holder_addr(),
                id,
                buffer.as_mut_ptr() as u32,
            );
            call2(
                M_MTX_MULT_VEC_ZERO,
                buffer.as_mut_ptr() as u32,
                destination as u32,
            );

            if slot == 3 {
                let scale = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(NODE_SCALE)), 0.0f32, 0.0f32]);
                call3(
                    PSMTX_MULT_VEC,
                    buffer.as_mut_ptr() as u32,
                    scale.as_ptr() as u32,
                    extra as u32,
                );
            }

            slot += 1;
            destination += 0xC;
        }

        extra += 0xC;
        row += 0x30;
        ids += 16;
    }

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        ibara.node_holder_addr(),
        0x15,
        buffer.as_mut_ptr() as u32,
    );
    call2(M_MTX_MULT_VEC_ZERO, buffer.as_mut_ptr() as u32, (actor + DaEnIbaramushi::OFFSET_TARGET_X) as u32);

    body.center_offset().set_z(ibara.target_z() - body.pos().z());
    body.center_offset().set_y(ibara.target_y() - body.pos().y());
    body.center_offset().set_x(ibara.target_x() - body.pos().x());
}

/// Converts the clip rate into the horizontal speed of the placement step.
///
/// With `rate = 0x801680C0(+0x584)` the body computes
/// `(32.0 * +0xDC) / (blend / rate)` and multiplies it by the per-side sign
/// `{+1, -1}`; the result goes to `+0xE8` while `+0xEC`/`+0xF0` become `0.0`.
/// A zero rate keeps the factor at `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a7a2c0` at `0x80A7A2C0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a2c0_FUN_80a7a2c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `blend` - frame value the caller wants to advance.
/// * `actor` - actor with the scale at `+0xDC` and the side at `+0x348`.
///
/// # Side effects
/// Writes the three speed fields.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// medium - the arithmetic and the guard are literal; the scale's meaning as
/// "distance per clip second" is `// inferred:` from its use.
pub unsafe fn ibaramushi_set_speed_from_clip_rate_80a7a2c0(blend: f64, actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    let rate = call1_ret_f32(BANM_GET_RATE, ibara.walk_clip_addr()) as f64;
    let mut factor = read_f32(crate::platform::rel(DAT_80B2DE20));
    if rate != f64::from(read_f32(crate::platform::rel(DAT_80B2DE20))) {
        // observed: the division is single precision, as printed.
        factor = (read_f32(crate::platform::rel(SPEED_SCALE)) * body.scale().x())
            / (blend / rate) as f32;
    }

    let side = act.facing() as usize;
    body.speed().set_y(read_f32(crate::platform::rel(DAT_80B2DE20)));
    body.speed().set_z(read_f32(crate::platform::rel(DAT_80B2DE20)));
    body.speed().set_x(factor * crate::game::layouts::AgTblSideSigns::at(crate::platform::rel(SIDE_SIGNS)).item_0_f32((side) as usize));
}

/// Arms the `+0xE7C` countdown from the clip rate.
///
/// The body stores `blend / rate` at `+0xE7C`, or `0.0` when the rate is zero.
/// The field is then counted down by [`ibaramushi_step_landing_countdown_80a7a3c0`].
///
/// # Original
/// - Ghidra: `FUN_80a7a360` at `0x80A7A360` (96 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a7a360_FUN_80a7a360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `blend` - requested advance.
/// * `actor` - actor with the animation holder at `+0x584`.
///
/// # Side effects
/// Writes `+0xE7C`.
///
/// # Safety
/// The animation holder must be constructed.
///
/// # Confidence
/// high - the guard, the division and the single store are explicit.
pub unsafe fn ibaramushi_arm_landing_countdown_80a7a360(blend: f64, actor: usize) {
    let ibara = DaEnIbaramushi::at(actor);
    let rate = call1_ret_f32(BANM_GET_RATE, ibara.walk_clip_addr()) as f64;
    let value = if rate != 0.0 { (blend / rate) as f32 } else { 0.0 };
    ibara.set_landing_countdown(value);
}

/// Steps the `+0xE7C` countdown by the clip rate.
///
/// # Original
/// - Ghidra: `FUN_80a7a3c0` at `0x80A7A3C0` (104 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a7a3c0_FUN_80a7a3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the countdown at `+0xE7C`.
///
/// # Returns
/// `true` while the countdown was still positive before the step.
///
/// # Side effects
/// Subtracts the clip rate from `+0xE7C`.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - the compare, the subtraction and the returned flag are literal.
pub unsafe fn ibaramushi_step_landing_countdown_80a7a3c0(actor: usize) -> bool {
    let ibara = DaEnIbaramushi::at(actor);
    let remaining = ibara.landing_countdown();
    let active = read_f32(crate::platform::rel(DAT_80B2DE20)) < remaining;
    if active {
        let rate = call1_ret_f32(BANM_GET_RATE, ibara.walk_clip_addr());
        ibara.set_landing_countdown(remaining - rate);
    }
    active
}

/// Picks the placement x from the two side fields and the scale step.
///
/// The body selects `+0x64C` or `+0x67C` by the side byte: a non-zero side
/// takes the smaller of the two and subtracts `64.0 * +0xDC`, side 0 takes the
/// larger and adds the same step.
///
/// # Original
/// - Ghidra: `FUN_80a7a860` at `0x80A7A860` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a860_FUN_80a7a860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the two side fields and the `+0xDC` scale.
///
/// # Returns
/// The signed placement x.
///
/// # Side effects
/// None.
///
/// # Safety
/// The actor must be mapped.
///
/// # Confidence
/// medium - the two branches and the step are literal; the field roles are
/// `// inferred:` from their use by [`ibaramushi_probe_ground_rows_up_then_down_80a7ab30`] as a placement pair.
pub unsafe fn ibaramushi_placement_x_from_sides_80a7a860(actor: usize) -> f32 {
    let first = crate::game::layouts::DaEnIbaramushi::at(actor as usize).placement_a();
    let step = read_f32(crate::platform::rel(PLACEMENT_STEP)) * crate::game::layouts::DBaseActor::at(actor as usize).scale().x();
    let second = crate::game::layouts::DaEnIbaramushi::at(actor as usize).placement_b();

    if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
        if first < second {
            first - step
        } else {
            second - step
        }
    } else if second <= first {
        first + step
    } else {
        second + step
    }
}

/// Tests whether any model node is far from the actor along x.
///
/// The body walks the `0x16` nodes of the model holder, takes each node's
/// distance to the actor's own x, and returns `1` when the largest distance is
/// at least `16.0`. The export folds that test into a `countLeadingZeros`
/// idiom, which is reproduced as the direct comparison below.
///
/// # Original
/// - Ghidra: `FUN_80a7aef0` at `0x80A7AEF0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7aef0_FUN_80a7aef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the model holder at `+0x544` and its x at `+0xAC`.
///
/// # Returns
/// `1` when some node is at least `16.0` away in x, `0` otherwise.
///
/// # Side effects
/// Twenty-two node reads; no writes.
///
/// # Safety
/// Every node id `0..0x16` must exist on the model.
///
/// # Confidence
/// medium - the loop bound and the comparison are literal; the `0.0` initial
/// "maximum" doubles as the absolute-value zero, which is `// observed:` in
/// the export.
pub unsafe fn ibaramushi_any_node_far_from_x_80a7aef0(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 22]);
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    let mut widest = read_f32(crate::platform::rel(DAT_80B2DE20));

    let mut node = 0u32;
    while node < 0x16 {
        call3(
            BMDL_GET_NODE_WORLD_MTX,
            ibara.node_holder_addr(),
            node,
            matrix.as_mut_ptr() as u32,
        );
        call2(
            M_MTX_MULT_VEC_ZERO,
            matrix.as_mut_ptr() as u32,
            point.as_mut_ptr() as u32,
        );

        // observed: `if (d < 0.0) d = -d`.
        let mut distance = f32::from_bits(point[0]) - body.pos().x();
        if distance < read_f32(crate::platform::rel(DAT_80B2DE20)) {
            distance = -distance;
        }
        if widest < distance {
            widest = distance;
        }

        node += 1;
    }

    u32::from(widest >= read_f32(crate::platform::rel(GROUND_ROW_STEP)))
}

// ---------------------------------------------------------------------------
// 102d. `daEnIcicle_c` descriptor skeleton (`0x80A7D030..0x80A7DCC0`)
// ---------------------------------------------------------------------------

/// Returns the shared extra descriptor word `0x80357BF4`.
///
/// The same word is produced by [`return_data_80357bf4_80a72f70`] and [`return_data_80357bf4_80a76150`]; it is an
/// engine constant reused by the `DieFall` registration of several classes.
///
/// # Original
/// - Ghidra: `FUN_80a7d030` at `0x80A7D030` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d030_FUN_80a7d030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single `li` result is printed verbatim.
pub unsafe fn return_data_80357bf4_80a7d030() -> u32 {
    0x8035_7BF4
}

/// Returns the shared extra descriptor word `0x80357BB4`.
///
/// Sibling of [`return_data_80357bf4_80a7d030`], used by the second `DieFall`-style record of
/// the class.
///
/// # Original
/// - Ghidra: `FUN_80a7d040` at `0x80A7D040` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d040_FUN_80a7d040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single `li` result is printed verbatim.
pub unsafe fn return_data_80357bb4_80a7d040() -> u32 {
    0x8035_7BB4
}

/// State-destructor forwarder of the `daEnIcicle_c` block.
///
/// Passes the state to the engine destructor `0x802DCBFC` with the object word
/// duplicated. Byte-identical to [`s_f_state_id_da_en_himan_bros_finalize_state`] and the other 48-byte
/// forwarders of the file.
///
/// # Original
/// - Ghidra: `FUN_80a7d2d0` at `0x80A7D2D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d2d0_FUN_80a7d2d0.c`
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
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_finalize_state`].
///
/// # Confidence
/// high - the three-argument forward is literal.
pub unsafe fn s_f_state_id_da_en_ibaramushi_execute_state(state: u32, object: u32) {
    // observed: hidden r12 this-adjust pointer, as in s_f_state_id_da_en_guru_execute_state; modelled by interface_call.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Second state-destructor forwarder of the `daEnIcicle_c` block.
///
/// Byte-identical to [`s_f_state_id_da_en_ibaramushi_execute_state`]; the state table registers two distinct
/// callback addresses that share this body.
///
/// # Original
/// - Ghidra: `FUN_80a7d300` at `0x80A7D300` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d300_FUN_80a7d300.c`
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
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_finalize_state`].
///
/// # Confidence
/// high - identical flow to [`s_f_state_id_da_en_ibaramushi_execute_state`].
pub unsafe fn s_f_state_id_da_en_ibaramushi_finalize_state(state: u32, object: u32) {
    // observed: hidden r12 this-adjust pointer, as in s_f_state_id_da_en_guru_execute_state; modelled by interface_call.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}

/// Per-part model-matrix builder.
///
/// # Original
/// - Ghidra: `FUN_80a7c7d0` at `0x80A7C7D0` (628 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7c7d0_FUN_80a7c7d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+4` is the model sub-object (`+0xE68`, `+0xE84`,
///   `+0xE88`, `+0xE8C`, `+0xE94`, `+0xE9D`).
/// - `part`: the part id; `0x15` takes the dedicated branch, `1` and `0xB` get
///   the extra `+/-10.5` rotation, everything else is matched against the
///   16-entry table at `0x80B2DFB0`.
/// - `out_mtx_slot`: pointer slot holding the destination matrix address.
///
/// # Side effects
/// Copies the caller matrix into local scratch, transforms it, and copies it
/// back through `*out_mtx_slot`.
///
/// # Safety
/// `out_mtx_slot` must point at a live matrix pointer.
///
/// # Confidence
/// high - the copy direction is proven by the reversed `(src, dst)` pair at the
/// start and end of every branch.
pub unsafe fn ibaramushi_build_part_matrix_80a7c7d0(this: usize, part: u32, out_mtx_slot: *mut *mut f32) {
    let fbase = FBase::at(this);
    let mut mtx = crate::platform::GuestLocal::new( [0u32; 12]);
    let mut tmp = crate::platform::GuestLocal::new( [0u32; 12]);

    if part == 0x15 {
        let dest = platform::read_u32(out_mtx_slot as usize) as usize;
        call2(PSMTX_COPY, dest as u32, mtx.as_mut_ptr() as u32);
        let sub = fbase.params() as usize;
        if DaEnIbaramushi::at(sub as usize).part_rotate_flag() != 0 {
            let mut angle = crate::platform::GuestLocal::new( [DaEnIbaramushi::at(sub as usize).part_angle()]);
            call2(M_MTX_YROT_M, mtx.as_mut_ptr() as u32, angle.as_mut_ptr() as u32);
        }
        call4_f64_f64_f64(
            PSMTX_TRANS,
            read_f32(crate::platform::rel(ZERO)) as f64,
            DaEnIbaramushi::at(sub as usize).heading_sin() as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            tmp.as_mut_ptr() as u32,
        );
        call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
        call4_f64_f64_f64(
            PSMTX_SCALE,
            1.0f64,
            DaEnIbaramushi::at(sub as usize).squash_lower() as f64,
            DaEnIbaramushi::at(sub as usize).squash_upper() as f64,
            tmp.as_mut_ptr() as u32,
        );
        call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
        call2(PSMTX_COPY, mtx.as_ptr() as u32, dest as u32);
        return;
    }

    // 0x80A7C89C: scan the 16-entry part table.
    let mut entry = crate::platform::rel(TABLE_80B2DFB0);
    loop {
        if platform::read_u8(entry) == part as u8 {
            let dest = platform::read_u32(out_mtx_slot as usize) as usize;
            let sub = fbase.params() as usize;
            call2(PSMTX_COPY, dest as u32, mtx.as_mut_ptr() as u32);
            call4_f64_f64_f64(
                PSMTX_TRANS,
                DaEnIbaramushi::at(sub as usize).unk_e68() as f64,
                read_f32(crate::platform::rel(ZERO)) as f64,
                read_f32(crate::platform::rel(ZERO)) as f64,
                tmp.as_mut_ptr() as u32,
            );
            call3(
                PSMTX_CONCAT,
                mtx.as_mut_ptr() as u32,
                tmp.as_ptr() as u32,
                mtx.as_mut_ptr() as u32,
            );
            call2(PSMTX_COPY, mtx.as_ptr() as u32, dest as u32);
            break;
        }
        entry += 1;
        if entry >= crate::platform::rel(TABLE_END_80B2DFC0) {
            break;
        }
    }

    let sub = fbase.params() as usize;
    if DaEnIbaramushi::at(sub as usize).part_rotate_flag() == 0 {
        return;
    }

    if part == 1 {
        // 0x80A7C918: rotate around the part centre by `+/-10.5`.
        let dest = platform::read_u32(out_mtx_slot as usize) as usize;
        call2(PSMTX_COPY, dest as u32, mtx.as_mut_ptr() as u32);
        call4_f64_f64_f64(
            PSMTX_TRANS,
            read_f32(crate::platform::rel(DATA_80B2E168)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            tmp.as_mut_ptr() as u32,
        );
        call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
        let mut angle = crate::platform::GuestLocal::new( [DaEnIbaramushi::at(sub as usize).part_angle()]);
        call2(M_MTX_YROT_M, mtx.as_mut_ptr() as u32, angle.as_mut_ptr() as u32);
        call4_f64_f64_f64(
            PSMTX_TRANS,
            read_f32(crate::platform::rel(DATA_80B2E16C)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            tmp.as_mut_ptr() as u32,
        );
        call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
        call2(PSMTX_COPY, mtx.as_ptr() as u32, dest as u32);
    } else if part == 0x0B {
        // 0x80A7C9A0: the mirrored `0xB` case uses its own scratch pair.
        let dest = platform::read_u32(out_mtx_slot as usize) as usize;
        call2(PSMTX_COPY, dest as u32, mtx.as_mut_ptr() as u32);
        call4_f64_f64_f64(
            PSMTX_TRANS,
            read_f32(crate::platform::rel(DATA_80B2E168)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            tmp.as_mut_ptr() as u32,
        );
        call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
        let mut angle = crate::platform::GuestLocal::new( [DaEnIbaramushi::at(sub as usize).part_angle()]);
        call2(M_MTX_YROT_M, mtx.as_mut_ptr() as u32, angle.as_mut_ptr() as u32);
        call4_f64_f64_f64(
            PSMTX_TRANS,
            read_f32(crate::platform::rel(DATA_80B2E16C)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            read_f32(crate::platform::rel(ZERO)) as f64,
            tmp.as_mut_ptr() as u32,
        );
        call3(PSMTX_CONCAT, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
        call2(PSMTX_COPY, mtx.as_ptr() as u32, dest as u32);
    }
}

/// Runs the four-frame flag, the `EA9` countdown and the actor SE.
///
/// # Original
/// - Ghidra: `FUN_80a79750` at `0x80A79750` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79750_FUN_80a79750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: collision record; its `+4` word points at actor state `a`.
/// - `other`: second collision record; `*(other + 4)` is actor `b`.
///
/// # Side effects
/// Sets `a+0xE9A = 1`, `a+0xE9E = 4` and `a+0xE9F = 4`, copies `a+0xEA9` to
/// `a+0xEAA`, decrements `a+0xEA9` when it was non-zero and plays the SE at
/// `a+0x61C`.
///
/// # Safety
/// Both records and both pointed-to actors must be live.
///
/// # Confidence
/// high - every store and the one call are literal. The bias idiom at
/// `0x80A7979C` is `fsubs`, which subtracts the doubles before rounding, so
/// it yields `4.0`; added to the `4.0` at `0x80B2E050`, `+0xE9F` becomes `8`.
pub unsafe fn ibaramushi_box_contact_cooldown_and_coin_80a79750(this: usize, other: usize) {
    let box_view = DaEnIbaramushiBox::at(this);
    let other_box = DaEnIbaramushiBox::at(other);
    let a = box_view.owner_actor() as usize;
    let a_ibara_b = DaEnIbaramushi::at(a as usize);
    let b = other_box.owner_actor() as usize;
    let b_body = DBaseActor::at(b as usize);

    if a_ibara_b.contact_cooldown() != 0 {
        return;
    }

    a_ibara_b.set_footstep(1);
    a_ibara_b.set_turn_countdown(4);
    // observed: the stream builds `2^52 + 4` on the stack, subtracts the
    // shipped `f64 2^52` with `fsubs` and adds the in-REL `4.0`.
    let biased = f64::from_bits(0x4330_0000_0000_0004);
    let delta = crate::platform::fsubs(biased, read_f64(crate::platform::rel(DATA_80B2E058)));
    let value = read_f32(crate::platform::rel(PROBE_OFFSET)) + delta;
    a_ibara_b.set_contact_cooldown(value as i32 as u8);

    // observed: `EAA` takes the value `EA9` had at the top of the frame.
    let count = a_ibara_b.hit_countdown();
    a_ibara_b.set_footstep_flag(count);
    if count == 0 {
        return;
    }
    a_ibara_b.set_hit_countdown(count.wrapping_sub(1));

    let _ = call5(
        D_ACTOR_MNG_CREATE_UP_COIN,
        platform::read_u32(PTR_80429D40),
        (a + 0x61C) as u32,
        (a_ibara_b.target_x() < b_body.pos().x()) as u32,
        1,
        0,
    );
}

// --- 125f. `0x80A79630` two-state sine envelope ------------------------------

/// Advances the rising or falling half of a two-state sine envelope.
///
/// State 1 (rising) writes `A * sin(phase)`; state 2 (falling) writes
/// `1 + A - sin(phase)`, so the two halves meet at the switch. Both states
/// advance `+0x08` by the config's `+0x04` phase delta, and state 1 flips to 2
/// once the new phase reaches a quarter turn.
///
/// # Original
/// - Ghidra: `FUN_80a79630` at `0x80A79630` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79630_FUN_80a79630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: a 12-byte helper record; `+0x00` the config pointer
///   (`+0x00` amplitude, `+0x04` `s16` phase delta), `+0x04` the output,
///   `+0x08` the `s16` phase and `+0x0A` the state byte.
///
/// # Side effects
/// Writes `+0x04`, `+0x08` and (on the switch) `+0x0A`.
///
/// # Safety
/// `+0x00` must point at a readable config record.
///
/// # Confidence
/// high - both branches and the `0x4000` threshold are literal; the two `qr3`
/// loads are the pinned u16 widen of `+0x08`.
pub unsafe fn ibaramushi_advance_sine_envelope_80a79630(this: usize) {
    let fbase = FBase::at(this);
    let state = crate::game::layouts::FBase::at(this as usize).lifecycle_state();
    if state == 1 {
        let config = platform::read_u32(this) as usize;
        let phase = crate::game::layouts::FBase::at(this as usize).profile_name() as i16;
        let angle = (phase as u16) as f32 * read_f32(crate::platform::rel(F32_80B2DE24));
        fbase.set_params((w141_sin16(angle) * read_f32(config)).to_bits());
        let next = phase.wrapping_add(read_i16(config + 4));
        crate::game::layouts::FBase::at(this as usize).set_profile_name(next as u16);
        if next >= 0x4000 {
            crate::game::layouts::FBase::at(this as usize).set_lifecycle_state(2);
        }
    } else if state == 2 {
        let config = platform::read_u32(this) as usize;
        let phase = crate::game::layouts::FBase::at(this as usize).profile_name() as i16;
        let angle = (phase as u16) as f32 * read_f32(crate::platform::rel(F32_80B2DE24));
        fbase.set_params(((read_f32(crate::platform::rel(F32_80B2DE28)) + read_f32(config)) - w141_sin16(angle)).to_bits());
        crate::game::layouts::FBase::at(this as usize).set_profile_name(phase.wrapping_add(read_i16(config + 4)) as u16);
    }
}

// --- 125j. `0x80A7ADA0` squash/stretch pair ----------------------------------

/// Publishes the antiphase `+0xE84..+0xE8C` squash triple.
///
/// `+0xE84` is `2 * sin(heading)`; the second angle is the doubled heading minus
/// a quarter turn, and its sine drives a pair that always sums to `2.0` and
/// stays in `[1.0, 1.5]` / `[0.5, 1.0]`.
///
/// # Original
/// - Ghidra: `FUN_80a7ada0` at `0x80A7ADA0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ada0_FUN_80a7ada0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xE90` the `s16` source heading.
///
/// # Side effects
/// Writes `+0xE84`, `+0xE88` and `+0xE8C`.
///
/// # Safety
/// None beyond `this`: the body only reads a heading and calls `0x80237BD0`.
///
/// # Confidence
/// high - both angles, the `2.0` gain and the `0.25`/`-0.25` quarter terms are
/// literal; the quarter terms are `(1.5 - 1.0) * 0.5` and `(0.5 - 1.0) * 0.5`.
pub unsafe fn ibaramushi_publish_squash_triple_80a7ada0(this: usize) {
    let heading = crate::game::layouts::DaEnIbaramushi::at(this as usize).heading();
    let angle = (heading as u16) as f32 * read_f32(crate::platform::rel(F32_80B2DE24));
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_heading_sin(read_f32(crate::platform::rel(F32_80B2DDFC)) * w141_sin16(angle));

    let doubled = heading.wrapping_mul(2).wrapping_sub(0x4000);
    let second = (doubled as u16) as f32 * read_f32(crate::platform::rel(F32_80B2DE24));
    let sin = w141_sin16(second);

    let upper = (read_f32(crate::platform::rel(F32_80B2DE00)) - read_f32(crate::platform::rel(F32_80B2DE28)))
        * read_f32(crate::platform::rel(F32_80B2E10C));
    let lower = (read_f32(crate::platform::rel(F32_80B2DE04)) - read_f32(crate::platform::rel(F32_80B2DE28))) * 0.5;
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_squash_upper(read_f32(crate::platform::rel(F32_80B2DE28)) + (upper + upper * sin));
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_squash_lower(read_f32(crate::platform::rel(F32_80B2DE28)) + (lower + lower * sin));
}

// --- 126b.2 `0x80A79810` contact push ---------------------------------------

/// Pushes the other actor of a contact down by `2.0 * amount`.
///
/// `victim = u32[b+0x04]` is the target actor. The body only proceeds when the
/// victim's `+0xE0` vtable slot returns 0 or when the linked-actor query
/// `0x8013AAA0` answers non-zero. With a positive `amount` the target's y
/// `+0x0B0` drops by `2.0 * amount`, `+0x0B4` is re-stored unchanged and
/// `+0x0EC` is cleared; the four-frame contact effect [`ibaramushi_box_contact_cooldown_and_coin_80a79750`] then runs
/// on both collision records. The boolean reports that the push happened.
///
/// # Original
/// - Ghidra: `FUN_80a79810` at `0x80A79810` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79810_FUN_80a79810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `a`: `r3`, the pusher's collision record; only forwarded.
/// - `b`: `r4`, the target's collision record; `u32[b+4]` is the actor.
/// - `amount`: `f1`, how hard to push (see the caller at `0x80A79A88`, which
///   stages `f32[a+0x70]`).
///
/// # Returns
/// `true` when the target was displaced, i.e. when the caller must skip its own
/// state transition.
///
/// # Side effects
/// Writes the target's `+0x0B0`, `+0x0B4` and `+0x0EC`; calls the `+0xE0`
/// vtable slot up to three times, `0x8013AAA0` up to three times and
/// `0x80A79750` once.
///
/// # Safety
/// `b` must be a live collision record and `u32[b+4]` its actor; the two
/// `+0x0B0` writes are not null-guarded in either arm of the original.
///
/// # Confidence
/// high - the guard, the `2.0` gain, both arms and the tail call are literal;
/// the export's `extraout_f1` is the documented `f1` parked with `fmr f31,f1`.
pub unsafe fn ibaramushi_push_victim_down_80a79810(a: usize, b: usize, amount: f32) -> bool {
    let b_box = DaEnIbaramushiBox::at(b);
    let mut victim = b_box.owner_actor() as usize;
    let mut handled = false;

    if w144_actor_vcall(victim as u32, 0xE0) == 0 || call1(D_AC_PY_GET_RIDE_PLAYER, victim as u32) != 0 {
        if amount > read_f32(crate::platform::rel(DAT_80B2DE20)) {
            handled = true;
            let push = read_f32(crate::platform::rel(F32_80B2E060)) * amount;

            if w144_actor_vcall(victim as u32, 0xE0) != 0 {
                // observed: this arm writes through the linked actor only; the
                // record's own actor is never touched.
                let linked = call1(D_AC_PY_GET_RIDE_PLAYER, victim as u32) as usize;
                if linked != 0 {
                    DBaseActor::at(linked as usize).pos().set_y(DBaseActor::at(linked as usize).pos().y() - push);
                    DBaseActor::at(linked as usize).pos().set_z(DBaseActor::at(linked as usize).pos().z());
                    DBaseActor::at(linked as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2DE20)));
                }
            } else {
                let linked = call1(D_AC_PY_GET_RIDE_PLAYER, victim as u32) as usize;
                if linked != 0 {
                    victim = linked;
                }
                DBaseActor::at(victim as usize).pos().set_y(DBaseActor::at(victim as usize).pos().y() - push);
                DBaseActor::at(victim as usize).pos().set_z(DBaseActor::at(victim as usize).pos().z());
                DBaseActor::at(victim as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2DE20)));
            }
        }

        if handled {
            platform::in_frame(crate::platform::rel(0x80A7_9750u32), || ibaramushi_box_contact_cooldown_and_coin_80a79750(a, b));
        }
    }

    handled
}

// --- 131b.13 `0x80A7AB90` per-frame vertical placement step ----------------

/// Steps the actor's height by a per-state lift and flips the side on a miss.
///
/// The previous state byte `+0xEA3` selects the lift from the `0x80B2E0C0`
/// table and the `+0xEA1` phase toggle advances; the height `+0xB0` plus that
/// lift is handed to the `0x80A7AB30` placement. When the placement reports
/// `-1`, `0` or `1`, the new height is committed, `+0xEA2` takes a
/// `0x80B2E0D4` byte, `+0xEA3` becomes `1` / `2` / `0` for `1` / `-1` / other
/// and the step reports success. Otherwise `+0xEA4` takes the two-byte-stride
/// `0x80B2E0CC` entry, the side byte `+0x348` flips and the step reports
/// failure.
///
/// # Original
/// - Ghidra: `FUN_80a7ab90` at `0x80A7AB90` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ab90_FUN_80a7ab90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xB0` height, `+0x348` side byte, `+0xEA1` phase
///   toggle, `+0xEA2`/`+0xEA3`/`+0xEA4` the placement bytes.
///
/// # Returns
/// `1` when the placement succeeded, `0` when the side flipped instead.
///
/// # Side effects
/// Writes `+0xB0`, `+0xEA1`, `+0xEA2`, `+0xEA3` or `+0xEA4`, and `+0x348` on
/// the failure arm; runs the three-call placement helper.
///
/// # Safety
/// `this` must be the allocated actor and the placement helpers callable.
///
/// # Confidence
/// medium - every table read, the `+1 & 1` toggle and the `-1/0/1` acceptance
/// window are literal; the accepted verdict is the word `0x80A7AB30` leaves in
/// `r3` (recovered by [`w149_place`]), and the two placement helpers
/// `0x80A7A8C0`/`0x80A7AA00` are translated as [`ibaramushi_probe_ground_rows_up_80a7a8c0`] and
/// [`ibaramushi_probe_ground_rows_down_80a7aa00`].
pub unsafe fn ibaramushi_step_height_or_flip_facing_80a7ab90(this: usize) -> u32 {
    let state = crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_row_b() as usize;
    let lift = read_f32(crate::platform::rel(LIFT_TABLE) + state * 4);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_pair((crate::game::layouts::DaEnIbaramushi::at(this as usize).ladder_pair() + 1) & 1);

    let new_height = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + lift;
    // observed: `bl 0x80A7AB30`; `w149_place` is its body, so its calls run in
    // that function's frame.
    let verdict = crate::platform::in_frame(crate::platform::rel(0x80A7_AB30u32), || w149_place(new_height as f64, this as u32));

    if (verdict as u32).wrapping_add(1) < 3 {
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_a(platform::read_u8(crate::platform::rel(PLACE_BAND_TABLE) + state));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(new_height);
        if verdict == 1 {
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_b(1);
        } else if verdict == -1 {
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_b(2);
        } else {
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_b(0);
        }
        1
    } else {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_clip_variant(platform::read_u8(crate::platform::rel(SIDE_STATE_TABLE) + side + state * 2));
        crate::game::layouts::DActor::at(this as usize).set_facing(if side == 0 { 1 } else { 0 });
        0
    }
}

// --- 131b.14 `0x80A7B7C0` contact callback over the `+0x148` slot -----------

/// Contact callback that only reacts when the report arrives on `+0x148`.
///
/// The `0x800964A0` collision-type query is asked for the report's kind: kind
/// `0` falls through to the base response `0x80095C80`, kind `1` submits the
/// `{+0xE8, +0xEC}` speed pair to `0x800A0EA0` with the `0x80357BB4` token and a
/// trailing `1`. A report from any other slot always takes the base response.
///
/// # Original
/// - Ghidra: `FUN_80a7b7c0` at `0x80A7B7C0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7b7c0_FUN_80a7b7c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xE8`/`+0xEC` the two speed words.
/// - `slot`: the address the report was raised on; must equal `this + 0x148`.
/// - `collision`: the report record whose `+4` is the other actor.
///
/// # Side effects
/// Either the base collision response or one `0x800A0EA0` submit.
///
/// # Safety
/// `collision` must point at a live report and both callees must be callable.
///
/// # Confidence
/// medium - both call shapes were read from the raw stream (`r6 = 0` before the
/// type query, `{+0xE8, +0xEC}` before the submit), and the `+0x148` equality
/// and the two kinds are literal; the meaning of the type values is inferred.
pub unsafe fn da_en_ibaramushi_normal_vs_yoshi_hit_check(this: usize, slot: usize, collision: usize) {
    let act = DActor::at(this);
    let contact_record = AgContactRecord::at(collision);
    let other = contact_record.owner();

    if act.cc().addr as usize != slot {
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, this as u32, slot as u32, collision as u32);
        return;
    }

    let kind = call4(
        D_EN_ENFUMI_CHECK,
        this as u32,
        slot as u32,
        collision as u32,
        0,
    );
    if kind == 0 {
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, this as u32, slot as u32, collision as u32);
    } else if kind == 1 {
        let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
        platform::write_u32(pair.as_mut_ptr() as usize, crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits());
        platform::write_u32(
            pair.as_mut_ptr() as usize + 4,
            crate::game::layouts::DBaseActor::at(this as usize).speed().y().to_bits(),
        );
        call5(
            D_EN_SET_DEATH_INFO_FUMI,
            this as u32,
            other,
            pair.as_ptr() as u32,
            0x8035_7BB4,
            1,
        );
    }
}

// --- 134b.4 `0x80A7A8C0` upward ground-row probe -----------------------------

/// Probes up to two ground rows above `pair` and returns how many hit.
///
/// `pair` is `{offset, y}`. Each row probes the column `pair[0] + 4.0` (the
/// `4.0` offset is subtracted and the `8.0` clamp added back) at the row
/// height; on a hit the next row is `16.0` higher. A probe result of `0`, `2`
/// or `0x2000` is not ground.
///
/// # Original
/// - Ghidra: `FUN_80a7a8c0` at `0x80A7A8C0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a8c0_FUN_80a7a8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the enemy; `+0x38F` is the ground-kind byte.
/// - `pair`: address of `{f32 offset, f32 y}`.
///
/// # Returns
/// The number of consecutive rows that reported ground: `0`, `1` or `2`.
///
/// # Side effects
/// None; only `0x80070BA0` queries.
///
/// # Safety
/// `pair` must address two readable floats.
///
/// # Confidence
/// high - the loop, the accepted flag set and the `4`/`8`/`16` constants are
/// literal; the clamp makes the inner loop run exactly once per row.
pub unsafe fn ibaramushi_probe_ground_rows_up_80a7a8c0(actor: usize, pair: usize) -> i32 {
    let mut y = read_f32(crate::platform::rel(F32_80B2E0B8)) + read_f32(pair + 4);
    let mut rows = 0i32;

    loop {
        let x = read_f32(pair) - read_f32(crate::platform::rel(F32_80B2E050));
        let mut probe = read_f32(crate::platform::rel(F32_80B2DE20_DE20));
        let mut clamped = false;
        let mut hit = false;
        loop {
            if clamped {
                break;
            }
            if probe >= read_f32(crate::platform::rel(F32_80B2E0B8)) {
                probe = read_f32(crate::platform::rel(F32_80B2E0B8));
                clamped = true;
            }
            let result = call3_f64_f64(
                D_BC_GET_UNIT_TYPE,
                (x + probe) as f64,
                y as f64,
                crate::game::layouts::DActor::at(actor as usize).layer() as u32,
            );
            if result != 0 && result != 2 && result != 0x2000 {
                hit = true;
                break;
            }
            probe += read_f32(crate::platform::rel(F32_80B2E0BC));
        }
        if !hit {
            return rows;
        }
        rows += 1;
        y += read_f32(crate::platform::rel(F32_80B2E0BC));
        if rows >= 2 {
            break;
        }
    }
    rows
}

// --- 134b.5 `0x80A7AA00` downward ground-row probe ---------------------------

/// Probes up to two ground rows below `pair` and returns the first hit row.
///
/// The fallback for [`ibaramushi_probe_ground_rows_up_80a7a8c0`]: it probes the same `pair[0] + 4.0` column
/// starting at `pair[1] - 8.0` and stepping `16.0` down. A result counts when
/// `(flags & 0x2000) == 0` and `(flags & 0x801D) != 0`.
///
/// # Original
/// - Ghidra: `FUN_80a7aa00` at `0x80A7AA00` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7aa00_FUN_80a7aa00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the enemy; `+0x38F` is the ground-kind byte.
/// - `pair`: address of `{f32 offset, f32 y}`.
///
/// # Returns
/// The row index of the first hit: `0`, `-1`, or `-2` when neither row hits.
///
/// # Side effects
/// None; only `0x80070BA0` queries.
///
/// # Safety
/// `pair` must address two readable floats.
///
/// # Confidence
/// high - the loop, both masks and the `4`/`8`/`16` constants are literal.
pub unsafe fn ibaramushi_probe_ground_rows_down_80a7aa00(actor: usize, pair: usize) -> i32 {
    let x = read_f32(pair) - read_f32(crate::platform::rel(F32_80B2E050));
    let mut y = read_f32(pair + 4) - read_f32(crate::platform::rel(F32_80B2E0B8));
    let mut row = 0i32;

    loop {
        let mut probe = read_f32(crate::platform::rel(F32_80B2DE20_DE20));
        let mut clamped = false;
        loop {
            if clamped {
                break;
            }
            if probe >= read_f32(crate::platform::rel(F32_80B2E0B8)) {
                probe = read_f32(crate::platform::rel(F32_80B2E0B8));
                clamped = true;
            }
            let result = call3_f64_f64(
                D_BC_GET_UNIT_TYPE,
                (x + probe) as f64,
                y as f64,
                crate::game::layouts::DActor::at(actor as usize).layer() as u32,
            );
            if (result & 0x2000) == 0 && (result & 0x801D) != 0 {
                return row;
            }
            probe += read_f32(crate::platform::rel(F32_80B2E0BC));
        }
        row -= 1;
        y -= read_f32(crate::platform::rel(F32_80B2E0BC));
        if row <= -2 {
            return row;
        }
    }
}

// --- 134b.7 `0x80A7A460` segment position writer ------------------------------

/// Writes the 2 x 3 x 4 interpolation grid of the chain segments.
///
/// Two band starts (`+0x628` and `+0x658`) each feed the three sample counts
/// `{4, 2, 2}`; each count walks `k = 1..n` over `0xA4`-byte records that end at
/// the band's `+0x334` cursor. Every record receives the linear blend
/// `((n-k)/n) * row[0..1] + (k/n) * row[3..4]` minus the actor's current
/// `(x, y)`, i.e. a relative offset.
///
/// # Original
/// - Ghidra: `FUN_80a7a460` at `0x80A7A460` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7a460_FUN_80a7a460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the chain actor; `+0x628`/`+0x658` band tables, `+0x6B4` record
///   cursor, `+0xAC`/`+0xB0` position.
///
/// # Side effects
/// Writes `+0x1C` and `+0x20` of every record in the two bands.
///
/// # Safety
/// The `+0x6B4..+0x9E8` record range must be writable.
///
/// # Confidence
/// high - the nested `do/while` shape, the `{4, 2, 2}` table, the `0xA4` stride
/// and both band bounds are literal; the export's `2^52` fold is only the
/// unsigned-to-double idiom.
pub unsafe fn ibaramushi_place_boxes_along_placement_rows_80a7a460(actor: usize) {
    let body = DBaseActor::at(actor);
    let ibara = DaEnIbaramushi::at(actor);
    let mut band = ibara.placement_rows_addr() as usize;
    let mut cursor = ibara.record_groups_addr() as usize;

    loop {
        let end = cursor + 0x334;
        let mut entry = 0usize;
        let mut row = band;
        loop {
            let count = crate::game::layouts::AgTblU3280b2e09c::at(crate::platform::rel(U32_80B2E09C)).item_0((entry) as usize);
            let units = count as f32;
            let mut k = 1u32;
            let mut at = cursor;
            loop {
                cursor = DaEnIbaramushiBox::at(at as usize).unk_a4_addr() as usize;
                let from = (count - k) as f32 / units;
                let to = k as f32 / units;
                DaEnIbaramushiBox::at(at as usize).set_rel_x(from * read_f32(row) + to * AgPlacementRow::at(row as usize).unk_c() - body.pos().x());
                DaEnIbaramushiBox::at(at as usize).set_rel_y(from * AgPlacementRow::at(row as usize).unk_4() + to * AgPlacementRow::at(row as usize).unk_10()
                        - body.pos().y());
                if cursor == end {
                    break;
                }
                k += 1;
                at = cursor;
                if k > count {
                    break;
                }
            }
            if cursor == end {
                break;
            }
            entry += 1;
            row += 0xC;
            if entry >= 3 {
                break;
            }
        }
        band += 0x30;
        cursor = end;
        if band >= ibara.smoke_points_addr() as usize {
            return;
        }
    }
}

// --- 135b.10 `0x80A7ACA0` two-table ground probe -----------------------------

/// Probes the ground through the row/column tables and reports a hit.
///
/// `row = +0xEA4` and `col = +0x348` index the two `f32` offsets at
/// `0x80B2E0D8` (`row * 8 + col * 4` bytes) and the two band bytes at
/// `0x80B2E100` (`row * 2 + col`). The probe height is `+0xB0` plus that
/// offset. The band value comes back from `0x80A7AB30`, which returns it as the
/// leftover `r3` of its two-table probe. Bands `-1`, `0` and `1` write the
/// height, the band byte `+0xEA2` and the direction byte `+0xEA3`
/// (`1`/`0`/`2`) and answer `1`; any other band flips `+0x348` and answers
/// `0`.
///
/// # Original
/// - Ghidra: `FUN_80a7aca0` at `0x80A7ACA0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7aca0_FUN_80a7aca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xB0` its y, `+0x348` the facing/column byte,
///   `+0xEA2`/`+0xEA3` the band outputs and `+0xEA4` the row selector.
///
/// # Returns
/// `1` on a hit, `0` after the facing flip.
///
/// # Side effects
/// May write `+0xB0`, `+0xEA2`, `+0xEA3` or `+0x348`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the two tables and every branch are literal; `0x80A7AB30` is a
/// `void` function and the band value is the caller-visible `r3` left by its
/// `0x80A7A8C0`/`0x80A7AA00` tail calls, which the specification reads as a
/// return value.
pub unsafe fn ibaramushi_move_to_probed_ground_row_or_turn_80a7aca0(this: usize) -> u32 {
    let row = crate::game::layouts::DaEnIbaramushi::at(this as usize).clip_variant() as usize;
    let col = crate::game::layouts::DActor::at(this as usize).facing() as usize;

    let probe_y =
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(F32_80B2E0D8) + row * 8 + col * 4);
    let band = w153_row_probe(this, probe_y);

    if band.wrapping_add(1) as u32 <= 2 {
        let value = platform::read_u8(crate::platform::rel(U8_80B2E100) + row * 2 + col);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(probe_y);
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_a(value);
        let direction = if band == 1 {
            1
        } else if band == -1 {
            2
        } else {
            0
        };
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_ladder_row_b(direction);
        1
    } else {
        crate::game::layouts::DActor::at(this as usize).set_facing(if col == 0 { 1 } else { 0 });
        0
    }
}
