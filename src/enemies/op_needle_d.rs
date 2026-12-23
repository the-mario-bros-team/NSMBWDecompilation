//! daEnOPNeedleD_c: the down needle variant of the OP needle family, unit src/enemies/op_needle_d.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor. It builds the same header and element array as the other OP needle and OP constructors.
//! State and update code are not in this file.
//! Start with da_en_op_needle_d_c_class_init, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnOPNeedleD};
use super::common_ag::*;
use crate::platform::rel;

/// `sStateMethodUsr_FI_c::__ct( sStateIDChkIf_c&, sStateFctIf_c&, const sStateIDIf_c& )`.
const S_STATE_METHOD_USR_FI_CT: usize = 0x8015_FC90;


/// Allocates the object block, runs the base actor constructor on it, and installs the class
/// vtable. It builds the shared header with the heap, the model, the grid control words, the state
/// method, the background collision object and the second heap, then builds the element array. It
/// then installs the final vtable and constructs the first node of the trailing sub-object. Returns
/// the new object, or zero when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ad6880` at `0x80AD6880` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6880_FUN_80ad6880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4CE0` bytes and initialises the shared header.
///
/// # Safety
/// The allocator and every sub-object initialiser must be callable.
///
/// # Confidence
/// high - the size, the shared header and the final vtable are literal.
pub unsafe fn da_en_op_needle_d_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x4CE0) as usize;
    let needle = DaEnOPNeedleD::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5C250));
        call1(D_HEAP_ALLOCATOR_CT, needle.heap_addr());
        needle.set_unk_540(0);
        call1(SMDL_CT, needle.model_addr());
        needle.set_unk_560(0);
        platform::write_u32(needle.grid_ctrl_addr() as usize, rel(EN80_PTR_80B575B8));
        platform::write_u32(actor + 0x568, rel(EN80_PTR_80B56E48));
        platform::write_u32(actor + 0x56C, rel(EN80_PTR_80B575E8));
        platform::write_u32(actor + 0x570, rel(EN80_PTR_80B57600));
        platform::write_u32(actor + 0x574, needle.grid_ctrl_addr());
        platform::write_u32(actor + 0x578, 0);
        call4(
            S_STATE_METHOD_USR_FI_CT,
            needle.state_addr(),
            (actor + 0x568) as u32,
            (actor + 0x56C) as u32,
            EN80_CB_80377A04,
        );
        platform::write_u32(needle.grid_ctrl_addr() as usize, rel(EN80_PTR_80B57588));
        call1(D_BG_CTR_CT, needle.bg_ctr_addr());
        call1(D_HEAP_ALLOCATOR_CT, needle.heap_b_addr());
        call5(
            CONSTRUCT_ARRAY,
            needle.needles_addr(),
            rel(EN65_FN_80AD5050),
            rel(EN65_FN_80AD51C0),
            0x2290,
            2,
        );
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5C9E4));
        call1(D_CC_CT, needle.node_addr());
    }
    actor
}
