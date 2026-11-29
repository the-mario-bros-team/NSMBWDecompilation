//! `daWmJugem_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the cloud-platform actor's animation rig in caller-provided storage.
///
/// Installs the `character_SV` base vtable `0x8031BF68` at `+0x60`, initialises
/// the `+0x184` sub-object, replaces the vtable with the class table
/// `0x8081ADB0`, initialises the `+0x6E8` animation holder, builds the two
/// 0x38-byte single-element arrays at `+0x704`/`+0x7BC` and the two pane
/// holders at `+0x73C`/`+0x77C`, and copies the word `0x807CFE38` to `+0x7FC`.
///
/// # Original
/// - Ghidra: `FUN_80790470` at `0x80790470` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80790470_FUN_80790470.c`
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
/// `object` must point to writable storage of this class and every called
/// constructor must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; the base constructor `0x800F5FD0`
/// is printed without its `this` argument, which is re-supplied from the call
/// site, and the role of `+0x7FC` is unknown.
pub unsafe fn fn_80790470(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, object);
    platform::write_u32(object + 0x60, 0x8031_BF68);
    // unknown: 0x800F6F40 initialises the +0x184 sub-object.
    abi_call1!(0x800F_6F40, object + 0x184);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8081_ADB0));
    // unknown: 0x80069020 initialises the +0x6E8 animation holder.
    abi_call1!(0x8006_9020, object + 0x6E8);
    // unknown: 0x802DC9A0 builds one 0x38-byte element at +0x704.
    abi_call5!(0x802D_C9A0, object + 0x704, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    // unknown: 0x80169CD0 initialises the +0x73C pane holder.
    abi_call1!(0x8016_9CD0, object + 0x73C);
    // unknown: 0x80169CD0 initialises the +0x77C pane holder.
    abi_call1!(0x80169CD0, object + 0x77C);
    abi_call5!(0x802D_C9A0, object + 0x7BC, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    // unknown: 0x807CFE38 is copied verbatim; float or handle not provable.
    platform::write_u32(object + 0x7FC, platform::read_u32(crate::platform::rel(0x807C_FE38)));
    object
}
