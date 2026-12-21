//! `daEnAkoya_c`: 43 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Selects the open clip and resets the rocking speeds of the shell actor.
///
/// The routine binds clip 1 through [`fn_80a01600`], advances the `+0x5C4`
/// holder with the current `+0x5EC` rate, then stores the three "at rest"
/// speeds at `+0xE8..+0xF0`, the vertical tilt at `+0xF8`, the extra word at
/// `+0x114` and clears the spin accumulator `+0x926`.
///
/// # Original
/// - Ghidra: `FUN_80a019c0` at `0x80A019C0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a019c0_FUN_80a019c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-binds an animation and writes eight fields.
///
/// # Safety
/// The animation holders must be valid and `actor` writable through `+0x926`.
///
/// # Confidence
/// high - all eight stores and the three constants are literal.
pub unsafe fn fn_80a019c0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A0_1600u32), || fn_80a01600(actor, 1));
    call2_f64(FN_80168FE0, read_f32(actor + 0x5EC) as f64, (actor + 0x5C4) as u32);

    // observed: the three `DAT_80b2a8xx` words are copied verbatim.
    let rest = platform::read_u32(crate::platform::rel(0x80B2_A854));
    let tilt = platform::read_u32(crate::platform::rel(0x80B2_A8A8));
    let extra = platform::read_u32(crate::platform::rel(0x80B2_A8A4));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(extra));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(tilt));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(rest));
    platform::write_u16(actor + 0x926, 0);
}

/// Main per-frame handler of the shell actor.
///
/// The frame runs five mutually exclusive modes selected by the input word from
/// `0x80096E60` and the shell status returned by [`fn_80a01040`]:
///
/// 1. input bit 2 - switch to the "damaged" state `0x80B6E718` with a `1`/`2`
///    side byte;
/// 2. input bit 0 - fire the `Wm_mr_sealandsmk_s` effect, bounce up to three
///    times, then switch to `0x80B6E598`;
/// 3. `+0x908` non-zero - run the roll-angle stepper [`fn_80a01900`];
/// 4. otherwise, while the launch speed `+0xEC` is at rest, spin `+0x926` by
///    `0x200` per frame and drive the rocking animation from a sine of that
///    angle;
/// 5. if the shell has stopped (`0x80A01690` or `+0x90C`), restore the launch
///    speed constant first.
///
/// # Original
/// - Ghidra: `FUN_80a01a90` at `0x80A01A90` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01a90_FUN_80a01a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the base actor updates, may spawn `Wm_mr_sealandsmk_s`, writes the
/// speed, angle and phase fields, and can switch state through `+0xD4`.
///
/// # Safety
/// The actor, its animation holders and its class vtable must be valid.
///
/// # Confidence
/// medium - the branches and stores are literal; Ghidra removed one
/// unreachable block at `0x80A01C74` and folded the signed-halfword to float
/// conversion into GQR noise, so the sine argument is reconstructed as
/// `(i16)angle as f32`.
pub unsafe fn fn_80a01a90(actor: usize) {
    // observed: the export prints `FUN_80a01690()` without arguments, but the
    // actor is live in `r3` at the call.
    if platform::in_frame(crate::platform::rel(0x80A0_1690u32), || fn_80a01690(actor)) != 0 || platform::read_u32(actor + 0x90C) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A85C))));
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let mut status = platform::in_frame(crate::platform::rel(0x80A0_1040u32), || fn_80a01040(actor)) as u8;
    let input = call1(FN_80096E60, actor as u32);

    if input & 4 != 0 {
        let side = if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() < read_f32(crate::platform::rel(0x80B2_A854)) { 1 } else { 2 };
        crate::game::layouts::DActor::at(actor as usize).set_facing(side);
        switch_state(actor, crate::platform::rel(W71_STATE_80B6E718));
        return;
    }

    if input & 1 != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B2_A854)));
        // "Wm_mr_sealandsmk_s" seed effect at the actor position.
        call5(FN_8016C890, crate::platform::rel(0x80B3_2E3C), 0, (actor + 0xAC) as u32, 0, 0);
        if status == 3 || status == 0 {
            let count = platform::read_u32(actor + 0x908) + 1;
            platform::write_u32(actor + 0x908, count);
            if count < 3 {
                if count == 1 {
                    platform::write_u8(actor + 0x92C, 0);
                    let direction = if ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16) < 1 {
                        1
                    } else {
                        0
                    };
                    platform::write_u8(actor + 0x92D, direction);
                    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8B4))));
                } else {
                    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8B8))));
                }
            } else {
                platform::write_u32(actor + 0x908, 0);
                switch_state(actor, crate::platform::rel(W71_STATE_80B6E598));
            }
        } else {
            crate::game::layouts::DActor::at(actor as usize).set_facing(status);
            switch_state(actor, crate::platform::rel(W71_STATE_80B6E718));
        }
        return;
    }

    if platform::read_u32(actor + 0x908) != 0 {
        platform::in_frame(crate::platform::rel(0x80A0_1900u32), || fn_80a01900(actor));
        return;
    }

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(0x80B2_A854)) {
        let spun = platform::read_u16(actor + 0x926).wrapping_add(0x200);
        platform::write_u16(actor + 0x926, spun);
        let hit = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;

        // observed: `sth` to r1+8, then `psq_l f1,0(r4),1,qr3`; GQR3 is
        // 0x00050005 (u16), so the halfword converts unsigned.
        let angle = spun as f32 as f64;
        // observed: the product is rounded back to `f32` before the call.
        let argument = (read_f32(crate::platform::rel(0x80B2_A8BC)) as f64 * angle) as f32;
        let wave = call1_f64_ret_f32(FN_80237BD0, argument as f64) as f64;
        let amplitude = read_f32(crate::platform::rel(0x80B2_A8B4)) as f64 * wave;
        let speed = if hit == 0 {
            amplitude as f32 + read_f32(crate::platform::rel(0x80B2_A8C0))
        } else {
            amplitude as f32 - read_f32(crate::platform::rel(0x80B2_A8C0))
        };
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);

        // observed: `fVar4 < fVar3` indexes the two halfword tables, with
        // `fVar4 = DAT_80b2a854` (the rest speed).
        let index = usize::from(read_f32(crate::platform::rel(0x80B2_A854)) < speed);
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16)
            + (platform::read_u16(crate::platform::rel(0x80B2_A8AC) + index * 2) as i16);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
        if angle > 0x2FF || angle < -0x2FF {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((platform::read_u16(crate::platform::rel(0x80B2_A8B0) + index * 2)) as i16);
        }
    }
}

/// Runs the roll-angle stepper and switches to `0x80B6E698` when it finishes.
///
/// # Original
/// - Ghidra: `FUN_80a01d50` at `0x80A01D50` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01d50_FUN_80a01d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May switch the actor state.
///
/// # Safety
/// The actor and its class vtable must be valid.
///
/// # Confidence
/// medium - the guard and switch are literal; Ghidra prints no argument for
/// `0x80A01900`, but the actor is live in `r3` at the call.
pub unsafe fn fn_80a01d50(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80A0_1900u32), || fn_80a01900(actor)) != 0 {
        switch_state(actor, crate::platform::rel(W71_STATE_80B6E698));
    }
}

/// Arms the `+0x900` state timer with the constant shell duration.
///
/// # Original
/// - Ghidra: `FUN_80a01da0` at `0x80A01DA0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01da0_FUN_80a01da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x900`.
///
/// # Safety
/// `actor` must be writable through `+0x900`.
///
/// # Confidence
/// medium - the store is literal; the export casts the `f32` constant at
/// `0x80B32DD0` to `int`, so the duration is stored as its truncated integer
/// value.
pub unsafe fn fn_80a01da0(actor: usize) {
    // observed: `(int)DAT_80b32dd0` - a float->int conversion of the constant.
    platform::write_u32(actor + 0x900, read_f32(crate::platform::rel(0x80B3_2DD0)) as i32 as u32);
}

/// Ends the shell's open animation and switches to `0x80B6E658`.
///
/// `0x80169020` reports whether the `+0x5C4` clip is still running; when it
/// has, the actor changes state and the `+0x544` holder is advanced through its
/// vtable slot `+0x1C`.
///
/// # Original
/// - Ghidra: `FUN_80a01e40` at `0x80A01E40` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01e40_FUN_80a01e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May switch state and advances the animation holder.
///
/// # Safety
/// The clip holder and the class vtables must be valid.
///
/// # Confidence
/// high - the guard, switch and vtable slot are literal.
pub unsafe fn fn_80a01e40(actor: usize) {
    if call1(FN_80169020, (actor + 0x5C4) as u32) != 0 {
        switch_state(actor, crate::platform::rel(W71_STATE_80B6E658));
    }
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);
}

