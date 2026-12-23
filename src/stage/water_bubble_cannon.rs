//! `daWaterBubbleCannon_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorStageFieldsS, DActorState, DBaseActor, DaWaterBubbleCannon, FBase, FBaseStageFieldsS, SFStateMgrRef};
use crate::game::bases::*;


/// Spawns the paired actor when the watched actor is in state `1`.
///
/// # Original
/// `FUN_80750F20`, `0x80750F20`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80750f20_FUN_80750f20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x528`-byte object; watched handle `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the handle with `0x80162D00`; when the target's state byte
/// `+0x3DC` is `1`, calls [`water_bubble_cannon_spawn_actor`] to spawn type `0x17B`.
///
/// # Safety
/// `actor` must be live; `+0x520` must be `0` or a valid actor handle.
///
/// # Confidence
/// high - the null guard, resolve call and state comparison are explicit.
pub unsafe fn da_water_bubble_cannon_execute_state_parent_move(actor: usize) {
    let handle = DaWaterBubbleCannon::at(actor).unk_520();
    if handle != 0 {
        let target = abi_call1!(0x8016_2D00, handle) as usize;
        if target != 0 && DActorStageFieldsS::at(target).unk_3dc() == 1 {
            crate::platform::in_frame(crate::platform::rel(0x8075_0DB0u32), || water_bubble_cannon_spawn_actor(actor));
        }
    }
}

/// Re-acquires the matching peer actor and switches to the follow state.
///
/// # Original
/// - Ghidra: `FUN_80750EA0` at `0x80750EA0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750ea0_FUN_80750ea0.c`
///
/// # Arguments
/// * `actor` - the `0x528`-byte actor; handle `+0x518`, slot `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`water_bubble_cannon_find_matching_actor`] to find the partner, stores it with
/// [`water_bubble_cannon_store_handle`] and triggers interface event `0x80831D90`.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` valid.
///
/// # Confidence
/// high - the guard, the two local calls and the event address are literal;
/// `// observed:` the export drops the `this` argument of `FUN_80750E20`, which
/// is restored here from the still-live register.
pub unsafe fn da_water_bubble_cannon_execute_state_search_id(actor: usize) {
    let partner = crate::platform::in_frame(crate::platform::rel(0x8075_0E20u32), || water_bubble_cannon_find_matching_actor(actor));
    if partner != 0 {
        water_bubble_cannon_store_handle(actor, partner);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1D90));
    }
}


// ---------------------------------------------------------------------------
// Wave 7: water actors (0x80751060..0x80756700)
//
// Ten stage-actor classes, each covered as a complete lifecycle triple: the
// `StateID` registration table, the state destructor passed to
// `push_registry_node_80600160`, and the constructor identified by the vtable it installs.
// The class names come from the `s_<Class>_c__StateID_*` strings in the table
// functions; the constructors have no string of their own, so their class
// attribution is `// inferred:` from the shared vtable.
// ---------------------------------------------------------------------------

/// Registers the three `daWaterBubbleCannon_c` states.
///
/// The three descriptors at `0x80831D50..0x80831DD0` (stride `0x40`, link node
/// at `descriptor - 0x10`) receive nine parameters each from the `0x808128F0`
/// block, the shared state vtable `0x808129D8`, and the state destructor
/// `0x807512E0`. The state names start `StateID_S`, `StateID_P` and
/// `StateID_M`.
///
/// # Original
/// `FUN_80751060`, `0x80751060`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/80751060_FUN_80751060.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds three state-name objects with `0x8015F7C0` and links them through
/// [`push_registry_node_80600160`]. The `0x802DCD74`/`0x802DCDC0` wrapper is a compiler
/// register save/restore thunk and has no Rust-visible effect.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor, vtable, parameter block and node address is
/// explicit in the C.
pub unsafe fn da_water_bubble_cannon_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_1D50),
        crate::platform::rel(0x8081_2960),
        crate::platform::rel(0x8081_29D8),
        crate::platform::rel(0x8081_28F0),
        crate::platform::rel(0x8075_12E0),
        crate::platform::rel(0x8083_1D40),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1D90),
        crate::platform::rel(0x8081_2988),
        crate::platform::rel(0x8081_29D8),
        crate::platform::rel(0x8081_2914),
        crate::platform::rel(0x8075_12E0),
        crate::platform::rel(0x8083_1D80),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1DD0),
        crate::platform::rel(0x8081_29B4),
        crate::platform::rel(0x8081_29D8),
        crate::platform::rel(0x8081_2938),
        crate::platform::rel(0x8075_12E0),
        crate::platform::rel(0x8083_1DC0),
    );
}

/// Destroys one registered `daWaterBubbleCannon_c` state object.
///
/// # Original
/// `FUN_807512E0`, `0x807512E0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807512e0_FUN_807512e0.c`.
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
pub unsafe fn da_water_bubble_cannon_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}


// ---------------------------------------------------------------------------
// Wave 32 - cannon-like actor tail, water-float constructor/loader and the
// `kanaami*` / `remo_kanaami` wire-fence actors (0x80750BF0..0x80757220)
// ---------------------------------------------------------------------------

