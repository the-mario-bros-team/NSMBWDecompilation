//! `daKatamukiyuka_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};


/// Allocates `0x498` bytes and constructs an actor with a model holder and a
/// `0x800DB130` helper block.
///
/// # Original
/// `FUN_806AF8C0`, `0x806af8c0`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/806af8c0_FUN_806af8c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, writes the vtable `0x807F4AD8` at
/// `+0x60`, initialises the accessor `+0x3D0`, clears `+0x3EC`, builds the
/// model holder `+0x3F0`, and initialises the helper at `+0x434` with
/// `0x800DB130`.
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - every call and field offset is explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_806af8c0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x498) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_4AD8));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        abi_call1!(0x800D_B130, actor + 0x434);
    }
    actor
}

/// Loads the `lift_katamukiyuka` BRRES and binds one pane selected by the
/// variant index.
///
/// # Original
/// `FUN_806AF930`, `0x806af930`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/806af930_FUN_806af930.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; accessor `+0x3D0`, model `+0x3F0`.
/// * `variant` - index into the pane table at `0x807CA648`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_katamukiyuka_807f4ac0` from
/// `s_g3d_lift_katamukiyuka_brres_807f4aa4`, stores the container at
/// `+0x3EC`, binds the selected `..._S` pane with priority `0x20`, finalises
/// it through `0x80064BF0`, and releases the accessor.
///
/// # Safety
/// `actor` must be a live actor and `variant` must index a valid pane-table
/// entry.
///
/// # Confidence
/// high - both strings, the table and the binding are explicit; the meaning
/// of each variant index is `// inferred:`.
pub unsafe fn fn_806af930(actor: usize, variant: usize) {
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
        crate::platform::rel(0x807F_4AC0u32),
        crate::platform::rel(0x807F_4AA4u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let pane = platform::read_u32(crate::platform::rel(0x807C_A648) + variant * 4);
    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, pane);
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
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Finds the first profile-`0x1A3` actor whose tag byte equals `tag`.
///
/// # Original
/// - Ghidra: `FUN_806af9f0` at `0x806AF9F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af9f0_FUN_806af9f0.c`
///
/// # Arguments
/// * `tag` - byte compared with each actor's `+0x39C`.
///
/// # Returns
/// The matching actor, or `0` when the list ends.
///
/// # Side effects
/// None; walks the `0x80162D50` chain.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// high - the list id, the tag offset and the loop are literal; only the
/// profile meaning is `// inferred:`.
pub unsafe fn fn_806af9f0(tag: u32) -> usize {
    let mut actor = 0usize;
    loop {
        actor = abi_call2!(0x8016_2D50, 0x1A3, actor) as usize;
        if actor == 0 {
            return 0;
        }
        if tag == platform::read_u8(actor + 0x39C) as u32 {
            return actor;
        }
    }
}

/// Finds the first profile-`0x1A4` actor whose tag byte equals `tag`.
///
/// # Original
/// - Ghidra: `FUN_806afa50` at `0x806AFA50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afa50_FUN_806afa50.c`
///
/// # Arguments
/// * `tag` - byte compared with each actor's `+0x3E2`.
///
/// # Returns
/// The matching actor, or `0` when the list ends.
///
/// # Side effects
/// None; walks the `0x80162D50` chain.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// high - the list id, the tag offset and the loop are literal; only the
/// profile meaning is `// inferred:`.
pub unsafe fn fn_806afa50(tag: u32) -> usize {
    let mut actor = 0usize;
    loop {
        actor = abi_call2!(0x8016_2D50, 0x1A4, actor) as usize;
        if actor == 0 {
            return 0;
        }
        if tag == platform::read_u8(actor + 0x3E2) as u32 {
            return actor;
        }
    }
}

/// Looks up a target in the `0x1A3` list first, then in the `0x1A4` list.
///
/// # Original
/// - Ghidra: `FUN_806afab0` at `0x806AFAB0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afab0_FUN_806afab0.c`
///
/// # Arguments
/// * `tag` - tag byte forwarded to both searches.
///
/// # Returns
/// The first match from either list, or `0`. The C declares `void` but the
/// caller [`fn_806afb70`] consumes the result, so the value is returned here.
///
/// # Side effects
/// None besides the list walks.
///
/// # Safety
/// Both actor lists must be initialised.
///
/// # Confidence
/// medium - the two calls and the short-circuit are literal; the `void`
/// prototype is Ghidra losing the r3 result, as the caller shows.
pub unsafe fn fn_806afab0(tag: u32) -> usize {
    let found = crate::platform::in_frame(crate::platform::rel(0x806A_F9F0u32), || fn_806af9f0(tag));
    if found == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806A_FA50u32), || fn_806afa50(tag))
    } else {
        found
    }
}

