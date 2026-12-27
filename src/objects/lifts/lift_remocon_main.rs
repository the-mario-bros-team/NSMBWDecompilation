//! `daLiftRemoconMain_c`: 7 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DaLiftRemoconMainCOwner, FBase};
use crate::game::player::*;
use crate::game::layouts::{DaLiftRemoconMain};
use crate::game::layouts::{DaLiftRemoconMainSlot};


// ---------------------------------------------------------------------------
// Cluster: the eight-slot attachment table at `+0x442`
// (`0x80043CD0..0x800440C0`)
//
// The table is eight bytes, one id per entry, with `0xFF` marking "empty".
// Insert always appends at the first empty entry, remove closes the hole by
// shifting the following non-empty entries down one place, and the per-frame
// driver keeps the table in step with the four-bit presence mask at `+0x440`.
// ---------------------------------------------------------------------------

// 0x80043CD0 - is this id already attached?

/// Reports whether `id` already occupies one of the eight attachment bytes at
/// `+0x442..+0x449`.
///
/// # Original
/// - Ghidra: `FUN_80043CD0` at `0x80043CD0` (204 bytes)
/// - Symbol: `daLiftRemoconMain_c::BufferEntryCanselCheck( unsigned char ) const`
/// - Evidence: `work/ghidra/main-gb/export/80043cd0_FUN_80043cd0.c`
///
/// # Arguments
/// - `object`: owner of the table.
/// - `id`: attachment id to search for.
///
/// # Returns
/// `true` when one of the eight bytes equals `id`.
///
/// # Side effects
/// None; the table is only read.
///
/// # Safety
/// `object + 0x442` must be readable for eight bytes.
///
/// # Confidence
/// high - the export is eight unrolled byte compares against `+0x442..+0x449`;
/// folding them into a loop cannot change the result.
pub unsafe fn buffer_entry_cansel_check(object: usize, id: u8) -> bool {
    let mut index = 0;
    while index < W72_ATTACH_SLOTS {
        if platform::read_u8(object + W72_ATTACH_TABLE + index) == id {
            return true;
        }
        index += 1;
    }
    false
}

// 0x80043DA0 - append an id to the first empty slot

/// Stores `id` in the first empty entry (`0xFF`) of the attachment table, and
/// does nothing when all eight entries are occupied.
///
/// # Original
/// - Ghidra: `FUN_80043DA0` at `0x80043DA0` (192 bytes)
/// - Symbol: `daLiftRemoconMain_c::PlayerNoRideEntry( unsigned char )`
/// - Evidence: `work/ghidra/main-gb/export/80043da0_FUN_80043da0.c`
///
/// # Arguments
/// - `object`: owner of the table.
/// - `id`: attachment id to append.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes at most one byte at `+0x442..+0x449`.
///
/// # Safety
/// `object + 0x442` must be readable and writable for eight bytes.
///
/// # Confidence
/// high - eight unrolled sentinel tests and stores, folded into one loop.
pub unsafe fn player_no_ride_entry(object: usize, id: u8) {
    let mut index = 0;
    while index < W72_ATTACH_SLOTS {
        let slot = object + W72_ATTACH_TABLE + index;
        if platform::read_u8(slot as usize + FBase::OFFSET_ID) == W72_ATTACH_EMPTY {
            platform::write_u8(slot as usize + FBase::OFFSET_ID, id);
            return;
        }
        index += 1;
    }
}

// 0x80043E60 - close the hole left by entry `from`

