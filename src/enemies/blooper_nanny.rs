//! `daEnBaramakiGesso_c`: 22 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, BaramakiCannon, BaramakiRecordTable, BaramakiSpawnRecord, BaramakiTiming, BlooperNannyObject, BlooperNannyTarget, DBaseActor, DaEnBaramakiGesso};

/// daEnBaramakiGesso_c::StateID_Attack (states.txt).
const STATE_BARAMAKI_GESSO_ATTACK: usize = 0x80B6_E8F4;
/// Class vtable written at +0x60 by the 0x1168-byte constructor, after the sub-objects are built.
const VT_BARAMAKI_GESSO: usize = 0x80B3_3B18;
/// Vtable of the +0x584 holder.
const VT_HOLDER: usize = 0x80B3_30E0;
/// Data object returned by get_data_baramaki_gesso_extra_80a06f90 as the extra state word. Not a state.
const DATA_BARAMAKI_GESSO_EXTRA: usize = 0x80B7_238C;
/// Multiplier that turns a u16 angle into the circle phase used by the placement step (baramaki_gesso_place_occupants_80a06560).
const PHASE_PER_ANGLE: usize = 0x80B2_AA9C;
/// The 16.0 radius of the placement circle (baramaki_gesso_place_occupants_80a06560).
const CIRCLE_RADIUS: usize = 0x80B2_AA98;
/// The 0.125 rate and dead-band of the placement step (baramaki_gesso_place_occupants_80a06560).
const PLACEMENT_RATE: usize = 0x80B2_AAA0;
/// Initial value of the +0x1154 and +0x1158 step limits (da_en_baramaki_gesso_initialize_state_attack).
const STEP_LIMIT_INIT: usize = 0x80B2_AAA8;
/// Per-slot i16 angle offsets added to the base angle (baramaki_gesso_place_occupants_80a06560).
const SLOT_ANGLE_TABLE: usize = 0x80B2_AA90;
/// First float argument of the 0x80A61A80 call in da_en_baramaki_gesso_initialize_state_attack.
const CLIP_ARG_FIRST: usize = 0x80B2_D384;
/// Second float argument of the 0x80A61A80 call in da_en_baramaki_gesso_initialize_state_attack.
const CLIP_ARG_SECOND: usize = 0x80B2_D380;
/// Module data at `0x80B7_2490`.
const TOKEN_80B72490: u32 = 0x80B7_2490;
/// Module data at `0x80B2_AA84`.
const F32_80B2AA84: usize = 0x80B2_AA84;
/// Module data at `0x8032_9958`.
const VTABLE_80329958: u32 = 0x8032_9958;


/// Binds the `3` entry clip and seeds the `+0x115C` state block of the
/// `0x80A06760` actor.
///
/// # Original
/// - Ghidra: `FUN_80a06b00` at `0x80A06B00` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06b00_FUN_80a06b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5AC` is converted to the `+0x115E` halfword and
///   `+0x115C`/`+0x1162`/`+0x1154`/`+0x1158` are the state words.
///
/// # Side effects
/// Calls `0x80A61A80(0.0, 1.0, this, 3, 1)` and writes five fields.
///
/// # Safety
/// The actor must be a live `0x80A61A80` receiver.
///
/// # Confidence
/// high - the `fctiwz` + `slwi 8` conversion, the `0xFFFF` store and the four
/// constants are literal.
pub unsafe fn da_en_baramaki_gesso_initialize_state_attack(this: usize) {
    let gesso = DaEnBaramakiGesso::at(this);
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || gesso_set_clip_by_index_with_frame_and_rate_80a61a80(
        read_f32(crate::platform::rel(CLIP_ARG_FIRST)) as f64,
        read_f32(crate::platform::rel(CLIP_ARG_SECOND)) as f64,
        this,
        3,
        1,
    ));

    gesso.set_countdown(0xFFFFu16 as i16);
    gesso.set_placement_mode(0);
    // 0x80A06B40 `fctiwz` then `slwi r0,r3,8`.
    let shifted = (gesso.base_angle_source() as i32) << 8;
    gesso.set_base_angle((shifted) as i16);
    gesso.set_step_limit_x(read_f32(crate::platform::rel(STEP_LIMIT_INIT)));
    gesso.set_step_limit_y(read_f32(crate::platform::rel(STEP_LIMIT_INIT)));
}


/// Registers the single `daEnBaramakiGesso_c` state.
///
/// The export truncates the name symbol to `..._StateID_At`; only that prefix
/// is visible, so the state is described by address rather than by an invented
/// full name. The registration carries an extra word built by
/// [`EXTRA_BARAMAKI_GESSO`] (`0x80B7238C`).
///
/// # Original
/// - Ghidra: `FUN_80a06da0` at `0x80A06DA0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06da0_FUN_80a06da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and one link node, then pushes them.
///
/// # Safety
/// Writable BSS/data; the parameter block must be readable.
///
/// # Confidence
/// high - the descriptor stores are explicit; the name is truncated.
pub unsafe fn register_baramaki_gesso_states() {
    register_state(
        crate::platform::rel(0x80B6_E8E8),
        crate::platform::rel(STATE_BARAMAKI_GESSO_ATTACK),
        crate::platform::rel(0x80B3_3E0C),
        crate::platform::rel(0x80B3_3E30),
        crate::platform::rel(0x80B3_3DE8),
        crate::platform::rel(CB_BARAMAKI_GESSO),
        Some(call0_ret_u32(crate::platform::rel(EXTRA_BARAMAKI_GESSO))),
    );
}

