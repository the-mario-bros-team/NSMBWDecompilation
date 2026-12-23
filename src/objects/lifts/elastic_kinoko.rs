//! `daElasticKinoko_c`: 25 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80677dd0Partner};
use crate::game::bases::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaElasticKinoko};
use crate::game::layouts::{DaElasticKinokoObject, DaElasticKinokoOther, DaElasticKinokoPartner};
use crate::game::layouts::{DaElasticKinokoActor, DaElasticKinokoNode};


/// Steps the left-hand pane towards its target while the actor is low enough.
///
/// While `+0xB0` is below `+0x4B4` the clip value `+0xDC` moves from `+0x4B0`
/// towards `+0x4AC` by one `+0x4BC`; at or above the threshold the state
/// `0x8082A018` is installed instead.
///
/// # Original
/// - Ghidra: `FUN_80678a10` at `0x80678A10` (176 bytes)
/// - Symbol: `daElasticKinoko_c::executeState_MoveUpper()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678a10_FUN_80678a10.c`
///
/// # Arguments
/// * `actor` - owner; `+0xB0`, `+0xDC`, `+0x4AC`, `+0x4B0`, `+0x4B4`, `+0x4BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8006CD40` tick, then either a `+0xDC` write or a state change.
///
/// # Safety
/// `actor` must be live and its interface valid.
///
/// # Confidence
/// medium - the comparison, the clamp and the state id are literal; the export
/// calls `0x8006CD40` with no argument (the owner is `r3`).
pub unsafe fn execute_state_move_upper(actor: usize) {
    // observed: Ghidra drops the `this` argument of 0x8006CD40.
    abi_call1!(0x8006_CD40, actor);
    if DBaseActor::at(actor).pos().y() < DaElasticKinoko::at(actor).unk_4b4() {
        let mut current = DBaseActor::at(actor).scale().x();
        let limit = DaElasticKinoko::at(actor).unk_4ac();
        let step = DaElasticKinoko::at(actor).unk_4bc();
        if current <= limit {
            if current < limit {
                current += step;
                if limit <= current {
                    current = limit;
                }
            }
        } else {
            current -= step;
            if current <= limit {
                current = limit;
            }
        }
        DBaseActor::at(actor).scale().set_x(current);
    } else {
        set_actor_state(actor, crate::platform::rel(0x8082_A018));
    }
}

/// Arms the downward direction and derives the per-frame clip step.
///
/// Stores the unit vector `(0, -1, 0)` at `+0xE8..+0xF0` and computes
/// `|(+0x4AC - +0x4B0)| / (int)(+0x4C0)` into `+0x4BC`.
///
/// # Original
/// - Ghidra: `FUN_80678b20` at `0x80678B20` (124 bytes)
/// - Symbol: `daElasticKinoko_c::initializeState_MoveUnder()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678b20_FUN_80678b20.c`
///
/// # Arguments
/// * `actor` - owner; span `+0x4AC`/`+0x4B0`, duration `+0x4C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0` and `+0x4BC`.
///
/// # Safety
/// `actor` must be writable through `+0xF0`.
///
/// # Confidence
/// medium - all four stores are literal; the divisor is the `2^52 + 2^31`
/// signed conversion of `(int)(+0x4C0)`, which is modelled as an `i32` cast, and
/// the `(0, -1, 0)` reading of `+0xE8..+0xF0` is `// inferred:`.
pub unsafe fn initialize_state_move_under(actor: usize) {
    // observed: DAT_807C93CC decodes to 0.0 and DAT_807C93A0 to 1.0.
    DBaseActor::at(actor).speed().set_x(0.0);
    DBaseActor::at(actor).speed().set_y(-1.0);
    DBaseActor::at(actor).speed().set_z(0.0);

    let frames = DaElasticKinoko::at(actor).unk_4c0() as i32;
    let span = (DaElasticKinoko::at(actor).unk_4ac() - DaElasticKinoko::at(actor).unk_4b0()).abs();
    DaElasticKinoko::at(actor).set_unk_4bc(span / frames as f32);
}

