//! `dIceMng_c`: 17 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B8440
// ---------------------------------------------------------------------------

/// Constructs a marker record and bumps the live-record count.
///
/// `+0x64` stores the owner, `+4` becomes `-1`, and the fields at `+0xC`,
/// `+0x1C`, `+0x2C` and `+0x34..+0x60` are zeroed. The timer triple is set to
/// `(0, 0, 4)` through [`d_ice_mng_set_ice_status`].
///
/// # Original
/// - Ghidra: `FUN_800b8440` at `0x800B8440` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8440_FUN_800b8440.c`
/// - observed: the literal store list, `FUN_800b86f0(param_1,0,0,4);` and the
///   `*(int *)(unaff_r13 + -0x5718) = ... + 1;` increment.
///
/// # Arguments
/// - `this`: marker record to construct.
/// - `owner`: object stored at `+0x64`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Zeroes and initialises the record and increments [`W62_MARKER_COUNT`].
///
/// # Safety
/// `this` must be writable through `+0x64`.
///
/// # Confidence
/// high - every store and the count increment are literal.
pub unsafe fn d_ice_mng_construct(this: usize, owner: u32) -> usize {
    write_u32(this + 0x64, owner);
    write_u32(this + 4, 0xFFFF_FFFF);
    for offset in [
        0x0Cusize, 0x1C, 0x2C, 0x34, 0x38, 0x3C, 0x40, 0x44, 0x48, 0x4C, 0x50, 0x54, 0x58,
        0x5C, 0x60,
    ] {
        write_u32(this + offset, 0);
    }
    platform::call4(0x800B_86F0, this as u32, 0, 0, 4);
    write_u32(W62_MARKER_COUNT, read_u32(W62_MARKER_COUNT) + 1);
    this
}

// ---------------------------------------------------------------------------
// 0x800B84E0
// ---------------------------------------------------------------------------

