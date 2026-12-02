//! `daBGpolygon_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
/// call are literal (Ghidra prints the shifts one nibble late; the raw
/// `rlwinm 16,28,31` / `rlwinm 12,28,31` at `0x8064902c..0x80649030` were used).
pub unsafe fn fn_80649010(this: usize) {
    let flags = platform::read_u32(this + 4);
    let low = (((flags >> 16) & 0xF) as u16).wrapping_mul(0x3C);
    platform::write_u16(this + 0x1A4F2, low);
    platform::write_u16(this + 0x1A4EE, low);
    let high = (((flags >> 20) & 0xF) as u16).wrapping_mul(0x3C);
    platform::write_u16(this + 0x1A4F0, high);

    let state = abi_call1!(crate::platform::rel(0x8064_8550), this);
    platform::write_u32(this + 0x1A4E0, state);
    let holder = platform::read_u32(0x8042_9D40) as usize;
    platform::write_u32(holder + 0x2C, 0);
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
pub unsafe fn fn_80648cb0(this: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_8510)); // 1/256
    match platform::read_u16(this + 0x1A4E8) as i16 {
        0 => {
            let counter = platform::read_u16(this + 0x1A4EC);
            let index = (counter >> 5) as usize;
            // observed: 0x807C8518 = 01 01 FF FF 01 FF FF 01 (four s8 pairs).
            let a = platform::read_u8(crate::platform::rel(0x807C_8518) + 2 * index) as i8 as f32;
            let b = platform::read_u8(crate::platform::rel(0x807C_8519) + 2 * index) as i8 as f32;
            let velocity_scale = platform::read_f32(crate::platform::rel(0x807C_8524)); // 1/64
            let delta = platform::read_f32(this + 0x1A4B4) * velocity_scale * a;
            let velocity = platform::read_f32(this + 0x1A4CC) + delta;
            platform::write_f32(this + 0x1A4CC, velocity);

            let mut offset = velocity * b;
            if platform::read_u8(this + 0x1A4F6) != 0 {
                offset = -offset;
            }
            if index != 0 {
                offset *= platform::read_f32(crate::platform::rel(0x807C_8484)); // 0.5
            }
            let total = platform::read_f32(this + 0x1A4B8) + offset;
            platform::write_f32(this + 0x1A4B8, total);
            platform::write_f32(this + 0x1A49C, platform::read_f32(this + 0xB0) + total);
            call_f32_u32(crate::platform::rel(0x8064_8470), platform::read_f32(this + 0x1A49C), this as u32); // f1 = the +0x1A49C just stored

            let next = counter.wrapping_sub(1);
            platform::write_u16(this + 0x1A4EC, next);
            if next == 0 {
                platform::write_u16(this + 0x1A4E8, 1);
            }
        }
        1 => {
            let limit = abi_call2!(crate::platform::rel(0x8064_85C0), this, 1u32);
            if limit == 2 {
                platform::write_u8(this + 0x1A4F6, 0);
                platform::write_u16(this + 0x1A4EE, platform::read_u16(this + 0x1A4F2));
            } else if limit == 1 {
                platform::write_u8(this + 0x1A4F6, 1);
                platform::write_u16(this + 0x1A4EE, platform::read_u16(this + 0x1A4F0));
            }
            if limit != 0 {
                platform::write_f32(this + 0x1A4C8, platform::read_f32(crate::platform::rel(0x807C_847C))); // 8.0
                platform::write_u16(this + 0x1A4E8, 2);
            }
            platform::write_f32(
                this + 0x1A49C,
                platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8),
            );
            call_f32_u32(crate::platform::rel(0x8064_8470), platform::read_f32(this + 0x1A49C), this as u32); // f1 = the +0x1A49C just stored
        }
        2 => {
            // observed: `(counter & 0x7F) << 9` halfword, then `* 1/256`.
            let raw = (platform::read_u16(this + 0x1A4EC) << 9) as u16;
            let sine = f32_of_f32(0x8023_7BD0, raw as f32 * scale);
            let amplitude = platform::read_f32(this + 0x1A4C8);
            platform::write_f32(
                this + 0x1A49C,
                amplitude * sine
                    + platform::read_f32(this + 0xB0)
                    + platform::read_f32(this + 0x1A4B8),
            );
            call_f32_u32(crate::platform::rel(0x8064_8470), platform::read_f32(this + 0x1A49C), this as u32); // f1 = the +0x1A49C just stored
            self::bob_update_counter(this);

            let decay = if platform::read_u16(this + 0x1A4F4) != 0 {
                platform::read_f32(crate::platform::rel(0x807C_852C)) // 0.125
            } else {
                platform::read_f32(crate::platform::rel(0x807C_8528)) // 0.03125
            };
            let next = amplitude - decay;
            platform::write_f32(this + 0x1A4C8, next);
            if next <= platform::read_f32(crate::platform::rel(0x807C_8508)) {
                // 3.0
                platform::write_u16(this + 0x1A4E8, 3);
            }
        }
        3 => {
            let hold = platform::read_u16(this + 0x1A4EE);
            if hold != 0 {
                platform::write_u16(this + 0x1A4EE, hold.wrapping_sub(1));
            } else if (platform::read_u16(this + 0x1A4EC) & 0x7F) == 0 {
                platform::write_f32(this + 0x1A4CC, platform::read_f32(this + 0x1A4B4));
                platform::write_u16(this + 0x1A4EC, 0x3F);
                platform::write_u16(this + 0x1A4E8, 0);
                return;
            }

            let raw = (platform::read_u16(this + 0x1A4EC) << 9) as u16;
            let sine = f32_of_f32(0x8023_7BD0, raw as f32 * scale);
            platform::write_f32(
                this + 0x1A49C,
                platform::read_f32(crate::platform::rel(0x807C_8508)) * sine
                    + platform::read_f32(this + 0xB0)
                    + platform::read_f32(this + 0x1A4B8),
            );
            call_f32_u32(crate::platform::rel(0x8064_8470), platform::read_f32(this + 0x1A49C), this as u32); // f1 = the +0x1A49C just stored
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
/// role of the driver slot are inferred from the sibling `fn_806485c0`.
pub unsafe fn fn_806488e0(this: usize) {
    let height = platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8);
    platform::write_f32(this + 0x1A49C, height);

    let countdown = platform::read_u16(this + 0x1A4F0);
    if countdown != 0 {
        platform::write_u16(this + 0x1A4F0, countdown.wrapping_sub(1));
        return;
    }

    let camera = platform::read_u32(0x8042_9E00) as usize;
    // observed: the raw words load the pointer stored at 0x80429DD0 and add
    // 0x9002C to it; the mode byte lives in that shared screen base.
    let screen = platform::read_u32(0x8042_9DD0) as usize;
    let speed = platform::read_f32(this + 0x1A4B4);
    let mut fast = false;
    if platform::read_u8(screen + 0x9002C) == 3 && speed != 0.0 && speed > 0.0 {
        let limit = (platform::read_f32(camera + 0x3C) - platform::read_f32(camera + 0x44))
            - platform::read_f32(crate::platform::rel(0x807C_847C)); // 8.0
        if height < limit {
            fast = true;
        }
    }

    call_f32_u32(
        crate::platform::rel(0x8064_8470),
        platform::read_f32(this + 0x1A49C) - platform::read_f32(this + 0x1A4BC),
        this as u32,
    );

    if fast {
        let delta = platform::read_f32(crate::platform::rel(0x807C_8514)) * platform::read_f32(this + 0x1A4B4);
        platform::write_f32(this + 0x1A4B8, platform::read_f32(this + 0x1A4B8) + delta);
    } else {
        platform::write_f32(
            this + 0x1A4B8,
            platform::read_f32(this + 0x1A4B8) + platform::read_f32(this + 0x1A4B4),
        );
    }

    if platform::read_u8(screen + 0x9002C) == 3 && platform::read_f32(this + 0x1A4B4) != 0.0 {
        let driver = platform::read_u32(0x8042_9D64) as usize;
        let vtable = platform::read_u32(driver) as usize;
        let play = platform::read_u32(vtable + 0x2C) as usize;
        let cue_height = platform::read_f32(camera + 0x4C)
            - (platform::read_f32(this + 0x1A49C) - platform::read_f32(this + 0x1A4BC));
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
/// In direction `0` runs [`fn_80648770`]; in direction `1` adds the step and
/// clamps at `|+0x1A4B0|`; otherwise subtracts the step and clamps at
/// `0x807C850C` (`0.0`), releasing [`fn_80648770`] once the latch clears.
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
/// [`fn_806485c0`]); `0x8042A078` is the low half of the `0x8042A078`/
/// `0x8042A07C` mask and is passed as the first integer argument.
pub unsafe fn fn_80648aa0(this: usize) {
    let limit = platform::read_f32(crate::platform::rel(0x807C_850C));
    let cue = |id: u32| {
        let driver = platform::read_u32(0x8042_9D64) as usize;
        let vtable = platform::read_u32(driver) as usize;
        let play = platform::read_u32(vtable + 0x2C) as usize;
        let camera = platform::read_u32(0x8042_9E00) as usize;
        let height = platform::read_f32(camera + 0x4C)
            - (platform::read_f32(this + 0x1A49C) - platform::read_f32(this + 0x1A4BC));
        abi_call4!(play, driver, id, (height as i32) as i16 as i32, 0);
    };

    if platform::read_u8(this + 0x1A4F6) == 0 {
        fn_80648770(this);
    } else if platform::read_u8(this + 0x1A4F6) == 1 {
        let risen = platform::read_f32(this + 0x1A4B8) + platform::read_f32(this + 0x1A4B4);
        platform::write_f32(this + 0x1A4B8, risen);
        if platform::read_f32(this + 0x1A4B0) <= risen.abs() {
            platform::write_f32(this + 0x1A4B8, platform::read_f32(this + 0x1A4B0));
            platform::write_u8(this + 0x1A4F6, 0);
        }
        if platform::read_u8(this + 0x1A4F9) == 0 {
            cue(0x305);
        }
    } else {
        let fallen = platform::read_f32(this + 0x1A4B8) - platform::read_f32(this + 0x1A4B4);
        platform::write_f32(this + 0x1A4B8, fallen);
        if fallen <= limit {
            platform::write_f32(this + 0x1A4B8, limit);
            platform::write_u8(this + 0x1A4F6, 0);
        }
        if platform::read_u8(this + 0x1A4F9) == 0 {
            cue(0x306);
        }
        if platform::read_u8(this + 0x1A4F6) != 0 {
            fn_80648770(this);
        }
    }

    platform::write_f32(
        this + 0x1A49C,
        platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8),
    );
    call_f32_u32(crate::platform::rel(0x8064_8470), platform::read_f32(this + 0x1A49C), this as u32); // f1 = the +0x1A49C just stored
    call_f32x2_u32x6(
        0x800E_4550,
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0x1A4B8),
        platform::read_u32(0x8042_A078),
        platform::read_u8(this + 0x1A4F7) as u32,
        (platform::read_u8(this + 0x1A4F6) as i8 as i32) as u32,
        (this + 0x20000) as u32,
        platform::read_u32(this + 0x1A490),
        platform::read_u32(this + 0x1A494),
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
pub unsafe fn fn_80649190(this: usize) {
    let step = platform::read_f32(crate::platform::rel(0x807C_8484)) * platform::read_f32(this + 0x1A4B4); // 0.5
    let mut offset = platform::read_f32(this + 0x1A4B8) - step;
    platform::write_f32(this + 0x1A4B8, offset);
    let mut clamped = false;
    if offset < platform::read_f32(crate::platform::rel(0x807C_8538)) {
        // -8.0 floor; the raw words reload `+0x1A4B8` for the tail additions.
        offset = platform::read_f32(crate::platform::rel(0x807C_8538));
        platform::write_f32(this + 0x1A4B8, offset);
        clamped = true;
    }
    let height = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || fn_80648710(this))
        + (platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8));
    call_f32_u32(crate::platform::rel(0x8064_8470), height, this as u32);
    if clamped {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7E90));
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
pub unsafe fn fn_80649380(this: usize) {
    let height = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || fn_80648710(this))
        + (platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8));
    call_f32_u32(crate::platform::rel(0x8064_8470), height, this as u32);

    if abi_call1!(crate::platform::rel(0x8064_8550), this) == 2 {
        let hold = platform::read_u16(this + 0x1A4EE);
        if hold != 0 {
            platform::write_u16(this + 0x1A4EE, hold - 1);
        }
        if platform::read_u16(this + 0x1A4EE) == 0 {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7F10));
        }
    } else {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7F50));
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
pub unsafe fn fn_80649560(this: usize) {
    let latch = abi_call2!(crate::platform::rel(0x8064_85C0), this, 1u32);
    let height = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || fn_80648710(this))
        + (platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8));
    call_f32_u32(crate::platform::rel(0x8064_8470), height, this as u32);
    if latch == 2 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7E10));
    }
}

