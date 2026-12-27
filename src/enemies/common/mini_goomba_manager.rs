//! `dBeansKuriboMng_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80076DC0
// ---------------------------------------------------------------------------

/// Finds the `n`-th entry of one kind in a stage map object and flags its slot.
///
/// The map object keeps 100 entry ids at `+0x190` (bytes), 100 entry values at
/// `+0x000` (words) and a per-slot `u16` at `+0x1F8`. The first call for a slot
/// resolves the kind to a `u16` through `0x800B2EE0` and caches it; later calls
/// count how many entries of that kind precede `index`. When `index` is the
/// cached ordinal and the entry word matches `index` the slot state byte
/// (`+0x1F4 + slot`) moves to `2` and the call reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80076dc0` at `0x80076DC0` (496 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80076dc0_FUN_80076dc0.c`
/// - observed: the `3 < param_3` guard, the `+0x1F4` state byte, the
///   `FUN_800b2ee0(param_3)` ordinal, the `0x1F8` `u16` cache, the unrolled
///   four-at-a-time scan of `+0x190`/`+0x000` bounded by `iVar7 = 0x19`, and
///   `return 1` / `return 0`.
///
/// # Arguments
/// - `this`: stage map object.
/// - `index`: entry value to match against the `+0x000` word table.
/// - `kind`: entry kind; values `0..3` are rejected.
/// - `_arg4`: unused by the original (it is only forwarded to the callee
///   boundary and never read here).
/// - `slot`: unit slot selecting the `+0x1F4`/`+0x1F8` arrays (the caller in
///   `0x8007E860` walks three of them).
///
/// # Returns
/// `1` when the entry was found and the slot flagged, `0` otherwise.
///
/// # Side effects
/// Writes the slot state byte and the cached ordinal.
///
/// # Safety
/// `this` must be writable through `+0x1F8` and readable through `+0x190`.
///
/// # Confidence
/// high - the scan bound, both tables, the state byte and both returns are
/// literal; only the "kind to ordinal" meaning of `0x800B2EE0` is inferred.
pub unsafe fn d_beans_kuribo_mng_get_beans_kuribo_randam_info(
    this: usize,
    index: i32,
    kind: i32,
    _arg4: u32,
    slot: u8,
) -> u32 {
    if kind <= 3 {
        return 0;
    }
    let signed_slot = slot as i8 as i32 as u32;
    let slot_state = (this as u32).wrapping_add(signed_slot).wrapping_add(0x1f4) as usize;
    let ordinal_addr = (this as u32)
        .wrapping_add(signed_slot << 1)
        .wrapping_add(0x1f8) as usize;
    if read_u8(slot_state) == 0 {
        let ordinal = platform::call1(0x800B_2EE0, kind as u32) as u16;
        write_u16(ordinal_addr, ordinal);
        write_u8(slot_state, 1);
    }
    if read_u8(slot_state) != 1 {
        return 0;
    }
    let wanted = read_u16(ordinal_addr) as i16;
    let mut seen: i16 = 0;
    for entry in 0..100usize {
        if slot as i32 == read_u8(this + entry + 0x190) as i32 {
            if seen == wanted && index == read_i32(this + entry * 4) {
                write_u8(slot_state, 2);
                return 1;
            }
            seen += 1;
        }
    }
    0
}
