//! `daEnChoropu_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Switches to the probe state when flag bit 1 is clear and the proximity probe
/// `0x80A368B0` finds a target, or unconditionally when bit 1 is set.
///
/// # Original
/// - Ghidra: `FUN_80a36b10` at `0x80A36B10` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36b10_FUN_80a36b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; flags at `+0x04`.
///
/// # Side effects
/// May switch to the `0x80B703D8` state through the `+0xD4` slot.
///
/// # Safety
/// `this` and its class vtable must be valid.
///
/// # Confidence
/// medium - the guard and both branches are literal; the export prints
/// `FUN_80a368b0()` without an argument, so the receiver is inferred from `r3`.
pub unsafe fn fn_80a36b10(this: usize) {
    if platform::read_u32(this + 4) & 1 == 0 {
        // inferred: 0x80A368B0 takes the actor, live in r3 at this call.
        if call1(crate::platform::rel(W117_FN_80A368B0), this as u32) != 0 {
            switch_state(this, crate::platform::rel(W117_STATE_80B703D8));
        }
    } else {
        switch_state(this, crate::platform::rel(W117_STATE_80B703D8));
    }
}

/// Arms the `+0x5C0` timer, raises `+0x360` and plays the `0x219` sound for a
/// non-flipped actor.
///
/// # Original
/// - Ghidra: `FUN_80a36b90` at `0x80A36B90` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36b90_FUN_80a36b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor.
///
/// # Side effects
/// Writes `+0x5C0` and `+0x360` and emits one sound request.
///
/// # Safety
/// The actor and the sound manager at `0x80429D5C` must be valid.
///
/// # Confidence
/// high - the two stores, the bit test and the sound id are literal.
pub unsafe fn fn_80a36b90(this: usize) {
    crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0(0x1E);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    if platform::read_u32(this + 4) & 1 == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            W117_FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            W117_FN_80197F00,
            platform::read_u32(W117_DAT_80429D5C),
            0x219,
            position.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Binds the `go_out_st` clip to the `+0x584` holder and seeds the speed triple
/// from the `+0x04` flag.
///
/// # Original
/// - Ghidra: `FUN_80a36e70` at `0x80A36E70` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36e70_FUN_80a36e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; model `+0x540`, matrix `+0x544`, clip
///   holder `+0x584`.
///
/// # Side effects
/// Binds and starts the clip and writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// The three holders and the clip entry must be valid.
///
/// # Confidence
/// high - the clip name, the binding sequence and both speed branches are
/// literal.
pub unsafe fn fn_80a36e70(this: usize) {
    let mut entry = crate::platform::GuestLocal::new( [call2(
        W117_FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(W117_STR_80B3DDE0) as u32,
    )]);
    call4(
        W117_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        entry.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        W117_FN_80169F80,
        read_f32(crate::platform::rel(W117_DAT_80B2C160)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        W117_FN_801680E0,
        read_f32(crate::platform::rel(W117_DAT_80B2C158)) as f64,
        (this + 0x584) as u32,
    );

    let zero = platform::read_u32(crate::platform::rel(W117_DAT_80B2C160));
    if platform::read_u32(this + 4) & 1 == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C1A0))));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    }
}

/// Releases the `+0x544` clip object, runs the two base steps and switches to
/// the exit state when the animation object reports completion.
///
/// # Original
/// - Ghidra: `FUN_80a36f30` at `0x80A36F30` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36f30_FUN_80a36f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor; clip object `+0x544`, animation `+0x1EC`.
///
/// # Side effects
/// Calls the `+0x1C` slot of `+0x544`, the two base steps, and may zero
/// `+0xEC` and switch to `0x80B70458`.
///
/// # Safety
/// The clip object, its vtable and the class vtable must be valid.
///
/// # Confidence
/// high - every call, the slot offset and the state word are literal.
pub unsafe fn fn_80a36f30(this: usize) {
    let vtable = crate::game::layouts::DaEnChoropu::at(this as usize).unk_544() as usize;
    call1(
        platform::read_u32(vtable + 0x1C) as usize,
        (this + 0x544) as u32,
    );
    call1(W117_FN_8006CDE0, this as u32);
    call1(W117_FN_800955F0, this as u32);
    if call1(W117_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W117_DAT_80B2C160))));
        switch_state(this, crate::platform::rel(W117_STATE_80B70458));
    }
}

