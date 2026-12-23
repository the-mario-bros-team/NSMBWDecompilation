//! `dWmSeManager_c`: the world-map sound manager, 16 functions.
//!
//! Start at [`se_param_t_dtor`] (its first function). The fields are typed by the
//! [`DWmSeManager`] view of guest memory
//! (`layouts/worldmap/dWmSeManager_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::RecWmEffectRecordPlayPositionBase;
use crate::game::layouts::RecWmEffectRecordPlayBase;
use crate::game::layouts::RecWmEffectManagerDestroyManager;
use crate::game::layouts::{DWmSeManager, RecWmEffectPoolFindFreeCursor, RecWmEffectPoolInitManager, RecWmEffectRecordDispatchObject, RecWmEffectRecordDispatchRecord, RecWmEffectRecordPlayObject, RecWmEffectRecordPlayPositionObject, RetFun802b9210};


/// Runs the teardown/free call for `base` when both it and the count are
/// positive.
///
/// `// unknown:` Ghidra shows `FUN_802B9280()` with no arguments. The sibling
/// destructor [`effect_param_t_dtor`] calls `FUN_802B9280(param_1)`, so the object
/// pointer is the probable `r3` value, but this body does not prove it. The
/// translation preserves the evidence call0.
///
/// # Original
/// - Ghidra: `FUN_80103ED0` at `0x80103ED0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103ed0_FUN_80103ed0.c`
///
/// # Arguments
/// - `base`: object address, or 0.
/// - `count`: only a strictly positive value triggers the free call.
///
/// # Returns
/// `base`, unchanged.
///
/// # Side effects
/// May call `0x802B9280`.
///
/// # Safety
/// `base` must be an object `0x802B9280` can free.
///
/// # Confidence
/// high - control flow is clear and `r3` is `base` at the call.
pub unsafe fn se_param_t_dtor(base: usize, count: i32) -> usize {
    if base != 0 && count > 0 {
        // observed 0x80103EF4: `r3` is still `base` (the delete takes it).
        platform::call1(FUN_802B9280, base as u32);
    }
    base
}

/// Releases the global Wm effect manager and its eight child objects.
///
/// The manager pointer lives at `r13 - 0x5404`. The function releases the four
/// children at `+0x10..+0x1C`, then `+0x20`, then `+0x04`, `+0x08`, `+0x0C`,
/// and finally the manager itself. Every release calls vtable slot `+0x08`
/// with argument `1`. The global pointer is cleared last.
///
/// # Original
/// - Ghidra: `FUN_80103F10` at `0x80103F10` (316 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103f10_FUN_80103f10.c`
///
/// # Arguments
/// None; the manager comes from the SDA pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls up to nine virtual destructors and clears `0x8042A27C`.
///
/// # Safety
/// The manager pointer must be null or a live object; each non-null child must
/// be a live object with a valid vtable.
///
/// # Confidence
/// high - the order and vtable slot are explicit.
pub unsafe fn wm_effect_manager_destroy() {
    let manager = platform::read_u32(EFFECT_MANAGER_PTR) as usize;
    // inferred: the original assumes a live manager; the guard keeps the host
    // reconstruction from dereferencing zero when the teardown is called twice.
    if manager == 0 {
        return;
    }
    for offset in [0x10usize, 0x14, 0x18, 0x1C] {
        let child = WmWordCell::at(manager + RecWmEffectManagerDestroyManager::OFFSET_UNK_0 + offset).value() as usize;
        if child != 0 {
            let _ = vcall1(child, 0x08, 1);
        }
    }
    for offset in [0x20usize, 0x04, 0x08, 0x0C] {
        let child = WmWordCell::at(manager + RecWmEffectManagerDestroyManager::OFFSET_UNK_0 + offset).value() as usize;
        if child != 0 {
            let _ = vcall1(child, 0x08, 1);
        }
    }
    let _ = vcall1(manager, 0x08, 1);
    platform::write_u32(EFFECT_MANAGER_PTR, 0);
}

/// Runs the effect-slot destructor and optionally frees the base.
///
/// Calls `0x802DCA98(base + 0x24, 0x80103ED0, 0x34, 0x1E)`, which walks
/// `0x1E` objects of `0x34` bytes and invokes [`se_param_t_dtor`] on each. When
/// `free_base > 0` it then calls `0x802B9280(base)`. Returns `base` unchanged.
///
/// # Original
/// - Ghidra: `FUN_801040D0` at `0x801040D0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801040d0_FUN_801040d0.c`
///
/// # Arguments
/// * `base` - slot base, or `0`.
/// * `free_base` - only a strictly positive value frees `base`.
///
/// # Returns
/// `base`.
///
/// # Side effects
/// Calls the destructor walk and possibly `0x802B9280`.
///
/// # Safety
/// When `base != 0`, `base + 0x24` must be a valid `0x1E * 0x34`-byte region.
///
/// # Confidence
/// high - the walk constants and free condition are explicit.
pub unsafe fn wm_effect_slot_release(base: usize, free_base: i32) -> usize {
    if base != 0 {
        platform::call4(
            FUN_802DCA98,
            (base + 0x24) as u32,
            FUN_80103ED0 as u32,
            0x34,
            0x1E,
        );
        if free_base > 0 {
            platform::call1(FUN_802B9280, base as u32);
        }
    }
    base
}

