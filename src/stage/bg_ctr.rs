//! `dBg_ctr_c`: 25 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


/// Advances every BG scroll layer of a scene to the current camera position.
///
/// The scene's first word points at the camera owner. The three floats at
/// owner `+0xAC..+0xB4` are the camera x/y/z; the three words at scene
/// `+0x94..+0x9C` are the layer origins (singles) and `+0xB0`/
/// `+0xB4` are the horizontal/vertical accumulators. After the per-layer
/// update the accumulators are cleared.
///
/// # Original
/// - Ghidra: `FUN_80080170` at `0x80080170` (288 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80080170_FUN_80080170.c`
/// - observed: a `+0x6C`-linked list at `+0x0C` and two four-entry arrays at
///   `+0x18` and `+0x28` are passed to `0x8007FFA0` with selector `0`, `1`
///   and `2`; the function then stores the `r2-0x71F8` zero at `+0xB0`/`+0xB4`.
///
/// # Arguments
/// - `scene`: BG scene/manager base whose `+0x00` word points at the camera
///   owner.
///
/// # Side effects
/// Calls `0x8007FFA0` once per active layer; writes the two accumulators.
///
/// # Safety
/// `scene` and `[scene]` must be readable and the layer objects writable.
///
/// # Confidence
/// medium - the field arithmetic is observed; the camera/layer naming is
/// inferred from the matching collision-area edge accessors.
pub unsafe fn bg_scene_follow_layers(scene: usize) {
    let owner = read_u32(scene) as usize;
    // observed 0x80080190..0x800801CC: origins and accumulators are `lfs`
    // singles, not integers.
    let origin_x = read_f32(scene + 0x94);
    let origin_y = read_f32(scene + 0x98);
    let origin_z = read_f32(scene + 0x9c);
    let accum_x = read_f32(scene + 0xb0);
    let accum_y = read_f32(scene + 0xb4);
    let mut position = crate::platform::GuestLocal::new( [0f32;
 3]);
    position[0] = (read_f32(owner + 0xac) - origin_x) + accum_x;
    position[1] = (read_f32(owner + 0xb0) - origin_y) + accum_y;
    position[2] = read_f32(owner + 0xb4) - origin_z;
    // observed: the linked list starts at scene+0x0C and follows +0x6C.
    let mut layer = read_u32(scene + 0x0c) as usize;
    while layer != 0 {
        platform::call4(
            0x8007_FFA0,
            scene as u32,
            layer as u32,
            position.as_ptr() as u32,
            0,
        );
        layer = read_u32(layer + 0x6c) as usize;
    }
    for index in 0..4usize {
        let entry = read_u32(scene + 0x18 + index * 4) as usize;
        if entry != 0 {
            platform::call4(
                0x8007_FFA0,
                scene as u32,
                entry as u32,
                position.as_ptr() as u32,
                1,
            );
        }
    }
    for index in 0..4usize {
        let entry = read_u32(scene + 0x28 + index * 4) as usize;
        if entry != 0 {
            platform::call4(
                0x8007_FFA0,
                scene as u32,
                entry as u32,
                position.as_ptr() as u32,
                2,
            );
        }
    }
    // observed: the source is the 0.0f small-data float read as a word.
    let zero = read_u32(F_ZERO_WAVE18);
    write_u32(scene + 0xb0, zero);
    write_u32(scene + 0xb4, zero);
}

/// Adds a handle to the first free slot of the scene's `+0x18` array.
///
/// # Original
/// - Ghidra: `FUN_800803f0` at `0x800803F0` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800803f0_FUN_800803f0.c`
/// - observed: four unrolled equality tests at `+0x18..+0x24`, then a
///   four-iteration scan that stores at the first zero slot.
///
/// # Arguments
/// - `scene`: BG scene base.
/// - `handle`: word to insert.
///
/// # Returns
/// `1` when the handle was already present or a free slot was filled, `0` when
/// all four slots hold another value.
///
/// # Safety
/// `scene..scene+0x38` must be readable/writable.
///
/// # Confidence
/// high - the two loops and every comparison are explicit.
pub unsafe fn bg_scene_layer_add_a(scene: usize, handle: u32) -> u32 {
    for index in 0..4usize {
        if read_u32(scene + 0x18 + index * 4) == handle {
            return 1;
        }
    }
    for index in 0..4usize {
        let slot = scene + 0x18 + index * 4;
        if read_u32(slot) == 0 {
            write_u32(slot, handle);
            return 1;
        }
    }
    0
}

/// Adds a handle to the first free slot of the scene's `+0x28` array.
///
/// # Original
/// - Ghidra: `FUN_80080530` at `0x80080530` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80080530_FUN_80080530.c`
/// - observed: identical to `0x800803F0` but with the base `+0x28`.
///
/// # Arguments
/// - `scene`: BG scene base.
/// - `handle`: word to insert.
///
/// # Returns
/// `1` when inserted or already present, `0` when the array is full.
///
/// # Safety
/// `scene..scene+0x48` must be readable/writable.
///
/// # Confidence
/// high - the body is a literal copy of the `+0x18` variant.
pub unsafe fn bg_scene_layer_add_b(scene: usize, handle: u32) -> u32 {
    for index in 0..4usize {
        if read_u32(scene + 0x28 + index * 4) == handle {
            return 1;
        }
    }
    for index in 0..4usize {
        let slot = scene + 0x28 + index * 4;
        if read_u32(slot) == 0 {
            write_u32(slot, handle);
            return 1;
        }
    }
    0
}

