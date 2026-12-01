//! `daWmMap_c`: 27 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `0x5C7F4`-byte manager with three inline record arrays.
///
/// # Original
/// - Ghidra: `FUN_80771540` at `0x80771540` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771540_FUN_80771540.c`
///
/// # Arguments
/// * `this` - storage for the whole object.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, installs vtable `0x808172A8` at
/// `+0x60`, initialises the wrapper at `+0x184`, and builds three inline
/// arrays with `0x802DC9A0`:
/// `+0x1A0` (element ctor `0x807715F0`, dtor `0x800EE2B0`, stride `0xBF8`,
/// 4 entries), `+0x3394` (ctor `0x807717E0`, dtor `0x800F3500`, stride
/// `0x16518`, 4 entries) and `+0x5C7F4` (ctor `0x80771800`, dtor `0x807718B0`,
/// stride `0x3F08`, 4 entries).
///
/// # Safety
/// `this` must point to `0x5C7F4` writable bytes and the NW4R/allocator
/// helpers must be initialised.
///
/// # Confidence
/// high - the vtable, four pool arguments and every call are literal.
pub unsafe fn fn_80771540(this: usize) -> usize {
    // observed: the base constructor takes `this` as its hidden argument.
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_72A8));
    abi_call1!(0x8006_9020, this + 0x184);
    // unknown: 0x802DC9A0 builds a fixed-stride inline array from
    // (pool, constructor, destructor, stride, count).
    abi_call5!(
        0x802D_C9A0,
        this + 0x1A0,
        crate::platform::rel(0x8077_15F0u32),
        0x800E_E2B0,
        0xBF8,
        4
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x3394,
        crate::platform::rel(0x8077_17E0u32),
        0x800F_3500,
        0x16518,
        4
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x5C7F4,
        crate::platform::rel(0x8077_1800u32),
        crate::platform::rel(0x8077_18B0u32),
        0x3F08,
        4
    );
    this
}

/// Wraps a scanned dial entry back into the live range.
///
/// # Original
/// - Ghidra: `FUN_80772ad0` at `0x80772ad0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772ad0_FUN_80772ad0.c`
///
/// # Arguments
/// * `owner` - the `0x5C7F4`-byte manager.
/// * `slot` - dial index; the other dial is `1 - slot`.
///
/// # Returns
/// The scanned entry, adjusted by half a span and reduced modulo the span.
///
/// # Side effects
/// Queries `0x80100720` for the span and `0x800CE450` for the direction, reads
/// the other dial's entry through `0x800BBC10`, and closes the scan with
/// `0x802DCDB8`'s sibling pair on the caller side.
///
/// # Safety
/// `owner` must be the live manager and the window at `0x8042A040` must be
/// initialised.
///
/// # Confidence
/// medium - the arithmetic, casts and masks are literal; the roles of
/// `0x800CE450` and of the window word are `// inferred:` from the two
/// half-span branches.
pub unsafe fn fn_80772ad0(owner: usize, slot: usize) -> i32 {
    let menu = platform::read_u32(0x8042_9F7C) as usize;
    let window = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    let other = 1 - slot as i32;
    let span = abi_call2!(0x8010_0720, owner, slot);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);

    if abi_call3!(0x800C_E450, window, 2, other) == 0 {
        abi_call4!(0x800B_BC10, menu, 2, other, record.as_mut_ptr() as u32);
        let shifted = record[1] as i32 + span as i32 / 2;
        shifted - (shifted / span as i32) * span as i32
    } else {
        abi_call4!(0x800B_BC10, menu, 2, other, record.as_mut_ptr() as u32);
        let half = abi_call1!(0x800B_2EE0, span / 2) as i32;
        let sum = record[1] as i32 + half;
        // observed: this branch divides the sum unsigned while the first
        // branch divides signed, exactly as the export shows.
        sum - (((sum as u32) / span) * span) as i32
    }
}

/// Clears one three-dial list owned by the `0x5C7F4`-byte manager.
///
/// # Original
/// - Ghidra: `FUN_80772d90` at `0x80772d90` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772d90_FUN_80772d90.c`
///
/// # Arguments
/// * `list` - one `0xA8`-byte list: four `0x28`-byte entries, then the counts
///   at `+0xA0` and `+0xA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `0xA0` bytes and both counters.
///
/// # Safety
/// `list` must point to a writable `0xA8`-byte region.
///
/// # Confidence
/// high - the loop bounds and the two counters are literal.
pub unsafe fn fn_80772d90(list: usize) {
    let mut record = 0usize;
    while record < 4 {
        let mut offset = 0usize;
        while offset < 0x28 {
            platform::write_u8(list + record * 0x28 + offset, 0);
            offset += 1;
        }
        record += 1;
    }
    platform::write_u32(list + 0xA0, 0);
    platform::write_u32(list + 0xA4, 0);
}

/// Appends one ten-byte entry to a dial list.
///
/// # Original
/// - Ghidra: `FUN_80772e60` at `0x80772e60` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772e60_FUN_80772e60.c`
///
/// # Arguments
/// * `list` - one `0xA8`-byte list; entry count at `+0xA0`.
/// * `record` - the ten-byte entry to copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies ten bytes with `0x802E19F8` to `list + count * 10` and increments the
/// count. The export does not bounds-check the four-entry capacity.
///
/// # Safety
/// `list` must have room for one more entry; `0x802E19F8` must be the
/// `memcpy`-style helper it is used as.
///
/// # Confidence
/// high - the stride, the length and the counter update are literal.
pub unsafe fn fn_80772e60(list: usize, record: u32) {
    let count = platform::read_i32(list + 0xA0);
    abi_call3!(
        0x802E_19F8,
        list + count as usize * 10,
        record,
        10
    );
    platform::write_i32(list + 0xA0, count + 1);
}

/// Rebuilds the three dial lists from the manager's current clip tables.
///
/// # Original
/// - Ghidra: `FUN_80772eb0` at `0x80772eb0` (548 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772eb0_FUN_80772eb0.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `addi r3,r3,0x3180` and `mr r29,r3` both use the incoming `r3`.
///
/// # Arguments
/// * `owner` - the dial-list owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the three lists at `+0x3180`, `+0x3228` and `+0x32D0`, then walks the
/// clip table at `owner + index * 0x16518 + 0x3394` three times (`0x800F5770` /
/// `0x800F5730`, `0x800F5970` / `0x800F59A0`) and appends each surviving id to
/// the matching list, gated by the model table
/// `owner + index * 0xBF8 + 0x1A0` and `0x800F0CC0`/`0x800F0C10`.
///
/// # Safety
/// The owner, its clip table and the menu object at `0x80429F7C` must be live.
///
/// # Confidence
/// medium - the three passes, the strides and the list targets are literal; the
/// roles of `0x800F9370`, `0x801002D0` and the menu mode word are `// inferred:`
/// from the table shapes shared with wave 56.
pub unsafe fn fn_80772eb0(owner: usize) {
    let menu = platform::read_u32(0x8042_9F7C) as usize;

    fn_80772d90(owner + 0x3180);
    fn_80772d90(owner + 0x3228);
    fn_80772d90(owner + 0x32D0);

    // observed: mode 3 selects table 0, every other mode selects table 1.
    let mut which = 1u32;
    if platform::read_i32(menu + 0x60) == 3 {
        which = 0;
    }

    let mut window = crate::platform::GuestLocal::new( [0u32; 14]);
    abi_call3!(
        0x800F_9370,
        platform::read_u32(menu + 0x50) & 0xFF,
        platform::read_u32(menu + 0x54) & 0xFF,
        window.as_mut_ptr() as u32
    );
    let set = abi_call3!(
        0x8010_02D0,
        owner,
        window.as_ptr() as u32,
        platform::read_i32(owner + 0x338C)
    );

    let block = owner + platform::read_i32(owner + 0x338C) as usize * 0x16518 + 0x3394;
    let count = abi_call3!(0x800F_5770, block, which, set);
    let mut i = 0i32;
    while i < count as i32 {
        let id = abi_call4!(0x800F_5730, block, which, set, i);
        fn_80772e60(owner + 0x3180, id);
        i += 1;
    }

    let block = owner + platform::read_i32(owner + 0x338C) as usize * 0x16518 + 0x3394;
    let count = abi_call3!(0x800F_5770, block, which, set);
    let mut i = 0i32;
    while i < count as i32 {
        let id = abi_call4!(0x800F_5730, block, which, set, i);
        let models = owner + platform::read_i32(owner + 0x338C) as usize * 0xBF8 + 0x1A0;
        if abi_call2!(0x800F_0CC0, models, id) != 0 {
            fn_80772e60(owner + 0x32D0, id);
        }
        i += 1;
    }

    let block = owner + platform::read_i32(owner + 0x338C) as usize * 0x16518 + 0x3394;
    let count = abi_call3!(0x800F_5970, block, which, set);
    let mut i = 0i32;
    while i < count as i32 {
        let id = abi_call4!(0x800F_59A0, block, which, set, i);
        let models = owner + platform::read_i32(owner + 0x338C) as usize * 0xBF8 + 0x1A0;
        if abi_call2!(0x800F_0C10, models, id) != 0 {
            fn_80772e60(owner + 0x3228, id);
        }
        i += 1;
    }
}

/// Reports whether any of the three dial lists has an entry.
///
/// # Original
/// - Ghidra: `FUN_807730e0` at `0x807730e0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807730e0_FUN_807730e0.c`
///
/// # Arguments
/// * `owner` - the `0x5C7F4`-byte manager.
///
/// # Returns
/// `0` when all three list counts are zero, otherwise `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `owner` must be the live manager.
///
/// # Confidence
/// high - the three counts and the zero test are literal. The export prints the
/// middle count `+0x32C8` in decimal as `13000`.
pub unsafe fn fn_807730e0(owner: usize) -> u32 {
    if platform::read_i32(owner + 0x3220) == 0
        && platform::read_i32(owner + 0x3370) == 0
        && platform::read_i32(owner + 0x32C8) == 0
    {
        return 0;
    }
    1
}

