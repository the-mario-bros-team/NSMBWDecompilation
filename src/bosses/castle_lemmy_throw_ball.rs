//! `daCastleLemmyThrowBall_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806730d0Interface, Rec80673170Interface, Rec80673210Interface, Rec80673ba0Current};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor, DaCastleLemmyThrowBall};
use crate::game::bases::*;


/// Registers the single `daCastleLemmyThrowBall_c` state.
///
/// The body first initialises a small context object at `0x80829CEC` and links
/// it with destructor `0x80672B20`, then builds a six-element array of
/// `0x28`-byte elements at `0x80829D18` using the shared Lemmy element helpers
/// `0x80672B90`/`0x80672BE0`. After the class-name node it registers the
/// `Move` state at `0x80829E14` and stores the handler getter's result at
/// descriptor `+0x30`.
///
/// # Original
/// `FUN_80673830`, `0x80673830`, 416 bytes,
/// `work/ghidra/rel-d_basesNP/export/80673830_FUN_80673830.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the context object, builds the element array, and pushes one state
/// node plus two auxiliary registry nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - the class/state string, vtable and array builder are explicit; the
/// class-name callback `0x806739D0` is kept as `// unknown:`.
pub unsafe fn register_throw_ball_state_80673830() {
    platform::write_u32(crate::platform::rel(0x8082_9CF8), 0x8035_0068);
    platform::write_u32(crate::platform::rel(0x8082_9CF4), crate::platform::rel(0x8082_9CF8));
    platform::write_u32(crate::platform::rel(0x8082_9CF0), 0);
    platform::write_u32(crate::platform::rel(0x8082_9CFC), crate::platform::rel(0x8082_9CEC));
    platform::write_u32(crate::platform::rel(0x8082_9D00), 0);
    platform::write_u32(crate::platform::rel(0x8082_9D04), 0);
    platform::write_u32(crate::platform::rel(0x8082_9CEC), crate::platform::rel(0x807E_A5B0));

    push_registry_node_80600160(crate::platform::rel(0x8082_9CEC), crate::platform::rel(0x8067_2B20), crate::platform::rel(0x8082_9CE0));

    // observed: six elements of 0x28 bytes, reusing the Lemmy element
    // constructor/destructor pair from `0x80672500`.
    abi_call5!(
        0x802D_C9A0,
        crate::platform::rel(0x8082_9D18u32),
        crate::platform::rel(0x8067_2B90u32),
        crate::platform::rel(0x8067_2BE0u32),
        0x28,
        6
    );

    // unknown: 0x806739D0 has no exported body; it is the class-name node
    // callback and receives `(0, 0xFFFFFFFF)` on teardown.
    push_registry_node_80600160(0, crate::platform::rel(0x8067_39D0), crate::platform::rel(0x8082_9D08));

    let handler = get_static_8082c47c_80673ab0();
    register_state_desc(
        crate::platform::rel(0x8082_9E14),
        crate::platform::rel(0x807E_A960), // daCastleLemmyThrowBall_c::StateID_Move
        crate::platform::rel(0x807E_A988),
        crate::platform::rel(0x807E_A93C),
        crate::platform::rel(0x8067_3A50),
        crate::platform::rel(0x8082_9E08),
    );
    platform::write_u32(crate::platform::rel(0x8082_9E14) + 0x30, handler);
}

/// Destroys one registered `daCastleLemmyThrowBall_c` state object.
///
/// # Original
/// `FUN_80673a50`, `0x80673A50`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80673a50_FUN_80673a50.c`.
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
pub unsafe fn destroy_state_object_80673a50(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the shared `daCastleLemmyThrowBall_c` handler object at `0x8082C47C`.
///
/// # Original
/// `FUN_80673ab0`, `0x80673AB0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/80673ab0_FUN_80673ab0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The address `0x8082C47C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single address return.
pub unsafe fn get_static_8082c47c_80673ab0() -> u32 {
    crate::platform::rel(0x8082_C47C)
}

/// Allocates `0x6F8` bytes and constructs a smaller sibling actor.
///
/// The body is the common actor prelude without the multi-interface tail:
/// base constructor, wrapper at `+0x524`, animation at `+0x544`, clip at
/// `+0x584` (`0x807E3E98`), `+0x5E0` and `+0x6DC`, ending with vtable
/// `0x807EA610` at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_80673020` at `0x80673020` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673020_FUN_80673020.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x6F8` bytes and initialises five NW4R sub-objects.
///
/// # Safety
/// The allocator and NW4R constructors must be ready.
///
/// # Confidence
/// high - the allocation size, vtables and offsets are literal.
pub unsafe fn da_castle_lemmy_throw_ball_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x6F8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DaCastleLemmyThrowBall::OFFSET_VPTR, crate::platform::rel(0x807F_5880));
        abi_call1!(0x8006_9020, object + DaCastleLemmyThrowBall::OFFSET_ALLOCATOR);
        DaCastleLemmyThrowBall::at(object).set_unk_540(0);
        abi_call1!(0x8016_9CD0, object + DaCastleLemmyThrowBall::OFFSET_MODEL);
        abi_call1!(0x8016_8D10, object + DaCastleLemmyThrowBall::OFFSET_ANIM);
        DaCastleLemmyThrowBall::at(object).set_anim(crate::platform::rel(0x807E_3E98));
        abi_call1!(0x8007_F7A0, object + DaCastleLemmyThrowBall::OFFSET_BG_COLLISION);
        DaCastleLemmyThrowBall::at(object).set_unk_6cc(0);
        DaCastleLemmyThrowBall::at(object).set_unk_6d0(0);
        abi_call1!(0x800E_8130, object + DaCastleLemmyThrowBall::OFFSET_UNK_6DC);
        platform::write_u32(object + DaCastleLemmyThrowBall::OFFSET_VPTR, crate::platform::rel(0x807E_A610));
    }
    object
}

