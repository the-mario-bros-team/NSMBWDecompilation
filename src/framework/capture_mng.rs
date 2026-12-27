//! `dCaptureMng_c`: 5 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatTileHeap, DatW31BlockIndexTable, DatW31EffectIds, DatW31EffectSelectors, RecStageCaptureSetupBlockProcs, RecStageCaptureSetupCapture, RecStageCaptureSetupCaptureObje, RecStageCaptureSetupEffectProcs, RecStageCaptureSetupLast, RecStageCaptureSetupObject, RecStageCaptureSetupTexObjAddr, RecStageEnvConstructEffectProcs, RecStageEnvDestroyBlockProcs, RecStageEnvReleaseChildrenBlockProcs, RecStageEnvReleaseChildrenEffectProcs};
use crate::game::layouts::{RecStageEnvConstruct};
use crate::game::layouts::{DCaptureDrawProc, DCaptureEffect, DCaptureMng};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80089150
// ---------------------------------------------------------------------------

/// Constructs the stage environment object.
///
/// Installs the `0x80310B70` vtable, constructs the subobject at `+0x04`,
/// clears the slots used by the child-release walk and registers the object at
/// `*(r13-0x585C)`.
///
/// # Original
/// - Ghidra: `FUN_80089150` at `0x80089150` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80089150_FUN_80089150.c`
/// - observed: `*param_1 = &DAT_80310b70; FUN_80069020(param_1+1);` then the
///   zero stores at dword indices `8..0x25`; `*(r13-0x585c) = param_1`.
///
/// # Arguments
/// - `this`: address of the environment block.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs a vtable, constructs the `+0x04` subobject, clears 0x94 bytes of
/// slots and writes the global owner.
///
/// # Safety
/// `this..this+0x98` must be writable.
///
/// # Confidence
/// high - every cleared index is listed in the evidence.
pub unsafe fn stage_env_construct(this: usize) -> usize {
    let mng = DCaptureMng::at(this);
    DCaptureMng::at(this).set_unk_0_by_1(DCaptureMng::OFFSET_VPTR, STAGE_ENV_VTABLE as u32);
    platform::call1(CAMERA_BASE_CONSTRUCT, mng.allocator().addr());
    mng.set_draw_proc_model(0);
    mng.set_draw_proc_map(0);
    mng.set_draw_proc_map_2(0);
    mng.set_capture_draw_proc(0);
    mng.set_capture_draw_proc_2(0);
    mng.set_capture_effect(0);
    mng.set_special_proc_80(0);
    mng.set_special_proc_84(0);
    mng.set_special_proc_88(0);
    mng.set_special_proc_90(0);
    mng.set_has_special(0);
    let block_procs = mng.block_procs_addr() as usize;
    let block_procs_view = RecStageEnvConstruct::at(block_procs);
    block_procs_view.set_unk_0(0);
    block_procs_view.set_unk_4(0);
    let effect_procs = mng.effect_procs_addr() as usize;
    for index in 0..12 {
        RecStageEnvConstructEffectProcs::at(effect_procs).set_unk_0_by_4(index, 0);
    }
    mng.set_scene_group(0);
    mng.set_scene_group_2(0);
    mng.set_unk_78(0);
    mng.set_share_proc(0);
    write_u32(G_STAGE_ENV, this as u32);
    this
}

// ---------------------------------------------------------------------------
// 0x80089210
// ---------------------------------------------------------------------------