/// Advances the bob height with [`fn_80648710`]'s sine and re-publishes it.
///
/// Computes `phase + ([+0xB0] + [+0x1A4B8])`, passes it to [`fn_80648470`],
/// and then, when [`fn_80648550`] reports mode `2`, decrements the `+0x1A4EE`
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
/// Advances `+0x1A4EA` (through `fn_80648710`), writes `+0x4CC`/`+0x504`
/// (through `fn_80648470`), decrements `+0x1A4EE`, may dispatch the `+0x18`
/// slot, and writes `+0x1A4E0`.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable slot `+0x18` must be callable.
///
/// # Confidence
/// high - the `fadds`/`fadds` chain, the `cmpi 2`, the `addi -1` on the
/// halfword, the `cmpi 1`/`cmpi 0` pair (both lead to the same
/// `0x80827E50` call), and the final store are literal. The `+0x394` dispatch
/// matches the `vmethod1` shape already used by `fn_8063d260`.
pub unsafe fn fn_80649090(this: usize) {
    let phase = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || fn_80648710(this));
    let value = phase + (platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8));
    crate::platform::in_frame(crate::platform::rel(0x8064_8470u32), || fn_80648470(value, this));

    if crate::platform::in_frame(crate::platform::rel(0x8064_8550u32), || fn_80648550(this)) == 2 {
        let countdown = platform::read_u16(this + 0x1A4EE);
        if countdown != 0 {
            platform::write_u16(this + 0x1A4EE, countdown - 1);
        }
        // observed: both arms call the same descriptor; fold to one test.
        if platform::read_u32(this + 0x1A4E0) == 1
            || platform::read_u16(this + 0x1A4EE) == 0
        {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7E50));
        }
    }
    let mode = crate::platform::in_frame(crate::platform::rel(0x8064_8550u32), || fn_80648550(this));
    platform::write_u32(this + 0x1A4E0, mode);
}

