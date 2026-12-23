//! `daTarzanTsuta_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8073f7d0Descriptor, ActUnk8073f7d0Destination, ActUnk8073f7d0Record};
use crate::game::bases::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaTarzanTsuta};
use crate::game::layouts::{DaTarzanTsutaResolved, DaTarzanTsutaScratch, DaTarzanTsutaThis, DaTarzanTsutaTile};
use crate::game::layouts::{DaTarzanTsutaNode, DaTarzanTsutaPad, DaTarzanTsutaPointer};


// ---------------------------------------------------------------------------
// Wave 64: the multi-player marker actor and the `W7_shiroboss_bg` object
// ---------------------------------------------------------------------------
//
// Two adjacent actor classes live in this window:
//
// * `0x80740160..0x80742800` is a marker/effect actor that keeps its four
//   per-player slot records at `+0x394` (16-byte stride: index, active byte,
//   two floats), a list of 0x20-byte effect records at `+0x480` and `+0x514`,
//   the sorted pointer array at `+0x680` and the second pointer array at
//   `+0x714`. The 0x20-byte record format is used by both record arrays and is
//   written by `0x80740E20`: eight halfwords, one word, two floats, an active
//   byte, a slot index and two pad bytes.
// * `0x80742980..0x80743260` is the `0xAA0`-byte course object that loads
//   `g3d/W7_shiroboss_bg_U.brres`. It reuses the base-class fingerprint already
//   documented for [`construct_castle_ludwig_background_806f52b0`] (`+0x524` accessor, `+0x544` model) but adds
//   a four-element `0x5C`-stride controller array at `+0x584` and a
//   four-element `0xE4`-stride array at `+0x6F4`.
//
// All addresses are analysis addresses under synthetic base 0x80600000.

/// Fills the four `+0x430` halfword slots from the active effect records.
///
/// Each 0x20-byte record at `+0x480..+0x680` whose `+0x1C` active byte is set
/// and whose `+0x1D` slot index is 0..3 contributes its leading halfword to
/// `+0x430 + slot * 2`.
///
/// # Original
/// - Ghidra: `FUN_80740160` at `0x80740160` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740160_FUN_80740160.c`
///
/// # Arguments
/// - `actor`: marker actor; slot words `+0x430`, records `+0x480..+0x680`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears four halfwords and then writes up to four of them.
///
/// # Safety
/// `actor` must be live; the record array must hold `0x680 - 0x480` bytes.
///
/// # Confidence
/// high - the four clears, the 0x20 stride, the two guards and the indexed
/// store are literal.
pub unsafe fn fill_tsuta_slots_80740160(actor: usize) {
    for slot in 0..4 {
        platform::write_u16(actor + DaTarzanTsuta::OFFSET_UNK_430 + slot * 2, 0);
    }
    let mut record = actor + DaTarzanTsuta::OFFSET_UNK_480;
    while record < actor + DaTarzanTsuta::OFFSET_UNK_680 {
        // observed: Ghidra reads both bytes as signed `char`.
        let slot = DaTarzanTsutaTile::at(record as usize).unk_1d();
        if DaTarzanTsutaTile::at(record as usize).unk_1c() != 0 && slot >= 0 && (slot as usize) < 4 {
            platform::write_u16(
                actor + slot as usize * 2 + 0x430,
                platform::read_u16(record as usize + ActUnk8073f7d0Record::OFFSET_UNK_0),
            );
        }
        record += 0x20;
    }
}

/// Rebuilds the sorted record pointer array and the interpolated halfwords.
///
/// Calls the five reset helpers (the first takes no argument), collects the
/// active records into `+0x680`, recurses the collect count into `+0x7ED`,
/// sorts and smooths the collected records and finally re-fills the `+0x430`
/// slots.
///
/// # Original
/// - Ghidra: `FUN_807401C0` at `0x807401C0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807401c0_FUN_807401c0.c`
///
/// # Arguments
/// - `actor`: marker actor rebuilt in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls five helpers, then [`collect_active_tsuta_records_80740250`], [`sort_tsuta_records_80740290`],
/// [`smooth_tsuta_halfwords_807402f0`] and [`fill_tsuta_slots_80740160`]; writes `+0x7ED`.
///
/// # Safety
/// `actor` and its record arrays must be live.
///
/// # Confidence
/// high - the call order and the count hand-off are literal; only the
/// argument-less `0x8073FB40` helper keeps an `// unknown:` note.
pub unsafe fn rebuild_tsuta_records_807401c0(actor: usize) {
    // r3 = actor (0x807401D8).
    platform::call1(crate::platform::rel(0x8073_FB40), actor as u32);
    abi_call1!(crate::platform::rel(0x8073_FB90), actor);
    abi_call1!(crate::platform::rel(0x8073_FCC0), actor);
    abi_call1!(crate::platform::rel(0x8073_FCE0), actor);
    abi_call1!(crate::platform::rel(0x8073_FDD0), actor);
    let count = collect_active_tsuta_records_80740250(actor, actor + 0x680);
    DaTarzanTsuta::at(actor).set_unk_7ed(count as u8);
    sort_tsuta_records_80740290(actor + 0x680, count);
    smooth_tsuta_halfwords_807402f0(actor + 0x680, count);
    crate::platform::in_frame(crate::platform::rel(0x8073_FF60u32), || step_tsuta_swing_records_8073ff60(actor));
    fill_tsuta_slots_80740160(actor);
}