/// Stops the `+0x584` clip, clears the speed triple and raises `+0x360`.
///
/// # Original
/// - Ghidra: `FUN_80a37690` at `0x80A37690` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37690_FUN_80a37690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the brakesmoke actor.
///
/// # Side effects
/// Sets the `+0x584` blend weight to `0.8`, zeroes `+0xE8..+0xF0` and writes
/// `+0x360`.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - the blend call and the four stores are literal.
pub unsafe fn fn_80a37690(this: usize) {
    call2_f64(
        W117_FN_801680E0,
        read_f32(crate::platform::rel(W117_DAT_80B2C1B4)) as f64,
        (this + 0x584) as u32,
    );
    let zero = platform::read_u32(crate::platform::rel(W117_DAT_80B2C160));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Six-state drop/bounce handler of an enemy actor.
///
/// # Original
/// - Ghidra: `FUN_80a37830` at `0x80A37830` (1148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37830_FUN_80a37830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` is its state word, `+0xE8` the fall/vertical
///   offset, `+0x844/+0x848` the launch height and its `1/15` slope,
///   `+0x84C/+0x850` the horizontal speed and the animation ramp.
///
/// # Side effects
/// Runs the shared base steps, the `+0x584` holder blend, the landing/bounce
/// transition and, in state 6, the `+0xD4` class-vtable call. Every write is
/// listed at its branch below.
///
/// # Safety
/// The actor, its `+0x544` and `+0x60` vtables, and the `+0x584` animation
/// holder must all be valid.
///
/// # Confidence
/// high - the guard chain, all six states and every store are literal in the
/// export; the only elided values are the `f31`/`f30` spill pairs, which the
/// spec identified as `psq_st qr0` saves (no quantisation is involved).
pub unsafe fn fn_80a37830(this: usize) {
    // 0x80A37860: the model holder's own per-frame slot.
    let holder = crate::game::layouts::DaEnChoropu::at(this as usize).unk_544() as usize;
    let _ = call1(platform::read_u32(holder + 0x1C) as usize, (this + 0x544) as u32);

    call1(W129_FN_8006CDE0, this as u32);
    call1(W129_FN_800955F0, this as u32);

    if call1(W129_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W129_DAT_80B2C160)));
    }

    if call2(W129_FN_8006FA40, (this + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W129_DAT_80B2C160)));
        if crate::game::layouts::DaEnChoropu::at(this as usize).unk_854() == 0 {
            call2_f64(
                W129_FN_801680E0,
                read_f32(crate::platform::rel(W129_DAT_80B2C1B4)) as f64,
                (this + 0x584) as u32,
            );
            crate::game::layouts::DActor::at(this as usize).set_action_state(6);
        } else {
            call2_f64(
                W129_FN_801680E0,
                read_f32(crate::platform::rel(W129_DAT_80B2C1C0)) as f64,
                (this + 0x584) as u32,
            );
        }
    }

    call1(crate::platform::rel(W129_FN_80A38050), this as u32);

    if crate::game::layouts::DaEnChoropu::at(this as usize).unk_864() != 0 && crate::game::layouts::DaEnChoropu::at(this as usize).unk_854() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W129_DAT_80B2C160)));
        call2_f64(
            W129_FN_801680E0,
            read_f32(crate::platform::rel(W129_DAT_80B2C1B4)) as f64,
            (this + 0x584) as u32,
        );
        crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_864(0);
        crate::game::layouts::DActor::at(this as usize).set_action_state(6);
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            // 0x80A37964: start the drop.
            if call1(crate::platform::rel(W129_FN_80A36A50), this as u32) == 0 {
                return;
            }
            let fall = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
            let slope = fall / read_f32(crate::platform::rel(W129_DAT_80B2C1DC));
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_854(0);
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_844(fall);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_84c(0.0);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_850(0.0);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_848(slope);

            // The anticipation distance is a minimum of one unit when the
            // actor has no fall height at all.
            let offset = if fall == 0.0 {
                read_f32(crate::platform::rel(W129_DAT_80B2C158))
            } else {
                read_f32(crate::platform::rel(W129_DAT_80B2C1E0)) * (fall.abs() / read_f32(crate::platform::rel(W129_DAT_80B2C1E4)))
            };

            let position = call1(crate::platform::rel(W129_FN_80A37DE0), this as u32) as usize;
            let anchor = read_f32(position);
            let mut distance = if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
                let raw = -((crate::game::layouts::DBaseActor::at(this as usize).pos().x()) - (anchor - offset));
                if raw > 0.0 {
                    -raw
                } else {
                    raw
                }
            } else {
                let raw = (offset + anchor) - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
                if raw < 0.0 {
                    -raw
                } else {
                    raw
                }
            };

            if distance == 0.0 {
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_84c(0.0);
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_850(0.0);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
            } else {
                let two = read_f32(crate::platform::rel(W129_DAT_80B2C1D8));
                let old_fall = crate::game::layouts::DaEnChoropu::at(this as usize).unk_844();
                let target = crate::game::layouts::DaEnChoropu::at(this as usize).unk_848();
                let delta = target - old_fall;
                let speed = (two * old_fall * delta + delta * delta) / (two * distance);
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_84c(speed);
                let ratio = delta / speed;
                let before = call1_ret_f32(W129_FN_801680C0, (this + 0x584) as u32);
                let after = call1_ret_f32(W129_FN_801680C0, (this + 0x584) as u32);
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_850((read_f32(crate::platform::rel(W129_DAT_80B2C1E8)) * after - before) / ratio);
            }

            // 0x80A37AA4: snap a tiny horizontal speed to the minimum step.
            let speed = crate::game::layouts::DaEnChoropu::at(this as usize).unk_84c();
            if speed.abs() <= read_f32(crate::platform::rel(W129_DAT_80B2C1EC)) && speed != 0.0 {
                if speed <= 0.0 {
                    crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_84c(read_f32(crate::platform::rel(W129_DAT_80B2C1F0)));
                } else {
                    crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_84c(read_f32(crate::platform::rel(W129_DAT_80B2C1EC)));
                }
            }
        }
        2 => {
            // 0x80A37AE8: ramp the animation while the fall integrates.
            if crate::game::layouts::DaEnChoropu::at(this as usize).unk_850() > 0.0 {
                let mut blend = crate::game::layouts::DaEnChoropu::at(this as usize).unk_850()
                    + call1_ret_f32(W129_FN_801680C0, (this + 0x584) as u32);
                if blend >= read_f32(crate::platform::rel(W129_DAT_80B2C1C0)) {
                    blend = read_f32(crate::platform::rel(W129_DAT_80B2C1C0));
                }
                call2_f64(W129_FN_801680E0, blend as f64, (this + 0x584) as u32);
            }

            let next = crate::game::layouts::DBaseActor::at(this as usize).speed().x() + crate::game::layouts::DaEnChoropu::at(this as usize).unk_84c();
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(next);
            if crate::game::layouts::DaEnChoropu::at(this as usize).unk_844().abs() <= next.abs() {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DaEnChoropu::at(this as usize).unk_848());
            }

            let target = crate::game::layouts::DaEnChoropu::at(this as usize).unk_848();
            if (target > 0.0 && crate::game::layouts::DBaseActor::at(this as usize).speed().x() <= target)
                || (target <= 0.0 && target <= crate::game::layouts::DBaseActor::at(this as usize).speed().x())
            {
                crate::game::layouts::DActor::at(this as usize).set_action_state(3);
                let frame = call1_ret_f32(W129_FN_801680C0, (this + 0x584) as u32);
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c4(frame);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c8((frame - read_f32(crate::platform::rel(W129_DAT_80B2C1B4))) / read_f32(crate::platform::rel(W129_DAT_80B2C1A0)));
            }
        }
        3 => {
            // 0x80A37BD8: follow the recorded clip frame to its end.
            let done = call3_f64_f64(
                W129_FN_8015F470,
                read_f32(crate::platform::rel(W129_DAT_80B2C1B4)) as f64,
                crate::game::layouts::DaEnChoropu::at(this as usize).unk_5c8() as f64,
                (this + 0x5C4) as u32,
            );
            call2_f64(
                W129_FN_801680E0,
                crate::game::layouts::DaEnChoropu::at(this as usize).unk_5c4() as f64,
                (this + 0x584) as u32,
            );
            if done != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(4);
            }
        }
        4 => {
            // 0x80A37C0C: re-probe the facing side; a change starts state 5.
            let old = crate::game::layouts::DActor::at(this as usize).facing();
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_86c(old);
            let side = call2(W129_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
            crate::game::layouts::DActor::at(this as usize).set_facing(side);
            crate::game::layouts::DActor::at(this as usize).set_action_state(if side == old { 6 } else { 5 });
        }
        5 => {
            // 0x80A37C4C: wait for the turn predicate, then settle.
            if call1(crate::platform::rel(W129_FN_80A36A50), this as u32) != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(6);
            }
        }
        6 => {
            // 0x80A37C68: hand the 0x80B70498 token to the class vtable.
            let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let _ = call2(
                platform::read_u32(vtable + 0xD4) as usize,
                this as u32,
                crate::platform::rel(W129_TOKEN_80B70498),
            );
        }
        _ => {}
    }
}

