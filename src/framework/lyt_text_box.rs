//! `LytTextBox_c`: 4 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DInfo, LytPane, LytTextBox};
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
pub unsafe fn lyt_text_box_set_text_800c9e80(this: usize, format: u32, a3: u32, a4: u32, a5: u32) {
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
    let draw = read_u32(vtable + crate::game::vslot::NW4R_LYT_TEXT_BOX_SET_STRING) as usize;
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
/// formats the line through [`lyt_text_box_set_text_800c9e80`] and draws it.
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
/// - `handle`: `r4`, the animation handle (`MsgRes_c*`).
/// - `start`: `r5`, first frame word; stored at message state `+0x3D0`.
/// - `end`: `r6`, second frame word; stored at message state `+0x3D4`.
/// - `tail`: `r7`, the fifth and last named word (`long`, arg count).
/// - `gpr`: `r8..r10`, the remaining register varargs.
/// - `overflow_arg_area`: `r1 + 8` at entry (caller's stacked varargs).
///
/// `f1..f8` are not taken: all 110 `bl 0x800C9A60` sites in `main.dol` and
/// the four RELs clear `cr1` bit 6 first (`crxor 6,6,6`), so the guarded
/// `stfd` block never runs and `r1+0x28..0x68` keeps its stale bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two message-state words, fills the `va_list` save areas in guest
/// memory, and calls `0x800C9B50(this, handle, start, end, tail, &va_list)`.
///
/// # Safety
/// The message state pointer at `r13-0x5704` must be live and writable at
/// `+0x3D0..+0x3D8`; `0x800C9B50` must be a live PowerPC function with this
/// integer ABI.
///
/// # Confidence
/// high - verified against `0x800C9A60..0x800C9B00` disassembly: `r8` is the
/// address of the `va_list` struct `{0x0500_0000, r1_entry + 8, &save}`.
#[allow(clippy::too_many_arguments)]
pub unsafe fn lyt_text_box_set_message_800c9a60(
    this: u32,
    handle: u32,
    start: u32,
    end: u32,
    tail: u32,
    gpr: [u32; 3],
    overflow_arg_area: u32,
) {
    // 0x08(r1): the eight saved GPRs (r3..r10). The FPR half at 0x28(r1)
    // (`reg_save_area + 0x20`) is left as it is, as with `cr1` bit 6 clear.
    let mut words = [0u32; 8];
    words[0] = this;
    words[1] = handle;
    words[2] = start;
    words[3] = end;
    words[4] = tail;
    words[5..8].copy_from_slice(&gpr);
    let save = crate::platform::GuestLocal::at_frame(0x08, words);

    // 0x68(r1): the va_list {register word, overflow_arg_area, reg_save_area}.
    // 0x0500_0000 = gpr index 5 (five named words), fpr index 0.
    let va = crate::platform::GuestLocal::at_frame(
        0x68,
        [0x0500_0000, overflow_arg_area, save.as_mut_ptr() as u32],
    );

    let state = read_u32(W112_G_MESSAGE_STATE) as usize;
    DInfo::at(state).set_unk_3d0(start);
    DInfo::at(state).set_unk_3d4(end);

    platform::call6(
        W112_CALL_800C9B50,
        this,
        handle,
        start,
        end,
        tail,
        va.as_mut_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x800C9DF0
// ---------------------------------------------------------------------------

/// Shows one formatted text line on a message record (three named arguments).
///
/// The second variadic front-end of the message system. It homes the eight
/// incoming argument words (`r3..r10`) - and the eight argument doubles
/// (`f1..f8`) when `cr1` bit 6 is set - into the `va_list` save areas, tags the list `0x0300_0000`
/// (`gpr = 3`, `fpr = 0`), and calls [`lyt_text_box_set_text_800c9e80`] with
/// `(this, format, a3, &va_list, 0)`.
///
/// # Original
/// - Ghidra: `FUN_800c9df0` at `0x800C9DF0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c9df0_FUN_800c9df0.c`
/// - observed: `0x800C9E38: li r7,0`, `0x800C9E40: mr r6,r31` (`r31 = r1+0x68`),
///   `0x800C9E68: bl 0x800C9E80`.
///
/// # Arguments
/// - `this`: `r3`, the message/text writer.
/// - `format`: `r4`, the format string handed to the formatter.
/// - `a3`: `r5`, argument count (`long`).
/// - `gpr`: `r6..r10`, the remaining register varargs.
/// - `overflow_arg_area`: `r1 + 8` at entry (caller's stacked varargs).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the `va_list` save areas in guest memory, formats into the shared
/// `0x80359538` buffer and draws one string through the writer's `+0x80` slot.
///
/// # Safety
/// `this` must be a live text writer and `format` a readable format string;
/// the shared text buffer and the formatter must be live.
///
/// # Confidence
/// high - verified against `0x800C9DF0..0x800C9E80` disassembly: `r6 = &va_list`,
/// `r7 = 0`, then `bl 0x800C9E80`.
pub unsafe fn lyt_text_box_set_text_800c9df0(
    this: u32,
    format: u32,
    a3: u32,
    gpr: [u32; 5],
    overflow_arg_area: u32,
) {
    // 0x08(r1): the eight saved GPRs. The FPR half at 0x28(r1) is left as it
    // is: the one `bl 0x800C9DF0` clears `cr1` bit 6 (`crxor 6,6,6`), so the
    // guarded `stfd` block never runs.
    let mut words = [0u32; 8];
    words[0] = this;
    words[1] = format;
    words[2] = a3;
    words[3..8].copy_from_slice(&gpr);
    let save = crate::platform::GuestLocal::at_frame(0x08, words);

    // 0x68(r1): the va_list {register word, overflow_arg_area, reg_save_area}.
    // 0x0300_0000 = gpr index 3 (three named words), fpr index 0.
    let va = crate::platform::GuestLocal::at_frame(
        0x68,
        [0x0300_0000, overflow_arg_area, save.as_mut_ptr() as u32],
    );
    // Taken here, in this body's frame, before `in_frame` moves the base.
    let list = va.as_mut_ptr() as u32;

    crate::platform::in_frame(0x800C_9E80, || {
        lyt_text_box_set_text_800c9e80(this as usize, format, a3, list, 0)
    });
}

// ---------------------------------------------------------------------------
// 0x800C9B50
// ---------------------------------------------------------------------------

/// Rebuilds one message pane's line for the `start..end` frame window.
///
/// The worker behind [`lyt_text_box_set_message_800c9a60`]. It resolves the frame record for the
/// window through `0x802D79A0`, installs the font record that record's `+6`
/// byte selects (0x800B1310, the four `0x1C`-byte records at `0x80358848`,
/// whose vtable sizes land in the pane's `+0xE8`/`+0xEC`), clears the
/// message-state flag at `+0x3DA`, stores the two frame words at
/// `+0x3D0`/`+0x3D4`, and formats and draws the line through
/// [`lyt_text_box_set_text_800c9e80`]. It then scales the pane width from the record's `+4` word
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
/// - `arg5`, `arg6`: the two substitution words handed to [`lyt_text_box_set_text_800c9e80`].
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
pub unsafe fn lyt_text_box_set_message_800c9b50(
    this: usize,
    message: u32,
    start: u32,
    end: u32,
    arg5: u32,
    arg6: u32,
) {
    let pane = LytPane::at(this);
    let text_box = LytTextBox::at(this);
    // observed: 0x800C9B8C/0x800C9B9C spill `+0xE8`/`+0xEC` to r1+0x18/r1+0x1C;
    // only the height half is ever read again (0x800C9C94, 0x800C9D8C).
    let saved_height = text_box.font_height();

    let id = (platform::call3(W116_CALL_800CE7D0, message, start, end) & 0xff) as u8;
    let font = d_font_mng_get_font(id as i32);
    platform::call2(W116_CALL_802AF080, this as u32, font as u32);

    write_u8(W116_LAST_FONT_ID, id);
    let state = read_u32(W116_G_MESSAGE_STATE) as usize;
    let state_view = DInfo::at(state);
    state_view.set_unk_3da(0);

    if (platform::call1(W116_CALL_802AC460, this as u32) & 0xFFFF) != 0 {
        platform::call1(W116_CALL_800C9B00, this as u32);
    }

    state_view.set_unk_3d0(start);
    state_view.set_unk_3d4(end);

    let text = platform::call3(W116_CALL_802D7860, message, start, end);
    crate::platform::in_frame(0x800C_9E80, || lyt_text_box_set_text_800c9e80(this, text, arg5, arg6, message));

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
    let slot = read_u32(vtable + crate::game::vslot::NW4R_UT_FONT_GET_WIDTH) as usize;
    let font_width = signed_to_f32(platform::call1(slot, font_ptr as u32));

    text_box.set_font_height(saved_height);

    let limit = read_f32(W116_F_MEASURE_LIMIT);
    let x = pane.width();
    let y = pane.height();
    text_box.set_font_width(base_width * font_width);
    pane.set_width(limit);
    pane.set_height(y);

    // observed: 0x80230780 fills the 0x64-byte record at r1+0x40; the four
    // words 0x40..0x60 it leaves alone are uninitialised stack in the original
    // and are zeroed here.
    let mut record = crate::platform::GuestLocal::new( [0u32; 0x19]);
    platform::call1(W116_CALL_80230780, record.as_mut_ptr() as u32);

    let saved_mode = text_box.char_space();
    let mut normal = crate::platform::GuestLocal::new( [0f32; 4]);
    platform::call3(
        W116_CALL_802AF240,
        normal.as_mut_ptr() as u32,
        this as u32,
        record.as_mut_ptr() as u32,
    );

    // observed: the flagged pass runs with `+0xF4` cleared and r13-0x55B8 set.
    text_box.set_char_space(read_f32(W116_F_ZERO));
    write_u8(W116_G_MEASURE_FLAG, 1);
    let mut measured = crate::platform::GuestLocal::new( [0f32; 4]);
    platform::call3(
        W116_CALL_802AF240,
        measured.as_mut_ptr() as u32,
        this as u32,
        record.as_mut_ptr() as u32,
    );
    write_u8(W116_G_MEASURE_FLAG, 0);
    text_box.set_char_space(saved_mode);

    // observed: 0x800C9D14/0x800C9D18 restore both layout words.
    pane.set_width(x);
    pane.set_height(y);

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
            let slot = read_u32(vtable + crate::game::vslot::NW4R_UT_FONT_GET_WIDTH) as usize;
            let font_width = signed_to_f32(platform::call1(slot, font_ptr as u32));
            text_box.set_font_height(saved_height);
            text_box.set_font_width(shrunk * font_width);
        }
    }

    platform::call2(
        W116_CALL_802307E0,
        record.as_mut_ptr() as u32,
        0xffff_ffff,
    );
}
