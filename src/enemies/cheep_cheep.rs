//! `daEnPuku_c`: 54 functions.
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
    platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x200));
    call1(0x8009_55F0, actor as u32);
    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || fn_80ae7240(actor));
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || fn_80ae76c0(actor));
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
        platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x100));
        platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || fn_80ae76c0(actor));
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
        // observed: the turn-around stores `f1` (the stepped value) again, not
        // the limit - `0x80AE8BE8`/`0x80AE8C0C` are `stfs f1,+0xEC` after the
        // value was already committed at `0x80AE8BC8`; only the phase advances.
        if phase & 1 == 0 {
            if value <= limit {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
                platform::write_u8(actor + 0xEAF, phase.wrapping_add(1));
            }
        } else if limit <= value {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
            platform::write_u8(actor + 0xEAF, phase.wrapping_add(1));
        }
    }

    let mut direction = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(actor as usize).speed().x(), crate::game::layouts::DBaseActor::at(actor as usize).speed().y(), zero]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x100));
    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CD40, actor as u32);
    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || fn_80ae7240(actor));
    fn_80ae65c0(actor);
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || fn_80ae76c0(actor));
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
    if platform::read_u32(actor + 0xE84) == 2 && platform::in_frame(crate::platform::rel(0x80AE_7A50u32), || fn_80ae7a50(actor)) != 0 {
        if platform::in_frame(crate::platform::rel(0x80AE_7E90u32), || fn_80ae7e90(actor, platform::read_u8(actor + 0x355) as u32)) == 0 {
            call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7410));
        }
    } else if beyond {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_73D0));
    }

    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || fn_80ae76c0(actor));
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

    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || fn_80ae7240(actor));
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let switch_state = platform::read_u32(vtable + 0xD4) as usize;
    if platform::in_frame(crate::platform::rel(0x80AE_7E90u32), || fn_80ae7e90(actor, platform::read_u8(actor + 0x355) as u32)) != 0 {
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7450));
    } else {
        // observed: `mr r4,r3` keeps 0x80AE7CA0's contact for 0x80AE7E00.
        let target = platform::in_frame(crate::platform::rel(0x80AE_7CA0u32), || fn_80ae7ca0(read_f32(crate::platform::rel(0x80B3_10F0)) as f64, actor));
        if target == 0 {
            call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7450));
        } else if platform::read_u32(actor + 0xEC4) == 0
            && platform::in_frame(crate::platform::rel(0x80AE_7E00u32), || fn_80ae7e00(read_f32(crate::platform::rel(0x80B3_10F4)) as f64, actor, target))
        {
            call2(switch_state, actor as u32, crate::platform::rel(0x80B7_7290));
        }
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
            platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, delta.as_mut_ptr() as usize, 0x100));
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
        } else if platform::in_frame(crate::platform::rel(0x80AE_79E0u32), || fn_80ae79e0(actor)) != 0 {
            platform::write_u8(actor + 0xEAE, 0);
        }
    }

    if !steered && !no_contact {
        let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B3_10E8)), read_f32(crate::platform::rel(0x80B3_109C))]); // 13.0, 96.0
        if platform::in_frame(crate::platform::rel(0x80AE_78A0u32), || fn_80ae78a0(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(0x80B3_10E0))) != 0 {
            platform::write_u8(actor + 0xEAE, 1);
        }
    }
    if !steered {
        platform::in_frame(crate::platform::rel(0x80AE_7F10u32), || fn_80ae7f10(actor));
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
        platform::in_frame(crate::platform::rel(0x80AE_7BF0u32), || fn_80ae7bf0(actor));
        platform::in_frame(crate::platform::rel(0x80AE_7240u32), || fn_80ae7240(actor));

        if platform::in_frame(crate::platform::rel(0x80AE_7E90u32), || fn_80ae7e90(actor, platform::read_u8(actor + 0x355) as u32)) != 0 {
            switch_state(actor, crate::platform::rel(0x80B7_7450)); // StateID_EscapeSwim
        } else {
            // observed: `mr r4,r3` keeps 0x80AE7CA0's contact for 0x80AE7E00.
            let target = platform::in_frame(crate::platform::rel(0x80AE_7CA0u32), || fn_80ae7ca0(read_f32(crate::platform::rel(0x80B3_10F0)) as f64, actor));
            if target == 0 {
                // 0.8: the pursuit step found no contact.
                switch_state(actor, crate::platform::rel(0x80B7_7450)); // StateID_EscapeSwim
            } else if platform::read_u32(actor + 0xEC4) == 0
                && platform::in_frame(crate::platform::rel(0x80AE_7E00u32), || fn_80ae7e00(read_f32(crate::platform::rel(0x80B3_10F4)) as f64, actor, target))
            {
                switch_state(actor, crate::platform::rel(0x80B7_7290)); // StateID_HellSrcRetur
            }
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
    platform::in_frame(crate::platform::rel(0x80AE_7240u32), || fn_80ae7240(actor));

    let side = platform::read_u8(actor + 0xEB1) as usize;
    let mut done = (platform::read_u16(actor + 0xE9A) == 0) as u8;

    let mut direction = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(0x80B3_10F8) + side * 4), // 1.0 or -1.0
        read_f32(crate::platform::rel(0x80B3_0FD8)),            // 0.0
        read_f32(crate::platform::rel(0x80B3_0FD8)),            // 0.0
    ]);
    if platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x100)) != 0 {
        done += 1;
    }
    if platform::in_frame(crate::platform::rel(0x80AE_7BF0u32), || fn_80ae7bf0(actor)) != 0 {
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
            platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, delta.as_mut_ptr() as usize, 0x100));
            call1(0x8017_0A00, delta.as_mut_ptr() as u32);

            let scale = read_f32(crate::platform::rel(0x80B3_1010)); // 0.5
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(delta[0] * scale);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(delta[1] * scale);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
            call1(FN_8006CD40, actor as u32);

            let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B3_10E8)), read_f32(crate::platform::rel(0x80B3_1108))]); // 13.0, 64.0
            if platform::in_frame(crate::platform::rel(0x80AE_78A0u32), || fn_80ae78a0(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(0x80B3_1100))) == 0 {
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
        } else if platform::in_frame(crate::platform::rel(0x80AE_79E0u32), || fn_80ae79e0(actor)) != 0 {
            platform::write_u8(actor + 0xEAE, 0);
        }
    }

    if !steered && !no_contact {
        let half = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B3_10E8)), read_f32(crate::platform::rel(0x80B3_1108))]); // 13.0, 64.0
        if platform::in_frame(crate::platform::rel(0x80AE_78A0u32), || fn_80ae78a0(actor, contact as u32, half.as_ptr() as usize, crate::platform::rel(0x80B3_1100))) != 0 {
            platform::write_u8(actor + 0xEAE, 1);
        }
    }
    if !steered {
        platform::in_frame(crate::platform::rel(0x80AE_7F10u32), || fn_80ae7f10(actor));
    }
    fn_80ae65c0(actor);
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || fn_80ae76c0(actor));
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
    if platform::in_frame(crate::platform::rel(0x80AE_72B0u32), || fn_80ae72b0(actor)) != 0 {
        switch_state(actor, crate::platform::rel(0x80B7_7390)); // StateID_LrSwim
    }

    // `psq_l` through GQR3 (u16), then two `fmuls`.
    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as f64;
    let cosine = call1_f64_ret_f64(
        0x8023_7BD0,
        platform::fmuls(read_f32(crate::platform::rel(0x80B3_1124)) as f64, angle) as f64,
    );
    crate::game::layouts::DBaseActor::at(actor as usize)
        .speed()
        .set_x(platform::fmuls(read_f32(crate::platform::rel(0x80B3_1010)) as f64, cosine));

    call1(0x8009_55F0, actor as u32);
    platform::in_frame(crate::platform::rel(0x80AE_76C0u32), || fn_80ae76c0(actor));
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80ae6560(actor);
}


