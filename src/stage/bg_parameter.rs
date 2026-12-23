//! `dBgParameter_c`: 8 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBg, FBase, STileBufferSlotS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80081D20
// ---------------------------------------------------------------------------

/// Constructs the BG scene object: field defaults, tile buffers, model manager.
///
/// # Original
/// - Ghidra: `FUN_80081d20` at `0x80081D20` (360 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081d20_FUN_80081d20.c`
/// - observed: vtable `&DAT_8030fe14`, back-pointer `r13-0x5880`, twelve zeroed
///   dwords at `+4..+0x30`, camera/colour defaults from `r2-0x71E0..-0x71DC`
///   and `r13-0x5594/-0x5590`, sentinel `r2-0x71D8` at `+0x58`/`+0x5C`, bytes
///   `+0x80 = 2`, `+0x81 = 0`, then the tile buffers, the window clear, the
///   BG-unit heap and finally [`init_stage_resources`].
///
/// # Arguments
/// - `scene`: caller-allocated BG scene base (the game allocates it in
///   `0x80081C40`'s caller); fields up to `+0x98` are written here.
///
/// # Returns
/// `scene`.
///
/// # Side effects
/// * Writes the vtable and the whole default field set.
/// * Writes `G_BG_SCENE`, `G_BG_HEAP_INIT` / `G_BG_HEAP_SIZE`.
/// * Allocates 12 tile buffers (via `0x80081F40`) and the 0x328-byte manager.
/// * Runs [`init_stage_resources`], which loads files.
///
/// # Safety
/// `scene` must be a writable BG scene; the root heap and archive manager must
/// be initialised before the first call.
///
/// # Confidence
/// medium - // partial: the vtable slots and the two constructors
/// (`0x80081070`, `0x80082160`) are called by address and their internals are
/// not reproduced here; every field store is observed.
pub unsafe fn create_bg_scene(scene: usize) -> usize {
    let bg = DBg::at(scene);
    let zero = read_f32(F_ZERO);
    let half = read_f32(F_HALF);
    let no_limit = read_u32(F_NO_LIMIT_BITS);
    let col_a = read_f32(G_BG_COL_A);
    let col_b = read_f32(G_BG_COL_B);
    FBase::at(scene).set_id(BG_SCENE_VTABLE as u32);
    write_u32(G_BG_SCENE, scene as u32);
    // observed: dwords 1..=0xC zeroed (emitted interleaved in the evidence).
    for index in 1..=0x0cusize {
        crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_unk_0(index, 0);
    }
    // observed: dwords 0xD..=0xF = 0.0f.
    for index in 0x0d..=0x0fusize {
        crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_unk_0(index, zero.to_bits());
    }
    crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_unk_40( col_a.to_bits());
 // [0x10]
    crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_unk_44( col_b.to_bits());
 // [0x11]
    let half_a = zero + half * col_a;
 // [0x12]
    let half_b = zero + half * col_b;
 // [0x13]
    crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_unk_48( half_a.to_bits());
    crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_unk_4c( half_b.to_bits());
    bg.set_unk_50(half_a.to_bits());
 // [0x14]
    bg.set_unk_54(half_b.to_bits());
 // [0x15]
    bg.set_unk_58(no_limit);
 // [0x16]
    FBase::at(scene).set_heap(no_limit);
 // [0x17]
    for index in 0x18..=0x1busize {
        crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_unk_0(index, zero.to_bits());
    }
    bg.set_cell_table(col_a.to_bits());
 // [0x1C]
    crate::game::layouts::RecCreateBgSceneScene::at(scene as usize).set_waku_coin_count( col_b.to_bits());
 // [0x1D]
    bg.set_waku_coins(zero.to_bits());
 // [0x1E]
    bg.set_unk_7c(zero.to_bits());
 // [0x1F]
    bg.set_unk_80(2);
    bg.set_unk_81(0);
    platform::call1(BG_SCENE_ALLOC_TILES, scene as u32);
    platform::call1(BG_SCENE_CLEAR, scene as u32);
    if read_u8(G_BG_HEAP_INIT) == 0 {
        // observed order: size = 0x20F2C*12 + 0x1000, flag = 1, size stored.
        let size = BG_UNIT_HEAP_SIZE * 12 + 0x1000;
        write_u8(G_BG_HEAP_INIT, 1);
        write_u32(G_BG_HEAP_SIZE, size);
    }
    let resource = call5(
        RES_LOAD,
        read_u32(G_BG_HEAP_SIZE),
        read_u32(G_ROOT_HEAP),
        BG_MODEL_RES_NAME as u32,
        0x20,
        0,
    );
    bg.set_unk_94(resource);
 // [0x25]
    let allocated = platform::call3(NEW, 0x328, resource, 4) as usize;
    let manager = if allocated != 0 {
        // observed: `0x80081070` is called with the new allocation in `r3` and
        // returns it in `r3` (it is declared void only because it ends in a
        // return-value-less epilogue).
        platform::call1(BG_MANAGER_CONSTRUCT, allocated as u32);
        allocated
    } else {
        0
    };
    init_stage_resources(manager, resource);
    scene
}

