//! `daObjCenter_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates and constructs the anonymous `0x3A0`-byte class.
///
/// # Original
/// - Ghidra: `FUN_80706d50` at `0x80706D50` (76 bytes)
/// - Symbol: `daObjCenter_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706d50_FUN_80706d50.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x3A0` bytes with `0x801628C0`, runs the base constructor
/// `0x80064110` on them and stores vtable `0x8080_481C` at `+0x60`.
///
/// # Safety
/// The allocator and constructor must be callable; the vtable address must be
/// mapped at run time.
///
/// # Confidence
/// high - the `li r3,0x3A0` size, the allocator, the constructor call and the
/// `+0x60` vtable store are literal. The class identity behind `0x8080_481C`
/// is `// unknown:`.
pub unsafe fn class_init_80706d50() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3A0) as usize;
    if object != 0 {
        // observed: Ghidra loses the `this` argument to 0x80064110; the raw
        // words still leave r3 holding the fresh allocation at the `bl`.
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_481C));
    }
    object
}
