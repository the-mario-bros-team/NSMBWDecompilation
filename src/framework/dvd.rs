//! `dDvd`: 7 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DDvdLoader, MDvdToMainRam};
use crate::game::stage::*;


/// Runs the three dDyl global initialisers, in order.
///
/// # Original
/// - Ghidra: `FUN_8008f110` at `0x8008F110` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f110_FUN_8008f110.c`
/// - observed: `FUN_8016b220(); FUN_8016b0a0(); FUN_8016bc10(1);`
///
/// # Side effects
/// Initialises the dDyl global state outside this lane.
///
/// # Safety
/// The three callees must be the dDyl initialisers at the shipped addresses.
///
/// # Confidence
/// high - three unconditional calls; only the callee roles are inferred.
pub unsafe fn ddyl_global_init(priority: u32, heap_a: u32, heap_b: u32) {
    // observed: `r3..r5` pass straight through, with `li r6,0`.
    platform::call4(DDYL_INIT_A, priority, heap_a, heap_b, 0);
    platform::call0(DDYL_INIT_B);
    platform::call1(DDYL_INIT_C, 1);
}

/// Constructs a dDyl slot record in its idle state.
///
/// # Original
/// - Ghidra: `FUN_8008f140` at `0x8008F140` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f140_FUN_8008f140.c`
/// - observed: `*this = &DAT_80310e40; this[1] = -1; this[2] = 0;
///   this[3] = 0; this[4] = 0;`
///
/// # Arguments
/// - `this`: address of 0x14 writable bytes.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this..this+0x14` must be writable.
///
/// # Confidence
/// high - vtable and four field stores are explicit.
pub unsafe fn ddyl_slot_construct(this: usize) -> usize {
    let loader = DDvdLoader::at(this);
    DDvdLoader::at(this).set_unk_0_by_1(DDvdLoader::OFFSET_VPTR, DDYL_SLOT_VTABLE as u32);
    loader.set_command(0);
    loader.set_file_size(0xffff_ffff);
    loader.set_heap(0);
    loader.set_data(0);
    this
}

/// Deletes a dDyl slot record.
///
/// # Original
/// - Ghidra: `FUN_8008f170` at `0x8008F170` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f170_FUN_8008f170.c`
/// - observed: `if (this != 0 && 0 < size) FUN_802b9280(); return this;`
///
/// # Arguments
/// - `this`: slot address, or 0.
/// - `size`: when positive, the storage is released.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the start of an allocation when `size > 0`.
///
/// # Confidence
/// medium - the delete call is printed without arguments; `r3`/`r4` still hold
/// `this`/`size`, as in [`stage_object_delete`].
pub unsafe fn ddyl_slot_delete(this: usize, size: i32) -> usize {
    if this != 0 && size > 0 {
        platform::call2(DELETE_ONE, this as u32, size as u32);
    }
    this
}

/// Request step of a disc-file loader: returns the loaded data, starting the load
/// when nothing is running. A finished command without data is deleted and null is
/// returned, so a failing load is started again on the next call.
///
/// When `+0x10` already holds a result it is returned unchanged. Otherwise the
/// slot creates a loader handle on first use (`+0x08`), waits for it to
/// complete (`loader+8 != 0`), moves the loader's `+0x10`/`+0x14` words into
/// the slot, releases the loader and calls the global callback.
///
/// # Original
/// - Ghidra: `FUN_8008f1b0` at `0x8008F1B0` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f1b0_FUN_8008f1b0.c`
/// - observed: `value = *(int*)(this+0x10); if (value == 0) { ... }`;
///   `if (*(int*)(this+8) == 0) { *(this+4) = -1; if (heap == 0)
///   heap = FUN_8016b180(); *(this+0xC) = heap;
///   *(this+8) = FUN_8016bf70(name, arg3, heap); }`
///   `handle = *(int*)(this+8); if (handle == 0 || *(u8*)(handle+8) == 0)
///   value = 0; else { ... move fields ... call callback(name, *(this+0xC)); }`
///
/// # Arguments
/// - `this`: dDyl slot record.
/// - `name`: name/id forwarded to the loader.
/// - `arg3`: second loader argument.
/// - `heap`: loader heap; 0 means the default loader from `0x8016B180`.
///
/// # Returns
/// The acquired result handle, or 0 while the load is still pending.
///
/// # Side effects
/// Creates and releases a loader handle and may invoke the global callback.
///
/// # Safety
/// The slot record and any non-null loader handle must be readable/writable.
///
/// # Confidence
/// medium - the field moves are observed; the callback's two arguments are
/// inferred from the unchanged `r4`/`r5`.
pub unsafe fn ddyl_slot_acquire(this: usize, name: u32, arg3: u32, heap: u32) -> u32 {
    let loader = DDvdLoader::at(this);
    let mut value = loader.data();
    if value == 0 {
        if loader.command() == 0 {
            loader.set_file_size(0xffff_ffff);
            let heap = if heap == 0 {
                call0_ret(DDYL_DEFAULT_LOADER)
            } else {
                heap
            };
            loader.set_heap(heap);
            let handle = platform::call3(DDYL_LOADER_CREATE, name, arg3, heap);
            loader.set_command(handle);
        }
        let handle = loader.command() as usize;
        if handle == 0 || MDvdToMainRam::at(handle).done() == 0 {
            value = 0;
        } else {
            loader.set_data(MDvdToMainRam::at(handle).data());
            loader.set_file_size(MDvdToMainRam::at(handle).file_size());
            MDvdToMainRam::at(handle).set_data(0);
            platform::call1(DDYL_LOADER_RELEASE, loader.command());
            loader.set_command(0);
            let callback = read_u32(G_DDYL_CALLBACK);
            if callback != 0 {
                platform::call2(callback as usize, name, loader.heap());
            }
            value = loader.data();
        }
    }
    value
}

