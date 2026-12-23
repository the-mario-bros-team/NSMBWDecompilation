//! `daKanbanArrow_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates `0x470` bytes and constructs an actor with an accessor, a model
/// holder and one transform block.
///
/// # Original
/// `FUN_806AF1B0`, `0x806af1b0`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/806af1b0_FUN_806af1b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, writes the vtable `0x807F4900` at
/// `+0x60`, initialises the accessor `+0x3D0`, clears `+0x3EC`, builds the
/// model holder `+0x3F0`, and creates the transform `+0x430` with vtable
/// `0x807E3E98`.
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - every call and field offset is explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_806af1b0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x470) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_4900));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        abi_call1!(0x8016_8D10, actor + 0x430);
        platform::write_u32(actor + 0x430, crate::platform::rel(0x807E_3E98));
    }
    actor
}

/// Loads the `kanban_yajirushi` BRRES, binds its model and creates a clip.
///
/// # Original
/// `FUN_806AF450`, `0x806af450`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/806af450_FUN_806af450.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; accessor `+0x3D0`, model `+0x3F0`, clip `+0x430`,
///   speed `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_kanban_yajirushi_807f48e8` from
/// `s_g3d_kanban_yajirushi_brres_807f48cc`, stores the container at `+0x3EC`,
/// binds the model with priority `0x20`, creates the clip at `+0x430` from the
/// same pane, applies the default frame through `0x80169F80`, applies the
/// speed at `+0x468` through `0x80168FE0`, and releases the accessor.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager must be
/// initialised.
///
/// # Confidence
/// high - both strings, the pane, the clip geometry and the frame constant
/// are explicit.
pub unsafe fn fn_806af450(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_48E8u32),
        crate::platform::rel(0x807F_48CCu32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_48E8u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let animation = abi_call2!(0x8023_A0B0, actor + 0x3EC, crate::platform::rel(0x807F_48E8u32));
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [animation]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x430,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + 0x3D0,
        0
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [animation]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x430,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_A63C)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );
    // unknown: 0x80168FE0 applies the clip speed stored at +0x468.
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(actor + 0x468),
        (actor + 0x430) as u32,
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Destroys the registered `daKanbanArrow_c::StateID_Wait` state object of
/// vtable `0x807F4A44`.
///
/// # Original
/// - Ghidra: `FUN_806af740` at `0x806AF740` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806af740_FUN_806af740.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B_9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - the guard, teardown and free test are literal. The class and state
/// come from the single `daKanbanArrow_c::StateID_Wait` string at `0x807F4A1C`,
/// which is the only name emitted for this vtable block.
pub unsafe fn fn_806af740(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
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
/// - Ghidra: `FUN_806af860` at `0x806AF860` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af860_FUN_806af860.c`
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
/// - Ghidra: `FUN_806af860` at `0x806AF860` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af860_FUN_806af860.c`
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
pub unsafe fn fn_806af860(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806af890` at `0x806AF890` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af890_FUN_806af890.c`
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
/// - Ghidra: `FUN_806af890` at `0x806AF890` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af890_FUN_806af890.c`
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
pub unsafe fn fn_806af890(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
