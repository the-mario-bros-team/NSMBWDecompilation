//! `daJrClownForJrCDemo_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806a2090Current};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DBaseActor, DaJrClownForJrCDemo};
use crate::game::bases::*;


/// Initialises a `0xDE8`-byte object in place and installs `0x807F22E0`.
///
/// # Original
/// `FUN_806A15F0`, `0x806a15f0`, 60 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a15f0_FUN_806a15f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`da_jr_clown_for_jr_c_demo_c_class_init`].
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls [`da_jr_clown_b_da_jr_clown_b_c`] to run the common base initialiser, then replaces the
/// vtable at `+0x60` with `0x807F22E0`.
///
/// # Safety
/// `actor` must point to a whole writable object.
///
/// # Confidence
/// high - the delegated base call and the final vtable are explicit.
pub unsafe fn da_jr_clown_for_jr_c_demo_da_jr_clown_for_jr_c_demo_c(actor: usize) -> usize {
    platform::in_frame(crate::platform::rel(0x8069_92E0u32), || da_jr_clown_b_da_jr_clown_b_c(actor));
    platform::write_u32(actor + DaJrClownForJrCDemo::OFFSET_VPTR, crate::platform::rel(0x807F_22E0));
    actor
}


/// Allocates `0xDE8` bytes and forwards to [`da_jr_clown_for_jr_c_demo_da_jr_clown_for_jr_c_demo_c`].
///
/// # Original
/// `FUN_806A15C0`, `0x806a15c0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a15c0_FUN_806a15c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails. The C prototype is
/// `void`; the pointer is returned for the factory chain.
///
/// # Side effects
/// Calls [`da_jr_clown_for_jr_c_demo_da_jr_clown_for_jr_c_demo_c`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`da_jr_clown_for_jr_c_demo_da_jr_clown_for_jr_c_demo_c`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the forwarded call are explicit.
pub unsafe fn da_jr_clown_for_jr_c_demo_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0xDE8) as usize;
    if actor != 0 {
        platform::in_frame(crate::platform::rel(0x806A_15F0u32), || da_jr_clown_for_jr_c_demo_da_jr_clown_for_jr_c_demo_c(actor));
    }
    actor
}

/// Spawns the `Wm_en_landsmoke` burst at the actor position.
///
/// The stack block holds the position triple in the upper three slots and the
/// same constant word three times in the lower three. The first call receives
/// `+0xAC` and the second slot of that block; the effect call receives the first
/// slot and the lower block.
///
/// # Original
/// - Ghidra: `FUN_806a1850` at `0x806A1850` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a1850_FUN_806a1850.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC..+0xB4`, character byte `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800757B0` and `0x8016C890`; the second spawns the
/// `Wm_en_landsmoke` effect.
///
/// # Safety
/// `actor` must be live and `+0x38F` a valid character index for
/// `0x800757B0`.
///
/// # Confidence
/// medium - the writes, the effect name `0x807F22B0` and the five call
/// arguments are literal; the two vector arguments start at different stack
/// slots in the export, which is kept as printed, and `0x800757B0`'s second
/// argument role stays `// unknown:`.
pub unsafe fn spawn_landsmoke_burst_806a1850(actor: usize) {
    // observed: six adjacent stack slots, indexed 0 = lowest address.
    let mut block = crate::platform::GuestLocal::new( [0u32; 6]);
    block[5] = DBaseActor::at(actor).pos().z().to_bits();
    block[4] = DBaseActor::at(actor).pos().y().to_bits();
    block[3] = DBaseActor::at(actor).pos().x().to_bits();
    block[0] = platform::read_u32(crate::platform::rel(0x807C_A290));
    block[1] = platform::read_u32(crate::platform::rel(0x807C_A290));
    block[2] = platform::read_u32(crate::platform::rel(0x807C_A290));

    abi_call5!(
        0x8007_57B0,
        actor + DBaseActor::OFFSET_POS,
        block.as_mut_ptr().add(4) as u32,
        DActor::at(actor).layer() as u32,
        1,
        0xFFFF_FFFF
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_22B0u32), // "Wm_en_landsmoke"
        0,
        block.as_mut_ptr().add(3) as u32,
        0,
        block.as_mut_ptr() as u32
    );
}

/// Destroys one registered `0xDE8`-class state object.
///
/// # Original
/// - Ghidra: `FUN_806a1f40` at `0x806A1F40` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a1f40_FUN_806a1f40.c`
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
/// high - the guard, both calls and the returned pointer are literal.
pub unsafe fn destroy_state_object_806a1f40(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the class-name record `0x8082B52C`.
///
/// # Original
/// - Ghidra: `FUN_806a1fa0` at `0x806A1FA0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a1fa0_FUN_806a1fa0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The address `0x8082B52C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned record must be treated as read-only by the registry.
///
/// # Confidence
/// high - the body is a single address return.
pub unsafe fn get_static_8082b52c_806a1fa0() -> u32 {
    crate::platform::rel(0x8082_B52C)
}

/// Walks at most five `+0x30` child links and returns the last node that failed
/// the child probe.
///
/// Second instantiation of the walk written as [`find_ancestor_with_child_806a13c0`]; the body, the
/// five-level unrolling and the recursive tail are identical.
///
/// # Original
/// - Ghidra: `FUN_806a2090` at `0x806A2090` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2090_FUN_806a2090.c`
///
/// # Arguments
/// * `node` - head of the `+0x30` chain.
///
/// # Returns
/// The parent of the child whose `+0xC` probe answered non-zero.
///
/// # Side effects
/// Five or more virtual calls; no stores.
///
/// # Safety
/// Every node must be a live object whose first word is a valid vtable.
///
/// # Confidence
/// medium - same reason as [`find_ancestor_with_child_806a13c0`]: the receiver of the `+0xC` call is
/// dropped by the export and the probe's meaning is unknown.
pub unsafe fn find_ancestor_with_child_806a2090(node: usize) -> usize {
    let mut current = node;
    let mut level = 0;
    while level < 5 {
        let child = Rec806a2090Current::at(current).unk_30() as usize;
        if abi_call1!(object_method(child, 0x0C), child) != 0 {
            return current;
        }
        current = Rec806a2090Current::at(current).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x806A_2090u32), || find_ancestor_with_child_806a2090(current))
}

/// Compares the object's name with `name` after trimming both at the first `:`.
///
/// Second instantiation of the compare written as [`compare_name_suffix_806a14a0`].
///
/// # Original
/// - Ghidra: `FUN_806a2170` at `0x806A2170` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2170_FUN_806a2170.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the vtable slot must return a C string.
///
/// # Confidence
/// medium - both library helpers are identified only by argument shape and the
/// export keeps `strchr + 1` even when `strchr` returned null.
pub unsafe fn compare_name_suffix_806a2170(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806a2230` at `0x806A2230` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2230_FUN_806a2230.c`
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
/// - Ghidra: `FUN_806a2230` at `0x806A2230` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2230_FUN_806a2230.c`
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
pub unsafe fn call_interface_slot_18_806a2230(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a2260` at `0x806A2260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2260_FUN_806a2260.c`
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
/// - Ghidra: `FUN_806a2260` at `0x806A2260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2260_FUN_806a2260.c`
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
pub unsafe fn call_interface_slot_24_806a2260(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
