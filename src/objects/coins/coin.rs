//! `daEnCoin_c`: 50 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a3de90Slot};
use crate::game::layouts::{ActUnk80a3de90, ActUnk80a3f6d0, ActUnk80a3f840, ActUnk80a3fa30, ActUnkRestoreHome};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor, DEn, DaEnCoin};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DBg, DaEnCoinBase, DaEnCoinCurrent, DaEnCoinNode, DaEnCoinOther, DaEnCoinParent};
use crate::game::layouts::{DaEnCoinVector};


/// Initialises the motion/holder block of the `0xA95`-state actor.
///
/// Runs `0x80027DD0` on the actor (whose receiver is only implicit in the
/// export), then `0x80027470(actor, 1)` to re-arm the motion with mode 1.
///
/// # Original
/// - Ghidra: `FUN_80a401d0` at `0x80A401D0` (56 bytes)
/// - Symbol: `daEnCoin_c::initializeState_SwimDown()`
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
pub unsafe fn initialize_state_swim_down(actor: usize) {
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
/// - Symbol: `daEnCoin_c::executeState_SwimDown()`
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
pub unsafe fn execute_state_swim_down(actor: usize) {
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
/// - Symbol: `daEnCoin_c::executeState_Swim()`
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
pub unsafe fn execute_state_swim(actor: usize) {
    call1(crate::platform::rel(W77_FN_80A3F450), actor as u32);
    call1(FN_8006CD40, actor as u32);
    call1(crate::platform::rel(W77_FN_80A3F660), actor as u32);

    let count = DaEnCoin::at(actor).drop_count();
    if count == 0 {
        return;
    }

    let step = read_f32(crate::platform::rel(W77_DAT_80B2C610) + count as usize * 4);
    let x = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        DaEnCoin::at(actor).home_x() - step
    } else {
        DaEnCoin::at(actor).home_x() + step
    };
    let y = DaEnCoin::at(actor).home_y()
        + read_f32(crate::platform::rel(W77_DAT_80B2C61C) + count as usize * 4);

    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = x.to_bits();
    position[1] = y.to_bits();
    position[2] = DaEnCoin::at(actor).home_z().to_bits();

    call5(
        FN_80064610,
        0x191,
        ((count - 1) as u32) * 0x100 | 1,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    DaEnCoin::at(actor).set_drop_count(count - 1);
}

/// Forces the actor into `0x80B708A8` when its `+0xA54` object is gone.
///
/// `0x80162D00` resolves the handle stored at `+0xA54`; a zero result means
/// the object no longer exists, and the actor's `+0xD4` vtable slot is invoked
/// with the state descriptor `0x80B708A8`.
///
/// # Original
/// - Ghidra: `FUN_80a404a0` at `0x80A404A0` (84 bytes)
/// - Symbol: `daEnCoin_c::executeState_FiveBlockWait()`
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
pub unsafe fn execute_state_five_block_wait(actor: usize) {
    if call1(FN_80162D00, DaEnCoin::at(actor).object_handle()) == 0 {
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
/// either served (a `0x80097170` call on the actor position, then the
/// background collider is entered) or counted down,
/// and reaching exactly 1 sets the in-water byte `+0x45D` to 1 and the byte
/// `+0x45C` to 0 before the local helper runs. When bit 0 is set the actor is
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
/// Writes `+0xA86`, `+0x45C`, `+0x45D`, runs `0x80097170` and enters the
/// background collider.
///
/// # Safety
/// The actor, its model holder and the state helpers must be valid.
///
/// # Confidence
/// medium - the flag test, the two writes and the retire call are literal; the
/// receiver of `0x8006CD40` is inferred from the live `r3`.
pub unsafe fn execute_state_five_block_move(actor: usize) {
    if (DaEnCoin::at(actor).retire_flags() & 1) == 0 {
        // inferred: 0x8006CD40 receives the actor in r3 with no printed
        // argument.
        call1(FN_8006CD40, actor as u32);
        if DaEnCoin::at(actor).phase_timer() == 0 {
            // observed: `bl 0x8007F900` (not its neighbour 0x8007F950).
            call1(0x8007_F900, (actor + DaEnCoin::OFFSET_BG_CTR) as u32);
            call3_f64(
                W77_FN_80097170,
                read_f32(crate::platform::rel(W77_DAT_80B2C54C)) as f64,
                actor as u32,
                (actor + DBaseActor::OFFSET_POS) as u32,
            );
        } else {
            platform::write_u16(actor + DaEnCoin::OFFSET_PHASE_TIMER, DaEnCoin::at(actor).phase_timer() - 1);
        }
        if DaEnCoin::at(actor).phase_timer() == 1 {
            DEn::at(actor).set_in_water(true);
            DEn::at(actor).set_unk_45c(false);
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
/// `+0xEC` descent into `+0xA70`, and pins x to the object's x and y to the
/// object's y plus that integrated offset. Otherwise the shared update runs. A `+0xA7C` mode
/// of `9` adds `0x800` to the `+0x102` yaw, and the `+0xA8A` timer either
/// fires the effect pair (`0x80060250`, `0x800E20A0`, retire) or counts down.
///
/// # Original
/// - Ghidra: `FUN_80a40630` at `0x80A40630` (272 bytes)
/// - Symbol: `daEnCoin_c::executeState_DemoUp()`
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
pub unsafe fn execute_state_demo_up_80a40630(actor: usize) {
    // inferred: 0x8006CDE0 receives the actor in r3 with no printed argument.
    call1(FN_8006CDE0, actor as u32);

    if DActor::at(actor).facing() == 1 {
        let slot = DaEnCoin::at(actor).ride_slot();
        let rider = call1(FN_8005F900, slot as i32 as u32) as usize;
        let vtable = platform::read_u32(rider + DBase::OFFSET_VPTR) as usize;
        // inferred: the +0x3C0 slot takes the ridden object in r3 and returns
        // the address of its position vector.
        let vector = call1(platform::read_u32(vtable + 0x3C0) as usize, rider as u32) as usize;
        let dy = DaEnCoinVector::at(vector).unk_4();
        let y = DaEnCoin::at(actor).integrated_descent() + DBaseActor::at(actor).speed().y();
        DaEnCoin::at(actor).set_integrated_descent(y);
        platform::write_u32(actor + DBaseActor::OFFSET_POS, DBaseActor::at(rider).pos().x().to_bits());
        DBaseActor::at(actor).pos().set_y(y + dy);
    } else {
        call1(FN_800955F0, actor as u32);
    }

    if platform::read_u32(actor + DaEnCoin::OFFSET_FORM) == 9 {
        DBaseActor::at(actor).angle().set_y(((DBaseActor::at(actor).angle().y() as u16).wrapping_add(0x800)) as i16);
    }

    if DaEnCoin::at(actor).fire_timer() == 0 {
        let slot = DaEnCoin::at(actor).ride_slot() as i32 as u32;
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
        platform::write_u16(actor + DaEnCoin::OFFSET_FIRE_TIMER, DaEnCoin::at(actor).fire_timer() - 1);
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
/// - Symbol: `daEnCoin_c::initializeState_EggBlock()`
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
pub unsafe fn initialize_state_egg_block(actor: usize) {
    // inferred: 0x80027DD0 receives the actor in r3 with no printed argument.
    call1(W77_FN_80027DD0, actor as u32);

    let forward = platform::read_u32(crate::platform::rel(W77_DAT_80B2C630));
    let stop = platform::read_u32(crate::platform::rel(W77_DAT_80B2C53C));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W77_DAT_80B2C628) + crate::game::layouts::DActor::at(actor as usize).facing() as usize * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(forward));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(stop));
    call2(W77_FN_80027470, actor as u32, 0);
    DaEnCoin::at(actor).set_pause_latch(0);
    DaEnCoin::at(actor).set_pause_counter(6);
}

/// Landing step: flips the yaw while `+0x45D` is set; when the stage reports the
/// `3` scene and the ground has been reached, releases the background collider
/// and calls `0x80064D10(this, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80a3fb80` at `0x80A3FB80` (152 bytes)
/// - Symbol: `daEnCoin_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fb80_FUN_80a3fb80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; flag `+0x45D`, model holder `+0x534`.
///
/// # Side effects
/// May call [`turn_yaw_and_flip`], release the `+0x534` holder and call
/// `0x80064D10(this, 1)`.
///
/// # Safety
/// The stage object at `0x80429DD0` must be readable and the holder live.
///
/// # Confidence
/// medium - every guard and call is literal; the `+0x9002C`/`+0x8FEC4` reads
/// follow the stage-object convention of [`fn_80a98ea0`].
pub unsafe fn execute_state_move_80a3fb80(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_F450u32), || can_run(this)) != 0 {
        return;
    }
    if platform::read_u8(this + DEn::OFFSET_IN_WATER) != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A3_F660u32), || turn_yaw_and_flip(this));
    }

    let stage = platform::read_u32(W117_DAT_80429DD0) as usize;
    if platform::read_u32(W117_DAT_80429CA0) != 2
        && DBg::at(stage).unk_9002c() == 3
        && crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= DBg::at(stage).unk_8fec4()
    {
        call1(W117_FN_8007F950, (this + DaEnCoin::OFFSET_BG_CTR) as u32);
        call2(W117_FN_80064D10, this as u32, 1);
    }
}

/// Re-enters mode `0x10`: updates the background collider and sets gravity and
/// facing.
///
/// # Original
/// - Ghidra: `FUN_80a3fc20` at `0x80A3FC20` (144 bytes)
/// - Symbol: `daEnCoin_c::initializeState_WaitDown()`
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
pub unsafe fn initialize_state_wait_down_80a3fc20(this: usize) {
    DaEnCoin::at(this).set_form((0x10) as i32);
    call6_f64x4(
        W117_FN_8007FBF0,
        read_f32(crate::platform::rel(W117_DAT_80B2C574)) as f64,
        read_f32(crate::platform::rel(W117_DAT_80B2C568)) as f64,
        read_f32(crate::platform::rel(W117_DAT_80B2C540)) as f64,
        read_f32(crate::platform::rel(W117_DAT_80B2C54C)) as f64,
        (this + DaEnCoin::OFFSET_BG_CTR) as u32,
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
/// - Symbol: `daEnCoin_c::executeState_WaitDown()`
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
pub unsafe fn execute_state_wait_down_80a3fcc0(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_FAC0u32), || check_coin_rearm_80a3fac0(this)) != 0 {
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
    if grounded == 1 && platform::read_u32(this + DaEnCoin::OFFSET_BOUNCE_PHASE) == 1 {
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
/// - Symbol: `daEnCoin_c::initializeState_Jump()`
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
pub unsafe fn initialize_state_jump_80a3fd70(this: usize) {
    // inferred: 0x80027DD0 receives the actor in r3 with no printed argument.
    call1(W117_FN_80027DD0, this as u32);

    let zero = platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C));
    let bits = FBase::at(this).params() >> 4;
    if DaEnCoin::at(this).form() == 5 {
        // observed 0x80A3FDB0: `rlwinm r5,r4,31,28,29` yields the byte offset
        // 0/4/8/12 directly, and `lfsx f2,r4,r5` uses it as a byte index.
        let row = ((bits & 0xF) >> 1 & 0xC) as usize;
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C588) + ((bits & 6) as usize + side) * 4)));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C5A8) + row)));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    } else {
        let random = call1(W117_FN_800B2EE0, 0x10000);
        let masked = random & DaEnCoin::at(this).speed_random_mask();
        // The 2^52 bias of the export cancels: (2^52 + masked) - 2^52 = masked.
        let mut speed = masked as f32 / read_f32(crate::platform::rel(W117_DAT_80B2C5D8));
        if DaEnCoin::at(this).speed_threshold() <= speed {
            speed -= DaEnCoin::at(this).speed_reduction();
        }
        if random & 1 != 0 {
            speed = -speed;
        }

        let entry = ((random >> 2) & 0x1C) as usize;
        let vertical = if DaEnCoin::at(this).form() == 0xB {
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
/// - Symbol: `daEnCoin_c::executeState_Jump()`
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
pub unsafe fn execute_state_jump_80a3fec0(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_FAC0u32), || check_coin_rearm_80a3fac0(this)) != 0 {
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
/// - Symbol: `daEnCoin_c::initializeState_Down()`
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
pub unsafe fn initialize_state_down_80a3ff30(this: usize) {
    // inferred: 0x80027DD0 receives the actor in r3 with no printed argument.
    call1(W117_FN_80027DD0, this as u32);

    let random = call1(W117_FN_800B2EE0, 0x10000);
    let masked = random & DaEnCoin::at(this).speed_random_mask();
    let mut speed = masked as f32 / read_f32(crate::platform::rel(W117_DAT_80B2C5D8));
    if DaEnCoin::at(this).speed_threshold() <= speed {
        speed -= DaEnCoin::at(this).speed_reduction();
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
/// - Symbol: `daEnCoin_c::executeState_Down()`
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
pub unsafe fn execute_state_down(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80A3_F450u32), || can_run(this)) != 0 {
        return;
    }

    call1(W117_FN_8006CD90, this as u32);
    call1(W117_FN_8006CDE0, this as u32);
    call1(W117_FN_800955F0, this as u32);

    let flags = call1(W117_FN_80096F60, this as u32);
    if flags != 0 {
        let phase = DaEnCoin::at(this).bounce_phase();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C))));
        if phase < 3 {
            DaEnCoin::at(this).set_bounce_phase(phase + 1);
            if phase + 1 == 1 {
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                call2(
                    W117_FN_8006A4B0,
                    position.as_mut_ptr() as u32,
                    (this + DBaseActor::OFFSET_POS) as u32,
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
            let step = platform::read_u32(this + DaEnCoin::OFFSET_BOUNCE_PHASE) as usize;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(W117_DAT_802EE4E0 + step * 4)));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
        } else if phase == 3 {
            DaEnCoin::at(this).set_bounce_phase((4) as i32);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C53C))));
        } else {
            let angle = if flags & 0x8000 == 0 {
                call2(W117_FN_800708C0, (this + DActor::OFFSET_BC) as u32, 0) as i16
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

    if call2(W117_FN_8006FA40, (this + DActor::OFFSET_BC) as u32, 0) != 0 {
        let speed = -crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    }

    call3_f64(
        W117_FN_80097170,
        read_f32(crate::platform::rel(W117_DAT_80B2C54C)) as f64,
        this as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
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
/// - Symbol: `daEnCoin_c::executeState_EggBlock()`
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
pub unsafe fn execute_state_egg_block(actor: usize) {
    if call1(crate::platform::rel(W77_FN_80A3F450), actor as u32) != 0 {
        return;
    }
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if DaEnCoin::at(actor).pause_latch() == 0 {
        if DaEnCoin::at(actor).pause_counter() != 0 {
            platform::write_u16(actor + DaEnCoin::OFFSET_PAUSE_COUNTER, DaEnCoin::at(actor).pause_counter() - 1);
        }
        if DaEnCoin::at(actor).pause_counter() == 0 {
            DaEnCoin::at(actor).set_pause_latch(1);
        }
    }
    if DaEnCoin::at(actor).pause_latch() != 0 {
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
/// `0x80B2C638` and an offset from `0x80B2C658`. The offset minus the base
/// speed plus the `0x800B2F10` wobble becomes the y speed. The x speed is then
/// bent back toward `0x80B2C53C` by one `0x80B2C5FC` step, the model is placed
/// with `0x80027DD0`, `+0x114` is seeded from `0x80B2C680`, the model holder
/// receives the position, and the `+0x45D` branch applies the `0x80B2C684`
/// x scale and shadows `+0x114`/`+0xF8` into `+0x4F0`/`+0x4F4`. The tail
/// stores the mode at `+0xA74`, arms the `+0xA88` timer with `0x10` and clears
/// `+0x74A`.
///
/// # Original
/// - Ghidra: `FUN_80a40880` at `0x80A40880` (320 bytes)
/// - Symbol: `daEnCoin_c::initializeState_BlockJump()`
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
pub unsafe fn initialize_state_block_jump(actor: usize) {
    let index = ((FBase::at(actor).params() >> 2) & 0x3C) as usize;

    DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C638) + index)));

    let wobble = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C678)) as f64) as f64;
    let z = (read_f32(crate::platform::rel(W126_DAT_80B2C658) + index) - read_f32(crate::platform::rel(W126_DAT_80B2C678))) as f64 + wobble;
    DBaseActor::at(actor).speed().set_z(read_f32(crate::platform::rel(W77_DAT_80B2C53C)));
    DBaseActor::at(actor).speed().set_y(z as f32);

    if read_f32(crate::platform::rel(W77_DAT_80B2C53C)) <= DBaseActor::at(actor).speed().x() {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C67C)) as f64) as f64;
        write_f32(
            actor + DBaseActor::OFFSET_SPEED,
            ((DBaseActor::at(actor).speed().x() - read_f32(crate::platform::rel(W117_DAT_80B2C5FC))) as f64 + step) as f32,
        );
    } else {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C67C)) as f64) as f64;
        write_f32(
            actor + DBaseActor::OFFSET_SPEED,
            ((read_f32(crate::platform::rel(W117_DAT_80B2C5FC)) + DBaseActor::at(actor).speed().x()) as f64 - step) as f32,
        );
    }

    call1(W77_FN_80027DD0, actor as u32);
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C680))));
    call2(EN59_FN_80027510, actor as u32, 2);
    call2(W126_FN_800976B0, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);

    if platform::read_u8(actor + DEn::OFFSET_IN_WATER) != 0 {
        let z = DBaseActor::at(actor).speed().y() * read_f32(crate::platform::rel(W117_DAT_80B2C5DC));
        write_f32(actor + DBaseActor::OFFSET_SPEED, DBaseActor::at(actor).speed().x() * read_f32(crate::platform::rel(W126_DAT_80B2C684)));
        DBaseActor::at(actor).speed().set_y(z);
        platform::write_u32(actor + DEn::OFFSET_SAVED_GRAVITY, DBaseActor::at(actor).gravity().to_bits());
        platform::write_u32(actor + DEn::OFFSET_SAVED_SPEED_TARGET_Y, DBaseActor::at(actor).speed_target().y().to_bits());
    }

    DaEnCoin::at(actor).set_launch_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C688))));
    DaEnCoin::at(actor).set_rearm_timer(0x10);
    DaEnCoin::at(actor).set_unk_74a(0);
}

