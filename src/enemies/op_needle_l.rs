//! daEnOPNeedleL_c: the left needle variant of the OP needle family, unit src/enemies/op_needle_l.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor. It is the same header and element array as the other OP needle constructor, plus two trailing nodes.
//! State and update code are not in this file.
//! Start with da_en_op_needle_l_c_class_init, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnOPNeedleL};
use super::common_ag::*;
use crate::platform::rel;

/// `sStateMethodUsr_FI_c::__ct( sStateIDChkIf_c&, sStateFctIf_c&, const sStateIDIf_c& )`.
const S_STATE_METHOD_USR_FI_CT: usize = 0x8015_FC90;


/// Allocates the object block, runs the base actor constructor on it, and installs the class
/// vtable. It builds the shared header with the heap, the model, the grid control words, the state
/// method, the background collision object and the second heap, then builds the element array. It
/// installs the final vtable, constructs the first trailing node and then initialises the second
/// trailing node with its holder initialiser. Returns the new object, or zero when the allocation
/// fails.
///
/// # Original
/// - Ghidra: `FUN_80ad6380` at `0x80AD6380` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6380_FUN_80ad6380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4D40` bytes and initialises the header, the node array and the
/// two containers described above.
///
/// # Safety
/// The allocator, every sub-object initialiser and the container helper must
/// be callable.
///
/// # Confidence
/// high - the size, every offset, both vtable stores and the node address are
/// literal in the export.
pub unsafe fn da_en_op_needle_l_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x4D40) as usize;
    let needle = DaEnOPNeedleL::at(actor);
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
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5D494));
        call1(D_CC_CT, needle.node_addr());
        call1(EN80_FN_800DB130, needle.holder_addr());
    }
    actor
}
