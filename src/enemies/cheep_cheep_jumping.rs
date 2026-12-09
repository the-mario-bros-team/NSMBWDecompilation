//! `daEnJumpPuku_c`: 26 functions.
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
    platform::in_frame(crate::platform::rel(0x80A9_8EA0u32), || fn_80a98ea0(actor, 0));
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
    if ground <= read_f32(crate::platform::rel(DAT_80B2EF40)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y() {
        terminal = ground - read_f32(crate::platform::rel(DAT_80B2EF40));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2EEB4)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(terminal);
    } else {
        let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(crate::platform::rel(DAT_80B2EF68));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
        if terminal < speed {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(terminal);
        }
    }

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() > read_f32(crate::platform::rel(DAT_80B2EF70)) {
        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        // observed: the 2^52 idiom computes the signed table value -1 or +1.
        let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
        let mut out = crate::platform::GuestLocal::new( [0i16; 1]);
        out[0] = call2_f64_f64(
            FN_801611C0,
            -(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() as f64),
            (crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * sign) as f64,
        ) as u16 as i16;
        call4(
            FN_8015F2E0,
            out.as_mut_ptr() as u32,
            out[0] as i32 as u32,
            0x40,
            0x800,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((out[0] as u16) as i16);
    }

    crate::game::layouts::DaEnJumpPuku::at(actor as usize).set_unk_5fe((1) as i16);
    if crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_5f8() != 0 {
        crate::game::layouts::DaEnJumpPuku::at(actor as usize).set_unk_5f8(crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_5f8() - 1);
    }
    if crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_5f8() == 0 {
        switch_state(actor, crate::platform::rel(STATE_80B74308));
    }

    let holder_vtable = crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_544() as usize;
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

    if platform::in_frame(crate::platform::rel(0x80A9_8EA0u32), || fn_80a98ea0(actor, 1)) == 0 {
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() == crate::game::layouts::DBaseActor::at(actor as usize).fall_speed_limit() {
            crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(read_f32(crate::platform::rel(DAT_80B2EF84)));
        }

        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        // observed: the 2^52 idiom computes the signed table value -1 or +1.
        let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
        let mut out = crate::platform::GuestLocal::new( [0i16; 1]);
        out[0] = call2_f64_f64(
            FN_801611C0,
            -(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() as f64),
            (crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * sign) as f64,
        ) as u16 as i16;
        call4(
            FN_8015F2E0,
            out.as_mut_ptr() as u32,
            out[0] as i32 as u32,
            0x10,
            0x1000,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((out[0] as u16) as i16);

        let holder_vtable = crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_544() as usize;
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

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    // observed: the 2^52 idiom computes the signed table value -1 or +1.
    let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
    let angle = call2_f64_f64(
        FN_801611C0,
        read_f32(crate::platform::rel(DAT_80B2EF8C)) as f64,
        (crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * sign) as f64,
    ) as u16 as i16;

    let mut out = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(actor as usize).angle().x()]);
    call4(
        FN_8015F2E0,
        out.as_mut_ptr() as u32,
        angle as i32 as u32,
        0xC,
        0x5000,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((out[0] as u16) as i16);

    if crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_5f8() != 0 {
        crate::game::layouts::DaEnJumpPuku::at(actor as usize).set_unk_5f8(crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_5f8() - 1);
    }
    if crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_5f8() == 0 {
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

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    // observed: the 2^52 idiom computes the signed table value -1 or +1.
    let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as f32;
    let angle = call2_f64_f64(
        FN_801611C0,
        -(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() as f64),
        (crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * sign) as f64,
    ) as u16 as i16;

    let mut out = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(actor as usize).angle().x()]);
    call4(
        FN_8015F2E0,
        out.as_mut_ptr() as u32,
        angle as i32 as u32,
        0xC,
        0x5000,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((out[0] as u16) as i16);

    let grid = platform::read_u32(DAT_80429DD0) as usize;
    let ground = read_f32(grid + 0x8FEC4);
    if read_f32(crate::platform::rel(DAT_80B2EEB4)) <= crate::game::layouts::DBaseActor::at(actor as usize).speed().y() {
        if ground <= read_f32(crate::platform::rel(DAT_80B2EF40)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y()
            && crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_601() == 0
        {
            let sound = platform::read_u32(DAT_80429D5C);
            let input = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
                platform::read_u32(grid + 0x8FEC4),
                crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits(),
            ]);
            let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(
                FN_8006A4B0,
                point.as_mut_ptr() as u32,
                input.as_ptr() as u32,
            );
            call4(FN_80197F00, sound, 0x1DB, point.as_ptr() as u32, 0);
            crate::game::layouts::DaEnJumpPuku::at(actor as usize).set_unk_601(1);
        }
    } else {
        platform::in_frame(crate::platform::rel(0x80A9_8EA0u32), || fn_80a98ea0(actor, 0));
    }

    let holder_vtable = crate::game::layouts::DaEnJumpPuku::at(actor as usize).unk_544() as usize;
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
    let child = call1(FN_80162D00, crate::game::layouts::DActor::at(actor as usize).unk_368()) as usize;
    let child_vtable = platform::read_u32(child + 0x60) as usize;
    // inferred: the accessor is a method of `child`; Ghidra prints no argument.
    let name = call1(platform::read_u32(child_vtable + 0x6C) as usize, child as u32) as usize;
    crate::game::layouts::DActor::at(actor as usize).set_owner_player((platform::read_u8(name)) as i8);

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let grid = platform::read_u32(DAT_80429DD0) as usize;
    let ground = read_f32(grid + 0x8FEC4);
    if ground <= read_f32(crate::platform::rel(DAT_80B2EF40)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y() {
        let base = read_f32(crate::platform::rel(DAT_80B2EFA8) + side * 4);
        let speed = base + read_f32(child + 0xE8);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EEB0))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EEB4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
        if speed.abs() < read_f32(crate::platform::rel(DAT_80B2EFA8)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(base);
        }
    } else {
        let base = read_f32(crate::platform::rel(DAT_80B2EFB0) + side * 4);
        let child_speed = read_f32(child + 0xE8);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EEB4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EEB4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(base + child_speed);
        if (base + child_speed).abs() < read_f32(crate::platform::rel(DAT_80B2EFB0)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(base);
        }
    }

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(DAT_8042C1A4 + side * 2)) as i16);
    platform::write_u16(actor + 0x460, 5);
    platform::write_u8(actor + 0x462, 0);
    crate::game::layouts::DaEnJumpPuku::at(actor as usize).set_unk_5f4(0x3C);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EF4C))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EF54))));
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


