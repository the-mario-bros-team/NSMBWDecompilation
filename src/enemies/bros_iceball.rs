//! `daBrosIceball_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaBrosIceball};

/// Drives the actor's per-frame effect emission.
///
/// # Original
/// - Ghidra: `FUN_80667f60` at `0x80667F60` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667f60_FUN_80667f60.c`
///
/// # Arguments
/// * `actor` - live actor; height `+0xB0`, limit `+0x3D4`, timer `+0xEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the two frame helpers `0x8006CE70`/`0x8006CD40`; when the timer is
/// below `0x807C8D14`, the actor is below `+0x3D4` and [`bros_iceball_check_bg_or_water_contact_80667d00`] reports
/// contact, it emits the point through [`bros_iceball_emit_point_effect_80667de0`], plays sound cue `0x271`
/// and releases the actor through `0x80162510`.
///
/// # Safety
/// The actor, its sound manager `0x80429D5C` and the effect helpers must be
/// live.
///
/// # Confidence
/// medium - the guard, calls and constants are literal; the meaning of cue
/// `0x271` and of the `+0xEC` timer is `// inferred:`.
pub unsafe fn da_bros_iceball_execute_state_move(actor: usize) {
    let body = DBaseActor::at(actor);
    let bros_iceball = DaBrosIceball::at(actor);
    platform::call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    abi_call1!(0x8006_CE70, actor);
    abi_call1!(0x8006_CD40, actor);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_8D14))
        && crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < bros_iceball.unk_3d4()
    {
        let kind = platform::in_frame(crate::platform::rel(0x8066_7D00u32), || bros_iceball_check_bg_or_water_contact_80667d00(actor));
        if kind != 0 {
            // observed: the C calls the 0x80667DD0 thunk with the contact
            // result as a second argument.
            abi_call2!(crate::platform::rel(0x8066_7DD0), actor, kind);

            let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
            // 0x80667FD4: the sound object is loaded before the conversion.
            let sound = platform::read_u32(0x8042_9D5C);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, body.pos().addr as usize);
            abi_call4!(
                0x8019_7F00,
                sound,
                0x271,
                sample.as_mut_ptr() as u32,
                0
            );
            abi_call1!(0x8016_2510, actor);
        }
    }
}


/// Destroys an actor through the generic `0x8015F800` state destructor.
///
/// # Original
/// - Ghidra: `FUN_80668300` at `0x80668300` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668300_FUN_80668300.c`
///
/// # Arguments
/// * `object` - object to tear down, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `object` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and optionally `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live object of the base class.
///
/// # Confidence
/// high - the null/free guards and both calls are explicit.
pub unsafe fn release_object_and_free_80668300(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80668420` at `0x80668420` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668420_FUN_80668420.c`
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
/// - Ghidra: `FUN_80668420` at `0x80668420` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668420_FUN_80668420.c`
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
pub unsafe fn s_f_state_id_da_bros_iceball_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80668450` at `0x80668450` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668450_FUN_80668450.c`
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
/// - Ghidra: `FUN_80668450` at `0x80668450` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668450_FUN_80668450.c`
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
pub unsafe fn s_f_state_id_da_bros_iceball_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Probes the ground under the actor and reports the contact state.
///
/// # Original
/// - Ghidra: `FUN_80667d00` at `0x80667D00` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667d00_FUN_80667d00.c`
///
/// # Arguments
/// * `actor` - live actor; collision block `+0x1EC`, probe object `+0x2DC`,
///   flags `+0x274` and ground mask `+0x38F`.
///
/// # Returns
/// `1` when any flag in `0x3C1FE03F` is set, `2` when the surface test succeeds
/// and the actor is at or above it, `0` otherwise.
///
/// # Side effects
/// Sets bit `0x8000` of `+0x274` when `0x800D9940` reports a hit, then resets
/// the two probe helpers.
///
/// # Safety
/// The collision block and the ground query `0x80075270` must be initialised.
///
/// # Confidence
/// medium - the flags, the three returns and the calls are literal; the
/// meanings of the `0x3C1FE03F` mask and of the `+0x38F` byte are `// inferred:`
/// from this use.
pub unsafe fn bros_iceball_check_bg_or_water_contact_80667d00(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let probe = abi_call1!(0x8006_DB30, act.bc().addr as usize);
    let hit = abi_call4!(0x800D_9940, act.rc().addr as usize, probe, 0, 0);
    if hit != 0 {
        let flags = act.bc().unk_88();
        act.bc().set_unk_88(flags | 0x8000);
    }
    abi_call2!(0x8006_FA40, act.bc().addr as usize, 0);
    abi_call2!(0x8006_EF40, act.bc().addr as usize, 0);

    let flags = act.bc().unk_88();
    if (flags & 0x3C1F_E03F) != 0 {
        return 1;
    }

    let mut ground = crate::platform::GuestLocal::new( [0.0f32; 5]);
    let found = call_f32x2_u32x2(
        D_BC_CHECK_WATER,
        body.pos().x(),
        body.pos().y(),
        act.layer() as u32,
        ground.as_mut_ptr() as u32,
    );
    if found & 0xFF != 0 && body.pos().y() <= ground[0] {
        return 2;
    }
    0
}

/// Emits a point effect at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80667de0` at `0x80667DE0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667de0_FUN_80667de0.c`
///
/// # Arguments
/// * `actor` - live actor; position at `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a three-float point whose `z` is the constant `0x807C8D1C` and passes
/// it to `0x800943B0`.
///
/// # Safety
/// `0x800943B0` must accept the point vector.
///
/// # Confidence
/// medium - the vector construction and the call are literal; the role of
/// `0x800943B0` is `// unknown:`.
pub unsafe fn bros_iceball_emit_point_effect_80667de0(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut point = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_8D1C)),
    ]);
    abi_call1!(0x8009_43B0, point.as_mut_ptr() as u32);
}

/// Resets the actor's material interface.
///
/// # Original
/// - Ghidra: `FUN_80667e20` at `0x80667E20` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667e20_FUN_80667e20.c`
///
/// # Arguments
/// * `actor` - live actor; vtable at `+0x60`, interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the actor virtual at `+0x98` and the interface virtual at `+0x18` with
/// the argument `0x80829208`.
///
/// # Safety
/// Both vtables must be valid.
///
/// # Confidence
/// medium - the two dispatches are literal; the slot roles are `// inferred:`
/// from the surrounding material code.
pub unsafe fn call_actor_vslot98_then_state_mgr_slot18_80667e20(actor: usize) {
    actor_method0(actor, 0x98);
    vmethod1(actor + crate::enemies::common_ag::STATE_MGR, 0x18, crate::platform::rel(0x8082_9208));
}

/// Tail-calls `0x80094560` with `this + 0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80667cf0` at `0x80667CF0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667cf0_FUN_80667cf0.c`
///
/// # Arguments
/// * `this` - actor whose position starts at `+0xAC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `addi r3,r3,0xAC` and the tail `b` are literal.
pub unsafe fn forward_to_effect_manager_set_ice_ball_effect_80667cf0(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    abi_call1!(0x8009_4560, body.pos().addr as usize)
}

/// Tail-branches to [`bros_iceball_emit_point_effect_80667de0`].
///
/// # Original
/// - Ghidra: `FUN_80667dd0` at `0x80667DD0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667dd0_thunk_FUN_80667de0.c`
///
/// # Arguments
/// * `actor` - forwarded unchanged in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the body is the single tail branch `b 0x80667DE0`.
pub unsafe fn forward_80667dd0(actor: usize) {
    bros_iceball_emit_point_effect_80667de0(actor)
}
