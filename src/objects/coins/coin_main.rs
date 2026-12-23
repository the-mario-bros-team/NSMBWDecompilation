//! `daEnCoinMain_c`: 3 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnCoinMain};


/// Probes the world-map terrain under the scene and spawns the quicksand
/// effect when the probe reports the sink type.
///
/// The position is the scene position `+0xAC..+0xB4` plus the offset triple at
/// `+0xD0..+0xD8`, resolved by `0x8006CED0` into three `f32`. The first two
/// components are offered twice to the 16-bit cell lookups `0x80070BA0` and
/// `0x80070BF0`, both with the scene selector byte `+0x38F`. When the second
/// lookup reports type `3` in bits 16..23 **and** the first lookup has bit 15
/// set, `0x800943F0` spawns `"Wm_en_quicksand"` at that position.
///
/// # Original
/// - Ghidra: `FUN_800275f0` at `0x800275F0` (124 bytes)
/// - Symbol: `daEnCoinMain_c::sand_effect_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/800275f0_FUN_800275f0.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC`, the offset triple at `+0xD0`
///   and the selector byte at `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two cell lookups and, on a hit, one `0x800943F0` effect spawn. The three
/// `f32` result vector lives on the stack of the caller.
///
/// # Safety
/// `this` must be readable at the listed offsets and both lookup tables inside
/// the object at `SDA_BASE - 0x58B0` must be initialised.
///
/// # Confidence
/// medium - the control flow, the two bit tests and the buffer layout are
/// literal; `// inferred:` the "terrain cell type 3 + bit 15 = quicksand" role
/// comes from the spawned effect name inside `0x800943F0`, not from this body.
pub unsafe fn sand_effect_set(this: usize) {
    let mut position = crate::platform::GuestLocal::new([0.0f32; 3]);
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call2(FN_8006CED0, p32(position_ptr), p32(this));

    // observed: both lookups re-read the same two words from the stack buffer.
    let x = position[0];
    let y = position[1];
    let selector = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    let flag_word = call_2f_1u(FN_80070BA0, x, y, selector);
    let cell_word = call_2f_1u(FN_80070BF0, x, y, selector);

    if ((cell_word >> 16) & 0xFF) == 3 && (flag_word & 0x8000) != 0 {
        platform::call1(FN_800943F0, p32(position_ptr));
    }
}

/// Runs the one-shot "settled" test of a sub-object and latches the result.
///
/// While the latch byte `+0x74A` is clear, the body asks `0x80072BC0` for the
/// sub-object's flag word at `+0x1EC`, forwards that word to
/// `0x8006EF40`, and returns `1` when either result is non-zero without
/// touching the latch. Only when both results are zero does it clear `+0x728`
/// and `+0x734` and set `+0x74A`, after which every later call returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80027a70` at `0x80027A70` (132 bytes)
/// - Symbol: `daEnCoinMain_c::FootBgInCheck( void )`
/// - Evidence: `work/ghidra/main-gb/export/80027a70_FUN_80027a70.c`
///
/// # Arguments
/// - `this`: object with the sub-object at `+0x1EC` and the latch at `+0x74A`.
///
/// # Returns
/// `1` while the sub-object still reports a set flag, otherwise `0`.
///
/// # Side effects
/// Two `0x8006EF40`-side writes inside the sub-object (see that callee), plus
/// the three latch writes on the settling path.
///
/// # Safety
/// `this + 0x1EC` must be the live sub-object and `this` writable through
/// `+0x74A`.
///
/// # Confidence
/// medium - the branch structure and all three field writes are literal; the
/// meaning of the flag word is unknown.
pub unsafe fn foot_bg_in_check(this: usize) -> u32 {
    if DaEnCoinMain::at(this).unk_74a() == 0 {
        let handle = platform::call1(FN_80072BC0, p32(this + DActor::OFFSET_BC));
        let armed = platform::call2(FN_8006EF40, p32(this + DActor::OFFSET_BC), handle);
        if handle != 0 || armed != 0 {
            return 1;
        }
        DaEnCoinMain::at(this).set_unk_728(0);
        DaEnCoinMain::at(this).set_unk_734(0);
        DaEnCoinMain::at(this).set_unk_74a(1);
    }
    0
}

/// Spawns the small `"Wm_en_burst_s"` burst at the scene position plus a fixed
/// lift, then marks the scene active.
///
/// The vector is `{+0xAC, +0xB0 + 8.0, 5500.0}`: `F32_SDA2_7D1C` is added to
/// the height only, while the third component is a constant from `.sdata2`.
///
/// # Original
/// - Ghidra: `FUN_80027d00` at `0x80027D00` (108 bytes)
/// - Symbol: `daEnCoinMain_c::bg_insert_death_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/80027d00_FUN_80027d00.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8016C890` effect spawn and one `0x80162510` activation walk over the
/// scene's `+0x14` child list.
///
/// # Safety
/// `this` must be readable at `+0xAC..+0xB4` and be a valid scene for
/// `0x80162510`.
///
/// # Confidence
/// high - the two constants are read from the shipped `.sdata2` and the vector
/// component order is literal; `// inferred:` the two numbers are a spawn lift
/// and a fixed world height, matching the wave-203 burst emitters.
pub unsafe fn bg_insert_death_set(this: usize) {
    let mut position = crate::platform::GuestLocal::new([
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(F32_SDA2_7D1C),
        platform::read_f32(F32_SDA2_7D00),
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call5(
        FN_8016C890,
        p32(S_WM_EN_BURST_S),
        0,
        p32(position_ptr),
        0,
        0,
    );
    platform::call1(FN_80162510, p32(this));
}