/// Binds every dial entry of the third list to its clip controller.
///
/// # Original
/// - Ghidra: `FUN_80773120` at `0x80773120` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773120_FUN_80773120.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` and `addi r29,r3,0x32D0` use the incoming `r3`.
///
/// # Arguments
/// * `owner` - the dial-list owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F0630` once per entry of the list at `+0x32D0`, passing the
/// constants `0x807CF390`/`0x807CF3B0`, the model table
/// `owner + index * 0xBF8 + 0x1A0` and the ten-byte entry pointer.
///
/// # Safety
/// The owner and its model table must be live.
///
/// # Confidence
/// medium - the loop bound, the stride and both constants are literal; the role
/// of `0x800F0630` is `// unknown:`.
pub unsafe fn fn_80773120(owner: usize) {
    let mut record = owner + 0x32D0;
    let count = platform::read_i32(owner + 0x3370);
    let mut i = 0i32;
    while i < count {
        let models = owner + platform::read_i32(owner + 0x338C) as usize * 0xBF8 + 0x1A0;
        call_f32x2_u32x2(
            0x800F_0630,
            platform::read_f32(crate::platform::rel(0x807C_F390)),
            platform::read_f32(crate::platform::rel(0x807C_F3B0)),
            models as u32,
            record as u32,
        );
        record += 10;
        i += 1;
    }
}

/// Reports whether the manager's model table has an active entry.
///
/// # Original
/// - Ghidra: `FUN_807731a0` at `0x807731a0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807731a0_FUN_807731a0.c`
///
/// # Arguments
/// * `owner` - the `0x5C7F4`-byte manager.
///
/// # Returns
/// `1` when `0x800F0730` returns zero, else `0` (the export folds this through
/// `countLeadingZeros >> 5`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `owner` must be the live manager and its model table readable.
///
/// # Confidence
/// high - the table address, the single call and the `>> 5` fold are literal.
pub unsafe fn fn_807731a0(owner: usize) -> u32 {
    let models = owner + platform::read_i32(owner + 0x338C) as usize * 0xBF8 + 0x1A0;
    abi_call1!(0x800F_0730, models).leading_zeros() >> 5
}

/// Publishes the manager's pending dial count.
///
/// # Original
/// - Ghidra: `FUN_807731e0` at `0x807731e0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807731e0_FUN_807731e0.c`
///
/// # Arguments
/// * `owner` - the `0x5C7F4`-byte manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `owner+0x6C448 = owner+0x6C444`, then `owner+0x6C444 = 0`.
///
/// # Safety
/// `owner` must be the live manager.
///
/// # Confidence
/// high - a literal copy and clear.
pub unsafe fn fn_807731e0(owner: usize) {
    platform::write_u32(owner + 0x6C448, platform::read_u32(owner + 0x6C444));
    platform::write_u32(owner + 0x6C444, 0);
}

// ---------------------------------------------------------------------------
// Wave 129: planner-bucket bodies (0x80770000, `d_basesNP`)
//
// The `0x8077` block is the sound/message layer of the module: the four
// `0x800Fxxxx` state queries, their three-word position results, the
// `W`/`S`/`<digit>` message composer and the player-state selector.
// ---------------------------------------------------------------------------

/// Reports which of the four sound-engine queries accept the id.
///
/// # Original
/// - Ghidra: `FUN_80773AD0` at `0x80773AD0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773ad0_FUN_80773ad0.c`
///
/// # Arguments
/// * `this` - sound owner: slot table at `+0x338C`, per-slot block at `+0x1A0`.
/// * `id` - the id to query.
///
/// # Returns
/// `1` when the slot is already bound to something, otherwise a mask of
/// `2`/`4`/`8` for the three failing queries.
///
/// # Side effects
/// None beyond the four queries.
///
/// # Safety
/// `this` must be a live sound owner and the queries must accept the id.
///
/// # Confidence
/// high - the four calls, the `0xBF8` slot stride and the mask are literal.
pub unsafe fn fn_80773ad0(this: usize, id: u32) -> u32 {
    let slot = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
    if abi_call1!(0x800F_0D50, slot) != 0 {
        return 1;
    }
    let mut flags = 0u32;
    if abi_call2!(0x800F_0CC0, slot, id) != 0 {
        flags = 2;
    }
    if abi_call2!(0x800F_0C10, slot, id) != 0 {
        flags |= 4;
    }
    if abi_call2!(0x800F_0B60, slot, id) != 0 {
        flags |= 8;
    }
    flags
}

/// Writes the three-word position of the current sound slot.
///
/// # Original
/// - Ghidra: `FUN_80773CA0` at `0x80773CA0` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773ca0_FUN_80773ca0.c`
///
/// # Arguments
/// * `out` - three writable words.
/// * `this` - sound owner: index at `+0x3224`, per-index record at `+0x3180`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`, from `0x80100270` when the slot is a listener, from
/// `0x80775540` when only a sub-query matches, and from the main.dol defaults
/// `0x80377DC8`/`0x80377DCC`/`0x80377DD0` otherwise.
///
/// # Safety
/// `out` must be a writable three-word block and `this` a live sound owner.
///
/// # Confidence
/// high - both query chains and the three stores are literal.
pub unsafe fn fn_80773ca0(out: usize, this: usize) {
    let flags = abi_call1!(crate::platform::rel(0x8077_3A40), this);
    if flags & 1 != 0 {
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            0x800F_92C0,
            this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180,
            record.as_mut_ptr() as u32
        );
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(
            0x8010_0270,
            position.as_mut_ptr() as u32,
            this,
            record.as_ptr() as u32
        );
        platform::write_u32(out, position[0]);
        platform::write_u32(out + 4, position[1]);
        platform::write_u32(out + 8, position[2]);
    } else if flags & 2 == 0 && flags & 4 == 0 && flags & 8 == 0 {
        platform::write_u32(out + 4, platform::read_u32(0x8037_7DCC));
        platform::write_u32(out, platform::read_u32(0x8037_7DC8));
        platform::write_u32(out + 8, platform::read_u32(0x8037_7DD0));
    } else {
        abi_call2!(crate::platform::rel(0x8077_5540), out, this);
    }
}

/// Writes the three-word position of the current sound slot (alternate query).
///
/// # Original
/// - Ghidra: `FUN_80773BB0` at `0x80773BB0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773bb0_FUN_80773bb0.c`
///
/// # Arguments
/// * `out` - three writable words.
/// * `this` - sound owner: index at `+0x3224`, per-index record at `+0x3180`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`: the listener position through `0x800F9270`/`0x80100270`,
/// the master volume block at `[0x8042A1A0]+0xAC..0xB4`, or the main.dol
/// defaults.
///
/// # Safety
/// `out` must be writable and `this` a live sound owner.
///
/// # Confidence
/// high - the only difference from [`fn_80773ca0`] is the query callee
/// (`0x800F9270`) and the `[0x8042A1A0]` fallback, both literal.
pub unsafe fn fn_80773bb0(out: usize, this: usize) {
    let flags = abi_call1!(crate::platform::rel(0x8077_3A40), this);
    if flags & 1 != 0 {
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            0x800F_9270,
            this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180,
            record.as_mut_ptr() as u32
        );
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(
            0x8010_0270,
            position.as_mut_ptr() as u32,
            this,
            record.as_ptr() as u32
        );
        platform::write_u32(out, position[0]);
        platform::write_u32(out + 4, position[1]);
        platform::write_u32(out + 8, position[2]);
    } else if flags & 2 == 0 && flags & 4 == 0 && flags & 8 == 0 {
        platform::write_u32(out + 4, platform::read_u32(0x8037_7DCC));
        platform::write_u32(out, platform::read_u32(0x8037_7DC8));
        platform::write_u32(out + 8, platform::read_u32(0x8037_7DD0));
    } else {
        let master = platform::read_u32(0x8042_A1A0) as usize;
        platform::write_u32(out, platform::read_u32(master + 0xAC));
        platform::write_u32(out + 4, platform::read_u32(master + 0xB0));
        platform::write_u32(out + 8, platform::read_u32(master + 0xB4));
    }
}

// ---------------------------------------------------------------------------
// Course object spawner helpers (0x80773A40..0x807760B0)
// ---------------------------------------------------------------------------

/// Advances the per-zone spawn state at `this+0x3180`.
///
/// The body is a tail call: the second argument is the zone record selected by
/// the current zone index at `+0x3224`, ten bytes per zone.
///
/// # Original
/// - Ghidra: `FUN_80773a40` at `0x80773A40` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773a40_FUN_80773a40.c`
///
/// # Arguments
/// - `this`: course object; zone index `+0x3224`, zone table `+0x3180`.
///
/// # Returns
/// The value returned by `0x80773AD0`.
///
/// # Side effects
/// None beyond whatever `0x80773AD0` does with the zone record.
///
/// # Safety
/// `this` must be a live course object and `this[0x3224]` a valid zone index.
///
/// # Confidence
/// medium - the arithmetic is literal; `0x80773AD0` is an untranslated
/// same-module neighbour named by address only.
pub unsafe fn fn_80773a40(this: usize) -> u32 {
    let zone = platform::read_i32(this + 0x3224) * 10;
    abi_call2!(crate::platform::rel(0x8077_3AD0), this, this + zone as usize + 0x3180)
}

/// Reports the spawn step result for the current zone record.
///
/// Calls [`fn_80773a40`]; when its low bit is set, the zone record is unpacked
/// into a stack object through `0x800F92C0` and passed to `0x801002C0`.
///
/// # Original
/// - Ghidra: `FUN_80773a60` at `0x80773A60` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773a60_FUN_80773a60.c`
///
/// # Arguments
/// - `this`: course object.
///
/// # Returns
/// `0xFFFFFFFF` when the step did not advance, otherwise the value from
/// `0x801002C0`.
///
/// # Side effects
/// Fills an eight-byte stack object and calls `0x801002C0`.
///
/// # Safety
/// `this` must be a live course object.
///
/// # Confidence
/// medium - the guard, both calls and the return value are literal; the two
/// callees and the stack object's layout are named by address only.
pub unsafe fn fn_80773a60(this: usize) -> u32 {
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    let step = fn_80773a40(this);
    if step & 1 == 0 {
        return 0xFFFF_FFFF;
    }
    let zone = platform::read_i32(this + 0x3224) * 10;
    abi_call2!(
        0x800F_92C0,
        this + zone as usize + 0x3180,
        record.as_mut_ptr() as u32
    );
    abi_call2!(0x8010_02C0, this, record.as_mut_ptr() as u32)
}

