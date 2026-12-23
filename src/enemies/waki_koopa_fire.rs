//! `daWakiKoopaFire_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use crate::game::layouts::{DBase, DaWakiKoopaFire};

/// Class vtable installed at +0x60 by da_waki_koopa_fire_c_class_init.
const CLASS_VT: usize = 0x8081_14C8;

/// Returns the constant pointer `0x80377A04`.
///
/// `// unknown:` the record at `0x80377A04` is a `main.dol` data address; the
/// same constant is returned by [`return_data_80377a04_8074a390`], so it is probably a shared
/// name/vtable record for two registrations, but nothing in this export names
/// it.
///
/// # Original
/// - Ghidra: `FUN_8074a380` at `0x8074A380` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a380_FUN_8074a380.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is a constant.
///
/// # Confidence
/// high - the `lis`/`ori` pair returns one literal word.
pub unsafe fn return_data_80377a04_8074a380() -> usize {
    0x8037_7A04
}

/// Returns the constant pointer `0x80377A04` (twin of [`return_data_80377a04_8074a380`]).
///
/// # Original
/// - Ghidra: `FUN_8074a390` at `0x8074A390` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a390_FUN_8074a390.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is a constant.
///
/// # Confidence
/// high - byte-identical to [`return_data_80377a04_8074a380`].
pub unsafe fn return_data_80377a04_8074a390() -> usize {
    0x8037_7A04
}

/// Destroys a state object and optionally releases its storage.
///
/// Twin of [`s_f_state_virtual_id_da_waki_kokoopa_fire_destruct`] for the `0x3F8`-byte family: `0x8015F800` followed
/// by `0x802B9280` when `free` is positive.
///
/// # Original
/// - Ghidra: `FUN_8074b1f0` at `0x8074B1F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b1f0_FUN_8074b1f0.c`
///
/// # Arguments
/// * `state` - state object pointer, possibly null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_waki_koopa_fire_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Walks up to five `+0x30` links until a child's virtual `+0xC` is non-zero.
///
/// Each level tests `child = *(node + 0x30)` through the child's vtable slot
/// `+0xC`; the non-zero result stops the walk and returns the *parent* node. If
/// all five links test zero, the function recurses on the sixth link.
///
/// # Original
/// - Ghidra: `FUN_8074b390` at `0x8074B390` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b390_FUN_8074b390.c`
///
/// # Arguments
/// * `object` - the starting node.
///
/// # Returns
/// The last node whose child failed the vtable test, or the recursive result
/// of the sixth link.
///
/// # Side effects
/// Up to five virtual calls and one tail-recursive call.
///
/// # Safety
/// Every `+0x30` link must be null or a live object whose vtable has a valid
/// `+0xC` entry.
///
/// # Confidence
/// medium - the five unrolled levels are literal; the virtual call is printed
/// with no arguments in the export, so `this = child` is reconstructed from the
/// vtable it is read from, and the slot's meaning (a "has ended"/"is empty"
/// predicate) is inferred from its use as a stop test.
pub unsafe fn s_f_state_virtual_id_da_waki_koopa_fire_super_id(object: usize) -> usize {
    let mut node = object;
    for _ in 0..5 {
        let child = ptr_at(node + 0x30);
        if vmethod0(child, 0xC) != 0 {
            return node;
        }
        node = child;
    }

    platform::in_frame(crate::platform::rel(0x8074_B390u32), || s_f_state_virtual_id_da_waki_koopa_fire_super_id(ptr_at(node + 0x30)))
}

/// Compares a class name after the last colon of both strings.
///
/// The incoming name is advanced past its first `':'` with `0x802E1C40`; the
/// object's class name is fetched through vtable slot `+0x20`, advanced past
/// *its* colon the same way, and the two tails are compared with
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_8074b470` at `0x8074B470` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b470_FUN_8074b470.c`
///
/// # Arguments
/// * `object` - the object whose class name is queried.
/// * `name` - the name to compare, e.g. `Namespace:Name`.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// One virtual call and three string calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the object live.
///
/// # Confidence
/// medium - the call order and the two `':'` scans are literal; `0x802E1C40`
/// is inferred to be `strchr` and `0x802E1AB4` `strcmp` from their use, without
/// symbols in the REL.
pub unsafe fn s_f_state_id_da_waki_koopa_fire_is_same_name(object: usize, name: usize) -> bool {
    let mut name = name;
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    if colon != 0 {
        name = colon + 1;
    }

    let class_name = vmethod0(object, 0x20) as usize;
    let class_colon = abi_call2!(0x802E_1C40, class_name, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, class_colon + 1, name) == 0
}

