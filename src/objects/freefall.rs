//! `daFreefall_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};


/// Loads the `lift_freehole` model.
///
/// # Original
/// `FUN_80689AB0`, `0x80689ab0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80689ab0_FUN_80689ab0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_freehole_807eeaa0` from
/// `s_g3d_lift_freehole_brres_807eea88`, stores the container at `+0x3EC`,
/// binds the model at `+0x3F0`, and finalises it.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn fn_80689ab0(actor: usize) {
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
        crate::platform::rel(0x807E_EAA0u32),
        crate::platform::rel(0x807E_EA88u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807E_EAA0u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3F0,
        binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Allocates `0x470` bytes and constructs an unnamed actor with one accessor
/// and two helper objects.
///
/// # Original
/// `FUN_80689A40`, `0x80689a40`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/80689a40_FUN_80689a40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807EEAB0` at `+0x60`, starts the accessor at `+0x3D0`,
/// zeroes `+0x3EC`, creates the model holder at `+0x3F0`, and initialises
/// `0x800DB130` at `+0x400`.
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - the vtable, accessor, holder and helper are explicit; the class name
/// is `// unknown:`.
pub unsafe fn fn_80689a40() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x470) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_EAB0));
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call1!(0x8016_A2F0, object + 0x3F0);
        abi_call1!(0x800D_B130, object + 0x400);
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 97, cluster 1: `lift_freehole` helper tail (0x80689B60..0x80689F40)
//
// The `0x470`-byte actor built by [`fn_80689a40`] and given its model by
// [`fn_80689ab0`] keeps a target handle at `+0x3FC`, the target-relative offset
// at `+0x460..+0x468`, its interface block at `+0x394` and its model at
// `+0x3F0`. These five bodies are the whole slot-claim path.
// ---------------------------------------------------------------------------

/// Finds the first live object of type `0x1E9` whose variant nibble matches.
///
/// # Original
/// - Ghidra: `FUN_80689B60` at `0x80689b60` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689b60_FUN_80689b60.c`
///
/// # Arguments
/// * `variant` - value compared against `(word at +0x04 >> 4) & 0xF` of each
///   candidate.
///
/// # Returns
/// The matching object, or `0` when the type list is exhausted.
///
/// # Side effects
/// Walks the global actor list through `0x80162D50` (next actor of a type) and
/// reads each candidate's `+0x04` flags word.
///
/// # Safety
/// The global actor list must be initialised.
///
/// # Confidence
/// medium - the type constant, the shift/mask and the loop are literal; the
/// identity of `0x80162D50` as the per-type list iterator is `// inferred:`
/// from [`fn_806caf50`] and its neighbours.
pub unsafe fn fn_80689b60(variant: u32) -> usize {
    let mut candidate = 0usize;
    loop {
        candidate = abi_call2!(0x8016_2D50, 0x1E9, candidate) as usize;
        if candidate == 0 {
            return 0;
        }
        if variant == (platform::read_u32(candidate + 4) >> 4) & 0xF {
            return candidate;
        }
    }
}

/// Snapshots the claimed target into the actor's handle and offset fields.
///
/// # Original
/// - Ghidra: `FUN_80689BC0` at `0x80689bc0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689bc0_FUN_80689bc0.c`
///
/// # Arguments
/// * `actor` - the `0x470`-byte actor; position at `+0xAC..+0xB4`.
/// * `target` - object returned by [`fn_80689b60`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the target's first word at `+0x3FC`, then writes the target-relative
/// offset at `+0x460`/`+0x464`/`+0x468`.
///
/// # Safety
/// `target + 0x3EC..+0x3F8` must be readable; the export's
/// `(float)param_2[0xfb..0xfd]` is a bit reinterpretation, so those words are
/// single-precision coordinates.
///
/// # Confidence
/// medium - all four loads and three stores are literal; the meaning of the
/// source's `+0x3EC` triple is `// inferred:` from [`fn_80689c10`], which adds
/// it to the same three fields.
pub unsafe fn fn_80689bc0(actor: usize, target: usize) {
    platform::write_u32(actor + 0x3FC, platform::read_u32(target));
    let offset_x = platform::read_f32(target + 0x3EC);
    let offset_y = platform::read_f32(target + 0x3F0);
    let offset_z = platform::read_f32(target + 0x3F4);
    platform::write_f32(actor + 0x460, DBaseActor::at(actor).pos().x() - offset_x);
    platform::write_f32(actor + 0x464, DBaseActor::at(actor).pos().y() - offset_y);
    platform::write_f32(actor + 0x468, DBaseActor::at(actor).pos().z() - offset_z);
}

