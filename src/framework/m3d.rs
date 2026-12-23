//! `m3d`: 6 functions.
//!
//! Moved from `src/game/stage.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::layouts::{M3dAnmMatClr, M3dBanm};
    use crate::game::stage::*;


/// Destroys an object of the `0x80310A78` class.
///
/// Installs the vtable, runs the base destructor, and frees the storage when
/// `size > 0`. Returns the object address, as the Metrowerks deleting-destructor
/// ABI requires.
///
/// # Original
/// - Ghidra: `FUN_80088fd0` at `0x80088FD0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80088fd0_FUN_80088fd0.c`
/// - observed: `if (this != 0) { *this = &DAT_80310a78; FUN_801693a0();
///   if (0 < size) FUN_802b9280(this); } return this;`
///
/// # Arguments
/// - `this`: object address, or 0.
/// - `size`: when positive, the object is released through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// May free the object.
///
/// # Safety
/// A non-null `this` must be a live object of the `0x80310A78` class.
///
/// # Confidence
/// medium - Ghidra prints the delete call with one argument; the listing shows
/// `r4` is overwritten with the vtable and then clobbered by `0x801693A0`, so
/// only `this` is passed.
pub unsafe fn stage_aux_object_destroy(this: usize, size: i32) -> usize {
    if this != 0 {
        write_u32(this, AUX_OBJECT_VTABLE as u32);
        platform::call1(AUX_BASE_DESTROY, this as u32);
        if size > 0 {
            platform::call1(DELETE_ONE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80092970
// ---------------------------------------------------------------------------

/// Constructs one array element of the long block variant.
///
/// # Original
/// - Ghidra: `FUN_80092970` at `0x80092970` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092970_FUN_80092970.c`
/// - observed: installs `&DAT_803295D8`, clears `+4/+8`, constructs the
///   `+0x0C` buffer owner, clears `+0x28` and installs `&DAT_80329518`.
///
/// # Arguments
/// - `this`: element storage.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must have room through `+0x28`.
///
/// # Confidence
/// high - the two vtables and four field writes are literal.
pub unsafe fn stage_block_element_construct(this: usize) -> usize {
    let anm = M3dAnmMatClr::at(this);
    let banm = M3dBanm::at(this);
    write_u32(this, W29_VTABLE_ELEMENT_A as u32);
    banm.set_anm_obj(0);
    banm.set_heap_buffer(0);
    platform::call1(BUFFER_OWNER_CTOR, banm.allocator_addr());
    anm.set_children(0);
    write_u32(this, W29_VTABLE_ELEMENT_B as u32);
    this
}

// ---------------------------------------------------------------------------
// 0x800A2EA0
// ---------------------------------------------------------------------------

/// Scalar deleting destructor: detaches the sub-object and frees it.
///
/// The proxy destructor `0x80168D80` (the same shape as this body, one level
/// down) is called with `0` as its delete flag, and the storage is only handed
/// to `0x802B9280` when `size` is positive. The object address is returned in
/// `r3`, as for every scalar deleting destructor of this compiler.
///
/// # Original
/// - Ghidra: `FUN_800a2ea0` at `0x800A2EA0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a2ea0_FUN_800a2ea0.c`
/// - observed: `(param_1 != 0) && (FUN_80168d80(param_1,0), 0 < param_2)` then
///   `FUN_802b9280(param_1);` and `return param_1;`.
/// - extent: the `blr` sits at `0x800A2EF4` (84 bytes) with four bytes of
///   padding before `0x800A2F00`.
///
/// # Arguments
/// - `this`: object to destroy; must already be a sub-object pointer.
/// - `size`: delete flag; the store is freed only when it is greater than `0`.
///
/// # Returns
/// `this`, including the `0` case the export also returns.
///
/// # Side effects
/// Runs the `0x80168D80` destructor and, for `size > 0`, `0x802B9280`.
///
/// # Safety
/// `this` must be a live sub-object or `0`; `0x80168D80` requires the
/// interface chain it detaches to be readable.
///
/// # Confidence
/// high - the guard, the call order and the `0 < size` compare are literal;
/// `0x80168D80` is the already named [`W88_INTERFACE_DETACH`].
pub unsafe fn m3d_anm_vis_destroy(this: u32, size: i32) -> u32 {
    if this != 0 {
        platform::call2(W88_INTERFACE_DETACH, this, 0);
        if size > 0 {
            platform::call1(DELETE_ONE, this);
        }
    }
    this
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;


/// Release wrapper that only frees a positive `mode`.
///
/// No embedded destructor runs here: the body is exactly the guarded
/// `0x802B9280(this)` of the deleting-destructor tail.
///
/// # Original
/// - Ghidra: `FUN_80026080` at `0x80026080` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026080_FUN_80026080.c`
/// - Twin: `0x80024C20` (lane A of this wave).
///
/// # Arguments
/// - `this`: object to free; may be null.
/// - `mode`: `> 0` frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// At most one `0x802B9280` call.
///
/// # Safety
/// A non-null `this` must be a heap block owned by `0x802B8F70`.
///
/// # Confidence
/// high - two compares and one call, all literal.
pub unsafe fn m3d_mdl_callback_destroy(this: usize, mode: i32) -> usize {
    if this != 0 && mode > 0 {
        platform::call1(FN_802B9280, p32(this));
    }
    this
}

/// Release wrapper for the `+0x544` player.
///
/// Runs `0x80168D80(this, 0)` - the same release [`m_ef_level_effect_destroy`] performs on
/// its `+0x544` member - and then frees a positive `mode`.
///
/// # Original
/// - Ghidra: `FUN_800260c0` at `0x800260C0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800260c0_FUN_800260c0.c`
/// - Twin: `0x800A2EA0` by the same `0x80168D80` call shape, not translated
///   yet.
///
/// # Arguments
/// - `this`: object holding the `+0x544` player; may be null.
/// - `mode`: `> 0` frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One release and, for a positive `mode`, one free.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x80168D80`.
///
/// # Confidence
/// high - the release call, the free guard and the return are literal.
pub unsafe fn m3d_anm_chr_destroy(this: usize, mode: i32) -> usize {
    if this != 0 {
        platform::call2(FN_80168D80, p32(this), 0);
        if mode > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Deleting destructor of the member at `+0x718`.
///
/// `0x80167EC0(this, 0)` destroys the holder; a positive delete flag then
/// releases the storage. This is vtable slot `+0x08` of `0x803033F0`.
///
/// # Original
/// - Ghidra: `FUN_80028370` at `0x80028370` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80028370_FUN_80028370.c`
///
/// # Arguments
/// - `this`: the member sub-object (may be null).
/// - `flag`: delete flag.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// One `0x80167EC0` teardown and, on a positive flag, one `0x802B9280`
/// release.
///
/// # Safety
/// `this` must be null or a live holder built by `0x8016A5E0`.
///
/// # Confidence
/// high - the guard, the two calls and the order are literal.
pub unsafe fn m3d_anm_chr_blend_destroy(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_80167EC0, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}
}

