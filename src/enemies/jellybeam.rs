//! `daEnJellyFish_c`: 37 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Starts the swim-up stroke.
///
/// Clears the movement block, stores the swim-in rate `-2.5`, marks step `1`,
/// binds the `swim_up_st` clip and applies the `5.0` blend.
///
/// # Original
/// - Ghidra: `FUN_80a8cc20` at `0x80A8CC20` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8cc20_FUN_80a8cc20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0x360`, `+0x898`, rebinds `+0x584`.
///
/// # Safety
/// The resource at `+0x540` and the holders must be live.
///
/// # Confidence
/// high - every store and clip name is explicit.
pub unsafe fn fn_80a8cc20(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E774))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    platform::write_u32(actor + 0x898, platform::read_u32(crate::platform::rel(DAT_80B2E7EC)));

    let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F630) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( clip);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        ((clip_word.as_mut_ptr() as *mut u32)) as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E7F0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
}

/// Swims upward until the accumulated offset crosses zero, then binds the
/// `swim_up_ed` clip and moves to step `4`.
///
/// The export keeps GQR/`ldexpf` prologue and epilogue artefacts
/// (`unaff_GQR0`); they are decompiler noise from the paired-single helpers
/// and are omitted. The body itself is complete.
///
/// # Original
/// - Ghidra: `FUN_80a8ccd0` at `0x80A8CCD0` (656 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ccd0_FUN_80a8ccd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Steps the draw timer, the swim offset and the vertical motion block; may
/// rebind `+0x584` and switch state through the `+0xD4` vtable slot.
///
/// # Safety
/// The actor, its clip holders and its class vtable must be live.
///
/// # Confidence
/// medium - the flow is explicit, but the target-clear call
/// `FUN_80a8dd80()` lost its receiver and the GQR artefacts hide nothing
/// beyond the paired-single prologue.
pub unsafe fn fn_80a8ccd0(actor: usize) {
    if platform::read_u8(actor + 0x89C) == 0
        && platform::read_u32(actor + 0x8A0) == 1
        && platform::in_frame(crate::platform::rel(0x80A8_DD80u32), || fn_80a8dd80(actor)) != 0
    {
        platform::in_frame(crate::platform::rel(0x80A8_DE20u32), || fn_80a8de20(actor));
    }

    let draw = read_f32(actor + 0x8C4) + read_f32(crate::platform::rel(DAT_80B2E7F4));
    write_f32(actor + 0x8C4, draw);
    if read_f32(crate::platform::rel(DAT_80B2E7D8)) <= draw {
        write_f32(actor + 0x8C4, read_f32(crate::platform::rel(DAT_80B2E7D8)));
    }

    call1(FN_800955F0, actor as u32);

    let state = crate::game::layouts::DActor::at(actor as usize).action_state();
    if state == 1 {
        let step = read_f32(actor + 0x898) * read_f32(crate::platform::rel(DAT_80B2E7F8));
        write_f32(actor + 0x898, step);
        let total = read_f32(actor + 0x828) + step;
        write_f32(actor + 0x828, total);
        if total < read_f32(crate::platform::rel(DAT_80B2E768)) {
            platform::in_frame(crate::platform::rel(0x80A8_C1C0u32), || fn_80a8c1c0(actor + 0x6A8));
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if state == 2 {
        let rate = crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
        let half = rate / read_f32(crate::platform::rel(DAT_80B2E7C8));
        crate::game::layouts::DActor::at(actor as usize).set_action_state(3);
        write_f32(actor + 0x884, rate);
        write_f32(actor + 0x88C, read_f32(crate::platform::rel(DAT_80B2E768)));
        let gap = read_f32(actor + 0x688) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
        write_f32(actor + 0x888, half);
        if read_f32(crate::platform::rel(DAT_80B2E768)) != gap {
            let diff = half - rate;
            write_f32(
                actor + 0x88C,
                (read_f32(crate::platform::rel(DAT_80B2E7FC)) * rate * diff + diff * diff)
                    / (read_f32(crate::platform::rel(DAT_80B2E7FC)) * gap),
            );
        }
    } else if state == 3 {
        if read_f32(actor + 0x888).abs() < crate::game::layouts::DBaseActor::at(actor as usize).speed().y().abs() {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(actor + 0x88C));
            if call1(FN_80169020, (actor + 0x584) as u32) != 0
                && platform::read_u8(actor + 0x894) == 0
            {
                let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F648) as u32);
                let mut clip_word = crate::platform::GuestLocal::new( clip);
                call4(
                    FN_801651F0,
                    (actor + 0x584) as u32,
                    (actor + 0x544) as u32,
                    ((clip_word.as_mut_ptr() as *mut u32)) as u32,
                    0,
                );
                call3_f64(
                    FN_80169F80,
                    read_f32(crate::platform::rel(DAT_80B2E7F0)) as f64,
                    (actor + 0x544) as u32,
                    (actor + 0x584) as u32,
                );
                platform::write_u8(actor + 0x894, 1);
            }
        } else {
            // observed: the clip frame is compared to `+0x5AC - 1.0`; the
            // export round-trips the subtraction through `float`.
            let frame = call1_ret_f32(FN_80168080, (actor + 0x584) as u32) as f64;
            let expected =
                ((read_f32(actor + 0x5AC) as f64) - read_f32(crate::platform::rel(DAT_80B2E780)) as f64) as f32;
            if frame == expected as f64 {
                let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F63C) as u32);
                let mut clip_word = crate::platform::GuestLocal::new( clip);
                call4(
                    FN_801651F0,
                    (actor + 0x584) as u32,
                    (actor + 0x544) as u32,
                    ((clip_word.as_mut_ptr() as *mut u32)) as u32,
                    1,
                );
                call3_f64(
                    FN_80169F80,
                    read_f32(crate::platform::rel(DAT_80B2E7F0)) as f64,
                    (actor + 0x544) as u32,
                    (actor + 0x584) as u32,
                );
                platform::write_u8(actor + 0x894, 0);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(4);
            }
        }
    } else if state == 4 && call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E768)));
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DAT_80B73CB8) as u32,
        );
    }
}

/// Starts the swim-down stroke.
///
/// Uses `-0.4` as the vertical speed, or `2.5 * -0.4` when the deep flag
/// `+0x89D` is set; then marks step `1`, clears the wave-26 blend block and
/// stores the blend triple `(120, 6|7, 0.95)`.
///
/// # Original
/// - Ghidra: `FUN_80a8cf60` at `0x80A8CF60` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8cf60_FUN_80a8cf60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0x360` and the wave-26 blend triple at `+0x6A8`.
///
/// # Safety
/// The blend block at `+0x6A8` must be constructed.
///
/// # Confidence
/// high - the two branches and the four constants are explicit.
pub unsafe fn fn_80a8cf60(actor: usize) {
    if platform::read_u8(actor + 0x89D) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E778)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E800)) * read_f32(crate::platform::rel(DAT_80B2E778)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
    }
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    platform::in_frame(crate::platform::rel(0x80A8_C1C0u32), || fn_80a8c1c0(actor + 0x6A8));
    if platform::read_u8(actor + 0x89D) == 0 {
        fn_80a8c3b0(
            read_f32(crate::platform::rel(DAT_80B2E804)) as f64,
            read_f32(crate::platform::rel(DAT_80B2E810)) as f64,
            read_f32(crate::platform::rel(DAT_80B2E80C)) as f64,
            actor + 0x6A8,
        );
    } else {
        fn_80a8c3b0(
            read_f32(crate::platform::rel(DAT_80B2E804)) as f64,
            read_f32(crate::platform::rel(DAT_80B2E808)) as f64,
            read_f32(crate::platform::rel(DAT_80B2E80C)) as f64,
            actor + 0x6A8,
        );
    }
}

