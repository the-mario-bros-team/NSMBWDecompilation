//! `daBossKameckDemo_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8065b320Current};
use crate::game::layouts::{DaBossKameckDemo};
use crate::game::bases::*;


/// Allocates `1000` bytes and installs the class vtable with its `+0x3D8` byte.
///
/// # Original
/// - Ghidra: `FUN_8065a870` at `0x8065A870` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a870_FUN_8065a870.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates heap memory, runs the base constructor `0x80066FC0`, writes the
/// class vtable `0x807E69C0` at `+0x60` and zero at `+0x3D8`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the size, vtable and field store are explicit; only the class name is
/// `// unknown:`.
pub unsafe fn da_boss_kameck_demo_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 1000) as usize;
    if object != 0 {
        // observed: `func_0x80066fc0()` prints no argument; the sibling
        // constructors pass the new object as `this`.
        abi_call1!(0x8006_6FC0, object);
        DaBossKameckDemo::at(object).set_unk_3d8(0);
        platform::write_u32(object + DaBossKameckDemo::OFFSET_VPTR, crate::platform::rel(0x807E_69C0));
    }
    object
}

/// Releases one heap object through the two-step base destructor.
///
/// # Original
/// - Ghidra: `FUN_8065b160` at `0x8065B160` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b160_FUN_8065b160.c`
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live `+0x30`-chain node.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn release_heap_object_8065b160(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Releases one heap object through the two-step base destructor.
///
/// # Original
/// - Ghidra: `FUN_8065b1c0` at `0x8065B1C0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b1c0_FUN_8065b1c0.c`
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live `+0x30`-chain node.
///
/// # Confidence
/// high - the guard and both calls are literal; only the eight bytes of
/// alignment padding separate it from [`release_heap_object_8065b160`].
pub unsafe fn release_heap_object_8065b1c0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Returns the constant analysis address `0x80352730`.
///
/// # Original
/// - Ghidra: `FUN_8065b220` at `0x8065B220` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b220_FUN_8065b220.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80352730`, the vtable/registration pointer published by this stub.
///
/// # Side effects
/// None.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the body is the literal `return 0x80352730`.
pub unsafe fn return_data_80352730_8065b220() -> u32 {
    0x8035_2730
}

/// Returns the constant analysis address `0x803526B0`.
///
/// # Original
/// - Ghidra: `FUN_8065b230` at `0x8065B230` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b230_FUN_8065b230.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x803526B0`, the sibling of [`return_data_80352730_8065b220`]'s pointer.
///
/// # Side effects
/// None.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the body is the literal `return 0x803526b0`.
pub unsafe fn return_data_803526b0_8065b230() -> u32 {
    0x8035_26B0
}

/// Walks the `+0x30` child chain until a child's class slot `+0x0C` reports
/// non-zero, returning the parent of that child.
///
/// # Original
/// - Ghidra: `FUN_8065b320` at `0x8065B320` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b320_FUN_8065b320.c`
///
/// # Arguments
/// * `object` - first chain node; every node stores the next one at `+0x30`.
///
/// # Returns
/// The node whose child answered non-zero, or the last node when the chain ends
/// with zero answers.
///
/// # Side effects
/// One virtual call per visited node; no writes.
///
/// # Safety
/// Every visited `+0x30` pointer must address a live object whose first word is
/// a vtable with a function at `+0x0C`.
///
/// # Confidence
/// medium - the C unrolls five probes and then recurses, which the body folds
/// into one loop; the probe slot and the field offset are literal, the meaning of
/// the answer is `// unknown:`.
pub unsafe fn find_ancestor_with_child_8065b320(object: usize) -> usize {
    let mut current = object;
    loop {
        let child = Rec8065b320Current::at(current).unk_30() as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = Rec8065b320Current::at(current).unk_30() as usize;
    }
}

/// Compares the part of `name` after its first colon with the object's own
/// class name after its first colon.
///
/// # Original
/// - Ghidra: `FUN_8065b400` at `0x8065B400` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b400_FUN_8065b400.c`
///
/// # Arguments
/// * `object` - object; class slot `+0x20` returns its name string.
/// * `name` - candidate name string.
///
/// # Returns
/// `true` when both colon-trimmed strings are equal.
///
/// # Side effects
/// One virtual call and two `0x802E1C40` scans plus one `0x802E1AB4` compare.
///
/// # Safety
/// Both strings must be readable NUL-terminated C strings.
///
/// # Confidence
/// medium - the C calls three unprototyped helpers; `0x802E1C40` with `':'` and
/// `0x802E1AB4` are `// inferred:` from their argument shapes (`strchr` and
/// `strcmp`). A missing colon makes the C compare from `1`, which is preserved.
pub unsafe fn compare_name_suffix_8065b400(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let colon = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if colon != 0 {
        wanted = colon + 1;
    }

    let own = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_colon + 1, wanted) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8065b4c0` at `0x8065B4C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b4c0_FUN_8065b4c0.c`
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
/// - Ghidra: `FUN_8065b4c0` at `0x8065B4C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b4c0_FUN_8065b4c0.c`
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
pub unsafe fn call_interface_slot_18_8065b4c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8065b4f0` at `0x8065B4F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b4f0_FUN_8065b4f0.c`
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
/// - Ghidra: `FUN_8065b4f0` at `0x8065B4F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b4f0_FUN_8065b4f0.c`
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
pub unsafe fn call_interface_slot_24_8065b4f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