/// Registers the eight `daEnJumpPuku_c` states.
///
/// States in link order: `Swim`, `JumpWait`, `JumpRear`, `Jump`, `HitSpinD`
/// (hit-spin damage), `DieOther`, `HitSpin`, `EatOut`. The last three use
/// death vtable `0x80B51BE8` and callback `0x80A9A490`; each carries an extra
/// callback word.
///
/// # Original
/// - Ghidra: `FUN_80a99dc0` at `0x80A99DC0` (1,636 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a99dc0_FUN_80a99dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates eight `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - eight distinct `daEnJumpPuku_c::StateID_*` strings.
pub unsafe fn register_jump_puku_states() {
    register_state(
        crate::platform::rel(0x80B7_42B8),
        crate::platform::rel(0x80B7_42C8),
        crate::platform::rel(0x80B5_1AD8), // s__daEnJumpPuku_c__StateID_Swim_ + 1
        crate::platform::rel(0x80B5_1C1C),
        crate::platform::rel(0x80B5_19B8),
        crate::platform::rel(0x80A9_A430),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_42F8),
        crate::platform::rel(0x80B7_4308),
        crate::platform::rel(0x80B5_1AF8), // StateID_JumpWait
        crate::platform::rel(0x80B5_1C1C),
        crate::platform::rel(0x80B5_19DC),
        crate::platform::rel(0x80A9_A430),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4338),
        crate::platform::rel(0x80B7_4348),
        crate::platform::rel(0x80B5_1B1C), // StateID_JumpRear
        crate::platform::rel(0x80B5_1C1C),
        crate::platform::rel(0x80B5_1A00),
        crate::platform::rel(0x80A9_A430),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4378),
        crate::platform::rel(0x80B7_4388),
        crate::platform::rel(0x80B5_1B40), // StateID_Jump
        crate::platform::rel(0x80B5_1C1C),
        crate::platform::rel(0x80B5_1A24),
        crate::platform::rel(0x80A9_A430),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_43B8),
        crate::platform::rel(0x80B7_43C8),
        crate::platform::rel(0x80B5_1B60), // StateID_HitSpinD
        crate::platform::rel(0x80B5_1C1C),
        crate::platform::rel(0x80B5_1A48),
        crate::platform::rel(0x80A9_A430),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_43F8),
        crate::platform::rel(0x80B7_4404),
        crate::platform::rel(0x80B5_1B84), // StateID_DieOther
        crate::platform::rel(0x80B5_1BE8),
        crate::platform::rel(0x80B5_1A6C),
        crate::platform::rel(0x80A9_A490),
        Some(call0_ret_u32(crate::platform::rel(0x80A9_A510))),
    );
    register_state(
        crate::platform::rel(0x80B7_4438),
        crate::platform::rel(0x80B7_4444),
        crate::platform::rel(0x80B5_1BA8), // StateID_HitSpin
        crate::platform::rel(0x80B5_1BE8),
        crate::platform::rel(0x80B5_1A90),
        crate::platform::rel(0x80A9_A490),
        Some(call0_ret_u32(crate::platform::rel(0x80A9_A500))),
    );
    register_state(
        crate::platform::rel(0x80B7_4478),
        crate::platform::rel(0x80B7_4484),
        crate::platform::rel(0x80B5_1BC8), // StateID_EatOut
        crate::platform::rel(0x80B5_1BE8),
        crate::platform::rel(0x80B5_1AB4),
        crate::platform::rel(0x80A9_A490),
        Some(call0_ret_u32(crate::platform::rel(0x80A9_A4F0))),
    );
}