/// Initialises the `0x1E`-entry small effect pool and its render children.
///
/// The first loop runs ten times and writes three entries per iteration
/// (`group + 0x24`, `+0x58`, `+0x8C`, then `group += 0x9C`), i.e. 30 entries of
/// stride `0x34`. It then allocates:
///
/// * four `0xB8` objects stored at `base + 0x10 .. +0x1C`, each tagged with
///   [`wm_effect_slot_index`] at `+0xAC`;
/// * one more `0xB8` object stored at `base + 0x20`, tagged with index `0`;
/// * one `0xAC` object at `base + 0x04`;
/// * two `0x17C` objects at `base + 0x08` and `base + 0x0C`.
///
/// Each object is first initialised by `0x80197300(object, class, manager_word)`
/// with the manager at [`EFFECT_RENDER_MANAGER`], then its vtable and fields
/// are overwritten in the order shown in the evidence.
///
/// # Original
/// - Ghidra: `FUN_80104140` at `0x80104140` (1,108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80104140_FUN_80104140.c`
///
/// # Arguments
/// * `base` - pool object. Its first `0x24` bytes are the pool header.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 30 entries, allocates six objects, writes five pool pointers and the
/// `+0xAC` slot field of each `0xB8` object.
///
/// # Safety
/// `base` must be writable for `0x24 + 0x1E * 0x34` bytes and the allocator
/// `0x802B9210` must return writable blocks of the requested sizes.
///
/// # Confidence
/// high - every store, allocation size and call order is explicit. The roles
/// of the six child objects are `// inferred:` from their vtable slots only.
pub unsafe fn wm_effect_pool_init(base: usize) {
    let sounds = DWmSeManager::at(base);
    let mut group = base;
    let mut remaining = 10;
    loop {
        init_effect_pool_entry(group + 0x24);
        init_effect_pool_entry(group + 0x58);
        init_effect_pool_entry(group + 0x8C);
        group += 0x9C;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    // observed: the original loads the two scale words with `lfs`; they are
    // copied as raw 32-bit words here because the first is not a normal float.
    let scale_x = platform::read_u32(R2_5E90_WORD);
    let scale_w = platform::read_u32(R2_5E8C_ZERO);
    let manager = platform::read_u32(EFFECT_RENDER_MANAGER) as usize;
    let manager_word = RecWmEffectPoolInitManager::at(manager).unk_5bc();
    let mut i = 0usize;
    let mut slot_ptr = base + 0x10;
    while (i as i32) < 4 {
        let obj = platform::call1(FUN_802B9210, 0xB8) as usize;
        let obj_obj = RetFun802b9210::at(obj);
        if obj != 0 {
            platform::call3(FUN_80197300, obj as u32, 0, manager_word);
            platform::write_u32(obj, 0x8030_8A40);
            obj_obj.set_unk_64(scale_x);
            obj_obj.set_unk_68(0);
            obj_obj.set_unk_6c(scale_x);
            obj_obj.set_unk_70(scale_w);
            platform::call5(FUN_802DC9A0, (obj + 0x74) as u32, FUN_80046470 as u32, FUN_80046490 as u32, 8, 6);
            platform::call3(FUN_80275570, obj as u32, 0, 4);
            obj_obj.set_unk_54(6);
            obj_obj.set_unk_58(1);
            obj_obj.set_unk_ac(5);
            obj_obj.set_unk_b0(6);
            obj_obj.set_unk_b4(0);
            platform::write_u32(obj, 0x8032_1B70);
        }
        platform::write_u32(slot_ptr, obj as u32);
        let index = wm_effect_slot_index(base, i as u32);
        obj_obj.set_unk_ac(index);
        i += 1;
        slot_ptr += 4;
    }
    let shared = platform::call1(FUN_802B9210, 0xB8) as usize;
    let shared_obj = RetFun802b9210::at(shared);
    if shared != 0 {
        platform::call3(FUN_80197300, shared as u32, 0, manager_word);
        platform::write_u32(shared, 0x8030_8A40);
        shared_obj.set_unk_64(scale_x);
        shared_obj.set_unk_68(0);
        shared_obj.set_unk_6c(scale_x);
        shared_obj.set_unk_70(scale_w);
        platform::call5(FUN_802DC9A0, (shared + 0x74) as u32, FUN_80046470 as u32, FUN_80046490 as u32, 8, 6);
        platform::call3(FUN_80275570, shared as u32, 0, 4);
        shared_obj.set_unk_54(6);
        shared_obj.set_unk_58(1);
        shared_obj.set_unk_ac(5);
        shared_obj.set_unk_b0(6);
        shared_obj.set_unk_b4(0);
        platform::write_u32(shared, 0x8032_1B70);
    }
    sounds.set_unk_20(shared as u32);
    let shared_index = wm_effect_slot_index(base, 0);
    shared_obj.set_unk_ac(shared_index);
    let aux = platform::call1(FUN_802B9210, 0xAC) as usize;
    let aux_obj = RetFun802b9210::at(aux);
    if aux != 0 {
        platform::call3(FUN_80197300, aux as u32, 0, manager_word);
        platform::write_u32(aux, 0x8030_8A40);
        aux_obj.set_unk_64(scale_x);
        aux_obj.set_unk_68(0);
        aux_obj.set_unk_6c(scale_x);
        aux_obj.set_unk_70(scale_w);
        platform::call5(FUN_802DC9A0, (aux + 0x74) as u32, FUN_80046470 as u32, FUN_80046490 as u32, 8, 6);
        platform::call3(FUN_80275570, aux as u32, 0, 4);
        aux_obj.set_unk_54(6);
        aux_obj.set_unk_58(1);
        platform::write_u32(aux, 0x8032_E038);
    }
    sounds.set_unk_4(aux as u32);
    let mut k = 0usize;
    let mut dst = base + 0x08;
    while k < 2 {
        let obj = platform::call1(FUN_802B9210, 0x17C) as usize;
        let obj_obj2 = RetFun802b9210::at(obj);
        if obj != 0 {
            platform::call3(FUN_80197300, obj as u32, 1, manager_word);
            platform::write_u32(obj, 0x8030_F154);
            platform::call5(FUN_802DC9A0, (obj + 0x64) as u32, FUN_800699D0 as u32, FUN_80069A00 as u32, 0x14, 0x0E);
            platform::call3(FUN_80275570, obj as u32, 0, 0x0C);
            obj_obj2.set_unk_54(0x0E);
            obj_obj2.set_unk_58(1);
            platform::write_u32(
                obj,
                if k == 0 { 0x8032_E000 } else { 0x8032_E078 },
            );
        }
        platform::write_u32(dst, obj as u32);
        k += 1;
        dst += 4;
    }
}

/// Clears the active byte of one small effect-pool entry.
///
/// The byte is `base + index * 0x34 + 0x50`. This is the pool that
/// [`wm_effect_pool_init`] fills; it is unrelated to the `0x150`-byte pool's
/// [`d_wm_effect_manager_end_effect`].
///
/// # Original
/// - Ghidra: `FUN_801055D0` at `0x801055D0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801055d0_FUN_801055d0.c`
///
/// # Arguments
/// * `base` - first pool entry base (the pointer the allocators receive).
/// * `index` - signed entry index; no bounds check.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one zero byte.
///
/// # Safety
/// The computed address must be writable.
///
/// # Confidence
/// high - single store with an explicit offset.
pub unsafe fn wm_effect_pool_release(base: usize, index: i32) {
    let addr = (base as isize
        + (index as isize) * EFFECT_POOL_STRIDE as isize
        + EFFECT_POOL_ACTIVE as isize) as usize;
    platform::write_u8(addr, 0);
}

/// Finds the first free entry in the small effect pool.
///
/// Scans the active bytes in three blocks of ten entries. Block starts are
/// `base`, `base + 0x208`, `base + 0x410`; within a block the offsets are
/// `+0x50, +0x84, +0xB8, ...` in steps of `0x34`. Returns the entry index, or
/// `-1` when all 30 entries are active.
///
/// # Original
/// - Ghidra: `FUN_801055F0` at `0x801055F0` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801055f0_FUN_801055f0.c`
///
/// # Arguments
/// * `base` - first pool entry base.
///
/// # Returns
/// First free index in `0..0x1E`, or `-1`.
///
/// # Side effects
/// None; only reads active bytes.
///
/// # Safety
/// All 30 active bytes must be readable.
///
/// # Confidence
/// high - the unrolled comparison chain and the two counters are explicit.
pub unsafe fn wm_effect_pool_find_free(base: usize) -> i32 {
    let mut index: i32 = 0;
    let mut cursor = base;
    let mut blocks: i32 = 3;
    let mut free: i32;
    loop {
        free = index;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_50() == 0 {
            break;
        }
        free = index + 1;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_84() == 0 {
            break;
        }
        free = index + 2;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_b8() == 0 {
            break;
        }
        free = index + 3;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_ec() == 0 {
            break;
        }
        free = index + 4;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_120() == 0 {
            break;
        }
        free = index + 5;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_154() == 0 {
            break;
        }
        free = index + 6;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_188() == 0 {
            break;
        }
        free = index + 7;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_1bc() == 0 {
            break;
        }
        free = index + 8;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_1f0() == 0 {
            break;
        }
        free = index + 9;
        if RecWmEffectPoolFindFreeCursor::at(cursor).unk_224() == 0 {
            break;
        }
        cursor += 0x208;
        index += 10;
        blocks -= 1;
        free = index;
        if blocks == 0 {
            break;
        }
    }
    if free == EFFECT_POOL_COUNT {
        -1
    } else {
        free
    }
}

/// Allocates a small-pool entry with the second preset field layout.
///
/// Forwards to [`wm_effect_pool_alloc_a`] as
/// `(base, tag, a, 0, 0, b, c, &d)`.
///
/// # Original
/// - Ghidra: `FUN_80105440` at `0x80105440` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80105440_FUN_80105440.c`
///
/// # Arguments
/// * `base`, `tag` - forwarded unchanged.
/// * `a` - stored at `+0x40`.
/// * `b` - stored at `+0x30`.
/// * `c` - stored at `+0x54`.
/// * `d` - written through a stack pointer to `+0x44`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one entry through [`wm_effect_pool_alloc_a`].
///
/// # Safety
/// Same requirements as [`wm_effect_pool_alloc_a`].
///
/// # Confidence
/// high - the argument shuffling was recovered from the raw instructions at
/// `0x80105440..0x8010546C`.
pub unsafe fn wm_effect_pool_alloc_preset_b(
    base: usize,
    tag: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) -> u32 {
    // The game is given its address: keep it in guest memory.
    let mut d = crate::platform::GuestLocal::new(d);
    let d_ptr = (d.as_ptr() as *const u32) as usize;
    wm_effect_pool_alloc_a(base, tag, a, 0, 0, b, c, d_ptr)
}

/// Maps an effect id to the resource id used by the dispatchers.
///
/// The switch covers ids `1..=0x77`; every unlisted id returns `0`. Ids
/// `0x4E..=0x53` delegate to [`wm_effect_mode_resource_id`] because their
/// result depends on the current mode byte.
///
/// # Original
/// - Ghidra: `FUN_801056C0` at `0x801056C0` (852 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801056c0_FUN_801056c0.c`
///
/// # Arguments
/// * `base` - effect pool base; only forwarded to
///   [`wm_effect_mode_resource_id`].
/// * `tag` - effect id.
///
/// # Returns
/// Resource id, or `0` when the id has no mapping.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched by the ordinary arms. The forwarded mode function
/// reads the SDA mode byte.
///
/// # Confidence
/// high - every arm is a literal return in the evidence; only the meaning of
/// "resource id" is inferred.
pub unsafe fn wm_effect_resource_id(base: usize, tag: u32) -> u32 {
    match tag {
        1 => 0x61E,
        2 => 0x61F,
        3 => 0x620,
        4 => 0x639,
        5 => 0x642,
        6 => 0x644,
        7 => 0x621,
        8 => 0x636,
        9 => 0x624,
        10 => 0x622,
        0x0B => 0x623,
        0x0C => 0x66F,
        0x0D => 0x637,
        0x10 => 0x604,
        0x11 => 0x614,
        0x12 => 0x606,
        0x13 | 0x14 => 0x60A,
        0x15 => 0x60C,
        0x16 => 0x60E,
        0x17 => 0x610,
        0x18 => 0x616,
        0x19 => 0x61A,
        0x1A => 0x61C,
        0x1B => 0x608,
        0x1E => 0x600,
        0x1F => 0x603,
        0x20 => 0x626,
        0x21 => 0x627,
        0x22 => 0x628,
        0x23 => 0x638,
        0x24 => 0x625,
        0x25 => 0x63A,
        0x26 => 0x63B,
        0x27 => 0x629,
        0x28 => 0x62A,
        0x29 => 0x62B,
        0x2A => 0x652,
        0x2B => 0x653,
        0x2C => 0x654,
        0x2D => 0x657,
        0x2E => 0x62C,
        0x2F => 0x62D,
        0x30 => 0x62E,
        0x31 => 0x62F,
        0x32 => 0x630,
        0x33 => 0x631,
        0x34 => 0x632,
        0x35 => 0x43E,
        0x36 => 0x661,
        0x37 => 0x440,
        0x38 => 0x65D,
        0x39 => 0x65E,
        0x3A => 0x65B,
        0x3B => 0x65C,
        0x3C => 0x634,
        0x3D => 0x602,
        0x3E => 0x601,
        0x3F => 0x4F1,
        0x40 => 0x665,
        0x41 => 0x666,
        0x42 => 0x663,
        0x43 => 0x4F2,
        0x44 => 0x664,
        0x45 => 0x4F3,
        0x48 => 0x633,
        0x49 => 0x634,
        0x4A => 0x635,
        0x4B => 0x658,
        0x4C => 0x659,
        0x4D => 0x65A,
        0x4E..=0x53 => wm_effect_mode_resource_id(base, tag),
        0x56 => 0x645,
        0x57 => 0x646,
        0x58 => 0x647,
        0x59 => 0x648,
        0x5A => 0x649,
        0x5B => 0x64A,
        0x5C => 0x64B,
        0x5D => 0x64C,
        0x5E => 0x64D,
        0x5F => 0x64E,
        0x60 => 0x667,
        0x61 => 0x668,
        0x62 => 0x4FB,
        0x63 => 0x656,
        0x64 => 0x643,
        0x65 => 0x63E,
        0x66 => 0x63F,
        0x67 => 0x640,
        0x68 => 0x641,
        0x6B => 0x64F,
        0x6C => 0x650,
        0x6D => 0x651,
        0x6E => 0x655,
        0x6F => 0x63C,
        0x70 => 0x63D,
        0x71 => 0x43F,
        0x74 => 0x76B,
        0x75 => 0x781,
        0x76 => 0x780,
        0x77 => 0x782,
        _ => 0,
    }
}

/// Maps an effect id to the dispatch kind used by the record dispatchers.
///
/// The arms are unsigned range tests, so the order matters: `1..=0xD` -> `0`,
/// `0x10..=0x1B` -> `1`, `0x1E..=0x45` -> `2`, `0x48..=0x53` -> `3`,
/// `0x56..=0x68` -> `4`, `0x6B..=0x71` -> `5`, `0x74..=0x77` -> `6`, and
/// everything else -> `7`.
///
/// # Original
/// - Ghidra: `FUN_80105A20` at `0x80105A20` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80105a20_FUN_80105a20.c`
///
/// # Arguments
/// * `_base` - unused by the original.
/// * `tag` - effect id.
///
/// # Returns
/// Dispatch kind `0..=7`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only compares.
///
/// # Confidence
/// high - every bound is literal.
pub unsafe fn wm_effect_kind(_base: usize, tag: u32) -> u32 {
    if tag.wrapping_sub(1) < 0x0D {
        return 0;
    }
    if tag.wrapping_sub(0x10) < 0x0C {
        return 1;
    }
    if tag.wrapping_sub(0x1E) < 0x28 {
        return 2;
    }
    if tag.wrapping_sub(0x48) < 0x0C {
        return 3;
    }
    if tag.wrapping_sub(0x56) < 0x13 {
        return 4;
    }
    if tag.wrapping_sub(0x6B) < 7 {
        return 5;
    }
    if tag.wrapping_sub(0x74) > 3 {
        return 7;
    }
    6
}

/// Maps an effect id to a voice/sound id.
///
/// Ids `0..=0xC` map to `9, 0xB, 0xC, 0xD, 5, 6, 7, 0x19, 4, 10, 8, 0xE,
/// 0x40`; every other id returns `0x47`. The `0x47` result is the guard used
/// by [`wm_effect_record_play`], so it means "no voice for this id".
///
/// # Original
/// - Ghidra: `FUN_80105AB0` at `0x80105AB0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80105ab0_FUN_80105ab0.c`
///
/// # Arguments
/// * `_base` - unused by the original.
/// * `tag` - effect id.
///
/// # Returns
/// Voice id, or `0x47`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only compares.
///
/// # Confidence
/// high - the switch is fully explicit.
pub unsafe fn wm_effect_voice_id(_base: usize, tag: u32) -> u32 {
    match tag {
        0 => 9,
        1 => 0x0B,
        2 => 0x0C,
        3 => 0x0D,
        4 => 5,
        5 => 6,
        6 => 7,
        7 => 0x19,
        8 => 4,
        9 => 10,
        10 => 8,
        0x0B => 0x0E,
        0x0C => 0x40,
        _ => 0x47,
    }
}

/// Maps an effect id to an audio channel.
///
/// `0 -> 0`, `1 -> 1`, `2` and `6 -> 2`, `3 -> 3`, `4 -> 4`, `5 -> 5`, and
/// everything else -> `6`.
///
/// # Original
/// - Ghidra: `FUN_80105B90` at `0x80105B90` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80105b90_FUN_80105b90.c`
///
/// # Arguments
/// * `_base` - unused by the original.
/// * `tag` - effect id.
///
/// # Returns
/// Channel `0..=6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only compares.
///
/// # Confidence
/// high - all six tests are explicit.
pub unsafe fn wm_effect_channel(_base: usize, tag: u32) -> u32 {
    match tag {
        0 => 0,
        1 => 1,
        2 | 6 => 2,
        3 => 3,
        4 => 4,
        5 => 5,
        _ => 6,
    }
}

/// Returns the mode-dependent resource id for effect ids `0x4E..=0x53`.
///
/// The result is selected from a six-row table by the mode byte at
/// [`EFFECT_MODE_BYTE`]. Rows `0x51..=0x53` only define modes `0..=6`; mode `7`
/// and all other ids return `0`, which is preserved by the trailing zero entry.
///
/// # Original
/// - Ghidra: `FUN_80105C10` at `0x80105C10` (720 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80105c10_FUN_80105c10.c`
///
/// # Arguments
/// * `_base` - unused by the original.
/// * `tag` - effect id in `0x4E..=0x53`.
///
/// # Returns
/// Resource id, or `0`.
///
/// # Side effects
/// Reads the SDA mode byte.
///
/// # Safety
/// [`EFFECT_MODE_BYTE`] must be readable.
///
/// # Confidence
/// high - every table cell is a literal return in the evidence.
pub unsafe fn wm_effect_mode_resource_id(_base: usize, tag: u32) -> u32 {
    let mode = platform::read_u8(EFFECT_MODE_BYTE);
    let row: [u32; 8] = match tag {
        0x4E => [0x454, 0x46A, 0x47E, 0x490, 0x4AC, 0x4BF, 0x4D4, 0x4E0],
        0x4F => [0x455, 0x46B, 0x47F, 0x491, 0x4AD, 0x4C0, 0x4D5, 0x4E1],
        0x50 => [0x456, 0x46C, 0x480, 0x492, 0x4AE, 0x4C1, 0x4D6, 0x4E2],
        0x51 => [0x457, 0x46D, 0x481, 0x493, 0x4AF, 0x4C2, 0x4D7, 0],
        0x52 => [0x458, 0x46E, 0x482, 0x494, 0x4B0, 0x4C3, 0x4D8, 0],
        0x53 => [0x459, 0x46F, 0x483, 0x495, 0x4B1, 0x4C4, 0x4D9, 0],
        _ => return 0,
    };
    match row.get(mode as usize) {
        Some(value) => *value,
        None => 0,
    }
}

/// Builds a record transform and dispatches one small-pool record.
///
/// If `record+0x28` or `record+0x2C` is zero, the record's transform at
/// `+0x34..+0x3C` is copied from the pointer at `+0x30` (when non-null);
/// otherwise `0x800FC4F0` fills a local three-word transform. In both cases
/// `0x8006A5E0` projects the transform into a two-float buffer.
///
/// The effect id comes from [`wm_effect_resource_id`] and the dispatch kind
/// from [`wm_effect_kind`]. Kind `0` writes the channel at `object+0xB0`; kinds
/// `2`, `3` and `4` call the renderer with the projected buffer; kind `5`
/// forwards to `0x80195390`.
///
/// # Original
/// - Ghidra: `FUN_80104CC0` at `0x80104CC0` (748 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80104cc0_FUN_80104cc0.c`
///
/// # Arguments
/// * `base` - effect pool base.
/// * `index` - signed record index; the record is `base + index * 0x34`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `record+0x34..+0x3C`, may write `object+0xB0`, and may call vtable
/// slots `+0x28`, `+0x2C`, `+0x30`, `+0x34`.
///
/// # Safety
/// The record and every referenced object must be live. `+0x30` and `+0x40`
/// must be null or readable pointers.
///
/// # Confidence
/// medium - the body and call order are explicit, but the local projection
/// buffers are sized from the callee's write pattern (`0x800FC4F0` writes three
/// words, `0x8006A5E0` reads three and writes two).
pub unsafe fn wm_effect_record_dispatch(base: usize, index: i32) {
    let sounds = DWmSeManager::at(base);
    let record = (base as isize + (index as isize) * EFFECT_POOL_STRIDE as isize) as usize;
    // local_28 / local_24: two floats passed by pointer to the renderers.
    let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
    if RecWmEffectRecordDispatchRecord::at(record).unk_28() == 0 || RecWmEffectRecordDispatchRecord::at(record).unk_2c() == 0 {
        let src = RecWmEffectRecordDispatchRecord::at(record).unk_30() as usize;
        if src != 0 {
            RecWmEffectRecordDispatchRecord::at(record).set_unk_34(platform::read_u32(src));
            RecWmEffectRecordDispatchRecord::at(record).set_unk_38(platform::read_u32(src + 4));
            RecWmEffectRecordDispatchRecord::at(record).set_unk_3c(platform::read_u32(src + 8));
            platform::call2(
                FUN_8006A5E0,
                projected.as_mut_ptr() as u32,
                (record + 0x34) as u32,
            );
        }
    } else {
        let mut transform = crate::platform::GuestLocal::new( [0u32; 3]);
        // observed: r4/r5 still hold `+0x28`/`+0x2C` from the tests, and
        // 0x800FC4F0 reads both.
        platform::call3(
            FUN_800FC4F0,
            transform.as_mut_ptr() as u32,
            RecWmEffectRecordDispatchRecord::at(record).unk_28(),
            RecWmEffectRecordDispatchRecord::at(record).unk_2c(),
        );
        RecWmEffectRecordDispatchRecord::at(record).set_unk_34(transform[0]);
        RecWmEffectRecordDispatchRecord::at(record).set_unk_38(transform[1]);
        RecWmEffectRecordDispatchRecord::at(record).set_unk_3c(transform[2]);
        platform::call2(
            FUN_8006A5E0,
            projected.as_mut_ptr() as u32,
            (record + 0x34) as u32,
        );
    }
    let tag = RecWmEffectRecordDispatchRecord::at(record).unk_24();
    let id = wm_effect_resource_id(base, tag);
    if id == 0 {
        return;
    }
    let kind = wm_effect_kind(base, tag);
    let vec_ptr = projected.as_ptr() as u32;
    if kind == 0 {
        let short_ptr = RecWmEffectRecordDispatchRecord::at(record).unk_40() as usize;
        if tag == 0x0C {
            let object = sounds.unk_20() as usize;
            let channel = wm_effect_channel(base, RecWmEffectRecordDispatchRecord::at(record).unk_4c());
            RecWmEffectRecordDispatchObject::at(object).set_unk_b0(channel);
            let vtable = platform::read_u32(object) as usize;
            let entry = platform::read_u32(vtable + 0x34) as usize;
            platform::call4(
                entry,
                object as u32,
                id,
                short_arg(short_ptr),
                0,
            );
        } else {
            let slot = RecWmEffectRecordDispatchRecord::at(record).unk_48() as usize;
            let object = WmWordCell::at(base + DWmSeManager::OFFSET_UNK_10 + slot * 4).value() as usize;
            let channel = wm_effect_channel(base, RecWmEffectRecordDispatchRecord::at(record).unk_4c());
            RecWmEffectRecordDispatchObject::at(object).set_unk_b0(channel);
            let vtable = platform::read_u32(object) as usize;
            if short_ptr == 0 {
                let entry = platform::read_u32(vtable + 0x28) as usize;
                platform::call3(entry, object as u32, id, 0);
            } else {
                let entry = platform::read_u32(vtable + 0x34) as usize;
                platform::call4(
                    entry,
                    object as u32,
                    id,
                    short_arg(short_ptr),
                    0,
                );
            }
        }
    } else if kind == 2 {
        let object = sounds.unk_c() as usize;
        let vtable = platform::read_u32(object) as usize;
        let short_ptr = RecWmEffectRecordDispatchRecord::at(record).unk_40() as usize;
        if short_ptr == 0 {
            let entry = platform::read_u32(vtable + 0x2C) as usize;
            platform::call5(
                entry,
                object as u32,
                id,
                1,
                vec_ptr,
                RecWmEffectRecordDispatchRecord::at(record).unk_44(),
            );
        } else {
            let entry = platform::read_u32(vtable + 0x30) as usize;
            platform::call6(
                entry,
                object as u32,
                id,
                1,
                vec_ptr,
                short_arg(short_ptr),
                RecWmEffectRecordDispatchRecord::at(record).unk_44(),
            );
        }
    } else if kind == 3 {
        let object = sounds.unk_4() as usize;
        let vtable = platform::read_u32(object) as usize;
        let short_ptr = RecWmEffectRecordDispatchRecord::at(record).unk_40() as usize;
        if short_ptr == 0 {
            let entry = platform::read_u32(vtable + 0x28) as usize;
            platform::call3(
                entry,
                object as u32,
                id,
                RecWmEffectRecordDispatchRecord::at(record).unk_44(),
            );
        } else {
            let entry = platform::read_u32(vtable + 0x34) as usize;
            platform::call4(
                entry,
                object as u32,
                id,
                short_arg(short_ptr),
                RecWmEffectRecordDispatchRecord::at(record).unk_44(),
            );
        }
    } else if kind == 4 {
        let object = sounds.unk_8() as usize;
        let vtable = platform::read_u32(object) as usize;
        let entry = platform::read_u32(vtable + 0x2C) as usize;
        platform::call5(
            entry,
            object as u32,
            id,
            RecWmEffectRecordDispatchRecord::at(record).unk_54(),
            vec_ptr,
            RecWmEffectRecordDispatchRecord::at(record).unk_44(),
        );
    } else if kind == 5 {
        platform::call3(
            FUN_80195390,
            platform::read_u32(EFFECT_RENDER_MANAGER),
            id,
            1,
        );
    }
}

/// Sets one record's channel and plays its effect id.
///
/// The voice id comes from [`wm_effect_voice_id`]; `0x47` means "no voice" and
/// leaves the record untouched. Otherwise the channel from
/// [`wm_effect_channel`] is stored at `object+0xB0` and `0x8019A970` is called
/// with `(object, voice, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80104FD0` at `0x80104FD0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80104fd0_FUN_80104fd0.c`
///
/// # Arguments
/// * `base` - effect pool base.
/// * `tag` - effect id.
/// * `index` - player/render index; the object is at `base + index * 4 + 0x10`.
/// * `action` - value passed to [`wm_effect_channel`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `object+0xB0` and start a sound.
///
/// # Safety
/// The selected object must be live.
///
/// # Confidence
/// high - raw instructions at `0x80104FD0..0x80105014` confirm the four
/// arguments and the `0x47` guard.
pub unsafe fn wm_effect_record_play(base: usize, tag: u32, index: i32, action: u32) {
    let voice = wm_effect_voice_id(base, tag);
    if voice != 0x47 {
        let channel = wm_effect_channel(base, action);
        let object = WmWordCell::at(base + RecWmEffectRecordPlayBase::OFFSET_UNK_10 + (index as usize) * 4).value() as usize;
        RecWmEffectRecordPlayObject::at(object).set_unk_b0(channel);
        platform::call3(FUN_8019A970, object as u32, voice, 0);
    }
}

/// Plays an effect with an explicit position, with two id overrides.
///
/// The base id comes from [`wm_effect_resource_id`] and the kind from
/// [`wm_effect_kind`]. Kind `0` calls the player vtable slot `+0x24`; ids `1`
/// and `8` with specific actions substitute ids `2`/`3` and `0xD`. Kind `1`
/// calls `0x8019A6D0(position, object, id, 0)`, with id `0x18` substituted when
/// `action == 5`.
///
/// # Original
/// - Ghidra: `FUN_80105060` at `0x80105060` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80105060_FUN_80105060.c`
///
/// # Arguments
/// * `base` - effect pool base.
/// * `tag` - effect id.
/// * `index` - player/render index; the object is at `base + index * 4 + 0x10`.
/// * `action` - action/state selector used by the overrides.
/// * `position` - `f64` passed in `f1` to `0x8019A6D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `object+0xB0` and may call a vtable slot or `0x8019A6D0`.
///
/// # Safety
/// The selected object must be live and the float ABI must match.
///
/// # Confidence
/// medium - the branch structure and stores are explicit; the `f64` argument
/// signature comes from the Ghidra prototype and the EABI.
pub unsafe fn wm_effect_record_play_position(
    base: usize,
    tag: u32,
    index: i32,
    action: u32,
    position: f64,
) {
    let mut id = wm_effect_resource_id(base, tag);
    if id == 0 {
        return;
    }
    let channel = wm_effect_channel(base, action);
    let object = WmWordCell::at(base + RecWmEffectRecordPlayPositionBase::OFFSET_UNK_10 + (index as usize) * 4).value() as usize;
    RecWmEffectRecordPlayPositionObject::at(object).set_unk_b0(channel);
    let kind = wm_effect_kind(base, tag);
    if kind == 0 {
        if tag == 1 {
            if action == 0 {
                id = wm_effect_resource_id(base, 2);
            } else if action == 3 {
                id = wm_effect_resource_id(base, 3);
            }
        }
        if tag == 8 && action == 5 {
            id = wm_effect_resource_id(base, 0x0D);
        }
        let vtable = platform::read_u32(object) as usize;
        let entry = platform::read_u32(vtable + 0x24) as usize;
        platform::call3(entry, object as u32, id, 0);
    } else if kind == 1 {
        if action == 5 {
            let override_id = wm_effect_resource_id(base, 0x18);
            call_f64_u32_u32_u32(
                FUN_8019A6D0,
                position,
                object as u32,
                override_id,
                0,
            );
        } else {
            call_f64_u32_u32_u32(FUN_8019A6D0, position, object as u32, id, 0);
        }
    }
}

/// Submits one record's transform to the renderer selected by its kind.
///
/// Kind `2` converts the transform with `0x8006A5E0` then calls vtable slot
/// `+0x20`; kind `3` calls slot `+0x24` directly; kind `4` converts the
/// transform and calls slot `+0x20` on the `base+8` object; kind `5` calls
/// `0x80195370(manager, id, action)`; kind `6` calls
/// `0x801954A0(manager, id)`.
///
/// # Original
/// - Ghidra: `FUN_80105240` at `0x80105240` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80105240_FUN_80105240.c`
///
/// # Arguments
/// * `base` - effect pool base.
/// * `tag` - effect id.
/// * `transform` - pointer to the 0x1C-byte transform.
/// * `action` - extra action/state word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call a vtable slot or one of two manager helpers.
///
/// # Safety
/// `transform` must be readable and every referenced object live.
///
/// # Confidence
/// medium - the call sequence is explicit; the local two-float projection is
/// sized from `0x8006A5E0`'s write pattern.
pub unsafe fn wm_effect_record_submit(base: usize, tag: u32, transform: usize, action: u32) {
    let sounds = DWmSeManager::at(base);
    let id = wm_effect_resource_id(base, tag);
    if id == 0 {
        return;
    }
    let kind = wm_effect_kind(base, tag);
    if kind == 2 {
        let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
        platform::call2(FUN_8006A5E0, projected.as_mut_ptr() as u32, transform as u32);
        let object = sounds.unk_c() as usize;
        let vtable = platform::read_u32(object) as usize;
        let entry = platform::read_u32(vtable + 0x20) as usize;
        platform::call4(
            entry,
            object as u32,
            id,
            projected.as_ptr() as u32,
            action,
        );
    } else if kind == 3 {
        let object = sounds.unk_4() as usize;
        let vtable = platform::read_u32(object) as usize;
        let entry = platform::read_u32(vtable + 0x24) as usize;
        platform::call3(entry, object as u32, id, action);
    } else if kind == 4 {
        let mut projected = crate::platform::GuestLocal::new( [0u32; 2]);
        platform::call2(FUN_8006A5E0, projected.as_mut_ptr() as u32, transform as u32);
        let object = sounds.unk_8() as usize;
        let vtable = platform::read_u32(object) as usize;
        let entry = platform::read_u32(vtable + 0x20) as usize;
        platform::call4(
            entry,
            object as u32,
            id,
            projected.as_ptr() as u32,
            action,
        );
    } else if kind == 5 {
        platform::call3(
            FUN_80195370,
            platform::read_u32(EFFECT_RENDER_MANAGER),
            id,
            action,
        );
    } else if kind == 6 {
        platform::call2(
            FUN_801954A0,
            platform::read_u32(EFFECT_RENDER_MANAGER),
            id,
        );
    }
}