/// Resets the shell's rocking state and plays its open sound.
///
/// Binds clip 1, clears the two mode bytes `+0x932`/`+0x934`, clears the four
/// per-player bytes through [`fn_80a00ab0`], and requests sound `0x205` at the
/// actor position.
///
/// # Original
/// - Ghidra: `FUN_80a01eb0` at `0x80A01EB0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01eb0_FUN_80a01eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-binds an animation, clears five bytes and issues a sound request.
///
/// # Safety
/// The actor, its animation holders and the sound manager must be valid.
///
/// # Confidence
/// high - the binder, the two byte stores and the sound id are literal.
pub unsafe fn fn_80a01eb0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A0_1600u32), || fn_80a01600(actor, 1));
    platform::write_u8(actor + 0x932, 0);
    platform::write_u8(actor + 0x934, 0);
    fn_80a00ab0(actor);

    let sound = platform::read_u32(DAT_80429D5C);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(FN_80197F00, sound, 0x205, point.as_ptr() as u32, 0);
}

/// Per-frame handler of the shell's closing phase.
///
/// The shell-open ramp at `+0x8F8` is decremented while the animation frame is
/// below `0x80B2A8C4`. Two frame windows toggle the `+0x932` flag and the
/// `+0x824` animation holder; `+0x8C8`, the "shell shut" window at `0x80B2A8C8`
/// runs [`fn_80a012f0`] and raises `+0x934`. When the `+0x5C4` clip reports
/// completion the handler calls [`fn_80a00b80`] and switches to `0x80B6E698`,
/// and the `+0x544` holder is always advanced last.
///
/// # Original
/// - Ghidra: `FUN_80a01f40` at `0x80A01F40` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01f40_FUN_80a01f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the ramp and two mode bytes, re-binds/releases animations and may
/// switch state.
///
/// # Safety
/// The actor, its animation holders and the class vtable must be valid.
///
/// # Confidence
/// medium - the frame windows are literal, but Ghidra removed an unreachable
/// block at `0x80A020B8` and the two `double` promotions come from GQR noise.
pub unsafe fn fn_80a01f40(actor: usize) {
    let frame = call1_ret_f32(FN_80168080, (actor + 0x5C4) as u32) as f64;
    let rest = read_f32(crate::platform::rel(0x80B2_A854));

    if frame <= read_f32(crate::platform::rel(0x80B2_A8C4)) as f64 {
        let ramp = read_f32(actor + 0x8F8) - read_f32(crate::platform::rel(0x80B2_A8B4));
        write_f32(actor + 0x8F8, ramp);
        if ramp <= rest {
            write_f32(actor + 0x8F8, rest);
        }
    }

    // observed: `(double)(float)((double)DAT_80b2a888 + DAT_80b32ddc)` - the
    // window upper bound is a rounded float sum; the later test compares the
    // unrounded `double` sum, so both are kept.
    let late_bound = read_f32(crate::platform::rel(0x80B2_A888)) as f64 + read_f32(crate::platform::rel(0x80B3_2DDC)) as f64;
    let window = late_bound as f32 as f64;
    if frame < read_f32(crate::platform::rel(0x80B3_2DDC)) as f64 || window <= frame {
        if late_bound <= frame && platform::read_u8(actor + 0x932) != 0 {
            platform::in_frame(crate::platform::rel(0x80A0_0AF0u32), || fn_80a00af0(actor));
            platform::write_u8(actor + 0x932, 0);
            call1(FN_8008C380, (actor + 0x148) as u32);
            call2_f64(W71_FN_8007FD10, read_f32(crate::platform::rel(0x80B2_A858)) as f64, (actor + 0x628) as u32);
        }
    } else {
        if platform::read_u8(actor + 0x932) == 0 {
            platform::write_u8(actor + 0x932, 1);
            call1(FN_8008C330, (actor + 0x148) as u32);
        }
        platform::in_frame(crate::platform::rel(0x80A0_0AF0u32), || fn_80a00af0(actor));
    }

    if read_f32(crate::platform::rel(0x80B2_A8C8)) as f64 <= frame && platform::read_u8(actor + 0x934) == 0 {
        platform::in_frame(crate::platform::rel(0x80A0_12F0u32), || fn_80a012f0(actor));
        platform::write_u8(actor + 0x934, 1);
    }

    if call1(FN_80169020, (actor + 0x5C4) as u32) != 0 {
        // observed: the image passes `actor` in `r3` (`mr r3,r30` right before
        // the call); the callee declares no parameter in the export.
        platform::in_frame(crate::platform::rel(0x80A0_0B80u32), || fn_80a00b80(actor));
        switch_state(actor, crate::platform::rel(W71_STATE_80B6E698));
    }
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);
}

/// Arms the `+0x900` timer with the second shell duration and clears the flag.
///
/// If `+0x932` is set the `+0x148` animation holder is stopped first.
///
/// # Original
/// - Ghidra: `FUN_80a020e0` at `0x80A020E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a020e0_FUN_80a020e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x900` and `+0x932`, may stop an animation.
///
/// # Safety
/// `actor` must be writable through `+0x932`.
///
/// # Confidence
/// medium - the stores are literal; the duration constant at `0x80B32DD4` is
/// converted from `f32` to `int` by the original code.
pub unsafe fn fn_80a020e0(actor: usize) {
    platform::write_u32(actor + 0x900, read_f32(crate::platform::rel(0x80B3_2DD4)) as i32 as u32);
    if platform::read_u8(actor + 0x932) != 0 {
        call1(FN_8008C380, (actor + 0x148) as u32);
    }
    platform::write_u8(actor + 0x932, 0);
}

/// Unwinds the roll angle and counts the `+0x900` timer down.
///
/// The roll angle at `+0x104` is stepped towards zero with the direction table
/// at `0x80B2A8CC`, and the angle is snapped to `0` once `0x802DE514` reports
/// magnitude below `0x201`. The base carry step [`W71_FN_80A00D00`] then runs,
/// the timer at `+0x900` decrements, and reaching zero switches to
/// `0x80B6E6D8`.
///
/// # Original
/// - Ghidra: `FUN_80a02150` at `0x80A02150` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02150_FUN_80a02150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x104` and `+0x900`, runs the base carry step and may switch state.
///
/// # Safety
/// The actor and its class vtable must be valid; `0x80A00D00` must be callable.
///
/// # Confidence
/// medium - every branch is literal, but `0x80A00D00` is an untranslated
/// sibling and `0x802DE514` is an untranslated magnitude helper.
pub unsafe fn fn_80a02150(actor: usize) {
    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) != 0 {
        let direction = usize::from(((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16) > 0);
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16 as i32)
            + (platform::read_u16(crate::platform::rel(0x80B2_A8CC) + direction * 2) as i16 as i32);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
        if call1(FN_802DE514, angle as u32) < 0x201 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
        }
    }

    call1(crate::platform::rel(W71_FN_80A00D00), actor as u32);

    if platform::read_u32(actor + 0x900) != 0 {
        let next = platform::read_u32(actor + 0x900) - 1;
        platform::write_u32(actor + 0x900, next);
    }
    if platform::read_u32(actor + 0x900) == 0 {
        switch_state(actor, crate::platform::rel(W71_STATE_80B6E6D8));
    }
}

/// Opens the shell: binds clip 0, plays `Wm_shellopen` and arms the two ramps.
///
/// The effect is spawned at `+0x8EC`. The four-word blocks at `+0x8C8` and
/// `+0x840` are initialised to the same four constants (rest, `0x80B2A8D0`,
/// `0x80B2A868`, `0x80B2A878`), the three mode bytes are cleared, `+0x904` is
/// zeroed and `+0x8FC` takes `0x80B2A858`.
///
/// # Original
/// - Ghidra: `FUN_80a02210` at `0x80A02210` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02210_FUN_80a02210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-binds an animation, spawns an effect and writes twelve words.
///
/// # Safety
/// The animation holders and the effect spawner must be valid.
///
/// # Confidence
/// high - every store and the effect name pointer are literal.
pub unsafe fn fn_80a02210(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A0_1600u32), || fn_80a01600(actor, 0));
    // "Wm_shellopen" effect at `+0x8EC`.
    call5(FN_8016C890, crate::platform::rel(0x80B3_2E50), 0, (actor + 0x8EC) as u32, 0, 0);

    platform::write_u8(actor + 0x934, 0);
    platform::write_u8(actor + 0x935, 0);
    platform::write_u8(actor + 0x932, 0);

    let rest = platform::read_u32(crate::platform::rel(0x80B2_A854));
    let second = platform::read_u32(crate::platform::rel(0x80B2_A8D0));
    let third = platform::read_u32(crate::platform::rel(0x80B2_A868));
    let fourth = platform::read_u32(crate::platform::rel(0x80B2_A878));
    platform::write_u32(actor + 0x8C8, rest);
    platform::write_u32(actor + 0x8CC, second);
    platform::write_u32(actor + 0x8D0, third);
    platform::write_u32(actor + 0x8D4, fourth);
    platform::write_u32(actor + 0x840, rest);
    platform::write_u32(actor + 0x844, second);
    platform::write_u32(actor + 0x848, third);
    platform::write_u32(actor + 0x84C, fourth);

    platform::write_u32(actor + 0x904, 0);
    platform::write_u32(actor + 0x8FC, platform::read_u32(crate::platform::rel(0x80B2_A858)));
}