/// Dives toward the start position while the eye logic tracks the player.
///
/// The export prints `FUN_80a8db70()` and `FUN_80a8d970()` without their
/// receiver; both callees read `r3` as the actor, so it is passed here.
/// // inferred: dropped receivers.
///
/// # Original
/// - Ghidra: `FUN_80a8d020` at `0x80A8D020` (832 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d020_FUN_80a8d020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Steps the dive directory, the vertical motion block, the draw timer and
/// the countdown; several clip rebinds; may switch state through `+0xD4`.
///
/// # Safety
/// The actor, its clip holders and its class vtable must be live.
///
/// # Confidence
/// medium - the flow is explicit, but two callees lost their receiver in the
/// export and the state-4 branch folds three constant loads into the `else if`
/// condition.
pub unsafe fn fn_80a8d020(actor: usize) {
    if platform::read_u8(actor + 0x89D) == 0 {
        if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
            let target = platform::in_frame(crate::platform::rel(0x80A8_DB70u32), || fn_80a8db70(actor));
            platform::write_u8(actor + 0x89C, (target != 0) as u8);
            if target != 0 {
                platform::write_u8(actor + 0x89D, 1);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E800)) * read_f32(crate::platform::rel(DAT_80B2E778)));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
            }
        }
    } else {
        platform::in_frame(crate::platform::rel(0x80A8_D970u32), || fn_80a8d970(actor));
    }

    call1(FN_800955F0, actor as u32);

    let state = crate::game::layouts::DActor::at(actor as usize).action_state();
    if state == 1 {
        fn_80a8c310(actor + 0x6A8);
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y()
            <= read_f32(actor + 0x688)
                - read_f32(crate::platform::rel(DAT_80B2E814)) * read_f32(actor + 0x880)
        {
            let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F650) as u32);
            let mut clip_word = crate::platform::GuestLocal::new( clip);
            call4(
                FN_801651F0,
                (actor + 0x584) as u32,
                (actor + 0x544) as u32,
                ((clip_word.as_mut_ptr() as *mut u32)) as u32,
                1,
            );
            call3_f64(
                FN_80169F80,
                read_f32(crate::platform::rel(DAT_80B2E7F0)) as f64,
                (actor + 0x544) as u32,
                (actor + 0x584) as u32,
            );
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
        let draw = read_f32(actor + 0x8C4) - read_f32(crate::platform::rel(DAT_80B2E818));
        write_f32(actor + 0x8C4, draw);
        if draw <= read_f32(crate::platform::rel(DAT_80B2E81C)) {
            write_f32(actor + 0x8C4, read_f32(crate::platform::rel(DAT_80B2E81C)));
        }
    } else if state == 2 {
        let rate = crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
        let half = rate / read_f32(crate::platform::rel(DAT_80B2E820));
        write_f32(actor + 0x884, rate);
        write_f32(actor + 0x88C, read_f32(crate::platform::rel(DAT_80B2E768)));
        write_f32(actor + 0x888, half);
        let gap = (read_f32(actor + 0x688) - read_f32(actor + 0x880)) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
        if read_f32(crate::platform::rel(DAT_80B2E768)) != gap {
            let diff = half - rate;
            write_f32(
                actor + 0x88C,
                (read_f32(crate::platform::rel(DAT_80B2E7FC)) * rate * diff + diff * diff)
                    / (read_f32(crate::platform::rel(DAT_80B2E7FC)) * gap),
            );
        }
        let frame = call2_ret_f32(FN_80167B80, (actor + 0x78C) as u32, 0);
        fn_80a8c3b0(
            ((frame as f64) - read_f32(crate::platform::rel(DAT_80B2E780)) as f64) as f32 as f64,
            read_f32(crate::platform::rel(DAT_80B2E824)) as f64,
            read_f32(crate::platform::rel(DAT_80B2E828)) as f64,
            actor + 0x6A8,
        );
        crate::game::layouts::DActor::at(actor as usize).set_action_state(3);
    } else if state == 3 {
        if read_f32(actor + 0x888).abs() < crate::game::layouts::DBaseActor::at(actor as usize).speed().y().abs() {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(actor + 0x88C));
            if call1(FN_80169020, (actor + 0x584) as u32) != 0
                && platform::read_u8(actor + 0x894) == 0
            {
                let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F660) as u32);
                let mut clip_word = crate::platform::GuestLocal::new( clip);
                call4(
                    FN_801651F0,
                    (actor + 0x584) as u32,
                    (actor + 0x544) as u32,
                    ((clip_word.as_mut_ptr() as *mut u32)) as u32,
                    0,
                );
                call3_f64(
                    FN_80169F80,
                    read_f32(crate::platform::rel(DAT_80B2E7F0)) as f64,
                    (actor + 0x544) as u32,
                    (actor + 0x584) as u32,
                );
                platform::write_u8(actor + 0x894, 1);
                crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(read_f32(crate::platform::rel(DAT_80B2E81C)));
                crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(read_f32(crate::platform::rel(DAT_80B2E82C)));
                crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(read_f32(crate::platform::rel(DAT_80B2E830)));
            }
            let draw = read_f32(actor + 0x8C4) - read_f32(crate::platform::rel(DAT_80B2E7F4));
            write_f32(actor + 0x8C4, draw);
            if draw <= read_f32(crate::platform::rel(DAT_80B2E768)) {
                write_f32(actor + 0x8C4, read_f32(crate::platform::rel(DAT_80B2E768)));
            }
            fn_80a8c310(actor + 0x6A8);
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E768)));
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(actor + 0x688) - read_f32(actor + 0x880));
            platform::write_u32(actor + 0x890, 0xF);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(4);
        }
    } else if state == 4 {
        let remaining = (platform::read_u32(actor + 0x890) as i32) - 1;
        platform::write_u32(actor + 0x890, remaining as u32);
        if remaining < 1 {
            platform::write_u32(actor + 0x890, 0);
            platform::write_u8(actor + 0x894, 0);
            platform::write_u8(actor + 0x89C, 0);
            platform::write_u8(actor + 0x89D, 0);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(read_f32(crate::platform::rel(DAT_80B2E7C0)));
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(read_f32(crate::platform::rel(DAT_80B2E834)));
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(read_f32(crate::platform::rel(DAT_80B2E838)));
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(DAT_80B73CF8) as u32,
            );
        }
    }
}

/// Ends the dive and starts the next idle cycle.
///
/// Rebinds the `wait` clip, reseeds the `+0x890` countdown with
/// `random(200) + 100`, snapshots the current position into
/// `+0x698..+0x6A0`, and clears the dive flags.
///
/// # Original
/// - Ghidra: `FUN_80a8d370` at `0x80A8D370` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d370_FUN_80a8d370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Rebinds `+0x584`, writes the countdown and the dive reference position.
///
/// # Safety
/// The clip holders must be live.
///
/// # Confidence
/// high - every store and the two clip calls are explicit.
pub unsafe fn fn_80a8d370(actor: usize) {
    let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F610) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( clip);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        ((clip_word.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E7F0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    let countdown = call1(FN_800B2ED0, 200) as i32 + 100;
    platform::write_u32(actor + 0x890, countdown as u32);
    platform::write_u32(actor + 0x698, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    platform::write_u32(actor + 0x69C, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::write_u32(actor + 0x6A0, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());
    platform::write_u8(actor + 0x690, 0);
    platform::write_u32(actor + 0x694, platform::read_u32(crate::platform::rel(DAT_80B2E7F4)));
    platform::write_u32(actor + 0x8A0, 0);
    platform::write_u8(actor + 0x89D, 0);
}

/// Bobs at the dive depth and returns to the previous state at either
/// turning point.
///
/// The export prints `FUN_80a8d970()` without its receiver; the callee reads
/// `r3` as the actor, so it is passed here. // inferred: dropped receiver.
///
/// # Original
/// - Ghidra: `FUN_80a8d430` at `0x80A8D430` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d430_FUN_80a8d430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Moves `+0xB0` between `+0x69C - 4.0` and `+0x69C + 4.0`, steps the
/// countdown, and may switch state through `+0xD4`.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// medium - the bob flow is explicit, but the dropped receiver of
/// `FUN_80a8d970()` and the `else if` constant loads are inferred.
pub unsafe fn fn_80a8d430(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A8_D970u32), || fn_80a8d970(actor));

    if platform::read_u8(actor + 0x690) == 0 {
        let next = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(DAT_80B2E848));
        let floor = read_f32(actor + 0x69C) - read_f32(crate::platform::rel(DAT_80B2E81C));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(next);
        if next <= floor {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(floor);
            platform::write_u8(actor + 0x690, 1);
        }
    } else {
        let ceiling = read_f32(crate::platform::rel(DAT_80B2E81C)) + read_f32(actor + 0x69C);
        // observed: `lfd f0,0xD8(r31)` (0x80B2E840, the double 0.98) / `fmul` /
        // `frsp`: a double constant, not the f32 at its first word.
        let step = (read_f32(actor + 0x694) as f64 * read_f64(crate::platform::rel(DAT_80B2E840))) as f32;
        write_f32(actor + 0x694, step);
        let next = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + step;
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(next);
        if ceiling <= next {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(ceiling);
            platform::write_u8(actor + 0x690, 0);
            platform::write_u32(actor + 0x694, platform::read_u32(crate::platform::rel(DAT_80B2E7F4)));
        }
    }

    let remaining = (platform::read_u32(actor + 0x890) as i32) - 1;
    platform::write_u32(actor + 0x890, remaining as u32);
    if remaining < 1 || platform::read_u8(actor + 0x89C) != 0 {
        if platform::read_u8(actor + 0x89C) == 0 {
            platform::write_u8(actor + 0x89D, 0);
        } else {
            platform::write_u8(actor + 0x89D, 1);
        }
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() == read_f32(crate::platform::rel(DAT_80B2E81C)) + read_f32(actor + 0x69C)
            || crate::game::layouts::DBaseActor::at(actor as usize).pos().y() == read_f32(actor + 0x69C) - read_f32(crate::platform::rel(DAT_80B2E81C))
        {
            platform::write_u32(actor + 0x890, 0);
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(DAT_80B73D38) as u32,
            );
        }
    }
}

