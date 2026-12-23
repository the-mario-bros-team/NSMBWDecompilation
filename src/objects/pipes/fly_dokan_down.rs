//! `daFlyDokan_Down_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaFlyDokanDown};


/// Allocates `0x560` bytes and constructs the actor whose final vtable is
/// `0x807EE1E8`.
///
/// # Original
/// `FUN_80687850`, `0x80687850`, 152 bytes,
/// `work/ghidra/rel-d_basesNP/export/80687850_FUN_80687850.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x8016A2F0` twice and
/// `0x802DC9A0`; writes `+0x60` twice, `+0x394`, `+0x3B0`, `+0x3C0` and
/// `+0x540`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation, guard and every store are explicit; the class identity
/// is `// unknown:` (no string in the body).
pub unsafe fn class_init_80687850() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x560) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        // observed: the base vtable is replaced by the final one at the end.
        platform::write_u32(object + DBase::OFFSET_VPTR, 0x8030_6D60);
        abi_call1!(0x8006_9020, object + 0x394);
        DaFlyDokanDown::at(object).set_unk_3b0(0);
        abi_call1!(0x8016_A2F0, object + 0x3B4);
        // unknown: 0x802DC9A0 builds a callback table (stride 0xC, 0x20 entries).
        abi_call5!(
            0x802D_C9A0,
            object + 0x3C0,
            0x8016_A2F0,
            0x8016_A340,
            0xC,
            0x20
        );
        abi_call1!(0x8016_A2F0, object + 0x540);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_E1E8));
    }
    object
}
