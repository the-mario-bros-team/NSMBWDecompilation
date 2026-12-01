//! `daEnKanibo_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnKanibo_c` Wait step: contact test, countdown and RockUp switch.
///
/// The body ticks the holder at `+0x548`, runs the three base updates, and
/// resolves the contact test [`fn_80a9c520`]. On contact it decrements
/// `+0x654`; when the countdown reaches zero it reloads `80`, switches to the
/// `RockUp` descriptor `0x80B74508` and plays the `1` clip through the
/// `0x80A9C690` helper.
///
/// # Original
/// - Ghidra: `FUN_80a9c860` at `0x80A9C860` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c860_FUN_80a9c860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Calls the holder virtual `+0x1C`, updates `+0x654`, writes `+0xE8`, and may
/// issue a state switch and a clip change.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the contact branch, the timer and both state calls are explicit.
pub unsafe fn fn_80a9c860(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if platform::read_u32(actor + 0x63C) == 2
        && call1(FN_80169020, (actor + 0x5C8) as u32) != 0
    {
        call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 0);
    }

    if fn_80a9c520(actor, 0) == 0 {
        platform::write_u32(actor + 0x654, 0);
    } else {
        let timer = platform::read_u32(actor + 0x654);
        if timer != 0 {
            platform::write_u32(actor + 0x654, timer - 1);
        }
        if platform::read_u32(actor + 0x654) == 0 {
            platform::write_u32(actor + 0x654, read_f32(crate::platform::rel(0x80B2_F0DC)) as u32);
            let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(class_vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4508),
            );
            call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 1);
        }
    }
}

/// `daEnKanibo_c` RockUp step: animation watch and Jump switch.
///
/// The body ticks the holder, runs the three base updates, and advances
/// `+0x638` from `0` to `1` when the `+0x5C8` clip reaches `17.0`. Once the
/// flag is `1`, reaching `43.0` sets `+0x634` and switches to the `Jump`
/// descriptor `0x80B74548`.
///
/// # Original
/// - Ghidra: `FUN_80a9c9a0` at `0x80A9C9A0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c9a0_FUN_80a9c9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes `+0x638`/`+0x634` and may switch state.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - both thresholds and both flag stores are explicit.
pub unsafe fn fn_80a9c9a0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if platform::read_u32(actor + 0x638) == 0
        && call1_ret_f32(FN_80168080, (actor + 0x5C8) as u32) as f64
            >= read_f32(crate::platform::rel(0x80B2_F17C)) as f64
    {
        platform::write_u32(actor + 0x638, 1);
    }

    if platform::read_u32(actor + 0x638) == 1
        && call1_ret_f32(FN_80168080, (actor + 0x5C8) as u32) as f64
            >= read_f32(crate::platform::rel(0x80B2_F180)) as f64
    {
        platform::write_u32(actor + 0x634, 1);
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4548),
        );
    }
}

/// `daEnKanibo_c` Jump entry: one-shot sound, speed pair and BackMove test.
///
/// On the first pass (`+0x648 == 0`) the body marks the state, clears
/// `+0x638`, plays sound `0x217`, selects the side speed pair with
/// [`fn_80a9c080`], and finally switches to the `BackMove` descriptor
/// `0x80B74588` once the actor has risen `16.0` above `+0x630`.
///
/// # Original
/// - Ghidra: `FUN_80a9cae0` at `0x80A9CAE0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cae0_FUN_80a9cae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Plays a sound, writes `+0x648`/`+0x638`/`+0x600`/`+0x608`, and may switch
/// state.
///
/// # Safety
/// The sound manager and the class vtable must be valid.
///
/// # Confidence
/// high - the one-shot guard, the sound id and the height test are explicit.
pub unsafe fn fn_80a9cae0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );

    if platform::read_u32(actor + 0x648) == 0 {
        platform::write_u32(actor + 0x648, 1);
        platform::write_u32(actor + 0x638, 0);
        let sound_manager = platform::read_u32(0x8042_9D5C);
        let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call4(
            FN_80197F00,
            sound_manager,
            0x217,
            position.as_ptr() as u32,
            0,
        );
        fn_80a9c080(actor, 1);
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if read_f32(crate::platform::rel(0x80B2_F178)) + read_f32(actor + 0x630) <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y() {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4588),
        );
    }
}

/// `daEnKanibo_c` BackMove entry: probe the step and seed the motion words.
///
/// The body probes `x +/- 16.0` at `+0x630 + 24.0` through
/// [`fn_80a9c7c0`]. A blocked probe writes `-1.3` or `+1.3` to `+0xE8` and
/// `0.03125` to `+0x11C`; a clear probe zeroes both. In all cases it writes
/// `+0x64C = 0`, `+0x114 = -0.2`, `+0xF8 = -4.0` and `+0x45D = 0`.
///
/// # Original
/// - Ghidra: `FUN_80a9cbd0` at `0x80A9CBD0` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cbd0_FUN_80a9cbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes five motion fields; calls the probe helpers.
///
/// # Safety
/// The two probe helpers must be callable with the promoted coordinates.
///
/// # Confidence
/// high - both probe outcomes and all five stores are explicit.
pub unsafe fn fn_80a9cbd0(actor: usize) {
    let probe_x = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(0x80B2_F178))
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + read_f32(crate::platform::rel(0x80B2_F178))
    };
    let clear = fn_80a9c7c0(
        probe_x as f64,
        (read_f32(crate::platform::rel(0x80B2_F190)) + read_f32(actor + 0x630)) as f64,
        actor,
    );

    if clear == 0 {
        if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-read_f32(crate::platform::rel(0x80B2_F0C8)));
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B2_F0C8)));
        }
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F0CC))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F12C))));
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F12C))));
    }

    platform::write_u32(actor + 0x64C, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F0D4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F138))));
    platform::write_u8(actor + 0x45D, 0);
}

/// `daEnKanibo_c` Jump step: clamp the horizontal position, react to ground
/// contact and fall back to `Wait`.
///
/// The body ticks the holder, runs `0x8006CD90`/`0x8006CDE0`/`0x800955F0`,
/// clamps `+0xAC` against the stored limit `+0x62C` according to the side
/// byte, and switches to `Wait` (`0x80B744C8`) when `0x80096E60` reports bit
/// `0`. A second branch fires the clip helper `2` when the actor has fallen
/// more than `1.0` below `+0x630`.
///
/// # Original
/// - Ghidra: `FUN_80a9cce0` at `0x80A9CCE0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cce0_FUN_80a9cce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes `+0xAC`/`+0xE8` and may issue two state/clip calls.
///
/// # Safety
/// The holder and class vtable must be valid.
///
/// # Confidence
/// medium - the contact call prints `0x80A9C690(param_1, 0)` without its
/// floating-point argument; `1.0` is inferred from the two sibling call sites.
pub unsafe fn fn_80a9cce0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() <= read_f32(actor + 0x62C) {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(actor + 0x62C));
        }
    } else if read_f32(actor + 0x62C) <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(actor + 0x62C));
    }

    if call1(FN_80096E60, actor as u32) & 1 != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B2_F12C)));
        call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 2);
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_44C8),
        );
    }

    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < read_f32(actor + 0x630) - read_f32(crate::platform::rel(0x80B2_F134))
        && platform::read_u32(actor + 0x63C) != 0
    {
        // observed: the export prints this call with two arguments; the
        // sibling calls pass the `1.0` blend in `f1`, so it is restored here.
        call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 0);
    }

    call3_f64(
        FN_80097170,
        1.0,
        actor as u32,
        (actor + 0xAC) as u32,
    );
}
