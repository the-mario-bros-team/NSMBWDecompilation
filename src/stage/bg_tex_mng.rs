//! `dBgTexMng`, `dBgTexMng_c`: 18 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{BGRender, DBgTexMng, DCamera, SBgUnitTextureS, SStageAnimEntryS, SStageInfoS};
use crate::game::stage::*;


/// Returns one `u16` from the palette fill table.
///
/// # Original
/// - Ghidra: `FUN_80083490` at `0x80083490` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083490_FUN_80083490.c`
/// - observed: `*(u16*)(PALETTE_FILL_TABLE + (index & 0xFFFF)*2)`.
///
/// # Arguments
/// - `index`: table index; only the low 16 bits are used.
///
/// # Returns
/// The table halfword.
///
/// # Safety
/// The index must stay inside the table.
///
/// # Confidence
/// high - one indexed load.
pub unsafe fn palette_fill_value(index: u32) -> u16 {
    crate::game::layouts::GlbPaletteFillTableAt802ef9b8::at(PALETTE_FILL_TABLE as usize).unk_0((index & 0xffff) as usize)
}

/// Depth of a tile layer in the picture: `2500.0f` or `3600.0f`.
///
/// Mode `0` keeps the near value `2500.0f` unless the owner exists and its
/// `+0x20` byte is `1`, in which case `3600.0f` is used. Any other mode always
/// returns `2500.0f`.
///
/// # Original
/// - Ghidra: `FUN_800872e0` at `0x800872E0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800872e0_FUN_800872e0.c`
/// - observed: `if (FUN_800cd2c0() == 0) { owner = *(r13-0x56E0); if (owner == 0
///   || *(u8*)(owner+0x20) != 1) return r2-0x7164; return r2-0x7168; }
///   return r2-0x7168;`
///
/// # Returns
/// The clip depth as a single-precision float (Ghidra prints `double` because
/// of the `(double)` narrowing, but the value is a float).
///
/// # Safety
/// Calls into code outside this lane and dereferences a global owner pointer
/// that must be readable when non-null.
///
/// # Confidence
/// high - both branches and the four constant addresses are explicit.
pub unsafe fn bg_camera_clip_depth() -> f32 {
    if call0_ret(CAMERA_MODE) == 0 {
        let owner = read_u32(G_CAMERA_MODE_OWNER) as usize;
        if owner == 0 || DCamera::at(owner as usize).mode() != 1 {
            return read_f32(F_CAMERA_3600);
        }
        return read_f32(F_CAMERA_2500);
    }
    read_f32(F_CAMERA_2500)
}

/// Depth of a tile layer in the picture: `5.0f` when the owner's `+0x54` byte is
/// set, otherwise `0.0f`.
///
/// # Original
/// - Ghidra: `FUN_80087340` at `0x80087340` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087340_FUN_80087340.c`
/// - observed: `if (*(u8*)(*(r13-0x5870)+0x54) != 0) return r2-0x7160;
///   return r2-0x715C;`
///
/// # Returns
/// The layer depth.
///
/// # Safety
/// `*(r13-0x5870)` must point at a readable stage object.
///
/// # Confidence
/// high - one byte test and two constants.
pub unsafe fn bg_camera_near_plane() -> f32 {
    let owner = read_u32(G_STAGE_RENDER_OWNER) as usize;
    if BGRender::at(owner as usize).unk_54() != 0 {
        return read_f32(F_CAMERA_5);
    }
    read_f32(F_CAMERA_0)
}

/// Depth of a tile layer in the picture: `0.0f` when the owner's `+0x54` byte is
/// set, otherwise `-3500.0f`.
///
/// # Original
/// - Ghidra: `FUN_80087360` at `0x80087360` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087360_FUN_80087360.c`
/// - observed: `if (*(u8*)(*(r13-0x5870)+0x54) != 0) return r2-0x715C;
///   return r2-0x7158;`
///
/// # Returns
/// The layer depth.
///
/// # Safety
/// `*(r13-0x5870)` must point at a readable stage object.
///
/// # Confidence
/// high - one byte test and two constants.
pub unsafe fn bg_camera_far_plane() -> f32 {
    let owner = read_u32(G_STAGE_RENDER_OWNER) as usize;
    if BGRender::at(owner as usize).unk_54() != 0 {
        return read_f32(F_CAMERA_0);
    }
    read_f32(F_CAMERA_M3500)
}
// ===========================================================================
// Wave 7: stage animation list (0x80087890..0x80087C30)
// ===========================================================================
//
// This owner object keeps a singly-linked list at `+0x34`. Each 0x18-byte
// entry is `{next, u16 id, u8 frame, u8 last, u8 timer, resource, frame table,
// u8 forward}` and the frame table is a byte array of durations terminated by
// a zero byte after the last frame.

