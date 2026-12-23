//! `m2d`: 5 functions.
//!
//! Moved from `src/game/stage.rs`, `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::layouts::M2dAnmResV2;
    use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800C9060
// ---------------------------------------------------------------------------

/// Constructs one `0x1C`-stride channel object.
///
/// Installs the `0x80317450` vtable, zeroes the four words at `+0x04` through
/// `+0x10`, then clears `+0x14` and `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_800c9060` at `0x800C9060` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9060_FUN_800c9060.c`
/// - observed: `*param_1 = &DAT_80317450; FUN_802b5af0(param_1 + 1);`
///   `param_1[5] = 0; param_1[6] = 0; return param_1;`
///
/// # Arguments
/// - `this`: channel storage.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable and clears `+0x04..+0x18`.
///
/// # Safety
/// `this..this+0x1C` must be writable.
///
/// # Confidence
/// high - every store and the four-word clear are literal.
pub unsafe fn m2d_anm_res_v2_construct(this: usize) -> usize {
    let anm = M2dAnmResV2::at(this);
    write_u32(this, W59_CHANNEL_VTABLE as u32);
    platform::call1(W59_ZERO_BLOCK, anm.res_block_addr());
    anm.set_unk_14(0);
    anm.set_unk_18(0);
    this
}

// ---------------------------------------------------------------------------
// 0x800C90B0
// ---------------------------------------------------------------------------

/// Destroys one `0x1C` channel and frees it when asked to.
///
/// # Original
/// - Ghidra: `FUN_800c90b0` at `0x800C90B0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c90b0_FUN_800c90b0.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) FUN_802b9280();`
///   `return param_1;` (Ghidra loses the free argument; it is the incoming
///   `r3`, as in the sibling `0x800C8860`).
///
/// # Arguments
/// - `this`: channel object, may be zero.
/// - `free_count`: positive to free it.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May free `this`. This is also the destructor slot handed to
/// `0x802DC7E0`/`0x802DCB10`, whose second argument is `0xFFFFFFFF`.
///
/// # Safety
/// `this` must be null or a channel; not used again after a positive count.
///
/// # Confidence
/// high - the guard and the free are literal.
pub unsafe fn m2d_anm_res_v2_destroy(this: usize, free_count: i32) -> usize {
    if this != 0 && free_count > 0 {
        platform::call1(W59_FREE, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800C91F0
// ---------------------------------------------------------------------------

/// Same destroy-and-maybe-free body as [`m2d_anm_res_v2_destroy`].
///
/// # Original
/// - Ghidra: `FUN_800c91f0` at `0x800C91F0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c91f0_FUN_800c91f0.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) FUN_802b9280();`
///   `return param_1;`
///
/// # Arguments
/// - `this`: object, may be zero.
/// - `free_count`: positive to free it.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May free `this`.
///
/// # Safety
/// `this` must be null or a live object; not used again after a positive
/// count.
///
/// # Confidence
/// high - the guard and the free are literal.
pub unsafe fn m2d_frame_ctrl_destroy(this: usize, free_count: i32) -> usize {
    if this != 0 && free_count > 0 {
        platform::call1(W59_FREE, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800C9230
// ---------------------------------------------------------------------------

/// Destructor slot of one `0x28` descriptor; identical to [`m2d_frame_ctrl_destroy`].
///
/// # Original
/// - Ghidra: `FUN_800c9230` at `0x800C9230` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9230_FUN_800c9230.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) FUN_802b9280();`
///   `return param_1;`
///
/// # Arguments
/// - `this`: descriptor, may be zero.
/// - `free_count`: positive to free it.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May free `this`. Passed to `0x802DC7E0`/`0x802DCB10` by [`lyt_base_group_register`]
/// and [`lyt_base_do_delete`].
///
/// # Safety
/// `this` must be null or a live descriptor; not used again after a positive
/// count.
///
/// # Confidence
/// high - the guard and the free are literal.
pub unsafe fn m2d_anm_group_destroy(this: usize, free_count: i32) -> usize {
    if this != 0 && free_count > 0 {
        platform::call1(W59_FREE, this as u32);
    }
    this
}
}

pub use from_worldmap::*;

/// The functions that came from `src/game/worldmap.rs`.
mod from_worldmap {
    use crate::game::worldmap::*;


/// Releases the child list and two sub-resources, then optionally frees the
/// object.
///
/// # Original
/// - Ghidra: `FUN_8010F470` at `0x8010F470` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010f470_FUN_8010f470.c`
///
/// # Arguments
/// * `object` - record to release; may be null.
/// * `free` - when positive, `0x802B9280(object)` frees the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B4DB0(object + 0x30, -1)`, `0x802ACB80(object + 0x10, 0)` and
/// optionally `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live record with the `+0x10`/`+0x30`
/// sub-objects.
///
/// # Confidence
/// high - the null guards, the two sub-object calls and the free are literal.
pub unsafe fn m2d_simple_destroy(object: usize, free: i32) -> usize {
    if object != 0 {
        platform::call2(W103_FUN_802B4DB0, (object + 0x30) as u32, 0xFFFF_FFFF);
        if object + 0x10 != 0 {
            platform::call2(W103_FUN_802ACB80, (object + 0x10) as u32, 0);
        }
        if free > 0 {
            platform::call1(W103_FUN_802B9280, object as u32);
        }
    }
    object
}
}

