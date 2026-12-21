//! `dSelectCursor_c`: 7 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;

/// Closes one entry of the `0x264`-stride record array.
///
/// # Original
/// - Ghidra: `FUN_8010C780` at `0x8010C780` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c780_FUN_8010c780.c`
///
/// # Arguments
/// * `this` - controller object.
/// * `index` - record index; the record base is `this + index * 0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If the record's `+0x304` byte is set, clears it, calls
/// `0x802E1938(record + 0x305, r13 - 0x6460)` and clears bit 0 of the child
/// byte at `child + 0xBB`, where `child = record + 0x2DC`.
///
/// # Safety
/// `this + index * 0x264` must be a live record and `+0x2DC` a live child.
///
/// # Confidence
/// medium - the guard, call and bit clear are literal; the record/child roles
/// are inferred from the active-byte layout.
pub unsafe fn fn_8010c780(this: usize, index: u32) {
    // `mulli r31,r4,612`: the stride is 0x264.
    let record = this + index as usize * 0x264;
    if platform::read_u8(record + 0x304) != 0 {
        platform::write_u8(record + 0x304, 0);
        platform::call2(
            W92_FUN_802E1938,
            (record + 0x305) as u32,
            W92_SDA_6460 as u32,
        );
        let child = platform::read_u32(record + 0x2DC) as usize;
        platform::write_u8(child + 0xBB, platform::read_u8(child + 0xBB) & 0xFE);
    }
}

/// Copies one byte into the four children of a `0x264`-stride record.
///
/// # Original
/// - Ghidra: `FUN_8010C9A0` at `0x8010C9A0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c9a0_FUN_8010c9a0.c`
///
/// # Arguments
/// * `this` - controller object.
/// * `source` - record whose `+0xB9` byte is read.
/// * `index` - record index; the record base is `this + index * 0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `source + 0xB9` byte to `+0xB8` of the four children at
/// `record + 0x2E0`, `+0x2E4`, `+0x2E8` and `+0x2EC`.
///
/// # Safety
/// The four child words must point at live objects with a writable byte at
/// `+0xB8`.
///
/// # Confidence
/// high - the four stores and their order are literal.
pub unsafe fn fn_8010c9a0(this: usize, source: usize, index: u32) {
    let value = platform::read_u8(source + 0xB9);
    // `mulli r0,r5,612`: the stride is 0x264.
    let record = this + index as usize * 0x264;
    for offset in [0x2E0usize, 0x2E4, 0x2E8, 0x2EC] {
        let child = platform::read_u32(record + offset) as usize;
        platform::write_u8(child + 0xB8, value);
    }
}

/// Constructs the five-record `0x264`-stride layout controller.
///
/// Calls the base constructor, installs vtable `0x803227B0` at `+0x60`,
/// constructs the layout at `+0x70`, builds five `0x264`-byte records at
/// `+0x144` with [`fn_8010c0c0`]/[`fn_8010c110`] as constructor/destructor
/// pair, publishes the controller at `r13 - 0x53B8` and clears `+0xD38`.
///
/// # Original
/// - Ghidra: `FUN_8010C050` at `0x8010C050` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c050_FUN_8010c050.c`
///
/// # Arguments
/// * `this` - controller storage, at least `0x144 + 5 * 0x264` bytes.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Two constructions, one five-element array construction and one global
/// publish.
///
/// # Safety
/// `this` must be writable through `+0xD38`; the array constructor must accept
/// the two function pointers.
///
/// # Confidence
/// high - the vtable, element size, element count and the two callbacks are
/// literal.
pub unsafe fn fn_8010c050(this: usize) -> usize {
    platform::call0(FUN_8006C420);
    platform::write_u32(this + crate::game::layouts::DSelectCursor::OFFSET_VPTR, W97_VTABLE_803227B0 as u32);
    platform::call1(W92_FUN_80006AA0, (this + 0x70) as u32);
    platform::call5(
        FUN_802DC9A0,
        (this + 0x144) as u32,
        W97_FUN_8010C0C0 as u32,
        W97_FUN_8010C110 as u32,
        0x264,
        5,
    );
    platform::write_u32(W97_SDA_53B8, this as u32);
    crate::game::layouts::DSelectCursor::at(this as usize).set_unk_d38(0);
    this
}