/// Choropu appear/escape step.
///
/// # Original
/// - Ghidra: `FUN_80a36c10` at `0x80A36C10` (608 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36c10_FUN_80a36c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` selects the appear (1) or escape (2) phase,
///   `+0x5C0` is the phase timer.
///
/// # Side effects
/// In the appear phase it spawns `Wm_en_choroappear`, and when the timer
/// expires `Wm_en_burst_m` + `Wm_en_choroescape`, queries the tile grid at
/// `0x80429DD0` and records the `0x21A` effect; the escape phase raises the
/// `0x80B70418` class state.
///
/// # Safety
/// The `+0x5E4` holder vtable and the three `main.dol` managers must be live.
///
/// # Confidence
/// medium - the control flow and every call argument are literal, but the two
/// tile helpers `0x80077810`/`0x800777B0` and the three globals are `main.dol`
/// data whose roles are inferred from the call shape.
pub unsafe fn fn_80a36c10(this: usize) {
    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            let immediate = platform::read_u32(this + 4) & 1 != 0;
            if immediate {
                // 0x80A36C58: already armed, straight to the escape phase.
                call1(W129_FN_8008C330, (this + 0x148) as u32);
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5bc(0);
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0(0);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                return;
            }

            let height = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W129_DAT_80B2C164));
            let mut effect_pos = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                height,
                read_f32(crate::platform::rel(W129_DAT_80B2C1AC)),
            ]);
            let vtable = crate::game::layouts::DaEnChoropu::at(this as usize).unk_5e4() as usize;
            let _ = w129_call_f32_6(
                platform::read_u32(vtable + 0xA0) as usize,
                height,
                (this + 0x5E4) as u32,
                crate::platform::rel(W129_STR_WM_EN_CHOROAPPEAR),
                0,
                effect_pos.as_mut_ptr() as u32,
                0,
                0,
            );

            let next = crate::game::layouts::DaEnChoropu::at(this as usize).unk_5c0().wrapping_sub(1);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0(next);
            if (next as i32) > 0 {
                return;
            }

            let mut burst_pos = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
                read_f32(crate::platform::rel(W129_DAT_80B2C1AC)),
            ]);
            call5(
                W129_FN_8016C890,
                crate::platform::rel(W129_STR_WM_EN_BURST_M),
                0,
                burst_pos.as_mut_ptr() as u32,
                0,
                0,
            );
            call5(
                W129_FN_8016C890,
                crate::platform::rel(W129_STR_WM_EN_CHOROESCAPE),
                0,
                burst_pos.as_mut_ptr() as u32,
                0,
                0,
            );

            let mut local = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(W129_FN_8006A4B0, local.as_mut_ptr() as u32, (this + 0xAC) as u32);
            call4(
                W129_FN_80197F00,
                platform::read_u32(W129_PTR_80429D5C),
                0x21A,
                local.as_ptr() as u32,
                0,
            );

            let x = (crate::game::layouts::DaEnChoropu::at(this as usize).unk_5cc() as i32) as u16;
            let z = (-crate::game::layouts::DaEnChoropu::at(this as usize).unk_5d0() as i32) as u16;
            let hit = call4(
                W129_FN_80077810,
                platform::read_u32(W129_PTR_80429DD0),
                x as u32,
                z as u32,
                platform::read_u8(W129_PTR_80429D28) as u32,
            );
            if (hit as i32) >= 0 {
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_858(crate::game::layouts::DBaseActor::at(this as usize).pos().x());
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_85c(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y());
                crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_860(0.0);
                call5(W129_FN_80064610, 0x15E, 0, (this + 0x858) as u32, 0, 0);
                call4(
                    W129_FN_800777B0,
                    platform::read_u32(W129_PTR_80429DD0),
                    x as u32,
                    z as u32,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                );
            }

            call1(W129_FN_8008C330, (this + 0x148) as u32);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5bc(0);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0(0);
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
        2 => {
            let next = crate::game::layouts::DaEnChoropu::at(this as usize).unk_5c0().wrapping_sub(1);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0(next);
            if (next as i32) > 0 {
                return;
            }
            let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let _ = call2(
                platform::read_u32(vtable + 0xD4) as usize,
                this as u32,
                crate::platform::rel(W129_TOKEN_80B70418),
            );
        }
        _ => {}
    }
}

