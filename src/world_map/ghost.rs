//! `daWmGhost_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the three-array course-object base at `0x80763740`.
///
/// The `0x8076D3B0` constructor template with a wider instance: the animation
/// object at `+0x1A8` is followed by a `0x38`-stride array of six elements at
/// `+0x1B4`, a `0xC`-stride array of three elements at `+0x304` whose
/// constructor/destructor pair is `0x8016A2F0`/`0x8016A340`, and a second
/// `0x38`-stride array of three elements at `+0x328`.
///
/// # Original
/// - Ghidra: `FUN_80763740` at `0x80763740` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80763740_FUN_80763740.c`
/// - Raw words: `bl 0x800F5FD0`; `li r0,-1` + `stw r0,0x184(r29)`;
///   `lis/addi 0x80815778` + `stw r4,0x60(r29)`; `bl 0x80069020(+0x18C)`;
///   `bl 0x8016A2F0(+0x1A8)`; `bl 0x802DC9A0(+0x1B4, 0x806F0060,
///   0x8064B270, 0x38, 6)`; `bl 0x802DC9A0(+0x304, 0x8016A2F0,
///   0x8016A340, 0xC, 3)`; `bl 0x802DC9A0(+0x328, 0x806F0060, 0x8064B270,
///   0x38, 3)`; `mr r3,r29`.
///
/// # Arguments
/// * `this` - writable storage for the new object.
///
/// # Returns
/// `this`, from the trailing `mr r3,r29`.
///
/// # Side effects
/// Runs the `0x800F5FD0` base constructor, installs vtable `0x8081_5778`,
/// initialises `+0x18C`, `+0x1A8` and the three array descriptors, and writes
/// the `+0x184` handle.
///
/// # Safety
/// `this` must be writable storage for the whole object.
///
/// # Confidence
/// high - each `0x802DC9A0` call carries its element size and count as literal
/// immediates, and the strides match the array fields in [`fn_8076d3b0`].
pub unsafe fn fn_80763740(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x184, 0xFFFF_FFFF);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_5778));
    abi_call1!(0x8006_9020, this + 0x18C);
    abi_call1!(0x8016_A2F0, this + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        this + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x304,
        0x8016_A2F0,
        0x8016_A340,
        0xC,
        3
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x328,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        3
    );
    this
}
