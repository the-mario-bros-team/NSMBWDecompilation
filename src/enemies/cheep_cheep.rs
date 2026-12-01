//! `daEnPuku_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// State entry: restore the saved side and restart the `swim` clip at once.
///
/// Sets the pending flag `+0xE9A`, copies the saved facing byte from `+0xEB1`
/// to `+0x348`, restarts the `+0x584` animation with blend `1.0` and zeroes the
/// `+0x5C0` timeline.
///
/// # Original
/// - Ghidra: `FUN_80ae85a0` at `0x80AE85A0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae85a0_FUN_80ae85a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the saved side byte.
///
/// # Side effects
/// Writes `+0xE9A`, `+0x348` and restarts two animations.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - both calls, the copy and the flag are literal.
pub unsafe fn fn_80ae85a0(actor: usize) {
    platform::write_u16(actor + 0xE9A, 1);
    crate::game::layouts::DActor::at(actor as usize).set_facing(platform::read_u8(actor + 0xEB1));
    call2_f64(
        0x8016_80E0,
        read_f32(crate::platform::rel(0x80B3_0FE8)) as f64, // 1.0
        (actor + 0x584) as u32,
    );
    call3_f64(
        0x8016_6EF0,
        read_f32(crate::platform::rel(0x80B3_0FD8)) as f64, // 0.0
        (actor + 0x5C0) as u32,
        0,
    );
}

/// State entry: reset the movement triple and clear the pending clip flag.
///
/// Calls [`fn_80ae71a0`] with `slot = 0` (primary speed triple) and clears
/// `+0xE9A`.
///
/// # Original
/// - Ghidra: `FUN_80ae8ca0` at `0x80AE8CA0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8ca0_FUN_80ae8ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor to reset.
///
/// # Side effects
/// Writes the three speeds and the pending word.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - two statements, both literal.
pub unsafe fn fn_80ae8ca0(actor: usize) {
    fn_80ae71a0(actor, 0);
    platform::write_u16(actor + 0xE9A, 0);
}

/// State entry: restart the `+0x584` animation with blend `2.0` and arm the
/// four-second cooldown at `+0xEC4` (`0xB4` frames).
///
/// # Original
/// - Ghidra: `FUN_80ae8ef0` at `0x80AE8EF0` (64 bytes)
/// - Extent: `stwu` prologue at `0x80AE8EF0` to the final `blr` at
///   `0x80AE8F2C`, 64 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8ef0_FUN_80ae8ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the animation holder.
///
/// # Side effects
/// Restarts one animation and writes `+0xEC4`.
///
/// # Safety
/// The animation holder must be live.
///
/// # Confidence
/// high - the blend constant `0x80B30FE0` (2.0) and `0xB4` are literal.
pub unsafe fn fn_80ae8ef0(actor: usize) {
    call2_f64(
        0x8016_80E0,
        read_f32(crate::platform::rel(0x80B3_0FE0)) as f64, // 2.0
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0xEC4, 0xB4);
}

/// Per-frame water-move step: aim, advance the base position, refresh the
/// latches and advance the model.
///
/// The normalised velocity triple at `+0xE8` is blended into the yaw with
/// [`fn_80ae7810`] at rate `0x200`; the base update `0x800955F0` runs, then
/// the clip latches [`fn_80ae7240`], the spin arming [`fn_80ae76c0`], the
/// ceiling clamp [`fn_80ae65c0`], the matrix virtual slot `+0x1C` on `+0x544`
/// and finally the shared timer step `0x80AE6560`.
///
/// # Original
/// - Ghidra: `FUN_80ae90c0` at `0x80AE90C0` (152 bytes)
/// - Extent: `stwu` prologue at `0x80AE90C0` to the final `blr` at
///   `0x80AE9154` (the `bcctr` at `0x80AE9138` is an in-body virtual call),
///   152 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae90c0_FUN_80ae90c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor in the water-move state.
///
/// # Side effects
/// Updates the yaw, position, speeds and the model transform.
///
/// # Safety
/// `actor` and its model holder must be live.
///
/// # Confidence
/// medium - every call is explicit; `0x80AE6560`'s export is a
/// `halt_baddata` stub, so it is invoked by address as the original does.
pub unsafe fn fn_80ae90c0(actor: usize) {
    let mut direction = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).speed().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).speed().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x80B3_0FD8)),
    ]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x200);
    call1(0x8009_55F0, actor as u32);
    fn_80ae7240(actor);
    fn_80ae76c0(actor);
    fn_80ae65c0(actor);

    let holder = actor + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    // unknown: 0x80AE6560 (88 bytes) is a `halt_baddata` export; the original
    // calls it last for its `+0xE60` timer side effect.
    call1(crate::platform::rel(0x80AE_6560), actor as u32);
}

