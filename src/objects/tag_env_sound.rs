//! `daTagEnvSound_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Constructs a `daStrongBox_c` treasure box (`0x548` bytes).
///
/// Runs the `0x80094E80` base constructor (a variant of the usual
/// `0x80066FC0`), installs the class vtable `0x8080F348` at `+0x60`, and
/// initialises the `0x80069020` sub-object at `+0x524`.
///
/// # Original
/// `FUN_8073ED10`, `0x8073ED10`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073ed10_FUN_8073ed10.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls the base and sub-object constructors.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daStrongBox_c` state table.
pub unsafe fn class_init_8073ed10() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x548) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_F348));
        abi_call1!(0x8006_9020, actor + 0x524);
    }
    actor
}
