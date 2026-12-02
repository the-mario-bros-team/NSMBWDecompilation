//! `daEnCoin_c`: 33 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Initialises the motion/holder block of the `0xA95`-state actor.
///
/// Runs `0x80027DD0` on the actor (whose receiver is only implicit in the
/// export), then `0x80027470(actor, 1)` to re-arm the motion with mode 1.
///
/// # Original
/// - Ghidra: `FUN_80a401d0` at `0x80A401D0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a401d0_FUN_80a401d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the enemy actor being initialised.
///
/// # Side effects
/// Everything the two engine calls do; nothing local.
///
/// # Safety
/// `actor` must be a live actor whose motion and model holders are valid.
///
/// # Confidence
/// medium - the two calls and the literal `1` are explicit; the receiver of
/// `0x80027DD0` is inferred from the live `r3`.
pub unsafe fn fn_80a401d0(actor: usize) {
    // inferred: Ghidra prints no argument for 0x80027DD0, but the actor is
    // still live in r3 at the call.
    call1(W77_FN_80027DD0, actor as u32);
    call2(W77_FN_80027470, actor as u32, 1);
}

/// Idle frame step of the `0xA95`-state actor.
///
/// The local guard `0x80A3F450` is polled first; a non-zero result skips the
/// whole body. Otherwise the actor runs the two shared updates, the
/// `0x80B2C53C`-argument ground query and the motion tail.
///
/// # Original
/// - Ghidra: `FUN_80a40220` at `0x80A40220` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40220_FUN_80a40220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the enemy actor in its idle state.
///
/// # Side effects
/// Runs the shared actor updates and the ground query.
///
/// # Safety
/// The actor and every engine callee must be valid.
///
/// # Confidence
/// medium - all four calls are literal; `0x80A3F450`'s argument is inferred
/// from the live `r3`.
pub unsafe fn fn_80a40220(actor: usize) {
    // inferred: the local guard receives the actor in r3.
    if call1(crate::platform::rel(W77_FN_80A3F450), actor as u32) == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        call4_f64(
            W77_FN_80027B00,
            read_f32(crate::platform::rel(W77_DAT_80B2C53C)) as f64,
            actor as u32,
            0,
            1,
        );
        call1(W77_FN_80027D70, actor as u32);
    }
}

/// Fires one ammo drop and decrements the `+0xA94` counter.
///
/// The actor's own guard and helpers run first, then the `+0xA94` byte selects
/// a horizontal step from `0x80B2C610` and a vertical offset from
/// `0x80B2C61C`. The sign of the horizontal step follows the `+0x348` face
/// byte. The resulting three-word position (`+0x6E8`, `+0x6EC`, `+0x6F0`) is
/// passed to the drop effect `0x80064610` with effect id `0x191` and a
/// variant word `(count - 1) * 0x100 | 1`.
///
/// # Original
/// - Ghidra: `FUN_80a40390` at `0x80A40390` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40390_FUN_80a40390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor whose drop counter is non-zero.
///
/// # Side effects
/// Spawns one effect and writes `+0xA94` (`count - 1`).
///
/// # Safety
/// The actor and the effect manager must be valid.
///
/// # Confidence
/// medium - the table indexing, the sign test and the effect call are literal;
/// the counter's game meaning is inferred from the `count - 1` variant word.
pub unsafe fn fn_80a40390(actor: usize) {
    call1(crate::platform::rel(W77_FN_80A3F450), actor as u32);
    call1(FN_8006CD40, actor as u32);
    call1(crate::platform::rel(W77_FN_80A3F660), actor as u32);

    let count = platform::read_u8(actor + 0xA94);
    if count == 0 {
        return;
    }

    let step = read_f32(crate::platform::rel(W77_DAT_80B2C610) + count as usize * 4);
    let x = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        read_f32(actor + 0x6E8) - step
    } else {
        read_f32(actor + 0x6E8) + step
    };
    let y = read_f32(actor + 0x6EC)
        + read_f32(crate::platform::rel(W77_DAT_80B2C61C) + count as usize * 4);

    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = x.to_bits();
    position[1] = y.to_bits();
    position[2] = platform::read_u32(actor + 0x6F0);

    call5(
        FN_80064610,
        0x191,
        ((count - 1) as u32) * 0x100 | 1,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    platform::write_u8(actor + 0xA94, count - 1);
}

/// Forces the actor into `0x80B708A8` when its `+0xA54` object is gone.
///
/// `0x80162D00` resolves the handle stored at `+0xA54`; a zero result means
/// the object no longer exists, and the actor's `+0xD4` vtable slot is invoked
/// with the state descriptor `0x80B708A8`.
///
/// # Original
/// - Ghidra: `FUN_80a404a0` at `0x80A404A0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a404a0_FUN_80a404a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor holding the `+0xA54` handle.
///
/// # Side effects
/// May change the actor's state through its vtable.
///
/// # Safety
/// The actor's vtable, its `+0xD4` slot and the state object must be valid.
///
/// # Confidence
/// high - the lookup, the branch and the vtable call are literal.
pub unsafe fn fn_80a404a0(actor: usize) {
    if call1(FN_80162D00, platform::read_u32(actor + 0xA54)) == 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W77_STATE_80B708A8),
        );
    }
}

/// Timer step gated by the `+0x60C` flag word.
///
/// When bit 0 of `+0x60C` is clear the base update runs, the `+0xA86` timer is
/// either served (the `0x80097170` pitch request on `+0x534`) or counted down,
/// and reaching exactly 1 sets the two facing/phase bytes `+0x45D = 1` and
/// `+0x45C = 0` before the local helper runs. When bit 0 is set the actor is
/// simply retired through `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80a40530` at `0x80A40530` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40530_FUN_80a40530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor whose `+0x60C` flag and `+0xA86` timer are read.
///
/// # Side effects
/// Writes `+0xA86`, `+0x45C`, `+0x45D` and runs `0x80097170` on the model.
///
/// # Safety
/// The actor, its model holder and the state helpers must be valid.
///
/// # Confidence
/// medium - the flag test, the two writes and the retire call are literal; the
/// receiver of `0x8006CD40` is inferred from the live `r3`.
pub unsafe fn fn_80a40530(actor: usize) {
    if (platform::read_u32(actor + 0x60C) & 1) == 0 {
        // inferred: 0x8006CD40 receives the actor in r3 with no printed
        // argument.
        call1(FN_8006CD40, actor as u32);
        if platform::read_u16(actor + 0xA86) == 0 {
            // observed: `bl 0x8007F900` (not its neighbour 0x8007F950).
            call1(0x8007_F900, (actor + 0x534) as u32);
            call3_f64(
                W77_FN_80097170,
                read_f32(crate::platform::rel(W77_DAT_80B2C54C)) as f64,
                actor as u32,
                (actor + 0xAC) as u32,
            );
        } else {
            platform::write_u16(actor + 0xA86, platform::read_u16(actor + 0xA86) - 1);
        }
        if platform::read_u16(actor + 0xA86) == 1 {
            platform::write_u8(actor + 0x45D, 1);
            platform::write_u8(actor + 0x45C, 0);
        }
        call1(crate::platform::rel(W77_FN_80A3F660), actor as u32);
    } else {
        call1(FN_80162510, actor as u32);
    }
}

