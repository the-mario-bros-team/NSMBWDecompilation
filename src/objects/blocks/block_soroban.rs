//! `daEnBlockSoroban_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnBlockSoroban};


/// Class-Y allocating constructor: `0x798` bytes, two animation holders, the
/// `remo_lift_soroban` sub-object and the class vtable.
///
/// # Original
/// - Ghidra: `FUN_80a213a0` at `0x80A213A0` (208 bytes)
/// - Symbol: `daEnBlockSoroban_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a213a0_FUN_80a213a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x798` zeroed bytes; initialises `+0x534` and `+0x698`, the
/// holder at `+0x6B8`, the sub-object at `+0x6F8` (vtable `0x80B330E0`) and
/// the animation holders at `+0x734` (temporary `0x803295D8`, final
/// `0x80329548`) and `+0x740`; clears `+0x6B4`, `+0x730`, `+0x75C`.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL loaded.
///
/// # Confidence
/// high - the size, both holder initialisations, three vtable stores and every
/// cleared word are literal. The base constructor is printed without
/// arguments, so `this` is passed explicitly (`// inferred:`).
pub unsafe fn class_init_80a213a0() -> usize {
    let actor = call1(FN_801628C0, 0x798) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN58_VT_BASE);
        call1(FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN58_VT_CLASS_Y));
        call1(FN_80069020, (actor + 0x698) as u32);
        DaEnBlockSoroban::at(actor).set_model_handle(0);
        call1(FN_80169CD0, (actor + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32);
        call1(FN_80168D10, (actor + DaEnBlockSoroban::OFFSET_UNK_6F8) as u32);
        DaEnBlockSoroban::at(actor).set_unk_6f8(crate::platform::rel(EN58_VT_SUB_Y));
        DaEnBlockSoroban::at(actor).set_second_clip(0);
        DaEnBlockSoroban::at(actor).set_unk_734(EN58_VT_ANIM_TEMP);
        DaEnBlockSoroban::at(actor).set_unk_738(0);
        DaEnBlockSoroban::at(actor).set_unk_73c(0);
        call1(FN_8016A5E0, (actor + 0x740) as u32);
        DaEnBlockSoroban::at(actor).set_unk_734(EN58_VT_ANIM_Y);
        DaEnBlockSoroban::at(actor).set_unk_75c(0);
    }
    actor
}

