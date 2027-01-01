//! `daEnSuperBigPileRight_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DaEnSuperBigPileRight, SuperBigPileRightClass};

/// Class vtable of the right actor, stored at +0x60 last.
const CLASS_VTABLE: usize = 0x80B6_71AC;
/// daEnSuperBigPile_c base vtable, stored first at +0x60.
const BASE_VTABLE: usize = 0x8030_5F10;
/// Record installed at +0x148 by 0x8008C3E0 in the entry function.
const RECORD_148: usize = 0x80B3_1C70;
/// Record installed at +0x5F0 by 0x8008C3E0 in the entry function.
const RECORD_5F0: usize = 0x80B3_1C94;
/// Float 16.0 written to +0x630 by the entry function.
const PARAM_0: usize = 0x80B3_1CBC;
/// Float -16.0 written to +0x634 by the entry function.
const PARAM_1: usize = 0x80B3_1CC0;
/// Float 1.0 written to +0x638; also the animation phase restart value.
const PARAM_2: usize = 0x80B3_1CC4;
/// Float -1.0 written to +0x63C by the entry function.
const PARAM_3: usize = 0x80B3_1CC8;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9578`.
const VTABLE_80329578: u32 = 0x8032_9578;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: u32 = 0x8032_9548;
/// Module data at `0x8042_9D60`.
const DATA_80429D60: usize = 0x8042_9D60;


/// Allocates the `0x6A8`-byte actor and installs class vtable `0x80B671AC`.
///
/// The store list is identical to [`da_en_super_big_pile_left_c_class_init`], the wave-82 sibling whose
/// only difference is the class word `0x80B66DB4`. The body is: allocation,
/// base constructor, the `+0x524` model block, the `+0x544` holder pair, the
/// `+0x594`/`+0x5C4` sub-objects and the `+0x5F0` controller.
///
/// # Original
/// - Ghidra: `FUN_80b095b0` at `0x80B095B0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b095b0_FUN_80b095b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x6A8` bytes and initialises five embedded blocks.
///
/// # Safety
/// The allocator and every initialiser it calls must be callable.
///
/// # Confidence
/// high - the size, the vtable and all the stores are literal.
pub unsafe fn da_en_super_big_pile_right_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x6A8) as usize;
    let object_right = DaEnSuperBigPileRight::at(object as usize);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + VPTR, BASE_VTABLE as u32);
        call1(D_HEAP_ALLOCATOR_CT, object_right.model_block_addr());
        object_right.set_unk_540(0);
        call1(MDL_CT, object_right.model_holder_addr());
        object_right.set_unk_584(0);
        platform::write_u32(object_right.anim_holder_addr() as usize, VTABLE_803295D8);
        object_right.set_unk_58c(0);
        object_right.set_unk_590(0);
        call1(M_ALLOCATOR_CT, object_right.unk_594_addr());
        platform::write_u32(object_right.anim_holder_addr() as usize, VTABLE_80329578);
        object_right.set_unk_5b0(0);
        object_right.set_unk_5b4(0);
        object_right.set_unk_5b8(VTABLE_803295D8);
        object_right.set_unk_5bc(0);
        object_right.set_unk_5c0(0);
        call1(M_ALLOCATOR_CT, object_right.unk_5c4_addr());
        object_right.set_unk_5b8(VTABLE_80329548);
        object_right.set_unk_5e0(0);
        call1(D_CC_CT, object_right.controller_addr());
        platform::write_u32(object + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
    }
    object
}

/// Entry of the `0x6A8` actor: heading `0x4000`, two installed records, the
/// `+0x630` parameter block and a `1.0` animation phase.
///
/// Counterpart of [`super_big_pile_left_init_80b08810`]: the same two `0x8008C3E0`/`0x8008C330`
/// installer pairs, but seeded from `0x80B31C70`/`0x80B31C94` and with the
/// four floats `16.0`, `-16.0`, `1.0`, `-1.0`.
///
/// # Original
/// - Ghidra: `FUN_80b09690` at `0x80B09690` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b09690_FUN_80b09690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte actor.
///
/// # Side effects
/// Writes `+0x104`, installs `+0x148` and `+0x5F0`, sets `+0x68E = 2`, writes
/// `+0x630..+0x63C` and restarts the `+0x588` phase at `1.0`.
///
/// # Safety
/// Both controller blocks and the `+0x588` animation holder must be live.
///
/// # Confidence
/// high - the two installer pairs, the four stores and the phase reset are
/// literal.
pub unsafe fn super_big_pile_right_init_80b09690(this: usize) {
    let right = DaEnSuperBigPileRight::at(this);
    right.set_unk_104(0x4000);
    call3(
        D_CC_SET,
        right.unk_148_addr(),
        this as u32,
        crate::platform::rel(RECORD_148) as u32,
    );
    call1(D_CC_ENTRY, right.unk_148_addr());
    call3(
        D_CC_SET,
        right.controller_addr(),
        this as u32,
        crate::platform::rel(RECORD_5F0) as u32,
    );
    right.set_unk_68e(2);
    right.set_param_0(read_f32(crate::platform::rel(PARAM_0)));
    right.set_param_1(read_f32(crate::platform::rel(PARAM_1)));
    right.set_param_2(read_f32(crate::platform::rel(PARAM_2)));
    right.set_param_3(read_f32(crate::platform::rel(PARAM_3)));
    call1(D_CC_ENTRY, right.controller_addr());
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        read_f32(crate::platform::rel(PARAM_2)) as f64,
        right.anim_holder_addr(),
        0,
    );
}

/// Sound request `0x2E9` at a random image-plane position at the actor height.
///
/// The angle comes from the actor's virtual `+0x2B0` slot and is truncated to a
/// signed halfword before the call. Same wrapper as [`super_big_pile_left_play_sound_2e9_80b08950`].
///
/// # Original
/// - Ghidra: `FUN_80b097d0` at `0x80B097D0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b097d0_FUN_80b097d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte actor.
///
/// # Side effects
/// Calls `0x80198FC0(sound manager, 0x2E9, position, angle, 0)`.
///
/// # Safety
/// The class vtable, the `+0x60` word and the sound manager must be valid.
///
/// # Confidence
/// medium - the position, the sound id and the truncation are literal; the
/// virtual `+0x2B0` return type is inferred from its `f32` use.
pub unsafe fn super_big_pile_right_play_sound_2e9_80b097d0(this: usize) {
    let right = DaEnSuperBigPileRight::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X).to_bits();
    point[1] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y).to_bits();
    point[2] = right.unk_b4();
    let class = platform::read_u32(this + VPTR) as usize;
    let class_obj = SuperBigPileRightClass::at(class as usize);
    let angle =
        call1_ret_f32(class_obj.unk_2b0() as usize, this as u32) as i32 as i16 as i32;
    // observed: `bl 0x8006A4B0` projects the point into the 8-byte record at
    // `r1 + 8`; the sound call receives that record, not the point.
    let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, projected.as_mut_ptr() as u32, point.as_ptr() as u32);
    call5(
        FN_80198FC0,
        platform::read_u32(DATA_80429D60),
        0x2E9,
        projected.as_ptr() as u32,
        angle as u32,
        0,
    );
}

