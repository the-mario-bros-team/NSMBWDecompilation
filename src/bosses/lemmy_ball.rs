//! `daLemmyBall_c`: 30 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806c5b80Current, RecGlobal80429e00};
use crate::bosses::boss::object_method;
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DBaseActor, DaLemmyBall};
use crate::game::bases::*;


/// Starts the clip of the first sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c43d0` at `0x806c43d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c43d0_FUN_806c43d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x880`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the bone through `0x8023A0B0`, binds clip slot `1` through
/// `0x801651F0`, applies rates `0x807CB054`/`0x807CB050`, and sets `+0x6F8`.
///
/// # Safety
/// `+0x880` must hold a valid bone name and the clip/model handles must be live.
///
/// # Confidence
/// medium - the call sequence is literal; the `+0x880` role as a bone-name
/// word is `// inferred:` from `0x8023A0B0`'s use in the loaders.
pub unsafe fn da_lemmy_ball_initialize_state_attack_st(actor: usize) {
    let bone = DaLemmyBall::at(actor).bone_attack_st();
    let model = abi_call2!(0x8023_A0B0, actor + DaLemmyBall::OFFSET_RES_FILE, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + DaLemmyBall::OFFSET_CHR_ANIM,
        actor + DaLemmyBall::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B054)),
        (actor + DaLemmyBall::OFFSET_MODEL) as u32,
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    DaLemmyBall::at(actor).set_attack_active(1);
}

/// Destroys the second actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4460` at `0x806c4460` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4460_FUN_806c4460.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`update_actor_and_reset_speed_y_806c40d0`].
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`update_actor_and_reset_speed_y_806c40d0`]; only the class differs.
pub unsafe fn da_lemmy_ball_execute_state_attack_st(actor: usize) {
    actor_method0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B028))));
    }
}

/// Starts the clip of the second sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c44d0` at `0x806c44d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c44d0_FUN_806c44d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x884`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds clip slot `0` (unlike [`da_lemmy_ball_initialize_state_attack_st`]) and applies the rates
/// `0x807CB04C`/`0x807CB050`.
///
/// # Safety
/// `+0x884` must hold a valid bone name and the handles must be live.
///
/// # Confidence
/// medium - the differing bone slot and clip index are literal; the bone-name
/// role is `// inferred:`.
pub unsafe fn da_lemmy_ball_initialize_state_attack_search(actor: usize) {
    let bone = DaLemmyBall::at(actor).bone_attack_search();
    let model = abi_call2!(0x8023_A0B0, actor + DaLemmyBall::OFFSET_RES_FILE, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + DaLemmyBall::OFFSET_CHR_ANIM,
        actor + DaLemmyBall::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B04C)),
        (actor + DaLemmyBall::OFFSET_MODEL) as u32,
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    DaLemmyBall::at(actor).set_attack_active(1);
}

/// Destroys the third actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4560` at `0x806c4560` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4560_FUN_806c4560.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`update_actor_and_reset_speed_y_806c40d0`].
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`update_actor_and_reset_speed_y_806c40d0`].
pub unsafe fn da_lemmy_ball_execute_state_attack_search(actor: usize) {
    actor_method0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B028))));
    }
}

/// Starts the clip of the third sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c45d0` at `0x806c45d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c45d0_FUN_806c45d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x888`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds clip slot `1` and applies `0x807CB04C`/`0x807CB050`.
///
/// # Safety
/// `+0x888` must hold a valid bone name and the handles must be live.
///
/// # Confidence
/// medium - the differing bone slot is literal; the bone-name role is
/// `// inferred:`.
pub unsafe fn da_lemmy_ball_initialize_state_attack(actor: usize) {
    let bone = DaLemmyBall::at(actor).bone_attack();
    let model = abi_call2!(0x8023_A0B0, actor + DaLemmyBall::OFFSET_RES_FILE, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + DaLemmyBall::OFFSET_CHR_ANIM,
        actor + DaLemmyBall::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B04C)),
        (actor + DaLemmyBall::OFFSET_MODEL) as u32,
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    DaLemmyBall::at(actor).set_attack_active(1);
}

/// Destroys the fourth actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4660` at `0x806c4660` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4660_FUN_806c4660.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`update_actor_and_reset_speed_y_806c40d0`].
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`update_actor_and_reset_speed_y_806c40d0`].
pub unsafe fn da_lemmy_ball_execute_state_attack(actor: usize) {
    actor_method0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B028))));
    }
}

