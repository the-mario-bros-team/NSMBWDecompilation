//! `dAcPyKey_c`: 44 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8005e040FrameView};
use crate::game::layouts::{DAcPyKeyCBase, DAcPyKeyCCursor, DAcPyKeyCEntry, DAcPyKeyCLink, DAcPyKeyCRecord};
use crate::game::layouts::{DAcPyKeyC};
use crate::game::layouts::{DAcPyKey};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005E4xx - movement-bit tests on the halfwords at +0x04 and +0x06
// ---------------------------------------------------------------------------

/// Tests bit `0x800` (`800`) of the halfword at `object + 0x06`.
///
/// # Original
/// - Ghidra: `FUN_8005E4C0` at `0x8005E4C0` (12 bytes)
/// - Symbol: `dAcPyKey_c::triggerA() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e4c0_FUN_8005e4c0.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x06) & 0x800`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_trigger_a(object: usize) -> u32 {
    DAcPyKey::at(object).unk_6() as u32 & 0x800
}

/// Tests the low nibble of the halfword at `object + 0x04`.
///
/// # Original
/// - Ghidra: `FUN_8005E4D0` at `0x8005E4D0` (12 bytes)
/// - Symbol: `dAcPyKey_c::buttonCross() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e4d0_FUN_8005e4d0.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x04) & 0xF`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_button_cross(object: usize) -> u32 {
    DAcPyKey::at(object).unk_4() as u32 & 0xF
}

/// Tests bit `0x2` of the halfword at `object + 0x04`.
///
/// # Original
/// - Ghidra: `FUN_8005E4F0` at `0x8005E4F0` (12 bytes)
/// - Symbol: `dAcPyKey_c::buttonUp() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e4f0_FUN_8005e4f0.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x04) & 2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_button_up(object: usize) -> u32 {
    DAcPyKey::at(object).unk_4() as u32 & 2
}

/// Tests bit `0x1` of the halfword at `object + 0x04`; also reached through
/// the one-instruction thunk at `0x8005E830` (`b 0x8005E500`, `// observed:` in
/// `8005e830_thunk_FUN_8005e500.c`).
///
/// # Original
/// - Ghidra: `FUN_8005E500` at `0x8005E500` (12 bytes)
/// - Symbol: `dAcPyKey_c::buttonDown() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e500_FUN_8005e500.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x04) & 1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_button_down(object: usize) -> u32 {
    DAcPyKey::at(object).unk_4() as u32 & 1
}

/// Tests bit `0x8` of the halfword at `object + 0x04`.
///
/// # Original
/// - Ghidra: `FUN_8005E510` at `0x8005E510` (12 bytes)
/// - Symbol: `dAcPyKey_c::buttonLeft() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e510_FUN_8005e510.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x04) & 8`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_button_left(object: usize) -> u32 {
    DAcPyKey::at(object).unk_4() as u32 & 8
}

/// Tests bit `0x4` of the halfword at `object + 0x04`.
///
/// # Original
/// - Ghidra: `FUN_8005E520` at `0x8005E520` (12 bytes)
/// - Symbol: `dAcPyKey_c::buttonRight() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e520_FUN_8005e520.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x04) & 4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_button_right(object: usize) -> u32 {
    DAcPyKey::at(object).unk_4() as u32 & 4
}

/// Tests bit `0x1` of the halfword at `object + 0x06`.
///
/// # Original
/// - Ghidra: `FUN_8005E540` at `0x8005E540` (12 bytes)
/// - Symbol: `dAcPyKey_c::triggerDown() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e540_FUN_8005e540.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x06) & 1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_trigger_down(object: usize) -> u32 {
    DAcPyKey::at(object).unk_6() as u32 & 1
}

/// Tests bit `0x8` of the halfword at `object + 0x06`.
///
/// # Original
/// - Ghidra: `FUN_8005E550` at `0x8005E550` (12 bytes)
/// - Symbol: `dAcPyKey_c::triggerLeft() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e550_FUN_8005e550.c`
///
/// # Arguments
/// - `object`: movement state object with halfwords at `+0x04` and `+0x06`.
///
/// # Returns
/// `*(object + 0x06) & 8`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and the mask are exact.
pub unsafe fn d_ac_py_key_trigger_left(object: usize) -> u32 {
    DAcPyKey::at(object).unk_6() as u32 & 8
}

// ---------------------------------------------------------------------------
// 0x8005E460 - clear movement bit n of +0x12
// ---------------------------------------------------------------------------

/// Clears bit `bit` of the halfword at `object + 0x12`.
///
/// # Original
/// - Ghidra: `FUN_8005E460` at `0x8005E460` (32 bytes)
/// - Symbol: `dAcPyKey_c::offStatus(unsigned short)`
/// - Evidence: `work/ghidra/main-gb/export/8005e460_FUN_8005e460.c`
///
/// # Arguments
/// - `object`: movement state object.
/// - `bit`: bit index; the original's `slw` uses the low six bits.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes one halfword.
///
/// # Safety
/// `object` must be writable through `+0x12`.
///
/// # Confidence
/// high - the offset, the mask complement and the shift are exact.
pub unsafe fn d_ac_py_key_off_status(object: usize, bit: u32) {
    let mask = !(1u32.checked_shl(bit & 63).unwrap_or(0) as u16);
    DAcPyKey::at(object).set_unk_12(DAcPyKey::at(object).unk_12() & mask);
}

// ---------------------------------------------------------------------------
// 0x8005E480 - clear movement halfwords and flags
// ---------------------------------------------------------------------------

/// Zeroes the halfwords at `+0x04`, `+0x06`, `+0x0C` and `+0x0E` and the bytes
/// at `+0x18` and `+0x17`.
///
/// # Original
/// - Ghidra: `FUN_8005E480` at `0x8005E480` (32 bytes)
/// - Symbol: `dAcPyKey_c::clearAllKey()`
/// - Evidence: `work/ghidra/main-gb/export/8005e480_FUN_8005e480.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six stores.
///
/// # Safety
/// `object` must be writable through `+0x18`.
///
/// # Confidence
/// high - every store is literal; the two byte stores appear in the export
/// order `+0x18` then `+0x17`.
pub unsafe fn d_ac_py_key_clear_all_key(object: usize) {
    DAcPyKey::at(object).set_unk_4(0);
    DAcPyKey::at(object).set_unk_6(0);
    DAcPyKey::at(object).set_unk_c(0);
    DAcPyKey::at(object).set_unk_e(0);
    DAcPyKey::at(object).set_unk_18(0);
    DAcPyKey::at(object).set_unk_17(0);
}