/// Collects the active `+0x480` records into a pointer array.
///
/// # Original
/// - Ghidra: `FUN_80740250` at `0x80740250` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740250_FUN_80740250.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x480..+0x680`.
/// - `out`: 16-word array that receives the record addresses.
///
/// # Returns
/// The number of collected records.
///
/// # Side effects
/// Writes up to 16 words at `out`.
///
/// # Safety
/// `out` must have room for one word per record (16).
///
/// # Confidence
/// high - the guard, the store and the 0x20 stride are literal.
pub unsafe fn collect_active_tsuta_records_80740250(actor: usize, out: usize) -> usize {
    let mut count = 0usize;
    let mut record = actor + 0x480;
    while record < actor + 0x680 {
        if DaTarzanTsutaTile::at(record as usize).unk_1c() != 0 {
            platform::write_u32(out + count * 4, record as u32);
            count += 1;
        }
        record += 0x20;
    }
    count
}

/// Sorts the collected records by the float at `+0x14` (bubble sort).
///
/// # Original
/// - Ghidra: `FUN_80740290` at `0x80740290` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740290_FUN_80740290.c`
///
/// # Arguments
/// - `array`: pointer array filled by [`collect_active_tsuta_records_80740250`].
/// - `count`: number of valid entries (0 or 1 returns immediately).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Swaps neighbouring entries; `count - 1` passes over the array.
///
/// # Safety
/// Every pointer in `array[0..count]` must reference a live record.
///
/// # Confidence
/// high - the two nested do-while loops, the float compare at `+0x14` and the
/// swap are literal.
pub unsafe fn sort_tsuta_records_80740290(array: usize, count: usize) {
    if count < 2 {
        return;
    }
    let mut remaining = count - 1;
    let mut pass = 1usize;
    // observed: the C walks a descending pointer from `array + count * 4`.
    let mut cursor = array + count * 4;
    loop {
        let mut walk = count;
        loop {
            walk -= 1;
            let right = platform::read_u32(cursor - 4) as usize;
            let left = platform::read_u32(cursor - 8) as usize;
            if DaTarzanTsutaTile::at(right).unk_14() < DaTarzanTsutaTile::at(left).unk_14() {
                platform::write_u32(cursor - 8, right as u32);
                platform::write_u32(cursor - 4, left as u32);
            }
            cursor -= 4;
            if pass >= walk {
                break;
            }
        }
        pass += 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}

/// Smooths the `+0x02` halfword of consecutive records by their neighbour gap.
///
/// For each collected record the difference of its `+0x02` halfword with the
/// previous and the next record's halfword is scaled down by `1/0x1000` and
/// added to the record's leading halfword.
///
/// # Original
/// - Ghidra: `FUN_807402F0` at `0x807402F0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807402f0_FUN_807402f0.c`
///
/// # Arguments
/// - `array`: pointer array filled by [`collect_active_tsuta_records_80740250`].
/// - `count`: number of valid entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes the leading halfword of every record.
///
/// # Safety
/// Every pointer in `array[0..count]` must reference a live 0x20-byte record.
///
/// # Confidence
/// high - both neighbour deltas, the `>> 12` and the wrapping halfword store
/// are literal.
pub unsafe fn smooth_tsuta_halfwords_807402f0(array: usize, count: usize) {
    for index in 0..count {
        let record = platform::read_u32(array + index * 4) as usize;
        let value = DaTarzanTsutaTile::at(record).unk_2() as i32;
        let mut before = 0i32;
        let mut after = 0i32;
        if index != 0 {
            let previous = platform::read_u32(array + (index - 1) * 4) as usize;
            before =
                ((DaTarzanTsutaTile::at(previous).unk_2() as i32 - value) as i16 as i32) >> 12;
        }
        if index + 1 < count {
            let next = platform::read_u32(array + (index + 1) * 4) as usize;
            after = ((DaTarzanTsutaTile::at(next).unk_2() as i32 - value) as i16 as i32) >> 12;
        }
        let current = platform::read_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0) as i32;
        platform::write_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0, (current + before + after) as u16);
    }
}

