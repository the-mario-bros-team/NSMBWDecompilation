//! `dBgGlobal_c`: 10 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBgGlobal, SBgLayerRecordS, SBgStageRecordS, SStageObjectS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800813F0
// ---------------------------------------------------------------------------

/// Returns the address of the 0x20-byte BG-unit name for one stage and unit.
///
/// The BG manager keeps sixteen names inline at `+0xE4`: four per stage, four
/// stages, 0x20 bytes each. Callers treat the result as a C string and test
/// `*name == 0` for "this unit does not exist in this course".
///
/// # Original
/// - Ghidra: `FUN_800813f0` at `0x800813F0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800813f0_FUN_800813f0.c`
/// - observed: `return param_1 + param_2 * 0x80 + param_3 * 0x20 + 0xe4;`
///
/// # Arguments
/// - `manager`: BG manager base.
/// - `stage`: stage slot, 0..=3.
/// - `unit`: BG unit slot, 0..=3.
///
/// # Returns
/// Address of the NUL-terminated name inside the manager.
///
/// # Safety
/// `manager` must point to a BG manager (0x328 bytes) and `stage`/`unit` must
/// be in range; no bounds check is emitted by the original.
///
/// # Confidence
/// high - pure address arithmetic, verified against the writers in
/// [`copy_unit_names`] and [`load_bg_units`].
pub unsafe fn unit_name(manager: usize, stage: u32, unit: u32) -> usize {
    manager + (stage as usize) * 0x80 + (unit as usize) * 0x20 + 0xe4
}

// ---------------------------------------------------------------------------
// 0x80081410
// ---------------------------------------------------------------------------

/// Copies the BG-unit name strings of all four stage slots into the manager.
///
/// For each of the four stage objects it takes `[slot+8]` (the loaded list of
/// four 0x20-byte unit names), writes the four names with `strncpy` into the
/// manager's inline name block, and leaves empty stages alone.
///
/// # Original
/// - Ghidra: `FUN_80081410` at `0x80081410` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081410_FUN_80081410.c`
/// - observed: `iVar1 = FUN_802dcd70();` is the prologue helper
///   `__savegprlr_26` (`stw` run at `0x802DCD70`), which preserves `r3`; the body
///   then uses `iVar1 + 0xe4` as destination, so the real signature has one
///   argument even though Ghidra printed `void FUN_80081410(void)`.
///
/// # Arguments
/// - `manager`: BG manager base; names are written at `+0xE4 + stage*0x80`.
///
/// # Side effects
/// Writes up to 4 × 4 × 0x20 bytes into the manager and calls `strncpy`.
///
/// # Safety
/// The four entries of `*(r13-0x57E8)` must be valid stage objects or null;
/// `[slot+8]` must be a readable 0x80-byte string block.
///
/// # Confidence
/// high - every step is visible in the C; only the arity was recovered from the
/// prologue helper.
pub unsafe fn copy_unit_names(manager: usize) {
    let mut dst = manager + 0xe4;
    for stage in 0..4usize {
        let mut slot = read_u32(G_STAGE_OBJECTS) as usize + stage * 0x3b0;
        // observed: `if (*(int *)(iVar2 + 0x2c) == 0) iVar2 = 0;`
        if SStageObjectS::at(slot as usize).valid() == 0 {
            slot = 0;
        }
        if slot != 0 {
            let src = SStageObjectS::at(slot as usize).unk_8() as usize;
            for row in 0..4usize {
                platform::call3(
                    STRNCPY,
                    (dst + row * 0x20) as u32,
                    (src + row * 0x20) as u32,
                    0x20,
                );
            }
        }
        dst += 0x80;
    }
}

// ---------------------------------------------------------------------------
// 0x800814D0
// ---------------------------------------------------------------------------

