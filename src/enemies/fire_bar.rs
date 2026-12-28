//! `daEnFireBar_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnFireBar, FBase, FirebarVec3};

/// The float 12.0: the first ring radius and the growth per slot in da_en_fire_bar_execute_state_roll.
const RING_RADIUS: usize = 0x80B2_CEF8;
/// The float 1/256: the scale from the 16-bit angle to the table phase.
const PHASE_UNIT: usize = 0x80B2_CEFC;
/// The float 8.0: the node height added to the actor y for the emitted holders.
const Y_LIFT: usize = 0x80B2_CEF0;
/// The float 32.0 subtracted from the actor z for the model placement.
const MODEL_DROP: usize = 0x80B2_CF00;
/// The scale word copied three times for the actor-level emits in fire_bar_emit_effects_at_center_and_segments_80a56b10.
const FIRST_SCALE_WORD: usize = 0x80B2_CEE0;
/// The scale word copied three times for the per-segment emits in fire_bar_emit_effects_at_center_and_segments_80a56b10.
const SEGMENT_SCALE_WORD: usize = 0x80B2_CEEC;
/// The float 4.0: distance of the two cell probes to either side of a point.
const PROBE_HALF_WIDTH: usize = 0x80B2_CEC0;
/// The Wm_en_firebar effect name emitted through the holder at +0x20D0.
const EMIT_NAME_A: usize = 0x80B4_67C4;
/// The Wm_en_firebar effect name emitted through the holder at +0x2208.
const EMIT_NAME_B: usize = 0x80B4_67B0;
/// The Wm_en_firebar effect name emitted through the holder at +0x2340.
const EMIT_NAME_C: usize = 0x80B4_679C;
/// Module data at `0x80B4_6494`.
// observed 0x80A564E8: r4 is this copy of the name, not the table's at 0x80B46444.
const STR_CENTER_FIREBAR: usize = 0x80B4_6494;
/// Module data at `0x80B4_6478`.
const STR_G3D_CENTER_FIREBAR_BRRES: usize = 0x80B4_6478;
/// Module data at `0x80B4_6470`.
const PTR_CENTER_FIREBAR: usize = 0x80B4_6470;


// --- 129c.1 `0x80A56920` segment-table ring fill ----------------------------

