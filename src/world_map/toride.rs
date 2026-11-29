//! `daWmToride_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the `cobToride` (fortress door) course object in caller storage.
///
/// # Original
/// - Ghidra: `FUN_807848c0` at `0x807848C0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807848c0_FUN_807848c0.c`
///
/// # Arguments
/// * `actor` - writable `cobToride` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x80818B58`, creates four
/// `0x38`-byte animation slots at `+0x1B4`, writes the intermediate interface
/// vtable `0x803295D8` at `+0x294` and then replaces it with `0x807FEF40`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal; the two-step `+0x294` vtable
/// write is preserved.
pub unsafe fn fn_807848c0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8B58));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        4
    );
    platform::write_u32(actor + 0x298, 0);
    platform::write_u32(actor + 0x294, 0x8032_95D8);
    platform::write_u32(actor + 0x29C, 0);
    abi_call1!(0x8016_A5E0, actor + 0x2A0);
    platform::write_u32(actor + 0x294, crate::platform::rel(0x807F_EF40));
    actor
}
