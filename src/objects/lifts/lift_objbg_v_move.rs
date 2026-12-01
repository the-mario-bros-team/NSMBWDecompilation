//! `daLiftObjbgVMove_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Resets the `remo_lift_up` activation flag and colour words.
///
/// # Original
/// `FUN_806CE430`, `0x806CE430`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce430_FUN_806ce430.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; callback block `+0x9A10`, colour
///   `+0xE8..+0xF0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x9B14`, resets the callback block with `0x8007F900`, and writes the
/// constant at `0x807CB3A0` to `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// `actor` must be live and the callback block constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn fn_806ce430(actor: usize) {
    platform::write_u8(actor + 0x9B14, 0);
    abi_call1!(0x8007_F900, actor + 0x9A10);
    let colour = platform::read_u32(crate::platform::rel(0x807C_B3A0));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(colour));
}

/// Selects the next pose for the sibling `remo_lift_up` animation pair.
///
/// # Original
/// `FUN_806CE4B0`, `0x806CE4B0`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce4b0_FUN_806ce4b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; selection byte `+0x9B15`, table
///   `+0x9AF4`, selector object `+0x9A0C`, pose `+0xB0`, gate `+0x9B08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds `{index, +0x9B00, table[index], table[next]}`, calls `0x800C0260`,
/// advances `+0x9B15`, copies `+0x9A0C` into `+0xEC`, and switches to
/// `0x8082D450` when the gate is set and the input masks are clear.
///
/// # Safety
/// `actor` must be live and the selector/interface objects valid.
///
/// # Confidence
/// high - the table arithmetic, the copy and the input test are explicit.
pub unsafe fn fn_806ce4b0(actor: usize) {
    let index = platform::read_u8(actor + 0x9B15) & 1;
    let next = index as u32 + 1;
    let mut selection = crate::platform::GuestLocal::new( [
        index as u32,
        platform::read_u32(actor + 0x9B00),
        platform::read_u32(actor + 0x9AF4 + index as usize * 4),
        platform::read_u32(actor + 0x9AF4 + ((next as usize * 4) & 4)),
    ]);
    if abi_call3!(
        0x800C_0260,
        actor + 0x9A0C,
        selection.as_mut_ptr() as u32,
        actor + 0xB0
    ) != 0
    {
        platform::write_u8(actor + 0x9B15, (next & 1) as u8);
    }
    platform::write_u32(actor + 0xEC, platform::read_u32(actor + 0x9A0C));
    if platform::read_u32(actor + 0x9B08) != 0 {
        let input_a = platform::read_u32(0x8042_A078 + 4);
        let input_b = platform::read_u32(0x8042_A078);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + 0x358)) == 0
        {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D450));
        }
    }
}
