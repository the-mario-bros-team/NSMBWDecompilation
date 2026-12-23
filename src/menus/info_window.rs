//! `dInfoWindow_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DInfoWindow};


/// Constructs a `dGameOver_c` screen object in place.
///
/// Installs class vtable `0x807D7E90` at `+0x60`, builds the layout at `+0x70`,
/// and clears the byte at `+0x220`.
///
/// # Original
/// `FUN_8061c1c0`, `0x8061C1C0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061c1c0_FUN_8061c1c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes the class vtable, initialises the layout, and clears one byte.
///
/// # Safety
/// `actor` must point to the full writable object.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dGameOver_c` table.
pub unsafe fn info_window_construct(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DInfoWindow::OFFSET_VPTR, crate::platform::rel(0x807D_7E90));
    abi_call1!(0x800C_8950, actor + DInfoWindow::OFFSET_LAYOUT);
    platform::write_u8(actor + DInfoWindow::OFFSET_STATE_MGR + 0x18, 0);
    actor
}


// ---------------------------------------------------------------------------
// dLetterWindow_c: layout and button clips (0x8061C310..0x8061CEC0)
// ---------------------------------------------------------------------------

/// Loads the `infoWindow/infoWindow.arc` layout into an unnamed screen.
///
/// The screen keeps its NW4R layout directly at `+0x70` (unlike the
/// `dLetterWindow_c` family, which uses `+0xAC`). The brlyt is
/// `infoWindow_00.brlyt`, the two clips `infoWindow_00_inInfoWindow` and
/// `infoWindow_00_outFinishInfo` are bound as a block, the animation id is
/// cached at `+0x208`, and the `W_finishInfo_00` and `T_finishInfo_00` panes
/// are written to `+0x20C` and `+0x210`.
///
/// # Original
/// - Ghidra: `FUN_8061c310` at `0x8061c310` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061c310_FUN_8061c310.c`
///
/// # Arguments
/// * `screen` - object whose NW4R layout sits at `+0x70`; the vtable word is
///   `+0x78`, the interface anchors are `+0x208..+0x210`.
///
/// # Returns
/// `true` when the archive loaded, `false` otherwise.
///
/// # Side effects
/// Calls `0x800C8CB0`, the layout virtual `+0x14`, `0x800C8FB0`,
/// `0x800C90F0`, `0x80007220`, `0x800C8DD0` and `0x800C8EB0`; writes the three
/// interface words.
///
/// # Safety
/// `screen` must be a live object of the class that owns the `+0x70` layout.
///
/// # Confidence
/// medium - every call and offset is literal; the class identity is
/// `// unknown:` because only this one body references the info-window archive.
pub unsafe fn load_info_window_layout_8061c310(screen: usize) -> bool {
    let info_window = DInfoWindow::at(screen);
    let loaded = abi_call3!(0x800C_8CB0, screen + DInfoWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7E60u32), 0);
    if loaded != 0 {
        // observed: the layout vtable word lives at +0x08 of the layout object.
        let function = ptr_at(ptr_at(screen + DInfoWindow::OFFSET_LAYOUT + 0x8) + 0x14);
        abi_call3!(function, screen + DInfoWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7E7Cu32), 0);
        // unknown: 0x800C8FB0 binds the four-clip brlan block.
        abi_call3!(0x800C_8FB0, screen + DInfoWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7DE8u32), 2);
        // unknown: 0x800C90F0 binds a pane animation; 0x807C6C70 is its table.
        abi_call4!(0x800C_90F0, screen + DInfoWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7E10u32), crate::platform::rel(0x807C_6C70u32), 4);
        let animation = abi_call1!(0x8000_7220, screen + DInfoWindow::OFFSET_LAYOUT);
        platform::write_u32(info_window.state_mgr_addr() as usize, animation);
        // unknown: 0x800C8DD0 / 0x800C8EB0 resolve and store pane handles.
        abi_call4!(0x800C_8DD0, screen + DInfoWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7E30u32), screen + DInfoWindow::OFFSET_STATE_MGR + 0x4, 1);
        abi_call4!(0x800C_8EB0, screen + DInfoWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7E58u32), screen + DInfoWindow::OFFSET_STATE_MGR + 0x8, 2);
    }
    loaded != 0
}