/// Advances the `+0x43C` stepper, clamps it and calls the speed integrator.
///
/// # Original
/// - Ghidra: `FUN_807405A0` at `0x807405A0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807405a0_FUN_807405a0.c`
///
/// # Arguments
/// - `actor`: marker actor; stepper `+0x43C`, previous sign `+0x43E`,
///   direction word `+0x442`, rate limits `+0x440`/`+0x444`, clamp `+0x44A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x200` to `+0x440` and `+0x444`, writes the direction word, lets
/// `0x800DF890` rewrite `+0x43C`/`+0x43E`, clamps `+0x43C` and calls
/// `0x80740370`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the stores, the guards and the clamp are literal; `0x800DF890` is
/// the seven-halfword stepper recorded in
/// `work/ghidra/main-gb/export/800df890_FUN_800df890.c`, and the callee
/// `0x80740370` is *not* reconstructed this pass (see the coverage doc), so it
/// stays an address-only call.
pub unsafe fn advance_tsuta_stepper_807405a0(actor: usize) {
    let previous = DaTarzanTsuta::at(actor).unk_43e();
    DaTarzanTsuta::at(actor).set_unk_440(0x200);
    DaTarzanTsuta::at(actor).set_unk_444(0x200);
    let direction = DaTarzanTsuta::at(actor).unk_43c();
    let flag = if previous < 0 {
        (direction < 0) as u16
    } else {
        (direction > 0) as u16
    };
    DaTarzanTsuta::at(actor).set_unk_442(flag);

    // observed: the stepper returns int, the C truncates it to `short`.
    let returned = abi_call1!(0x800D_F890, actor + DaTarzanTsuta::OFFSET_UNK_43C) as u16 as i16;
    let current = DaTarzanTsuta::at(actor).unk_43c();
    let bound = DaTarzanTsuta::at(actor).unk_44a();
    if previous < 1 {
        if returned > -1 && (current as i32) < bound as i32 {
            DaTarzanTsuta::at(actor).set_unk_43c((bound as u16) as i16);
        }
    } else if returned < 1 && -(bound as i32) < current as i32 {
        DaTarzanTsuta::at(actor).set_unk_43c(((-(bound as i32) as i16) as u16) as i16);
    }

    // unknown: 0x80740370 integrates the stepper into the two speed vectors;
    // its export is dominated by paired-single scaffolding (see the coverage
    // doc), so only the call is reproduced here.
    abi_call1!(crate::platform::rel(0x8074_0370), actor);
}

/// Releases one object and optionally returns it to the heap.
///
/// # Original
/// - Ghidra: `FUN_8073F7D0` at `0x8073F7D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f7d0_FUN_8073f7d0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x802B9280` when both guards pass.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guards and the release are literal.
pub unsafe fn free_when_flagged_8073f7d0(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        // observed: the export drops the argument; the object is in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Loads `g3d/tarzantsuta.brres` into the actor's single model holder.
///
/// # Original
/// - Ghidra: `FUN_8073F8E0` at `0x8073F8E0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f8e0_FUN_8073f8e0.c`
///
/// # Arguments
/// * `actor` - object; accessor `+0x39C`, resource `+0x3B8`, model `+0x3BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor, loads the BRRES through `0x800DF180`, binds the
/// `tarzantsuta` pane at priority `0x20`, finalises through `0x80064BF0` and
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane strings, the priority and every call are explicit; the
/// shape is identical to the translated [`load_rot_large`].
pub unsafe fn load_tarzan_tsuta_model_8073f8e0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x39C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_FACCu32), // observed: "tarzantsuta"
        crate::platform::rel(0x8080_FAB4u32)  // observed: "g3d/tarzantsuta.brres"
    );
    DaTarzanTsuta::at(actor).set_unk_3b8(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaTarzanTsuta::OFFSET_UNK_3B8, crate::platform::rel(0x8080_FACCu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3BC,
        model_binding.as_mut_ptr() as u32,
        actor + 0x39C,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3BC);
    abi_call1!(0x8006_90E0, actor + 0x39C);
}

/// Clears both lane bytes of the four lane records.
///
/// # Original
/// - Ghidra: `FUN_8073F990` at `0x8073F990` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f990_FUN_8073f990.c`
///
/// # Arguments
/// * `lanes` - the `0x30`-byte lane array (`0xC` stride, four records).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xFF` to `+0x0A` and `+0x0B` of each record.
///
/// # Safety
/// `lanes..lanes+0x30` must be writable.
///
/// # Confidence
/// high - the `0xC` stride and both `0xFF` stores are literal.
pub unsafe fn reset_tsuta_player_ids_8073f990(lanes: usize) {
    let mut record = lanes;
    while record < lanes + 0x30 {
        DaTarzanTsutaTile::at(record as usize).set_unk_a(0xFF);
        DaTarzanTsutaTile::at(record as usize).set_unk_b(0xFF);
        record += 0xC;
    }
}

/// Shifts the lane id of each lane record one byte forward.
///
/// # Original
/// - Ghidra: `FUN_8073F9B0` at `0x8073F9B0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f9b0_FUN_8073f9b0.c`
///
/// # Arguments
/// * `lanes` - the `0x30`-byte lane array (`0xC` stride, four records).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves `+0x0A` into `+0x0B` and writes `0xFF` into `+0x0A` for each record.
///
/// # Safety
/// `lanes..lanes+0x30` must be writable.
///
/// # Confidence
/// high - the load, the two stores and the stride are literal.
pub unsafe fn save_tsuta_player_ids_8073f9b0(lanes: usize) {
    let end = lanes + 0x30;
    let mut record = lanes;
    while record < end {
        let previous = DaTarzanTsutaTile::at(record as usize).unk_a();
        DaTarzanTsutaTile::at(record as usize).set_unk_a(0xFF);
        DaTarzanTsutaTile::at(record as usize).set_unk_b(previous);
        record += 0xC;
    }
}

