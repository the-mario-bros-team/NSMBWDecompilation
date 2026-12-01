//! `daEnFireBar_c`: 7 functions.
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


/// Deleting destructor of `daEnFireSnake_c`.
///
/// The export is emitted before the constructor in this run, so it is the
/// class-level teardown: clear through `0x8015F800(object, 0)`, then free the
/// storage when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80a570a0` at `0x80A570A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a570a0_FUN_80a570a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: actor being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a live `daEnFireSnake_c` instance.
///
/// # Confidence
/// high - the guard, both calls and the mode test are literal.
pub unsafe fn fn_80a570a0(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, object as u32);
        }
    }
    object
}

/// First argument-swapping forwarder of `daEnFireSnake_c`.
///
/// # Original
/// - Ghidra: `FUN_80a571c0` at `0x80A571C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a571c0_FUN_80a571c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - only the argument reshuffle is certain.
pub unsafe fn fn_80a571c0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second argument-swapping forwarder, identical to [`fn_80a571c0`].
///
/// # Original
/// - Ghidra: `FUN_80a571f0` at `0x80A571F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a571f0_FUN_80a571f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80a571c0`]; only the address differs.
pub unsafe fn fn_80a571f0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}

/// Empty 4-byte hook at the end of the `center_firebar` block.
///
/// # Original
/// - Ghidra: `FUN_80a56b00` at `0x80A56B00` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56b00_FUN_80a56b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export is a bare `blr`.
pub unsafe fn fn_80a56b00() {}

/// Empty 4-byte hook before the `daEnFireSnake_c` tail.
///
/// # Original
/// - Ghidra: `FUN_80a56db0` at `0x80A56DB0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56db0_FUN_80a56db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export is a bare `blr`.
pub unsafe fn fn_80a56db0() {}

// --- 130b.1 `0x80A56B10` firebar model emitter ------------------------------

/// Binds the three firebar render holders to this frame's segment table.
///
/// The first three calls emit the actor's own position (lifted by `8.0`); then
/// each of the `+0x2484` offset entries at `+0x1EF0/+0x1EF4` (stride `0xC`) is
/// emitted, and when `+0x2486 == 1` the mirrored half at index `i + n` is
/// emitted too. Every emit is the holder's own vtable slot `+0xA0` with the
/// model name, the position and the `1.0` scale triple. The table is written by
/// [`fn_80a56920`]; the two bodies are the writer/reader pair of the
/// `+0x1EF0` ring.
///
/// # Original
/// - Ghidra: `FUN_80a56b10` at `0x80A56B10` (672 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a56b10_FUN_80a56b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the firebar actor; `+0xAC..+0xB4` world position, `+0x20D0`/
///   `+0x2208`/`+0x2340` the three embedded holders, `+0x2484` u16 segment
///   count, `+0x2486` s16 mirror flag.
///
/// # Side effects
/// Calls nine virtual emit methods per segment half; no direct writes.
///
/// # Safety
/// `this` must be the allocated actor and all three holders must already have
/// been constructed (`0x80A55DE0` is the only caller).
///
/// # Confidence
/// high - the three names, the two `0x138`-byte holder strides, the `0xC` table
/// stride and the `8.0` bias are all literal.
pub unsafe fn fn_80a56b10(this: usize) {
    let this_x = read_f32(this + 0xAC);
    let this_y = read_f32(this + 0xB0);
    let this_z = read_f32(this + 0xB4);
    let y_bias = read_f32(crate::platform::rel(0x80B2_CEF0));

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    write_f32(base, this_x);
    write_f32(base + 4, this_y + y_bias);
    write_f32(base + 8, this_z);

    let mut scale = crate::platform::GuestLocal::new( [0u32; 3]);
    let first_scale = platform::read_u32(crate::platform::rel(0x80B2_CEE0));
    scale[0] = first_scale;
    scale[1] = first_scale;
    scale[2] = first_scale;

    w148_emit(this + 0x20D0, crate::platform::rel(0x80B4_67C4), position.as_ptr(), scale.as_ptr());
    w148_emit(this + 0x2208, crate::platform::rel(0x80B4_67B0), position.as_ptr(), scale.as_ptr());
    w148_emit(this + 0x2340, crate::platform::rel(0x80B4_679C), position.as_ptr(), scale.as_ptr());

    let second_scale = platform::read_u32(crate::platform::rel(0x80B2_CEEC));
    scale[0] = second_scale;
    scale[1] = second_scale;
    scale[2] = second_scale;

    let count = platform::read_u16(this + 0x2484) as usize;
    let mirror = read_i16(this + 0x2486) == 1;
    for i in 0..count {
        write_f32(base, this_x + read_f32(this + 0x1EF0 + i * 0xC));
        write_f32(
            base + 4,
            this_y + (y_bias + read_f32(this + 0x1EF4 + i * 0xC)),
        );
        write_f32(base + 8, this_z);

        w148_emit(this + 0x20D0, crate::platform::rel(0x80B4_67C4), position.as_ptr(), scale.as_ptr());
        w148_emit(this + 0x2208, crate::platform::rel(0x80B4_67B0), position.as_ptr(), scale.as_ptr());
        w148_emit(this + 0x2340, crate::platform::rel(0x80B4_679C), position.as_ptr(), scale.as_ptr());

        if mirror {
            let j = i + count;
            write_f32(base, this_x + read_f32(this + 0x1EF0 + j * 0xC));
            write_f32(
                base + 4,
                this_y + (y_bias + read_f32(this + 0x1EF4 + j * 0xC)),
            );
            write_f32(base + 8, this_z);

            w148_emit(this + 0x20D0, crate::platform::rel(0x80B4_67C4), position.as_ptr(), scale.as_ptr());
            w148_emit(this + 0x2208, crate::platform::rel(0x80B4_67B0), position.as_ptr(), scale.as_ptr());
            w148_emit(this + 0x2340, crate::platform::rel(0x80B4_679C), position.as_ptr(), scale.as_ptr());
        }
    }
}
