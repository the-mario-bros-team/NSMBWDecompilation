//! `dGameKeyCore_c`: 8 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B5B00
// ---------------------------------------------------------------------------

/// Constructs one `0x94`-byte state child of the list.
///
/// The child stores the child vtable at `+0x00`, its slot index at `+0x04`
/// and a null word at `+0x08`, then runs the field initialiser
/// [`fn_800b5b90`].
///
/// # Original
/// - Ghidra: `FUN_800b5b00` at `0x800B5B00` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5b00_FUN_800b5b00.c`
/// - observed: `*param_1 = &DAT_80315610;`, `param_1[1] = param_2;`,
///   `param_1[2] = 0;`, `FUN_800b5b90();` and `return param_1;`.
///
/// # Arguments
/// - `this`: fresh `0x94`-byte block.
/// - `index`: slot index stored at `+0x04`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable and index and fills the remaining fields.
///
/// # Safety
/// `this` must provide `0x94` writable bytes.
///
/// # Confidence
/// medium - the three stores and the return are literal; `0x800B5B90` is
/// printed without its receiver, which is recovered as `this`.
pub unsafe fn fn_800b5b00(this: usize, index: u32) -> usize {
    write_u32(this, 0x8031_5610);
    write_u32(this + 4, index);
    write_u32(this + 8, 0);
    // inferred: the export prints `FUN_800b5b90()` with no argument.
    fn_800b5b90(this);
    this
}

// ---------------------------------------------------------------------------
// 0x800B5B90
// ---------------------------------------------------------------------------

/// Initialises every field of a `0x94`-byte state child.
///
/// The layout is observed from the store list: three `r2` words supply the
/// triples at `+0x34`/`+0x38`/`+0x3C`, `+0x40`/`+0x44`/`+0x48`,
/// `+0x4C`/`+0x50`, `+0x54`/`+0x58`, `+0x5C`/`+0x60`, `+0x64`/`+0x68`,
/// `+0x6C`/`+0x70`, `+0x74`/`+0x78`, `+0x7C`/`+0x80` and `+0x84`/`+0x88`.
/// Counters `+0x0C..+0x30` start at zero except the two limits `0x10`/`0x08`,
/// and the byte flags at `+0x8C..+0x92` plus the `u16` at `+0x8E` are cleared.
///
/// # Original
/// - Ghidra: `FUN_800b5b90` at `0x800B5B90` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5b90_FUN_800b5b90.c`
/// - observed: the three `*(undefined4 *)(unaff_r2 + -0x6ad0/-0x6ac8/-0x6acc)`
///   loads and the 38 stores listed above, including `param_1 + 100` for
///   `+0x64`.
///
/// # Arguments
/// - `this`: state child to initialise.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites `0x8C..0x90` bytes of the object.
///
/// # Safety
/// `this` must provide `0x94` writable bytes.
///
/// # Confidence
/// high - every store is literal; the three `r2` words are copied raw because
/// their float meaning is not visible in this function.
pub unsafe fn fn_800b5b90(this: usize) {
    let a = read_u32(W75_F_5B90_A);
    let b = read_u32(W75_F_5B90_B);
    let c = read_u32(W75_F_5B90_C);
    write_u32(this + 0x0c, 0);
    write_u32(this + 0x14, 0);
    write_u32(this + 0x1c, 0);
    write_u32(this + 0x20, 0);
    write_u32(this + 0x24, 0);
    write_u32(this + 0x28, 0x10);
    write_u32(this + 0x2c, 8);
    write_u32(this + 0x30, 0);
    write_u32(this + 0x34, a);
    write_u32(this + 0x38, c);
    write_u32(this + 0x3c, a);
    write_u32(this + 0x4c, b);
    write_u32(this + 0x50, a);
    write_u32(this + 0x5c, a);
    write_u32(this + 0x60, a);
    write_u32(this + 0x6c, a);
    write_u32(this + 0x70, a);
    write_u32(this + 0x74, b);
    write_u32(this + 0x78, a);
    write_u32(this + 0x84, b);
    write_u8(this + 0x92, 0);
    write_u8(this + 0x90, 0);
    write_u8(this + 0x91, 0);
    write_u8(this + 0x8c, 0);
    write_u8(this + 0x8d, 0);
    write_u16(this + 0x8e, 0);
    write_u32(this + 0x10, 0);
    write_u32(this + 0x18, 0);
    write_u32(this + 0x40, a);
    write_u32(this + 0x44, c);
    write_u32(this + 0x48, a);
    write_u32(this + 0x54, b);
    write_u32(this + 0x58, a);
    write_u32(this + 0x64, a);
    write_u32(this + 0x68, a);
    write_u32(this + 0x7c, b);
    write_u32(this + 0x80, a);
    write_u32(this + 0x88, b);
}

