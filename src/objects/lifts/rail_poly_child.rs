//! `daEnRailPolyChild_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80aebb90IndexPtr};
use crate::game::layouts::{DaEnRailPolyChildC};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnRailPolyChild, FBase};
use crate::game::layouts::{DActor, DaEnRailPolyChildRec, DaEnRailPolyChildRecord, DaEnRailPolyChildTarget};
use crate::game::layouts::{DBase};
use crate::game::layouts::{DaEnRailPolyChildChild};


/// Constructor of the `0x730`-byte actor: installs the class vtable and builds
/// the embedded holders.
///
/// The export recovers `this` through the `0x802DCD60` prologue, so the Rust
/// takes it as an argument (the same convention as [`hnswich_call_virtual_3fc_on_flagged_slot_players_80a77820`]).
///
/// # Original
/// - Ghidra: `FUN_80aeba30` at `0x80AEBA30` (280 bytes)
/// - Symbol: `daEnRailPolyChild_c::daEnRailPolyChild_c()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeba30_FUN_80aeba30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the `_restgpr_22` epilogue call (`0x802DCDAC`). The image ends
///   `mr r3,r22` / `bl _restgpr_22`, so the value the old `call1` passed to the
///   helper was the function's return value: the constructed `actor`.
///
/// # Arguments
/// * `actor` - freshly allocated `0x730`-byte block; the incoming `r3`.
///
/// # Returns
/// The constructed `actor` pointer.
///
/// # Side effects
/// Writes the class vtable `0x80B61270` at `+0x60`, the three holder vtables,
/// two `0x8015FC90` holder pairs, the `+0x5A4` matrix, the `+0x5C4` clip
/// holder and the `+0x604` object, and calls the base constructor.
///
/// # Safety
/// `actor` must be a writable `0x730`-byte block allocated by `0x801628C0`.
///
/// # Confidence
/// medium - every store and call is literal; the holder roles are inferred
/// from the `0x8015FC90`/`0x80169CD0` initialiser shapes and the class name is
/// not printed in this export.
pub unsafe fn da_en_rail_poly_child_c(actor: usize) -> usize {
    call1(FN_80094E80, actor as u32);

    DaEnRailPolyChild::at(actor).set_unk_524(crate::platform::rel(0x80B6_1530));
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x80B6_1270));
    DaEnRailPolyChild::at(actor).set_unk_528(crate::platform::rel(0x80B6_15A0));
    DaEnRailPolyChild::at(actor).set_unk_52c(crate::platform::rel(0x80B5_6E48));
    DaEnRailPolyChild::at(actor).set_unk_530(crate::platform::rel(0x80B6_15D0));
    DaEnRailPolyChild::at(actor).set_unk_534(crate::platform::rel(0x80B6_15E8));
    DaEnRailPolyChild::at(actor).set_binding_a_owner(actor as u32);
    DaEnRailPolyChild::at(actor).set_unk_53c(0);
    call4(
        0x8015_FC90,
        (actor + 0x540) as u32,
        (actor + DaEnRailPolyChild::OFFSET_UNK_52C) as u32,
        (actor + DaEnRailPolyChild::OFFSET_UNK_530) as u32,
        0x8037_7A04,
    );

    DaEnRailPolyChild::at(actor).set_unk_564(crate::platform::rel(0x80B6_15A0));
    DaEnRailPolyChild::at(actor).set_unk_528(crate::platform::rel(0x80B6_1570));
    DaEnRailPolyChild::at(actor).set_unk_568(crate::platform::rel(0x80B5_6E48));
    DaEnRailPolyChild::at(actor).set_unk_56c(crate::platform::rel(0x80B6_15D0));
    DaEnRailPolyChild::at(actor).set_unk_570(crate::platform::rel(0x80B6_15E8));
    DaEnRailPolyChild::at(actor).set_binding_b_owner(actor as u32);
    DaEnRailPolyChild::at(actor).set_unk_578(0);
    call4(
        0x8015_FC90,
        (actor + 0x57C) as u32,
        (actor + DaEnRailPolyChild::OFFSET_UNK_568) as u32,
        (actor + DaEnRailPolyChild::OFFSET_UNK_56C) as u32,
        0x8037_7A04,
    );

    DaEnRailPolyChild::at(actor).set_unk_564(crate::platform::rel(0x80B6_1570));
    DaEnRailPolyChild::at(actor).set_binding_a_link((actor + DaEnRailPolyChild::OFFSET_UNK_528) as u32);
    DaEnRailPolyChild::at(actor).set_unk_524(crate::platform::rel(0x80B6_14F0));
    call1(FN_80069020, (actor + 0x5A4) as u32);
    DaEnRailPolyChild::at(actor).set_unk_5c0(0);
    call1(FN_80169CD0, (actor + 0x5C4) as u32);
    call1(FN_8007F7A0, (actor + 0x604) as u32);
    actor
}

