//! `daNextGotoBlock_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Destroys and optionally frees a `0x8016A740`-based object.
///
/// # Original
/// - Ghidra: `FUN_80701530` at `0x80701530` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701530_FUN_80701530.c`
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x800671B0(object, 0)` and, when `free > 0`, `0x80162920(object)`.
///
/// # Safety
/// `object` must be a live object of this class or null.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn fn_80701530(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_71B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Runs the four-slot player pickup scan for the shared `0x80429C94` gate.
///
/// Returns immediately when `[0x80429C94] + 0x58` is set. The scan then runs
/// only when the pad count `+0x354` is zero or either masked input word at
/// `[0x8042A078]` matches `+0x358`/`+0x35C`. For each of the four slots whose
/// `+0x40E` byte is `1`: in the "free" mode (`+0x413 == 0`) the slot handle at
/// `+0x3E0` gated by `0x8005FB90(slot)` receives `0x80052EF0(handle, +0x412, 10,
/// +0x3F0)`; in the other mode `0x8005F900(slot)` and `0x80051E70(handle)` must
/// both be non-zero, the first qualifying slot is latched into `+0x80`, cue
/// `(3,0,2,5)` is pushed, the handle gets `0x80052080(handle, &(+0xAC - 64.0),
/// 0x80803F04)`, `+0x5C` is set and the slot byte is cleared.
///
/// # Original
/// - Ghidra: `FUN_80701390` at `0x80701390` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701390_FUN_80701390.c`
///
/// # Arguments
/// * `player` - the actor whose four item slots are scanned; pad count
///   `+0x354`, input words `+0x358`/`+0x35C`, mode byte `+0x413`, height
///   `+0xAC`, slot bytes `+0x40E + slot`, slot handles `+0x3E0 + slot * 4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x40E + slot`, the gate's `+0x80`/`+0x5C`, and calls `0x8005FB90`,
/// `0x8005F900`, `0x80051E70`, `0x80052EF0`, `0x80102260` and `0x80052080`.
///
/// # Safety
/// The object must be live; `[0x80429C94]`, `[0x80429FC0]` and `[0x8042A078]`
/// must be initialised pointers, and every handle returned by the two lookups
/// must be a live actor.
///
/// # Confidence
/// medium - all offsets, the `0x58` gate, the `64.0` height constant
/// (`0x807CC528`), the `0x80803F04` argument address and the four-slot loop are
/// literal, but the receiver is recovered from `_savegpr_23` (`0x802DCD60`),
/// which preserves `r3` and is not a semantic call, so the export's `void
/// FUN_80701390(void)` under-reports one argument; `0x80051E70` also takes the
/// live `r3` handle although its export prints no parameters.
pub unsafe fn fn_80701390(player: usize) {
    let gate = ptr_at(0x8042_9C94);
    if platform::read_u32(gate + 0x58) != 0 {
        return;
    }

    // observed: `[0x8042A078]` is a pointer to the two input-mask words.
    let mut active = platform::read_u16(player + 0x354) == 0;
    if !active {
        let input = ptr_at(0x8042_A078);
        let pressed = (platform::read_u32(input + 4) & platform::read_u32(player + 0x35C))
            | (platform::read_u32(input) & platform::read_u32(player + 0x358));
        active = pressed != 0;
    }
    if !active {
        return;
    }

    for slot in 0..4usize {
        if platform::read_u8(player + slot + 0x40E) != 1 {
            continue;
        }

        if platform::read_u8(player + 0x413) == 0 {
            if platform::read_u32(player + slot * 4 + 0x3E0) != 0 {
                let handle = abi_call1!(0x8005_FB90, slot as u32) as usize;
                if handle != 0 {
                    abi_call4!(
                        0x8005_2EF0,
                        handle as u32,
                        platform::read_u8(player + 0x412) as u32,
                        10,
                        platform::read_u32(player + 0x3F0)
                    );
                }
            }
        } else {
            if platform::read_u8(ptr_at(0x8042_9FC0) + 0x18) != 0 {
                break;
            }
            let handle = abi_call1!(0x8005_F900, slot as u32) as usize;
            if handle != 0 && abi_call1!(0x8005_1E70, handle as u32) != 0 {
                if platform::read_i32(gate + 0x80) < 0 {
                    platform::write_u32(gate + 0x80, slot as u32);
                    abi_call4!(0x8010_2260, 3, 0, 2, 5);
                }
                // observed: `0x807CC528` is 64.0, subtracted from the slot height.
                let mut height = crate::platform::GuestLocal::new( [platform::read_f32(player + 0xAC) - 64.0f32]);
                abi_call3!(
                    0x8005_2080,
                    handle as u32,
                    height.as_mut_ptr() as u32,
                    crate::platform::rel(0x8080_3F04u32)
                );
                platform::write_u32(gate + 0x5C, 1);
                platform::write_u8(player + slot + 0x40E, 0);
            }
        }
    }
}
