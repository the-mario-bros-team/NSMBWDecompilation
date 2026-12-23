//! `TextWriter`: 6 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecTextWriterCalcRect};
use crate::game::layouts::TextWriter;
use crate::game::worldmap::*;


/// Constructs a transform/position record at `param_1`.
///
/// Writes `0xFFFFFFFF` and four `0xFF` bytes at `+0x00` (the second write is
/// redundant but observable), zeros `+0x04..+0x0C`, stores `8.0f` at `+0x10`,
/// `16.0f` at `+0x14` and the type word `0x80321BD8` at `+0x18`, then calls
/// `0x8022DDE0(+0x1C)`. If the SDA pointer at `r13-0x53F0` is non-null, it is
/// copied to `+0x64` and `0x8022D2F0(16.0, -16.0, +0x1C)` is called.
///
/// `// inferred:` a render-transform constructor. The constants and call order
/// are explicit; the object type is not named.
///
/// # Original
/// - Ghidra: `FUN_80106EE0` at `0x80106EE0` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106ee0_FUN_80106ee0.c`
///
/// # Arguments
/// - `param_1`: writable record of at least `0x68` bytes.
///
/// # Returns
/// `param_1`, unchanged (constructor convention).
///
/// # Side effects
/// Writes the fields listed above and calls `0x8022DDE0` plus optionally
/// `0x8022D2F0`.
///
/// # Safety
/// The record must be writable, and both callees must accept the pointers and
/// doubles shown.
///
/// # Confidence
/// medium - stores are exact, but both callees and the record type are unknown.
pub unsafe fn text_writer_construct(param_1: usize) -> usize {
    let text_writer = TextWriter::at(param_1);
    // observed: r2 constants loaded before the field stores.
    let zero = platform::read_u32(R2_5E38_ZERO);
    let eight = platform::read_u32(R2_5E34_EIGHT);
    let sixteen = platform::read_u32(R2_5E30_SIXTEEN);
    let text = TextWriter::at(param_1);
    text.set_color(0xFFFF_FFFF);
    text.set_unk_0c(f32::from_bits(zero));
    text.set_unk_08(f32::from_bits(zero));
    text.set_unk_04(f32::from_bits(zero));
    // observed: redundant byte writes after the 0xFFFFFFFF word store.
    text_writer.set_unk_0(0xFF);
    text_writer.set_unk_1(0xFF);
    text_writer.set_unk_2(0xFF);
    text_writer.set_unk_3(0xFF);
    text.set_x(f32::from_bits(eight));
    text.set_y(f32::from_bits(sixteen));
    TextWriter::at(param_1).set_unk_0_by_1(TextWriter::OFFSET_VPTR, VTABLE_80321BD8 as u32);
    // observed: `param_1 + 7` on an undefined4* is byte offset 0x1C.
    platform::call1(FUN_8022DDE0, text.writer_addr());
    let optional = platform::read_u32(SDA_53F0_PTR);
    if optional != 0 {
        text.set_writer_font(optional);
        call_f64_f64_u32(
            FUN_8022D2F0,
            read_f32(R2_5E30_SIXTEEN) as f64,
            read_f32(R2_5E2C_NEG16) as f64,
            text.writer_addr(),
        );
    }
    param_1
}

/// Writes a 2-D position and refreshes the transform scale.
///
/// Both doubles are narrowed to `f32` and stored at `+0x10` and `+0x14`; the
/// narrowed values are then widened back to doubles for
/// `0x8022D2F0(x, y, param_3 + 0x1C)`.
///
/// # Original
/// - Ghidra: `FUN_80106FA0` at `0x80106FA0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106fa0_FUN_80106fa0.c`
///
/// # Arguments
/// - `param_1`: x position as a double; stored as `f32`.
/// - `param_2`: y position as a double; stored as `f32`.
/// - `param_3`: transform record address.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10`, `+0x14` and the scale fields written by `0x8022D2F0`.
///
/// # Safety
/// The record must be writable and `0x8022D2F0` must accept the arguments.
///
/// # Confidence
/// high - the narrowing order and call arguments are explicit.
pub unsafe fn text_writer_set_font_size(param_1: f64, param_2: f64, param_3: usize) {
    let x = param_1 as f32;
    let y = param_2 as f32;
    let text = TextWriter::at(param_3);
    text.set_x(x);
    text.set_y(y);
    call_f64_f64_u32(
        FUN_8022D2F0,
        x as f64,
        y as f64,
        text.writer_addr(),
    );
}

