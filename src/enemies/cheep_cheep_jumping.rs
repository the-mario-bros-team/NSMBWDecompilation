//! `daEnJumpPuku_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame wrapper that runs the base update and re-enters the `Swim` arm.
///
/// [`FN_8006CDE0`] and [`FN_800955F0`] run first, then [`fn_80a98ea0`] is
/// called with `mode 0`.
///
/// # Original
/// - Ghidra: `FUN_80a990f0` at `0x80A990F0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a990f0_FUN_80a990f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - pukupuku object.
///
/// # Side effects
/// Two base updates and one state-entry attempt.
///
/// # Safety
/// Every callee must be valid for `actor`.
///
/// # Confidence
/// high - the two calls and the `mode 0` argument are explicit.
pub unsafe fn fn_80a990f0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    fn_80a98ea0(actor, 0);
}

/// `Swim` step: clamps the fall, turns toward zero, ages the state timer.
///
/// The gravity `+0xEC` rises by `0.125` and is capped at `0.25`. When the
/// actor is at or below `12.0` above the ground, `+0xEC` becomes `0.0` and
/// `+0xB0` is snapped to `ground - 12.0`. If `|+0xE8| > 0.375`, the facing
/// `+0x100` is turned by `0x801611C0(-+0xEC, +0xE8 * side)` and written
/// through `0x8015F2E0(..., 0x40, 0x800)`. `+0x5FE` is set to `1`; the
/// `+0x5F8` timer is decremented and, at zero, state `0x80B74308`
/// (`JumpWait`) is entered. The `+0x544` holder is updated last.
///
/// # Original
/// - Ghidra: `FUN_80a991f0` at `0x80A991F0` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a991f0_FUN_80a991f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - pukupuku object in its `Swim` state.
///
/// # Side effects
/// Writes `+0xEC`, `+0xB0`, `+0x100`, `+0x5FE`, `+0x5F8`; may enter a state.
///
/// # Safety
/// The grid object, the angle helper and the holder must be valid.
///
/// # Confidence
/// high - both height arms, the turn condition and the timer branch are
/// explicit; the `2^52` idiom is modelled as the signed side value.
pub unsafe fn fn_80a991f0(actor: usize) {
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);

    let grid = platform::read_u32(DAT_80429DD0) as usize;
    let ground = read_f32(grid + 0x8FEC4);
    let mut terminal = read_f32(crate::platform::rel(DAT_80B2EF6C));
    if ground <= read_f32(crate::platform::rel(DAT_80B2EF40)) + read_f32(actor + 0xB0) {
        terminal = ground - read_f32(crate::platform::rel(DAT_80B2EF40));
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(DAT_80B2EEB4)));
        write_f32(actor + 0xB0, terminal);
    } else {
        let speed = read_f32(actor + 0xEC) + read_f32(crate::platform::rel(DAT_80B2EF68));
        write_f32(actor + 0xEC, speed);
        if terminal < speed {
            write_f32(actor + 0xEC, terminal);
        }
    }

    if read_f32(actor + 0xE8).abs() > read_f32(crate::platform::rel(DAT_80B2EF70)) {
        let side = platform::read_u8(actor + 0x348) as usize;
        // observed: the 2^52 idiom computes the signed table value -1 or +1.
        let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
        let mut out = crate::platform::GuestLocal::new( [0i16; 1]);
        out[0] = call2_f64_f64(
            FN_801611C0,
            -(read_f32(actor + 0xEC) as f64),
            (read_f32(actor + 0xE8) * sign) as f64,
        ) as u16 as i16;
        call4(
            FN_8015F2E0,
            out.as_mut_ptr() as u32,
            out[0] as i32 as u32,
            0x40,
            0x800,
        );
        platform::write_u16(actor + 0x100, out[0] as u16);
    }

    platform::write_u16(actor + 0x5FE, 1);
    if platform::read_i32(actor + 0x5F8) != 0 {
        platform::write_i32(actor + 0x5F8, platform::read_i32(actor + 0x5F8) - 1);
    }
    if platform::read_i32(actor + 0x5F8) == 0 {
        switch_state(actor, crate::platform::rel(STATE_80B74308));
    }

    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
}