/// Player-event handler for the first sibling actor action.
///
/// For a player in state `1` it forwards to `0x806B4A10`; for state `3` it
/// queries the `0x80358584` tag through the player interface at `+0x394` and,
/// when present, calls the actor's virtual `+0xD4` with `0x8082C4FC`.
///
/// # Original
/// - Ghidra: `FUN_806730d0` at `0x806730d0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806730d0_FUN_806730d0.c`
///
/// # Arguments
/// * `this` - actor built by [`da_castle_lemmy_throw_ball_c_class_init`].
/// * `player` - event player object; `+0x38C` is its state byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x806B4A10` or the actor virtual `+0xD4`.
///
/// # Safety
/// Both objects must be live and the vtable slots valid.
///
/// # Confidence
/// medium - the state switch and tag lookup are literal; the `0x806B4A10`
/// signature comes from its own export, and the vtable arguments are inferred.
pub unsafe fn handle_player_event_806730d0(this: usize, player: usize) {
    let state = DActor::at(player).kind();
    if state == 1 {
        abi_call2!(crate::platform::rel(0x806B_4A10), this, player);
    } else if state == 3 {
        let interface = (DBaseActor::at(player).unk_394() as u32) as usize;
        let target = abi_call1!(
            Rec806730d0Interface::at(interface).unk_28() as usize,
            player + DBaseActor::OFFSET_UNK_394
        ) as usize;
        if abi_call2!(
            object_method(target, 0x14),
            target,
            0x8035_8584
        ) != 0
        {
            abi_call2!(
                actor_method(this, 0xD4),
                this,
                crate::platform::rel(0x8082_C4FCu32)
            );
        }
    }
}

/// Player-event handler for the second sibling actor action.
///
/// Same shape as [`handle_player_event_806730d0`], but the state-`1` branch calls `0x806B4B20`.
///
/// # Original
/// - Ghidra: `FUN_80673170` at `0x80673170` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673170_FUN_80673170.c`
///
/// # Arguments
/// * `this` - actor built by [`da_castle_lemmy_throw_ball_c_class_init`].
/// * `player` - event player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x806B4B20` or the actor virtual `+0xD4`.
///
/// # Safety
/// Both objects must be live and the vtable slots valid.
///
/// # Confidence
/// medium - the state switch and tag lookup are literal; the vtable arguments
/// are inferred.
pub unsafe fn handle_player_event_80673170(this: usize, player: usize) {
    let state = DActor::at(player).kind();
    if state == 1 {
        abi_call2!(crate::platform::rel(0x806B_4B20), this, player);
    } else if state == 3 {
        let interface = (DBaseActor::at(player).unk_394() as u32) as usize;
        let target = abi_call1!(
            Rec80673170Interface::at(interface).unk_28() as usize,
            player + DBaseActor::OFFSET_UNK_394
        ) as usize;
        if abi_call2!(
            object_method(target, 0x14),
            target,
            0x8035_8584
        ) != 0
        {
            abi_call2!(
                actor_method(this, 0xD4),
                this,
                crate::platform::rel(0x8082_C4FCu32)
            );
        }
    }
}

