//! `daEnIgaPuku_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Swim frame step: surface follow, dash and dive decision.
///
/// The model slot steps, the two base updates run, the position advances by the
/// elapsed-time delta and [`fn_80a828c0`] lifts the actor; a successful lift
/// clears `+0x5D4`, raises the water dash through [`fn_80a824c0`] and writes
/// `0.085` to `+0x11C`. The `+0x100` aim then steps by `0x180`. With `+0x5EC`
/// clear, mode byte `+0x5D5 == 0` tests the per-side speed gate and, when a
/// participant is within `112.0`, dives by switching to `0x80B735F8`; the other
/// mode switches to `0x80B735B8` once [`fn_80a82a90`] reports the boundary.
///
/// # Original
/// - Ghidra: `FUN_80a82d30` at `0x80A82D30` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82d30_FUN_80a82d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0xAC`, `+0xEC`, `+0x100`, `+0x102`, `+0x11C`, `+0x5D4`; may switch
/// the state.
///
/// # Safety
/// Every holder, the participant query and the class vtable must be live.
///
/// # Confidence
/// medium - every constant and branch is literal; the per-side sign table
/// `0x8042C1A0` lives in `main.dol`, so its values are read at run time rather
/// than quoted.
pub unsafe fn fn_80a82d30(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD90, this as u32);
    call1(FN_8006CD40, this as u32);

    let delta = fn_80a82880(this) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + delta);

    if fn_80a828c0(this) != 0 {
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d4(0);
        fn_80a824c0(this);
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(0x80B2_E384))); // 0.085
    }

    fn_80a82a30(this, 0x180);

    if crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5ec() == 0 {
        if crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5d5() == 0 {
            let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            let gate = read_f32(crate::platform::rel(W108_SIDE_SPEEDS) + side * 4);
            let sign = platform::read_u8(W108_SIDE_SIGNS + side) as i8 as f32;
            if read_f32(crate::platform::rel(0x80B2_E3D0)) * gate.abs() < crate::game::layouts::DBaseActor::at(this as usize).speed().x() * sign { // 0.5
                let mut probe = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B2_E394)); 1]); // 0.0
                let participant = call2(FN_80064740, this as u32, probe.as_mut_ptr() as u32);
                if participant != 0 && probe[0].abs() < read_f32(crate::platform::rel(0x80B2_E3D4)) {
                    // 112.0
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y());
                    w108_switch_state(this, crate::platform::rel(W108_STATE_DIVE));
                }
            }
        } else if fn_80a82a90(this) != 0 {
            w108_switch_state(this, crate::platform::rel(W108_STATE_REVERSE));
        }
    }
}

/// Swim frame step that ends when the tilt limit is reached.
///
/// Same prefix as [`fn_80a82d30`] - model step, two base updates, elapsed-time
/// advance, lift, dash, aim step `0x180` - but the tail only steps the tilt
/// through [`fn_80a82c20`] and switches to `0x80B73578` once the limit is
/// reached.
///
/// # Original
/// - Ghidra: `FUN_80a82f20` at `0x80A82F20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82f20_FUN_80a82f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Same writes as [`fn_80a82d30`] except the mode bytes; may switch the state.
///
/// # Safety
/// Every holder and the class vtable must be live.
///
/// # Confidence
/// high - the prefix is the literal call sequence and the tail is the single
/// tilt test.
pub unsafe fn fn_80a82f20(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD90, this as u32);
    call1(FN_8006CD40, this as u32);

    let delta = fn_80a82880(this) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + delta);

    if fn_80a828c0(this) != 0 {
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d4(0);
        fn_80a824c0(this);
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(0x80B2_E384))); // 0.085
    }

    fn_80a82a30(this, 0x180);

    if fn_80a82c20(this) {
        w108_switch_state(this, crate::platform::rel(W108_STATE_SWIM));
    }
}

/// Jump entry of the `fugu` actor.
///
/// Arms the `0x1E` jump timer, clears the splash timer, binds the `jump` clip
/// with a `4.0` blend and installs the two velocity rates `-0.2` and `-2.0`.
///
/// # Original
/// - Ghidra: `FUN_80a82ff0` at `0x80A82FF0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82ff0_FUN_80a82ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5C4`, `+0x5E8`, `+0x114` and `+0x118`, and rebinds a clip.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - every constant and the clip name are literal.
pub unsafe fn fn_80a82ff0(this: usize) {
    crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5c4(0x1E);
    crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5e8(0);
    fn_80a82bb0(
        read_f32(crate::platform::rel(0x80B2_E3E0)) as f64, // 4.0
        this,
        crate::platform::rel(W108_STR_JUMP) as u32,
        0,
    );
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(0x80B2_E3E4))); // -0.2
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(0x80B2_E3E8))); // -2.0
}