/// Surfaces and hands control back to the actor's own frame step.
///
/// Rebinds `swim_up_st`, sets the animation frame to `0.0` and the time to
/// `23.0`, then applies the `5.0` blend, calls the `0x800A16A0` bookkeeping
/// step and rewrites the movement block from the `main.dol` globals at
/// `0x8042C1B8..0x8042C1C0`.
///
/// # Original
/// - Ghidra: `FUN_80a8d580` at `0x80A8D580` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d580_FUN_80a8d580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Rebinds `+0x584`, writes `+0x114`, the movement block, three 16-bit angles,
/// `+0x45D` and `+0x8C0`.
///
/// # Safety
/// The clip holders must be live.
///
/// # Confidence
/// high - every store is explicit; the three copied globals are kept by
/// address.
pub unsafe fn fn_80a8d580(actor: usize) {
    let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F630) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( clip);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        ((clip_word.as_mut_ptr() as *mut u32)) as u32,
        1,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(DAT_80B2E84C)) as f64,
        (actor + 0x584) as u32,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E7F0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    call1(FN_800A16A0, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(DAT_8042C1B8)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(actor + 0x414)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(DAT_8042C1BC)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(DAT_80B2E768)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(read_f32(crate::platform::rel(DAT_80B2E768)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(DAT_8042C1C0)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(read_f32(crate::platform::rel(DAT_80B2E768)));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    platform::write_u8(actor + 0x45D, 1);
    platform::write_u8(actor + 0x8C0, 0);
}


/// Chooses the eye state: target search when the chain query is non-zero,
/// proximity test otherwise.
///
/// The chain query is `vtable+0x28` on the object at `+0x394`; its result is
/// then asked `vtable+0x14` with the state descriptor `0x80B73CB8`. The
/// export prints both calls without a receiver; the receiver is the returned
/// object and the object at `+0x394` respectively. // inferred: dropped
/// receivers.
///
/// # Original
/// - Ghidra: `FUN_80a8d970` at `0x80A8D970` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8d970_FUN_80a8d970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x89C`, `+0x8A0` and `+0x618`, and may rebind the eye clip.
///
/// # Safety
/// The object at `+0x394`, its vtable and the eye holder must be live.
///
/// # Confidence
/// medium - the branch structure is explicit; two virtual receivers are
/// inferred from the surrounding call sites.
pub unsafe fn fn_80a8d970(actor: usize) {
    let owner = platform::read_u32(actor + 0x394) as usize;
    let queried = call1(
        platform::read_u32(owner + 0x28) as usize,
        (actor + 0x394) as u32,
    ) as usize;
    let queried_vtable = platform::read_u32(queried) as usize;
    let result = call2(
        platform::read_u32(queried_vtable + 0x14) as usize,
        queried as u32,
        crate::platform::rel(DAT_80B73CB8) as u32,
    );

    if result != 0 {
        let found = platform::in_frame(crate::platform::rel(0x80A8_DB70u32), || fn_80a8db70(actor));
        platform::write_u8(actor + 0x89C, (found != 0) as u8);
    } else {
        let found = platform::in_frame(crate::platform::rel(0x80A8_DAE0u32), || fn_80a8dae0(actor));
        platform::write_u8(actor + 0x89C, (found != 0) as u8);
    }

    if platform::read_u8(actor + 0x89C) == 0
        || platform::read_u32(actor + 0x8A0) != 0
        || read_f32(actor + 0x618) <= read_f32(crate::platform::rel(DAT_80B2E768))
    {
        if platform::read_u8(actor + 0x89C) == 0
            && platform::read_u32(actor + 0x8A0) == 1
            && platform::in_frame(crate::platform::rel(0x80A8_DD80u32), || fn_80a8dd80(actor)) != 0
        {
            platform::in_frame(crate::platform::rel(0x80A8_DE20u32), || fn_80a8de20(actor));
        }
    } else {
        platform::write_u32(actor + 0x8A0, 1);
        let clip = call2(FN_8023A200, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F670) as u32);
        let mut clip_word = crate::platform::GuestLocal::new( clip);
        call5(
            FN_80166BD0,
            (actor + 0x5EC) as u32,
            (actor + 0x544) as u32,
            ((clip_word.as_mut_ptr() as *mut u32)) as u32,
            0,
            4,
        );
        call3(FN_80166F40, (actor + 0x5EC) as u32, 1, 0);
        call3_f64(
            FN_80166F10,
            read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
            (actor + 0x5EC) as u32,
            0,
        );
        call3_f64(
            FN_80166EF0,
            read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
            (actor + 0x5EC) as u32,
            0,
        );
        call3_f64(
            FN_80169F80,
            read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
            (actor + 0x544) as u32,
            (actor + 0x5EC) as u32,
        );
    }
}

/// Tests whether the locked player is inside the `200.0` / `200.0` band.
///
/// # Original
/// - Ghidra: `FUN_80a8dae0` at `0x80A8DAE0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8dae0_FUN_80a8dae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor whose locked slot is `+0x8A8`.
///
/// # Returns
/// `1` when the player exists and both planar distances are below `200.0`;
/// `0` otherwise.
///
/// # Side effects
/// None; the lookup at `0x8005F900` is a pure query.
///
/// # Safety
/// The player table behind `0x8005F900` must be initialised.
///
/// # Confidence
/// high - the two distance tests and the limit are explicit.
pub unsafe fn fn_80a8dae0(actor: usize) -> u32 {
    let target = call1(FN_8005F900, platform::read_u32(actor + 0x8A8)) as usize;
    if target == 0
        || read_f32(crate::platform::rel(DAT_80B2E7C8))
            <= (read_f32(target + 0xB0) - read_f32(actor + 0xB0)).abs()
        || read_f32(crate::platform::rel(DAT_80B2E7C8))
            <= (read_f32(target + 0xAC) - read_f32(actor + 0xAC)).abs()
    {
        0
    } else {
        1
    }
}

/// Searches the four player slots for a target below the actor.
///
/// The export keeps GQR/`ldexpf` prologue and epilogue artefacts
/// (`unaff_GQR0`); they are decompiler noise from the paired-single helpers
/// and are omitted.
///
/// The successful branch calls the candidate's `vtable+0x6C` without a
/// receiver and stores only the first byte of the returned pointer into
/// `+0x8A8`. The receiver is taken to be the candidate actor (the same
/// convention as every other `+0x60` vtable call in this file).
/// // inferred: dropped receiver; `// unknown:` why only the first byte is
/// stored.
///
/// # Original
/// - Ghidra: `FUN_80a8db70` at `0x80A8DB70` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8db70_FUN_80a8db70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor doing the search.
///
/// # Returns
/// `1` when a slot was found (and stores it in `+0x8A8`), `0` otherwise.
///
/// # Side effects
/// Writes `+0x8A8` and the `+0x8B8` lock flag.
///
/// # Safety
/// The player table and the candidate vtables must be live.
///
/// # Confidence
/// medium - the loop and every comparison are explicit; the virtual receiver
/// and the first-byte store are inferred from the export's shape.
pub unsafe fn fn_80a8db70(actor: usize) -> u32 {
    if platform::read_u8(actor + 0x8B8) != 0 {
        let target = call1(FN_8005F900, platform::read_u32(actor + 0x8A8)) as usize;
        if target != 0
            && read_f32(target + 0xB0)
                < read_f32(actor + 0xB0) - read_f32(crate::platform::rel(DAT_80B2E85C))
            && (read_f32(target + 0xB0) - read_f32(actor + 0xB0)).abs()
                < read_f32(crate::platform::rel(DAT_80B2E860))
            && (read_f32(target + 0xAC) - read_f32(actor + 0xAC)).abs()
                < read_f32(crate::platform::rel(DAT_80B2E864))
        {
            return 1;
        }
    }

    for index in 0..4u32 {
        if platform::read_u8(actor + 0x8B8) != 0
            && platform::read_u32(actor + 0x8A8) == index
        {
            continue;
        }
        let candidate = call1(FN_8005F900, index) as usize;
        if candidate == 0 {
            continue;
        }

        // observed: the export promotes the loop comparisons to `double`,
        // rounding the vertical difference through `float` on the way.
        let below = (read_f32(candidate + 0xB0) as f64)
            < (((read_f32(actor + 0xB0) as f64) - (read_f32(crate::platform::rel(DAT_80B2E85C)) as f64)) as f32)
                as f64;
        let near_y = ((((read_f32(candidate + 0xB0) as f64)
            - (read_f32(actor + 0xB0) as f64)) as f32)
            .abs() as f64)
            < (read_f32(crate::platform::rel(DAT_80B2E860)) as f64);
        let near_x = ((read_f32(candidate + 0xAC) - read_f32(actor + 0xAC)).abs() as f64)
            < (read_f32(crate::platform::rel(DAT_80B2E864)) as f64);

        if below && near_y && near_x {
            let vtable = platform::read_u32(candidate + 0x60) as usize;
            let name = call1(
                platform::read_u32(vtable + 0x6C) as usize,
                candidate as u32,
            ) as usize;
            // `extsb r4,r4; stw r4,0x8a8`: the byte is stored sign-extended.
            platform::write_u32(actor + 0x8A8, platform::read_u8(name) as i8 as i32 as u32);
            platform::write_u8(actor + 0x8B8, 1);
            return 1;
        }
    }

    platform::write_u8(actor + 0x8B8, 0);
    0
}

/// Copies the locked player's position into a caller buffer.
///
/// # Original
/// - Ghidra: `FUN_80a8dd20` at `0x80A8DD20` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8dd20_FUN_80a8dd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `out` - writable three-word buffer.
/// * `actor` - `kurage` actor whose locked slot is `+0x8A8`.
///
/// # Side effects
/// Writes `out[0..2]` when the slot is non-negative and resolves.
///
/// # Safety
/// `out` must be a valid three-word buffer.
///
/// # Confidence
/// high - both guards and the three word copies are explicit.
pub unsafe fn fn_80a8dd20(out: usize, actor: usize) {
    if (platform::read_u32(actor + 0x8A8) as i32) >= 0 {
        let target = call1(FN_8005F900, platform::read_u32(actor + 0x8A8)) as usize;
        if target != 0 {
            platform::write_u32(out, platform::read_u32(target + 0xAC));
            platform::write_u32(out + 4, platform::read_u32(target + 0xB0));
            platform::write_u32(out + 8, platform::read_u32(target + 0xB4));
        }
    }
}

/// Steps the eye yaw and pitch toward the locked player.
///
/// Both axes are clamped by `0x8015F470` with the per-axis limits `0.03`
/// (yaw) and `0.02` (pitch), then handed to [`fn_80a8e0a0`].
///
/// # Original
/// - Ghidra: `FUN_80a8dd80` at `0x80A8DD80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8dd80_FUN_80a8dd80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Returns
/// `1` when both axis steps report success, `0` otherwise.
///
/// # Side effects
/// Writes `+0x8AC`/`+0x8B0` and the eye material.
///
/// # Safety
/// The eye material and the slot table must be live.
///
/// # Confidence
/// high - the two calls, their limits and the combined result test are
/// explicit.
pub unsafe fn fn_80a8dd80(actor: usize) -> u32 {
    let yaw = call3_f64_f64(
        FN_8015F470,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        read_f32(crate::platform::rel(DAT_80B2E868)) as f64,
        (actor + 0x8AC) as u32,
    );
    let pitch = call3_f64_f64(
        FN_8015F470,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        read_f32(crate::platform::rel(DAT_80B2E86C)) as f64,
        (actor + 0x8B0) as u32,
    );
    platform::in_frame(crate::platform::rel(0x80A8_E0A0u32), || fn_80a8e0a0(
        read_f32(actor + 0x8AC) as f64,
        read_f32(actor + 0x8B0) as f64,
        actor,
    ));
    if yaw != 0 && pitch != 0 {
        1
    } else {
        0
    }
}

/// Resets the eye tracking and restores the default eye clip.
///
/// # Original
/// - Ghidra: `FUN_80a8de20` at `0x80A8DE20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8de20_FUN_80a8de20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Clears `+0x8AC`/`+0x8B0`, `+0x618` and `+0x8A0`; rebinds the eye clip and
/// resets its frame/rate.
///
/// # Safety
/// The eye holder and the model holder must be live.
///
/// # Confidence
/// medium - the flow is explicit, but the export prints the
/// `FUN_80a8e0a0(dVar2,dVar2)` call without its actor argument.
pub unsafe fn fn_80a8de20(actor: usize) {
    write_f32(actor + 0x8AC, read_f32(crate::platform::rel(DAT_80B2E768)));
    write_f32(actor + 0x8B0, read_f32(crate::platform::rel(DAT_80B2E768)));
    platform::in_frame(crate::platform::rel(0x80A8_E0A0u32), || fn_80a8e0a0(
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        actor,
    ));
    write_f32(actor + 0x618, read_f32(crate::platform::rel(DAT_80B2E768)));
    platform::write_u32(actor + 0x8A0, 0);

    let clip = call2(FN_8023A200, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F618) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( clip);
    call5(
        FN_80166BD0,
        (actor + 0x5EC) as u32,
        (actor + 0x544) as u32,
        ((clip_word.as_mut_ptr() as *mut u32)) as u32,
        0,
        4,
    );
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(DAT_80B2E780)) as f64,
        (actor + 0x5EC) as u32,
        0,
    );
    call3_f64(
        FN_80166EF0,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x5EC) as u32,
        0,
    );
    call3(FN_80166F40, (actor + 0x5EC) as u32, 0, 0);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5EC) as u32,
    );
}