// ---------------------------------------------------------------------------
// 0x800B5C50
// ---------------------------------------------------------------------------

/// Returns the `u16` state field at `+0x8E`, shifted into the high halfword.
///
/// # Original
/// - Ghidra: `FUN_800b5c50` at `0x800B5C50` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5c50_FUN_800b5c50.c`
/// - observed: `return (uint)*(ushort *)(param_1 + 0x8e) << 0x10;`.
///
/// # Arguments
/// - `this`: state child built by [`fn_800b5b00`].
///
/// # Returns
/// The halfword placed in bits `16..31`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x8E` must be readable.
///
/// # Confidence
/// high - one indexed load and one shift.
pub unsafe fn fn_800b5c50(this: usize) -> u32 {
    (read_u16(this + 0x8e) as u32) << 16
}

// ---------------------------------------------------------------------------
// 0x800B6080
// ---------------------------------------------------------------------------

/// Translates a raw 32-bit controller/flag word into the packed state bits.
///
/// The translation only runs while the object's `+0x08` mode is 1 or 2; in
/// every other mode the input word is returned unchanged. The high-direction
/// bits (`0x40000`, `0x80000`, `0x20000`, `0x10000`) first clear the low nibble,
/// then the four low bits become the packed directions, `0x800` marks a
/// diagonal/stick bit, and the mode-specific block maps `0x400`/`0x800`/
/// `0x2000` (mode 1) or `0x800`/`0x400`/`0x2000` (mode 2) onto `0x600`/
/// `0x2200`/`0x100`.
///
/// # Original
/// - Ghidra: `FUN_800b6080` at `0x800B6080` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6080_FUN_800b6080.c`
/// - observed: `uVar2 = param_2 & 0x9010;`, `param_2 = param_2 & 0xfffffff0;`,
///   the `0x40000`/`0x80000`/`0x20000`/`0x10000` filter, the
///   `if (*(int *)(param_1 + 8) == 1)` split and the final `return param_2;`.
///
/// # Arguments
/// - `this`: state child; only `+0x08` (mode) is read.
/// - `flags`: raw word to translate.
///
/// # Returns
/// The packed word, or `flags` unchanged when the mode is outside `1..2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x08` must be readable.
///
/// # Confidence
/// high - the guard, the masks and both mode arms are literal.
pub unsafe fn fn_800b6080(this: usize, flags: u32) -> u32 {
    let mode = read_i32(this + 8);
    if mode <= 0 || mode >= 3 {
        return flags;
    }
    let mut source = flags;
    let mut packed = flags & 0x9010;
    if (source & 0x40000) != 0
        || (source & 0x80000) != 0
        || (source & 0x20000) != 0
        || (source & 0x10000) != 0
    {
        source &= 0xffff_fff0;
    }
    if (source & 1) == 0 && (source & 0x40000) == 0 {
        if (source & 2) != 0 || (source & 0x80000) != 0 {
            packed |= 4;
        }
    } else {
        packed |= 8;
    }
    if (source & 4) == 0 && (source & 0x20000) == 0 {
        if (source & 8) != 0 || (source & 0x10000) != 0 {
            packed |= 2;
        }
    } else {
        packed |= 1;
    }
    if (source & 0x4000) != 0 || (source & 0x200) != 0 || (source & 0x100) != 0 {
        packed |= 0x800;
    }
    if mode == 1 {
        if (source & 0x400) != 0 {
            packed |= 0x600;
        }
        if (source & 0x2000) != 0 {
            packed |= 0x2200;
        }
        if (source & 0x800) != 0 {
            packed |= 0x100;
        }
        packed
    } else {
        let stick = source & 0x2000;
        if (source & 0x800) != 0 {
            packed |= 0x600;
        }
        // observed: the export keeps the pre-clear `0x400` test in the same
        // `||` as the saved `0x2000` bit, so both set `0x100`.
        if (source & 0x400) != 0 || stick != 0 {
            packed |= 0x100;
        }
        packed
    }
}

