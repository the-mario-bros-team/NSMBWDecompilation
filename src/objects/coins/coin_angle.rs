//! `daEnCoinAngle_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a42180Flags, ActUnk80a42180Holder, ActUnk80a42180HolderVtable, ActUnk80a42180Inner, ActUnk80a42180InnerVtable, ActUnk80a42180Target};
use crate::game::layouts::{ActUnk80a42300};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DaEnCoinAngle};
use crate::game::layouts::{DaEnCoinAngleBase, DaEnCoinAngleCurrent, DaEnCoinAngleInner};
use crate::game::layouts::{FBase};


/// Retargets the coin and switches to the tracked state.
///
/// [`find_coin_owner_80a42810`] is called to find a player; when it returns non-zero the
/// target link is written by [`compute_coin_target_80a428b0`] and the class state switches
/// through `+0xD4` to `0x80353930`. Ghidra prints no argument for the search,
/// but the actor is still live in `r3`.
///
/// # Original
/// - Ghidra: `FUN_80a42bc0` at `0x80A42BC0` (92 bytes)
/// - Symbol: `daEnCoinAngle_c::executeState_SearchID()`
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
pub unsafe fn execute_state_search_id_80a42bc0(actor: usize) {
    // inferred: Ghidra prints no argument for the search, but the actor is
    // still live in r3.
    let target = crate::platform::in_frame(crate::platform::rel(0x80A4_2810u32), || find_coin_owner_80a42810(actor));
    if target != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A4_28B0u32), || compute_coin_target_80a428b0(actor, target));
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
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
/// - Symbol: `daEnCoinAngle_c::initializeState_WaitDown()`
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
pub unsafe fn initialize_state_wait_down_80a42c20(actor: usize) {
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
    DaEnCoinAngle::at(actor).set_unk_ad8(0);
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
/// - Symbol: `daEnCoinAngle_c::executeState_WaitDown()`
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
pub unsafe fn execute_state_wait_down_80a42cc0(actor: usize) {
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
    if grounded == 1 && DaEnCoinAngle::at(actor).unk_740() == 1 {
        let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(0x80B2_C6F4)) as f64) as f64;
        let mut speed = (read_f32(crate::platform::rel(0x80B2_C6F0)) as f64 + jitter) as f32;
        if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
            speed = -speed;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
        DaEnCoinAngle::at(actor).set_unk_ad8(1);
    }

    if DaEnCoinAngle::at(actor).unk_ad8() != 0 {
        let mut yaw = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
        if call3(0x8015_F4F0, yaw.as_mut_ptr() as u32, 0, 0x400) != 0 {
            DaEnCoinAngle::at(actor).set_unk_ad8(0);
            yaw[0] = 0;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((yaw[0]) as i16);
    }

    call1(0x8002_7D70, actor as u32);
}


