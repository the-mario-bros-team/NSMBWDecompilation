//! `GXStateSave_c`: 4 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::layouts::{DatSdaDefaultFlags};
    use crate::game::actor::*;
    use crate::game::layouts::GXStateSave;


/// Releases `this` when the pointer is non-null and `release` is positive.
///
/// Byte-identical to [`force_in_course_list_t_dtor`]; the two addresses are separate inline
/// copies emitted for different translation units.
///
/// # Original
/// - Ghidra: `FUN_80014340` at `0x80014340` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014340_FUN_80014340.c`
///
/// # Arguments
/// * `this` - object pointer, returned unchanged.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` when both guards pass.
///
/// # Safety
/// A non-null `this` with positive `release` must be freeable.
///
/// # Confidence
/// high.
pub unsafe fn gx_state_save_destroy(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        let _ = call1(FN_802B9280, this as u32);
    }
    this
}

/// Registers the sub-objects selected by `mask` and records the mask in the
/// object's flag word.
///
/// Each bit of `mask` chooses one constructor-family call; the calls are made
/// in bit order. The final store is an OR, not an assignment: already-set
/// registration bits survive.
///
/// # Original
/// - Ghidra: `FUN_80014380` at `0x80014380` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014380_FUN_80014380.c`
///
/// # Arguments
/// * `this` - scene node owning the sub-objects at `+0x04`, `+0x1B4`,
///   `+0x28C`, `+0x2A8`, `+0x2C0..+0x2CC`, `+0x2D0`.
/// * `mask` - bit set of registration steps (`1,2,4,8,0x10,0x20,0x40,0x80,
///   0x100`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to nine registration calls, up to three byte stores from the
/// `0x804248CC` defaults, and `flags |= mask` at `+0x00`.
///
/// # Safety
/// `this` must be valid up to `+0x2D6` and the selected sub-objects must be
/// acceptable to their callees.
///
/// # Confidence
/// medium - the mask and call order are exact; the role of each sub-object is
/// inferred from its constructor/destructor pair.
pub unsafe fn gx_state_save_save(this: usize, mask: u32) {
    let state = GXStateSave::at(this);
    // observed 0x80014390..0x800143D8: bit 0, sub-object at +0x1B4.
    if (mask & 1) != 0 {
        let _ = call1(FN_801C3FE0, state.vtx_attr_addr());
    }
    // observed 0x800143DC..0x800143F4: bit 1, array at +0x04, selector 0.
    if (mask & 2) != 0 {
        let _ = call2(FN_801C4700, 0, state.vtx_desc_addr());
    }
    // observed 0x800143F8..0x80014410: bit 2, block at +0x28C.
    if (mask & 4) != 0 {
        let _ = call1(FN_801C9900, state.unk_28c_addr());
    }
    // observed 0x80014414..0x8001442C: bit 3, block at +0x2A8.
    if (mask & 8) != 0 {
        let _ = call1(FN_801C9C40, (this + GXStateSave::OFFSET_UNK_2A8) as u32);
    }
    // observed 0x80014430..0x80014448: bit 4, pointer at +0x2D0.
    if (mask & 0x10) != 0 {
        let _ = call1(FN_801C5890, (this + GXStateSave::OFFSET_UNK_2D0) as u32);
    }
    // observed 0x8001444C..0x80014474: bit 5, four words +0x2C0..+0x2CC.
    if (mask & 0x20) != 0 {
        let _ = call4(
            FN_801C9CD0,
            (this + GXStateSave::OFFSET_UNK_2C0) as u32,
            (this + GXStateSave::OFFSET_UNK_2C4) as u32,
            (this + GXStateSave::OFFSET_UNK_2C8) as u32,
            (this + GXStateSave::OFFSET_UNK_2CC) as u32,
        );
    }
    // observed 0x80014478..0x800144B8: bits 6..8 copy default bytes from the
    // SDA block at 0x804248CC into +0x2D4, +0x2D5 and +0x2D6.
    if (mask & 0x40) != 0 {
        let value = platform::read_u8(SDA_DEFAULT_FLAGS);
        state.set_unk_2d4(value);
    }
    if (mask & 0x80) != 0 {
        let value = DatSdaDefaultFlags::at(SDA_DEFAULT_FLAGS).unk_1();
        state.set_unk_2d5(value);
    }
    if (mask & 0x100) != 0 {
        let value = DatSdaDefaultFlags::at(SDA_DEFAULT_FLAGS).unk_2();
        state.set_unk_2d6(value);
    }
    // observed 0x800144C0..0x800144C8: `or` the mask into the flag word.
    let flags = state.saved();
    state.set_saved(flags | mask);
}