// ===========================================================================
// 6.13 Second-pass actor constructors
// ===========================================================================

/// Allocates and constructs one `daEnBaramakiGesso_c` actor (size `0x1168`).
///
/// Observed layout:
///
/// | offset | contents |
/// |---|---|
/// | `+0x060` | class vtable `0x80B48348`, later `0x80B33B18` |
/// | `+0x524` | actor sub-object (`0x80069020`) |
/// | `+0x540` | zero word |
/// | `+0x544` | embedded list (`0x80169CD0`) |
/// | `+0x584` | holder vtable `0x80B330E0` |
/// | `+0x5BC` | helper vtable `0x80329958` |
/// | `+0x6D0..+0x6E0` | two zero words, two zero bytes, two zero words |
/// | `+0x732` | zero byte |
/// | `+0x738..+0x748` | four zero words, then a self-pointer |
/// | `+0x74C` | fixed container: ctor `0x80A05F30`, dtor `0x80A05F40`, 0x14-byte elements, 0x80 slots |
/// | `+0x1151` | zero byte |
/// | `+0x115C` | `0xFFFF` |
/// | `+0x1160..+0x1162` | `0`, `0`, `1` |
///
/// # Original
/// - Ghidra: `FUN_80a05cc0` at `0x80A05CC0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05cc0_FUN_80a05cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors and one container
/// constructor.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; `0x80A05F30` is passed as a
/// raw constructor word and must be valid in the original image.
///
/// # Confidence
/// high - allocation size, vtable stores and field offsets are explicit; the
/// class label comes from the `daEnBaramakiGesso_c_classInit` symbol.
pub unsafe fn alloc_buku_actor() -> usize {
    let base = call1(F_BASE_NW, 0x1168) as usize;
    let base_gesso = DaEnBaramakiGesso::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(0x80B4_8348));
        call1(D_HEAP_ALLOCATOR_CT, base_gesso.sub_object_addr());
        base_gesso.set_unk_540(0);
        call1(MDL_CT, base_gesso.sub_list_addr());
        call1(FANM_CT, base_gesso.holder_addr());
        platform::write_u32(base_gesso.holder_addr() as usize, crate::platform::rel(VT_HOLDER as u32));
        call1(EFFECT_CT, base_gesso.helper_addr());
        platform::write_u32(base_gesso.helper_addr() as usize, 0x8032_9958);
        base_gesso.set_unk_6d0(0);
        base_gesso.set_unk_6d4(0);
        base_gesso.set_unk_6d8(0);
        base_gesso.set_unk_6d9(0);
        base_gesso.set_unk_6dc(0);
        base_gesso.set_unk_6e0(0);
        base_gesso.set_unk_732(0);
        platform::write_u32(base + VPTR, crate::platform::rel(VT_BARAMAKI_GESSO as u32));
        base_gesso.set_self_ref(base as u32);
        base_gesso.set_occupant_0(0);
        base_gesso.set_occupant_1(0);
        base_gesso.set_occupant_2(0);
        base_gesso.set_occupant_3(0);
        call5(
            CONSTRUCT_ARRAY,
            base_gesso.record_table_addr(),
            crate::platform::rel(0x80A0_5F30), // observed: record constructor word
            crate::platform::rel(0x80A0_5F40), // observed: record destructor
            0x14,
            0x80,
        );
        base_gesso.set_unk_1151(0);
        base_gesso.set_countdown(0xFFFFu16 as i16);
        base_gesso.set_unk_1160(0);
        base_gesso.set_unk_1161(0);
        base_gesso.set_placement_mode(1);
    }
    base
}