/// Tests whether an unpacked spawn record holds kind `2`.
///
/// # Original
/// - Ghidra: `FUN_80774090` at `0x80774090` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774090_FUN_80774090.c`
///
/// # Arguments
/// - `this`: unused; the incoming `r3` is never read.
/// - `record`: source record, unpacked by `0x800F9270` into an eight-byte
///   stack value.
///
/// # Returns
/// `1` when the kind read by `0x800F9970` equals `2`, otherwise `0`.
///
/// # Side effects
/// None beyond the two pure helpers.
///
/// # Safety
/// `record` must be a valid source pointer for `0x800F9270`.
///
/// # Confidence
/// high - the `cntlzw(x - 2) >> 5` idiom is exactly how the compiler emits
/// `x == 2`, and both calls are literal.
pub unsafe fn fn_80774090(_this: usize, record: usize) -> u32 {
    let mut unpacked = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x800F_9270, record, unpacked.as_mut_ptr() as u32);
    let kind = abi_call1!(0x800F_9970, unpacked.as_mut_ptr() as u32) as i32;
    ((kind - 2) as u32).leading_zeros() >> 5
}

/// Spawns the `"W<S><n>S"` stage object named after the current area mode.
///
/// The four-byte name is `{'W', this[0x3388] + '1', 'S', 0}`. The routine looks
/// the name up twice (`0x80100530` for the record, `0x801005C0` for the zone
/// flag), fills a stack position through `0x801006C0`, then spawns profile
/// `0x279` with `(flag != 0) << 8 | strlen(record + record[2]) << 16 | *0x8042CF84`.
/// The spawned object's `+0x184` receives the record's `+0x0C` word and the
/// record's bit 8 is cleared.
///
/// # Original
/// - Ghidra: `FUN_80774750` at `0x80774750` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774750_FUN_80774750.c`
///
/// # Arguments
/// - `this`: course object; area mode `+0x3388`, zone index `+0x338C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one actor through `0x800F29F0`, writes its `+0x184`, and clears
/// `0x100` in the record's `+0x14` flags.
///
/// # Safety
/// `this` must be a live course object; `0x80100530` must return a valid
/// record because `+8` is read unconditionally at `0x807747E4`.
///
/// # Confidence
/// medium - every name byte, mask, shift and call argument is literal; the
/// callees are main.dol addresses named by address only, and the `+8` read has
/// no null guard in the shipped words.
pub unsafe fn fn_80774750(this: usize) {
    let mut name = crate::platform::GuestLocal::new( [0u8; 4]);
    let mut position = crate::platform::GuestLocal::new( [0u32; 5]);
    name[0] = b'W';
    name[1] = platform::read_u32(this + 0x3388) as u8 + b'1';
    name[2] = b'S';
    let record = abi_call3!(0x8010_0530, this, name.as_ptr() as u32, 0) as usize;
    let zone = abi_call4!(
        0x8010_05C0,
        this,
        name.as_ptr() as u32,
        platform::read_u32(this + 0x338C),
        0
    );
    let flag = if zone != 0 { 0x100u32 } else { 0 };
    let name_id = if record != 0 {
        platform::read_u32(record + 0x0C)
    } else {
        0
    };
    abi_call3!(0x8010_06C0, this, name_id, position.as_mut_ptr() as u32);
    // observed: this read has no null guard; the record is assumed valid.
    let offset = platform::read_u32(record + 8);
    let string = if offset != 0 {
        record + offset as usize
    } else {
        0
    };
    let length = abi_call1!(0x802E_2108, string + 3) & 0xFFFF;
    let spawn = abi_call4!(
        0x800F_29F0,
        0x279,
        flag | (length << 16) | platform::read_u32(0x8042_CF84),
        position.as_mut_ptr() as u32,
        0
    ) as usize;
    let owner = if record != 0 {
        platform::read_u32(record + 0x0C)
    } else {
        0
    };
    platform::write_u32(spawn + 0x184, owner);
    if record != 0 {
        platform::write_u32(
            record + 0x14,
            platform::read_u32(record + 0x14) & 0xFFFF_FEFF,
        );
    }
}

/// Re-seeds the three course-object slots of the current forest area.
///
/// The body maps the area index `+0x3388` to one of the five scene messages
/// `0x28F..0x293`, then walks slots 0..3: it copies the global course-manager
/// cell, truncates its entry count when `0x800F7400` reports a pending course,
/// chooses a respawn identifier (by RNG for an empty slot, or by
/// `0x80772AD0`/`0x8078D0E0` for a full `0x292` slot), writes the area's mode
/// word `+0x338C` into the cell and publishes the message. It ends with
/// message `0x271` when the manager reports a pending course and the mode word
/// is zero.
///
/// # Original
/// - Ghidra: `FUN_807727d0` at `0x807727D0` (764 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807727d0_FUN_807727d0.c`
///
/// # Arguments
/// * `this` - `0x5C7F4`-byte forest manager; area index `+0x3388`, area mode
///   `+0x338C`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the global course-manager cells through `0x800BBC10`/`0x800BBBD0`/
/// `0x800BBBF0`/`0x800FC190`, resets the sprite-image record with
/// `0x800E0380` and posts up to four `0x800F2A00` messages.
///
/// # Safety
/// `0x80429F7C` must hold the course manager, `0x8042A040` the sprite owner and
/// `0x8042A1A0` the object whose `+0x22C` word is the pending course; `this`
/// must be the live `0x5C7F4` forest manager.
///
/// # Confidence
/// high - the five message ids, the `<< 4 | slot` identifier, both RNG bounds,
/// the `count == 4`/`cell[12] == 0` gate and every call argument are literal;
/// the `divw` at `0x80772944` (outside the wave-147 decoder table) was decoded
/// by hand as `divw r0,r3,r22`.
pub unsafe fn fn_807727d0(this: usize) {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let area = platform::read_i32(this + 0x3388);

    let mut message = 0u32;
    let mut selected = false;
    match area {
        0 => {
            message = 0x28F;
            selected = true;
        }
        3 => {
            message = 0x290;
            selected = true;
        }
        4 => {
            message = 0x291;
            selected = true;
        }
        2 => {
            message = 0x292;
            selected = true;
        }
        6 => {
            message = 0x293;
            selected = true;
        }
        _ => {}
    }

    abi_call2!(
        0x800E_0380,
        platform::read_u32(0x8042_A040),
        0xFFFF_FFFFu32
    );

    let mut publish = 0i32;
    let mut slot = 0usize;
    while slot < 3 {
        let has = abi_call2!(0x8010_0720, this, slot as u32) as i32;
        if !selected || has != 0 {
            let mut cell = crate::platform::GuestLocal::new( [0u8; 16]);
            abi_call4!(
                0x800B_BC10,
                manager,
                area as u32,
                slot as u32,
                cell.as_mut_ptr()
            );
            let cell_ptr = cell.as_ptr() as usize;
            let id = platform::read_i32(cell_ptr + 4);
            let total = abi_call2!(0x800F_C140, area as u32, slot as u32) as i32;
            let mut live = total;
            if total > 0 && call0_ret(0x800F_7400) != 0 {
                live = total - 1;
                abi_call3!(0x800F_C190, area as u32, slot as u32, live as u32);
            }

            if selected {
                if live == 0 {
                    if id < 0 {
                        publish = abi_call1!(0x800B_2EE0, has as u32) as i32;
                        if message == 0x292 && slot == 1 {
                            let mut first = crate::platform::GuestLocal::new( [0u8; 16]);
                            abi_call4!(
                                0x800B_BC10,
                                manager,
                                area as u32,
                                0u32,
                                first.as_mut_ptr()
                            );
                            let first_id = platform::read_i32(first.as_ptr() as usize + 4);
                            // observed: `(x + sign(v)) >> 1` / `divw` / `mullw` /
                            // `subf` is the signed `(x + v/2) % v` idiom.
                            publish = (first_id + has / 2) % has;
                        }
                        abi_call4!(0x800B_BBF0, manager, area as u32, slot as u32, 0u32);
                    } else {
                        publish = id;
                        if total != 0 {
                            publish = abi_call1!(0x800B_2EE0, has as u32) as i32;
                            if message == 0x292 {
                                let pending = platform::read_u32(
                                    platform::read_u32(0x8042_A1A0) as usize + 0x22C,
                                );
                                loop {
                                    publish =
                                        abi_call2!(crate::platform::rel(0x8077_2AD0), this, slot as u32) as i32;
                                    if abi_call2!(crate::platform::rel(0x8078_D0E0), publish as u32, pending) == 0 {
                                        break;
                                    }
                                }
                            }
                            abi_call4!(0x800B_BBF0, manager, area as u32, slot as u32, 0u32);
                        }
                    }
                    abi_call5!(
                        0x800B_BBD0,
                        manager,
                        area as u32,
                        slot as u32,
                        platform::read_u32(this + 0x338C),
                        publish as u32
                    );
                }

                if message == 0x292 {
                    abi_call4!(0x800B_BBF0, manager, area as u32, slot as u32, 0u32);
                }

                let mut fire = false;
                if live > 0 && total == 4 && platform::read_u8(cell_ptr + 12) == 0 {
                    fire = true;
                }
                if fire || live == 0 {
                    if fire {
                        publish = id;
                    }
                    abi_call5!(
                        0x800F_2A00,
                        message,
                        this,
                        ((publish as u32) << 4) | slot as u32,
                        this + 0xAC,
                        0u32
                    );
                }
            }
        }
        slot += 1;
    }

    if call0_ret(0x800F_C7F0) != 0 && platform::read_i32(this + 0x338C) == 0 {
        let kind = abi_call1!(
            0x800F_9840,
            platform::read_u32(platform::read_u32(0x8042_9F7C) as usize + 0x54)
        );
        abi_call5!(
            0x800F_2A00,
            0x271u32,
            this,
            if kind == 5 { 0u32 } else { 1u32 },
            0u32,
            0u32
        );
    }
}

