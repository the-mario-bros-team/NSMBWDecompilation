//! `daEnCloudLight_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Normalises a direction vector; duplicate of [`fn_80a3a000`] with a different
/// zero constant.
///
/// The body is word-for-word the same; only `0x80B2C460` replaces `0x80B2C314`
/// as the "already zero" comparison constant, so the two live in different
/// translation units of the original program.
///
/// # Original
/// - Ghidra: `FUN_80a3cdd0` at `0x80A3CDD0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3cdd0_FUN_80a3cdd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `src`: three consecutive `f32` components.
/// - `out`: destination for the normalised components.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three `f32` values at `out`.
///
/// # Safety
/// `src` and `out` must each be readable/writable for three `f32` values.
///
/// # Confidence
/// medium - the arithmetic and the guard are literal; the square-root identity
/// and the role of `0x80B2C460` are inferred.
pub unsafe fn fn_80a3cdd0(src: usize, out: usize) {
    let x = read_f32(src);
    let y = read_f32(src + 4);
    let z = read_f32(src + 8);
    // observed 0x80A3CDF4..0x80A3CE08: f0 = fadds(x*x, y*y), then
    // f1 = fadds(z*z, f0); the y term joins x before z.
    let len = call1_f64_ret_f64(0x802E_8868, (z * z + (x * x + y * y)) as f64) as f32;
    let zero = read_f32(crate::platform::rel(0x80B2_C460));
    if zero == len {
        write_f32(out, zero);
        write_f32(out + 4, zero);
        write_f32(out + 8, zero);
    } else {
        write_f32(out, x / len);
        write_f32(out + 4, y / len);
        write_f32(out + 8, z / len);
    }
}

/// Normalises the direction from `from` to `to`; duplicate of
/// [`fn_80a3a0a0`] calling [`fn_80a3cdd0`].
///
/// # Original
/// - Ghidra: `FUN_80a3ce70` at `0x80A3CE70` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3ce70_FUN_80a3ce70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `from`: source point, three `f32` values.
/// - `to`: target point, three `f32` values.
/// - `out`: destination for the normalised direction.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three `f32` values at `out`.
///
/// # Safety
/// `from` and `to` must be readable for three `f32` values and `out` writable
/// for three.
///
/// # Confidence
/// high - the three subtractions and the tail call are literal.
pub unsafe fn fn_80a3ce70(from: usize, to: usize, out: usize) {
    let dx = read_f32(to) - read_f32(from);
    let dy = read_f32(to + 4) - read_f32(from + 4);
    let dz = read_f32(to + 8) - read_f32(from + 8);
    let diff = crate::platform::GuestLocal::new( [dx, dy, dz]);
    platform::in_frame(crate::platform::rel(0x80A3_CDD0u32), || fn_80a3cdd0(diff.as_ptr() as usize, out));
}

/// Byte-identical copy of [`fn_80a3ca30`].
///
/// # Original
/// - Ghidra: `FUN_80a3db90` at `0x80A3DB90` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3db90_FUN_80a3db90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; holder at `+0x544`, owner word at `+0x538`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May call the holder's release slot.
///
/// # Safety
/// `+0x544` must hold an object whose vtable slot `+0x10` is callable.
///
/// # Confidence
/// medium - the instruction sequence is identical to [`fn_80a3ca30`].
pub unsafe fn fn_80a3db90(this: usize) -> u32 {
    let owner = call0_ret_u32(0x8016_A5D0);
    if platform::read_u32(this + 0x538) != owner {
        let vtable = platform::read_u32(this + 0x544) as usize;
        call1(
            platform::read_u32(vtable + 0x10) as usize,
            (this + 0x544) as u32,
        );
    }
    1
}

/// Releases the six element arrays of the second bucket container.
///
/// # Original
/// - Ghidra: `FUN_80a3dbe0` at `0x80A3DBE0` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3dbe0_FUN_80a3dbe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the container base; `0` is a no-op.
/// - `flags`: positive values release the block itself.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Unlinks the arrays at `+0x189C`, `+0x1294`, `+0xF10`, `+0xA60`, `+0x934`
/// and `+0x5B0`, releases the `+0x544` object, resets `+0x524` and runs the
/// base teardown.
///
/// # Safety
/// The storage must be the one built by the matching constructor.
///
/// # Confidence
/// high - the six counts, the element sizes and the four teardown calls are
/// literal.
pub unsafe fn fn_80a3dbe0(this: usize, flags: i32) -> usize {
    if this != 0 {
        call4(
            W117_FN_802DCA98,
            (this + 0x189C) as u32,
            crate::platform::rel(W117_FN_80A00200) as u32,
            0xC,
            0x4B,
        );
        let element = this + 0x544;
        if element != 0 {
            call4(
                W117_FN_802DCA98,
                (this + 0x1294) as u32,
                crate::platform::rel(W117_FN_80A00200) as u32,
                0xC,
                0x4B,
            );
            call4(
                W117_FN_802DCA98,
                (this + 0xF10) as u32,
                crate::platform::rel(W117_FN_80A00200) as u32,
                0xC,
                0x4B,
            );
            call4(
                W117_FN_802DCA98,
                (this + 0xA60) as u32,
                crate::platform::rel(W117_FN_80A22AE0) as u32,
                4,
                0x4B,
            );
            call4(
                W117_FN_802DCA98,
                (this + 0x934) as u32,
                crate::platform::rel(W117_FN_80A22AE0) as u32,
                4,
                0x4B,
            );
            call4(
                W117_FN_802DCA98,
                (this + 0x5B0) as u32,
                crate::platform::rel(W117_FN_80A00240) as u32,
                8,
                0x4B,
            );
            call2(W117_FN_8016A030, element as u32, 0);
        }
        call2(W117_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(W117_FN_80095130, this as u32, 0);
        if flags > 0 {
            call1(W117_FN_80162920, this as u32);
        }
    }
    this
}
