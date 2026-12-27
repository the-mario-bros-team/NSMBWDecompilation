//! `BigPileMng_c`: 5 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{BigPileMng};
use crate::ui::hud::*;


/// Inserts a value into the first empty slot of the twelve-slot table.
///
/// When the count at `+0x04` is `0` the manager word at `+0x08` is published
/// first. The first zero entry in `+0x0C..+0x38` receives `value`, the count is
/// incremented, and `1` is returned. A count above `0xC` or a full table
/// returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8001f6c0` at `0x8001F6C0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f6c0_FUN_8001f6c0.c`
///
/// # Arguments
/// - `this`: twelve-slot table; count at `+0x04`, manager word at `+0x08`.
/// - `value`: entry to insert.
///
/// # Returns
/// `1` when inserted, `0` when the table is unusable or full.
///
/// # Side effects
/// Writes one slot and the count, and may publish the manager word.
///
/// # Safety
/// `this` must be writable through `+0x38`.
///
/// # Confidence
/// high - the bound check, first-zero search and count update are literal.
pub unsafe fn big_pile_mng_entry(this: usize, value: u32) -> u32 {
    let big_pile_mng = BigPileMng::at(this);
    if big_pile_mng.unk_4() > 0xC {
        return 0;
    }
    if big_pile_mng.unk_4() == 0 {
        big_pile_mng.set_unk_8(platform::read_u32(SDA_BASE - 0x5480));
    }
    let mut index = 0usize;
    while index < 0xC {
        let slot = this + BigPileMng::OFFSET_UNK_C + index * 4;
        if platform::read_u32(slot) == 0 {
            platform::write_u32(slot, value);
            let count = big_pile_mng.unk_4();
            big_pile_mng.set_unk_4(count + 1);
            return 1;
        }
        index += 1;
    }
    0
}

/// Removes every occurrence of a value from the twelve-slot table.
///
/// Each matching entry is zeroed and the count is decremented; when the count
/// drops below one the byte at `+0x00` is cleared.
///
/// # Original
/// - Ghidra: `FUN_8001f740` at `0x8001F740` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f740_FUN_8001f740.c`
///
/// # Arguments
/// - `this`: twelve-slot table with its count at `+0x04`.
/// - `value`: entry to remove.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes matching slots, updates the count and may clear `+0x00`.
///
/// # Safety
/// `this` must be writable through `+0x38`.
///
/// # Confidence
/// high - the three-by-four unrolled comparisons reduce to twelve literal
/// slot tests.
pub unsafe fn big_pile_mng_remove(this: usize, value: u32) {
    let big_pile_mng = BigPileMng::at(this);
    let mut index = 0usize;
    while index < 0xC {
        let slot = this + BigPileMng::OFFSET_UNK_C + index * 4;
        if platform::read_u32(slot) == value {
            platform::write_u32(slot, 0);
            let count = big_pile_mng.unk_4() - 1;
            big_pile_mng.set_unk_4(count);
            if count < 1 {
                big_pile_mng.set_unk_0(0);
            }
        }
        index += 1;
    }
}

/// Probes every non-empty slot and publishes the manager word.
///
/// For each of the twelve entries, the entry's `+0x60` object is asked through
/// virtual slot `+0x280`. A non-zero answer publishes `SDA_BASE - 0x5480` at
/// `+0x08` and sets the byte at `+0x00` to `1`.
///
/// # Original
/// - Ghidra: `FUN_8001f800` at `0x8001F800` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f800_FUN_8001f800.c`
///
/// # Arguments
/// - `this`: twelve-slot table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to twelve virtual calls; may write `+0x00` and `+0x08`.
///
/// # Safety
/// Each non-null slot must be a live object with a `+0x60` vtable pointer.
///
/// # Confidence
/// medium - the loop and stores are literal; the meaning of slot `+0x280` and of
/// the global at `SDA_BASE - 0x5480` is inferred.
pub unsafe fn big_pile_mng_wait(this: usize) {
    let mut index = 0usize;
    // observed: only r3 is set before each `bctrl`, so from the second probe on
    // r4 is what the previous probe left there (the first sees the caller's).
    let mut leftover_r4: Option<u32> = None;
    while index < 0xC {
        let slot = crate::game::layouts::RecBigPileMngWaitThis::at(this as usize).unk_c(index) as usize;
        if slot != 0 {
            let probe = vtable_method(slot, 0x60, 0x280);
            // observed: r3 = the slot's object at the `bctrl`.
            let result = match leftover_r4 {
                Some(r4) => platform::call_registers(probe, &[p32(slot), r4], &[]),
                None => platform::call_registers(probe, &[p32(slot)], &[]),
            }
            .expect("+0x280 probe");
            leftover_r4 = Some(result.r4);
            if result.r3 != 0 {
                BigPileMng::at(this).set_unk_8(platform::read_u32(SDA_BASE - 0x5480));
                BigPileMng::at(this).set_unk_0(1);
            }
        }
        index += 1;
    }
}

/// Releases every populated slot of the twelve-entry scene table.
///
/// Walks the twelve object slots at `+0x0C..+0x38` and calls the per-scene
/// release body `0x80020100` on each non-null entry.
///
/// # Original
/// - Ghidra: `FUN_8001f8a0` at `0x8001F8A0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f8a0_FUN_8001f8a0.c`
///
/// # Arguments
/// - `this`: twelve-slot scene table; entries at `+0x0C..+0x38`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to twelve indirect calls; each callee releases its scene object.
///
/// # Safety
/// Every non-null slot must be a scene object accepted by `0x80020100`.
///
/// # Confidence
/// medium - the loop, the four-byte stride and the null test are literal.
/// Ghidra prints the call with no operands, but `0x80020100`'s own export takes
/// one object pointer and the slot is the only live operand at the call site,
/// so it is passed as `r3`; the same twelve-slot table is used by
/// [`big_pile_mng_entry`] and [`big_pile_mng_wait`].
pub unsafe fn big_pile_mng_move(this: usize) {
    let mut index = 0usize;
    while index < 0xC {
        let scene = crate::game::layouts::RecBigPileMngMoveThis::at(this as usize).unk_c(index) as usize;
        if scene != 0 {
            platform::call1(FN_80020100, p32(scene));
        }
        index += 1;
    }
}

/// Releases a record array and returns the array pointer.
///
/// When the pointer is non-null and the count is positive the body forwards both
/// operands to `0x802B9280`; the pointer is returned in every case so the caller
/// can chain the call into a constructor or destructor.
///
/// # Original
/// - Ghidra: `FUN_80020850` at `0x80020850` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020850_FUN_80020850.c`
///
/// # Arguments
/// - `this`: array pointer, returned unchanged.
/// - `count`: element count; the release only runs when it is positive.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May release `count` elements through `0x802B9280`.
///
/// # Safety
/// `this` must be the base of a `count`-element array accepted by `0x802B9280`.
///
/// # Confidence
/// medium - both guards, the register-preserved return value and the two call
/// operands (`r3`/`r4`) are literal; the callee's element size is outside this
/// lane, so only the two operands are recorded.
pub unsafe fn big_pile_mng_destruct(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call2(FN_802B9280, p32(this), count as u32);
    }
    this
}