/// Shifts the entries after `from` down by one place, stopping at the first
/// empty entry or after the last slot.
///
/// Each moved entry leaves `0xFF` behind, so the tail of the table stays
/// "empty" and the entries remain contiguous.
///
/// # Original
/// - Ghidra: `FUN_80043E60` at `0x80043E60` (68 bytes)
/// - Symbol: `daLiftRemoconMain_c::PlayerNoRideSort( int )`
/// - Evidence: `work/ghidra/main-gb/export/80043e60_FUN_80043e60.c`
///
/// # Arguments
/// - `object`: owner of the table.
/// - `from`: index of the freed entry, `0..=6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies bytes within `+0x442..+0x449` and writes the `0xFF` sentinel.
///
/// # Safety
/// `object + 0x442` must be readable and writable for eight bytes, and `from`
/// must not exceed `6` (the original rejects `7` and above but does not check
/// for negatives).
///
/// # Confidence
/// high - the `7 - from` counter, the early return on an empty successor and
/// the copy-then-clear pair are literal.
pub unsafe fn player_no_ride_sort(object: usize, from: i32) {
    if from > 6 {
        return;
    }
    let mut index = from as usize;
    let mut remaining = 7 - from;
    while remaining > 0 {
        let slot = object + W72_ATTACH_TABLE + index;
        let next = object + W72_ATTACH_TABLE_NEXT + index;
        if platform::read_u8(next as usize + FBase::OFFSET_ID) == W72_ATTACH_EMPTY {
            return;
        }
        platform::write_u8(slot as usize + FBase::OFFSET_ID, platform::read_u8(next as usize + FBase::OFFSET_ID));
        platform::write_u8(next as usize + FBase::OFFSET_ID, W72_ATTACH_EMPTY);
        index += 1;
        remaining -= 1;
    }
}

// 0x80043EB0 - remove an id and compact the table

/// Clears the first entry equal to `id` and closes the hole with
/// [`player_no_ride_sort`] when the following entry is still occupied.
///
/// # Original
/// - Ghidra: `FUN_80043EB0` at `0x80043EB0` (80 bytes)
/// - Symbol: `daLiftRemoconMain_c::PlayerNoRideDelete( unsigned char )`
/// - Evidence: `work/ghidra/main-gb/export/80043eb0_FUN_80043eb0.c`
///
/// # Arguments
/// - `object`: owner of the table.
/// - `id`: attachment id to remove.
///
/// # Returns
/// Nothing; an unknown id leaves the table untouched.
///
/// # Side effects
/// Writes one `0xFF` sentinel and possibly shifts the tail through
/// [`player_no_ride_sort`].
///
/// # Safety
/// `object + 0x442` must be readable and writable for eight bytes.
///
/// # Confidence
/// high - the bounded eight-iteration search, the sentinel store and the
/// `+0x443` emptiness test are literal.
pub unsafe fn player_no_ride_delete(object: usize, id: u8) {
    let mut index = 0;
    while index < W72_ATTACH_SLOTS {
        let slot = object + W72_ATTACH_TABLE + index;
        if platform::read_u8(slot as usize + FBase::OFFSET_ID) == id {
            platform::write_u8(slot as usize + FBase::OFFSET_ID, W72_ATTACH_EMPTY);
            // observed: only compact when the next entry still holds a value.
            if DaLiftRemoconMainSlot::at(slot as usize).unk_1() == W72_ATTACH_EMPTY {
                return;
            }
            player_no_ride_sort(object, index as i32);
            return;
        }
        index += 1;
    }
}

// 0x800440C0 - reconcile the attachment table with the presence mask