/// Main per-frame handler of the shell's open phase.
///
/// The routine ramps `+0x8F8` up to `0x80B2A85C` once the animation frame
/// passes `0x80B2A8D4`, runs three ascending frame windows, and drives the
/// `+0x824` clip plus the `+0x628` mesh. Window 2 copies the `+0x8C8` block
/// into `+0x840`; the last windows run the per-player clear helpers, release
/// the shell pair through [`fn_80a01450`], and switch to `0x80B6E5D8` when the
/// clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80a022d0` at `0x80A022D0` (608 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a022d0_FUN_80a022d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the ramp, the two parameter blocks and three mode bytes, issues one
/// sound request and may switch state.
///
/// # Safety
/// The actor, its animation holders and its class vtable must be valid.
///
/// # Confidence
/// medium - the six frame thresholds and all stores are literal; Ghidra
/// removed one unreachable block at `0x80A02510` and the `double` promotions
/// come from GQR noise.
pub unsafe fn fn_80a022d0(actor: usize) {
    let frame = call1_ret_f32(FN_80168080, (actor + 0x5C4) as u32) as f64;
    let one = read_f32(crate::platform::rel(0x80B2_A85C));

    if read_f32(crate::platform::rel(0x80B2_A8D4)) as f64 <= frame {
        let ramp = read_f32(actor + 0x8F8) + read_f32(crate::platform::rel(0x80B2_A8D8));
        write_f32(actor + 0x8F8, ramp);
        if one <= ramp {
            write_f32(actor + 0x8F8, one);
        }
    }

    if read_f32(crate::platform::rel(0x80B2_A8DC)) as f64 <= frame
        && frame < read_f32(crate::platform::rel(0x80B2_A8E0)) as f64
        && platform::read_u8(actor + 0x932) == 0
    {
        call1(FN_8008C330, (actor + 0x824) as u32);
        platform::write_u8(actor + 0x932, 1);
    }

    if read_f32(crate::platform::rel(0x80B2_A8E0)) as f64 <= frame
        && frame < read_f32(crate::platform::rel(0x80B2_A8E4)) as f64
        && platform::read_u8(actor + 0x932) == 1
    {
        platform::write_u32(actor + 0x8CC, platform::read_u32(crate::platform::rel(0x80B2_A8E8)));
        platform::write_u32(actor + 0x8D4, platform::read_u32(crate::platform::rel(0x80B2_A8EC)));
        platform::write_u32(actor + 0x840, platform::read_u32(actor + 0x8C8));
        platform::write_u32(actor + 0x844, platform::read_u32(crate::platform::rel(0x80B2_A8E8)));
        platform::write_u32(actor + 0x848, platform::read_u32(actor + 0x8D0));
        platform::write_u32(actor + 0x84C, platform::read_u32(crate::platform::rel(0x80B2_A8EC)));
        platform::write_u8(actor + 0x932, 2);
        call2_f64(W71_FN_8007FD10, read_f32(crate::platform::rel(0x80B2_A860)) as f64, (actor + 0x628) as u32);
    }

    if read_f32(crate::platform::rel(0x80B2_A8E4)) as f64 <= frame && platform::read_u8(actor + 0x932) != 0 {
        call1(FN_8008C380, (actor + 0x824) as u32);
        platform::write_u8(actor + 0x932, 0);
    }

    if read_f32(crate::platform::rel(0x80B2_A8F0)) as f64 <= frame && platform::read_u32(actor + 0x904) == 0 {
        platform::write_u32(actor + 0x904, 1);
        let sound = platform::read_u32(DAT_80429D5C);
        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(FN_80197F00, sound, 0x206, point.as_ptr() as u32, 0);
    }

    call1(crate::platform::rel(W71_FN_80A00D00), actor as u32);

    if read_f32(crate::platform::rel(0x80B3_2DE0)) as f64 <= frame && platform::read_u8(actor + 0x935) == 0 {
        platform::in_frame(crate::platform::rel(0x80A0_0C10u32), || fn_80a00c10(actor));
        fn_80a00ab0(actor);
        fn_80a00a90(actor);
        fn_80a00ad0(actor);
        platform::write_u8(actor + 0x935, 1);
    }

    if read_f32(crate::platform::rel(0x80B2_A8F4)) as f64 <= frame && platform::read_u8(actor + 0x934) == 0 {
        platform::in_frame(crate::platform::rel(0x80A0_1450u32), || fn_80a01450(actor));
        platform::write_u8(actor + 0x934, 1);
    }

    if call1(FN_80169020, (actor + 0x5C4) as u32) != 0 {
        switch_state(actor, crate::platform::rel(W71_STATE_80B6E5D8));
    }
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (actor + 0x544) as u32);
}

/// Resets the shell to its rideable state.
///
/// Stops the `+0x628` mesh and the `+0x824` clip, drains the effect list through
/// [`fn_80a015b0`], picks the launch speed from `0x80B2A8FC`/`0x80B2A8F8`
/// according to bit 1 of `+0x348`, and installs the `0x8006D090` controller on
/// `+0x728` with the three-word parameter block at `+0x818`.
///
/// # Original
/// - Ghidra: `FUN_80a02530` at `0x80A02530` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02530_FUN_80a02530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops two holds, drains a list, writes six fields and installs a controller.
///
/// # Safety
/// The actor, its holders and the controller must be valid.
///
/// # Confidence
/// high - every store, the side test and the controller arguments are literal.
pub unsafe fn fn_80a02530(actor: usize) {
    call1(FN_8007F950, (actor + 0x628) as u32);
    call1(FN_8008C380, (actor + 0x824) as u32);
    platform::in_frame(crate::platform::rel(0x80A0_15B0u32), || fn_80a015b0(actor));

    let rest = platform::read_u32(crate::platform::rel(0x80B2_A854));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(rest));
    if crate::game::layouts::DActor::at(actor as usize).facing() & 2 == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8FC))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8F8))));
    }

    platform::write_u32(actor + 0x910, 0);
    platform::write_u32(actor + 0x81C, 0x2_0000);
    platform::write_u32(actor + 0x820, 0);
    platform::write_u32(actor + 0x818, 0);
    call5(
        FN_8006D090,
        (actor + 0x728) as u32,
        actor as u32,
        0,
        0,
        (actor + 0x818) as u32,
    );
    platform::write_u32(actor + 0x914, 0);
}

/// One frame of the shell's launch ramp.
///
/// The yaw at `+0x104` is stepped towards the facing side by `0x60`, the
/// `+0x924` counter also advances by `0x60`, and past `0x1FFF` the routine arms
/// the launch speeds, rocks both angles through [`fn_80a01760`] and
/// [`fn_80a01830`], and inverts the forward speed on the first terrain contact
/// reported by `0x80072CB0`. Past `0x3FFF` the actor switches to
/// `0x80B6E758`.
///
/// # Original
/// - Ghidra: `FUN_80a02600` at `0x80A02600` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02600_FUN_80a02600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle, the two counters, the three speeds and `+0x914`, and may
/// switch state.
///
/// # Safety
/// The actor and its class vtable must be valid.
///
/// # Confidence
/// medium - every threshold and store is literal; `0x80072CB0` is an
/// untranslated contact query whose `bool` result is used to flip the speed.
pub unsafe fn fn_80a02600(actor: usize) {
    call1(FN_800955F0, actor as u32);

    if crate::game::layouts::DActor::at(actor as usize).facing() & 2 == 0 {
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16 as i32) - 0x60;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
    } else {
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16 as i32) + 0x60;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((angle as u16) as i16);
    }

    let timer = platform::read_u16(actor + 0x924).wrapping_add(0x60);
    platform::write_u16(actor + 0x924, timer);

    if timer > 0x1FFF {
        if platform::read_u32(actor + 0x910) == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8A8))));
            if crate::game::layouts::DActor::at(actor as usize).facing() & 2 == 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A8B4))));
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A900))));
            }
            platform::write_u32(actor + 0x910, 1);
        }

        fn_80a01760(actor, platform::read_u8(actor + 0x93A) as u32, 0x80, 8);
        fn_80a01830(actor, platform::read_u8(actor + 0x93B) as u32, 0x10, 4);

        if platform::read_u32(actor + 0x914) == 0
            && call2(W71_FN_80072CB0, (actor + 0x728) as u32, (actor + 0xE8) as u32) != 0
        {
            platform::write_u32(actor + 0x914, 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    }

    if platform::read_u16(actor + 0x924) > 0x3FFF {
        switch_state(actor, crate::platform::rel(W71_STATE_80B6E758));
    }
}

