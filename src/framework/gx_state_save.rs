//! `GXStateSave_c`: 4 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::actor::*;


/// Releases `this` when the pointer is non-null and `release` is positive.
///
/// Byte-identical to [`fn_80014200`]; the two addresses are separate inline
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
pub unsafe fn fn_80014340(this: usize, release: i32) -> usize {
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
pub unsafe fn fn_80014380(this: usize, mask: u32) {
    // observed 0x80014390..0x800143D8: bit 0, sub-object at +0x1B4.
    if (mask & 1) != 0 {
        let _ = call1(FN_801C3FE0, (this + 0x1B4) as u32);
    }
    // observed 0x800143DC..0x800143F4: bit 1, array at +0x04, selector 0.
    if (mask & 2) != 0 {
        let _ = call2(FN_801C4700, 0, (this + 4) as u32);
    }
    // observed 0x800143F8..0x80014410: bit 2, block at +0x28C.
    if (mask & 4) != 0 {
        let _ = call1(FN_801C9900, (this + 0x28C) as u32);
    }
    // observed 0x80014414..0x8001442C: bit 3, block at +0x2A8.
    if (mask & 8) != 0 {
        let _ = call1(FN_801C9C40, (this + 0x2A8) as u32);
    }
    // observed 0x80014430..0x80014448: bit 4, pointer at +0x2D0.
    if (mask & 0x10) != 0 {
        let _ = call1(FN_801C5890, (this + 0x2D0) as u32);
    }
    // observed 0x8001444C..0x80014474: bit 5, four words +0x2C0..+0x2CC.
    if (mask & 0x20) != 0 {
        let _ = call4(
            FN_801C9CD0,
            (this + 0x2C0) as u32,
            (this + 0x2C4) as u32,
            (this + 0x2C8) as u32,
            (this + 0x2CC) as u32,
        );
    }
    // observed 0x80014478..0x800144B8: bits 6..8 copy default bytes from the
    // SDA block at 0x804248CC into +0x2D4, +0x2D5 and +0x2D6.
    if (mask & 0x40) != 0 {
        let value = platform::read_u8(SDA_DEFAULT_FLAGS);
        platform::write_u8(this + 0x2D4, value);
    }
    if (mask & 0x80) != 0 {
        let value = platform::read_u8(SDA_DEFAULT_FLAGS + 1);
        platform::write_u8(this + 0x2D5, value);
    }
    if (mask & 0x100) != 0 {
        let value = platform::read_u8(SDA_DEFAULT_FLAGS + 2);
        platform::write_u8(this + 0x2D6, value);
    }
    // observed 0x800144C0..0x800144C8: `or` the mask into the flag word.
    let flags = platform::read_u32(this);
    platform::write_u32(this, flags | mask);
}

/// Unregisters the sub-objects selected by the flag word at `this + 0x00`,
/// then clears the flag word.
///
/// This is the teardown mirror of [`fn_80014380`]. The bits are processed in a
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
/// sub-object that was constructed by [`fn_80014380`].
///
/// # Confidence
/// medium - control flow and operands are exact; the callee roles are inferred
/// from their names in the constructor/destructor pair.
pub unsafe fn fn_80014480(this: usize) {
    // observed: the instruction stream reloads `*this` before every test
    // (`lwz r0,0(r31)` at 0x80014494, 0x800144A8, 0x800144C0, ...), so a
    // callee that changes the flag word is observed by later branches.
    if (platform::read_u32(this) & 1) != 0 {
        let _ = call1(FN_801C3A30, (this + 0x1B4) as u32);
    }
    if (platform::read_u32(this) & 2) != 0 {
        let _ = call2(FN_801C4250, 0, (this + 4) as u32);
    }
    if (platform::read_u32(this) & 0x10) != 0 {
        let pointer = platform::read_u32(this + 0x2D0);
        let _ = call1(FN_801C5860, pointer);
    }
    if (platform::read_u32(this) & 4) != 0 {
        let _ = call1(FN_802D31D0, (this + 0x28C) as u32);
    }
    // observed 0x800144F8..0x80014534: six single-precision arguments.
    if (platform::read_u32(this) & 8) != 0 {
        call6_f32(
            FN_802D3200,
            read_f32(this + 0x2A8),
            read_f32(this + 0x2AC),
            read_f32(this + 0x2B0),
            read_f32(this + 0x2B4),
            read_f32(this + 0x2B8),
            read_f32(this + 0x2BC),
        );
    }
    // observed 0x80014538..0x80014550.
    if (platform::read_u32(this) & 0x20) != 0 {
        let _ = call4(
            FN_802D3230,
            platform::read_u32(this + 0x2C0),
            platform::read_u32(this + 0x2C4),
            platform::read_u32(this + 0x2C8),
            platform::read_u32(this + 0x2CC),
        );
    }
    // observed 0x80014554..0x800145A0: `-(u32)byte >> 31` is `byte != 0`.
    if (platform::read_u32(this) & 0x40) != 0 {
        let value = (platform::read_u8(this + 0x2D4) != 0) as u32;
        let _ = call1(FN_802D2F20, value);
    }
    if (platform::read_u32(this) & 0x80) != 0 {
        let value = (platform::read_u8(this + 0x2D5) != 0) as u32;
        let _ = call1(FN_802D2F80, value);
    }
    if (platform::read_u32(this) & 0x100) != 0 {
        let value = (platform::read_u8(this + 0x2D6) != 0) as u32;
        let _ = call1(FN_802D2FE0, value);
    }

    // observed 0x800145A4..0x800145AC.
    platform::write_u32(this, 0);
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;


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
pub unsafe fn fn_80014330(this: usize) {
    platform::write_u32(this, 0);
}
}

