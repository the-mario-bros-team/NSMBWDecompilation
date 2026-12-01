//! `daEnPairObjParent_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Reacts to the two contact masks and starts the matching ride record.
///
/// The gate needs `(+0x35C & 0x8042A07C) != 0` or `(+0x358 & 0x8042A078) != 0`.
/// A zero spawn nibble selects `0x80B76B28`; otherwise bit 19 selects
/// `0x800D7980` and its absence `0x800D79B0`, both followed by the position
/// copy and the `0x80B76BE8` state.
///
/// # Original
/// - Ghidra: `FUN_80adb940` at `0x80ADB940` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb940_FUN_80adb940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5A8`-byte actor.
///
/// # Side effects
/// May start one ride record, copy two words and change state.
///
/// # Safety
/// The two `main.dol` masks must be readable and the class vtable valid.
///
/// # Confidence
/// high - both masks, all three branches and the state words are literal.
pub unsafe fn fn_80adb940(this: usize) {
    let mask_high = platform::read_u32(W95_MASK_8042A07C);
    let mask_low = platform::read_u32(W95_MASK_8042A078);
    if platform::read_u32(this + 0x35C) & mask_high == 0
        && platform::read_u32(this + 0x358) & mask_low == 0
    {
        return;
    }

    let word = platform::read_u32(this + 4);
    if (word >> 4) & 0xF == 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W95_NAME_80B76B28),
        );
        return;
    }

    if (word >> 0x13) & 1 == 0 {
        call1(W95_FN_800D79B0, (this + 0x52C) as u32);
    } else {
        call1(W95_FN_800D7980, (this + 0x52C) as u32);
    }
    platform::write_u32(this + 0x524, crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_588());
    crate::game::layouts::DaEnPairObjParent::at(this as usize).set_unk_528(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_58c());
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        crate::platform::rel(W95_NAME_80B76BE8),
    );
}

/// Keeps the ride record alive while the actor is still carried.
///
/// When bit 21 of `+4` is set **and** one of the two contact masks still
/// matches, the body returns without doing anything; otherwise `0x800D7820`
/// re-arms the `+0x52C` record and the `+0x588`/`+0x58C` pair is copied into
/// the position words.
///
/// # Original
/// - Ghidra: `FUN_80adbb30` at `0x80ADBB30` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adbb30_FUN_80adbb30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5A8`-byte actor.
///
/// # Side effects
/// May re-arm the ride record and copy two words.
///
/// # Safety
/// The two `main.dol` masks must be readable and the record block valid.
///
/// # Confidence
/// high - both masks and the early-out condition are literal.
pub unsafe fn fn_80adbb30(this: usize) {
    let carried = (platform::read_u32(this + 4) >> 0x15) & 1 != 0;
    let touched = platform::read_u32(this + 0x35C) & platform::read_u32(W95_MASK_8042A07C) != 0
        || platform::read_u32(this + 0x358) & platform::read_u32(W95_MASK_8042A078) != 0;
    if carried && touched {
        return;
    }
    call1(W95_FN_800D7820, (this + 0x52C) as u32);
    platform::write_u32(this + 0x524, crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_588());
    crate::game::layouts::DaEnPairObjParent::at(this as usize).set_unk_528(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_58c());
}
