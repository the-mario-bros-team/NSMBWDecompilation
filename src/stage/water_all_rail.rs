//! `daWaterAllRail_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DBg, DaWaterAllRail};
use crate::game::bases::*;


/// Acquires the owner actor and switches to the "riding the rail" state.
///
/// # Original
/// - Ghidra: `FUN_80754740` at `0x80754740` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754740_FUN_80754740.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the found owner, resolves it, and triggers interface event
/// `0x80832090`.
///
/// # Safety
/// The actor manager and the interface at `+0x394` must be valid.
///
/// # Confidence
/// high - the three local calls and the event address are literal.
pub unsafe fn da_water_all_rail_execute_state_search_nice_boat(actor: usize) {
    let owner = crate::platform::in_frame(crate::platform::rel(0x8075_4670u32), || water_all_rail_find_owner());
    if owner != 0 {
        water_all_rail_store_owner_handle(actor, owner);
        crate::platform::in_frame(crate::platform::rel(0x8075_46C0u32), || water_all_rail_resolve_owner_height(actor));
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_2090));
    }
}

/// Advances the rail path while the owner is alive.
///
/// # Original
/// - Ghidra: `FUN_807547D0` at `0x807547D0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807547d0_FUN_807547d0.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Leaves to event `0x808320D0` when the owner is gone; otherwise adds the
/// height delta from `0x80754620` to `+0x1A4AC`, writes it through
/// [`water_all_rail_advance_height`] and advances the 7-bit phase counter `+0x1A4B8`.
///
/// # Safety
/// `actor` must be live and the world pointer valid.
///
/// # Confidence
/// medium - the sequence is literal; `0x80754620` leaves its delta as a single
/// in `f1` (`fmuls` at `0x8075465C`/`0x80754660`), so its modelled body is
/// called directly.
pub unsafe fn da_water_all_rail_execute_state_rail_move(actor: usize) {
    let water_all_rail = DaWaterAllRail::at(actor);
    if !crate::platform::in_frame(crate::platform::rel(0x8075_46C0u32), || water_all_rail_resolve_owner_height(actor)) {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_20D0));
    }
    // observed: 0x80754620 leaves its single-precision delta in `f1`.
    let delta =
        crate::platform::in_frame(crate::platform::rel(0x8075_4620u32), || water_all_rail_sine_offset(actor));
    water_all_rail_advance_height(water_all_rail.unk_1a4ac() + delta, actor);
    let phase = water_all_rail.unk_1a4b8().wrapping_add(1) & 0x7F;
    water_all_rail.set_unk_1a4b8(phase);
}

/// Advances the preserved rail height by one frame.
///
/// # Original
/// - Ghidra: `FUN_80754870` at `0x80754870` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754870_FUN_80754870.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the height delta from `0x80754620` to `+0x1A498`, writes the result
/// through [`water_all_rail_advance_height`] and advances the 7-bit phase counter `+0x1A4B8`.
///
/// # Safety
/// `actor` must be live and the world pointer valid.
///
/// # Confidence
/// medium - same shape as [`da_water_all_rail_execute_state_rail_move`] without the owner check; the delta
/// is the single that `0x80754620` leaves in `f1`.
pub unsafe fn da_water_all_rail_execute_state_rail_end(actor: usize) {
    let water_all_rail = DaWaterAllRail::at(actor);
    let delta =
        crate::platform::in_frame(crate::platform::rel(0x8075_4620u32), || water_all_rail_sine_offset(actor));
    water_all_rail_advance_height(water_all_rail.unk_1a498() + delta, actor);
    let phase = water_all_rail.unk_1a4b8().wrapping_add(1) & 0x7F;
    water_all_rail.set_unk_1a4b8(phase);
}