/// Tail-branches to `0x80773210` with the same argument.
///
/// # Original
/// - Ghidra: `FUN_80773200` at `0x80773200` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773200_thunk_FUN_80773210.c`
///
/// # Arguments
/// * `this` - forwarded unchanged in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x80773210`.
///
/// # Confidence
/// high - the body is a single `b 0x80773210`; the callee reads one pointer
/// argument at `param_1`.
pub unsafe fn fn_80773200(this: usize) -> u32 {
    abi_call1!(crate::platform::rel(0x8077_3210), this)
}

/// Picks an unused random name id out of the scene's current name table.
///
/// # Original
/// - Ghidra: `FUN_80772bd0` at `0x80772BD0` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80772bd0_FUN_80772bd0.c`
///
/// # Arguments
/// * `scene` - scene manager; `+0x338C` selects one of the four inline tables
///   with the `0x16518` stride, `+0x33A0` holding the id count and `+0x3394`
///   the name group.
/// * `flag` - non-zero enables the extra `0x70` probe on every `0x28F` actor
///   and disables the `excluded` comparison.
/// * `excluded` - id to reject while `flag == 0` (`0xFFFFFFFF` in one caller).
///
/// # Returns
/// The random id `r26` that survived every rejection test.
///
/// # Side effects
/// Re-binds the name group on each attempt, runs the `0x800F9970` verdict and
/// the `0x800F9530`/`0x800F9840` kind probe, compares against
/// `*(0x80429F7C) + 0x44`, and walks every `0x28F` actor with `0x80162D50`
/// until one of its `0x70`/`0x74` slots matches the candidate.
///
/// # Safety
/// `scene` must be live and `0x80162D50`/the `0x800F` helpers must be
/// initialised; the loop re-rolls forever while every candidate is rejected.
///
/// # Confidence
/// high - every branch, the `0x6518`-stride recomputation, the `0x28F` actor
/// type and the `r3` pass-through chain `0x800F56B0 -> 0x800F9530 ->
/// 0x800F9840` come from the raw words. The save/restore pair at
/// `0x802DCD68`/`0x802DCDB4` is the compiler helper and is not emitted.
pub unsafe fn fn_80772bd0(scene: usize, flag: u32, excluded: u32) -> u32 {
    // observed: r27; the `+0x44` word is re-read on every attempt.
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    loop {
        let index = platform::read_u32(scene + 0x338C) as usize;
        let base = scene + index * 0x16518;
        let pick = abi_call1!(0x800B_2EE0, platform::read_u32(base + 0x33A0));
        let group = base + 0x3394;

        let picked = abi_call2!(0x800F_56B0, group, pick);
        let mut keep = platform::call1(0x800F_9970, picked) != 1;

        let record = abi_call2!(0x800F_56B0, group, pick);
        let value = abi_call1!(0x800F_9530, record);
        let kind = abi_call1!(0x800F_9840, value);
        if kind == 2 || kind == 3 || kind == 6 {
            keep = false;
        }
        if pick == platform::read_u32(manager + 0x44) {
            keep = false;
        }
        if flag == 0 && pick == excluded {
            keep = false;
        }

        let mut found = 0u32;
        loop {
            found = abi_call2!(0x8016_2D50, 0x28F, found);
            if found == 0 {
                break;
            }
            if flag != 0 && pick == actor_method0(found as usize, 0x70) {
                keep = false;
                break;
            }
            if pick == actor_method0(found as usize, 0x74) {
                keep = false;
                break;
            }
        }

        if keep {
            return pick;
        }
    }
}

/// Spawns the fallback actor named by the record's profile string.
///
/// The record's name is matched against the eight-entry `{char *name; u16 id}`
/// table at `0x807CF418` (`cobKiller`, `cobRotary`, `enemy`, `cobBubble`,
/// `hashira`, `sandpillar`, `DokanRoute`, `Pakkun`). On a match the record's
/// `+0xC` word seeds a position through `0x801006C0`, the name suffix is
/// measured with `0x802E2108`, and `0x800F2A00` spawns the variant:
/// `flags = strlen(name + strlen(table_name)) & 0xFFFF`, with bit `0x10` set for
/// the `cobRotary` entry, plus the `+0x14` bit-8 clear.
///
/// This is the fallback used by `0x807740D0` when no zone record matched.
///
/// # Original
/// - Ghidra: `FUN_80774a60` at `0x80774A60` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774a60_FUN_80774a60.c`
///
/// # Arguments
/// * `owner` - spawn owner; passed to `0x801006C0` and to `0x800F2A00` as its
///   second word.
/// * `record_slot` - pointer to the record pointer; `*record_slot + 8` is the
///   string offset (REL-style, zero means "no string") and
///   `*record_slot + 0xC`/`+0x14` are the id word and the flag word.
///
/// # Returns
/// The `0x800F2A00` spawn handle, or `0` when no table entry matches.
///
/// # Side effects
/// Spawns one actor and clears bit `0x100` in the record's `+0x14` flags.
///
/// # Safety
/// `record_slot` must be readable and `*record_slot` must point at a record
/// whose `+8` offset resolves to a NUL-terminated string; the shipped body has
/// no null guard on `*record_slot + 8`.
///
/// # Confidence
/// high - the eight-entry table and its ids were read from the ELF, and the
/// `strlen`/`strncmp` call triple, the `< length + 3` gate, the `0x10000` bit
/// for entry 1, the `lhz` profile id and the `0xFFFFFEFF` mask are literal.
pub unsafe fn fn_80774a60(owner: usize, record_slot: usize) -> u32 {
    let mut index = 0usize;
    let mut length = 0u32;
    while index < 8 {
        let name = platform::read_u32(crate::platform::rel(0x807C_F418) + index * 8) as usize;
        length = abi_call1!(0x802D_C69C, name);
        let record = platform::read_u32(record_slot) as usize;
        let offset = platform::read_u32(record + 8);
        let text = if offset != 0 {
            record + offset as usize
        } else {
            0
        };
        if abi_call3!(0x802E_1BD0, text, name, length) == 0 {
            break;
        }
        index += 1;
    }
    if index == 8 {
        return 0;
    }

    let record = platform::read_u32(record_slot) as usize;
    let id_word = if record != 0 {
        platform::read_u32(record + 0xC)
    } else {
        0
    };
    let mut position = crate::platform::GuestLocal::new( [0u32; 5]);
    abi_call3!(
        0x8010_06C0,
        owner,
        id_word,
        position.as_mut_ptr() as u32
    );

    let record = platform::read_u32(record_slot) as usize;
    let mut flags = 0u32;
    let offset = platform::read_u32(record + 8);
    let text = if offset != 0 {
        record + offset as usize
    } else {
        0
    };
    let text_len = abi_call1!(0x802D_C69C, text);
    if text_len < length.wrapping_add(3) {
        let base = if offset != 0 {
            record + offset as usize
        } else {
            0
        };
        flags = abi_call1!(0x802E_2108, base + length as usize) & 0xFFFF;
    }
    if index == 1 {
        // observed: `oris r31,r31,0x1`, i.e. bit 16.
        flags |= 0x1_0000;
    }

    let profile = platform::read_u16(crate::platform::rel(0x807C_F418) + index * 8 + 4) as u32;
    let spawn = abi_call5!(
        0x800F_2A00,
        profile,
        owner,
        flags,
        position.as_mut_ptr() as u32,
        0
    );

    let record = platform::read_u32(record_slot) as usize;
    if record != 0 {
        platform::write_u32(
            record + 0x14,
            platform::read_u32(record + 0x14) & 0xFFFF_FEFF,
        );
    }
    spawn
}

/// Rebuilds the element map of every `0x16518`-stride area row.
///
/// Both accessors `0x800FB040`/`0x800FAE40` are primed once per call and then
/// re-probed per element. For each of the `0xC0` element slots of every row the
/// record is resolved with `0x800F56B0` and its id with `0x800F9530`; negative
/// ids are skipped. Word `a` (`0x800FAD60`) with per-slot word `c`
/// (`0x800FAE80`) reports "missing left entry" when `a != 0 && c == 0`, word
/// `b` (`0x800FADB0`) with `d` (`0x800FAF70`) the same for the right entry, and
/// `0x800FD310` a third right-entry case. Each case calls the row writer
/// `0x80773EF0(1.0, this, row, slot, side)`.
///
/// # Original
/// - Ghidra: `FUN_80773d70` at `0x80773D70` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773d70_FUN_80773d70.c`
///
/// # Arguments
/// * `this` - area owner: table `+0x3388`, row count `+0x3390`, first row
///   `+0x3394` (stride `0x16518`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Primes the two `0x800F` accessors and rewrites rows through `0x80773EF0`;
/// the `0x800E0380` call supplies the current player object.
///
/// # Safety
/// `this` must be a live area owner with initialised `+0x16518` blocks and
/// `+0x3388` table.
///
/// # Confidence
/// high - the two nested bounds (`+0x3390` rows, `0xC0` slots), the `0x16518`
/// recomputation and all six accessor argument shapes come from the raw words;
/// `0x802DCD60`/`0x802DCDAC` are the `_savegpr`/`_restgpr` helpers and are not
/// emitted. `r3` is the incoming argument that Ghidra lost because of the
/// `_savegpr` call.
pub unsafe fn fn_80773d70(this: usize) {
    abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);

    let mut row = 0i32;
    let mut block = this + 0x3394;
    while row < platform::read_i32(this + 0x3390) {
        let mut slot = 0u32;
        while slot < 0xC0 {
            let table = platform::read_u32(this + 0x3388);
            let record = abi_call2!(0x800F_56B0, block as u32, slot);
            let id = abi_call1!(0x800F_9530, record);
            if (id as i32) >= 0 {
                let left = abi_call2!(0x800F_AD60, table, id);
                let right = abi_call2!(0x800F_ADB0, table, id);
                let left_slot = abi_call3!(0x800F_AE80, table, id, slot);
                let right_slot = abi_call3!(0x800F_AF70, table, id, slot);
                let pass = platform::read_f32(crate::platform::rel(0x807C_F38C)); // 1.0
                if left != 0 && left_slot == 0 {
                    call_f32_u32x4(crate::platform::rel(0x8077_3EF0), pass, this as u32, row as u32, slot, 1);
                }
                if right != 0 && right_slot == 0 {
                    call_f32_u32x4(crate::platform::rel(0x8077_3EF0), pass, this as u32, row as u32, slot, 0);
                }
                if abi_call2!(0x800F_D310, table, id) != 0 {
                    call_f32_u32x4(crate::platform::rel(0x8077_3EF0), pass, this as u32, row as u32, slot, 1);
                }
            }
            slot += 1;
        }
        row += 1;
        block += 0x16518;
    }
}