/// Fills a 128-entry table of `0x14`-byte records from one sample, then seeds
/// the five-byte selection area at `+0xA00`.
///
/// Every record receives the same three words and three halfwords:
/// `+0x00..+0x08` from `sample + 0x00..+0x08`, `+0x0C..+0x10` from
/// `timing + 0x00..+0x04`. After the table, bytes `+0xA00..+0xA04` are set to
/// `0, 0x0C, 0x18, 0x24, 0x30` (increment `0x0C`) and `+0xA05` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a05f80` at `0x80A05F80` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05f80_FUN_80a05f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `table` Ã¢-- writable record table (at least `0xA06` bytes).
/// * `sample` Ã¢-- three-word pose/vector source.
/// * `timing` Ã¢-- three-halfword timing source.
///
/// # Side effects
/// Writes the whole record table and the selection area.
///
/// # Safety
/// `table` must cover `+0xA06`; `sample`/`timing` must be readable.
///
/// # Confidence
/// high - loop bounds, record layout and seed values are explicit.
pub unsafe fn baramaki_fill_record_table_from_sample_80a05f80(table: usize, sample: usize, timing: usize) {
    let records = BaramakiRecordTable::at(table);
    let sample_rec = BaramakiSpawnRecord::at(sample);
    let timing_view = BaramakiTiming::at(timing);
    let word0 = platform::read_u32(sample);
    let word1 = sample_rec.unk_4().to_bits();
    let word2 = sample_rec.unk_8().to_bits();
    let half0 = platform::read_u16(timing);
    let half1 = timing_view.unk_2();
    let half2 = timing_view.unk_4();

    // observed: 0x280 word-pointers in steps of five words = 128 records.
    let mut offset = 0usize;
    while offset < 0xA00 {
        crate::game::layouts::BaramakiRecordTable::at(table).set_item_0_by1(offset as usize, word0);
        crate::game::layouts::BaramakiRecordTable::at(table).set_unk_4_at_by1(offset as usize, word1);
        crate::game::layouts::BaramakiRecordTable::at(table).set_unk_8_at_by1(offset as usize, word2);
        crate::game::layouts::BaramakiRecordTable::at(table).set_unk_c_at_by1_u16(offset as usize, half0);
        crate::game::layouts::BaramakiRecordTable::at(table).set_unk_e_at_by1_u16(offset as usize, half1);
        crate::game::layouts::BaramakiRecordTable::at(table).set_unk_10_at_by1_u16(offset as usize, half2);
        offset += 0x14;
    }

    let mut cursor = 0xA00;
    let mut seed: u8 = 0;
    while cursor < 0xA05 {
        platform::write_u8(table + cursor, seed);
        seed = seed.wrapping_add(0x0C);
        cursor += 1;
    }
    records.set_record_head(0);
}

/// Appends one `0x14`-byte record at the rotating index in `+0xA05`.
///
/// The counter at `+0xA05` is incremented first; the low seven bits index the
/// 128-entry record table. The six source fields are copied in the same order
/// as [`baramaki_fill_record_table_from_sample_80a05f80`] (three words then three halfwords).
///
/// # Original
/// - Ghidra: `FUN_80a06030` at `0x80A06030` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06030_FUN_80a06030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `table` Ã¢-- record table with its counter at `+0xA05`.
/// * `sample` Ã¢-- six-field source record.
///
/// # Side effects
/// Writes the counter and one record.
///
/// # Safety
/// Both addresses must be writable/readable as described; the source may alias
/// the destination, so the observed read/write order is preserved.
///
/// # Confidence
/// high - index mask, stride and field order are explicit.
pub unsafe fn baramaki_append_record_rotating_80a06030(table: usize, sample: usize) {
    let records = BaramakiRecordTable::at(table);
    let sample_rec = BaramakiSpawnRecord::at(sample);
    let first = platform::read_u32(sample);
    let counter = records.record_head().wrapping_add(1);
    records.set_record_head(counter);

    let second = sample_rec.unk_4().to_bits();
    let index = ((counter & 0x7F) as usize) * 0x14;
    let third = sample_rec.unk_8().to_bits();
    let half0 = sample_rec.unk_c();
    let half1 = sample_rec.unk_e();

    let dst = table + index;
    platform::write_u32(dst, first);
    let half2 = sample_rec.unk_10();
    platform::write_u32(dst + BaramakiRecordTable::OFFSET_UNK_4, second);
    platform::write_u32(dst + BaramakiRecordTable::OFFSET_UNK_8, third);
    platform::write_u16(dst + BaramakiRecordTable::OFFSET_UNK_C, half0);
    platform::write_u16(dst + BaramakiRecordTable::OFFSET_UNK_E, half1);
    platform::write_u16(dst + BaramakiRecordTable::OFFSET_UNK_10, half2);
}

/// Ages the four selection counters at `+0xA01..+0xA04` toward staggered
/// limits.
///
/// The age at `+0xA06` is incremented and saturates at `0x80`. For each of
/// the four bytes, if the byte is below the age it is incremented, clamped to
/// the per-slot limit `0x24, 0x3C, 0x54, 0x6C`.
///
/// # Original
/// - Ghidra: `FUN_80a06080` at `0x80A06080` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06080_FUN_80a06080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `table` Ã¢-- structure with the age byte at `+0xA06`.
///
/// # Side effects
/// Writes up to five bytes.
///
/// # Safety
/// `table` must cover `+0xA07`.
///
/// # Confidence
/// high - the loop and the four staggered limits are explicit.
pub unsafe fn baramaki_grow_record_lags_80a06080(table: usize) {
    let records = BaramakiRecordTable::at(table);
    let mut age = records.record_age();
    if age < 0x80 {
        age += 1;
        records.set_record_age(age);
    }

    // observed: a bottom-tested loop (`cmpl r6,r0` / `blt`) on 32-bit
    // addresses, so it runs once even when `+0xA05` wraps below `+0xA01`.
    let mut cursor = records.unk_a01_addr();
    let end = (table as u32).wrapping_add(BaramakiRecordTable::OFFSET_RECORD_HEAD as u32);
    let mut limit: u32 = 0x24;
    loop {
        let value = platform::read_u8(cursor as usize);
        if (value as u32) < (age as u32) {
            let next = (value as u32 + 1).min(limit);
            platform::write_u8(cursor as usize, next as u8);
        }
        cursor = cursor.wrapping_add(1);
        limit = limit.wrapping_add(0x18);
        if cursor >= end {
            break;
        }
    }
}

