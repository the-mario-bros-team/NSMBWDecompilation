//! `daSpana_c`: 3 functions.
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
pub unsafe fn fn_8073bb50(actor: usize) {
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
pub unsafe fn fn_8073bc00(actor: usize) {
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
pub unsafe fn fn_8073bcc0(actor: usize) {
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
