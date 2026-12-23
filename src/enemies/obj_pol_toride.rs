//! daEnObjPolToride_c: the pole-toride object, unit src/enemies/obj_pol_toride.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor. It builds the same header as the daEnOP_c constructor, with a different final vtable and no extra array.
//! State and update code are not in this file.
//! Start with da_en_obj_pol_toride_c_class_init, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnObjPolToride};
use super::common_ag::*;
use crate::platform::rel;

/// `sStateMethodUsr_FI_c::__ct( sStateIDChkIf_c&, sStateFctIf_c&, const sStateIDIf_c& )`.
const S_STATE_METHOD_USR_FI_CT: usize = 0x8015_FC90;


/// Allocates the object block, runs the base actor constructor on it, and installs the class
/// vtable. It builds the shared header: the heap, the model, the grid control words, the state
/// method, the background collision object and the cell heap. It then builds the element block
/// array and installs the final vtable. Returns the new object, or zero when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ad7ea0` at `0x80AD7EA0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad7ea0_FUN_80ad7ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4C30` bytes and initialises the shared header.
///
/// # Safety
/// The allocator and every sub-object initialiser must be callable.
///
/// # Confidence
/// high - the size, every offset and both vtable stores are literal.
pub unsafe fn da_en_obj_pol_toride_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x4C30) as usize;
    let toride = DaEnObjPolToride::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5C250));
        call1(D_HEAP_ALLOCATOR_CT, toride.heap_addr());
        toride.set_unk_540(0);
        call1(SMDL_CT, toride.model_addr());
        platform::write_u32(actor + 0x560, 0);
        platform::write_u32(toride.grid_ctrl_addr() as usize, rel(EN80_PTR_80B575B8));
        platform::write_u32(actor + 0x568, rel(EN80_PTR_80B56E48));
        platform::write_u32(actor + 0x56C, rel(EN80_PTR_80B575E8));
        platform::write_u32(actor + 0x570, rel(EN80_PTR_80B57600));
        platform::write_u32(actor + 0x574, toride.grid_ctrl_addr());
        platform::write_u32(actor + 0x578, 0);
        call4(
            S_STATE_METHOD_USR_FI_CT,
            toride.state_method_addr(),
            (actor + 0x568) as u32,
            (actor + 0x56C) as u32,
            EN80_CB_80377A04,
        );
        platform::write_u32(toride.grid_ctrl_addr() as usize, rel(EN80_PTR_80B57588));
        call1(D_BG_CTR_CT, toride.bg_ctr_addr());
        call1(D_HEAP_ALLOCATOR_CT, toride.cell_heap_addr());
        call5(
            CONSTRUCT_ARRAY,
            toride.blocks_addr(),
            rel(EN65_FN_80AD5050),
            rel(EN65_FN_80AD51C0),
            0x2290,
            2,
        );
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5D74C));
    }
    actor
}
