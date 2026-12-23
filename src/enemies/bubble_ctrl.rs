//! `daEnBubbleCtrl_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{BubbleAccessor, DaEnBubbleCtrl, FBase};

/// Vtable of daEnBubbleCtrl_c, stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B3_C838;
/// Vtable of the object at +0x544; its slots +0x10 and +0x14 are called.
const HOLDER_VTABLE: usize = 0x80B3_CAB8;
/// The float -999999.0 written into each of the twelve words at +0x6910.
const SENTINEL: usize = 0x80B2_BD54;
/// Module data at `0x8037_7C48`.
const WORD_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const PTR_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B3_C7B0`.
const STR_ENV_UNDERWATER: u32 = 0x80B3_C7B0;
/// Module data at `0x80B3_C794`.
const STR_G3D_ENV_UNDERWATER: u32 = 0x80B3_C794;
/// Module data at `0x80B3_C7C0`.
const STR_WMY_EF_BUBBLE: u32 = 0x80B3_C7C0;
/// Module data at `0x80B3_C7D0`.
const STR_EF_BUBBLE: u32 = 0x80B3_C7D0;



// --- 132b.11 `0x80A2FA30` 0x6950-byte actor constructor ---------------------

/// Allocates and constructs the `0x6950`-byte actor with five count-500 arrays.
///
/// The allocation is `f_base_operator_new(0x6950)`; the base constructor `0x80094E80`
/// runs, vtable `0x80B3C838` is installed at `+0x60`, the `+0x524` sub-object is
/// initialised by `0x80069020`, `+0x540` is cleared, the `+0x544` owner is
/// initialised by `0x8016A010` and then carries vtable `0x80B3CAB8`. Six
/// `__construct_array` calls tile the rest of the allocation: two `stride 8`
/// arrays of 500, two `stride 4` arrays of 500, one `stride 12` array of 500 and
/// one `stride 12` array of 4.
///
/// # Original
/// - Ghidra: `FUN_80a2fa30` at `0x80A2FA30` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fa30_FUN_80a2fa30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constructed actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x6950` bytes, writes three vtable/owner words and constructs six
/// element arrays (four destructors and two element constructors are invoked).
///
/// # Safety
/// The allocator, the base constructor and all six descriptors must be valid.
///
/// # Confidence
/// high - the size, both vtable words and every descriptor (stride, count,
/// constructor, destructor) are literal; the class identity beyond the two
/// vtable words is not recorded in this repo.
pub unsafe fn bubble_ctrl_allocate_and_construct_80a2fa30() -> usize {
    let base = call1(F_BASE_NW, 0x6950) as usize;
    let base_bubble = DaEnBubbleCtrl::at(base as usize);
    if base == 0 {
        return 0;
    }
    // observed: r3 still holds `base` at the call site; the export prints the
    // base constructor as argument-less.
    call1(D_EN_CT, base as u32);
    platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
    call1(D_HEAP_ALLOCATOR_CT, base_bubble.model_holder_addr());
    base_bubble.set_model(0);
    call1(SCN_LEAF_CT, base_bubble.holder_addr());
    platform::write_u32(base_bubble.holder_addr() as usize, crate::platform::rel(HOLDER_VTABLE as u32));

    call5(CONSTRUCT_ARRAY, base_bubble.unk_56c_addr(), crate::platform::rel(0x80A2_FC30), crate::platform::rel(0x80A0_0240), 8, 500);
    call5(CONSTRUCT_ARRAY, base_bubble.unk_150c_addr(), crate::platform::rel(0x80A2_FC30), crate::platform::rel(0x80A0_0240), 8, 500);
    call5(CONSTRUCT_ARRAY, base_bubble.unk_2c7c_addr(), crate::platform::rel(0x80A2_FC40), crate::platform::rel(0x80A2_2AE0), 4, 500);
    call5(CONSTRUCT_ARRAY, base_bubble.unk_344c_addr(), crate::platform::rel(0x80A2_FC40), crate::platform::rel(0x80A2_2AE0), 4, 500);
    call5(CONSTRUCT_ARRAY, base_bubble.unk_4bbc_addr(), crate::platform::rel(0x80A2_FC50), crate::platform::rel(0x80A0_0200), 12, 500);
    call5(CONSTRUCT_ARRAY, base_bubble.emitter_block_addr(), crate::platform::rel(0x80A2_FC50), crate::platform::rel(0x80A0_0200), 12, 4);
    base
}

