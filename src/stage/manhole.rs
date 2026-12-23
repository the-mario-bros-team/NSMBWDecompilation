//! `daManhole_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DaManhole};
use crate::game::bases::*;


/// Clamps the `+0xB4` value, advances the `+0x104` angle and runs the two base
/// functions.
///
/// # Original
/// - Ghidra: `FUN_806efa90` at `0x806efa90` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efa90_FUN_806efa90.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40` and `0x8006CDE0`, clamps `+0xB4` to `0x807CBFE8` and adds
/// `0x800` to the `+0x104` angle.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the clamp and angle step are literal; the export drops the `this`
/// argument of `0x8006CD40`, which is restored here.
pub unsafe fn da_manhole_execute_state_move(this: usize) {
    let base_actor = DBaseActor::at(this);
    // observed: Ghidra drops the `this` argument of 0x8006CD40.
    abi_call1!(0x8006_CD40, this);
    abi_call1!(0x8006_CDE0, this);
    let limit = platform::read_f32(crate::platform::rel(0x807C_BFE8));
    if limit <= base_actor.pos().z() {
        base_actor.pos().set_z(limit);
    }
    crate::game::layouts::RecDaManholeExecuteStateMoveThis::at(this as usize).set_angle( (base_actor.angle().z() as u16).wrapping_add(0x800));
}

/// Caches the current position in `+0x448` and resets the motion fields.
///
/// # Original
/// - Ghidra: `FUN_806ef9e0` at `0x806EF9E0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef9e0_FUN_806ef9e0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC..+0xB4`, aim point `+0x438..+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position into `+0x448..+0x450`, calls `0x801611C0` with the
/// horizontal deltas, and writes `+0x114`, `+0xF4`, `+0xF8`, `+0xFC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the three position word copies, the `fsubs` deltas, the two-float
/// `0x801611C0` call (`f1 = dy`, `f2 = dx`, as in `FUN_806b9800`) and the four
/// constants `0x807CBFE0 = -0.1875`, `0x807CBFDC = 0.0`, `0x807CBFE4 = -8.0`
/// are literal.
pub unsafe fn da_manhole_initialize_state_move(this: usize) {
    let manhole = DaManhole::at(this);
    let base_actor = DBaseActor::at(this);
    manhole.set_unk_448(crate::game::layouts::RecDaManholeInitializeStateMoveThis::at(this as usize).pos());
    manhole.set_unk_44c(crate::game::layouts::RecDaManholeInitializeStateMoveThis::at(this as usize).unk_b0());
    manhole.set_unk_450(crate::game::layouts::RecDaManholeInitializeStateMoveThis::at(this as usize).unk_b4());

    let dx = manhole.unk_438() - base_actor.pos().x();
    let dy = manhole.unk_43c() - base_actor.pos().y();
    // observed: the z delta is materialised on the stack but `0x801611C0`
    // only consumes the two horizontal components.
    let _dz = manhole.unk_440() - base_actor.pos().z();
    call_f32x2(0x8016_11C0, dy, dx);

    base_actor.set_gravity(-0.1875);
    base_actor.speed_target().set_x(0.0);
    base_actor.speed_target().set_y(-8.0);
    base_actor.speed_target().set_z(0.0);
}


/// Constructs the unnamed `0x458`-byte actor whose loader is
/// [`mega_hammer_load_brres_and_bind_model_806f46a0`] (`g3d/bros_mega.brres`).
///
/// # Original
/// `FUN_806EF6A0`, `0x806EF6A0`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ef6a0_FUN_806ef6a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Installs the base vtable `0x803017D0`, then the class vtable `0x807FEB08`,
/// the accessor `+0x3D0`, the model slot `+0x404` and clears `+0x3EC`,
/// `+0x3F4`, `+0x400`, `+0x410`, `+0x444`.
///
/// # Safety
/// The heap and shared base constructor must be ready.
///
/// # Confidence
/// high - the allocation and every store are explicit.
pub unsafe fn da_manhole_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x458) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, 0x8030_17D0);
        abi_call1!(0x8006_9020, actor + DaManhole::OFFSET_UNK_3D0);
        DaManhole::at(actor as usize).set_unk_3ec(0);
        DaManhole::at(actor as usize).set_unk_3f4(0);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x807F_EB08));
        DaManhole::at(actor as usize).set_unk_400(0);
        abi_call1!(0x8016_A2F0, actor + DaManhole::OFFSET_UNK_404);
        DaManhole::at(actor as usize).set_unk_410(0);
        DaManhole::at(actor as usize).set_unk_444(0);
    }
    actor
}

/// Sixth `0x806511D0`-shape state destructor.
///
/// # Original
/// - Ghidra: `FUN_806efd70` at `0x806EFD70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efd70_FUN_806efd70.c`
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - identical to [`destroy_state_object_806e0720`] except the branch words
/// (`0x4BA6FA69`, `0x4BBC94D9`).
pub unsafe fn manhole_destroy_state(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806efe90` at `0x806EFE90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efe90_FUN_806efe90.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806efe90` at `0x806EFE90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efe90_FUN_806efe90.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806efe90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806efec0` at `0x806EFEC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efec0_FUN_806efec0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806efec0` at `0x806EFEC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efec0_FUN_806efec0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_806efec0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