/// Clears the BG scene's per-layer bookkeeping.
///
/// The eleven words `+0x0C..+0x34` are zeroed in the order printed by Ghidra,
/// the low bit of `+0xD8` is kept, and either the `+0x3C` pointer or the
/// `+0xC4` `u16` is cleared depending on whether `+0x3C` was set.
///
/// # Original
/// - Ghidra: `FUN_800805d0` at `0x800805D0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800805d0_FUN_800805d0.c`
/// - observed: the store order below; `+0xD8 &= 1`; `if (+0x3C != 0) {
///   +0x3C = 0 } else { +0xC4 = 0 }`.
///
/// # Arguments
/// - `scene`: BG scene base.
///
/// # Side effects
/// Clears the layer handles and one of the two camera/tile words.
///
/// # Safety
/// `scene..scene+0xD9` must be readable/writable.
///
/// # Confidence
/// high - every store and the branch are visible.
pub unsafe fn bg_scene_layer_clear(scene: usize) {
    write_u32(scene + 0x0c, 0);
    write_u32(scene + 0x10, 0);
    write_u32(scene + 0x14, 0);
    write_u32(scene + 0x18, 0);
    write_u32(scene + 0x28, 0);
    write_u32(scene + 0x1c, 0);
    write_u32(scene + 0x2c, 0);
    write_u32(scene + 0x20, 0);
    write_u32(scene + 0x30, 0);
    write_u32(scene + 0x24, 0);
    write_u32(scene + 0x34, 0);
    write_u32(scene + 0xd8, read_u32(scene + 0xd8) & 1);
    if read_u32(scene + 0x3c) != 0 {
        write_u32(scene + 0x3c, 0);
        return;
    }
    write_u16(scene + 0xc4, 0);
}

/// Returns `1` when a layer should be processed without asking its vtable.
///
/// # Original
/// - Ghidra: `FUN_80080d00` at `0x80080D00` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80080d00_FUN_80080d00.c`
/// - observed: `if (this[0x34] & 0x80000) return 1; if (this[0x13] == 0)
///   return 0; return this[0x13](*this);` - the indirect jump has no recovered
///   prototype, so the argument is the first word of the object.
///
/// # Arguments
/// - `this`: BG scene layer object.
///
/// # Returns
/// The vtable result, or the constant `1`/`0` from the two guards.
///
/// # Safety
/// A non-null `+0x4C` entry must be callable with one integer argument.
///
/// # Confidence
/// medium - the guard is explicit; the call is an unrecovered indirect jump.
pub unsafe fn bg_scene_layer_mode_a(this: usize) -> u32 {
    if (read_u32(this + 0xd0) & 0x0008_0000) != 0 {
        return 1;
    }
    let function = read_u32(this + 0x4c) as usize;
    if function == 0 {
        return 0;
    }
    platform::call1(function, read_u32(this))
}

/// Same query as [`bg_scene_layer_mode_a`] with the `0x100000` flag and the
/// `+0x50` callback slot.
///
/// # Original
/// - Ghidra: `FUN_80080d40` at `0x80080D40` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80080d40_FUN_80080d40.c`
/// - observed: `if (this[0x34] & 0x100000) return 1; if (this[0x14] == 0)
///   return 0; return this[0x14](*this);`
///
/// # Arguments
/// - `this`: BG scene layer object.
///
/// # Returns
/// The callback result or the guard constants.
///
/// # Safety
/// A non-null `+0x50` entry must be callable with one integer argument.
///
/// # Confidence
/// medium - same unrecovered indirect call as the sibling above.
pub unsafe fn bg_scene_layer_mode_b(this: usize) -> u32 {
    if (read_u32(this + 0xd0) & 0x0010_0000) != 0 {
        return 1;
    }
    let function = read_u32(this + 0x50) as usize;
    if function == 0 {
        return 0;
    }
    platform::call1(function, read_u32(this))
}

/// Same query as [`bg_scene_layer_mode_a`] with the `0x200000` flag and the
/// `+0x54` callback slot.
///
/// # Original
/// - Ghidra: `FUN_80080d80` at `0x80080D80` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80080d80_FUN_80080d80.c`
/// - observed: `if (this[0x34] & 0x200000) return 1; if (this[0x15] == 0)
///   return 0; return this[0x15](*this);`
///
/// # Arguments
/// - `this`: BG scene layer object.
///
/// # Returns
/// The callback result or the guard constants.
///
/// # Safety
/// A non-null `+0x54` entry must be callable with one integer argument.
///
/// # Confidence
/// medium - same unrecovered indirect call as the two siblings above.
pub unsafe fn bg_scene_layer_mode_c(this: usize) -> u32 {
    if (read_u32(this + 0xd0) & 0x0020_0000) != 0 {
        return 1;
    }
    let function = read_u32(this + 0x54) as usize;
    if function == 0 {
        return 0;
    }
    platform::call1(function, read_u32(this))
}