/// Class-Y spawn/setup step: binds the model, arms the collision query, sets
/// the default scale and enters the first state.
///
/// # Original
/// - Ghidra: `FUN_80a21470` at `0x80A21470` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21470_FUN_80a21470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; scale at `+0xDC`, position height at `+0xB0`, class
///   vtable at `+0x60`.
///
/// # Returns
/// `1` (the export's `undefined4` result).
///
/// # Side effects
/// Runs [`bind_soroban_model_80a217b0`] (model binder), writes the `1.0` scale to `+0xDC`,
/// calls the height setter `0x80021690`, fills the `+0x760` band with
/// `-8.0/8.0/8.0/-8.0`, installs three callbacks, registers the six-argument
/// collision query at `+0x534`, sets flags `0x260`, installs the three
/// `+0x580` callbacks, advances `+0x534`, seeds the `+0x734` holder from the
/// local player count when it is non-zero, and enters `0x80B6F8E8`.
///
/// # Safety
/// `this` must be a freshly constructed class-Y actor.
///
/// # Confidence
/// medium - every store and call is literal; the `CONCAT44(0x43300000, x ^
/// 0x80000000) - 0x80B2B790` sequence is the MWCC signed-int-to-double idiom,
/// so it is written as `(count as f32) as f64`, and the callbacks at `+0x580`
/// are only known by their installed slots.
pub unsafe fn setup_soroban_block_80a21470(this: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x80A2_17B0u32), || bind_soroban_model_80a217b0(this));

    let one = platform::read_u32(crate::platform::rel(EN58_DAT_80B2B784));
    DBaseActor::at(this).scale().set_x(f32::from_bits(one));
    DBaseActor::at(this).scale().set_y(f32::from_bits(one));
    DBaseActor::at(this).scale().set_z(f32::from_bits(one));
    call2_f64(EN58_FN_80021690, DBaseActor::at(this).pos().y() as f64, this as u32);

    let minus_eight = platform::read_u32(crate::platform::rel(EN58_DAT_80B2B788));
    let eight = platform::read_u32(crate::platform::rel(EN58_DAT_80B2B78C));
    DaEnBlockSoroban::at(this).collision_scale().set_x(f32::from_bits(one));
    DaEnBlockSoroban::at(this).collision_scale().set_y(f32::from_bits(one));
    DaEnBlockSoroban::at(this).collision_scale().set_z(f32::from_bits(one));
    DaEnBlockSoroban::at(this).set_collision_box(minus_eight);
    DaEnBlockSoroban::at(this).set_unk_764(eight);
    DaEnBlockSoroban::at(this).set_unk_768(eight);
    DaEnBlockSoroban::at(this).set_unk_76c(minus_eight);
    DaEnBlockSoroban::at(this).set_unk_770(EN58_FN_80020BF0 as u32);
    DaEnBlockSoroban::at(this).set_unk_774(EN58_FN_80020E70 as u32);
    DaEnBlockSoroban::at(this).set_unk_778(EN58_FN_80021010 as u32);
    call6(
        FN_8007FB10,
        (this + 0x534) as u32,
        this as u32,
        (this + DaEnBlockSoroban::OFFSET_COLLISION_BOX) as u32,
        3,
        DActor::at(this).layer() as u32,
        (this + DaEnBlockSoroban::OFFSET_COLLISION_SCALE) as u32,
    );

    DaEnBlockSoroban::at(this).set_unk_604(0x260);
    DaEnBlockSoroban::at(this).set_unk_580(EN58_FN_80021180 as u32);
    DaEnBlockSoroban::at(this).set_unk_584(EN58_FN_80021170 as u32);
    DaEnBlockSoroban::at(this).set_unk_588(EN58_FN_800211A0 as u32);
    call1(FN_8007F900, (this + 0x534) as u32);

    let players = platform::read_u8(platform::read_u32(EN58_DAT_80429D40) as usize + 0xD) as i8 as i32;
    if players != 0 {
        call3_f64(
            FN_80166EF0,
            (players as f32) as f64,
            (this + 0x734) as u32,
            0,
        );
        call2_f64(
            FN_80168FE0,
            DaEnBlockSoroban::at(this).lift_amount() as f64,
            (this + 0x6F8) as u32,
        );
    }

    let set_clip = platform::read_u32(platform::read_u32(this + DBase::OFFSET_VPTR) as usize + 0xD4) as usize;
    call2(set_clip, this as u32, crate::platform::rel(EN58_STATE_Y3));
    1
}

/// Advances the `+0x6B8` holder's own animation by one step.
///
/// # Original
/// - Ghidra: `FUN_80a21640` at `0x80A21640` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21640_FUN_80a21640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; holder at `+0x6B8`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// One virtual call through holder vtable `+0x14`.
///
/// # Safety
/// The holder and its vtable must be valid.
///
/// # Confidence
/// high - the single virtual call and the constant result are literal.
pub unsafe fn call_model_node_slot_14_80a21640(this: usize) -> u32 {
    let update = platform::read_u32(DaEnBlockSoroban::at(this).model_node() as usize + 0x14) as usize;
    call1(update, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32);
    1
}

/// Advances the `+0x534` animation holder by one step.
///
/// # Original
/// - Ghidra: `FUN_80a21670` at `0x80A21670` (40 bytes)
/// - Symbol: `daEnIcicle_c::executeState_ParentChildDel()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21670_FUN_80a21670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; holder at `+0x534`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Calls `0x8007F950`.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - one call and a constant result.
pub unsafe fn da_en_icicle_c_execute_state_parent_child_del(this: usize) -> u32 {
    call1(FN_8007F950, (this + 0x534) as u32);
    1
}