/// Releases a marker record and decrements the live-record count.
///
/// When `+0xC` is non-zero the function calls `0x800B8850` first, then always
/// decrements [`W62_MARKER_COUNT`] and frees the record through `0x802B9280`
/// when `release` is positive.
///
/// # Original
/// - Ghidra: `FUN_800b84e0` at `0x800B84E0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b84e0_FUN_800b84e0.c`
/// - observed: `if (*(int *)(param_1 + 0xc) != 0) { FUN_800b8850(); }`, the
///   `r13-0x5718` decrement and the `0 < param_2` free call.
///
/// # Arguments
/// - `this`: record to release.
/// - `release`: when positive, free the record.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Optionally clears the slot table, decrements the count and frees memory.
///
/// # Safety
/// `this` must be a live record; the export drops `0x800B8850`'s argument,
/// which is restored here as `this`.
///
/// # Confidence
/// medium - all offsets and the free path are literal; the dropped argument of
/// `0x800B8850` is inferred from the surrounding pair.
pub unsafe fn d_ice_mng_destruct(this: usize, release: i32) -> usize {
    if this != 0 {
        if read_u32(this + 0xC) != 0 {
            platform::call1(0x800B_8850, this as u32);
        }
        write_u32(W62_MARKER_COUNT, read_u32(W62_MARKER_COUNT) - 1);
        if release > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B86F0
// ---------------------------------------------------------------------------

/// Stores the three timer/state words at `+0x20`, `+0x24` and `+0x28`.
///
/// # Original
/// - Ghidra: `FUN_800b86f0` at `0x800B86F0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b86f0_FUN_800b86f0.c`
/// - observed: `*(undefined4 *)(param_1 + 0x20) = param_2;` and the two
///   following stores.
///
/// # Arguments
/// - `this`: marker record.
/// - `a`, `b`, `c`: values for `+0x20`, `+0x24`, `+0x28`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three word stores.
///
/// # Safety
/// `this` must be writable through `+0x28`.
///
/// # Confidence
/// high - the three stores are literal.
pub unsafe fn d_ice_mng_set_ice_status(this: usize, a: u32, b: u32, c: u32) {
    write_u32(this + 0x20, a);
    write_u32(this + 0x24, b);
    write_u32(this + 0x28, c);
}

// ---------------------------------------------------------------------------
// 0x800B88D0
// ---------------------------------------------------------------------------

/// Loads the initial timer value for the record's selected variant.
///
/// The table is `0x1E0, 0xF, 0x8C, 0x3C, 0x1E` followed by the word at
/// `0x802F0CF4`; the selector is the signed word at `+0x1C`. The chosen value
/// is copied into both `+4` and `+8`.
///
/// # Original
/// - Ghidra: `FUN_800b88d0` at `0x800B88D0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b88d0_FUN_800b88d0.c`
/// - observed: the five literal table stores, `local_18[5] = DAT_802f0cf4;`,
///   the `*(int *)(param_1 + 0x1c)` index and the two stores.
///
/// # Arguments
/// - `this`: marker record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+4` and `+8`.
///
/// # Safety
/// `this+0x1C` must hold an index in `0..5`.
///
/// # Confidence
/// high - the table, selector and stores are literal.
pub unsafe fn d_ice_mng_set_time(this: usize) {
    // observed: the six words are built at `r1+8` and `lwzx` reads
    // `r1 + 8 + index * 4` with no bounds check, so the table lives in the
    // original's frame and any index reads what is there.
    let table = crate::platform::GuestLocal::at_frame(
        8,
        [0x1E0u32, 0xF, 0x8C, 0x3C, 0x1E, read_u32(0x802F_0CF4)],
    );
    let index = read_i32(this + 0x1C);
    let value = read_u32((table.as_ptr() as u32).wrapping_add((index as u32) << 2) as usize);
    write_u32(this + 4, value);
    write_u32(this + 8, value);
}

// ---------------------------------------------------------------------------
// 0x800B8930
// ---------------------------------------------------------------------------

/// Raises the record's timer floor to `variant + 1` and refreshes its state.
///
/// The table is `0x5A, 10, 0x3C, 10, 0xF` plus the word at `0x802F0D0C`,
/// indexed by `+0x1C`. Only when the current `+4` is below `table[index] + 1`
/// are `+4`/`+8` raised. `0x800B8B30` is then called on the record.
///
/// # Original
/// - Ghidra: `FUN_800b8930` at `0x800B8930` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8930_FUN_800b8930.c`
/// - observed: the five literal table stores, `local_18[5] = DAT_802f0d0c;`,
///   `iVar1 = local_18[index] + 1;` and the guarded pair of stores.
///
/// # Arguments
/// - `this`: marker record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May raise `+4`/`+8` and calls `0x800B8B30`.
///
/// # Safety
/// `this+0x1C` must hold an index in `0..5`; the export drops the argument of
/// `0x800B8B30`, restored here as `this`.
///
/// # Confidence
/// medium - the table, guard and stores are literal; the dropped argument of
/// `0x800B8B30` is inferred from the record being refreshed.
pub unsafe fn d_ice_mng_set_non_melt_time(this: usize) {
    // observed: the table is built at `r1+8` and read with an unchecked
    // `lwzx` at `r1 + 8 + index * 4`.
    let table = crate::platform::GuestLocal::at_frame(
        8,
        [0x5Au32, 10, 0x3C, 10, 0xF, read_u32(0x802F_0D0C)],
    );
    let index = read_i32(this + 0x1C);
    let value = read_u32((table.as_ptr() as u32).wrapping_add((index as u32) << 2) as usize)
        .wrapping_add(1);
    if read_i32(this + 4) < value as i32 {
        write_u32(this + 4, value);
        write_u32(this + 8, value);
    }
    platform::call1(0x800B_8B30, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800B89B0
// ---------------------------------------------------------------------------

/// Reports whether the record's `+4` value is at or below the variant limit.
///
/// The table is again `0x5A, 10, 0x3C, 10, 0xF` plus the word at
/// `0x802F0D24`. The return value keeps the decompiler's exact arithmetic:
/// `sign(table[index]) + (u32)(+4 <= table[index]) - sign(+4)`, i.e. `1` when
/// `+4` is at or below a non-negative limit, `0` otherwise, and `-1` for a
/// negative limit.
///
/// # Original
/// - Ghidra: `FUN_800b89b0` at `0x800B89B0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b89b0_FUN_800b89b0.c`
/// - observed: the table stores and the literal expression
///   `((int)local_18[idx] >> 0x1f) + ((uint)(*(uint *)(param_1 + 4) <=
///   local_18[idx]) - ((int)*(uint *)(param_1 + 4) >> 0x1f))`.
///
/// # Arguments
/// - `this`: marker record.
///
/// # Returns
/// `1` when signed `+4` is at or below the signed variant limit, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x1C` must hold an index in `0..5`.
///
/// # Confidence
/// medium - the arithmetic is reproduced literally, but the intended meaning
/// ("at or below") is inferred from the table shape.
pub unsafe fn d_ice_mng_check_melt_shake(this: usize) -> i32 {
    // observed: the table is built at `r1+8` and read with an unchecked
    // `lwzx` at `r1 + 8 + index * 4`.
    let table = crate::platform::GuestLocal::at_frame(
        8,
        [0x5Au32, 10, 0x3C, 10, 0xF, read_u32(0x802F_0D24)],
    );
    let index = read_i32(this + 0x1C);
    let limit = read_u32((table.as_ptr() as u32).wrapping_add((index as u32) << 2) as usize);
    let value = read_u32(this + 4);
    // observed 0x800B89E8..0x800B8A08: `rlwinm 1,31,31` (bit 31 of value) +
    // `srawi 31` (sign of limit) + `subfc/adde` carry (unsigned limit >= value),
    // which is exactly the signed `(value as i32) <= (limit as i32)` as 0/1.
    let sign_limit = (limit as i32) >> 31;
    let within = u32::from(value <= limit) as i32;
    let sign_value = (value >> 31) as i32;
    sign_limit.wrapping_add(within).wrapping_add(sign_value)
}

// ---------------------------------------------------------------------------
// 0x800B8A20
// ---------------------------------------------------------------------------

/// Scans the handle array at `+0x34` for an actor that matches `key`.
///
/// The count lives at `+0x00`; the handles start at `+0x34` and are walked as
/// a `4`-stride array. Every non-null handle is resolved through `0x80162D00`
/// and the resulting actor is compared with `key` through `0x8011C6E0`.
///
/// # Original
/// - Ghidra: `FUN_800b8a20` at `0x800B8A20` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8a20_FUN_800b8a20.c`
/// - observed: `if (*param_1 <= iVar3) return 0;`, `piVar4[0xd] != 0` (the
///   `+0x34` handle, `0xD * 4`), `uVar1 = FUN_80162d00();` and
///   `iVar2 = FUN_8011c6e0(uVar1,param_2);`.
///
/// # Arguments
/// - `this`: object whose `+0x00` is a count and whose `+0x34` is a handle
///   array.
/// - `key`: second argument of the comparison helper.
///
/// # Returns
/// `1` on the first match, `0` when the whole array was scanned.
///
/// # Side effects
/// Calls two helpers per live handle.
///
/// # Safety
/// `this` must describe `count` readable handles and every handle must be
/// resolvable.
///
/// # Confidence
/// medium - the loop and the `+0x34` stride are literal; `0x80162D00`'s
/// receiver was dropped by the export and is recovered as the handle itself.
pub unsafe fn d_ice_mng_check_instant_break(this: usize, key: u32) -> u32 {
    let count = read_i32(this);
    let mut index = 0i32;
    let mut slot = this;
    loop {
        if count <= index {
            return 0;
        }
        let handle = read_u32(slot + 0x34);
        if handle != 0 {
            // inferred: the export prints `FUN_80162d00()` without arguments.
            let actor = platform::call1(0x8016_2D00, handle);
            if platform::call2(0x8011_C6E0, actor, key) != 0 {
                return 1;
            }
        }
        slot += 4;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8AB0
// ---------------------------------------------------------------------------

/// Marks the `+0x5DC` flag of every live actor in the handle array.
///
/// # Original
/// - Ghidra: `FUN_800b8ab0` at `0x800B8AB0` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8ab0_FUN_800b8ab0.c`
/// - observed: the `iVar2 < *param_1` loop, `piVar3[0xd] != 0`, the dropped
///   `FUN_80162d00()` receiver, and `*(undefined4 *)(iVar1 + 0x5dc) = 1;`.
///
/// # Arguments
/// - `this`: object with the count at `+0x00` and handles at `+0x34`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to `actor+0x5DC` for every resolvable actor.
///
/// # Safety
/// `this` must describe readable handles and every actor must be live.
///
/// # Confidence
/// medium - the loop, stride and store are literal; the dropped resolver
/// argument is recovered as the handle.
pub unsafe fn d_ice_mng_set_melt_shake(this: usize) {
    let count = read_i32(this);
    let mut index = 0i32;
    while index < count {
        let handle = read_u32(this + index as usize * 4 + 0x34);
        if handle != 0 {
            let actor = platform::call1(0x8016_2D00, handle);
            if actor != 0 {
                write_u32(actor as usize + 0x5dc, 1);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8B30
// ---------------------------------------------------------------------------

/// Clears the `+0x5DC` flag of every live actor in the handle array.
///
/// The exact twin of [`d_ice_mng_set_melt_shake`] with a zero store.
///
/// # Original
/// - Ghidra: `FUN_800b8b30` at `0x800B8B30` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8b30_FUN_800b8b30.c`
/// - observed: the same loop, `piVar3[0xd] != 0`, the dropped
///   `FUN_80162d00()` receiver, and `*(undefined4 *)(iVar1 + 0x5dc) = 0;`.
///
/// # Arguments
/// - `this`: object with the count at `+0x00` and handles at `+0x34`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `actor+0x5DC` for every resolvable actor.
///
/// # Safety
/// `this` must describe readable handles and every actor must be live.
///
/// # Confidence
/// medium - identical structure to the `1` variant; the dropped resolver
/// argument is recovered as the handle.
pub unsafe fn d_ice_mng_stop_melt_shake(this: usize) {
    let count = read_i32(this);
    let mut index = 0i32;
    while index < count {
        let handle = read_u32(this + index as usize * 4 + 0x34);
        if handle != 0 {
            let actor = platform::call1(0x8016_2D00, handle);
            if actor != 0 {
                write_u32(actor as usize + 0x5dc, 0);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8BB0
// ---------------------------------------------------------------------------

/// Runs the release helper `0x8011DF00` on every live actor.
///
/// # Original
/// - Ghidra: `FUN_800b8bb0` at `0x800B8BB0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8bb0_FUN_800b8bb0.c`
/// - observed: the same count/`+0x34` loop and the dropped calls
///   `iVar1 = FUN_80162d00(); ... FUN_8011df00();`.
///
/// # Arguments
/// - `this`: object with the count at `+0x00` and handles at `+0x34`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the release helper once per resolvable actor.
///
/// # Safety
/// `this` must describe readable handles; the callee's effect is unknown
/// beyond the fact that the export discards its result.
///
/// # Confidence
/// medium - the loop is literal; both dropped argument lists are recovered as
/// the handle and the resolved actor.
pub unsafe fn d_ice_mng_break_effect(this: usize) {
    let count = read_i32(this);
    let mut index = 0i32;
    while index < count {
        let handle = read_u32(this + index as usize * 4 + 0x34);
        if handle != 0 {
            let actor = platform::call1(0x8016_2D00, handle);
            if actor != 0 {
                // inferred: the export prints `FUN_8011df00()` with no
                // arguments; the resolved actor is the only live value.
                platform::call1(0x8011_DF00, actor);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8C30
// ---------------------------------------------------------------------------

/// Posts an event and releases every live actor through its own vtable.
///
/// First a `0x26C` event is published on the owner at
/// [`W75_G_EVENT_OWNER`], carrying a transform built by `0x8006A4B0` from the
/// scene object's `+0xAC` word. Then each non-null handle at `+0x34` is
/// resolved and its `+0x394` sub-object's vtable slot `+0x18` is called with
/// [`W75_RELEASE_ARGUMENT`].
///
/// # Original
/// - Ghidra: `FUN_800b8c30` at `0x800B8C30` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8c30_FUN_800b8c30.c`
/// - observed: `uVar4 = *(undefined4 *)(unaff_r13 + -0x5920);`,
///   `FUN_8006a4b0(auStack_18,param_1[0x19] + 0xac);`,
///   `FUN_80198c30(uVar4,0x26c,auStack_18,0);`, the `+0x34` handle loop and
///   `(**(code **)(*(int *)(iVar1 + 0x394) + 0x18))(...)`.
///
/// # Arguments
/// - `this`: object with the count at `+0x00` and handles at `+0x34`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Publishes one event and calls one vtable slot per actor.
///
/// # Safety
/// The owner, the scene word and every actor must be live.
///
/// # Confidence
/// medium - the event id and both call shapes are literal; the transform
/// buffer size is not printed (an 8-byte slot is named, 0x20 is reserved) and
/// the sub-object role at `+0x394` is inferred from the vtable use.
pub unsafe fn d_ice_mng_begin_melt_normal(this: usize) {
    let owner = read_u32(W75_G_EVENT_OWNER);
    // observed: `auStack_18 [8]`; inferred: a transform buffer, so the full
    // 0x20 bytes are reserved rather than the 8 the export named.
    let mut transform = crate::platform::GuestLocal::new( [0u32;
 8]);
    platform::call2(
        0x8006_A4B0,
        transform.as_mut_ptr() as u32,
        read_u32(this + 0x64).wrapping_add(0xac),
    );
    platform::call4(
        0x8019_8C30,
        owner,
        0x26c,
        transform.as_mut_ptr() as u32,
        0,
    );
    let count = read_i32(this);
    let mut index = 0i32;
    while index < count {
        let handle = read_u32(this + index as usize * 4 + 0x34);
        if handle != 0 {
            let actor = platform::call1(0x8016_2D00, handle);
            if actor != 0 {
                let vtable = read_u32(actor as usize + 0x394) as usize;
                let release = read_u32(vtable + 0x18) as usize;
                platform::call2(release, actor + 0x394, W75_RELEASE_ARGUMENT as u32);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8550
// ---------------------------------------------------------------------------

/// Starts the timer record: picks its state, arms the phase and queues a sound.
///
/// The state comes from [`d_ice_mng_get_ice_act`]; the previous "state mirror" word at
/// `+0x20` becomes the variant selector at `+0x1C`, and the `+0x2C` "hold"
/// flag is armed unless the state machine says otherwise. The record then
/// enters phase `1`, builds the `0xAC`-offset matrix of the `+0x64` actor and
/// submits sound id `0x26A` through `0x80198C30`, and finally reloads the
/// countdown through [`d_ice_mng_set_time`].
///
/// # Original
/// - Ghidra: `FUN_800b8550` at `0x800B8550` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8550_FUN_800b8550.c`
/// - observed: `iVar1 = FUN_800b8620();`, the `*(param_1 + 0x10/0x1c/0x18)`
///   stores, the `if (2 < iVar1 - 3U)` block with the `== 2` arm, the
///   `FUN_8006a4b0(auStack_18, *(int *)(param_1 + 100) + 0xac)` call,
///   `FUN_80198c30(uVar3, 0x26a, auStack_18, 0)` and `FUN_800b88d0(param_1)`.
///
/// # Arguments
/// - `this`: timer record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10`..`+0x2C`, runs the matrix builder and the sound submit, and
/// lets [`d_ice_mng_set_time`] rewrite `+0x04`/`+0x08`.
///
/// # Safety
/// `this+0x64` must be a live actor and the sound owner must be initialised.
///
/// # Confidence
/// medium - the branch table and every store are literal; `FUN_800b8620` is
/// printed without arguments, so the record is restored as its receiver.
pub unsafe fn d_ice_mng_initialize(this: usize) {
    let state = platform::call1(0x800B_8620, this as u32);
    let mirror = read_u32(this + 0x20);
    write_u32(this + 0x10, state as u32);
    write_u32(this + 0x1c, mirror);
    write_u32(this + 0x18, 0);

    let mut arm_hold = true;
    // observed: `2 < iVar1 - 3U` is true for every state outside 3..=5.
    if state.wrapping_sub(3) as u32 > 2 {
        if state == 2 {
            if mirror == 1 {
                write_u32(this + 0x10, 1);
            } else {
                write_u32(this + 0x2c, 1);
            }
            arm_hold = false;
        } else if state != 8 && mirror != 5 {
            arm_hold = false;
        }
    }
    if arm_hold {
        write_u32(this + 0x2c, 1);
    }

    write_u32(this + 0x14, 1);
    let owner = read_u32(W94_G_SOUND_OWNER);
    let actor = read_u32(this + 0x64) as usize;
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 4]);
    platform::call2(
        0x8006_A4B0,
        matrix.as_mut_ptr() as u32,
        (actor + 0xac) as u32,
    );
    platform::call4(0x8019_8C30, owner, 0x26a, matrix.as_mut_ptr() as u32, 0);
    platform::call1(0x800B_88D0, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800B8620
// ---------------------------------------------------------------------------

/// Chooses the timer record's state from its mode and the actor's surroundings.
///
/// Modes `1`, `3`, `7` and `8` are returned unchanged. Otherwise the record's
/// actor is probed with `0x80075270`: a hit copies the alternate state at
/// `+0x28`, a miss that also fails the `0x80070CB0` ground test falls back to
/// `2` or `3` depending on [`d_ice_mng_check_low_air`].
///
/// # Original
/// - Ghidra: `FUN_800b8620` at `0x800B8620` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8620_FUN_800b8620.c`
/// - observed: `FUN_8006ced0(&local_28, iVar4);`, the
///   `iVar3 != 1 && iVar3 != 7 && iVar3 != 3 && iVar3 != 8` guard,
///   `FUN_80075270((double)local_28,(double)local_24,*(undefined1 *)(iVar4 +
///   0x38f),0)`, `FUN_80070cb0(iVar4 + 0x1ec)` and
///   `iVar3 = 2 - ((int)(-uVar2 | uVar2) >> 0x1f);`.
///
/// # Arguments
/// - `this`: timer record; `+0x24` is the mode and `+0x64` the actor pointer.
///
/// # Returns
/// The state word `1..=8`.
///
/// # Side effects
/// Runs the position reader, one ground probe and the ground test; no writes.
///
/// # Safety
/// `this+0x64` must be a live actor with a readable `+0x38F` flag.
///
/// # Confidence
/// medium - the guard and both result arms are literal; `2 - (sign of -v|v)`
/// is reproduced as `v != 0 -> 3, else 2`, and `0x800B8CF0` is a GQR helper
/// that stays an address call.
pub unsafe fn d_ice_mng_get_ice_act(this: usize) -> i32 {
    let actor = read_u32(this + 0x64) as usize;
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call2(0x8006_CED0, position.as_mut_ptr() as u32, actor as u32);

    let mode = read_i32(this + 0x24);
    let mut state = mode;
    if mode != 1 && mode != 7 && mode != 3 && mode != 8 {
        let hit = call_f32x2_u32x2(
            0x8007_5270,
            f32::from_bits(position[0]),
            f32::from_bits(position[1]),
            read_u8(actor + 0x38f) as u32,
            0,
        );
        if hit == 0 {
            let ground = platform::call1(0x8007_0CB0, (actor + 0x1ec) as u32);
            if ground == 0 {
                // unknown: 0x800B8CF0 is the untranslated GQR probe helper.
                let probe = platform::call1(0x800B_8CF0, this as u32);
                state = if probe != 0 { 3 } else { 2 };
            }
        } else {
            state = read_i32(this + 0x28);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// 0x800B8850
// ---------------------------------------------------------------------------

/// Releases the twelve `+0x34`-offset handles of a timer record.
///
/// # Original
/// - Ghidra: `FUN_800b8850` at `0x800B8850` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8850_FUN_800b8850.c`
/// - observed: `param_1[3] = 0; *param_1 = 0;`, the twelve-iteration loop over
///   `param_1[0xd]`, `FUN_80162d00();` / `FUN_80162510();` and the
///   `param_1[0xd] = 0;` clear.
///
/// # Arguments
/// - `record`: base of the handle array; `+0x0C` and `+0x00` are the counts.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the two handle accessors per live handle and clears every slot.
///
/// # Safety
/// `record+0x34..+0x63` must be writable.
///
/// # Confidence
/// high - the twelve-iteration bound, both calls and the clears are literal.
pub unsafe fn d_ice_mng_remove_ice(record: usize) {
    write_u32(record + 0x0c, 0);
    write_u32(record, 0);
    let mut index = 0usize;
    while index < 0xc {
        let slot = record + index * 4;
        if read_u32(slot + 0x34) != 0 {
            let handle = platform::call1(0x8016_2D00, read_u32(slot + 0x34));
            if handle != 0 {
                // observed: `r3` still holds the `0x80162D00` result.
                platform::call1(0x8016_2510, handle);
            }
            write_u32(slot + 0x34, 0);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8EE0
// ---------------------------------------------------------------------------

/// Steps the two-phase timer record and reports the current phase.
///
/// Phase `1` counts the `+0x04` word down (unless `+0x2C` says "hold"), runs
/// the `0x800B89B0` limit test and, once the countdown reaches zero, calls
/// [`d_ice_mng_begin_melt_normal`] and switches to phase `2`. Phase `2` switches to phase `3`
/// on the next call. Any other phase reports `3` without touching the record.
///
/// # Original
/// - Ghidra: `FUN_800b8ee0` at `0x800B8EE0` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8ee0_FUN_800b8ee0.c`
/// - observed: `uVar2 = 3;`, the `+0x14 == 1` / `+0x14 == 2` split, the
///   `*(param_1 + 4) + -1` decrement guarded by `+0x2c == 0`, the
///   `FUN_800b8c30(param_1)` / `FUN_800b89b0(param_1)` /
///   `FUN_800b8ab0(param_1)` calls and the `return uVar2` values `0`, `1`, `3`.
///
/// # Arguments
/// - `this`: timer record.
///
/// # Returns
/// `1` when the countdown just finished, `0` while phase `1` runs, `3` for
/// phase `2`/finished and `3` for any unknown phase.
///
/// # Side effects
/// Writes `+0x04` and `+0x14`; may run the three `0x800B8xxx` handlers.
///
/// # Safety
/// `this` must be a live timer record.
///
/// # Confidence
/// high - every phase arm, the decrement guard and all return values are
/// literal.
pub unsafe fn d_ice_mng_manage_proc(this: usize) -> u32 {
    let mut result = 3u32;
    if read_i32(this + 0x14) == 1 {
        result = 0;
        if read_i32(this + 0x2c) == 0 {
            write_u32(this + 4, read_i32(this + 4).wrapping_sub(1) as u32);
        }
        if read_i32(this + 4) < 1 {
            platform::in_frame(0x800B_8C30u32, || d_ice_mng_begin_melt_normal(this));
            write_u32(this + 0x14, 2);
            result = 1;
        } else if d_ice_mng_check_melt_shake(this) != 0 {
            platform::in_frame(0x800B_8AB0u32, || d_ice_mng_set_melt_shake(this));
        }
    } else if read_i32(this + 0x14) == 2 {
        write_u32(this + 0x14, 3);
        result = 3;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800B8700
// ---------------------------------------------------------------------------

/// Builds one render item per entry of a `0x3C`-byte item array.
///
/// The item kind comes from `handles + 0x10` and is packed into the top byte of
/// the first item word; kinds `4`, `5` and a `+0x1C` value of `5` also set
/// bit `0x100`. Each item creates a render item (`0x80064680` with opcode
/// `0x19B`) and copies its two vector blocks through `0x8011C040`. The
/// resulting handle is stored at `handles + 0x34 + i*4`, and the count at
/// `handles + 0`.
///
/// # Original
/// - Ghidra: `FUN_800b8700` at `0x800B8700` (332 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8700_FUN_800b8700.c`
/// - observed: `uVar9 = FUN_802dcd70();` keeps `param_1`/`param_2`;
///   `if (param_3 - 1U < 0xc)`, the `iVar3 = piVar1[4]`/`piVar1[7]` kind test,
///   `FUN_80064680(0x19b,piVar1[0x19],uVar5,&local_4c,0,0)`, the six-word
///   `local_58..local_44` and eight-word `local_40..local_24` blocks,
///   `FUN_8011c040(puVar4,&local_58,&local_40)`,
///   `*(undefined4 *)(iVar8 + 0x34) = *puVar4;` and `*piVar1 = param_3`.
/// - Removed: the two modelled `_restgpr_26` epilogue calls (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `handles`: handle record; `+0x10`/`+0x1C` are kinds, `+0x64` a model.
/// - `items`: array of `0x3C`-byte item records.
/// - `count`: item count, accepted in `1..=12`.
///
/// # Returns
/// `1` when the count was in range, `0` otherwise (the epilogue returns it).
///
/// # Side effects
/// Creates `count` render items and writes `count` handles.
///
/// # Safety
/// Both arrays must be sized for `count` entries and the render-item API must
/// accept the six argument words shown above.
///
/// # Confidence
/// medium - all stores and calls are literal; the six-word block order
/// `[4],[5],[6],[1],[2],[3]` is recovered from the overlapping stack locals.
pub unsafe fn d_ice_mng_create_ice(handles: usize, items: usize, count: i32) -> u32 {
    if (count as u32).wrapping_sub(1) >= 0xc {
        return 0;
    }
    let mut index = 0i32;
    while index < count {
        let item = items + index as usize * 0x3c;
        let mut words = [0u32; 15];
        for (word, slot) in words.iter_mut().enumerate() {
            *slot = read_u32(item + word * 4);
        }
        let kind = read_i32(handles + 0x10);
        let mut packed = words[0] | ((kind as u32) << 0x18);
        if kind == 5 || kind == 4 || read_i32(handles + 0x1c) == 5 {
            packed |= 0x100;
        }
        // observed: the fourth argument is `&local_4c`, a copy of item words
        // 1..=3 at `r1 + 0x14` (`addi r6,r1,20`), not the item itself:
        // 0x80064680 keeps that address in `0x80429D98`.
        let position = crate::platform::GuestLocal::at_frame(0x14, [words[1], words[2], words[3]]);
        let handle = call6(
            W100_ITEM_CREATE,
            0x19b,
            read_u32(handles + 0x64),
            packed,
            position.as_ptr() as u32,
            0,
            0,
        ) as usize;
        let mut left = crate::platform::GuestLocal::new( [0u32; 6]);
        left[0] = words[4];
        left[1] = words[5];
        left[2] = words[6];
        left[3] = words[1];
        left[4] = words[2];
        left[5] = words[3];
        let mut right = crate::platform::GuestLocal::new( [0u32; 8]);
        right.copy_from_slice(&words[7..15]);
        platform::call3(
            W100_ITEM_SET,
            handle as u32,
            left.as_mut_ptr() as u32,
            right.as_mut_ptr() as u32,
        );
        write_u32(handles + 0x34 + index as usize * 4, read_u32(handle));
        index += 1;
    }
    write_u32(handles, count as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x800B8CF0
// ---------------------------------------------------------------------------

/// Walks two probes across a slope layer and reports whether either hits.
///
/// The source record's `+0xAC`/`+0xB0`/`+0xB4` point is used with the
/// `r2-0x6A20` step. The far probe runs at `x + step`, the near probe at the
/// current `x`; each pair is a [`W104_PROBE_GRID`] point test followed by a
/// [`W104_PROBE_RAY`] segment test whose hit height is compared with the
/// `r2-0x6A14` tolerance.
///
/// # Original
/// - Ghidra: `FUN_800b8cf0` at `0x800B8CF0` (496 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8cf0_FUN_800b8cf0.c`
/// - observed: `iVar4 = *(int *)(param_1 + 100);`, the `+0x38F` layer byte, the
///   four `r2-0x6A14..-0x6A20` loads, `if (dVar5 <= dVar8)`, the two
///   `FUN_80075270` / `FUN_800757b0` pairs and `dVar8 = dVar8 + dVar9;`.
///
/// # Arguments
/// - `this`: object whose `+0x64` word is the source record.
///
/// # Returns
/// `1` on a hit, `0` otherwise.
///
/// # Side effects
/// None; both probes are read-only.
///
/// # Safety
/// `this+0x64` must point at a record readable through `+0xB4`, and the layer
/// byte at `+0x38F` must be valid.
///
/// # Confidence
/// medium - the probe order, the four constants and the two comparisons are
/// literal; the `GQR0` prologue blocks are dead stack writes, as in the wave-103
/// band, and are not reproduced.
pub unsafe fn d_ice_mng_check_low_air(this: usize) -> u32 {
    let source = read_u32(this + 0x64) as usize;
    let layer = read_u8(source + 0x38f) as u32;
    let step = read_f32(W104_F_6A20);
    let floor = read_f32(W104_F_6A1C);
    let reach = read_f32(W104_F_6A14);
    let scratch = read_f32(W104_F_6A18);
    let y = read_f32(source + 0xb0);
    let z = read_f32(source + 0xb4);
    let limit = step + read_f32(source + 0xac);
    let mut x = read_f32(source + 0xac) - step;
    loop {
        if limit <= x {
            if call_f32x2_u32x2(W104_PROBE_GRID, limit, y - floor, layer, 0) != 0 {
                return 1;
            }
            let mut point = crate::platform::GuestLocal::new( [limit, y, z]);
            let mut hit = crate::platform::GuestLocal::new(scratch);
            let found = platform::call5(
                W104_PROBE_RAY,
                point.as_mut_ptr() as u32,
                hit.as_mut_ptr() as u32,
                layer,
                1,
                0xffff_ffff,
            );
            if found == 0 || reach < (y - *hit).abs() {
                return 0;
            }
            return 1;
        }
        if call_f32x2_u32x2(W104_PROBE_GRID, x, y - floor, layer, 0) != 0 {
            return 1;
        }
        let mut point = crate::platform::GuestLocal::new( [x, y, z]);
        let mut hit = crate::platform::GuestLocal::new(scratch);
        let found = platform::call5(
            W104_PROBE_RAY,
            point.as_mut_ptr() as u32,
            hit.as_mut_ptr() as u32,
            layer,
            1,
            0xffff_ffff,
        );
        if found != 0 && (y - *hit).abs() <= reach {
            return 1;
        }
        x += step;
    }
}
