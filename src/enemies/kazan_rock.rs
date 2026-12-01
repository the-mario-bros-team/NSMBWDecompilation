//! `daKazanRock_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// First execute variant: ages the rotation, walks the collision object, and
/// either starts the landing sequence or retires the actor.
///
/// # Original
/// `FUN_806b2010`, `0x806b2010`, 292 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2010_FUN_806b2010.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the delta angles `+0x45C..+0x460` to `+0x100..+0x104`, steps the
/// collision object at `+0x1EC`, may call the `+0xCC` virtual with a landing
/// position (writing `+0x46C = 1`), and otherwise calls [`fn_806b1b10`] and
/// [`fn_806b1eb0`].
///
/// # Safety
/// `actor` and its `+0x1EC` collision object must be live.
///
/// # Confidence
/// high - the three angle adds, both condition tests, the search call and the
/// virtual dispatch are explicit.
pub unsafe fn fn_806b2010(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);

    let angle_x =
        (platform::read_u16(actor + 0x100) as i16).wrapping_add(
            platform::read_u16(actor + 0x45C) as i16,
        );
    let angle_y =
        (platform::read_u16(actor + 0x102) as i16).wrapping_add(
            platform::read_u16(actor + 0x45E) as i16,
        );
    let angle_z =
        (platform::read_u16(actor + 0x104) as i16).wrapping_add(
            platform::read_u16(actor + 0x460) as i16,
        );
    platform::write_u16(actor + 0x100, angle_x as u16);
    platform::write_u16(actor + 0x102, angle_y as u16);
    platform::write_u16(actor + 0x104, angle_z as u16);

    abi_call1!(0x8007_2BC0, actor + 0x1EC);
    let blocked = abi_call1!(0x8007_0CB0, actor + 0x1EC);
    if blocked == 0 && (platform::read_u32(actor + 0x274) & 0x40_0000) == 0 {
        if platform::read_u32(actor + 0x46C) == 0 {
            let mut landing_y = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_A94C)));
            let result = call_f32x2_u32x2(
                0x8007_5270,
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_A960)),
                platform::read_u8(actor + 0x38F) as u32,
                ((landing_y.as_mut_ptr() as *mut f32)) as u32,
            );
            if result == 3 {
                let mut target = crate::platform::GuestLocal::new( [
                    platform::read_u32(actor + 0xAC),
                    landing_y.to_bits(),
                    platform::read_u32(crate::platform::rel(0x807C_A964)),
                ]);
                let vtable = platform::read_u32(actor + 0x60) as usize;
                let function = platform::read_u32(vtable + 0xCC) as usize;
                call_f32_u32x2(
                    function,
                    platform::read_f32(crate::platform::rel(0x807C_A968)),
                    actor as u32,
                    target.as_mut_ptr() as u32,
                );
                platform::write_u32(actor + 0x46C, 1);
            }
        }
    } else {
        fn_806b1b10(actor);
        fn_806b1eb0(actor);
    }
}

/// Second execute variant: same as [`fn_806b2010`] with different thresholds.
///
/// Differs only in the landing offset (`0x807CA940` instead of `0x807CA960`)
/// and the virtual weight (`0x807CA938` instead of `0x807CA968`), and in that
/// the `+0x40_0000` flag test gates a nested `else` branch.
///
/// # Original
/// `FUN_806b2230`, `0x806b2230`, 320 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2230_FUN_806b2230.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_806b2010`].
///
/// # Safety
/// Same as [`fn_806b2010`].
///
/// # Confidence
/// high - the body is the sibling of `0x806B2010`; both differing constants
/// and the extra flag test are explicit.
pub unsafe fn fn_806b2230(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);

    let angle_x =
        (platform::read_u16(actor + 0x100) as i16).wrapping_add(
            platform::read_u16(actor + 0x45C) as i16,
        );
    let angle_y =
        (platform::read_u16(actor + 0x102) as i16).wrapping_add(
            platform::read_u16(actor + 0x45E) as i16,
        );
    let angle_z =
        (platform::read_u16(actor + 0x104) as i16).wrapping_add(
            platform::read_u16(actor + 0x460) as i16,
        );
    platform::write_u16(actor + 0x100, angle_x as u16);
    platform::write_u16(actor + 0x102, angle_y as u16);
    platform::write_u16(actor + 0x104, angle_z as u16);

    abi_call1!(0x8007_2BC0, actor + 0x1EC);
    let blocked = abi_call1!(0x8007_0CB0, actor + 0x1EC);
    if blocked == 0 && (platform::read_u32(actor + 0x274) & 0x40_0000) == 0 {
        if platform::read_u32(actor + 0x46C) == 0 {
            let mut landing_y = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_A94C)));
            let result = call_f32x2_u32x2(
                0x8007_5270,
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_A940)),
                platform::read_u8(actor + 0x38F) as u32,
                ((landing_y.as_mut_ptr() as *mut f32)) as u32,
            );
            if result == 3 {
                let mut target = crate::platform::GuestLocal::new( [
                    platform::read_u32(actor + 0xAC),
                    landing_y.to_bits(),
                    platform::read_u32(crate::platform::rel(0x807C_A964)),
                ]);
                let vtable = platform::read_u32(actor + 0x60) as usize;
                let function = platform::read_u32(vtable + 0xCC) as usize;
                call_f32_u32x2(
                    function,
                    platform::read_f32(crate::platform::rel(0x807C_A938)),
                    actor as u32,
                    target.as_mut_ptr() as u32,
                );
                platform::write_u32(actor + 0x46C, 1);
            }
        }
    } else if (platform::read_u32(actor + 0x274) & 0x40_0000) == 0 {
        fn_806b1b10(actor);
        fn_806b1eb0(actor);
    }
}