/// Registers the fifteen `daEnPuku_c` (Cheep Cheep) states.
///
/// States in link order: `Swim`, `SrcSwim`, `HellSrcSwim`, `HellSrcRetur`,
/// `ReverseSrcSw`, `WaterWait`, `WaterMove`, `LrSwim`, `LrTurnSwim`,
/// `LrSrcSwim`, `EscapeSwim`, `DieFall`, `DieOther`, `EatOut`, `Ice`.
/// The last four use the death vtable `0x80B61068` and callback `0x80AEA590`,
/// and each carries an extra callback word.
///
/// # Original
/// - Ghidra: `FUN_80ae9990` at `0x80AE9990` (2,968 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae9990_FUN_80ae9990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates fifteen `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - fifteen distinct `daEnPuku_c::StateID_*` strings.
pub unsafe fn register_puku_states() {
    register_state(
        crate::platform::rel(0x80B7_71C0),
        crate::platform::rel(0x80B7_71D0),
        crate::platform::rel(0x80B6_0E94), // s__daEnPuku_c__StateID_Swim_ + 1
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0C78),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7200),
        crate::platform::rel(0x80B7_7210),
        crate::platform::rel(0x80B6_0EB0), // StateID_SrcSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0C9C),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7240),
        crate::platform::rel(0x80B7_7250),
        crate::platform::rel(0x80B6_0ED0), // StateID_HellSrcSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0CC0),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7280),
        crate::platform::rel(0x80B7_7290),
        crate::platform::rel(0x80B6_0EF0), // StateID_HellSrcRetur (truncated)
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0CE4),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_72C0),
        crate::platform::rel(0x80B7_72D0),
        crate::platform::rel(0x80B6_0F14), // StateID_ReverseSrcSw (truncated)
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D08),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7300),
        crate::platform::rel(0x80B7_7310),
        crate::platform::rel(0x80B6_0F38), // StateID_WaterWait
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D2C),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7340),
        crate::platform::rel(0x80B7_7350),
        crate::platform::rel(0x80B6_0F58), // StateID_WaterMove
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D50),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7380),
        crate::platform::rel(0x80B7_7390),
        crate::platform::rel(0x80B6_0F78), // StateID_LrSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D74),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_73C0),
        crate::platform::rel(0x80B7_73D0),
        crate::platform::rel(0x80B6_0F94), // StateID_LrTurnSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0D98),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7400),
        crate::platform::rel(0x80B7_7410),
        crate::platform::rel(0x80B6_0FB4), // StateID_LrSrcSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0DBC),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7440),
        crate::platform::rel(0x80B7_7450),
        crate::platform::rel(0x80B6_0FD4), // StateID_EscapeSwim
        crate::platform::rel(0x80B6_109C),
        crate::platform::rel(0x80B6_0DE0),
        crate::platform::rel(0x80AE_A530),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7480),
        crate::platform::rel(0x80B7_748C),
        crate::platform::rel(0x80B6_0FF4), // StateID_DieFall
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E04),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A620))),
    );
    register_state(
        crate::platform::rel(0x80B7_74C0),
        crate::platform::rel(0x80B7_74CC),
        crate::platform::rel(0x80B6_1010), // StateID_DieOther
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E28),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A610))),
    );
    register_state(
        crate::platform::rel(0x80B7_7500),
        crate::platform::rel(0x80B7_750C),
        crate::platform::rel(0x80B6_1030), // StateID_EatOut
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E4C),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A600))),
    );
    register_state(
        crate::platform::rel(0x80B7_7540),
        crate::platform::rel(0x80B7_754C),
        crate::platform::rel(0x80B6_1050), // StateID_Ice
        crate::platform::rel(0x80B6_1068),
        crate::platform::rel(0x80B6_0E70),
        crate::platform::rel(0x80AE_A590),
        Some(call0_ret_u32(crate::platform::rel(0x80AE_A5F0))),
    );
}

/// Allocating constructor of the 0xEC8-byte `pukupuku` actor.
///
/// Allocates `0xEC8` bytes, runs the base constructor, installs the class
/// vtable `0x80B609E0`, then initialises the model block (`+0x524`), the
/// matrix (`+0x544`), the first animation holder (`+0x584`, vtable
/// `0x80B330E0`), the two holder callbacks at `+0x5C0`/`+0x5C4`, and the
/// sub-object at `+0x5CC`. `+0x5C0` is written twice on purpose: first with
/// `0x803295D8`, then with `0x80329548` after the `+0x5CC` initialiser, which
/// is the class's "armed" state.
///
/// # Original
/// - Ghidra: `FUN_80ae5980` at `0x80AE5980` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5980_FUN_80ae5980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory and writes the whole construction skeleton.
///
/// # Safety
/// Must run with the REL image mapped at the synthetic base.
///
/// # Confidence
/// high - every store and call is literal; only the base constructor's
/// implicit `this` argument had to be restored (Ghidra prints none).
pub unsafe fn fn_80ae5980() -> usize {
    let actor = call1(0x8016_28C0, 0xEC8) as usize;
    if actor == 0 {
        return 0;
    }

    // inferred: the export prints no argument, but the fresh block is live in r3.
    call1(0x8009_4E80, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x80B6_09E0)); // class vtable
    call1(0x8006_9020, (actor + 0x524) as u32); // model holder
    platform::write_u32(actor + 0x540, 0);
    call1(0x8016_9CD0, (actor + 0x544) as u32); // matrix
    call1(0x8016_8D10, (actor + 0x584) as u32); // animation holder
    platform::write_u32(actor + 0x584, crate::platform::rel(0x80B3_30E0));
    platform::write_u32(actor + 0x5BC, 0);
    platform::write_u32(actor + 0x5C0, 0x8032_95D8);
    platform::write_u32(actor + 0x5C4, 0);
    platform::write_u32(actor + 0x5C8, 0);
    call1(0x8016_A5E0, (actor + 0x5CC) as u32); // sub-object
    platform::write_u32(actor + 0x5C0, 0x8032_9548);
    platform::write_u32(actor + 0x5E8, 0);
    actor
}

/// Ceiling clamp: pulls `+0xB0` down to the stage ceiling and reports whether
/// the actor had to be moved.
///
/// The ceiling is `0x80429DD0`'s stage object at `+0x8FEC4`, minus `16.0`
/// (`0x80B30FF4`), the same stage object family that the other enemy lanes use
/// for their height queries. `1` is returned only when the write happened.
///
/// # Original
/// - Ghidra: `FUN_80ae65c0` at `0x80AE65C0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae65c0_FUN_80ae65c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose altitude word lives at `+0xB0`.
///
/// # Returns
/// `1` when the actor was clamped, `0` otherwise.
///
/// # Side effects
/// Writes `+0xB0` when the clamp applies.
///
/// # Safety
/// The stage pointer at `0x80429DD0` must be non-null.
///
/// # Confidence
/// medium - the clamp and constant are literal; the `+0x8FEC4` element is
/// inferred to be the ceiling height from its use in the same expression.
pub unsafe fn fn_80ae65c0(actor: usize) -> u32 {
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let ceiling = read_f32(stage + 0x8FEC4) - read_f32(crate::platform::rel(0x80B3_0FF4)); // - 16.0
    if ceiling <= read_f32(actor + 0xB0) {
        write_f32(actor + 0xB0, ceiling);
        return 1;
    }
    0
}

/// Compares two argument pairs and returns whether both halves match.
///
/// The first argument is unused in the original; the compare is
/// `(a == c) && (b == d)`.
///
/// # Original
/// - Ghidra: `FUN_80ae6600` at `0x80AE6600` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6600_FUN_80ae6600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `1` when both pairs match, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the two compares are the entire body.
pub unsafe fn fn_80ae6600(_unused: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    if a != c {
        return 0;
    }
    if b != d {
        return 0;
    }
    1
}

/// Seeds the eleven-word hit record at `+0x414..+0x433`.
///
/// The four float slots come in as `f64` arguments and are narrowed to `f32`.
/// The three trailing words are the fixed constant block `0x80B31028..30`
/// (`0x80357BF4`, `-1`, `-1`), the two mode bytes are stored in swapped order
/// (`+0x430` gets the seventh argument, `+0x431` the sixth), and `+0x432` is
/// set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae6880` at `0x80AE6880` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6880_FUN_80ae6880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `x`, `y`, `z`, `w`: the four attack-record floats.
/// - `actor`: record owner.
/// - `class_byte`: stored at `+0x431`.
/// - `side`: stored at `+0x430`.
///
/// # Side effects
/// Writes eleven words/b the record block.
///
/// # Safety
/// `actor` must be a live enemy actor.
///
/// # Confidence
/// high - every slot and constant is literal.
pub unsafe fn fn_80ae6880(
    x: f64,
    y: f64,
    z: f64,
    w: f64,
    actor: usize,
    class_byte: u8,
    side: u8,
) {
    platform::write_u8(actor + 0x432, 1);
    write_f32(actor + 0x414, x as f32);
    write_f32(actor + 0x418, y as f32);
    write_f32(actor + 0x41C, z as f32);
    write_f32(actor + 0x420, w as f32);
    // observed: the constant block is 0x80357BF4, -1, -1.
    platform::write_u32(actor + 0x424, 0x8035_7BF4);
    platform::write_u32(actor + 0x428, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x42C, 0xFFFF_FFFF);
    platform::write_u8(actor + 0x430, side);
    platform::write_u8(actor + 0x431, class_byte);
}

/// Clears the squash pivot at `+0xE54` to zero.
///
/// # Original
/// - Ghidra: `FUN_80ae6f00` at `0x80AE6F00` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6f00_FUN_80ae6f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the `+0xE54` float.
///
/// # Side effects
/// Writes one word.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - single store of `0x80B30FD8` (`0.0`).
pub unsafe fn fn_80ae6f00(actor: usize) {
    write_f32(actor + 0xE54, read_f32(crate::platform::rel(0x80B3_0FD8)));
}