/// Jump step: re-enters `Swim` on the ground and turns the facing.
///
/// [`fn_80a98ea0(actor, 1)`] is tried first. When it reports `0`, the pitch
/// `+0x118` is replaced by `4.875` if it equals `+0xEC`, and the facing is
/// turned by `0x801611C0(-+0xEC, +0xE8 * side)` through `0x8015F2E0` with the
/// `0x10`/`0x1000` mask. The `+0x544` holder is updated last.
///
/// # Original
/// - Ghidra: `FUN_80a99460` at `0x80A99460` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a99460_FUN_80a99460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - pukupuku object.
///
/// # Side effects
/// Writes `+0x118`, `+0x100`; may enter `JumpRear` through [`fn_80a98ea0`].
///
/// # Safety
/// The holder and the grid object must be valid.
///
/// # Confidence
/// high - the state test, the pitch equality and both angle calls are explicit.
pub unsafe fn fn_80a99460(actor: usize) {
    call1(FN_8006CE70, actor as u32);
    call1(FN_800955F0, actor as u32);

    if fn_80a98ea0(actor, 1) == 0 {
        if read_f32(actor + 0xEC) == read_f32(actor + 0x118) {
            write_f32(actor + 0x118, read_f32(crate::platform::rel(DAT_80B2EF84)));
        }

        let side = platform::read_u8(actor + 0x348) as usize;
        // observed: the 2^52 idiom computes the signed table value -1 or +1.
        let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
        let mut out = crate::platform::GuestLocal::new( [0i16; 1]);
        out[0] = call2_f64_f64(
            FN_801611C0,
            -(read_f32(actor + 0xEC) as f64),
            (read_f32(actor + 0xE8) * sign) as f64,
        ) as u16 as i16;
        call4(
            FN_8015F2E0,
            out.as_mut_ptr() as u32,
            out[0] as i32 as u32,
            0x10,
            0x1000,
        );
        platform::write_u16(actor + 0x100, out[0] as u16);

        let holder_vtable = platform::read_u32(actor + 0x544) as usize;
        call1(
            platform::read_u32(holder_vtable + 0x1C) as usize,
            (actor + 0x544) as u32,
        );
    }
}

/// Jump-wait step: turns the body and arms the jump countdown.
///
/// The angle helper is called with the constant `7.0` and
/// `+0xE8 * side`, and `0x8015F2E0` writes the result with the `0xC`/`0x5000`
/// mask. The `+0x5F8` timer is decremented; at zero state `0x80B74388`
/// (`Jump`) is entered.
///
/// # Original
/// - Ghidra: `FUN_80a99580` at `0x80A99580` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a99580_FUN_80a99580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - pukupuku object.
///
/// # Side effects
/// Writes `+0x100`, `+0x5F8`; may enter `Jump`.
///
/// # Safety
/// The angle helper and the class vtable must be valid.
///
/// # Confidence
/// high - the constant `7.0`, the mask and the timer branch are explicit.
pub unsafe fn fn_80a99580(actor: usize) {
    call1(FN_8006CD40, actor as u32);

    let side = platform::read_u8(actor + 0x348) as usize;
    // observed: the 2^52 idiom computes the signed table value -1 or +1.
    let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
    let angle = call2_f64_f64(
        FN_801611C0,
        read_f32(crate::platform::rel(DAT_80B2EF8C)) as f64,
        (read_f32(actor + 0xE8) * sign) as f64,
    ) as u16 as i16;

    let mut out = crate::platform::GuestLocal::new( [read_i16(actor + 0x100)]);
    call4(
        FN_8015F2E0,
        out.as_mut_ptr() as u32,
        angle as i32 as u32,
        0xC,
        0x5000,
    );
    platform::write_u16(actor + 0x100, out[0] as u16);

    if platform::read_i32(actor + 0x5F8) != 0 {
        platform::write_i32(actor + 0x5F8, platform::read_i32(actor + 0x5F8) - 1);
    }
    if platform::read_i32(actor + 0x5F8) == 0 {
        switch_state(actor, crate::platform::rel(STATE_80B74388));
    }
}

