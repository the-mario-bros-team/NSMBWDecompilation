//! `daTopBGForCastleLudwig_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `0xAA0`-byte `W7_shiroboss_bg` object in place.
///
/// Installs vtable `0x8080FF80` at `+0x60`, starts the accessor at `+0x524`,
/// the model at `+0x544`, a four-element `0x5C`-stride controller array at
/// `+0x584` and a four-element `0xE4`-stride array at `+0x6F4`.
///
/// # Original
/// - Ghidra: `FUN_807429C0` at `0x807429C0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807429c0_FUN_807429c0.c`
///
/// # Arguments
/// - `actor`: zeroed object of at least `0xAA0` bytes.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls the base constructor `0x80094E80` (its `this` is dropped by Ghidra),
/// `0x80069020`, `0x80169CD0` and twice `0x802DC9A0`.
///
/// # Safety
/// `actor` must be a zeroed object of at least `0xAA0` bytes.
///
/// # Confidence
/// high - vtable, offsets and both array descriptors are literal;
/// `0x802DC9A0` is `// inferred:` to be the Metrowerks `__construct_array`
/// helper from its `(ptr, ctor, dtor, size, count)` shape, the same reading
/// already used by [`fn_806f52b0`].
pub unsafe fn fn_807429c0(actor: usize) -> usize {
    platform::call1(0x8009_4E80, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8080_FF80));
    abi_call1!(0x8006_9020, actor + 0x524);
    platform::write_u32(actor + 0x540, 0);
    abi_call1!(0x8016_9CD0, actor + 0x544);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x584,
        0x800D_B450,
        crate::platform::rel(0x8069_48F0u32),
        0x5C,
        4
    );
    abi_call5!(
        0x802D_C9A0,
        actor + 0x6F4,
        0x8007_F7A0,
        0x8007_F810,
        0xE4,
        4
    );
    actor
}