/// Recomputes the eye yaw/pitch from the delta to the locked player.
///
/// The pitch delta is scaled by `0.2` and divided by `100.0`; the yaw delta
/// uses the `0.15` gain and the `48.0` divisor. Both are clamped
/// (`+/-0.2` pitch, `+/-0.15` yaw). When the pitch is inside the
/// `[-0.2,-0.1]` or `[0.1,0.2]` band, the yaw is further clamped to
/// `+/-0.06`. The results are then passed to `0x8015F470` and
/// [`fn_80a8e0a0`].
///
/// The export keeps GQR/`ldexpf` prologue and epilogue artefacts
/// (`unaff_GQR0`); they are decompiler noise and are omitted.
///
/// # Original
/// - Ghidra: `FUN_80a8def0` at `0x80A8DEF0` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8def0_FUN_80a8def0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x8AC`/`+0x8B0` and the eye material; no other field changes.
///
/// # Safety
/// The locked player and the eye material must be resolvable.
///
/// # Confidence
/// medium - the arithmetic is explicit, but the export's two GQR blocks are
/// artefacts and the first `fn_80a8dd20` output is only used for its X word.
pub unsafe fn fn_80a8def0(actor: usize) {
    if platform::read_u32(actor + 0x8A0) == 1 && platform::read_u8(actor + 0x89C) != 0 {
        let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::in_frame(crate::platform::rel(0x80A8_DD20u32), || fn_80a8dd20(first.as_mut_ptr() as usize, actor));
        let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::in_frame(crate::platform::rel(0x80A8_DD20u32), || fn_80a8dd20(second.as_mut_ptr() as usize, actor));

        let yaw_delta = ((read_f32(crate::platform::rel(DAT_80B2E870))
            * (f32::from_bits(first[0]) - read_f32(actor + 0xAC)))
            / read_f32(crate::platform::rel(DAT_80B2E864))) as f64;
        let pitch_delta = (((read_f32(crate::platform::rel(DAT_80B2E7F4)) as f64
            * (f32::from_bits(second[1]) - read_f32(actor + 0xB0)) as f64)
            as f32)
            / read_f32(crate::platform::rel(DAT_80B2E874))) as f64;

        let mut pitch = read_f32(crate::platform::rel(DAT_80B2E7F4)) as f64;
        if pitch_delta < pitch {
            pitch = pitch_delta;
            if pitch_delta <= read_f32(crate::platform::rel(DAT_80B2E878)) as f64 {
                pitch = read_f32(crate::platform::rel(DAT_80B2E878)) as f64;
            }
        }

        let mut yaw = read_f32(crate::platform::rel(DAT_80B2E870)) as f64;
        if yaw_delta < yaw {
            yaw = yaw_delta;
            if yaw_delta <= read_f32(crate::platform::rel(DAT_80B2E87C)) as f64 {
                yaw = read_f32(crate::platform::rel(DAT_80B2E87C)) as f64;
            }
        }

        let mut out_yaw = yaw;
        if (pitch <= read_f32(crate::platform::rel(DAT_80B2E880)) as f64
            && read_f32(crate::platform::rel(DAT_80B2E878)) as f64 <= pitch)
            || (read_f32(crate::platform::rel(DAT_80B2E884)) as f64 <= pitch
                && pitch <= read_f32(crate::platform::rel(DAT_80B2E7F4)) as f64)
        {
            out_yaw = read_f32(crate::platform::rel(DAT_80B2E888)) as f64;
            if out_yaw < yaw {
                out_yaw = yaw;
                if read_f32(crate::platform::rel(DAT_80B2E88C)) as f64 <= yaw {
                    out_yaw = read_f32(crate::platform::rel(DAT_80B2E88C)) as f64;
                }
            }
        }

        call3_f64_f64(
            FN_8015F470,
            out_yaw,
            read_f32(crate::platform::rel(DAT_80B2E868)) as f64,
            (actor + 0x8AC) as u32,
        );
        call3_f64_f64(
            FN_8015F470,
            pitch,
            read_f32(crate::platform::rel(DAT_80B2E86C)) as f64,
            (actor + 0x8B0) as u32,
        );
        platform::in_frame(crate::platform::rel(0x80A8_E0A0u32), || fn_80a8e0a0(
            read_f32(actor + 0x8AC) as f64,
            read_f32(actor + 0x8B0) as f64,
            actor,
        ));
    }
}

/// Writes the eye rotation into the `mat_kurage_eye` material.
///
/// The `+0x548` pointer is queried through its vtable slot `+0x8` with the
/// tag `0x802F8FF0`; when the query fails the object is replaced by null.
/// `0x8023B760` builds the material record, `0x8025C660` fills a 68-byte
/// record, and `0x8025C470` returns the parameter block whose flag word is
/// cleared and whose words `5`/`6` receive the yaw/pitch.
///
/// # Original
/// - Ghidra: `FUN_80a8e0a0` at `0x80A8E0A0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e0a0_FUN_80a8e0a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `yaw` - first eye angle, stored at word 5.
/// * `pitch` - second eye angle, stored at word 6.
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Clears material flag `0x8` and writes two material words.
///
/// # Safety
/// The material list at `+0x548`, its vtable and the material name must be
/// live.
///
/// # Confidence
/// medium - all three material helpers are outside this REL and their exact
/// record layout is inferred from the two writes.
pub unsafe fn fn_80a8e0a0(yaw: f64, pitch: f64, actor: usize) {
    let mut material_word = crate::platform::GuestLocal::new( call1(FN_80168400, (actor + 0x544) as u32));
    let mut tag = crate::platform::GuestLocal::new( [VT_802F8FF0 as u32]);
    let mut found = false;
    let holder = platform::read_u32(actor + 0x548) as usize;
    if holder != 0 {
        let holder_vtable = platform::read_u32(holder) as usize;
        if call2(
            platform::read_u32(holder_vtable + 8) as usize,
            holder as u32,
            tag.as_mut_ptr() as u32,
        ) != 0
        {
            found = true;
        }
    }
    let target = if found { holder } else { 0 };

    let material = call2(
        FN_8023B760,
        ((material_word.as_mut_ptr() as *mut u32)) as u32,
        crate::platform::rel(STR_80B4F680) as u32,
    ) as usize;
    let mut record = crate::platform::GuestLocal::new( [0u32; 17]);
    call3(
        FN_8025C660,
        record.as_mut_ptr() as u32,
        target as u32,
        platform::read_u32(material + 0xC),
    );
    let out = call2(FN_8025C470, record.as_mut_ptr() as u32, 0) as usize;
    platform::write_u32(out, platform::read_u32(out) & 0xFFFF_FFF7);
    write_f32(out + 20, yaw as f32);
    write_f32(out + 24, pitch as f32);
}

