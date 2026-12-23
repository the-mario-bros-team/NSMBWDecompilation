//! `daEnSearchMagnumKiller_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnSearchMagnumKiller};

/// Module data at `0x80B5_3A80`.
const VTABLE_CLASS: usize = 0x80B5_3A80;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: usize = 0x80B3_30E0;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: usize = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: usize = 0x8032_9548;
/// Module data at `0x8032_9518`.
const VTABLE_80329518: usize = 0x8032_9518;
/// Module data at `0x8032_9958`.
const VTABLE_80329958: usize = 0x8032_9958;


/// Fourth byte-identical copy of the `0xA20`-byte `killer_mag` constructor.
///
/// # Original
/// - Ghidra: `FUN_80aa6660` at `0x80AA6660` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6660_FUN_80aa6660.c`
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
pub unsafe fn da_en_search_magnum_killer_c_class_init() -> usize {
    let this = call1(F_BASE_NW, 0xA20) as usize;
    let magnum = DaEnSearchMagnumKiller::at(this as usize);
    if this != 0 {
        call1(D_EN_CT, this as u32);
        platform::write_u32(this + VPTR, crate::platform::rel(VTABLE_CLASS) as u32);
        call1(D_HEAP_ALLOCATOR_CT, magnum.model_block_addr());
        magnum.set_unk_540(0);
        call1(MDL_CT, magnum.model_holder_addr());
        call1(FANM_CT, (this + DaEnSearchMagnumKiller::OFFSET_UNK_584) as u32);
        magnum.set_unk_584(crate::platform::rel(VTABLE_80B330E0) as u32);
        magnum.set_unk_5bc(0);
        magnum.set_unk_5c0(VTABLE_803295D8 as u32);
        magnum.set_unk_5c4(0);
        magnum.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, magnum.unk_5cc_addr());
        magnum.set_unk_5c0(VTABLE_80329548 as u32);
        magnum.set_unk_5e8(0);
        magnum.set_unk_5ec(VTABLE_803295D8 as u32);
        magnum.set_unk_5f0(0);
        magnum.set_unk_5f4(0);
        call1(M_ALLOCATOR_CT, magnum.unk_5f8_addr());
        magnum.set_unk_5ec(VTABLE_80329518 as u32);
        magnum.set_unk_614(0);
        call1(EFFECT_CT, (this + DaEnSearchMagnumKiller::OFFSET_UNK_618) as u32);
        magnum.set_unk_618(VTABLE_80329958 as u32);
        magnum.set_unk_72c(0);
        magnum.set_unk_730(0);
        magnum.set_unk_734(0);
        magnum.set_unk_735(0);
        magnum.set_unk_738(0);
        magnum.set_unk_73c(0);
        call1(EFFECT_CT, (this + DaEnSearchMagnumKiller::OFFSET_UNK_740) as u32);
        magnum.set_unk_740(VTABLE_80329958 as u32);
        magnum.set_unk_854(0);
        magnum.set_unk_858(0);
        magnum.set_unk_85c(0);
        magnum.set_unk_85d(0);
        magnum.set_unk_860(0);
        magnum.set_unk_864(0);
        call1(D_RIDE2_POINT_CT, magnum.unk_868_addr());
        call1(D_CC_CT, magnum.unk_8c4_addr());
    }
    this
}
