//! `daRemoSlideDoor_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DaRemoSlideDoor};
use crate::game::bases::*;


/// Enters descriptor `0x80830898` when the camera player holds "down".
///
/// # Original
/// - Ghidra: `FUN_8072a270` at `0x8072A270` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a270_FUN_8072a270.c`
///
/// # Arguments
/// * `actor` - live `0x438`-byte actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same camera gate as [`da_remo_door_execute_state_open_ready`] but the threshold is the opposite side:
/// a halfword above `0x1FFF` enters descriptor `0x80830898`.
///
/// # Safety
/// The pad table `0x80429F50` and `+0x394` must be live.
///
/// # Confidence
/// medium - the guard and the dispatch are literal; the callee role is inferred.
pub unsafe fn da_remo_slide_door_execute_state_open_ready(actor: usize) {
    let index = platform::read_u32(0x8042_9CA4) as usize;
    if index < 4 {
        let pad = crate::game::layouts::RecDaRemoSlideDoorExecuteStateOpenReadyBlock::at(platform::read_u32(0x8042_9F50) as usize).unk_4(index);
        // unknown: same `0x800B5C50` halfword result as da_remo_door_execute_state_open_ready.
        let value = (abi_call1!(0x800B_5C50, pad) >> 16) as u16 as i16;
        if value > 0x1FFF {
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0898));
        }
    }
}

/// Enters descriptor `0x808308D8` when the fall animation reached its last frame.
///
/// # Original
/// - Ghidra: `FUN_8072a310` at `0x8072A310` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a310_FUN_8072a310.c`
///
/// # Arguments
/// * `actor` - live `0x438`-byte actor; animation target `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x434` with `0x8015F140` and, when the returned frame equals
/// `0x807CD3C4`, the camera player index is below 4 and that player's pad
/// halfword is below `0x1001`, enters descriptor `0x808308D8`.
///
/// # Safety
/// The pad table `0x80429F50` and `+0x394` must be live.
///
/// # Confidence
/// medium - the calls, the comparison and the guards are literal; the single
/// precision return is printed as `double` by Ghidra and modelled via
/// [`call_f32x4_u32`].
pub unsafe fn da_remo_slide_door_execute_state_open(actor: usize) {
    let returned = call_f32x4_u32(
        0x8015_F140,
        DaRemoSlideDoor::at(actor).unk_434(),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        platform::read_f32(crate::platform::rel(0x807C_D3CC)),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        (actor + DBaseActor::OFFSET_POS) as u32,
    );

    if returned == platform::read_f32(crate::platform::rel(0x807C_D3C4)) {
        let index = platform::read_u32(0x8042_9CA4) as usize;
        if index < 4 {
            let pad = crate::game::layouts::RecDaRemoSlideDoorExecuteStateOpenBlock::at(platform::read_u32(0x8042_9F50) as usize).unk_4(index);
            let value = (abi_call1!(0x800B_5C50, pad) >> 16) as u16 as i16;
            if value < 0x1001 {
                vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_08D8));
            }
        }
    }
}

/// Enters descriptor `0x80830858` when the landing animation finished.
///
/// # Original
/// - Ghidra: `FUN_8072a3e0` at `0x8072A3E0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a3e0_FUN_8072a3e0.c`
///
/// # Arguments
/// * `actor` - live `0x438`-byte actor; animation target `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x430` with `0x8015F140` and, when the returned frame equals
/// `0x807CD3C4`, enters descriptor `0x80830858`.
///
/// # Safety
/// `+0x394` must be a live interface object.
///
/// # Confidence
/// high - the call, the equality test and the dispatch are literal.
pub unsafe fn da_remo_slide_door_execute_state_close(actor: usize) {
    let returned = call_f32x4_u32(
        0x8015_F140,
        DaRemoSlideDoor::at(actor).unk_430(),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        platform::read_f32(crate::platform::rel(0x807C_D3CC)),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        (actor + DBaseActor::OFFSET_POS) as u32,
    );

    if returned == platform::read_f32(crate::platform::rel(0x807C_D3C4)) {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0858));
    }
}