/// Rewrites one row of the sound-event table, dispatching the four `0x800F0*`
/// row writers and the `0x800F0580` binder.
///
/// # Original
/// - Ghidra: `FUN_80773ef0` at `0x80773EF0` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773ef0_FUN_80773ef0.c`
///
/// # Arguments
/// * `speed` - the `f1` pass value supplied by the caller (`1.0` from
///   [`fn_80773d70`]) and compared against `0x807CF38C` for the "exact" flag.
/// * `this` - area owner: row count at `+0x338C`, first row block at `+0x3394`
///   (stride `0x16518`), currently selected slot block at `+0x1A0` (stride
///   `0xBF8`).
/// * `row` - row index, selects the `0x16518` block.
/// * `slot` - slot index forwarded to `0x800F5730`.
/// * `side` - `0`/`1`; the raw words reduce it to the `cntlzw`/`rlwinm` pair
///   `r29 = (r6 != 0)`, so it is the sub-table selector of `0x800F5770`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F0580` on the selected slot block whenever
/// [`fn_80773ad0`] reports `1` and [`fn_80774090`] rejects the record, and then
/// runs the `0x800F02C0`/`0x800F0440`/`0x800F0380` writers selected by the
/// `4`/`2`/`8` bits of that answer while `row == this[+0x338C]`.
///
/// # Safety
/// `this` must be a live area owner with initialised `0x16518` blocks and a
/// valid `+0x3388` table; `slot` must be below the block's slot count.
///
/// # Confidence
/// high - every call target, the `0x16518`/`0xBF8`/`0x1A0` offsets and the
/// `4`/`2`/`8` mask come from the raw words; `0x802DCD64`/`0x802DCDB0` are the
/// `_savegpr`/`_restgpr` helpers and are not emitted. The `speed == 1.0` flag is
/// the `fcmpu` + `mfcr` + `rlwinm r5,r5,3,31,31` sequence, which extracts
/// `CR0[EQ]`, exactly as Ghidra prints it.
pub unsafe fn fn_80773ef0(speed: f32, this: usize, row: u32, slot: u32, side: u32) {
    let table = this + row as usize * 0x16518 + 0x3394;
    let index = (side != 0) as u32;
    let count = abi_call2!(0x800F_5770, table as u32, index) as i32;

    let mut i = 0i32;
    while i < count {
        let record = abi_call4!(0x800F_5730, table as u32, index, slot, i as u32);
        let state = fn_80773ad0(this, record);
        // observed: only the `state == 1` arm either binds or falls through to
        // the mask writers; every other answer jumps straight to the loop tail.
        if state != 1 || fn_80774090(this, record as usize) == 0 {
            if state == 1 {
                let bank = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
                call_f32_u32x2(0x800F_0580, speed, bank as u32, record);
            }
            if platform::read_i32(this + 0x338C) == row as i32 {
                // observed: `f31` is loaded with `lfs` from `0x807CF38C`
                // (1.0f) and compared against the incoming `f1` with `fcmpu`.
                let exact = (speed == platform::read_f32(crate::platform::rel(0x807C_F38C))) as u32;
                if state & 4 != 0 {
                    let bank = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
                    abi_call3!(0x800F_02C0, bank as u32, record, exact);
                }
                if state & 2 != 0 {
                    let bank = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
                    abi_call3!(0x800F_0440, bank as u32, record, exact);
                }
                if state & 8 != 0 {
                    let bank = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
                    abi_call3!(0x800F_0380, bank as u32, record, exact);
                }
            }
        }
        i += 1;
    }
}

/// Spawns the castle object named by a zone record through the eleven-entry
/// `{char *name; u16 profile}` table at `0x807CF3C0`.
///
/// This is the matched-record arm of the castle loader; the unmatched fallback
/// is [`fn_80774a60`] over the eight-entry table at `0x807CF418`. The record's
/// name is resolved through its `+8` self-relative offset and compared with
/// each table name by length (`0x802DC69C`) and `0x802E1BD0`. On a match the
/// record's `+0xC` word seeds a five-word position through `0x801006C0`, the
/// committed name at `record + [+0x5C] + 8` is hashed with `0x800F31E0` in the
/// per-world arena `this + [this+0x338C] * 0x3F08 + 0x5C7F4`, and
/// `0x800F2A00` spawns the profile with `flags = (variant & 0xFF) << 8 |
/// (hash & 0xFF)`.
///
/// # Original
/// - Ghidra: `FUN_80774880` at `0x80774880` (468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774880_FUN_80774880.c`
///
/// # Arguments
/// * `this` - spawn owner and arena base; `+0x3388` (link) and `+0x338C`
///   (world index) are read, and the owner is `0x800F2A00`'s second word.
/// * `record_slot` - pointer to the record pointer; `*record_slot + 8` is the
///   REL-style name offset, `+0xC` the id word and `+0x14` the flag word.
/// * `variant` - low byte is folded into the spawn flags at bits 8-15.
///
/// # Returns
/// The `0x800F2A00` spawn handle, or `0` when no table entry matches.
///
/// # Side effects
/// One spawn, `+0x184` of the handle set to the record's id word, bit `0x100`
/// cleared in the record's `+0x14`, and for table indices 0/1/2 one
/// `0x80102700` publish with mask `0x100`/`0x80`/`0x200`.
///
/// # Safety
/// `record_slot` must be readable and `*record_slot` must point at a record
/// whose `+8` offset resolves to a NUL-terminated string; like the shipped
/// body, neither the loop's `*record_slot + 8` read nor the `record + [+0x5C]`
/// dereference is null-guarded, so a record with a zero `+0x5C` offset faults.
///
/// # Confidence
/// high - the eleven names and their profile ids were read from the ELF
/// (`0x807CF3C0`: `cobKinokoRed`, `cobKinoko1up`, `cobKinokoStar`, `cobTower`,
/// `cobToride`, `cobCastle`, `cobGhost`, `cobSunkenShip`, `cobCannon`,
/// `cobKoopaCastle`, `cobPeachCastle`; profiles `0x27B`, `0x27C`, `0x27D`,
/// `0x273`, `0x280`, `0x272`, `0x281`, `0x277`, `0x283`, `0x29E`, `0x274`),
/// and the `strlen`/`strncmp`/`0x801006C0`/`0x800F31E0`/`0x800F2A00` triple,
/// the `rlwimi` flag build and the `0xFFFFFEFF` mask are literal.
pub unsafe fn fn_80774880(this: usize, record_slot: usize, variant: u32) -> u32 {
    let mut index = 0usize;
    let mut length = 0u32;
    while index < 11 {
        let name = platform::read_u32(crate::platform::rel(0x807C_F3C0) + index * 8) as usize;
        length = abi_call1!(0x802D_C69C, name);
        let record = platform::read_u32(record_slot) as usize;
        let offset = platform::read_u32(record + 8);
        let text = if offset != 0 {
            record + offset as usize
        } else {
            0
        };
        if abi_call3!(0x802E_1BD0, text, name, length) == 0 {
            break;
        }
        index += 1;
    }
    if index == 11 {
        return 0;
    }

    let record = platform::read_u32(record_slot) as usize;
    let committed_offset = platform::read_u32(record + 0x5C);
    let committed = if committed_offset != 0 {
        record + committed_offset as usize
    } else {
        0
    };
    let id_word = if record != 0 {
        platform::read_u32(record + 0xC)
    } else {
        0
    };
    // observed: the frame reserves 40 bytes, but only the shared five-word
    // position record is read back, exactly as in [`fn_80774a60`].
    let mut position = crate::platform::GuestLocal::new( [0u32; 5]);
    abi_call3!(0x8010_06C0, this, id_word, position.as_mut_ptr() as u32);

    let committed_name_offset = platform::read_u32(committed + 8);
    let committed_name = if committed_name_offset != 0 {
        committed + committed_name_offset as usize
    } else {
        0
    };
    let arena = this + platform::read_u32(this + 0x338C) as usize * 0x3F08 + 0x5C7F4;
    let resource = abi_call2!(0x800F_31E0, arena, committed_name);
    // observed: `rlwinm r5,r3,0,24,31` then `rlwimi r5,r30,8,16,23`.
    let flags = ((variant & 0xFF) << 8) | (resource & 0xFF);

    let profile = platform::read_u16(crate::platform::rel(0x807C_F3C0) + index * 8 + 4) as u32;
    let spawn = abi_call5!(
        0x800F_2A00,
        profile,
        this,
        flags,
        position.as_mut_ptr() as u32,
        0
    );

    if spawn != 0 {
        let record = platform::read_u32(record_slot) as usize;
        let id_word = if record != 0 {
            platform::read_u32(record + 0xC)
        } else {
            0
        };
        platform::write_u32(spawn as usize + 0x184, id_word);
    }

    let record = platform::read_u32(record_slot) as usize;
    if record != 0 {
        platform::write_u32(
            record + 0x14,
            platform::read_u32(record + 0x14) & 0xFFFF_FEFF,
        );
    }

    let link = platform::read_u32(this + 0x3388);
    match index {
        0 => abi_call3!(0x8010_2700, link, resource, 0x100),
        1 => abi_call3!(0x8010_2700, link, resource, 0x80),
        2 => abi_call3!(0x8010_2700, link, resource, 0x200),
        _ => 0,
    };

    spawn
}