/// Starts the clip of the fourth sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c46d0` at `0x806c46d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c46d0_FUN_806c46d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x88C`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds clip slot `0` and applies `0x807CB04C`/`0x807CB050`.
///
/// # Safety
/// `+0x88C` must hold a valid bone name and the handles must be live.
///
/// # Confidence
/// medium - the differing bone slot is literal; the bone-name role is
/// `// inferred:`.
pub unsafe fn da_lemmy_ball_initialize_state_attack_end(actor: usize) {
    let bone = DaLemmyBall::at(actor).bone_attack_end();
    let model = abi_call2!(0x8023_A0B0, actor + DaLemmyBall::OFFSET_RES_FILE, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + DaLemmyBall::OFFSET_CHR_ANIM,
        actor + DaLemmyBall::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B04C)),
        (actor + DaLemmyBall::OFFSET_MODEL) as u32,
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + DaLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    DaLemmyBall::at(actor).set_attack_active(1);
}

/// Destroys the fifth actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4760` at `0x806c4760` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4760_FUN_806c4760.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`update_actor_and_reset_speed_y_806c40d0`]. This class has no matching clip starter in
/// the recorded range, so it may not use the `+0x540` model set.
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`update_actor_and_reset_speed_y_806c40d0`].
pub unsafe fn da_lemmy_ball_execute_state_attack_end(actor: usize) {
    actor_method0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B028))));
    }
}

/// Resets one ball actor onto its per-character starting pose.
///
/// # Original
/// - Ghidra: `FUN_806c49e0` at `0x806c49e0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c49e0_FUN_806c49e0.c`
///
/// # Arguments
/// * `actor` - live ball actor; character byte `+0x348`, speeds `+0xE8`/
///   `+0xEC`/`+0xF8`, angle `+0x114`, animation `+0x5E0`, latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the current player's character byte (or draws one with `0x800B2EE0`
/// when no player exists), selects the `+0xE8` speed from the four-word table
/// at `0x807CB060`, writes the three constants, releases `+0x5E0`, clears
/// `+0x6F8` and runs class virtual `+0x98`.
///
/// # Safety
/// `actor` must be live; `+0x348` must index the four-entry table.
///
/// # Confidence
/// high - every table read and store is literal; `+0x348` is `// inferred:` to
/// be the character byte from the identical copy at [`tick_ball_and_spawn_ice_806c3da0`]'s family.
pub unsafe fn da_lemmy_ball_initialize_state_fall(actor: usize) {
    let player = abi_call1!(0x8016_2590, actor) as usize;
    if player == 0 {
        let drawn = abi_call1!(0x800B_2EE0, 2) as u8;
        DActor::at(actor as usize).set_facing(drawn);
    } else {
        DActor::at(actor as usize).set_facing(DActor::at(player).facing());
    }

    let variant = DActor::at(actor as usize).facing() as usize;
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B060) + variant * 4)));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B068))));
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B03C))));
    DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B040))));
    abi_call1!(0x8007_F950, actor + DaLemmyBall::OFFSET_BG_COLLISION_5E0);
    DaLemmyBall::at(actor).set_attack_active(0);
    actor_method0(actor, 0x98);
}

/// Retires a ball actor once it falls below the stage floor.
///
/// # Original
/// - Ghidra: `FUN_806c4aa0` at `0x806c4aa0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4aa0_FUN_806c4aa0.c`
///
/// # Arguments
/// * `actor` - live ball actor; height `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the shared teardown `0x8006CDE0` and `0x800955F0`, then calls the
/// release `0x80162510` when `0x807CB06C + y` is below the floor height stored
/// in the `main.dol` state block at `0x80429E00` (`+0x3C` minus `+0x44`).
///
/// # Safety
/// `actor` must be live; the `main.dol` camera/floor block must be readable.
///
/// # Confidence
/// medium - the comparison is literal, but the export prints `0x8006CDE0`
/// without arguments (dropped prototype) and the meaning of the two floor
/// floats is `// inferred:`.
pub unsafe fn da_lemmy_ball_execute_state_fall(actor: usize) {
    // observed: Ghidra drops the argument at this call site.
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);

    let height = platform::read_f32(crate::platform::rel(0x807C_B06C)) + DBaseActor::at(actor as usize).pos().y();
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let floor = RecGlobal80429e00::at(scene).unk_3c()
        - RecGlobal80429e00::at(scene).unk_44();
    if height < floor {
        abi_call1!(0x8016_2510, actor);
    }
}


