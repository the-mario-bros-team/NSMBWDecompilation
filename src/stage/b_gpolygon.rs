//! `daBGpolygon_c`: 26 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DActor, DBaseActor, DBg, DaBGpolygon, FBase, SSceneColliderS, SSelectionRecordS};
use crate::game::bases::*;


/// Recomputes the three angle halfwords of a lift record from its flag word.
///
/// Bits 16..19 of `+4` fill both `+0x1A4F2` and `+0x1A4EE`, bits 20..23 fill
/// `+0x1A4F0`, and each nibble is multiplied by `0x3C` (60). The body then stores
/// the `0x80648550` state (`0`/`1`/`2` from the pad probe) at `+0x1A4E0` and
/// clears `+0x2C` of the object pointed to by `0x80429D40`.
///
/// # Original
/// - Ghidra: `FUN_80649010` at `0x80649010` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80649010_FUN_80649010.c`
///
/// # Arguments
/// * `this` - lift record; flag word `+4`, angle fields `+0x1A4EE..+0x1A4F2`,
///   state `+0x1A4E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three halfwords, the state word and `*(u32*)0x80429D40 + 0x2C`.
///
/// # Safety
/// `this` must be writable at least through `+0x1A4F4` and `0x80429D40` must
/// hold a live object pointer.
///
/// # Confidence
/// medium - the two nibble extracts, the `* 0x3C` scale and the `0x80648550`
/// call are literal (`rlwinm 12,28,31` = `(flags >> 20) & 0xF`,
/// `rlwinm 8,28,31` = `(flags >> 24) & 0xF`, as in `b_gpolygon_arm_upward_pitch`).
pub unsafe fn da_b_gpolygon_initialize_state_switch_auto_scr_down_wait(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let flags = FBase::at(this).params();
    let low = (((flags >> 20) & 0xF) as u16).wrapping_mul(0x3C);
    b_gpolygon.set_unk_1a4f2(low);
    b_gpolygon.set_unk_1a4ee(low);
    let high = (((flags >> 24) & 0xF) as u16).wrapping_mul(0x3C);
    b_gpolygon.set_unk_1a4f0(high);

    let state = abi_call1!(crate::platform::rel(0x8064_8550), this);
    b_gpolygon.set_unk_1a4e0(state);
    let holder = platform::read_u32(0x8042_9D40) as usize;
    SSceneColliderS::at(holder as usize).set_unk_2c(0);
}

/// Drives the four-state vertical motion of the unnamed `0x1A500`-byte UI actor.
///
/// State 0 integrates a table-driven ease profile, state 1 waits for the
/// `0x806485C0` limit probe, state 2 runs a decaying sine, and state 3 holds then
/// restarts. The height is published to `+0x1A49C` and handed to `0x80648470`
/// every frame.
///
/// # Original
/// - Ghidra: `FUN_80648cb0` at `0x80648CB0` (860 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648cb0_FUN_80648cb0.c`
///
/// # Arguments
/// * `this` - host object; the motion block is `this + 0x1A49C..+0x1A4F6` and the
///   base height is `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the whole motion block and calls `0x80648470` with the published
/// height; state 2/3 read the sine helper `0x80237BD0`.
///
/// # Safety
/// `this` must be live through `+0x1A4F6`.
///
/// # Confidence
/// high - all 215 words decode, the 8-byte phase table `0x807C8518` and every
/// float are read out of the image, and both `qr3` loads are `(f32)(u16)` under
/// `GQR3 = 0x00050005`.
pub unsafe fn da_b_gpolygon_execute_state_wait_auto_scroll(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let base_actor = DBaseActor::at(this);
    let scale = platform::read_f32(crate::platform::rel(0x807C_8510)); // 1/256
    match b_gpolygon.unk_1a4e8() as i16 {
        0 => {
            let counter = b_gpolygon.unk_1a4ec();
            let index = (counter >> 5) as usize;
            // observed: 0x807C8518 = 01 01 FF FF 01 FF FF 01 (four s8 pairs).
            let a = crate::game::layouts::RecDaBGpolygonExecuteStateWaitAutoScrollBlock::at(crate::platform::rel(0x807C_8518)).unk_0(index) as i8 as f32;
            let b = crate::game::layouts::RecDaBGpolygonExecuteStateWaitAutoScrollBlock::at(crate::platform::rel(0x807C_8519)).unk_0(index) as i8 as f32;
            let velocity_scale = platform::read_f32(crate::platform::rel(0x807C_8524)); // 1/64
            let delta = b_gpolygon.unk_1a4b4() * velocity_scale * a;
            let velocity = b_gpolygon.unk_1a4cc() + delta;
            b_gpolygon.set_unk_1a4cc(velocity);

            let mut offset = velocity * b;
            if b_gpolygon.unk_1a4f6() != 0 {
                offset = -offset;
            }
            if index != 0 {
                offset *= platform::read_f32(crate::platform::rel(0x807C_8484)); // 0.5
            }
            let total = b_gpolygon.unk_1a4b8() + offset;
            b_gpolygon.set_unk_1a4b8(total);
            b_gpolygon.set_unk_1a49c(base_actor.pos().y() + total);
            call_f32_u32(crate::platform::rel(0x8064_8470), b_gpolygon.unk_1a49c(), this as u32); // f1 = the +0x1A49C just stored

            let next = b_gpolygon.unk_1a4ec().wrapping_sub(1); // loaded again after the call (0x80648D9C)
            b_gpolygon.set_unk_1a4ec(next);
            if next == 0 {
                b_gpolygon.set_unk_1a4e8(1);
            }
        }
        1 => {
            let limit = abi_call2!(crate::platform::rel(0x8064_85C0), this, 1u32);
            if limit == 2 {
                b_gpolygon.set_unk_1a4f6(0);
                b_gpolygon.set_unk_1a4ee(b_gpolygon.unk_1a4f2());
            } else if limit == 1 {
                b_gpolygon.set_unk_1a4f6(1);
                b_gpolygon.set_unk_1a4ee(b_gpolygon.unk_1a4f0());
            }
            if limit != 0 {
                b_gpolygon.set_unk_1a4c8(platform::read_f32(crate::platform::rel(0x807C_847C))); // 8.0
                b_gpolygon.set_unk_1a4e8(2);
            }
            b_gpolygon.set_unk_1a49c(base_actor.pos().y() + b_gpolygon.unk_1a4b8());
            call_f32_u32(crate::platform::rel(0x8064_8470), b_gpolygon.unk_1a49c(), this as u32); // f1 = the +0x1A49C just stored
        }
        2 => {
            // observed: `(counter & 0x7F) << 9` halfword, then `* 1/256`.
            let raw = (b_gpolygon.unk_1a4ec() << 9) as u16;
            let sine = f32_of_f32(0x8023_7BD0, raw as f32 * scale);
            let amplitude = b_gpolygon.unk_1a4c8();
            b_gpolygon.set_unk_1a49c(amplitude * sine
                    + (base_actor.pos().y() + b_gpolygon.unk_1a4b8()),
            );
            call_f32_u32(crate::platform::rel(0x8064_8470), b_gpolygon.unk_1a49c(), this as u32); // f1 = the +0x1A49C just stored
            self::bob_update_counter(this);

            let decay = if b_gpolygon.unk_1a4f4() != 0 {
                platform::read_f32(crate::platform::rel(0x807C_852C)) // 0.125
            } else {
                platform::read_f32(crate::platform::rel(0x807C_8528)) // 0.03125
            };
            let next = b_gpolygon.unk_1a4c8() - decay; // loaded again after the call (0x80648EF8)
            b_gpolygon.set_unk_1a4c8(next);
            if next <= platform::read_f32(crate::platform::rel(0x807C_8508)) {
                // 3.0
                b_gpolygon.set_unk_1a4e8(3);
            }
        }
        3 => {
            let hold = b_gpolygon.unk_1a4ee();
            if hold != 0 {
                b_gpolygon.set_unk_1a4ee(hold.wrapping_sub(1));
            } else if (b_gpolygon.unk_1a4ec() & 0x7F) == 0 {
                b_gpolygon.set_unk_1a4cc(b_gpolygon.unk_1a4b4());
                b_gpolygon.set_unk_1a4ec(0x3F);
                b_gpolygon.set_unk_1a4e8(0);
                return;
            }

            let raw = (b_gpolygon.unk_1a4ec() << 9) as u16;
            let sine = f32_of_f32(0x8023_7BD0, raw as f32 * scale);
            b_gpolygon.set_unk_1a49c(platform::read_f32(crate::platform::rel(0x807C_8508)) * sine
                    + (base_actor.pos().y() + b_gpolygon.unk_1a4b8()),
            );
            call_f32_u32(crate::platform::rel(0x8064_8470), b_gpolygon.unk_1a49c(), this as u32); // f1 = the +0x1A49C just stored
            self::bob_update_counter(this);
        }
        _ => {
            // observed: no other state exists; the image falls through to the
            // epilogue unchanged.
        }
    }
}