/// Applies a 100-byte scene/transform record to `object+0x1C`.
///
/// Runs the record constructor `0x802BF3D0` and two reset steps
/// (`0x802BF540`, `0x802BF650`) on a stack record, applies the shared object at
/// `0x80424558` through `0x801C9940`, commits the inline transform at
/// `object+0x1C` with `0x8022C9C0`, and clears the deferred render flag with
/// `0x801C5860(0)`.
///
/// # Original
/// - Ghidra: `FUN_80106FC0` at `0x80106FC0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106fc0_FUN_80106fc0.c`
///
/// # Arguments
/// * `object` - scene object whose inline transform record starts at `+0x1C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 100-byte stack record, commits the transform, and clears the
/// renderer flag through `0x801C5860`.
///
/// # Safety
/// `object` must be live and `+0x1C` must be a valid transform record for
/// `0x8022C9C0`.
///
/// # Confidence
/// medium - the call order is explicit; the record layout belongs to the three
/// callees and is not visible in this body.
pub unsafe fn wm_transform_scene_apply(object: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u8; 100]);
    let record_ptr = record.as_mut_ptr() as u32;
    platform::call1(FUN_802BF3D0, record_ptr);
    platform::call1(FUN_802BF540, record_ptr);
    platform::call1(FUN_802BF650, record_ptr);
    // observed: Ghidra calls this as `thunk_FUN_801c9940`, i.e. a local thunk
    // to the body at 0x801C9940.
    platform::call2(FUN_801C9940, G_80424558 as u32, 0);
    platform::call1(FUN_8022C9C0, TextWriter::at(object).writer_addr());
    platform::call1(FUN_801C5860, 0);
}

/// Restores the renderer channel/light state after a scene record.
///
/// Calls `0x802BED10` (default light colours) and then selects colour channel
/// `0`, source `7` and enable `1` through `0x801C8E70`, which writes the
/// channel control word at `0xCC008000`.
///
/// # Original
/// - Ghidra: `FUN_80107020` at `0x80107020` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107020_FUN_80107020.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the renderer light and channel registers.
///
/// # Safety
/// Must run on the game thread with the GX/renderer initialised.
///
/// # Confidence
/// medium - the calls are explicit; the channel/source meanings are inferred
/// from the callee bodies.
pub unsafe fn wm_render_light_reset() {
    platform::call0(FUN_802BED10);
    platform::call3(FUN_801C8E70, 0, 7, 1);
}

/// Formats one text line into a text record and commits it.
///
/// In plain English: "run `vsnprintf` into a 0x400-byte buffer, copy the
/// record's first word into `+0x34`, copy three record bytes around, then run
/// the two text-run commits."
///
/// # Original
/// - Ghidra: `FUN_80107050` at `0x80107050` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107050_FUN_80107050.c`
///
/// # Arguments
/// - `dest`: destination text record (`r3`).
/// - `format`: format string (`r4`).
/// - `gpr`: the variadic integer/pointer words `r5..r10`.
/// - `fpr`: the variadic floating-point words `f1..f8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the formatted text into a stack buffer, stores the record's first
/// word at `+0x34`, copies `+0x03` to `+0x5E`, copies `+0x04`/`+0x08` to
/// `+0x48`/`+0x4C`, and calls the two text-run helpers with `+0x1C`.
///
/// # Safety
/// `dest` must be a live text record, `format` NUL-terminated, and the format
/// string must match the supplied `gpr`/`fpr` words.
///
/// # Confidence
/// low - the save block, the `0x02000000` `va_list` word, the formatter call,
/// the big-endian word store and the three copies are literal; `// partial:`
/// the caller's overflow-argument area (`&stack0x00000008`) is passed as null
/// and the `$cr1` guard around the float save area is not expressible, so all
/// eight doubles are stored unconditionally.
pub unsafe fn text_writer_print(dest: usize, format: u32, gpr: [u32; 6], fpr: [f64; 8]) {
    let dest_view = TextWriter::at(dest);
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x40C]);
    let mut save_area = crate::platform::GuestLocal::new( [0u32; 24]);
    save_area[0] = dest as u32;
    save_area[1] = format;
    save_area[2..8].copy_from_slice(&gpr);
    let mut index = 0;
    while index < 8 {
        w111_write_f64(
            save_area.as_mut_ptr() as usize + 0x20 + index * 8,
            fpr[index],
        );
        index += 1;
    }
    let mut descriptor = crate::platform::GuestLocal::new( [0u32; 3]);
    descriptor[0] = 0x0200_0000;
    descriptor[1] = 0;
    descriptor[2] = save_area.as_mut_ptr() as u32;
    platform::call4(
        W111_FUN_802E15DC,
        buffer.as_mut_ptr() as u32,
        0x400,
        format,
        descriptor.as_mut_ptr() as u32,
    );

    let writer = TextWriter::at(dest);
    let head = writer.color();
    // observed: the export stores the word as four big-endian bytes at
    // `+0x34..+0x37`, which is a plain 32-bit store on the PowerPC target. The
    // same word is also written to a scratch local that has no reader.
    writer.set_writer_color(head);
    platform::call1(W111_FUN_8022D9A0, writer.writer_addr());
    // `+0x03` is the alpha byte of the colour.
    writer.set_writer_alpha(dest_view.unk_3());
    platform::call1(W111_FUN_8022D9A0, writer.writer_addr());
    writer.set_writer_scale_x(writer.unk_04().to_bits());
    writer.set_writer_scale_y(writer.unk_08().to_bits());
    let length = platform::call1(W111_FUN_802DC69C, buffer.as_mut_ptr() as u32);
    platform::call3(
        W111_FUN_8022EED0,
        writer.writer_addr(),
        buffer.as_mut_ptr() as u32,
        length,
    );
}

