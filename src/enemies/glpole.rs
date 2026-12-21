//! `daEnGlpole_c`: 23 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Constructs the composite `gessoMini`-family actor in place.
///
/// This is an in-place constructor: the caller supplies the storage and the
/// body installs the class table `0x80B49418` plus its sub-object tables,
/// five embedded animation holders (`0x8016A5E0` at `+0x688`, `+0x6B4`,
/// `+0x6E0`, `+0x70C`, `+0x738`), one animation holder at `+0x758`
/// (`0x80168D10` + table `0x80B354B8`), and two fixed-capacity containers:
///
/// | offset | element size | count | constructor | destructor |
/// |---|---:|---:|---|---|
/// | `+0x54C` | `0x40` | `3` | `0x80169CD0` | `0x80169D20` |
/// | `+0x60C` | `0x38` | `2` | [`fn_80a66c40`] | [`fn_80a00360`] |
///
/// # Original
/// - Ghidra: `FUN_80a66a70` at `0x80A66A70` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66a70_FUN_80a66a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - caller-provided storage for the composite object.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Initialises every embedded holder and constructor table in place.
///
/// # Safety
/// `actor` must point to zeroed storage large enough for the composite
/// object (the export does not print the size).
///
/// # Confidence
/// high - every offset, call and table store is explicit; the composite
/// layout is read directly from the body.
pub unsafe fn fn_80a66a70(actor: usize) -> usize {
    call1(FN_80094E80, actor as u32);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(DAT_80B49418) as u32);
    platform::write_u32(actor + 0x524, crate::platform::rel(DAT_80B49698) as u32);
    platform::write_u32(actor + 0x528, actor as u32);
    call1(FN_80069020, (actor + 0x52C) as u32);
    platform::write_u32(actor + 0x548, 0);
    call5(
        FN_802DC9A0,
        (actor + 0x54C) as u32,
        FN_80169CD0 as u32,
        FN_80169D20 as u32,
        0x40,
        3,
    );
    call5(
        FN_802DC9A0,
        (actor + 0x60C) as u32,
        crate::platform::rel(0x80A6_6C40usize) as u32,
        crate::platform::rel(FN_80A00360) as u32,
        0x38,
        2,
    );

    platform::write_u32(actor + 0x680, 0);
    platform::write_u32(actor + 0x67C, DAT_803295D8);
    platform::write_u32(actor + 0x684, 0);
    call1(FN_8016A5E0, (actor + 0x688) as u32);
    platform::write_u32(actor + 0x6A4, 0);
    platform::write_u32(actor + 0x67C, crate::platform::rel(DAT_80B496C8) as u32);
    platform::write_u32(actor + 0x6A8, DAT_803295D8);
    platform::write_u32(actor + 0x6AC, 0);
    platform::write_u32(actor + 0x6B0, 0);
    call1(FN_8016A5E0, (actor + 0x6B4) as u32);
    platform::write_u32(actor + 0x6D0, 0);
    platform::write_u32(actor + 0x6A8, DAT_80329548);
    platform::write_u32(actor + 0x6D4, DAT_803295D8);
    platform::write_u32(actor + 0x6D8, 0);
    platform::write_u32(actor + 0x6DC, 0);
    call1(FN_8016A5E0, (actor + 0x6E0) as u32);
    platform::write_u32(actor + 0x6D4, DAT_80329548);
    platform::write_u32(actor + 0x6FC, 0);
    platform::write_u32(actor + 0x700, DAT_803295D8);
    platform::write_u32(actor + 0x704, 0);
    platform::write_u32(actor + 0x708, 0);
    call1(FN_8016A5E0, (actor + 0x70C) as u32);
    platform::write_u32(actor + 0x700, DAT_80329548);
    platform::write_u32(actor + 0x728, 0);
    platform::write_u32(actor + 0x72C, DAT_803295D8);
    platform::write_u32(actor + 0x730, 0);
    platform::write_u32(actor + 0x734, 0);
    call1(FN_8016A5E0, (actor + 0x738) as u32);
    platform::write_u32(actor + 0x72C, DAT_80329578 as u32);
    platform::write_u32(actor + 0x754, 0);

    call1(FN_80168D10, (actor + 0x758) as u32);
    platform::write_u32(actor + 0x758, crate::platform::rel(DAT_80B354B8) as u32);
    call1(FN_8007F7A0, (actor + 0x7EC) as u32);
    call1(FN_8008C200, (actor + 0x8D0) as u32);
    call1(FN_8008C200, (actor + 0x974) as u32);
    actor
}

/// `gessoMini` dispose callback.
///
/// The body runs the extra dispose call `0x802B9280` only when the actor is
/// non-null and `mode` is positive, then returns the actor unchanged. It is
/// the two-argument companion of [`fn_80a65350`]; unlike that callback it
/// does not clear the state first.
///
/// # Original
/// - Ghidra: `FUN_80a66c00` at `0x80A66C00` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66c00_FUN_80a66c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object passed as the callback's first word.
/// * `mode` - positive values run the dispose call.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// One engine callback when `mode > 0`.
///
/// # Safety
/// The actor must be null or live; it is not used after the call.
///
/// # Confidence
/// high - the guard and the single call are explicit.
pub unsafe fn fn_80a66c00(actor: usize, mode: i32) -> usize {
    if actor != 0 && mode > 0 {
        call1(FN_802B9280, actor as u32);
    }
    actor
}

/// Constructs one embedded animation holder.
///
/// Initialises the holder through `0x80168D10` and installs the
/// animation-holder table `0x80B330E0` at `+0x00`. This is the constructor
/// function pointer stored in the `+0x60C` container of [`fn_80a66a70`].
///
/// # Original
/// - Ghidra: `FUN_80a66c40` at `0x80A66C40` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66c40_FUN_80a66c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `holder` - animation holder of one `0x38`-byte element.
///
/// # Returns
/// `holder`, unchanged.
///
/// # Side effects
/// Initialises and retables the holder.
///
/// # Safety
/// `holder` must point to a writable `0x38`-byte element.
///
/// # Confidence
/// high - both stores and the constructor call are explicit.
pub unsafe fn fn_80a66c40(holder: usize) -> usize {
    call1(FN_80168D10, holder as u32);
    platform::write_u32(holder, crate::platform::rel(DAT_80B330E0) as u32);
    holder
}

/// Tests whether player `index` is one of the players recorded in `mask`.
///
/// # Original
/// - Ghidra: `FUN_80a67a60` at `0x80A67A60` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a67a60_FUN_80a67a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `_owner` - printed receiver; unused by the body.
/// * `mask` - four-bit player mask.
/// * `index` - player slot in `0..3`.
///
/// # Returns
/// `1` when bit `index` is set in `mask`, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the four branches are the whole body.
pub unsafe fn fn_80a67a60(_owner: u32, mask: u32, index: i32) -> u32 {
    if index >= 0 && index < 4 && (mask & (1u32 << index)) != 0 {
        1
    } else {
        0
    }
}

