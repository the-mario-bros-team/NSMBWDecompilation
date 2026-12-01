//! `daElasticKinoko_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Steps the left-hand pane towards its target while the actor is low enough.
///
/// While `+0xB0` is below `+0x4B4` the clip value `+0xDC` moves from `+0x4B0`
/// towards `+0x4AC` by one `+0x4BC`; at or above the threshold the state
/// `0x8082A018` is installed instead.
///
/// # Original
/// - Ghidra: `FUN_80678a10` at `0x80678A10` (176 bytes)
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
pub unsafe fn fn_80678a10(actor: usize) {
    // observed: Ghidra drops the `this` argument of 0x8006CD40.
    abi_call1!(0x8006_CD40, actor);
    if platform::read_f32(actor + 0xB0) < platform::read_f32(actor + 0x4B4) {
        let mut current = platform::read_f32(actor + 0xDC);
        let limit = platform::read_f32(actor + 0x4AC);
        let step = platform::read_f32(actor + 0x4BC);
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
        platform::write_f32(actor + 0xDC, current);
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
pub unsafe fn fn_80678b20(actor: usize) {
    // observed: DAT_807C93CC decodes to 0.0 and DAT_807C93A0 to 1.0.
    platform::write_f32(actor + 0xE8, 0.0);
    platform::write_f32(actor + 0xEC, -1.0);
    platform::write_f32(actor + 0xF0, 0.0);

    let frames = platform::read_f32(actor + 0x4C0) as i32;
    let span = (platform::read_f32(actor + 0x4AC) - platform::read_f32(actor + 0x4B0)).abs();
    platform::write_f32(actor + 0x4BC, span / frames as f32);
}

/// Steps the right-hand pane towards its target while the actor is high enough.
///
/// Mirror of [`fn_80678a10`] with the `+0x4B8` threshold and the
/// `0x8082A098` state.
///
/// # Original
/// - Ghidra: `FUN_80678bb0` at `0x80678BB0` (176 bytes)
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
/// medium - same reasoning as [`fn_80678a10`].
pub unsafe fn fn_80678bb0(actor: usize) {
    // observed: Ghidra drops the `this` argument of 0x8006CD40.
    abi_call1!(0x8006_CD40, actor);
    if platform::read_f32(actor + 0x4B8) < platform::read_f32(actor + 0xB0) {
        let mut current = platform::read_f32(actor + 0xDC);
        let limit = platform::read_f32(actor + 0x4B0);
        let step = platform::read_f32(actor + 0x4BC);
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
        platform::write_f32(actor + 0xDC, current);
    } else {
        set_actor_state(actor, crate::platform::rel(0x8082_A098));
    }
}

/// Resolves the stored partner handle and advances the left-hand approach.
///
/// # Original
/// - Ghidra: `FUN_80678cf0` at `0x80678CF0` (80 bytes)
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
/// [`fn_806780c0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the resolve, the flag and the call are literal.
pub unsafe fn fn_80678cf0(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
    } else {
        fn_806780c0(actor, partner);
    }
}

/// Same resolve as [`fn_80678cf0`], but switches to `0x8082A158` when the
/// partner is in the `0x8082A258` state.
///
/// # Original
/// - Ghidra: `FUN_80678d50` at `0x80678D50` (180 bytes)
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
/// Either raises `+0x52D`, installs `0x8082A158`, or calls [`fn_806780c0`].
///
/// # Safety
/// `actor` must be live and the partner interface valid.
///
/// # Confidence
/// medium - the branch order and the id are literal; the id's name is unknown
/// (no exported table registers `0x8082A258`).
pub unsafe fn fn_80678d50(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
    } else if actor_state_is(partner, crate::platform::rel(0x8082_A258)) {
        set_actor_state(actor, crate::platform::rel(0x8082_A158));
    } else {
        fn_806780c0(actor, partner);
    }
}

/// Snaps the left-hand pane to its start pose.
///
/// # Original
/// - Ghidra: `FUN_80678e10` at `0x80678E10` (108 bytes)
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
pub unsafe fn fn_80678e10(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
    } else {
        platform::write_f32(actor + 0xDC, platform::read_f32(actor + 0x4AC));
        let mut y = platform::read_f32(actor + 0x4C4);
        if platform::read_u8(actor + 0x52E) == 0 {
            y += platform::read_f32(partner + 0x3D0);
        }
        platform::write_f32(actor + 0xB0, y);
    }
}

/// Switches to `0x8082A198` when the partner is in the `0x8082A218` state.
///
/// # Original
/// - Ghidra: `FUN_80678e90` at `0x80678E90` (152 bytes)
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
pub unsafe fn fn_80678e90(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
    } else if actor_state_is(partner, crate::platform::rel(0x8082_A218)) {
        set_actor_state(actor, crate::platform::rel(0x8082_A198));
    }
}

/// Resolves the handle and advances the right-hand approach.
///
/// # Original
/// - Ghidra: `FUN_80678f30` at `0x80678F30` (80 bytes)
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
/// Raises `+0x52D` when the handle is gone, otherwise calls [`fn_806781a0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the resolve, the flag and the call are literal.
pub unsafe fn fn_80678f30(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
    } else {
        fn_806781a0(actor, partner);
    }
}

/// Right-hand counterpart of [`fn_80678d50`]: installs `0x8082A1D8` when the
/// partner is in the `0x8082A258` state, otherwise calls [`fn_806781a0`].
///
/// # Original
/// - Ghidra: `FUN_80678f90` at `0x80678F90` (180 bytes)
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
/// Either raises `+0x52D`, installs `0x8082A1D8`, or calls [`fn_806781a0`].
///
/// # Safety
/// `actor` must be live and the partner interface valid.
///
/// # Confidence
/// medium - the branch order is literal; `0x8082A1D8` is the ninth
/// `daElasticKinoko_c` descriptor registered by [`fn_80679200`], so the state
/// machine is shared with that table even though the actor layout is larger.
pub unsafe fn fn_80678f90(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
    } else if actor_state_is(partner, crate::platform::rel(0x8082_A258)) {
        set_actor_state(actor, crate::platform::rel(0x8082_A1D8));
    } else {
        fn_806781a0(actor, partner);
    }
}

/// Snaps the right-hand pane to its start pose.
///
/// # Original
/// - Ghidra: `FUN_80679050` at `0x80679050` (108 bytes)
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
/// high - the mirror image of [`fn_80678e10`] with literal stores only.
pub unsafe fn fn_80679050(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
    } else {
        platform::write_f32(actor + 0xDC, platform::read_f32(actor + 0x4B0));
        let mut y = platform::read_f32(actor + 0x4C4);
        if platform::read_u8(actor + 0x52E) != 0 {
            y -= platform::read_f32(partner + 0x3D0);
        }
        platform::write_f32(actor + 0xB0, y);
    }
}

/// Switches to `0x8082A118` when the partner is in the `0x8082A218` state.
///
/// # Original
/// - Ghidra: `FUN_806790d0` at `0x806790D0` (152 bytes)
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
/// sixth `daElasticKinoko_c` descriptor registered by [`fn_80679200`].
pub unsafe fn fn_806790d0(actor: usize) {
    let partner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x4A4)) as usize;
    if partner == 0 {
        platform::write_u8(actor + 0x52D, 1);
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
pub unsafe fn fn_80679200() {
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
pub unsafe fn fn_806798f0(state: usize, free: i32) -> usize {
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
    interface_call(interface, object, 0x18)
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
    interface_call(interface, object, 0x24)
}
