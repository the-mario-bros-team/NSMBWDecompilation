//! `LytBase_c`: 23 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatW59PathTemplate, RecLytBaseAnimePlayFlags, RecLytBaseAnimeResRegisterIds, RecLytBaseGroupRegisterIds, RecLytBaseGroupRegisterIndices, RecLytBaseIsAllAnimeGroupActive};
use crate::game::layouts::{LytBase, LytPane, LytTextBox, M2dAnmGroup, M2dFrameCtrl};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800C8950
// ---------------------------------------------------------------------------

/// Constructs the stage resource set in caller-provided storage.
///
/// Runs the geometry base constructor, installs the embedded base vtable at
/// `+0x08`, constructs the archive accessor at `+0xAC`, and clears the two
/// table counts. The tables themselves are allocated later by
/// [`lyt_base_anime_res_register`] and [`lyt_base_group_register`].
///
/// # Original
/// - Ghidra: `FUN_800c8950` at `0x800C8950` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8950_FUN_800c8950.c`
/// - observed: `FUN_80006cd0(); *(undefined **)(param_1 + 8) = &DAT_80317438;`
///   `FUN_80006aa0(param_1 + 0xac); *(undefined4 *)(param_1 + 0x18c) = 0;`
///   `*(undefined4 *)(param_1 + 400) = 0;`
///
/// # Arguments
/// - `this`: object storage; the class size is not visible in this body.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the two vtable/base words, constructs `this+0xAC` and clears
/// `+0x18C`/`+0x190`.
///
/// # Safety
/// `this..this+0x1A0` must be writable and not already constructed.
///
/// # Confidence
/// high - both calls, the vtable store and the two clears are literal.
pub unsafe fn lyt_base_construct(this: usize) -> usize {
    let lyt = LytBase::at(this);
    platform::call1(W59_BASE_CTOR, this as u32);
    lyt.set_sub_vtable(W59_MANAGER_SUB_VTABLE as u32);
    platform::call1(W59_ACCESSOR_INIT, lyt.accessor_addr());
    lyt.set_anim_count(0);
    lyt.set_group_count(0);
    this
}

// ---------------------------------------------------------------------------
// 0x800C89A0
// ---------------------------------------------------------------------------

