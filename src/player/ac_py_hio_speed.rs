//! `dAcPy_HIO_Speed_c`: 3 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005D7E0 - acquire: construct below two, then bump the counter
// ---------------------------------------------------------------------------

/// Bumps the manager counter at `0x80429C98`, constructing the manager first
/// while the counter is below two.
///
/// # Original
/// - Ghidra: `FUN_8005D7E0` at `0x8005D7E0` (72 bytes)
/// - Symbol: `dAcPy_HIO_Speed_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005d7e0_FUN_8005d7e0.c`
///
/// # Arguments
/// - `value`: returned unchanged; the export never reads it.
///
/// # Returns
/// `value`.
///
/// # Side effects
/// May call the constructor `0x8005D880` and increments the counter word.
///
/// # Safety
/// None beyond the constructor's own requirements.
///
/// # Confidence
/// medium - the compare, the call and the increment are literal; the counter
/// is inferred to be a reference count from the matching release
/// [`d_ac_py_hio_speed_dtor`].
pub unsafe fn d_ac_py_hio_speed_ctor(value: u32) -> u32 {
    // observed: `0x8005D880` takes `this` in r3 and the count in r4 (it
    // indexes a 0xF0-byte table at 0x80354C30 by it).
    let count = platform::read_i32(W91_REFCOUNT_80429C98);
    if count < 2 {
        platform::call2(0x8005_D880, value, count as u32);
    }
    let count = platform::read_i32(W91_REFCOUNT_80429C98);
    platform::write_i32(W91_REFCOUNT_80429C98, count + 1);
    value
}

// ---------------------------------------------------------------------------
// 0x8005D830 - release: decrement and free when asked
// ---------------------------------------------------------------------------

/// Decrements the manager counter and frees `value` when `release` is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_8005D830` at `0x8005D830` (76 bytes)
/// - Symbol: `dAcPy_HIO_Speed_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8005d830_FUN_8005d830.c`
///
/// # Arguments
/// - `value`: object to release; returned unchanged.
/// - `release`: when `> 0`, `0x802B9280(value)` is called.
///
/// # Returns
/// `value`.
///
/// # Side effects
/// Decrements `0x80429C98` and may free `value`.
///
/// # Safety
/// `value` must be null or an allocation owned by this manager.
///
/// # Confidence
/// medium - the null guard, the decrement and the `release > 0` test are
/// literal; the argument of the free call is dropped by Ghidra and is passed
/// as `value`, the only live candidate.
pub unsafe fn d_ac_py_hio_speed_dtor(value: u32, release: i32) -> u32 {
    if value != 0 {
        let count = platform::read_i32(W91_REFCOUNT_80429C98);
        platform::write_i32(W91_REFCOUNT_80429C98, count - 1);
        if release > 0 {
            platform::call1(W91_FREE_802B9280, value);
        }
    }
    value
}

// ---------------------------------------------------------------------------
// 0x8005D880 - copy one of the two 0xF0-byte frame records
// ---------------------------------------------------------------------------

/// Copies record `index` of the two `0xF0`-byte frame records at
/// `0x80354C30` into `dst`, word for word.
///
/// The export expands all sixty words
/// because of store scheduling; the source and destination are contiguous.
///
/// # Original
/// - Ghidra: `FUN_8005D880` at `0x8005D880` (628 bytes)
/// - Symbol: `dAcPy_HIO_Speed_c::init(int)`
/// - Evidence: `work/ghidra/main-gb/export/8005d880_FUN_8005d880.c`
///
/// # Arguments
/// - `dst`: destination of `0xF0` bytes. The export takes it from the first
///   half of the outlined-prologue pair.
/// - `index`: record selector; only `0` and `1` are accepted.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sixty word writes into `dst`.
///
/// # Safety
/// `dst` must be `0xF0` writable bytes and `index < 2`.
///
/// # Confidence
/// medium - the guard and the sixty-word block are literal; the argument order
/// comes from the outlined-prologue pair, where the pointer is the high half
/// and the index the low half.
pub unsafe fn d_ac_py_hio_speed_init(dst: usize, index: u32) {
    if index as i32 >= 2 {
        return;
    }
    let src = (W98_FRAME_RECORDS_80354C30 as u32).wrapping_add(index.wrapping_mul(0xF0)) as usize;
    let mut word = 0usize;
    while word < 0x3C {
        platform::write_u32(dst + word * 4, platform::read_u32(src + word * 4));
        word += 1;
    }
}
