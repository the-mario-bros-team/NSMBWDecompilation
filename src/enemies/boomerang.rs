//! `daBoomerang_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the actor's velocity and retires it when the watched player is
/// gone.
///
/// # Original
/// - Ghidra: `FUN_806599D0` at `0x806599D0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806599d0_FUN_806599d0.c`
///
/// # Arguments
/// * `actor` - actor; timer at `+0x434`, velocity at `+0xDC`, target at
///   `+0x470`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, calls `0x80162D00`, the `+0x394` interface
/// (`+0x28`, `+0x18`, `+0x1C`) and `0x80162510`.
///
/// # Safety
/// `actor` must be live and the player table at `0x80429C94` initialised.
///
/// # Confidence
/// medium - the timer, the velocity seeds and the interface slots are literal;
/// the `0x80358004` record and the `+0x410` gate are `// inferred:`.
pub unsafe fn fn_806599d0(actor: usize) {
    if platform::read_i32(actor + 0x434) < 1 {
        let seed = platform::read_u32(crate::platform::rel(0x807C_8A28));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(seed));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(seed));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(seed));
    } else {
        platform::write_i32(actor + 0x434, platform::read_i32(actor + 0x434) - 1);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + platform::read_f32(actor + 0x428));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() + platform::read_f32(actor + 0x42C));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() + platform::read_f32(actor + 0x430));
    }

    let player = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x470)) as usize;
    if player != 0 && platform::read_u8(player + 0x390) == 0 {
        let record = vmethod0(player + 0x394, 0x28) as usize;
        let result = vmethod1(record, 0x14, 0x8035_8004);
        if result == 0 {
            if platform::read_u32(actor + 0x410) == 0 {
                return;
            }
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8B60));
            vmethod0(actor + 0x394, 0x1C);
            return;
        }
    }

    abi_call1!(0x8016_2510, actor);
}

/// Rotates the actor, feeds its fall speed and emits the `0x1EC` sound while
/// the countdown at `+0x424`/`+0x420` runs.
///
/// # Original
/// - Ghidra: `FUN_80659B60` at `0x80659B60` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659b60_FUN_80659b60.c`
///
/// # Arguments
/// * `actor` - actor; heading at `+0x100`, fall speed `+0xEC`, slot byte
///   `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`, `+0xE8`, `+0xEC`, `+0x424` and `+0x420`; dispatches
/// `0x80828BA0` and plays cue `0x1EC` through `0x80198660`.
///
/// # Safety
/// `actor` must be live; the two tables at `0x807C89E8`/`0x807C89F0` must be
/// initialised.
///
/// # Confidence
/// medium - the arithmetic, the tables and the cue are literal; the two
/// countdown roles are `// inferred:` from the neighbouring handlers.
pub unsafe fn fn_80659b60(actor: usize) {
    platform::write_u16(
        actor + 0x100,
        platform::read_u16(actor + 0x100).wrapping_add(0x800),
    );

    let floor = platform::read_f32(crate::platform::rel(0x807C_8AA0));
    if platform::read_i32(actor + 0x424) < 1 {
        let speed = platform::read_f32(actor + 0xEC) - platform::read_f32(crate::platform::rel(0x807C_8A9C));
        platform::write_f32(actor + 0xEC, if speed < floor { floor } else { speed });
    } else {
        platform::write_i32(actor + 0x424, platform::read_i32(actor + 0x424) - 1);
    }

    let limit = platform::read_f32(crate::platform::rel(0x807C_8A34));
    if platform::read_i32(actor + 0x420) < 1 {
        let slot = platform::read_u8(actor + 0x348) as usize;
        let current = platform::read_f32(actor + 0xE8);
        let factor = platform::read_f32(crate::platform::rel(0x807C_89E8) + slot * 4);
        let step = platform::read_f32(crate::platform::rel(0x807C_89F0) + (slot ^ 1) * 4);
        platform::write_f32(actor + 0xE8, current + step);
        if (current + step) * factor < limit {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8BA0));
            return;
        }
    } else {
        platform::write_i32(actor + 0x420, platform::read_i32(actor + 0x420) - 1);
    }

    abi_call1!(0x8006_CD40, actor);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );
}

