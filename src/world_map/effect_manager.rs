//! `dWmEffectManager_c`: the parameter record of the world-map effect manager,
//! 7 functions.
//!
//! Start at [`effect_param_t_ctor`] (its first function). The fields are typed by the
//! [`EffectParamT`] view of guest memory
//! (`layouts/worldmap/EffectParam_t.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::RecDWmEffectManagerGetEmptyEffectSlotRecord;
use crate::game::layouts::{EffectParamT, RecDWmEffectManagerInitializeRecord, RecWmEffectSlotSpawnSlot};


// ===========================================================================
// WorldMap effect slot table (cluster D)
//// The 0x55-record slot pool used by the WorldMap effect subsystem. Evidence:
// the neighbouring 0x80103580 - now [`wm_effect_name`] - returns strings such
// as `Wm_cs_mrlandsmoke`, `Wm_cs_footsmoke`, `Wm_cs_landwater` and
// `Wm_en_burst_m`. The two cluster-E motion helpers 0x80103840 and 0x80103E20
// are numerically interleaved with these addresses but live in the shared
// transform section below.
// ===========================================================================
/// Constructs the sub-object at `base + 0x24`.
///
/// Calls `0x802D7AA0(base + 0x24)`, overwrites the first word with the vtable
/// address `0x80329958`, then clears the fields at `+0x138`, `+0x13C`,
/// `+0x140`, `+0x141`, `+0x144` and `+0x148`.
///
/// # Original
/// - Ghidra: `FUN_80102F90` at `0x80102F90` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80102f90_FUN_80102f90.c`
///
/// # Arguments
/// - `base`: address of a 0x150-byte slot. Its sub-object starts at `+0x24`.
///
/// # Returns
/// `base`, unchanged (constructor convention).
///
/// # Side effects
/// Calls `0x802D7AA0` and writes the vtable plus six fields inside the slot.
///
/// # Safety
/// `base` must point to a writable 0x14C-byte region; `0x802D7AA0` must accept
/// the sub-object pointer.
///
/// # Confidence
/// high for the writes; medium for the "constructor" role.
pub unsafe fn effect_param_t_ctor(base: usize) -> usize {
    let param = EffectParamT::at(base);
    let sub = base + SLOT_SUBOBJECT_OFFSET;
    platform::call1(FUN_802D7AA0, sub as u32);
    platform::write_u32(sub, VTABLE_80329958 as u32);
    param.set_unk_138(0);
    param.set_unk_13c(0);
    param.set_unk_140(0);
    param.set_unk_141(0);
    param.set_unk_144(0);
    param.set_unk_148(0);
    base
}

/// Destroys the sub-object at `base + 0x24` and optionally frees `base`.
///
/// Restores the vtable, calls `0x8016D4B0(sub)`, then calls
/// `0x802D7B20(sub, 0)`. When `free_base > 0`, calls `0x802B9280(base)`
/// afterwards. Returns `base` even when it is null.
///
/// # Original
/// - Ghidra: `FUN_80103000` at `0x80103000` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103000_FUN_80103000.c`
///
/// # Arguments
/// - `base`: slot address, or 0.
/// - `free_base`: when positive, run the final free call. Ghidra's `int`
///   comparison is preserved (`> 0`).
///
/// # Returns
/// `base` (null is returned unchanged).
///
/// # Side effects
/// Writes the vtable at `base + 0x24`, calls two destructor helpers, and
/// possibly `0x802B9280(base)`.
///
/// # Safety
/// When `base != 0`, `base + 0x24` must be a valid sub-object. All three call
/// targets must accept the arguments shown.
///
/// # Confidence
/// high - the branch structure and call sequence are explicit.
pub unsafe fn effect_param_t_dtor(base: usize, free_base: i32) -> usize {
    if base != 0 {
        let sub = base + SLOT_SUBOBJECT_OFFSET;
        // observed: this check is redundant because base != 0 implies
        // base + 0x24 != 0 on the 32-bit target; kept for fidelity.
        if sub != 0 {
            platform::write_u32(sub, VTABLE_80329958 as u32);
            platform::call1(FUN_8016D4B0, sub as u32);
            platform::call2(FUN_802D7B20, sub as u32, 0);
        }
        if free_base > 0 {
            platform::call1(FUN_802B9280, base as u32);
        }
    }
    base
}