/// Advances every animation entry of the owner's list by one step.
///
/// # Original
/// - Ghidra: `FUN_80087890` at `0x80087890` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087890_FUN_80087890.c`
/// - observed: `for (e = *(u32**)(owner+0x34); e != 0; e = (u32*)*e)
///   FUN_800879a0(e);`
///
/// # Arguments
/// - `owner`: object whose `+0x34` field is the list head.
///
/// # Side effects
/// Updates the frame index/timer of every entry.
///
/// # Safety
/// The list must be well formed and each element must be a live entry.
///
/// # Confidence
/// high - direct list walk.
pub unsafe fn stage_anim_step_all(owner: usize) {
    let mut entry = DBgTexMng::at(owner).unk_34() as usize;
    while entry != 0 {
        stage_anim_entry_step(entry);
        entry = SStageAnimEntryS::at(entry).unk_0() as usize;
    }
}

/// Advances one animation entry by one tick.
///
/// When the direction byte `+0x14` is zero the frame index increases; otherwise
/// it decreases and wraps to the last frame `+0x07`. The timer `+0x08` resets
/// when it reaches the current frame's duration.
///
/// # Original
/// - Ghidra: `FUN_800879a0` at `0x800879A0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800879a0_FUN_800879a0.c`
/// - observed: `frames = *(int*)(entry+0x10); if (frames == 0) return;`
///   forward path: `if (frames[index] <= timer) { timer = 0; next = index+1;
///   if (frames[next] == 0) next = 0; index = next; } ++timer;`
///   backward path: `index -= 1`; `if (index < 0) index = +0x07`.
///
/// # Arguments
/// - `entry`: live animation entry.
///
/// # Side effects
/// Writes `+0x06` (frame index) and `+0x08` (timer).
///
/// # Safety
/// The frame table at `+0x10` must be readable for every index the entry can
/// reach.
///
/// # Confidence
/// high - the two direction paths are explicit.
pub unsafe fn stage_anim_entry_step(entry: usize) {
    let s_stage_anim_entry_s = SStageAnimEntryS::at(entry);
    let frames = s_stage_anim_entry_s.frames() as usize;
    if frames == 0 {
        return;
    }
    let index = s_stage_anim_entry_s.frame_index() as u32;
    if s_stage_anim_entry_s.paused() == 0 {
        if crate::game::layouts::RecStageAnimEntryStepFrames::at(frames as usize).unk_0(index as usize) as u32 <= s_stage_anim_entry_s.frame_counter() as u32 {
            s_stage_anim_entry_s.set_frame_counter(0);
            let mut next = index + 1;
            if read_u8(frames + next as usize) == 0 {
                next = 0;
            }
            s_stage_anim_entry_s.set_frame_index(next as u8);
        }
        s_stage_anim_entry_s.set_frame_counter(s_stage_anim_entry_s.frame_counter().wrapping_add(1));
        return;
    }
    if crate::game::layouts::RecStageAnimEntryStepFrames::at(frames as usize).unk_0(index as usize) as u32 <= s_stage_anim_entry_s.frame_counter() as u32 {
        let previous = index.wrapping_sub(1);
        s_stage_anim_entry_s.set_frame_counter(0);
        let value = if (previous as i32) < 0 {
            s_stage_anim_entry_s.value_b() as u32
        } else {
            previous
        };
        s_stage_anim_entry_s.set_frame_index(value as u8);
    }
    s_stage_anim_entry_s.set_frame_counter(s_stage_anim_entry_s.frame_counter().wrapping_add(1));
}

