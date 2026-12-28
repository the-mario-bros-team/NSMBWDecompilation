//! `dBlockMng_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBlockMngCRecord, DBlockMngCState};
use crate::game::stage::*;
use crate::game::layouts::{DBlockMngPosition, DBlockMngRecord};


// ---------------------------------------------------------------------------
// 0x80088CF0
// ---------------------------------------------------------------------------

/// Emits the camera-tile effect for an object that has not spawned yet.
///
/// When the object's first word is zero, the x coordinate is wrapped through
/// `0x80101AA0`, the y coordinate is negated, and a three-float argument block
/// `{x, -y, *(r2-0x7148)}` is passed to `0x80064610(0x1D4, 0, block, 0, 0)`.
/// The camera is first positioned at the wrapped tile with mode `0`.
///
/// # Original
/// - Ghidra: `FUN_80088cf0` at `0x80088CF0` (156 bytes)
/// - Symbol: `dBlockMng_c::chikuwaCreate_set( mVec2_c* )`
/// - Evidence: `work/ghidra/main-gb/export/80088cf0_FUN_80088cf0.c`
/// - observed: `if (*param_1 == 0)`; `dVar2 = FUN_80101aa0((double)*param_2)`;
///   `FUN_80077860(*(r13-0x58b0), x & 0xFFFF, y & 0xFFFF, 0, 0)`;
///   `FUN_80064610(0x1d4, 0, &local_28, 0, 0)`.
///
/// # Arguments
/// - `state`: object whose first word selects the "not spawned" path.
/// - `position`: two `f32` words `(x, y)`.
///
/// # Side effects
/// Moves the BG camera and spawns effect `0x1D4`.
///
/// # Safety
/// `state` must be readable and `position` must point to two floats.
///
/// # Confidence
/// medium - the branch, the wrap and the argument block are explicit; the
/// meaning of the `r2-0x7148` word is unknown (it is copied verbatim).
pub unsafe fn stage_effect_position(state: usize, position: usize) {
    if DBlockMngCState::at(state).unk_0() == 0 {
        let x = read_f32(position);
        let y = DBlockMngPosition::at(position).unk_4();
        let wrapped = call1_f64(CAMERA_X_WRAP, x as f64);
        let wrapped_i = wrapped as i32;
        // The original's frame slot `r1+8`: the spawn keeps this address in a
        // global, so it must be the same stack slot.
        let mut effect = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
        effect[0] = wrapped as f32;
        effect[1] = -y;
        effect[2] = f32::from_bits(read_u32(F_EFFECT_WORD));
        platform::call5(
            BG_CAMERA_POSITION,
            read_u32(G_CAMERA_OWNER),
            (wrapped_i as u32) & 0xffff,
            // `fctiwz`: a signed conversion (`as u32` would clamp negatives to 0).
            (y as i32 as u32) & 0xffff,
            0,
            0,
        );
        platform::call5(
            STAGE_EFFECT_SPAWN,
            0x1d4,
            0,
            effect.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Queues the stage effect described by a 0x10-byte BG-unit record.
///
/// The record is packed into the `0x47` effect word: byte `+0x08` becomes
/// bits `4..11`, byte `+0x09` bits `8..15`, byte `+0x0A & 3` bits `24..25`,
/// the signed byte `+0x0B` (clamped) bits `16..17`, its `-1` test bit `18`,
/// and the `u16` at `+0x0C` bits `20..31`. The 3-float position is
/// `{record[0], record[1], the word at F_EFFECT_WORD}`.
///
/// # Original
/// - Ghidra: `FUN_80087f40` at `0x80087F40` (228 bytes)
/// - Symbol: `dBlockMng_c::brickHit(...)`
/// - Evidence: `work/ghidra/main-gb/export/80087f40_FUN_80087f40.c`
/// - observed: `FUN_80064610(0x47, packed, &local_20, 0, 0);` then
///   `if (-1 < *(char*)(record+0xB)) FUN_80060690(10);` and
///   `FUN_80198c30(*(r13-0x5920), 0x274, effect, 0);`
///
/// # Arguments
/// - `_this`: unused by the original body.
/// - `record`: 0x10-byte BG-unit placement record.
///
/// # Safety
/// `record` must be readable for 0x10 bytes and the two managers live.
///
/// # Confidence
/// medium - the packing is observed; the effect-manager role is inferred from
/// the `0x274` effect id and the two call shapes.
pub unsafe fn bg_unit_effect_spawn_a(_this: usize, record: usize) {
    let raw = DBlockMngRecord::at(record).unk_b() as i32;
    let minus_one = raw == -1;
    let clamped = if minus_one { 0u32 } else { raw as u32 };
    // observed: `r1 + 0x10`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x10, [0u32;
 3]);
    position[0] = DBlockMngCRecord::at(record).unk_0();
    position[1] = DBlockMngRecord::at(record).unk_4();
    position[2] = read_u32(F_EFFECT_WORD);
    let packed = ((DBlockMngRecord::at(record).unk_8() as u32) << 4)
        | ((DBlockMngRecord::at(record).unk_9() as u32) << 8)
        | (((DBlockMngRecord::at(record).unk_a() & 3) as u32) << 24)
        | ((clamped & 3) << 16)
        | ((minus_one as u32) << 18)
        | ((DBlockMngRecord::at(record).unk_c() as u32) << 20);
    platform::call5(
        STAGE_EFFECT_SPAWN,
        0x47,
        packed,
        position.as_ptr() as u32,
        0,
        0,
    );
    if raw >= 0 {
        // observed: r4 is the sign-extended `+0x0B` byte (`extsb. r4,r0`, the
        // same value as the test), which 0x80060690 reads.
        platform::call2(0x8006_0690, 10, raw as u32);
    }
    // observed: 0x80087FEC loads the manager before the conversion.
    let manager = read_u32(W23_G_EFFECT_MANAGER);
    let mut effect = crate::platform::GuestLocal::new( [0u32;
 4]);
    platform::call2(
        0x8006_A4B0,
        effect.as_mut_ptr() as u32,
        position.as_ptr() as u32,
    );
    platform::call4(0x8019_8C30, manager, 0x274, effect.as_ptr() as u32, 0);
}

/// Counts the BG units that are present but not yet placed.
///
/// # Original
/// - Ghidra: `FUN_80088270` at `0x80088270` (104 bytes)
/// - Symbol: `dBlockMng_c::YoshiDispOutDelete( void )`
/// - Evidence: `work/ghidra/main-gb/export/80088270_FUN_80088270.c`
/// - observed: loop while `FUN_8005fef0() > index`, counting
///   `FUN_80060ab0() != 0`; then `FUN_8005fb00() - count`, clamped at `0`.
///
/// # Returns
/// The non-negative difference between the two global counters.
///
/// # Confidence
/// medium - the loop and both calls are explicit; the counters' meaning is
/// inferred from the call sites in `0x800883e0`.
pub unsafe fn bg_unit_available_count() -> i32 {
    let mut placed = 0i32;
    let mut index = 0i32;
    loop {
        if call0_ret(0x8005_FEF0) as i32 <= index {
            break;
        }
        if call0_ret(0x8006_0AB0) != 0 {
            placed += 1;
        }
        index += 1;
    }
    let remaining = call0_ret(0x8005_FB00) as i32 - placed;
    if remaining < 0 {
        0
    } else {
        remaining
    }
}
