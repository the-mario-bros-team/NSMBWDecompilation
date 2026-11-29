//! `dControllerInformation_c`: 1 function.
//!
//! Moved from `src/game/profile.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::profile::*;


/// Constructs a controller-information object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80500240` at `0x80500240` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500240_FUN_80500240.c`
/// - synthetic base: 0x80500000
/// - observed: `func_0x8006c420(); *(param_1+0x60) = &DAT_80502f60;
///   func_0x800c8950(param_1+0x70); *(param_1+0x208) = 0;`
///
/// # Arguments
/// - `param_1`: 0x210-byte object storage.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Runs the `main.dol` base constructor, replaces the `+0x60` vtable with
/// `0x80502F60`, constructs the embedded layout at `+0x70`, and clears the byte
/// at `+0x208`.
///
/// # Safety
/// `param_1` must point to writable storage of at least `0x209` bytes.
///
/// # Confidence
/// high - every store is observed; the base constructor argument is confirmed
/// in the `main.dol` export.
pub unsafe fn controller_information_ctor(param_1: usize) -> usize {
    // observed: 0x8006C420 takes the object in r3.
    call1(0x8006_C420, param_1 as u32);
    write_u32(param_1 + 0x60, crate::platform::rel(0x8050_2F60));
    call1(0x800C_8950, (param_1 + 0x70) as u32);
    write_u8(param_1 + 0x208, 0);
    param_1
}
