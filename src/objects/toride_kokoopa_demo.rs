//! `daTorideKokoopaDemo_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Constructs a `daTorchiLight_c` actor (`0x3F0` bytes).
///
/// Installs class vtable `0x808104B4` at `+0x60`, clears the word at
/// `+0x3D8`, and calls the base constructor `0x80066FC0`.
///
/// # Original
/// `FUN_80743F50`, `0x80743F50`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/80743f50_FUN_80743f50.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls the base constructor `0x80066FC0` (Ghidra drops
/// its `this` argument).
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daTorchiLight_c` state table.
pub unsafe fn fn_80743f50() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3F0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x3D8, 0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8081_04B4));
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80744ab0` at `0x80744AB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744ab0_FUN_80744ab0.c`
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
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole body;
/// the callee is the shipped `0x802DCBFC` dispatcher.

pub unsafe fn fn_80744010(actor: usize) -> i32 {
    // observed: the seven halfwords are stored at `r1+8` and `lhax` reads
    // `r1 + 8 + index * 2` with no bounds check.
    let table = crate::platform::GuestLocal::at_frame(8, [0x11u16, 0x2D, 0x2D, 0x2D, 0x2D, 0x28, 0x2D]);
    let index = platform::read_u32(actor + 0x3E0);
    platform::read_u16((table.as_ptr() as u32).wrapping_add(index << 1) as usize) as i16 as i32
}

/// Destroys one registered state object owned by the chikuwa-block actor.
///
/// # Original
/// - Ghidra: `FUN_80744750` at `0x80744750` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744750_FUN_80744750.c`
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn fn_80744750(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys a second registered state object of the same actor family.
///
/// # Original
/// - Ghidra: `FUN_807447b0` at `0x807447B0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807447b0_FUN_807447b0.c`
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`fn_80744750`].
pub unsafe fn fn_807447b0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the shared class descriptor `0x80352730`.
///
/// # Original
/// - Ghidra: `FUN_80744810` at `0x80744810` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744810_FUN_80744810.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The `main.dol` address `0x80352730`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80744810() -> u32 {
    0x8035_2730
}

/// Returns the shared class descriptor `0x803526B0`.
///
/// # Original
/// - Ghidra: `FUN_80744820` at `0x80744820` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744820_FUN_80744820.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The `main.dol` address `0x803526B0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80744820() -> u32 {
    0x8035_26B0
}

/// Walks up to five `+0x30` parent links and returns the first unowned node.
///
/// Each step asks the child's vtable slot `+0x0C` whether it is still in use;
/// while the answer is 0 the walk continues to the next parent. After five
/// steps the walk recurses on the next parent instead of continuing in-line.
///
/// # Original
/// - Ghidra: `FUN_80744910` at `0x80744910` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744910_FUN_80744910.c`
///
/// # Arguments
/// * `object` - start node; parent link at `+0x30`.
///
/// # Returns
/// The highest node whose child probe succeeded, otherwise the recursive
/// result.
///
/// # Side effects
/// Up to five virtual calls.
///
/// # Safety
/// Every node in the chain must be live and expose a vtable at `+0x30`.
///
/// # Confidence
/// medium - the chain walk is literal; Ghidra lost the argument list of the
/// virtual call, so the receiver (`probe`) is inferred from the vtable load.
pub unsafe fn fn_80744910(mut object: usize) -> usize {
    for _ in 0..5 {
        let probe = platform::read_u32(object + 0x30) as usize;
        let vtable = platform::read_u32(probe) as usize;
        let method = platform::read_u32(vtable + 0x0C) as usize;
        if abi_call1!(method, probe) != 0 {
            return object;
        }
        object = probe;
    }
    // observed 0x807449C4: the recursed pointer is the final `object` itself.
    crate::platform::in_frame(crate::platform::rel(0x8074_4910u32), || fn_80744910(object))
}

/// Compares the part of `name` after the first `:` with the actor's own name.
///
/// `0x802E1C40` is `strchr` and `0x802E1AB4` is `strcmp` by their argument
/// shapes. The actor's name comes from the vtable slot `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_807449f0` at `0x807449F0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807449f0_FUN_807449f0.c`
///
/// # Arguments
/// * `object` - object whose vtable provides the name through slot `+0x20`.
/// * `name` - NUL-terminated string to compare.
///
/// # Returns
/// `true` when both strings match after the first `:` of each.
///
/// # Side effects
/// Two string scans and one virtual call.
///
/// # Safety
/// Both strings must be NUL-terminated; `object` must have a live vtable.
///
/// # Confidence
/// medium - the helper identities are inferred from the argument order, the
/// rest of the body is literal.
pub unsafe fn fn_807449f0(object: usize, name: usize) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };

    let vtable = platform::read_u32(object) as usize;
    let own_name = abi_call1!(platform::read_u32(vtable + 0x20) as usize, object) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80744ab0` at `0x80744AB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744ab0_FUN_80744ab0.c`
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
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole body;
/// the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80744ab0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Dispatches the interface embedded at `interface + 0x24` for `object`.
///
/// # Original
/// - Ghidra: `FUN_80744AE0` at `0x80744AE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744ae0_FUN_80744ae0.c`
///
/// # Arguments
/// * `interface` - object carrying the `{self_adjust, index, table}` descriptor
///   at `+0x24`.
/// * `object` - receiver forwarded to the dispatched method in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once; names above [`fn_80744ae0`] show the
/// same thunk shape dispatching in-place construction/destruction requests.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and the receiver's vtable
/// chain must be valid.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` / `bl 0x802DCBFC` is the
/// whole body; the `ori r0,r0,0` after the call is a scheduling nop.
pub unsafe fn fn_80744ae0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