/// Tests whether the world position is inside the scene manager's x band.
///
/// `0x8006CED0` fills a six-float world record with no receiver, its first
/// word is shifted by the manager's `+0x38` left edge, and the result is
/// rejected when it falls below `0.0` or above the `+0x40` right edge.
///
/// # Original
/// - Ghidra: `FUN_80a67ae0` at `0x80A67AE0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a67ae0_FUN_80a67ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the probe fills its own record.
///
/// # Returns
/// `1` when the x coordinate is outside `[+0x38, +0x40]`, `0` inside.
///
/// # Side effects
/// Fills a six-float stack record through `0x8006CED0`.
///
/// # Safety
/// The scene manager pointer at `0x80429E00` must be live.
///
/// # Confidence
/// high - the record fill, the shift and both compares are literal.
/// `0x80A67AEC addi r3,r1,8` + `bl 0x8006CED0` with r4 still the entry
/// argument: the actor is r3 and the visited object is r4.
pub unsafe fn fn_80a67ae0(_actor: u32, object: u32) -> u32 {
    let mut world = crate::platform::GuestLocal::new( [0f32; 6]);
    // observed: `addi r3,r1,8` with `r4` (the object) passed straight through.
    call2(W124_FN_8006CED0, world.as_mut_ptr() as u32, object);
    let shifted = world[0] - read_f32(platform::read_u32(W124_DAT_80429E00) as usize + 0x38);
    let outside = shifted < read_f32(crate::platform::rel(W124_F32_80B2D5CC))
        || read_f32(platform::read_u32(W124_DAT_80429E00) as usize + 0x40) < shifted;
    outside as u32
}

/// Per-frame pass over every type-2 object: attaches players and spawns items.
///
/// `0x80162DB0(2, previous)` walks the object list. Objects with the `0x40`
/// flag are only re-coloured (their `+0x38E` byte loses one bit according to
/// the `+0x38C` kind). The others are tested as placement candidates by
/// [`fn_80a67ae0`], and when they pass, the code spawns the matching item
/// (id `0x10` on the last budget, the per-bucket tables `7..1` otherwise),
/// appends the position to the effect buffer and releases the object.
///
/// # Original
/// - Ghidra: `FUN_80a67b40` at `0x80A67B40` (520 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a67b40_FUN_80a67b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD64` entry call and the `0x802DCDB0` exit
///   call; they are the `_savegpr_23`/`_restgpr_23` pair.
///
/// # Arguments
/// * `actor` - the goal-set actor (`r3`, `mr r28,r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns items, submits sounds/effects, appends to the frame buffer, clears
/// the `+0x38E` bits and releases the visited objects.
///
/// # Safety
/// Every visited object and its vtable must be live; the buffer at
/// `0x80429F10` must accept the appended record.
///
/// # Confidence
/// medium - every branch and table read is literal; the object kind passed to
/// `0x80162DB0` and the effect-helper roles are inferred from the offsets.
pub unsafe fn fn_80a67b40(actor: usize) {
    let mut budget = 4u32;
    let mut appended = 0u32;
    let mut cursor = 0u32;
    loop {
        let object = call2(W124_FN_80162DB0, 2, cursor);
        if object == 0 {
            break;
        }
        cursor = object;
        let object = object as usize;
        let flags = platform::read_u32(object + 0x120);
        if (flags & 0x40) == 0 {
            let candidate = (flags & 0x10) != 0 || (flags & 0x20) != 0;
            if candidate && platform::read_u8(object + 0x36C) != 2 {
                let rejected = platform::in_frame(crate::platform::rel(0x80A6_7AE0u32), || fn_80a67ae0(actor as u32, object as u32));
                if rejected == 0 && platform::read_u8(object + 0x390) == 0 {
                    let mut point = crate::platform::GuestLocal::new( [0f32; 6]);
                    call2(W124_FN_8006CED0, point.as_mut_ptr() as u32, object as u32);
                    if (platform::read_u32(object + 0x120) & 0x20) == 0 {
                        let stamp = call0_ret_u32(W124_FN_8005FEF0);
                        if stamp != 1 {
                            if budget == 0 {
                                platform::write_u32(actor + 0xA94, 1);
                                call1(W124_FN_800B35B0, point.as_mut_ptr() as u32);
                                call1(W124_FN_80060590, 1);
                            } else {
                                let id = platform::read_u32(crate::platform::rel(W124_TBL_80B2D5F0) + budget as usize * 4);
                                let magnitude =
                                    platform::read_u32(crate::platform::rel(W124_TBL_80B2D604) + budget as usize * 4);
                                call4(
                                    W124_FN_800B3540,
                                    point.as_mut_ptr() as u32,
                                    id,
                                    0xFFFF_FFFF,
                                    0,
                                );
                                call2(W124_FN_80060690, magnitude, 0xFFFF_FFFF);
                            }
                            budget = budget.saturating_sub(1);
                        } else if budget == 0 {
                            call1(W124_FN_800B35B0, point.as_mut_ptr() as u32);
                            call3(W124_FN_80060460, 0, 1, 1);
                            platform::write_u32(actor + 0xA94, 1);
                        } else {
                            let id = platform::read_u32(crate::platform::rel(W124_TBL_80B2D5F0) + budget as usize * 4);
                            let magnitude =
                                platform::read_u32(crate::platform::rel(W124_TBL_80B2D604) + budget as usize * 4);
                            call4(
                                W124_FN_800B3540,
                                point.as_mut_ptr() as u32,
                                id,
                                0xFFFF_FFFF,
                                0,
                            );
                            call2(W124_FN_80060690, magnitude, 0);
                            // observed 0x80A67CDC `addic. r31,r31,-1` is the shared
                            // merge of all four arms, so the stamp==1 path steps down too.
                            budget = budget.saturating_sub(1);
                        }
                    }
                    call3(
                        W124_FN_800A7C60,
                        platform::read_u32(W124_DAT_80429F10),
                        appended,
                        point.as_mut_ptr() as u32,
                    );
                    appended += 1;
                }
                let vtable = platform::read_u32(object + 0x60) as usize;
                call1(platform::read_u32(vtable + 0xB0) as usize, object as u32);
                call1(W124_FN_80162510, object as u32);
            }
        } else {
            let kind = platform::read_u8(object + 0x38C);
            let mut bits = platform::read_u8(object + 0x38E);
            if kind == 1 {
                bits &= 0xFD;
            } else if kind == 3 {
                bits &= 0xF7;
            } else if kind == 0 {
                bits &= 0xFE;
            } else {
                continue;
            }
            platform::write_u8(object + 0x38E, bits);
        }
    }
}

