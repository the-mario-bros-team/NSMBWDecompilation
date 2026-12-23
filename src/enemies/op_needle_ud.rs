//! daEnOPNeedleUD_c: the 0x4D88-byte variant of the needle container enemy, unit src/enemies/op_needle_ud.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine, and its own fields start at 0x524.
//! Only da_en_op_needle_ud_c_class_init (the allocating constructor) belongs to this class: it builds a heap, a model, a state object, a background-collision holder, a collision array and a 2 x 0x2290-byte element array.
//! The other five functions take objects of other classes (a 0x4D40-byte variant and a larger sibling) and are documented in the notes.
//! Start with da_en_op_needle_ud_c_class_init.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DaEnOPNeedleUD};
use crate::game::layouts::{DActor};

/// `sStateMethodUsr_FI_c::__ct( sStateIDChkIf_c&, sStateFctIf_c&, const sStateIDIf_c& )`.
const S_STATE_METHOD_USR_FI_CT: usize = 0x8015_FC90;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_16: usize = EN80_DAT_80B309D4;
const F_0: usize = EN80_DAT_80B309C4;
const F_0_5: usize = W130_DAT_80B309B4;
const F_1: usize = W130_DAT_80B309E0;
const F_NEG_22: usize = W137_DAT_80B309C8;


/// Allocates and builds the needle container actor: it runs the base actor constructor, sets up the
/// heap and the model, creates the state object, the background-collision holder and the collision
/// array, and then the two element arrays. Returns the new actor, or zero if the allocation failed.
///
/// # Original
/// - Ghidra: `FUN_80ad69a0` at `0x80AD69A0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad69a0_FUN_80ad69a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4D88` bytes, initialises the shared header and both arrays.
///
/// # Safety
/// The allocator, the sub-object initialisers and the array helper must be
/// callable.
///
/// # Confidence
/// high - the size, both array descriptors and the final vtable are literal.
pub unsafe fn da_en_op_needle_ud_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x4D88) as usize;
    let needle = DaEnOPNeedleUD::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5C250));
        call1(D_HEAP_ALLOCATOR_CT, needle.heap_addr());
        needle.set_unk_540(0);
        call1(SMDL_CT, needle.model_addr());
        needle.set_unk_560(0);
        needle.set_unk_564(rel(EN80_PTR_80B575B8));
        needle.set_unk_568(rel(EN80_PTR_80B56E48));
        needle.set_unk_56c(rel(EN80_PTR_80B575E8));
        needle.set_unk_570(rel(EN80_PTR_80B57600));
        needle.set_unk_574((actor + 0x564) as u32);
        needle.set_unk_578(0);
        call4(
            S_STATE_METHOD_USR_FI_CT,
            needle.state_addr(),
            (actor + 0x568) as u32,
            (actor + 0x56C) as u32,
            EN80_CB_80377A04,
        );
        needle.set_unk_564(rel(EN80_PTR_80B57588));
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
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(EN80_VT_80B5C738));
        call5(
            CONSTRUCT_ARRAY,
            needle.collisions_addr(),
            D_CC_CT as u32,
            D_CC_DT as u32,
            0xA4,
            2,
        );
        call5(
            CONSTRUCT_ARRAY,
            needle.unk_4d78_addr(),
            crate::platform::rel(0x80A2_FC30),
            crate::platform::rel(0x80A0_0240),
            8,
            2,
        );
    }
    actor
}

/// Sets the upper node's height from the side byte: the stored height is sixteen times the signed
/// side value plus the model scale, and the node's update routine runs afterwards. The stored
/// offset is cleared to zero first.
///
/// # Original
/// - Ghidra: `FUN_80ad6ed0` at `0x80AD6ED0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6ed0_FUN_80ad6ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x4D40` instance; side byte `+0x4C2C`, node `+0x4CD4`,
///   model scale `+0x5C0`.
///
/// # Side effects
/// Writes `+0x4D20`/`+0x4D24` and runs one node virtual step.
///
/// # Safety
/// The node's vtable must be readable and its slot `+0x0C` callable.
///
/// # Confidence
/// medium - every offset and the scale are literal; the receiver of the
/// argument-less virtual call is `// inferred:` from the node it is taken from.
pub unsafe fn op_needle_ud_set_4d20_to_16x_side_plus_5c0_and_update_node_80ad6ed0(this: usize) {
    let scale = ro_f32(F_16);
    let signed = DaEnOPNeedleUD::at(this).unk_4c2c() as i8 as f32;
    DaEnOPNeedleUD::at(this).set_unk_4d24(ro_f32(F_0));
    DaEnOPNeedleUD::at(this).set_unk_4d20(scale * signed + read_f32(this + 0x5C0));
    let node = (this + 0x4CD4) as u32;
    call1(vmethod(node as usize, 0, 0x0C), node);
}

/// Sets the stored offset to the model scale and the height to sixteen times the signed side value,
/// then runs the node's update routine.
///
/// # Original
/// - Ghidra: `FUN_80ad6f50` at `0x80AD6F50` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6f50_FUN_80ad6f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x4D40` instance; side byte `+0x4C2C`, node `+0x4CD4`.
///
/// # Side effects
/// Writes `+0x4D20`/`+0x4D24` and runs one node virtual step.
///
/// # Safety
/// The node's vtable must be readable and its slot `+0x0C` callable.
///
/// # Confidence
/// medium - the stores are literal; the argument-less virtual call's receiver
/// is `// inferred:` from the node address it is read from.
pub unsafe fn op_needle_ud_set_4d20_to_16x_side_4d24_to_5c0_and_update_node_80ad6f50(this: usize) {
    let signed = DaEnOPNeedleUD::at(this).unk_4c2c() as i8 as f32;
    DaEnOPNeedleUD::at(this).set_unk_4d24(f32::from_bits(platform::read_u32(this + 0x5C0)));
    DaEnOPNeedleUD::at(this).set_unk_4d20(ro_f32(F_16) * signed);
    let node = (this + 0x4CD4) as u32;
    call1(vmethod(node as usize, 0, 0x0C), node);
}

