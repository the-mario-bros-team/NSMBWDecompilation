//! `daWmTeresa_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// `cobHatenaSwitch` constructor: installs the two vtables and four adapters.
///
/// # Original
/// - Ghidra: `FUN_80782b20` at `0x80782B20` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782b20_FUN_80782b20.c`
///
/// # Arguments
/// * `this` - freshly allocated `cobHatenaSwitch` storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800F5FD0(this)`, stores vtables `0x80818908` at `+0x60` and
/// `0x80818978` at `+0x188`, links `+0x18C` back to `this`, clears `+0x1AC`,
/// and constructs the `0x40`/`0x38`/`0x2C`/`0x2C`-byte adapters at `+0x1B0`,
/// `+0x270`, `+0x318` and `+0x39C` through `0x802DC9A0`.
///
/// # Safety
/// `this` must be writable for at least `0x3C8` bytes.
///
/// # Confidence
/// medium - every offset, size, count and callback address is literal;
/// `0x800F5FD0` loses its `this` in the export, reconstructed as in the other
/// constructors of this file.
pub unsafe fn fn_80782b20(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_8908));
    platform::write_u32(this + 0x188, crate::platform::rel(0x8081_8978));
    platform::write_u32(this + 0x18C, this as u32);
    abi_call2!(0x8006_9020, this + 0x190, crate::platform::rel(0x8081_8978u32));
    platform::write_u32(this + 0x1AC, 0);
    abi_call5!(
        0x802D_C9A0,
        this + 0x1B0,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        3
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x270,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        3
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x318,
        crate::platform::rel(0x806F_3080u32),
        0x8016_5E70,
        0x2C,
        3
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x39C,
        crate::platform::rel(0x806C_9590u32),
        0x8016_6A70,
        0x2C,
        3
    );
    this
}
