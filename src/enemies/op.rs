//! daEnOP_c: the OP enemy (unit op). Its file holds 18 functions; the class is built on dEn_c.
//! It is a grid of cells: da_en_op_create_80ad5760 sets up the grid from its task word, the cell count comes from the column and row nibbles.
//! Its state machine has a still state and a move state; the vanish state is entered and run by da_en_op_initialize_state_vanish and da_en_op_execute_state_vanish.
//! The actor carries a model, a rectangle, a grid controller, a state method, a background counter, a cell heap and an array of two element blocks.
//! Start at da_en_op_execute_state_vanish for the per-frame logic and da_en_op_c_class_init for construction.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{DBaseActor};
use crate::game::enemies::*;
use crate::game::layouts::{FBase};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnOP};
use crate::game::layouts::{OpElement};

/// `dBg_ctr_c::set( dActor_c*, float, float, float, float, void (*)( dActor_c*, dActor_c* ), void (*)( dActor_c*, dActor_c* ), void (*)( dActor_c*, dActor_c*, unsigned char ), unsigned char, unsigned char, mVec3_c* )`.
const D_BG_CTR_SET_8007FA40: usize = 0x8007_FA40;
/// `dPosGoAndComeExeFrm_c::changeStateToAccel( void )`.
const D_POS_GO_AND_COME_EXE_FRM_CHANGE_STATE_TO_ACCEL: usize = 0x800D_79B0;
/// `sStateMethodUsr_FI_c::__ct( sStateIDChkIf_c&, sStateFctIf_c&, const sStateIDIf_c& )`.
const S_STATE_METHOD_USR_FI_CT: usize = 0x8015_FC90;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_16: usize = 0x80B3_0964;
const STATE_STILL: u32 = 0x80B7_66B0;
const STATE_MOVE_NORMAL: u32 = 0x80B7_6730;
const F_0_5: usize = EN65_DAT_80B3095C;
const STATE_STILL_2: u32 = EN65_STATE_80B766B0;
const STATE_MOVE_NORMAL_2: u32 = EN65_STATE_80B76730;
const F_NEG_256: usize = W130_DAT_80B30960;
const F_16_2: usize = W130_DAT_80B30964;
const F_128: usize = W130_DAT_80B30968;
const F_NEG_128: usize = W130_DAT_80B3096C;
const F_736: usize = W130_DAT_80B30970;
const F_0: usize = W130_DAT_80B30958;


/// Restores three saved words of the object, releases its background counter, and then calls the
/// class's vanish virtual.
///
/// # Original
/// - Ghidra: `FUN_80ad5c40` at `0x80AD5C40` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5c40_FUN_80ad5c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; words at `+0x6D0..+0x6D8`, holder at `+0x5DC`.
///
/// # Side effects
/// Three word copies, one holder step and one virtual call.
///
/// # Safety
/// The vtable at `+0x60` and the holder must be valid.
///
/// # Confidence
/// medium - the stores are literal; the roles of the three source words are
/// not established.
pub unsafe fn da_en_op_initialize_state_vanish(this: usize) {
    let op = DaEnOP::at(this);
    op.set_unk_6d0(platform::read_u32(rel(EN65_DAT_80B5C238) as usize));
    op.set_unk_6d4(platform::read_u32(rel(EN65_DAT_80B5C23C) as usize));
    op.set_unk_6d8(platform::read_u32(rel(EN65_PTR_80B5C240) as usize));
    call1(D_BG_CTR_RELEASE, op.bg_ctr_addr());
    call1(vmethod(this, 0x60, 0x288), this as u32);
}

// --- 132b.8 `0x80AD5CD0` contact-mask gate and two-state emitter burst ------

