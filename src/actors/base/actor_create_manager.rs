//! `dActorCreateMng_c`: 12 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorCreateMngCCounter, DActorCreateMngCScene};
use crate::game::layouts::{DBg, DBgParameter};
use crate::game::layouts::{DActorCreateMng};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80068070 - same-layer interval-overlap predicate
// ---------------------------------------------------------------------------

/// Tests that the two objects share a layer and that their intervals overlap.
///
/// The image compares, in order, `a == b` (signed `cmp`), `d >= e` and
/// `c <= f`, and returns `1` only when all three hold. `r3` (the first
/// argument) is never read: the first `cmpi`/`bc` in the image tests `r4`, not
/// `r3`, so only six of the seven argument registers carry data.
///
/// The caller `0x80068850` passes two per-object layer values and two
/// interval pairs here, which is the shape of an AABB-overlap check
/// (`// inferred:` the `+0x120E` row/plane and the extents compared there).
///
/// # Original
/// - Ghidra: FUN_80068070 at 0x80068070 (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80068070_FUN_80068070.c`
///
/// # Arguments
/// - `_context`: dead first argument (`r3`), overwritten by the caller's
///   value only as an opaque tag.
/// - `a`, `b`: the two layer keys; must be equal.
/// - `c`, `f`: the first interval's limits; `c` must be `<= f`.
/// - `d`, `e`: the second interval's limits; `d` must be `>= e`.
///
/// # Returns
/// `1` when the layer and both interval relations hold, else `0`.
///
/// # Confidence
/// high - `cmp`/`bc 4,2` at `0x80068070`, the `bclr 12,0` (LT) at
/// `0x80068080` and the `bclr 12,1` (GT) at `0x80068088` decode the three
/// relations exactly. The `li r3,0` at `0x8006807C` is the shared false arm.
/// No prologue; three `blr` exits at `0x80068080`, `0x80068088`,
/// `0x80068090` (real body 40 bytes; 44 in `functions.tsv` with the pad).
///
/// Symbol: `dActorCreateMng_c::ScroolAreaInCheck(int, int, int, int, int, int)`
pub unsafe fn d_actor_create_mng_scrool_area_in_check(
    _context: u32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
) -> u32 {
    if a != b {
        return 0;
    }
    if d < e {
        return 0;
    }
    if c > f {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800680A0 - 4-byte tail branch to d_actor_create_mng_scrool_area_in_check
// ---------------------------------------------------------------------------

/// Literal thunk: one `b 0x80068070` instruction and nothing else.
///
/// The word at `0x800680A0` is `0x4BFFFFD0` (`b 0x80068070`) and the next
/// word is zero padding, so the body has no prologue, no stack frame and no
/// `blr`; it forwards all seven argument registers unchanged.
///
/// # Original
/// - Ghidra: thunk_FUN_80068070 at 0x800680A0 (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800680a0_thunk_FUN_80068070.c`
///
/// # Arguments
/// Identical to [`d_actor_create_mng_scrool_area_in_check`]: `(_context, a, b, c, d, e, f)`.
///
/// # Returns
/// Whatever [`d_actor_create_mng_scrool_area_in_check`] returns (`1` or `0`).
///
/// # Confidence
/// high - the single 4-byte branch is literal and the target is the
/// immediately preceding predicate; there is no other code in the 4-byte body.
///
/// Symbol: `dActorCreateMng_c::ScroolAreaInLoopCheck(int, int, int, int, int, int)`
pub unsafe fn d_actor_create_mng_scrool_area_in_loop_check(
    context: u32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
) -> u32 {
    d_actor_create_mng_scrool_area_in_check(context, a, b, c, d, e, f)
}

// ---------------------------------------------------------------------------
// 0x80068310 - "top byte of a word is zero" test
// ---------------------------------------------------------------------------

/// Returns `1` when the top byte of `value` is zero, else `0`.
///
/// The image is `rlwinm r0,r4,8,24,31` (top byte), `cntlzw r0,r0` and
/// `rlwinm r3,r0,27,5,31` (shift the count right by five). `cntlzw(0)` is `32`
/// and `32 >> 5` is `1`; every non-zero byte has a count `<= 24`, which shifts
/// to `0`. The first argument is dead: only `r4` is read.
///
/// # Original
/// - Ghidra: FUN_80068310 at 0x80068310 (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80068310_FUN_80068310.c`
///
/// # Arguments
/// - `_context`: dead first argument (`r3` is the return register only).
/// - `value`: the word whose top byte is tested.
///
/// # Returns
/// `1` when `value >> 24 == 0`, else `0`.
///
/// # Confidence
/// high - the three-instruction sequence is literal; `leading_zeros()` is the
/// `cntlzw` and `>> 5` is the `rlwinm 27,5,31` mask. No prologue; `blr` at
/// `0x8006831C` (real body 12 bytes; 16 in `functions.tsv` with the pad).
///
/// Symbol: `dActorCreateMng_c::GroupIdCheck(unsigned long)`
pub unsafe fn d_actor_create_mng_group_id_check(_context: u32, value: u32) -> u32 {
    (value >> 24).leading_zeros() >> 5
}

// ---------------------------------------------------------------------------
// 0x80068620 - update the two pinned grid cells for the current scene rect
// ---------------------------------------------------------------------------

/// Re-derives the scene grid rectangle and keeps the player's two cached cells
/// (`+0xBD4`/`+0xBD8`) in sync with the two edges the player is facing.
///
/// `+0x80` and `+0x81` are the facing selectors: `0` keeps the old cell and
/// pins the direction to `+1`, `2`/`1` pin `-1` and the far edge, anything else
/// pins `0` and the near edge. When the world object's two floats at
/// `+0x9000C`/`+0x90014` differ, the routine instead issues three
/// [`hash_c924485_f_049_a9795`] sweeps (`mode = 0`) over the corners of the rectangle and
/// rebases the origin cells `+0xBCC`/`+0xBD0`.
///
/// The 8-word block handed to the sweep is
/// `[pin_x, pin_y, x_min, x_max, y_min, y_max, dir_x, dir_y]`.
///
/// # Original
/// - Ghidra: `FUN_80068620` at `0x80068620` (552 bytes)
/// - Symbol: `dActorCreateMng_c::MapActorScroolCreateCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80068620_FUN_80068620.c`
/// - observed: prologue at `0x80068620`, `blr` at `0x80068844`; the three
///   padding words at `0x80068848..0x8006884C` precede `0x80068850`, so the
///   real extent is 552 bytes and the `main-gb` size is exact.
/// - observed: `lwz r4,0xffffa750(r13)` + `addis r4,r4,0x9` reads the world at
///   `+0x9000C`/`+0x90014`; all three `stb`/`stw` pairs of the block and the
///   `bmr`/`bl 0x802dcd5c` prologue stub are at the addresses quoted above.
///
/// # Arguments
/// - `player`: gameplay player object; reads `+0x80`, `+0x81`, `+0xBCB`,
///   `+0xBD4`, `+0xBD8`, writes `+0xBCC`, `+0xBD0`, `+0xBD4`, `+0xBD8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three [`hash_c924485_f_049_a9795`] sweeps and four word writes on `player`.
///
/// # Safety
/// `player` must be readable/writable at the offsets above; the scene and world
/// SDA pointers must be live.
///
/// # Confidence
/// medium - the arithmetic, every block word and all four branches are literal;
/// "pinned cell" / "facing selector" are inferred from how `+0xBD4`/`+0xBD8`
/// are re-used by [`hash_c924485_f_049_a9795`].
pub unsafe fn d_actor_create_mng_map_actor_scrool_create_check(player: usize) {
    if platform::read_u32(W18_FLAGS_80429F80) & 1 != 0 {
        return;
    }
    if DActorCreateMng::at(player).unk_bcb() == 1 {
        return;
    }
    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let world = platform::read_u32(W98_WORLD_80429DD0) as usize;

    let truncate = |v: f32| if v.is_nan() { i32::MIN } else { v as i32 };
    let x0 = truncate(DBgParameter::at(scene).x());
    let y0 = truncate(DBgParameter::at(scene).y()).wrapping_neg();
    let x1 = truncate(DBgParameter::at(scene).width());
    let y1 = truncate(DBgParameter::at(scene).height());

    // observed: `addi ...,-32/-16` and the four `srawi ...,4` at 0x80068694..
    let x_min = x0.wrapping_sub(0x20) >> 4;
    let x_max = x0.wrapping_add(x1).wrapping_add(0x30) >> 4;
    let y_min = y0.wrapping_sub(0x10) >> 4;
    let y_max = y0.wrapping_add(y1).wrapping_add(0x20) >> 4;

    let last_x: i32;
    let last_y: i32;
    if DBg::at(world).zoom_rate() == f32::from_bits(DBg::at(world).unk_90014()) {
        // observed 0x80068778: both direction bytes are the scene's (`r7`).
        let face_x = DActorCreateMngCScene::at(scene).unk_80();
        let (dir_x, pin_x) = if face_x == 0 {
            (1, DActorCreateMng::at(player).unk_bd8())
        } else if face_x == 2 {
            (-1, x_max)
        } else {
            (0, x_min)
        };
        let face_y = DActorCreateMngCScene::at(scene).unk_81();
        let (dir_y, pin_y) = if face_y == 0 {
            (1, DActorCreateMng::at(player).unk_bd8())
        } else if face_y == 1 {
            (-1, y_max)
        } else {
            (0, y_min)
        };
        last_x = pin_x;
        last_y = pin_y;
        if DActorCreateMng::at(player).unk_bd4() != pin_x
            || DActorCreateMng::at(player).unk_bd8() != pin_y
        {
            let block = crate::platform::GuestLocal::at_frame(8, [pin_x, pin_y, x_min, x_max, y_min, y_max, dir_x, dir_y]);
            platform::call3(
                FN_80068850_E,
                player as u32,
                block.as_ptr() as u32,
                1,
            );
        }
    } else {
        // observed: 0x800686E8..0x80068740, two full corner sweeps.
        let mut block = crate::platform::GuestLocal::at_frame(8, [x_min, y_max, x_min, x_max, y_min, y_max, 0, -1]);
        platform::call3(FN_80068850_E, player as u32, block.as_ptr() as u32, 0);
        *block = [x_max, y_max, x_min, x_max, y_min, y_max, -1, -1];
        platform::call3(FN_80068850_E, player as u32, block.as_ptr() as u32, 0);
        DActorCreateMng::at(player).set_unk_bcc(x0);
        DActorCreateMng::at(player).set_unk_bd0(y0);
        // observed: only [0], [1], [6] and [7] are re-stored at
        // 0x80068760..0x8006876C; [2..=5] keep the previous sweep's values.
        block[0] = x_max;
        block[1] = y_min;
        block[6] = -1;
        block[7] = 0;
        platform::call3(FN_80068850_E, player as u32, block.as_ptr() as u32, 0);
        last_x = x_max;
        last_y = y_min;
    }

    DActorCreateMng::at(player).set_unk_bcc(x0);
    DActorCreateMng::at(player).set_unk_bd0(y0);
    DActorCreateMng::at(player).set_unk_bd4(last_x);
    DActorCreateMng::at(player).set_unk_bd8(last_y);
}

// ---------------------------------------------------------------------------
// 0x80068BA0 - increment the first 30-step counter
// ---------------------------------------------------------------------------

/// Increments the `i32` at `+0x00` and wraps it back to zero after `30`.
///
/// # Original
/// - Ghidra: `FUN_80068BA0` at `0x80068BA0` (32 bytes)
/// - Symbol: `dActorCreateMng_c::incZposCount()`
/// - Evidence: `work/ghidra/main-gb/export/80068ba0_FUN_80068ba0.c`
/// - observed: `lwz`/`addi`/`stw`/`cmpi ...,30`/`bclr 12,0`/`stw 0`/`bclr`
///   at `0x80068BA0..0x80068BBC`; the 32-byte size is the real extent.
///
/// # Arguments
/// - `counter`: pointer to the word.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `counter` must be a writable `i32`.
///
/// # Confidence
/// high - the whole body is five instructions.
pub unsafe fn d_actor_create_mng_inc_zpos_count(counter: usize) {
    let value = DActorCreateMngCCounter::at(counter).unk_0().wrapping_add(1);
    DActorCreateMngCCounter::at(counter).set_unk_0(value);
    if value >= 30 {
        DActorCreateMngCCounter::at(counter).set_unk_0(0);
    }
}

// ---------------------------------------------------------------------------
// 0x80068BC0 - 1900 - 16 * counter
// ---------------------------------------------------------------------------

/// Returns `1900.0f - 16.0f * counter` and then advances the first counter.
///
/// The counter is converted with the shipped `xoris`/`0x43300000` sequence, so
/// the multiplication is `f32` and the result is `f32` in `f1`. Ghidra prints
/// the prologue as an `ldexpf` block because it models the register-save stub
/// `0x802DCD40` as a call returning in `r3:r4`; the disassembly is
/// `stwu`/`mfspr`/`stfd`/`psq_st` and the two `lfs` at `r2-0x74bc`/`-0x74c0`.
///
/// # Original
/// - Ghidra: `FUN_80068BC0` at `0x80068BC0` (100 bytes)
/// - Symbol: `dActorCreateMng_c::addZposCount()`
/// - Evidence: `work/ghidra/main-gb/export/80068bc0_FUN_80068bc0.c`
/// - observed: prologue at `0x80068BC0`, `blr` at `0x80068C20`; the padding
///   words at `0x80068C24..0x80068C2C` precede `0x80068C30`, so the 100-byte
///   `main-gb` size is the real extent.
/// - observed: `lfs r1,-0x74bc(r2)` = `0x8042BBC4` = `16.0f`,
///   `lfs r0,-0x74c0(r2)` = `0x8042BBC0` = `1900.0f`, `fsubs f31,f0,f1`.
///
/// # Arguments
/// - `counter`: pointer to the first 30-step counter (`+0x00`).
///
/// # Returns
/// `1900.0f - 16.0f * (counter before increment)`.
///
/// # Side effects
/// Increments the counter via [`d_actor_create_mng_inc_zpos_count`].
///
/// # Safety
/// `counter` must be a readable/writable `i32`.
///
/// # Confidence
/// high - the constants and both arithmetic instructions are literal.
pub unsafe fn d_actor_create_mng_add_zpos_count(counter: usize) -> f32 {
    let base = platform::read_f32(F32_1900_8042BBC0_E);
    let step = platform::read_f32(F32_16_8042BBC4_E);
    let value = base - step * (DActorCreateMngCCounter::at(counter).unk_0() as f32);
    d_actor_create_mng_inc_zpos_count(counter);
    value
}

// ---------------------------------------------------------------------------
// 0x80068C30 - increment the second 30-step counter
// ---------------------------------------------------------------------------

/// Increments the `i32` at `+0x04` and wraps it back to zero after `30`.
///
/// # Original
/// - Ghidra: `FUN_80068C30` at `0x80068C30` (32 bytes)
/// - Symbol: `dActorCreateMng_c::incZposCount_layer2()`
/// - Evidence: `work/ghidra/main-gb/export/80068c30_FUN_80068c30.c`
/// - observed: the byte-for-byte twin of [`d_actor_create_mng_inc_zpos_count`] with `0x4(r3)`;
///   `blr` at `0x80068C4C`, next entry `0x80068C50`.
///
/// # Arguments
/// - `counter`: pointer to the word at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `counter` must be a writable `i32`.
///
/// # Confidence
/// high - five instructions, no other effects.
pub unsafe fn d_actor_create_mng_inc_zpos_count_layer2(counter: usize) {
    let value = DActorCreateMng::at(counter).unk_4().wrapping_add(1);
    DActorCreateMng::at(counter).set_unk_4(value);
    if value >= 30 {
        DActorCreateMng::at(counter).set_unk_4(0);
    }
}

// ---------------------------------------------------------------------------
// 0x80068C50 - -2500 + 16 * counter
// ---------------------------------------------------------------------------

/// Returns `-2500.0f + 16.0f * counter` and then advances the second counter.
///
/// # Original
/// - Ghidra: `FUN_80068C50` at `0x80068C50` (100 bytes)
/// - Symbol: `dActorCreateMng_c::addZposCount_layer2()`
/// - Evidence: `work/ghidra/main-gb/export/80068c50_FUN_80068c50.c`
/// - observed: prologue at `0x80068C50`, `blr` at `0x80068CB0`; padding at
///   `0x80068CB4..0x80068CBC` precedes `0x80068CC0`, so 100 bytes is exact.
/// - observed: `lfs r0,-0x74b0(r2)` = `0x8042BBD0` = `-2500.0f`, the same
///   `16.0f` step, and `fadds f31,f0,f1`.
///
/// # Arguments
/// - `counter`: pointer to the second 30-step counter (`+0x04`).
///
/// # Returns
/// `-2500.0f + 16.0f * (counter before increment)`.
///
/// # Side effects
/// Increments the counter via [`d_actor_create_mng_inc_zpos_count_layer2`].
///
/// # Safety
/// `counter` must be a readable/writable `i32`.
///
/// # Confidence
/// high - the constants and both arithmetic instructions are literal.
pub unsafe fn d_actor_create_mng_add_zpos_count_layer2(counter: usize) -> f32 {
    let base = platform::read_f32(F32_NEG2500_8042BBD0_E);
    let step = platform::read_f32(F32_16_8042BBC4_E);
    let value = base + step * (DActorCreateMng::at(counter).unk_4() as f32);
    d_actor_create_mng_inc_zpos_count_layer2(counter);
    value
}

// ---------------------------------------------------------------------------
// 0x80068CC0 - increment the third 30-step counter
// ---------------------------------------------------------------------------

/// Increments the `i32` at `+0x08` and wraps it back to zero after `30`.
///
/// # Original
/// - Ghidra: `FUN_80068CC0` at `0x80068CC0` (32 bytes)
/// - Symbol: `dActorCreateMng_c::incMapObjZposCount()`
/// - Evidence: `work/ghidra/main-gb/export/80068cc0_FUN_80068cc0.c`
/// - observed: the same five instructions with `0x8(r3)`; `blr` at
///   `0x80068CDC`, next entry `0x80068CE0`.
///
/// # Arguments
/// - `counter`: pointer to the word at `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `counter` must be a writable `i32`.
///
/// # Confidence
/// high - five instructions, no other effects.
pub unsafe fn d_actor_create_mng_inc_map_obj_zpos_count(counter: usize) {
    let value = DActorCreateMng::at(counter).unk_8().wrapping_add(1);
    DActorCreateMng::at(counter).set_unk_8(value);
    if value >= 30 {
        DActorCreateMng::at(counter).set_unk_8(0);
    }
}

// ---------------------------------------------------------------------------
// 0x80068CE0 - 400 - 8 * counter
// ---------------------------------------------------------------------------

/// Returns `400.0f - 8.0f * counter` and then advances the third counter.
///
/// # Original
/// - Ghidra: `FUN_80068CE0` at `0x80068CE0` (100 bytes)
/// - Symbol: `dActorCreateMng_c::addMapObjZposCount()`
/// - Evidence: `work/ghidra/main-gb/export/80068ce0_FUN_80068ce0.c`
/// - observed: prologue at `0x80068CE0`, `blr` at `0x80068D40`; padding at
///   `0x80068D44..0x80068D4C` precedes `0x80068D50`, so 100 bytes is exact.
/// - observed: `lfs r1,-0x74a8(r2)` = `0x8042BBD8` = `8.0f`,
///   `lfs r0,-0x74ac(r2)` = `0x8042BBD4` = `400.0f`, `fsubs f31,f0,f1`.
///
/// # Arguments
/// - `counter`: pointer to the third 30-step counter (`+0x08`).
///
/// # Returns
/// `400.0f - 8.0f * (counter before increment)`.
///
/// # Side effects
/// Increments the counter via [`d_actor_create_mng_inc_map_obj_zpos_count`].
///
/// # Safety
/// `counter` must be a readable/writable `i32`.
///
/// # Confidence
/// high - the constants and both arithmetic instructions are literal.
pub unsafe fn d_actor_create_mng_add_map_obj_zpos_count(counter: usize) -> f32 {
    let base = platform::read_f32(F32_400_8042BBD4_E);
    let step = platform::read_f32(F32_8_8042BBD8_E);
    let value = base - step * (DActorCreateMng::at(counter).unk_8() as f32);
    d_actor_create_mng_inc_map_obj_zpos_count(counter);
    value
}

// ---------------------------------------------------------------------------
// 0x80068D50 - increment the fourth 30-step counter
// ---------------------------------------------------------------------------

/// Increments the `i32` at `+0x0C` and wraps it back to zero after `30`.
///
/// The float getter for this fourth counter is the next entry (`0x80068D70`);
/// it is outside this lane, so only the increment half is translated here.
///
/// # Original
/// - Ghidra: `FUN_80068D50` at `0x80068D50` (32 bytes)
/// - Symbol: `dActorCreateMng_c::incMapObjZposCount_layer2()`
/// - Evidence: `work/ghidra/main-gb/export/80068d50_FUN_80068d50.c`
/// - observed: `lwz 0xc(r3)` / `addi` / `stw` / `cmpi ...,30` / `bclr` /
///   `stw 0` / `blr` at `0x80068D50..0x80068D6C`; 32 bytes is exact.
///
/// # Arguments
/// - `counter`: pointer to the word at `+0x0C`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `counter` must be a writable `i32`.
///
/// # Confidence
/// high - five instructions, no other effects.
pub unsafe fn d_actor_create_mng_inc_map_obj_zpos_count_layer2(counter: usize) {
    let value = ((DActorCreateMng::at(counter).unk_c()) as i32).wrapping_add(1);
    DActorCreateMng::at(counter).set_unk_c(value as u32);
    if value >= 30 {
        DActorCreateMng::at(counter).set_unk_c(0);
    }
}

// ---------------------------------------------------------------------------
// 0x80068D70 - phase 4 of the four-step motion ramp
// ---------------------------------------------------------------------------

/// Returns the fourth ramp leg and advances its counter.
///
/// `this + 0x0C` is a `u32` step counter. The result is
/// `-3100.0f - 8.0f * (counter as f32)`, computed from the counter value as it
/// was *before* [`FN_80068D50_F`] adds one and wraps it back to `0` at `30`.
/// The counter is converted with the usual `0x43300000` bias pair, i.e. as an
/// unsigned word, and the multiply/subtract are single-precision.
///
/// The three sibling legs are `0x80068BC0` (`+0x00`, `1900.0f - 16.0f * c`),
/// `0x80068C50` (`+0x04`, `-2500.0f + 16.0f * c`) and `0x80068CE0` (`+0x08`,
/// `400.0f - 8.0f * c`); the four together sweep a 30-step cycle, which is why
/// the counter helper clamps at `30`.
///
/// # Original
/// - Ghidra: `FUN_80068d70` at `0x80068D70` (100 bytes)
/// - Symbol: `dActorCreateMng_c::addMapObjZposCount_layer2()`
/// - Evidence: `work/ghidra/main-gb/export/80068d70_FUN_80068d70.c`
/// - observed: `bclr 20,0` at `0x80068DD0`, so the 100-byte `functions.tsv` size
///   is the real extent.
/// - observed: `lfs f1,r2-0x74A8` = `0x8042BBD8` = `8.0f` and
///   `lfs f0,r2-0x74A4` = `0x8042BBDC` = `-3100.0f` with `r2 = 0x80433080`.
/// - observed: the `bl 0x80068D50` is issued with `r3` still holding `this`, so
///   the export's `FUN_80068d50(dVar1)` argument is a decompiler artefact.
///
/// # Arguments
/// - `this`: object whose `+0x00..+0x0C` are four independent ramp counters;
///   this leg reads and advances `+0x0C`.
///
/// # Returns
/// `-3100.0f - 8.0f * counter`.
///
/// # Side effects
/// Advances `+0x0C` through `0x80068D50` (add one, wrap at `30`).
///
/// # Safety
/// `this + 0x0C` must be readable and writable.
///
/// # Confidence
/// high - the constant pair, the pre-increment read order and the argument of
/// the counter helper are all literal, and the same shape is visible in the
/// three sibling exports.
///
/// # Conversion
/// The counter goes through the `0x8042BBC8 = 0x43300000_80000000` bias pair:
/// `xoris` flips bit 31 and the subtracted double is `2^52 + 2^31`, so the word
/// is read as **signed** (`counter as i32 as f32`), not as unsigned.
pub unsafe fn d_actor_create_mng_add_map_obj_zpos_count_layer2(this: usize) -> f32 {
    let counter = DActorCreateMng::at(this).unk_c();
    let step = platform::read_f32(F_8042BBD8_F);
    let base = platform::read_f32(F_8042BBDC_F);
    let leg = base - step * ((counter as i32) as f32);
    platform::call1(FN_80068D50_F, this as u32);
    leg
}
