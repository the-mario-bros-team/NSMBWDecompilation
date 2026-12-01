//! `daRotBarnar_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Steps the rotating fire cannon's aim angle and latches it at the stop.
///
/// `+0x348` selects a signed step of `+192` or `-192` from the halfword pair at
/// `0x807CD4F0`, which is added to the 16-bit angle at `+0x4A0`. The result is
/// compared against the matching limit (`+16384` or `-16384`) from
/// `0x807CD4F4` through `0x802DE514`; when the step reaches or passes the
/// limit, the angle is clamped and the cannon posts `0x80830958` on its
/// `+0x394` interface.
///
/// # Original
/// - Ghidra: `FUN_8072c330` at `0x8072C330` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c330_FUN_8072c330.c`
///
/// # Arguments
/// * `this` - fire-cannon object; variant byte `+0x348`, angle `+0x4A0`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4A0` and calls virtual slot `+0x18` of `+0x394` with
/// `0x80830958` when the clamp triggers.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// medium - the step and limit tables and the two `0x802DE514` keys are read
/// literally; that helper's exact transform is `// inferred:` from the
/// compare-then-clamp shape used by [`fn_806eae50`].
pub unsafe fn fn_8072c330(this: usize) {
    let index = (platform::read_u8(this + 0x348) as usize) * 2;
    let limit = platform::read_u16(crate::platform::rel(0x807C_D4F4) + index) as i16;
    let step = platform::read_u16(crate::platform::rel(0x807C_D4F0) + index) as i16;

    let next = (platform::read_u16(this + 0x4A0) as i16).wrapping_add(step);
    platform::write_u16(this + 0x4A0, next as u16);

    let limit_key = abi_call1!(0x802D_E514, limit as i32 as u32);
    let next_key = abi_call1!(0x802D_E514, next as i32 as u32);
    if limit_key <= next_key {
        platform::write_u16(this + 0x4A0, limit as u16);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0958));
    }
}


/// Runs the `0x8072BC40` and `0x8072C200` refreshes in order.
///
/// # Original
/// - Ghidra: `FUN_8072c500` at `0x8072C500` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c500_FUN_8072c500.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8072BC40(this)` then `0x8072C200(this)`.
///
/// # Safety
/// `this` must be valid for both callees.
///
/// # Confidence
/// high - both direct calls and the repeated `mr r3,r31` are literal.
pub unsafe fn fn_8072c500(this: usize) {
    abi_call1!(crate::platform::rel(0x8072_BC40), this);
    abi_call1!(crate::platform::rel(0x8072_C200), this);
}

/// Destroys a `game::bases` object and optionally frees it.
///
/// Fourth copy of the 88-byte registered-destructor body. Behaviour matches
/// [`fn_80722560`].
///
/// # Original
/// - Ghidra: `FUN_8072c830` at `0x8072C830` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8072c830_FUN_8072c830.c`
///
/// # Arguments
/// * `this` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - raw words match `0x80722560` exactly apart from the branch offsets.
pub unsafe fn fn_8072c830(this: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8072c950` at `0x8072C950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c950_FUN_8072c950.c`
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
/// - Ghidra: `FUN_8072c950` at `0x8072C950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c950_FUN_8072c950.c`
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
pub unsafe fn fn_8072c950(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8072c980` at `0x8072C980` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c980_FUN_8072c980.c`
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
/// - Ghidra: `FUN_8072c980` at `0x8072C980` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c980_FUN_8072c980.c`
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
pub unsafe fn fn_8072c980(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