/// Steps the right-hand pane towards its target while the actor is high enough.
///
/// Mirror of [`execute_state_move_upper`] with the `+0x4B8` threshold and the
/// `0x8082A098` state.
///
/// # Original
/// - Ghidra: `FUN_80678bb0` at `0x80678BB0` (176 bytes)
/// - Symbol: `daElasticKinoko_c::executeState_MoveUnder()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678bb0_FUN_80678bb0.c`
///
/// # Arguments
/// * `actor` - owner; `+0xB0`, `+0xDC`, `+0x4B0`, `+0x4B8`, `+0x4BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8006CD40` tick, then either a `+0xDC` write or a state change.
///
/// # Safety
/// `actor` must be live and its interface valid.
///
/// # Confidence
/// medium - same reasoning as [`execute_state_move_upper`].
pub unsafe fn execute_state_move_under(actor: usize) {
    // observed: Ghidra drops the `this` argument of 0x8006CD40.
    abi_call1!(0x8006_CD40, actor);
    if DaElasticKinoko::at(actor).unk_4b8() < DBaseActor::at(actor).pos().y() {
        let mut current = DBaseActor::at(actor).scale().x();
        let limit = DaElasticKinoko::at(actor).unk_4b0();
        let step = DaElasticKinoko::at(actor).unk_4bc();
        if current <= limit {
            if current < limit {
                current += step;
                if limit <= current {
                    current = limit;
                }
            }
        } else {
            current -= step;
            if current <= limit {
                current = limit;
            }
        }
        DBaseActor::at(actor).scale().set_x(current);
    } else {
        set_actor_state(actor, crate::platform::rel(0x8082_A098));
    }
}

/// Resolves the stored partner handle and advances the left-hand approach.
///
/// # Original
/// - Ghidra: `FUN_80678cf0` at `0x80678CF0` (80 bytes)
/// - Symbol: `daElasticKinoko_c::initializeState_ParentMoveUpper()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678cf0_FUN_80678cf0.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `+0x52D` when the handle no longer resolves, otherwise calls
/// [`move_kinoko_left_806780c0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the resolve, the flag and the call are literal.
pub unsafe fn initialize_state_parent_move_upper(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else {
        move_kinoko_left_806780c0(actor, partner);
    }
}

/// Same resolve as [`initialize_state_parent_move_upper`], but switches to `0x8082A158` when the
/// partner is in the `0x8082A258` state.
///
/// # Original
/// - Ghidra: `FUN_80678d50` at `0x80678D50` (180 bytes)
/// - Symbol: `daElasticKinoko_c::executeState_ParentMoveUpper()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678d50_FUN_80678d50.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either raises `+0x52D`, installs `0x8082A158`, or calls [`move_kinoko_left_806780c0`].
///
/// # Safety
/// `actor` must be live and the partner interface valid.
///
/// # Confidence
/// medium - the branch order and the id are literal; the id's name is unknown
/// (no exported table registers `0x8082A258`).
pub unsafe fn execute_state_parent_move_upper(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else if actor_state_is(partner, crate::platform::rel(0x8082_A258)) {
        set_actor_state(actor, crate::platform::rel(0x8082_A158));
    } else {
        move_kinoko_left_806780c0(actor, partner);
    }
}

/// Snaps the left-hand pane to its start pose.
///
/// # Original
/// - Ghidra: `FUN_80678e10` at `0x80678E10` (108 bytes)
/// - Symbol: `daElasticKinoko_c::initializeState_ParentWaitUpper()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678e10_FUN_80678e10.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `+0x52D` when the handle is gone, otherwise writes `+0xDC = +0x4AC`
/// and `+0xB0 = +0x4C4` (plus the partner's `+0x3D0` while `+0x52E` is clear).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - four loads and at most four stores; no inference beyond the handle.
pub unsafe fn initialize_state_parent_wait_upper(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else {
        platform::write_f32(actor + DBaseActor::OFFSET_SCALE, DaElasticKinoko::at(actor).unk_4ac());
        let mut y = DaElasticKinoko::at(actor).unk_4c4();
        if DaElasticKinoko::at(actor).unk_52e() == 0 {
            y += DaElasticKinokoPartner::at(partner).unk_3d0();
        }
        DBaseActor::at(actor).pos().set_y(y);
    }
}

/// Switches to `0x8082A198` when the partner is in the `0x8082A218` state.
///
/// # Original
/// - Ghidra: `FUN_80678e90` at `0x80678E90` (152 bytes)
/// - Symbol: `daElasticKinoko_c::executeState_ParentWaitUpper()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678e90_FUN_80678e90.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either raises `+0x52D` or installs `0x8082A198`.
///
/// # Safety
/// `actor` must be live and the partner interface valid.
///
/// # Confidence
/// high - the single branch and both ids are literal; the id names are unknown.
pub unsafe fn execute_state_parent_wait_upper(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else if actor_state_is(partner, crate::platform::rel(0x8082_A218)) {
        set_actor_state(actor, crate::platform::rel(0x8082_A198));
    }
}

