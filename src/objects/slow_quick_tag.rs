//! `daSlowQuickTag_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Constructs an unnamed `0x398`-byte object with class table `0x8080E64C`.
///
/// # Original
/// - Ghidra: `FUN_8073ab90` at `0x8073ab90` (76 bytes)
/// - Symbol: `daSlowQuickTag_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ab90_FUN_8073ab90.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x398` bytes through `0x801628C0`, runs the base constructor
/// `0x80064110`, and stores the class table at `+0x60`.
///
/// # Safety
/// The heap and `0x80064110` must be ready.
///
/// # Confidence
/// medium - the size, the table address and both calls are literal; the class
/// identity is `// unknown:` and Ghidra prints `0x80064110` without its `this`
/// argument, which is `// observed:` and restored here.
pub unsafe fn class_init_8073ab90() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_E64C));
    }
    object
}
