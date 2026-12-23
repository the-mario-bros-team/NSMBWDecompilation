//! `dBg_c`: 67 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


/// Reads the two-word cell record at `index` of the table at `owner+0x70`.
///
/// # Original
/// - Ghidra: `FUN_80077470` at `0x80077470` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077470_FUN_80077470.c`
/// - observed: `iVar1 = (index & 0xFFFF) * 8;` then a 64-bit `CONCAT44` of the
///   words at `+0` and `+4` of the array based at `*(owner+0x70)`.
///
/// # Arguments
/// - `owner`: object whose `+0x70` field points at an 8-byte-stride array.
/// - `index`: cell index; only the low 16 bits are used.
///
/// # Returns
/// `(first << 32) | second`, i.e. the original `r3`/`r4` pair.
///
/// # Safety
/// `*(owner+0x70)` must point at `index*8 + 8` readable bytes.
///
/// # Confidence
/// high - one index computation and two loads, both explicit.
pub unsafe fn bg_unit_cell_pair(owner: usize, index: u32) -> u64 {
    let cell = crate::game::layouts::DBg::at(owner as usize).unk_70() as usize + (index & 0xffff) as usize * 8;
    let first = read_u32(cell) as u64;
    let second = read_u32(cell + 4) as u64;
    (first << 32) | second
}

/// Returns the address of the 8-byte cell record at `index`.
///
/// # Original
/// - Ghidra: `FUN_80077490` at `0x80077490` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077490_FUN_80077490.c`
/// - observed: `return *(int *)(owner + 0x70) + (index & 0xFFFF) * 8;`
///
/// # Arguments
/// - `owner`: object whose `+0x70` field points at the cell array.
/// - `index`: cell index; only the low 16 bits are used.
///
/// # Returns
/// Address of the record (not the record value).
///
/// # Safety
/// `*(owner+0x70)` must be a valid array base.
///
/// # Confidence
/// high - pure address arithmetic.
pub unsafe fn bg_unit_cell_address(owner: usize, index: u32) -> usize {
    read_u32(owner + 0x70) as usize + (index & 0xffff) as usize * 8
}

// ---------------------------------------------------------------------------
// 0x80076FD0
// ---------------------------------------------------------------------------

/// Creates the actor-scene heap on first use.
///
/// When [`W70_G_ACTOR_HEAP`] is still null the function asks `0x8016E630` for a
/// `0x20`-aligned block of [`W70_G_ACTOR_HEAP_SIZE`] bytes out of the root heap
/// and stores the result in the slot. Later calls are no-ops.
///
/// # Original
/// - Ghidra: `FUN_80076fd0` at `0x80076FD0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80076fd0_FUN_80076fd0.c`
/// - observed: `if (*(int *)(r13-0x58b4) == 0) { uVar1 = FUN_8016e630(*(r13-0x58b8),
///   *(r13-0x4870),0,0x20,0); *(r13-0x58b4) = uVar1; }`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the handle is only published through the small-data slot.
///
/// # Side effects
/// Allocates from the root heap and writes `r13-0x58B4`.
///
/// # Safety
/// The root heap must be initialised and `r13-0x58B8` must hold a sane size.
///
/// # Confidence
/// medium - the guard, arguments and store are literal; the roles "size" and
/// "actor heap" are inferred from the `0x802B9270` heap argument in `0x80077A00`
/// and from the vtable destroy in `0x80077020`.
pub unsafe fn fn_80076fd0() {
    if read_u32(W70_G_ACTOR_HEAP) != 0 {
        return;
    }
    let heap = platform::call5(
        RES_LOAD,
        read_u32(W70_G_ACTOR_HEAP_SIZE),
        read_u32(G_ROOT_HEAP),
        0,
        0x20,
        0,
    );
    write_u32(W70_G_ACTOR_HEAP, heap);
}

// ---------------------------------------------------------------------------
// 0x80077020
// ---------------------------------------------------------------------------

/// Destroys the actor-scene heap and clears its slot.
///
/// # Original
/// - Ghidra: `FUN_80077020` at `0x80077020` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077020_FUN_80077020.c`
/// - observed: the null guard on `*(r13-0x58b4)`, the virtual call
///   `(**(code **)(**(int **)(r13-0x58b4) + 0x1c))()` and the following
///   `*(r13-0x58b4) = 0;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the heap's `+0x1C` virtual slot and clears the global handle.
///
/// # Safety
/// The stored handle must be null or point at a live object with a callable
/// `+0x1C` vtable slot.
///
/// # Confidence
/// high - the guard, the slot index and the clear are literal.
pub unsafe fn fn_80077020() {
    let heap = read_u32(W70_G_ACTOR_HEAP) as usize;
    if heap == 0 {
        return;
    }
    let vtable = read_u32(heap) as usize;
    // observed 0x80077038: a virtual call on the heap, `this` in r3.
    platform::call1(read_u32(vtable + 0x1c) as usize, heap as u32);
    write_u32(W70_G_ACTOR_HEAP, 0);
}

// ---------------------------------------------------------------------------
// 0x800773A0
// ---------------------------------------------------------------------------

/// Array-element deleter: frees the object only when the flag is positive.
///
/// # Original
/// - Ghidra: `FUN_800773a0` at `0x800773A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800773a0_FUN_800773a0.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }`
///   followed by `return param_1;`; the free call is printed without an operand
///   because `r3` already holds `param_1`.
///
/// # Arguments
/// - `element`: element passed by the array destructor `0x802DCA98`.
/// - `flag`: positive means "delete".
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Frees `element` through `0x802B9280` when both guards pass.
///
/// # Safety
/// `element` must be null or a live heap block.
///
/// # Confidence
/// high - the guard is literal and the operand is the preserved `r3`, the same
/// shape as [`fn_8007f700`].
pub unsafe fn fn_800773a0(element: usize, flag: i32) -> usize {
    if element != 0 && flag > 0 {
        platform::call1(DELETE_ONE, element as u32);
    }
    element
}

// ---------------------------------------------------------------------------
// 0x800773E0
// ---------------------------------------------------------------------------