/// Second re-arm step, gated by the `+0xA88` timer helper.
///
/// When [`tick_rearm_timer`] reports zero the shared updates run and the engine
/// action query `0x80027A70` decides whether the actor may attack: on zero it
/// raises the `0x80027B00` request and, if `0x80065110` reports a live target,
/// switches the actor with `0x80027D00`. The tail always runs the shared
/// `0x80027D70` step.
///
/// # Original
/// - Ghidra: `FUN_80a409d0` at `0x80A409D0` (140 bytes)
/// - Symbol: `daEnCoin_c::executeState_BlockJump()`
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
pub unsafe fn execute_state_block_jump(actor: usize) {
    if tick_rearm_timer(actor) != 0 {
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
/// Same shape as [`initialize_state_block_jump`] but the per-pattern table provides the first
/// speed word (`+0xE8`) directly. It sets the `+0xA9A` "retired" byte, seeds
/// `+0xAA8 = 8`, zeroes the other two speed words, steps the x speed toward the
/// constant at `0x80B2C53C` by `0x80B2C5FC`, and then runs the same
/// model/state tail as [`initialize_state_block_jump`], ending with the `0x80027A70` action
/// query.
///
/// # Original
/// - Ghidra: `FUN_80a40a60` at `0x80A40A60` (304 bytes)
/// - Symbol: `daEnCoin_c::initializeState_BlockDownJump()`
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
pub unsafe fn initialize_state_block_down_jump(actor: usize) {
    let index = ((FBase::at(actor).params() >> 2) & 0x3C) as usize;

    DaEnCoin::at(actor).set_retired(1);
    let z = read_f32(crate::platform::rel(W126_DAT_80B2C690) + index);
    DaEnCoin::at(actor).set_cue_countdown(8);
    DBaseActor::at(actor).speed().set_x(z);
    DBaseActor::at(actor).speed().set_y(read_f32(crate::platform::rel(W77_DAT_80B2C53C)));
    DBaseActor::at(actor).speed().set_z(read_f32(crate::platform::rel(W77_DAT_80B2C53C)));

    if read_f32(crate::platform::rel(W77_DAT_80B2C53C)) <= z {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C570)) as f64) as f64;
        write_f32(
            actor + DBaseActor::OFFSET_SPEED,
            ((DBaseActor::at(actor).speed().x() - read_f32(crate::platform::rel(W117_DAT_80B2C5FC))) as f64 + step) as f32,
        );
    } else {
        let step = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(W126_DAT_80B2C570)) as f64) as f64;
        write_f32(
            actor + DBaseActor::OFFSET_SPEED,
            ((read_f32(crate::platform::rel(W117_DAT_80B2C5FC)) + DBaseActor::at(actor).speed().x()) as f64 - step) as f32,
        );
    }

    call1(W77_FN_80027DD0, actor as u32);
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C680))));
    call2(EN59_FN_80027510, actor as u32, 2);
    call2(W126_FN_800976B0, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);

    if platform::read_u8(actor + DEn::OFFSET_IN_WATER) != 0 {
        let z = DBaseActor::at(actor).speed().y() * read_f32(crate::platform::rel(W117_DAT_80B2C5DC));
        write_f32(actor + DBaseActor::OFFSET_SPEED, DBaseActor::at(actor).speed().x() * read_f32(crate::platform::rel(W126_DAT_80B2C684)));
        DBaseActor::at(actor).speed().set_y(z);
        platform::write_u32(actor + DEn::OFFSET_SAVED_GRAVITY, DBaseActor::at(actor).gravity().to_bits());
        platform::write_u32(actor + DEn::OFFSET_SAVED_SPEED_TARGET_Y, DBaseActor::at(actor).speed_target().y().to_bits());
    }

    DaEnCoin::at(actor).set_launch_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C688))));
    DaEnCoin::at(actor).set_rearm_timer(0x10);
    DaEnCoin::at(actor).set_unk_74a(0);
    call1(EN59_FN_80027A70, actor as u32);
}