/// Allocates and constructs one `daEnCoin_c` actor (size `0xAF8`).
///
/// Observed layout: temporary class vtable `0x80301EA8` at `+0x060`, an
/// animation object at `+0x534`, then `0x80B3A828`; an `0x800145B0` holder at
/// `+0x698`, then `0x80302D78`; two repeated model blocks at `+0x74C` and
/// `+0x8D0`, each with three `0x80169CD0` owners, two `0x80168D10` holders
/// rewritten to `0x80B330E0`, a `0x803295D8`/`0x80329578` pair and an
/// `0x8016A5E0` sub-object; final class vtable `0x80B3F96C`.
///
/// # Original
/// - Ghidra: `FUN_80a42180` at `0x80A42180` (384 bytes)
/// - Symbol: `daEnCoinAngle_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42180_FUN_80a42180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable. The export declares this
/// function `void`, so the allocated pointer is not returned here; the class
/// label comes from the adjacent `daEnCoin_c` state table.
///
/// # Confidence
/// high - every store and call is explicit; only the class name is inferred.
pub unsafe fn alloc_coin_actor() -> usize {
    let base = call1(FN_801628C0, 0xAF8) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);

        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_1EA8);
        call1(FN_8007F7A0, (base + 0x534) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B3_A828));
        call1(FN_800145B0, (base + 0x698) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_2D78);

        call1(FN_80069020, (base + 0x74C) as u32);
        DaEnCoinAngleBase::at(base).set_unk_768(0);
        call1(FN_80169CD0, (base + 0x76C) as u32);
        call1(FN_80169CD0, (base + 0x7AC) as u32);
        call1(FN_80169CD0, (base + 0x7EC) as u32);
        call1(FN_80168D10, (base + DaEnCoinAngleBase::OFFSET_UNK_82C) as u32);
        DaEnCoinAngleBase::at(base).set_unk_82c(crate::platform::rel(0x80B3_30E0));
        call1(FN_80168D10, (base + DaEnCoinAngleBase::OFFSET_UNK_864) as u32);
        DaEnCoinAngleBase::at(base).set_unk_864(crate::platform::rel(0x80B3_30E0));
        DaEnCoinAngleBase::at(base).set_unk_89c(0x8032_95D8);
        DaEnCoinAngleBase::at(base).set_unk_8a0(0);
        DaEnCoinAngleBase::at(base).set_unk_8a4(0);
        call1(FN_8016A5E0, (base + 0x8A8) as u32);
        DaEnCoinAngleBase::at(base).set_unk_89c(0x8032_9578);
        DaEnCoinAngleBase::at(base).set_unk_8c4(0);

        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B3_EED4));
        call1(FN_80069020, (base + 0x8D0) as u32);
        DaEnCoinAngleBase::at(base).set_unk_8ec(0);
        call1(FN_80169CD0, (base + 0x8F0) as u32);
        call1(FN_80169CD0, (base + 0x930) as u32);
        call1(FN_80169CD0, (base + 0x970) as u32);
        call1(FN_80168D10, (base + DaEnCoinAngleBase::OFFSET_UNK_9B0) as u32);
        DaEnCoinAngleBase::at(base).set_unk_9b0(crate::platform::rel(0x80B3_30E0));
        call1(FN_80168D10, (base + DaEnCoinAngleBase::OFFSET_UNK_9E8) as u32);
        DaEnCoinAngleBase::at(base).set_unk_9e8(crate::platform::rel(0x80B3_30E0));
        DaEnCoinAngleBase::at(base).set_unk_a20(0x8032_95D8);
        DaEnCoinAngleBase::at(base).set_unk_a24(0);
        DaEnCoinAngleBase::at(base).set_unk_a28(0);
        call1(FN_8016A5E0, (base + 0xA2C) as u32);
        DaEnCoinAngleBase::at(base).set_unk_a20(0x8032_9578);
        DaEnCoinAngleBase::at(base).set_unk_a48(0);
        DaEnCoinAngleBase::at(base).set_unk_a4c(0);
        DaEnCoinAngleBase::at(base).set_unk_a50(0);

        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B3_F96C));
        DaEnCoinAngleBase::at(base).set_unk_ac4(0);
        DaEnCoinAngleBase::at(base).set_unk_ac8(0);
    }
    base // r3: the new actor, or 0 (`mr r3,r27`)
}

