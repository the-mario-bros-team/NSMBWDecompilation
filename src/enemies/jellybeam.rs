//! `daEnJellyFish_c`: 7 functions.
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
        && fn_80a8dd80(actor) != 0
    {
        fn_80a8de20(actor);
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
            fn_80a8c1c0(actor + 0x6A8);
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
    fn_80a8c1c0(actor + 0x6A8);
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
            let target = fn_80a8db70(actor);
            platform::write_u8(actor + 0x89C, (target != 0) as u8);
            if target != 0 {
                platform::write_u8(actor + 0x89D, 1);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E800)) * read_f32(crate::platform::rel(DAT_80B2E778)));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E768))));
            }
        }
    } else {
        fn_80a8d970(actor);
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
    fn_80a8d970(actor);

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
        let step = (read_f32(actor + 0x694) as f64 * read_f32(crate::platform::rel(DAT_80B2E840)) as f64) as f32;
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
