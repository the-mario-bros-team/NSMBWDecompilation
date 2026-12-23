//! `daWireCircle_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DaWireCircle};
use crate::game::bases::*;


/// Constructs a `daWaterAllRail_c` actor (`0x518` bytes).
///
/// Runs the base constructor `0x80066FC0`, installs the class vtable
/// `0x808134F0` at `+0x60`, and initialises the `0x80069020` sub-object at
/// `+0x3D0` plus the motion holder at `+0x3F0` and the `0x8007F7A0` object at
/// `+0x430`.
///
/// # Original
/// `FUN_80754E30`, `0x80754E30`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/80754e30_FUN_80754e30.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls the base and sub-object constructors.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daWaterAllRail_c` state table.
pub unsafe fn da_wire_circle_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x518) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_34F0));
        abi_call1!(0x8006_9020, actor + DaWireCircle::OFFSET_UNK_3D0);
        DaWireCircle::at(actor as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaWireCircle::OFFSET_UNK_3F0);
        abi_call1!(0x8007_F7A0, actor + DaWireCircle::OFFSET_UNK_430);
    }
    actor
}

/// Registers the single `daWireCircle_c` state.
///
/// The state is `StateID_Move...`; the descriptor is `0x80832110`, the nine
/// parameter words start at `0x808135D0`, and the state vtable is
/// `0x80813614`.
///
/// # Original
/// `FUN_80755290`, `0x80755290`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755290_FUN_80755290.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one state descriptor and links its node at `0x80832100`.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - the name, descriptor, parameter block and vtable are explicit.
pub unsafe fn da_wire_circle_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_2110),
        crate::platform::rel(0x8081_35F4),
        crate::platform::rel(0x8081_3614),
        crate::platform::rel(0x8081_35D0),
        crate::platform::rel(0x8075_53A0),
        crate::platform::rel(0x8083_2100),
    );
}

/// Destroys one registered `daWireCircle_c` state object.
///
/// # Original
/// `FUN_807553A0`, `0x807553A0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807553a0_FUN_807553a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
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
pub unsafe fn da_wire_circle_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Loads `g3d/kanaami_enkei.brres` and binds the `kanaami_enkei` pane.
///
/// # Original
/// `FUN_807550E0`, `0x807550E0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/807550e0_FUN_807550e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x518`-byte wire-fence actor from [`da_wire_circle_c_class_init`];
///   interface `+0x3D0`, resource `+0x3EC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens accessor `+0x3D0` at priority `0x20`, loads the BRRES, binds the
/// `kanaami_enkei` pane at priority `0x20`, finalises the model and closes the
/// accessor. The fence role is `// inferred:` from the resource name.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - every call, offset, string address and priority is explicit.
pub unsafe fn wire_circle_load_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaWireCircle::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_34E0u32),
        crate::platform::rel(0x8081_34C8u32)
    );
    DaWireCircle::at(actor).set_unk_3ec(resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaWireCircle::OFFSET_UNK_3EC, crate::platform::rel(0x8081_34E0u32))]);
    abi_call6!(
        0x8016_9D90,
        actor + DaWireCircle::OFFSET_UNK_3F0,
        binding.as_mut_ptr() as u32,
        actor + DaWireCircle::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaWireCircle::OFFSET_UNK_3F0);
    abi_call1!(0x8006_90E0, actor + DaWireCircle::OFFSET_UNK_3D0);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807554c0` at `0x807554C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807554c0_FUN_807554c0.c`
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
/// - Ghidra: `FUN_807554c0` at `0x807554C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807554c0_FUN_807554c0.c`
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
pub unsafe fn call_interface_slot_18_807554c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807554f0` at `0x807554F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807554f0_FUN_807554f0.c`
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
/// - Ghidra: `FUN_807554f0` at `0x807554F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807554f0_FUN_807554f0.c`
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
pub unsafe fn call_interface_slot_24_807554f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