// ---------------------------------------------------------------------------
// `boss_lemmy_ashiba` helper tail (0x806C59D0..0x806C6770)
// ---------------------------------------------------------------------------

/// Destroys one registered state object of the Lemmy axle family.
///
/// # Original
/// - Ghidra: `FUN_806c59d0` at `0x806c59d0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c59d0_FUN_806c59d0.c`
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
/// high - the standard registered-state destructor shape is literal.
pub unsafe fn destroy_state_object_806c59d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys the sibling registered state object of the Lemmy axle family.
///
/// # Original
/// - Ghidra: `FUN_806c5a30` at `0x806c5a30` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5a30_FUN_806c5a30.c`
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
/// high - identical to [`destroy_state_object_806c59d0`]; only the owning descriptor differs.
pub unsafe fn destroy_state_object_806c5a30(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the `boss_lemmy_ashiba` interface object.
///
/// # Original
/// - Ghidra: `FUN_806c5a90` at `0x806c5a90` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5a90_FUN_806c5a90.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The static interface object at `0x8082C43C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The REL data section must be loaded.
///
/// # Confidence
/// high - the body is one constant address.
pub unsafe fn get_static_8082c43c_806c5a90() -> u32 {
    crate::platform::rel(0x8082_C43C)
}

/// Walks the axle's `+0x30` child chain until a child reports itself active.
///
/// # Original
/// - Ghidra: `FUN_806c5b80` at `0x806c5b80` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5b80_FUN_806c5b80.c`
///
/// # Arguments
/// * `node` - first object of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero on virtual slot `+0x0C`, or the last
/// node in the chain.
///
/// # Side effects
/// One virtual call per node.
///
/// # Safety
/// Every `+0x30` link on the walked prefix must be live.
///
/// # Confidence
/// high - the export is the same five-fold unrolled recursion as
/// [`find_chain_node_806c0970`]; the loop form is exact.
pub unsafe fn find_chain_node_806c5b80(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = Rec806c5b80Current::at(current).unk_30() as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = Rec806c5b80Current::at(current).unk_30() as usize;
    }
}

