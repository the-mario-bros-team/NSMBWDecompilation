//! `daEnBaramakiGesso_c`: 22 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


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
pub unsafe fn fn_80a06b00(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A6_1A80u32), || fn_80a61a80(
        read_f32(crate::platform::rel(W132_DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(W132_DAT_80B2D380)) as f64,
        this,
        3,
        1,
    ));

    platform::write_u16(this + 0x115C, 0xFFFF);
    platform::write_u8(this + 0x1162, 0);
    // 0x80A06B40 `fctiwz` then `slwi r0,r3,8`.
    let shifted = (read_f32(this + 0x5AC) as i32) << 8;
    platform::write_u16(this + 0x115E, shifted as u16);
    write_f32(this + 0x1154, read_f32(crate::platform::rel(W132_DAT_80B2AAA8)));
    write_f32(this + 0x1158, read_f32(crate::platform::rel(W132_DAT_80B2AAA8)));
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
        crate::platform::rel(0x80B6_E8F4),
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

/// Allocates and constructs one `daEnBuku_c` actor (size `0x1168`).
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
/// class label comes from the adjacent `daEnBuku_c` state table.
pub unsafe fn alloc_buku_actor() -> usize {
    let base = call1(FN_801628C0, 0x1168) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B4_8348));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        call1(FN_80168D10, (base + 0x584) as u32);
        platform::write_u32(base + 0x584, crate::platform::rel(0x80B3_30E0));
        call1(FN_802D7AA0, (base + 0x5BC) as u32);
        platform::write_u32(base + 0x5BC, 0x8032_9958);
        platform::write_u32(base + 0x6D0, 0);
        platform::write_u32(base + 0x6D4, 0);
        platform::write_u8(base + 0x6D8, 0);
        platform::write_u8(base + 0x6D9, 0);
        platform::write_u32(base + 0x6DC, 0);
        platform::write_u32(base + 0x6E0, 0);
        platform::write_u8(base + 0x732, 0);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_3B18));
        platform::write_u32(base + 0x748, base as u32);
        platform::write_u32(base + 0x738, 0);
        platform::write_u32(base + 0x73C, 0);
        platform::write_u32(base + 0x740, 0);
        platform::write_u32(base + 0x744, 0);
        call5(
            FN_802DC9A0,
            (base + 0x74C) as u32,
            crate::platform::rel(0x80A0_5F30), // observed: record constructor word
            crate::platform::rel(0x80A0_5F40), // observed: record destructor
            0x14,
            0x80,
        );
        platform::write_u8(base + 0x1151, 0);
        platform::write_u16(base + 0x115C, 0xFFFF);
        platform::write_u8(base + 0x1160, 0);
        platform::write_u8(base + 0x1161, 0);
        platform::write_u8(base + 0x1162, 1);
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
pub unsafe fn fn_80a05f80(table: usize, sample: usize, timing: usize) {
    let word0 = platform::read_u32(sample);
    let word1 = platform::read_u32(sample + 4);
    let word2 = platform::read_u32(sample + 8);
    let half0 = platform::read_u16(timing);
    let half1 = platform::read_u16(timing + 2);
    let half2 = platform::read_u16(timing + 4);

    // observed: 0x280 word-pointers in steps of five words = 128 records.
    let mut offset = 0usize;
    while offset < 0xA00 {
        platform::write_u32(table + offset, word0);
        platform::write_u32(table + offset + 4, word1);
        platform::write_u32(table + offset + 8, word2);
        platform::write_u16(table + offset + 0x0C, half0);
        platform::write_u16(table + offset + 0x0E, half1);
        platform::write_u16(table + offset + 0x10, half2);
        offset += 0x14;
    }

    let mut cursor = 0xA00;
    let mut seed: u8 = 0;
    while cursor < 0xA05 {
        platform::write_u8(table + cursor, seed);
        seed = seed.wrapping_add(0x0C);
        cursor += 1;
    }
    platform::write_u8(table + 0xA05, 0);
}

