//! `daEnGuraYuka_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame update of the lift actor.
///
/// Observed order:
/// 1. play sound `0x2C6` when `+0xC8 <= -0.125`, using the position vector
///    built by `0x8006A4B0`;
/// 2. add `+0x494` to the wobble `+0x496` and clamp it to `[-0x7F, 0x7F]`;
/// 3. call [`fn_80a6da70`], fold `+0x496` into the tilt `+0x490`, clamp the
///    tilt to `+/-+0x492`, and run [`fn_80a6d6e0`];
/// 4. copy the tilt into the roll `+0x104` and run [`fn_80a6db60`];
/// 5. resample neighbours with [`fn_80a6d950`]; when the returned bitmask
///    differs from `+0x498`, copy `+0x47A` into the latch `+0x46C` and store
///    the new mask at `+0x498`.
///
/// # Original
/// - Ghidra: `FUN_80a6e080` at `0x80A6E080` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6e080_FUN_80a6e080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor in the `Wait`/`Still` states.
///
/// # Side effects
/// May issue sound `0x2C6`; writes the wobble, tilt, roll, spring and
/// neighbour-snapshot fields.
///
/// # Safety
/// The actor, its sound manager at `0x80429D60` and its neighbour list must be
/// valid.
///
/// # Confidence
/// medium - the flow and every store are explicit; the sound trigger and the
/// bitmask meaning are inferred from the fields around them.
pub unsafe fn fn_80a6e080(actor: usize) {
    if crate::game::layouts::DBaseActor::at(actor as usize).pos_change().y() <= read_f32(crate::platform::rel(0x80B2_D9C8)) {
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call5(
            0x8019_9390,
            platform::read_u32(DAT_80429D60),
            0x2C6,
            platform::read_u32(actor),
            position.as_mut_ptr() as u32,
            0,
        );
    }

    let mut wobble = read_i16(actor + 0x496).wrapping_add(read_i16(actor + 0x494));
    platform::write_u16(actor + 0x496, wobble as u16);
    if wobble < -0x7F {
        wobble = -0x7F;
        platform::write_u16(actor + 0x496, wobble as u16);
    } else if wobble > 0x7F {
        wobble = 0x7F;
        platform::write_u16(actor + 0x496, wobble as u16);
    }

    fn_80a6da70(actor);

    let limit = platform::read_u16(actor + 0x492) as i32;
    let mut tilt = read_i16(actor + 0x490).wrapping_add(read_i16(actor + 0x496));
    platform::write_u16(actor + 0x490, tilt as u16);
    if limit < tilt as i32 {
        platform::write_u16(actor + 0x490, limit as u16);
    } else if (tilt as i32) < -limit {
        platform::write_u16(actor + 0x490, (-limit) as u16);
    }

    fn_80a6d6e0(actor);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((platform::read_u16(actor + 0x490)) as i16);
    fn_80a6db60(actor);

    let flags = fn_80a6d950(actor);
    if flags != platform::read_u8(actor + 0x498) as u32 {
        platform::write_u16(actor + 0x46C, platform::read_u16(actor + 0x47A));
    }
    platform::write_u8(actor + 0x498, flags as u8);
}