/// Destroys the stage environment object.
///
/// Reinstalls the vtable, releases the two child slots at `+0x2C`/`+0x30` when
/// the object's heap id changed, frees the `+0x04` subobject, clears the four
/// tail words and the global owner, and finally frees the block when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_80089210` at `0x80089210` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80089210_FUN_80089210.c`
/// - observed: `iVar1 = FUN_8016a5d0(); if (param_1[6] != iVar1) { loop twice:
///   virtual +0x10; FUN_8016a880(param_1+1); }` then `param_1[0x1C..0x1F]=0`
///   and `FUN_80069060(param_1+1, -1)`.
///
/// # Arguments
/// - `this`: environment address, or 0.
/// - `size`: when positive, the block is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May release two children, the `+0x04` subobject and the block itself.
///
/// # Safety
/// A non-null `this` must be a live environment object.
///
/// # Confidence
/// high - the guard, the two-child loop and the three cleanup calls are
/// explicit.
pub unsafe fn stage_env_destroy(this: usize, size: i32) -> usize {
    if this != 0 {
        let mng = DCaptureMng::at(this);
        DCaptureMng::at(this).set_unk_0_by_1(DCaptureMng::OFFSET_VPTR, STAGE_ENV_VTABLE as u32);
        if mng.allocator().heap() != call0_ret(CAMERA_CURRENT_QUERY) {
            for index in 0..2usize {
                let child = RecStageEnvDestroyBlockProcs::at(mng.block_procs_addr() as usize).unk_0_by_4(index) as usize;
                if child != 0 {
                    call_vtable_slot1(child, 0x10);
                }
            }
            platform::call1(CAMERA_CHILD_RELEASE, mng.allocator().addr());
        }
        mng.set_scene_group(0);
        mng.set_scene_group_2(0);
        mng.set_unk_78(0);
        mng.set_share_proc(0);
        write_u32(G_STAGE_ENV, 0);
        platform::call2(CAMERA_BASE_DESTROY, mng.allocator().addr(), 0xffff_ffff);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80089B80
// ---------------------------------------------------------------------------

/// Releases every child object of the stage environment.
///
/// Calls the virtual `+0x14` destructor on the two slots at `+0x2C`/`+0x30`,
/// then conditionally on the camera-only slots (`+0x20`, `+0x24`, `+0x34`,
/// `+0x28`, `+0x38`), releases the animation node at `+0x3C`, the twelve slots
/// at `+0x40`, and the two optional nodes at `+0x70`/`+0x74`. When the
/// environment's `+0x94` flag is set and the global skip byte is clear it also
/// releases the six tail slots at `+0x80..+0x98`.
///
/// # Original
/// - Ghidra: `FUN_80089b80` at `0x80089B80` (572 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80089b80_FUN_80089b80.c`
/// - observed: `uVar4 = *(r13-0x58B0)` (camera owner); the camera-only path is
///   guarded by `FUN_80077980(camera, 2)` and `FUN_800cd2c0()`; the animation
///   node is released with `FUN_80164e50` after `FUN_80164b10`.
///
/// # Side effects
/// Invokes up to twenty destructors and four release helpers.
///
/// # Safety
/// Every non-null slot must be a live object with a `+0x14` virtual slot.
///
/// # Confidence
/// high - every guard and call is visible; the slot meanings are inferred from
/// the constructor and from `0x80090440`.
pub unsafe fn stage_env_release_children(this: usize) {
    let mng = DCaptureMng::at(this);
    let camera = read_u32(G_CAMERA_OWNER);
    for index in 0..2usize {
        call_vtable_slot1(RecStageEnvReleaseChildrenBlockProcs::at(mng.block_procs_addr() as usize).unk_0_by_4(index) as usize, 0x14);
    }
    if platform::call2(STAGE_ENV_CAMERA_LOOKUP, camera, 2) != 0 {
        call_vtable_slot1(mng.draw_proc_model() as usize, 0x14);
        call_vtable_slot1(mng.draw_proc_map() as usize, 0x14);
        call_vtable_slot1(mng.capture_draw_proc() as usize, 0x14);
        if call0_ret(CAMERA_MODE) != 0 {
            call_vtable_slot1(mng.draw_proc_map_2() as usize, 0x14);
            call_vtable_slot1(mng.capture_draw_proc_2() as usize, 0x14);
        }
    }
    if mng.capture_effect() != 0 {
        let frame = call0_ret(STAGE_ENV_FRAME);
        platform::call2(STAGE_ENV_ANIM_SET, mng.capture_effect() + 8, frame);
    }
    for index in 0..0xcusize {
        let child = RecStageEnvReleaseChildrenEffectProcs::at(mng.effect_procs_addr() as usize).unk_0_by_4(index) as usize;
        if child != 0 {
            call_vtable_slot1(child, 0x14);
        }
    }
    // observed 0x80089CA8/0x80089CCC: `r3` is the `+0x70`/`+0x74` object.
    if mng.scene_group() != 0 {
        platform::call1(STAGE_ENV_ANIM_RELEASE, mng.scene_group());
    }
    if platform::call2(STAGE_ENV_CAMERA_LOOKUP, camera, 2) != 0 {
        if mng.scene_group_2() != 0 {
            platform::call1(STAGE_ENV_ANIM_RELEASE, mng.scene_group_2());
        }
        if call0_ret(CAMERA_MODE) != 0 && mng.share_proc() != 0 {
            call_vtable_slot1(mng.share_proc() as usize, 0x14);
        }
    }
    if mng.has_special() != 0 && read_u8(STAGE_ENV_SKIP_FLAG) == 0 {
        for offset in [
            DCaptureMng::OFFSET_SPECIAL_PROC_80,
            DCaptureMng::OFFSET_SPECIAL_PROC_84,
            DCaptureMng::OFFSET_SPECIAL_PROC_88,
            DCaptureMng::OFFSET_SPECIAL_PROC_8C,
            DCaptureMng::OFFSET_SPECIAL_PROC_90,
            DCaptureMng::OFFSET_SPECIAL_PROC_98,
        ] {
            call_vtable_slot1(DCaptureMng::at(this).unk_0_by_1(offset) as usize, 0x14);
        }
    }
}

/// Runs the optional release hook stored at `+0x3C`.
///
/// # Original
/// - Ghidra: `FUN_80089b60` at `0x80089B60` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80089b60_FUN_80089b60.c`
/// - observed: `if (*(int *)(param_1 + 0x3c) == 0) return; FUN_802c38e0();`
///
/// # Arguments
/// - `this`: object with a hook word at `+0x3C`.
///
/// # Safety
/// `this+0x3C` must be readable; `0x802C38E0` must be callable.
///
/// # Confidence
/// high - one branch and one call.
pub unsafe fn stage_block_release_check(this: usize) {
    let model = DCaptureMng::at(this).capture_effect();
    if model == 0 {
        return;
    }
    // observed 0x80089B60: tail call with `r3` = the `+0x3C` object.
    platform::call1(0x802C_38E0, model);
}

// ---------------------------------------------------------------------------
// 0x800892F0
// ---------------------------------------------------------------------------

/// Builds the course capture manager and all of its subobjects.
///
/// The 0xA0-byte object starts with an embedded allocator at `+4`; this
/// function creates the two effect subobjects at `+0x20`/`+0x98`, two stage
/// blocks at `+0x24`/`+0x28`, the spawn blocks at `+0x34`/`+0x38`, the
/// letterbox/scissor object at `+0x3C`, twelve effect wrappers at `+0x40`,
/// two depth buffers at `+0x70`/`+0x74`, the optional scissor at `+0x7C`, and
/// the second set of block subobjects at `+0x80..+0x94`.
///
/// # Original
/// - Ghidra: `FUN_800892f0` at `0x800892F0` (2056 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800892f0_FUN_800892f0.c`
/// - observed: `0x8016A960(+4,0xC000,...)`; `0x80081BE0(1,0x2A,1)` gates the
///   `+0x98` block; `0x800872E0` supplies the spawn depth; the depth-of-field
///   choice is `0x80089030`; stage type `0` writes `7750.0f` at `+0x24`,
///   `r13-0x5860` at `+0x28`, and clears bit 0 of the capture byte.
///
/// # Arguments
/// - `this`: capture manager; `this+4` is the embedded allocator.
///
/// # Side effects
/// Allocates and constructs every capture subobject and loads
/// `dof/shimmer.bti` plus the per-stage depth-of-field file.
///
/// # Safety
/// Allocators and the archive manager must be live; `this+4..+0x97` must be
/// writable.
///
/// # Confidence
/// medium - every field and call site is literal; the subobject roles are
/// inferred from their vtables and call order.
pub unsafe fn stage_capture_setup(this: usize) -> u32 {
    let mng = DCaptureMng::at(this);
    platform::call6(
        0x8016_A960,
        mng.allocator().addr(),
        0xC000,
        DatTileHeap::at(TILE_HEAP).unk_8(),
        W31_CAPTURE_ALLOCATOR_NAME as u32,
        0x20,
        0,
    );
    let special = platform::call3(0x8008_1BE0, 1, 0x2A, 1);
    let mut object = platform::call1(0x802B_9210, 0x10) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
            DCaptureDrawProc::OFFSET_VPTR,
            W31_SUBOBJECT_VTABLE_10 as u32,
        );
        DCaptureDrawProc::at(object).set_unk_08(0);
        DCaptureDrawProc::at(object).set_unk_0c(0);
    }
    mng.set_draw_proc_model(object as u32);
    platform::call6(
        0x8008_A5E0,
        object as u32,
        mng.allocator().addr(),
        1,
        u32::MAX,
        0x8008_90F0,
        0,
    );
    if special != 0 {
        object = platform::call1(0x802B_9210, 0x10) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_SUBOBJECT_VTABLE_10 as u32,
            );
            DCaptureDrawProc::at(object).set_unk_08(0);
            DCaptureDrawProc::at(object).set_unk_0c(0);
        }
        mng.set_special_proc_98(object as u32);
        platform::call6(
            0x8008_A5E0,
            object as u32,
            mng.allocator().addr(),
            0x12,
            u32::MAX,
            0x8008_9120,
            0,
        );
    }
    object = platform::call1(0x802B_9210, 0x14) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
            DCaptureDrawProc::OFFSET_VPTR,
            W31_SUBOBJECT_VTABLE_14 as u32,
        );
        DCaptureDrawProc::at(object).set_unk_0c(0);
    }
    mng.set_draw_proc_map(object as u32);
    platform::call5(0x8008_A2E0, object as u32, mng.allocator().addr(), 5, 6, 0);
    object = platform::call1(0x802B_9210, 0x14) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
            DCaptureDrawProc::OFFSET_VPTR,
            W31_SUBOBJECT_VTABLE_14 as u32,
        );
        DCaptureDrawProc::at(object).set_unk_0c(0);
    }
    mng.set_draw_proc_map_2(object as u32);
    platform::call5(
        0x8008_A2E0,
        object as u32,
        mng.allocator().addr(),
        9,
        0x27,
        0,
    );
    let clip_depth = crate::platform::guest_fn!(0x8008_72E0usize, fn() -> f32)();
    let spawn = crate::platform::guest_fn!(
        0x8008_B030usize,
        fn(u32, u32, u32, f32, u32, u32, u32) -> u32
    );
    object = platform::call1(0x802B_9210, 0x18) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
            DCaptureDrawProc::OFFSET_VPTR,
            W31_SUBOBJECT_VTABLE_18 as u32,
        );
        DCaptureDrawProc::at(object).set_color(0xFF);
    }
    mng.set_capture_draw_proc(object as u32);
    spawn(
        object as u32,
        mng.allocator().addr(),
        mng.draw_proc_map(),
        clip_depth,
        u32::MAX,
        0x82,
        1,
    );
    object = platform::call1(0x802B_9210, 0x18) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
            DCaptureDrawProc::OFFSET_VPTR,
            W31_SUBOBJECT_VTABLE_18 as u32,
        );
        DCaptureDrawProc::at(object).set_color(0xFF);
    }
    mng.set_capture_draw_proc_2(object as u32);
    spawn(
        object as u32,
        mng.allocator().addr(),
        mng.draw_proc_map_2(),
        read_f32(W31_F_3600),
        u32::MAX,
        0x83,
        0,
    );
    let colour = crate::platform::GuestLocal::at_frame_unwritten(0x0C, [0u8; 4]);
    platform::call1(0x800C_D330, colour.as_mut_ptr() as u32);
    let capture = mng.capture_draw_proc_2() as usize;
    RecStageCaptureSetupCapture::at(capture)
        .set_unk_0_by_1(DCaptureDrawProc::OFFSET_COLOR, colour[0]);
    RecStageCaptureSetupCapture::at(capture)
        .set_unk_1_by_1(DCaptureDrawProc::OFFSET_COLOR, colour[1]);
    RecStageCaptureSetupCapture::at(capture)
        .set_unk_2_by_1(DCaptureDrawProc::OFFSET_COLOR, colour[2]);
    RecStageCaptureSetupCapture::at(capture)
        .set_unk_3_by_1(DCaptureDrawProc::OFFSET_COLOR, colour[3]);
    let mut index = 0usize;
    while index < 2 {
        object = platform::call1(0x802B_9210, 0x28) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_SUBOBJECT_VTABLE_28 as u32,
            );
            platform::call1(
                0x8016_A2F0,
                (object + DCaptureDrawProc::OFFSET_UNK_08) as u32,
            );
        }
        RecStageCaptureSetupBlockProcs::at(mng.block_procs_addr() as usize)
            .set_unk_0_by_4(index, object as u32);
        platform::call3(
            0x8008_A6D0,
            object as u32,
            mng.allocator().addr(),
            DatW31BlockIndexTable::at(W31_BLOCK_INDEX_TABLE).unk_0_by_4(index),
        );
        index += 1;
    }
    let mut capture_object = platform::call1(0x802B_9210, 0x90) as usize;
    if capture_object != 0 {
        platform::call1(0x802C_3630, capture_object as u32);
        DCaptureEffect::at(capture_object).set_vtable_04(W31_CAPTURE_VTABLE_4 as u32);
        DCaptureEffect::at(capture_object).set_vtable_10(W31_CAPTURE_VTABLE_10 as u32);
        DCaptureEffect::at(capture_object).set_vtable_14(W31_CAPTURE_VTABLE_14 as u32);
        RecStageCaptureSetupCaptureObje::at(capture_object)
            .set_unk_0_by_1(DCaptureEffect::OFFSET_VPTR, W31_CAPTURE_VTABLE_18 as u32);
    }
    mng.set_capture_effect(capture_object as u32);
    platform::call2(0x802C_32B0, capture_object as u32, mng.allocator().addr());
    platform::call4(
        0x802C_8000,
        mng.capture_effect().wrapping_add(8),
        0,
        0x10,
        1,
    );
    platform::call4(
        0x802C_8000,
        mng.capture_effect().wrapping_add(8),
        1,
        0x11,
        1,
    );
    platform::call4(
        0x802C_8000,
        mng.capture_effect().wrapping_add(8),
        2,
        0x12,
        1,
    );
    let texture = platform::call3(
        ARC_LOAD_SUB,
        read_u32(G_ARC_MANAGER).wrapping_add(4),
        W31_ENV_COURSE as u32,
        W31_DOF_SHIMMER as u32,
    );
    let shimmer = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 8]);
    platform::call2(0x802C_7B70, shimmer.as_mut_ptr() as u32, texture);
    capture_object = mng.capture_effect() as usize;
    let effect = DCaptureEffect::at(capture_object);
    effect.set_flags_1c(effect.flags_1c() | 8);
    let mut word = 0usize;
    while word < 8 {
        RecStageCaptureSetupTexObjAddr::at(effect.tex_obj_addr() as usize)
            .set_unk_0_by_4(word, shimmer[word]);
        word += 1;
    }
    let kind = call0_ret(0x8008_9030);
    let mut depth_of_field = 0u32;
    if kind == 1 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            read_u32(G_ARC_MANAGER).wrapping_add(4),
            W31_ENV_COURSE as u32,
            W31_DOF_SABAKU as u32,
        );
    } else if kind == 2 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            read_u32(G_ARC_MANAGER).wrapping_add(4),
            W31_ENV_COURSE as u32,
            W31_DOF_KAIGAN as u32,
        );
    } else if kind == 3 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            read_u32(G_ARC_MANAGER).wrapping_add(4),
            W31_ENV_COURSE as u32,
            W31_DOF_WATER as u32,
        );
    } else if kind == 4 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            read_u32(G_ARC_MANAGER).wrapping_add(4),
            W31_ENV_COURSE as u32,
            W31_DOF_FIRE2 as u32,
        );
    } else if kind == 5 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            read_u32(G_ARC_MANAGER).wrapping_add(4),
            W31_ENV_COURSE as u32,
            W31_DOF_KOOPA as u32,
        );
    } else if kind == 0 {
        capture_object = mng.capture_effect() as usize;
        let effect = DCaptureEffect::at(capture_object);
        effect.set_unk_24(read_u32(W31_F_7750));
        effect.set_unk_28(read_u32(W31_G_CAPTURE_CAMERA));
        effect.set_unk_34(2);
        effect.set_unk_20(2);
        DCaptureEffect::at(capture_object)
            .set_flags_00(DCaptureEffect::at(capture_object).flags_00() & 0xFE);
    }
    capture_object = mng.capture_effect() as usize;
    if depth_of_field == 0 {
        DCaptureEffect::at(capture_object)
            .set_flags_00(DCaptureEffect::at(capture_object).flags_00() & 0xFE);
    } else {
        // observed: the original calls `0x80089EC0(capture+0x18, file)`; that
        // wrapper tail-calls vtable slot 8 with the file still in r4.
        platform::call2(
            0x8008_9EC0,
            (capture_object as u32).wrapping_add(0x18),
            depth_of_field,
        );
    }
    let mut wrapper = 0usize;
    while wrapper < 12 {
        object = platform::call1(0x802B_9210, 0x0C) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_EFFECT_WRAPPER_VTABLE as u32,
            );
            DCaptureDrawProc::at(object).set_unk_08(0xFFFF_FFFF);
        }
        RecStageCaptureSetupEffectProcs::at(mng.effect_procs_addr() as usize)
            .set_unk_0_by_4(wrapper, object as u32);
        call_vtable_slot4(
            object,
            0x20,
            mng.allocator().addr(),
            0xFFFF_FFFF,
            DatW31EffectIds::at(W31_EFFECT_IDS).unk_0_by_4(wrapper),
            DatW31EffectSelectors::at(W31_EFFECT_SELECTORS).unk_0_by_4(wrapper),
        );
        wrapper += 1;
    }
    let camera = read_u32(G_CAMERA_OWNER);
    let buffer = platform::call4(0x8000_F4B0, mng.allocator().addr(), 0, 0x200, 0x7F);
    mng.set_scene_group(buffer);
    if platform::call2(0x8007_7980, camera, 2) != 0 {
        let second = platform::call4(0x8000_F4B0, mng.allocator().addr(), 0, 0x200, 2);
        mng.set_scene_group_2(second);
        if call0_ret(0x800C_D2C0) != 0 {
            object = platform::call1(0x802B_9210, 0x28) as usize;
            if object != 0 {
                platform::call1(0x8016_A010, object as u32);
                RecStageCaptureSetupObject::at(object)
                    .set_unk_0_by_1(DCaptureDrawProc::OFFSET_VPTR, W31_LETTERBOX_VTABLE as u32);
                platform::call1(
                    0x8016_A5E0,
                    (object + DCaptureDrawProc::OFFSET_UNK_08) as u32,
                );
                DCaptureDrawProc::at(object).set_unk_24(0);
            }
            mng.set_share_proc(object as u32);
            platform::call3(
                0x8000_F370,
                object as u32,
                mng.scene_group_2(),
                mng.allocator().heap(),
            );
            platform::call3(0x8016_A2A0, mng.share_proc(), 7, 0xFFFF_FFFF);
        }
    }
    if special != 0 {
        object = platform::call1(0x802B_9210, 0x10) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_SUBOBJECT_VTABLE_10 as u32,
            );
            DCaptureDrawProc::at(object).set_unk_08(0);
            DCaptureDrawProc::at(object).set_unk_0c(0);
        }
        mng.set_special_proc_80(object as u32);
        platform::call6(
            0x8008_A5E0,
            object as u32,
            mng.allocator().addr(),
            10,
            u32::MAX,
            0x8008_90F0,
            0,
        );
        object = platform::call1(0x802B_9210, 0x0C) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_SUBOBJECT_VTABLE_CB0 as u32,
            );
        }
        mng.set_special_proc_84(object as u32);
        platform::call3(0x8008_BE60, object as u32, mng.allocator().addr(), 0x0B);
        object = platform::call1(0x802B_9210, 0x14) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_SUBOBJECT_VTABLE_14 as u32,
            );
            DCaptureDrawProc::at(object).set_unk_0c(0);
        }
        mng.set_special_proc_88(object as u32);
        platform::call5(
            0x8008_A2E0,
            object as u32,
            mng.allocator().addr(),
            0x0C,
            0x27,
            2,
        );
        object = platform::call1(0x802B_9210, 0x18) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            DCaptureDrawProc::at(object).set_color(0xFF);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_SUBOBJECT_VTABLE_CF4 as u32,
            );
        }
        mng.set_special_proc_8c(object as u32);
        platform::call5(
            0x8008_B2E0,
            object as u32,
            mng.allocator().addr(),
            mng.special_proc_88(),
            0x0D,
            u32::MAX,
        );
        object = platform::call1(0x802B_9210, 0x18) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            DCaptureDrawProc::at(object).set_color(0xFF);
            RecStageCaptureSetupObject::at(object).set_unk_0_by_1(
                DCaptureDrawProc::OFFSET_VPTR,
                W31_SUBOBJECT_VTABLE_CD0 as u32,
            );
        }
        mng.set_special_proc_90(object as u32);
        platform::call5(
            0x8008_B500,
            object as u32,
            mng.allocator().addr(),
            mng.special_proc_88(),
            0x17,
            u32::MAX,
        );
        let capture_colour = read_u32(W31_CAPTURE_COLOUR);
        let last = mng.special_proc_90() as usize;
        RecStageCaptureSetupLast::at(last)
            .set_unk_0_by_1(DCaptureDrawProc::OFFSET_COLOR, (capture_colour >> 24) as u8);
        RecStageCaptureSetupLast::at(last)
            .set_unk_1_by_1(DCaptureDrawProc::OFFSET_COLOR, (capture_colour >> 16) as u8);
        RecStageCaptureSetupLast::at(last)
            .set_unk_2_by_1(DCaptureDrawProc::OFFSET_COLOR, (capture_colour >> 8) as u8);
        RecStageCaptureSetupLast::at(last)
            .set_unk_3_by_1(DCaptureDrawProc::OFFSET_COLOR, capture_colour as u8);
        mng.set_has_special(1);
    }
    platform::call1(0x8016_A9B0, mng.allocator().addr());
    1
}
