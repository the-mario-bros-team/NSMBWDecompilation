//! Staging range `0x801C0000-0x80200000` - promoted out.
//!
//! This address-range lane translated two SDK clusters and has now handed all
//! 20 functions to semantic modules:
//!
//! * **DVD / FST** (`0x801CA650`-`0x801CB2E0`) → [`crate::runtime::dvd`]:
//!   FST caching, path lookup, open/read/close, disc-change and completion
//!   callbacks.
//! * **WPAD / KPAD** (`0x801DF570`-`0x801E1060`) → [`crate::runtime::input`]:
//!   Wii Remote control-block reset/bring-up, locked field accessors,
//!   connection/reset callbacks and the public callback setters.
//!
//! # Remaining staging
//!
//! The promoted DVD and WPAD/KPAD clusters left nothing behind. Phase 1.5
//! now stages six more `# Original (untabled)` bodies below (lane P50, slice
//! `r16`): the disc-ID check/retry driver, two banner-text setup routines, a
//! buffer reserve, a save-state step and a 2D normaliser. They had no
//! `functions.tsv` row and no data word naming them, so they stay here until
//! their subsystem is understood.
//!
//! This file is retained only because [`crate::subsystems`] still declares
//! the range module; that declaration and this header can be retired by the
//! range owner. Per-function promotion records live in
//! `docs/COVERAGE_r801c0_80200.md` and `ledger/agents/r801c0_80200.csv`.

use crate::game::layouts::{Dat803d1948};
use crate::game::layouts::{Obj801ca624Param3, Obj801d0cf0, Obj801fc444Block, Obj801feec0EventPtr, Obj801feec0Table};
use crate::game::layouts::{Obj801c44f8, Obj801ca624, Obj801d0f20, Obj801d0f20Pointer, Obj801d50b0, Obj801d9d20, Obj801fc444, Obj801feec0, Obj801feec0This};
use crate::platform::{self, read_u8, read_u16, read_u32, write_f32, write_u8, write_u32, GuestLocal, write_u16, call0, call1, call2, call3, call5, call6, call7};

// ===========================================================================
// Lane P34 (leaf slice `l11`) - 2 four-byte leaves in
// `0x801CAD20..0x801D5500`
// ===========================================================================
//
// Two pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr`, a branch or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x801CAD20 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801CAD20`.
/// - Address: `0x801CAD20`, extent `4` bytes, the single word `blr` at
///   `0x801CAD20`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x80429620` in slice `l11`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_801cad20() {}

// ---------------------------------------------------------------------------
// 0x801D5500 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801D5500`.
/// - Address: `0x801D5500`, extent `4` bytes, the single word `blr` at
///   `0x801D5500`; the preceding word is `b 0x801D4C40`
///   (the neighbouring body's tail branch) and the following word is zero.
/// - Table: pointer word at `0x8042E2D4` in slice `l11`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_801d5500() {}


// ===========================================================================
// Lane P50 (unreferenced `.text` slice `r16`) - six starts in
// `0x801D0CF0..0x801F3980`
// ===========================================================================
//
// Prologue-shaped starts that no data word names, each extent measured by
// recursive descent on `work/dol/main.elf` (conditional branches followed,
// `bcctrl` treated as a call). No ledger row or adapter is added.
// ---------------------------------------------------------------------------
// 0x801D0CF0 - disc-ID check with a retry state machine
// ---------------------------------------------------------------------------

/// Runs the disc-ID check in four modes and retries the whole sequence while
/// the helper reports status 3.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801D0CF0`.
/// - Address: `0x801D0CF0`, extent 552 bytes, ending at the `blr` at
///   `0x801D0F14`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: `0x8042A9DC = 0`; the body loops back to `0x801D0D18`:
///   `0x801AC440(0x80395B60, 64)`, `0x80429640 = 0`,
///   `0x801D2C20(0x80395B60, 0x801D0C10)`, spin while `0x80429640 == 0`, then
///   switch on `0x8042A9D8`: mode 2 clears the flag, calls
///   `0x801D25E0(0x801D0C10)`, spins, requires the mode to stay 1, calls
///   `0x801D36D0` and `0x801D0C30`, and maps status 0/2 through
///   `0x801B3B80`, status 3 to a retry and everything else to `0x801D0800`;
///   mode 1 accepts a return from `0x801DD8F0` whose first three bytes are
///   `RVT`, or otherwise compares 52 bytes of `0x80395B60` with
///   `0x80342498`; a mismatch stores `0x80429644 = 0`, calls
///   `0x801D06A0(0x0123456A, 0x801D0C20)`, spins, calls
///   `0x801AB2E0(0x80395BA0)` and `0x801B5FA0`, and passes a 64-bit
///   `(bus_clock>>2) * (180 + 60*(tick&7))` split across `r4/r5` plus
///   `0x801D0C00` to `0x801AB540`; all mode-1 paths then fill
///   `0x80395B60` with `0xFF` (`0x800046B4`), call `0x801AC4A0` and return;
///   other modes call `0x801D0800`.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every constant, call target and branch is literal; the names of the
/// check, the IDs and the retry status are inferred from the shape.
pub unsafe fn check_disc_bca_801d0cf0() {
    write_u32(0x8042_A9DC, 0);
    let mut finish_with_0800 = false;
    'retry: loop {
        platform::call2(0x801A_C440, 0x8039_5B60, 64);
        write_u32(0x8042_9640, 0);
        platform::call2(0x801D_2C20, 0x8039_5B60, 0x801D_0C10);
        while read_u32(0x8042_9640) == 0 {}
        let mode = read_u32(0x8042_A9D8);
        if mode == 2 {
            write_u32(0x8042_9640, 0);
            platform::call1(0x801D_25E0, 0x801D_0C10);
            while read_u32(0x8042_9640) == 0 {}
            if read_u32(0x8042_A9D8) != 1 {
                finish_with_0800 = true;
                break;
            }
            platform::call0(0x801D_36D0);
            let status = platform::guest_fn!(0x801D_0C30, fn() -> u32)();
            if status == 2 || status == 0 {
                platform::call0(0x801B_3B80);
                finish_with_0800 = true;
                break;
            }
            if status == 3 {
                continue 'retry;
            }
            finish_with_0800 = true;
            break;
        } else if mode == 1 {
            let mut matched = false;
            let id = platform::guest_fn!(0x801D_D8F0, fn() -> u32)();
            let id_view = Obj801d0cf0::at(id as usize);
            if id != 0
                && id_view.unk_0() == b'R'
                && id_view.unk_1() == b'V'
                && id_view.unk_2() == b'T'
            {
                matched = true;
            }
            if !matched {
                let mut different = false;
                for i in 0..13usize {
                    for k in 0..4usize {
                        let left = 0x8039_5B60usize + i * 4 + k;
                        let right = 0x8034_2498usize + i * 4 + k;
                        if read_u8(left) != read_u8(right) {
                            different = true;
                        }
                    }
                }
                if different {
                    write_u32(0x8042_9644, 0);
                    platform::call2(0x801D_06A0, 0x0123_456A, 0x801D_0C20);
                    while read_u32(0x8042_9644) == 0 {}
                    platform::call1(0x801A_B2E0, 0x8039_5BA0);
                    let tick = platform::guest_fn!(0x801B_5FA0, fn() -> u32)();
                    let span = (tick & 7).wrapping_mul(60).wrapping_add(180);
                    let clocks = read_u32(0x8000_00F8) >> 2;
                    let product = (clocks as u64).wrapping_mul(span as u64);
                    let low = product as u32;
                    let high = (product >> 32) as u32;
                    platform::call5(
                        0x801A_B540,
                        0x8039_5BA0,
                        low,
                        high,
                        low,
                        0x801D_0C00,
                    );
                }
            }
            platform::call3(0x8000_46B4, 0x8039_5B60, 255, 64);
            platform::call2(0x801A_C4A0, 0x8039_5B60, 64);
            break;
        } else {
            finish_with_0800 = true;
            break;
        }
    }
    if finish_with_0800 {
        platform::call0(0x801D_0800);
    }
}

