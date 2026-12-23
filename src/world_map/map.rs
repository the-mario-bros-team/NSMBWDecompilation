//! `daWmMap_c`: 46 functions.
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

    // 0x80772B34: only the low byte of the result (a `bool`) is tested.
    if abi_call3!(0x800C_E450, window, 2, other) & 0xFF == 0 {
        abi_call4!(0x800B_BC10, menu, 2, other, record.as_mut_ptr() as u32);
        let shifted = record[1] as i32 + span as i32 / 2;
        // `divw` by zero gives -1 for a negative dividend, 0 otherwise (no trap).
        let quotient = shifted
            .checked_div(span as i32)
            .unwrap_or(if shifted < 0 { -1 } else { 0 });
        shifted.wrapping_sub(quotient.wrapping_mul(span as i32))
    } else {
        abi_call4!(0x800B_BC10, menu, 2, other, record.as_mut_ptr() as u32);
        // 0x80772b88..0x80772b90: add the sign bit, then `srawi` by 1, which
        // is the signed divide by 2 that truncates toward zero.
        let half = abi_call1!(0x800B_2EE0, (span as i32 / 2) as u32) as i32;
        let sum = record[1] as i32 + half;
        // observed: this branch divides the sum unsigned while the first
        // branch divides signed, exactly as the export shows.
        // `divwu` by zero gives 0 (no trap).
        sum.wrapping_sub(((sum as u32).checked_div(span).unwrap_or(0).wrapping_mul(span)) as i32)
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
        crate::platform::in_frame(crate::platform::rel(0x8077_2E60u32), || fn_80772e60(owner + 0x3180, id));
        i += 1;
    }

    let block = owner + platform::read_i32(owner + 0x338C) as usize * 0x16518 + 0x3394;
    let count = abi_call3!(0x800F_5770, block, which, set);
    let mut i = 0i32;
    while i < count as i32 {
        let id = abi_call4!(0x800F_5730, block, which, set, i);
        let models = owner + platform::read_i32(owner + 0x338C) as usize * 0xBF8 + 0x1A0;
        if abi_call2!(0x800F_0CC0, models, id) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_2E60u32), || fn_80772e60(owner + 0x32D0, id));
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
            crate::platform::in_frame(crate::platform::rel(0x8077_2E60u32), || fn_80772e60(owner + 0x3228, id));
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
    // 0x80773B04: r4 still holds `id` for this call too.
    if abi_call2!(0x800F_0D50, slot, id) != 0 {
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
    // `addi r5,r1,0xC` (filled by 0x801006C0): 0x800F29F0 keeps this slot's
    // address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(0xC, [0u32; 5]);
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
    // `addi r5,r1,8` (filled by 0x801006C0): 0x800F2A00 keeps this slot's
    // address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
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
        // 0x80774B5C keeps the whole `atoi` result (no mask).
        flags = abi_call1!(0x802E_2108, base + length as usize);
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
        let state = crate::platform::in_frame(crate::platform::rel(0x8077_3AD0u32), || fn_80773ad0(this, record));
        // observed: only the `state == 1` arm either binds or falls through to
        // the mask writers; every other answer jumps straight to the loop tail.
        if state != 1 || crate::platform::in_frame(crate::platform::rel(0x8077_4090u32), || fn_80774090(this, record as usize)) == 0 {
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
        let offset = platform::read_u32((record + 8) & 0xFFFF_FFFF);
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
    let committed_offset = platform::read_u32((record + 0x5C) & 0xFFFF_FFFF);
    let committed = if committed_offset != 0 {
        (record + committed_offset as usize) & 0xFFFF_FFFF
    } else {
        0
    };
    let id_word = if record != 0 {
        platform::read_u32((record + 0xC) & 0xFFFF_FFFF)
    } else {
        0
    };
    // observed: the frame reserves 40 bytes, but only the shared five-word
    // position record is read back, exactly as in [`fn_80774a60`].
    // `addi r5,r1,8` (filled by 0x801006C0): 0x800F2A00 keeps this slot's
    // address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    abi_call3!(0x8010_06C0, this, id_word, position.as_mut_ptr() as u32);

    let committed_name_offset = platform::read_u32((committed + 8) & 0xFFFF_FFFF);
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
            platform::read_u32((record + 0xC) & 0xFFFF_FFFF)
        } else {
            0
        };
        platform::write_u32((spawn as usize + 0x184) & 0xFFFF_FFFF, id_word);
    }

    let record = platform::read_u32(record_slot) as usize;
    if record != 0 {
        platform::write_u32(
            (record + 0x14) & 0xFFFF_FFFF,
            platform::read_u32((record + 0x14) & 0xFFFF_FFFF) & 0xFFFF_FEFF,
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
                        return (crate::platform::in_frame(crate::platform::rel(0x8077_4DF0u32), || fn_80774df0(this, needle)) != 0) as u32;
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
    crate::platform::in_frame(crate::platform::rel(0x8077_4750u32), || fn_80774750(this));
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
            // `addi r5,r1,0x1C` (filled by 0x801006C0): 0x800F29F0 keeps this
            // slot's address in `0x80429D98`.
            let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x1C, [0u32; 17]);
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
                // 0x80774304..0x80774320: `andc r0,r29,r0` with r29 = 0x10000
                // sets bit 16 for every character except the digit `0`.
                let extra = if digit == 0x30 { 0 } else { 0x1_0000 };
                spawned = abi_call4!(
                    0x800F_29F0,
                    0x278,
                    flags | extra | 0xFF,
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
            // `W` + `S` is the one name pair that skips the whole chain
            // (`0x80774358` jumps straight to the loop tail).
            let wide_special = first == 0x57 && platform::read_u8(name + 2) == 0x53;
            let mut handled = wide_special;
            if first == 0x57 && !wide_special {
                let selector = platform::read_u8(name + 2) as i8 as i32;
                let in_table = selector >= 0x30
                    && selector <= 0x58
                    && matches!(
                        selector,
                        0x30..=0x39 | 0x41 | 0x43 | 0x47 | 0x4B | 0x54 | 0x57 | 0x58
                    );
                if in_table {
                    // `addi r5,r1,0x1C` (filled by 0x801006C0): 0x800F29F0 keeps
                    // this slot's address in `0x80429D98`.
                    let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x1C, [0u32; 17]);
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
                    if call0_ret(0x800F_CA50) != 0 {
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
                    crate::platform::in_frame(crate::platform::rel(0x8077_4A60u32), || fn_80774a60(this, (record.as_mut_ptr() as *mut u32) as usize));
                } else {
                    let sub_offset = platform::read_u32(owner_ptr + 8);
                    let sub = if sub_offset != 0 {
                        owner_ptr + sub_offset as usize
                    } else {
                        0
                    };
                    let variant = abi_call2!(0x800F_53A0, table, sub) as i32;
                    if variant < 0 {
                        crate::platform::in_frame(crate::platform::rel(0x8077_4A60u32), || fn_80774a60(this, (record.as_mut_ptr() as *mut u32) as usize));
                    } else {
                        spawned = crate::platform::in_frame(crate::platform::rel(0x8077_4880u32), || fn_80774880(this, (record.as_mut_ptr() as *mut u32) as usize, variant as u32));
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
        // `addi r5,r1,0x10`: 0x800F29F0 keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(0x10, [0u32; 3]);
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
            crate::platform::in_frame(crate::platform::rel(0x8077_3BB0u32), || fn_80773bb0(first.as_mut_ptr() as usize, this));
            crate::platform::in_frame(crate::platform::rel(0x8077_3CA0u32), || fn_80773ca0(second.as_mut_ptr() as usize, this));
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
            if crate::platform::in_frame(crate::platform::rel(0x8077_4090u32), || fn_80774090(this, record)) != 0 {
                return 1;
            }
            let flags = fn_80773a40(this);
            let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
            let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
            if flags & 1 != 0 {
                crate::platform::in_frame(crate::platform::rel(0x8077_3BB0u32), || fn_80773bb0(first.as_mut_ptr() as usize, this));
                crate::platform::in_frame(crate::platform::rel(0x8077_3CA0u32), || fn_80773ca0(second.as_mut_ptr() as usize, this));
            } else {
                crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || fn_80775540(first.as_mut_ptr() as usize, this));
                crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || fn_80775540(second.as_mut_ptr() as usize, this));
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
                    crate::platform::in_frame(crate::platform::rel(0x8077_3BB0u32), || fn_80773bb0(first.as_mut_ptr() as usize, this));
                    crate::platform::in_frame(crate::platform::rel(0x8077_3CA0u32), || fn_80773ca0(second.as_mut_ptr() as usize, this));
                } else {
                    crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || fn_80775540(first.as_mut_ptr() as usize, this));
                    crate::platform::in_frame(crate::platform::rel(0x8077_5540u32), || fn_80775540(second.as_mut_ptr() as usize, this));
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
                crate::platform::in_frame(crate::platform::rel(0x8077_5190u32), || fn_80775190(this));
                if flags & 1 != 0 {
                    let id = crate::platform::in_frame(crate::platform::rel(0x8077_3A60u32), || fn_80773a60(this)) as i32;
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
                        if crate::platform::in_frame(crate::platform::rel(0x8077_5660u32), || fn_80775660(this)) != 0 {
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
            if crate::platform::in_frame(0x800F_0800, || crate::engine::dsys::fn_800f0800(slot_base, record)) != 0 {
                if platform::read_i32(this + 0x3224) == platform::read_i32(this + 0x3220) - 1 {
                    platform::write_u32(this + 0x6C448, state);
                    platform::write_u32(this + 0x6C444, 0xB);
                } else {
                    loop {
                        platform::write_i32(
                            this + 0x3224,
                            platform::read_i32(this + 0x3224) + 1,
                        );
                        if crate::platform::in_frame(crate::platform::rel(0x8077_5660u32), || fn_80775660(this)) != 0 {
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
                        if crate::platform::in_frame(crate::platform::rel(0x8077_5660u32), || fn_80775660(this)) != 0 {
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
            if threshold < platform::read_i32(this + 0x6C44C) && crate::platform::in_frame(crate::platform::rel(0x8077_54D0u32), || fn_807754d0()) != 0 {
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


/// Constructs one `0xBF8`-byte record of the manager's first inline array.
///
/// # Original
/// - Ghidra: `FUN_807715f0` at `0x807715f0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807715f0_FUN_807715f0.c`
///
/// # Arguments
/// * `this` - one `0xBF8`-byte array element.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Installs vtable `0x8031BBB8`, builds three NW4R sub-objects at `+0x08`,
/// `+0x54`, `+0x7C` and `+0xA8`, rewrites the interface vtables at `+0x48`
/// (`0x807FEF40`), `+0x70` (`0x80329518`) and `+0x9C` (`0x80329578`), and
/// builds a `0x48`-stride, 16-entry callback pool at `+0xC8`. The element
/// pointer table is published at `+0x7DC` (`0x80817330`).
///
/// # Safety
/// `this` must point to a writable `0xBF8`-byte element.
///
/// # Confidence
/// high - every store and every pool argument is literal.
pub unsafe fn fn_807715f0(this: usize) -> usize {
    platform::write_u32(this, 0x8031_BBB8);
    platform::write_u32(this + 0x04, 0);
    abi_call1!(0x8016_9CD0, this + 0x08);
    platform::write_u32(this + 0x4C, 0);
    platform::write_u32(this + 0x48, 0x8032_95D8);
    platform::write_u32(this + 0x50, 0);
    abi_call1!(0x8016_A5E0, this + 0x54);
    platform::write_u32(this + 0x70, 0x8032_95D8);
    platform::write_u32(this + 0x48, crate::platform::rel(0x807F_EF40));
    platform::write_u32(this + 0x74, 0);
    platform::write_u32(this + 0x78, 0);
    abi_call1!(0x8016_A5E0, this + 0x7C);
    platform::write_u32(this + 0x98, 0);
    platform::write_u32(this + 0x70, 0x8032_9518);
    platform::write_u32(this + 0x9C, 0x8032_95D8);
    platform::write_u32(this + 0xA0, 0);
    platform::write_u32(this + 0xA4, 0);
    abi_call1!(0x8016_A5E0, this + 0xA8);
    platform::write_u32(this + 0x9C, 0x8032_9578);
    platform::write_u32(this + 0xC4, 0);
    abi_call5!(
        0x802D_C9A0,
        this + 0xC8,
        crate::platform::rel(0x8077_16F0u32),
        crate::platform::rel(0x8077_1740u32),
        0x48,
        0x10
    );
    platform::write_u32(this + 0x7DC, crate::platform::rel(0x8081_7330));
    this
}

/// Constructs one `0x48`-byte callback slot of the record's inner pool.
///
/// # Original
/// - Ghidra: `FUN_807716f0` at `0x807716f0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807716f0_FUN_807716f0.c`
///
/// # Arguments
/// * `this` - one `0x48`-byte slot.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Resets the sub-object at `+0x10` through `0x80168D10` and installs
/// `0x807E3E98` as its vtable.
///
/// # Safety
/// `this` must point to a writable `0x48`-byte slot.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn fn_807716f0(this: usize) -> usize {
    abi_call1!(0x8016_8D10, this + 0x10);
    platform::write_u32(this + 0x10, crate::platform::rel(0x807E_3E98));
    this
}

/// Destroys one `0xBF8`-byte record, then optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80771740` at `0x80771740` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771740_FUN_80771740.c`
///
/// # Arguments
/// * `this` - record to tear down.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged (Ghidra returns the pointer for chained teardown).
///
/// # Side effects
/// Calls `0x80168D80(this + 0x10, 0)` when `+0x10` is non-null (the export
/// prints the always-true `this + 0x10 != 0` guard) and frees when `free > 0`.
///
/// # Safety
/// `this` must be null or a live record.
///
/// # Confidence
/// high - both guards, both calls and the return are literal.
pub unsafe fn fn_80771740(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: Ghidra prints `this + 0x10 != 0`, which is always true.
        abi_call2!(0x8016_8D80, this + 0x10, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Destroys one inner-pool slot, then optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_807717a0` at `0x807717a0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807717a0_FUN_807717a0.c`
///
/// # Arguments
/// * `this` - slot to release.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Frees `this` when both guards hold.
///
/// # Safety
/// `this` must be null or a live slot.
///
/// # Confidence
/// high - the two guards and the free call are literal.
pub unsafe fn fn_807717a0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Tests whether any of the four sound-engine queries rejects the slot id.
///
/// # Original
/// - Ghidra: `FUN_80775660` at `0x80775660` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775660_FUN_80775660.c`
///
/// # Arguments
/// * `this` - sound owner: slot index at `+0x338C`, id index at `+0x3224`.
///
/// # Returns
/// `1` when at least one query returns non-zero, else `0`.
///
/// # Side effects
/// None beyond the queries.
///
/// # Safety
/// `this` must be a live sound owner.
///
/// # Confidence
/// high - four short-circuited queries and the boolean result are literal.
pub unsafe fn fn_80775660(this: usize) -> u32 {
    let slot = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
    let id = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
    let hit = abi_call2!(0x800F_0C10, slot, id) != 0
        || abi_call2!(0x800F_0CC0, slot, id) != 0
        || abi_call2!(0x800F_0B60, slot, id) != 0
        || abi_call2!(0x800F_0D50, slot, id) != 0;
    hit as u32
}

/// Writes the three-word position of the current slot, defaulting to the
/// main.dol origin.
///
/// # Original
/// - Ghidra: `FUN_80775540` at `0x80775540` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775540_FUN_80775540.c`
///
/// # Arguments
/// * `out` - three writable words.
/// * `this` - sound owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `0x800F0EC0` result when a query matches, otherwise the
/// `0x80377DC8`/`0x80377DCC`/`0x80377DD0` defaults.
///
/// # Safety
/// `out` must be writable and `this` a live sound owner.
///
/// # Confidence
/// high - the three queries, the `0x800F0EC0` output block and the three
/// default words are literal.
pub unsafe fn fn_80775540(out: usize, this: usize) {
    let slot = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
    let id = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
    let matched = abi_call2!(0x800F_0C10, slot, id) != 0
        || abi_call2!(0x800F_0CC0, slot, id) != 0
        || abi_call2!(0x800F_0B60, slot, id) != 0;
    if !matched {
        platform::write_u32(out + 4, platform::read_u32(0x8037_7DCC));
        platform::write_u32(out, platform::read_u32(0x8037_7DC8));
        platform::write_u32(out + 8, platform::read_u32(0x8037_7DD0));
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(0x800F_0EC0, slot, id, position.as_mut_ptr() as u32);
        platform::write_u32(out, position[0]);
        platform::write_u32(out + 4, position[1]);
        platform::write_u32(out + 8, position[2]);
    }
}

/// Reads the 32-bit field at `+0x30 + index * 4` of the zone object table.
///
/// # Original
/// - Ghidra: `FUN_80775030` at `0x80775030` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775030_FUN_80775030.c`
///
/// # Arguments
/// - `this`: course object; zone index `+0x338C`, zone tables `+0x5C7F4` with
///   stride `0x3F08`.
/// - `_unused`: the incoming `r4`; `0x800F32F0` uses it as the lookup key
///   (`0x800F3304 cmp cr0,r4,r0`), so it must be forwarded.
/// - `index`: record index.
///
/// # Returns
/// The field word; the base object is not null-checked here.
///
/// # Side effects
/// None.
///
/// # Safety
/// `index` must address a valid record of the table returned by `0x800F32F0`.
///
/// # Confidence
/// medium - the address arithmetic and the load are literal; `0x800F32F0` is
/// an untranslated main.dol accessor named by address only.
pub unsafe fn fn_80775030(this: usize, _unused: usize, index: usize) -> u32 {
    let table = this + platform::read_i32(this + 0x338C) as usize * 0x3F08 + 0x5C7F4;
    // observed 0x80775058: `bl 0x800F32F0` with r4 untouched since entry; the
    // callee compares r4 against each entry's `+0x50`.
    let object = abi_call2!(0x800F_32F0, table, _unused);
    platform::read_u32(object as usize + index * 4 + 0x30)
}

/// Reads the zone object's `+0x48` word, or `0xFFFFFFFF` when there is none.
///
/// # Original
/// - Ghidra: `FUN_80775100` at `0x80775100` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775100_FUN_80775100.c`
///
/// # Arguments
/// - `this`: course object.
///
/// # Returns
/// `0xFFFFFFFF` when `0x800F32F0` returns zero, otherwise its `+0x48` word.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be a live course object.
///
/// # Confidence
/// medium - the guard and the load are literal; the accessor is named by
/// address only.
pub unsafe fn fn_80775100(this: usize, node: u32) -> u32 {
    let table = this + platform::read_i32(this + 0x338C) as usize * 0x3F08 + 0x5C7F4;
    let object = abi_call2!(0x800F_32F0, table, node) as usize;
    if object == 0 {
        0xFFFF_FFFF
    } else {
        platform::read_u32(object + 0x48)
    }
}

/// Reads the zone object's `+0x50` word.
///
/// # Original
/// - Ghidra: `FUN_80775150` at `0x80775150` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775150_FUN_80775150.c`
///
/// # Arguments
/// - `this`: course object.
///
/// # Returns
/// The `+0x50` word of the object returned by `0x800F32F0`; there is no null
/// check in the shipped body.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x800F32F0` must return a live zone object for `this`.
///
/// # Confidence
/// medium - the load is literal; the accessor is named by address only.
pub unsafe fn fn_80775150(this: usize, node: u32) -> u32 {
    let table = this + platform::read_i32(this + 0x338C) as usize * 0x3F08 + 0x5C7F4;
    let object = abi_call2!(0x800F_32F0, table, node) as usize;
    platform::read_u32(object + 0x50)
}

/// Installs the next world-map route record and its camera keys.
///
/// Reads the 10-byte record name at `+0x3180 + [+0x3224]*10`, scans its trailing
/// decimal digits, appends the matching camera keys to the track at
/// `+0x1A0 + [+0x338C]*0xBF8`, walks forward while the next names share the same
/// alphabetic prefix, decrements the index, and finally submits effect id `30`
/// at the midpoint of the two route vectors when the name is `"Rstone"`.
///
/// # Original
/// - Ghidra: `FUN_80775190` at `0x80775190` (820 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775190_FUN_80775190.c`
///
/// # Arguments
/// * `this` - world-map route player; camera track `+0x1A0`, record names
///   `+0x3180`, capacity `+0x3220`, index `+0x3224`, mode `+0x338C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x3224`, may create camera keys through the five `0x800F0xxx`
/// helpers, and submits one world-map effect through `0x80105240`.
///
/// # Safety
/// `this` must be a live route player; `0x8042A27C` must hold the effect manager
/// and the record table must contain `[+0x3220]` valid 10-byte names.
///
/// # Confidence
/// medium - every store, index step and call shape is literal and the `strncmp`
/// `n+1` behaviour was read from `0x802E1BD0`; the five camera-track helpers are
/// named by address only.
pub unsafe fn fn_80775190(this: usize) {
    let src = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
    let original_index = platform::read_i32(this + 0x3224);

    // observed: `0x802DC69C` is `strlen`. The scan keeps the index of the last
    // non-digit character; if the name is all digits it stays at the length.
    let length = abi_call1!(0x802D_C69C, src) as i32;
    let mut prefix_end = length;
    let mut k = length - 1;
    while k >= 0 {
        let character = platform::read_u8(src + k as usize);
        if character.wrapping_sub(0x30) > 9 {
            prefix_end = k;
            break;
        }
        k -= 1;
    }

    // observed: `track = this + [+0x338C] * 0xBF8 + 0x1A0`; the raw words reload
    // both fields at every use, but nothing here writes them.
    let mut handled = false;
    let track = this + platform::read_i32(this + 0x338C) as usize * 0xBF8 + 0x1A0;
    if call_u32x2_f32x2(0x800F_0090, track as u32, src as u32, 1.0, 0.0) != 0 {
        // observed: the key already exists; skip straight to the "Rstone" tail.
        handled = true;
    }

    if !handled {
        let mut made = 0i32;
        if abi_call2!(0x800F_0CC0, track, src) != 0 {
            call_u32x2_f32x2(0x800F_0630, track as u32, src as u32, 1.0, -1.0);
            made = 1;
        }
        if abi_call2!(0x800F_0C10, track, src) != 0 {
            call_u32x2_f32x2(0x800F_09E0, track as u32, src as u32, 1.0, 0.0);
            made += 1;
        }

        if made > 0 {
            let mut i = original_index;
            while i < platform::read_i32(this + 0x3220) {
                let next = platform::read_i32(this + 0x3224) + 1;
                platform::write_i32(this + 0x3224, next);
                let destination = this + next as usize * 10 + 0x3180;
                // observed: `0x802E1BD0` compares `n + 1` bytes, so `prefix_end`
                // covers the final character of the alphabetic prefix.
                if abi_call3!(
                    0x802E_1BD0,
                    destination,
                    src,
                    prefix_end as u32
                ) != 0
                {
                    break;
                }
                if abi_call2!(0x800F_0CC0, track, destination) != 0 {
                    call_u32x2_f32x2(
                        0x800F_0630,
                        track as u32,
                        destination as u32,
                        1.0,
                        -1.0,
                    );
                }
                if abi_call2!(0x800F_0C10, track, destination) != 0 {
                    call_u32x2_f32x2(
                        0x800F_09E0,
                        track as u32,
                        destination as u32,
                        1.0,
                        0.0,
                    );
                }
                i += 1;
            }

            // observed: `(u - 1) & (((-u & !u) >> 31) as u32)` is a saturating
            // decrement: `u - 1` when `u > 0`, otherwise `0`.
            let index = platform::read_i32(this + 0x3224);
            platform::write_i32(this + 0x3224, if index > 0 { index - 1 } else { 0 });
        }
    }

    let name = this + platform::read_i32(this + 0x3224) as usize * 10 + 0x3180;
    if abi_call3!(0x802E_1BD0, name, crate::platform::rel(0x8081_7248u32), 6u32) == 0 {
        return;
    }

    // observed: 0x80775408 - midpoint of the route vector (`0x80773BB0`) and the
    // camera/angle vector (`0x80773CA0`), scaled by `[0x807CF458] = 0.5`.
    let mut route = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut camera = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(crate::platform::rel(0x8077_3BB0), route.as_mut_ptr() as u32, this);
    abi_call2!(crate::platform::rel(0x8077_3CA0), camera.as_mut_ptr() as u32, this);
    let half = platform::read_f32(crate::platform::rel(0x807C_F458));
    let mid = crate::platform::GuestLocal::new( [
        (route[0] + camera[0]) * half,
        (route[1] + camera[1]) * half,
        (route[2] + camera[2]) * half,
    ]);
    abi_call4!(
        0x8010_5240,
        platform::read_u32(0x8042_A27C),
        30u32,
        mid.as_ptr() as u32,
        1u32
    );
}

/// Advances the world-map manager's castle "pop-in" state machine.
///
/// The object tracks a three-float pop vector (`+0x6C4F0..+0x6C4F8`) and a
/// matching delta (`+0x6C4FC..+0x6C504`). State `0` seeds both from `0.01` and
/// arms a 380-frame wait; state `1` spawns actor `670` (the world-map object
/// table's `"cobKoopaCastle"`), submits world-map effect `98` at its position
/// and holds for 20 frames; state `2` ramps the delta by `1.0 / 20` per frame;
/// state `3` decays it by `(1.0 - 1.0) / 20` per frame and moves to state `5`;
/// state `5` reports `1` once the pop vector is within `0.1` of the delta.
/// Every arm then blends the vector toward the delta at `0.9`/`0.1`.
///
/// # Original
/// - Ghidra: `FUN_80775d00` at `0x80775D00` (708 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775d00_FUN_80775d00.c`
///
/// # Arguments
/// * `this` - world-map manager; state word `+0x6C508`, countdown `+0x6C44C`,
///   pop vector `+0x6C4F0`, delta `+0x6C4FC`.
///
/// # Returns
/// `0` while the pop animates and `1` on the frame the settle test passes.
/// Every state other than `5` returns `0`.
///
/// # Side effects
/// Spawns actor `670` through `0x80162D50`, submits effect `98` through the
/// effect manager at `0x8042A27C`, and writes the countdown, state and vector.
///
/// # Safety
/// `this` must be the live world-map manager with the `+0x6C44C..+0x6C508`
/// window mapped; the state-1 arm dereferences the actor pointer returned by
/// `0x80162D50`.
///
/// # Confidence
/// high - the five arms, the six seed stores, both timing-table reads, the two
/// magic-multiply conversions and the final blend are literal in the words at
/// `0x80775D00..0x80775FC0`. Only the `"cobKoopaCastle"` label for id `670`
/// comes from the object table at `0x80817010` rather than the body.
pub unsafe fn fn_80775d00(this: usize) -> u32 {
    let mut result = 0u32;
    let state = platform::read_u32(this + 0x6C508);
    if state == 0 {
        // observed: one `lfs` result stored to all six words.
        let k = platform::read_f32(crate::platform::rel(0x807C_F45C)); // 0.01
        platform::write_f32(this + 0x6C4F0, k);
        platform::write_f32(this + 0x6C4F4, k);
        platform::write_f32(this + 0x6C4F8, k);
        platform::write_f32(this + 0x6C4FC, k);
        platform::write_f32(this + 0x6C500, k);
        platform::write_f32(this + 0x6C504, k);
        // `lha` of the timing table's `+0x54` short (380).
        platform::write_i32(
            this + 0x6C44C,
            platform::read_u16(WM_POP_TIMING + 0x54) as i16 as i32,
        );
        platform::write_u32(this + 0x6C508, 1);
    } else if state == 1 {
        let timer = platform::read_i32(this + 0x6C44C);
        if timer > 0 {
            platform::write_i32(this + 0x6C44C, timer - 1);
        } else {
            // 670 = "cobKoopaCastle" in the world-map object table.
            let actor = abi_call2!(0x8016_2D50, 670, 0) as usize;
            let p = crate::platform::GuestLocal::new( [
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0),
                platform::read_f32(actor + 0xB4),
            ]);
            abi_call4!(
                0x8010_5240,
                platform::read_u32(0x8042_A27C),
                98,
                (p.as_ptr() as *const [f32; 3]) as usize,
                1
            );
            platform::write_i32(
                this + 0x6C44C,
                platform::read_u16(WM_POP_TIMING + 0x56) as i16 as i32,
            );
            platform::write_u32(this + 0x6C508, 2);
        }
    } else if state == 2 {
        let timer = platform::read_i32(this + 0x6C44C);
        if timer > 0 {
            platform::write_i32(this + 0x6C44C, timer - 1);
            // 1.0 / (short)20 - the short is converted through the u32->f64
            // magic pair at `0x807CF468`.
            let step = platform::read_f32(WM_POP_TIMING + 0x5C)
                / (platform::read_u16(WM_POP_TIMING + 0x56) as i16 as f32);
            let v = platform::read_f32(this + 0x6C4FC) + step;
            platform::write_f32(this + 0x6C4FC, v);
            platform::write_f32(this + 0x6C504, v);
            platform::write_f32(this + 0x6C500, v);
        } else {
            platform::write_i32(
                this + 0x6C44C,
                platform::read_u16(WM_POP_TIMING + 0x58) as i16 as i32,
            );
            platform::write_u32(this + 0x6C508, 3);
        }
    } else if state == 3 {
        let timer = platform::read_i32(this + 0x6C44C);
        if timer > 0 {
            platform::write_i32(this + 0x6C44C, timer - 1);
            // Both numerators are 1.0, so `d` is 0.0 on the shipped table.
            let d = (platform::read_f32(WM_POP_TIMING + 0x5C)
                - platform::read_f32(WM_POP_TIMING + 0x60))
                / (platform::read_u16(WM_POP_TIMING + 0x58) as i16 as f32);
            let v = platform::read_f32(this + 0x6C4FC) - d;
            platform::write_f32(this + 0x6C4FC, v);
            platform::write_f32(this + 0x6C504, v);
            platform::write_f32(this + 0x6C500, v);
        } else {
            platform::write_u32(this + 0x6C508, 5);
        }
    } else if state == 5 {
        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x6C4F0) as u32, (this + 0x6C4FC) as u32);
        let len = f32_of_f32(0x802B_E470, squared);
        if len < platform::read_f32(crate::platform::rel(0x807C_F460)) {
            result = 1; // 0.1
        }
    }

    // Common tail: blend the pop vector toward the delta.
    let kp = platform::read_f32(crate::platform::rel(0x807C_F464)); // 0.9
    let kd = platform::read_f32(crate::platform::rel(0x807C_F460)); // 0.1
    let px = platform::read_f32(this + 0x6C4F0) * kp + platform::read_f32(this + 0x6C4FC) * kd;
    let py = platform::read_f32(this + 0x6C4F4) * kp + platform::read_f32(this + 0x6C500) * kd;
    let pz = platform::read_f32(this + 0x6C4F8) * kp + platform::read_f32(this + 0x6C504) * kd;
    // observed: the binary stores y, then x, then z.
    platform::write_f32(this + 0x6C4F4, py);
    platform::write_f32(this + 0x6C4F0, px);
    platform::write_f32(this + 0x6C4F8, pz);
    result
}

/// Resolves the thirty clip handles of an animated actor and starts or stops
/// each one against the collision set.
///
/// # Original
/// - Ghidra: `FUN_80775bb0` at `0x80775BB0` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775bb0_FUN_80775bb0.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: the head `bl` target
///   is `0x802DCD68` (`_savegpr`) and the tail `bl` is `0x802DCDB4`
///   (`_restgpr`); the loop bound is `cmpi cr0,26,r26,30` + `bc 12,0` and the
///   early exit is `cmpi cr0,4,r4,0` + `bc 12,0` (id `< 0`).
///
/// # Arguments
/// * `this` - live actor; clip ids `+0x6C470 + i * 4`, position record
///   `+0x6C460..+0x6C46C`, indices `+0x3388`/`+0x338C`, part block
///   `this + [+0x338C] * 0xBF8 + 0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each slot, reads the position with `0x801006C0`, copies the walk-table
/// float `0x8031CA18 + [+0x3388] * 0xF0 + i * 8` into `+0x6C46C`, resolves the
/// part handle with `0x80168400` and its clip with `0x8023B2A0`, tests the
/// collision sphere set `0x800FE040`, and on a hit starts (`1`) or stops (`0`)
/// the clip through `0x800DFF30` with argument `1`.
///
/// # Safety
/// `this` must be live, `[0x8042A284]` must point at the collision manager and
/// the main.dol table at `0x8031CA18` must be readable.
///
/// # Confidence
/// high - the loop, both break conditions, the `0xBF8`/`0xF0`/`0x68` arithmetic
/// and every call target come from the raw words; only the meaning of
/// `0x800DFF30`'s four arguments is read off the branches.
pub unsafe fn fn_80775bb0(this: usize) {
    let collision = platform::read_u32(0x8042_A284) as usize;
    let mut sample = crate::platform::GuestLocal::<[u32; 1]>::new( [0]);
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);

    for slot in 0..30usize {
        let id = platform::read_i32(this + 0x6C470 + slot * 4);
        if id < 0 {
            break;
        }

        abi_call3!(
            0x8010_06C0,
            this,
            id as u32,
            position.as_mut_ptr() as u32
        );
        platform::write_f32(this + 0x6C460, position[0]);
        platform::write_f32(this + 0x6C464, position[1]);
        platform::write_f32(this + 0x6C468, position[2]);

        // observed: `lfs f0,0x68(r3)` with
        // r3 = 0x8031C9B0 + slot * 8 + [+0x3388] * 0xF0.
        let table = 0x8031_CA18
            + platform::read_u32(this + 0x3388) as usize * 0xF0
            + slot * 8;
        platform::write_f32(this + 0x6C46C, platform::read_f32(table));

        let part = this + platform::read_u32(this + 0x338C) as usize * 0xBF8 + 0x1A8;
        sample[0] = abi_call1!(0x8016_8400, part);
        let clip = abi_call2!(0x8023_B2A0, sample.as_mut_ptr() as u32, id as u32) as usize;
        let overlap = abi_call2!(
            0x800F_E040,
            (collision + 0x4F8) as u32,
            (this + 0x6C460) as u32
        ) != 0;

        if clip != 0 {
            // observed: the id word is re-read from the actor after the two
            // calls above; r5 is 0 when the sphere test missed and 1 on a hit.
            abi_call4!(
                0x800D_FF30,
                part as u32,
                platform::read_u32(this + 0x6C470 + slot * 4),
                overlap as u32,
                1
            );
        }
    }
}

/// Reports whether any scene list holds an armed element matching `needle`.
///
/// Walks the `+0x3390` scene blocks at `+0x3394` (stride `0x16518`), and for
/// each of the `0xC0` slots scans both sub-tables (`1` then `0`) with
/// `0x800F5770`/`0x800F5730`. When `0x802E1AB4(needle, element)` reports a
/// match, the slot record is resolved through `0x800F56B0` and its id through
/// `0x800F9530`; an id of `-1` or of the `0x8042CF84` kind counts as armed,
/// otherwise `0x800FAD60`/`0x800FADB0` (per sub-table) is asked. The first armed
/// match returns `1`; the scan otherwise returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80774df0` at `0x80774DF0` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80774df0_FUN_80774df0.c`
///
/// # Arguments
/// * `this` - scene manager; block count `+0x3390`, mode word `+0x3388`,
///   first block `+0x3394`.
/// * `needle` - key compared against every element by `0x802E1AB4`.
///
/// # Returns
/// `1` when a matching element is armed, `0` otherwise.
///
/// # Side effects
/// Clears the `0x8042A040` manager state through `0x800E0380` before the scan;
/// no actor writes.
///
/// # Safety
/// `this` must be live and `0x8042A040`/`0x8042CF84` mapped.
///
/// # Confidence
/// medium - every offset, bound, sub-table selector and call target is literal;
/// the roles of `0x802E1AB4` (key compare), `0x800F9530` (id read) and the two
/// `0x800FAD*` predicates are `// inferred:` from their sibling uses in
/// [`fn_8079a930`] and `0x80774BD0`. The `0x800F9530` argument is the return
/// register of the preceding `0x800F56B0`, which Ghidra drops.
pub unsafe fn fn_80774df0(this: usize, needle: u32) -> u32 {
    abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    // observed: 0x8042CF84 is the per-save "own" kind the id is compared with.
    let own_kind = platform::read_u32(0x8042_CF84);
    let stages = platform::read_i32(this + 0x3390);

    let mut stage = 0i32;
    while stage < stages {
        let list = this + stage as usize * 0x16518 + 0x3394;

        let mut unit = 0i32;
        while unit < 0xC0 {
            // observed: the two passes differ only in the sub-table selector and
            // in the armed predicate (0x800FAD60 / 0x800FADB0).
            let mut i = 0i32;
            let count = abi_call3!(0x800F_5770, list as u32, 1u32, unit as u32) as i32;
            while i < count {
                let element = abi_call4!(
                    0x800F_5730,
                    list as u32,
                    1u32,
                    unit as u32,
                    i as u32
                );
                if abi_call2!(0x802E_1AB4, needle, element) == 0 {
                    let record = abi_call2!(0x800F_56B0, list as u32, unit as u32);
                    let id = abi_call1!(0x800F_9530, record);
                    let armed = if id == 0xFFFF_FFFF || id == own_kind {
                        1
                    } else {
                        abi_call2!(0x800F_AD60, platform::read_u32(this + 0x3388), id)
                    };
                    if armed != 0 {
                        return 1;
                    }
                }
                i += 1;
            }

            let mut i = 0i32;
            let count = abi_call3!(0x800F_5770, list as u32, 0u32, unit as u32) as i32;
            while i < count {
                let element = abi_call4!(
                    0x800F_5730,
                    list as u32,
                    0u32,
                    unit as u32,
                    i as u32
                );
                if abi_call2!(0x802E_1AB4, needle, element) == 0 {
                    let record = abi_call2!(0x800F_56B0, list as u32, unit as u32);
                    let id = abi_call1!(0x800F_9530, record);
                    let armed = if id == 0xFFFF_FFFF || id == own_kind {
                        1
                    } else {
                        abi_call2!(0x800F_ADB0, platform::read_u32(this + 0x3388), id)
                    };
                    if armed != 0 {
                        return 1;
                    }
                }
                i += 1;
            }

            unit += 1;
        }

        stage += 1;
    }

    0
}

/// Returns the first non-`-1` word of the current zone record.
///
/// # Original
/// - Ghidra: `FUN_80775080` at `0x80775080` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775080_FUN_80775080.c`
///
/// # Arguments
/// * `this` - course object; `+0x338C` selects a zone table, stride `0x3F08`,
///   base `+0x5C7F4`.
///
/// # Returns
/// The first of the six words at `+0x30`, `+0x34`, `+0x38`, `+0x3C`, `+0x40`,
/// `+0x44` that is not `-1`. When all six are `-1` the last one is returned.
///
/// # Side effects
/// Calls `0x800F32F0` to resolve the zone record; no writes.
///
/// # Safety
/// `this` must be live, `+0x338C` a valid table index and the result of
/// `0x800F32F0` a readable record.
///
/// # Confidence
/// medium - the address arithmetic, the six loads and the `-1` comparisons are
/// literal; `0x800F32F0` is an untranslated main.dol accessor named by address
/// only, matching the shape of [`fn_80775030`].
pub unsafe fn fn_80775080(this: usize, node: u32) -> i32 {
    let table = this + platform::read_i32(this + 0x338C) as usize * 0x3F08 + 0x5C7F4;
    let object = abi_call2!(0x800F_32F0, table, node) as usize;
    let mut value = platform::read_i32(object + 0x30);
    if value == -1 {
        value = platform::read_i32(object + 0x34);
    }
    if value == -1 {
        value = platform::read_i32(object + 0x38);
    }
    if value == -1 {
        value = platform::read_i32(object + 0x3C);
    }
    if value == -1 {
        value = platform::read_i32(object + 0x40);
    }
    if value == -1 {
        value = platform::read_i32(object + 0x44);
    }
    value
}

/// Reports whether every registered type-`0x27E` actor has finished its cue
/// sequence.
///
/// # Original
/// - Ghidra: `FUN_807754D0` at `0x807754D0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807754d0_FUN_807754d0.c`
///
/// # Arguments
/// None; the scan uses the shared actor registry.
///
/// # Returns
/// `1` when every registry slot of type `0x27E` is empty or yields a nonzero
/// [`fn_80761310`] result, `0` when any occupied slot yields zero.
///
/// # Side effects
/// Up to 192 `0x800F9BE0` registry probes and up to 192 calls to the door/cue
/// state machine `0x80761310`, which may spawn effects and play a sound cue.
///
/// # Safety
/// The actor registry must be initialised; each returned actor must be live.
///
/// # Confidence
/// high - the loop bound `0xC0`, the type `0x27E`, the parity accumulation
/// (`(-x | x)` reduced to a nonzero test) and the forwarded actor argument to
/// `0x80761310` are all literal. Ghidra drops that argument, but the shipped
/// `bl` still holds the probe result in `r3`.
pub unsafe fn fn_807754d0() -> u32 {
    let mut result = 1u32;
    let mut index = 0u32;
    while index < 0xC0 {
        // observed: 0x800F9BE0(type, index) walks the shared actor registry.
        let object = abi_call2!(0x800F_9BE0, 0x27E, index) as usize;
        if object != 0 {
            let alive = crate::platform::in_frame(crate::platform::rel(0x8076_1310u32), || fn_80761310(object));
            // observed: shipped `neg`/`or`/`rlwinm` pair is a nonzero test.
            result = ((result & alive) != 0) as u32;
        }
        index += 1;
    }
    result
}

/// Tests the world override and a named record against a caller value.
///
/// # Original
/// - Ghidra: `FUN_80775800` at `0x80775800` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775800_FUN_80775800.c`
///
/// # Arguments
/// * `value` - first argument forwarded to `0x801002C0`.
/// * `expected` - value compared with the helper result.
///
/// # Returns
/// `1` when the word at `0x80817050` (shipped value `6`) equals the byte at
/// `0x8042A24D` and `0x801002C0(value, name)` equals `expected`, else `0`.
///
/// # Side effects
/// Calls `0x801002C0`. The second argument is the pointer stored at
/// `0x80817054`, which resolves to `0x80817040`; the bytes there are the
/// NUL-padded label `"F7C0"`.
///
/// # Safety
/// `value` must be acceptable to `0x801002C0` (in practice a scene/record
/// identifier); the global table must be initialised.
///
/// # Confidence
/// medium - both loads, the pointer chain and both comparisons are literal;
/// `0x801002C0` has no Rust body and its comparison role is inferred from the
/// `"F7C0"` bytes at `0x80817040`.
pub unsafe fn fn_80775800(value: u32, expected: u32) -> u32 {
    if platform::read_u32(crate::platform::rel(0x8081_7050)) == platform::read_u8(0x8042_A24D) as u32
        && abi_call2!(
            0x8010_02C0,
            value,
            platform::read_u32(crate::platform::rel(0x8081_7054))
        ) == expected
    {
        1
    } else {
        0
    }
}

/// Copies the three floats decoded from a record into a caller buffer.
///
/// # Original
/// - Ghidra: `FUN_80775860` at `0x80775860` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775860_FUN_80775860.c`
///
/// # Arguments
/// * `out` - writable three-float destination.
/// * `source` - record passed to `0x801002F0`/`0x80100270`.
///
/// # Returns
/// Nothing; the C returns `void`.
///
/// # Side effects
/// Calls `0x801002F0(source)` for the element count, `0x80100270` to decode
/// into a 12-byte stack scratch, then writes the three words to `out`, `out+4`
/// and `out+8`.
///
/// # Safety
/// `out` must be four-byte aligned for three floats and `source` must be a
/// readable record of the kind `0x80100270` expects.
///
/// # Confidence
/// high - the scratch layout (`r1+8`..`r1+0x10`), the three `lfs`/`stfs` pairs
/// and the call order are literal; the two helpers are named by address only.
pub unsafe fn fn_80775860(out: usize, source: u32) {
    let length = abi_call1!(0x8010_02F0, source);
    let mut scratch = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0270,
        scratch.as_mut_ptr() as u32,
        source,
        length
    );
    platform::write_f32(out, scratch[0]);
    platform::write_f32(out + 4, scratch[1]);
    platform::write_f32(out + 8, scratch[2]);
}

/// Resolves the `+0x4C` word of the record selected by the manager's current
/// array slot.
///
/// # Original
/// - Ghidra: `FUN_80774fa0` at `0x80774FA0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80774fa0_FUN_80774fa0.c`
/// - Raw words: `lwz r0,0x338c(r3)`, `addis r3,r3,0x6`, `mulli r0,r0,16136`
///   and `addi r3,r3,-14348` build `this + index * 0x3F08 + 0x5C7F4`;
///   `bl 0x800f32f0` resolves the element, `bl 0x800f33c0` is run twice with
///   the same `r4`, and `lwz r3,0x4c(r3)` reads the result.
///
/// # Arguments
/// * `this` - the `0x5C7F4`-byte manager; `+0x338C` selects one of its four
///   inline arrays.
/// * `_dropped` - present as `r4` in the C signature, unused by the body.
/// * `key` - forwarded to `0x800F33C0` as `r4`.
///
/// # Returns
/// The record's `+0x4C` word, or `0xFFFFFFFF` when either lookup fails.
///
/// # Side effects
/// Two `0x800F33C0` lookups and one `0x800F32F0` element fetch.
///
/// # Safety
/// `this` must be live and `+0x338C` a valid array index.
///
/// # Confidence
/// high - matches the already-translated [`fn_80772280`], which uses the same
/// `+0x3F08`/`+0x5C7F4` arithmetic; both failure paths return `-1`.
pub unsafe fn fn_80774fa0(this: usize, node: u32, key: u32) -> u32 {
    let element = this + (platform::read_u32(this + 0x338C) as usize) * 0x3F08 + 0x5C7F4;
    let object = abi_call2!(0x800F_32F0, element, node);
    if object == 0 {
        return 0xFFFF_FFFF;
    }
    if abi_call2!(0x800F_33C0, object, key) == 0 {
        return 0xFFFF_FFFF;
    }
    let record = abi_call2!(0x800F_33C0, object, key);
    platform::read_u32(record as usize + 0x4C)
}

/// Tests whether exactly one of the six zone switches is active.
///
/// # Original
/// - Ghidra: `FUN_80775730` at `0x80775730` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80775730_FUN_80775730.c`
///
/// # Arguments
/// * `this` - course object; zone at `+0x338C`.
/// * `_unused` - the incoming `r4` is overwritten before it is read.
/// * `index` - zone-record index passed to `0x800F32F0`.
///
/// # Returns
/// `1` when exactly one of the six queries is non-zero and the area-specific
/// override does not fire, else `0`.
///
/// # Safety
/// `this` must be a live course object and the `0x800F32F0` table live.
///
/// # Confidence
/// high - the six-iteration loop, the `0x3F08`/`0x5C7F4` arithmetic, the
/// area `7` override and the `count == 1` test are literal.
pub unsafe fn fn_80775730(this: usize, _unused: usize, index: usize) -> u32 {
    let base = this + platform::read_i32(this + 0x338C) as usize * 0x3F08 + 0x5C7F4;
    let table = abi_call2!(0x800F_32F0, base, index);
    let mut count = 0u32;
    for i in 0..6usize {
        if abi_call2!(0x800F_33C0, table, i) != 0 {
            count += 1;
        }
    }
    if platform::read_u8(0x8042_A24D) == 7
        && abi_call2!(0x8010_02C0, this, crate::platform::rel(0x8081_7250u32)) == index as u32
    {
        0
    } else if count == 1 {
        1
    } else {
        0
    }
}