/// Advances the shared screen-base height used by the bob actor.
///
/// Adds the per-frame delta `+0x1A4B8` to the base height `+0xB0` and publishes
/// the sum to `+0x1A49C`. While the countdown `+0x1A4F0` runs it only
/// decrements. Otherwise, in mode `3` with a positive speed `+0x1A4B4` and a
/// height below `camera[0x3C] - camera[0x44] - 8.0`, the accumulator is advanced
/// by `1.8 * speed` instead of `speed`; then `0x8064_8470` receives
/// `+0x1A49C - +0x1A4BC`, and when still in mode `3` with a non-zero speed the
/// driver `[0x8042_9D64]` slot `+0x2C` is cued with `0x310` and the sign-extended
/// `camera[0x4C] - (+0x1A49C - +0x1A4BC)` height.
///
/// # Original
/// - Ghidra: `FUN_806488e0` at `0x806488E0` (404 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806488e0_FUN_806488e0.c`
///
/// # Arguments
/// * `this` - bob actor; base height `+0xB0`, group offsets `+0x1A49C`,
///   `+0x1A4B4..+0x1A4BC`, countdown `+0x1A4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1A49C`, `+0x1A4B8` and possibly `+0x1A4F0`; calls `0x8064_8470`
/// and one driver virtual.
///
/// # Safety
/// `this` must be live, the camera pointer at `0x8042_9E00` and the driver at
/// `0x8042_9D64` must be initialised.
///
/// # Confidence
/// medium-high - the two `fcmpo` guards, the `1.8`/`8.0` constants
/// (`0x807C_8514`/`0x807C_847C`), the zero check against `0x807C_850C` and the
/// `(int)(short)` clamp are literal; `0x8064_8470`'s float argument and the cue
/// role of the driver slot are inferred from the sibling `b_gpolygon_ramp_pitch`.
pub unsafe fn da_b_gpolygon_execute_state_auto_scroll(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let height = DBaseActor::at(this).pos().y() + b_gpolygon.unk_1a4b8();
    b_gpolygon.set_unk_1a49c(height);

    let countdown = b_gpolygon.unk_1a4f0();
    if countdown != 0 {
        b_gpolygon.set_unk_1a4f0(countdown.wrapping_sub(1));
        return;
    }

    let camera = platform::read_u32(0x8042_9E00) as usize;
    // observed: the raw words load the pointer stored at 0x80429DD0 and add
    // 0x9002C to it; the mode byte lives in that shared screen base.
    let screen = platform::read_u32(0x8042_9DD0) as usize;
    let speed = b_gpolygon.unk_1a4b4();
    let mut fast = false;
    if DBg::at(screen as usize).unk_9002c() == 3 && speed != 0.0 && speed > 0.0 {
        let limit = (DBg::at(camera as usize).unk_3c() - DBg::at(camera as usize).unk_44())
            - platform::read_f32(crate::platform::rel(0x807C_847C)); // 8.0
        if height < limit {
            fast = true;
        }
    }

    call_f32_u32(
        crate::platform::rel(0x8064_8470),
        b_gpolygon.unk_1a49c() - b_gpolygon.unk_1a4bc(),
        this as u32,
    );

    if fast {
        let delta = platform::read_f32(crate::platform::rel(0x807C_8514)) * b_gpolygon.unk_1a4b4();
        b_gpolygon.set_unk_1a4b8(b_gpolygon.unk_1a4b8() + delta);
    } else {
        b_gpolygon.set_unk_1a4b8(b_gpolygon.unk_1a4b8() + b_gpolygon.unk_1a4b4());
    }

    if DBg::at(screen as usize).unk_9002c() == 3 && b_gpolygon.unk_1a4b4() != 0.0 {
        let driver = platform::read_u32(0x8042_9D64) as usize;
        let vtable = SVtableObjectS::at(driver as usize).vtable() as usize;
        let play = platform::read_u32(vtable + 0x2C) as usize;
        let cue_height = DBg::at(camera as usize).unk_4c()
            - (b_gpolygon.unk_1a49c() - b_gpolygon.unk_1a4bc());
        abi_call4!(play, driver, 0x310, (cue_height as i32) as i16 as i32, 0);
    }
}

/// Advances the pitch ramp one step and pushes the height to the sound layer.
///
/// # Original
/// - Ghidra: `FUN_80648aa0` at `0x80648AA0` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80648aa0_FUN_80648aa0.c`
///
/// # Arguments
/// * `this` - the `0x1A500`-byte UI actor; `+0x1A4F6` is the direction latch,
///   `+0x1A4B8` the current pitch, `+0x1A4B4` the step, `+0x1A4B0` the rise
///   limit and `+0x1A4F9` the mute flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In direction `0` runs [`b_gpolygon_shift_scan_mask`]; in direction `1` adds the step and
/// clamps at `|+0x1A4B0|`; otherwise subtracts the step and clamps at
/// `0x807C850C` (`0.0`), releasing [`b_gpolygon_shift_scan_mask`] once the latch clears.
/// Both moving directions post cue `0x305`/`0x306` through the `0x80429D64`
/// driver slot `+0x2C` while `+0x1A4F9` is clear. The tail writes `+0x1A49C`,
/// runs `0x80648470` and forwards the height pair to `0x800E4550` with
/// `+0x1A490`/`+0x1A494`.
///
/// # Safety
/// `this` must be live, the driver at `0x80429D64` and the camera object
/// pointed to by `0x80429E00` must be valid.
///
/// # Confidence
/// high - the three-way dispatch, both clamps, the cue ids and the
/// `0x800E4550` argument split were checked against the raw words. Ghidra
/// prints `_DAT_80429E00 + 0x4C` as a flat float, but the code loads the
/// pointer at `0x80429E00` first (the same `lwz` appears in
/// [`b_gpolygon_ramp_pitch`]); `0x8042A078` is the low half of the `0x8042A078`/
/// `0x8042A07C` mask and is passed as the first integer argument.
pub unsafe fn da_b_gpolygon_execute_state_switch(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let base_actor = DBaseActor::at(this);
    let limit = platform::read_f32(crate::platform::rel(0x807C_850C));
    let cue = |id: u32| {
        let driver = platform::read_u32(0x8042_9D64) as usize;
        let vtable = SVtableObjectS::at(driver as usize).vtable() as usize;
        let play = platform::read_u32(vtable + 0x2C) as usize;
        let camera = platform::read_u32(0x8042_9E00) as usize;
        let height = DBg::at(camera as usize).unk_4c()
            - (b_gpolygon.unk_1a49c() - b_gpolygon.unk_1a4bc());
        abi_call4!(play, driver, id, (height as i32) as i16 as i32, 0);
    };

    if b_gpolygon.unk_1a4f6() == 0 {
        b_gpolygon_shift_scan_mask(this);
    } else if b_gpolygon.unk_1a4f6() == 1 {
        let risen = b_gpolygon.unk_1a4b8() + b_gpolygon.unk_1a4b4();
        b_gpolygon.set_unk_1a4b8(risen);
        if b_gpolygon.unk_1a4b0() <= risen.abs() {
            b_gpolygon.set_unk_1a4b8(b_gpolygon.unk_1a4b0());
            b_gpolygon.set_unk_1a4f6(0);
        }
        if b_gpolygon.unk_1a4f9() == 0 {
            cue(0x305);
        }
    } else {
        let fallen = b_gpolygon.unk_1a4b8() - b_gpolygon.unk_1a4b4();
        b_gpolygon.set_unk_1a4b8(fallen);
        if fallen <= limit {
            b_gpolygon.set_unk_1a4b8(limit);
            b_gpolygon.set_unk_1a4f6(0);
        }
        if b_gpolygon.unk_1a4f9() == 0 {
            cue(0x306);
        }
        if b_gpolygon.unk_1a4f6() != 0 {
            b_gpolygon_shift_scan_mask(this);
        }
    }

    b_gpolygon.set_unk_1a49c(base_actor.pos().y() + b_gpolygon.unk_1a4b8());
    call_f32_u32(crate::platform::rel(0x8064_8470), b_gpolygon.unk_1a49c(), this as u32); // f1 = the +0x1A49C just stored
    call_f32x2_u32x6(
        0x800E_4550,
        base_actor.pos().y(),
        b_gpolygon.unk_1a4b8(),
        platform::read_u32(0x8042_A078),
        b_gpolygon.unk_1a4f7() as u32,
        (b_gpolygon.unk_1a4f6() as i8 as i32) as u32,
        (this + DaBGpolygon::OFFSET_UNK_20000) as u32,
        b_gpolygon.unk_1a490(),
        b_gpolygon.unk_1a494(),
    );
}