/// Triggers the `Wm_en_landsmoke_s` effect and its `0x21B` sound cue.
///
/// # Original
/// - Ghidra: `FUN_80a37560` at `0x80A37560` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37560_FUN_80a37560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` the render holder, `+0x1EC` the body object,
///   `+0xAC..+0xB0` the effect position and `+0xE8`/`+0xEC` the two stopped
///   motion slots.
///
/// # Side effects
/// Runs the three base updates, gates on the body queries, spawns the effect at
/// a literal `z = 5500.0` with a `1.4` uniform scale, plays sound cue `0x21B`
/// and dispatches the `+0xD4` class slot with `0x80B70518`.
///
/// # Safety
/// The holder, the body object and the sound manager at `0x80429D5C` must be
/// live.
///
/// # Confidence
/// medium - all stores, constants and calls are literal; the holder/body roles
/// are shared with the sibling walk step.
pub unsafe fn fn_80a37560(this: usize) {
    w131_vt(this + 0x544, 0x1C);
    call1(W132_FN_8006CD90, this as u32);
    call1(W132_FN_8006CDE0, this as u32);
    call1(W132_FN_800955F0, this as u32);

    if call2(W132_FN_8006FA40, (this + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W132_DAT_80B2C160)));
    }

    if call1(W132_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        // observed: the effect z is the literal 5500.0, not `+0xB4`.
        let mut position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
            platform::read_u32(crate::platform::rel(W132_DAT_80B2C1AC)),
        ]);
        let scale_value = read_f32(crate::platform::rel(W132_DAT_80B2C1C4));
        let mut scale = crate::platform::GuestLocal::new( [
            scale_value.to_bits(),
            scale_value.to_bits(),
            scale_value.to_bits(),
        ]);

        call5(
            W132_FN_8016C890,
            crate::platform::rel(W132_STR_WM_EN_LANDSMOKE_S),
            0,
            position.as_mut_ptr() as u32,
            0,
            scale.as_mut_ptr() as u32,
        );

        let mut sound = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            W132_FN_8006A4B0,
            sound.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            W132_FN_80197F00,
            platform::read_u32(W132_PTR_80429D5C),
            539,
            sound.as_ptr() as u32,
            0,
        );

        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W132_DAT_80B2C160)));
        w130_state_call(this, crate::platform::rel(W132_TOKEN_80B70518));
    }
}