/// Measures one formatted text line into a clamped screen rectangle.
///
/// In plain English: "format the line, measure its rendered width and height,
/// then write `[x0, y0, x1, y1]` where each axis is clamped between the
/// measured value and the shared edge constant."
///
/// # Original
/// - Ghidra: `FUN_80107170` at `0x80107170` (320 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107170_FUN_80107170.c`
///
/// # Arguments
/// - `rect`: four-float destination (`r3`), `[x0, y0, x1, y1]`.
/// - `text`: text-record base (`r4`); the line is measured at `text + 0x1C`.
/// - `format`: format string (`r5`).
/// - `gpr`: the variadic integer/pointer words `r6..r10`.
/// - `fpr`: the variadic floating-point words `f1..f8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats up to `0x400` bytes into a stack buffer, measures width and height
/// with `0x8022DFB0`/`0x8022E1C0`, and writes the four clamped floats to
/// `rect`.
///
/// # Safety
/// `rect` must be writable for 16 bytes, `text` live, and `format` must match
/// the supplied `gpr`/`fpr` words.
///
/// # Confidence
/// low - the `0x03000000` descriptor word, the two measurement calls and all
/// four clamps are literal; `// partial:` the overflow-argument area and the
/// `$cr1` float-save guard are not expressible, so all eight doubles are
/// stored unconditionally.
pub unsafe fn text_writer_calc_rect(rect: usize, text: usize, format: u32, gpr: [u32; 5], fpr: [f64; 8]) {
    let rect_view = RecTextWriterCalcRect::at(rect);
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x40C]);
    let mut save_area = crate::platform::GuestLocal::new( [0u32; 24]);
    save_area[0] = rect as u32;
    save_area[1] = text as u32;
    save_area[2] = format;
    save_area[3..8].copy_from_slice(&gpr);
    let mut index = 0;
    while index < 8 {
        w111_write_f64(
            save_area.as_mut_ptr() as usize + 0x20 + index * 8,
            fpr[index],
        );
        index += 1;
    }
    let mut descriptor = crate::platform::GuestLocal::new( [0u32; 3]);
    descriptor[0] = 0x0300_0000;
    descriptor[1] = 0;
    descriptor[2] = save_area.as_mut_ptr() as u32;
    platform::call4(
        W111_FUN_802E15DC,
        buffer.as_mut_ptr() as u32,
        0x400,
        format,
        descriptor.as_mut_ptr() as u32,
    );

    let measure_width = crate::platform::guest_fn!(W111_FUN_8022DFB0, fn(usize, u32) -> f64);
    let measure_height = crate::platform::guest_fn!(W111_FUN_8022E1C0, fn(usize, u32) -> f64);
    let width = measure_width(text + TextWriter::OFFSET_WRITER, buffer.as_mut_ptr() as u32);
    let height = measure_height(text + TextWriter::OFFSET_WRITER, buffer.as_mut_ptr() as u32);

    let mut left = width;
    if (read_f32(W111_R2_5E38) as f64) < width {
        left = read_f32(W111_R2_5E38) as f64;
    }
    rect_view.set_unk_0(left as f32);
    let mut right = width;
    if width < read_f32(W111_R2_5E38) as f64 {
        right = read_f32(W111_R2_5E38) as f64;
    }
    rect_view.set_unk_8(right as f32);

    let mut top = height;
    if (read_f32(W111_R2_5E38) as f64) < height {
        top = read_f32(W111_R2_5E38) as f64;
    }
    rect_view.set_unk_4(top as f32);
    let mut bottom = height;
    if height < read_f32(W111_R2_5E38) as f64 {
        bottom = read_f32(W111_R2_5E38) as f64;
    }
    rect_view.set_unk_c(bottom as f32);
}
