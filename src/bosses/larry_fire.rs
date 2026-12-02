//! `daLarryFire_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Resets the Larry actor's collision block and queues sound `0x51D`.
///
/// # Original
/// `FUN_806C2530`, `0x806C2530`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c2530_FUN_806c2530.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; vtable `+0x60`, collision sphere `+0x148`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x148`, resets `+0x148` through `0x8008C330`, writes `0x10`
/// at `+0x480`, and queues sound `0x51D` at the actor position.
///
/// # Safety
/// `actor` must be live and the vtable valid.
///
/// # Confidence
/// high - every call and the two stores are explicit.
pub unsafe fn fn_806c2530(actor: usize) {
    vmethod0(actor, 0x148);
    abi_call1!(0x8008_C330, actor + 0x148);
    platform::write_u32(actor + 0x480, 0x10);

    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51D,
        position.as_mut_ptr() as u32,
        0
    );
}


/// Walks up to five `+0x30` links and returns the first object that answers.
///
/// Each step probes `*(u32*)(node+0x30)` through virtual `+0xC`; a non-zero
/// answer returns the parent `node`. After five failures the last object is
/// probed again by a tail recursion.
///
/// # Original
/// - Ghidra: `FUN_806c2e10` at `0x806C2E10` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2e10_FUN_806c2e10.c`
///
/// # Arguments
/// * `this` - first node of the `+0x30` chain.
///
/// # Returns
/// The node whose `+0x30` object answered non-zero, else the recursion result.
///
/// # Side effects
/// Up to five virtual `+0xC` calls per level.
///
/// # Safety
/// Every `+0x30` pointer must be null or a live object with a vtable.
///
/// # Confidence
/// high - the five unrolled probes and the tail recursion are literal; only
/// the slot's meaning is unknown.
pub unsafe fn fn_806c2e10(this: usize) -> usize {
    let mut node = this;
    let mut probe = 0usize;
    while probe < 5 {
        let object = platform::read_u32(node + 0x30) as usize;
        let vtable = platform::read_u32(object) as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if abi_call1!(method, object) != 0 {
            return node;
        }
        node = object;
        probe += 1;
    }
    platform::in_frame(crate::platform::rel(0x806C_2E10u32), || fn_806c2e10(node))
}

/// Compares the actor's name with `name` after the last `:` in both.
///
/// Strips the prefix before the first `:` from `name` (when present), asks
/// virtual `+0x20` for the actor's own name, strips its prefix the same way
/// (without the null guard, exactly as shipped) and returns `1` when the two
/// tails compare equal.
///
/// # Original
/// - Ghidra: `FUN_806c2ef0` at `0x806C2EF0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2ef0_FUN_806c2ef0.c`
///
/// # Arguments
/// * `this` - object with a name getter at virtual `+0x20`.
/// * `name` - candidate C string.
///
/// # Returns
/// `1` when the tails match, else `0`.
///
/// # Side effects
/// One virtual call plus the string scans.
///
/// # Safety
/// `this` must hold a valid vtable and both strings must be NUL-terminated.
///
/// # Confidence
/// medium - every call target and offset is literal; the identities
/// `0x802E1C40`/`0x802E1AB4` (string scan / compare) are inferred from the
/// `0x3A` separator argument.
pub unsafe fn fn_806c2ef0(this: usize, name: usize) -> u32 {
    let mut wanted = name;
    let colon = abi_call2!(0x802E_1C40, name, 0x3Au32);
    if colon != 0 {
        wanted = colon as usize + 1;
    }

    let vtable = platform::read_u32(this) as usize;
    let method = platform::read_u32(vtable + 0x20) as usize;
    let own = abi_call1!(method, this) as usize;
    // observed: the second scan has no null guard; a null result becomes `1`.
    let colon = abi_call2!(0x802E_1C40, own, 0x3Au32) as usize;
    let equal = abi_call2!(0x802E_1AB4, colon + 1, wanted);
    if equal == 0 {
        1
    } else {
        0
    }
}

/// Releases the object itself through `0x8015F800` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806c2cd0` at `0x806C2CD0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2cd0_FUN_806c2cd0.c`
///
/// # Arguments
/// * `state` - object to release, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, the heap free
/// `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object accepted by `0x8015F800`.
///
/// # Confidence
/// high - both guarded calls are literal; `0x8015F800` is named by address.
pub unsafe fn fn_806c2cd0(state: usize, free: i32) -> usize {
    if state != 0 {
        // observed: a second `beq` on the same `cr0` at `0x806C2CF4`.
        if state != 0 {
            abi_call2!(0x8015_F800, state, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c2fb0` at `0x806C2FB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fb0_FUN_806c2fb0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c2fb0` at `0x806C2FB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fb0_FUN_806c2fb0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806c2fb0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c2fe0` at `0x806C2FE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fe0_FUN_806c2fe0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c2fe0` at `0x806C2FE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fe0_FUN_806c2fe0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806c2fe0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