// ---------------------------------------------------------------------------
// 0x801D0F20 - install the banner text-mode halfwords
// ---------------------------------------------------------------------------

/// Pushes one two-byte text-mode pair for each banner slot through
/// `0x802DEF74` and then resets the display through `0x801D0800`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801D0F20`.
/// - Address: `0x801D0F20`, extent 320 bytes, ending at the `blr` at
///   `0x801D105C`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: writes `0x8D`/`0x48` at `*(0x802F6AE0)+3`/`+4`; then ten
///   `0x802DEF74(id+0xA1, id+0xA0, n)` calls with `id` = `0x802F6AE4` (14),
///   `0x802F6AEC` (9), `0x802F6AF0` (+0x93/+0x92, 13), `0x802F6B00`
///   (+0x98/+0x97, 9), `0x802F6B04` (+0xAE/+0xAD, 10), `0x802F6B08`
///   (+0x9B/+0x9A, 9), `0x802F6B0C` (+0x9E/+0x9D, 13), `0x802F6B10`
///   (+0xA7/+0xA6, 5), `0x802F6B14` (+0x85/+0x84, 12); then writes
///   `0x8D`/`0x48` at `*(0x80429630)+2`/`+3`/`+0x17`/`+0x18` and calls
///   `0x802DEF74(*(0x80429634)+0x9A, +0x99, 13)`; finally `0x801D0800`.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every pointer, offset and length is literal; the "banner text" role
/// is inferred from the alternating `0x8D`/`0x48` pairs and the display reset.
pub unsafe fn patch_fatal_messages_and_show_801d0f20() {
    let handle = read_u32(0x802F_6AE0);
    let handle_view = Obj801d0f20::at(handle as usize);
    handle_view.set_unk_3(0x8D);
    handle_view.set_unk_4(0x48);

    let id = read_u32(0x802F_6AE4);
    platform::call3(0x802D_EF74, id + 0xA1, id + 0xA0, 14);
    let id = read_u32(0x802F_6AEC);
    platform::call3(0x802D_EF74, id + 0xA1, id + 0xA0, 9);
    let id = read_u32(0x802F_6AF0);
    platform::call3(0x802D_EF74, id + 0x93, id + 0x92, 13);
    let id = read_u32(0x802F_6B00);
    platform::call3(0x802D_EF74, id + 0x98, id + 0x97, 9);
    let id = read_u32(0x802F_6B04);
    platform::call3(0x802D_EF74, id + 0xAE, id + 0xAD, 10);
    let id = read_u32(0x802F_6B08);
    platform::call3(0x802D_EF74, id + 0x9B, id + 0x9A, 9);
    let id = read_u32(0x802F_6B0C);
    platform::call3(0x802D_EF74, id + 0x9E, id + 0x9D, 13);
    let id = read_u32(0x802F_6B10);
    platform::call3(0x802D_EF74, id + 0xA7, id + 0xA6, 5);
    let id = read_u32(0x802F_6B14);
    platform::call3(0x802D_EF74, id + 0x85, id + 0x84, 12);

    let pointer = read_u32(0x8042_9630);
    let pointer_view = Obj801d0f20Pointer::at(pointer as usize);
    pointer_view.set_unk_2(0x8D);
    pointer_view.set_unk_3(0x48);
    pointer_view.set_unk_17(0x8D);
    pointer_view.set_unk_18(0x48);
    let id = read_u32(0x8042_9634);
    platform::call3(0x802D_EF74, id + 0x9A, id + 0x99, 13);
    platform::call0(0x801D_0800);
}

// ---------------------------------------------------------------------------
// 0x801D50B0 - reserve `count` bytes at `offset` in a growable buffer
// ---------------------------------------------------------------------------

/// Grows the buffer's used length by the 4-byte-aligned `count` at `offset`,
/// zero-filling the new tail when the flag bit 0 is set, and returns the
/// aligned size (or 0 when the capacity is exceeded).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801D50B0`.
/// - Address: `0x801D50B0`, extent 208 bytes, ending at the `blr` at
///   `0x801D517C`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: `count` is replaced by 1 when zero and rounded up to four
///   bytes; flag bit 2 brackets the body with `0x801B2E60(this+0x20)` and
///   `0x801B2F40(this+0x20)`; `end = [this+0x3C]`, `room = end-offset`,
///   `new_end = size+offset`; `size == room` skips the store, `size < room`
///   stores `new_end`, otherwise `[this+0x40]` is the capacity: `new_end >
///   capacity` returns 0 and an in-capacity grow with flag bit 0 zero-fills
///   `end .. end+(size-room)` through `0x800046B4`; returns the aligned size.
///
/// # Arguments
/// * `this` - buffer object (r3).
/// * `offset` - current used offset (r4).
/// * `count` - requested bytes, 0 means 1 (r5).
///
/// # Returns
/// The 4-byte-aligned size, or 0 when it would exceed the capacity.
///
/// # Confidence
/// high - all three field offsets, both flag bits and the comparisons are
/// literal (`cmpl` makes them unsigned).
pub unsafe fn reserve_buffer_range_801d50b0(this: u32, offset: u32, count: u32) -> u32 {
    let obj801d50b0 = Obj801d50b0::at(this as usize);
    let mut size = count;
    if size == 0 {
        size = 1;
    }
    let flags = obj801d50b0.unk_38();
    size = size.wrapping_add(3) & !3;
    if flags & 4 != 0 {
        platform::call1(0x801B_2E60, this.wrapping_add(0x20));
    }
    let end = obj801d50b0.unk_3c();
    let new_end = size.wrapping_add(offset);
    let room = end.wrapping_sub(offset);
    let mut result = size;
    if size > room {
        let capacity = obj801d50b0.unk_40();
        if new_end.wrapping_sub(capacity) as i32 <= 0 {
            if obj801d50b0.unk_38() & 1 != 0 {
                let length = size.wrapping_sub(room);
                platform::call3(0x8000_46B4, end, 0, length);
            }
            obj801d50b0.set_unk_3c(new_end);
        } else {
            result = 0;
        }
    } else if size < room {
        obj801d50b0.set_unk_3c(new_end);
    }
    if obj801d50b0.unk_38() & 4 != 0 {
        platform::call1(0x801B_2F40, this.wrapping_add(0x20));
    }
    result
}