/// Fills the `+0x1EF0` position table with a ring of growing radius.
///
/// `+0x2480` advances by `+0x2482` every frame. For each of the `+0x2484`
/// slots the body writes a zero to `+0x5E8`, places the slot at
/// `radius * (cos, sin)` of the current angle, copies the pair to
/// `+0x56C`/`+0x570`, and, when `+0x2486 == 1`, repeats the mirror half with
/// the angle shifted by `0x8000`. The radius starts at `12.0` and grows by
/// `12.0` per slot.
///
/// # Original
/// - Ghidra: `FUN_80a56920` at `0x80A56920` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56920_FUN_80a56920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segment owner; `+0x2480`/`+0x2482` angle and step,
///   `+0x2484` u16 count, `+0x2486` mirror flag.
///
/// # Side effects
/// Writes the angle, the two tables and the `+0x56C` copies.
///
/// # Safety
/// `this` and both tables must be sized `2n` when the mirror flag is set.
///
/// # Confidence
/// medium - the loop, strides and four `qr3` sites are literal; the sine and
/// cosine table identities were verified from `work/dol/main.elf`, and the
/// `12.0`/`1/256`/`8.0` roles are read from the cited words.
pub unsafe fn da_en_fire_bar_execute_state_roll(this: usize) {
    let fbar = DaEnFireBar::at(this);
    let angle = fbar.spin_angle().wrapping_add(fbar.spin_step());
    fbar.set_spin_angle((angle) as i16);

    let base_radius = read_f32(crate::platform::rel(RING_RADIUS));
    let unit = read_f32(crate::platform::rel(PHASE_UNIT));
    let y_offset = read_f32(crate::platform::rel(Y_LIFT));
    let mut radius = base_radius;

    let mut i = 0usize;
    while i < fbar.segment_count() as usize {
        crate::game::layouts::DaEnFireBar::at(this).set_unk_5e8_at_bya4_u16(i, 0);
        let phase = (fbar.spin_angle() as u16) as f32 * unit;
        let cosine = w147_cos16(phase);
        fbar.set_seg_offset_x_at_byc_f32(i, radius * cosine);
        let sine = w147_sin16(fbar.spin_angle() as u16 as f32 * unit);
        crate::game::layouts::DaEnFireBar::at(this).set_seg_offset_y_at_byc_f32(i, radius * sine);
        platform::write_u32(
            this + DaEnFireBar::OFFSET_SEG_X + i * 0xA4,
            crate::game::layouts::DaEnFireBar::at(this).seg_offset_x_at_byc(i),
        );
        crate::game::layouts::DaEnFireBar::at(this)
            .set_seg_y_at_bya4_f32(i, y_offset + radius * sine);

        if fbar.mirror() == 1 {
            let j = i + fbar.segment_count() as usize;
            platform::write_u16(this + DaEnFireBar::OFFSET_UNK_5E8 + j * 0xA4, 0);
            let mirror_angle = (fbar.spin_angle() as u16 ^ 0x8000) as i16;
            let phase = (mirror_angle as u16) as f32 * unit;
            let cosine = w147_cos16(phase);
            let j = i + fbar.segment_count() as usize;
            write_f32(
                this + DaEnFireBar::OFFSET_SEG_OFFSET_X + j * 0xC,
                radius * cosine,
            );
            let sine = w147_sin16(phase);
            let j = i + fbar.segment_count() as usize;
            write_f32(
                this + DaEnFireBar::OFFSET_SEG_OFFSET_Y + j * 0xC,
                radius * sine,
            );
            let j = i + fbar.segment_count() as usize;
            platform::write_u32(
                this + DaEnFireBar::OFFSET_SEG_X + j * 0xA4,
                platform::read_u32(this + DaEnFireBar::OFFSET_SEG_OFFSET_X + j * 0xC),
            );
            write_f32(
                this + DaEnFireBar::OFFSET_SEG_Y + j * 0xA4,
                y_offset + radius * sine,
            );
        }

        i += 1;
        radius += base_radius;
    }
}


