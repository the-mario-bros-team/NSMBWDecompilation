//! `daBrosIceball_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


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
/// below `0x807C8D14`, the actor is below `+0x3D4` and [`fn_80667d00`] reports
/// contact, it emits the point through [`fn_80667de0`], plays sound cue `0x271`
/// and releases the actor through `0x80162510`.
///
/// # Safety
/// The actor, its sound manager `0x80429D5C` and the effect helpers must be
/// live.
///
/// # Confidence
/// medium - the guard, calls and constants are literal; the meaning of cue
/// `0x271` and of the `+0xEC` timer is `// inferred:`.
pub unsafe fn fn_80667f60(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    abi_call1!(0x8006_CE70, actor);
    abi_call1!(0x8006_CD40, actor);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_8D14))
        && crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < platform::read_f32(actor + 0x3D4)
    {
        let kind = platform::in_frame(crate::platform::rel(0x8066_7D00u32), || fn_80667d00(actor));
        if kind != 0 {
            // observed: the C calls the 0x80667DD0 thunk with the contact
            // result as a second argument.
            abi_call2!(crate::platform::rel(0x8066_7DD0), actor, kind);

            let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(
                0x8019_7F00,
                platform::read_u32(0x8042_9D5C),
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
pub unsafe fn fn_80668300(object: usize, free: i32) -> usize {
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
pub unsafe fn fn_80668420(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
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
pub unsafe fn fn_80668450(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
