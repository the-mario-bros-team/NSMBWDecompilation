//! `LytTextBox_c`: 4 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800C9E80
// ---------------------------------------------------------------------------

/// Formats one message string into the shared text buffer and draws it.
///
/// The eight-argument `0x800E71C0` formatter writes into the fixed
/// `0x80359538` buffer with a `0x200` cap; the packed result length (low
/// sixteen bits) is then handed to the `+0x80` virtual slot of the writer.
///
/// # Original
/// - Ghidra: `FUN_800c9e80` at `0x800C9E80` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9e80_FUN_800c9e80.c`
/// - observed: `local_18[0] = 0;`,
///   `FUN_800e71c0(&DAT_80359470,param_2,&DAT_80359538,0x200,local_18,param_3,
///   param_4,param_5);` and
///   `(**(code **)(*param_1 + 0x80))(param_1,&DAT_80359538,0,local_18[0] & 0xffff);`
///
/// # Arguments
/// - `this`: text writer whose vtable has the `+0x80` draw slot.
/// - `format`: format id passed to the formatter.
/// - `a3`, `a4`, `a5`: three substitution words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the shared `0x200`-byte buffer and draws one string.
///
/// # Safety
/// `this` must be a live text writer; the formatter and buffer must be live.
///
/// # Confidence
/// high - both calls and all eight arguments are literal; only the formatter's
/// internal role is unknown.
pub unsafe fn fn_800c9e80(this: usize, format: u32, a3: u32, a4: u32, a5: u32) {
    let mut length = crate::platform::GuestLocal::new( [0u32; 1]);
    w93_call8(
        0x800E_71C0,
        W93_TEXT_FORMAT_TABLE as u32,
        format,
        W93_TEXT_BUFFER as u32,
        0x200,
        length.as_mut_ptr() as u32,
        a3,
        a4,
        a5,
    );
    let vtable = read_u32(this) as usize;
    let draw = read_u32(vtable + 0x80) as usize;
    platform::call4(
        draw,
        this as u32,
        W93_TEXT_BUFFER as u32,
        0,
        length[0] & 0xffff,
    );
}

// ---------------------------------------------------------------------------
// 0x800C9A60
// ---------------------------------------------------------------------------