/// Frame step of the `+0xAA8` countdown variant.
///
/// The `+0xAA8` counter is decremented once per frame; while it equals `1` the
/// `+0xA9A` byte is cleared and, for class lane `0` only, the current position
/// is packaged with `0x8006A4B0` and handed to the sound manager as request
/// `0x238`. The tail forwards to [`execute_state_block_jump`].
///
/// # Original
/// - Ghidra: `FUN_80a40ba0` at `0x80A40BA0` (148 bytes)
/// - Symbol: `daEnCoin_c::executeState_BlockDownJump()`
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
/// [`execute_state_block_jump`].
///
/// # Safety
/// The actor, the sound manager word at `0x80429D60` and the model holder
/// must be valid.
///
/// # Confidence
/// medium - the counter, the lane test and both calls are literal; the sound
/// request's meaning is inferred from its position argument.
pub unsafe fn execute_state_block_down_jump(actor: usize) {
    if DaEnCoin::at(actor).cue_countdown() != 0 {
        platform::write_u32(actor + DaEnCoin::OFFSET_CUE_COUNTDOWN, DaEnCoin::at(actor).cue_countdown() - 1);
    }
    if DaEnCoin::at(actor).cue_countdown() == 1 {
        DaEnCoin::at(actor).set_retired(0);
        if ((FBase::at(actor).params() >> 4) & 0xF) == 0 {
            let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
            call2(
                FN_8006A4B0,
                position.as_mut_ptr() as u32,
                (actor + DBaseActor::OFFSET_POS) as u32,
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
    crate::platform::in_frame(crate::platform::rel(0x80A4_09D0u32), || execute_state_block_jump(actor));
}

/// Re-binds the actor to the scene object `0x80429DD0` when its class list is
/// empty.
///
/// The `0x801625B0`/`0x801625D0` walk visits the class-`0x25F` list and records
/// whether the last visited object's `+0x554` word is non-zero (`2`) or zero
/// (`1`). A result of `2` sets the scale triple (`+0xDC`) to the constant at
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
/// May rewrite the scale, re-parent the actor, rewrite `+0x698` and change
/// its state through the vtable.
///
/// # Safety
/// The class list, the scene object and the actor's vtable must be valid.
///
/// # Confidence
/// medium - every branch, offset and call is literal; the `+0x554` flag's
/// meaning and the `2`/`1` result codes are inferred from the two consumers.
pub unsafe fn execute_state_ice_wait(actor: usize) {
    let mut result = 0i32;
    // Both walkers read `r3`: the actor (first child), then the node (next).
    let mut node = call1(FN_801625B0, actor as u32);

    while node != 0 {
        let word = DaEnCoinNode::at(node as usize).unk_554();
        // observed: 1 - ((-x | x) >> 31) is 2 when the word is non-zero and 1
        // when it is zero.
        let negative = ((word.wrapping_neg() | word) as i32) >> 31;
        result = 1 - negative;
        node = call1(W126_FN_801625D0, node);
    }

    if result == 2 {
        DBaseActor::at(actor).scale().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W77_DAT_80B2C54C))));
        DBaseActor::at(actor).scale().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W77_DAT_80B2C54C))));
        DBaseActor::at(actor).scale().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W77_DAT_80B2C54C))));
    }

    if result == 0 {
        call4(
            W126_FN_800777B0,
            platform::read_u32(DAT_80429DD0),
            ((DaEnCoin::at(actor).home_x() as i32) & 0xFFFF) as u32,
            (((-(DaEnCoin::at(actor).home_y())) as i32) & 0xFFFF) as u32,
            2,
        );

        let previous = DaEnCoin::at(actor).parent_slot() as usize;
        let current = platform::read_u32(DAT_80429DD0) as usize;
        if current != previous {
            if previous != 0 {
                // observed: the original adds 100 to the pointer and skips the
                // addend when the slot holds the -100 sentinel.
                let addend = if previous != 0xFFFF_FF9C { previous } else { 0 };
                call3(
                    EN59_FN_80161800,
                    (previous as u32).wrapping_add(100),
                    (actor + DaEnCoin::OFFSET_PARENT_SLOT) as u32,
                    addend as u32,
                );
            }
            if current != 0 {
                let addend = if current != 0xFFFF_FF9C { current } else { 0 };
                call3(
                    EN59_FN_80161750,
                    (current as u32).wrapping_add(100),
                    (actor + DaEnCoin::OFFSET_PARENT_SLOT) as u32,
                    addend as u32,
                );
            }
        }

        let handle = call2(EN59_FN_80078520, DaEnCoin::at(actor).parent_slot(), 0);
        call2(EN59_FN_80014820, handle, (actor + DaEnCoin::OFFSET_PLACEMENT) as u32);
        DaEnCoin::at(actor).set_rebind_timer(0x1E);
        call4_f64x3(
            EN59_FN_800146B0,
            DaEnCoin::at(actor).home_x() as f64,
            -(DaEnCoin::at(actor).home_y() as f64),
            DBaseActor::at(actor).pos().z() as f64,
            (actor + DaEnCoin::OFFSET_PLACEMENT) as u32,
        );
        DaEnCoin::at(actor).set_form((0) as i32);
        let vtable = platform::read_u32(actor + DBase::OFFSET_VPTR) as usize;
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
pub unsafe fn initialize_state_swim(this: usize) {
    let index = DaEnCoin::at(this).bounce_angle_index() as usize;
    let angle16 = read_i16(crate::platform::rel(W143_TABLE_80B2C604) + index * 2);
    let angle = (angle16 as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2C60C));
    let amplitude = read_f32(crate::platform::rel(W143_F32_80B2C5FC));

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(amplitude * w141_cos16(angle));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-amplitude * w141_sin16(angle));
    if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }

    DaEnCoin::at(this).set_home_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() - read_f32(crate::platform::rel(W143_F32_80B2C540)));
    DaEnCoin::at(this).set_home_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W143_F32_80B2C568)));
    DaEnCoin::at(this).set_home_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z());
}