/// Steps the lift down by half its speed, clamps at `-8.0` and republishes the
/// height.
///
/// The offset `+0x1A4B8` loses `0.5 * +0x1A4B4`, is clamped to the `-8.0` floor
/// (recording that the floor was hit), and the sum
/// `0x80648710(this) + (+0xB0 + +0x1A4B8)` is handed to `0x80648470`. Only a
/// clamped frame posts the parameter block `0x80827E90` to the `+0x394`
/// interface slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80649190` at `0x80649190` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80649190_FUN_80649190.c`
///
/// # Arguments
/// * `this` - the `0x1A500`-byte lift record; speed `+0x1A4B4`, offset
///   `+0x1A4B8`, base height `+0xB0`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1A4B8`, calls `0x80648710`/`0x80648470`, and may post one
/// interface message through `+0x394` slot `+0x18`.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable must provide the `+0x18` message
/// entry.
///
/// # Confidence
/// high - the `fmuls` by `0x807C8484` (`0.5`), the `fcmpo` against
/// `0x807C8538` (`-8.0`), the `+0xB0` reload and both call targets are literal;
/// only the `f2`/`f0` roles were checked against the raw `ec420032`/`ec211028`.
pub unsafe fn da_b_gpolygon_execute_state_switch_auto_scr_reserve_up(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let step = platform::read_f32(crate::platform::rel(0x807C_8484)) * b_gpolygon.unk_1a4b4(); // 0.5
    let mut offset = b_gpolygon.unk_1a4b8() - step;
    b_gpolygon.set_unk_1a4b8(offset);
    let mut clamped = false;
    if offset < platform::read_f32(crate::platform::rel(0x807C_8538)) {
        // -8.0 floor; the raw words reload `+0x1A4B8` for the tail additions.
        offset = platform::read_f32(crate::platform::rel(0x807C_8538));
        b_gpolygon.set_unk_1a4b8(offset);
        clamped = true;
    }
    let height = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || b_gpolygon_advance_sine_sample(this))
        + (DBaseActor::at(this).pos().y() + b_gpolygon.unk_1a4b8());
    call_f32_u32(crate::platform::rel(0x8064_8470), height, this as u32);
    if clamped {
        vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7E90));
    }
}

/// Republishes the lift height and dispatches on the pad-probe state.
///
/// Always recomputes `0x80648710(this) + (+0xB0 + +0x1A4B8)` into `0x80648470`.
/// When `0x80648550` reports state `2` it ticks the `+0x1A4EE` hold counter
/// (skipping the decrement when it is already zero) and posts `0x80827F10` once
/// the counter reaches zero; every other state posts `0x80827F50`.
///
/// # Original
/// - Ghidra: `FUN_80649380` at `0x80649380` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80649380_FUN_80649380.c`
///
/// # Arguments
/// * `this` - the `0x1A500`-byte lift record; offset `+0x1A4B8`, hold counter
///   `+0x1A4EE`, base height `+0xB0`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1A4EE` and calls `0x80648710`, `0x80648470` and `0x80648550`; posts
/// exactly one of two `0x80827F10`/`0x80827F50` messages.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable must provide slot `+0x18`.
///
/// # Confidence
/// high - the `lhz`/`sth` pair makes `+0x1A4EE` unsigned, the decrement is
/// guarded by its own non-zero test, and both message addresses are literal;
/// Ghidra's `(short)` cast on that counter is wrong and was not copied.
pub unsafe fn da_b_gpolygon_execute_state_switch_auto_scr_up_wait(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let height = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || b_gpolygon_advance_sine_sample(this))
        + (DBaseActor::at(this).pos().y() + b_gpolygon.unk_1a4b8());
    call_f32_u32(crate::platform::rel(0x8064_8470), height, this as u32);

    if abi_call1!(crate::platform::rel(0x8064_8550), this) == 2 {
        let hold = b_gpolygon.unk_1a4ee();
        if hold != 0 {
            b_gpolygon.set_unk_1a4ee(hold - 1);
        }
        if b_gpolygon.unk_1a4ee() == 0 {
            vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7F10));
        }
    } else {
        vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7F50));
    }
}

/// Ramps the lift with `0x806485C0(this, 1)` and posts the arrival message.
///
/// The step runs first (its result is the latch), then the height
/// `0x80648710(this) + (+0xB0 + +0x1A4B8)` is published through `0x80648470`,
/// and a latch of exactly `2` posts `0x80827E10` to the `+0x394` interface slot
/// `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80649560` at `0x80649560` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80649560_FUN_80649560.c`
///
/// # Arguments
/// * `this` - the `0x1A500`-byte lift record; base height `+0xB0`, offset
///   `+0x1A4B8`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806485C0`, `0x80648710` and `0x80648470`; may post one message.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable must provide slot `+0x18`.
///
/// # Confidence
/// high - the `li r4,1` step argument, the `== 2` gate and the message address
/// are literal; the call order (latch first, then the two float helpers) is the
/// raw `bl` order at `0x8064957C`/`0x80649588`/`0x806495A4`.
pub unsafe fn da_b_gpolygon_execute_state_switch_auto_scr_down_move(this: usize) {
    let latch = abi_call2!(crate::platform::rel(0x8064_85C0), this, 1u32);
    let height = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || b_gpolygon_advance_sine_sample(this))
        + (DBaseActor::at(this).pos().y() + DaBGpolygon::at(this).unk_1a4b8());
    call_f32_u32(crate::platform::rel(0x8064_8470), height, this as u32);
    if latch == 2 {
        vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7E10));
    }
}

/// Advances the bob height with [`b_gpolygon_advance_sine_sample`]'s sine and re-publishes it.
///
/// Computes `phase + ([+0xB0] + [+0x1A4B8])`, passes it to [`b_gpolygon_publish_bob_height`],
/// and then, when [`b_gpolygon_classify_pad_byte`] reports mode `2`, decrements the `+0x1A4EE`
/// countdown and fires the `+0x394` vtable slot `+0x18` with `0x80827E50`
/// when `+0x1A4E0 == 1` or when the countdown reached zero. Finally it stores
/// the fresh mode back into `+0x1A4E0`.
///
/// # Original
/// - Ghidra: `FUN_80649090` at `0x80649090` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80649090_FUN_80649090.c`
///
/// # Arguments
/// * `this` - bob actor; height base `+0xB0`, phase `+0x1A4B8`, countdown
///   `+0x1A4EE`, mode latch `+0x1A4E0`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x1A4EA` (through `b_gpolygon_advance_sine_sample`), writes `+0x4CC`/`+0x504`
/// (through `b_gpolygon_publish_bob_height`), decrements `+0x1A4EE`, may dispatch the `+0x18`
/// slot, and writes `+0x1A4E0`.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable slot `+0x18` must be callable.
///
/// # Confidence
/// high - the `fadds`/`fadds` chain, the `cmpi 2`, the `addi -1` on the
/// halfword, the `cmpi 1`/`cmpi 0` pair (both lead to the same
/// `0x80827E50` call), and the final store are literal. The `+0x394` dispatch
/// matches the `vmethod1` shape already used by `point_result_multi_execute_state_play_point_calc`.
pub unsafe fn da_b_gpolygon_execute_state_switch_auto_scr_down_wait(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let phase = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || b_gpolygon_advance_sine_sample(this));
    let value = phase + (DBaseActor::at(this).pos().y() + b_gpolygon.unk_1a4b8());
    crate::platform::in_frame(crate::platform::rel(0x8064_8470u32), || b_gpolygon_publish_bob_height(value, this));

    if crate::platform::in_frame(crate::platform::rel(0x8064_8550u32), || b_gpolygon_classify_pad_byte(this)) == 2 {
        let countdown = b_gpolygon.unk_1a4ee();
        if countdown != 0 {
            b_gpolygon.set_unk_1a4ee(countdown - 1);
        }
        // observed: both arms call the same descriptor; fold to one test.
        if b_gpolygon.unk_1a4e0() == 1
            || b_gpolygon.unk_1a4ee() == 0
        {
            vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7E50));
        }
    }
    let mode = crate::platform::in_frame(crate::platform::rel(0x8064_8550u32), || b_gpolygon_classify_pad_byte(this));
    b_gpolygon.set_unk_1a4e0(mode);
}

