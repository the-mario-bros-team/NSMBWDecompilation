//! `daEnSuperBigPileLeft_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DaEnSuperBigPileLeft, SuperBigPileLeftClass};

/// Class vtable of the left actor, stored at +0x60 last.
const CLASS_VTABLE: usize = 0x80B6_6DB4;
/// daEnSuperBigPile_c base vtable, stored first at +0x60.
const BASE_VTABLE: usize = 0x8030_5F10;
/// Placeholder vtable an animation holder carries before its final vtable.
const HOLDER_PLACEHOLDER_VTABLE: usize = 0x8032_95D8;
/// Final vtable written into the +0x588 animation holder.
const ANIM_HOLDER_VTABLE_A: usize = 0x8032_9578;
/// Final vtable written into the +0x5B8 animation holder.
const ANIM_HOLDER_VTABLE_B: usize = 0x8032_9548;
/// Record installed at +0x148 by 0x8008C3E0 in the entry function.
const RECORD_148: usize = 0x80B3_1BE0;
/// Record installed at +0x5F0 by 0x8008C3E0 in the entry function.
const RECORD_5F0: usize = 0x80B3_1C04;
/// First float of the +0x630 parameter block; also the animation phase.
const PARAM_0: usize = 0x80B3_1C2C;
/// Word copied to +0x634 by the entry function.
const PARAM_1: usize = 0x80B3_1C30;
/// Word copied to +0x638 by the entry function.
const PARAM_2: usize = 0x80B3_1C34;
/// Word copied to +0x63C by the entry function.
const PARAM_3: usize = 0x80B3_1C38;
/// Module data at `0x8042_9D60`.
const DATA_80429D60: usize = 0x8042_9D60;


/// Allocates the `0x6A8`-byte sibling actor with class vtable `0x80B66DB4`.
///
/// The export holds two more constructors of this exact shape at `0x80B095B0`
/// and `0x80B0B610`; only the class word at `+0x60` differs between the three.
/// The body is: allocation, base constructor, the `+0x524` model block, the
/// `+0x544` holder pair, the `+0x594`/`+0x5C4` sub-objects and the `+0x5F0`
/// controller.
///
/// # Original
/// - Ghidra: `FUN_80b08730` at `0x80B08730` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b08730_FUN_80b08730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x6A8` bytes and writes the vtable at `+0x60`.
///
/// # Safety
/// The allocator and every initialiser it calls must be callable.
///
/// # Confidence
/// high - the size, the vtable and all eleven stores are literal.
pub unsafe fn da_en_super_big_pile_left_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x6A8) as usize;
    let object_left = DaEnSuperBigPileLeft::at(object as usize);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + VPTR, BASE_VTABLE as u32);
        call1(D_HEAP_ALLOCATOR_CT, object_left.model_block_addr());
        object_left.set_unk_540(0);
        call1(MDL_CT, object_left.model_holder_addr());
        object_left.set_unk_584(0);
        platform::write_u32(object_left.anim_holder_addr() as usize, HOLDER_PLACEHOLDER_VTABLE as u32);
        object_left.set_unk_58c(0);
        object_left.set_unk_590(0);
        call1(M_ALLOCATOR_CT, object_left.unk_594_addr());
        platform::write_u32(object_left.anim_holder_addr() as usize, ANIM_HOLDER_VTABLE_A as u32);
        object_left.set_unk_5b0(0);
        object_left.set_unk_5b4(0);
        object_left.set_unk_5b8(HOLDER_PLACEHOLDER_VTABLE as u32);
        object_left.set_unk_5bc(0);
        object_left.set_unk_5c0(0);
        call1(M_ALLOCATOR_CT, object_left.unk_5c4_addr());
        object_left.set_unk_5b8(ANIM_HOLDER_VTABLE_B as u32);
        object_left.set_unk_5e0(0);
        call1(D_CC_CT, object_left.controller_addr());
        platform::write_u32(object + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
    }
    object
}

