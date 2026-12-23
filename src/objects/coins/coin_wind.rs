//! `daEnCoinWind_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnCoinWind};
use crate::game::layouts::{DaEnCoinWindBase};


/// Per-frame update for the second `0xAE8` actor: holder, ground contact,
/// the untranslated spin step and the holder commit.
///
/// # Original
/// - Ghidra: `FUN_80a46cc0` at `0x80A46CC0` (72 bytes)
/// - Symbol: `daEnCoinWind_c::executeState_WindMove()`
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
pub unsafe fn execute_state_wind_move(this: usize) {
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
/// - Symbol: `daEnCoinWind_c::initializeState_PowDown()`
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
pub unsafe fn initialize_state_pow_down(actor: usize) {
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
    DaEnCoinWind::at(actor).set_unk_ac4(0x8000_0000);
    DaEnCoinWind::at(actor).set_unk_ac8(0);
    DaEnCoinWind::at(actor).set_unk_acc(0x1000);
    DaEnCoinWind::at(actor).set_unk_ad0(0x8000_0000);
    DaEnCoinWind::at(actor).set_unk_ad4(0x8000);
    DaEnCoinWind::at(actor).set_unk_ad8(0x8000);
    call5(
        FN_8006D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        (actor + DaEnCoinWind::OFFSET_UNK_AC4) as u32,
        0,
        (actor + DaEnCoinWind::OFFSET_UNK_AD0) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
    DaEnCoinWind::at(actor).set_unk_adc(0);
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
/// - Symbol: `daEnCoinWind_c::executeState_PowDown()`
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
pub unsafe fn execute_state_pow_down(actor: usize) {
    call1(FN_8007F950, (actor + 0x534) as u32);

    if call1(W77_FN_80036A70, actor as u32) != 0 {
        return;
    }

    if DaEnCoinWind::at(actor).unk_740() == 0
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

    if DaEnCoinWind::at(actor).unk_adc() == 0 {
        let mut first = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(W77_DAT_80B2C7E0))]);
        let mut second = crate::platform::GuestLocal::new( platform::read_u32(crate::platform::rel(W77_DAT_80B2C814)));
        let free = call1(FN_80072BC0, (actor + DActor::OFFSET_BC) as u32) == 0
            && call2(
                FN_8006FA40,
                (actor + DActor::OFFSET_BC) as u32,
                first.as_mut_ptr() as u32,
            ) == 0
            && call2(
                FN_8006FA40,
                (actor + DActor::OFFSET_BC) as u32,
                (second.as_mut_ptr() as *mut u32) as u32,
            ) == 0;
        if free {
            DaEnCoinWind::at(actor).set_unk_adc(1);
            DaEnCoinWind::at(actor).set_unk_ac4(0);
        }
    } else {
        let grounded = call4_f64(
            W77_FN_80027B00,
            read_f32(crate::platform::rel(W77_DAT_80B2C7E4)) as f64,
            actor as u32,
            0,
            1,
        );
        if grounded == 1 && DaEnCoinWind::at(actor).unk_740() == 1 {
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


/// Allocating constructor of the second `0xAE8`-byte actor in this block.
///
/// Identical to [`class_init_80a45100`] except for the class vtable `0x80B4213C`.
///
/// # Original
/// - Ghidra: `FUN_80a46870` at `0x80A46870` (376 bytes)
/// - Symbol: `daEnCoinWind_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46870_FUN_80a46870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD6C` entry call and the `0x802DCDB8` exit
///   call; they are the `_savegpr_25`/`_restgpr_25` pair.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates and initialises `0xAE8` bytes; the class vtable is
/// `0x80B4213C`, the two temporary vtables are
/// `0x80301EA8`/`0x80B3A828`/`0x80302D78`, and the same tail words as
/// [`class_init_80a45100`] are cleared.
///
/// # Safety
/// Must run on a PowerPC target with the REL loaded.
///
/// # Confidence
/// high - size, vtables and every sub-object offset are literal.
pub unsafe fn class_init_80a46870() -> usize {
    let actor = call1(EN59_FN_801628C0, 0xAE8) as usize;
    if actor != 0 {
        call1(EN59_FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80301EA8);
        call1(EN59_FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B3A828));
        call1(EN59_FN_800145B0, (actor + 0x698) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80302D78);
        call1(EN59_FN_80069020, (actor + 0x74C) as u32);
        DaEnCoinWind::at(actor).set_unk_768(0);
        call1(EN59_FN_80169CD0, (actor + 0x76C) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7AC) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7EC) as u32);
        call1(EN59_FN_80168D10, (actor + DaEnCoinWind::OFFSET_UNK_82C) as u32);
        DaEnCoinWind::at(actor).set_unk_82c(crate::platform::rel(EN59_VT_80B330E0));
        call1(EN59_FN_80168D10, (actor + DaEnCoinWind::OFFSET_UNK_864) as u32);
        DaEnCoinWind::at(actor).set_unk_864(crate::platform::rel(EN59_VT_80B330E0));
        DaEnCoinWind::at(actor).set_unk_89c(EN59_VT_803295D8);
        DaEnCoinWind::at(actor).set_unk_8a0(0);
        DaEnCoinWind::at(actor).set_unk_8a4(0);
        call1(EN59_FN_8016A5E0, (actor + 0x8A8) as u32);
        DaEnCoinWind::at(actor).set_unk_89c(EN59_VT_80329578);
        DaEnCoinWind::at(actor).set_unk_8c4(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B3EED4));
        call1(EN59_FN_80069020, (actor + 0x8D0) as u32);
        DaEnCoinWind::at(actor).set_unk_8ec(0);
        call1(EN59_FN_80169CD0, (actor + 0x8F0) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x930) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x970) as u32);
        call1(EN59_FN_80168D10, (actor + DaEnCoinWind::OFFSET_UNK_9B0) as u32);
        DaEnCoinWind::at(actor).set_unk_9b0(crate::platform::rel(EN59_VT_80B330E0));
        call1(EN59_FN_80168D10, (actor + DaEnCoinWind::OFFSET_UNK_9E8) as u32);
        DaEnCoinWind::at(actor).set_unk_9e8(crate::platform::rel(EN59_VT_80B330E0));
        DaEnCoinWind::at(actor).set_unk_a20(EN59_VT_803295D8);
        DaEnCoinWind::at(actor).set_unk_a24(0);
        DaEnCoinWind::at(actor).set_unk_a28(0);
        call1(EN59_FN_8016A5E0, (actor + 0xA2C) as u32);
        DaEnCoinWind::at(actor).set_unk_a20(EN59_VT_80329578);
        DaEnCoinWind::at(actor).set_unk_a48(0);
        DaEnCoinWind::at(actor).set_unk_a4c(0);
        DaEnCoinWind::at(actor).set_unk_a50(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B4213C));
        DaEnCoinWind::at(actor).set_unk_ac4(0);
        DaEnCoinWind::at(actor).set_unk_ac8(0);
    }
    actor
}

