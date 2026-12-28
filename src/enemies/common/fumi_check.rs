//! `dEnFumiCheck_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800A2870
// ---------------------------------------------------------------------------

/// Depth test of a stomp: decides whether the player is shallow enough over the
/// enemy. Twice the overlap is compared with the table at `0x802F07C0`, by row
/// (second row: falling) and player size.
///
/// The body is a four-stage filter. First the `*(context + 8)` object's vtable
/// `+0x0C` slot is asked to handle the request with the `0x28`-byte scratch
/// block, the word at `*(context + 0x0C)` and the actor; a non-zero answer is
/// final and the scratch word is returned unchanged. Otherwise the two
/// sub-objects reached through `actor->+0x08`/`actor->+0x04` are probed: if all
/// three probes (`0x80070CB0` twice, then `0x80070760` on the first) are
/// non-zero the answer is `0`.
///
/// The remaining stages read the first probe's object: row `0` is chosen when
/// its `+0xEC` float is above `0.0f`, row `1` otherwise; `(mode == 0, row == 0)`
/// answers `0`; a non-zero `[[r13-0x5770]+0x138]` forces row `1`. The speed from
/// `0x800B07B0(probe->+0xEC, actor)` is then rejected when it is below `0.0f`,
/// and the table cell `0x802F07C0[row*0x24 + *(context+4)*4]` is compared with
/// `2.0f * -speed`; the answer is `1` only when that cell is not above it.
///
/// # Original
/// - Ghidra: `FUN_800a2870` at `0x800A2870` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a2870_FUN_800a2870.c`
/// - observed: the `_savegpr_26`/`0x802DCD70` prologue (which Ghidra read as a
///   64-bit return, hence its bogus `unaff` locals), the `+0x0C` vcall with
///   `local_28`, the `FUN_80070cb0`/`FUN_80070760` probe chain, the
///   `countLeadingZeros` pair, the `r13-0x5770` `+0x138` test and the
///   `&DAT_802f07c0 + *(int *)(context + 4) * 4 + uVar1 * 0x24` load.
/// - extent: the last instruction is the `blr` at `0x800A29BC`, i.e. 332 bytes
///   of code plus four bytes of alignment padding before `0x800A29C0`.
///
/// # Arguments
/// - `context`: helper record; `+0x08` is the object owning the `+0x0C` slot,
///   `+0x0C` the word forwarded to it and `+0x04` the table column.
/// - `actor`: actor; `+0x08` and `+0x04` lead to the two probed sub-objects.
/// - `mode`: when `0`, the `row == 0` case short-circuits to `0`.
///
/// # Returns
/// The scratch word of the `+0x0C` slot when it answered, otherwise `0` or `1`.
///
/// # Side effects
/// Calls one virtual slot, three probes, `0x800B07B0` and the `0x802DCDBC`
/// register restore.
///
/// # Safety
/// Every pointer in the chain must be live; the original emits no checks.
///
/// # Confidence
/// medium - all offsets, calls and compares are literal; the meaning of the
/// scratch word and of the two rows is not visible in this body, and the
/// scratch block is only zero-initialised here as a convenience (the callee
/// fills it on the path that returns it).
pub unsafe fn d_en_fumi_check_operate(context: usize, actor: usize, mode: u32) -> u32 {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 10]);
    let object = read_u32(context + 8) as usize;
    let handled = platform::call4(
        read_u32(read_u32(object) as usize + 0xc) as usize,
        object as u32,
        scratch.as_mut_ptr() as u32,
        read_u32(context + 0xc),
        actor as u32,
    );
    if handled != 0 {
        return scratch[0];
    }

    let first = read_u32(read_u32(actor + 8) as usize + 4) as usize;
    let second = read_u32(read_u32(actor + 4) as usize + 4) as usize;
    let probe = first + 0x1ec;
    let other_probe = second + 0x1ec;
    let rejected = d_bc_is_foot(probe) == 0
        || d_bc_is_foot(other_probe) == 0
        || platform::in_frame(0x8007_0760u32, || d_bc_get_saka_type(probe)) == 0;
    if !rejected {
        return 0;
    }

    let mut row = if read_f32(first + 0xec) > read_f32(W223_F_6D58_E) {
        0usize
    } else {
        1usize
    };
    if mode == 0 && row == 0 {
        return 0;
    }
    if read_u32(read_u32(W69_G_EVENT_STATE) as usize + 0x138) != 0 {
        row = 1;
    }

    let speed = fumi_cc_info_get_fumi_rev(read_f32(first + 0xec) as f64, actor) as f32;
    // observed 0x800A2964/0x800A2968: `fcmpo` against 0.0 then `bc 4,0` returns 0
    // when the speed is NOT below zero, a NaN included.
    if !(speed < read_f32(W223_F_6D58_E)) {
        return 0;
    }
    let limit = read_f32(
        W223_LIMIT_TABLE_E + row * 0x24 + read_u32(context + 4) as usize * 4,
    );
    // observed 0x800A2994/0x800A2998: `bc 4,0` returns 0 when `2 * -speed` is not
    // below the limit, a NaN included.
    if !(read_f32(W223_F_6D54_E) * -speed < limit) {
        return 0;
    }
    1
}
