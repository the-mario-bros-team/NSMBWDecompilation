//! `daSpana_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Releases the board actor when its rider is gone or has landed.
///
/// # Original
/// - Ghidra: `FUN_8073BB50` at `0x8073BB50` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073bb50_FUN_8073bb50.c`
///
/// # Arguments
/// * `actor` - the board actor; flags `+0x04` bit 4, rider `+0x444`,
///   spawned latch `+0x434`, animator `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For the spawned variant: resolves `+0x444` through `0x80162D00`, releases
/// the actor through `0x80162510` when the rider is missing or has cleared
/// `+0x390`, else switches to descriptor `0x80831228` when `+0x434` is set.
/// The non-spawned variant always switches to `0x80831228`.
///
/// # Safety
/// `actor` must be live; `+0x444` must be a resolvable actor id.
///
/// # Confidence
/// medium - every branch and call is literal; the `0x80162D00` lookup returns
/// the rider object (inferred from the `+0x390` "gone" byte).
pub unsafe fn da_spana_execute_state_wait(actor: usize) {
    if (platform::read_u32(actor + 4) >> 4) & 1 == 1 {
        let rider = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x444)) as usize;
        if rider == 0 || platform::read_u8(rider + 0x390) != 0 {
            abi_call1!(0x8016_2510, actor);
        } else if platform::read_i32(actor + 0x434) != 0 {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1228));
        }
    } else {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1228));
    }
}

/// Resets the board actor's spawn position and its camera-relative height.
///
/// # Original
/// - Ghidra: `FUN_8073BC00` at `0x8073BC00` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8073bc00_FUN_8073bc00.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC..+0xB4`, spawn `+0x448..+0x450`,
///   variant `+0x454`, offsets `+0xE8`/`+0xEC`/`+0xF0`, camera track `+0x45C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Takes the height from `0x80068BC0`, stores it into `+0xB4` and `+0x450`,
/// copies the live x/y into the spawn slots `+0x448`/`+0x44C`, writes `1.2`
/// (variant 0) or `-1.2` into `+0xE8`, `0.5` into `+0xEC`, `2.0` into `+0xF0`,
/// clears `+0x458` and seeds `+0x45C` from the camera's `+0x3C`.
///
/// # Safety
/// `actor` must be live; the camera pointer at `0x80429D48` and the scene
/// pointer at `0x80429E00` must be loaded.
///
/// # Confidence
/// medium - the stores and constants are literal; `0x80068BC0` is inferred to
/// return the camera-derived height from its single `0x80429D48` argument.
pub unsafe fn da_spana_initialize_state_move(actor: usize) {
    let height = call_f32_1(0x8006_8BC0, platform::read_u32(0x8042_9D48));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(height);
    platform::write_f32(actor + 0x448, crate::game::layouts::DBaseActor::at(actor as usize).pos().x());
    platform::write_f32(actor + 0x44C, crate::game::layouts::DBaseActor::at(actor as usize).pos().y());
    platform::write_f32(actor + 0x450, height);

    let step = if platform::read_i32(actor + 0x454) == 0 {
        platform::read_u32(crate::platform::rel(0x807C_DD1C)) // observed: 1.2f
    } else {
        platform::read_u32(crate::platform::rel(0x807C_DD20)) // observed: -1.2f
    };
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(step));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DD08)))); // 0.5f
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DD24)))); // 2.0f
    platform::write_u8(actor + 0x458, 0);

    let scene = platform::read_u32(0x8042_9E00) as usize;
    platform::write_f32(actor + 0x45C, platform::read_f32(scene + 0x3C));
}