/// Moves the four selection counters at `+0xA01..+0xA04` toward their
/// per-slot targets `0x12, 0x1E, 0x2A, 0x36` by one step.
///
/// A counter below its target is incremented; a counter above it is
/// decremented; a counter exactly equal is left alone. This is the
/// "settle toward target" counterpart of [`baramaki_grow_record_lags_80a06080`].
///
/// # Original
/// - Ghidra: `FUN_80a060e0` at `0x80A060E0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a060e0_FUN_80a060e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `table` Ã¢-- structure whose four counters start at `+0xA01`.
///
/// # Side effects
/// Writes up to four bytes.
///
/// # Safety
/// `table` must cover `+0xA05`.
///
/// # Confidence
/// high - the signed comparison and staggered targets are explicit.
pub unsafe fn baramaki_settle_record_lags_toward_targets_80a060e0(table: usize) {
    let records = BaramakiRecordTable::at(table);
    let mut cursor = records.unk_a01_addr() as usize;
    let mut target: i32 = 0x12;
    while cursor < table + BaramakiRecordTable::OFFSET_RECORD_HEAD {
        let value = platform::read_u8(cursor);
        let delta = value as i32 - target;
        if delta < 1 {
            if delta < 0 {
                platform::write_u8(cursor, value.wrapping_add(1));
            }
        } else {
            platform::write_u8(cursor, value.wrapping_sub(1));
        }
        cursor += 1;
        target += 0x0C;
    }
}

/// Copies the record selected by the difference of two index bytes.
///
/// The index is `(byte[table+0xA05] - byte[table + index + 0xA00]) & 0x7F`,
/// multiplied by the `0x14` record stride. Six fields are copied to `out`:
/// three words, then three halfwords. `index` selects one of the four
/// selection bytes `+0xA00..+0xA03`.
///
/// # Original
/// - Ghidra: `FUN_80a06130` at `0x80A06130` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06130_FUN_80a06130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `out` Ã¢-- six-field destination (0x14 bytes readable/writable).
/// * `table` Ã¢-- record table.
/// * `index` Ã¢-- selection-byte index, observed 0..3.
///
/// # Side effects
/// Writes six fields to `out`; no table writes.
///
/// # Safety
/// `table` must cover the computed record; `index` must stay within the four
/// selection bytes, and `out` must be writable.
///
/// # Confidence
/// high - the masked subtraction and field layout are explicit.
pub unsafe fn baramaki_copy_record_by_slot_index_80a06130(out: usize, table: usize, index: usize) {
    let out_rec = BaramakiSpawnRecord::at(out);
    let records = BaramakiRecordTable::at(table);
    let head = records.record_head();
    let slot = crate::game::layouts::BaramakiRecordTable::at(table).unk_a00_at_u8(index);
    let record = (((head.wrapping_sub(slot)) & 0x7F) as usize) * 0x14;
    let src = table + record;

    platform::write_u32(out, platform::read_u32(src));
    out_rec.set_unk_4(f32::from_bits(platform::read_u32(src + BaramakiRecordTable::OFFSET_UNK_4)));
    out_rec.set_unk_8(f32::from_bits(platform::read_u32(src + BaramakiRecordTable::OFFSET_UNK_8)));
    out_rec.set_unk_c(platform::read_u16(src + BaramakiRecordTable::OFFSET_UNK_C));
    out_rec.set_unk_e(platform::read_u16(src + BaramakiRecordTable::OFFSET_UNK_E));
    out_rec.set_unk_10(platform::read_u16(src + BaramakiRecordTable::OFFSET_UNK_10));
}

/// Counts up to four live slots of a chain, returning `-1` when all four are
/// live.
///
/// For each of up to four words: stop and return the current count when the
/// word is zero; call `0x80162D00` (no printed arguments) and stop when it
/// returns zero; stop when the returned object's byte `+0x5BC` is zero.
/// Otherwise advance one word and count. If four slots all survive, return
/// `0xFFFFFFFF`.
///
/// # Original
/// - Ghidra: `FUN_80a06190` at `0x80A06190` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06190_FUN_80a06190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `slots` Ã¢-- four-word array of candidate handles.
///
/// # Returns
/// Number of live slots (0..3), or `0xFFFFFFFF` when all four are live.
///
/// # Side effects
/// Calls `0x80162D00` once per live candidate.
///
/// # Safety
/// `slots` must cover four words. The callee's real argument list is not
/// visible; the original leaves its receiver in `r3` and is called with no
/// explicit arguments here.
///
/// # Confidence
/// medium - the loop and checks are explicit; the callee's identity and input
/// are unknown.
pub unsafe fn baramaki_find_first_free_slot_80a06190(slots: usize) -> u32 {
    let mut cursor = slots;
    let mut count: u32 = 0;
    while count < 4 {
        if platform::read_u32(cursor) == 0 {
            return count;
        }
        // unknown: no arguments are printed at this call site; the callee is
        // treated as a parameterless query returning an object pointer.
        let object = call1(F_MANAGER_SEARCH_BASE_BY_ID, platform::read_u32(cursor)) as usize;
        let object_obj = BlooperNannyObject::at(object as usize);
        if object == 0 {
            return count;
        }
        if object_obj.unk_5bc() == 0 {
            return count;
        }
        count += 1;
        cursor += 4;
    }
    0xFFFF_FFFF
}