/// Compares two axle object names after their first `:` separator.
///
/// # Original
/// - Ghidra: `FUN_806c5c60` at `0x806c5c60` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5c60_FUN_806c5c60.c`
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - NUL-terminated name to compare.
///
/// # Returns
/// `true` when both suffixes match.
///
/// # Side effects
/// Two string scans and one virtual call.
///
/// # Safety
/// Both strings must be NUL-terminated; `object` must have a live vtable.
///
/// # Confidence
/// medium - the body matches [`compare_object_name_806c0a50`] literally; the helper identities
/// are inferred from the argument order.
pub unsafe fn compare_object_name_806c5c60(object: usize, name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name as usize };

    let own_name = abi_call1!(object_method(object, 0x20), object);
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail as u32) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c5d20` at `0x806C5D20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5d20_FUN_806c5d20.c`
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
pub unsafe fn call_interface_slot_18_806c5d20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c5d50` at `0x806C5D50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5d50_FUN_806c5d50.c`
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
/// - Ghidra: `FUN_806c5d50` at `0x806C5D50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c5d50_FUN_806c5d50.c`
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
pub unsafe fn call_interface_slot_24_806c5d50(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Enters the `wait_ball` state of the Larry actor.
///
/// # Original
/// `FUN_806C3990`, `0x806C3990`, 296 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c3990_FUN_806c3990.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; vtable `+0x60`, interface `+0x394`, model
///   `+0x544`, ball holder `+0x824`, timer `+0x6F4`, latch `+0x6F8`.
///
/// # Returns
/// `1` (the state-handler convention).
///
/// # Side effects
/// Runs virtual `+0x364`, the shared reset `0x806B5180`, binds the
/// `s_wait_ball_807F8130` pointer at `+0x824`, starts the move `0x800757B0`,
/// writes the angle `0x4000`, the constants at `0x807CB028`/`0x807CB03C`/
/// `0x807CB040`, five state words, and selects interface `DAT_8082CC04` or
/// `DAT_8082CD84` from bit 0 of the flags at `+0x4`. Finally runs virtual
/// `+0x2F8`.
///
/// # Safety
/// `actor` must be live and both vtables valid.
///
/// # Confidence
/// high - every store and branch is explicit; the `wait_ball` name comes from
/// the pointer symbol. `// unknown:` `0x806B5180` is not translated because its
/// export is a rejected paired-single reconstruction.
pub unsafe fn init_ball_and_change_state_806c3990(actor: usize) -> u32 {
    actor_method0(actor, 0x364);
    abi_call1!(crate::platform::rel(0x806B_5180), actor);
    abi_call2!(0x8016_A000, actor + DaLemmyBall::OFFSET_MODEL, actor + DaLemmyBall::OFFSET_UNK_834);
    DaLemmyBall::at(actor).set_unk_824(crate::platform::rel(0x807F_8130));
    abi_call5!(
        0x8007_57B0,
        actor + DBaseActor::OFFSET_POS,
        actor + DaLemmyBall::OFFSET_UNK_6C4,
        DActor::at(actor).layer() as u32,
        1,
        0xFFFF_FFFF
    );

    let zero = platform::read_u32(crate::platform::rel(0x807C_B028));
    DBaseActor::at(actor).angle().set_y(0x4000);
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B03C))));
    DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B040))));
    DActor::at(actor).set_facing(1);
    DaLemmyBall::at(actor).set_unk_86c(1);
    DaLemmyBall::at(actor).set_vec_x_bias(f32::from_bits(zero));
    DaLemmyBall::at(actor).set_bg_collision_828(f32::from_bits(zero));
    DaLemmyBall::at(actor).set_bg_collision_82c(f32::from_bits(zero));
    DaLemmyBall::at(actor).set_unk_830(zero);
    DaLemmyBall::at(actor).set_attack_active(1);

    if platform::read_u32(actor + 4) & 1 == 0 {
        DaLemmyBall::at(actor).set_unk_6d0(1);
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_CC04));
    } else {
        DaLemmyBall::at(actor).set_unk_6d0(0);
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_CD84));
    }
    actor_method0(actor, 0x2F8);
    1
}

/// Runs the Larry ball tick and spawns `Wm_le_ballice` when the ball drops.
///
/// # Original
/// `FUN_806C3DA0`, `0x806C3DA0`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c3da0_FUN_806c3da0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; interface `+0x394`, animation `+0x5E0`, ball
///   holder `+0x6FC`, drop timer `+0x6F4`, latch `+0x6F8`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Runs the interface virtual `+0x10`, sets the animation's two rates and
/// advances it, decrements the drop timer, and - when the latch is set and the
/// interface reports `DAT_8082CC44` - emits `Wm_le_ballice` below the actor.
///
/// # Safety
/// `actor` must be live; the ball holder at `+0x6FC` must have a valid vtable.
///
/// # Confidence
/// high - the two rates, the timer, the gate and the spawn call are explicit.
pub unsafe fn tick_ball_and_spawn_ice_806c3da0(actor: usize) -> u32 {
    vmethod0(actor + DaLemmyBall::OFFSET_UNK_394, 0x10);
    call_f32_u32(0x8007_FCE0, DaLemmyBall::at(actor).bg_collision_828(), (actor + DaLemmyBall::OFFSET_BG_COLLISION_5E0) as u32);
    call_f32_u32(0x8007_FD10, DaLemmyBall::at(actor).bg_collision_82c(), (actor + DaLemmyBall::OFFSET_BG_COLLISION_5E0) as u32);
    abi_call1!(0x8007_FDA0, actor + DaLemmyBall::OFFSET_BG_COLLISION_5E0);

    let timer = DaLemmyBall::at(actor).timer();
    if timer > 0 {
        DaLemmyBall::at(actor).set_timer((timer - 1) as i16);
    }

    if (DaLemmyBall::at(actor).attack_active() as u32) != 0 {
        actor_method0(actor, 0x36C);

        let event = vmethod0(actor + DaLemmyBall::OFFSET_UNK_394, 0x28) as usize;
        let vtable = ptr_at(event);
        let compare = ptr_at(vtable + 0x14);
        let hit = abi_call2!(compare, event, crate::platform::rel(0x8082_CC44u32));
        if hit != 0 {
            let mut position = crate::platform::GuestLocal::new( [
                DBaseActor::at(actor).pos().x().to_bits(),
                DBaseActor::at(actor).pos().y().to_bits(),
                DBaseActor::at(actor).pos().z().to_bits(),
            ]);
            let drop = actor_method0_f32(actor, 0x288);
            position[1] = (f32::from_bits(position[1]) - drop).to_bits();

            let holder = actor + DaLemmyBall::OFFSET_SPAWN_HOLDER;
            let holder_vtable = ptr_at(holder);
            let spawn = ptr_at(holder_vtable + 0xA0);
            abi_call6!(
                spawn,
                holder,
                crate::platform::rel(0x807F_81ECu32),
                0,
                position.as_mut_ptr() as u32,
                0,
                0
            );
        }
    }
    1
}