/// Rebuilds the class-Y transform matrix from the position and the three
/// angles, commits it to the holder and latches the translation.
///
/// # Original
/// - Ghidra: `FUN_80a216a0` at `0x80A216A0` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a216a0_FUN_80a216a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; position at `+0xAC`, angles at `+0x100..+0x104`,
///   scratch matrix at `+0x7C`, holder at `+0x6B8`, scale vector at `+0xDC`.
///
/// # Side effects
/// Rotates the position by the angle vector (`0x80064AF0`), builds the matrix
/// (`0x801C0BD0`), writes the three components through
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, commits the matrix and the scale to
/// the holder, samples it back with `0x80168180` and stores matrix words
/// `3`/`7`/`11` at `+0x788`/`+0x78C`/`+0x790`.
///
/// # Safety
/// The holder must be initialised and `this + 0x7C` writable.
///
/// # Confidence
/// medium - the call order, every offset and the three sampled words are
/// literal; the assignment of the three angle slots follows the established
/// roles of the three writer helpers in this file.
pub unsafe fn rebuild_soroban_matrix_80a216a0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: the export feeds `+0x102` to 0x8016EDD0, `+0x100` to
    // 0x8016ECB0 and `+0x104` to 0x8016EEF0.
    let mut component_a = crate::platform::GuestLocal::new( [rotation[1]]);
    call2(
        FN_8016EDD0,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        component_a.as_mut_ptr() as u32,
    );
    let mut component_b = crate::platform::GuestLocal::new( [rotation[0]]);
    call2(
        FN_8016ECB0,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        component_b.as_mut_ptr() as u32,
    );
    let mut component_c = crate::platform::GuestLocal::new( [rotation[2]]);
    call2(
        FN_8016EEF0,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        component_c.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    call2(FN_8016A1A0, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32, 0);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(FN_80168180, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32, 1, matrix.as_mut_ptr() as u32);
    DaEnBlockSoroban::at(this).latched_translation().set_x(f32::from_bits(matrix[3]));
    DaEnBlockSoroban::at(this).latched_translation().set_y(f32::from_bits(matrix[7]));
    DaEnBlockSoroban::at(this).latched_translation().set_z(f32::from_bits(matrix[11]));
}