/// Registers the three `daWaterAllRail_c` states.
///
/// `StateID_Search`, `StateID_RailMo...` and `StateID_RailEn...` share the
/// state vtable `0x80813480`, the destructor `0x80754CB0`, and the parameter
/// blocks at `0x808133A0`, `0x808133C4`, `0x808133E8`.
///
/// # Original
/// `FUN_80754A30`, `0x80754A30`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/80754a30_FUN_80754a30.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links three state-name objects; the save/restore thunk is
/// omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor and parameter address is explicit.
pub unsafe fn da_water_all_rail_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_2050),
        crate::platform::rel(0x8081_340C),
        crate::platform::rel(0x8081_3480),
        crate::platform::rel(0x8081_33A0),
        crate::platform::rel(0x8075_4CB0),
        crate::platform::rel(0x8083_2040),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2090),
        crate::platform::rel(0x8081_3438),
        crate::platform::rel(0x8081_3480),
        crate::platform::rel(0x8081_33C4),
        crate::platform::rel(0x8075_4CB0),
        crate::platform::rel(0x8083_2080),
    );
    register_state_desc(
        crate::platform::rel(0x8083_20D0),
        crate::platform::rel(0x8081_345C),
        crate::platform::rel(0x8081_3480),
        crate::platform::rel(0x8081_33E8),
        crate::platform::rel(0x8075_4CB0),
        crate::platform::rel(0x8083_20C0),
    );
}

/// Destroys one registered `daWaterAllRail_c` state object.
///
/// # Original
/// `FUN_80754CB0`, `0x80754CB0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80754cb0_FUN_80754cb0.c`.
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
pub unsafe fn da_water_all_rail_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs the large `daWaterXinfinitMove_c` actor (`0x1A4C0` bytes).
///
/// Same layout as the `daWaterMove_c` constructor but with size `0x1A4C0` and
/// class vtable `0x80813240`; the containment and array constructors are
/// identical.
///
/// # Original
/// `FUN_807540E0`, `0x807540E0`, 420 bytes,
/// `work/ghidra/rel-d_basesNP/export/807540e0_FUN_807540e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the C signature is `void`.
///
/// # Side effects
/// Allocates `0x1A4C0` bytes and fills the object through `+0xD818`. The
/// `0x802DCD70`/`0x802DCDBC` save/restore thunk is omitted.
///
/// # Safety
/// The allocator and all called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daWaterXinfinitMove_c` state table.
pub unsafe fn da_water_all_rail_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x1A4C0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_3240));
        abi_call1!(0x8006_9020, actor + DaWaterAllRail::OFFSET_UNK_3D0);
        DaWaterAllRail::at(actor as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaWaterAllRail::OFFSET_UNK_3F0);
        abi_call1!(0x8016_9CD0, actor + DaWaterAllRail::OFFSET_UNK_430);
        DaWaterAllRail::at(actor as usize).set_unk_470(0x8032_95D8);
        DaWaterAllRail::at(actor as usize).set_unk_474(0);
        DaWaterAllRail::at(actor as usize).set_unk_478(0);
        abi_call1!(0x8016_A5E0, actor + DaWaterAllRail::OFFSET_UNK_47C);
        DaWaterAllRail::at(actor as usize).set_unk_470(0x8032_9578);
        DaWaterAllRail::at(actor as usize).set_unk_498(0);
        DaWaterAllRail::at(actor as usize).set_unk_49c(0x8032_95D8);
        DaWaterAllRail::at(actor as usize).set_unk_4a0(0);
        DaWaterAllRail::at(actor as usize).set_unk_4a4(0);
        abi_call1!(0x8016_A5E0, actor + DaWaterAllRail::OFFSET_UNK_4A8);
        DaWaterAllRail::at(actor as usize).set_unk_49c(0x8032_9578);
        DaWaterAllRail::at(actor as usize).set_unk_4c4(0);
        abi_call1!(0x8006_9020, actor + DaWaterAllRail::OFFSET_UNK_514);
        abi_call1!(0x8006_9020, actor + DaWaterAllRail::OFFSET_UNK_530);
        DaWaterAllRail::at(actor as usize).set_unk_54c(0);
        DaWaterAllRail::at(actor as usize).set_unk_550(0);
        abi_call1!(0x8016_A010, actor + DaWaterAllRail::OFFSET_UNK_554);
        DaWaterAllRail::at(actor as usize).set_unk_554(crate::platform::rel(0x807E_35A8));
        // unknown: 0x80601CD0 is the element constructor used by the array
        // builder 0x802DC9A0; the counts/sizes are explicit.
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterAllRail::OFFSET_UNK_59C,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x1130
        );
        DaWaterAllRail::at(actor as usize).set_unk_d3dc(0xFFFF_FFFF);
        DaWaterAllRail::at(actor as usize).set_unk_d3e0(0xFF);
        abi_call1!(0x8016_A010, actor + DaWaterAllRail::OFFSET_UNK_D3F0);
        DaWaterAllRail::at(actor as usize).set_unk_d3f0(crate::platform::rel(0x807E_35C8));
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterAllRail::OFFSET_UNK_D578,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x14
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterAllRail::OFFSET_UNK_D6E0,
            crate::platform::rel(0x8064_6D50u32),
            crate::platform::rel(0x8064_6C90u32),
            4,
            0x14
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterAllRail::OFFSET_UNK_D730,
            crate::platform::rel(0x8064_6D50u32),
            crate::platform::rel(0x8064_6C90u32),
            4,
            0x14
        );
        DaWaterAllRail::at(actor as usize).set_unk_d814(0);
        DaWaterAllRail::at(actor as usize).set_unk_d818(0);
    }
    actor // r3: the new actor, or 0 (`mr r3,r28`)
}

