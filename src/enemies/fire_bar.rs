//! `daEnFireBar_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// --- 129c.1 `0x80A56920` segment-table ring fill ----------------------------

/// Fills the `+0x1EF0` position table with a ring of growing radius.
///
/// `+0x2480` advances by `+0x2482` every frame. For each of the `+0x2484`
/// slots the body writes a zero to `+0x5E8`, places the slot at
/// `radius * (cos, sin)` of the current angle, copies the pair to
/// `+0x56C`/`+0x570`, and, when `+0x2486 == 1`, repeats the mirror half with
/// the angle shifted by `0x8000`. The radius starts at `12.0` and grows by
/// `12.0` per slot.
///
/// # Original
/// - Ghidra: `FUN_80a56920` at `0x80A56920` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56920_FUN_80a56920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segment owner; `+0x2480`/`+0x2482` angle and step,
///   `+0x2484` u16 count, `+0x2486` mirror flag.
///
/// # Side effects
/// Writes the angle, the two tables and the `+0x56C` copies.
///
/// # Safety
/// `this` and both tables must be sized `2n` when the mirror flag is set.
///
/// # Confidence
/// medium - the loop, strides and four `qr3` sites are literal; the sine and
/// cosine table identities were verified from `work/dol/main.elf`, and the
/// `12.0`/`1/256`/`8.0` roles are read from the cited words.
pub unsafe fn fn_80a56920(this: usize) {
    let angle = read_i16(this + 0x2480).wrapping_add(read_i16(this + 0x2482));
    platform::write_u16(this + 0x2480, angle as u16);

    let count = platform::read_u16(this + 0x2484) as usize;
    let base_radius = read_f32(crate::platform::rel(0x80B2_CEF8));
    let unit = read_f32(crate::platform::rel(0x80B2_CEFC));
    let y_offset = read_f32(crate::platform::rel(0x80B2_CEF0));
    let mut radius = base_radius;

    for i in 0..count {
        platform::write_u16(this + 0x5E8 + i * 0xA4, 0);
        let phase = (read_i16(this + 0x2480) as u16) as f32 * unit;
        let cosine = w147_cos16(phase);
        let sine = w147_sin16(phase);
        write_f32(this + 0x1EF0 + i * 0xC, radius * cosine);
        write_f32(this + 0x1EF4 + i * 0xC, radius * sine);
        platform::write_u32(
            this + 0x56C + i * 0xA4,
            platform::read_u32(this + 0x1EF0 + i * 0xC),
        );
        write_f32(this + 0x570 + i * 0xA4, y_offset + radius * sine);

        if platform::read_u16(this + 0x2486) == 1 {
            let j = i + count;
            platform::write_u16(this + 0x5E8 + j * 0xA4, 0);
            let mirror_angle = (read_i16(this + 0x2480) as u16 ^ 0x8000) as i16;
            let phase = (mirror_angle as u16) as f32 * unit;
            let cosine = w147_cos16(phase);
            let sine = w147_sin16(phase);
            write_f32(this + 0x1EF0 + j * 0xC, radius * cosine);
            write_f32(this + 0x1EF4 + j * 0xC, radius * sine);
            platform::write_u32(
                this + 0x56C + j * 0xA4,
                platform::read_u32(this + 0x1EF0 + j * 0xC),
            );
            write_f32(this + 0x570 + j * 0xA4, y_offset + radius * sine);
        }

        radius += base_radius;
    }
}