// ---------------------------------------------------------------------------
// 0x8005E4A0 - clear bits 0x4/0x8 of +0x04/+0x06
// ---------------------------------------------------------------------------

/// Clears bit mask `0xFFF3` in the halfwords at `+0x04` and `+0x06`, i.e. bits
/// `0x0004` and `0x0008`.
///
/// # Original
/// - Ghidra: `FUN_8005E4A0` at `0x8005E4A0` (28 bytes)
/// - Symbol: `dAcPyKey_c::clearCrossKey()`
/// - Evidence: `work/ghidra/main-gb/export/8005e4a0_FUN_8005e4a0.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes two halfwords.
///
/// # Safety
/// `object` must be writable through `+0x06`.
///
/// # Confidence
/// high - both masks are literal.
pub unsafe fn d_ac_py_key_clear_cross_key(object: usize) {
    DAcPyKey::at(object).set_unk_4(DAcPyKey::at(object).unk_4() & 0xFFF3);
    DAcPyKey::at(object).set_unk_6(DAcPyKey::at(object).unk_6() & 0xFFF3);
}

// ---------------------------------------------------------------------------
// 0x8005E560 - movement bit 0x4 of +0x06
// ---------------------------------------------------------------------------

/// Tests bit `0x4` of the halfword at `object + 0x06`.
///
/// # Original
/// - Ghidra: `FUN_8005E560` at `0x8005E560` (12 bytes)
/// - Symbol: `dAcPyKey_c::triggerRight() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e560_FUN_8005e560.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `*(object + 0x06) & 4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and mask are exact.
pub unsafe fn d_ac_py_key_trigger_right(object: usize) -> u32 {
    DAcPyKey::at(object).unk_6() as u32 & 4
}

// ---------------------------------------------------------------------------
// 0x8005E570 - movement bit 0x100 of +0x06
// ---------------------------------------------------------------------------

/// Tests bit `0x100` of the halfword at `object + 0x06`.
///
/// # Original
/// - Ghidra: `FUN_8005E570` at `0x8005E570` (12 bytes)
/// - Symbol: `dAcPyKey_c::triggerTwo() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e570_FUN_8005e570.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `*(object + 0x06) & 0x100`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and mask are exact.
pub unsafe fn d_ac_py_key_trigger_two(object: usize) -> u32 {
    DAcPyKey::at(object).unk_6() as u32 & 0x100
}

// ---------------------------------------------------------------------------
// 0x8005E580 - movement bit 0x100 of +0x04
// ---------------------------------------------------------------------------

/// Tests bit `0x100` of the halfword at `object + 0x04`.
///
/// # Original
/// - Ghidra: `FUN_8005E580` at `0x8005E580` (12 bytes)
/// - Symbol: `dAcPyKey_c::buttonTwo() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e580_FUN_8005e580.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `*(object + 0x04) & 0x100`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and mask are exact.
pub unsafe fn d_ac_py_key_button_two(object: usize) -> u32 {
    DAcPyKey::at(object).unk_4() as u32 & 0x100
}

// ---------------------------------------------------------------------------
// 0x8005E610 - movement bit 0x200 of +0x04
// ---------------------------------------------------------------------------

/// Tests bit `0x200` of the halfword at `object + 0x04`.
///
/// # Original
/// - Ghidra: `FUN_8005E610` at `0x8005E610` (12 bytes)
/// - Symbol: `dAcPyKey_c::buttonDush() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e610_FUN_8005e610.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `*(object + 0x04) & 0x200`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable.
///
/// # Confidence
/// high - the offset and mask are exact.
pub unsafe fn d_ac_py_key_button_dush(object: usize) -> u32 {
    DAcPyKey::at(object).unk_4() as u32 & 0x200
}

// ---------------------------------------------------------------------------
// 0x8005E6E0 - thunk: movement bit 0x100 of +0x06
// ---------------------------------------------------------------------------

/// Four-byte branch to [`d_ac_py_key_trigger_two`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8005e570` at `0x8005E6E0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005e6e0_thunk_FUN_8005e570.c`
///
/// # Arguments
/// - `object`: movement state object, forwarded unchanged.
///
/// # Returns
/// `*(object + 0x06) & 0x100`, as computed by [`d_ac_py_key_trigger_two`].
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable at `+0x06`.
///
/// # Confidence
/// high - 4 bytes is exactly one `b` instruction, so the body is the tail call
/// the export shows.
///
/// Symbol: `dAcPyKey_c::triggerJumpBase() const`
pub unsafe fn d_ac_py_key_trigger_jump_base(object: usize) -> u32 {
    d_ac_py_key_trigger_two(object)
}

// ---------------------------------------------------------------------------
// 0x8005E6F0 - set +0x19 when bit 0x100 of +0x06 is set
// ---------------------------------------------------------------------------