/// Per-frame handler of the shell's ride phase.
///
/// Keeps the two rocking angles running, and on the first terrain contact from
/// `0x80072CB0` inverts the forward speed so the shell bounces back.
///
/// # Original
/// - Ghidra: `FUN_80a02760` at `0x80A02760` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a02760_FUN_80a02760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the base actor update, may invert `+0xE8` and writes both rocking
/// angles.
///
/// # Safety
/// The actor and the contact query must be valid.
///
/// # Confidence
/// medium - the guard and both rocking calls are literal; the contact helper
/// `0x80072CB0` is untranslated.
pub unsafe fn fn_80a02760(actor: usize) {
    call1(FN_800955F0, actor as u32);
    if platform::read_u32(actor + 0x914) == 0
        && call2(W71_FN_80072CB0, (actor + 0x728) as u32, (actor + 0xE8) as u32) != 0
    {
        platform::write_u32(actor + 0x914, 1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
    }
    fn_80a01760(actor, platform::read_u8(actor + 0x93A) as u32, 0x80, 8);
    fn_80a01830(actor, platform::read_u8(actor + 0x93B) as u32, 0x10, 4);
}


// ---------------------------------------------------------------------------
// 13a. Base-enemy framework (`0x80A00280..0x80A00EB0`).
// ---------------------------------------------------------------------------

/// Allocates and constructs the base enemy object (size `0x940`).
///
/// The constructor installs the class vtable `0x80B32E60` at `+0x060`, the
/// usual `+0x524` sub-object, two `0x80169CD0` owners at `+0x544`/`+0x584`,
/// the `0x80B330E0` holder at `+0x5C4`, a `0x803295D8`/`0x80329578` pair at
/// `+0x5FC`, an `0x8016A5E0` sub-object at `+0x608`, an animation object at
/// `+0x628` and two more embedded objects at `+0x728`/`+0x824`.
///
/// # Original
/// - Ghidra: `FUN_80a00280` at `0x80A00280` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00280_FUN_80a00280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates heap memory, runs the base constructors and writes the fields
/// listed above.
///
/// # Safety
/// Must run with the `main.dol` allocator and REL data mapped at the synthetic
/// addresses; the returned object is uninitialised apart from the written
/// fields.
///
/// # Confidence
/// high - the allocation size and every store are explicit; only the concrete
/// enemy class that reuses this base is not established.
pub unsafe fn fn_80a00280() -> usize {
    let base = call1(FN_801628C0, 0x940) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_2E60));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        call1(FN_80169CD0, (base + 0x584) as u32);
        call1(FN_80168D10, (base + 0x5C4) as u32);
        platform::write_u32(base + 0x5C4, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(base + 0x5FC, 0x8032_95D8);
        platform::write_u32(base + 0x600, 0);
        platform::write_u32(base + 0x604, 0);
        call1(FN_8016A5E0, (base + 0x608) as u32);
        platform::write_u32(base + 0x5FC, 0x8032_9578);
        platform::write_u32(base + 0x624, 0);
        call1(FN_8007F7A0, (base + 0x628) as u32);
        call1(FN_8006CF40, (base + 0x728) as u32);
        call1(FN_8008C200, (base + 0x824) as u32);
    }
    base
}

/// Base-enemy state callback: releases the state and optionally runs the
/// second engine callback.
///
/// Calls `0x80168D80(state, 0)` whenever `state` is non-null and then calls
/// `0x802B9280(state)` only when `mode` is positive. The state pointer is
/// returned unchanged, matching the other callbacks in this module.
///
/// # Original
/// - Ghidra: `FUN_80a00360` at `0x80A00360` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00360_FUN_80a00360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks, the second only for a positive `mode`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard, call order and `> 0` test are explicit.
pub unsafe fn fn_80a00360(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_80168D80, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Runs the `+0x544` sub-object's vtable `+0x14` slot.
///
/// Ghidra prints the virtual call with no arguments. As in
/// [`fn_80b04060`], the receiver is the sub-object itself, so it is passed in
/// `r3` explicitly. The handler always reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80a00690` at `0x80A00690` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00690_FUN_80a00690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One virtual call on `actor+0x544`.
///
/// # Safety
/// The `+0x544` holder must expose a valid vtable.
///
/// # Confidence
/// high - the slot and receiver are explicit; only the slot name is unknown.
pub unsafe fn fn_80a00690(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x544) as u32,
    );
    1
}

/// Base-enemy update helper: advances the animation, updates the `+0x824`
/// object and releases the four per-player effect slots.
///
/// # Original
/// - Ghidra: `FUN_80a006c0` at `0x80A006C0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a006c0_FUN_80a006c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Advances `+0x628`, updates `+0x824`, then calls [`fn_80a00c90`] which may
/// release up to four per-player effects.
///
/// # Safety
/// Both embedded objects and every player slot must be valid.
///
/// # Confidence
/// high - the two calls and the delegate call are explicit.
pub unsafe fn fn_80a006c0(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + 0x628) as u32);
    call1(FN_8008C380, (actor + 0x824) as u32);
    platform::in_frame(crate::platform::rel(0x80A0_0C90u32), || fn_80a00c90(actor));
    1
}

/// Base-enemy contact-damage responder.
///
/// The responder only acts when the other participant reports player state
/// `1` at `+0x38C` and the actor's `+0xEC` is below `0x80B2A854`. It asks the
/// other participant's vtable `+0x3D4` whether the hit is blocked; if not, it
/// applies damage through `0x80056370(other, actor, 2)`. When the hit is
/// blocked but `0x80070CB0(other+0x1EC)` reports contact, the actor's
/// `+0x90C` is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80a00710` at `0x80A00710` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00710_FUN_80a00710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the enemy that owns the responder.
/// * `other` - the participant that touched it.
///
/// # Side effects
/// May damage `other` or set `actor+0x90C`.
///
/// # Safety
/// `other` must be a live player object; the original reads `+0x38C` before
/// the null test, so a null `other` is not accepted.
///
/// # Confidence
/// high - the branch order and every call/store are explicit; the meaning of
/// `+0x90C` is inferred from its use as a one-shot flag.
pub unsafe fn fn_80a00710(actor: usize, other: usize) {
    if platform::read_u8(other + 0x38C) == 1
        && other != 0
        && read_f32(actor + 0xEC) < read_f32(crate::platform::rel(0x80B2_A854))
    {
        let vtable = platform::read_u32(other + 0x60) as usize;
        let blocked = call1(platform::read_u32(vtable + 0x3D4) as usize, other as u32);
        if blocked == 0 {
            call3(FN_80056370, other as u32, actor as u32, 2);
        } else if call1(FN_80070CB0, (other + 0x1EC) as u32) != 0 {
            platform::write_u32(actor + 0x90C, 1);
        }
    }
}

/// Rebuilds the actor matrix from its position and angles, then snapshots two
/// animation matrices into `+0x8E0` and `+0x8EC`.
///
/// The position at `+0xAC..+0xB4` and the angles at `+0x100..+0x104` are
/// rotated through `0x80064AF0`, the matrix is built at `+0x7C`, and the
/// holder at `+0x544` receives it together with the vector at
/// `+0x464..+0x46C`. Two matrices (indices 6 and 5) are then read from the
/// holder; words 3, 7 and 11 of each are the translation components copied to
/// `+0x8E0..+0x8E8` and `+0x8EC..+0x8F4`.
///
/// # Original
/// - Ghidra: `FUN_80a00940` at `0x80A00940` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00940_FUN_80a00940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, commits it to `+0x544`, and writes six floats
/// for the two snapshots.
///
/// # Safety
/// The actor and its animation holder must be valid.
///
/// # Confidence
/// high - the stack matrix in Ghidra is a 12-word 3x4 matrix; words 3, 7 and
/// 11 correspond exactly to the three locals copied in the export.
pub unsafe fn fn_80a00940(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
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
        (actor + 0x7C) as u32,
    );

    // observed: 0x8016EDD0 receives the middle angle, 0x8016ECB0 the first
    // and 0x8016EEF0 the third.
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        FN_8016ECB0,
        (actor + 0x7C) as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        (actor + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);
    let mut vector = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x464),
        platform::read_u32(actor + 0x468),
        platform::read_u32(actor + 0x46C),
    ]);
    call2(
        FN_8016A150,
        (actor + 0x544) as u32,
        vector.as_mut_ptr() as u32,
    );
    call2(FN_8016A1A0, (actor + 0x544) as u32, 0);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        6,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x8E0, matrix[3]);
    platform::write_u32(actor + 0x8E4, matrix[7]);
    platform::write_u32(actor + 0x8E8, matrix[11]);

    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        5,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x8EC, matrix[3]);
    platform::write_u32(actor + 0x8F0, matrix[7]);
    platform::write_u32(actor + 0x8F4, matrix[11]);
}

/// Clears the four per-player bytes at `+0x936..+0x939`.
///
/// The export writes the four bytes individually; the Rust keeps the four
/// stores rather than collapsing them into a word write.
///
/// # Original
/// - Ghidra: `FUN_80a00a90` at `0x80A00A90` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00a90_FUN_80a00a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - four explicit stores.
pub unsafe fn fn_80a00a90(actor: usize) {
    platform::write_u8(actor + 0x936, 0);
    platform::write_u8(actor + 0x937, 0);
    platform::write_u8(actor + 0x938, 0);
    platform::write_u8(actor + 0x939, 0);
}