/// Resolves the handle and advances the right-hand approach.
///
/// # Original
/// - Ghidra: `FUN_80678f30` at `0x80678F30` (80 bytes)
/// - Symbol: `daElasticKinoko_c::initializeState_ParentMoveUnder()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678f30_FUN_80678f30.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `+0x52D` when the handle is gone, otherwise calls [`move_kinoko_right_806781a0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the resolve, the flag and the call are literal.
pub unsafe fn initialize_state_parent_move_under(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else {
        move_kinoko_right_806781a0(actor, partner);
    }
}

/// Right-hand counterpart of [`execute_state_parent_move_upper`]: installs `0x8082A1D8` when the
/// partner is in the `0x8082A258` state, otherwise calls [`move_kinoko_right_806781a0`].
///
/// # Original
/// - Ghidra: `FUN_80678f90` at `0x80678F90` (180 bytes)
/// - Symbol: `daElasticKinoko_c::executeState_ParentMoveUnder()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678f90_FUN_80678f90.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either raises `+0x52D`, installs `0x8082A1D8`, or calls [`move_kinoko_right_806781a0`].
///
/// # Safety
/// `actor` must be live and the partner interface valid.
///
/// # Confidence
/// medium - the branch order is literal; `0x8082A1D8` is the ninth
/// `daElasticKinoko_c` descriptor registered by [`register_kinoko_states_80679200`], so the state
/// machine is shared with that table even though the actor layout is larger.
pub unsafe fn execute_state_parent_move_under(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else if actor_state_is(partner, crate::platform::rel(0x8082_A258)) {
        set_actor_state(actor, crate::platform::rel(0x8082_A1D8));
    } else {
        move_kinoko_right_806781a0(actor, partner);
    }
}

/// Snaps the right-hand pane to its start pose.
///
/// # Original
/// - Ghidra: `FUN_80679050` at `0x80679050` (108 bytes)
/// - Symbol: `daElasticKinoko_c::initializeState_ParentWaitUnder()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679050_FUN_80679050.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Raises `+0x52D` when the handle is gone, otherwise writes `+0xDC = +0x4B0`
/// and `+0xB0 = +0x4C4` (minus the partner's `+0x3D0` while `+0x52E` is set).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the mirror image of [`initialize_state_parent_wait_upper`] with literal stores only.
pub unsafe fn initialize_state_parent_wait_under(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else {
        platform::write_f32(actor + DBaseActor::OFFSET_SCALE, DaElasticKinoko::at(actor).unk_4b0());
        let mut y = DaElasticKinoko::at(actor).unk_4c4();
        if DaElasticKinoko::at(actor).unk_52e() != 0 {
            y -= DaElasticKinokoPartner::at(partner).unk_3d0();
        }
        DBaseActor::at(actor).pos().set_y(y);
    }
}

/// Switches to `0x8082A118` when the partner is in the `0x8082A218` state.
///
/// # Original
/// - Ghidra: `FUN_806790d0` at `0x806790D0` (152 bytes)
/// - Symbol: `daElasticKinoko_c::executeState_ParentWaitUnder()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806790d0_FUN_806790d0.c`
///
/// # Arguments
/// * `actor` - owner; handle `+0x4A4`, failure flag `+0x52D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either raises `+0x52D` or installs `0x8082A118`.
///
/// # Safety
/// `actor` must be live and the partner interface valid.
///
/// # Confidence
/// high - the single branch and both ids are literal; `0x8082A118` is the
/// sixth `daElasticKinoko_c` descriptor registered by [`register_kinoko_states_80679200`].
pub unsafe fn execute_state_parent_wait_under(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, DaElasticKinoko::at(actor).unk_4a4()) as usize;
    if partner == 0 {
        DaElasticKinoko::at(actor).set_unk_52d(1);
    } else if actor_state_is(partner, crate::platform::rel(0x8082_A218)) {
        set_actor_state(actor, crate::platform::rel(0x8082_A118));
    }
}


// ---------------------------------------------------------------------------
// Wave 7: spring mushroom, treasure box and Peach-castle block
// (0x80679200, 0x8073E560, 0x80720050)
// ---------------------------------------------------------------------------

