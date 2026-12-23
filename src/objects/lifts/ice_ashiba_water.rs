//! `daIceAshibaWater_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};


/// Clears the per-frame record and switches to the reach state when it is hit.
///
/// # Original
/// - Ghidra: `FUN_80692030` at `0x80692030` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80692030_FUN_80692030.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; record `+0x1EC`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the `+0x1EC` record and may select the state descriptor
/// `0x8082AFD0`.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// medium - the call, gate and state address are literal, but the descriptor
/// at `0x8082AFD0` is filled at runtime, so its state name is unknown.
pub unsafe fn fn_80692030(actor: usize) {
    abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0);
    if fn_80691c30(actor) {
        // unknown: state descriptor; `0x8082AFD0` holds the name at runtime.
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AFD0));
    }
}

/// Moves the hand along X, then selects the down state.
///
/// # Original
/// - Ghidra: `FUN_806920B0` at `0x806920B0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806920b0_FUN_806920b0.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; position `+0xAC`, speed `+0xE8`, limit `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0xAC`, may select `0x8082B010`, clears `+0x1EC` and may select
/// `0x8082B050` when the position drops to the limit.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// medium - the arithmetic and both gates are literal; Ghidra drops the
/// `this` argument of `0x80691CA0` and the descriptor names are unknown.
pub unsafe fn fn_806920b0(actor: usize) {
    platform::write_f32(
        actor + DBaseActor::OFFSET_POS,
        DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).speed().x(),
    );
    // inferred: Ghidra prints `0x80691CA0()` with no arguments.
    if fn_80691ca0(actor) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B010));
    }
    abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0);
    if DBaseActor::at(actor).pos().x() <= platform::read_f32(actor + 0x4F8) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B050));
    }
}

/// Moves the hand along X, then selects the reach state on the way up.
///
/// # Original
/// - Ghidra: `FUN_80692170` at `0x80692170` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80692170_FUN_80692170.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; position `+0xAC`, speed `+0xE8`, limit `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0xAC`, may select `0x8082AFD0`, clears `+0x1EC` and may select
/// `0x8082B050` when the position drops to the limit.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// medium - same body as [`fn_806920b0`] with the upward gate; the `this`
/// argument of `0x80691C30` is dropped by Ghidra.
pub unsafe fn fn_80692170(actor: usize) {
    platform::write_f32(
        actor + DBaseActor::OFFSET_POS,
        DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).speed().x(),
    );
    // inferred: Ghidra prints `0x80691C30()` with no arguments.
    if fn_80691c30(actor) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AFD0));
    }
    abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0);
    if DBaseActor::at(actor).pos().x() <= platform::read_f32(actor + 0x4F8) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B050));
    }
}

/// Ends the down phase once the hand reaches the world floor.
///
/// # Original
/// - Ghidra: `FUN_80692230` at `0x80692230` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80692230_FUN_80692230.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; height `+0xB0`, reach `+0x4FC`, stepping flag
///   `+0x506`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the hand down, clears `+0x1EC`, and then either kills the actor
/// through `0x80162510` or selects the state descriptor `0x8082B090`,
/// depending on the stepping flag.
///
/// # Safety
/// `actor` and the world pointer at `0x80429DD0` must be readable.
///
/// # Confidence
/// medium - the gate and both branches are literal; the `this` argument of
/// `0x80691CA0` and of `0x80162510` are dropped by Ghidra and are inferred.
pub unsafe fn fn_80692230(actor: usize) {
    fn_80691ca0(actor);
    abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0);
    let world = platform::read_u32(0x8042_9DD0) as usize;
    if DBaseActor::at(actor).pos().y() + platform::read_f32(actor + 0x4FC)
        <= platform::read_f32(world + 0x9003C)
    {
        if platform::read_u8(actor + 0x506) == 0 {
            abi_call1!(0x8016_2510, actor);
        } else {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B090));
        }
    }
}


// ---------------------------------------------------------------------------
// Neighbouring 0x8069 actors (0x806927A0..0x806948F0)
// ---------------------------------------------------------------------------