/// Allocates and constructs the `0x4A8`-byte object.
///
/// # Original
/// - Ghidra: `FUN_8074a330` at `0x8074A330` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a330_FUN_8074a330.c`
///
/// # Arguments
/// None; the size `0x4A8` is the literal `li r3,0x4A8`.
///
/// # Returns
/// The new object, or null when the allocator fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0` and overwrites the class vtable at
/// `+0x60` with `0x808114C8`.
///
/// # Safety
/// The heap must be initialised; `0x801628C0` is the size-taking allocator
/// (`work/ghidra/main-gb/export/801628c0_FUN_801628c0.c`) and `0x80066FC0` the
/// base-actor constructor.
///
/// # Confidence
/// medium - the allocation size, the constructor call (entered with the new
/// pointer still in `r3`) and the vtable store are literal; the callee roles
/// are `// inferred:` from their exports.
pub unsafe fn da_waki_koopa_fire_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4A8u32) as usize;
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        object_fbase.set_unk_60(crate::platform::rel(CLASS_VT as u32));
    }
    object
}

/// Twin of [`s_f_state_virtual_id_da_waki_parabom_destruct`] with a second, redundant null test.
///
/// # Original
/// - Ghidra: `FUN_8074b250` at `0x8074B250` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b250_FUN_8074b250.c`
///
/// # Arguments
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Safety
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Confidence
/// high - identical to [`s_f_state_virtual_id_da_waki_parabom_destruct`] plus a second `beq` on the same `cr0`
/// at `0x8074B274`, which can never be taken.
pub unsafe fn s_f_state_virtual_id_da_waki_koopa_fire_destruct_8074b250(state: usize, free: i32) -> usize {
    if state != 0 {
        // observed: the duplicate `beq` at `0x8074B274` tests `cr0` again.
        if state != 0 {
            abi_call2!(0x8015_F800, state, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Tests a point against the trigger rectangle at `+0x3D4..+0x3E4` when the
/// actor's `+0x4` kind field says `1`.
///
/// # Original
/// - Ghidra: `FUN_8074a4f0` at `0x8074A4F0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a4f0_FUN_8074a4f0.c`
///
/// # Arguments
/// * `x` - world x coordinate (`f1` at entry).
/// * `y` - world y coordinate (`f2` at entry).
/// * `this` - owning actor; kind word `+0x4`, rectangle `+0x3D4`/`+0x3DC`
///   (left/width) and `+0x3D8`/`+0x3E0` (top/height).
///
/// # Returns
/// `1` when `(x, y)` is inside the rectangle, `0` otherwise.
///
/// # Side effects
/// One `0x8005FEF0` query.
///
/// # Safety
/// `this` must be live and the rectangle readable.
///
/// # Confidence
/// high - the four compare/branch folds in the raw words are
/// `left <= x`, `x < left + width + shift`, `y < top` and
/// `top - height <= y`; `0x807CE598 = 0.0`, `0x807CE5E4 = 160.0` and the
/// `+0x4 & 0xF == 1` guard are literal. The twin `para_bomb_spawner_is_any_player_in_rect_8074b770` uses the same
/// rectangle shape. The dead `lfs`/`stfs` spill block at `0x8074A524..0x8074A55C`
/// (globals `0x80429E00+0x38..0x44`) is compiler residue and is omitted.
pub unsafe fn waki_koopa_fire_point_in_trigger_8074a4f0(x: f32, y: f32, this: usize) -> u32 {
    let kfire = DaWakiKoopaFire::at(this);
    // observed: the query is issued before the guard, with `r3 = this`.
    let players = call0_ret(0x8005_FEF0);
    if (kfire.unk_4() & 0xF) != 1 {
        return 0;
    }

    let shift = if players > 1 {
        -platform::read_f32(crate::platform::rel(0x807C_E5E4))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_E598))
    };
    let left = kfire.rect_left();
    let width = kfire.rect_width();
    let top = kfire.rect_top();
    let height = kfire.rect_height();

    if left <= x && x < (left + width) + shift && y < top && (top - height) <= y {
        1
    } else {
        0
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074b530` at `0x8074B530` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b530_FUN_8074b530.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074b530` at `0x8074B530` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b530_FUN_8074b530.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn s_f_state_id_da_waki_koopa_fire_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074b560` at `0x8074B560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b560_FUN_8074b560.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074b560` at `0x8074B560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b560_FUN_8074b560.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn s_f_state_id_da_waki_koopa_fire_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
