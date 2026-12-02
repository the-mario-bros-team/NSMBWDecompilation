//! `daMantaMgr2_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts the timer actor's clock down, or leaves on a flagged rider.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2990` at `0x806F2990` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2990_FUN_806f2990.c`
///
/// # Arguments
/// - `actor`: live timer object; timer `+0x3D0`, flags `+0x4`, interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While [`fn_806f2920`] reports no flagged rider it decrements `+0x3D0`; on
/// expiry it reloads `(flags >> 20) & 0xFF0` and calls `0x806F2560` and
/// `0x806F25B0`. Otherwise it posts event `0x8082E9F0`.
///
/// # Safety
/// `actor` must be live and the global actor list initialised.
///
/// # Confidence
/// medium - the mask, the calls and the event are literal; the "flagged rider"
/// meaning of `+0x958` is `// inferred:` from this gate.
pub unsafe fn fn_806f2990(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x806F_2920u32), || fn_806f2920(actor)) == 0 {
        let timer = platform::read_i32(actor + 0x3D0) - 1;
        platform::write_i32(actor + 0x3D0, timer);
        if timer < 1 {
            platform::write_u32(
                actor + 0x3D0,
                (platform::read_u32(actor + 4) >> 0x14) & 0xFF0,
            );
            platform::call1(crate::platform::rel(0x806F_2560), actor as u32);
            abi_call1!(crate::platform::rel(0x806F_25B0), actor);
        }
    } else {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E9F0));
    }
}

/// Counts the timer actor's second clock down and then leaves.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2a30` at `0x806F2A30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2a30_FUN_806f2a30.c`
///
/// # Arguments
/// - `actor`: live timer object; timer `+0x3D4`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D4`; on expiry it calls `0x806F2560`, `0x806F25B0` and then
/// posts event `0x8082E9B0`.
///
/// # Safety
/// `actor` must be live and the global actor list initialised.
///
/// # Confidence
/// high - the countdown, the two calls and the event are literal.
pub unsafe fn fn_806f2a30(actor: usize) {
    let timer = platform::read_i32(actor + 0x3D4) - 1;
    platform::write_i32(actor + 0x3D4, timer);
    if timer < 1 {
        platform::call1(crate::platform::rel(0x806F_2560), actor as u32);
        abi_call1!(crate::platform::rel(0x806F_25B0), actor);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E9B0));
    }
}


/// Destroys the timer actor's record array and optionally frees it.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2a90` at `0x806F2A90` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2a90_FUN_806f2a90.c`
///
/// # Arguments
/// - `actor`: object to destroy, or `0`.
/// - `free`: when greater than zero, the storage is released too.
///
/// # Returns
/// `actor`, as the C does.
///
/// # Side effects
/// Destroys the `0x40`-element `0x10`-stride array at `+0x3DC` with the element
/// destructor `0x806F2420`, calls the base teardown `0x800671B0(actor, 0)` and
/// optionally `0x80162920` (operator delete).
///
/// # Safety
/// `actor` must be a live object or `0`; `free` must be `0`/`1` as the caller's
/// allocation state requires.
///
/// # Confidence
/// high - the array parameters, the base call and the delete are literal.
pub unsafe fn fn_806f2a90(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + 0x3DC, crate::platform::rel(0x806F_2420u32), 0x10, 0x40);
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 84: the `0x806F` tail (0x806F2CD0..0x806F9890, and 0x806FC9C0)
// ---------------------------------------------------------------------------
//
// This pass stays inside the mini-game object family of the `0x806F` bucket.
// The behavioural core is the nine-body state machine at
// `0x806F8EE0..0x806F9410`, which drives the `0x398`-byte manager built by
// [`fn_806f8a70`]/[`fn_806f8ad0`]. Shared layout of that class:
//
// * `+0x60` class vtable (`0x80802530`), `+0xA0` the state interface used for
//   event dispatch, `+0x74..+0xA0` four 0x0C-byte per-player records whose
//   first word is a count (stride helpers: [`fn_806f8eb0`]).
// * `+0xDC` state id, `+0xE0` active flag, `+0xE4`/`+0xE8` a compared pair,
//   `+0xEC` and `+0xF0` frame timers.
// * The three state descriptors `0x8082ECB0`/`0x8082ECF0`/`0x8082ED30`
//   registered by [`fn_806f98c0`], and the global `0x8082ED60` that holds the
//   manager's `0x164`-byte state object.

/// Standard registered-state destructor.
///
/// Runs `0x8015F800(state, 0)` and optionally releases the storage through
/// `0x802B9280`. Same shape as [`fn_806f9b40`] and [`fn_806511d0`]; the owning
/// class has no surviving descriptor, so it stays unnamed.
///
/// # Original
/// - Ghidra: `FUN_806F2CD0` at `0x806F2CD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2cd0_FUN_806f2cd0.c`
///
/// # Arguments
/// * `this` - state object, or `0` for a no-op.
/// * `free` - when positive, the storage is released as well.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live state object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - both guards and both callees are literal.
pub unsafe fn fn_806f2cd0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f2df0` at `0x806F2DF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2df0_FUN_806f2df0.c`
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
/// - Ghidra: `FUN_806f2df0` at `0x806F2DF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2df0_FUN_806f2df0.c`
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
pub unsafe fn fn_806f2df0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806f2e20` at `0x806F2E20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2e20_FUN_806f2e20.c`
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
/// - Ghidra: `FUN_806f2e20` at `0x806F2E20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2e20_FUN_806f2e20.c`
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
pub unsafe fn fn_806f2e20(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
