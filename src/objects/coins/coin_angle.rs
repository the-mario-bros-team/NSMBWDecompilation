//! `daEnCoinAngle_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Retargets the coin and switches to the tracked state.
///
/// [`fn_80a42810`] is called to find a player; when it returns non-zero the
/// target link is written by [`fn_80a428b0`] and the class state switches
/// through `+0xD4` to `0x80353930`. Ghidra prints no argument for the search,
/// but the actor is still live in `r3`.
///
/// # Original
/// - Ghidra: `FUN_80a42bc0` at `0x80A42BC0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42bc0_FUN_80a42bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor being retargeted.
///
/// # Side effects
/// Writes the target block and may change state.
///
/// # Safety
/// The actor vtable and the target search must be valid.
///
/// # Confidence
/// medium - the search argument is inferred from the live register; the rest
/// of the flow is explicit.
pub unsafe fn fn_80a42bc0(actor: usize) {
    // inferred: Ghidra prints no argument for the search, but the actor is
    // still live in r3.
    let target = fn_80a42810(actor);
    if target != 0 {
        fn_80a428b0(actor, target);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            0x8035_3930,
        );
    }
}

/// Initialises the coin launch: resets the model transform, speeds and random
/// direction.
///
/// `0x8007FBF0` receives four constants (`0x80B2C6E4`, `0x80B2C6DC`,
/// `0x80B2C6D0`, `0x80B2C6D4`) plus the model block `+0x534` and a zero. The
/// speed fields are then loaded from `0x80B2C6D8`/`0x80B2C6E8`, the spin word
/// at `+0x114` from `0x80B2C6EC`, and the facing byte from `0x800B2EE0(2)`.
///
/// # Original
/// - Ghidra: `FUN_80a42c20` at `0x80A42C20` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42c20_FUN_80a42c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor being launched.
///
/// # Side effects
/// Writes the model block, speed fields, `+0x114`, `+0x348` and `+0xAD8`.
///
/// # Safety
/// The model block and RNG `0x800B2EE0` must be valid.
///
/// # Confidence
/// medium - the stores are explicit; the four `double` arguments are passed
/// through the f64 adapter because Ghidra prints them as doubles.
pub unsafe fn fn_80a42c20(actor: usize) {
    call6_f64x4(
        0x8007_FBF0,
        read_f32(crate::platform::rel(0x80B2_C6E4)) as f64,
        read_f32(crate::platform::rel(0x80B2_C6DC)) as f64,
        read_f32(crate::platform::rel(0x80B2_C6D0)) as f64,
        read_f32(crate::platform::rel(0x80B2_C6D4)) as f64,
        (actor + 0x534) as u32,
        0,
    );

    let shared = platform::read_u32(crate::platform::rel(0x80B2_C6D8));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(shared));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_C6E8))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(shared));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_C6EC))));

    call2(0x8002_7470, actor as u32, 0);
    crate::game::layouts::DActor::at(actor as usize).set_facing(call1(0x800B_2EE0, 2) as u8);
    platform::write_u32(actor + 0xAD8, 0);
}

/// Coin wait/landing update: ground check, horizontal nudge and yaw align.
///
/// `0x80A3FAC0` is a guard (non-zero means "skip"). Otherwise the shared actor
/// updates run, `0x80027B00` tests the ground with `0x80B2C6D8`, and when it
/// returns 1 and `+0x740 == 1` a random speed from `0x800B2F10(0x80B2C6F4)`
/// plus `0x80B2C6F0` is applied (negated when `+0x348` is non-zero). The
/// `+0xAD8` latch then moves `+0x104` toward zero with mask `0x400`.
///
/// # Original
/// - Ghidra: `FUN_80a42cc0` at `0x80A42CC0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42cc0_FUN_80a42cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor in its wait/landing state.
///
/// # Side effects
/// Writes `+0xE8`, `+0xAD8` and `+0x104`; runs the shared actor updates.
///
/// # Safety
/// The actor and the ground-query helpers must be valid.
///
/// # Confidence
/// high - the guard, the random call, the sign test and the yaw clamp are
/// explicit.
pub unsafe fn fn_80a42cc0(actor: usize) {
    // inferred: 0x80A3FAC0 is a guard that receives the actor in r3.
    if call1(crate::platform::rel(0x80A3_FAC0), actor as u32) != 0 {
        return;
    }

    call1(0x8006_CDE0, actor as u32);
    call1(0x8009_55F0, actor as u32);

    let grounded = call4_f64(
        0x8002_7B00,
        read_f32(crate::platform::rel(0x80B2_C6D8)) as f64,
        actor as u32,
        0,
        1,
    );
    if grounded == 1 && platform::read_u32(actor + 0x740) == 1 {
        let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(0x80B2_C6F4)) as f64) as f64;
        let mut speed = (read_f32(crate::platform::rel(0x80B2_C6F0)) as f64 + jitter) as f32;
        if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
            speed = -speed;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
        platform::write_u32(actor + 0xAD8, 1);
    }

    if platform::read_u32(actor + 0xAD8) != 0 {
        let mut yaw = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
        if call3(0x8015_F4F0, yaw.as_mut_ptr() as u32, 0, 0x400) != 0 {
            platform::write_u32(actor + 0xAD8, 0);
            yaw[0] = 0;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((yaw[0]) as i16);
    }

    call1(0x8002_7D70, actor as u32);
}
