//! `daTagWind_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaTagWind};


/// Steps the three-state fade driver of the `+0x394` light/envelope block.
///
/// While both `+0x3A8` and `+0x3AC` are positive the state `+0x3B0` advances
/// its counter `+0x3B4` and re-arms `0x8015F140` with the matching
/// `(target, rate, limit, band)` tuple: state `0` runs up to `180` frames with
/// `(0.1 / +0x398, 0.5, 0.1, 0.01)`, state `1` up to `+0x3A8` frames with
/// `(1.0, 0.025, 0.01, 0.001)` and state `2` up to `+0x3AC` frames with
/// `(0.0, 0.025, 0.01, 0.001)`; all three wrap back to `0`, `2` and `0`
/// respectively. Afterwards the driver `[0x80429D64]` slot `+0x2C` is cued with
/// `0x30B` and the sign-extended `1000.0 * +0x398 * +0x39C`, and `+0x394`
/// receives `+0x3A0 * +0x398 * +0x39C`.
///
/// # Original
/// - Ghidra: `FUN_8073f440` at `0x8073F440` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8073f440_FUN_8073f440.c`
///
/// # Arguments
/// * `param_1` - light actor; state `+0x3B0`, counter `+0x3B4`, frame limits
///   `+0x3A8`/`+0x3AC`, blend slot `+0x39C`, scales `+0x398`/`+0x3A0`,
///   output `+0x394`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0x3B0`, `+0x3B4` and `+0x394`, calls `0x8015F140` at most once and
/// one driver virtual.
///
/// # Safety
/// `param_1` must be live, the blend slot `+0x39C` initialised and the driver
/// at `0x80429D64` constructed.
///
/// # Confidence
/// high - the three state bodies, the `180` frame budget, the four float
/// arguments of each `0x8015F140` call (all at `0x807CDEF8..0x807CDF1C`), the
/// `extsh` (`0x7c050734`) clamp of the cued height and the final
/// `+0x3A0 * (+0x398 * +0x39C)` product are read out of the raw words.
pub unsafe fn step_tag_wind_fade_8073f440(param_1: usize) -> u32 {
    let limit_a = DaTagWind::at(param_1).unk_3a8();
    let limit_b = DaTagWind::at(param_1).unk_3ac();

    if limit_a > 0 && limit_b > 0 {
        let state = DaTagWind::at(param_1).unk_3b0();
        let counter = DaTagWind::at(param_1).unk_3b4();

        if state == 0 {
            if counter > 180 {
                DaTagWind::at(param_1).set_unk_3b4(0);
                DaTagWind::at(param_1).set_unk_3b0(1);
            } else {
                DaTagWind::at(param_1).set_unk_3b4(counter + 1);
            }
            call_f32x4_u32(
                0x8015_F140,
                0.1f32 * (1.0f32 / DaTagWind::at(param_1).unk_398()),
                0.5f32,
                0.1f32,
                0.01f32,
                (param_1 + DaTagWind::OFFSET_UNK_39C) as u32,
            );
        } else if state == 1 {
            if counter > limit_a {
                DaTagWind::at(param_1).set_unk_3b4(0);
                DaTagWind::at(param_1).set_unk_3b0(2);
            } else {
                DaTagWind::at(param_1).set_unk_3b4(counter + 1);
            }
            call_f32x4_u32(
                0x8015_F140,
                1.0f32,
                0.025f32,
                0.01f32,
                0.001f32,
                (param_1 + DaTagWind::OFFSET_UNK_39C) as u32,
            );
        } else if state == 2 {
            if counter > limit_b {
                DaTagWind::at(param_1).set_unk_3b4(0);
                DaTagWind::at(param_1).set_unk_3b0(0);
            } else {
                DaTagWind::at(param_1).set_unk_3b4(counter + 1);
            }
            call_f32x4_u32(
                0x8015_F140,
                0.0f32,
                0.025f32,
                0.01f32,
                0.001f32,
                (param_1 + DaTagWind::OFFSET_UNK_39C) as u32,
            );
        }
    }

    let driver = platform::read_u32(0x8042_9D64) as usize;
    let vtable = platform::read_u32(driver) as usize;
    let play = platform::read_u32(vtable + 0x2C) as usize;
    // observed: `fctiwz` truncates toward zero, then `extsh` narrows to `s16`.
    let height = ((DaTagWind::at(param_1).unk_398() * 1000.0f32)
        * DaTagWind::at(param_1).unk_39c()) as i32;
    abi_call4!(play, driver, 0x30B, height as i16 as i32, 0);

    platform::write_f32(
        param_1 + DaTagWind::OFFSET_UNK_394,
        DaTagWind::at(param_1).unk_3a0()
            * (DaTagWind::at(param_1).unk_398() * DaTagWind::at(param_1).unk_39c()),
    );
    1
}