/// Tests whether a mode-selected zone flag is still clear.
///
/// # Original
/// - Ghidra: `FUN_80774d00` at `0x80774D00` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774d00_FUN_80774d00.c`
///
/// # Arguments
/// * `this` - course object; area at `+0x3388`, zone at `+0x338C`.
/// * `arg2` - first key passed to `0x800F5850`.
/// * `arg3` - second key passed to `0x800F5850`.
///
/// # Returns
/// `0` when the matching flag bit is set, otherwise `1` (also `1` when the
/// area query returns `0`).
///
/// # Safety
/// `this` must be a live course object and `[0x80429F7C]` the course manager.
///
/// # Confidence
/// high - the `0x16518`/`0x3394` arithmetic, the `1/2/4` masks and the `1`
/// result on an unmatched area are literal.
pub unsafe fn fn_80774d00(this: usize, arg2: usize, arg3: usize) -> u32 {
    let manager = platform::read_u32(0x8042_9F7C);
    let mode = abi_call2!(
        0x800B_BC70,
        manager,
        platform::read_u32(this + 0x3388)
    );
    if mode == 0 {
        return 1;
    }
    let base = this + platform::read_i32(this + 0x338C) as usize * 0x16518 + 0x3394;
    let handle = abi_call3!(0x800F_5850, base, arg2, arg3);
    let mask = abi_call2!(0x800F_5950, base, handle);
    let blocked = match mode {
        1 => mask & 1 != 0,
        2 => mask & 2 != 0,
        3 => mask & 4 != 0,
        _ => false,
    };
    if blocked { 0 } else { 1 }
}

/// Tests whether a key appears on any route table, then defers to
/// [`fn_80774df0`].
///
/// Scans every stage record at `+0x3394` (stride `0x16518`, count `+0x3390`)
/// and every unit `0..0xC0`, comparing both sub-tables' elements with
/// `0x802E1AB4`; the first hit returns `fn_80774df0(this, needle) != 0`.
///
/// # Original
/// - Ghidra: `FUN_80774BD0` at `0x8077_4BD0` (296 bytes), declared `void` and
///   taking no arguments.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80774bd0_FUN_80774bd0.c`
/// - Raw words: `bl 0x802DCD70` is `_savegpr_26` (it preserves `r3`/`r4`, so
///   `mr r26,r3` / `mr r27,r4` recover the two real arguments that Ghidra
///   printed as the halves of a 64-bit return); `lwz r0,0x3390(r26)` bounds the
///   stage loop; `addis r31,r31,1` + `addi r31,r31,0x6518` is the `0x16518`
///   stride; `li r4,1` then `li r4,0` are the two sub-table selectors.
///
/// # Arguments
/// * `this` - route manager: stage count `+0x3390`, records `+0x3394`.
/// * `needle` - key compared against every element with `0x802E1AB4`.
///
/// # Returns
/// `1` when no element matched (the default arm), otherwise the normalised
/// result of [`fn_80774df0`].
///
/// # Side effects
/// Calls `0x800F5770`/`0x800F5730`/`0x802E1AB4`; on a hit runs
/// [`fn_80774df0`], which calls `0x800E0380` and the route predicates.
///
/// # Safety
/// `this` must be a live route manager and `needle` a valid key word.
///
/// # Confidence
/// high - the two recovered arguments, the `0x16518` stride, the `0xC0` unit
/// bound and the selector order (`1` then `0`) are all literal.
pub unsafe fn fn_80774bd0(this: usize, needle: u32) -> u32 {
    let stages = platform::read_i32(this + 0x3390);

    let mut stage = 0i32;
    while stage < stages {
        let list = this + stage as usize * 0x16518 + 0x3394;

        let mut unit = 0i32;
        while unit < 0xC0 {
            for selector in [1u32, 0u32] {
                let count = abi_call3!(0x800F_5770, list as u32, selector, unit as u32) as i32;
                let mut i = 0i32;
                while i < count {
                    let element =
                        abi_call4!(0x800F_5730, list as u32, selector, unit as u32, i as u32);
                    if abi_call2!(0x802E_1AB4, needle, element) == 0 {
                        return (fn_80774df0(this, needle) != 0) as u32;
                    }
                    i += 1;
                }
            }
            unit += 1;
        }

        stage += 1;
    }

    1
}

