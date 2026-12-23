//! Magnum killer enemy actor: the class daEnKiller_c, unit src/enemies/magnum_killer.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor that builds the models, effects and sub-objects for the magnum killer.
//! The state and update code for the killer is in other files.
//! Start with da_en_magnum_killer_c_class_init, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnKiller};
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
    let killer = DaEnKiller::at(this);
    if this != 0 {
        call1(D_EN_CT, this as u32);
        platform::write_u32(this + DActor::OFFSET_VPTR, rel(W90_VTABLE_CLASS) as u32);
        call1(D_HEAP_ALLOCATOR_CT, killer.unk_524_addr());
        killer.set_model_handle(0);
        call1(MDL_CT, killer.model_record_addr());
        call1(FANM_CT, (this + 0x584) as u32);
        killer.set_unk_584(rel(W90_VTABLE_80B330E0) as u32);
        killer.set_unk_5bc(0);
        platform::write_u32(killer.killer_anim_addr() as usize, ANM_BASE_VTABLE as u32);
        killer.set_unk_5c4(0);
        killer.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, killer.unk_5cc_addr());
        platform::write_u32(killer.killer_anim_addr() as usize, W90_VTABLE_80329548 as u32);
        killer.set_unk_5e8(0);
        platform::write_u32(killer.mag_anim_addr() as usize, ANM_BASE_VTABLE as u32);
        killer.set_unk_5f0(0);
        killer.set_unk_5f4(0);
        call1(M_ALLOCATOR_CT, killer.unk_5f8_addr());
        platform::write_u32(killer.mag_anim_addr() as usize, W90_VTABLE_80329518 as u32);
        killer.set_unk_614(0);
        call1(EFFECT_CT, killer.smoke_effect_addr());
        platform::write_u32(killer.smoke_effect_addr() as usize, W90_VTABLE_80329958 as u32);
        killer.set_unk_72c(0);
        killer.set_unk_730(0);
        killer.set_unk_734(0);
        killer.set_unk_735(0);
        killer.set_unk_738(0);
        killer.set_unk_73c(0);
        call1(EFFECT_CT, killer.search_effect_addr());
        platform::write_u32(killer.search_effect_addr() as usize, W90_VTABLE_80329958 as u32);
        killer.set_unk_854(0);
        killer.set_unk_858(0);
        killer.set_unk_85c(0);
        killer.set_unk_85d(0);
        killer.set_unk_860(0);
        killer.set_unk_864(0);
        call1(D_RIDE2_POINT_CT, killer.splash_addr());
        call1(D_CC_CT, killer.render_block_addr());
    }
    this
}