/// `daEnPuku_c` tilt ramp: steps `+0xEC` toward per-mode limits and commits it.
///
/// Runs only every eighth frame (`0x8042A200 & 7`). `+0xEA7` selects the free
/// ramp (mode 1/3 uses the `0x80B310D0`/`0x80B310D8` pair, every other mode
/// `0x80B310B0`/`0x80B310B8`) or the clamped ramp (`0x80B310C0` steps with
/// `0x80B310C8` limits). The phase byte `+0xEAF` advances on every exact hit.
/// When the pending word `+0xE9E` and `+0xEA7` are both clear the tilt resets
/// to zero. The final block normalises `(+0xE8, +0xEC, 0)` and blends the yaw,
/// and the `+0xE7C`/`+0xE80` pair re-anchors `+0xB0` from the table returned by
/// `0x80162590` at `+2000`.
///
/// # Original
/// - Ghidra: `FUN_80ae7f10` at `0x80AE7F10` (524 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7f10_FUN_80ae7f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes the tilt, the phase byte, `+0xB0` and the yaw.
///
/// # Safety
/// The actor and its animation holder `+0x544` must be live.
///
/// # Confidence
/// medium - every table index, clamp and call is literal; the `+2000` element
/// and the `+0xE7C`/`+0xE80` gate are inferred to be a height table.
pub unsafe fn fn_80ae7f10(actor: usize) {
    let zero = read_f32(crate::platform::rel(0x80B3_0FD8)); // 0.0
    if (platform::read_u32(0x8042_A200) & 7) == 0 {
        let phase = platform::read_u8(actor + 0xEAF);
        let index = (phase & 1) as usize;
        if platform::read_u8(actor + 0xEA7) == 0 {
            let mode = platform::read_u32(actor + 0xE6C);
            let (step, limit) = if mode == 1 || mode == 3 {
                (crate::platform::rel(0x80B3_10D0), crate::platform::rel(0x80B3_10D8))
            } else {
                (crate::platform::rel(0x80B3_10B0), crate::platform::rel(0x80B3_10B8))
            };
            let value = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(step + index * 4);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
            if value == read_f32(limit + index * 4) {
                platform::write_u8(actor + 0xEAF, phase.wrapping_add(1));
            }
        } else {
            let value = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(crate::platform::rel(0x80B3_10C0) + index * 4);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
            let limit = read_f32(crate::platform::rel(0x80B3_10C8) + index * 4);
            if phase & 1 == 0 {
                if value <= limit {
                    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(limit);
                    platform::write_u8(actor + 0xEAF, phase.wrapping_add(1));
                }
            } else if limit <= value {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(limit);
                platform::write_u8(actor + 0xEAF, phase.wrapping_add(1));
            }
        }
    }

    if platform::read_u16(actor + 0xE9E) == 0 && platform::read_u8(actor + 0xEA7) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    }

    if platform::read_u8(actor + 0xEAE) == 0 {
        let mut direction = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(actor as usize).speed().x(),
            crate::game::layouts::DBaseActor::at(actor as usize).speed().y(),
            zero,
        ]);
        call1(0x8017_0A00, direction.as_mut_ptr() as u32);
        fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x100);
        fn_80ae76c0(actor);
    }

    if platform::read_u32(actor + 0xE7C) != 0 && platform::read_u32(actor + 0xE80) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
        let table = call1(0x8016_2590, actor as u32) as usize;
        if table != 0 {
            let index = platform::read_u8(actor + 0xE8C) as usize;
            // observed: the export adds 2000 (0x7D0) to the scaled index.
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(table + index * 4 + 2000)));
        }
    }

    call1(FN_8006CD40, actor as u32);
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}

