//! `dEffActorMng_c`: 9 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DEffActorMng, MVec3, SBlockFragAnimSetS, SStageBlockListNodeS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80092310
// ---------------------------------------------------------------------------

/// Releases a block variant and clears the global block root.
///
/// # Original
/// - Ghidra: `FUN_80092310` at `0x80092310` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092310_FUN_80092310.c`
/// - observed: if `this != 0`, calls `0x80092570()`, writes `0` to
///   `r13-0x5798`, and deletes `this` when `size > 0`.
///
/// # Arguments
/// - `this`: object to release.
/// - `size`: positive releases the storage.
///
/// # Returns
/// `this`.
///
/// # Safety
/// The global block list must be well formed.
///
/// # Confidence
/// high - four literal effects.
pub unsafe fn stage_block_list_release(this: usize, size: i32) -> usize {
    if this != 0 {
        stage_block_list_destroy_all();
        write_u32(W23_G_STAGE_BLOCK_ROOT, 0);
        if size > 0 {
            platform::call1(DELETE_ONE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80092480
// ---------------------------------------------------------------------------

/// Activates every idle entry of the global block list.
///
/// # Original
/// - Ghidra: `FUN_80092480` at `0x80092480` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092480_FUN_80092480.c`
/// - observed: walks `*(r13-0x5790)` through the `+4` link, takes the object
///   from `node+8`, and calls virtual slot `+0x14` when the object's `+0x50`
///   word is zero.
///
/// # Side effects
/// Calls one virtual method per idle block.
///
/// # Safety
/// The intrusive list must be well formed and every object's vtable callable.
///
/// # Confidence
/// medium - the list layout is observed; the virtual slot's role is inferred
/// from the matching destroy walker.
pub unsafe fn stage_block_list_activate() {
    let mut node = read_u32(STAGE_BLOCK_LIST) as usize;
    while node != 0 {
        let next = SStageBlockListNodeS::at(node as usize).next() as usize;
        let object = SStageBlockListNodeS::at(node as usize).object() as usize;
        if DEffActorMng::at(object as usize).unk_50() == 0 {
            call_vtable_slot1(object, 0x14);
        }
        node = next;
    }
}

// ---------------------------------------------------------------------------
// 0x800924E0
// ---------------------------------------------------------------------------

/// Releases every active entry of the global block list.
///
/// # Original
/// - Ghidra: `FUN_800924e0` at `0x800924E0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800924e0_FUN_800924e0.c`
/// - observed: walks the same list; for an object whose `+0x50` word is
///   non-zero, calls virtual `+0x18`, then virtual `+0x08(this, 1)` when the
///   object is non-null.
///
/// # Side effects
/// Calls two virtual methods per active block.
///
/// # Safety
/// The intrusive list must be well formed and every object's vtable callable.
///
/// # Confidence
/// medium - the list layout and both slots are observed; their roles are
/// inferred from the destroy sequence.
pub unsafe fn stage_block_list_destroy_active() {
    let mut node = read_u32(STAGE_BLOCK_LIST) as usize;
    while node != 0 {
        let object = SStageBlockListNodeS::at(node as usize).object() as usize;
        node = SStageBlockListNodeS::at(node as usize).next() as usize;
        if DEffActorMng::at(object as usize).unk_50() != 0 {
            call_vtable_slot1(object, 0x18);
            if object != 0 {
                call_vtable_slot2(object, 8, 1);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80092570
// ---------------------------------------------------------------------------

/// Releases every entry of the global block list.
///
/// # Original
/// - Ghidra: `FUN_80092570` at `0x80092570` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092570_FUN_80092570.c`
/// - observed: calls virtual `+0x18` on every object in the list, then virtual
///   `+0x08(this, 1)` when the object is non-null (the `+0x50` predicate is not
///   tested here, unlike `0x800924E0`).
///
/// # Side effects
/// Calls two virtual methods per block.
///
/// # Safety
/// The intrusive list must be well formed and every object's vtable callable.
///
/// # Confidence
/// high - both slots and the missing predicate are literal.
pub unsafe fn stage_block_list_destroy_all() {
    let mut node = read_u32(STAGE_BLOCK_LIST) as usize;
    while node != 0 {
        let object = SStageBlockListNodeS::at(node as usize).object() as usize;
        node = SStageBlockListNodeS::at(node as usize).next() as usize;
        call_vtable_slot1(object, 0x18);
        if object != 0 {
            call_vtable_slot2(object, 8, 1);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80092720
// ---------------------------------------------------------------------------

/// Spawns the short (0x128-byte) block variant at a position.
///
/// # Original
/// - Ghidra: `FUN_80092720` at `0x80092720` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092720_FUN_80092720.c`
/// - observed: allocates 0x128 bytes, installs `&DAT_8031133C`, writes the
///   list node at `+0x54`, appends it to `r13-0x5790`, installs `0x803114A8`,
///   initialises `+0x60`, and builds three four-element 0xC-byte arrays at
///   `+0x80`, `+0xB0`, `+0xE0`.
///
/// # Arguments
/// - `this`: first incoming word, forwarded unused to the insert helper.
/// - `position`: address of three position words.
/// - `param_3`: stored at `+0x44` by [`stage_block_insert`].
/// - `param_4`: stored at `+0x4C` by [`stage_block_insert`].
///
/// # Returns
/// `1` when the insert helper ran (it always returns `1`).
///
/// # Safety
/// Allocation must succeed or the insert helper will dereference null, exactly
/// as the original does.
///
/// # Confidence
/// high - the constructor sequence and all array sizes are literal.
pub unsafe fn stage_block_spawn_short(
    this: u32,
    position: usize,
    param_3: u32,
    param_4: u8,) -> u32 {
    let object = platform::call1(NEW_DEFAULT, 0x128) as usize;
    if object != 0 {
        DEffActorMng::at(object).set_unk_0(STAGE_BLOCK_VTABLE as u32);
        DEffActorMng::at(object as usize).set_unk_54(0);
        DEffActorMng::at(object as usize).set_unk_58(0);
        DEffActorMng::at(object as usize).set_unk_5c(object as u32);
        DEffActorMng::at(object as usize).set_unk_50(0);
        platform::call2(LIST_APPEND, STAGE_BLOCK_LIST as u32, (object + DEffActorMng::OFFSET_UNK_54) as u32);
        DEffActorMng::at(object).set_unk_0(W29_VTABLE_SHORT as u32);
        platform::call1(CAMERA_BASE_CONSTRUCT, (object + DEffActorMng::OFFSET_UNK_60) as u32);
        DEffActorMng::at(object as usize).set_unk_7c(0);
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_80) as u32,
            W29_ELEM_CTOR_A as u32,
            W29_ELEM_DTOR_A as u32,
            0x0C,
            4,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_B0) as u32,
            W29_ELEM_CTOR_D as u32,
            STAGE_BLOCK_DTOR_0 as u32,
            0x0C,
            4,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_E0) as u32,
            W29_ELEM_CTOR_D as u32,
            STAGE_BLOCK_DTOR_0 as u32,
            0x0C,
            4,
        );
    }
    let inserted = stage_block_insert(this, object, position, param_3, param_4);
    (inserted != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x80092830
// ---------------------------------------------------------------------------

/// Spawns the long (0x2DC-byte) block variant at a position.
///
/// # Original
/// - Ghidra: `FUN_80092830` at `0x80092830` (312 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092830_FUN_80092830.c`
/// - observed: allocates 0x2DC bytes, installs `&DAT_8031133C` and the list
///   node, appends it, installs `0x80311320`, initialises `+0x60`, and builds
///   arrays of 0x40, 0x2C, 0x1C and 0xC elements at `+0x80`, `+0x180`,
///   `+0x230` and `+0x2A0`. The insert selector is `param_3 << 8`.
///
/// # Arguments
/// - `this`: first incoming word, forwarded unused.
/// - `position`: address of three position words.
/// - `param_3`: shifted left by eight and stored at `+0x44`.
/// - `param_4`: stored at `+0x4C`.
///
/// # Returns
/// `1` when the insert helper ran.
///
/// # Safety
/// Allocation must succeed or the insert helper will dereference null.
///
/// # Confidence
/// high - all array counts and the shifted selector are literal.
pub unsafe fn stage_block_spawn_long(
    this: u32,
    position: usize,
    param_3: i32,
    param_4: u8,) -> u32 {
    let object = platform::call1(NEW_DEFAULT, 0x2DC) as usize;
    if object != 0 {
        DEffActorMng::at(object).set_unk_0(STAGE_BLOCK_VTABLE as u32);
        DEffActorMng::at(object as usize).set_unk_54(0);
        DEffActorMng::at(object as usize).set_unk_58(0);
        DEffActorMng::at(object as usize).set_unk_5c(object as u32);
        DEffActorMng::at(object as usize).set_unk_50(0);
        platform::call2(LIST_APPEND, STAGE_BLOCK_LIST as u32, (object + DEffActorMng::OFFSET_UNK_54) as u32);
        DEffActorMng::at(object).set_unk_0(W29_VTABLE_LONG as u32);
        platform::call1(CAMERA_BASE_CONSTRUCT, (object + DEffActorMng::OFFSET_UNK_60) as u32);
        DEffActorMng::at(object as usize).set_unk_7c(0);
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_80) as u32,
            W29_ELEM_CTOR_B as u32,
            STAGE_BLOCK_DTOR_3 as u32,
            0x40,
            4,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_180) as u32,
            W29_ELEM_CTOR_2 as u32,
            STAGE_BLOCK_DTOR_2 as u32,
            0x2C,
            4,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_230) as u32,
            W29_ELEM_CTOR_C as u32,
            W29_ELEM_DTOR_C as u32,
            0x1C,
            4,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_2A0) as u32,
            W29_ELEM_CTOR_D as u32,
            STAGE_BLOCK_DTOR_0 as u32,
            0x0C,
            4,
        );
    }
    let inserted = stage_block_insert(
        this,
        object,
        position,
        (param_3 as u32).wrapping_shl(8),
        param_4,
    );
    (inserted != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x800929F0
// ---------------------------------------------------------------------------

/// Spawns the motion block variant with a three-float offset.
///
/// # Original
/// - Ghidra: `FUN_800929f0` at `0x800929F0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800929f0_FUN_800929f0.c`
/// - observed: allocates 0x17C bytes, installs the shared block vtable and list
///   node, appends it, installs `0x803115E8`, constructs the `+0x68`
///   subobject and installs `&DAT_80308A80`. The three words from `param_5`
///   are copied to `+0x28..+0x30` outside the allocation check, exactly as the
///   original does.
///
/// # Arguments
/// - `this`: forwarded unused.
/// - `position`: address of three position words.
/// - `param_3`: stored at `+0x44`.
/// - `param_4`: stored at `+0x4C`.
/// - `motion`: address of three words copied to `+0x28`.
///
/// # Returns
/// `1` when the insert helper ran.
///
/// # Safety
/// Allocation must succeed; the original writes through the result even when
/// it is null.
///
/// # Confidence
/// medium - the allocation sequence is literal; the three copied words have an
/// unknown meaning.
pub unsafe fn stage_block_spawn_motion(
    this: u32,
    position: usize,
    param_3: u32,
    param_4: u8,
    motion: usize,) -> u32 {
    let object = platform::call1(NEW_DEFAULT, 0x17C) as usize;
    if object != 0 {
        DEffActorMng::at(object).set_unk_0(STAGE_BLOCK_VTABLE as u32);
        DEffActorMng::at(object as usize).set_unk_54(0);
        DEffActorMng::at(object as usize).set_unk_58(0);
        DEffActorMng::at(object as usize).set_unk_5c(object as u32);
        DEffActorMng::at(object as usize).set_unk_50(0);
        platform::call2(LIST_APPEND, STAGE_BLOCK_LIST as u32, (object + DEffActorMng::OFFSET_UNK_54) as u32);
        DEffActorMng::at(object).set_unk_0(W29_VTABLE_MOTION as u32);
        platform::call1(W29_SUBOBJECT_CTOR, (object + DEffActorMng::OFFSET_UNK_68) as u32);
        DEffActorMng::at(object as usize).set_unk_68(W29_VTABLE_SUBOBJECT as u32);
    }
    DEffActorMng::at(object as usize).set_unk_28(crate::game::layouts::RecStageBlockSpawnMotionMotion::at(motion as usize).x());
    DEffActorMng::at(object as usize).set_unk_2c(crate::game::layouts::RecStageBlockSpawnMotionMotion::at(motion as usize).y());
    DEffActorMng::at(object as usize).set_unk_30(crate::game::layouts::RecStageBlockSpawnMotionMotion::at(motion as usize).z());
    let inserted = stage_block_insert(this, object, position, param_3, param_4);
    (inserted != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x80092AD0
// ---------------------------------------------------------------------------

/// Spawns the six-segment block variant at a position.
///
/// # Original
/// - Ghidra: `FUN_80092ad0` at `0x80092AD0` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092ad0_FUN_80092ad0.c`
/// - observed: allocates 0x17C bytes, installs the shared block vtable and list
///   node, appends it, installs `0x80311514`, initialises `+0x60`, and builds
///   three six-element 0xC-byte arrays at `+0x80`, `+0xC8`, `+0x110`.
///
/// # Arguments
/// - `this`: forwarded unused.
/// - `position`: address of three position words.
/// - `param_3`: stored at `+0x44`.
/// - `param_4`: stored at `+0x4C`.
///
/// # Returns
/// `1` when the insert helper ran.
///
/// # Safety
/// Allocation must succeed or the insert helper will dereference null.
///
/// # Confidence
/// high - the three array counts and the constructor sequence are literal.
pub unsafe fn stage_block_spawn_six(
    this: u32,
    position: usize,
    param_3: u32,
    param_4: u8,) -> u32 {
    let object = platform::call1(NEW_DEFAULT, 0x17C) as usize;
    if object != 0 {
        DEffActorMng::at(object).set_unk_0(STAGE_BLOCK_VTABLE as u32);
        DEffActorMng::at(object as usize).set_unk_54(0);
        DEffActorMng::at(object as usize).set_unk_58(0);
        DEffActorMng::at(object as usize).set_unk_5c(object as u32);
        DEffActorMng::at(object as usize).set_unk_50(0);
        platform::call2(LIST_APPEND, STAGE_BLOCK_LIST as u32, (object + DEffActorMng::OFFSET_UNK_54) as u32);
        DEffActorMng::at(object).set_unk_0(W29_VTABLE_SIX as u32);
        platform::call1(CAMERA_BASE_CONSTRUCT, (object + DEffActorMng::OFFSET_UNK_60) as u32);
        DEffActorMng::at(object as usize).set_unk_7c(0);
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_80) as u32,
            W29_ELEM_CTOR_A as u32,
            W29_ELEM_DTOR_A as u32,
            0x0C,
            6,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_C8) as u32,
            W29_ELEM_CTOR_D as u32,
            STAGE_BLOCK_DTOR_0 as u32,
            0x0C,
            6,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (object + DEffActorMng::OFFSET_UNK_110) as u32,
            W29_ELEM_CTOR_D as u32,
            STAGE_BLOCK_DTOR_0 as u32,
            0x0C,
            6,
        );
    }
    let inserted = stage_block_insert(this, object, position, param_3, param_4);
    (inserted != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x800925F0
// ---------------------------------------------------------------------------

/// Allocates and registers one stage-effect animation set.
///
/// The 0x18C-byte object starts as `&DAT_8031133C`, gets an intrusive list link
/// at `+0x54` appended to the `r13-0x5790` list, is re-tagged with
/// `&DAT_80311368`, and then receives three counted arrays: `0x24` words at
/// `+0x60`, `0x1C` words at `+0xF0` and `8` words at `+0x16C`. The object is
/// handed to `0x80092370` together with the owner, the id and the mode byte,
/// and the call's truth value is returned.
///
/// # Original
/// - Ghidra: `FUN_800925f0` at `0x800925F0` (268 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800925f0_FUN_800925f0.c`
/// - observed: `FUN_802b9210(0x18c)`, the `puVar1[0x14..0x17]` words,
///   `FUN_80160fe0(r13 - 0x5790, puVar1 + 0x15)`, the two vtable stores, the
///   three `FUN_802dc9a0` array builds and
///   `FUN_80092370(high, puVar1, low, param_3, param_4)`.
/// - the save helper returns the entry register pair, so `owner` is the first
///   argument of `0x80092370` and `key` is its third: the call is
///   `(owner, set, key, id, mode)`, with `mode` sign-extended (`extsb r7,r30`).
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the modelled
///   `_restgpr_27` epilogue call (`0x802DCDC0`).
///   `owner` is the incoming `r3` and `key` the incoming `r4`.
///
/// # Arguments
/// - `owner`: value the caller keeps in `r3`; first word of the register pair.
/// - `key`: pointer the caller passes in `r4` (the `&local_20` record of
///   `0x80088030`).
/// - `id`: effect id.
/// - `mode`: caller's mode byte.
///
/// # Returns
/// `true` when `0x80092370` returned non-zero.
///
/// # Side effects
/// Allocates 0x18C bytes, builds three counted arrays and links the object into
/// the `0x80429EF0` list.
///
/// # Safety
/// `key` must be readable for as long as the list holds the object; the
/// allocator must return a writable 0x18C-byte block.
///
/// # Confidence
/// medium - every offset, vtable and array count is literal; the argument order
/// of `0x80092370` is reconstructed from the packed register pair and is
/// spelled out above.
pub unsafe fn d_eff_actor_mng_create_block_frag_eff(owner: usize, key: usize, id: u32, mode: u8) -> bool {
    // observed: `uVar3 = FUN_802dcd74();` was the register-save entry helper;
    // `owner`/`key` are its incoming `r3`/`r4` pair.
    let set = platform::call1(NEW_DEFAULT, 0x18C) as usize;
    if set != 0 {
        SBlockFragAnimSetS::at(set).set_unk_0(W105_VTABLE_ANM_BASE as u32);
        SBlockFragAnimSetS::at(set as usize).set_unk_50(0);
        SBlockFragAnimSetS::at(set as usize).set_unk_54(0);
        SBlockFragAnimSetS::at(set as usize).set_unk_58(0);
        SBlockFragAnimSetS::at(set as usize).set_unk_5c(set as u32);
        platform::call2(LIST_APPEND, W105_LIST_5790 as u32, (set + SBlockFragAnimSetS::OFFSET_UNK_54) as u32);
        SBlockFragAnimSetS::at(set).set_unk_0(W105_VTABLE_ANM_SET as u32);
        platform::call5(
            W29_ARRAY_BUILD,
            (set + SBlockFragAnimSetS::OFFSET_UNK_60) as u32,
            W105_ELEM_CTOR_A as u32,
            W105_ELEM_DTOR_A as u32,
            0x24,
            4,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (set + SBlockFragAnimSetS::OFFSET_UNK_F0) as u32,
            W105_ELEM_CTOR_B as u32,
            W105_ELEM_DTOR_B as u32,
            0x1C,
            4,
        );
        platform::call5(
            W29_ARRAY_BUILD,
            (set + SBlockFragAnimSetS::OFFSET_UNK_16C) as u32,
            W105_ELEM_CTOR_C as u32,
            W105_ELEM_DTOR_C as u32,
            8,
            4,
        );
    }
    let result = platform::call5(
        0x8009_2370,
        owner as u32,
        set as u32,
        key as u32,
        id,
        (mode as i8 as i32) as u32,
    );
    result != 0
}