/// Plays one animation `start`..`end` on the message record of a pane.
///
/// This is the variadic front-end of the message/animation system. It homes the
/// eight incoming argument words (`r3..r10`) - and, when CR1 bit 1 says a
/// floating-point argument was passed, the eight double-precision argument
/// registers (`f1..f8`) - into the `va_list` save areas, tags the list
/// `0x0500_0000` (`gpr = 5`, `fpr = 0`), stores the two frame words into the
/// global message state at `+0x3D0`/`+0x3D4`, and calls the message worker
/// `0x800C9B50` with the six argument words still in registers. The worker
/// formats the line through [`fn_800c9e80`] and draws it.
///
/// # Original
/// - Ghidra: `FUN_800c9a60` at `0x800C9A60` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9a60_FUN_800c9a60.c`
/// - observed: the `if ((bool)(in_cr1 >> 1 & 1)) { local_58 = param_1; ... }`
///   guard around the eight `undefined8` stores, the eight word stores
///   `local_78 .. local_5c = param_9 .. param_16`, the two pointers
///   `local_14 = &stack0x00000008` / `local_10 = &local_78`, the tag
///   `local_18 = 0x5000000`, and the two state stores
///   `*(iVar1 + 0x3d0) = param_11; *(iVar1 + 0x3d4) = param_12;` through
///   `iVar1 = *(int *)(unaff_r13 + -0x5704)`.
/// - observed: `FUN_800c9b50();` prints no argument list, so the six forwarded
///   registers below are the ones the body leaves untouched.
/// - inferred: the two frame roles. Every call site passes five words, for
///   example `FUN_800c9a60(pane, handle, 0x67, 0x32, 0)` from `0x80014FF0`;
///   `0x67`/`0x32` end up at state `+0x3D0`/`+0x3D4`, which is why they are
///   named `start`/`end`.
///
/// # Arguments
/// - `this`: `r3`, the animation owner (a pane of the message object).
/// - `handle`: `r4`, the animation handle.
/// - `start`: `r5`, first frame word; stored at message state `+0x3D0`.
/// - `end`: `r6`, second frame word; stored at message state `+0x3D4`.
/// - `tail`: `r7`, the fifth and last named word (`0` at every call site).
/// - `gpr`: `r8..r10`, the remaining register varargs.
/// - `fpr`: `f1..f8`, the floating-point varargs.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two message-state words, fills the `va_list` save areas on the
/// stack, and calls the message worker.
///
/// # Safety
/// The message state pointer at `r13-0x5704` must be live and writable at
/// `+0x3D0..+0x3D8`; `0x800C9B50` must be a live PowerPC function with this
/// integer ABI.
///
/// # Confidence
/// low - the save areas, the `0x0500_0000` `va_list` word, the two state stores
/// and the register set are literal, but the export prints the worker call with
/// no argument list, so the forwarded words are the caller's registers rather
/// than a proven prototype.
pub unsafe fn fn_800c9a60(
    this: u32,
    handle: u32,
    start: u32,
    end: u32,
    tail: u32,
    gpr: [u32; 3],
    fpr: [f64; 8],
) {
    // -0x78: the eight saved GPRs (r3..r10); the eight FPRs follow at -0x58,
    // which is `reg_save_area + 0x20`, the offset the MSL va_list expects.
    let mut save = crate::platform::GuestLocal::new( [0u32; 24]);
    save[0] = this;
    save[1] = handle;
    save[2] = start;
    save[3] = end;
    save[4] = tail;
    save[5..8].copy_from_slice(&gpr);
    let mut index = 0;
    while index < 8 {
        w112_write_f64(save.as_mut_ptr().add(8 + index * 2) as usize, fpr[index]);
        index += 1;
    }

    // -0x18: the va_list {register word, input_arg_area, register_save_area}.
    // 0x0500_0000 = gpr index 5 (five named words), fpr index 0.
    let mut va = [0u32; 3];
    va[0] = 0x0500_0000;
    // observed: `local_14 = &stack0x00000008` - the caller's stacked arguments.
    // The reconstruction has no stack-argument area of its own, so it is null.
    va[1] = 0;
    va[2] = save.as_mut_ptr() as u32;
    // The original builds the list for the worker's own `va_arg` reads, which
    // the export does not show; keeping the block is what makes the save-area
    // layout literal. Nothing in this reconstruction consumes it.
    let _ = va;

    let state = read_u32(W112_G_MESSAGE_STATE) as usize;
    write_u32(state + 0x3D0, start);
    write_u32(state + 0x3D4, end);

    w112_call8(
        W112_CALL_800C9B50,
        this,
        handle,
        start,
        end,
        tail,
        gpr[0],
        gpr[1],
        gpr[2],
    );
}

// ---------------------------------------------------------------------------
// 0x800C9DF0
// ---------------------------------------------------------------------------