/// Entry of the sibling actor: heading `0xC000`, two controllers and the
/// four-word parameter block at `+0x630`.
///
/// # Original
/// - Ghidra: `FUN_80b08810` at `0x80B08810` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b08810_FUN_80b08810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte sibling actor.
///
/// # Side effects
/// Writes `+0x104`, installs `+0x148` and `+0x5F0` from `0x80B31BE0` and
/// `0x80B31C04`, sets `+0x68E`, writes `+0x630..+0x63C` and resets the
/// `+0x588` animation phase.
///
/// # Safety
/// Both controller blocks and the animation holder at `+0x588` must be live.
///
/// # Confidence
/// high - the two installer pairs, the four stores and the phase reset are
/// literal.
pub unsafe fn super_big_pile_left_init_80b08810(this: usize) {
    let left = DaEnSuperBigPileLeft::at(this);
    left.set_unk_104(0xC000);
    call3(
        D_CC_SET,
        left.unk_148_addr(),
        this as u32,
        crate::platform::rel(RECORD_148) as u32,
    );
    call1(D_CC_ENTRY, left.unk_148_addr());
    call3(
        D_CC_SET,
        left.controller_addr(),
        this as u32,
        crate::platform::rel(RECORD_5F0) as u32,
    );
    left.set_unk_68e(2);
    left.set_param_0(read_f32(crate::platform::rel(PARAM_0)));
    left.set_param_1(platform::read_u32(crate::platform::rel(PARAM_1)));
    left.set_param_2(platform::read_u32(crate::platform::rel(PARAM_2)));
    left.set_param_3(platform::read_u32(crate::platform::rel(PARAM_3)));
    call1(D_CC_ENTRY, left.controller_addr());
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        read_f32(crate::platform::rel(PARAM_0)) as f64,
        left.anim_holder_addr(),
        0,
    );
}

/// Sound request `0x2E9` at a random image-plane position at the actor height.
///
/// The angle comes from the actor's virtual `+0x2B0` slot and is truncated to a
/// signed halfword before the call.
///
/// # Original
/// - Ghidra: `FUN_80b08950` at `0x80B08950` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b08950_FUN_80b08950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte sibling actor.
///
/// # Side effects
/// Calls `0x80198FC0(sound manager, 0x2E9, position, angle, 0)`.
///
/// # Safety
/// The class vtable, the `+0x60` word and the sound manager must be valid.
///
/// # Confidence
/// medium - the three-part position, the sound id and the truncation are
/// literal; the virtual `+0x2B0` return type is inferred from its `f32` use.
pub unsafe fn super_big_pile_left_play_sound_2e9_80b08950(this: usize) {
    let left = DaEnSuperBigPileLeft::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X).to_bits();
    point[1] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y).to_bits();
    point[2] = left.unk_b4();
    let class = platform::read_u32(this + VPTR) as usize;
    let class_obj = SuperBigPileLeftClass::at(class as usize);
    let angle =
        call1_ret_f32(class_obj.unk_2b0() as usize, this as u32) as i32 as i16 as i32;
    // observed: `bl 0x8006A4B0` projects the point into the 8-byte record at
    // `r1 + 8`; the sound call receives that record, not the point.
    let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, projected.as_mut_ptr() as u32, point.as_ptr() as u32);
    call5(
        EN82_FN_80198FC0,
        platform::read_u32(DATA_80429D60),
        0x2E9,
        projected.as_ptr() as u32,
        angle as u32,
        0,
    );
}

/// Sound request `0x2EA` at the same random position, carrying the actor's
/// first word as the owner.
///
/// # Original
/// - Ghidra: `FUN_80b089f0` at `0x80B089F0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b089f0_FUN_80b089f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte sibling actor.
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
pub unsafe fn super_big_pile_left_play_sound_2ea_80b089f0(this: usize) {
    let left = DaEnSuperBigPileLeft::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X).to_bits();
    point[1] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y).to_bits();
    point[2] = left.unk_b4();
    let class = platform::read_u32(this + VPTR) as usize;
    let class_obj = SuperBigPileLeftClass::at(class as usize);
    let angle =
        call1_ret_f32(class_obj.unk_2b0() as usize, this as u32) as i32 as i16 as i32;
    // observed: `bl 0x8006A4B0` projects the point into the 8-byte record at
    // `r1 + 8`; the sound call receives that record, not the point.
    let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, projected.as_mut_ptr() as u32, point.as_ptr() as u32);
    call6(
        EN82_FN_801995A0,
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
/// - Ghidra: `FUN_80b08b40` at `0x80B08B40` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b08b40_FUN_80b08b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x6A8`-byte sibling actor.
///
/// # Side effects
/// Calls `0x801995A0(sound manager, 0x2EC, actor word 0, position, angle, 0)`.
///
/// # Safety
/// The class vtable and the sound manager must be valid.
///
/// # Confidence
/// medium - identical to [`super_big_pile_left_play_sound_2ea_80b089f0`]; only the sound id differs.
pub unsafe fn super_big_pile_left_play_sound_2ec_80b08b40(this: usize) {
    let left = DaEnSuperBigPileLeft::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X).to_bits();
    point[1] = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_Y).to_bits();
    point[2] = left.unk_b4();
    let class = platform::read_u32(this + VPTR) as usize;
    let class_obj = SuperBigPileLeftClass::at(class as usize);
    let angle =
        call1_ret_f32(class_obj.unk_2b0() as usize, this as u32) as i32 as i16 as i32;
    // observed: `bl 0x8006A4B0` projects the point into the 8-byte record at
    // `r1 + 8`; the sound call receives that record, not the point.
    let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, projected.as_mut_ptr() as u32, point.as_ptr() as u32);
    call6(
        EN82_FN_801995A0,
        platform::read_u32(DATA_80429D60),
        0x2EC,
        platform::read_u32(this),
        projected.as_ptr() as u32,
        angle as u32,
        0,
    );
}