/// Destroys an object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_806927A0` at `0x806927A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806927a0_FUN_806927a0.c`
///
/// # Arguments
/// - `owner`: object to tear down, or `0`.
/// - `free`: when greater than zero the storage is released too.
///
/// # Returns
/// `owner`, as the C does.
///
/// # Side effects
/// `0x8015F800(owner, 0)` and, for `free > 0`, `0x802B9280(owner)`.
///
/// # Safety
/// `owner` must be live or `0`; `free` must match the allocation state.
///
/// # Confidence
/// high - same three-instruction shape as [`fn_80690030`].
pub unsafe fn fn_806927a0(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8015_F800, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806928c0` at `0x806928C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806928c0_FUN_806928c0.c`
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
/// - Ghidra: `FUN_806928c0` at `0x806928C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806928c0_FUN_806928c0.c`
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
pub unsafe fn fn_806928c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806928f0` at `0x806928F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806928f0_FUN_806928f0.c`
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
/// - Ghidra: `FUN_806928f0` at `0x806928F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806928f0_FUN_806928f0.c`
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
pub unsafe fn fn_806928f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Steps the hand light up by one clamped `0.0125` unit and tests the ceiling.
///
/// # Original
/// - Ghidra: `FUN_80691C30` at `0x80691C30` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691c30_FUN_80691c30.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; velocity `+0xEC`, height `+0xB0`, reach `+0x4F4`.
///
/// # Returns
/// `true` when the height plus reach passes the world ceiling.
///
/// # Side effects
/// Writes the clamped velocity to `+0xEC` and the new height to `+0xB0`.
///
/// # Safety
/// `actor` and the world pointer at `0x80429DD0` must be readable.
///
/// # Confidence
/// high - the clamp, both stores and the comparison are literal; the constants
/// are `0.0125` (`0x807C9DE4`), `+/-0.5` (`0x807C9DE8`, `0x807C9DEC`).
pub unsafe fn fn_80691c30(actor: usize) -> bool {
    let mut step = DBaseActor::at(actor).speed().y() + 0.0125;
    if step > 0.5 {
        step = 0.5;
    } else if step < -0.5 {
        step = -0.5;
    }
    DBaseActor::at(actor).speed().set_y(step);

    let height = DBaseActor::at(actor).pos().y() + step;
    DBaseActor::at(actor).pos().set_y(height);
    let world = platform::read_u32(0x8042_9DD0) as usize;
    platform::read_f32(world + 0x8FEC4) < height + platform::read_f32(actor + 0x4F4)
}

/// Steps the hand light down by one clamped `0.0125` unit and tests the floor.
///
/// # Original
/// - Ghidra: `FUN_80691CA0` at `0x80691CA0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691ca0_FUN_80691ca0.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; velocity `+0xEC`, height `+0xB0`, reach `+0x4F4`.
///
/// # Returns
/// `true` once the height plus reach is at or below the world floor.
///
/// # Side effects
/// Writes the clamped velocity to `+0xEC` and the new height to `+0xB0`.
///
/// # Safety
/// `actor` and the world pointer at `0x80429DD0` must be readable.
///
/// # Confidence
/// high - mirror of [`fn_80691c30`] with a negated step and a `<=` test.
pub unsafe fn fn_80691ca0(actor: usize) -> bool {
    let mut step = DBaseActor::at(actor).speed().y() - 0.0125;
    if step > 0.5 {
        step = 0.5;
    } else if step < -0.5 {
        step = -0.5;
    }
    DBaseActor::at(actor).speed().set_y(step);

    let height = DBaseActor::at(actor).pos().y() + step;
    DBaseActor::at(actor).pos().set_y(height);
    let world = platform::read_u32(0x8042_9DD0) as usize;
    height + platform::read_f32(actor + 0x4F4) <= platform::read_f32(world + 0x8FEC4)
}

/// Refreshes the state interface and then rewrites the hand angle.
///
/// # Original
/// - Ghidra: `FUN_80691F30` at `0x80691F30` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691f30_FUN_80691f30.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls interface slot `+0x10`, then the paired-single angle writer
/// `0x80691D20`.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// high - both calls are literal; `0x80691D20` is the `GQR` conversion body
/// and is invoked by address (see the coverage doc).
pub unsafe fn fn_80691f30(actor: usize) {
    vmethod0(actor + 0x394, 0x10);
    abi_call1!(crate::platform::rel(0x8069_1D20), actor);
}

/// Advances the actor by `frames` update ticks with the "stepping" flag set.
///
/// # Original
/// - Ghidra: `FUN_80691F90` at `0x80691F90` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691f90_FUN_80691f90.c`
///
/// # Arguments
/// - `actor`: actor driven by the vtable at `+0x60`.
/// - `frames`: number of update ticks.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x506`, calls vtable slot `+0xE4` `frames` times, clears `+0x506`.
///
/// # Safety
/// `actor` must be live; the slot must tolerate being called in a loop.
///
/// # Confidence
/// high - the flag, the loop and the slot offset are literal; caller
/// `0x807481B0` confirms the "fast-forward N frames" role.
pub unsafe fn fn_80691f90(actor: usize, frames: i32) {
    platform::write_u8(actor + 0x506, 1);
    let vtable = platform::read_u32(actor + DBase::OFFSET_VPTR) as usize;
    let update = platform::read_u32(vtable + 0xE4) as usize;
    let mut remaining = frames;
    while remaining != 0 {
        remaining -= 1;
        abi_call1!(update, actor);
    }
    platform::write_u8(actor + 0x506, 0);
}

/// Advances the three `i16` rotation phases at `+0x500..+0x504` and stores the
/// scaled sine of each into the `i16` matrix/pose words at `+0x100..+0x104`.
///
/// Each phase is a signed-16-bit accumulator with its own increment
/// (`0x200`, `0x400`, `0x200`); the sine argument is the stored halfword
/// interpreted as unsigned and scaled by `1/256`. The results are truncated to
/// `int` (`fctiwz`) and stored as halfwords, then multiplied by `700`, `1024`
/// and `256`.
///
/// # Original
/// - Ghidra: `FUN_80691d20` at `0x8069_1D20` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80691d20_FUN_80691d20.c`
///
/// # Arguments
/// * `this` - actor with the three phase accumulators at `+0x500`, `+0x502`,
///   `+0x504` and the three result halfwords at `+0x100`, `+0x102`, `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six halfword writes and three calls to `0x80237BD0`.
///
/// # Safety
/// `this` must be live and `0x80237BD0` callable.
///
/// # Confidence
/// high - `lha`/`addi`/`sth` wrap the phase in 16 bits, the `psq_l` lanes are
/// the `GQR3` unsigned-16-bit form, the `fctiwz` truncation is explicit in the
/// raw words, and the constants `1/256`, `700`, `1024` and `256` are read from
/// the ELF.
pub unsafe fn fn_80691d20(this: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_9DF0));

    let phase_x = (platform::read_u16(this + 0x500) as i16).wrapping_add(0x200);
    platform::write_u16(this + 0x500, phase_x as u16);
    let sine = f32_of_f32(0x8023_7BD0, (phase_x as u16) as f32 * scale);
    DBaseActor::at(this).angle().set_x(((sine * platform::read_f32(crate::platform::rel(0x807C_9DD0))) as i32 as u16) as i16);

    let phase_y = (platform::read_u16(this + 0x502) as i16).wrapping_add(0x400);
    platform::write_u16(this + 0x502, phase_y as u16);
    let sine = f32_of_f32(0x8023_7BD0, (phase_y as u16) as f32 * scale);
    DBaseActor::at(this).angle().set_y(((sine * platform::read_f32(crate::platform::rel(0x807C_9DD4))) as i32 as u16) as i16);

    let phase_z = (platform::read_u16(this + 0x504) as i16).wrapping_add(0x200);
    platform::write_u16(this + 0x504, phase_z as u16);
    let sine = f32_of_f32(0x8023_7BD0, (phase_z as u16) as f32 * scale);
    DBaseActor::at(this).angle().set_z(((sine * platform::read_f32(crate::platform::rel(0x807C_9DD8))) as i32 as u16) as i16);
}
