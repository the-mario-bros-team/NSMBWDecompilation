//! `daWmPakkunHead_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the vine/ivy actor (`cobTsuta`) in caller-provided storage.
///
/// Installs the class vtable `0x8081B5D8` at `+0x60` after writing `-1` to
/// `+0x184`, initialises the `+0x18C` render block, clears
/// `+0x1A8`, initialises the two motion holders `+0x1AC`/`+0x1EC`, builds three
/// 0x38-byte elements at `+0x22C`, installs the `0x803295D8`/`&0x807FEF40`
/// interface at `+0x2D4` and `0x803295D8`/`0x80329578` at `+0x2FC`, clears
/// `+0x324`, and installs the third vtable `0x8081B650` with a back-pointer at
/// `+0x348`/`+0x34C`.
///
/// # Original
/// - Ghidra: `FUN_80793d60` at `0x80793D60` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793d60_FUN_80793d60.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes four vtable groups and runs six embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store and call is literal; `0x800F5FD0` is printed without
/// its `this` argument and `+0x348` is a second vtable installed last.
pub unsafe fn fn_80793d60(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, object);
    platform::write_u32(object + 0x184, 0xFFFF_FFFF);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8081_B5D8));
    // unknown: 0x80069020 initialises the +0x18C render block.
    abi_call1!(0x8006_9020, object + 0x18C);
    platform::write_u32(object + 0x1A8, 0);
    abi_call1!(0x8016_9CD0, object + 0x1AC);
    abi_call1!(0x8016_9CD0, object + 0x1EC);
    abi_call5!(0x802D_C9A0, object + 0x22C, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 3);
    platform::write_u32(object + 0x2D8, 0);
    platform::write_u32(object + 0x2D4, 0x8032_95D8);
    platform::write_u32(object + 0x2DC, 0);
    abi_call1!(0x8016_A5E0, object + 0x2E0);
    platform::write_u32(object + 0x2FC, 0x8032_95D8);
    platform::write_u32(object + 0x2D4, crate::platform::rel(0x807F_EF40));
    platform::write_u32(object + 0x300, 0);
    platform::write_u32(object + 0x304, 0);
    abi_call1!(0x8016_A5E0, object + 0x308);
    platform::write_u32(object + 0x2FC, 0x8032_9578);
    platform::write_u32(object + 0x324, 0);
    platform::write_u32(object + 0x348, crate::platform::rel(0x8081_B650));
    platform::write_u32(object + 0x34C, object as u32);
    object
}