/// Player-event handler for the third sibling actor action.
///
/// Same shape as [`handle_player_event_806730d0`], but the state-`1` branch calls `0x806B4BA0`.
///
/// # Original
/// - Ghidra: `FUN_80673210` at `0x80673210` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673210_FUN_80673210.c`
///
/// # Arguments
/// * `this` - actor built by [`da_castle_lemmy_throw_ball_c_class_init`].
/// * `player` - event player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x806B4BA0` or the actor virtual `+0xD4`.
///
/// # Safety
/// Both objects must be live and the vtable slots valid.
///
/// # Confidence
/// medium - the state switch and tag lookup are literal; the vtable arguments
/// are inferred.
pub unsafe fn handle_player_event_80673210(this: usize, player: usize) {
    let state = DActor::at(player).kind();
    if state == 1 {
        abi_call2!(crate::platform::rel(0x806B_4BA0), this, player);
    } else if state == 3 {
        let interface = (DBaseActor::at(player).unk_394() as u32) as usize;
        let target = abi_call1!(
            Rec80673210Interface::at(interface).unk_28() as usize,
            player + DBaseActor::OFFSET_UNK_394
        ) as usize;
        if abi_call2!(
            object_method(target, 0x14),
            target,
            0x8035_8584
        ) != 0
        {
            abi_call2!(
                actor_method(this, 0xD4),
                this,
                crate::platform::rel(0x8082_C4FCu32)
            );
        }
    }
}

/// Returns the negated 16-bit truncation of `x * 2304.0f` for `x = +0xE8`.
///
/// # Original
/// - Ghidra: `FUN_80673600` at `0x80673600` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673600_FUN_80673600.c`
///
/// # Arguments
/// * `this` - object whose float field `+0xE8` is the multiplier.
///
/// # Returns
/// `(i16)(-(i32)(x * 2304.0f))`, sign-extended to `i32` by `extsh`.
///
/// # Side effects
/// None; the function writes only its frame.
///
/// # Safety
/// `this + 0xE8` must be readable.
///
/// # Confidence
/// high - the scratch double at `r1+8` is `0x43300000_80000900` (the GPR r0 from
/// `lis r0,0x4330`, and `li 2304` / `xoris`), so `lfd` / `fsubs` against the
/// double `2^52 + 2^31` at `0x807C_91C8` is the signed int-to-float idiom for
/// 2304. `fmuls f0,f0,f1`, `fctiwz`, the `lwz` low word, `neg r0,r0` and
/// `extsh r3,r0` give the negation and the 16-bit truncation.
pub unsafe fn compute_negated_speed_word_80673600(this: usize) -> i32 {
    let value = DBaseActor::at(this).speed().x();
    // observed: `stw r0,8(r1)` stores the GPR r0 = 0x4330_0000 (`lis r0,0x4330`;
    // the `lfs` before it loads f0), and `li r4,2304` / `xoris` the low word, so
    // `lfd` / `fsubs` against the double 2^52 + 2^31 at 0x807C_91C8 is 2304.0.
    // Then `fmuls`/`fctiwz`/`neg`/`extsh`.
    let product = value * 2304.0f32;
    (product as i32).wrapping_neg() as i16 as i32
}

/// Compares the part after `:` of an object's name with a wanted suffix.
///
/// # Original
/// - Ghidra: `FUN_80673c80` at `0x80673C80` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673c80_FUN_80673c80.c`
///
/// # Arguments
/// * `object` - object whose first-word virtual `+0x20` returns its name.
/// * `name` - wanted name; a present `:` and its prefix are skipped.
///
/// # Returns
/// `true` when both suffixes compare equal (`0x802E1AB4` returns `0`).
///
/// # Side effects
/// One virtual call plus two `0x802E1C40` scans and one `0x802E1AB4` compare;
/// no memory is written.
///
/// # Safety
/// `object` must be live and its `+0x20` virtual must return a readable
/// NUL-terminated string; `name` must be a readable NUL-terminated string.
///
/// # Confidence
/// high - the raw words are byte-identical to the already-translated
/// [`compare_name_suffix_806bc4f0`], including the unchecked `+1` on the second scan.
pub unsafe fn compare_name_suffix_80673c80(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }
    let own_name = vmethod0(object, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;
    // observed: the C does not null-check the second lookup; it always adds one.
    abi_call2!(0x802E_1AB4, own_separator + 1, wanted) == 0
}

/// Walks the `+0x30` child chain and returns the parent of the first match.
///
/// # Original
/// - Ghidra: `FUN_80673ba0` at `0x80673ba0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673ba0_FUN_80673ba0.c`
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
pub unsafe fn find_ancestor_with_child_80673ba0(node: usize) -> usize {
    let mut current = node;
    // observed: five unrolled probe/advance steps, then the self-recursive tail.
    for _ in 0..5 {
        let child = Rec80673ba0Current::at(current).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = Rec80673ba0Current::at(current).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x8067_3BA0u32), || find_ancestor_with_child_80673ba0(current))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80673d40` at `0x80673D40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673d40_FUN_80673d40.c`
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
/// - Ghidra: `FUN_80673d40` at `0x80673D40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673d40_FUN_80673d40.c`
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
pub unsafe fn call_interface_slot_18_80673d40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80673d70` at `0x80673D70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673d70_FUN_80673d70.c`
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
/// - Ghidra: `FUN_80673d70` at `0x80673D70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673d70_FUN_80673d70.c`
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
pub unsafe fn call_interface_slot_24_80673d70(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