/// Unregisters the sub-objects selected by the flag word at `this + 0x00`,
/// then clears the flag word.
///
/// This is the teardown mirror of [`gx_state_save_save`]. The bits are processed in a
/// different order (`1,2,0x10,4,8,0x20,0x40,0x80,0x100`) and every call has a
/// matching applier or finaliser.
///
/// # Original
/// - Ghidra: `FUN_80014480` at `0x80014480` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014480_FUN_80014480.c`
///
/// # Arguments
/// * `this` - scene node whose flag word selects the live sub-objects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to nine teardown calls, a six-float submission from `+0x2A8`, three
/// boolean finalisers from the bytes at `+0x2D4..+0x2D6`, and a zero store at
/// `+0x00`.
///
/// # Safety
/// `this` must be valid up to `+0x2D6`; every set bit must refer to a
/// sub-object that was constructed by [`gx_state_save_save`].
///
/// # Confidence
/// medium - control flow and operands are exact; the callee roles are inferred
/// from their names in the constructor/destructor pair.
pub unsafe fn gx_state_save_restore(this: usize) {
    let state = GXStateSave::at(this);
    // observed: the instruction stream reloads `*this` before every test
    // (`lwz r0,0(r31)` at 0x80014494, 0x800144A8, 0x800144C0, ...), so a
    // callee that changes the flag word is observed by later branches.
    if (state.saved() & 1) != 0 {
        let _ = call1(FN_801C3A30, state.vtx_attr_addr());
    }
    if (state.saved() & 2) != 0 {
        let _ = call2(FN_801C4250, 0, state.vtx_desc_addr());
    }
    if (state.saved() & 0x10) != 0 {
        let pointer = state.unk_2d0();
        let _ = call1(FN_801C5860, pointer);
    }
    if (state.saved() & 4) != 0 {
        let _ = call1(FN_802D31D0, state.unk_28c_addr());
    }
    // observed 0x800144F8..0x80014534: six single-precision arguments.
    if (state.saved() & 8) != 0 {
        call6_f32(
            FN_802D3200,
            state.unk_2a8(),
            state.unk_2ac(),
            state.unk_2b0(),
            state.unk_2b4(),
            state.unk_2b8(),
            state.unk_2bc(),
        );
    }
    // observed 0x80014538..0x80014550.
    if (state.saved() & 0x20) != 0 {
        let _ = call4(
            FN_802D3230,
            state.unk_2c0(),
            state.unk_2c4(),
            state.unk_2c8(),
            state.unk_2cc(),
        );
    }
    // observed 0x80014554..0x800145A0: `-(u32)byte >> 31` is `byte != 0`.
    if (state.saved() & 0x40) != 0 {
        let value = (state.unk_2d4() != 0) as u32;
        let _ = call1(FN_802D2F20, value);
    }
    if (state.saved() & 0x80) != 0 {
        let value = (state.unk_2d5() != 0) as u32;
        let _ = call1(FN_802D2F80, value);
    }
    if (state.saved() & 0x100) != 0 {
        let value = (state.unk_2d6() != 0) as u32;
        let _ = call1(FN_802D2FE0, value);
    }

    // observed 0x800145A4..0x800145AC.
    state.set_saved(0);
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;
    use crate::game::layouts::GXStateSave;


/// Clears the first word of a record.
///
/// `0x800105C0` (translated in `crate::game::path`) clears the same class of
/// record; the writer is a plain zero store with no guard.
///
/// # Original
/// - Ghidra: `FUN_80014330` at `0x80014330` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014330_FUN_80014330.c`
///
/// # Arguments
/// - `this`: record to clear; only its first word is written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word store of `0`.
///
/// # Safety
/// `this..this+4` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn gx_state_save_construct(this: usize) {
    GXStateSave::at(this).set_saved(0);
}
}