/// Initialises all 0x55 slot records and their trailing active bytes.
///
/// For each record the function writes `+0x04 = 0x2F`, clears
/// `+0x08..+0x18`, copies three globals into `+0x1C..+0x24`, advances by
/// 0x150 and clears the byte at the new base. Consequently the last clear lands
/// at `base + 0x55 * 0x150`, i.e. one byte past the 0x55 records.
///
/// # Original
/// - Ghidra: `FUN_80103150` at `0x80103150` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103150_FUN_80103150.c`
///
/// # Arguments
/// - `base`: address of the first 0x150-byte record. Must be writable for
///   `0x55 * 0x150 + 1` bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 0x55 records and the trailing active byte. Reads
/// `0x80377DC8`, `0x80377DCC` and `0x80377DD0` once per record.
///
/// # Safety
/// The whole `0x55 * 0x150 + 1` byte region must be writable and must not
/// overlap the three global initial-value words.
///
/// # Confidence
/// high - the loop body is fully explicit. The record layout is unusual; it is
/// preserved literally rather than normalised.
pub unsafe fn d_wm_effect_manager_initialize(base: usize) {
    let mut record = base;
    let mut remaining: i32 = SLOT_COUNT;
    loop {
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_4(SLOT_INITIAL_TAG);
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_8(0);
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_c(0);
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_10(0);
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_14(0);
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_18(0);
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_1c(platform::read_u32(INIT_WORD_80377DC8));
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_20(platform::read_u32(INIT_WORD_80377DCC));
        RecDWmEffectManagerInitializeRecord::at(record).set_unk_24(platform::read_u32(INIT_WORD_80377DD0));
        record += SLOT_STRIDE;
        platform::write_u8(record, 0);
        remaining -= 1;
        if remaining == 0 {
            return;
        }
    }
}

/// Clears the active byte associated with slot `index`.
///
/// The byte is at `base + index * 0x150 + 0x150`. This is literally the first
/// byte of the following record, matching the layout used by
/// [`d_wm_effect_manager_get_empty_effect_slot`] and the allocator at `0x80103440`.
///
/// # Original
/// - Ghidra: `FUN_801034E0` at `0x801034E0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801034e0_FUN_801034e0.c`
///
/// # Arguments
/// - `base`: address of slot record 0.
/// - `index`: signed slot index; no bounds check.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one zero byte.
///
/// # Safety
/// The computed byte address must be writable.
///
/// # Confidence
/// high - single store with an explicit offset.
pub unsafe fn d_wm_effect_manager_end_effect(base: usize, index: i32) {
    let addr = (base as isize
        + (index as isize) * SLOT_STRIDE as isize
        + SLOT_ACTIVE_OFFSET as isize) as usize;
    platform::write_u8(addr, 0);
}

/// Finds the first slot whose active byte is zero.
///
/// Scans 0x55 slots in groups of five. The active byte for slot *i* is at
/// `base + (i + 1) * 0x150`, i.e. at the start of the next record. Returns the
/// slot index, or -1 when all 0x55 slots are active.
///
/// # Original
/// - Ghidra: `FUN_80103500` at `0x80103500` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103500_FUN_80103500.c`
///
/// # Arguments
/// - `base`: address of slot record 0.
///
/// # Returns
/// First free index in `0..0x55`, or `-1` if none is free.
///
/// # Side effects
/// None; only reads active bytes.
///
/// # Safety
/// The active bytes `base + 0x150 + i * 0x150` for `i in 0..0x55` must be
/// readable. That is 0x55 bytes spread over the table.
///
/// # Confidence
/// high - the unrolled five-way test and the 0x11 iteration count are explicit.
pub unsafe fn d_wm_effect_manager_get_empty_effect_slot(base: usize) -> i32 {
    let mut record = base;
    let mut index: i32 = 0;
    let mut groups: i32 = 0x11;
    loop {
        // `found` mirrors Ghidra's `iVar2`, which is set before each test.
        let mut found = index;
        let mut hit = false;
        if WmByteCell::at(record + RecDWmEffectManagerGetEmptyEffectSlotRecord::OFFSET_UNK_0 + SLOT_ACTIVE_OFFSET).value() == 0 {
            hit = true;
        } else {
            found = index + 1;
            if WmByteCell::at(record + RecDWmEffectManagerGetEmptyEffectSlotRecord::OFFSET_UNK_0 + SLOT_ACTIVE_1).value() == 0 {
                hit = true;
            } else {
                found = index + 2;
                if WmByteCell::at(record + RecDWmEffectManagerGetEmptyEffectSlotRecord::OFFSET_UNK_0 + SLOT_ACTIVE_2).value() == 0 {
                    hit = true;
                } else {
                    found = index + 3;
                    if WmByteCell::at(record + RecDWmEffectManagerGetEmptyEffectSlotRecord::OFFSET_UNK_0 + SLOT_ACTIVE_3).value() == 0 {
                        hit = true;
                    } else {
                        found = index + 4;
                        if WmByteCell::at(record + RecDWmEffectManagerGetEmptyEffectSlotRecord::OFFSET_UNK_0 + SLOT_ACTIVE_4).value() == 0 {
                            hit = true;
                        }
                    }
                }
            }
        }
        if hit {
            return found;
        }
        record += 0x690;
        index += 5;
        groups -= 1;
        if groups == 0 {
            break;
        }
    }
    if index == SLOT_COUNT {
        -1
    } else {
        index
    }
}