// ---------------------------------------------------------------------------
// 0x801D9D20 - advance the save/file state machine by one step
// ---------------------------------------------------------------------------

/// Runs the next step of the object's two-slot state machine and returns the
/// helper's status.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801D9D20`.
/// - Address: `0x801D9D20`, extent 468 bytes, ending at the `blr` at
///   `0x801D9EF0`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: zeroes the 16 stack words at `r1+8..r1+0x48`; `0x801DA550`
///   returning 0 yields `-128`; phase `+0x8A` must be 3 with `arg == 0` or 5
///   with `arg != 0`, else `-8`; kind `+0x88 == 1` waits on
///   `0x80227A40([this])`, sets phase `+0x89 = 7` and `+0x8A = 4/6`, then
///   converts the close status through `0x801DA570`. Kinds 2 and 3 run `0x80227A40([this])`,
///   `0x80227A40([this+4])`, `0x80227040(this+0x48, this+8)`, set phases
///   6/7/8, and for `arg == 0` call `0x801DA7B0(r1+8, this+0x48)` and
///   `0x80226E90(r1+8)`. Only success advances to 9/4. The default kind prints
///   `0x803435B0` through `0x8015F730` and returns `-8`.
///
/// # Arguments
/// * `this` - state object (r3).
/// * `arg` - selects the 3/5 phase pair (r4).
///
/// # Returns
/// The helper's status, `-8` or `-128`.
///
/// # Confidence
/// high - every phase byte and call is literal; the stack block is placed at
/// the original's `r1+8` slot so the callees see the same frame.
pub unsafe fn close_nand_safe_file_801d9d20(this: u32, arg: u32) -> u32 {
    let obj801d9d20 = Obj801d9d20::at(this as usize);
    let scratch = GuestLocal::at_frame(8, [0u32; 16]);
    let path = scratch.as_ptr() as u32;
    if platform::guest_fn!(0x801D_A550, fn() -> u32)() == 0 {
        return 0xFFFF_FF80;
    }
    let phase = obj801d9d20.unk_8a();
    let arm_ok = if phase == 3 {
        arg == 0
    } else if phase == 5 {
        arg != 0
    } else {
        false
    };
    if !arm_ok {
        return 0xFFFF_FFF8;
    }
    let kind = obj801d9d20.unk_88();
    if kind == 1 {
        let result = platform::call1(0x8022_7A40, obj801d9d20.unk_0());
        if result == 0 {
            obj801d9d20.set_unk_89(7);
            obj801d9d20.set_unk_8a(if arg == 0 { 4 } else { 6 });
        }
        return platform::call1(0x801D_A570, result);
    }
    if ((kind as u32).wrapping_add(254) & 0xFF) > 1 {
        platform::call1(0x8015_F730, 0x8034_35B0);
        return 0xFFFF_FFF8;
    }
    let result = platform::call1(0x8022_7A40, obj801d9d20.unk_0());
    if result != 0 {
        return platform::call1(0x801D_A570, result);
    }
    obj801d9d20.set_unk_89(6);
    let result = platform::call1(0x8022_7A40, obj801d9d20.unk_4());
    if result != 0 {
        return platform::call1(0x801D_A570, result);
    }
    obj801d9d20.set_unk_89(7);
    let result = platform::call2(0x8022_7040, this.wrapping_add(0x48), this.wrapping_add(8));
    if result != 0 {
        return platform::call1(0x801D_A570, result);
    }
    obj801d9d20.set_unk_89(8);
    let result = if arg == 0 {
        platform::call2(0x801D_A7B0, path, this.wrapping_add(0x48));
        let status = platform::call1(0x8022_6E90, path);
        if status == 0 {
            obj801d9d20.set_unk_89(9);
            obj801d9d20.set_unk_8a(4);
        }
        status
    } else {
        obj801d9d20.set_unk_8a(6);
        result
    };
    platform::call1(0x801D_A570, result)
}

// ---------------------------------------------------------------------------
// 0x801EC770 - clamp/normalise a 2D vector built from four integers
// ---------------------------------------------------------------------------

/// Converts four signed integers to singles, then emits a normalised 2D
/// vector with a zero dead-zone and a radial clamp.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801EC770`.
/// - Address: `0x801EC770`, extent 296 bytes, ending at the `blr` at
///   `0x801EC894`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: four `xoris 0x8000` + `0x4330000080000000` conversions give
///   `a = r4`, `b = r5`, `c = r6`, `d = r7` as singles; `len = frsp` of
///   `0x802E8868(a*a + b*b)`; `len <= c` stores `0.0` at both output words;
///   otherwise `len >= d` stores `(a/len, b/len)`; otherwise
///   `t = ((len-c)/(d-c))/len` and stores `(a*t, b*t)` at `r3+0`/`r3+4`.
///
/// # Arguments
/// * `out` - two-float destination (r3).
/// * `a`, `b` - the 2D components as signed integers (r4, r5).
/// * `c` - dead-zone radius (r6).
/// * `d` - normalised radius (r7).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the conversion idiom, square root call, constants (`0.0` at
/// `0x8042E348`, bias at `0x8042E368`) and all three arms are literal.
pub unsafe fn normalize_clamped_vector2_801ec770(out: u32, a: u32, b: u32, c: u32, d: u32) {
    let bias = f64::from_bits(0x4330_0000_8000_0000);
    let convert = |value: u32| {
        platform::fsubs(
            f64::from_bits((0x4330_0000u64 << 32) | (value ^ 0x8000_0000) as u64),
            bias,
        )
    };
    let fa = convert(a);
    let fb = convert(b);
    let fc = convert(c);
    let fd = convert(d);
    let sum = fa * fa + fb * fb;
    let length = platform::guest_fn!(0x802E_8868, fn(f64) -> f64)(sum as f64) as f32;
    if length <= fc {
        write_f32(out as usize, 0.0);
        write_f32(out as usize + 4, 0.0);
    } else if length >= fd {
        write_f32(out as usize, fa / length);
        write_f32(out as usize + 4, fb / length);
    } else {
        let t = ((length - fc) / (fd - fc)) / length;
        write_f32(out as usize, fa * t);
        write_f32(out as usize + 4, fb * t);
    }
}

