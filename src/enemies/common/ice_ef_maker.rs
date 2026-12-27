//! `dIceEfMaker_c`: 6 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B80E0
// ---------------------------------------------------------------------------

/// Initialises one marker/actor record and copies its eight timer values.
///
/// The record's first word becomes `0`, the second stores `index`. When
/// `template` is null the function falls back to row `index` of the
/// `0x80358AA0` table (`0x20` bytes per row); the chosen row is copied by
/// [`d_ice_ef_maker_set_ef_scale`].
///
/// # Original
/// - Ghidra: `FUN_800b80e0` at `0x800B80E0` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b80e0_FUN_800b80e0.c`
/// - observed: `*param_1 = 0; param_1[1] = param_2;`, the
///   `param_3 = &DAT_80358aa0 + param_2 * 8` fallback and
///   `FUN_800b81c0(param_1,param_3)`.
///
/// # Arguments
/// - `this`: record to initialise.
/// - `index`: row index, also stored at `+4`.
/// - `template`: explicit row pointer, or `0` for the built-in table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0`/`+4` and the eight triples written by [`d_ice_ef_maker_set_ef_scale`].
///
/// # Safety
/// `this` must be writable through `+0x824`, and `template` (when non-null)
/// must hold eight readable dwords.
///
/// # Confidence
/// medium - the two stores, the fallback arithmetic and the copy call are
/// literal; the row stride `0x20` is inferred from the eight dwords read by
/// the copy helper.
pub unsafe fn d_ice_ef_maker_init(this: usize, index: i32, template: usize) {
    write_u32(this, 0);
    write_u32(this + 4, index as u32);
    let source = if template == 0 {
        W62_MARKER_TABLE + index as usize * 0x20
    } else {
        template
    };
    platform::call2(0x800B_81C0, this as u32, source as u32);
}

// ---------------------------------------------------------------------------
// 0x800B81C0
// ---------------------------------------------------------------------------