/// Frame step that rides the actor on the object named by `+0xA99`.
///
/// With `+0x348 == 1` the actor fetches the object behind the `+0xA99` slot
/// index, asks its `+0x3C0` vtable slot for a position vector, integrates the
/// `+0xEC` descent into `+0xA70`, and pins `+0xAC`/`+0xB0` to the object plus
/// that integrated offset. Otherwise the shared update runs. A `+0xA7C` mode
/// of `9` adds `0x800` to the `+0x102` yaw, and the `+0xA8A` timer either
/// fires the effect pair (`0x80060250`, `0x800E20A0`, retire) or counts down.
///
/// # Original
/// - Ghidra: `FUN_80a40630` at `0x80A40630` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40630_FUN_80a40630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor whose ride slot and timers are read.
///
/// # Side effects
/// Writes `+0xA70`, `+0xAC`, `+0xB0`, `+0x102`, `+0xA8A`; may spawn an effect
/// and retire the actor.
///
/// # Safety
/// The slot table, the ridden object and its vtable must be valid.
///
/// # Confidence
/// medium - every offset, the mode test and the timer are literal; the
/// argument of the `+0x3C0` slot and of `0x80060250` is inferred from `r3`.
pub unsafe fn fn_80a40630(actor: usize) {
    // inferred: 0x8006CDE0 receives the actor in r3 with no printed argument.
    call1(FN_8006CDE0, actor as u32);

    if platform::read_u8(actor + 0x348) == 1 {
        let slot = platform::read_u8(actor + 0xA99) as i8;
        let rider = call1(FN_8005F900, slot as i32 as u32) as usize;
        let vtable = platform::read_u32(rider + 0x60) as usize;
        // inferred: the +0x3C0 slot takes the ridden object in r3 and returns
        // the address of its position vector.
        let vector = call1(platform::read_u32(vtable + 0x3C0) as usize, rider as u32) as usize;
        let dy = read_f32(vector + 4);
        let y = read_f32(actor + 0xA70) + read_f32(actor + 0xEC);
        write_f32(actor + 0xA70, y);
        platform::write_u32(actor + 0xAC, platform::read_u32(rider + 0xAC));
        write_f32(actor + 0xB0, y + dy);
    } else {
        call1(FN_800955F0, actor as u32);
    }

    if platform::read_u32(actor + 0xA7C) == 9 {
        platform::write_u16(actor + 0x102, platform::read_u16(actor + 0x102).wrapping_add(0x800));
    }

    if platform::read_u16(actor + 0xA8A) == 0 {
        let slot = platform::read_u8(actor + 0xA99) as i8 as i32 as u32;
        call1(W77_FN_80060250, slot);
        call6_f64x2(
            W77_FN_800E20A0,
            read_f32(crate::platform::rel(W77_DAT_80B2C53C)) as f64,
            read_f32(crate::platform::rel(W77_DAT_80B2C53C)) as f64,
            platform::read_u32(W77_DAT_8042A050),
            actor as u32,
            0,
            slot,
        );
        call1(FN_80162510, actor as u32);
    } else {
        platform::write_u16(actor + 0xA8A, platform::read_u16(actor + 0xA8A) - 1);
    }
}

/// Resets the actor's speeds and the `+0xA8C`/`+0xA8E` pause counters.
///
/// `+0xE8` takes the `+0x348`-facing entry of the two-word table at
/// `0x80B2C628`, `+0xEC`/`+0xF0` take `0x80B2C630`/`0x80B2C53C`, the motion is
/// re-armed with mode 0, and the two counters are set to `6` and `0`.
///
/// # Original
/// - Ghidra: `FUN_80a40740` at `0x80A40740` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40740_FUN_80a40740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor being reset.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0`, `+0xA8C`, `+0xA8E` and re-arms the
/// motion.
///
/// # Safety
/// The actor and its motion state must be valid.
///
/// # Confidence
/// high - the table index, the three stores and the two counters are literal.
pub unsafe fn fn_80a40740(actor: usize) {
    // inferred: 0x80027DD0 receives the actor in r3 with no printed argument.
    call1(W77_FN_80027DD0, actor as u32);

    let forward = platform::read_u32(crate::platform::rel(W77_DAT_80B2C630));
    let stop = platform::read_u32(crate::platform::rel(W77_DAT_80B2C53C));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W77_DAT_80B2C628) + crate::game::layouts::DActor::at(actor as usize).facing() as usize * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(forward));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(stop));
    call2(W77_FN_80027470, actor as u32, 0);
    platform::write_u16(actor + 0xA8E, 0);
    platform::write_u16(actor + 0xA8C, 6);
}

/// Landing step: flips the yaw while `+0x45D` is set and retires the actor when
/// the stage reports the `3` scene and the ground has been reached.
///
/// # Original
/// - Ghidra: `FUN_80a3fb80` at `0x80A3FB80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fb80_FUN_80a3fb80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; flag `+0x45D`, model holder `+0x534`.
///
/// # Side effects
/// May call [`fn_80a3f660`], release the `+0x534` holder and call
/// `0x80064D10(this, 1)`.
///
/// # Safety
/// The stage object at `0x80429DD0` must be readable and the holder live.
///
/// # Confidence
/// medium - every guard and call is literal; the `+0x9002C`/`+0x8FEC4` reads
/// follow the stage-object convention of [`fn_80a98ea0`].
pub unsafe fn fn_80a3fb80(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_F450u32), || fn_80a3f450(this)) != 0 {
        return;
    }
    if platform::read_u8(this + 0x45D) != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A3_F660u32), || fn_80a3f660(this));
    }

    let stage = platform::read_u32(W117_DAT_80429DD0) as usize;
    if platform::read_u32(W117_DAT_80429CA0) != 2
        && platform::read_u8(stage + 0x9002C) == 3
        && crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= read_f32(stage + 0x8FEC4)
    {
        call1(W117_FN_8007F950, (this + 0x534) as u32);
        call2(W117_FN_80064D10, this as u32, 1);
    }
}

/// Re-enters mode `0x10`: places the `+0x534` model block and seeds the speed
/// triple and pitch.
///
/// # Original
/// - Ghidra: `FUN_80a3fc20` at `0x80A3FC20` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fc20_FUN_80a3fc20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor.
///
/// # Side effects
/// Writes `+0xA7C`, `+0xE8`, `+0xEC`, `+0xF0`, `+0x114`, `+0x348` and calls
/// `0x8007FBF0`/`0x80027470`.
///
/// # Safety
/// The model holder and the RNG must be usable.
///
/// # Confidence
/// high - the mode word, the four placement constants, the speed seeds and the
/// RNG call are literal.
pub unsafe fn fn_80a3fc20(this: usize) {
    platform::write_u32(this + 0xA7C, 0x10);
    call6_f64x4(
        W117_FN_8007FBF0,
        read_f32(crate::platform::rel(W117_DAT_80B2C574)) as f64,
        read_f32(crate::platform::rel(W117_DAT_80B2C568)) as f64,
        read_f32(crate::platform::rel(W117_DAT_80B2C540)) as f64,
        read_f32(crate::platform::rel(W117_DAT_80B2C54C)) as f64,
        (this + 0x534) as u32,
        0,
    );

    let zero = platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C578))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C57C))));

    call2(W117_FN_80027470, this as u32, 1);
    crate::game::layouts::DActor::at(this as usize).set_facing(call1(W117_FN_800B2EE0, 2) as u8);
}