/// Water/terrain query for a point relative to the actor.
///
/// Calls the engine's 2-D region test `0x80075270(x, y, +0x38F, 0)` and turns
/// its result into a boolean. The C tail `(-r | r) >> 31` is exactly
/// `r != 0`.
///
/// # Original
/// - Ghidra: `FUN_80ae7160` at `0x80AE7160` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7160_FUN_80ae7160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor carrying the layer byte at `+0x38F`.
/// - `point`: pointer to two `f32` (x, y) in world space.
///
/// # Returns
/// `1` when `0x80075270` reports the point inside the region, else `0`.
///
/// # Side effects
/// None; the query is read-only.
///
/// # Safety
/// `point` must address two readable floats.
///
/// # Confidence
/// high - the call and the sign trick are explicit; only the callee's role is
/// inferred from its use as a region test.
pub unsafe fn fn_80ae7160(actor: usize, point: usize) -> u32 {
    let result = call2_f64_2u32(
        0x8007_5270,
        read_f32(point) as f64,
        read_f32(point + 4) as f64,
        platform::read_u8(actor + 0x38F) as u32,
        0,
    );
    (result != 0) as u32
}

/// Selects the movement speed for the current mode and facing side.
///
/// Four `(+x, -x)` pairs live at `0x80B30F18` (0.5), `0x80B30F20` (0.25),
/// `0x80B30F28` (0.4) and `0x80B30F30` (0.15); the mode at `+0xE6C` picks the
/// table and the side byte at `+0x348` picks the entry. With `slot == 0` the
/// value goes to the x speed `+0xE8` and the y/z speeds are cleared; otherwise
/// it goes to the alternate speed `+0xF4`.
///
/// # Original
/// - Ghidra: `FUN_80ae71a0` at `0x80AE71A0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae71a0_FUN_80ae71a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with `+0xE6C` (mode) and `+0x348` (side).
/// - `slot`: 0 for the primary triple, non-zero for `+0xF4`.
///
/// # Side effects
/// Writes speed words only.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the four tables, the index and the stores are literal; the table
/// values were read from the REL image.
pub unsafe fn fn_80ae71a0(actor: usize, slot: u32) {
    let side = platform::read_u8(actor + 0x348) as usize;
    let table = match platform::read_u32(actor + 0xE6C) {
        0 => crate::platform::rel(0x80B3_0F18),
        1 => crate::platform::rel(0x80B3_0F20),
        2 => crate::platform::rel(0x80B3_0F28),
        _ => crate::platform::rel(0x80B3_0F30),
    };
    let value = platform::read_u32(table + side * 4);
    if slot == 0 {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B3_0FD8)));
        write_f32(actor + 0xF0, read_f32(crate::platform::rel(0x80B3_0FD8)));
        platform::write_u32(actor + 0xE8, value);
    } else {
        platform::write_u32(actor + 0xF4, value);
    }
}

/// Latches the "start swim" clip event and reports it once.
///
/// Requires the pending flag `+0xE9A` to be non-zero and the animation query
/// `0x80097B30(actor, 0x80B30F10, 0x80B30F14)` to report the event. On success
/// it clears `+0xE9A` and returns `1`, so the caller sees the edge only once.
///
/// # Original
/// - Ghidra: `FUN_80ae7240` at `0x80AE7240` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7240_FUN_80ae7240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the pending word at `+0xE9A`.
///
/// # Returns
/// `1` on the frame the event fires, otherwise `0`.
///
/// # Side effects
/// Clears `+0xE9A` when the event fires.
///
/// # Safety
/// The actor's animation object must be valid.
///
/// # Confidence
/// medium - the guard and the latch are literal; the two-word clip range at
/// `0x80B30F10` is passed by address and its meaning is inferred.
pub unsafe fn fn_80ae7240(actor: usize) -> u32 {
    if platform::read_u16(actor + 0xE9A) == 0 {
        return 0;
    }
    if call3(0x8009_7B30, actor as u32, crate::platform::rel(0x80B3_0F10), crate::platform::rel(0x80B3_0F14)) == 0 {
        return 0;
    }
    platform::write_u16(actor + 0xE9A, 0);
    1
}

/// Second clip latch, identical to [`fn_80ae7240`] but with the range word
/// `0x80B31094` instead of `0x80B30F14`.
///
/// # Original
/// - Ghidra: `FUN_80ae72b0` at `0x80AE72B0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae72b0_FUN_80ae72b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the pending word at `+0xE9A`.
///
/// # Returns
/// `1` on the frame the event fires, otherwise `0`.
///
/// # Side effects
/// Clears `+0xE9A` when the event fires.
///
/// # Safety
/// The actor's animation object must be valid.
///
/// # Confidence
/// medium - as `0x80AE7240`; only the range word differs.
pub unsafe fn fn_80ae72b0(actor: usize) -> u32 {
    if platform::read_u16(actor + 0xE9A) == 0 {
        return 0;
    }
    if call3(0x8009_7B30, actor as u32, crate::platform::rel(0x80B3_0F10), crate::platform::rel(0x80B3_1094)) == 0 {
        return 0;
    }
    platform::write_u16(actor + 0xE9A, 0);
    1
}

/// Builds the `pukupuku` model, its body clip and its animation holders.
///
/// Loads `g3d/pukupuku.brres` under the name `pukupuku` (`0x80B60990` /
/// `0x80B609A4`), binds it to the model holder at `+0x544` with animation id
/// `0x23`, binds the `swim` clip (`0x80B609B0`) to `+0x584`, applies blend
/// `1.0`, then binds the second animation into `+0x5C0` and stores its handle
/// at `+0x5BC`.
///
/// # Original
/// - Ghidra: `FUN_80ae7320` at `0x80AE7320` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7320_FUN_80ae7320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose model block starts at `+0x524`.
///
/// # Side effects
/// Allocates a model plus two animation holders; writes `+0x540`, `+0x544`,
/// `+0x584`, `+0x5BC`, `+0x5C0`.
///
/// # Safety
/// The resource manager at `0x8042A038` and the holder at `+0x524` must be
/// valid.
///
/// # Confidence
/// high - both asset strings, the clip name and every holder store are
/// explicit.
pub unsafe fn fn_80ae7320(actor: usize) {
    call5(
        0x8006_90C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        // "pukupuku"
        crate::platform::rel(0x80B6_09A4),
        // "g3d/pukupuku.brres"
        crate::platform::rel(0x80B6_0990),
    );
    platform::write_u32(actor + 0x540, model);

    let body = call2(0x8023_9E30, (actor + 0x540) as u32, crate::platform::rel(0x80B6_09A4));
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        0x8016_9D90,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(0x8006_4BD0, (actor + 0x544) as u32);

    // "swim"
    let swim = call2(0x8023_A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B6_09B0));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut swim_slot = crate::platform::GuestLocal::new( [swim]);
    call5(
        0x8016_50D0,
        (actor + 0x584) as u32,
        body_ref.as_mut_ptr() as u32,
        swim_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    call4(
        0x8016_51F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        swim_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        0x8016_9F80,
        read_f32(crate::platform::rel(0x80B3_0FE8)) as f64, // 1.0
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    let anim = call2(0x8023_A200, (actor + 0x540) as u32, crate::platform::rel(0x80B6_09A4));
    platform::write_u32(actor + 0x5BC, anim);
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut anim_slot = crate::platform::GuestLocal::new( [anim]);
    call6(
        0x8016_6830,
        (actor + 0x5C0) as u32,
        body_ref.as_mut_ptr() as u32,
        anim_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    call1(0x8006_90E0, (actor + 0x524) as u32);
}

/// Builds the spiky `pukupuku_toge` model, its clips and its holders.
///
/// Same shape as [`fn_80ae7320`] with `g3d/pukupuku_toge.brres` under the name
/// `pukupuku_toge` (`0x80B609B8` / `0x80B609D0`) and the `swim` clip for the
/// `+0x584` holder. It additionally binds the look-at holder `+0x5C0` to the
/// model (vtable slot `+0x18`), then zeroes both animation timelines with
/// `0x80166EF0`/`0x80166F10`.
///
/// # Original
/// - Ghidra: `FUN_80ae7470` at `0x80AE7470` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7470_FUN_80ae7470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose model block starts at `+0x524`.
///
/// # Side effects
/// Allocates a model plus two animation holders; writes `+0x540`, `+0x544`,
/// `+0x584`, `+0x5BC`, `+0x5C0` and joins the holder to the model.
///
/// # Safety
/// The resource manager at `0x8042A038` and the holder at `+0x524` must be
/// valid.
///
/// # Confidence
/// high - both asset strings, the clip name and every holder store are
/// explicit.
pub unsafe fn fn_80ae7470(actor: usize) {
    call5(
        0x8006_90C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        // "pukupuku_toge"
        crate::platform::rel(0x80B6_09D0),
        // "g3d/pukupuku_toge.brres"
        crate::platform::rel(0x80B6_09B8),
    );
    platform::write_u32(actor + 0x540, model);

    let body = call2(0x8023_9E30, (actor + 0x540) as u32, crate::platform::rel(0x80B6_09D0));
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        0x8016_9D90,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(0x8006_4BD0, (actor + 0x544) as u32);

    // "swim"
    let swim = call2(0x8023_A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B6_09B0));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut swim_slot = crate::platform::GuestLocal::new( [swim]);
    call5(
        0x8016_50D0,
        (actor + 0x584) as u32,
        body_ref.as_mut_ptr() as u32,
        swim_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    call4(
        0x8016_51F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        swim_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        0x8016_9F80,
        read_f32(crate::platform::rel(0x80B3_0FE8)) as f64, // 1.0
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    let anim = call2(0x8023_A200, (actor + 0x540) as u32, crate::platform::rel(0x80B6_09D0));
    platform::write_u32(actor + 0x5BC, anim);
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut anim_slot = crate::platform::GuestLocal::new( [anim]);
    call6(
        0x8016_6830,
        (actor + 0x5C0) as u32,
        body_ref.as_mut_ptr() as u32,
        anim_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    let mut handle = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x5BC)]);
    call5(
        0x8016_6BD0,
        (actor + 0x5C0) as u32,
        (actor + 0x544) as u32,
        handle.as_mut_ptr() as u32,
        0,
        1,
    );
    let holder = actor + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        holder as u32,
        (actor + 0x5C0) as u32,
    );
    call3_f64(0x8016_6EF0, read_f32(crate::platform::rel(0x80B3_0FD8)) as f64, (actor + 0x5C0) as u32, 0);
    call3_f64(0x8016_6F10, read_f32(crate::platform::rel(0x80B3_0FD8)) as f64, (actor + 0x5C0) as u32, 0);
    call1(0x8006_90E0, (actor + 0x524) as u32);
}

