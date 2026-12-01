//! `daLudwigFire_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// In-place constructor for one node of the `daLineTrain_c` family.
///
/// Runs `0x80064110`, installs vtable `0x807FE7E0` and clears the eleven words
/// `+0x394..+0x3BC`.
///
/// # Original
/// - Ghidra: `FUN_806eebc0` at `0x806eebc0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eebc0_FUN_806eebc0.c`
///
/// # Arguments
/// * `this` - writable object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable and the cleared word range.
///
/// # Safety
/// `this` must be at least 0x3C0 bytes and the base constructor callable.
///
/// # Confidence
/// medium - the vtable and the cleared range are literal; the class identity is
/// `// inferred:` from the adjacent `daLineTrain_c` bodies.
pub unsafe fn fn_806eebc0(this: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x80064110.
    abi_call1!(0x8006_4110, this);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_E7E0));
    let mut offset = 0x394;
    while offset <= 0x3BC {
        platform::write_u32(this + offset, 0);
        offset += 4;
    }
    this
}
