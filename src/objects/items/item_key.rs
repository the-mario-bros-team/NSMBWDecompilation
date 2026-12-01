//! `daItemKey_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the class update tail and, when the impact probe hit, emits the
/// two-dimensional effect and applies the `0x8082B3A0` parameter block.
///
/// # Original
/// - Ghidra: `FUN_80696ea0` at `0x80696EA0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696ea0_FUN_80696ea0.c`
///
/// # Arguments
/// * `this` - actor; position `+0x430`/`+0x434`, flag bytes `+0x443`/`+0x442`,
///   effect byte `+0x38F` and interface object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CDE0`/`0x8006CD40` and [`fn_80696e00`]; when `+0x443` is set and
/// `+0x442` is not `0xFF` it truncates `+0x430` and `-+0x434` to 16-bit
/// screen coordinates, emits through `0x800777B0` and dispatches the `+0x394`
/// vtable slot `+0x18` with `0x8082B3A0`.
///
/// # Safety
/// `this` must be live and both probe blocks behind [`fn_80696e00`] valid.
///
/// # Confidence
/// high - the two guards, the `fctiwz`/`& 0xFFFF` coordinate conversion, the
/// `0x800777B0` argument list and the vtable slot are literal; the export
/// drops the `this` argument of `0x8006CDE0`, restored here from the raw
/// `bl` at `0x80696EB4` where `r3` still holds `param_1`.
pub unsafe fn fn_80696ea0(this: usize) {
    // observed: Ghidra prints 0x8006CDE0 without an argument; r3 = this at
    // the bl.
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);
    fn_80696e00(this);

    if crate::game::layouts::DaItemKey::at(this as usize).unk_443() != 0 && crate::game::layouts::DaItemKey::at(this as usize).unk_442() != 0xFF {
        abi_call4!(
            0x8007_77B0,
            platform::read_u32(0x8042_9DD0),
            (crate::game::layouts::DaItemKey::at(this as usize).unk_430() as i32 as u32) & 0xFFFF,
            ((-crate::game::layouts::DaItemKey::at(this as usize).unk_434()) as i32 as u32) & 0xFFFF,
            crate::game::layouts::DActor::at(this as usize).layer() as u32
        );
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_B3A0));
    }
}

/// Spins the facing halfword and, once the `+0xEC` timer reaches zero, snaps
/// the position and re-applies the `0x8082B3E0` parameter block.
///
/// # Original
/// - Ghidra: `FUN_80696f70` at `0x80696F70` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696f70_FUN_80696f70.c`
///
/// # Arguments
/// * `this` - actor; facing `+0x102`, timer `+0xEC`, height `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CDE0`/`0x8006CD40`, adds `0x2000` to `+0x102`, and when
/// `+0xEC <= 0.0` writes `9000.0` to `+0xB4`, `0.0` to `+0xEC` and dispatches
/// the `+0x394` vtable slot `+0x18`.
///
/// # Safety
/// `this` must be live with a constructed `+0x394` object.
///
/// # Confidence
/// high - `0x807C9F90 = 0.0` and `0x807C9FA4 = 9000.0` were read from the REL;
/// the raw words show `stfs` at `0x80696FC4`/`0x80696FCC` where Ghidra printed
/// `undefined4` stores, and `lha`/`sth` for the sign-extended `0x2000` step.
pub unsafe fn fn_80696f70(this: usize) {
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);

    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(0x2000)) as i16);

    let limit = platform::read_f32(crate::platform::rel(0x807C_9F90));
    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= limit {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_9FA4)));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(limit);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_B3E0));
    }
}