// ---------------------------------------------------------------------------
// 13b. `daEnBaramakiGesso_c` fire-cannon helpers
// (`0x80A06F30..0x80A07BA0`).
//
// The constructor at `0x80A07280` allocates `0x998` bytes and installs two
// helper objects with vtable `0x80329958` at `+0x744` and `+0x86C`. The
// functions below bind the `fire_cannon` model into the first helper and use
// the second for the burner effect.
// ---------------------------------------------------------------------------

/// `daEnBaramakiGesso_c` state callback.
///
/// Calls `0x8015F800(state, 0)` and, when `mode` is positive, `0x802B9280`.
/// This is the callback installed by [`register_baramaki_gesso_states`].
///
/// # Original
/// - Ghidra: `FUN_80a06f30` at `0x80A06F30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06f30_FUN_80a06f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard and both calls are explicit.
pub unsafe fn s_f_state_virtual_id_da_en_baramaki_gesso_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the extra state word for `daEnBaramakiGesso_c`.
///
/// The state table at `0x80A06DA0` passes this function as its extra callback;
/// the returned address is `0x80B7238C`, a data object rather than a state.
///
/// # Original
/// - Ghidra: `FUN_80a06f90` at `0x80A06F90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06f90_FUN_80a06f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80B7238C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_data_baramaki_gesso_extra_80a06f90() -> usize {
    crate::platform::rel(DATA_BARAMAKI_GESSO_EXTRA)
}

// --- 0x80A00000 bucket rows -------------------------------------------------

/// Signed countdown at `+0x115C` that clamps to zero instead of going negative.
///
/// # Original
/// - Ghidra: `FUN_80a06480` at `0x80A06480` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06480_FUN_80a06480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x115C` is the `s16` timer.
///
/// # Side effects
/// Returns when the timer is already negative; otherwise decrements it and
/// clamps to `0` once it passes `-1`.
///
/// # Safety
/// `this` must point at a writable actor.
///
/// # Confidence
/// high - the `s16` load, the two early returns and the clamp are literal.
pub unsafe fn baramaki_gesso_step_countdown_clamp_zero_80a06480(this: usize) {
    let gesso = DaEnBaramakiGesso::at(this);
    let value = gesso.countdown();
    if value < 0 {
        return;
    }
    let left = value.wrapping_sub(1);
    gesso.set_countdown((left) as i16);
    if left >= 0 {
        return;
    }
    gesso.set_countdown(0);
}

/// Walks the `+0x30` owner chain until the owner's vtable slot 3 answers
/// non-zero, and returns the node that owns it.
///
/// # Original
/// - Ghidra: `FUN_80a07080` at `0x80A07080` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07080_FUN_80a07080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the first node; each node stores the next owner word at `+0x30`.
///
/// # Returns
/// The node whose `+0x30` owner answered non-zero, or whatever the chain ends
/// on.
///
/// # Side effects
/// One vtable slot-`+0x0C` call per node; no local writes.
///
/// # Safety
/// Every `+0x30` word and its vtable must be readable and callable.
///
/// # Confidence
/// medium - the five unrolled tests and the tail recursion are literal; the
/// receiver is confirmed to be the `+0x30` object, but the slot-3 role is
/// inferred.
pub unsafe fn s_f_state_virtual_id_da_en_baramaki_gesso_super_id(this: usize) -> usize {
    let mut node = this;
    loop {
        let owner = AgOwnerChainNode::at(node as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0x0C) as usize, owner as u32) != 0 {
            return node;
        }
        // 0x80A070B0: the recursion argument is the next `+0x30` word.
        node = AgOwnerChainNode::at(node as usize).owner() as usize;
    }
}

/// Compares the `:`-suffixed tail of a name against the object's own
/// `:`-suffixed name.
///
/// # Original
/// - Ghidra: `FUN_80a07160` at `0x80A07160` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07160_FUN_80a07160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the object; its vtable slot `+0x20` returns a name string.
/// - `name`: the candidate string.
///
/// # Returns
/// `true` when both strings have the same tail after the first `:`.
///
/// # Side effects
/// Two `0x802E1C40` searches and one `0x802E1AB4` comparison.
///
/// # Safety
/// Both strings must be NUL-terminated and readable.
///
/// # Confidence
/// medium - every search, offset and comparison is literal; the string helpers'
/// exact names are inferred from the `':'` operand and the `== 0` result test.
pub unsafe fn s_f_state_id_da_en_baramaki_gesso_is_same_name(this: usize, name: usize) -> bool {
    let mut suffix = name;
    let found = call2(STRRCHR, name as u32, 0x3A);
    if found != 0 {
        suffix = (found as usize).wrapping_add(1);
    }

    let vtable = platform::read_u32(this) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, this as u32);
    let own_tail = call2(STRRCHR, own_name, 0x3A);
    // observed: the original advances the result without a null test.
    call2(
        STRCMP,
        own_tail.wrapping_add(1),
        suffix as u32,
    ) == 0
}

