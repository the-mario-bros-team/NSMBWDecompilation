//! `daWaterLift_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Clamps the actor's height to the water reference and switches state when it
/// touches the surface.
///
/// # Original
/// - Ghidra: `FUN_80751BD0` at `0x80751BD0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751bd0_FUN_80751bd0.c`
///
/// # Arguments
/// * `actor` - live water actor; height `+0xB0`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the two base updates `0x8006CDE0`/`0x8006CD40`, writes the clamped
/// height and triggers interface event `0x80831E90`.
///
/// # Safety
/// `actor` must be live and the world pointer `0x80429DD0` valid.
///
/// # Confidence
/// high - the compare, the store and the event are literal; `// observed:` the
/// export drops the `this` argument of `0x8006CDE0`.
pub unsafe fn fn_80751bd0(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    let surface = platform::read_f32(platform::read_u32(0x8042_9DD0) as usize + 0x8FEC4);
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= surface {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(surface);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1E90));
    }
}

/// Advances the `+0x568` angle and writes its sine-scaled value into `+0xB0`.
///
/// Runs `0x8006CD40`, adds `0x300` to the halfword at `+0x568`, converts the
/// result as an unsigned 16-bit sample, scales by `0.00390625`, applies the sine
/// helper, and stores `camera[+0x8FEC4] + 2.0 * sin` into `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80751c90` at `0x8075_1C90` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751c90_FUN_80751c90.c`
///
/// # Arguments
/// * `this` - object with the angle word at `+0x568` and the target float at
///   `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40` and the sine helper `0x80237BD0`, advances `+0x568` by
/// `0x300`, and writes `+0xB0`.
///
/// # Safety
/// `this` must be live and `0x8042_9DD0` must point at the camera object.
///
/// # Confidence
/// high - `lha`/`addi`/`sth`/`psq_l` fold to a wrapping `u16` add and `u16 as f32`;
/// the two constants are `0.00390625` at `0x807C_E7C0` and `2.0` at
/// `0x807C_E7A4`, and `addis r3,r4,9` + `-0x13C` is `camera+0x8FEC4`.
pub unsafe fn fn_80751c90(this: usize) {
    platform::call1(0x8006_CD40, this as u32);

    let angle = crate::game::layouts::DaWaterLift::at(this as usize).unk_568().wrapping_add(0x300);
    crate::game::layouts::DaWaterLift::at(this as usize).set_unk_568(angle);

    let radians = platform::read_f32(crate::platform::rel(0x807C_E7C0)) * angle as f32;
    let sine = f32_of_f32(0x8023_7BD0, radians);

    let camera = platform::read_u32(0x8042_9DD0) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(camera + 0x8FEC4) + platform::read_f32(crate::platform::rel(0x807C_E7A4)) * sine);
}