/// Advances the eye blend and blinks on a `0..1` ramp.
///
/// When the mode is `0`, a blend below `1.0` asks `0x80166F30` whether the
/// eye animation finished and reloads the `150.0`-bounded random interval;
/// otherwise the blend is decremented by `1.0` per frame.
///
/// The export prints the first `0x80166F10` call with only two arguments; the
/// missing `double` is the `0.0` used by the other branch and by every other
/// call site. // inferred: dropped `double`.
///
/// # Original
/// - Ghidra: `FUN_80a8e190` at `0x80A8E190` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e190_FUN_80a8e190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// May write `+0x618` and the eye animation holder.
///
/// # Safety
/// The eye holder must be live.
///
/// # Confidence
/// medium - the branches are explicit; one `double` argument is missing from
/// the export.
pub unsafe fn fn_80a8e190(actor: usize) {
    if platform::read_u32(actor + 0x8A0) != 0 {
        return;
    }
    if read_f32(actor + 0x618) < read_f32(crate::platform::rel(DAT_80B2E780)) {
        call3_f64(
            FN_80166F10,
            read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
            (actor + 0x5EC) as u32,
            0,
        );
        if call3_f64(
            FN_80166F30,
            read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
            (actor + 0x5EC) as u32,
            0,
        ) != 0
        {
            let interval = call1_f64_ret_f32(FN_800B2F10, read_f32(crate::platform::rel(DAT_80B2E890)) as f64);
            write_f32(actor + 0x618, interval);
        }
    } else {
        call3_f64(
            FN_80166F10,
            read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
            (actor + 0x5EC) as u32,
            0,
        );
        write_f32(actor + 0x618, read_f32(actor + 0x618) - read_f32(crate::platform::rel(DAT_80B2E780)));
    }
}

/// Drives the `50.0..70.0` eye timer up and down.
///
/// The timer is enabled by `+0x89E`. While `+0x87C` is set it rises by `2.0`
/// until `70.0` and clears the direction; otherwise it falls by `2.0` until
/// `50.0`, sets the direction and clears the enable flag.
///
/// # Original
/// - Ghidra: `FUN_80a8e240` at `0x80A8E240` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e240_FUN_80a8e240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x878`, `+0x87C` and, at the bottom, `+0x89E`.
///
/// # Safety
/// The three words must be writable.
///
/// # Confidence
/// high - both ramps and all three limits are explicit.
pub unsafe fn fn_80a8e240(actor: usize) {
    if platform::read_u8(actor + 0x89E) == 0 {
        return;
    }
    if platform::read_u8(actor + 0x87C) != 0 {
        let next = read_f32(actor + 0x878) + read_f32(crate::platform::rel(DAT_80B2E7FC));
        write_f32(actor + 0x878, next);
        if next < read_f32(crate::platform::rel(DAT_80B2E894)) {
            return;
        }
        write_f32(actor + 0x878, read_f32(crate::platform::rel(DAT_80B2E894)));
        platform::write_u8(actor + 0x87C, 0);
        return;
    }
    let next = read_f32(actor + 0x878) - read_f32(crate::platform::rel(DAT_80B2E7FC));
    write_f32(actor + 0x878, next);
    if read_f32(crate::platform::rel(DAT_80B2E7D4)) < next {
        return;
    }
    write_f32(actor + 0x878, read_f32(crate::platform::rel(DAT_80B2E7D4)));
    platform::write_u8(actor + 0x87C, 1);
    platform::write_u8(actor + 0x89E, 0);
}