/// Copies eight template dwords into the marker record's three-word groups.
///
/// Each source word is replicated into a triple of adjacent fields:
/// `+0xC/+0x10/+0x14`, `+0x130/...`, `+0x268/...`, `+0x38C/...`, `+0x4B0/...`,
/// `+0x5D4/...`, `+0x6F8/...` and `+0x81C/...` (stride `0x124`).
///
/// # Original
/// - Ghidra: `FUN_800b81c0` at `0x800B81C0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b81c0_FUN_800b81c0.c`
/// - observed: the eight loads `uVar1..uVar8 = param_2[0..7]` and the 24
///   stores grouped three per value.
///
/// # Arguments
/// - `this`: marker record base.
/// - `source`: eight readable dwords.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 24 words of `this`.
///
/// # Safety
/// `this` must cover `+0x828` and `source` must cover `0x20` bytes.
///
/// # Confidence
/// high - every offset and store is literal.
pub unsafe fn d_ice_ef_maker_set_ef_scale(this: usize, source: usize) {
    let values = [
        read_u32(source),
        read_u32(source + 4),
        read_u32(source + 8),
        read_u32(source + 0xC),
        read_u32(source + 0x10),
        read_u32(source + 0x14),
        read_u32(source + 0x18),
        read_u32(source + 0x1C),
    ];
    let bases = [0xCusize, 0x130, 0x268, 0x38C, 0x4B0, 0x5D4, 0x6F8, 0x81C];
    let mut group = 0usize;
    while group < 8 {
        let value = values[group];
        write_u32(this + bases[group], value);
        write_u32(this + bases[group] + 4, value);
        write_u32(this + bases[group] + 8, value);
        group += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8110
// ---------------------------------------------------------------------------

/// Releases every set bit of the eight-slot marker flag word.
///
/// The incoming `r3` is used as an eight-word flag array. A
/// scratch block is filled by `0x8006CED0` from `flags[0x212]` and given the
/// float word at [`W62_MARKER_SCRATCH_F`]; for each set bit the slot object at
/// `flags[0x20A + bit]` is asked through its `+0xC` virtual method whether it
/// can release. A zero answer clears the bit in place.
///
/// # Original
/// - Ghidra: `FUN_800b8110` at `0x800B8110` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8110_FUN_800b8110.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800B8120`/`0x800B8198`; the flag array is the incoming `r3`.
/// - observed: `puVar1 = (uint *)FUN_802dcd74();`, the `iVar3 < 8` loop, the
///   `(*puVar1 & 1 << iVar3)` test, the vtable `+0xC` call and the
///   `*puVar1 & ~(1 << iVar3)` clear.
///
/// # Arguments
/// - `param_1`: packed object / flag array (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears released bits of the flag word and runs one virtual call per set bit.
///
/// # Safety
/// `param_1` must hold eight slot pointers at `+0x828` and every set
/// slot's vtable entry `+0xC` must be callable.
///
/// # Confidence
/// medium - the loop, masks and vtable slot are literal; the scratch word
/// purpose is inferred.
pub unsafe fn d_ice_ef_maker_execute(param_1: u32) {
    let flags = param_1 as usize;
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x18]);
    let base = block.as_mut_ptr() as usize;
    platform::call2(0x8006_CED0, base as u32, read_u32(flags + 0x212 * 4));
    write_u32(base + 8, read_u32(W62_MARKER_SCRATCH_F));
    let mut bit = 0usize;
    while bit < 8 {
        let mask = 1u32 << bit;
        if read_u32(flags) & mask != 0 {
            let object = read_u32(flags + (bit + 0x20A) * 4);
            let vtable = read_u32(object as usize) as usize;
            let method = crate::platform::guest_fn!(read_u32(vtable + 0xC) as usize, fn(u32, u32) -> u32);
            if method(object, base as u32) == 0 {
                write_u32(flags, read_u32(flags) & !mask);
            }
        }
        bit += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B8250
// ---------------------------------------------------------------------------

/// Registers one marker slot through its virtual `activate` entry.
///
/// The slot object is `this[0x20A + index]`; its `+8` virtual method receives
/// the scratch block filled from `this[0x212]` and the float word at
/// [`W62_MARKER_SCRATCH_F`]. The corresponding bit is then set in the flag word
/// at `this+0`.
///
/// # Original
/// - Ghidra: `FUN_800b8250` at `0x800B8250` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b8250_FUN_800b8250.c`
/// - observed: `FUN_8006ced0(auStack_18,param_1[0x212]);`,
///   `(**(code **)(*(int *)param_1[param_2 + 0x20a] + 8))(...)` and
///   `*param_1 = *param_1 | 1 << param_2;`.
///
/// # Arguments
/// - `this`: marker manager whose first word is the flag array.
/// - `index`: slot index `0..7`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the slot's virtual method and sets bit `index` of `this+0`.
///
/// # Safety
/// `this` must hold the slot pointers at `+0x828 + index * 4`; the slot's
/// vtable entry `+8` must be callable.
///
/// # Confidence
/// medium - the index arithmetic, the call and the bit set are literal; the
/// virtual-slot role is inferred from the paired release loop.
pub unsafe fn d_ice_ef_maker_create_effect(this: usize, index: i32) {
    let block = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    let base = block.as_mut_ptr() as usize;
    platform::call2(0x8006_CED0, base as u32, read_u32(this + 0x212 * 4));
    write_u32(base + 8, read_u32(W62_MARKER_SCRATCH_F));
    let offset = (index as u32).wrapping_mul(4).wrapping_add(0x828);
    let object = read_u32((this as u32).wrapping_add(offset) as usize);
    let vtable = read_u32(object as usize) as usize;
    let method = crate::platform::guest_fn!(read_u32(vtable + 8) as usize, fn(u32, u32) -> u32);
    method(object, base as u32);
    write_u32(this, read_u32(this) | 1u32.checked_shl(index as u32 & 63).unwrap_or(0));
}

// ---------------------------------------------------------------------------
// 0x800B82D0
// ---------------------------------------------------------------------------

/// Submits one marker record to the render object with its per-record flags.
///
/// The scratch block is filled from `this+0x848`, receives the float word at
/// [`W62_MARKER_SCRATCH_F`], and is passed to `0x80092720` together with the
/// render object at [`W62_RENDER_OBJECT`]. The flag word starts at
/// `0x800B2EE0(4)` and gains `0x10` when `this+4` is greater than `2`.
///
/// # Original
/// - Ghidra: `FUN_800b82d0` at `0x800B82D0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b82d0_FUN_800b82d0.c`
/// - observed: `FUN_800b2ee0(4)`, the `2 < *(int *)(param_1 + 4)` arm and
///   `FUN_80092720(*(undefined4 *)(unaff_r13 + -0x5798),auStack_18,uVar1,0xffffffff)`.
///
/// # Arguments
/// - `this`: marker record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Issues one render submission.
///
/// # Safety
/// `this+0x848` must be readable and the render object live.
///
/// # Confidence
/// medium - offsets, flag bit and call shape are literal; `0x800B2EE0` is a
/// one-argument forwarder and the flag meanings are unknown.
pub unsafe fn d_ice_ef_maker_hahen_effect(this: usize) {
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x18]);
    let base = block.as_mut_ptr() as usize;
    platform::call2(0x8006_CED0, base as u32, read_u32(this + 0x848));
    write_u32(base + 8, read_u32(W62_MARKER_SCRATCH_F));
    let mut flags = platform::call1(0x800B_2EE0, 4);
    if read_i32(this + 4) > 2 {
        flags |= 0x10;
    }
    platform::call4(
        0x8009_2720,
        read_u32(W62_RENDER_OBJECT),
        base as u32,
        flags,
        0xFFFF_FFFF,
    );
}

// ---------------------------------------------------------------------------
// 0x800B81B0
// ---------------------------------------------------------------------------

/// Empty override; the original body is a single `blr`.
///
/// # Original
/// - Ghidra: `FUN_800b81b0` at `0x800B81B0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b81b0_FUN_800b81b0.c`
/// - observed: `void FUN_800b81b0(void) { return; }`.
///
/// # Arguments
/// None; the callee behind the vtable slot ignores its arguments.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the export is an empty body, so the reconstruction is the same.
pub unsafe fn d_ice_ef_maker_fin() {}
