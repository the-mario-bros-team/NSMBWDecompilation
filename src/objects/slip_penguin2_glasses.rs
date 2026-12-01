//! `daSlipPenguin2Glasses_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Copies the transform block into the layout block, then re-applies the two
/// angle words.
///
/// # Original
/// - Ghidra: `FUN_8073a6e0` at `0x8073a6e0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073a6e0_FUN_8073a6e0.c`
///
/// # Arguments
/// * `actor` - live actor; source `+0x430..+0x45C`, destination `+0x7C..+0xA8`,
///   angle words `+0x102`/`+0x104`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x200` to `+0x102` and `0x1000` to `+0x104`, copies twelve words from
/// `+0x430` downwards, overlays the position words at `+0x88`, `+0x98` and
/// `+0xA8`, and applies the two angles through `0x8016EDD0` and `0x8016EEF0`.
///
/// # Safety
/// `actor` must be live and the matrix built by `0x8006CDE0`/`0x8006CD40`
/// valid.
///
/// # Confidence
/// medium - the copy order and both angle adds are literal; whether `+0x7C` is
/// a matrix and whether the two angle words are pitch/yaw is `// inferred:`
/// from the `0x8016EDD0`/`0x8016EEF0` pair.
pub unsafe fn fn_8073a6e0(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16)).wrapping_add(0x200)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)).wrapping_add(0x1000)) as i16);

    for offset in 0..12usize {
        let value = platform::read_u32(actor + 0x430 + offset * 4);
        platform::write_u32(actor + 0x7C + offset * 4, value);
    }
    platform::write_u32(actor + 0x88, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());

    let mut pitch = crate::platform::GuestLocal::new( [0u16; 8]);
    pitch[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16;

    platform::write_u32(actor + 0x98, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::write_u32(actor + 0xA8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());
    abi_call2!(0x8016_EDD0, actor + 0x7C, pitch.as_ptr() as u32);

    let mut yaw = crate::platform::GuestLocal::new( [0u16; 2]);
    yaw[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16;
    abi_call2!(0x8016_EEF0, actor + 0x7C, yaw.as_ptr() as u32);
}
