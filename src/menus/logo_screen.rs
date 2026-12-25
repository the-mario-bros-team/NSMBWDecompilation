//! `dLogoScreen_c`: 4 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::{DLogoScreen};


/// Constructs the small layout overlay object.
///
/// # Original
/// - Ghidra: `FUN_8010EFA0` at `0x8010EFA0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010efa0_FUN_8010efa0.c`
///
/// # Arguments
/// * `this` - object storage, at least `0x209` bytes.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Installs vtable `0x80322DD0` at `+0x60`, constructs the layout at `+0x70`
/// and clears `+0x208`.
///
/// # Safety
/// `this` must be writable through `+0x208`.
///
/// # Confidence
/// high - the three actions and the vtable address are literal.
pub unsafe fn logo_screen_ct(this: usize) -> usize {
    let logo_screen = DLogoScreen::at(this);
    platform::call1(FUN_8006C420, this as u32);
    platform::write_u32(this + crate::game::layouts::DLogoScreen::OFFSET_VPTR, W97_VTABLE_80322DD0 as u32);
    platform::call1(W97_FUN_800C8950, (this + 0x70) as u32);
    logo_screen.set_unk_208(0);
    this
}

/// Advances the overlay's layout when both ready bytes are set.
///
/// # Original
/// - Ghidra: `FUN_8010F340` at `0x8010F340` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010f340_FUN_8010f340.c`
///
/// # Arguments
/// * `this` - overlay object built by [`logo_screen_ct`].
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x800C9560(this + 0x70)` and the layout vtable slot `+0x10` when
/// `+0x208` and `+0x209` are both non-zero.
///
/// # Safety
/// `+0x78` must hold the layout vtable pointer and `+0x70` the layout object.
///
/// # Confidence
/// high - both guards, the prepare call and the slot offset are literal; the
/// vtable pointer is read from `+0x78` while the receiver is `+0x70`, exactly
/// as printed.
pub unsafe fn logo_screen_execute(this: usize) -> u32 {
    let logo_screen = DLogoScreen::at(this);
    if logo_screen.unk_208() != 0 && logo_screen.unk_209() != 0 {
        platform::call1(W97_FUN_800C9560, (this + 0x70) as u32);
        let vtable = logo_screen.unk_78() as usize;
        let entry = platform::read_u32(vtable + 0x10) as usize;
        platform::call1(entry, (this + 0x70) as u32);
    }
    1
}

/// Draws the overlay through `0x80163850` when both ready bytes are set.
///
/// # Original
/// - Ghidra: `FUN_8010F3A0` at `0x8010F3A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010f3a0_FUN_8010f3a0.c`
///
/// # Arguments
/// * `this` - overlay object built by [`logo_screen_ct`].
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One `0x80163850(this + 0x70)` call.
///
/// # Safety
/// `this + 0x70` must be the overlay's state object.
///
/// # Confidence
/// high - the guard pair and the call are literal; the export prints the
/// callee through its `thunk_FUN_80163850` alias, so the target address is
/// used directly.
pub unsafe fn logo_screen_draw(this: usize) -> u32 {
    let logo_screen = DLogoScreen::at(this);
    if logo_screen.unk_208() != 0 && logo_screen.unk_209() != 0 {
        platform::call1(W97_FUN_80163850, (this + 0x70) as u32);
    }
    1
}

/// Opens `WiiStrap.arc`, selects the language message file and binds it.
///
/// # Original
/// - Ghidra: `FUN_8010F0C0` at `0x8010F0C0` (552 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010f0c0_FUN_8010f0c0.c`
///
/// # Arguments
/// * `object` - strap overlay with the archive handle at `+0x70` and the ready
///   byte at `+0x208`.
///
/// # Returns
/// `1` when the archive was already ready or was bound, `0` when the open
/// failed.
///
/// # Side effects
/// Allocates a `0x64`-byte message buffer, appends language strings, binds the
/// strap resources and flushes the archive.
///
/// # Safety
/// `object` must be live and the archive/resource managers behind `0x800C8BB0`
/// and `0x800C90F0` must be initialised.
///
/// # Confidence
/// medium - the branch ladder and every call are literal; the language table
/// addresses are the ones the export prints, and the string roles are inferred
/// from their contents.
pub unsafe fn logo_screen_create_layout(object: usize) -> u32 {
    let logo_screen = DLogoScreen::at(object);
    if logo_screen.unk_208() != 0 {
        return 1;
    }
    let opened = platform::call4(
        W103_FUN_800C8BB0,
        (object + 0x70) as u32,
        0x8032_2D88,
        2,
        1,
    );
    if opened == 0 {
        return 0;
    }
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x64]);
    platform::call3(W103_FUN_800046B4, buffer.as_mut_ptr() as u32, 0, 100);
    platform::call3(
        W103_FUN_802E1A68,
        buffer.as_mut_ptr() as u32,
        0x8032_2DA0,
        99,
    );
    let language = call0_u32(W103_FUN_800B4610) as u8;
    let name = match language {
        3 => SDA_BASE - 0x6424,
        2 => 0x8032_2DAC,
        5 => 0x8032_2DB8,
        4 => SDA_BASE - 0x641C,
        6 => 0x8032_2DC4,
        _ => SDA_BASE - 0x642C,
    };
    platform::call3(W103_FUN_802E1A68, buffer.as_mut_ptr() as u32, name as u32, 99);
    platform::call3(
        W103_FUN_802E1A68,
        buffer.as_mut_ptr() as u32,
        (SDA_BASE - 0x6414) as u32,
        99,
    );
    let vtable = logo_screen.unk_78() as usize;
    platform::call3(
        platform::read_u32(vtable + 0x14) as usize,
        (object + 0x70) as u32,
        buffer.as_ptr() as u32,
        0,
    );
    let language = call0_u32(W103_FUN_800B4610) as u8;
    let message = match language {
        3 => SDA_BASE - 0x6444,
        2 => SDA_BASE - 0x6440,
        5 => SDA_BASE - 0x643C,
        4 => SDA_BASE - 0x6438,
        6 => SDA_BASE - 0x6434,
        _ => SDA_BASE - 0x6448,
    };
    platform::call3(W103_FUN_800C8FB0, (object + 0x70) as u32, message as u32, 1);
    platform::call4(
        W103_FUN_800C90F0,
        (object + 0x70) as u32,
        (SDA_BASE - 0x6430) as u32,
        (SDA2_BASE - 0x3480) as u32,
        1,
    );
    platform::call2(W103_FUN_800C9380, (object + 0x70) as u32, 0);
    1
}
