//! `daEnTestman_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `demo_battleA` clip and zeroes the three speed words.
///
/// The clip name is looked up on the model at `+0x540` and attached to the
/// animator at `+0x584`; `0x80169F80` starts it at the shared `1.0` rate and
/// the two blends come from `0x80B31F30` and `0x80B31F40`.
///
/// # Original
/// - Ghidra: `FUN_80b0e8c0` at `0x80B0E8C0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e8c0_FUN_80b0e8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Attaches and starts the clip and writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// `this` must be live with `+0x540` and `+0x584` bound.
///
/// # Confidence
/// high - the name, the four engine calls and the three stores are literal;
/// the stored float is the block's shared zero speed.
pub unsafe fn da_en_testman_initialize_state_ready_st(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN115_STR_80B68420) as u32,
    )]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F30)) as f64,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F40)) as f64,
        (this + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(EN115_DAT_80B31F34));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Per-frame step of the `larry` actor with the clip-end state switch.
///
/// The body advances the model holder, runs the two base updates
/// `0x8006CDE0`/`0x800955F0`, stops the horizontal speed when the `+0x1EC`
/// probe succeeds and switches to the `0x80B78A48` state when the animation
/// at `+0x584` has ended.
///
/// # Original
/// - Ghidra: `FUN_80b0e970` at `0x80B0E970` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e970_FUN_80b0e970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Advances the holder, may write `+0xEC` and may call the state switch
/// `vtable[0xD4]`.
///
/// # Safety
/// `this` must be live with `+0x544` and `+0x584` bound.
///
/// # Confidence
/// high - every call, the state pointer and the guard are literal.
pub unsafe fn da_en_testman_execute_state_ready_st(this: usize) {
    let holder = this + 0x544;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        holder as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31F34)));
    }
    if call1(FN_80169020, (this + 0x584) as u32) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN115_STATE_80B78A48) as u32,
        );
    }
}

/// Binds the `demo_battleA_wait` clip on the same two holders.
///
/// The layout is [`da_en_testman_initialize_state_ready_st`] with two differences taken from the export:
/// `0x801651F0` gets flag `0` and the `0x80168FE0` blend call is absent.
///
/// # Original
/// - Ghidra: `FUN_80b0ea10` at `0x80B0EA10` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ea10_FUN_80b0ea10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Attaches and starts the wait clip and writes `+0xE8`, `+0xEC`, `+0xF0`.
///
/// # Safety
/// `this` must be live with `+0x540` and `+0x584` bound.
///
/// # Confidence
/// high - the name, the three engine calls and the three stores are literal.
pub unsafe fn da_en_testman_initialize_state_ready(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN115_STR_80B68430) as u32,
    )]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F30)) as f64,
        (this + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(EN115_DAT_80B31F34));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Per-frame step of the waiting `larry` actor.
///
/// Same body as [`da_en_testman_execute_state_ready_st`] without the clip-end state switch.
///
/// # Original
/// - Ghidra: `FUN_80b0eab0` at `0x80B0EAB0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0eab0_FUN_80b0eab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Advances the holder and may write `+0xEC`.
///
/// # Safety
/// `this` must be live with `+0x544` bound.
///
/// # Confidence
/// high - every call and the guard are literal.
pub unsafe fn da_en_testman_execute_state_ready(this: usize) {
    let holder = this + 0x544;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        holder as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31F34)));
    }
}


/// Allocates and constructs the `0x5C0`-byte `larry` demo actor.
///
/// The class vtable is `0x80B68448`. The body builds the standard holder
/// chain of this bucket: the model-holder base at `+0x524`, a cleared model
/// handle at `+0x540`, the model holder at `+0x544` and the animation holder
/// at `+0x584`, whose vtable is replaced by `0x80B330E0`.
///
/// # Original
/// - Ghidra: `FUN_80b0e490` at `0x80B0E490` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e490_FUN_80b0e490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x5C0` bytes and writes `+0x60`, `+0x540` and `+0x584`.
///
/// # Safety
/// The allocator and the three holder constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable and every call are literal.
pub unsafe fn da_en_testman_c_class_init() -> usize {
    let object = call1(FN_801628C0, 0x5C0) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN115_VT_80B68448));
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(FN_80169CD0, (object + 0x544) as u32);
        call1(FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(EN115_VT_80B330E0));
    }
    object
}