// ---------------------------------------------------------------------------
// 0x801F3980 - start the delayed banner animation when its state allows
// ---------------------------------------------------------------------------

/// Checks the banner state bytes and starts the delayed animation callback
/// once; returns 1 when it started, 0 otherwise.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F3980`.
/// - Address: `0x801F3980`, extent 288 bytes, ending at the `blr` at
///   `0x801F3A9C`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: prints `0x803467B8` with `0x801F6A70`; under
///   `0x801B1140`/`0x801B1180` reads `(i8)0x803A3828` and requires 3, then
///   `0x803A312C == 0 && 0x803A312D == 0 && 0x803A312F == 4 &&
///   0x803A3130 == 6`; on success it stores `0x803A312D = 1` under the lock,
///   calls `0x801AB2E0(0x803A3830)` and `0x801B5F80`, and calls
///   `0x801AB5B0(0x803A3830, r3, r4, 0, 0, 20*((bus_clock>>2)/100),
///   0x801F1C80)`; returns 1.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// `1` when the animation was started, `0` otherwise.
///
/// # Confidence
/// high - all bytes, constants and the `/100` magic `0x10624DD3` are literal;
/// the "banner animation" role is inferred from the callback and the strings.
pub unsafe fn start_wud_periodic_alarm_801f3980() -> u32 {
    platform::call1(0x801F_6A70, 0x8034_67B8);
    let mut result = 0u32;
    let token = platform::guest_fn!(0x801B_1140, fn() -> u32)();
    let state = read_u8(0x803A_3828) as i8 as i32;
    platform::call1(0x801B_1180, token);
    if state != 3 {
        return result;
    }
    let token = platform::guest_fn!(0x801B_1140, fn() -> u32)();
    let blocked = read_u8(0x803A_312C) == 0
        && read_u8(0x803A_312D) == 0
        && read_u8(0x803A_312F) == 4
        && read_u8(0x803A_3130) == 6;
    platform::call1(0x801B_1180, token);
    if !blocked {
        return result;
    }
    let token = platform::guest_fn!(0x801B_1140, fn() -> u32)();
    write_u8(0x803A_312D, 1);
    platform::call1(0x801A_B2E0, 0x803A_3830);
    let pair = platform::guest_fn!(0x801B_5F80, fn() -> u64)();
    let first = (pair >> 32) as u32;
    let second = pair as u32;
    let clocks = read_u32(0x8000_00F8) >> 2;
    let hundredths = ((clocks as u64 * 0x1062_4DD3u64) >> 32) as u32;
    let size = (hundredths >> 6).wrapping_mul(20);
    platform::call7(
        0x801A_B5B0,
        0x803A_3830,
        first,
        second,
        0,
        0,
        size,
        0x801F_1C80,
    );
    platform::call1(0x801B_1180, token);
    result = 1;
    result
}

// ===========================================================================
// Lane P83 (unreferenced `.text` slice `v13`) - six empty leaves in
// `0x801CDA00..0x801F6A38`
// ===========================================================================
//
// Prologue-shaped starts that no data word names, re-read from
// `work/dol/main.elf`. Each body is exactly one `bclr 20,0` (`0x4E800020`);
// the preceding word is an unconditional tail branch (or a CR-setup plus
// tail branch) from the neighbouring body, and the following word is zero
// (or the next body's first instruction). No argument is invented.
// ---------------------------------------------------------------------------
// 0x801CDA00 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801CDA00`.
/// - Address: `0x801CDA00`, extent `4` bytes, the single word `blr` at
///   `0x801CDA00`; the preceding word is `b 0x801D3280` and the following
///   words are zero up to the next body at `0x801CDA10`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_801cda00() {}

// ---------------------------------------------------------------------------
// 0x801D552C - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801D552C`.
/// - Address: `0x801D552C`, extent `4` bytes, the single word `blr` at
///   `0x801D552C`; the preceding word is `b 0x801D5310` and the following
///   word at `0x801D5530` starts the next body.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by a new function prologue.
pub unsafe fn noop_801d552c() {}

// ---------------------------------------------------------------------------
// 0x801CFA4C - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801CFA4C`.
/// - Address: `0x801CFA4C`, extent `4` bytes, the single word `blr` at
///   `0x801CFA4C`; the preceding word is `b 0x801D3870` and the following
///   word at `0x801CFA50` starts the next body (`li r3,1`).
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by an unconditional
/// tail branch so there is no fall-through from the neighbour.
pub unsafe fn noop_801cfa4c() {}

// ---------------------------------------------------------------------------
// 0x801E0E30 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801E0E30`.
/// - Address: `0x801E0E30`, extent `4` bytes, the single word `blr` at
///   `0x801E0E30`; the preceding word is `b 0x801FF660` and the following
///   words are zero up to the next body at `0x801E0E40`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_801e0e30() {}

// ---------------------------------------------------------------------------
// 0x801F5250 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F5250`.
/// - Address: `0x801F5250`, extent `4` bytes, the single word `blr` at
///   `0x801F5250`; the preceding words are `crxor 6,6,6` and `b 0x801F6A70`,
///   and the following words are zero up to the next body at `0x801F5260`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_801f5250() {}

// ---------------------------------------------------------------------------
// 0x801F6A38 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F6A38`.
/// - Address: `0x801F6A38`, extent `4` bytes, the single word `blr` at
///   `0x801F6A38`; the preceding words are `crxor 6,6,6` and `b 0x801F6A70`,
///   and the following words are zero up to the next body at `0x801F6A40`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_801f6a38() {}

// ===========================================================================
// Lane P95 (deferred slice `work/phase15/deferred/d06.tsv`) - 0x801FEEC0
// ===========================================================================
//
// A 356-byte event dispatcher with two tag arms (`11`/`12`), a debug default,
// and a final virtual dispatch through `0x803D1948+0x224`. The extent was
// walked to the body's own `bclr 20,0`; the preceding word is the tail
// `bcctr 20,0` at `0x801FEEC4`.

// ---------------------------------------------------------------------------
// 0x801FEEC0 - route a decoded event record by its `+0x10` tag
// ---------------------------------------------------------------------------