/// Free helper of the `0x730`-byte actor: frees without touching `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80aebb90` at `0x80AEBB90` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aebb90_FUN_80aebb90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - block to free; may be null.
/// * `free` - positive (as `i32`) to release the memory.
///
/// # Returns
/// The `actor` pointer.
///
/// # Side effects
/// Calls the allocator free when `free > 0`.
///
/// # Safety
/// A non-null `actor` must be an allocated instance.
///
/// # Confidence
/// high - the guard, the free call and the returned pointer are literal.
pub unsafe fn free_when_flagged_80aebb90(actor: usize, free: u32) -> usize {
    if actor != 0 && (free as i32) > 0 {
        // observed: the export prints the free with no argument; `r3` still
        // holds the receiver at this point.
        call1(0x802B_9280, actor as u32);
    }
    actor
}

/// Destructor of the `0x730`-byte actor: releases the `+0x18` sub-object, then
/// optionally frees.
///
/// # Original
/// - Ghidra: `FUN_80aebbd0` at `0x80AEBBD0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aebbd0_FUN_80aebbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer; may be null.
/// * `free` - positive (as `i32`) to release the memory after the sub-object.
///
/// # Returns
/// The `actor` pointer.
///
/// # Side effects
/// Calls `0x8015F9F0(actor + 0x18, 0)` and, when `free > 0`, the free.
///
/// # Safety
/// The sub-object at `+0x18` must be live.
///
/// # Confidence
/// high - the nested guards, the sub-object release and the free are literal.
pub unsafe fn destroy_state_object_80aebbd0(actor: usize, free: u32) -> usize {
    if actor != 0 {
        call2(0x8015_F9F0, (actor + FBase::OFFSET_MANAGER + 8) as u32, 0);
        if (free as i32) > 0 {
            call1(0x802B_9280, actor as u32);
        }
    }
    actor
}

/// Second destructor copy; byte-identical to [`destroy_state_object_80aebbd0`].
///
/// # Original
/// - Ghidra: `FUN_80aebc30` at `0x80AEBC30` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aebc30_FUN_80aebc30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer; may be null.
/// * `free` - positive (as `i32`) to release the memory after the sub-object.
///
/// # Returns
/// The `actor` pointer.
///
/// # Side effects
/// Calls `0x8015F9F0(actor + 0x18, 0)` and, when `free > 0`, the free.
///
/// # Safety
/// The sub-object at `+0x18` must be live.
///
/// # Confidence
/// high - the nested guards, the sub-object release and the free are literal.
pub unsafe fn destroy_state_object_80aebc30(actor: usize, free: u32) -> usize {
    if actor != 0 {
        call2(0x8015_F9F0, (actor + FBase::OFFSET_MANAGER + 8) as u32, 0);
        if (free as i32) > 0 {
            call1(0x802B_9280, actor as u32);
        }
    }
    actor
}