/// Pushes the current position into the 256-entry trail history.
///
/// The history is two parallel `u32` arrays: `+0x62C` holds x and `+0xA2C`
/// holds y, indexed by the 16-bit cursor at `+0xE8E` and wrapping at `0x100`.
/// Samples are only recorded in states `4` and `5` (the `+0xE68` word). The
/// byte at `+0xEAD` is a plain countdown that is decremented when non-zero.
///
/// # Original
/// - Ghidra: `FUN_80ae7620` at `0x80AE7620` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7620_FUN_80ae7620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor owning the trail arrays.
///
/// # Side effects
/// Writes two history words, advances the cursor and decrements `+0xEAD`.
///
/// # Safety
/// The array bounds rely on `+0xE8E` staying below `0x100`, which the code
/// enforces itself.
///
/// # Confidence
/// high - the two array bases, the cursor wrap and the state gate are literal.
pub unsafe fn fn_80ae7620(actor: usize) {
    let countdown = platform::read_u8(actor + 0xEAD);
    if countdown != 0 {
        platform::write_u8(actor + 0xEAD, countdown - 1);
    }

    let state = platform::read_u32(actor + 0xE68) as i32;
    if ((state - 4) as u32) < 2 {
        let index = platform::read_u16(actor + 0xE8E) as usize;
        platform::write_u32(actor + 0x62C + index * 4, platform::read_u32(actor + 0xAC));
        platform::write_u32(actor + 0xA2C + index * 4, platform::read_u32(actor + 0xB0));
        let next = platform::read_u16(actor + 0xE8E).wrapping_add(1);
        platform::write_u16(actor + 0xE8E, next);
        if next > 0xFF {
            platform::write_u16(actor + 0xE8E, 0);
        }
    }
}

/// Empty virtual hook: the original body is a bare `return`.
///
/// # Original
/// - Ghidra: `FUN_80ae76b0` at `0x80AE76B0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae76b0_FUN_80ae76b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// None.
///
/// # Safety
/// Nothing is dereferenced.
///
/// # Confidence
/// high - the export is a single `return`.
pub unsafe fn fn_80ae76b0() {}

/// Arms the spin: when a player is available and no spin is pending, the
/// accumulator `+0xE74` starts at `0` with step `0x800`.
///
/// `0x800665A0` is called with the global player table at `0x80429D40` and
/// returns non-zero when a player exists (the argument is implicit in the
/// Ghidra output).
///
/// # Original
/// - Ghidra: `FUN_80ae76c0` at `0x80AE76C0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae76c0_FUN_80ae76c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the pending flag `+0xEA2`.
///
/// # Side effects
/// Writes `+0xEA2`, `+0xE74` and `+0xE78`.
///
/// # Safety
/// The player table must be initialised.
///
/// # Confidence
/// medium - the guard and stores are literal; the callee's role is inferred
/// from the player-table argument.
pub unsafe fn fn_80ae76c0(actor: usize) {
    let player = call1(0x8006_65A0, platform::read_u32(0x8042_9D40));
    if player != 0 && platform::read_u16(actor + 0xEA2) == 0 {
        platform::write_u16(actor + 0xEA2, 1);
        platform::write_u32(actor + 0xE74, 0);
        platform::write_u32(actor + 0xE78, 0x800);
    }
}

/// Advances the spin, or cancels it when the tracked object disappears.
///
/// The sub-object at `+0x394` exposes slot `+0x28` (a target pointer), whose
/// own slot `+0x14` is a type test against `0x80358004`. If the test reports a
/// match the spin is abandoned (`+0xEA2 = 0`). Otherwise, while the spin is
/// pending, the step `+0xE78` is ramped down by `0x200` once the accumulator
/// passes `0xDFFF` (clamped at `0x200`), the accumulator is advanced, the yaw
/// at `+0x104` is rotated by the step, and everything resets when the
/// accumulator passes `0xFFFF`.
///
/// # Original
/// - Ghidra: `FUN_80ae7720` at `0x80AE7720` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7720_FUN_80ae7720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the spin accumulator.
///
/// # Side effects
/// Writes the yaw, the accumulator, the step and the pending flag.
///
/// # Safety
/// The target object at `+0x394` and its vtable must be live.
///
/// # Confidence
/// medium - the virtual slots and `0x80358004` are explicit, but the target
/// class is not named by the export.
pub unsafe fn fn_80ae7720(actor: usize) {
    let holder = actor + 0x394;
    let holder_vtable = platform::read_u32(holder) as usize;
    let target = call1(
        platform::read_u32(holder_vtable + 0x28) as usize,
        holder as u32,
    ) as usize;
    let target_vtable = platform::read_u32(target) as usize;
    let found = call2(
        platform::read_u32(target_vtable + 0x14) as usize,
        target as u32,
        0x8035_8004,
    );
    if found != 0 {
        platform::write_u16(actor + 0xEA2, 0);
        return;
    }
    if platform::read_u16(actor + 0xEA2) == 0 {
        return;
    }

    let mut step = platform::read_u32(actor + 0xE78) as i32;
    if platform::read_u32(actor + 0xE74) > 0xDFFF {
        step -= 0x200;
        platform::write_u32(actor + 0xE78, step as u32);
        if (step as i16) < 0x201 {
            step = 0x200;
            platform::write_u32(actor + 0xE78, 0x200);
        }
    }

    let total = platform::read_u32(actor + 0xE74).wrapping_add(step as u32);
    platform::write_u32(actor + 0xE74, total);
    let yaw = platform::read_u16(actor + 0x104).wrapping_add(step as u16);
    platform::write_u16(actor + 0x104, yaw);
    if total > 0xFFFF {
        platform::write_u16(actor + 0x104, 0);
        platform::write_u32(actor + 0xE74, 0);
        platform::write_u16(actor + 0xEA2, 0);
    }
}

/// Blends the yaw at `+0x100` toward a direction vector.
///
/// The target angle is `atan2(x, z)` (`0x801611C0`), shifted by `-0x4000` on
/// side 0 and by `+0x4000` after mirroring z on side 1. The blended angle is
/// written back through `0x8015F4F0(yaw, target, step)`, whose status return
/// is forwarded to the caller (the export keeps no return statement, so the
/// value is the callee's result).
///
/// # Original
/// - Ghidra: `FUN_80ae7810` at `0x80AE7810` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7810_FUN_80ae7810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the facing byte `+0x348` and yaw `+0x100`.
/// - `vector`: pointer to two `f32` (x, z) in world space.
/// - `step`: blend rate handed to `0x8015F4F0`.
///
/// # Returns
/// The status word of `0x8015F4F0` (non-zero when the blend moved).
///
/// # Side effects
/// Writes `+0x100`.
///
/// # Safety
/// `vector` must address two readable floats.
///
/// # Confidence
/// high - the mirrored angle, the two shifts and the blend call are literal;
/// the return is inferred from the caller's use as a flag.
pub unsafe fn fn_80ae7810(actor: usize, vector: usize, step: u32) -> u32 {
    let x = read_f32(vector);
    let z = read_f32(vector + 4);
    let target = if platform::read_u8(actor + 0x348) == 0 {
        (call2_f64_f64(0x8016_11C0, x as f64, z as f64) as i16).wrapping_sub(0x4000)
    } else {
        (call2_f64_f64(0x8016_11C0, x as f64, -(z as f64)) as i16).wrapping_add(0x4000)
    };

    let mut yaw = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x100)]);
    let result = call3(0x8015_F4F0, yaw.as_mut_ptr() as u32, target as u32, step);
    platform::write_u16(actor + 0x100, yaw[0]);
    result
}