/// Steps the `+0x1A4B8` height once and re-publishes it, with the mode dispatch.
///
/// Runs [`b_gpolygon_ramp_pitch`] with `silent = 1`, advances the height through
/// [`b_gpolygon_advance_sine_sample`] and [`b_gpolygon_publish_bob_height`], and then, when [`b_gpolygon_classify_pad_byte`] reports
/// mode `2` and the step helper returned `1`, fires the `+0x394` slot `+0x18`
/// with `0x80827ED0`. Outside mode `2`, a non-negative `+0x1A4B8` fires it
/// with `0x80827F50`.
///
/// # Original
/// - Ghidra: `FUN_80649280` at `0x80649280` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80649280_FUN_80649280.c`
///
/// # Arguments
/// * `this` - bob actor; step direction `+0x1A4F6`, height `+0x1A4B8`, state
///   object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1A4B8` (through `b_gpolygon_ramp_pitch`), `+0x4CC`/`+0x504` (through
/// `b_gpolygon_publish_bob_height`), and may dispatch one `+0x18` state descriptor.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable slot `+0x18` must be callable.
///
/// # Confidence
/// high - the `li r4,1` before `0x806485C0`, the `cmpi 2`/`cmpi 1` nesting,
/// the two descriptors `0x80827ED0`/`0x80827F50`, and the folded
/// `fcmpo`+`cror` test `0.0 <= [+0x1A4B8]` are literal.
pub unsafe fn da_b_gpolygon_execute_state_switch_auto_scr_up_move(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let stepped = crate::platform::in_frame(crate::platform::rel(0x8064_85C0u32), || b_gpolygon_ramp_pitch(this, 1));
    let phase = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || b_gpolygon_advance_sine_sample(this));
    let value = phase + (DBaseActor::at(this).pos().y() + b_gpolygon.unk_1a4b8());
    crate::platform::in_frame(crate::platform::rel(0x8064_8470u32), || b_gpolygon_publish_bob_height(value, this));

    if crate::platform::in_frame(crate::platform::rel(0x8064_8550u32), || b_gpolygon_classify_pad_byte(this)) == 2 {
        if stepped == 1 {
            vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7ED0));
        }
    } else if platform::read_f32(crate::platform::rel(0x807C_850C)) <= b_gpolygon.unk_1a4b8() {
        vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7F50));
    }
}

/// Ramps the `+0x1A4B8` height by half `+0x1A4B4` and clamps it at `+0x1A4B0`.
///
/// Computes `+0x1A4B8 + 0.5 * +0x1A4B4` in double precision, rounds to single,
/// and clamps it to `8.0 + +0x1A4B0`. It then re-publishes the height through
/// [`b_gpolygon_advance_sine_sample`] and [`b_gpolygon_publish_bob_height`], and fires the `+0x394` slot `+0x18`
/// with `0x80827F50` when the clamp triggered.
///
/// # Original
/// - Ghidra: `FUN_80649460` at `0x80649460` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80649460_FUN_80649460.c`
///
/// # Arguments
/// * `this` - bob actor; height `+0x1A4B8`, per-frame step `+0x1A4B4`, limit
///   bias `+0x1A4B0`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1A4B8`, `+0x4CC`/`+0x504` (through `b_gpolygon_publish_bob_height`), and may
/// dispatch one `+0x18` state descriptor.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable slot `+0x18` must be callable.
///
/// # Confidence
/// high - the `lfd 0x807C8540` (= `0.5` as a double, not the `1.75` float
/// sharing those bits), the `fmul`/`fadd`/`frsp` triple, the `8.0`
/// (`0x807C847C`) limit bias, and the `clamped` flag in `r31` that selects the
/// `0x80827F50` dispatch are literal.
pub unsafe fn da_b_gpolygon_execute_state_switch_auto_scr_reserve_down(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let limit = platform::read_f32(crate::platform::rel(0x807C_847C)) + b_gpolygon.unk_1a4b0();
    // observed: `lfd` 0.5, `fmul`, double `fadd`, `frsp`.
    let candidate = (b_gpolygon.unk_1a4b8() as f64
        + 0.5f64 * b_gpolygon.unk_1a4b4() as f64) as f32;
    b_gpolygon.set_unk_1a4b8(candidate);
    let mut clamped = false;
    if limit <= candidate {
        b_gpolygon.set_unk_1a4b8(limit);
        clamped = true;
    }

    let phase = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || b_gpolygon_advance_sine_sample(this));
    let value = phase + (DBaseActor::at(this).pos().y() + b_gpolygon.unk_1a4b8());
    crate::platform::in_frame(crate::platform::rel(0x8064_8470u32), || b_gpolygon_publish_bob_height(value, this));

    if clamped {
        vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7F50));
    }
}