/// Coin spawn/placement update: grid probe, model transfer, target search and
/// state switch.
///
/// The function first copies the position and selects a vertical speed from the
/// byte at `0x80429D28`. It probes the collision grid at the quantised x and
/// `-z` cell (`0x80077810`). A zero probe means the coin is free: it is nudged
/// by `0x80B2C6D0`, its speeds are seeded, the model is transferred from
/// `0x80429DD0`, and it searches for a target with [`find_coin_owner_80a42810`]. With a
/// target it binds the target ( [`compute_coin_target_80a428b0`] ), runs the transform/hitbox
/// helpers `0x80A429C0` and [`place_coin_model_80a426f0`], and switches to `0x80353930`;
/// without one it switches to `0x80B70AE8`. A non-zero probe sets bit 0 of
/// the word pointed to by `0x80429D14` and returns 2.
///
/// # Original
/// - Ghidra: `FUN_80a42300` at `0x80A42300` (564 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42300_FUN_80a42300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnCoin_c` instance; `+0x698` is its model block.
///
/// # Returns
/// 1 when placement succeeded, 2 when the grid cell was blocked.
///
/// # Side effects
/// Writes position/speeds, the model block, the global failure flag, and may
/// change state through `+0xD4`.
///
/// # Safety
/// The actor, its model block and the `0x80429DD0` container must be valid.
///
/// # Confidence
/// high - all stores, the probe arguments and both switch targets are explicit.
pub unsafe fn init_coin_angle_80a42300(actor: usize) -> u32 {
    if platform::read_u8(0x8042_9D28) == 0 {
        DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_C6CC))));
    } else {
        DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_C6C8))));
    }

    DaEnCoinAngle::at(actor).set_unk_6e8(DBaseActor::at(actor).pos().x().to_bits());
    DaEnCoinAngle::at(actor).set_unk_6ec(DBaseActor::at(actor).pos().y().to_bits());
    DaEnCoinAngle::at(actor).set_unk_6f0(DBaseActor::at(actor).pos().z().to_bits());

    // observed: r6 = the byte at 0x80429D28 tested just before.
    let probe = call4(
        0x8007_7810,
        platform::read_u32(0x8042_9DD0),
        ((DBaseActor::at(actor).pos().x() as i32) & 0xFFFF) as u32,
        (((-DBaseActor::at(actor).pos().y()) as i32) & 0xFFFF) as u32,
        platform::read_u8(0x8042_9D28) as u32,
    );

    if probe != 0 {
        let flags = platform::read_u32(0x8042_9D14) as usize;
        let flag_byte = flags + ActUnk80a42180Flags::OFFSET_UNK_0;
        platform::write_u8(flag_byte, platform::read_u8(flag_byte) | 1);
        return 2;
    }

    let offset = read_f32(crate::platform::rel(0x80B2_C6D0));
    DBaseActor::at(actor).pos().set_x(DBaseActor::at(actor).pos().x() + offset);
    ActUnk80a42300::at(actor).set_unk_b0(DBaseActor::at(actor).pos().y() - offset);
    DaEnCoinAngle::at(actor).set_unk_710(0);
    DaEnCoinAngle::at(actor).set_unk_ae4(0);
    // observed: the character id is the low byte of the flag word at +0x04.
    DaEnCoinAngle::at(actor).set_unk_af4(ActUnk80a42300::at(actor).unk_7());

    let speed_lo = platform::read_u32(crate::platform::rel(0x80B2_C6D4));
    DBaseActor::at(actor).scale().set_x(f32::from_bits(speed_lo));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(speed_lo));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(speed_lo));
    let speed_hi = platform::read_u32(crate::platform::rel(0x80B2_C6D8));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(speed_hi));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(speed_hi));
    DaEnCoinAngle::at(actor).set_unk_690(3);

    call1(0x8002_72F0, actor as u32);
    call2(
        0x8002_7310,
        actor as u32,
        DaEnCoinAngle::at(actor).unk_690(),
    );

    let model = platform::read_u32(0x8042_9DD0);
    let current = DaEnCoinAngle::at(actor).unk_ac4();
    if model != current {
        if current != 0 {
            let self_value = if current == 0xFFFF_FF9C { 0 } else { current };
            call3(
                0x8016_1800,
                current.wrapping_add(100),
                (actor + DaEnCoinAngle::OFFSET_UNK_AC4) as u32,
                self_value,
            );
        }
        if model != 0 {
            let self_value = if model == 0xFFFF_FF9C { 0 } else { model };
            call3(
                0x8016_1750,
                model.wrapping_add(100),
                (actor + DaEnCoinAngle::OFFSET_UNK_AC4) as u32,
                self_value,
            );
        }
    }

    let model_handle = call2(0x8007_8520, DaEnCoinAngle::at(actor).unk_ac4(), 0);
    call2(0x8001_4820, model_handle, (actor + DaEnCoinAngle::OFFSET_UNK_698) as u32);
    DaEnCoinAngle::at(actor).set_unk_6a0(0x1E);

    call4_f64x3(
        0x8001_46B0,
        (DBaseActor::at(actor).pos().x() - offset) as f64,
        -(offset + DBaseActor::at(actor).pos().y()) as f64,
        DBaseActor::at(actor).pos().z() as f64,
        (actor + DaEnCoinAngle::OFFSET_UNK_698) as u32,
    );

    let target = crate::platform::in_frame(crate::platform::rel(0x80A4_2810u32), || find_coin_owner_80a42810(actor));
    if target == 0 {
        let vtable = platform::read_u32(actor + DBase::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_0AE8),
        );
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80A4_28B0u32), || compute_coin_target_80a428b0(actor, target));
        // unknown: 0x80A429C0 is a 476-byte transform helper not translated
        // in this pass; the export calls it with the actor.
        call1(crate::platform::rel(0x80A4_29C0), actor as u32);
        crate::platform::in_frame(crate::platform::rel(0x80A4_26F0u32), || place_coin_model_80a426f0(actor));
        let vtable = platform::read_u32(actor + DBase::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            0x8035_3930,
        );
    }

    1
}