/// Side-aware overlap band test against the player position.
///
/// `half` points at `(half_width, half_height)` and `offsets` at the signed
/// pair `(+behind, -behind)`. On side 0 the horizontal band is
/// `[x + half_width, x + offsets[0]]`; on side 1 it is
/// `[x + offsets[side], x - half_width]`. The vertical band is always
/// `y +/- half_height`, and the `+0xE5C` cooldown must have expired.
///
/// # Original
/// - Ghidra: `FUN_80ae78a0` at `0x80AE78A0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae78a0_FUN_80ae78a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the facing byte `+0x348`.
/// - `contact`: forwarded to the position query (unused in the comparison).
/// - `half`: two `f32`: horizontal half width, vertical half height.
/// - `offsets`: two `f32`: positive and negative reach.
///
/// # Returns
/// `1` when the player position lies inside the band and the cooldown is over.
///
/// # Side effects
/// Decrements `+0xE5C`.
///
/// # Safety
/// Both pointers must address two readable floats.
///
/// # Confidence
/// medium - the arithmetic and every comparison are literal; the position
/// query's two output slots are assigned as x and y by their compared fields.
pub unsafe fn fn_80ae78a0(
    actor: usize,
    contact: u32,
    half: usize,
    offsets: usize,
) -> u32 {
    if platform::read_u32(actor + 0xE5C) != 0 {
        let timer = platform::read_u32(actor + 0xE5C) - 1;
        platform::write_u32(actor + 0xE5C, timer);
    }

    let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
    // observed: `0x80AE78DC` calls `0x8006CED0` with the incoming `r4`
    // (the contact pointer), not with the actor.
    call2(0x8006_CED0, world.as_mut_ptr() as u32, contact);

    let x = read_f32(actor + 0xAC);
    let side = platform::read_u8(actor + 0x348) as usize;
    let (lower, upper) = if side == 0 {
        (x + read_f32(half), x + read_f32(offsets))
    } else {
        (x + read_f32(offsets + side * 4), x - read_f32(half))
    };
    let reach = read_f32(half + 4);
    let y = read_f32(actor + 0xB0);

    let inside = lower <= world[0]
        && world[0] <= upper
        && y - reach <= world[1]
        && world[1] <= y + reach;
    if inside && platform::read_u32(actor + 0xE5C) == 0 {
        return 1;
    }
    0
}

/// Normalises the `(x, z)` velocity and blends the yaw toward it, reporting
/// whether the blend moved.
///
/// The velocity triple is built from `+0xE8`, `+0xEC` and `0.0`, normalised by
/// `0x80170A00`, then handed to [`fn_80ae7810`] with rate `0x100`.
///
/// # Original
/// - Ghidra: `FUN_80ae79e0` at `0x80AE79E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae79e0_FUN_80ae79e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the velocity triple at `+0xE8`.
///
/// # Returns
/// `1` when [`fn_80ae7810`] reports movement, else `0`.
///
/// # Side effects
/// Writes the yaw through [`fn_80ae7810`].
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the normalise call, the rate and the boolean fold are literal.
pub unsafe fn fn_80ae79e0(actor: usize) -> u32 {
    let mut direction = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xE8),
        platform::read_u32(actor + 0xEC),
        platform::read_u32(crate::platform::rel(0x80B3_0FD8)),
    ]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    let result = platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x100));
    (result != 0) as u32
}

/// Contact proximity test: is a contact actor within `96.0` of the actor's
/// centre in the horizontal plane?
///
/// The contact is found with `0x80064740`, its world position read with
/// `0x8006CED0`, and the distance computed by the double `sqrt` at
/// `0x802BE470`.
///
/// # Original
/// - Ghidra: `FUN_80ae7a50` at `0x80AE7A50` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7a50_FUN_80ae7a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the centre at `+0xAC`/`+0xB0`.
///
/// # Returns
/// `1` when a contact exists and its horizontal distance is at most `96.0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be a live actor with a valid contact query.
///
/// # Confidence
/// high - the threshold `0x80B3109C` (96.0) and every call are literal.
pub unsafe fn fn_80ae7a50(actor: usize) -> u32 {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(0x8006_4740, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    if contact == 0 {
        return 0;
    }

    let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(0x8006_CED0, world.as_mut_ptr() as u32, contact as u32);
    let dx = world[0] - read_f32(actor + 0xAC);
    let dy = world[1] - read_f32(actor + 0xB0);
    let distance = call1_f64_ret_f64(0x802B_E470, (dx * dx + dy * dy) as f64) as f32;
    (distance.abs() <= read_f32(crate::platform::rel(0x80B3_109C))) as u32
}

/// Squash/stretch ramp over phases `0..=5`.
///
/// The scale at `+0xDC` moves toward `2.0` in even phases and back toward
/// `1.5` in odd phases in `0.25` steps; `+0xE0`/`+0xE4` mirror it. The vertical
/// and horizontal speeds `+0x170`/`+0x16C` are set from `6.0` and `8.0`; after
/// six phases the ramp clears `+0xEB4` and returns `0`, otherwise it returns
/// `1` so the caller keeps the squash alive.
///
/// # Original
/// - Ghidra: `FUN_80ae7b00` at `0x80AE7B00` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7b00_FUN_80ae7b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the ramp state at `+0xEB4`/`+0xEB8`.
///
/// # Returns
/// `0` when the ramp finished, `1` while it continues.
///
/// # Side effects
/// Writes the scale, the two mirror copies and the two speeds.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - both clamps, the six-phase limit and the two factors are literal.
pub unsafe fn fn_80ae7b00(actor: usize) -> u32 {
    let low = read_f32(crate::platform::rel(0x80B3_0FE4)); // 1.5
    let high = read_f32(crate::platform::rel(0x80B3_0FE0)); // 2.0
    if platform::read_u32(actor + 0xEB4) == 0 {
        return 0;
    }

    let mut phase = platform::read_u32(actor + 0xEB8);
    let mut scale = read_f32(actor + 0xDC);
    if phase & 1 == 0 {
        scale += read_f32(crate::platform::rel(0x80B3_0FF0)); // 0.25
        write_f32(actor + 0xDC, scale);
        if high <= scale {
            write_f32(actor + 0xDC, high);
            phase += 1;
            platform::write_u32(actor + 0xEB8, phase);
        }
    } else {
        scale -= read_f32(crate::platform::rel(0x80B3_0FF0));
        write_f32(actor + 0xDC, scale);
        if scale <= low {
            write_f32(actor + 0xDC, low);
            phase += 1;
            platform::write_u32(actor + 0xEB8, phase);
        }
    }

    let scale = read_f32(actor + 0xDC);
    write_f32(actor + 0xE0, scale);
    write_f32(actor + 0xE4, scale);

    // observed: `cmpwi r0,6` / `blt` (signed).
    if platform::read_i32(actor + 0xEB8) > 5 {
        platform::write_u32(actor + 0xEB4, 0);
        write_f32(actor + 0x170, read_f32(crate::platform::rel(0x80B3_10A0)) * scale);
        write_f32(actor + 0x16C, read_f32(crate::platform::rel(0x80B3_10A4)) * scale);
        return 0;
    }

    write_f32(actor + 0x170, read_f32(crate::platform::rel(0x80B3_10A0)) * scale);
    write_f32(actor + 0x16C, read_f32(crate::platform::rel(0x80B3_10A4)) * scale);
    1
}

/// Decays the squash back to `1.0` and commits the two scale speeds.
///
/// If [`fn_80ae7b00`] reports that the ramp finished, the scale at `+0xDC` is
/// shaved by `0.125` per frame down to `1.0` and copied to `+0xE0`/`+0xE4`.
/// The speeds are always recomputed: `+0x170 = 6.0 * +0xE0` and
/// `+0x16C = 8.0 * +0xDC`. The return value is whether the scale reached
/// `1.0` exactly.
///
/// # Original
/// - Ghidra: `FUN_80ae7bf0` at `0x80AE7BF0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7bf0_FUN_80ae7bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the scale block.
///
/// # Returns
/// `1` when the scale is exactly `1.0` after the step, else `0`.
///
/// # Side effects
/// Writes the scale, its mirror and the two speeds.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the deca step, the floor and both factors are literal.
pub unsafe fn fn_80ae7bf0(actor: usize) -> u32 {
    let one = read_f32(crate::platform::rel(0x80B3_0FE8)); // 1.0
    if fn_80ae7b00(actor) == 0 && one != read_f32(actor + 0xDC) {
        let mut scale = read_f32(actor + 0xDC) - read_f32(crate::platform::rel(0x80B3_10A8)); // 0.125
        if scale <= one {
            scale = one;
        }
        write_f32(actor + 0xDC, scale);
        write_f32(actor + 0xE0, scale);
        write_f32(actor + 0xE4, scale);
    }

    write_f32(actor + 0x170, read_f32(crate::platform::rel(0x80B3_10A0)) * read_f32(actor + 0xE0));
    write_f32(actor + 0x16C, read_f32(crate::platform::rel(0x80B3_10A4)) * read_f32(actor + 0xDC));
    (one == read_f32(actor + 0xDC)) as u32
}

/// Tests whether the player at `+0x355` carries the damage bit for this
/// actor.
///
/// `0x802DD1EC(0, 1, player - 1)` builds a 64-bit mask, and two globals at
/// `0x8042A078`/`0x8042A07C` are ANDed against its high and low halves
/// respectively. A non-zero result means the player's attack record covers
/// this actor.
///
/// # Original
/// - Ghidra: `FUN_80ae7e90` at `0x80AE7E90` (96 bytes)
/// - Extent: `0x80AE7E90..0x80AE7EF0` (96 bytes), closing `blr` at `0x80AE7EEC`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7e90_FUN_80ae7e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: unused by the export (the player index carries the information).
/// - `player`: one-based player slot; `0` disables the test.
///
/// # Returns
/// `1` when any bit of the mask is set, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player table must be initialised.
///
/// # Confidence
/// medium - the mask halves and the AND/OR are literal; the exact meaning of
/// the two globals is inferred from the damage context.
pub unsafe fn fn_80ae7e90(_actor: usize, player: u32) -> u32 {
    if player == 0 {
        return 0;
    }
    let mask = call3_u64(0x802D_D1EC, 0, 1, player - 1);
    let masks = platform::read_u32(0x8042_A078) as usize;
    let low_global = platform::read_u32(masks);
    let high_global = platform::read_u32(masks + 4);
    let hit = (high_global & (mask as u32)) != 0 || (low_global & ((mask >> 32) as u32)) != 0;
    hit as u32
}

// ---------------------------------------------------------------------------
// 85a. `daEnPuku_c` state-descriptor skeleton (`0x80AEA530..0x80AEA8E0`)
// ---------------------------------------------------------------------------
//
// `register_puku_states` pushes each of its fifteen records through these
// helpers: the eleven normal states use the callback at `0x80AEA530`, the four
// death states the copy at `0x80AEA590` plus an extra callback word produced at
// `0x80AEA5F0..0x80AEA620`.

/// Registration callback shared by the eleven non-death `daEnPuku_c` records.
///
/// Same two-call shape as [`fn_80ae33c0`]: `0x8015F800(state, 0)` on a non-null
/// state, then `0x802B9280(state)` when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80aea530` at `0x80AEA530` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea530_FUN_80aea530.c`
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
/// Calls two engine helpers.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - the body is byte-for-byte the module-wide callback shape.
pub unsafe fn fn_80aea530(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(0x8015_F800, state as u32, 0);
        if mode > 0 {
            call1(0x802B_9280, state as u32);
        }
    }
    state
}