/// Shuts the water-rail actor down: interface virtual, list release, holder
/// release.
///
/// # Original
/// - Ghidra: `FUN_80754370` at `0x80754370` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754370_FUN_80754370.c`
///
/// # Arguments
/// * `actor` - the `0x570`-byte actor from [`class_init_807518c0`].
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls virtual `+0x10` of `+0x394`, `0x800EAA70(+0x3D0)` and
/// `0x800ECAE0(+0x514)`.
///
/// # Safety
/// The three sub-objects must be constructed.
///
/// # Confidence
/// high - the virtual slot and both releases are literal.
pub unsafe fn water_all_rail_shut_down(actor: usize) -> u32 {
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    abi_call1!(0x800E_AA70, actor + DaWaterAllRail::OFFSET_UNK_3D0);
    abi_call1!(0x800E_CAE0, actor + DaWaterAllRail::OFFSET_UNK_514);
    1
}

/// Restarts the rail motion and rewinds its animation.
///
/// # Original
/// - Ghidra: `FUN_807543C0` at `0x807543C0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807543c0_FUN_807543c0.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls `0x800EDE10(+0x514)` and `0x800EAB20(+0x3D0, 0x5A)`.
///
/// # Safety
/// Both sub-objects must be constructed.
///
/// # Confidence
/// high - both calls and the `0x5A` argument are literal.
pub unsafe fn water_all_rail_restart_motion(actor: usize) -> u32 {
    abi_call1!(0x800E_DE10, actor + DaWaterAllRail::OFFSET_UNK_514);
    abi_call2!(0x800E_AB20, actor + DaWaterAllRail::OFFSET_UNK_3D0, 0x5A);
    1
}

/// Stops the rail motion.
///
/// # Original
/// - Ghidra: `FUN_80754400` at `0x80754400` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754400_FUN_80754400.c`
///
/// # Arguments
/// * `actor` - live water-rail actor; motion object `+0x514`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls `0x800EDEB0(+0x514)`.
///
/// # Safety
/// `+0x514` must be constructed.
///
/// # Confidence
/// high - single call and constant result.
pub unsafe fn water_all_rail_stop_motion(actor: usize) -> u32 {
    abi_call1!(0x800E_DEB0, actor + DaWaterAllRail::OFFSET_UNK_514);
    1
}