/// Spawns every record of the course object list, then the area-mode actors.
///
/// The list handle comes from `0x80168400(this + zone * 0xBF8 + 0x1A8)`; the
/// loop walks `0x8023B360(handle)` entries through `0x8023B2A0(handle, index)`.
/// Each record carries a name string (`record + record[8]`) and an optional
/// owner (`record + record[0x5C]`). The first name byte selects the spawn path:
/// `K` only clears the record's `0x100` flag, `F` spawns the `0x282`/`0x2A5`/
/// `0x278` family from the three `0x800F57A0` queries, `W` + second byte from
/// the `0x8077_70E4` jump table (digits, `A`, `C`, `G`, `K`, `T`, `W`, `X`)
/// spawns `0x27E` and then up to two `0x2A7` children, `W` + `S` spawns
/// nothing, and every other name goes through [`fn_80774a60`] or
/// [`fn_80774880`].
///
/// # Original
/// - Ghidra: `FUN_807740d0` at `0x807740D0` (1656 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807740d0_FUN_807740d0.c`
/// - The `0x802DCD58` prologue save helper hides the real first argument; the
///   raw words hold the course object in `r21` (`mr r21,r3` at `0x807740E8`)
///   and the routine returns nothing.
///
/// # Arguments
/// * `this` - course object: area mode `+0x3388`, zone index `+0x338C`, list
///   interface `+0x1A8`, position blocks `+0xAC` and `+0x100` used by the
///   mode-4 branch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `0x100` in the `+0x14` flags of every spawned record, releases the
/// `0x8042_A040` handle (`0x800E0380`, argument `-1`), spawns the course
/// records, then spawns the mode-specific actors (`0x29C`, `0x2A0`x3, `0x2A1`,
/// `0x2A2`x2, `0x2AD`, `0x270`, `0x2A2` with `3`) through `0x800F2A00`, and
/// finally calls `0x80761510(0)`.
///
/// # Safety
/// `this` must be a live course object whose game-file list has been loaded;
/// the record name pointer is dereferenced without a null guard in the shipped
/// words (`0x807741B0`).
///
/// # Confidence
/// medium - the loop, all spawn ids, flag bits, masks and the mode switch are
/// literal. Two spots need care and are translated from the raw words rather
/// than the C: (1) Ghidra inverts the `0x800FCA50` test at `0x807743E8`; the
/// `beq` sends the zero result to the `0x800FC9C0` block. (2) The `0x278`
/// flag word at `0x80774304` is `srawi(0x30 - extsb(name[3]), 31) | 0xFF`, i.e.
/// `0xFF` when `name[3] <= '0'` and `0xFFFF_FFFF` otherwise, while Ghidra folds
/// it into `0x10000 | 0xFF`; the raw words clear `r29` with
/// `andc r29,r0,r0` and OR the sign mask.
pub unsafe fn fn_807740d0(this: usize) {
    let mut list = crate::platform::GuestLocal::new( abi_call1!(
        0x8016_8400,
        this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A8
    ));
    let scan = platform::read_u32(0x8042_9F7C) as usize;
    abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    let marker = if platform::read_u8(0x8042_A24E) as u32 == platform::read_u32(this + 0x338C) {
        call0_ret(0x800F_CBB0)
    } else {
        0
    };
    fn_80774750(this);
    let mut index: u32 = 0;
    loop {
        if index >= abi_call1!(0x8023_B360, (list.as_ptr() as *const u32) as u32) {
            break;
        }
        let mut record = crate::platform::GuestLocal::new( abi_call2!(0x8023_B2A0, (list.as_ptr() as *const u32) as u32, index));
        let record_ptr = *record as usize;
        let owner = platform::read_u32(record_ptr + 0x5C);
        let owner_ptr = if owner != 0 {
            record_ptr + owner as usize
        } else {
            0
        };
        let name_offset = platform::read_u32(record_ptr + 8);
        let name = if name_offset != 0 {
            record_ptr + name_offset as usize
        } else {
            0
        };
        // observed: the shipped words read name[0..4] without a null guard.
        let first = platform::read_u8(name) as i8;
        let table = this + platform::read_i32(this + 0x338C) as usize * 0x16518 + 0x3394;
        let name_id = abi_call2!(0x800F_53A0, table, name);
        let mut flags = (name_id & 0xFF) << 8;
        let mut spawned: u32 = 0;
        if first == 0x4B {
            if *record != 0 {
                platform::write_u32(
                    record_ptr + 0x14,
                    platform::read_u32(record_ptr + 0x14) & 0xFFFF_FEFF,
                );
            }
        } else if first == 0x46 {
            let mut position = crate::platform::GuestLocal::new( [0u32; 17]);
            abi_call3!(0x8010_06C0, this, index, position.as_mut_ptr() as u32);
            if abi_call3!(0x800F_57A0, table, name_id, 2) != 0 {
                flags |= 0xFF;
            }
            if abi_call3!(0x800F_57A0, table, name_id, 0x400) != 0 {
                let letter = platform::read_u8(name + 1) as i8 as i32 - 0x61;
                spawned = abi_call4!(
                    0x800F_29F0,
                    0x282,
                    flags | ((letter as u32 & 0xFFFF) << 16) | 0xFF,
                    position.as_ptr() as u32,
                    0
                );
            } else if abi_call3!(0x800F_57A0, table, name_id, 0x100000) != 0 {
                spawned = abi_call4!(
                    0x800F_29F0,
                    0x2A5,
                    platform::read_u8(name + 3).wrapping_sub(0x31),
                    position.as_ptr() as u32,
                    0
                );
            } else if abi_call3!(0x800F_57A0, table, name_id, 0x800) != 0 {
                let digit = platform::read_u8(name + 3) as i8 as i32;
                let extra = if 0x30i32.wrapping_sub(digit) >= 0 {
                    0
                } else {
                    0xFFFF_FFFF
                };
                spawned = abi_call4!(
                    0x800F_29F0,
                    0x278,
                    flags | (extra | 0xFF),
                    position.as_ptr() as u32,
                    0
                );
            }
            if *record != 0 {
                platform::write_u32(
                    record_ptr + 0x14,
                    platform::read_u32(record_ptr + 0x14) & 0xFFFF_FEFF,
                );
            }
        } else {
            let mut handled = false;
            // `W` + `S` is the one name pair that skips the whole chain
            // (`0x80774358` jumps straight to the loop tail).
            let wide_special = first == 0x57 && platform::read_u8(name + 2) == 0x53;
            if first == 0x57 && !wide_special {
                let selector = platform::read_u8(name + 2) as i8 as i32;
                let in_table = selector >= 0x30
                    && selector <= 0x58
                    && matches!(
                        selector,
                        0x30..=0x39 | 0x41 | 0x43 | 0x47 | 0x4B | 0x54 | 0x57 | 0x58
                    );
                if in_table {
                    let mut position = crate::platform::GuestLocal::new( [0u32; 17]);
                    let object_id = abi_call2!(
                        0x800F_31E0,
                        this + platform::read_i32(this + 0x338C) as usize * 0x3F08 + 0x5C7F4,
                        name
                    );
                    abi_call3!(0x8010_06C0, this, index, position.as_mut_ptr() as u32);
                    flags |= object_id & 0xFF;
                    spawned = abi_call4!(
                        0x800F_29F0,
                        0x27E,
                        flags,
                        position.as_ptr() as u32,
                        0
                    );
                    let mode = platform::read_u32(this + 0x3388);
                    let class_index = (mode & 0xFF) as usize;
                    if call0_ret(0x800F_CA50) == 0 {
                        if object_id == platform::read_u8(scan + class_index + 0x395) as u32 {
                            let extra = if marker == 0 {
                                (call0_ret(0x800F_CAE0) != 0) as u32
                            } else {
                                1
                            };
                            flags |= extra << 16;
                            let child = abi_call5!(
                                0x800F_2A00,
                                0x2A7,
                                spawned,
                                flags,
                                spawned + 0xAC,
                                0
                            );
                            platform::write_u32(child as usize + 0x184, index);
                        }
                        if marker != 0
                            && object_id == platform::read_u8(scan + class_index + 0x39F) as u32
                        {
                            let child = abi_call5!(
                                0x800F_2A00,
                                0x2A7,
                                spawned,
                                flags | 0x20000,
                                spawned + 0xAC,
                                0
                            );
                            platform::write_u32(child as usize + 0x184, index);
                        }
                    } else if call0_ret(0x800F_C9C0) != 0
                        && object_id == platform::read_u8(scan + class_index + 0x395) as u32
                        && platform::call1(0x800F_CA20, platform::read_u32(this + 0x3388)) != 0
                    {
                        let gate = abi_call2!(0x8016_2D50, 0x279, 0) as usize;
                        if platform::read_u8(gate + 0x200) != 0 {
                            let child = abi_call5!(
                                0x800F_2A00,
                                0x2A7,
                                spawned,
                                flags | 0x20000,
                                spawned + 0xAC,
                                0
                            );
                            platform::write_u32(child as usize + 0x184, index);
                        }
                    }
                    if *record != 0 {
                        platform::write_u32(
                            record_ptr + 0x14,
                            platform::read_u32(record_ptr + 0x14) & 0xFFFF_FEFF,
                        );
                    }
                    handled = true;
                }
            }
            if !handled {
                if owner_ptr == 0 {
                    fn_80774a60(this, (record.as_mut_ptr() as *mut u32) as usize);
                } else {
                    let sub_offset = platform::read_u32(owner_ptr + 8);
                    let sub = if sub_offset != 0 {
                        owner_ptr + sub_offset as usize
                    } else {
                        0
                    };
                    let variant = abi_call2!(0x800F_53A0, table, sub) as i32;
                    if variant < 0 {
                        fn_80774a60(this, (record.as_mut_ptr() as *mut u32) as usize);
                    } else {
                        spawned = fn_80774880(this, (record.as_mut_ptr() as *mut u32) as usize, variant as u32);
                    }
                }
            }
        }
        if spawned != 0 {
            platform::write_u32(spawned as usize + 0x184, index);
        }
        index = index.wrapping_add(1);
    }
    if abi_call2!(0x8016_2D50, 0x2A7, 0) == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        position[0] = platform::read_u32(0x8037_7DC8);
        position[1] = platform::read_u32(0x8037_7DCC);
        position[2] = platform::read_u32(0x8037_7DD0);
        let spawn = abi_call4!(0x800F_29F0, 0x2A7, 0x30000, position.as_ptr() as u32, 0);
        platform::write_u32(spawn as usize + 0x184, 0);
    }
    let mode = platform::read_u32(this + 0x3388);
    match mode {
        1 | 3 => {
            abi_call5!(0x800F_2A00, 0x29C, this, 0, 0, 0);
        }
        6 => {
            let mut i = 0u32;
            while i < 3 {
                abi_call5!(0x800F_2A00, 0x2A0, this, i, 0, 0);
                i += 1;
            }
            abi_call5!(0x800F_2A00, 0x2A1, this, 0, 0, 0);
            let mut j = 0u32;
            while j < 2 {
                abi_call5!(0x800F_2A00, 0x2A2, this, j, 0, 0);
                j += 1;
            }
        }
        4 => {
            abi_call5!(0x800F_2A00, 0x2AD, this, 0, 0, 0);
            if abi_call1!(0x800F_C970, mode) == 0 {
                abi_call5!(0x800F_2A00, 0x270, this, 0, this + 0xAC, this + 0x100);
            } else {
                abi_call3!(0x800B_BC50, platform::read_u32(0x8042_9F7C), mode, 0);
                abi_call3!(0x800B_BC60, platform::read_u32(0x8042_9F7C), mode, 0);
            }
        }
        5 => {
            abi_call5!(0x800F_2A00, 0x2A2, this, 3, 0, 0);
        }
        _ => {}
    }
    abi_call1!(crate::platform::rel(0x8076_1510), 0);
}

