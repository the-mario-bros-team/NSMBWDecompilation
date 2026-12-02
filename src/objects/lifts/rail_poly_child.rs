//! `daEnRailPolyChild_c`: 20 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Constructor of the `0x730`-byte actor: installs the class vtable and builds
/// the embedded holders.
///
/// The export recovers `this` through the `0x802DCD60` prologue, so the Rust
/// takes it as an argument (the same convention as [`fn_80a77820`]).
///
/// # Original
/// - Ghidra: `FUN_80aeba30` at `0x80AEBA30` (280 bytes)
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
pub unsafe fn fn_80aeba30(actor: usize) -> usize {
    call1(FN_80094E80, actor as u32);

    platform::write_u32(actor + 0x524, crate::platform::rel(0x80B6_1530));
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x80B6_1270));
    platform::write_u32(actor + 0x528, crate::platform::rel(0x80B6_15A0));
    platform::write_u32(actor + 0x52C, crate::platform::rel(0x80B5_6E48));
    platform::write_u32(actor + 0x530, crate::platform::rel(0x80B6_15D0));
    platform::write_u32(actor + 0x534, crate::platform::rel(0x80B6_15E8));
    platform::write_u32(actor + 0x538, actor as u32);
    platform::write_u32(actor + 0x53C, 0);
    call4(
        0x8015_FC90,
        (actor + 0x540) as u32,
        (actor + 0x52C) as u32,
        (actor + 0x530) as u32,
        0x8037_7A04,
    );

    platform::write_u32(actor + 0x564, crate::platform::rel(0x80B6_15A0));
    platform::write_u32(actor + 0x528, crate::platform::rel(0x80B6_1570));
    platform::write_u32(actor + 0x568, crate::platform::rel(0x80B5_6E48));
    platform::write_u32(actor + 0x56C, crate::platform::rel(0x80B6_15D0));
    platform::write_u32(actor + 0x570, crate::platform::rel(0x80B6_15E8));
    platform::write_u32(actor + 0x574, actor as u32);
    platform::write_u32(actor + 0x578, 0);
    call4(
        0x8015_FC90,
        (actor + 0x57C) as u32,
        (actor + 0x568) as u32,
        (actor + 0x56C) as u32,
        0x8037_7A04,
    );

    platform::write_u32(actor + 0x564, crate::platform::rel(0x80B6_1570));
    platform::write_u32(actor + 0x5A0, (actor + 0x528) as u32);
    platform::write_u32(actor + 0x524, crate::platform::rel(0x80B6_14F0));
    call1(FN_80069020, (actor + 0x5A4) as u32);
    platform::write_u32(actor + 0x5C0, 0);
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
/// * `free` - non-zero to release the memory.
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
pub unsafe fn fn_80aebb90(actor: usize, free: u32) -> usize {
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
/// * `free` - non-zero to release the memory after the sub-object.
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
pub unsafe fn fn_80aebbd0(actor: usize, free: u32) -> usize {
    if actor != 0 {
        call2(0x8015_F9F0, (actor + 0x18) as u32, 0);
        if (free as i32) > 0 {
            call1(0x802B_9280, actor as u32);
        }
    }
    actor
}

/// Second destructor copy; byte-identical to [`fn_80aebbd0`].
///
/// # Original
/// - Ghidra: `FUN_80aebc30` at `0x80AEBC30` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aebc30_FUN_80aebc30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer; may be null.
/// * `free` - non-zero to release the memory after the sub-object.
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
pub unsafe fn fn_80aebc30(actor: usize, free: u32) -> usize {
    if actor != 0 {
        call2(0x8015_F9F0, (actor + 0x18) as u32, 0);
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
pub unsafe fn fn_80aec610(actor: usize) {
    platform::write_u8(actor + 0x721, 0);
    if platform::read_u8(actor + 0x720) == 0 {
        return;
    }

    let zero = read_f32(crate::platform::rel(0x80B3_11D8)); // 0.0
    platform::write_u8(actor + 0x722, 0);
    write_f32(actor + 0x70C, zero);
    platform::write_u8(actor + 0x723, 0);
    write_f32(actor + 0x710, zero);
    platform::write_u8(actor + 0x724, 0);
    write_f32(actor + 0x714, zero);
    platform::write_u8(actor + 0x725, 0);
    write_f32(actor + 0x718, zero);

    let mut child = platform::read_u32(actor + 0x610) as usize;
    while child != 0 {
        let slot = platform::read_u32(child + 4) as usize;
        if slot != 0 {
            let kind = platform::read_u8(slot + 0x38C);
            if kind == 1 || kind == 2 {
                let vtable = platform::read_u32(slot + 0x60) as usize;
                let index_ptr = call1(platform::read_u32(vtable + 0x6C) as usize, slot as u32);
                let index = platform::read_u8(index_ptr as usize) as usize;
                platform::write_u8(actor + 0x722 + index, 1);
            }
        }
        child = platform::read_u32(child + 0x6C) as usize;
    }

    for i in 0..4usize {
        if platform::read_u8(actor + 0x726 + i) != 0 && platform::read_u8(actor + 0x722 + i) == 0 {
            write_f32(
                actor + 0x70C + i * 4,
                read_f32(actor + 0x6E8),
            );
            platform::write_u8(actor + 0x721, 1);
        }
    }
    for i in 0..4usize {
        platform::write_u8(actor + 0x726 + i, platform::read_u8(actor + 0x722 + i));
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
/// [`fn_80aec850`] resolves it with `0x80162D00`.
pub unsafe fn fn_80aec7b0(actor: usize) {
    let slot = (platform::read_u32(actor + 4) >> 4) & 0xF;
    let mut record = 0usize;
    loop {
        record = call2(0x8016_2D50, 0x1E9, record as u32) as usize;
        if record == 0 {
            break;
        }
        if (platform::read_u32(record + 4) >> 4) & 0xF == slot {
            platform::write_u32(actor + 0x71C, platform::read_u32(record));
            switch_state(actor, crate::platform::rel(0x80B7_7610));
        }
    }
}

/// Recomputes the cached offset triple `+0x700..+0x708` from the live effect
/// object behind `+0x71C`.
///
/// # Original
/// - Ghidra: `FUN_80aec850` at `0x80AEC850` (116 bytes)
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
pub unsafe fn fn_80aec850(actor: usize) {
    let target = call1(0x8016_2D00, platform::read_u32(actor + 0x71C)) as usize;
    if target != 0 {
        write_f32(actor + 0x700, read_f32(actor + 0x6F4) - read_f32(target + 0x3EC));
        write_f32(actor + 0x704, read_f32(actor + 0x6F8) - read_f32(target + 0x3F0));
        write_f32(actor + 0x708, read_f32(actor + 0x6FC) - read_f32(target + 0x3F4));
    }
}

/// Applies the cached offset triple to the live effect object's position.
///
/// When the handle no longer resolves, `0x80162510(actor)` runs first (the
/// original then still reads the object, which is the "the call does not
/// return" convention). The x and y legs are `target + cache`, and the z leg
/// is the constant `-10.0` (`0x80B311C4`).
///
/// # Original
/// - Ghidra: `FUN_80aec8e0` at `0x80AEC8E0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aec8e0_FUN_80aec8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner with the cache at `+0x700..+0x708`.
///
/// # Side effects
/// Writes the target's `+0xAC..+0xB4`, or releases the owner.
///
/// # Safety
/// The resolve must succeed, or `0x80162510` must not return.
///
/// # Confidence
/// medium - every call and store is literal; the `-10.0` z leg is a raw
/// constant whose role is not explained by the export.
pub unsafe fn fn_80aec8e0(actor: usize) {
    let target = call1(0x8016_2D00, platform::read_u32(actor + 0x71C)) as usize;
    if target == 0 {
        // observed: the export reads `target + 0xAC` unconditionally after
        // this call, i.e. the release path is not expected to return.
        call1(0x8016_2510, actor as u32);
    }

    let target_x = read_f32(target + 0xAC);
    write_f32(actor + 0xB0, read_f32(target + 0xB0) + read_f32(actor + 0x704));
    write_f32(actor + 0xAC, target_x + read_f32(actor + 0x700));
    write_f32(actor + 0xB4, read_f32(crate::platform::rel(0x80B3_11C4))); // -10.0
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
/// Calls nine `main.dol` helpers and one vtable slot; the descriptors reach the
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
pub unsafe fn fn_80aec4e0(rec: usize) {
    let mut iterator = crate::platform::GuestLocal::new( call1(0x8016_8400, rec as u32));
    let mut index: u32 = 0;

    while index < call1(0x8023_B8C0, (iterator.as_mut_ptr() as *mut u32) as u32) {
        let object = platform::read_u32(rec + 4) as usize;
        let mut accepted = false;
        if object != 0 {
            // observed: the functor word is staged on the stack and the *slot*
            // address is the second argument.
            let mut functor = crate::platform::GuestLocal::new( W144_FUNCTOR_802F8FF0 as u32);
            accepted = w141_vcall1(
                object as u32,
                8,
                (functor.as_mut_ptr() as *mut u32) as u32,
            ) != 0;
        }

        // observed: a rejected object is replaced by null, not skipped.
        let source = if accepted { object as u32 } else { 0 };
        let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
        call3(
            0x8025_C660,
            record.as_mut_ptr() as u32,
            source,
            index,
        );

        let mut descriptor = crate::platform::GuestLocal::new( call2(0x8025_C510, record.as_mut_ptr() as u32, 0));
        let _ = call2(0x8023_D120, (descriptor.as_mut_ptr() as *mut u32) as u32, 0xFFFF_FFFF);
        let _ = call2(W144_FN_8023D170, (descriptor.as_mut_ptr() as *mut u32) as u32, 0xFFFF_FFFF);

        let mut value = crate::platform::GuestLocal::new( call2(
            0x8023_B860,
            (iterator.as_mut_ptr() as *mut u32) as u32,
            index,
        )
        .wrapping_add(0x3F0));
        let mut tag = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFF);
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

/// Allocates `0x730` bytes and runs the constructor [`fn_80aeba30`].
///
/// # Original
/// - Ghidra: `FUN_80aeba00` at `0x80AEBA00` (48 bytes)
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
pub unsafe fn fn_80aeba00() {
    let actor = call1(FN_801628C0, 0x730) as usize;
    if actor != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80AE_BA30u32), || fn_80aeba30(actor));
    }
}

/// Third state destroying-destructor trampoline; byte-identical to
/// [`fn_80aeb9a0`].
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
pub unsafe fn fn_80aecce0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x18);
}

/// Fourth state destroying-destructor trampoline; byte-identical to
/// [`fn_80aeb9a0`].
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
pub unsafe fn fn_80aecd10(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0xc`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0xc);
}

/// Deleting destructor of the two-member `+0x694` actor.
///
/// # Original
/// - Ghidra: `FUN_80aedac0` at `0x80AEDAC0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aedac0_FUN_80aedac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524`/`+0x544`/`+0x584` are the model, record and
///   clip holders, `+0x694` is the embedded sub-object with the `+0x6B0` and
///   `+0x6EC` members.
/// - `flag`: the deleting flag; only `flag > 0` frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases the two embedded members, the three holders, the base object, and
/// deletes the storage when `flag > 0`.
///
/// # Safety
/// A non-null `this` must be a live instance; the `addic.`/`beq` guards are
/// compile-time sub-object null tests that are never false at run time.
///
/// # Confidence
/// high - every guard and all seven calls are literal; the two consecutive
/// `beq` after the single `cmpi` are the two inlined `if (this)` copies and are
/// reproduced as the same test.
pub unsafe fn fn_80aedac0(this: usize, flag: i32) -> usize {
    if this == 0 {
        return this;
    }

    // observed: two `beq` test the same `cr0` from one `cmpi r3,0`.
    if this != 0 {
        // observed: `addic. r31,r3,0x694` / `beq` - the inlined `if (&member)`.
        if this + 0x694 != 0 {
            if this + 0x6D4 != 0 && this + 0x6EC != 0 {
                let _ = call2(W134_FN_8015F9F0, (this + 0x6EC) as u32, 0);
            }
            if this + 0x698 != 0 && this + 0x6B0 != 0 {
                let _ = call2(W134_FN_8015F9F0, (this + 0x6B0) as u32, 0);
            }
        }
        let _ = call2(W134_FN_8007F810, (this + 0x584) as u32, 0xFFFF_FFFF);
        let _ = call2(W134_FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        let _ = call2(W134_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        let _ = call2(W134_FN_80095130, this as u32, 0);
        if flag > 0 {
            let _ = call1(W134_FN_80162920, this as u32);
        }
    }
    this
}

/// Deleting destructor of the `+0x18` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80aed1b0` at `0x80AED1B0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aed1b0_FUN_80aed1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor, possibly null.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F9F0(this+0x18, 0)` then, for a positive count, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live actor with a `+0x18` sub-object.
///
/// # Confidence
/// high - the `addic.` null test, the sign test and both calls are literal.
pub unsafe fn fn_80aed1b0(this: usize, free_count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            let _ = call2(W137_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if free_count > 0 {
            let _ = call1(W137_FN_802B9280, this as u32);
        }
    }
    this
}

/// Deleting destructor of the `+0x18` sub-object, with one dead guard.
///
/// # Original
/// - Ghidra: `FUN_80aed210` at `0x80AED210` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aed210_FUN_80aed210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor, possibly null.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F9F0(this+0x18, 0)` then, for a positive count, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live actor with a `+0x18` sub-object.
///
/// # Confidence
/// high - the only difference from [`fn_80aed1b0`] is the second `beq` at
/// `0x80AED234`, which re-tests the same `CR0` and is never taken.
pub unsafe fn fn_80aed210(this: usize, free_count: i32) -> usize {
    if this != 0 {
        // observed: `0x80AED234` repeats the `0x80AED230` `beq` on the same
        // compare; the live path is identical to `fn_80aed1b0`.
        if this + 0x18 != 0 {
            let _ = call2(W137_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if free_count > 0 {
            let _ = call1(W137_FN_802B9280, this as u32);
        }
    }
    this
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
pub unsafe fn fn_80aecf00(this: usize, free_count: i32) -> usize {
    if this != 0 {
        call2(W138_FN_8015F800, this as u32, 0);
        if free_count > 0 {
            call1(W138_FN_802B9280, this as u32);
        }
    }
    this
}

// --- 136c.8 `0x80AED170` sized free helper of the `0x80AE0000` bucket --------

/// Releases one allocation when both the pointer and the count are live.
///
/// Unlike [`fn_80aba5b0`] this variant has no separate first call: a non-null
/// `state` with a positive `mode` goes straight to `0x802B9280(state)`.
///
/// # Original
/// - Ghidra: `FUN_80aed170` at `0x80AED170` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aed170_FUN_80aed170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: allocation to release; may be null.
/// - `mode`: positive values request the free.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// One allocator call.
///
/// # Safety
/// `state` must be null or a live heap block.
///
/// # Confidence
/// high - the two guards, the call and the returned register are literal.
pub unsafe fn fn_80aed170(state: u32, mode: i32) -> u32 {
    if state != 0 && mode > 0 {
        let _ = call1(FN_802B9280, state);
    }
    state
}

// --- 136c.9 `0x80AEDA60` deleting-destructor forwarder, `+0x18` -------------

/// Forwards to the deleting destructor `0x802DCBFC` with the `+0x18` adjust.
///
/// The raw stream stages `r5 = param_1`, `r3 = param_2`, leaves `r4 = param_2`
/// and sets the hidden `r12 = param_1 + 0x18`. The hidden register cannot be
/// passed by this translation, exactly like the four wave-152 forwarders.
///
/// # Original
/// - Ghidra: `FUN_80aeda60` at `0x80AEDA60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeda60_FUN_80aeda60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x18` sub-object is being released.
/// - `param_2`: forwarded destructor argument, used as both memory words.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x18` must be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x18` adjust are literal; the hidden
/// `r12` operand is modelled by `interface_call`.
pub unsafe fn fn_80aeda60(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x18);
}

// --- 136c.10 `0x80AEDA90` deleting-destructor forwarder, `+0x0C` ------------

/// Same forwarder as [`fn_80aeda60`] with the `+0x0C` sub-object adjust.
///
/// # Original
/// - Ghidra: `FUN_80aeda90` at `0x80AEDA90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeda90_FUN_80aeda90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x0C` sub-object is being released.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x0C` must be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x0C` adjust are literal; the hidden
/// `r12` operand is modelled by `interface_call`.
pub unsafe fn fn_80aeda90(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0xc);
}