/// Per-frame vanish handler. It returns at once unless one of the two contact masks meets the
/// contact words. Otherwise it integrates the rectangle through the sway helper, applies the two
/// side offsets through a class virtual, and then switches state. A zero variant nibble in the
/// spawn word switches to the still state; any other value calls one of two grid-controller
/// functions chosen by a flag bit and switches to the move state.
///
/// # Original
/// - Ghidra: `FUN_80ad5cd0` at `0x80AD5CD0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5cd0_FUN_80ad5cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x4D40`-class container; `+0x358`/`+0x35C` contact words,
///   `+0x4C2C`/`+0x4C2D` side bytes, `+0x564` display node, `+0x60` vtable.
///
/// # Side effects
/// Integrates the sway, applies two side offsets, starts or stops one display
/// node and dispatches one of the two state objects.
///
/// # Safety
/// `this`, its vtable and the mask pointer at `0x8042A078` must be live.
///
/// # Confidence
/// high - the mask read through the pointer, both `s8` side values and the
/// nibble/bit tests are literal in the export.
pub unsafe fn da_en_op_execute_state_vanish(this: usize) {
    let op = DaEnOP::at(this);
    let masks = platform::read_u32(0x8042_A078) as usize;
    let first = platform::read_u32(DActor::at(this).unk_358_addr() as usize) & platform::read_u32(masks);
    let second = platform::read_u32(this + 0x35C) & platform::read_u32(masks + 4);
    if (first | second) == 0 {
        return;
    }

    platform::in_frame(rel(0x80AD_54A0u32), || op_install_bg_ctr_with_rect_shifted_by_side_offset_80ad54a0(this));
    let scale = ro_f32(F_16);
    let side_left = scale * (op.cols() as i8 as f32);
    let side_right = scale * (op.rows() as i8 as f32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call3_f64_f64(
        platform::read_u32(vtable + vslot::DA_EN_OP_NOOP_280) as usize,
        side_left as f64,
        side_right as f64,
        this as u32,
    );

    let word = FBase::at(this).params();
    if (word >> 12) & 0xF == 0 {
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            rel(STATE_STILL),
        );
    } else if (word >> 27) & 1 == 0 {
        call1(D_POS_GO_AND_COME_EXE_FRM_CHANGE_STATE_TO_ACCEL, op.grid_ctrl_addr());
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            rel(STATE_MOVE_NORMAL),
        );
    } else {
        call1(W150_FN_800D7980, op.grid_ctrl_addr());
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            rel(STATE_MOVE_NORMAL),
        );
    }
}


/// Allocates and constructs one OP actor: its base, heap, model, rectangle, grid controller, state
/// method, background counter, cell heap and the two-block element array. Returns the new actor, or
/// 0 if the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ad4f40` at `0x80AD4F40` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4f40_FUN_80ad4f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4C30` bytes, installs the class vtable `0x80B5C250` at `+0x60`,
/// initialises the `+0x524` model block and the `+0x544` pool, fills four
/// sub-object words at `+0x564..+0x574`, initialises the `+0x57C` sub-object,
/// then creates the `+0x5DC` holder, the `+0x6DC` model block and the
/// `0x2290`-element `+0x6F8` container with `2` slots.
///
/// # Safety
/// The allocator and every sub-object initialiser must be available.
///
/// # Confidence
/// high - the size, all offsets, the vtable stores and the container call are
/// literal.
pub unsafe fn da_en_op_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x4C30) as usize;
    let op = DaEnOP::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(EN65_VT_80B5C250));
        call1(D_HEAP_ALLOCATOR_CT, op.heap_addr());
        op.set_unk_540(0);
        call1(SMDL_CT, op.model_addr());
        platform::write_u32(base + 0x560, 0);
        platform::write_u32(op.grid_ctrl_addr() as usize, rel(EN65_PTR_80B575B8));
        platform::write_u32(base + 0x568, rel(EN65_PTR_80B56E48));
        platform::write_u32(base + 0x56C, rel(EN65_PTR_80B575E8));
        platform::write_u32(base + 0x570, rel(EN65_PTR_80B57600));
        platform::write_u32(base + 0x574, op.grid_ctrl_addr());
        platform::write_u32(base + 0x578, 0);
        call4(
            S_STATE_METHOD_USR_FI_CT,
            op.state_method_addr(),
            (base + 0x568) as u32,
            (base + 0x56C) as u32,
            EN65_FN_80377A04,
        );
        platform::write_u32(op.grid_ctrl_addr() as usize, rel(EN65_PTR_80B57588));
        call1(D_BG_CTR_CT, op.bg_ctr_addr());
        call1(D_HEAP_ALLOCATOR_CT, op.cell_heap_addr());
        call5(
            CONSTRUCT_ARRAY,
            op.blocks_addr(),
            rel(EN65_FN_80AD5050),
            rel(EN65_FN_80AD51C0),
            0x2290,
            2,
        );
    }
    base
}

