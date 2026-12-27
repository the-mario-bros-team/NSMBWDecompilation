//! `dDvdErr_c`: 3 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDDvdErrDraw};
use crate::engine::dsys::d_sys_set_black;
use crate::game::layouts::{DDvdErr, DResetManage};
use crate::game::worldmap::*;


/// Draws the message manager's black backdrop and its formatted text line.
///
/// In plain English: if the manager's `+0x04` byte is set, set up a
/// `640 x 456` render mode and camera, paint a black `(-400, -400)..(400, 400)`
/// quad, choose the message column from `+0x1B0`/`+0x1B4`, build the white text
/// record at the `(24, -24)` anchor, measure it twice with the selected format
/// string, hand the half-width/half-height to the record's virtual `+0x18`
/// setter, format the text, reset the light channel and release the nested
/// text object.
///
/// # Original
/// - Ghidra: `FUN_80107460` at `0x80107460` (580 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107460_FUN_80107460.c`
///
/// # Arguments
/// * `this` - message-manager record. `+0x00` is passed to
///   [`hash_a7_c33_ff9_119556_cb`], `+0x04` is the "draw" byte read by `0x80107850`, `+0x08`
///   is the message record handed to [`d_dvd_error_wide_msg_get`], and `+0x1B0`/`+0x1B4`
///   are the raw and latched column selectors.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reconfigures the render mode and viewport, emits one black GX quad, writes
/// the `0x80`-byte text record, performs two text measurements, calls the
/// record's virtual setter, formats the text into the record, resets the light
/// channel through [`wm_render_light_reset`], and destroys the nested text
/// object.
///
/// # Safety
/// `this` must be live for `0x1B8` bytes, `+0x08` must be a live message
/// record, and the renderer must be initialised. The record's `+0x18` word
/// must point at the `0x80321BD8` vtable.
///
/// # Confidence
/// medium - every call, field offset, comparison, constant and float operation
/// is literal in the export or the `main.elf` instruction stream; the roles of
/// the `4`/`6`/`0xB` column selectors and of the manager bytes are inferred
/// from the neighbouring message functions.
pub unsafe fn d_dvd_err_draw(this: usize) {
    // observed: `FUN_80107850` reads the `+0x04` byte of the manager it is
    // given; the export prints the call without an argument because `r3` still
    // holds the incoming `this`.
    if platform::call1(FUN_80107850, this as u32) == 0 {
        return;
    }

    // observed: word-aligned stack records. The export names them
    // `auStack_120` (0x20 bytes), `auStack_80` (0x44 bytes plus the word the
    // frame recycles for `local_3C`) and `local_100` (0x80 bytes, including
    // the 0x64-byte nested text object at `+0x1C`).
    let mut mode = crate::platform::GuestLocal::new( [0u32; 8]);
    // The camera object: 0x802BF540 and 0x802BF420 write up to +0x60.
    let mut camera = crate::platform::GuestLocal::new( [0u32; 0x19]);
    let mut text = crate::platform::GuestLocal::new( [0u32; 0x20]);
    let err = DDvdErr::at(this);
    let mode_ptr = mode.as_mut_ptr() as u32;
    let camera_ptr = camera.as_mut_ptr() as u32;
    let text_ptr = text.as_mut_ptr() as usize;
    let text_ptr_view = RecDDvdErrDraw::at(text_ptr);

    platform::call1(FUN_802BFF30, mode_ptr);
    platform::call1(FUN_802BF3D0, camera_ptr);
    platform::call5(FUN_802BFF70, mode_ptr, 0, 0, 0x280, 0x1C8);
    platform::call1(FUN_802C0110, mode_ptr);
    // `stw r0,0x124(r1)` at 0x801074C0: the camera (`r1+0xE0`) keeps the render
    // mode at `+0x44`, which 0x802BF650 uses.
    camera[0x44 / 4] = mode_ptr;
    platform::call1(FUN_802BF650, camera_ptr);
    platform::call0(FUN_802BED10);
    platform::call1(FUN_801C5860, 0);
    // observed: Ghidra calls this `thunk_FUN_801c9940`; the instruction stream
    // shows a four-byte branch at `0x802BE5D0` to `0x801C9940`.
    platform::call2(FUN_802BE5D0, G_80424558 as u32, 0);

    // Black backdrop quad spanning `(-400, -400)..(400, 400)`. The export
    // keeps only the colour stores; the instruction stream loads all four
    // floats and `0x802BEF00` emits them as two triangles.
    let mut quad = crate::platform::GuestLocal::new( [
        read_f32(R2_5E28_NEG400),
        read_f32(R2_5E28_NEG400),
        read_f32(R2_5E24_400),
        read_f32(R2_5E24_400),
    ]);
    let mut colour = crate::platform::GuestLocal::new( [0u8, 0, 0, 0xFF]);
    platform::call2(
        FUN_802BEF00,
        quad.as_mut_ptr() as u32,
        colour.as_mut_ptr() as u32,
    );

    let state = err.drive_status();
    let mut column = 4u32;
    if state < 2 {
        match err.error_status() {
            4 => column = 0,
            0x0B => column = 1,
            6 => column = 2,
            _ => {}
        }
    } else {
        match state {
            4 => column = 0,
            0x0B => column = 1,
            6 => column = 2,
            _ => {}
        }
    }
    let format = d_dvd_error_wide_msg_get(err.message().addr() as usize, column);

    crate::platform::in_frame(0x8010_6EE0, || text_writer_construct(text_ptr));
    hash_a7_c33_ff9_119556_cb(text_ptr, err.unk_00());
    wm_transform_scene_apply(text_ptr);
    // White text colour at `+0x00..+0x03`.
    let mut index = 0;
    while index < 4 {
        RecDDvdErrDraw::at(text_ptr).set_unk_0_by_1(index, 0xFF);
        index += 1;
    }
    text_writer_set_font_size(
        read_f32(R2_5E20_24) as f64,
        read_f32(R2_5E1C_NEG24) as f64,
        text_ptr,
    );

    // First measurement: the export prints no variadic words for this call, so
    // the model supplies empty arrays.
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    crate::platform::in_frame(0x8010_7170, || text_writer_calc_rect(
        rect.as_mut_ptr() as usize,
        text_ptr,
        format,
        [0u32; 5],
        [0f64; 8],
    ));
    let width = rect[2] - rect[0];
    let half_width = read_f32(R2_5E18_HALF) * width;

    // Second measurement: the instruction stream loads the line width into
    // `f1`, which the export prints as the first argument.
    let mut inner = crate::platform::GuestLocal::new( [0f32; 4]);
    let mut fpr = [0f64; 8];
    fpr[0] = width as f64;
    crate::platform::in_frame(0x8010_7170, || text_writer_calc_rect(
        inner.as_mut_ptr() as usize,
        text_ptr,
        format,
        [0u32; 5],
        fpr,
    ));
    let height = read_f32(R2_5E18_HALF) * (inner[3] - inner[1]);

    // observed: the record's `+0x18` word is the `0x80321BD8` vtable written by
    // [`text_writer_construct`]; slot `+0x18` is the `0x801072D0` float setter, which
    // stores `f1` at `+0x04`/`+0x0C` and `f2` at `+0x08`.
    let vtable = text_ptr_view.unk_18() as usize;
    let setter = platform::read_u32(vtable + 0x18) as usize;
    call_f64_f64_u32(setter, -(half_width as f64), height as f64, text_ptr as u32);

    crate::platform::in_frame(0x8010_7050, || text_writer_print(text_ptr, format, [0u32; 6], [0f64; 8]));
    wm_render_light_reset();
    platform::call2(FUN_8022DE40, (text_ptr + 0x1C) as u32, 0xFFFF_FFFF);
}

