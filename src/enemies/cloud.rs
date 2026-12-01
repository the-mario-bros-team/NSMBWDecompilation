//! `daEnCloud_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `daEnCliffChikuwa_c` actor (size `0x9A60`).
///
/// Observed layout: class vtable `0x80B3E878` at `+0x060`; the usual
/// `+0x524` sub-object; a zero `+0x540`; an owner object at `+0x544`
/// initialised by `0x8016A010` and then given vtable `0x80B3EAF8`. Six
/// fixed-capacity containers follow, all with 500 slots:
///
/// | offset | element size | constructor | destructor |
/// |---|---:|---|---|
/// | `+0x5B0` | `8` | `0x80A2FC30` | `0x80A00240` |
/// | `+0x1D20` | `4` | `0x80A2FC40` | `0x80A22AE0` |
/// | `+0x24F0` | `4` | `0x80A2FC40` | `0x80A22AE0` |
/// | `+0x4430` | `0x0C` | `0x80A2FC50` | `0x80A00200` |
/// | `+0x5BA0` | `0x0C` | `0x80A2FC50` | `0x80A00200` |
/// | `+0x82DC` | `0x0C` | `0x80A2FC50` | `0x80A00200` |
///
/// The last store clears the word at `+0x9A4C`.
///
/// # Original
/// - Ghidra: `FUN_80a39de0` at `0x80A39DE0` (308 bytes)
/// - Extent: `0x80A39DE0..0x80A39F14` (308 bytes), closing `blr` at `0x80A39F10`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39de0_FUN_80a39de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates roughly 39 KiB of heap memory and builds six containers.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; all six constructor and
/// destructor words must be valid in the original image.
///
/// # Confidence
/// high - allocation size, container arguments and offsets are explicit; the
/// class label comes from the adjacent `daEnCliffChikuwa_c` state table.
pub unsafe fn alloc_cliff_chikuwa_actor() {
    let base = call1(FN_801628C0, 0x9A60) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_E878));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_8016A010, (base + 0x544) as u32);
        platform::write_u32(base + 0x544, crate::platform::rel(0x80B3_EAF8));
        call5(
            FN_802DC9A0,
            (base + 0x5B0) as u32,
            crate::platform::rel(0x80A2_FC30),
            crate::platform::rel(0x80A0_0240),
            8,
            500,
        );
        call5(
            FN_802DC9A0,
            (base + 0x1D20) as u32,
            crate::platform::rel(0x80A2_FC40),
            crate::platform::rel(0x80A2_2AE0),
            4,
            500,
        );
        call5(
            FN_802DC9A0,
            (base + 0x24F0) as u32,
            crate::platform::rel(0x80A2_FC40),
            crate::platform::rel(0x80A2_2AE0),
            4,
            500,
        );
        call5(
            FN_802DC9A0,
            (base + 0x4430) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            500,
        );
        call5(
            FN_802DC9A0,
            (base + 0x5BA0) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            500,
        );
        call5(
            FN_802DC9A0,
            (base + 0x82DC) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            500,
        );
        platform::write_u32(base + 0x9A4C, 0);
    }
}
