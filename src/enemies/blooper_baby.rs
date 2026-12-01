//! `daEnGessoChild_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `swim` clip at frame `1.0` and raises the `+0x5BD` flag.
///
/// Same shape as [`fn_80a65d40`] with the `swim` clip and frame `1.0`; the
/// body also sets the byte at `+0x5BD` to `1` after the two rate calls.
///
/// # Original
/// - Ghidra: `FUN_80a65e80` at `0x80A65E80` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65e80_FUN_80a65e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor.
///
/// # Side effects
/// Rebinds `+0x584`, applies two rates and writes `+0x5BD`.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name, both rates and the flag store are explicit.
pub unsafe fn fn_80a65e80(actor: usize) {
    let mut clip = call2(FN_8023A0B0,
        (actor + 0x540) as u32,
        crate::platform::rel(STR_SWIM_80B48C74) as u32,
    ) as usize;
    let mut clip_slot = crate::platform::GuestLocal::new( [clip as u32]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2D4E8)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2D4E8)) as f64,
        (actor + 0x584) as u32,
    );
    platform::write_u8(actor + 0x5BD, 1);
}

/// Main `gessoMini` frame handler.
///
/// While the engine word at `0x8042A200` has none of its low three bits set,
/// the body drifts the two speed words through the small tables at
/// `0x80B2D4B8`/`0x80B2D4C0`: the byte at `+0x5BF` selects the y direction
/// (`+/-0.0625` step to `-/+1.0`), the byte at `+0x5BE` the x direction. It
/// then integrates the speeds through `0x8006CD40`, adds the `0x800`
/// half-turn step to the `+0x102` angle (clamping a negative angle that
/// crosses zero), steps the animation holder, and counts the `+0x5C1`
/// lifetime byte down; at zero it calls the retire helper `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80a65f90` at `0x80A65F90` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65f90_FUN_80a65f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0xE8`, `+0x102`, the two direction bytes and `+0x5C1`;
/// may retire the actor.
///
/// # Safety
/// The actor, its animation holder and the two tables must be valid.
///
/// # Confidence
/// medium - every branch and table index is explicit; the exact meaning of
/// the two direction bytes is inferred from the table contents.
pub unsafe fn fn_80a65f90(actor: usize) {
    if (platform::read_u32(DAT_8042A200) & 7) == 0 {
        let y_index = platform::read_u8(actor + 0x5BF) as usize;
        let y_limit = read_f32(crate::platform::rel(DAT_80B2D4C0) + y_index * 4);
        let y_speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() - read_f32(crate::platform::rel(DAT_80B2D4B8) + y_index * 4);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(y_speed);
        if y_speed == -y_limit {
            let next = platform::read_u8(actor + 0x5BF).wrapping_add(1) & 1;
            platform::write_u8(actor + 0x5BF, next);
        }

        let x_index = platform::read_u8(actor + 0x5BE) as usize;
        let x_limit = read_f32(crate::platform::rel(DAT_80B2D4C0) + x_index * 4);
        let x_speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() + read_f32(crate::platform::rel(DAT_80B2D4B8) + x_index * 4);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x_speed);
        if x_speed == x_limit {
            let next = platform::read_u8(actor + 0x5BE).wrapping_add(1) & 1;
            platform::write_u8(actor + 0x5BE, next);
        }
    }

    call1(FN_8006CD40, actor as u32);

    // observed: the export keeps the `s16` sign test and only clamps the
    // negative branch to zero after adding the half-turn step.
    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
    if angle < 0 {
        let next = angle.wrapping_add(0x800);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((next as u16) as i16);
        if next > 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
        }
    } else if angle > 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle.wrapping_add(0x800) as u16) as i16);
    }

    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    let next = platform::read_u8(actor + 0x5C1).wrapping_sub(1);
    platform::write_u8(actor + 0x5C1, next);
    if next == 0 {
        call1(FN_80162510, actor as u32);
    }
}
