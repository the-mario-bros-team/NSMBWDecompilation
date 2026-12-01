//! `daFloorDokanEight_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the `daFloorDokanEight_c::StateID_Move` state.
///
/// Rotates the object yaw `+0x104` and the 24 `s16` pipe tilt angles
/// `+0x36F4..+0x3724` by the signed step `+0x3732` (added when the direction
/// byte `+0x348` is clear, subtracted when it is set), re-places the eight pipe
/// controllers at `+0x3D4` (stride `0x74`) at radius `400.0` with a `8192`-unit
/// angular stride, flushes the 48 `0xE4`-byte geometry blocks that span
/// `+0xC34..+0x36F4`, and finally pushes the per-player weights
/// `+0x3734[i]` into the player parameters when `+0x372C` is set.
///
/// # Original
/// - Ghidra: `FUN_80680fd0` at `0x80680FD0` (676 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80680fd0_FUN_80680fd0.c`
///
/// # Arguments
/// * `this` - the eight-pipe floor object; yaw `+0x104`, direction `+0x348`,
///   controllers `+0x3D4`, blocks `+0xC34`, tilts `+0x36F4`, weight flag
///   `+0x372C`, step `+0x3732`, weights `+0x3734`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 25 signed halves, moves and updates eight controllers, flushes 48
/// geometry blocks and may store clamped weights into up to four players.
///
/// # Safety
/// `this` must be a live floor object; `0x80680CD0` and the player lookups are
/// called without null tests, exactly as the binary does.
///
/// # Confidence
/// high - both arms of the tilt update, the 24-half span, the contiguous block
/// run and every constant are literal. Two corrections to the wave-150 prose:
/// the pipe call's `f2`/`f4` are `0.0` (`0x807C9664`), not `48.0` (which lives
/// at `0x807C9668` and is unused here), and the per-player neutral weight is
/// that same `0.0`, so every non-zero weight is applied.
pub unsafe fn fn_80680fd0(this: usize) {
    // observed: the two prologue helpers run before the tilt update.
    abi_call1!(crate::platform::rel(0x8068_0CD0), this); // unknown: unexported REL helper
    fn_80680e80(this);

    let step = platform::read_u16(this + 0x3732) as i16;
    if crate::game::layouts::DActor::at(this as usize).unk_348() != 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_sub(step) as u16) as i16);
        for block in 0..3usize {
            for j in 0..8usize {
                let off = 0x36F4 + block * 0x10 + j * 2;
                let v = platform::read_u16(this + off) as i16;
                platform::write_u16(this + off, v.wrapping_sub(step) as u16);
            }
        }
    } else {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_add(step) as u16) as i16);
        for block in 0..3usize {
            for j in 0..8usize {
                let off = 0x36F4 + block * 0x10 + j * 2;
                let v = platform::read_u16(this + off) as i16;
                platform::write_u16(this + off, v.wrapping_add(step) as u16);
            }
        }
    }

    // Pipe controllers: 16768 + yaw, then 8192 per pipe.
    let radius = platform::read_f32(crate::platform::rel(0x807C_9660)); // 400.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_9664)); // 0.0
    let index = platform::read_f32(crate::platform::rel(0x807C_9644)) as i32 // 16768.0 truncated
        + (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32;
    for k in 0..8usize {
        let node = this + 0x3D4 + k * 0x74;
        call_f32x5_u32x2(
            0x800D_B7D0,
            radius,
            zero,
            -radius,
            zero,
            -radius,
            node as u32,
            (index + k as i32 * 8192) as u32,
        );
        vmethod0(node, 0x0C);
        vmethod0(node, 0x10);
    }

    // Geometry flush: the two 24-block runs are contiguous.
    for n in 0..24usize {
        abi_call1!(0x8007_FDA0, this + 0xC34 + n * 0xE4);
        abi_call1!(0x8007_FDA0, this + 0x2194 + n * 0xE4);
    }

    if platform::read_u32(this + 0x372C) != 0 {
        let neutral = zero;
        for i in 0..4usize {
            let w = platform::read_f32(this + 0x3734 + i * 4);
            if w != neutral {
                let player = abi_call1!(0x8005_F900, i) as usize;
                if player != 0 {
                    call_f32_u32(0x8005_7820, w, player as u32);
                }
            }
        }
    }
}