/// Fills the lane records from the board actor's player list.
///
/// # Original
/// - Ghidra: `FUN_8073F9E0` at `0x8073F9E0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f9e0_FUN_8073f9e0.c`
///
/// # Arguments
/// * `board` - the board actor; list head `+0x40C`.
/// * `lanes` - the `0x30`-byte lane array filled in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shifts the old lane ids through [`save_tsuta_player_ids_8073f9b0`], then walks the `+0x40C`
/// singly linked list: every live node whose actor reports state `1` at
/// `+0x38C` gets its character id from the actor's vtable slot `+0x6C` and
/// fills `x` (`node + 0x1C`), `y` (`node + 0x24`) and the id from `0x800D2270`.
///
/// # Safety
/// `board` and `lanes` must be live; every list node and actor must be valid.
///
/// # Confidence
/// medium - the list walk, the four stores and the id call are literal; the
/// `+0x38C` state byte meaning and the vtable slot role are inferred.
pub unsafe fn fill_lane_records_8073f9e0(board: usize, lanes: usize) {
    save_tsuta_player_ids_8073f9b0(lanes);
    let mut node = DaTarzanTsuta::at(board).unk_40c() as usize;
    while node != 0 {
        let actor = DaTarzanTsutaNode::at(node).unk_4() as usize;
        if actor != 0 && DActor::at(actor).kind() == 1 {
            // observed: the export drops the receiver; r3 still holds the actor.
            let function = ptr_at(ptr_at(actor + 0x60) + 0x6C);
            let descriptor = abi_call1!(function, actor) as usize;
            let lane = ActUnk8073f7d0Descriptor::at(descriptor).unk_0() as i8;
            if (lane as u32) < 4 {
                let record = lanes + lane as usize * 0xC;
                DaTarzanTsutaTile::at(record as usize).set_unk_a(lane as u8);
                ActUnk8073f7d0Record::at(record as usize).set_unk_0(DaTarzanTsutaNode::at(node).unk_1c());
                DaTarzanTsutaTile::at(record).set_unk_4(f32::from_bits(DaTarzanTsutaNode::at(node).unk_24()));
                let id = abi_call1!(0x800D_2270, node);
                DaTarzanTsutaTile::at(record as usize).set_unk_8((id as u16) as i16);
            }
        }
        node = DaTarzanTsutaNode::at(node).unk_8() as usize;
    }
}

/// Resets the sixteen tile records of the board.
///
/// # Original
/// - Ghidra: `FUN_8073FAA0` at `0x8073FAA0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073faa0_FUN_8073faa0.c`
///
/// # Arguments
/// * `board` - the board actor; tiles `+0x480..+0x680`, stride `0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each tile: `0x800DF860(tile, 0x40, 0x200, 1, 0x200, 0, 0x40, 8, 0x20)`,
/// then `+0x14`/`+0x18` = `0.0`, `+0x1C` = `0` and `+0x1D` = `0xFF`.
///
/// # Safety
/// `board` must be live; the texture/rect setup at `0x800DF860` must accept the
/// nine printed arguments.
///
/// # Confidence
/// medium - the loop, the nine arguments and the four stores are literal; the
/// `GQR0`/`ldexpf` pair in the export is spill noise (qr0 is a plain `f32`
/// pair) and is omitted.
pub unsafe fn reset_tsuta_records_8073faa0(board: usize) {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks.
    let zero = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // observed: 0.0f
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        call_u32x9(
            0x800D_F860,
            tile as u32,
            0x40,
            0x200,
            1,
            0x200,
            0,
            0x40,
            8,
            0x20,
        );
        DaTarzanTsutaTile::at(tile as usize).set_unk_14(zero);
        DaTarzanTsutaTile::at(tile as usize).set_unk_18(zero);
        DaTarzanTsutaTile::at(tile as usize).set_unk_1c(0);
        DaTarzanTsutaTile::at(tile as usize).set_unk_1d((0xFF as u8) as i8);
        tile += 0x20;
    }
}

/// Invalidates the tiles whose lane record no longer matches.
///
/// # Original
/// - Ghidra: `FUN_8073FB40` at `0x8073FB40` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8073fb40_FUN_8073fb40.c`
///
/// # Arguments
/// * `board` - the board actor; lane records `+0x450`, tiles `+0x480..+0x680`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each tile with lane `+0x1D < 4`, clears that byte to `0xFF` when the lane
/// record's id (`+0x45A + lane * 0xC`) no longer matches the tile's lane.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// high - the stride, both bounds and the comparison are literal.
pub unsafe fn clear_stale_record_players_8073fb40(board: usize) {
    let mut tile = board + DaTarzanTsuta::OFFSET_UNK_480;
    while tile < board + DaTarzanTsuta::OFFSET_UNK_680 {
        let lane = DaTarzanTsutaTile::at(tile as usize).unk_1d() as u8;
        if lane < 4 && lane != platform::read_u8(board + DaTarzanTsuta::OFFSET_UNK_45A + lane as usize * 0xC) {
            DaTarzanTsutaTile::at(tile as usize).set_unk_1d((0xFF as u8) as i8);
        }
        tile += 0x20;
    }
}

