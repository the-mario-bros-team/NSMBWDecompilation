//! `daEnPataBlock_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Frame step that integrates the three offsets into the position block.
///
/// # Original
/// - Ghidra: `FUN_80ade300` at `0x80ADE300` (116 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ade300_FUN_80ade300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B8` is the model node, `+0xE8..+0xF0` the three
///   offsets and `+0x888..+0x890` the accumulated position.
///
/// # Side effects
/// Runs the node's `+0x1C` slot, adds the three offsets and forwards to
/// `0x80ADDA40`.
///
/// # Safety
/// The `+0x6B8` node must be live.
///
/// # Confidence
/// high - one vtable call, three adds and one tail helper.
pub unsafe fn fn_80ade300(this: usize) {
    let vtable = platform::read_u32(this + 0x6B8) as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x6B8) as u32);
    write_f32(this + 0x888, read_f32(this + 0x888) + crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    write_f32(this + 0x88C, read_f32(this + 0x88C) + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    write_f32(this + 0x890, read_f32(this + 0x890) + crate::game::layouts::DBaseActor::at(this as usize).speed().z());
    call1(crate::platform::rel(W130_FN_80ADDA40), this as u32);
}

/// Frame step without the offset integration, byte-shorter sibling of
/// [`fn_80ade300`].
///
/// # Original
/// - Ghidra: `FUN_80ade450` at `0x80ADE450` (68 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ade450_FUN_80ade450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B8` is the model node.
///
/// # Side effects
/// Runs the node's `+0x1C` slot and forwards to `0x80ADDA40`.
///
/// # Safety
/// The `+0x6B8` node must be live.
///
/// # Confidence
/// high - the whole body is those two calls.
pub unsafe fn fn_80ade450(this: usize) {
    let vtable = platform::read_u32(this + 0x6B8) as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x6B8) as u32);
    call1(crate::platform::rel(W130_FN_80ADDA40), this as u32);
}

/// Steps `block_pata` and records whether the step decreased `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80ade3a0` at `0x80ADE3A0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ade3a0_FUN_80ade3a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x6B8` is a sub-object holding its vtable at offset 0 and
///   `+0x348` receives the direction byte.
///
/// # Side effects
/// Runs sub-object slot `+0x1C`, calls `0x80ADDAC0(this)` and writes `+0x348`.
///
/// # Safety
/// The sub-object vtable must be live.
///
/// # Confidence
/// high - the dispatch, the before/after read of `+0xAC` and the `fcmpo`/`cror`
/// predicate are literal; the single `psq_st` pairs only spill `f31`.
pub unsafe fn fn_80ade3a0(this: usize) {
    let sub_object = platform::read_u32(this + 0x6B8) as usize;
    let _ = call1(
        platform::read_u32(sub_object + 0x1C) as usize,
        (this + 0x6B8) as u32,
    );

    let before = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let _ = call1(crate::platform::rel(W135_FN_80ADDAC0), this as u32);
    let delta = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - before;

    // observed: `fcmpo` + `cror 2,1,2` + `bne`; the byte is 1 unless
    // `delta >= 0.0`, which also covers the unordered (NaN) case.
    crate::game::layouts::DActor::at(this as usize).set_unk_348(u8::from(!(delta >= read_f32(crate::platform::rel(W135_DAT_80B30B38)))));
}