/// Places the actor on its claimed target and spawns effect `0x2F0` there.
///
/// # Original
/// - Ghidra: `FUN_80689C10` at `0x80689c10` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689c10_FUN_80689c10.c`
///
/// # Arguments
/// * `actor` - the `0x470`-byte actor; `+0xAC..+0xB4` position, `+0x460..+0x468`
///   target-relative offset, `+0xC8` activation value, `+0x00` owner handle.
/// * `target` - object whose `+0xAC..+0xB4` position is used as the anchor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the summed position to `+0xAC..+0xB4`, converts it to a matrix-shaped
/// 8-byte sample through `0x8006A4B0`, and calls the effect manager
/// `0x801995A0(manager, 0x2F0, owner, sample, flag, 0)`.
///
/// # Safety
/// The actor, the target and the effect manager at `0x80429D60` must be live.
///
/// # Confidence
/// medium - every load, add and store is literal; the fifth argument is the
/// C's bit-packed comparison `(fVar1 <= DAT_807c9a10)`, and the effect id
/// `0x2F0` has no recoverable name.
pub unsafe fn fn_80689c10(actor: usize, target: usize) {
    // observed: the C builds the argument with
    // `(ushort)(((uint)(byte)((fVar1 <= fVar3) << 1) << 0x1c) >> 0x1d)`, which
    // keeps exactly one bit and therefore evaluates to 0 or 1.
    let flag = (DBaseActor::at(actor).pos_change().y() <= platform::read_f32(crate::platform::rel(0x807C_9A10))) as u32;

    platform::write_f32(
        actor + DBaseActor::OFFSET_POS,
        DBaseActor::at(target).pos().x() + platform::read_f32(actor + 0x460),
    );
    platform::write_f32(
        actor + DBaseActor::OFFSET_POS + 4,
        DBaseActor::at(target).pos().y() + platform::read_f32(actor + 0x464),
    );
    platform::write_f32(
        actor + DBaseActor::OFFSET_POS + 8,
        DBaseActor::at(target).pos().z() + platform::read_f32(actor + 0x468),
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call6!(
        0x8019_95A0,
        platform::read_u32(0x8042_9D60),
        0x2F0,
        platform::read_u32(actor),
        sample.as_ptr() as u32,
        flag,
        0
    );
}

/// Re-resolves the handle stored at `+0x3FC` and re-places the actor on it.
///
/// # Original
/// - Ghidra: `FUN_80689CE0` at `0x80689ce0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689ce0_FUN_80689ce0.c`
///
/// # Arguments
/// * `actor` - the `0x470`-byte actor; the handle is at `+0x3FC`.
///
/// # Returns
/// The resolved object, or `0` when the handle is stale.
///
/// # Side effects
/// Calls `0x80162D00` (handle resolve) and, on success, [`fn_80689c10`].
///
/// # Safety
/// `actor` must be live and `+0x3FC` must hold a live handle or `0`.
///
/// # Confidence
/// medium - the guard and the two calls are literal; the resolver address is
/// the one already used for handle lookups elsewhere in this file.
pub unsafe fn fn_80689ce0(actor: usize) -> usize {
    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x3FC)) as usize;
    if target != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8068_9C10u32), || fn_80689c10(actor, target));
    }
    target
}