/// Allocates and constructs the `0x608`-byte `pukupuku` model actor.
///
/// The class vtable [`VT_80B51720`] goes to `+0x60`. The embedded holders are
/// built in order: the `0x80069020` sub-object at `+0x524`, a zeroed resource
/// handle at `+0x540`, the `0x80169CD0` holder at `+0x544`, the
/// `0x80168D10` animation holder at `+0x584` (vtable [`DAT_80B330E0`]), the
/// `+0x5C0` pair (vtable `0x803295D8`, then `0x80329548` after
/// `0x8016A5E0` initialises `+0x5CC`) and a zeroed word at `+0x5E8`.
///
/// # Original
/// - Ghidra: `FUN_80a98250` at `0x80A98250` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98250_FUN_80a98250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x608` bytes and writes every holder/vtable listed above.
///
/// # Safety
/// The allocator and every constructor must be callable and the returned
/// storage writable.
///
/// # Confidence
/// high - the allocation, all six vtable stores and every constructor call are
/// explicit.
pub unsafe fn fn_80a98250() -> usize {
    let object = call1(FN_801628C0, 0x608) as usize;
    if object != 0 {
        // inferred: the base constructor takes the receiver in r3; Ghidra
        // prints it without arguments, like every other constructor here.
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(VT_80B51720) as u32);
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(FN_80169CD0, (object + 0x544) as u32);
        call1(FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(DAT_80B330E0) as u32);
        platform::write_u32(object + 0x5BC, 0);
        platform::write_u32(object + 0x5C0, 0x8032_95D8);
        platform::write_u32(object + 0x5C4, 0);
        platform::write_u32(object + 0x5C8, 0);
        call1(FN_8016A5E0, (object + 0x5CC) as u32);
        platform::write_u32(object + 0x5C0, 0x8032_9548);
        platform::write_u32(object + 0x5E8, 0);
    }
    object
}