// ---------------------------------------------------------------------------
// 103c. The follow-controller helpers (`0x80AEC610..0x80AECD10`)
// ---------------------------------------------------------------------------
//
// The class that owns the `+0x71C` effect handle keeps a four-player latch
// block at `+0x722..+0x729`, one timer word per player at `+0x70C..+0x718` and
// a cached offset triple at `+0x700..+0x708`. `0x80162D50(0x1E9, prev)`
// enumerates the effect records of class `0x1E9` and `0x80162D00(handle)`
// resolves the handle back to the live object.

/// Refreshes the four-player latch block and its per-player timers.
///
/// For every child of the `+0x610` list whose slot byte `+0x38C` is 1 or 2,
/// the class virtual `+0x6C` returns a pointer to a player index; the matching
/// latch `+0x722 + index` is set. A player whose previous latch `+0x726..+0x729`
/// was set but is missing now gets the `+0x6E8` word as its timer and sets the
/// dirty flag `+0x721`. The previous latches are then copied from the current
/// ones.
///
/// # Original
/// - Ghidra: `FUN_80aec610` at `0x80AEC610` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aec610_FUN_80aec610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner of the latch block.
///
/// # Side effects
/// Writes `+0x721..+0x729` and `+0x70C..+0x718`; calls one virtual per child.
///
/// # Safety
/// The `+0x610` child chain, every child vtable and its `+0x6C` slot must be
/// valid, and the virtual must return a pointer to a byte in `0..4`.
///
/// # Confidence
/// medium - every store and the loop are literal; the latch/timer roles are
/// inferred from the ordering of the block.
pub unsafe fn refresh_rail_poly_latches_80aec610(actor: usize) {
    DaEnRailPolyChild::at(actor).set_latch_dirty(0);
    if DaEnRailPolyChild::at(actor).latch_enabled() == 0 {
        return;
    }

    let zero = read_f32(crate::platform::rel(0x80B3_11D8)); // 0.0
    DaEnRailPolyChild::at(actor).set_player_latch_0(0);
    DaEnRailPolyChild::at(actor).set_player_timer_0(zero);
    DaEnRailPolyChild::at(actor).set_player_latch_1(0);
    DaEnRailPolyChild::at(actor).set_player_timer_1(zero);
    DaEnRailPolyChild::at(actor).set_player_latch_2(0);
    DaEnRailPolyChild::at(actor).set_player_timer_2(zero);
    DaEnRailPolyChild::at(actor).set_player_latch_3(0);
    DaEnRailPolyChild::at(actor).set_player_timer_3(zero);

    let mut child = DaEnRailPolyChild::at(actor).child_list_head() as usize;
    while child != 0 {
        let slot = DaEnRailPolyChildChild::at(child).unk_4() as usize;
        if slot != 0 {
            let kind = DActor::at(slot).kind();
            if kind == 1 || kind == 2 {
                let vtable = platform::read_u32(slot + DBase::OFFSET_VPTR) as usize;
                let index_ptr = call1(platform::read_u32(vtable + 0x6C) as usize, slot as u32);
                // observed 0x80AEC6A8/0x80AEC6AC: `extsb` then `add r3,r29,r0`,
                // so the sentinel `-1` lands on `+0x721`.
                let index = ActUnk80aebb90IndexPtr::at(index_ptr as usize).unk_0() as i8 as isize;
                platform::write_u8((actor as isize + 0x722 + index) as usize, 1);
            }
        }
        child = DaEnRailPolyChildChild::at(child).unk_6c() as usize;
    }

    for i in 0..4usize {
        if platform::read_u8(actor + DaEnRailPolyChild::OFFSET_UNK_726 + i) != 0 && platform::read_u8(actor + DaEnRailPolyChild::OFFSET_PLAYER_LATCH_0 + i) == 0 {
            crate::game::layouts::DaEnRailPolyChild::at(actor).set_arr_70c(i, DaEnRailPolyChild::at(actor).latch_timer_init());
            DaEnRailPolyChild::at(actor).set_latch_dirty(1);
        }
    }
    for i in 0..4usize {
        platform::write_u8(actor + DaEnRailPolyChild::OFFSET_UNK_726 + i, platform::read_u8(actor + DaEnRailPolyChild::OFFSET_PLAYER_LATCH_0 + i));
    }
}