/// `daEnPuku_c` facing step: chooses the side from the contact offset and
/// enters `WaterMove`.
///
/// The contact query fills `(x, y)`. Both must be inside the `88.0`/`96.0`
/// band (`0x80B31110`/`0x80B3109C`) before the side is taken from the sign of
/// `x` and the state changes to the `StateID_WaterMove` record at `0x80B77350`.
///
/// # Original
/// - Ghidra: `FUN_80ae8a10` at `0x80AE8A10` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8a10_FUN_80ae8a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0x348` and may change state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable and the contact query must be valid.
///
/// # Confidence
/// medium - the two thresholds, the sign test and the state word are literal;
/// the export converts both booleans through the `2^52` magic before testing
/// them against zero, which is the compiler's plain "flag != 0".
pub unsafe fn fn_80ae8a10(actor: usize) {
    let mut probe = crate::platform::GuestLocal::new( [0f32; 2]);
    call2(FN_80064740, actor as u32, probe.as_mut_ptr() as u32);
    let near = probe[0] <= read_f32(crate::platform::rel(0x80B3_1110)) // 88.0
        && probe[1] <= read_f32(crate::platform::rel(0x80B3_109C)); // 96.0
    if near {
        crate::game::layouts::DActor::at(actor as usize).set_facing((probe[0] >= read_f32(crate::platform::rel(0x80B3_0FD8))) as u8);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_7350),
        );
    }
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}

/// `daEnPuku_c` clamped tilt step with the motion commit.
///
/// The clamped ramp at `0x80B310C0`/`0x80B310C8` runs every eighth frame, then
/// `(+0xE8, +0xEC, 0)` is normalised, the yaw is blended at `0x100`, and the
/// motion, spin arm, ceiling clamp, player latch and holder tick follow.
///
/// # Original
/// - Ghidra: `FUN_80ae8b80` at `0x80AE8B80` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8b80_FUN_80ae8b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes the tilt and the yaw, then forwards to five module helpers.
///
/// # Safety
/// The actor and its holder must be live.
///
/// # Confidence
/// medium - the ramp and every call are literal; `0x8006CD90`'s role is not
/// named by the export and is kept as a distinct engine step.
pub unsafe fn fn_80ae8b80(actor: usize) {
    let zero = read_f32(crate::platform::rel(0x80B3_0FD8)); // 0.0
    if (platform::read_u32(0x8042_A200) & 7) == 0 {
        let phase = platform::read_u8(actor + 0xEAF);
        let index = (phase & 1) as usize;
        let value = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(crate::platform::rel(0x80B3_10C0) + index * 4);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
        let limit = read_f32(crate::platform::rel(0x80B3_10C8) + index * 4);
        if phase & 1 == 0 {
            if value <= limit {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(limit);
                platform::write_u8(actor + 0xEAF, phase.wrapping_add(1));
            }
        } else if limit <= value {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(limit);
            platform::write_u8(actor + 0xEAF, phase.wrapping_add(1));
        }
    }

    let mut direction = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(actor as usize).speed().x(), crate::game::layouts::DBaseActor::at(actor as usize).speed().y(), zero]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x100);
    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CD40, actor as u32);
    fn_80ae7240(actor);
    fn_80ae65c0(actor);
    fn_80ae76c0(actor);
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}

/// `daEnPuku_c` edge/attack step: switches to `LrTurnSwim` or `LrSrcSwim`.
///
/// The x window comes from `+0x618..+0x620`: on side 0 the actor must be
/// beyond `+0x620 + +0x61C`, on side 1 beyond `+0x620 + +0x618`. In mode 2 a
/// live contact plus a failed damage-mask test selects `LrSrcSwim`
/// (`0x80B77410`); otherwise the window hit selects `LrTurnSwim`
/// (`0x80B773D0`).
///
/// # Original
/// - Ghidra: `FUN_80ae8cf0` at `0x80AE8CF0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8cf0_FUN_80ae8cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// May change state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable, the contact query and the player table must be valid.
///
/// # Confidence
/// medium - the window arithmetic and the three state words are literal; the
/// `+0x618..+0x620` triple is described by its use only.
pub unsafe fn fn_80ae8cf0(actor: usize) {
    call1(0x8009_55F0, actor as u32);
    let side = crate::game::layouts::DActor::at(actor as usize).facing();
    let beyond = if side == 0 {
        read_f32(actor + 0x620) + read_f32(actor + 0x61C) < crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() < read_f32(actor + 0x620) + read_f32(actor + 0x618)
    };

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let switch_state = platform::read_u32(vtable + 0xD4) as usize;
    if platform::read_u32(actor + 0xE84) == 2 && fn_80ae7a50(actor) != 0 {
        if fn_80ae7e90(actor, platform::read_u8(actor + 0x355) as u32) == 0 {
            call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7410));
        }
    } else if beyond {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_73D0));
    }

    fn_80ae76c0(actor);
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}