/// Places the coin model from the current position and animation state.
///
/// The virtual chain is `*(actor + 0x394) -> +0x28(...)` to obtain an inner
/// object, then slot `+0x14` on that object with the state name
/// `0x80B70B28`. A non-zero result selects the "hit" layout: the model block at
/// `+0x698` is positioned without the `0x80B2C6DC` lift and the yaw is taken
/// from `+0x104`. A zero result uses the normal layout with the `+0xB4` height
/// and the speed field `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_80a426f0` at `0x80A426F0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a426f0_FUN_80a426f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnCoin_c` instance with model block `+0x698`.
///
/// # Side effects
/// Writes the model transform (position, rotation and yaw).
///
/// # Safety
/// The nested vtable chain and the model block must be valid.
///
/// # Confidence
/// medium - the branch is explicit; the meaning of the virtual result and the
/// "hit" layout are inferred from the constants.
pub unsafe fn place_coin_model_80a426f0(actor: usize) {
    let holder = actor + DActorMultiState::OFFSET_STATE_MGR;
    let holder_vtable = ActUnk80a42180Holder::at(holder as usize).unk_0() as usize;
    let inner = call1(
        ActUnk80a42180HolderVtable::at(holder_vtable).unk_28() as usize,
        holder as u32,
    ) as usize;
    let inner_vtable = ActUnk80a42180Inner::at(inner).unk_0() as usize;
    let flag = call2(
        ActUnk80a42180InnerVtable::at(inner_vtable).unk_14() as usize,
        inner as u32,
        crate::platform::rel(0x80B7_0B28),
    );

    // observed: `(-flag | flag) < 0` is the compiler's "flag != 0" test.
    let hit = ((flag as i32).wrapping_neg() | flag as i32) < 0;
    if hit {
        call3_f64_f64(
            0x8001_46A0,
            (DBaseActor::at(actor).pos().x() - read_f32(crate::platform::rel(0x80B2_C6D0))) as f64,
            -(read_f32(crate::platform::rel(0x80B2_C6DC)) + DBaseActor::at(actor).pos().y()) as f64,
            (actor + 0x698) as u32,
        );
        let yaw = -(DBaseActor::at(actor).angle().z()) as i32;
        if DaEnCoinAngle::at(actor).unk_748() == 0 {
            call3_f64(
                0x8001_46F0,
                read_f32(crate::platform::rel(0x80B2_C6D4)) as f64,
                (actor + 0x698) as u32,
                yaw as u32,
            );
        } else {
            call3_f64(
                0x8001_46F0,
                read_f32(crate::platform::rel(0x80B2_C6D8)) as f64,
                (actor + 0x698) as u32,
                yaw as u32,
            );
        }
    } else {
        call4_f64x3(
            0x8001_46B0,
            (DBaseActor::at(actor).pos().x() - read_f32(crate::platform::rel(0x80B2_C6D0))) as f64,
            -(read_f32(crate::platform::rel(0x80B2_C6D0)) + DBaseActor::at(actor).pos().y()) as f64,
            DBaseActor::at(actor).pos().z() as f64,
            (actor + 0x698) as u32,
        );
        let yaw = -(DBaseActor::at(actor).angle().z()) as i32;
        call3_f64(
            0x8001_46F0,
            DBaseActor::at(actor).scale().x() as f64,
            (actor + 0x698) as u32,
            yaw as u32,
        );
    }
}

/// Searches live actors for the player id stored at `+0xAF4`.
///
/// It first walks the actor class `0x1A3` and compares `+0x39C`; when that list
/// is exhausted it walks class `0x1A4` and compares `+0x3E2`. On a match it
/// writes 0 to `+0xAE0` for `0x1A3` or 1 for `0x1A4` and returns the actor.
///
/// # Original
/// - Ghidra: `FUN_80a42810` at `0x80A42810` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a42810_FUN_80a42810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor whose `+0xAF4` byte identifies the wanted player.
///
/// # Returns
/// The matching actor, or 0 when neither class contains it.
///
/// # Side effects
/// Writes the class marker byte at `+0xAE0`.
///
/// # Safety
/// `0x80162D50` must be the actor-iterator for the running scene.
///
/// # Confidence
/// high - both class ids, both offsets and the marker values are explicit.
pub unsafe fn find_coin_owner_80a42810(actor: usize) -> usize {
    let mut current = 0u32;
    loop {
        current = call2(0x8016_2D50, 0x1A3, current);
        if current == 0 {
            let mut inner = 0u32;
            loop {
                inner = call2(0x8016_2D50, 0x1A4, inner);
                if inner == 0 {
                    return 0;
                }
                if DaEnCoinAngle::at(actor).unk_af4()
                    == DaEnCoinAngleInner::at(inner as usize).unk_3e2()
                {
                    DaEnCoinAngle::at(actor).set_unk_ae0(1);
                    return inner as usize;
                }
            }
        }

        if DaEnCoinAngle::at(actor).unk_af4() == DaEnCoinAngleCurrent::at(current as usize).unk_39c() {
            DaEnCoinAngle::at(actor).set_unk_ae0(0);
            return current as usize;
        }
    }
}

