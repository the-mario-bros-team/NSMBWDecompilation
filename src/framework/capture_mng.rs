//! `dCaptureMng_c`: 5 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
    write_u32(this, STAGE_ENV_VTABLE as u32);
    platform::call1(CAMERA_BASE_CONSTRUCT, (this + 4) as u32);
    for index in [8usize, 9, 10, 0xd, 0xe, 0xf, 0x20, 0x21, 0x22, 0x24] {
        write_u32(this + index * 4, 0);
    }
    write_u8(this + 0x25 * 4, 0);
    for index in [0xbusize, 0xc, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f] {
        write_u32(this + index * 4, 0);
    }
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
        write_u32(this, STAGE_ENV_VTABLE as u32);
        if read_u32(this + 0x18) != call0_ret(CAMERA_CURRENT_QUERY) {
            for index in 0..2usize {
                let child = read_u32(this + 0x2c + index * 4) as usize;
                if child != 0 {
                    call_vtable_slot1(child, 0x10);
                }
            }
            platform::call1(CAMERA_CHILD_RELEASE, (this + 4) as u32);
        }
        write_u32(this + 0x70, 0);
        write_u32(this + 0x74, 0);
        write_u32(this + 0x78, 0);
        write_u32(this + 0x7c, 0);
        write_u32(G_STAGE_ENV, 0);
        platform::call2(CAMERA_BASE_DESTROY, (this + 4) as u32, 0xffff_ffff);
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
    let camera = read_u32(G_CAMERA_OWNER);
    for index in 0..2usize {
        call_vtable_slot1(read_u32(this + 0x2c + index * 4) as usize, 0x14);
    }
    if platform::call2(STAGE_ENV_CAMERA_LOOKUP, camera, 2) != 0 {
        call_vtable_slot1(read_u32(this + 0x20) as usize, 0x14);
        call_vtable_slot1(read_u32(this + 0x24) as usize, 0x14);
        call_vtable_slot1(read_u32(this + 0x34) as usize, 0x14);
        if call0_ret(CAMERA_MODE) != 0 {
            call_vtable_slot1(read_u32(this + 0x28) as usize, 0x14);
            call_vtable_slot1(read_u32(this + 0x38) as usize, 0x14);
        }
    }
    if read_u32(this + 0x3c) != 0 {
        let frame = call0_ret(STAGE_ENV_FRAME);
        platform::call2(STAGE_ENV_ANIM_SET, read_u32(this + 0x3c) + 8, frame);
    }
    for index in 0..0xcusize {
        let child = read_u32(this + 0x40 + index * 4) as usize;
        if child != 0 {
            call_vtable_slot1(child, 0x14);
        }
    }
    // observed 0x80089CA8/0x80089CCC: `r3` is the `+0x70`/`+0x74` object.
    if read_u32(this + 0x70) != 0 {
        platform::call1(STAGE_ENV_ANIM_RELEASE, read_u32(this + 0x70));
    }
    if platform::call2(STAGE_ENV_CAMERA_LOOKUP, camera, 2) != 0 {
        if read_u32(this + 0x74) != 0 {
            platform::call1(STAGE_ENV_ANIM_RELEASE, read_u32(this + 0x74));
        }
        if call0_ret(CAMERA_MODE) != 0 && read_u32(this + 0x7c) != 0 {
            call_vtable_slot1(read_u32(this + 0x7c) as usize, 0x14);
        }
    }
    if read_u8(this + 0x94) != 0 && read_u8(STAGE_ENV_SKIP_FLAG) == 0 {
        for offset in [0x80usize, 0x84, 0x88, 0x8c, 0x90, 0x98] {
            call_vtable_slot1(read_u32(this + offset) as usize, 0x14);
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
    let model = read_u32(this + 0x3c);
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
pub unsafe fn stage_capture_setup(this: usize) {
    platform::call6(
        0x8016_A960,
        (this + 4) as u32,
        0xC000,
        platform::read_u32(TILE_HEAP + 8),
        W31_CAPTURE_ALLOCATOR_NAME as u32,
        0x20,
        0,
    );
    let special = is_current_stage_unit(1, 0x2A, 1);
    let mut object = platform::call1(0x802B_9210, 0x10) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        write_u32(object, W31_SUBOBJECT_VTABLE_10 as u32);
        write_u32(object + 8, 0);
        write_u32(object + 0x0C, 0);
    }
    write_u32(this + 0x20, object as u32);
    stage_block_bind_pair(object, (this + 4) as u32, 1, -1, 0x8008_90F0, 0);
    if special != 0 {
        object = platform::call1(0x802B_9210, 0x10) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object, W31_SUBOBJECT_VTABLE_10 as u32);
            write_u32(object + 8, 0);
            write_u32(object + 0x0C, 0);
        }
        write_u32(this + 0x98, object as u32);
        stage_block_bind_pair(object, (this + 4) as u32, 0x12, -1, 0x8008_9120, 0);
    }
    object = platform::call1(0x802B_9210, 0x14) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        write_u32(object, W31_SUBOBJECT_VTABLE_14 as u32);
        write_u32(object + 0x0C, 0);
    }
    write_u32(this + 0x24, object as u32);
    stage_block_bind_resource(object, (this + 4) as u32, 5, 6, 0);
    object = platform::call1(0x802B_9210, 0x14) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        write_u32(object, W31_SUBOBJECT_VTABLE_14 as u32);
        write_u32(object + 0x0C, 0);
    }
    write_u32(this + 0x28, object as u32);
    stage_block_bind_resource(object, (this + 4) as u32, 9, 0x27, 0);
    object = platform::call1(0x802B_9210, 0x18) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        write_u32(object, W31_SUBOBJECT_VTABLE_18 as u32);
        write_u32(object + 0x10, 0xFF);
    }
    write_u32(this + 0x34, object as u32);
    stage_block_spawn(
        object,
        (this + 4) as u32,
        read_u32(this + 0x24),
        bg_camera_clip_depth(),
        -1,
        0x82,
        1,
    );
    object = platform::call1(0x802B_9210, 0x18) as usize;
    if object != 0 {
        platform::call1(0x8016_A010, object as u32);
        write_u32(object, W31_SUBOBJECT_VTABLE_18 as u32);
        write_u32(object + 0x10, 0xFF);
    }
    write_u32(this + 0x38, object as u32);
    stage_block_spawn(
        object,
        (this + 4) as u32,
        read_u32(this + 0x28),
        read_f32(W31_F_3600),
        -1,
        0x83,
        0,
    );
    let mut colour = crate::platform::GuestLocal::new( [0u8;
 4]);
    platform::call1(0x800C_D330, colour.as_mut_ptr() as u32);
    let capture = read_u32(this + 0x38) as usize;
    write_u8(capture + 0x10, colour[0]);
    write_u8(capture + 0x11, colour[1]);
    write_u8(capture + 0x12, colour[2]);
    write_u8(capture + 0x13, colour[3]);
    let mut index = 0usize;
    while index < 2 {
        object = platform::call1(0x802B_9210, 0x28) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object, W31_SUBOBJECT_VTABLE_28 as u32);
            platform::call1(0x8016_A2F0, (object + 8) as u32);
        }
        write_u32(this + 0x2C + index * 4, object as u32);
        stage_block_init(
            object,
            (this + 4) as u32,
            read_u32(W31_BLOCK_INDEX_TABLE + index * 4),
        );
        index += 1;
    }
    let mut capture_object = platform::call1(0x802B_9210, 0x90) as usize;
    if capture_object != 0 {
        platform::call1(0x802C_3630, capture_object as u32);
        write_u32(capture_object + 4, W31_CAPTURE_VTABLE_4 as u32);
        write_u32(capture_object + 0x10, W31_CAPTURE_VTABLE_10 as u32);
        write_u32(capture_object + 0x14, W31_CAPTURE_VTABLE_14 as u32);
        write_u32(capture_object + 0x18, W31_CAPTURE_VTABLE_18 as u32);
    }
    write_u32(this + 0x3C, capture_object as u32);
    platform::call2(0x802C_32B0, capture_object as u32, (this + 4) as u32);
    platform::call4(0x802C_8000, (capture_object + 8) as u32, 0, 0x10, 1);
    platform::call4(0x802C_8000, (capture_object + 8) as u32, 1, 0x11, 1);
    platform::call4(0x802C_8000, (capture_object + 8) as u32, 2, 0x12, 1);
    let texture = platform::call3(
        ARC_LOAD_SUB,
        (read_u32(G_ARC_MANAGER) + 4) as u32,
        W31_ENV_COURSE as u32,
        W31_DOF_SHIMMER as u32,
    );
    let mut shimmer = crate::platform::GuestLocal::new( [0u32;
 8]);
    platform::call2(0x802C_7B70, shimmer.as_mut_ptr() as u32, texture);
    capture_object = read_u32(this + 0x3C) as usize;
    write_u16(capture_object + 0x1C, read_u16(capture_object + 0x1C) | 8);
    let mut word = 0usize;
    while word < 8 {
        write_u32(capture_object + 0x3C + word * 4, shimmer[word]);
        word += 1;
    }
    let kind = stage_type_code();
    let mut depth_of_field = 0u32;
    if kind == 1 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            (read_u32(G_ARC_MANAGER) + 4) as u32,
            W31_ENV_COURSE as u32,
            W31_DOF_SABAKU as u32,
        );
    } else if kind == 2 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            (read_u32(G_ARC_MANAGER) + 4) as u32,
            W31_ENV_COURSE as u32,
            W31_DOF_KAIGAN as u32,
        );
    } else if kind == 3 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            (read_u32(G_ARC_MANAGER) + 4) as u32,
            W31_ENV_COURSE as u32,
            W31_DOF_WATER as u32,
        );
    } else if kind == 4 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            (read_u32(G_ARC_MANAGER) + 4) as u32,
            W31_ENV_COURSE as u32,
            W31_DOF_FIRE2 as u32,
        );
    } else if kind == 5 {
        depth_of_field = platform::call3(
            ARC_LOAD_SUB,
            (read_u32(G_ARC_MANAGER) + 4) as u32,
            W31_ENV_COURSE as u32,
            W31_DOF_KOOPA as u32,
        );
    } else if kind == 0 {
        capture_object = read_u32(this + 0x3C) as usize;
        write_u32(capture_object + 0x24, read_u32(W31_F_7750));
        write_u32(capture_object + 0x28, read_u32(W31_G_CAPTURE_CAMERA));
        write_u32(capture_object + 0x34, 2);
        write_u32(capture_object + 0x20, 2);
        write_u8(capture_object, read_u8(capture_object) & 0xFE);
    }
    capture_object = read_u32(this + 0x3C) as usize;
    if depth_of_field == 0 {
        write_u8(capture_object, read_u8(capture_object) & 0xFE);
    } else {
        // observed: the original calls `0x80089EC0(capture+0x18, file)`; that
        // wrapper tail-calls vtable slot 8 with the file still in r4.
        call_vtable_slot2(capture_object + 0x18, 8, depth_of_field);
    }
    let mut wrapper = 0usize;
    while wrapper < 12 {
        object = platform::call1(0x802B_9210, 0x0C) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object, W31_EFFECT_WRAPPER_VTABLE as u32);
            write_u32(object + 8, 0xFFFF_FFFF);
        }
        write_u32(this + 0x40 + wrapper * 4, object as u32);
        call_vtable_slot4(
            object,
            0x20,
            (this + 4) as u32,
            0xFFFF_FFFF,
            read_u32(W31_EFFECT_IDS + wrapper * 4),
            read_u32(W31_EFFECT_SELECTORS + wrapper * 4),
        );
        wrapper += 1;
    }
    let camera = read_u32(G_CAMERA_OWNER);
    let buffer = platform::call4(0x8000_F4B0, (this + 4) as u32, 0, 0x200, 0x7F);
    write_u32(this + 0x70, buffer);
    if platform::call2(0x8007_7980, camera, 2) != 0 {
        let second = platform::call4(0x8000_F4B0, (this + 4) as u32, 0, 0x200, 2);
        write_u32(this + 0x74, second);
        if call0_ret(0x800C_D2C0) != 0 {
            object = platform::call1(0x802B_9210, 0x28) as usize;
            if object != 0 {
                platform::call1(0x8016_A010, object as u32);
                write_u32(object, W31_LETTERBOX_VTABLE as u32);
                platform::call1(0x8016_A5E0, (object + 8) as u32);
                write_u32(object + 0x24, 0);
            }
            write_u32(this + 0x7C, object as u32);
            platform::call3(
                0x8000_F370,
                object as u32,
                read_u32(this + 0x74),
                read_u32(this + 0x18),
            );
            platform::call3(0x8016_A2A0, object as u32, 7, 0xFFFF_FFFF);
        }
    }
    if special != 0 {
        object = platform::call1(0x802B_9210, 0x10) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object, W31_SUBOBJECT_VTABLE_10 as u32);
            write_u32(object + 8, 0);
            write_u32(object + 0x0C, 0);
        }
        write_u32(this + 0x80, object as u32);
        stage_block_bind_pair(object, (this + 4) as u32, 10, -1, 0x8008_90F0, 0);
        object = platform::call1(0x802B_9210, 0x0C) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object, W31_SUBOBJECT_VTABLE_CB0 as u32);
        }
        write_u32(this + 0x84, object as u32);
        stage_block_resources_ready(object, (this + 4) as u32, 0x0B);
        object = platform::call1(0x802B_9210, 0x14) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object, W31_SUBOBJECT_VTABLE_14 as u32);
            write_u32(object + 0x0C, 0);
        }
        write_u32(this + 0x88, object as u32);
        stage_block_bind_resource(object, (this + 4) as u32, 0x0C, 0x27, 2);
        object = platform::call1(0x802B_9210, 0x18) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object + 0x10, 0xFF);
            write_u32(object, W31_SUBOBJECT_VTABLE_CF4 as u32);
        }
        write_u32(this + 0x8C, object as u32);
        // observed: the original calls the 0x8008B2E0 thunk, whose body is
        // `lfs f1,0xffff8f28(r2)` (0x8042BFA8 = 0.0f), `li r8,1` and
        // `b 0x8008B030`.
        stage_block_spawn(
            object,
            (this + 4) as u32,
            read_u32(this + 0x88),
            // observed: the thunk loads `r2-0x70D8` = 0x8042BFA8 = 0.0f, and
            // `li r8,1` supplies the last argument.
            read_f32(0x8042_BFA8),
            0x0D,
            -1,
            1,
        );
        object = platform::call1(0x802B_9210, 0x18) as usize;
        if object != 0 {
            platform::call1(0x8016_A010, object as u32);
            write_u32(object + 0x10, 0xFF);
            write_u32(object, W31_SUBOBJECT_VTABLE_CD0 as u32);
        }
        write_u32(this + 0x90, object as u32);
        // observed: 0x8008B500 is the same thunk as 0x8008B2E0 - `lfs` of
        // 0x8042BFA8 (0.0f), `li r8,1`, `b 0x8008B030`.
        stage_block_spawn(
            object,
            (this + 4) as u32,
            read_u32(this + 0x88),
            read_f32(0x8042_BFA8),
            0x17,
            -1,
            1,
        );
        let capture_colour = read_u32(W31_CAPTURE_COLOUR);
        let last = read_u32(this + 0x90) as usize;
        write_u8(last + 0x10, (capture_colour >> 24) as u8);
        write_u8(last + 0x11, (capture_colour >> 16) as u8);
        write_u8(last + 0x12, (capture_colour >> 8) as u8);
        write_u8(last + 0x13, capture_colour as u8);
        write_u8(this + 0x94, 1);
    }
    platform::call1(0x8016_A9B0, (this + 4) as u32);
}
