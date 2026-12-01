//! `daEnPataKuribo_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `walk` state and binds both winged models.
///
/// The `walk` clip is bound to `+0x584` over the `+0x544` model at weight `2.0`
/// and forced to `1.0`; the `wing_kuri` node is bound to `+0x8A0` over `+0x860`
/// at weight `0.0`. The `+0x5C0` clip is then linked to the main model at
/// weight `8.0`, restarted at frame `0`, and its frame is set to the `0xB4`
/// query result (`0x800B2EE0`, an unsigned-int to `f64` conversion). The body
/// finishes with `+0x500 = 0`, `+0x114 = -0.125`, the per-side speed into
/// `+0xE8`, the zeroed `+0xEC`/`+0xF0`, the `main.dol` gravity word at `+0xF8`
/// and the `0x40`/`0` timers.
///
/// # Original
/// - Ghidra: `FUN_80adf4b0` at `0x80ADF4B0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf4b0_FUN_80adf4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Binds three clips and writes the walk speed, pitch and timer words.
///
/// # Safety
/// Both models must be loaded and every holder bound.
///
/// # Confidence
/// medium - every call and store is literal; the `0x800B2EE0` result is only
/// known through the `0x43300000`/`2^52` conversion pair, which is an
/// unsigned-int to `f64` cast.
pub unsafe fn fn_80adf4b0(this: usize) {
    let walk_clip = crate::platform::GuestLocal::new( call2(
        FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(W111_WING_WALK_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        ((walk_clip.as_ptr() as *const u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        f64::from(read_f32(crate::platform::rel(W111_WING_WALK_WEIGHT))),
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_WING_ONE))), (this + 0x584) as u32);

    let wing_clip = crate::platform::GuestLocal::new( call2(
        FN_8023A0B0,
        (this + 0x85C) as u32,
        crate::platform::rel(W111_WING_NODE) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x8A0) as u32,
        (this + 0x860) as u32,
        ((wing_clip.as_ptr() as *const u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        0.0,
        (this + 0x860) as u32,
        (this + 0x8A0) as u32,
    );
    call3_f64(
        FN_80169F80,
        f64::from(read_f32(crate::platform::rel(W111_WING_HALF))),
        (this + 0x544) as u32,
        (this + 0x5C0) as u32,
    );
    call3_f64(FN_80166F10, 0.0, (this + 0x5C0) as u32, 0);
    call3(FN_80166F40, (this + 0x5C0) as u32, 0, 0);

    let frames = call1(FN_800B2EE0, 0xB4);
    call3_f64(FN_80166EF0, f64::from(frames), (this + 0x5C0) as u32, 0);

    crate::game::layouts::DEn::at(this as usize).set_timer_0(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W111_WING_PITCH)));
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W111_WING_SPEED) + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_WING_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(platform::read_u32(W111_WING_GRAVITY)));
    platform::write_u32(this + 0x8DC, 0);
    platform::write_u16(this + 0x8D8, 0x40);
}