// ---------------------------------------------------------------------------
// 0x800B63A0
// ---------------------------------------------------------------------------

/// Tests whether the actor's current state covers any bit of `mask`.
///
/// The actor row is selected by the id at `+0x04`: its descriptor `+0x10`
/// may rewrite the cached mode at `+0x08` to `0` or `1`, then the row's
/// `+0x1C` word is translated by [`fn_800b6080`] and ANDed with `mask`. The
/// mode word is restored from its saved value before returning.
///
/// # Original
/// - Ghidra: `FUN_800b63a0` at `0x800B63A0` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b63a0_FUN_800b63a0.c`
/// - observed: `uVar3 = *(undefined4 *)(param_1 + 8);`, the descriptor chain
///   `*(int *)(*(int *)(*(int *)(unaff_r13 + -0x5658) + 4 + id * 4) + 0x10)`,
///   `FUN_800b6080(param_1,*(undefined4 *)((&DAT_80377c88)[id] + 0x1c))`,
///   the restore `*(undefined4 *)(param_1 + 8) = uVar3;` and the final
///   `(-(uVar2 & param_2) | uVar2 & param_2) >> 0x1f`.
///
/// # Arguments
/// - `this`: state child whose `+0x04` id selects the row.
/// - `mask`: state bits to test.
///
/// # Returns
/// `1` when the translated state word intersects `mask`, otherwise `0`. The
/// export computes this as the sign of `-x | x`, which is exactly a `x != 0`
/// test.
///
/// # Side effects
/// Temporarily writes the mode word at `+0x08` and restores it.
///
/// # Safety
/// The descriptor table and the actor row table must be live for the id.
///
/// # Confidence
/// medium - every expression is literal; the descriptor `+0x10` field is
/// inferred to be a mode selector from its two accepted values `0` and `1`.
pub unsafe fn fn_800b63a0(this: usize, mask: u32) -> u32 {
    let saved_mode = read_u32(this + 8);
    let id = read_i32(this + 4) as usize;
    let descriptors = read_u32(W75_G_STATE_DESCRIPTORS) as usize;
    let descriptor = read_u32(descriptors + 4 + id * 4) as usize;
    let kind = read_i32(descriptor + 0x10);
    if kind == 0 {
        write_u32(this + 8, 0);
    } else if kind == 1 {
        write_u32(this + 8, 1);
    }
    let row = read_u32(W75_ACTOR_ROW_TABLE + id * 4) as usize;
    let matched = fn_800b6080(this, read_u32(row + 0x1c)) & mask;
    write_u32(this + 8, saved_mode);
    if matched != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800B5C60
// ---------------------------------------------------------------------------

/// Rebuilds the whole per-frame sprite state of one actor from its table row.
///
/// This is the anchor of the `0x800B5C60..0x800B6930` cluster: it snapshots the
/// previous frame's fields into their "last" counterparts, refills the sprite
/// vectors from either the per-actor state table (`0x803741D0`) or the live
/// actor row (`0x80377C88`), translates both raw masks through
/// [`fn_800b6080`], derives the newly-pressed mask, runs the four repeat
/// counters, then calls [`fn_800b61a0`] (angle/height) and [`fn_800b6250`]
/// (orientation step) and finally honours a deferred mask at `+0x30` and a
/// queued sprite override at `+0x8D`.
///
/// # Original
/// - Ghidra: `FUN_800b5c60` at `0x800B5C60` (1056 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5c60_FUN_800b5c60.c`
/// - observed: the twelve `dst = src` copy pairs (`+0x10<-+0x0C`,
///   `+0x18<-+0x14`, `+0x40<-+0x34`, `+0x44<-+0x38`, `+0x48<-+0x3C`,
///   `+0x54<-+0x4C`, `+0x58<-+0x50`, `+0x64<-+0x5C`, `+0x68<-+0x60`,
///   `+0x7C<-+0x74`, `+0x80<-+0x78`, `+0x88<-+0x84`), the
///   `(&DAT_803741d0)[param_1[1]]` split, the `& 0x7fffffff`,
///   `FUN_800b6080(param_1, ...) & (x ^ y)`, the `1 << i` / `1 << i + 1` loop
///   with `iVar6 = 2`, the `FUN_800b61a0(param_1)` / `FUN_800b6250(param_1)`
///   calls and the `param_1[0x8d]` tail.
///
/// # Arguments
/// - `this`: input record of one actor (`+0x04` is the actor id).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites roughly forty words of `this`, calls `0x802E8620` (the magnitude
/// helper), [`fn_800b6080`], [`fn_800b61a0`] and [`fn_800b6250`].
///
/// # Safety
/// `this` must be a live input record; the id at `+0x04` must index both the
/// state table and the actor row table.
///
/// # Confidence
/// medium - every copy, mask and branch is literal; the meaning of the
/// `+0x34/+0x38/+0x3C` triple and of the `0x80377CB0` table is inferred from
/// how [`fn_800b6930`] and [`fn_800b61a0`] use the same offsets.
pub unsafe fn fn_800b5c60(this: usize) {
    write_u32(this + 0x10, read_u32(this + 0x0c));
    write_u32(this + 0x18, read_u32(this + 0x14));
    write_u32(this + 0x40, read_u32(this + 0x34));
    write_u32(this + 0x44, read_u32(this + 0x38));
    write_u32(this + 0x48, read_u32(this + 0x3c));
    write_u32(this + 0x54, read_u32(this + 0x4c));
    write_u32(this + 0x58, read_u32(this + 0x50));
    write_u32(this + 0x64, read_u32(this + 0x5c));
    write_u32(this + 0x68, read_u32(this + 0x60));
    write_u32(this + 0x7c, read_u32(this + 0x74));
    write_u32(this + 0x80, read_u32(this + 0x78));
    write_u32(this + 0x88, read_u32(this + 0x84));

    let id = read_i32(this + 4) as usize;
    let row = read_u32(W94_ACTOR_STATE_TABLE + id * 4) as usize;
    if row == 0 {
        // No live state object: take the sprite block from the static row.
        let descriptors = read_u32(W75_G_STATE_DESCRIPTORS) as usize;
        let descriptor = read_u32(descriptors + 4 + id * 4) as usize;
        let kind = read_i32(descriptor + 0x10);
        if kind == 0 {
            write_u32(this + 8, 0);
        } else if kind == 1 {
            write_u32(this + 8, 1);
        }
        let actor_row = read_u32(W75_ACTOR_ROW_TABLE + id * 4) as usize;
        write_u32(this + 0x0c, read_u32(actor_row + 0x18) & 0x7fff_ffff);
        write_u32(this + 0x34, read_u32(actor_row + 0x24));
        write_u32(this + 0x38, read_u32(actor_row + 0x28));
        write_u32(this + 0x3c, read_u32(actor_row + 0x2c));
        write_u32(this + 0x4c, read_u32(actor_row + 0x6c));
        write_u32(this + 0x50, read_u32(actor_row + 0x70));
        let scale = W94_T_ROW_SCALE + id * 0x18;
        write_u32(this + 0x5c, read_u32(scale));
        write_u32(this + 0x60, read_u32(scale + 4));
        write_u32(this + 0x6c, read_u32(scale + 8));
        write_u32(this + 0x70, read_u32(scale + 0x0c));
    } else {
        // Live state object: mirror its `+0x6C..+0x98` block.
        write_u32(this + 8, 0);
        if (read_u32(row + 0x64) & 0x1000_0000) != 0 {
            write_u32(this + 0x10, read_u32(row + 0x70));
        }
        write_u32(this + 0x0c, read_u32(row + 0x6c));
        write_u32(this + 0x34, read_u32(row + 0x78));
        write_u32(this + 0x38, read_u32(row + 0x7c));
        write_u32(this + 0x3c, read_u32(row + 0x80));
        write_u32(this + 0x4c, read_u32(row + 0x84));
        write_u32(this + 0x50, read_u32(row + 0x88));
        write_u32(this + 0x5c, read_u32(row + 0x8c));
        write_u32(this + 0x60, read_u32(row + 0x90));
        write_u32(this + 0x6c, read_u32(row + 0x94));
        write_u32(this + 0x70, read_u32(row + 0x98));
    }

    let actor_row = read_u32(W75_ACTOR_ROW_TABLE + id * 4) as usize;
    write_u32(this + 0x74, read_u32(actor_row + 0x4c));
    write_u32(this + 0x78, read_u32(actor_row + 0x50));

    let previous = fn_800b6080(this, read_u32(this + 0x10));
    write_u32(this + 0x18, previous);
    let current = fn_800b6080(this, read_u32(this + 0x0c));
    write_u32(this + 0x14, current);
    // newly pressed = pressed now and not pressed last frame.
    write_u32(this + 0x1c, current & (current ^ previous));

    if read_u32(this + 8).wrapping_sub(1) < 2 {
        let first = read_u32(this + 0x34);
        write_u32(this + 0x34, read_u32(this + 0x3c));
        // observed: `*(param_1 + 0x38) = *(param_1 + 0x38)` - a kept no-op.
        write_u32(this + 0x3c, first);
    }

    write_u32(this + 0x20, 0);
    let mut bit = 0u32;
    while bit < 4 {
        w94_input_bit(this, bit);
        w94_input_bit(this, bit + 1);
        bit += 2;
    }

    crate::platform::in_frame(0x800B_61A0, || fn_800b61a0(this));

    let plane = read_f32(this + 0x3c);
    let depth = read_f32(this + 0x34);
    let height = read_f32(this + 0x38);
    let squared = plane * plane + (depth * depth + height * height);
    // inferred: 0x802E8620 is the magnitude (length) of that vector.
    let magnitude = w94_call_f64_ret(0x802E_8868, squared as f64) as f32;
    write_f32(this + 0x84, magnitude);
    if magnitude < read_f32(W94_F_MIN_MAGNITUDE) {
        write_f32(this + 0x84, read_f32(W94_F_MAGNITUDE_FLOOR));
    }

    fn_800b6250(this);

    let forced = read_u32(this + 0x30);
    if forced != 0 {
        write_u32(this + 0x30, 0);
        write_u32(this + 0x1c, read_u32(this + 0x1c) | forced);
    }
    if read_u8(this + 0x8d) != 0 {
        write_u8(this + 0x8c, read_u8(this + 0x8d));
        write_u8(this + 0x8d, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x800B61A0
// ---------------------------------------------------------------------------

/// Refreshes the sprite rotation at `+0x8E` from the actor row or the angle.
///
/// # Original
/// - Ghidra: `FUN_800b61a0` at `0x800B61A0` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b61a0_FUN_800b61a0.c`
/// - observed: `if ((&DAT_803741d0)[*(int *)(param_1 + 4)] == 0)`, the
///   `*(int *)(param_1 + 8) == 0` split, the `(short)(int)(f * +0x50)` store,
///   `FUN_8015f200(param_1 + 0x8e, ..., 10, 0x1000, 0)` and the `+0x9c` copy.
///
/// # Arguments
/// - `this`: input record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `i16` at `+0x8E`; the second arm also runs the `0x8015F200`
/// tween on that field.
///
/// # Safety
/// `this+0x04` must index the state table; `this+0x8E` must be writable.
///
/// # Confidence
/// high - the guard, both arms and the table copy are literal; only the unit of
/// the `0x6AC0` scale is inferred.
pub unsafe fn fn_800b61a0(this: usize) {
    let id = read_i32(this + 4) as usize;
    let state = read_u32(W94_ACTOR_STATE_TABLE + id * 4) as usize;
    if state == 0 {
        let scale = read_f32(W94_F_ANGLE_SCALE);
        if read_i32(this + 8) == 0 {
            let angle = scale * read_f32(this + 0x50);
            write_u16(this + 0x8e, angle as i32 as u16);
        } else {
            let angle = scale * -read_f32(this + 0x3c);
            platform::call5(
                0x8015_F200,
                (this + 0x8e) as u32,
                angle as i32 as i16 as i32 as u32,
                10,
                0x1000,
                0,
            );
        }
    } else {
        write_u16(this + 0x8e, read_u16(state + 0x9c));
    }
}

// ---------------------------------------------------------------------------
// 0x800B6250
// ---------------------------------------------------------------------------

/// Advances the "teleport" orientation counter of the input record.
///
/// While the record has no live state object the function compares the two
/// sprite halves of the record: when the horizontal gap reaches the `0x6ABC`
/// threshold it bumps the step counter at `+0x90`, clears `+0x8C` until the
/// counter passes `4`, and - once the vertical gap is smaller than the
/// horizontal one - enters the `5`-frame wind-down that sets the `+0x92`
/// counter and the `+0x8C` flag. Below the threshold it instead counts
/// "settled" frames at `+0x91` and resets after three. With a live state object
/// the flag at `+0x8C` is simply bit `29` of the state's `+0x64` word.
///
/// # Original
/// - Ghidra: `FUN_800b6250` at `0x800B6250` (328 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6250_FUN_800b6250.c`
/// - observed: the `ABS(+0x38 - +0x44)` / `ABS(+0x3C - +0x48)` pair, the
///   `+0x90/+0x91/+0x92` counters with the literal `4`, `5` and `'\\x02'`
///   bounds, and the `>> 0x1d & 1` extraction from the state arm.
///
/// # Arguments
/// - `this`: input record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8C..+0x92`.
///
/// # Safety
/// `this` must be a live input record and `+0x04` must index the state table.
///
/// # Confidence
/// medium - the counters and bounds are literal; the "teleport/settling"
/// reading of the three bytes is inferred from the `5`-frame countdown.
pub unsafe fn fn_800b6250(this: usize) {
    let id = read_i32(this + 4) as usize;
    let state = read_u32(W94_ACTOR_STATE_TABLE + id * 4) as usize;
    if state == 0 {
        if read_u8(this + 0x92) == 0 {
            let dx = (read_f32(this + 0x38) - read_f32(this + 0x44)).abs();
            let dz = (read_f32(this + 0x3c) - read_f32(this + 0x48)).abs();
            if read_f32(W94_F_MOVE_EPSILON) <= dx {
                let step = read_u8(this + 0x90).wrapping_add(1);
                write_u8(this + 0x90, step);
                if step < 4 {
                    write_u8(this + 0x8c, 0);
                } else if dz <= dx
                    || dz <= (read_f32(this + 0x34) - read_f32(this + 0x40)).abs()
                {
                    write_u8(this + 0x92, 5);
                    write_u8(this + 0x90, 0);
                    write_u8(this + 0x8c, 1);
                } else {
                    write_u8(this + 0x8c, 0);
                }
            } else {
                if read_u8(this + 0x90) != 0 {
                    let settled = read_u8(this + 0x91).wrapping_add(1);
                    write_u8(this + 0x91, settled);
                    if settled > 2 {
                        write_u8(this + 0x91, 0);
                        write_u8(this + 0x90, 0);
                    }
                }
                write_u8(this + 0x8c, 0);
            }
        } else {
            write_u8(this + 0x92, read_u8(this + 0x92).wrapping_sub(1));
            write_u8(this + 0x8c, 0);
        }
    } else {
        write_u8(this + 0x8c, ((read_u32(state + 0x64) >> 0x1c) & 1) as u8);
    }
}