/// Registers the nine `daElasticKinoko_c` states.
///
/// The nine descriptors at `0x80829FD8..0x8082A1D8` share the state vtable
/// `0x807EBB90` and the destructor `0x806798F0`. Their names begin
/// `StateID_MoveU`, `StateID_WaitU`, `StateID_MoveU`, `StateID_WaitU`,
/// `StateID_Searc`, then five `StateID_Paren` variants.
///
/// # Original
/// `FUN_80679200`, `0x80679200`, 1,764 bytes,
/// `work/ghidra/rel-d_basesNP/export/80679200_FUN_80679200.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links nine state-name objects; the save/restore thunk is
/// omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - all nine parameters, names, descriptors and nodes are explicit.
pub unsafe fn register_kinoko_states_80679200() {
    register_state_desc(
        crate::platform::rel(0x8082_9FD8),
        crate::platform::rel(0x807E_BA1C),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B8D8),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_9FC8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A018),
        crate::platform::rel(0x807E_BA44),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B8FC),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A008),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A058),
        crate::platform::rel(0x807E_BA6C),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B920),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A048),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A098),
        crate::platform::rel(0x807E_BA94),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B944),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A088),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A0D8),
        crate::platform::rel(0x807E_BABC),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B968),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A0C8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A118),
        crate::platform::rel(0x807E_BAE0),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B98C),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A108),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A158),
        crate::platform::rel(0x807E_BB0C),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B9B0),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A148),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A198),
        crate::platform::rel(0x807E_BB38),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B9D4),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A188),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A1D8),
        crate::platform::rel(0x807E_BB64),
        crate::platform::rel(0x807E_BB90),
        crate::platform::rel(0x807E_B9F8),
        crate::platform::rel(0x8067_98F0),
        crate::platform::rel(0x8082_A1C8),
    );
}

/// Destroys one registered `daElasticKinoko_c` state object.
///
/// # Original
/// `FUN_806798F0`, `0x806798F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806798f0_FUN_806798f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn delete_kinoko_state_806798f0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80679a10` at `0x80679A10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679a10_FUN_80679a10.c`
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
pub unsafe fn fn_80679a10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80679a40` at `0x80679A40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80679a40_FUN_80679a40.c`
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
pub unsafe fn fn_80679a40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads the `block_slide` BRRES and binds `count` slide panes.
///
/// # Original
/// `FUN_80677DD0`, `0x80677DD0`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/80677dd0_FUN_80677dd0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D0`.
/// * `count` - number of 0x40-byte pane bindings to build; also stored as a
///   byte at `+0x530`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_block_slide_807eb7ec` from `s_g3d_block_slide_brres_807eb7d4`,
/// writes the model at `+0x3EC`, the count byte at `+0x530`, and binds
/// `count` panes starting at `+0x3F0` (0xC-byte stride in this loop).
///
/// # Safety
/// `actor` must be a live actor with room for `count` bindings, and the
/// main.dol resource manager at `0x8042A038` must be initialised.
///
/// # Confidence
/// high - the BRRES string, the count store and the do/while loop are
/// explicit.
pub unsafe fn bind_kinoko_slide_panes_80677dd0(actor: usize, count: u32) {
    DaElasticKinoko::at(actor).set_unk_530(count as u8);

    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_B7ECu32),
        crate::platform::rel(0x807E_B7D4u32)
    );
    DaElasticKinoko::at(actor).set_unk_3ec(resource);

    // observed: the C uses `do { ... } while (cursor < actor + count*0xC + 0x3F0)`.
    let mut cursor = actor + 0x3F0;
    loop {
        let model = abi_call2!(0x8023_9E30, actor + DaElasticKinoko::OFFSET_UNK_3EC, crate::platform::rel(0x807E_B7ECu32));
        let mut binding = crate::platform::GuestLocal::new( [model]);
        abi_call6!(
            0x8016_A3A0,
            cursor,
            binding.as_mut_ptr() as u32,
            actor + 0x3D0,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, cursor);
        cursor += 0xC;
        if cursor >= actor + count as usize * 0xC + 0x3F0 {
            break;
        }
    }
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Finds the live actor whose type byte at `+0x3DC` equals `id`.
///
/// Walks the `0x20A`-type list: the first call starts from zero and every
/// further call continues from the object returned by the previous one.
///
/// # Original
/// - Ghidra: `FUN_80677eb0` at `0x80677EB0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677eb0_FUN_80677eb0.c`
///
/// # Arguments
/// * `id` - byte compared against the candidate's `+0x3DC`.
///
/// # Returns
/// The matching actor, or 0 when the list is exhausted.
///
/// # Side effects
/// None beyond the lookups.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// medium - the loop, the type `0x20A` and the byte compare are literal; the
/// second `0x80162D50` argument is a continue-from handle, which is
/// `// inferred:` from the reuse of the returned object.
pub unsafe fn find_kinoko_by_id_80677eb0(id: u32) -> usize {
    let mut previous = 0usize;
    loop {
        let object = abi_call2!(0x8016_2D50, 0x20A, previous) as usize;
        if object == 0 {
            return 0;
        }
        if DaElasticKinokoObject::at(object).unk_3dc() as u32 == id {
            return object;
        }
        previous = object;
    }
}