/// Computes the horizontal offset, distance and yaw from the coin to a target.
///
/// `0x8006CED0` writes the actor's current world x/z into the local vector.
/// The `+0xAE0` marker selects the tracked layout: marker 1 computes the
/// distance (`0x802BE470`), the yaw (`0x80237ED0`) and two angle corrections
/// from `0x807073D0`; marker 0 stores the raw offset at `+0xACC/+0xAD0`.
///
/// # Original
/// - Ghidra: `FUN_80a428b0` at `0x80A428B0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a428b0_FUN_80a428b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin actor receiving the target link.
/// * `target` - actor being tracked; `+0xAC/+0xB0` are its world position.
///
/// # Side effects
/// Writes `+0xAE4`, `+0xAE8`, `+0xAF0`, `+0xAF2`, and either `+0xACC/+0xAD0`.
///
/// # Safety
/// Both actors must be live and the `0x8006CED0` output buffer writable.
///
/// # Confidence
/// medium - the arithmetic is explicit; the roles of `0x802BE470`,
/// `0x80237ED0` and `0x807073D0` are inferred from their shapes.
pub unsafe fn compute_coin_target_80a428b0(actor: usize, target: usize) {
    DaEnCoinAngle::at(actor).set_unk_ae4(ActUnk80a42180Target::at(target).unk_0());

    let target_x = DBaseActor::at(target).pos().x();
    let target_z = DBaseActor::at(target).pos().y();

    // observed 0x8006CED0: it stores three floats at `+0/+4/+8`, and the call sites
    // put the target triple 12 bytes past the destination.
    let mut world = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0f32; 3]);
    call2(0x8006_CED0, world.as_mut_ptr() as u32, actor as u32);

    if DaEnCoinAngle::at(actor).unk_ae0() == 1 {
        let dz = target_z - world[1];
        let dx = target_x - world[0];

        let distance = call1_f64_ret_f32(0x802B_E470, (dx * dx + dz * dz) as f64);
        DaEnCoinAngle::at(actor).set_unk_ae8(distance);

        // observed: the first argument is -dz and the second is -dx.
        let yaw = call2_f64_f64(0x8023_7ED0, -(dz as f64), -(dx as f64)) as u16;
        DaEnCoinAngle::at(actor).set_unk_af2((yaw) as i16);

        let first = call1(crate::platform::rel(0x8070_73D0), target as u32) as u16;
        let yaw = (DaEnCoinAngle::at(actor).unk_af2() as u16).wrapping_sub(first);
        DaEnCoinAngle::at(actor).set_unk_af2((yaw) as i16);

        let second = call1(crate::platform::rel(0x8070_73D0), target as u32) as u16;
        let pitch = (DBaseActor::at(actor).angle().z() as u16).wrapping_sub(second);
        DaEnCoinAngle::at(actor).set_unk_af0((pitch) as i16);
    } else {
        DaEnCoinAngle::at(actor).set_unk_ad0(world[1] - target_z);
        DaEnCoinAngle::at(actor).set_unk_acc(world[0] - target_x);
    }
}