/// Ground-follow step: runs the two base updates, queries the ground and
/// applies the `0x80B2C580`/`0x80B2C584` speed when the bounce counter is `1`.
///
/// # Original
/// - Ghidra: `FUN_80a3fcc0` at `0x80A3FCC0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fcc0_FUN_80a3fcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor.
///
/// # Side effects
/// Writes `+0xE8` and runs the motion tail `0x80027D70`.
///
/// # Safety
/// The ground query and the motion tail must be valid.
///
/// # Confidence
/// high - the guard, the random call, the sign test and the tail are literal.
pub unsafe fn fn_80a3fcc0(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_FAC0u32), || fn_80a3fac0(this)) != 0 {
        return;
    }
    call1(W117_FN_8006CDE0, this as u32);
    call1(W117_FN_800955F0, this as u32);

    let grounded = call4_f64(
        W117_FN_80027B00,
        read_f32(crate::platform::rel(W117_DAT_80B2C53C)) as f64,
        this as u32,
        0,
        1,
    );
    if grounded == 1 && platform::read_u32(this + 0x740) == 1 {
        let jitter = call1_f64_ret_f32(W117_FN_800B2F10, read_f32(crate::platform::rel(W117_DAT_80B2C584)) as f64) as f64;
        let mut speed = (read_f32(crate::platform::rel(W117_DAT_80B2C580)) as f64 + jitter) as f32;
        if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
            speed = -speed;
        }
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    }
    call1(W117_FN_80027D70, this as u32);
}

/// Chooses the speed triple for the current mode: the facing tables in mode `5`,
/// otherwise a random value from `+0xA78` scaled by `0x80B2C5D8`.
///
/// # Original
/// - Ghidra: `FUN_80a3fd70` at `0x80A3FD70` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fd70_FUN_80a3fd70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; mode `+0xA7C`, mask `+0xA78`.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC` and `+0xF0`, then re-arms the motion with mode `0`.
///
/// # Safety
/// The actor is live; `0x80027DD0` receives it in `r3`.
///
/// # Confidence
/// medium - the tables, the masks and the `2^52` conversion are literal; the
/// per-entry meanings of `0x80B2C588`/`0x80B2C5A8`/`0x80B2C5B8` are not
/// established.
pub unsafe fn fn_80a3fd70(this: usize) {
    // inferred: 0x80027DD0 receives the actor in r3 with no printed argument.
    call1(W117_FN_80027DD0, this as u32);

    let zero = platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C));
    let bits = platform::read_u32(this + 4) >> 4;
    if platform::read_i32(this + 0xA7C) == 5 {
        let row = ((bits & 0xF) >> 1 & 0xC) as usize;
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C588) + ((bits & 6) as usize + side) * 4)));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C5A8) + row * 4)));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    } else {
        let random = call1(W117_FN_800B2EE0, 0x10000);
        let masked = random & platform::read_u32(this + 0xA78);
        // The 2^52 bias of the export cancels: (2^52 + masked) - 2^52 = masked.
        let mut speed = masked as f32 / read_f32(crate::platform::rel(W117_DAT_80B2C5D8));
        if read_f32(this + 0xA68) <= speed {
            speed -= read_f32(this + 0xA64);
        }
        if random & 1 != 0 {
            speed = -speed;
        }

        let entry = ((random >> 2) & 0x1C) as usize;
        let vertical = if platform::read_i32(this + 0xA7C) == 0xB {
            read_f32(crate::platform::rel(W117_DAT_80B2C5DC)) + read_f32(crate::platform::rel(W117_DAT_80B2C5B8) + entry)
        } else {
            read_f32(crate::platform::rel(W117_DAT_80B2C54C)) + read_f32(crate::platform::rel(W117_DAT_80B2C5B8) + entry)
        };
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(vertical);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    }

    call2(W117_FN_80027470, this as u32, 0);
}

/// Landing step without the random bounce: runs the base updates, the ground
/// query and the motion tail.
///
/// # Original
/// - Ghidra: `FUN_80a3fec0` at `0x80A3FEC0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fec0_FUN_80a3fec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor (the export leaves the parameter untyped).
///
/// # Side effects
/// Runs the four engine calls; no local store.
///
/// # Safety
/// The actor must be live for the four callees.
///
/// # Confidence
/// high - the guard and the four calls are literal.
pub unsafe fn fn_80a3fec0(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_FAC0u32), || fn_80a3fac0(this)) != 0 {
        return;
    }
    call1(W117_FN_8006CDE0, this as u32);
    call1(W117_FN_800955F0, this as u32);
    call4_f64(
        W117_FN_80027B00,
        read_f32(crate::platform::rel(W117_DAT_80B2C53C)) as f64,
        this as u32,
        0,
        0,
    );
    call1(W117_FN_80027D70, this as u32);
}

/// Random horizontal speed with a fixed zero vertical and `+0x11C`, then
/// re-arms the motion with mode `1`.
///
/// # Original
/// - Ghidra: `FUN_80a3ff30` at `0x80A3FF30` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3ff30_FUN_80a3ff30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; mask `+0xA78`.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0` and `+0x11C` and re-arms the motion.
///
/// # Safety
/// The actor is live; `0x80027DD0` receives it in `r3`.
///
/// # Confidence
/// high - the guard-free body, the mask, the bias cancellation and the four
/// stores are literal.
pub unsafe fn fn_80a3ff30(this: usize) {
    // inferred: 0x80027DD0 receives the actor in r3 with no printed argument.
    call1(W117_FN_80027DD0, this as u32);

    let random = call1(W117_FN_800B2EE0, 0x10000);
    let masked = random & platform::read_u32(this + 0xA78);
    let mut speed = masked as f32 / read_f32(crate::platform::rel(W117_DAT_80B2C5D8));
    if read_f32(this + 0xA68) <= speed {
        speed -= read_f32(this + 0xA64);
    }
    if random & 1 != 0 {
        speed = -speed;
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);

    let zero = platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(zero));
    call2(W117_FN_80027470, this as u32, 1);
}