/// Loads the three BG tile-layer files and the BG-unit texture/mesh files.
///
/// For each of the four stages it formats `course/course<N>_bgdatL{0,1,2}.bin`
/// (`N` is 1-based) and loads those files into the manager; then, for each of
/// the four units, it formats `BG_unt_<name>_hd.bin` and `BG_unt_<name>.bin`
/// from the name installed by [`copy_unit_names`] and loads both. A unit whose
/// name is empty gets two null handles.
///
/// # Original
/// - Ghidra: `FUN_800814d0` at `0x800814D0` (456 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800814d0_FUN_800814d0.c`
/// - observed: entry calls `FUN_802dcd64` = `__savegprlr_23` (`0x802DCD64`),
///   exit calls `FUN_802dcdb0` = `__restgprlr_23`; both are register-save
///   helpers, not logic. `r3` survives them, so `iVar1` is `param_1`.
///
/// # Arguments
/// - `manager`: BG manager base (see the module header for the field map).
///
/// # Side effects
/// * Lazily writes `&DAT_80373D7C` + flag into `r13-0x588C`/`-0x5888`.
/// * Writes twelve layer handles at `+4/+8/+0xC` (stage stride `0xC`).
/// * Writes sixteen texture handles at `+0x64` and sixteen mesh pointers at
///   `+0xA4` (stage stride `0x10`, unit stride `4`).
/// * Calls `sprintf` and the two archive loaders.
///
/// # Safety
/// `manager` must be a BG manager whose name block was filled in; the archive
/// manager behind `r13-0x5648` must be mounted.
///
/// # Confidence
/// medium - the file names and stores are observed; what the loaders do with
/// the archive root object is inferred from their bodies.
pub unsafe fn load_bg_units(manager: usize) {
    let archive = read_u32(G_ARC_MANAGER) as usize + 4;
    // observed: one-time cache of the archive-root object.
    if read_u8(G_ARC_FILE_FLAG) == 0 {
        write_u32(G_ARC_FILE_OBJECT, ARC_FILE_OBJECT as u32);
        write_u8(G_ARC_FILE_FLAG, 1);
    }
    // 104 bytes: `undefined1 auStack_68[104]` in the evidence.
    let mut path = crate::platform::GuestLocal::new( [0u8;
 104]);
    for stage in 0..4u32 {
        let base = manager + (stage as usize) * 0xc;
        // observed order: L0 → +0xC, L1 → +4, L2 → +8, all with course number
        // `stage + 1`.
        for (slot, fmt) in [
            (0x0cusize, COURSE_L0_FMT),
            (0x04, COURSE_L1_FMT),
            (0x08, COURSE_L2_FMT),
        ] {
            sprintf_u32(&mut path, fmt, stage + 1);
            let handle = platform::call3(
                ARC_LOAD_PATH,
                archive as u32,
                // observed 0x80081538/0x80081560/0x80081588: loaded again.
                read_u32(G_ARC_FILE_OBJECT),
                path.as_mut_ptr() as u32,
            );
            crate::game::layouts::RecLoadBgUnitsBase::at(base as usize).set_unk_0(slot, handle);
        }
        for unit in 0..4u32 {
            let name = unit_name(manager, stage, unit);
            let tex_slot = manager + (stage as usize) * 0x10 + (unit as usize) * 4 + 0x64;
            let mesh_slot = tex_slot + 0x40;
 // 0x64 → 0xA4
            if read_u8(name) == 0 {
                write_u32(tex_slot, 0);
                write_u32(mesh_slot, 0);
            } else {
                sprintf_u32(&mut path, BG_UNIT_HD_FMT, name as u32);
                let tex = platform::call3(
                    ARC_LOAD_SUB,
                    archive as u32,
                    name as u32,
                    path.as_mut_ptr() as u32,
                );
                write_u32(tex_slot, tex);
                sprintf_u32(&mut path, BG_UNIT_FMT, name as u32);
                let mesh = platform::call3(
                    ARC_LOAD_SUB,
                    archive as u32,
                    name as u32,
                    path.as_mut_ptr() as u32,
                );
                write_u32(mesh_slot, mesh);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800816A0
// ---------------------------------------------------------------------------

/// Creates the BG-unit models for the three model slots of every stage.
///
/// A stage/unit slot whose layer handle is null keeps a null model and a null
/// resource; otherwise the BG-model archive is loaded, one model is created per
/// slot with `fun_80083560`, and both the resource and the model handle are
/// stored.
///
/// # Original
/// - Ghidra: `FUN_800816a0` at `0x800816A0` (212 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800816a0_FUN_800816a0.c`
/// - observed: entry `FUN_802dcd5c` = `__savegprlr_21` (`0x802DCD5C`) and exit
///   `FUN_802dcda8(1)` = `__restgprlr_21`; `r3` survives, so `iVar1` is the
///   first argument (Ghidra printed `void`).
///
/// # Arguments
/// - `manager`: BG manager base.
///
/// # Side effects
/// * Writes model handles at `+0x34` (stage stride `0xC`, unit stride `4`).
/// * Writes resource handles at `+0x2E8` (stage stride `0x10`, unit stride `4`).
/// * Calls the archive loader and the model factory.
///
/// # Safety
/// `manager` must be a BG manager with `+0x2E4` (archive) already set; the root
/// heap at `r13-0x4870` must be initialised.
///
/// # Confidence
/// medium - the loop bounds and stores are observed; the model factory's
/// arguments are passed through unchanged without knowing its internals.
pub unsafe fn create_bg_unit_models(manager: usize) -> u32 {
    let archive = DBgGlobal::at(manager).unk_2e4();
    for stage in 0..4usize {
        for unit in 0..3usize {
            let layer_slot = manager + stage * 0xc + 4 + unit * 4;
            let model_slot = manager + stage * 0xc + 0x34 + unit * 4;
            let res_slot = manager + stage * 0x10 + 0x2e8 + unit * 4;
            let resource = if read_u32(layer_slot) == 0 {
                write_u32(model_slot, 0);
                0
            } else {
                // observed: `FUN_8016e630(0x20F2C, *(manager+0x2E4), name, 0x20, 0)`
                // where 0x20F2C comes from the inlined `FUN_800818D0`.
                let res = call5(
                    RES_LOAD,
                    BG_UNIT_HEAP_SIZE,
                    archive,
                    BG_UNIT_RES_NAME as u32,
                    0x20,
                    0,
                );
                let model = call4(
                    CREATE_BG_UNIT_MODEL,
                    0,
                    res,
                    stage as u32,
                    unit as u32,
                );
                write_u32(model_slot, model);
                res
            };
            write_u32(res_slot, resource);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80081780
// ---------------------------------------------------------------------------

/// Refreshes the BG-unit models of one stage after its layer data changed.
///
/// # Original
/// - Ghidra: `FUN_80081780` at `0x80081780` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081780_FUN_80081780.c`
/// - observed: `param_1 = param_1 + param_2 * 0xc;` then three iterations of
///   `if (*(p+4) != 0) { *(p+0x34) = FUN_80083560(*(p+0x34), 0, param_2, i); }`
///
/// # Arguments
/// - `manager`: BG manager base.
/// - `stage`: stage slot, 0..=3.
///
/// # Side effects
/// Rewrites up to three model handles at `+0x34`.
///
/// # Safety
/// `manager + stage*0xC` must be a live stage slot of the manager.
///
/// # Confidence
/// high - trivial loop, all operands observed.
pub unsafe fn refresh_bg_unit_models(manager: usize, stage: u32) {
    let base = manager + (stage as usize) * 0xc;
    for unit in 0..3usize {
        if crate::game::layouts::RecRefreshBgUnitModelsBase::at(base as usize).unk_4(unit) != 0 {
            let model = call4(
                CREATE_BG_UNIT_MODEL,
                crate::game::layouts::RecRefreshBgUnitModelsBase::at(base as usize).unk_34(unit),
                0,
                stage,
                unit as u32,
            );
            crate::game::layouts::RecRefreshBgUnitModelsBase::at(base as usize).set_unk_34(unit, model);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80081800
// ---------------------------------------------------------------------------

/// Stage-resource entry point: record the archive, then load names → layers →
/// models.
///
/// # Original
/// - Ghidra: `FUN_80081800` at `0x80081800` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081800_FUN_80081800.c`
/// - observed: `*(param_1 + 0x2e4) = param_2;` then `FUN_80081410()`,
///   `FUN_800814d0(param_1)`, `FUN_800816a0(param_1)`, `return 1;`. Ghidra
///   prints no argument for the first callee only because of the prologue
///   helper; `r3` still holds `manager` at the call site.
///
/// # Arguments
/// - `manager`: BG manager base.
/// - `archive`: handle of the archive that holds the course resources; stored
///   at `+0x2E4` and consumed by [`create_bg_unit_models`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// The whole [`copy_unit_names`] / [`load_bg_units`] /
/// [`create_bg_unit_models`] chain.
///
/// # Safety
/// Same requirements as the three callees.
///
/// # Confidence
/// high - four statements, all observed.
pub unsafe fn init_stage_resources(manager: usize, archive: u32) -> u32 {
    DBgGlobal::at(manager).set_unk_2e4(archive);
    crate::platform::call1(0x8008_1410, manager as u32);
    crate::platform::call1(0x8008_14D0, manager as u32);
    crate::platform::call1(0x8008_16A0, manager as u32);
    1
}

// ---------------------------------------------------------------------------

// Small accessors (0x80081850, 0x80081870, 0x80081890)

// ---------------------------------------------------------------------------

/// Returns the BG-unit model handle of one stage/unit slot.
///
/// # Original
/// - Ghidra: `FUN_80081850` at `0x80081850` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081850_FUN_80081850.c`
/// - observed: `return *(undefined4 *)(p + stage*0xC + unit*4 + 0x34);`
///
/// # Arguments
/// - `manager`: BG manager base.
/// - `stage`: stage slot, 0..=3.
/// - `unit`: model slot, 0..=2.
///
/// # Returns
/// The model handle, `0` when the stage/unit has no layer data.
///
/// # Safety
/// `manager` must be a BG manager and the slot must be inside it.
///
/// # Confidence
/// high - single load, offset matches [`create_bg_unit_models`].
pub unsafe fn bg_unit_model(manager: usize, stage: u32, unit: u32) -> u32 {
    crate::game::layouts::RecBgUnitModelManager::at(manager as usize).unk_34((stage as usize)).unk_34((unit as usize))
}

/// Returns one `u16` entry of a unit's texture/material index block.
///
/// # Original
/// - Ghidra: `FUN_80081870` at `0x80081870` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081870_FUN_80081870.c`
/// - observed: `*(undefined2 *)(*(int *)(p + stage*0x10 + unit*4 + 100) +
///   (idx & 0xffff) * 2)` - offset `100` is `0x64`.
///
/// # Arguments
/// - `manager`: BG manager base.
/// - `stage`: stage slot, 0..=3.
/// - `unit`: unit slot, 0..=3.
/// - `index`: entry index; only the low 16 bits are used.
///
/// # Returns
/// The `u16` at that index in the unit's `+0x64` block.
///
/// # Safety
/// The `+0x64` pointer for that slot must be a readable array long enough for
/// `index`.
///
/// # Confidence
/// high - pure address arithmetic; the block is written by [`load_bg_units`].
pub unsafe fn bg_unit_u16(manager: usize, stage: u32, unit: u32, index: u32) -> u16 {
    let table =
        crate::game::layouts::RecBgUnitU16Manager::at(manager as usize).unk_64((stage as usize)).unk_64((unit as usize)) as usize;
    crate::game::layouts::RecBgUnitU16Table::at(table as usize).unk_0((index & 0xffff) as usize)
}

/// Returns a byte offset into a unit's mesh block.
///
/// # Original
/// - Ghidra: `FUN_80081890` at `0x80081890` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081890_FUN_80081890.c`
/// - observed: `return *(int *)(p + stage*0x10 + unit*4 + 0xa4) + param_4;`
///
/// # Arguments
/// - `manager`: BG manager base.
/// - `stage`: stage slot, 0..=3.
/// - `unit`: unit slot, 0..=3.
/// - `offset`: byte offset added to the base pointer.
///
/// # Returns
/// `base_pointer + offset`.
///
/// # Safety
/// The `+0xA4` pointer must be non-null (no check is emitted).
///
/// # Confidence
/// high - single add.
pub unsafe fn bg_unit_mesh_offset(manager: usize, stage: u32, unit: u32, offset: i32) -> usize {
    let base = crate::game::layouts::RecBgUnitMeshOffsetManager::at(manager as usize).unk_a4((stage as usize)).unk_a4((unit as usize));
    // A 32-bit `add` (0x800818A4): the sum is a guest address.
    base.wrapping_add(offset as u32) as usize
}

// ---------------------------------------------------------------------------
// 0x80081070
// ---------------------------------------------------------------------------

/// Initialises the 0x328-byte BG manager and publishes it globally.
///
/// The body installs the manager vtable, stores `manager` in
/// [`G_BG_MANAGER`], clears the three handle arrays per stage (BG-layer
/// handles at `+4`, model handles at `+0x34`, resource handles at `+0x2E8`),
/// clears the four texture and four mesh slots per stage (`+0x64`/`+0xA4`),
/// clears all sixteen 0x20-byte BG-unit names (`+0xE4..+0x2E3`) and finally
/// clears the archive handle at `+0x2E4`.
///
/// # Original
/// - Ghidra: `FUN_80081070` at `0x80081070` (652 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80081070_FUN_80081070.c`
/// - observed: `*param_1 = &DAT_8030fdfc;`, `*(r13-0x5890) = param_1;`, then
///   four iterations of a body whose three cursors are `undefined4 *` and
///   therefore advance by `3*4`, `4*4` and `0x20*4` bytes; tail
///   `param_1[0xB9] = 0;`.
///
/// # Arguments
/// - `manager`: caller-allocated 0x328-byte BG manager.
///
/// # Returns
/// `manager`. The original is declared `void`, but `r3` still holds the
/// pointer and [`create_bg_scene`] uses it.
///
/// # Side effects
/// Writes the whole manager body and [`G_BG_MANAGER`].
///
/// # Safety
/// `manager` must be a writable 0x328-byte allocation.
///
/// # Confidence
/// high - every store is visible; the cursor strides (`0xC`, `0x10`, `0x80`
/// bytes) match the field map in the module header.
pub unsafe fn bg_manager_construct(manager: usize) -> usize {
    DBgGlobal::at(manager).set_unk_0(BG_MANAGER_VTABLE as u32);
    write_u32(G_BG_MANAGER, manager as u32);
    for stage in 0..4usize {
        let stage_c = manager + stage * 0xc;
 // puVar1
        let stage_10 = manager + stage * 0x10;
 // puVar2
        // observed: puVar1[1..3], puVar1[0xD..0xF] per stage.
        for unit in 0..3usize {
            crate::game::layouts::RecBgManagerConstructStageC::at(stage_c as usize).set_unk_4(unit, 0);
 // BG-layer handle
            crate::game::layouts::RecBgManagerConstructStageC::at(stage_c as usize).set_unk_34(unit, 0);
 // model handle
            crate::game::layouts::RecBgManagerConstructStage10::at(stage_10 as usize).set_resource(unit, 0);
 // resource handle
        }
        // observed: puVar2[0x19..0x1C] and puVar2[0x29..0x2C] per stage.
        for unit in 0..4usize {
            crate::game::layouts::RecBgManagerConstructStage10::at(stage_10 as usize).set_unk_64(unit, 0);
 // texture handle
            crate::game::layouts::RecBgManagerConstructStage10::at(stage_10 as usize).set_unk_a4(unit, 0);
 // mesh pointer
        }
        // observed: puVar3 advances 0x20 undefined4 slots (= 0x80 bytes) and
        // clears 0x80 bytes, i.e. four 0x20-byte unit names per stage.
        let mut name = manager + DBgGlobal::OFFSET_UNK_E4 + stage * 0x80;
        for _unit in 0..4usize {
            for byte in 0..0x20usize {
                crate::game::layouts::RecBgManagerConstructName::at(name as usize).set_unk_0(byte, 0);
            }
            name += 0x20;
        }
    }
    DBgGlobal::at(manager).set_unk_2e4(0);
 // archive handle
    manager
}