/// `daEnPuku_c` escape/damage step: switches to `EscapeSwim` or `HellSrcRetur`.
///
/// The countdown `+0xEC4` is decremented, the clip latch [`fn_80ae7240`] runs
/// and the damage-mask test decides between `EscapeSwim` (`0x80B77450`) and,
/// when a contact is within `0x80B310F0` and `0x80B310F4` allows it,
/// `HellSrcRetur` (`0x80B77290`).
///
/// # Original
/// - Ghidra: `FUN_80ae8f40` at `0x80AE8F40` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8f40_FUN_80ae8f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Decrements `+0xEC4` and may change state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable, the contact query and the player table must be valid.
///
/// # Confidence
/// medium - the two thresholds and every branch are literal; the export passes
/// a third argument to `FUN_80ae7e00` that the callee ignores.
pub unsafe fn fn_80ae8f40(actor: usize) {
    let timer = platform::read_u32(actor + 0xEC4);
    if timer != 0 {
        platform::write_u32(actor + 0xEC4, timer - 1);
    }

    fn_80ae7240(actor);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let switch_state = platform::read_u32(vtable + 0xD4) as usize;
    if fn_80ae7e90(actor, platform::read_u8(actor + 0x355) as u32) != 0 {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7450));
    } else if fn_80ae7ca0(read_f32(crate::platform::rel(0x80B3_10F0)) as f64, actor) == 0 {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7450));
    } else if platform::read_u32(actor + 0xEC4) == 0
        && fn_80ae7e00(read_f32(crate::platform::rel(0x80B3_10F4)) as f64, actor)
    {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7290));
    }

    fn_80ae65c0(actor);
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}

/// `daEnPuku_c` water-move step: chase the contact, then hold the water band.
///
/// The contact query `0x80064740` decides the branch. Without a contact the
/// phase `+0xEAE` is forced to `2` (the return phase) and the speeds are
/// cleared through the per-side table `0x80B30F18`. With a contact, phase `0`
/// idles, phase `1` steers toward it (the normalised `contact - position`
/// vector is scaled by `0.75`) and phase `2` blends the yaw through
/// [`fn_80ae79e0`] and drops back to phase `0` once the blend moved.
///
/// The steering step also snaps to phase `2` when the contact is within `2.0`
/// of the actor, and when the actor leaves the `13.0` band on its own side.
/// Finally the `13.0`/`96.0` band with the `104.0` reach
/// ([`fn_80ae78a0`]) enters phase `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae8140` at `0x80AE8140` (716 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8140_FUN_80ae8140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0xEAE`/`+0xEAF`, the speed triple `+0xE8..+0xF0`, the `+0xE5C`
/// cooldown, the position through `0x8006CD40` and the model holder `+0x544`.
///
/// # Safety
/// The actor, its class vtable and the holder at `+0x544` must be live.
///
/// # Confidence
/// medium - every call, table and branch is literal; `+0xEAE` is a three-valued
/// phase (0 = idle, 1 = contact, 2 = return) inferred from its transitions only.
pub unsafe fn fn_80ae8140(actor: usize) {
    let zero = read_f32(crate::platform::rel(0x80B3_0FD8)); // 0.0
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(0x8006_4740, actor as u32, scratch.as_mut_ptr() as u32) as usize;

    let mut no_contact = false;
    if contact == 0 {
        let phase = platform::read_u8(actor + 0xEAE);
        if phase != 0 {
            if phase != 2 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_0F18) + side * 4)));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
                platform::write_u8(actor + 0xEAF, 0);
            }
            platform::write_u8(actor + 0xEAE, 2);
        }
        no_contact = true;
    }

    let mut steered = false;
    if platform::read_u8(actor + 0xEAE) != 0 {
        if platform::read_u8(actor + 0xEAE) != 2 {
            let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
            call2(0x8006_CED0, world.as_mut_ptr() as u32, contact as u32);

            let mut delta = crate::platform::GuestLocal::new( [
                world[0] - crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
                world[1] - crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
                world[2] - crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
            ]);
            fn_80ae7810(actor, delta.as_mut_ptr() as usize, 0x100);
            delta[2] = zero;
            call1(0x8017_0A00, delta.as_mut_ptr() as u32);

            let scale = read_f32(crate::platform::rel(0x80B3_10EC)); // 0.75
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(delta[0] * scale);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(delta[1] * scale);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
            call1(FN_8006CD40, actor as u32);

            let snap = read_f32(crate::platform::rel(0x80B3_0FE0)); // 2.0
            if (world[0] - crate::game::layouts::DBaseActor::at(actor as usize).pos().x()).abs() < snap
                && (world[1] - crate::game::layouts::DBaseActor::at(actor as usize).pos().y()).abs() < snap
            {
                platform::write_u32(actor + 0xE5C, 8);
                platform::write_u8(actor + 0xEAE, 2);
            }
            fn_80ae65c0(actor);

            let band = read_f32(crate::platform::rel(0x80B3_10E8)); // 13.0
            if side == 0 {
                if world[0] <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + band {
                    platform::write_u8(actor + 0xEAE, 2);
                }
            } else if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - band < world[0] {
                platform::write_u8(actor + 0xEAE, 2);
            }

            if platform::read_u8(actor + 0xEAE) == 2 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_0F18) + side * 4)));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
                platform::write_u8(actor + 0xEAF, 0);
            }

            let holder_vtable = platform::read_u32(actor + 0x544) as usize;
            call1(
                platform::read_u32(holder_vtable + 0x1C) as usize,
                (actor + 0x544) as u32,
            );
            steered = true;
        } else if fn_80ae79e0(actor) != 0 {
            platform::write_u8(actor + 0xEAE, 0);
        }
    }

    if !steered && !no_contact {
        let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B3_10E8)), read_f32(crate::platform::rel(0x80B3_109C))]); // 13.0, 96.0
        if fn_80ae78a0(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(0x80B3_10E0)) != 0 {
            platform::write_u8(actor + 0xEAE, 1);
        }
    }
    if !steered {
        fn_80ae7f10(actor);
        fn_80ae65c0(actor);
    }
    fn_80ae6560(actor);
}

