//! `daEnCoinJump_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// State entry: decodes the `+0x8DC` mode word into three tables, probes the
/// current position and either arms the hit path or clears the flag.
///
/// # Original
/// - Ghidra: `FUN_80a44ba0` at `0x80A44BA0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44ba0_FUN_80a44ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; mode at `+0x8DC`, table index at `+0x8E0`, position at
///   `+0xAC`/`+0xB0`/`+0xB4`, heading flag byte at `+0x38F`.
///
/// # Side effects
/// Writes `+0xEC` from the 3.5/3.75/4.0/3.0 table at `0x80B2C768`, `+0xE8`
/// from the 0.5/-0.5/1.0/-1.0 table at `0x80B2C748`, `+0xF0` from the 0.0
/// word at `0x80B2C734` and `+0x8D0` from the Ã‚±0.3 table at `0x80B2C778`.
/// Calls `0x80027510`, then the four-argument ground query `0x80075270`.
/// Query results `1` or `2` set `+0x45D`, copy `+0x114`/`+0xF8` to
/// `+0x4F0`/`+0x4F4` and call `0x80027710`; any other result clears
/// `+0x45D`. Finally clears `+0x74A` and calls `0x80027A70`.
///
/// # Safety
/// `this` must be a live instance; the query output block is a local
/// four-word buffer.
///
/// # Confidence
/// medium - every table offset and store is literal, but which physical
/// quantity `+0xE8`/`+0xEC`/`+0x8D0` feed is inferred from the table shapes.
pub unsafe fn fn_80a44ba0(this: usize) {
    let mode = platform::read_u32(this + 0x8DC);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_TBL_80B2C768) + ((mode >> 1) & 0xC) as usize)));
    let index = ((mode & 6) as i32 + platform::read_i32(this + 0x8E0)) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_TBL_80B2C748) + index * 4)));
    let speed = platform::read_u32(
        crate::platform::rel(EN59_TBL_80B2C778) + platform::read_i32(this + 0x8E0) as usize * 4,
    );
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_DAT_80B2C734))));
    platform::write_u32(this + 0x8D0, speed);
    call2(EN59_FN_80027510, this as u32, 0);

    let mut probe = crate::platform::GuestLocal::new( [0u32; 4]);
    probe[0] = platform::read_u32(crate::platform::rel(EN59_DAT_80B2C734));
    let status = call4_f64x2(
        EN59_FN_80075270,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        probe.as_mut_ptr() as u32,
    );
    if status.wrapping_sub(1) < 2 {
        platform::write_u8(this + 0x45D, 1);
        platform::write_u32(this + 0x4F0, crate::game::layouts::DBaseActor::at(this as usize).gravity().to_bits());
        platform::write_u32(this + 0x4F4, crate::game::layouts::DBaseActor::at(this as usize).speed_target().y().to_bits());
        call1(EN59_FN_80027710, this as u32);
    } else {
        platform::write_u8(this + 0x45D, 0);
    }
    platform::write_u8(this + 0x74A, 0);
    call1(EN59_FN_80027A70, this as u32);
}

/// Main per-frame update: steps the holder, the sweep and the ground checks,
/// reflects the `+0x8D0` speed when both contact bits are set, and commits.
///
/// # Original
/// - Ghidra: `FUN_80a44ca0` at `0x80A44CA0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a44ca0_FUN_80a44ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; sweep speed at `+0x8D0`, holder at `+0x534`.
///
/// # Side effects
/// Calls `0x8007F950`, `0x8006CDE0`, `0x800955F0` and `0x80027A70`; when the
/// last returns `0` it probes with `0x80027B00` and, if both bit `3` and
/// bit `2` are set in the result, negates `+0x8D0`. A non-zero `0x80065110`
/// then calls `0x80027D00`. The frame ends with `0x80027A60`, `0x800276B0`,
/// `0x80027D70` and the `0x8007FDA0` holder step.
///
/// # Safety
/// All callees must be valid for a live actor; `this` writable.
///
/// # Confidence
/// medium - the guards, the bit tests and every call are literal; the callee
/// roles and the physical meaning of `+0x8D0` are inferred.
pub unsafe fn fn_80a44ca0(this: usize) {
    call1(EN59_FN_8007F950, (this + 0x534) as u32);
    call1(EN59_FN_8006CDE0, this as u32);
    call1(EN59_FN_800955F0, this as u32);
    if call1(EN59_FN_80027A70, this as u32) == 0 {
        let flags = call4_f64(
            EN59_FN_80027B00,
            read_f32(this + 0x8D0) as f64,
            this as u32,
            1,
            0,
        );
        if (flags & 8) != 0 && (flags & 4) != 0 {
            write_f32(this + 0x8D0, -read_f32(this + 0x8D0));
        }
        if call1(EN59_FN_80065110, this as u32) != 0 {
            call1(EN59_FN_80027D00, this as u32);
        }
    }
    call1(EN59_FN_80027A60, this as u32);
    call1(EN59_FN_800276B0, this as u32);
    call1(EN59_FN_80027D70, this as u32);
    call1(EN59_FN_8007FDA0, (this + 0x534) as u32);
}