/// Sets the byte at `+0x19` to `1` when [`d_ac_py_key_trigger_jump_base`] reports the bit.
///
/// # Original
/// - Ghidra: `FUN_8005E6F0` at `0x8005E6F0` (72 bytes)
/// - Symbol: `dAcPyKey_c::triggerJump()`
/// - Evidence: `work/ghidra/main-gb/export/8005e6f0_FUN_8005e6f0.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `true` when the bit was set.
///
/// # Side effects
/// Writes `1` at `+0x19` on the set path.
///
/// # Safety
/// `object` must be readable at `+0x06` and writable at `+0x19`.
///
/// # Confidence
/// high - the store and the returned flag are literal.
pub unsafe fn d_ac_py_key_trigger_jump(object: usize) -> bool {
    let hit = d_ac_py_key_trigger_jump_base(object) != 0;
    if hit {
        DAcPyKey::at(object).set_unk_19(1);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x8005E740 - tri-state movement mode from +0x12
// ---------------------------------------------------------------------------

/// Returns `1` when bit `0x08` of `+0x12` is set, `0` when bit `0x10` is set,
/// and otherwise forwards to [`d_ac_py_key_button_two`].
///
/// # Original
/// - Ghidra: `FUN_8005E740` at `0x8005E740` (40 bytes)
/// - Symbol: `dAcPyKey_c::buttonJump()`
/// - Evidence: `work/ghidra/main-gb/export/8005e740_FUN_8005e740.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `1`, `0`, or `*(object + 0x04) & 0x100`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable at `+0x04`/`+0x12`.
///
/// # Confidence
/// medium - the two mask tests are exact; `0x8005E580` is shown without its
/// argument, restored here as `object`.
pub unsafe fn d_ac_py_key_button_jump(object: usize) -> u32 {
    let flags = DAcPyKey::at(object).unk_12();
    if flags & 8 != 0 {
        return 1;
    }
    if flags & 0x10 != 0 {
        return 0;
    }
    d_ac_py_key_button_two(object)
}

// ---------------------------------------------------------------------------
// 0x8005E770 - thunk: movement bit 0x100 of +0x04
// ---------------------------------------------------------------------------

/// Four-byte branch to [`d_ac_py_key_button_two`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8005e580` at `0x8005E770` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005e770_thunk_FUN_8005e580.c`
///
/// # Arguments
/// - `object`: movement state object, forwarded unchanged.
///
/// # Returns
/// `*(object + 0x04) & 0x100`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable at `+0x04`.
///
/// # Confidence
/// high - one `b` instruction.
///
/// Symbol: `dAcPyKey_c::buttonYoshiJump() const`
pub unsafe fn d_ac_py_key_button_yoshi_jump(object: usize) -> u32 {
    d_ac_py_key_button_two(object)
}

// ---------------------------------------------------------------------------
// 0x8005E780 - read the +0x17 byte
// ---------------------------------------------------------------------------

/// Returns the byte at `+0x17`.
///
/// # Original
/// - Ghidra: `FUN_8005E780` at `0x8005E780` (8 bytes)
/// - Symbol: `dAcPyKey_c::triggerShakeJump() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e780_FUN_8005e780.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// The byte at `+0x17`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable at `+0x17`.
///
/// # Confidence
/// high - single byte load.
pub unsafe fn d_ac_py_key_trigger_shake_jump(object: usize) -> u8 {
    DAcPyKey::at(object).unk_17()
}

// ---------------------------------------------------------------------------
// 0x8005E790 - clear the +0x17/+0x18 byte pair
// ---------------------------------------------------------------------------

/// Clears the two bytes at `+0x17` and `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_8005E790` at `0x8005E790` (16 bytes)
/// - Symbol: `dAcPyKey_c::clearShakeJump()`
/// - Evidence: `work/ghidra/main-gb/export/8005e790_FUN_8005e790.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two byte stores, `+0x17` first.
///
/// # Safety
/// `object` must be writable at `+0x17`/`+0x18`.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn d_ac_py_key_clear_shake_jump(object: usize) {
    DAcPyKey::at(object).set_unk_17(0);
    DAcPyKey::at(object).set_unk_18(0);
}

// ---------------------------------------------------------------------------
// 0x8005E7A0 - attribute test that also reports which side matched
// ---------------------------------------------------------------------------

/// Tests two attribute bits and reports which one produced the result.
///
/// Bit `4` of `+0x04` (`0x8005E520`) is tested first: when it is set the answer
/// is `1` and `*out = 0`. Otherwise bit `8` (`0x8005E510`) is tested: `1` with
/// `*out = 1` when set, `0` when it is clear.
///
/// # Original
/// - Ghidra: `FUN_8005E7A0` at `0x8005E7A0` (132 bytes)
/// - Symbol: `dAcPyKey_c::buttonWalk(int*) const`
/// - Evidence: `work/ghidra/main-gb/export/8005e7a0_FUN_8005e7a0.c`
///
/// # Arguments
/// - `object`: movement state object.
/// - `out`: optional `u32` slot receiving `0` or `1`; skipped when null.
///
/// # Returns
/// `1` when either bit is set, `0` otherwise.
///
/// # Side effects
/// May write one word through `out`.
///
/// # Safety
/// `object` must be readable at `+0x04`; `out`, when non-zero, writable.
///
/// # Confidence
/// medium - the branch structure and stored values are literal; `0x8005E520`
/// is shown without its argument, restored here as `object`.
pub unsafe fn d_ac_py_key_button_walk(object: usize, out: usize) -> u32 {
    if d_ac_py_key_button_right(object) != 0 {
        if out != 0 {
            platform::write_u32(out, 0);
        }
        1
    } else if d_ac_py_key_button_left(object) != 0 {
        if out != 0 {
            platform::write_u32(out, 1);
        }
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8005E830 - thunk: movement bit 0x1 of +0x04
// ---------------------------------------------------------------------------

/// Four-byte branch to [`d_ac_py_key_button_down`].
///
/// # Original
/// - Ghidra: `thunk_FUN_8005e500` at `0x8005E830` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005e830_thunk_FUN_8005e500.c`
///
/// # Arguments
/// - `object`: movement state object, forwarded unchanged.
///
/// # Returns
/// `*(object + 0x04) & 1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable at `+0x04`.
///
/// # Confidence
/// high - one `b` instruction.
///
/// Symbol: `dAcPyKey_c::buttonCrouch() const`
pub unsafe fn d_ac_py_key_button_crouch(object: usize) -> u32 {
    d_ac_py_key_button_down(object)
}

// ---------------------------------------------------------------------------
// 0x8005E840 - low-nibble movement test when the top bits are clear
// ---------------------------------------------------------------------------

/// Returns [`d_ac_py_key_button_down`]'s bit when none of bits `0x2`/`0x4`/`0x8` of `+0x04`
/// are set, and `0` when any of them is.
///
/// # Original
/// - Ghidra: `FUN_8005E840` at `0x8005E840` (68 bytes)
/// - Symbol: `dAcPyKey_c::buttonHipAttack() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e840_FUN_8005e840.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `*(object + 0x04) & 1` or `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable at `+0x04`.
///
/// # Confidence
/// medium - the `0xE` mask test is exact; `0x8005E4D0` is shown without its
/// argument, restored here as `object`.
pub unsafe fn d_ac_py_key_button_hip_attack(object: usize) -> u32 {
    if d_ac_py_key_button_cross(object) & 0xE == 0 {
        d_ac_py_key_button_down(object)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8005E890 - bit 0x2 test when the +0x08/+0x04 bits are clear
// ---------------------------------------------------------------------------

/// Returns `0` when either bit `0x4` or `0x8` of `+0x04` is set, and otherwise
/// forwards to `d_ac_py_key_button_up` (bit `0x2`).
///
/// # Original
/// - Ghidra: `FUN_8005E890` at `0x8005E890` (24 bytes)
/// - Symbol: `dAcPyKey_c::buttonDoor() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e890_FUN_8005e890.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// `0` or `*(object + 0x04) & 2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object` must be readable at `+0x04`.
///
/// # Confidence
/// medium - the `0xC` mask test is exact; `0x8005E4F0` is shown without its
/// argument, restored here as `object`.
pub unsafe fn d_ac_py_key_button_door(object: usize) -> u32 {
    if DAcPyKey::at(object).unk_4() & 0xC != 0 {
        return 0;
    }
    d_ac_py_key_button_up(object)
}

// ---------------------------------------------------------------------------
// 0x8005E8B0 - scan up to ten words of the current record
// ---------------------------------------------------------------------------

/// Scans up to `count` words of the record selected by the word at `base`, and
/// returns `1` as soon as one of them is non-zero.
///
/// The record index is the signed word at `base`; `-1` means "no record" and
/// returns `0` immediately. Any other index addresses 10 words at
/// `base + (index * 10 + 9) * 4`, i.e. the record's second half: the export
/// walks `param_1 = param_1 + *param_1 * 10 + 9` in `int *` units.
///
/// # Original
/// - Ghidra: `FUN_8005E8B0` at `0x8005E8B0` (92 bytes)
/// - Symbol: `dAcPyKey_c::triggerJumpBuf(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005e8b0_FUN_8005e8b0.c`
///
/// # Arguments
/// - `base`: record header; its first word is the record index.
/// - `count`: number of words to scan, clamped to `10`.
///
/// # Returns
/// `1` when a scanned word is non-zero, `0` otherwise (including `-1`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `base` must be readable for one word, and the record pointer must be
/// readable for `min(count, 10)` words.
///
/// # Confidence
/// high - the sentinel, clamp, `int *` stride and scan loop are literal.
pub unsafe fn d_ac_py_key_trigger_jump_buf(base: usize, count: i32) -> u32 {
    let record = DAcPyKeyCBase::at(base).unk_0();
    if record == -1 {
        return 0;
    }
    let mut remaining = if count > 10 { 10 } else { count };
    let mut cursor = (base as isize + (record as isize * 10 + 9) * 4) as usize;
    while remaining > 0 {
        if DAcPyKeyCCursor::at(cursor).unk_0() != 0 {
            return 1;
        }
        cursor += 4;
        remaining -= 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8005E910 - OR mask bits into +0x0C when +0x12 bit 0x80 is set
// ---------------------------------------------------------------------------

/// ORs `bits` into the halfword at `+0x0C`, but only when bit `0x80` of `+0x12`
/// is set.
///
/// # Original
/// - Ghidra: `FUN_8005E910` at `0x8005E910` (32 bytes)
/// - Symbol: `dAcPyKey_c::onDemoButton(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005e910_FUN_8005e910.c`
///
/// # Arguments
/// - `object`: movement state object.
/// - `bits`: mask ORed into `+0x0C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May read-modify-write the halfword at `+0x0C`.
///
/// # Safety
/// `object` must be readable at `+0x12` and writable at `+0x0C`.
///
/// # Confidence
/// high - guard, offset and OR are literal.
pub unsafe fn d_ac_py_key_on_demo_button(object: usize, bits: u16) {
    if DAcPyKey::at(object).unk_12() & 0x80 == 0 {
        return;
    }
    let value = DAcPyKey::at(object).unk_c() | bits;
    DAcPyKey::at(object).set_unk_c(value);
}

// ---------------------------------------------------------------------------
// 0x8005E930 - clear mask bits in +0x0C when +0x12 bit 0x80 is set
// ---------------------------------------------------------------------------

/// Clears `bits` in the halfword at `+0x0C`, but only when bit `0x80` of
/// `+0x12` is set.
///
/// # Original
/// - Ghidra: `FUN_8005E930` at `0x8005E930` (36 bytes)
/// - Symbol: `dAcPyKey_c::offDemoButton(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005e930_FUN_8005e930.c`
///
/// # Arguments
/// - `object`: movement state object.
/// - `bits`: mask cleared from `+0x0C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May read-modify-write the halfword at `+0x0C`.
///
/// # Safety
/// `object` must be readable at `+0x12` and writable at `+0x0C`.
///
/// # Confidence
/// high - guard, offset and complement-mask are literal.
pub unsafe fn d_ac_py_key_off_demo_button(object: usize, bits: u16) {
    if DAcPyKey::at(object).unk_12() & 0x80 == 0 {
        return;
    }
    let value = DAcPyKey::at(object).unk_c() & !bits;
    DAcPyKey::at(object).set_unk_c(value);
}

// ---------------------------------------------------------------------------
// 0x8005E960 - OR mask bits into +0x0E when +0x12 bit 0x80 is set
// ---------------------------------------------------------------------------

/// ORs `bits` into the halfword at `+0x0E`, but only when bit `0x80` of `+0x12`
/// is set.
///
/// # Original
/// - Ghidra: `FUN_8005E960` at `0x8005E960` (32 bytes)
/// - Symbol: `dAcPyKey_c::onDemoTrigger(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005e960_FUN_8005e960.c`
///
/// # Arguments
/// - `object`: movement state object.
/// - `bits`: mask ORed into `+0x0E`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May read-modify-write the halfword at `+0x0E`.
///
/// # Safety
/// `object` must be readable at `+0x12` and writable at `+0x0E`.
///
/// # Confidence
/// high - guard, offset and OR are literal.
pub unsafe fn d_ac_py_key_on_demo_trigger(object: usize, bits: u16) {
    if DAcPyKey::at(object).unk_12() & 0x80 == 0 {
        return;
    }
    let value = DAcPyKey::at(object).unk_e() | bits;
    DAcPyKey::at(object).set_unk_e(value);
}

// ---------------------------------------------------------------------------
// 0x8005E980 - store 1 at +0x10 when +0x12 bit 0x80 is set
// ---------------------------------------------------------------------------

/// Stores `1` in the halfword at `+0x10`, but only when bit `0x80` of `+0x12`
/// is set.
///
/// # Original
/// - Ghidra: `FUN_8005E980` at `0x8005E980` (24 bytes)
/// - Symbol: `dAcPyKey_c::onDemoShake()`
/// - Evidence: `work/ghidra/main-gb/export/8005e980_FUN_8005e980.c`
///
/// # Arguments
/// - `object`: movement state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write the halfword at `+0x10`.
///
/// # Safety
/// `object` must be readable at `+0x12` and writable at `+0x10`.
///
/// # Confidence
/// high - guard, offset and constant are literal.
pub unsafe fn d_ac_py_key_on_demo_shake(object: usize) {
    if DAcPyKey::at(object).unk_12() & 0x80 == 0 {
        return;
    }
    DAcPyKey::at(object).set_unk_10(1);
}

// ---------------------------------------------------------------------------
// 0x8005E2B0 - refresh the two copied position halfwords
// ---------------------------------------------------------------------------

/// Clears the `+0x19` latch and, unless the slot is unset or the `0x80`
/// move-bit is raised, copies two fields out of the slot's frame record.
///
/// # Original
/// - Ghidra: `FUN_8005E2B0` at `0x8005E2B0` (80 bytes)
/// - Symbol: `dAcPyKey_c::updateEnd()`
/// - Evidence: `work/ghidra/main-gb/export/8005e2b0_FUN_8005e2b0.c`
///
/// # Arguments
/// - `this`: movement record; word `+0x00` is the owning slot index (`-1` when
///   unset), `+0x12` the move mask, `+0x19` the result latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x19`, and either `+0x04`/`+0x06` (frame `+0x14`/`+0x1C`, both
/// truncated to 16 bits) or nothing.
///
/// # Safety
/// `this` must be writable, the frame array at [`W22_FRAME_ARRAY_80429F50`]
/// must hold four entries, and entry `slot` must be readable.
///
/// # Confidence
/// high - the latch clear, both guards and the two truncated copies are
/// literal.
pub unsafe fn d_ac_py_key_update_end(this: usize) {
    DAcPyKey::at(this).set_unk_19(0);

    let slot = DAcPyKeyC::at(this).unk_0();
    if slot == -1 {
        return;
    }
    if DAcPyKey::at(this).unk_12() & 0x80 != 0 {
        return;
    }

    let frame_array = platform::read_u32(W22_FRAME_ARRAY_80429F50) as usize;
    let entry = platform::read_u32(frame_array + 4 + slot as usize * 4) as usize;
    DAcPyKey::at(this).set_unk_4(DAcPyKeyCEntry::at(entry).unk_14() as u16);
    DAcPyKey::at(this).set_unk_6(DAcPyKeyCEntry::at(entry).unk_1c() as u16);
}

// ---------------------------------------------------------------------------
// 0x8005E300 - one step of the movement-record arc state
// ---------------------------------------------------------------------------

/// Advances the record's start/stop arc and reports when it has run too long.
///
/// # Original
/// - Ghidra: `FUN_8005E300` at `0x8005E300` (168 bytes)
/// - Symbol: `dAcPyKey_c::checkHipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/8005e300_FUN_8005e300.c`
///
/// # Arguments
/// - `this`: movement record (`+0x14` step counter, `+0x15` "called" byte,
///   `+0x16` arc flag).
///
/// # Returns
/// `1` when the arc was already running, its start bit is still set, the
/// advance helper agreed and the counter passed `3`; `0` otherwise.
///
/// # Side effects
/// Sets `+0x15`, clears or sets `+0x16`, resets or increments `+0x14`, and calls
/// `0x8005E540`, `0x8005E500` and `0x8005E840`.
///
/// # Safety
/// `this` must be a valid record and the frame array behind the two bit tests
/// must be readable.
///
/// # Confidence
/// medium - the branches and stores are literal; the export prints the three
/// callees with no argument, and the record is passed through in `r3` because
/// each callee's own export declares `int param_1`.
pub unsafe fn d_ac_py_key_check_hip_attack(this: usize) -> u32 {
    DAcPyKey::at(this).set_unk_15(1);

    if DAcPyKey::at(this).unk_16() == 0 {
        // Starting an arc: the `+0x06` bit 1 must be set before latching.
        if d_ac_py_key_trigger_down(this) != 0 {
            DAcPyKey::at(this).set_unk_16(1);
            DAcPyKey::at(this).set_unk_14(0);
        }
    } else if d_ac_py_key_button_down(this) == 0 {
        // The `+0x04` bit 1 dropped: leave the arc without touching the count.
        DAcPyKey::at(this).set_unk_16(0);
    } else if platform::call1(W88_ARC_STEP_8005E840, this as u32) != 0 {
        let step = DAcPyKey::at(this).unk_14().wrapping_add(1);
        DAcPyKey::at(this).set_unk_14(step);
        if step > 3 {
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8005E3B0 - request a movement mode
// ---------------------------------------------------------------------------

/// Clears the mode's old bits/blocks, then raises bit `mode` of the `+0x12`
/// move mask.
///
/// # Original
/// - Ghidra: `FUN_8005E3B0` at `0x8005E3B0` (164 bytes)
/// - Symbol: `dAcPyKey_c::onStatus(unsigned short)`
/// - Evidence: `work/ghidra/main-gb/export/8005e3b0_FUN_8005e3b0.c`
///
/// # Arguments
/// - `this`: movement record.
/// - `mode`: action id `0..8`. `7` and `8` share the "stop" path, `3` and `4`
///   clear the opposite side's bit, `1` clears the two `0x4`/`0x8` bits and `0`
///   clears all six halfword fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005E460`/`0x8005E480`/`0x8005E4A0` and ORs one bit into `+0x12`.
///
/// # Safety
/// `this` must be a writable movement record.
///
/// # Confidence
/// high - the unsigned `mode - 7 > 1` test, the five call targets and the final
/// OR are literal; only the `0x8005E4A0` argument is inferred (`r3` still holds
/// the record).
pub unsafe fn d_ac_py_key_on_status(this: usize, mode: i32) {
    let mode_u = mode as u32;

    // `1 < mode - 7U`: true for everything except the stop ids 7 and 8.
    if mode_u.wrapping_sub(7) > 1 {
        match mode {
            3 => d_ac_py_key_off_status(this, 4),
            4 => d_ac_py_key_off_status(this, 3),
            0 => d_ac_py_key_clear_all_key(this),
            1 => d_ac_py_key_clear_cross_key(this),
            _ => {}
        }
    } else {
        d_ac_py_key_clear_all_key(this);
    }

    let bit = 1u32.wrapping_shl(mode_u & 0x1F) as u16;
    DAcPyKey::at(this).set_unk_12(DAcPyKey::at(this).unk_12() | bit);
}

// ---------------------------------------------------------------------------
// 0x8005E4E0 - low nibble of the `+0x06` halfword
// ---------------------------------------------------------------------------

/// Returns the low four bits of the `+0x06` halfword.
///
/// # Original
/// - Ghidra: `FUN_8005E4E0` at `0x8005E4E0` (12 bytes)
/// - Symbol: `dAcPyKey_c::triggerCross() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e4e0_FUN_8005e4e0.c`
///
/// # Arguments
/// - `this`: movement record.
///
/// # Returns
/// `*(this + 0x06) & 0xF`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x06` must be readable.
///
/// # Confidence
/// high - the offset and the mask are the whole body.
pub unsafe fn d_ac_py_key_trigger_cross(this: usize) -> u32 {
    DAcPyKey::at(this).unk_6() as u32 & 0xF
}

// ---------------------------------------------------------------------------
// 0x8005E590 - pick the `0x400` or `0x200` bit of `+0x06`
// ---------------------------------------------------------------------------

/// Returns bit `0x400` of `+0x06` when the slot's frame record reports state
/// `1`, and bit `0x200` otherwise.
///
/// # Original
/// - Ghidra: `FUN_8005E590` at `0x8005E590` (56 bytes)
/// - Symbol: `dAcPyKey_c::triggerOne() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e590_FUN_8005e590.c`
///
/// # Arguments
/// - `this`: movement record; word `+0x00` is the slot index.
///
/// # Returns
/// `0`, `0x200` or `0x400`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The frame array at [`W22_FRAME_ARRAY_80429F50`] and entry `+8` must be
/// readable. A slot index of `-1` wraps out of the array, exactly as the export
/// computes it; callers guard that case.
///
/// # Confidence
/// high - the `== 1` compare and the two masks are literal.
pub unsafe fn d_ac_py_key_trigger_one(this: usize) -> u32 {
    let frame_array = platform::read_u32(W22_FRAME_ARRAY_80429F50) as usize;
    let slot = DAcPyKeyC::at(this).unk_0() as isize;
    let link = (frame_array as isize + 4 + slot * 4) as usize;
    let entry = DAcPyKeyCLink::at(link).unk_0() as usize;

    if DAcPyKeyCEntry::at(entry).unk_8() == 1 {
        DAcPyKey::at(this).unk_6() as u32 & 0x400
    } else {
        DAcPyKey::at(this).unk_6() as u32 & 0x200
    }
}

// ---------------------------------------------------------------------------
// 0x8005E5D0 - pick the `0x400` or `0x200` bit of `+0x04`
// ---------------------------------------------------------------------------

/// Same choice as [`d_ac_py_key_trigger_one`], but reads the `+0x04` halfword instead of
/// `+0x06`.
///
/// # Original
/// - Ghidra: `FUN_8005E5D0` at `0x8005E5D0` (56 bytes)
/// - Symbol: `dAcPyKey_c::buttonOne() const`
/// - Evidence: `work/ghidra/main-gb/export/8005e5d0_FUN_8005e5d0.c`
///
/// # Arguments
/// - `this`: movement record; word `+0x00` is the slot index.
///
/// # Returns
/// `0`, `0x200` or `0x400`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The frame array at [`W22_FRAME_ARRAY_80429F50`] and entry `+8` must be
/// readable.
///
/// # Confidence
/// high - only the source halfword and the two masks appear in the body.
pub unsafe fn d_ac_py_key_button_one(this: usize) -> u32 {
    let frame_array = platform::read_u32(W22_FRAME_ARRAY_80429F50) as usize;
    let slot = DAcPyKeyC::at(this).unk_0() as isize;
    let link = (frame_array as isize + 4 + slot * 4) as usize;
    let entry = DAcPyKeyCLink::at(link).unk_0() as usize;

    if DAcPyKeyCEntry::at(entry).unk_8() == 1 {
        DAcPyKey::at(this).unk_4() as u32 & 0x400
    } else {
        DAcPyKey::at(this).unk_4() as u32 & 0x200
    }
}

// ---------------------------------------------------------------------------
// 0x8005E630 - latch `+0x19` when the `+0x06` bit is present
// ---------------------------------------------------------------------------

/// Writes `1` to `+0x19` when [`d_ac_py_key_trigger_one`] reports a set bit, and returns
/// that predicate.
///
/// # Original
/// - Ghidra: `FUN_8005E630` at `0x8005E630` (72 bytes)
/// - Symbol: `dAcPyKey_c::triggerEat()`
/// - Evidence: `work/ghidra/main-gb/export/8005e630_FUN_8005e630.c`
///
/// # Arguments
/// - `this`: movement record.
///
/// # Returns
/// `1` when the bit was set, `0` otherwise.
///
/// # Side effects
/// Conditionally writes `+0x19`.
///
/// # Safety
/// `this` must be readable and `+0x19` writable.
///
/// # Confidence
/// medium - the store and the return are literal; the export prints
/// `0x8005E590` with no argument and the record is forwarded in `r3`.
pub unsafe fn d_ac_py_key_trigger_eat(this: usize) -> u32 {
    let present = d_ac_py_key_trigger_one(this);
    if present != 0 {
        DAcPyKey::at(this).set_unk_19(1);
    }
    (present != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x8005E690 - latch `+0x19` when the `+0x04` bit is present
// ---------------------------------------------------------------------------

/// Twin of [`d_ac_py_key_trigger_eat`] for the neighbouring thunk.
///
/// # Original
/// - Ghidra: `FUN_8005E690` at `0x8005E690` (72 bytes)
/// - Symbol: `dAcPyKey_c::triggerFire()`
/// - Evidence: `work/ghidra/main-gb/export/8005e690_FUN_8005e690.c`
///
/// # Arguments
/// - `this`: movement record.
///
/// # Returns
/// `1` when the tested bit was set, `0` otherwise.
///
/// # Side effects
/// Conditionally writes `+0x19`.
///
/// # Safety
/// `this` must be readable and `+0x19` writable.
///
/// # Confidence
/// medium - the export types this wrapper's callee `0x8005E590` even though the
/// adjacent thunk `0x8005E680` jumps to `0x8005E5D0`; the body keeps the callee
/// the C prints rather than guessing which halfword was meant.
pub unsafe fn d_ac_py_key_trigger_fire(this: usize) -> u32 {
    let present = d_ac_py_key_trigger_one(this);
    if present != 0 {
        DAcPyKey::at(this).set_unk_19(1);
    }
    (present != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x8005DFD0 - clear the mixed word/halfword record
// ---------------------------------------------------------------------------

/// Zeroes the record's `u32` at `+0` and its five `u16` fields at `+4`, `+6`,
/// `+12`, `+14` and `+16`.
///
/// The two bytes at `+8..+11` are untouched, so the record is not simply a
/// 20-byte clear.
///
/// # Original
/// - Ghidra: `FUN_8005DFD0` at `0x8005DFD0` (32 bytes)
/// - Symbol: `dAcPyKey_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005dfd0_FUN_8005dfd0.c`
///
/// # Arguments
/// - `record`: writable record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six stores.
///
/// # Safety
/// `record + 0x12` must be writable.
///
/// # Confidence
/// high - the offsets and widths are literal.
pub unsafe fn d_ac_py_key_ctor(record: usize) {
    DAcPyKeyCRecord::at(record).set_unk_0(0);
    DAcPyKeyCRecord::at(record).set_unk_4(0);
    DAcPyKeyCRecord::at(record).set_unk_6(0);
    DAcPyKeyCRecord::at(record).set_unk_c(0);
    DAcPyKeyCRecord::at(record).set_unk_e(0);
    DAcPyKeyCRecord::at(record).set_unk_10(0);
}

// ---------------------------------------------------------------------------
// 0x8005DFF0 - conditional free helper
// ---------------------------------------------------------------------------

/// Frees `value` when it is non-null and `release` is positive.
///
/// # Original
/// - Ghidra: `FUN_8005DFF0` at `0x8005DFF0` (64 bytes)
/// - Symbol: `dAcPyKey_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8005dff0_FUN_8005dff0.c`
///
/// # Arguments
/// - `value`: object to free; returned unchanged.
/// - `release`: when `> 0`, `0x802B9280(value)` is called.
///
/// # Returns
/// `value`.
///
/// # Side effects
/// May free `value`.
///
/// # Safety
/// `value` must be null or a live allocation.
///
/// # Confidence
/// medium - both guards and the free call are literal; the free argument is
/// dropped by Ghidra and is passed as `value`.
pub unsafe fn d_ac_py_key_dtor(value: u32, release: i32) -> u32 {
    if value != 0 && release > 0 {
        platform::call1(W91_FREE_802B9280, value);
    }
    value
}

// ---------------------------------------------------------------------------
// 0x8005E030 - store -1
// ---------------------------------------------------------------------------

/// Stores `0xFFFFFFFF` in the record's first word.
///
/// # Original
/// - Ghidra: `FUN_8005E030` at `0x8005E030` (12 bytes)
/// - Symbol: `dAcPyKey_c::init()`
/// - Evidence: `work/ghidra/main-gb/export/8005e030_FUN_8005e030.c`
///
/// # Arguments
/// - `record`: writable record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `record` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn d_ac_py_key_init(record: usize) {
    DAcPyKeyCRecord::at(record).set_unk_0(0xFFFF_FFFF);
}

// ---------------------------------------------------------------------------
// 0x8005E620 - thunk: the `0x400`/`0x200` bit of `+0x06`
// ---------------------------------------------------------------------------

/// Tail-jump to [`d_ac_py_key_trigger_one`]: returns bit `0x400` of the `+0x06` halfword
/// when the slot's frame record reports state `1`, and bit `0x200` otherwise.
///
/// # Original
/// - Ghidra: `thunk_FUN_8005e590` at `0x8005E620` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005e620_thunk_FUN_8005e590.c`
///
/// # Arguments
/// - `this`: movement record; word `+0x00` is the slot index.
///
/// # Returns
/// `0`, `0x200` or `0x400`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The frame array at [`W22_FRAME_ARRAY_80429F50`] and entry `+8` must be
/// readable.
///
/// # Confidence
/// high - the export names the target and reproduces the same two masks.
///
/// Symbol: `dAcPyKey_c::triggerAttack() const`
pub unsafe fn d_ac_py_key_trigger_attack(this: usize) -> u32 {
    let frame_array = platform::read_u32(W22_FRAME_ARRAY_80429F50) as usize;
    let slot = DAcPyKeyC::at(this).unk_0() as isize;
    let link = (frame_array as isize + 4 + slot * 4) as usize;
    let entry = DAcPyKeyCLink::at(link).unk_0() as usize;

    if DAcPyKeyCEntry::at(entry).unk_8() == 1 {
        DAcPyKey::at(this).unk_6() as u32 & 0x400
    } else {
        DAcPyKey::at(this).unk_6() as u32 & 0x200
    }
}

// ---------------------------------------------------------------------------
// 0x8005E680 - thunk: the `0x400`/`0x200` bit of `+0x04`
// ---------------------------------------------------------------------------

/// Tail-jump to [`d_ac_py_key_button_one`]: same choice as [`d_ac_py_key_trigger_attack`], but reads the
/// `+0x04` halfword instead of `+0x06`.
///
/// # Original
/// - Ghidra: `thunk_FUN_8005e5d0` at `0x8005E680` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005e680_thunk_FUN_8005e5d0.c`
///
/// # Arguments
/// - `this`: movement record; word `+0x00` is the slot index.
///
/// # Returns
/// `0`, `0x200` or `0x400`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The frame array at [`W22_FRAME_ARRAY_80429F50`] and entry `+8` must be
/// readable.
///
/// # Confidence
/// high - the export names the target and reproduces the same two masks.
///
/// Symbol: `dAcPyKey_c::buttonCarry() const`
pub unsafe fn d_ac_py_key_button_carry(this: usize) -> u32 {
    let frame_array = platform::read_u32(W22_FRAME_ARRAY_80429F50) as usize;
    let slot = DAcPyKeyC::at(this).unk_0() as isize;
    let link = (frame_array as isize + 4 + slot * 4) as usize;
    let entry = DAcPyKeyCLink::at(link).unk_0() as usize;

    if DAcPyKeyCEntry::at(entry).unk_8() == 1 {
        DAcPyKey::at(this).unk_4() as u32 & 0x400
    } else {
        DAcPyKey::at(this).unk_4() as u32 & 0x200
    }
}

// ---------------------------------------------------------------------------
// 0x8005E040 - push one sample into both per-slot history windows
// ---------------------------------------------------------------------------

/// The player's whole button update, once a frame: reads the remote into `+0x04`
/// (forced to nothing while bit 0 of `+0x12` is set), derives the newly pressed
/// buttons and advances the two ten-word history windows.
///
/// The record starts by shifting the previous sample pair at `+0x04`/`+0x06`
/// into `+0x08`/`+0x0A`. With a valid slot id at `+0x00`, the flag halfword at
/// `+0x12` selects the new sample: `1` clears both words, `0x80` ORs the mask
/// words at `+0x0C`/`+0x0E`, `0x100` stores `4`, and the default reads the
/// slot's frame object `+0x14`/`+0x1C`. Bit `0x40` re-arms the ten-frame
/// countdown; the `+0x18`/`+0x17` display bytes follow the `0x80`/`0x100`
/// states; then both windows shift one word and the freshly computed samples
/// from [`d_ac_py_key_trigger_two`] / [`d_ac_py_key_button_jump`] become their first entries.
///
/// The windows are `10` words each with a `40`-byte stride: entries
/// `0x09..0x12` and `0x31..0x3A` of the slot block.
///
/// # Original
/// - Ghidra: `FUN_8005E040` at `0x8005E040` (624 bytes)
/// - Symbol: `dAcPyKey_c::update()`
/// - Evidence: `work/ghidra/main-gb/export/8005e040_FUN_8005e040.c`
///
/// # Arguments
/// - `record`: history record holding the slot id at `+0x00` and both windows.
///
/// # Returns
/// Nothing. A record with `+0x00 == -1` only performs the two header copies.
///
/// # Side effects
/// Up to twenty-two word writes plus the two callee results stored into the
/// windows.
///
/// # Safety
/// `record` must be a valid record and, when the slot id is valid, the frame
/// array at [`W22_FRAME_ARRAY_80429F50`] must resolve to a live frame object
/// with `+0x14`, `+0x1C` and `+0x8C`.
///
/// # Confidence
/// medium - every flag bit, store and the two callee results are literal; the
/// window lengths and the `10`-word stride are read off the twenty shift pairs,
/// and the `+0x14`/`+0x1C`/`+0x8C` frame fields are inferred from this use.
pub unsafe fn d_ac_py_key_update(record: usize) {
    let previous = DAcPyKeyCRecord::at(record).unk_4();
    DAcPyKeyCRecord::at(record).set_unk_8(previous);
    let second = DAcPyKeyCRecord::at(record).unk_6();
    DAcPyKeyCRecord::at(record).set_unk_a(second);

    if (DAcPyKeyCRecord::at(record).unk_0()) as i32 == -1 {
        DAcPyKeyCRecord::at(record).set_unk_4(0);
        DAcPyKeyCRecord::at(record).set_unk_6(0);
        return;
    }

    let flags = DAcPyKeyCRecord::at(record).unk_12();
    if flags & 1 != 0 {
        DAcPyKeyCRecord::at(record).set_unk_4(0);
        DAcPyKeyCRecord::at(record).set_unk_6(0);
    } else if flags & 0x80 != 0 {
        let bits = DAcPyKeyCRecord::at(record).unk_c() | DAcPyKeyCRecord::at(record).unk_e();
        DAcPyKeyCRecord::at(record).set_unk_4(bits);
        DAcPyKeyCRecord::at(record).set_unk_6(bits & !previous);
    } else if flags & 0x100 != 0 {
        DAcPyKeyCRecord::at(record).set_unk_4(4);
        DAcPyKeyCRecord::at(record).set_unk_6(0);
    } else {
        let frame = frame_object((DAcPyKeyCRecord::at(record).unk_0()) as i32);
        DAcPyKeyCRecord::at(record).set_unk_4(ActUnk8005e040FrameView::at(frame as usize).unk_14() as u16);
        DAcPyKeyCRecord::at(record).set_unk_6(ActUnk8005e040FrameView::at(frame as usize).unk_1c() as u16);
        if flags & 2 != 0 {
            d_ac_py_key_clear_cross_key(record);
        }
    }

    if DAcPyKeyCRecord::at(record).unk_12() & 0x40 != 0 {
        d_ac_py_key_off_status(record, 6);
        DAcPyKeyCRecord::at(record).set_unk_1c(10);
    }
    let countdown = DAcPyKeyCRecord::at(record).unk_1c();
    if countdown != 0 {
        DAcPyKeyCRecord::at(record).set_unk_1c(countdown - 1);
    }

    let flags = DAcPyKeyCRecord::at(record).unk_12();
    DAcPyKeyCRecord::at(record).set_unk_18(0);
    DAcPyKeyCRecord::at(record).set_unk_17(0);
    if flags & 1 == 0 && flags & 0x100 == 0 {
        if flags & 0x80 != 0 {
            let value = DAcPyKeyCRecord::at(record).unk_10() as u8;
            DAcPyKeyCRecord::at(record).set_unk_18(value);
            DAcPyKeyCRecord::at(record).set_unk_17(value);
        } else if DAcPyKeyCRecord::at(record).unk_1c() == 0
            && platform::read_u8(frame_object((DAcPyKeyCRecord::at(record).unk_0()) as i32) + 0x8C) != 0
        {
            DAcPyKeyCRecord::at(record).set_unk_18(1);
            DAcPyKeyCRecord::at(record).set_unk_17(1);
        }
    }

    if DAcPyKeyCRecord::at(record).unk_15() == 0 {
        DAcPyKeyCRecord::at(record).set_unk_16(0);
        DAcPyKeyCRecord::at(record).set_unk_14(0);
    }

    let slot = (DAcPyKeyCRecord::at(record).unk_0()) as i32 as usize;
    DAcPyKeyCRecord::at(record).set_unk_15(0);
    let base = record + slot * 40;
    // `0x8005E1E8..0x8005E274`: both histories move up one word, from the top
    // down (0x48 <- 0x44 first), alternating between the two windows. Going
    // bottom-up instead copies one value through the whole window.
    for word in (0x0A..=0x12).rev() {
        let value = platform::read_u32(base + (word - 1) * 4);
        platform::write_u32(base + word * 4, value);
        let value = platform::read_u32(base + (word + 0x27) * 4);
        platform::write_u32(base + (word + 0x28) * 4, value);
    }
    // `bl 0x8005E6E0` with r3 = the record.
    let fresh = platform::call1(0x8005_E6E0, record as u32);
    platform::write_u32(base + 9 * 4, fresh);
    let fresh_alt = d_ac_py_key_button_jump(record);
    platform::write_u32(base + 0x31 * 4, fresh_alt);

    DAcPyKeyCRecord::at(record).set_unk_e(0);
    DAcPyKeyCRecord::at(record).set_unk_10(0);
}
