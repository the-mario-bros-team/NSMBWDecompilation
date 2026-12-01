//! `daEnBossCastleRoy_c`: 4 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Recoil/landing handler in the `0x80C14xxx` range on the `+0x360` state word.
///
/// State 1 waits until the actor is descending (`+0xEC < 0x80C57770`) and has
/// reached the recorded ground height (`+0xB0 <= +0x10EC + 0x80C5D3AC`), then
/// inverts the vertical velocity through `0x80C5D3A4`, writes acceleration
/// `0x80C5D3A8`, clears `+0x274`, calls class slot `+0x550` with the double
/// `0x80C5777C`, plays id `0x52D`, and moves to state 2. State 2 calls
/// `0x80064F50(actor, 0)` every frame.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c14390`, address `0x80C14390`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c14390_FUN_80c14390.c`.
///
/// # Arguments
/// * `actor` - actor with the shared action layout.
///
/// # Side effects
/// Writes velocity, acceleration, `+0x274`, state and animation id.
///
/// # Safety
/// `actor+0x60` must hold a valid vtable and the animation controller must be
/// initialized.
///
/// # Confidence
/// medium - every branch and store is exact; the double argument at slot
/// `+0x550` is passed as printed, and the slot's role is inferred.
pub unsafe fn fn_80c14390(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + 0x60, 0x54C, actor as u32);

    match platform::read_i32(actor + 0x360) {
        1 => {
            if platform::read_f32(actor + 0xEC) < platform::read_f32(crate::platform::rel(0x80C5_7770))
                && platform::read_f32(actor + 0xB0)
                    <= platform::read_f32(actor + 0x10EC) + platform::read_f32(crate::platform::rel(0x80C5_D3AC))
            {
                let argument = platform::read_f32(crate::platform::rel(0x80C5_777C)) as f64;
                platform::write_f32(
                    actor + 0xEC,
                    platform::read_f32(crate::platform::rel(0x80C5_D3A4)) * -platform::read_f32(actor + 0xEC),
                );
                platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(0x80C5_D3A8)));
                platform::write_u32(actor + 0x274, 0);

                vcall_f64_1(actor + 0x60, 0x550, argument, actor as u32);
                vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x52D, 0);
                platform::write_u32(actor + 0x360, 2);
            }
        }
        2 => {
            platform::call2(0x8006_4F50, actor as u32, 0);
        }
        _ => {}
    }
}

/// Four-shot countdown state handler.
///
/// Every frame the model updates, the facing byte is re-derived, and
/// `0x800AA620(actor, 0x400)` is polled. When the counter `+0x110C` is below
/// one the handler sends action `0x80C6DBEC`; otherwise, once the timer
/// `+0x500` is zero and the poll succeeds, it decrements `+0x110C` and sends
/// action `0x80C6DBAC`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c12fe0`, address `0x80C12FE0`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c12fe0_FUN_80c12fe0.c`.
///
/// # Arguments
/// * `actor` - boss actor with the charge counter at `+0x110C`.
///
/// # Side effects
/// Facing byte, action dispatch through slot `+0xD4`, and the counter write.
///
/// # Safety
/// The actor and its class vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - branches, slot, counter and action addresses are literal.
pub unsafe fn fn_80c12fe0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);

    let poll = platform::call2(0x800A_A620, actor as u32, 0x400);
    if platform::read_i32(actor + 0x110C) < 1 {
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_DBEC));
    } else if platform::read_u16(actor + 0x500) == 0 && poll != 0 {
        platform::write_u32(
            actor + 0x110C,
            platform::read_u32(actor + 0x110C) - 1,
        );
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_DBAC));
    }
}

/// Grounded jump/land state handler.
///
/// Updates the model and physics, zeroes the vertical velocity on floor
/// contact, and sends action `0x80358284` when the timer `+0x500` is zero or
/// the current clip has finished.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c13730`, address `0x80C13730`, size 160 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c13730_FUN_80c13730.c`.
///
/// # Arguments
/// * `actor` - boss actor with the ground probe at `+0x1EC` and clip at
///   `+0x644`.
///
/// # Side effects
/// Physics updates, one velocity write and one action dispatch.
///
/// # Safety
/// The actor and its class vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - every call, branch and store is literal.
pub unsafe fn fn_80c13730(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let grounded = platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7770))));
    }

    if platform::read_u16(actor + 0x500) == 0
        || platform::call1(0x8016_9020, (actor + 0x644) as u32) != 0
    {
        vcall2(actor + 0x60, 0xD4, actor as u32, 0x8035_8284);
    }
}

/// Returns the clamped ratio of `value` within `low..high`.
///
/// The export's four outcomes are preserved: equal bounds return the constant
/// at `0x80C57770`; values outside the band return `0x80C57770` (below) or
/// `0x80C5777C` (above); values inside return `(value - low) / (high - low)`.
/// The descending case uses the same formula, literally as printed.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c13560`, address `0x80C13560`, size 180 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c13560_FUN_80c13560.c`.
///
/// # Arguments
/// * `value` - pointer to the sample.
/// * `low` - pointer to the first bound.
/// * `high` - pointer to the second bound.
///
/// # Returns
/// The ratio as `f64`, or one of the two bound constants.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// The three pointers must be readable `f32` values.
///
/// # Confidence
/// high - all four branches and the constants are literal.
pub unsafe fn fn_80c13560(value: usize, low: usize, high: usize) -> f64 {
    let sample = platform::read_f32(value);
    let first = platform::read_f32(low);
    let second = platform::read_f32(high);

    if first == second {
        return platform::read_f32(crate::platform::rel(0x80C5_7770)) as f64;
    }

    if first < second {
        if sample <= first {
            return platform::read_f32(crate::platform::rel(0x80C5_7770)) as f64;
        }
        if sample < second {
            return ((sample - first) / (second - first)) as f64;
        }
        return platform::read_f32(crate::platform::rel(0x80C5_777C)) as f64;
    }

    if first <= sample {
        return platform::read_f32(crate::platform::rel(0x80C5_7770)) as f64;
    }
    if second < sample {
        return ((sample - first) / (second - first)) as f64;
    }
    platform::read_f32(crate::platform::rel(0x80C5_777C)) as f64
}
