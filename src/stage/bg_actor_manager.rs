//! `dBgActorManager_c`: 16 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBg, DBgActorManager, DBgActorManagerCBgObj, MVec3, SActorDescriptorS, SBgTableEntryS, SStageInfoS, SStageObjectS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8007F700
// ---------------------------------------------------------------------------

/// Deletes an object when it exists and the release flag is positive.
///
/// # Original
/// - Ghidra: `FUN_8007f700` at `0x8007F700` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007f700_FUN_8007f700.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }`
///   followed by `return param_1;` - the free call is printed without an
///   operand because `r3` already holds `param_1`.
///
/// # Arguments
/// - `object`: object to release.
/// - `flag`: positive to actually free.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Frees `object` through `0x802B9280` when both guards pass.
///
/// # Safety
/// `object` must be null or a live heap block.
///
/// # Confidence
/// high - the guard is literal and the operand is the preserved `r3`.
pub unsafe fn d_bg_actor_manager_bg_obj_name_t_destruct(object: usize, flag: i32) -> usize {
    if object != 0 && flag > 0 {
        platform::call1(DELETE_ONE, object as u32);
    }
    object
}

// ---------------------------------------------------------------------------
// 0x8007E180
// ---------------------------------------------------------------------------

/// Constructs the `0x40`-byte `dBgActorManager` object.
///
/// # Original
/// - Ghidra: `FUN_8007e180` at `0x8007E180` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e180_FUN_8007e180.c`
/// - observed: `*param_1 = &DAT_8030fd58;`, `FUN_80069020(param_1 + 1);`,
///   `param_1[0xe] = 0;`, `param_1[0xf] = 0;`, `*(r13-0x58a8) = param_1;`.
///
/// # Arguments
/// - `this`: storage for the manager.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs the vtable, builds the embedded base object and registers the
/// manager in [`W70_G_ACTOR_MANAGER`].
///
/// # Safety
/// `this` must provide at least `0x40` writable bytes.
///
/// # Confidence
/// high - the vtable store, base constructor call and both clears are literal.
pub unsafe fn d_bg_actor_manager_construct(this: usize) -> usize {
    let bg_actor_manager = DBgActorManager::at(this);
    bg_actor_manager.set_unk_0(W70_ACTOR_VTABLE as u32);
    platform::call1(CAMERA_BASE_CONSTRUCT, (this + DBgActorManager::OFFSET_UNK_4) as u32);
    bg_actor_manager.set_unk_38(0);
    bg_actor_manager.set_unk_3c(0);
    write_u32(W70_G_ACTOR_MANAGER, this as u32);
    this
}

// ---------------------------------------------------------------------------
// 0x8007E1D0
// ---------------------------------------------------------------------------

