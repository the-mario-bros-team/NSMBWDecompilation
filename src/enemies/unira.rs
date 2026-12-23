//! `daEnUnira_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnUnizoo};

/// Class vtable that da_en_unira_c_class_init stores last at +0x60 (daEnUnira_c).
const CLASS_VT: usize = 0x80B6_9EE8;
/// Vtable of the inlined daEnUnizoo_c base, stored first at +0x60 by da_en_unira_c_class_init.
const UNIZOO_VT: usize = 0x80B6_A168;
/// Module data at `0x80B6_A3E8`.
const VTABLE_80B6A3E8: u32 = 0x80B6_A3E8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: u32 = 0x8032_9548;


/// Constructor of the second `0x670`-byte bucket actor.
///
/// # Original
/// - Ghidra: `FUN_80b15ef0` at `0x80B15EF0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15ef0_FUN_80b15ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - None; the allocator is called with the fixed size `0x670`.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Byte-identical to [`da_en_unizoo_c_class_init`] except that the class vtable is replaced
/// with `0x80B69EE8` as the last store.
///
/// # Safety
/// The allocator, `0x80094E80` and the four sub-object initialisers must be
/// available.
///
/// # Confidence
/// high - the body differs from [`da_en_unizoo_c_class_init`] in exactly one final store,
/// which is literal.
pub unsafe fn da_en_unira_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x670) as usize;
    let sup = DaEnUnizoo::at(actor as usize);
    if actor == 0 {
        return 0;
    }
    call1(D_EN_CT, actor as u32);
    platform::write_u32(actor + VPTR, crate::platform::rel(UNIZOO_VT as u32));
    platform::write_u32(sup.unk_524_addr() as usize, crate::platform::rel(VTABLE_80B6A3E8));
    sup.set_unk_528(actor as u32);
    call1(D_HEAP_ALLOCATOR_CT, sup.heap_addr());
    sup.set_res_file(0);
    call1(MDL_CT, (actor + DaEnUnizoo::OFFSET_BODY_MDL) as u32);
    call1(FANM_CT, sup.chr_anm_addr());
    platform::write_u32(sup.chr_anm_addr() as usize, crate::platform::rel(VTABLE_80B330E0));
    platform::write_u32(sup.tex_anm_addr() as usize, VTABLE_803295D8);
    platform::write_u32(actor + DaEnUnizoo::OFFSET_TEX_ANM + 4, 0);
    platform::write_u32(actor + DaEnUnizoo::OFFSET_TEX_ANM + 8, 0);
    call1(M_ALLOCATOR_CT, (actor + DaEnUnizoo::OFFSET_TEX_ANM + 12) as u32);
    platform::write_u32(sup.tex_anm_addr() as usize, VTABLE_80329548);
    sup.set_unk_5ec(0);
    platform::write_u32(actor + VPTR, crate::platform::rel(CLASS_VT as u32));
    actor
}