/// Record teardown of the crow-family descriptor skeleton.
///
/// Byte-identical to [`state_init_or_teardown_copy`]: engine clear through `0x8015F800`, then
/// `0x802B9280` only for a positive removal mode.
///
/// # Original
/// - Ghidra: `FUN_80a43150` at `0x80A43150` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43150_FUN_80a43150.c`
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
pub unsafe fn delete_coin_state_80a43150(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` forwarder of the crow skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a43270` at `0x80A43270` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a43270_FUN_80a43270.c`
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
/// modelled.
pub unsafe fn call_interface_slot_18_80a43270(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second `0x802DCBFC` forwarder, byte-identical to [`call_interface_slot_18_80a43270`].
///
/// # Original
/// - Ghidra: `FUN_80a432a0` at `0x80A432A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a432a0_FUN_80a432a0.c`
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
/// low - same literal reshuffle as [`call_interface_slot_18_80a43270`]; only the address differs.
pub unsafe fn call_interface_slot_24_80a432a0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Follows the `+0xAE4` owner either attached (mode `1`) or in an ellipse.
///
/// Mode `1` copies the owner angle into `+0xADE`, writes
/// `+0x104 = +0xAF0 + owner_angle`, places the actor at
/// `owner + radius*(cos, sin)(owner_angle + +0xAF2)` minus the `+0xD0` bias and
/// calls the owner callback `0x80707400`. Every other mode writes
/// `+0x104 = owner_angle + 0x4000` and places the actor on the ellipse
/// `(+0xACC, +0xAD0)` rotated by that angle.
///
/// # Original
/// - Ghidra: `FUN_80a429c0` at `0x80A429C0` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a429c0_FUN_80a429c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower; `+0xAE4` is the owner id, `+0xAE0` the mode byte,
///   `+0xAE8` the radius, `+0xACC`/`+0xAD0` the ellipse radii, `+0xAF0`/`+0xAF2`
///   the two attached-mode angle offsets and `+0xD0`/`+0xD4`/`+0xD8` the
///   per-frame position bias.
///
/// # Side effects
/// Writes `+0xAC..+0xB4`, `+0x104`, `+0xADE` (attached mode only) and calls the
/// owner's `0x80707400` callback.
///
/// # Safety
/// The owner id must resolve and the owner must be a live actor.
///
/// # Confidence
/// medium - the two branches, the `+0x4000` add and all six position terms are
/// literal, but `0x80707400` has no export in this module, so only its
/// `owner` argument is established.
pub unsafe fn follow_coin_owner_80a429c0(this: usize) {
    let owner = w141_lookup_by_id(DaEnCoinAngle::at(this).unk_ae4());
    let owner_x = DBaseActor::at(owner as usize).pos().x();
    let owner_y = DBaseActor::at(owner as usize).pos().y();
    let owner_angle = DBaseActor::at(owner as usize).angle().z();

    if DaEnCoinAngle::at(this).unk_ae0() == 1 {
        DaEnCoinAngle::at(this).set_unk_ade(owner_angle as u16);
        let face = DaEnCoinAngle::at(this).unk_af0() as i32 + owner_angle as i32;
        DBaseActor::at(this).angle().set_z((face as u16) as i16);

        // observed: the cos/sin pair uses the *second* offset (`+0xAF2`), which
        // is independent of the two offsets stored above.
        let angle = owner_angle as i32 + DaEnCoinAngle::at(this).unk_af2() as i32;
        let angle = angle as i16 as u16;
        let cos = w141_cos16(angle as f32 * (1.0 / 256.0));
        let sin = w141_sin16(angle as f32 * (1.0 / 256.0));
        let radius = DaEnCoinAngle::at(this).unk_ae8();
        DBaseActor::at(this).pos().set_x(owner_x + radius * cos - DBaseActor::at(this).center_offset().x());
        ActUnk80a42300::at(this).set_unk_b0(owner_y + radius * sin - DBaseActor::at(this).center_offset().y());
        // observed: the third term is `this+0xB4 - this+0xD8`; the owner's z is
        // read at entry into a dead stack slot and never used.
        ActUnk80a42300::at(this).set_unk_b4(DBaseActor::at(this).pos().z() - DBaseActor::at(this).center_offset().z());
        let _ = call1(crate::platform::rel(W141_FN_80707400), owner as u32);
    } else {
        // observed: `addi r29,r29,0x4000` - no compensating subtraction exists.
        let angle = (owner_angle as i32 + 0x4000) as i16 as u16;
        DBaseActor::at(this).angle().set_z((angle as u16) as i16);
        let cos = w141_cos16(angle as f32 * (1.0 / 256.0));
        let sin = w141_sin16(angle as f32 * (1.0 / 256.0));
        let ra = DaEnCoinAngle::at(this).unk_acc();
        let rb = DaEnCoinAngle::at(this).unk_ad0();
        ActUnk80a42300::at(this).set_unk_b4(DBaseActor::at(this).pos().z() - DBaseActor::at(this).center_offset().z());
        DBaseActor::at(this).pos().set_x(owner_x + (ra * cos - rb * sin) - DBaseActor::at(this).center_offset().x());
        ActUnk80a42300::at(this).set_unk_b0(owner_y + (ra * sin + rb * cos) - DBaseActor::at(this).center_offset().y());
    }
}