/// Clears the four per-player bytes at `+0x93C..+0x93F`.
///
/// # Original
/// - Ghidra: `FUN_80a00ab0` at `0x80A00AB0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00ab0_FUN_80a00ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - four explicit stores.
pub unsafe fn fn_80a00ab0(actor: usize) {
    platform::write_u8(actor + 0x93C, 0);
    platform::write_u8(actor + 0x93D, 0);
    platform::write_u8(actor + 0x93E, 0);
    platform::write_u8(actor + 0x93F, 0);
}

/// Clears the four per-player bytes at `+0x92E..+0x931`.
///
/// # Original
/// - Ghidra: `FUN_80a00ad0` at `0x80A00AD0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00ad0_FUN_80a00ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - four explicit stores.
pub unsafe fn fn_80a00ad0(actor: usize) {
    platform::write_u8(actor + 0x92E, 0);
    platform::write_u8(actor + 0x92F, 0);
    platform::write_u8(actor + 0x930, 0);
    platform::write_u8(actor + 0x931, 0);
}

/// Advances slots in state `1` at `+0x93C` to state `2` and starts their
/// per-player effects.
///
/// For each of four player slots, a byte value of `1` becomes `2`; when the
/// player object exists, `0x8013E630()` and `0x8013E7C0(player)` are called.
///
/// # Original
/// - Ghidra: `FUN_80a00af0` at `0x80A00AF0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00af0_FUN_80a00af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes up to four state bytes and starts up to four effects.
///
/// # Safety
/// The actor and player table must be valid.
///
/// # Confidence
/// medium - the loop and calls are explicit; the exact effect is unknown, so
/// the slot roles are described by their state values only.
pub unsafe fn fn_80a00af0(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        let slot = actor + index + 0x93C;
        if platform::read_u8(slot) == 1 {
            platform::write_u8(slot, 2);
            let player = call1(FN_8005F900, index as u32) as usize;
            if player != 0 {
                call1(FN_8013E630, player as u32);
                call1(FN_8013E7C0, player as u32);
            }
        }
        index += 1;
    }
}

/// Polls the four per-player slots at `+0x93C`.
///
/// A slot in state `2` whose player reports `+0x2A80 == 0` moves to state `3`
/// and sets `+0x92E`; otherwise the effect is released through `0x8013E6C0`
/// and the slot returns to `0`.
///
/// # Original
/// - Ghidra: `FUN_80a00b80` at `0x80A00B80` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00b80_FUN_80a00b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`FN_802DCD70`) and the
///   `_restgpr_26` epilogue call (`FN_802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` is the incoming object.
///
/// # Arguments
/// * `base` - the effect owner, incoming `r3`.
///
/// # Side effects
/// May release effects and writes the slot/flag bytes.
///
/// # Safety
/// `base` and every player object must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the `+0x2A80` flag and the slot states are
/// inferred from this loop only.
pub unsafe fn fn_80a00b80(base: usize) {
    let mut index = 0usize;
    while index < 4 {
        let slot = base + index;
        if platform::read_u8(slot + 0x93C) == 2 {
            let player = call1(FN_8005F900, index as u32) as usize;
            if player != 0 {
                if platform::read_u32(player + 0x2A80) == 0 {
                    platform::write_u8(slot + 0x93C, 3);
                    platform::write_u8(slot + 0x92E, 1);
                } else {
                    call1(FN_8013E6C0, player as u32);
                    platform::write_u8(slot + 0x93C, 0);
                }
            }
        }
        index += 1;
    }
}

/// Returns slots in state `3` at `+0x93C` to state `0` and releases their
/// effects.
///
/// # Original
/// - Ghidra: `FUN_80a00c10` at `0x80A00C10` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00c10_FUN_80a00c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Writes up to four state bytes and releases up to four effects.
///
/// # Safety
/// The actor and player table must be valid.
///
/// # Confidence
/// medium - the loop and calls are explicit; the state meaning is inferred
/// from the neighbouring loops.
pub unsafe fn fn_80a00c10(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        let slot = actor + index + 0x93C;
        if platform::read_u8(slot) == 3 {
            platform::write_u8(slot, 0);
            let player = call1(FN_8005F900, index as u32) as usize;
            if player != 0 {
                call1(FN_8013E750, player as u32);
            }
        }
        index += 1;
    }
}

/// Releases every non-zero per-player effect slot.
///
/// # Original
/// - Ghidra: `FUN_80a00c90` at `0x80A00C90` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00c90_FUN_80a00c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object.
///
/// # Side effects
/// Releases up to four effects; the slot bytes are not changed here.
///
/// # Safety
/// The actor and player table must be valid.
///
/// # Confidence
/// medium - the loop and call are explicit; the slot state is only tested for
/// non-zero.
pub unsafe fn fn_80a00c90(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        if platform::read_u8(actor + index + 0x93C) != 0 {
            let player = call1(FN_8005F900, index as u32) as usize;
            if player != 0 {
                call1(FN_8013E750, player as u32);
            }
        }
        index += 1;
    }
}

/// Binds the `shell_fish` model and its two clips to the base enemy.
///
/// The model is loaded as `g3d/shell_fish.brres` under the name `shell_fish`
/// (`0x80B32DFC`/`0x80B32DE4`). The body holder at `+0x544` receives
/// animation id `0x224`, the `close` clip (`0x80B32E08`) is bound at
/// `+0x5C4`, and the second clip is bound at `+0x5FC` through `0x80167420`.
/// The two blend calls use `0x80B2A85C` (first) and `0x80B2A854` (second).
///
/// # Original
/// - Ghidra: `FUN_80a00eb0` at `0x80A00EB0` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00eb0_FUN_80a00eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - base-enemy object whose model container is at `+4`.
///
/// # Side effects
/// Allocates the model, writes `+0x540`, `+0x5C4`, `+0x5FC`, and binds two
/// animation holders.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - the asset strings, holder offsets and binder call shapes are
/// explicit.
pub unsafe fn fn_80a00eb0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        // "shell_fish"
        crate::platform::rel(0x80B3_2DFC),
        // "g3d/shell_fish.brres"
        crate::platform::rel(0x80B3_2DE4),
    );
    platform::write_u32(actor + 0x540, model);

    let body = call2(FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(0x80B3_2DFC));
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x544) as u32);

    // "close"
    let close = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B3_2E08));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut close_slot = crate::platform::GuestLocal::new( [close]);
    call5(
        FN_801650D0,
        (actor + 0x5C4) as u32,
        body_ref.as_mut_ptr() as u32,
        close_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    let mut close_ptr = crate::platform::GuestLocal::new( [close]);
    call4(
        FN_801651F0,
        (actor + 0x5C4) as u32,
        (actor + 0x544) as u32,
        close_ptr.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_A85C)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5C4) as u32,
    );

    let clip = call2(FN_8023A270, (actor + 0x540) as u32, crate::platform::rel(0x80B3_2DFC));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call6(
        FN_80167420,
        (actor + 0x5FC) as u32,
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    let mut clip_ptr = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_80167800,
        (actor + 0x5FC) as u32,
        (actor + 0x544) as u32,
        clip_ptr.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_A85C)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5FC) as u32,
    );
    call3_f64(
        FN_80167B20,
        read_f32(crate::platform::rel(0x80B2_A854)) as f64,
        (actor + 0x5FC) as u32,
        0,
    );

    call1(FN_800690E0, (actor + 0x524) as u32);
}

// ---------------------------------------------------------------------------
// 14a. Callback and helpers around the `bakubaku` model binder.
// ---------------------------------------------------------------------------

