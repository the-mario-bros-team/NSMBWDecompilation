//! Magnum killer enemy actor: the class daEnKiller_c, unit src/enemies/magnum_killer.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor that builds the models, effects and sub-objects for the magnum killer.
//! The state and update code for the killer is in other files.
//! Start with da_en_magnum_killer_c_class_init, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::platform::rel;
use super::common_ag::*;


/// Allocates the actor block, runs the base actor constructor on it, and installs the class vtable.
/// It then builds the heap, the model and the fanm and allocator sub-objects, sets their vtables,
/// constructs the two effect objects and the splash and render objects, and clears the counters and
/// flags. Returns the new actor, or zero when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80aa6520` at `0x80AA6520` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6520_FUN_80aa6520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holders.
///
/// # Safety
/// Same requirements as [`da_en_killer_c_class_init`].
///
/// # Confidence
/// high - byte-identical to [`da_en_killer_c_class_init`].
pub unsafe fn da_en_magnum_killer_c_class_init() -> usize {
    let this = call1(F_BASE_NW, 0xA20) as usize;
    if this != 0 {
        call1(D_EN_CT, this as u32);
        platform::write_u32(this + 0x60, rel(W90_VTABLE_CLASS) as u32);
        call1(D_HEAP_ALLOCATOR_CT, (this + 0x524) as u32);
        platform::write_u32(this + 0x540, 0);
        call1(MDL_CT, (this + 0x544) as u32);
        call1(FANM_CT, (this + 0x584) as u32);
        platform::write_u32(this + 0x584, rel(W90_VTABLE_80B330E0) as u32);
        platform::write_u32(this + 0x5BC, 0);
        platform::write_u32(this + 0x5C0, ANM_BASE_VTABLE as u32);
        platform::write_u32(this + 0x5C4, 0);
        platform::write_u32(this + 0x5C8, 0);
        call1(M_ALLOCATOR_CT, (this + 0x5CC) as u32);
        platform::write_u32(this + 0x5C0, W90_VTABLE_80329548 as u32);
        platform::write_u32(this + 0x5E8, 0);
        platform::write_u32(this + 0x5EC, ANM_BASE_VTABLE as u32);
        platform::write_u32(this + 0x5F0, 0);
        platform::write_u32(this + 0x5F4, 0);
        call1(M_ALLOCATOR_CT, (this + 0x5F8) as u32);
        platform::write_u32(this + 0x5EC, W90_VTABLE_80329518 as u32);
        platform::write_u32(this + 0x614, 0);
        call1(EFFECT_CT, (this + 0x618) as u32);
        platform::write_u32(this + 0x618, W90_VTABLE_80329958 as u32);
        platform::write_u32(this + 0x72C, 0);
        platform::write_u32(this + 0x730, 0);
        platform::write_u8(this + 0x734, 0);
        platform::write_u8(this + 0x735, 0);
        platform::write_u32(this + 0x738, 0);
        platform::write_u32(this + 0x73C, 0);
        call1(EFFECT_CT, (this + 0x740) as u32);
        platform::write_u32(this + 0x740, W90_VTABLE_80329958 as u32);
        platform::write_u32(this + 0x854, 0);
        platform::write_u32(this + 0x858, 0);
        platform::write_u8(this + 0x85C, 0);
        platform::write_u8(this + 0x85D, 0);
        platform::write_u32(this + 0x860, 0);
        platform::write_u32(this + 0x864, 0);
        call1(D_RIDE2_POINT_CT, (this + 0x868) as u32);
        call1(D_CC_CT, (this + 0x8C4) as u32);
    }
    this
}