/// Steps the `+0x1A4B8` height once and re-publishes it, with the mode dispatch.
///
/// Runs [`fn_806485c0`] with `silent = 1`, advances the height through
/// [`fn_80648710`] and [`fn_80648470`], and then, when [`fn_80648550`] reports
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
/// Writes `+0x1A4B8` (through `fn_806485c0`), `+0x4CC`/`+0x504` (through
/// `fn_80648470`), and may dispatch one `+0x18` state descriptor.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable slot `+0x18` must be callable.
///
/// # Confidence
/// high - the `li r4,1` before `0x806485C0`, the `cmpi 2`/`cmpi 1` nesting,
/// the two descriptors `0x80827ED0`/`0x80827F50`, and the folded
/// `fcmpo`+`cror` test `0.0 <= [+0x1A4B8]` are literal.
pub unsafe fn fn_80649280(this: usize) {
    let stepped = crate::platform::in_frame(crate::platform::rel(0x8064_85C0u32), || fn_806485c0(this, 1));
    let phase = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || fn_80648710(this));
    let value = phase + (platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8));
    crate::platform::in_frame(crate::platform::rel(0x8064_8470u32), || fn_80648470(value, this));

    if crate::platform::in_frame(crate::platform::rel(0x8064_8550u32), || fn_80648550(this)) == 2 {
        if stepped == 1 {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7ED0));
        }
    } else if platform::read_f32(crate::platform::rel(0x807C_850C)) <= platform::read_f32(this + 0x1A4B8) {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7F50));
    }
}