/// Polls a dDyl slot: releases a finished load and rewinds the record to idle.
///
/// # Original
/// - Ghidra: `FUN_8008f2b0` at `0x8008F2B0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f2b0_FUN_8008f2b0.c`
/// - observed: `ok = FUN_8008f3f0(this); if (ok != 0) { *(this+0x10) = 0;
///   *(this+0xC) = 0; *(this+4) = -1; } return ok != 0;`
///
/// # Arguments
/// - `this`: dDyl slot record.
///
/// # Returns
/// `1` when the release test succeeded, `0` otherwise.
///
/// # Side effects
/// May reset three slot fields.
///
/// # Safety
/// `this` must be a live slot record.
///
/// # Confidence
/// high - the three stores and the boolean return are explicit.
pub unsafe fn ddyl_slot_poll(this: usize) -> u32 {
    let loader = DDvdLoader::at(this);
    let ok = ddyl_slot_release_if_loaded(this);
    if ok != 0 {
        loader.set_data(0);
        loader.set_heap(0);
        loader.set_file_size(0xffff_ffff);
    }
    if ok != 0 {
        1
    } else {
        0
    }
}

/// Polls a dDyl slot and runs the vtable slot `+0xC` when the load finished.
///
/// # Original
/// - Ghidra: `FUN_8008f310` at `0x8008F310` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f310_FUN_8008f310.c`
/// - observed: `ok = FUN_8008f3f0(this); if (ok != 0) {
///   (**(code**)(*this + 0xC))(this); *(this+0x10) = 0; *(this+0xC) = 0;
///   *(this+4) = -1; } return ok != 0;`
///
/// # Arguments
/// - `this`: dDyl slot record.
///
/// # Returns
/// `1` when the release test succeeded, `0` otherwise.
///
/// # Side effects
/// Invokes the virtual method and resets three fields.
///
/// # Safety
/// The vtable at `this+0` and its `+0xC` entry must be valid.
///
/// # Confidence
/// high - the virtual call and the stores are explicit.
pub unsafe fn ddyl_slot_poll_release(this: usize) -> u32 {
    let loader = DDvdLoader::at(this);
    let ok = ddyl_slot_release_if_loaded(this);
    if ok != 0 {
        let vtable = DDvdLoader::at(this).unk_0_by_1(DDvdLoader::OFFSET_VPTR) as usize;
        let slot = read_u32(vtable + crate::game::vslot::D_DVD_LOADER_RELEASE_RESOURCE) as usize;
        platform::call1(slot, this as u32);
        loader.set_data(0);
        loader.set_heap(0);
        loader.set_file_size(0xffff_ffff);
    }
    if ok != 0 {
        1
    } else {
        0
    }
}

/// Cancels the request of a disc-file loader whose `+0x08` command is set.
///
/// # Original
/// - Ghidra: `FUN_8008f3f0` at `0x8008F3F0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f3f0_FUN_8008f3f0.c`
/// - observed: `if (*(int*)(this+8) != 0) { ok = FUN_8008f1b0(this,0,0,0);
///   if (ok == 0) return 0; (**(code**)(*this+0xC))(this); } return 1;`
///
/// # Arguments
/// - `this`: dDyl slot record.
///
/// # Returns
/// `0` when the acquire step failed, `1` otherwise.
///
/// # Side effects
/// Waits for the load, then invokes the virtual method.
///
/// # Safety
/// The slot record and its vtable must be valid.
///
/// # Confidence
/// high - the guard, the acquire call and the virtual call are explicit.
pub unsafe fn ddyl_slot_release_if_loaded(this: usize) -> u32 {
    let loader = DDvdLoader::at(this);
    if loader.command() != 0 {
        let value = ddyl_slot_acquire(this, 0, 0, 0);
        if value == 0 {
            return 0;
        }
        let vtable = DDvdLoader::at(this).unk_0_by_1(DDvdLoader::OFFSET_VPTR) as usize;
        let slot = read_u32(vtable + crate::game::vslot::D_DVD_LOADER_RELEASE_RESOURCE) as usize;
        platform::call1(slot, this as u32);
    }
    1
}