/// Finds the effect record of class `0x1E9` that matches the owner's slot,
/// stores its first word and enters the `0x80B77610` state.
///
/// The match compares `(owner[+0x4] >> 4) & 0xF` with the same field of the
/// record, so the record's slot nibble has to agree with the owner's.
///
/// # Original
/// - Ghidra: `FUN_80aec7b0` at `0x80AEC7B0` (152 bytes)
/// - Symbol: `daEnRailPolyChild_c::executeState_WaitCtParent()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aec7b0_FUN_80aec7b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner with the slot word at `+0x4`.
///
/// # Side effects
/// Writes `+0x71C` and may change state through virtual slot `+0xD4`.
///
/// # Safety
/// The effect enumeration and the class vtable must be valid.
///
/// # Confidence
/// medium - the enumeration, the nibble test and the state word are literal;
/// the `+0x71C` word is inferred to be the resolved handle because
/// [`initialize_state_move_80aec850`] resolves it with `0x80162D00`.
pub unsafe fn execute_state_wait_ct_parent(actor: usize) {
    let slot = (FBase::at(actor).params() >> 4) & 0xF;
    let mut record = 0usize;
    loop {
        record = call2(0x8016_2D50, 0x1E9, record as u32) as usize;
        if record == 0 {
            break;
        }
        if (DaEnRailPolyChildRecord::at(record as usize).unk_4() >> 4) & 0xF == slot {
            DaEnRailPolyChild::at(actor).set_effect_handle(FBase::at(record as usize).id());
            switch_state(actor, crate::platform::rel(0x80B7_7610));
        }
    }
}

/// Recomputes the cached offset triple `+0x700..+0x708` from the live effect
/// object behind `+0x71C`.
///
/// # Original
/// - Ghidra: `FUN_80aec850` at `0x80AEC850` (116 bytes)
/// - Symbol: `daEnRailPolyChild_c::initializeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aec850_FUN_80aec850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner with the anchors at `+0x6F4..+0x6FC`.
///
/// # Side effects
/// Writes the three deltas when the handle resolves.
///
/// # Safety
/// `+0x71C` must be a live handle or 0.
///
/// # Confidence
/// high - the guard, the resolve call and the three subtractions are literal.
pub unsafe fn initialize_state_move_80aec850(actor: usize) {
    let target = call1(0x8016_2D00, DaEnRailPolyChild::at(actor).effect_handle()) as usize;
    if target != 0 {
        DaEnRailPolyChild::at(actor).cached_offset().set_x(DaEnRailPolyChild::at(actor).anchor().x() - DaEnRailPolyChildTarget::at(target).unk_3ec());
        DaEnRailPolyChildC::at(actor).set_unk_704(DaEnRailPolyChild::at(actor).anchor().y() - DaEnRailPolyChildTarget::at(target).unk_3f0());
        DaEnRailPolyChildC::at(actor).set_unk_708(DaEnRailPolyChild::at(actor).anchor().z() - DaEnRailPolyChildTarget::at(target).unk_3f4());
    }
}