// 0x80AEA590 (92 bytes) is the second copy of that callback, installed by the
// four death records (vtable 0x80B61068). It is byte-identical to
// `fn_80aea530`, so it is deliberately not duplicated here; see the wave-104
// coverage doc.

/// Extra callback word of the `StateID_Ice` record.
///
/// # Original
/// - Ghidra: `FUN_80aea5f0` at `0x80AEA5F0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea5f0_FUN_80aea5f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80358004`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function; `register_puku_states`
/// stores its result as the `Ice` record's tenth word.
pub unsafe fn fn_80aea5f0() -> u32 {
    0x8035_8004
}

/// Extra callback word of the `StateID_EatOut` record.
///
/// # Original
/// - Ghidra: `FUN_80aea600` at `0x80AEA600` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea600_FUN_80aea600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80358104`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function.
pub unsafe fn fn_80aea600() -> u32 {
    0x8035_8104
}

/// Extra callback word of the `StateID_DieOther` record.
///
/// # Original
/// - Ghidra: `FUN_80aea610` at `0x80AEA610` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea610_FUN_80aea610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80357D74`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function.
pub unsafe fn fn_80aea610() -> u32 {
    0x8035_7D74
}

/// Extra callback word of the `StateID_DieFall` record.
///
/// # Original
/// - Ghidra: `FUN_80aea620` at `0x80AEA620` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea620_FUN_80aea620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant descriptor `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function.
pub unsafe fn fn_80aea620() -> u32 {
    0x8035_7BF4
}

/// Walks up to five `+0x30` child links while a vtable predicate returns zero.
///
/// The five probes are the compiler's unrolling: each step loads the child at
/// `+0x30`, calls its vtable slot `+0x0C`, and keeps the current node when the
/// predicate is non-zero. When all five fail the walker recurses on the next
/// child.
///
/// # Original
/// - Ghidra: `FUN_80aea710` at `0x80AEA710` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea710_FUN_80aea710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first node of the chain.
///
/// # Returns
/// The node whose child failed the predicate, or the recursive result.
///
/// # Side effects
/// Up to six virtual predicate calls per level.
///
/// # Safety
/// Every reachable child and its vtable must be valid.
///
/// # Confidence
/// medium - the five-step unrolling and the recursion are explicit; the
/// predicate's meaning is not named by the export.
pub unsafe fn fn_80aea710(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, child as u32) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(crate::platform::rel(0x80AE_A710u32), || fn_80aea710(current))
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The object's name comes from virtual slot `+0x20`; both names are cut at
/// their first `:` with `0x802E1C40` and compared with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80aea7f0` at `0x80AEA7F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea7f0_FUN_80aea7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object providing a name through virtual slot `+0x20`.
/// * `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string helpers.
///
/// # Safety
/// Both strings must be NUL-terminated; the object and its vtable must be
/// valid. The original adds one to the second search result even when it is
/// null; that oddity is preserved.
///
/// # Confidence
/// medium - the flow is explicit; the string helpers are identified by use.
pub unsafe fn fn_80aea7f0(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let second = call2(0x802E_1C40, own_name as u32, 0x3A) as usize;
    call2(0x802E_1AB4, (second + 1) as u32, rhs as u32) == 0
}

/// First 48-byte deleting-destructor forwarder of the Puku death records.
///
/// # Original
/// - Ghidra: `FUN_80aea8b0` at `0x80AEA8B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea8b0_FUN_80aea8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn fn_80aea8b0(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Second 48-byte deleting-destructor forwarder, identical to
/// [`fn_80aea8b0`].
///
/// # Original
/// - Ghidra: `FUN_80aea8e0` at `0x80AEA8E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea8e0_FUN_80aea8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AEA8B0`.
pub unsafe fn fn_80aea8e0(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}

// ---------------------------------------------------------------------------
// 85c. `daEnPuku_c` damage, effect and pursuit steps
// ---------------------------------------------------------------------------

/// `daEnPuku_c` 64-frame stage-effect timer.
///
/// Decrements `+0xE60`; when it reaches zero it is reloaded with `0x40` and the
/// stage effect at `0x80078470` is requested with the stage pointer
/// `0x80429DD0`, a kind that is `2` for mode `+0xE84 == 1` and `1` otherwise,
/// the two floats `+0x60C`/`+0x610` and a final `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae6560` at `0x80AE6560` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6560_FUN_80ae6560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance; timer at `+0xE60`.
///
/// # Side effects
/// Writes the timer and calls the stage-effect helper.
///
/// # Safety
/// The stage pointer at `0x80429DD0` must be live.
///
/// # Confidence
/// medium - the export truncates at the tail with `halt_baddata`; the missing
/// call was recovered from the instruction words at `0x80AE6584..0x80AE65B4`
/// (mode load, `0x40` reload, kind select, two `lfs`, stage pointer, `bl` to
/// `0x80078470`), whose callee is not named anywhere in the exports.
pub unsafe fn fn_80ae6560(actor: usize) {
    let timer = platform::read_u32(actor + 0xE60);
    if timer != 0 {
        platform::write_u32(actor + 0xE60, timer - 1);
    }
    if platform::read_u32(actor + 0xE60) != 0 {
        return;
    }

    platform::write_u32(actor + 0xE60, 0x40);
    let kind = if platform::read_u32(actor + 0xE84) == 1 {
        2
    } else {
        1
    };
    // unknown: 0x80078470 is a stage helper with no export row.
    let request = crate::platform::guest_fn!(0x8007_8470usize, fn(u32, u32, f64, f64, u32) -> u32);
    request(
        platform::read_u32(0x8042_9DD0),
        kind,
        read_f32(actor + 0x60C) as f64,
        read_f32(actor + 0x610) as f64,
        1,
    );
}

