//! `daRotDokan_c`: 24 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8072f250Target};
use crate::game::layouts::{ActUnk8072f370};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DActorState, DaRotDokan, FBase};
use crate::game::layouts::{DaRotDokanObject, DaRotDokanTarget, DaRotDokanWatched};


/// Same hit-test step as [`follow_rot_dokan_parent_80730440`], then switches to the second state.
///
/// # Original
/// - Ghidra: `FUN_807304d0` at `0x807304D0` (120 bytes)
/// - Symbol: `daRotDokan_c::executeState_Ready()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807304d0_FUN_807304d0.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor; state object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On a hit, runs the same five calls as [`follow_rot_dokan_parent_80730440`] and then asks the state
/// object to enter descriptor `0x80830AD8` (the second one registered by
/// [`register_rot_dokan_states_807306f0`]).
///
/// # Safety
/// `actor` must be a fully constructed actor and the state object `+0x394` live.
///
/// # Confidence
/// medium - the descriptor address and the call order are literal; the callees
/// are untranslated.
pub unsafe fn execute_state_ready_807304d0(actor: usize) {
    let hit = abi_call2!(crate::platform::rel(0x8072_FB30), actor, 0);
    if hit != 0 {
        abi_call2!(crate::platform::rel(0x8072_FBA0), actor, hit);
        abi_call1!(crate::platform::rel(0x8073_0360), actor);
        abi_call1!(crate::platform::rel(0x8072_FD90), actor);
        abi_call1!(crate::platform::rel(0x8072_FE10), actor);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0AD8));
    }
}

/// Switches the rotating cannon to its third state when the follower turned.
///
/// # Original
/// - Ghidra: `FUN_80730570` at `0x80730570` (80 bytes)
/// - Symbol: `daRotDokan_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730570_FUN_80730570.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor; state object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the local yaw-change test [`detect_rot_dokan_yaw_change_8072fc60`] and, when it reports a change,
/// enters descriptor `0x80830B18` (the third one registered by
/// [`register_rot_dokan_states_807306f0`]).
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// high - the guard, the callee and the descriptor are explicit; the C prints the
/// callee without arguments, but [`detect_rot_dokan_yaw_change_8072fc60`] is translated in this file and
/// takes the actor.
pub unsafe fn execute_state_wait_80730570(actor: usize) {
    // observed: the export prints `FUN_8072fc60()` with the `this` argument
    // dropped; the sibling body detect_rot_dokan_yaw_change_8072fc60 takes the actor.
    if crate::platform::in_frame(crate::platform::rel(0x8072_FC60u32), || detect_rot_dokan_yaw_change_8072fc60(actor)) {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0B18));
    }
}

/// Applies the follower rotation and the shared post-step.
///
/// # Original
/// - Ghidra: `FUN_807305d0` at `0x807305D0` (52 bytes)
/// - Symbol: `daRotDokan_c::finalizeState_Turn()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807305d0_FUN_807305d0.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`step_rot_dokan_facing_8072fd20`] (rotates the follower) and `0x8072FE10`.
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// medium - the two calls are literal; the C drops both `this` arguments, so the
/// signatures come from the translated sibling [`step_rot_dokan_facing_8072fd20`] and from the
/// neighbouring call sites.
pub unsafe fn finalize_state_turn(actor: usize) {
    // observed: the export prints `FUN_8072fd20()` with the argument dropped.
    crate::platform::in_frame(crate::platform::rel(0x8072_FD20u32), || step_rot_dokan_facing_8072fd20(actor));
    abi_call1!(crate::platform::rel(0x8072_FE10), actor);
}

/// Re-runs the position writer and switches states when the yaw matched.
///
/// # Original
/// - Ghidra: `FUN_80730610` at `0x80730610` (88 bytes)
/// - Symbol: `daRotDokan_c::executeState_Turn()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730610_FUN_80730610.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor; state object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the position writer `0x80730360`, then the local yaw test
/// [`detect_rot_dokan_yaw_steady_8072fcc0`]; on a match it enters descriptor `0x80830AD8`.
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// medium - the descriptor and the guard are literal; `0x80730360` is a
/// paired-single export and stays an address call.
pub unsafe fn execute_state_turn(actor: usize) {
    // observed: the export prints `FUN_80730360()` with the argument dropped.
    abi_call1!(crate::platform::rel(0x8073_0360), actor);
    if crate::platform::in_frame(crate::platform::rel(0x8072_FCC0u32), || detect_rot_dokan_yaw_steady_8072fcc0(actor)) {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0AD8));
    }
}


// ---------------------------------------------------------------------------
// Wave 7: rotating pipe actors (0x807306F0..0x807327D0)
// ---------------------------------------------------------------------------