/// Copies the target pointer into the actor's `+0x430` slot.
///
/// # Original
/// - Ghidra: `FUN_806afaf0` at `0x806AFAF0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afaf0_FUN_806afaf0.c`
///
/// # Arguments
/// * `this` - live actor.
/// * `source` - pointer to the word to copy (the found actor object).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `*source` to `this + 0x430`.
///
/// # Safety
/// `source` must be readable for four bytes.
///
/// # Confidence
/// high - the single load and store are literal.
pub unsafe fn fn_806afaf0(this: usize, source: usize) {
    platform::write_u32(this + 0x430, platform::read_u32(source));
}

/// Copies a heading with a half-turn offset.
///
/// # Original
/// - Ghidra: `FUN_806afb00` at `0x806AFB00` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afb00_FUN_806afb00.c`
///
/// # Arguments
/// * `this` - live actor; destination angle `+0x104`.
/// * `other` - actor whose angle `+0x104` is the source.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `other[+0x104] + 0x4000` (180 degrees) to `this[+0x104]`.
///
/// # Safety
/// Both actors must be readable.
///
/// # Confidence
/// high - the offset and the single store are literal.
pub unsafe fn fn_806afb00(this: usize, other: usize) {
    DBaseActor::at(this).angle().set_z(((DBaseActor::at(other).angle().z() as u16).wrapping_add(0x4000)) as i16);
}

/// Re-reads the stored target pointer and refreshes the heading.
///
/// # Original
/// - Ghidra: `FUN_806afb10` at `0x806AFB10` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afb10_FUN_806afb10.c`
///
/// # Arguments
/// * `this` - live actor; target word `+0x430`.
///
/// # Returns
/// The live actor behind `+0x430`, or `0` when it is stale.
///
/// # Side effects
/// When found, calls [`fn_806afb00`] to copy its heading.
///
/// # Safety
/// `+0x430` must hold zero or a pointer `0x80162D00` accepts.
///
/// # Confidence
/// high - the lookup, the guard and the heading copy are literal.
pub unsafe fn fn_806afb10(this: usize) -> usize {
    let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x430)) as usize;
    if target != 0 {
        fn_806afb00(this, target);
    }
    target
}

/// Adopts a target found by tag and switches to the follow state.
///
/// # Original
/// - Ghidra: `FUN_806afb70` at `0x806AFB70` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afb70_FUN_806afb70.c`
///
/// # Arguments
/// * `this` - live actor; target slot `+0x430`.
/// * `tag` - tag byte forwarded to [`fn_806afab0`].
///
/// # Returns
/// The adopted actor, or `0`.
///
/// # Side effects
/// Stores the pointer, copies the heading with [`fn_806afb00`] and dispatches
/// the `+0x394` interface with descriptor `0x8082BEC8`.
///
/// # Safety
/// Both lists and the interface object must be live.
///
/// # Confidence
/// high - the three calls and the state descriptor are literal.
pub unsafe fn fn_806afb70(this: usize, tag: u32) -> usize {
    let target = crate::platform::in_frame(crate::platform::rel(0x806A_FAB0u32), || fn_806afab0(tag));
    if target != 0 {
        fn_806afaf0(this, target);
        fn_806afb00(this, target);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_BEC8));
    }
    target
}

