//! `dMj2dHeader_c`: 5 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CE580
// ---------------------------------------------------------------------------

/// Resets the 0x6A0-byte player-stat record to its default state.
///
/// The record is embedded at `+0x20` of the larger object built by
/// `0x800E01D0` / `0x8015D530`, which is why those callers pass `obj + 0x20`.
/// The four head bytes come from the small-data tag at `r13-0x7A20`, then the
/// state byte at `+4` is set to `0xE` and `+5` is cleared.
///
/// # Original
/// - Ghidra: `FUN_800ce580` at `0x800CE580` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce580_FUN_800ce580.c`
/// - observed: `FUN_800046b4(param_1,0,0x6a0);`, four `*param_1 = *(byte
///   *)(unaff_r13 + -0x7a20 + n);`, then `param_1[4] = 0xe; param_1[5] = 0;`.
///
/// # Arguments
/// - `this`: start of the 0x6A0-byte record.
///
/// # Side effects
/// Zeroes 0x6A0 bytes and writes the tag and the state bytes.
///
/// # Safety
/// `this..this+0x6A0` must be writable; [`MEMSET_WRAPPER`] must be callable.
///
/// # Confidence
/// high - the clear size, the four copied bytes and both stores are literal.
pub unsafe fn fn_800ce580(this: usize) {
    platform::call3(MEMSET_WRAPPER, this as u32, 0, 0x6a0);
    for byte in 0..4 {
        write_u8(this + byte, read_u8(W48_RECORD_HEADER + byte));
    }
    write_u8(this + 4, 0x0e);
 // observed: default state id
    write_u8(this + 5, 0);
}

// ---------------------------------------------------------------------------
// 0x800CE680
// ---------------------------------------------------------------------------

/// Sets one bit of the record's `u16` active-stage mask at `+0x698`.
///
/// The export shifts a 16-bit `1`; the guard mirrors the PowerPC `slw`
/// behaviour, where a shift of 16 or more produces zero.
///
/// # Original
/// - Ghidra: `FUN_800ce680` at `0x800CE680` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce680_FUN_800ce680.c`
/// - observed: `*(ushort *)(param_1 + 0x698) = *(ushort *)(param_1 + 0x698) |
///   (ushort)(1 << param_2);`.
///
/// # Arguments
/// - `this`: player-stat record.
/// - `bit`: bit index.
///
/// # Side effects
/// Read-modify-write of the mask word.
///
/// # Confidence
/// high - the mask store is literal; the `u16` truncation is explicit in the
/// export's `(ushort)` cast.
pub unsafe fn fn_800ce680(this: usize, bit: u32) {
    let mask = if bit < 16 { 1u16 << bit } else { 0 };
    write_u16(this + 0x698, read_u16(this + 0x698) | mask);
}

// ---------------------------------------------------------------------------
// 0x800CE6C0
// ---------------------------------------------------------------------------

/// Resets the player-stat record when it is not already in the default state.
///
/// The reset call prints no operands in the export. Its sibling call site
/// (`0x800E01D0`) passes the record start to the same reset function, and the
/// byte this body tests at `+4` is the state byte that reset writes, so the
/// record start is passed here.
///
/// # Original
/// - Ghidra: `FUN_800ce6c0` at `0x800CE6C0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce6c0_FUN_800ce6c0.c`
/// - observed: `if (*(char *)(param_1 + 4) != '\x0e') { FUN_800ce580(); }`
///   then `*(undefined1 *)(param_1 + 4) = 0xe;`.
///
/// # Arguments
/// - `this`: player-stat record.
///
/// # Side effects
/// May clear and re-tag the whole 0x6A0-byte record, then writes `+4 = 0xE`.
///
/// # Confidence
/// medium - the guard and the final store are literal; the reset argument is
/// dropped by the export and restored from `0x800E01D0`.
pub unsafe fn fn_800ce6c0(this: usize) {
    if read_u8(this + 4) != 0x0e {
        // inferred: the export prints `FUN_800ce580()` with no operand.
        crate::platform::in_frame(0x800C_E580, || fn_800ce580(this));
    }
    write_u8(this + 4, 0x0e);
}

// ---------------------------------------------------------------------------
// 0x800CE570
// ---------------------------------------------------------------------------

/// Empty body (`blr`).
///
/// The four-byte function returns immediately. It sits between the mode-byte
/// accessors `0x800CE560` and `0x800CE5F0`, so it is most likely a disabled
/// virtual hook; the export carries no other evidence.
///
/// # Original
/// - Ghidra: `FUN_800ce570` at `0x800CE570` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce570_FUN_800ce570.c`
/// - observed: `void FUN_800ce570(void) { return; }`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - the body is a single return; the role is unknown.
pub unsafe fn fn_800ce570() {}

// ---------------------------------------------------------------------------
// 0x800CE5F0
// ---------------------------------------------------------------------------

/// Stores the mask manager's `+0x06` mode byte (second entry point).
///
/// The export is byte-for-byte the same as [`fn_800ce550`], so this is a
/// duplicated setter rather than a second field.
///
/// # Original
/// - Ghidra: `FUN_800ce5f0` at `0x800CE5F0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ce5f0_FUN_800ce5f0.c`
/// - observed: `*(undefined1 *)(param_1 + 6) = param_2;`.
///
/// # Arguments
/// - `mask`: mask-manager object.
/// - `value`: mode byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `mask+6`.
///
/// # Safety
/// `mask+6` must be writable.
///
/// # Confidence
/// high - one store, identical to [`fn_800ce550`].
pub unsafe fn fn_800ce5f0(mask: usize, value: u8) {
    write_u8(mask + 6, value);
}