/// Adopts the actor found by the id at `+0x52F` and refreshes its animation.
///
/// # Original
/// - Ghidra: `FUN_80677f10` at `0x80677F10` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677f10_FUN_80677f10.c`
///
/// # Arguments
/// * `actor` - owner; handle slot `+0x4A4`, span `+0x4AC`/`+0x4B0`, speed
///   `+0x4BC`, flags `+0x52E`/`+0x52F`.
/// * `partner` - the actor resolved by [`find_kinoko_by_id_80677eb0`]; its `+0x3D8` halfword
///   is the frame count, `+0x3DC` its id and `+0x3DD` a second flag byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the partner handle at `+0x4A4`, the per-frame step at `+0x4BC`, and
/// installs one of the four state ids `0x8082A1D8`, `0x8082A158`,
/// `0x8082A198` or `0x8082A118` depending on the partner state `0x8082A258`
/// and the `+0x52E ^ 1 ^ partner[+0x3DD]` flag.
///
/// # Safety
/// Both actors must be live and the interface at `+0x394` valid.
///
/// # Confidence
/// medium - every load, store and branch is literal; `+0x4A4` receives the
/// partner's first word, whose meaning is `// unknown:` (it is resolved again
/// by `0x80162D00`), and `0x8082A218`/`0x8082A258` are not registered by any
/// exported table, so their state names are unknown.
pub unsafe fn adopt_kinoko_partner_80677f10(actor: usize, partner: usize) {
    DaElasticKinoko::at(actor).set_unk_4a4(ActUnk80677dd0Partner::at(partner).unk_0());

    let span = (DaElasticKinoko::at(actor).unk_4ac() - DaElasticKinoko::at(actor).unk_4b0()).abs();
    let frames = DaElasticKinokoPartner::at(partner).unk_3d8() as f32;
    DaElasticKinoko::at(actor).set_unk_4bc(span / frames);

    let flag = DaElasticKinoko::at(actor).unk_52e() ^ 1 ^ DaElasticKinokoPartner::at(partner).unk_3dd();
    if actor_state_is(partner, crate::platform::rel(0x8082_A258)) {
        if flag == 0 {
            set_actor_state(actor, crate::platform::rel(0x8082_A1D8));
        } else {
            set_actor_state(actor, crate::platform::rel(0x8082_A158));
        }
    } else if flag == 0 {
        set_actor_state(actor, crate::platform::rel(0x8082_A198));
    } else {
        set_actor_state(actor, crate::platform::rel(0x8082_A118));
    }
}

/// Resolves `+0x52F` and hands the result to [`adopt_kinoko_partner_80677f10`].
///
/// # Original
/// - Ghidra: `FUN_80678060` at `0x80678060` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678060_FUN_80678060.c`
///
/// # Arguments
/// * `actor` - owner; id byte `+0x52F`.
///
/// # Returns
/// The partner actor, or 0 when the id does not resolve.
///
/// # Side effects
/// Calls [`adopt_kinoko_partner_80677f10`] when a partner exists.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three steps are literal.
pub unsafe fn resolve_kinoko_partner_80678060(actor: usize) -> usize {
    let partner = crate::platform::in_frame(crate::platform::rel(0x8067_7EB0u32), || find_kinoko_by_id_80677eb0(DaElasticKinoko::at(actor).unk_52f() as u32));
    if partner != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8067_7F10u32), || adopt_kinoko_partner_80677f10(actor, partner));
    }
    partner
}