/// Allocates a free tile for every changed lane record.
///
/// # Original
/// - Ghidra: `FUN_8073FB90` at `0x8073FB90` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fb90_FUN_8073fb90.c`
///
/// # Arguments
/// * `board` - the board actor; lane records `+0x450`, tiles `+0x480..+0x680`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each lane record whose id (`+0x0A`) changed from `+0x0B`, finds the first
/// free tile, marks it occupied with that lane, places it through
/// `0x800DF860` using the record's `+0x08` and a `+0x40`-biased
/// `record[+0x04] * 128.0` coordinate, and seeds `+0x14`/`+0x18` with
/// `record[0]`.
///
/// # Safety
/// `board` must be live and the texture/rect setup must accept the arguments.
///
/// # Confidence
/// medium - the loop, the nine arguments and the four stores are literal; the
/// `GQR0`/`ldexpf` pairs in the export are spill noise and are omitted.
pub unsafe fn allocate_tsuta_records_8073fb90(board: usize) {
    // observed: 0x802DCD70/0x802DCDBC are compiler save/restore thunks.
    let scale = platform::read_f32(crate::platform::rel(0x807C_DFB0)); // observed: 128.0f
    let offset = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // observed: 0.0f
    let mut record = board + 0x450;
    loop {
        let lane = DaTarzanTsutaTile::at(record as usize).unk_a();
        if lane < 4 && lane != DaTarzanTsutaTile::at(record as usize).unk_b() {
            let mut tile = board + 0x480;
            while tile < board + 0x680 {
                if DaTarzanTsutaTile::at(tile as usize).unk_1c() == 0 {
                    DaTarzanTsutaTile::at(tile as usize).set_unk_1c(1);
                    DaTarzanTsutaTile::at(tile as usize).set_unk_1d((lane) as i8);
                    // observed: the C truncates the scaled float twice
                    // (`(int)` then `(short)`), then biases by +/-0x40.
                    let base = ((DaTarzanTsutaTile::at(record as usize).unk_4() * scale) + offset) as i32 as i16;
                    let y = if base < 0 {
                        base.wrapping_sub(0x40)
                    } else {
                        base.wrapping_add(0x40)
                    };
                    call_u32x9(
                        0x800D_F860,
                        tile as u32,
                        0x40,
                        0x200,
                        1,
                        0x200,
                        DaTarzanTsutaTile::at(record as usize).unk_8() as i32 as u32,
                        y as i32 as u32,
                        8,
                        0x20,
                    );
                    let x = ActUnk8073f7d0Record::at(record as usize).unk_0();
                    DaTarzanTsutaTile::at(tile as usize).set_unk_14(f32::from_bits(x));
                    DaTarzanTsutaTile::at(tile as usize).set_unk_18(f32::from_bits(x));
                    break;
                }
                tile += 0x20;
            }
        }
        record += 0xC;
        if record >= board + 0x480 {
            break;
        }
    }
}

/// Copies the live x of every tile into its previous-x slot.
///
/// # Original
/// - Ghidra: `FUN_8073FCC0` at `0x8073FCC0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fcc0_FUN_8073fcc0.c`
///
/// # Arguments
/// * `board` - the board actor; tiles `+0x480..+0x680`, stride `0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `+0x14` into `+0x18` for all sixteen tiles.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// high - the stride, the bounds and the copy are literal.
pub unsafe fn save_previous_record_positions_8073fcc0(board: usize) {
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        DaTarzanTsutaTile::at(tile).set_unk_18(DaTarzanTsutaTile::at(tile as usize).unk_14());
        tile += 0x20;
    }
}