/// Routes one event record: tags `11` and `12` update the parser/decode state
/// and dispatch the record through the global handler at `0x803D1948+0x224`;
/// every other tag only dispatches.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801FEEC0`.
/// - Address: `0x801FEEC0`, extent 356 bytes, ending at the `bclr 20,0` at
///   `0x801FF020`; the preceding word is the tail `bcctr 20,0` at
///   `0x801FEEC4`.
/// - Table: none - no data word names the address; `work/phase15/deferred/d06.tsv`
///   lists it as a deferred start.
/// - Observed: `lhz tag,[record+0x10]`; `tag == 12` runs the `this+8` parse
///   path (`0x801FA3A4`, then `0x80210100(byte)` and `0x80200000(this)` when
///   `[this+0x1C] != 3`); `tag == 11` runs the `record+8` parse path
///   (`0x801FA3A4`, then either `0x8020FF70(record+8, u16[record+0xE], r1+8)`
///   and, when its byte result is zero, `0x80200080(this, byte, u16[record+0xE],
///   0, u8[record+0x12], u8[record+0x13])` plus the `0x803D1948+0x214+byte`
///   store, or records the `[this+0x16]` marker); other tags check
///   `u8[0x8042AB98]` against `5` and call `0x801F9D10(1284, 0x80347AD0)`.
///   Both arms then call `0x80200190`; the final dispatch loads
///   `[0x803D1948+0x224]` and calls it with `(tag, r1+0x10, 0x803D1948)`.
///
/// # Arguments
/// * `this` - parser/state object (r3).
/// * `record` - event record whose `+0x10` halfword is the tag (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every tag test, call, stack offset and store is literal; the event
/// record's field meanings and the final handler's role are inferred from the
/// dispatch.
pub unsafe fn handle_bta_hh_device_event_801feec0(this: u32, record: u32) {
    let record_view = Obj801feec0::at(record as usize);
    let obj801feec0_this = Obj801feec0This::at(this as usize);
    let event = GuestLocal::at_frame_unwritten(0x10, [0u8; 8]);
    let event_ptr = event.as_ptr() as u32;
    let event_ptr_view = Obj801feec0EventPtr::at(event_ptr as usize);
    let scratch = GuestLocal::at_frame_unwritten(8, [0u8; 8]);
    let scratch_ptr = scratch.as_ptr() as u32;
    event_ptr_view.set_unk_6(6);
    event_ptr_view.set_unk_7(0xFF);

    let tag = record_view.unk_10() as u32;
    match tag {
        11 => {
            platform::call2(0x801F_A3A4, event_ptr, record.wrapping_add(8));
            let marker = obj801feec0_this.unk_16();
            if marker == 0xFF {
                let result = platform::call3(
                    0x8020_FF70,
                    record.wrapping_add(8),
                    record_view.unk_e() as u32,
                    scratch_ptr,
                );
                if result & 0xFF == 0 {
                    let byte = read_u8(scratch_ptr as usize);
                    event_ptr_view.set_unk_6(0);
                    // observed 0x801FEF4C: `stb r4,0x17(r1)` publishes the handle.
                    event_ptr_view.set_unk_7(byte);
                    platform::call6(
                        0x8020_0080,
                        this,
                        byte as u32,
                        record_view.unk_e() as u32,
                        0,
                        record_view.unk_12() as u32,
                        record_view.unk_13() as u32,
                    );
                    let index = read_u8(scratch_ptr as usize) as usize;
                    write_u8(
                        0x803D_1948 + index + 0x214,
                        obj801feec0_this.unk_12(),
                    );
                }
            } else {
                event_ptr_view.set_unk_7(marker);
                event_ptr_view.set_unk_6(0);
            }
            platform::call0(0x8020_0190);
        }
        12 => {
            event_ptr_view.set_unk_7(record_view.unk_6() as u8);
            platform::call2(0x801F_A3A4, event_ptr, this.wrapping_add(8));
            if obj801feec0_this.unk_1c() != 3 {
                let result = platform::call1(
                    0x8021_0100,
                    event_ptr_view.unk_7() as u32,
                );
                if result & 0xFF == 0 {
                    event_ptr_view.set_unk_6(0);
                    platform::call1(0x8020_0000, this);
                }
            }
        }
        _ => {
            if read_u8(crate::boot::entry::SDA1_BASE - 0x4AE8) >= 5 {
                platform::call2(0x801F_9D10, 1284, 0x8034_7AD0);
            }
        }
    }

    let table = 0x803D_1948usize;
    let table_view = Obj801feec0Table::at(table);
    let method = table_view.unk_224();
    platform::call3(
        method as usize,
        record_view.unk_10() as u32,
        event_ptr,
        table as u32,
    );
}

/// Writes `1`, `0`, `0` to three caller pointers.
///
/// # Original (untabled)
/// - Address: `0x801c46e4`, extent 24 bytes, ending at `0x801c46f8`; no `functions.tsv` row.
/// - Observed: `li r0,1` / `stw r0,0x0(r5)` / `li r0,0` / `stw r0,0x0(r6)` /
///   `stb r0,0x0(r7)` / `blr`.
///
/// # Arguments
/// - `word_a`, `word_b`: word outputs, written `1` and `0`.
/// - `byte_c`: byte output, written `0`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// All three pointers must be writable.
///
/// # Confidence
/// high - the six instructions are literal.
pub unsafe fn write_default_flags_801c46e4(_this: usize, _unused: usize, word_a: usize, word_b: usize, byte_c: usize) {
    crate::platform::write_u32(word_a, 1);
    crate::platform::write_u32(word_b, 0);
    crate::platform::write_u8(byte_c, 0);
}

/// Splits the flag word at `+0x1C` into two enumerations and a small tag code.
///
/// # Original (untabled)
/// - Address: `0x801C44F8`, extent 100 bytes, ending at `blr` at `0x801C4558`.
/// - Observed: `rlwinm ...,23,31,31` (bit 8) into `r5`, promoted to `2` when bit 30
///   is set; `rlwinm ...,22,29,31` (bits 7..9) into `r6`; that value maps
///   `1 -> 6`, `3 -> 14`, else `0` into the byte at `r7`.
/// # Returns
/// nothing; all three outputs are `r5`/`r6`/`r7`.
/// # Confidence
/// high - every mask, store and compare is literal.
pub unsafe fn decode_bit_fields_801c44f8(this: usize, _unused: u32, out1: usize, out2: usize, out3: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    let w = obj801c44f8.unk_1c();
    let mut first = (w >> 9) & 1;
    if first == 1 && w >> 31 != 0 {
        first = 2;
    }
    write_u32(out1, first);
    let mode = (w >> 10) & 7;
    write_u32(out2, mode);
    let tag = match mode {
        1 => 6,
        3 => 14,
        _ => 0,
    };
    write_u8(out3, tag);
}