// ---------------------------------------------------------------------------
// 0x80081F40 / 0x80082050 / 0x800820D0
// ---------------------------------------------------------------------------

/// Allocates and zeroes the scene's 3 × 4 tile buffers (64 KiB each).
///
/// # Original
/// - Ghidra: `FUN_80081f40` at `0x80081F40` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081f40_FUN_80081f40.c`
/// - observed: `iVar1 = FUN_802dcd68()` is `__savegprlr_24` (`0x802DCD68`), so
///   `iVar1` is the first argument; three groups of four `FUN_802b9270(0x10000,
///   DAT_80377c48, 4)` buffers, each zeroed as 0x400 blocks of 0x20 `u16`.
///
/// # Arguments
/// - `scene`: BG scene base; pointers are stored at `+4 + group*4 + unit*0xC`.
///
/// # Side effects
/// Allocates 12 × 0x10000 bytes and writes their addresses into the scene.
///
/// # Safety
/// `scene` must have room for the 3 × 4 pointer table; the heap at
/// `0x80377C48` must exist.
///
/// # Confidence
/// high - allocation size, loop counts and stores are all observed.
pub unsafe fn alloc_tile_buffers(scene: usize) {
    for group in 0..3usize {
        let mut slot = scene + group * 4;
        for _unit in 0..4usize {
            let buffer = platform::call3(NEW_ARRAY, 0x10000, platform::read_u32(TILE_HEAP), 4) as usize;
            // observed: 0x400 iterations of 0x20 u16 stores (0x10000 bytes).
            let mut cursor = buffer;
            for _block in 0..0x400usize {
                for word in 0..0x20usize {
                    crate::game::layouts::RecAllocTileBuffersCursor::at(cursor as usize).set_unk_0(word, 0);
                }
                cursor += 0x40;
            }
            STileBufferSlotS::at(slot as usize).set_buffer(buffer as u32);
            slot += 0xc;
        }
    }
}

/// Frees every tile buffer that the scene currently owns.
///
/// # Original
/// - Ghidra: `FUN_80082050` at `0x80082050` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082050_FUN_80082050.c`
/// - observed: `iVar1 = FUN_802dcd74()` = `__savegprlr_27`, so `iVar1` is the
///   first argument; three groups × four units, freeing each non-null slot.
///
/// # Arguments
/// - `scene`: BG scene base.
///
/// # Side effects
/// Frees up to 12 buffers and clears their slots (see [`free_tile_buffer`]).
///
/// # Safety
/// `scene` must be a scene built by [`alloc_tile_buffers`].
///
/// # Confidence
/// high - loop nests and the null test are observed.
pub unsafe fn free_tile_buffers(scene: usize) {
    for group in 0..3usize {
        for unit in 0..4u32 {
            let slot = scene + group * 4 + (unit as usize) * 0xc + 4;
            if read_u32(slot) != 0 {
                free_tile_buffer(scene, unit, group as u32);
            }
        }
    }
}