/// Releases or advances the follow state depending on the stored target.
///
/// # Original
/// - Ghidra: `FUN_806afd00` at `0x806AFD00` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afd00_FUN_806afd00.c`
///
/// # Arguments
/// * `this` - live actor; target slot `+0x430`, interface `+0x394`, angle
///   `+0x104`, tracking angle `+0x474`, helper `+0x434`.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// With no target, or with a valid one from [`fn_806afb10`]: fires the
/// `+0x394` virtual `+0x10`, copies the heading into `+0x474` and advances the
/// `+0x434` helper. Otherwise calls `0x80064D10(this, 1)`.
///
/// # Safety
/// The interface and helper objects must be live.
///
/// # Confidence
/// medium - both branches are literal; the two virtual slots and
/// `0x80064D10` are `// inferred:` release/advance hooks.
pub unsafe fn fn_806afd00(this: usize) -> u32 {
    let target = platform::read_u32(this + 0x430);
    if target == 0 || crate::platform::in_frame(crate::platform::rel(0x806A_FB10u32), || fn_806afb10(this)) != 0 {
        vmethod0(this + 0x394, 0x10);
        platform::write_u16(this + 0x474, DBaseActor::at(this).angle().z() as u16);
        vmethod0(this + 0x434, 0xC);
    } else {
        abi_call2!(0x8006_4D10, this, 1);
    }
    1
}

/// Releases the tracking helper at `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_806afe10` at `0x806AFE10` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806afe10_FUN_806afe10.c`
///
/// # Arguments
/// * `this` - live actor; helper at `+0x434`.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Calls the helper's destructor `0x800DAED0`.
///
/// # Safety
/// The helper must be a live `0x800DAED0`-compatible object.
///
/// # Confidence
/// high - the single call and the constant return are literal.
pub unsafe fn fn_806afe10(this: usize) -> u32 {
    abi_call1!(0x800D_AED0, this + 0x434);
    1
}

// ---------------------------------------------------------------------------
// Wave 118: collision-spawner state machine (0x806B00F0..0x806B0C90)
// ---------------------------------------------------------------------------

/// Releases an object and optionally returns its storage to the heap.
///
/// This is the shared release wrapper of the `0x806B` spawner family: the
/// object is torn down in place through `0x8015F800(object, 0)`, and when the
/// caller passes a positive `free_flag` the storage is handed back with
/// `0x802B9280`. The object pointer is returned unchanged so callers can chain
/// the release into an expression.
///
/// # Original
/// - Ghidra: `FUN_806b00f0` at `0x806B00F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b00f0_FUN_806b00f0.c`
///
/// # Arguments
/// * `object` - object to tear down; `0` is accepted and does nothing.
/// * `free_flag` - `> 0` also frees the storage.
///
/// # Returns
/// `object`, always.
///
/// # Side effects
/// One or two calls; the second one frees the block.
///
/// # Safety
/// `object` must be a live object of the class this wrapper belongs to.
///
/// # Confidence
/// high - the null guard, the comma-sequenced teardown call and the
/// `free_flag > 0` guard are literal in the export.
pub unsafe fn fn_806b00f0(object: usize, free_flag: i32) -> usize {
    if object != 0 {
        // unknown: 0x8015F800 is the in-place teardown pass of this class.
        abi_call2!(0x8015_F800, object, 0);
        if free_flag > 0 {
            // unknown: 0x802B9280 returns the block to the heap.
            platform::call1(0x802B_9280, object as u32);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b0210` at `0x806B0210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0210_FUN_806b0210.c`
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
/// - Ghidra: `FUN_806b0210` at `0x806B0210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0210_FUN_806b0210.c`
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
pub unsafe fn fn_806b0210(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b0240` at `0x806B0240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0240_FUN_806b0240.c`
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
/// - Ghidra: `FUN_806b0240` at `0x806B0240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0240_FUN_806b0240.c`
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
pub unsafe fn fn_806b0240(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