/// Decays each occupied tile toward its lane x and retires expired tiles.
///
/// # Original
/// - Ghidra: `FUN_8073FCE0` at `0x8073FCE0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fce0_FUN_8073fce0.c`
///
/// # Arguments
/// * `board` - the board actor; lane records `+0x450`, tiles `+0x480..+0x680`,
///   retired record `+0x43C..+0x44F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each occupied tile, steps `+0x14` by `2.0` toward the lane record's x
/// (clamped there) for lanes `0..3`; for any other lane, decays by `2.0` and,
/// once it falls below `0.0`, copies the whole `0x14`-byte record into
/// `+0x43C` and clears the occupancy byte `+0x1C`.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// medium - the two clamps and the `0x14`-byte copy are literal; the record
/// role ("last retired tile") is inferred from the copy direction.
pub unsafe fn step_tsuta_records_8073fce0(board: usize) {
    let step = platform::read_f32(crate::platform::rel(0x807C_DFC4)); // observed: 2.0f
    let floor = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // observed: 0.0f
    let mut tile = board + DaTarzanTsuta::OFFSET_UNK_480;
    while tile < board + DaTarzanTsuta::OFFSET_UNK_680 {
        if DaTarzanTsutaTile::at(tile as usize).unk_1c() != 0 {
            let current = DaTarzanTsutaTile::at(tile as usize).unk_14();
            let mut next;
            let lane = DaTarzanTsutaTile::at(tile as usize).unk_1d() as u8;
            if lane < 4 {
                let target = platform::read_f32(board + DaTarzanTsuta::OFFSET_UNK_450 + lane as usize * 0xC);
                if target <= current {
                    next = current - step;
                    if current - step < target {
                        next = target;
                    }
                } else {
                    next = current + step;
                    if target < current + step {
                        next = target;
                    }
                }
            } else {
                next = current - step;
                if next < floor {
                    // observed: the 8 halfwords then the word are a 0x14-byte
                    // record copy into the retired slot.
                    let mut index = 0;
                    while index < 5 {
                        platform::write_u32(
                            board + DaTarzanTsuta::OFFSET_UNK_43C + index * 4,
                            platform::read_u32(tile + index * 4),
                        );
                        index += 1;
                    }
                    DaTarzanTsutaTile::at(tile as usize).set_unk_1c(0);
                }
            }
            DaTarzanTsutaTile::at(tile as usize).set_unk_14(next);
        }
        tile += 0x20;
    }
}

/// Hides the tiles that are occluded by a nearer occupied tile.
///
/// # Original
/// - Ghidra: `FUN_8073FDD0` at `0x8073FDD0` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073fdd0_FUN_8073fdd0.c`
///
/// # Arguments
/// * `board` - the board actor; tiles `+0x480..+0x680`, stride `0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every occupied tile with lane `>= 4`, scans for another occupied tile
/// whose `+0x18` is not greater and whose `+0x14` is not less; the first match
/// marks the tile as hidden, and all collected tiles have `+0x1C` cleared.
///
/// # Safety
/// `board` must be live.
///
/// # Confidence
/// medium - the two comparisons and the clear are literal; the export
/// vectorises the final clear loop into eight-way blocks, which are written
/// here as the equivalent per-tile clear.
pub unsafe fn deactivate_passed_records_8073fdd0(board: usize) {
    let mut hidden = [0usize; 16];
    let mut count = 0usize;
    let mut tile = board + 0x480;
    while tile < board + 0x680 {
        if DaTarzanTsutaTile::at(tile as usize).unk_1c() != 0 && DaTarzanTsutaTile::at(tile as usize).unk_1d() as u8 > 3 {
            let mut other = board + 0x480;
            while other < board + 0x680 {
                if other != tile
                    && DaTarzanTsutaTile::at(other as usize).unk_1c() != 0
                    && DaTarzanTsutaTile::at(other as usize).unk_18() <= DaTarzanTsutaTile::at(tile as usize).unk_18()
                    && DaTarzanTsutaTile::at(tile as usize).unk_14() <= DaTarzanTsutaTile::at(other as usize).unk_14()
                {
                    hidden[count] = tile;
                    count += 1;
                    break;
                }
                other += 0x20;
            }
        }
        tile += 0x20;
    }
    let mut index = 0;
    while index < count {
        platform::write_u8(hidden[index] + 0x1C, 0);
        index += 1;
    }
}

