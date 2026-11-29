//! `daWmDokanRoute_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the two-array variant of the course actor.
///
/// # Original
/// - Ghidra: `FUN_807626A0` at `0x807626A0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807626a0_FUN_807626a0.c`
///
/// # Arguments
/// - `actor`: storage for the object; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x80815560` at `+0x60`,
/// initialises the holder `+0x18C`, the part `+0x1AC` and the two inline arrays
/// at `+0x1EC` (`0x38` bytes, `0x806F0060`/`0x8064B270`) and `+0x224`
/// (`0x2C` bytes, `0x806F3010`/`0x801676A0`).
///
/// # Safety
/// `actor` must point to at least `0x250` writable bytes.
///
/// # Confidence
/// high - both array descriptors and every store are literal.
pub unsafe fn fn_807626a0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_5560));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1AC);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1EC,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    abi_call5!(
        0x802D_C9A0,
        actor + 0x224,
        crate::platform::rel(0x806F_3010u32),
        0x8016_76A0,
        0x2C,
        1
    );
    actor
}
