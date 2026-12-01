//! `daEnKanonHead_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnKanon_c` attach entry: snap the head onto the current player.
///
/// The player is fetched with `0x80162590`; when it exists the actor takes its
/// position `+0x75C..+0x764`, with X offset by the per-side word of
/// `0x80B2F478` and Y lowered by `0x80B2F424`. The side speed comes from
/// `0x80B2F480`, or from `0x80B2F488` when `+0x5D0` is set, and the five motion
/// words are then reset to `0x80B2F438`/`0x80B2F430`/`0x80B2F490`. Finally the
/// source pitch `+0x102` is copied, `+0x5D4` is cleared, `+0x114` takes
/// `0x80B2F494` and `+0x5DC` is primed with `0x400`.
///
/// # Original
/// - Ghidra: `FUN_80aa28c0` at `0x80AA28C0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa28c0_FUN_80aa28c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xAC..+0xB4`, `+0xE8..+0xFC`, `+0x102`, `+0x114`, `+0x5D4` and
/// `+0x5DC`.
///
/// # Safety
/// The player object and the two constant tables must be readable.
///
/// # Confidence
/// high - every source field, table index and store is explicit.
pub unsafe fn fn_80aa28c0(actor: usize) {
    let target = call0_ret_u32(FN_80162590) as usize;
    if target == 0 {
        return;
    }

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let offset_x = read_f32(crate::platform::rel(0x80B2_F478) + side * 4);
    let speed = if platform::read_i32(actor + 0x5D0) != 0 {
        platform::read_u32(crate::platform::rel(0x80B2_F488) + side * 4)
    } else {
        platform::read_u32(crate::platform::rel(0x80B2_F480) + side * 4)
    };

    // observed: the export stores the raw target position first and then
    // overwrites X and Y with the offset pair; only the final values are kept.
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(target + 0x75C) + offset_x);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(target + 0x760) - read_f32(crate::platform::rel(0x80B2_F424)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(target + 0x764)));

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F438))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F490))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(target + 0x102)) as i16);
    platform::write_i32(actor + 0x5D4, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F494))));
    platform::write_u16(actor + 0x5DC, 0x400);
}

/// `daEnKanon_c` spin step: advance the frame, spin the head and release it
/// once the player leaves `Wait`.
///
/// The body runs [`fn_80aa26c0`], adds the spin delta `+0x5DC` to the yaw
/// `+0x100`, and then asks the player's owner for its state object. When that
/// object is no longer in `Wait` (`0x80B74788`) the actor switches to the
/// descriptor at `0x80B74908`.
///
/// # Original
/// - Ghidra: `FUN_80aa29b0` at `0x80AA29B0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa29b0_FUN_80aa29b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Runs the frame handler, writes the yaw, may switch state.
///
/// # Safety
/// The player owner at `+0x394` and both vtables must be valid.
///
/// # Confidence
/// high - the spin add, the owner query and the state switch are literal.
pub unsafe fn fn_80aa29b0(actor: usize) {
    fn_80aa26c0(actor);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(platform::read_u16(actor + 0x5DC))) as i16);

    let target = call0_ret_u32(FN_80162590) as usize;
    if target == 0 {
        return;
    }

    let owner = call1(
        platform::read_u32(platform::read_u32(target + 0x394) as usize + 0x28) as usize,
        (target + 0x394) as u32,
    ) as usize;
    let waiting = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        crate::platform::rel(0x80B7_4788),
    );

    // observed: `(int)(-x | x) < 0` is the non-zero test on the state probe.
    if waiting != 0 {
        switch_state(actor, crate::platform::rel(0x80B7_4908));
    }
}

