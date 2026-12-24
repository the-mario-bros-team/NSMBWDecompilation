//! `daEnCoinWater_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a45c30Flag};
use crate::game::layouts::{ActUnk80a45db0};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnCoinWater};
use crate::game::layouts::{Unk80429D40};


/// Allocating constructor of the `0xAE0`-byte actor in this block.
///
/// The same sub-object chain as [`class_init_80a45100`] with one word less of
/// animation storage; the class vtable written last is `0x80B41AC4`.
///
/// # Original
/// - Ghidra: `FUN_80a45c30` at `0x80A45C30` (384 bytes)
/// - Symbol: `daEnCoinWater_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45c30_FUN_80a45c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD6C` entry call and the `0x802DCDB8` exit
///   call; they are the `_savegpr_25`/`_restgpr_25` pair.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates and initialises `0xAE0` bytes; writes the temporary vtables
/// `0x80301EA8`/`0x80B3A828`/`0x80302D78` and the class vtable `0x80B41AC4`;
/// clears the same tail words as [`class_init_80a45100`].
///
/// # Safety
/// Must run on a PowerPC target with the REL loaded.
///
/// # Confidence
/// high - size, vtables and every sub-object offset are literal.
pub unsafe fn class_init_80a45c30() -> usize {
    let actor = call1(EN59_FN_801628C0, 0xAE0) as usize;
    if actor != 0 {
        call1(EN59_FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80301EA8);
        call1(EN59_FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B3A828));
        call1(EN59_FN_800145B0, (actor + 0x698) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80302D78);
        call1(EN59_FN_80069020, (actor + 0x74C) as u32);
        DaEnCoinWater::at(actor).set_unk_768(0);
        call1(EN59_FN_80169CD0, (actor + 0x76C) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7AC) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7EC) as u32);
        call1(EN59_FN_80168D10, (actor + DaEnCoinWater::OFFSET_UNK_82C) as u32);
        DaEnCoinWater::at(actor).set_unk_82c(crate::platform::rel(EN59_VT_80B330E0));
        call1(EN59_FN_80168D10, (actor + DaEnCoinWater::OFFSET_UNK_864) as u32);
        DaEnCoinWater::at(actor).set_unk_864(crate::platform::rel(EN59_VT_80B330E0));
        DaEnCoinWater::at(actor).set_unk_89c(EN59_VT_803295D8);
        DaEnCoinWater::at(actor).set_unk_8a0(0);
        DaEnCoinWater::at(actor).set_unk_8a4(0);
        call1(EN59_FN_8016A5E0, (actor + 0x8A8) as u32);
        DaEnCoinWater::at(actor).set_unk_89c(EN59_VT_80329578);
        DaEnCoinWater::at(actor).set_unk_8c4(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B3EED4));
        call1(EN59_FN_80069020, (actor + 0x8D0) as u32);
        DaEnCoinWater::at(actor).set_unk_8ec(0);
        call1(EN59_FN_80169CD0, (actor + 0x8F0) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x930) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x970) as u32);
        call1(EN59_FN_80168D10, (actor + DaEnCoinWater::OFFSET_UNK_9B0) as u32);
        DaEnCoinWater::at(actor).set_unk_9b0(crate::platform::rel(EN59_VT_80B330E0));
        call1(EN59_FN_80168D10, (actor + DaEnCoinWater::OFFSET_UNK_9E8) as u32);
        DaEnCoinWater::at(actor).set_unk_9e8(crate::platform::rel(EN59_VT_80B330E0));
        DaEnCoinWater::at(actor).set_unk_a20(EN59_VT_803295D8);
        DaEnCoinWater::at(actor).set_unk_a24(0);
        DaEnCoinWater::at(actor).set_unk_a28(0);
        call1(EN59_FN_8016A5E0, (actor + 0xA2C) as u32);
        DaEnCoinWater::at(actor).set_unk_a20(EN59_VT_80329578);
        DaEnCoinWater::at(actor).set_unk_a48(0);
        DaEnCoinWater::at(actor).set_unk_a4c(0);
        DaEnCoinWater::at(actor).set_unk_a50(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B41AC4));
        DaEnCoinWater::at(actor).set_unk_ac4(0);
        DaEnCoinWater::at(actor).set_unk_ac8(0);
    }
    actor
}