/// Disposes one `pukupuku` actor.
///
/// The sub-object at `+0x394` receives its virtual `+0x10` slot, then
/// `0x80064F50(actor, 0)` hides/retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a98420` at `0x80A98420` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98420_FUN_80a98420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object whose `+0x394` sub-object is released.
///
/// # Returns
/// `1`, the dispose-callback convention of this REL.
///
/// # Side effects
/// Runs the virtual destructor and the mode setter.
///
/// # Safety
/// The vtable at `+0x394` and [`FN_80064F50`] must be valid.
///
/// # Confidence
/// high - the single virtual call, the mode write and the return value are
/// explicit.
pub unsafe fn fn_80a98420(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + 0x394) as usize;
    call1(
        platform::read_u32(vtable + 0x10) as usize,
        (actor + 0x394) as u32,
    );
    call2(FN_80064F50, actor as u32, 0);
    1
}

/// Fills the actor's hit record from the side and the attacker class.
///
/// The first word is the per-side entry of the `0x8042C1B0` word table. The
/// next six words are the constant block `0x80B2EEC4..0x80B2EED8`
/// (`3.0, -4.0, -0.1875, 0.0, 0xFFFFFFFF, 0xFFFFFFFF`). The side byte is
/// copied to `+0x430`, the first byte of the attacker's vtable `+0x6C` name to
/// `+0x431`, and `+0x432` is armed.
///
/// # Original
/// - Ghidra: `FUN_80a98780` at `0x80A98780` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98780_FUN_80a98780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - hit-record owner; reads its side byte at `+0x348`.
/// * `other` - attacker/class object whose vtable `+0x6C` returns a byte
///   pointer.
///
/// # Side effects
/// Writes `+0x414..+0x432` and calls one virtual accessor.
///
/// # Safety
/// `other` must have a live class vtable and an 11-word writable record.
///
/// # Confidence
/// high - the seven stores, the side index and the vtable call are explicit.
pub unsafe fn fn_80a98780(actor: usize, other: usize) {
    let side = platform::read_u8(actor + 0x348);
    let first = platform::read_u32(DAT_8042C1B0 + side as usize * 4);
    let class_vtable = platform::read_u32(other + 0x60) as usize;
    let class_name =
        call1(platform::read_u32(class_vtable + 0x6C) as usize, other as u32) as usize;
    let class_byte = platform::read_u8(class_name);

    platform::write_u8(actor + 0x432, 1);
    platform::write_u32(actor + 0x414, first);
    platform::write_u32(actor + 0x418, platform::read_u32(crate::platform::rel(DAT_80B2EEC4)));
    platform::write_u32(actor + 0x41C, platform::read_u32(crate::platform::rel(DAT_80B2EEC8)));
    platform::write_u32(actor + 0x420, platform::read_u32(crate::platform::rel(DAT_80B2EECC)));
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(DAT_80B2EED0)));
    platform::write_u32(actor + 0x428, platform::read_u32(crate::platform::rel(DAT_80B2EED4)));
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(DAT_80B2EED8)));
    platform::write_u8(actor + 0x430, side);
    platform::write_u8(actor + 0x431, class_byte);
}

/// Returns the actor's height above the stage ground.
///
/// `0x80429E00` points to the stage reference object whose `+0x38` is the
/// ground origin, and `0x80429DD0` points to the grid object whose `+0x8FEA8`
/// is the ground surface. The difference is widened to `f64`.
///
/// # Original
/// - Ghidra: `FUN_80a98dc0` at `0x80A98DC0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98dc0_FUN_80a98dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `(reference[+0x38] - grid[+0x8FEA8]) as f64`.
///
/// # Side effects
/// None; only two global reads.
///
/// # Safety
/// Both global pointers must reference live objects.
///
/// # Confidence
/// high - the two pointer dereferences and the subtraction are explicit.
pub unsafe fn fn_80a98dc0() -> f64 {
    let reference = platform::read_u32(DAT_80429E00) as usize;
    let grid = platform::read_u32(DAT_80429DD0) as usize;
    (read_f32(reference + 0x38) - read_f32(grid + 0x8FEA8)) as f64
}