/// Appends one `0x14`-byte record at the rotating index in `+0xA05`.
///
/// The counter at `+0xA05` is incremented first; the low seven bits index the
/// 128-entry record table. The six source fields are copied in the same order
/// as [`fn_80a05f80`] (three words then three halfwords).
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
pub unsafe fn fn_80a06030(table: usize, sample: usize) {
    let first = platform::read_u32(sample);
    let counter = platform::read_u8(table + 0xA05).wrapping_add(1);
    platform::write_u8(table + 0xA05, counter);

    let second = platform::read_u32(sample + 4);
    let index = ((counter & 0x7F) as usize) * 0x14;
    let third = platform::read_u32(sample + 8);
    let half0 = platform::read_u16(sample + 0x0C);
    let half1 = platform::read_u16(sample + 0x0E);

    let dst = table + index;
    platform::write_u32(dst, first);
    let half2 = platform::read_u16(sample + 0x10);
    platform::write_u32(dst + 4, second);
    platform::write_u32(dst + 8, third);
    platform::write_u16(dst + 0x0C, half0);
    platform::write_u16(dst + 0x0E, half1);
    platform::write_u16(dst + 0x10, half2);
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
pub unsafe fn fn_80a06080(table: usize) {
    let mut age = platform::read_u8(table + 0xA06);
    if age < 0x80 {
        age += 1;
        platform::write_u8(table + 0xA06, age);
    }

    let mut cursor = table + 0xA01;
    let mut limit: u32 = 0x24;
    while cursor < table + 0xA05 {
        let value = platform::read_u8(cursor);
        if (value as u32) < (age as u32) {
            let next = (value as u32 + 1).min(limit);
            platform::write_u8(cursor, next as u8);
        }
        cursor += 1;
        limit += 0x18;
    }
}

/// Moves the four selection counters at `+0xA01..+0xA04` toward their
/// per-slot targets `0x12, 0x1E, 0x2A, 0x36` by one step.
///
/// A counter below its target is incremented; a counter above it is
/// decremented; a counter exactly equal is left alone. This is the
/// "settle toward target" counterpart of [`fn_80a06080`].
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
pub unsafe fn fn_80a060e0(table: usize) {
    let mut cursor = table + 0xA01;
    let mut target: i32 = 0x12;
    while cursor < table + 0xA05 {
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
pub unsafe fn fn_80a06130(out: usize, table: usize, index: usize) {
    let head = platform::read_u8(table + 0xA05);
    let slot = platform::read_u8(table + index + 0xA00);
    let record = (((head.wrapping_sub(slot)) & 0x7F) as usize) * 0x14;
    let src = table + record;

    platform::write_u32(out, platform::read_u32(src));
    platform::write_u32(out + 4, platform::read_u32(src + 4));
    platform::write_u32(out + 8, platform::read_u32(src + 8));
    platform::write_u16(out + 0x0C, platform::read_u16(src + 0x0C));
    platform::write_u16(out + 0x0E, platform::read_u16(src + 0x0E));
    platform::write_u16(out + 0x10, platform::read_u16(src + 0x10));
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
pub unsafe fn fn_80a06190(slots: usize) -> u32 {
    let mut cursor = slots;
    let mut count: u32 = 0;
    while count < 4 {
        if platform::read_u32(cursor) == 0 {
            return count;
        }
        // unknown: no arguments are printed at this call site; the callee is
        // treated as a parameterless query returning an object pointer.
        let object = call1(0x8016_2D00, platform::read_u32(cursor)) as usize;
        if object == 0 {
            return count;
        }
        if platform::read_u8(object + 0x5BC) == 0 {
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
pub unsafe fn fn_80a06f30(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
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
pub unsafe fn fn_80a06f90() -> usize {
    crate::platform::rel(0x80B7_238C)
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
pub unsafe fn fn_80a06480(this: usize) {
    let value = platform::read_u16(this + 0x115C) as i16;
    if value < 0 {
        return;
    }
    let left = value.wrapping_sub(1);
    platform::write_u16(this + 0x115C, left as u16);
    if left >= 0 {
        return;
    }
    platform::write_u16(this + 0x115C, 0);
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
pub unsafe fn fn_80a07080(this: usize) -> usize {
    let mut node = this;
    loop {
        let owner = platform::read_u32(node + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0x0C) as usize, owner as u32) != 0 {
            return node;
        }
        // 0x80A070B0: the recursion argument is the next `+0x30` word.
        node = platform::read_u32(node + 0x30) as usize;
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
pub unsafe fn fn_80a07160(this: usize, name: usize) -> bool {
    let mut suffix = name;
    let found = call2(W132_FN_802E1C40, name as u32, 0x3A);
    if found != 0 {
        suffix = (found as usize).wrapping_add(1);
    }

    let vtable = platform::read_u32(this) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, this as u32);
    let own_tail = call2(W132_FN_802E1C40, own_name, 0x3A);
    // observed: the original advances the result without a null test.
    call2(
        W132_FN_802E1AB4,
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
pub unsafe fn fn_80a06760(this: usize) {
    for index in 0..4 {
        let occupant = platform::read_u32(this + 0x738 + index * 4);
        if occupant == 0 {
            continue;
        }
        let object = call1(W132_FN_80162D00, occupant);
        if object == 0 {
            continue;
        }
        let object = object as usize;
        if platform::read_u8(object + 0x5BC) == 0 {
            continue;
        }
        w130_state_call(object, crate::platform::rel(W132_TOKEN_80B72490));
    }
    platform::write_u8(this + 0x1160, 0);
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
/// [`fn_80a06760`] and literal in the export.
pub unsafe fn fn_80a06800(this: usize) {
    for index in 0..4 {
        let occupant = platform::read_u32(this + 0x738 + index * 4);
        if occupant == 0 {
            continue;
        }
        let object = call1(W132_FN_80162D00, occupant);
        if object == 0 {
            continue;
        }
        if platform::read_u8(object as usize + 0x5BC) == 0 {
            continue;
        }
        call1(W132_FN_80162510, object);
    }
    platform::write_u8(this + 0x1160, 0);
}

/// Third `0x802DCBFC` forwarder, byte-identical to [`fn_80a03270`].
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
/// medium - the instruction sequence is identical to [`fn_80a03270`].
pub unsafe fn fn_80a07220(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Fourth `0x802DCBFC` forwarder, byte-identical to [`fn_80a03270`].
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
/// medium - the instruction sequence is identical to [`fn_80a03270`].
pub unsafe fn fn_80a07250(first: u32, second: u32) {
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
pub unsafe fn fn_80a05f40(ptr: usize, count: i32) -> usize {
    if ptr != 0 && count > 0 {
        // observed: `r4` still holds `count` at the `bl`, but the callee takes
        // the block in `r3` only.
        let _ = call2(0x802B_9280, ptr as u32, count as u32);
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
/// Moves each attachment through [`fn_80a65ce0`] and writes its three angles.
///
/// # Safety
/// The target ids, the record table and both actors must be live.
///
/// # Confidence
/// high - the two `qr3` sites are `(f32)(u16)`; the raw `bc 12,2` at
/// `0x80A065E4` confirms `+0x1162 == 0` is the circle mode, the reverse of the
/// export's branch nesting.
pub unsafe fn fn_80a06560(this: usize) {
    let unit = read_f32(crate::platform::rel(0x80B2_AA9C));
    let radius = read_f32(crate::platform::rel(0x80B2_AA98));
    let rate = read_f32(crate::platform::rel(0x80B2_AAA0));
    let this_x = read_f32(this + 0xAC);
    let this_y = read_f32(this + 0xB0);
    let this_z = read_f32(this + 0xB4);

    for i in 0..4usize {
        let id = platform::read_u32(this + 0x738 + i * 4);
        if id == 0 {
            continue;
        }
        let target = call1(FN_80162D00, id) as usize;
        if target == 0 {
            continue;
        }
        if platform::read_u8(target + 0x5BC) == 0 {
            continue;
        }

        if platform::read_u8(this + 0x1162) == 0 {
            let slot = platform::read_u8(target + 0x5C0) as usize;
            let angle =
                read_i16(this + 0x115E).wrapping_add(read_i16(crate::platform::rel(0x80B2_AA90) + slot * 2));
            let phase = (angle as u16) as f32 * unit;
            let cosine = w147_cos16(phase);
            let sine = w147_sin16(phase);
            let circle_x = this_x + radius * cosine;
            let circle_y = this_y + radius * sine;

            let mut stepped_x = crate::platform::GuestLocal::new( [0u32; 1]);
            let mut stepped_y = crate::platform::GuestLocal::new( [0u32; 1]);
            write_f32(stepped_x.as_mut_ptr() as usize, read_f32(target + 0xAC));
            write_f32(stepped_y.as_mut_ptr() as usize, read_f32(target + 0xB0));
            call5_f64x4(
                FN_8015F140,
                circle_x as f64,
                rate as f64,
                read_f32(this + 0x1154) as f64,
                rate as f64,
                stepped_x.as_mut_ptr() as usize as u32,
            );
            call5_f64x4(
                FN_8015F140,
                circle_y as f64,
                rate as f64,
                read_f32(this + 0x1158) as f64,
                rate as f64,
                stepped_y.as_mut_ptr() as usize as u32,
            );

            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            let base = position.as_mut_ptr() as usize;
            platform::write_u32(base, platform::read_u32(stepped_x.as_ptr() as usize));
            platform::write_u32(base + 4, platform::read_u32(stepped_y.as_ptr() as usize));
            write_f32(base + 8, this_z);
            fn_80a65ce0(target, base);

            platform::write_u16(target + 0x100, platform::read_u16(this + 0x100));
            platform::write_u16(target + 0x102, platform::read_u16(this + 0x102));
            platform::write_u16(target + 0x104, platform::read_u16(this + 0x104));
        } else {
            let index = platform::read_u8(target + 0x5C0) as usize + 1;
            let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
            let base = record.as_mut_ptr() as usize;
            fn_80a06130(base, this + 0x74C, index);
            fn_80a65ce0(target, base);
            platform::write_u16(target + 0x100, platform::read_u16(base + 0x0C));
            platform::write_u16(target + 0x102, platform::read_u16(base + 0x0E));
            platform::write_u16(target + 0x104, platform::read_u16(base + 0x10));
            platform::write_u16(target + 0x102, platform::read_u16(this + 0x102));
        }
    }
}

// --- 136b.5 `0x80A06220` fire-cannon slot spawn ------------------------------

/// Spawns one fire-cannon record into the first free slot of a four-word array.
///
/// [`fn_80a06190`] returns the slot index (`0..3`) or `0xFFFFFFFF`; a negative
/// result means "no slot" and the body returns `0`. [`fn_80a06130`] copies the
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
pub unsafe fn fn_80a06220(this: usize) -> usize {
    let index = platform::in_frame(crate::platform::rel(0x80A0_6190u32), || fn_80a06190(this)) as i32;
    if index < 0 {
        return 0;
    }

    // observed: the record is the original's `r1 + 0x14` (18 bytes written) and
    // the angles are its halfwords at `+0xC` (`addi r6,r1,0x20`): 0x80064610
    // keeps both addresses in globals (`0x80429D98`/`0x80429D9C`).
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0u32; 5]);
    let table = platform::read_u32(this + 0x10) as usize + 0x74C;
    fn_80a06130(record.as_mut_ptr() as usize, table, index as usize);

    let base = record.as_ptr() as usize;
    let x = read_f32(base);
    let y = read_f32(base + 4);
    let z = read_f32(base + 8);
    let drop = read_f32(crate::platform::rel(W154_F32_80B2AA84)) * (index + 1) as f32;

    let mut position = crate::platform::GuestLocal::at_frame(8, [x.to_bits(), y.to_bits(), (z - drop).to_bits()]);
    let spawned = call5(
        FN_80064610,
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
pub unsafe fn fn_80a05df0(object: usize, mode: i32) -> usize {
    if object != 0 {
        platform::write_u32(object, W154_VT_80329958);
        call1(FN_8016D4B0, object as u32);
        if object != 0 {
            call2(FN_802D7B20, object as u32, 0);
        }
        if mode > 0 {
            call1(FN_802B9280, object as u32);
        }
    }
    object
}