/// Generic `fState` callback: clears the state, then runs the second engine
/// callback when `mode` is positive.
///
/// The body is identical to the three callbacks translated in wave 11. The
/// export contains no state table that stores this address, so the owning
/// class is not recoverable; the address sits immediately before the
/// `0x528`-byte actor constructor at `0x80A032D0`.
///
/// # Original
/// - Ghidra: `FUN_80a03150` at `0x80A03150` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03150_FUN_80a03150.c`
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
/// high - the guard, call order and `> 0` test are explicit.
pub unsafe fn fn_80a03150(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Probes two points beside the actor and returns the two-hit bit mask.
///
/// The export reads `x - 0x80B2A874`, probes the ground/height helper
/// `0x80070BA0`, and falls back to the equality helper `0x80070BF0` when the
/// first probe reports "no hit". The x coordinate is advanced by
/// `0x80B2A878` for the second probe, and the loop masks the accumulating bit
/// with `0x7F` before shifting, so at most the low two bits survive.
///
/// # Original
/// - Ghidra: `FUN_80a01040` at `0x80A01040` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01040_FUN_80a01040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: shell actor; x/y read from `+0xAC`/`+0xB0`.
///
/// # Returns
/// Bit 0 set when the first probe hit, bit 1 when the second probe hit.
///
/// # Side effects
/// None; both callees are pure queries.
///
/// # Safety
/// `actor` must be readable through `+0xB0` and both callees must be valid.
///
/// # Confidence
/// medium - the probe loop and constants are literal, but Ghidra's GQR noise
/// shows the two `f32` values were promoted to `double`; the callee roles are
/// inferred from the surrounding base-enemy probe code.
pub unsafe fn fn_80a01040(actor: usize) -> u32 {
    // observed: `0x80B2A874` is subtracted from x once, `0x80B2A878` is the
    // per-step x increment.
    // observed: `fsubs` and `fadds`: x stays a single.
    let step = read_f32(crate::platform::rel(0x80B2_A878));
    let mut x = read_f32(actor + 0xAC) - read_f32(crate::platform::rel(0x80B2_A874));
    let y = read_f32(actor + 0xB0) as f64;

    let mut mask = 0u32;
    let mut bit = 1u32;
    let mut index = 0;
    while index < 2 {
        if call3_f64_f64(FN_80070BA0, x as f64, y, 0) != 0 {
            mask |= bit;
        } else if call3_f64_f64(FN_80070BF0, x as f64, y, 0) != 0 {
            mask |= bit;
        }
        index += 1;
        x += step;
        bit = (bit & 0x7F) << 1;
    }
    mask
}

/// Spawns the shell actor selected by the owner's `+0x933` mode byte.
///
/// The owner is the incoming `actor` (`r3`, saved into `r27` by the
/// `_savegpr_27` prologue). Modes 1..4 pick one of two entry words
/// from the halfword table at `0x80B2A880`, patch the spawn flags
/// (`0x10000000` for mode 1, `0xF000007` for mode 3, `0xD` for mode 2) and
/// then stamp a mode-specific byte on the new actor. Mode 2 additionally
/// shifts x by `0x80B2A88C` and spawns the second half of the pair, whose
/// handle lands at `+0x8DC`.
///
/// # Original
/// - Ghidra: `FUN_80a01120` at `0x80A01120` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01120_FUN_80a01120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and both `0x802DCDC0`
///   exit calls; they are the `_savegpr_27`/`_restgpr_27` pair. The actor is
///   the incoming `r3`, read at `lbz r4,0x933(r3)` before the save.
///
/// # Arguments
/// - `actor`: the spawning enemy, which is also the owner whose `+0x933` mode
///   byte selects the variant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates one or two actors, writes `+0x8D8`/`+0x8DC` on the owner and
/// touches spawn-position and mode bytes on each spawned actor.
///
/// # Safety
/// The owner object, the spawn table and `0x80064680` must be valid; the
/// spawned actors must be writable through the cited offsets.
///
/// # Confidence
/// medium - every store and the three flag words are literal; the mode bytes
/// are named by their effect only, and the spawn table's contents were not
/// decoded.
pub unsafe fn fn_80a01120(actor: usize) {
    let owner = actor;
    let mut mode = platform::read_u8(owner + 0x933);
    if mode == 0 {
        return;
    }

    // observed: the three floats at +0x8E0 are copied to the stack and used as
    // the spawn position; `mode` selects the per-mode nudges below.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(owner + 0x8E0),
        platform::read_u32(owner + 0x8E4),
        platform::read_u32(owner + 0x8E8),
    ]);
    let mut flags = platform::read_u32(owner + 0x920);
    if mode == 1 {
        flags |= 0x1000_0000;
        let y = f32::from_bits(position[1]) + read_f32(crate::platform::rel(0x80B2_A878));
        position[1] = y.to_bits();
    } else if mode == 3 {
        flags = 0x0F00_0007;
    } else if mode == 2 {
        flags = 0xD;
        let x = f32::from_bits(position[0]) + read_f32(crate::platform::rel(0x80B2_A874));
        position[0] = x.to_bits();
        let y = f32::from_bits(position[1]) + read_f32(crate::platform::rel(0x80B2_A888));
        position[1] = y.to_bits();
    }

    let kind = platform::read_u16(crate::platform::rel(0x80B2_A880) + (mode as usize - 1) * 2);
    let spawned = call6(
        FN_80064680,
        kind as u32,
        owner as u32,
        flags,
        position.as_mut_ptr() as u32,
        0,
        platform::read_u8(owner + 0x38F) as u32,
    ) as usize;
    if spawned == 0 {
        return;
    }

    // observed: the mode byte is re-read after the spawn call.
    mode = platform::read_u8(owner + 0x933);
    platform::write_u32(owner + 0x8D8, platform::read_u32(spawned));
    if mode == 1 {
        platform::write_u8(spawned + 0x6C6, 1);
        if platform::read_u8(owner + 0x38F) == 1 {
            // observed: the three position words are copied back unchanged
            // except for z, which is raised by `0x80B2A858`.
            // observed: the copy goes through the stack position (`r1 + 8`).
            let x = platform::read_u32(spawned + 0xAC);
            let y = platform::read_u32(spawned + 0xB0);
            let z = f32::from_bits(platform::read_u32(spawned + 0xB4)) + read_f32(crate::platform::rel(0x80B2_A858));
            position[0] = x;
            position[1] = y;
            position[2] = z.to_bits();
            platform::write_u32(spawned + 0xAC, x);
            platform::write_u32(spawned + 0xB0, y);
            write_f32(spawned + 0xB4, z);
        }
    } else if mode == 2 {
        platform::write_u8(spawned + 0xA9B, 1);
        // observed: `(puVar5 + 0x2A6)` on an `undefined4 *` is byte offset
        // 0xA98, the second of the pair's two flag bytes.
        platform::write_u8(spawned + 0xA98, 0);

        let x = f32::from_bits(position[0]) - read_f32(crate::platform::rel(0x80B2_A88C));
        position[0] = x.to_bits();
        let second = call6(
            FN_80064680,
            kind as u32,
            owner as u32,
            flags,
            position.as_mut_ptr() as u32,
            0,
            platform::read_u8(owner + 0x38F) as u32,
        ) as usize;
        if second != 0 {
            platform::write_u32(owner + 0x8DC, platform::read_u32(second));
            platform::write_u8(second + 0xA9B, 1);
            platform::write_u8(second + 0xA98, 1);
        }
    } else if mode == 3 {
        platform::write_u8(spawned + 0xE01, 1);
    } else if mode == 4 {
        platform::write_u8(spawned + 0x8AE, 1);
    }
}

/// Releases the shell actor recorded at `+0x8D8` and the optional second one.
///
/// The class `+0x933` byte selects which child flag is cleared before the child
/// is unlinked: `+0x6C5` for mode 1, `+0xA9A` for mode 2 (both handles),
/// `+0xE00` for mode 3 and `+0x8AD` for mode 4. A live child is resolved
/// through `0x80162D00`, and a null result clears the handle.
///
/// # Original
/// - Ghidra: `FUN_80a012f0` at `0x80A012F0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a012f0_FUN_80a012f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the class flags on the children and may zero `+0x8D8`/`+0x8DC`.
///
/// # Safety
/// Every resolved child must be writable at the cited offsets.
///
/// # Confidence
/// medium - the mode switch and flags are literal; `0x80162D00` is an
/// untranslated engine sibling whose handle-to-object role is inferred.
pub unsafe fn fn_80a012f0(actor: usize) {
    let handle = platform::read_u32(actor + 0x8D8);
    if handle != 0 {
        let mode = platform::read_u8(actor + 0x933);
        if mode == 1 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0x6C5, 1);
                call1(FN_8008C380, (child + 0x148) as u32);
            }
        } else if mode == 2 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0xA9A, 1);
            }
            let second = call1(FN_80162D00, platform::read_u32(actor + 0x8DC)) as usize;
            if second == 0 {
                platform::write_u32(actor + 0x8DC, 0);
            } else {
                platform::write_u8(second + 0xA9A, 1);
            }
        } else if mode == 3 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0xE00, 1);
                call1(FN_8008C380, (child + 0x148) as u32);
            }
        } else if mode == 4 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0x8AD, 1);
                call1(FN_8007F950, (child + 0x754) as u32);
            }
        }
    }
    if platform::read_u32(actor + 0x8DC) != 0 {
        // observed: Ghidra prints no argument, but the live handle is `+0x8DC`.
        let child = call1(FN_80162D00, platform::read_u32(actor + 0x8DC)) as usize;
        if child == 0 {
            platform::write_u32(actor + 0x8DC, 0);
        } else {
            platform::write_u8(child + 0xA9A, 1);
        }
    }
}