/// Deleting destructor of `daEnFireSnake_c`.
///
/// The export is emitted before the constructor in this run, so it is the
/// class-level teardown: clear through `0x8015F800(object, 0)`, then free the
/// storage when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80a570a0` at `0x80A570A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a570a0_FUN_80a570a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: actor being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a live `daEnFireSnake_c` instance.
///
/// # Confidence
/// high - the guard, both calls and the mode test are literal.
pub unsafe fn fire_bar_state_id_dtor_80a570a0(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// First argument-swapping forwarder of `daEnFireSnake_c`.
///
/// # Original
/// - Ghidra: `FUN_80a571c0` at `0x80A571C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a571c0_FUN_80a571c0.c`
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
/// low - only the argument reshuffle is certain.
pub unsafe fn s_f_state_id_da_en_fire_bar_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`s_f_state_id_da_en_fire_bar_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a571f0` at `0x80A571F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a571f0_FUN_80a571f0.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_fire_bar_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_fire_bar_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Empty 4-byte hook at the end of the `center_firebar` block.
///
/// # Original
/// - Ghidra: `FUN_80a56b00` at `0x80A56B00` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56b00_FUN_80a56b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export is a bare `blr`.
pub unsafe fn noop_80a56b00() {}

/// Empty 4-byte hook before the `daEnFireSnake_c` tail.
///
/// # Original
/// - Ghidra: `FUN_80a56db0` at `0x80A56DB0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56db0_FUN_80a56db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export is a bare `blr`.
pub unsafe fn noop_80a56db0() {}

// --- 130b.1 `0x80A56B10` firebar model emitter ------------------------------

/// Binds the three firebar render holders to this frame's segment table.
///
/// The first three calls emit the actor's own position (lifted by `8.0`); then
/// each of the `+0x2484` offset entries at `+0x1EF0/+0x1EF4` (stride `0xC`) is
/// emitted, and when `+0x2486 == 1` the mirrored half at index `i + n` is
/// emitted too. Every emit is the holder's own vtable slot `+0xA0` with the
/// model name, the position and the `1.0` scale triple. The table is written by
/// [`da_en_fire_bar_execute_state_roll`]; the two bodies are the writer/reader pair of the
/// `+0x1EF0` ring.
///
/// # Original
/// - Ghidra: `FUN_80a56b10` at `0x80A56B10` (672 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56b10_FUN_80a56b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the firebar actor; `+0xAC..+0xB4` world position, `+0x20D0`/
///   `+0x2208`/`+0x2340` the three embedded holders, `+0x2484` u16 segment
///   count, `+0x2486` s16 mirror flag.
///
/// # Side effects
/// Calls nine virtual emit methods per segment half; no direct writes.
///
/// # Safety
/// `this` must be the allocated actor and all three holders must already have
/// been constructed (`0x80A55DE0` is the only caller).
///
/// # Confidence
/// high - the three names, the two `0x138`-byte holder strides, the `0xC` table
/// stride and the `8.0` bias are all literal.
pub unsafe fn fire_bar_emit_effects_at_center_and_segments_80a56b10(this: usize) {
    let body = DBaseActor::at(this);
    let fbar = DaEnFireBar::at(this);
    let this_x = body.pos().x();
    let this_y = body.pos().y();
    let this_z = body.pos().z();
    let y_bias = read_f32(crate::platform::rel(Y_LIFT));

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    let pos3 = FirebarVec3::at(base as usize);
    write_f32(base, this_x);
    pos3.set_y(this_y + y_bias);
    pos3.set_z(this_z);

    let mut scale = crate::platform::GuestLocal::new( [0u32; 3]);
    let first_scale = platform::read_u32(crate::platform::rel(FIRST_SCALE_WORD));
    scale[0] = first_scale;
    scale[1] = first_scale;
    scale[2] = first_scale;

    w148_emit(fbar.render_holder_a_addr() as usize, crate::platform::rel(EMIT_NAME_A), position.as_ptr(), scale.as_ptr());
    w148_emit(fbar.render_holder_b_addr() as usize, crate::platform::rel(EMIT_NAME_B), position.as_ptr(), scale.as_ptr());
    w148_emit(fbar.render_holder_c_addr() as usize, crate::platform::rel(EMIT_NAME_C), position.as_ptr(), scale.as_ptr());

    let second_scale = platform::read_u32(crate::platform::rel(SEGMENT_SCALE_WORD));
    scale[0] = second_scale;
    scale[1] = second_scale;
    scale[2] = second_scale;

    let count = fbar.segment_count() as usize;
    let mirror = (fbar.mirror() as i16) == 1;
    for i in 0..count {
        write_f32(base, this_x + crate::game::layouts::DaEnFireBar::at(this).seg_offset_x_at_byc_f32(i));
        pos3.set_y(this_y + (y_bias + crate::game::layouts::DaEnFireBar::at(this).seg_offset_y_at_byc_f32(i)));
        pos3.set_z(this_z);

        w148_emit(fbar.render_holder_a_addr() as usize, crate::platform::rel(EMIT_NAME_A), position.as_ptr(), scale.as_ptr());
        w148_emit(fbar.render_holder_b_addr() as usize, crate::platform::rel(EMIT_NAME_B), position.as_ptr(), scale.as_ptr());
        w148_emit(fbar.render_holder_c_addr() as usize, crate::platform::rel(EMIT_NAME_C), position.as_ptr(), scale.as_ptr());

        if mirror {
            let j = i + count;
            write_f32(base, this_x + read_f32(this + DaEnFireBar::OFFSET_SEG_OFFSET_X + j * 0xC));
            pos3.set_y(this_y + (y_bias + read_f32(this + DaEnFireBar::OFFSET_SEG_OFFSET_Y + j * 0xC)));
            pos3.set_z(this_z);

            w148_emit(fbar.render_holder_a_addr() as usize, crate::platform::rel(EMIT_NAME_A), position.as_ptr(), scale.as_ptr());
            w148_emit(fbar.render_holder_b_addr() as usize, crate::platform::rel(EMIT_NAME_B), position.as_ptr(), scale.as_ptr());
            w148_emit(fbar.render_holder_c_addr() as usize, crate::platform::rel(EMIT_NAME_C), position.as_ptr(), scale.as_ptr());
        }
    }
}


/// Writes the firebar facing sign `0x100`/`0xC0` into `+0x2482`.
///
/// Flag bit `0x100` of `+0x04` selects the `0x100` magnitude (otherwise
/// `0xC0`), and bit `0x1000` negates it.
///
/// # Original
/// - Ghidra: `FUN_80a56470` at `0x80A56470` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56470_FUN_80a56470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `center_firebar` actor; reads its `+0x04` flag word.
///
/// # Side effects
/// Writes the `i16` at `+0x2482`.
///
/// # Safety
/// `+0x04` and `+0x2482` must be readable/writable.
///
/// # Confidence
/// high - both bit tests, the two magnitudes and the negation are literal.
pub unsafe fn fire_bar_set_spin_step_from_flags_80a56470(actor: usize) {
    let fbar = DaEnFireBar::at(actor);
    let fbase = FBase::at(actor);
    let flags = fbase.params();
    let mut value: i32 = if (flags >> 8) & 1 == 0 { 0xC0 } else { 0x100 };
    if (flags >> 0xC) & 1 == 1 {
        value = -value;
    }
    fbar.set_spin_step(value as i16);
}

/// Binds `g3d/center_firebar.brres` and the per-variant model.
///
/// The model holder `+0x524` is reset with `0x800690C0`, the archive is loaded
/// with `0x800DF180` and stored at `+0x540`, the variant word `+0x247C`
/// selects `center_firebar` or `center_firebar_2unit` from `0x80B46470`, and
/// `0x8016A3A0` binds the result to `+0x544` with id `0x20`.
///
/// # Original
/// - Ghidra: `FUN_80a564a0` at `0x80A564A0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a564a0_FUN_80a564a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `center_firebar` actor.
///
/// # Side effects
/// Loads an archive and initialises `+0x540`/`+0x544`.
///
/// # Safety
/// The actor, the archive manager at `0x8042A038` and both holders must be
/// valid.
///
/// # Confidence
/// high - the two names, the variant table and every store are literal.
pub unsafe fn fire_bar_bind_center_firebar_model_80a564a0(actor: usize) {
    let fbar = DaEnFireBar::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        fbar.model_sub_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_CENTER_FIREBAR) as u32,
        crate::platform::rel(STR_G3D_CENTER_FIREBAR_BRRES) as u32,
    );
    fbar.set_model(resource);

    let variant = fbar.variant() as usize;
    let mut model = crate::platform::GuestLocal::new( [0u32; 1]);
    model[0] = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnFireBar::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(PTR_CENTER_FIREBAR) + variant * 4),
    );
    call6(
        SMDL_CREATE,
        fbar.body_holder_addr(),
        model.as_ptr() as u32,
        fbar.model_sub_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, fbar.body_holder_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, fbar.model_sub_addr());
}

