//! `daEnUnizoo_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Floors the `+0xB0` coordinate and refreshes the holders.
///
/// # Original
/// - Ghidra: `FUN_80b177e0` at `0x80B177E0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b177e0_FUN_80b177e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xB0` is the coordinate, `+0x610` the state word.
///
/// # Side effects
/// Replaces `+0xB0` with `0x80B173B0(+0xB0)`, writes the `0x80B69E34` constant
/// into `+0x610` and runs [`fn_80b16ee0`].
///
/// # Safety
/// The two holders that [`fn_80b16ee0`] touches must be live.
///
/// # Confidence
/// high - the single float round-trip and the two stores are literal.
pub unsafe fn fn_80b177e0(this: usize) {
    let floored = call1_f64_ret_f32(crate::platform::rel(W131_FN_80B173B0), crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(floored);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_610(read_f32(crate::platform::rel(W131_DAT_80B69E34)));
    call1(crate::platform::rel(W131_FN_80B16EE0), this as u32);
}

/// Floors the `+0xAC` coordinate and refreshes the holders.
///
/// # Original
/// - Ghidra: `FUN_80b17860` at `0x80B17860` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17860_FUN_80b17860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC` is the coordinate, `+0x610` the state word.
///
/// # Side effects
/// Replaces `+0xAC` with `0x80B173B0(+0xAC)`, writes the `0x80B69E34` constant
/// into `+0x610` and runs [`fn_80b16ee0`].
///
/// # Safety
/// The two holders that [`fn_80b16ee0`] touches must be live.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`fn_80b177e0`] with `+0xAC`.
pub unsafe fn fn_80b17860(this: usize) {
    let floored = call1_f64_ret_f32(crate::platform::rel(W131_FN_80B173B0), crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(floored);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_610(read_f32(crate::platform::rel(W131_DAT_80B69E34)));
    call1(crate::platform::rel(W131_FN_80B16EE0), this as u32);
}

/// Resets the motion fields of the bucket actor to fixed constants.
///
/// # Original
/// - Ghidra: `FUN_80b17cb0` at `0x80B17CB0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17cb0_FUN_80b17cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x102` the yaw, `+0xE8` the horizontal speed.
///
/// # Side effects
/// Saves the yaw, runs the untranslated base tick `0x800A16A0(this)`, damps
/// `+0xE8` by `0x80B32354`, restores the yaw and overwrites the six velocity
/// words `+0xEC..+0xFC` and `+0x114` with the `main.dol`/in-REL constants.
///
/// # Safety
/// The actor must be live and `0x800A16A0` must accept it as `r3`.
///
/// # Confidence
/// medium - every store is exact; `0x800A16A0` prints no arguments in the
/// export, so its `r3` is taken from the untouched incoming register.
pub unsafe fn fn_80b17cb0(this: usize) {
    let yaw = crate::game::layouts::DBaseActor::at(this as usize).angle().y();
    call1(W131_FN_800A16A0, this as u32);

    let factor = read_f32(crate::platform::rel(W131_DAT_80B32354));
    let speed = factor * crate::game::layouts::DBaseActor::at(this as usize).speed().x();
    let a = read_f32(crate::platform::rel(W131_DAT_80B322DC));
    let b = read_f32(W131_DAT_8042C1BC);
    let c = read_f32(W131_DAT_8042C1C0);
    let d = read_f32(W131_DAT_8042C1B8);

    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(b);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(a);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(a);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(c);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(a);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(d);
}

// --- 125p. `0x80B178B0` actor state initialiser ------------------------------

/// Re-seeds the ramp words and the three timers of the `0x80B1xxxx` actor.
///
/// `+0x114`/`+0x11C` and the `+0xE8..+0xFC` block are seeded from the shared
/// float block, the `+0x5C4` sub-object is clamped into `[63.0, 70.0]`, and
/// `0x8006D090` receives the zero record `0x80B3231C` for the `+0x1EC` holder.
/// The tail arms `+0x644 = 8`, `+0x648 = 0`, the `+0x66B` RNG byte, the two
/// `0x60`/`0x80`-biased angles at `+0x664`/`+0x666`, the `0xB4` timer `+0x658`
/// and clears `+0x61E`/`+0x620`.
///
/// # Original
/// - Ghidra: `FUN_80b178b0` at `0x80B178B0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b178b0_FUN_80b178b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5C4` the clamped sub-object, `+0x1EC` the holder
///   that receives the record.
///
/// # Side effects
/// Writes the whole seed block and four timer words; calls `0x80166EE0`,
/// `0x80166EF0`, `0x8006D090` and four `0x800B2EE0` draws.
///
/// # Safety
/// The `+0x5C4` sub-object and the `+0x1EC` holder must be live.
///
/// # Confidence
/// high - every store and both clamp bounds are literal; the two draws use the
/// same `0x800B2EE0(0x21)` shape as the neighbouring initialisers.
pub unsafe fn fn_80b178b0(this: usize) {
    let base = crate::platform::rel(W143_TABLE_80B32230);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_640(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(base + 0xF8));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(base + 0xAC));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(base + 0xAC));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(base + 0xAC));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(base + 0xAC));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(base + 0xAC));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(base + 0xFC));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(base + 0xAC));

    let value = w143_get_f32((this + 0x5C4) as u32);
    let low = read_f32(base + 0x100);
    let high = read_f32(base + 0x104);
    if value < low || value > high {
        w143_set_f32(low, (this + 0x5C4) as u32);
    }

    let _ = call5(
        FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        (base + 0xEC) as u32,
        0,
        0,
    );
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_644(8);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_648(0);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_66b(call1(FN_800B2EE0, 2) as u8);
    let first = call1(FN_800B2EE0, 0x21) as i32 as i16;
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_664(first.wrapping_add(0x60) as u16);
    let second = call1(FN_800B2EE0, 0x21) as i32 as i16;
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_666(second.wrapping_add(0x80) as u16);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_658(0xB4);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_61e(0);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_620(0);
}