/// Publishes a value into the two world rail-height words.
///
/// # Original
/// - Ghidra: `FUN_807545A0` at `0x807545A0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807545a0_FUN_807545a0.c`
///
/// # Arguments
/// * `value` - single-precision height; the export prints it as `double`
///   because `0x807545A0` is called without a prototype.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the same float to `world + 0x8FEC4` and `world + 0x8FEC8`.
///
/// # Safety
/// The world pointer `0x80429DD0` must be live.
///
/// # Confidence
/// high - two identical stores of the argument.
pub unsafe fn water_all_rail_publish_height(value: f32) {
    let world = platform::read_u32(0x8042_9DD0) as usize;
    crate::game::layouts::RecWaterAllRailPublishHeightWorld::at(world as usize).set_unk_8fec4( value);
    crate::game::layouts::RecWaterAllRailPublishHeightWorld::at(world as usize).set_unk_8fec8( value);
}

/// Advances the rail height record and publishes the new value.
///
/// # Original
/// - Ghidra: `FUN_807545C0` at `0x807545C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807545c0_FUN_807545c0.c`
///
/// # Arguments
/// * `value` - new height, single precision (printed as `double`).
/// * `actor` - live water-rail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xD784`, `+0x4CC` and `+0x504`, then shifts the two world words
/// `+0x8FEC4`/`+0x8FEC8`.
///
/// # Safety
/// `actor` must be live and the world pointer valid.
///
/// # Confidence
/// high - the arithmetic and all five stores are literal.
pub unsafe fn water_all_rail_advance_height(value: f32, actor: usize) {
    let water_all_rail = DaWaterAllRail::at(actor);
    let world = platform::read_u32(0x8042_9DD0) as usize;
    let reference = platform::read_f32(crate::platform::rel(0x807C_E8B8));
    let delta = value - reference;
    water_all_rail.set_unk_d784(value);
    water_all_rail.set_unk_4cc(delta);
    water_all_rail.set_unk_504(water_all_rail.unk_1a4a8()
            + (delta - (water_all_rail.unk_1a48c() - reference)),
    );
    DBg::at(world as usize).set_unk_8fec8(DBg::at(world as usize).unk_8fec4());
    crate::game::layouts::RecWaterAllRailAdvanceHeightWorld::at(world as usize).set_unk_8fec4( value);
}

/// Finds the actor of type `0x1DC` that owns the rail.
///
/// # Original
/// - Ghidra: `FUN_80754670` at `0x80754670` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754670_FUN_80754670.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The first actor of type `0x1DC`, or `0`.
///
/// # Side effects
/// Walks the actor list through `0x80162D50`.
///
/// # Safety
/// The actor manager must be initialised.
///
/// # Confidence
/// high - the type and the walk are literal; the C's redundant zero branch is
/// collapsed.
pub unsafe fn water_all_rail_find_owner() -> usize {
    abi_call2!(0x8016_2D50, 0x1DC, 0) as usize
}

/// Stores the owner handle at `+0x1A484`.
///
/// # Original
/// - Ghidra: `FUN_807546B0` at `0x807546B0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807546b0_FUN_807546b0.c`
///
/// # Arguments
/// * `actor` - live water-rail actor.
/// * `source` - address of the handle word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the word at `+0x1A484`.
///
/// # Safety
/// `source` must be readable and `actor` writable.
///
/// # Confidence
/// high - single load and single store.
pub unsafe fn water_all_rail_store_owner_handle(actor: usize, source: usize) {
    DaWaterAllRail::at(actor).set_unk_1a484(platform::read_u32(source));
}

/// Resolves the stored owner handle and caches its height.
///
/// # Original
/// - Ghidra: `FUN_807546C0` at `0x807546C0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807546c0_FUN_807546c0.c`
///
/// # Arguments
/// * `actor` - live water-rail actor; handle `+0x1A484`.
///
/// # Returns
/// `true` when the handle resolves.
///
/// # Side effects
/// When found, copies the owner's `+0xB0` into `+0x1A4AC`.
///
/// # Safety
/// The actor manager must be initialised.
///
/// # Confidence
/// high - the lookup, the guard and the copy are literal.
pub unsafe fn water_all_rail_resolve_owner_height(actor: usize) -> bool {
    let owner =
        abi_call1!(0x8016_2D00, DaWaterAllRail::at(actor).unk_1a484()) as usize;
    if owner != 0 {
        crate::game::layouts::RecWaterAllRailResolveOwnerHeightActor::at(actor as usize).set_unk_1a4ac( crate::game::layouts::RecWaterAllRailResolveOwnerHeightOwner::at(owner as usize).pos());
    }
    owner != 0
}

