//! `daWmBubble_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `character_SV` bubble actor in caller-provided storage.
///
/// Runs the shared base constructor `0x800F5FD0`, installs vtable `0x80814A40`
/// and the `+0x188` interface block (vtable `0x80814AB0`, self-pointer at
/// `+0x18C`), then creates four inline arrays with `0x802DC9A0`: three
/// 0x40-byte surface blocks at `+0x1AC`, three 0x38-byte material blocks at
/// `+0x26C`, three 0x2C-byte animation blocks at `+0x314` and ten 0x7C-byte
/// bubble records at `+0x3B8`.
///
/// # Original
/// - Ghidra: `FUN_8075cb90` at `0x8075cb90` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075cb90_FUN_8075cb90.c`
///
/// # Arguments
/// * `actor` - writable storage for the whole actor.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Writes both vtables, runs `0x80069020` on the render block at `+0x190`, the
/// four array constructions and the state byte `+0x3AC = 0`.
///
/// # Safety
/// `actor` must point to at least `0x8A0` writable bytes and the render/scene
/// globals used by the base constructor must be initialised.
///
/// # Confidence
/// high - every vtable, stride and element count is literal; the `0x80169CD0`
/// / `0x806F0060` / `0x806F3010` callbacks are recorded by address only.
pub unsafe fn fn_8075cb90(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_4A40));
    platform::write_u32(actor + 0x188, crate::platform::rel(0x8081_4AB0));
    platform::write_u32(actor + 0x18C, actor as u32);
    abi_call1!(0x8006_9020, actor + 0x190);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1AC,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        3
    );
    abi_call5!(
        0x802D_C9A0,
        actor + 0x26C,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        3
    );
    abi_call5!(
        0x802D_C9A0,
        actor + 0x314,
        crate::platform::rel(0x806F_3010u32),
        0x8016_76A0,
        0x2C,
        3
    );
    platform::write_u8(actor + 0x3AC, 0);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x3B8,
        crate::platform::rel(0x8075_CCB0u32),
        crate::platform::rel(0x8075_CD20u32),
        0x7C,
        10
    );
    actor
}