/// Fills a hit record from four world-space floats and a class byte.
///
/// The four `f64` arguments are narrowed to `f32` into `+0x414..+0x420`. The
/// three constant words `0x80B2EF30..0x80B2EF38` (`0, 0xFFFFFFFF,
/// 0xFFFFFFFF`) fill `+0x424..+0x42C`; the side byte is copied to `+0x430`,
/// the supplied byte to `+0x431`, and `+0x432` is armed.
///
/// # Original
/// - Ghidra: `FUN_80a98df0` at `0x80A98DF0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98df0_FUN_80a98df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first..fourth` - hit-record coordinates/radii.
/// * `actor` - record owner; reads its side byte at `+0x348`.
/// * `class_byte` - attacker class copied to `+0x431`.
///
/// # Side effects
/// Writes the eleven-word hit record at `+0x414`.
///
/// # Safety
/// `actor` must have a writable `+0x414..+0x432` block.
///
/// # Confidence
/// high - the four narrowing stores and the constant block are explicit.
pub unsafe fn fn_80a98df0(
    first: f64,
    second: f64,
    third: f64,
    fourth: f64,
    actor: usize,
    class_byte: u8,
) {
    platform::write_u8(actor + 0x432, 1);
    write_f32(actor + 0x414, first as f32);
    write_f32(actor + 0x418, second as f32);
    write_f32(actor + 0x41C, third as f32);
    write_f32(actor + 0x420, fourth as f32);
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(DAT_80B2EF30)));
    platform::write_u32(actor + 0x428, platform::read_u32(crate::platform::rel(DAT_80B2EF34)));
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(DAT_80B2EF38)));
    platform::write_u8(actor + 0x430, platform::read_u8(actor + 0x348));
    platform::write_u8(actor + 0x431, class_byte);
}

/// Enters one of the two pukupuku ride/air states.
///
/// The height test compares the ground `0x80429DD0 + 0x8FEC4` with
/// `12.0 + actor[+0xB0]`. While the actor is low, `0` is returned and nothing
/// changes. Otherwise `mode == 0` picks the entry speed: `+0x5F0 == 0` uses the
/// per-side row of the `0x80B2EE90` table selected by `+0x5FC`, else the shared
/// word at `0x8042A100 + 0x8C0`. `+0xEC` becomes `-1.5`, state `0x80B742C8`
/// (`Swim`) is entered, the position vector `(+0xAC, ground, +0xB4)` is built
/// through `0x8006A4B0` and sound `0x1DC` is played. A non-zero `mode` enters
/// `0x80B74348` (`JumpRear`) directly.
///
/// # Original
/// - Ghidra: `FUN_80a98ea0` at `0x80A98EA0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98ea0_FUN_80a98ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - pukupuku object.
/// * `mode` - `0` for the `Swim` arm, non-zero for `JumpRear`.
///
/// # Returns
/// `1` when a state was entered, `0` when the actor is below the height gate.
///
/// # Side effects
/// Writes `+0xE8`/`+0xEC`, enters a state, and plays the `0x1DC` sound.
///
/// # Safety
/// The class vtable, the global objects and the sound manager must be valid.
///
/// # Confidence
/// high - both states, the table index and the sound vector are explicit.
pub unsafe fn fn_80a98ea0(actor: usize, mode: i32) -> u32 {
    let grid = platform::read_u32(DAT_80429DD0) as usize;
    let ground = read_f32(grid + 0x8FEC4);
    if ground <= read_f32(crate::platform::rel(DAT_80B2EF40)) + read_f32(actor + 0xB0) {
        return 0;
    }

    if mode == 0 {
        if platform::read_i32(actor + 0x5F0) == 0 {
            let side = platform::read_u8(actor + 0x348) as usize;
            let row = platform::read_u16(actor + 0x5FC) as usize;
            platform::write_u32(
                actor + 0xE8,
                platform::read_u32(crate::platform::rel(DAT_80B2EE90) + side * 4 + row * 8),
            );
        } else {
            let holder = platform::read_u32(DAT_8042A100) as usize;
            platform::write_u32(actor + 0xE8, platform::read_u32(holder + 0x8C0));
        }
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(DAT_80B2EF44)));
        switch_state(actor, crate::platform::rel(STATE_80B742C8));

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
        call4(FN_80197F00, sound, 0x1DC, point.as_ptr() as u32, 0);
    } else {
        switch_state(actor, crate::platform::rel(STATE_80B74348));
    }
    1
}

