//! `daEnRailPolyParent_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// --- 123a. `docs/SPEC_WAVE140_ENEMIES.md` ready ranks 2-12 -------------------

/// Chases 16-byte waypoint records with a cached offset vector.
///
/// The record is `rec_base + 16 * (waypoint_count + +0x3D4)`, where `rec_base`
/// comes from the active player's 944-byte record. The x/y delta to the
/// waypoint is cached at `+0x3F8..+0x400` whenever either component leaves the
/// `Ã‚±0.01` band; inside the band the cached vector is reused. The vector is
/// normalised, turned into a smoothed pitch/yaw pair and then into a step of
/// `+0xE8` along `(cos(pitch)*sin(yaw), sin(pitch))`, with the raw waypoint
/// coordinate snapping the position back inside `Ã‚±0.1`.
///
/// # Original
/// - Ghidra: `FUN_80aedd40` at `0x80AEDD40` (1208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aedd40_FUN_80aedd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x04` is the flag bitfield (`>>20 & 0xF` actor index,
///   `>>19 & 1` instant-angle, `>>16 & 3` arrival variant, `>>8 & 0xF` restart
///   index), `+0xAC..+0xB4` the position, `+0xE8` the speed, `+0x3D0` the
///   per-frame waypoint advance, `+0x3D4` the waypoint index, `+0x3D8` the last
///   arrival word, `+0x3E0` the "arrived once" latch, `+0x3E4`/`+0x3E6` the two
///   smoothed angles and `+0x394` the vtable receiver.
///
/// # Side effects
/// Writes the position, the smoothed angles, the cache vector, and on arrival
/// the latch, the waypoint index and an event through vtable `+0x18` with one of
/// the `0x80B77650`/`0x80B776D0`/`0x80B77710` payloads. Calls the ledgered
/// `0x8015F140`, `0x8015F200`, `0x80170980`, `0x802BE470` and `0x801611C0`.
///
/// # Safety
/// The actor, the active player record and the waypoint table must be mapped;
/// `+0x394` must hold a valid vtable while the actor runs.
///
/// # Confidence
/// high - all 301 instructions were decoded from the ELF and agree with the
/// export line for line. The export's `in_f31`/`unaff_GQR*` names are the
/// prologue spill and the pinned `GQR3`.
pub unsafe fn fn_80aedd40(this: usize) {
    let flags = platform::read_u32(this + 4);
    let obj = w141_object_by_index((flags >> 20) & 0xF);

    // observed: 944-byte (`0x3B0`) per-player record; a zero `+0x2C` word
    // zeroes the table pointer, after which the shipped code reads `0x3C`.
    let player_table = platform::read_u32(W141_PTR_8043A1C8);
    let pindex = platform::read_u8(player_table as usize + 0x120E) as u32;
    let rec_tbl = platform::read_u32(W141_PTR_80439E98).wrapping_add(944u32.wrapping_mul(pindex));
    let rec_tbl = if platform::read_u32(rec_tbl as usize + 0x2C) == 0 {
        0usize
    } else {
        rec_tbl as usize
    };
    let count = platform::read_u16(obj + 2) as u32;
    let index = platform::read_u32(this + 0x3D4);
    let rec = platform::read_u32(rec_tbl + 0x3C)
        .wrapping_add(16u32.wrapping_mul(count.wrapping_add(index))) as usize;

    // observed: `lhax` + the `2^52 + 2^31` bias -> the signed halfword as `f32`;
    // the second halfword is negated before the conversion.
    let way_x = read_i16(rec) as f32;
    let way_y = -(read_i16(rec + 2) as f32);

    let dx = way_x - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let dy = way_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    let mut v = crate::platform::GuestLocal::new( [dx, dy, 0.0f32]);
    // observed: the four `fcmpo` guards - write the cache unless |dx| and |dy|
    // are both below 0.01 (`0x80B3121C` / `0x80B31220`).
    if dx <= -0.01 || dx >= 0.01 || dy <= -0.01 || dy >= 0.01 {
        write_f32(this + 0x3F8, dx);
        write_f32(this + 0x3FC, dy);
        write_f32(this + 0x400, 0.0);
    } else {
        v[0] = read_f32(this + 0x3F8);
        v[1] = read_f32(this + 0x3FC);
        v[2] = read_f32(this + 0x400);
    }
    w141_normalize3(v.as_mut_ptr());

    let horizontal = w141_sqrtf(v[0] * v[0] + v[2] * v[2]);
    let pitch = w141_angle16(v[1] as f64, horizontal as f64);
    let yaw = w141_angle16(v[0] as f64, v[2] as f64);

    if (flags >> 19) & 1 == 1 {
        platform::write_u16(this + 0x3E4, pitch as u16);
        platform::write_u16(this + 0x3E6, yaw as u16);
        platform::write_u16(this + 0x3E8, 0);
    } else {
        let _ = w141_step_angle((this + 0x3E4) as u32, pitch as i32, 1, 100, 100);
        let _ = w141_step_angle((this + 0x3E6) as u32, yaw as i32, 1, 100, 100);
    }

    // observed: the sinusoidal step is rebuilt from the smoothed angles; the
    // 1/256 (`0x80B31224`) scale is applied before each `sin`/`cos`.
    let cos_pitch = w141_cos16(read_i16(this + 0x3E4) as u16 as f32 * (1.0 / 256.0));
    let sin_yaw = w141_sin16(read_i16(this + 0x3E6) as u16 as f32 * (1.0 / 256.0));
    let sin_pitch = w141_sin16(read_i16(this + 0x3E4) as u16 as f32 * (1.0 / 256.0));

    // observed: `0x8015F140(this+0xE8, rec+4, 1.0, rec+8, 1.0e-4)`.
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
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(0.0);

    // observed: `0x80B3122C` = 0.1 margin on both raw waypoint coordinates.
    if px < way_x + 0.1 && way_x - 0.1 < px {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(way_x);
    }
    if py < way_y + 0.1 && way_y - 0.1 < py {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(way_y);
    }

    // observed: the arrival test is `(d >= 0 && way <= pos) || (d <= 0 && pos <= way)`
    // on both axes, built from `fcmpu` + `cror 2,1,2` / `cror 2,0,2`.
    let cx = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let cy = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let inside_x = (v[0] >= 0.0 && way_x <= cx) || (v[0] <= 0.0 && cx <= way_x);
    let inside_y = (v[1] >= 0.0 && way_y <= cy) || (v[1] <= 0.0 && cy <= way_y);
    if inside_x && inside_y {
        if platform::read_u32(this + 0x3E0) != 0 {
            let word = read_i16(rec + 0xC);
            platform::write_u16(this + 0x3D8, word as u16);
            if word != 0 {
                w141_vcall((this + 0x394) as u32, 0x18, crate::platform::rel(W141_MSG_80B77650));
            }
        }
        platform::write_u32(this + 0x3E0, 1);

        let mut next = platform::read_u32(this + 0x3D4)
            .wrapping_add(platform::read_u32(this + 0x3D0));
        if platform::read_u16(obj + 4) as u32 <= next {
            // observed: `rlwinm r0,0x04,16,30,31` keeps `(flags >> 16) & 3`.
            match (flags >> 16) & 3 {
                0 => w141_vcall((this + 0x394) as u32, 0x18, crate::platform::rel(W141_MSG_80B776D0)),
                1 => next = (flags >> 8) & 0xF,
                2 => w141_vcall((this + 0x394) as u32, 0x18, crate::platform::rel(W141_MSG_80B77710)),
                _ => {}
            }
        }
        platform::write_u32(this + 0x3D4, next);
    }
}
