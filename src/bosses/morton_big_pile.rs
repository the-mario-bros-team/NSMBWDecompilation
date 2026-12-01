//! `daEnMortonBigPile_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Removes both collision areas and clears the `+0x10C` scalar.
///
/// # Original
/// - Ghidra: `FUN_80a18e30` at `0x80A18E30` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18e30_FUN_80a18e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x148` and `+0x5F0` are the two registered collision
///   areas, `+0x10C` the scalar that is reset.
///
/// # Side effects
/// Unregisters both areas and writes `0x80B2B498` (`u32 0`) to `+0x10C`.
///
/// # Safety
/// Both collision areas must currently be registered.
///
/// # Confidence
/// high - both calls and the single word store are literal.
pub unsafe fn fn_80a18e30(this: usize) {
    call1(W132_FN_8008C380, (this + 0x148) as u32);
    call1(W132_FN_8008C380, (this + 0x5F0) as u32);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W133_DAT_80B2B498))));
}


/// First state normaliser of the `0x730`-byte skeleton.
///
/// Runs the engine name callback `0x8015F800` on the descriptor and, for a
/// positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a194b0` at `0x80A194B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a194b0_FUN_80a194b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn fn_80a194b0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`fn_80a194b0`].
///
/// # Original
/// - Ghidra: `FUN_80a19510` at `0x80A19510` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19510_FUN_80a19510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same two calls as [`fn_80a194b0`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80a194b0`].
pub unsafe fn fn_80a19510(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`fn_80a15a20`].
///
/// # Original
/// - Ghidra: `FUN_80a19650` at `0x80A19650` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19650_FUN_80a19650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80a19650(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this object's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a19730` at `0x80A19730` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19730_FUN_80a19730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export adds one
/// to the `strrchr` result without checking it.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established
/// `strrchr`/`strcmp` pair, exactly as recorded for [`fn_80a15b00`].
pub unsafe fn fn_80a19730(name_object: usize, other: u32) -> bool {
    let mut tail = other;
    let colon = call2(FN_802E1C40, other, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

// --- 133b.4 `0x80A197F0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a197f0` at `0x80A197F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a197f0_FUN_80a197f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a197f0(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x18);
}

// --- 133b.5 `0x80A19820` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a19820` at `0x80A19820` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19820_FUN_80a19820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a19820(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x24);
}
