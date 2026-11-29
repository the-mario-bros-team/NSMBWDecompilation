//! `daWmHanachan_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `0xDE8`-byte object: base, five array blocks and the
/// `0x807E3E98` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80764550` at `0x80764550` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764550_FUN_80764550.c`
///
/// # Arguments
/// * `this` - storage to construct in place.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x800F5FD0` and `0x80169CD0`, installs vtable `0x80815A48` at
/// `+0x60` and `0x807E3E98` at `+0x3CC`, and builds the array blocks at
/// `+0x1A8`, `+0x2A8`, `+0x404`, `+0x484` and `+0xDE8` through `0x802DC9A0`.
///
/// # Safety
/// `this` must point to `0xDE8` writable bytes and all constructors must be
/// available.
///
/// # Confidence
/// high - every call address, element size and element count is explicit.
pub unsafe fn fn_80764550(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_5A48));
    abi_call1!(0x8006_9020, this + 0x188);
    platform::write_u32(this + 0x1A4, 0);
    abi_call5!(
        0x802D_C9A0,
        this + 0x1A8,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        4
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x2A8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        4
    );
    platform::write_u32(this + 0x388, 0);
    abi_call1!(0x8016_9CD0, this + 0x38C);
    abi_call1!(0x8016_8D10, this + 0x3CC);
    platform::write_u32(this + 0x3CC, crate::platform::rel(0x807E_3E98));
    abi_call5!(
        0x802D_C9A0,
        this + 0x404,
        0x8016_A2F0,
        0x8016_A340,
        0x0C,
        5
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x484,
        crate::platform::rel(0x8060_1E60u32),
        crate::platform::rel(0x8060_1CD0u32),
        0x0C,
        200
    );
    platform::write_u32(this + 0xDE4, 0);
    abi_call5!(
        0x802D_C9A0,
        this + 0xDE8,
        crate::platform::rel(0x8076_4680u32),
        crate::platform::rel(0x8076_4690u32),
        0x38,
        5
    );
    this
}