/// Constructs the unnamed `0x438`-byte door actor whose loader opens
/// `g3d/obj_door.brres`.
///
/// # Original
/// `FUN_80729FB0`, `0x80729FB0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/80729fb0_FUN_80729fb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x438` bytes, runs the shared base constructor, installs vtable
/// `0x8080B848`, and builds the accessor `+0x3D0`, the zeroed resource word
/// `+0x3EC` and the model holder `+0x3F0`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every store is explicit; `// inferred:` the `obj_door` pairing is
/// taken from the matching loader [`remo_slide_door_load_model`].
pub unsafe fn da_remo_slide_door_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x438) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8080_B848));
        abi_call1!(0x8006_9020, actor + DaRemoSlideDoor::OFFSET_UNK_3D0);
        DaRemoSlideDoor::at(actor as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaRemoSlideDoor::OFFSET_UNK_3F0);
    }
    actor
}

/// Loads `g3d/obj_door.brres` and binds its `obj_doorA` pane.
///
/// # Original
/// `FUN_8072A020`, `0x8072A020`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072a020_FUN_8072a020.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - door object from [`da_remo_slide_door_c_class_init`]; accessor `+0x3D0`,
///   resource `+0x3EC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/obj_door.brres`, binds `obj_doorA` with priority `0x20`, and
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES and pane names are explicit.
pub unsafe fn remo_slide_door_load_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaRemoSlideDoor::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_B830u32),
        crate::platform::rel(0x8080_B81Cu32)
    );
    DaRemoSlideDoor::at(actor).set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaRemoSlideDoor::OFFSET_UNK_3EC, crate::platform::rel(0x8080_B83Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRemoSlideDoor::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaRemoSlideDoor::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRemoSlideDoor::OFFSET_UNK_3F0);
    abi_call1!(0x8006_90E0, actor + DaRemoSlideDoor::OFFSET_UNK_3D0);
}

/// Returns `1` and re-enters the base state when the actor left the play field.
///
/// # Original
/// - Ghidra: `FUN_8072a180` at `0x8072A180` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a180_FUN_8072a180.c`
///
/// # Arguments
/// * `actor` - live `0x438`-byte actor; interface object at `+0x394`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x80064F50(actor, 0)`; when it reports "gone", dispatches virtual slot
/// `+0x10` on `+0x394`.
///
/// # Safety
/// `+0x394` must be a live interface object.
///
/// # Confidence
/// medium - the guard, the virtual slot and the constant return are literal;
/// `0x80064F50` is only known to be a liveness/collision query.
pub unsafe fn remo_slide_door_leave_play_field(actor: usize) -> u32 {
    // unknown: 0x80064F50(actor, 0) is a shared liveness/despawn query.
    let alive = abi_call2!(0x8006_4F50, actor, 0);
    if alive == 0 {
        vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    }
    1
}

/// Releases the `0x5A8`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_8072a760` at `0x8072A760` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a760_FUN_8072a760.c`
///
/// # Arguments
/// * `object` - actor to release, or zero.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Runs `0x8015F800` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be zero or a live actor.
///
/// # Confidence
/// high - the same registered-destructor shape as [`remo_lift_soroban_destruct`]; this one
/// closes the actor built by [`class_init_8072a8e0`].
pub unsafe fn remo_slide_door_release_actor(object: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8072a880` at `0x8072A880` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a880_FUN_8072a880.c`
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
/// - Ghidra: `FUN_8072a880` at `0x8072A880` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a880_FUN_8072a880.c`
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
pub unsafe fn call_interface_slot_18_8072a880(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8072a8b0` at `0x8072A8B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a8b0_FUN_8072a8b0.c`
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
/// - Ghidra: `FUN_8072a8b0` at `0x8072A8B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a8b0_FUN_8072a8b0.c`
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
pub unsafe fn call_interface_slot_24_8072a8b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