/// Per-frame update that makes the board actor follow the camera height.
///
/// # Original
/// - Ghidra: `FUN_8073BCC0` at `0x8073BCC0` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073bcc0_FUN_8073bcc0.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC..+0xB4`, motion `+0xEC`,
///   angle `+0x104`, animation `+0x148`, spawn `+0x448`/`+0x44C`, travel flags
///   `+0x454`/`+0x458`, camera track `+0x45C`/`+0x460`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits sound `0x222` through `0x80198660` at the `+0xAC` position, latches
/// `+0x458` once the actor has moved `21.0` from its spawn x, integrates the
/// camera's vertical delta into `+0xB0`, clears `+0xEC` once the actor is `12.0`
/// above the spawn y, clamps `+0xB4` at `3000.0`, and adds or subtracts `0x800`
/// from the `+0x104` angle according to `+0x454`.
///
/// # Safety
/// `actor` must be live and the scene pointer at `0x80429E00` loaded.
///
/// # Confidence
/// medium - every constant, offset and branch is literal; the sound context
/// `0x80429D5C` and the `+0x458` latch role are inferred.
pub unsafe fn da_spana_execute_state_move(actor: usize) {
    // observed: the export drops the receiver of 0x8006CD40; the object is r3.
    abi_call1!(0x8006_CD40, actor);

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x222,
        platform::read_u32(actor),
        position.as_mut_ptr() as u32,
        0
    );

    let threshold = platform::read_f32(crate::platform::rel(0x807C_DD28)); // observed: 21.0f
    if platform::read_u8(actor + 0x458) == 0 {
        if platform::read_u32(actor + 0x454) == 0 {
            if threshold
                <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - platform::read_f32(actor + 0x448)
            {
                platform::write_u8(actor + 0x458, 1);
                abi_call1!(0x8008_C330, actor + 0x148);
            }
        } else if threshold
            <= platform::read_f32(actor + 0x448) - crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
        {
            platform::write_u8(actor + 0x458, 1);
            abi_call1!(0x8008_C330, actor + 0x148);
        }
    }

    let previous_camera_y = platform::read_f32(actor + 0x45C);
    platform::write_f32(actor + 0x460, previous_camera_y);
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let camera_y = platform::read_f32(scene + 0x3C);
    platform::write_f32(actor + 0x45C, camera_y);

    let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + (camera_y - previous_camera_y);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);
    if platform::read_f32(crate::platform::rel(0x807C_DD2C)) + platform::read_f32(actor + 0x44C) <= y {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DCE8)))); // 0.0f
    }
    let ceiling = platform::read_f32(crate::platform::rel(0x807C_DD30)); // observed: 3000.0f
    if ceiling <= crate::game::layouts::DBaseActor::at(actor as usize).pos().z() {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(ceiling);
    }

    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16;
    let step = if platform::read_u32(actor + 0x454) == 0 {
        -0x800i16
    } else {
        0x800i16
    };
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle.wrapping_add(step) as u16) as i16);
}


/// Constructs the `0x468`-byte board actor.
///
/// # Original
/// - Ghidra: `FUN_8073B5C0` at `0x8073B5C0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b5c0_FUN_8073b5c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x468` bytes, runs the base constructor, installs the main.dol
/// vtable `0x803017D0` and then the REL class vtable `0x8080E900`, builds the
/// sub-objects `+0x3D0` and `+0x404`, and clears `+0x3EC`, `+0x3F4`, `+0x400`,
/// `+0x434` and `+0x444`.
///
/// # Safety
/// The allocator, base constructor and NW4R sub-object constructors must be
/// initialised.
///
/// # Confidence
/// medium - every call and store is literal; the class identity is not visible
/// in the REL, so it is described by the two vtables only.
pub unsafe fn da_spana_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x468) as usize;
    if actor != 0 {
        // observed: the export drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x60, 0x8030_17D0);
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        platform::write_u32(actor + 0x3F4, 0);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x8080_E900));
        platform::write_u32(actor + 0x400, 0);
        abi_call1!(0x8016_A2F0, actor + 0x404);
        platform::write_u32(actor + 0x434, 0);
        platform::write_u32(actor + 0x444, 0);
    }
    actor
}

/// Runs the start reset of the `0x468` board actor.
///
/// # Original
/// - Ghidra: `FUN_8073B6A0` at `0x8073B6A0` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b6a0_FUN_8073b6a0.c`
///
/// # Arguments
/// * `actor` - the board actor; flags `+0x04`, position `+0xAC..+0xB4`,
///   angles `+0x100..+0x104`, variant `+0x454`, area block `+0x410..+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the three `1.0f` words at `+0xDC`, the direction byte `+0x348`, the
/// angle `+0x104` (`0xE000` for variant 0, `0x2000` otherwise), the four-word
/// area block (0, 0, 4.0, 4.0), `+0x420 = 3`, `+0x421 = 0`, `+0x424 = 0x4F`,
/// `+0x428 = 0x88200`, `+0x42C = 0`, then calls `0x8008C3E0(+0x148, actor,
/// +0x410)` and switches to descriptor `0x808311E8`.
///
/// # Safety
/// `actor` must be live and the animation setup `0x8008C3E0` must accept the
/// three-argument shape.
///
/// # Confidence
/// medium - all constants and offsets are literal; the `0x8008C3E0` prototype
/// and the `+0x434`/`+0x454` role are inferred from the surrounding bodies.
pub unsafe fn fn_8073b6a0(actor: usize) {
    let unit = platform::read_u32(crate::platform::rel(0x807C_DCE4)); // observed: 1.0f
    let flags = platform::read_u32(actor + 4);
    let variant = flags & 1;
    platform::write_u32(actor + 0xDC, unit);
    platform::write_u32(actor + 0xE0, unit);
    platform::write_u32(actor + 0xE4, unit);
    platform::write_u8(actor + 0x348, variant as u8);
    platform::write_u32(actor + 0x454, variant);
    platform::write_u16(actor + 0x104, if variant == 0 { 0xE000 } else { 0x2000 });

    // observed: 0x807CDCB8..0x807CDCC4 hold 0.0f, 0.0f, 4.0f, 4.0f.
    platform::write_u32(actor + 0x410, platform::read_u32(crate::platform::rel(0x807C_DCB8)));
    platform::write_u32(actor + 0x414, platform::read_u32(crate::platform::rel(0x807C_DCBC)));
    platform::write_u32(actor + 0x418, platform::read_u32(crate::platform::rel(0x807C_DCC0)));
    platform::write_u32(actor + 0x41C, platform::read_u32(crate::platform::rel(0x807C_DCC4)));
    platform::write_u8(actor + 0x420, 3);
    platform::write_u8(actor + 0x421, 0);
    platform::write_u32(actor + 0x424, 0x4F);
    platform::write_u32(actor + 0x428, 0x88200);
    platform::write_u16(actor + 0x42C, 0);
    platform::write_u32(actor + 0x430, platform::read_u32(crate::platform::rel(0x807C_DCD8)));
    abi_call3!(0x8008_C3E0, actor + 0x148, actor, actor + 0x410);

    let zero = platform::read_u32(crate::platform::rel(0x807C_DCE8)); // observed: 0.0f
    platform::write_u8(actor + 0x36D, 1);
    platform::write_u32(actor + 0x320, zero);
    platform::write_u32(actor + 0x324, zero);
    if (platform::read_u32(actor + 4) >> 4) & 1 == 0 {
        platform::write_u32(actor + 0x434, 1);
        // observed: `-(uint)byte >> 31` is 1 for any non-zero direction byte.
        let direction = (platform::read_u8(actor + 0x348) != 0) as u32;
        platform::write_u32(actor + 0x454, direction);
    }
    vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_11E8));
}