/// Constructs one `0x264`-byte record and clears its four depth words.
///
/// # Original
/// - Ghidra: `FUN_8010C0C0` at `0x8010C0C0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c0c0_FUN_8010c0c0.c`
///
/// # Arguments
/// * `this` - the record being constructed.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One layout construction and four `0.0f` stores at `+0x228..+0x234`.
///
/// # Safety
/// `this` must be writable through `+0x234` and hold a live layout object.
///
/// # Confidence
/// high - the four stores and the `r2 - 0x5D78` constant are literal; the
/// export drops the constructor's receiver, but the paired destructor
/// `0x8010C110` passes the same record pointer to its `0x800C89A0`
/// counterpart, which fixes the receiver to `this`.
pub unsafe fn fn_8010c0c0(this: usize) -> usize {
    platform::call1(W97_FUN_800C8950, this as u32);
    let zero = platform::read_f32(W97_R2_5D78_ZERO);
    crate::game::layouts::DSelectCursor::at(this as usize).set_unk_228(zero);
    crate::game::layouts::DSelectCursor::at(this as usize).set_unk_22c(zero);
    crate::game::layouts::DSelectCursor::at(this as usize).set_unk_230(zero);
    crate::game::layouts::DSelectCursor::at(this as usize).set_unk_234(zero);
    this
}

/// Destroys one `0x264`-byte record and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8010C110` at `0x8010C110` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c110_FUN_8010c110.c`
///
/// # Arguments
/// * `this` - record, possibly null.
/// * `free_base` - when positive, the record is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x800C89A0(this, -1)` and, when `free_base > 0`, `0x802B9280(this)`.
///
/// # Safety
/// A non-null `this` must be a constructed record.
///
/// # Confidence
/// high - the `-1` destructor argument and the conditional free are literal.
pub unsafe fn fn_8010c110(this: usize, free_base: i32) -> usize {
    if this != 0 {
        platform::call2(W97_FUN_800C89A0, this as u32, 0xFFFF_FFFF);
        if free_base > 0 {
            platform::call1(FUN_802B9280, this as u32);
        }
    }
    this
}

/// Lays out the five child quads of one `0x264`-byte record.
///
/// Clears bit 0 of the record's `+0x2DC` child byte and copy bits 1, then
/// computes the record's centre from the `+0x384`/`+0x388` bases plus the
/// `+0x390`/`+0x394` offsets, mirrored by the axis bytes `+0x39C`/`+0x39D`.
/// The centre goes into the `+0x2DC` child; the four children at
/// `+0x2F4..+0x300` receive the four corner offsets scaled by `0.5f` and the
/// `+0x374`/`+0x378` extents. Finally decrements the `+0x3A0` timer by `0x1A`
/// while `+0x3A4` is set and closes the record when it underflows.
///
/// # Original
/// - Ghidra: `FUN_8010C510` at `0x8010C510` (624 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c510_FUN_8010c510.c`
///
/// # Arguments
/// * `this` - layout controller built by [`fn_8010c050`].
/// * `index` - record index; the record is `this + index * 0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five child transforms, the record timer and one possible record close.
///
/// # Safety
/// The record and its five child pointers must be live.
///
/// # Confidence
/// medium - all offsets, the two axis branches and the `0.5f`/`0.0f`
/// constants (`r2 - 0x5D74`/`r2 - 0x5D78`, decoded from `work/dol/main.elf`)
/// are literal; the corner order is derived from the `uVar11` ladder, and
/// `0x8010C780` is called by raw address because the export drops its
/// receiver and record index.
pub unsafe fn fn_8010c510(this: usize, index: usize) {
    let record = this + index * 0x264;
    let child = platform::read_u32(record + 0x2DC) as usize;
    platform::write_u8(
        child + 0xBB,
        (platform::read_u8(child + 0xBB) & 0xFE) | 1,
    );
    let half = platform::read_f32(W97_R2_5D74_HALF);
    let scaled_x = read_f32(record + 0x36C) * half;
    let scaled_y = read_f32(record + 0x370) * half;
    let span_x = read_f32(record + 0x37C);
    let span_y = read_f32(record + 0x380);
    let mut x = read_f32(record + 0x384) + read_f32(record + 0x390);
    match platform::read_u8(record + 0x39C) {
        0 => x += scaled_x * span_x,
        2 => x -= scaled_x * span_x,
        _ => {}
    }
    let mut y = read_f32(record + 0x388) + read_f32(record + 0x394);
    match platform::read_u8(record + 0x39D) {
        0 => y -= scaled_y * span_y,
        2 => y += scaled_y * span_y,
        _ => {}
    }
    let zero = platform::read_u32(W97_R2_5D78_ZERO);
    write_f32(child + 0x2C, x);
    write_f32(child + 0x30, y);
    platform::write_u32(child + 0x34, zero);
    let out_x = read_f32(record + 0x374);
    let out_y = read_f32(record + 0x378);
    for corner in 0..4usize {
        let sign_x = if corner & 1 == 0 { -1.0f32 } else { 1.0f32 };
        let sign_y = if corner < 2 { 1.0f32 } else { -1.0f32 };
        let quad = platform::read_u32(record + 0x2F4 + corner * 4) as usize;
        write_f32(quad + 0x2C, sign_x * (scaled_x * span_x) + sign_x * out_x);
        write_f32(quad + 0x30, sign_y * (scaled_y * span_y) + sign_y * out_y);
        platform::write_u32(quad + 0x34, zero);
    }
    if platform::read_u8(record + 0x3A4) != 0 {
        let mut timer = platform::read_i32(record + 0x3A0) - 0x1A;
        platform::write_u32(record + 0x3A0, timer as u32);
        let first_child = platform::read_u32(record + 0x2F0) as usize;
        platform::write_u8(first_child + 0xB8, timer as u8);
        if timer < 0 {
            platform::write_u32(record + 0x3A0, 0);
            platform::write_u8(record + 0x3A4, 0);
            // observed: `r3`/`r4` are still `this`/`index` at the call site.
            platform::call2(W97_FUN_8010C780, this as u32, index as u32);
        }
    }
}