/// Claims the first actor of a variant and switches to it.
///
/// # Original
/// - Ghidra: `FUN_80689D40` at `0x80689d40` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689d40_FUN_80689d40.c`
///
/// # Arguments
/// * `actor` - the `0x470`-byte actor; interface block at `+0x394`.
/// * `variant` - variant nibble forwarded to [`fn_80689b60`].
///
/// # Returns
/// The claimed object, or `0` when no object of that variant exists.
///
/// # Side effects
/// On success calls [`fn_80689bc0`] and [`fn_80689c10`], then dispatches the
/// interface virtual `+0x18` with the state descriptor `0x8082AB70`.
///
/// # Safety
/// `actor + 0x394` must hold a valid vtable and the global actor list must be
/// initialised.
///
/// # Confidence
/// high - the lookup, the two helper calls and the single virtual dispatch are
/// explicit.
pub unsafe fn fn_80689d40(actor: usize, variant: u32) -> usize {
    let target = crate::platform::in_frame(crate::platform::rel(0x8068_9B60u32), || fn_80689b60(variant));
    if target != 0 {
        fn_80689bc0(actor, target);
        crate::platform::in_frame(crate::platform::rel(0x8068_9C10u32), || fn_80689c10(actor, target));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AB70));
    }
    target
}

/// Rebuilds the model matrix from the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80689F40` at `0x80689f40` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689f40_FUN_80689f40.c`
///
/// # Arguments
/// * `actor` - the `0x470`-byte actor; position `+0xAC..+0xB4`, matrix `+0x7C`,
///   model `+0x3F0` and its `+0xDC` transform slot.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Builds the matrix at `+0x7C`, hands it to the model, then calls the model's
/// own virtual `+0x14` (recalculate).
///
/// # Safety
/// `actor + 0x3F0` must be a live model with a valid vtable.
///
/// # Confidence
/// high - the three float loads, both bindings and the single virtual are
/// literal.
pub unsafe fn fn_80689f40(actor: usize) -> u32 {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    vmethod0(actor + 0x3F0, 0x14);
    1
}

// ---------------------------------------------------------------------------
// Wave 97, cluster 2: `block_ice` helper tail (0x8068A290..0x8068AB60)
//
// The `0xDA8`-byte actor built by [`fn_8068a410`] (vtable `0x807EEC78`) and
// given its model by [`fn_8068a860`]. It owns eight identical helper blocks at
// `+0x55C..+0xD74`; the bodies below drive the first block, the `+0x394`
// interface and the `+0x460` / `+0x544` vector fields.
// ---------------------------------------------------------------------------

/// Releases the base object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_8068A290` at `0x8068a290` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068a290_FUN_8068a290.c`
///
/// # Arguments
/// * `object` - object to release; may be `0`.
/// * `free` - when greater than zero the storage is returned to the heap.
///
/// # Returns
/// `object`, so the caller can chain the release expression.
///
/// # Side effects
/// Always calls `0x8015F800(object, 0)` when `object != 0` (the C uses the
/// comma operator, so this runs before the size test) and `0x802B9280(object)`
/// only when `free > 0`.
///
/// # Safety
/// `object` must be `0` or a live object of this class.
///
/// # Confidence
/// high - the C's comma expression and both branches are explicit.
pub unsafe fn fn_8068a290(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8068a3b0` at `0x8068A3B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068a3b0_FUN_8068a3b0.c`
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
/// - Ghidra: `FUN_8068a3b0` at `0x8068A3B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068a3b0_FUN_8068a3b0.c`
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
pub unsafe fn fn_8068a3b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8068a3e0` at `0x8068A3E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068a3e0_FUN_8068a3e0.c`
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
/// - Ghidra: `FUN_8068a3e0` at `0x8068A3E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068a3e0_FUN_8068a3e0.c`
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
pub unsafe fn fn_8068a3e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
