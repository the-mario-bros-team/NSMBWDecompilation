//! `quad_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecQuadSetPosPositions, RecQuadSetPosSource};
use crate::game::layouts::Quad;
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CAFD0
// ---------------------------------------------------------------------------

/// Constructs the `0x34`-byte cave mask record.
///
/// Installs the `0x803177FC` vtable, initialises the inline twelve-word block
/// through `0x802DC9A0`, and copies the optional sixteen-word source with
/// `0x800CB080`.
///
/// # Original
/// - Ghidra: `FUN_800cafd0` at `0x800CAFD0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cafd0_FUN_800cafd0.c`
/// - observed: `*param_1 = &DAT_803177fc;`,
///   `FUN_802dc9a0(param_1 + 1,&DAT_80015e30,FUN_8000fbf0,0xc,4);`, the
///   `param_2 != 0` guard around `FUN_800cb080(param_1,param_2)` and
///   `return param_1;`.
///
/// # Arguments
/// - `this`: record to build.
/// - `source`: optional sixteen-word source; `0` skips the copy.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable and the inline block; optionally copies sixteen words.
///
/// # Safety
/// `this` must be writable for `0x34` bytes; `source` must be readable for
/// sixteen words when non-null.
///
/// # Confidence
/// high - the vtable, the header arguments, the guard and the copy are literal.
pub unsafe fn quad_construct(this: usize, source: usize) -> usize {
    write_u32(this, W85_VT_803177FC as u32);
    platform::call5(
        W85_HEADER_INIT,
        Quad::at(this).positions_addr(),
        W85_HEADER_SOURCE as u32,
        W85_ELEMENT_CTOR_16 as u32,
        0xc,
        4,
    );
    if source != 0 {
        platform::call2(W85_MASK_SOURCE_COPY, this as u32, source as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CB080
// ---------------------------------------------------------------------------

/// Copies twelve words from one mask record to another.
///
/// # Original
/// - Ghidra: `FUN_800cb080` at `0x800CB080` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb080_FUN_800cb080.c`
/// - observed: twelve `uVarN = param_2[N];` loads followed by the twelve
///   `*(undefined4 *)(param_1 + 4 + N * 4) = uVarN;` stores.
///
/// # Arguments
/// - `this`: destination record.
/// - `source`: source record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x30` bytes at `this + 4`.
///
/// # Safety
/// `source` must be readable for twelve words and `this + 4` writable for the
/// same amount.
///
/// # Confidence
/// high - the copy is fully unrolled and every offset is literal.
pub unsafe fn quad_set_pos(this: usize, source: usize) {
    let positions = Quad::at(this).positions_addr() as usize;
    // The twelve loads precede every store, including for overlapping records.
    let mut words = [0u32; 12];
    for (index, word) in words.iter_mut().enumerate() {
        *word = RecQuadSetPosSource::at(source).unk_0_by_4(index);
    }
    for (index, word) in words.iter().enumerate() {
        RecQuadSetPosPositions::at(positions).set_unk_0_by_4(index, *word);
    }
}