/// Reconciles the eight attachment ids at `+0x442` with the four presence bits
/// at `+0x440` for one gameplay frame.
///
/// For every slot `0..=3` that no live player occupies:
/// * when the mask gained the bit, the slot id is appended with
///   [`player_no_ride_entry`] unless it is already present;
/// * when the mask lost the bit, the owner is asked through actor slot `+0xE0`
///   whether it still needs the slot; a refusal keeps the bit in the cached
///   mask, otherwise the id is removed with [`player_no_ride_delete`].
///
/// Bits the owner refuses to release are OR-ed into the byte written back at
/// `+0x440`.
///
/// # Original
/// - Ghidra: `FUN_800440C0` at `0x800440C0` (288 bytes)
/// - Symbol: `daLiftRemoconMain_c::PlayerNoRideCheck( unsigned char )`
/// - Evidence: `work/ghidra/main-gb/export/800440c0_FUN_800440c0.c`
///
/// # Arguments
/// - `owner`: `this` (`r3`), holding the cached byte at `+0x440` and the
///   table at `+0x442`.
/// - `mask`: presence bits requested this frame (`r4`); only the low four bits
///   are meaningful.
///
/// # Returns
/// The byte at `+0x442`.
///
/// # Side effects
/// Calls the slot resolver `0x8005FB90` once per slot, actor slot `+0xE0` on
/// the resolved player and on `owner`, and rewrites `+0x440`. The trailing
/// `0x802DCDBC` register-restore fragment is omitted.
///
/// # Safety
/// `owner` must be live with a readable vtable at `+0x60` and a writable byte
/// at `+0x440`; each slot returned by `0x8005FB90` must be a live actor.
///
/// # Confidence
/// medium - the loop, the bit rotation and every branch are literal; the two
/// `+0xE0` receivers are inferred because the export prints them with no
/// argument list.
pub unsafe fn player_no_ride_check(owner: u32, mask: usize) -> u32 {
    // `mr r26,r3` / `mr r27,r4`: a method, so the owner (`this`) is `r3` and
    // the mask `r4`. The parameter types stay as the native-hooks adapter
    // reads them (`gprs[3] as u32`, `gprs[4] as usize`).
    let owner = owner as usize;
    let mask = mask as u32;
    let cached = DaLiftRemoconMainCOwner::at(owner).unk_440();
    let mut carry = 0u32;
    if cached as u32 != mask {
        let mut slot = 0u32;
        let mut bit = 1u32;
        while slot < 4 {
            let mut occupied = false;
            let player = platform::call1(SLOT_LOOKUP_8005FB90, slot) as usize;
            if player != 0 && call_actor_slot1(player, 0xE0) != 0 {
                occupied = true;
            }
            if !occupied {
                let wanted = mask & bit;
                let was_present = (cached as u32) & bit;
                if wanted == 0 && was_present != 0 {
                    // observed: the owner decides whether the id may go.
                    if call_actor_slot(owner, 0xE0, slot) == 0 {
                        carry |= bit;
                    } else {
                        player_no_ride_delete(owner, slot as u8);
                    }
                } else if wanted != 0 && was_present == 0 {
                    if !buffer_entry_cansel_check(owner, slot as u8) {
                        player_no_ride_entry(owner, slot as u8);
                    }
                }
            }
            slot += 1;
            // observed: `(bit & 0x7F) << 1`, a rotate-left inside eight bits.
            bit = (bit & 0x7F) << 1;
        }
    }
    DaLiftRemoconMainCOwner::at(owner).set_unk_440(mask as u8 | carry as u8);
    // `lbz r3,0x442(r26)` before the epilogue: the byte at `+0x442` is returned.
    platform::read_u8(owner + DaLiftRemoconMain::OFFSET_RIDE_ENTRIES) as u32
}

// ---------------------------------------------------------------------------
// 0x80044390 - tear down the material/animation member, then the object
// ---------------------------------------------------------------------------

/// Stops the member at `+0x3D0`, runs the base destructor, and frees `this`
/// when `destroy` is positive.
///
/// # Original
/// - Ghidra: `FUN_80044390` at `0x80044390` (108 bytes)
/// - Symbol: `daLiftRemoconMain_c::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/80044390_FUN_80044390.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800DAE00(this + 0x3D0, 0)`, `0x800671B0(this, 0)` and may call
/// `0x80162920(this)`.
///
/// # Safety
/// `this` must be a live object with the member at `+0x3D0`.
///
/// # Confidence
/// high - every guard and call is literal; the null test on `this + 0x3D0` is
/// kept because the original emits it even though it can never be zero.
pub unsafe fn destroy_80044390(this: usize, destroy: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0x3D0) != 0 {
            platform::call2(
                W72_MEMBER_STOP_800DAE00,
                (this + DaLiftRemoconMain::OFFSET_RIDE_CTR) as u32,
                0,
            );
        }
        platform::call2(W72_MEMBER_RESET_800671B0, this as u32, 0);
        if destroy > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800441E0 - rebuild the four-slot presence mask through the +0x3E0 chain
// ---------------------------------------------------------------------------