/// Jump-rear step: turns the body, probes the ground and plays a sound.
///
/// The facing is updated exactly as in [`fn_80a99460`], but with mask
/// `0xC`/`0x5000`. When `+0xEC >= 0.0`, the actor is at most `12.0` above the
/// ground and `+0x601` is clear, the position vector `(+0xAC, ground, +0xB4)`
/// is built and sound `0x1DB` is played once, arming `+0x601`. A negative
/// `+0xEC` re-enters the `Swim` arm through [`fn_80a98ea0(actor, 0)`]. The
/// `+0x544` holder is updated last.
///
/// # Original
/// - Ghidra: `FUN_80a996d0` at `0x80A996D0` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a996d0_FUN_80a996d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - pukupuku object.
///
/// # Side effects
/// Writes `+0x100`, `+0x601`; may enter `Swim` and play sound `0x1DB`.
///
/// # Safety
/// The grid, sound manager and holder must be valid.
///
/// # Confidence
/// high - all three arms and the one-shot sound latch are explicit.
pub unsafe fn fn_80a996d0(actor: usize) {
    call1(FN_8006CD40, actor as u32);
    call1(FN_8006CE70, actor as u32);

    let side = platform::read_u8(actor + 0x348) as usize;
    // observed: the 2^52 idiom computes the signed table value -1 or +1.
    let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
    let angle = call2_f64_f64(
        FN_801611C0,
        -(read_f32(actor + 0xEC) as f64),
        (read_f32(actor + 0xE8) * sign) as f64,
    ) as u16 as i16;

    let mut out = crate::platform::GuestLocal::new( [read_i16(actor + 0x100)]);
    call4(
        FN_8015F2E0,
        out.as_mut_ptr() as u32,
        angle as i32 as u32,
        0xC,
        0x5000,
    );
    platform::write_u16(actor + 0x100, out[0] as u16);

    let grid = platform::read_u32(DAT_80429DD0) as usize;
    let ground = read_f32(grid + 0x8FEC4);
    if read_f32(crate::platform::rel(DAT_80B2EEB4)) <= read_f32(actor + 0xEC) {
        if ground <= read_f32(crate::platform::rel(DAT_80B2EF40)) + read_f32(actor + 0xB0)
            && platform::read_u8(actor + 0x601) == 0
        {
            let sound = platform::read_u32(DAT_80429D5C);
            let input = crate::platform::GuestLocal::new( [
                platform::read_u32(actor + 0xAC),
                platform::read_u32(grid + 0x8FEC4),
                platform::read_u32(actor + 0xB4),
            ]);
            let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(
                FN_8006A4B0,
                point.as_mut_ptr() as u32,
                input.as_ptr() as u32,
            );
            call4(FN_80197F00, sound, 0x1DB, point.as_ptr() as u32, 0);
            platform::write_u8(actor + 0x601, 1);
        }
    } else {
        fn_80a98ea0(actor, 0);
    }

    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
}

