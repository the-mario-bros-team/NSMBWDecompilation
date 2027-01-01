//! `daBossKoopaScaffold_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806675e0Current};
use crate::game::layouts::{DBaseActor, DaBossKoopaScaffold};
use crate::game::bases::*;


/// Registers the two `daBossKoopaScaffold_c` states and their tuning block.
///
/// Both descriptors use vtable `0x807E8290`, the destructor `0x806674A0`, and a
/// handler word returned by a constant getter. After the registrations, a
/// one-shot block copies ten words from `0x807C8C9C..0x807C8CB0` into
/// `0x807E80CC..0x807E80F0` and sets the guard byte `0x808291B0`.
///
/// # Original
/// `FUN_806671D0`, `0x806671D0`, 612 bytes,
/// `work/ghidra/rel-d_basesNP/export/806671d0_FUN_806671d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two state descriptors and link nodes, copies the scaffold tuning
/// block once, and pushes two registry nodes.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - names, parameter blocks, getters and copied words are explicit. The
/// first name starts at `0x807E8248` for the same leading-underscore reason as
/// the rubble table.
pub unsafe fn register_scaffold_states_806671d0() {
    register_state_desc(
        crate::platform::rel(0x8082_913C),
        crate::platform::rel(0x807E_8248),
        crate::platform::rel(0x807E_8290),
        crate::platform::rel(0x807E_8200),
        crate::platform::rel(0x8066_74A0),
        crate::platform::rel(0x8082_9130),
    );
    // observed: 0x80666AD0 returns the constant handler 0x80377A04.
    platform::write_u32(crate::platform::rel(0x8082_913C) + 0x30, call0_ret(crate::platform::rel(0x8066_6AD0)));

    register_state_desc(
        crate::platform::rel(0x8082_917C),
        crate::platform::rel(0x807E_826C),
        crate::platform::rel(0x807E_8290),
        crate::platform::rel(0x807E_8224),
        crate::platform::rel(0x8066_74A0),
        crate::platform::rel(0x8082_9170),
    );
    // observed: 0x80666AE0 returns the same constant handler 0x80377A04.
    platform::write_u32(crate::platform::rel(0x8082_917C) + 0x30, call0_ret(crate::platform::rel(0x8066_6AE0)));

    if platform::read_u8(crate::platform::rel(0x8082_91B0)) == 0 {
        platform::write_u32(crate::platform::rel(0x807E_80CC), platform::read_u32(crate::platform::rel(0x807C_8CA4)));
        platform::write_u32(crate::platform::rel(0x807E_80D0), platform::read_u32(crate::platform::rel(0x807C_8CA8)));
        platform::write_u32(crate::platform::rel(0x807E_80D4), platform::read_u32(crate::platform::rel(0x807C_8C9C)));
        platform::write_u32(crate::platform::rel(0x807E_80D8), platform::read_u32(crate::platform::rel(0x807C_8CA4)));
        platform::write_u32(crate::platform::rel(0x807E_80DC), platform::read_u32(crate::platform::rel(0x807C_8CA8)));
        platform::write_u32(crate::platform::rel(0x807E_80E0), platform::read_u32(crate::platform::rel(0x807C_8C9C)));
        platform::write_u32(crate::platform::rel(0x807E_80E4), platform::read_u32(crate::platform::rel(0x807C_8CAC)));
        platform::write_u32(crate::platform::rel(0x807E_80E8), platform::read_u32(crate::platform::rel(0x807C_8CAC)));
        platform::write_u32(crate::platform::rel(0x807E_80EC), platform::read_u32(crate::platform::rel(0x807C_8CB0)));
        platform::write_u32(crate::platform::rel(0x807E_80F0), platform::read_u32(crate::platform::rel(0x807C_8CB0)));
        platform::write_u8(crate::platform::rel(0x8082_91B0), 1);
    }
}

