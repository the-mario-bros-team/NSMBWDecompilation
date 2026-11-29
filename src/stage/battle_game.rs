//! `daBattleGame_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Queues the water-bubble "finished" message when exactly one player remains.
///
/// # Original
/// - Ghidra: `FUN_8064bcd0` at `0x8064bcd0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064bcd0_FUN_8064bcd0.c`
///
/// # Arguments
/// * `this` - water-bubble actor; message interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the `0x8042A440` manager's vtable slot `+0x10`, and when the result
/// is exactly `1` (its `countLeadingZeros(value - 1)` is `>= 32`) sets bits
/// `0`/`3` of `0x80429CF8` and sends `0x80828050` to the `+0x394` interface.
///
/// # Safety
/// The manager pointer at `0x8042A440` and the interface at `+0x394` must be
/// valid.
///
/// # Confidence
/// medium - the count-leading-zeros test is literal; its player-count meaning
/// is `// inferred:` from the surrounding wager code.
pub unsafe fn fn_8064bcd0(this: usize) {
    let vtable = platform::read_u32(0x8042_A440) as usize;
    let value = call0_ret(platform::read_u32(vtable + 0x10) as usize) as i32;
    // observed: Ghidra spells the test `countLeadingZeros(value - 1) >> 5`.
    if value.wrapping_sub(1).leading_zeros() >> 5 != 0 {
        platform::write_u32(0x8042_9CF8, platform::read_u32(0x8042_9CF8) | 9);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_8050));
    }
}

/// Counts down the two water-bubble timers and fires their side effects.
///
/// # Original
/// - Ghidra: `FUN_8064bd80` at `0x8064bd80` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064bd80_FUN_8064bd80.c`
///
/// # Arguments
/// * `this` - water-bubble actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D8`/`+0x3D4`, calls [`fn_8064bc60`] when `+0x3D8` reaches
/// `1`, and when `+0x3D4` reaches `1` clears the `0x80429CF8` bits `0`/`3`,
/// resets `0x80429D40 + 0x3C` and calls `0x8005CA50`.
///
/// # Safety
/// `this + 0x3D4..0x3DC` must be writable and the globals initialised.
///
/// # Confidence
/// high - all four guards, both globals and the call are literal.
pub unsafe fn fn_8064bd80(this: usize) {
    if platform::read_i32(this + 0x3D8) != 0 {
        platform::write_i32(this + 0x3D8, platform::read_i32(this + 0x3D8) - 1);
    }
    if platform::read_i32(this + 0x3D8) == 1 {
        fn_8064bc60(this);
    }
    if platform::read_i32(this + 0x3D4) != 0 {
        platform::write_i32(this + 0x3D4, platform::read_i32(this + 0x3D4) - 1);
    }
    if platform::read_i32(this + 0x3D4) == 1 {
        abi_call2!(0x8005_CA50, platform::read_u32(0x8042_9C94), 0);
        platform::write_u32(0x8042_9CF8, platform::read_u32(0x8042_9CF8) & 0xF6);
        let manager = platform::read_u32(0x8042_9D40) as usize;
        platform::write_u32(manager + 0x3C, 0);
    }
}