/// `daEnKanon_c` bounce step: ring the yaw, play the touch sound and tick the
/// holder.
///
/// When `+0x500` is zero the actor switches to the descriptor at `0x80B74948`
/// and nothing else happens. Otherwise the frame handler runs, the bounce
/// counter `+0x5DE` is incremented as a byte, the yaw `+0x100` receives the
/// two-entry halfword of `0x80B2F3F8`, the touch sound plays, and the `+0x544`
/// holder is ticked through its virtual `+0x1C` in both arms.
///
/// # Original
/// - Ghidra: `FUN_80aa2a80` at `0x80AA2A80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2a80_FUN_80aa2a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0x5DE` and `+0x100`, may switch state, ticks the holder.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the gate, the byte counter, the table add and the holder tick are
/// literal.
pub unsafe fn fn_80aa2a80(actor: usize) {
    if platform::read_u16(actor + 0x500) == 0 {
        switch_state(actor, crate::platform::rel(0x80B7_4948));
    } else {
        fn_80aa26c0(actor);

        let count = platform::read_u8(actor + 0x5DE).wrapping_add(1);
        platform::write_u8(actor + 0x5DE, count);
        // observed: `(count >> 1) & 2` indexes the two-entry table by halfword.
        let index = ((count as usize) >> 1) & 2;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16)
                .wrapping_add(platform::read_u16(crate::platform::rel(0x80B2_F3F8) + index))) as i16);

        fn_80aa2620(actor);
    }

    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
}

/// `daEnKanon_c` homing step: steer the head towards the player.
///
/// The delta from the actor to the player position `+0x75C/+0x760` is
/// normalised with `0x80170A00`, scaled by `0x80B2F438` and added to `+0xAC` and
/// `+0xB0`. When both axis residuals fall below `0x80B2F498` the actor switches
/// to the descriptor at `0x80B74988`. The touch sound then plays and a non-zero
/// yaw is advanced by `0x800`, snapping to zero while it stays within
/// `+/-0x400`.
///
/// # Original
/// - Ghidra: `FUN_80aa2b40` at `0x80AA2B40` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2b40_FUN_80aa2b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Moves the actor, may switch state, writes the yaw, plays one sound.
///
/// # Safety
/// The player object and the class vtable must be valid.
///
/// # Confidence
/// high - the normalise/scale/add step, the reach test and the yaw wrap are
/// literal.
pub unsafe fn fn_80aa2b40(actor: usize) {
    let target = call0_ret_u32(FN_80162590) as usize;
    if target == 0 {
        return;
    }

    let target_x = read_f32(target + 0x75C);
    let target_y = read_f32(target + 0x760);
    let mut delta = crate::platform::GuestLocal::new( [
        target_x - crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        target_y - crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        read_f32(crate::platform::rel(0x80B2_F430)),
    ]);
    call1(0x8017_0A00, delta.as_mut_ptr() as u32);

    let speed = read_f32(crate::platform::rel(0x80B2_F438));
    delta[0] *= speed;
    delta[1] *= speed;
    delta[2] *= speed;

    let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + delta[0];
    let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + delta[1];
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(x);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);

    let reach = read_f32(crate::platform::rel(0x80B2_F498));
    if (target_x - x).abs() < reach && (target_y - y).abs() < reach {
        switch_state(actor, crate::platform::rel(0x80B7_4988));
    }

    fn_80aa2620(actor);

    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) != 0 {
        let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x800);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((angle) as i16);
        // observed: `(int)signed + 0x400U < 0x800` is the +/-0x400 wrap test.
        if ((angle as i16 as i32).wrapping_add(0x400) as u32) < 0x800 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
        }
    }
}

/// `daEnKanon_c` placement: copy the player position onto the actor.
///
/// # Original
/// - Ghidra: `FUN_80aa2cb0` at `0x80AA2CB0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2cb0_FUN_80aa2cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xAC..+0xB4` when a player exists.
///
/// # Safety
/// The player object must be readable while it is alive.
///
/// # Confidence
/// high - three copies behind one null guard.
pub unsafe fn fn_80aa2cb0(actor: usize) {
    let target = call0_ret_u32(FN_80162590) as usize;
    if target != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(target + 0x75C)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(target + 0x760)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(target + 0x764)));
    }
}