/// Places the owner at the live effect object's position plus the cached offset,
/// with z fixed at `-10.0`.
///
/// When the handle no longer resolves, `0x80162510(actor)` runs first (the
/// original then still reads the object, which is the "the call does not
/// return" convention). The x and y legs are `target + cache`, and the z leg
/// is the constant `-10.0` (`0x80B311C4`).
///
/// # Original
/// - Ghidra: `FUN_80aec8e0` at `0x80AEC8E0` (144 bytes)
/// - Symbol: `daEnRailPolyChild_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aec8e0_FUN_80aec8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner with the cache at `+0x700..+0x708`.
///
/// # Side effects
/// Writes the owner's `+0xAC..+0xB4`, or releases the owner.
///
/// # Safety
/// The resolve must succeed, or `0x80162510` must not return.
///
/// # Confidence
/// medium - every call and store is literal; the `-10.0` z leg is a raw
/// constant whose role is not explained by the export.
pub unsafe fn execute_state_move_80aec8e0(actor: usize) {
    let target = call1(0x8016_2D00, DaEnRailPolyChild::at(actor).effect_handle()) as usize;
    if target == 0 {
        // observed: the export reads `target + 0xAC` unconditionally after
        // this call, i.e. the release path is not expected to return.
        call1(0x8016_2510, actor as u32);
    }

    let target_x = DBaseActor::at(target).pos().x();
    DBaseActor::at(actor).pos().set_y(DBaseActor::at(target).pos().y() + DaEnRailPolyChild::at(actor).cached_offset().y());
    DBaseActor::at(actor).pos().set_x(target_x + DaEnRailPolyChild::at(actor).cached_offset().x());
    DBaseActor::at(actor).pos().set_z(read_f32(crate::platform::rel(0x80B3_11C4))); // -10.0
}

// --- 126c. The two conditional table-walk twins ------------------------------

// --- 126c.1 `0x80AEC4E0` `+0x5C4` record list rebuild ------------------------

/// Rebuilds the `+0x5C4` record list from a 32-entry iterator.
///
/// `0x80168400(rec)` yields the iterator, whose element count comes from
/// `0x8023B8C0`. For each element the object at `u32[rec+4]` is asked through
/// its vtable slot 2 with the functor `0x802F8FF0`; a false answer substitutes a
/// null object rather than skipping the slot. `0x8025C660` gathers the
/// activation record, `0x8025C510` and `0x8023D120` reduce it to one descriptor
/// word, and the 8-byte `{ element + 0x3F0, 0xFFFFFFFF }` pair is handed to
/// `0x8023DC10`.
///
/// # Original
/// - Ghidra: `FUN_80aec4e0` at `0x80AEC4E0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aec4e0_FUN_80aec4e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rec`: `r4`, the record head whose `+0x04` word is the object pointer.
///   The incoming `r3` is never read, so the port drops it.
///
/// # Side effects
/// Calls eight `main.dol` helpers and one vtable slot; the descriptors reach the
/// resource layer through `0x8023DC10`.
///
/// # Safety
/// `rec` must stay live for the whole walk and `u32[rec+4]`, when non-zero,
/// must be an object with a slot-2 entry at `+0x08`.
///
/// # Confidence
/// medium - the loop bound, the null substitution, the `0x3F0` bias and the
/// descriptor stores are literal, but `0x8023D170`, `0x8023DC10` and the
/// functor `0x802F8FF0` are unledgered `main.dol` symbols, so what the 8-byte
/// descriptor means is not established.
pub unsafe fn rebuild_rail_poly_child_records_80aec4e0(rec: usize) {
    let mut iterator = crate::platform::GuestLocal::at_frame(0x1c, call1(0x8016_8400, rec as u32));
    let mut index: u32 = 0;

    while index < call1(0x8023_B8C0, (iterator.as_mut_ptr() as *mut u32) as u32) {
        let object = DaEnRailPolyChildRec::at(rec).unk_4() as usize;
        let mut accepted = false;
        if object != 0 {
            // observed: the functor word is staged on the stack and the *slot*
            // address is the second argument.
            let mut functor = crate::platform::GuestLocal::at_frame(8, W144_FUNCTOR_802F8FF0 as u32);
            accepted = w141_vcall1(
                object as u32,
                8,
                (functor.as_mut_ptr() as *mut u32) as u32,
            ) != 0;
        }

        // observed: a rejected object is replaced by null, not skipped.
        let source = if accepted { object as u32 } else { 0 };
        let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 16]);
        call3(
            0x8025_C660,
            record.as_mut_ptr() as u32,
            source,
            index,
        );

        let mut descriptor = crate::platform::GuestLocal::at_frame(0x18, call2(0x8025_C510, record.as_mut_ptr() as u32, 0));
        let _ = call2(0x8023_D120, (descriptor.as_mut_ptr() as *mut u32) as u32, 0xFFFF_FFFF);
        let _ = call2(W144_FN_8023D170, (descriptor.as_mut_ptr() as *mut u32) as u32, 0xFFFF_FFFF);

        let mut value = crate::platform::GuestLocal::at_frame(0x14, call2(
            0x8023_B860,
            (iterator.as_mut_ptr() as *mut u32) as u32,
            index,
        )
        .wrapping_add(0x3F0));
        let mut tag = crate::platform::GuestLocal::<u32>::at_frame(0x10, 0xFFFF_FFFF);
        let _ = call3(
            W144_FN_8023DC10,
            (value.as_mut_ptr() as *mut u32) as u32,
            0,
            (tag.as_mut_ptr() as *mut u32) as u32,
        );

        index = index.wrapping_add(1);
    }
}


