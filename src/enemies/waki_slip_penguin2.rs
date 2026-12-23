//! `daWakiSlipPenguin2_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use crate::game::layouts::{DBase};

/// Class vtable installed at +0x60 by da_waki_slip_penguin2_c_class_init.
const CLASS_VT: usize = 0x8081_1BF0;

/// Allocates and constructs a member of the `0x3A8`-byte family.
///
/// Requests `0x3A8` bytes, runs the *other* base constructor `0x80064110` and
/// installs vtable `0x80811BF0` at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8074d6a0` at `0x8074D6A0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d6a0_FUN_8074d6a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when allocation fails.
///
/// # Side effects
/// Allocates memory; calls `0x80064110`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - size, vtable/base-constructor pair and the null guard are explicit;
/// only the class name is `// unknown:`.
pub unsafe fn da_waki_slip_penguin2_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3A8) as usize;
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        // observed: no vtable store accompanies this base constructor, unlike
        // the 0x80066FC0 callers.
        abi_call1!(0x8006_4110, object);
        object_fbase.set_unk_60(crate::platform::rel(CLASS_VT as u32));
    }
    object
}
