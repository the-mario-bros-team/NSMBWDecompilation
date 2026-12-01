//! `daEnCoinWind_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame update for the second `0xAE8` actor: holder, ground contact,
/// the untranslated spin step and the holder commit.
///
/// # Original
/// - Ghidra: `FUN_80a46cc0` at `0x80A46CC0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46cc0_FUN_80a46cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; holder at `+0x534`.
///
/// # Side effects
/// Calls `0x8007F950`, `0x80036A70`, `0x80A46BF0` and `0x8007FDA0`.
///
/// # Safety
/// The holder and the ground query must be valid.
///
/// # Confidence
/// medium - the four calls are literal; `0x80A46BF0` is not translated (its
/// export dereferences a null object on the no-player path), so it stays a
/// bare address.
pub unsafe fn fn_80a46cc0(this: usize) {
    call1(EN59_FN_8007F950, (this + 0x534) as u32);
    call1(EN59_FN_80036A70, this as u32);
    call1(crate::platform::rel(EN59_FN_80A46BF0), this as u32);
    call1(EN59_FN_8007FDA0, (this + 0x534) as u32);
}

/// Initialises the `0x6A8`-byte actor's model holder and limit block.
///
/// The placement call `0x8007FBF0` receives four `f64` constants from the
/// `0x80B2C7E0` block, the holder `+0x534` and a zero. The function then seeds
/// `+0xEC`, `+0xF8` and `+0x114`, writes the seven-word limit record at
/// `+0xAC4` (`0x80000000`, `0`, `0x1000`) and `+0xAD0` (`0x80000000`,
/// `0x8000`, `0x8000`), installs it through `0x8006D090` at `+0x1EC`, copies
/// `+0xAC` to `+0x238`, clears the `+0xADC` latch and draws the `+0x348` face
/// byte from `0x800B2EE0(2)`.
///
/// # Original
/// - Ghidra: `FUN_80a46d10` at `0x80A46D10` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46d10_FUN_80a46d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor being initialised.
///
/// # Side effects
/// Writes the model holder, eight words of the actor and the `+0x1EC`
/// collision record.
///
/// # Safety
/// The model holder, the `+0x1EC` record and the RNG must be valid.
///
/// # Confidence
/// high - every constant, offset and call is literal in the export.
pub unsafe fn fn_80a46d10(actor: usize) {
    call6_f64x4(
        W77_FN_8007FBF0,
        read_f32(crate::platform::rel(W77_DAT_80B2C7F0)) as f64,
        read_f32(crate::platform::rel(W77_DAT_80B2C7F4)) as f64,
        read_f32(crate::platform::rel(W77_DAT_80B2C7F8)) as f64,
        read_f32(crate::platform::rel(W77_DAT_80B2C7E0)) as f64,
        (actor + 0x534) as u32,
        0,
    );

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W77_DAT_80B2C7E4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(read_f32(crate::platform::rel(W77_DAT_80B2C7F0)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W77_DAT_80B2C7FC))));
    platform::write_u32(actor + 0xAC4, 0x8000_0000);
    platform::write_u32(actor + 0xAC8, 0);
    platform::write_u32(actor + 0xACC, 0x1000);
    platform::write_u32(actor + 0xAD0, 0x8000_0000);
    platform::write_u32(actor + 0xAD4, 0x8000);
    platform::write_u32(actor + 0xAD8, 0x8000);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        (actor + 0xAC4) as u32,
        0,
        (actor + 0xAD0) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
    platform::write_u32(actor + 0xADC, 0);
    crate::game::layouts::DActor::at(actor as usize).set_facing(call1(FN_800B2EE0, 2) as u8);
}

/// Frame step of the `0x6A8`-byte actor.
///
/// `0x80036A70` gates the update: a non-zero answer returns immediately.
/// Otherwise the `+0xE8` speed is damped by `0x80B2C80C` while `+0x740` is
/// clear and floored at `0x80B2C810`, the shared updates run, and the `+0xADC`
/// latch either probes the two object records `0x80B2C7E0`/`0x80B2C7E4` and
/// `0x80B2C814` through `0x8006FA40` or, once latched, asks the ground query
/// `0x80027B00` for a landing and applies a signed random speed from
/// `0x800B2F10(0x80B2C81C) + 0x80B2C818`.
///
/// # Original
/// - Ghidra: `FUN_80a46df0` at `0x80A46DF0` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46df0_FUN_80a46df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor whose speed, latch and timers are updated.
///
/// # Side effects
/// Writes `+0xE8`, `+0xADC`, `+0xAC4` and `+0x102`; runs the shared updates.
///
/// # Safety
/// The two probe records, the ground query and the actor's ancestors must be
/// valid.
///
/// # Confidence
/// high - the guard, both probe calls, the random speed and the yaw step are
/// literal.
pub unsafe fn fn_80a46df0(actor: usize) {
    call1(FN_8007F950, (actor + 0x534) as u32);

    if call1(W77_FN_80036A70, actor as u32) != 0 {
        return;
    }

    if platform::read_u32(actor + 0x740) == 0
        && read_f32(crate::platform::rel(W77_DAT_80B2C808)) < crate::game::layouts::DBaseActor::at(actor as usize).speed().x()
    {
        let slowed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() - read_f32(crate::platform::rel(W77_DAT_80B2C80C));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(slowed);
        if slowed < read_f32(crate::platform::rel(W77_DAT_80B2C810)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W77_DAT_80B2C7E4)));
        }
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if platform::read_u32(actor + 0xADC) == 0 {
        let mut first = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(W77_DAT_80B2C7E0))]);
        let mut second = crate::platform::GuestLocal::new( platform::read_u32(crate::platform::rel(W77_DAT_80B2C814)));
        let free = call1(FN_80072BC0, (actor + 0x1EC) as u32) == 0
            && call2(
                FN_8006FA40,
                (actor + 0x1EC) as u32,
                first.as_mut_ptr() as u32,
            ) == 0
            && call2(
                FN_8006FA40,
                (actor + 0x1EC) as u32,
                (second.as_mut_ptr() as *mut u32) as u32,
            ) == 0;
        if free {
            platform::write_u32(actor + 0xADC, 1);
            platform::write_u32(actor + 0xAC4, 0);
        }
    } else {
        let grounded = call4_f64(
            W77_FN_80027B00,
            read_f32(crate::platform::rel(W77_DAT_80B2C7E4)) as f64,
            actor as u32,
            0,
            1,
        );
        if grounded == 1 && platform::read_u32(actor + 0x740) == 1 {
            let jitter = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W77_DAT_80B2C81C)) as f64);
            let mut speed = read_f32(crate::platform::rel(W77_DAT_80B2C818)) + jitter;
            if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
                speed = -speed;
            }
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
        }
    }

    call1(W77_FN_80027D70, actor as u32);
    call1(FN_8007FDA0, (actor + 0x534) as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) + 0x400) as i16);
}