/// Move entry: copies the class byte and seeds the per-side speeds.
///
/// The object stored at `+0x368` is resolved through `0x80162D00`; its vtable
/// `+0x6C` returns a byte pointer whose first byte is copied to `+0x38D`.
/// When the actor is at most `12.0` above the ground, `+0xE8` is set to
/// `side_speed[+0x348] + child[+0xE8]` with the `2.5` cap and `+0xEC = 1.0`;
/// otherwise the airborne branch adds the `0.5` pair and `+0xEC = 0.0`. Both
/// branches write `+0xF0 = 0.0` and clamp the result to the pair's magnitude.
/// The last block copies the per-side bound `0x8042C1A4` to `+0x102`, writes
/// `+0x460 = 5`, clears `+0x462`, sets the `+0x5F4` timer to `0x3C`, and
/// writes `+0xF8 = -4.0` and `+0x114 = -0.1875`.
///
/// # Original
/// - Ghidra: `FUN_80a99a10` at `0x80A99A10` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a99a10_FUN_80a99a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - pukupuku object entering its move state.
///
/// # Side effects
/// Writes `+0x38D`, `+0xE8..+0xF0`, `+0x102`, `+0x114`, `+0x460`/`+0x462`,
/// `+0x5F4`; reads the child object and one virtual accessor.
///
/// # Safety
/// The child id at `+0x368` must resolve and its vtable `+0x6C` must be valid.
///
/// # Confidence
/// medium - every branch and store is explicit, but the accessor call prints
/// no argument and the child's receiver is inferred from the method shape.
pub unsafe fn fn_80a99a10(actor: usize) {
    let child = call1(FN_80162D00, platform::read_u32(actor + 0x368)) as usize;
    let child_vtable = platform::read_u32(child + 0x60) as usize;
    // inferred: the accessor is a method of `child`; Ghidra prints no argument.
    let name = call1(platform::read_u32(child_vtable + 0x6C) as usize, child as u32) as usize;
    platform::write_u8(actor + 0x38D, platform::read_u8(name));

    let side = platform::read_u8(actor + 0x348) as usize;
    let grid = platform::read_u32(DAT_80429DD0) as usize;
    let ground = read_f32(grid + 0x8FEC4);
    if ground <= read_f32(crate::platform::rel(DAT_80B2EF40)) + read_f32(actor + 0xB0) {
        let base = read_f32(crate::platform::rel(DAT_80B2EFA8) + side * 4);
        let speed = base + read_f32(child + 0xE8);
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2EEB0)));
        platform::write_u32(actor + 0xF0, platform::read_u32(crate::platform::rel(DAT_80B2EEB4)));
        write_f32(actor + 0xE8, speed);
        if speed.abs() < read_f32(crate::platform::rel(DAT_80B2EFA8)) {
            write_f32(actor + 0xE8, base);
        }
    } else {
        let base = read_f32(crate::platform::rel(DAT_80B2EFB0) + side * 4);
        let child_speed = read_f32(child + 0xE8);
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2EEB4)));
        platform::write_u32(actor + 0xF0, platform::read_u32(crate::platform::rel(DAT_80B2EEB4)));
        write_f32(actor + 0xE8, base + child_speed);
        if (base + child_speed).abs() < read_f32(crate::platform::rel(DAT_80B2EFB0)) {
            write_f32(actor + 0xE8, base);
        }
    }

    platform::write_u16(actor + 0x102, platform::read_u16(DAT_8042C1A4 + side * 2));
    platform::write_u16(actor + 0x460, 5);
    platform::write_u8(actor + 0x462, 0);
    platform::write_u32(actor + 0x5F4, 0x3C);
    platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(DAT_80B2EF4C)));
    platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(DAT_80B2EF54)));
}

// --- 130c.3 `0x80A99360` side-dependent hurt scale --------------------------

/// Recomputes the `+0xE8`/`+0xF4` scale pair from the actor's height.
///
/// The body stores `-0.375` at `+0x114`, reads the height above ground through
/// [`fn_80a98dc0`], and picks `0.5` or `1.0` from the `+0x5FE` variant and the
/// `1.5`/`2.5` height thresholds. The result is multiplied by the signed
/// per-side byte at `0x8042C1A0 + side` and written to both `+0xE8` and
/// `+0xF4`; `+0x118` is set to `-2.0`.
///
/// # Original
/// - Ghidra: `FUN_80a99360` at `0x80A99360` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a99360_FUN_80a99360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5FE` s16 variant, `+0x348` side byte.
///
/// # Side effects
/// Writes `+0x114`, `+0x118`, `+0xE8` and `+0xF4`.
///
/// # Safety
/// The `0x80429E00`/`0x80429DD0` globals used by [`fn_80a98dc0`] must be live.
///
/// # Confidence
/// medium - every constant and store is literal; the role of the `+0x114`/
/// `+0x118` words is `// inferred:` from the neighbouring hurt-scale bodies.
pub unsafe fn fn_80a99360(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_EF74))));

    let height = fn_80a98dc0() as f32;
    let mut scale = read_f32(crate::platform::rel(0x80B2_EF18));
    if crate::game::layouts::DaEnJumpPuku::at(this as usize).unk_5fe() == 1 {
        if height.abs() < read_f32(crate::platform::rel(0x80B2_EF78)) {
            scale = read_f32(crate::platform::rel(0x80B2_EEB0));
        }
    } else if height.abs() < read_f32(crate::platform::rel(0x80B2_EF7C)) {
        scale = read_f32(crate::platform::rel(0x80B2_EEB0));
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    // inferred: per-side signed brightness/tint byte indexed by the side.
    let tint = platform::read_u8(0x8042_C1A0 + side) as i8 as f32;
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_EF80))));

    let value = scale * tint;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(value);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(value);
}