/// Registers the two `daEnRailPolyChild_c` states.
///
/// States, in link order: `Wait` and `Move`. Both share vtable `0x80B61718`
/// and callback `0x80AECF00`.
///
/// # Original
/// - Ghidra: `FUN_80aecd40` at `0x80AECD40` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aecd40_FUN_80aecd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - both `daEnRailPolyChild_c::StateID_*` strings appear verbatim.
pub unsafe fn register_rail_poly_child_states() {
    register_state(
        crate::platform::rel(0x80B7_75C0),
        crate::platform::rel(0x80B7_75D0),
        crate::platform::rel(0x80B6_16C8),
        crate::platform::rel(0x80B6_1718),
        crate::platform::rel(0x80B6_1680),
        crate::platform::rel(0x80AE_CF00),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7600),
        crate::platform::rel(0x80B7_7610),
        crate::platform::rel(0x80B6_16F4),
        crate::platform::rel(0x80B6_1718),
        crate::platform::rel(0x80B6_16A4),
        crate::platform::rel(0x80AE_CF00),
        None,
    );
}

/// Allocates `0x730` bytes and runs the constructor [`da_en_rail_poly_child_c`].
///
/// # Original
/// - Ghidra: `FUN_80aeba00` at `0x80AEBA00` (48 bytes)
/// - Symbol: `daEnRailPolyChild_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeba00_FUN_80aeba00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates from the engine pool and constructs the object in place.
///
/// # Safety
/// The allocator and every address written by the constructor must be valid.
///
/// # Confidence
/// high - the size, the null guard and the constructor call are literal.
pub unsafe fn class_init_80aeba00() -> usize {
    let actor = call1(FN_801628C0, 0x730) as usize;
    if actor != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80AE_BA30u32), || da_en_rail_poly_child_c(actor));
    }
    actor // r3: the new actor (the constructor returns it), or 0
}

/// Third state destroying-destructor trampoline; byte-identical to
/// [`s_f_state_id_da_en_puku_puku_parent_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80aecce0` at `0x80AECCE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aecce0_FUN_80aecce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80aecce0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Fourth state destroying-destructor trampoline; byte-identical to
/// [`s_f_state_id_da_en_puku_puku_parent_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80aecd10` at `0x80AECD10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aecd10_FUN_80aecd10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0xc` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0xc` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_c_80aecd10(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0xc`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0xc);
}

/// Deleting destructor of the RailPolyChild `ice` class vtable.
///
/// # Original
/// - Ghidra: `FUN_80aecf00` at `0x80AECF00` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aecf00_FUN_80aecf00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: slot 0 of the vtable at `0x80B61720`; `0` is a no-op.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live RailPolyChild actor.
///
/// # Confidence
/// high - the 22 words are rank 1's body at base `0x80AECF00`; both branch
/// targets (`0x80AECF3C`) and both callees are literal.
pub unsafe fn destroy_state_id_80aecf00(this: usize, free_count: i32) -> usize {
    if this != 0 {
        call2(W138_FN_8015F800, this as u32, 0);
        if free_count > 0 {
            call1(W138_FN_802B9280, this as u32);
        }
    }
    this
}