/// Destroys one registered `daBossKoopaScaffold_c` state object.
///
/// # Original
/// `FUN_806674A0`, `0x806674A0`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/806674a0_FUN_806674a0.c`.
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
/// high - both scaffold-state registrations name this callback.
pub unsafe fn destroy_scaffold_state_806674a0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Loads one of the three `boss_koopa_ashiba` panes selected by the low nibble
/// of the actor flags at `+0x4`.
///
/// # Original
/// `FUN_80666BC0`, `0x80666BC0`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/80666bc0_FUN_80666bc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_boss_koopa_ashiba_807e8068` from
/// `s_g3d_boss_koopa_ashiba_brres_807e804c`; panes are `boss_koopa_ashiba`
/// (0), `boss_koopa_ashibaC` (1), `boss_koopa_ashibaB` (2), and the unnamed
/// `0x807E80A4` otherwise.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - the model names and pane selection are explicit.
pub unsafe fn load_scaffold_model_80666bc0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBossKoopaScaffold::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_8068u32),
        crate::platform::rel(0x807E_804Cu32)
    );
    DaBossKoopaScaffold::at(actor).set_res_file(resource);

    let variant = platform::read_u32(actor + 4) & 0xF;
    let pane: u32 = if variant == 0 {
        crate::platform::rel(0x807E_8068)
    } else if variant == 1 {
        crate::platform::rel(0x807E_807C)
    } else if variant == 2 {
        crate::platform::rel(0x807E_8090)
    } else {
        // unknown: the pane name at 0x807E80A4 is not printed by Ghidra.
        crate::platform::rel(0x807E_80A4)
    };
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, actor + DaBossKoopaScaffold::OFFSET_RES_FILE, pane);
    abi_call6!(
        0x8016_9D90,
        actor + DaBossKoopaScaffold::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaBossKoopaScaffold::OFFSET_ALLOCATOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaBossKoopaScaffold::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaBossKoopaScaffold::OFFSET_ALLOCATOR);
}

/// Allocates and constructs the `0x528`-byte transform sibling.
///
/// # Original
/// - Ghidra: `FUN_80666a60` at `0x80666A60` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666a60_FUN_80666a60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator refuses.
///
/// # Side effects
/// Installs vtable `0x807E8108` at `+0x60`, builds the collision block at
/// `+0x3D0`, clears `+0x3EC`, builds the transform at `+0x3F0` and starts the
/// `0x8007F7A0` timer at `+0x430`.
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - the allocation, vtable, three constructors and the clear are literal.
pub unsafe fn da_boss_koopa_scaffold_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x528) as usize;
    if actor != 0 {
        // observed: Ghidra drops 0x80066FC0's `this`.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaBossKoopaScaffold::OFFSET_VPTR, crate::platform::rel(0x807E_8108));

        abi_call1!(0x8006_9020, actor + DaBossKoopaScaffold::OFFSET_ALLOCATOR);
        DaBossKoopaScaffold::at(actor).set_res_file(0);
        abi_call1!(0x8016_9CD0, actor + DaBossKoopaScaffold::OFFSET_MODEL);
        abi_call1!(0x8007_F7A0, actor + DaBossKoopaScaffold::OFFSET_BG_COLLISION);
    }
    actor
}