/// Dispatches the `+0xD4` class slot of every live occupant of the four
/// `+0x738` slots.
///
/// # Original
/// - Ghidra: `FUN_80a06760` at `0x80A06760` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06760_FUN_80a06760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; `+0x738 + i*4` holds four occupant words and `+0x1160`
///   the byte cleared at the end.
///
/// # Side effects
/// For each non-zero occupant that `0x80162D00` resolves and whose `+0x5BC`
/// byte is set, dispatches its `+0xD4` slot with `0x80B72490`; clears `+0x1160`.
///
/// # Safety
/// Every resolved occupant and its vtable must be live.
///
/// # Confidence
/// high - the loop bound, the occupant load, the `+0x5BC` gate, the dispatch
/// and the trailing byte clear are literal (the receiver is the slot word).
pub unsafe fn baramaki_gesso_call_state_on_occupants_80a06760(this: usize) {
    let gesso = DaEnBaramakiGesso::at(this);
    for index in 0..4 {
        let occupant = crate::game::layouts::DaEnBaramakiGesso::at(this).occupant_0_at(index);
        if occupant == 0 {
            continue;
        }
        let object = call1(F_MANAGER_SEARCH_BASE_BY_ID, occupant);
        if object == 0 {
            continue;
        }
        let object = object as usize;
        if BlooperNannyObject::at(object as usize).unk_5bc() == 0 {
            continue;
        }
        w130_state_call(object, crate::platform::rel(TOKEN_80B72490));
    }
    gesso.set_unk_1160(0);
}

/// Releases every live occupant of the four `+0x738` slots.
///
/// # Original
/// - Ghidra: `FUN_80a06800` at `0x80A06800` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06800_FUN_80a06800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; `+0x738 + i*4` holds four occupant words and `+0x1160`
///   the byte cleared at the end.
///
/// # Side effects
/// Calls `0x80162510` once per resolved, non-zero occupant with its `+0x5BC`
/// byte set, then clears `+0x1160`.
///
/// # Safety
/// Every resolved occupant must be releasable by `0x80162510`.
///
/// # Confidence
/// high - the loop, the gate and the receiver are the same shape as
/// [`baramaki_gesso_call_state_on_occupants_80a06760`] and literal in the export.
pub unsafe fn baramaki_gesso_request_delete_occupants_80a06800(this: usize) {
    let gesso = DaEnBaramakiGesso::at(this);
    for index in 0..4 {
        let occupant = crate::game::layouts::DaEnBaramakiGesso::at(this).occupant_0_at(index);
        if occupant == 0 {
            continue;
        }
        let object = call1(F_MANAGER_SEARCH_BASE_BY_ID, occupant);
        let object_obj = BlooperNannyObject::at(object as usize);
        if object == 0 {
            continue;
        }
        if object_obj.unk_5bc() == 0 {
            continue;
        }
        call1(F_BASE_DELETE_REQUEST, object);
    }
    gesso.set_unk_1160(0);
}

