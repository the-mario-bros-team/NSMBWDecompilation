//! `daEnKingKiller_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Runs the `+0xD4` state switch and the `+0x58C` holder tick.
///
/// When the `+0x500` timer is zero and [`fn_80aaf470`] reports the actor inside
/// the band, sound `0x1C2` plays at the actor position and the class `+0xD4`
/// slot switches to the `0x80B74F90` record. The holder's `+0x14` slot always
/// runs afterwards.
///
/// # Original
/// - Ghidra: `FUN_80aaf500` at `0x80AAF500` (160 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aaf500_FUN_80aaf500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May switch state and request a sound; ticks the holder.
///
/// # Safety
/// The class vtable and the holder vtable must be live.
///
/// # Confidence
/// high - the gate, the sound id and both virtual calls are literal.
pub unsafe fn fn_80aaf500(actor: usize) {
    if platform::read_u16(actor + 0x500) == 0 && fn_80aaf470(actor) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            W125_FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call4(
            W125_FN_80198C30,
            platform::read_u32(W125_SOUND_80429D60),
            0x1C2,
            position.as_mut_ptr() as u32,
            0,
        );
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W125_RECORD_80B74F90),
        );
    }
    let holder = platform::read_u32(actor + 0x58C) as usize;
    call1(
        platform::read_u32(holder + 0x14) as usize,
        (actor + 0x58C) as u32,
    );
}

/// Places the actor at one of the four spawn planes and seeds its speeds.
///
/// The side byte `+0x348` indexes three halfword attitude rows at
/// `0x80B2F9D8`/`0x80B2F9E0`/`0x80B2F9E8` (x, y and z Euler words) and two
/// speed rows: `0x80B2F9F0` supplies the x factor and `0x80B2FA00` the y
/// factor, both scaled by `+0x1808`. `+0x1815` clears, z speed becomes `0.0`,
/// and the x or y coordinate is snapped to the scene edge plus `128.0` or
/// `112.0`.
///
/// # Original
/// - Ghidra: `FUN_80aaf5a0` at `0x80AAF5A0` (320 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aaf5a0_FUN_80aaf5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1815`, `+0x100`, `+0x102`, `+0x1804`, `+0xE8`, `+0xEC`, `+0xF0`
/// and one of `+0xAC`/`+0xB0`; resets two body objects.
///
/// # Safety
/// The actor and the scene manager must be readable/writable.
///
/// # Confidence
/// high - all three attitude rows and both speed rows were read from the ELF;
/// every store is literal.
pub unsafe fn fn_80aaf5a0(actor: usize) {
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let x_factor = read_f32(crate::platform::rel(W125_F32_80B2F9F0) + side * 4);
    let y_factor = read_f32(crate::platform::rel(W125_F32_80B2FA00) + side * 4);
    let euler_x = platform::read_u16(crate::platform::rel(W125_U16_80B2F9D8) + side * 2);
    let euler_y = platform::read_u16(crate::platform::rel(W125_U16_80B2F9E0) + side * 2);
    let euler_z = platform::read_u16(crate::platform::rel(W125_U16_80B2F9E8) + side * 2);

    platform::write_u8(actor + 0x1815, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((euler_x) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((euler_y) as i16);
    platform::write_u16(actor + 0x1804, euler_z);
    let speed = read_f32(actor + 0x1808);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed * x_factor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed * y_factor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W125_F32_80B2F994))));

    match side {
        0 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(W125_SCENE + 0x38) - read_f32(crate::platform::rel(W125_F32_80B2FA10))),
        1 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(crate::platform::rel(W125_F32_80B2FA10))
                + read_f32(W125_SCENE + 0x38)
                + read_f32(W125_SCENE + 0x40)),
        2 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(crate::platform::rel(W125_F32_80B2F998)) + read_f32(W125_SCENE + 0x3C)),
        3 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y((read_f32(W125_SCENE + 0x3C) - read_f32(W125_SCENE + 0x44))
                - read_f32(crate::platform::rel(W125_F32_80B2F998))),
        _ => {}
    }

    call1(W125_FN_8008C330, (actor + 0x148) as u32);
    call1(W125_FN_8008C330, (actor + 0x6E0) as u32);
}

/// Drives the fifteen cable segments according to `+0x348`.
///
/// Sides 0 and 1 set the single scale word `0x80B2F990` (or `0x80B2FA14` for
/// side 1) on all fifteen `+0x90C + n*0xF0` segments; side 2 resets them and
/// the `+0x1EC` node to identity; every other side hides them. The `+0x58C`
/// holder ticks and the `+0x5B8` effect holder raises `Wm_en_kingkiller` at
/// `+0x17F4`/`+0x1800` together with sound `0x1C3`.
///
/// # Original
/// - Ghidra: `FUN_80aaf6f0` at `0x80AAF6F0` (364 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aaf6f0_FUN_80aaf6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the fifteen segment transforms, ticks two holders and raises one
/// effect and one sound.
///
/// # Safety
/// Every segment node, both holders and the effect name must be valid.
///
/// # Confidence
/// high - the three per-side loops, the effect name and the sound are literal.
pub unsafe fn fn_80aaf6f0(actor: usize) {
    call1(W125_FN_8006CD40, actor as u32);
    fn_80aaf3f0(actor);

    let variant = crate::game::layouts::DActor::at(actor as usize).facing();
    if variant < 2 {
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(W125_F32_80B2F990))]);
        if variant == 1 {
            scale[0] = platform::read_u32(crate::platform::rel(W125_F32_80B2FA14));
        }
        let mut segment = actor + 0x90C;
        for _ in 0..15 {
            call2(W125_FN_80072CB0, segment as u32, scale.as_ptr() as u32);
            segment += 0xF0;
        }
    } else if variant == 2 {
        let mut segment = actor + 0x90C;
        for _ in 0..15 {
            call1(W125_FN_8006DB30, segment as u32);
            segment += 0xF0;
        }
        call1(W125_FN_8006DB30, (actor + 0x1EC) as u32);
    } else {
        let mut segment = actor + 0x90C;
        for _ in 0..15 {
            call2(W125_FN_8006EF40, segment as u32, 0);
            segment += 0xF0;
        }
        call2(W125_FN_8006EF40, (actor + 0x1EC) as u32, 0);
    }

    let holder = platform::read_u32(actor + 0x58C) as usize;
    call1(
        platform::read_u32(holder + 0x14) as usize,
        (actor + 0x58C) as u32,
    );

    let effect = platform::read_u32(actor + 0x5B8) as usize;
    call6(
        platform::read_u32(effect + 0xA0) as usize,
        (actor + 0x5B8) as u32,
        crate::platform::rel(W125_NAME_80B54504) as u32,
        0,
        (actor + 0x17F4) as u32,
        (actor + 0x1800) as u32,
        0,
    );

    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        W125_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0x17F4) as u32,
    );
    call5(
        W125_FN_80198660,
        platform::read_u32(W125_SOUND_80429D5C),
        0x1C3,
        platform::read_u32(actor),
        position.as_mut_ptr() as u32,
        0,
    );
}