/// Advances the two ring buffers of the per-frame trail builder.
///
/// For each pointer in `this+0x680..+0x680+4*(u8)(this+0x7ED)` the body consumes
/// the entry's `+0x14` budget in 8.0 steps, appending the entry's `+0x02` angle
/// through `0x8015F4F0`, then mirror-fills the unused halfwords.
///
/// # Original
/// - Ghidra: `FUN_80740370` at `0x80740370` (552 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740370_FUN_80740370.c`
///
/// # Arguments
/// * `this` - actor: entry array `+0x680`, entry count `+0x7ED`, scratch angle
///   `+0x43E`, two 64-halfword rings `+0x74C`/`+0x76C`, write cursor `+0x7EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both rings and the cursor, and calls `0x8015F4F0` per appended angle.
///
/// # Safety
/// Every pointer in the entry array must be readable.
///
/// # Confidence
/// medium - the ring publish and the `-2`-stride mirror fill are transcribed
/// literally from the bytes; the two buffers have no visible element type.
pub unsafe fn advance_trail_buffers_80740370(this: usize) {
    // unknown: two 64-halfword ring buffers at +0x74C/+0x76C plus a u8 write
    // cursor at +0x7EC (masked with 0x3F); the element type is not visible.
    let mut angle = crate::platform::GuestLocal::new( DaTarzanTsuta::at(this).unk_43e());
    let mut scratch = this;
    let mut budget_base = platform::read_f32(crate::platform::rel(0x807C_DFC0)); // 0.0
    let step = platform::read_f32(crate::platform::rel(0x807C_DFD0)); // 8.0
    let mut slot = 0usize;

    let mut entry = 0usize;
    while entry < DaTarzanTsuta::at(this).unk_7ed() as usize {
        let pointer = platform::read_u32(this + DaTarzanTsuta::OFFSET_UNK_680 + entry * 4) as usize;
        let entry_angle = DaTarzanTsutaPointer::at(pointer).unk_2();
        let budget = DaTarzanTsutaPointer::at(pointer).unk_14();
        while budget_base <= budget && slot != 16 {
            *angle = DaTarzanTsutaScratch::at(scratch as usize).unk_74c();
            abi_call3!(
                0x8015_F4F0,
                ((angle.as_mut_ptr() as *mut i16)) as u32,
                entry_angle as u32,
                0x200
            );
            budget_base += step;
            DaTarzanTsutaScratch::at(scratch as usize).set_unk_74c((*angle as u16) as i16);
            scratch += 2;
            slot += 1;
        }
        entry += 1;
    }

    let mut cursor = DaTarzanTsuta::at(this).unk_7ec().wrapping_add(1);
    DaTarzanTsuta::at(this).set_unk_7ec(cursor);
    let index = (cursor & 0x3F) as usize;
    platform::write_u16(this + DaTarzanTsuta::OFFSET_UNK_76C + index * 2, *angle as u16);
    cursor &= 0x3F;

    if slot < 16 {
        let mut remaining = 16 - slot;
        let mut destination = this + DaTarzanTsuta::OFFSET_UNK_74C + slot * 2;
        let mut source = (cursor as u32).wrapping_sub(1);

        let mut blocks = remaining >> 3;
        while blocks != 0 {
            let mut copy = 0;
            while copy < 8 {
                source = source.wrapping_sub(2) & 0x3F;
                let value = platform::read_u16(this + DaTarzanTsuta::OFFSET_UNK_76C + source as usize * 2);
                ActUnk8073f7d0Destination::at(destination).set_unk_0(value);
                destination += 2;
                copy += 1;
            }
            blocks -= 1;
        }
        remaining &= 7;
        while remaining != 0 {
            source = source.wrapping_sub(2) & 0x3F;
            let value = platform::read_u16(this + DaTarzanTsuta::OFFSET_UNK_76C + source as usize * 2);
            ActUnk8073f7d0Destination::at(destination).set_unk_0(value);
            destination += 2;
            remaining -= 1;
        }
    }
}

/// Steps the four `0x20`-byte marker records' horizontal bounds.
///
/// Each record at `this + 0x480 + i * 0x20` (`i < 4`) whose `+0x1C` active byte
/// is set has its `+0x04`/`+0x08` limit halved-word fields set to `0x200`, its
/// `+0x06` field set to `1`, and - when the signed `+0x1D` slot index is `0..3`
/// and that pad's `+0x14` word has bit `0x8` or bit `0x4` set - its signed
/// `+0x00` position nudged by `8` toward the centre or its `+0x06` field set to
/// `4`. The `+0x00` position is then clamped against `+0x0E` using the sign of
/// `+0x02` and the result of `0x800DF890(record)`.
///
/// # Original
/// - Ghidra: `FUN_8073ff60` at `0x8073_FF60` (508 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ff60_FUN_8073ff60.c`
///
/// # Arguments
/// * `this` - marker actor; four `0x20`-byte records at `+0x480..+0x680`, each
///   `(s16 x, s16 y, u16 0x200, u16 mode, u16 0x200, ..., s16 limit at +0x0E,
///   u8 active at +0x1C, i8 slot at +0x1D)`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes several halfwords per active record and calls `0x800DF890` with each
/// active record.
///
/// # Safety
/// `this + 0x480..+0x680` must be the live record array and `[0x80429F50]` must
/// hold the pad table.
///
/// # Confidence
/// high - Ghidra types the entry as `void` because `0x802DCD68` is a
/// `_savegpr` thunk that preserves the incoming `r3`; the raw words read
/// `r3 + 0x480` immediately, matching the `step_tsuta_swing_records_8073ff60(actor)` call in
/// [`rebuild_tsuta_records_807401c0`]. The two `ldexpf` guards and the `psq_l`/`psq_st` pair are
/// the GQR0 compiler noise already established for this REL. Ghidra prints the
/// short-to-float idiom as `CONCAT44(0x43300000, x) - 2^52`; the raw `fsubs`
/// pair only feeds the `<= 0` / `>= 0` tests, so the body compares the signed
/// halfwords directly. `0x807CDFC0` is `0.0` and the magic at `0x807CDFC8` is
/// `0x43300000` (`2^52`).
pub unsafe fn step_tsuta_swing_records_8073ff60(this: usize) {
    let mut record = this + 0x480;
    while record < this + 0x680 {
        if DaTarzanTsutaTile::at(record as usize).unk_1c() != 0 {
            platform::write_u16(record + DaTarzanTsutaTile::OFFSET_UNK_4, 0x200);
            DaTarzanTsutaTile::at(record as usize).set_unk_8(0x200);
            platform::write_u16(record + DaTarzanTsutaTile::OFFSET_UNK_4 + 0x2, 1);

            // observed: `lbz` + `extsb` then an unsigned compare against 4.
            let kind = DaTarzanTsutaTile::at(record as usize).unk_1d();
            if kind >= 0 && kind < 4 {
                let pads = platform::read_u32(0x8042_9F50) as usize;
                let pad = platform::read_u32(pads + kind as usize * 4 + 4) as usize;
                let flags = DaTarzanTsutaPad::at(pad).unk_14();
                if (flags & 0x8) != 0 {
                    let x = platform::read_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0) as i16;
                    if x <= 0 {
                        if (DaTarzanTsutaTile::at(record as usize).unk_2()) > 0 {
                            platform::write_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0, (x - 8) as u16);
                        }
                    } else {
                        platform::write_u16(record + DaTarzanTsutaTile::OFFSET_UNK_4 + 0x2, 4);
                    }
                } else if (flags & 0x4) != 0 {
                    let x = platform::read_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0) as i16;
                    if x < 0 {
                        platform::write_u16(record + DaTarzanTsutaTile::OFFSET_UNK_4 + 0x2, 4);
                    } else if (DaTarzanTsutaTile::at(record as usize).unk_2()) < 0 {
                        platform::write_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0, (x + 8) as u16);
                    }
                }
            }

            let y = DaTarzanTsutaTile::at(record as usize).unk_2();
            if y < 0 {
                if (platform::read_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0) as i16) >= 0 {
                    platform::write_u16(record + DaTarzanTsutaTile::OFFSET_UNK_4 + 0x2, 0);
                }
            } else if (platform::read_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0) as i16) <= 0 {
                platform::write_u16(record + DaTarzanTsutaTile::OFFSET_UNK_4 + 0x2, 0);
            }

            let clamp = abi_call1!(0x800D_F890, record) as u16 as i16;
            let limit = DaTarzanTsutaTile::at(record as usize).unk_e();
            if y <= 0 {
                if clamp >= 0 && (platform::read_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0) as i16) < limit {
                    platform::write_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0, limit as u16);
                }
            } else if clamp <= 0 && -(limit as i32) < platform::read_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0) as i16 as i32 {
                platform::write_u16(record + ActUnk8073f7d0Record::OFFSET_UNK_0, (-(limit as i32)) as u16);
            }
        }
        record += 0x20;
    }
}

