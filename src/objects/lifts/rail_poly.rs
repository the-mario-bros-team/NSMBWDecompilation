//! `daEnRailPoly_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Rank-3 sibling of [`fn_80aedd40`]: the same waypoint chase over the `+0x670`
/// state block.
///
/// The differences from rank 2 are exact and all recorded at the call sites:
/// the index is `+0x670`, the advance `+0x66C`, the smoothed angles
/// `+0x674`/`+0x676` (with `+0x678` zeroed on the instant path), the cache
/// `+0x688..+0x690`, the `+0x38F` byte forces `+0xB4 = 0.0`, the vtable is
/// `this + 0x60` with slot `+0xD4`, and there is **no** `+0x3E0` arrival latch
/// and no `rec + 0xC` test - the `0x80B77790` payload belongs to the variant-`0`
/// arrival branch instead.
///
/// # Original
/// - Ghidra: `FUN_80aef130` at `0x80AEF130` (1180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aef130_FUN_80aef130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the flag layout is identical to [`fn_80aedd40`].
///
/// # Side effects
/// Writes the position and angles, the `+0x688` cache vector and, on arrival,
/// the waypoint index plus a vtable `+0xD4` event with payload
/// `0x80B77790` or `0x80B777D0`.
///
/// # Safety
/// Same requirements as [`fn_80aedd40`]; `+0x60` must hold a valid vtable.
///
/// # Confidence
/// high - the body decodes end-to-end and every delta from rank 2 is confirmed
/// in the words (the arrival compares use `fcmpo`, the position test does not).
pub unsafe fn fn_80aef130(this: usize) {
    let flags = platform::read_u32(this + 4);
    let obj = w141_object_by_index((flags >> 20) & 0xF);

    let player_table = platform::read_u32(W141_PTR_8043A1C8);
    let pindex = platform::read_u8(player_table as usize + 0x120E) as u32;
    let rec_tbl = platform::read_u32(W141_PTR_80439E98).wrapping_add(944u32.wrapping_mul(pindex));
    let rec_tbl = if platform::read_u32(rec_tbl as usize + 0x2C) == 0 {
        0usize
    } else {
        rec_tbl as usize
    };
    let count = platform::read_u16(obj + 2) as u32;
    let index = platform::read_u32(this + 0x670);
    let rec = platform::read_u32(rec_tbl + 0x3C)
        .wrapping_add(16u32.wrapping_mul(count.wrapping_add(index))) as usize;

    let way_x = read_i16(rec) as f32;
    let way_y = -(read_i16(rec + 2) as f32);

    let dx = way_x - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let dy = way_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    // observed: `0x80B31258` is a `0.0` slot used as the third component.
    let mut v = crate::platform::GuestLocal::new( [dx, dy, 0.0f32]);
    if dx <= -0.01 || dx >= 0.01 || dy <= -0.01 || dy >= 0.01 {
        write_f32(this + 0x688, dx);
        write_f32(this + 0x68C, dy);
        write_f32(this + 0x690, 0.0);
    } else {
        v[0] = read_f32(this + 0x688);
        v[1] = read_f32(this + 0x68C);
        v[2] = read_f32(this + 0x690);
    }
    w141_normalize3(v.as_mut_ptr());

    let horizontal = w141_sqrtf(v[0] * v[0] + v[2] * v[2]);
    let pitch = w141_angle16(v[1] as f64, horizontal as f64);
    let yaw = w141_angle16(v[0] as f64, v[2] as f64);

    if (flags >> 19) & 1 == 1 {
        platform::write_u16(this + 0x674, pitch as u16);
        platform::write_u16(this + 0x676, yaw as u16);
        platform::write_u16(this + 0x678, 0);
    } else {
        let _ = w141_step_angle((this + 0x674) as u32, pitch as i32, 1, 100, 100);
        let _ = w141_step_angle((this + 0x676) as u32, yaw as i32, 1, 100, 100);
    }

    let cos_pitch = w141_cos16(read_i16(this + 0x674) as u16 as f32 * (1.0 / 256.0));
    let sin_yaw = w141_sin16(read_i16(this + 0x676) as u16 as f32 * (1.0 / 256.0));
    let sin_pitch = w141_sin16(read_i16(this + 0x674) as u16 as f32 * (1.0 / 256.0));

    let speed_target = read_f32(rec + 4);
    let speed_deadband = read_f32(rec + 8);
    let _ = w141_step_f32(
        (this + 0xE8) as u32,
        speed_target,
        1.0,
        speed_deadband,
        1.0e-4,
    );

    let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
    let px = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + cos_pitch * sin_yaw * speed;
    let py = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + sin_pitch * speed;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(px);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(py);
    if crate::game::layouts::DActor::at(this as usize).layer() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(0.0);
    }

    if px < way_x + 0.1 && way_x - 0.1 < px {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(way_x);
    }
    if py < way_y + 0.1 && way_y - 0.1 < py {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(way_y);
    }

    let cx = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let cy = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let inside_x = (v[0] >= 0.0 && way_x <= cx) || (v[0] <= 0.0 && cx <= way_x);
    let inside_y = (v[1] >= 0.0 && way_y <= cy) || (v[1] <= 0.0 && cy <= way_y);
    if inside_x && inside_y {
        let mut next = platform::read_u32(this + 0x670)
            .wrapping_add(platform::read_u32(this + 0x66C));
        if platform::read_u16(obj + 4) as u32 <= next {
            // observed: unlike rank 2 there is no `+0x3E0` latch and no
            // `rec + 0xC` test; the `0x80B77790` payload belongs to variant 0.
            match (flags >> 16) & 3 {
                0 => w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W141_MSG_80B77790)),
                1 => next = (flags >> 8) & 0xF,
                2 => w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W141_MSG_80B777D0)),
                _ => {}
            }
        }
        platform::write_u32(this + 0x670, next);
    }
}