/// Destroys a resource owner, then releases it when the count is positive.
///
/// The generic destructor `0x8015F800(owner, 0)` runs for every non-null owner;
/// the heap release `0x802B9280` runs only when `amount > 0` as well.
///
/// # Original
/// - Ghidra: `FUN_80649fd0` at `0x80649FD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80649fd0_FUN_80649fd0.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is positive.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800` and `0x802B9280`.
///
/// # Confidence
/// high - the null test, the unconditional destructor, the signed `amount > 0`
/// test and the two callees are literal.
pub unsafe fn b_gpolygon_destroy_owner(this: usize, amount: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F800 is the shared destructor entry; the 0 is its
        // release-mode word.
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8064a0f0` at `0x8064A0F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a0f0_FUN_8064a0f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8064a0f0` at `0x8064A0F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a0f0_FUN_8064a0f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_8064a0f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064a120` at `0x8064A120` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a120_FUN_8064a120.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064a120` at `0x8064A120` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a120_FUN_8064a120.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_8064a120(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


// ---------------------------------------------------------------------------
// Unnamed `0x1A500`-byte UI actor (0x80647B50..0x806485C0)
//
// The class has no name in any export. It owns the large state block at
// `+0x1A488..+0x1A500`, a driver slot at `+0x394`, an interface at `+0x60` and
// the shared screen base at `0x80429DD0 + 0x8FE64`. `+0x1A4D0` is the phase,
// `+0x1A4F6..+0x1A4FA` are flags and `+0x1A4B0..+0x1A4C4` are the pitch values.
// ---------------------------------------------------------------------------

/// Reports whether the local player may still take part in the event.
///
/// # Original
/// - Ghidra: `FUN_80647b50` at `0x80647B50` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80647b50_FUN_80647b50.c`
///
/// # Arguments
/// * `this` - the UI actor; `+0x1A4D0` is the phase.
///
/// # Returns
/// `0` when `0x800643F0` reports no active player, or when the phase is `1` and
/// `0x80064F50(this, 2)` returns `1`; otherwise `1`.
///
/// # Side effects
/// None; both callees are pure queries.
///
/// # Safety
/// The `0x800643F0`/`0x80064F50` player queries must be valid for `this`.
///
/// # Confidence
/// medium - the two guards and the return values are literal; the meaning of
/// the `0x800643F0`/`0x80064F50` queries is `// inferred:` from their use as
/// player liveness and state tests.
pub unsafe fn b_gpolygon_local_player_can_join(this: usize) -> u32 {
    if platform::call1(0x8006_43F0, this as u32) == 0 {
        return 0;
    }
    if DaBGpolygon::at(this).unk_1a4d0() == 1 && abi_call2!(0x8006_4F50, this, 2) == 1 {
        return 0;
    }
    1
}

/// Moves the actor's pitch between the table value and zero.
///
/// # Original
/// - Ghidra: `FUN_80648260` at `0x80648260` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648260_FUN_80648260.c`
///
/// # Arguments
/// * `this` - the UI actor.
/// * `flags` - packed event word; bits `7..9` select one of four u16 entries in
///   the `0x807C84EC` table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80647E60` with `param_3 = 1`, clears `+0x1A4E8`, sets
/// `+0x1A4EC = 0xBF`, copies `+0x1A4B4` to `+0x1A4CC` and, in phase `0`, sets
/// the shared base flag at `0x80429DD0 + 0x9002C` to `1`, stores the table
/// entry in `+0x1A4DC` and calls the actor's `+0x60` virtual slot `+0x20`.
///
/// # Safety
/// `this` must be live; the `0x807C84EC` table and the shared screen base must
/// be initialised.
///
/// # Confidence
/// medium - every store and call is literal; `0x80647E60` is left as an address
/// call because its 512-byte export was not reconstructed in this pass, and the
/// `+0x1A4DC` role is `// inferred:` from the table lookup.
pub unsafe fn b_gpolygon_move_pitch_toward_table(this: usize, flags: u32) {
    let b_gpolygon = DaBGpolygon::at(this);
    // unknown: 0x80647E60 rewrites the actor's five-word position record.
    abi_call3!(crate::platform::rel(0x8064_7E60), this, flags, 1);
    b_gpolygon.set_unk_1a4e8(0);
    b_gpolygon.set_unk_1a4ec(0xBF);
    crate::game::layouts::RecBGpolygonMovePitchTowardTableThis::at(this as usize).set_unk_1a4cc( crate::game::layouts::RecBGpolygonMovePitchTowardTableThis::at(this as usize).unk_1a4b4());
    if b_gpolygon.unk_1a4d0() == 0 {
        let entry = crate::game::layouts::RecBGpolygonMovePitchTowardTableBlock::at(crate::platform::rel(0x807C_84EC)).unk_0(((flags >> 7) & 6) as usize);
        // observed: the C adds the offset to the symbol address directly.
        DBg::at(platform::read_u32(0x8042_9DD0) as usize).set_unk_9002c(1);
        b_gpolygon.set_unk_1a4dc(entry as u32);
        let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
        let restart = platform::read_u32(vtable + vslot::F_BASE_EXECUTE) as usize;
        abi_call1!(restart, this);
    }
}

/// Arms the upward pitch and schedules the follow-up phase.
///
/// # Original
/// - Ghidra: `FUN_80648300` at `0x80648300` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648300_FUN_80648300.c`
///
/// # Arguments
/// * `this` - the UI actor.
/// * `flags` - packed event word; bits `24..27` scale the stored pitch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80647E60` with `param_3 = 0`, stores `((flags >> 24) & 0xF) * 10`
/// at `+0x1A4F0` and, in phase `0`, sets `+0x1A4BC` from `0x807C8508`, moves the
/// shared screen base height through [`b_gpolygon_publish_height_both_slots`], sets the base flag to
/// `3`, stores `+0x1A4DC = 0x1F` and calls the `+0x60` virtual slot `+0x20`.
///
/// # Safety
/// `this` must be live and the shared screen base initialised.
///
/// # Confidence
/// medium - all constants and stores are literal; the pitch and cooldown roles
/// of `+0x1A4BC`/`+0x1A4DC` are `// inferred:` from the two sibling bodies.
pub unsafe fn b_gpolygon_arm_upward_pitch(this: usize, flags: u32) {
    let b_gpolygon = DaBGpolygon::at(this);
    abi_call3!(crate::platform::rel(0x8064_7E60), this, flags, 0);
    b_gpolygon.set_unk_1a4f0((((flags >> 24) & 0xF) as u16) * 10);
    let lift = platform::read_f32(crate::platform::rel(0x807C_8508));
    if b_gpolygon.unk_1a4d0() == 0 {
        b_gpolygon.set_unk_1a4bc(lift);
        b_gpolygon_publish_height_both_slots((DBaseActor::at(this).pos().y() - lift) as f64, this);
        DBg::at(platform::read_u32(0x8042_9DD0) as usize).set_unk_9002c(3);
        b_gpolygon.set_unk_1a4dc(0x1F);
        let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
        let restart = platform::read_u32(vtable + vslot::F_BASE_EXECUTE) as usize;
        abi_call1!(restart, this);
    }
}

/// Arms the downward pitch and schedules the follow-up phase.
///
/// # Original
/// - Ghidra: `FUN_806483b0` at `0x806483B0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806483b0_FUN_806483b0.c`
///
/// # Arguments
/// * `this` - the UI actor.
/// * `flags` - packed event word, forwarded to `0x80647E60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80647E60` with `param_3 = 0` and, in phase `0`, sets `+0x1A4BC`
/// from `0x807C847C`, moves the base height through [`b_gpolygon_publish_height_both_slots`] and sets
/// the shared base flag to `4`.
///
/// # Safety
/// `this` must be live and the shared screen base initialised.
///
/// # Confidence
/// medium - the guard and every store are literal; the flag value `4` is
/// `// inferred:` as the downward variant of the `3` written by
/// [`b_gpolygon_arm_upward_pitch`].
pub unsafe fn b_gpolygon_arm_downward_pitch(this: usize, flags: u32) {
    let b_gpolygon = DaBGpolygon::at(this);
    abi_call3!(crate::platform::rel(0x8064_7E60), this, flags, 0);
    let drop = platform::read_f32(crate::platform::rel(0x807C_847C));
    if b_gpolygon.unk_1a4d0() == 0 {
        b_gpolygon.set_unk_1a4bc(drop);
        b_gpolygon_publish_height_both_slots((DBaseActor::at(this).pos().y() - drop) as f64, this);
        DBg::at(platform::read_u32(0x8042_9DD0) as usize).set_unk_9002c(4);
        let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
        let restart = platform::read_u32(vtable + vslot::F_BASE_EXECUTE) as usize;
        abi_call1!(restart, this);
    }
}

/// Publishes one height value to both slots of the shared screen base.
///
/// # Original
/// - Ghidra: `FUN_80648440` at `0x80648440` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648440_FUN_80648440.c`
///
/// # Arguments
/// * `value` - new height, passed in a floating-point register.
/// * `this` - the UI actor; `+0x1A4E4` blocks the write while non-zero.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the value as `f32` to `0x80429DD0 + 0x8FEC4` and `+0x8FEC8`.
///
/// # Safety
/// The shared screen base must be writable.
///
/// # Confidence
/// high - the single guard and both stores are literal.
pub unsafe fn b_gpolygon_publish_height_both_slots(value: f64, this: usize) {
    if DaBGpolygon::at(this).unk_1a4e4() != 0 {
        return;
    }
    // observed: the C casts the double argument back to single precision.
    let single = value as f32;
    crate::game::layouts::RecBGpolygonPublishHeightBothSlotsBlock::at(platform::read_u32(0x8042_9DD0) as usize).set_unk_8fec4( single);
    crate::game::layouts::RecBGpolygonPublishHeightBothSlotsBlock::at(platform::read_u32(0x8042_9DD0) as usize).set_unk_8fec8( single);
}

/// Classifies the actor's `+0x1A4F7` byte against the two pad masks.
///
/// # Original
/// - Ghidra: `FUN_80648550` at `0x80648550` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648550_FUN_80648550.c`
///
/// # Arguments
/// * `this` - the UI actor; `+0x1A4F7` is a one-based player slot.
///
/// # Returns
/// `0` for slot `0`, `1` when neither half of the `0x802DD1EC` mask matches,
/// `2` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x802DD1EC` must be the mask query with the same three-argument ABI.
///
/// # Confidence
/// medium - the shifts, masks and return values are literal; the meaning of the
/// two `0x8042A078` words is `// inferred:` as the two halves of the mask.
pub unsafe fn b_gpolygon_classify_pad_byte(this: usize) -> u32 {
    let slot = DaBGpolygon::at(this).unk_1a4f7();
    if slot == 0 {
        return 0;
    }
    // observed: the C reads a 64-bit mask from `0x802DD1EC(0, 1, slot - 1)`.
    let query = crate::platform::guest_fn!(0x802D_D1ECusize, fn(u32, u32, u32) -> u64);
    let mask = query(0, 1, (slot - 1) as u32);
    let low = mask as u32;
    let high = (mask >> 32) as u32;
    let masks = platform::read_u32(0x8042_A078) as usize;
    if SSelectionRecordS::at(masks as usize).hi() & low == 0 && SSelectionRecordS::at(masks).unk_0() & high == 0 {
        1
    } else {
        2
    }
}

/// Ramps the pitch toward its limit and ticks the height sound.
///
/// # Original
/// - Ghidra: `FUN_806485c0` at `0x806485C0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806485c0_FUN_806485c0.c`
///
/// # Arguments
/// * `this` - the UI actor; `+0x1A4F6` selects the rise/fall direction,
///   `+0x1A4B8` the current pitch and `+0x1A4B0` the limit.
/// * `silent` - non-zero suppresses the per-frame sound cue.
///
/// # Returns
/// `1` when the rise reached its limit, `2` when the fall did, `0` otherwise.
///
/// # Side effects
/// Adds or subtracts `+0x1A4B4` from `+0x1A4B8`, clamps it at the limit, and
/// calls the `0x80429D64` driver slot `+0x2C` with cue `0x305` (rising) or
/// `0x306` (falling) while `+0x1A4F9` is clear.
///
/// # Safety
/// The driver at `0x80429D64` and the camera record at `0x80429E00` must be
/// live.
///
/// # Confidence
/// medium - the arithmetic, clamps and cue ids are literal; the driver slot and
/// the `+0x1A4F9` mute flag are `// inferred:`.
pub unsafe fn b_gpolygon_ramp_pitch(this: usize, silent: u32) -> u32 {
    let b_gpolygon = DaBGpolygon::at(this);
    let limit = platform::read_f32(crate::platform::rel(0x807C_850C));
    let cue = |id: u32| {
        let driver = platform::read_u32(0x8042_9D64) as usize;
        let vtable = SVtableObjectS::at(driver as usize).vtable() as usize;
        let play = platform::read_u32(vtable + 0x2C) as usize;
        let height = DBg::at(platform::read_u32(0x8042_9E00) as usize).unk_4c()
            - (b_gpolygon.unk_1a49c() - b_gpolygon.unk_1a4bc());
        abi_call4!(play, driver, id, (height as i32) as i16 as i32, 0);
    };
    if b_gpolygon.unk_1a4f6() == 0 {
        let risen = b_gpolygon.unk_1a4b8() + b_gpolygon.unk_1a4b4();
        b_gpolygon.set_unk_1a4b8(risen);
        if b_gpolygon.unk_1a4b0() <= risen {
            b_gpolygon.set_unk_1a4b8(b_gpolygon.unk_1a4b0());
            return 1;
        }
        if silent == 0 && b_gpolygon.unk_1a4f9() == 0 {
            cue(0x305);
        }
    } else {
        let fallen = b_gpolygon.unk_1a4b8() - b_gpolygon.unk_1a4b4();
        b_gpolygon.set_unk_1a4b8(fallen);
        if fallen < limit {
            b_gpolygon.set_unk_1a4b8(limit);
            return 2;
        }
        if silent == 0 && b_gpolygon.unk_1a4f9() == 0 {
            cue(0x306);
        }
    }
    0
}

/// Spawns the packed-descriptor actor and unpacks its word.
///
/// With `reset` set and a non-zero descriptor nibble, the body picks one of two
/// pre-spawn messages from `0x80429D18`. Otherwise it queries the resource
/// manager `0x8042A078` for the record named by `0x80429D19`, copies the pair,
/// height and scale, then always unpacks the direction nibble (table
/// `0x807C8498`) and the `16.0 *` lane from bits 12..19.
///
/// # Original
/// - Ghidra: `FUN_80647e60` at `0x80647E60` (512 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80647e60_FUN_80647e60.c`
///
/// # Arguments
/// * `this` - actor: message group `+0x394`, record fields `+0x1A488..+0x1A4B8`,
///   height `+0xB0`, flags `+0x1A4F6`/`+0x1A4F7`.
/// * `packed` - descriptor: direction `>>28 & 7`, lane `>>12 & 0xFF`, nibbles
///   `>>20 & 0xF` and `>>24 & 0xF`, sign in the top bit.
/// * `reset` - non-zero selects the reset/prespawn path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes eleven actor fields, posts one of four message strings through the
/// `+0x18` virtual, and calls `0x800E45E0`, `0x800E45B0`, `0x800E45C0`,
/// `0x800E4590`, `0x800E45A0` and `0x80648470`.
///
/// # Safety
/// `this` must be a live actor and the SDA cells must be initialised.
///
/// # Confidence
/// high - the four strings, the 8-entry direction table and every bitfield mask
/// are literal; the 64-bit pair from `0x800E45C0` is stored word for word.
pub unsafe fn b_gpolygon_spawn_packed_actor(this: usize, packed: u32, reset: i32) {
    let b_gpolygon = DaBGpolygon::at(this);
    let base_actor = DBaseActor::at(this);
    let first_flag = platform::read_u8(0x8042_9D18);
    let mut handled = false;
    if reset != 0 && (((packed >> 20) & 0xF) != 0 || ((packed >> 24) & 0xF) != 0) {
        b_gpolygon.set_unk_1a4f7(first_flag);
        let message = if first_flag == 0 {
            crate::platform::rel(0x8082_7DD0)
        } else {
            crate::platform::rel(0x8082_7E10)
        };
        vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, message);
        handled = true;
    }

    if !handled {
        if platform::read_u32(0x8042_9D24) == 0 && platform::read_u32(0x8042_9D20) == 0 {
            vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7D90));
        } else {
            b_gpolygon.set_unk_1a4f7(platform::read_u8(0x8042_9D19));
            let manager = platform::read_u32(0x8042_A078);
            if abi_call2!(0x800E_45E0, manager, platform::read_u8(0x8042_9D19) as u32) != 0 {
                let index = b_gpolygon.unk_1a4f7() as u32;
                let kind = abi_call2!(0x800E_45B0, manager, index);
                b_gpolygon.set_unk_1a4f6(kind as u8);
                // observed: 0x800E45C0 returns `r3:r4`; the pair is stored as
                // two separate words at +0x1A490/+0x1A494.
                let pair_function = crate::platform::guest_fn!(0x800E_45C0usize, fn(u32, u32) -> u64);
                let pair = pair_function(manager, index);
                b_gpolygon.set_unk_1a490((pair >> 32) as u32);
                b_gpolygon.set_unk_1a494(pair as u32);
                let height = call_u32x2_f32(0x800E_4590, manager, index);
                base_actor.pos().set_y(height);
                let scale = call_u32x2_f32(0x800E_45A0, manager, index);
                b_gpolygon.set_unk_1a4b8(scale);
                b_gpolygon.set_unk_1a49c(base_actor.pos().y() + scale);
                call_f32_u32(crate::platform::rel(0x8064_8470), b_gpolygon.unk_1a49c(), this as u32); // f1 = the +0x1A49C just stored
            }
            vmethod1(this + DaBGpolygon::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_7D50));
        }
    }

    let direction =
        crate::game::layouts::RecBGpolygonSpawnPackedActorBlock::at(crate::platform::rel(0x807C_8498)).unk_0(((packed >> 28) & 7) as usize);
    b_gpolygon.set_unk_1a4b4(if (packed as i32) < 0 { -direction } else { direction },
    );
    b_gpolygon.set_unk_1a4b0(platform::read_f32(crate::platform::rel(0x807C_84D8)) * ((packed >> 12) & 0xFF) as f32);
    b_gpolygon.set_unk_1a48c(platform::read_u32(0x8042_9D24));
    b_gpolygon.set_unk_1a488(platform::read_u32(0x8042_9D20));
}

