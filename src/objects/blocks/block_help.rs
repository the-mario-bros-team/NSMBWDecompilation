//! `daEnBlockHelp_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80b209e0HolderVtable};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActorMultiState, DBaseActor};
use crate::game::layouts::{DaEnBlockHelp, DaEnBlockMain};


/// Registers the single `daEnBlockHelp_c` state `Wait`, with vtable
/// `0x80B6C304` and callback `0x80B214E0`.
///
/// # Original
/// - Ghidra: `FUN_80b213d0` at `0x80B213D0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b213d0_FUN_80b213d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and link node.
///
/// # Safety
/// Writable BSS/data and readable parameter block/name string.
///
/// # Confidence
/// high - one `daEnBlockHelp_c::StateID_Wait` string.
pub unsafe fn register_block_help_states() {
    register_state(
        crate::platform::rel(0x80B7_9528),
        crate::platform::rel(0x80B7_9538),
        crate::platform::rel(0x80B6_C2E4), // StateID_Wait
        crate::platform::rel(0x80B6_C304),
        crate::platform::rel(0x80B6_C2C0),
        crate::platform::rel(0x80B2_14E0),
        None,
    );
}

/// Allocates and constructs the `0x790`-byte `block_help` actor.
///
/// `0x801628C0(0x790)`, the base constructor `0x80094E80`, the interim vtable
/// `0x80301EA8` at `+0x60`, the `+0x534` helper reset, then the class vtable
/// `0x80B6BFC0`. The body then builds the `+0x698` model block, the `+0x6B8`
/// holder, the `+0x6F8` sub-object (vtable swapped to `0x80329518`), the
/// `+0x758` sub-object and the `+0x774` sub-object, and finally writes `+0x784` from
/// a constant and clears `+0x788` and `+0x78C`.
///
/// # Original
/// - Ghidra: `FUN_80b209e0` at `0x80B209E0` (212 bytes)
/// - Symbol: `daEnBlockHelp_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b209e0_FUN_80b209e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x790` bytes and initialises five embedded sub-objects.
///
/// # Safety
/// The allocator, the base constructor and all five sub-object constructors
/// must be callable.
///
/// # Confidence
/// high - the size, both vtables and every store are literal.
pub unsafe fn class_init_80b209e0() -> usize {
    let actor = call1(W94_FN_801628C0, 0x790) as usize;
    if actor != 0 {
        call1(W94_FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, W94_VT_80301EA8 as u32);
        call1(W94_FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(W94_VT_80B6BFC0) as u32);
        call1(W94_FN_80069020, (actor + 0x698) as u32);
        DaEnBlockHelp::at(actor).set_model_handle(0);
        call1(W94_FN_80169CD0, (actor + DaEnBlockHelp::OFFSET_MODEL_NODE) as u32);
        DaEnBlockHelp::at(actor).set_unk_6f8(W94_VT_803295D8 as u32);
        DaEnBlockHelp::at(actor).set_unk_6fc(0);
        DaEnBlockHelp::at(actor).set_unk_700(0);
        call1(W94_FN_8016A5E0, (actor + 0x704) as u32);
        DaEnBlockHelp::at(actor).set_unk_6f8(W94_VT_80329518 as u32);
        DaEnBlockHelp::at(actor).set_unk_720(0);
        call1(W94_FN_8016A740, (actor + 0x758) as u32);
        DaEnBlockHelp::at(actor).set_pose_sub(W94_VT_80317860 as u32);
        DaEnBlockHelp::at(actor).set_unk_784(platform::read_u32(crate::platform::rel(W94_F32_80B32780)));
        DaEnBlockHelp::at(actor).set_unk_788(0);
        DaEnBlockHelp::at(actor).set_unk_78c(0);
    }
    actor
}

/// Runs the stance step when the shared player object exists.
///
/// `0x80064540()` answers with the live player object; a zero answer leaves the
/// body untouched and reports `false`. Otherwise [`rebuild_help_matrix_80b20e90`] rebuilds the
/// actor stance and the function reports `true`.
///
/// # Original
/// - Ghidra: `FUN_80b20de0` at `0x80B20DE0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20de0_FUN_80b20de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x790`-byte `block_help` actor.
///
/// # Returns
/// `true` when the player object lookup succeeded.
///
/// # Side effects
/// Calls the whole stance update on success.
///
/// # Safety
/// `actor` must be live; `0x80064540` must be callable.
///
/// # Confidence
/// medium - both calls are literal; the role of `0x80064540` is `// inferred:`
/// from the shared "player exists" pattern.
pub unsafe fn update_help_matrix_80b20de0(actor: usize) -> bool {
    // observed 0x80B20DF0 `mr r31,r3` + 0x80B20DF4 `bl 0x80064540`: r3 = actor.
    let player = call1(W94_FN_80064540, actor as u32);
    if player != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80B2_0E90u32), || rebuild_help_matrix_80b20e90(actor));
    }
    player != 0
}

