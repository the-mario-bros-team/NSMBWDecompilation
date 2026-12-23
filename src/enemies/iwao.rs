//! daEnIwao_c: the iwao enemy actor, unit src/enemies/iwao.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor and no state or update code.
//! Start with da_en_iwao_c_class_init, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use super::common_ag::*;
use crate::platform::rel;


/// Allocates the actor block, runs the base actor constructor on it, and stores the class vtable
/// word in the object header. Returns the new actor, or zero when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a8ba50` at `0x80A8BA50` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ba50_FUN_80a8ba50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - three stores/calls are explicit; the class name is unknown.
pub unsafe fn da_en_iwao_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x528) as usize;
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(VT_80B4F2F0) as u32);
    }
    base
}