/// Builds the three element arrays of one element block, with 9, 54 and 4 elements.
///
/// # Original
/// - Ghidra: `FUN_80ad5050` at `0x80AD5050` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5050_FUN_80ad5050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `elements` - start of the element storage (`9` slots at `+0x000`).
///
/// # Returns
/// `elements`.
///
/// # Side effects
/// Calls `0x802DC9A0` three times: `9` slots at `+0x000`, `0x36` slots at
/// `+0x4A4` and `4` slots at `+0x207C`, all with the element
/// constructor/destructor pair `0x80AD50E0`/`0x80AD5150`.
///
/// # Safety
/// The storage must hold `9 + 0x36 + 4` elements of `0x84` bytes.
///
/// # Confidence
/// high - the three calls and their slot counts are literal.
pub unsafe fn op_construct_element_arrays_80ad5050(elements: usize) -> usize {
    call5(
        CONSTRUCT_ARRAY,
        elements as u32,
        rel(EN65_FN_80AD50E0),
        rel(EN65_FN_80AD5150),
        0x84,
        9,
    );
    call5(
        CONSTRUCT_ARRAY,
        (elements + 0x4A4) as u32,
        rel(EN65_FN_80AD50E0),
        rel(EN65_FN_80AD5150),
        0x84,
        0x36,
    );
    call5(
        CONSTRUCT_ARRAY,
        (elements + 0x207C) as u32,
        rel(EN65_FN_80AD50E0),
        rel(EN65_FN_80AD5150),
        0x84,
        4,
    );
    elements
}

/// Constructs one element: its model, its texture-pattern object and its allocator. Sets the
/// element's vtable and returns the element.
///
/// # Original
/// - Ghidra: `FUN_80ad50e0` at `0x80AD50E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad50e0_FUN_80ad50e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element` - `0x84`-byte element to initialise.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Initialises the animation object at `+0x00`, installs the interim vtable
/// `0x803295D8` at `+0x40`, clears `+0x44`/`+0x48`, initialises the `+0x4C`
/// pool, clears `+0x68`, then installs the final vtable `0x80329548`.
///
/// # Safety
/// `element` must point to `0x84` writable bytes.
///
/// # Confidence
/// medium - every store is literal, but the export prints no argument for
/// `0x80169CD0`; the element itself is used as the receiver (inferred from the
/// matching `0x80169D20(element)` in the destructor).
pub unsafe fn op_construct_element_80ad50e0(element: usize) -> usize {
    // inferred: r3 still holds the element; Ghidra dropped the argument.
    call1(MDL_CT, element as u32);
    platform::write_u32(OpElement::at(element).tex_pat_addr() as usize, EN65_VT_803295D8);
    OpElement::at(element).set_unk_44(0);
    OpElement::at(element).set_unk_48(0);
    call1(M_ALLOCATOR_CT, OpElement::at(element).pool_addr());
    OpElement::at(element).set_unk_68(0);
    platform::write_u32(OpElement::at(element).tex_pat_addr() as usize, EN65_VT_80329548);
    element
}

/// Destroys one element's texture-pattern object and model, and frees the element when the flag is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_80ad5150` at `0x80AD5150` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5150_FUN_80ad5150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element` - element to tear down.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Destroys the `+0x40` sub-object and the animation object at `+0x00`, then
/// may call the heap release `0x802B9280`.
///
/// # Safety
/// `element` must be null or a live element.
///
/// # Confidence
/// high - the two destructor calls and the flag test are literal.
pub unsafe fn op_destroy_element_free_if_flag_80ad5150(element: usize, flags: i32) -> usize {
    if element != 0 {
        call2(ANM_TEX_PAT_DT, OpElement::at(element).tex_pat_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, element as u32, 0xFFFF_FFFF);
        if flags > 0 {
            call1(DL, element as u32);
        }
    }
    element
}

