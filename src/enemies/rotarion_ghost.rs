//! `daEnRotarionGhost_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Places the actor on the marked point and replies the tail clip.
///
/// # Original
/// - Ghidra: `FUN_80af7330` at `0x80AF7330` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7330_FUN_80af7330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; marked-point index `+0x7E4`, tail holder `+0x664`.
///
/// # Side effects
/// Copies the marked world position into `+0xAC`/`+0xB0`, binds
/// `Wm_en_teresatail` through the `+0x664` slot `+0xA0`, runs
/// [`fn_80af7240`] and steps the `+0x544` holder.
///
/// # Safety
/// The manager returned by `0x80162590` and the `+0x664` holder must be
/// valid when present.
///
/// # Confidence
/// medium - the index, the clip name and the slot offsets are literal; the
/// `0x80162590` manager identity is not established.
pub unsafe fn da_en_rotarion_ghost_execute_state_rotetion_move(this: usize) {
    let manager = call0_ret_u32(FN_80162590);
    if manager != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call3(
            crate::platform::rel(EN88_FN_80732AD0),
            manager,
            platform::read_u32(this + 0x7E4),
            position.as_mut_ptr() as u32,
        );
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(position[0]));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(position[1]));
    }
    let holder_vtable = platform::read_u32(this + 0x664) as usize;
    let bind_tail = platform::read_u32(holder_vtable + 0xA0) as usize;
    call6(
        bind_tail,
        (this + 0x664) as u32,
        crate::platform::rel(EN88_STR_80B64058) as u32,
        0,
        (this + 0x7CC) as u32,
        0,
        0,
    );
    platform::in_frame(crate::platform::rel(0x80AF_7240u32), || fn_80af7240(this));
    release_via_slot(this + 0x544, 0x1C);
}


/// Registers the single `daEnRotarionGhost_c` state, `Rot...` (a truncated
/// rotation state), with vtable `0x80B64358` and callback `0x80AF7630`.
///
/// # Original
/// - Ghidra: `FUN_80af7520` at `0x80AF7520` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7520_FUN_80af7520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and link node.
///
/// # Safety
/// Writable BSS/data and readable parameter block/name string.
///
/// # Confidence
/// high - one `daEnRotarionGhost_c::StateID_*` string; the suffix is truncated.
pub unsafe fn register_rotarion_ghost_states() {
    register_state(
        crate::platform::rel(0x80B7_7BE0),
        crate::platform::rel(0x80B7_7BF0),
        crate::platform::rel(0x80B6_432C), // StateID_Rot (truncated)
        crate::platform::rel(0x80B6_4358),
        crate::platform::rel(0x80B6_4308),
        crate::platform::rel(0x80AF_7630),
        None,
    );
}

// ---------------------------------------------------------------------------
// 13c. Per-state callbacks installed by already-translated state tables.
// ---------------------------------------------------------------------------

/// `daEnRotarionGhost_c` state callback.
///
/// Installed by [`register_rotarion_ghost_states`] at `0x80AF7520`.
///
/// # Original
/// - Ghidra: `FUN_80af7630` at `0x80AF7630` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7630_FUN_80af7630.c`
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
/// high - the callback shape is identical to the other translated tables.
pub unsafe fn s_f_state_virtual_id_da_en_rotarion_ghost_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Deleting-destructor forwarder of the `daEnRotarionGhost_c` block.
///
/// # Original
/// - Ghidra: `FUN_80af7750` at `0x80AF7750` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7750_FUN_80af7750.c`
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
pub unsafe fn s_f_state_id_da_en_rotarion_ghost_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the `daEnRotarionGhost_c` deleting-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80af7780` at `0x80AF7780` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7780_FUN_80af7780.c`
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
pub unsafe fn s_f_state_id_da_en_rotarion_ghost_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Releases both animation holders and reports success.
///
/// # Original
/// - Ghidra: `FUN_80af6840` at `0x80AF6840` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6840_FUN_80af6840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; holders at `+0x544` and `+0x584`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls vtable slot `+0x14` of both holders with the holder as `this`.
///
/// # Safety
/// Both holders must be bound and carry a callable `+0x14` slot.
///
/// # Confidence
/// high - both receiver registers and both slot offsets are printed.
pub unsafe fn fn_80af6840(this: usize) -> u32 {
    release_via_slot(this + 0x544, 0x14);
    release_via_slot(this + 0x584, 0x14);
    1
}