/// Third `0x802DCBFC` forwarder, byte-identical to [`s_f_state_id_da_en_akoya_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a07220` at `0x80A07220` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07220_FUN_80a07220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the state word.
/// - `second`: the object word; the hidden `r12` is `second + 0x18`.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both words must be valid for the target helper.
///
/// # Confidence
/// medium - the instruction sequence is identical to [`s_f_state_id_da_en_akoya_execute_state`].
pub unsafe fn s_f_state_id_da_en_baramaki_gesso_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Fourth `0x802DCBFC` forwarder, byte-identical to [`s_f_state_id_da_en_akoya_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a07250` at `0x80A07250` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07250_FUN_80a07250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the state word.
/// - `second`: the object word; the hidden `r12` is `second + 0x18`.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both words must be valid for the target helper.
///
/// # Confidence
/// medium - the instruction sequence is identical to [`s_f_state_id_da_en_akoya_execute_state`].
pub unsafe fn s_f_state_id_da_en_baramaki_gesso_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 126a.3 `0x80A05F40` free-with-count helper -----------------------------

/// Frees `ptr` through the archive heap when a positive count is supplied.
///
/// The body is the usual "delete array" shape: a null pointer or a
/// non-positive count skips the call, and the original pointer is returned so
/// the caller can keep assigning it.
///
/// # Original
/// - Ghidra: `FUN_80a05f40` at `0x80A05F40` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05f40_FUN_80a05f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `ptr`: `r3`, the block to release.
/// - `count`: `r4`, the element count; zero or negative keeps the block.
///
/// # Returns
/// `ptr`, unchanged, in both paths.
///
/// # Side effects
/// Calls the ledgered `arc_heap_free_object` at `0x802B9280`.
///
/// # Safety
/// `ptr` must be a heap block returned by the archive allocator, or null.
///
/// # Confidence
/// high - the two guards, the single call and the `r3` return are literal; the
/// callee is the ledgered `arc_heap_free_object`, which reads only `r3`.
pub unsafe fn free_object_if_count_positive_80a05f40(ptr: usize, count: i32) -> usize {
    if ptr != 0 && count > 0 {
        // observed: `r4` still holds `count` at the `bl`, but the callee takes
        // the block in `r3` only.
        let _ = call2(DL, ptr as u32, count as u32);
    }
    ptr
}

// --- 130b.10 `0x80A06560` four-slot attachment placement (`qr3`) ------------

/// Places up to four attached actors relative to this actor.
///
/// Each of the four registry ids at `+0x738 + i*4` is resolved through
/// `0x80162D00` and skipped when the target's `+0x5BC` gate is clear. In circle
/// mode (`+0x1162 == 0`) the target is stepped toward a point on a `16.0`
/// circle at `+0x115E + table[target.+0x5C0]` with rate and dead-band `0.125`,
/// then the actor's three angles are copied. In record mode the target follows
/// the `+0x74C` record entry `target.+0x5C0 + 1` and only the `+0x102` angle
/// comes from this actor.
///
/// # Original
/// - Ghidra: `FUN_80a06560` at `0x80A06560` (500 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06560_FUN_80a06560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the placer; `+0x738` id table, `+0x115E` base angle, `+0x1154`/
///   `+0x1158` step limits, `+0x1162` mode byte, `+0x74C` record table.
///
/// # Side effects
/// Moves each attachment through [`gesso_child_copy_spawn_pos_with_index_z_80a65ce0`] and writes its three angles.
///
/// # Safety
/// The target ids, the record table and both actors must be live.
///
/// # Confidence
/// high - the two `qr3` sites are `(f32)(u16)`; the raw `bc 12,2` at
/// `0x80A065E4` confirms `+0x1162 == 0` is the circle mode, the reverse of the
/// export's branch nesting.
pub unsafe fn baramaki_gesso_place_occupants_80a06560(this: usize) {
    let body = DBaseActor::at(this);
    let gesso = DaEnBaramakiGesso::at(this);
    let unit = read_f32(crate::platform::rel(PHASE_PER_ANGLE));
    let radius = read_f32(crate::platform::rel(CIRCLE_RADIUS));
    let rate = read_f32(crate::platform::rel(PLACEMENT_RATE));
    let this_x = body.pos().x();
    let this_y = body.pos().y();
    let this_z = body.pos().z();

    for i in 0..4usize {
        let id = crate::game::layouts::DaEnBaramakiGesso::at(this).occupant_0_at(i);
        if id == 0 {
            continue;
        }
        let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, id) as usize;
        let target_obj = BlooperNannyTarget::at(target as usize);
        let target_body = DBaseActor::at(target as usize);
        if target == 0 {
            continue;
        }
        if target_obj.unk_5bc() == 0 {
            continue;
        }

        if gesso.placement_mode() == 0 {
            let slot = target_obj.unk_5c0() as usize;
            let angle =
                gesso.base_angle().wrapping_add(read_i16(crate::platform::rel(SLOT_ANGLE_TABLE) + slot * 2));
            let phase = (angle as u16) as f32 * unit;
            let cosine = w147_cos16(phase);
            let sine = w147_sin16(phase);
            let circle_x = this_x + radius * cosine;
            let circle_y = this_y + radius * sine;

            let mut stepped_x = crate::platform::GuestLocal::new( [0u32; 1]);
            let mut stepped_y = crate::platform::GuestLocal::new( [0u32; 1]);
            write_f32(stepped_x.as_mut_ptr() as usize, target_body.pos().x());
            write_f32(stepped_y.as_mut_ptr() as usize, target_body.pos().y());
            call5_f64x4(
                S_LIB_ADD_CALC,
                circle_x as f64,
                rate as f64,
                gesso.step_limit_x() as f64,
                rate as f64,
                stepped_x.as_mut_ptr() as usize as u32,
            );
            call5_f64x4(
                S_LIB_ADD_CALC,
                circle_y as f64,
                rate as f64,
                gesso.step_limit_y() as f64,
                rate as f64,
                stepped_y.as_mut_ptr() as usize as u32,
            );

            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            let base = position.as_mut_ptr() as usize;
            platform::write_u32(base, platform::read_u32(stepped_x.as_ptr() as usize));
            BaramakiSpawnRecord::at(base as usize).set_unk_4(f32::from_bits(platform::read_u32(stepped_y.as_ptr() as usize)));
            BaramakiSpawnRecord::at(base as usize).set_unk_8(this_z);
            gesso_child_copy_spawn_pos_with_index_z_80a65ce0(target, base);

            target_body.angle().set_x((body.angle().x()) as i16);
            target_body.angle().set_y((body.angle().y()) as i16);
            target_body.angle().set_z((body.angle().z()) as i16);
        } else {
            let index = target_obj.unk_5c0() as usize + 1;
            let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
            let base = record.as_mut_ptr() as usize;
            baramaki_copy_record_by_slot_index_80a06130(base, gesso.record_table_addr() as usize, index);
            gesso_child_copy_spawn_pos_with_index_z_80a65ce0(target, base);
            target_body.angle().set_x((BaramakiSpawnRecord::at(base as usize).unk_c()) as i16);
            target_body.angle().set_y((BaramakiSpawnRecord::at(base as usize).unk_e()) as i16);
            target_body.angle().set_z((BaramakiSpawnRecord::at(base as usize).unk_10()) as i16);
            target_body.angle().set_y((body.angle().y()) as i16);
        }
    }
}

