//! `daLiftLine_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Resets the lift model and the attached sub-object.
///
/// # Original
/// `FUN_806CC870`, `0x806CC870`, 56 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc870_FUN_806cc870.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; model `+0x654`, sub-object `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `// inferred:` calls `0x800BFFC0` on the model and `0x800DAED0` on the
/// sub-object. Both calls come from the export; their reset semantics are
/// inferred from the twin [`fn_806cc8b0`].
///
/// # Safety
/// `actor` must be live and both sub-objects constructed.
///
/// # Confidence
/// high - both calls and offsets are explicit.
pub unsafe fn fn_806cc870(actor: usize) {
    abi_call1!(0x800B_FFC0, actor + 0x654);
    abi_call1!(0x800D_AED0, actor + 0x508);
}

/// Restores the lift's stored spawn position and resets both sub-objects.
///
/// # Original
/// `FUN_806CC8B0`, `0x806CC8B0`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc8b0_FUN_806cc8b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; spawn `+0x660..+0x668`, position `+0xAC..+0xB4`,
///   sub-objects `+0x508`/`+0x654`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three spawn words into the position, then runs `0x800DAE80` and
/// `0x800BFF90` on the sub-objects.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three copies and the two calls are explicit.
pub unsafe fn fn_806cc8b0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(actor + 0x660)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0x664)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(actor + 0x668)));
    abi_call1!(0x800D_AE80, actor + 0x508);
    abi_call1!(0x800B_FF90, actor + 0x654);
}

/// Chooses the lift's next state from input and rider occupancy.
///
/// # Original
/// `FUN_806CC990`, `0x806CC990`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc990_FUN_806cc990.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; gate `+0x674`, input masks `+0x358`/`+0x35C`,
///   interface `+0x394`, sub-object `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the gate is set and neither player input mask overlaps the actor's
/// masks, switches to `0x8082D310` and returns. Otherwise switches to
/// `0x8082D390` when [`fn_806cc480`] reports a full load, then runs the
/// `+0x508` virtual `+0x0C`.
///
/// # Safety
/// `actor` must be live and the interface/sub-object valid.
///
/// # Confidence
/// high - both input masks, both state objects and the early return are
/// explicit.
pub unsafe fn fn_806cc990(actor: usize) {
    if platform::read_u32(actor + 0x674) != 0 {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let input_a = platform::read_u32(masks + 4);
        let input_b = platform::read_u32(masks);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + 0x358)) == 0
        {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D310));
            return;
        }
    }
    if crate::platform::in_frame(crate::platform::rel(0x806C_C480u32), || fn_806cc480(actor)) != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D390));
    }
    vmethod0(actor + 0x508, 0x0C);
}

/// Gates the actor on two input masks and rebuilds its position.
///
/// When `+0x674` is non-zero and neither mask word intersects the actor's
/// `+0x358`/`+0x35C`, message `0x8082D310` is shown and the body returns.
/// Otherwise it refreshes `+0x568`, converts it into `+0xAC`/`+0xB0`, updates
/// virtual `+0xC` of `+0x508` and calls `0x806CC6F0`.
///
/// # Original
/// - Ghidra: `FUN_806cca70` at `0x806CCA70` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cca70_FUN_806cca70.c`
///
/// # Arguments
/// * `this` - actor: mask words `+0x358`/`+0x35C`, state `+0x674`, position
///   source `+0x568`, updater `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One message selection, two transform calls, two float stores and one update
/// dispatch.
///
/// # Safety
/// `this` must be live and `[0x8042A078]` must point at two readable mask
/// words.
///
/// # Confidence
/// medium - the masks, stores and all call targets are literal; the meaning of
/// the `+0x674` gate and message `0x8082D310` is inferred.
pub unsafe fn fn_806cca70(this: usize) {
    if platform::read_u32(this + 0x674) != 0 {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let hit = (platform::read_u32(masks) & platform::read_u32(this + 0x358)) != 0
            || (platform::read_u32(masks + 4) & platform::read_u32(this + 0x35C)) != 0;
        if !hit {
            let vtable = platform::read_u32(this + 0x394) as usize;
            let method = platform::read_u32(vtable + 0x18) as usize;
            abi_call2!(method, (this + 0x394) as u32, crate::platform::rel(0x8082_D310u32));
            return;
        }
    }

    abi_call1!(0x800C_1230, this + 0x568);
    let mut point = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(
        0x800C_12B0,
        point.as_mut_ptr() as u32,
        (this + 0x568) as u32
    );
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(point[0]);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(point[1]);

    let vtable = platform::read_u32(this + 0x508) as usize;
    let method = platform::read_u32(vtable + 0xC) as usize;
    abi_call1!(method, this + 0x508);
    abi_call1!(crate::platform::rel(0x806C_C6F0), this);
}


/// Destroys a game::bases object and optionally frees it.
///
/// Byte-for-byte the same body as [`fn_806cbaf0`]: `0x8015F800(actor, 0)` under
/// the non-null guard, then `0x802B9280(actor)` while `free > 0`, returning the
/// pointer.
///
/// # Original
/// - Ghidra: `FUN_806cced0` at `0x806CCED0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cced0_FUN_806cced0.c`
///
/// # Arguments
/// * `actor` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the raw words are identical to `0x806CBAF0` apart from the branch
/// displacements.
pub unsafe fn fn_806cced0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ccff0` at `0x806CCFF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ccff0_FUN_806ccff0.c`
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
/// - Ghidra: `FUN_806ccff0` at `0x806CCFF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ccff0_FUN_806ccff0.c`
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
pub unsafe fn fn_806ccff0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806cd020` at `0x806CD020` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cd020_FUN_806cd020.c`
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
/// - Ghidra: `FUN_806cd020` at `0x806CD020` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cd020_FUN_806cd020.c`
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
pub unsafe fn fn_806cd020(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