/// Places the firebar model at `(+0xAC, +0xB0 + 8.0, +0xB4 - 32.0)`.
///
/// The vector is passed through the normaliser `0x80064AF0`, the matrix at
/// `+0x7C` is rebuilt by `0x801C0BD0`, and the result is applied to the model
/// at `+0x544` together with the rotation at `+0xDC` and node `0`.
///
/// # Original
/// - Ghidra: `FUN_80a56560` at `0x80A56560` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56560_FUN_80a56560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `center_firebar` actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and updates `+0x544`.
///
/// # Safety
/// The model holder must be live.
///
/// # Confidence
/// high - every offset, the two constants and the three calls are literal.
pub unsafe fn fire_bar_place_model_at_body_80a56560(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbar = DaEnFireBar::at(actor);
    let z = body.pos().z() - read_f32(crate::platform::rel(MODEL_DROP));
    let x = body.pos().x();
    let y = read_f32(crate::platform::rel(Y_LIFT)) + body.pos().y();

    let mut position = crate::platform::GuestLocal::new( [x.to_bits(), y.to_bits(), z.to_bits()]);
    call3(D_ACTOR_CHANGE_POS_ANGLE, position.as_mut_ptr() as u32, 0, 1);
    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);

    w127_call_f64x3_u32(
        PSMTX_TRANS,
        x as f64,
        y as f64,
        z as f64,
        body.matrix_addr(),
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, fbar.body_holder_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, fbar.body_holder_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, fbar.body_holder_addr(), 0);
}