/// Spawns or refreshes one effect slot.
///
/// The function selects the slot at `base + index * 0x150`. If the slot's
/// `+0x08` or `+0x0C` word is zero it copies the three-word transform from the
/// pointer at `+0x18`; otherwise it calls `0x800FC4F0` to build a transform in
/// a local buffer. It then maps `slot+0x04` through [`wm_effect_name`],
/// validates the name with `0x802E1BD0(name, "", 1)`, and, when valid, calls
/// the slot sub-object's vtable slot `+0xA0` with
/// `(sub, name, 0, transform, +0x10, +0x14)`.
///
/// # Original
/// - Ghidra: `FUN_80103220` at `0x80103220` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103220_FUN_80103220.c`
///
/// # Arguments
/// * `base` - first `0x150`-byte slot record.
/// * `index` - signed slot index; no bounds check.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the slot transform at `+0x1C..+0x24` and may spawn an effect through
/// the slot's vtable.
///
/// # Safety
/// `base + index * 0x150` must be a valid slot; `+0x28` must be a live
/// sub-object when a name is valid.
///
/// # Confidence
/// high - every branch and store is explicit; only the field roles are
/// inferred from the neighbouring slot functions.
pub unsafe fn wm_effect_slot_spawn(base: usize, index: i32) {
    let slot = (base as isize + (index as isize) * SLOT_STRIDE as isize) as usize;
    if RecWmEffectSlotSpawnSlot::at(slot).unk_8() == 0 || RecWmEffectSlotSpawnSlot::at(slot).unk_c() == 0 {
        let src = RecWmEffectSlotSpawnSlot::at(slot).unk_18() as usize;
        if src != 0 {
            RecWmEffectSlotSpawnSlot::at(slot).set_unk_1c(platform::read_u32(src));
            RecWmEffectSlotSpawnSlot::at(slot).set_unk_20(platform::read_u32(src + 4));
            RecWmEffectSlotSpawnSlot::at(slot).set_unk_24(platform::read_u32(src + 8));
        }
    } else {
        let mut transform = crate::platform::GuestLocal::new( [0u32; 3]);
        // observed 0x8010324C..0x8010325C: `r4`/`r5` are the two words just
        // tested.
        platform::call3(
            FUN_800FC4F0,
            transform.as_mut_ptr() as u32,
            RecWmEffectSlotSpawnSlot::at(slot).unk_8(),
            RecWmEffectSlotSpawnSlot::at(slot).unk_c(),
        );
        RecWmEffectSlotSpawnSlot::at(slot).set_unk_1c(transform[0]);
        RecWmEffectSlotSpawnSlot::at(slot).set_unk_20(transform[1]);
        RecWmEffectSlotSpawnSlot::at(slot).set_unk_24(transform[2]);
    }
    let name = wm_effect_name(base, RecWmEffectSlotSpawnSlot::at(slot).unk_4());
    if platform::call3(
        FUN_802E1BD0,
        name as u32,
        EMPTY_EFFECT_NAME as u32,
        1,
    ) != 0
    {
        let sub = slot + 0x28;
        let vtable = platform::read_u32(sub) as usize;
        let entry = platform::read_u32(vtable + 0xA0) as usize;
        platform::call6(
            entry,
            sub as u32,
            name as u32,
            0,
            (slot + 0x1C) as u32,
            RecWmEffectSlotSpawnSlot::at(slot).unk_10(),
            RecWmEffectSlotSpawnSlot::at(slot).unk_14(),
        );
    }
}

/// Validates an effect name and calls the global effect spawner.
///
/// `0x80103580(base, tag)` returns the effect string. The string is checked
/// with `0x802E1BD0(name, "", 1)`; when the check succeeds the function calls
/// `0x8016C890(name, 0, transform, arg4, arg5)`.
///
/// # Original
/// - Ghidra: `FUN_80103390` at `0x80103390` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103390_FUN_80103390.c`
///
/// # Arguments
/// * `base` - effect-slot table base.
/// * `tag` - effect id; Ghidra drops the two arguments at the
///   `FUN_80103580()` call, but the wrapper's `param_1`/`param_2` are the only
///   live values here.
/// * `transform` - pointer to the `0x18`-byte transform buffer.
/// * `arg4`, `arg5` - extra spawn arguments.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn an effect through `0x8016C890`.
///
/// # Safety
/// The name returned by [`wm_effect_name`] must be a valid C string, and the
/// transform pointer must be readable for the spawner.
///
/// # Confidence
/// medium - the Ghidra call omits the name-lookup arguments; the forwarding of
/// `base`/`tag` is inferred from the caller.
pub unsafe fn wm_effect_spawn_named(
    base: usize,
    tag: u32,
    transform: u32,
    arg4: u32,
    arg5: u32,
) {
    let name = wm_effect_name(base, tag);
    if platform::call3(
        FUN_802E1BD0,
        name as u32,
        EMPTY_EFFECT_NAME as u32,
        1,
    ) != 0
    {
        platform::call5(FUN_8016C890, name as u32, 0, transform, arg4, arg5);
    }
}