/// Updates the two nodes of the larger variant: the first node gets a zero offset and the model
/// scale, the second gets sixteen times the signed side value and the model scale, and each node's
/// update routine runs in turn.
///
/// # Original
/// - Ghidra: `FUN_80ad7260` at `0x80AD7260` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad7260_FUN_80ad7260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor with nodes at `+0x4D78`/`+0x4DD8`, side byte `+0x4C2C`
///   and model word `+0x5C0`.
///
/// # Side effects
/// Four word stores and two virtual steps.
///
/// # Safety
/// Both node vtables must be readable and their slot `+0x0C` callable.
///
/// # Confidence
/// medium - the offsets are literal; the owner class and the first node's
/// receiver are `// inferred:`.
pub unsafe fn op_needle_ud_update_two_nodes_80ad7260(this: usize) {
    DaEnOPNeedleUD::at(this).set_unk_4dc4(ro_f32(F_0));
    DaEnOPNeedleUD::at(this).set_unk_4dc8(f32::from_bits(platform::read_u32(this + 0x5C0)));
    let first = DaEnOPNeedleUD::at(this).unk_4d78_addr();
    call1(vmethod(first as usize, 0, 0x0C), first);

    let signed = DaEnOPNeedleUD::at(this).unk_4c2c() as i8 as f32;
    DaEnOPNeedleUD::at(this).set_unk_4e28(f32::from_bits(platform::read_u32(this + 0x5C0)));
    DaEnOPNeedleUD::at(this).set_unk_4e24(ro_f32(F_16) * signed);
    let second = DaEnOPNeedleUD::at(this).unk_4dd8_addr();
    call1(vmethod(second as usize, 0, 0x0C), second);
}

/// Installs the collision range on the first collision entry from the given scale (half of it, with
/// fixed offsets), flushes it, and writes the matching values into the second motion record.
///
/// # Original
/// - Ghidra: `FUN_80ad7310` at `0x80AD7310` (148 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ad7310_FUN_80ad7310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x4C30` is the range object and `+0x4C4C..+0x4C58`
///   its four fields.
/// - `scale`: the incoming `f1`, halved by `0x80B309B4`.
///
/// # Side effects
/// Installs the range on `+0x4C30`, writes `(0.5 * scale, 4.0, 0.5 * scale -
/// 1.0, 5.0)`, flushes it, then writes the two `+0x4CD4` fields.
///
/// # Safety
/// The `+0x4C30` range object must be live.
///
/// # Confidence
/// high - the halving multiply, the four stores and the flush are literal.
pub unsafe fn op_needle_ud_install_cc_sized_by_half_arg_80ad7310(this: usize, scale: f32) {
    let value = scale * ro_f32(F_0_5);
    call3(
        D_CC_SET,
        DaEnOPNeedleUD::at(this).collisions_addr(),
        this as u32,
        rel(W130_DAT_80B30988) as u32,
    );
    DaEnOPNeedleUD::at(this).set_unk_4c4c(value);
    DaEnOPNeedleUD::at(this).set_unk_4c50(f32::from_bits(platform::read_u32(rel(W130_DAT_80B309CC))));
    DaEnOPNeedleUD::at(this).set_unk_4c54(value - ro_f32(F_1));
    DaEnOPNeedleUD::at(this).set_unk_4c58(f32::from_bits(platform::read_u32(rel(W130_DAT_80B309C0))));
    call1(D_CC_ENTRY, DaEnOPNeedleUD::at(this).collisions_addr());
    DaEnOPNeedleUD::at(this).set_unk_4cd4(value);
    DaEnOPNeedleUD::at(this).set_unk_4cd8(f32::from_bits(platform::read_u32(rel(W130_DAT_80B309CC))));
}

/// Resets the motion record of the actor through two helper routines: the first sets it up with
/// fixed bounds, and the second finishes it.
///
/// # Original
/// - Ghidra: `FUN_80ad6ca0` at `0x80AD6CA0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6ca0_FUN_80ad6ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x4CD4` is the motion record.
///
/// # Side effects
/// `0x800DB180(0,0,0,0,-22, this+0x4CD4, this, 0, 1, 0)` followed by
/// `0x800DAE80(this+0x4CD4)`.
///
/// # Safety
/// `this` must be live and both `main.dol` helpers callable.
///
/// # Confidence
/// medium - every register is set by this body, but both callees are
/// `main.dol` and unexported; their contracts come from the wave-130/133 notes.
pub unsafe fn op_needle_ud_call_800db180_and_800dae80_on_4cd4_80ad6ca0(this: usize) {
    let zero = ro_f32(F_0) as f64;
    let neg22 = ro_f32(F_NEG_22) as f64;
    // The five `fmr` moves copy f1 into f2..f4, so the first four floats are the
    // same 0.0 word.
    let _ = w101_call10_f64x5(
        W137_FN_800DB180,
        zero,
        zero,
        zero,
        zero,
        neg22,
        (this + 0x4CD4) as u32,
        this as u32,
        0,
        1,
        0,
    );
    let _ = call1(W137_FN_800DAE80, (this + 0x4CD4) as u32);
}
