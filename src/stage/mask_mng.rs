//! `dMaskMng`, `dMaskMng_c`: 17 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::DBg;
use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DCamera, DMaskMng, SMaskMngObjS, SStageInfoS, SStageObjectS};
use crate::game::stage::*;


/// Returns camera global `0x80317894` as a float.
///
/// # Original
/// - Ghidra: `FUN_800cd230` at `0x800CD230` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd230_FUN_800cd230.c`
/// - observed: `return (double)DAT_80317894;`
///
/// # Returns
/// The f32 stored at `0x80317894`.
///
/// # Safety
/// `0x80317894` must be a readable f32.
///
/// # Confidence
/// high - one load, no branches.
pub unsafe fn camera_global_f32() -> f32 {
    read_f32(0x8031_7894)
}

/// Returns camera global byte `0x803178B0`.
///
/// # Original
/// - Ghidra: `FUN_800cd240` at `0x800CD240` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd240_FUN_800cd240.c`
/// - observed: `return DAT_803178b0;`
///
/// # Returns
/// The byte at `0x803178B0`.
///
/// # Safety
/// `0x803178B0` must be readable.
///
/// # Confidence
/// high - one byte load.
pub unsafe fn camera_mode_flag() -> u8 {
    read_u8(CAMERA_FLAG_B0)
}

/// Is the current zone dark (darkness number at `+0x20` of the mask manager in
/// `0x20..=0x30`)?
///
/// # Original
/// - Ghidra: `FUN_800cd250` at `0x800CD250` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd250_FUN_800cd250.c`
/// - observed: `owner = *(r13-0x56E0)`; null returns 0; a non-zero
///   `FUN_800cd240()` returns 0; then `0x20..=0x30` (exclusive 0x30) returns 1.
///
/// # Returns
/// `1` for modes `0x20..=0x2F` and `0x30`, `0` otherwise.
///
/// # Safety
/// A non-null `*(r13-0x56E0)` must point to a readable camera object.
///
/// # Confidence
/// high - both guards and the two range tests are explicit; the mode meaning is
/// inferred.
pub unsafe fn camera_mode_is_mid() -> u32 {
    let owner = read_u32(G_CAMERA_MANAGER) as usize;
    if owner == 0 {
        return 0;
    }
    if camera_mode_flag() != 0 {
        return 0;
    }
    let mode = DCamera::at(owner as usize).mode();
    if mode > 0x1f && mode < 0x30 {
        return 1;
    }
    if mode == 0x30 {
        return 1;
    }
    0
}

/// Is the current zone a dim cave (darkness number at `+0x20` of the mask manager
/// in `0x10..=0x1F`, or `0x30`)?
///
/// # Original
/// - Ghidra: `FUN_800cd2c0` at `0x800CD2C0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd2c0_FUN_800cd2c0.c`
/// - observed: same guards as `0x800CD250`, but the range is
///   `0x10..=0x1F` plus the shared `0x30` case.
///
/// # Returns
/// `1` for modes `0x10..=0x1F` and `0x30`, `0` otherwise.
///
/// # Safety
/// A non-null `*(r13-0x56E0)` must point to a readable camera object.
///
/// # Confidence
/// high - both guards and the two range tests are explicit.
pub unsafe fn camera_mode_is_low() -> u32 {
    let owner = read_u32(G_CAMERA_MANAGER) as usize;
    if owner == 0 {
        return 0;
    }
    if camera_mode_flag() != 0 {
        return 0;
    }
    let mode = DCamera::at(owner as usize).mode();
    if mode > 0x0f && mode < 0x20 {
        return 1;
    }
    if mode == 0x30 {
        return 1;
    }
    0
}

/// Copies camera word `0x803178B4` into the caller's word.
///
/// # Original
/// - Ghidra: `FUN_800cd330` at `0x800CD330` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd330_FUN_800cd330.c`
/// - observed: `*param_1 = DAT_803178b4;`
///
/// # Arguments
/// - `out`: destination word.
///
/// # Safety
/// `out` must be writable.
///
/// # Confidence
/// high - one load and one store.
pub unsafe fn camera_value_store(out: usize) {
    write_u32(out, read_u32(CAMERA_WORD_B4));
}

/// Returns camera byte `0x803178B2`.
///
/// # Original
/// - Ghidra: `FUN_800cd350` at `0x800CD350` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd350_FUN_800cd350.c`
/// - observed: `return DAT_803178b2;`
///
/// # Returns
/// The byte at `0x803178B2`.
///
/// # Safety
/// `0x803178B2` must be readable.
///
/// # Confidence
/// high - one byte load.
pub unsafe fn camera_byte_b2() -> u8 {
    read_u8(CAMERA_BYTE_B2)
}

