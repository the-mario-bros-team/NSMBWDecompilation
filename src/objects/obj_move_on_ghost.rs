//! `daObjMoveOnGhost_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80717ae0Interface};
use crate::game::layouts::{ActUnk80717b80};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorState, DaObjMoveOnGhost, FBase};


/// Initialises the `+0x40..+0x68` sub-object of a screen/actor object.
///
/// # Original
/// - Ghidra: `FUN_80717c10` at `0x80717C10` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717c10_FUN_80717c10.c`
///
/// # Arguments
/// * `this` - object whose `+0x40` vtable and `+0x4C` payload are built here.
///
/// # Returns
/// `this`, so the caller can chain the constructor.
///
/// # Side effects
/// Calls `0x80169CD0(this)`, `0x8016A5E0(this+0x4C)`, and writes the vtable
/// words `0x803295D8` then `0x80329548` at `+0x40`; clears `+0x44`, `+0x48` and
/// `+0x68`.
///
/// # Safety
/// `this` must be a writable object of at least `0x6C` bytes whose `+0x40`
/// vtable word may be replaced.
///
/// # Confidence
/// high - both vtable literals and the call are explicit; the second store
/// overwrites the first, which is exactly what the stream does.
pub unsafe fn init_ghost_sub_object_80717c10(this: usize) -> usize {
    abi_call1!(0x8016_9CD0, this);
    ActUnk80717b80::at(this).set_unk_40(0x8032_95D8);
    ActUnk80717b80::at(this).set_unk_44(0);
    ActUnk80717b80::at(this).set_unk_48(0);
    abi_call1!(0x8016_A5E0, this + FBase::OFFSET_MANAGER + 60);
    DBase::at(this).set_kind_string(0);
    ActUnk80717b80::at(this).set_unk_40(0x8032_9548);
    this
}

/// Destroys the `+0x40` sub-object and optionally frees the object.
///
/// # Original
/// - Ghidra: `FUN_80717c80` at `0x80717C80` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717c80_FUN_80717c80.c`
///
/// # Arguments
/// * `this` - object to destroy; `0` is accepted and skipped.
/// * `free` - signed flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x80166A70(this+0x40, -1)`, `0x80169D20(this, -1)` and, for a
/// positive `free`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - both guards, the three calls and the return copy are the whole body.
pub unsafe fn destroy_ghost_sub_object_80717c80(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8016_6A70, this + FBase::OFFSET_MANAGER + 48, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, this, 0xFFFF_FFFF);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Runs the `+0x394` interface callback and snapshots the actor position.
///
/// # Original
/// - Ghidra: `FUN_80717ef0` at `0x8071_7EF0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717ef0_FUN_80717ef0.c`
///
/// # Arguments
/// * `this` - live actor; interface object `+0x394`, position `+0xAC`,
///   snapshot `+0x49FC`.
///
/// # Returns
/// `1` when `0x8006_4F50(this, 0)` is non-zero, otherwise the result of the
/// position-snapshot helper `0x8004_5450(this)`.
///
/// # Side effects
/// On the zero branch: dispatches interface slot `0x10` with `r3 = this +
/// 0x394`, copies the three floats `+0xAC/+0xB0/+0xB4` to
/// `+0x49FC/+0x4A00/+0x4A04`, then calls `0x8004_5450(this)`.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// high - all four calls, the slot `0x10` at the `+0x394` vtable (loaded as a
/// raw slot, not through `vmethod*`, because the vtable is not at offset 0)
/// and the three `lfs`/`stfs` pairs are explicit.
pub unsafe fn snapshot_ghost_position_80717ef0(this: usize) -> u32 {
    if abi_call2!(0x8006_4F50, this, 0) == 0 {
        let interface = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
        abi_call1!(ActUnk80717ae0Interface::at(interface).unk_10() as usize, this + DActorState::OFFSET_STATE_MGR);
        DaObjMoveOnGhost::at(this).set_unk_49fc(DBaseActor::at(this).pos().x());
        DaObjMoveOnGhost::at(this).set_unk_4a00(DBaseActor::at(this).pos().y());
        DaObjMoveOnGhost::at(this).set_unk_4a04(DBaseActor::at(this).pos().z());
        abi_call1!(0x8004_5450, this)
    } else {
        1
    }
}