/// Sets a global byte and dispatches slot `+0x20` of the `+0x60` vtable.
///
/// # Original
/// - Ghidra: `FUN_80754570` at `0x80754570` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754570_FUN_80754570.c`
///
/// # Arguments
/// * `this` - actor with the vtable at `+0x60`.
///
/// # Returns
/// The slot's return value.
///
/// # Side effects
/// Writes `1` to `*(0x80429DD0) + 0x9002C` and tail-calls slot `+0x20`.
///
/// # Safety
/// The global must be live and the vtable valid.
///
/// # Confidence
/// high - the `addis`-scaled global store and the `bctr` tail are literal.
pub unsafe fn water_all_rail_set_global_byte_dispatch(this: usize) -> u32 {
    let base = (platform::read_u32(0x8042_9DD0) + 0x9_0000) as usize;
    DBg::at(base as usize).set_unk_2c(1);
    actor_method0(this, 0x20)
}

/// Returns `3.0 * sin(0.00390625 * ((this[+0x1A4B8] & 0x7F) << 9))`.
///
/// The halfword at `+0x1A4B8` (reached through `addis r3,r3,2` +
/// `-0x5B48`) is masked to 7 bits, shifted into the 16-bit angle window
/// (`rlwinm r0,r0,9,16,22`), treated as an unsigned sample and fed to the sine
/// helper.
///
/// # Original
/// - Ghidra: `FUN_80754620` at `0x8075_4620` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754620_FUN_80754620.c`
///
/// # Arguments
/// * `this` - object with the source halfword at `+0x1A4B8`.
///
/// # Returns
/// The scaled sine as `f32`.
///
/// # Side effects
/// Calls the sine helper `0x80237BD0`; performs no stores.
///
/// # Safety
/// `this + 0x1A4B8` must be readable.
///
/// # Confidence
/// high - the `rlwinm` mask folds to `(x & 0x7F) << 9`, and the constants are
/// `0.00390625` at `0x807C_E8C0` and `3.0` at `0x807C_E8C4`.
pub unsafe fn water_all_rail_sine_offset(this: usize) -> f32 {
    let raw = DaWaterAllRail::at(this).unk_1a4b8();
    let angle = ((raw as u32) << 9) & 0xFE00;
    let sine = f32_of_f32(0x8023_7BD0, platform::read_f32(crate::platform::rel(0x807C_E8C0)) * angle as f32);
    platform::read_f32(crate::platform::rel(0x807C_E8C4)) * sine
}