/// Sound request `0x2EA` at the same random position, carrying the actor's
/// first word as the owner. Same wrapper as [`super_big_pile_left_play_sound_2ea_80b089f0`].
///
/// # Original
/// - Ghidra: `FUN_80b09870` at `0x80B09870` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b09870_FUN_80b09870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte actor.
///
/// # Side effects
/// Calls `0x801995A0(sound manager, 0x2EA, actor word 0, position, angle, 0)`.
///
/// # Safety
/// The class vtable and the sound manager must be valid.
///
/// # Confidence
/// medium - every argument is literal; the role of the actor's first word is
/// not established.
pub unsafe fn super_big_pile_right_play_sound_2ea_80b09870(this: usize) {
    let right = DaEnSuperBigPileRight::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X).to_bits();
    point[1] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y).to_bits();
    point[2] = right.unk_b4();
    let class = platform::read_u32(this + VPTR) as usize;
    let class_obj = SuperBigPileRightClass::at(class as usize);
    let angle =
        call1_ret_f32(class_obj.unk_2b0() as usize, this as u32) as i32 as i16 as i32;
    // observed: `bl 0x8006A4B0` projects the point into the 8-byte record at
    // `r1 + 8`; the sound call receives that record, not the point.
    let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, projected.as_mut_ptr() as u32, point.as_ptr() as u32);
    call6(
        FN_801995A0,
        platform::read_u32(DATA_80429D60),
        0x2EA,
        platform::read_u32(this),
        projected.as_ptr() as u32,
        angle as u32,
        0,
    );
}

/// Sound request `0x2EC`, the third copy of the random-position wrapper.
///
/// # Original
/// - Ghidra: `FUN_80b099c0` at `0x80B099C0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b099c0_FUN_80b099c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte actor.
///
/// # Side effects
/// Calls `0x801995A0(sound manager, 0x2EC, actor word 0, position, angle, 0)`.
///
/// # Safety
/// The class vtable and the sound manager must be valid.
///
/// # Confidence
/// medium - identical to [`super_big_pile_right_play_sound_2ea_80b09870`]; only the sound id differs.
pub unsafe fn super_big_pile_right_play_sound_2ec_80b099c0(this: usize) {
    let right = DaEnSuperBigPileRight::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X).to_bits();
    point[1] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y).to_bits();
    point[2] = right.unk_b4();
    let class = platform::read_u32(this + VPTR) as usize;
    let class_obj = SuperBigPileRightClass::at(class as usize);
    let angle =
        call1_ret_f32(class_obj.unk_2b0() as usize, this as u32) as i32 as i16 as i32;
    // observed: `bl 0x8006A4B0` projects the point into the 8-byte record at
    // `r1 + 8`; the sound call receives that record, not the point.
    let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, projected.as_mut_ptr() as u32, point.as_ptr() as u32);
    call6(
        FN_801995A0,
        platform::read_u32(DATA_80429D60),
        0x2EC,
        platform::read_u32(this),
        projected.as_ptr() as u32,
        angle as u32,
        0,
    );
}

