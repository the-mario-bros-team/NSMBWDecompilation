//! `dDarkMask_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DDarkMask};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CBF60
// ---------------------------------------------------------------------------

/// Constructs the first auxiliary mask object.
///
/// # Original
/// - Ghidra: `FUN_800cbf60` at `0x800CBF60` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cbf60_FUN_800cbf60.c`
/// - observed: `FUN_8016a010();` then `*param_1 = &DAT_80317748;` and
///   `return param_1;`.
///
/// # Arguments
/// - `this`: object to build.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor and installs the vtable.
///
/// # Safety
/// `this` must be writable for at least one word.
///
/// # Confidence
/// high - the base call, the vtable and the return are literal.
pub unsafe fn d_dark_mask_construct(this: usize) -> usize {
    platform::call1(W85_BASE_CTOR, this as u32);
    DDarkMask::at(this).set_unk_0(W85_VT_80317748 as u32);
    this
}

// ---------------------------------------------------------------------------
// 0x800CBFA0
// ---------------------------------------------------------------------------

/// Binds the first auxiliary mask object to its render target.
///
/// The render object is created from the caller's two keys; negative limits are
/// forced to `1` through `0x8016A0F0` before the size is applied. A null
/// creation result yields `0`.
///
/// # Original
/// - Ghidra: `FUN_800cbfa0` at `0x800CBFA0` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cbfa0_FUN_800cbfa0.c`
/// - observed: `iVar1 = thunk_FUN_80164fd0(param_1,param_2,0);`, the two
///   `param_N < 0` arms calling `FUN_8016a0f0(param_1,6,1)`/`(...,7,1)` and
///   `FUN_8016a2a0(param_1,param_3,param_4);`.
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
/// high - every branch, constant and call is literal; the `6`/`7` limit indices
/// are the only unnamed values.
pub unsafe fn d_dark_mask_create(object: u32, heap: u32, width: i32, height: i32) -> u32 {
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
// 0x800CC090
// ---------------------------------------------------------------------------

/// Programs the background-copy GX state block.
///
/// A no-argument variant of the same sequence: the two `0x802D2Fxx` copy
/// selectors are enabled, the viewport colour is black and the projection
/// block is not rebuilt.
///
/// # Original
/// - Ghidra: `FUN_800cc090` at `0x800CC090` (440 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cc090_FUN_800cc090.c`
/// - observed: `FUN_802d2f80(0); FUN_802d2f20(1);`,
///   `FUN_801c8e70(1,3,0);`, `FUN_801c8330(0,7,7,7,7);` and
///   `FUN_801c8e70` before the final grey colour call.
///
/// # Arguments
/// None; the original body never reads a parameter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Programs GX render state.
///
/// # Safety
/// The GX pipeline must be initialised.
///
/// # Confidence
/// high - all calls and literals are printed; only the state names are unknown.
pub unsafe fn d_dark_mask_load_material() {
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
    platform::call5(0x801C_8330, 0, 7, 7, 7, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call4(0x801C_8DC0, 1, 6, 6, 0x0f);
    let mut viewport = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::call2(0x801C_8430, 1, (viewport.as_mut_ptr() as *mut u32) as u32);
    platform::call1(0x801C_8EB0, 0);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call5(0x801C_86C0, 7, 0, 0, 7, 0);
    platform::call1(0x802D_2F80, 0);
    platform::call1(0x802D_2F20, 1);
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
