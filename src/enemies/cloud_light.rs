//! `daEnCloudLight_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{CloudLightVec3, DaEnCloudLight};

/// The float 0.0 that the zero-length guard of the normalise compares against.
const ZERO: usize = 0x80B2_C460;


/// Normalises a direction vector; duplicate of [`cloud_normalize_vec3_into_80a3a000`] with a different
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
pub unsafe fn cloud_light_normalize_vec3_into_80a3cdd0(src: usize, out: usize) {
    let out_v3 = CloudLightVec3::at(out);
    let src_v3 = CloudLightVec3::at(src);
    let x = read_f32(src);
    let y = src_v3.y();
    let z = src_v3.z();
    // observed 0x80A3CDF4..0x80A3CE08: f0 = fadds(x*x, y*y), then
    // f1 = fadds(z*z, f0); the y term joins x before z.
    let len = call1_f64_ret_f64(SQRT, (z * z + (x * x + y * y)) as f64) as f32;
    let zero = read_f32(crate::platform::rel(ZERO));
    if zero == len {
        write_f32(out, zero);
        out_v3.set_y(zero);
        out_v3.set_z(zero);
    } else {
        write_f32(out, x / len);
        out_v3.set_y(y / len);
        out_v3.set_z(z / len);
    }
}

/// Normalises the direction from `from` to `to`; duplicate of
/// [`cloud_normalize_direction_between_points_80a3a0a0`] calling [`cloud_light_normalize_vec3_into_80a3cdd0`].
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
pub unsafe fn cloud_light_normalize_direction_between_points_80a3ce70(from: usize, to: usize, out: usize) {
    let from_v3 = CloudLightVec3::at(from);
    let to_v3 = CloudLightVec3::at(to);
    let dx = read_f32(to) - read_f32(from);
    let dy = to_v3.y() - from_v3.y();
    let dz = to_v3.z() - from_v3.z();
    let diff = crate::platform::GuestLocal::new( [dx, dy, dz]);
    platform::in_frame(crate::platform::rel(0x80A3_CDD0u32), || cloud_light_normalize_vec3_into_80a3cdd0(diff.as_ptr() as usize, out));
}

/// Byte-identical copy of [`cloud_call_element_vslot10_if_owner_differs_80a3ca30`].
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
/// medium - the instruction sequence is identical to [`cloud_call_element_vslot10_if_owner_differs_80a3ca30`].
pub unsafe fn cloud_light_call_holder_vslot10_if_owner_differs_80a3db90(this: usize) -> u32 {
    let light = DaEnCloudLight::at(this);
    let owner = call0_ret_u32(0x8016_A5D0);
    if light.owner() != owner {
        let vtable = platform::read_u32(light.holder_addr() as usize) as usize;
        call1(
            platform::read_u32(vtable + 0x10) as usize,
            light.holder_addr(),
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
pub unsafe fn cloud_light_release_arrays_and_dt_80a3dbe0(this: usize, flags: i32) -> usize {
    let light = DaEnCloudLight::at(this);
    if this != 0 {
        call4(
            DESTROY_ARR,
            light.unk_189c_addr(),
            crate::platform::rel(W117_FN_80A00200) as u32,
            0xC,
            0x4B,
        );
        let element = light.holder_addr() as usize;
        if element != 0 {
            call4(
                DESTROY_ARR,
                light.unk_1294_addr(),
                crate::platform::rel(W117_FN_80A00200) as u32,
                0xC,
                0x4B,
            );
            call4(
                DESTROY_ARR,
                light.unk_f10_addr(),
                crate::platform::rel(W117_FN_80A00200) as u32,
                0xC,
                0x4B,
            );
            call4(
                DESTROY_ARR,
                light.unk_a60_addr(),
                crate::platform::rel(W117_FN_80A22AE0) as u32,
                4,
                0x4B,
            );
            call4(
                DESTROY_ARR,
                light.unk_934_addr(),
                crate::platform::rel(W117_FN_80A22AE0) as u32,
                4,
                0x4B,
            );
            call4(
                DESTROY_ARR,
                light.unk_5b0_addr(),
                crate::platform::rel(W117_FN_80A00240) as u32,
                8,
                0x4B,
            );
            call2(SCN_LEAF_DT, element as u32, 0);
        }
        call2(D_HEAP_ALLOCATOR_DT, light.model_block_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if flags > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}
