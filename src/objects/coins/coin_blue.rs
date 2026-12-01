//! `daEnBlueCoin_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Arms the blue coin's collect response in the ending scene.
///
/// The scene predicate `0x80081BA0` selects the branch. When it is false the
/// state word `+0x6A0` is cleared. Otherwise it becomes `0x2F` and, when the
/// ground query `0x80036A70` succeeds, the quantised position
/// `(+0x6E8, -(+0x6EC))` is submitted to `0x800777B0` together with the
/// player byte `+0x38F`, and the collect credit [`fn_80a257e0`] runs when the
/// owner word `+0x938` is set.
///
/// # Original
/// - Ghidra: `FUN_80a258a0` at `0x80A258A0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a258a0_FUN_80a258a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Side effects
/// Writes `+0x6A0`, submits one position request and may credit a player.
///
/// # Safety
/// The scene manager `0x80429DD0` and the ground query must be live.
///
/// # Confidence
/// medium - every constant and call is literal; the two scene-side helpers are
/// named from their bodies, and the `0x2F` value is left unexplained because no
/// consumer is in this run.
pub unsafe fn fn_80a258a0(actor: usize) {
    if call0_ret_u32(W76_FN_80081BA0) == 0 {
        platform::write_u16(actor + 0x6A0, 0);
        return;
    }

    platform::write_u16(actor + 0x6A0, 0x2F);
    if call1(W76_FN_80036A70, actor as u32) == 0 {
        return;
    }

    call4(
        W76_FN_800777B0,
        platform::read_u32(W76_DAT_80429DD0),
        ((read_f32(actor + 0x6E8) as i32) & 0xFFFF) as u32,
        (((-read_f32(actor + 0x6EC)) as i32) & 0xFFFF) as u32,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
    );
    if platform::read_u32(actor + 0x938) != 0 {
        fn_80a257e0(actor);
    }
}

/// Blue-coin collect step: scales the coin and plays sound `0x237`.
///
/// The timer `+0x93C` is armed with `0x1C` and five motion words are seeded
/// from the constant block at `0x80B2E428`: `+0xF4 = 1.0`, `+0xF8 = -8.0`,
/// `+0xFC = 0.0`, `+0x114 = -0.1875` and `+0xEC = 3.0`. The player slot byte
/// `+0x93E` selects the per-player variant through `0x80069530`, and the sound
/// `0x237` is submitted with the quantised actor position.
///
/// # Original
/// - Ghidra: `FUN_80a25950` at `0x80A25950` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25950_FUN_80a25950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Side effects
/// Writes five motion words and the timer, and plays one sound.
///
/// # Safety
/// The sound manager at `0x80429D60` and the slot byte must be valid.
///
/// # Confidence
/// high - all five constants, the timer value and the sound id are literal.
pub unsafe fn fn_80a25950(actor: usize) {
    platform::write_u16(actor + 0x93C, 0x1C);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(read_f32(crate::platform::rel(W76_DAT_80B2E428)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(read_f32(crate::platform::rel(W76_DAT_80B2E42C)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(read_f32(crate::platform::rel(W76_DAT_80B2B85C)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(crate::platform::rel(W76_DAT_80B2E430)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W76_DAT_80B2E440)));

    let player = platform::read_u8(actor + 0x93E) as i8 as i32;
    let variant = call1(W76_FN_80069530, player as u32);

    let sound_manager = platform::read_u32(W76_DAT_80429D60);
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        FN_80198C30,
        sound_manager,
        0x237,
        position.as_mut_ptr() as u32,
        variant,
    );
}

/// Blue-coin per-frame step: spins, counts the collect timer and pays out.
///
/// The base actor steps `0x8006CDE0` and `0x800955F0` run, the yaw `+0x102`
/// advances by `0x800` and the timer `+0x93C` is tested. While it is non-zero
/// it simply counts down. When it reaches zero the local player
/// (`0x80060250`), the collect effect (`0x800E20A0` with a zero offset and the
/// `0x8042A050` manager) and the base retire walk (`0x80162510`) run.
///
/// # Original
/// - Ghidra: `FUN_80a25a20` at `0x80A25A20` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25a20_FUN_80a25a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Side effects
/// Adds `0x800` to the yaw, counts the timer down, and on the zero crossing
/// credits the player, raises the effect and retires the actor.
///
/// # Safety
/// `actor`, its player slot and the effect manager must be live.
///
/// # Confidence
/// medium - the call order, constants and offsets are literal; that
/// `0x80060250` adds the coin score follows from its own export, while the
/// effect's six-argument shape is inferred from the `0x800E20A0` prototype.
pub unsafe fn fn_80a25a20(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let yaw = crate::game::layouts::DBaseActor::at(actor as usize).angle().y().wrapping_add(0x800);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw as u16) as i16);

    if read_i16(actor + 0x93C) == 0 {
        let player = platform::read_u8(actor + 0x93E) as i8 as i32;
        call1(FN_80060250, player as u32);
        call6_f64x2(
            FN_800E20A0,
            read_f32(crate::platform::rel(W76_DAT_80B2B85C)) as f64,
            read_f32(crate::platform::rel(W76_DAT_80B2B85C)) as f64,
            platform::read_u32(W76_DAT_8042A050),
            actor as u32,
            0,
            player as u32,
        );
        call1(FN_80162510, actor as u32);
    } else {
        let timer = read_i16(actor + 0x93C).wrapping_sub(1);
        platform::write_u16(actor + 0x93C, timer as u16);
    }
}