/// Registers the three `daRotDokan_c` states.
///
/// `StateID_Ready`, `StateID_Wait` and `StateID_Turn` share the state vtable
/// `0x8080D000`, the destructor `0x80730970`, and the parameter blocks at
/// `0x8080CF40`, `0x8080CF64`, `0x8080CF88`.
///
/// # Original
/// `FUN_807306F0`, `0x807306F0`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/807306f0_FUN_807306f0.c`.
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
pub unsafe fn register_rot_dokan_states_807306f0() {
    register_state_desc(
        crate::platform::rel(0x8083_0A98),
        crate::platform::rel(0x8080_CFAC),
        crate::platform::rel(0x8080_D000),
        crate::platform::rel(0x8080_CF40),
        crate::platform::rel(0x8073_0970),
        crate::platform::rel(0x8083_0A88),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0AD8),
        crate::platform::rel(0x8080_CFC8),
        crate::platform::rel(0x8080_D000),
        crate::platform::rel(0x8080_CF64),
        crate::platform::rel(0x8073_0970),
        crate::platform::rel(0x8083_0AC8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0B18),
        crate::platform::rel(0x8080_CFE4),
        crate::platform::rel(0x8080_D000),
        crate::platform::rel(0x8080_CF88),
        crate::platform::rel(0x8073_0970),
        crate::platform::rel(0x8083_0B08),
    );
}

/// Destroys one registered `daRotDokan_c` state object.
///
/// # Original
/// `FUN_80730970`, `0x80730970`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80730970_FUN_80730970.c`.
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
pub unsafe fn destroy_rot_dokan_state_80730970(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs the unnamed `0x500`-byte `obj_dokan` actor.
///
/// # Original
/// `FUN_8072F250`, `0x8072F250`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072f250_FUN_8072f250.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x500` bytes, runs the shared base constructor, installs vtable
/// `0x8080CE60`, builds the accessor `+0x3D0`, the zeroed resource `+0x3EC`,
/// the model holder `+0x3F0`, the motion block `+0x404` and the zeroed word
/// `+0x4E8`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every store is explicit; `// inferred:` the `obj_dokan` pairing
/// comes from [`load_rot_dokan_models_8072f430`].
pub unsafe fn class_init_8072f250() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x500) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_CE60));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        DaRotDokan::at(actor).set_unk_3ec(0);
        abi_call1!(0x8016_A2F0, actor + 0x3F0);
        abi_call1!(0x8007_F7A0, actor + 0x404);
        DaRotDokan::at(actor).set_unk_4e8(0);
    }
    actor
}