/// Sorts the four `+0xA38` slots by their `+0x04` key and returns a free slot.
///
/// Four bubble passes swap adjacent 0x10-byte slots (halfword at `+0x00`,
/// key at `+0x04`, owner word at `+0x08`, two bytes at `+0x0C`/`+0x0D`)
/// whenever the left key is smaller, producing descending order. The second
/// loop then returns the first slot whose key is non-zero and whose `+0x0D`
/// byte is clear, marking it claimed with `+0x0D = 1`.
///
/// # Original
/// - Ghidra: `FUN_80a67d50` at `0x80A67D50` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a67d50_FUN_80a67d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor holding the slot table.
///
/// # Returns
/// The claimed slot index in `0..3`, or `0` when every slot is taken.
///
/// # Side effects
/// Reorders the four slots and sets one `+0x0D` claim byte.
///
/// # Safety
/// `actor` must be live through `+0xA78`.
///
/// # Confidence
/// high - every move, compare and store is literal.
pub unsafe fn fn_80a67d50(actor: usize) -> i32 {
    for _pass in 0..4 {
        for slot in 0..3usize {
            let left = actor + 0xA38 + slot * 0x10;
            let right = left + 0x10;
            let left_state = platform::read_u8(left + 0x0C) as i8;
            let right_state = platform::read_u8(right + 0x0C) as i8;
            if left_state != -1 && right_state != -1 {
                let left_key = read_f32(left + 0x04);
                let right_key = read_f32(right + 0x04);
                if right_key < left_key {
                    let saved_tag = platform::read_u16(left);
                    let saved_owner = platform::read_u32(left + 0x08);
                    let saved_mark = platform::read_u8(left + 0x0D);
                    platform::write_u16(left, platform::read_u16(right));
                    write_f32(left + 0x04, right_key);
                    platform::write_u8(left + 0x0C, right_state as u8);
                    platform::write_u8(left + 0x0D, platform::read_u8(right + 0x0D));
                    platform::write_u32(left + 0x08, platform::read_u32(right + 0x08));
                    platform::write_u16(right, saved_tag);
                    write_f32(right + 0x04, left_key);
                    platform::write_u8(right + 0x0C, left_state as u8);
                    platform::write_u8(right + 0x0D, saved_mark);
                    platform::write_u32(right + 0x08, saved_owner);
                }
            }
        }
    }

    let mut index = 0;
    while index < 4 {
        let slot = actor + 0xA38 + index * 0x10;
        if read_f32(slot + 0x04) != read_f32(crate::platform::rel(W124_F32_80B2D5CC))
            && platform::read_u8(slot + 0x0D) == 0
        {
            platform::write_u8(slot + 0x0D, 1);
            return index as i32;
        }
        index += 1;
    }
    0
}

/// Emits one trail effect per recorded slot.
///
/// The effect position is the actor position with `x -= 20.0`, `z` unchanged
/// and `y` rebuilt from `+0xA8C + +0xA80 + 0x80B2D618[slot]`; the effect id is
/// the slot's `+0x0C` byte.
///
/// # Original
/// - Ghidra: `FUN_80a67e70` at `0x80A67E70` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a67e70_FUN_80a67e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B35D0` once per recorded slot.
///
/// # Safety
/// `actor` must be live through `+0xAB0` and the slot table must be populated.
///
/// # Confidence
/// medium - the position arithmetic and the loop are literal; the effect
/// helper's argument roles are inferred from the call order.
pub unsafe fn fn_80a67e70(actor: usize) {
    let count = platform::read_i32(actor + 0xA9C);
    if count == 0 {
        return;
    }
    let mut point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(W124_F32_80B2D628)),
        0.0,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    let mut index = 0usize;
    while (index as i32) < count {
        point[1] = read_f32(actor + 0xA8C)
            + (read_f32(actor + 0xA80)
                + read_f32(crate::platform::rel(W124_TBL_80B2D618) + index * 4));
        let slot = actor + 0xA38 + index * 0x10;
        call2(
            W124_FN_800B35D0,
            point.as_mut_ptr() as u32,
            platform::read_u8(slot + 0x0C) as i8 as u32,
        );
        index += 1;
    }
}