/// Bounce ladder: advances `+0x740` through the four phases, then chooses the
/// `0x80B2C5E8` speed from the `0x802DE514` angle class.
///
/// # Original
/// - Ghidra: `FUN_80a3fff0` at `0x80A3FFF0` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fff0_FUN_80a3fff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; trample counter `+0x740`, animation
///   `+0x1EC`.
///
/// # Side effects
/// Writes `+0x740`, `+0xEC`, `+0xE8`, `+0xF4`, `+0x11C`, plays sound `0x23A`
/// on the first trample, and runs the sound/effect tail plus the motion tail.
///
/// # Safety
/// The animation object, the sound manager and the `0x802EE4E0` table must be
/// readable.
///
/// # Confidence
/// medium - every branch, table and store is literal; the phase meanings are
/// inferred from the `0x802EE4E0` ladder.
pub unsafe fn fn_80a3fff0(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_F450u32), || fn_80a3f450(this)) != 0 {
        return;
    }

    call1(W117_FN_8006CD90, this as u32);
    call1(W117_FN_8006CDE0, this as u32);
    call1(W117_FN_800955F0, this as u32);

    let flags = call1(W117_FN_80096F60, this as u32);
    if flags != 0 {
        let phase = platform::read_i32(this + 0x740);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C))));
        if phase < 3 {
            platform::write_i32(this + 0x740, phase + 1);
            if phase + 1 == 1 {
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                call2(
                    W117_FN_8006A4B0,
                    position.as_mut_ptr() as u32,
                    (this + 0xAC) as u32,
                );
                call4(
                    W117_FN_80198C30,
                    platform::read_u32(W117_DAT_80429D60),
                    0x23A,
                    position.as_mut_ptr() as u32,
                    0,
                );
            }
            let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * read_f32(crate::platform::rel(W117_DAT_80B2C5FC));
            let step = platform::read_u32(this + 0x740) as usize;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(W117_DAT_802EE4E0 + step * 4)));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
        } else if phase == 3 {
            platform::write_u32(this + 0x740, 4);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C))));
        } else {
            let angle = if flags & 0x8000 == 0 {
                call2(W117_FN_800708C0, (this + 0x1EC) as u32, 0) as i16
            } else {
                crate::game::layouts::DActor::at(this as usize).rc().unk_2c()
            };
            let index = call1(W117_FN_802DE514, angle as i32 as u32) as u16;
            // 0x9FF - ((0x9FA < index) + 0x9FB): four classes, 0..3.
            let class = if index < 0x2D16 {
                if index < 0x2000 {
                    if index < 0x12EA {
                        4 - u32::from(index > 0x9FA)
                    } else {
                        2
                    }
                } else {
                    1
                }
            } else {
                0
            };
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C600))));
            let magnitude = read_f32(crate::platform::rel(W117_DAT_80B2C5E8) + class as usize * 4);
            let value = if angle < 0 { magnitude } else { -magnitude };
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(value);
        }
    }

    if call2(W117_FN_8006FA40, (this + 0x1EC) as u32, 0) != 0 {
        let speed = -crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    }

    call3_f64(
        W117_FN_80097170,
        read_f32(crate::platform::rel(W117_DAT_80B2C54C)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
    call1(W117_FN_80027D70, this as u32);
}

/// Idle/retire frame step of the `+0xA8C`/`+0xA8E` re-arm actor.
///
/// `0x80A3F450` is the actor's own "still active" guard. While it returns zero
/// the shared engine updates run, the `+0xA8C` countdown is decremented once
/// and reaching zero latches `+0xA8E = 1`; from then on every frame raises the
/// `0x80027B00` request with the constant at `0x80B2C53C`. The tail runs the
/// shared `0x80027D70` step.
///
/// # Original
/// - Ghidra: `FUN_80a407d0` at `0x80A407D0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a407d0_FUN_80a407d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the enemy actor holding the `+0xA8C`/`+0xA8E` pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xA8C`/`+0xA8E` and runs the engine update requests.
///
/// # Safety
/// The actor and every engine callee must be valid.
///
/// # Confidence
/// high - the guard, the two counters and every call are literal.
pub unsafe fn fn_80a407d0(actor: usize) {
    if call1(crate::platform::rel(W77_FN_80A3F450), actor as u32) != 0 {
        return;
    }
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if platform::read_u16(actor + 0xA8E) == 0 {
        if platform::read_u16(actor + 0xA8C) != 0 {
            platform::write_u16(actor + 0xA8C, platform::read_u16(actor + 0xA8C) - 1);
        }
        if platform::read_u16(actor + 0xA8C) == 0 {
            platform::write_u16(actor + 0xA8E, 1);
        }
    }
    if platform::read_u16(actor + 0xA8E) != 0 {
        call4_f64(
            W77_FN_80027B00,
            read_f32(crate::platform::rel(W77_DAT_80B2C53C)) as f64,
            actor as u32,
            0,
            0,
        );
    }
    call1(W77_FN_80027D70, actor as u32);
}

/// First speed-table initialiser of the re-arm actor.
///
/// The pattern index `(word[+0x04] >> 2) & 0x3C` selects the x speed from
/// `0x80B2C638` and the x offset from `0x80B2C658`. The offset minus the base
/// speed plus the `0x800B2F10` wobble becomes the z speed. The x speed is then
/// bent back toward `0x80B2C53C` by one `0x80B2C5FC` step, the model is placed
/// with `0x80027DD0`, `+0x114` is seeded from `0x80B2C680`, the model holder
/// receives the position, and the `+0x45D` branch applies the `0x80B2C684`
/// x scale and shadows `+0x114`/`+0xF8` into `+0x4F0`/`+0x4F4`. The tail
/// stores the mode at `+0xA74`, arms the `+0xA88` timer with `0x10` and clears
/// `+0x74A`.
///
/// # Original
/// - Ghidra: `FUN_80a40880` at `0x80A40880` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40880_FUN_80a40880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the re-arm actor; `+0x04` packs its pattern index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed triple, `+0x114`, `+0x4F0`/`+0x4F4`, `+0xA74`, `+0xA88`
/// and `+0x74A`; runs the model placement request.
///
/// # Safety
/// The actor and the model holder at `+0xAC` must be valid.
///
/// # Confidence
/// high - every table, constant and store is literal.
pub unsafe fn fn_80a40880(actor: usize) {
    let index = ((platform::read_u32(actor + 4) >> 2) & 0x3C) as usize;

    platform::write_u32(
        actor + 0xE8,
        platform::read_u32(crate::platform::rel(W126_DAT_80B2C638) + index),
    );

    let wobble = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C678)) as f64) as f64;
    let z = (read_f32(crate::platform::rel(W126_DAT_80B2C658) + index) - read_f32(crate::platform::rel(W126_DAT_80B2C678))) as f64 + wobble;
    write_f32(actor + 0xF0, read_f32(crate::platform::rel(W77_DAT_80B2C53C)));
    write_f32(actor + 0xEC, z as f32);

    if read_f32(crate::platform::rel(W77_DAT_80B2C53C)) <= read_f32(actor + 0xE8) {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C67C)) as f64) as f64;
        write_f32(
            actor + 0xE8,
            ((read_f32(actor + 0xE8) - read_f32(crate::platform::rel(W117_DAT_80B2C5FC))) as f64 + step) as f32,
        );
    } else {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C67C)) as f64) as f64;
        write_f32(
            actor + 0xE8,
            ((read_f32(crate::platform::rel(W117_DAT_80B2C5FC)) + read_f32(actor + 0xE8)) as f64 - step) as f32,
        );
    }

    call1(W77_FN_80027DD0, actor as u32);
    platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(W126_DAT_80B2C680)));
    call2(EN59_FN_80027510, actor as u32, 2);
    call2(W126_FN_800976B0, actor as u32, (actor + 0xAC) as u32);

    if platform::read_u8(actor + 0x45D) != 0 {
        let z = read_f32(actor + 0xEC) * read_f32(crate::platform::rel(W117_DAT_80B2C5DC));
        write_f32(actor + 0xE8, read_f32(actor + 0xE8) * read_f32(crate::platform::rel(W126_DAT_80B2C684)));
        write_f32(actor + 0xEC, z);
        platform::write_u32(actor + 0x4F0, platform::read_u32(actor + 0x114));
        platform::write_u32(actor + 0x4F4, platform::read_u32(actor + 0xF8));
    }

    platform::write_u32(actor + 0xA74, platform::read_u32(crate::platform::rel(W126_DAT_80B2C688)));
    platform::write_u16(actor + 0xA88, 0x10);
    platform::write_u8(actor + 0x74A, 0);
}