/// Shows one formatted text line on a message record (three named arguments).
///
/// The second variadic front-end of the message system. It homes the eight
/// incoming argument words (`r3..r10`) and the eight argument doubles
/// (`f1..f8`) into the `va_list` save areas, tags the list `0x0300_0000`
/// (`gpr = 3`, `fpr = 0`), and calls [`fn_800c9e80`] with the three named words
/// plus the first two register varargs, which is exactly the five arguments
/// that formatter takes.
///
/// # Original
/// - Ghidra: `FUN_800c9df0` at `0x800C9DF0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9df0_FUN_800c9df0.c`
/// - observed: the `if ((bool)(in_cr1 >> 1 & 1)) { local_58 = param_1; ... }`
///   guard, the eight word stores `local_78 .. local_5c = param_9 .. param_16`,
///   `local_14 = &stack0x00000008`, `local_10 = &local_78`,
///   `local_18 = 0x3000000`, then `FUN_800c9e80();`.
/// - observed: `FUN_800c9e80` is already translated here as
///   `(this, format, a3, a4, a5)`, and the one call site in the image,
///   `FUN_800c9df0(param_3, auStack_28, 0)` from `0x800B3B60`, passes three
///   named words - the same count the `0x0300_0000` tag records.
/// - inferred: with `gpr = 3` the first vararg is `r6`, so the formatter's
///   `a3/a4/a5` are `r5`, `r6`, `r7`.
///
/// # Arguments
/// - `this`: `r3`, the message/text writer.
/// - `format`: `r4`, the format string handed to the formatter.
/// - `a3`: `r5`, first substitution word.
/// - `gpr`: `r6..r10`, the remaining register varargs; the first two are the
///   formatter's second and third substitution words.
/// - `fpr`: `f1..f8`, the floating-point varargs.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the `va_list` save areas on the stack, formats into the shared
/// `0x80359538` buffer and draws one string through the writer's `+0x80` slot.
///
/// # Safety
/// `this` must be a live text writer and `format` a readable format string;
/// the shared text buffer and the formatter must be live.
///
/// # Confidence
/// medium - the save areas, the `0x0300_0000` word and the callee are literal,
/// and the five forwarded words follow from the callee's arity plus the gpr
/// index in the tag; the export prints the call with no argument list.
pub unsafe fn fn_800c9df0(
    this: u32,
    format: u32,
    a3: u32,
    gpr: [u32; 5],
    fpr: [f64; 8],
) {
    // -0x78: the eight saved GPRs; the eight FPRs follow at -0x58.
    let mut save = crate::platform::GuestLocal::new( [0u32; 24]);
    save[0] = this;
    save[1] = format;
    save[2] = a3;
    save[3..8].copy_from_slice(&gpr);
    let mut index = 0;
    while index < 8 {
        w112_write_f64(save.as_mut_ptr().add(8 + index * 2) as usize, fpr[index]);
        index += 1;
    }

    // -0x18: the va_list {register word, input_arg_area, register_save_area}.
    // 0x0300_0000 = gpr index 3 (three named words), fpr index 0.
    let mut va = [0u32; 3];
    va[0] = 0x0300_0000;
    // observed: `local_14 = &stack0x00000008`; no stack-argument area exists in
    // the reconstruction, so it stays null.
    va[1] = 0;
    va[2] = save.as_mut_ptr() as u32;
    // Built and never read, exactly as in the export (see [`fn_800c9a60`]).
    let _ = va;

    fn_800c9e80(this as usize, format, a3, gpr[0], gpr[1]);
}

// ---------------------------------------------------------------------------
// 0x800C9B50
// ---------------------------------------------------------------------------

