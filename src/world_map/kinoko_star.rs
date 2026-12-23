//! `daWmKinokoStar_c`: the Star Toad House, a thin class over
//! `daWmKinokoBase_c`, 1 function.
//!
//! Start at [`da_wm_kinoko_star_ctor`] (its only function). The fields are typed by the
//! [`DaWmKinokoStar`] view of guest memory
//! (`layouts/worldmap/daWmKinokoStar_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaWmKinokoStar};

/// `daWmKinokoStar_c`'s vtable.
const VTABLE: u32 = 0x8081_67E8;


/// Constructs one actor subclass on top of the shared `0x8076B3F0` base.
///
/// The body is the same three stores as [`da_wm_kinoko1up_ctor`] with a different class
/// vtable: the base constructor runs first, then `+0x60` receives
/// `0x808167E8` and the `+0x290` word is cleared.
///
/// # Original
/// - Ghidra: `FUN_8076c090` at `0x8076C090` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076c090_FUN_8076c090.c`
/// - Raw words: `bl 0x8076B3F0`, `lis r3,0x8081` + `addi r3,r3,26600`
///   (`0x808167E8`), `stw r3,0x60(r31)`, `stw r0,0x290(r31)`, `mr r3,r31`.
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// `actor`, so the caller can chain the result.
///
/// # Side effects
/// Runs [`da_wm_kinoko_base_ctor`], installs vtable `0x8081_67E8` and clears `+0x290`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - the base call, the vtable word and the two stores are literal; the
/// shape is byte-for-byte the sibling [`da_wm_kinoko1up_ctor`] with a different vtable.
pub unsafe fn da_wm_kinoko_star_ctor(actor: usize) -> usize {
    let kinoko_star = DaWmKinokoStar::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8076_B3F0u32), || da_wm_kinoko_base_ctor(actor));
    platform::write_u32(actor + DaWmKinokoStar::OFFSET_VPTR, crate::platform::rel(VTABLE));
    kinoko_star.set_unk_290(0);
    actor
}