/// Moves the actor to the left-hand side of the partner and advances one step.
///
/// `+0xB0` becomes `+0x4C4` (minus the partner's `+0x3D0` when `+0x52E` is
/// set) plus the partner's `+0x3D4`; `+0xDC` then moves from `+0x4B0` towards
/// `+0x4AC` by `+0x4BC * partner[+0x3DA]` frames.
///
/// # Original
/// - Ghidra: `FUN_806780c0` at `0x806780C0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806780c0_FUN_806780c0.c`
///
/// # Arguments
/// * `actor` - owner; `+0xB0`, `+0xDC`, `+0x4AC`, `+0x4B0`, `+0x4BC`, `+0x4C4`.
/// * `partner` - `+0x3D0`, `+0x3D4` (world offsets) and `+0x3DA` (frame count).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0` and `+0xDC`.
///
/// # Safety
/// Both actors must be live.
///
/// # Confidence
/// medium - the arithmetic and the clamp are literal; the four partner fields
/// are given roles only as `// inferred:` world offset, vertical offset and
/// frame count.
pub unsafe fn move_kinoko_left_806780c0(actor: usize, partner: usize) {
    let mut y = DaElasticKinoko::at(actor).unk_4c4();
    if DaElasticKinoko::at(actor).unk_52e() != 0 {
        y -= DaElasticKinokoPartner::at(partner).unk_3d0();
    }
    y += DaElasticKinokoPartner::at(partner).unk_3d4();

    let target = DaElasticKinoko::at(actor).unk_4b0();
    let limit = DaElasticKinoko::at(actor).unk_4ac();
    let step = DaElasticKinoko::at(actor).unk_4bc() * DaElasticKinokoPartner::at(partner).unk_3da() as f32;
    let mut current = target;
    if target <= limit {
        if target < limit {
            current = target + step;
            if limit <= current {
                current = limit;
            }
        }
    } else {
        current = target - step;
        if current <= limit {
            current = limit;
        }
    }

    DBaseActor::at(actor).pos().set_y(y);
    DBaseActor::at(actor).scale().set_x(current);
}

/// Mirror of [`move_kinoko_left_806780c0`]: approaches the right-hand side of the partner.
///
/// `+0xB0` becomes `+0x4C4` (plus `+0x3D0` when `+0x52E` is clear) minus
/// `+0x3D4`, and `+0xDC` moves from `+0x4AC` towards `+0x4B0`.
///
/// # Original
/// - Ghidra: `FUN_806781a0` at `0x806781A0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806781a0_FUN_806781a0.c`
///
/// # Arguments
/// * `actor` - owner; same fields as [`move_kinoko_left_806780c0`].
/// * `partner` - `+0x3D0`, `+0x3D4` and `+0x3DA`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0` and `+0xDC`.
///
/// # Safety
/// Both actors must be live.
///
/// # Confidence
/// medium - same reasoning as [`move_kinoko_left_806780c0`]; only the two signs are swapped.
pub unsafe fn move_kinoko_right_806781a0(actor: usize, partner: usize) {
    let mut y = DaElasticKinoko::at(actor).unk_4c4();
    if DaElasticKinoko::at(actor).unk_52e() == 0 {
        y += DaElasticKinokoPartner::at(partner).unk_3d0();
    }
    y -= DaElasticKinokoPartner::at(partner).unk_3d4();

    let mut current = DaElasticKinoko::at(actor).unk_4ac();
    let limit = DaElasticKinoko::at(actor).unk_4b0();
    let step = DaElasticKinoko::at(actor).unk_4bc() * DaElasticKinokoPartner::at(partner).unk_3da() as f32;
    if current <= limit {
        if current < limit {
            current += step;
            if limit <= current {
                current = limit;
            }
        }
    } else {
        current -= step;
        if current <= limit {
            current = limit;
        }
    }

    DBaseActor::at(actor).pos().set_y(y);
    DBaseActor::at(actor).scale().set_x(current);
}

/// Tests whether the owner is a grounded player in the `0x80353A64` state.
///
/// # Original
/// - Ghidra: `FUN_80678280` at `0x80678280` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678280_FUN_80678280.c`
///
/// # Arguments
/// * `actor` - owner; the checked object is the pointer at `+4`.
///
/// # Returns
/// `1` when the object's state byte `+0x38C` is `3`, its `+0x4FC` bit 0 is set
/// and the state query matches, `0` otherwise.
///
/// # Side effects
/// Two virtual calls.
///
/// # Safety
/// The pointer at `+4` must be a live actor with a valid interface.
///
/// # Confidence
/// medium - the gate, the bit test and the query are literal; `+0x38C == 3`
/// is `// inferred:` to be the grounded player state.
pub unsafe fn check_kinoko_grounded_80678280(actor: usize) -> u32 {
    let other = DaElasticKinokoActor::at(actor).unk_4() as usize;
    if DActor::at(other).kind() == 3
        && DaElasticKinokoOther::at(other).unk_4fc() & 1 != 0
        && actor_state_is(other, 0x8035_3A64)
    {
        return 1;
    }
    0
}