/// Ramps the `+0x1A4B8` height by half `+0x1A4B4` and clamps it at `+0x1A4B0`.
///
/// Computes `+0x1A4B8 + 0.5 * +0x1A4B4` in double precision, rounds to single,
/// and clamps it to `8.0 + +0x1A4B0`. It then re-publishes the height through
/// [`fn_80648710`] and [`fn_80648470`], and fires the `+0x394` slot `+0x18`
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
/// Writes `+0x1A4B8`, `+0x4CC`/`+0x504` (through `fn_80648470`), and may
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
pub unsafe fn fn_80649460(this: usize) {
    let limit = platform::read_f32(crate::platform::rel(0x807C_847C)) + platform::read_f32(this + 0x1A4B0);
    // observed: `lfd` 0.5, `fmul`, double `fadd`, `frsp`.
    let candidate = (platform::read_f32(this + 0x1A4B8) as f64
        + 0.5f64 * platform::read_f32(this + 0x1A4B4) as f64) as f32;
    platform::write_f32(this + 0x1A4B8, candidate);
    let mut clamped = false;
    if limit <= candidate {
        platform::write_f32(this + 0x1A4B8, limit);
        clamped = true;
    }

    let phase = crate::platform::in_frame(crate::platform::rel(0x8064_8710u32), || fn_80648710(this));
    let value = phase + (platform::read_f32(this + 0xB0) + platform::read_f32(this + 0x1A4B8));
    crate::platform::in_frame(crate::platform::rel(0x8064_8470u32), || fn_80648470(value, this));

    if clamped {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_7F50));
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
pub unsafe fn fn_80649fd0(this: usize, amount: i32) -> usize {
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
pub unsafe fn fn_8064a0f0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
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
pub unsafe fn fn_8064a120(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
