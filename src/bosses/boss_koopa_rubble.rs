//! `daBossKoopaRubble_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80666860Current};
use crate::game::layouts::{DBaseActor, DaBossKoopaRubble};
use crate::game::bases::*;


/// Registers the four `daBossKoopaRubble_c` states and their tuning block.
///
/// All four descriptors use vtable `0x807E7FD8`, the destructor `0x80666720`,
/// and a handler word returned by one of four constant getters. After the
/// registrations, a one-shot initialisation block installs the shared rubble
/// timing/scale words at `0x807E7D3C..0x807E7D9C` and flips the guard byte
/// `0x80829128`.
///
/// # Original
/// `FUN_80666260`, `0x80666260`, 1116 bytes,
/// `work/ghidra/rel-d_basesNP/export/80666260_FUN_80666260.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four state descriptors and link nodes, writes the shared tuning block
/// the first time the guard byte is zero, and pushes four registry nodes.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - the state strings, four parameter blocks, vtable and guard block are
/// explicit. The first name starts at `0x807E7F48` because the exported symbol
/// includes the leading underscore of the C string (`...+ 1` in the C).
pub unsafe fn register_rubble_states_80666260() {
    register_state_desc(
        crate::platform::rel(0x8082_9034),
        crate::platform::rel(0x807E_7F48),
        crate::platform::rel(0x807E_7FD8),
        crate::platform::rel(0x807E_7EB8),
        crate::platform::rel(0x8066_6720),
        crate::platform::rel(0x8082_9028),
    );
    // observed: 0x806654F0 returns the constant handler 0x80377A04.
    platform::write_u32(crate::platform::rel(0x8082_9034) + 0x30, call0_ret(crate::platform::rel(0x8066_54F0)));

    register_state_desc(
        crate::platform::rel(0x8082_9074),
        crate::platform::rel(0x807E_7F6C),
        crate::platform::rel(0x807E_7FD8),
        crate::platform::rel(0x807E_7EDC),
        crate::platform::rel(0x8066_6720),
        crate::platform::rel(0x8082_9068),
    );
    // observed: 0x80665500 returns the same constant handler 0x80377A04.
    platform::write_u32(crate::platform::rel(0x8082_9074) + 0x30, call0_ret(crate::platform::rel(0x8066_5500)));

    register_state_desc(
        crate::platform::rel(0x8082_90B4),
        crate::platform::rel(0x807E_7F90),
        crate::platform::rel(0x807E_7FD8),
        crate::platform::rel(0x807E_7F00),
        crate::platform::rel(0x8066_6720),
        crate::platform::rel(0x8082_90A8),
    );
    // observed: 0x80665510 returns the same constant handler 0x80377A04.
    platform::write_u32(crate::platform::rel(0x8082_90B4) + 0x30, call0_ret(crate::platform::rel(0x8066_5510)));

    register_state_desc(
        crate::platform::rel(0x8082_90F4),
        crate::platform::rel(0x807E_7FB4),
        crate::platform::rel(0x807E_7FD8),
        crate::platform::rel(0x807E_7F24),
        crate::platform::rel(0x8066_6720),
        crate::platform::rel(0x8082_90E8),
    );
    // observed: 0x80665520 returns the same constant handler 0x80377A04.
    platform::write_u32(crate::platform::rel(0x8082_90F4) + 0x30, call0_ret(crate::platform::rel(0x8066_5520)));

    if platform::read_u8(crate::platform::rel(0x8082_9128)) == 0 {
        platform::write_u32(crate::platform::rel(0x807E_7D3C), platform::read_u32(crate::platform::rel(0x807C_8C58)));
        platform::write_u32(crate::platform::rel(0x807E_7D40), platform::read_u32(crate::platform::rel(0x807C_8C58)));
        platform::write_u32(crate::platform::rel(0x807E_7D44), platform::read_u32(crate::platform::rel(0x807C_8C58)));
        platform::write_u32(crate::platform::rel(0x807E_7D48), platform::read_u32(crate::platform::rel(0x807C_8C80)));
        platform::write_u32(crate::platform::rel(0x807E_7D4C), platform::read_u32(crate::platform::rel(0x807C_8C80)));
        // observed: the three 600s are two-byte stores (addresses 0x50/52/54).
        platform::write_u16(crate::platform::rel(0x807E_7D50), 600);
        platform::write_u16(crate::platform::rel(0x807E_7D52), 600);
        platform::write_u16(crate::platform::rel(0x807E_7D54), 600);
        platform::write_u32(crate::platform::rel(0x807E_7D70), platform::read_u32(crate::platform::rel(0x807C_8C84)));
        platform::write_u32(crate::platform::rel(0x807E_7D74), platform::read_u32(crate::platform::rel(0x807C_8C54)));
        platform::write_u32(crate::platform::rel(0x807E_7D78), platform::read_u32(crate::platform::rel(0x807C_8C54)));
        platform::write_u32(crate::platform::rel(0x807E_7D7C), platform::read_u32(crate::platform::rel(0x807C_8C88)));
        platform::write_u32(crate::platform::rel(0x807E_7D80), platform::read_u32(crate::platform::rel(0x807C_8C84)));
        platform::write_u32(crate::platform::rel(0x807E_7D84), platform::read_u32(crate::platform::rel(0x807C_8C54)));
        // observed: 0x5DC == 1500, again stored as three adjacent u16 words.
        platform::write_u16(crate::platform::rel(0x807E_7D8C), 0x5DC);
        platform::write_u16(crate::platform::rel(0x807E_7D8E), 0x5DC);
        platform::write_u16(crate::platform::rel(0x807E_7D90), 0x5DC);
        platform::write_u32(crate::platform::rel(0x807E_7D94), platform::read_u32(crate::platform::rel(0x807C_8C8C)));
        platform::write_u32(crate::platform::rel(0x807E_7D98), platform::read_u32(crate::platform::rel(0x807C_8C90)));
        platform::write_u32(crate::platform::rel(0x807E_7D9C), platform::read_u32(crate::platform::rel(0x807C_8C58)));
        platform::write_u8(crate::platform::rel(0x8082_9128), 1);
    }
}

