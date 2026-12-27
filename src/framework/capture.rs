//! `dCapture_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatW31GridRounding};
use crate::game::layouts::{DCapture, GXRenderModeObj, M3dCaptureTarget};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8008A2E0 .. 0x8008B030: stage-block construction and GX state
// ---------------------------------------------------------------------------

/// Creates a stage-block render buffer and binds the two optional slots.
///
/// # Original
/// - Ghidra: `FUN_8008a2e0` at `0x8008A2E0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008a2e0_FUN_8008a2e0.c`
/// - observed: `iVar1 = thunk_FUN_80164fd0(param_1,param_2,0);` on success
///   writes `+8 = param_4`, `+0x10 = param_5`, calls
///   `FUN_8016a2a0(param_1,param_3,0xFFFFFFFF)` and
///   `FUN_8016a0f0(param_1,7,1)`.
///
/// # Arguments
/// - `this`: block object.
/// - `resource`: buffer/resource handle.
/// - `a3`: selector forwarded to `0x8016A2A0`.
/// - `a4`, `a5`: words stored at `+8` and `+0x10`.
///
/// # Returns
/// `1` when the buffer was created, `0` otherwise.
///
/// # Safety
/// `this..this+0x14` must be writable and the buffer owner live.
///
/// # Confidence
/// high - one predicate and four calls with literal offsets.
pub unsafe fn stage_block_bind_resource(
    this: usize,
    resource: u32,
    a3: u32,
    a4: u32,
    a5: u32,) -> u32 {
    let created = platform::call3(TILEMAP_CREATE_BUFFER, this as u32, resource, 0);
    if created != 0 {
        let capture = DCapture::at(this);
        capture.set_format(a4);
        capture.set_mode(a5);
        platform::call3(0x8016_A2A0, this as u32, a3, 0xffff_ffff);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    (created != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x8008A380
// ---------------------------------------------------------------------------

/// Copies the drawn picture into the capture object's texture
/// (`dCapture_c::capture`).
///
/// The source rectangle comes from the screen size at `r13-0x5200`. When
/// `0x800B54B0` returns zero, the height is instead `width / 832.0f` times the
/// `u16` at `0x803504EE`, centred vertically. Mode `1` halves the source and
/// the texture; mode `2` keeps the source and halves the texture with the
/// copy's half-size filter. A non-zero third argument first creates a new
/// texture through `0x802D3700`. The copy calls are `GXSetTexCopySrc`,
/// `GXSetTexCopyDst`, the copy filter and clear colour, and `GXCopyTex`, which
/// always clears the source.
///
/// # Original
/// - Ghidra: `FUN_8008a380` at `0x8008A380` (604 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008a380_FUN_8008a380.c`
/// - observed: `0x801C8E70(1,7,1)`, `0x801C5B00(3)`, `0x801C5960`,
///   `0x801C59D0`, `0x801C5F40`, `0x800E48A0`/`0x801C5EC0`,
///   `0x801C6290` and the `0x802D2F80` enable/disable pair.
///
/// # Arguments
/// - `this`: capture object; `+8` is its texture format and `+0xC` the
///   texture.
/// - `split`: `0`, `1` or `2`.
/// - `create_target`: non-zero creates a new render target through
///   `0x802D3700`.
///
/// # Side effects
/// Copies and clears the source rectangle and may allocate a texture.
///
/// # Safety
/// The screen-info pointer and the capture object must be live.
///
/// # Confidence
/// medium - every call and comparison is literal; the `0x802D3700` target
/// dimensions are inferred from the surrounding viewport values.
pub unsafe fn stage_capture_render(this: usize, split: i32, create_target: i32) {
    let capture = DCapture::at(this);
    platform::call1(0x802D_2F80, 1);
    platform::call3(0x801C_8E70, 1, 7, 1);
    let screen = read_u32(read_u32(W31_G_SCREEN_INFO) as usize) as usize;
    let width = GXRenderModeObj::at(screen).fb_width() as u32;
    let height = GXRenderModeObj::at(screen).efb_height() as u32;
    // observed: `uVar11` always starts from the raw width; `uVar10` starts
    // from the height in 16:9 mode and from the scaled width otherwise.
    let mut y_limit = height;
    let mut rect_y = 0u32;
    let mut mode_flag = 0u32;
    if call0_ret(0x800B_54B0) as u8 == 0 {
        let scale = (width as f32) / read_f32(W31_F_SCREEN_832);
        let base = read_u16(W31_SCREEN_HEIGHT_4EE) as u32;
        y_limit = (scale * base as f32) as u32;
        rect_y = (read_f32(W31_F_HALF) * ((height as f32) - scale * base as f32)) as i32 as u32;
    }
    let mut left = width.wrapping_add(
        DatW31GridRounding::at(W31_GRID_ROUNDING).unk_0_by_4((width & 3) as usize) & 0xFFFF,
    );
    let mut right = y_limit.wrapping_add(
        DatW31GridRounding::at(W31_GRID_ROUNDING).unk_0_by_4((y_limit & 3) as usize) & 0xFFFF,
    );
    let mut tex_w = right;
    let mut tex_h = left;
    if split == 2 {
        mode_flag = 1;
        tex_w = (right >> 1) & 0x7FFF;
        tex_h = (left >> 1) & 0x7FFF;
    } else if split == 1 {
        left = (left >> 1) & 0x7FFF;
        right = (right >> 1) & 0x7FFF;
        tex_w = right;
        tex_h = left;
    }
    if create_target != 0 {
        let target = platform::call3(
            0x802D_3700,
            tex_h & 0xFFFF,
            tex_w & 0xFFFF,
            capture.format(),
        );
        capture.set_target(target);
    }
    platform::call1(0x801C_5B00, 3);
    platform::call4(
        0x801C_5960,
        0,
        (rect_y.wrapping_add(rect_y & 1)) & 0xFFFF,
        left & 0xFFFF,
        right & 0xFFFF,
    );
    platform::call4(
        0x801C_59D0,
        tex_h & 0xFFFF,
        tex_w & 0xFFFF,
        capture.format(),
        mode_flag,
    );
    platform::call4(0x801C_5F40, 0, 0, 0, 0);
    let source = crate::platform::GuestLocal::at_frame_unwritten(8, 0u32);
    platform::call1(0x800E_48A0, source.as_mut_ptr() as u32);
    let colour = crate::platform::GuestLocal::at_frame(0xc, *source);
    platform::call2(0x801C_5EC0, colour.as_ptr() as u32, 0x00FF_FFFF);
    platform::call2(
        0x801C_6290,
        M3dCaptureTarget::at(capture.target() as usize).image(),
        1,
    );
    platform::call0(0x801C_4F70);
    platform::call0(0x801C_76C0);
    platform::call1(0x802D_2F80, 0);
}