/// Size of a player's circle of light in a dark zone, first value (`0x803178B8`,
/// used while walking).
///
/// # Original
/// - Ghidra: `FUN_800cd360` at `0x800CD360` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd360_FUN_800cd360.c`
/// - observed: `return (double)DAT_803178b8;`
///
/// # Returns
/// The f32 at `0x803178B8`.
///
/// # Safety
/// `0x803178B8` must be readable.
///
/// # Confidence
/// high - one load.
pub unsafe fn camera_f32_b8() -> f32 {
    read_f32(CAMERA_F32_B8)
}

/// Size of a player's circle of light in a dark zone, second value (`0x803178BC`,
/// used while running).
///
/// # Original
/// - Ghidra: `FUN_800cd370` at `0x800CD370` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd370_FUN_800cd370.c`
/// - observed: `return (double)DAT_803178bc;`
///
/// # Returns
/// The f32 at `0x803178BC`.
///
/// # Safety
/// `0x803178BC` must be readable.
///
/// # Confidence
/// high - one load.
pub unsafe fn camera_f32_bc() -> f32 {
    read_f32(CAMERA_F32_BC)
}

/// Returns camera word `0x803178C0`.
///
/// # Original
/// - Ghidra: `FUN_800cd380` at `0x800CD380` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd380_FUN_800cd380.c`
/// - observed: `return (int)DAT_803178c0;`
///
/// # Returns
/// The word at `0x803178C0`.
///
/// # Safety
/// `0x803178C0` must be readable.
///
/// # Confidence
/// high - one load.
pub unsafe fn camera_word_c0() -> u32 {
    // observed 0x800CD388: `lha r3,0x30(r3)`, a sign-extended halfword.
    read_u16(CAMERA_WORD_C0) as i16 as i32 as u32
}

/// Constructs the camera manager and installs it in `*(r13-0x56E0)`.
///
/// # Original
/// - Ghidra: `FUN_800cd390` at `0x800CD390` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd390_FUN_800cd390.c`
/// - observed: `*this = &DAT_803178e0; FUN_80069020(this+4);
///   *(r13-0x56E0) = this; return this;`
///
/// # Arguments
/// - `this`: camera manager address.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs the vtable and the global owner, and constructs the subobject.
///
/// # Safety
/// `this` must be a writable camera-manager block.
///
/// # Confidence
/// high - the vtable, the subobject constructor and the global store are
/// explicit.
pub unsafe fn camera_manager_construct(this: usize) -> usize {
    DMaskMng::at(this).set_unk_0(CAMERA_VTABLE as u32);
    platform::call1(CAMERA_BASE_CONSTRUCT, (this + DMaskMng::OFFSET_UNK_4) as u32);
    write_u32(G_CAMERA_MANAGER, this as u32);
    this
}

