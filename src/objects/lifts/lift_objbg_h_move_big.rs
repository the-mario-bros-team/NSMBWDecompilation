//! `daLiftObjbgHMoveBig_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaLiftObjbgHMoveBig};


/// Allocates the second unnamed `0x9B38`-byte manager (the twin of
/// [`class_init_806cd050`]).
///
/// # Original
/// `FUN_806CD210`, `0x806CD210`, 196 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd210_FUN_806cd210.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints `int FUN_806CD210(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x9B38`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor, clears the byte at `+0x3D0`, installs vtable
/// `0x807FA1A8`, builds the model accessor `+0x3D4`, the two array blocks at
/// `+0x3F0` (`0x60`-byte entries, `0x100`) and `+0x63F4` (`0x0C`-byte entries,
/// `0x400`), and constructs the callback block at `+0x9A0C`.
///
/// # Safety
/// The heap allocator and the main.dol constructors must be available.
///
/// # Confidence
/// high - the body is byte-for-byte the same shape as [`class_init_806cd050`], only the
/// callback-block offset differs (`+0x9A0C` versus `+0x9A10`).
pub unsafe fn class_init_806cd210() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x9B38) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        DaLiftObjbgHMoveBig::at(object).set_unk_3d0(0);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_A1A8));
        abi_call1!(0x8006_9020, object + 0x3D4);
        abi_call5!(
            0x802D_C9A0,
            object + 0x3F0,
            crate::platform::rel(0x806C_D120u32),
            crate::platform::rel(0x806C_D190u32),
            0x60,
            0x100
        );
        DaLiftObjbgHMoveBig::at(object).set_unk_63f0(0);
        abi_call5!(
            0x802D_C9A0,
            object + 0x63F4,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x400
        );
        abi_call1!(0x8007_F7A0, object + 0x9A0C);
    }
    object
}