/// Destroys the camera/scene owner object and optionally frees it.
///
/// The object is unregistered from [`G_CAMERA_OWNER`] first, then its texture
/// manager at `+0x90A50` is released, its two-element `0x1C`-stride array at
/// `+0x900AC` is destroyed with [`fn_800773a0`] as the element deleter, and the
/// shared base object is destroyed. A positive `flag` frees the block.
///
/// # Original
/// - Ghidra: `FUN_800773e0` at `0x800773E0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800773e0_FUN_800773e0.c`
/// - observed: `*(r13-0x58b0) = 0;`, `FUN_80087410(param_1 + 0x90a50,0xffffffff);`,
///   `FUN_802dca98(param_1 + 0x900ac,FUN_800773a0,0x1c,2);`,
///   `FUN_8006c490(param_1,0);` and `if (0 < param_2) FUN_80162920(param_1);`.
///
/// # Arguments
/// - `this`: camera/scene owner to destroy.
/// - `flag`: positive to free the block after teardown.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Clears the camera global, releases the texture manager and the two-element
/// array, destroys the base object and optionally frees the block.
///
/// # Safety
/// `this` must be a live owner built by `0x80077060`.
///
/// # Confidence
/// high - all four calls, their constant arguments and the guard are literal.
pub unsafe fn fn_800773e0(this: usize, flag: i32) -> usize {
    if this != 0 {
        write_u32(G_CAMERA_OWNER, 0);
        platform::call2(0x8008_7410, (this + 0x90a50) as u32, 0xffff_ffff);
        platform::call4(
            DESTROY_ARRAY,
            (this + 0x900ac) as u32,
            0x8007_73A0,
            0x1c,
            2,
        );
        // observed 0x80077440: `bl 0x8006c490` (not CAMERA_BASE_DESTROY 0x80069060).
        platform::call2(0x8006_C490, this as u32, 0);
        if flag > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800774A0
// ---------------------------------------------------------------------------

/// Resolves the tile flags of one cell, dropping the "covered" bit for deep
/// cells.
///
/// The two-word cell record is read with [`bg_unit_cell_pair`] and handed to
/// `0x80081960` together with the original index. When the cell is beyond the
/// first `0x100` entries, the result has bit `0x400` set and the index's
/// `10..15` bits are non-zero, that bit is cleared before returning.
///
/// # Original
/// - Ghidra: `FUN_800774a0` at `0x800774A0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800774a0_FUN_800774a0.c`
/// - observed: `FUN_80077470(param_1,param_2 & 0x3ff)`, the `CONCAT44` split back
///   into the two `FUN_80081960` arguments, the compound test
///   `0x100 < (param_2 & 0x3ff) && (uVar1 & 0x400) != 0 && (param_2 >> 10 & 0x3f) != 0`
///   and `uVar1 = uVar1 & 0xfffffbff;`.
///
/// # Arguments
/// - `this`: camera/scene owner holding the cell table at `+0x70`.
/// - `index`: cell index with the flag bits in `10..15`.
///
/// # Returns
/// The flag word from `0x80081960`, with bit `0x400` removed on the deep path.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x70` must point at `(index & 0x3FF)*8 + 8` readable bytes.
///
/// # Confidence
/// medium - all offsets and masks are literal; the flag names and the meaning of
/// `0x80081960` are inferred.
pub unsafe fn fn_800774a0(this: usize, index: u32) -> u32 {
    let cell = bg_unit_cell_pair(this, index & 0x3ff);
    let mut flags = platform::call3(
        0x8008_1960,
        (cell >> 32) as u32,
        cell as u32,
        index,
    );
    if (index & 0x3ff) > 0x100 && (flags & 0x400) != 0 && (index >> 10) & 0x3f != 0 {
        flags &= !0x400;
    }
    flags
}

// ---------------------------------------------------------------------------
// 0x80077980
// ---------------------------------------------------------------------------

/// Reports whether one BG layer of the current stage is loaded.
///
/// Kind `0` always answers `1`; kind `1` tests the first layer handle at
/// `manager + stage*0xC + 8`, kind `2` the second at `+0xC`.
///
/// # Original
/// - Ghidra: `FUN_80077980` at `0x80077980` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077980_FUN_80077980.c`
/// - observed: `if (param_2 == 0) return 1;`, the two
///   `*(int *)(*(r13-0x5890) + *(byte*)(*(r13-0x54b8)+0x120e)*0xc + {8,0xc}) != 0`
///   tests and `return 0;`.
///
/// # Arguments
/// - `_this`: owner argument present in the call sites but unused here.
/// - `kind`: layer selector `0..2`.
///
/// # Returns
/// `1` when the selected layer is present, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The BG manager and stage-info globals must be readable.
///
/// # Confidence
/// high - the three branches and both offsets are literal; the layer meaning is
/// inferred from the BG-manager layout in the module header.
pub unsafe fn fn_80077980(_this: u32, kind: i32) -> u32 {
    if kind == 0 {
        return 1;
    }
    let manager = read_u32(G_BG_MANAGER) as usize;
    let stage = read_u8(read_u32(G_STAGE_INFO) as usize + 0x120e) as usize;
    let layers = manager + stage * 0xc;
    if kind == 1 && read_u32(layers + 8) != 0 {
        return 1;
    }
    if kind == 2 && read_u32(layers + 0xc) != 0 {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80078410
// ---------------------------------------------------------------------------

/// Claims the first free of twenty effect slots and stores its position.
///
/// Slot `i` owns the flag byte at `+0x901E4+i`, the x at `+0x90130+4i`, the y at
/// `+0x90180+4i` and the tag at `+0x901D0+i`. The first slot whose flag is `0`
/// is marked used and filled; when all twenty are busy nothing is written.
///
/// # Original
/// - Ghidra: `FUN_80078410` at `0x80078410` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078410_FUN_80078410.c`
/// - observed: the `iVar2 = 0x14` countdown, the `+0x901e4` flag test and store,
///   and the three field stores through `param_3 + 0x90000 + i*4`.
///
/// # Arguments
/// - `x`: x coordinate stored as `f32`.
/// - `y`: y coordinate stored as `f32`.
/// - `owner`: camera/scene owner.
/// - `tag`: byte written to the per-slot tag array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Marks one slot used and writes its x/y/tag.
///
/// # Safety
/// `owner+0x90130..+0x901E4+0x14` must be writable.
///
/// # Confidence
/// high - the loop bound, all four offsets and the early return are literal.
pub unsafe fn fn_80078410(x: f64, y: f64, owner: usize, tag: u8) {
    let base = owner + 0x90000;
    for slot in 0..0x14usize {
        if read_u8(base + slot + 0x1e4) == 0 {
            write_u8(base + slot + 0x1e4, 1);
            write_f32(base + slot * 4 + 0x130, x as f32);
            write_f32(base + slot * 4 + 0x180, y as f32);
            write_u8(base + slot + 0x1d0, tag);
            return;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800784D0
// ---------------------------------------------------------------------------

/// Recomputes the owner's "effect layer visible" byte.
///
/// The byte at `+0x90AA8` is `1` when the course-manager object's `+0x380`
/// byte is non-zero or when bit `0x10` of the tile-select flags is set; it is
/// cleared otherwise.
///
/// # Original
/// - Ghidra: `FUN_800784d0` at `0x800784D0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800784d0_FUN_800784d0.c`
/// - observed: `*(r13-0x5704)` with `+0x380`, the `*(r13-0x5700) & 0x10` test and
///   the two `*(param_1+0x90aa8)` stores.
///
/// # Arguments
/// - `this`: camera/scene owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the byte at `+0x90AA8`.
///
/// # Safety
/// `*(r13-0x5704)` must point at a readable manager object.
///
/// # Confidence
/// high - three tests and three stores, all literal; the bit's meaning is
/// inferred from its other use in [`G_TILE_SELECT_FLAGS`].
pub unsafe fn fn_800784d0(this: usize) {
    let manager = read_u32(G_STAGE_SLOT_OWNER) as usize;
    crate::game::layouts::DBg::at(this as usize).set_unk_90aa8(0);
    if read_u8(manager + 0x380) != 0 {
        crate::game::layouts::DBg::at(this as usize).set_unk_90aa8(1);
    }
    if (read_u32(G_TILE_SELECT_FLAGS) & 0x10) == 0 {
        return;
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_90aa8(1);
}

// ---------------------------------------------------------------------------
// 0x80079710
// ---------------------------------------------------------------------------

/// Runs the four per-frame camera scroll steps for the current player.
///
/// The player is looked up from [`W70_G_LOCAL_PLAYER_INDEX`] through
/// `0x8005F900`; when it exists the vertical scroll helper `0x80077B00` runs,
/// then `0x80079780` updates the follow target, and the two clamps
/// [`fn_800799e0`]/[`fn_80079aa0`] are applied.
///
/// # Original
/// - Ghidra: `FUN_80079710` at `0x80079710` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079710_FUN_80079710.c`
/// - observed: `FUN_8005f900(*(r13-0x59dc))` and the four calls
///   `FUN_80077b00(param_1)`, `FUN_80079780(param_1)`,
///   `FUN_800799e0(param_1,iVar1)`, `FUN_80079aa0(param_1,iVar1)` under the
///   non-null guard.
///
/// # Arguments
/// - `this`: camera/scene owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates the owner's scroll accumulators; see the callees.
///
/// # Safety
/// `this` must be a live owner and the player slot must be readable.
///
/// # Confidence
/// medium - the call order and the guard are literal; the individual step roles
/// are inferred from the two translated clamps and the field offsets.
pub unsafe fn fn_80079710(this: usize) {
    let player = platform::call1(0x8005_F900, read_u32(W70_G_LOCAL_PLAYER_INDEX));
    if player == 0 {
        return;
    }
    platform::call1(0x8007_7B00, this as u32);
    platform::call1(0x8007_9780, this as u32);
    fn_800799e0(this, player as usize);
    fn_80079aa0(this, player as usize);
}

// ---------------------------------------------------------------------------
// 0x800799E0
// ---------------------------------------------------------------------------

/// Smooths the camera's yaw-driven scroll offset and clamps it.
///
/// The target is `scale * player[+0xC4]`; when it differs from the stored delta
/// the step is limited to `±max` around the previous value, clamped to the
/// configured window, added into `+0x8FE44` and itself limited to
/// `±[+0x8FE50]`. The actually applied delta is written back to `+0x8FE18`.
///
/// # Original
/// - Ghidra: `FUN_800799e0` at `0x800799E0` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800799e0_FUN_800799e0.c`
/// - observed: the `r2-0x72FC` scale, the zero guard on `r2-0x7370`, the
///   `±(r2-0x72F8)` step limit, the `r2-0x72F0`/`r2-0x72EC` clamp and the
///   `+0x8FE44`/`+0x8FE4C`/`+0x8FE50` writes.
///
/// # Arguments
/// - `this`: camera/scene owner.
/// - `subject`: player object whose `+0xC4` float drives the scroll.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8FE44` and `+0x8FE18`.
///
/// # Safety
/// `this+0x8FE18..+0x8FE50` and `subject+0xC4` must be readable/writable.
///
/// # Confidence
/// medium - the control flow is literal; the "yaw" role of `+0xC4` and the
/// constant names are inferred from the arithmetic.
pub unsafe fn fn_800799e0(this: usize, subject: usize) {
    let target = read_f32(W70_F_SCROLL_STEP) * read_f32(subject + 0xc4);
    let previous = crate::game::layouts::DBg::at(this as usize).unk_8fe18();
    if read_f32(W70_F_ZERO) == target {
        return;
    }
    let limit = read_f32(W70_F_SCROLL_MAX);
    let mut step = target;
    let delta = target - previous;
    if delta <= limit {
        if delta < read_f32(W70_F_SCROLL_MIN) {
            step = previous - limit;
        }
    } else {
        step = limit + previous;
    }
    let upper = read_f32(W70_F_SCROLL_CLAMP_HI);
    let mut amount = upper;
    if step <= upper {
        amount = step;
        let lower = read_f32(W70_F_SCROLL_CLAMP_LO);
        if step < lower {
            amount = lower;
        }
    }
    let current = crate::game::layouts::DBg::at(this as usize).unk_8fe44();
    let boundary = crate::game::layouts::DBg::at(this as usize).unk_8fe4c();
    let moved = current + amount;
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe44(moved);
    if moved <= boundary {
        let floor = -crate::game::layouts::DBg::at(this as usize).unk_8fe50();
        if moved < floor {
            crate::game::layouts::DBg::at(this as usize).set_unk_8fe44(floor);
            amount = floor - current;
        }
    } else {
        amount = boundary - current;
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe44(boundary);
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe18(amount);
}

// ---------------------------------------------------------------------------
// 0x80079AA0
// ---------------------------------------------------------------------------

/// Applies the depth-driven camera panel offset with the two travel limits.
///
/// The input delta is the player's `+0x1530` height minus the owner's
/// `+0x90060`. The travel range is `scale * owner[+0x8FE7C]` minus the two
/// stored offsets `+0x8FE54`/`+0x8FE58`; the accumulator at `+0x8FE48` is
/// stepped by the delta and then clamped to that range.
///
/// # Original
/// - Ghidra: `FUN_80079aa0` at `0x80079AA0` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079aa0_FUN_80079aa0.c`
/// - observed: the `+0x1530`/`+0x90060` subtraction, the `r2-0x7324`
///   multiplication, the two `+0x8FE54`/`+0x8FE58` subtractions, the three-way
///   sign test and the `+0x8FE48` stores.
///
/// # Arguments
/// - `this`: camera/scene owner.
/// - `subject`: player object whose `+0x1530` float is the reference height.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8FE48`.
///
/// # Safety
/// `this+0x8FE48..+0x8FE7C` and `subject+0x1530` must be readable/writable.
///
/// # Confidence
/// medium - the arithmetic and all three branches are literal; the height role
/// of `+0x1530` is inferred from its use in the actor code.
pub unsafe fn fn_80079aa0(this: usize, subject: usize) {
    let delta = read_f32(subject + 0x1530) - crate::game::layouts::DBg::at(this as usize).unk_90060();
    let reach = read_f32(W70_F_PANEL_STEP) * crate::game::layouts::DBg::at(this as usize).unk_8fe7c();
    let high = reach - crate::game::layouts::DBg::at(this as usize).unk_8fe54();
    let low_reach = reach - crate::game::layouts::DBg::at(this as usize).unk_8fe58();
    let zero = read_f32(W70_F_ZERO);
    if zero < delta {
        let stepped = crate::game::layouts::DBg::at(this as usize).unk_8fe48() + delta;
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe48(stepped);
        if stepped < high {
            return;
        }
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe48(high);
        return;
    }
    if delta < zero {
        let low = -low_reach;
        let stepped = crate::game::layouts::DBg::at(this as usize).unk_8fe48() + delta;
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe48(stepped);
        if low < stepped {
            return;
        }
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe48(low);
        return;
    }
    if high <= crate::game::layouts::DBg::at(this as usize).unk_8fe48() {
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe48(high);
    }
    let low = -low_reach;
    if low < crate::game::layouts::DBg::at(this as usize).unk_8fe48() {
        return;
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe48(low);
}

// ---------------------------------------------------------------------------
// 0x80079B60
// ---------------------------------------------------------------------------

/// Seeds the owner's scroll-window fields from the BG scene and the stage info.
///
/// The window's two edges come from `scene+0x38`/`+0x3C`, the state bytes are
/// cleared, `+0x900FD` is set to `1`, and on the `world 1 / stage 0x17 / area 0`
/// map the first edge is replaced by the `r2-0x72E8` constant.
///
/// # Original
/// - Ghidra: `FUN_80079b60` at `0x80079B60` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079b60_FUN_80079b60.c`
/// - observed: the `+0x900AC`/`+0x900B0` copies from `r13-0x5880 +0x38/+0x3C`,
///   the clear runs over `+0x900C0..+0x900C6`, `+0x900EC..+0x900F4` and
///   `+0x900FC`, and the `+0x120C == 1`, `+0x120D == 0x17`, `+0x120E == 0`
///   guard that ends in `*(param_1+0x900b8) = *(r2-0x72e8);`.
///
/// # Arguments
/// - `this`: camera/scene owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x900AC..+0x900FD` window fields.
///
/// # Safety
/// `this+0x900AC..+0x900FD` must be writable and both globals readable.
///
/// # Confidence
/// high - every store and the three-byte stage test are literal; only the
/// constant's meaning is unknown.
pub unsafe fn fn_80079b60(this: usize) {
    let scene = read_u32(G_BG_SCENE) as usize;
    let info = read_u32(G_STAGE_INFO) as usize;
    let zero = read_u32(W70_F_ZERO);
    crate::game::layouts::DBg::at(this as usize).set_unk_900c6(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900ac(f32::from_bits(read_u32(scene + 0x38)));
    crate::game::layouts::DBg::at(this as usize).set_unk_900b0(f32::from_bits(read_u32(scene + 0x3c)));
    crate::game::layouts::DBg::at(this as usize).set_unk_900b8(f32::from_bits(zero));
    crate::game::layouts::DBg::at(this as usize).set_unk_900bc(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_900c0(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900c1(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900c2(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900c3(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900c4(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900c5(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900ec(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900f0(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900f4(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_900fc(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900fd(1);
    if read_u8(info + 0x120c) != 1 {
        return;
    }
    if read_u8(info + 0x120d) != 0x17 {
        return;
    }
    if read_u8(info + 0x120e) != 0 {
        return;
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_900b8(f32::from_bits(read_u32(W70_F_SPECIAL_WORD)));
}

// ---------------------------------------------------------------------------
// 0x80077610
// ---------------------------------------------------------------------------

/// Returns the low ten bits of the selected map cell, passing `0xFFFF` through.
///
/// # Original
/// - Ghidra: `FUN_80077610` at `0x80077610` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077610_FUN_80077610.c`
/// - observed: `uVar1 = FUN_800775a0();`, the
///   `(uVar1 & 0xffff) != 0xffff` guard and `uVar1 = uVar1 & 0x3ff;`.
///
/// # Arguments
/// None; the cell is chosen by `0x800775A0`.
///
/// # Returns
/// The cell id masked with `0x3FF`, or `0xFFFF` when no cell is selected.
///
/// # Side effects
/// None beyond the callee.
///
/// # Safety
/// Requires the state `0x800775A0` expects to be live.
///
/// # Confidence
/// high - the mask and the sentinel test are literal; the callee itself is
/// translated elsewhere by address.
pub unsafe fn fn_80077610(this: u32, x: u32, y: u32, layer: u32) -> u32 {
    // observed: `li r7,1`, with `r3..r6` passed straight through.
    let mut value = crate::platform::call5(W83_CALL_800775A0 as usize, this, x, y, layer, 1);
    if (value & 0xffff) != 0xffff {
        value &= 0x3ff;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80077D80
// ---------------------------------------------------------------------------

/// Destroys the scene's four mesh handles and nulls their slots.
///
/// The single handle at `+0x90A4C` is released first, then the three-entry array
/// starting at `+0x90A40`; each destroy is the object's vtable slot `+0x08`
/// called with `(handle, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80077d80` at `0x80077D80` (168 bytes)
/// - Extent: `stwu` prologue at `0x80077D80` to the final `blr` at
///   `0x80077E24`, 168 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/main-gb/export/80077d80_FUN_80077d80.c`
/// - observed: `(**(code **)(*piVar1 + 8))(piVar1,1);` for the `+0x90a4c` handle
///   and inside the `iVar2 < 3` loop, the `param_1 = param_1 + 4` step and the
///   two `= 0` stores.
///
/// # Arguments
/// - `this`: scene object owning the handles.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Virtual calls into the mesh objects; zeroes five handle words.
///
/// # Safety
/// Every non-null handle must still carry a valid vtable.
///
/// # Confidence
/// high - the vtable slot, the `(handle, 1)` arguments, the loop bound and the
/// clears are literal.
pub unsafe fn fn_80077d80(this: usize) {
    let node = crate::game::layouts::DBg::at(this as usize).unk_90a4c() as usize;
    if node != 0 {
        let vtable = read_u32(node) as usize;
        platform::call2(read_u32(vtable + 8) as usize, node as u32, 1);
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_90a4c(0);
    let mut base = this;
    for _ in 0..3usize {
        let node = read_u32(base + 0x90a40) as usize;
        if node != 0 {
            let vtable = read_u32(node) as usize;
            platform::call2(read_u32(vtable + 8) as usize, node as u32, 1);
        }
        write_u32(base + 0x90a40, 0);
        base += 4;
    }
}

// ---------------------------------------------------------------------------
// 0x80078250
// ---------------------------------------------------------------------------

/// Claims a free `0x10`-byte layer slot and fills it with one descriptor.
///
/// The table starts at `+0x78`, has `0x100` entries and is free where its first
/// word is `0`; when `+0x74` already exceeds `0xFF` nothing is claimed. The slot
/// stores the two `u16` coordinates, the payload word and a size/kind pair that
/// depends on the descriptor id: `0x2A` gets `(0x1C, 4)`, `0x28` gets
/// `(0x20, 4)` and everything else `(0x38, 4)`. Finally `0x80077860` publishes
/// the slot.
///
/// # Original
/// - Ghidra: `FUN_80078250` at `0x80078250` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078250_FUN_80078250.c`
/// - observed: the `0xff < *(int *)(param_1 + 0x74)` early return, the
///   `0x100`-iteration scan for `*(int *)(iVar1 + 0x80) == 0` with the
///   `iVar3 * 0x10 + 0x78` slot address, the three stores, the
///   `param_2 == 0x2a` / `param_2 == 0x28` arms and the final
///   `FUN_80077860(param_1,param_3,param_4,param_5,0)`.
///
/// # Arguments
/// - `this`: scene object owning the slot table.
/// - `kind`: descriptor id (`0x2A` and `0x28` get their own sizes).
/// - `x`, `y`: `u16` coordinates stored in the first two halves.
/// - `value`: payload word stored at `+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one table slot and calls `0x80077860`.
///
/// # Safety
/// `this` must be writable through `+0x1077`. A full table leaves the slot
/// pointer null exactly as the export does, so the original would fault.
///
/// # Confidence
/// high - the scan, the three stores and all three kind arms are literal.
pub unsafe fn fn_80078250(this: usize, kind: i32, x: u32, y: u32, value: u32) {
    if crate::game::layouts::DBg::at(this as usize).unk_74() > 0xff {
        return;
    }
    // observed: no free slot leaves the pointer at 0 and the original writes to
    // it anyway.
    let mut slot = 0usize;
    for index in 0..0x100usize {
        if read_i32(this + index * 0x10 + 0x80) == 0 {
            slot = this + index * 0x10 + 0x78;
            break;
        }
    }
    write_u16(slot, x as u16);
    write_u16(slot + 2, y as u16);
    write_u32(slot + 4, value);
    if kind == 0x2a {
        write_u32(slot + 8, 0x1c);
        write_u32(slot + 0xc, 4);
    } else {
        write_u32(slot + 0xc, 4);
        if kind == 0x28 {
            write_u32(slot + 8, 0x20);
        } else {
            write_u32(slot + 8, 0x38);
        }
    }
    platform::call5(W83_CALL_80077860, this as u32, x, y, value, 0);
}

// ---------------------------------------------------------------------------
// 0x80078510
// ---------------------------------------------------------------------------

/// Reads the scene byte at `+0x90AA8`.
///
/// # Original
/// - Ghidra: `FUN_80078510` at `0x80078510` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078510_FUN_80078510.c`
/// - observed: `return *(undefined1 *)(param_1 + 0x90aa8);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The byte at `+0x90AA8`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x90AA8`.
///
/// # Confidence
/// high - the single load and the offset are literal; only the byte's role is
/// unknown.
pub unsafe fn fn_80078510(this: usize) -> u8 {
    crate::game::layouts::DBg::at(this as usize).unk_90aa8()
}

// ---------------------------------------------------------------------------
// 0x80078520
// ---------------------------------------------------------------------------

/// Returns the address of one `0x38`-byte record from the four-entry table at
/// `+0x90A40`.
///
/// # Original
/// - Ghidra: `FUN_80078520` at `0x80078520` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078520_FUN_80078520.c`
/// - observed: `return *(int *)(param_1 + param_2 * 4 + 0x90a40) + 0x38;`.
///
/// # Arguments
/// - `this`: scene object.
/// - `index`: table index, used unscaled by the caller.
///
/// # Returns
/// The stored pointer plus `0x38`, i.e. the record past its header.
///
/// # Safety
/// `this + index * 4 + 0x90A40` must be readable and hold a valid pointer.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - the scale, the offset and the `+0x38` bias are literal. The `0x38`
/// header size is inferred from the constant alone.
pub unsafe fn fn_80078520(this: usize, index: u32) -> usize {
    read_u32(this + index as usize * 4 + 0x90a40) as usize + 0x38
}

// ---------------------------------------------------------------------------
// 0x80078540
// ---------------------------------------------------------------------------

/// Reports whether any active player is in state `2` or `6`.
///
/// The `0x8005FC70` mask selects which of the four player slots count; for each
/// selected slot the player object's state byte at `+0x153C` is compared with
/// `2` and `6`.
///
/// # Original
/// - Ghidra: `FUN_80078540` at `0x80078540` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078540_FUN_80078540.c`
/// - observed: the `FUN_8005fc70()` mask, the `iVar3 < 4` loop with
///   `FUN_8005f900(iVar3)`, the `uVar1 & 0xff & 1 << iVar3` test and the
///   `'\x02'`/`'\x06'` comparisons on `+0x153c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when a selected player is in state `2` or `6`, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Requires the player table behind `0x8005F900` to be initialised.
///
/// # Confidence
/// high - the mask test, the loop bound and both state bytes are literal.
pub unsafe fn fn_80078540() -> u32 {
    let mask = crate::game::actor::call0_r(W83_CALL_8005FC70);
    let mut found = 0u32;
    for index in 0..4u32 {
        let player = platform::call1(W83_CALL_8005F900, index) as usize;
        if player != 0 && (mask & 0xff & (1u32 << index)) != 0 {
            let state = read_u8(player + 0x153c);
            if state == 2 || state == 6 {
                found = 1;
            }
        }
    }
    found
}

// ---------------------------------------------------------------------------
// 0x800785E0
// ---------------------------------------------------------------------------

/// Reports whether any active player is in state `6`.
///
/// The state-`2` half of [`fn_80078540`] is dropped: only the `6` state counts.
///
/// # Original
/// - Ghidra: `FUN_800785e0` at `0x800785E0` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800785e0_FUN_800785e0.c`
/// - observed: the same `FUN_8005fc70()` mask and `0..4` loop, with the single
///   `*(char *)(iVar2 + 0x153c) == '\x06'` comparison.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when a selected player is in state `6`, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Requires the player table behind `0x8005F900` to be initialised.
///
/// # Confidence
/// high - the mask test, the loop bound and the state byte are literal.
pub unsafe fn fn_800785e0() -> u32 {
    let mask = crate::game::actor::call0_r(W83_CALL_8005FC70);
    let mut found = 0u32;
    for index in 0..4u32 {
        let player = platform::call1(W83_CALL_8005F900, index) as usize;
        if player != 0 && (mask & 0xff & (1u32 << index)) != 0 {
            if read_u8(player + 0x153c) == 6 {
                found = 1;
            }
        }
    }
    found
}

// ---------------------------------------------------------------------------
// 0x80078780
// ---------------------------------------------------------------------------

/// Resolves one id through the current stage's section-4 helpers and returns a
/// `u16` from the resulting record.
///
/// The stage object is `*(r13-0x57E8) + (*(u8*)(*(r13-0x54B8)+0x120E))*0x3B0`,
/// nulled when its `+0x2C` handle is zero. The id is then passed through
/// `0x8008E4D0`, `0x8008E500` and `0x8008E310`, and the returned record's `+0x12`
/// halfword is read.
///
/// # Original
/// - Ghidra: `FUN_80078780` at `0x80078780` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078780_FUN_80078780.c`
/// - observed: the `r13-0x57e8`/`r13-0x54b8` stage lookup, the
///   `*(int *)(iVar2 + 0x2c) == 0` null arm, the three chained calls and
///   `return *(undefined2 *)(iVar2 + 0x12);`.
///
/// # Arguments
/// - `param_1`: section id handed to the first lookup.
///
/// # Returns
/// The `u16` at `+0x12` of the resolved record.
///
/// # Side effects
/// None here; the three callees may build or cache section tables.
///
/// # Safety
/// The stage-info object and the selected stage object must be live.
///
/// # Confidence
/// medium - the offsets and call chain are literal; the callee roles come from
/// their neighbouring `0x8008E5xx`/`0x8008EAxx` accessors.
pub unsafe fn fn_80078780(param_1: u32) -> u16 {
    let info = read_u32(G_STAGE_INFO) as usize;
    let mut stage =
        read_u32(G_STAGE_OBJECTS) as usize + read_u8(info + 0x120e) as usize * 0x3b0;
    if read_u32(stage + 0x2c) == 0 {
        stage = 0;
    }
    let first = platform::call2(W83_CALL_8008E4D0, stage as u32, param_1);
    let second = platform::call2(W83_CALL_8008E500, stage as u32, first & 0xff);
    let record = platform::call2(W83_CALL_8008E310, stage as u32, second & 0xff) as usize;
    read_u16(record + 0x12)
}

// ---------------------------------------------------------------------------
// 0x80078800
// ---------------------------------------------------------------------------

/// Returns the current stage object's `+0xA4` word.
///
/// The stage object is resolved exactly as in [`fn_80078780`], including the
/// null arm when `+0x2C` is zero.
///
/// # Original
/// - Ghidra: `FUN_80078800` at `0x80078800` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078800_FUN_80078800.c`
/// - observed: the `r13-0x57e8`/`r13-0x54b8` lookup, the `+0x2c` null arm and
///   `return *(undefined4 *)(iVar1 + 0xa4);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The `+0xA4` word of the current stage object (`0` when the slot is null).
///
/// # Side effects
/// None.
///
/// # Safety
/// The stage-info object must be readable at `+0x120E`.
///
/// # Confidence
/// high - the address arithmetic and the single load are literal.
pub unsafe fn fn_80078800() -> u32 {
    let info = read_u32(G_STAGE_INFO) as usize;
    let mut stage =
        read_u32(G_STAGE_OBJECTS) as usize + read_u8(info + 0x120e) as usize * 0x3b0;
    if read_u32(stage + 0x2c) == 0 {
        stage = 0;
    }
    read_u32(stage + 0xa4)
}

// ---------------------------------------------------------------------------
// 0x80078830
// ---------------------------------------------------------------------------

/// Runs the section-5 release on the current stage object.
///
/// The stage object is resolved as in [`fn_80078780`] and handed to
/// `0x8008EAF0`.
///
/// # Original
/// - Ghidra: `FUN_80078830` at `0x80078830` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078830_FUN_80078830.c`
/// - observed: the `r13-0x57e8`/`r13-0x54b8` lookup, the `+0x2c` null arm and
///   the single `FUN_8008eaf0(iVar1)` call.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases whatever `0x8008EAF0` frees for the stage.
///
/// # Safety
/// The stage-info object must be readable at `+0x120E`.
///
/// # Confidence
/// high - the address arithmetic and the single call are literal.
pub unsafe fn fn_80078830(area: u32) -> u32 {
    let info = read_u32(G_STAGE_INFO) as usize;
    let mut stage =
        read_u32(G_STAGE_OBJECTS) as usize + read_u8(info + 0x120e) as usize * 0x3b0;
    if read_u32(stage + 0x2c) == 0 {
        stage = 0;
    }
    // observed: a tail call (`b 0x8008EAF0`): `r4` passes through and the
    // callee's `r3` is the result.
    platform::call2(W83_CALL_8008EAF0, stage as u32, area)
}

// ---------------------------------------------------------------------------
// 0x80078CE0
// ---------------------------------------------------------------------------

/// Returns the scene float at `+0x90040`.
///
/// # Original
/// - Ghidra: `FUN_80078ce0` at `0x80078CE0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078ce0_FUN_80078ce0.c`
/// - observed: `return (double)*(float *)(param_1 + 0x90040);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The single-precision value stored at `+0x90040`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x90040`.
///
/// # Confidence
/// medium - the export prints the result as a `double`, but a 12-byte body
/// leaves no room for a float-to-double conversion, so the field is returned as
/// a single in `f1`.
pub unsafe fn fn_80078ce0(this: usize) -> f32 {
    crate::game::layouts::DBg::at(this as usize).unk_90040()
}

// ---------------------------------------------------------------------------
// 0x80078CF0
// ---------------------------------------------------------------------------

/// Returns the scene float at `+0x90050`.
///
/// This is the second of the two scene values started by the `+0x90040`/
/// `+0x90050` pair; the wave-83 neighbour [`fn_80078ce0`] reads the first.
///
/// # Original
/// - Ghidra: `FUN_80078cf0` at `0x80078CF0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078cf0_FUN_80078cf0.c`
/// - observed: `return (double)*(float *)(param_1 + 0x90050);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The single-precision value stored at `+0x90050`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x90050`.
///
/// # Confidence
/// medium - same `double`/`float` caveat as [`fn_80078ce0`]; the 12-byte body
/// rules out a conversion.
pub unsafe fn fn_80078cf0(this: usize) -> f32 {
    crate::game::layouts::DBg::at(this as usize).unk_90050()
}

// ---------------------------------------------------------------------------
// 0x80078EB0
// ---------------------------------------------------------------------------

/// Selects the mode table and then runs the camera/store pass.
///
/// # Original
/// - Ghidra: `FUN_80078eb0` at `0x80078EB0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078eb0_FUN_80078eb0.c`
/// - observed: `FUN_80078d00();` followed by `FUN_80078860(param_1);`.
///
/// # Arguments
/// - `param_1`: scene object forwarded to `0x80078860`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Both callees write scene state; `0x80078D00` publishes through `0x802DCD8C`.
///
/// # Safety
/// `param_1` must be a live scene object.
///
/// # Confidence
/// medium - both calls are literal, but neither callee is translated yet, so
/// their effects are only described by their exports.
pub unsafe fn fn_80078eb0(param_1: u32) {
    // observed: r3 is still `param_1`, and the f1 result goes on to 0x80078860.
    let value = crate::platform::guest_fn!(W83_CALL_80078D00, fn(u32) -> f32)(param_1);
    crate::platform::guest_fn!(W83_CALL_80078860, fn(u32, f32))(param_1, value);
}

// ---------------------------------------------------------------------------
// 0x80079020
// ---------------------------------------------------------------------------

/// Selects the second mode table and then runs the camera/store pass.
///
/// The only difference from [`fn_80078eb0`] is the selector: this body uses
/// `0x80078EF0`, the table pair at `0x802EF6D0`/`0x802EF700`.
///
/// # Original
/// - Ghidra: `FUN_80079020` at `0x80079020` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079020_FUN_80079020.c`
/// - observed: `FUN_80078ef0();` followed by `FUN_80078860(param_1);`.
///
/// # Arguments
/// - `param_1`: scene object forwarded to `0x80078860`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Both callees write scene state; `0x80078EF0` publishes through `0x802DCDA4`.
///
/// # Safety
/// `param_1` must be a live scene object.
///
/// # Confidence
/// medium - both calls are literal; the callee effects come from their exports.
pub unsafe fn fn_80079020(param_1: u32) {
    // observed: r3 is still `param_1`, and the f1 result goes on to 0x80078860.
    let value = crate::platform::guest_fn!(W83_CALL_80078EF0, fn(u32) -> f32)(param_1);
    crate::platform::guest_fn!(W83_CALL_80078860, fn(u32, f32))(param_1, value);
}

// ---------------------------------------------------------------------------
// 0x8007A6B0
// ---------------------------------------------------------------------------

/// Clears the scene byte at `+0x900C6`.
///
/// # Original
/// - Ghidra: `FUN_8007a6b0` at `0x8007A6B0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007a6b0_FUN_8007a6b0.c`
/// - observed: `*(undefined1 *)(param_1 + 0x900c6) = 0;`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one zero byte.
///
/// # Safety
/// `this` must be writable at `+0x900C6`.
///
/// # Confidence
/// high - the single store is literal; the flag's meaning is unknown.
pub unsafe fn fn_8007a6b0(this: usize) {
    crate::game::layouts::DBg::at(this as usize).set_unk_900c6(0);
}

// ---------------------------------------------------------------------------
// 0x80077060
// ---------------------------------------------------------------------------

/// Constructs the 0x90A50-byte BG scene object.
///
/// The constructor installs the scene vtable, registers the 0x1C-byte
/// begin/end callback block, zeroes the draw tables, installs the "no limit"
/// sentinel over the two 40-word scroll blocks at `+0x8FECC`, seeds every
/// scalar the BG code reads (colours, scales, flags, mode bytes), copies the
/// three `0x8030F3E0` descriptor words, builds the texture manager at
/// `+0x90A50` and finally publishes the object as the global scene owner.
///
/// # Original
/// - Ghidra: `FUN_80077060` at `0x80077060` (808 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077060_FUN_80077060.c`
/// - observed: `*(undefined **)(param_1 + 0x60) = &DAT_8030f490;`,
///   `FUN_802dc9a0(param_1 + 0x900ac,&DAT_80077390,FUN_800773a0,0x1c,2);`,
///   the `iVar5 = 2` / `iVar4 += 0xa0` double loop of 40 `uVar2` stores,
///   `*(int *)(unaff_r13 + -0x58b0) = param_1;` and
///   `return param_1;`.
///
/// # Arguments
/// - `this`: freshly allocated scene block.
///
/// # Returns
/// `this`, so callers can chain the constructor.
///
/// # Side effects
/// Roughly two hundred word/byte/halfword stores into `this`, plus the global
/// scene-owner pointer and the texture-manager constructor call.
///
/// # Safety
/// `this` must point at 0x90A50 writable bytes and the small-data area must be
/// mapped; the BG manager and stage-info globals are read by the two tail calls.
///
/// # Confidence
/// high - every offset is a literal store in the export; the only inferred
/// argument is the `0x8006C420` prologue call, whose `r3` the export drops.
pub unsafe fn fn_80077060(this: usize) -> usize {
    let zero = read_u32(W91_F_ZERO_ALT);
    let one = read_u32(W91_F_ONE_ALT);
    let no_limit = read_u32(W91_F_NO_LIMIT);
    platform::call1(W91_CALL_8006C420, this as u32);
    write_u32(this + crate::game::layouts::DBg::OFFSET_VPTR, W91_SCENE_VTABLE as u32);
    platform::call5(
        W91_CALL_802DC9A0,
        (this + 0x900ac) as u32,
        W91_BLOCK_BEGIN as u32,
        W91_BLOCK_END as u32,
        0x1c,
        2,
    );
    // The two 0x20-byte draw blocks at +0x909D8 and +0x90A0C: four `0.0f`
    // slots, then four literal zero words.
    for offset in [0x909d8usize, 0x909dc, 0x909e0, 0x909e4] {
        write_u32(this + offset, zero);
    }
    for offset in [0x909e8usize, 0x909ec, 0x909f0, 0x909f4] {
        write_u32(this + offset, 0);
    }
    for offset in [0x90a0c, 0x90a10, 0x90a14, 0x90a18] {
        write_u32(this + offset, zero);
    }
    for offset in [0x90a1c, 0x90a20, 0x90a24, 0x90a28] {
        write_u32(this + offset, 0);
    }
    stage_tex_manager_construct(this + 0x90a50);
    write_u32(G_CAMERA_OWNER, this as u32);
    crate::game::layouts::DBg::at(this as usize).set_unk_70(0);
    for offset in [
        0x8fe44usize, 0x8fe48, 0x8fe4c, 0x8fe50, 0x8fe54, 0x8fe58, 0x8fe5c, 0x8fe74, 0x8fe78,
        0x8fe7c, 0x8fe80, 0x8fe84, 0x8fe88, 0x8fe8c, 0x8fe90, 0x8fe94, 0x8fe98, 0x8fe9c, 0x8fea0,
        0x8fea4, 0x8fea8, 0x8feac, 0x8feb4, 0x8feb8, 0x8febc, 0x8fec0, 0x8fec4, 0x8fec8,
    ] {
        write_u32(this + offset, zero);
    }
    // Two 40-word rows of the "no limit" sentinel, 0xA0 bytes apart.
    for row in 0..2usize {
        let base = this + 0x8fecc + row * 0xa0;
        for word in 0..40usize {
            write_u32(base + word * 4, no_limit);
        }
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_9000c(f32::from_bits(one));
    crate::game::layouts::DBg::at(this as usize).set_unk_90010(one);
    crate::game::layouts::DBg::at(this as usize).set_unk_90014(one);
    crate::game::layouts::DBg::at(this as usize).set_unk_90018(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_90028(f32::from_bits(one));
    crate::game::layouts::DBg::at(this as usize).set_unk_9001c(f32::from_bits(no_limit));
    crate::game::layouts::DBg::at(this as usize).set_unk_90020(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90021(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90022(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_9002c(0);
    for offset in [
        0x90030usize, 0x90034, 0x90038, 0x9003c, 0x90040, 0x90044, 0x90048, 0x9004c, 0x90050,
        0x90054, 0x90058, 0x9005c,
    ] {
        write_u32(this + offset, zero);
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_90078(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90079(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_9007a(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_8feb0(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_90088(f32::from_bits(one));
    crate::game::layouts::DBg::at(this as usize).set_unk_9008c(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90090(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_90094(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90098(f32::from_bits(one));
    crate::game::layouts::DBg::at(this as usize).set_unk_900a4(f32::from_bits(zero));
    crate::game::layouts::DBg::at(this as usize).set_unk_900a8(f32::from_bits(zero));
    crate::game::layouts::DBg::at(this as usize).set_unk_900ec(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900f0(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900f4(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_900f8(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900fa(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900fe(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_900ff(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90100(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90101(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90102(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90103(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90126(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90124(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_9007c(read_u32(W91_WORD_8030F3E0));
    crate::game::layouts::DBg::at(this as usize).set_unk_90080(read_u32(W91_WORD_8030F3E4));
    crate::game::layouts::DBg::at(this as usize).set_unk_90084(read_u32(W91_FNPTR_8030F3E8));
    for offset in [0x90a40usize, 0x90a44, 0x90a48, 0x90a4c] {
        write_u32(this + offset, 0);
    }
    fn_80079b60(this);
    crate::game::layouts::DBg::at(this as usize).set_unk_909cc(0);
    fn_800784d0(this);
    this
}

// ---------------------------------------------------------------------------
// 0x80077520
// ---------------------------------------------------------------------------

/// Looks one cell up in the current stage's BG-unit model.
///
/// The BG manager (`r13-0x5890`) and the current stage index
/// (`[r13-0x54B8]+0x120E`) select the unit model, and the cell is then resolved
/// by [`bg_unit_model_tile_at`]. The export prints the callee as `void`, but its
/// `r3` (the cell address) survives the call and both callers use it.
///
/// # Original
/// - Ghidra: `FUN_80077520` at `0x80077520` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077520_FUN_80077520.c`
/// - observed: `uVar1 = FUN_80081850(*(r13-0x5890), *(u8*)(*(r13-0x54b8)+0x120e),
///   param_4);` followed by `FUN_80083b40(uVar1,param_2,param_3,param_5,param_6)`.
///
/// # Arguments
/// - `_param_1`: never read by this body (the callers keep it for
///   [`fn_800774a0`]).
/// - `param_2`, `param_3`: cell coordinate pair.
/// - `param_4`: BG-unit slot handed to [`bg_unit_model`].
/// - `param_5`: optional out-pointer for the tile index.
/// - `_param_6`: a fifth word the original leaves in `r7`; the reconstructed
///   [`bg_unit_model_tile_at`] takes only four arguments.
///
/// # Returns
/// The tile-cell address, or `0` when the model has no such cell.
///
/// # Side effects
/// Writes the tile index through `param_5` when it is non-null.
///
/// # Safety
/// The BG manager and stage-info globals must be live.
///
/// # Confidence
/// medium - both calls are literal; the return value is the callee's `r3`,
/// which the export models as `void`.
pub unsafe fn fn_80077520(
    _param_1: u32,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    param_5: u32,
    _param_6: u32,) -> usize {
    let manager = read_u32(G_BG_MANAGER) as usize;
    let stage = read_u8(read_u32(G_STAGE_INFO) as usize + 0x120e) as u32;
    let model = bg_unit_model(manager, stage, param_4) as usize;
    bg_unit_model_tile_at(model, param_2, param_3, param_5 as usize)
}

// ---------------------------------------------------------------------------
// 0x80077650
// ---------------------------------------------------------------------------

/// Wraps a raw cell index, looks the cell up and stores its tile id back.
///
/// The index is first normalised through `0x80101AA0` (the same wrap helper the
/// camera code uses) and truncated to 16 bits; the resulting cell is then
/// resolved through [`fn_80077520`] and its halfword handed to
/// [`fn_800774a0`].
///
/// # Original
/// - Ghidra: `FUN_80077650` at `0x80077650` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077650_FUN_80077650.c`
/// - observed: `dVar2 = (double)FUN_80101aa0((double)(float)((double)CONCAT44(
///   0x43300000,param_2) - *(double *)(unaff_r2 + -0x7360)));`, then
///   `FUN_80077520(param_1,(int)dVar2 & 0xffff,param_3,param_4,0,0)` and
///   `FUN_800774a0(param_1,*puVar1)`.
///
/// # Arguments
/// - `this`: scene/owner forwarded to both helpers.
/// - `index`: raw cell index.
/// - `param_3`, `param_4`: cell coordinate and unit slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The two callees update the BG cell array and the tile masks.
///
/// # Safety
/// `this` must be a live scene object with a BG manager behind it.
///
/// # Confidence
/// medium - the conversion chain and both calls are literal; the wrap helper's
/// exact rounding is not visible in the export.
pub unsafe fn fn_80077650(this: usize, index: u32, param_3: u32, param_4: u32) {
    // observed: `CONCAT44(0x43300000, index) - 2^52` at `0x8042BD20` is the
    // unsigned-int-to-double bias, and `fsubs f1,f0,f1` at `0x80077688` then
    // rounds it to a single before the wrap helper sees it.
    let widened = call1_f64(W91_WRAP_HELPER, (index as f32) as f64);
    let cell_index = (widened as i32 as u32) & 0xffff;
    let cell = crate::platform::in_frame(0x8007_7520, || fn_80077520(this as u32, cell_index, param_3, param_4, 0, 0));
    let tile = read_u16(cell);
    crate::platform::in_frame(0x8007_74A0, || fn_800774a0(this, tile as u32));
}

// ---------------------------------------------------------------------------
// 0x800776F0
// ---------------------------------------------------------------------------

/// Tail-branch thunk for [`fn_80077650`] (cell-index wrap and tile store).
///
/// The four-byte body is a single unconditional branch to `0x80077650`;
/// expressing it as a call to the translated function keeps the same
/// observable behaviour, because the target returns straight to this thunk's
/// caller and neither side touches a stack frame.
///
/// # Original
/// - Ghidra: `thunk_FUN_80077650` at `0x800776F0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800776f0_thunk_FUN_80077650.c`
/// - observed: `functions.tsv` gives 4 bytes, and the word at `0x800776F0` in
///   `work/dol/main.elf` is `0x4BFFFF60`, i.e. `b 0x80077650` (opcode 18,
///   `LI = -0xA0`). The export prints the target body, which is the cell wrap
///   and tile store already translated as [`fn_80077650`].
///
/// # Arguments
/// - `this`: scene/owner, forwarded unchanged in `r3`.
/// - `index`: raw cell index, forwarded unchanged in `r4`.
/// - `param_3`, `param_4`: cell coordinate and unit slot, forwarded in
///   `r5`/`r6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None of its own; the target updates the BG cell array and the tile masks.
///
/// # Safety
/// `this` must be a live scene object with a BG manager behind it.
///
/// # Confidence
/// high - the 4-byte `b 0x80077650` is verified in the ELF and the export is
/// the target body verbatim.
pub unsafe fn fn_800776f0(this: usize, index: u32, param_3: u32, param_4: u32) {
    fn_80077650(this, index, param_3, param_4);
}

// ---------------------------------------------------------------------------
// 0x80077A00
// ---------------------------------------------------------------------------

/// Loads the four per-unit collision files into the scene's 0x2000-byte table.
///
/// The table is allocated once at `+0x70` (0x2000 bytes, i.e. 0x400 cells of
/// 8 bytes). For each of the four BG-unit slots a non-empty name is formatted
/// into `BG_chk_d_bgchk_<name>.bin`, loaded through the archive manager, and its
/// 256 cell pairs are copied into the table at slot `unit * 0x100`.
///
/// # Original
/// - Ghidra: `FUN_80077a00` at `0x80077A00` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077a00_FUN_80077a00.c`
/// - observed: `FUN_802b9270(0x2000,*(r13-0x58b4),4)` stored at `+0x70`, the
///   `FUN_802e17dc(auStack_68,s_BG_chk_d_bgchk__s_bin_8030f3ec,pcVar4)` /
///   `FUN_802e17dc(auStack_a8,r13-0x7d30,pcVar4)` pair, the
///   `iVar7 < 0x100` copy loop and `iVar9 += 0x100`.
///
/// # Arguments
/// - `this`: scene object; `+0x70` receives the new table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates 0x2000 bytes, reads up to four archive files and fills 0x400
/// 8-byte cells.
///
/// # Safety
/// The BG manager, stage-info and archive-manager globals must be live and
/// `this+0x70` writable.
///
/// # Confidence
/// medium - the allocation, both format calls and the copy loop are literal;
/// the `r13-0x7D30` format string is the inline `"%s"` at `0x80427950`.
pub unsafe fn fn_80077a00(this: usize) {
    let block = platform::call3(W91_ALLOC, 0x2000, read_u32(W91_G_HEAP), 4);
    crate::game::layouts::DBg::at(this as usize).set_unk_70(block);
    let stage = read_u8(read_u32(G_STAGE_INFO) as usize + 0x120e) as u32;
    let manager = read_u32(G_BG_MANAGER) as usize;
    let archive = read_u32(G_ARC_MANAGER) as usize + 4;
    let mut base = 0u32;
    for unit in 0..4u32 {
        let name = unit_name(manager, stage, unit);
        if read_u8(name) != 0 {
            let mut file = crate::platform::GuestLocal::new( [0u8;
 104]);
            let mut path = crate::platform::GuestLocal::new( [0u8;
 64]);
            platform::call3(
                W91_SPRINTF,
                file.as_mut_ptr() as u32,
                W91_BG_CHK_FMT as u32,
                name as u32,
            );
            platform::call3(
                W91_SPRINTF,
                path.as_mut_ptr() as u32,
                W91_FMT_STR as u32,
                name as u32,
            );
            let loaded = platform::call3(
                W91_ARC_LOAD,
                archive as u32,
                path.as_mut_ptr() as u32,
                file.as_mut_ptr() as u32,
            ) as usize;
            for cell in 0..0x100u32 {
                let dst = bg_unit_cell_address(this, (cell + base) & 0xffff);
                let src = loaded + cell as usize * 8;
                let first = read_u32(src);
                write_u32(dst + 4, read_u32(src + 4));
                write_u32(dst, first);
            }
        }
        base = base.wrapping_add(0x100);
    }
}

// ---------------------------------------------------------------------------
// 0x80077B00
// ---------------------------------------------------------------------------

/// Recomputes the two scene scale words from the camera zoom.
///
/// `+0x9000C` is the current zoom; a zero is replaced by `1.0f` so the division
/// stays finite. The two BG colour globals are then divided by that zoom and
/// stored at `+0x40`/`+0x44` of the scene.
///
/// # Original
/// - Ghidra: `FUN_80077b00` at `0x80077B00` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077b00_FUN_80077b00.c`
/// - observed: `fVar1 = *(float *)(param_1 + 0x9000c);`, the
///   `*(float *)(unaff_r2 + -0x7370) == fVar1` guard substituting
///   `*(float *)(unaff_r2 + -0x7368)`, and the two
///   `*(r13-0x5594)` / `*(r13-0x5590)` divisions stored at scene `+0x40`/`+0x44`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two floats into the global scene owner (`r13-0x58B0`).
///
/// # Safety
/// `this` must be readable at `+0x9000C` and the scene owner must be live.
///
/// # Confidence
/// high - the guard and both stores are literal.
pub unsafe fn fn_80077b00(this: usize) {
    let mut zoom = crate::game::layouts::DBg::at(this as usize).unk_9000c();
    if read_f32(W91_F_ZERO_ALT) == zoom {
        zoom = read_f32(W91_F_ONE_ALT);
    }
    // observed 0x80077B1C: `lwz r3,-0x5880(r13)`, the bg scene (not `r13 - 0x58B0`).
    let scene = read_u32(G_BG_SCENE) as usize;
    write_f32(scene + 0x40, read_f32(G_BG_COL_A) / zoom);
    write_f32(scene + 0x44, read_f32(G_BG_COL_B) / zoom);
}

// ---------------------------------------------------------------------------
// 0x80078D00
// ---------------------------------------------------------------------------

/// Returns one entry of the scene's aspect-fit table.
///
/// The mode byte at `+0x900FE` picks one of three tables (`0/1/6/7`, `2`, and
/// everything else) and the byte at `+0x900FF` indexes it. The export also
/// copies four table words into stack slots that are never read; they are part
/// of the same table image.
///
/// # Original
/// - Ghidra: `FUN_80078d00` at `0x80078D00` (432 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078d00_FUN_80078d00.c`
/// - observed: `bVar1 = *(byte *)(iVar2 + 0x900fe);`, the
///   `(bVar1 < 2) || ((byte)(bVar1 - 6) < 2)` test against `local_90`, the
///   `bVar1 == 2` test against `local_d8`, the fallback `local_b8`, and
///   `FUN_802dcd8c(dVar3);` as the epilogue that hands `f1` back.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The selected table entry, widened to the `double` the callers read.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x900FE` and `+0x900FF`; the indexed table
/// entries must exist (the original does not bounds check).
///
/// # Confidence
/// medium - the three tables and the selector are literal; the index is
/// unchecked and the entry meaning is inferred.
pub unsafe fn fn_80078d00(this: usize) -> f64 {
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let index = crate::game::layouts::DBg::at(this as usize).unk_900ff() as usize;
    // observed 0x80078D2C..0x80078E94: mode 2 reads the `r1+8` copy of
    // `0x802EF6B0`, every other mode the `r1+0x28` copy of `0x802EF688`.
    let table = if mode < 2 || mode.wrapping_sub(6) < 2 {
        W91_TBL_A
    } else if mode == 2 {
        W91_TBL_A3
    } else {
        W91_TBL_A2
    };
    read_f32(table + index * 4) as f64
}

// ---------------------------------------------------------------------------
// 0x80078EF0
// ---------------------------------------------------------------------------

/// Same selector as [`fn_80078d00`] over the `0x802EF6D0` table pair.
///
/// Modes `0/1/6/7` read the eleven-float block, mode `2` the eight-float block,
/// and every other mode falls back to [`fn_80078d00`].
///
/// # Original
/// - Ghidra: `FUN_80078ef0` at `0x80078EF0` (296 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078ef0_FUN_80078ef0.c`
/// - observed: the `local_68` stores from `DAT_802ef6d0..f6f8`, the `local_88`
///   stores from `DAT_802ef700..71c`, the two mode tests and the
///   `dVar3 = (double)FUN_80078d00();` fallback.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The selected table entry widened to `double`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x900FE`/`+0x900FF`.
///
/// # Confidence
/// medium - the table addresses are literal; the fallback call drops its
/// argument in the export, so `this` is forwarded from the call site.
pub unsafe fn fn_80078ef0(this: usize) -> f64 {
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let index = crate::game::layouts::DBg::at(this as usize).unk_900ff() as usize;
    if mode < 2 || mode.wrapping_sub(6) < 2 {
        read_f32(W91_TBL_B + index * 4) as f64
    } else if mode == 2 {
        read_f32(W91_TBL_B2 + index * 4) as f64
    } else {
        crate::platform::in_frame(0x8007_8D00, || fn_80078d00(this))
    }
}

// ---------------------------------------------------------------------------
// 0x80079060
// ---------------------------------------------------------------------------

/// Returns the scene's fit ratio, clamped by the two scene bounds.
///
/// The ratio comes from the `0x802EF720`/`0x802EF750` tables (or from
/// [`fn_80078d00`] for the modes those tables do not cover), and is then
/// reduced so that `ratio * colour` stays below `+0x8FEA0` and `+0x8FEA4`.
///
/// # Original
/// - Ghidra: `FUN_80079060` at `0x80079060` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079060_FUN_80079060.c`
/// - observed: the `local_68`/`local_88` table copies, the three mode arms, the
///   two `(double)*(float *)(iVar2 + 0x8fea0)` / `+0x8fea4` clamps against the
///   `r13-0x5594`/`r13-0x5590` colours, and `FUN_802dcda0(dVar3);` as the
///   epilogue.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The clamped ratio as a `double`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x8FEA0`, `+0x8FEA4`, `+0x900FE` and
/// `+0x900FF`.
///
/// # Confidence
/// medium - the clamps and tables are literal; the colour globals are named
/// from the BG colour pair the module header already documents.
pub unsafe fn fn_80079060(this: usize) -> f64 {
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let index = crate::game::layouts::DBg::at(this as usize).unk_900ff() as usize;
    let mut ratio = if mode < 2 || mode.wrapping_sub(6) < 2 {
        read_f32(W91_TBL_C + index * 4) as f64
    } else if mode == 2 {
        read_f32(W91_TBL_C2 + index * 4) as f64
    } else {
        crate::platform::in_frame(0x8007_8D00, || fn_80078d00(this))
    };
    let colour_a = read_f32(G_BG_COL_A) as f64;
    let colour_b = read_f32(G_BG_COL_B) as f64;
    if (crate::game::layouts::DBg::at(this as usize).unk_8fea0() as f64) < ((ratio * colour_a) as f32) as f64 {
        ratio = ((crate::game::layouts::DBg::at(this as usize).unk_8fea0() as f64) / colour_a) as f32 as f64;
    }
    if (crate::game::layouts::DBg::at(this as usize).unk_8fea4() as f64) < ((ratio * colour_b) as f32) as f64 {
        ratio = ((crate::game::layouts::DBg::at(this as usize).unk_8fea4() as f64) / colour_b) as f32 as f64;
    }
    ratio
}

// ---------------------------------------------------------------------------
// 0x800791D0
// ---------------------------------------------------------------------------

/// Recomputes and stores the scene's inverse scale at `+0x90028`.
///
/// The body chains [`fn_80079060`] into [`fn_80078860`], applies the same two
/// bound clamps, and stores `1.0 / ratio` as a single.
///
/// # Original
/// - Ghidra: `FUN_800791d0` at `0x800791D0` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800791d0_FUN_800791d0.c`
/// - observed: `FUN_80079060();`, `dVar1 = (double)FUN_80078860(param_1);`, the
///   two `+0x8fea0`/`+0x8fea4` clamps and
///   `*(float *)(param_1 + 0x90028) = (float)(1.0 / dVar1);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one float at `+0x90028`.
///
/// # Safety
/// `this` must be readable at the cited offsets.
///
/// # Confidence
/// medium - both calls and the clamps are literal; the two dropped arguments
/// (the ratio in `f1`, the scene in `r3`) are restored from the callee exports.
pub unsafe fn fn_800791d0(this: usize) {
    let ratio = crate::platform::in_frame(0x8007_9060, || fn_80079060(this));
    let mut value = fn_80078860(ratio, this);
    let colour_a = read_f32(G_BG_COL_A) as f64;
    let colour_b = read_f32(G_BG_COL_B) as f64;
    if (crate::game::layouts::DBg::at(this as usize).unk_8fea0() as f64) < ((value * colour_a) as f32) as f64 {
        value = ((crate::game::layouts::DBg::at(this as usize).unk_8fea0() as f64) / colour_a) as f32 as f64;
    }
    if (crate::game::layouts::DBg::at(this as usize).unk_8fea4() as f64) < ((value * colour_b) as f32) as f64 {
        value = ((crate::game::layouts::DBg::at(this as usize).unk_8fea4() as f64) / colour_b) as f32 as f64;
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_90028((W91_D_ONE / value) as f32);
}

// ---------------------------------------------------------------------------
// 0x80079250
// ---------------------------------------------------------------------------

/// Returns the first of four per-mode fit tables, or zero.
///
/// Modes `0/1/6/7` read the eleven-float block at `0x802EF770`, mode `2` the
/// eight-float block at `0x802EF7A0`; every other mode leaves the accumulator at
/// the `+0.0f` seed. Unlike [`fn_80078ef0`] there is no fallback call.
///
/// # Original
/// - Ghidra: `FUN_80079250` at `0x80079250` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079250_FUN_80079250.c`
/// - observed: `dVar3 = (double)*(float *)(unaff_r2 + -0x7370);`, the
///   `DAT_802ef770..ef798` and `DAT_802ef7a0..ef7bc` copies, the two mode arms
///   and `FUN_802dcda4(dVar3);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The selected table entry widened to `double`, or `0.0` for unhandled modes.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x900FE`/`+0x900FF`.
///
/// # Confidence
/// medium - the tables and arms are literal; the entry meaning is inferred.
pub unsafe fn fn_80079250(this: usize) -> f64 {
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let index = crate::game::layouts::DBg::at(this as usize).unk_900ff() as usize;
    let mut value = read_f32(W91_F_ZERO_ALT) as f64;
    if mode < 2 || mode.wrapping_sub(6) < 2 {
        value = read_f32(W91_TBL_D + index * 4) as f64;
    } else if mode == 2 {
        value = read_f32(W91_TBL_D2 + index * 4) as f64;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80079380
// ---------------------------------------------------------------------------

/// Returns the second of four per-mode fit tables.
///
/// Same shape as [`fn_80079250`] over the `0x802EF7C0`/`0x802EF7F0` pair.
///
/// # Original
/// - Ghidra: `FUN_80079380` at `0x80079380` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079380_FUN_80079380.c`
/// - observed: the `DAT_802ef7c0..ef7e8` and `DAT_802ef7f0..ef80c` copies, the
///   two mode tests and `FUN_802dcda4(dVar3);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The selected table entry widened to `double`, or `0.0` for unhandled modes.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x900FE`/`+0x900FF`.
///
/// # Confidence
/// medium - identical shape to [`fn_80079250`].
pub unsafe fn fn_80079380(this: usize) -> f64 {
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let index = crate::game::layouts::DBg::at(this as usize).unk_900ff() as usize;
    let mut value = read_f32(W91_F_ZERO_ALT) as f64;
    if mode < 2 || mode.wrapping_sub(6) < 2 {
        value = read_f32(W91_TBL_E + index * 4) as f64;
    } else if mode == 2 {
        value = read_f32(W91_TBL_E2 + index * 4) as f64;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x800794B0
// ---------------------------------------------------------------------------

/// Returns the third of four per-mode fit tables.
///
/// Same shape as [`fn_80079250`] over the `0x802EF810`/`0x802EF840` pair.
///
/// # Original
/// - Ghidra: `FUN_800794b0` at `0x800794B0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800794b0_FUN_800794b0.c`
/// - observed: the `DAT_802ef810..ef838` and `DAT_802ef840..ef85c` copies, the
///   two mode tests and `FUN_802dcda4(dVar3);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The selected table entry widened to `double`, or `0.0` for unhandled modes.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x900FE`/`+0x900FF`.
///
/// # Confidence
/// medium - identical shape to [`fn_80079250`].
pub unsafe fn fn_800794b0(this: usize) -> f64 {
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let index = crate::game::layouts::DBg::at(this as usize).unk_900ff() as usize;
    let mut value = read_f32(W91_F_ZERO_ALT) as f64;
    if mode < 2 || mode.wrapping_sub(6) < 2 {
        value = read_f32(W91_TBL_F + index * 4) as f64;
    } else if mode == 2 {
        value = read_f32(W91_TBL_F2 + index * 4) as f64;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x800795E0
// ---------------------------------------------------------------------------

/// Returns the fourth of four per-mode fit tables.
///
/// Same shape as [`fn_80079250`] over the `0x802EF860`/`0x802EF890` pair; these
/// entries are fractions below one (`0.26` .. `0.83`), unlike the ratio tables
/// the other three read.
///
/// # Original
/// - Ghidra: `FUN_800795e0` at `0x800795E0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800795e0_FUN_800795e0.c`
/// - observed: the `DAT_802ef860..ef888` and `DAT_802ef890..ef8ac` copies, the
///   two mode tests and `FUN_802dcda4(dVar3);`.
///
/// # Arguments
/// - `this`: scene object.
///
/// # Returns
/// The selected table entry widened to `double`, or `0.0` for unhandled modes.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0x900FE`/`+0x900FF`.
///
/// # Confidence
/// medium - identical shape to [`fn_80079250`].
pub unsafe fn fn_800795e0(this: usize) -> f64 {
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let index = crate::game::layouts::DBg::at(this as usize).unk_900ff() as usize;
    let mut value = read_f32(W91_F_ZERO_ALT) as f64;
    if mode < 2 || mode.wrapping_sub(6) < 2 {
        value = read_f32(W91_TBL_G + index * 4) as f64;
    } else if mode == 2 {
        value = read_f32(W91_TBL_G2 + index * 4) as f64;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x8007AB70
// ---------------------------------------------------------------------------

/// Re-sorts both player columns and then redraws the tile rows.
///
/// The two bytes at `+0x90079`/`+0x9007A` are the two column roles; each is
/// sorted through `0x8007CA90` with the same four-player mask. When the scene
/// owner's `+0x909CA` flag is clear the combined row block at `+0x90A0C` is
/// blitted and then forwarded through the shared `0x802DCBFC` hook.
///
/// # Original
/// - Ghidra: `FUN_8007ab70` at `0x8007AB70` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ab70_FUN_8007ab70.c`
/// - observed: `uVar1 = FUN_8005fd20();`, the two
///   `FUN_8007ca90(param_1, param_1 + 0x909d8, *(u8*)(param_1 + 0x90079/0x9007a),
///   uVar1)` calls, the `*(char *)(*(r13-0x58b0) + 0x909ca) == '\0'` guard and
///   the `FUN_8007cd70` / `FUN_802dcbfc` pair.
///
/// # Arguments
/// - `this`: scene object.
/// - `param_2`: forwarded to the blit and to the `0x802DCBFC` hook.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the scene's draw table and clears/sets the `+0x909CA` flag inside
/// the two sort calls.
///
/// # Safety
/// `this` must be a live scene object and the scene owner (`r13-0x58B0`) must
/// be readable.
///
/// # Confidence
/// medium - every call and offset is literal; the callee roles come from the
/// neighbouring scene code.
pub unsafe fn fn_8007ab70(this: usize, param_2: u32) {
    let mask = call0_ret(0x8005_FD20);
    platform::call4(
        W91_CALL_8007CA90,
        this as u32,
        (this + 0x909d8) as u32,
        crate::game::layouts::DBg::at(this as usize).unk_90079() as u32,
        mask,
    );
    platform::call4(
        W91_CALL_8007CA90,
        this as u32,
        (this + 0x909d8) as u32,
        crate::game::layouts::DBg::at(this as usize).unk_9007a() as u32,
        mask,
    );
    let owner = read_u32(G_CAMERA_OWNER) as usize;
    if read_u8(owner + 0x909ca) == 0 {
        platform::call4(
            W91_CALL_8007CD70,
            this as u32,
            (this + 0x90a0c) as u32,
            (this + 0x909d8) as u32,
            param_2,
        );
        let _ = interface_call3::<u32>(
            this,
            this as u32,
            0x9007C,
            (this + 0x90a0c) as u32,
            param_2,
        );
    }
}

/// Returns the camera's left x bound (`+0x8FE64`), widened while the zoom is
/// below the scene's fit ratio.
///
/// # Original
/// - Ghidra: `FUN_800789a0` at `0x800789A0` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800789a0_FUN_800789a0.c`
/// - observed: the `+0x8FE64` seed, the `+0x900FE` mode test against `1`/`4`,
///   the `1.0f / *(this + 0x9000C)` comparison against `FUN_80079060(this)`,
///   the two `r13-0x5594` (BG colour A) factors and the final `f32` add.
/// - observed: the `GQR0`/`ldexpf` guards are load-format artefacts.
///
/// # Arguments
/// - `this`: BG scene object.
///
/// # Returns
/// The left world x bound as a single-precision float (printed `double` by
/// Ghidra because of the paired-single loads).
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x8FE64`, `+0x9000C` and `+0x900FE` must be readable and
/// `FUN_80079060` callable.
///
/// # Confidence
/// medium - the guard and both arithmetic terms are literal; the `+0x8FE64`
/// role is inferred from the callers in this module.
pub unsafe fn fn_800789a0(this: usize) -> f32 {
    let mut value = crate::game::layouts::DBg::at(this as usize).unk_8fe64();
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    if mode != 1 && mode != 4 {
        let zoom = crate::game::layouts::DBg::at(this as usize).unk_9000c();
        let ratio = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
        if read_f32(W91_F_ONE_ALT) / zoom < ratio {
            let colour = read_f32(G_BG_COL_A);
            let scale = read_f32(W70_F_PANEL_STEP);
            let zoom2 = crate::game::layouts::DBg::at(this as usize).unk_9000c();
            let ratio2 = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
            value += scale * (ratio2 * colour)
                - scale * ((read_f32(W91_F_ONE_ALT) / zoom2) * colour);
        }
    }
    value
}

/// Same widening rule as [`fn_800789a0`] over the `+0x90030` bound.
///
/// # Original
/// - Ghidra: `FUN_80078a70` at `0x80078A70` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078a70_FUN_80078a70.c`
/// - observed: the `+0x90030` seed and the byte-for-byte identical body of
///   `0x800789A0` after that load.
///
/// # Arguments
/// - `this`: BG scene object.
///
/// # Returns
/// The adjusted `+0x90030` bound as `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same as [`fn_800789a0`].
///
/// # Confidence
/// high - the body is the left-bound helper with one different source field.
pub unsafe fn fn_80078a70(this: usize) -> f32 {
    let mut value = crate::game::layouts::DBg::at(this as usize).unk_90030();
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    if mode != 1 && mode != 4 {
        let zoom = crate::game::layouts::DBg::at(this as usize).unk_9000c();
        let ratio = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
        if read_f32(W91_F_ONE_ALT) / zoom < ratio {
            let colour = read_f32(G_BG_COL_A);
            let scale = read_f32(W70_F_PANEL_STEP);
            let zoom2 = crate::game::layouts::DBg::at(this as usize).unk_9000c();
            let ratio2 = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
            value += scale * (ratio2 * colour)
                - scale * ((read_f32(W91_F_ONE_ALT) / zoom2) * colour);
        }
    }
    value
}

/// Returns the camera's right x bound (`+0x8FE68`), narrowed while the zoom is
/// below the scene's fit ratio.
///
/// # Original
/// - Ghidra: `FUN_80078b40` at `0x80078B40` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078b40_FUN_80078b40.c`
/// - observed: the `+0x8FE68` seed and the same three terms as
///   `0x800789A0`, with the final combination written as a subtraction.
///
/// # Arguments
/// - `this`: BG scene object.
///
/// # Returns
/// The right world x bound as `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same as [`fn_800789a0`].
///
/// # Confidence
/// high - the only difference from the left helper is the source field and the
/// subtraction direction.
pub unsafe fn fn_80078b40(this: usize) -> f32 {
    let mut value = crate::game::layouts::DBg::at(this as usize).unk_8fe68();
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    if mode != 1 && mode != 4 {
        let zoom = crate::game::layouts::DBg::at(this as usize).unk_9000c();
        let ratio = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
        if read_f32(W91_F_ONE_ALT) / zoom < ratio {
            let colour = read_f32(G_BG_COL_A);
            let scale = read_f32(W70_F_PANEL_STEP);
            let zoom2 = crate::game::layouts::DBg::at(this as usize).unk_9000c();
            let ratio2 = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
            value -= scale * (ratio2 * colour)
                - scale * ((read_f32(W91_F_ONE_ALT) / zoom2) * colour);
        }
    }
    value
}

/// Same narrowing rule as [`fn_80078b40`] over the `+0x90034` bound.
///
/// # Original
/// - Ghidra: `FUN_80078c10` at `0x80078C10` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078c10_FUN_80078c10.c`
/// - observed: the `+0x90034` seed and the identical body of `0x80078B40`
///   after that load.
///
/// # Arguments
/// - `this`: BG scene object.
///
/// # Returns
/// The adjusted `+0x90034` bound as `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same as [`fn_800789a0`].
///
/// # Confidence
/// high - the body is the right-bound helper with one different source field.
pub unsafe fn fn_80078c10(this: usize) -> f32 {
    let mut value = crate::game::layouts::DBg::at(this as usize).unk_90034();
    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    if mode != 1 && mode != 4 {
        let zoom = crate::game::layouts::DBg::at(this as usize).unk_9000c();
        let ratio = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
        if read_f32(W91_F_ONE_ALT) / zoom < ratio {
            let colour = read_f32(G_BG_COL_A);
            let scale = read_f32(W70_F_PANEL_STEP);
            let zoom2 = crate::game::layouts::DBg::at(this as usize).unk_9000c();
            let ratio2 = crate::platform::in_frame(0x8007_9060, || fn_80079060(this)) as f32;
            value -= scale * (ratio2 * colour)
                - scale * ((read_f32(W91_F_ONE_ALT) / zoom2) * colour);
        }
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80079780
// ---------------------------------------------------------------------------

/// Refreshes the scene's x window from the four stage area records.
///
/// The zoom at `+0x9000C` becomes the reciprocal of the 32.0f world scale and
/// is mirrored to `+0x8FE4C`/`+0x8FE50`. Four `0x8005ED90` samples produce the
/// min/max x window; then the current area record from `0x8008E310` supplies
/// the two z extents, which are finally evaluated through `0x8015F140` into
/// `+0x8FE54`/`+0x8FE58`.
///
/// # Original
/// - Ghidra: `FUN_80079780` at `0x80079780` (596 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079780_FUN_80079780.c`
/// - observed: the `+0x8FE4C`/`+0x8FE50` stores, the four
///   `FUN_8005ed90(&local_c0, stage, area)` calls, the `FUN_800785e0()` preset
///   test, the `FUN_8008e310(stage_obj, +0x90101)` calls reading `+8`/`+0xC`
///   or `+0`/`+4`, the `+0x14`/`+0x16` halfwords, and the two `FUN_8015f140`
///   calls with the `-0x7308`/`-0x7304`/`-0x7300` parameters.
///
/// # Arguments
/// - `this`: BG scene object.
///
/// # Side effects
/// Writes `+0x8FE4C`, `+0x8FE50`, `+0x8FE54` and `+0x8FE58`.
///
/// # Safety
/// The stage globals, the area record and the scene fields must be readable.
///
/// # Confidence
/// medium - the stores and both callee chains are literal; the extents are
/// inferred to be the area's x/z window and `0x8015F140` is the curve mapper.
pub unsafe fn fn_80079780(this: usize) {
    let stage_info = read_u32(G_STAGE_INFO) as usize;
    let mut stage_obj = read_u32(G_STAGE_OBJECTS) as usize
        + read_u8(stage_info + 0x120e) as usize * 0x3b0;
    if read_u32(stage_obj + 0x2c) == 0 {
        stage_obj = 0;
    }
    let mut zoom = crate::game::layouts::DBg::at(this as usize).unk_9000c();
    if read_f32(W91_F_ZERO_ALT) == zoom {
        zoom = read_f32(W91_F_ONE_ALT);
    }
    let scale = read_f32(W91_F_32) / zoom;
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe4c(scale);
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe50(scale);
    let preset = crate::platform::in_frame(0x8007_85E0, || fn_800785e0());
    let mut upper = read_f32(W96_F_SCENE_A);
    let mut lower = read_f32(W96_F_SCENE_B);
    let area = crate::game::layouts::DBg::at(this as usize).unk_90101() as u32;
    if preset == 1 && (crate::game::layouts::DBg::at(this as usize).unk_90024() == 0 || crate::game::layouts::DBg::at(this as usize).unk_900c6() != 0) {
        lower = read_f32(W96_F_SCENE_C);
        upper = lower;
        let record = platform::call2(0x8008_E310, stage_obj as u32, area) as usize;
        upper += read_i32(record + 8) as f32;
        let record = platform::call2(0x8008_E310, stage_obj as u32, area) as usize;
        lower -= read_i32(record + 0xc) as f32;
    } else {
        let record = platform::call2(0x8008_E310, stage_obj as u32, area) as usize;
        upper += read_i32(record) as f32;
        let record = platform::call2(0x8008_E310, stage_obj as u32, area) as usize;
        lower -= read_i32(record + 4) as f32;
    }
    if crate::game::layouts::DBg::at(this as usize).unk_90024() != 0 && crate::game::layouts::DBg::at(this as usize).unk_900c6() == 0 {
        let record = platform::call2(0x8008_E310, stage_obj as u32, area) as usize;
        // observed 0x80079920: `lhz` + `xoris 0x8000` against the 2^52+2^31 bias
        // is the UNSIGNED halfword-to-float conversion (a signed one would be `lha`).
        upper += read_u16(record + 0x14) as f32;
        let record = platform::call2(0x8008_E310, stage_obj as u32, area) as usize;
        lower -= read_u16(record + 0x16) as f32;
    }
    lower -= crate::game::layouts::DBg::at(this as usize).unk_8fe60();
    let bias = crate::game::layouts::DBg::at(this as usize).unk_8fe60();
    w96_call4_f64_ptr(
        0x8015_F140,
        (upper + bias) as f64,
        read_f32(W96_F_SCENE_D) as f64,
        read_f32(W96_F_SCENE_E) as f64,
        read_f32(W96_F_SCENE_F) as f64,
        (this + 0x8fe54) as u32,
    );
    w96_call4_f64_ptr(
        0x8015_F140,
        lower as f64,
        read_f32(W96_F_SCENE_D) as f64,
        read_f32(W96_F_SCENE_E) as f64,
        read_f32(W96_F_SCENE_F) as f64,
        (this + 0x8fe58) as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x80079BF0
// ---------------------------------------------------------------------------

/// Updates the scene's background camera cache and effect height.
///
/// The function copies the scene owner's `+0x38`/`+0x3C` into the
/// `+0x8FEA8`/`+0x8FEAC` cache, shifts `+0x900AC` by the scene width when one
/// of the three area limits is exceeded, chooses the effect height from the
/// four x windows, evaluates one of two `0x8015F140` curves into `+0x900B8`,
/// then folds the result into `+0x900AC`/`+0x900B0`/`+0x900B4` and recomputes
/// the `+0x8FE78`/`+0x8FE7C` view scale from `0x80078EB0`.
///
/// # Original
/// - Ghidra: `FUN_80079bf0` at `0x80079BF0` (644 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079bf0_FUN_80079bf0.c`
/// - observed: the `+0x909C8` selector `1`/`2`/`3`, the `r2-0x72E0/72DC/72D8`
///   limits, the four `r2-0x72D0..7298` windows, the
///   `*(byte *)(r13 - 0x5986) & 8` test, both `FUN_8015f140` calls, the
///   `+0x900AC`/`+0x900B0`/`+0x900B4`/`+0x8FE88`/`+0x8FE8C` stores and the
///   final `FUN_80078eb0` scale.
///
/// # Arguments
/// - `this`: BG scene object.
///
/// # Side effects
/// Writes the camera cache and the effect height, and calls the curve mapper.
///
/// # Safety
/// The scene owner at `G_BG_SCENE` and every scene field read here must be
/// valid.
///
/// # Confidence
/// medium - every branch and store is literal; the field roles (effect height,
/// view scale) are inferred from the surrounding camera code.
pub unsafe fn fn_80079bf0(this: usize) {
    let scene = read_u32(G_BG_SCENE) as usize;
    let limit = crate::game::layouts::DBg::at(this as usize).unk_909c8() as i16;
    let mut local_x = crate::game::layouts::DBg::at(this as usize).unk_900ac();
    let mut local_y = read_f32(scene + 0x44) + crate::game::layouts::DBg::at(this as usize).unk_9003c();
    let mut local_w = crate::game::layouts::DBg::at(this as usize).unk_900b4();
    crate::game::layouts::DBg::at(this as usize).set_unk_8fea8(read_u32(scene + 0x38));
    crate::game::layouts::DBg::at(this as usize).set_unk_8feac(read_u32(scene + 0x3c));
    if limit == 1 {
        if read_f32(W96_F_BG_LEFT_1) < read_f32(scene + 0x38) {
            local_x -= crate::game::layouts::DBg::at(this as usize).unk_8fea0();
        }
    } else if limit == 2 {
        if read_f32(W96_F_BG_LEFT_2) < read_f32(scene + 0x38) {
            local_x -= crate::game::layouts::DBg::at(this as usize).unk_8fea0();
        }
    } else if limit == 3 && read_f32(W96_F_BG_LEFT_3) < read_f32(scene + 0x38) {
        local_x -= crate::game::layouts::DBg::at(this as usize).unk_8fea0();
    }
    let scene_x = read_f32(scene + 0x38);
    let mut effect = read_f32(W96_F_BG_EFFECT);
    // observed: the eight bounds are doubles (`lfd` from r2, 675.0 .. 5900.0)
    // compared with the single `scene_x` (`fcmpo`).
    let x = scene_x as f64;
    if (read_f64(W96_F_BG_ZONE_A0) < x && x < read_f64(W96_F_BG_ZONE_A1))
        || (read_f64(W96_F_BG_ZONE_B0) < x && x < read_f64(W96_F_BG_ZONE_B1))
        || (read_f64(W96_F_BG_ZONE_C0) < x && x < read_f64(W96_F_BG_ZONE_C1))
        || (read_f64(W96_F_BG_ZONE_D0) < x && x < read_f64(W96_F_BG_ZONE_D1))
    {
        effect = read_f32(W96_F_BG_EFFECT_HIGH);
    }
    if read_u8(SDA_BASE - 0x5986) & 8 == 0 {
        if read_f32(W96_F_BG_EFFECT) < effect {
            w96_call4_f64_ptr(
                0x8015_F140,
                effect as f64,
                read_f32(W96_F_BG_CURVE_A) as f64,
                read_f32(W96_F_BG_CURVE_A) as f64,
                read_f32(W96_F_BG_CURVE_B) as f64,
                (this + 0x900b8) as u32,
            );
        } else {
            w96_call4_f64_ptr(
                0x8015_F140,
                effect as f64,
                read_f32(W96_F_BG_CURVE_C) as f64,
                read_f32(W96_F_BG_CURVE_D) as f64,
                read_f32(W96_F_SCENE_F) as f64,
                (this + 0x900b8) as u32,
            );
        }
        local_w = read_u32(W91_F_ZERO_ALT);
        local_x += crate::game::layouts::DBg::at(this as usize).unk_900b8();
        local_y += read_f32(W91_F_ZERO_ALT) * crate::game::layouts::DBg::at(this as usize).unk_900b8();
    }
    let max_x = read_f32(W96_F_BG_MAX_X);
    if max_x < local_x {
        local_x = max_x;
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_900ac(local_x);
    crate::game::layouts::DBg::at(this as usize).set_unk_900b0(local_y);
    crate::game::layouts::DBg::at(this as usize).set_unk_900b4(local_w);
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe88(local_x);
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe8c(local_y);
    let colour_a = read_f32(G_BG_COL_A);
    let colour_b = read_f32(G_BG_COL_B);
    let camera = read_u32(G_CAMERA_OWNER);
    let extent = call1_f32(0x8007_8EB0, camera);
    let zoom = read_f32(W91_F_ONE_ALT) / extent;
    crate::game::layouts::DBg::at(this as usize).set_unk_9000c(zoom);
    let ratio = read_f32(W91_F_ONE_ALT) / zoom;
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe78(colour_a * ratio);
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe7c(colour_b * ratio);
}

// ---------------------------------------------------------------------------
// 0x8007BEF0
// ---------------------------------------------------------------------------

/// Rebuilds the scene's world and draw caches from the four area records.
///
/// The function samples `0x8005ED90` once per area, writes the min/max x and
/// z window into `+0x90A0C..+0x90A18` and `+0x909D8..+0x909E4`, publishes the
/// camera through `0x80079710`, syncs the scene owner's `+0x38..+0x4C`, and
/// clears the large per-area effect tables at `+0x1078`, `+0x89078`,
/// `+0x8F480`, `+0x8F930`, `+0x90130`, `+0x901F8` and `+0x90518`.
///
/// # Original
/// - Ghidra: `FUN_8007bef0` at `0x8007BEF0` (2272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007bef0_FUN_8007bef0.c`
/// - observed: the four `FUN_8005ed90(&local_c0, stage, area)` calls, the
///   `+0x90A0C..+0x90A18`/`+0x909D8..+0x909E4` stores, the
///   `FUN_80079710(param_1)` and `FUN_8007a6c0(param_1, stack, 1)` calls, the
///   `0x1078`/`0x89078`/`0x8F480`/`0x8F930`/`0x90130`/`0x901F8`/`0x90518`
///   clear loops, and the `0x909D4` final seed.
/// - observed: the `GQR0`/`ldexpf` guards are load-format artefacts.
///
/// # Arguments
/// - `this`: BG scene object (large, at least `0x90A1C` bytes).
///
/// # Side effects
/// Writes the scene caches and the scene owner's position/extent words, and
/// runs the camera publisher.
///
/// # Safety
/// `this` must be a writable scene object of the full size, and the stage
/// globals and scene owner must be live.
///
/// # Confidence
/// medium - every store and loop bound is literal; the sampled rectangle is
/// inferred to be the four area bounds.
pub unsafe fn fn_8007bef0(this: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0f32; 2]);
    let stage_info = read_u32(G_STAGE_INFO) as usize;
    let stage = read_u8(stage_info + 0x120e) as u32;
    let area = read_u8(stage_info + 0x1211) as u32;
    let mut min_x = read_f32(W96_F_BG_MARGIN_MIN);
    let mut max_x = read_f32(W96_F_BG_MARGIN_MAX);
    let mut max_z = max_x;
    let mut min_z = min_x;
    for _ in 0..4 {
        platform::call3(
            0x8005_ED90,
            sample.as_mut_ptr() as u32,
            stage,
            area,
        );
        let x = sample[0];
        let z = sample[1];
        if x < min_x {
            min_x = x;
        }
        if max_z < x {
            max_z = x;
        }
        if max_x < z {
            max_x = z;
        }
        if z < min_z {
            min_z = z;
        }
    }
    let zero = read_u32(W91_F_ZERO_ALT);
    crate::game::layouts::DBg::at(this as usize).set_unk_90a0c(min_x);
    crate::game::layouts::DBg::at(this as usize).set_unk_90a10(max_z);
    crate::game::layouts::DBg::at(this as usize).set_unk_90a14(max_x);
    crate::game::layouts::DBg::at(this as usize).set_unk_90a18(min_z);
    crate::game::layouts::DBg::at(this as usize).set_unk_909d8(min_x);
    crate::game::layouts::DBg::at(this as usize).set_unk_909dc(max_z);
    crate::game::layouts::DBg::at(this as usize).set_unk_909e0(max_x);
    crate::game::layouts::DBg::at(this as usize).set_unk_909e4(min_z);
    crate::game::layouts::DBg::at(this as usize).set_unk_90064(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90068(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_9006c(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_90070(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_90074(zero);
    let mut camera = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call3(
        0x8005_ED90,
        camera.as_mut_ptr() as u32,
        stage,
        area,
    );
    crate::game::layouts::DBg::at(this as usize).set_unk_90060(f32::from_bits(camera[1]));
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe54(f32::from_bits(read_u32(W96_F_SCENE_A)));
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe58(f32::from_bits(read_u32(W96_F_SCENE_B)));
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe60(f32::from_bits(zero));
    crate::platform::in_frame(0x8007_9710, || fn_80079710(this));
    if read_u8(stage_info + 0x120c) == 7 && read_u8(stage_info + 0x120d) == 6 {
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe48(crate::game::layouts::DBg::at(this as usize).unk_8fe48() + read_f32(W96_F_BG_AREA_PAD));
    }
    platform::call3(0x8007_A6C0, this as u32, camera.as_mut_ptr() as u32, 1);
    let pitch = read_f32(W70_F_PANEL_STEP);
    let scene = read_u32(G_BG_SCENE) as usize;
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe94(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_8fe8c().to_bits()));
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe90(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_8fe88().to_bits()));
    write_u32(scene + 0x38, crate::game::layouts::DBg::at(this as usize).unk_8fe88().to_bits());
    write_u32(scene + 0x3c, crate::game::layouts::DBg::at(this as usize).unk_8fe8c().to_bits());
    let width = crate::game::layouts::DBg::at(this as usize).unk_8fe78();
    crate::game::layouts::DBg::at(this as usize).set_unk_909d0(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_8fe8c().to_bits()));
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe84(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_8fe7c().to_bits()));
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe80(width);
    write_f32(scene + 0x40, width);
    let depth = crate::game::layouts::DBg::at(this as usize).unk_8fe7c();
    write_f32(scene + 0x44, depth);
    write_f32(scene + 0x48, read_f32(scene + 0x38) + pitch * width);
    write_f32(scene + 0x4c, read_f32(scene + 0x3c) - pitch * depth);
    crate::game::layouts::DBg::at(this as usize).set_unk_90023(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90024(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90025(0);
    let frame = call0_ret(0x8005_FD20);
    // observed 0x8007C0D4..0x8007C0E0: `addi r0,r3,-1` / `cntlzw` /
    // `rlwinm. 27,5,31` leaves `1` only for `frame == 1` (cntlzw(0) == 32) and
    // the `bne` skips the store for it, so the store runs for `frame != 1`.
    let age = frame.wrapping_sub(1);
    if age != 0 {
        crate::game::layouts::DBg::at(this as usize).set_unk_900a4(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_8fe8c().to_bits()));
    }
    let one = read_u32(W91_F_ONE_ALT);
    crate::game::layouts::DBg::at(this as usize).set_unk_9008c(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90088(f32::from_bits(one));
    crate::game::layouts::DBg::at(this as usize).set_unk_90094(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90098(f32::from_bits(read_u32(W96_F_BG_STATE)));
    crate::game::layouts::DBg::at(this as usize).set_unk_9009c(f32::from_bits(one));
    crate::game::layouts::DBg::at(this as usize).set_unk_900a0(f32::from_bits(one));
    crate::game::layouts::DBg::at(this as usize).set_unk_900a8(f32::from_bits(zero));
    crate::game::layouts::DBg::at(this as usize).set_unk_8fea8(read_u32(scene + 0x38));
    crate::game::layouts::DBg::at(this as usize).set_unk_8feac(read_u32(scene + 0x3c));

    for outer in 0..0x40usize {
        for middle in 0..8usize {
            let base = this + outer * 0x2200 + middle * 0x440;
            for inner in 0..8usize {
                let cell = base + inner * 0x88;
                for off in (0x1078..0x10b8).step_by(4) {
                    write_u32(cell + off, zero);
                }
                write_u16(cell + 0x10b8, 0);
                for off in (0x10bc..0x10fc).step_by(4) {
                    write_u32(cell + off, zero);
                }
                write_u16(cell + 0x10fc, 0);
            }
        }
    }
    for outer in 0..0x40usize {
        let row = this + outer * 0x190;
        for inner in 0..4usize {
            let base = row + inner * 0x64;
            for group in 0..5usize {
                let cell = base + group * 0x14;
                for off in 0..4usize {
                    write_u32(cell + 0x89078 + off * 4, zero);
                }
                write_u8(cell + 0x89088, 99);
                write_u8(cell + 0x89089, 0);
                write_u8(cell + 0x8908a, 0);
            }
        }
    }
    // observed 0x8007C388: two words cleared ahead of the first table.
    crate::game::layouts::DBg::at(this as usize).set_unk_8f478(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_8f47c(0);
    // Each table is 100 cells of 12 bytes: 96 in the unrolled loop, then the
    // last 4 at `base + 96 * 12` (observed 0x8007C46C: `mulli r5,r8,12`).
    for block in 0..6usize {
        let row = this + block * 0xc0;
        for cell in 0..16usize {
            let base = row + cell * 0xc;
            write_u32(base + 0x8f480, zero);
            write_u32(base + 0x8f484, zero);
            write_u8(base + 0x8f488, 0xff);
        }
    }
    for group in 0..4usize {
        let base = this + 0x8f900 + group * 0xc;
        write_u32(base, zero);
        write_u32(base + 4, zero);
        write_u8(base + 8, 0xff);
    }
    for block in 0..6usize {
        let row = this + block * 0xc0;
        for cell in 0..16usize {
            let base = row + cell * 0xc;
            write_u32(base + 0x8f930, zero);
            write_u32(base + 0x8f934, zero);
            write_u8(base + 0x8f938, 0xff);
        }
    }
    for group in 0..4usize {
        let base = this + 0x8fdb0 + group * 0xc;
        write_u32(base, zero);
        write_u32(base + 4, zero);
        write_u8(base + 8, 0xff);
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_90110(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_90114(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90115(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90116(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90117(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_90118(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_9011c(f32::from_bits(zero));
    crate::game::layouts::DBg::at(this as usize).set_unk_90120(f32::from_bits(zero));
    crate::game::layouts::DBg::at(this as usize).set_unk_90128(zero);
    crate::game::layouts::DBg::at(this as usize).set_unk_9012c(zero);
    for pair in 0..2usize {
        let base = this + pair * 0x28;
        // observed 0x8007C620..0x8007C6C0: four halves of five `stfs`, so ten
        // words per `0x28` pair.
        for off in 0..10usize {
            write_u32(base + 0x90130 + off * 4, zero);
        }
        for off in 0..5usize {
            write_u8(this + pair * 10 + 0x901d0 + off, 0);
            write_u8(this + pair * 10 + 0x901e4 + off, 0);
            write_u8(this + pair * 10 + 5 + 0x901d0 + off, 0);
            write_u8(this + pair * 10 + 5 + 0x901e4 + off, 0);
        }
    }
    for row in 0..0x19usize {
        let base = this + row * 0x20;
        for off in 0..8usize {
            write_u32(base + 0x901f8 + off * 4, zero);
            write_u32(base + 0x90518 + off * 4, zero);
            write_u8(this + row * 8 + 0x90838 + off, 0);
            write_u8(this + row * 8 + 0x90900 + off, 0);
        }
    }
    crate::game::layouts::DBg::at(this as usize).set_unk_909c8(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_909ca(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_909cb(0);
    crate::game::layouts::DBg::at(this as usize).set_unk_909d4(f32::from_bits(one));
}

// ---------------------------------------------------------------------------
// 0x8007E0E0
// ---------------------------------------------------------------------------

/// Returns the camera's z value corrected by the scene's height extent.
///
/// # Original
/// - Ghidra: `FUN_8007e0e0` at `0x8007E0E0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007e0e0_FUN_8007e0e0.c`
/// - observed: the `r13-0x5590` (BG colour B) factor, the scene owner's
///   `+0x3C`/`+0x44` extents, the `FUN_80078eb0(camera)` call and the
///   `*(param_1 + 0x9001C) + (dVar3 - dVar4) + (dVar2 * dVar5)` sum.
///
/// # Arguments
/// - `this`: BG scene object.
///
/// # Returns
/// The corrected z value as `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The camera and scene globals must be live.
///
/// # Confidence
/// medium - the sum is literal; the `+0x9001C` field role is inferred.
pub unsafe fn fn_8007e0e0(this: usize) -> f32 {
    let camera = read_u32(G_CAMERA_OWNER);
    let scene = read_u32(G_BG_SCENE) as usize;
    let colour_b = read_f32(G_BG_COL_B);
    let height = call1_f32(0x8007_8EB0, camera);
    // observed 0x8007E12C..0x8007E150: `fsubs` then `fmuls` then two `fadds`
    // right-to-left -- the scene delta and the height term are added first.
    crate::game::layouts::DBg::at(this as usize).unk_9001c()
        + ((read_f32(scene + 0x3c) - read_f32(scene + 0x44)) + height * colour_b)
}

// ---------------------------------------------------------------------------
// 0x800775A0
// ---------------------------------------------------------------------------

/// Reads one BG cell and optionally converts its tile id.
///
/// The cell is resolved through [`fn_80077520`] with the owner, x, y and layer
/// slots. A null cell yields `0xFFFF`; otherwise the raw halfword is returned,
/// or - when the fifth argument is set - passed through `0x80081AB0`.
///
/// # Original
/// - Ghidra: `FUN_800775a0` at `0x800775A0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800775a0_FUN_800775a0.c`
/// - observed: `puVar2 = (ushort *)FUN_80077520();`, the `0xFFFF` null result,
///   the `in_r7 == 0` test and the `FUN_80081ab0(*puVar2)` arm.
/// - observed: the export leaves `r7` unnamed; the only caller, `0x80077EB0`,
///   passes the five arguments as `(owner, x, y, layer, 0)`.
///
/// # Arguments
/// - `owner`: scene/owner forwarded to the cell lookup.
/// - `x`, `y`: cell coordinates (already shifted by the caller).
/// - `layer`: BG unit slot.
/// - `convert`: when non-zero, run the tile id through `0x80081AB0`.
///
/// # Returns
/// The tile id, or `0xFFFF` when the cell does not exist.
///
/// # Side effects
/// None beyond the lookup.
///
/// # Safety
/// `owner` and the BG manager behind it must be live.
///
/// # Confidence
/// medium - the null test and both arms are literal; `r7` is recovered from the
/// call site rather than the export.
pub unsafe fn fn_800775a0(owner: u32, x: u32, y: u32, layer: u32, convert: i32) -> u32 {
    let cell = crate::platform::in_frame(0x8007_7520, || fn_80077520(owner, x, y, layer, 0, 0));
    if cell == 0 {
        return 0xffff;
    }
    let tile = read_u16(cell) as u32;
    if convert == 0 {
        tile
    } else {
        platform::call1(0x8008_1AB0, tile)
    }
}

// ---------------------------------------------------------------------------
// 0x80077EB0
// ---------------------------------------------------------------------------

/// Builds one BG tile map and fills it from the stage tile table.
///
/// The unit model is fetched through [`W101_BG_UNIT_MODEL`]; a `0x44`-byte
/// tile map is allocated and initialised, its bounds are read from the model,
/// and every cell is sampled with [`W101_TILE_PROBE`] and written back with
/// [`W101_TILE_WRITE`]. When the unit name is one of the three `Pa1_*` names,
/// tile ids `0x1A0..0x1A4`, `0x1B0..0x1B2` and `0x1C0..0x1C2` are remapped into
/// the two `+0x8F480` / `+0x8F930` effect lists before the tile is written.
///
/// # Original
/// - Ghidra: `FUN_80077eb0` at `0x80077EB0` (924 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077eb0_FUN_80077eb0.c`
/// - observed: the `FUN_802b9240(0x44,...)` allocation, the
///   `FUN_80082410(iVar17,param_3,...,DAT_80377c48,uVar11 & 0xffff)` call, the
///   three `FUN_802e1ab4` string compares (`s_Pa1_nohara_8030f404`), the
///   `uVar16`/`uVar15` double loop and the two `+0x8F480`/`+0x8F930` block
///   writers.
/// - observed: the five GQR0 prologue `ldexpf` calls are dead.
/// - Removed: the modelled `_restgpr_20` epilogue call (`0x802DCDA4`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: scene owner holding the two effect lists at `+0x8F478`.
/// - `token`: unit token (low word of the prologue).
/// - `param_3`..`param_8`: tile-map bounds and layer words.
///
/// # Returns
/// The new tile map, or `0` when the model or allocation failed.
///
/// # Side effects
/// Allocates the tile map, writes its cells and appends to the two effect
/// lists.
///
/// # Safety
/// The BG manager, stage info and tile table must be live, and the string
/// returned by [`W101_UNIT_NAME`] must be NUL-terminated.
///
/// # Confidence
/// medium - the model fetch, allocation, bounds loop and two effect writers are
/// literal; the three name literals are read from the export's string
/// addresses.
pub unsafe fn fn_80077eb0(
    this: usize,
    token: u32,
    param_3: u32,
    param_4: u32,
    param_5: u32,
    param_6: u32,
    param_7: u32,
    param_8: u32,
) -> u32 {
    let stage_info = read_u32(G_STAGE_INFO) as usize;
    let manager = read_u32(G_BG_MANAGER);
    let stage = read_u8(stage_info + 0x120e) as u32;
    let mut tilemap = 0u32;
    if platform::call3(W101_BG_UNIT_MODEL, manager, stage, token) != 0 {
        let block = platform::call3(
            W101_ALLOC,
            0x44,
            read_u32(W70_G_ACTOR_HEAP),
            4,
        );
        if block != 0 {
            // observed: the fresh block is still in r3 (the constructor's `this`).
            tilemap = platform::call1(W101_TILEMAP_ALLOC, block);
        }
        call9(
            W101_TILEMAP_INIT,
            tilemap,
            param_3,
            param_4,
            param_5,
            param_6,
            param_7,
            param_8,
            read_u32(W101_DAT_80377C48),
            token & 0xffff,
        );
        let name = platform::call3(W101_UNIT_NAME, manager, stage, 1) as usize;
        let special = read_u8(name) != 0
            && (w101_name_eq(name, b"Pa1_nohara")
                || w101_name_eq(name, b"Pa1_nohara2")
                || w101_name_eq(name, b"Pa1_daishizen"));
        let mut row = 0u16;
        while row < read_u16(tilemap as usize + 0x32) {
            let mut column = 0u16;
            if (read_u16(tilemap as usize + 0x30) as i16) != 0 {
                let scaled_row = (row as u32 + param_4) * 0x10;
                while column < read_u16(tilemap as usize + 0x30) {
                    let mut id = platform::call5(
                        W101_TILE_PROBE,
                        this as u32,
                        (column as u32 + param_3) * 0x10 & 0xfff0,
                        scaled_row & 0xfff0,
                        token & 0xff,
                        0,
                    ) as i16;
                    if id == -1 {
                        id = 0;
                    }
                    if special
                        && ((id.wrapping_sub(0x1a0) as u16) < 5
                            || (id.wrapping_sub(0x1b0) as u16) < 3
                            || (id.wrapping_sub(0x1c0) as u16) < 3)
                    {
                        let mut count = crate::game::layouts::DBg::at(this as usize).unk_8f478() as i32;
                        let other = crate::game::layouts::DBg::at(this as usize).unk_8f47c() as i32;
                        let y = -(w101_bias_u(scaled_row + 0x10) as f32);
                        let x = w101_bias_u((column as u32 + param_3) * 0x10 + 8) as f32;
                        let tag = id as u8;
                        if (id.wrapping_sub(0x1a0) as u16) < 5
                            || (id.wrapping_sub(0x1c0) as u16) < 3
                        {
                            let glyph = if (id.wrapping_sub(0x1a0) as u16) < 5 {
                                tag.wrapping_add(0x60)
                            } else {
                                tag.wrapping_add(0x41)
                            };
                            let slot = this + count as usize * 0xc;
                            write_f32(slot + 0x8f480, x);
                            write_f32(slot + 0x8f484, y);
                            write_u8(slot + 0x8f488, glyph);
                            if count < 100 {
                                count += 1;
                            }
                            crate::game::layouts::DBg::at(this as usize).set_unk_8f478(count as u32);
                        }
                        if (id.wrapping_sub(0x1b0) as u16) < 3
                            || (id.wrapping_sub(0x1c0) as u16) < 3
                        {
                            let glyph = if (id.wrapping_sub(0x1b0) as u16) < 3 {
                                tag.wrapping_add(0x50)
                            } else {
                                tag.wrapping_add(0x40)
                            };
                            let slot = this + other as usize * 0xc;
                            write_f32(slot + 0x8f930, x);
                            write_f32(slot + 0x8f934, y);
                            write_u8(slot + 0x8f938, glyph);
                            let mut next = other;
                            if count < 100 {
                                next += 1;
                            }
                            crate::game::layouts::DBg::at(this as usize).set_unk_8f47c(next as u32);
                        }
                        id = 0;
                    }
                    platform::call4(
                        W101_TILE_WRITE,
                        tilemap,
                        column as u32,
                        row as u32,
                        // observed 0x800781F8: `rlwinm r6,r6,0,16,31` zero-extends the
                        // id to 16 bits; `id as i32` would sign-extend 0xFFFE.
                        (id as u16) as u32,
                    );
                    column += 1;
                }
            }
            row += 1;
        }
    }
    tilemap
}

// ---------------------------------------------------------------------------
// 0x8007CA90
// ---------------------------------------------------------------------------

/// Sorts the four nearby actors and publishes the two nearest into `table`.
///
/// Each of the four player slots is collected (kind `1` slots are dropped, and
/// when `this+0x90079` is `1` so are kind `3` slots). When fewer kind-`3`
/// slots exist than collected slots, the collected list is sorted through the
/// [`W101_SELECT_TABLE`] comparator, the count is stored at `table+0x30`, and
/// `table[0..0xC]` receives the pair chosen by the selector byte:
///
/// | selector | first slot | second slot |
/// |---|---|---|
/// | `0` | `[5]/[1]/[9]` | `[4]/[0]/[8]` |
/// | `1` / `3` | `[6]/[2]/[10]` | `[7]/[3]/[11]` |
/// | `2` | same as `0`, reversed |
///
/// # Original
/// - Ghidra: `FUN_8007ca90` at `0x8007CA90` (736 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ca90_FUN_8007ca90.c`
/// - observed: the `iVar7 < 4` collect loop, the `*(char *)(iVar1 + 0x90079) == '\x01'`
///   filter, `pfVar4[0xc] = fVar9`, the `(*(code *)(&PTR_LAB_802ef8b0)[param_3 & 0xff])()`
///   comparator, the four `param_3` arms and `FUN_802dcdac()`.
/// - Removed: the modelled `_restgpr_22` epilogue call (`0x802DCDAC`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: scene object (`+0x90079` selection byte).
/// - `table`: twelve-float result block; `+0x30` receives the count.
/// - `selector`: comparator/arm index.
/// - `count`: number of leading slots to consider (the export decrements it).
///
/// # Side effects
/// Writes `table[0..0xD]` and `r13-0x58B0`'s `+0x909CA` flag.
///
/// # Safety
/// The four player slots must be readable at `+0x152C`/`+0x14D4`/`+0x1530`
/// and the comparator table must hold valid pointers.
///
/// # Confidence
/// medium - the collect loop, the comparator call and all four arms are
/// literal; the float slots hold actor pointers bit-for-bit, which is kept as
/// `u32` in the local list.
pub unsafe fn fn_8007ca90(this: usize, table: usize, selector: u32, count: u32) {
    let mut slots = [0u32; 4];
    let mut kind_three = 0i32;
    let mut collected = 0i32;
    let mut index = 0usize;
    while index < 4 {
        let actor = platform::call1(W101_PLAYER_AT, index as u32);
        slots[index] = actor;
        if actor != 0 {
            let kind = read_u8(actor as usize + 0x153c);
            if kind == 1 {
                slots[index] = 0;
            }
            if kind == 3 {
                kind_three += 1;
            }
        }
        if slots[index] != 0 {
            collected += 1;
        }
        if crate::game::layouts::DBg::at(this as usize).unk_90079() == 1 && actor != 0 && read_u8(actor as usize + 0x153c) == 3 {
            slots[index] = 0;
        }
        index += 1;
    }
    // observed 0x8007cb48: `stw r30,0x30(r25)` stores the integer count.
    write_u32(table + 0x30, collected as u32);
    if kind_three < collected {
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        write_u8(camera + 0x909ca, 0);
        let mut outer = 0usize;
        while outer < 3 {
            let mut inner = outer + 1;
            while inner < 4 {
                if slots[inner] != 0 {
                    if slots[outer] == 0 {
                        slots.swap(outer, inner);
                    } else {
                        let compare = read_u32(W101_SELECT_TABLE + (selector & 0xff) as usize * 4)
                            as usize;
                        // observed 0x8007cb9c..0x8007cbcc: comparator receives the
                        // pointer values `(slots[inner], slots[outer])` in r3, r4.
                        if platform::call2(compare, slots[inner], slots[outer]) != 0 {
                            slots.swap(outer, inner);
                        }
                    }
                }
                inner += 1;
            }
            outer += 1;
        }
        let last = (count.wrapping_sub(1) & 3) as usize;
        let head = slots[0];
        let tail = slots[last];
        match selector {
            0 => {
                if head != 0 {
                    write_u32(table + 0x14, head);
                    write_f32(
                        table + 4,
                        call_f64_u32_f64(
                            W101_HEIGHT_RATIO,
                            read_f32(head as usize + 0x152c) as f64,
                            this as u32,
                        ) as f32,
                    );
                    write_u32(table + 0x24, read_u32(head as usize + 0x14d4));
                }
                if tail != 0 {
                    write_u32(table + 0x10, tail);
                    write_f32(
                        table,
                        call_f64_u32_f64(
                            W101_HEIGHT_RATIO,
                            read_f32(tail as usize + 0x152c) as f64,
                            this as u32,
                        ) as f32,
                    );
                    write_u32(table + 0x20, read_u32(tail as usize + 0x14d4));
                }
            }
            2 => {
                if tail != 0 {
                    write_u32(table + 0x14, tail);
                    write_f32(
                        table + 4,
                        call_f64_u32_f64(
                            W101_HEIGHT_RATIO,
                            read_f32(tail as usize + 0x152c) as f64,
                            this as u32,
                        ) as f32,
                    );
                    write_u32(table + 0x24, read_u32(tail as usize + 0x14d4));
                }
                if head != 0 {
                    write_u32(table + 0x10, head);
                    write_f32(
                        table,
                        call_f64_u32_f64(
                            W101_HEIGHT_RATIO,
                            read_f32(head as usize + 0x152c) as f64,
                            this as u32,
                        ) as f32,
                    );
                    write_u32(table + 0x20, read_u32(head as usize + 0x14d4));
                }
            }
            1 => {
                if head != 0 {
                    write_u32(table + 0x18, head);
                    write_f32(table + 8, read_f32(head as usize + 0x1530));
                    write_u32(table + 0x28, read_u32(head as usize + 0x14d4));
                }
                if tail != 0 {
                    write_u32(table + 0x1c, tail);
                    write_f32(table + 0x0c, read_f32(tail as usize + 0x1530));
                    write_u32(table + 0x2c, read_u32(tail as usize + 0x14d4));
                }
            }
            3 => {
                if tail != 0 {
                    write_u32(table + 0x18, tail);
                    write_f32(table + 8, read_f32(tail as usize + 0x1530));
                    write_u32(table + 0x28, read_u32(tail as usize + 0x14d4));
                }
                if head != 0 {
                    write_u32(table + 0x1c, head);
                    write_f32(table + 0x0c, read_f32(head as usize + 0x1530));
                    write_u32(table + 0x2c, read_u32(head as usize + 0x14d4));
                }
            }
            _ => {}
        }
    } else {
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        write_u8(camera + 0x909ca, 1);
    }
}

// ---------------------------------------------------------------------------
// 0x80078300
// ---------------------------------------------------------------------------

/// Ticks the 256-entry effect timer table and spawns the expired effects.
///
/// Each entry is `0x10` bytes: `u16 x` at `+0`, `u16 y` at `+2`, one word at
/// `+4`, a countdown at `+8` and a `u16` kind at `+0xC`. A non-zero countdown
/// is decremented; when it reaches zero the tile command is applied through
/// [`fn_80077860`], the owner's `+0x74` count is decremented, and effect
/// `0x239` is submitted at the converted `(x, -y)` position.
///
/// # Original
/// - Ghidra: `FUN_80078300` at `0x80078300` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078300_FUN_80078300.c`
/// - observed: the `iVar5 < 0x100` loop, the `puVar6 + 8` (0x10-byte) stride,
///   `*(int *)(puVar6 + 4) + -1`, the `FUN_80077860` call, the two
///   `CONCAT44(0x43300000,...)` conversions and
///   `FUN_80198c30(uVar7,0x239,auStack_58,0)`.
/// - observed: the GQR0 prologue only writes dead locals.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: owner object; `+0x78` is the 256-entry table, `+0x74` the live
///   effect count.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks the table, applies expired tiles, spawns effects and rewrites
/// `this+0x74`.
///
/// # Safety
/// The table at `this+0x78` must provide `0x100 * 0x10` writable bytes and the
/// effect manager must be live.
///
/// # Confidence
/// medium - the stride, countdown, conversions and call order are literal; the
/// entry field roles follow from the offsets.
pub unsafe fn fn_80078300(this: usize) {
    let mut entry = this + 0x78;
    let mut index = 0usize;
    while index < 0x100 {
        let countdown = read_i32(entry + 8);
        if countdown != 0 {
            platform::write_i32(entry + 8, countdown - 1);
            if countdown - 1 == 0 {
                crate::platform::in_frame(0x8007_7860, || fn_80077860(
                    this,
                    read_u16(entry) as u32,
                    read_u16(entry + 2) as u32,
                    read_u32(entry + 4),
                    read_u32(entry + 0xc) & 0xffff,
                ));
                crate::game::layouts::DBg::at(this as usize).set_unk_74(crate::game::layouts::DBg::at(this as usize).unk_74() - 1);
                let source = crate::platform::GuestLocal::new( [
                    w101_word(read_u16(entry) as u32, W101_D_7360) as f32,
                    w101_word(
                        (read_u16(entry + 2) as u32).wrapping_neg() ^ 0x8000_0000,
                        W101_D_7350,
                    ) as f32,
                ]);
                let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
                platform::call2(
                    W101_EFFECT_POS,
                    position.as_mut_ptr() as u32,
                    source.as_ptr() as u32,
                );
                platform::call4(
                    W101_EFFECT_PUSH,
                    read_u32(W23_G_EFFECT_MANAGER),
                    0x239,
                    position.as_mut_ptr() as u32,
                    0,
                );
            }
        }
        index += 1;
        entry += 0x10;
    }
}

// ---------------------------------------------------------------------------
// 0x80078670
// ---------------------------------------------------------------------------

/// Reports whether a nearby player is close to the camera's z line.
///
/// Four player slots are tested. A slot counts when it is active in the
/// `0x8005FC70` mask, its kind byte `+0x153C` is `6`, and either its `+0x1530`
/// height is above `camera z - r2-0x7348` with the scene scale below
/// `r2-0x7344`, or the scene scale is at/above that bound with the height above
/// `camera z - r2-0x7340`.
///
/// # Original
/// - Ghidra: `FUN_80078670` at `0x80078670` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80078670_FUN_80078670.c`
/// - observed: the `iVar5 < 4` loop, `uVar3 = FUN_8005fc70()`,
///   `*(char *)(iVar4 + 0x153c) == '\x06'`, the two `+0x1530` compares and
///   `FUN_802dcdc0(uVar6)`.
/// - observed: all six `ldexpf` calls are dead (their results are discarded),
///   so the GQR0 branches carry no data.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: scene object; `+0x9000C` is the scale compared with the middle
///   bound.
///
/// # Returns
/// `1` when at least one slot matched, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player objects and the camera owner (`r13-0x5880`) must be readable at
/// the offsets used.
///
/// # Confidence
/// medium - every comparison and the mask test are literal; the three `r2`
/// offsets are kept by name because their exact values are data.
pub unsafe fn fn_80078670(this: usize) -> u32 {
    let active = call0_ret(W101_PLAYER_MASK);
    let high = read_f32(W101_F_7348) as f64;
    let split = read_f32(W101_F_7344) as f64;
    let low = read_f32(W101_F_7340) as f64;
    // observed 0x800786EC: r13-0x5880, the BG scene, not the dBg_c at r13-0x58B0.
    let camera = read_u32(G_BG_SCENE) as usize;
    let camera_z = read_f32(camera + 0x3c) as f64;
    let scale = crate::game::layouts::DBg::at(this as usize).unk_9000c() as f64;
    let mut result = 0u32;
    let mut index = 0u32;
    while index < 4 {
        let player = platform::call1(W101_PLAYER_AT, index) as usize;
        if player == 0 || active & 0xff & (1 << index) == 0 {
            index += 1;
            continue;
        }
        if read_u8(player + 0x153c) != 6 {
            index += 1;
            continue;
        }
        let height = read_f32(player + 0x1530) as f64;
        if camera_z - high < height && scale < split {
            result = 1;
        } else if scale >= split && camera_z - low < height {
            // observed 0x8007871C..24: `fcmpo` + `cror 2,1,2` (gt|eq) + `bc 4,2`
            // keeps this arm only when scale >= split.
            result = 1;
        }
        index += 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x80077860
// ---------------------------------------------------------------------------

/// Applies one tile command to the model's tile map.
///
/// The command kind `2` is upgraded to `4` when the game is in a special mode,
/// the target cell is located through [`W101_TILE_CELL`], and the kind is then
/// resolved through [`W101_TILE_ID`]. An invalid id (`0xFFFF`) only patches the
/// two command bits (`0x8A` clears `0x400`, `0x8B` sets it); a valid id is
/// stored and mirrored into the stage tile table.
///
/// # Original
/// - Ghidra: `FUN_80077860` at `0x80077860` (288 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077860_FUN_80077860.c`
/// - observed: `if ((param_5 == 2) && (iVar2 = FUN_800d87b0(...), iVar2 != 0)) param_5 = 4;`,
///   `FUN_80077520(iVar1,uVar5,param_3,param_4 & 0xff,local_24,1)`,
///   `FUN_80081900(*puVar3,local_28)`, the `0x8a`/`0x8b` bit patches,
///   `*puVar3 = uVar4;` and the `FUN_80083380(...)` mirror.
/// - Removed: the modelled `_restgpr_26` epilogue call (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: model owner; `+0x90A40 + n*4` are the tile maps.
/// - `token`: tile token (low word of the prologue).
/// - `param_3`: x coordinate.
/// - `param_4`: y coordinate (its low byte is the map index).
/// - `kind`: tile command kind.
///
/// # Side effects
/// Writes the tile cell and, for valid ids, the stage tile table.
///
/// # Safety
/// The model, its tile-map table and the stage info (`r13-0x54B8`) must be live.
///
/// # Confidence
/// medium - the kind upgrade, cell lookup, bit patches and mirror are literal;
/// the local `local_24` block is the cell lookup's nine-word out-array.
pub unsafe fn fn_80077860(this: usize, token: u32, param_3: u32, param_4: u32, kind: u32) {
    let mut kind = kind;
    if kind == 2 && platform::call2(W101_MODE_TEST, read_u32(W101_G_5680), 0) != 0 {
        kind = 4;
    }
    let mut out = crate::platform::GuestLocal::new( [0u32; 9]);
    let cell = platform::call6(
        W101_TILE_CELL,
        this as u32,
        token,
        param_3,
        param_4 & 0xff,
        out.as_mut_ptr() as u32,
        1,
    ) as usize;
    if out[0] == 0 {
        return;
    }
    let mut probe = crate::platform::GuestLocal::<u16>::new( 0u16);
    if platform::call2(W101_CELL_TEST, read_u16(cell) as u32, (probe.as_mut_ptr() as *mut u16) as u32) != 0 {
        platform::call4(
            W101_TILE_APPLY,
            this as u32,
            token,
            param_3,
            param_4,
        );
    }
    let id = platform::call1(W101_TILE_ID, kind) as u16;
    if id == 0xffff {
        if kind == 0x8a {
            write_u16(cell, read_u16(cell) & 0x3ff);
        } else if kind == 0x8b {
            write_u16(cell, read_u16(cell) | 0x400);
        }
    } else {
        write_u16(cell, id);
        // observed: `r6` still holds the id (`rlwinm r6,r3,0,16,31`) and
        // `0x80083380` stores it (`sthx r6`).
        platform::call4(
            W101_TILE_STORE,
            read_u32(this + param_4 as usize * 4 + 0x90a40),
            token >> 4 & 0xfff,
            param_3 >> 4 & 0xfff,
            id as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x80077B40
// ---------------------------------------------------------------------------

/// Builds the three BG tile maps and the overlay node for one stage layer.
///
/// The map spans are derived from the four position floats at `+0x8FE64`,
/// `+0x8FE68`, `+0x8FE6C` and `+0x8FE70`, rounded up to whole 16-unit cells.
/// The three maps are stored at `+0x90A40..+0x90A4C`; the third one also
/// allocates a `0x28`-byte overlay node whose vtable is re-tagged to
/// `0x8030FE20`.
///
/// # Original
/// - Ghidra: `FUN_80077b40` at `0x80077B40` (568 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077b40_FUN_80077b40.c`
/// - observed: the `(uVar8 & 0xf) == 0` / `>> 4 & 0xfff` rounding, the
///   `r13-0x5478` extra two columns, the three `FUN_80077eb0(...)` calls, the
///   `FUN_802b9240(0x28,...)` allocation, the two vtable stores and
///   `FUN_800833e0(puVar5,...)`.
///
/// # Arguments
/// - `this`: stage object holding the four bounds and the three map slots.
///
/// # Side effects
/// Allocates the maps and the overlay node and writes the three slots.
///
/// # Safety
/// `this+0x8FE64..+0x90A50` must be readable/writable and the allocator must
/// return `0x28` writable bytes.
///
/// # Confidence
/// medium - all four rounding branches and the three calls are literal; the
/// vtable/allocator roles are inferred from the `0x802FE488`/`0x8030FE20`
/// constants.
pub unsafe fn fn_80077b40(this: usize) {
    platform::call2(W101_SUB_RESET, (this + 0x90a50) as u32, read_u32(W101_DAT_80377C50));
    let top = crate::game::layouts::DBg::at(this as usize).unk_8fe6c();
    // observed: `fctiwz` feeds both span words, so the conversion is signed
    // before the `rlwinm` rounding below.
    let mut span_x =
        (crate::game::layouts::DBg::at(this as usize).unk_8fe68() - crate::game::layouts::DBg::at(this as usize).unk_8fe64()) as i32 as u32;
    // `fctiwz` + `lwz`: a signed 32-bit conversion.
    let origin_x = (crate::game::layouts::DBg::at(this as usize).unk_8fe64() * read_f32(W101_F_7358)) as i32 as u32;
    let mut span_z = (top - crate::game::layouts::DBg::at(this as usize).unk_8fe70()) as i32 as u32;
    if span_x & 0xf == 0 {
        span_x = (span_x >> 4) & 0xfff;
    } else {
        span_x = ((span_x >> 4) & 0xfff) + 1;
    }
    if span_z & 0xf == 0 {
        span_z = (span_z >> 4) & 0xfff;
        if (top as i32) & 0xf != 0 {
            span_z += 1;
        }
        if (crate::game::layouts::DBg::at(this as usize).unk_8fe70() as i32) & 0xf != 0 {
            span_z += 1;
        }
    } else {
        span_z = ((span_z >> 4) & 0xfff) + 1;
    }
    let mut origin_x = origin_x;
    if read_i32(G_GAME_MODE) == 0 {
        span_x += 2;
        origin_x = origin_x.wrapping_sub(1);
    }
    let origin_z = ((-top * read_f32(W101_F_7358)) as i32) - 1;
    let height = span_z + 2;
    let first = call8(
        W101_TILEMAP_BUILD,
        this as u32,
        0,
        origin_x & 0xffff,
        origin_z as u32 & 0xffff,
        span_x,
        height,
        0,
        4,
    );
    crate::game::layouts::DBg::at(this as usize).set_unk_90a40(first);
    if platform::call2(W101_LAYER_PRESENT, this as u32, 1) != 0 {
        let second = call8(
            W101_TILEMAP_BUILD,
            this as u32,
            1,
            origin_x & 0xffff,
            origin_z as u32 & 0xffff,
            span_x,
            height,
            0x7f,
            3,
        );
        crate::game::layouts::DBg::at(this as usize).set_unk_90a44(second);
    }
    if platform::call2(W101_LAYER_PRESENT, this as u32, 2) != 0 {
        let third = call8(
            W101_TILEMAP_BUILD,
            this as u32,
            2,
            origin_x & 0xffff,
            origin_z as u32 & 0xffff,
            span_x,
            height,
            3,
            0xffff_ffff,
        );
        crate::game::layouts::DBg::at(this as usize).set_unk_90a48(third);
        let node = platform::call3(
            W101_ALLOC,
            0x28,
            read_u32(W70_G_ACTOR_HEAP),
            4,
        ) as usize;
        if node != 0 {
            // observed: the fresh node is still in r3 (the constructor's `this`).
            platform::call1(W101_SUB_CTOR_A, node as u32);
            // observed 0x80077D20 `lis r4,0x8030` + 0x80077D28 `addi r4,r4,-7032` (0xE488 is
            // sign-extended, so this is 0x802FE488), stored at 0x80077D2C.
            write_u32(node, W101_VT_802FE488 as u32);
            platform::call1(W101_SUB_CTOR_B, (node + 8) as u32);
            write_u32(node + 0x24, 0);
            write_u32(node, W101_VT_8030FE20 as u32);
        }
        crate::game::layouts::DBg::at(this as usize).set_unk_90a4c(node as u32);
        platform::call3(
            W101_OVERLAY_SETUP,
            node as u32,
            crate::game::layouts::DBg::at(this as usize).unk_90a48(),
            read_u32(W70_G_ACTOR_HEAP),
        );
    }
}


// ---------------------------------------------------------------------------
// 0x80077730
// ---------------------------------------------------------------------------

/// Decodes one packed tile coordinate into the three words the tile writer
/// needs.
///
/// The `x` word contributes three fields: bits `4..7` are the in-cell column,
/// bits `8..11` the in-cell row (shifted left twice into the layer index) and
/// the low nibble of `token >> 4` supplies the cell row inside the BG layer.
/// The sum is the flat layer index. The layer word at that index is read
/// through the BG scene, the mask value is selected with the `token` nibble and
/// the flat index is returned truncated to 16 bits.
///
/// # Original
/// - Ghidra: `FUN_80077730` at `0x80077730` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077730_FUN_80077730.c`
/// - observed: `iVar2 = (param_3 & 0xf00) * 4 + (param_3 >> 4 & 0xf) +
///   (extraout_r4 >> 4 & 0x1f0);`, the
///   `FUN_80082120(*(r13-0x5880), *(u8*)(*(r13-0x54B8)+0x120E), iVar2)` read,
///   `FUN_800834b0(extraout_r4 >> 4 & 0xf)` and the three stores through
///   `param_5`/`param_6`/`param_7`.
/// - observed: `FUN_802dcd74` is `__savegprlr_27`, which preserves `r3`/`r4`;
///   the printed `extraout_r4` is therefore the incoming `r4` (`token`), not a
///   callee result.
/// - observed: the fourth argument of `FUN_80082120` is the unit index; the
///   decompiler left it unprinted, but the sibling `0x80082140` site in
///   `0x800777b0` shows the same unprinted register carrying the `layer` word.
///
/// # Arguments
/// - `_this`: unused first register (`r3`); kept for call-site parity with
///   [`fn_80077860`].
/// - `token`: tile token; bits `4..8` select the cell row and bits `4..7` the
///   mask entry.
/// - `x`: packed column word (bits `4..11` are used).
/// - `layer`: BG layer/unit index handed to the layer read.
/// - `out_tile`: receives the 16-bit layer value.
/// - `out_mask`: receives [`tile_mask_value`] of the token nibble.
/// - `out_index`: receives the flat layer index, truncated to 16 bits.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `u16` stores through the out pointers.
///
/// # Safety
/// The BG scene (`r13-0x5880`) and stage info (`r13-0x54B8`) must be live, and
/// the three out pointers must be writable.
///
/// # Confidence
/// medium - the index arithmetic, the two callees and the three stores are
/// literal; only the unprinted unit argument is inferred from the sibling call
/// site.
pub unsafe fn fn_80077730(
    _this: u32,
    token: u32,
    x: u32,
    layer: u32,
    out_tile: usize,
    out_mask: usize,
    out_index: usize,
) {
    let index = (x & 0xf00) * 4 + ((x >> 4) & 0xf) + ((token >> 4) & 0x1f0);
    let scene = read_u32(G_BG_SCENE);
    let stage = read_u8(read_u32(G_STAGE_INFO) as usize + 0x120e) as u32;
    write_u16(
        out_tile,
        crate::resource::course::bg_layer_u16(scene as usize, stage, index, layer),
    );
    write_u16(out_mask, tile_mask_value((token >> 4) & 0xf));
    write_u16(out_index, index as u16);
}

// ---------------------------------------------------------------------------
// 0x80077810
// ---------------------------------------------------------------------------

/// Reports whether the decoded tile and its mask overlap.
///
/// The two `u16` results of [`fn_80077730`] are ANDed; the export turns the
/// zero test into a shift (`-(uint)(a & b) >> 31`), which is `1` for any
/// non-zero pair and `0` when either word is zero.
///
/// # Original
/// - Ghidra: `FUN_80077810` at `0x80077810` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077810_FUN_80077810.c`
/// - observed: `FUN_80077730();` followed by
///   `return -(uint)(local_6 & local_8) >> 0x1f;`, where `local_8`/`local_6`
///   are the first two out words of the callee.
///
/// # Arguments
/// - `this`, `token`, `x`, `layer`: forwarded unchanged to [`fn_80077730`].
///
/// # Returns
/// `1` when the tile word and mask word share a bit, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same requirements as [`fn_80077730`].
///
/// # Confidence
/// medium - the call and the shift test are literal; the identity of the two
/// locals as the first two out words is inferred from their position.
pub unsafe fn fn_80077810(this: u32, token: u32, x: u32, layer: u32) -> u32 {
    let mut tile = crate::platform::GuestLocal::<u16>::new( 0u16);
    let mut mask = crate::platform::GuestLocal::<u16>::new( 0u16);
    let mut index = crate::platform::GuestLocal::<u16>::new( 0u16);
    crate::platform::in_frame(0x8007_7730, || fn_80077730(
        this,
        token,
        x,
        layer,
        (tile.as_mut_ptr() as *mut u16) as usize,
        (mask.as_mut_ptr() as *mut u16) as usize,
        (index.as_mut_ptr() as *mut u16) as usize,
    ));
    ((*tile & *mask) != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x80077700
// ---------------------------------------------------------------------------

/// Forwards a cell request and returns the second word of the callee's pair.
///
/// `0x80077650` normalises the cell index and re-stores the tile id; it returns
/// its `r3`/`r4` pair, and this wrapper returns the low word (`r4`), which the
/// callers at `0x80070C60` and `0x801260F0` use as the test result.
///
/// # Original
/// - Ghidra: `FUN_80077700` at `0x80077700` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80077700_FUN_80077700.c`
/// - observed: `FUN_80077650(); return extraout_r4;`
/// - observed: the callers `FUN_80070c60` and `FUN_801260f0` pass
///   `(owner, x, y, mode)` and consume the returned word.
///
/// # Arguments
/// - `this`: scene/owner forwarded to `0x80077650`.
/// - `x`, `y`: quantised cell coordinates.
/// - `mode`: forwarded test argument.
///
/// # Returns
/// The low word of the `0x80077650` result pair.
///
/// # Side effects
/// The callee updates the BG cell array and the tile masks.
///
/// # Safety
/// `this` must be a live scene object and the cell tables must be initialised.
///
/// # Confidence
/// medium - the call, the returned register and all four argument names are
/// literal at the two call sites; the export itself prints the callee without
/// arguments.
pub unsafe fn fn_80077700(this: u32, x: u32, y: u32, mode: u32) -> u32 {
    let pair = w109_call4_u64(W109_CALL_80077650, this, x, y, mode);
    pair as u32
}

// ---------------------------------------------------------------------------
// 0x8007A6C0
// ---------------------------------------------------------------------------

/// Recomputes one scroll layer's screen rectangle and its depth offsets.
///
/// The body tracks the camera zoom (`+0x9000C`), converts the BG colours into
/// the layer's x/z spans (`+0x8FE78`/`+0x8FE7C`), and uses the two scene bounds
/// plus the camera-relative point to pick the x target (`+0x8FE88`). The z
/// target (`+0x8FE8C`) is chosen from the camera depth and the two trigger
/// snaps ([`fn_8007bba0`]/[`fn_8007bbf0`] are reached from the sibling body
/// `0x8007AC40`, not from here). Two row sorts and the rectangle clamp finish
/// the frame.
///
/// # Original
/// - Ghidra: `FUN_8007a6c0` at `0x8007A6C0` (1200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007a6c0_FUN_8007a6c0.c`
/// - observed: `uVar21 = FUN_802dcd70();` (the `r3`/`r4` save pair), the
///   `FUN_800791d0`/`FUN_80078eb0`/`FUN_80078a70`/`FUN_80078c10`/`FUN_800789a0`
///   bounds, the `+0x900C6`/`+0x900C4` flag pair, the two
///   `FUN_8005F900`-free depth branches through `FUN_8007e0e0`, the
///   `FUN_8007ca90` row sorts and the `FUN_8007cd70` clamp.
/// - observed: the `unaff_GQR0` prologue only writes dead locals.
/// - Removed: the modelled `_restgpr_26` epilogue call (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `scene`: the BG scene record (`+0x90000..+0x900C6`).
/// - `point`: two readable floats, the camera-relative point.
/// - `param_3`: non-zero selects the direct z store instead of the smoother.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the layer rectangle, the zoom and the two depth accumulators, then
/// sorts both row tables and clamps the destination rectangle.
///
/// # Safety
/// `scene` must be writable through `+0x90120`, `point` must hold two floats,
/// and the scene/camera globals must be live.
///
/// # Confidence
/// medium - every store, branch and call is literal; the comma-operator chains
/// are rewritten as nested `if`s, and the roles of `+0x8FE44`/`+0x8FE48` as the
/// camera x/z are inferred from the neighbouring draw bodies.
pub unsafe fn fn_8007a6c0(scene: usize, point: usize, param_3: u32) {
    let manager = read_u32(G_BG_SCENE) as usize;
    let camera_init = read_u32(G_CAMERA_OWNER) as usize;
    let colour_a = read_f32(G_BG_COL_A);
    let colour_b = read_f32(G_BG_COL_B);
    if read_u8(camera_init + 0x909ca) == 0 {
        // observed 0x8007a748: passes `camera` (`*(r13-0x58b0)`), not `scene`.
        platform::call1(W109_CALL_800791D0, camera_init as u32);
        let zoom = read_f32(scene + 0x90010);
        if read_f32(W91_F_ZERO_ALT) < zoom {
            let mgr = read_u32(G_BG_SCENE) as usize;
            let camera = read_u32(G_CAMERA_OWNER);
            let extent = read_f32(mgr + 0x34);
            let scale = call1_f32(W109_CALL_80078EB0, camera);
            let one = read_f32(W91_F_ONE_ALT);
            let correction = extent * ((one / zoom) - (one / scale));
            let scale2 = call1_f32(W109_CALL_80078EB0, camera);
            write_f32(scene + 0x9000c, (one / scale2) + correction);
        }
        let zoom = read_f32(scene + 0x9000c);
        let half = read_f32(W109_F_HALF);
        let inverse = read_f32(W91_F_ONE_ALT) / zoom;
        write_f32(scene + 0x90088, zoom);
        write_f32(scene + 0x9009c, zoom);
        let span_x = colour_a * inverse;
        let span_z = colour_b * inverse;
        write_f32(scene + 0x8fe78, span_x);
        let half_span_x = half * span_x;
        write_f32(scene + 0x8fe7c, span_z);
        let widened = call1_f32(W109_CALL_80078A70, scene as u32);
        let right = call1_f32(W109_CALL_80078C10, scene as u32);
        let right_inner = right - span_x;
        let ceiling = read_f32(scene + 0x90038);
        let mut horizontal = true;
        let mut vertical = true;
        let bottom = span_z + read_f32(scene + 0x9003c);
        let left = call1_f32(W109_CALL_800789A0, scene as u32);
        write_u32(scene + 0x8fea8, read_u32(manager + 0x38));
        let span_z_cur = read_f32(scene + 0x8fe7c);
        let point_y = read_f32(point + 4);
        let point_x = read_f32(point);
        let camera_x = read_f32(scene + 0x8fe44);
        write_u32(scene + 0x8feac, read_u32(manager + 0x3c));
        let camera_z = read_f32(scene + 0x8fe48);
        write_f32(scene + 0x90060, point_y);
        let probe_z = (point_y + half * span_z_cur) - camera_z;
        let probe_x = (point_x + camera_x) - half_span_x;
        let mut hit_x = probe_x;
        if read_u32(G_GAME_MODE) == 2 {
            let info = read_u32(G_STAGE_INFO) as usize;
            let special = read_u8(info + 0x120c) == 1
                && read_u8(info + 0x120d) == 0x17
                && read_u8(info + 0x120e) == 0;
            if special && (read_u16(scene + 0x909c8) as i16) == 0 {
                if probe_x < widened {
                    hit_x = widened;
                } else if right_inner < probe_x {
                    hit_x = right_inner;
                }
            }
        } else if probe_x < widened {
            hit_x = widened;
        } else if right_inner < probe_x {
            hit_x = right_inner;
        }
        let mut hit_z = probe_z;
        if probe_z < bottom {
            hit_z = bottom;
        } else if ceiling < probe_z {
            hit_z = ceiling;
        }
        if read_u8(scene + 0x900c6) != 0 {
            let kind = read_u8(scene + 0x900c4);
            if kind == 0 {
                horizontal = false;
                vertical = false;
            } else if kind == 1 {
                horizontal = false;
                vertical = true;
            } else if kind == 2 {
                horizontal = true;
                vertical = false;
            }
        }
        if horizontal {
            write_f32(scene + 0x8fe88, hit_x);
        }
        if vertical {
            let corrected = call1_f32(W109_CALL_8007E0E0, scene as u32);
            if read_f32(W91_F_NO_LIMIT) < corrected {
                let far = read_f32(read_u32(G_BG_SCENE) as usize + 0x3c);
                let corrected2 = call1_f32(W109_CALL_8007E0E0, scene as u32);
                if far <= corrected2 {
                    let corrected3 = call1_f32(W109_CALL_8007E0E0, scene as u32);
                    if corrected3 < hit_z
                        && platform::call1(W109_CALL_80078540, scene as u32) == 0
                    {
                        hit_z = call1_f32(W109_CALL_8007E0E0, scene as u32);
                    }
                }
            }
            let limit = if param_3 != 0 {
                true
            } else {
                let corrected = call1_f32(W109_CALL_8007E0E0, scene as u32);
                corrected <= read_f32(W91_F_NO_LIMIT)
            };
            if limit {
                write_f32(scene + 0x8fe8c, hit_z);
            } else {
                // observed 0x8007a9f0: `bl 0x8015f470` (not 0x8015f480).
                call_f64x2_ptr(
                    0x8015_F470,
                    hit_z as f64,
                    read_f32(W109_F_16) as f64,
                    (scene + 0x8fe8c) as u32,
                );
            }
        }
        let mode = read_u8(scene + 0x900fe);
        if mode == 1 || mode == 4 {
            write_f32(
                scene + 0x8fe88,
                (left + half * read_f32(scene + 0x8fea0)) - half * read_f32(scene + 0x8fe78),
            );
        }
        if read_u8(scene + 0x900fe) == 6 {
            write_f32(
                scene + 0x8fe8c,
                read_f32(scene + 0x8fe70) + read_f32(scene + 0x8fe7c),
            );
        }
        write_f32(scene + 0x8fe44, camera_x);
        write_f32(scene + 0x8fe48, camera_z);
        if read_u8(scene + 0x900c6) == 0 {
            write_u32(scene + 0x900ac, read_u32(scene + 0x8fe88));
            write_u32(scene + 0x900b0, read_u32(scene + 0x8fe8c));
        }
        if read_u8(scene + 0x90117) != 0 {
            write_f32(
                scene + 0x8fe88,
                read_f32(scene + 0x9011c) - half * read_f32(scene + 0x8fe78),
            );
            write_f32(
                scene + 0x8fe8c,
                read_f32(scene + 0x90120) + read_f32(scene + 0x8fe7c),
            );
        }
    }
    crate::platform::in_frame(0x8007_CA90, || fn_8007ca90(
        scene,
        scene + 0x909d8,
        read_u8(scene + 0x90079) as u32,
        1,
    ));
    crate::platform::in_frame(0x8007_CA90, || fn_8007ca90(
        scene,
        scene + 0x909d8,
        read_u8(scene + 0x9007a) as u32,
        1,
    ));
    if read_u8(read_u32(G_CAMERA_OWNER) as usize + 0x909ca) == 0 {
        crate::platform::in_frame(0x8007_CD70, || fn_8007cd70(scene, scene + 0x90a0c, scene + 0x909d8, 1));
    }
}

// ---------------------------------------------------------------------------
// 0x80079E80
// ---------------------------------------------------------------------------

/// Advances one stage-scroll tile walk and its two facing angles.
///
/// The body reads a course-section record through `0x800D90C0`, walks the tile
/// table at `stageObject+0x3C` while the player is outside the current cell,
/// and derives two angles from the segment between the current and previous
/// cell corners. Each angle is smoothed (or stored directly when the walk has
/// not started) and then drives the scene's matrix position through the
/// `0x80237C40`/`0x80237BD0` pair. The last block clamps the depth window to
/// the scene bounds and the four players, and rebuilds the two BG spans.
///
/// # Original
/// - Ghidra: `FUN_80079e80` at `0x80079E80` (2072 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80079e80_FUN_80079e80.c`
/// - observed: `iVar12 = FUN_802dcd6c();` (the save helper leaves `r3` as the
///   scene), the `FUN_800d90c0` record, the `0x14D` tile-advance guard, the
///   `FUN_80170980` normalisations, the two `0x801611c0` angles, the
///   `0x8015f200` smoothers, the four `0x80237C40`/`0x80237BD0` calls, the
///   `FUN_8005f900` four-player scan and `FUN_802dcdb8()`.
/// - observed: the `unaff_GQR0`/`unaff_GQR3` prologue only fills dead locals;
///   the `s16` angles are the same `1/256`-turn values [`fn_8007ffa0`] uses.
/// - Removed: the modelled `_restgpr_25` epilogue call (`0x802DCDB8`).
///   it only restores registers.
///
/// # Arguments
/// - `scene`: the BG scene record (`+0x900AC..+0x900FD`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the tile index/phase, writes the two angles and the matrix
/// position, and refreshes `+0x8FE78`/`+0x8FE7C`/`+0x8FE80`/`+0x8FE88`/
/// `+0x8FE8C` plus the manager copy at `+0x8FEA8`.
///
/// # Safety
/// The scene, the stage object at `r13-0x57E8`, the stage info and the camera
/// owner must all be live; `record` must point at six readable halfwords.
///
/// # Confidence
/// low - every branch, offset and call is literal; the two angles come from the
/// `CONCAT22`/GQR3 paired-single idiom, transcribed as `s16 * (1/256)` like
/// [`fn_8007ffa0`], and the `local_b8` point block is traced by position because
/// `0x801C1650` does not name its fields.
pub unsafe fn fn_80079e80(scene: usize) {
    let manager = read_u32(G_BG_SCENE) as usize;
    let extent_x = read_f32(manager + 0x40) as f64;
    let extent_y = read_f32(manager + 0x44) as f64;
    let record = platform::call1(
        W109_CALL_800D90C0,
        read_u8(scene + 0x900c0) as u32,
    ) as usize;
    let info = read_u32(G_STAGE_INFO) as usize;
    let stage = read_u32(G_STAGE_OBJECTS) as usize
        + read_u8(info + 0x120e) as usize * 0x3b0;
    let stage = if read_u32(stage + 0x2c) == 0 { 0 } else { stage };
    let left = call1_f32(W109_CALL_80078A70, scene as u32) as f64;
    let right = call1_f32(W109_CALL_80078C10, scene as u32) as f64 - extent_x;
    let ceiling = read_f32(scene + 0x90038) as f64;
    let floor = extent_y + read_f32(scene + 0x9003c) as f64;
    let mut horizontal = true;
    let mut vertical = true;
    if read_u8(info + 0x120c) == 1
        && read_u8(info + 0x120d) == 0x17
        && read_u8(info + 0x120e) == 0
    {
        platform::call1(W109_CALL_80079BF0, scene as u32);
    } else if read_u8(W69_G_PAUSE_FLAGS) & 8 == 0 && read_u8(scene + 0x900fc) == 0 {
        let mut tile = read_u32(stage + 0x3c) as usize + read_u16(record + 2) as usize * 0x10;
        if read_u8(scene + 0x900fd) != 0 {
            let mut guard = 0x14du32;
            'advance: loop {
                for _ in 0..3 {
                    if read_u8(scene + 0x90079) == 0 {
                        let index = read_u32(scene + 0x900ec) as usize;
                        let raw = read_u16(tile + index * 0x10) as i16 as i32 as u32;
                        if (read_f32(scene + 0x900ac) as f64) <= w101_bias(raw as u32) {
                            break 'advance;
                        }
                        write_u32(scene + 0x900ec, read_u32(scene + 0x900ec) + 1);
                    }
                }
                guard -= 1;
                if guard == 0 {
                    break 'advance;
                }
            }
        }
        let zero = read_f32(W91_F_ZERO_ALT);
        let saved_x = read_f32(scene + 0x900ac);
        let saved_z = read_f32(scene + 0x900b0);
        write_u8(scene + 0x900fd, 0);
        if read_u32(scene + 0x900f0) < 999 {
            let index = read_u32(scene + 0x900ec) as usize * 0x10;
            let cell_x = w101_bias(read_u16(tile + index) as i16 as i32 as u32) as f32;
            let cell_z = -(w101_bias(read_u16(tile + index + 2) as i16 as i32 as u32) as f32);
            let mut previous_x = saved_x;
            let mut previous_z = saved_z;
            if read_u32(scene + 0x900ec) > 0 {
                previous_x =
                    w101_bias(read_u16(tile + index - 0x10) as i16 as i32 as u32) as f32;
                previous_z =
                    -(w101_bias(read_u16(tile + index - 0x0e) as i16 as i32 as u32) as f32);
            }
            let mut segment = crate::platform::GuestLocal::new( [cell_x - previous_x, cell_z - previous_z, 0.0f32]);
            platform::call1(
                W109_CALL_80170980,
                segment.as_mut_ptr() as u32,
            );
            let mut direction = crate::platform::GuestLocal::new( [cell_x - saved_x, cell_z - saved_z, 0.0f32]);
            platform::call1(
                W109_CALL_80170980,
                direction.as_mut_ptr() as u32,
            );
            let dx = direction[0] as f64;
            let dz = direction[1] as f64;
            // observed: `fmuls`/`fmuls`/`fadds` of `+0x50` and `+0x58` (the
            // normalised third component) in single precision.
            let squared = direction[0] * direction[0] + direction[2] * direction[2];
            let length = call1_f64(W107_CALL_802BE470, squared as f64);
            let angle_x = call2_f64_i32(
                W109_CALL_801611C0,
                dz,
                length,
            ) as i16;
            // observed: `lfs f1,0x50(r1)` / `lfs f2,0x58(r1)`.
            let angle_z = call2_f64_i32(W109_CALL_801611C0, dx, direction[2] as f64) as i16;
            if (read_u32(scene + 0x900f0) == 0 && read_u32(scene + 0x900ec) < 2)
                || read_u8(scene + 0x900c1) != 0
            {
                write_u16(scene + 0x900f8, angle_x as u16);
                write_u16(scene + 0x900fa, angle_z as u16);
            } else {
                platform::call5(
                    W109_CALL_8015F200,
                    (scene + 0x900f8) as u32,
                    angle_x as i32 as u32,
                    0x3c,
                    0xfa,
                    1,
                );
                platform::call5(
                    W109_CALL_8015F200,
                    (scene + 0x900fa) as u32,
                    angle_z as i32 as u32,
                    0x3c,
                    0xfa,
                    1,
                );
            }
            // observed 0x8007A294..0x8007A338: `lha`/`sth` then `psq_l` through GQR3,
            // which reads the halfword back unsigned; the scale is one `fmuls`.
            let first = read_u16(scene + 0x900f8);
            let second = read_u16(scene + 0x900fa);
            let unit = read_f32(W109_F_ANGLE);
            let radians = |angle: u16| (unit * angle as f32) as f64;
            let cos_first = call1_f64(W109_CALL_80237C40, radians(first));
            let sin_second = call1_f64(W109_CALL_80237BD0, radians(second));
            let step_x = (cos_first * sin_second) as f32;
            let sin_first = call1_f64(W109_CALL_80237BD0, radians(first)) as f32;
            let cos_first2 = call1_f64(W109_CALL_80237C40, radians(first));
            let cos_second = call1_f64(W109_CALL_80237C40, radians(second));
            let step_z = (cos_first2 * cos_second) as f32;
            call4_f64_ptr(
                W109_CALL_8015F140,
                read_f32(tile + index + 4) as f64,
                read_f32(W91_F_ONE_ALT) as f64,
                read_f32(tile + index + 8) as f64,
                read_f32(W109_F_0_0001) as f64,
                (scene + 0x900b8) as u32,
            );
            write_u32(scene + 0x900b4, read_u32(W91_F_ZERO_ALT));
            write_f32(
                scene + 0x900ac,
                read_f32(scene + 0x900ac) + step_x * read_f32(scene + 0x900b8),
            );
            write_f32(
                scene + 0x900b0,
                read_f32(scene + 0x900b0) + sin_first * read_f32(scene + 0x900b8),
            );
            let mut probe = crate::platform::GuestLocal::new( [cell_x, cell_z, 0.0f32]);
            // observed: `0x801C1650` leaves the squared distance in `f1` and
            // `0x802BE470` takes it from there; the magnitude is not stored.
            let squared = call2_f32(
                W109_CALL_801C1650,
                (scene + 0x900ac) as u32,
                probe.as_mut_ptr() as u32,
            );
            let _ = call1_f64(W107_CALL_802BE470, squared as f64);
            let mut face_x = false;
            let mut face_z = false;
            let face = read_u8(scene + 0x900c4);
            if face == 1 {
                face_x = true;
            } else if face == 2 {
                face_z = true;
            }
            let x_in = face_z
                || segment[0] == 0.0
                || (0.0 < segment[0] && probe[0] <= read_f32(scene + 0x900ac))
                || (segment[0] <= 0.0 && read_f32(scene + 0x900ac) <= probe[0]);
            let z_in = face_x
                || segment[1] == 0.0
                || (0.0 < segment[1] && probe[1] <= read_f32(scene + 0x900b0));
            let z_in = z_in
                || (segment[1] <= 0.0 && read_f32(scene + 0x900b0) <= probe[1]);
            let mut finished = false;
            if x_in && z_in {
                let next = read_u32(scene + 0x900ec) + 1;
                write_u32(scene + 0x900ec, next);
                if (read_u16(record + 4) as i32) <= next as i32 {
                    match read_u8(scene + 0x900c3) {
                        0 => fn_8007a6b0(scene),
                        1 => {
                            write_u32(scene + 0x900ec, read_u8(scene + 0x900c2) as u32);
                            write_u32(
                                scene + 0x900f0,
                                read_u32(scene + 0x900f0) + 1,
                            );
                        }
                        _ => {
                            write_u32(
                                scene + 0x900ec,
                                read_u16(record + 4) as u32 - 1,
                            );
                            write_u32(scene + 0x900f0, 999);
                        }
                    }
                    finished = true;
                }
            }
            if !finished {
                let mut window_x = read_f32(scene + 0x900ac);
                write_u32(scene + 0x8fea8, read_u32(manager + 0x38));
                let mut window_z = read_f32(scene + 0x900b0);
                write_u32(scene + 0x8feac, read_u32(manager + 0x3c));
                if left <= window_x as f64 {
                    if right < window_x as f64 {
                        window_x = right as f32;
                    }
                } else {
                    window_x = left as f32;
                }
                if floor <= window_z as f64 {
                    if ceiling < window_z as f64 {
                        window_z = ceiling as f32;
                    }
                } else {
                    window_z = floor as f32;
                }
                let face = read_u8(scene + 0x900c4);
                if face == 0 {
                    horizontal = true;
                    vertical = true;
                } else if face == 1 {
                    horizontal = true;
                    vertical = false;
                } else if face == 2 {
                    horizontal = false;
                    vertical = true;
                }
                if horizontal {
                    let mut best = read_f32(W91_F_NO_LIMIT) as f64;
                    let mut index = 0usize;
                    while index < 4 {
                        let player = platform::call1(W109_CALL_8005F900, index as u32) as usize;
                        if player != 0 && best < read_f32(player + 0x152c) as f64 {
                            best = read_f32(player + 0x152c) as f64;
                        }
                        index += 1;
                    }
                    write_f32(scene + 0x8fe88, window_x);
                }
                if vertical {
                    write_f32(scene + 0x8fe8c, window_z);
                }
                let scale = call1_f32(W109_CALL_80078EB0, read_u32(G_CAMERA_OWNER)) as f64;
                let one = read_f32(W91_F_ONE_ALT) as f64;
                // observed 0x8007A62C..0x8007A634: both divisions are `fdivs`, so the
                // second one divides by the rounded value just stored.
                let reciprocal = (one / scale) as f32;
                write_f32(scene + 0x9000c, reciprocal);
                let inv = (one / reciprocal as f64) as f32 as f64;
                write_f32(
                    scene + 0x8fe78,
                    (read_f32(G_BG_COL_A) as f64 * inv) as f32,
                );
                write_f32(
                    scene + 0x8fe7c,
                    (read_f32(G_BG_COL_B) as f64 * inv) as f32,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8007CD70
// ---------------------------------------------------------------------------

/// Clamps a source rectangle into the scene and smooths the destination.
///
/// The ten-word source block at `src+0x20` is copied into `dst+0x20` and its
/// four coordinates are clamped to the scene box (`manager+0x38..+0x44`). The
/// single-player arm only offsets the rectangle by `8.0`; the other arm checks
/// whether the rectangle straddles the scene edge, derives a depth scale from
/// the two centres, and runs the four `0x8015F140` smoothers, each gated by a
/// per-corner factor at `scene+0x90068..+0x90074`. The final block publishes the
/// two centre offsets at `camera+0x90128`/`+0x9012C`.
///
/// # Original
/// - Ghidra: `FUN_8007cd70` at `0x8007CD70` (2108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007cd70_FUN_8007cd70.c`
/// - observed: the `r13-0x5986 & 2` and `r13-0x5480 < 10` guards, the two
///   ten-word copy loops, the `manager+0x38..+0x44` clamps, the
///   `r2-0x7240` `8.0` arm, the `r2-0x7314` `80.0` tall-rectangle override, the
///   `FUN_802e8620` distance root, the four `FUN_8015f140` pairs and the two
///   `camera+0x90128`/`+0x9012C` stores.
/// - observed: the `unaff_GQR0` prologue only fills dead locals.
/// - Removed: the modelled `_restgpr_26` epilogue call (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `scene`: the BG scene record (`+0x90079`, `+0x90068..+0x90074`).
/// - `dst`: destination rectangle, at least `0x34` bytes.
/// - `src`: source rectangle, at least `0x34` bytes.
/// - `mode`: `1` forces the single-player arm.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both rectangles, the four gating factors and two camera offsets.
///
/// # Safety
/// Both rectangles must be readable/writable through `+0x33`, the scene must be
/// live and the camera owner must be readable.
///
/// # Confidence
/// low - every branch, offset and call is literal, but the corner smoothers mix
/// the x and z weights in a way the export does not name, so the four `y`/`z`
/// slots are traced by position rather than by meaning.
pub unsafe fn fn_8007cd70(scene: usize, dst: usize, src: usize, mode: u32) {
    let manager_init = read_u32(G_BG_SCENE) as usize;
    let extent_x = read_f32(manager_init + 0x40);
    let mut changed = false;
    let left_bound = read_f32(manager_init + 0x38);
    let right_bound = read_f32(manager_init + 0x3c);
    let depth = read_f32(manager_init + 0x44);
    if read_u8(W69_G_PAUSE_FLAGS) & 2 == 0 {
        // observed 0x8007ce58..0x8007ce7c: copies all five words 0x20..=0x30.
        if mode != 0 || read_u32(W109_G_FRAME_COUNTER) < 10 {
            for index in 8..=12usize {
                write_u32(dst + index * 4, read_u32(src + index * 4));
            }
        }
        if read_u32(dst + 0x30) != read_u32(src + 0x30)
            && (read_u32(dst + 0x20) != read_u32(src + 0x20)
                || read_u32(dst + 0x24) != read_u32(src + 0x24)
                || read_u32(dst + 0x28) != read_u32(src + 0x28)
                || read_u32(dst + 0x2c) != read_u32(src + 0x2c))
        {
            changed = true;
        }
        let mut edge = false;
        for index in 8..=12usize {
            write_u32(dst + index * 4, read_u32(src + index * 4));
        }
        let manager = read_u32(G_BG_SCENE) as usize;
        let x0 = read_f32(dst);
        let z0 = read_f32(dst + 4);
        let half = read_f32(W109_F_HALF);
        let centre_x = half * (x0 + z0);
        let x1 = read_f32(dst + 8);
        let z1 = read_f32(dst + 0xc);
        let centre_z = half * (x1 + z1);
        let mut x_min = read_f32(src);
        if x_min < left_bound {
            x_min = left_bound;
        }
        let mut y_min = read_f32(src + 4);
        if (left_bound + extent_x) < y_min {
            y_min = left_bound + extent_x;
        }
        let mut x_max = read_f32(src + 8);
        if right_bound < x_max {
            x_max = right_bound;
        }
        let mut y_max = read_f32(src + 0xc);
        if y_max < (right_bound - depth) {
            y_max = right_bound - depth;
        }
        if read_u32(G_GAME_MODE) == 2 || mode == 1 {
            let inset = read_f32(W109_F_8);
            write_f32(dst + 4, y_min);
            write_f32(dst + 8, x_max);
            write_f32(dst, inset + x_min);
            write_f32(dst + 0xc, y_max);
        } else {
            let mut margin = read_f32(W91_F_32);
            if read_u8(scene + 0x90079) == 3 {
                margin = read_f32(W109_F_80);
            }
            if (x1 < x_max && (right_bound - margin) < x_max)
                || (y_max < z1 && y_max < (margin + (right_bound - depth)))
            {
                edge = true;
            }
            let source_x = half * (read_f32(dst + 4) + read_f32(dst));
            let source_z = half * (read_f32(dst + 8) + read_f32(dst + 0xc));
            let target_x = half * (read_f32(src + 4) + read_f32(src));
            let target_z = half * (read_f32(src + 8) + read_f32(src + 0xc));
            let dx = target_x - source_x;
            let dz = target_z - source_z;
            // observed 0x8007d060: `bl 0x802e8868` (sqrt) + `frsp`.
            let distance = call1_f64(0x802E_8868, (dx * dx + dz * dz) as f64) as f32;
            let (ratio_x, ratio_z) = if distance == 0.0f32 {
                let one = read_f32(W91_F_ONE_ALT);
                (one, one)
            } else {
                (dx / distance, dz / distance)
            };
            let abs_x = ratio_x.abs();
            let abs_z = ratio_z.abs();
            let f20 = half;
            let f19 = read_f32(W91_F_6) * abs_x;
            let f18 = read_f32(W109_F_12) * abs_z;
            let (f24, f22, f23, f21) = if (read_u8(read_u32(G_STAGE_INFO) as usize + 0x120c) == 7
                && read_u8(read_u32(G_STAGE_INFO) as usize + 0x120d) == 6)
                || edge
            {
                let six = read_f32(W91_F_6);
                (half, six * abs_x, half, six * abs_z)
            } else {
                (read_f32(W109_F_0_2), abs_x, half, read_f32(W91_F_2) * abs_z)
            };
            let zero = read_f32(W91_F_ZERO_ALT);
            let mut start = zero;
            if changed {
                write_u32(scene + 0x90064, 0x78);
                write_u32(scene + 0x90068, read_u32(W91_F_ONE_ALT));
                write_u32(scene + 0x9006c, read_u32(W91_F_ONE_ALT));
                write_u32(scene + 0x90070, read_u32(W91_F_ONE_ALT));
                write_u32(scene + 0x90074, read_u32(W91_F_ONE_ALT));
            }
            if read_u32(scene + 0x90064) != 0 {
                write_u32(scene + 0x90064, read_u32(scene + 0x90064) - 1);
                start = read_f32(W91_F_ONE_ALT);
            }
            let band = read_f32(W96_F_SCENE_D);
            let step = read_f32(W109_F_0_005);
            let step_slow = read_f32(W109_F_0_0001);
            let mut d0 = crate::platform::GuestLocal::new(x0);
            let mut d1 = crate::platform::GuestLocal::new(z0);
            let mut d2 = crate::platform::GuestLocal::new(x1);
            let mut d3 = crate::platform::GuestLocal::new(z1);

            let gate0 = x0 <= x_min
                && x_min <= (read_f32(manager + 0x38) + half * read_f32(manager + 0x40));
            call4_f64_ptr(
                W109_CALL_8015F140,
                if gate0 { start } else { zero } as f64,
                band as f64,
                step as f64,
                step_slow as f64,
                (scene + 0x90068) as u32,
            );
            let f = read_f32(scene + 0x90068);
            call4_f64_ptr(
                W109_CALL_8015F140,
                x_min as f64,
                (f20 + f * (f24 - f20)) as f64,
                (f19 + f * (f22 - f19)) as f64,
                band as f64,
                d0.as_mut_ptr() as u32,
            );

            let gate1 = y_min <= z0
                && (read_f32(manager + 0x38) + half * read_f32(manager + 0x40)) <= y_min;
            call4_f64_ptr(
                W109_CALL_8015F140,
                if gate1 { start } else { zero } as f64,
                band as f64,
                step as f64,
                step_slow as f64,
                (scene + 0x9006c) as u32,
            );
            let f = read_f32(scene + 0x9006c);
            call4_f64_ptr(
                W109_CALL_8015F140,
                y_min as f64,
                (f20 + f * (f24 - f20)) as f64,
                (f19 + f * (f22 - f19)) as f64,
                band as f64,
                d1.as_mut_ptr() as u32,
            );

            let gate2 = x_max <= x1
                && (read_f32(manager + 0x3c) - half * read_f32(manager + 0x44)) <= x_max;
            call4_f64_ptr(
                W109_CALL_8015F140,
                if gate2 { start } else { zero } as f64,
                band as f64,
                step as f64,
                step_slow as f64,
                (scene + 0x90070) as u32,
            );
            let f = read_f32(scene + 0x90070);
            call4_f64_ptr(
                W109_CALL_8015F140,
                x_max as f64,
                (f20 + f * (f23 - f20)) as f64,
                (f18 + f * (f21 - f18)) as f64,
                band as f64,
                d2.as_mut_ptr() as u32,
            );

            let gate3 = z1 <= y_max
                && y_max <= (read_f32(manager + 0x3c) - half * read_f32(manager + 0x44));
            call4_f64_ptr(
                W109_CALL_8015F140,
                if gate3 { start } else { zero } as f64,
                band as f64,
                step as f64,
                step_slow as f64,
                (scene + 0x90074) as u32,
            );
            let f = read_f32(scene + 0x90074);
            call4_f64_ptr(
                W109_CALL_8015F140,
                y_max as f64,
                (f20 + f * (f23 - f20)) as f64,
                (f18 + f * (f21 - f18)) as f64,
                band as f64,
                d3.as_mut_ptr() as u32,
            );

            write_f32(dst, *d0);
            write_f32(dst + 4, *d1);
            write_f32(dst + 8, *d2);
            write_f32(dst + 0xc, *d3);
        }
        let out_x = half * (read_f32(dst) + read_f32(dst + 4));
        let out_z = half * (read_f32(dst + 8) + read_f32(dst + 0xc));
        let left = call1_f32(W109_CALL_80078A70, read_u32(G_CAMERA_OWNER));
        let left_ok = if left_bound <= left {
            true
        } else {
            let right = call1_f32(W109_CALL_80078C10, read_u32(G_CAMERA_OWNER));
            right <= (left_bound + extent_x)
        };
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        if left_ok {
            write_u32(camera + 0x90128, read_u32(W91_F_ZERO_ALT));
        } else {
            write_f32(camera + 0x90128, out_x - centre_x);
        }
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        if read_f32(camera + 0x90038) <= right_bound
            || (right_bound - depth) <= read_f32(camera + 0x9003c)
        {
            write_u32(camera + 0x9012c, read_u32(W91_F_ZERO_ALT));
        } else {
            write_f32(camera + 0x9012c, out_z - centre_z);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800777B0
// ---------------------------------------------------------------------------

/// Re-decodes one packed cell and writes its combined tile word into a BG layer.
///
/// The wrapper forwards its four arguments to [`fn_80077730`], which fills three
/// `u16` stack outputs (layer tile, mask value, flat cell index). The first two
/// are OR-ed together and the result is stored at the flat index of the current
/// stage's `layer` through `0x80082140`, i.e. `layer_buffer[index] = tile|mask`
/// for the stage selected by `stage_info+0x120E`.
///
/// # Original
/// - Ghidra: `FUN_800777b0` at `0x800777B0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800777b0_FUN_800777b0.c`
/// - observed: `FUN_80077730();` followed by
///   `FUN_80082140(*(r13-0x5880), *(u8*)(*(r13-0x54B8)+0x120E), local_14, in_r6);`.
/// - observed: the export drops both argument lists. The code bytes at
///   `0x800777BC..0x80077800` set `r7/r8/r9 = r1+0xA / r1+8 / r1+0xC` before the
///   first call, then load `r5 = lha r1+0xC`, `r6 = <incoming r6>`,
///   `r7 = (s16)[r1+0xA] | (s16)[r1+8]`, the stage byte and the manager word
///   before the second call; that is how the five arguments are recovered here.
/// - observed: the `stb` of the OR-ed value back to `r1+0xA` has no reader - the
///   surrounding frame is torn down right after - so only the register value is
///   reproduced.
///
/// # Arguments
/// - `_this`: first register of [`fn_80077730`] (unused there, kept for parity).
/// - `token`: packed cell token (bits `4..8` select the layer row).
/// - `x`: packed column word (bits `4..11` are used by the index arithmetic).
/// - `layer`: BG layer index, forwarded to both callees.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three stack `u16` writes by the decode and one `u16` layer store by
/// `0x80082140`.
///
/// # Safety
/// The BG scene (`r13-0x5880`) and stage info (`r13-0x54B8`) must be live and
/// the selected layer buffer must be writable at `index * 2`.
///
/// # Confidence
/// medium - both calls and the OR are literal; the meaning of the two packed
/// words is inherited from the already-translated [`fn_80077730`] and the
/// argument registers were recovered from the code bytes, not the export.
pub unsafe fn fn_800777b0(_this: u32, token: u32, x: u32, layer: u32) {
    // observed: r1+8 / r1+0xA / r1+0xC are out_mask / out_tile / out_index.
    let mut outputs = crate::platform::GuestLocal::new( [0u16; 3]);
    let base = outputs.as_mut_ptr() as usize;
    platform::call7(
        W115_CALL_80077730,
        _this,
        token,
        x,
        layer,
        (base + 2) as u32,
        base as u32,
        (base + 4) as u32,
    );
    let value = outputs[1] | outputs[0];
    platform::call5(
        W115_CALL_80082140,
        read_u32(G_BG_SCENE),
        read_u8(read_u32(G_STAGE_INFO) as usize + 0x120e) as u32,
        outputs[2] as u32,
        layer,
        value as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x8007AC40
// ---------------------------------------------------------------------------

/// Recomputes the whole background-camera window for the current frame.
///
/// The scene's `+0x9000C`/`+0x90028` zooms are inverted into the two depth
/// scales, the four-float trigger rectangle supplies the horizontal and vertical
/// spans, and [`fn_8007bd40`] turns those into the `(horizontal, vertical)` fit
/// pair. The pair is then narrowed by the per-mode fit tables
/// ([`fn_80079250`]/[`fn_80079380`]/[`fn_800794b0`]/[`fn_800795e0`]) and by the
/// three `0x80078860` selectors, latched into the `+0x90094` three-state
/// machine, converted into the z window at `+0x90088`/`+0x9009C`, and finally
/// written back as the camera origin (`+0x8FE90`/`+0x8FE94`), the depth cache
/// (`+0x8FE98`, `+0x900A8`) and the cached origin (`+0x900AC`/`+0x900B0`).
///
/// # Original
/// - Ghidra: `FUN_8007ac40` at `0x8007AC40` (3632 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8007ac40_FUN_8007ac40.c`
/// - observed: `dVar25 = 1.0 / [scene+0x90028]`, `dVar26 = 1.0 / [scene+0x9000C]`,
///   `dVar22 = ABS(rect[0]-rect[1]) / [r13-0x5594]`,
///   `dVar23 = ABS(rect[3]-rect[2]) / [r13-0x5590]`, the seven fit reads
///   (`0x80079250`/`0x80079380`/`0x800794b0`/`0x800795e0`/`0x80078EB0`/
///   `0x80079020`/`0x800791D0`), the `0x90094` 0/1/2 state machine, the two
///   `0x8015F140` curve calls and the `0x90088`/`0x9009C`/`0x8FE98`/`0x900A8`
///   stores.
/// - observed: `FUN_8007bd40(dVar25,&local_118,iVar10,pfVar12);` prints four
///   arguments although `0x8007BD40` takes `(f32 depth, f32 scale, f32 *out,
///   scene, f32 *rect)`. The code bytes at `0x8007AD8C..0x8007ADB0` show the
///   second float argument set from `r2-0x7274` / `r2-0x7270` (selected by the
///   `+0x900FE` mode byte, the export's `fVar3`) and left in `f2` across the
///   `fmuls f21,f21,f2`, so that same `fVar3` is passed here; nothing is
///   invented for it.
/// - observed: `FUN_8007bbf0((float)(dVar19 - dVar18), iVar10, pfVar12)` prints a
///   leading float argument, but `0x8007BBF0` reads only `r3`/`r4` (its export
///   declares `(int param_1, int param_2)` and never touches `f1`), so the call
///   is reproduced as [`fn_8007bbf0`]`(this, rect)` and the unused span
///   difference is not materialised.
/// - observed: `0x802DCD74` is `__savegprlr_27`, not a value-returning call: the
///   export's `uVar29`/`iVar10`/`pfVar12` are the incoming `r3`/`r4`, i.e.
///   `this` (scene) and `rect`.
/// - observed: the `psq_st`/`ldexpf` prologue and the fourteen `ldexpf`
///   dequantisations before `FUN_802dcdc0` only spill the caller's `f18..f31`
///   and the GQR words; nothing reads those slots, so they are not reproduced
///   (same artefact as [`fn_8007b96a0`] and the wave-109 bodies).
///
/// # Arguments
/// - `this`: BG scene object; the `0x900xx` fields are owned by this function.
/// - `rect`: four floats `(x0, x1, y0, y1)` describing the trigger rectangle.
/// - `keep`: non-zero forces the direct `+0x8FE94` store instead of the eased
///   `0x8015F480` advance.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two zoom scales, the `+0x90094` state, the `+0x90088`/`+0x9009C`
/// window, the `+0x900A4`/`+0x900A8` offsets, the `+0x90022`/`+0x9008C`/
/// `+0x909CC` flags, `+0x8FE60`, `+0x8FE80`/`+0x8FE84`, `+0x8FE90`/`+0x8FE94`,
/// `+0x8FE98`, `+0x900AC`/`+0x900B0`, and calls `0x8007BA70`, `0x8007BC40`,
/// `0x80079780`, `0x8015F140` and `0x8015F480`.
///
/// # Safety
/// `this` must be a live BG scene, `rect` must point at four readable floats,
/// the stage info (`r13-0x54B8`) and scene owner (`r13-0x5880`) must be live,
/// and `[r13-0x59EC]` must point at a readable object.
///
/// # Confidence
/// medium - every branch, store and callee is literal in the export; the two
/// rectangle spans and several `+0x900xx` fields are named by their role in the
/// surrounding camera code rather than by a symbol table, and the dropped
/// `0x8007BD40` float is recovered from the caller's `fVar3` computation.
pub unsafe fn fn_8007ac40(this: usize, rect: usize, keep: u32) {
    let colour_a = read_f32(G_BG_COL_A) as f64;
    let colour_b = read_f32(G_BG_COL_B) as f64;
    let one = read_f32(W91_F_ONE_ALT) as f64;
    let half = read_f32(W115_F_HALF) as f64;
    let no_limit = read_f32(W91_F_NO_LIMIT) as f64;

    let mode = crate::game::layouts::DBg::at(this as usize).unk_900fe();
    let sub = crate::game::layouts::DBg::at(this as usize).unk_900ff();
    let stage_info = read_u32(G_STAGE_INFO) as usize;
    let owner = read_u32(G_BG_SCENE) as usize;

    let inv_zoom_x = one / crate::game::layouts::DBg::at(this as usize).unk_9000c() as f64;
    let inv_zoom_y = one / crate::game::layouts::DBg::at(this as usize).unk_90028() as f64;
    let mut span_x = (read_f32(rect) - read_f32(rect + 4)).abs() as f64 / colour_a;
    let mut span_y = (read_f32(rect + 0xc) - read_f32(rect + 8)).abs() as f64 / colour_b;

    let fit_a = crate::platform::in_frame(0x8007_9250, || fn_80079250(this));
    let fit_b = crate::platform::in_frame(0x8007_9380, || fn_80079380(this));
    let fit_c = crate::platform::in_frame(0x8007_94B0, || fn_800794b0(this));
    let fit_d = crate::platform::in_frame(0x8007_95E0, || fn_800795e0(this));
    let store_a = call1_f32(W115_CALL_80078EB0, this as u32) as f64;
    let store_b = call1_f32(W115_CALL_80079020, this as u32) as f64;
    let store_c = call1_f32(W115_CALL_800791D0, this as u32) as f64;

    let mut held = false;
    let mode_scale = if mode == 1 {
        read_f32(W115_F_MODE_SCALE_A)
    } else {
        read_f32(W115_F_MODE_SCALE_B)
    };
    span_y = (span_y * mode_scale as f64) as f32 as f64;

    let mut window = crate::platform::GuestLocal::new( [0f32; 2]);
    // observed: the export omits the second float argument; it is `fVar3`
    // (`r2-0x7274` / `r2-0x7270`), which the caller keeps in `f2`.
    crate::platform::in_frame(0x8007_BD40, || fn_8007bd40(
        inv_zoom_y as f32,
        mode_scale,
        window.as_mut_ptr() as usize,
        this,
        rect,
    ));
    if mode == 1 {
        // observed: `local_118 = local_114` copies the vertical fit over the
        // horizontal one, but neither stack word has a later reader; only the
        // `dVar22 = dVar23` span update survives.
        span_x = span_y;
    }
    if mode.wrapping_sub(6) < 2 {
        // observed: `local_114 = local_118 - 1.0f` is written and never read.
        span_y = span_x;
    }

    if mode == 2 {
        let compact = sub.wrapping_sub(5) < 3 || sub.wrapping_sub(1) < 2;
        let limit = call1_f32(
            if compact {
                W115_CALL_800791D0
            } else {
                W115_CALL_80079020
            },
            this as u32,
        ) as f64;
        let fit = if compact { fit_b } else { fit_a };
        if (compact && inv_zoom_x < limit || !compact && inv_zoom_x <= limit) && fit < span_x {
            span_x = fit;
        }
        if crate::platform::in_frame(0x8007_8540, || fn_80078540()) == 0 && crate::game::layouts::DBg::at(this as usize).unk_90022() == 0 && fit < span_y {
            span_y = fit;
        }
    }

    if mode == 0 && sub == 10 {
        if crate::platform::in_frame(0x8007_8670, || fn_80078670(this)) == 1 {
            span_x = (read_f32(W96_F_BG_CURVE_A) as f64 + fit_b) as f32 as f64;
        } else {
            span_y = (fit_d - read_f32(W96_F_BG_CURVE_A) as f64) as f32 as f64;
            if span_y < span_x || crate::game::layouts::DBg::at(this as usize).unk_909cb() != 0 {
                span_x = span_y;
            }
        }
        span_y = (span_x - one) as f32 as f64;
    }
    if span_y < span_x {
        span_y = span_x;
    }

    if read_u32(read_u32(W84_G_SOUND_MANAGER) as usize + 0x10) & 1 == 0 {
        let state = crate::game::layouts::DBg::at(this as usize).unk_90094();
        if state == 0 {
            if span_y <= fit_a {
                crate::game::layouts::DBg::at(this as usize).set_unk_90098(store_a as f32);
            } else {
                crate::game::layouts::DBg::at(this as usize).set_unk_90098(store_b as f32);
                crate::game::layouts::DBg::at(this as usize).set_unk_90094(1);
            }
        } else if state == 1 {
            if span_y <= fit_b {
                if fit_c <= span_y {
                    if fit_a <= span_y {
                        crate::game::layouts::DBg::at(this as usize).set_unk_90098(store_b as f32);
                    }
                } else {
                    held = true;
                    if 0x78 < crate::game::layouts::DBg::at(this as usize).unk_90126() as i16 {
                        crate::game::layouts::DBg::at(this as usize).set_unk_90098(store_a as f32);
                        crate::game::layouts::DBg::at(this as usize).set_unk_90094(0);
                    }
                }
            } else {
                crate::game::layouts::DBg::at(this as usize).set_unk_90098(store_c as f32);
                crate::game::layouts::DBg::at(this as usize).set_unk_90094(2);
            }
        } else if state == 2 {
            if fit_d <= span_y {
                if fit_b <= span_y {
                    crate::game::layouts::DBg::at(this as usize).set_unk_90098(store_c as f32);
                }
            } else {
                held = true;
                if 0x78 < crate::game::layouts::DBg::at(this as usize).unk_90126() as i16 {
                    crate::game::layouts::DBg::at(this as usize).set_unk_90098(store_b as f32);
                    crate::game::layouts::DBg::at(this as usize).set_unk_90094(1);
                }
            }
        }
        if crate::game::layouts::DBg::at(this as usize).unk_90098() as f64 == store_c {
            if crate::game::layouts::DBg::at(this as usize).unk_900a0() as f64 != store_b
                && crate::game::layouts::DBg::at(this as usize).unk_9009c() <= crate::game::layouts::DBg::at(this as usize).unk_90088()
            {
                crate::game::layouts::DBg::at(this as usize).set_unk_9009c(crate::game::layouts::DBg::at(this as usize).unk_90088());
            }
            crate::game::layouts::DBg::at(this as usize).set_unk_900a0(store_b as f32);
        } else {
            crate::game::layouts::DBg::at(this as usize).set_unk_900a0(store_a as f32);
        }
        if held {
            crate::game::layouts::DBg::at(this as usize).set_unk_90126(crate::game::layouts::DBg::at(this as usize).unk_90126().wrapping_add(1));
        } else {
            crate::game::layouts::DBg::at(this as usize).set_unk_90126(0);
        }
    } else {
        crate::game::layouts::DBg::at(this as usize).set_unk_90098(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_90088().to_bits()));
    }

    let mut depth = crate::game::layouts::DBg::at(this as usize).unk_90098() as f64;
    let reference = crate::game::layouts::DBg::at(this as usize).unk_90088() as f64;
    if depth <= reference {
        if reference <= depth {
            crate::game::layouts::DBg::at(this as usize).set_unk_9009c(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_900a0().to_bits()));
        } else {
            let mut step = read_f32(W115_F_HALF) as f64;
            let mut rate = read_f32(W115_F_0_0015) as f64;
            let mut curve = read_f32(W115_F_0_003) as f64;
            if crate::game::layouts::DBg::at(this as usize).unk_90114() != 0 && crate::game::layouts::DBg::at(this as usize).unk_90114() != 8 {
                step = one;
                rate = read_f32(W96_F_SCENE_D) as f64;
                curve = one;
            }
            let square = (span_y * span_y) as f32;
            let cube = (span_y * square as f64) as f32;
            let arch = (curve * (cube * read_f32(W91_F_6) + read_f32(W91_F_ONE_ALT)) as f64) as f32;
            if (crate::game::layouts::DBg::at(this as usize).unk_9008c() as i32) == 0 {
                w96_call4_f64_ptr(
                    0x8015_F140,
                    depth,
                    step,
                    arch as f64,
                    rate,
                    (this + 0x90088) as u32,
                );
            }
            crate::game::layouts::DBg::at(this as usize).set_unk_9009c(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_900a0().to_bits()));
        }
    } else {
        let mut step = read_f32(W115_F_QUARTER) as f64;
        let mut rate = read_f32(W115_F_0_0015) as f64;
        let mut curve = read_f32(W115_F_0_003) as f64;
        if crate::game::layouts::DBg::at(this as usize).unk_90114() != 0 && crate::game::layouts::DBg::at(this as usize).unk_90114() != 8 {
            step = one;
            rate = read_f32(W96_F_SCENE_D) as f64;
            curve = one;
        }
        let square = (span_y * span_y) as f32;
        let cube = (span_y * square as f64) as f32;
        let arch = (curve * (cube * read_f32(W91_F_6) + read_f32(W91_F_ONE_ALT)) as f64) as f32;
        w96_call4_f64_ptr(
            0x8015_F140,
            depth,
            step,
            arch as f64,
            rate,
            (this + 0x9009c) as u32,
        );
        if crate::game::layouts::DBg::at(this as usize).unk_90088() < crate::game::layouts::DBg::at(this as usize).unk_9009c() {
            if read_f32(W96_F_SCENE_D) < ((depth - crate::game::layouts::DBg::at(this as usize).unk_90088() as f64) as f32).abs() {
                crate::game::layouts::DBg::at(this as usize).set_unk_9008c(0x5a);
            }
            crate::game::layouts::DBg::at(this as usize).set_unk_90088(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_9009c().to_bits()));
        }
    }

    if (crate::game::layouts::DBg::at(this as usize).unk_9008c() as i32) != 0 {
        crate::game::layouts::DBg::at(this as usize).set_unk_9008c(((crate::game::layouts::DBg::at(this as usize).unk_9008c() as i32) - 1) as u32);
    }
    if inv_zoom_y < crate::game::layouts::DBg::at(this as usize).unk_90088() as f64 {
        crate::game::layouts::DBg::at(this as usize).set_unk_90088(inv_zoom_y as f32);
    }
    if store_a <= crate::game::layouts::DBg::at(this as usize).unk_90088() as f64 {
        if store_c < crate::game::layouts::DBg::at(this as usize).unk_90088() as f64 {
            crate::game::layouts::DBg::at(this as usize).set_unk_90088(store_c as f32);
        }
    } else {
        crate::game::layouts::DBg::at(this as usize).set_unk_90088(store_a as f32);
    }

    depth = crate::game::layouts::DBg::at(this as usize).unk_90088() as f64;
    let bound = -((crate::game::layouts::DBg::at(this as usize).unk_9003c() - crate::game::layouts::DBg::at(this as usize).unk_90038()) as f64);
    if bound < (depth * colour_b) as f32 as f64 {
        depth = (bound / colour_b) as f32 as f64;
        crate::game::layouts::DBg::at(this as usize).set_unk_90088(depth as f32);
    }

    if no_limit < crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64 {
        let cache = crate::game::layouts::DBg::at(this as usize).unk_8fe70() as f64;
        let target = crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64;
        let smoothed = (-(cache - target) as f32 as f64 / colour_b) as f32 as f64;
        if crate::game::layouts::DBg::at(this as usize).unk_90022() == 0 {
            crate::game::layouts::DBg::at(this as usize).set_unk_909d4(f32::from_bits(read_u32(W91_F_ONE_ALT)));
        } else {
            w96_call4_f64_ptr(
                0x8015_F140,
                read_f32(W91_F_ZERO_ALT) as f64,
                half,
                read_f32(W96_F_BG_CURVE_A) as f64,
                read_f32(W96_F_BG_CURVE_A) as f64,
                (this + 0x909d4) as u32,
            );
        }
        depth = (depth + (crate::game::layouts::DBg::at(this as usize).unk_909d4() * (smoothed - depth) as f32) as f64) as f32 as f64;
    }

    crate::game::layouts::DBg::at(this as usize).set_unk_8fe80((colour_a * depth) as f32);
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe84((colour_b * depth) as f32);
    crate::game::layouts::DBg::at(this as usize).set_unk_9000c((one / depth) as f32);

    let half_a = ((colour_a * depth) as f32 as f64 * half) as f32 as f64;
    let near = crate::platform::in_frame(0x8007_89A0, || fn_800789a0(this)) as f64;
    let far = crate::platform::in_frame(0x8007_8B40, || fn_80078b40(this)) as f64;
    let mut centre_x =
        (read_f32(W115_F_HALF) * (read_f32(rect + 4) + read_f32(rect))) as f64;
    let cache_front = crate::game::layouts::DBg::at(this as usize).unk_8fe6c() as f64;
    let cache_back = crate::game::layouts::DBg::at(this as usize).unk_8fe70() as f64;

    if read_u32(G_GAME_MODE) != 2 {
        let low = (centre_x - half_a) as f32;
        let high = (centre_x + half_a) as f32;
        if near <= low as f64 {
            if far < high as f64 {
                centre_x = (centre_x - ((high as f64 - far) as f32) as f64) as f32 as f64;
            }
        } else {
            centre_x = (centre_x + ((near - low as f64) as f32) as f64) as f32 as f64;
        }
    }

    let mut z = (centre_x - half_a) as f32 as f64;
    if mode == 1 || mode == 4 {
        let raised = (near + (read_f32(W115_F_HALF) * crate::game::layouts::DBg::at(this as usize).unk_8fea0()) as f64) as f32;
        z = (raised - read_f32(W115_F_HALF) * crate::game::layouts::DBg::at(this as usize).unk_8fe80()) as f64;
        if read_u8(stage_info + 0x120c) == 0x0b
            && read_u8(stage_info + 0x120d) == b'A'
            && read_u8(stage_info + 0x120e) == 1
        {
            z = (z as f32 - read_f32(W115_F_48)) as f64;
        }
    }

    held = false;
    if mode != 1 && mode != 4 && crate::platform::in_frame(0x8007_BC40, || fn_8007bc40(depth as f32, this, rect)) {
        crate::platform::in_frame(0x8007_BA70, || fn_8007ba70(this, rect));
        held = true;
    }
    let mut final_z = z;
    if read_u32(G_GAME_MODE) != 2 {
        let front = crate::platform::in_frame(0x8007_8A70, || fn_80078a70(this)) as f64;
        let cache_x = crate::game::layouts::DBg::at(this as usize).unk_8fe80() as f64;
        let back = crate::platform::in_frame(0x8007_8C10, || fn_80078c10(this)) as f64;
        if front <= z {
            final_z = z;
            if ((back - cache_x) as f32 as f64) < z {
                final_z = (back - cache_x) as f32 as f64;
            }
        } else {
            // observed 0x8007B438..0x8007B43C: `bc 4,0` skips the `fmr f23,f20`
            // when `z >= front`, so `z < front` clamps the result up to `front`.
            final_z = front;
        }
    }
    if !held && read_u32(G_GAME_MODE) != 1 {
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe90(final_z as f32);
    }

    let mut contact_flag = 0u32;
    let mut contact = 0f64;
    let mut probe = fn_8007bbf0(this, rect);
    if probe < crate::game::layouts::DBg::at(this as usize).unk_8fe94() as f64
        && (crate::game::layouts::DBg::at(this as usize).unk_90079() == 3 || crate::game::layouts::DBg::at(this as usize).unk_9007a() == 3)
    {
        contact_flag = 0x10;
        contact = probe;
    }
    probe = fn_8007bba0(this, rect);
    if (crate::game::layouts::DBg::at(this as usize).unk_8fe94() as f64) < probe {
        if crate::game::layouts::DBg::at(this as usize).unk_90079() == 1 || crate::game::layouts::DBg::at(this as usize).unk_9007a() == 1 {
            contact_flag = 1;
            contact = probe;
        } else if crate::game::layouts::DBg::at(this as usize).unk_9007a() == 3 && contact_flag == 0 {
            let steps = (probe - crate::game::layouts::DBg::at(this as usize).unk_8fe94() as f64) as i32;
            crate::game::layouts::DBg::at(this as usize).set_unk_8fe60(w101_word(steps as u32 ^ 0x8000_0000, W101_D_7350) as f32);
        }
    }
    // observed: the export tests `iVar11 == 0x11`; the two stores above only
    // ever leave 0x10 or 1 there, so this can only be a leftover of the original
    // source and is reproduced verbatim.
    if contact_flag != 0
        && contact_flag == 0x11
        && (crate::game::layouts::DBg::at(this as usize).unk_90079() == 1 || crate::game::layouts::DBg::at(this as usize).unk_9007a() == 1)
    {
        contact = probe;
    }
    if contact_flag != 0 {
        let moved = contact as i32;
        let base = crate::game::layouts::DBg::at(this as usize).unk_8fe94() as f64;
        let base_i = crate::game::layouts::DBg::at(this as usize).unk_8fe94() as i32;
        if moved < base_i {
            let delta = (base - contact) as f32;
            let step = if read_f32(W115_F_16) <= delta {
                read_f32(W115_F_16)
            } else {
                delta
            };
            crate::game::layouts::DBg::at(this as usize).set_unk_900a4(crate::game::layouts::DBg::at(this as usize).unk_900a4() - step);
        } else if base_i < moved {
            let delta = (contact - base) as f32;
            let step = if read_f32(W115_F_16) <= delta {
                read_f32(W115_F_16)
            } else {
                delta
            };
            crate::game::layouts::DBg::at(this as usize).set_unk_900a4(crate::game::layouts::DBg::at(this as usize).unk_900a4() + step);
        }
    }

    let upper = read_f32(W91_F_32) + crate::game::layouts::DBg::at(this as usize).unk_8fe94();
    let top = if upper < read_f32(rect + 8) {
        upper
    } else {
        read_f32(rect + 8)
    };
    let lower = (crate::game::layouts::DBg::at(this as usize).unk_8fe94() - crate::game::layouts::DBg::at(this as usize).unk_8fe84()) - read_f32(W91_F_32);
    let bottom = if read_f32(rect + 0xc) < lower {
        lower
    } else {
        read_f32(rect + 0xc)
    };
    let row = (half * (top + bottom) as f64) as f32 as f64;
    let scale = (half * colour_b) as f32;
    let track = (crate::game::layouts::DBg::at(this as usize).unk_900a4() + scale * (depth - one) as f32) as f64;

    let base_z = track;
    crate::platform::in_frame(0x8007_9780, || fn_80079780(this));
    let zoom = crate::game::layouts::DBg::at(this as usize).unk_9000c() as f64;
    let fit = call1_f32(W115_CALL_80078EB0, this as u32) as f64;
    let y = crate::game::layouts::DBg::at(this as usize).unk_8fe94();
    let inner = (one / zoom) as f32 - fit as f32;
    let column = (one + (read_f32(W115_F_HALF) * inner) as f64) as f32;
    let near_limit = (read_f32(W115_F_16)
        + (y - read_f32(W115_F_HALF) * crate::game::layouts::DBg::at(this as usize).unk_8fe84()))
        as f64;
    let mut left = (y - crate::game::layouts::DBg::at(this as usize).unk_8fe54() * column) as f64;
    let mut right = (crate::game::layouts::DBg::at(this as usize).unk_8fe58() * column
        + (y - crate::game::layouts::DBg::at(this as usize).unk_8fe84())) as f64;
    if left < near_limit {
        left = near_limit;
    }
    let far_limit = ((crate::game::layouts::DBg::at(this as usize).unk_8fe94()
        - read_f32(W115_F_HALF) * crate::game::layouts::DBg::at(this as usize).unk_8fe84())
        - read_f32(W115_F_16)) as f64;
    if far_limit < right {
        right = far_limit;
    }
    if row <= left {
        if row < right {
            crate::game::layouts::DBg::at(this as usize).set_unk_900a8(crate::game::layouts::DBg::at(this as usize).unk_900a8() - (right - row) as f32);
        }
    } else {
        crate::game::layouts::DBg::at(this as usize).set_unk_900a8(crate::game::layouts::DBg::at(this as usize).unk_900a8() + (row - left) as f32);
    }

    let offset = crate::game::layouts::DBg::at(this as usize).unk_900a8() as f64;
    let sum = (base_z + offset) as f32 as f64;
    crate::game::layouts::DBg::at(this as usize).set_unk_8fe98(sum as f32);
    let shifted = (sum - (colour_b * depth) as f32 as f64) as f32 as f64;
    if sum <= cache_front {
        if shifted < cache_back {
            let delta = (cache_back - shifted) as f32;
            crate::game::layouts::DBg::at(this as usize).set_unk_8fe98((sum + delta as f64) as f32);
            crate::game::layouts::DBg::at(this as usize).set_unk_900a8((offset + delta as f64) as f32);
        }
    } else {
        let edge = (sum - cache_front) as f32;
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe98((sum - edge as f64) as f32);
        crate::game::layouts::DBg::at(this as usize).set_unk_900a8((offset - edge as f64) as f32);
    }

    crate::game::layouts::DBg::at(this as usize).set_unk_90022(0);
    let mut target = crate::game::layouts::DBg::at(this as usize).unk_8fe98() as f64;
    if no_limit < crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64 {
        let ceiling = read_f32(owner + 0x3c) as f64;
        let value = crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64;
        if value < ceiling {
            crate::game::layouts::DBg::at(this as usize).set_unk_90022(1);
        } else {
            let value2 = crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64;
            if value2 < target {
                let back = crate::game::layouts::DBg::at(this as usize).unk_8fe70() as f64;
                let value3 = crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64;
                let slope = (-(back - value3) as f32 as f64 / colour_b) as f32 as f64;
                if crate::platform::in_frame(0x8007_8540, || fn_80078540()) == 0 && depth <= slope {
                    target = crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64;
                }
            }
        }
    }

    let ceiling = crate::game::layouts::DBg::at(this as usize).unk_90038() as f64;
    let floor = (crate::game::layouts::DBg::at(this as usize).unk_9003c() + crate::game::layouts::DBg::at(this as usize).unk_8fe84()) as f32 as f64;
    if floor <= target {
        if ceiling < target {
            crate::game::layouts::DBg::at(this as usize).set_unk_900a8(crate::game::layouts::DBg::at(this as usize).unk_900a8() - (target - ceiling) as f32);
            target = ceiling;
        }
    } else {
        crate::game::layouts::DBg::at(this as usize).set_unk_900a8(crate::game::layouts::DBg::at(this as usize).unk_900a8() + (floor - target) as f32);
        target = floor;
    }
    if mode == 6 {
        crate::game::layouts::DBg::at(this as usize).set_unk_900a8(read_f32(W91_F_ZERO_ALT));
        target = floor;
    }

    if crate::game::layouts::DBg::at(this as usize).unk_909cc() == 0 {
        let kind = read_u8(stage_info + 0x120d);
        if !((kind == 0x25 && read_u8(stage_info + 0x1211) == 2) || kind == 0x17) {
            target = crate::game::layouts::DBg::at(this as usize).unk_909d0() as f64;
            crate::game::layouts::DBg::at(this as usize).set_unk_900a8((target - track) as f32);
        }
        crate::game::layouts::DBg::at(this as usize).set_unk_909cc(1);
    }

    if keep != 0 || crate::platform::in_frame(0x8007_E0E0, || fn_8007e0e0(this)) as f64 <= no_limit {
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe94(target as f32);
    } else {
        call_f64x2_ptr(
            W101_ADVANCE,
            target,
            read_f32(W115_F_16) as f64,
            (this + 0x8fe94) as u32,
        );
    }

    if crate::game::layouts::DBg::at(this as usize).unk_90117() != 0 {
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe90(crate::game::layouts::DBg::at(this as usize).unk_9011c() - read_f32(W115_F_HALF) * crate::game::layouts::DBg::at(this as usize).unk_8fe80());
        crate::game::layouts::DBg::at(this as usize).set_unk_8fe94(crate::game::layouts::DBg::at(this as usize).unk_90120() + crate::game::layouts::DBg::at(this as usize).unk_8fe84());
    }
    if crate::game::layouts::DBg::at(this as usize).unk_900c6() == 0 {
        crate::game::layouts::DBg::at(this as usize).set_unk_900ac(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_8fe90().to_bits()));
        crate::game::layouts::DBg::at(this as usize).set_unk_900b0(f32::from_bits(crate::game::layouts::DBg::at(this as usize).unk_8fe94().to_bits()));
    }
}