// ---------------------------------------------------------------------------
// Wave 153: `0x8064` planner bucket
// ---------------------------------------------------------------------------

/// Shifts a 64-bit accumulator one bit toward a two-word input scan mask.
///
/// The object keeps a 64-bit word in `{hi = +0x358, lo = +0x35C}` and two scan
/// masks `{+0x1A490, +0x1A494}` together with the two input words
/// `{+0x1A488, +0x1A48C}`. The body compares the live bit of each mask with the
/// corresponding input word; when a mask bit is set and the global selection
/// word agrees it shifts the 64-bit word left and latches `+0x1A4F6 = 1`, when
/// the mask agrees but the selection does not it shifts right and latches
/// `0xFF`. Otherwise it shifts the two-word input left and retries until the
/// input is zero or exceeds the accumulator.
///
/// # Original
/// - Ghidra: `FUN_80648770` at `0x80648770` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648770_FUN_80648770.c`
///
/// # Arguments
/// * `this` - the owner of the `0x1A4xx` state block; only the fields above are
///   touched.
///
/// # Returns
/// Nothing; every path ends in `blr`.
///
/// # Side effects
/// Writes `+0x1A490`, `+0x1A494`, `+0x358`, `+0x35C` and `+0x1A4F6`.
///
/// # Safety
/// `this` must be live and `[0x8042A078]` is dereferenced as a two-word pointer.
///
/// # Confidence
/// medium - every shift, mask and store is literal (`rlwinm`/`rlwimi` give the
/// 64-bit shift pair exactly), but the roles of the two masks, the 64-bit word
/// and the `0x8042A078` selection record are `// unknown:`, so only the data flow
/// is provable.
pub unsafe fn b_gpolygon_shift_scan_mask(this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    // unknown: [0x8042A078] is a main.dol pointer to a two-word selection record.
    let selection = platform::read_u32(0x8042_A078) as usize;
    let mut input_hi = b_gpolygon.unk_1a488();
    let mut input_lo = b_gpolygon.unk_1a48c();

    loop {
        let mask_lo = b_gpolygon.unk_1a490();
        let mask_hi = b_gpolygon.unk_1a494();

        if (mask_lo & input_hi) | (mask_hi & input_lo) == 0 {
            let sel_lo = SSelectionRecordS::at(selection).unk_0();
            let sel_hi = SSelectionRecordS::at(selection as usize).hi();
            if (input_hi & sel_lo) | (input_lo & sel_hi) != 0 {
                // Mask bit set and selection agrees: shift the 64-bit word left.
                let hi = crate::game::layouts::RecBGpolygonShiftScanMaskThis::at(this as usize).unk_358();
                let lo = b_gpolygon.unk_35c();
                b_gpolygon.set_unk_1a490(mask_lo | input_hi);
                b_gpolygon.set_unk_1a494(mask_hi | input_lo);
                b_gpolygon.set_unk_35c(lo << 1);
                crate::game::layouts::RecBGpolygonShiftScanMaskThis::at(this as usize).set_unk_358( (hi << 1) | (lo >> 31));
                b_gpolygon.set_unk_1a4f6(1);
                return;
            }
        } else {
            let sel_lo = SSelectionRecordS::at(selection).unk_0();
            let sel_hi = SSelectionRecordS::at(selection as usize).hi();
            if (input_hi & sel_lo) | (input_lo & sel_hi) == 0 {
                // Mask bit set but selection disagrees: shift the word right.
                let hi = crate::game::layouts::RecBGpolygonShiftScanMaskThis::at(this as usize).unk_358();
                let lo = b_gpolygon.unk_35c();
                b_gpolygon.set_unk_1a490(mask_lo ^ input_hi);
                b_gpolygon.set_unk_1a494(mask_hi ^ input_lo);
                crate::game::layouts::RecBGpolygonShiftScanMaskThis::at(this as usize).set_unk_358( hi >> 1);
                b_gpolygon.set_unk_35c((lo >> 1) | (hi << 31));
                b_gpolygon.set_unk_1a4f6(0xFF);
                return;
            }
        }

        // Shift the two-word input left one bit; a zero result ends the scan.
        let next_lo = input_lo << 1;
        let next_hi = (input_hi << 1) | (input_lo >> 31);
        if next_hi == 0 && next_lo == 0 {
            return;
        }
        input_lo = next_lo;
        input_hi = next_hi;

        // observed: the multiword `subfc`/`subfe` chain returns when the shifted
        // input is greater than the accumulator.
        let hi = crate::game::layouts::RecBGpolygonShiftScanMaskThis::at(this as usize).unk_358();
        let lo = b_gpolygon.unk_35c();
        let input = ((input_hi as u64) << 32) | input_lo as u64;
        let current = ((hi as u64) << 32) | lo as u64;
        if input > current {
            return;
        }
    }
}

