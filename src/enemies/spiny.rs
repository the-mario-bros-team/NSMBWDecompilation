//! `daEnTogezo_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Seeds the actor's rotation block from the packed constant record at
/// `0x802EE810`, installs the attitude and animation helpers and forces the
/// three animation scales negative.
///
/// # Original
/// - Ghidra: `FUN_80b14db0` at `0x80B14DB0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14db0_FUN_80b14db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor whose `+0x5F0` rotation record is overwritten.
///
/// # Side effects
/// Copies the constant record at `0x802EE810` field by field into
/// `+0x5F0..+0x610` (the gaps at `+0x602` and `+0x60E` are padding), runs the
/// attitude helper pair at `+0x148`, stores `0x80B321A8`/`0x80B321AC` at
/// `+0x168`, ORs `0x80000000` into the three scale words at `+0x614`,
/// `+0x620` and `+0x630`, builds the animator at `+0x1EC` and sets `+0xB4`.
///
/// # Safety
/// `this` must be a live actor; the constant record must be mapped.
///
/// # Confidence
/// high - every offset, global and call is literal; only the meaning of the
/// constant record is unknown.
pub unsafe fn fn_80b14db0(this: usize) {
    // observed: a packed constant record - word, word, word, word, byte, byte,
    // word, word, half-word, word - with two bytes of padding.
    platform::write_u32(this + 0x5F0, platform::read_u32(EN66_DAT_802EE810));
    platform::write_u32(this + 0x5F4, platform::read_u32(EN66_DAT_802EE814));
    platform::write_u32(this + 0x5F8, platform::read_u32(EN66_DAT_802EE818));
    platform::write_u32(this + 0x5FC, platform::read_u32(EN66_DAT_802EE81C));
    platform::write_u8(this + 0x600, platform::read_u8(EN66_DAT_802EE820));
    platform::write_u8(this + 0x601, platform::read_u8(EN66_DAT_802EE821));
    platform::write_u32(this + 0x604, platform::read_u32(EN66_DAT_802EE824));
    platform::write_u32(this + 0x608, platform::read_u32(EN66_DAT_802EE828));
    platform::write_u16(this + 0x60C, platform::read_u16(EN66_DAT_802EE82C));
    platform::write_u32(this + 0x610, platform::read_u32(EN66_DAT_802EE830));

    call3(
        EN66_FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        (this + 0x5F0) as u32,
    );
    call1(EN66_FN_8008C330, (this + 0x148) as u32);

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(f32::from_bits(platform::read_u32(crate::platform::rel(EN66_DAT_80B321A8))));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(f32::from_bits(platform::read_u32(crate::platform::rel(EN66_DAT_80B321AC))));

    let first = platform::read_u32(this + 0x614) | 0x8000_0000;
    let second = platform::read_u32(this + 0x620) | 0x8000_0000;
    let third = platform::read_u32(this + 0x630) | 0x8000_0000;
    platform::write_u32(this + 0x614, first);
    platform::write_u32(this + 0x620, second);
    platform::write_u32(this + 0x630, third);

    call5(
        EN66_FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN66_DAT_80B321B0))));
}
