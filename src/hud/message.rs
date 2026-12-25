//! `dMessage_c`: 9 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{MessageOutArray};
use crate::game::stage::*;
use crate::game::layouts::{DMessageRecordS};
use crate::game::layouts::{MessageMask};
use crate::game::layouts::{UirMessageUnit};
use crate::game::layouts::{UirMessageCursor};


// ---------------------------------------------------------------------------
// 0x800CDA70
// ---------------------------------------------------------------------------

/// Constructs a mask record whose first `0x14` bytes are a dDyl slot.
///
/// # Original
/// - Ghidra: `FUN_800cda70` at `0x800CDA70` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cda70_FUN_800cda70.c`
/// - observed: `FUN_8008f140(); *(undefined4 *)(param_1 + 0x14) = 0;
///   *(undefined4 *)(param_1 + 0x18) = 0; return param_1;`.
///
/// # Arguments
/// - `record`: address of the 0x1C-byte record.
///
/// # Returns
/// `record`.
///
/// # Side effects
/// Runs the `0x8008F140` slot constructor and clears `+0x14`/`+0x18`.
///
/// # Safety
/// `record..record+0x1C` must be writable.
///
/// # Confidence
/// medium - the two clears and the return are literal; the constructor call is
/// printed without an argument list, so `record` is inferred as its `r3`.
pub unsafe fn message_ct(record: usize) -> usize {
    let mask = DMessageRecordS::at(record);
    // inferred: `FUN_8008f140` is the dDyl slot constructor, translated in this
    // file as `ddyl_slot_construct`; its argument is `record`.
    ddyl_slot_construct(record);
    mask.set_unk_14(0);
    mask.set_unk_18(0);
    record
}

// ---------------------------------------------------------------------------
// 0x800CDAB0
// ---------------------------------------------------------------------------

/// Destroys a mask record: releases its `+0x18` child and resets the embedded
/// dDyl slot.
///
/// # Original
/// - Ghidra: `FUN_800cdab0` at `0x800CDAB0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cdab0_FUN_800cdab0.c`
/// - observed: `iVar1 = *(int *)(param_1 + 0x18); if (iVar1 != 0) {
///   (**(code **)(*(int *)(iVar1 + 0x1c) + 8))(iVar1,1); }
///   FUN_8008f170(param_1,0xffffffff); if (0 < param_2) { FUN_802b9280(); }`.
///
/// # Arguments
/// - `record`: mask record, or 0.
/// - `size`: when positive, the record storage is released.
///
/// # Returns
/// `record`.
///
/// # Side effects
/// Calls the child's vtable slot `+0x1C`/`+8`, then
/// [`ddyl_slot_delete`] with `-1`, then optionally frees `record`.
///
/// # Safety
/// A non-null `record` must own its `+0x18` child; the child's vtable must be
/// readable.
///
/// # Confidence
/// medium - the vtable slot, the `-1` and the size test are literal; the free
/// call is printed without arguments, so `(record, size)` is inferred.
pub unsafe fn message_dt(record: usize, size: i32) -> usize {
    let mask = DMessageRecordS::at(record);
    if record != 0 {
        let child = mask.unk_18() as usize;
        let child_fields = MessageMask::at(child);
        if child != 0 {
            let vtable = child_fields.unk_1c() as usize;
            let destroy = crate::platform::guest_fn!(read_u32(vtable + 8) as usize, fn(u32, u32));
            destroy(child as u32, 1);
        }
        let _ = ddyl_slot_delete(record, -1);
        if size > 0 {
            let _ = platform::call2(W71_DELETE_ONE, record as u32, size as u32);
        }
    }
    record
}

// ---------------------------------------------------------------------------
// 0x800CDBF0
// ---------------------------------------------------------------------------