/// Inserts one captured target into the slot table and spawns its item.
///
/// The bucket is either supplied (`param_4`) or derived from the height
/// difference `+0xA88 - target+0xB0` in 15.0 steps, clamped to `7`. The state
/// halfword comes from `0x80B2D630[bucket]` (or `9` when the owner mask has
/// this player but no slot yet, and `10` when [`fn_80a68460`] reports that the
/// target is already attached, which suppresses the insert). A successful
/// insert stores key/tag/owner/claim in the next slot, sorts the table with
/// [`fn_80a67d50`], and spawns the per-bucket item (`0x80B2D640`) with its
/// magnitude (`0x80B2D660`).
///
/// # Original
/// - Ghidra: `FUN_80a67f40` at `0x80A67F40` (552 bytes in `functions.tsv`; the
///   measured body is 556 bytes to the `bclr` at `0x80A68168`)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a67f40_FUN_80a67f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCDBC` exit call; it is `_restgpr_26`, and its
///   argument was the `r3` return value. The prologue `0x802DCD70` is the
///   matching `_savegpr_26` and takes no arguments of its own.
///
/// # Arguments
/// * `actor` - goal-set actor.
/// * `target` - captured player or sub-object.
/// * `player` - player slot written to the slot's `+0x0C`.
/// * `bucket` - pre-computed bucket, or `0xFFFF` to derive it.
///
/// # Returns
/// The bucket actually used: `mr r3,r30` (`r30` is the working bucket) before
/// `_restgpr_26`.
///
/// # Side effects
/// Writes one slot, may reorder the table, spawns an item and a magnitude
/// effect, and increments the slot count at `+0xA9C`.
///
/// # Safety
/// Both actors must be live; the slot count must stay below four.
///
/// # Confidence
/// medium - the arithmetic, stores and table indices are literal; the four
/// live incoming registers `r3..r6` are the printed parameters from the call
/// sites.
pub unsafe fn fn_80a67f40(actor: usize, target: usize, player: u32, bucket: u32) -> u32 {
    // observed: the export recovers `actor`, `target`, `player` and `bucket`
    // from the four live incoming registers `r3..r6`; the `0x802DCD70`
    // prologue is the `_savegpr_26` pair and returns nothing.
    let mut z = crate::game::layouts::DBaseActor::at(actor as usize).pos().z();
    let mut x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    // observed: the export loads `+0xB0` into the y slot of the spawn vector
    // and overwrites it before the spawn, so only the recomputed y is used.
    let height = read_f32(actor + 0xA88) - read_f32(target + 0xB0);

    let mut bucket = bucket;
    if bucket == 0xFFFF {
        bucket = 0;
        let mut remaining = height;
        if remaining < read_f32(crate::platform::rel(W124_F32_80B2D5CC)) {
            remaining = read_f32(crate::platform::rel(W124_F32_80B2D5CC));
        }
        while read_f32(crate::platform::rel(W124_F32_80B2D5CC)) <= remaining - read_f32(crate::platform::rel(W124_F32_80B2D680)) {
            bucket += 1;
            remaining -= read_f32(crate::platform::rel(W124_F32_80B2D680));
        }
        if (bucket & 0xFFFF) > 6 {
            bucket = 7;
        }
    }

    let mut state = platform::read_u16(crate::platform::rel(W124_TBL_80B2D630) + (bucket & 0xFFFF) as usize * 2) as i16;
    if platform::in_frame(crate::platform::rel(0x80A6_8460u32), || fn_80a68460(actor, target)) != 0 {
        state = 10;
    }
    if state != 10 {
        if (bucket & 0xFFFF) == 0 && fn_80a67a60(actor as u32, platform::read_u8(actor + 0xAAD) as u32, player as i32) != 0 {
            state = 9;
        }
        let slot = platform::read_i32(actor + 0xA9C) as usize;
        write_f32(actor + slot * 0x10 + 0xA3C, read_f32(target + 0xB0));
        platform::write_u16(actor + slot * 0x10 + 0xA38, state as u16);
        platform::write_u8(actor + slot * 0x10 + 0xA44, player as u8);
        platform::write_u32(actor + slot * 0x10 + 0xA40, (slot + 1) as u32);
        platform::write_u8(actor + slot * 0x10 + 0xA45, 0);
        if slot == 0 {
            platform::write_u8(actor + slot * 0x10 + 0xA45, 1);
        } else {
            platform::in_frame(crate::platform::rel(0x80A6_7D50u32), || fn_80a67d50(actor));
        }
        x -= read_f32(crate::platform::rel(W124_F32_80B2D628));
        let y = read_f32(actor + 0xA80) + read_f32(crate::platform::rel(W124_TBL_80B2D618) + slot * 4);
        let mut point = crate::platform::GuestLocal::new( [x, y, z]);
        if state == 9 {
            call4(W124_FN_800B3540, point.as_mut_ptr() as u32, 0x10, player, 1);
            call3(W124_FN_80060460, player, 1, 1);
        } else {
            let index = (bucket & 0xFFFF) as usize * 4;
            call4(
                W124_FN_800B3540,
                point.as_mut_ptr() as u32,
                platform::read_u32(crate::platform::rel(W124_TBL_80B2D640) + index),
                player,
                1,
            );
            call2(
                W124_FN_80060690,
                platform::read_u32(crate::platform::rel(W124_TBL_80B2D660) + index),
                player,
            );
        }
        platform::write_i32(actor + 0xA9C, (slot + 1) as i32);
    }
    bucket
}

/// Captures one player: asks its `+0x130` slot for a slot index, then inserts.
///
/// The search position is `(+0xAC + 256.0 - 16.0, +0x84 + 16.0 + 106.0, 0.0)`,
/// the object vtable's `+0x130` slot is called with it and the actor's `+0xAA4`
/// low byte, and its answer (a player sub-slot, or `0xFFFFFFFF` for "none") is
/// fed back through [`fn_80a67f40`] twice: once for the found sub-slot and once
/// after marking the player's bit.
///
/// # Original
/// - Ghidra: `FUN_80a68170` at `0x80A68170` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a68170_FUN_80a68170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
/// * `target` - player being captured.
/// * `player` - player slot in `0..3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the target vtable, may spawn two items through [`fn_80a67f40`] and
/// updates the `+0xAAC`/`+0xAAD` masks.
///
/// # Safety
/// `target` and its vtable must be live; the masks must describe real slots.
///
/// # Confidence
/// medium - the position, the slot call and both inserts are literal; the
/// vtable slot's sub-slot role is inferred from the mask arithmetic.
pub unsafe fn fn_80a68170(actor: usize, target: usize, player: u32) {
    let mut point = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(W124_F32_80B2D5B8)) + read_f32(actor + 0xA84),
        read_f32(crate::platform::rel(W124_F32_80B2D5B8)) + read_f32(crate::platform::rel(W124_F32_80B2D684)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        read_f32(crate::platform::rel(W124_F32_80B2D5CC)),
    ]);
    let vtable = platform::read_u32(target + 0x60) as usize;
    let found = call4_f64(
        platform::read_u32(vtable + 0x130) as usize,
        (read_f32(crate::platform::rel(W124_F32_80B2D5DC)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(W124_F32_80B2D5B8)))
            as f64,
        target as u32,
        point.as_mut_ptr() as u32,
        platform::read_u32(actor + 0xAA4) & 0xFF,
    );
    let bucket = platform::in_frame(crate::platform::rel(0x80A6_7F40u32), || fn_80a67f40(actor, target, player, 0xFFFF));
    if found != 0xFFFF_FFFF {
        // `slw` in 32 bits with a five-bit count (`& 31`), then the byte: counts
        // of 8 and up leave no bit in the byte; 32..39 wrap to 0..7.
        if platform::read_u8(actor + 0xAAD) & ((1u32 << (player & 31)) as u8) != 0 {
            let bits = platform::read_u8(actor + 0xAAD) | ((1u32 << (found & 31)) as u8);
            platform::write_u8(actor + 0xAAD, bits);
        }
        let sub_target = call1(W124_FN_8005FB90, found) as usize;
        platform::in_frame(crate::platform::rel(0x80A6_7F40u32), || fn_80a67f40(actor, sub_target, found & 0xFF, bucket));
        let bits = platform::read_u8(actor + 0xAAC) | ((1u32 << (found & 31)) as u8);
        platform::write_u8(actor + 0xAAC, bits);
    }
}