/// Rebuilds the four-slot presence mask from the owner's `+0x3E0` actor chain,
/// arms one `0x28`-frame countdown per accepted slot, and writes the driver's
/// cached byte through `out`.
///
/// For every linked actor of kind `1` or `2` that does not already report
/// "present" through its `+0xE0` method and has not set event flag `0x45`, the
/// body sets flag `0x5C`, asks the actor's `+0x6C` method for the address of its
/// slot index, ORs the slot's bit from the table at `0x8042B7C8` into the mask,
/// and stamps `0x28` frames into the owner's `+0x450 + index` countdown.
///
/// Afterwards all four countdowns are decremented and any countdown that is
/// still non-zero raises its slot bit, so a slot stays visible while its
/// countdown runs.
///
/// # Original
/// - Ghidra: `FUN_800441E0` at `0x800441E0` (432 bytes)
/// - Symbol: `daLiftRemoconMain_c::PlayerRideCheck( signed char& )`
/// - Evidence: `work/ghidra/main-gb/export/800441e0_FUN_800441e0.c`
/// - observed: `lwz r26,0x3e0(r3)` / `mr r29,r3` / `mr r30,r4` prove `r3` is the
///   owner and `r4` the output byte pointer, the reverse of what the packed
///   `FUN_802dcd68()` prologue suggests; `stb r3,0(r30)` is the only store
///   through `r4`.
///
/// # Arguments
/// - `owner`: object holding the chain head at `+0x3E0`, the countdowns at
///   `+0x450` and the cached mask at `+0x440`.
/// - `out`: one-byte destination for the cached mask byte that
///   [`W106_MASK_DRIVER_800440C0`] returns.
///
/// # Returns
/// The four-bit presence mask that was passed to the driver.
///
/// # Side effects
/// Walks the `+0x3E0` chain, sets event flag `0x5C` on up to four actors, calls
/// each accepted actor's `+0x6C` method twice, writes up to four arm
/// countdowns, and calls `0x800440C0(owner, mask)`, which rewrites `+0x440` and
/// returns the byte stored at `+0x442`. The trailing `0x802DCDB4` restore stub
/// is omitted.
///
/// # Safety
/// `owner` must be live with a readable chain at `+0x3E0` and writable bytes at
/// `+0x440`, `+0x442` and `+0x450..+0x453`; `out` must be writable; every linked
/// actor must have a valid vtable at `+0x60`.
///
/// # Confidence
/// medium - the chain walk, both slot-`0x6C` calls, the `0x28` arm value, the
/// countdown loop and the return are literal; the meaning of the `+0x450`
/// bytes and of the `1`/`2` kinds is inferred.
pub unsafe fn player_ride_check(owner: usize, out: usize) -> u32 {
    let mut mask = 0u32;

    let mut link = DaLiftRemoconMainCOwner::at(owner).unk_3e0() as usize;
    while link != 0 {
        let actor = FBase::at(link).params() as usize;
        let kind = DActor::at(actor).kind();
        if kind == 1 || kind == 2 {
            let mut present = false;
            if actor != 0 && call_actor_slot1(actor, 0xE0) != 0 {
                present = true;
            }
            if !present && da_pl_base_is_status(actor, 0x45) == 0 {
                da_pl_base_on_status(actor, 0x5C);
                // observed: vtable slot +0x6C returns the address of the slot
                // index byte, and the original calls it once per use.
                let first = call_actor_slot1(actor, 0x6C) as usize;
                let index = platform::read_u8(first + FBase::OFFSET_ID) as i8;
                mask |= platform::read_u8(
                    (W106_SLOT_BIT_TABLE_8042B7C8 as isize + index as isize) as usize,
                ) as u32;
                let second = call_actor_slot1(actor, 0x6C) as usize;
                let index = platform::read_u8(second + FBase::OFFSET_ID) as i8;
                platform::write_u8(
                    (owner as isize + W106_SLOT_ARM as isize + index as isize) as usize,
                    W106_SLOT_ARM_FRAMES,
                );
            }
        }
        link = platform::read_u32(link + FBase::OFFSET_UPDATE_REQUEST) as usize;
    }

    // observed: four unrolled entries; `bit` is rotated inside eight bits
    // (`rlwinm r5,r5,1,24,30`), so it walks 1, 2, 4, 8.
    let mut bit = 1u32;
    let mut offset = 0usize;
    while offset < 4 {
        let field = owner + W106_SLOT_ARM + offset;
        let current = platform::read_u8(field as usize + FBase::OFFSET_ID) as i8;
        if current != 0 {
            platform::write_u8(field as usize + FBase::OFFSET_ID, current.wrapping_sub(1) as u8);
        }
        if (mask & bit) == 0 && platform::read_u8(field as usize + FBase::OFFSET_ID) as i8 != 0 {
            mask |= bit;
        }
        mask &= 0xFF;
        bit = (bit << 1) & 0xFE;
        offset += 1;
    }

    let cached = platform::call2(W106_MASK_DRIVER_800440C0, owner as u32, mask) as u8;
    platform::write_u8(out, cached);
    mask
}