/// Destroys a pukupuku actor and releases its embedded holders.
///
/// The `+0x5C0` pair is released with mask `-1`, the `+0x584` holder with `0`,
/// then `+0x544` and `+0x524` with mask `-1`, the base actor through
/// `0x80095130`, and finally the storage itself when `free` is positive.
///
/// # Original
/// - Ghidra: `FUN_80a99d30` at `0x80A99D30` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a99d30_FUN_80a99d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object to destroy; `0` is returned unchanged.
/// * `free` - when positive, `0x80162920` frees the storage.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Releases four holders, runs the base destructor and may free the object.
///
/// # Safety
/// `actor` must be a live object when non-zero.
///
/// # Confidence
/// high - the null guard, the four releases and the conditional free are
/// explicit.
pub unsafe fn fn_80a99d30(actor: usize, free: i32) -> usize {
    if actor != 0 {
        call2(FN_80166A70, (actor + 0x5C0) as u32, 0xFFFF_FFFF);
        if actor + 0x584 != 0 {
            call2(FN_80168D80, (actor + 0x584) as u32, 0);
        }
        call2(FN_80169D20, (actor + 0x544) as u32, 0xFFFF_FFFF);
        call2(FN_80069060, (actor + 0x524) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, actor as u32, 0);
        if free > 0 {
            call1(FN_80162920, actor as u32);
        }
    }
    actor
}

/// Clears a node's first flag and arms it for a positive count.
///
/// Eighth copy of the `0x8015F800`/`0x802B9280` callback family; it is the
/// normal-state callback of the `daEnJumpPuku_c` table.
///
/// # Original
/// - Ghidra: `FUN_80a9a430` at `0x80A9A430` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a430_FUN_80a9a430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - identical to [`fn_80a959a0`].
pub unsafe fn fn_80a9a430(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// Clears a node's first flag and arms it for a positive count.
///
/// Ninth copy of the same callback; the death states of
/// `daEnJumpPuku_c` use this slot.
///
/// # Original
/// - Ghidra: `FUN_80a9a490` at `0x80A9A490` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a490_FUN_80a9a490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - identical to [`fn_80a9a430`].
pub unsafe fn fn_80a9a490(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// Returns the `main.dol` pointer `0x80358104`.
///
/// This is the same getter as [`fn_80a97f60`]; it is the extra callback of the
/// `daEnJumpPuku_c` `EatOut` state.
///
/// # Original
/// - Ghidra: `FUN_80a9a4f0` at `0x80A9A4F0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a4f0_FUN_80a9a4f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant address [`DAT_80358104`].
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn fn_80a9a4f0() -> u32 {
    DAT_80358104 as u32
}

/// Returns the `main.dol` pointer `0x80358044`.
///
/// The extra callback of the `daEnJumpPuku_c` `HitSpin` state.
///
/// # Original
/// - Ghidra: `FUN_80a9a500` at `0x80A9A500` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a500_FUN_80a9a500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant address `0x80358044`.
/// // unknown: the object behind it is outside this REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn fn_80a9a500() -> u32 {
    0x8035_8044
}

/// Returns the `main.dol` pointer `0x80357D74`.
///
/// The extra callback of the `daEnJumpPuku_c` `DieOther` state.
///
/// # Original
/// - Ghidra: `FUN_80a9a510` at `0x80A9A510` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a510_FUN_80a9a510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant address `0x80357D74`.
/// // unknown: the object behind it is outside this REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn fn_80a9a510() -> u32 {
    0x8035_7D74
}