/// Second re-arm step, gated by the `+0xA88` timer helper.
///
/// When [`fn_80a3fb30`] reports zero the shared updates run and the engine
/// action query `0x80027A70` decides whether the actor may attack: on zero it
/// raises the `0x80027B00` request and, if `0x80065110` reports a live target,
/// switches the actor with `0x80027D00`. The tail always runs the shared
/// `0x80027D70` step.
///
/// # Original
/// - Ghidra: `FUN_80a409d0` at `0x80A409D0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a409d0_FUN_80a409d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the enemy actor holding the `+0xA88` timer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May run the target switch `0x80027D00` and the shared update requests.
///
/// # Safety
/// The actor, its target and the engine callees must be valid.
///
/// # Confidence
/// high - every branch and call is literal.
pub unsafe fn fn_80a409d0(actor: usize) {
    if fn_80a3fb30(actor) != 0 {
        return;
    }
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call1(EN59_FN_80027A70, actor as u32) == 0 {
        call4_f64(
            W77_FN_80027B00,
            read_f32(crate::platform::rel(W77_DAT_80B2C53C)) as f64,
            actor as u32,
            1,
            0,
        );
        if call1(FN_80065110, actor as u32) != 0 {
            call1(EN59_FN_80027D00, actor as u32);
        }
    }
    call1(W77_FN_80027D70, actor as u32);
}

/// Third speed-table initialiser: the `0x80B2C690` x-speed variant.
///
/// Same shape as [`fn_80a40880`] but the per-pattern table provides the first
/// speed word (`+0xE8`) directly. It sets the `+0xA9A` "retired" byte, seeds
/// `+0xAA8 = 8`, zeroes the other two speed words, steps the x speed toward the
/// constant at `0x80B2C53C` by `0x80B2C5FC`, and then runs the same
/// model/state tail as [`fn_80a40880`], ending with the `0x80027A70` action
/// query.
///
/// # Original
/// - Ghidra: `FUN_80a40a60` at `0x80A40A60` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40a60_FUN_80a40a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the re-arm actor; `+0x04` packs its pattern index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed triple, `+0xA9A`, `+0xAA8`, `+0x114`, `+0xF0`-family
/// fields and the `+0xA74`/`+0xA88`/`+0x74A` tail.
///
/// # Safety
/// The actor and its model holder must be valid.
///
/// # Confidence
/// high - the table, the offsets and the whole tail are literal.
pub unsafe fn fn_80a40a60(actor: usize) {
    let index = ((platform::read_u32(actor + 4) >> 2) & 0x3C) as usize;

    platform::write_u8(actor + 0xA9A, 1);
    let z = read_f32(crate::platform::rel(W126_DAT_80B2C690) + index);
    platform::write_u32(actor + 0xAA8, 8);
    write_f32(actor + 0xE8, z);
    write_f32(actor + 0xEC, read_f32(crate::platform::rel(W77_DAT_80B2C53C)));
    write_f32(actor + 0xF0, read_f32(crate::platform::rel(W77_DAT_80B2C53C)));

    if read_f32(crate::platform::rel(W77_DAT_80B2C53C)) <= z {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C570)) as f64) as f64;
        write_f32(
            actor + 0xE8,
            ((read_f32(actor + 0xE8) - read_f32(crate::platform::rel(W117_DAT_80B2C5FC))) as f64 + step) as f32,
        );
    } else {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C570)) as f64) as f64;
        write_f32(
            actor + 0xE8,
            ((read_f32(crate::platform::rel(W117_DAT_80B2C5FC)) + read_f32(actor + 0xE8)) as f64 - step) as f32,
        );
    }

    call1(W77_FN_80027DD0, actor as u32);
    platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(W126_DAT_80B2C680)));
    call2(EN59_FN_80027510, actor as u32, 2);
    call2(W126_FN_800976B0, actor as u32, (actor + 0xAC) as u32);

    if platform::read_u8(actor + 0x45D) != 0 {
        let z = read_f32(actor + 0xEC) * read_f32(crate::platform::rel(W117_DAT_80B2C5DC));
        write_f32(actor + 0xE8, read_f32(actor + 0xE8) * read_f32(crate::platform::rel(W126_DAT_80B2C684)));
        write_f32(actor + 0xEC, z);
        platform::write_u32(actor + 0x4F0, platform::read_u32(actor + 0x114));
        platform::write_u32(actor + 0x4F4, platform::read_u32(actor + 0xF8));
    }

    platform::write_u32(actor + 0xA74, platform::read_u32(crate::platform::rel(W126_DAT_80B2C688)));
    platform::write_u16(actor + 0xA88, 0x10);
    platform::write_u8(actor + 0x74A, 0);
    call1(EN59_FN_80027A70, actor as u32);
}

/// Frame step of the `+0xAA8` countdown variant.
///
/// The `+0xAA8` counter is decremented once per frame; while it equals `1` the
/// `+0xA9A` byte is cleared and, for class lane `0` only, the current position
/// is packaged with `0x8006A4B0` and handed to the sound manager as request
/// `0x238`. The tail forwards to [`fn_80a409d0`].
///
/// # Original
/// - Ghidra: `FUN_80a40ba0` at `0x80A40BA0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40ba0_FUN_80a40ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the enemy actor holding `+0xAA8` and the `+0x04` class word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAA8`/`+0xA9A`, raises sound request `0x238`, then runs
/// [`fn_80a409d0`].
///
/// # Safety
/// The actor, the sound manager word at `0x80429D60` and the model holder
/// must be valid.
///
/// # Confidence
/// medium - the counter, the lane test and both calls are literal; the sound
/// request's meaning is inferred from its position argument.
pub unsafe fn fn_80a40ba0(actor: usize) {
    if platform::read_u32(actor + 0xAA8) != 0 {
        platform::write_u32(actor + 0xAA8, platform::read_u32(actor + 0xAA8) - 1);
    }
    if platform::read_u32(actor + 0xAA8) == 1 {
        platform::write_u8(actor + 0xA9A, 0);
        if ((platform::read_u32(actor + 4) >> 4) & 0xF) == 0 {
            let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
            call2(
                FN_8006A4B0,
                position.as_mut_ptr() as u32,
                (actor + 0xAC) as u32,
            );
            call4(
                FN_80198C30,
                platform::read_u32(DAT_80429D60),
                0x238,
                position.as_mut_ptr() as u32,
                0,
            );
        }
    }
    crate::platform::in_frame(crate::platform::rel(0x80A4_09D0u32), || fn_80a409d0(actor));
}

