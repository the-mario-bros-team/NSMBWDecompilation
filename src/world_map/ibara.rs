//! `daWmIbara_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the course-tree node's resource, transform and interface members.
///
/// Chains the base constructor `0x800F5FD0`, writes the `-1` id at `+0x184`,
/// installs the `0x8081ABF8` vtable at `+0x60`, initialises the four member
/// blocks at `+0x188`, `+0x1A4`, `+0x1B0` and `+0x1F4`, and finally installs
/// the two `0x807E3E98`/`0x80329578` interface vtables around the `+0x1E8`
/// group.
///
/// # Original
/// - Ghidra: `FUN_8078f500` at `0x8078F5_00` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078f500_FUN_8078f500.c`
///
/// # Arguments
/// * `this` - storage for the whole node object.
///
/// # Returns
/// `this`, as the constructor convention requires.
///
/// # Side effects
/// Initialises every member block listed above and overwrites `+0x1E8` twice.
///
/// # Safety
/// `this` must point to a writable object of at least `0x214` bytes.
///
/// # Confidence
/// high - the two `addi`-built vtable addresses decode to `0x807E3E98`,
/// `0x803295D8` and `0x80329578`, and every store is literal.
pub unsafe fn fn_8078f500(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_i32(this + 0x184, -1);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_ABF8));
    abi_call1!(0x8006_9020, this + 0x188);
    abi_call1!(0x8016_A2F0, this + 0x1A4);
    abi_call1!(0x8016_8D10, this + 0x1B0);
    platform::write_u32(this + 0x1EC, 0);
    platform::write_u32(this + 0x1B0, crate::platform::rel(0x807E_3E98));
    platform::write_u32(this + 0x1E8, 0x8032_95D8);
    platform::write_u32(this + 0x1F0, 0);
    abi_call1!(0x8016_A5E0, this + 0x1F4);
    platform::write_u32(this + 0x210, 0);
    platform::write_u32(this + 0x1E8, 0x8032_9578);
    this
}