/// Commits the actor's position and heading into the `+0x698` matrix block,
/// with the same `-x`/`-z` axis swap used by the surrounding actors.
///
/// # Original
/// - Ghidra: `FUN_80a46090` at `0x80A46090` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46090_FUN_80a46090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; position at `+0xAC`/`+0xB0`/`+0xB4`, scale at `+0xDC`,
///   pitch at `+0x104`, matrix block at `+0x698`.
///
/// # Side effects
/// Calls the three-double placement helper `0x800146B0` with
/// `(x - 8.0, -(8.0 + z), y)` and the rotation helper `0x800146F0` with the
/// negated pitch (`0x80B2C7B0` is `8.0`).
///
/// # Safety
/// The matrix block must be writable.
///
/// # Confidence
/// high - both call shapes and all three constants are literal.
pub unsafe fn commit_water_coin_matrix_80a46090(this: usize) {
    call4_f64x3(
        EN59_FN_800146B0,
        (DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(EN59_DAT_80B2C7B0))) as f64,
        -(read_f32(crate::platform::rel(EN59_DAT_80B2C7B0)) + DBaseActor::at(this).pos().y()) as f64,
        DBaseActor::at(this).pos().z() as f64,
        (this + 0x698) as u32,
    );
    let pitch = -(DBaseActor::at(this).angle().z()) as i32;
    call3_f64(
        EN59_FN_800146F0,
        DBaseActor::at(this).scale().x() as f64,
        (this + 0x698) as u32,
        pitch as u32,
    );
}

/// Moves the `+0xAD0` tilt ramp toward `0` or `0x100` depending on which
/// side of the Ã‚±`0x3FF` pitch band the actor is on.
///
/// # Original
/// - Ghidra: `FUN_80a46100` at `0x80A46100` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46100_FUN_80a46100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; pitch at `+0x104`, ramp at `+0xAD0`.
/// - `side` - `0` selects the positive side, any non-zero value the negative
///   side.
///
/// # Side effects
/// Decrements the ramp by `0x10` (clamped at `0`) when the pitch is outside
/// the selected band, otherwise increments it by `0x10` (clamped at `0x100`).
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - both thresholds, both steps and both clamps are literal.
pub unsafe fn step_coin_tilt_ramp_80a46100(this: usize, side: i32) {
    let mut reverse = false;
    if side == 0 {
        if (DBaseActor::at(this).angle().z()) > 0x3FF {
            reverse = true;
        }
    } else if (DBaseActor::at(this).angle().z()) < -0x3FF {
        reverse = true;
    }
    if reverse {
        let value = (DaEnCoinWater::at(this).unk_ad0()).wrapping_sub(0x10);
        DaEnCoinWater::at(this).set_unk_ad0((value as u16) as i16);
        if value > 0 {
            return;
        }
        DaEnCoinWater::at(this).set_unk_ad0(0);
        return;
    }
    let value = (DaEnCoinWater::at(this).unk_ad0()).wrapping_add(0x10);
    DaEnCoinWater::at(this).set_unk_ad0((value as u16) as i16);
    if value < 0x100 {
        return;
    }
    DaEnCoinWater::at(this).set_unk_ad0(0x100);
}

/// Integrates the tilt ramp into the actor's pitch and flips the `+0xAD2`
/// direction byte when the ramp reaches either end.
///
/// # Original
/// - Ghidra: `FUN_80a46180` at `0x80A46180` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46180_FUN_80a46180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; pitch at `+0x104`, ramp at `+0xAD0`, direction at
///   `+0xAD2`.
///
/// # Side effects
/// Calls [`step_coin_tilt_ramp_80a46100`] with the current direction, then adds the ramp to
/// the pitch when the direction is `0` (subtracts it otherwise). When the
/// ramp is `0` the direction byte flips.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - the direction test, the add/subtract and the two flips are literal.
pub unsafe fn integrate_water_tilt_80a46180(this: usize) {
    step_coin_tilt_ramp_80a46100(this, DaEnCoinWater::at(this).unk_ad2() as i32);
    if DaEnCoinWater::at(this).unk_ad2() == 0 {
        let value = (DBaseActor::at(this).angle().z())
            .wrapping_add(DaEnCoinWater::at(this).unk_ad0());
        DBaseActor::at(this).angle().set_z((value as u16) as i16);
        if DaEnCoinWater::at(this).unk_ad0() as u16 == 0 {
            DaEnCoinWater::at(this).set_unk_ad2(1);
        }
    } else {
        let value = (DBaseActor::at(this).angle().z())
            .wrapping_sub(DaEnCoinWater::at(this).unk_ad0());
        DBaseActor::at(this).angle().set_z((value as u16) as i16);
        if DaEnCoinWater::at(this).unk_ad0() as u16 == 0 {
            DaEnCoinWater::at(this).set_unk_ad2(0);
        }
    }
}