/// Destroys one registered `daBossKoopaRubble_c` state object.
///
/// # Original
/// `FUN_80666720`, `0x80666720`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80666720_FUN_80666720.c`.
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
/// high - every rubble-state registration passes this callback.
pub unsafe fn destroy_rubble_state_80666720(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Loads the `obj_rubble` model with the pane selected by the low nibble of
/// the actor flags at `+0x4`.
///
/// # Original
/// `FUN_80665620`, `0x80665620`, 204 bytes,
/// `work/ghidra/rel-d_basesNP/export/80665620_FUN_80665620.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_obj_rubble_807e7cf4` from `s_g3d_obj_rubble_brres_807e7cdc`; pane 0
/// is `obj_rubble_m`, pane 1 is `obj_rubble_l`, and any other value uses the
/// unnamed string at `0x807E7D20`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - the model names and pane selection are explicit.
pub unsafe fn load_rubble_model_80665620(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBossKoopaRubble::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_7CF4u32),
        crate::platform::rel(0x807E_7CDCu32)
    );
    DaBossKoopaRubble::at(actor).set_res_file(resource);

    let variant = platform::read_u32(actor + 4) & 0xF;
    let pane: u32 = if variant == 0 {
        crate::platform::rel(0x807E_7D00)
    } else if variant == 1 {
        crate::platform::rel(0x807E_7D10)
    } else {
        // unknown: the pane name at 0x807E7D20 is not printed by Ghidra.
        crate::platform::rel(0x807E_7D20)
    };
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, actor + DaBossKoopaRubble::OFFSET_RES_FILE, pane);
    abi_call6!(
        0x8016_A3A0,
        actor + DaBossKoopaRubble::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaBossKoopaRubble::OFFSET_ALLOCATOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaBossKoopaRubble::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaBossKoopaRubble::OFFSET_ALLOCATOR);
}