/// Re-enables the shell actor pair recorded at `+0x8D8`/`+0x8DC`.
///
/// This is the exact inverse of [`fn_80a012f0`]: the same mode switch clears
/// the child flags (`+0x6C5`, `+0xA9A`, `+0xE00`, `+0x8AD`) and re-runs the
/// matching animation reset (`0x8008C330` or `0x8007F900`). The two bodies
/// differ only in the stored constants, which is why the lane keeps both.
///
/// # Original
/// - Ghidra: `FUN_80a01450` at `0x80A01450` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01450_FUN_80a01450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the class flags on the children and may zero the two handles.
///
/// # Safety
/// Every resolved child must be writable at the cited offsets.
///
/// # Confidence
/// medium - byte-identical shape to [`fn_80a012f0`] with the constants
/// flipped; the engine sibling `0x80162D00` is untranslated.
pub unsafe fn fn_80a01450(actor: usize) {
    let handle = platform::read_u32(actor + 0x8D8);
    if handle != 0 {
        let mode = platform::read_u8(actor + 0x933);
        if mode == 1 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0x6C5, 0);
                call1(FN_8008C330, (child + 0x148) as u32);
            }
        } else if mode == 2 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0xA9A, 0);
            }
            let second = call1(FN_80162D00, platform::read_u32(actor + 0x8DC)) as usize;
            if second == 0 {
                platform::write_u32(actor + 0x8DC, 0);
            } else {
                platform::write_u8(second + 0xA9A, 0);
            }
        } else if mode == 3 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0xE00, 0);
                call1(FN_8008C330, (child + 0x148) as u32);
            }
        } else if mode == 4 {
            let child = call1(FN_80162D00, handle) as usize;
            if child == 0 {
                platform::write_u32(actor + 0x8D8, 0);
            } else {
                platform::write_u8(child + 0x8AD, 0);
                call1(FN_8007F900, (child + 0x754) as u32);
            }
        }
    }
    if platform::read_u32(actor + 0x8DC) != 0 {
        // observed: Ghidra prints no argument, but the live handle is `+0x8DC`.
        let child = call1(FN_80162D00, platform::read_u32(actor + 0x8DC)) as usize;
        if child == 0 {
            platform::write_u32(actor + 0x8DC, 0);
        } else {
            platform::write_u8(child + 0xA9A, 0);
        }
    }
}

/// Drains the engine's effect list by freeing every node.
///
/// `0x801625B0` returns the list head, `0x80162510` frees one node and
/// `0x801625D0` returns the next node of the argument.
///
/// # Original
/// - Ghidra: `FUN_80a015b0` at `0x80A015B0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a015b0_FUN_80a015b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the list head is fetched from the engine.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Frees every node of the list.
///
/// # Safety
/// The engine list must be well formed; the export advances to the next node
/// *after* the free call, which is only sound if the engine keeps the link.
///
/// # Confidence
/// medium - the traversal and free are literal; the three `0x801625xx`
/// helpers are untranslated and their roles are inferred from the call shape.
pub unsafe fn fn_80a015b0(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        // observed: the export frees the node before reading its successor.
        call1(FN_80162510, node as u32);
        node = call1(W71_FN_801625D0, node as u32) as usize;
    }
}

/// Binds one of the two shell clips to the actor's animation holder.
///
/// The clip name pointer comes from the four-entry table at `0x80B32E30`.
/// `0x8023A0B0` resolves it against the model holder at `+0x540`, and
/// `0x801651F0` attaches it to `+0x5C4` blended with the rate from the word
/// table at `0x80B2A890`. Both blend calls use `0x80B2A85C`.
///
/// # Original
/// - Ghidra: `FUN_80a01600` at `0x80A01600` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01600_FUN_80a01600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
/// - `index`: 0 selects the closed clip, 1 the open clip (from the evidence).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5C4` and advances the animation holder at `+0x544`.
///
/// # Safety
/// The model holder at `+0x540` must already exist; the tables must be
/// readable.
///
/// # Confidence
/// medium - the table indices and both binders are literal, but the clip
/// names themselves live in the data section and were not decoded.
pub unsafe fn fn_80a01600(actor: usize, index: usize) {
    // observed: `PTR_DAT_80b32e30` is a four-entry array of clip-name pointers.
    let mut clip = call2(FN_8023A0B0,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(0x80B3_2E30) + index * 4),
    );
    let mut record = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x5C4) as u32,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x80B2_A890) + index * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_A85C)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5C4) as u32,
    );
    call2_f64(FN_801680E0, read_f32(crate::platform::rel(0x80B2_A85C)) as f64, (actor + 0x5C4) as u32);
}

/// Reports whether any of the four players overlaps this actor.
///
/// The loop walks player indices 0..3 through `0x8005F900` and stops at the
/// first player that `0x800563C0` accepts. A null player slot is skipped.
///
/// # Original
/// - Ghidra: `FUN_80a01690` at `0x80A01690` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01690_FUN_80a01690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor passed to the overlap test.
///
/// # Returns
/// `1` when a player matches, `0` after all four slots were tried.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both engine helpers must be valid.
///
/// # Confidence
/// medium - the loop bounds and result values are literal; the overlap
/// predicate `0x800563C0` is an untranslated engine sibling.
pub unsafe fn fn_80a01690(actor: usize) -> u32 {
    let mut index = 0u32;
    while index <= 3 {
        let player = call1(FN_8005F900, index) as usize;
        if player != 0 && call2(W71_FN_800563C0, player as u32, actor as u32) != 0 {
            return 1;
        }
        index += 1;
    }
    0
}

/// Rocks one angle axis back and forth by a step, clamped at both ends.
///
/// The routine keeps a signed step in `+0x928`, adds or subtracts it from the
/// yaw at `+0x100` depending on the phase byte `+0x93A`, and flips that phase
/// when the step has decayed to zero. `side == 0` uses the positive yaw limit
/// `0x4FF`, any other value the negative limit `-0x4FF`.
///
/// # Original
/// - Ghidra: `FUN_80a01760` at `0x80A01760` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01760_FUN_80a01760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor; angles at `+0x100`/`+0x928`.
/// - `side`: selects the yaw limit (`0` = positive).
/// - `limit`: upper clamp for the step.
/// - `step`: amount added to or removed from the step each frame.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`, `+0x928` and `+0x93A`.
///
/// # Safety
/// `actor` must be writable through `+0x93A`.
///
/// # Confidence
/// high - every branch, clamp and store is literal in the export.
pub unsafe fn fn_80a01760(actor: usize, side: u32, limit: i32, step: i16) {
    let mut step = step as i32;
    let mut clamp_back = false;
    if side == 0 {
        if (platform::read_u16(actor + 0x100) as i16) > 0x4FF {
            clamp_back = true;
        }
    } else if (platform::read_u16(actor + 0x100) as i16) < -0x4FF {
        clamp_back = true;
    }

    if clamp_back {
        step = (platform::read_u16(actor + 0x928) as i16 as i32) - step;
        platform::write_u16(actor + 0x928, step as u16);
        // observed: `extsh.` of the stored halfword before each test.
        if (step as i16 as i32) < 1 {
            platform::write_u16(actor + 0x928, 0);
        }
    } else {
        step = (platform::read_u16(actor + 0x928) as i16 as i32) + step;
        platform::write_u16(actor + 0x928, step as u16);
        if limit <= step as i16 as i32 {
            platform::write_u16(actor + 0x928, limit as u16);
        }
    }

    if platform::read_u8(actor + 0x93A) == 0 {
        let angle = (platform::read_u16(actor + 0x100) as i16 as i32)
            + (platform::read_u16(actor + 0x928) as i16 as i32);
        platform::write_u16(actor + 0x100, angle as u16);
        if platform::read_u16(actor + 0x928) == 0 {
            platform::write_u8(actor + 0x93A, 1);
        }
    } else {
        let angle = (platform::read_u16(actor + 0x100) as i16 as i32)
            - (platform::read_u16(actor + 0x928) as i16 as i32);
        platform::write_u16(actor + 0x100, angle as u16);
        if platform::read_u16(actor + 0x928) == 0 {
            platform::write_u8(actor + 0x93A, 0);
        }
    }
}

/// Rocks the pitch axis (`+0x102`) with the same shape as [`fn_80a01760`].
///
/// The limits are `0x1FF`/`-0x1FF`, the phase byte is `+0x93B` and the step
/// accumulator is the halfword at `+0x92A`.
///
/// # Original
/// - Ghidra: `FUN_80a01830` at `0x80A01830` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01830_FUN_80a01830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
/// - `side`: selects the pitch limit (`0` = positive).
/// - `limit`: upper clamp for the step.
/// - `step`: amount added to or removed from the step each frame.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102`, `+0x92A` and `+0x93B`.
///
/// # Safety
/// `actor` must be writable through `+0x93B`.
///
/// # Confidence
/// high - every branch, clamp and store is literal in the export.
pub unsafe fn fn_80a01830(actor: usize, side: u32, limit: i32, step: i16) {
    let mut step = step as i32;
    let mut clamp_back = false;
    if side == 0 {
        if (platform::read_u16(actor + 0x102) as i16) > 0x1FF {
            clamp_back = true;
        }
    } else if (platform::read_u16(actor + 0x102) as i16) < -0x1FF {
        clamp_back = true;
    }

    if clamp_back {
        step = (platform::read_u16(actor + 0x92A) as i16 as i32) - step;
        platform::write_u16(actor + 0x92A, step as u16);
        // observed: `extsh.` of the stored halfword before each test.
        if (step as i16 as i32) < 1 {
            platform::write_u16(actor + 0x92A, 0);
        }
    } else {
        step = (platform::read_u16(actor + 0x92A) as i16 as i32) + step;
        platform::write_u16(actor + 0x92A, step as u16);
        if limit <= step as i16 as i32 {
            platform::write_u16(actor + 0x92A, limit as u16);
        }
    }

    if platform::read_u8(actor + 0x93B) == 0 {
        let angle = (platform::read_u16(actor + 0x102) as i16 as i32)
            + (platform::read_u16(actor + 0x92A) as i16 as i32);
        platform::write_u16(actor + 0x102, angle as u16);
        if platform::read_u16(actor + 0x92A) == 0 {
            platform::write_u8(actor + 0x93B, 1);
        }
    } else {
        let angle = (platform::read_u16(actor + 0x102) as i16 as i32)
            - (platform::read_u16(actor + 0x92A) as i16 as i32);
        platform::write_u16(actor + 0x102, angle as u16);
        if platform::read_u16(actor + 0x92A) == 0 {
            platform::write_u8(actor + 0x93B, 0);
        }
    }
}