/// `daEnPuku_c` attack/escape step: runs only while the `+0xEC0` latch is
/// clear.
///
/// Both countdowns `+0xEC0` and `+0xEC4` are decremented first. While `+0xEC0`
/// is non-zero the body just ticks the shared motion step [`fn_80ae7b00`].
/// When it reaches zero the `+0x584` clip restarts with blend `2.0`, the
/// damage-mask test [`fn_80ae7e90`] or a failed 0.8-speed pursuit
/// ([`fn_80ae7ca0`]) enters `EscapeSwim` (`0x80B77450`), and otherwise a
/// contact beyond `256.0` ([`fn_80ae7e00`]) with `+0xEC4` expired enters
/// `HellSrcRetur` (`0x80B77290`).
///
/// # Original
/// - Ghidra: `FUN_80ae8440` at `0x80AE8440` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8440_FUN_80ae8440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Decrements two countdowns, restarts one clip, may change state through
/// virtual slot `+0xD4` and ticks the motion and holder steps.
///
/// # Safety
/// The actor vtable, the `+0x544` holder and the contact query must be valid.
///
/// # Confidence
/// medium - the sequence is literal; the export passes a third word
/// (`iVar1`) to `FUN_80ae7e00` that the reconstructed callee does not use, so
/// it is dropped here (the callee only reads `f1` and `r4`).
pub unsafe fn fn_80ae8440(actor: usize) {
    let latch = platform::read_u32(actor + 0xEC0);
    if latch != 0 {
        platform::write_u32(actor + 0xEC0, latch - 1);
    }
    let cooldown = platform::read_u32(actor + 0xEC4);
    if cooldown != 0 {
        platform::write_u32(actor + 0xEC4, cooldown - 1);
    }

    if platform::read_u32(actor + 0xEC0) == 0 {
        call2_f64(
            0x8016_80E0,
            read_f32(crate::platform::rel(0x80B3_0FE0)) as f64, // 2.0
            (actor + 0x584) as u32,
        );
        fn_80ae7bf0(actor);
        fn_80ae7240(actor);

        if fn_80ae7e90(actor, platform::read_u8(actor + 0x355) as u32) != 0 {
            switch_state(actor, crate::platform::rel(0x80B7_7450)); // StateID_EscapeSwim
        } else if fn_80ae7ca0(read_f32(crate::platform::rel(0x80B3_10F0)) as f64, actor) == 0 {
            // 0.8: the pursuit step found no contact.
            switch_state(actor, crate::platform::rel(0x80B7_7450)); // StateID_EscapeSwim
        } else if platform::read_u32(actor + 0xEC4) == 0
            && fn_80ae7e00(read_f32(crate::platform::rel(0x80B3_10F4)) as f64, actor)
        {
            switch_state(actor, crate::platform::rel(0x80B7_7290)); // StateID_HellSrcRetur
        }

        fn_80ae65c0(actor);
        let holder_vtable = platform::read_u32(actor + 0x544) as usize;
        call1(
            platform::read_u32(holder_vtable + 0x1C) as usize,
            (actor + 0x544) as u32,
        );
        fn_80ae6560(actor);
    } else {
        fn_80ae7b00(actor);
    }
}