/// Builds the board actor's matrix from its position and three angles.
///
/// # Original
/// - Ghidra: `FUN_8073B8B0` at `0x8073B8B0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b8b0_FUN_8073b8b0.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC..+0xB4`, angles `+0x100`,
///   `+0x102`, `+0x104`, matrix `+0x7C`, model `+0x404`, offset `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064AF0` on the position/angle pair, `0x801C0BD0` to build the
/// `+0x7C` matrix, applies the three rotations, then copies the matrix into the
/// model holder `+0x404` and completes it.
///
/// # Safety
/// `actor` must be live; the matrix at `+0x7C` must be writable.
///
/// # Confidence
/// high - the six loads, the three rotation calls and the three model calls are
/// literal; the `0x801C0BD0` prototype matches the module's
/// [`call_f32x3_u32`] wrapper.
pub unsafe fn fn_8073b8b0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    // unknown: 0x80064AF0 adjusts the position/angle pair in place; the `1`
    // flag is carried through as printed.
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
        (actor + 0x7C) as u32,
    );
    abi_call2!(0x8016_EDD0, actor + 0x7C, (angles.as_mut_ptr().add(1) as *mut u16) as u32);
    abi_call2!(0x8016_ECB0, actor + 0x7C, (angles.as_mut_ptr().add(0) as *mut u16) as u32);
    abi_call2!(0x8016_EEF0, actor + 0x7C, (angles.as_mut_ptr().add(2) as *mut u16) as u32);
    abi_call2!(0x8016_A170, actor + 0x404, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x404, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x404, 0);
}

/// Emits the `0x222` position sound for the board actor.
///
/// # Original
/// - Ghidra: `FUN_8073BE40` at `0x8073BE40` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073be40_FUN_8073be40.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC`, sound owner word `+0x00`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `0x10` bytes from `+0xAC` into a four-word stack buffer and calls
/// `0x80198660(context, 0x222, owner, &buffer, 0)`.
///
/// # Safety
/// `actor` must be live and the sound system at `0x80429D5C` initialised.
///
/// # Confidence
/// medium - the copy, the call shape and the constant are literal; the roles of
/// the context word and the `+0x00` owner word are inferred from the call.
pub unsafe fn fn_8073be40(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x222,
        platform::read_u32(actor),
        position.as_mut_ptr() as u32,
        0
    );
}

/// Runs the generic name/state destructor and optionally releases the object.
///
/// Byte-identical to [`light_water_destroy_name_state`]; the two are distinct release wrappers for
/// sibling actor classes.
///
/// # Original
/// - Ghidra: `FUN_8073c120` at `0x8073_C120` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c120_FUN_8073c120.c`
///
/// # Arguments
/// * `this` - object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` for any non-null object and `0x802B9280(this)`
/// when `free > 0`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - same instruction sequence as [`light_water_destroy_name_state`], verified against the raw
/// words.
pub unsafe fn fn_8073c120(this: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8073c240` at `0x8073C240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c240_FUN_8073c240.c`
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
/// - Ghidra: `FUN_8073c240` at `0x8073C240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c240_FUN_8073c240.c`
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
pub unsafe fn fn_8073c240(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073c270` at `0x8073C270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c270_FUN_8073c270.c`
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
/// - Ghidra: `FUN_8073c270` at `0x8073C270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c270_FUN_8073c270.c`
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
pub unsafe fn fn_8073c270(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