/// Rebuilds the `0x528`-byte actor's transform from a fixed offset.
///
/// # Original
/// - Ghidra: `FUN_80666d00` at `0x80666D00` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666d00_FUN_80666d00.c`
///
/// # Arguments
/// * `actor` - live `0x528`-byte actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the three scale components of `+0x3F0` from `0x807C8C98`, offsets the
/// position `+0xAC..+0xB4` by `[0x807E80D8, 0x807E80DC, 0x807E80E0]`, builds
/// the matrix at `+0x7C`, applies the three angles and hands the matrix to
/// `+0x3F0`.
///
/// # Safety
/// `actor` must be live and its transform initialised.
///
/// # Confidence
/// medium - all values and calls are literal; the three offset constants are
/// unnamed data, and the repeated triple at stack `+0x18` is a duplicate of the
/// same offsets which is not consumed.
pub unsafe fn rebuild_scaffold_transform_80666d00(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_8C98));

    // observed: the C prints three `(double)` arguments, but the source is a
    // single float; the three values are the scale components.
    call_f32x3_u32(
        0x8016_A130,
        scale,
        scale,
        scale,
        (actor + DaBossKoopaScaffold::OFFSET_MODEL) as u32,
    );

    let offset_x = platform::read_f32(crate::platform::rel(0x807E_80D8));
    let offset_y = platform::read_f32(crate::platform::rel(0x807E_80DC));
    let offset_z = platform::read_f32(crate::platform::rel(0x807E_80E0));
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() + offset_x,
        DBaseActor::at(actor).pos().y() + offset_y,
        DBaseActor::at(actor).pos().z() + offset_z,
    ]);

    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(actor).angle().x() as u16),
        (DBaseActor::at(actor).angle().y() as u16),
        (DBaseActor::at(actor).angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaBossKoopaScaffold::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);
}

/// Starts the `0x528`-byte actor's timer.
///
/// # Original
/// - Ghidra: `FUN_80666e40` at `0x80666E40` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666e40_FUN_80666e40.c`
///
/// # Arguments
/// * `actor` - live actor; timer at `+0x430`.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Calls the timer start `0x8007F950`.
///
/// # Safety
/// The timer at `+0x430` must be initialised by `0x8007F7A0`.
///
/// # Confidence
/// high - single call and constant return.
pub unsafe fn forward_to_d_bg_ctr_release_80666e40(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + DaBossKoopaScaffold::OFFSET_BG_COLLISION);
    1
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80666ad0` at `0x80666AD0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666ad0_FUN_80666ad0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80666ad0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80666ae0` at `0x80666AE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666ae0_FUN_80666ae0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80666ae0() -> u32 {
    0x8037_7A04
}

/// Compares the part of `name` after the first `:` with the object's own name.
///
/// Same body as [`compare_name_suffix_806628d0`]; this is the fourth of five copies in the
/// `0x8066` block.
///
/// # Original
/// - Ghidra: `FUN_806676c0` at `0x806676C0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806676c0_FUN_806676c0.c`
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
/// high - the instruction words are identical to `0x806628d0` except for the
/// three branch displacements, which land on the same relative targets.
pub unsafe fn compare_name_suffix_806676c0(object: usize, name: usize) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };

    let own_name = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail) == 0
}

/// Walks the `+0x30` child chain and returns the parent of the first match.
///
/// # Original
/// - Ghidra: `FUN_806675e0` at `0x806675e0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806675e0_FUN_806675e0.c`
///
/// # Arguments
/// * `node` - head of a chain linked through `+0x30`.
///
/// # Returns
/// The node whose child answers the virtual query `+0xC` with a non-zero value,
/// after five unrolled steps and one self-recursive continuation.
///
/// # Side effects
/// Only the virtual query calls; nothing is written.
///
/// # Safety
/// Every object on the chain must be live and expose vtable slot `+0xC`.
///
/// # Confidence
/// medium - identical byte pattern to `0x806627F0`; the query's `this` argument
/// is dropped by Ghidra and inferred to be the child object.
pub unsafe fn find_ancestor_with_child_806675e0(node: usize) -> usize {
    let mut current = node;
    // observed: five unrolled probe/advance steps, then the self-recursive tail.
    for _ in 0..5 {
        let child = Rec806675e0Current::at(current).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = Rec806675e0Current::at(current).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x8066_75E0u32), || find_ancestor_with_child_806675e0(current))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80667780` at `0x80667780` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667780_FUN_80667780.c`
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
/// - Ghidra: `FUN_80667780` at `0x80667780` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667780_FUN_80667780.c`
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
pub unsafe fn call_interface_slot_18_80667780(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806677b0` at `0x806677B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806677b0_FUN_806677b0.c`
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
/// - Ghidra: `FUN_806677b0` at `0x806677B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806677b0_FUN_806677b0.c`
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
pub unsafe fn call_interface_slot_24_806677b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