/// Walks up to five `+0x30` owner links and returns the matching node.
///
/// Same body as [`fn_80a95b60`]; each test asks the *parent* through its vtable
/// slot `+0x0C` and returns the current node when the answer is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80a9a600` at `0x80A9A600` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a600_FUN_80a9a600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node with an owner pointer at `+0x30`.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None known; every call is a query.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// high - the five-step nesting and the recursive tail are explicit.
pub unsafe fn fn_80a9a600(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = owner;
    }
    platform::in_frame(crate::platform::rel(0x80A9_A600u32), || fn_80a9a600(current))
}

/// Compares the part of an object name after the last `:` with a supplied
/// name.
///
/// Same body as [`fn_80a95c40`], using `0x802E1C40` for `strchr` and
/// `0x802E1AB4` for the compare.
///
/// # Original
/// - Ghidra: `FUN_80a9a6e0` at `0x80A9A6E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a6e0_FUN_80a9a6e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose vtable `+0x20` returns a `char*` name.
/// * `name` - comparison string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// None; only string reads and virtual dispatch.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable valid.
///
/// # Confidence
/// medium - the helper roles are inferred from the `':'` argument and the
/// compare result.
pub unsafe fn fn_80a9a6e0(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(FN_802E1C40, own_name as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Builds the damage-flash record of a `pukupuku` hit.
///
/// `0x800E20A0` receives the two `main.dol` wide constants `0x8042CC88` /
/// `0x8042CC8C` (read as the single-precision words they are), the mode word
/// `0x8042A050`, the actor, the contacting actor's variant id and its class
/// byte. The `Wm_mr_softhit` effect is then raised at the contact record's
/// `+0x90`/`+0x94` words with the z sentinel `0x80B2EEE0`, the `+0x600` hit
/// latch is set and [`fn_80a98780`] writes the shared hit record.
///
/// # Original
/// - Ghidra: `FUN_80a98950` at `0x80A98950` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98950_FUN_80a98950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`). The
///   `_savegpr_27` prologue (`0x802DCD74`) was never modelled. The `li r3,1`
///   before the epilogue is the return value.
///
/// # Arguments
/// - `actor`: `pukupuku` actor being hit (incoming `r3`).
/// - `contact`: contact record whose `+0x90`/`+0x94` words hold the point
///   (`r4`).
/// - `event`: collision event whose `+0x4` word is the contacting actor
///   (`r5`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Builds the flash record, spawns `Wm_mr_softhit`, sets `+0x600` and calls the
/// hit-record writer.
///
/// # Safety
/// The contact record and the attacker's class vtable must be readable.
///
/// # Confidence
/// medium - every call and index is literal; the three arguments are the
/// incoming `r3`/`r4`/`r5` and the two float constants' width is inferred.
pub unsafe fn fn_80a98950(actor: usize, contact: usize, event: usize) -> u32 {
    let attacker = platform::read_u32(event + 4) as usize;

    let vtable = platform::read_u32(attacker + 0x60) as usize;
    let name = call1(platform::read_u32(vtable + 0x6C) as usize, attacker as u32) as usize;
    let class = platform::read_u8(name) as i8 as u32;
    let variant = call1(W118_FN_8009F5F0, attacker as u32);

    call6_f64x2(
        W118_FN_800E20A0,
        read_f32(DAT_8042CC88) as f64,
        read_f32(DAT_8042CC8C) as f64,
        platform::read_u32(DAT_8042A050),
        actor as u32,
        variant,
        class,
    );

    let mut point = crate::platform::GuestLocal::new( [
        platform::read_u32(contact + 0x90),
        platform::read_u32(contact + 0x94),
        platform::read_u32(crate::platform::rel(W118_DAT_80B2EEE0)),
    ]);
    call5(
        W118_FN_8008F9F0,
        crate::platform::rel(W118_STR_80B516E4) as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        0,
    );

    crate::game::layouts::DaEnJumpPuku::at(actor as usize).set_unk_600(1);
    platform::in_frame(crate::platform::rel(0x80A9_8780u32), || fn_80a98780(actor, attacker));
    1
}

/// Binds `g3d/pukupuku.brres`, the `pukupuku` model, the `swim` clip and the
/// second part animator of the `pukupuku` actor.
///
/// The sequence is the wave-31 constructor's binder: reset `+0x524`, load the
/// archive, store the resource at `+0x540`, bind the model to `+0x544` with id
/// `0x23`, look up the clip on `+0x548`, bind it to `+0x584` with the `1.0`
/// blend, look up the part animation through `0x8023A200`, wire the `+0x5C0`
/// part animator with id `0x80329548`-style calls, start and stop it, and close
/// the holder.
///
/// # Original
/// - Ghidra: `FUN_80a98c10` at `0x80A98C10` (424 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98c10_FUN_80a98c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the actor is the incoming `r3`
///   (`mr r27,r3`).
///
/// # Arguments
/// - `actor`: the `pukupuku` actor, passed in `r3`.
///
/// # Side effects
/// Loads the model archive and initialises `+0x524`, `+0x540`, `+0x544`,
/// `+0x584` and `+0x5C0`.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// medium - the asset strings, ids, blends and every call are literal; the
/// export passes adjacent stack slots whose width is not printed.
pub unsafe fn fn_80a98c10(actor: usize) {
    call5(
        W118_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        W118_FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W118_STR_80B51708) as u32,
        crate::platform::rel(W118_STR_80B516F4) as u32,
    );
    platform::write_u32(actor + 0x540, resource);

    let model = call2(
        W118_FN_80239E30,
        (actor + 0x540) as u32,
        crate::platform::rel(W118_STR_80B51708) as u32,
    );
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    call6(
        W118_FN_80169D90,
        (actor + 0x544) as u32,
        model_word.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(W118_FN_80064BD0, (actor + 0x544) as u32);

    let clip = call2(
        W118_FN_8023A0B0,
        (actor + 0x540) as u32,
        crate::platform::rel(W118_STR_80B51714) as u32,
    );
    // unknown: 0x801650D0 receives adjacent stack slots; the callee may read
    // more than the one word each array holds.
    let mut body_word = crate::platform::GuestLocal::new( [model]);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call5(
        W118_FN_801650D0,
        (actor + 0x584) as u32,
        body_word.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    call4(
        W118_FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W118_FN_80169F80,
        read_f32(crate::platform::rel(W118_DAT_80B2EEB0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(
        W118_FN_801680E0,
        read_f32(crate::platform::rel(W118_DAT_80B2EF18)) as f64,
        (actor + 0x584) as u32,
    );

    let part = call2(
        W118_FN_8023A200,
        (actor + 0x540) as u32,
        crate::platform::rel(W118_STR_80B51708) as u32,
    );
    platform::write_u32(actor + 0x5BC, part);

    let mut model_word = crate::platform::GuestLocal::new( [model]);
    let mut part_word = crate::platform::GuestLocal::new( [part]);
    call6(
        W118_FN_80166830,
        (actor + 0x5C0) as u32,
        model_word.as_mut_ptr() as u32,
        part_word.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    let mut current = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x5BC)]);
    call5(
        W118_FN_80166BD0,
        (actor + 0x5C0) as u32,
        (actor + 0x544) as u32,
        current.as_mut_ptr() as u32,
        0,
        1,
    );
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        (actor + 0x544) as u32,
        (actor + 0x5C0) as u32,
    );
    call3_f64(
        W118_FN_80166EF0,
        read_f32(crate::platform::rel(W118_DAT_80B2EEB4)) as f64,
        (actor + 0x5C0) as u32,
        0,
    );
    call3_f64(
        W118_FN_80166F10,
        read_f32(crate::platform::rel(W118_DAT_80B2EEB4)) as f64,
        (actor + 0x5C0) as u32,
        0,
    );
    call1(W118_FN_800690E0, (actor + 0x524) as u32);
}

/// Eleventh `0x802DCBFC` state trampoline, `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a9a7a0` at `0x80A9A7A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a7a0_FUN_80a9a7a0.c`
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
pub unsafe fn fn_80a9a7a0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Twelfth `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a9a7d0` at `0x80A9A7D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a7d0_FUN_80a9a7d0.c`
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
pub unsafe fn fn_80a9a7d0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