/// Rebuilds one message pane's line for the `start..end` frame window.
///
/// The worker behind [`fn_800c9a60`]. It resolves the frame record for the
/// window through `0x802D79A0`, installs the font record that record's `+6`
/// byte selects (0x800B1310, the four `0x1C`-byte records at `0x80358848`,
/// whose vtable sizes land in the pane's `+0xE8`/`+0xEC`), clears the
/// message-state flag at `+0x3DA`, stores the two frame words at
/// `+0x3D0`/`+0x3D4`, and formats and draws the line through
/// [`fn_800c9e80`]. It then scales the pane width from the record's `+4` word
/// (`0.01f` per unit times the font's vtable width) and runs two measurement
/// passes with `0x802AF240`: the first with the original `+0xF4`, the second
/// with `+0xF4` zeroed and the `r13-0x55B8` flag set. If the measured width
/// exceeds the pane's `+0x4C` limit, the pane width is shrunk by
/// `(limit - (measured - normal) - 4) / normal`, and only when that shrinks the
/// width is the new value written back.
///
/// # Original
/// - Ghidra: `FUN_800c9b50` at `0x800C9B50` (660 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9b50_FUN_800c9b50.c`
/// - observed: `0x802DCD68` is `__savegprlr_24` and `0x802DCDB4` is
///   `__restgprlr_24`, so the export's `iVar5`/`uVar10` are the incoming `r4`
///   and `r3`: `iVar5` is `this` (`r3`) and `uVar10` is the message object
///   (`r4`). The bodies of the `0x800CE7D0`/`0x800CE7A0`/`0x802D7860` calls are
///   printed without argument lists; the `mr` moves at `0x800C9B98..0x800C9BA4`,
///   `0x800C9BF8..0x800C9C00` and `0x800C9C24..0x800C9C2C` show `r3 = message`,
///   `r4 = start`, `r5 = end`.
/// - observed: the two leading `psq_st` blocks and the two trailing `psq_l`
///   blocks (`0x800C9B60..0x800C9B6C`, `0x800C9DC0..0x800C9DCC`) are the
///   `f30`/`f31` spills and reloads, the same artefact wave 115 documented for
///   `0x8007AC40`. They consume no arguments and are not reproduced.
/// - observed: `lfs f1,0xE8(r3)` / `lfs f0,0xEC(r3)` at `0x800C9B74`/`0x800C9B7C`
///   are spilled to `r1+0x18`/`r1+0x1C`; the `+0xE8` half is overwritten at
///   `0x800C9CA8` before any reader, so only the `+0xEC` half is kept.
/// - observed: `stb r31,0xC4(r3)` with `r3 = 0x80359470` at
///   `0x800C9BC4..0x800C9BD4` writes the lookup byte to `0x80359534`, and
///   `stb r0,0x3DA(r30)` clears the message-state flag.
/// - observed: `0x802AF070` returns `+0xE4`; its vtable slot `+0xC` is the same
///   slot `0x802AF080` reads into `+0xE8`, so the value converted at
///   `0x800C9C70..0x800C9C90` is the font record's signed width.
/// - observed: the constants at `r2-0x6768`/`-0x6764`/`-0x6760`/`-0x675C` are
///   `0.01f`, `1024.0f`, `0.0f` and `4.0f`, and the two `lfd` pairs at
///   `r2-0x6758`/`-0x6750` are the `2^52` and `2^52+2^31` conversion terms.
/// - observed: the output of `0x802AF240` is `(x0, y0, x1, y1)`, so
///   `0x800C9D2C`/`0x800C9D30` compute two widths: the normal pass at
///   `r1+0x30` and the flagged pass at `r1+0x20`. The three exits are
///   `limit >= measured` (`0x800C9D3C`), `normal <= 0.0f` (`0x800C9D48`) and
///   `new >= old` (`0x800C9D68`).
///
/// # Arguments
/// - `this`: the message pane: `+0xB4` animation record, `+0xE4` font record,
///   `+0xE8`/`+0xEC` line width/height, `+0x4C`/`+0x50` layout x/y limit,
///   `+0xF4` draw word.
/// - `message`: the message data object; `+8` is its string base and it is the
///   first argument of every `0x802D79A0` lookup.
/// - `start`, `end`: the two frame words; also stored at message state
///   `+0x3D0`/`+0x3D4`.
/// - `arg5`, `arg6`: the two substitution words handed to [`fn_800c9e80`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Installs the font record, writes `0x80359534`, clears message state
/// `+0x3DA`, may mark it through `0x800C9B00`, stores the two frame words,
/// formats and draws the line into the shared `0x80359538` buffer, rewrites the
/// pane's `+0xE8`/`+0x4C`/`+0x50`/`+0xF4`, toggles `r13-0x55B8` around the
/// second measurement, writes the pane's `+0xE8` again when the line must
/// shrink, and releases the draw record through `0x802307E0`.
///
/// # Safety
/// `this` must be a live pane whose `+0xE4` font record and vtable `+0xC` are
/// valid, `message` must be readable at `+8`, and the `0x802D79A0` lookup, the
/// formatter and the `0x802AF240`/`0x80230780`/`0x802307E0` layout calls must
/// be live.
///
/// # Confidence
/// medium - every branch, store, constant and callee address is literal in the
/// export and the code bytes; the field names (pane width/height, layout limit,
/// draw word, measurement flag) are inferred from how `0x802AF080`,
/// `0x802AF240` and `0x800E63A0` use them, not from a symbol table.
pub unsafe fn fn_800c9b50(
    this: usize,
    message: u32,
    start: u32,
    end: u32,
    arg5: u32,
    arg6: u32,
) {
    // observed: 0x800C9B8C/0x800C9B9C spill `+0xE8`/`+0xEC` to r1+0x18/r1+0x1C;
    // only the height half is ever read again (0x800C9C94, 0x800C9D8C).
    let saved_height = read_f32(this + 0xec);

    let id = (platform::call3(W116_CALL_800CE7D0, message, start, end) & 0xff) as u8;
    let font = fn_800b1310(id as i32);
    platform::call2(W116_CALL_802AF080, this as u32, font as u32);

    write_u8(W116_LAST_FONT_ID, id);
    let state = read_u32(W116_G_MESSAGE_STATE) as usize;
    write_u8(state + 0x3da, 0);

    if platform::call1(W116_CALL_802AC460, this as u32) != 0 {
        platform::call1(W116_CALL_800C9B00, this as u32);
    }

    write_u32(state + 0x3d0, start);
    write_u32(state + 0x3d4, end);

    let text = platform::call3(W116_CALL_802D7860, message, start, end);
    fn_800c9e80(this, text, arg5, arg6, message);

    let units = platform::call3(W116_CALL_800CE7A0, message, start, end) as u16;
    let unit_size = read_f32(W116_F_WIDTH_UNIT);
    // observed: `lfd f1,0xA8(r1)` on the word pair `0x4330_0000 | units`, then
    // `fsubs f1,f1,f2` against `r2-0x6758`, then `fmuls f31,f0,f1`.
    let units_f = f64::from_bits(0x4330_0000_0000_0000 | units as u64) - read_f64(W116_D_2_52);
    // `f31` keeps this unscaled width for the shrink test below.
    let base_width = unit_size * units_f as f32;

    // observed: 0x800C9C5C..0x800C9C90 reads the font record and converts its
    // signed vtable `+0xC` width through `xoris` and the `2^52+2^31` word.
    let signed_to_f32 = |value: u32| {
        (f64::from_bits(0x4330_0000_0000_0000 | (value ^ 0x8000_0000) as u64)
            - read_f64(W116_D_2_52_SIGNED)) as f32
    };
    let font_ptr = platform::call1(W116_CALL_802AF070, this as u32) as usize;
    let vtable = read_u32(font_ptr) as usize;
    let slot = read_u32(vtable + 0xc) as usize;
    let font_width = signed_to_f32(platform::call1(slot, font_ptr as u32));

    write_f32(this + 0xec, saved_height);

    let limit = read_f32(W116_F_MEASURE_LIMIT);
    let x = read_f32(this + 0x4c);
    let y = read_f32(this + 0x50);
    write_f32(this + 0xe8, base_width * font_width);
    write_f32(this + 0x4c, limit);
    write_f32(this + 0x50, y);

    // observed: 0x80230780 fills the 0x64-byte record at r1+0x40; the four
    // words 0x40..0x60 it leaves alone are uninitialised stack in the original
    // and are zeroed here.
    let mut record = crate::platform::GuestLocal::new( [0u32; 0x19]);
    platform::call1(W116_CALL_80230780, record.as_mut_ptr() as u32);

    let saved_mode = read_f32(this + 0xf4);
    let mut normal = crate::platform::GuestLocal::new( [0f32; 4]);
    platform::call3(
        W116_CALL_802AF240,
        normal.as_mut_ptr() as u32,
        this as u32,
        record.as_mut_ptr() as u32,
    );

    // observed: the flagged pass runs with `+0xF4` cleared and r13-0x55B8 set.
    write_f32(this + 0xf4, read_f32(W116_F_ZERO));
    write_u8(W116_G_MEASURE_FLAG, 1);
    let mut measured = crate::platform::GuestLocal::new( [0f32; 4]);
    platform::call3(
        W116_CALL_802AF240,
        measured.as_mut_ptr() as u32,
        this as u32,
        record.as_mut_ptr() as u32,
    );
    write_u8(W116_G_MEASURE_FLAG, 0);
    write_f32(this + 0xf4, saved_mode);

    // observed: 0x800C9D14/0x800C9D18 restore both layout words.
    write_f32(this + 0x4c, x);
    write_f32(this + 0x50, y);

    // observed 0x800C9D1C..0x800C9D60: the fit test compares against the
    // first (unflagged) pass and divides by the flagged pass's width.
    let normal_width = normal[2] - normal[0];
    let measured_width = measured[2] - measured[0];
    if x < normal_width && measured_width > read_f32(W116_F_ZERO) {
        let ratio = (x - (normal_width - measured_width) - read_f32(W116_F_MARGIN)) / measured_width;
        let shrunk = base_width * ratio;
        // observed: the new width is only stored when it really shrank
        // (0x800C9D68 skips the re-read and the store when new >= old).
        if shrunk < base_width {
            let font_ptr = platform::call1(W116_CALL_802AF070, this as u32) as usize;
            let vtable = read_u32(font_ptr) as usize;
            let slot = read_u32(vtable + 0xc) as usize;
            let font_width = signed_to_f32(platform::call1(slot, font_ptr as u32));
            write_f32(this + 0xec, saved_height);
            write_f32(this + 0xe8, shrunk * font_width);
        }
    }

    platform::call2(
        W116_CALL_802307E0,
        record.as_mut_ptr() as u32,
        0xffff_ffff,
    );
}