/// Destroys the three element arrays of one block, and frees the block when the flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80ad51c0` at `0x80AD51C0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad51c0_FUN_80ad51c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `elements` - start of the element storage.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `elements`.
///
/// # Side effects
/// Calls `0x802DCA98` on the `4`-slot array at `+0x207C`, the `0x36`-slot
/// array at `+0x4A4` and the `9`-slot array at `+0x000`, in that order.
///
/// # Safety
/// The storage must match the one built by [`op_construct_element_arrays_80ad5050`].
///
/// # Confidence
/// high - the three calls, their order and their counts are literal.
pub unsafe fn op_destroy_element_arrays_free_if_flag_80ad51c0(elements: usize, flags: i32) -> usize {
    if elements != 0 {
        call4(
            DESTROY_ARR,
            (elements + 0x207C) as u32,
            rel(EN65_FN_80AD5150),
            0x84,
            4,
        );
        call4(
            DESTROY_ARR,
            (elements + 0x4A4) as u32,
            rel(EN65_FN_80AD5150),
            0x84,
            0x36,
        );
        call4(DESTROY_ARR, elements as u32, rel(EN65_FN_80AD5150), 0x84, 9);
        if flags > 0 {
            call1(DL, elements as u32);
        }
    }
    elements
}

/// Sets the rectangle: the first two edges to zero, the third to the first extent and the fourth to
/// the negated second extent.
///
/// # Original
/// - Ghidra: `FUN_80ad5480` at `0x80AD5480` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5480_FUN_80ad5480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - extent along the first axis.
/// - `second` - extent along the second axis; negated when stored.
/// - `this` - object holding the rectangle.
///
/// # Side effects
/// Writes `0.0` to `+0x550`/`+0x554`, `first` to `+0x558` and `-second` to
/// `+0x55C`.
///
/// # Safety
/// `this` must point to a live object.
///
/// # Confidence
/// high - four stores and the `0.0` word are literal; the caller passes
/// computed `double` values.
pub unsafe fn op_set_rect_80ad5480(first: f64, second: f64, this: usize) {
    let op = DaEnOP::at(this);
    let neutral = platform::read_u32(rel(EN65_DAT_80B30958));
    op.set_rect_a(f32::from_bits(neutral));
    op.set_rect_b(f32::from_bits(neutral));
    op.set_rect_c(first as f32);
    op.set_rect_d((-second) as f32);
}

/// Widens the rectangle by the side offset on one axis, sets the background counter with the
/// rectangle, installs its three callbacks, and enables it.
///
/// # Original
/// - Ghidra: `FUN_80ad54a0` at `0x80AD54A0` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad54a0_FUN_80ad54a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; rectangle at `+0x550`, side byte at `+0x5D9`, offset at
///   `+0x5C0`, holder at `+0x5DC`.
///
/// # Side effects
/// Expands the rectangle on one axis by the `+0x5C0` offset (chosen by the
/// `+0x5D9` byte), installs the animator through `0x8007FA40`, writes the
/// three callbacks `0x80AD53C0`/`0x80AD53F0`/`0x80AD5420` into
/// `+0x628..+0x630`, sets `+0x6AC = 1` and enables the holder.
///
/// # Safety
/// All holders and the callback addresses must be valid.
///
/// # Confidence
/// medium - every store and the call shape are literal, but the roles of the
/// three callbacks and of the two axis pairs are inferred from the offsets.
pub unsafe fn op_install_bg_ctr_with_rect_shifted_by_side_offset_80ad54a0(this: usize) {
    let op = DaEnOP::at(this);
    let offset = op.side_offset() as f64;
    let mut first = op.rect_a() as f64;
    let mut second = op.rect_b() as f64;
    let mut third = op.rect_c() as f64;
    let mut fourth = op.rect_d() as f64;
    if op.side() == 0 {
        first = (first + offset) as f32 as f64;
        third = (third + offset) as f32 as f64;
    } else {
        second = (second + offset) as f32 as f64;
        fourth = (fourth + offset) as f32 as f64;
    }
    call12_f64x4(
        D_BG_CTR_SET_8007FA40,
        first,
        second,
        third,
        fourth,
        op.bg_ctr_addr(),
        this as u32,
        rel(EN65_FN_80AD5260),
        rel(EN65_FN_80AD52C0),
        rel(EN65_FN_80AD5320),
        3,
        0,
        0,
    );
    op.set_unk_628(rel(EN65_LAB_80AD53C0));
    op.set_unk_62c(rel(EN65_LAB_80AD53F0));
    op.set_unk_630(rel(EN65_LAB_80AD5420));
    op.set_unk_6ac(1);
    call1(D_BG_CTR_ENTRY, op.bg_ctr_addr());
}

