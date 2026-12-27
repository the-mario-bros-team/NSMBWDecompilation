//! `daMovePipe_c`: 3 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase};
use crate::game::player::*;
use crate::game::layouts::{DaMovePipe};
use crate::game::layouts::{DaMovePipeCursor};


// ---------------------------------------------------------------------------
// 0x800448A0 - tear down the scene and model members, then the object
// ---------------------------------------------------------------------------

/// Destroys the scene member at `+0x3C8`, resets the animation member at
/// `+0x3A8`, destroys the model member, and frees `this` when `destroy` is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_800448A0` at `0x800448A0` (128 bytes)
/// - Symbol: `daMovePipe_c::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/800448a0_FUN_800448a0.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8016A030`, `0x80069060(this + 0x3A8, -1)`, `0x800642B0(this, 0)`
/// and may call `0x80162920(this)`.
///
/// # Safety
/// `this` must be a live object with the members at `+0x3C8` and `+0x3A8`.
///
/// # Confidence
/// high - the four guards and calls are literal.
pub unsafe fn destroy_800448a0(this: usize, destroy: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0x3C8) != 0 {
            platform::call2(W72_MEMBER_STOP_8016A030, (this + 0x3C8) as u32, 0);
        }
        platform::call2(
            W72_MEMBER_RESET_80069060,
            (this + 0x3A8) as u32,
            0xFFFF_FFFF,
        );
        platform::call2(W72_MEMBER_RESET_800642B0, this as u32, 0);
        if destroy > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80044460 - build the two name buffers of the model member
// ---------------------------------------------------------------------------

/// Initialises the `+0x3A8` scene block with a `0x2000`-byte arena, sizes a
/// `0x80`-byte copy buffer on the `0x80429E10` allocator, copies the model
/// descriptors into it, then publishes four bytes at `+0x3F0` and four at
/// `+0x3F4`.
///
/// # Original
/// - Ghidra: `FUN_80044460` at `0x80044460` (240 bytes)
/// - Symbol: `daMovePipe_c::createMdl( void )`
/// - Evidence: `work/ghidra/main-gb/export/80044460_FUN_80044460.c`
///
/// # Arguments
/// - `this`: object owning the `+0x3A8` scene block, the `+0x3C8` copy buffer
///   and the two four-byte ids at `+0x3F0`/`+0x3F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the arena, the copy buffer and eight bytes of ids; calls the arena
/// open/close pair `0x8016A960`/`0x8016A9B0`.
///
/// # Safety
/// `this` must own writable memory through `+0x3F7` and the allocator must be
/// initialised.
///
/// # Confidence
/// medium - the sequence is literal; the two independent four-byte buffers are
/// inferred from the stack layout (`local_18` and `local_14` are two separate
/// `0x8010A2C0`/`0x8010A350` outputs).
pub unsafe fn create_mdl_80044460(this: usize) {
    platform::call6(
        W92_SCENE_OPEN_8016A960,
        (this + 0x3A8) as u32,
        0x2000,
        platform::read_u32(W92_SCRATCH_8042AE10),
        W92_SCRATCH_END_804278E8 as u32,
        0x20,
        0,
    );

    let allocator = platform::read_u32(W92_STREAM_80429E10);
    let used = platform::call1(W92_BUFFER_SIZE_80087CA0, allocator);
    let buffer = platform::call2(
        W92_ALLOC_802B9260,
        used.wrapping_add(1) & 0xFFFF_FFFE,
        0x20,
    );
    platform::call2(W92_BUFFER_SET_80087CF0, allocator, buffer);
    platform::call5(
        W92_BUFFER_COPY_8000E840,
        (this + 0x3C8) as u32,
        buffer,
        0x80,
        0xFFFF_FFFF,
        (this + 0x3A8) as u32,
    );

    let mut first = crate::platform::GuestLocal::new( [0u8; 4]);
    let mut second = crate::platform::GuestLocal::new( [0u8; 4]);
    platform::call1(W92_ID_FIRST_8010A2C0, first.as_mut_ptr() as u32);
    DaMovePipe::at(this).set_unk_3f0(first[0]);
    DaMovePipe::at(this).set_unk_3f1(first[1]);
    DaMovePipe::at(this).set_unk_3f2(first[2]);
    DaMovePipe::at(this).set_unk_3f3(first[3]);
    platform::call1(W92_ID_SECOND_8010A350, second.as_mut_ptr() as u32);
    DaMovePipe::at(this).set_unk_3f4(second[0]);
    DaMovePipe::at(this).set_unk_3f5(second[1]);
    DaMovePipe::at(this).set_unk_3f6(second[2]);
    DaMovePipe::at(this).set_unk_3f7(second[3]);

    platform::call1(W92_SCENE_CLOSE_8016A9B0, (this + 0x3A8) as u32);
}

// ---------------------------------------------------------------------------
// 0x80044550 - rebuild the nine-point attachment ring and its two sums
// ---------------------------------------------------------------------------

