//! `dEnemyCarry_c`: 8 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8009EC30
// ---------------------------------------------------------------------------

/// Publishes the `+0x414..+0x432` variant record and its two kind bytes.
///
/// The seven words are copied from `0x802F04E8..0x802F0500`; `+0x430` receives
/// the actor's `+0x348` variant byte and `+0x431` the kind byte returned by the
/// other object's `+0x60` vtable `+0x6C` slot.
///
/// # Original
/// - Ghidra: `FUN_8009ec30` at `0x8009EC30` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ec30_FUN_8009ec30.c`
/// - observed: the seven `DAT_802f04e8`..`DAT_802f0500` loads, the
///   `+0x348` byte read before them, `(**(code **)(*(int *)(param_2 + 0x60) +
///   0x6c))(param_2)`, and the ten stores from `+0x414` to `+0x432`.
///
/// # Arguments
/// - `this`: actor receiving the record.
/// - `other`: object whose kind byte is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine stores at `+0x414..+0x432` and one virtual query.
///
/// # Safety
/// `this + 0x348` and `this + 0x414 .. this + 0x433` must be writable;
/// `other + 0x60` must be a live vtable.
///
/// # Confidence
/// high - the seven source words, the two bytes and all ten stores are literal.
pub unsafe fn d_enemy_carry_set_death_info_carry_bg_in(this: usize, other: usize) {
    let variant = crate::game::layouts::DActor::at(this as usize).facing();
    let vtable = read_u32(other + 0x60) as usize;
    let kind_ptr = platform::call1(read_u32(vtable + 0x6C) as usize, other as u32) as usize;
    let kind = read_u8(kind_ptr);
    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(read_u32(W92_W_RECORD_414)));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(crate::game::layouts::AgTblW92WRecord414::at(W92_W_RECORD_414).word_4()));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(crate::game::layouts::AgTblW92WRecord414::at(W92_W_RECORD_414).word_8()));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(crate::game::layouts::AgTblW92WRecord414::at(W92_W_RECORD_414).word_c()));
    crate::game::layouts::DEn::at(this as usize).set_death_state(crate::game::layouts::AgTblW92WRecord414::at(W92_W_RECORD_414).word_10());
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(crate::game::layouts::AgTblW92WRecord414::at(W92_W_RECORD_414).word_14());
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(crate::game::layouts::AgTblW92WRecord414::at(W92_W_RECORD_414).word_18());
    crate::game::layouts::DEn::at(this as usize).set_death_variant(variant);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(kind);
}

// ---------------------------------------------------------------------------
// 0x8009ED10
// ---------------------------------------------------------------------------

/// Re-selects the `+0x391` mode from the player state and republishes it.
///
/// # Original
/// - Ghidra: `FUN_8009ed10` at `0x8009ED10` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ed10_FUN_8009ed10.c`
/// - observed: `iVar2 = FUN_8005f900((int)*(char *)(param_1 + 0x38d));`, the
///   `+0x1035 == 1` test that sets `+0x391` to `0` or `1`, the
///   `(&DAT_8042bb18)[...]` byte copied to `+0x1E7`/`+0x2D1`, the
///   `+0x178 |= 0x80` flag, `+0x175 = 9`, `FUN_800d98f0(param_1 + 0x2dc,0)` and
///   `+0x524 = 0`.
///
/// # Arguments
/// - `this`: actor whose player slot is `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One player lookup, three byte stores, one flag word, one `0x800D98F0` call
/// on the `+0x2DC` block and the `+0x524` clear.
///
/// # Safety
/// `this + 0x38D` must be a valid player slot and the returned player must have
/// a readable `+0x1035` byte (the original does not null-check).
///
/// # Confidence
/// medium - every statement is literal; the meaning of the `0x8042BB18` bytes
/// is unknown.
pub unsafe fn d_enemy_carry_initialize_state_carry(this: usize) {
    let slot = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32;
    let player = platform::call1(0x8005_F900, slot) as usize;
    let mode = if read_u8(player + 0x1035) == 1 { 0 } else { 1 };
    crate::game::layouts::DActor::at(this).set_word_391_u8(mode);
    let value = read_u8(W92_B_MODE_TABLE + mode as usize);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(value);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(value);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 0x80);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    platform::call2(0x800D_98F0, (this + 0x2DC) as u32, 0);
    crate::game::layouts::DActor::at(this).set_word_524_u8(0);
}

// ---------------------------------------------------------------------------
// 0x8009F250
// ---------------------------------------------------------------------------