/// Re-binds the actor to the scene object `0x80429DD0` when its class list is
/// empty.
///
/// The `0x801625B0`/`0x801625D0` walk visits the class-`0x25F` list and records
/// whether the last visited object's `+0x554` word is non-zero (`2`) or zero
/// (`1`). A result of `2` zeroes the `+0xDC` speed triple to the constant at
/// `0x80B2C54C`. A result of `0` (empty list) probes the scene grid at the
/// quantised position, detaches the old `+0xA4C` object through
/// `0x80161800`, attaches the scene object through `0x80161750`, rebuilds the
/// `+0x698` placement from `0x80078520`/`0x80014820`/`0x800146B0`, sets the
/// `+0x6A0` timer to `0x1E`, clears `+0xA7C` and enters
/// `0x80B706E8` through the `+0xD4` vtable slot.
///
/// # Original
/// - Ghidra: `FUN_80a40d90` at `0x80A40D90` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40d90_FUN_80a40d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the re-arm actor; its `+0xA4C` slot holds the current parent.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May zero the speed triple, re-parent the actor, rewrite `+0x698` and change
/// its state through the vtable.
///
/// # Safety
/// The class list, the scene object and the actor's vtable must be valid.
///
/// # Confidence
/// medium - every branch, offset and call is literal; the `+0x554` flag's
/// meaning and the `2`/`1` result codes are inferred from the two consumers.
pub unsafe fn fn_80a40d90(actor: usize) {
    let mut result = 0i32;
    // Both walkers read `r3`: the actor (first child), then the node (next).
    let mut node = call1(FN_801625B0, actor as u32);

    while node != 0 {
        let word = platform::read_u32(node as usize + 0x554);
        // observed: 1 - ((-x | x) >> 31) is 2 when the word is non-zero and 1
        // when it is zero.
        let negative = ((word.wrapping_neg() | word) as i32) >> 31;
        result = 1 - negative;
        node = call1(W126_FN_801625D0, node);
    }

    if result == 2 {
        platform::write_u32(actor + 0xDC, platform::read_u32(crate::platform::rel(W77_DAT_80B2C54C)));
        platform::write_u32(actor + 0xE0, platform::read_u32(crate::platform::rel(W77_DAT_80B2C54C)));
        platform::write_u32(actor + 0xE4, platform::read_u32(crate::platform::rel(W77_DAT_80B2C54C)));
    }

    if result == 0 {
        call4(
            W126_FN_800777B0,
            platform::read_u32(DAT_80429DD0),
            ((read_f32(actor + 0x6E8) as i32) & 0xFFFF) as u32,
            (((-(read_f32(actor + 0x6EC))) as i32) & 0xFFFF) as u32,
            2,
        );

        let previous = platform::read_u32(actor + 0xA4C) as usize;
        let current = platform::read_u32(DAT_80429DD0) as usize;
        if current != previous {
            if previous != 0 {
                // observed: the original adds 100 to the pointer and skips the
                // addend when the slot holds the -100 sentinel.
                let addend = if previous != 0xFFFF_FF9C { previous } else { 0 };
                call3(
                    EN59_FN_80161800,
                    (previous as u32).wrapping_add(100),
                    (actor + 0xA4C) as u32,
                    addend as u32,
                );
            }
            if current != 0 {
                let addend = if current != 0xFFFF_FF9C { current } else { 0 };
                call3(
                    EN59_FN_80161750,
                    (current as u32).wrapping_add(100),
                    (actor + 0xA4C) as u32,
                    addend as u32,
                );
            }
        }

        let handle = call2(EN59_FN_80078520, platform::read_u32(actor + 0xA4C), 0);
        call2(EN59_FN_80014820, handle, (actor + 0x698) as u32);
        platform::write_u16(actor + 0x6A0, 0x1E);
        call4_f64x3(
            EN59_FN_800146B0,
            read_f32(actor + 0x6E8) as f64,
            -(read_f32(actor + 0x6EC) as f64),
            read_f32(actor + 0xB4) as f64,
            (actor + 0x698) as u32,
        );
        platform::write_u32(actor + 0xA7C, 0);
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W126_STATE_80B706E8),
        );
    }
}

// --- 125h. `0x80A40290` coin bounce direction and probe point ----------------

/// Builds the `daEnCoin_c` bounce direction and the probe point.
///
/// The `+0xA95` byte indexes the four-entry angle table; `0.5 * cos` sets
/// `+0x0E8` and `-0.5 * sin` sets `+0x0EC`. The x component is negated on the
/// mirrored side only, while the y component is always negative. The probe
/// point is the actor position with `-8` on x and `+16` on y.
///
/// # Original
/// - Ghidra: `FUN_80a40290` at `0x80A40290` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40290_FUN_80a40290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the coin actor; `+0xA95` the bounce-table index, `+0x348` the side
///   byte, `+0x0AC/0x0B0/0x0B4` the position.
///
/// # Side effects
/// Writes `+0x0E8`, `+0x0EC` and the probe point `+0x6E8/0x6EC/0x6F0`.
///
/// # Safety
/// `+0xA95` is expected to be a small enum; the raw `lhax` has no bounds test.
///
/// # Confidence
/// high - the table values, the `0.5` amplitude, the two offsets and the
/// conditional negation are literal in the export.
pub unsafe fn fn_80a40290(this: usize) {
    let index = platform::read_u8(this + 0xA95) as usize;
    let angle16 = read_i16(crate::platform::rel(W143_TABLE_80B2C604) + index * 2);
    let angle = (angle16 as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2C60C));
    let amplitude = read_f32(crate::platform::rel(W143_F32_80B2C5FC));

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(amplitude * w141_cos16(angle));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-amplitude * w141_sin16(angle));
    if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }

    write_f32(
        this + 0x6E8,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() - read_f32(crate::platform::rel(W143_F32_80B2C540)),
    );
    write_f32(
        this + 0x6EC,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W143_F32_80B2C568)),
    );
    write_f32(this + 0x6F0, crate::game::layouts::DBaseActor::at(this as usize).pos().z());
}

// --- 126b. `docs/SPEC_WAVE143_ENEMIES.md` ready rows -------------------------

// --- 126b.1 `0x80A40CA0` `daEnCoin_c` water bob ------------------------------