/// State callback: `0x8015F800(state, 0)` plus an optional
/// `0x802B9280(state)` when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80a8e810` at `0x80A8E810` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e810_FUN_80a8e810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object or null.
/// * `mode` - selector; values above zero run the second callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// The two engine callbacks.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - the body is identical to [`fn_80a8b8d0`].
pub unsafe fn fn_80a8e810(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second copy of the same state callback.
///
/// # Original
/// - Ghidra: `FUN_80a8e870` at `0x80A8E870` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e870_FUN_80a8e870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object or null.
/// * `mode` - selector; values above zero run the second callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// The two engine callbacks.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - byte-for-byte the same body as [`fn_80a8e810`].
pub unsafe fn fn_80a8e870(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Constant producer, returns `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80a8e8d0` at `0x80A8E8D0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e8d0_FUN_80a8e8d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80358004`. // unknown: the object behind it is outside this
/// REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `li`/`blr` body.
pub unsafe fn fn_80a8e8d0() -> u32 {
    0x8035_8004
}

/// Constant producer, returns `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80a8e8e0` at `0x80A8E8E0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e8e0_FUN_80a8e8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`. // unknown: the object behind it is outside this
/// REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `li`/`blr` body.
pub unsafe fn fn_80a8e8e0() -> u32 {
    0x8035_7BF4
}

/// Walks up to five `+0x30` owner links and returns the first node whose
/// parent satisfies the virtual `+0xC` query.
///
/// Each test asks the *parent* (`node + 0x30`) through its vtable slot `+0xC`
/// and returns the current node when the answer is non-zero. After five
/// failed tests the function recurses on the next parent.
///
/// # Original
/// - Ghidra: `FUN_80a8e9d0` at `0x80A8E9D0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8e9d0_FUN_80a8e9d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None; the query is read-only.
///
/// # Safety
/// The `+0x30` chain and every vtable must be live.
///
/// # Confidence
/// high - the five unrolled tests and the recursion tail are explicit.
pub unsafe fn fn_80a8e9d0(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let parent = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(parent) as usize;
        if call1(
            platform::read_u32(vtable + 0xC) as usize,
            parent as u32,
        ) != 0
        {
            return current;
        }
        current = parent;
    }
    platform::in_frame(crate::platform::rel(0x80A8_E9D0u32), || fn_80a8e9d0(platform::read_u32(current + 0x30) as usize))
}

/// Compares the class name after the last `:` with the requested suffix.
///
/// `0x802E1C40` is a `strchr`-like search for `':'`; both strings advance past
/// their colon before `0x802E1AB4` (a `strcmp`-like compare) runs.
///
/// When the object's name has no colon, the original still passes
/// `result + 1`; that is preserved. // observed: the export prints
/// `iVar1 + 1` unconditionally.
///
/// # Original
/// - Ghidra: `FUN_80a8eab0` at `0x80A8EAB0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8eab0_FUN_80a8eab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object whose `vtable+0x20` returns its name.
/// * `name` - requested name.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both strings and the object's vtable must be valid.
///
/// # Confidence
/// high - the two string helpers and the compare are explicit.
pub unsafe fn fn_80a8eab0(this: usize, name: usize) -> bool {
    let colon = call2(FN_802E1C40, name as u32, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };
    let vtable = platform::read_u32(this) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, this as u32) as usize;
    let own_colon = call2(FN_802E1C40, own as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, tail as u32) == 0
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8eb70` at `0x80A8EB70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8eb70_FUN_80a8eb70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a8eb70(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8eba0` at `0x80A8EBA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8eba0_FUN_80a8eba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a8eba0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Releases the three model holders after resetting their blends.
///
/// Both light blends (`+0xE4`, `+0x110`) receive the current `+0x180` factor
/// through `0x80167B20`, then the three holders (`+0xE4`, `+0x110`, `+0x13C`)
/// run their vtable slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80a8bfa0` at `0x80A8BFA0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8bfa0_FUN_80a8bfa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor being torn down.
///
/// # Side effects
/// Two blend writes and three virtual releases.
///
/// # Safety
/// The three holders and their vtables must be live.
///
/// # Confidence
/// high - all five calls and the receiver of every one are explicit.
pub unsafe fn fn_80a8bfa0(actor: usize) {
    call3_f64(
        FN_80167B20,
        read_f32(actor + 0x180) as f64,
        (actor + 0xE4) as u32,
        0,
    );
    call3_f64(
        FN_80167B20,
        read_f32(actor + 0x180) as f64,
        (actor + 0x110) as u32,
        0,
    );
    let first_vtable = platform::read_u32(actor + 0xE4) as usize;
    call1(
        platform::read_u32(first_vtable + 0x14) as usize,
        (actor + 0xE4) as u32,
    );
    let second_vtable = platform::read_u32(actor + 0x110) as usize;
    call1(
        platform::read_u32(second_vtable + 0x14) as usize,
        (actor + 0x110) as u32,
    );
    let third_vtable = platform::read_u32(actor + 0x13C) as usize;
    call1(
        platform::read_u32(third_vtable + 0x14) as usize,
        (actor + 0x13C) as u32,
    );
}

/// Places the three model holders on the two actor positions.
///
/// `0x80064AF0` rotates the position at `+0x168` with a null angle pointer
/// (the export prints `0`). Two matrices are built with `0x801C0BD0`: one at
/// the rotated position, one at `+0x174`. The first matrix is applied to the
/// holders at `+0x20` and `+0x60`, the second to `+0xA0`; all three receive a
/// unit scale through `0x8016A150` and are committed with
/// `0x8016A1A0(holder, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80a8c030` at `0x80A8C030` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c030_FUN_80a8c030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes two scratch matrices and the transforms of three holders.
///
/// # Safety
/// The three holders must be live and the matrix helpers callable.
///
/// # Confidence
/// high - every call, position word and unit scale is explicit.
pub unsafe fn fn_80a8c030(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x168),
        platform::read_u32(actor + 0x16C),
        platform::read_u32(actor + 0x170),
    ]);
    call3(FN_80064AF0, position.as_mut_ptr() as u32, 0, 1);

    let mut first = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        first.as_mut_ptr() as u32,
    );
    let mut second = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        read_f32(actor + 0x174) as f64,
        read_f32(actor + 0x178) as f64,
        read_f32(actor + 0x17C) as f64,
        second.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + 0x20) as u32, first.as_mut_ptr() as u32);
    call2(FN_8016A170, (actor + 0x60) as u32, first.as_mut_ptr() as u32);
    call2(FN_8016A170, (actor + 0xA0) as u32, second.as_mut_ptr() as u32);

    let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(DAT_80B2E780)); 3]);
    call2(
        FN_8016A150,
        (actor + 0x20) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(
        FN_8016A150,
        (actor + 0x60) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(
        FN_8016A150,
        (actor + 0xA0) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(FN_8016A1A0, (actor + 0x20) as u32, 0);
    call2(FN_8016A1A0, (actor + 0x60) as u32, 0);
    call2(FN_8016A1A0, (actor + 0xA0) as u32, 0);
}

/// Releases the three model holders when the actor is visible.
///
/// The `+0x194` guard is checked once; each holder then runs its vtable slot
/// `+0x14`. The export prints the first call without a receiver, but the other
/// two show `(holder)` and the register `r3` is the same.
///
/// # Original
/// - Ghidra: `FUN_80a8c150` at `0x80A8C150` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c150_FUN_80a8c150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Three virtual releases when `+0x194` is non-zero.
///
/// # Safety
/// The three holders and their vtables must be live while the flag is set.
///
/// # Confidence
/// high - the guard and the three identical calls are explicit.
pub unsafe fn fn_80a8c150(actor: usize) {
    if platform::read_u8(actor + 0x194) == 0 {
        return;
    }
    let first_vtable = platform::read_u32(actor + 0x20) as usize;
    call1(
        platform::read_u32(first_vtable + 0x14) as usize,
        (actor + 0x20) as u32,
    );
    let second_vtable = platform::read_u32(actor + 0x60) as usize;
    call1(
        platform::read_u32(second_vtable + 0x14) as usize,
        (actor + 0x60) as u32,
    );
    let third_vtable = platform::read_u32(actor + 0xA0) as usize;
    call1(
        platform::read_u32(third_vtable + 0x14) as usize,
        (actor + 0xA0) as u32,
    );
}

/// Clears the blend factor and applies it to the two light animations.
///
/// Stores `0.0` at `+0x180`, then calls `0x80167B20` (a `double`-first blend
/// setter) on the holders at `+0xE4` and `+0x110`.
///
/// # Original
/// - Ghidra: `FUN_80a8c1c0` at `0x80A8C1C0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c1c0_FUN_80a8c1c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x180` and two animation blends.
///
/// # Safety
/// Both animation holders must be live.
///
/// # Confidence
/// medium - the export prints the first blend call with only two arguments;
/// the missing `double` is the `+0x180` value stored on the line above, which
/// the second call shows explicitly.
pub unsafe fn fn_80a8c1c0(actor: usize) {
    platform::write_u32(actor + 0x180, platform::read_u32(crate::platform::rel(DAT_80B2E768)));
    call3_f64(
        FN_80167B20,
        read_f32(actor + 0x180) as f64,
        (actor + 0xE4) as u32,
        0,
    );
    call3_f64(
        FN_80167B20,
        read_f32(actor + 0x180) as f64,
        (actor + 0x110) as u32,
        0,
    );
}

/// Fades the first holder out by 40 alpha steps and hides the actor at zero.
///
/// `0x8000D500` reads the colour block of the holder at `+0x20`; the low byte
/// is replaced with the alpha at `+0x190`, and `0x801685E0` writes it back.
/// The alpha is decremented by `0x28` and clamped at `0`; reaching zero also
/// clears the visibility flag `+0x194`.
///
/// # Original
/// - Ghidra: `FUN_80a8c210` at `0x80A8C210` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c210_FUN_80a8c210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes the holder colour, `+0x190` and - at zero - `+0x194`.
///
/// # Safety
/// The holder at `+0x20` must be live.
///
/// # Confidence
/// high - the alpha arithmetic, the byte patch and both calls are explicit.
pub unsafe fn fn_80a8c210(actor: usize) {
    let mut colour = crate::platform::GuestLocal::new( [0u32; 1]);
    call4(
        FN_8000D500,
        colour.as_mut_ptr() as u32,
        (actor + 0x20) as u32,
        0,
        1,
    );

    let mut alpha = platform::read_u32(actor + 0x190) as i32 - 0x28;
    platform::write_u32(actor + 0x190, alpha as u32);
    if alpha < 0 {
        platform::write_u32(actor + 0x190, 0);
        platform::write_u8(actor + 0x194, 0);
    }

    // observed: CONCAT31 keeps the top three bytes and replaces the low byte.
    colour[0] = (colour[0] & 0xFFFF_FF00) | (platform::read_u32(actor + 0x190) & 0xFF);
    call5(
        FN_801685E0,
        (actor + 0x20) as u32,
        0,
        1,
        colour.as_ptr() as u32,
        0,
    );
}

/// Fades the first holder down to alpha `100` in 20-step units.
///
/// Same colour path as [`fn_80a8c210`], but the alpha decreases by `0x14` and
/// is clamped from below at `100`; the visibility flag is never cleared.
///
/// # Original
/// - Ghidra: `FUN_80a8c290` at `0x80A8C290` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c290_FUN_80a8c290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes the holder colour and `+0x190`.
///
/// # Safety
/// The holder at `+0x20` must be live.
///
/// # Confidence
/// high - the clamp and the byte patch are explicit.
pub unsafe fn fn_80a8c290(actor: usize) {
    let mut colour = crate::platform::GuestLocal::new( [0u32; 1]);
    call4(
        FN_8000D500,
        colour.as_mut_ptr() as u32,
        (actor + 0x20) as u32,
        0,
        1,
    );

    let mut alpha = platform::read_u32(actor + 0x190) as i32 - 0x14;
    platform::write_u32(actor + 0x190, alpha as u32);
    if alpha < 100 {
        platform::write_u32(actor + 0x190, 100);
    }

    colour[0] = (colour[0] & 0xFFFF_FF00) | (platform::read_u32(actor + 0x190) & 0xFF);
    call5(
        FN_801685E0,
        (actor + 0x20) as u32,
        0,
        1,
        colour.as_ptr() as u32,
        0,
    );
}

/// Steps the blend value `+0x180` and clamps its rate to `+/-0.01`.
///
/// A non-positive rate moves the blend toward `+0x184`; a positive rate also
/// moves it toward `+0x184`, but the rate afterwards is clamped up to `0.01`
/// (read as the `double` at `0x80B2E788`) instead of down to `-0.01`.
///
/// # Original
/// - Ghidra: `FUN_80a8c310` at `0x80A8C310` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c310_FUN_80a8c310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor.
///
/// # Side effects
/// Writes `+0x180`, `+0x188` and, when the target is crossed, `+0x184`.
///
/// # Safety
/// The five blend/rate words must be readable and writable.
///
/// # Confidence
/// high - every comparison and clamp is explicit; `0x80B2E788` is an 8-byte
/// `double` holding `0.01` and is read with [`read_f64`].
pub unsafe fn fn_80a8c310(actor: usize) {
    let rate = read_f32(actor + 0x188);
    if rate <= read_f32(crate::platform::rel(DAT_80B2E768)) {
        let next = read_f32(actor + 0x180) + rate;
        write_f32(actor + 0x180, next);
        if next < read_f32(actor + 0x184) {
            write_f32(actor + 0x180, read_f32(actor + 0x184));
            return;
        }
        let scaled = rate * read_f32(actor + 0x18C);
        write_f32(actor + 0x188, scaled);
        if scaled <= read_f32(crate::platform::rel(DAT_80B2E794)) {
            return;
        }
        write_f32(actor + 0x188, read_f32(crate::platform::rel(DAT_80B2E794)));
        return;
    }

    let next = read_f32(actor + 0x180) + rate;
    write_f32(actor + 0x180, next);
    if read_f32(actor + 0x184) < next {
        write_f32(actor + 0x180, read_f32(actor + 0x184));
        return;
    }
    let scaled = rate * read_f32(actor + 0x18C);
    write_f32(actor + 0x188, scaled);
    if read_f64(crate::platform::rel(DAT_80B2E788)) <= scaled as f64 {
        return;
    }
    write_f32(actor + 0x188, read_f32(crate::platform::rel(DAT_80B2E790)));
}

/// Stores the three animation parameters `+0x184`, `+0x188`, `+0x18C`.
///
/// # Original
/// - Ghidra: `FUN_80a8c3b0` at `0x80A8C3B0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c3b0_FUN_80a8c3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `target` - value written to `+0x184`.
/// * `rate` - value written to `+0x188`.
/// * `damping` - value written to `+0x18C`.
/// * `actor` - `kurage` actor. The three `double`s travel in `f1..f3`, so the
///   pointer arrives in `r3` after them.
///
/// # Side effects
/// Three float stores.
///
/// # Safety
/// The actor words must be writable.
///
/// # Confidence
/// high - the three stores and the argument order are explicit.
pub unsafe fn fn_80a8c3b0(target: f64, rate: f64, damping: f64, actor: usize) {
    write_f32(actor + 0x184, target as f32);
    write_f32(actor + 0x188, rate as f32);
    write_f32(actor + 0x18C, damping as f32);
}

/// Variant initialiser of the `kurage` actor.
///
/// Calls the model/clip binder first, then stores the scale/limit block, the
/// start-of-dive position snapshot, the per-variant depth and the initial
/// eye/draw timers, and finally enters the BSS state [`DAT_80B73CB8`]
/// through the class vtable slot `+0xD4`.
///
/// The export prints the first call as `FUN_80a8c550()` without an argument;
/// the callee's body reads its `r3` receiver as `param_1`, so the actor is
/// passed here. // inferred: dropped receiver.
///
/// # Original
/// - Ghidra: `FUN_80a8c3c0` at `0x80A8C3C0` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c3c0_FUN_80a8c3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor being initialised.
///
/// # Returns
/// `1` (the actor-state "handled" value).
///
/// # Side effects
/// Writes the movement, timer, depth and eye blocks and performs one virtual
/// state switch; reloads the `kurage` model through [`fn_80a8c550`].
///
/// # Safety
/// The actor must be constructed (`+0x524`, `+0x540`, `+0x544` live) and its
/// class vtable at `+0x060` must be installed.
///
/// # Confidence
/// high - every store, branch and call is explicit; only the dropped receiver
/// of the first call is inferred.
pub unsafe fn fn_80a8c3c0(actor: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80A8_C550u32), || fn_80a8c550(actor));

    let one = platform::read_u32(crate::platform::rel(DAT_80B2E780));
    platform::write_u32(actor + 0xDC, one);
    platform::write_u32(actor + 0xE0, one);
    platform::write_u32(actor + 0xE4, one);

    let side = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    platform::write_u8(actor + 0x348, side);
    platform::write_u32(actor + 0xB4, platform::read_u32(crate::platform::rel(DAT_80B2E7BC)));
    platform::write_u32(actor + 0xD0, platform::read_u32(crate::platform::rel(DAT_80B2E768)));
    platform::write_u32(actor + 0xD4, platform::read_u32(crate::platform::rel(DAT_80B2E7C0)));
    platform::write_u32(actor + 0xD8, platform::read_u32(crate::platform::rel(DAT_80B2E768)));

    call3(
        FN_8008C3E0,
        (actor + 0x148) as u32,
        actor as u32,
        crate::platform::rel(DAT_80B2E798) as u32,
    );
    call1(FN_8008C330, (actor + 0x148) as u32);

    let variant = platform::read_u32(actor + 4) & 3;
    platform::write_u32(actor + 0x320, platform::read_u32(crate::platform::rel(DAT_80B2E768)));
    platform::write_u32(actor + 0x324, platform::read_u32(crate::platform::rel(DAT_80B2E7C4)));
    platform::write_u32(actor + 0x318, platform::read_u32(crate::platform::rel(DAT_80B2E7C8)));
    platform::write_u32(actor + 0x31C, platform::read_u32(crate::platform::rel(DAT_80B2E7CC)));

    platform::write_u32(actor + 0x684, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x688, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x68C, platform::read_u32(actor + 0xB4));

    // observed: variants 0..3 select depth counts 6/8/10/12. The value is
    // converted with the 2^52+2^31 bias idiom and then scaled by `16.0`.
    let steps: u32 = match variant {
        0 => 6,
        1 => 8,
        2 => 10,
        3 => 12,
        // unknown: unreachable because the value is masked with 3; the export
        // keeps the same fallback as variant 0.
        _ => 6,
    };
    let biased = f64::from_bits(0x4330_0000_0000_0000 | ((steps ^ 0x8000_0000) as u64));
    let depth = biased - read_f64(crate::platform::rel(DAT_80B2E7E0));

    platform::write_u32(actor + 0x878, platform::read_u32(crate::platform::rel(DAT_80B2E7D4)));
    platform::write_u8(actor + 0x89E, 0);
    platform::write_u32(actor + 0x8A0, 2);
    write_f32(actor + 0x880, read_f32(crate::platform::rel(DAT_80B2E7D0)) * depth as f32);

    let seed = call1(FN_800B2ED0, 200);
    platform::write_u32(actor + 0x8BC, seed);
    platform::write_u8(actor + 0x8C0, 1);
    platform::write_u32(actor + 0x8C4, platform::read_u32(crate::platform::rel(DAT_80B2E7D8)));

    let vtable = platform::read_u32(actor + 0x60) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        actor as u32,
        crate::platform::rel(DAT_80B73CB8) as u32,
    );
    1
}

