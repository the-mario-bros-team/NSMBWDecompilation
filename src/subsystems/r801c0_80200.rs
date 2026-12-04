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

use crate::platform::{
    self, read_u8, read_u16, read_u32, write_f32, write_u8, write_u32, GuestLocal,
};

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
pub unsafe fn fn_801cad20() {}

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
pub unsafe fn fn_801d5500() {}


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
pub unsafe fn fn_801d0cf0() {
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
            if id != 0
                && read_u8(id as usize) == b'R'
                && read_u8(id as usize + 1) == b'V'
                && read_u8(id as usize + 2) == b'T'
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
pub unsafe fn fn_801d0f20() {
    let handle = read_u32(0x802F_6AE0);
    write_u8(handle as usize + 3, 0x8D);
    write_u8(handle as usize + 4, 0x48);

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
    write_u8(pointer as usize + 2, 0x8D);
    write_u8(pointer as usize + 3, 0x48);
    write_u8(pointer as usize + 0x17, 0x8D);
    write_u8(pointer as usize + 0x18, 0x48);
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
pub unsafe fn fn_801d50b0(this: u32, offset: u32, count: u32) -> u32 {
    let mut size = count;
    if size == 0 {
        size = 1;
    }
    let flags = read_u32(this as usize + 0x38);
    size = size.wrapping_add(3) & !3;
    if flags & 4 != 0 {
        platform::call1(0x801B_2E60, this.wrapping_add(0x20));
    }
    let end = read_u32(this as usize + 0x3C);
    let new_end = size.wrapping_add(offset);
    let room = end.wrapping_sub(offset);
    let mut result = size;
    if size > room {
        let capacity = read_u32(this as usize + 0x40);
        if new_end <= capacity {
            if read_u32(this as usize + 0x38) & 1 != 0 {
                let length = size.wrapping_sub(room);
                platform::call3(0x8000_46B4, end, 0, length);
            }
            write_u32(this as usize + 0x3C, new_end);
        } else {
            result = 0;
        }
    } else if size < room {
        write_u32(this as usize + 0x3C, new_end);
    }
    if read_u32(this as usize + 0x38) & 4 != 0 {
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
///   returns `0x801DA570`; other kinds 0/2/3 run `0x80227A40([this])`,
///   `0x80227A40([this+4])`, `0x80227040(this+0x48, this+8)`, set phases
///   6/7/8, and for `arg == 0` call `0x801DA7B0(r1+8, this+0x48)` and
///   `0x80226E90(r1+8)` before phase 9/4 or 6; the default kind prints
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
pub unsafe fn fn_801d9d20(this: u32, arg: u32) -> u32 {
    let scratch = GuestLocal::at_frame(8, [0u32; 16]);
    if platform::guest_fn!(0x801D_A550, fn() -> u32)() == 0 {
        return 0xFFFF_FF80;
    }
    let phase = read_u8(this as usize + 0x8A);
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
    let kind = read_u8(this as usize + 0x88);
    if kind == 1 {
        if platform::call1(0x8022_7A40, read_u32(this as usize)) == 0 {
            write_u8(this as usize + 0x89, 7);
            write_u8(this as usize + 0x8A, if arg == 0 { 4 } else { 6 });
        }
        return platform::guest_fn!(0x801D_A570, fn() -> u32)();
    }
    if ((kind as u32).wrapping_add(254) & 0xFF) > 1 {
        platform::call1(0x8015_F730, 0x8034_35B0);
        return 0xFFFF_FFF8;
    }
    if platform::call1(0x8022_7A40, read_u32(this as usize)) != 0 {
        return platform::guest_fn!(0x801D_A570, fn() -> u32)();
    }
    write_u8(this as usize + 0x89, 6);
    if platform::call1(0x8022_7A40, read_u32(this as usize + 4)) != 0 {
        return platform::guest_fn!(0x801D_A570, fn() -> u32)();
    }
    write_u8(this as usize + 0x89, 7);
    if platform::call2(0x8022_7040, this.wrapping_add(0x48), this.wrapping_add(8)) != 0 {
        return platform::guest_fn!(0x801D_A570, fn() -> u32)();
    }
    write_u8(this as usize + 0x89, 8);
    if arg == 0 {
        platform::call2(
            0x801D_A7B0,
            scratch.as_ptr() as u32,
            this.wrapping_add(0x48),
        );
        if platform::call1(0x8022_6E90, scratch.as_ptr() as u32) == 0 {
            write_u8(this as usize + 0x89, 9);
            write_u8(this as usize + 0x8A, 4);
        } else {
            write_u8(this as usize + 0x8A, 6);
        }
    } else {
        write_u8(this as usize + 0x8A, 6);
    }
    platform::guest_fn!(0x801D_A570, fn() -> u32)()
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
pub unsafe fn fn_801ec770(out: u32, a: u32, b: u32, c: u32, d: u32) {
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
pub unsafe fn fn_801f3980() -> u32 {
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
pub unsafe fn fn_801cda00() {}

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
pub unsafe fn fn_801d552c() {}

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
pub unsafe fn fn_801cfa4c() {}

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
pub unsafe fn fn_801e0e30() {}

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
pub unsafe fn fn_801f5250() {}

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
pub unsafe fn fn_801f6a38() {}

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
pub unsafe fn fn_801feec0(this: u32, record: u32) {
    let event = GuestLocal::at_frame_unwritten(0x10, [0u8; 8]);
    let event_ptr = event.as_ptr() as u32;
    let scratch = GuestLocal::at_frame_unwritten(8, [0u8; 8]);
    let scratch_ptr = scratch.as_ptr() as u32;
    write_u8(event_ptr as usize + 6, 6);
    write_u8(event_ptr as usize + 7, 0xFF);

    let tag = read_u16(record as usize + 0x10) as u32;
    match tag {
        11 => {
            platform::call2(0x801F_A3A4, event_ptr, record.wrapping_add(8));
            let marker = read_u8(this as usize + 0x16);
            if marker == 0xFF {
                let result = platform::call3(
                    0x8020_FF70,
                    record.wrapping_add(8),
                    read_u16(record as usize + 0x0E) as u32,
                    scratch_ptr,
                );
                if result & 0xFF == 0 {
                    let byte = read_u8(scratch_ptr as usize);
                    write_u8(event_ptr as usize + 6, 0);
                    platform::call6(
                        0x8020_0080,
                        this,
                        byte as u32,
                        read_u16(record as usize + 0x0E) as u32,
                        0,
                        read_u8(record as usize + 0x12) as u32,
                        read_u8(record as usize + 0x13) as u32,
                    );
                    let index = read_u8(scratch_ptr as usize) as usize;
                    write_u8(
                        0x803D_1948 + index + 0x214,
                        read_u8(this as usize + 0x12),
                    );
                }
            } else {
                write_u8(event_ptr as usize + 7, marker);
                write_u8(event_ptr as usize + 6, 0);
            }
            platform::call0(0x8020_0190);
        }
        12 => {
            write_u8(
                event_ptr as usize + 7,
                read_u16(record as usize + 6) as u8,
            );
            platform::call2(0x801F_A3A4, event_ptr, this.wrapping_add(8));
            if read_u8(this as usize + 0x1C) != 3 {
                let result = platform::call1(
                    0x8021_0100,
                    read_u8(event_ptr as usize + 7) as u32,
                );
                if result & 0xFF == 0 {
                    write_u8(event_ptr as usize + 6, 0);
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
    let method = read_u32(table + 0x224);
    platform::call3(
        method as usize,
        read_u16(record as usize + 0x10) as u32,
        event_ptr,
        table as u32,
    );
}