/// Keeps a coin four units under the water line and drifts it along the flow.
///
/// The pitch `+0x102` advances `0x400` per frame, then `fn_80a3f450` runs the
/// retire/limit guard. While the coin is at or below the surface
/// (`water >= y`) its x takes the water manager's `+0x8C0` drift, y becomes
/// `(water - 4.0) + 4.0 * sin(phase)` and `+0xA84` advances `0x400`. A coin
/// above the surface keeps its position and phase for that frame.
///
/// # Original
/// - Ghidra: `FUN_80a40ca0` at `0x80A40CA0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40ca0_FUN_80a40ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnCoin_c` actor; `+0x102` the `s16` pitch, `+0xA84` the
///   `s16` bob phase, `+0x0AC/0x0B0` the x/y position.
///
/// # Side effects
/// Writes `+0x102`, `+0x0AC`, `+0x0B0` and, when the coin is at the surface,
/// `+0xA84`; calls `0x80A3F450` and `0x80237BD0`.
///
/// # Safety
/// The scene manager `0x80429DD0` and the water manager `0x8042A100` must be
/// mapped; `0x80429DD0 + 0x8FEC4` is the stage water level.
///
/// # Confidence
/// high - the `fcmpo`/`cror` predicate, both `0x400` steps, the `4.0` margin and
/// amplitude from one word, and the `1/256` `qr3` widening are literal.
pub unsafe fn fn_80a40ca0(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(0x400) as u16) as i16);
    let _ = crate::platform::in_frame(crate::platform::rel(0x80A3_F450u32), || fn_80a3f450(this));

    let water = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_C4);
    if water >= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
        let drift = read_f32(platform::read_u32(DAT_8042A100) as usize + 0x8C0);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + drift);

        let phase = read_i16(this + 0xA84);
        let amplitude = read_f32(crate::platform::rel(W135_DAT_80B2C56C));
        let bob = amplitude * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2C60C)));
        platform::write_u16(this + 0xA84, phase.wrapping_add(0x400) as u16);
        // observed: the phase advances after the sine, so frame n uses n-1.
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((water - amplitude) + bob);
    }
}


// ===========================================================================
// 7. Wave 4: state tables, constructors, and damage responders
//
// This section continues the same evidence-driven pass. The tables below were
// deferred by waves 2 and 3 because they are mostly larger actors; each one
// still has the same shape:
//
//   name object (0x8015F7C0) -> state vtable overwrite -> nine-word parameter
//   copy -> push onto the global list (0x80A00160).
//
// `register_state` above implements that shape once. All the state names here
// come from the engine's own `daEn<Class>_c::StateID_*` strings, so the class
// labels are evidence, not guesses. Where the export truncates a name at 16
// characters the comment keeps the truncation instead of inventing a suffix.
//
// The constructors follow the section-3 pattern: allocate, run the base actor
// constructor, install the class vtable at `+0x060`, then initialise the
// class-specific sub-objects. Three damage/animation responders close the
// section; they are the functions that bind the `damage` animation clips to
// the actor's model holders.
// ===========================================================================

/// Registers the sixteen `daEnCoin_c` states.
///
/// States in link order: `Move`, `WaitDown`, `Jump`, `Down`, `SwimDown`,
/// `Swim`, `FiveBlockWai` (five-block wait), `FiveBlockMov` (five-block move),
/// `DemoUp`, `EggBlock`, `BlockJump`, `BlockDownJum` (truncated block-down
/// jump), `WaterStream`, `IceWait`, `EatOut`, `DieGoal`.
///
/// `EatOut` and `DieGoal` are the only states with a tenth callback word; the
/// other fourteen share vtable `0x80B3F928` and callback `0x80A41DC0`.
///
/// # Original
/// - Ghidra: `FUN_80a41180` at `0x80A41180` (3,124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a41180_FUN_80a41180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates sixteen `fState` records and link nodes, then pushes each onto the
/// global list at `0x80B6E500`.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - sixteen distinct `daEnCoin_c::StateID_*` strings in the export.
pub unsafe fn register_coin_states() {
    register_state(
        crate::platform::rel(0x80B7_06D8),
        crate::platform::rel(0x80B7_06E8),
        crate::platform::rel(0x80B3_F708), // s__daEnCoin_c__StateID_Move_ + 1
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F4C8),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0718),
        crate::platform::rel(0x80B7_0728),
        crate::platform::rel(0x80B3_F724), // StateID_WaitDown
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F4EC),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0758),
        crate::platform::rel(0x80B7_0768),
        crate::platform::rel(0x80B3_F744), // StateID_Jump
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F510),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0798),
        crate::platform::rel(0x80B7_07A8),
        crate::platform::rel(0x80B3_F760), // StateID_Down
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F534),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_07D8),
        crate::platform::rel(0x80B7_07E8),
        crate::platform::rel(0x80B3_F77C), // StateID_SwimDown
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F558),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0818),
        crate::platform::rel(0x80B7_0828),
        crate::platform::rel(0x80B3_F79C), // StateID_Swim
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F57C),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0858),
        crate::platform::rel(0x80B7_0868),
        crate::platform::rel(0x80B3_F7B8), // StateID_FiveBlockWai
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F5A0),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0898),
        crate::platform::rel(0x80B7_08A8),
        crate::platform::rel(0x80B3_F7DC), // StateID_FiveBlockMov
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F5C4),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_08D8),
        crate::platform::rel(0x80B7_08E8),
        crate::platform::rel(0x80B3_F800), // StateID_DemoUp
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F5E8),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0918),
        crate::platform::rel(0x80B7_0928),
        crate::platform::rel(0x80B3_F81C), // StateID_EggBlock
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F60C),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0958),
        crate::platform::rel(0x80B7_0968),
        crate::platform::rel(0x80B3_F83C), // StateID_BlockJump
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F630),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0998),
        crate::platform::rel(0x80B7_09A8),
        crate::platform::rel(0x80B3_F85C), // StateID_BlockDownJum (truncated)
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F654),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_09D8),
        crate::platform::rel(0x80B7_09E8),
        crate::platform::rel(0x80B3_F880), // StateID_WaterStream
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F678),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0A18),
        crate::platform::rel(0x80B7_0A28),
        crate::platform::rel(0x80B3_F8A0), // StateID_IceWait
        crate::platform::rel(0x80B3_F928),
        crate::platform::rel(0x80B3_F69C),
        crate::platform::rel(0x80A4_1DC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0A58),
        crate::platform::rel(0x80B7_0A64),
        crate::platform::rel(0x80B3_F8BC), // StateID_EatOut
        crate::platform::rel(0x80B3_F8F4),
        crate::platform::rel(0x80B3_F6C0),
        crate::platform::rel(0x80A4_1E20),
        Some(call0_ret_u32(crate::platform::rel(0x80A4_1E90))),
    );
    register_state(
        crate::platform::rel(0x80B7_0A98),
        crate::platform::rel(0x80B7_0AA4),
        crate::platform::rel(0x80B3_F8D8), // StateID_DieGoal
        crate::platform::rel(0x80B3_F8F4),
        crate::platform::rel(0x80B3_F6E4),
        crate::platform::rel(0x80A4_1E20),
        Some(call0_ret_u32(crate::platform::rel(0x80A4_1E80))),
    );
}