/// Loads the `kurage` archive, binds the model and the five clips, and
/// constructs the wave-26 blend block.
///
/// Observed order: reset the model holder at `+0x524`; allocate
/// `kurage`/`g3d/kurage.brres`; bind the `kurage` model with index `0x27`;
/// bind `wait` into `+0x584`; set up the `eye_anim` holder at `+0x5EC` and
/// zero its frame/rate; bind the second `kurage` clip into `+0x620` and
/// `BGM_anim` into `+0x5BC`; call the constructor [`fn_80a8bd20`];
/// finally arm the ring sub-object at `+0x85C`/`+0x840`.
///
/// Several callees pass local words by pointer. The export keeps distinct
/// stack slots for each word, so the Rust declares one `mut` local per slot
/// and passes its address; the values themselves are unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a8c550` at `0x80A8C550` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8c550_FUN_80a8c550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor whose model holder is `+0x524`.
///
/// # Side effects
/// Allocates a BRRES resource and two animation records, writes
/// `+0x540..+0x620`, and calls the deferred constructor and two virtual slots.
///
/// # Safety
/// The actor and its `+0x524` holder must be constructible; the `0x80A8BD20`
/// callee is not translated and must exist in the mapped image.
///
/// # Confidence
/// high - every call, clip name, index and store is explicit; the two pair
/// pointers mirror the export's stack slots.
pub unsafe fn fn_80a8c550(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B4F590) as u32, // "kurage"
        crate::platform::rel(STR_80B4F57C) as u32, // "g3d/kurage.brres"
    );
    platform::write_u32(actor + 0x540, resource);

    let model = call2(FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F590) as u32);
    let mut model_word = crate::platform::GuestLocal::new( model);
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        (actor + 0x524) as u32,
        0x27,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x544) as u32);

    let wait_clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F610) as u32);
    let mut model_pair = crate::platform::GuestLocal::new( model);
    let mut wait_pair = crate::platform::GuestLocal::new( wait_clip);
    call5(
        FN_801650D0,
        (actor + 0x584) as u32,
        ((model_pair.as_mut_ptr() as *mut u32)) as u32,
        ((wait_pair.as_mut_ptr() as *mut u32)) as u32,
        (actor + 0x524) as u32,
        0,
    );

    let eye_clip = call2(FN_8023A200, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F618) as u32);
    platform::write_u32(actor + 0x5E8, eye_clip);
    let mut eye_model = crate::platform::GuestLocal::new( model);
    let mut eye_pair = crate::platform::GuestLocal::new( eye_clip);
    call6(
        FN_80166830,
        (actor + 0x5EC) as u32,
        ((eye_model.as_mut_ptr() as *mut u32)) as u32,
        ((eye_pair.as_mut_ptr() as *mut u32)) as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    call3_f64(
        FN_80166EF0,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x5EC) as u32,
        0,
    );
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x5EC) as u32,
        0,
    );
    call3(FN_80166F40, (actor + 0x5EC) as u32, 0, 0);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5EC) as u32,
    );
    write_f32(actor + 0x618, read_f32(crate::platform::rel(DAT_80B2E768)));

    let second_clip = call2(FN_8023A270, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F590) as u32);
    platform::write_u32(actor + 0x61C, second_clip);
    let mut second_model = crate::platform::GuestLocal::new( model);
    let mut second_pair = crate::platform::GuestLocal::new( second_clip);
    call6(
        FN_80167420,
        (actor + 0x620) as u32,
        ((second_model.as_mut_ptr() as *mut u32)) as u32,
        ((second_pair.as_mut_ptr() as *mut u32)) as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    let mut second_word = crate::platform::GuestLocal::new( platform::read_u32(actor + 0x61C));
    call5(
        FN_80167800,
        (actor + 0x620) as u32,
        (actor + 0x544) as u32,
        ((second_word.as_mut_ptr() as *mut u32)) as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E780)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x620) as u32,
    );

    let bgm_clip = call2(FN_8023A190, (actor + 0x540) as u32, crate::platform::rel(STR_80B4F624) as u32);
    let mut bgm_model = crate::platform::GuestLocal::new( model);
    let mut bgm_pair = crate::platform::GuestLocal::new( bgm_clip);
    call6(
        FN_80165C30,
        (actor + 0x5BC) as u32,
        ((bgm_model.as_mut_ptr() as *mut u32)) as u32,
        ((bgm_pair.as_mut_ptr() as *mut u32)) as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    let model_vtable = platform::read_u32(actor + 0x544) as usize;
    call2(
        platform::read_u32(model_vtable + 0x18) as usize,
        (actor + 0x544) as u32,
        (actor + 0x5BC) as u32,
    );
    let mut bgm_word = crate::platform::GuestLocal::new( bgm_clip);
    call5(
        FN_80165FD0,
        (actor + 0x5BC) as u32,
        (actor + 0x544) as u32,
        ((bgm_word.as_mut_ptr() as *mut u32)) as u32,
        0,
        1,
    );
    call3_f64(
        FN_80166310,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x5BC) as u32,
        0,
    );
    call3_f64(
        FN_801662F0,
        read_f32(crate::platform::rel(DAT_80B2E768)) as f64,
        (actor + 0x5BC) as u32,
        0,
    );

    call2(crate::platform::rel(FN_80A8BD20), (actor + 0x6A8) as u32, (actor + 0x524) as u32);
    call1(FN_800690E0, (actor + 0x524) as u32);

    let ring_vtable = platform::read_u32(actor + 0x85C) as usize;
    call3(
        platform::read_u32(ring_vtable + 8) as usize,
        (actor + 0x85C) as u32,
        (actor + 0x840) as u32,
        2,
    );
    call1(FN_8016A8E0, (actor + 0x840) as u32);
}