/// Holder reset for the second `0xAE8` actor: steps `+0x534` and succeeds.
///
/// # Original
/// - Ghidra: `FUN_80a46b30` at `0x80A46B30` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46b30_FUN_80a46b30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; holder at `+0x534`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One `0x8007F950` holder step.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - the single call and its offset are literal.
pub unsafe fn forward_to_d_bg_ctr_release_80a46b30(this: usize) -> u32 {
    call1(EN59_FN_8007F950, (this + 0x534) as u32);
    1
}

/// Deleting destructor of a state object.
///
/// Calls `0x8015F800(object, 0)` when the object is non-null and, for a
/// positive `mode`, releases the storage through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a472d0` at `0x80A472D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a472d0_FUN_80a472d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the object to destroy; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a valid object.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn delete_wind_state_80a472d0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First argument-swapping forwarder of [`delete_wind_state_80a472d0`]'s class.
///
/// # Original
/// - Ghidra: `FUN_80a473f0` at `0x80A473F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a473f0_FUN_80a473f0.c`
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
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the `(second, second, first)` reshuffle is literal; the target's role
/// and the two words' meaning are not established.
pub unsafe fn call_interface_slot_18_80a473f0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, byte-identical to [`call_interface_slot_18_80a473f0`].
///
/// # Original
/// - Ghidra: `FUN_80a47420` at `0x80A47420` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a47420_FUN_80a47420.c`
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
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`call_interface_slot_18_80a473f0`]; only the address differs.
pub unsafe fn call_interface_slot_24_80a47420(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Advances the spin step by `+0xAE0 * base[+0x398]` and ramps the angle.
///
/// # Original
/// - Ghidra: `FUN_80a46bf0` at `0x80A46BF0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46bf0_FUN_80a46bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xAE0` is the speed factor, `+0xAC` the position,
///   `+0xE8` the current speed and `+0x102` the `s16` angle.
///
/// # Side effects
/// Writes `+0xAC`, `+0xE8` and `+0x102`.
///
/// # Safety
/// The base actor found by `0x80162D50` must be live.
///
/// # Confidence
/// high - the two constants (`1024.0`, `2.0`), the read order and the wrapping
/// `s16` add are literal. Both null arms read absolute low-RAM words (`0x398`,
/// `0x394`) exactly as the stream does; they are unreachable in play.
pub unsafe fn advance_wind_spin_80a46bf0(this: usize) {
    let base = call2(W135_FN_80162D50, 0x79, 0) as usize;
    let scale = if base != 0 {
        DaEnCoinWindBase::at(base).unk_398()
    } else {
        read_f32(0x398)
    };
    let speed = DaEnCoinWind::at(this).unk_ae0() * scale;
    DBaseActor::at(this).pos().set_x(DBaseActor::at(this).pos().x() + speed);

    // observed: the `+0x394` read happens once, after the `+0xAC` store and
    // before the `+0xE8` store.
    let ramp = if base != 0 {
        DaEnCoinWindBase::at(base).unk_394()
    } else {
        read_f32(0x394)
    };
    DBaseActor::at(this).speed().set_x(speed);

    let step = (read_f32(crate::platform::rel(W135_DAT_80B2C7E8)) * (read_f32(crate::platform::rel(W135_DAT_80B2C7EC)) + ramp)) as i32 as i16;
    let angle = (DBaseActor::at(this).angle().y()).wrapping_add(step);
    DBaseActor::at(this).angle().set_y((angle as u16) as i16);
}
