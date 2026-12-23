//! daEnHelpos_c: the helpos enemy actor, unit src/enemies/helpos.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor and no state or update code.
//! Start with alloc_hanachan_actor; the Rust doc comment names the class daEnHanachan_c, which the file name does not match.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use super::common_ag::*;
use crate::platform::rel;


/// Allocates the actor block, runs the base actor constructor on it, and stores the class vtable
/// word in the object header. Returns the new actor, or zero when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a73260` at `0x80A73260` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73260_FUN_80a73260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base actor constructor.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size, constructor and vtable `0x80B4B4E4` are explicit.
pub unsafe fn alloc_hanachan_actor() -> usize {
    let base = call1(F_BASE_NW, 0x528) as usize;
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, crate::platform::rel(0x80B4_B4E4));
    }
    base
}