/// Splits the `+0x1C` word into a flag (bit 13) and a 3-bit code (bits 14-16),
/// writes them to the two word outputs and clears the byte output.
///
/// # Original (untabled)
/// - Extent: `0x801C455C..0x801C4580` (36 bytes), ends at `bclr 20,0`.
/// - observed: `lwz r4,0x1C(r3)` / `rlwinm r4,r4,19,31,31` /
///   `stw r4,0(r5)`; `lwz r3,0x1C(r3)` / `rlwinm r3,r3,18,29,31` /
///   `stw r3,0(r6)`; `li r0,0` / `stb r0,0(r7)`.
///
/// # Arguments
/// - `this`: object read at `+0x1C`.
/// - `first`: word output for `(v >> 13) & 1`.
/// - `second`: word output for `(v >> 14) & 7`.
/// - `third`: byte output, always `0`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the two rotations and the zero byte are literal.
pub unsafe fn extract_bitfield_801c455c(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_1c() >> 13) & 0x1);
    write_u32(second, (obj801c44f8.unk_1c() >> 14) & 0x7);
    write_u8(third, (0) as u8);
}

/// Bit-field sibling of [`extract_bitfield_801c455c`] shifted up by four bits: bit 17 and the
/// 3-bit code at bits 18-20.
///
/// # Original (untabled)
/// - Extent: `0x801C4580..0x801C45A4` (36 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm r4,r4,15,31,31` / `rlwinm r3,r3,14,29,31` / `stb 0`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - same shape as [`extract_bitfield_801c455c`].
pub unsafe fn extract_bitfield_801c4580(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_1c() >> 17) & 0x1);
    write_u32(second, (obj801c44f8.unk_1c() >> 18) & 0x7);
    write_u8(third, (0) as u8);
}

/// Splits the `+0x1C` word into bit 21, the 3-bit code at bits 22-24 and the
/// 5-bit field at bits 25-29.
///
/// # Original (untabled)
/// - Extent: `0x801C45A4..0x801C45CC` (40 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm 11,31,31` / `rlwinm 10,29,31` / `rlwinm 7,27,31`, each
///   followed by a store to `r5`, `r6` and `r7`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three rotations are literal.
pub unsafe fn extract_bitfield_801c45a4(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_1c() >> 21) & 0x1);
    write_u32(second, (obj801c44f8.unk_1c() >> 22) & 0x7);
    write_u8(third, ((obj801c44f8.unk_1c() >> 25) & 0x1F) as u8);
}

/// Splits the `+0x3C` word into bit 31, the 3-bit code at bits 29-31 and the
/// 5-bit field at bits 27-31.
///
/// # Original (untabled)
/// - Extent: `0x801C45CC..0x801C45F4` (40 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm r0,r0,0,31,31` / `rlwinm 31,29,31` / `rlwinm 28,27,31`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - `SH=0` masks the low bit directly.
pub unsafe fn extract_bitfield_801c45cc(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, obj801c44f8.unk_3c() & 0x1);
    write_u32(second, (obj801c44f8.unk_3c() >> 1) & 0x7);
    write_u8(third, ((obj801c44f8.unk_3c() >> 4) & 0x1F) as u8);
}

/// Bit-field reader on `+0x3C`: bit 9, the 3-bit code at bits 10-12 and the
/// 5-bit field at bits 13-17.
///
/// # Original (untabled)
/// - Extent: `0x801C45F4..0x801C461C` (40 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm 23,31,31` / `rlwinm 22,29,31` / `rlwinm 19,27,31`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three rotations are literal.
pub unsafe fn extract_bitfield_801c45f4(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_3c() >> 9) & 0x1);
    write_u32(second, (obj801c44f8.unk_3c() >> 10) & 0x7);
    write_u8(third, ((obj801c44f8.unk_3c() >> 13) & 0x1F) as u8);
}

/// Bit-field reader on `+0x3C`: bit 18, the 3-bit code at bits 19-21 and the
/// 5-bit field at bits 22-26.
///
/// # Original (untabled)
/// - Extent: `0x801C461C..0x801C4644` (40 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm 14,31,31` / `rlwinm 13,29,31` / `rlwinm 10,27,31`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three rotations are literal.
pub unsafe fn extract_bitfield_801c461c(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_3c() >> 18) & 0x1);
    write_u32(second, (obj801c44f8.unk_3c() >> 19) & 0x7);
    write_u8(third, ((obj801c44f8.unk_3c() >> 22) & 0x1F) as u8);
}

/// Bit-field reader on `+0x3C` for bit 27 and bits 28-30, then on `+0x5C` for
/// bits 27-31.
///
/// # Original (untabled)
/// - Extent: `0x801C4644..0x801C466C` (40 bytes), ends at `bclr 20,0`.
/// - observed: `lwz r0,0x3C(r3)` twice with `rlwinm 5,31,31` and
///   `rlwinm 4,29,31`, then `lwz r0,0x5C(r3)` with `rlwinm 0,27,31`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the field change at the third read is explicit.
pub unsafe fn extract_bitfield_801c4644(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_3c() >> 27) & 0x1);
    write_u32(second, (obj801c44f8.unk_3c() >> 28) & 0x7);
    write_u8(third, (obj801c44f8.unk_5c() & 0x1F) as u8);
}

/// Bit-field reader on `+0x5C`: bit 5, the 3-bit code at bits 6-8 and the 5-bit
/// field at bits 9-13.
///
/// # Original (untabled)
/// - Extent: `0x801C466C..0x801C4694` (40 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm 27,31,31` / `rlwinm 26,29,31` / `rlwinm 23,27,31`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three rotations are literal.
pub unsafe fn extract_bitfield_801c466c(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_5c() >> 5) & 0x1);
    write_u32(second, (obj801c44f8.unk_5c() >> 6) & 0x7);
    write_u8(third, ((obj801c44f8.unk_5c() >> 9) & 0x1F) as u8);
}

/// Bit-field reader on `+0x5C`: bit 14, the 3-bit code at bits 15-17 and the
/// 5-bit field at bits 18-22.
///
/// # Original (untabled)
/// - Extent: `0x801C4694..0x801C46BC` (40 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm 18,31,31` / `rlwinm 17,29,31` / `rlwinm 14,27,31`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three rotations are literal.
pub unsafe fn extract_bitfield_801c4694(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_5c() >> 14) & 0x1);
    write_u32(second, (obj801c44f8.unk_5c() >> 15) & 0x7);
    write_u8(third, ((obj801c44f8.unk_5c() >> 18) & 0x1F) as u8);
}