/// `daEnPuku_c` turnaround step: counts the three "motion finished" conditions
/// and enters `SrcSwim` or `LrSwim` when all three hold.
///
/// The three tests are: the pending word `+0xE9A` still clear, the per-side
/// x direction from `0x80B310F8` blended by [`fn_80ae7810`] with rate `0x100`,
/// and the clip latch [`fn_80ae7bf0`]. On completion the speeds are reset
/// through `0x80B30F18`, `+0xE6C` is cleared, and `+0xE68 == 1` selects
/// `SrcSwim` (`0x80B77210`) while anything else selects `LrSwim`
/// (`0x80B77390`) and re-anchors `+0x620` at the current x.
///
/// # Original
/// - Ghidra: `FUN_80ae8610` at `0x80AE8610` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8610_FUN_80ae8610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0xE6C`, `+0x620` and may change state through
/// virtual slot `+0xD4`; ticks the holder and the shared timer step.
///
/// # Safety
/// The actor vtable and the `+0x544` holder must be live.
///
/// # Confidence
/// high - the three-way counter, both tables and both state words are literal.
pub unsafe fn fn_80ae8610(actor: usize) {
    fn_80ae7240(actor);

    let side = platform::read_u8(actor + 0xEB1) as usize;
    let mut done = (platform::read_u16(actor + 0xE9A) == 0) as u8;

    let mut direction = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(0x80B3_10F8) + side * 4), // 1.0 or -1.0
        read_f32(crate::platform::rel(0x80B3_0FD8)),            // 0.0
        read_f32(crate::platform::rel(0x80B3_0FD8)),            // 0.0
    ]);
    if fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x100) != 0 {
        done += 1;
    }
    if fn_80ae7bf0(actor) != 0 {
        done += 1;
    }

    if done == 3 {
        let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_0F18) + face * 4)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_0FD8)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(0x80B3_0FD8)));
        platform::write_u32(actor + 0xE6C, 0);

        if platform::read_u32(actor + 0xE68) == 1 {
            switch_state(actor, crate::platform::rel(0x80B7_7210)); // StateID_SrcSwim
        } else {
            switch_state(actor, crate::platform::rel(0x80B7_7390)); // StateID_LrSwim
            platform::write_u32(actor + 0x620, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
        }
    }

    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}