/// Releases the model and ring holders.
///
/// # Original
/// - Ghidra: `FUN_80a8ca50` at `0x80A8CA50` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ca50_FUN_80a8ca50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `kurage` actor being disposed.
///
/// # Returns
/// `1` (the actor-state "handled" value).
///
/// # Side effects
/// Two virtual releases and the wave-26 blend-block release.
///
/// # Safety
/// Both holders and their vtables must be live.
///
/// # Confidence
/// high - the two vtable slots and the release call are explicit.
pub unsafe fn fn_80a8ca50(actor: usize) -> u32 {
    let model_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(model_vtable + 0x14) as usize,
        (actor + 0x544) as u32,
    );
    platform::in_frame(crate::platform::rel(0x80A8_C150u32), || fn_80a8c150(actor + 0x6A8));
    let ring_vtable = platform::read_u32(actor + 0x85C) as usize;
    call1(
        platform::read_u32(ring_vtable + 0x10) as usize,
        (actor + 0x85C) as u32,
    );
    1
}

// --- 134b.1 `0x80A8BD20` `kurage` constructor -------------------------------

/// Builds the three `kurage` light holders, their blend blocks and the clips.
///
/// The body loads `g3d/kurage.brres`, then binds three model holders of
/// `0x324`, `0x224` and `0x224` bytes for the nodes `kurage_light_mask`,
/// `kurage_light_display` and `kurage_light_fog`. It then builds two srt blend
/// blocks (`+0xE4` on the mask node, `+0x110` on the display node) and one
/// colour blend block (`+0x13C` on the fog node), each with its animation, and
/// forwards the colour block to the fog holder's vtable slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80a8bd20` at `0x80A8BD20` (640 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8bd20_FUN_80a8bd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `kurage` actor; `+0x1C` resource holder, `+0x20`/`+0x60`/
///   `+0xA0` the three model holders, `+0xE4`/`+0x110`/`+0x13C` blend blocks.
/// - `parent`: owner word forwarded to every holder constructor.
///
/// # Side effects
/// Loads a BRRES archive, builds three model holders and three animation
/// blocks, then writes `+0xE0`, `+0x190 = 0xFF` and `+0x194 = 1`.
///
/// # Safety
/// `actor` must be live through `+0x194`; the archive manager word at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - every model name, holder size, blend call and store is literal; the
/// only indirect call targets a holder created two statements earlier.
pub unsafe fn fn_80a8bd20(actor: usize, parent: u32) {
    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W152_STR_80B4F590) as u32,
        crate::platform::rel(W152_STR_80B4F57C) as u32,
    );
    platform::write_u32(actor + 0x1C, resource);

    let mut mask = crate::platform::GuestLocal::new( call2(FN_80239E30, (actor + 0x1C) as u32, crate::platform::rel(W152_STR_80B4F598) as u32));
    call6(
        FN_80169D90,
        (actor + 0x20) as u32,
        (mask.as_ptr() as *const u32) as u32,
        parent,
        0x324,
        1,
        0,
    );

    let mut display = crate::platform::GuestLocal::new( call2(FN_80239E30, (actor + 0x1C) as u32, crate::platform::rel(W152_STR_80B4F5AC) as u32));
    call6(
        FN_80169D90,
        (actor + 0x60) as u32,
        (display.as_ptr() as *const u32) as u32,
        parent,
        0x224,
        1,
        0,
    );

    let mut fog = crate::platform::GuestLocal::new( call2(FN_80239E30, (actor + 0x1C) as u32, crate::platform::rel(W152_STR_80B4F5C4) as u32));
    call6(
        FN_80169D90,
        (actor + 0xA0) as u32,
        (fog.as_ptr() as *const u32) as u32,
        parent,
        0x224,
        1,
        0,
    );

    call3(W152_FN_8016A2A0, (actor + 0x20) as u32, 0xFFFF_FFFF, 0x88);

    let mut mask_anim = crate::platform::GuestLocal::new( call2(FN_8023A270, (actor + 0x1C) as u32, crate::platform::rel(W152_STR_80B4F598) as u32));
    platform::write_u32(actor + 0xE0, *mask_anim);
    call6(
        FN_80167420,
        (actor + 0xE4) as u32,
        (mask.as_ptr() as *const u32) as u32,
        (mask_anim.as_ptr() as *const u32) as u32,
        parent,
        0,
        1,
    );
    let mask_words = crate::platform::GuestLocal::new( [*mask_anim]);
    call5(
        FN_80167800,
        (actor + 0xE4) as u32,
        (actor + 0x20) as u32,
        mask_words.as_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W152_F32_80B2E780)) as f64,
        (actor + 0x20) as u32,
        (actor + 0xE4) as u32,
    );
    call3_f64(
        W152_FN_80167B40,
        read_f32(crate::platform::rel(W152_F32_80B2E768)) as f64,
        (actor + 0xE4) as u32,
        0,
    );

    let mut fog_anim = crate::platform::GuestLocal::new( call2(FN_8023A190, (actor + 0x1C) as u32, crate::platform::rel(W152_STR_80B4F5C4) as u32));
    call6(
        FN_80165C30,
        (actor + 0x13C) as u32,
        (fog.as_ptr() as *const u32) as u32,
        (fog_anim.as_ptr() as *const u32) as u32,
        parent,
        0,
        1,
    );
    let fog_words = crate::platform::GuestLocal::new( [*fog_anim]);
    call5(
        FN_80165FD0,
        (actor + 0x13C) as u32,
        (actor + 0xA0) as u32,
        fog_words.as_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80166310,
        read_f32(crate::platform::rel(W152_F32_80B2E780)) as f64,
        (actor + 0x13C) as u32,
        0,
    );
    let fog_vtable = platform::read_u32(actor + 0xA0) as usize;
    call2(
        platform::read_u32(fog_vtable + 0x18) as usize,
        (actor + 0xA0) as u32,
        (actor + 0x13C) as u32,
    );

    let mut display_anim = crate::platform::GuestLocal::new( call2(FN_8023A270, (actor + 0x1C) as u32, crate::platform::rel(W152_STR_80B4F5D8) as u32));
    call6(
        FN_80167420,
        (actor + 0x110) as u32,
        (display.as_ptr() as *const u32) as u32,
        (display_anim.as_ptr() as *const u32) as u32,
        parent,
        0,
        2,
    );
    let display_words = crate::platform::GuestLocal::new( [*display_anim]);
    call5(
        FN_80167800,
        (actor + 0x110) as u32,
        (actor + 0x60) as u32,
        display_words.as_ptr() as u32,
        0,
        1,
    );
    call3_f64(
        W152_FN_80167B40,
        read_f32(crate::platform::rel(W152_F32_80B2E768)) as f64,
        (actor + 0x110) as u32,
        0,
    );
    // observed: the noise clip is looked up and its handle is discarded.
    let _ = call2(FN_8023A270, (actor + 0x1C) as u32, crate::platform::rel(W152_STR_80B4F5F4) as u32);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W152_F32_80B2E780)) as f64,
        (actor + 0x60) as u32,
        (actor + 0x110) as u32,
    );

    platform::in_frame(crate::platform::rel(0x80A8_C1C0u32), || fn_80a8c1c0(actor));
    platform::write_u32(actor + 0x190, 0xFF);
    platform::write_u8(actor + 0x194, 1);
}