/// Bit-field reader on `+0x5C`: bit 23, the 3-bit code at bits 24-26 and the
/// 5-bit field at bits 27-31.
///
/// # Original (untabled)
/// - Extent: `0x801C46BC..0x801C46E4` (40 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm 9,31,31` / `rlwinm 8,29,31` / `rlwinm 5,27,31`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three rotations are literal.
pub unsafe fn extract_bitfield_801c46bc(this: usize, _unused: usize, first: usize, second: usize, third: usize) {
    let obj801c44f8 = Obj801c44f8::at(this);
    write_u32(first, (obj801c44f8.unk_5c() >> 23) & 0x1);
    write_u32(second, (obj801c44f8.unk_5c() >> 24) & 0x7);
    write_u8(third, ((obj801c44f8.unk_5c() >> 27) & 0x1F) as u8);
}

/// Tail-calls `0x802034FC` on the object embedded at `+8`.
///
/// # Original (untabled)
/// - Extent: `0x801FADB0..0x801FADB8` (8 bytes); ends at `b 0x802034FC`.
/// - observed: `addi r3,r3,8` / `b`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - two instructions.
pub unsafe fn forward_to_btm_setlocaldevicename_801fadb0(this: usize) -> u32 {
    platform::call1(0x8020_34FC, (this + 8) as u32)
}

/// Dispatches through the global function pointer at `0x803D1798` with
/// `r3 = 3`, `r4 = 0`.
///
/// # Original (untabled)
/// - Extent: `0x801FB834..0x801FB84C` (24 bytes), ends at `bcctr 20,0`.
/// - observed: `lis r4,0x803D` / `li r3,3` / `lwz r12,0x1798(r4)` / `li r4,0` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Returns
/// The dispatched function's `r3`.
///
/// # Confidence
/// high - the constant pointer load and the two argument words are literal.
pub unsafe fn call_indirect_801fb834() -> u32 {
    let dispatch = read_u32(0x803D_1798) as usize;
    platform::call2(dispatch, 3, 0)
}

/// Dispatches through the global function pointer at `0x803D1798` with
/// `r3 = 4`, `r4 = 0`.
///
/// # Original (untabled)
/// - Extent: `0x801FBB28..0x801FBB40` (24 bytes), ends at `bcctr 20,0`.
/// - observed: same shape as [`call_indirect_801fb834`] with `li r3,4`.
///
/// # Returns
/// The dispatched function's `r3`.
///
/// # Confidence
/// high - only the selector differs.
pub unsafe fn call_indirect_801fbb28() -> u32 {
    let dispatch = read_u32(0x803D_1798) as usize;
    platform::call2(dispatch, 4, 0)
}

/// Pure tail branch to `0x80204AF4` with `r3` passed through.
///
/// # Original (untabled)
/// - Extent: `0x801FC038..0x801FC03C` (4 bytes); the single word is
///   `b 0x80204AF4`.
/// - observed: `48008ABC b 0x80204AF4`.
///
/// # Returns
/// The target's `r3`.
///
/// # Confidence
/// high - one branch word.
pub unsafe fn forward_to_btm_cancelremotedevicename_801fc038(this: usize) -> u32 {
    platform::call1(0x8020_4AF4, this as u32)
}

/// Constant leaf: returns `11`.
///
/// # Original (untabled)
/// - Extent: `0x801FC2F4..0x801FC2FC` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,11`.
///
/// # Returns
/// `11`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_11_801fc2f4() -> u32 {
    11
}

/// Publishes the `+0x08` byte and the `+0x0A` halfword into the static boot
/// record, or, when the `+0x0C` byte is set, tail-calls `0x801FA88C`.
///
/// # Original (untabled)
/// - Extent: `0x801FC444..0x801FC470` (44 bytes); the taken arm ends at
///   `b 0x801FA88C`, the other at `b 0x801FC480`.
/// - observed: `lbz r0,0xC(r3)` / `cmpi` / `bc 12,2,0x801FC470`; the publish arm
///   uses `lis r4,0x803D` / `addi r4,r4,0x1814` with `stb r0,0x6C(r4)` and
///   `sth r0,0x70(r4)`, then `li r3,0` / `b 0x801FC480`; the other arm loads
///   `0x803D1814 + 0x54` into `r3` and branches to `0x801FA88C`.
///
/// # Arguments
/// - `this`: source record with the byte at `+0x08` and the halfword at `+0x0A`.
///
/// # Returns
/// Nothing; both paths are tail branches.
///
/// # Confidence
/// medium-high - the stores and both branch targets are literal; the record's
/// role is inferred from the `0x803D1814` block being the boot settings area.
pub unsafe fn stage_block_fields_801fc444(this: usize) {
    let obj801fc444 = Obj801fc444::at(this);
    if obj801fc444.unk_c() == 0 {
        platform::call1(0x801F_A88C, 0x803D_1868u32);
        return;
    }
    let block: usize = 0x803D_1814;
    let block_view = Obj801fc444Block::at(block);
    block_view.set_unk_6c(obj801fc444.unk_8());
    block_view.set_unk_70(obj801fc444.unk_a());
    platform::call1(0x801F_C480, 0);
}

/// Tail-calls `0x801FD83C` on the object embedded at `+8` with `r4 = 1`.
///
/// # Original (untabled)
/// - Extent: `0x801FDE4C..0x801FDE58` (12 bytes); ends at `b 0x801FD83C`.
/// - observed: `li r4,1` / `addi r3,r3,8` / `b`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - three instructions.
pub unsafe fn forward_to_bta_dm_pm_set_mode_801fde4c(this: usize) -> u32 {
    platform::call2(0x801F_D83C, (this + 8) as u32, 1)
}

/// Dispatches through slot `+0x224` of the static object at `0x803D1948` with
/// `r3 = 10`, `r4 = this`, `r5 = 0x803D1948`.
///
/// # Original (untabled)
/// - Extent: `0x801FEEA4..0x801FEEC0` (28 bytes), ends at `bcctr 20,0`.
/// - observed: `lis r5,0x803D` / `mr r4,r3` / `addi r5,r5,0x1948` / `li r3,10` /
///   `lwz r12,0x224(r5)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Returns
/// The dispatched function's `r3`.
///
/// # Confidence
/// high - the three argument words and the slot are literal.
pub unsafe fn dispatch_event_code_10_801feea4(this: usize) -> u32 {
    let dispatch = Dat803d1948::at(0x803D_1948).unk_224() as usize;
    platform::call3(dispatch, 10, this as u32, 0x803D_1948)
}

