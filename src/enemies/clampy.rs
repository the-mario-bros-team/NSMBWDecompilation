//! `daEnAkoya_c`: 14 functions.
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
    fn_80a01600(actor, 1);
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
    if fn_80a01690(actor) != 0 || platform::read_u32(actor + 0x90C) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_A85C))));
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let mut status = fn_80a01040(actor) as u8;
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
        fn_80a01900(actor);
        return;
    }

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(0x80B2_A854)) {
        let spun = platform::read_u16(actor + 0x926).wrapping_add(0x200);
        platform::write_u16(actor + 0x926, spun);
        let hit = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;

        // observed: Ghidra converts the signed halfword to float through GQR
        // moves; `angle` is the signed 16-bit value as a float.
        let angle = (spun as i16) as f32 as f64;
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
    if fn_80a01900(actor) != 0 {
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
    fn_80a01600(actor, 1);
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
            fn_80a00af0(actor);
            platform::write_u8(actor + 0x932, 0);
            call1(FN_8008C380, (actor + 0x148) as u32);
            call2_f64(W71_FN_8007FD10, read_f32(crate::platform::rel(0x80B2_A858)) as f64, (actor + 0x628) as u32);
        }
    } else {
        if platform::read_u8(actor + 0x932) == 0 {
            platform::write_u8(actor + 0x932, 1);
            call1(FN_8008C330, (actor + 0x148) as u32);
        }
        fn_80a00af0(actor);
    }

    if read_f32(crate::platform::rel(0x80B2_A8C8)) as f64 <= frame && platform::read_u8(actor + 0x934) == 0 {
        fn_80a012f0(actor);
        platform::write_u8(actor + 0x934, 1);
    }

    if call1(FN_80169020, (actor + 0x5C4) as u32) != 0 {
        // observed: the image passes `actor` in `r3` (`mr r3,r30` right before
        // the call); the callee declares no parameter in the export.
        fn_80a00b80(actor);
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
    fn_80a01600(actor, 0);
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
        fn_80a00c10(actor);
        fn_80a00ab0(actor);
        fn_80a00a90(actor);
        fn_80a00ad0(actor);
        platform::write_u8(actor + 0x935, 1);
    }

    if read_f32(crate::platform::rel(0x80B2_A8F4)) as f64 <= frame && platform::read_u8(actor + 0x934) == 0 {
        fn_80a01450(actor);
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
    fn_80a015b0();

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