/// Resets the `+0x534` helper object and always reports success.
///
/// # Original
/// - Ghidra: `FUN_80b20e60` at `0x80B20E60` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20e60_FUN_80b20e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x790`-byte `block_help` actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// One reset call on the `+0x534` object.
///
/// # Safety
/// `actor + 0x534` must hold a live helper object.
///
/// # Confidence
/// medium - the call and the constant return are literal; the helper's role is
/// `// inferred:` from the matching constructor call.
pub unsafe fn forward_to_d_bg_ctr_release_80b20e60(actor: usize) -> u32 {
    call1(W94_FN_8007F950, (actor + 0x534) as u32);
    1
}

/// Rebuilds the `+0x7C` matrix and the `+0x6B8` holder from the actor pose.
///
/// The position at `+0xAC`..`+0xB4` is pre-transformed with the `+0x100`,
/// `+0x102` and `+0x104` angle triple, converted to three `double`s for
/// `0x801C0BD0`, then written into the matrix with the three axis setters. The
/// matrix is attached to the `+0x6B8` holder with the `+0xDC` animation and a
/// cleared weight, and the `+0x774` sub-object receives its `+0x10` slot.
///
/// # Original
/// - Ghidra: `FUN_80b20e90` at `0x80B20E90` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20e90_FUN_80b20e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x790`-byte `block_help` actor.
///
/// # Side effects
/// Rewrites `+0x7C`, attaches it to `+0x6B8` and calls one sub-object method.
///
/// # Safety
/// The position, angle triple and holder must be readable and constructed.
///
/// # Confidence
/// medium - every call and the position/angle formulas are literal; the two
/// axis setters and the `+0x10` slot are addressed but not named.
pub unsafe fn rebuild_help_matrix_80b20e90(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = DBaseActor::at(actor).pos().x().to_bits();
    position[1] = DBaseActor::at(actor).pos().y().to_bits();
    position[2] = DBaseActor::at(actor).pos().z().to_bits();
    let angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);
    call3(
        W94_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        W94_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        W94_FN_8016EDD0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle_y.as_mut_ptr() as u32,
    );
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        W94_FN_8016ECB0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle_x.as_mut_ptr() as u32,
    );
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        W94_FN_8016EEF0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle_z.as_mut_ptr() as u32,
    );

    call2(W94_FN_8016A170, (actor + DaEnBlockHelp::OFFSET_MODEL_NODE) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    call2(W94_FN_8016A150, (actor + DaEnBlockHelp::OFFSET_MODEL_NODE) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    call2(W94_FN_8016A1A0, (actor + DaEnBlockHelp::OFFSET_MODEL_NODE) as u32, 0);

    let vtable = DaEnBlockHelp::at(actor).pose_sub() as usize;
    call1(
        platform::read_u32(vtable + 0x10) as usize,
        (actor + DaEnBlockHelp::OFFSET_POSE_SUB) as u32,
    );
}

/// Binds `g3d/block_help.brres` and the `block_help` clip to the actor.
///
/// The model block at `+0x698` is configured first, the archive is loaded into
/// `+0x6B4`, the model goes to the `+0x6B8` holder and the clip pair to the
/// `+0x6F8` damage holder. The holder's `+0x18` slot then attaches the two
/// holders; the animation is started with speed `0`, then `1.0` is written as
/// the blend and the model block is released with `0x800690E0`.
///
/// # Original
/// - Ghidra: `FUN_80b20f80` at `0x80B20F80` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20f80_FUN_80b20f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x790`-byte `block_help` actor.
///
/// # Side effects
/// Loads a BRRES archive, creates both holders and starts an animation.
///
/// # Safety
/// The archive manager, the model block and both holders must be valid.
///
/// # Confidence
/// medium - the resource names and every call are literal; the pair/single
/// records are modelled as one-word arrays because the export does not print
/// their extent.
pub unsafe fn bind_help_model_80b20f80(actor: usize) {
    call5(
        W94_FN_800690C0,
        (actor + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W94_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        W94_FN_800DF180,
        platform::read_u32(W94_DAT_8042A038) + 4,
        crate::platform::rel(W94_STR_BLOCK_HELP),
        crate::platform::rel(W94_STR_G3D_BLOCK_HELP_BRRES),
    );
    DaEnBlockHelp::at(actor).set_model_handle(model);

    let clip = call2(W94_FN_80239E30, (actor + DaEnBlockHelp::OFFSET_MODEL_HANDLE) as u32, crate::platform::rel(W94_STR_BLOCK_HELP));
    let mut body_ref = crate::platform::GuestLocal::new( [clip]);
    call6(
        W94_FN_80169D90,
        (actor + DaEnBlockHelp::OFFSET_MODEL_NODE) as u32,
        body_ref.as_mut_ptr() as u32,
        (actor + 0x698) as u32,
        0x128,
        1,
        0,
    );
    call1(W94_FN_80064BF0, (actor + DaEnBlockHelp::OFFSET_MODEL_NODE) as u32);

    let damage = call2(W94_FN_8023A190, (actor + DaEnBlockHelp::OFFSET_MODEL_HANDLE) as u32, crate::platform::rel(W94_STR_BLOCK_HELP));
    let mut damage_ref = crate::platform::GuestLocal::new( [damage]);
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call6(
        W94_FN_80165C30,
        (actor + 0x6F8) as u32,
        clip_ref.as_mut_ptr() as u32,
        damage_ref.as_mut_ptr() as u32,
        (actor + 0x698) as u32,
        0,
        1,
    );

    let holder_vtable = DaEnBlockHelp::at(actor).model_node() as usize;
    call2(
        ActUnk80b209e0HolderVtable::at(holder_vtable).unk_18() as usize,
        (actor + DaEnBlockHelp::OFFSET_MODEL_NODE) as u32,
        (actor + 0x6F8) as u32,
    );
    call3(W94_FN_80166340, (actor + 0x6F8) as u32, 0, 0);
    call3_f64(W94_FN_80166310, 1.0, (actor + 0x6F8) as u32, 0);
    call1(W94_FN_800690E0, (actor + 0x698) as u32);
}

/// Chooses the `block_help` state from the player's carried-object state.
///
/// The actor's `+0x394` embedded object is tested against the `0x80B79538`
/// descriptor through its `+0x28 -> +0x14` virtual chain. On a miss, or when
/// the one-shot `+0x750` word is already set, nothing happens. Otherwise
/// `0x800212C0(actor)` selects the branch: mode `1` clears `+0x754`, sets it
/// again when the `+0x694` port carries object `0x26` or `0x27`, and enters
/// `0x80352A34`; every other non-zero mode enters `0x80352A74`. Both branches
/// write the `+0x68A`/`+0x689` byte pair.
///
/// # Original
/// - Ghidra: `FUN_80b210d0` at `0x80B210D0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b210d0_FUN_80b210d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x790`-byte `block_help` actor.
///
/// # Side effects
/// Writes `+0x754`, `+0x68A`, `+0x689` and switches the class state.
///
/// # Safety
/// `actor` and the embedded `+0x394` object must be live.
///
/// # Confidence
/// medium - both modes and every store are literal; `0x800212C0`'s return
/// meaning and `0x8005FB90`'s object role are `// inferred:` from the branch.
pub unsafe fn select_help_state_80b210d0(actor: usize) {
    let embedded = actor + DActorMultiState::OFFSET_STATE_MGR;
    let getter = platform::read_u32(platform::read_u32(embedded) as usize + 0x28) as usize;
    let object = call1(getter, embedded as u32) as usize;
    let test = platform::read_u32(platform::read_u32(object) as usize + 0x14) as usize;
    if call2(test, object as u32, crate::platform::rel(W94_STATE_80B79538) as u32) == 0 {
        return;
    }
    if DaEnBlockHelp::at(actor).one_shot_latch() != 0 {
        return;
    }

    let mode = call1(W94_FN_800212C0, actor as u32) as u8;
    if mode == 0 {
        return;
    }
    DaEnBlockHelp::at(actor).set_carried_match(0);
    if mode == 1 {
        let port = DaEnBlockMain::at(actor).hit_player() as i8 as i32 as u32;
        let carried = call1(W94_FN_8005FB90, port) as usize;
        if carried != 0
            && (call2(W94_FN_80056CF0, carried as u32, 0x27) != 0
                || call2(W94_FN_80056CF0, carried as u32, 0x26) != 0)
        {
            DaEnBlockHelp::at(actor).set_carried_match(1);
        }
        switch_state(actor, W94_DESC_80352A34);
        DaEnBlockMain::at(actor).set_foot_flags(2);
        DaEnBlockMain::at(actor).set_unk_689(0);
    } else {
        switch_state(actor, W94_DESC_80352A74);
        DaEnBlockMain::at(actor).set_foot_flags(1);
        DaEnBlockMain::at(actor).set_unk_689(1);
    }
}

/// Deleting destructor of the `block_help` actor.
///
/// # Original
/// - Ghidra: `FUN_80b214e0` at `0x80B214E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b214e0_FUN_80b214e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the object being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - the guard, the teardown call and the mode test are literal.
pub unsafe fn delete_help_state_80b214e0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(W94_FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(W94_FN_802B9280, state as u32);
        }
    }
    state
}

/// First argument-swapping forwarder of the `0x80B21600` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80b21600` at `0x80B21600` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21600_FUN_80b21600.c`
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
pub unsafe fn call_interface_slot_18_80b21600(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, like [`call_interface_slot_18_80b21600`] with a different adjustor.
///
/// # Original
/// - Ghidra: `FUN_80b21630` at `0x80B21630` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21630_FUN_80b21630.c`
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
/// low - same literal reshuffle as [`call_interface_slot_18_80b21600`]; only the adjustor differs (`0x24`).
pub unsafe fn call_interface_slot_24_80b21630(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