/// Binds the `env_underwater` / `wmy_ef_bubble` model pair and seeds the
/// emitter state block.
///
/// # Original
/// - Ghidra: `FUN_80a2fd40` at `0x80A2FD40` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fd40_FUN_80a2fd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` the model holder, `+0x540` the loaded model,
///   `+0x544` the model record, `+0x6910` the twelve-word emitter block and
///   `+0x6940`/`+0x6944` the two node slots.
///
/// # Returns
/// `1` on the normal path.
///
/// # Side effects
/// Resets and fills the model holder, writes the 12 `-999999.0` sentinels,
/// releases the holder and dispatches the `+0x60` slot `+0x20`.
///
/// # Safety
/// The archive manager at `0x8042A038` and the actor's class vtable must be
/// live.
///
/// # Confidence
/// high - every string, offset, argument and the `off != 0` self-relative arm
/// are literal in the export.
pub unsafe fn bubble_ctrl_bind_model_and_seed_emitter_80a2fd40(this: usize) -> u32 {
    let bubble = DaEnBubbleCtrl::at(this);
    call1(DA_PY_MNG_GET_PLAYER, 0);

    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        bubble.model_holder_addr(),
        0xFFFF_FFFF,
        platform::read_u32(WORD_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(PTR_8042A038) + 4,
        crate::platform::rel(STR_ENV_UNDERWATER),
        crate::platform::rel(STR_G3D_ENV_UNDERWATER),
    );
    bubble.set_model(model);

    let handle = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_TEX, (this + DaEnBubbleCtrl::OFFSET_MODEL) as u32, crate::platform::rel(STR_WMY_EF_BUBBLE)));
    call5(
        TEX_QUAD_BUBBLE_CREATE,
        bubble.holder_addr(),
        ((handle.as_ptr() as *const u32)) as u32,
        0xFFFF_FFFF,
        0x84,
        bubble.model_holder_addr(),
    );

    let mut node = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_MDL, (this + DaEnBubbleCtrl::OFFSET_MODEL) as u32, crate::platform::rel(STR_EF_BUBBLE)));
    let accessor = call2(
        RES_MDL_GET_RES_MAT,
        ((node.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    let acc = BubbleAccessor::at(accessor as usize);
    // 0x80A2FDF0: the `+0x3C` word is a self-relative offset, not a null test.
    let offset = acc.self_offset();
    let base = if offset != 0 {
        accessor.wrapping_add(offset)
    } else {
        0
    };
    let mut slot = crate::platform::GuestLocal::new( base + FBase::OFFSET_MANAGER as u32 + 16);
    call3(
        RES_MAT_TEV_COLOR_GX_GET_TEV_COLOR,
        ((slot.as_ptr() as *const u32)) as u32,
        1,
        bubble.node_slot_a_addr(),
    );
    call3(
        RES_MAT_TEV_COLOR_GX_GET_TEV_COLOR,
        ((slot.as_ptr() as *const u32)) as u32,
        2,
        bubble.node_slot_b_addr(),
    );

    let sentinel = read_f32(crate::platform::rel(SENTINEL));
    for index in 0..12 {
        crate::game::layouts::DaEnBubbleCtrl::at(this).set_emitter_block_at_f32(index, sentinel);
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, bubble.model_holder_addr());
    let _ = w144_actor_vcall(this as u32, 0x20);
    1
}


/// Releases the actor's `+0x544` holder through its `+0x14` slot and reports
/// success.
///
/// # Original
/// - Ghidra: `FUN_80a30cb0` at `0x80A30CB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a30cb0_FUN_80a30cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the holder lives at `+0x544`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls holder vtable slot `+0x14`.
///
/// # Safety
/// `+0x544` must hold an object with a callable `+0x14` slot.
///
/// # Confidence
/// medium - the slot load and the constant return are literal. Ghidra prints
/// the indirect call without arguments, so the holder address is supplied as
/// the receiver here, as its sibling [`cloud_call_element_vslot10_if_owner_differs_80a3ca30`] does for slot `+0x10`.
pub unsafe fn bubble_ctrl_call_holder_vslot14_80a30cb0(this: usize) -> u32 {
    let bubble = DaEnBubbleCtrl::at(this);
    let vtable = platform::read_u32(bubble.holder_addr() as usize) as usize;
    let slot = platform::read_u32(vtable + 0x14) as usize;
    call1(slot, bubble.holder_addr());
    1
}

/// Releases the `+0x544` holder when the scene handle at `+0x538` changed.
///
/// # Original
/// - Ghidra: `FUN_80a30ce0` at `0x80A30CE0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a30ce0_FUN_80a30ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; owner word at `+0x538`, holder at `+0x544`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May run holder slot `+0x10` on the holder.
///
/// # Safety
/// `+0x544` must hold an object with a callable `+0x10` slot.
///
/// # Confidence
/// medium - the compare, the slot and the argument are literal; the global
/// `0x8016A5D0` is used identically by [`cloud_call_element_vslot10_if_owner_differs_80a3ca30`], which names it a scene
/// handle.
pub unsafe fn bubble_ctrl_call_holder_vslot10_if_handle_differs_80a30ce0(this: usize) -> u32 {
    let bubble = DaEnBubbleCtrl::at(this);
    let owner = call0_ret_u32(0x8016_A5D0);
    if bubble.scene_handle() != owner {
        let vtable = platform::read_u32(bubble.holder_addr() as usize) as usize;
        call1(
            platform::read_u32(vtable + vslot::M3D_SCN_LEAF_REMOVE) as usize,
            bubble.holder_addr(),
        );
    }
    1
}