/// Flap frame step of the winged actor.
///
/// Both holders and the `+0x5C0` clip are ticked, the two base steps run and
/// the `+0x8D8` timer counts down. While the `0x80096E60` mask has bit 0 set
/// and `+0x45C` is clear, the body either retires a facing mismatch (switching
/// to `0x80B76E28` when the side changed after the timer expired) or alternates
/// the `+0x8DA` flap phase: on phase `0` the `+0x8A0` blend is cleared, the
/// phase advances and `+0xEC` becomes `3.0` (phase 0) or `1.25`; phase 0 also
/// arms `+0x500 = 0x50`. While `+0x500` is set the vertical speed is zeroed and
/// the blend is cleared once the clip reaches frame `12.0`. Bit 1 mirrors
/// `+0xEC`, bit 2 switches to `0x80B76E28`, and the position is probed with a
/// `0.0` ground step.
///
/// # Original
/// - Ghidra: `FUN_80adf620` at `0x80ADF620` (468 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf620_FUN_80adf620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Ticks all holders, writes `+0x8D8`, `+0x8DA`, `+0xEC`, `+0x500`, the `+0x8A0`
/// blend and the position, and may change state.
///
/// # Safety
/// The holders, the clip and the physics body must be live.
///
/// # Confidence
/// high - every mask bit, constant and branch is literal.
pub unsafe fn fn_80adf620(this: usize) {
    let model_vtable = platform::read_u32(this + 0x544) as usize;
    call1(
        platform::read_u32(model_vtable + 0x1C) as usize,
        (this + 0x544) as u32,
    );
    let wing_vtable = platform::read_u32(this + 0x860) as usize;
    call1(
        platform::read_u32(wing_vtable + 0x1C) as usize,
        (this + 0x860) as u32,
    );
    let clip_vtable = platform::read_u32(this + 0x5C0) as usize;
    call1(
        platform::read_u32(clip_vtable + 0x14) as usize,
        (this + 0x5C0) as u32,
    );

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    if platform::read_u16(this + 0x8D8) != 0 {
        platform::write_u16(this + 0x8D8, platform::read_u16(this + 0x8D8) - 1);
    }

    let flags = call1(FN_80096E60, this as u32);
    if (flags & 1) != 0 && platform::read_u8(this + 0x45C) == 0 {
        if platform::read_u16(this + 0x8D8) == 0 {
            let side = call2(FN_80096240, this as u32, (this + 0xAC) as u32);
            if crate::game::layouts::DActor::at(this as usize).facing() as u32 != side {
                w111_switch_state(this, crate::platform::rel(W111_STATE_80B76E28));
                return;
            }
        }

        if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
            call1(W111_FN_80031FA0, this as u32);
            call2_f64(
                FN_801680E0,
                f64::from(read_f32(crate::platform::rel(W111_WING_ZERO))),
                (this + 0x8A0) as u32,
            );
            let phase = (platform::read_u16(this + 0x8DA) + 1) & 3;
            platform::write_u16(this + 0x8DA, phase);
            if phase == 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_FLAP_FAST)));
            } else {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_FLAP_SLOW)));
            }
            if platform::read_u16(this + 0x8DA) == 0 {
                crate::game::layouts::DEn::at(this as usize).set_timer_0(0x50);
            }
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_ZERO)));
            if call2_f64(
                FN_801690E0,
                f64::from(read_f32(crate::platform::rel(W111_WING_FLAP_LEN))),
                (this + 0x8A0) as u32,
            ) != 0
            {
                call2_f64(
                    FN_801680E0,
                    f64::from(read_f32(crate::platform::rel(W111_WING_ZERO))),
                    (this + 0x8A0) as u32,
                );
            }
        }
    }

    if (flags & 2) != 0 {
        let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-speed);
    }
    if (flags & 4) != 0 {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76E28));
    }

    call3_f64(FN_80097170, 0.0, this as u32, (this + 0xAC) as u32);
}

/// Turns the winged actor back to its facing after a flight.
///
/// The base step, the `+0x5C0` clip tick, the input mask and a `0.0` ground
/// probe run first. `0x8015F4F0` then steps the `+0x102` yaw towards the
/// per-side value of `0x8042C1A4` by `4 * 0x8042B4C8`, and arrival switches the
/// actor to `0x80B76DE8`.
///
/// # Original
/// - Ghidra: `FUN_80adf850` at `0x80ADF850` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf850_FUN_80adf850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Steps `+0x102` and may change state.
///
/// # Safety
/// The clip holder and the `main.dol` tables must be readable.
///
/// # Confidence
/// high - the angle step, both tables and the state word are literal; the first
/// `0x8006CDE0` call is printed without arguments and receives the actor.
pub unsafe fn fn_80adf850(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    let clip_vtable = platform::read_u32(this + 0x5C0) as usize;
    call1(
        platform::read_u32(clip_vtable + 0x14) as usize,
        (this + 0x5C0) as u32,
    );
    call1(FN_80096E60, this as u32);
    call3_f64(FN_80097170, 0.0, this as u32, (this + 0xAC) as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target = platform::read_u16(W111_WING_YAW + side * 2) as u32;
    let step = (platform::read_u32(W111_WING_TURN_STEP) << 2) as u16 as i16;
    if call3(FN_8015F4F0, (this + 0x102) as u32, target, step as i32 as u32) != 0 {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76DE8));
    }
}