/// Rejects flags that would disable a BG scroll layer.
///
/// # Original
/// - Ghidra: `FUN_80081030` at `0x80081030` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081030_FUN_80081030.c`
/// - observed: `if (flags & 0xA0000000) return 0; if (flags & 0x40000000)
///   && (this[0x34] & 0x800) return 0; return 1;`
///
/// # Arguments
/// - `this`: BG scene layer object (`+0xD0` mask).
/// - `flags`: candidate flags.
///
/// # Returns
/// `1` when the layer may scroll, `0` otherwise.
///
/// # Safety
/// `this..this+0xD4` must be readable.
///
/// # Confidence
/// high - three tests and three constants.
pub unsafe fn bg_scene_scroll_allowed(this: usize, flags: u32) -> u32 {
    if (flags & 0xa000_0000) != 0 {
        return 0;
    }
    if (flags & 0x4000_0000) != 0 && (read_u32(this + 0xd0) & 0x800) != 0 {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80080290 / 0x80080670: point and wrap tests
// ---------------------------------------------------------------------------

/// Wraps a position around a circular stage boundary.
///
/// When `+0xC4` holds a non-zero turn angle, the function converts the
/// position offset into polar coordinates (`atan2` from `0x80237ED0`), adds
/// the stored angle, evaluates `sin`/`cos` through `0x80237C40`/`0x80237BD0`
/// at 1/256 scale, and writes the point back on the circle. `0x80101AA0`
/// applies the stage's horizontal wrap to x only.
///
/// # Original
/// - Ghidra: `FUN_80080290` at `0x80080290` (348 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80080290_FUN_80080290.c`
/// - observed: `if (*(short *)(param_1 + 0xc4) == 0) return;`,
///   `FUN_802be470(dx*dx+dy*dy)`, `FUN_80237ed0(dy,dx)`, then four
///   `FUN_80237c40`/`FUN_80237bd0` calls scaled by `[r2-0x71F0]`.
///
/// # Arguments
/// - `this`: object with the centre at `+0x58`/`+0x5C` and the angle at
///   `+0xC4`.
/// - `position`: in/out `[x, y]` float pair.
///
/// # Side effects
/// Rewrites both floats of `position`.
///
/// # Safety
/// `this+0x58..+0xC6` and `position..position+8` must be accessible.
///
/// # Confidence
/// medium - the math is observed, but the four `sin`/`cos` calls include two
/// dead results and the `s16` conversions come from paired-single GQR forms.
pub unsafe fn stage_circle_wrap(this: usize, position: usize) {
    let stored_angle = read_u16(this + 0xc4) as i16;
    if stored_angle == 0 {
        return;
    }
    let dy = read_f32(position + 4) - read_f32(this + 0x5c);
    let dx = read_f32(position) - read_f32(this + 0x58);
    let radius = call1_f64(0x802B_E470, (dx * dx + dy * dy) as f64);
    let atan = call2_f64_i16(0x8023_7ED0, dy as f64, dx as f64);
    let angle = stored_angle.wrapping_add(atan);
    // observed: `sth` then `psq_l ...,1,3`: GQR3 reads the halfword back
    // unsigned.
    let radians =
        (read_f32(W23_F_ANGLE_SCALE) as f64 * angle as u16 as f64) as f32 as f64;
    // observed: the original evaluates sin/cos twice; the first pair's results
    // are discarded but the calls remain in the body.
    call1_f64(0x8023_7C40, radians);
    call1_f64(0x8023_7BD0, radians);
    let sin = call1_f64(0x8023_7C40, radians);
    let x = read_f32(this + 0x58) + (radius * sin) as f32;
    let wrapped_x = call1_f64(0x8010_1AA0, x as f64) as f32;
    write_f32(position, wrapped_x);
    let cos = call1_f64(0x8023_7BD0, radians);
    write_f32(position + 4, read_f32(this + 0x5c) + (radius * cos) as f32);
}

// ---------------------------------------------------------------------------
// 0x8007F7A0
// ---------------------------------------------------------------------------

/// Constructs the eight 8-byte element slots of a scroll layer and resets it.
///
/// # Original
/// - Ghidra: `FUN_8007f7a0` at `0x8007F7A0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007f7a0_FUN_8007f7a0.c`
/// - observed: `FUN_802dc9a0(param_1 + 0x60,&DAT_8007f800,FUN_80006df0,8,4);`
///   then `FUN_8007f8a0(param_1);` and `return param_1;`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
///
/// # Returns
/// `layer`.
///
/// # Side effects
/// Builds the four 8-byte array elements at `+0x60` and resets the layer.
///
/// # Safety
/// `layer+0x60..+0x80` must be writable and the element constructor callable.
///
/// # Confidence
/// high - the `0x802DC9A0(dst, ctor, dtor, stride, count)` shape is the one
/// already documented for [`crate::runtime::cpp`], and the count/stride are
/// literal.
pub unsafe fn fn_8007f7a0(layer: usize) -> usize {
    platform::call5(
        W29_ARRAY_BUILD,
        (layer + 0x60) as u32,
        W33_LAYER_ELEMENT_CTOR as u32,
        W33_LAYER_ELEMENT_DTOR as u32,
        8,
        4,
    );
    fn_8007f8a0(layer);
    layer
}

// ---------------------------------------------------------------------------
// 0x8007F810
// ---------------------------------------------------------------------------

/// Destroys a scroll layer and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8007f810` at `0x8007F810` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007f810_FUN_8007f810.c`
/// - observed: `if (param_1 != 0) { FUN_8007f950(); ... }` (the unlink call keeps
///   `r3`), then `FUN_802dca98(param_1 + 0x60,FUN_80006df0,8,4);`, then the
///   optional `FUN_802b9280(param_1)` when `0 < param_2`, and `return param_1;`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
/// - `flag`: positive to free the object itself.
///
/// # Returns
/// `layer`.
///
/// # Side effects
/// Unlinks the layer, destroys its array and may free it.
///
/// # Safety
/// `layer` must be null or a live scroll layer.
///
/// # Confidence
/// high - three literal calls behind one null test.
pub unsafe fn fn_8007f810(layer: usize, flag: i32) -> usize {
    if layer != 0 {
        fn_8007f950(layer);
        platform::call4(
            DESTROY_ARRAY,
            (layer + 0x60) as u32,
            W33_LAYER_ELEMENT_DTOR as u32,
            8,
            4,
        );
        if flag > 0 {
            platform::call1(DELETE_ONE, layer as u32);
        }
    }
    layer
}

// ---------------------------------------------------------------------------
// 0x8007F8A0
// ---------------------------------------------------------------------------

/// Resets the mutable half of a scroll layer to its construction values.
///
/// Clears the thirteen words at `+0x04..+0x38` (links, the two four-entry
/// arrays and the callback slots), clears the `+0xDC` "linked" byte, sets the
/// `+0xE0` generation stamp to `-1` and writes the zero word into the two
/// accumulators at `+0xB0`/`+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_8007f8a0` at `0x8007F8A0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007f8a0_FUN_8007f8a0.c`
/// - observed: the thirteen zero stores (`+4`, `+8`, `+0xC`, `+0x10`, `+0x14`,
///   `+0x18`, `+0x28`, `+0x1C`, `+0x2C`, `+0x20`, `+0x30`, `+0x24`, `+0x34`),
///   `*(undefined1 *)(param_1 + 0xdc) = 0;`, `*(undefined4 *)(param_1 + 0xe0)
///   = 0xffffffff;` and the two copies of `*(undefined4 *)(unaff_r2 + -0x71f8)`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the field block above.
///
/// # Safety
/// `layer+0x04..+0xE4` must be writable.
///
/// # Confidence
/// high - every store is literal; the zero word is copied verbatim.
pub unsafe fn fn_8007f8a0(layer: usize) {
    for offset in [0x04usize, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x28, 0x1c, 0x2c, 0x20, 0x30, 0x24, 0x34]
    {
        write_u32(layer + offset, 0);
    }
    write_u8(layer + 0xdc, 0);
    write_u32(layer + 0xe0, 0xffff_ffff);
    let zero = read_u32(W33_F_ZERO_WORD);
    write_u32(layer + 0xb0, zero);
    write_u32(layer + 0xb4, zero);
}

// ---------------------------------------------------------------------------
// 0x8007F900
// ---------------------------------------------------------------------------

/// Links a scroll layer at the head of the global scroll-layer list.
///
/// A layer whose `+0xDC` byte is already set is returned from immediately, so
/// the insert is idempotent. Otherwise the layer becomes the new head; when the
/// list was empty it also becomes the tail, and when it was not, `+0x08` is
/// spliced in front of the previous head's own `+0x08` link.
///
/// # Original
/// - Ghidra: `FUN_8007f900` at `0x8007F900` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007f900_FUN_8007f900.c`
/// - observed: the `+0xDC` early return, `iVar1 = *(int *)(r13 - 0x58a0);`,
///   `*(int *)(param_1 + 4) = iVar1;`, `*(int *)(r13 - 0x58a0) = param_1;`,
///   the empty-list branch writing `r13 - 0x589c`, the non-empty branch writing
///   `iVar1+8`, and the final `+0xDC = 1`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mutates the list head/tail globals and the layer's `+0x04`/`+0x08`/`+0xDC`.
///
/// # Safety
/// The global list must be consistent and `layer` writable through `+0xDC`.
///
/// # Confidence
/// high - the whole link edit is literal; only the link role names are
/// inferred (`+0x04` toward the head, `+0x08` toward the tail).
pub unsafe fn fn_8007f900(layer: usize) {
    if read_u8(layer + 0xdc) != 0 {
        return;
    }
    let old_head = read_u32(W33_G_SCROLL_HEAD) as usize;
    write_u32(layer + 4, old_head as u32);
    write_u32(W33_G_SCROLL_HEAD, layer as u32);
    if old_head == 0 {
        write_u32(layer + 8, read_u32(W33_G_SCROLL_TAIL));
        write_u32(W33_G_SCROLL_TAIL, layer as u32);
    } else {
        write_u32(layer + 8, read_u32(old_head + 8));
        write_u32(old_head + 8, layer as u32);
    }
    write_u8(layer + 0xdc, 1);
}

// ---------------------------------------------------------------------------
// 0x8007F950
// ---------------------------------------------------------------------------

/// Unlinks a scroll layer from the global list and resets it.
///
/// # Original
/// - Ghidra: `FUN_8007f950` at `0x8007F950` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007f950_FUN_8007f950.c`
/// - observed: the `+0xDC` "not linked" early return, the two-sided splice
///   (`if (*(int *)(param_1 + 4) == 0) tail = *(int *)(param_1 + 8); else
///   *(int *)(*(int *)(param_1 + 4) + 8) = *(int *)(param_1 + 8);` and the
///   symmetric `+0x08`/`+0x04` pair), then `FUN_8007f8a0();` with `r3` still
///   holding the layer.
///
/// # Arguments
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Repairs the list head/tail, then resets the layer through [`fn_8007f8a0`].
///
/// # Safety
/// The global list must contain `layer` and be consistent.
///
/// # Confidence
/// high - the splice is literal and the reset callee is the sibling above.
pub unsafe fn fn_8007f950(layer: usize) {
    if read_u8(layer + 0xdc) == 0 {
        return;
    }
    if read_u32(layer + 4) == 0 {
        write_u32(W33_G_SCROLL_TAIL, read_u32(layer + 8));
    } else {
        let forward = read_u32(layer + 4) as usize;
        write_u32(forward + 8, read_u32(layer + 8));
    }
    if read_u32(layer + 8) == 0 {
        write_u32(W33_G_SCROLL_HEAD, read_u32(layer + 4));
    } else {
        let backward = read_u32(layer + 8) as usize;
        write_u32(backward + 4, read_u32(layer + 4));
    }
    fn_8007f8a0(layer);
}

// ---------------------------------------------------------------------------
// 0x8007F9B0
// ---------------------------------------------------------------------------

/// Initialises a scroll layer's owner, masks, callbacks and stamps.
///
/// The layer's `+0x00` word becomes the owner object, `+0xBC` points at
/// `owner+0x104` and `+0xC0` copies the `u16` found there (the layer's tile
/// id). The three words `param_3..param_5` go to `+0x40..+0x48`, the two bytes
/// to `+0xDD`/`+0xDE`, the three callbacks `0x80080DC0`/`0x80080DE0`/
/// `0x80080E00` to `+0x4C..+0x54`, and the zero word to `+0xB0`/`+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_8007f9b0` at `0x8007F9B0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007f9b0_FUN_8007f9b0.c`
/// - observed: `*param_1 = param_2;`, `param_1[0x2f] = param_2 + 0x104;`,
///   `*(undefined2 *)(param_1 + 0x30) = *(undefined2 *)(param_2 + 0x104);`,
///   the `[0x2c]`/`[0x2d]` zero copies, `[0x10..0x12]`, the two byte stores,
///   the three `&LAB_80080dc0/e0/00` stores and the
///   `r13-0x5898`/`r13-0x5894` generation update copied into `[0x38]`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
/// - `owner`: source object; its `+0x104` word is the tile/layer id.
/// - `a3`/`a4`/`a5`: stored at `+0x40`/`+0x44`/`+0x48`.
/// - `mask`: stored at `+0xDD` (layer mask).
/// - `group`: stored at `+0xDE` (layer group).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the field block above and may bump
/// [`W33_G_SCROLL_GENERATION`].
///
/// # Safety
/// `owner+0x104` must be readable and `layer` writable through `+0xE0`.
///
/// # Confidence
/// high - all stores are literal; the callback roles are inferred from how
/// `0x8007F900`/`0x8007F950` and the list walks treat the object.
pub unsafe fn fn_8007f9b0(
    layer: usize,
    owner: usize,
    a3: u32,
    a4: u32,
    a5: u32,
    mask: u8,
    group: u8,) {
    let zero = read_u32(W33_F_ZERO_WORD);
    write_u32(layer, owner as u32);
    write_u32(layer + 0xbc, (owner + 0x104) as u32);
    write_u16(layer + 0xc0, read_u16(owner + 0x104));
    write_u32(layer + 0xb0, zero);
    write_u32(layer + 0xb4, zero);
    write_u32(layer + 0x40, a3);
    write_u32(layer + 0x44, a4);
    write_u32(layer + 0x48, a5);
    write_u8(layer + 0xdd, mask);
    write_u8(layer + 0xde, group);
    write_u32(layer + 0x4c, 0x8008_0DC0);
    write_u32(layer + 0x50, 0x8008_0DE0);
    write_u32(layer + 0x54, 0x8008_0E00);
    if read_u32(W33_G_SCROLL_SOURCE) != owner as u32 {
        write_u32(W33_G_SCROLL_SOURCE, owner as u32);
        write_u32(
            W33_G_SCROLL_GENERATION,
            read_u32(W33_G_SCROLL_GENERATION).wrapping_add(1),
        );
    }
    write_u32(layer + 0xe0, read_u32(W33_G_SCROLL_GENERATION));
}

// ---------------------------------------------------------------------------
// 0x8007FCE0
// ---------------------------------------------------------------------------

/// Advances the layer's horizontal edge from a scroll delta.
///
/// The new edge is `value - owner+0xD0` truncated to an integer and stored at
/// `+0x80`; the old edge is reloaded first so the difference lands in the
/// `+0xB0` accumulator when bit `0` of the `+0xD0` flag word is set.
///
/// # Original
/// - Ghidra: `FUN_8007fce0` at `0x8007FCE0` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fce0_FUN_8007fce0.c`
/// - observed: `fVar2 = (float)param_2[0x20];`,
///   `fVar1 = (float)(param_1 - (double)*(float *)(*param_2 + 0xd0));`,
///   `param_2[0x20] = (int)fVar1;`, the `param_2[0x34] & 1` gate and
///   `param_2[0x2c] = (int)(fVar1 - fVar2);`.
///
/// # Arguments
/// - `value`: new horizontal position (double in the original).
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `layer+0x80` and, when the flag is set, `layer+0xB0`.
///
/// # Safety
/// `layer` and `*(layer+0x00)+0xD0` must be readable.
///
/// # Confidence
/// medium - the arithmetic is literal, but the two fields hold integers in the
/// export while their consumers treat them as coordinates; the conversions are
/// kept exactly as printed.
pub unsafe fn fn_8007fce0(value: f64, layer: usize) {
    let owner = read_u32(layer) as usize;
    let previous = read_f32(layer + 0x80);
    let current = (value as f32) - read_f32(owner + 0xd0);
    write_f32(layer + 0x80, current);
    if (read_u32(layer + 0xd0) & 1) == 0 {
        return;
    }
    write_f32(layer + 0xb0, current - previous);
}

// ---------------------------------------------------------------------------
// 0x8007FD10
// ---------------------------------------------------------------------------

/// Advances the layer's vertical edge from a scroll delta.
///
/// The mirror image of [`fn_8007fce0`] using the owner's `+0xD4` origin, the
/// layer's `+0x84` edge and the `+0xB4` accumulator.
///
/// # Original
/// - Ghidra: `FUN_8007fd10` at `0x8007FD10` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fd10_FUN_8007fd10.c`
/// - observed: `fVar2 = (float)param_2[0x21];`,
///   `fVar1 = (float)(param_1 - (double)*(float *)(*param_2 + 0xd4));`,
///   `param_2[0x21] = (int)fVar1;`, the `param_2[0x34] & 1` gate and
///   `param_2[0x2d] = (int)(fVar1 - fVar2);`.
///
/// # Arguments
/// - `value`: new vertical position (double in the original).
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `layer+0x84` and, when the flag is set, `layer+0xB4`.
///
/// # Safety
/// `layer` and `*(layer+0x00)+0xD4` must be readable.
///
/// # Confidence
/// medium - same reasoning as [`fn_8007fce0`].
pub unsafe fn fn_8007fd10(value: f64, layer: usize) {
    let owner = read_u32(layer) as usize;
    let previous = read_f32(layer + 0x84);
    let current = (value as f32) - read_f32(owner + 0xd4);
    write_f32(layer + 0x84, current);
    if (read_u32(layer + 0xd0) & 1) == 0 {
        return;
    }
    write_f32(layer + 0xb4, current - previous);
}

// ---------------------------------------------------------------------------
// 0x8007FD40
// ---------------------------------------------------------------------------

/// Sets the layer's second horizontal edge from a scroll position.
///
/// Unlike [`fn_8007fce0`] this variant never touches an accumulator.
///
/// # Original
/// - Ghidra: `FUN_8007fd40` at `0x8007FD40` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fd40_FUN_8007fd40.c`
/// - observed: `param_2[0x22] = (int)(float)(param_1 -
///   (double)*(float *)(*param_2 + 0xd0));`.
///
/// # Arguments
/// - `value`: new horizontal position (double in the original).
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `layer+0x88`.
///
/// # Safety
/// `layer` and `*(layer+0x00)+0xD0` must be readable.
///
/// # Confidence
/// high - one subtraction, one truncation and one store.
pub unsafe fn fn_8007fd40(value: f64, layer: usize) {
    let owner = read_u32(layer) as usize;
    let current = (value as f32) - read_f32(owner + 0xd0);
    write_f32(layer + 0x88, current);
}

// ---------------------------------------------------------------------------
// 0x8007FD60
// ---------------------------------------------------------------------------

/// Sets the layer's second vertical edge from a scroll position.
///
/// # Original
/// - Ghidra: `FUN_8007fd60` at `0x8007FD60` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fd60_FUN_8007fd60.c`
/// - observed: `param_2[0x23] = (int)(float)(param_1 -
///   (double)*(float *)(*param_2 + 0xd4));`.
///
/// # Arguments
/// - `value`: new vertical position (double in the original).
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `layer+0x8C`.
///
/// # Safety
/// `layer` and `*(layer+0x00)+0xD4` must be readable.
///
/// # Confidence
/// high - one subtraction, one truncation and one store.
pub unsafe fn fn_8007fd60(value: f64, layer: usize) {
    let owner = read_u32(layer) as usize;
    let current = (value as f32) - read_f32(owner + 0xd4);
    write_f32(layer + 0x8c, current);
}

// ---------------------------------------------------------------------------
// 0x8007FD80
// ---------------------------------------------------------------------------

/// Points the layer at a tile reference and caches its `u16` id.
///
/// # Original
/// - Ghidra: `FUN_8007fd80` at `0x8007FD80` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fd80_FUN_8007fd80.c`
/// - observed: `if (*(undefined2 **)(param_1 + 0xbc) == param_2) return;` then
///   `*(undefined2 **)(param_1 + 0xbc) = param_2;` and
///   `*(undefined2 *)(param_1 + 0xc0) = *param_2;`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
/// - `tile`: address of the `u16` tile id (normally `owner+0x104`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `layer+0xBC` and `layer+0xC0`, unless the pointer is unchanged.
///
/// # Safety
/// `tile` must be readable for two bytes.
///
/// # Confidence
/// high - the identity test and the two stores are literal.
pub unsafe fn fn_8007fd80(layer: usize, tile: usize) {
    if read_u32(layer + 0xbc) as usize == tile {
        return;
    }
    write_u32(layer + 0xbc, tile as u32);
    write_u16(layer + 0xc0, read_u16(tile));
}

// ---------------------------------------------------------------------------
// 0x8007FDA0
// ---------------------------------------------------------------------------

/// Rebuilds a scroll layer's quad and centre after its edges moved.
///
/// The layer's camera position is recomputed as the sum of the owner's
/// `+0xAC..+0xB4` and `+0xD0..+0xD8` triples ([`W33_CAMERA_SUM`]) and stored as
/// two truncated integers at `+0x58`/`+0x5C`. The tile id at `*(+0xBC)` is read,
/// the remainder against the cached `+0xC0` id is stored at `+0xC2`/`+0xC4`,
/// and the previous centre is copied to `+0xA8`/`+0xAC`.
///
/// In mode `+0xC8 == 1` the quad collapses to the camera position plus the
/// `+0x80`/`+0x84` offsets. Otherwise the four edges `+0x80..+0x8C` are rotated
/// by the `s16` remainder scaled through [`W33_F_TRIG_SCALE`], giving the four
/// corner pairs `+0x60`/`+0x64`, `+0x68`/`+0x6C`, `+0x70`/`+0x74` and
/// `+0x78`/`+0x7C`; their average becomes the centre `+0xA0`/`+0xA4`.
///
/// Finally the eight child layers are advanced through
/// [`bg_scene_follow_layers`], the three owner words `+0xAC..+0xB4` are stamped
/// into `+0x94..+0x9C`, and the cached tile id is refreshed.
///
/// # Original
/// - Ghidra: `FUN_8007fda0` at `0x8007FDA0` (500 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fda0_FUN_8007fda0.c`
/// - observed: `param_1[0xf] = 1;`, `FUN_8006ced0(&local_40,*param_1);`,
///   `FUN_80101aa0((double)local_40);`, the `[0x16]`/`[0x17]` stores, the
///   `+0x2f`/`+0x30` tile pair, `[0x2a] = [0x28]`/`[0x2b] = [0x29]`, the
///   `param_1[0x32] == 1` branch, the `+0x80237C40`/`+0x80237BD0` pair with
///   `r2-0x71F0` and `r2-0x71EC`, the eight corner stores, the
///   `FUN_80080170(param_1)` call, the three `*(int *)(iVar21 + 0xac/b0/b4)`
///   copies and the final `*(short *)(param_1 + 0x30) = sVar12;`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the layer's position, quad, centre and cached tile id; walks all
/// eight child layers.
///
/// # Safety
/// `layer`, `*(layer+0x00)`, `*(layer+0xBC)` and every child layer must be
/// readable/writable.
///
/// # Confidence
/// medium - the arithmetic and stores are literal, but the `0x80101AA0` call is
/// printed without a destination (it is executed and its result dropped here),
/// and the edge/quad field roles are inferred from their consumers.
pub unsafe fn fn_8007fda0(layer: usize) {
    write_u32(layer + 0x3c, 1);
    let mut centre = crate::platform::GuestLocal::new([0f32; 3]);
    platform::call2(
        W33_CAMERA_SUM,
        centre.as_mut_ptr() as u32,
        read_u32(layer),
    );
    // observed: the original's 0x80101AA0 call has no printed destination; it
    // is still executed, so the call stays and its result is dropped.
    let _ = call1_f64(CAMERA_X_WRAP, centre[0] as f64);
    let cx = centre[0];
    let cy = centre[1];
    write_f32(layer + 0x58, cx);
    write_f32(layer + 0x5c, cy);
    let tile = read_u16(read_u32(layer + 0xbc) as usize);
    let remainder = tile.wrapping_sub(read_u16(layer + 0xc0));
    write_u16(layer + 0xc2, remainder);
    write_u16(layer + 0xc4, remainder);
    write_u32(layer + 0xa8, read_u32(layer + 0xa0));
    write_u32(layer + 0xac, read_u32(layer + 0xa4));
    if read_i32(layer + 0xc8) == 1 {
        let x = cx + read_f32(layer + 0x80);
        let z = cy + read_f32(layer + 0x84);
        write_f32(layer + 0x58, x);
        write_f32(layer + 0x5c, z);
        write_f32(layer + 0xa0, x);
        write_f32(layer + 0xa4, z);
    } else {
        // observed 0x8007FE4C..0x8007FE7C: psq_l via GQR3 loads `tile` as unsigned u16.
        let radians = read_f32(W33_F_TRIG_SCALE) * (tile as f32);
        let trig_a = call1_f64(W33_TRIG_A, radians as f64) as f32;
        let trig_b = call1_f64(W33_TRIG_B, radians as f64) as f32;
        let x_edge = read_f32(layer + 0x80);
        let z_edge = read_f32(layer + 0x84);
        let x_far = read_f32(layer + 0x88);
        let z_far = read_f32(layer + 0x8c);
        let f13 = z_edge * trig_a;
        let f12 = x_edge * trig_b;
        let f9 = x_edge * trig_a;
        let f8 = z_edge * trig_b;
        let f5 = z_far * trig_a;
        let f4 = z_far * trig_b;
        let f3 = x_far * trig_b;
        let f2 = x_far * trig_a;
        let x0 = read_f32(layer + 0x58);
        let z0 = read_f32(layer + 0x5c);
        let corner_z_a = z0 + (f13 + f12);
        let corner_z_b = z0 + (f5 + f3);
        let corner_x_b = x0 + (f2 - f4);
        let corner_x_a = x0 + (f9 - f8);
        write_f32(layer + 0x60, corner_x_a);
        write_f32(layer + 0x64, corner_z_a);
        write_f32(layer + 0x68, x0 + (f9 - f4));
        write_f32(layer + 0x6c, z0 + (f5 + f12));
        write_f32(layer + 0x70, corner_x_b);
        write_f32(layer + 0x74, corner_z_b);
        write_f32(layer + 0x78, x0 + (f2 - f8));
        write_f32(layer + 0x7c, z0 + (f13 + f3));
        let half = read_f32(W33_F_HALF);
        write_f32(layer + 0xa0, (corner_x_a + corner_x_b) * half);
        write_f32(layer + 0xa4, (corner_z_a + corner_z_b) * half);
    }
    platform::in_frame(0x8008_0170, || bg_scene_follow_layers(layer));
    let owner = read_u32(layer) as usize;
    write_u32(layer + 0x94, read_u32(owner + 0xac));
    write_u32(layer + 0x98, read_u32(owner + 0xb0));
    write_u32(layer + 0x9c, read_u32(owner + 0xb4));
    write_u16(layer + 0xc0, tile);
}

// ---------------------------------------------------------------------------
// 0x8007FAD0
// ---------------------------------------------------------------------------

/// Forwards four coordinates from two point records to the blit entry point.
///
/// `param_3` and `param_4` are two consecutive `f32` pairs; they are widened to
/// the four `double` arguments `0x8007FA40` expects, followed by the eight
/// integer words of this function.
///
/// # Original
/// - Ghidra: `FUN_8007fad0` at `0x8007FAD0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fad0_FUN_8007fad0.c`
/// - observed: `FUN_8007fa40((double)*param_3,(double)param_3[1],
///   (double)*param_4,(double)param_4[1],param_1,param_2,param_5,param_6,
///   param_7,param_8,param_9,param_10);`.
///
/// # Arguments
/// - `p1`, `p2`: first two integer words.
/// - `p3`, `p4`: the two point records (x, y).
/// - `p5`..`p8`: words 5-8.
/// - `p9`: byte word 9.
/// - `p10`: word 10.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x8007FA40` draws or submits.
///
/// # Safety
/// Both point records must be readable for 8 bytes.
///
/// # Confidence
/// high - the argument list is printed in full at the single call site.
#[allow(clippy::too_many_arguments)]pub unsafe fn fn_8007fad0(
    p1: u32,
    p2: u32,
    p3: usize,
    p4: usize,
    p5: u32,
    p6: u32,
    p7: u32,
    p8: u32,
    p9: u8,
    p10: u32,) {
    w91_call_4f64_8u32(
        W91_CALL_8007FA40,
        read_f32(p3) as f64,
        read_f32(p3 + 4) as f64,
        read_f32(p4) as f64,
        read_f32(p4 + 4) as f64,
        p1,
        p2,
        p5,
        p6,
        p7,
        p8,
        p9 as u32,
        p10,
    );
}

// ---------------------------------------------------------------------------
// 0x8007FB10
// ---------------------------------------------------------------------------

/// Splits a seven-word draw record into two points and forwards it.
///
/// The record holds two `f32` pairs at `+0`/`+4` and `+8`/`+0xC`, followed by
/// three more words at `+0x10`/`+0x14`/`+0x18`. They are packed into the ten
/// arguments of [`fn_8007fad0`] together with this function's own three tail
/// words.
///
/// # Original
/// - Ghidra: `FUN_8007fb10` at `0x8007FB10` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fb10_FUN_8007fb10.c`
/// - observed: `local_4 = param_3[1]; local_8 = *param_3; local_c = param_3[3];
///   local_10 = param_3[2];` followed by
///   `FUN_8007fad0(param_1,param_2,&local_8,&local_10,param_3[4],param_3[5],
///   param_3[6],param_4,param_5,param_6);`.
///
/// # Arguments
/// - `p1`, `p2`: forwarded unchanged.
/// - `record`: the seven-word record.
/// - `p4`, `p5`, `p6`: forwarded as the last three words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_8007fad0`].
///
/// # Safety
/// `record` must be readable for 0x1C bytes.
///
/// # Confidence
/// high - the copy order and the call are literal; the two stack points are
/// just the record's two `f32` pairs.
pub unsafe fn fn_8007fb10(p1: u32, p2: u32, record: usize, p4: u32, p5: u32, p6: u32) {
    let first = crate::platform::GuestLocal::new( [read_f32(record), read_f32(record + 4)]);
    let second = crate::platform::GuestLocal::new( [read_f32(record + 8), read_f32(record + 12)]);
    fn_8007fad0(
        p1,
        p2,
        first.as_ptr() as usize,
        second.as_ptr() as usize,
        read_u32(record + 0x10),
        read_u32(record + 0x14),
        read_u32(record + 0x18),
        p4,
        p5 as u8,
        p6,
    );
}

// ---------------------------------------------------------------------------
// 0x8007FBF0
// ---------------------------------------------------------------------------

/// Hands one scaled four-vector rectangle to the four `0x8007FCE0`/`0x8007FD10`
/// writers.
///
/// The default scale pair is `r2-0x71F4`; a non-null `scale` overrides both
/// words. The four components are multiplied pairwise (`x0*sx`, `y0*sy`,
/// `x1*sx`, `y1*sy`) and forwarded to the same layer writer.
///
/// # Original
/// - Ghidra: `FUN_8007fbf0` at `0x8007FBF0` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fbf0_FUN_8007fbf0.c`
/// - observed: the `r2-0x71F4` default, the two `param_6` loads, the four
///   multiplications and the `FUN_8007fce0`/`fd10`/`fd40`/`fd60` calls.
/// - observed: the `GQR0`/`ldexpf` guards are load-format artefacts.
///
/// # Arguments
/// - `x0`, `y0`, `x1`, `y1`: rectangle components (floats in `f1`-`f4`).
/// - `layer`: writer object passed as `param_5`.
/// - `scale`: optional two-float scale pair.
///
/// # Side effects
/// Four calls on the layer writer.
///
/// # Safety
/// The four callees must accept `(f64, usize)` and `scale` must be readable
/// when non-null.
///
/// # Confidence
/// high - every load, multiply and call is literal.
pub unsafe fn fn_8007fbf0(x0: f32, y0: f32, x1: f32, y1: f32, layer: usize, scale: usize) {
    let mut scale_x = read_f32(W96_F_BLIT_SCALE);
    let mut scale_y = scale_x;
    if scale != 0 {
        scale_x = read_f32(scale);
        scale_y = read_f32(scale + 4);
    }
    fn_8007fce0((x0 * scale_x) as f64, layer);
    fn_8007fd10((y0 * scale_y) as f64, layer);
    fn_8007fd40((x1 * scale_x) as f64, layer);
    fn_8007fd60((y1 * scale_y) as f64, layer);
}

// ---------------------------------------------------------------------------
// 0x8007FA40
// ---------------------------------------------------------------------------

/// Creates one actor scroll layer from four coordinates and a callback set.
///
/// The four doubles are the layer rectangle; the eight words are the owner, the
/// three callbacks, the mask/group bytes and the optional scale pair. The body
/// initialises the layer record with [`fn_8007f9b0`], hands the rectangle to
/// [`fn_8007fbf0`], clears the layer's `+0xC8` timer and rebuilds its masks with
/// [`fn_8007fda0`].
///
/// # Original
/// - Ghidra: `FUN_8007fa40` at `0x8007FA40` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007fa40_FUN_8007fa40.c`
/// - observed: `iVar1 = FUN_802dcce0();`, `FUN_8007f9b0();`,
///   `FUN_8007fbf0(uVar2,param_2,param_3,param_4,iVar1,in_r10);`,
///   `*(undefined4 *)(iVar1 + 200) = 0;`, `FUN_8007fda0(iVar1);` and
///   `FUN_802dcd2c();`.
/// - observed: the call sites at `0x80045A10` and `0x8011C310` pass four
///   doubles followed by `(layer, owner, callback0, callback1, callback2,
///   mask, group, scale)`.
///
/// # Arguments
/// - `x0`..`y1`: the four rectangle components.
/// - `layer`: the scroll-layer record (`r3`), also the `+0xC8` owner.
/// - `owner`: object whose `+0x104` word is the layer's tile id.
/// - `callback0`..`callback2`: stored at layer `+0x40`/`+0x44`/`+0x48`.
/// - `mask`, `group`: stored at layer `+0xDD`/`+0xDE`.
/// - `scale`: optional two-float scale pair, `0` for the default.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the layer record and its four corner fields; calls three callees.
///
/// # Safety
/// `layer` must be writable through `+0xDE`, `owner+0x104` readable, and
/// `scale` either `0` or two readable floats.
///
/// # Confidence
/// medium - the call order, the `+0xC8` store and the argument split are literal
/// in the two call sites; the callee identities are inferred from their
/// addresses, and `FUN_802DCCE0` is a save helper whose `r3` shadow is the
/// layer record.
pub unsafe fn fn_8007fa40(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    layer: u32,
    owner: u32,
    callback0: u32,
    callback1: u32,
    callback2: u32,
    mask: u32,
    group: u32,
    scale: u32,) {
    fn_8007f9b0(
        layer as usize,
        owner as usize,
        callback0,
        callback1,
        callback2,
        mask as u8,
        group as u8,
    );
    crate::platform::in_frame(0x8007_FBF0, || fn_8007fbf0(
        x0 as f32,
        y0 as f32,
        x1 as f32,
        y1 as f32,
        layer as usize,
        scale as usize,
    ));
    write_u32(layer as usize + 200, 0);
    crate::platform::in_frame(0x8007_FDA0, || fn_8007fda0(layer as usize));
}