/// Allocates and constructs the `0x528`-byte actor with vtable `0x80812810`.
///
/// The object has an interface at `+0x3D0`, a model holder at `+0x3F0` and a
/// clip block at `+0x430`. Its role is `// inferred:` from the adjacent
/// spawn/find helpers in the same `0x80750xxx` window; the class has no string.
///
/// # Original
/// `FUN_80750BF0`, `0x80750BF0`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/80750bf0_FUN_80750bf0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` returns `0`.
///
/// # Side effects
/// Runs the shared base constructor `0x80066FC0`, installs vtable
/// `0x80812810`, initialises interface `+0x3D0`, clears `+0x3EC`, initialises
/// the model holder `+0x3F0` and the clip block `+0x430`.
///
/// # Safety
/// The heap and the shared actor constructor must be initialised.
///
/// # Confidence
/// high - allocation size, vtable and all five initialisers are explicit.
pub unsafe fn da_water_bubble_cannon_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x528) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_2810));
        abi_call1!(0x8006_9020, object + DaWaterBubbleCannon::OFFSET_UNK_3D0);
        DaWaterBubbleCannon::at(object as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, object + DaWaterBubbleCannon::OFFSET_UNK_3F0);
        abi_call1!(0x8007_F7A0, object + DaWaterBubbleCannon::OFFSET_UNK_430);
    }
    object
}

/// Advances one frame, then releases the object and returns `1`.
///
/// # Original
/// `FUN_80750D20`, `0x80750D20`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/80750d20_FUN_80750d20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x528`-byte object from [`da_water_bubble_cannon_c_class_init`]; state object
///   `+0x394`.
///
/// # Returns
/// Always `1`, matching the C's `return 1;`.
///
/// # Side effects
/// Calls virtual slot `+0x10` of the state object, the 4-byte helper
/// `0x80750DA0`, and `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live and `+0x394` must point at a valid state object.
///
/// # Confidence
/// high - the virtual slot, helper and release call are explicit; the
/// 4-byte helper has no recoverable body and is called by address.
pub unsafe fn water_bubble_cannon_advance_and_release(actor: usize) -> u32 {
    let state = crate::game::layouts::RecWaterBubbleCannonAdvanceAndReleaseActor::at(actor as usize).state_mgr();
    let slot = SFStateMgrRef::at(state as usize).unk_10();
    abi_call1!(slot as usize, actor + DActorState::OFFSET_STATE_MGR);
    abi_call1!(crate::platform::rel(0x8075_0DA0), actor);
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// Spawns actor type `0x17B` at the object position.
///
/// # Original
/// `FUN_80750DB0`, `0x80750DB0`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80750db0_FUN_80750db0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x528`-byte object; flags `+0x04`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the main.dol factory `0x80064610` with type `0x17B`, the flags word,
/// the object position and two zero words.
///
/// # Safety
/// `actor` must be live and the actor manager initialised.
///
/// # Confidence
/// high - type, flags source, position pointer and the two zero arguments are
/// visible.
pub unsafe fn water_bubble_cannon_spawn_actor(actor: usize) {
    abi_call5!(
        0x8006_4610,
        0x17B,
        FBase::at(actor).params(),
        actor + DBaseActor::OFFSET_POS,
        0,
        0
    );
}

/// Finds the type-`0x22A` actor whose `+0x3D8` handle matches the object.
///
/// # Original
/// `FUN_80750E20`, `0x80750E20`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80750e20_FUN_80750e20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x528`-byte object; the searched key is `+0x518`.
///
/// # Returns
/// The matching actor pointer, or `0` when the type list is exhausted.
///
/// # Side effects
/// Walks the type-`0x22A` list with `0x80162D50`, feeding each returned actor
/// back in as the cursor. No writes.
///
/// # Safety
/// The actor manager and the type-`0x22A` list must be valid.
///
/// # Confidence
/// high - the list-walk pattern and key comparison are explicit.
pub unsafe fn water_bubble_cannon_find_matching_actor(actor: usize) -> usize {
    let mut cursor = 0u32;
    loop {
        let found = abi_call2!(0x8016_2D50, 0x22A, cursor) as usize;
        if found == 0 {
            return 0;
        }
        if DaWaterBubbleCannon::at(actor).unk_518() == FBaseStageFieldsS::at(found).unk_3d8() {
            return found;
        }
        cursor = found as u32;
    }
}

/// Stores a handle word into the actor's `+0x520` slot.
///
/// # Original
/// - Ghidra: `FUN_80750E10` at `0x80750E10` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750e10_FUN_80750e10.c`
///
/// # Arguments
/// * `actor` - the `0x528`-byte actor.
/// * `source` - address of the word to copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the word at `+0x520`.
///
/// # Safety
/// `source` must be a readable word and `actor` writable.
///
/// # Confidence
/// high - single load and single store.
pub unsafe fn water_bubble_cannon_store_handle(actor: usize, source: usize) {
    DaWaterBubbleCannon::at(actor).set_unk_520(platform::read_u32(source));
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_80750da0` at `0x80750DA0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750da0_FUN_80750da0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn water_bubble_cannon_noop() {}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80751400` at `0x80751400` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751400_FUN_80751400.c`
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
/// - Ghidra: `FUN_80751400` at `0x80751400` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751400_FUN_80751400.c`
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
pub unsafe fn call_interface_slot_18_80751400(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80751430` at `0x80751430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751430_FUN_80751430.c`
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
/// - Ghidra: `FUN_80751430` at `0x80751430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751430_FUN_80751430.c`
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
pub unsafe fn call_interface_slot_24_80751430(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
