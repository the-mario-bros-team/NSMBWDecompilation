//! daEnMadopu_c: the madopu enemy actor, unit src/enemies/madopu.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor; the other setup is in the entry step outside this file.
//! Start with da_en_madopu_c_class_init, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use super::common_ag::*;
use crate::platform::rel;


/// Allocates the actor block, runs the base actor constructor on it, and stores the class vtable
/// word in the object header. Returns the new actor, or zero when the allocator fails. The rest of
/// the setup happens later in the actor's entry step.
///
/// # Original
/// - Ghidra: `FUN_80abd000` at `0x80ABD000` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abd000_FUN_80abd000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x528` bytes and writes `+0x60`.
///
/// # Safety
/// The allocator and the base constructor must be callable.
///
/// # Confidence
/// high - the size, the vtable and both calls are literal.
pub unsafe fn da_en_madopu_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x528) as usize;
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(W101_VT_80B57AA8));
    }
    object
}
