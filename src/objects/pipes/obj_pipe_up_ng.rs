//! `daObjPipeUpNg_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Copies the other actor's "kind" byte into this actor's cached slot.
///
/// # Original
/// - Ghidra: `FUN_80718960` at `0x8071_8960` (100 bytes; the export truncates
///   the `bclr` epilogue at 88)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718960_FUN_80718960.c`
///
/// # Arguments
/// * `this` - receiving actor; flag word `+0x5BC`, cached byte `+0x5CD`.
/// * `other` - source actor; kind byte `+0x38C`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `other + 0x38C` is 1 or 2 and `this + 0x5BC` has bit `0x10` set, calls
/// `other`'s virtual slot `0x6C` and stores the first byte of its result at
/// `this + 0x5CD`.
///
/// # Safety
/// Both objects must be live and `other`'s slot `0x6C` must return a readable
/// pointer.
///
/// # Confidence
/// high - the two `cmpli` constants (1, 2), the `rlwinm` mask `27..27`
/// (`0x10`), slot `0x6C`, and both byte offsets were read from the raw words;
/// `actor_method0` already models the `+0x60` vtable.
pub unsafe fn fn_80718960(this: usize, other: usize) {
    let kind = platform::read_u8(other + 0x38C);
    if (kind == 1 || kind == 2) && (platform::read_u32(this + 0x5BC) & 0x10) != 0 {
        let source = actor_method0(other, 0x6C) as usize;
        platform::write_u8(this + 0x5CD, platform::read_u8(source));
    }
}

/// Attaches one rider slot's position to the object at `+0x4E4`.
///
/// When the model's character index (`+0x5CD`) is below `4`, the function
/// resolves that player through `0x8005F900` and, if a player exists, hands the
/// player, the receiver at `+0x4E4`, a position triple and the byte at `+0x5CC`
/// to `0x80050D40`. The position is the actor's `+0xAC/+0xB0/+0xB4` triple with
/// `+0xB0` raised by `16.0` (`0x807CCDE0`) plus the `+0x5C8` offset.
///
/// # Original
/// - Ghidra: `FUN_807189d0` at `0x807189D0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807189d0_FUN_807189d0.c`
///
/// # Arguments
/// * `this` - actor that owns the rider index `+0x5CD`, the attach byte
///   `+0x5CC`, the height offset `+0x5C8` and the receiver `+0x4E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves a player actor and may call `0x80050D40` with a temporary copy of
/// the raised position; no field of `this` is written.
///
/// # Safety
/// `this` must be live and at least `0x5CE` bytes; the player resolver and
/// `0x80050D40` must accept the arguments.
///
/// # Confidence
/// high - the `< 4` guard, both field bytes, the `16.0` constant and the two
/// calls are read from the raw words. `observed:` the `mr r3,r0` before the
/// call reloads the zero-extended `+0x5CD` byte from GPR `r0`, which the `lfs`
/// into `f0` does not clobber; the local triple is forwarded at `r1 + 8`.
pub unsafe fn fn_807189d0(this: usize) {
    let character = platform::read_u8(this + 0x5CD);
    if (character as i32) >= 4 {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0) + platform::read_f32(crate::platform::rel(0x807C_CDE0)) + platform::read_f32(this + 0x5C8),
        platform::read_f32(this + 0xB4),
    ]);

    let player = abi_call1!(0x8005_F900, character as u32);
    if player != 0 {
        abi_call4!(
            0x8005_0D40,
            player,
            this + 0x4E4,
            position.as_mut_ptr() as u32,
            platform::read_u8(this + 0x5CC) as u32
        );
    }
}