/// Registers the three Larry frame callbacks.
///
/// # Original
/// `FUN_806C3F00`, `0x806C3F00`, 124 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c3f00_FUN_806c3f00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; the callback block is at `+0x5E0`, the rate
///   source is virtual `+0x288`, and the mode byte is at `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8007FB80` with the constant at `0x807CB028` twice, the virtual
/// `+0x288` result, the block at `+0x5E0`, the actor, and the three callbacks
/// `0x806B4A10`/`0x806C3710`/`0x806C3790`; then releases the block with
/// `0x8007F900`.
///
/// # Safety
/// `actor` must be live and the vtable valid.
///
/// # Confidence
/// high - the instruction stream loads `f1`..`f3` and `r3`..`r9`, matching the
/// ten arguments the C prints.
pub unsafe fn set_bg_collision_callbacks_806c3f00(actor: usize) {
    let rate = actor_method0_f32(actor, 0x288);
    let constant = platform::read_f32(crate::platform::rel(0x807C_B028));
    call_f32x3_u32x7(
        0x8007_FB80,
        constant,
        constant,
        rate,
        (actor + DaLemmyBall::OFFSET_BG_COLLISION_5E0) as u32,
        actor as u32,
        crate::platform::rel(0x806B_4A10),
        crate::platform::rel(0x806C_3710),
        crate::platform::rel(0x806C_3790),
        1,
        DActor::at(actor).layer() as u32,
    );
    abi_call1!(0x8007_F900, actor + DaLemmyBall::OFFSET_BG_COLLISION_5E0);
}

// ---------------------------------------------------------------------------
// Four sibling actor classes: registered destructors and clip starters
// (0x806C40D0..0x806C4AA0)
// ---------------------------------------------------------------------------

/// Destroys one actor of the sibling family (first destructor).
///
/// # Original
/// - Ghidra: `FUN_806c40d0` at `0x806c40d0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c40d0_FUN_806c40d0.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`,
///   speed word `+0xEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x360`, the shared teardown `0x8006CDE0`, `0x800955F0`, and
/// `0x80072BC0(+0x1EC)`; when the probe is non-zero it overwrites `+0xEC` with
/// the constant at `0x807CB028`.
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - every call and the conditional store are literal.
pub unsafe fn update_actor_and_reset_speed_y_806c40d0(actor: usize) {
    actor_method0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B028))));
    }
}

/// Notifies both actors when the other one has crossed the x axis.
///
/// The body runs only for a state-1 element. It calls `0x806B4ED0(this, 1)`,
/// computes `*(f32*)(this+0xAC) - *(f32*)(other+0xAC)` and passes
/// `delta <= 0.0` as the third argument of `0x806C3790` (which ignores it).
///
/// # Original
/// - Ghidra: `FUN_806c3710` at `0x806C3710` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3710_FUN_806c3710.c`
///
/// # Arguments
/// * `this` - owner actor with its x at `+0xAC`.
/// * `other` - actor with state byte `+0x38C` and x at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two calls when the state byte is `1`.
///
/// # Safety
/// Both actors must be live; `0x806C3790` must accept the pair.
///
/// # Confidence
/// medium - the gate, the subtraction and the `clz` sign test are literal; the
/// role of the flag is inferred from the callee's own gate.
pub unsafe fn handle_contact_with_kind1_806c3710(this: usize, other: usize) {
    if DActor::at(other).kind() == 1 {
        abi_call2!(crate::platform::rel(0x806B_4ED0), this, 1u32);
        let delta = DBaseActor::at(this).pos().x() - DBaseActor::at(other).pos().x();
        // observed: `mfcr`/`rlwinm 2,31,31` isolates CR0[GT], so the flag is 1
        // exactly when the delta is not positive.
        let flag = (delta <= 0.0) as u32;
        abi_call3!(crate::platform::rel(0x806C_3790), this, other, flag);
    }
}