/// Destructor of the `0x6A8` actor: releases the five embedded blocks, then
/// the base object, and the heap block for a positive mode.
///
/// # Original
/// - Ghidra: `FUN_80b09dd0` at `0x80B09DD0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b09dd0_FUN_80b09dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor to destroy; may be null.
/// - `mode` - when positive, the actor is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases `+0x5F0`, `+0x5B8`, `+0x588`, `+0x544` and `+0x524` with `-1`, runs
/// `0x80095130(this, 0)` and, for a positive mode, `0x80162920(this)`.
///
/// # Safety
/// Every embedded holder must be live; `this` may be null.
///
/// # Confidence
/// high - the five release calls and the guard are literal.
pub unsafe fn super_big_pile_right_destruct_80b09dd0(this: usize, mode: i32) -> usize {
    let right = DaEnSuperBigPileRight::at(this);
    if this != 0 {
        call2(D_CC_DT, right.controller_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_PAT_DT, (this + DaEnSuperBigPileRight::OFFSET_UNK_5B8) as u32, 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, right.anim_holder_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, right.model_holder_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, right.model_block_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}

/// Frees one object and returns it - first record of the `0x5E0` family.
///
/// # Original
/// - Ghidra: `FUN_80b0a050` at `0x80B0A050` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a050_FUN_80b0a050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and, for a positive `mode`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - identical to [`s_f_state_virtual_id_da_en_super_big_pile_left_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_right_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Second copy of [`s_f_state_virtual_id_da_en_super_big_pile_right_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80b0a0b0` at `0x80B0A0B0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a0b0_FUN_80b0a0b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Same two calls as [`s_f_state_virtual_id_da_en_super_big_pile_right_destruct`].
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - byte-for-byte the same body as [`s_f_state_virtual_id_da_en_super_big_pile_right_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_right_destruct_80b0a0b0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Constant producer returning the `main.dol` address `0x80353C64`.
///
/// # Original
/// - Ghidra: `FUN_80b0a110` at `0x80B0A110` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a110_FUN_80b0a110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal `0x80353C64`, the same word [`return_data_80353c64_80b092b0`] returns.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address is only meaningful while the `main.dol` image is
/// mapped.
///
/// # Confidence
/// high - the returned word is literal; the target role is unknown.
pub unsafe fn return_data_80353c64_80b0a110() -> usize {
    0x8035_3C64
}

/// Constant producer returning the `main.dol` address `0x80353BE4`.
///
/// # Original
/// - Ghidra: `FUN_80b0a120` at `0x80B0A120` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a120_FUN_80b0a120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal `0x80353BE4`, the same word [`return_data_80353be4_80b092c0`] returns.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address is only meaningful while the `main.dol` image is
/// mapped.
///
/// # Confidence
/// high - the returned word is literal; the target role is unknown.
pub unsafe fn return_data_80353be4_80b0a120() -> usize {
    0x8035_3BE4
}

/// Five-link `+0x30` chain walker of the `0x5E0` family.
///
/// Same shape as [`s_f_state_virtual_id_da_en_super_big_pile_left_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80b0a210` at `0x80B0A210` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a210_FUN_80b0a210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The matching object, or the recursive result past five links.
///
/// # Side effects
/// Virtual calls only.
///
/// # Safety
/// Every link and its vtable must be readable.
///
/// # Confidence
/// high - the unrolled window, the predicate slot and the recursion are
/// literal.
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_right_super_id(mut object: usize) -> usize {
    // observed: five inlined predicate checks followed by one recursion.
    for _ in 0..5 {
        let child = AgOwnerChainNode::at(object).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = AgOwnerChainNode::at(object).owner() as usize;
    }
    platform::in_frame(crate::platform::rel(0x80B0_A210u32), || s_f_state_virtual_id_da_en_super_big_pile_right_super_id(object))
}

/// `:`-suffix name predicate of the `0x5E0` family.
///
/// # Original
/// - Ghidra: `FUN_80b0a2f0` at `0x80B0A2F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a2f0_FUN_80b0a2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through virtual slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// One virtual call and two string-helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable readable.
///
/// # Confidence
/// medium - the flow is literal, but the two string helpers are identified by
/// their call shape rather than by name.
pub unsafe fn s_f_state_id_da_en_super_big_pile_right_is_same_name(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(STRRCHR, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(STRRCHR, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(STRCMP, (second + 1) as u32, rhs as u32) == 0
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC` (`0x5E0` family).
///
/// # Original
/// - Ghidra: `FUN_80b0a3b0` at `0x80B0A3B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a3b0_FUN_80b0a3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_super_big_pile_right_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of [`s_f_state_id_da_en_super_big_pile_right_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b0a3e0` at `0x80B0A3E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a3e0_FUN_80b0a3e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`s_f_state_id_da_en_super_big_pile_right_execute_state`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_super_big_pile_right_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
