//! `daDokanCannon_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts down the `180`-frame burst timer while the actor is on screen.
///
/// At `3` the animation counters are reset through [`fn_80677110`]; at `0` the
/// timer reloads to `0xB4` and [`fn_80676f30`] spawns the burst.
///
/// # Original
/// - Ghidra: `FUN_80677390` at `0x80677390` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677390_FUN_80677390.c`
///
/// # Arguments
/// * `actor` - owner; timer at `+0x630`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x630`, may call [`fn_80677110`] and [`fn_80676f30`], and
/// reloads `+0x630` with `0xB4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the countdown and both thresholds are literal; the export calls
/// `FUN_80677090()` with no argument, and the owner is `r3` in the instruction
/// stream.
pub unsafe fn fn_80677390(actor: usize) {
    if fn_80677090(actor) != 0 {
        let mut timer = platform::read_u32(actor + 0x630);
        if timer != 0 {
            timer -= 1;
            platform::write_u32(actor + 0x630, timer);
        }
        if timer == 3 {
            fn_80677110(actor);
        }
        if timer == 0 {
            platform::write_u32(actor + 0x630, 0xB4);
            crate::platform::in_frame(crate::platform::rel(0x8067_6F30u32), || fn_80676f30(actor));
        }
    }
}


/// Destroys one registered state object of this family.
///
/// # Original
/// - Ghidra: `FUN_806775b0` at `0x806775B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806775b0_FUN_806775b0.c`
///
/// # Arguments
/// * `state` - registered descriptor, or 0.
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
/// high - the standard registered-state destructor shape.
pub unsafe fn fn_806775b0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806776d0` at `0x806776D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806776d0_FUN_806776d0.c`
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
/// - Ghidra: `FUN_806776d0` at `0x806776D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806776d0_FUN_806776d0.c`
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
pub unsafe fn fn_806776d0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80677700` at `0x80677700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677700_FUN_80677700.c`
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
/// - Ghidra: `FUN_80677700` at `0x80677700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677700_FUN_80677700.c`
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
pub unsafe fn fn_80677700(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