/// Lays the multi-pane actor's part objects out along a zig-zag row.
///
/// The span end is `max(+0x4B0, +0x4AC)` and the travel is `+0xDC`. The row is
/// centred on `+0xAC` with half-width `16.0 * travel`, the two sides alternate
/// every slot, and each pair pulls the two panes towards the centre by
/// `(index >> 1) * step`. `step` is `16.0 * travel / span` when the span is at
/// least `0.25`, and `0.0` otherwise. The panes sit at `+0x3F0`, `12` bytes
/// apart, and the row advances by `6.0` in z per slot.
///
/// # Original
/// - Ghidra: `FUN_806787c0` at `0x806787C0` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806787c0_FUN_806787c0.c`
///
/// # Arguments
/// * `this` - the multi-pane slide actor. Ghidra prints `void` because the
///   prologue `0x802DCD70` register-save thunk hides the incoming `r3`.
///
/// # Returns
/// `1`, the literal `li r3,1` before the `0x802DCDBC` restore thunk.
///
/// # Side effects
/// Builds `this + 0x7C` with `0x801C0BD0`, copies it into every pane with
/// `0x8016A170`, scales the pane by `1.0` with `0x8016A130`, and dispatches
/// pane virtual slot `+0x14`. Writes `this + 0x530` panes.
///
/// # Safety
/// `this` must be live, `+0x3F0` must hold `+0x530` twelve-byte part objects,
/// and the NW4R transform helpers must be initialised.
///
/// # Confidence
/// high - the `fcmpo`/`bc` folds (`max`, the `0.25` window, the even/odd split),
/// the `2^52` integer-to-float idiom and every constant (`0x807C93D8 = 0.5`,
/// `0x807C93C0 = 16.0`, `0x807C93CC = 0.0`, `0x807C93E0 = 0.25`,
/// `0x807C93DC = 1.0`, `0x807C93E4 = 6.0`) were read from the REL. The
/// `unaff_GQR0`/`ldexpf` text in the export is only the `psq_st`/`psq_l`
/// f27..f31 save slots on GQR0, which carry no vector data.
pub unsafe fn layout_kinoko_panes_806787c0(this: usize) -> u32 {
    // observed: 0x807C93D8 is 0.5 and 0x807C93DC is 1.0.
    let offset = platform::read_f32(crate::platform::rel(0x807C_93D8));
    let limit = if DaElasticKinoko::at(this).unk_4b0() > DaElasticKinoko::at(this).unk_4ac() {
        DaElasticKinoko::at(this).unk_4b0()
    } else {
        DaElasticKinoko::at(this).unk_4ac()
    };
    // observed: 0x807C93E0 is 0.25 and 0x807C93CC is 0.0.
    let span = limit - offset;
    let travel = DBaseActor::at(this).scale().x() - offset;
    let unit = platform::read_f32(crate::platform::rel(0x807C_93C0)); // 16.0
    let mut step = platform::read_f32(crate::platform::rel(0x807C_93CC));
    if span >= platform::read_f32(crate::platform::rel(0x807C_93E0)) {
        step = unit * travel / span;
    }
    let wide = unit * travel;

    let count = DaElasticKinoko::at(this).unk_530() as u32;
    let mut pane = this + 0x3F0;
    let mut z = DBaseActor::at(this).pos().z();
    let mut index = 0u32;

    // observed: body-first do/while; the bottom `cmpl`/`bc` tests `index < count`.
    loop {
        // observed: stw/lfd/fsubs of the `2^52` magic = `index >> 1` as f32.
        let slide = (index >> 1) as f32 * step;
        let x = if index & 1 == 0 {
            (DBaseActor::at(this).pos().x() + wide) - slide
        } else {
            (DBaseActor::at(this).pos().x() - wide) + slide
        };

        call_f32x3_u32(
            0x801C_0BD0,
            x,
            DBaseActor::at(this).pos().y(),
            z,
            (this + DBaseActor::OFFSET_MATRIX) as u32,
        );
        // observed: 0x8016A170 copies the transform into the pane adapter.
        abi_call2!(0x8016_A170, pane, this + DBaseActor::OFFSET_MATRIX);
        let scale = platform::read_f32(crate::platform::rel(0x807C_93DC)); // 1.0
        call_f32x3_u32(0x8016_A130, scale, scale, scale, pane as u32);
        vmethod0(pane, 0x14);

        index += 1;
        z += platform::read_f32(crate::platform::rel(0x807C_93E4)); // 6.0
        pane += 12;
        if index >= count {
            break;
        }
    }
    1
}