/// Releases one actor node and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8009f250` at `0x8009F250` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f250_FUN_8009f250.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2))`
///   then `FUN_802b9280(param_1); return param_1;`.
///
/// # Arguments
/// - `this`: node to release, or `0`.
/// - `size`: allocation size; the free only runs when it is positive.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// One `0x8015F800` release and, for a positive size, one `0x802B9280` free.
///
/// # Safety
/// `this` must be a live object whose destructor is `0x8015F800`.
///
/// # Confidence
/// high - the null guard, the call and the free condition are literal; this is
/// the same body as [`s_f_state_virtual_id_d_en_boss_destruct`].
pub unsafe fn s_f_state_id_d_enemy_carry_destruct(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if size > 0 {
            platform::call2(0x802B_9280, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009F2B0
// ---------------------------------------------------------------------------

/// Identical sibling of [`s_f_state_id_d_enemy_carry_destruct`].
///
/// # Original
/// - Ghidra: `FUN_8009f2b0` at `0x8009F2B0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f2b0_FUN_8009f2b0.c`
/// - observed: the same null guard, `FUN_8015f800(param_1,0)`, the
///   `0 < param_2` free and `return param_1;`.
///
/// # Arguments
/// - `this`: node to release, or `0`.
/// - `size`: allocation size; the free only runs when it is positive.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// One release and, for a positive size, one free.
///
/// # Safety
/// Same contract as [`s_f_state_id_d_enemy_carry_destruct`].
///
/// # Confidence
/// high - the export is byte-for-byte the same body.
pub unsafe fn s_f_state_virtual_id_d_enemy_carry_destruct(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if size > 0 {
            platform::call2(0x802B_9280, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009F3F0
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links looking for a positive child query.
///
/// # Original
/// - Ghidra: `FUN_8009f3f0` at `0x8009F3F0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f3f0_FUN_8009f3f0.c`
/// - observed: five copies of
///   `iVar1 = (**(code **)(**(int **)(param_1 + 0x30) + 0xc))();`, the first
///   four followed by `param_1 = *(int *)(param_1 + 0x30);` when the result is
///   zero; after the fifth, the fifth link itself is passed on:
///   `param_1 = FUN_8009f3f0(*(undefined4 *)(param_1 + 0x30));`
///
/// # Arguments
/// - `this`: node whose parent chain is scanned.
///
/// # Returns
/// The last node whose parent's `+0x0C` slot returned non-zero, or the
/// recursive continuation after five links.
///
/// # Side effects
/// Calls vtable slot `+0x0C` on each visited parent.
///
/// # Safety
/// Every `+0x30` link must be null-or-readable with a readable vtable.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are literal; this is
/// the same body as [`s_f_state_virtual_id_d_en_boss_super_id`].
pub unsafe fn s_f_state_virtual_id_d_enemy_carry_super_id(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let parent = read_u32(node + 0x30) as usize;
        let vtable = read_u32(parent) as usize;
        if platform::call1(read_u32(vtable + 0x0C) as usize, parent as u32) != 0 {
            return node;
        }
        node = read_u32(node + 0x30) as usize;
    }
    platform::in_frame(0x8009_F3F0u32, || s_f_state_virtual_id_d_enemy_carry_super_id(node))
}

// ---------------------------------------------------------------------------
// 0x8009F4D0
// ---------------------------------------------------------------------------

/// Compares the tail of one path against the object's own path.
///
/// # Original
/// - Ghidra: `FUN_8009f4d0` at `0x8009F4D0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f4d0_FUN_8009f4d0.c`
/// - observed: `FUN_802e1c40(param_2,0x3a)`, the virtual
///   `(**(code **)(*param_1 + 0x20))(param_1)`, a second `FUN_802e1c40`, then
///   `FUN_802e1ab4(iVar1 + 1,param_2)` and `return iVar1 == 0;`.
///
/// # Arguments
/// - `this`: object whose vtable `+0x20` slot returns its path string.
/// - `path`: candidate path.
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Side effects
/// Calls the virtual path getter and the two string helpers.
///
/// # Safety
/// `this` must carry a readable vtable and `path` must be a NUL-terminated
/// string.
///
/// # Confidence
/// high - the same body as [`s_f_state_id_d_en_boss_is_same_name`] at a different address.
pub unsafe fn s_f_state_id_d_enemy_carry_is_same_name(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let vtable = read_u32(this) as usize;
    let object_path = platform::call1(read_u32(vtable + vslot::SF_STATE_IDCD_ENEMY_CARRY_C_GET_NAME) as usize, this as u32);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    platform::call2(0x802E_1AB4, object_colon + 1, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x8009F590
// ---------------------------------------------------------------------------

/// Forwards `(second, second, first)` to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_8009f590` at `0x8009F590` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f590_FUN_8009f590.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// The callee must accept the three integer arguments.
///
/// # Confidence
/// high - the single call and its argument order are literal.
pub unsafe fn s_f_state_id_d_enemy_carry_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x8009F5C0
// ---------------------------------------------------------------------------

/// Identical sibling of [`s_f_state_id_d_enemy_carry_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_8009f5c0` at `0x8009F5C0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f5c0_FUN_8009f5c0.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// Same contract as [`s_f_state_id_d_enemy_carry_execute_state`].
///
/// # Confidence
/// high - the export is byte-for-byte the same call.
pub unsafe fn s_f_state_id_d_enemy_carry_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