/// Projects the unnamed UI actor's marker position and publishes its screen pair.
///
/// Snapshots the height `+0xB0` into `+0x1A49C`, copies the shared screen base
/// height `[0x80429DD0] + 0x8FE64` into `+0xAC`, and picks the depth `+0xB4`
/// and `+0x1A4A0` from `0x807C846C` (`6016.0`), `0x807C8470` (`7100.0`) or
/// `0x807C8474` (`4.0`) according to the state byte `+0x1A4FA`. It then feeds
/// the height to [`b_gpolygon_publish_height_both_slots`], builds a stack copy of `(+0xAC, +0xB0, +0xB4)`,
/// derives the screen-space pair `+0x1A4C0`/`+0x1A4C4`, and - while the
/// `+0x1A4D8` guard is clear - shifts the copy and `+0x1A4C4` down by `8.0`
/// (`0x807C847C`) and submits the pairs to `0x800EAA00`/`0x800EBBE0`.
///
/// # Original
/// - Ghidra: `FUN_80648060` at `0x8064_8060` (504 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648060_FUN_80648060.c`
///
/// # Arguments
/// * `this` - unnamed `0x1A500`-byte UI actor (`+0xAC`/`+0xB0`/`+0xB4` marker,
///   `+0x1A49C` snapshot, `+0x1A4A0` depth, `+0x1A4C0`/`+0x1A4C4` screen pair,
///   `+0x1A4D0` phase, `+0x1A4D8` guard, `+0x1A4F9` mode byte, `+0x1A4FA`
///   state byte, `+0x3D0`/`+0x514` rendering nodes).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes eleven words/bytes of the actor, calls [`b_gpolygon_publish_height_both_slots`] and the two
/// projection helpers with a shared three-float stack vector.
///
/// # Safety
/// `this` must be live, `[0x80429DD0]` must hold the screen base, and the two
/// node blocks at `+0x3D0`/`+0x514` must be initialised.
///
/// # Confidence
/// medium - every offset, branch and constant is literal: `0x807C846C=6016.0`,
/// `0x807C8470=7100.0`, `0x807C8474=4.0`, `0x807C847C=8.0`, `0x807C84D8=16.0`
/// and `0x807C84E8=8800.0`, all read from the image. The single soft spot is
/// the fifth argument of `0x800EAA00`: for state bytes `>= 7` the raw code
/// branches to the call with `r29` never assigned, so the register is
/// caller-live-in garbage; the body models that unreachable arm as `0`.
pub unsafe fn b_gpolygon_project_marker_to_screen(this: usize) {
    b_gpolygon_project_marker_to_screen_with_r29(this, 0);
}

/// States above six keep the caller's alpha in r29.
///
/// # Safety
/// The actor, screen and rendering nodes must be live as in the single-argument entry.
pub unsafe fn b_gpolygon_project_marker_to_screen_with_r29(this: usize, r29: u32) {
    let b_gpolygon = DaBGpolygon::at(this);
    let base_actor = DBaseActor::at(this);
    let screen = platform::read_u32(0x8042_9DD0) as usize;
    let state = b_gpolygon.unk_1a4fa();

    base_actor.pos().set_x(DBg::at(screen as usize).area_left());
    b_gpolygon.set_unk_1a49c(base_actor.pos().y());

    // observed: `addi r0,r6,251` + `rlwinm ...,24,31` + `cmpli 1` selects 5/6.
    let depth = if state == 4 {
        platform::read_f32(crate::platform::rel(0x807C_8474)) // 4.0
    } else if state == 5 || state == 6 {
        platform::read_f32(crate::platform::rel(0x807C_8470)) // 7100.0
    } else {
        platform::read_f32(crate::platform::rel(0x807C_846C)) // 6016.0
    };
    b_gpolygon.set_unk_1a4a0(depth);
    base_actor.pos().set_z(depth);

    call_f32_u32(
        platform::rel(0x8064_8440),
        b_gpolygon.unk_1a49c(),
        this as u32,
    );

    // observed: one stack vector shared by both projection calls.
    let mut local = crate::platform::GuestLocal::at_frame(
        8,
        [
            base_actor.pos().x(),
            base_actor.pos().y(),
            base_actor.pos().z(),
        ],
    );

    let screen = platform::read_u32(0x8042_9DD0) as usize;
    let drop =
        DBg::at(screen).area_bottom() - platform::read_f32(crate::platform::rel(0x807C_84D8)); // 16.0
    let shifted = base_actor.pos().y() - drop;
    b_gpolygon.set_unk_1a4c4(shifted);
    b_gpolygon.set_unk_1a4c0(
        DBg::at(screen as usize).area_right() - DBg::at(screen as usize).area_left(),
    );

    if b_gpolygon.unk_1a4d8() == 0 {
        let gap = platform::read_f32(crate::platform::rel(0x807C_847C)); // 8.0
        b_gpolygon.set_unk_1a4c4(shifted - gap);
        local[1] -= gap;
    } else if b_gpolygon.unk_1a4fa() == 1 {
        b_gpolygon.set_unk_1a4fa(0);
    }

    // observed: `bVar1 < 2` -> 15, states 2/3/4 -> 255, 5 -> 50, 6 -> 45.
    let state = b_gpolygon.unk_1a4fa();
    let alpha: u32 = if state < 2 {
        0xF
    } else if state < 5 {
        0xFF
    } else if state == 5 {
        0x32
    } else if state == 6 {
        0x2D
    } else {
        r29
    };

    call_f32x2_u32x4(
        0x800E_AA00,
        b_gpolygon.unk_1a4c0(),
        b_gpolygon.unk_1a4c4(),
        (this + DaBGpolygon::OFFSET_UNK_3D0) as u32,
        local.as_ptr() as u32,
        alpha,
        b_gpolygon.unk_1a4fa() as u32,
    );

    if b_gpolygon.unk_1a4d8() == 0 {
        call_f32_u32x4(
            0x800E_BBE0,
            platform::read_f32(crate::platform::rel(0x807C_84E8)), // 8800.0
            (this + DaBGpolygon::OFFSET_UNK_514) as u32,
            local.as_ptr() as u32,
            crate::game::layouts::RecBGpolygonProjectMarkerToScreenThis::at(this as usize)
                .unk_1a4d0(),
            b_gpolygon.unk_1a4f9() as u32,
        );
    }
}