/// Rebuilds the symmetric `+0x4CC` interval from the `+0xDC` scale.
///
/// # Original
/// - Ghidra: `FUN_80678400` at `0x80678400` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678400_FUN_80678400.c`
///
/// # Arguments
/// * `this` - object with the scale at `+0xDC` and the destination at `+0x4CC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// First runs `0x8067_8300(this)`, then writes the pair
/// `(-16*s - 4, 4 + 16*s)` (with `s = *(f32*)(this + 0xDC)`) through
/// `0x800D_B2B0` into `this + 0x4CC`.
///
/// # Safety
/// `this` must be live and accepted by `0x8067_8300`; `0x800D_B2B0` must take
/// two floats and a destination pointer.
///
/// # Confidence
/// high - the constants at `0x807C_93B8`/`BC`/`C0` are `-16.0`, `4.0`, `16.0`
/// (read from the ELF), the `fmuls`/`fsubs`/`fadds` order was decoded from the
/// raw words, and the destination is `addi r3,r30,1228` = `this + 0x4CC`. The
/// two arguments are single precision even though the C prints `(double)`.
pub unsafe fn rebuild_kinoko_interval_80678400(this: usize) {
    // observed: the callee is not translated in this module; call by address.
    abi_call1!(crate::platform::rel(0x8067_8300), this);

    let scale = DBaseActor::at(this).scale().x();
    let low = platform::read_f32(crate::platform::rel(0x807C_93B8)) * scale - platform::read_f32(crate::platform::rel(0x807C_93BC));
    let high = platform::read_f32(crate::platform::rel(0x807C_93BC)) + platform::read_f32(crate::platform::rel(0x807C_93C0)) * scale;
    call_f32x2_u32(0x800D_B2B0, low, high, (this + 0x4CC) as u32);
}

/// Rescales every entry of the `+0x4DC` list by the shared time ratio.
///
/// Computes `32.0 * +0xDC + 8.0`, then for each node linked through `+0xC`
/// marks the entry with flag bit `8` when [`check_kinoko_grounded_80678280`] reports a grounded
/// player, otherwise clears or sets that bit from the `+0x38C` state and the
/// `+0x274` mask. Every unmarked entry keeps its `+0x24` value scaled by the
/// ratio of the new value over the previous `+0x4C8`; the new value is then
/// stored there.
///
/// # Original
/// - Ghidra: `FUN_80678300` at `0x80678300` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80678300_FUN_80678300.c`
///
/// # Arguments
/// * `this` - owner of the list head at `+0x4DC` and the previous time `+0x4C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x30` flag byte and `+0x24` scale of every node, then `+0x4C8`.
///
/// # Safety
/// Every node, its `+4` actor and the owner fields must be live and writable.
///
/// # Confidence
/// high - the `32.0`/`8.0` constants, the `0x3F`/`0xF7` masks, the branch order
/// and the ratio arithmetic are all read from the raw words.
pub unsafe fn rescale_kinoko_nodes_80678300(this: usize) {
    let scaled = platform::read_f32(crate::platform::rel(0x807C_93B0)) * DBaseActor::at(this).scale().x()
        + platform::read_f32(crate::platform::rel(0x807C_93B4));

    let mut node = DaElasticKinoko::at(this).unk_4dc() as usize;
    while node != 0 {
        if crate::platform::in_frame(crate::platform::rel(0x8067_8280u32), || check_kinoko_grounded_80678280(node)) != 0 {
            // observed: a grounded player always stops the entry from scaling.
            platform::write_u8(node + DaElasticKinokoNode::OFFSET_UNK_30, DaElasticKinokoNode::at(node).unk_30() | 8);
        } else {
            let actor = DaElasticKinokoNode::at(node).unk_4() as usize;
            let mut apply = true;
            let state = DActor::at(actor).kind();
            if state == 3 || state == 0 {
                if platform::read_u32(actor + DActor::OFFSET_BC + 136) & 0x3F != 0 {
                    apply = false;
                    platform::write_u8(node + DaElasticKinokoNode::OFFSET_UNK_30, DaElasticKinokoNode::at(node).unk_30() | 8);
                } else {
                    platform::write_u8(node + DaElasticKinokoNode::OFFSET_UNK_30, DaElasticKinokoNode::at(node).unk_30() & 0xF7);
                }
            }
            if apply {
                let previous = DaElasticKinoko::at(this).unk_4c8();
                platform::write_f32(
                    node + DaElasticKinokoNode::OFFSET_UNK_24,
                    scaled / previous * DaElasticKinokoNode::at(node).unk_24(),
                );
            }
        }
        node = DaElasticKinokoNode::at(node).unk_c() as usize;
    }
    DaElasticKinoko::at(this).set_unk_4c8(scaled);
}
