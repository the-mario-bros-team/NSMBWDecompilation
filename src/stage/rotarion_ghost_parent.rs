//! `daRotarionGhostParent_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DaRotarionGhostParent};
use crate::game::bases::*;


/// Enters descriptor `0x80830D60` once, then applies the angle step.
///
/// # Original
/// - Ghidra: `FUN_80732c80` at `0x80732C80` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732c80_FUN_80732c80.c`
///
/// # Arguments
/// * `actor` - live actor; state object `+0x394`, latch `+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x440` is still zero, switches the state object to descriptor
/// `0x80830D60`; always runs [`rotarion_ghost_parent_step_angle`].
///
/// # Safety
/// `actor` must be live and `+0x394` a live state object.
///
/// # Confidence
/// high - the latch, the descriptor and the tail call are literal.
pub unsafe fn da_rotarion_ghost_parent_execute_state_rotetion_small_wait(actor: usize) {
    if DaRotarionGhostParent::at(actor).unk_440() == 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0D60));
    }
    rotarion_ghost_parent_step_angle(actor);
}

/// Advances the float accumulator up to its upper limit, then steps the angle.
///
/// # Original
/// - Ghidra: `FUN_80732d00` at `0x80732D00` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732d00_FUN_80732d00.c`
///
/// # Arguments
/// * `actor` - live actor; accumulator `+0x454`, upper limit `+0x450`, state
///   object `+0x394`, table index `+0x438`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `DAT_807cd7b8[index]` to `+0x454`; when the result reaches `+0x450` it
/// clamps to the limit and switches to descriptor `0x80830DA0`. Always runs
/// [`rotarion_ghost_parent_step_angle`].
///
/// # Safety
/// `actor` must be live and `+0x438` must index the float table in range.
///
/// # Confidence
/// high - the table, the clamp and the descriptor are literal.
pub unsafe fn da_rotarion_ghost_parent_execute_state_rotetion_big_zoom(actor: usize) {
    let rotarion_ghost_parent = DaRotarionGhostParent::at(actor);
    let step = crate::game::layouts::RecDaRotarionGhostParentExecuteStateRotetionBigZoomBlock::at(crate::platform::rel(0x807C_D7B8)).unk_0(rotarion_ghost_parent.unk_438() as usize);
    let value = rotarion_ghost_parent.unk_454() + step;
    rotarion_ghost_parent.set_unk_454(value);
    if rotarion_ghost_parent.unk_450() <= value {
        rotarion_ghost_parent.set_unk_454(rotarion_ghost_parent.unk_450());
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0DA0));
    }
    rotarion_ghost_parent_step_angle(actor);
}

/// Enters descriptor `0x80830DE0` once, then applies the angle step.
///
/// # Original
/// - Ghidra: `FUN_80732da0` at `0x80732DA0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732da0_FUN_80732da0.c`
///
/// # Arguments
/// * `actor` - live actor; state object `+0x394`, latch `+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x440` is still zero, switches to descriptor `0x80830DE0`; always runs
/// [`rotarion_ghost_parent_step_angle`].
///
/// # Safety
/// `actor` must be live and `+0x394` a live state object.
///
/// # Confidence
/// high - the latch, the descriptor and the tail call are literal.
pub unsafe fn da_rotarion_ghost_parent_execute_state_rotetion_big_wait(actor: usize) {
    if DaRotarionGhostParent::at(actor).unk_440() == 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0DE0));
    }
    rotarion_ghost_parent_step_angle(actor);
}

/// Retreats the float accumulator to its lower limit, then steps the angle.
///
/// # Original
/// - Ghidra: `FUN_80732e20` at `0x80732E20` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732e20_FUN_80732e20.c`
///
/// # Arguments
/// * `actor` - live actor; accumulator `+0x454`, lower limit `+0x44C`, state
///   object `+0x394`, table index `+0x438`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `DAT_807cd7b8[index]` from `+0x454`; when the result falls to
/// `+0x44C` it clamps and switches to descriptor `0x80830D20`. Always runs
/// [`rotarion_ghost_parent_step_angle`].
///
/// # Safety
/// `actor` must be live and `+0x438` must index the float table in range.
///
/// # Confidence
/// high - the table, the clamp and the descriptor are literal.
pub unsafe fn da_rotarion_ghost_parent_execute_state_rotetion_small_zoom(actor: usize) {
    let rotarion_ghost_parent = DaRotarionGhostParent::at(actor);
    let step = crate::game::layouts::RecDaRotarionGhostParentExecuteStateRotetionSmallZoomBlock::at(crate::platform::rel(0x807C_D7B8)).unk_0(rotarion_ghost_parent.unk_438() as usize);
    let value = rotarion_ghost_parent.unk_454() - step;
    rotarion_ghost_parent.set_unk_454(value);
    if value <= rotarion_ghost_parent.unk_44c() {
        rotarion_ghost_parent.set_unk_454(rotarion_ghost_parent.unk_44c());
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0D20));
    }
    rotarion_ghost_parent_step_angle(actor);
}


