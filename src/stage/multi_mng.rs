//! `dMultiMng_c`: 10 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBg, DMultiMng};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CE800
// ---------------------------------------------------------------------------

/// Installs the player-stat record's vtable and publishes it globally.
///
/// # Original
/// - Ghidra: `FUN_800ce800` at `0x800CE800` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce800_FUN_800ce800.c`
/// - observed: `*param_1 = &DAT_803179b0;` and
///   `*(undefined4 **)(unaff_r13 + -0x56d0) = param_1;`.
///
/// # Arguments
/// - `this`: record being constructed.
///
/// # Side effects
/// Writes the vtable at `+0` and publishes `this` through `r13-0x56D0`.
///
/// # Confidence
/// high - the vtable, the global slot and the argument are literal.
pub unsafe fn d_multi_mng_construct(this: usize) {
    DMultiMng::at(this).set_unk_0(W48_STATS_VTABLE as u32);
    write_u32(W48_G_PLAYER_STATS, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800CE820
// ---------------------------------------------------------------------------

/// Releases the player-stat record when the release depth is positive.
///
/// The export prints `FUN_802b9280()` without operands; the sibling release
/// helpers in this file pass the object, so the same argument is restored.
///
/// # Original
/// - Ghidra: `FUN_800ce820` at `0x800CE820` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce820_FUN_800ce820.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }`
///   then `return param_1;`.
///
/// # Arguments
/// - `this`: record to release.
/// - `release`: release depth; only a positive value frees.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A positive `release` hands `this` to the allocator.
///
/// # Confidence
/// medium - the guard is literal; the free argument is dropped by the export
/// and restored from [`DELETE_ONE`]'s other call sites.
pub unsafe fn d_multi_mng_destruct(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        platform::call1(DELETE_ONE, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CE860
// ---------------------------------------------------------------------------

/// Clears the four per-player counter arrays and the four player-flag bytes.
///
/// The four arrays are `+0x18`, `+0x28`, `+0x38` and `+0x48`, each holding one
/// `i32` per player (`+0x18`, `+0x1C`, `+0x20`, `+0x24`, then the next array).
/// Bytes `+0x58..+0x5C` hold one flag per player. The export interleaves the
/// arrays column by column; the order is preserved below.
///
/// # Original
/// - Ghidra: `FUN_800ce860` at `0x800CE860` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce860_FUN_800ce860.c`
/// - observed: twenty stores, `+0x18`/`+0x28`/`+0x48`/`+0x38`, the byte
///   `+0x58`, then `+0x1C`/`+0x2C`/`+0x4C`/`+0x3C`, `+0x59`, and so on.
///
/// # Arguments
/// - `this`: player-stat record.
///
/// # Side effects
/// Twenty clears: sixteen words and four bytes.
///
/// # Confidence
/// high - every offset and store is literal.
pub unsafe fn d_multi_mng_init_stage(this: usize) {
    let multi_mng = DMultiMng::at(this);
    multi_mng.set_unk_18(0);
    multi_mng.set_unk_28(0);
    multi_mng.set_unk_48(0);
    multi_mng.set_unk_38(0);
    multi_mng.set_unk_58(0);
    multi_mng.set_unk_1c(0);
    multi_mng.set_unk_2c(0);
    multi_mng.set_unk_4c(0);
    multi_mng.set_unk_3c(0);
    multi_mng.set_unk_59(0);
    multi_mng.set_unk_20(0);
    multi_mng.set_unk_30(0);
    multi_mng.set_unk_50(0);
    multi_mng.set_unk_40(0);
    multi_mng.set_unk_5a(0);
    multi_mng.set_unk_24(0);
    multi_mng.set_unk_34(0);
    multi_mng.set_unk_54(0);
    multi_mng.set_unk_44(0);
    multi_mng.set_unk_5b(0);
}

// ---------------------------------------------------------------------------
// 0x800CE8C0
// ---------------------------------------------------------------------------

/// Plays sound `183` (the clap) at the middle of the camera's view.
///
/// The camera owner at `r13-0x5880` supplies `+0x38`/`+0x3C` (position) and
/// `+0x40`/`+0x44` (step). The point is `x + step_x * k` and
/// `y - step_y * k` with `k` from `r2-0x66D0`, converted by `0x8006A3F0` and
/// handed to the draw manager as kind `0xB7`.
///
/// The export declares no parameters, but every caller passes the player-stat
/// record; the body never reads it.
///
/// # Original
/// - Ghidra: `FUN_800ce8c0` at `0x800CE8C0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce8c0_FUN_800ce8c0.c`
/// - observed: `local_c = *(float *)(iVar1 + 0x3c) - *(float *)(iVar1 + 0x44) *
///   *(float *)(unaff_r2 + -0x66d0);` and the mirrored `local_10`, then
///   `FUN_8006a3f0(auStack_18,&local_10); FUN_80198c30(uVar2,0xb7,auStack_18,0);`.
///
/// # Arguments
/// None are read.
///
/// # Side effects
/// Calls the point conversion and the `0xB7` draw/effect dispatch.
///
/// # Safety
/// The camera owner, the draw manager and `0x8006A3F0` must be live.
///
/// # Confidence
/// medium - the arithmetic, constants and calls are literal; the two global
/// roles are inferred from the read/write sites.
pub unsafe fn d_multi_mng_set_clap_se() {
    let camera = read_u32(W48_G_CAMERA) as usize;
    let scale = read_f32(W48_F_OFFSET_SCALE);
    let mut source = crate::platform::GuestLocal::new( [0u32;
 2]);
    source[0] = (DBg::at(camera as usize).unk_38() + DBg::at(camera as usize).unk_40() * scale).to_bits();
    source[1] = (DBg::at(camera as usize).unk_3c() - DBg::at(camera as usize).unk_44() * scale).to_bits();
    let mut point = crate::platform::GuestLocal::new( [0u32;
 2]);
    platform::call2(
        W48_POINT_CONVERT,
        point.as_mut_ptr() as u32,
        source.as_ptr() as u32,
    );
    platform::call4(
        W48_EFFECT_DRAW,
        read_u32(W48_G_DRAW_MANAGER),
        0xb7,
        point.as_ptr() as u32,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800CE940
// ---------------------------------------------------------------------------

/// Stores one per-player id word at `+8 + slot * 4`.
///
/// The two callers (`0x80102260`, `0x8010B5F0`) pass a value from the
/// `0x80354E90` table, so this is the per-player character/colour slot.
///
/// # Original
/// - Ghidra: `FUN_800ce940` at `0x800CE940` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce940_FUN_800ce940.c`
/// - observed: `*(undefined4 *)(param_1 + param_3 * 4 + 8) = param_2;`.
///
/// # Arguments
/// - `this`: player-stat record.
/// - `value`: word to store.
/// - `slot`: player slot (`0..3`).
///
/// # Side effects
/// One word store.
///
/// # Confidence
/// high - the store is literal; the table source is inferred from the callers.
pub unsafe fn d_multi_mng_set_rest(this: usize, value: u32, slot: u32) {
    crate::game::layouts::RecDMultiMngSetRestThis::at(this as usize).set_slots(slot as usize, value);
}

// ---------------------------------------------------------------------------
// 0x800CE950
// ---------------------------------------------------------------------------

/// Adds to one player's score and clamps it at `1_000_000`.
///
/// The player id is normalised in place first through `0x80060170`, then the
/// `+0x18` array entry is incremented. The export compares as a signed
/// integer, which is preserved here.
///
/// # Original
/// - Ghidra: `FUN_800ce950` at `0x800CE950` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce950_FUN_800ce950.c`
/// - observed: `local_18[0] = param_3; FUN_80060170(local_18);` then
///   `*(int *)(param_1 + local_18[0] * 4 + 0x18) += param_2;` and the
///   `1000000 < ...` clamp to `1000000`.
///
/// # Arguments
/// - `this`: player-stat record.
/// - `amount`: score delta.
/// - `player`: player id, normalised by `0x80060170`.
///
/// # Side effects
/// Read-modify-write of the player's `+0x18` score word; may call the
/// normaliser.
///
/// # Confidence
/// high - the call, the array index and the clamp are literal.
pub unsafe fn d_multi_mng_add_score(this: usize, amount: i32, player: u32) {
    let mut slot = crate::platform::GuestLocal::new( player);
    platform::call1(W48_PLAYER_INDEX_FIX, (slot.as_mut_ptr() as *mut u32) as u32);
    let entry = this + *slot as usize * 4 + 0x18;
    let total = read_i32(entry).wrapping_add(amount);
    let clamped = if total > 1_000_000 { 1_000_000 } else { total };
    write_u32(entry, clamped as u32);
}

// ---------------------------------------------------------------------------
// 0x800CE9D0
// ---------------------------------------------------------------------------

/// Increments one player's `+0x28` counter.
///
/// # Original
/// - Ghidra: `FUN_800ce9d0` at `0x800CE9D0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce9d0_FUN_800ce9d0.c`
/// - observed: `FUN_80060170(local_18);` then
///   `*(int *)(param_1 + local_18[0] * 4 + 0x28) += 1;`.
///
/// # Arguments
/// - `this`: player-stat record.
/// - `player`: player id, normalised by `0x80060170`.
///
/// # Side effects
/// Increments one word.
///
/// # Confidence
/// high - the call and the increment are literal.
pub unsafe fn d_multi_mng_inc_coin(this: usize, player: u32) {
    let mut slot = crate::platform::GuestLocal::new( player);
    platform::call1(W48_PLAYER_INDEX_FIX, (slot.as_mut_ptr() as *mut u32) as u32);
    let entry = this + *slot as usize * 4 + 0x28;
    write_u32(entry, read_u32(entry).wrapping_add(1));
}

// ---------------------------------------------------------------------------
// 0x800CEA20
// ---------------------------------------------------------------------------

/// Increments one player's `+0x38` counter.
///
/// # Original
/// - Ghidra: `FUN_800cea20` at `0x800CEA20` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cea20_FUN_800cea20.c`
/// - observed: `FUN_80060170(local_18);` then
///   `*(int *)(param_1 + local_18[0] * 4 + 0x38) += 1;`.
///
/// # Arguments
/// - `this`: player-stat record.
/// - `player`: player id, normalised by `0x80060170`.
///
/// # Side effects
/// Increments one word.
///
/// # Confidence
/// high - the call and the increment are literal.
pub unsafe fn d_multi_mng_inc_enemy_down(this: usize, player: u32) {
    let mut slot = crate::platform::GuestLocal::new( player);
    platform::call1(W48_PLAYER_INDEX_FIX, (slot.as_mut_ptr() as *mut u32) as u32);
    let entry = this + *slot as usize * 4 + 0x38;
    write_u32(entry, read_u32(entry).wrapping_add(1));
}

// ---------------------------------------------------------------------------
// 0x800CEA70
// ---------------------------------------------------------------------------

/// Awards points to one player and spawns the matching score balloon.
///
/// Only runs while both the `0x10` and `0x40` bits of `r13-0x5700` are set.
/// The point tiers `2`, `3`, `5`, `10`, `0xF` and `0x14` map to balloon kinds
/// `0x15..0x1A`; every other value only bumps the `+0x48` counter. The balloon
/// is positioned at the player object's `+0xAC`, `+0xB0 + 0x1030`, `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_800cea70` at `0x800CEA70` (268 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cea70_FUN_800cea70.c`
/// - observed: the two `-0x5700` mask tests, the `param_3 == 2/3/5/10/0xf/0x14`
///   ladder, `FUN_8005fb90(param_2)`, the three player-object loads and
///   `FUN_800b3540(&local_18,iVar2,param_2,0);`.
///
/// # Arguments
/// - `this`: player-stat record.
/// - `player`: player id used for the `+0x48` counter and the actor lookup.
/// - `points`: point tier (also the counter delta).
///
/// # Side effects
/// Adds to the `+0x48` counter, calls the player lookup and may spawn a
/// fukidashi balloon through `0x800B3540`.
///
/// # Safety
/// The mode globals, the player object and the balloon spawner must be live.
///
/// # Confidence
/// high - the masks, the tier ladder, the position loads and all arguments are
/// literal in the export.
pub unsafe fn d_multi_mng_set_battle_coin(this: usize, player: u32, points: i32) {
    let flags = read_u32(W48_G_MODE_FLAGS);
    if flags & 0x10 == 0 || flags & 0x40 == 0 {
        return;
    }
    let entry = this + player as usize * 4;
    DMultiMng::at(entry as usize).set_unk_48(DMultiMng::at(entry as usize).unk_48().wrapping_add(points as u32));
    let balloon: i32 = match points {
        2 => 0x15,
        3 => 0x16,
        5 => 0x17,
        10 => 0x18,
        0x0f => 0x19,
        0x14 => 0x1a,
        _ => -1,
    };
    if balloon == -1 {
        return;
    }
    let actor = platform::call1(W48_PLAYER_LOOKUP, player) as usize;
    if actor == 0 {
        return;
    }
    let mut position = crate::platform::GuestLocal::new( [0u32;
 3]);
    position[0] = DMultiMng::at(actor as usize).unk_ac();
    let y = DMultiMng::at(actor as usize).unk_b0() + DMultiMng::at(actor as usize).unk_1030();
    position[1] = y.to_bits();
    position[2] = DMultiMng::at(actor as usize).unk_b4();
    platform::call4(
        W48_FUKIDASHI_SPAWN,
        position.as_ptr() as u32,
        balloon as u32,
        player,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800CEB80
// ---------------------------------------------------------------------------

/// Rebuilds the record's `+0x58` player flags from the active player slots.
///
/// The three globals at `0x803741B0`/`B4`/`B8` hold slot indices; `4` means
/// "no player in this slot". Each valid slot ORs the low byte of the matching
/// `0x802F1160`/`64`/`68` word into `record[slot + 0x58]`.
///
/// # Original
/// - Ghidra: `FUN_800ceb80` at `0x800CEB80` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ceb80_FUN_800ceb80.c`
/// - observed: four byte clears at `+0x58..+0x5B`, then three
///   `if (DAT_803741bx != 4) { record[DAT_803741bx + 0x58] |= (byte)DAT_802f116x; }`
///   blocks, the last one returning early when the slot is `4`.
///
/// # Arguments
/// - `this`: player-stat record.
///
/// # Side effects
/// Clears four bytes and ORs up to three flag bytes.
///
/// # Confidence
/// high - the three slot globals, the three masks and the byte offsets are
/// literal; the low-byte cast is reproduced by truncating the `u32` load.
pub unsafe fn d_multi_mng_set_collection_coin(this: usize) {
    let multi_mng = DMultiMng::at(this);
    multi_mng.set_unk_58(0);
    multi_mng.set_unk_59(0);
    multi_mng.set_unk_5a(0);
    multi_mng.set_unk_5b(0);
    let slot0 = read_u32(W48_PLAYER_SLOT_0) as usize;
    if slot0 != 4 {
        let offset = this + slot0 + 0x58;
        write_u8(offset, read_u8(offset) | read_u32(W48_PLAYER_MASK_0) as u8);
    }
    let slot1 = read_u32(W48_PLAYER_SLOT_1) as usize;
    if slot1 != 4 {
        let offset = this + slot1 + 0x58;
        write_u8(offset, read_u8(offset) | read_u32(W48_PLAYER_MASK_1) as u8);
    }
    let slot2 = read_u32(W48_PLAYER_SLOT_2) as usize;
    if slot2 == 4 {
        return;
    }
    let offset = this + slot2 + 0x58;
    write_u8(offset, read_u8(offset) | read_u32(W48_PLAYER_MASK_2) as u8);
}