// --- 128c.2 `0x80B179D0` `daEnUnizoo_c` yaw select and scale decay ----------

/// Runs the `daEnUnizoo_c` band handler: scale decay, clip seek and four-way yaw.
///
/// The `+0x644` counter defers the whole body while it is non-zero. Once it
/// reaches zero the body asks `0x80B174F0` for a result; a zero result decays the
/// `+0xDC` scale by `0.125` toward `1.0` and copies it into `+0xE0`/`+0xE4`. The
/// clip window `66.0..70.0` is enforced through the `+0x5C4` holder's `+0x14`
/// slot. With ground contact, `0x80070760` picks a band `1..4` that selects one
/// of the four yaw speeds `0.39/0.78/1.17/1.56` and one of the immediates
/// `0x120/0x140/0x160/0x180`; `0x800707E0` decides the sign. Otherwise the saved
/// step is flushed once and the yaw speed resets to zero.
///
/// # Original
/// - Ghidra: `FUN_80b179d0` at `0x80B179D0` (736 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b179d0_FUN_80b179d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnUnizoo_c` actor; `+0x644` defer counter, `+0x640` band
///   latch, `+0x648` angle-step latch, `+0x65C` saved direction, `+0x61C` angle
///   step, `+0xF4` signed yaw speed, `+0x100`/`+0x102` live facing angles,
///   `+0x664`/`+0x666` idle drift, `+0xDC`/`+0xE0`/`+0xE4` scale, `+0x11C` turn
///   rate.
///
/// # Side effects
/// Writes the scale triple, both facing angles and six bookkeeping words; may
/// seek the clip and call `0x80B17670`.
///
/// # Safety
/// The `+0x5C4` clip holder and its vtable must be constructed.
///
/// # Confidence
/// high - every branch, band value and immediate is literal; a band outside
/// `1..4` is left at the zero default, which the original leaves undefined.
pub unsafe fn fn_80b179d0(this: usize) {
    if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_644() as i32) != 0 {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_644(((crate::game::layouts::DaEnUnizoo::at(this as usize).unk_644() as i32) - 1) as u32);
    }
    if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_644() as i32) != 0 {
        fn_80b174f0(this);
        return;
    }

    if fn_80b174f0(this) == 0 {
        let floor = read_f32(crate::platform::rel(W146_F32_80B322B4));
        if crate::game::layouts::DBaseActor::at(this as usize).scale().x() != floor {
            let raw = crate::game::layouts::DBaseActor::at(this as usize).scale().x() - read_f32(crate::platform::rel(W146_F32_80B32310));
            let scale = if raw <= floor { floor } else { raw };
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(scale);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(scale);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(scale);
        }
    }

    let frame = w146_call2_ret_f32(W146_FN_80166EE0, (this + 0x5C4) as u32, 0);
    if frame < read_f32(crate::platform::rel(W146_F32_80B32338)) || frame > read_f32(crate::platform::rel(W146_F32_80B32334)) {
        w141_vcall0((this + 0x5C4) as u32, 0x14);
    }

    call1(FN_8006CD90, this as u32);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    if call1(FN_80096E60, this as u32) & 1 != 0 {
        let band = call1(FN_80070760, (this + 0x1EC) as u32);
        let up = call1(FN_800707E0, (this + 0x1EC) as u32);
        if band == 0 {
            if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_648() as i32) != 0 {
                let step = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_61c();
                let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16;
                if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_65c() == 0 {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_sub(step)) as i16);
                } else {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_add(step)) as i16);
                }
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_648((0) as u32);
            }
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W146_F32_80B32350)));
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(W146_F32_80B322DC)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W146_F32_80B3233C)));
            // unknown: `0x80070760` is documented as returning 0..4; a value
            // outside that range leaves these two words undefined in the
            // original frame, so the port starts them at zero.
            let mut speed = 0.0f32;
            let mut step = 0u16;
            if band == 1 {
                speed = read_f32(crate::platform::rel(W146_F32_80B32340));
                step = 0x120;
            } else if band == 2 {
                speed = read_f32(crate::platform::rel(W146_F32_80B32344));
                step = 0x140;
            } else if band == 3 {
                speed = read_f32(crate::platform::rel(W146_F32_80B32348));
                step = 0x160;
            } else if band == 4 {
                speed = read_f32(crate::platform::rel(W146_F32_80B3234C));
                step = 0x180;
            }
            if up != 0 {
                speed = -speed;
            }
            if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_640() as i32) == 0 {
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_648((1) as u32);
                crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed);
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_61c(step);
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_65c(up as i32);
            } else {
                if crate::game::layouts::DBaseActor::at(this as usize).speed_target().x().abs() < speed.abs() {
                    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed);
                    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_61c(step);
                    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_65c(up as i32);
                }
                let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16;
                let saved = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_61c();
                if up == 0 {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_sub(saved)) as i16);
                } else {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_add(saved)) as i16);
                }
            }
        }
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_640((1) as u32);
    }

    if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_648() as i32) == 0 {
        if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_640() as i32) == 0 {
            let yaw = crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16;
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((yaw.wrapping_add(crate::game::layouts::DaEnUnizoo::at(this as usize).unk_664())) as i16);
            let pitch = crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16;
            let drift = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_666();
            if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_66b() == 0 {
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((pitch.wrapping_sub(drift)) as i16);
            } else {
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((pitch.wrapping_add(drift)) as i16);
            }
        } else {
            fn_80b17670(this);
        }
    }
}