/// Destroys a camera manager and clears its global pointer.
///
/// # Original
/// - Ghidra: `FUN_800cd3e0` at `0x800CD3E0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd3e0_FUN_800cd3e0.c`
/// - observed: re-installs the vtable; when `this[6]` (`+0x18`) differs from
///   `FUN_8016a5d0()` it calls `FUN_8016a880(this+4)`; then clears
///   `*(r13-0x56E0)`, calls `FUN_80069060(this+4, -1)` and frees the block when
///   `size > 0`.
///
/// # Arguments
/// - `this`: camera manager, or 0.
/// - `size`: when positive, the block is released.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be a live camera manager; when `size > 0` it must be
/// the start of an allocation.
///
/// # Confidence
/// medium - the Ghidra delete call is printed without the size argument; the
/// size is forwarded because `r4` still holds it, as in
/// [`stage_object_delete`].
pub unsafe fn camera_manager_destroy(this: usize, size: i32) -> usize {
    if this != 0 {
        DMaskMng::at(this).set_unk_0(CAMERA_VTABLE as u32);
        let current = call0_ret(CAMERA_CURRENT_QUERY);
        if DMaskMng::at(this).unk_18() != current {
            platform::call1(CAMERA_CHILD_RELEASE, (this + DMaskMng::OFFSET_UNK_4) as u32);
        }
        write_u32(G_CAMERA_MANAGER, 0);
        platform::call2(CAMERA_BASE_DESTROY, (this + DMaskMng::OFFSET_UNK_4) as u32, 0xffff_ffff);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

/// Looks up the section-4B entry at the camera's left edge and stores its
/// `+0x11` byte in the caller object.
///
/// # Original
/// - Ghidra: `FUN_800cd470` at `0x800CD470` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd470_FUN_800cd470.c`
/// - observed: selects the stage object by `stage_info+0x120E`; reads
///   `camera_owner+0x8FE6C`, `FUN_800789a0(camera_owner)` and the z word at
///   `r2-0x66F0`; builds `{x, y, z}` on the stack; calls
///   `FUN_8008e770(stage, &point)` then `FUN_8008e620(stage, id)` and stores
///   the byte at `this+0x20`.
///
/// # Arguments
/// - `this`: object whose `+0x20` byte receives the section code.
///
/// # Side effects
/// Writes `this+0x20`.
///
/// # Safety
/// The stage-object table, stage info and camera owner must be populated.
///
/// # Confidence
/// medium - the point and both helper calls are observed; the Ghidra body
/// passes the camera owner to `0x800789A0` without printing it.
pub unsafe fn stage_point_section_code(this: usize) {
    let info = read_u32(G_STAGE_INFO) as usize;
    let mut stage = read_u32(G_STAGE_OBJECTS) as usize
        + SStageInfoS::at(info as usize).stage_index() as usize * 0x3b0;
    if SStageObjectS::at(stage as usize).valid() == 0 {
        stage = 0;
    }
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    let y = DBg::at(camera).area_top();
    let x = call1_f32(CAMERA_LEFT, camera as u32);
    let z = read_f32(STAGE_POINT_Z);
    let mut point = crate::platform::GuestLocal::new( [x, y, z]);
    let id = crate::resource::course::section4b_entry_at_point(
        stage,
        point.as_mut_ptr() as usize,
    );
    // observed 0x800CD4EC: `rlwinm r4,r0,0,24,31` masks the section id to 8 bits.
    let code = section4b_byte_11(stage, (id as u32) & 0xFF);
    DMaskMng::at(this).set_unk_20(code);
}

// ---------------------------------------------------------------------------
// 0x800CD520
// ---------------------------------------------------------------------------

/// Creates the mask manager's `0x4000`-byte cell heap and its two aux objects.
///
/// # Original
/// - Ghidra: `FUN_800cd520` at `0x800CD520` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd520_FUN_800cd520.c`
/// - observed: `FUN_8016a960(param_1 + 4,0x4000,*(r13-0x4870),
///   s_dMaskMng_c__m_allocator_803178c8,0x20,0); FUN_800cd580(param_1);
///   FUN_8016a9b0(param_1 + 4);`.
///
/// # Arguments
/// - `manager`: mask manager; the cell-heap owner is at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the `0x4000`-byte block and the two aux objects created by
/// [`d_mask_mng_create_heap`].
///
/// # Safety
/// `manager+4` must be writable and the root heap live.
///
/// # Confidence
/// medium - every argument is literal, but `0x8016A960` is called only through
/// its shipped address, so its exact signature is taken from the caller.
pub unsafe fn d_mask_mng_create(manager: usize) {
    let create = crate::platform::guest_fn!(W71_ALLOC_INIT, fn(u32, u32, u32, u32, u32, u32) -> u32);
    let _ = create(
        (manager + 4) as u32,
        0x4000,
        read_u32(G_ROOT_HEAP),
        W71_MASK_ALLOC_NAME as u32,
        0x20,
        0,
    );
    crate::platform::in_frame(0x800C_D580, || d_mask_mng_create_heap(manager));
    let finish = crate::platform::guest_fn!(W71_ALLOC_FINISH, fn(u32) -> u32);
    let _ = finish((manager + 4) as u32);
}

// ---------------------------------------------------------------------------
// 0x800CD580
// ---------------------------------------------------------------------------

/// Creates the mask manager's two auxiliary objects and binds them to the cell
/// heap.
///
/// # Original
/// - Ghidra: `FUN_800cd580` at `0x800CD580` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd580_FUN_800cd580.c`
/// - observed: `iVar1 = FUN_802b9210(0x14); ... uVar2 = FUN_800cbf60();
///   *(int *)(param_1 + 0x24) = uVar2; FUN_800cbfa0(uVar2,param_1 + 4,
///   0xffffffff,0x8a);` and the same sequence with `0x18`, `+0x28`,
///   `FUN_800cc250`, `FUN_800cc2a0` and `0x87`.
///
/// # Arguments
/// - `manager`: mask manager.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Allocates two blocks, stores the created objects at `+0x24`/`+0x28` and
/// initialises them against the heap at `+0x04`.
///
/// # Safety
/// `manager+0x24..manager+0x2C` writable; both allocators live.
///
/// # Confidence
/// medium - the sizes, slots and ids are literal; the constructors are printed
/// without a parameter list, so the allocation is inferred as their `r3`.
pub unsafe fn d_mask_mng_create_heap(manager: usize) -> u32 {
    let mask_mng = DMaskMng::at(manager);
    let storage_a = platform::call1(W71_ALLOC_SMALL, 0x14);
    let mut object_a = 0u32;
    if storage_a != 0 {
        // inferred: the 0x14-byte allocation is the constructor's argument.
        object_a = platform::call1(W71_MASK_A_CTOR, storage_a);
    }
    mask_mng.set_unk_24(object_a);
    let _ = platform::call4(
        W71_MASK_A_INIT,
        object_a,
        (manager + DMaskMng::OFFSET_UNK_4) as u32,
        0xffff_ffff,
        0x8a,
    );
    let storage_b = platform::call1(W71_ALLOC_SMALL, 0x18);
    let mut object_b = 0u32;
    if storage_b != 0 {
        object_b = platform::call1(W71_MASK_B_CTOR, storage_b);
    }
    mask_mng.set_unk_28(object_b);
    let _ = platform::call4(
        W71_MASK_B_INIT,
        object_b,
        (manager + DMaskMng::OFFSET_UNK_4) as u32,
        0xffff_ffff,
        0x87,
    );
    1
}

// ---------------------------------------------------------------------------
// 0x800CD610
// ---------------------------------------------------------------------------

/// Re-seeds the two mask sub-objects after a refresh check.
///
/// When `0x800CD250` reports ready, both objects at `+0x24` and `+0x28` get
/// `(0.0f, 0.0f, 7000.0f)` at `+8..+0x10`, their virtual `+0x14` method is
/// called, and the second object's `+0x14` byte is set from `0x800CD350`.
///
/// # Original
/// - Ghidra: `FUN_800cd610` at `0x800CD610` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd610_FUN_800cd610.c`
/// - observed: `iVar3 = FUN_800cd250();`, the `r2-0x66f0`/`r2-0x66ec` seeds,
///   `(**(code **)(**(int **)(param_1 + 0x24) + 0x14))();`,
///   `uVar4 = FUN_800cd350();`, the byte store at `+0x14` of `+0x28` and the
///   second virtual call.
///
/// # Arguments
/// - `this`: mask-manager record holding the two objects at `+0x24`/`+0x28`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six float/word stores and two virtual calls.
///
/// # Safety
/// The two object handles must be live and expose a callable `+0x14` slot.
///
/// # Confidence
/// medium - all offsets and calls are literal; both virtual calls are printed
/// without arguments, so the receiver is restored from `r3` as the object
/// pointer.
pub unsafe fn d_mask_mng_draw(this: usize) {
    let mask_mng = DMaskMng::at(this);
    let ready = crate::game::actor::call0_r(W85_MASK_REFRESH_TEST);
    if ready == 0 {
        return;
    }
    let zero = read_u32(W85_F_66F0);
    let far = read_u32(W85_F_66EC);
    let first = mask_mng.unk_24() as usize;
    SMaskMngObjS::at(first as usize).set_far_a(zero);
    SMaskMngObjS::at(first as usize).set_far_b(zero);
    SMaskMngObjS::at(first as usize).set_far(far);
    let vtable = SVtableObjectS::at(first as usize).vtable() as usize;
    platform::call1(read_u32(vtable + 0x14) as usize, first as u32);
    let byte = crate::game::actor::call0_r(W85_MASK_CELL_BYTE) as u8;
    let second = mask_mng.unk_28() as usize;
    SMaskMngObjS::at(second as usize).set_mode(byte);
    SMaskMngObjS::at(second as usize).set_far_a(zero);
    SMaskMngObjS::at(second as usize).set_far_b(zero);
    SMaskMngObjS::at(second as usize).set_far(far);
    let vtable = SVtableObjectS::at(second as usize).vtable() as usize;
    platform::call1(read_u32(vtable + 0x14) as usize, second as u32);
}

// ---------------------------------------------------------------------------
// 0x800CD220
// ---------------------------------------------------------------------------

/// Returns camera global `0x80317890` as a float.
///
/// The twin of [`camera_global_f32`] (`0x80317894`): Ghidra declares the result
/// `double` because of the paired-single load, but the value is a single-precision
/// global and no conversion is visible.
///
/// # Original
/// - Ghidra: `FUN_800cd220` at `0x800CD220` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd220_FUN_800cd220.c`
/// - observed: `return (double)DAT_80317890;`.
///
/// # Returns
/// The f32 stored at `0x80317890`.
///
/// # Safety
/// `0x80317890` must be a readable f32.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - one load, no branches; the same shape as the already translated
/// `0x800CD230`.
pub unsafe fn d_mask_mng_get_cave_radius() -> f32 {
    read_f32(0x8031_7890)
}

// ---------------------------------------------------------------------------
// 0x800CD600
// ---------------------------------------------------------------------------

/// Empty body (`blr`).
///
/// The whole four-byte function returns immediately. It sits between the mask
/// manager constructor helpers `0x800CD580` and `0x800CD610`, so it is most
/// likely an empty virtual hook; the export carries no other evidence.
///
/// # Original
/// - Ghidra: `FUN_800cd600` at `0x800CD600` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cd600_FUN_800cd600.c`
/// - observed: `void FUN_800cd600(void) { return; }`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - the body is a single return; the role is unknown.
pub unsafe fn d_mask_mng_execute() {}
