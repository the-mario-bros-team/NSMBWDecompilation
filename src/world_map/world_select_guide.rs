//! `dWorldSelectGuide_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the small screen whose class vtable is `0x80821490`.
///
/// Runs the actor base constructor, installs class vtable `0x80821490`, builds
/// the layout at `+0x70`, and clears the byte at `+0x228`. There is no
/// interface group and no interface wrapper in this body.
///
/// # Original
/// `FUN_807BDD90`, `0x807BDD90`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/807bdd90_FUN_807bdd90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420` and `0x800C8950`; writes `+0x60`, `+0x70` and `+0x228`.
///
/// # Safety
/// `actor` must point to at least `0x229` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - the body is explicit; the class identity is `// unknown:`.
pub unsafe fn fn_807bdd90(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8082_1490));
    abi_call1!(0x800C_8950, actor + 0x70);
    platform::write_u8(actor + 0x228, 0);
    actor
}
