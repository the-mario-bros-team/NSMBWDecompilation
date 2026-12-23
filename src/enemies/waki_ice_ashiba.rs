//! `daWakiIceAshiba_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Character-matched child spawner (0x80747FA0..0x80748D50)
// ---------------------------------------------------------------------------

use super::common_ag::*;
use crate::game::layouts::{DBase};

/// Class vtable installed at +0x60 by da_waki_ice_ashiba_c_class_init.
const CLASS_VT: usize = 0x8081_0F2C;

/// Allocates and initialises the `0x3A0`-byte object with vtable `0x80810F2C`.
///
/// # Original
/// - Ghidra: `FUN_80747fa0` at `0x80747FA0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747fa0_FUN_80747fa0.c`
///
/// # Arguments
/// None; the allocation size `0x3A0` is a literal in the export.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Takes `0x3A0` bytes from the game heap, runs the base constructor
/// `0x80064110` and writes the vtable pointer at `+0x60`.
///
/// # Safety
/// The heap allocator must be initialised.
///
/// # Confidence
/// high - the size, the vtable store and the allocation call are literal.
pub unsafe fn da_waki_ice_ashiba_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3A0) as usize;
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        // unknown: 0x80064110 is the class base constructor; Ghidra drops the
        // receiver, which is the freshly allocated object.
        platform::call1(D_ACTOR_CT, object as u32);
        object_fbase.set_unk_60(crate::platform::rel(CLASS_VT as u32));
    }
    object
}