/// Binds the `remo_lift_soroban` model, its `change_mark_A` clip and the
/// second animation holder of class Y.
///
/// # Original
/// - Ghidra: `FUN_80a217b0` at `0x80A217B0` (424 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a217b0_FUN_80a217b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; loader context at `+0x698`, model slot at `+0x6B4`,
///   holder at `+0x6B8`, clip holder at `+0x6F8`, holder at `+0x734`.
///
/// # Side effects
/// Resets the loader context, loads `g3d/remo_lift_soroban.brres`, looks up
/// the `remo_block` node, binds the mesh (mode `0x23`), binds the
/// `change_mark_A` clip pair, sets the `1.0`/`0.0` blend values, binds the
/// second holder and finishes the loader.
///
/// # Safety
/// The loader context and both holders must be initialisable; the resource
/// must exist in the game archive.
///
/// # Confidence
/// medium - the resource strings, name strings, modes and offsets are literal;
/// which of the two returned words is the clip and which is the mesh is
/// inferred from the surrounding binder calls.
pub unsafe fn bind_soroban_model_80a217b0(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN58_DAT_80377C48 as usize),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        (platform::read_u32(EN58_DAT_8042A038) as usize + 4) as u32,
        crate::platform::rel(EN58_NAME_REMO_LIFT),
        crate::platform::rel(EN58_RES_REMO_LIFT),
    );
    DaEnBlockSoroban::at(this).set_model_handle(model);

    let mesh = call2(FN_80239E30, (this + DaEnBlockSoroban::OFFSET_MODEL_HANDLE) as u32, crate::platform::rel(EN58_NAME_REMO_BLOCK));
    let mut mesh_word = crate::platform::GuestLocal::new( [mesh]);
    call6(
        FN_80169D90,
        (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32,
        mesh_word.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BF0, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32);

    let mut clip = call2(FN_8023A0B0, (this + DaEnBlockSoroban::OFFSET_MODEL_HANDLE) as u32, crate::platform::rel(EN58_NAME_CHANGE_MARK_A));
    let mut model_word = crate::platform::GuestLocal::new( [mesh]);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_801650D0,
        (this + 0x6F8) as u32,
        model_word.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0,
    );
    let mut attach = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x6F8) as u32,
        (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32,
        attach.as_mut_ptr() as u32,
        1,
    );
    call3_f64(FN_80169F80, read_f32(crate::platform::rel(EN58_DAT_80B2B784)) as f64, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32, (this + 0x6F8) as u32);
    call2_f64(FN_80168FE0, DaEnBlockSoroban::at(this).lift_amount() as f64, (this + 0x6F8) as u32);

    let second = call2(FN_8023A200, (this + DaEnBlockSoroban::OFFSET_MODEL_HANDLE) as u32, crate::platform::rel(EN58_NAME_REMO_BLOCK));
    DaEnBlockSoroban::at(this).set_second_clip(second);
    let mut second_word = crate::platform::GuestLocal::new( [second]);
    let mut model_word_b = crate::platform::GuestLocal::new( [mesh]);
    call6(
        FN_80166830,
        (this + 0x734) as u32,
        model_word_b.as_mut_ptr() as u32,
        second_word.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0,
        1,
    );
    let mut latch = crate::platform::GuestLocal::new( [DaEnBlockSoroban::at(this).second_clip()]);
    call5(
        FN_80166BD0,
        (this + 0x734) as u32,
        (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32,
        latch.as_mut_ptr() as u32,
        0,
        1,
    );
    let commit = platform::read_u32(DaEnBlockSoroban::at(this).model_node() as usize + 0x18) as usize;
    call2(commit, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32, (this + 0x734) as u32);
    call3_f64(FN_80166F10, read_f32(crate::platform::rel(EN58_DAT_80B2B798)) as f64, (this + 0x734) as u32, 0);
    call1(FN_800690E0, (this + 0x698) as u32);
}

/// Raises the `Wm_en_burst_s` costume effect when the local player count
/// changes.
///
/// # Original
/// - Ghidra: `FUN_80a21960` at `0x80A21960` (196 bytes)
/// - Symbol: `daEnIcicle_c::executeState_DownWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21960_FUN_80a21960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; effect origin at `+0x788`, holder at `+0x734`.
///
/// # Side effects
/// Compares the local player count (`_DAT_80429d40 + 0xD`) with the frame
/// currently bound to `+0x734`; on a mismatch it spawns the
/// `Wm_en_burst_s` effect at `(+0x788, +0x78C, 5500.0)` and rebinds the
/// holder.
///
/// # Safety
/// The holder must be initialised; the effect system must be live.
///
/// # Confidence
/// medium - the comparison, the three origin words and both calls are literal;
/// the `CONCAT44`/`ldexpf` guards are the signed-int-to-double idiom
/// (`(count as f32) as f64`), and the effect is identified by its name string.
pub unsafe fn da_en_icicle_c_execute_state_down_wait(this: usize) {
    // `0x80429D40` holds a pointer (`lwz r5,-0x62C0(r4)`); the count is its
    // byte `+0xD`.
    let players = platform::read_u8(platform::read_u32(EN58_DAT_80429D40) as usize + 0xD) as i8 as i32;
    let wanted = (players as f32) as f64;
    // The frame comes back in `f1` (`fcmpu f31,f1`), not `r3`.
    let current = call2_ret_f32(EN58_FN_80166EE0, (this + 0x734) as u32, 0) as f64;
    if wanted != current {
        let mut origin = crate::platform::GuestLocal::new( [
            DaEnBlockSoroban::at(this).latched_translation().x().to_bits(),
            DaEnBlockSoroban::at(this).latched_translation().y().to_bits(),
            platform::read_u32(crate::platform::rel(EN58_DAT_80B2B79C)),
        ]);
        call5(
            FN_8016C890,
            crate::platform::rel(EN58_NAME_EFFECT_BURST_S),
            0,
            origin.as_mut_ptr() as u32,
            0,
            0,
        );
        call3_f64(FN_80166EF0, wanted, (this + 0x734) as u32, 0);
    }
}