/// Deleting destructor for the second `0xAE8`-byte actor in this block.
///
/// # Original
/// - Ghidra: `FUN_80a466f0` at `0x80A466F0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a466f0_FUN_80a466f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Object to tear down; may be null.
/// - `free_flag` - positive values free the allocation.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for a positive flag, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live instance or null.
///
/// # Confidence
/// high - the null test, the base call and the free test are literal.
pub unsafe fn destroy_state_id_80a466f0(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(EN59_FN_8015F800, this as u32, 0);
        if free_flag > 0 {
            call1(EN59_FN_802B9280, this as u32);
        }
    }
    this
}

/// Argument-swapping forwarder at `0x80A46810`.
///
/// # Original
/// - Ghidra: `FUN_80a46810` at `0x80A46810` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46810_FUN_80a46810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is unknown.
pub unsafe fn call_interface_slot_18_80a46810(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder at `0x80A46840`.
///
/// # Original
/// - Ghidra: `FUN_80a46840` at `0x80A46840` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46840_FUN_80a46840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - identical to [`call_interface_slot_18_80a46810`]; only the address differs.
pub unsafe fn call_interface_slot_24_80a46840(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// "Spawn under the water surface" entry.
///
/// # Original
/// - Ghidra: `FUN_80a45db0` at `0x80A45DB0` (500 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a45db0_FUN_80a45db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawned actor; `+0xAC4` is the grid cell handle, `+0x698` the
///   grid record, `+0x534` the water effect slot and `+0x600` the phase word.
///
/// # Returns
/// `1` on the spawn path, `2` when the ground query reports the cell occupied
/// (the `0x80429D14` flag byte then gets bit 0).
///
/// # Side effects
/// Writes `+0xB4`, copies the position into `+0x6E8`, replaces the grid handle
/// with the null-sentinel-adjusted `0x80161800`/`0x80161750` pair, builds the
/// `+0x698` record and raises the `0x80B70CE8` token.
///
/// # Safety
/// The stage pointer, the flag byte and the grid handle must be live.
///
/// # Confidence
/// high - every store, both sentinel arms and all nine call sites are literal;
/// `0x8007FB10` receives `f1 = 1.0`, `f2 = y - 8`, `f3 = x + 8`, `f4 = 8`.
pub unsafe fn init_water_coin_80a45db0(this: usize) -> i32 {
    let scene = platform::read_u8(W130_PTR_EXT_80429D28);
    if scene == 0 {
        DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W130_DAT_80B2C7AC)));
    } else {
        DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W130_DAT_80B2C7A8)));
    }

    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y();
    let z = DBaseActor::at(this).pos().z();
    DaEnCoinWater::at(this).set_unk_6e8(x);
    DaEnCoinWater::at(this).set_unk_6ec(y);
    DaEnCoinWater::at(this).set_unk_6f0(z);

    let hit = call4(
        W130_FN_80077810,
        platform::read_u32(W130_PTR_80429DD0),
        (x as i32 as u32) & 0xFFFF,
        ((-y) as i32 as u32) & 0xFFFF,
        scene as u32,
    );
    if hit != 0 {
        let flag = platform::read_u32(W130_PTR_EXT_80429D14) as usize;
        ActUnk80a45c30Flag::at(flag).set_unk_0(ActUnk80a45c30Flag::at(flag).unk_0() | 1);
        return 2;
    }

    // 0x80A45E64: shift the spawn point by the `+0x8` effect radius.
    let radius = read_f32(crate::platform::rel(W130_DAT_80B2C7B0));
    let nx = x + radius;
    let ny = y - radius;
    DBaseActor::at(this).pos().set_x(nx);
    DBaseActor::at(this).pos().set_y(ny);
    let one = read_f32(crate::platform::rel(W130_DAT_80B2C7B4));
    DBaseActor::at(this).scale().set_x(one);
    DBaseActor::at(this).scale().set_y(one);
    DBaseActor::at(this).scale().set_z(one);
    let zero = read_f32(crate::platform::rel(W130_DAT_80B2C7B8));
    DBaseActor::at(this).center_offset().set_x(zero);
    DBaseActor::at(this).center_offset().set_y(zero);
    let _ = w130_call10_f64x4(
        W130_FN_8007FB10,
        one as f64,
        ny as f64,
        nx as f64,
        radius as f64,
        (this + 0x534) as u32,
        this as u32,
        crate::platform::rel(W130_TOKEN_80B70D18),
        1,
        0,
        0,
    );
    DaEnCoinWater::at(this).set_unk_600(5);

    // 0x80A45EC4: rebind the grid handle; `-100` is the null sentinel.
    let current = DaEnCoinWater::at(this).unk_ac4();
    DaEnCoinWater::at(this).set_unk_612(scene);
    let wanted = platform::read_u32(W130_PTR_80429DD0);
    if wanted != current {
        if current != 0 {
            let arg = if current == 0xFFFF_FF9C { 0 } else { current };
            call3(
                W130_FN_80161800,
                current.wrapping_add(100),
                (this + DaEnCoinWater::OFFSET_UNK_AC4) as u32,
                arg,
            );
        }
        if wanted != 0 {
            let arg = if wanted == 0xFFFF_FF9C { 0 } else { wanted };
            call3(
                W130_FN_80161750,
                wanted.wrapping_add(100),
                (this + DaEnCoinWater::OFFSET_UNK_AC4) as u32,
                arg,
            );
        }
    }

    let handle = call2(W130_FN_80078520, DaEnCoinWater::at(this).unk_ac4(), 0);
    call2(W130_FN_80014820, handle, (this + 0x698) as u32);
    DaEnCoinWater::at(this).set_unk_6a0(0x1E);
    call4_f64_f64_f64(
        W130_FN_800146B0,
        (DBaseActor::at(this).pos().x() - radius) as f64,
        -(radius + DBaseActor::at(this).pos().y()) as f64,
        DBaseActor::at(this).pos().z() as f64,
        (this + 0x698) as u32,
    );
    call1(crate::platform::rel(W130_FN_80A46090), this as u32);
    w130_state_call(this, crate::platform::rel(W130_TOKEN_80B70CE8));
    1
}