/// Constructs a `daRotDokanCannon_c` rotating cannon (`0x460` bytes).
///
/// Runs the base constructor `0x80066FC0` and installs the class vtable
/// `0x8080D340` at `+0x60`.
///
/// # Original
/// `FUN_807327D0`, `0x807327D0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/807327d0_FUN_807327d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls the base constructor.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daRotDokanCannon_c` state table.
pub unsafe fn da_rotarion_ghost_parent_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x460) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8080_D340));
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 71 - unnamed actor with a four-state helper set
// (0x80732B90..0x80733240)
//
// The actor keeps its state object at `+0x394`, four words of bookkeeping at
// `+0x430`, a halfword table index at `+0x434` and a float table index at
// `+0x438`. The state descriptors it dispatches to (`0x80830D20`,
// `0x80830D60`, `0x80830DA0`, `0x80830DE0`) are written at run time, so the
// class name stays `// unknown:`. The neighbouring constructor `0x807327D0`
// allocates `0x460` bytes for this layout (not translated in this pass).
// ---------------------------------------------------------------------------

/// Spawns one child actor of kind `0x171` and stores its handle in a slot.
///
/// # Original
/// - Ghidra: `FUN_80732b90` at `0x80732B90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732b90_FUN_80732b90.c`
///
/// # Arguments
/// * `actor` - live owner; slot array starts at `+0x3D0`, flag byte at `+0x38F`.
/// * `param` - third argument of `0x80064680`, forwarded unchanged.
/// * `slot` - word index into the `+0x3D0` array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064680(0x171, actor, slot, param, 0, +0x38F)`; when it returns a
/// record, copies the record's first word into `actor + 0x3D0 + slot * 4`.
///
/// # Safety
/// `actor` must be live and `slot` must address a writable slot.
///
/// # Confidence
/// high - the six arguments, the null test and the single store are literal; the
/// meaning of `0x171` and of the returned record is `// unknown:`.
pub unsafe fn rotarion_ghost_parent_spawn_child(actor: usize, param: u32, slot: i32) {
    // unknown: 0x80064680 is the actor factory; 0x171 is its actor kind and the
    // returned record carries the new actor handle in its first word.
    let record = abi_call6!(
        0x8006_4680,
        0x171,
        actor,
        slot,
        param,
        0,
        DActor::at(actor).layer() as u32,
    );
    if record != 0 {
        platform::write_u32(
            actor + slot as usize * 4 + DaRotarionGhostParent::OFFSET_UNK_3D0,
            platform::read_u32(record as usize),
        );
    }
}

/// Adds or subtracts one step of the halfword rate table from the angle.
///
/// # Original
/// - Ghidra: `FUN_80732c00` at `0x80732C00` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732c00_FUN_80732c00.c`
///
/// # Arguments
/// * `actor` - live actor; direction flag `+0x430`, table index `+0x434`,
///   angle `+0x448`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the wrapped halfword angle `+0x448`. The step is
/// `DAT_807cd7b0[index]` (a signed halfword table), added when `+0x430` is
/// non-zero and subtracted otherwise.
///
/// # Safety
/// `actor` must be live and `+0x434` must index the table in range.
///
/// # Confidence
/// high - the flag, the index, the table and the wrapping add/subtract are
/// literal.
pub unsafe fn rotarion_ghost_parent_step_angle(actor: usize) {
    let rotarion_ghost_parent = DaRotarionGhostParent::at(actor);
    let step = crate::game::layouts::RecRotarionGhostParentStepAngleBlock::at(crate::platform::rel(0x807C_D7B0)).unk_0(rotarion_ghost_parent.unk_434() as usize) as i16;
    let angle = rotarion_ghost_parent.unk_448() as i16;
    let next = if rotarion_ghost_parent.unk_430() != 0 {
        angle.wrapping_add(step)
    } else {
        angle.wrapping_sub(step)
    };
    rotarion_ghost_parent.set_unk_448(next as u16);
}

/// Destroys one instance of the unnamed `0x460`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80733240` at `0x80733240` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733240_FUN_80733240.c`
///
/// # Arguments
/// * `object` - actor to destroy; may be zero.
/// * `free` - when positive, the storage is released.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live actor.
///
/// # Confidence
/// high - the comma expression, the free guard and the returned pointer are
/// literal; the class ownership is `// inferred:` from the neighbouring
/// `0x80732B90..0x80732E20` state-helper group.
pub unsafe fn rotarion_ghost_parent_destroy_instance(object: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80733360` at `0x80733360` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733360_FUN_80733360.c`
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
/// - Ghidra: `FUN_80733360` at `0x80733360` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733360_FUN_80733360.c`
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
pub unsafe fn call_interface_slot_18_80733360(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80733390` at `0x80733390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733390_FUN_80733390.c`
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
/// - Ghidra: `FUN_80733390` at `0x80733390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733390_FUN_80733390.c`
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
pub unsafe fn call_interface_slot_24_80733390(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
