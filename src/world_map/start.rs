//! `daWmStart_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the object whose vtable slot `+0x60` is `0x808180B8`.
///
/// # Original
/// - Ghidra: `FUN_8077a110` at `0x8077A110` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077a110_FUN_8077a110.c`
///
/// # Arguments
/// * `this` - freshly allocated object, writable for at least `0x204` bytes.
///
/// # Returns
/// `this`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, writes kill id `-1` at
/// `+0x184` and vtable `0x808180B8` at `+0x60`, constructs the `+0x18C`,
/// `+0x1AC` and `+0x1C4` sub-objects, and installs `0x803295D8` then
/// `0x80329548` at `+0x1B8`.
///
/// # Safety
/// `this` must be writable for at least `0x204` bytes.
///
/// # Confidence
/// high - the constructor chain, both vtables and every field offset are literal;
/// `0x800F5FD0` loses its `this` in the export, as in the other constructors in
/// this file.
pub unsafe fn fn_8077a110(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x184, 0xFFFF_FFFF);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_80B8));
    abi_call1!(0x8006_9020, this + 0x18C);
    platform::write_u32(this + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, this + 0x1AC);
    platform::write_u32(this + 0x1BC, 0);
    platform::write_u32(this + 0x1B8, 0x8032_95D8);
    platform::write_u32(this + 0x1C0, 0);
    abi_call1!(0x8016_A5E0, this + 0x1C4);
    platform::write_u32(this + 0x1E0, 0);
    platform::write_u32(this + 0x1B8, 0x8032_9548);
    platform::write_u8(this + 0x200, 0);
    this
}
