//! `daLineKinokoBlock_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Places the bolt on its mover and raises the release event when it is gone.
///
/// # Original
/// - Ghidra: `FUN_806ea410` at `0x806EA410` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea410_FUN_806ea410.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the mover at `+0x4E0` with `0x800C1230`/`0x800C12B0` and writes the
/// offset position `+0xAC`/`+0xB0`. When the mover's `+0x28` result has no
/// `0x80358E50` binding, fires state event `0x8082E588` on `+0x394`.
///
/// # Safety
/// `actor`, its mover and both vtables must be live.
///
/// # Confidence
/// high - the two mover calls, the two stores and the virtual chain are
/// explicit; `0x80358E50` is kept by address as an `// unknown:` type id.
pub unsafe fn fn_806ea410(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x4E0);
    let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(0x800C_12B0, position.as_mut_ptr() as u32, actor + 0x4E0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(position[0] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().x());
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(position[1] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y());

    let mover = vmethod0(actor + 0x54C, 0x28) as usize;
    if vmethod1(mover, 0x10, 0x8035_8E50) == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E588));
    }
}

/// Fires the bolt's full-range event when enough players are aboard.
///
/// # Original
/// - Ghidra: `FUN_806ea4e0` at `0x806EA4E0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea4e0_FUN_806ea4e0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fires state event `0x8082E5C8` on `+0x394` when the global limit at
/// `0x80429CA0` is non-zero and no larger than the player count.
///
/// # Safety
/// `actor` must be live; the collision lists must be readable.
///
/// # Confidence
/// high - the counted mask, the limit test and the event are explicit.
/// `observed:` the C prints the two helpers without arguments; both take the
/// owner mask and count from this reconstruction.
pub unsafe fn fn_806ea4e0(actor: usize) {
    let mask = fn_806ea030(actor);
    let count = fn_806ea0f0(mask);
    let limit = platform::read_u32(0x8042_9CA0);
    if limit != 0 && limit <= count {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E5C8));
    }
}

/// Plays the bolt's boarding sound and sets the mover speed.
///
/// # Original
/// - Ghidra: `FUN_806ea550` at `0x806EA550` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea550_FUN_806ea550.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E41C0` with the manager `0x8042A078` and the zero-based slot
/// `+0x355`, then hands the stored mover speed `+0x5CC` to `0x800C1510` on the
/// mover `+0x4E0`.
///
/// # Safety
/// The audio manager, `actor` and its mover must be live.
///
/// # Confidence
/// high - the seven call words and the float argument are explicit; the callee
/// roles are `// inferred:` from the argument shape.
pub unsafe fn fn_806ea550(actor: usize) {
    platform::call7(
        0x800E_41C0,
        platform::read_u32(0x8042_A078),
        (platform::read_u8(actor + 0x355) as i8 as i32 - 1) as u32,
        0,
        1,
        0,
        0,
        0,
    );
    call_f32_u32(
        0x800C_1510,
        platform::read_f32(actor + 0x5CC),
        (actor + 0x4E0) as u32,
    );
}

/// Copies the mover position into the bolt's offset position.
///
/// # Original
/// - Ghidra: `FUN_806ea5c0` at `0x806EA5C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea5c0_FUN_806ea5c0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the mover at `+0x4E0` and writes `position - (+0xD0, +0xD4)` to
/// `+0xAC`/`+0xB0`.
///
/// # Safety
/// `actor` and its mover must be live.
///
/// # Confidence
/// high - the two calls and the two subtractions are explicit.
pub unsafe fn fn_806ea5c0(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x4E0);
    let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(0x800C_12B0, position.as_mut_ptr() as u32, actor + 0x4E0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(position[0] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().x());
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(position[1] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y());
}