/// Stores the half extents of the scaled block and zeroes its two leading words.
///
/// # Original
/// - Ghidra: `FUN_80ad5570` at `0x80AD5570` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5570_FUN_80ad5570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - extent along the first axis.
/// - `second` - extent along the second axis.
/// - `this` - object holding the rectangle.
///
/// # Side effects
/// Writes `0.0` to `+0x6C0`/`+0x6C4` and `0.5 * first`/`0.5 * second` to
/// `+0x6C8`/`+0x6CC`.
///
/// # Safety
/// `this` must point to a live object.
///
/// # Confidence
/// high - the `0.0` and `0.5` words were read from the image and the four
/// stores are literal.
pub unsafe fn op_set_half_extents_80ad5570(first: f64, second: f64, this: usize) {
    let op = DaEnOP::at(this);
    let neutral = platform::read_u32(rel(EN65_DAT_80B30958));
    let half = ro_f32(F_0_5) as f64;
    op.set_unk_6c0(neutral);
    op.set_unk_6c4(neutral);
    op.set_unk_6c8((half * first) as f32);
    op.set_unk_6cc((half * second) as f32);
}

/// Selects the controller state from the spawn word. A zero variant nibble switches to the still
/// state; otherwise it calls one of the grid-controller functions chosen by a flag bit and switches
/// to the move state.
///
/// # Original
/// - Ghidra: `FUN_80ad55a0` at `0x80AD55A0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad55a0_FUN_80ad55a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; spawn word at `+0x04`, sub-object at `+0x564`, vtable at
///   `+0x60`.
///
/// # Side effects
/// With lane nibble `(word >> 12) & 0xF == 0` it only switches state to
/// `0x80B766B0`. Otherwise it selects the controller arm through
/// `0x800D7880`/`0x800D7980` (by bit 27 of the spawn word) and switches to
/// `0x80B76730`.
///
/// # Safety
/// The vtable and the sub-object must be valid.
///
/// # Confidence
/// high - both bit fields, the two writers and the two state addresses are
/// literal.
pub unsafe fn op_switch_to_still_or_move_state_by_params_80ad55a0(this: usize) {
    let op = DaEnOP::at(this);
    let spawn_word = crate::game::layouts::FBase::at(this as usize).params();
    let vtable = platform::read_u32(this + crate::game::layouts::DaEnOP::OFFSET_VPTR) as usize;
    if ((spawn_word >> 0x0C) & 0xF) == 0 {
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            rel(STATE_STILL_2),
        );
        return;
    }
    if ((spawn_word >> 0x1B) & 1) == 0 {
        call1(EN65_FN_800D7880, op.grid_ctrl_addr());
    } else {
        call1(EN65_FN_800D7980, op.grid_ctrl_addr());
    }
    call2(
        platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        this as u32,
        rel(STATE_MOVE_NORMAL_2),
    );
}

/// Publishes the current position for the grid, with the side offset added to x or to y.
///
/// # Original
/// - Ghidra: `FUN_80ad5630` at `0x80AD5630` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5630_FUN_80ad5630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; position at `+0xAC`, side byte at `+0x5D9`, offset at
///   `+0x5C0`.
///
/// # Side effects
/// Writes the possibly offset `x`/`z` pair and the unchanged `y` word.
///
/// # Safety
/// `this` must point to a live object.
///
/// # Confidence
/// high - the axis selection and the three stores are literal.
pub unsafe fn op_publish_position_with_side_offset_80ad5630(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let op = DaEnOP::at(this);
    let mut x = pos.x();
    let mut z = pos.y();
    let offset = op.side_offset();
    if op.side() == 0 {
        x += offset;
    } else {
        z += offset;
    }
    op.set_published_x(x);
    op.set_published_y(z);
    op.set_published_z(f32::from_bits(pos.z().to_bits()));
}