/// Scans the four player slots for one whose x is inside the actor's band.
///
/// Slots already claimed by `+0xAAC` and empty slots are skipped; the scan
/// stops at the first player within `16.0` of the actor's x.
///
/// # Original
/// - Ghidra: `FUN_80a682a0` at `0x80A682A0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a682a0_FUN_80a682a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// `1` when a free player is inside `x Ã‚± 16.0`, `0` otherwise.
///
/// # Side effects
/// None; the four player queries are read-only.
///
/// # Safety
/// `actor` must be live; the player list must be stable.
///
/// # Confidence
/// medium - the scan is literal; the export's dead `ldexpf`/GQR prologue and
/// epilogue artefacts are elided and hide no value.
pub unsafe fn fn_80a682a0(actor: usize) -> u32 {
    let left = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(W124_F32_80B4939C));
    let right = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + read_f32(crate::platform::rel(W124_F32_80B4939C));
    let mut bit = 1u8;
    let mut index = 0u32;
    loop {
        let mut skip = platform::read_u8(actor + 0xAAC) & bit != 0;
        if !skip {
            let player = call1(W124_FN_8005F900, index) as usize;
            if player == 0 {
                skip = true;
            } else {
                let x = read_f32(player + 0xAC);
                skip = x < left || right < x;
            }
        }
        if !skip {
            return 1;
        }
        index += 1;
        bit <<= 1;
        if index > 3 {
            return 0;
        }
    }
}

/// Reports whether every live player is attached to this goal set.
///
/// The count of set bits in the `+0xAAC` mask is compared with the global
/// player count; `countLeadingZeros(count - limit) >> 5` is the equality test.
///
/// # Original
/// - Ghidra: `FUN_80a68380` at `0x80A68380` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a68380_FUN_80a68380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// `1` when the mask holds exactly `0x80429CA0` bits, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live through `+0xAAC`.
///
/// # Confidence
/// high - the four bit tests and the equality idiom are literal.
pub unsafe fn fn_80a68380(actor: usize) -> u32 {
    let bits = platform::read_u8(actor + 0xAAC);
    let mut count = (bits & 1 != 0) as u32;
    if bits & 2 != 0 {
        count += 1;
    }
    if bits & 4 != 0 {
        count += 1;
    }
    if bits & 8 != 0 {
        count += 1;
    }
    let limit = platform::read_u32(W124_DAT_80429CA0);
    count.wrapping_sub(limit).leading_zeros() >> 5
}

/// Marks the goal set for release when any attached player is still loaded.
///
/// For every bit set in `+0xAAC`, the player is resolved through `0x8005FB90`
/// and tested with [`fn_80a68460`]; a positive answer stores `1` at `+0xA94`.
///
/// # Original
/// - Ghidra: `FUN_80a683d0` at `0x80A683D0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a683d0_FUN_80a683d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xA94` when a bound player is still attached.
///
/// # Safety
/// `actor` must be live and the player list stable.
///
/// # Confidence
/// high - the loop bound, mask and store are literal.
pub unsafe fn fn_80a683d0(actor: usize) {
    let mut bit = 1u8;
    let mut index = 0u32;
    loop {
        if platform::read_u8(actor + 0xAAC) & bit != 0 {
            let player = call1(W124_FN_8005FB90, index) as usize;
            if platform::in_frame(crate::platform::rel(0x80A6_8460u32), || fn_80a68460(actor, player)) != 0 {
                platform::write_u32(actor + 0xA94, 1);
            }
        }
        index += 1;
        bit <<= 1;
        if index >= 4 {
            break;
        }
    }
}

/// Tests whether a player (or the player's rider) is still attached.
///
/// The object's `+0x60` vtable `+0xE0` slot is asked first; when it answers
/// zero and the object's kind byte is `2`, the rider returned by `0x8014E9B0`
/// is asked the same question.
///
/// # Original
/// - Ghidra: `FUN_80a68460` at `0x80A68460` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a68460_FUN_80a68460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `_actor` - printed receiver; unused by the body.
/// * `target` - player or sub-object to test.
///
/// # Returns
/// `1` when the object or its rider is attached, `0` otherwise.
///
/// # Side effects
/// Invokes up to two vtable slots and one rider query.
///
/// # Safety
/// `target` and its vtable must be live.
///
/// # Confidence
/// medium - both slot calls and the kind test are literal; the second call's
/// receiver is dropped in the export and is inferred to be the rider.
pub unsafe fn fn_80a68460(_actor: usize, target: usize) -> u32 {
    let vtable = platform::read_u32(target + 0x60) as usize;
    let mut attached = call1(platform::read_u32(vtable + 0xE0) as usize, target as u32);
    if attached == 0 && platform::read_u8(target + 0x38C) == 2 {
        let rider = call1(W124_FN_8014E9B0, target as u32) as usize;
        if rider != 0 {
            let rider_vtable = platform::read_u32(rider + 0x60) as usize;
            attached = call1(platform::read_u32(rider_vtable + 0xE0) as usize, rider as u32);
        }
    }
    (attached != 0) as u32
}