/// Measures one `nodeNN` clip step and folds it into the caller's transform.
///
/// Resolves the node-name blob through `0x8023B300(key)` and its `+0x8`
/// offset, then scans the sixteen `node01..node16` names at `0x807CDF28`
/// against the halfword table at `blob + 0x74C`. The first matching name yields
/// that entry minus its predecessor (the initial predecessor is `0`), which is
/// copied into the transform at `*out` through `0x80064AF0`'s angle slot
/// `0x8016EEF0`.
///
/// # Original
/// - Ghidra: `FUN_8073f810` at `0x8073F810` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f810_FUN_8073f810.c`
///
/// # Arguments
/// * `this` - holder whose `+0x4` word points at the halfword table block.
/// * `_unused` - `r4` in the export; never read.
/// * `out` - word holding the transform that receives the angle delta.
/// * `key` - resource handle forwarded to `0x8023B300`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `*out` into an `0x50`-byte stack transform, sets one angle and copies
/// it back.
///
/// # Safety
/// `this + 4` must point at a block with a sixteen-halfword table at `+0x74C`;
/// `out` must be a live transform word.
///
/// # Confidence
/// medium - the scan, the `lha` table read, the `sth` delta and both
/// `0x801C0500(src, dst)` copies are literal; the `0x802DCD68` call is
/// `_savegpr_25` (r3 survives), and `0x80064AF0`'s angle slot is the same call
/// site as [`light_water_rebuild_raised_transform`].
pub unsafe fn rotate_tsuta_node_8073f810(this: usize, _unused: u32, out: *mut u32, key: u32) {
    let base = DaTarzanTsutaThis::at(this).unk_4() as usize;
    let resolved = abi_call1!(0x8023_B300, key) as usize;
    let offset = DaTarzanTsutaResolved::at(resolved).unk_8();

    let mut previous = 0i16;
    let mut matched = None;
    for index in 0..16usize {
        let entry = platform::read_u16(base + DaTarzanTsuta::OFFSET_UNK_74C + index * 2) as i16;
        let name = if offset == 0 {
            0
        } else {
            resolved + offset as usize
        };
        let wanted = platform::read_u32(crate::platform::rel(0x807C_DF28) + index * 4) as usize;
        if abi_call2!(0x802E_1AB4, name as u32, wanted as u32) == 0 {
            matched = Some(entry.wrapping_sub(previous));
            break;
        }
        previous = entry;
    }

    if let Some(delta) = matched {
        let mut transform = crate::platform::GuestLocal::new( [0u32; 20]); // observed: 0x50-byte stack transform
        let target = platform::read_u32(out as usize);
        abi_call2!(0x801C_0500, target, transform.as_mut_ptr() as u32);
        let mut angle = crate::platform::GuestLocal::new( delta);
        abi_call2!(
            0x8016_EEF0,
            transform.as_mut_ptr() as u32,
            (angle.as_mut_ptr() as *mut i16) as u32
        );
        abi_call2!(0x801C_0500, transform.as_mut_ptr() as u32, target);
    }
}