/// State 1 -> 2 transition of the walker, then the `walk` clip bind.
///
/// # Original
/// - Ghidra: `FUN_80a370d0` at `0x80A370D0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a370d0_FUN_80a370d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x544` the render holder, `+0x1EC` the body object,
///   `+0x360` the state word, `+0x5C0` the countdown, `+0x348` the side byte,
///   `+0x540` the model and `+0x584` the animation holder.
///
/// # Side effects
/// Decrements `+0x5C0` (store before the `bgt`), writes the side from
/// `0x80096240`, sets the state to `2`, and on state 2 dispatches the `+0xD4`
/// slot, binds the `walk` clip and applies the `0.0` blend and `0.8` rate.
///
/// # Safety
/// Both holders and the `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the decrement order, the side store and the clip calls are literal;
/// the state/countdown roles are inferred from the compared values.
pub unsafe fn fn_80a370d0(this: usize) {
    w131_vt(this + 0x544, 0x1C);
    call1(W132_FN_8006CDE0, this as u32);
    call1(W132_FN_800955F0, this as u32);

    if call1(W132_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W132_DAT_80B2C160)));
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            // 0x80A37140 `addi` + store before `cmpwi`/`bgt`.
            let left = crate::game::layouts::DaEnChoropu::at(this as usize).unk_5c0().wrapping_sub(1);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0(left);
            if (left as i32) < 1 {
                let side = (call2(
                    W132_FN_80096240,
                    this as u32,
                    (this + 0xAC) as u32,
                ) & 0xFF) as u8;
                crate::game::layouts::DActor::at(this as usize).set_facing(side);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
        2 => {
            if call1(crate::platform::rel(W132_FN_80A369B0), this as u32) != 0 {
                w130_state_call(this, crate::platform::rel(W132_TOKEN_80B70498));

                let mut clip = crate::platform::GuestLocal::new( call2(W132_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W132_STR_WALK)));
                call4(
                    W132_FN_801651F0,
                    (this + 0x584) as u32,
                    (this + 0x544) as u32,
                    ((clip.as_mut_ptr() as *mut u32)) as u32,
                    0,
                );
                call3_f64(
                    W132_FN_80169F80,
                    read_f32(crate::platform::rel(W132_DAT_80B2C160)) as f64,
                    (this + 0x544) as u32,
                    (this + 0x584) as u32,
                );
                call2_f64(
                    W132_FN_801680E0,
                    read_f32(crate::platform::rel(W132_DAT_80B2C1B4)) as f64,
                    (this + 0x584) as u32,
                );
            }
        }
        _ => {}
    }
}