/// Runs one step of the course-object spawn script.
///
/// The object's `+0x6C444` word is a 16-entry state machine. State `0` walks the
/// zone list until the current zone index reports a pending spawn; states `3`,
/// `4`, `5`, `7`, `8`, `9`, `12` and `13` push the current zone record into the
/// sound engine through the manager at `[0x8042_A1A0]+0x29C`, whose vtable sits
/// at `+4` (slots `+0x10` position pair, `+0x14` position triple, `+0x18`
/// progress ratio, `+0x1C` start, `+0x20` stop). States `8`, `9` and `7` advance
/// `+0x3224` until `0x80775660` accepts the next zone record.
///
/// # Original
/// - Ghidra: `FUN_80773210` at `0x80773210` (2096 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80773210_FUN_80773210.c`
/// - Dispatch: jump table `0x8081_70A4[0..16]`; entries `6`, `10` and `14`
///   point at the epilogue (`0x80773A18`), every other entry at the case body
///   listed below. `0x80773200` is the four-byte thunk into this body.
///
/// # Arguments
/// * `this` - course object: zone count `+0x3220`, zone index `+0x3224`, zone
///   record table `+0x3180` (stride 10), sound-slot index `+0x338C`
///   (slot `+0x1A0` with stride `0xBF8`, id table `+0x3394` with stride
///   `0x16518`), state `+0x6C444`, previous state `+0x6C448`, counter `+0x6C44C`.
///
/// # Returns
/// `1` when the script finished (state `15` settles, or state `0` ran out of
/// zones), otherwise `0` for every other step and for unknown states.
///
/// # Side effects
/// Writes the three state words, advances `+0x3224`, fills three-word position
/// buffers on the stack through [`fn_80773bb0`]/[`fn_80773ca0`]/
/// [`fn_80775540`]/[`fn_80775190`], and dispatches the sound-manager vtable.
/// Calls `0x800F01B0`, `0x800F0800`, `0x800F0AD0` and `0x800EFE20` with the
/// sound slot and the current zone record.
///
/// # Safety
/// `this` must be a live course object with the sound slot and zone tables
/// initialised; `[0x8042_A1A0]` must point at the sound engine.
///
/// # Confidence
/// high - every case body, jump-table target, state constant and store order
/// was read from the raw words. The `lha` pair at `0x8031_C9B4`/`0x8031_C9B6`
/// is signed, the `2^52` magic at `0x807C_F3B8` is the plain
/// `(f32)(u32)` conversion (`0x807C_F3B4` is `1.2f`), and `0x807C_F390` is
/// `0.0f`. Ghidra's `switchD_80773264_caseD_6` epilogue, its `ldexpf` GQR
/// guards and its `(double)` argument lists were re-checked against the raw
/// words; the sound-manager slots are `+0x10/+0x14/+0x18/+0x1C/+0x20` of the
/// vtable at `[manager+4]`, and `0x800EFE20` takes exactly two integer
/// arguments.
pub unsafe fn fn_80773210(this: usize) -> u32 {
    let manager = platform::read_u32(platform::read_u32(0x8042_A1A0) as usize + 0x29C) as usize;
    let state = platform::read_u32(this + 0x6C444);
    match state {
        // Walks the zone list until the zone record reports a pending spawn.
        0 => {
            while fn_80773a40(this) == 0 {
                if platform::read_i32(this + 0x3224) == platform::read_i32(this + 0x3220) - 1 {
                    return 1;
                }
                platform::write_i32(this + 0x3224, platform::read_i32(this + 0x3224) + 1);
            }
            platform::write_u32(this + 0x6C448, state);
            platform::write_u32(this + 0x6C444, 1);
        }
        // Publishes the initial position pair and advances to the wait state.
        1 => {
            let mut first = crate::platform::GuestLocal::new( [0u32; 4]);
            let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
            fn_80773bb0(first.as_mut_ptr() as usize, this);
            fn_80773ca0(second.as_mut_ptr() as usize, this);
            abi_call3!(
                crate::platform::rel(0x80C5_6AD0),
                manager as u32,
                first.as_ptr() as u32,
                second.as_ptr() as u32
            );
            platform::write_u32(this + 0x6C448, state);
            platform::write_u32(this + 0x6C444, 2);
            platform::write_u32(this + 0x6C44C, 0);
        }
        // Waits for the engine's `+0x74` gate for at least 0x1F frames.
        2 => {
            if platform::read_u32(manager + 0x74) == 0 {
                if platform::read_i32(this + 0x6C44C) >= 0x1F {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 3);
                } else {
                    platform::write_i32(this + 0x6C44C, platform::read_i32(this + 0x6C44C) + 1);
                }
            }
        }
        // Rejects records of kind 2, then emits the position pair and waits.
        3 => {
            let record = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
            if fn_80774090(this, record) != 0 {
                return 1;
            }
            let flags = fn_80773a40(this);
            let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
            let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
            if flags & 1 != 0 {
                fn_80773bb0(first.as_mut_ptr() as usize, this);
                fn_80773ca0(second.as_mut_ptr() as usize, this);
            } else {
                fn_80775540(first.as_mut_ptr() as usize, this);
                fn_80775540(second.as_mut_ptr() as usize, this);
            }
            let slot = platform::read_u32(platform::read_u32(manager + 4) as usize + 0x10) as usize;
            abi_call4!(
                slot,
                manager as u32,
                1,
                first.as_ptr() as u32,
                second.as_ptr() as u32
            );
            platform::write_u32(this + 0x6C448, state);
            platform::write_u32(this + 0x6C444, 5);
        }
        // Second position-pair publication; the `+0x74` gate flips to state 5.
        4 => {
            if platform::read_u32(manager + 0x74) == 0 {
                let flags = fn_80773a40(this);
                let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
                let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
                if flags & 1 != 0 {
                    fn_80773bb0(first.as_mut_ptr() as usize, this);
                    fn_80773ca0(second.as_mut_ptr() as usize, this);
                } else {
                    fn_80775540(first.as_mut_ptr() as usize, this);
                    fn_80775540(second.as_mut_ptr() as usize, this);
                }
                let slot =
                    platform::read_u32(platform::read_u32(manager + 4) as usize + 0x10) as usize;
                abi_call4!(
                    slot,
                    manager as u32,
                    0,
                    first.as_ptr() as u32,
                    second.as_ptr() as u32
                );
                platform::write_u32(this + 0x6C448, state);
                platform::write_u32(this + 0x6C444, 5);
            } else if platform::read_u32(this + 0x6C448) == 7 {
                // 0x807C_F3B4 = 1.2f; 0x8031_C9B2 is the engine's u8 frame scale.
                let ratio = 1.2f32 / (platform::read_u8(0x8031_C9B2) as f32);
                let slot = platform::read_u32(platform::read_u32(manager + 4) as usize + 0x18)
                    as usize;
                call_f32_u32(slot, ratio, manager as u32);
            }
        }
        // Starts the sound, then branches on the four low query bits.
        5 => {
            if platform::read_u32(manager + 0x74) == 0 {
                let flags = fn_80773a40(this);
                fn_80775190(this);
                if flags & 1 != 0 {
                    let id = fn_80773a60(this) as i32;
                    if id >= 0 {
                        let table = this
                            + platform::read_i32(this + 0x338C) as usize * 0x16518
                            + 0x3394;
                        if abi_call3!(0x800F_57A0, table, id as u32, 0x80000) != 0 {
                            abi_call3!(crate::platform::rel(0x80C5_6270), manager as u32, 8, 1);
                        }
                    }
                    let zeros = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    let slot_base =
                        this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
                    let record = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
                    abi_call2!(0x800E_FE20, slot_base, record);
                    let slot =
                        platform::read_u32(platform::read_u32(manager + 4) as usize + 0x14)
                            as usize;
                    abi_call2!(slot, manager as u32, zeros.as_ptr() as u32);
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 7);
                } else if flags & 2 != 0 {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 8);
                } else if flags & 4 != 0 {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 9);
                } else if flags & 8 != 0 {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 10);
                }
            }
        }
        // Live progress: publishes the ratio and advances on completion.
        7 => {
            let ratio = 1.2f32 / (platform::read_u8(0x8031_C9B2) as f32);
            let slot_base = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
            let record = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
            abi_call2!(0x800E_FE20, slot_base, record);
            let slot =
                platform::read_u32(platform::read_u32(manager + 4) as usize + 0x18) as usize;
            call_f32_u32(slot, ratio, manager as u32);
            if call_f32_u32x2(0x800F_01B0, ratio, slot_base as u32, record as u32) != 0 {
                if platform::read_i32(this + 0x3224) == platform::read_i32(this + 0x3220) - 1 {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 0xB);
                } else {
                    loop {
                        platform::write_i32(
                            this + 0x3224,
                            platform::read_i32(this + 0x3224) + 1,
                        );
                        if fn_80775660(this) != 0 {
                            platform::write_u32(this + 0x6C448, state);
                            platform::write_u32(this + 0x6C444, 4);
                            break;
                        }
                        if platform::read_i32(this + 0x3224)
                            == platform::read_i32(this + 0x3220) - 1
                        {
                            platform::write_u32(this + 0x6C448, state);
                            platform::write_u32(this + 0x6C444, 0xB);
                            break;
                        }
                    }
                }
            }
        }
        // Zone-record step through 0x800F0800.
        8 => {
            let slot_base = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
            let record = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
            if crate::engine::dsys::fn_800f0800(slot_base, record) != 0 {
                if platform::read_i32(this + 0x3224) == platform::read_i32(this + 0x3220) - 1 {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 0xB);
                } else {
                    loop {
                        platform::write_i32(
                            this + 0x3224,
                            platform::read_i32(this + 0x3224) + 1,
                        );
                        if fn_80775660(this) != 0 {
                            platform::write_u32(this + 0x6C448, state);
                            platform::write_u32(this + 0x6C444, 4);
                            break;
                        }
                        if platform::read_i32(this + 0x3224)
                            == platform::read_i32(this + 0x3220) - 1
                        {
                            platform::write_u32(this + 0x6C448, state);
                            platform::write_u32(this + 0x6C444, 0xB);
                            break;
                        }
                    }
                }
            }
        }
        // Zone-record step through 0x800F0AD0.
        9 => {
            let slot_base = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
            let record = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
            if abi_call2!(0x800F_0AD0, slot_base, record) != 0 {
                if platform::read_i32(this + 0x3224) == platform::read_i32(this + 0x3220) - 1 {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 0xB);
                } else {
                    loop {
                        platform::write_i32(
                            this + 0x3224,
                            platform::read_i32(this + 0x3224) + 1,
                        );
                        if fn_80775660(this) != 0 {
                            platform::write_u32(this + 0x6C448, state);
                            platform::write_u32(this + 0x6C444, 4);
                            break;
                        }
                        if platform::read_i32(this + 0x3224)
                            == platform::read_i32(this + 0x3220) - 1
                        {
                            platform::write_u32(this + 0x6C448, state);
                            platform::write_u32(this + 0x6C444, 0xB);
                            break;
                        }
                    }
                }
            }
        }
        // Rewinds the counter and enters the tail wait.
        0xB => {
            platform::write_u32(this + 0x6C44C, 0);
            platform::write_u32(this + 0x6C444, 0xC);
        }
        // Tail wait: `0x8031_C9B4` is the frame threshold (signed 16-bit).
        0xC => {
            let threshold = platform::read_u16(0x8031_C9B4) as i16 as i32;
            if threshold < platform::read_i32(this + 0x6C44C) && fn_807754d0() != 0 {
                platform::write_u32(this + 0x6C44C, 0);
                platform::write_u32(this + 0x6C448, state);
                platform::write_u32(this + 0x6C444, 0xD);
            } else if platform::read_u32(manager + 0x74) == 0 {
                platform::write_i32(this + 0x6C44C, platform::read_i32(this + 0x6C44C) + 1);
            } else if platform::read_u32(this + 0x6C448) == 7 {
                let ratio = 1.2f32 / (platform::read_u8(0x8031_C9B2) as f32);
                let slot =
                    platform::read_u32(platform::read_u32(manager + 4) as usize + 0x18) as usize;
                call_f32_u32(slot, ratio, manager as u32);
            }
        }
        // Stop step: `0x8031_C9B6` is the fade-out threshold (signed 16-bit).
        0xD => {
            let threshold = platform::read_u16(0x8031_C9B6) as i16 as i32;
            if threshold < platform::read_i32(this + 0x6C44C) {
                let slot = platform::read_u32(platform::read_u32(manager + 4) as usize + 0x1C)
                    as usize;
                abi_call1!(slot, manager as u32);
                platform::write_u32(this + 0x6C448, state);
                platform::write_u32(this + 0x6C444, 0xF);
            }
            platform::write_i32(this + 0x6C44C, platform::read_i32(this + 0x6C44C) + 1);
        }
        // Final state: report completion once the engine gate is idle.
        0xF => {
            if platform::read_u32(manager + 0x74) == 0 {
                let slot = platform::read_u32(platform::read_u32(manager + 4) as usize + 0x20)
                    as usize;
                abi_call1!(slot, manager as u32);
                return 1;
            }
        }
        _ => {}
    }
    0
}
