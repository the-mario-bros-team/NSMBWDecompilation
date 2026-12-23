//! `daWmKinoko1up_c`: the 1-Up Toad House, a thin class over
//! `daWmKinokoBase_c`, 1 function.
//!
//! Start at [`da_wm_kinoko1up_ctor`] (its only function). The fields are typed by the
//! [`DaWmKinoko1up`] view of guest memory
//! (`layouts/worldmap/daWmKinoko1up_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaWmKinoko1up};

/// `daWmKinoko1up_c`'s vtable.
const VTABLE: u32 = 0x8081_6418;


/// Constructs a sibling actor on top of the shared base constructor.
///
/// # Original
/// - Ghidra: `FUN_8076b210` at `0x8076B210` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b210_FUN_8076b210.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Runs [`da_wm_kinoko_base_ctor`], installs vtable `0x80816418` and clears `+0x290`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - the base call, the vtable and the store are literal.
pub unsafe fn da_wm_kinoko1up_ctor(actor: usize) -> usize {
    let kinoko1up = DaWmKinoko1up::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8076_B3F0u32), || da_wm_kinoko_base_ctor(actor));
    platform::write_u32(actor + DaWmKinoko1up::OFFSET_VPTR, crate::platform::rel(VTABLE));
    kinoko1up.set_unk_290(0);
    actor
}