/// Allocates and constructs the `0x4A10`-byte owner object.
///
/// # Original
/// - Ghidra: `FUN_80717ae0` at `0x80717AE0` (148 bytes)
/// - Symbol: `daObjMoveOnGhost_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717ae0_FUN_80717ae0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` failed.
///
/// # Side effects
/// Allocates `0x4A10` bytes, calls `0x80066FC0`, `0x8007F7A0`, `0x80069020`
/// and builds two `0x2290`-byte arrays of nine elements at `+0x4DC`.
///
/// # Safety
/// The allocator must be available; the result is a raw actor pointer.
///
/// # Confidence
/// high - the size, the two vtables (`0x80307910` then `0x80807DC0`) and the
/// `(0x2290, 2)` array arguments are literal.
pub unsafe fn class_init_80717ae0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4A10) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, 0x8030_7910);
        abi_call1!(0x8007_F7A0, object + 0x3DC);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_7DC0));
        abi_call1!(0x8006_9020, object + 0x4C0);
        abi_call5!(
            0x802D_C9A0,
            object + 0x4DC,
            crate::platform::rel(0x8071_7B80u32),
            crate::platform::rel(0x8071_7CF0u32),
            0x2290,
            2
        );
    }
    object
}

/// Constructs the three fixed arrays of the `0x4A10` owner.
///
/// # Original
/// - Ghidra: `FUN_80717b80` at `0x80717B80` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717b80_FUN_80717b80.c`
///
/// # Arguments
/// * `this` - owner object.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Runs `0x802D C9A0` three times with element size `0x84` and counts `9`,
/// `0x36` and `4` at `+0x0`, `+0x4A4` and `+0x207C`.
///
/// # Safety
/// `this` must be writable up to `+0x207C + 4 * 0x84`.
///
/// # Confidence
/// high - the shared `0x80717C10`/`0x80717C80` callbacks and all three
/// counts are literal register loads.
pub unsafe fn construct_ghost_arrays_80717b80(this: usize) -> usize {
    abi_call5!(0x802D_C9A0, this, crate::platform::rel(0x8071_7C10u32), crate::platform::rel(0x8071_7C80u32), 0x84, 9);
    abi_call5!(
        0x802D_C9A0,
        this + 0x4A4,
        crate::platform::rel(0x8071_7C10u32),
        crate::platform::rel(0x8071_7C80u32),
        0x84,
        0x36
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x207C,
        crate::platform::rel(0x8071_7C10u32),
        crate::platform::rel(0x8071_7C80u32),
        0x84,
        4
    );
    this
}

/// Destroys the three fixed arrays of the `0x4A10` owner.
///
/// # Original
/// - Ghidra: `FUN_80717cf0` at `0x80717CF0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717cf0_FUN_80717cf0.c`
///
/// # Arguments
/// * `this` - owner object, or null.
/// * `count` - positive values additionally free `this` through `0x802B9280`.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Runs the array destructor `0x802DCA98` over `+0x207C` (4), `+0x4A4` (0x36)
/// and `+0x0` (9) with element size `0x84`, then optionally frees `this`.
///
/// # Safety
/// `this` may be null; otherwise it must be the object built by
/// [`construct_ghost_arrays_80717b80`].
///
/// # Confidence
/// high - the descending offsets, the three counts and the `count > 0` test
/// (`cmpwi`/`bc 4,1`) are literal.
pub unsafe fn destroy_ghost_arrays_80717cf0(this: usize, count: i32) -> usize {
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x207C, crate::platform::rel(0x8071_7C80u32), 0x84, 4);
        abi_call4!(0x802D_CA98, this + 0x4A4, crate::platform::rel(0x8071_7C80u32), 0x84, 0x36);
        abi_call4!(0x802D_CA98, this, crate::platform::rel(0x8071_7C80u32), 0x84, 9);
        if count > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}