/// Main per-frame step of the goal-set actor.
///
/// A frame-counter gate and a random stamp choose between the timed capture
/// path (180-frame entry timer, per-player attach through [`fn_80a68170`], the
/// countdown and the [`fn_80a682a0`] band scan) and the quick path (30/90-frame
/// retries, item gate `0x80056CF0(id 0xB7)`, then [`fn_80a683d0`]). Both
/// endings raise the `0x80B725D0` state record through the vtable `+0xD4` slot.
///
/// # Original
/// - Ghidra: `FUN_80a684f0` at `0x80A684F0` (864 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a684f0_FUN_80a684f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD6C` entry call and all three `0x802DCDB8`
///   exit calls; they are the `_savegpr_25`/`_restgpr_25` pair and the early
///   exits jump to the same epilogue.
///
/// # Arguments
/// * `actor` - the goal-set actor (`r3`, `lbz r0,0xAAE(r3)`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Attaches players, writes the timer at `+0xAA8`, the flags at `+0xA94`/
/// `+0xA98`/`+0xAAB`, the mask at `+0xAAC` and the global flag word.
///
/// # Safety
/// The actor and every player it resolves must be live.
///
/// # Confidence
/// medium - every branch, timer and store is literal; the stamp test is the
/// export's `((x ^ 1) >> 1) - ((x ^ 1) & x) < 0` idiom for `x > 1`.
pub unsafe fn fn_80a684f0(actor: usize) {
    let frames = platform::read_u32(platform::read_u32(W124_DAT_8042A070) as usize + 4);
    if platform::read_u8(actor + 0xAAE) == 0 || ((frames.wrapping_add(0xFFF) >> 12) as u16) == 0 {
        return;
    }

    let stamp = call0_ret_u32(W124_FN_8005FEF0);
    let flipped = stamp ^ 1;
    // observed: the export's signed test is true exactly when `stamp > 1`.
    if (flipped >> 1).wrapping_sub(flipped & stamp) as i32 >= 0 {
        // Quick path: no entry timer, attach and retry with 30/90 frames.
        let mut bit = 1u8;
        let mut index = 0u32;
        loop {
            if platform::read_u8(actor + 0xAAC) & bit == 0
                && platform::read_u8(actor + 0xAAE) & bit != 0
            {
                let player = call1(W124_FN_8005FB90, index) as usize;
                if call1(W124_FN_8004DD00, player as u32) == 0 {
                    platform::write_u32(actor + 0xA98, 1);
                    platform::in_frame(crate::platform::rel(0x80A6_8170u32), || fn_80a68170(actor, player, index & 0xFF));
                    if platform::in_frame(crate::platform::rel(0x80A6_8460u32), || fn_80a68460(actor, player)) == 0 {
                        crate::game::layouts::DActor::at(actor as usize).set_exec_stop_mask(0);
                        platform::write_u8(actor + 0xAAC, platform::read_u8(actor + 0xAAC) | bit);
                        platform::write_u16(actor + 0xAA8, 0x5A);
                    } else {
                        platform::write_u32(actor + 0xA94, 1);
                    }
                }
            }
            index += 1;
            bit <<= 1;
            if index >= 4 {
                break;
            }
        }
        if platform::read_u8(actor + 0xAAC) == 0 {
            return;
        }
        let object = call0_ret_u32(W124_FN_80060090) as usize;
        if object == 0 {
            platform::write_u16(actor + 0xAA8, 0);
        } else {
            if call2(W124_FN_80056CF0, object as u32, 0xB7) != 0 {
                platform::write_u16(actor + 0xAA8, 0);
            }
            let vtable = platform::read_u32(object + 0x60) as usize;
            let character = call1(platform::read_u32(vtable + 0x6C) as usize, object as u32) as usize;
            let slot = platform::read_u8(character) as i8 as i32;
            let player = call1(W124_FN_8005FB90, slot as u32) as usize;
            if player != 0 && call1(W124_FN_8004DD00, player as u32) != 0 {
                platform::write_u16(actor + 0xAA8, 0);
            }
        }
        let timer = platform::read_u16(actor + 0xAA8);
        if timer != 0 {
            platform::write_u16(actor + 0xAA8, timer.wrapping_sub(1));
        }
        if platform::read_u16(actor + 0xAA8) == 0 {
            platform::write_u32(
                platform::read_u32(W124_DAT_80429C94) as usize + 0x10,
                platform::read_u32(platform::read_u32(W124_DAT_80429C94) as usize + 0x10) | 4,
            );
            platform::in_frame(crate::platform::rel(0x80A6_7B40u32), || fn_80a67b40(actor));
            platform::in_frame(crate::platform::rel(0x80A6_83D0u32), || fn_80a683d0(actor));
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W124_STATE_80B725D0),
            );
        }
        return;
    }

    // Timed path.
    if platform::read_u8(actor + 0xAAC) == 0 {
        platform::write_u16(actor + 0xAA8, read_f32(crate::platform::rel(W124_F32_80B493A0)) as u16);
    }
    let mut bit = 1u8;
    let mut index = 0u32;
    loop {
        if platform::read_u8(actor + 0xAAC) & bit == 0
            && platform::read_u8(actor + 0xAAE) & bit != 0
        {
            let player = call1(W124_FN_8005FB90, index) as usize;
            if call1(W124_FN_8004DD00, player as u32) == 0 {
                platform::write_u32(actor + 0xA98, 1);
                platform::in_frame(crate::platform::rel(0x80A6_8170u32), || fn_80a68170(actor, player, index & 0xFF));
                let vtable = platform::read_u32(player + 0x60) as usize;
                if call1(platform::read_u32(vtable + 0xE0) as usize, player as u32) == 0 {
                    crate::game::layouts::DActor::at(actor as usize).set_exec_stop_mask(0);
                    platform::write_u8(actor + 0xAAC, platform::read_u8(actor + 0xAAC) | bit);
                }
            }
        }
        index += 1;
        bit <<= 1;
        if index >= 4 {
            break;
        }
    }
    if fn_80a68380(actor) != 0 {
        platform::write_u16(actor + 0xAA8, 0);
        platform::write_u8(actor + 0xAAB, 1);
    }
    let timer = platform::read_u16(actor + 0xAA8);
    if timer != 0 {
        platform::write_u16(actor + 0xAA8, timer.wrapping_sub(1));
    }
    if platform::read_u16(actor + 0xAA8) == 0 {
        let scan = platform::in_frame(crate::platform::rel(0x80A6_82A0u32), || fn_80a682a0(actor));
        if scan == 0 || platform::read_u8(actor + 0xAAB) != 0 {
            platform::write_u32(
                platform::read_u32(W124_DAT_80429C94) as usize + 0x10,
                platform::read_u32(platform::read_u32(W124_DAT_80429C94) as usize + 0x10) | 4,
            );
            platform::in_frame(crate::platform::rel(0x80A6_7B40u32), || fn_80a67b40(actor));
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W124_STATE_80B725D0),
            );
        } else {
            platform::write_u8(actor + 0xAAB, 1);
            platform::write_u16(actor + 0xAA8, read_f32(crate::platform::rel(W124_F32_80B493A4)) as u16);
        }
    }
}

/// Refreshes the two goal-set matrix holders and rewinds the clip when idle.
///
/// # Original
/// - Ghidra: `FUN_80a68850` at `0x80A68850` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a68850_FUN_80a68850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x14` slot of the `+0x72C` holder, the `+0x1C` slot of the
/// `+0x58C` holder, and rewinds `+0x72C` when the frame is `0.0`, `100.0` or
/// `200.0`.
///
/// # Safety
/// Both holders and their vtables must be live.
///
/// # Confidence
/// medium - the two slots and the three compares are literal; the holder roles
/// are inferred from the offsets.
pub unsafe fn fn_80a68850(actor: usize) {
    let vtable = platform::read_u32(actor + 0x72C) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, (actor + 0x72C) as u32);
    let vtable = platform::read_u32(actor + 0x58C) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x58C) as u32);

    let frame = call1_ret_f32(W124_FN_80168080, (actor + 0x60C) as u32) as f64;
    if frame == read_f32(crate::platform::rel(W124_F32_80B2D5CC)) as f64
        || frame == read_f32(crate::platform::rel(W124_F32_80B2D688)) as f64
        || frame == read_f32(crate::platform::rel(W124_F32_80B2D68C)) as f64
    {
        call3_f64(W124_FN_80167B20, 0.0, (actor + 0x72C) as u32, 0);
    }
}