/// Moves the actor along the normalized `+0x440` - position vector and retires
/// it when `+0x434` reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80659D30` at `0x80659D30` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659d30_FUN_80659d30.c`
///
/// # Arguments
/// * `actor` - actor; target at `+0x440`, speed `+0x10C`, heading `+0x100`,
///   timer `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80170980` (normalize), `0x8006A4B0`, `0x80198660`
/// (cue `0x1EC`) and `0x80162510`; writes the position and the `+0xDC..+0xE4`
/// velocity triple.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// medium - every read, store and call is literal; the vector/timer roles are
/// `// inferred:` from the paired handler [`fn_80659ea0`].
pub unsafe fn fn_80659d30(actor: usize) {
    let mut delta = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x440) - crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        platform::read_f32(actor + 0x444) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        platform::read_f32(actor + 0x448) - crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(platform::read_u16(actor + 0x43C))) as i16);
    // unknown: 0x80170980 normalizes a three-float vector in place.
    abi_call1!(0x8017_0980, delta.as_mut_ptr() as u32);

    let speed = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed();
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + speed * delta[0]);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + speed * delta[1]);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(crate::game::layouts::DBaseActor::at(actor as usize).pos().z() + speed * delta[2]);

    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );

    let frames = platform::read_i32(actor + 0x434) - 1;
    platform::write_i32(actor + 0x434, frames);
    if frames < 1 {
        abi_call1!(0x8016_2510, actor);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - platform::read_f32(actor + 0x428));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - platform::read_f32(actor + 0x42C));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - platform::read_f32(actor + 0x430));
    }
}

/// Tilts the actor back towards the per-slot limit and snaps onto a nearby
/// player's position.
///
/// # Original
/// - Ghidra: `FUN_80659EA0` at `0x80659EA0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659ea0_FUN_80659ea0.c`
///
/// # Arguments
/// * `actor` - actor; slot byte `+0x348`, tilt `+0xE8`, heading `+0x100`,
///   timer `+0x438`, target `+0x470`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40`, `0x8006A4B0`, `0x80198660` (cue `0x1EC`),
/// `0x80162D00` and dispatches `0x80828BE0`/`0x80828C20`.
///
/// # Safety
/// `actor` must be live; the player returned by `0x80162D00` must be valid
/// when non-null.
///
/// # Confidence
/// medium - every guard and store is literal; the tilt clamp and the capture
/// distance are `// inferred:` from the C arithmetic.
pub unsafe fn fn_80659ea0(actor: usize) {
    // observed: both tables are indexed with `slot ^ 1` in this body.
    let index = (platform::read_u8(actor + 0x348) ^ 1) as usize;
    let factor = platform::read_f32(crate::platform::rel(0x807C_89F0) + index * 4);
    let limit = platform::read_f32(crate::platform::rel(0x807C_89E8) + index * 4);
    let current = platform::read_f32(actor + 0xE8) + factor;
    platform::write_f32(actor + 0xE8, current);
    platform::write_u16(
        actor + 0x100,
        platform::read_u16(actor + 0x100).wrapping_add(platform::read_u16(actor + 0x43C)),
    );
    if limit.abs() <= current.abs() {
        platform::write_f32(actor + 0xE8, limit);
    }

    abi_call1!(0x8006_CD40, actor);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );

    let frames = platform::read_i32(actor + 0x438) - 1;
    platform::write_i32(actor + 0x438, frames);
    if frames == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8BE0));
        return;
    }

    let player = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x470)) as usize;
    if player != 0
        && platform::read_u8(player + 0x36C) == 0
        && platform::read_u8(player + 0x390) == 0
    {
        let record_object = vmethod0(player + 0x394, 0x28) as usize;
        let result = vmethod1(record_object, 0x14, 0x8035_8004);
        if result == 0
            && (platform::read_f32(player + 0xAC) - platform::read_f32(actor + 0xAC)).abs()
                < platform::read_f32(crate::platform::rel(0x807C_8AA4))
        {
            let height = platform::read_f32(player + 0xB0);
            platform::write_u32(actor + 0x440, platform::read_u32(player + 0xAC));
            platform::write_u32(actor + 0x444, platform::read_u32(player + 0xB0));
            platform::write_u32(actor + 0x448, platform::read_u32(player + 0xB4));
            platform::write_f32(actor + 0x444, height + platform::read_f32(crate::platform::rel(0x807C_8AA8)));
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8C20));
        }
    }
}

/// Speeds up the actor's spin and decelerates `+0x43C` down to `0x700`.
///
/// # Original
/// - Ghidra: `FUN_8065A0E0` at `0x8065A0E0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a0e0_FUN_8065a0e0.c`
///
/// # Arguments
/// * `actor` - actor; spin step at `+0x43C`, heading at `+0x100`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x43C` and `+0x100`, calls `0x8006CD90`, `0x8006CDE0`,
/// `0x8006CD40`, `0x8006A4B0` and plays cue `0x1EC` through `0x80198660`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the clamp, the two stores and every call are literal.
pub unsafe fn fn_8065a0e0(actor: usize) {
    let step = platform::read_u16(actor + 0x43C) as i16;
    let next = step.wrapping_sub(2);
    platform::write_u16(actor + 0x43C, next as u16);
    if next < 0x700 {
        platform::write_u16(actor + 0x43C, 0x700);
    }
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(platform::read_u16(actor + 0x43C))) as i16);

    abi_call1!(0x8006_CD90, actor);
    // observed: the export drops the `this` argument of 0x8006CDE0.
    platform::call1(0x8006_CDE0, actor as u32);
    abi_call1!(0x8006_CD40, actor);

    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );
}
