//! `daWakiTobiPuku_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the `+0x3D4` countdown and, when it expires, counts overlapping players
/// before advancing the `+0x3D8` chain.
///
/// # Original
/// - Ghidra: `FUN_8074dd30` at `0x8074DD30` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074dd30_FUN_8074dd30.c`
///
/// # Arguments
/// * `this` - owning actor; timer `+0x3D4`, chain index `+0x3D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D4` (when non-zero) and returns while it stays non-zero. At
/// zero it scans four `0x8005F900` slots with `fn_8074da00`; if any overlaps,
/// `fn_8074dad0` accepts, and the `0x80429D48` byte at `+0xBCA` is clear, it
/// calls `fn_8074dba0`, increments `+0x3D8`, and re-arms `+0x3D4` to `0x50`
/// (`0xB4` with `+0x3D8` reset to `0` once the chain reaches five).
///
/// # Safety
/// `this` must be live and the player slots valid.
///
/// # Confidence
/// high - the countdown, the four-slot scan, the `0x80429D48 + 0xBCA` gate and
/// the `0x50`/`0xB4`/`5` literals are all in the raw words. The export's 64-bit
/// `uVar5` return from `fn_8074da00` is the decompiler mis-typing a plain `r3`
/// word (the body returns `0`/`1`).
pub unsafe fn fn_8074dd30(this: usize) {
    let timer = platform::read_i32(this + 0x3D4);
    if timer != 0 {
        platform::write_i32(this + 0x3D4, timer - 1);
    }
    if platform::read_i32(this + 0x3D4) != 0 {
        return;
    }

    let mut hit = false;
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 && platform::in_frame(crate::platform::rel(0x8074_DA00u32), || fn_8074da00(this, player)) != 0 {
            hit = true;
        }
    }
    if !hit {
        return;
    }
    if platform::in_frame(crate::platform::rel(0x8074_DAD0u32), || fn_8074dad0(this)) == 0 {
        return;
    }
    if platform::read_u8(platform::read_u32(0x8042_9D48) as usize + 0xBCA) != 0 {
        return;
    }

    platform::in_frame(crate::platform::rel(0x8074_DBA0u32), || fn_8074dba0(this));
    let count = platform::read_i32(this + 0x3D8) + 1;
    platform::write_i32(this + 0x3D8, count);
    if count < 5 {
        platform::write_i32(this + 0x3D4, 0x50);
    } else {
        platform::write_i32(this + 0x3D8, 0);
        platform::write_i32(this + 0x3D4, 0xB4);
    }
}


/// Twin of [`fn_8074bf30`] (separate REL entry).
///
/// # Original
/// - Ghidra: `FUN_8074dfa0` at `0x8074DFA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074dfa0_FUN_8074dfa0.c`
///
/// # Arguments
/// Same as [`fn_8074bf30`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`fn_8074bf30`].
///
/// # Safety
/// Same as [`fn_8074bf30`].
///
/// # Confidence
/// high - same instruction sequence as [`fn_8074bf30`] with only the branch
/// displacements differing.
pub unsafe fn fn_8074dfa0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8074e0c0` at `0x8074E0C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0c0_FUN_8074e0c0.c`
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
/// - Ghidra: `FUN_8074e0c0` at `0x8074E0C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0c0_FUN_8074e0c0.c`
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
pub unsafe fn fn_8074e0c0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074e0f0` at `0x8074E0F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0f0_FUN_8074e0f0.c`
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
/// - Ghidra: `FUN_8074e0f0` at `0x8074E0F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0f0_FUN_8074e0f0.c`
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
pub unsafe fn fn_8074e0f0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
