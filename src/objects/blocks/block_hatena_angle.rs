//! `daEnBlockHatenaAngle_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaEnBlockHatenaAngle};


/// Allocates and constructs the `0x730`-byte actor of this bucket.
///
/// The body allocates, runs the base constructor `0x80094E80`, installs the
/// temporary vtable `0x80301EA8`, builds the `+0x534` holder, installs the class
/// vtable `0x80B387B8`, builds the `+0x698` holder and clears `+0x6BC`/`+0x6C0`.
///
/// # Original
/// - Ghidra: `FUN_80a1dad0` at `0x80A1DAD0` (116 bytes)
/// - Symbol: `daEnBlockHatenaAngle_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1dad0_FUN_80a1dad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x730` bytes and writes `+0x60`, `+0x534`, `+0x698`, `+0x6BC`
/// and `+0x6C0`.
///
/// # Safety
/// The heap and the base constructor must be usable.
///
/// # Confidence
/// high - the size, both vtable words and the two holder calls are literal; the
/// export prints `0x80094E80()` without an argument, and its receiver is the
/// fresh object in `r3`.
pub unsafe fn class_init_80a1dad0() -> usize {
    let object = call1(FN_801628C0, 0x730);
    if object != 0 {
        let this = object as usize;
        call1(FN_80094E80, object);
        platform::write_u32(this + DBase::OFFSET_VPTR, EN116_VT_80301EA8);
        call1(FN_8007F7A0, (this + 0x534) as u32);
        platform::write_u32(this + DBase::OFFSET_VPTR, crate::platform::rel(EN116_VT_80B387B8));
        call1(FN_800145B0, (this + 0x698) as u32);
        DaEnBlockHatenaAngle::at(this).set_unk_6bc(0);
        DaEnBlockHatenaAngle::at(this).set_unk_6c0(0);
    }
    object as usize
}