/// Advances a wrapped halfword sample and returns its scaled sine.
///
/// Adds `0x200` to the signed halfword at `+0x1A4EA`, stores the low halfword
/// back, widens it (through the `sth`/`psq_l ...,1,3` GQR3 path, i.e. an
/// unsigned 16-bit sample), scales it by `1/256` and pushes it through the sine
/// helper at `0x80237BD0`; the result is multiplied by `4.0`.
///
/// # Original
/// - Ghidra: `FUN_80648710` at `0x80648710` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648710_FUN_80648710.c`
///
/// # Arguments
/// * `this` - owner of the phase halfword at `+0x1A4EA` (one of the unbounded
///   UI actors of the `0x8064xxxx` bucket).
///
/// # Returns
/// The sine helper's result for `sample / 256`, scaled by `4.0`; `sample` is the
/// updated unsigned halfword.
///
/// # Side effects
/// Writes the updated halfword back to `+0x1A4EA`.
///
/// # Safety
/// `this + 0x1A4EA` must be readable and writable.
///
/// # Confidence
/// high - the `lha`/`addi 0x200`/`sth` triple, the GQR3 unsigned-16 sample, the
/// `0x807C8510 = 0.00390625` scale and the `0x807C8474 = 4.0` scale are literal.
/// Only the low halfword survives the `sth`, so the signed load is modelled as
/// `read_u16(..) + 0x200` (same reduction as `da_ship_gear_execute_ride`).
pub unsafe fn b_gpolygon_advance_sine_sample(this: usize) -> f32 {
    let b_gpolygon = DaBGpolygon::at(this);
    // observed: `lha 0xffffa4ea(r4)` with r4 = this + 0x20000, then `addi 0x200`
    // and `sth` back; both addresses resolve to this + 0x1A4EA.
    let sample = b_gpolygon.unk_1a4ea().wrapping_add(0x200);
    b_gpolygon.set_unk_1a4ea(sample);
    // observed: `sth` to the stack then `psq_l f1,0x0(r5),1,3` with
    // GQR3 = 0x00050005: the stored halfword as an unsigned 16-bit sample.
    let phase = platform::read_f32(crate::platform::rel(0x807C_8510)) * sample as f32;
    let sine = f32_of_f32(0x8023_7BD0, phase);
    platform::read_f32(crate::platform::rel(0x807C_8474)) * sine
}

/// Publishes a bob height to the shared screen base and the `+0x504` panel.
///
/// Stores `value - offset` at `+0x4CC`, where `offset` is `0.0` normally and
/// `8.0` (plus a `+0xD784` copy of `value`) while `+0x1A4D8` is zero. It then
/// writes `+0x504 = [+0x1A4C4] + ((value - offset) - ([+0x1A4A8] - offset))`.
/// When `+0x1A4E4` is zero it either shifts the shared scene timer
/// `[0x80429DD0] + 0x8FEC4/+0x8FEC8`, or hands `([+0x1A4C0],
/// 16.0 + [+0x1A4C4] + (value - [+0x1A4A8]), [+0x1A4D4])` and the
/// `(x, value, z)` point to `0x800EBBA0`.
///
/// # Original
/// - Ghidra: `FUN_80648470` at `0x80648470` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80648470_FUN_80648470.c`
///
/// # Arguments
/// * `value` - single-precision height. Ghidra types it `double` only because
///   the callee is unprototyped; the body opens with `fsubs` and every caller
///   (including `da_b_gpolygon_execute_state_switch_auto_scr_down_wait`, `da_b_gpolygon_execute_state_switch_auto_scr_up_move`, `da_b_gpolygon_execute_state_switch_auto_scr_reserve_down`) hands over a
///   single-precision `f1`.
/// * `this` - bob actor; offset selector `+0x1A4D8`, gates `+0x1A4D0`/
///   `+0x1A4E4`, and source floats `+0x1A4A8`/`+0x1A4C0`/`+0x1A4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xD784`, `+0x4CC`, `+0x504`, the shared scene timer pair, and may
/// call `0x800EBBA0`.
///
/// # Safety
/// `this` must be live; `[0x80429DD0]` must be a valid scene pointer whenever
/// `+0x1A4E4` is zero; `[0x8042A100]` must be the panel manager.
///
/// # Confidence
/// high - the `0xD784` conditional store, the `8.0` (`0x807C847C`) offset, the
/// two `fsubs`/`fadds` pairs, the `16.0` (`0x807C84D8`) term, the
/// `0x8FEC4`/`0x8FEC8` swap and the five-argument `0x800EBBA0` call
/// (`f1 = [+0x1A4C0]`, `f2`, `r3 = [0x8042A100]`, `r4 = &{x, value, z}`,
/// `r5 = [+0x1A4D4]`) are all explicit.
pub unsafe fn b_gpolygon_publish_bob_height(value: f32, this: usize) {
    let b_gpolygon = DaBGpolygon::at(this);
    let base_actor = DBaseActor::at(this);
    let mut offset = platform::read_f32(crate::platform::rel(0x807C_850C)); // 0.0
    if crate::game::layouts::RecBGpolygonPublishBobHeightThis::at(this as usize).unk_1a4d8() == 0 {
        b_gpolygon.set_unk_d784(value);
        offset = platform::read_f32(crate::platform::rel(0x807C_847C)); // 8.0
    }

    let delta = value - offset;
    b_gpolygon.set_unk_4cc(delta);
    b_gpolygon.set_unk_504(b_gpolygon.unk_1a4c4()
            + (delta - (b_gpolygon.unk_1a4a8() - offset)),
    );

    if crate::game::layouts::RecBGpolygonPublishBobHeightThis::at(this as usize).unk_1a4e4() != 0 {
        return;
    }
    if crate::game::layouts::RecBGpolygonPublishBobHeightThis::at(this as usize).unk_1a4d0() == 0 {
        let scene = platform::read_u32(0x8042_9DD0) as usize;
        DBg::at(scene as usize).set_unk_8fec8(DBg::at(scene as usize).unk_8fec4());
        crate::game::layouts::RecBGpolygonPublishBobHeightScene::at(scene as usize).set_unk_8fec4( value);
    } else {
        // observed: stack record is { +0xAC, value, +0xB4 } at `r1+8`.
        let mut point = crate::platform::GuestLocal::new( [
            base_actor.pos().x(),
            value,
            base_actor.pos().z(),
        ]);
        // observed: `fadds` order is `16.0 + ([+0x1A4C4] + (value - [+0x1A4A8]))`.
        let y = 16.0 + (b_gpolygon.unk_1a4c4()
            + (value - b_gpolygon.unk_1a4a8()));
        call_f32x2_u32x3(
            0x800E_BBA0,
            b_gpolygon.unk_1a4c0(),
            y,
            platform::read_u32(0x8042_A100),
            point.as_mut_ptr() as u32,
            b_gpolygon.unk_1a4d4(),
        );
    }
}


/// Destroys a screen object that owns a large inline array at `+0x48`.
///
/// Runs the `0x802DCA98` array destructor over `0x1130` records of `0x0C`
/// bytes with the shared element destructor `0x80601CD0`, then runs the
/// `0x8016A030` object teardown and optionally frees the storage. The owning
/// class is not identified: no static caller or descriptor survives in the
/// exports.
///
/// # Original
/// - Ghidra: `FUN_80646CD0` at `0x80646CD0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646cd0_FUN_80646cd0.c`
///
/// # Arguments
/// * `this` - screen storage; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys `0x1130` records at `+0x48`, runs the object teardown and frees.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the array shape, both calls and the free gate are literal; only the
/// class name is unknown.
pub unsafe fn b_gpolygon_destroy_screen_object(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x802DCA98 is the inline-array destructor; 0x80601CD0 is the
        // 0x0C-byte element destructor, also used at 0x806B6DE0 / 0x8070F270.
        abi_call4!(0x802D_CA98, this + DaBGpolygon::OFFSET_UNK_48, crate::platform::rel(0x8060_1CD0u32), 0x0C, 0x1130);
        abi_call2!(0x8016_A030, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80646c90` at `0x80646C90` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646c90_FUN_80646c90.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn b_gpolygon_destructor_a(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test, so -1 skips the release.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}