/// Binds `g3d/larry.brres`, resolves the `larry` node and starts its clip.
///
/// The loader `0x800DF180` opens the archive at `0x8042A038 + 4`; the model
/// handle goes to `+0x540`, the node handle to `+0x544` and the clip pair to
/// the animator at `+0x584`.
///
/// # Original
/// - Ghidra: `FUN_80b0e5e0` at `0x80B0E5E0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e5e0_FUN_80b0e5e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `larry` actor.
///
/// # Side effects
/// Loads the archive and writes `+0x540`, `+0x544` and `+0x584`.
///
/// # Safety
/// `this` must be the freshly constructed object.
///
/// # Confidence
/// high - both names, the loader, the node lookup and the clip pair are
/// literal.
pub unsafe fn fn_80b0e5e0(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN115_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(EN115_DAT_8042A038) + 4,
        crate::platform::rel(EN115_STR_80B68410) as u32,
        crate::platform::rel(EN115_STR_80B68400) as u32,
    );
    platform::write_u32(this + 0x540, model);
    let node = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(EN115_STR_80B68410) as u32);
    let mut nodes = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        nodes.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(EN115_FN_80064C00, (this + 0x544) as u32);

    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN115_STR_80B68418) as u32);
    // observed: &local_28 is the {clip, node} pair and &local_24 its second
    // word, so the two pointers overlap by one word.
    let mut pair = crate::platform::GuestLocal::new( [clip, node]);
    call5(
        FN_801650D0,
        (this + 0x584) as u32,
        pair.as_mut_ptr().add(1) as u32,
        pair.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
    );
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Rebuilds the actor matrix from its position and facing words.
///
/// `0x80064AF0` normalises the position/facing triple in place, `0x801C0BD0`
/// builds a translation matrix, and the yaw, pitch and roll words at `+0x100`,
/// `+0x102` and `+0x104` are applied one at a time around the two rotation
/// constants at `0x80B31F34..0x80B31F3C`. The result is copied into the model
/// holder at `+0x544` and the reference matrix at `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_80b0e780` at `0x80B0E780` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e780_FUN_80b0e780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the two holder transforms and the model
/// transform.
///
/// # Safety
/// `this` must be live with `+0x544` bound.
///
/// # Confidence
/// high - every call, offset and constant is literal.
pub unsafe fn fn_80b0e780(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(this + 0xAC),
        read_f32(this + 0xB0),
        read_f32(this + 0xB4),
    ]);
    let mut facing = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        facing.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [facing[1]]);
    call2(FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);
    let mut first_rotation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        FN_801C0BD0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        read_f32(crate::platform::rel(EN115_DAT_80B31F38)) as f64,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        first_rotation.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (this + 0x7C) as u32,
        first_rotation.as_mut_ptr() as u32,
        (this + 0x7C) as u32,
    );
    let mut pitch = crate::platform::GuestLocal::new( [facing[0]]);
    call2(FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);
    let mut second_rotation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        FN_801C0BD0,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        read_f32(crate::platform::rel(EN115_DAT_80B31F3C)) as f64,
        read_f32(crate::platform::rel(EN115_DAT_80B31F34)) as f64,
        second_rotation.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (this + 0x7C) as u32,
        second_rotation.as_mut_ptr() as u32,
        (this + 0x7C) as u32,
    );
    let mut roll = crate::platform::GuestLocal::new( [facing[2]]);
    call2(FN_8016EEF0, (this + 0x7C) as u32, roll.as_mut_ptr() as u32);
    call2(FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(FN_8016A1A0, (this + 0x544) as u32, 0);
}

/// Clears a chain node and optionally frees its storage (second copy).
///
/// Identical to [`s_f_state_id_da_en_teresa_destruct`]; the export duplicates the helper once per
/// class descriptor.
///
/// # Original
/// - Ghidra: `FUN_80b0ed70` at `0x80B0ED70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ed70_FUN_80b0ed70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the chain node.
/// - `count`: positive to also free the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - identical to the literal body of [`s_f_state_id_da_en_teresa_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_testman_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// First 48-byte state-destructor forwarder of the `0x718`-byte sibling.
///
/// # Original
/// - Ghidra: `FUN_80b0ee90` at `0x80B0EE90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ee90_FUN_80b0ee90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_testman_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second 48-byte state-destructor forwarder of the `0x718`-byte sibling.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_testman_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b0eec0` at `0x80B0EEC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0eec0_FUN_80b0eec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_testman_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_testman_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