/// Destroys the actor manager, its entry array and its embedded base object.
///
/// Each live entry (`+0x000` word != `0xFFFF`) is released through
/// [`d_bg_actor_manager_bg_obj_delete_actor`] when it still holds a resource, then reset with
/// [`d_bg_actor_manager_bg_obj_init`]. After that the manager unregisters itself, releases the
/// owner context `0x8016A5D0`/`0x8016A880` when it changed, destroys the base
/// object and frees the block when `flag` is positive.
///
/// # Original
/// - Ghidra: `FUN_8007e1d0` at `0x8007E1D0` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e1d0_FUN_8007e1d0.c`
/// - observed: the `+0x0C`-stride loop over `param_1[0xf]` entries based at
///   `param_1[0xe]`, the `!= -1` and `+8 != 0` guards, the
///   `FUN_8016a5d0()`/`FUN_8016a880(param_1 + 1)` pair, the two global clears,
///   `FUN_80069060(param_1 + 1,0xffffffff)` and the `0 < param_2` free.
///
/// # Arguments
/// - `this`: manager to destroy.
/// - `flag`: positive to free the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases every entry resource, clears both small-data slots and destroys the
/// base object.
///
/// # Safety
/// `this` must be a manager built by [`d_bg_actor_manager_construct`] and its entry array must
/// be readable.
///
/// # Confidence
/// medium - the loop, guards and calls are literal; the role of the
/// `0x8016A5D0`/`0x8016A880` pair is inferred from its other uses in this file.
pub unsafe fn d_bg_actor_manager_destruct(this: usize, flag: i32) -> usize {
    let bg_actor_manager = DBgActorManager::at(this);
    if this != 0 {
        bg_actor_manager.set_unk_0(W70_ACTOR_VTABLE as u32);
        // observed: count and table are read again for every entry.
        let mut index = 0i32;
        while index < crate::game::layouts::RecDBgActorManagerDestructThis::at(this as usize).unk_3c() as i32 {
            let entry = bg_actor_manager.unk_38() as usize + index as usize * 0xc;
            if DBgActorManagerCBgObj::at(entry).unk_0() != 0xffff {
                if DBgActorManagerCBgObj::at(entry as usize).actor_handle() != 0 {
                    crate::platform::in_frame(0x8007_EB70, || d_bg_actor_manager_bg_obj_delete_actor(entry));
                }
                d_bg_actor_manager_bg_obj_init(entry);
            }
            index += 1;
        }
        let context = call0_ret(TILEMAP_HEAP_ID);
        if bg_actor_manager.unk_18() != context {
            platform::call1(CAMERA_CHILD_RELEASE, (this + DBgActorManager::OFFSET_UNK_4) as u32);
        }
        write_u32(W70_G_ACTOR_MANAGER, 0);
        write_u32(W70_G_ACTOR_DESCRIPTORS, 0);
        platform::call2(CAMERA_BASE_DESTROY, (this + DBgActorManager::OFFSET_UNK_4) as u32, 0xffff_ffff);
        if flag > 0 {
            platform::call1(DELETE_ONE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8007E2C0
// ---------------------------------------------------------------------------

/// Classifies the current stage's loaded object name into a rail kind.
///
/// The name at `loaded+0x60` is compared with the four `Pa3_*` rail names; a
/// match stores kind `1..4`, no match stores `0`. The kind also selects the
/// descriptor table published in [`W70_G_ACTOR_DESCRIPTORS`].
///
/// # Original
/// - Ghidra: `FUN_8007e2c0` at `0x8007E2C0` (264 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e2c0_FUN_8007e2c0.c`
/// - observed: `*(int *)(param_1 + 0x40) = {1..4,0}` and
///   `*(r13-0x58a4) = (&PTR_DAT_8030fce0)[*(int *)(param_1 + 0x40)];`.
///
/// # Arguments
/// - `this`: camera/scene owner receiving the kind at `+0x40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x40` and the descriptor-table slot.
///
/// # Safety
/// The stage-object and stage-info globals must be populated and the loaded
/// object's name at `+0x60` must be a readable C string.
///
/// # Confidence
/// medium - the four comparisons, the five kind values and the table store are
/// literal; the `+0x2C` null branch is reproduced exactly as printed even though
/// the following `+0x8` load can only succeed on the non-null path.
pub unsafe fn d_bg_actor_manager_initialize(this: usize) {
    let stage = SStageInfoS::at(platform::read_u32(G_STAGE_INFO) as usize).stage_index() as usize;
    let mut record = read_u32(G_STAGE_OBJECTS) as usize + stage * 0x3b0;
    // observed: `if (*(int *)(iVar1 + 0x2c) == 0) iVar1 = 0;` - the same
    // idiom as `copy_unit_names`; kept literal.
    if SStageObjectS::at(record as usize).valid() == 0 {
        record = 0;
    }
    let name = SStageObjectS::at(record as usize).unk_8() as usize + 0x60;
    let mut kind: u32 = 0;
    if platform::call2(STRCMP, name as u32, W70_STR_RAIL as u32) == 0 {
        kind = 1;
    } else if platform::call2(STRCMP, name as u32, W70_STR_RAIL_WHITE as u32) == 0 {
        kind = 2;
    } else if platform::call2(STRCMP, name as u32, W70_STR_DAISHIZEN as u32) == 0 {
        kind = 3;
    } else if platform::call2(STRCMP, name as u32, W70_STR_MG_HOUSE as u32) == 0 {
        kind = 4;
    }
    DBgActorManager::at(this).set_unk_40(kind);
    write_u32(
        W70_G_ACTOR_DESCRIPTORS,
        crate::game::layouts::GlbW70ActorDescriptorTableAt8030fce0::at(W70_ACTOR_DESCRIPTOR_TABLE as usize).unk_0(kind as usize),
    );
}

// ---------------------------------------------------------------------------
// 0x8007E3D0
// ---------------------------------------------------------------------------

/// Builds the manager's `0x10000`-byte entry array and its allocator.
///
/// # Original
/// - Ghidra: `FUN_8007e3d0` at `0x8007E3D0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e3d0_FUN_8007e3d0.c`
/// - observed: `FUN_8016a960(param_1 + 4,0x10000,*(r13-0x4870),
///   s_dBgActorManager_c__m_allocator_8030fd38,0x20,0);`, then
///   `FUN_8007e430(param_1);` and `FUN_8016a9b0(param_1 + 4);`.
///
/// # Arguments
/// - `this`: manager being initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the entry array, fills it through [`d_bg_actor_manager_create_heap`] and closes the
/// allocator scope.
///
/// # Safety
/// The root heap must be initialised and `this` must be a constructed manager.
///
/// # Confidence
/// high - the six arguments of the resource call are all literal.
pub unsafe fn d_bg_actor_manager_create(this: usize) {
    platform::call6(
        STAGE_TEX_ALLOC_INIT,
        (this + DBgActorManager::OFFSET_UNK_4) as u32,
        0x1_0000,
        read_u32(G_ROOT_HEAP),
        W70_STR_ALLOCATOR as u32,
        0x20,
        0,
    );
    crate::platform::in_frame(0x8007_E430, || d_bg_actor_manager_create_heap(this));
    platform::call1(STAGE_TEX_FINISH, (this + DBgActorManager::OFFSET_UNK_4) as u32);
}

// ---------------------------------------------------------------------------
// 0x8007E430
// ---------------------------------------------------------------------------

/// Allocates the manager's `0x0C`-stride entry array and resets every entry.
///
/// The number of entries comes from the `mode 0` scan (`0x8007E860`); a positive
/// count allocates `count*0xC + 0x10` bytes, runs the array constructor with the
/// `0xC` stride, resets each entry with [`d_bg_actor_manager_bg_obj_init`] and re-runs the scan in
/// `mode 1` to fill them.
///
/// # Original
/// - Ghidra: `FUN_8007e430` at `0x8007E430` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e430_FUN_8007e430.c`
/// - observed: `FUN_8007e860(param_1,0)` stored at `+0x3C`,
///   `FUN_802b9250(iVar1 * 0xc + 0x10)`, `FUN_802dc7e0(uVar2,0,0,0xc,iVar1)`
///   stored at `+0x38`, the reset loop and `FUN_8007e860(param_1,1)`.
///
/// # Arguments
/// - `this`: manager being initialised.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Allocates `+0x38`, writes the count at `+0x3C` and fills the entries.
///
/// # Safety
/// `this` must be a constructed manager and the scan must be callable.
///
/// # Confidence
/// high - the sizes, stride, stores and the constant return are literal; the
/// two scan modes are inferred from the two calls.
pub unsafe fn d_bg_actor_manager_create_heap(this: usize) -> u32 {
    let bg_actor_manager = DBgActorManager::at(this);
    let count = platform::call2(W70_ACTOR_SCAN, this as u32, 0) as i32;
    bg_actor_manager.set_unk_3c(count as u32);
    if count > 0 {
        let memory = platform::call1(NEW_ALIGN4, (count * 0xc + 0x10) as u32);
        let array = platform::call5(W59_ARRAY_NEW, memory, 0, 0, 0xc, count as u32);
        bg_actor_manager.set_unk_38(array);
        let base = array as usize;
        for index in 0..count as usize {
            d_bg_actor_manager_bg_obj_init(base + index * 0xc);
        }
        platform::call2(W70_ACTOR_SCAN, this as u32, 1);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8007E7F0
// ---------------------------------------------------------------------------

/// Claims the first free entry and stores the four supplied fields in it.
///
/// The entry array base is at `+0x38` with count `+0x3C`; the first entry whose
/// `+0x000` halfword is `0xFFFF` is filled through [`d_bg_actor_manager_bg_obj_set`] and the call
/// reports success.
///
/// # Original
/// - Ghidra: `FUN_8007e7f0` at `0x8007E7F0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e7f0_FUN_8007e7f0.c`
/// - observed: the `+0x38`/`+0x3C` walk with `iVar2 += 0xc`, the
///   `*(short *)(base + iVar2) == -1` test, the `FUN_8007ea60(entry)` call and
///   `return 1;` / `return 0;`. The four arguments after the entry are not
///   printed; they are recovered from the `0x8007E4E0` call site, which passes
///   `(sVar7, uVar9, uVar10, uVar8)` and matches [`d_bg_actor_manager_bg_obj_set`]'s four stores.
///
/// # Arguments
/// - `manager`: manager owning the entry array.
/// - `kind`: descriptor index stored at entry `+0x000`.
/// - `cell_x`: x cell stored at `+0x002`.
/// - `cell_y`: y cell stored at `+0x004`.
/// - `state`: state byte stored at `+0x006`.
///
/// # Returns
/// `1` when a free entry was claimed, `0` when the table is full.
///
/// # Side effects
/// Fills one entry of the array.
///
/// # Safety
/// `manager+0x38` must point at `count` readable/writable `0xC`-byte entries.
///
/// # Confidence
/// medium - the scan and two returns are literal; the four forwarded arguments
/// come from the single caller in `0x8007E4E0`.
pub unsafe fn d_bg_actor_manager_add_obj(
    manager: usize,
    kind: u16,
    cell_x: u16,
    cell_y: u16,
    state: u8,) -> u32 {
    let count = crate::game::layouts::RecDBgActorManagerAddObjManager::at(manager as usize).unk_3c();
    let base = DBgActorManager::at(manager).unk_38() as usize;
    for index in 0..count.max(0) as usize {
        let entry = base + index * 0xc;
        if DBgActorManagerCBgObj::at(entry).unk_0() == 0xffff {
            d_bg_actor_manager_bg_obj_set(entry, kind, cell_x, cell_y, state);
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8007EA30
// ---------------------------------------------------------------------------

/// Resets one `0x0C`-byte actor entry to "free".
///
/// # Original
/// - Ghidra: `FUN_8007ea30` at `0x8007EA30` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ea30_FUN_8007ea30.c`
/// - observed: `*param_1 = 0xffff; param_1[1] = 0; param_1[2] = 0;
///   *(undefined4 *)(param_1 + 4) = 0;`.
///
/// # Arguments
/// - `entry`: entry to reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xFFFF` at `+0`, zero at `+2`, `+4` and `+8`.
///
/// # Safety
/// `entry` must provide 0x0C writable bytes.
///
/// # Confidence
/// high - four literal stores.
pub unsafe fn d_bg_actor_manager_bg_obj_init(entry: usize) {
    let bg_actor_manager_c_bg_obj = DBgActorManagerCBgObj::at(entry);
    bg_actor_manager_c_bg_obj.set_unk_0(0xffff);
    bg_actor_manager_c_bg_obj.set_cell_x(0);
    bg_actor_manager_c_bg_obj.set_cell_y(0);
    bg_actor_manager_c_bg_obj.set_actor_handle(0);
}

// ---------------------------------------------------------------------------
// 0x8007EA60
// ---------------------------------------------------------------------------

/// Fills one actor entry with its descriptor index, cell and state byte.
///
/// # Original
/// - Ghidra: `FUN_8007ea60` at `0x8007EA60` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ea60_FUN_8007ea60.c`
/// - observed: `*param_1 = param_2; param_1[1] = param_3; param_1[2] = param_4;
///   *(undefined1 *)(param_1 + 3) = param_5;`.
///
/// # Arguments
/// - `entry`: entry to fill.
/// - `kind`: descriptor index, stored at `+0`.
/// - `cell_x`: x cell, stored at `+2`.
/// - `cell_y`: y cell, stored at `+4`.
/// - `state`: state byte, stored at `+6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four stores.
///
/// # Safety
/// `entry` must provide 0x0C writable bytes.
///
/// # Confidence
/// high - four literal stores; the field names come from the readers in
/// [`d_bg_actor_manager_bg_obj_create_actor`].
pub unsafe fn d_bg_actor_manager_bg_obj_set(entry: usize, kind: u16, cell_x: u16, cell_y: u16, state: u8) {
    let bg_actor_manager_c_bg_obj = DBgActorManagerCBgObj::at(entry);
    bg_actor_manager_c_bg_obj.set_unk_0(kind);
    bg_actor_manager_c_bg_obj.set_cell_x(cell_x);
    bg_actor_manager_c_bg_obj.set_cell_y(cell_y);
    bg_actor_manager_c_bg_obj.set_state(state);
}

// ---------------------------------------------------------------------------
// 0x8007EA80
// ---------------------------------------------------------------------------

/// Resolves one entry's descriptor and creates its object.
///
/// The entry's state byte (`+0x6`) selects how the descriptor's third word is
/// stored at `out+8`: state `0` and `2` copy it, state `1` adds the `r2-0x7218`
/// bias as a float. The descriptor record (`0x20` bytes at index `entry[+0]`) is
/// then combined with the state byte shifted into bits `8..15` and handed to
/// `0x8006CA80`; the returned handle is stored in the entry at `+0x8` (or the
/// two halfwords at `+0x8`/`+0xA` are cleared when creation fails).
///
/// # Original
/// - Ghidra: `FUN_8007ea80` at `0x8007EA80` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ea80_FUN_8007ea80.c`
/// - observed: the `param_1[3]` state switch with its three `param_3 + 8`
///   stores, the `*(r13-0x58a4) + *param_1 * 0x20` descriptor base, the
///   `FUN_8006ca80(*(iVar2+4),*(iVar2+0x1c) | state << 8,param_3,0)` call and
///   the two result paths.
///
/// # Arguments
/// - `marker`: actor entry.
/// - `_arg2`: unused by the original.
/// - `out`: three-float scratch record filled from the descriptor.
///
/// # Returns
/// The handle stored at `marker+0x8`.
///
/// # Side effects
/// Writes `out+8`, the entry handle and possibly the clears at `+0x8`/`+0xA`.
///
/// # Safety
/// `marker` must be a live entry and the descriptor table published.
///
/// # Confidence
/// medium - every offset and branch is literal; the descriptor field roles and
/// the `0x8006CA80` contract are inferred.
pub unsafe fn d_bg_actor_manager_bg_obj_create_actor(marker: usize, _arg2: u32, out: usize) -> u32 {
    let bg_actor_manager_c_bg_obj = DBgActorManagerCBgObj::at(marker);
    let mut record = crate::platform::GuestLocal::new( [0u32;
 3]);
    d_bg_actor_manager_bg_obj_get_offset(record.as_mut_ptr() as usize, marker);
    match bg_actor_manager_c_bg_obj.state() {
        0 => crate::game::layouts::RecDBgActorManagerBgObjCreateActorOut::at(out as usize).set_z( record[2]),
        1 => MVec3::at(out).set_z(read_f32(W70_F_MARKER_OFFSET) + f32::from_bits(record[2]),
        ),
        2 => crate::game::layouts::RecDBgActorManagerBgObjCreateActorOut::at(out as usize).set_z( record[2]),
        _ => {}
    }
    let descriptor = read_u32(W70_G_ACTOR_DESCRIPTORS) as usize
        + bg_actor_manager_c_bg_obj.unk_0() as usize * 0x20;
    let handle = platform::call4(
        0x8006_CA80,
        SActorDescriptorS::at(descriptor as usize).profile_id() as u32,
        SActorDescriptorS::at(descriptor as usize).flags() | (bg_actor_manager_c_bg_obj.state() as u32) << 8,
        out as u32,
        0,
    );
    if handle == 0 {
        crate::game::layouts::RecDBgActorManagerBgObjCreateActorMarker::at(marker as usize).set_actor_handle( 0);
        bg_actor_manager_c_bg_obj.set_unk_a(0);
    } else {
        bg_actor_manager_c_bg_obj.set_actor_handle(read_u32(handle as usize));
    }
    bg_actor_manager_c_bg_obj.actor_handle()
}

// ---------------------------------------------------------------------------
// 0x8007EB70
// ---------------------------------------------------------------------------

/// Releases the resource held by one actor entry.
///
/// # Original
/// - Ghidra: `FUN_8007eb70` at `0x8007EB70` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007eb70_FUN_8007eb70.c`
/// - observed: `iVar1 = FUN_80162d00(*(undefined4 *)(param_1 + 8));` guarded by
///   `if (iVar1 != 0) FUN_80162510();` and the final `*(param_1 + 8) = 0;`.
///
/// # Arguments
/// - `entry`: entry whose `+0x8` handle is released.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the handle and clears the field.
///
/// # Safety
/// `entry+0x8` must be a live handle or null.
///
/// # Confidence
/// high - the guard and the clear are literal; the two callees are identified
/// only by address.
pub unsafe fn d_bg_actor_manager_bg_obj_delete_actor(entry: usize) {
    let bg_actor_manager_c_bg_obj = DBgActorManagerCBgObj::at(entry);
    let owner = platform::call1(0x8016_2D00, bg_actor_manager_c_bg_obj.actor_handle());
    if owner != 0 {
        // observed 0x8007EB84: `r3` still holds the `0x80162D00` result.
        platform::call1(0x8016_2510, owner);
    }
    bg_actor_manager_c_bg_obj.set_actor_handle(0);
}

// ---------------------------------------------------------------------------
// 0x8007EBC0
// ---------------------------------------------------------------------------

/// Copies the descriptor's three position words for one entry.
///
/// # Original
/// - Ghidra: `FUN_8007ebc0` at `0x8007EBC0` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ebc0_FUN_8007ebc0.c`
/// - observed: the `*(r13-0x58a4) + (uint)*param_2 * 0x20` base and the three
///   loads from `+8`, `+0xC`, `+0x10` into `param_1[0..2]`.
///
/// # Arguments
/// - `out`: three-word destination.
/// - `marker`: entry whose `+0` halfword is the descriptor index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 12 bytes at `out`.
///
/// # Safety
/// `out` must provide 12 writable bytes and the descriptor table must be live.
///
/// # Confidence
/// high - the stride and the three offsets are literal.
pub unsafe fn d_bg_actor_manager_bg_obj_get_offset(out: usize, marker: usize) {
    let descriptor = read_u32(W70_G_ACTOR_DESCRIPTORS) as usize
        + DBgActorManagerCBgObj::at(marker).unk_0() as usize * 0x20;
    crate::game::layouts::RecDBgActorManagerBgObjGetOffsetOut::at(out as usize).set_x( SActorDescriptorS::at(descriptor as usize).offset_x());
    crate::game::layouts::RecDBgActorManagerBgObjGetOffsetOut::at(out as usize).set_y( SActorDescriptorS::at(descriptor as usize).offset_y());
    crate::game::layouts::RecDBgActorManagerBgObjGetOffsetOut::at(out as usize).set_z( SActorDescriptorS::at(descriptor as usize).offset_z());
}

// ---------------------------------------------------------------------------
// 0x8007EBF0
// ---------------------------------------------------------------------------

/// Copies the descriptor's two extent words for one entry.
///
/// # Original
/// - Ghidra: `FUN_8007ebf0` at `0x8007EBF0` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ebf0_FUN_8007ebf0.c`
/// - observed: the `*(r13-0x58a4) + (uint)*param_2 * 0x20` base and the two
///   loads from `+0x14`, `+0x18` into `param_1[0..1]`.
///
/// # Arguments
/// - `out`: two-word destination.
/// - `marker`: entry whose `+0` halfword is the descriptor index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 8 bytes at `out`.
///
/// # Safety
/// `out` must provide 8 writable bytes and the descriptor table must be live.
///
/// # Confidence
/// high - the stride and both offsets are literal.
pub unsafe fn d_bg_actor_manager_bg_obj_get_size(out: usize, marker: usize) {
    let descriptor = read_u32(W70_G_ACTOR_DESCRIPTORS) as usize
        + DBgActorManagerCBgObj::at(marker).unk_0() as usize * 0x20;
    crate::game::layouts::RecDBgActorManagerBgObjGetSizeOut::at(out as usize).set_x( SActorDescriptorS::at(descriptor as usize).size_x());
    crate::game::layouts::RecDBgActorManagerBgObjGetSizeOut::at(out as usize).set_y( SActorDescriptorS::at(descriptor as usize).size_y());
}

// ---------------------------------------------------------------------------
// 0x8007EA50
// ---------------------------------------------------------------------------

/// Resets one `0xC`-byte actor entry to the empty state.
///
/// The entry id becomes `0xFFFF`, the two cell coordinates become `0`, the
/// state halfword becomes `0` and the `+0x08` word is cleared. This is the
/// inlined copy of [`d_bg_actor_manager_bg_obj_init`] that the linker kept as a separate symbol.
///
/// # Original
/// - Ghidra: `thunk_FUN_8007ea30` at `0x8007EA50` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ea50_thunk_FUN_8007ea30.c`
/// - observed: `*param_1 = 0xffff;`, `param_1[1] = 0;`, `param_1[2] = 0;` and
///   `*(undefined4 *)(param_1 + 4) = 0;` on an `undefined2 *`.
///
/// # Arguments
/// - `entry`: start of the `0xC`-byte entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x00`, `+0x02`, `+0x04` and `+0x08`.
///
/// # Safety
/// `entry` must be writable through `+0x0B`.
///
/// # Confidence
/// high - all four stores and the `u16` scaling of `param_1` are literal.
pub unsafe fn d_bg_actor_manager_bg_obj_clear(entry: usize) {
    let bg_actor_manager_c_bg_obj = DBgActorManagerCBgObj::at(entry);
    bg_actor_manager_c_bg_obj.set_unk_0(0xffff);
    bg_actor_manager_c_bg_obj.set_cell_x(0);
    bg_actor_manager_c_bg_obj.set_cell_y(0);
    bg_actor_manager_c_bg_obj.set_actor_handle(0);
}

// ---------------------------------------------------------------------------
// 0x8007E860
// ---------------------------------------------------------------------------

/// Walks the visible tile grid and reports how many cells are drawable.
///
/// The scene's four bounds (`+0x8FE64`/`+0x8FE68` on x, `+0x8FE6C`/`+0x8FE70`
/// on z) become a cell rectangle with `0x802DCC4C` (the float-to-int helper) for
/// the origin and a round-up-by-16 count for the extents. Each cell is probed
/// for all three BG layers; a tile id found in the global table at
/// `r13-0x58A4` counts as a hit and is optionally submitted through
/// `0x8007E7F0`.
///
/// # Original
/// - Ghidra: `FUN_8007e860` at `0x8007E860` (464 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e860_FUN_8007e860.c`
/// - observed: the two `FUN_802dcc4c` calls, the `(uVar12 & 0xf) == 0` round-up
///   of both extents, the `FUN_80077980(iVar13,uVar8 & 0xff)` layer test, the
///   `FUN_80077610` cell probe, the `*(short *)(puVar6 + 1) != 0x2eb` table walk
///   with `puVar6 = puVar6 + 8`, and `FUN_802dcd98(iVar11);` as the epilogue.
///
/// # Arguments
/// - `param_1`: incoming `r3`; the only use is the first argument of the
///   `0x8007E7F0` submit.
/// - `report`: incoming `r4`; non-zero enables the submit.
///
/// # Returns
/// The number of matched cells.
///
/// # Side effects
/// One `0x8007E7F0` submit per matched cell when `report` is non-zero.
///
/// # Safety
/// The scene owner and the tile table must be live; the table is walked until
/// its `0x2EB` sentinel, so it must be terminated.
///
/// # Confidence
/// medium - the loop, both conversions and the table walk are literal; the
/// `(r3, r4)` split comes from the `0x802DCD4C` register-save helper returning
/// its entry registers as one 64-bit "value".
pub unsafe fn d_bg_actor_manager_create_obj_list(param_1: u32, report: u32) -> u32 {
    let scene = read_u32(G_CAMERA_OWNER) as usize;
    let pitch = read_f32(W91_F_GRID_PITCH);
    let origin_x = call1_f64_i32(
        W91_CALL_802DCC4C,
        (DBg::at(scene as usize).area_left() * pitch) as f64,
    );
    let origin_y = call1_f64_i32(
        W91_CALL_802DCC4C,
        (-DBg::at(scene as usize).area_top() * pitch) as f64,
    );
    // `fctiwz` + `lwz`: signed 32-bit conversions.
    let mut width = (DBg::at(scene as usize).area_right() - DBg::at(scene as usize).area_left()) as i32 as u32;
    if width & 0xf == 0 {
        width = (width >> 4) & 0xfff;
    } else {
        width = ((width >> 4) & 0xfff) + 1;
    }
    let mut height = (DBg::at(scene as usize).area_top() - DBg::at(scene as usize).area_bottom()) as i32 as u32;
    if height & 0xf == 0 {
        height = (height >> 4) & 0xfff;
    } else {
        height = ((height >> 4) & 0xfff) + 1;
    }
    let table = read_u32(W91_G_TILE_TABLE) as usize;
    let mut count = 0u32;
    let mut row = 0u32;
    loop {
        if height <= (row & 0xffff) {
            return count;
        }
        let mut column = 0u32;
        while (column & 0xffff) < width {
            for layer in 0..3u32 {
                if d_bg_check_exist_layer(scene as u32, layer as i32) == 0 {
                    continue;
                }
                let tile = platform::call4(
                    W91_CALL_80077610,
                    scene as u32,
                    ((column & 0xffff).wrapping_add(origin_x as u32) * 0x10) & 0xfff0,
                    ((row & 0xffff).wrapping_add(origin_y as u32) * 0x10) & 0xfff0,
                    layer,
                );
                let mut id = tile as u16;
                if id == 0xffff {
                    id = 0;
                }
                let mut index = 0i16;
                let mut entry = table;
                while SBgTableEntryS::at(entry as usize).terminator() != 0x2eb {
                    if id as u32 == SBgTableEntryS::at(entry).unk_0() {
                        if report != 0 {
                            platform::call5(
                                W91_CALL_8007E7F0,
                                param_1,
                                (index as u16) as u32,
                                column & 0xffff,
                                row & 0xffff,
                                layer,
                            );
                        }
                        count += 1;
                        break;
                    }
                    index = index.wrapping_add(1);
                    entry += 0x20;
                }
            }
            column = column.wrapping_add(1);
        }
        row = row.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x8007E4E0
// ---------------------------------------------------------------------------

/// Settles every `0xC`-byte entry of the manager's terrain list against the
/// current stage geometry.
///
/// The manager's `+0x20..+0x30` words are copied into a local frame, the two
/// grid origins are converted from the camera owner's `+0x8FE64`/`+0x8FE6C`
/// floats through the fixed-point scale, and each entry with a non-`0xFFFF`
/// key is placed at `(origin + u16 pair) * 0x10` and then pushed by
/// [`d_bg_actor_manager_bg_obj_get_offset`]/[`d_bg_actor_manager_bg_obj_get_size`]. The two shifted copies are tested through
/// the translated `0x800B3100` contact query; a miss with a null `+8` releases
/// the entry through [`d_bg_actor_manager_bg_obj_delete_actor`], a hit with a null `+8` is snapped through
/// [`d_bg_actor_manager_bg_obj_create_actor`].
///
/// # Original
/// - Ghidra: `FUN_8007e4e0` at `0x8007E4E0` (780 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e4e0_FUN_8007e4e0.c`
/// - observed: the five `param_1 + 0x20..0x34` stores, the
///   `FUN_802dcd70` prologue (keeps `r3`), the `+0x38` list base and `+0x3C`
///   count, the `*(short *)(iVar13 + base) != -1` filter, the two
///   `CONCAT44(0x43300000, ... ^ 0x80000000)` conversions and the
///   `FUN_8007ebc0`/`FUN_8007ebf0`/`FUN_800B3100`/`FUN_8007ea80`/
///   `FUN_8007eb70` calls.
/// - observed: the four GQR0 blocks write only dead locals.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`).
///   `manager` is the incoming `r3` (`this`).
///
/// # Arguments
/// - `this`: manager whose terrain list is settled.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x20..+0x34` of `this`, moves every list entry and calls the three
/// entry helpers.
///
/// # Safety
/// The manager, the camera owner (`r13-0x58B0`) and every `0xC`-byte entry
/// must be live.
///
/// # Confidence
/// medium - the frame copy, the fixed-point conversions and the four calls are
/// literal; the roles of `+0x20..+0x30` (a bounding frame) are inferred.
pub unsafe fn d_bg_actor_manager_execute(this: usize) {
    let bg_actor_manager = DBgActorManager::at(this);
    let scene = read_u32(G_BG_SCENE) as usize;
    let zero = read_f32(W91_F_ZERO_ALT);
    bg_actor_manager.set_unk_20(DBg::at(scene as usize).unk_38());
    bg_actor_manager.set_unk_24(DBg::at(scene as usize).unk_3c() - DBg::at(scene as usize).unk_44());
    bg_actor_manager.set_unk_28(zero);
    bg_actor_manager.set_unk_2c(DBg::at(scene as usize).unk_38() + DBg::at(scene as usize).unk_40());
    bg_actor_manager.set_unk_30(DBg::at(scene as usize).unk_3c());
    bg_actor_manager.set_unk_34(zero);
    let manager = this;
    // observed 0x8007E51C: `b 0x8007E520`, whose `stwu r1,-0xE0(r1)` frame
    // holds the locals; its callees run below that frame.
    crate::platform::in_frame(0x8007_E520, || {
        let list = DBgActorManager::at(manager as usize).unk_38() as usize;
        if list == 0 {
            return;
        }
        let mut first = crate::platform::GuestLocal::new( [
            crate::game::layouts::RecDBgActorManagerExecuteManager::at(manager as usize).unk_20(),
            crate::game::layouts::RecDBgActorManagerExecuteManager::at(manager as usize).unk_24(),
            crate::game::layouts::RecDBgActorManagerExecuteManager::at(manager as usize).unk_28(),
        ]);
        let mut second = crate::platform::GuestLocal::new( [
            crate::game::layouts::RecDBgActorManagerExecuteManager::at(manager as usize).unk_2c(),
            crate::game::layouts::RecDBgActorManagerExecuteManager::at(manager as usize).unk_30(),
            crate::game::layouts::RecDBgActorManagerExecuteManager::at(manager as usize).unk_34(),
        ]);
        let grid = read_f32(W91_F_GRID_PITCH);
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        let origin_x = (DBg::at(camera as usize).area_left() * grid) as i32;
        let origin_y = (DBg::at(camera as usize).area_top() * grid) as i32;
        let pad = read_f32(W103_F_7228);
        let frame_scale = read_f32(W103_F_7230);
        let count = crate::game::layouts::RecDBgActorManagerExecuteManager::at(manager as usize).unk_3c();
        let mut offset = 0usize;
        let mut index = 0i32;
        while index < count {
            let entry = list + offset;
            if DBgActorManagerCBgObj::at(entry).unk_0() != 0xffff {
                let bits_x = origin_x.wrapping_add(DBgActorManagerCBgObj::at(entry as usize).cell_x() as i32) as u32 * 0x10;
                let bits_y = origin_y.wrapping_sub(DBgActorManagerCBgObj::at(entry as usize).cell_y() as i32) as u32 * 0x10;
                let px = w101_word(bits_x ^ 0x8000_0000, W103_D_7220) as f32;
                let py = w101_word(bits_y ^ 0x8000_0000, W103_D_7220) as f32;
                let mut scratch = crate::platform::GuestLocal::new( [0.0f32; 3]);
                d_bg_actor_manager_bg_obj_get_offset(scratch.as_mut_ptr() as usize, entry);
                let x = px + scratch[0];
                d_bg_actor_manager_bg_obj_get_offset(scratch.as_mut_ptr() as usize, entry);
                let y = py + scratch[1];
                let mut low = crate::platform::GuestLocal::new( [x, y, frame_scale]);
                let mut extent = crate::platform::GuestLocal::new( [0.0f32; 2]);
                d_bg_actor_manager_bg_obj_get_size(extent.as_mut_ptr() as usize, entry);
                low[0] -= pad * extent[0];
                d_bg_actor_manager_bg_obj_get_size(extent.as_mut_ptr() as usize, entry);
                low[1] -= pad * extent[1];
                let mut high = crate::platform::GuestLocal::new( [x, y, frame_scale]);
                d_bg_actor_manager_bg_obj_get_size(extent.as_mut_ptr() as usize, entry);
                high[0] += pad * extent[0];
                d_bg_actor_manager_bg_obj_get_size(extent.as_mut_ptr() as usize, entry);
                high[1] += pad * extent[1];
                // observed 0x8007E798: `addi r5,r1,0x70`; `0x8007EA80` keeps the
                // address in a global, so the centre is the frame's own slot.
                let mut centre = crate::platform::GuestLocal::at_frame(0x70, [x, y, frame_scale]);
                if DBgActorManagerCBgObj::at(entry as usize).actor_handle() == 0 {
                    if d_game_com_check_rectangle_overlap(
                        low.as_mut_ptr() as usize,
                        high.as_mut_ptr() as usize,
                        first.as_mut_ptr() as usize,
                        second.as_mut_ptr() as usize,
                    ) != 0
                    {
                        d_bg_actor_manager_bg_obj_create_actor(entry, 0, centre.as_mut_ptr() as usize);
                    }
                } else if d_game_com_check_rectangle_overlap(
                    low.as_mut_ptr() as usize,
                    high.as_mut_ptr() as usize,
                    first.as_mut_ptr() as usize,
                    second.as_mut_ptr() as usize,
                ) == 0
                {
                    d_bg_actor_manager_bg_obj_delete_actor(entry);
                }
            }
            index += 1;
            offset += 0xc;
        }
    });
}
