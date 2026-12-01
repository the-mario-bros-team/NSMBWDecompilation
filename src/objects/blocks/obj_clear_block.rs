//! `daObjClearBlock_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts down the ambient effect timer and posts a `2/0/1` effect record.
///
/// # Original
/// - Ghidra: `FUN_80708070` at `0x8070_8070` (240 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80708070_FUN_80708070.c`
///
/// # Arguments
/// * `this` - actor: timer `+0x3E6`, gate `+0x3E4`, flag `+0x3E8`, position
///   `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3E6`/`+0x3E8` and, when the cooldown and position gate pass,
/// posts a 19-byte effect record through `0x8008_82E0`.
///
/// # Safety
/// `this` must be live; the effect manager at `0x8042_9E18` must be initialised
/// and `0x8070_7F40`/`0x8007_0BA0` must follow their observed ABIs.
///
/// # Confidence
/// medium - the timer decrement, the `0x8070_7F40` zero test, the `8.0`
/// offsets and the record bytes are literal; `0x8007_0BA0` is called with two
/// `lfs` values plus `r3 = 0` and `0x8070_7F40` has no translated body, so the
/// `+0x3E8`/`+0x3E4` gate roles are `// inferred:` from their placement.
pub unsafe fn fn_80708070(this: usize) {
    if platform::read_u16(this + 0x3E6) != 0 {
        platform::write_u16(this + 0x3E6, platform::read_u16(this + 0x3E6) - 1);
    }
    platform::write_u8(this + 0x3E8, 0);

    if abi_call1!(crate::platform::rel(0x8070_7F40), this as u32) == 0 {
        platform::write_u8(this + 0x3E8, 1);
    }

    let radius = platform::read_f32(crate::platform::rel(0x807C_C778)); // 8.0
    let blocked = call_f32x2_u32(
        0x8007_0BA0,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        0,
    );
    if blocked != 0
        || platform::read_u16(this + 0x3E6) != 0
        || platform::read_u16(this + 0x3E4) == 0
        || platform::read_u8(this + 0x3E8) != 0
    {
        return;
    }

    let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
    let base = record.as_mut_ptr() as usize;
    platform::write_f32(base, crate::game::layouts::DBaseActor::at(this as usize).pos().x() - radius);
    platform::write_f32(base + 4, radius + crate::game::layouts::DBaseActor::at(this as usize).pos().y());
    platform::write_u32(base + 8, 2);
    platform::write_u32(base + 0xC, 0);
    platform::write_u8(base + 0x10, 2);
    platform::write_u8(base + 0x11, 0);
    platform::write_u8(base + 0x12, 1);
    abi_call2!(0x8008_82E0, platform::read_u32(0x8042_9E18), base as u32);
    platform::write_u16(this + 0x3E6, 0x10);
}