/// `daEnPuku_c` damage step: sound, hit record and the per-side speed.
///
/// The side comes from the sign of the contact's x speed `+0xE8`
/// (`clz(0.0 <= v) >> 5` in the C is exactly `v < 0`). The body then requests
/// the `0x17B` sound at the actor position, builds the `+0x414` hit record
/// through [`fn_80ae6880`] with the per-side speed from `0x80B30F18`, and
/// returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae6d70` at `0x80AE6D70` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6d70_FUN_80ae6d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance.
/// * `_unused` - the export's second word, never read.
/// * `contact` - attacker; `+0x4` is the player object pointer.
///
/// # Returns
/// `1` (the exported constant result).
///
/// # Side effects
/// Requests a sound, spawns the contact spark and fills `+0x414..+0x432`.
///
/// # Safety
/// `contact` and the player object must be live; the player table must be
/// initialised.
///
/// # Confidence
/// medium - every call and offset is literal; the `0x17B` id and the
/// `0x80B30F18` speed table are identified by their use, and the class byte is
/// the first byte of the contact's name.
pub unsafe fn fn_80ae6d70(actor: usize, _unused: u32, contact: usize) -> u32 {
    call1(0x8008_C380, (actor + 0x148) as u32);

    let other = platform::read_u32(contact + 4) as usize;
    // observed: clz(0.0 <= v) >> 5 selects 1 exactly when v < 0.
    let side = (read_f32(other + 0xE8) < read_f32(crate::platform::rel(0x80B3_0FD8))) as u32;

    call5(
        0x8006_6630,
        platform::read_u32(0x8042_9D40),
        (actor + 0xAC) as u32,
        side ^ 1,
        1,
        0,
    );

    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let name = call1(
        platform::read_u32(other_vtable + 0x6C) as usize,
        other as u32,
    ) as usize;
    let class_byte = platform::read_u8(name);
    call6_f64x2(
        0x800E_20A0,
        read_f32(0x8042_CC88) as f64,
        read_f32(0x8042_CC8C) as f64,
        platform::read_u32(0x8042_A050),
        actor as u32,
        1,
        // observed 0x80AE6E18 `extsb r6,r0` at this call only; the second use of
        // `class_byte` is zero-extended in the listing.
        class_byte as i8 as i32 as u32,
    );

    let mut effect = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, effect.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x17B,
        effect.as_mut_ptr() as u32,
        0,
    );

    fn_80ae6880(
        read_f32(crate::platform::rel(0x80B3_0F18) + side as usize * 4) as f64,
        read_f32(0x8042_C1BC) as f64,
        read_f32(0x8042_C1C0) as f64,
        read_f32(0x8042_C1B8) as f64,
        actor,
        class_byte,
        side as u8,
    );
    1
}

/// `daEnPuku_c` effect spawner: a fifteen-word block at the actor position.
///
/// The mode at `+0xE84` selects the y offset and the fourth word: mode 2 uses
/// `9.0`/`1.2` (`0x80B31080`/`0x80B31084`), mode 1 uses `15.6`/`1.8`
/// (`0x80B31088`/`0x80B3108C`), anything else `10.4`/`1.2`
/// (`0x80B31090`/`0x80B31084`). Only the non-2 modes clear the angle `+0x104`
/// and the pending word `+0xEA2`. The block is `[0, x, y, z, w, w, w, 0...]`
/// and is handed to the effect spawner `0x800B8700` and the scroll-callback
/// registrar `0x802DCA98` with callback `0x80A0B5A0` and lifetime `0x3C`.
///
/// # Original
/// - Ghidra: `FUN_80ae6f10` at `0x80AE6F10` (436 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae6f10_FUN_80ae6f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPuku_c` instance; block at `+0x484`.
///
/// # Returns
/// The word returned by `0x800B8700`.
///
/// # Side effects
/// Fills the stack block, spawns the effect and registers its callback.
///
/// # Safety
/// The effect system must be initialised.
///
/// # Confidence
/// medium - the three mode rows and every word are literal; the repeated
/// fourth word is copied three times by the original and its role is unknown.
pub unsafe fn fn_80ae6f10(actor: usize) -> u32 {
    let mode = platform::read_u32(actor + 0xE84);
    let x = read_f32(actor + 0xAC);
    let z = read_f32(actor + 0xB4);
    let (y, w) = if mode == 2 {
        (
            read_f32(actor + 0xB0) - read_f32(crate::platform::rel(0x80B3_1080)), // 9.0
            read_f32(crate::platform::rel(0x80B3_1084)),                          // 1.2
        )
    } else if mode == 1 {
        // observed: both non-2 rows clear the angle and the pending word.
        platform::write_u16(actor + 0x104, 0);
        platform::write_u16(actor + 0xEA2, 0);
        (
            read_f32(actor + 0xB0) - read_f32(crate::platform::rel(0x80B3_1088)), // 15.6
            read_f32(crate::platform::rel(0x80B3_108C)),                          // 1.8
        )
    } else {
        platform::write_u16(actor + 0x104, 0);
        platform::write_u16(actor + 0xEA2, 0);
        (
            read_f32(actor + 0xB0) - read_f32(crate::platform::rel(0x80B3_1090)), // 10.4
            read_f32(crate::platform::rel(0x80B3_1084)),                          // 1.2
        )
    };

    let zero = platform::read_u32(crate::platform::rel(0x80B3_0FD8));
    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[1] = x.to_bits();
    block[2] = y.to_bits();
    block[3] = z.to_bits();
    block[4] = w.to_bits();
    block[5] = w.to_bits();
    block[6] = w.to_bits();
    for word in block.iter_mut().skip(7) {
        *word = zero;
    }

    let result = call3(
        FN_800B8700,
        (actor + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        FN_802DCA98,
        block.as_mut_ptr() as u32,
        crate::platform::rel(0x80A0_B5A0),
        0x3C,
        1,
    );
    result
}

/// `daEnPuku_c` pursuit step: aim at the contact, set the speed and turn.
///
/// The contact's position is offset by the actor's `+0xD0..+0xD8` triple, the
/// direction is normalised, the yaw is blended at rate `0x200` only when the
/// side already matches, and the resulting direction scaled by `scale` is
/// stored in `+0xE8`/`+0xEC`. A side change sets the pending flag `+0xE9A`
/// instead of blending. The contact pointer is returned.
///
/// # Original
/// - Ghidra: `FUN_80ae7ca0` at `0x80AE7CA0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7ca0_FUN_80ae7ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `scale` - speed multiplier handed in as an `f64`.
/// * `actor` - `daEnPuku_c` instance.
///
/// # Returns
/// The contact object, or `0` when none is present.
///
/// # Side effects
/// Writes the side, `+0xE9A`, `+0xE8..+0xF0`, then calls `0x8006CD40`.
///
/// # Safety
/// The contact query and the actor vectors must be valid.
///
/// # Confidence
/// medium - the direction algebra and every call are literal; the
/// `+0xD0..+0xD8` triple is inferred to be the contact offset because it is
/// added to the contact position.
pub unsafe fn fn_80ae7ca0(scale: f64, actor: usize) -> usize {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let contact = call2(FN_80064740, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    if contact == 0 {
        return 0;
    }

    let offset_x = read_f32(actor + 0xD0);
    let offset_y = read_f32(actor + 0xD4);
    let offset_z = read_f32(actor + 0xD8);
    let target_x = read_f32(contact + 0xAC) + offset_x;
    let target_y = read_f32(contact + 0xB0) + offset_y;
    let target_z = read_f32(contact + 0xB4) + offset_z;

    let mut direction = crate::platform::GuestLocal::new( [
        (target_x - read_f32(actor + 0xAC)) + offset_x,
        (target_y - read_f32(actor + 0xB0)) + offset_y,
        read_f32(crate::platform::rel(0x80B3_0FD8)), // 0.0
    ]);

    let side = call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    if platform::read_u8(actor + 0x348) == side {
        platform::in_frame(crate::platform::rel(0x80AE_7810u32), || fn_80ae7810(actor, direction.as_mut_ptr() as usize, 0x200));
    } else {
        platform::write_u8(actor + 0x348, side);
        platform::write_u16(actor + 0xE9A, 1);
    }

    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    write_f32(actor + 0xE8, direction[0] * scale as f32);
    write_f32(actor + 0xEC, direction[1] * scale as f32);
    write_f32(actor + 0xF0, read_f32(crate::platform::rel(0x80B3_0FD8))); // 0.0
    call1(FN_8006CD40, actor as u32);
    contact
}

/// Reports whether the actor is farther than `radius` from its contact
/// position.
///
/// The position comes from `0x8006CED0`, the horizontal distance from the
/// double `sqrt` at `0x802BE470`.
///
/// # Original
/// - Ghidra: `FUN_80ae7e00` at `0x80AE7E00` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae7e00_FUN_80ae7e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `radius` - threshold distance, passed as an `f64`.
/// * `actor` - `daEnPuku_c` instance.
///
/// # Returns
/// `true` when `radius <= distance`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// medium - the arithmetic and comparison are literal; the `unaff_GQR0`
/// block only loads the two floats written by `0x8006CED0`, so it is omitted.
pub unsafe fn fn_80ae7e00(radius: f64, actor: usize, target: usize) -> bool {
    let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
    // observed: `addi r3,r1,16` with `r4` (the target) passed straight
    // through; the distance is from that centre to this actor's position.
    call2(FN_8006CED0, world.as_mut_ptr() as u32, target as u32);
    let dx = world[0] - read_f32(actor + 0xAC);
    let dy = world[1] - read_f32(actor + 0xB0);
    let distance = call1_f64_ret_f64(0x802B_E470, (dx * dx + dy * dy) as f64);
    radius <= distance
}

// ---------------------------------------------------------------------------
// 103a. The afterimage/history emitter (`0x80AEA590..0x80AEB3D0`)
// ---------------------------------------------------------------------------
//
// One actor keeps a trail of `0x9F`-class effects behind it. The shared slots,
// all `// inferred:` from their use in this block only:
//
// - `+0x3D0 + 4*i` - the sixteen effect handles, `+0x828` the next free slot;
// - `+0x814` - the sample count handed to the emitters;
// - `+0x818` - the number of live samples of the fan emitters;
// - `+0x81C` - the mirror flag (0 mirrors along `-x`, non-zero along `+x`);
// - `+0x820` - the vertical mode (0 halves the table offset, non-zero keeps it);
// - `+0x824` - selects the second effect-record variant (`0x10001000`);
// - `+0x38F` - the byte forwarded to the spawn as its sixth argument.
//
// `0x80B31158` holds the seventeen signed spacings `0, +-32, +-64, ... +-256`
// that the fan emitters walk.

/// Deleting destructor of the trail actor: releases the engine part and frees.
///
/// `0x8015F800(actor, 0)` always runs for a non-null actor; `0x802B9280` only
/// when the `delete this` flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80aea590` at `0x80AEA590` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea590_FUN_80aea590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer; may be null.
/// * `free` - non-zero to release the memory after the sub-objects.
///
/// # Returns
/// The `actor` pointer, as the C++ deleting-destructor ABI expects.
///
/// # Side effects
/// Calls the engine release helper and, when `free > 0`, the allocator free.
///
/// # Safety
/// A non-null `actor` must be a live instance of this class.
///
/// # Confidence
/// high - the guard, both calls and the returned pointer are literal.
pub unsafe fn fn_80aea590(actor: usize, free: u32) -> usize {
    if actor != 0 {
        call2(0x8015_F800, actor as u32, 0);
        if (free as i32) > 0 {
            call1(0x802B_9280, actor as u32);
        }
    }
    actor
}

/// `pukupuku` matrix refresh using the actor's `+0xE54` vertical scale.
///
/// # Original
/// - Ghidra: `FUN_80ae63d0` at `0x80AE63D0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae63d0_FUN_80ae63d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` position, `+0x100..+0x104` angles,
///   `+0xE54` scale, `+0x7C` scratch matrix, `+0x544` render holder and
///   `+0x464..+0x46C` the offset vector.
///
/// # Side effects
/// Applies yaw, a `(0, +scale, 0)` translate, pitch, a `(0, -scale, 0)`
/// translate and roll, copies the matrix into `+0x544`, publishes the offset,
/// then writes the translation column of a four-row read-back into
/// `+0x60C..+0x614`.
///
/// # Safety
/// The actor and its render holder must be live.
///
/// # Confidence
/// high - the translate/rotation order, both scale signs and the three
/// `+0x0C/+0x1C/+0x2C` read-back slots are literal in the export.
pub unsafe fn fn_80ae63d0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0xAC),
        platform::read_u32(this + 0xB0),
        platform::read_u32(this + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);
    call3(
        W131_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + 0x7C) as u32,
    );

    w130_rotate(this + 0x7C, W131_FN_8016EDD0, angles[1]);

    let scale = read_f32(this + 0xE54);
    let mut scale_up = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        read_f32(crate::platform::rel(W131_DAT_80B30FD8)) as f64,
        scale as f64,
        read_f32(crate::platform::rel(W131_DAT_80B30FD8)) as f64,
        scale_up.as_mut_ptr() as u32,
    );
    call3(
        W131_FN_801C0540,
        (this + 0x7C) as u32,
        scale_up.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    w130_rotate(this + 0x7C, W131_FN_8016ECB0, angles[0]);

    let mut scale_down = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        read_f32(crate::platform::rel(W131_DAT_80B30FD8)) as f64,
        -scale as f64,
        read_f32(crate::platform::rel(W131_DAT_80B30FD8)) as f64,
        scale_down.as_mut_ptr() as u32,
    );
    call3(
        W131_FN_801C0540,
        (this + 0x7C) as u32,
        scale_down.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    w130_rotate(this + 0x7C, W131_FN_8016EEF0, angles[2]);

    call2(W131_FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);

    let mut offset = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0x464),
        platform::read_u32(this + 0x468),
        platform::read_u32(this + 0x46C),
    ]);
    call2(
        W131_FN_8016A150,
        (this + 0x544) as u32,
        offset.as_mut_ptr() as u32,
    );
    call2(W131_FN_8016A1A0, (this + 0x544) as u32, 0);
    call3(W131_FN_8016A0F0, (this + 0x544) as u32, 2, 1);

    // 0x80AE6520: the read-back lands at r1+0x98; words 3, 7 and 11 are the
    // three translation rows.
    let mut rows = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        W131_FN_80168180,
        (this + 0x544) as u32,
        3,
        rows.as_mut_ptr() as u32,
    );
    platform::write_u32(this + 0x60C, rows[3]);
    platform::write_u32(this + 0x610, rows[7]);
    platform::write_u32(this + 0x614, rows[11]);
}

