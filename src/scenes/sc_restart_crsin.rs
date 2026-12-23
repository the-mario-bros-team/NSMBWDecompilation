//! `dScRestartCrsin_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DScene};


/// Constructs the minimal screen object with vtable `0x8081FD78`.
///
/// # Original
/// - Ghidra: `FUN_807b6320` at `0x807b6320` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b6320_FUN_807b6320.c`
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800E19B0` and stores `0x8081FD78` at `+0x60`.
///
/// # Safety
/// `actor` must point to at least `0x64` writable bytes.
///
/// # Confidence
/// high - one call and one literal store; the class identity is `// unknown:`.
pub unsafe fn sc_restart_crsin_construct(actor: usize) -> usize {
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + DScene::OFFSET_VPTR, crate::platform::rel(0x8081_FD78));
    actor
}