/// Returns the shared state descriptor at `0x80377A04`.
///
/// This is a second, identical getter in the `0x806C39xx` descriptor cluster.
///
/// # Original
/// - Ghidra: `FUN_806c3920` at `0x806C3920` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3920_FUN_806c3920.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Safety
/// No memory is touched; the address is a descriptor, not a function.
///
/// # Confidence
/// high - all three words are literal.
pub unsafe fn return_data_80377a04_806c3920() -> usize {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c3930` at `0x806C3930` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3930_FUN_806c3930.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806c3930() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c3940` at `0x806C3940` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3940_FUN_806c3940.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806c3940() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c3950` at `0x806C3950` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3950_FUN_806c3950.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806c3950() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c3960` at `0x806C3960` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3960_FUN_806c3960.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806c3960() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c3970` at `0x806C3970` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3970_FUN_806c3970.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806c3970() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c3980` at `0x806C3980` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c3980_FUN_806c3980.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806c3980() -> u32 {
    0x8037_7A04
}

/// Applies a slope reaction from `other` onto this actor's motion.
///
/// # Original
/// - Ghidra: `FUN_806c3790` at `0x806C_3790` (388 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c3790_FUN_806c3790.c`
///
/// # Arguments
/// * `this` - actor under test; `+0x60` vtable, motion word `+0x6C4`,
///   ground limit `+0x898`, position `+0xAC`.
/// * `other` - reference actor; state byte `+0x38C`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806B4ED0`, `0x80170980`, the virtual slots `+0x2A0`/`+0x294`/`+0x2B8`,
/// `0x806B4F40`, and finally `other`'s virtual `+0x3FC` with the derived pair.
///
/// # Safety
/// Both actors must be live and their `+0x60` vtables valid.
///
/// # Confidence
/// medium - every offset and constant (`0x807C_B028` = 0.0,
/// `0x807C_B02C` = 10.0) is literal, and the A-form operands were re-read from
/// the words (`0xEC2100B2` is `fmuls f1,f1,f2`, `0xEC00082A` is
/// `fadds f0,f0,f1`) rather than trusted from the export. The intermediate
/// vector's meaning is `// inferred:` from the normalize call and the clamps.
pub unsafe fn bounce_player_away_806c3790(this: usize, other: usize) {
    if DActor::at(other).kind() != 1 {
        return;
    }

    abi_call2!(crate::platform::rel(0x806B_4ED0), this, 0);
    let dx = DBaseActor::at(other).pos().x() - DBaseActor::at(this).pos().x();
    let dy = DBaseActor::at(other).pos().y() - DBaseActor::at(this).pos().y();
    let zero = platform::read_f32(crate::platform::rel(0x807C_B028));
    let mut vector = crate::platform::GuestLocal::new( [dx, if dy > zero { dy } else { zero }, zero]);
    abi_call1!(0x8017_0980, vector.as_mut_ptr() as u32);

    let base = DaLemmyBall::at(this).unk_6c4();
    let gain = actor_method0_f32(this, 0x2A0);
    vector[1] += gain * (DBaseActor::at(other).pos().y() - base);

    let scale = actor_method0_f32(this, 0x294);
    vector[0] *= scale;
    vector[1] *= scale;
    vector[2] *= scale;

    let ground = DaLemmyBall::at(this).vec_x_bias();
    if vector[0] * ground > zero {
        vector[0] += ground;
    }
    let limit = platform::read_f32(crate::platform::rel(0x807C_B02C)); // 10.0
    if vector[1] > limit {
        vector[1] = limit;
    }

    actor_method0(this, 0x2B8);
    let kinematic = abi_call1!(crate::platform::rel(0x806B_4F40), this);
    let slot = actor_method(other, 0x3FC);
    call_f32x2_u32x4(slot, vector[1], vector[0], other as u32, 1, kinematic, 0);
}
