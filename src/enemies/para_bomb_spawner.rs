//! `daWakiParabom_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Plays the `0x86` cue at a fresh `0x8074B8D0` slot position and advances the
/// three-slot cooldown chain at `+0x3D4`/`+0x3D8`.
///
/// # Original
/// - Ghidra: `FUN_8074bb00` at `0x8074BB00` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074bb00_FUN_8074bb00.c`
///
/// # Arguments
/// * `this` - owning actor; cooldown `+0x3D4`, hold timer `+0x3D8`, row
///   selector `+0x3E0`, recorded positions `+0x3E4`, volume point `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D8` and returns while it is positive. Otherwise resolves a
/// position with `0x8074B8D0`, plays cue `0x86` at `{x, +0xB0, 1500.0}` through
/// `0x80064610`, and - only when that call returns non-zero - decrements
/// `+0x3D4`. A count reaching `0` calls virtual `+0x394` slot `+0x18` with
/// `0x80831910`; otherwise it re-arms `+0x3D8` from `{60, 90, 120, 150}` at
/// `+0x3E0` and records `x` at `+0x3E4 + (3 - old) * 4`.
///
/// # Safety
/// `this` must be live, `+0x3E0` a valid index into the four-word table, and the
/// `+0x394` interface vtable valid when the count expires.
///
/// # Confidence
/// high - the table words, `0x807CE618 = 1500.0`, the `+0x3D4`/`+0x3D8`/`+0x3E0`
/// offsets and the virtual slot are literal. The gate is the return register of
/// `0x80064610`: the raw words at `0x8074BB7C..0x8074BB84` test `r3` right after
/// the call, while `fn_8074b880` (the same sound call) discards it, so the call
/// is emitted here directly with the identical `(0x86, 0, &point, 0, 0)`
/// argument list instead of through that void wrapper.
pub unsafe fn fn_8074bb00(this: usize) {
    let delays = [0x3Ci32, 0x5Ai32, 0x78i32, 0x96i32];

    let hold = platform::read_i32(this + 0x3D8);
    if hold >= 1 {
        platform::write_i32(this + 0x3D8, hold - 1);
        return;
    }

    let x = fn_8074b8d0(this);
    let mut point = crate::platform::GuestLocal::new( [
        x,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_E618)),
    ]);
    let played = abi_call5!(0x8006_4610, 0x86, 0, point.as_mut_ptr() as u32, 0, 0);
    if played == 0 {
        return;
    }

    let old = platform::read_i32(this + 0x3D4);
    platform::write_i32(this + 0x3D4, old - 1);
    if old - 1 < 1 {
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8083_1910u32)
        );
    } else {
        let row = platform::read_i32(this + 0x3E0) as usize;
        platform::write_i32(this + 0x3D8, delays[row]);
        let back = (3 - old).wrapping_mul(4) as usize;
        platform::write_f32(this + back + 0x3E4, x);
    }
}