/// Returns `base + 0x120`.
///
/// # Original (untabled)
/// - Address `0x801FFE44`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE48`; the preceding word `0x801FFE40` is also `bclr 20,0`.
/// - Observed: `addi r3,r4,0x120`; `bclr 20,0` - the offset is applied to
///   `r4`, not to `r3`.
/// - Ghidra: none - no `functions.tsv` row for `0x801FFE44`.
///
/// # Returns
/// `base + 0x120`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_120_801ffe44(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x120)
}

/// Returns `base + 0x138`.
///
/// # Original (untabled)
/// - Address `0x801FFE4C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE50`; the preceding word `0x801FFE48` is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x138`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x138`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_138_801ffe4c(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x138)
}

/// Returns `base + 0x14C`.
///
/// # Original (untabled)
/// - Address `0x801FFE54`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE58`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x14C`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x14C`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_14c_801ffe54(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x14C)
}

/// Returns `base + 0x164`.
///
/// # Original (untabled)
/// - Address `0x801FFE5C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE60`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x164`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x164`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_164_801ffe5c(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x164)
}

/// Returns `base + 0x178`.
///
/// # Original (untabled)
/// - Address `0x801FFE64`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE68`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x178`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x178`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_178_801ffe64(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x178)
}

/// Returns `base + 0x190`.
///
/// # Original (untabled)
/// - Address `0x801FFE6C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE70`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x190`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x190`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_190_801ffe6c(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x190)
}

/// Returns `base + 0x1A8`.
///
/// # Original (untabled)
/// - Address `0x801FFE74`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE78`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x1A8`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x1A8`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_1a8_801ffe74(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x1A8)
}

/// Returns `base + 0x1BC`.
///
/// # Original (untabled)
/// - Address `0x801FFE7C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE80`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x1BC`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x1BC`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_1bc_801ffe7c(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x1BC)
}

/// Returns `base + 0x1D4`.
///
/// # Original (untabled)
/// - Address `0x801FFE84`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE88`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x1D4`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x1D4`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_1d4_801ffe84(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x1D4)
}

/// Returns `base + 0x1F0`.
///
/// # Original (untabled)
/// - Address `0x801FFE8C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE90`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x1F0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x1F0`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_1f0_801ffe8c(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x1F0)
}

/// Returns `base + 0x204`.
///
/// # Original (untabled)
/// - Address `0x801FFE94`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFE98`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x204`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x204`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_204_801ffe94(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x204)
}

/// Returns `base + 0x21C`.
///
/// # Original (untabled)
/// - Address `0x801FFE9C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFEA0`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x21C`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x21C`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_21c_801ffe9c(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x21C)
}

/// Returns `base + 0x238`.
///
/// # Original (untabled)
/// - Address `0x801FFEA4`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFEA8`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x238`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x238`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_238_801ffea4(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x238)
}

/// Returns `base + 0x250`.
///
/// # Original (untabled)
/// - Address `0x801FFEAC`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFEB0`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x250`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x250`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_250_801ffeac(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x250)
}

/// Returns `base + 0x268`.
///
/// # Original (untabled)
/// - Address `0x801FFEB4`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x801FFEB8`; the preceding word is `bclr 20,0`.
/// - Observed: `addi r3,r4,0x268`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `base + 0x268`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_268_801ffeb4(_this: u32, base: u32) -> u32 {
    base.wrapping_add(0x268)
}

/// Stores zero to the word at `param_4` and returns nothing.
///
/// # Original (untabled)
/// - Address: `0x801C3FC8`, extent 12 bytes, ending at the `blr` at
///   `0x801C3FD0`; no `functions.tsv` row.
/// - Data word: `0x80340F74` (slots 2 to 5 of the jump table at `0x80340F6C`
///   all hold this address: `0x80340F74`, `0x80340F78`, `0x80340F7C`,
///   `0x80340F80`; slots 0/1 are the distinct arms `0x801C3FA8`/`0x801C3FB8`).
/// - Observed: `li r0,0` / `stw r0,0(r4)` / `blr`; `r3` is never read.
///
/// # Arguments
/// * `_this` - `r3`, unused.
/// * `out` - destination word (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three instructions and the four table pointers are literal.
pub unsafe fn clear_word_801c3fc8(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Sets `+0x6` of the small-data object at `r13 - 0x4DEC` to `5` and clears
/// the halfword at `param_3 + 2`.
///
/// # Original (untabled)
/// - Address: `0x801CA624`, extent 24 bytes, ending at the `blr` at
///   `0x801CA638`; no `functions.tsv` row.
/// - Data word: `0x803414E8` (slot 2 of the jump table at `0x803414E0`;
///   slots 0/1 are the `3` and `4` setters `0x801CA604`/`0x801CA614`, which
///   both branch into this body's `li r0,0` tail at `0x801CA630`).
/// - Observed: `lwz r3,-0x4DEC(r13)` (`0x8042A894`); `li r0,5`;
///   `sth r0,6(r3)`; `li r0,0`; `sth r0,2(r5)`; `blr`. Of the argument
///   registers only `r5` is read.
///
/// # Arguments
/// * `_param_1`, `_param_2` - `r3`/`r4`, unused.
/// * `param_3` - object whose `+0x2` halfword is cleared (r5).
///
/// # Side effects
/// Writes `5` at `0x8042A894 + 6` and `0` at `param_3 + 2`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the r13 offset, both halfword stores and the register use are
/// literal.
pub unsafe fn set_state_five_801ca624(_param_1: usize, _param_2: usize, param_3: usize) {
    let param_3_view = Obj801ca624Param3::at(param_3);
    let slot = (crate::engine::globals::SDA_BASE - 0x4DEC) as usize;
    let global = crate::platform::read_u32(slot) as usize;
    let global_view = Obj801ca624::at(global);
    global_view.set_unk_6(5);
    param_3_view.set_unk_2(0);
}

/// Returns `param_2.wrapping_add(0x108)` (`264`).
///
/// # Original (untabled)
/// - Address: `0x801FFE3C`, extent 8 bytes, ending at the `blr` at
///   `0x801FFE40`; no `functions.tsv` row.
/// - Data word: `0x80347F74` (slot 2 of the table at `0x80347F6C`; the
///   neighbouring arms at `0x801FFE44` and `0x801FFE4C` add `0x120` and
///   `0x138`).
/// - Observed: `addi r3,r4,264` / `blr`; `r3` is never read.
///
/// # Arguments
/// * `_this` - `r3`, unused.
/// * `param_2` - base object (`r4`).
///
/// # Returns
/// `param_2 + 0x108` in `r3`.
///
/// # Confidence
/// high - single literal addend.
pub unsafe fn get_addr_108_801ffe3c(_this: usize, param_2: usize) -> usize {
    param_2.wrapping_add(0x108)
}