/// Builds the two corner pairs of the background counter from the rectangle and the side offset,
/// then commits the counter.
///
/// # Original
/// - Ghidra: `FUN_80ad5690` at `0x80AD5690` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5690_FUN_80ad5690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; rectangle at `+0x550`, corner defaults at
///   `+0x65C..+0x668`, side byte at `+0x5D9`, offset at `+0x5C0`.
///
/// # Side effects
/// Builds two 2-float corners (one axis replaced by the offset rectangle when
/// the side byte is zero, the other otherwise), passes them to `0x8007FCC0`
/// and commits the holder with `0x8007FDA0`.
///
/// # Safety
/// The rectangle, the defaults and the holder must be valid.
///
/// # Confidence
/// high - the branch and the two vector arguments are literal; only the
/// holder-call roles are inferred from the call shape.
pub unsafe fn op_build_bg_corners_and_commit_80ad5690(this: usize) {
    let op = DaEnOP::at(this);
    let offset = op.side_offset();
    let mut first_x = op.unk_65c();
    let mut first_y = op.unk_660();
    let mut second_x = op.unk_664();
    let mut second_y = op.unk_668();
    if op.side() == 0 {
        first_x = op.rect_a() + offset;
        second_x = op.rect_c() + offset;
    } else {
        first_y = op.rect_b() + offset;
        second_y = op.rect_d() + offset;
    }
    let first = GuestLocal::new([first_x, first_y]);
    let second = GuestLocal::new([second_x, second_y]);
    call4(
        EN65_FN_8007FCC0,
        op.bg_ctr_addr(),
        first.as_ptr() as u32,
        second.as_ptr() as u32,
        0,
    );
    call1(D_BG_CTR_CALC, op.bg_ctr_addr());
}