/// Steps the roll angle (`+0x104`) towards a target by an angle-step table.
///
/// `+0x92C` is the step index (0 or 1); `+0x92D` inverts the table sign.
/// `0x8015F4F0` is the engine's angle stepper and returns non-zero on arrival.
/// On arrival the index advances and the function reports completion once it
/// has passed 1.
///
/// # Original
/// - Ghidra: `FUN_80a01900` at `0x80A01900` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01900_FUN_80a01900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the shell actor.
///
/// # Returns
/// `1` when both angle steps have completed, otherwise `0`.
///
/// # Side effects
/// Writes `+0x104`, `+0x92C` and `+0x92D`.
///
/// # Safety
/// `actor` must be writable through `+0x92D`.
///
/// # Confidence
/// medium - the loop bound, table index and result values are literal; the
/// angle-stepper role of `0x8015F4F0` is inferred from its call shape.
pub unsafe fn fn_80a01900(actor: usize) -> u32 {
    let index = platform::read_u8(actor + 0x92C);
    if index >= 2 {
        return 1;
    }

    let mut angle = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104)]);
    let mut step = platform::read_u16(crate::platform::rel(0x80B2_A8A0) + index as usize * 2) as i16 as i32;
    if platform::read_u8(actor + 0x92D) == 0 {
        step = -step;
    }
    let arrived = call3(FN_8015F4F0, angle.as_mut_ptr() as u32, step as u32, 0x40) != 0;

    let mut result = 0;
    if arrived {
        let next = platform::read_u8(actor + 0x92C).wrapping_add(1);
        platform::write_u8(actor + 0x92C, next);
        if next > 1 {
            result = 1;
        }
    }
    platform::write_u16(actor + 0x104, angle[0]);
    result
}

/// `0x802DCBFC` forwarder with the three-register shuffle `(second, second,
/// first)` and the hidden `r12 = second + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80a03270` at `0x80A03270` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03270_FUN_80a03270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the state word, moved into `r5`.
/// - `second`: the object word, moved into `r3` and left in `r4`; its `+0x18`
///   word is the hidden `r12` this-adjust pointer.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both words must be valid for the target helper.
///
/// # Confidence
/// medium - the shuffle and the `addi r12, r5, 0x18` are literal; the hidden
/// `r12` is modelled by `interface_call`, which reads the embedded descriptor.
pub unsafe fn fn_80a03270(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second `0x802DCBFC` forwarder, byte-identical to [`fn_80a03270`].
///
/// # Original
/// - Ghidra: `FUN_80a032a0` at `0x80A032A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a032a0_FUN_80a032a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the state word.
/// - `second`: the object word; the hidden `r12` is `second + 0x18`.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both words must be valid for the target helper.
///
/// # Confidence
/// medium - the instruction sequence is identical to [`fn_80a03270`].
pub unsafe fn fn_80a032a0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// 24-frame effect timer with a `24.0` x offset.
///
/// Same countdown polarity as [`fn_80ab1830`], but the effect x is
/// `24.0 + *(f32*)(this + 0x8EC)` and the layer argument is the literal `3`.
///
/// # Original
/// - Ghidra: `FUN_80a01700` at `0x80A01700` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a01700_FUN_80a01700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x918` is the countdown, `+0x8EC`/`+0x8F0` the
///   effect position.
///
/// # Side effects
/// Writes `+0x918`, then tail-branches to `0x80078470` with
/// `f1 = 24.0 + *(f32*)(this+0x8EC)`, `f2 = *(f32*)(this+0x8F0)`,
/// `r3 = *(u32*)0x80429DD0`, `r4 = 3`, `r5 = 1`.
///
/// # Safety
/// The actor and the effect manager must be live.
///
/// # Confidence
/// high - the ten instructions are decoded from the ELF and agree with the
/// truncated export up to the `li r0,24` reload; the `3` layer is literal even
/// though other callers of `0x80078470` use `0`/`1`/`2`.
pub unsafe fn fn_80a01700(this: usize) {
    let timer = platform::read_u32(this + 0x918);
    if timer != 0 {
        platform::write_u32(this + 0x918, timer - 1);
    }
    if platform::read_u32(this + 0x918) != 0 {
        return;
    }

    platform::write_u32(this + 0x918, 24);
    // observed: `lis r4,0x80B3` + `lfs -0x57A0(r4)` resolves to 0x80B2A860.
    let x = read_f32(crate::platform::rel(W139_DAT_80B2A860)) + read_f32(this + 0x8EC);
    let y = read_f32(this + 0x8F0);
    let manager = platform::read_u32(W139_PTR_80429DD0);
    let _ = w139_call5_f32x2(W139_FN_80078470, x, y, manager, 3, 1);
}

// --- 133b.1 `0x80A00D00` `daEnBuku_c` four-player carry ---------------------

/// Pulls each marked player two units toward the actor and snaps it on arrival.
///
/// The marker table is the four bytes at `+0x92E`: only slots holding `1` are
/// processed. For each one the player object from `0x8005F900(slot)` is pulled
/// along the normalised vector from the player's `x`/`y` to the actor's
/// `x`/`y + 17.0` (z component `0.0`) by `2.0` units. When both axis distances
/// to the target fall below `3.0`, the marker is cleared and the player is
/// snapped exactly onto `(x, y + 17.0, z of the actor)`; otherwise only `x`
/// and `y` are written and the player keeps its own `z`.
///
/// # Original
/// - Ghidra: `FUN_80a00d00` at `0x80A00D00` (424 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a00d00_FUN_80a00d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrying actor; `+0x92E..0x931` the four carry markers,
///   `+0xAC`/`+0xB0`/`+0xB4` its position.
///
/// # Side effects
/// Writes the position of up to four player objects and clears their carry
/// markers. Constants come from `0x80B2A850` (`3.0`), `0x80B2A854` (`0.0`),
/// `0x80B2A86C` (`17.0`) and `0x80B2A870` (`2.0`).
///
/// # Safety
/// A marker of `1` must correspond to a live player slot: the retail body does
/// not null-check the result of `0x8005F900`.
///
/// # Confidence
/// medium - the loop, the normalise call, the `2.0` pull and the `3.0` snap
/// window are literal in the export; the four-byte marker table and the
/// `17.0` carry height are `// inferred:` roles from the caller.
pub unsafe fn fn_80a00d00(this: usize) {
    let snap = read_f32(crate::platform::rel(0x80B2_A850));
    let carry = read_f32(crate::platform::rel(0x80B2_A86C));
    let step = read_f32(crate::platform::rel(0x80B2_A870));

    for slot in 0..4usize {
        if platform::read_u8(this + 0x92E + slot) != 1 {
            continue;
        }
        let player = call1(FN_8005F900, slot as u32) as usize;

        let mut direction = crate::platform::GuestLocal::new( [
            read_f32(this + 0xAC) - read_f32(player + 0xAC),
            (read_f32(this + 0xB0) + carry) - read_f32(player + 0xB0),
            read_f32(crate::platform::rel(0x80B2_A854)),
        ]);
        call1(0x8017_0A00, direction.as_mut_ptr() as u32);

        let next_x = read_f32(player + 0xAC) + step * direction[0];
        let next_y = read_f32(player + 0xB0) + step * direction[1];
        let target_y = read_f32(this + 0xB0) + carry;

        let (x, y, z) = if (read_f32(this + 0xAC) - next_x).abs() < snap
            && (target_y - next_y).abs() < snap
        {
            platform::write_u8(this + 0x92E + slot, 0);
            (read_f32(this + 0xAC), target_y, read_f32(this + 0xB4))
        } else {
            // observed: the pull arm leaves the player's z untouched.
            (next_x, next_y, read_f32(player + 0xB4))
        };

        write_f32(player + 0xAC, x);
        write_f32(player + 0xB0, y);
        write_f32(player + 0xB4, z);
    }
}