/// Advances the `+0x6B8` holder only while the `+0x794` blend is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80a21a30` at `0x80A21A30` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21a30_FUN_80a21a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; blend word at `+0x794`, holder at `+0x6B8`, animation at
///   `+0x6F8`.
///
/// # Side effects
/// When `+0x794` is not `0.0`, calls holder vtable `+0x1C`; if `0x80169020`
/// then reports the animation finished, it writes `0.0` to `+0x794`.
///
/// # Safety
/// The holder and animation must be initialised.
///
/// # Confidence
/// medium - the guard, the vtable slot and the sentinel are literal; the
/// "animation finished" reading of `0x80169020` is established elsewhere in
/// this file.
pub unsafe fn update_soroban_blend_80a21a30(this: usize) {
    if DaEnBlockSoroban::at(this).blend_weight() != read_f32(crate::platform::rel(EN58_DAT_80B2B798)) {
        let update = platform::read_u32(DaEnBlockSoroban::at(this).model_node() as usize + 0x1C) as usize;
        call1(update, (this + DaEnBlockSoroban::OFFSET_MODEL_NODE) as u32);
        if call1(FN_80169020, (this + 0x6F8) as u32) != 0 {
            DaEnBlockSoroban::at(this).set_blend_weight(read_f32(crate::platform::rel(EN58_DAT_80B2B798)));
        }
    }
}

/// Class-Z deleting destructor: runs the base destructor, then frees the
/// allocation when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80a21f90` at `0x80A21F90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a21f90_FUN_80a21f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Object to tear down; may be null.
/// * `free_flag` - positive values free the allocation through `0x802B9280`.
///
/// # Returns
/// `this`, or `0` for a null input.
///
/// # Side effects
/// Tears down the object through `0x8015F800` and returns the block to the
/// heap when the flag is positive.
///
/// # Safety
/// `this` must be a live instance or null.
///
/// # Confidence
/// high - every branch and call is literal.
pub unsafe fn destroy_state_id_80a21f90(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Argument-swapping forwarder at `0x80A220B0` (twin of `0x80A220E0`).
///
/// # Original
/// - Ghidra: `FUN_80a220b0` at `0x80A220B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a220b0_FUN_80a220b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything the target does; nothing local.
///
/// # Safety
/// Both values must be valid for `0x802DCBFC`.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is unknown.
pub unsafe fn call_interface_slot_18_80a220b0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder at `0x80A220E0`.
///
/// # Original
/// - Ghidra: `FUN_80a220e0` at `0x80A220E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a220e0_FUN_80a220e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything the target does; nothing local.
///
/// # Safety
/// Both values must be valid for `0x802DCBFC`.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is unknown.
pub unsafe fn call_interface_slot_24_80a220e0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// State `Wait`, entry: does nothing.
///
/// # Original
/// - Address: `0x80A21DA0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_soroban_initialize_state_wait(_this: usize) {
}

/// State `Wait`, every frame: tail call of `0x80A21AA0`.
///
/// # Original
/// - Address: `0x80A21DC0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_soroban_execute_state_wait(this: usize) {
    bump_soroban_block_80a21aa0(this);
}

/// State `Wait`, leave: does nothing.
///
/// # Original
/// - Address: `0x80A21DB0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_soroban_finalize_state_wait(_this: usize) {
}