/// Full destructor of the OP actor. Tears down the element blocks, the cell heap, the background
/// counter, the state method, the model and the base actor, and frees the object when the flag is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_80ad5e70` at `0x80AD5E70` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5e70_FUN_80ad5e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys the `0x2290 x 2` container at `+0x6F8` with the array destructor
/// `0x80AD51C0`, the `+0x6DC` model block, the `+0x5DC` holder, releases the
/// `+0x57C` sub-object, destroys the `+0x544` pool and the `+0x524` model
/// block, runs the base teardown and may release the allocation.
///
/// # Safety
/// `this` must be a live object of this class.
///
/// # Confidence
/// high - every teardown call and the release flag are literal.
pub unsafe fn da_en_op_destruct(this: usize, flags: i32) -> usize {
    let op = DaEnOP::at(this);
    if this != 0 {
        // observed: the export tests `this + 0x6DC`, which is always non-null.
        if op.cell_heap_addr() as usize != 0 {
            call4(
                DESTROY_ARR,
                op.blocks_addr(),
                rel(EN65_FN_80AD51C0),
                0x2290,
                2,
            );
            call2(D_HEAP_ALLOCATOR_DT, op.cell_heap_addr(), 0xFFFF_FFFF);
        }
        call2(D_BG_CTR_DT, op.bg_ctr_addr(), 0xFFFF_FFFF);
        // observed: two guards, a null `this` check (`-0x564`) and `+0x57C`.
        if this != 0usize.wrapping_sub(0x564) && op.state_method_addr() as usize != 0 {
            call2(S_STATE_METHOD_DT, op.state_method_addr(), 0);
        }
        call2(SMDL_DT, op.model_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, op.heap_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if flags > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}

/// Destroys a state object and frees it when the flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80ad6200` at `0x80AD6200` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6200_FUN_80ad6200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy; may be null.
/// - `flags` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `this`, as the deleting-destructor convention requires.
///
/// # Side effects
/// Runs the base destructor and, for `flags > 0`, frees the object.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, the base call and the guarded release are literal.
pub unsafe fn s_f_state_virtual_id_da_en_op_destruct(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if flags > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Forwards the state's execute call through the state's vtable.
///
/// # Original
/// - Ghidra: `FUN_80ad6320` at `0x80AD6320` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6320_FUN_80ad6320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target and the words' roles are not
/// established, and the hidden `r12` this-adjust is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_op_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards the state's finalize call through the state's vtable.
///
/// # Original
/// - Ghidra: `FUN_80ad6350` at `0x80AD6350` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6350_FUN_80ad6350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_op_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_op_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Sets up one grid actor from its task word. It loads the grid controller parameters, clamps the
/// column and row counts to at least two, sets the extents and the visible size, and emits the cell
/// records. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_80ad5760` at `0x80AD5760` (500 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ad5760_FUN_80ad5760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawned grid actor; `+4` is the task word, `+0x564` the grid
///   parameters, `+0x4C2C`/`+0x4C2D` the column/row counts, `+0x6DC` the cell
///   emitter and `+0x6D0..+0x6D8` the copied three-word block.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Writes `+0xB4 = -256`, installs the five nibble parameters, clamps both
/// counts to at least 2, derives the two grid extents, runs the three spawn
/// helpers and the `+0x280` vtable call, writes the `0x80B3096*`/`0x80B30970`
/// offsets, copies the `0x80B5C22C` block and emits the cell record through
/// `0x800BFC60`.
///
/// # Safety
/// The `+0x60` vtable and its `+0x280`/`+0x28C`/`+0x290` slots must be live.
///
/// # Confidence
/// high - every shift, clamp and constant is literal; the two `psq_st qr0`
/// pairs only spill `f31`/`f30`.
pub unsafe fn da_en_op_create_80ad5760(this: usize) -> i32 {
    let op = DaEnOP::at(this);
    let task = platform::read_u32(this + 4);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(ro_f32(F_NEG_256));
    call6(
        W130_FN_800D77D0,
        op.grid_ctrl_addr(),
        (task >> 12) & 0xF,
        (task >> 24) & 3,
        (task >> 16) & 0xF,
        (task >> 20) & 0xF,
        (task >> 8) & 3,
    );

    // 0x80AD57C0: `((task & 0xF) + 1)` clamped to a minimum of two columns.
    let columns = ((task & 0xF) + 1) as u8;
    op.set_cols(columns);
    if (columns as i8 as i32) < 2 {
        op.set_cols(2);
    }
    // 0x80AD57E4: the same clamp for the row count from bits 4..7.
    let rows = (((task >> 4) & 0xF) + 1) as u8;
    op.set_rows(rows);
    if (rows as i8 as i32) < 2 {
        op.set_rows(2);
    }

    // 0x80AD580C: the two extents are `16 * count`.
    let cell = ro_f32(F_16_2);
    let extent_x = cell * op.cols() as i8 as f32;
    let extent_z = cell * op.rows() as i8 as f32;
    call3_f64_f64(rel(W130_FN_80AD5480), extent_x as f64, extent_z as f64, this as u32);
    call1(rel(W130_FN_80AD54A0), this as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DaEnOP::OFFSET_VPTR) as usize;
    let _ = call3_f64_f64(
        platform::read_u32(vtable + vslot::DA_EN_OP_NOOP_280) as usize,
        extent_x as f64,
        extent_z as f64,
        this as u32,
    );
    call3_f64_f64(rel(W130_FN_80AD5570), extent_x as f64, extent_z as f64, this as u32);

    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(ro_f32(F_128));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(ro_f32(F_NEG_128));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(ro_f32(F_736));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(ro_f32(F_736));

    // 0x80AD58C0: 12-byte block copied from the in-REL data word triple.
    op.set_unk_6d0(platform::read_u32(rel(W130_DAT_80B5C22C)));
    op.set_unk_6d4(platform::read_u32(rel(W130_DAT_80B5C230)));
    op.set_unk_6d8(platform::read_u32(rel(W130_DAT_80B5C234)));

    // 0x80AD58E4: `0x290` first, then `0x28C` (the export's order).
    let vtable = platform::read_u32(this + crate::game::layouts::DaEnOP::OFFSET_VPTR) as usize;
    let cells = call1(platform::read_u32(vtable + vslot::DA_EN_OP_RETURN_ZERO_290) as usize, this as u32);
    let kind = call1(platform::read_u32(vtable + vslot::DA_EN_OP_RETURN_ZERO_28C) as usize, this as u32) & 0xFFFF;
    let _ = w130_call6_f64(
        W130_FN_800BFC60,
        ro_f32(F_0) as f64,
        op.cell_heap_addr(),
        op.cols() as i8 as i32 as u32,
        op.rows() as i8 as i32 as u32,
        kind,
        cells,
    );
    1
}
