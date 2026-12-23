//! `dMask`, `dMask_c`: 6 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SMaskBuffersS;
use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DMask};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CAB10
// ---------------------------------------------------------------------------

/// Loads the cave texture selected by the caller's index.
///
/// The path comes from the `cave_bti` table at `0x80317708`; the destination
/// buffer is the fixed `r13-0x7A38` slot.
///
/// # Original
/// - Ghidra: `FUN_800cab10` at `0x800CAB10` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cab10_FUN_800cab10.c`
/// - observed: `FUN_800df180(*(int *)(unaff_r13 + -0x5648) + 4,
///   unaff_r13 + -0x7a38, (&PTR_s_cave_bti_80317708)[param_1]);`.
///
/// # Arguments
/// - `index`: cave texture index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one archive member into the shared path buffer.
///
/// # Safety
/// The archive manager must be mounted and `index` must be inside the table.
///
/// # Confidence
/// medium - the call and all three arguments are literal; the callee's result
/// is discarded, so the loaded handle is not stored here.
pub unsafe fn d_mask_get_mask_tex(index: u32) -> u32 {
    let archive = read_u32(G_ARC_MANAGER) as usize + 4;
    platform::call3(
        W85_ARC_LOAD,
        archive as u32,
        W85_CAVE_PATH as u32,
        crate::game::layouts::GlbW85CaveBtiAt80317708::at(W85_CAVE_BTI as usize).unk_0(index as usize),
    )
}

// ---------------------------------------------------------------------------
// 0x800CB470
// ---------------------------------------------------------------------------

/// Constructs the tiny `0xc`-byte mask-helper record.
///
/// # Original
/// - Ghidra: `FUN_800cb470` at `0x800CB470` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb470_FUN_800cb470.c`
/// - observed: `*param_1 = &DAT_80317768; param_1[1] = 0; param_1[2] = 0;`.
///
/// # Arguments
/// - `this`: record to build.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the vtable and clears the two following words.
///
/// # Safety
/// `this` must be writable for twelve bytes.
///
/// # Confidence
/// high - three literal stores.
pub unsafe fn d_mask_construct(this: usize) {
    let mask = DMask::at(this);
    mask.set_unk_0(0x8031_7768);
    mask.set_unk_4(0);
    mask.set_unk_8(0);
}

// ---------------------------------------------------------------------------
// 0x800CB630
// ---------------------------------------------------------------------------

/// Stores the handle of the requested cave texture in the helper.
///
/// # Original
/// - Ghidra: `FUN_800cb630` at `0x800CB630` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb630_FUN_800cb630.c`
/// - observed: `uVar1 = FUN_800cab10(param_2);` then
///   `*(undefined4 *)(*(int *)(param_1 + 4) + 8) = uVar1;`.
///
/// # Arguments
/// - `this`: owner record.
/// - `index`: cave texture index handed to `0x800CAB10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `[this+4]+8`; loads one archive member.
///
/// # Safety
/// `[this+4]` must be writable and the cave table live.
///
/// # Confidence
/// medium - the call and the store are literal; `0x800CAB10` is translated
/// here as `void`, so the returned handle is taken from the call's `r3`.
pub unsafe fn d_mask_set_texture(this: usize, index: u32) {
    let handle = platform::call1(0x800C_AB10, index);
    SMaskBuffersS::at(DMask::at(this).unk_4() as usize).set_unk_8(handle);
}

// ---------------------------------------------------------------------------
// 0x800CC650
// ---------------------------------------------------------------------------

/// Frees a mask record when both the pointer and the size are positive.
///
/// # Original
/// - Ghidra: `FUN_800cc650` at `0x800CC650` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cc650_FUN_800cc650.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }`
///   and `return param_1;`.
///
/// # Arguments
/// - `this`: record pointer (`0` is accepted).
/// - `size`: when positive, `this` is freed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May free `this`.
///
/// # Safety
/// `this` must be a heap block when `size > 0`.
///
/// # Confidence
/// medium - the guard and the free are literal; the export prints no argument
/// for `0x802B9280`, so the freed pointer is supplied explicitly.
pub unsafe fn d_mask_destruct(this: usize, size: i32) -> usize {
    if this != 0 && size > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CB5D0
// ---------------------------------------------------------------------------

/// Releases the line object's two `+0x04`/`+0x08` sub-objects through slot `+0x14`.
///
/// The first sub-object is released unconditionally, the second only when
/// `+0x08` is non-null (`0x800CB490` leaves it null in the single-strip case).
///
/// # Original
/// - Ghidra: `FUN_800cb5d0` at `0x800CB5D0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb5d0_FUN_800cb5d0.c`
/// - observed: `(**(code **)(**(int **)(param_1 + 4) + 0x14))();` then
///   `if (*(int **)(param_1 + 8) != (int *)0x0) { (**(code **)(**(int **)
///   (param_1 + 8) + 0x14))(); }`.
///
/// # Arguments
/// - `this`: object holding the two sub-object pointers at `+0x04` and `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls into slot `+0x14` of the sub-object vtables.
///
/// # Safety
/// `this+0x04` and `this+0x08` must be readable, the first non-null, and both
/// sub-objects must have a live vtable with slot `+0x14`.
///
/// # Confidence
/// high - both dispatches and the null guard are literal.
pub unsafe fn d_mask_draw(this: usize) {
    let mask = DMask::at(this);
    call_vtable_slot1(mask.unk_4() as usize, 0x14);
    let second = mask.unk_8() as usize;
    if second != 0 {
        call_vtable_slot1(second, 0x14);
    }
}

// ---------------------------------------------------------------------------
// 0x800CB5B0
// ---------------------------------------------------------------------------

/// Tail-calls the `+0x0C` sub-object's `+0x08` virtual slot.
///
/// The export ends in an indirect jump it could not classify as a jump table, so
/// the target is resolved from the two-word chain `this+0x04` → `+0x0C` → slot
/// `+0x08`, exactly as printed.
///
/// # Original
/// - Ghidra: `FUN_800cb5b0` at `0x800CB5B0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb5b0_FUN_800cb5b0.c`
/// - observed: `(**(code **)(**(int **)(*(int *)(param_1 + 4) + 0xc) + 8))();`
///   with the "Could not recover jumptable" warning.
///
/// # Arguments
/// - `this`: object whose `+0x04` holds the sub-object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call through slot `+0x08` of the object at `*(this+4)+0xC`.
///
/// # Safety
/// `this+0x04` and the two chained words must be readable and the slot must be a
/// live no-argument function.
///
/// # Confidence
/// medium - the dispatch chain is literal; only the intermediate tables' roles
/// are inferred.
pub unsafe fn d_mask_execute(this: usize) {
    // r3 = the object at `*(this+4)+0xC`; its vtable's slot 8, tail-called
    // with that object as `this`.
    let object = SMaskBuffersS::at(DMask::at(this).unk_4() as usize).unk_c();
    let vtable = SVtableObjectS::at(object as usize).vtable() as usize;
    let function = read_u32(vtable + 8) as usize;
    platform::call1(function, object);
}