/// Per-frame wrapper: the capture controller first, then the matrix refresh.
///
/// # Original
/// - Ghidra: `FUN_80a68910` at `0x80A68910` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a68910_FUN_80a68910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_80a684f0`] and [`fn_80a68850`].
///
/// # Safety
/// `actor` must stay live across both calls.
///
/// # Confidence
/// high - the two calls are the whole body.
pub unsafe fn fn_80a68910(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A6_84F0u32), || fn_80a684f0(actor));
    platform::in_frame(crate::platform::rel(0x80A6_8850u32), || fn_80a68850(actor));
}

/// Shutdown hook: copies the base height, sets two mode bytes and releases.
///
/// # Original
/// - Ghidra: `FUN_80a689c0` at `0x80A689C0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a689c0_FUN_80a689c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xA90`, the two bytes at `0x80429D48+0xBCA/+0xBCB`, the word at
/// `0x80429F10+0x15C`, and releases the effect context and the holder when
/// their guards are set.
///
/// # Safety
/// The global contexts at `0x80429D48`, `0x80429F10` and `0x80429FB0` must be
/// live.
///
/// # Confidence
/// medium - every offset and both guards are literal; the three global roles
/// are inferred from the neighbouring teardown code.
pub unsafe fn fn_80a689c0(actor: usize) {
    platform::write_u32(actor + 0xA90, platform::read_u32(actor + 0x7E4));
    platform::write_u8(platform::read_u32(W124_DAT_80429D48) as usize + 0xBCA, 1);
    platform::write_u8(platform::read_u32(W124_DAT_80429D48) as usize + 0xBCB, 1);
    platform::write_u32(platform::read_u32(W124_DAT_80429F10) as usize + 0x15C, 1);
    if platform::read_u32(actor + 0xA94) != 0 {
        call1(W124_FN_800CE8C0, platform::read_u32(W124_DAT_80429FB0));
    }
    if platform::read_u32(W124_DAT_8042A328) != 0 {
        call1(W124_FN_80159D20, platform::read_u32(W124_DAT_8042A328));
    }
}

/// Descending floor step with the `0xB0` sound and the `0x80B72610` state.
///
/// When the global flag word has bit 0 set, the actor's `+0xA78` drops by
/// `1.833` down to `-110.0`, `+0xA8C` becomes the height difference scaled by
/// `0x80B2D6A0[slots - 1]`, and on contact the floor is written, bit 1 of the
/// flag word is set and the fall state record is entered.
///
/// # Original
/// - Ghidra: `FUN_80a68a50` at `0x80A68A50` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a68a50_FUN_80a68a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - goal-set actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays sound `0xB0`, writes `+0xA78`/`+0xA8C`, sets a global flag and enters
/// the `0x80B72610` record.
///
/// # Safety
/// `actor` must be live through `+0xA9C`; the sound manager must be live.
///
/// # Confidence
/// medium - the arithmetic, table index and stores are literal; the leading
/// [`fn_80a68850`] call is printed without a receiver and is inferred.
pub unsafe fn fn_80a68a50(actor: usize) {
    // inferred: the export prints this call without arguments; r3 is `actor`.
    platform::in_frame(crate::platform::rel(0x80A6_8850u32), || fn_80a68850(actor));
    if platform::read_u32(platform::read_u32(W124_DAT_80429C94) as usize + 0x10) & 1 != 0 {
        call3(
            W124_FN_801953A0,
            platform::read_u32(W124_DAT_8042A488),
            0xB0,
            1,
        );
        let floor = read_f32(crate::platform::rel(W124_F32_80B2D6B4));
        let height = read_f32(actor + 0xA78) - read_f32(crate::platform::rel(W124_F32_80B2D6B0));
        let slot = platform::read_i32(actor + 0xA9C) as isize - 1;
        let factor = read_f32(crate::platform::rel(W124_TBL_80B2D6A0).wrapping_add((slot * 4) as usize));
        write_f32(actor + 0xA78, height);
        write_f32(
            actor + 0xA8C,
            (read_f32(actor + 0xA90) - read_f32(actor + 0x7E4)) * factor,
        );
        if height <= floor {
            write_f32(actor + 0xA78, floor);
            platform::write_u32(
                platform::read_u32(W124_DAT_80429C94) as usize + 0x10,
                platform::read_u32(platform::read_u32(W124_DAT_80429C94) as usize + 0x10) | 2,
            );
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W124_STATE_80B72610),
            );
        }
    }
}

// --- 127b.4 `0x80A673D0` goal-actor model binder ----------------------------

