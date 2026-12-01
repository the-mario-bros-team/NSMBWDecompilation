//! `daEnBounceBall_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `Carry` state: seeds the side-dependent weight and the speeds.
///
/// Bit 28 of the spawn word at `+0x04` becomes the side byte `+0x348`;
/// `+0xEC` receives `1.0`, `+0xF8` receives `-6.0`, `+0x114` receives `-0.15`,
/// and `+0xE8` receives `(1.0 - 2.0 * side) * 0.8`. The class slot `+0x2A4`
/// supplies the halfword written to `+0x6D4`, the `+0x28C` slot supplies a
/// `double` stored as `f32` at `+0x6D8`, `+0x6B4` and `+0x360` are cleared, and
/// `+0x102` is set to `-0x1000` times the per-side sign read from the
/// `main.dol` table `0x8042C1A0`.
///
/// # Original
/// - Ghidra: `FUN_80a2c300` at `0x80A2C300` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2c300_FUN_80a2c300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the spawn word, vtable, position and timers.
///
/// # Side effects
/// Writes eight words of actor state and calls two virtual slots.
///
/// # Safety
/// The vtable slots `+0x2A4` and `+0x28C` must be valid.
///
/// # Confidence
/// medium - every store is literal; the `+0x2A4`/`+0x28C` roles and the
/// `0x8042C1A0` sign table are inferred from their use.
pub unsafe fn fn_80a2c300(this: usize) {
    let spawn = crate::game::layouts::FBase::at(this as usize).params();
    let side = (spawn >> 0x1C) & 1;
    crate::game::layouts::DActor::at(this as usize).set_facing(side as u8);

    // observed: the export folds the u32 side into `f32` before the product.
    let weight = (read_f32(crate::platform::rel(W92_DAT_80B2BB7C)) - read_f32(crate::platform::rel(W92_DAT_80B2BBC0)) * side as f32)
        * read_f32(crate::platform::rel(W92_DAT_80B2BB48));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(weight);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W92_DAT_80B2BB4C))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W92_DAT_80B2BBC4))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-read_f32(crate::platform::rel(W92_DAT_80B2BB5C)));

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let id = call1(platform::read_u32(vtable + 0x2A4) as usize, this as u32);
    platform::write_u16(this + 0x6D4, id as u16);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let height = call0_ret_f64(platform::read_u32(vtable + 0x28C) as usize) as f32;
    let sign = platform::read_u8(DAT_8042C1A0 + side as usize) as i8 as i32;
    platform::write_f32(this + 0x6D8, height);
    platform::write_u32(this + 0x6B4, 0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((sign * -0x1000) as i16 as u16) as i16);
    crate::game::layouts::DActor::at(this as usize).set_action_state(0);
}
