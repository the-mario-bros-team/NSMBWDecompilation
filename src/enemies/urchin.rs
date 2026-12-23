//! `daEnUnizoo_c`: 29 functions.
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
pub unsafe fn da_en_unizoo_execute_state_udmove(this: usize) {
    // observed 0x80B177F0..0x80B177F8: r3 is still `this`.
    let floored = crate::platform::guest_fn!(crate::platform::rel(W131_FN_80B173B0), fn(u32, f64) -> f32)(
        this as u32,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64,
    );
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
/// high - byte-for-byte the same shape as [`da_en_unizoo_execute_state_udmove`] with `+0xAC`.
pub unsafe fn da_en_unizoo_execute_state_lrmove(this: usize) {
    // observed: r3 is still `this`, as in [`da_en_unizoo_execute_state_udmove`].
    let floored = crate::platform::guest_fn!(crate::platform::rel(W131_FN_80B173B0), fn(u32, f64) -> f32)(
        this as u32,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
    );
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
pub unsafe fn da_en_unizoo_initialize_state_die_fall(this: usize) {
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
pub unsafe fn da_en_unizoo_initialize_state_ice_break_fall(this: usize) {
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
pub unsafe fn da_en_unizoo_execute_state_ice_break_fall(this: usize) {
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
            platform::in_frame(crate::platform::rel(0x80B1_7670u32), || fn_80b17670(this));
        }
    }
}


// ---------------------------------------------------------------------------
// 38a. Duplicate callback/helper pair (`0x80B18580..0x80B18910`)
// ---------------------------------------------------------------------------
//
// Byte-for-byte the same shapes as the wave-47 `iron_ball` helpers: the two
// constant producers return the same two data pointers (`0x80357BF4` and
// `0x80358004`, in swapped order here), and the five unrolled `+0x30` probes
// are the compiler's expansion of [`fn_80b18740`]'s loop.

/// Registration/dispose callback of the block's first constant pair.
///
/// The shape is the module-wide callback pair: a non-null state object is
/// cleared through `0x8015F800`, and a positive `mode` additionally runs the
/// extra dispose call `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80b18580` at `0x80B18580` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18580_FUN_80b18580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard, the two calls and the return are literal in the export.
pub unsafe fn fn_80b18580(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second copy of the registration/dispose callback [`fn_80b18580`].
///
/// # Original
/// - Ghidra: `FUN_80b185e0` at `0x80B185E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b185e0_FUN_80b185e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the export is the same sequence as [`fn_80b18580`].
pub unsafe fn fn_80b185e0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Constant producer: returns the fixed data pointer `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80b18640` at `0x80B18640` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18640_FUN_80b18640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80b18640() -> u32 {
    0x8035_8004
}

/// Constant producer: returns the fixed data pointer `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80b18650` at `0x80B18650` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18650_FUN_80b18650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80b18650() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready", and returns the parent of the first ready child.
///
/// The export unrolls five checks and then recurses on the next link; that is
/// the compiler's form of the plain loop below.
///
/// # Original
/// - Ghidra: `FUN_80b18740` at `0x80B18740` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18740_FUN_80b18740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80b18740(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this object's name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// The engine stores names as `Class::StateID_<Name>`; comparing the tail
/// after the final colon makes the predicate independent of the class prefix.
///
/// # Original
/// - Ghidra: `FUN_80b18820` at `0x80B18820` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18820_FUN_80b18820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `name_object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `other` - candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export does not
/// check the `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established
/// `strrchr`/`strcmp`, but the `+0x20` name accessor is inferred from the
/// call shape.
pub unsafe fn fn_80b18820(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(FN_802E1C40, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

/// Deleting-destructor forwarder; the first of the block's two 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80b188e0` at `0x80B188E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b188e0_FUN_80b188e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b188e0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80b188e0`].
///
/// # Original
/// - Ghidra: `FUN_80b18910` at `0x80B18910` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18910_FUN_80b18910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b18910(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Clamped angle step towards a target: moves `*out` by `step` while the target
/// is on the expected side, and clamps the result to `0..limit`.
///
/// # Original
/// - Ghidra: `FUN_80b175b0` at `0x80B175B0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b175b0_FUN_80b175b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - receiver, forwarded but unused by the body.
/// - `direction` - when zero, the target moves towards the high side; any other
///   value mirrors the test.
/// - `threshold` - dead band around the target.
/// - `limit` - exclusive upper limit of the accumulator.
/// - `step` - signed increment.
/// - `value` - current value of the other axis.
/// - `out` - pointer to the `i16` accumulator.
///
/// # Side effects
/// Writes `*out`.
///
/// # Safety
/// `out` must point to a writable `i16`.
///
/// # Confidence
/// high - every branch and both clamps are literal; only the role of
/// `direction` is inferred from its two call sites.
pub unsafe fn fn_80b175b0(
    this: usize,
    direction: i32,
    threshold: i32,
    limit: i32,
    step: i16,
    value: i32,
    out: usize,
) {
    let _ = this;
    let mut step = step;
    let mut towards_low = false;
    if direction == 0 {
        if threshold <= value {
            towards_low = true;
        }
    } else if value <= -threshold {
        towards_low = true;
    }
    if towards_low {
        step = (platform::read_u16(out) as i16).wrapping_sub(step);
        if step < 1 {
            step = 0;
        }
    } else {
        step = (platform::read_u16(out) as i16).wrapping_add(step);
        if limit <= step as i32 {
            step = limit as i16;
        }
    }
    platform::write_u16(out, step as u16);
}

/// Mirrors an angle accumulator and flips a direction byte when the step is
/// zero.
///
/// # Original
/// - Ghidra: `FUN_80b17620` at `0x80B17620` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17620_FUN_80b17620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - receiver, forwarded but unused by the body.
/// - `delta` - signed increment applied to `*angle`.
/// - `toggle` - byte that selects the direction and is flipped on a zero step.
/// - `angle` - pointer to the `i16` accumulator.
///
/// # Side effects
/// Writes `*angle` and `*toggle`.
///
/// # Safety
/// Both pointers must be writable.
///
/// # Confidence
/// high - the two branches and the zero-step flips are literal.
pub unsafe fn fn_80b17620(this: usize, delta: i32, toggle: usize, angle: usize) {
    let _ = this;
    let mut direction = platform::read_u8(toggle);
    if direction == 0 {
        platform::write_u16(
            angle,
            (platform::read_u16(angle) as i16).wrapping_add(delta as i16) as u16,
        );
        if delta == 0 {
            direction = 1;
        }
    } else {
        platform::write_u16(
            angle,
            (platform::read_u16(angle) as i16).wrapping_sub(delta as i16) as u16,
        );
        if delta == 0 {
            direction = 0;
        }
    }
    platform::write_u8(toggle, direction);
}

/// Steps the two facing angles of the head actor.
///
/// Each axis copies the live angle into `+0x61E`/`+0x620` one frame after its
/// timer expires, then runs [`fn_80b175b0`] and [`fn_80b17620`] with the
/// per-axis toggle at `+0x669`/`+0x66A`.
///
/// # Original
/// - Ghidra: `FUN_80b17670` at `0x80B17670` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17670_FUN_80b17670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x658` is its countdown, `+0x100`/`+0x102` its
///   two angles.
///
/// # Side effects
/// Writes the countdown, the two saved angles, both step accumulators and the
/// two live angles.
///
/// # Safety
/// `actor` must be a live actor with its angle block constructed.
///
/// # Confidence
/// medium - the arithmetic is literal; the semantic names of the two axes and
/// of the four limit words are inferred from the layout.
pub unsafe fn fn_80b17670(actor: usize) {
    if (crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_658() as i32) != 0 {
        crate::game::layouts::DaEnUnizoo::at(actor as usize).set_unk_658(((crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_658() as i32) - 1) as u32);
    }
    if (crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_658() as i32) == 1 {
        crate::game::layouts::DaEnUnizoo::at(actor as usize).set_unk_61e(crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16);
        crate::game::layouts::DaEnUnizoo::at(actor as usize).set_unk_620(crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16);
    }

    let mut value = crate::platform::GuestLocal::new( [0u16; 8]);
    value[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16;
    fn_80b175b0(
        actor,
        crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_669() as i32,
        (crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_61e() as i16 + 0x800) as i32,
        platform::read_u16(crate::platform::rel(EN113_DAT_80B69E64)) as i16 as i32,
        platform::read_u16(crate::platform::rel(EN113_DAT_80B69E66)) as i16,
        value[0] as i16 as i32,
        actor + 0x660,
    );
    fn_80b17620(
        actor,
        crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_660() as i16 as i32,
        actor + 0x669,
        value.as_mut_ptr() as usize,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((value[0]) as i16);

    value[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16;
    fn_80b175b0(
        actor,
        crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_66a() as i32,
        (crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_620() as i16 + 0x200) as i32,
        platform::read_u16(crate::platform::rel(EN113_DAT_80B69E68)) as i16 as i32,
        platform::read_u16(crate::platform::rel(EN113_DAT_80B69E6A)) as i16,
        value[0] as i16 as i32,
        actor + 0x662,
    );
    fn_80b17620(
        actor,
        crate::game::layouts::DaEnUnizoo::at(actor as usize).unk_662() as i16 as i32,
        actor + 0x66A,
        value.as_mut_ptr() as usize,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((value[0]) as i16);
}

/// Returns `1` after refreshing the `+0x54C` holder's slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80b16580` at `0x80B16580` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16580_FUN_80b16580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x54C` is the holder whose vtable is read.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls the holder's slot `+0x14` with `r3 = this + 0x54C` (`lwzu`).
///
/// # Safety
/// `+0x54C` must be a live holder.
///
/// # Confidence
/// high - the `lwzu`/`bctrl` sequence and the literal return are exact.
pub unsafe fn fn_80b16580(this: usize) -> u32 {
    w131_vt(this + 0x54C, 0x14);
    1
}

/// Refreshes the two holders of the bucket actor when its gate word is zero.
///
/// # Original
/// - Ghidra: `FUN_80b16ee0` at `0x80B16EE0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16ee0_FUN_80b16ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x628` is the gate word, `+0x5C4` and `+0x54C` the
///   two holders.
///
/// # Side effects
/// Calls `+0x5C4` slot `+0x14` with `r3 = this + 0x5C4` when `+0x628 == 0`, then
/// always calls `+0x54C` slot `+0x1C` with `r3 = this + 0x54C`.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// high - both `lwzu`/`lwz` receiver adjustments and the gate are literal.
pub unsafe fn fn_80b16ee0(this: usize) {
    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 0 {
        w131_vt(this + 0x5C4, 0x14);
    }
    w131_vt(this + 0x54C, 0x1C);
}

/// Arms the four-field reaction state when the controller is present.
///
/// # Original
/// - Ghidra: `FUN_80b17340` at `0x80B17340` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b17340_FUN_80b17340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x64C`/`+0x650`/`+0x654` are the three state words
///   and `+0x668` the flag byte.
///
/// # Side effects
/// When `0x800665A0(*(0x80429D40))` returns non-zero and `+0x64C` is still
/// zero, writes `+0x64C = 1`, `+0x650 = 1`, `+0x668 = 0` and `+0x654 = 2`.
///
/// # Safety
/// The controller pointer at `0x80429D40` must be live.
///
/// # Confidence
/// high - the guard and all four stores are literal.
pub unsafe fn fn_80b17340(this: usize) {
    let controller = call1(
        W131_FN_800665A0,
        platform::read_u32(W131_PTR_80429D40),
    );
    if controller != 0 && crate::game::layouts::DaEnUnizoo::at(this as usize).unk_64c() == 0 {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_64c(1);
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_650(1);
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_668(0);
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_654(2);
    }
}

/// Constructor of the first `0x670`-byte bucket actor.
///
/// # Original
/// - Ghidra: `FUN_80b15de0` at `0x80B15DE0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15de0_FUN_80b15de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - None; the allocator is called with the fixed size `0x670`.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Installs the `0x80B6A168` class vtable and the `0x80B6A3E8` `+0x524`
/// sub-object vtable, initialises the `+0x52C` holder, the `+0x54C` list and the
/// `+0x58C` animation holder, installs the two `+0x5C4` slot vtables and
/// initialises `+0x5D0`, then zeroes `+0x548` and `+0x5EC`.
///
/// # Safety
/// The allocator, `0x80094E80` and the four sub-object initialisers must be
/// available.
///
/// # Confidence
/// high - every vtable word and field is literal; `0x80094E80` takes `r3 =
/// actor` (set once by the allocator's return).
pub unsafe fn da_en_unizoo_c_class_init() -> usize {
    let actor = call1(W131_FN_801628C0, 0x670) as usize;
    if actor == 0 {
        return 0;
    }
    call1(W131_FN_80094E80, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(W131_VT_80B6A168));
    platform::write_u32(actor + 0x524, crate::platform::rel(W131_VT_80B6A3E8));
    platform::write_u32(actor + 0x528, actor as u32);
    call1(W131_FN_80069020, (actor + 0x52C) as u32);
    platform::write_u32(actor + 0x548, 0);
    call1(W131_FN_80169CD0, (actor + 0x54C) as u32);
    call1(W131_FN_80168D10, (actor + 0x58C) as u32);
    platform::write_u32(actor + 0x58C, crate::platform::rel(W131_VT_80B330E0));
    platform::write_u32(actor + 0x5C4, W131_VT_803295D8);
    platform::write_u32(actor + 0x5C8, 0);
    platform::write_u32(actor + 0x5CC, 0);
    call1(W131_FN_8016A5E0, (actor + 0x5D0) as u32);
    platform::write_u32(actor + 0x5C4, W131_VT_80329548);
    platform::write_u32(actor + 0x5EC, 0);
    actor
}

// --- 125n. `0x80B174F0` five-step vertical ramp ------------------------------

/// Ramps `+0xDC` between `1.5` and `2.0` in `0.25` steps and mirrors it.
///
/// The body returns `0` immediately when the `+0x638` gate is clear. Otherwise
/// the parity of `+0x63C` selects the rising (`+` `0.25`, clamp at `2.0`) or
/// falling (`-` `0.25`, clamp at `1.5`) half; the clamped value is copied to
/// `+0xE0`/`+0xE4`. Once `+0x63C` exceeds `5` the gate is cleared and the body
/// returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80b174f0` at `0x80B174F0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b174f0_FUN_80b174f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x638` the ramp gate, `+0x63C` the step counter and
///   `+0xDC` the ramped value.
///
/// # Returns
/// `1` while the ramp continues, `0` when the gate is clear or the counter
/// passes `5`.
///
/// # Side effects
/// Writes `+0xDC`, `+0xE0`, `+0xE4`, `+0x63C` and (on retirement) `+0x638`.
///
/// # Safety
/// None beyond `this`: the body only touches its own words and the shared
/// float block.
///
/// # Confidence
/// high - the two clamps, the parity test, the `6` comparison and all four
/// constants (`0.25`, `1.5`, `2.0`, `+0x638`) are literal.
pub unsafe fn fn_80b174f0(this: usize) -> u32 {
    let base = crate::platform::rel(W143_TABLE_80B32230);
    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_638() == 0 {
        return 0;
    }

    let step = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_63c();
    if step & 1 == 0 {
        let next = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + read_f32(base + 0xB0);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(next);
        if next >= read_f32(base + 0xE8) {
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(read_f32(base + 0xE8));
            crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_63c(step.wrapping_add(1));
        }
    } else {
        let next = crate::game::layouts::DBaseActor::at(this as usize).scale().x() - read_f32(base + 0xB0);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(next);
        if next <= read_f32(base + 0xD8) {
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(read_f32(base + 0xD8));
            crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_63c(step.wrapping_add(1));
        }
    }

    let value = crate::game::layouts::DBaseActor::at(this as usize).scale().x();
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(value);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(value);
    // observed: `cmpwi r0,6` / `blt` (signed).
    if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_63c() as i32) > 5 {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_638(0);
        return 0;
    }
    1
}

// --- 125q. `0x80B173B0` side-clamped vertical ramp ---------------------------

/// Clamps and steps a vertical value against the `+0x604`/`+0x608` band.
///
/// The value supplies its own step: below or at `+0x60C` it moves toward
/// `+0x608`, above it toward `+0x604`, scaled by `0.0625` and biased by
/// `0.125`, with the magnitude capped at `0.5`. The step is negated on side 0.
/// Crossing the top resets `+0x348` to 0 and, in mode 1, runs a ground probe
/// `10.0` below the actor and a stage effect at the probed height; crossing the
/// bottom sets `+0x348` to 1.
///
/// # Original
/// - Ghidra: `FUN_80b173b0` at `0x80B173B0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b173b0_FUN_80b173b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x604`/`+0x608` the band, `+0x60C` the direction
///   split, `+0x348` the side byte and `+0x628` the mode.
/// - `value`: the incoming `f1` (`r3` holds `this`; Ghidra swaps the two).
///
/// # Returns
/// The stepped value, `f1`.
///
/// # Side effects
/// Writes `+0x348`; in mode 1 it may run `0x80075270` and `0x80078410`.
///
/// # Safety
/// The scene manager `0x80429DD0` and the ground probe must be valid whenever
/// the top clamp fires in mode 1.
///
/// # Confidence
/// high - the band arithmetic, the `0.0625`/`0.125`/`0.5` constants and both
/// clamps are literal; the double-precision staging in the export only widens
/// the intermediate values.
pub unsafe fn fn_80b173b0(this: usize, value: f32) -> f32 {
    let base = crate::platform::rel(W143_TABLE_80B32230);
    let at_or_below = value <= crate::game::layouts::DaEnUnizoo::at(this as usize).unk_60c();
    let mut step = if at_or_below {
        value - crate::game::layouts::DaEnUnizoo::at(this as usize).unk_604()
    } else {
        crate::game::layouts::DaEnUnizoo::at(this as usize).unk_608() - value
    };
    step = step * read_f32(base + 0xDC) + read_f32(base + 0xE0);
    if step >= read_f32(base + 0x9C) {
        step = read_f32(base + 0x9C);
    }
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        step = -step;
    }
    let mut out = value + step;

    if at_or_below {
        let bottom = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_604();
        if out <= bottom {
            crate::game::layouts::DActor::at(this as usize).set_facing(1);
            out = bottom;
        }
    } else {
        let top = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_608();
        if out >= top {
            out = top;
            crate::game::layouts::DActor::at(this as usize).set_facing(0);
            if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1 {
                let mut probe = crate::platform::GuestLocal::<f32>::new( 0.0f32);
                let _ = w143_ground_probe(
                    crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(base + 0xE4),
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                    (probe.as_mut_ptr() as *mut f32) as u32,
                );
                w143_stage_effect(
                    crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                    *probe,
                    platform::read_u32(DAT_80429DD0),
                    4,
                );
            }
        }
    }

    out
}

// --- 125r. `0x80B171B0` timer, effect and hover step -------------------------

/// Runs the actor's two countdowns, the periodic stage effect and hover ramp.
///
/// [`fn_80b17340`] runs first. The `+0x624` counter reloads to `0x40` and emits
/// a stage effect (`kind` 1, or 3 in mode 1, count 1). The `+0x64C`/`+0x654`
/// pair counts down and emits a second effect with count 10, clearing both
/// words at the last frame. When `+0x650` is set in mode 1, `+0x614` ramps
/// toward `1.5` in `0.05` steps and back to `1.0`, flipping `+0x668`.
///
/// # Original
/// - Ghidra: `FUN_80b171b0` at `0x80B171B0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b171b0_FUN_80b171b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x624` the effect timer, `+0x64C`/`+0x654` the second
///   timer pair, `+0x650`/`+0x668` the hover gate and its flip, `+0x628` the
///   mode, `+0x5F8`/`+0x5FC` the effect position.
///
/// # Side effects
/// Writes the four timer/flip words and `+0x614`; runs [`fn_80b17340`] and up to
/// two `0x80078470` stage effects.
///
/// # Safety
/// The scene manager `0x80429DD0` and the actor must be live.
///
/// # Confidence
/// medium - both timer machines, the `0x40` reload and the `0.05`/`1.5`/`1.0`
/// ramp are literal; `0x80078470` is an unnamed stage helper, so its effect
/// role is inferred from the same call shape in the neighbouring bodies.
pub unsafe fn fn_80b171b0(this: usize) {
    platform::in_frame(crate::platform::rel(0x80B1_7340u32), || fn_80b17340(this));

    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_624() != 0 {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_624(crate::game::layouts::DaEnUnizoo::at(this as usize).unk_624().wrapping_sub(1));
    }
    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_624() == 0 {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_624(0x40);
        let kind = if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1 {
            3
        } else {
            1
        };
        let _ = call5_f64x2(
            FN_80078470,
            crate::game::layouts::DaEnUnizoo::at(this as usize).unk_5f8() as f64,
            crate::game::layouts::DaEnUnizoo::at(this as usize).unk_5fc() as f64,
            platform::read_u32(DAT_80429DD0),
            kind,
            1,
        );
    }

    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_64c() != 0 {
        if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_654() != 0 {
            crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_654(crate::game::layouts::DaEnUnizoo::at(this as usize).unk_654().wrapping_sub(1));
        }
        if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_654() != 0 {
            let kind = if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1 {
                3
            } else {
                1
            };
            let _ = call5_f64x2(
                FN_80078470,
                crate::game::layouts::DaEnUnizoo::at(this as usize).unk_5f8() as f64,
                crate::game::layouts::DaEnUnizoo::at(this as usize).unk_5fc() as f64,
                platform::read_u32(DAT_80429DD0),
                kind,
                10,
            );
            if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_654() == 1 {
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_64c(0);
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_654(0);
            }
        }
    }

    let base = crate::platform::rel(W143_TABLE_80B32230);
    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_650() != 0 && crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1 {
        if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_668() == 0 {
            let next = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_614() + read_f32(base + 0xD4);
            crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_614(next);
            if next >= read_f32(base + 0xD8) {
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_614(read_f32(base + 0xD8));
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_668(1);
            }
        } else {
            let next = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_614() - read_f32(base + 0xD4);
            crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_614(next);
            if next <= read_f32(base + 0x84) {
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_614(read_f32(base + 0x84));
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_650(0);
                crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_668(0);
            }
        }
    }
}

// --- 128c.5 `0x80B162C0` Unizo move handler ---------------------------------

/// Advances the Unizo move state: clip blend, speed scale and two step helpers.
///
/// The `+0x634` counter defers the state machine. `+0x628 == 0` sets both the
/// `+0x58C` blend and the `+0x5C4` holder through `0x801680E0`/`0x80166F10`;
/// every other mode only sets `+0x58C`. The `+0x394` machine is stepped through
/// its `+0x10` slot, and the three state descriptors
/// `0x80B78EB8`/`0x80B78EF8`/`0x80B78F38` gate `0x80B16F40` and `0x80B171B0`.
/// Mode `1` multiplies both `+0x170` and `+0x16C` by `3.0`.
///
/// # Original
/// - Ghidra: `FUN_80b162c0` at `0x80B162C0` (704 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b162c0_FUN_80b162c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Unizo actor; `+0x394` the state machine, `+0x58C` the blend
///   holder, `+0x5C4` the animation holder, `+0x610` the base speed,
///   `+0xDC`/`+0xE0` the scale pair, `+0x628` the mode word, `+0x634` the defer
///   counter, `+0x16C`/`+0x170` the two output speeds.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Two animation calls, one state-machine step and the two step helpers.
///
/// # Safety
/// The `+0x394` machine, both holders and their vtables must be constructed.
///
/// # Confidence
/// high - the export recovers the whole body; the three descriptor probes and
/// both `3.0` products are literal.
pub unsafe fn fn_80b162c0(this: usize) -> u32 {
    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_634() != 0 {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_634(crate::game::layouts::DaEnUnizoo::at(this as usize).unk_634() - 1);
    }

    if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() as i32) == 0 {
        call2_f64(
            FN_801680E0,
            read_f32(crate::platform::rel(W146_F32_80B69E44)) as f64,
            (this + 0x58C) as u32,
        );
        call3_f64(
            FN_80166F10,
            read_f32(crate::platform::rel(W146_F32_80B69E44)) as f64,
            (this + 0x5C4) as u32,
            0,
        );
    } else {
        call2_f64(
            FN_801680E0,
            read_f32(crate::platform::rel(W146_F32_80B69E48)) as f64,
            (this + 0x58C) as u32,
        );
    }

    w141_vcall0((this + 0x394) as u32, 0x10);

    let first = w146_state_is(this, crate::platform::rel(W146_STATE_80B78EB8)) != 0
        || w146_state_is(this, crate::platform::rel(W146_STATE_80B78EF8)) != 0;
    if first || w146_state_is(this, crate::platform::rel(W146_STATE_80B78F38)) != 0 {
        call1(crate::platform::rel(W146_FN_80B16F40), this as u32);
    }

    let scale = read_f32(crate::platform::rel(W146_F32_80B322C8));
    let base = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_610();
    if (crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() as i32) == 1 {
        // observed: `base * +0xE0` first, then `scale *`.
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(scale * (base * crate::game::layouts::DBaseActor::at(this as usize).scale().y()));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(scale * (base * crate::game::layouts::DBaseActor::at(this as usize).scale().x()));
    } else {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(base * crate::game::layouts::DBaseActor::at(this as usize).scale().y());
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(base * crate::game::layouts::DBaseActor::at(this as usize).scale().x());
    }

    call1(crate::platform::rel(W146_FN_80B16BA0), this as u32);

    if w146_state_is(this, crate::platform::rel(W146_STATE_80B78EB8)) != 0
        || w146_state_is(this, crate::platform::rel(W146_STATE_80B78EF8)) != 0
        || w146_state_is(this, crate::platform::rel(W146_STATE_80B78F38)) != 0
    {
        platform::in_frame(crate::platform::rel(0x80B1_71B0u32), || fn_80b171b0(this));
    }

    call2(FN_80064F50, this as u32, 0);
    1
}

// --- 129b.7 `0x80B16060` `0x11D`-variant initialiser ------------------------

/// Initialises the `0x80B1....` actor's "big" variant.
///
/// `+0x628` is set from `*(u16 *)(this+8) == 0x11D`. The `+4` descriptor maps
/// to `side = (w >> 8) & 0xF`, `variant = (w >> 4) & 0xF` and
/// `slot = w & 0xF`. The body calls the base initialiser `0x80B16CE0`, copies
/// the colour triple, sets the `16.0 * variant` collision span around the
/// chosen axis, builds the `+0x148` render block, applies the
/// `80.0 + main.dol bias` scale and enters one of three states.
///
/// # Original
/// - Ghidra: `FUN_80b16060` at `0x80B16060` (608 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16060_FUN_80b16060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+8` variant word, `+4` descriptor, `+0x618` slot,
///   `+0x148` render block.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the variant flag, side/slot fields, colour triple, span and render
/// scale, and switches state through `+0xD4`.
///
/// # Safety
/// `this` must be the allocated actor and `0x80B16CE0` callable.
///
/// # Confidence
/// high - every store and call is literal. The raw stream resolves the three
/// state descriptors to `0x80B78EB8/0x80B78EF8/0x80B78F38` (the specification
/// page prints `0x80B68Exx`; the `lis 0x80B7` + `addi -0x7158` pair at
/// `0x80B1607C/0x80B16098` wins).
pub unsafe fn fn_80b16060(this: usize) -> u32 {
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_628(0);
    if platform::read_u16(this + 8) == 0x11D {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_628(1);
    }

    let word = platform::read_u32(this + 4);
    crate::game::layouts::DActor::at(this as usize).set_facing(((word >> 8) & 0xF) as u8);
    let variant = (word >> 4) & 0xF;
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_618(word & 0xF);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_614(read_f32(crate::platform::rel(0x80B3_22B4)));

    call1(crate::platform::rel(0x80B1_6CE0), this as u32);

    let is_variant = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1;
    let colour = if is_variant {
        read_f32(crate::platform::rel(0x80B6_9E40))
    } else {
        read_f32(crate::platform::rel(0x80B6_9E30))
    };
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(colour);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(colour);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(colour);
    if !is_variant {
        call4(0x800B_86F0, (this + 0x484) as u32, 2, 0, 5);
    }

    let half_span = read_f32(crate::platform::rel(0x80B3_22B8));
    let axis = if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_618() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().y()
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().x()
    };
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_60c(axis);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_604(axis - half_span * variant as f32);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_608(axis + half_span * variant as f32);

    call3(
        0x8008_C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(0x80B3_2290),
    );
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9e(1);
    call1(0x8008_C330, (this + 0x148) as u32);

    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_38(crate::game::layouts::DActor::at(this as usize).cc().unk_38() | 0x100);
    }

    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_610(read_f32(crate::platform::rel(0x80B6_9E34)));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(crate::platform::rel(0x80B3_2280)));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(0x80B3_2284)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(crate::platform::rel(0x80B3_2288)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(crate::platform::rel(0x80B3_228C)));
    let scale = read_f32(crate::platform::rel(0x80B3_22BC)) + read_f32(0x8042_BB08);
    crate::game::layouts::DActor::at(this as usize).set_unk_340(scale);
    crate::game::layouts::DActor::at(this as usize).set_unk_344(scale);
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(0);

    if variant == 0 {
        crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_618(2);
        switch_state(this, crate::platform::rel(0x80B7_8EB8));
    } else if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_618() == 0 {
        switch_state(this, crate::platform::rel(0x80B7_8EF8));
    } else {
        switch_state(this, crate::platform::rel(0x80B7_8F38));
    }
    1
}

// --- 129b.9 `0x80B16F40` angle to travel-vector step ------------------------

/// Converts the vector to a target into two angle steps and a small velocity.
///
/// `0x80064740(this, &vec)` returns the target and fills the three floats.
/// For the normal variant the body copies the target through `0x8006CED0`,
/// gates on a `150.0` distance and zeroes both angles when the target is far.
/// The yaw comes from `0x801611C0(-vec.x, vec.y)`, its `sin`/`cos` drive
/// `+0x5F0`/`+0x5F4`, and the two angle steps divide by `48.0` (or by the
/// `0x11D` variant's `910.222/48.0`).
///
/// # Original
/// - Ghidra: `FUN_80b16f40` at `0x80B16F40` (560 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16f40_FUN_80b16f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x628` variant flag, `+0x102`/`+0x100` angles,
///   `+0x5F0`/`+0x5F4` velocity words.
///
/// # Side effects
/// Writes the two velocity words and the two angle bytes; may zero them.
///
/// # Safety
/// `0x80064740`, `0x8006CED0` and `this` must be live.
///
/// # Confidence
/// high - both `qr3` sites are `(f32)(u16)` and the six ratio constants are
/// literal words in this REL.
pub unsafe fn fn_80b16f40(this: usize) {
    let mut vec = crate::platform::GuestLocal::new( [0u32; 3]);
    let target = call2(0x8006_4740, this as u32, vec.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }

    if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 0 {
        let mut conv = crate::platform::GuestLocal::new( [0u32; 3]);
        call2(0x8006_CED0, conv.as_mut_ptr() as u32, target as u32);
        let dy = (f32::from_bits(conv[1]) - crate::game::layouts::DBaseActor::at(this as usize).pos().y()).abs();
        let dx = (f32::from_bits(conv[0]) - crate::game::layouts::DBaseActor::at(this as usize).pos().x()).abs();
        let distance = call1_f64_ret_f64(0x802B_E470, (dx * dx + dy * dy) as f64) as f32;
        if distance.abs() > read_f32(crate::platform::rel(0x80B6_9E60)) {
            let mut pitch = crate::platform::GuestLocal::new( (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16);
            call3(
                FN_8015F4F0,
                ((pitch.as_mut_ptr() as *mut i16)) as u32,
                0,
                0x100,
            );
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((*pitch as u16) as i16);
            let mut heading = crate::platform::GuestLocal::new( (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16);
            call3(
                FN_8015F4F0,
                ((heading.as_mut_ptr() as *mut i16)) as u32,
                0,
                0x100,
            );
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((*heading as u16) as i16);
            return;
        }
    }

    let yaw = call2_f64_f64(
        FN_801611C0,
        -(f32::from_bits(vec[0]) as f64),
        f32::from_bits(vec[1]) as f64,
    ) as i16;
    let unit = read_f32(crate::platform::rel(0x80B3_22F0));
    let phase = (yaw as u16) as f32 * unit;
    let sine = w147_sin16(phase);
    let cosine = w147_cos16(phase);
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_5f0(read_f32(crate::platform::rel(0x80B6_9E4C)) * read_f32(crate::platform::rel(0x80B3_22E0)) * (read_f32(crate::platform::rel(0x80B3_22F4)) * sine));
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_5f4(read_f32(crate::platform::rel(0x80B3_22F4)) * cosine);

    let variant = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1;
    let (wrap, numerator, denominator) = if variant {
        (
            0x100,
            read_f32(crate::platform::rel(0x80B3_22F8)),
            read_f32(crate::platform::rel(0x80B3_22FC)),
        )
    } else {
        (
            0x80,
            read_f32(crate::platform::rel(0x80B6_9E50)),
            read_f32(crate::platform::rel(0x80B6_9E54)),
        )
    };
    let step = ((f32::from_bits(vec[0]) * numerator) / denominator) as i32;
    let mut pitch = crate::platform::GuestLocal::new( (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16);
    call3(
        FN_8015F4F0,
        ((pitch.as_mut_ptr() as *mut i16)) as u32,
        step as i16 as u32,
        wrap,
    );
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((*pitch as u16) as i16);

    let (wrap2, numerator2, denominator2) = if variant {
        (
            0x100,
            read_f32(crate::platform::rel(0x80B3_22F8)),
            read_f32(crate::platform::rel(0x80B3_22FC)),
        )
    } else {
        (
            0x80,
            read_f32(crate::platform::rel(0x80B6_9E58)),
            read_f32(crate::platform::rel(0x80B6_9E5C)),
        )
    };
    let step = ((-f32::from_bits(vec[1]) * numerator2) / denominator2) as i32;
    let mut heading = crate::platform::GuestLocal::new( (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16);
    call3(
        FN_8015F4F0,
        ((heading.as_mut_ptr() as *mut i16)) as u32,
        step as i16 as u32,
        wrap2,
    );
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((*heading as u16) as i16);
}

// --- 130b.9 `0x80B16CE0` `unizo` / `unizoBig` binder ------------------------

/// Shared model/animation binder of the `unizo` actor.
///
/// `+0x628` selects between `g3d/unizo.brres` and `g3d/unizoBig.brres`; the
/// same word indexes the clip, animation and texture-pattern name tables. The
/// base clip is bound with kind `0x23` (variant 0) or `0x20` (variant 1), the
/// model is finished with `0x80064BD0`, the animation pair is bound and the
/// rate set to `1.0`. Variant 0 additionally builds the texture-pattern holder
/// from the `wait` pattern and rates it at `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80b16ce0` at `0x80B16CE0` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16ce0_FUN_80b16ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x628` variant word (0 or 1), `+0x52C` fixed-size
///   holder, `+0x548` resource, `+0x54C` model, `+0x58C` animation,
///   `+0x5C4` texture-pattern holder.
///
/// # Side effects
/// Loads the brres resource and binds five holders; no other state.
///
/// # Safety
/// The archive global and all five holders must be valid.
///
/// # Confidence
/// high - the five pointer tables, the two bind kinds and both rates were read
/// from the cited addresses; the only `bctrl` is the model's own `+0x18` slot.
pub unsafe fn fn_80b16ce0(this: usize) {
    call5(
        0x8006_90C0,
        (this + 0x52C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let variant = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() as usize;
    let resource = call3(
        0x800D_F180,
        platform::read_u32(DAT_8042A038) + 4,
        platform::read_u32(crate::platform::rel(0x80B6_9E90) + variant * 4),
        platform::read_u32(crate::platform::rel(0x80B6_9EC0) + variant * 4),
    );
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_548(resource);

    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        0x8023_9E30,
        (this + 0x548) as u32,
        platform::read_u32(crate::platform::rel(0x80B6_9EC8) + variant * 4),
    );
    call6(
        0x8016_9D90,
        (this + 0x54C) as u32,
        clip.as_ptr() as usize as u32,
        (this + 0x52C) as u32,
        platform::read_u32(crate::platform::rel(0x80B3_22E8) + variant * 4),
        1,
        0,
    );
    call1(0x8006_4BD0, (this + 0x54C) as u32);
    if variant == 1 {
        call2(0x8016_A000, (this + 0x54C) as u32, (this + 0x524) as u32);
    }

    let mut animation = crate::platform::GuestLocal::new( [0u32; 1]);
    animation[0] = call2(
        0x8023_A0B0,
        (this + 0x548) as u32,
        platform::read_u32(crate::platform::rel(0x80B6_9ED8) + variant * 4),
    );
    call5(
        0x8016_50D0,
        (this + 0x58C) as u32,
        clip.as_ptr() as usize as u32,
        animation.as_ptr() as usize as u32,
        (this + 0x52C) as u32,
        0,
    );
    call4(
        0x8016_51F0,
        (this + 0x58C) as u32,
        (this + 0x54C) as u32,
        animation.as_ptr() as usize as u32,
        0,
    );
    w148_call_f_u32x2(
        0x8016_9F80,
        read_f32(crate::platform::rel(0x80B3_22B4)),
        (this + 0x54C) as u32,
        (this + 0x58C) as u32,
    );

    if variant == 0 {
        let mut pattern = crate::platform::GuestLocal::new( [0u32; 1]);
        pattern[0] = call2(
            0x8023_A200,
            (this + 0x548) as u32,
            platform::read_u32(crate::platform::rel(0x80B6_9EE0)),
        );
        call6(
            0x8016_6830,
            (this + 0x5C4) as u32,
            clip.as_ptr() as usize as u32,
            pattern.as_ptr() as usize as u32,
            (this + 0x52C) as u32,
            0,
            1,
        );
        call5(
            0x8016_6BD0,
            (this + 0x5C4) as u32,
            (this + 0x54C) as u32,
            pattern.as_ptr() as usize as u32,
            0,
            0,
        );
        let vtable = crate::game::layouts::DaEnUnizoo::at(this as usize).unk_54c() as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (this + 0x54C) as u32,
            (this + 0x5C4) as u32,
        );
        w148_call_f_u32x2(
            0x8016_6EF0,
            read_f32(crate::platform::rel(0x80B3_22B4)),
            (this + 0x5C4) as u32,
            0,
        );
        w148_call_f_u32x2(
            0x8016_6F10,
            read_f32(crate::platform::rel(0x80B6_9E44)),
            (this + 0x5C4) as u32,
            0,
        );
    }

    call1(0x8006_90E0, (this + 0x52C) as u32);
}

// --- 133b.16 `0x80B16BA0` node matrix commit ---------------------------------

/// Commits the actor's position and three `s16` angles to its two transform
/// nodes and samples the animation matrix.
///
/// The position at `+0xAC..0xB4` and the angle triple at `+0x100..0x104` are
/// rotated through `0x80064AF0`, the matrix at `+0x7C` is built from the result
/// and receives the three angles (x, y, z) through `0x8016ECB0`/`0x8016EDD0`/
/// `0x8016EEF0`. The animation node at `+0x54C` copies that transform and the
/// scale at `+0x464..0x46C`, is marked dirty, and starts animation `2` when
/// `+0x628` reads `1`, otherwise animation `1`. Words 3, 7 and 11 of the returned
/// `3x4` matrix become `+0x5F8`/`+0x5FC`/`+0x600`.
///
/// # Original
/// - Ghidra: `FUN_80b16ba0` at `0x80B16BA0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16ba0_FUN_80b16ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7C` layout node, `+0x54C` animation node, `+0x628`
///   the two-animation selector, `+0x5F8..0x600` the sampled translation.
///
/// # Side effects
/// Rebuilds `+0x7C`, copies it into `+0x54C`, starts one animation and writes
/// the three sampled floats.
///
/// # Safety
/// Both nodes and the `+0x54C` holder must be constructed before the first call.
///
/// # Confidence
/// medium - the call order, the matrix words 3/7/11 and the `+0x628` select are
/// literal and match [`fn_80a00940`]'s identical sequence; the argument roles of
/// `0x80064AF0` are `// inferred:` from that sibling.
pub unsafe fn fn_80b16ba0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    call4_f64x3(
        FN_801C0BD0,
        x as f64,
        y as f64,
        z as f64,
        (this + 0x7C) as u32,
    );

    // observed: x, y, z take the address of their `s16` copy on the stack.
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        FN_8016ECB0,
        (this + 0x7C) as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        FN_8016EDD0,
        (this + 0x7C) as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        (this + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (this + 0x54C) as u32, (this + 0x7C) as u32);
    let mut scale = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z().to_bits(),
    ]);
    call2(
        FN_8016A150,
        (this + 0x54C) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(FN_8016A1A0, (this + 0x54C) as u32, 0);

    let animation = if crate::game::layouts::DaEnUnizoo::at(this as usize).unk_628() == 1 {
        2
    } else {
        1
    };
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        FN_80168180,
        (this + 0x54C) as u32,
        animation,
        matrix.as_mut_ptr() as u32,
    );
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_5f8(f32::from_bits(matrix[3]));
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_5fc(f32::from_bits(matrix[7]));
    crate::game::layouts::DaEnUnizoo::at(this as usize).set_unk_600(matrix[11]);
}

// --- 135b.3 `0x80B16A80` `daEnUnizoo_c` eye/mouth offset writer --------------

/// Offsets the `eye` node by the actor's two float fields and writes the
/// `mouth` node from a single scalar.
///
/// The node is resolved from `node_index`; its name is `node + *(u32*)(node+8)`
/// when that word is non-zero, otherwise `NULL`, and both `strcmp` sites
/// recompute it from the same node. For `eye` the body reads the translation
/// through `0x802418B0`, adds `0.25f + [+0x5F4]` to x and `[+0x5F0]` to y, and
/// writes it back through `0x80241BE0`. For `mouth`, gated on
/// `actor + 0x628 == 1`, it broadcasts `actor[+0x614]` into all three
/// components and writes it through `0x80241A00`.
///
/// # Original
/// - Ghidra: `FUN_80b16a80` at `0x80B16A80` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b16a80_FUN_80b16a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnUnizoo_c` owner; `+4` is the actor.
/// - `_r4`: never read by the body. It is kept so call sites stay
///   register-compatible.
/// - `holder`: the node-transform object the getter/setters act on.
/// - `node_index`: index handed to `0x8023B300`.
///
/// # Side effects
/// Writes the node translation twice (once per branch that matches).
///
/// # Safety
/// `holder` and the resolved node must be live; `this + 4` must point at the
/// actor.
///
/// # Confidence
/// high - six direct calls, both literal node names and the `0.25f` bias are
/// present in the raw stream, including the swapped `+0x5F4`/`+0x5F0` order.
pub unsafe fn fn_80b16a80(this: usize, _r4: u32, holder: usize, node_index: u32) {
    let node = call1(W153_FN_8023B300, node_index) as usize;
    let name_offset = platform::read_u32(node + 8);
    let name = if name_offset != 0 {
        node.wrapping_add(name_offset as usize)
    } else {
        0
    };

    if call2(FN_802E1AB4, name as u32, crate::platform::rel(W153_STR_80B69E6C) as u32) == 0 {
        let mut translation = crate::platform::GuestLocal::new( [0f32; 3]);
        call2(
            W153_FN_802418B0,
            holder as u32,
            translation.as_mut_ptr() as u32,
        );
        let actor = platform::read_u32(this + 4) as usize;
        // observed: x takes `0.25 + [+0x5F4]`, y takes `[+0x5F0]`; the two
        // fields are swapped relative to the obvious x-then-y order.
        translation[0] += read_f32(crate::platform::rel(W153_F32_80B322E0)) + read_f32(actor + 0x5F4);
        translation[1] += read_f32(actor + 0x5F0);
        call2(
            W153_FN_80241BE0,
            holder as u32,
            translation.as_ptr() as u32,
        );
    }

    let actor = platform::read_u32(this + 4) as usize;
    if platform::read_u32(actor + 0x628) == 1 {
        let name_offset = platform::read_u32(node + 8);
        let second_name = if name_offset != 0 {
            node.wrapping_add(name_offset as usize)
        } else {
            0
        };
        if call2(FN_802E1AB4, second_name as u32, crate::platform::rel(W153_STR_80B69E70) as u32) == 0 {
            let value = read_f32(actor + 0x614);
            let translation = crate::platform::GuestLocal::new( [value, value, value]);
            call2(
                W153_FN_80241A00,
                holder as u32,
                translation.as_ptr() as u32,
            );
        }
    }
}