// --- 124l. vertical ping-pong platform step -------------------------------

/// Steps the vertical ping-pong platform's travel and height.
///
/// A zero manager word (`*0x80429D40 + 0x2C`) re-seeds the travel target
/// `+0xAD8` from the source latch `+0xAD4` and clears the offset and counter.
/// With a non-zero target the sign selects the direction, `+0xACE` moves by
/// `Ã‚±0x400`, `+0xACC` counts `0x400` per frame and wraps at `0x8000` (clearing
/// the target and the offset), and the displacement is `4.0 * sin` of the
/// offset. The height is the reference height plus `+0x61C` plus that
/// displacement; the `+0x104` ramp is applied by [`integrate_water_tilt_80a46180`] and the latch
/// is refreshed from the manager.
///
/// # Original
/// - Ghidra: `FUN_80a46200` at `0x80A46200` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a46200_FUN_80a46200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the platform; `+0x0B0` the y, `+0x61C` the base height,
///   `+0xACC` the `u16` travel counter, `+0xACE` the `s16` travel offset,
///   `+0xAD4` the source latch and `+0xAD8` the signed travel target.
///
/// # Side effects
/// Writes `+0xB0`, `+0xACC`, `+0xACE`, `+0xAD4` and `+0xAD8`; calls
/// [`integrate_water_tilt_80a46180`].
///
/// # Safety
/// The `0x80429D40` and `0x80429DD0` globals must be mapped.
///
/// # Confidence
/// high - the ping-pong arithmetic, the `0x400` steps, the `0x8000` wrap and the
/// `4.0` amplitude are literal.
pub unsafe fn step_water_coin_bob_80a46200(this: usize) {
    let meas = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_C4);
    let manager = platform::read_u32(DAT_80429D40);

    if Unk80429D40::at(manager as usize).unk_2c() == 0
        && DaEnCoinWater::at(this).unk_ad4() != 0
    {
        DaEnCoinWater::at(this).set_unk_ad8((DaEnCoinWater::at(this).unk_ad4()) as i32);
        DaEnCoinWater::at(this).set_unk_ace(0);
        DaEnCoinWater::at(this).set_unk_acc(0);
    }

    let mut disp = read_f32(crate::platform::rel(W142_TABLE_80B2C7A0) + 0x18);
    if DaEnCoinWater::at(this).unk_ad8() as u32 != 0 {
        let target = DaEnCoinWater::at(this).unk_ad8();
        let offset = DaEnCoinWater::at(this).unk_ace();
        let offset = if target < 0 {
            offset.wrapping_sub(0x400)
        } else {
            offset.wrapping_add(0x400)
        };
        DaEnCoinWater::at(this).set_unk_ace((offset as u16) as i16);

        let counter = DaEnCoinWater::at(this).unk_acc().wrapping_add(0x400);
        DaEnCoinWater::at(this).set_unk_acc(counter);
        if counter >= 0x8000 {
            DaEnCoinWater::at(this).set_unk_acc(0);
            DaEnCoinWater::at(this).set_unk_ad8(0);
            DaEnCoinWater::at(this).set_unk_ace(0);
        }
        let theta = w142_qr3_u16(this + DaEnCoinWater::OFFSET_UNK_ACE) * read_f32(crate::platform::rel(W142_TABLE_80B2C7A0) + 0x1C);
        disp = read_f32(crate::platform::rel(W142_TABLE_80B2C7A0) + 0x20) * w141_sin16(theta);
    }

    ActUnk80a45db0::at(this).set_unk_b0(disp + (meas + DaEnCoinWater::at(this).unk_61c()));
    crate::platform::in_frame(crate::platform::rel(0x80A4_6180u32), || integrate_water_tilt_80a46180(this));
    DaEnCoinWater::at(this).set_unk_ad4(Unk80429D40::at(manager as usize).unk_2c());
}