/// Re-seats the "lift" actor and re-arms its two collision boxes.
///
/// Copies the scene camera x (`0x800789A0`, `0x80429DD0`) into `+0xAC` and
/// `+0x1A494`, saves `+0xB0`/`+0xB4` into `+0x1A498`/`+0x1A49C`, forwards
/// `+0xB0` to `0x807545A0`, writes `+0xB0 - scene[+0x8FE70]` into `+0x1A4A8`,
/// `0x80078B40 - 0x800789A0` into `+0x1A4A4`, then calls `0x800EAA00` with
/// `(+0xAC, +0xB0 - 8.0, 6000.0)` and `0x800EBBE0` with the scale `8800.0`.
///
/// # Original
/// - Ghidra: `FUN_80754430` at `0x8075_4430` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80754430_FUN_80754430.c`
/// - Raw words: `bl 0x800789A0` and `bl 0x80078B40` take the
///   `[0x80439DD0]` scene, and `fsubs f1,f1,f31` keeps the pair subtraction in
///   single precision; `lfd`/`stfs` around `r1+0x8..r1+0x10` build the point;
///   `lfs 0x807CE8A8+0x10` (`8.0`), `+0x0C` (`6000.0`) and `+0x14`
///   (`8800.0`) are the three literals; `lwz 0xFFFFA4A0` and `lbz 0xFFFFA4B0`
///   / `0xFFFFA4B1` are the `+0x1A4A0`/`+0x1A4B0`/`+0x1A4B1` arguments.
///
/// # Arguments
/// * `this` - lift actor; position `+0xAC..+0xB4`, effect block `+0x3D0`,
///   model `+0x514`, shadow state `+0x1A494..`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six `+0x1A494..+0x1A4A8` slots and calls `0x807545A0`, `0x800EAA00`
/// and `0x800EBBE0`.
///
/// # Safety
/// `this` must be live, the scene global loaded and both effect owners
/// initialised.
///
/// # Confidence
/// high - every offset, the `8.0` bias, both `6000.0`/`8800.0` literals and the
/// three-float point are literal. `0x800789A0`/`0x80078B40` are float getters
/// (`fsubs` on their results), matching their documented `f32` returns.
pub unsafe fn water_all_rail_reseat_lift(this: usize) {
    let base_actor = DBaseActor::at(this);
    let water_all_rail = DaWaterAllRail::at(this);
    let scene = platform::read_u32(0x8042_9DD0) as usize;

    let x = call_f32_1(0x8007_89A0, scene as u32);
    base_actor.pos().set_x(x);
    water_all_rail.set_unk_1a494(x);
    water_all_rail.set_unk_1a498(base_actor.pos().y());
    water_all_rail.set_unk_1a49c(crate::game::layouts::RecWaterAllRailReseatLiftThis::at(this as usize).pos());

    let y = base_actor.pos().y();
    call_f32_u32(crate::platform::rel(0x8075_45A0), y, this as u32);

    let bias = platform::read_f32(crate::platform::rel(0x807C_E8B8)); // observed: 8.0
    water_all_rail.set_unk_1a4a8(y - DBg::at(scene as usize).area_bottom());

    let mut point = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        y,
        base_actor.pos().z(),
    ]);
    let low = call_f32_1(0x8007_89A0, scene as u32);
    let high = call_f32_1(0x8007_8B40, scene as u32);
    water_all_rail.set_unk_1a4a4(high - low);

    // observed: the stale `+0x1A4A8` is folded with the same `8.0` bias.
    point[1] = y - bias;
    water_all_rail.set_unk_1a4a8(water_all_rail.unk_1a4a8() - bias);
    point[2] = platform::read_f32(crate::platform::rel(0x807C_E8B4)); // observed: 6000.0

    // observed: f1/f2 = the `+0x1A4A4`/`+0x1A4A8` values just stored.
    crate::platform::guest_fn!(0x800E_AA00usize, fn(u32, u32, u32, u32, f32, f32) -> u32)(
        (this + DaWaterAllRail::OFFSET_UNK_3D0) as u32,
        point.as_ptr() as u32,
        0x5A,
        water_all_rail.unk_1a4b1() as u32,
        water_all_rail.unk_1a4a4(),
        water_all_rail.unk_1a4a8(),
    );
    call_f32_u32x4(
        0x800E_BBE0,
        platform::read_f32(crate::platform::rel(0x807C_E8BC)), // observed: 8800.0
        (this + DaWaterAllRail::OFFSET_UNK_514) as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
        water_all_rail.unk_1a4a0(),
        water_all_rail.unk_1a4b0() as u32
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80754dd0` at `0x80754DD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754dd0_FUN_80754dd0.c`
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
/// - Ghidra: `FUN_80754dd0` at `0x80754DD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754dd0_FUN_80754dd0.c`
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
pub unsafe fn call_interface_slot_18_80754dd0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80754e00` at `0x80754E00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754e00_FUN_80754e00.c`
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
/// - Ghidra: `FUN_80754e00` at `0x80754E00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754e00_FUN_80754e00.c`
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
pub unsafe fn call_interface_slot_24_80754e00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