/// Allocates and constructs the `0x530`-byte transform actor.
///
/// # Original
/// - Ghidra: `FUN_80665440` at `0x80665440` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665440_FUN_80665440.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator refuses.
///
/// # Side effects
/// Installs vtable `0x807E7DA8` at `+0x60`, builds the collision block at
/// `+0x3D0`, clears `+0x3EC`, builds the transform at `+0x3F0`, builds the
/// `0x802D7AA0` interface at `+0x404` and installs `0x80310ED8` over it, and
/// clears the six words/bytes at `+0x518..+0x528`.
///
/// # Safety
/// Must run on the target allocator with the four constructors available.
///
/// # Confidence
/// high - every call, offset, vtable and zero store is literal.
pub unsafe fn da_boss_koopa_rubble_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x530) as usize;
    if actor != 0 {
        // observed: Ghidra drops 0x80066FC0's `this`.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaBossKoopaRubble::OFFSET_VPTR, crate::platform::rel(0x807E_7DA8));

        abi_call1!(0x8006_9020, actor + DaBossKoopaRubble::OFFSET_ALLOCATOR);
        DaBossKoopaRubble::at(actor).set_res_file(0);
        abi_call1!(0x8016_A2F0, actor + DaBossKoopaRubble::OFFSET_MODEL);
        // unknown: 0x802D7AA0 constructs the embedded interface object.
        abi_call1!(0x802D_7AA0, actor + DaBossKoopaRubble::OFFSET_EFFECT);

        DaBossKoopaRubble::at(actor).set_unk_518(0);
        DaBossKoopaRubble::at(actor).set_unk_51c(0);
        DaBossKoopaRubble::at(actor).set_unk_520(0);
        DaBossKoopaRubble::at(actor).set_unk_521(0);
        DaBossKoopaRubble::at(actor).set_unk_524(0);
        DaBossKoopaRubble::at(actor).set_unk_528(0);
        DaBossKoopaRubble::at(actor).set_effect(0x8031_0ED8);
    }
    actor
}

/// Rebuilds the `0x530`-byte actor's model transform from its position.
///
/// # Original
/// - Ghidra: `FUN_80665750` at `0x80665750` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665750_FUN_80665750.c`
///
/// # Arguments
/// * `actor` - live `0x530`-byte actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the transform at `+0x3F0` into `+0xDC`, reads the world position
/// through `0x8006CED0`, adjusts the position/angle pair with `0x80064AF0`,
/// builds the matrix at `+0x7C` with `0x801C0BD0`, applies the three rotation
/// components and hands the matrix back to `+0x3F0`.
///
/// # Safety
/// `actor` must be live and its transform at `+0x3F0` initialised.
///
/// # Confidence
/// medium - every call and offset is literal; `0x8006CED0` has no export, so
/// its role as "world position" is `// inferred:` from the destination.
pub unsafe fn rebuild_rubble_transform_80665750(actor: usize) {
    abi_call2!(0x8016_A150, actor + DaBossKoopaRubble::OFFSET_MODEL, actor + DBaseActor::OFFSET_SCALE);

    // unknown: 0x8006CED0 writes the actor's world position into the vector
    // the C passes first.
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, actor);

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

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaBossKoopaRubble::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806654f0` at `0x806654F0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806654f0_FUN_806654f0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806654f0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80665500` at `0x80665500` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665500_FUN_80665500.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80665500() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80665510` at `0x80665510` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665510_FUN_80665510.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80665510() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80665520` at `0x80665520` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665520_FUN_80665520.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80665520() -> u32 {
    0x8037_7A04
}

/// Compares the part of `name` after the first `:` with the object's own name.
///
/// Same body as [`compare_name_suffix_806628d0`]; this is the third of five copies in the
/// `0x8066` block.
///
/// # Original
/// - Ghidra: `FUN_80666940` at `0x80666940` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666940_FUN_80666940.c`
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
pub unsafe fn compare_name_suffix_80666940(object: usize, name: usize) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };

    let own_name = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail) == 0
}

/// Walks the `+0x30` child chain and returns the parent of the first match.
///
/// # Original
/// - Ghidra: `FUN_80666860` at `0x80666860` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666860_FUN_80666860.c`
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
pub unsafe fn find_ancestor_with_child_80666860(node: usize) -> usize {
    let mut current = node;
    // observed: five unrolled probe/advance steps, then the self-recursive tail.
    for _ in 0..5 {
        let child = Rec80666860Current::at(current).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = Rec80666860Current::at(current).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x8066_6860u32), || find_ancestor_with_child_80666860(current))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80666a00` at `0x80666A00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666a00_FUN_80666a00.c`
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
/// - Ghidra: `FUN_80666a00` at `0x80666A00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666a00_FUN_80666a00.c`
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
pub unsafe fn call_interface_slot_18_80666a00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80666a30` at `0x80666A30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666a30_FUN_80666a30.c`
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
/// - Ghidra: `FUN_80666a30` at `0x80666A30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80666a30_FUN_80666a30.c`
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
pub unsafe fn call_interface_slot_24_80666a30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