/// `daEnPuku_c` rise/descend step: steers toward the contact with a `64.0`
/// vertical bias and keeps the `13.0`/`64.0` band with the `192.0` reach.
///
/// This is the sibling of [`fn_80ae8140`]: the same `+0xEAE` phase machine,
/// but the pursuit vector is `(contact.x - x, contact.y - y + 64.0, 0)` when
/// the actor already sits above the contact and `... - 64.0` when it does not.
/// The blended speed is scaled by `0.5` (`0x80B31010`) and the side table
/// `0x80B30F48` supplies the `0.5` return speed.
///
/// # Original
/// - Ghidra: `FUN_80ae8780` at `0x80AE8780` (620 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8780_FUN_80ae8780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes the phase, the speed triple, the `+0xE5C` cooldown, the position and
/// the model holder; ends with the shared timer step.
///
/// # Safety
/// The actor, its vtable and the `+0x544` holder must be live.
///
/// # Confidence
/// medium - every call and constant is literal; the `+0xEAE` phase meaning and
/// the `64.0` vertical bias are inferred from the arithmetic.
pub unsafe fn fn_80ae8780(actor: usize) {
    let zero = read_f32(crate::platform::rel(0x80B3_0FD8)); // 0.0
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(0x8006_4740, actor as u32, scratch.as_mut_ptr() as u32) as usize;

    let mut no_contact = false;
    if contact == 0 {
        let phase = platform::read_u8(actor + 0xEAE);
        if phase != 0 {
            if phase != 2 {
                platform::write_u32(actor + 0xE5C, 8);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_0F48) + side * 4)));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
                platform::write_u8(actor + 0xEAF, 0);
            }
            platform::write_u8(actor + 0xEAE, 2);
        }
        no_contact = true;
    }

    let mut steered = false;
    if platform::read_u8(actor + 0xEAE) != 0 {
        if platform::read_u8(actor + 0xEAE) != 2 {
            let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
            call2(0x8006_CED0, world.as_mut_ptr() as u32, contact as u32);

            // The vertical leg targets `contact + 64.0` when the actor sits at or
            // above the contact, and `contact - 64.0` when it sits below it.
            let above = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - world[1];
            let bias = if 0.0 <= above {
                read_f32(crate::platform::rel(0x80B3_1108)) // 64.0
            } else {
                read_f32(crate::platform::rel(0x80B3_110C)) // -64.0
            };
            let vertical = bias - above;

            let mut delta = crate::platform::GuestLocal::new( [world[0] - crate::game::layouts::DBaseActor::at(actor as usize).pos().x(), vertical, zero]);
            fn_80ae7810(actor, delta.as_mut_ptr() as usize, 0x100);
            call1(0x8017_0A00, delta.as_mut_ptr() as u32);

            let scale = read_f32(crate::platform::rel(0x80B3_1010)); // 0.5
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(delta[0] * scale);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(delta[1] * scale);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
            call1(FN_8006CD40, actor as u32);

            let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B3_10E8)), read_f32(crate::platform::rel(0x80B3_1108))]); // 13.0, 64.0
            if fn_80ae78a0(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(0x80B3_1100)) == 0 {
                platform::write_u8(actor + 0xEAE, 2);
                platform::write_u32(actor + 0xE5C, 8);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B3_0F48) + side * 4)));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
                platform::write_u8(actor + 0xEAF, 0);
            }

            let holder_vtable = platform::read_u32(actor + 0x544) as usize;
            call1(
                platform::read_u32(holder_vtable + 0x1C) as usize,
                (actor + 0x544) as u32,
            );
            steered = true;
        } else if fn_80ae79e0(actor) != 0 {
            platform::write_u8(actor + 0xEAE, 0);
        }
    }

    if !steered && !no_contact {
        let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B3_10E8)), read_f32(crate::platform::rel(0x80B3_1108))]); // 13.0, 64.0
        if fn_80ae78a0(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(0x80B3_1100)) != 0 {
            platform::write_u8(actor + 0xEAE, 1);
        }
    }
    if !steered {
        fn_80ae7f10(actor);
    }
    fn_80ae65c0(actor);
    fn_80ae76c0(actor);
    fn_80ae6560(actor);
}

/// `daEnPuku_c` turn-swim step: sets the x speed from the cosine of the
/// `+0x102` yaw and enters `LrSwim` when the turn latch fires.
///
/// The yaw halfword is scaled by `0.00390625` (`0x80B31124`), passed through
/// the cosine helper `0x80237BD0` and multiplied by `0.5` (`0x80B31010`).
///
/// # Original
/// - Ghidra: `FUN_80ae8e40` at `0x80AE8E40` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae8e40_FUN_80ae8e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
///
/// # Side effects
/// Writes `+0xE8`, may change state through virtual slot `+0xD4`, then ticks
/// the motion step, the spin arm, the holder and the shared timer.
///
/// # Safety
/// The actor vtable and the `+0x544` holder must be live.
///
/// # Confidence
/// medium - the arithmetic, the helper and the state word are literal; the
/// export wraps the short-to-double conversion in paired-single (`GQR3`)
/// noise and then multiplies the raw halfword, which is what is reproduced.
pub unsafe fn fn_80ae8e40(actor: usize) {
    if fn_80ae72b0(actor) != 0 {
        switch_state(actor, crate::platform::rel(0x80B7_7390)); // StateID_LrSwim
    }

    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16 as f64;
    let cosine = call1_f64_ret_f64(0x8023_7BD0, read_f32(crate::platform::rel(0x80B3_1124)) as f64 * angle);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x((read_f32(crate::platform::rel(0x80B3_1010)) as f64 * cosine) as f32);

    call1(0x8009_55F0, actor as u32);
    fn_80ae76c0(actor);
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}