/// Allocates the mask record's `0x20`-byte cell from its `+0x14` base.
///
/// # Original
/// - Ghidra: `FUN_800cdbf0` at `0x800CDBF0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cdbf0_FUN_800cdbf0.c`
/// - observed: `iVar1 = FUN_802b9240(0x20,param_2,4); ... uVar2 =
///   FUN_800ce700(iVar1,*(undefined4 *)(param_1 + 0x14),0);
///   *(undefined4 *)(param_1 + 0x18) = uVar2;`.
///
/// # Arguments
/// - `record`: mask record.
/// - `parent`: allocator argument forwarded as `r4` to `0x802B9240`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the constructed cell at `+0x18` (0 when allocation fails).
///
/// # Safety
/// `record+0x14..record+0x1C` readable/writable; the allocator live.
///
/// # Confidence
/// medium - size, align and slots are literal; the allocator's middle argument
/// is only known as `param_2`.
pub unsafe fn message_build_msg_res(record: usize, parent: u32) {
    let mask = DMessageRecordS::at(record);
    let storage = platform::call3(W71_ALLOC_CHILD, 0x20, parent, 4);
    let mut cell = 0u32;
    if storage != 0 {
        cell = platform::call3(
            W71_MASK_CELL_CTOR,
            storage,
            mask.unk_14(),
            0,
        );
    }
    mask.set_unk_18(cell);
}

// ---------------------------------------------------------------------------
// 0x800CDDF0
// ---------------------------------------------------------------------------

