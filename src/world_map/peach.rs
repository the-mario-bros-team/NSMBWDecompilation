//! `daWmPeach_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a course-side actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80776750` at `0x80776750` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776750_FUN_80776750.c`
///
/// # Arguments
/// * `actor` - writable actor storage, at least `0x21C` bytes.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, stores vtable
/// `0x808174B8` at `+0x60`, initialises the `+0x184` resource object, clears
/// `+0x1A0`, initialises the `+0x1A4` motion object and builds the two-slot
/// `0x38`-byte array at `+0x1E4` with constructor `0x806F0060` and destructor
/// `0x8064B270`.
///
/// # Safety
/// `actor` must be zeroed, aligned and large enough for the whole object.
///
/// # Confidence
/// high - the vtable, every offset and the five `0x802DC9A0` arguments are
/// literal. The `r4` descriptor is still live at the `0x80069020` call, so it
/// is forwarded exactly as the sibling constructor [`fn_807760b0`] does.
pub unsafe fn fn_80776750(actor: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor; Ghidra loses
    // its `this` argument, so the actor is passed explicitly.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_74B8));
    abi_call2!(0x8006_9020, actor + 0x184, crate::platform::rel(0x8081_74B8u32));
    platform::write_u32(actor + 0x1A0, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1A4);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    actor
}