/// Common `daEnCoin_c` state callback.
///
/// The Coin state table at `0x80A41180` registers this function for fourteen
/// states; `EatOut` and `DieGoal` use [`fn_80a41e20`] instead. It calls the
/// shared state initialiser `0x8015F800(state, 0)` and, when the mode argument
/// is positive, the teardown hook `0x802B9280(state)`.
///
/// # Original
/// - Ghidra: `FUN_80a41dc0` at `0x80A41DC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a41dc0_FUN_80a41dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed by the registry drain.
/// * `mode` - `-1` on registration/drain, positive when the state is removed.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// May tear down the state object through `0x802B9280`.
///
/// # Safety
/// `state` must be a constructed state object or zero.
///
/// # Confidence
/// high - the table binds this address directly and both calls are explicit.
pub unsafe fn fn_80a41dc0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(0x8015_F800, state as u32, 0);
        if mode > 0 {
            call1(0x802B_9280, state as u32);
        }
    }
    state
}

/// Walks up to five `+0x30` owner links until one reports ready, then recurses
/// once on the next link.
///
/// Each step reads `owner = *(this + 0x30)`, calls virtual slot `+0x0C` on that
/// owner, and returns the *previous* object when the call is non-zero. After
/// five successful links the function recurses on the sixth owner instead of
/// looping; the original nests five identical blocks.
///
/// # Original
/// - Ghidra: `FUN_80a41f80` at `0x80A41F80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a41f80_FUN_80a41f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object with an owner pointer at `+0x30`.
///
/// # Returns
/// The first object whose owner is ready, or the recursive result.
///
/// # Side effects
/// None known; every call is a query.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// high - the five-step nesting and recursive tail are explicit.
pub unsafe fn fn_80a41f80(actor: usize) -> usize {
    let mut current = actor;
    for _ in 0..5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = owner;
    }
    crate::platform::in_frame(crate::platform::rel(0x80A4_1F80u32), || fn_80a41f80(platform::read_u32(current + 0x30) as usize))
}

/// Compares the part of an actor name after the last `:` with a supplied name.
///
/// `0x802E1C40` is the `strchr`-shaped helper: it finds `':'` and the code
/// skips it. The same suffix is extracted from virtual slot `+0x20` on the
/// actor, then `0x802E1AB4` (string compare) decides equality.
///
/// # Original
/// - Ghidra: `FUN_80a42060` at `0x80A42060` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42060_FUN_80a42060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object whose vtable `+0x20` returns a `char*` name.
/// * `name` - comparison string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// None; only string reads and virtual dispatch.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable valid.
///
/// # Confidence
/// medium - the helper roles are inferred from the `':'` argument and the
/// compare result; the export does not name either libc function.
pub unsafe fn fn_80a42060(actor: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(0x802E_1C40, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(actor) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, actor as u32) as usize;
    let own_colon = call2(0x802E_1C40, own_name as u32, 0x3A) as usize;
    call2(0x802E_1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Stores a new object handle at `+0xA54`.
///
/// The word is the handle that [`fn_80a404a0`] later resolves through
/// `0x80162D00`; this setter is the only writer in the block.
///
/// # Original
/// - Ghidra: `FUN_80a40f30` at `0x80A40F30` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40f30_FUN_80a40f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor whose handle slot is written.
/// - `handle`: the new object handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xA54`.
///
/// # Safety
/// `actor` must be a writable actor.
///
/// # Confidence
/// high - the single store is the whole body.
pub unsafe fn fn_80a40f30(actor: usize, handle: u32) {
    platform::write_u32(actor + 0xA54, handle);
}

/// Record teardown of the coin-family descriptor skeleton.
///
/// Clears the record's engine base through `0x8015F800` and, for a positive
/// removal mode, releases the record with `0x802B9280`. The record itself is
/// returned unchanged so the caller can keep chaining.
///
/// # Original
/// - Ghidra: `FUN_80a41e20` at `0x80A41E20` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a41e20_FUN_80a41e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the state record, or zero.
/// - `mode`: `-1` on registration, positive when the record is removed.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// May run the engine clear and the record release.
///
/// # Safety
/// `state` must be a constructed record or zero.
///
/// # Confidence
/// high - the guard, both calls and the return are literal.
pub unsafe fn fn_80a41e20(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the first shared base-class state descriptor, `0x80357D34`.
///
/// # Original
/// - Ghidra: `FUN_80a41e80` at `0x80A41E80` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a41e80_FUN_80a41e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357D34`.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn fn_80a41e80() -> u32 {
    W126_STATE_80357D34
}

/// Returns the shared `0x80358104` state descriptor.
///
/// This is the base-class record reused by the coin skeleton, not a class
/// name; the coin block's producer returns the same `main.dol` word.
///
/// # Original
/// - Ghidra: `FUN_80a41e90` at `0x80A41E90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a41e90_FUN_80a41e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358104`.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn fn_80a41e90() -> u32 {
    DAT_80358104 as u32
}

/// First `0x802DCBFC` argument-swapping forwarder of the coin skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a42120` at `0x80A42120` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42120_FUN_80a42120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the deleting destructor.
///
/// # Confidence
/// low - the reshuffle is literal; the hidden `r12` this-adjust is not
/// modelled and neither word's role is established.
pub unsafe fn fn_80a42120(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second `0x802DCBFC` forwarder, byte-identical to [`fn_80a42120`].
///
/// # Original
/// - Ghidra: `FUN_80a42150` at `0x80A42150` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42150_FUN_80a42150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the deleting destructor.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80a42120`]; only the address differs.
pub unsafe fn fn_80a42150(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}

/// Emits the `0x191` object message with the caller's shape byte.
///
/// The shape occupies bits 12..19 of the flag word (`rlwinm r0,r4,12,12,19`,
/// eight bits wide, not four) and bit 0..3 carry the literal `9`.
///
/// # Original
/// - Ghidra: `FUN_80a40fa0` at `0x80A40FA0` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40fa0_FUN_80a40fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `position`: the 12-byte position record, passed as the factory's third
///   word (`r5`).
/// - `slot`: the caller's sign-extended shape/slot byte (`r4`).
///
/// # Returns
/// The factory's handle (`0` on failure).
///
/// # Side effects
/// Tail-branches to `0x80064610(0x191, flags, position, 0, 0)`.
///
/// # Safety
/// `position` must address a live record the factory may read.
///
/// # Confidence
/// high - the flag construction, the kind and both zero arguments are literal;
/// the kind's name comes from `docs/COVERAGE_WAVE77_ENEMIES.md`.
pub unsafe fn fn_80a40fa0(position: usize, slot: i32) -> u32 {
    // observed: `rlwinm r0,r4,12,12,19` == (byte & 0xFF) << 12, then `ori 9`.
    let flags = ((slot as u32 & 0xFF) << 12) | 9;
    call5(W140_FN_80064610, 0x191, flags, position as u32, 0, 0)
}