/// Converts half-width ASCII in a `u16` text buffer to full-width forms.
///
/// Spaces become `0x3000`; printable ASCII `0x21..0x7E` has `0x120` subtracted
/// so it lands in the full-width block. The buffer length comes from
/// `0x802E441C`.
///
/// # Original
/// - Ghidra: `FUN_800cddf0` at `0x800CDDF0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cddf0_FUN_800cddf0.c`
/// - observed: `for (iVar2 = FUN_802e441c(); iVar2 != 0; iVar2 = iVar2 + -1)
///   { uVar1 = *param_1; if (uVar1 == 0x20) { *param_1 = 0x3000; } else if
///   ((0x20 < uVar1) && (uVar1 < 0x7f)) { *param_1 = uVar1 - 0x120; } ... }`.
///
/// # Arguments
/// - `text`: start of the `u16` buffer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the converted units in place; no terminator is written.
///
/// # Safety
/// The buffer must hold as many `u16` units as `0x802E441C` reports.
///
/// # Confidence
/// high - the two conversions and the loop bounds are literal.
pub unsafe fn message_changeto_full_size(text: usize) {
    let mut unit = text;
    let mut remaining = crate::platform::call1(W71_TEXT_UNITS, text as u32);
    while remaining != 0 {
        let value = UirMessageUnit::at(unit).unk_0();
        if value == 0x20 {
            UirMessageUnit::at(unit).set_unk_0(0x3000);
        } else if value > 0x20 && value < 0x7f {
            UirMessageUnit::at(unit).set_unk_0(value - 0x120);
        }
        unit += 2;
        remaining -= 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800CDC40
// ---------------------------------------------------------------------------

/// Forwards two keys to the current message object.
///
/// # Original
/// - Ghidra: `FUN_800cdc40` at `0x800CDC40` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cdc40_FUN_800cdc40.c`
/// - observed: `FUN_802d7860(DAT_80359cb4,param_1,param_2);`.
///
/// # Arguments
/// - `first`: first key.
/// - `second`: second key.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the message lookup does; nothing is stored here.
///
/// # Safety
/// The global message object must be live.
///
/// # Confidence
/// high - the single call and its three arguments are literal.
pub unsafe fn message_get_msg(first: u32, second: u32) -> u32 {
    platform::call3(
        W85_MESSAGE_LOOKUP,
        read_u32(W85_G_MESSAGE_OBJECT),
        first,
        second,
    )
}

// ---------------------------------------------------------------------------
// 0x800CDC60
// ---------------------------------------------------------------------------

/// Returns the current message object.
///
/// # Original
/// - Ghidra: `FUN_800cdc60` at `0x800CDC60` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cdc60_FUN_800cdc60.c`
/// - observed: `return DAT_80359cb4;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The word at `0x80359CB4`, or `0` before the first message load.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single global load.
pub unsafe fn message_get_mes_res() -> u32 {
    read_u32(W85_G_MESSAGE_OBJECT)
}

// ---------------------------------------------------------------------------
// 0x800CDB30
// ---------------------------------------------------------------------------

/// Mounts the message archive and the BMG file once.
///
/// # Original
/// - Ghidra: `FUN_800cdb30` at `0x800CDB30` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cdb30_FUN_800cdb30.c`
/// - observed: the `if (DAT_80359cb0 == 0)` guard,
///   `FUN_800b4650(s_Message_Message_arc_80317978,auStack_70);`,
///   `FUN_8008f1b0(&DAT_80359c9c,auStack_70,0,param_1);`,
///   `FUN_802b75b0(iVar1,param_1,4);`,
///   `DAT_80359cb0 = FUN_802b76c0(uVar2,s_wii_mj2d_bmg_8031798c,&local_78);`
///   and `FUN_800cdbf0(&DAT_80359c9c,param_1);`.
///
/// # Arguments
/// - `course`: course number passed to the resource loader.
///
/// # Returns
/// `1` (already mounted or mounted now), `0` when the archive handle is
/// missing.
///
/// # Side effects
/// Writes `0x80359CB0`, builds the `0x80359C9C` record and loads the BMG.
///
/// # Safety
/// The resource manager must be initialised.
///
/// # Confidence
/// high - the guard, both string addresses and all call arguments are literal.
pub unsafe fn message_create(course: u32) -> u32 {
    if read_u32(W93_G_MESSAGE_READY) == 0 {
        let mut path = crate::platform::GuestLocal::new( [0u8; 104]);
        platform::call2(
            0x800B_4650,
            W93_S_MESSAGE_ARC as u32,
            path.as_mut_ptr() as u32,
        );
        let handle = platform::call4(
            0x8008_F1B0,
            W93_MESSAGE_STATE as u32,
            path.as_ptr() as u32,
            0,
            course,
        );
        if handle == 0 {
            return 0;
        }
        let file = platform::call3(0x802B_75B0, handle, course, 4);
        let mut word = crate::platform::GuestLocal::new( [0u32; 2]);
        let bmg = platform::call3(
            0x802B_76C0,
            file,
            W93_S_MESSAGE_BMG as u32,
            word.as_mut_ptr() as u32,
        );
        write_u32(W93_G_MESSAGE_READY, bmg);
        platform::call2(0x800C_DBF0, W93_MESSAGE_STATE as u32, course);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800CDC70
// ---------------------------------------------------------------------------

/// Formats an integer as fixed-width decimal digits into a `u16` buffer.
///
/// For each requested digit position the routine builds the matching power of
/// ten, extracts the digit and writes `'0' + digit`; leading zeros become
/// spaces while `padding` is non-zero and the position is not the last one.
///
/// # Original
/// - Ghidra: `FUN_800cdc70` at `0x800CDC70` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cdc70_FUN_800cdc70.c`
/// - observed: `uVar2 = countLeadingZeros(param_5 + -1); uVar2 = uVar2 >> 5;`,
///   the `iVar7 = iVar7 * 100000000;` / `iVar7 = iVar7 * 10;` power loop, the
///   `(param_1 - (param_1 / (iVar7 * 10)) * iVar7 * 10) / iVar7` digit and the
///   final `param_2[uVar5] = 0;`.
///
/// # Arguments
/// - `value`: integer to format.
/// - `out`: address of the `u16` digit buffer.
/// - `max_digits`: maximum number of digits written.
/// - `digits`: starting digit position (the loop stops below `0`).
/// - `padding`: `1` (or less) keeps leading spaces, otherwise leading zeros.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to `max_digits` `u16` characters plus a terminating `0`.
///
/// # Safety
/// `out` must be writable for `max_digits + 1` `u16` values.
///
/// # Confidence
/// medium - every arithmetic step and both stores are literal; the exact
/// meaning of `digits`/`padding` is inferred from the loop bounds.
pub unsafe fn message_itoa(
    value: i32,
    out: usize,
    max_digits: u32,
    digits: i32,
    padding: i32,
) {
    let mut leading = ((padding - 1) as u32).leading_zeros() >> 5;
    let mut written = 0u32;
    let mut cursor = out;
    let mut position = digits;
    loop {
        let next = position - 1;
        if next < 0 {
            break;
        }
        let mut scale = 1i32;
        let mut consumed = 0i32;
        if next > 0 {
            if next > 8 {
                let valid = (-1 < next) && (next < 0x7fff_ffff);
                let mut groups = ((position as u32).wrapping_sub(2)) >> 3;
                if valid && position > 9 {
                    while groups != 0 {
                        scale = scale.wrapping_mul(100_000_000);
                        consumed += 8;
                        groups -= 1;
                    }
                }
            }
            let mut remaining = next - consumed;
            if consumed < next {
                while remaining != 0 {
                    scale = scale.wrapping_mul(10);
                    remaining -= 1;
                }
            }
        }
        // observed: the digit is `(value % (scale*10)) / scale`, written as
        // `param_1 - (param_1 / (iVar7 * 10)) * iVar7 * 10`.
        // `divw` by zero (a scale that wrapped to 0) gives -1 for a negative
        // dividend, 0 otherwise (no trap).
        let divw = |a: i32, b: i32| a.checked_div(b).unwrap_or(if a < 0 { -1 } else { 0 });
        let ten = scale.wrapping_mul(10);
        let digit = divw(value.wrapping_sub(divw(value, ten).wrapping_mul(ten)), scale);
        if digit == 0 && leading != 0 && next != 0 {
            UirMessageCursor::at(cursor).set_unk_0(0x20);
        } else {
            UirMessageCursor::at(cursor).set_unk_0((digit as u16).wrapping_add(0x30));
            leading = 0;
        }
        written += 1;
        cursor += 2;
        position = next;
        if written >= max_digits {
            break;
        }
    }
    MessageOutArray::at(out).set_unk_0(written as usize, 0);
}

// ---------------------------------------------------------------------------
// 0x800CDDB0
// ---------------------------------------------------------------------------

/// Formats a number and then converts the digits to full-width form.
///
/// The five arguments are forwarded unchanged to [`message_itoa`], which writes
/// the ASCII digits into `text`; [`message_changeto_full_size`] then rewrites that same buffer
/// unit by unit.
///
/// # Original
/// - Ghidra: `FUN_800cddb0` at `0x800CDDB0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cddb0_FUN_800cddb0.c`
/// - observed: `FUN_800cdc70();` then `FUN_800cddf0(param_2);`.
///
/// # Arguments
/// - `value`: integer to format (`param_1`).
/// - `text`: `u16` digit buffer (`param_2`), also the conversion target.
/// - `max_digits`, `digits`, `padding`: forwarded to [`message_itoa`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the formatted string, then rewrites it in place as full-width units.
///
/// # Safety
/// `text` must be writable for `max_digits + 1` `u16` values.
///
/// # Confidence
/// medium - both calls are literal; the argument names come from the already
/// translated [`message_itoa`].
pub unsafe fn message_itoa_custom(
    value: i32,
    text: usize,
    max_digits: u32,
    digits: i32,
    padding: i32,
) {
    message_itoa(value, text, max_digits, digits, padding);
    crate::platform::in_frame(0x800C_DDF0, || message_changeto_full_size(text));
}