/// Rebuilds the nine 8-byte attachment records at `+0x404..+0x44B` and the two
/// derived positions at `+0x394..+0x3A4`.
///
/// A step of `(s16)(+0x44E - 0x4000) * 0.125` is added to a running 16-bit
/// angle that starts at a quarter turn (`16384`). Each of the eight ring
/// records gets the global radius at `0x80429C78` in its x word and the
/// truncated angle in its `+0x04` halfword; the same halfword is dequantised
/// through `psq_l` and fed to the two angular helpers, whose results are
/// accumulated into `+0x394` (cosine sum) and `+0x398` (sine sum).
///
/// The closing `+0x444` record gets `16.0` in its x word. `+0x3A0`/`+0x3A4`
/// start as copies of the two sums and then take one more `32.0`-scaled
/// cosine/sine pair; `+0x394`/`+0x398` take one more `8.0`-scaled pair.
///
/// # Original
/// - Ghidra: `FUN_80044550` at `0x80044550` (520 bytes)
/// - Symbol: `daMovePipe_c::make_line_data( void )`
/// - Evidence: `work/ghidra/main-gb/export/80044550_FUN_80044550.c`
/// - observed: `lfs f30,-0x5A08(r13)` and `stfs f30,0(r29)` make the radius a
///   read-only global; `lfs f31,0x8042B7E8` (`0.00390625`) is the angle scale;
///   the four `ldexpf` blocks are the dead `psq_st` saves of `f28..f31`.
///
/// # Arguments
/// - `owner`: gameplay player object holding the source angle `+0x44E`, the
///   ring `+0x404..+0x44B` and the sums `+0x394..+0x3A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the nine ring records, `+0x394`, `+0x398`, `+0x39C`, `+0x3A0` and
/// `+0x3A4`, and calls the cosine helper `0x80237C40` / sine helper
/// `0x80237BD0` five times each.
///
/// # Safety
/// `owner` must be live and `+0x394..+0x44B` writable; `0x80429C78` must hold a
/// readable `f32`.
///
/// # Confidence
/// medium - every offset, constant and call is literal, and the loop bound is
/// exactly eight records; the `psq_l` halfword conversion is reduced to
/// `angle * 1/256` (the scale the sibling bodies read from `0x8042B8C0`), and
/// the radius global's role is inferred.
pub unsafe fn make_line_data(owner: usize) {
    // observed: `lha` + `addi -0x4000` + `extsh` re-truncates the delta to s16.
    let delta = (DaMovePipe::at(owner).unk_44e()).wrapping_sub(0x4000);
    let step = delta as f32 * W106_STEP_SCALE_8042B7DC;

    let radius = read_f32(W106_RING_RADIUS_80429C78);
    DaMovePipe::at(owner).set_unk_394(W106_ZERO_8042B7E4);
    DaMovePipe::at(owner).set_unk_398(W106_ZERO_8042B7E4);
    DaMovePipe::at(owner).set_unk_39c(W106_ZERO_8042B7E4);

    let mut angle = W106_FIRST_ANGLE_8042B7E0;
    let mut cursor = owner + W106_RING_FIRST;
    while cursor < owner + W106_RING_END {
        let quantised = angle as i32 as i16;
        FBase::at(cursor as usize).set_id(radius.to_bits());
        DaMovePipeCursor::at(cursor as usize).set_unk_4(quantised as u16);

        // `sth r27` then `psq_l ..,1,3`: widened unsigned.
        let argument = quantised as u16 as f32 * W103_ANGLE_SCALE_8042B8C0;
        let cosine = w103_sin_cos(W103_COS_80237C40, argument);
        DaMovePipe::at(owner).set_unk_394(DaMovePipe::at(owner).unk_394() + radius * cosine);
        let sine = w103_sin_cos(W103_SIN_80237BD0, argument);
        DaMovePipe::at(owner).set_unk_398(DaMovePipe::at(owner).unk_398() + radius * sine);

        cursor += 8;
        angle += step;
    }

    // observed: the closing record uses the fixed x of 16.0, not the radius.
    let quantised = angle as i32 as i16;
    FBase::at(cursor as usize).set_id(W106_RING_X_8042B7EC.to_bits());
    DaMovePipeCursor::at(cursor as usize).set_unk_4(quantised as u16);

    let sum_x = DaMovePipe::at(owner).unk_394();
    let sum_y = DaMovePipe::at(owner).unk_398();
    DaMovePipe::at(owner).set_unk_3a0(sum_x);
    DaMovePipe::at(owner).set_unk_3a4(sum_y);

    let argument = quantised as u16 as f32 * W103_ANGLE_SCALE_8042B8C0;
    let cosine = w103_sin_cos(W103_COS_80237C40, argument);
    DaMovePipe::at(owner).set_unk_3a0(sum_x + W106_RING_TAIL_A_8042B7F0 * cosine);
    let sine = w103_sin_cos(W103_SIN_80237BD0, argument);
    DaMovePipe::at(owner).set_unk_3a4(sum_y + W106_RING_TAIL_A_8042B7F0 * sine);
    let cosine = w103_sin_cos(W103_COS_80237C40, argument);
    DaMovePipe::at(owner).set_unk_394(sum_x + W106_RING_TAIL_B_8042B7F4 * cosine);
    let sine = w103_sin_cos(W103_SIN_80237BD0, argument);
    DaMovePipe::at(owner).set_unk_398(sum_y + W106_RING_TAIL_B_8042B7F4 * sine);
}
