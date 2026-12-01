//! `daHammer_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts down a timer, drifts the offset triple and leaves on player contact.
///
/// # Original
/// - Ghidra: `FUN_8068fa60` at `0x8068FA60` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fa60_FUN_8068fa60.c`
///
/// # Arguments
/// * `actor` - live actor; timer `+0x41C`, offsets `+0xDC..+0xE4`, per-frame
///   deltas `+0x410..+0x418`, handle `+0x450`, flag `+0x420`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// With a non-positive timer the three offsets receive `0x807C9CDC` (`0.0`);
/// otherwise the timer decrements and each offset advances by its delta. It
/// then resolves `+0x450`, and when the target is live with a clear `+0x390`
/// byte, probes virtual `+0x28`/`+0x14` against `0x80358004`. A zero probe with
/// `+0x420` also clear returns early; a zero probe with `+0x420` set dispatches
/// interface `+0x18` with `0x8082AEF0` and `+0x1C`, then returns. Every other
/// path runs the generic teardown `0x80162510`.
///
/// # Safety
/// `actor` must be live; the interface and class vtables must be valid.
///
/// # Confidence
/// medium - the arithmetic and both branches are literal; the export prints the
/// `+0x28` dispatch without its receiver, inferred to be the interface block.
pub unsafe fn fn_8068fa60(actor: usize) {
    if platform::read_i32(actor + 0x41C) < 1 {
        let zero = platform::read_u32(crate::platform::rel(0x807C_9CDC));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(zero));
    } else {
        platform::write_i32(actor + 0x41C, platform::read_i32(actor + 0x41C) - 1);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + platform::read_f32(actor + 0x410));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() + platform::read_f32(actor + 0x414));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() + platform::read_f32(actor + 0x418));
    }

    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x450)) as usize;
    if target != 0 && platform::read_u8(target + 0x390) == 0 {
        let probe_object = vmethod0(target + 0x394, 0x28) as usize;
        let probe = vmethod1(probe_object, 0x14, 0x8035_8004);
        if probe == 0 {
            if platform::read_u32(actor + 0x420) == 0 {
                return;
            }
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AEF0));
            vmethod0(actor + 0x394, 0x1C);
            return;
        }
    }

    abi_call1!(0x8016_2510, actor);
}

/// Resets the motion fields, the flag block and the `+0x148` sub-object.
///
/// # Original
/// - Ghidra: `FUN_8068fb80` at `0x8068FB80` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fb80_FUN_8068fb80.c`
///
/// # Arguments
/// * `actor` - live actor; player byte `+0x348`, motion `+0xE8`, fields
///   `+0xEC..+0x114`, sub-object `+0x148`, handle `+0x450`, pitch `+0x428`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `+0xE8` from the four-entry float table at `0x807C9CE0` indexed by the
/// player byte, writes `3.0` to `+0xEC`, `0.0` to `+0xF0`, `+0xF4`, `+0xFC`,
/// `-6.0` to `+0xF8` and `-0.125` to `+0x114`, starts `0x80162D00`'s object at
/// `+0x148` through `0x8008C330`, adds `1.1 * target[0xC4]` to `+0xE8` when the
/// handle resolves, and clears `+0x428`.
///
/// # Safety
/// `actor` must be live and the handle may be stale, which the resolver allows.
///
/// # Confidence
/// high - every store and the indexed table read are literal; the constants
/// were read from the image.
pub unsafe fn fn_8068fb80(actor: usize) {
    let player = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_9CE0) + player * 4));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9CE8))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9C8C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9C8C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9CB4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9C8C))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9CEC))));

    abi_call1!(0x8008_C330, actor + 0x148);

    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x450)) as usize;
    if target != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(crate::game::layouts::DBaseActor::at(actor as usize).speed().x()
                + platform::read_f32(crate::platform::rel(0x807C_9CF0)) * platform::read_f32(target + 0xC4));
    }

    platform::write_u16(actor + 0x428, 0);
}

/// Spins the owner and spawns the slide effect each frame.
///
/// # Original
/// - Ghidra: `FUN_8068fc40` at `0x8068FC40` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fc40_FUN_8068fc40.c`
///
/// # Arguments
/// * `actor` - live actor; yaw `+0x100`, pitch `+0x428`, word `+0x0`, position
///   `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0xA00` to the yaw and `0x800` to the pitch, runs `0x8006CDE0` and
/// `0x8006CD40`, builds a 12-byte point from `actor[0]` and `+0xAC` through
/// `0x8006A4B0`, then calls `0x80198660` with the `0x80429D5C` system, effect
/// id `0x1E9`, the actor word, the point and a trailing zero.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// medium - the angles, the effect id and the point builder are literal; the
/// export prints `0x8006CDE0` without arguments, inferred to receive the actor.
pub unsafe fn fn_8068fc40(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0xA00)) as i16);
    platform::write_u16(actor + 0x428, platform::read_u16(actor + 0x428).wrapping_add(0x800));

    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let mut point = crate::platform::GuestLocal::new( [0u8; 12]);
    abi_call2!(0x8006_A4B0, point.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1E9,
        platform::read_u32(actor),
        point.as_mut_ptr() as u32,
        0
    );
}


// ---------------------------------------------------------------------------
// `Mask_flashlight_obake` spawn tail (0x80690030..0x806909E0)
// ---------------------------------------------------------------------------

/// Destroys an object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80690030` at `0x80690030` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690030_FUN_80690030.c`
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
/// high - byte-for-byte the same shape as [`fn_80743260`].
pub unsafe fn fn_80690030(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8015_F800, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Runs the generic fall transition when the ceiling test still holds.
///
/// # Original
/// - Ghidra: `FUN_8068fda0` at `0x8068FDA0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fda0_FUN_8068fda0.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162510` only when [`fn_8068f960`] answers true.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn fn_8068fda0(actor: usize) {
    if fn_8068f960(actor) {
        abi_call1!(0x8016_2510, actor);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80690150` at `0x80690150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690150_FUN_80690150.c`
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
/// - Ghidra: `FUN_80690150` at `0x80690150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690150_FUN_80690150.c`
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
pub unsafe fn fn_80690150(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80690180` at `0x80690180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690180_FUN_80690180.c`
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
/// - Ghidra: `FUN_80690180` at `0x80690180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690180_FUN_80690180.c`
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
pub unsafe fn fn_80690180(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