// --- 131b.4 `0x80AE69E0` pair-contact record builder, template B ------------

/// Fills one contact record from a partner actor and a two-float source point.
///
/// The side byte is [`fn_80a81150`]'s sibling test: `0x80064A30` over
/// `actors.x + +0xD0`. The record is written from the `0x80B30F18` per-side
/// word, the three `0x8042C1B8..C0` geometry constants, the two `0x80B31048`
/// template words and the `0x8009F630` slot. `+0x431` receives the partner's
/// `+0x6C` accessor byte.
///
/// # Original
/// - Ghidra: `FUN_80ae69e0` at `0x80AE69E0` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae69e0_FUN_80ae69e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the record owner; `+0x414..+0x432` is the record.
/// - `point_src`: source of the `+0x90`/`+0x94` position pair.
/// - `pair`: record whose `+4` is the partner actor.
///
/// # Side effects
/// Copies the position into the owner through `0x800954D0`, applies the side
/// animation code and writes the nine record words.
///
/// # Safety
/// The partner actor, its vtable and `point_src` must be live.
///
/// # Confidence
/// high - every offset, both template blocks and the slot call are literal; the
/// side byte is not bounds-checked in the original either.
pub unsafe fn fn_80ae69e0(this: usize, point_src: usize, pair: usize) {
    let partner = platform::read_u32(pair + 4) as usize;
    let side = call2_f64_f64(
        0x8006_4A30,
        (read_f32(this + 0xAC) + read_f32(this + 0xD0)) as f64,
        (read_f32(partner + 0xAC) + read_f32(partner + 0xD0)) as f64,
    ) as u8;

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, platform::read_u32(point_src + 0x90));
    platform::write_u32(base + 4, platform::read_u32(point_src + 0x94));
    platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(0x80B3_1058)));
    call2(0x8009_54D0, this as u32, base as u32);

    let partner_vtable = platform::read_u32(partner + 0x60) as usize;
    let code = call1(
        platform::read_u32(partner_vtable + 0x3E8) as usize,
        partner as u32,
    );
    call3(0x8006_5B80, partner as u32, code as i8 as u32, 0);

    let slot = call1(0x8009_F630, partner as u32);

    platform::write_u8(this + 0x432, 1);
    platform::write_u32(
        this + 0x414,
        platform::read_u32(crate::platform::rel(0x80B3_0F18) + side as usize * 4),
    );
    platform::write_u32(this + 0x418, platform::read_u32(0x8042_C1BC));
    platform::write_u32(this + 0x41C, platform::read_u32(0x8042_C1C0));
    platform::write_u32(this + 0x420, platform::read_u32(0x8042_C1B8));
    platform::write_u32(this + 0x424, platform::read_u32(crate::platform::rel(0x80B3_1048)));
    platform::write_u32(this + 0x428, slot);
    platform::write_u32(this + 0x42C, platform::read_u32(crate::platform::rel(0x80B3_1050)));
    platform::write_u8(this + 0x430, side);

    let partner_vtable = platform::read_u32(partner + 0x60) as usize;
    let class = call1(
        platform::read_u32(partner_vtable + 0x6C) as usize,
        partner as u32,
    ) as usize;
    platform::write_u8(this + 0x431, platform::read_u8(class));
}
