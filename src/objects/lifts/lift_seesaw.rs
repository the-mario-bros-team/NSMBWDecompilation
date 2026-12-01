//! `daLiftSeesaw_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Restores the lift's steering constants and clears its steering state.
///
/// # Original
/// - Ghidra: `FUN_806dc7e0` at `0x806DC7E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dc7e0_FUN_806dc7e0.c`
///
/// # Arguments
/// * `this` - lift actor; constants `+0x490`/`+0x494`/`+0x498`, motion block
///   `+0x430`, steering pair `+0x4A4`/`+0x4A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three words at `0x807FBDF0..0x807FBDF8` into `+0x490..+0x498`,
/// restarts the `+0x430` motion block and clears the two steering bytes.
///
/// # Safety
/// `this` must be live and the motion block initialised.
///
/// # Confidence
/// medium - the three copies and the two clears are literal; the roles of the
/// three globals are `// unknown:`.
pub unsafe fn fn_806dc7e0(this: usize) {
    platform::write_u32(this + 0x494, platform::read_u32(crate::platform::rel(0x807F_BDF4)));
    platform::write_u32(this + 0x490, platform::read_u32(crate::platform::rel(0x807F_BDF0)));
    platform::write_u32(this + 0x498, platform::read_u32(crate::platform::rel(0x807F_BDF8)));
    abi_call1!(0x800D_AE80, this + 0x430);
    platform::write_u8(this + 0x4A5, 0);
    platform::write_u8(this + 0x4A4, 0);
}

/// Clamps and applies the lift's lateral steering step.
///
/// # Original
/// - Ghidra: `FUN_806dc850` at `0x806DC850` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dc850_FUN_806dc850.c`
///
/// # Arguments
/// * `this` - lift actor; steering pair `+0x4A4`/`+0x4A5`, limit `+0x4A0`,
///   heading `+0x104`, exit flag `+0x49C`, state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sums the two steering bytes into a step, clamps it to `-0x7F..0x7F`, adds it
/// to the heading, arrests and halves the step at the `+0x4A0` limit, and - when
/// [`fn_806dc660`] reports no contact - raises the step to at least `0x10` inside
/// the `-0x3FF..0x3FF` heading window or latches a `-1`/`-2`/`1`/`2` direction
/// byte into `+0x4A4`. Stores the step in `+0x4A5` and the heading in `+0x104`;
/// when `+0x49C` is set and no pad input is active it switches to `0x8082DC68`.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - every branch and constant is literal; the direction latch is
/// Ghidra's byte trick `(byte)(-step >> 24) & ~(byte)(step >> 24)`, which reduces
/// to `-2` for a positive step and `-1` otherwise.
pub unsafe fn fn_806dc850(this: usize) {
    let mut step = platform::read_u8(this + 0x4A5) as i8 as i32
        + platform::read_u8(this + 0x4A4) as i8 as i32;
    if step < -0x7F {
        step = -0x7F;
    } else if step > 0x7F {
        step = 0x7F;
    }

    let limit = platform::read_i32(this + 0x4A0);
    let mut heading = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32 + step;
    if limit < heading {
        step = -(step >> 1);
        heading = limit;
    } else if heading < -limit {
        step = -(step >> 1);
        heading = -limit;
    }

    if fn_806dc660(this) == 0 {
        let mut direction = 0i8;
        if (heading as u32).wrapping_add(0x3FF) < 0x7FF {
            if (step as u32).wrapping_add(0xF) < 0xF {
                step = -0x10;
            } else if step < 0x10 {
                step = 0x10;
            }
        } else if heading < 0 {
            direction = if step < 0 { 2 } else { 1 };
        } else {
            direction = if step > 0 { -2 } else { -1 };
        }
        platform::write_u8(this + 0x4A4, direction as u8);
    }

    platform::write_u8(this + 0x4A5, step as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((heading as u16) as i16);

    if platform::read_u32(this + 0x49C) != 0 {
        let quiet = (platform::read_u32(0x8042_A07C) & platform::read_u32(this + 0x35C)) == 0
            && (platform::read_u32(0x8042_A078) & platform::read_u32(this + 0x358)) == 0;
        if quiet {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DC68));
        }
    }
}