// --- 136b.5 `0x80A06220` fire-cannon slot spawn ------------------------------

/// Spawns one fire-cannon record into the first free slot of a four-word array.
///
/// [`baramaki_find_first_free_slot_80a06190`] returns the slot index (`0..3`) or `0xFFFFFFFF`; a negative
/// result means "no slot" and the body returns `0`. [`baramaki_copy_record_by_slot_index_80a06130`] copies the
/// `0x14`-byte record at `*(this+0x10) + 0x74C + 0x14*index` (three words and
/// three halfwords). Only its first three words are used: the position becomes
/// `(x, y, z - 10.0 * (index + 1))`. The five-argument spawn wrapper
/// `0x80064610` is called with `(0x98, index, position, &record.angles, 0)` and, when
/// it returns a live object, its first word is stored into `this + 4*index`.
///
/// # Original
/// - Ghidra: `FUN_80a06220` at `0x80A06220` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06220_FUN_80a06220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the fire-cannon actor; its first four words are the spawn-handle
///   array and `+0x10` points at the record table owner.
///
/// # Returns
/// The spawned object, or `0` when no slot is free or the spawn failed.
///
/// # Side effects
/// Copies one record, calls the spawn wrapper and may write one handle word.
///
/// # Safety
/// The `+0x10` owner, the record table and the slot array must be valid.
///
/// # Confidence
/// high - the negative-index gate, both helper calls, the `10.0 * (index+1)`
/// fold and the `stwx` are literal; the spawn wrapper is documented in the
/// specification.
pub unsafe fn baramaki_cannon_spawn_record_into_free_slot_80a06220(this: usize) -> usize {
    let cannon = BaramakiCannon::at(this);
    let index = platform::in_frame(crate::platform::rel(0x80A0_6190u32), || baramaki_find_first_free_slot_80a06190(this)) as i32;
    if index < 0 {
        return 0;
    }

    // observed: the record is the original's `r1 + 0x14` (18 bytes written) and
    // the angles are its halfwords at `+0xC` (`addi r6,r1,0x20`): 0x80064610
    // keeps both addresses in globals (`0x80429D98`/`0x80429D9C`).
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0u32; 5]);
    let table = cannon.table_owner() as usize + 0x74C;
    baramaki_copy_record_by_slot_index_80a06130(record.as_mut_ptr() as usize, table, index as usize);

    let base = record.as_ptr() as usize;
    let base_rec = BaramakiSpawnRecord::at(base as usize);
    let x = read_f32(base);
    let y = base_rec.unk_4();
    let z = base_rec.unk_8();
    let drop = read_f32(crate::platform::rel(F32_80B2AA84)) * (index + 1) as f32;

    let mut position = crate::platform::GuestLocal::at_frame(8, [x.to_bits(), y.to_bits(), (z - drop).to_bits()]);
    let spawned = call5(
        D_ACTOR_CONSTRUCT,
        0x98,
        index as u32,
        position.as_mut_ptr() as u32,
        record.as_mut_ptr() as u32 + 0xC,
        0,
    ) as usize;

    if spawned != 0 {
        platform::write_u32(this + index as usize * 4, platform::read_u32(spawned));
    }
    spawned
}

// --- 136c.7 `0x80A05DF0` fire-cannon sized destructor -----------------------

/// Tears down one fire-cannon object and optionally frees its storage.
///
/// A non-null object first takes the `0x80329958` vtable, then the base
/// teardown `0x8016D4B0`, then - still guarded - `0x802D7B20(object, 0)`. A
/// positive `mode` finally runs the allocator's free `0x802B9280`. The object
/// pointer is returned unchanged, the usual registration-callback shape.
///
/// # Original
/// - Ghidra: `FUN_80a05df0` at `0x80A05DF0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05df0_FUN_80a05df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the object to release; may be null.
/// - `mode`: positive values request the free.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Vtable write plus up to three engine calls.
///
/// # Safety
/// `object` must be null or a valid fire-cannon instance.
///
/// # Confidence
/// medium - the guard, the vtable word, the three calls and the `> 0` test are
/// literal; the class that owns `0x80329958` is not named by this module.
pub unsafe fn destruct_level_effect_and_free_80a05df0(object: usize, mode: i32) -> usize {
    if object != 0 {
        platform::write_u32(object, VTABLE_80329958);
        call1(LEVEL_EFFECT_CLEANUP, object as u32);
        if object != 0 {
            call2(EFFECT_DT, object as u32, 0);
        }
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}
