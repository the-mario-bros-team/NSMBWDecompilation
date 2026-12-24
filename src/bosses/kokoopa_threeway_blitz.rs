//! `daKokoopaThreewayBlitz_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806ba530Entry};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DaKokoopaThreewayBlitz};
use crate::game::layouts::{DBaseActor};
use crate::game::bases::*;


/// Runs the `0x8006CD40` frame reset, the position call and the ground test.
///
/// # Original
/// - Ghidra: `FUN_806ba660` at `0x806BA660` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba660_FUN_806ba660.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40`, [`forward_to_fireball_register_hit_effects_806ba630`], then [`check_unit_at_position_806ba5e0`]; when the ground
/// test succeeds it calls the generic teardown `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live and its collision data valid.
///
/// # Confidence
/// high - `r31` preserves the actor across all three calls, and the single
/// branch is the `check_unit_at_position_806ba5e0` result test.
pub unsafe fn da_kokoopa_threeway_blitz_execute_state_move(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    forward_to_fireball_register_hit_effects_806ba630(actor);
    if platform::in_frame(crate::platform::rel(0x806B_A5E0u32), || check_unit_at_position_806ba5e0(actor)) != 0 {
        abi_call1!(0x8016_2510, actor);
    }
}


/// Allocates and constructs the `0x3D8`-byte actor with vtable `0x807F6440`.
///
/// # Original
/// `FUN_806BA300`, `0x806ba300`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ba300_FUN_806ba300.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None. The allocator and constructors are called by absolute address.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x3D8` bytes, runs the base constructor `0x80066FC0`, installs
/// vtable `0x807F6440` at `+0x60` and clears the `+0x3D0` accessor word.
///
/// # Safety
/// Requires the main.dol allocator and actor base constructor to be available.
///
/// # Confidence
/// high - allocation size, vtable and the cleared word are explicit. The class
/// name is `// unknown:`.
pub unsafe fn da_kokoopa_threeway_blitz_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3D8) as usize;
    if actor != 0 {
        // observed: Ghidra prints no argument for 0x80066FC0; its body writes
        // through the object pointer that remains in r3.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaKokoopaThreewayBlitz::OFFSET_VPTR, crate::platform::rel(0x807F_6440));
        DaKokoopaThreewayBlitz::at(actor).set_unk_3d0(0);
    }
    actor
}

/// Reports a valid hit against the actor's own state-1 target.
///
/// # Original
/// `FUN_806BA530`, `0x806ba530`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ba530_FUN_806ba530.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `record` - collision record; `+0x04` is the owner actor.
/// * `entry` - collision entry; `+0x04` is the other actor and `+0x2D` the
///   hit type.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the other actor's `+0x38C` byte is `1` and the hit type is not `0x0B`,
/// calls the other actor's `+0x60` virtual `+0x3F4` with `(other, owner, 0)`
/// and then [`set_parent_flag_780_806ba5a0`] (whose body ignores the owner argument).
///
/// # Safety
/// Both actors must be live; `record + 4` must be the owner.
///
/// # Confidence
/// high - both gates and the virtual call are explicit.
pub unsafe fn report_valid_hit_806ba530(record: usize, entry: usize) {
    let other = Rec806ba530Entry::at(entry).unk_4() as usize;
    if DActor::at(other).kind() == 1 && Rec806ba530Entry::at(entry).unk_2d() != 0x0B {
        let owner = platform::read_u32(record + 4);
        let function = actor_method(other, 0x3F4);
        abi_call3!(function, other, owner, 0);
        // observed: the owner travels in `r3` and `0x80162590` reads its
        // `+0x10` payload to find the local player.
        platform::in_frame(crate::platform::rel(0x806B_A5A0u32), || set_parent_flag_780_806ba5a0(owner as usize));
    }
}

/// Marks the local player as available again.
///
/// # Original
/// `FUN_806BA5A0`, `0x806ba5a0`, 60 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ba5a0_FUN_806ba5a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `owner` - object whose `+0x10` payload names the local player; the caller
///   `0x806BA530` passes the word it read from its record's `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When a player exists and its `+0x390` byte is zero, stores `1` at
/// `player + 0x780`.
///
/// # Safety
/// The player manager must be initialised.
///
/// # Confidence
/// high - the null gate, state byte and store are explicit; the receiver is the
/// untouched `r3` of `work/rel-d_basesNP` (`mr r3,r31` at `0x806BA57C`).
pub unsafe fn set_parent_flag_780_806ba5a0(owner: usize) {
    let player = abi_call1!(0x8016_2590, owner) as usize;
    if player != 0 && platform::read_u8(player + DActor::OFFSET_UNK_390) == 0 {
        DActor::at(player).set_unk_780(1);
    }
}

/// Tests whether the actor is on the ground below the current position.
///
/// # Original
/// `FUN_806BA5E0`, `0x806ba5e0`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ba5e0_FUN_806ba5e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC`, height `+0xB0`.
///
/// # Returns
/// `1` when the ground query succeeds and does not report bit `0x8000`,
/// otherwise `0`.
///
/// # Side effects
/// Calls `0x80070BA0(x, y, 0)`; no memory is written.
///
/// # Safety
/// `actor` must be live and the ground query initialised.
///
/// # Confidence
/// high - the two float loads, selector and mask are explicit.
pub unsafe fn check_unit_at_position_806ba5e0(actor: usize) -> u32 {
    let result = call_f32x2_u32(
        0x8007_0BA0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        0,
    );
    if result == 0 || (result & 0x8000) != 0 {
        0
    } else {
        1
    }
}

/// Tail-calls the `+0xAC` position through `0x800944F0`.
///
/// # Original
/// - Ghidra: `FUN_806ba630` at `0x806BA630` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba630_FUN_806ba630.c`
///
/// # Arguments
/// * `actor` - live actor whose position starts at `+0xAC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects; the body only adds `0xAC`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - `addi r3,r3,0xAC` and the tail `b` are literal, but the export
/// truncates and `0x800944F0` is address-only.
pub unsafe fn forward_to_fireball_register_hit_effects_806ba630(actor: usize) -> u32 {
    abi_call1!(0x8009_44F0, actor + DBaseActor::OFFSET_POS)
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806ba820` at `0x806BA820` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba820_FUN_806ba820.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0`, and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x8015_F800`.
///
/// # Confidence
/// high - identical word sequence to [`s_f_state_virtual_id_da_kazan_mgr_destruct`]; the `bl` displacements
/// resolve to `0x8015_F800` and `0x802B_9280`.
pub unsafe fn delete_destructor_806ba820(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ba940` at `0x806BA940` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba940_FUN_806ba940.c`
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
/// - Ghidra: `FUN_806ba940` at `0x806BA940` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba940_FUN_806ba940.c`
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
pub unsafe fn call_interface_slot_18_806ba940(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ba970` at `0x806BA970` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba970_FUN_806ba970.c`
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
/// - Ghidra: `FUN_806ba970` at `0x806BA970` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba970_FUN_806ba970.c`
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
pub unsafe fn call_interface_slot_24_806ba970(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// State `Move`, entry: tail call of `0x806BA460`.
///
/// # Original
/// - Address: `0x806BA640` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_kokoopa_threeway_blitz_initialize_state_move(this: usize) {
    crate::rel_hand::batch_18::set_velocity_806ba460(this);
}