/// Registers a fifteen-word ground-effect record at the actor position.
///
/// The record is `{0, x, y - 4.0, z, 1.2, 1.2, 1.2, 0.0 x 8}`; the three
/// `1.2` words are the record's scale and the eight zeroes its speed.
///
/// # Original
/// - Ghidra: `FUN_80af6b50` at `0x80AF6B50` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6b50_FUN_80af6b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; position `+0xAC..+0xB4`, layer at `+0x484`.
///
/// # Returns
/// The word returned by `0x800B8700`.
///
/// # Side effects
/// Calls `0x800B8700` and arms the record with `0x802DCA98` for `0x3C`
/// frames.
///
/// # Safety
/// `this` and the `+0x484` collision layer must be valid.
///
/// # Confidence
/// high - every field value, the `0x3C` lifetime and the callback are literal.
pub unsafe fn fn_80af6b50(this: usize) -> u32 {
    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[0] = 0;
    record[1] = platform::read_u32(this + 0xAC);
    record[2] = (read_f32(this + 0xB0) - read_f32(crate::platform::rel(EN88_FLOAT_80B314D8))).to_bits();
    record[3] = platform::read_u32(this + 0xB4);
    record[4] = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B314D4));
    record[5] = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B314D4));
    record[6] = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B314D4));
    for word in record.iter_mut().skip(7) {
        *word = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B314C4));
    }
    let result = call3(
        EN88_FN_800B8700,
        (this + 0x484) as u32,
        record.as_mut_ptr() as u32,
        1,
    );
    call4(
        EN88_FN_802DCA98,
        record.as_mut_ptr() as u32,
        crate::platform::rel(EN88_FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// Rebuilds the two holder transforms from the actor's position and angles.
///
/// The first holder `+0x544` gets the matrix at `+0x7C` built from
/// `+0xAC..+0xB4` and the three halfword angles at `+0x100..+0x104`; the
/// second holder `+0x584` gets a copy built from the first holder's slot-3
/// output (`+0x7CC..+0x7D4`) lowered by `24.0`. Both outputs are also stored
/// at `+0x7CC`/`+0x7D8`.
///
/// # Original
/// - Ghidra: `FUN_80af6cd0` at `0x80AF6CD0` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6cd0_FUN_80af6cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; holders `+0x544`/`+0x584`, two transform records.
///
/// # Side effects
/// Writes the `+0x7C` matrix, both holders, and `+0x7CC..+0x7E0`.
///
/// # Safety
/// Both holders must be bound and the animation state readable.
///
/// # Confidence
/// medium - every call and offset is literal; the roles of the holder
/// setters `0x8016A220`/`0x8016A1A0` are inferred from their call order.
pub unsafe fn fn_80af6cd0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(this + 0xAC),
        read_f32(this + 0xB0),
        read_f32(this + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);
    call3(
        EN88_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        EN88_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        EN88_FN_8016EDD0,
        (this + 0x7C) as u32,
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        EN88_FN_8016ECB0,
        (this + 0x7C) as u32,
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        EN88_FN_8016EEF0,
        (this + 0x7C) as u32,
        angle.as_mut_ptr() as u32,
    );

    call2(EN88_FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(EN88_FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(EN88_FN_8016A220, (this + 0x544) as u32, 0);
    call2(EN88_FN_8016A1A0, (this + 0x544) as u32, 0);
    call1(EN88_FN_80168400, (this + 0x544) as u32);

    // observed 0x80168180 fills a 12-word matrix; the translation words are
    // 3/7/11 (`0x80AF6DBC lfs 0x64(r1)` from base `r1+0x38`).
    let mut out = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        EN88_FN_80168180,
        (this + 0x544) as u32,
        3,
        out.as_mut_ptr() as u32,
    );
    platform::write_u32(this + 0x7CC, out[3]);
    platform::write_u32(this + 0x7D0, out[7]);
    platform::write_u32(this + 0x7D4, out[11]);

    call3(
        EN88_FN_80168180,
        (this + 0x544) as u32,
        0,
        out.as_mut_ptr() as u32,
    );
    platform::write_u32(this + 0x7D8, out[3]);
    platform::write_u32(this + 0x7DC, out[7]);
    platform::write_u32(this + 0x7E0, out[11]);

    let mut position = crate::platform::GuestLocal::new( [
        read_f32(this + 0x7CC),
        read_f32(this + 0x7D0),
        read_f32(this + 0x7D4) - read_f32(crate::platform::rel(EN88_FLOAT_80B314E0)),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    call3(
        EN88_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        EN88_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        EN88_FN_8016EDD0,
        (this + 0x7C) as u32,
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        EN88_FN_8016ECB0,
        (this + 0x7C) as u32,
        angle.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        EN88_FN_8016EEF0,
        (this + 0x7C) as u32,
        angle.as_mut_ptr() as u32,
    );
    call2(EN88_FN_8016A170, (this + 0x584) as u32, (this + 0x7C) as u32);
    call2(EN88_FN_8016A150, (this + 0x584) as u32, (this + 0xDC) as u32);
    call2(EN88_FN_8016A1A0, (this + 0x584) as u32, 0);
}

/// Binds the `teresa`, `fog` and `Wm_en_teresatail` layers to the actor.
///
/// The variant index is `+0x7E4 % 9`. The first animation layer at `+0x544`
/// uses the per-variant clip names from `0x80B63FB0`/`0x80B64014`; the second
/// at `+0x584` and the material layer at `+0x790` both use `fog`. All three
/// blends are set to `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80af6ed0` at `0x80AF6ED0` (572 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6ed0_FUN_80af6ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`lwz r8,0x7E4(r3)`).
///
/// # Arguments
/// * `actor` - the teresa actor; the incoming `r3`.
///
/// # Side effects
/// Allocates `g3d/teresa.brres`, binds three animation holders, the nine
/// per-variant clips and the `fog` material.
///
/// # Safety
/// The model holder and every animation holder must be writable.
///
/// # Confidence
/// medium - every call, name and field is literal; the three binder signatures
/// are inferred from their call shapes.
pub unsafe fn fn_80af6ed0(actor: usize) {
    let variant = (platform::read_u32(actor + 0x7E4) % 9) as usize;

    call5(
        EN88_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN88_WORD_80377C48 as usize),
        0,
        0x20,
    );
    let model = call3(
        EN88_FN_800DF180,
        (platform::read_u32(DAT_8042A038) + 4) as u32,
        crate::platform::rel(EN88_STR_80B6404C) as u32,
        crate::platform::rel(EN88_STR_80B64038) as u32,
    );
    platform::write_u32(actor + 0x540, model);

    let clip_name = platform::read_u32(crate::platform::rel(EN88_TBL_80B63FB0) + variant * 4);
    let animation = call2(EN88_FN_80239E30, (actor + 0x540) as u32, clip_name);
    let mut animation_word = crate::platform::GuestLocal::new( [animation]);
    call6(
        EN88_FN_80169D90,
        (actor + 0x544) as u32,
        animation_word.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(EN88_FN_80064BD0, (actor + 0x544) as u32);

    let animation_name = platform::read_u32(crate::platform::rel(EN88_TBL_80B64014) + variant * 4);
    let clip = call2(EN88_FN_8023A0B0, (actor + 0x540) as u32, animation_name);
    let mut front = crate::platform::GuestLocal::new( [animation]);
    let mut back = crate::platform::GuestLocal::new( [clip]);
    call5(
        EN88_FN_801650D0,
        (actor + 0x5C4) as u32,
        front.as_mut_ptr() as u32,
        back.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        EN88_FN_801651F0,
        (actor + 0x5C4) as u32,
        (actor + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        EN88_FN_80169F80,
        read_f32(crate::platform::rel(EN88_FLOAT_80B314CC)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5C4) as u32,
    );
    call2_f64(
        EN88_FN_801680E0,
        read_f32(crate::platform::rel(EN88_FLOAT_80B314CC)) as f64,
        (actor + 0x5C4) as u32,
    );

    let fog_animation = call2(
        EN88_FN_80239E30,
        (actor + 0x540) as u32,
        crate::platform::rel(EN88_STR_80B64054) as u32,
    );
    let mut fog_word = crate::platform::GuestLocal::new( [fog_animation]);
    call6(
        EN88_FN_80169D90,
        (actor + 0x584) as u32,
        fog_word.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x224,
        1,
        0,
    );
    call1(EN88_FN_80064BD0, (actor + 0x584) as u32);

    let fog_clip = call2(
        EN88_FN_8023A0B0,
        (actor + 0x540) as u32,
        crate::platform::rel(EN88_STR_80B64054) as u32,
    );
    let mut front = crate::platform::GuestLocal::new( [fog_animation]);
    let mut back = crate::platform::GuestLocal::new( [fog_clip]);
    call5(
        EN88_FN_801650D0,
        (actor + 0x5FC) as u32,
        front.as_mut_ptr() as u32,
        back.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    let mut clip_word = crate::platform::GuestLocal::new( [fog_clip]);
    call4(
        EN88_FN_801651F0,
        (actor + 0x5FC) as u32,
        (actor + 0x584) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        EN88_FN_80169F80,
        read_f32(crate::platform::rel(EN88_FLOAT_80B314CC)) as f64,
        (actor + 0x584) as u32,
        (actor + 0x5FC) as u32,
    );
    call2_f64(
        EN88_FN_801680E0,
        read_f32(crate::platform::rel(EN88_FLOAT_80B314CC)) as f64,
        (actor + 0x5FC) as u32,
    );

    let material = call2(
        EN88_FN_8023A270,
        (actor + 0x540) as u32,
        crate::platform::rel(EN88_STR_80B64054) as u32,
    );
    let mut animation_arg = crate::platform::GuestLocal::new( [fog_animation]);
    let mut material_arg = crate::platform::GuestLocal::new( [material]);
    call6(
        EN88_FN_80167420,
        (actor + 0x790) as u32,
        animation_arg.as_mut_ptr() as u32,
        material_arg.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    let mut material_word = crate::platform::GuestLocal::new( [material]);
    call5(
        EN88_FN_80167800,
        (actor + 0x790) as u32,
        (actor + 0x584) as u32,
        material_word.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        EN88_FN_80169F80,
        read_f32(crate::platform::rel(EN88_FLOAT_80B314CC)) as f64,
        (actor + 0x584) as u32,
        (actor + 0x790) as u32,
    );

    call1(EN88_FN_800690E0, (actor + 0x524) as u32);
}

/// Reports `1` once the side-change probe has fired and clears `+0x7F0`.
///
/// # Original
/// - Ghidra: `FUN_80af7110` at `0x80AF7110` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7110_FUN_80af7110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; latch at `+0x7F0`.
///
/// # Returns
/// `1` when the latch was cleared or was already clear, otherwise `0`.
///
/// # Side effects
/// Calls the probe `0x80097B30` and clears the halfword at `+0x7F0`.
///
/// # Safety
/// `this` must be live and the probe data at `0x80B31488` readable.
///
/// # Confidence
/// high - the test, the clearing store and both returns are literal; only the
/// probe's name is unknown.
pub unsafe fn fn_80af7110(this: usize) -> u32 {
    if platform::read_u16(this + 0x7F0) != 0 {
        let hit = call3(
            FN_80097B30,
            this as u32,
            crate::platform::rel(EN88_DAT_80B31488) as u32,
            crate::platform::rel(EN88_DAT_80B3148C) as u32,
        );
        if hit != 0 {
            platform::write_u16(this + 0x7F0, 0);
        }
        if platform::read_u16(this + 0x7F0) == 0 {
            return 1;
        }
    }
    0
}

/// Converts a direction into a side-aware aim angle and accumulates it into
/// `+0x100`.
///
/// For side `0` the angle is `atan2(x, y) - 0x4000`; for side `1` it is
/// `atan2(x, -y) + 0x4000`. The result is clamped to `+-0xE38` before
/// `0x8015F4F0` adds it to the heading at `+0x100`.
///
/// # Original
/// - Ghidra: `FUN_80af7180` at `0x80AF7180` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7180_FUN_80af7180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; side at `+0x348`, heading at `+0x100`.
/// - `direction`: two `f32` words (x, y).
/// - `flags`: third argument of `0x8015F4F0`.
///
/// # Returns
/// The clamped signed angle.
///
/// # Side effects
/// Updates the heading halfword at `+0x100`.
///
/// # Safety
/// `direction` must point to at least two readable `f32` words.
///
/// # Confidence
/// medium - the branch, the clamp and the two constants are literal; the role
/// of `0x801611C0` as `atan2` is inferred from its two-float signature.
pub unsafe fn fn_80af7180(this: usize, direction: usize, flags: u32) -> i32 {
    let angle = if platform::read_u8(this + 0x348) == 0 {
        let raw = call2_f64_f64(
            FN_801611C0,
            read_f32(direction) as f64,
            read_f32(direction + 4) as f64,
        ) as u16 as i16;
        raw.wrapping_sub(0x4000)
    } else {
        let raw = call2_f64_f64(
            FN_801611C0,
            read_f32(direction) as f64,
            -(read_f32(direction + 4) as f64),
        ) as u16 as i16;
        raw.wrapping_add(0x4000)
    };
    let mut clamped = angle as i32;
    if clamped < -0xE37 {
        clamped = -0xE38;
    }
    if clamped > 0xE37 {
        clamped = 0xE38;
    }
    let mut heading = crate::platform::GuestLocal::new( [platform::read_u16(this + 0x100)]);
    call3(
        FN_8015F4F0,
        heading.as_mut_ptr() as u32,
        clamped as u32,
        flags,
    );
    platform::write_u16(this + 0x100, heading[0]);
    clamped
}

/// Turns the actor towards the object under the `0x80064740` probe.
///
/// When the probe returns an object, the offset between the probe position
/// and the actor's spawn offset is aimed through [`fn_80af7180`]. A sign
/// change of the probe's first output flips the side byte `+0x348` and arms
/// `+0x7F0`.
///
/// # Original
/// - Ghidra: `FUN_80af7240` at `0x80AF7240` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7240_FUN_80af7240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; offsets `+0xD0..+0xD8`, side `+0x348`.
///
/// # Side effects
/// Writes `+0x348`, `+0x7F0` and the heading through [`fn_80af7180`].
///
/// # Safety
/// `this` must be live; the probe must be valid.
///
/// # Confidence
/// medium - the probe call, the side flip and the aim call are literal; the
/// probe's two outputs are only known by their use as a height and a sign.
pub unsafe fn fn_80af7240(this: usize) {
    let mut surface = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let probe = call2(
        FN_80064740,
        this as u32,
        surface.as_mut_ptr() as u32,
    ) as usize;
    if probe == 0 {
        return;
    }
    let target_x = read_f32(probe + 0xAC) + read_f32(this + 0xD0);
    let target_y = read_f32(probe + 0xB0) + read_f32(this + 0xD4);
    let dx = target_x - read_f32(this + 0xAC);
    let dy = target_y - read_f32(this + 0xB0);
    let mirrored = surface[0] < 0.0;
    if (platform::read_u8(this + 0x348) != 0) != mirrored {
        platform::write_u8(this + 0x348, mirrored as u8);
        platform::write_u16(this + 0x7F0, 1);
    }
    let mut direction = crate::platform::GuestLocal::new( [dx, dy]);
    platform::in_frame(crate::platform::rel(0x80AF_7180u32), || fn_80af7180(this, direction.as_mut_ptr() as usize, 0x200));
    platform::in_frame(crate::platform::rel(0x80AF_7110u32), || fn_80af7110(this));
}