// --- 129b.2 `0x80A56620` multi-slot side classifier -------------------------

/// Classifies the actor and every slot of its `+0x2484` segment table into
/// side `1/2/3` with two cell probes `4.0` units to either side.
///
/// The actor-level result goes to `+0x1E7`; the per-slot copies use the
/// `+0x5EF` byte table with stride `0xA4` and the `+0x1EF0` position table
/// with stride `0xC`. When the `+0x2486` mirror flag is `1` the same
/// classification is repeated for the second half at index `i + n`.
///
/// # Original
/// - Ghidra: `FUN_80a56620` at `0x80A56620` (736 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56620_FUN_80a56620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segment/record owner; `+0xAC`/`+0xB0` world position,
///   `+0x38F` layer byte, `+4` descriptor word, `+0x2484` u16 count,
///   `+0x2486` u16 mirror flag.
///
/// # Side effects
/// Writes `+0x1E7` and up to `2n` bytes of the `+0x5EF` table.
///
/// # Safety
/// The `0x80070BA0`/`0x80070BF0` cell tests and the two tables must be live.
///
/// # Confidence
/// medium - the loop bounds, strides and probe geometry are literal; the
/// `0x400`/low-byte encoding of the two cell tests is the recorded contract
/// already used by `execute_state_wait_80a87030` and `set_block_model_transform_80a1e100`.
pub unsafe fn fire_bar_classify_segment_sides_80a56620(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbar = DaEnFireBar::at(this);
    let fbase = FBase::at(this);
    let x = body.pos().x();
    let y = body.pos().y();
    let half_width = read_f32(crate::platform::rel(PROBE_HALF_WIDTH));
    let layer = act.layer() as u32;
    let word = fbase.params();

    act.cc().set_unk_9f(w147_classify(x, y, half_width, layer, word));

    let count = fbar.segment_count() as usize;
    for i in 0..count {
        let px = x + crate::game::layouts::DaEnFireBar::at(this).seg_offset_x_at_byc_f32(i);
        let py = y + crate::game::layouts::DaEnFireBar::at(this).seg_offset_y_at_byc_f32(i);
        platform::write_u8(
            this + DaEnFireBar::OFFSET_SEG_SIDE + i * 0xA4,
            w147_classify(px, py, half_width, layer, word),
        );

        if fbar.mirror() == 1 {
            let j = i + count;
            let mx = x + read_f32(this + DaEnFireBar::OFFSET_SEG_OFFSET_X + j * 0xC);
            let my = y + read_f32(this + DaEnFireBar::OFFSET_SEG_OFFSET_Y + j * 0xC);
            platform::write_u8(
                this + DaEnFireBar::OFFSET_SEG_SIDE + j * 0xA4,
                w147_classify(mx, my, half_width, layer, word),
            );
        }
    }
}
