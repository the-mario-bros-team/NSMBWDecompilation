//! `dDarkSettingMask_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DDarkSettingMask};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CC250
// ---------------------------------------------------------------------------

/// Constructs the second auxiliary mask object.
///
/// # Original
/// - Ghidra: `FUN_800cc250` at `0x800CC250` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cc250_FUN_800cc250.c`
/// - observed: `FUN_8016a010();`, `*param_1 = &DAT_80317728;` and
///   `*(undefined1 *)(param_1 + 5) = 0;` (`param_1 + 5` is byte `+0x14`).
///
/// # Arguments
/// - `this`: object to build.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor, installs the vtable and clears `+0x14`.
///
/// # Safety
/// `this` must be writable through `+0x14`.
///
/// # Confidence
/// high - the base call, the vtable and the byte store are literal.
pub unsafe fn d_dark_setting_mask_construct(this: usize) -> usize {
    platform::call1(W85_BASE_CTOR, this as u32);
    DDarkSettingMask::at(this).set_unk_0(W85_VT_80317728 as u32);
    DDarkSettingMask::at(this).set_unk_14(0);
    this
}

// ---------------------------------------------------------------------------
// 0x800CC2A0
// ---------------------------------------------------------------------------

/// Binds the second auxiliary mask object to its render target.
///
/// Byte-for-byte the same body as [`d_dark_mask_create`], using the second object's
/// limit/size helpers.
///
/// # Original
/// - Ghidra: `FUN_800cc2a0` at `0x800CC2A0` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cc2a0_FUN_800cc2a0.c`
/// - observed: `iVar1 = thunk_FUN_80164fd0(param_1,param_2,0);`, the two
///   negative-size arms and `FUN_8016a2a0(param_1,param_3,param_4);`.
///
/// # Arguments
/// - `object`: render object returned by `0x80164FD0`.
/// - `heap`: second creation argument.
/// - `width`: requested width; a negative value is replaced by `0`.
/// - `height`: requested height; a negative value is replaced by `0`.
///
/// # Returns
/// `1` when the object exists, `0` when creation failed.
///
/// # Side effects
/// Creates one render object and applies its size.
///
/// # Safety
/// `object` must be a live render object when creation succeeds.
///
/// # Confidence
/// high - the export is identical to `0x800CBFA0`.
pub unsafe fn d_dark_setting_mask_create(object: u32, heap: u32, width: i32, height: i32) -> u32 {
    let created = platform::call3(W85_RENDER_CREATE, object, heap, 0);
    if created == 0 {
        return 0;
    }
    let mut width = width;
    let mut height = height;
    if width < 0 {
        platform::call3(W85_RENDER_LIMIT, object, 6, 1);
        width = 0;
    }
    if height < 0 {
        platform::call3(W85_RENDER_LIMIT, object, 7, 1);
        height = 0;
    }
    platform::call3(W85_RENDER_SIZE, object, width as u32, height as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x800CC390
// ---------------------------------------------------------------------------

/// Programs the cave-overlay GX state block.
///
/// Like [`d_dark_mask_load_material`] but the alpha selector comes from `this+0x14`, the
/// `0x801C8330` last word is `1`, the two `0x802D2Fxx` selectors are swapped
/// and `0x801C8E70` takes `(0,3,0)`.
///
/// # Original
/// - Ghidra: `FUN_800cc390` at `0x800CC390` (468 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cc390_FUN_800cc390.c`
/// - observed: `local_14 = (uint)*(byte *)(param_1 + 0x14);`,
///   `FUN_801c8330(0,7,7,7,1);`, `FUN_802d2f80(1); FUN_802d2f20(0);` and
///   `FUN_801c8e70(0,3,0);`.
///
/// # Arguments
/// - `this`: cave overlay object; `+0x14` is the alpha byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Programs GX render state.
///
/// # Safety
/// `this + 0x14` must be readable.
///
/// # Confidence
/// high - the differential literals and the byte load are visible.
pub unsafe fn d_dark_setting_mask_load_material(this: usize) {
    platform::call1(0x801C_6AC0, 1);
    platform::call7(0x801C_6AF0, 4, 0, 0, 0, 0, 2, 2);
    platform::call1(0x801C_4A20, 0);
    platform::call1(0x801C_8110, 0);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8130, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0xff, 0xff, 4);
    platform::call5(0x801C_82F0, 0, 0x0f, 0x0f, 0x0f, 0x0f);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 7, 7, 1);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call4(0x801C_8DC0, 1, 1, 0, 0);
    let mut alpha = crate::platform::GuestLocal::new( DDarkSettingMask::at(this).unk_14() as u32);
    platform::call2(0x801C_8430, 1, (alpha.as_mut_ptr() as *mut u32) as u32);
    platform::call1(0x801C_8EB0, 0);
    platform::call3(0x801C_8E70, 0, 3, 0);
    platform::call5(0x801C_86C0, 7, 0, 0, 7, 0);
    platform::call1(0x802D_2F80, 1);
    platform::call1(0x802D_2F20, 0);
    let grey = read_f32(W85_F_6738);
    let mut colour = crate::platform::GuestLocal::new( [0u32; 1]);
    call4_f32_2(
        0x801C_8920,
        grey,
        grey,
        grey,
        grey,
        0,
        colour.as_mut_ptr() as u32,
    );
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::call1(0x801C_9D60, 0);
    platform::call1(0x801C_9A60, 0);
}