/// Loads `g3d/obj_dokan.brres` and fills the pipe model list.
///
/// # Original
/// `FUN_8072F430`, `0x8072F430`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072f430_FUN_8072f430.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - pipe object from [`class_init_8072f250`]; parent `+0x3D0`, resource
///   `+0x3EC`, first model `+0x3F0`, list pointer `+0x3FC`, count `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `obj_dokan_A` to `+0x3F0`, then builds `obj_dokan_B` into `count`
/// twelve-byte entries starting at `+0x3FC`. Unlike the other loaders this
/// body does not open or close the resource accessor.
///
/// # Safety
/// `actor` must be live, `+0x3FC` must point to `count` writable twelve-byte
/// model entries, and the NW4R resource manager must be initialised.
///
/// # Confidence
/// high - the loop bound, stride and both pane names are explicit.
pub unsafe fn load_rot_dokan_models_8072f430(actor: usize) {
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_CE38u32),
        crate::platform::rel(0x8080_CE24u32)
    );
    DaRotDokan::at(actor).set_unk_3ec(resource);

    let first = abi_call2!(0x8023_9E30, actor + DaRotDokan::OFFSET_UNK_3EC, crate::platform::rel(0x8080_CE44u32));
    let mut first_binding = crate::platform::GuestLocal::new( [first]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3F0,
        first_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let second = abi_call2!(0x8023_9E30, actor + DaRotDokan::OFFSET_UNK_3EC, crate::platform::rel(0x8080_CE50u32));
    let mut entry = DaRotDokan::at(actor).unk_3fc() as usize;
    let count = DaRotDokan::at(actor).unk_400();
    let mut i = 0i32;
    while i < count {
        let mut second_binding = crate::platform::GuestLocal::new( [second]);
        abi_call6!(
            0x8016_A3A0,
            entry,
            second_binding.as_mut_ptr() as u32,
            actor + 0x3D0,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, entry);
        entry += 0xC;
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// Wave 54: watch/aim actor tail (0x8072F9D0..0x8072FD20)
// ---------------------------------------------------------------------------

/// Advances the watching actor along the direction encoded in its flags.
///
/// # Original
/// - Ghidra: `FUN_8072f9d0` at `0x8072f9d0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f9d0_FUN_8072f9d0.c`
///
/// # Arguments
/// * `this` - actor; flags `+0x04`, face byte `+0x348`, yaw `+0x104`,
///   position `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Lazily builds the eight-float direction table at `0x80830B50` from the four
/// constants `0x807CD648/64C/660`, selects a `(dx, dy)` pair with flag bits
/// `5..6`, selects a yaw halfword from `0x807CD658` with bits `7..9`, stores
/// face bits `8..9` in `+0x348`, and adds the pair to the position.
///
/// # Safety
/// `this` must be live for `+0x104` and `+0xAC..+0xB4`.
///
/// # Confidence
/// high - the table contents, masks and stores are literal; the table's purpose
/// is `// inferred:` from the position delta.
pub unsafe fn offset_rot_dokan_position_8072f9d0(this: usize) {
    if platform::read_u8(crate::platform::rel(0x8083_0B48)) == 0 {
        platform::write_u32(crate::platform::rel(0x8083_0B50), platform::read_u32(crate::platform::rel(0x807C_D64C)));
        platform::write_u32(crate::platform::rel(0x8083_0B54), platform::read_u32(crate::platform::rel(0x807C_D660)));
        platform::write_u32(crate::platform::rel(0x8083_0B58), platform::read_u32(crate::platform::rel(0x807C_D648)));
        platform::write_u32(crate::platform::rel(0x8083_0B5C), platform::read_u32(crate::platform::rel(0x807C_D660)));
        platform::write_u32(crate::platform::rel(0x8083_0B60), platform::read_u32(crate::platform::rel(0x807C_D64C)));
        platform::write_u32(crate::platform::rel(0x8083_0B64), platform::read_u32(crate::platform::rel(0x807C_D648)));
        platform::write_u32(crate::platform::rel(0x8083_0B68), platform::read_u32(crate::platform::rel(0x807C_D64C)));
        platform::write_u32(crate::platform::rel(0x8083_0B6C), platform::read_u32(crate::platform::rel(0x807C_D660)));
        platform::write_u8(crate::platform::rel(0x8083_0B48), 1);
    }

    let flags = FBase::at(this).params();
    let pair = ((flags >> 5) & 0x18) as usize;
    let delta_y = platform::read_f32(crate::platform::rel(0x8083_0B54) + pair);
    let delta_x = platform::read_f32(crate::platform::rel(0x8083_0B50) + pair);
    let yaw = platform::read_u16(crate::platform::rel(0x807C_D658) + ((flags >> 7) & 6) as usize);

    DActor::at(this).set_facing(((flags >> 8) & 3) as u8);
    DBaseActor::at(this).angle().set_z((yaw) as i16);
    DBaseActor::at(this).pos().set_x(DBaseActor::at(this).pos().x() + delta_x);
    ActUnk8072f370::at(this).set_unk_b0(DBaseActor::at(this).pos().y() + delta_y);
}

/// Reports whether the watched actor's yaw changed, caching the new value.
///
/// # Original
/// - Ghidra: `FUN_8072fc60` at `0x8072fc60` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072fc60_FUN_8072fc60.c`
///
/// # Arguments
/// * `this` - actor; watched handle `+0x4E8`, cached yaw `+0x4F4`.
///
/// # Returns
/// `true` when the watched actor exists and its yaw differs from the cached one.
///
/// # Side effects
/// Resolves `0x80162D00(+0x4E8)` and, when the result is nonzero, updates the
/// cached halfword at `+0x4F4`.
///
/// # Safety
/// `this` must be live and the handle at `+0x4E8` must resolve to a live actor.
///
/// # Confidence
/// high - the comparison, cache update and lookup are literal.
pub unsafe fn detect_rot_dokan_yaw_change_8072fc60(this: usize) -> bool {
    let mut changed = false;
    let watched = abi_call1!(0x8016_2D00, DaRotDokan::at(this).unk_4e8()) as usize;
    if watched != 0 {
        changed = DaRotDokan::at(this).unk_4f4() != DBaseActor::at(watched).angle().z() as u16;
        DaRotDokan::at(this).set_unk_4f4(DBaseActor::at(watched).angle().z() as u16);
    }
    changed
}

/// Reports whether the watched actor's yaw is unchanged, caching the new value.
///
/// # Original
/// - Ghidra: `FUN_8072fcc0` at `0x8072fcc0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072fcc0_FUN_8072fcc0.c`
///
/// # Arguments
/// * `this` - actor; watched handle `+0x4E8`, cached yaw `+0x4F4`.
///
/// # Returns
/// `true` when the watched actor exists and its yaw equals the cached one.
///
/// # Side effects
/// Resolves `0x80162D00(+0x4E8)` and updates the cache at `+0x4F4`.
///
/// # Safety
/// `this` must be live and the handle at `+0x4E8` must resolve to a live actor.
///
/// # Confidence
/// high - this is the exact complement of [`detect_rot_dokan_yaw_change_8072fc60`] and every operand is
/// literal.
pub unsafe fn detect_rot_dokan_yaw_steady_8072fcc0(this: usize) -> bool {
    let mut unchanged = false;
    let watched = abi_call1!(0x8016_2D00, DaRotDokan::at(this).unk_4e8()) as usize;
    if watched != 0 {
        unchanged = DaRotDokan::at(this).unk_4f4() == DBaseActor::at(watched).angle().z() as u16;
        DaRotDokan::at(this).set_unk_4f4(DBaseActor::at(watched).angle().z() as u16);
    }
    unchanged
}

/// Steps the packed face/state byte at `+0x348` from the watched actor's input.
///
/// # Original
/// - Ghidra: `FUN_8072fd20` at `0x8072fd20` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072fd20_FUN_8072fd20.c`
///
/// # Arguments
/// * `this` - actor; watched handle `+0x4E8`, packed face byte `+0x348`,
///   player index `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the two-bit input field (bits `26..27` of the watched actor's `+0x04`)
/// times the signed per-player step from `0x807CD670 + index * 4`, modulo four,
/// to `+0x348`.
///
/// # Safety
/// `this` must be live and the handle at `+0x4E8` must resolve to a live actor.
///
/// # Confidence
/// medium - the bit extraction and the modulo-four store are literal, but the
/// per-player step table's meaning is `// unknown:`.
pub unsafe fn step_rot_dokan_facing_8072fd20(this: usize) {
    let watched = abi_call1!(0x8016_2D00, DaRotDokan::at(this).unk_4e8()) as usize;
    let flags = DaRotDokanWatched::at(watched).unk_4();
    let step = ((flags >> 26) & 3) as i32;
    let index = DaRotDokan::at(this).unk_4f8() as usize;
    // observed 0x8072FD58: `lwzx` + `mullw`, i.e. the whole table word.
    let scale = crate::game::layouts::Rel807CD670Record::at(crate::platform::rel(0x807C_D670)).entry(index) as i32;
    let current = DActor::at(this).facing() as i8 as i32;
    DActor::at(this).set_facing(((current + step * scale) & 3) as u8);
}

// ---------------------------------------------------------------------------
// Wave 71 - rotating cannon tail (0x80730440..0x80730610)
//
// These five bodies drive the actor whose three state descriptors
// (`0x80830A98`/`0x80830AD8`/`0x80830B18`) are registered by [`register_rot_dokan_states_807306f0`].
// The bodies below only ever switch to the second and third descriptor, so they
// are the per-frame handlers of that table, not new classes.
// ---------------------------------------------------------------------------

/// Runs one hit-test step of the rotating cannon and reports whether it hit.
///
/// # Original
/// - Ghidra: `FUN_80730440` at `0x80730440` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730440_FUN_80730440.c`
///
/// # Arguments
/// * `actor` - live rotating-pipe actor; state object at `+0x394`.
///
/// # Returns
/// `true` when `0x8072FB30(actor, 0)` returned a non-null record.
///
/// # Side effects
/// Only on a hit: stores the record with `0x8072FBA0`, rewrites the position
/// with `0x80730360`, then calls `0x8072FD90` and `0x8072FE10`. No state change.
///
/// # Safety
/// `actor` must be a fully constructed actor and the state object `+0x394` live.
///
/// # Confidence
/// medium - the call order, the implied boolean and the "never switches state"
/// property are literal; the four callees are untranslated, so their roles stay
/// `// unknown:`.
pub unsafe fn follow_rot_dokan_parent_80730440(actor: usize) -> bool {
    // unknown: 0x8072FB30(actor, 0) returns a hit record or 0.
    let hit = abi_call2!(crate::platform::rel(0x8072_FB30), actor, 0);
    if hit != 0 {
        // unknown: 0x8072FBA0 stores the hit record on the actor.
        abi_call2!(crate::platform::rel(0x8072_FBA0), actor, hit);
        // unknown: 0x80730360 writes +0x104/+0xAC/+0xB0 from the linked actor;
        // its export is a paired-single block, so it stays an address call.
        abi_call1!(crate::platform::rel(0x8073_0360), actor);
        // unknown: 0x8072FD90 / 0x8072FE10 are the follower updates.
        abi_call1!(crate::platform::rel(0x8072_FD90), actor);
        abi_call1!(crate::platform::rel(0x8072_FE10), actor);
    }
    hit != 0
}

// ---------------------------------------------------------------------------
// Wave 98, cluster 3: pedestal range/registrar tail (0x8072F370..0x8072FD90)
// ---------------------------------------------------------------------------

/// Initialises the pedestal's arm array and range block.
///
/// # Original
/// - Ghidra: `FUN_8072F370` at `0x8072f370` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f370_FUN_8072f370.c`
///
/// # Arguments
/// * `this` - the pedestal; arm array `+0x3FC`, range block `+0x3D0`, arm
///   count `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the range block with size class `0x20`, allocates the arm array
/// through [`allocate_rot_dokan_model_array_8072f3d0`], loads the model through [`load_rot_dokan_models_8072f430`] and closes
/// the range block.
///
/// # Safety
/// `this` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the six call arguments and the two helper calls are literal.
pub unsafe fn init_rot_dokan_models_8072f370(this: usize) {
    abi_call6!(
        0x8016_A960,
        this + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0
    );
    crate::platform::in_frame(crate::platform::rel(0x8072_F3D0u32), || allocate_rot_dokan_model_array_8072f3d0(this));
    crate::platform::in_frame(crate::platform::rel(0x8072_F430u32), || load_rot_dokan_models_8072f430(this));
    abi_call1!(0x8016_A9B0, this + 0x3D0);
}

/// Allocates the pedestal's arm array.
///
/// # Original
/// - Ghidra: `FUN_8072F3D0` at `0x8072f3d0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f3d0_FUN_8072f3d0.c`
///
/// # Arguments
/// * `this` - the pedestal; arm count `+0x400`, array `+0x3FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates `count * 12 + 16` bytes with `0x802B9250`, initialises it as a
/// `count`-element array of stride `12` with constructor `0x8016A2F0` and
/// destructor `0x8016A340`, and stores it at `+0x3FC`.
///
/// # Safety
/// `this` must be live and the heap allocator available.
///
/// # Confidence
/// medium - the allocation size, stride and both callback addresses are
/// literal; the array-owner protocol is `// inferred:` from the argument order.
pub unsafe fn allocate_rot_dokan_model_array_8072f3d0(this: usize) {
    let count = DaRotDokan::at(this).unk_400();
    let storage = abi_call1!(0x802B_9250, (count * 0xC + 0x10) as u32);
    let array = abi_call5!(
        0x802D_C7E0,
        storage,
        0x8016_A2F0,
        0x8016_A340,
        0xC,
        count as u32
    );
    DaRotDokan::at(this).set_unk_3fc(array);
}

/// Releases the pedestal interface and its range block.
///
/// # Original
/// - Ghidra: `FUN_8072F520` at `0x8072f520` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072f520_FUN_8072f520.c`
///
/// # Arguments
/// * `this` - the pedestal; interface `+0x394`, range block `+0x404`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Calls interface virtual `+0x10` with the interface as receiver, then
/// `0x8007FDA0` on the range block.
///
/// # Safety
/// The interface vtable must be valid.
///
/// # Confidence
/// high - both calls and the receiver are literal.
pub unsafe fn update_rot_dokan_8072f520(this: usize) -> u32 {
    vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x10);
    abi_call1!(0x8007_FDA0, this + 0x404);
    1
}

/// Registers the pedestal's arm range.
///
/// # Original
/// - Ghidra: `FUN_8072FA90` at `0x8072fa90` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072fa90_FUN_8072fa90.c`
///
/// # Arguments
/// * `this` - the pedestal; arm count `+0x400`, range block `+0x404`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers a `0x8007FA40` range spanning `-16.0` to `16.0 * (count + 1) - 2`
/// with the two `16.0`/`0.0` width limits, then creates the block through
/// `0x8007F900`.
///
/// # Safety
/// `this` must be live and the range block writable.
///
/// # Confidence
/// medium - the `0x43300000` `CONCAT44` block is the signed integer-to-double
/// idiom and is folded to `(count + 1) as i32 as f32`; the four limits are
/// single-precision constants widened by the callee.
pub unsafe fn register_rot_dokan_range_8072fa90(this: usize) {
    let count = (DaRotDokan::at(this).unk_400() as u32).wrapping_add(1);
    // observed: 0x43300000/<word ^ 0x80000000> minus 0x4330000080000000 is the
    // signed integer-to-double conversion of `count`.
    let scaled = 16.0f32 * (count as i32 as f32) - 2.0f32;

    call_f64x4_u32x8(
        0x8007_FA40,
        -16.0,
        scaled as f64,
        16.0,
        0.0,
        (this + 0x404) as u32,
        this as u32,
        0,
        0,
        0,
        1,
        0,
        0,
    );
    abi_call1!(0x8007_F900, this + 0x404);
}

/// Allocates the next pedestal whose variant byte matches.
///
/// # Original
/// - Ghidra: `FUN_8072FB30` at `0x8072fb30` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072fb30_FUN_8072fb30.c`
///
/// # Arguments
/// * `this` - the request object; variant byte `+0x04 & 0xFF`.
///
/// # Returns
/// A `0x1A4`-byte object whose `+0x3E2` byte equals the requested variant, or
/// `0` when the allocator fails.
///
/// # Side effects
/// Allocates through `0x80162D50` and retries recursively while the new
/// object's variant byte does not match.
///
/// # Safety
/// The allocator must be available; the recursion follows the C exactly.
///
/// # Confidence
/// medium - the comparison and the recursive retry are literal; the object's
/// `+0x3E2` role is `// inferred:` from the equality test.
pub unsafe fn find_rot_dokan_variant_8072fb30(this: usize, start: usize) -> usize {
    // observed: `li r3,0x1A4` with `r4` (where the search starts) passed
    // through; the recursive call resumes from the object just found
    // (`mr r4,r3` is still live at the `bl`).
    let object = abi_call2!(0x8016_2D50, 0x1A4, start) as usize;
    if object == 0 {
        0
    } else if DaRotDokanObject::at(object).unk_3e2()
        != (FBase::at(this).params() & 0xFF) as u8
    {
        crate::platform::in_frame(crate::platform::rel(0x8072_FB30u32), || find_rot_dokan_variant_8072fb30(this, object))
    } else {
        object
    }
}

/// Turns the pedestal's facing toward its target by one step.
///
/// # Original
/// - Ghidra: `FUN_8072FD90` at `0x8072fd90` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072fd90_FUN_8072fd90.c`
///
/// # Arguments
/// * `this` - the pedestal; target handle `+0x4E8`, direction byte `+0x348`,
///   variant index `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the target with `0x80162D00`, compares the target yaw `+0x104`
/// with the angle reported by `0x807073D0`, and adds a `-1`/`+1` step, masked
/// to two bits, to `+0x348`.
///
/// # Safety
/// The target handle must resolve to a live actor.
///
/// # Confidence
/// medium - the mask arithmetic is literal; `0x807073D0` prints no argument in
/// the C, so the resolved target is passed explicitly.
pub unsafe fn turn_rot_dokan_facing_8072fd90(this: usize) {
    let target = abi_call1!(0x8016_2D00, DaRotDokan::at(this).unk_4e8()) as usize;
    // observed: r3 still holds the resolved target when the argument-less
    // call to 0x807073D0 is made.
    let reference = abi_call1!(crate::platform::rel(0x8070_73D0), target) as i16;

    let delta =
        (DBaseActor::at(target).angle().z() as i32).wrapping_sub(reference as i32);
    let step = ((delta.wrapping_neg() as u32) >> 0xE) & 3;
    // observed 0x8072FDD4/0x8072FDE4: `lwzx` + `mullw` on the whole table word.
    let sign =
        platform::read_u32(crate::platform::rel(0x807C_D678) + DaRotDokan::at(this).unk_4f8() as usize * 4) as i32;
    let direction =
        DActor::at(this).facing().wrapping_add((step as i32).wrapping_mul(sign) as u8) & 3;
    DActor::at(this).set_facing(direction);
}

/// Draws the per-player cross-hair box around the base actor.
///
/// Two lazily built tables in this REL's `.bss` hold four corner offsets
/// (`0x80830B78`, 16 floats) and four per-player screen steps (`0x80830BC0`,
/// 8 floats). The player byte at `+0x348` selects both the corner pair and the
/// line-id pair from `0x807CD680`, and the loop count comes from `+0x400`.
///
/// # Original
/// - Ghidra: `FUN_8072fe10` at `0x8072FE10` (684 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072fe10_FUN_8072fe10.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC`/`+0xB0`, player index `+0x348`, repeat
///   count `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the two `.bss` tables once (guarded by `0x80830B70` and
/// `0x80830BB8`), then emits two lines per count through `0x80077860` on the
/// graphics singleton `0x80429DD0`, followed by two closing lines.
///
/// # Safety
/// `this` must be a live actor and the graphics singleton must be initialised.
///
/// # Confidence
/// high - both `.bss` matrices and both id tables are literal `lis`/`addi`
/// pairs; the only masked index is the player byte, reproduced as written.
pub unsafe fn set_rot_dokan_tiles_8072fe10(this: usize) {
    // unknown: two lazily initialised static tables in this REL's .bss.
    const CORNER_TABLE: usize = 0x8083_0B78;
    const STEP_TABLE: usize = 0x8083_0BC0;

    if platform::read_u8(crate::platform::rel(0x8083_0B70)) == 0 {
        let minus_eight = platform::read_f32(crate::platform::rel(0x807C_D6C0)); // -8.0
        let plus_eight = platform::read_f32(crate::platform::rel(0x807C_D6C4)); // 8.0
        let corners = [
            minus_eight,
            plus_eight,
            plus_eight,
            plus_eight,
            plus_eight,
            plus_eight,
            plus_eight,
            minus_eight,
            minus_eight,
            minus_eight,
            plus_eight,
            minus_eight,
            minus_eight,
            plus_eight,
            minus_eight,
            minus_eight,
        ];
        for (i, value) in corners.iter().enumerate() {
            platform::write_f32(crate::platform::rel(CORNER_TABLE) + i * 4, *value);
        }
        platform::write_u8(crate::platform::rel(0x8083_0B70), 1);
    }
    if platform::read_u8(crate::platform::rel(0x8083_0BB8)) == 0 {
        let zero = platform::read_f32(crate::platform::rel(0x807C_D648));
        let sixteen = platform::read_f32(crate::platform::rel(0x807C_D64C));
        let minus_sixteen = platform::read_f32(crate::platform::rel(0x807C_D660));
        let steps = [
            zero,
            sixteen,
            sixteen,
            zero,
            zero,
            minus_sixteen,
            minus_sixteen,
            zero,
        ];
        for (i, value) in steps.iter().enumerate() {
            platform::write_f32(crate::platform::rel(STEP_TABLE) + i * 4, *value);
        }
        platform::write_u8(crate::platform::rel(0x8083_0BB8), 1);
    }

    let player = DActor::at(this).facing() as usize;
    let fx = DBaseActor::at(this).pos().x();
    let fy = DBaseActor::at(this).pos().y();
    let corner = crate::platform::rel(CORNER_TABLE) + player * 16;
    let mut x0 = fx + platform::read_f32(corner);
    let mut y0 = fy + platform::read_f32(corner + 4);
    let mut x1 = fx + platform::read_f32(corner + 8);
    let mut y1 = fy + platform::read_f32(corner + 12);
    let id0 = crate::game::layouts::Rel807CD680Record::at(crate::platform::rel(0x807C_D680)).entry(player);
    let id1 = crate::game::layouts::Rel807CD684Record::at(crate::platform::rel(0x807C_D684)).entry(player);

    let gfx = platform::read_u32(0x8042_9DD0);
    let mut count = 0u32;
    while count < DaRotDokan::at(this).unk_400() as u32 {
        draw_screen_line(gfx, x0 as i32, (-y0) as i32, id0);
        draw_screen_line(gfx, x1 as i32, (-y1) as i32, id1);
        let player = DActor::at(this).facing() as usize;
        let dx = crate::game::layouts::StepTableRecord::at(crate::platform::rel(STEP_TABLE)).entry(player);
        let dy = crate::game::layouts::StepTableRecord::at(crate::platform::rel(STEP_TABLE)).arr_4(player);
        x0 += dx;
        x1 += dx;
        y0 += dy;
        y1 += dy;
        count += 1;
    }

    // observed: the closing block re-reads the same player byte and masks it
    // with `& 0x3F` before indexing the 8-word closing-id table.
    let player = DActor::at(this).facing() as usize;
    let closing = (player & 0x3F) * 8;
    draw_screen_line(
        gfx,
        x0 as i32,
        (-y0) as i32,
        platform::read_u32(crate::platform::rel(0x807C_D6A0) + closing),
    );
    draw_screen_line(
        gfx,
        x1 as i32,
        (-y1) as i32,
        platform::read_u32(crate::platform::rel(0x807C_D6A4) + closing),
    );
}

/// Initialises the watch actor's target record from a watched object.
///
/// Stores the watched object's handle word in `+0x4E8`, the planar distance in
/// `+0x4EC` (`sqrt(dx*dx + dy*dy)` through `0x802BE470`), the yaw difference in
/// `+0x4F0`, the aim difference in `+0x4F2`, the watched selector byte in
/// `+0x4F8` and the watched yaw in `+0x4F4`.
///
/// # Original
/// - Ghidra: `FUN_8072fba0` at `0x8072FBA0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8072fba0_FUN_8072fba0.c`
///
/// # Arguments
/// * `this` - watch actor; record at `+0x4E8..+0x4F8`, position `+0xAC`/`+0xB0`.
/// * `target` - watched object; handle word at `+0x00`, position
///   `+0xAC`/`+0xB0`, yaw `+0x104`, selector byte `+0x3E1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the six `+0x4E8..+0x4F8` fields; calls `0x802BE470` (square root),
/// `0x801611C0` (16-bit angle) and `0x807073D0` twice.
///
/// # Safety
/// Both objects must be live; `0x807073D0` indexes the byte table at
/// `0x8042C1A0` with `target + 0x3E1`.
///
/// # Confidence
/// high - every store, both angle helpers and the `sqrt` input are literal; the
/// helper identities match their already translated uses in [`build_line_spin_masks_806eae50`]
/// and [`obj_center2_scale_signed_byte`].
pub unsafe fn init_rot_dokan_target_8072fba0(this: usize, target: usize) {
    DaRotDokan::at(this).set_unk_4e8(ActUnk8072f250Target::at(target).unk_0());

    let dx = DBaseActor::at(this).pos().x() - DBaseActor::at(target).pos().x();
    let dy = DBaseActor::at(this).pos().y() - DBaseActor::at(target).pos().y();
    let distance = call_f32_f32(0x802B_E470, dx * dx + dy * dy);
    DaRotDokan::at(this).set_unk_4ec(distance);

    let target_yaw = obj_center2_scale_signed_byte(target);
    let this_yaw = DBaseActor::at(this).angle().z() as i32;
    DaRotDokan::at(this).set_unk_4f0((this_yaw.wrapping_sub(target_yaw) as u16) as i16);

    let aim = call_f32x2(0x8016_11C0, dy, dx);
    let target_aim = obj_center2_scale_signed_byte(target);
    DaRotDokan::at(this).set_unk_4f2((aim.wrapping_sub(target_aim as u32) as u16) as i16);

    DaRotDokan::at(this).set_unk_4f8((DaRotDokanTarget::at(target).unk_3e1()) as i32);
    DaRotDokan::at(this).set_unk_4f4(DBaseActor::at(target).angle().z() as u16);
}

/// Places this part on a circle around the object resolved from `+0x4E8`.
///
/// The parent is `0x80162D00([+0x4E8])`. This part's facing becomes
/// `parent[+0x104] + [+0x4F0]`; a second angle `parent[+0x104] + [+0x4F2]`,
/// reinterpreted as an unsigned 16-bit sample and scaled by `0x807CD644`
/// (`0.00390625`), is fed to `0x80237C40`/`0x80237BD0`, and the radius
/// `+0x4EC` times those values is added to the parent's `+0xAC`/`+0xB0` and
/// stored into this part's `+0xAC`/`+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80730360` at `0x8073_0360` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730360_FUN_80730360.c`
///
/// # Arguments
/// * `this` - attached part; parent handle `+0x4E8`, radius `+0x4EC`, angle
///   offsets `+0x4F0`/`+0x4F2`, facing `+0x104`, output position `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x104`, `+0xAC`, `+0xB0` of this part; reads the parent's `+0x104`,
/// `+0xAC`, `+0xB0`.
///
/// # Safety
/// `[+0x4E8]` must resolve to a live object and `this` must be writable over
/// `+0xAC..+0x4F2`.
///
/// # Confidence
/// medium - the arithmetic, the two offsets and `0x807CD644` (`0.00390625`)
/// are literal; the circular-placement reading and the sine/cosine identity are
/// `// inferred:` (same helper pair as the translated [`da_ship_gear_execute_ride`]).
pub unsafe fn place_rot_dokan_part_80730360(this: usize) {
    let parent = abi_call1!(0x8016_2D00, DaRotDokan::at(this).unk_4e8()) as usize;
    let facing = DBaseActor::at(parent).angle().z() as i32
        + DaRotDokan::at(this).unk_4f0() as i32;
    DBaseActor::at(this).angle().set_z((facing as u16) as i16);

    let raw_angle = DaRotDokan::at(this).unk_4f2() as i32
        + DBaseActor::at(parent).angle().z() as i32;
    let radians = platform::read_f32(crate::platform::rel(0x807C_D644)) * (raw_angle as u16) as f32;
    let radius = DaRotDokan::at(this).unk_4ec();
    // inferred: 0x80237C40 is cosine (x term), 0x80237BD0 is sine (z term).
    let offset_x = radius * f32_of_f32(0x8023_7C40, radians);
    let offset_z = radius * f32_of_f32(0x8023_7BD0, radians);

    DBaseActor::at(this).pos().set_x(offset_x + DBaseActor::at(parent).pos().x());
    DBaseActor::at(this).pos().set_y(offset_z + DBaseActor::at(parent).pos().y());
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80730a90` at `0x80730A90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730a90_FUN_80730a90.c`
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
pub unsafe fn call_interface_slot_18_80730a90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80730ac0` at `0x80730AC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730ac0_FUN_80730ac0.c`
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
pub unsafe fn call_interface_slot_24_80730ac0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