/// Three-state `+0x360` machine that resets the `walk` clip when the ground
/// side byte changes.
///
/// # Original
/// - Ghidra: `FUN_80a37700` at `0x80A37700` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37700_FUN_80a37700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` is the state, `+0x348` the side byte, `+0x86C`
///   the previous side, `+0x1EC` the shared body object, `+0x544` the
///   animation holder.
///
/// # Side effects
/// Updates the animation holder and both base objects, clears `+0xEC` when the
/// body reports motion, and moves the state machine to `2`, `3` or dispatches
/// the `+0xD4` slot with `0x80B70498`.
///
/// # Safety
/// The `+0x544` holder's class vtable and the actor's own vtable must be live.
///
/// # Confidence
/// high - the dispatch chain, the side-byte write order and all three branches
/// are literal in the export.
pub unsafe fn fn_80a37700(this: usize) {
    w131_vt(this + 0x544, 0x1C);
    call1(W132_FN_8006CDE0, this as u32);
    call1(W132_FN_800955F0, this as u32);

    if call1(W132_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W132_DAT_80B2C160)));
    }

    // observed: the case order is a compare chain, not a jump table.
    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            let previous = crate::game::layouts::DActor::at(this as usize).facing();
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_86c(previous);
            let current = call2(W132_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
            crate::game::layouts::DActor::at(this as usize).set_facing(current);
            crate::game::layouts::DActor::at(this as usize).set_action_state(if current == previous { 3 } else { 2 });
        }
        2 => {
            if call1(crate::platform::rel(W133_FN_80A36A50), this as u32) != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(3);
            }
        }
        3 => w130_state_call(this, crate::platform::rel(W132_TOKEN_80B70498)),
        _ => {}
    }
}