// --- 126b. `docs/SPEC_WAVE143_ENEMIES.md` ready rows -------------------------

// --- 126b.1 `0x80A40CA0` `daEnCoin_c` water bob ------------------------------

/// Keeps a coin four units under the water line and drifts it along the flow.
///
/// The pitch `+0x102` advances `0x400` per frame, then `can_run` runs the
/// retire/limit guard. While the coin is at or below the surface
/// (`water >= y`) the water manager's `+0x8C0` drift is added to its x, y becomes
/// `(water - 4.0) + 4.0 * sin(phase)` and `+0xA84` advances `0x400`. A coin
/// above the surface keeps its position and phase for that frame.
///
/// # Original
/// - Ghidra: `FUN_80a40ca0` at `0x80A40CA0` (208 bytes)
/// - Symbol: `daEnCoin_c::executeState_WaterStream()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a40ca0_FUN_80a40ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnCoin_c` actor; `+0x102` the `s16` pitch, `+0xA84` the
///   `s16` bob phase, `+0x0AC/0x0B0` the x/y position.
///
/// # Side effects
/// Writes `+0x102`, `+0x0AC`, `+0x0B0` and, when the coin is at the surface,
/// `+0xA84`; calls `0x80A3F450`.
///
/// # Safety
/// The scene manager `0x80429DD0` and the water manager `0x8042A100` must be
/// mapped; `0x80429DD0 + 0x8FEC4` is the stage water level.
///
/// # Confidence
/// high - the `fcmpo`/`cror` predicate, both `0x400` steps, the `4.0` margin and
/// amplitude from one word, and the `1/256` `qr3` widening are literal.
pub unsafe fn execute_state_water_stream(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(0x400) as u16) as i16);
    let _ = crate::platform::in_frame(crate::platform::rel(0x80A3_F450u32), || can_run(this));

    let water = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_C4);
    if water >= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
        let drift = read_f32(platform::read_u32(DAT_8042A100) as usize + 0x8C0);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + drift);

        let phase = read_i16(this + DaEnCoin::OFFSET_BOB_PHASE);
        let amplitude = read_f32(crate::platform::rel(W135_DAT_80B2C56C));
        let bob = amplitude * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2C60C)));
        DaEnCoin::at(this).set_bob_phase((phase.wrapping_add(0x400) as u16) as i16);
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
/// states; `EatOut` and `DieGoal` use [`state_init_or_teardown_copy`] instead. It calls the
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
pub unsafe fn state_init_or_teardown(state: usize, mode: i32) -> usize {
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
/// reading five owners the function recurses on the fifth instead of looping;
/// the original nests five identical blocks.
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
pub unsafe fn find_ready_owner(actor: usize) -> usize {
    let mut current = actor;
    for _ in 0..5 {
        let owner = DaEnCoinCurrent::at(current as usize).unk_30() as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = owner;
    }
    crate::platform::in_frame(crate::platform::rel(0x80A4_1F80u32), || find_ready_owner(current))
}

/// Compares the part of an actor name after its first `:` with a supplied name.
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
pub unsafe fn actor_name_suffix_equals(actor: usize, name: usize) -> bool {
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
/// The word is the handle that [`execute_state_five_block_wait`] later resolves through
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
pub unsafe fn set_object_handle_80a40f30(actor: usize, handle: u32) {
    DaEnCoin::at(actor).set_object_handle(handle);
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
pub unsafe fn state_init_or_teardown_copy(state: usize, mode: i32) -> usize {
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
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second `0x802DCBFC` forwarder: [`fn_80a42120`] with `0x24` in place of
/// `0x18`.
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
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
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
pub unsafe fn emit_shape_effect(position: usize, slot: i32) -> u32 {
    // observed: `rlwinm r0,r4,12,12,19` == (byte & 0xFF) << 12, then `ori 9`.
    let flags = ((slot as u32 & 0xFF) << 12) | 9;
    call5(W140_FN_80064610, 0x191, flags, position as u32, 0, 0)
}


/// Raises the actor's two "active" flags.
///
/// # Original
/// - Ghidra: `FUN_80a3de90` at `0x80A3DE90` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3de90_FUN_80a3de90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the word `1` at `+0xA90` and the byte `1` at `+0xA97`.
///
/// # Safety
/// `this` must be writable through `+0xA97`.
///
/// # Confidence
/// high - both stores and their constants are literal.
pub unsafe fn raise_active_flags(this: usize) {
    DaEnCoin::at(this).set_active_latch(1);
    DaEnCoin::at(this).set_contact_latch(1);
}

/// Counts down the rearm timer and, when it reaches zero, returns the result of
/// `0x80A3FAC0`.
///
/// # Original
/// - Ghidra: `FUN_80a3fb30` at `0x80A3FB30` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fb30_FUN_80a3fb30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; timer at `+0xA88`.
///
/// # Returns
/// The value returned by `0x80A3FAC0` when the timer expired, otherwise `0`.
///
/// # Side effects
/// Decrements `+0xA88` while it is non-zero and may call `0x80A3FAC0`.
///
/// # Safety
/// `this` must be writable through `+0xA88`; `0x80A3FAC0` must be callable.
///
/// # Confidence
/// medium - the decrement and the branch are literal; `0x80A3FAC0` is an
/// sibling ([`check_coin_rearm_80a3fac0`]) whose role is inferred from this call site.
pub unsafe fn tick_rearm_timer(this: usize) -> u32 {
    if DaEnCoin::at(this).rearm_timer() != 0 {
        let next = DaEnCoin::at(this).rearm_timer().wrapping_sub(1);
        DaEnCoin::at(this).set_rearm_timer(next);
    }
    if DaEnCoin::at(this).rearm_timer() == 0 {
        // observed: a tail branch with r3 still `this`.
        return call1(crate::platform::rel(0x80A3_FAC0), this as u32);
    }
    0
}

/// Launches the actor once its mode leaves the three idle values.
///
/// # Original
/// - Ghidra: `FUN_80a3f280` at `0x80A3F280` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f280_FUN_80a3f280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May call `0x80027E00` with `+0xA74` and the `+0xA90` active word.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the guard and the call are literal; the role of `0x80027E00` is
/// inferred from this single call site.
pub unsafe fn launch_with_speed(this: usize) -> u32 {
    let mode = DaEnCoin::at(this).form();
    if mode != 0
        && mode != 0xD
        && mode != 0x10
        && DaEnCoin::at(this).retired() == 0
    {
        // inferred: 0x80027E00 starts the actor with the +0xA74 speed; the
        // +0xA90 word is the "active" latch raised by raise_active_flags.
        call3_f64(
            W117_FN_80027E00,
            DaEnCoin::at(this).launch_speed() as f64,
            this as u32,
            DaEnCoin::at(this).active_latch(),
        );
    }
    1
}

/// Handles a contact from one of the six projectile kinds.
///
/// # Original
/// - Ghidra: `FUN_80a3f360` at `0x80A3F360` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f360_FUN_80a3f360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor.
/// - `other`: the contacting actor; category byte `+0x38C`, kind `+0x08`.
///
/// # Side effects
/// May spawn the `0x80A40FA0` effect at `(-8, +16)` from the actor position
/// and raises the `+0xAA0` latch.
///
/// # Safety
/// Both actors must be live; `other + 0x60` must hold a class vtable.
///
/// # Confidence
/// medium - the category test, the six kinds, the player-slot read and the
/// latch are literal; `0x80A40FA0` is truncated in the export and called by
/// address.
pub unsafe fn on_projectile_contact(this: usize, other: usize) {
    if DActor::at(other).kind() != 3 {
        return;
    }
    let kind = DaEnCoinOther::at(other).unk_8();
    if kind != 0x200
        && kind != 0x202
        && kind != 0x205
        && kind != 0x206
        && kind != 0x3B
        && kind != 0x47
    {
        return;
    }
    if DaEnCoin::at(this).contact_latch() != 0 {
        return;
    }

    let vtable = platform::read_u32(other + DBase::OFFSET_VPTR) as usize;
    let slot = call1(platform::read_u32(vtable + 0x6C) as usize, other as u32) as usize;
    // observed: `extsb r4` - the signed byte stays in r4 for 0x80A40FA0.
    let player = ActUnk80a3de90Slot::at(slot).unk_0() as i8 as i32;
    if player == -1 {
        return;
    }

    if DaEnCoin::at(this).form() == 0x10 {
        // observed: `addi r3,r1,8`; 0x80A40FA0 hands it to 0x80064610, which
        // keeps the address in a global (`0x80429D98`).
        let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        write_f32(base, DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(W117_DAT_80B2C540)));
        write_f32(base + 4, DBaseActor::at(this).pos().y() + read_f32(crate::platform::rel(W117_DAT_80B2C568)));
        platform::write_u32(base + 8, DBaseActor::at(this).pos().z().to_bits());
        call2(crate::platform::rel(W117_FN_80A40FA0), base as u32, player as u32);
    }
    DaEnCoin::at(this).set_contact_hit(1);
}

/// Tests whether the actor may run: it must not be retiring, a per-frame limit
/// slot must be free, and its mode must be one of the three ground states.
///
/// # Original
/// - Ghidra: `FUN_80a3f450` at `0x80A3F450` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f450_FUN_80a3f450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor.
///
/// # Returns
/// `1` when the actor may run, `0` otherwise.
///
/// # Side effects
/// In the three eligible modes with `+0xAA4 == 0`, calls `0x800777B0` with the
/// stage object and the `+0x6E8`/`+0x6EC` map coordinates.
///
/// # Safety
/// The stage object at `0x80429DD0` must be readable.
///
/// # Confidence
/// medium - every guard is literal; the stage-object read follows
/// [`fn_80a98ea0`]'s treatment of the `_DAT_80429DD0` global and the
/// `0x800777B0` role is inferred from its call shape.
pub unsafe fn can_run(this: usize) -> u32 {
    if DaEnCoin::at(this).retired() != 0 {
        return 0;
    }
    // observed 0x80A3F460 `mr r31,r3` + 0x80A3F470 `bl 0x80036A70`: r3 = this.
    if call1(W117_FN_80036A70, this as u32) == 0 {
        return 0;
    }

    let mode = DaEnCoin::at(this).form();
    let ground = (mode == 0 || mode == 0xD || mode == 0x10) && DaEnCoin::at(this).frame_limit_slot() == 0;
    if ground {
        call4(
            W117_FN_800777B0,
            platform::read_u32(W117_DAT_80429DD0),
            (DaEnCoin::at(this).home_x() as i32 as u32) & 0xFFFF,
            ((-DaEnCoin::at(this).home_y()) as i32 as u32) & 0xFFFF,
            DActor::at(this).layer() as u32,
        );
    }
    1
}

/// Credits the contacting player, plays the `0x237` sound and retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a3f530` at `0x80A3F530` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f530_FUN_80a3f530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor.
/// - `other`: the contacting actor whose `+0x6C` slot returns the player slot.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Credits the player, adds `100` score, emits sound `0x237` and calls
/// `0x80162510`.
///
/// # Safety
/// `other + 0x60` must hold a class vtable and the sound manager must be live.
///
/// # Confidence
/// medium - the call chain and the sound id are literal; the credit/score
/// roles of `0x80060250`/`0x80060690` follow the existing comments for those
/// addresses in this file.
pub unsafe fn credit_player_and_retire(this: usize, other: usize) -> u32 {
    let vtable = platform::read_u32(other + DBase::OFFSET_VPTR) as usize;
    let slot = call1(platform::read_u32(vtable + 0x6C) as usize, other as u32) as usize;
    let player = ActUnk80a3de90Slot::at(slot).unk_0() as i8 as i32;
    call1(W117_FN_80060250, player as u32);
    call2(W117_FN_80060690, 100, player as u32);
    let variant = call1(W117_FN_80069530, player as u32);

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        W117_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
    );
    call4(
        W117_FN_80198C30,
        platform::read_u32(W117_DAT_80429D60),
        0x237,
        position.as_mut_ptr() as u32,
        variant,
    );
    call1(W117_FN_80162510, this as u32);
    1
}

/// Turns `+0x104` by `0x71C` toward zero and flips the `+0xA96` direction when
/// the angle helper reports completion.
///
/// # Original
/// - Ghidra: `FUN_80a3f660` at `0x80A3F660` (108 bytes)
/// - Symbol: `daEnKanibo_c::executeState_RockUp()`
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a3f660_FUN_80a3f660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; yaw `+0x104`, direction `+0xA96`.
///
/// # Side effects
/// Writes `+0x104` always and `+0xA96` on the flip.
///
/// # Safety
/// `this` must be live and writable.
///
/// # Confidence
/// high - the two step values, the mask and the XOR are literal.
pub unsafe fn turn_yaw_and_flip(this: usize) {
    let step = if DaEnCoin::at(this).turn_direction() != 0 {
        -0x71C
    } else {
        0x71C
    };
    let mut angle = crate::platform::GuestLocal::new( [DBaseActor::at(this).angle().z() as u16]);
    if call3(
        W117_FN_8015F4F0,
        angle.as_mut_ptr() as u32,
        step as u32,
        0x40,
    ) != 0
    {
        let flip = DaEnCoin::at(this).turn_direction() ^ 1;
        DaEnCoin::at(this).set_turn_direction(flip);
    }
    DBaseActor::at(this).angle().set_z((angle[0]) as i16);
}

/// Places the actor from its parent handle plus the `+0x700..+0x708` and
/// `+0x618..+0x620` offsets.
///
/// # Original
/// - Ghidra: `FUN_80a3f6f0` at `0x80A3F6F0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f6f0_FUN_80a3f6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; parent handle `+0x6BC`.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0xB4`; retires the actor when the handle no
/// longer resolves.
///
/// # Safety
/// `+0x6BC` must be a live handle or zero.
///
/// # Confidence
/// high - the resolve, the six adds and the three stores are literal.
pub unsafe fn place_on_parent(this: usize) {
    let handle = DaEnCoin::at(this).parent_id();
    if handle == 0 {
        return;
    }
    let parent = call1(W117_FN_80162D00, handle) as usize;
    if parent == 0 {
        call1(W117_FN_80162510, this as u32);
        return;
    }

    let y = DBaseActor::at(parent).pos().y();
    let z = DBaseActor::at(parent).pos().z();
    write_f32(
        this + DBaseActor::OFFSET_POS,
        DBaseActor::at(parent).pos().x() + DaEnCoin::at(this).unk_700() + DaEnCoin::at(this).parent_offset_x(),
    );
    ActUnk80a3f6d0::at(this).set_unk_b0(y + DaEnCoin::at(this).unk_704() + DaEnCoin::at(this).parent_offset_y());
    ActUnk80a3f6d0::at(this).set_unk_b4(z + DaEnCoin::at(this).unk_708() + DaEnCoin::at(this).parent_offset_z());
}

/// Places the actor at its parent's `+0x524` height, with or without the
/// `+0x720` horizontal clamp.
///
/// # Original
/// - Ghidra: `FUN_80a3f7a0` at `0x80A3F7A0` (152 bytes)
/// - Symbol: `daEnKanibo_c::executeState_Jump()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f7a0_FUN_80a3f7a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; parent handle `+0x6BC`, flag `+0x720`.
///
/// # Side effects
/// Writes `+0xAC` and `+0xB0`; retires the actor when the handle is stale.
///
/// # Safety
/// `+0x6BC` must be a live handle or zero.
///
/// # Confidence
/// medium - the two branches, the offsets and the addends are literal; the
/// role of `0x80101AA0` is inferred from this single call site.
pub unsafe fn place_on_parent_height(this: usize) {
    let handle = DaEnCoin::at(this).parent_id();
    if handle == 0 {
        return;
    }
    let parent = call1(W117_FN_80162D00, handle) as usize;
    if parent == 0 {
        call1(W117_FN_80162510, this as u32);
    } else if DaEnCoin::at(this).horizontal_clamp() == 0 {
        let x = call1_f64_ret_f32(
            W117_FN_80101AA0,
            (DaEnCoin::at(this).saved_x() + DaEnCoinParent::at(parent).unk_524()) as f64,
        );
        DBaseActor::at(this).pos().set_x(x);
        DBaseActor::at(this).pos().set_y(DaEnCoin::at(this).saved_y() + DaEnCoin::at(this).parent_offset_y());
    } else {
        DBaseActor::at(this).pos().set_y(// observed 0x80A3F810..0x80A3F820: `(0x6F8 + parent) + 0x61C` —
            // the parent term joins the 0x6F8 term first.
            DaEnCoin::at(this).saved_y() + DaEnCoinParent::at(parent).unk_524() + DaEnCoin::at(this).parent_offset_y());
    }
}

/// Copies a parent-relative position triple into `+0xA58..+0xA60` and the actor
/// position.
///
/// # Original
/// - Ghidra: `FUN_80a3f840` at `0x80A3F840` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f840_FUN_80a3f840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; parent handle `+0x6BC`.
///
/// # Side effects
/// Writes `+0xA58..+0xA60`, `+0xAC..+0xB4` and lifts `+0xB0` by the parent's
/// `+0x49C`.
///
/// # Safety
/// `+0x6BC` must be a live handle or zero.
///
/// # Confidence
/// high - the three component adds, the six stores and the extra lift are
/// literal.
pub unsafe fn place_at_parent_offset(this: usize) {
    let handle = DaEnCoin::at(this).parent_id();
    if handle == 0 {
        return;
    }
    let parent = call1(W117_FN_80162D00, handle) as usize;
    if parent == 0 {
        call1(W117_FN_80162510, this as u32);
        return;
    }

    let z = DaEnCoin::at(this).saved_z() + DaEnCoinParent::at(parent).unk_478();
    let x = DaEnCoin::at(this).saved_x() + DaEnCoinParent::at(parent).unk_470();
    let y = DaEnCoin::at(this).saved_y() + DaEnCoinParent::at(parent).unk_474();
    DaEnCoin::at(this).set_pos_mirror_z(z);
    DaEnCoin::at(this).set_pos_mirror_y(y);
    DaEnCoin::at(this).set_pos_mirror_x(x);
    DBaseActor::at(this).pos().set_x(x);
    DBaseActor::at(this).pos().set_y(y);
    DBaseActor::at(this).pos().set_z(z);
    ActUnk80a3f840::at(this).set_unk_b0(y + DaEnCoinParent::at(parent).unk_49c());
}

/// Drops the actor's `+0xB0` to the parent offset minus the parent's `+0x630`
/// (first copy).
///
/// # Original
/// - Ghidra: `FUN_80a3f9a0` at `0x80A3F9A0` (132 bytes)
/// - Symbol: `daEnKanibo_c::executeState_BackMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f9a0_FUN_80a3f9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; parent handle `+0x6BC`.
///
/// # Side effects
/// Writes `+0xB0`; retires the actor when the handle is stale.
///
/// # Safety
/// `+0x6BC` must be a live handle or zero.
///
/// # Confidence
/// high - the resolve, the subtract and the single store are literal.
pub unsafe fn place_below_parent(this: usize) {
    let handle = DaEnCoin::at(this).parent_id();
    if handle == 0 {
        return;
    }
    let parent = call1(W117_FN_80162D00, handle) as usize;
    if parent == 0 {
        call1(W117_FN_80162510, this as u32);
        return;
    }
    DBaseActor::at(this).pos().set_y(DaEnCoin::at(this).saved_y() - DaEnCoinParent::at(parent).unk_630());
}

/// Byte-identical copy of [`place_below_parent`]: drops `+0xB0` by the parent's
/// `+0x630` offset.
///
/// # Original
/// - Ghidra: `FUN_80a3fa30` at `0x80A3FA30` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fa30_FUN_80a3fa30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor; parent handle `+0x6BC`.
///
/// # Side effects
/// Writes `+0xB0`; retires the actor when the handle is stale.
///
/// # Safety
/// `+0x6BC` must be a live handle or zero.
///
/// # Confidence
/// high - the instruction sequence is identical to [`place_below_parent`].
pub unsafe fn place_below_parent_copy(this: usize) {
    let handle = DaEnCoin::at(this).parent_id();
    if handle == 0 {
        return;
    }
    let parent = call1(W117_FN_80162D00, handle) as usize;
    if parent == 0 {
        call1(W117_FN_80162510, this as u32);
        return;
    }
    ActUnk80a3fa30::at(this).set_unk_b0(DaEnCoin::at(this).saved_y() - DaEnCoinParent::at(parent).unk_630());
}

/// Re-arm guard: returns `1` only while the trample counter is armed (or the
/// actor is not rising) and [`can_run`] agrees.
///
/// # Original
/// - Ghidra: `FUN_80a3fac0` at `0x80A3FAC0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3fac0_FUN_80a3fac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xA95`-state actor.
///
/// # Returns
/// `1` when the actor may keep its current state, `0` otherwise.
///
/// # Side effects
/// None beyond the [`can_run`] call.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the counter guard, the float compare and the two negated branches
/// are literal.
pub unsafe fn check_coin_rearm_80a3fac0(this: usize) -> u32 {
    let stop = platform::read_u32(this + DaEnCoin::OFFSET_BOUNCE_PHASE) == 0
        && DBaseActor::at(this).speed().y() > read_f32(crate::platform::rel(W117_DAT_80B2C53C));
    if stop || platform::in_frame(crate::platform::rel(0x80A3_F450u32), || can_run(this)) == 0 {
        0
    } else {
        1
    }
}

/// Adds `4.0 * base[+0x398]` to `+0xAC` and, when the step is tiny, calls the
/// vtable slot `+0xD4` with `0x80B70728`.
///
/// # Original
/// - Ghidra: `FUN_80a3f8f0` at `0x80A3F8F0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f8f0_FUN_80a3f8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xAC` is the horizontal position and `+0x60` the class
///   vtable whose `+0xD4` slot takes one token argument.
///
/// # Side effects
/// Writes `+0xAC`; may dispatch `+0xD4` with `0x80B70728`.
///
/// # Safety
/// The class vtable and the base actor found by `0x80162D50` must be live.
///
/// # Confidence
/// high - the multiplier `4.0`, the threshold `0.1`, the `abs` compare and the
/// slot dispatch are literal. The `p == 0` arm reads absolute address `0x398`,
/// exactly as the stream does; it is unreachable because the lookup never
/// returns 0 in play.
pub unsafe fn advance_coin_x_80a3f8f0(this: usize) {
    let base = call2(W135_FN_80162D50, 0x79, 0) as usize;
    let scale = if base != 0 {
        DaEnCoinBase::at(base).unk_398()
    } else {
        read_f32(0x398)
    };
    let delta = scale * read_f32(crate::platform::rel(W135_DAT_80B2C56C));
    write_f32(this + DBaseActor::OFFSET_POS, DBaseActor::at(this).pos().x() + delta);

    if delta.abs() < read_f32(crate::platform::rel(W135_DAT_80B2C570)) {
        let _ = w134_class_slot2(this, 0xD4, crate::platform::rel(W135_TOKEN_80B70728));
    }
}

/// Three-range guard on `+0xA7C`.
///
/// Returns for the values `0`, `0xF` and `0xD`; every other value tail-calls
/// the retire step `0x80027A60`.
///
/// # Original
/// - Ghidra: `FUN_80a3f630` at `0x80A3F630` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f630_FUN_80a3f630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xA7C` is the state word.
///
/// # Side effects
/// Calls `0x80027A60(this)` for every value outside the three-value skip set.
///
/// # Safety
/// The actor must be live and the `main.dol` retire step must be mapped.
///
/// # Confidence
/// medium - the three guards and the tail branch are literal; the callee's role
/// is inferred (it has no `main.dol` export) from the wave-133 retire group.
pub unsafe fn retire_coin_on_mode_80a3f630(this: usize) {
    let mode = platform::read_u32(this + DaEnCoin::OFFSET_FORM);
    // observed: `cmpwi`/`beqlr` for 0, then `cmplwi`/`beqlr` for 0xF and 0xD.
    if mode == 0 || mode == 0xF || mode == 0xD {
        return;
    }
    let _ = call1(W139_FN_80027A60, this as u32);
}

/// Returns unless `+0xA90` is non-zero, then releases the actor's holders.
///
/// # Original
/// - Ghidra: `FUN_80a3f6d0` at `0x80A3F6D0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3f6d0_FUN_80a3f6d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xA90` is the gate word.
///
/// # Side effects
/// Calls [`release_embedded_holders_800279f0`]`(this)` when the word is non-zero.
///
/// # Safety
/// The actor must be live when the gate word is non-zero.
///
/// # Confidence
/// high - the `lwz`/`cmpwi`/`beqlr` guard and the tail branch to
/// [`release_embedded_holders_800279f0`] are exact.
pub unsafe fn release_if_active(this: usize) {
    if DaEnCoin::at(this).active_latch() == 0 {
        return;
    }
    release_embedded_holders_800279f0(this);
}

/// Initialises a coin from its packed spawn parameters (form, variant, layer)
/// and enters the matching state.
///
/// The kind word at `this+4` is decoded nibble by nibble: bits 20-23 into
/// `+0x718`, bits 0-3 into `+0xA7C`, bits 24-31 into `+0x71C`, bits 16-19 into
/// `+0x348`, bits 8-11 into `+0xA80` (form 0 only) / `+0xA95` and bits 12-15 into
/// `+0xA99` (form 9 only).
/// The home position is snapshotted at `+0x6E8..+0x6F0`, the actor is moved by
/// (+8.0, -8.0), snapped to the ground plane at `+0xB4` (`500.0` or `-3000.0` by the
/// `+0x38F` byte) and bound to the stage region. A sixteen-way dispatch on
/// `+0xA7C` then selects the initial `fState` record and, for the two
/// spawn-probe forms (0/13) and form 15, checks the stage cell first.
///
/// The dispatch uses the shipped jump table at `0x80B3EE94`; every one of its
/// sixteen 32-bit targets lies inside this body; form 3 uses the neutral arm at
/// `0x80A3E988`, form 15 has its own arm.
///
/// # Original
/// - Ghidra: `FUN_80a3dea0` at `0x80A3DEA0` (2940 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3dea0_FUN_80a3dea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call; it is `_savegpr_27`, and
///   `this` is the incoming `r3` (`lwz r29,4(r3)`).
///
/// # Arguments
/// * `this` - the freshly allocated Fire Snake actor (`r3`), exactly the
///   receiver of [`fn_80a3a4a0`] and [`fn_80a2e7e0`].
///
/// # Returns
/// `1` once the state record is installed, or `2` when the spawn cell is
/// already occupied (in which case the `0x80429D14` flag gets bit 0).
///
/// # Side effects
/// Writes the whole `+0x318..+0x324`, `+0x348`, `+0x36D`, `+0x45C`/`+0x45D`,
/// `+0x574..+0x57C`, `+0x690`, `+0x6D0..+0x6D8`,
/// `+0x6E8..+0x6F0`, `+0x718`, `+0x71C`, `+0x724`, `+0xAA4`, `+0xAB4`,
/// `+0xA64`/`+0xA68`/`+0xA74`/`+0xA78`/`+0xA80`/`+0xA90..+0xA99` block, may
/// unlink/link the stage owner and calls one virtual state setter.
///
/// # Safety
/// The actor must be a fully allocated `0xAB8`-byte instance whose `+0x60`
/// vtable and `+0x544` holder are valid, and the stage manager behind
/// `0x80429DD0` must be live.
///
/// # Confidence
/// medium - all 735 instructions decode and the dispatch table, the sixteen
/// state records and every constant were re-read from the image; the two
/// `0x80077810` probes and the `0x80078520` region handle are read from their
/// use, and the stacked `0x80B2C4F0`/`0x80B2C4FC`/`0x80B2C508` tables are cited
/// by address because their meaning is unknown.
pub unsafe fn init_from_kind(this: usize, incoming_r5: u32) -> u32 {
    let kind = FBase::at(this).params();
    let variant = (kind >> 20) & 0xF;
    let form = kind & 0xF;

    // observed: the five decoded fields of the kind word.
    DaEnCoin::at(this).set_form((form) as i32);
    DaEnCoin::at(this).set_variant(variant);
    // observed: `lfs f3,172` / `lfs f2,176` / `lfs f1,180` copied to `+0x6E8`.
    platform::write_u32(this + DaEnCoin::OFFSET_HOME_X, DBaseActor::at(this).pos().x().to_bits());
    platform::write_u32(this + DaEnCoin::OFFSET_HOME_Y, DBaseActor::at(this).pos().y().to_bits());
    platform::write_u32(this + DaEnCoin::OFFSET_HOME_Z, DBaseActor::at(this).pos().z().to_bits());
    DaEnCoin::at(this).set_launch_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W157_F32_80B2C53C))));

    if variant == 2 {
        DaEnCoin::at(this).set_frame_limit_slot(1);
        DaEnCoin::at(this).set_variant(0);
    }
    if variant == 4 || variant == 7 {
        DaEnCoin::at(this).set_chain_flag(1);
    }

    // observed: `lwz r0,0xAB4` / `beq` past the whole chain-offset block.
    if DaEnCoin::at(this).chain_flag() != 0 {
        // observed: 0x178 / this / r5 / &this->+0xAC / 0 / 0, where `r5` is
        // `li r5,0` for variant 4, `li r5,1` for variant 7, and otherwise
        // still the incoming `r5` (+0xAB4 may be set from an earlier pass).
        let flag = match variant {
            4 => 0,
            7 => 1,
            _ => incoming_r5,
        };
        call6(
            W157_FN_80064680,
            0x178,
            this as u32,
            flag,
            (this + DBaseActor::OFFSET_POS) as u32,
            0,
            0,
        );
        let mut node = call1(W157_FN_801625B0, this as u32) as usize;
        while node != 0 {
            let mut out = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(crate::platform::rel(W157_FN_8064F990), out.as_mut_ptr() as u32, node as u32);
            DBaseActor::at(this).pos().set_x(f32::from_bits(out[0]) - read_f32(crate::platform::rel(W157_F32_80B2C540)));
            call2(crate::platform::rel(W157_FN_8064F990), out.as_mut_ptr() as u32, node as u32);
            DBaseActor::at(this).pos().set_y(read_f32(crate::platform::rel(W157_F32_80B2C540)) + f32::from_bits(out[1]));
            node = call1(W157_FN_801625D0, node as u32) as usize;
        }
    }

    // observed: `stw r0,0x710` (li r0,0) / `fsubs` y-8.0 / `fadds` x+8.0 /
    // `bl 0x80021690`.
    DaEnCoin::at(this).set_unk_710(0);
    ActUnk80a3de90::at(this).set_unk_b0(DBaseActor::at(this).pos().y() - read_f32(crate::platform::rel(W157_F32_80B2C540)));
    write_f32(
        this + DBaseActor::OFFSET_POS,
        DBaseActor::at(this).pos().x() + read_f32(crate::platform::rel(W157_F32_80B2C540)),
    );
    call2_f64(W157_FN_80021690, DBaseActor::at(this).pos().y() as f64, this as u32);

    // observed: `lbz r0,0x38F` picks `-3000.0` when set, `500.0` otherwise.
    if DActor::at(this).layer() == 0 {
        DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W157_F32_80B2C548)));
    } else {
        DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W157_F32_80B2C544)));
    }

    // observed: `rlwinm r5,r29,8,24,31` / `rlwinm r4,r29,16,28,31`.
    DaEnCoin::at(this).set_kind_byte3(kind >> 24);
    DActor::at(this).set_facing(((kind >> 16) & 0xF) as u8);
    DaEnCoin::at(this).set_sub_kind(0);
    if form == 0 {
        let low = (kind >> 8) & 0xF;
        DaEnCoin::at(this).set_sub_kind(low);
        if low != 0 {
            DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W157_F32_80B2C544)));
            DaEnCoin::at(this).set_home_z(read_f32(crate::platform::rel(W157_F32_80B2C544)));
        }
    }

    if form == 0 || form == 0xD {
        // observed: `fcmpu` against -3000.0 then `cmpi r3,13`.
        if DBaseActor::at(this).pos().z() != read_f32(crate::platform::rel(W157_F32_80B2C544)) && form != 0xD {
            DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W157_F32_80B2C548)));
        }
        w157_rebind_stage(this);
    } else {
        // observed: `addi r0,r3,-1` / `cmpli 1` / `li r4,1` when not equal.
        call2(W157_FN_800277A0, this as u32, (form == 1 || form == 2) as u32);
    }

    // observed: `rlwinm r0,r29,24,28,31` stored at `+0xA95`.
    DaEnCoin::at(this).set_bounce_angle_index(((kind >> 8) & 0xF) as u8);
    call1(W157_FN_800272F0, this as u32);
    DActor::at(this).set_unk_36d(0);
    DBaseActor::at(this).scale().set_x(read_f32(crate::platform::rel(W157_F32_80B2C54C)));
    DBaseActor::at(this).scale().set_y(read_f32(crate::platform::rel(W157_F32_80B2C54C)));
    DBaseActor::at(this).scale().set_z(read_f32(crate::platform::rel(W157_F32_80B2C54C)));

    // observed: `cmpli r4,1` on `+0xA80` selects `0x8042BB19` or the constant 1.
    let model = if DaEnCoin::at(this).sub_kind() == 1 {
        platform::read_u8(W157_DAT_8042BB19) as u32
    } else {
        1
    };
    DaEnCoin::at(this).set_model_id(model);
    let _ = platform::in_frame(0x8002_7310u32, || crate::ui::hud::register_probe_record_2de8_80027310(this, model));

    // observed: the two callback triples installed on the actor and its holder.
    DaEnCoin::at(this).set_unk_6d0(0);
    DaEnCoin::at(this).set_holder_contact_callback(crate::platform::rel(W157_FN_80A3F360) as u32);
    DaEnCoin::at(this).set_unk_6d8(0);
    DaEnCoin::at(this).set_unk_574(0);
    DaEnCoin::at(this).set_contact_callback(crate::platform::rel(W157_FN_80A3F360) as u32);
    DaEnCoin::at(this).set_unk_57c(0);

    if form != 0 && form != 0xD {
        // observed: `bl 0x80097700(this, this+0xAC)` / `stb 1,+0x45D`.
        if call2(FN_80097700, this as u32, (this + DBaseActor::OFFSET_POS) as u32) != 0 {
            DEn::at(this).set_in_water(true);
        }
    }

    // ---------------------------------------------------------------------
    // The sixteen-way dispatch (`0x80B3EE94`). Forms 3 and 15 and above share
    // the neutral arm; every other form has its own block.
    // ---------------------------------------------------------------------
    /// `+0xA78 = 0xFFF`, `+0xA68 = 1.0`, `+0xA64 = 0.0`, neutral state.
    unsafe fn neutral_arm(this: usize) {
        DaEnCoin::at(this).set_speed_random_mask(0xFFF);
        DaEnCoin::at(this).set_speed_threshold(read_f32(crate::platform::rel(W157_F32_80B2C54C)));
        DaEnCoin::at(this).set_speed_reduction(read_f32(crate::platform::rel(W157_F32_80B2C53C)));
        w157_set_state(this, crate::platform::rel(0x80B7_0768));
    }

    /// Copies the home position (`+0x6E8..+0x6F0`) back into `+0xAC..+0xB4`.
    unsafe fn restore_home(this: usize) {
        platform::write_u32(this + DBaseActor::OFFSET_POS, DaEnCoin::at(this).home_x().to_bits());
        ActUnkRestoreHome::at(this).set_unk_b0(DaEnCoin::at(this).home_y().to_bits());
        ActUnkRestoreHome::at(this).set_unk_b4(DaEnCoin::at(this).home_z().to_bits());
    }

    /// Copies the live position into `+0x6F4..+0x6FC`.
    unsafe fn save_position(this: usize) {
        platform::write_u32(this + DaEnCoin::OFFSET_SAVED_X, DBaseActor::at(this).pos().x().to_bits());
        platform::write_u32(this + DaEnCoin::OFFSET_SAVED_Y, DBaseActor::at(this).pos().y().to_bits());
        platform::write_u32(this + DaEnCoin::OFFSET_SAVED_Z, DBaseActor::at(this).pos().z().to_bits());
    }

    match form {
        0 | 0xD => {
            if DaEnCoin::at(this).frame_limit_slot() == 0 {
                // observed: `fctiwz` of the home x and of negated home y, each
                // masked to 16 bits, then `0x80077810(stage, x, y, +0x38F)`.
                let x = DaEnCoin::at(this).home_x() as i32;
                let y = -(DaEnCoin::at(this).home_y() as i32);
                let blocked = call4(
                    W157_FN_80077810,
                    platform::read_u32(W157_PTR_80429DD0),
                    (x & 0xFFFF) as u32,
                    (y & 0xFFFF) as u32,
                    DActor::at(this).layer() as u32,
                );
                if blocked != 0 {
                    w157_refuse_spawn();
                    return 2;
                }
            }
            let variant = DaEnCoin::at(this).variant();
            if variant == 0 {
                if DaEnCoin::at(this).kind_byte3() == 0 {
                    call2_f64(W157_FN_80021690, DBaseActor::at(this).pos().y() as f64, this as u32);
                    if platform::read_u32(this + DaEnCoin::OFFSET_FORM) == 0xD {
                        w157_set_state(this, crate::platform::rel(0x80B7_06E8));
                    } else {
                        w157_set_state(this, W157_STATE_80353930);
                    }
                } else {
                    save_position(this);
                    w157_set_state(this, W157_STATE_803537F0);
                }
            } else if variant == 8 {
                platform::write_u32(this + DaEnCoin::OFFSET_SAVED_KIND_BYTE3, DaEnCoin::at(this).kind_byte3());
                DaEnCoin::at(this).set_kind_byte3(0);
                call2_f64(W157_FN_80021690, DBaseActor::at(this).pos().y() as f64, this as u32);
                w157_set_state(this, W157_STATE_80353930);
            } else if variant == 3 {
                save_position(this);
                w157_set_state(this, W157_STATE_80353870);
            } else if variant == 5 {
                save_position(this);
                w157_set_state(this, W157_STATE_803538B0);
            } else if variant == 6 {
                save_position(this);
                w157_set_state(this, W157_STATE_803538F0);
            } else if variant == 4 || variant == 7 {
                save_position(this);
                w157_set_state(this, W157_STATE_80353930);
            } else {
                save_position(this);
                w157_set_state(this, W157_STATE_80353830);
            }
            return 1;
        }
        1 => {
            raise_active_flags(this);
            let side = call2(FN_80096240, this as u32, (this + DBaseActor::OFFSET_POS) as u32) as u8;
            DActor::at(this).set_facing(side);
            w157_set_state(this, crate::platform::rel(0x80B7_0828));
        }
        2 => {
            raise_active_flags(this);
            let side = call2(FN_80096240, this as u32, (this + DBaseActor::OFFSET_POS) as u32) as u8;
            DActor::at(this).set_facing(side);
            DaEnCoin::at(this).set_bounce_angle_index(2);
            DaEnCoin::at(this).set_drop_count(2);
            w157_set_state(this, crate::platform::rel(0x80B7_0828));
        }
        4 => {
            // observed: `rlwinm r6,r29,30,26,29` - a 4-byte index into three
            // parallel tables.
            let index = ((kind >> 2) & 0x3C) as usize;
            DaEnCoin::at(this).set_speed_random_mask(platform::read_u32(crate::platform::rel(W157_U32_80B2C4F0) + index));
            DaEnCoin::at(this).set_speed_threshold(read_f32(crate::platform::rel(W157_F32_80B2C4FC) + index));
            DaEnCoin::at(this).set_speed_reduction(read_f32(crate::platform::rel(W157_F32_80B2C508) + index));
            w157_set_state(this, crate::platform::rel(0x80B7_07A8));
        }
        5 | 0xB => {
            ActUnk80a3de90::at(this).set_unk_b0(DBaseActor::at(this).pos().y() + read_f32(crate::platform::rel(W157_F32_80B2C554)));
            neutral_arm(this);
        }
        6 => {
            restore_home(this);
            w157_set_state(this, crate::platform::rel(0x80B7_09A8));
        }
        7 => {
            raise_active_flags(this);
            let index = ((kind >> 2) & 0x3C) as usize;
            DaEnCoin::at(this).set_active_latch(0);
            DBaseActor::at(this).speed().set_x(read_f32(crate::platform::rel(W157_F32_80B2C518) + index));
            DBaseActor::at(this).speed().set_y(read_f32(crate::platform::rel(W157_F32_80B2C528) + index));
            DBaseActor::at(this).set_draw_enabled(false);
            DEn::at(this).set_in_water(false);
            DEn::at(this).set_unk_45c(true);
            w157_set_state(this, crate::platform::rel(0x80B7_0868));
        }
        8 => {
            if DaEnCoin::at(this).variant() == 0 {
                if DaEnCoin::at(this).kind_byte3() == 0 {
                    w157_set_state(this, W157_STATE_80353930);
                } else {
                    save_position(this);
                    w157_set_state(this, W157_STATE_803537F0);
                }
            } else {
                save_position(this);
                w157_set_state(this, W157_STATE_80353830);
            }
            raise_active_flags(this);
            DaEnCoin::at(this).set_active_latch(0);
        }
        9 => {
            // observed: `rlwinm r0,r29,20,28,31` stored at `+0xA99`.
            DaEnCoin::at(this).set_ride_slot((((kind >> 12) & 0xF) as u8) as i8);
            w157_set_state(this, crate::platform::rel(0x80B7_08E8));
            // observed: `lbz` / `extsh` / `bl 0x80069530` - the sound variant.
            let variant_id = call1(
                W157_FN_80069530,
                DaEnCoin::at(this).ride_slot() as i32 as u32,
            );
            let sound = platform::read_u32(DAT_80429D60);
            let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
            call4(
                FN_80198C30,
                sound,
                0x237,
                point.as_mut_ptr() as u32,
                variant_id,
            );
            let _ = platform::in_frame(crate::platform::rel(0x80A3_F280u32), || launch_with_speed(this));
        }
        0xA => {
            w157_set_state(this, crate::platform::rel(0x80B7_0928));
            let _ = platform::in_frame(crate::platform::rel(0x80A3_F280u32), || launch_with_speed(this));
        }
        0xC => {
            restore_home(this);
            w157_set_state(this, crate::platform::rel(0x80B7_0968));
        }
        0xE => {
            w157_set_state(this, crate::platform::rel(0x80B7_09E8));
            return 1;
        }
        0xF => {
            // observed: the same two probes as form 0, the second one with the
            // literal `2` in place of the `+0x38F` byte.
            let x = DaEnCoin::at(this).home_x() as i32;
            let y = -(DaEnCoin::at(this).home_y() as i32);
            let stage = platform::read_u32(W157_PTR_80429DD0);
            let blocked = call4(
                W157_FN_80077810,
                stage,
                (x & 0xFFFF) as u32,
                (y & 0xFFFF) as u32,
                DActor::at(this).layer() as u32,
            );
            if blocked != 0 {
                w157_refuse_spawn();
                return 2;
            }
            let occupied = call4(
                W157_FN_80077810,
                stage,
                (x & 0xFFFF) as u32,
                (y & 0xFFFF) as u32,
                2,
            );
            if occupied == 0 {
                // observed: 0x235 / this / 1 / &(x, y-8, z) / 0 / +0x38F.
                let mut point = crate::platform::GuestLocal::at_frame(0x28, [0u32; 3]);
                write_f32(point.as_mut_ptr() as usize, DBaseActor::at(this).pos().x());
                write_f32(
                    point.as_mut_ptr() as usize + 4,
                    DBaseActor::at(this).pos().y() - read_f32(crate::platform::rel(W157_F32_80B2C540)),
                );
                write_f32(point.as_mut_ptr() as usize + 8, DBaseActor::at(this).pos().z());
                call6(
                    W157_FN_80064680,
                    0x235,
                    this as u32,
                    1,
                    point.as_mut_ptr() as u32,
                    0,
                    DActor::at(this).layer() as u32,
                );
                DBaseActor::at(this).scale().set_x(read_f32(crate::platform::rel(W157_F32_80B2C550)));
                DBaseActor::at(this).scale().set_y(read_f32(crate::platform::rel(W157_F32_80B2C550)));
                DBaseActor::at(this).scale().set_z(read_f32(crate::platform::rel(W157_F32_80B2C550)));
                w157_set_state(this, crate::platform::rel(0x80B7_0A28));
                return 1;
            }
            w157_rebind_stage(this);
            DaEnCoin::at(this).set_form((0) as i32);
            w157_set_state(this, crate::platform::rel(0x80B7_06E8));
            return 1;
        }
        _ => neutral_arm(this),
    }

    // observed: after the switch, form 8 uses the `320.0`/`64.0` pair and every
    // other form the `256.0`/`512.0` pair, then `+0x320 = 0.0`, `+0x324 = 8.0`.
    if platform::read_u32(this + DaEnCoin::OFFSET_FORM) == 8 {
        DActor::at(this).visible_size().set_x(read_f32(crate::platform::rel(W157_F32_80B2C558)));
        DActor::at(this).visible_size().set_y(read_f32(crate::platform::rel(W157_F32_80B2C55C)));
    } else {
        DActor::at(this).visible_size().set_x(read_f32(crate::platform::rel(W157_F32_80B2C560)));
        DActor::at(this).visible_size().set_y(read_f32(crate::platform::rel(W157_F32_80B2C564)));
    }
    DActor::at(this).visible_offset().set_x(read_f32(crate::platform::rel(W157_F32_80B2C53C)));
    DActor::at(this).visible_offset().set_y(read_f32(crate::platform::rel(W157_F32_80B2C540)));
    1
}