/// Initialises one record of the five-record layout controller.
///
/// Clears `+0x304`, copies the placement name from `source + 0xBC` into
/// `record + 0x305`, copies the source's transform words into
/// `+0x36C..+0x394`, splits the source's `+0xBA` byte into the axis/row pair
/// (`+0x39C` = byte mod 3, `+0x39D` = byte / 3), clears the depth words and
/// arms the `0xFF` timer. `mode == 0` also seeds all five records' `+0x150`
/// byte and the `+0xAE0` byte; otherwise only the current record's `+0x150`
/// byte is set to `0x98`.
///
/// # Original
/// - Ghidra: `FUN_8010C7F0` at `0x8010C7F0` (396 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c7f0_FUN_8010c7f0.c`
///
/// # Arguments
/// * `this` - layout controller base (`r3`); the records follow at `+0x144`.
/// * `source` - placement record (`r4`) holding the `+0xBC` name and the
///   `+0x4C..+0xA0` transform words.
/// * `index` - record index multiplied by `0x264`.
/// * `mode` - `0` seeds all five records, otherwise only `index`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One string copy, roughly twenty word/byte stores and one `0x802DCDBC`
/// register restore.
///
/// # Safety
/// Both pointers must be live; `source + 0xBC` must be a NUL-terminated name
/// that fits the `+0x305` field.
///
/// # Confidence
/// medium - every offset and store is literal; `(this, source)` comes from the
/// `0x802DCD70` register-save prologue, which Ghidra prints as a packed
/// `r3:r4` return (the convention documented in `src/audio/ax.rs`).
pub unsafe fn fn_8010c7f0(this: usize, source: usize, index: usize, mode: i32) {
    let record = this + index * 0x264;
    platform::write_u8(record + 0x304, 1);
    platform::call2(W92_FUN_802E1938, (record + 0x305) as u32, (source + 0xBC) as u32);
    platform::write_u32(record + 0x36C, platform::read_u32(source + 0x4C));
    platform::write_u32(record + 0x370, platform::read_u32(source + 0x50));
    let depth = platform::read_u32(W97_R2_5D78_ZERO);
    let f_84 = platform::read_u32(source + 0x84);
    let f_98 = platform::read_u32(source + 0x98);
    let f_a0 = platform::read_u32(source + 0xA0);
    platform::write_u32(record + 0x384, platform::read_u32(source + 0x90));
    platform::write_u32(record + 0x388, f_a0);
    platform::write_u32(record + 0x37C, f_84);
    platform::write_u32(record + 0x380, f_98);
    let cell = platform::read_u8(source + 0xBA);
    platform::write_u8(record + 0x39C, cell % 3);
    platform::write_u8(record + 0x39D, cell / 3);
    platform::write_u32(record + 0x374, depth);
    platform::write_u32(record + 0x378, depth);
    platform::write_u32(record + 0x390, depth);
    platform::write_u32(record + 0x394, depth);
    platform::write_u32(record + 0x398, depth);
    platform::write_u32(record + 0x3A0, 0xFF);
    platform::write_u8(record + 0x3A4, 0);
    if mode == 0 {
        crate::game::layouts::DSelectCursor::at(this as usize).set_unk_150(0x93);
        crate::game::layouts::DSelectCursor::at(this as usize).set_unk_3b4(0x93);
        crate::game::layouts::DSelectCursor::at(this as usize).set_unk_618(0x93);
        crate::game::layouts::DSelectCursor::at(this as usize).set_unk_87c(0x93);
        crate::game::layouts::DSelectCursor::at(this as usize).set_unk_ae0(0x0E);
    } else {
        platform::write_u8(record + 0x150, 0x98);
    }
}
