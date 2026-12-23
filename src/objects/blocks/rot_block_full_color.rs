//! `daRotBlockFullColor_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaRotBlock, DaRotBlockFullColor};


/// Constructs the unnamed `0x4A38`-byte underground-pori lift actor.
///
/// # Original
/// `FUN_8072CDB0`, `0x8072CDB0`, 204 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072cdb0_FUN_8072cdb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates 19,000 bytes, runs the shared base constructor, installs the
/// preliminary vtable `0x80309938` and the final vtable `0x8080C794`, then
/// builds the 0xE4-byte and 0x10-byte callback records at `+0x3EC`/`+0x4D0`,
/// the accessor at `+0x4E0` and the two 0x2290-byte motion records at `+0x4FC`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - allocation size, both vtables and all three `0x802DC9A0` records are
/// explicit; `// inferred:` the pairing with [`load_chika_model_8072cab0`].
pub unsafe fn class_init_8072cdb0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 19_000) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, 0x8030_9938);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x3EC,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            1
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaRotBlock::OFFSET_UNK_4D0,
            crate::platform::rel(0x8072_CAA0u32),
            crate::platform::rel(0x8066_8CA0u32),
            0x10,
            1
        );
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_C794));
        abi_call1!(0x8006_9020, actor + 0x4E0);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x4FC,
            crate::platform::rel(0x8071_7B80u32),
            crate::platform::rel(0x8071_7CF0u32),
            0x2290,
            2
        );
    }
    actor
}

/// Releases the `g3d/hikari.brres` child object at `+0x4E0`.
///
/// # Original
/// - Ghidra: `FUN_8072cf80` at `0x8072cf80` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072cf80_FUN_8072cf80.c`
///
/// # Arguments
/// * `this` - object owning the light child at `+0x4E0`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls the cleanup routine `0x800BFD80` on `+0x4E0`.
///
/// # Safety
/// `this` must be live and `+0x4E0` must hold an initialised child.
///
/// # Confidence
/// medium - the offset, the call and the `1` return are literal; the callee role
/// is `// inferred:` from the wave-30 `hikari` loader that fills `+0x4E0`.
pub unsafe fn forward_to_draw_8072cf80(this: usize) -> u32 {
    abi_call1!(0x800B_FD80, this + 0x4E0);
    1
}

/// Rotates the `+0x4A30`/`+0x4A34` offset pair by the facing angle.
///
/// The halfword facing `+0x104` is reinterpreted as an unsigned 16-bit sample
/// (`sth` then `psq_l ...,1,3` with GQR3 = `0x00050005`), scaled by
/// `0x807CD530` (`0.00390625`) and fed to the sine/cosine pair
/// `0x80237C40`/`0x80237BD0`. The rotated pair is added to the position
/// `+0xAC`/`+0xB0` and published at `+0x4A1C`/`+0x4A20`, with the angle copied
/// to `+0x4A28` and `0.0 + [+0xB4]` to `+0x4A24`.
///
/// # Original
/// - Ghidra: `FUN_8072ce80` at `0x8072_CE80` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ce80_FUN_8072ce80.c`
///
/// # Arguments
/// * `this` - actor; angle `+0x104`, position `+0xAC`/`+0xB0`/`+0xB4`, offset
///   pair `+0x4A30`/`+0x4A34`, outputs `+0x4A1C..+0x4A28`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four stores into `+0x4A1C..+0x4A28`; two transcendental helper calls. The
/// writes at `0x8072CF3C`/`0x8072CF6C`/`0x8072CF70` are dead duplicates of the
/// same values and are not reproduced.
///
/// # Safety
/// `this` must be writable over `+0x104..+0x4A34`.
///
/// # Confidence
/// medium - every load, product, sum and store is literal and
/// `0x807CD530`/`0x807CD534` are `0.00390625`/`0.0`; the sine/cosine identity of
/// `0x80237C40`/`0x80237BD0` and the "polar offset" reading of
/// `+0x4A30`/`+0x4A34` are `// inferred:` (the same pairing is labelled in the
/// translated [`da_ship_gear_execute_ride`] and [`da_wm_island_calc_sway_offset`]).
pub unsafe fn rotate_full_color_offset_8072ce80(this: usize) {
    let offset_x = DaRotBlockFullColor::at(this).offset_x();
    let offset_z = DaRotBlockFullColor::at(this).offset_z();
    let raw_angle = DBaseActor::at(this).angle().z() as u16;
    let radians = platform::read_f32(crate::platform::rel(0x807C_D530)) * raw_angle as f32;
    // inferred: 0x80237C40 is the cosine helper here (it weights the x term).
    let cosine = f32_of_f32(0x8023_7C40, radians);
    // inferred: 0x80237BD0 is the sine helper (it weights the z term).
    let sine = f32_of_f32(0x8023_7BD0, radians);

    DaRotBlockFullColor::at(this).set_published_angle(raw_angle);
    DaRotBlockFullColor::at(this).rotated_pos().set_z(platform::read_f32(crate::platform::rel(0x807C_D534)) + DBaseActor::at(this).pos().z());
    DaRotBlockFullColor::at(this).rotated_pos().set_x((offset_x * cosine - offset_z * sine) + DBaseActor::at(this).pos().x());
    DaRotBlockFullColor::at(this).rotated_pos().set_y((offset_x * sine + offset_z * cosine) + DBaseActor::at(this).pos().y());
}
