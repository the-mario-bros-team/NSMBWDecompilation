//! `daWmKinokoRed_c`: the red Toad House, a thin class over `daWmKinokoBase_c`,
//! 1 function.
//!
//! Start at [`da_wm_kinoko_red_ctor`] (its only function). The fields are typed by the
//! [`DaWmKinokoRed`] view of guest memory
//! (`layouts/worldmap/daWmKinokoRed_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaWmKinokoRed};


/// Runs the base constructor and installs the `0x8081_66E0` vtable at
/// `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8076bec0` at `0x8076BEC0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076bec0_FUN_8076bec0.c`
///
/// # Arguments
/// * `this` - object under construction.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8076_B3F0(this)` and stores `0x8081_66E0` at `+0x60`.
///
/// # Safety
/// `this` must be a live object with room for the vtable word.
///
/// # Confidence
/// high - the base call, the `lis`/`addi` vtable address and the `stw` are
/// literal.
pub unsafe fn da_wm_kinoko_red_ctor(this: usize) -> usize {
    let kinoko_red = DaWmKinokoRed::at(this);
    abi_call1!(crate::platform::rel(0x8076_B3F0), this);
    platform::write_u32(this + DaWmKinokoRed::OFFSET_VPTR, crate::platform::rel(0x8081_66E0));
    this
}
