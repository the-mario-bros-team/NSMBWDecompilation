//! `daWmDancePakkun_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 114, group 2: the `pakkun` course actor (0x80761A60..0x80762B30)
//
// A piranha-plant prop that loads `g3d/pakkun.brres` into two part adapters
// (`+0x1AC` size `0x224` and `+0x1EC` size `0x20`) and drives them from three
// `0x38`-byte animation records at `+0x22C`. The constructor is
// [`fn_80761a60`], the loader [`fn_80761eb0`], and the per-frame body
// [`fn_80762890`]. The class name is inferred from the model string; the
// layout is literal.
// ---------------------------------------------------------------------------

/// Constructs the `pakkun` course actor.
///
/// # Original
/// - Ghidra: `FUN_80761A60` at `0x80761A60` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80761a60_FUN_80761a60.c`
///
/// # Arguments
/// - `plant`: storage for the actor; the caller allocates it.
///
/// # Returns
/// `plant`.
///
/// # Side effects
/// Runs the base constructor, installs the class vtable `0x80815248` at
/// `+0x60`, initialises the holder `+0x18C`, clears `+0x1A8`, constructs the two
/// part adapters `+0x1AC`/`+0x1EC`, the `0x38`-byte animation array `+0x22C`,
/// and the two NW4R transform nodes `+0x270`/`+0x298` with the shared vtable
/// word `0x803295D8` then the REL vtable `0x807FEF40`/`0x80329578`.
///
/// # Safety
/// `plant` must point to at least `0x2B8` writable bytes.
///
/// # Confidence
/// high - every vtable word, call and offset is literal.
pub unsafe fn fn_80761a60(plant: usize) -> usize {
    abi_call1!(0x800F_5FD0, plant);
    platform::write_u32(plant + 0x184, 0xFFFF_FFFF);
    platform::write_u32(plant + 0x60, crate::platform::rel(0x8081_5248));
    abi_call1!(0x8006_9020, plant + 0x18C);
    platform::write_u32(plant + 0x1A8, 0);
    abi_call1!(0x8016_9CD0, plant + 0x1AC);
    abi_call1!(0x8016_9CD0, plant + 0x1EC);
    // unknown: 0x802DC9A0 builds the inline array at +0x22C: one 0x38-byte
    // element constructed by 0x806F0060 and destroyed by 0x8064B270.
    abi_call5!(
        0x802D_C9A0,
        plant + 0x22C,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    platform::write_u32(plant + 0x268, 0);
    platform::write_u32(plant + 0x264, 0x8032_95D8);
    platform::write_u32(plant + 0x26C, 0);
    abi_call1!(0x8016_A5E0, plant + 0x270);
    platform::write_u32(plant + 0x28C, 0x8032_95D8);
    platform::write_u32(plant + 0x264, crate::platform::rel(0x807F_EF40));
    platform::write_u32(plant + 0x290, 0);
    platform::write_u32(plant + 0x294, 0);
    abi_call1!(0x8016_A5E0, plant + 0x298);
    platform::write_u32(plant + 0x2B4, 0);
    platform::write_u32(plant + 0x28C, 0x8032_9578);
    plant
}