/// Frees every animation entry of the owner's list and clears the head.
///
/// # Original
/// - Ghidra: `FUN_80087c30` at `0x80087C30` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087c30_FUN_80087c30.c`
/// - observed: saves `next = *e`, stores `*e = 0`, calls `0x802B9280(e)`, then
///   sets `*(u32*)(owner+0x34) = 0`.
///
/// # Arguments
/// - `owner`: object whose `+0x34` field is the list head.
///
/// # Side effects
/// Frees each entry and clears the list.
///
/// # Safety
/// Every list element must be a separate heap allocation.
///
/// # Confidence
/// high - the walk, the null store and the delete call are explicit.
pub unsafe fn stage_anim_list_release(owner: usize) {
    let bg_tex_mng = DBgTexMng::at(owner);
    let mut entry = bg_tex_mng.unk_34() as usize;
    while entry != 0 {
        let next = SStageAnimEntryS::at(entry).unk_0() as usize;
        SStageAnimEntryS::at(entry).set_unk_0(0);
        platform::call1(DELETE_ONE, entry as u32);
        entry = next;
    }
    bg_tex_mng.set_unk_34(0);
}

// ---------------------------------------------------------------------------
// 0x80087380
// ---------------------------------------------------------------------------

/// Constructs the stage texture manager in caller-provided storage.
///
/// Installs the `0x80310A18` vtable, constructs the embedded camera/buffer
/// subobject at `+0x08`, clears the animation slots at `+0x24..+0x34`, copies
/// three `.data` parameters into `+0x38..+0x44`, and registers the object at
/// `*(r13-0x5870)` (the stage render owner). The four bytes at `+0x30..+0x33`
/// are cleared last.
///
/// # Original
/// - Ghidra: `FUN_80087380` at `0x80087380` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087380_FUN_80087380.c`
/// - observed: `*param_1 = &DAT_80310a18; FUN_80069020(param_1+2);` - the
///   `undefined4*` arithmetic means `+0x08`. The `r13-0x5870` store is the
///   same slot read as the "stage render owner" by the wave-7 animation code.
///
/// # Arguments
/// - `this`: address of the manager block (at least 0x54 bytes).
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs a vtable, constructs the `+0x08` subobject, writes the global
/// owner, and clears six words plus four bytes.
///
/// # Safety
/// `this..this+0x54` must be writable and the subobject constructor must accept
/// `this+8` in `r3`.
///
/// # Confidence
/// high - the vtable, the subobject call and every field store are explicit.
pub unsafe fn stage_tex_manager_construct(this: usize) -> usize {
    let bg_tex_mng = DBgTexMng::at(this);
    platform::call1(BUFFER_BASE_CTOR, this as u32);
    bg_tex_mng.set_unk_0(STAGE_TEX_MANAGER_VTABLE as u32);
    platform::call1(CAMERA_BASE_CONSTRUCT, (this + DBgTexMng::OFFSET_UNK_8) as u32);
    bg_tex_mng.set_unk_24(0);
    bg_tex_mng.set_unk_28(0);
    bg_tex_mng.set_unk_2c(0);
    bg_tex_mng.set_unk_34(0);
    bg_tex_mng.set_unk_38(read_u32(STAGE_TEX_PARAM_38));
    bg_tex_mng.set_unk_3c(read_u32(STAGE_TEX_PARAM_3C));
    bg_tex_mng.set_unk_40(read_u32(STAGE_TEX_PARAM_40));
    bg_tex_mng.set_unk_50(0);
    write_u32(G_STAGE_RENDER_OWNER, this as u32);
    bg_tex_mng.set_unk_30(0);
    bg_tex_mng.set_unk_31(0);
    bg_tex_mng.set_unk_32(0);
    bg_tex_mng.set_unk_33(0);
    this
}

// ---------------------------------------------------------------------------
// 0x80087410
// ---------------------------------------------------------------------------