/// Binds the `go_out_ed` clip, spawns `Wm_en_landsmoke_s` and starts the
/// landing countdown.
///
/// # Original
/// - Ghidra: `FUN_80a36fc0` at `0x80A36FC0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a36fc0_FUN_80a36fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`/`+0x544`/`+0x584` are the model, model record
///   and animation holder, `+0xAC..+0xB4` the position.
///
/// # Side effects
/// Attaches and starts the `go_out_ed` clip, emits the ground-smoke effect at
/// `z = 5500.0` with a uniform `1.7` scale, plays cue `539`, then writes
/// `+0x5C0 = 10` and `+0x360 = 1` (the countdown consumed by [`fn_80a37700`]).
///
/// # Safety
/// The three holders and the sound system must be live.
///
/// # Confidence
/// high - every string, literal, argument and the two tail stores are literal;
/// `fn_801651F0` receives `r6 = 1` here (its `run` sibling passes `0`).
pub unsafe fn fn_80a36fc0(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(W132_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W133_STR_GO_OUT_ED));

    call4(
        W132_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        W132_FN_80169F80,
        read_f32(crate::platform::rel(W132_DAT_80B2C160)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        W132_FN_801680E0,
        read_f32(crate::platform::rel(W133_DAT_80B2C158)) as f64,
        (this + 0x584) as u32,
    );

    let scale = read_f32(crate::platform::rel(W133_DAT_80B2C1B0));
    let mut scale_block = crate::platform::GuestLocal::new( [scale; 3]);
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    position[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    position[2] = read_f32(crate::platform::rel(W132_DAT_80B2C1AC));

    call5(
        W132_FN_8016C890,
        crate::platform::rel(W132_STR_WM_EN_LANDSMOKE_S),
        0,
        position.as_mut_ptr() as u32,
        0,
        scale_block.as_mut_ptr() as u32,
    );

    let mut sound = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(W132_FN_8006A4B0, sound.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(
        W132_FN_80197F00,
        platform::read_u32(W132_PTR_80429D5C),
        0x21B,
        sound.as_mut_ptr() as u32,
        0,
    );

    crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0(10);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Emits the `Wm_en_comattack` puff and the `0x21C` player sound at the actor.
///
/// # Original
/// - Ghidra: `FUN_80a37460` at `0x80A37460` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a37460_FUN_80a37460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the attacking actor; `+0x348` is the side byte, `+0xAC..+0xB4` the
///   position, `+0xD4` the height offset, `+0xE8`/`+0xEC` the clip phase pair,
///   `+0x584` the clip holder.
///
/// # Side effects
/// Writes `2.5` to `+0xEC`, applies `-0.9 * E8` to `+0xE8`, sets the clip rate
/// to `1.3`, then spawns the effect at `x +-3.0`, `y + D4 + 2.0`, `z = 5500.0`
/// and plays cue `0x21C` at the raw actor position.
///
/// # Safety
/// The actor and its clip holder must be live, and `0x80429D5C` must be a live
/// sound system.
///
/// # Confidence
/// high - both float updates, the `+-3.0` side select, the three position
/// components, the effect name and the cue are literal; the two `+0xD4`/`+0xB4`
/// additions were re-read from the raw words.
pub unsafe fn fn_80a37460(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W134_DAT_80B2C1CC)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W134_DAT_80B2C1C8)) * crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    let _ = call2_f64(
        W134_FN_801680E0,
        read_f32(crate::platform::rel(W134_DAT_80B2C1C0)) as f64,
        (this + 0x584) as u32,
    );

    // observed: `lbz` + `beq` picks `-3.0` on side 1 and `3.0` on side 0.
    let dx = if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
        read_f32(crate::platform::rel(W134_DAT_80B2C1D0))
    } else {
        read_f32(crate::platform::rel(W134_DAT_80B2C1D4))
    };
    let mut pos = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + dx,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y() + read_f32(crate::platform::rel(W134_DAT_80B2C1D8)),
        read_f32(crate::platform::rel(W134_DAT_80B2C1AC)),
    ]);
    let _ = call5(
        W134_FN_8016C890,
        crate::platform::rel(W134_STR_WM_EN_COM_ATTACK),
        0,
        pos.as_mut_ptr() as u32,
        0,
        0,
    );

    // observed: a separate three-float sound argument, not the effect position.
    let mut se_pos = crate::platform::GuestLocal::new( [0f32; 3]);
    let _ = call2(
        W134_FN_8006A4B0,
        se_pos.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    let _ = call4(
        W134_FN_80197F00,
        platform::read_u32(W134_PTR_80429D5C),
        0x21C,
        se_pos.as_mut_ptr() as u32,
        0,
    );
}

// --- 128d.4 `0x80A372A0` `brakesmoke` landing step ---------------------------