/// Advances the overlay load state for one frame.
///
/// # Original
/// - Ghidra: `FUN_801076B0` at `0x801076B0` (412 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801076b0_FUN_801076b0.c`
///
/// # Arguments
/// * `this` - overlay object; `+0x04` is the "already seen a load" byte,
///   `+0x1B0` the raw load state, `+0x1B4` the latched state, `+0x1B8` the
///   done byte, `+0x1B9` the "overlay active" byte and `+0x1BC` the idle
///   counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801CEF60` and `0x80107F10`, may raise an event on the load book at
/// `(*r13 - 0x55F4) + 0x4C`, and writes the six fields listed above.
///
/// # Safety
/// `this` must be live for `0x1C0` bytes; both `r13` objects must be readable
/// and the load book writable at `+0x09`.
///
/// # Confidence
/// medium - every branch, mask and store is literal; the three load states
/// `4`/`6`/`0xB` and the `0x13` timeout are inferred roles.
pub unsafe fn d_dvd_err_execute(this: usize) {
    // The inlined check short-circuits before reading the child flag.
    let set_black = |requested: u8| {
        let allocator = platform::read_u32(crate::boot::entry::SDA1_BASE - 0x4838);
        let sys = platform::read_u32(crate::boot::entry::SDA1_BASE - 0x55f4);
        let vtable = platform::read_u32(allocator as usize);
        let child = platform::read_u32(sys.wrapping_add(0x4c) as usize);
        let getter = platform::read_u32(vtable.wrapping_add(8) as usize);
        let queried = platform::call2(getter as usize, allocator, sys);
        if platform::read_u8(queried.wrapping_add(4) as usize) & 1 == requested {
            return 0u8;
        }
        let addr = child.wrapping_add(9) as usize;
        let flags = platform::read_u8(addr);
        if flags & 1 != 0 {
            return 0;
        }
        platform::write_u8(addr, flags | 1);
        1
    };
    let err = DDvdErr::at(this);
    let state = call0_u32(FUN_801CEF60); // DVDGetDriveStatus
    err.set_drive_status(state);
    let is_error = state == 4 || state == 6 || state == 0x0B;
    if err.error_shown() == 0 {
        if is_error {
            err.set_error_shown(1);
            // Inlined `dSys_c::setBlack(false)`.
            let lifted = set_black(0);
            err.set_black_lifted(lifted as u8);
        }
    } else if is_error {
        err.set_error_status(state);
    } else if state == 0 {
        let controller = call0_u32(FUN_80107F10) as usize;
        let mut busy_controller = false;
        let reset = DResetManage::at(controller);
        if reset.mode_pending() == 5 || reset.mode() == 5 {
            busy_controller = true;
        }
        if !busy_controller {
            let counter = err.clear_frames().wrapping_add(1);
            err.set_clear_frames(counter);
            // Signed compare (`cmpwi r0,0x14; blt` at 0x801077B4).
            if counter as i32 >= 0x14 {
                err.set_error_shown(0);
                err.set_unk_1b8(0);
                err.set_error_status(0);
                err.set_clear_frames(0);
                if err.black_lifted() != 0 {
                    // Inlined `dSys_c::setBlack(true)`.
                    let lifted = set_black(1);
                    err.set_black_lifted(lifted as u8);
                }
            }
        }
    } else {
        err.set_clear_frames(0);
    }
}

/// Returns whether the global load has finished.
///
/// # Original
/// - Ghidra: `FUN_80107860` at `0x80107860` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107860_FUN_80107860.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `0x80107340` returns `0`, otherwise `0`. The export computes
/// `countLeadingZeros(result) >> 5`.
///
/// # Side effects
/// Starts the load through `0x801072F0` and blocks in `0x80107340` until the
/// load reports completion.
///
/// # Safety
/// The loader must be initialised and must eventually set its done byte.
///
/// # Confidence
/// high - both calls and the `countLeadingZeros >> 5` reduction are literal.
pub unsafe fn d_dvd_err_is_identification_error_occured() -> u32 {
    platform::call0(FUN_801072F0);
    // `0x80107340` takes no argument; `call1(..., 0)` is used only to read the
    // `r3` result that the export consumes through `countLeadingZeros`.
    let result = platform::call1(FUN_80107340, 0);
    result.leading_zeros() >> 5
}