/// Handles a hit while the block waits, then moves the value of the player's
/// object (`0x8005F900` of the byte `+0x694`, word `+0x14D4`) one step on: stores
/// `value + 1` as the frame of the animation at `+0x734` and in the record at
/// `0x80429D40`, and when the frame changed starts an effect and plays the
/// sounds for it.
///
/// # Original
/// - Address: `0x80A21AA0` (`d_enemiesNP`), 624 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// medium - calls, constants and offsets are literal; what the value counts is inferred. Not proven by a run.
pub unsafe fn bump_soroban_block_80a21aa0(this: usize) {
    let manager = this + 0x394;
    let get_state = crate::platform::read_u32(crate::platform::read_u32(manager) as usize + 0x28);
    let current = crate::platform::call1(get_state as usize, manager as u32);
    let is_same = crate::platform::read_u32(crate::platform::read_u32(current as usize) as usize + 0x14);
    if crate::platform::call2(is_same as usize, current, crate::platform::rel(0x80B6_F8E8)) == 0 {
        return;
    }
    let mode = crate::platform::call1(0x8002_12C0, this as u32) & 0xFF;
    if mode == 0 {
        return;
    }
    if mode == 1 {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2A34,
        );
        crate::platform::write_u8(this + 0x68A, 2);
        crate::platform::write_u8(this + 0x689, 0);
    } else {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2A74,
        );
        crate::platform::write_u8(this + 0x68A, 1);
        crate::platform::write_u8(this + 0x689, 1);
    }

    let player = crate::platform::call1(0x8005_F900, crate::platform::read_u8(this + 0x694) as i8 as i32 as u32) as usize;
    if player == 0 {
        return;
    }
    let record = crate::platform::read_u32(0x8042_9D40) as usize;
    if crate::platform::read_u8(record + 0xD) == 0 {
        crate::platform::write_u8(record + 0xF, 1);
    }
    let value = crate::platform::read_u32(player + 0x14D4).wrapping_add(1) as i8;
    let animation = (this + 0x734) as u32;
    let old_frame = crate::game::bases::call_f32_u32x2_f32(0x8016_6EE0, 0.0, animation, 0);
    crate::game::bases::call_f32_u32x2(0x8016_6EF0, f32::from(value), animation, 0);
    crate::platform::write_u8(crate::platform::read_u32(0x8042_9D40) as usize + 0xD, value as u8);
    crate::platform::write_u8(crate::platform::read_u32(0x8042_9D40) as usize + 0xE, crate::platform::read_u8(this + 0x694));
    if old_frame == f32::from(value) {
        return;
    }

    let mut position = crate::platform::GuestLocal::new([
        crate::platform::read_f32(this + 0x788),
        crate::platform::read_f32(this + 0x78C),
        crate::platform::read_f32(crate::platform::rel(0x80B2_B79C)),
    ]);
    crate::platform::call5(0x8016_C890, crate::platform::rel(0x80B3_9468), 0, position.as_mut_ptr() as u32, 0, 0);

    let play = |sound_id: u32| {
        let player_number = crate::platform::call1(0x8006_9530, crate::platform::read_u8(this + 0x694) as i8 as i32 as u32);
        let sound = crate::platform::read_u32(0x8042_9D60);
        let mut screen = crate::platform::GuestLocal::new([0u32; 2]);
        crate::platform::call2(0x8006_A4B0, screen.as_mut_ptr() as u32, (this + 0xAC) as u32);
        crate::platform::call4(0x8019_8C30, sound, sound_id, screen.as_mut_ptr() as u32, player_number);
    };
    let first_frame = crate::platform::read_f32(crate::platform::rel(0x80B2_B798));
    if old_frame == first_frame {
        crate::platform::write_f32(this + 0x794, crate::platform::read_f32(crate::platform::rel(0x80B2_B784)));
        // `f1` still holds the constant just compared; `0x80168FE0` stores it as the frame.
        crate::game::bases::call_f32_u32(0x8016_8FE0, first_frame, (this + 0x6F8) as u32);
    } else {
        play(679);
    }
    play(678);
}