/// State `Wait`, entry: does nothing.
///
/// # Original
/// - Address: `0x80A463C0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_coin_water_initialize_state_wait(_this: usize) {
}

/// State `Wait`, every frame: tail call of `0x80A46330`.
///
/// # Original
/// - Address: `0x80A463E0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_coin_water_execute_state_wait(this: usize) {
    collect_coin_water_80a46330(this);
}

/// State `Wait`, leave: does nothing.
///
/// # Original
/// - Address: `0x80A463D0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_coin_water_finalize_state_wait(_this: usize) {
}

/// With bit 0 of the word `+0x60C` set, calls `0x800777B0` for the tile at
/// `(+0x6E8, -(+0x6EC))` on layer `+0x38F` and removes the coin; otherwise steps
/// the object at `+0x534` (`0x8007F900`).
///
/// # Original
/// - Address: `0x80A46330` (`d_enemiesNP`), 132 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn collect_coin_water_80a46330(this: usize) {
    if crate::platform::read_u32(this + 0x60C) & 1 == 0 {
        crate::platform::call1(0x8007_F900, (this + 0x534) as u32);
        return;
    }
    let x = crate::platform::read_f32(this + 0x6E8) as i32 as u32 & 0xFFFF;
    let y = (-crate::platform::read_f32(this + 0x6EC)) as i32 as u32 & 0xFFFF;
    let layer = u32::from(crate::platform::read_u8(this + 0x38F));
    crate::platform::call4(0x8007_77B0, crate::platform::read_u32(0x8042_9DD0), x, y, layer);
    crate::platform::call1(0x8016_2510, this as u32);
}
