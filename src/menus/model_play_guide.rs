//! `dModelPlayGuide_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DModelPlayGuide};


/// Constructs a `dModelPlayDate_c` object in place.
///
/// Runs the base constructor `0x8006C420` (Ghidra drops its `this` argument),
/// installs class vtable `0x807DB4F0` at `+0x60`, initialises the NW4R layout
/// object at `+0x70`, and clears the byte at `+0x20C`.
///
/// # Original
/// `FUN_80627940`, `0x80627940`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80627940_FUN_80627940.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Writes the class vtable, calls `0x800C8950(actor + 0x70)` (NW4R layout
/// constructor) and clears `+0x20C`.
///
/// # Safety
/// `actor` must point to at least `0x20D` writable bytes and the base
/// constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dModelPlayDate_c` table and vtable family.
pub unsafe fn model_play_guide_construct(actor: usize) -> usize {
    let model_play_guide = DModelPlayGuide::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DModelPlayGuide::OFFSET_VPTR, crate::platform::rel(0x807D_B4F0));
    abi_call1!(0x800C_8950, actor + DModelPlayGuide::OFFSET_LAYOUT);
    model_play_guide.set_unk_20c(0);
    actor
}


/// Reports `1` after closing the `+0x70` layer when the flag at `+0x20C` is set.
///
/// # Original
/// - Ghidra: `FUN_80627bc0` at `0x80627BC0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627bc0_FUN_80627bc0.c`
///
/// # Arguments
/// * `this` - screen object; flag byte `+0x20C` and layer `+0x70`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80006EA0(this+0x70)` when `this[0x20C] != 0`.
///
/// # Safety
/// `this` must be live and `+0x70` a constructed layer.
///
/// # Confidence
/// high - one guard, one call and the constant return are the whole body.
pub unsafe fn draw_model_play_guide_layout_80627bc0(this: usize) -> u32 {
    let model_play_guide = DModelPlayGuide::at(this);
    if model_play_guide.unk_20c() != 0 {
        abi_call1!(0x8000_6EA0, this + DModelPlayGuide::OFFSET_LAYOUT);
    }
    1
}

/// Loads the `modelPlayGuide` archive and binds one of its two `brlyt` layouts.
///
/// # Original
/// - Ghidra: `FUN_80627a80` at `0x80627a80` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627a80_FUN_80627a80.c`
///
/// # Arguments
/// * `this` - `dModelPlayGuide_c` object: NW4R layout at `+0x70`, callback
///   vtable at `+0x78`, cached handle `+0x208`.
///
/// # Returns
/// `1` when the archive opened and the layout was bound, `0` when
/// `0x800C8CB0` fails.
///
/// # Side effects
/// Opens `modelPlayGuide/modelPlayGuide.arc` (`0x807DB498`), then binds
/// `modelPlayGuide_02.brlyt` (`0x807DB4C0`) when `0x800B54B0` returns low byte
/// `1`, otherwise `modelPlayGuide_43.brlyt` (`0x807DB4D8`). The layout handle
/// from `0x80007220` is cached at `+0x208`.
///
/// # Safety
/// `this` must be a constructed guide object and the NW4R archive API live.
///
/// # Confidence
/// high - the three REL strings, the `rlwinm 0,24,31` / `cmpli 1` mode test, the
/// `+0x78`/`+0x14` vtable split and the `+0x208` store are literal. The mode
/// helper is called with no prepared argument (`r3` still holds the archive
/// result), so it is emitted as `call0_ret` and the leftover `r3` is not passed.
pub unsafe fn load_model_play_guide_layout_80627a80(this: usize) -> u32 {
    let model_play_guide = DModelPlayGuide::at(this);
    let loaded = abi_call3!(0x800C_8CB0, this + DModelPlayGuide::OFFSET_LAYOUT, crate::platform::rel(0x807D_B498u32), 0);
    if loaded == 0 {
        return 0;
    }
    // unknown: 0x800B54B0 reports which of the two guide layouts to use; the
    // call site prepares no argument and only the low byte is tested.
    let mode = call0_ret(0x800B_54B0);
    let layout: u32 = if mode & 0xFF == 1 {
        crate::platform::rel(0x807D_B4C0) // "modelPlayGuide_02.brlyt"
    } else {
        crate::platform::rel(0x807D_B4D8) // "modelPlayGuide_43.brlyt"
    };
    let vtable = model_play_guide.layout().sub_vtable() as usize;
    let bind_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(bind_layout, this + DModelPlayGuide::OFFSET_LAYOUT, layout, 0);
    let handle = abi_call1!(0x8000_7220, this + DModelPlayGuide::OFFSET_LAYOUT);
    model_play_guide.set_unk_208(handle);
    1
}
