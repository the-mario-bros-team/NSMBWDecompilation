//! `daWmKuribo_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the Goomba actor's animation rig in caller-provided storage.
///
/// Installs the base vtable `0x8031BF68` at `+0x60`, initialises `+0x184`,
/// replaces the vtable with `0x8081B170`, initialises the `+0x6E8` holder and
/// the `+0x704` motion holder, sets the interface vtable pair `0x803295D8` /
/// `0x80329548` around `+0x744`, and builds one 0x38-byte element at `+0x770`.
///
/// # Original
/// - Ghidra: `FUN_80791e60` at `0x80791E60` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80791e60_FUN_80791e60.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the vtable/field layout and runs five embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store and call is literal; `0x800F5FD0` and `0x800F6F40`
/// are printed without their `this` argument, which is re-supplied.
pub unsafe fn fn_80791e60(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, object);
    platform::write_u32(object + 0x60, 0x8031_BF68);
    abi_call1!(0x800F_6F40, object + 0x184);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8081_B170));
    // unknown: 0x80069020 initialises the +0x6E8 animation holder.
    abi_call1!(0x8006_9020, object + 0x6E8);
    // unknown: 0x80169CD0 initialises the +0x704 motion holder.
    abi_call1!(0x8016_9CD0, object + 0x704);
    platform::write_u32(object + 0x744, 0x8032_95D8);
    platform::write_u32(object + 0x748, 0);
    platform::write_u32(object + 0x74C, 0);
    // unknown: 0x8016A5E0 initialises the +0x750 interface object.
    abi_call1!(0x8016_A5E0, object + 0x750);
    platform::write_u32(object + 0x744, 0x8032_9548);
    platform::write_u32(object + 0x76C, 0);
    abi_call5!(0x802D_C9A0, object + 0x770, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    object
}