/// Binds the `g3d/goal_set.brres` model and its five animation sets.
///
/// The animation frame comes from two counters, `+0xAA0 * 2 + +0xAA4`, through
/// the unsigned `2^52` conversion. The model is loaded once and then three
/// characters are bound: `baseA` (`+0x54C`, chr id `0x20`), `toride_std`
/// (`+0x5CC`, id `99`) and `goal_flag` (`+0x58C`, id `0x227`). Each character
/// gets a texture-pattern holder and the two tex-srt holders `+0x700`/`+0x6D4`
/// plus the vis holder `+0x758`; `goal_flag` additionally gets `+0x60C` (from
/// the `wait` pattern), `+0x6A8` and the `wait` tex-srt holder `+0x72C`.
/// `baseA` and `wait` bindings use `0x20` and `0x1`/`0x0` id arguments; the
/// four `0x80166EF0` calls pass the shared frame.
///
/// # Original
/// - Ghidra: `FUN_80a673d0` at `0x80A673D0` (1080 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a673d0_FUN_80a673d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the goal actor; `+0x52C` the model holder, `+0x548` the brres,
///   `+0xAA0`/`+0xAA4` the two frame counters.
///
/// # Side effects
/// Allocates and binds the brres, writes the eight holder objects, four
/// animation frames and two blend weights; calls the `+0x18` slot of both
/// characters.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the binder is straight-line and every name string is in the image.
/// The export's `double` first argument to `0x800690C0` is an artefact of the
/// live `f1` bias word; the stream only stages `r3..r7`.
pub unsafe fn fn_80a673d0(this: usize) {
    let count = (platform::read_u32(this + 0xAA0) << 1)
        .wrapping_add(platform::read_u32(this + 0xAA4))
        ^ 0x8000_0000;
    let biased = f64::from_bits((0x4330_0000u64 << 32) | count as u64);
    let frame = (biased - read_f64(crate::platform::rel(W145_F64_80B2D5E8))) as f32;

    call5(
        FN_800690C0,
        (this + 0x52C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let brres = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038).wrapping_add(4),
        crate::platform::rel(W145_STR_80B493D4),
        crate::platform::rel(W145_STR_80B493C0),
    );
    platform::write_u32(this + 0x548, brres);

    // --- baseA character at +0x54C and tex-pattern holder at +0x700 ---
    let mut chr = crate::platform::GuestLocal::new( [call2(FN_80239E30, (this + 0x548) as u32, crate::platform::rel(W145_STR_80B493E0))]);
    call6(
        FN_80169D90,
        (this + 0x54C) as u32,
        chr.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x54C) as u32);

    let mut pat = crate::platform::GuestLocal::new( [call2(FN_8023A200, (this + 0x548) as u32, crate::platform::rel(W145_STR_80B493E0))]);
    call6(
        FN_80166830,
        (this + 0x700) as u32,
        chr.as_ptr() as u32,
        pat.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0,
        1,
    );
    call5(
        FN_80166BD0,
        (this + 0x700) as u32,
        (this + 0x54C) as u32,
        pat.as_ptr() as u32,
        0,
        1,
    );
    let holder = this + 0x54C;
    let vtable = platform::read_u32(holder) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        holder as u32,
        (this + 0x700) as u32,
    );
    call3_f64(FN_80166EF0, frame as f64, (this + 0x700) as u32, 0);
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(W145_F32_80B2D5CC)) as f64,
        (this + 0x700) as u32,
        0,
    );

    // --- toride_std character at +0x5CC and holder at +0x6D4 ---
    let mut toride = crate::platform::GuestLocal::new( [call2(
        FN_80239E30,
        (this + 0x548) as u32,
        crate::platform::rel(W145_STR_80B493E8),
    )]);
    call6(
        FN_80169D90,
        (this + 0x5CC) as u32,
        toride.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        99,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x5CC) as u32);

    let mut toride_pat = crate::platform::GuestLocal::new( [call2(
        FN_8023A200,
        (this + 0x548) as u32,
        crate::platform::rel(W145_STR_80B493E8),
    )]);
    call6(
        FN_80166830,
        (this + 0x6D4) as u32,
        toride.as_ptr() as u32,
        toride_pat.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0,
        1,
    );
    call5(
        FN_80166BD0,
        (this + 0x6D4) as u32,
        (this + 0x5CC) as u32,
        toride_pat.as_ptr() as u32,
        0,
        1,
    );
    let holder = this + 0x5CC;
    let vtable = platform::read_u32(holder) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        holder as u32,
        (this + 0x6D4) as u32,
    );
    call3_f64(FN_80166EF0, frame as f64, (this + 0x6D4) as u32, 0);
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(W145_F32_80B2D5CC)) as f64,
        (this + 0x6D4) as u32,
        0,
    );

    let mut vis = crate::platform::GuestLocal::new( [call2(
        0x8023_A120,
        (this + 0x548) as u32,
        crate::platform::rel(W145_STR_80B493E8),
    )]);
    call5(
        0x8016_7C40,
        (this + 0x758) as u32,
        toride.as_ptr() as u32,
        vis.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0,
    );
    call4(
        0x8016_7D60,
        (this + 0x758) as u32,
        (this + 0x5CC) as u32,
        vis.as_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B2D5D4)) as f64,
        (this + 0x5CC) as u32,
        (this + 0x758) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W145_F32_80B2D5CC)) as f64,
        (this + 0x758) as u32,
    );
    call2_f64(FN_80168FE0, frame as f64, (this + 0x758) as u32);

    // --- goal_flag character at +0x58C, its +0x60C and +0x6A8 holders ---
    let mut flag = crate::platform::GuestLocal::new( [call2(
        FN_80239E30,
        (this + 0x548) as u32,
        crate::platform::rel(W145_STR_80B493F4),
    )]);
    call6(
        FN_80169D90,
        (this + 0x58C) as u32,
        flag.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0x227,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x58C) as u32);
    call2(FN_8016A000, (this + 0x58C) as u32, (this + 0x524) as u32);

    let mut wait_pat = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (this + 0x548) as u32, crate::platform::rel(W145_STR_80B49400))]);
    call5(
        FN_801650D0,
        (this + 0x60C) as u32,
        flag.as_ptr() as u32,
        wait_pat.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0,
    );
    call4(
        FN_801651F0,
        (this + 0x60C) as u32,
        (this + 0x58C) as u32,
        wait_pat.as_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B2D5D4)) as f64,
        (this + 0x58C) as u32,
        (this + 0x60C) as u32,
    );

    let flag_pat = call2(FN_8023A200, (this + 0x548) as u32, crate::platform::rel(W145_STR_80B493F4));
    platform::write_u32(this + 0x6A4, flag_pat);
    let mut flag_pat_pair = crate::platform::GuestLocal::new( [flag_pat]);
    let mut flag_chr = crate::platform::GuestLocal::new( [flag[0]]);
    call6(
        FN_80166830,
        (this + 0x6A8) as u32,
        flag_chr.as_mut_ptr() as u32,
        flag_pat_pair.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0,
        1,
    );
    call5(
        FN_80166BD0,
        (this + 0x6A8) as u32,
        (this + 0x58C) as u32,
        flag_pat_pair.as_ptr() as u32,
        0,
        1,
    );
    let holder = this + 0x58C;
    let vtable = platform::read_u32(holder) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        holder as u32,
        (this + 0x6A8) as u32,
    );
    call3_f64(FN_80166EF0, frame as f64, (this + 0x6A8) as u32, 0);
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(W145_F32_80B2D5CC)) as f64,
        (this + 0x6A8) as u32,
        0,
    );

    let mut tex_srt = crate::platform::GuestLocal::new( [call2(FN_8023A270, (this + 0x548) as u32, crate::platform::rel(W145_STR_80B49400))]);
    call6(
        FN_80167420,
        (this + 0x72C) as u32,
        flag_chr.as_ptr() as u32,
        tex_srt.as_mut_ptr() as u32,
        (this + 0x52C) as u32,
        0,
        1,
    );
    call5(
        FN_80167800,
        (this + 0x72C) as u32,
        (this + 0x58C) as u32,
        tex_srt.as_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B2D5D4)) as f64,
        (this + 0x58C) as u32,
        (this + 0x72C) as u32,
    );

    call1(FN_800690E0, (this + 0x52C) as u32);
}


/// Disposes a `daikonbouBig` state record.
///
/// The first-variant registration callback: clear the record through
/// `0x8015F800` and, when `mode` is positive, run the extra free
/// `0x802B9280`. The record is returned unchanged, as every callback in this
/// file does.
///
/// # Original
/// - Ghidra: `FUN_80a69010` at `0x80A69010` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69010_FUN_80a69010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state record; zero is returned without a call.
/// * `mode` - positive values run the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the guard and both calls are explicit in the export.
pub unsafe fn fn_80a69010(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a69130` at `0x80A69130` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69130_FUN_80a69130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a69130(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a69160` at `0x80A69160` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a69160_FUN_80a69160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a69160(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