/// Frees one object and returns it: `0x8015F800(object, 0)`, then the heap
/// release for a positive mode.
///
/// The first three families of this section all open with a copy of this
/// helper; it is identical to [`destroy_state_id_80b085b0`] and [`s_f_state_virtual_id_da_en_snake_block_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80b091f0` at `0x80B091F0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b091f0_FUN_80b091f0.c`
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
/// high - the guard, the two calls and the return are literal.
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_left_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Second copy of [`s_f_state_virtual_id_da_en_super_big_pile_left_destruct`], for the second state record of the same
/// family.
///
/// # Original
/// - Ghidra: `FUN_80b09250` at `0x80B09250` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b09250_FUN_80b09250.c`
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
/// Same two calls as [`s_f_state_virtual_id_da_en_super_big_pile_left_destruct`].
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - byte-for-byte the same body as [`s_f_state_virtual_id_da_en_super_big_pile_left_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_left_destruct_80b09250(this: usize, mode: i32) -> usize {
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
/// - Ghidra: `FUN_80b092b0` at `0x80B092B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b092b0_FUN_80b092b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal `0x80353C64`. Its contents are outside this REL and are not
/// claimed here.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address is only meaningful while the `main.dol` image is
/// mapped.
///
/// # Confidence
/// high - the returned word is literal; only the role of its target is
/// unknown.
pub unsafe fn return_data_80353c64_80b092b0() -> usize {
    0x8035_3C64
}

/// Constant producer returning the `main.dol` address `0x80353BE4`.
///
/// # Original
/// - Ghidra: `FUN_80b092c0` at `0x80B092C0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b092c0_FUN_80b092c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal `0x80353BE4`.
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
pub unsafe fn return_data_80353be4_80b092c0() -> usize {
    0x8035_3BE4
}

/// Five-link `+0x30` chain walker of the `0x6A8` family.
///
/// Same shape as [`s_f_state_virtual_id_da_en_barnar_super_id`]: each candidate calls its vtable slot `+0x0C`
/// with itself; a non-zero answer returns the *previous* object, and after five
/// zero answers the walk recurses on the fifth link.
///
/// # Original
/// - Ghidra: `FUN_80b093b0` at `0x80B093B0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b093b0_FUN_80b093b0.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_left_super_id(mut object: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80B0_93B0u32), || s_f_state_virtual_id_da_en_super_big_pile_left_super_id(object))
}

/// `:`-suffix name predicate of the `0x6A8` family.
///
/// Locates the last colon of the supplied name, fetches the object's own name
/// through virtual slot `+0x20`, locates its last colon, and compares the two
/// suffixes with the `strcmp`-shaped helper `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80b09490` at `0x80B09490` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b09490_FUN_80b09490.c`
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
pub unsafe fn s_f_state_id_da_en_super_big_pile_left_is_same_name(object: usize, name: usize) -> bool {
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

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80b09550` at `0x80B09550` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b09550_FUN_80b09550.c`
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
pub unsafe fn s_f_state_id_da_en_super_big_pile_left_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of [`s_f_state_id_da_en_super_big_pile_left_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b09580` at `0x80B09580` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b09580_FUN_80b09580.c`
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
/// low - identical to [`s_f_state_id_da_en_super_big_pile_left_execute_state`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_super_big_pile_left_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