/// Frees one tile buffer and nulls its slot.
///
/// # Original
/// - Ghidra: `FUN_800820d0` at `0x800820D0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800820d0_FUN_800820d0.c`
/// - observed: `iVar1 = param_1 + param_2*0xC + param_3*4;` then
///   `if (*(iVar1+4) != 0) { FUN_802b9290(); *(iVar1+4) = 0; }`
///
/// # Arguments
/// - `scene`: BG scene base.
/// - `unit`: unit slot, 0..=3 (stride `0xC`).
/// - `group`: group slot, 0..=2 (stride `4`).
///
/// # Side effects
/// Calls `operator delete` and clears the slot.
///
/// # Safety
/// The slot must be null or a pointer returned by [`alloc_tile_buffers`].
///
/// # Confidence
/// high - three statements, all observed.
pub unsafe fn free_tile_buffer(scene: usize, unit: u32, group: u32) {
    let slot = scene + (unit as usize) * 0xc + (group as usize) * 4 + 4;
    if read_u32(slot) != 0 {
        // observed: `FUN_802b9290()` takes the pointer in `r3` (the decompiler
        // prints it without arguments because the callee tail-calls).
        platform::call1(DELETE, read_u32(slot));
        write_u32(slot, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80082160 / 0x80082180 / 0x800821E0
// ---------------------------------------------------------------------------

/// Clears the four dwords at `scene + 0x84`.
///
/// # Original
/// - Ghidra: `FUN_80082160` at `0x80082160` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082160_FUN_80082160.c`
/// - observed: four consecutive dword stores of `0` at `+0x84`, `+0x88`,
///   `+0x8C`, `+0x90`.
///
/// # Arguments
/// - `scene`: BG scene base.
///
/// # Side effects
/// Clears the four dwords; [`create_bg_scene`] calls this while building.
///
/// # Safety
/// `scene + 0x84..0x94` must be writable.
///
/// # Confidence
/// high - four observed stores.
pub unsafe fn bg_scene_clear(scene: usize) {
    let bg = DBg::at(scene);
    bg.set_unk_84(0);
    bg.set_unk_88(0);
    bg.set_unk_8c(0);
    bg.set_unk_90(0);
}

/// Classifies the scene's x origin against the camera's `+0x8FEA8` value.
///
/// Writes `0` when the two are within `0.001f`, `2` when the camera value is
/// below the scene origin and `1` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80082180` at `0x80082180` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082180_FUN_80082180.c`
/// - observed: `ABS([scene+0x38] - [*(r13-0x58B0)+0x8FEA8]) <
///   [r2-0x71D4]` → byte `+0x80 = 0`; then `camera < [scene+0x38]` → `2`,
///   else `1`.
///
/// # Arguments
/// - `scene`: BG scene base.
///
/// # Side effects
/// Writes byte `+0x80`.
///
/// # Safety
/// The camera owner at [`G_CAMERA_OWNER`] and the scene must be readable.
///
/// # Confidence
/// high - every branch and constant is observed; the meaning "x direction"
/// is inferred from the `+0x38` field used by [`bg_scene_wrap_x`].
pub unsafe fn bg_scene_update_x_direction(scene: usize) {
    let bg = DBg::at(scene);
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    // inferred: +0x38 is the scene's x origin (the same field is adjusted by
    // bg_scene_wrap_x), +0x8FEA8 the camera-side comparison value.
    let camera_x = crate::game::layouts::RecBgSceneUpdateXDirectionCamera::at(camera as usize).unk_8fea8();
    let origin_x = bg.unk_38();
    if (origin_x - camera_x).abs() < read_f32(F_DIR_EPSILON) {
        bg.set_unk_80(0);
    } else if camera_x < origin_x {
        bg.set_unk_80(2);
    } else {
        bg.set_unk_80(1);
    }
}

/// Classifies the scene's z origin against the camera's `+0x8FEAC` value.
///
/// Writes `0` when the two are within `0.001f`, `1` when the scene origin is
/// below the camera value and `2` otherwise. Note that this is the opposite
/// ordering from [`bg_scene_update_x_direction`].
///
/// # Original
/// - Ghidra: `FUN_800821e0` at `0x800821e0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800821e0_FUN_800821e0.c`
/// - observed: `ABS([scene+0x3C] - [*(r13-0x58B0)+0x8FEAC]) <
///   [r2-0x71D4]` → byte `+0x81 = 0`; then `[scene+0x3C] < camera` → `1`,
///   else `2`.
///
/// # Arguments
/// - `scene`: BG scene base.
///
/// # Side effects
/// Writes byte `+0x81`.
///
/// # Safety
/// The camera owner at [`G_CAMERA_OWNER`] and the scene must be readable.
///
/// # Confidence
/// high - every branch and constant is observed; the meaning "z direction"
/// is inferred from the `+0x3C` field and the paired x update.
pub unsafe fn bg_scene_update_z_direction(scene: usize) {
    let bg = DBg::at(scene);
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    // inferred: +0x3C is the scene's z origin, +0x8FEAC the camera-side value.
    let camera_z = crate::game::layouts::RecBgSceneUpdateZDirectionCamera::at(camera as usize).unk_8feac();
    let origin_z = bg.unk_3c();
    if (origin_z - camera_z).abs() < read_f32(F_DIR_EPSILON) {
        bg.set_unk_81(0);
    } else if origin_z < camera_z {
        bg.set_unk_81(1);
    } else {
        bg.set_unk_81(2);
    }
}

// ---------------------------------------------------------------------------
// 0x80082240
// ---------------------------------------------------------------------------

/// Wraps an x coordinate across the stage width while game mode `2` is active.
///
/// The scene stores its left edge at `+0x38`. When the left edge is at or
/// left of the camera's left bound and the input `x` is past the camera's
/// midpoint, the edge is shifted right by the camera width. The function
/// returns the (possibly adjusted) scene edge, not the input.
///
/// # Original
/// - Ghidra: `FUN_80082240` at `0x80082240` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082240_FUN_80082240.c`
/// - observed: `dVar4 = [scene+0x38]`; when `[r13-0x5478] == 2` it compares
///   `dVar4 <= FUN_800789a0(camera)` and
///   `(left + FUN_80078b40(camera)) * 0.5f < x`, then adds
///   `right - left` to `dVar4`.
/// - The Ghidra body is wrapped in paired-single `GQR0`/`ldexpf` artifacts
///   (unreachable blocks); the float comparisons above are the real logic.
///
/// # Arguments
/// - `x`: candidate x coordinate (float in `f1`; Ghidra prints `double`).
/// - `scene`: BG scene base.
///
/// # Returns
/// The scene edge `[scene+0x38]`, shifted once when the wrap condition holds.
///
/// # Side effects
/// Calls the two camera-bound getters; no memory writes.
///
/// # Safety
/// The camera owner at [`G_CAMERA_OWNER`] and the scene must be readable.
///
/// # Confidence
/// high - the live chain is exactly `lfs f30,+0x38`, `lfs`/`fcmpo` against
/// `0x800789A0`, `fadds`/`fmuls 0.5`/`fcmpo` against `0x80078B40`, then
/// `fsubs`/`fadds`; every `psq_st`/`psq_l` in the 160-byte body is a
/// callee-saved `f29..f31` spill and the paired-single values are never read.
pub unsafe fn bg_scene_wrap_x(x: f32, scene: usize) -> f32 {
    // observed: +0x38 is the scene edge; the returned value is that edge, not
    // the input. The `psq_st`/`psq_l` pairs only save and restore f29..f31.
    let mut edge = DBg::at(scene).unk_38();
    if read_u32(G_GAME_MODE) == 2 {
        let camera = read_u32(G_CAMERA_OWNER);
        let left = call1_f32(CAMERA_LEFT, camera);
        let right = call1_f32(CAMERA_RIGHT, camera);
        if edge <= left && (left + right) * read_f32(F_HALF) < x {
            edge += right - left;
        }
    }
    edge
}