/// Advances the `brakesmoke` landing clip, its smoke burst and its fuse counter.
///
/// The `+0x548` holder and the three base steps run first, then
/// [`fn_80a38050`] emits the class effect. The `+0x584` clip frame advances by
/// `0.007` up to `1.3`. `0x80072BC0` decides whether the actor is still on the
/// ground: off the ground the `+0x879` burst latch clears; on the ground the
/// actor stops and, once per landing, spawns `Wm_en_landsmoke` with the `1.4`
/// tint, plays SE `0x21B` and sets the latch. `0x8006FA40` then either switches
/// to `0x80B704D8` or counts the `+0x5C0` fuse down and calls [`fn_80a36a70`]
/// when the reserve flag is set and the ground is still there.
///
/// # Original
/// - Ghidra: `FUN_80a372a0` at `0x80A372A0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a372a0_FUN_80a372a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `brakesmoke` actor; `+0x584` the clip holder, `+0x544` the
///   animation holder, `+0x1EC` the ground record, `+0x879` the burst latch,
///   `+0x878` the reserve flag, `+0x5C0` the fuse count, `+0xEC` the fall speed,
///   `+0x6C8` the fall ramp, `+0x6A0`/`+0x6BC..+0x6C4` the smoke transform.
///
/// # Side effects
/// Writes the clip frame, up to nine transform words and the fuse counter; emits
/// one effect and one SE, and may switch state.
///
/// # Safety
/// The two holders, the ground record and the class vtable must be live.
///
/// # Confidence
/// medium - the flow, the effect name and every offset are literal; the three
/// `+0x65C` seeds are BSS words that the constructor writes, so the port reads
/// them instead of stating a value.
pub unsafe fn fn_80a372a0(this: usize) {
    w141_vcall0((this + 0x544) as u32, 0x1C);
    call1(FN_8006CD90, this as u32);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    fn_80a38050(this);

    let clip = call1_ret_f32(W146_FN_801680C0, (this + 0x584) as u32);
    let mut frame = clip + read_f32(crate::platform::rel(W146_F32_80B2C1BC));
    let ceiling = read_f32(crate::platform::rel(W146_F32_80B2C1C0));
    if frame >= ceiling {
        frame = ceiling;
    }
    call2_f64(FN_801680E0, frame as f64, (this + 0x584) as u32);

    if call1(FN_80072BC0, (this + 0x1EC) as u32) == 0 {
        crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_879(0);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W146_F32_80B2C160)));
        if crate::game::layouts::DaEnChoropu::at(this as usize).unk_879() == 0 {
            let colour = read_f32(crate::platform::rel(W146_F32_80B2C1C4));
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
            position[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits();
            position[2] = read_f32(crate::platform::rel(W146_F32_80B2C1AC)).to_bits();
            let mut tint = crate::platform::GuestLocal::new( [0u32; 3]);
            write_f32(tint.as_mut_ptr() as usize, colour);
            write_f32(tint.as_mut_ptr() as usize + 4, colour);
            write_f32(tint.as_mut_ptr() as usize + 8, colour);
            call5(
                FN_8016C890,
                crate::platform::rel(W146_STR_80B3DDF8) as u32,
                0,
                position.as_ptr() as u32,
                0,
                tint.as_ptr() as u32,
            );
            let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
            call4(
                FN_80197F00,
                platform::read_u32(DAT_80429D5C),
                0x21B,
                point.as_ptr() as u32,
                0,
            );
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_879(1);
        }
    }

    if call2(FN_8006FA40, (this + 0x1EC) as u32, 0) == 0 {
        let left = (crate::game::layouts::DaEnChoropu::at(this as usize).unk_5c0() as i32) - 1;
        crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0((left) as u32);
        if left < 1 && crate::game::layouts::DaEnChoropu::at(this as usize).unk_878() == 0 {
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_878(1);
            crate::game::layouts::DaEnChoropu::at(this as usize).set_unk_5c0((0) as u32);
        }
        if crate::game::layouts::DaEnChoropu::at(this as usize).unk_878() != 0
            && call1(FN_80072BC0, (this + 0x1EC) as u32) != 0
        {
            fn_80a36a70(this);
        }
    } else {
        switch_state(this, crate::platform::rel(W146_STATE_80B704D8));
    }
}