/// Jump frame step: timer, clip reset and rise.
///
/// The splash timer `+0x5E8` counts down and rebinds the `jump` clip on its
/// last frame. The model step and two base updates run, the `+0x5C4` timer
/// counts down and switches to `0x80B73638` when it expires; otherwise the
/// `+0x118` rate is refreshed to `4.875` whenever it has caught up with
/// `+0xEC`, and the aim steps by `0x400`.
///
/// # Original
/// - Ghidra: `FUN_80a83080` at `0x80A83080` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83080_FUN_80a83080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5E8`, `+0x5C4`, `+0x118`, `+0x100`; may switch the state.
///
/// # Safety
/// The animation holder and the class vtable must be live.
///
/// # Confidence
/// high - every timer step, constant and switch is literal.
pub unsafe fn fn_80a83080(this: usize) {
    if crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e8() > 0 {
        let timer = crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e8() - 1;
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5e8(timer);
        if timer == 0 {
            fn_80a82bb0(
                read_f32(crate::platform::rel(0x80B2_E3E0)) as f64, // 4.0
                this,
                crate::platform::rel(W108_STR_JUMP) as u32,
                0,
            );
        }
    }

    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD40, this as u32);
    call1(FN_8006CE70, this as u32);

    let timer = crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5c4() - 1;
    crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5c4(timer);
    if timer < 1 {
        w108_switch_state(this, crate::platform::rel(W108_STATE_RISE));
    } else {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() == crate::game::layouts::DBaseActor::at(this as usize).fall_speed_limit() {
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(0x80B2_E3EC))); // 4.875
        }
        fn_80a82a30(this, 0x400);
    }
}

/// Dive and land frame step.
///
/// The model step and two base updates run, and the aim step is `0x60` below
/// `1.5` of vertical speed and `0x200` above it. Sub-state `+0x360 == 1` turns
/// a downward move over the target into the dive: `+0x114` becomes `-0.253125`,
/// `+0xEC` is damped by `0.95`, `+0x118` is cleared and the sub-state becomes
/// `2`. Sub-state `2` ends the dive below `0.1` of speed by setting the mode
/// bytes `+0x5D4 = 1`, `+0x5D5 = 2`, binding the `swim` clip with a `6.0`
/// blend and switching to `0x80B73578`.
///
/// # Original
/// - Ghidra: `FUN_80a83200` at `0x80A83200` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83200_FUN_80a83200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x100`, `+0x114`, `+0x118`, `+0x360`, `+0x5D4`, `+0x5D5`;
/// rebinds a clip and may switch the state.
///
/// # Safety
/// The animation holder and the class vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the sub-state numbering is
/// inferred from the two comparisons.
pub unsafe fn fn_80a83200(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD40, this as u32);
    call1(FN_8006CE70, this as u32);

    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= read_f32(crate::platform::rel(0x80B2_E3CC)) {
        // 1.5
        fn_80a82a30(this, 0x60);
    } else {
        fn_80a82a30(this, 0x200);
    }

    if (crate::game::layouts::DActor::at(this as usize).action_state() as i32) == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(0x80B2_E394))
            && crate::game::layouts::DBaseActor::at(this as usize).pos().y() < crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e0()
        {
            let damped = crate::game::layouts::DBaseActor::at(this as usize).speed().y() * read_f32(crate::platform::rel(0x80B2_E400)); // 0.95
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(0x80B2_E3FC))); // -0.253125
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(damped);
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(0x80B2_E394))); // 0.0
            crate::game::layouts::DActor::at(this as usize).set_action_state((2) as u32);
        }
    } else if (crate::game::layouts::DActor::at(this as usize).action_state() as i32) == 2
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y().abs() < read_f32(crate::platform::rel(0x80B2_E404))
    {
        // 0.1
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d4(1);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B2_E394))); // 0.0
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d5(2);
        fn_80a82bb0(
            read_f32(crate::platform::rel(0x80B2_E408)) as f64, // 6.0
            this,
            crate::platform::rel(W108_STR_SWIM) as u32,
            0,
        );
        w108_switch_state(this, crate::platform::rel(W108_STATE_SWIM));
    }
}
