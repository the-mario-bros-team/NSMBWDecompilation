//! `dWipeMario_c`: 2 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DWipeMario, SLytPaneS};
use crate::ui::hud::*;


/// Constructs the `wipeMario` transition scene.
///
/// Same shape as [`d_wipe_circle_construct`] with the Mario vtable, the SDA slot at
/// `0x80429C48`, and a build flag at `+0x1B8`.
///
/// # Original
/// - Ghidra: `FUN_8001c690` at `0x8001C690` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001c690_FUN_8001c690.c`
///
/// # Arguments
/// - `this`: scene storage.
/// - `colour`: pointer to the colour/parameter record.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable, initialises `+0x14`, publishes `this` at
/// `SDA_BASE - 0x5A38`, and clears `+0x1B8`.
///
/// # Safety
/// `this` writable through `+0x1B8`, `colour` readable for one word.
///
/// # Confidence
/// medium - same two-operand base-constructor call as [`d_wipe_circle_construct`].
pub unsafe fn d_wipe_mario_construct(this: usize, colour: usize, status: u32) -> usize {
    let mut copied = crate::platform::GuestLocal::new(platform::read_u32(colour));
    // observed: `r5` (the `EStatus`) passes through to `0x8016DC00` untouched.
    platform::call3(
        FN_8016DC00,
        p32(this),
        p32(copied.as_mut_ptr() as usize),
        status,
    );
    DWipeMario::at(this).set_unk_0(VT_WIPE_MARIO);
    platform::call1(FN_800C8950, p32(this + DWipeMario::OFFSET_UNK_14));
    platform::write_u32(SDA_BASE - 0x5A38, p32(this));
    DWipeMario::at(this).set_unk_1b8(0);
    this
}

/// Builds the `wipeMario` layout on first use.
///
/// Loads `wipeMario/wipeMario.arc`, selects `wipeMario_02.brlyt`, binds two
/// animations and two panes, stores and hides the root pane, and sets the state
/// word to `3`.
///
/// # Original
/// - Ghidra: `FUN_8001c760` at `0x8001C760` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001c760_FUN_8001c760.c`
///
/// # Arguments
/// - `this`: `wipeMario` scene, layout holder at `+0x14`.
///
/// # Returns
/// `1` when available, `0` when the archive load failed.
///
/// # Side effects
/// Loads an archive, binds animations/panes, writes `+0x1AC`,
/// `+0x1B0`/`+0x1B4`/`+0x1B8` and `+0x20`, and hides the root pane.
///
/// # Safety
/// `+0x14` and `+0x1AC` must be live NW4R objects.
///
/// # Confidence
/// medium - the layout names and two-element binds are literal, but the SDA
/// animation/pane tables are unnamed.
pub unsafe fn d_wipe_mario_create_layout(this: usize) -> u32 {
    let wipe_mario = DWipeMario::at(this);
    if wipe_mario.unk_1b8() != 0 {
        return 1;
    }
    let archive = platform::call3(FN_800C8CB0, p32(this + DWipeMario::OFFSET_UNK_14), p32(S_WIPE_MARIO_ARC), 0);
    if archive == 0 {
        return 0;
    }
    let set_layout = vtable_method(this, 0x1C, 0x14);
    platform::call3(
        set_layout,
        p32(this + DWipeMario::OFFSET_UNK_14),
        p32(S_WIPE_MARIO_BRLYT),
        0,
    );
    platform::call3(
        FN_800C8FB0,
        p32(this + DWipeMario::OFFSET_UNK_14),
        p32(TABLE_WIPE_MARIO_ANIMS),
        2,
    );
    platform::call4(
        FN_800C90F0,
        p32(this + DWipeMario::OFFSET_UNK_14),
        p32(TABLE_WIPE_MARIO_PANES),
        p32(TABLE_WIPE_MARIO_RES),
        2,
    );
    let root = platform::call1(FN_80007220, p32(this + DWipeMario::OFFSET_UNK_14));
    wipe_mario.set_unk_1ac(root);
    platform::call4(
        FN_800C8DD0,
        p32(this + DWipeMario::OFFSET_UNK_14),
        p32(TABLE_WIPE_MARIO_BIND),
        p32(this + DWipeMario::OFFSET_UNK_1B0),
        1,
    );
    wipe_mario.set_unk_1b8(1);
    platform::call1(FN_800C9500, p32(this + DWipeMario::OFFSET_UNK_14));
    let pane = wipe_mario.unk_1ac() as usize;
    SLytPaneS::at(pane as usize).set_flags(SLytPaneS::at(pane as usize).flags() & 0xFE);
    wipe_mario.set_unk_20(0x9A);
    wipe_mario.set_unk_1b4(3);
    1
}
