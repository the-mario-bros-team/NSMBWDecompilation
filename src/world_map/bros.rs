//! `daWmBros_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs an actor in place, installing two vtables and two sub-objects.
///
/// Installs vtable `0x8031BF68` at `+0x60`, initialises the object at `+0x184`,
/// replaces the vtable with `0x8081A2A0`, initialises the animation holder at
/// `+0x6E8` and the motion holder at `+0x704`, sets the interface vtable
/// `0x803295D8` at `+0x744` (with two zeroed words at `+0x748`/`+0x74C`),
/// initialises `+0x750`, replaces the interface vtable with `0x80329548`,
/// clears `+0x76C`, and builds one `0x38`-byte element at `+0x770`.
///
/// # Original
/// - Ghidra: `FUN_8078c260` at `0x8078C260` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c260_FUN_8078c260.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the object fields and runs five embedded constructors.
///
/// # Safety
/// `object` must point to a writable object of this class and every called
/// constructor must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; the base constructor
/// `0x800F5FD0` is printed without its `this` argument, which is re-supplied
/// from the call site.
pub unsafe fn fn_8078c260(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, object);
    platform::write_u32(object + 0x60, 0x8031_BF68);
    // unknown: 0x800F6F40 initialises the +0x184 sub-object.
    abi_call1!(0x800F_6F40, object + 0x184);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8081_A2A0));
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
    // unknown: 0x802DC9A0 builds one 0x38-byte element using the element
    // constructor 0x806F0060 and destructor 0x8064B270.
    abi_call5!(0x802D_C9A0, object + 0x770, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    object
}