/// Destroys the stage texture manager.
///
/// Reinstalls the vtable, drops the embedded subobject when its heap id no
/// longer matches, releases the animation list, frees the three slot pointers
/// at `+0x24`/`+0x28`/`+0x2C`, clears the global owner, destroys the `+0x08`
/// subobject and finally frees the manager when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_80087410` at `0x80087410` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087410_FUN_80087410.c`
/// - observed: `FUN_8016a5d0()` is compared with `param_1[7]` (`+0x1C`);
///   `FUN_80087c30(param_1)` is [`stage_anim_list_release`]; the three slots
///   are released with `FUN_802b8f70(slot, 0)`; `FUN_8016a030(param_1, 0)` is
///   the base-object destructor.
///
/// # Arguments
/// - `this`: manager address, or 0.
/// - `size`: when positive, the manager storage is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Frees the animation list, three slot pointers and (optionally) the manager.
///
/// # Safety
/// A non-null `this` must be a live manager; every non-null slot pointer must
/// be a separate allocation.
///
/// # Confidence
/// medium - all calls and stores are observed; the two base-object helpers are
/// identified only by their call shape.
pub unsafe fn stage_tex_manager_destroy(this: usize, size: i32) -> usize {
    if this != 0 {
        DBgTexMng::at(this).set_unk_0(STAGE_TEX_MANAGER_VTABLE as u32);
        if DBgTexMng::at(this).unk_1c() != call0_ret(CAMERA_CURRENT_QUERY) {
            platform::call1(BUFFER_OWNER_RELEASE, this as u32);
        }
        stage_anim_list_release(this);
        for slot in [DBgTexMng::OFFSET_UNK_24, DBgTexMng::OFFSET_UNK_28, DBgTexMng::OFFSET_UNK_2C] {
            let value = crate::game::layouts::RecStageTexManagerDestroyThis::at(this as usize).unk_0(slot);
            if value != 0 {
                platform::call2(DELETE_IMPL, value, 0);
                crate::game::layouts::RecStageTexManagerDestroyThis::at(this as usize).set_unk_0(slot, 0);
            }
        }
        write_u32(G_STAGE_RENDER_OWNER, 0);
        platform::call2(CAMERA_BASE_DESTROY, (this + DBgTexMng::OFFSET_UNK_8) as u32, 0xffff_ffff);
        platform::call2(CAMERA_BASE_DESTROY_2, this as u32, 0);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80087510
// ---------------------------------------------------------------------------

/// Loads all BG textures and texture animations for the current stage.
///
/// Creates the manager's 0x400-byte resource array, allocates one
/// 0x200000-byte texture buffer, then for each of the four BG units formats
/// `BG_tex/<unit>` and `BG_tex/<unit>.tex.bin`, loads both files and copies the
/// result into the unit's 0x80000-byte slot. Finally it registers every fixed
/// animation (`hatena`, `block`, the six belt-conveyor sequences and the
/// course-mode `0x40` extra) through [`stage_tex_anim_add`].
///
/// # Original
/// - Ghidra: `FUN_80087510` at `0x80087510` (896 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087510_FUN_80087510.c`
/// - observed: the entry prologue is `__savegprlr_22`; `r3` is the manager and
///   `r4` the allocator object (`DAT_80377c50` at the call site in
///   `0x80077B40`). The archive root is `*(r13-0x5648)+4`, the stage byte is
///   `stage_info+0x120E`, and the manager's texture buffer is at `+0x24`.
///
/// # Arguments
/// - `this`: stage texture manager (the object at `stage+0x90A50`).
/// - `allocator`: allocator object whose vtable `+0x14` returns a buffer.
///
/// # Side effects
/// Allocates 0x200000 bytes, loads up to eight files, writes `+0x24` and the
/// animation list at `+0x34`, and calls the archive loaders.
///
/// # Safety
/// `this` must be a live manager, `allocator` a live allocator, the archive
/// mounted and the BG-unit names installed.
///
/// # Confidence
/// medium - the file names and every store are observed; the first format
/// string is built at boot in `r13-0x7C84`, and the allocator argument is
/// recovered from the single shipped call site.
pub unsafe fn stage_tex_manager_init(this: usize, allocator: usize) -> u32 {
    let bg_tex_mng = DBgTexMng::at(this);
    platform::call6(
        STAGE_TEX_ALLOC_INIT,
        (this + DBgTexMng::OFFSET_UNK_8) as u32,
        0x400,
        allocator as u32,
        STAGE_TEX_ALLOC_NAME as u32,
        0x20,
        0,
    );
    platform::call1(STAGE_TEX_PREPARE, this as u32);
    platform::call3(
        0x8000_7510,
        this as u32,
        (this + DBgTexMng::OFFSET_UNK_8) as u32,
        0,
    );
    platform::call3(TILEMAP_SET_FLAG, this as u32, 7, 1);
    platform::call3(TILEMAP_APPLY_FILLS, this as u32, 0, 0xffff_ffff);
    let archive = read_u32(G_ARC_MANAGER) as usize;
    let stage = SStageInfoS::at(platform::read_u32(G_STAGE_INFO) as usize).stage_index() as u32;
    let allocator_vtable = SVtableObjectS::at(allocator as usize).vtable() as usize;
    let allocate = read_u32(allocator_vtable + 0x14) as usize;
    let buffer = platform::call3(allocate, allocator as u32, 0x20_0000, 0x20);
    bg_tex_mng.set_unk_24(buffer);
    let mut path_a = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u8; 64]);
    let mut path_b = crate::platform::GuestLocal::at_frame_unwritten(0x50, [0u8; 64]);
    let add_anim = |owner: usize, kind: u32, tile: u32, name: u32, data: u32, reverse: u32| {
        platform::call6(0x8008_7B60, owner as u32, kind, tile, name, data, reverse);
    };
    for unit in 0..4u32 {
        let name = platform::call3(0x8008_13F0, read_u32(G_BG_MANAGER), stage, unit) as usize;
        if read_u8(name) != 0 {
            platform::call3(
                SPRINTF,
                path_a.as_mut_ptr() as u32,
                STAGE_TEX_PATH_FMT as u32,
                name as u32,
            );
            platform::call4(
                SNPRINTF,
                path_b.as_mut_ptr() as u32,
                0x40,
                STAGE_TEX_TEX_FMT as u32,
                name as u32,
            );
            let mut size_a = crate::platform::GuestLocal::<u32>::at_frame_unwritten(0xc, 0u32);
            let mut size_b = crate::platform::GuestLocal::<u32>::at_frame_unwritten(0x8, 0u32);
            let handle = platform::call5(
                ARC_LOAD_PAIR,
                (archive + 4) as u32,
                path_a.as_ptr() as u32,
                path_b.as_ptr() as u32,
                (size_a.as_mut_ptr() as *mut u32) as u32,
                (size_b.as_mut_ptr() as *mut u32) as u32,
            );
            let destination = bg_tex_mng.unk_24().wrapping_add(unit * 0x8_0000);
            platform::call4(ARC_DMA_COPY, handle, destination, *size_a, *size_b);
        }
    }
    add_anim(
        this,
        0,
        0x31,
        STAGE_TEX_HATENA_NAME as u32,
        STAGE_TEX_DATA_HATENA as u32,
        0,
    );
    add_anim(
        this,
        0,
        0x30,
        STAGE_TEX_BLOCK_NAME as u32,
        STAGE_TEX_BLOCK_ANIM_DATA as u32,
        0,
    );
    for index in 0..3usize {
        let name =
            crate::game::layouts::GlbStageTexBeltPtrsAt8031098c::at(STAGE_TEX_BELT_PTRS as usize)
                .unk_0(index);
        add_anim(
            this,
            1,
            0x140 + index as u32,
            name,
            STAGE_TEX_DATA_BELT_A as u32,
            1,
        );
    }
    for index in 0..3usize {
        let name =
            crate::game::layouts::GlbStageTexBeltPtrsAt8031098c::at(STAGE_TEX_BELT_PTRS as usize)
                .unk_0(index);
        add_anim(
            this,
            1,
            0x143 + index as u32,
            name,
            STAGE_TEX_DATA_BELT_A as u32,
            0,
        );
    }
    for index in 0..3usize {
        let name =
            crate::game::layouts::GlbStageTexBeltPtrsAt8031098c::at(STAGE_TEX_BELT_PTRS as usize)
                .unk_0(index);
        add_anim(
            this,
            1,
            0x150 + index as u32,
            name,
            STAGE_TEX_DATA_BELT_B as u32,
            1,
        );
    }
    for index in 0..3usize {
        let name =
            crate::game::layouts::GlbStageTexBeltPtrsAt8031098c::at(STAGE_TEX_BELT_PTRS as usize)
                .unk_0(index);
        add_anim(
            this,
            1,
            0x153 + index as u32,
            name,
            STAGE_TEX_DATA_BELT_B as u32,
            0,
        );
    }
    add_anim(this, 0, 0x2f, 0, 0, 0);
    add_anim(this, 0, 0x1e, 0, 0, 0);
    add_anim(this, 0, 0x3e, 0, 0, 0);
    add_anim(
        this,
        0,
        0x1f,
        read_u32(STAGE_TEX_ANIM_HOLDER),
        STAGE_TEX_DATA_TAIL as u32,
        0,
    );
    if (read_u32(G_COURSE_MODE) & 0x40) != 0 {
        add_anim(
            this,
            0,
            0x3d,
            read_u32(STAGE_TEX_ANIM_HOLDER),
            STAGE_TEX_DATA_TAIL as u32,
            0,
        );
    }
    platform::call1(STAGE_TEX_FINISH, (this + DBgTexMng::OFFSET_UNK_8) as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x800878E0
// ---------------------------------------------------------------------------

/// Applies every animation entry of the manager's list to the scene.
///
/// Walks the singly-linked list at `owner+0x34`, calling
/// [`stage_tex_anim_apply_entry`] with the scene object at `owner+0x24`, inside
/// the `0x8010AAA0`/`0x8010ACC0` begin/end pair.
///
/// # Original
/// - Ghidra: `FUN_800878e0` at `0x800878E0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800878e0_FUN_800878e0.c`
/// - observed: `piVar1 = *(int**)(param_1+0x34); FUN_8010aaa0(); do { ... } while
///   (piVar1 != 0); FUN_8010acc0();`
///
/// # Arguments
/// - `owner`: stage texture manager.
///
/// # Side effects
/// Updates every animation entry and issues the per-entry material calls.
///
/// # Safety
/// The list must be well formed and each element a live 0x18-byte entry.
///
/// # Confidence
/// high - direct list walk around the two scene calls.
pub unsafe fn stage_tex_anim_apply_all(owner: usize) {
    let bg_tex_mng = DBgTexMng::at(owner);
    let mut entry = bg_tex_mng.unk_34() as usize;
    if entry != 0 {
        platform::call0(STAGE_SCENE_BEGIN);
        while entry != 0 {
            stage_tex_anim_apply_entry(entry, bg_tex_mng.unk_24());
            entry = SStageAnimEntryS::at(entry).unk_0() as usize;
        }
        platform::call0(STAGE_SCENE_END);
    }
}

// ---------------------------------------------------------------------------
// 0x80087A40
// ---------------------------------------------------------------------------

/// Applies one texture-animation entry to the scene.
///
/// For ids `0x1E`/`0x3E` and `0x2F` the resource is the stage environment's
/// subobject `0` or `1` (offset `+0x14` plus `0x20`), read through
/// [`stage_env_subobject`]; every other id passes the entry's own resource
/// word. The scene call is `0x8010AD00(scene, id, resource, flags)`.
///
/// # Original
/// - Ghidra: `FUN_80087a40` at `0x80087A40` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087a40_FUN_80087a40.c`
/// - observed: `sVar1 = *(short*)(param_1+4)`; the two special cases call
///   `FUN_80089dc0(*(r13-0x585c), 0/1)`; the fallback passes
///   `*(u32*)(param_1+0xC)` and `*(u8*)(param_1+6)`.
///
/// # Arguments
/// - `entry`: 0x18-byte animation entry.
/// - `scene`: scene object at `owner+0x24`.
///
/// # Side effects
/// Issues one material/animation call for the entry.
///
/// # Safety
/// `entry` must be a live animation entry and the stage environment object must
/// be constructed.
///
/// # Confidence
/// high - both special cases and the fallback call are explicit.
pub unsafe fn stage_tex_anim_apply_entry(entry: usize, scene: u32) {
    let s_stage_anim_entry_s = SStageAnimEntryS::at(entry);
    let id = s_stage_anim_entry_s.id() as i16;
    if id == 0x1e || id == 0x3e {
        let resource = stage_env_subobject(read_u32(G_STAGE_ENV) as usize, 0);
        platform::call4(
            STAGE_ANIM_SET,
            scene,
            s_stage_anim_entry_s.id() as u32,
            resource,
            0,
        );
    } else if id == 0x2f {
        let resource = stage_env_subobject(read_u32(G_STAGE_ENV) as usize, 1);
        platform::call4(
            STAGE_ANIM_SET,
            scene,
            s_stage_anim_entry_s.id() as u32,
            resource,
            0,
        );
    } else {
        platform::call4(
            STAGE_ANIM_SET,
            scene,
            id as u32,
            s_stage_anim_entry_s.word_c(),
            s_stage_anim_entry_s.frame_index() as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x80087B60
// ---------------------------------------------------------------------------

/// Loads one BG animation file and adds it to the texture-manager list.
///
/// Unit `0` loads the file through `0x800DF180`; other units first check that
/// the unit name is non-empty and then use `0x800DF3C0`. A null resource skips
/// the insertion on the non-zero-unit path, exactly as the original does.
///
/// # Original
/// - Ghidra: `FUN_80087b60` at `0x80087B60` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087b60_FUN_80087b60.c`
/// - observed: `(int)uVar3` is `r4` (unit) and the high half is `r3` (owner);
///   the unit name comes from `FUN_800813f0(*(r13-0x5890), stage, unit)`.
///
/// # Arguments
/// - `owner`: stage texture manager.
/// - `unit`: BG-unit slot, 0..=3.
/// - `id`: animation id.
/// - `file`: resource file name, or 0 for "no resource".
/// - `frames`: duration table.
/// - `forward`: direction byte.
///
/// # Side effects
/// May load one archive file and prepends an entry to `owner+0x34`.
///
/// # Safety
/// The archive must be mounted and the unit name installed; `owner` must be a
/// live manager.
///
/// # Confidence
/// medium - the two loader branches and the skip path are explicit; the
/// `r3:r4` recovery matches the other save-helper call sites.
pub unsafe fn stage_tex_anim_add(
    owner: usize,
    unit: u32,
    id: u32,
    file: u32,
    frames: u32,
    forward: u32,) {
    let mut resource = 0u32;
    if file != 0 {
        let manager = read_u32(G_BG_MANAGER) as usize;
        let stage = SStageInfoS::at(platform::read_u32(G_STAGE_INFO) as usize).stage_index() as u32;
        let name = unit_name(manager, stage, unit);
        let archive = read_u32(G_ARC_MANAGER) as usize + 4;
        if unit == 0 {
            resource = platform::call3(ARC_LOAD_SUB, archive as u32, name as u32, file);
        } else {
            if read_u8(name) != 0 {
                resource = platform::call3(ARC_LOAD_FILE, archive as u32, name as u32, file);
            }
            if resource == 0 {
                return;
            }
        }
    }
    stage_tex_anim_insert(owner, id as u16, resource, frames, forward);
}

// ---------------------------------------------------------------------------
// 0x800878D0
// ---------------------------------------------------------------------------

/// Forwards a step to the virtual method at slot `+0x14`.
///
/// The object at `this` begins with a vtable pointer; the original loads
/// `[this][0x14]` and tail-calls it with the object still in `r3`.
///
/// # Original
/// - Ghidra: `FUN_800878d0` at `0x800878D0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800878d0_FUN_800878d0.c`
/// - observed: `(**(code **)(*param_1 + 0x14))();` with "could not recover
///   jumptable", so the call keeps the unchanged `r3`.
///
/// # Arguments
/// - `this`: object whose first word points at its vtable.
///
/// # Safety
/// `this` must be readable and `[this]+0x14` must hold a callable address.
///
/// # Confidence
/// medium - the slot is explicit; the callee signature is an unrecovered
/// indirect jump.
pub unsafe fn d_bg_tex_mng_draw(this: usize) {
    call_vtable_slot1(this, 0x14);
}

// ---------------------------------------------------------------------------
// 0x80087CA0 .. 0x80088270: BG-unit actor helpers
// ---------------------------------------------------------------------------

/// Allocates the BG unit's 0x30 x 0x30 GX texture and returns its data pointer.
///
/// # Original
/// - Ghidra: `FUN_80087ca0` at `0x80087CA0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087ca0_FUN_80087ca0.c`
/// - observed: `iVar1 = FUN_801c6ba0(0x30,0x30,5,0,0); return iVar1 + 0x20;`
///
/// # Returns
/// `GX texture object + 0x20`, the texture's pixel-data address.
///
/// # Safety
/// The GX texture allocator must be initialised.
///
/// # Confidence
/// high - one call and one addition; the `+0x20` offset matches the texture
/// layout used by [`stage_block_texture_init`].
pub unsafe fn bg_unit_texture_alloc() -> usize {
    platform::call5(GX_TEX_ALLOC, 0x30, 0x30, 5, 0, 0) as usize + 0x20
}

/// Initialises the BG unit's texture and copies its first 0x60 bytes.
///
/// # Original
/// - Ghidra: `FUN_80087cf0` at `0x80087CF0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087cf0_FUN_80087cf0.c`
/// - observed: `FUN_8000efc0(param_2,5,2,0x30,0x30); *(u8*)(param_2+0x14)=1;
///   *(u8*)(param_2+0x15)=1; FUN_80087d70(param_1,param_2+0x20,
///   *(u32*)(param_1+0x24),0x60,2,2);`
///
/// # Arguments
/// - `owner`: BG-unit actor; `+0x24` selects the source tile record.
/// - `texture`: texture object returned by [`bg_unit_texture_alloc`] minus
///   `0x20`, i.e. the GX texture base.
///
/// # Safety
/// `owner+0x24` and `texture..texture+0x80` must be readable/writable.
///
/// # Confidence
/// high - one texture call, two byte stores and one in-batch blit.
pub unsafe fn bg_unit_texture_init(owner: usize, texture: usize) {
    let s_bg_unit_texture_s = SBgUnitTextureS::at(texture);
    platform::call5(GX_TEX_INIT, texture as u32, 5, 2, 0x30, 0x30);
    s_bg_unit_texture_s.set_flag_14(1);
    s_bg_unit_texture_s.set_flag_15(1);
    bg_unit_tile_blit(
        owner,
        texture + SBgUnitTextureS::OFFSET_UNK_20,
        DBgTexMng::at(owner).unk_24() as usize,
        0x60,
        2,
        2,
    );
}

/// Copies a 2 x 2 grid of 0x60-byte tile cells into a texture.
///
/// The source cell is found inside a tiled 0x100-byte block: the low five
/// bits of the tile index select the column, bits `8..12` the row, and
/// `+0x20` skips the block header. Each cell copies four runs of 24 `u16`
/// (96 halfwords = 0xC0 bytes) from the tiled map to a contiguous texture.
///
/// # Original
/// - Ghidra: `FUN_80087d70` at `0x80087D70` (348 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087d70_FUN_80087d70.c`
/// - observed: four nested loops (`param_6` blocks of `param_5` columns, six
///   rows of `0x20` and four 24-halfword runs); the address is
///   `((tile & 0x1F) + (tile * 8 & 0x1F00) + row) * 0x100 + 0x20`.
///
/// # Arguments
/// - `_owner`: unused by the original body.
/// - `dst`: destination texture data.
/// - `src`: tiled source block.
/// - `base`: base tile index (`0x60` from [`bg_unit_texture_init`]).
/// - `columns`: cells per row (`2`).
/// - `rows`: tile blocks (`2`).
///
/// # Safety
/// The source must cover the computed tile offsets and `dst` must have
/// `rows * columns * 0x180` bytes.
///
/// # Confidence
/// high - the unrolled copy is fully visible; only the naming is inferred.
pub unsafe fn bg_unit_tile_blit(
    _owner: usize,
    dst: usize,
    src: usize,
    base: i32,
    columns: i32,
    rows: i32,) {
    let mut block_offset = 0i32;
    let mut dst_cursor = dst;
    let mut row_block = 0i32;
    while row_block < rows {
        let mut line = 0x20i32;
        for _line in 0..6 {
            for column in 0..columns {
                let cell = base.wrapping_add(column).wrapping_add(block_offset) as u32;
                let offset = ((cell & 0x1f) + (cell.wrapping_mul(8) & 0x1f00)
                    + line as u32)
                    .wrapping_mul(0x100)
                    .wrapping_add(0x20);
                let mut source = src + offset as usize;
                for _run in 0..4 {
                    for halfword in 0..24usize {
                        crate::game::layouts::RecBgUnitTileBlitDstCursor::at(dst_cursor as usize).set_unk_0(halfword, crate::game::layouts::RecBgUnitTileBlitSource::at(source as usize).unk_0(halfword));
                    }
                    dst_cursor += 0x30;
                    source += 0x30;
                }
            }
            line += 0x20;
        }
        block_offset += 0x10;
        row_block += 1;
    }
}

/// Refreshes the BG unit's "current stage" flag at `+0x54`.
///
/// # Original
/// - Ghidra: `FUN_80087ed0` at `0x80087ED0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80087ed0_FUN_80087ed0.c`
/// - observed: `iVar1 = FUN_80081be0(8,0x18,4); *(u8*)(param_1+0x54) =
///   (iVar1 != 0);`
///
/// # Arguments
/// - `this`: BG-unit actor.
///
/// # Side effects
/// Writes the byte at `+0x54`.
///
/// # Safety
/// `this+0x54` must be writable.
///
/// # Confidence
/// high - one in-batch predicate and one byte store.
pub unsafe fn bg_unit_flag_refresh(this: usize) {
    let value = if is_current_stage_unit(8, 0x18, 4) == 0 {
        0
    } else {
        1
    };
    DBgTexMng::at(this).set_unk_54(value);
}
