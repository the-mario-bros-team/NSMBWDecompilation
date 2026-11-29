//! `daWmBoard_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the shared `0x8075C2xx` course-object base.
///
/// The same constructor skeleton as [`fn_8076b3f0`] with a different class
/// vtable and a shifted instance layout: the resource block sits at `+0x18C`,
/// the first managed array at `+0x1AC` and the second at `+0x1C4`, and the
/// interface word at `+0x1B8` is written twice (`0x803295D8` then
/// `0x80329578`) with the array field `+0x1BC`/`+0x1C0`/`+0x1E0` cleared
/// between the two constructor calls.
///
/// # Original
/// - Ghidra: `FUN_8075c320` at `0x8075C320` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c320_FUN_8075c320.c`
/// - Raw words: `bl 0x800F5FD0`; `li r0,-1` + `stw r0,0x184(r30)`;
///   `lis/addi 0x80814668` + `stw r4,0x60(r30)`; `bl 0x80069020(+0x18C)`;
///   `stw r31,0x1A8`; `bl 0x8016A2F0(+0x1AC)`; `stw 0,0x1BC`;
///   `lis/addi 0x803295D8` + `stw 0x1B8`; `stw 0,0x1C0`;
///   `bl 0x8016A5E0(+0x1C4)`; `stw 0,0x1E0`;
///   `lis/addi 0x80329578` + `stw 0x1B8`; `mr r3,r30`.
///
/// # Arguments
/// * `this` - writable storage for the new object.
///
/// # Returns
/// `this`, from the trailing `mr r3,r30`.
///
/// # Side effects
/// Runs the `0x800F5FD0` base constructor, installs vtable `0x8081_4668`,
/// initialises the resource block `+0x18C` and the two arrays `+0x1AC` /
/// `+0x1C4`, and writes the `+0x184` handle, the `+0x1A8` word and the
/// `+0x1B8` interface vtable.
///
/// # Safety
/// `this` must be writable storage for the whole object.
///
/// # Confidence
/// high - every constructor call, vtable word and displacement is literal, and
/// the shape is byte-for-byte the sibling [`fn_8076b3f0`] shifted by `+4`.
pub unsafe fn fn_8075c320(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x184, 0xFFFF_FFFF);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_4668));
    abi_call1!(0x8006_9020, this + 0x18C);
    platform::write_u32(this + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, this + 0x1AC);
    platform::write_u32(this + 0x1BC, 0);
    platform::write_u32(this + 0x1B8, 0x8032_95D8);
    platform::write_u32(this + 0x1C0, 0);
    abi_call1!(0x8016_A5E0, this + 0x1C4);
    platform::write_u32(this + 0x1E0, 0);
    platform::write_u32(this + 0x1B8, 0x8032_9578);
    this
}