/// Destroys the stage resource set.
///
/// Releases the archive accessor with the delete count `-1`, destroys the
/// geometry base with delete count `0`, then frees the storage only when the
/// caller passed a positive count.
///
/// # Original
/// - Ghidra: `FUN_800c89a0` at `0x800C89A0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c89a0_FUN_800c89a0.c`
/// - observed: `FUN_80006af0(param_1 + 0xac,0xffffffff);`
///   `FUN_80006e30(param_1,0); if (0 < param_2) FUN_802b9280(param_1);`
///
/// # Arguments
/// - `this`: object to destroy, may be zero.
/// - `free_count`: positive to free the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Destroys the embedded accessor and base object; may free `this`.
///
/// # Safety
/// `this` must be null or a constructed resource set; it must not be used
/// again after a positive `free_count`.
///
/// # Confidence
/// high - the guard, both destructors and the free are literal.
pub unsafe fn lyt_base_destroy(this: usize, free_count: i32) -> usize {
    if this != 0 {
        platform::call2(W59_ACCESSOR_RELEASE, LytBase::at(this).accessor_addr(), 0xFFFF_FFFF);
        platform::call2(W59_BASE_DTOR, this as u32, 0);
        if free_count > 0 {
            platform::call1(W59_FREE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800C8A90
// ---------------------------------------------------------------------------

/// Tail-branch thunk for [`crate::render::geometry::d2d_multi_c_find_text_box_by_name`].
///
/// The four-byte body is a single unconditional branch to `0x80007320`, the
/// `r13-0x48A8` collection lookup that lives in the render-geometry lane.
/// Calling that translated function preserves the original behaviour: the
/// branch forwards the caller's `r3`/`r4` straight into the target and the
/// target returns to this thunk's caller, with no stack frame on either side.
///
/// # Original
/// - Ghidra: `thunk_FUN_80007320` at `0x800C8A90` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8a90_thunk_FUN_80007320.c`
/// - observed: `functions.tsv` gives 4 bytes, and the word at `0x800C8A90` in
///   `work/dol/main.elf` is `0x4BF3E890`, i.e. `b 0x80007320` (opcode 18,
///   `LI = -0xC1770`). The export prints the target body, which is the
///   `FUN_80007300` lookup plus the `+0x0C` list walk already translated as
///   [`crate::render::geometry::d2d_multi_c_find_text_box_by_name`].
///
/// # Arguments
/// - `this`: owner object, forwarded unchanged in `r3`.
/// - `arg`: forwarded unchanged in `r4`; role `// unknown:`.
///
/// # Returns
/// The target's `r3`: the collection object when the `r13-0x48A8` anchor is on
/// its `+0x0C` list, otherwise `0`.
///
/// # Side effects
/// Those of the target: one `0x80007300` call, one virtual `+0x0C` call and a
/// linked-list walk.
///
/// # Safety
/// Same contract as [`crate::render::geometry::d2d_multi_c_find_text_box_by_name`]: the collection
/// object's `+0x0C` slot must return a valid node chain.
///
/// # Confidence
/// high - the 4-byte `b 0x80007320` is verified in the ELF (displacement
/// `-0xC1770`) and the export is the target body verbatim.
pub unsafe fn lyt_base_find_text_box(this: usize, arg: u32) -> usize {
    crate::render::geometry::d2d_multi_c_find_text_box_by_name(this, arg)
}

// ---------------------------------------------------------------------------
// 0x800C8AA0
// ---------------------------------------------------------------------------

/// Recursively resets every child whose collection contains the `-0x48A8`
/// anchor.
///
/// Before acting the function walks the node's `+0x0C` child list looking for
/// the small-data anchor; a hit marks the node as a member of that collection.
/// A member is then reset through vtable slot `+0x74` with `0x1FF`, and when
/// its `+0xD8` word is non-null it is re-bound through slot `+0x7C`. Every
/// child found on the object's `+0x14` list is processed the same way.
///
/// # Original
/// - Ghidra: `FUN_800c8aa0` at `0x800C8AA0` (264 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8aa0_FUN_800c8aa0.c`
/// - observed: `for (puVar2 = (undefined4 *)(**(code **)(*param_2 + 0xc))`
///   `(param_2); puVar2 != 0; puVar2 = (undefined4 *)*puVar2)` comparing
///   against `unaff_r13 + -0x48a8`, then
///   `(**(code **)(*piVar4 + 0x74))(piVar4,0x1ff);` and the `+0x7C` call,
///   then `for (piVar4 = (int *)param_2[5]; piVar4 != param_2 + 5;`
///   `piVar4 = (int *)*piVar4) FUN_800c8aa0(param_1,piVar4 + -1);`
///
/// # Arguments
/// - `_this`: first argument of the original; unused in the body.
/// - `node`: object whose children are reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls two virtual slots per matching node and recurses over the `+0x14`
/// list.
///
/// # Safety
/// `node` must be a live, non-null object with a valid vtable; the `+0x14`
/// list must be a well-formed circular list of embedded nodes.
///
/// # Confidence
/// medium - every load, offset and call is literal; the child pointer is
/// `link - 4` because the original walks `piVar4 + -1` (`int *` arithmetic).
pub unsafe fn lyt_base_alloc_string_buffer(_this: usize, node: usize) {
    if node != 0 {
        let vtable = read_u32(node) as usize;
        let mut cursor = platform::call1(read_u32(vtable + crate::game::vslot::NW4R_LYT_PANE_GET_RUNTIME_TYPE_INFO) as usize, node as u32) as usize;
        let mut member = false;
        while cursor != 0 {
            if cursor == W59_NODE_KIND_A {
                member = true;
                break;
            }
            cursor = read_u32(cursor) as usize;
        }
        if member {
            let state = LytTextBox::at(node).text_buffer() as usize;
            let vtable = read_u32(node) as usize;
            platform::call2(read_u32(vtable + crate::game::vslot::NW4R_LYT_TEXT_BOX_ALLOC_STRING_BUFFER) as usize, node as u32, 0x1FF);
            if state != 0 {
                let vtable = read_u32(node) as usize;
                platform::call3(
                    read_u32(vtable + crate::game::vslot::NW4R_LYT_TEXT_BOX_SET_STRING_2) as usize,
                    node as u32,
                    state as u32,
                    0,
                );
            }
        }
    }
    let head = node + LytPane::OFFSET_FIRST_CHILD;
    let mut link = LytPane::at(node).first_child() as usize;
    while link != head {
        crate::platform::in_frame(0x800C_8AA0, || lyt_base_alloc_string_buffer(_this, link.wrapping_sub(4)));
        link = read_u32(link) as usize;
    }
}

// ---------------------------------------------------------------------------
// 0x800C8BB0
// ---------------------------------------------------------------------------

/// Builds a resource path from a leaf name and opens it through the accessor.
///
/// With `alternate == 0` the path is the small-data directory prefix followed
/// by `name`. With a non-zero flag it starts from the 100-byte template at
/// `0x802F1014`, gets `name` appended, and is finished by `0x800B4650`. The
/// resulting string is handed to `0x80006B60`; on success `this+0x84` is set
/// to point at the accessor.
///
/// # Original
/// - Ghidra: `FUN_800c8bb0` at `0x800C8BB0` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8bb0_FUN_800c8bb0.c`
/// - observed: `FUN_800046b4(auStack_74,0,100);`
///   `FUN_802e1a68(auStack_74,unaff_r13 + -0x7a88,99);`
///   `FUN_802e1a68(auStack_74,param_2,99);` in the first arm and the
///   twenty-five-word template copy plus `FUN_800b4650(local_d8,auStack_74)`
///   in the second, then `iVar6 = FUN_80006b60(param_1 + 0xac,auStack_74,`
///   `param_3); if (iVar6 != 0) *(int *)(param_1 + 0x84) = param_1 + 0xac;`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `name`: leaf name string.
/// - `mode`: third argument of the loader (`0x80006B60`).
/// - `alternate`: zero for the plain prefix, non-zero for the template path.
///
/// # Returns
/// Non-zero when the accessor accepted the path.
///
/// # Side effects
/// Builds two 100-byte stack strings and stores `this+0x84` on success.
///
/// # Safety
/// `this+0xAC` must be a constructed accessor and `name` a NUL-terminated
/// string; the local buffers are 100 bytes, matching the `99` limits.
///
/// # Confidence
/// medium - the calls and the 99-byte limits are literal; Ghidra aliases the
/// template copy with the neighbouring local, so one 100-byte buffer is used
/// for both.
pub unsafe fn lyt_base_read_resource_ex(this: usize, name: u32, mode: u32, alternate: i32) -> u32 {
    let lyt = LytBase::at(this);
    let mut leaf = crate::platform::GuestLocal::new( [0u8;
 100]);
    let mut path = crate::platform::GuestLocal::new( [0u8;
 100]);
    let leaf_ptr = leaf.as_mut_ptr() as usize;
    let path_ptr = path.as_mut_ptr() as usize;
    if alternate == 0 {
        platform::call3(W59_MEMSET, path_ptr as u32, 0, 100);
        platform::call3(W59_STRNCAT, path_ptr as u32, W59_PATH_PREFIX as u32, 99);
        platform::call3(W59_STRNCAT, path_ptr as u32, name, 99);
    } else {
        let mut i = 0usize;
        while i < 100 {
            leaf[i] = DatW59PathTemplate::at(W59_PATH_TEMPLATE).unk_4_by_1(i);
            i += 1;
        }
        platform::call3(W59_STRNCAT, leaf_ptr as u32, name, 99);
        platform::call2(W59_PATH_BUILD, leaf_ptr as u32, path_ptr as u32);
    }
    let ok = platform::call3(W59_ACCESSOR_LOAD, lyt.accessor_addr(), path_ptr as u32, mode);
    if ok != 0 {
        lyt.set_resource_accessor(lyt.accessor_addr());
    }
    if ok != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800C8CB0
// ---------------------------------------------------------------------------

/// Opens a resource path with the plain prefix (the `alternate` flag is zero).
///
/// # Original
/// - Ghidra: `FUN_800c8cb0` at `0x800C8CB0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8cb0_FUN_800c8cb0.c`
/// - observed: `FUN_800c8bb0(param_1,param_2,0,param_3);`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `name`: leaf name string.
/// - `alternate`: forwarded as the fourth argument of [`lyt_base_read_resource_ex`].
///
/// # Returns
/// Nothing; the loader result is dropped, exactly as in the original.
///
/// # Side effects
/// See [`lyt_base_read_resource_ex`].
///
/// # Safety
/// Same contract as [`lyt_base_read_resource_ex`].
///
/// # Confidence
/// high - one call with a literal zero argument.
pub unsafe fn lyt_base_read_resource(this: u32, name: u32, alternate: u32) -> u32 {
    lyt_base_read_resource_ex(this as usize, name, 0, alternate as i32)
}

// ---------------------------------------------------------------------------
// 0x800C8D60
// ---------------------------------------------------------------------------

/// Resolves every id through the plain child lookup `0x80007300`.
///
/// # Original
/// - Ghidra: `FUN_800c8d60` at `0x800C8D60` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8d60_FUN_800c8d60.c`
/// - observed: `uVar4 = FUN_802dcd74(); puVar3 = (undefined4 *)uVar4;`
///   `uVar1 = FUN_80007300((int)((ulonglong)uVar4 >> 0x20),*puVar3);`
///   `*param_3 = uVar1;` inside `for (iVar2 = 0; iVar2 < param_4; ...)`, then
///   `FUN_802dcdc0();`
///
/// # Arguments
/// - `ids`: id array (incoming `r3`, hidden behind the save prologue).
/// - `owner`: node the ids are resolved against (incoming `r4`).
/// - `out`: destination array.
/// - `count`: number of entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `count` words to `out`; the resolver may touch the child objects.
///
/// # Safety
/// `ids` and `out` must hold `count` words; `owner` must be a live node.
///
/// # Confidence
/// medium - the loop and offsets are literal; the packed prologue return is
/// decoded as `r3 = ids`, `r4 = owner` from the two uses.
pub unsafe fn lyt_base_n_pane_register(owner: usize, ids: usize, out: usize, count: i32) {
    w59_resolve_ids(W59_NODE_FIND, ids, owner, out, count);
}

// ---------------------------------------------------------------------------
// 0x800C8DD0
// ---------------------------------------------------------------------------

/// Resolves ids, keeping only children that belong to the `-0x48A0`
/// collection.
///
/// # Original
/// - Ghidra: `FUN_800c8dd0` at `0x800C8DD0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8dd0_FUN_800c8dd0.c`
/// - observed: the same loop as [`lyt_base_n_pane_register`] with
///   `uVar1 = FUN_80007470(...)` and `FUN_802dcdc0();`
///
/// # Arguments
/// - `ids`: id array.
/// - `owner`: node the ids are resolved against.
/// - `out`: destination array.
/// - `count`: number of entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `count` words to `out`.
///
/// # Safety
/// Same contract as [`lyt_base_n_pane_register`].
///
/// # Confidence
/// medium - the loop is literal; `0x80007470` filters on the `r13-0x48A0`
/// list, per its own body in `render::geometry`.
pub unsafe fn lyt_base_w_pane_register(owner: usize, ids: usize, out: usize, count: i32) {
    w59_resolve_ids(W59_NODE_FIND_C, ids, owner, out, count);
}

// ---------------------------------------------------------------------------
// 0x800C8E40
// ---------------------------------------------------------------------------

/// Resolves ids, keeping only children that belong to the `-0x48B0`
/// collection.
///
/// # Original
/// - Ghidra: `FUN_800c8e40` at `0x800C8E40` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8e40_FUN_800c8e40.c`
/// - observed: the same loop as [`lyt_base_n_pane_register`] with
///   `uVar1 = FUN_800073d0(...)` and `FUN_802dcdc0();`
///
/// # Arguments
/// - `ids`: id array.
/// - `owner`: node the ids are resolved against.
/// - `out`: destination array.
/// - `count`: number of entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `count` words to `out`.
///
/// # Safety
/// Same contract as [`lyt_base_n_pane_register`].
///
/// # Confidence
/// medium - the loop is literal; `0x800073D0` filters on the `r13-0x48B0`
/// list, per its own body in `render::geometry`.
pub unsafe fn lyt_base_p_pane_register(owner: usize, ids: usize, out: usize, count: i32) {
    w59_resolve_ids(W59_NODE_FIND_B, ids, owner, out, count);
}

// ---------------------------------------------------------------------------
// 0x800C8EB0
// ---------------------------------------------------------------------------

/// Resolves ids, keeping only children that belong to the `-0x48A8`
/// collection.
///
/// # Original
/// - Ghidra: `FUN_800c8eb0` at `0x800C8EB0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8eb0_FUN_800c8eb0.c`
/// - observed: the same loop as [`lyt_base_n_pane_register`] with
///   `uVar1 = thunk_FUN_80007320(...)` and `FUN_802dcdc0();`
///
/// # Arguments
/// - `ids`: id array.
/// - `owner`: node the ids are resolved against.
/// - `out`: destination array.
/// - `count`: number of entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `count` words to `out`.
///
/// # Safety
/// Same contract as [`lyt_base_n_pane_register`].
///
/// # Confidence
/// medium - the loop is literal; `0x802DCD64` is the thunk that reaches
/// `0x80007320`, which filters on the `r13-0x48A8` list.
pub unsafe fn lyt_base_t_pane_register(owner: usize, ids: usize, out: usize, count: i32) {
    w59_resolve_ids(W59_NODE_FIND_A, ids, owner, out, count);
}

// ---------------------------------------------------------------------------
// 0x800C8F20
// ---------------------------------------------------------------------------

/// Resolves ids and plays one effect per entry.
///
/// For every id the function resolves the child through the `-0x48A8`
/// filtered lookup and calls `0x800C9A60(child, kind, mode, index, 0)`, where
/// `kind` is the current word at `DAT_80359CB4`.
///
/// # Original
/// - Ghidra: `FUN_800c8f20` at `0x800C8F20` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8f20_FUN_800c8f20.c`
/// - observed: `uVar5 = FUN_802dcd6c(); ... uVar1 = FUN_800cdc60();`
///   `for (iVar4 = 0; iVar4 < param_5; iVar4 = iVar4 + 1) {`
///   `uVar2 = thunk_FUN_80007320((int)((ulonglong)uVar5 >> 0x20),*puVar3);`
///   `FUN_800c9a60(uVar2,uVar1,param_4,*param_3,0); ... } FUN_802dcdb8();`
///
/// # Arguments
/// - `ids`: id array (incoming `r3`).
/// - `owner`: node the ids are resolved against (incoming `r4`).
/// - `indices`: per-entry index array.
/// - `mode`: forwarded fourth argument of the effect call.
/// - `count`: number of entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect call per entry; `0x800C9A60` is not translated and is called by
/// address.
///
/// # Safety
/// `owner` must be a live node and the two arrays must hold `count` words.
///
/// # Confidence
/// medium - the loop, both callees and the argument order are literal; the
/// effect's role is inferred from the call shape.
pub unsafe fn lyt_base_t_pane_name_register(owner: usize, ids: usize, indices: usize, mode: u32, count: i32) {
    let kind = call0_ret(W59_KIND_VALUE);
    let mut i = 0i32;
    let mut src = ids;
    let mut slot = indices;
    while i < count {
        let child = platform::call2(W59_NODE_FIND_A, owner as u32, read_u32(src));
        platform::call5(
            W59_EFFECT_PLAY,
            child,
            kind,
            mode,
            read_u32(slot),
            0,
        );
        src += 4;
        slot += 4;
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800C8FB0
// ---------------------------------------------------------------------------

/// Allocates the `0x1C`-stride channel table and binds one resource per id.
///
/// The table is created with `0x802DC7E0` (stride `0x1C`, constructor
/// [`m2d_anm_res_v2_construct`], destructor [`m2d_anm_res_v2_destroy`]) and stored at `+0x180`, the
/// count at `+0x18C`. Each entry is then handed to `0x80163E60` together with
/// its id, the accessor saved at `+0x84` and `this+0x10`.
///
/// # Original
/// - Ghidra: `FUN_800c8fb0` at `0x800C8FB0` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8fb0_FUN_800c8fb0.c`
/// - observed: `uVar5 = *(undefined4 *)(iVar1 + 0x84);`
///   `uVar2 = FUN_802b9250(param_3 * 0x1c + 0x10);`
///   `uVar2 = FUN_802dc7e0(uVar2,FUN_800c9060,FUN_800c90b0,0x1c,param_3);`
///   `*(undefined4 *)(iVar1 + 0x180) = uVar2;`
///   `*(int *)(iVar1 + 0x18c) = param_3;` then
///   `FUN_80163e60(*(int *)(iVar1 + 0x180) + iVar6,*puVar3,uVar5,iVar1 + 0x10,1);`
///
/// # Arguments
/// - `ids`: id array (incoming `r3`).
/// - `this`: resource-set object (incoming `r4`).
/// - `count`: number of ids.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the table, stores `+0x180`/`+0x18C`, and starts one registry load
/// per entry.
///
/// # Safety
/// `this+0x84` must already hold the accessor and `ids` must hold `count`
/// readable words.
///
/// # Confidence
/// high - the allocation, the array constructor, the stride and the loop are
/// all literal.
pub unsafe fn lyt_base_anime_res_register(this: usize, ids: usize, count: i32) {
    let lyt = LytBase::at(this);
    let accessor = lyt.resource_accessor();
    let size = count.wrapping_mul(0x1C).wrapping_add(0x10) as u32;
    let cookie = platform::call1(W59_ALLOC, size);
    let table = platform::call5(
        W59_ARRAY_NEW,
        cookie,
        W59_CHANNEL_CTOR as u32,
        W59_CHANNEL_DTOR as u32,
        0x1C,
        count as u32,
    );
    lyt.set_anims(table);
    lyt.set_anim_count(count);
    let mut i = 0i32;
    let mut offset = 0usize;
    while i < count {
        platform::call5(
            W59_RECORD_LOAD,
            table.wrapping_add(offset as u32),
            RecLytBaseAnimeResRegisterIds::at(ids).unk_0_by_4(i as usize),
            accessor,
            lyt.layout_addr(),
            1,
        );
        offset += 0x1C;
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800C90F0
// ---------------------------------------------------------------------------

/// Allocates the `0x28`-stride descriptor table and its byte-flag array.
///
/// The table is created with `0x802DC7E0` (stride `0x28`, constructor
/// `0x800C91B0`, destructor [`m2d_anm_group_destroy`]) and stored at `+0x184`; the flag
/// array comes from [`W59_ALLOC`] and goes to `+0x188`; the count to `+0x190`.
/// Each entry is bound with `0x801643B0(dest, channel_table + index*0x1C, id)`.
///
/// # Original
/// - Ghidra: `FUN_800c90f0` at `0x800C90F0` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c90f0_FUN_800c90f0.c`
/// - observed: `uVar2 = FUN_802b9250(param_4 * 0x28 + 0x10);`
///   `uVar2 = FUN_802dc7e0(uVar2,&LAB_800c91b0,FUN_800c9230,0x28,param_4);`
///   `*(undefined4 *)(iVar1 + 0x184) = uVar2;`
///   `uVar2 = FUN_802b9250(param_4); *(undefined4 *)(iVar1 + 0x188) = uVar2;`
///   `*(int *)(iVar1 + 400) = param_4;` then the `0x801643B0` loop.
///
/// # Arguments
/// - `ids`: id array (incoming `r3`).
/// - `this`: resource-set object (incoming `r4`).
/// - `indices`: per-entry index into the `+0x180` channel table.
/// - `count`: number of entries.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates both tables and writes `+0x184`/`+0x188`/`+0x190`.
///
/// # Safety
/// The `+0x180` table must already exist and `count` must be non-negative.
///
/// # Confidence
/// medium - the allocation, stride and count are literal; the constructor is
/// an address inside this very function, so only its address is provable.
pub unsafe fn lyt_base_group_register(this: usize, ids: usize, indices: usize, count: i32) {
    let lyt = LytBase::at(this);
    let size = count.wrapping_mul(0x28).wrapping_add(0x10) as u32;
    let cookie = platform::call1(W59_ALLOC, size);
    let table = platform::call5(
        W59_ARRAY_NEW,
        cookie,
        W59_DESCRIPTOR_CTOR as u32,
        W59_DESCRIPTOR_DTOR as u32,
        0x28,
        count as u32,
    );
    lyt.set_groups(table);
    let flags = platform::call1(W59_ALLOC, count as u32);
    lyt.set_group_active(flags);
    lyt.set_group_count(count);
    let channels = lyt.anims();
    let mut i = 0i32;
    let mut offset = 0usize;
    while i < count {
        let source = channels.wrapping_add(RecLytBaseGroupRegisterIndices::at(indices).unk_0_by_4(i as usize).wrapping_mul(0x1C));
        platform::call3(
            W59_DESCRIPTOR_BIND,
            table.wrapping_add(offset as u32),
            source,
            RecLytBaseGroupRegisterIds::at(ids).unk_0_by_4(i as usize),
        );
        offset += 0x28;
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800C9270
// ---------------------------------------------------------------------------

/// Starts one `0x28` entry: marks the channel active and publishes a value.
///
/// The entry is re-bound through `0x80164460(record, 1)`, its channel gets the
/// `r2-0x6788` constant through `0x801637D0`, then the descriptor is applied
/// with `0x801644D0`. Finally the entry's flag byte is set and the index
/// becomes the object's `+0x194` cursor.
///
/// # Original
/// - Ghidra: `FUN_800c9270` at `0x800C9270` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9270_FUN_800c9270.c`
/// - observed: `FUN_80164460(*(int *)(param_1 + 0x184) + param_2 * 0x28,1);`
///   `puVar1 = (undefined4 *)(param_2 * 0x28 + *(int *)(param_1 + 0x184));`
///   `FUN_801637d0((double)*(float *)(unaff_r2 + -0x6788),*puVar1);`
///   `FUN_801644d0(puVar1);`
///   `*(undefined1 *)(*(int *)(param_1 + 0x188) + param_2) = 1;`
///   `*(int *)(param_1 + 0x194) = param_2;`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `index`: entry index into the `+0x184` table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the channel value, the descriptor, the flag byte and `+0x194`.
///
/// # Safety
/// The `+0x184` table, its flag array and the channel objects must be live.
///
/// # Confidence
/// medium - the record arithmetic and all four calls are literal; the value
/// constant is data, and the flag byte role is inferred from its writers.
pub unsafe fn lyt_base_anime_start_base_setup(this: usize, index: i32) {
    let lyt = LytBase::at(this);
    let table = lyt.groups() as usize;
    let record = table.wrapping_add(index.wrapping_mul(0x28) as usize);
    platform::call2(W59_CHANNEL_ACTIVE, record as u32, 1);
    let channel = M2dAnmGroup::at(record).frame_ctrl() as usize;
    w59_call_f64_u32(W59_CHANNEL_SET, read_f32(W59_F_6788) as f64, channel as u32);
    platform::call1(W59_DESCRIPTOR_APPLY, record as u32);
    write_u8(lyt.group_active() as usize + index as usize, 1);
    lyt.set_current_group(index);
}

// ---------------------------------------------------------------------------
// 0x800C92F0
// ---------------------------------------------------------------------------

/// Starts one entry, optionally re-aligning its channel to the upper edge.
///
/// After [`lyt_base_anime_start_base_setup`] the function, when `offset != 0`, writes the
/// channel's `+0x04` limit minus `r2-0x677C` and applies the descriptor again.
/// In both cases the channel's `+0x14` state byte ends up `1`.
///
/// # Original
/// - Ghidra: `FUN_800c92f0` at `0x800C92F0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c92f0_FUN_800c92f0.c`
/// - observed: `FUN_800c9270(); if (param_3 != 0) {`
///   `FUN_801637d0((double)(*(float *)(*(int *)(iVar1 + param_2 * 0x28) + 4) -`
///   `*(float *)(unaff_r2 + -0x677c))); FUN_801644d0(iVar1 + param_2 * 0x28); }`
///   `*(undefined1 *)(*(int *)(*(int *)(param_1 + 0x184) + param_2 * 0x28) + 0x14) = 1;`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `index`: entry index.
/// - `offset`: non-zero to re-align the channel to its upper edge.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`lyt_base_anime_start_base_setup`], plus the optional re-alignment and the `+0x14 = 1`
/// store.
///
/// # Safety
/// Same contract as [`lyt_base_anime_start_base_setup`].
///
/// # Confidence
/// medium - the branch and the arithmetic are literal; Ghidra drops the
/// channel argument of the second `0x801637D0` call, which is taken from the
/// record's first word as in the sibling branch.
pub unsafe fn lyt_base_anime_start_setup(this: usize, index: i32, offset: i32) {
    let lyt = LytBase::at(this);
    crate::platform::in_frame(0x800C_9270, || lyt_base_anime_start_base_setup(this, index));
    let table = lyt.groups() as usize;
    let record = table.wrapping_add(index.wrapping_mul(0x28) as usize);
    let channel = M2dAnmGroup::at(record).frame_ctrl() as usize;
    if offset != 0 {
        let value = M2dFrameCtrl::at(channel).end_frame() - read_f32(W59_F_677C);
        w59_call_f64_u32(W59_CHANNEL_SET, value as f64, channel as u32);
        platform::call1(W59_DESCRIPTOR_APPLY, record as u32);
    }
    M2dFrameCtrl::at(channel).set_flags(1);
}

// ---------------------------------------------------------------------------
// 0x800C9380
// ---------------------------------------------------------------------------

/// Starts one entry and leaves its channel state byte clear.
///
/// # Original
/// - Ghidra: `FUN_800c9380` at `0x800C9380` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9380_FUN_800c9380.c`
/// - observed: `FUN_800c9270();`
///   `*(undefined1 *)(*(int *)(*(int *)(param_1 + 0x184) + param_2 * 0x28) + 0x14) = 0;`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `index`: entry index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`lyt_base_anime_start_base_setup`], then clears the channel's `+0x14`.
///
/// # Safety
/// Same contract as [`lyt_base_anime_start_base_setup`].
///
/// # Confidence
/// high - one call and one store.
pub unsafe fn lyt_base_loop_anime_start_setup(this: usize, index: i32) {
    let lyt = LytBase::at(this);
    crate::platform::in_frame(0x800C_9270, || lyt_base_anime_start_base_setup(this, index));
    let table = lyt.groups() as usize;
    let record = table.wrapping_add(index.wrapping_mul(0x28) as usize);
    let channel = M2dAnmGroup::at(record).frame_ctrl() as usize;
    M2dFrameCtrl::at(channel).set_flags(0);
}

// ---------------------------------------------------------------------------
// 0x800C93D0
// ---------------------------------------------------------------------------

/// Starts one entry and sets the channel state to the `3` (ending) value.
///
/// With `offset == 0` the channel is set to the `r2-0x6784` constant. With
/// `offset != 0` its state byte becomes `1`, its `+0x04` limit minus
/// `r2-0x6784` is written, and the descriptor is applied again. Either way the
/// state byte is finally forced to `3`.
///
/// # Original
/// - Ghidra: `FUN_800c93d0` at `0x800C93D0` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c93d0_FUN_800c93d0.c`
/// - observed: the `if (param_3 == 0)` arm with
///   `FUN_801637d0((double)*(float *)(unaff_r2 + -0x6784),`
///   `*(undefined4 *)(param_2 * 0x28 + iVar2))`, the `else` arm with the
///   `+0x14 = 1` and `... - fVar1` stores, then
///   `*(undefined1 *)(*(int *)(*(int *)(param_1 + 0x184) + param_2 * 0x28) + 0x14) = 3;`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `index`: entry index.
/// - `offset`: non-zero to use the limit-relative edge value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`lyt_base_anime_start_base_setup`], plus the `+0x14 = 3` store.
///
/// # Safety
/// Same contract as [`lyt_base_anime_start_base_setup`].
///
/// # Confidence
/// medium - all loads, stores and the final `3` are literal; Ghidra drops the
/// channel argument of the second `0x801637D0` call, which is taken from the
/// record's first word.
pub unsafe fn lyt_base_reverse_anime_start_setup(this: usize, index: i32, offset: i32) {
    let lyt = LytBase::at(this);
    crate::platform::in_frame(0x800C_9270, || lyt_base_anime_start_base_setup(this, index));
    let table = lyt.groups() as usize;
    let record = table.wrapping_add(index.wrapping_mul(0x28) as usize);
    let channel = M2dAnmGroup::at(record).frame_ctrl() as usize;
    if offset == 0 {
        w59_call_f64_u32(W59_CHANNEL_SET, read_f32(W59_F_6784) as f64, channel as u32);
        platform::call1(W59_DESCRIPTOR_APPLY, record as u32);
    } else {
        M2dFrameCtrl::at(channel).set_flags(1);
        let value = M2dFrameCtrl::at(channel).end_frame() - read_f32(W59_F_6784);
        w59_call_f64_u32(W59_CHANNEL_SET, value as f64, channel as u32);
        platform::call1(W59_DESCRIPTOR_APPLY, record as u32);
    }
    M2dFrameCtrl::at(channel).set_flags(3);
}

// ---------------------------------------------------------------------------
// 0x800C9490
// ---------------------------------------------------------------------------

/// Clears one active entry and its flag byte.
///
/// # Original
/// - Ghidra: `FUN_800c9490` at `0x800C9490` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9490_FUN_800c9490.c`
/// - observed: `if (*(char *)(*(int *)(param_1 + 0x188) + param_2) != '\0') {`
///   `FUN_80164460(*(int *)(param_1 + 0x184) + param_2 * 0x28,0);`
///   `*(undefined1 *)(*(int *)(param_1 + 0x188) + param_2) = 0; }`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `index`: entry index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the entry's "active" bit and its flag byte.
///
/// # Safety
/// The `+0x184` table and the `+0x188` flag array must be live.
///
/// # Confidence
/// high - the guard, the call and the two stores are literal.
pub unsafe fn lyt_base_anime_end_setup(this: usize, index: i32) {
    let lyt = LytBase::at(this);
    let flags = lyt.group_active() as usize;
    if read_u8(flags + index as usize) != 0 {
        let table = lyt.groups() as usize;
        let record = table.wrapping_add(index.wrapping_mul(0x28) as usize);
        platform::call2(W59_CHANNEL_ACTIVE, record as u32, 0);
        write_u8(flags + index as usize, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x800C9500
// ---------------------------------------------------------------------------

/// Clears every entry of the `0x28` table and rewinds the cursor.
///
/// # Original
/// - Ghidra: `FUN_800c9500` at `0x800C9500` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9500_FUN_800c9500.c`
/// - observed: `for (iVar1 = 0; iVar1 < *(int *)(param_1 + 400); iVar1 = iVar1 + 1)`
///   `FUN_800c9490(param_1,iVar1);`
///   `*(int *)(param_1 + 0x194) = *(int *)(param_1 + 400);`
///
/// # Arguments
/// - `this`: resource-set object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One [`lyt_base_anime_end_setup`] call per entry and a `+0x194` store.
///
/// # Safety
/// The `+0x184`/`+0x188` tables must be live and the count non-negative.
///
/// # Confidence
/// high - the loop bound, the call and the cursor store are literal
/// (`400` is `0x190`).
pub unsafe fn lyt_base_all_anime_end_setup(this: usize) {
    let lyt = LytBase::at(this);
    let count = lyt.group_count();
    let mut index = 0i32;
    while index < count {
        crate::platform::in_frame(0x800C_9490, || lyt_base_anime_end_setup(this, index));
        index += 1;
    }
    lyt.set_current_group(lyt.group_count());
}

// ---------------------------------------------------------------------------
// 0x800C9560
// ---------------------------------------------------------------------------

/// Steps every active entry; retires the ones that reached their limit.
///
/// For each flagged entry the channel object is queried with `0x801637F0`:
/// when it reports "not at the end" the channel is advanced with `0x801636C0`
/// and the descriptor is re-applied, otherwise the entry is cleared through
/// [`lyt_base_anime_end_setup`]. The record pointer advances by `0x28` for every index,
/// including the ones that were skipped.
///
/// # Original
/// - Ghidra: `FUN_800c9560` at `0x800C9560` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9560_FUN_800c9560.c`
/// - observed: `if (*(char *)(*(int *)(param_1 + 0x188) + iVar2) != '\0') {`
///   `iVar1 = FUN_801637f0(*(undefined4 *)(*(int *)(param_1 + 0x184) + iVar3));`
///   `if (iVar1 == 0) { FUN_801636c0(...); FUN_801644d0(...); }`
///   `else { FUN_800c9490(param_1,iVar2); } } iVar3 = iVar3 + 0x28;`
///
/// # Arguments
/// - `this`: resource-set object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances live channels and clears finished entries.
///
/// # Safety
/// The `+0x184` table, the `+0x188` flags and every channel object must be
/// live; the count at `+0x190` must be non-negative.
///
/// # Confidence
/// medium - the loop and all three calls are literal; the channel object is
/// the record's first word, inferred from the sibling routines.
pub unsafe fn lyt_base_anime_play(this: usize) {
    let lyt = LytBase::at(this);
    let count = lyt.group_count();
    let mut index = 0i32;
    let mut offset = 0usize;
    while index < count {
        let flags = lyt.group_active() as usize;
        if RecLytBaseAnimePlayFlags::at(flags).unk_0_by_1(index as usize) != 0 {
            let table = lyt.groups() as usize;
            let record = table.wrapping_add(offset);
            let channel = M2dAnmGroup::at(record).frame_ctrl() as usize;
            if platform::call1(W59_CHANNEL_AT_LIMIT, channel as u32) == 0 {
                platform::call1(W59_CHANNEL_STEP, channel as u32);
                platform::call1(W59_DESCRIPTOR_APPLY, record as u32);
            } else {
                crate::platform::in_frame(0x800C_9490, || lyt_base_anime_end_setup(this, index));
            }
        }
        offset += 0x28;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800C9610
// ---------------------------------------------------------------------------

/// Returns the flag byte of one entry, or of the cursor entry.
///
/// A negative index selects the saved `+0x194` cursor.
///
/// # Original
/// - Ghidra: `FUN_800c9610` at `0x800C9610` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9610_FUN_800c9610.c`
/// - observed: `if (param_2 < 0) return *(undefined1 *)(*(int *)(param_1 + 0x188) +`
///   `*(int *)(param_1 + 0x194)); return *(undefined1 *)(*(int *)(param_1 + 0x188) + param_2);`
///
/// # Arguments
/// - `this`: resource-set object.
/// - `index`: entry index, negative for the cursor.
///
/// # Returns
/// The entry's flag byte.
///
/// # Side effects
/// None; reads only.
///
/// # Safety
/// The `+0x188` array must cover the selected index.
///
/// # Confidence
/// high - both branches are one load each.
pub unsafe fn lyt_base_is_anime(this: usize, index: i32) -> u8 {
    let lyt = LytBase::at(this);
    let flags = lyt.group_active() as usize;
    if index < 0 {
        read_u8(flags + lyt.current_group() as u32 as usize)
    } else {
        read_u8(flags + index as usize)
    }
}

// ---------------------------------------------------------------------------
// 0x800C9640
// ---------------------------------------------------------------------------

/// True when at least one entry of the `0x28` table is flagged.
///
/// # Original
/// - Ghidra: `FUN_800c9640` at `0x800C9640` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9640_FUN_800c9640.c`
/// - observed: `iVar1 = *(int *)(param_1 + 400); iVar2 = 0; if (0 < iVar1) do {`
///   `if (*(char *)(*(int *)(param_1 + 0x188) + iVar2) != '\0') return 1;`
///   `iVar2 = iVar2 + 1; iVar1 = iVar1 + -1; } while (iVar1 != 0); return 0;`
///
/// # Arguments
/// - `this`: resource-set object.
///
/// # Returns
/// 1 when any entry is flagged, otherwise 0.
///
/// # Side effects
/// None; reads only.
///
/// # Safety
/// The `+0x188` array must cover `+0x190` entries.
///
/// # Confidence
/// high - the countdown loop and the early return are literal.
pub unsafe fn lyt_base_is_all_anime(this: usize) -> u32 {
    let lyt = LytBase::at(this);
    let mut remaining = lyt.group_count();
    let mut index = 0i32;
    while remaining > 0 {
        if RecLytBaseIsAllAnimeGroupActive::at(lyt.group_active() as usize).unk_0_by_1(index as usize) != 0 {
            return 1;
        }
        index += 1;
        remaining -= 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800C9930
// ---------------------------------------------------------------------------

/// Finishes the resource set once the `+0x180` loads are done.
///
/// The first block walks the `0x1C` table calling `0x80163FB0`; if any call
/// returns zero the function stops and reports failure. Otherwise the table is
/// deleted with [`W59_CHANNEL_DTOR`] and its count cleared. When the `0x28`
/// table is non-empty it is deleted with [`W59_DESCRIPTOR_DTOR`], the flag
/// array is freed and the count cleared. The result is the accessor's
/// `0x80006BF0` return.
///
/// # Original
/// - Ghidra: `FUN_800c9930` at `0x800C9930` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9930_FUN_800c9930.c`
/// - observed: `iVar1 = FUN_80163fb0(*(int *)(param_1 + 0x180) + iVar3);`
///   `if (iVar1 == 0) return false;`
///   `FUN_802dcb10(*(undefined4 *)(param_1 + 0x180),FUN_800c90b0);`
///   `*(undefined4 *)(param_1 + 0x18c) = 0;`
///   `FUN_802dcb10(*(undefined4 *)(param_1 + 0x184),FUN_800c9230);`
///   `FUN_802b9290(*(undefined4 *)(param_1 + 0x188));`
///   `*(undefined4 *)(param_1 + 400) = 0;`
///   `iVar2 = FUN_80006bf0(param_1 + 0xac); return iVar2 != 0;`
///
/// # Arguments
/// - `this`: resource-set object.
///
/// # Returns
/// Non-zero when the accessor teardown reports success.
///
/// # Side effects
/// Deletes both tables and frees the flag array, then closes the accessor.
///
/// # Safety
/// `this+0xAC` must be a live accessor; the tables must be either null or the
/// arrays built by [`lyt_base_anime_res_register`]/[`lyt_base_group_register`]. After a successful call
/// the object owns no tables.
///
/// # Confidence
/// medium - the loops and both deletions are literal; `0x80163FB0` always
/// returns 1 in this image, so the documented early exit is dead in practice
/// and is kept as printed.
pub unsafe fn lyt_base_do_delete(this: usize) -> u32 {
    let lyt = LytBase::at(this);
    let count = lyt.anim_count();
    if count != 0 {
        let table = lyt.anims() as usize;
        let mut index = 0i32;
        let mut offset = 0usize;
        while index < count {
            if platform::call1(W59_RECORD_FINISH, table.wrapping_add(offset) as u32) == 0 {
                return 0;
            }
            offset += 0x1C;
            index += 1;
        }
        platform::call2(W59_ARRAY_DELETE, table as u32, W59_CHANNEL_DTOR as u32);
        lyt.set_anim_count(0);
    }
    if lyt.group_count() != 0 {
        platform::call2(
            W59_ARRAY_DELETE,
            lyt.groups(),
            W59_DESCRIPTOR_DTOR as u32,
        );
        platform::call1(W59_FREE_ALT, lyt.group_active());
        lyt.set_group_count(0);
    }
    if platform::call1(W59_ACCESSOR_DONE, lyt.accessor_addr()) != 0 {
        1
    } else {
        0
    }
}
