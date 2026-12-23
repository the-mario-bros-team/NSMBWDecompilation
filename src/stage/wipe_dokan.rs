//! `dWipeDokan_c`: 3 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor, DWipeDokan, SLytPaneS, SPlayerIndexGlobalS};
use crate::ui::hud::*;


/// Constructs the `wipeDokan` (door) transition scene.
///
/// Same shape as [`d_wipe_circle_construct`] with the door scene vtable, the SDA slot at
/// `0x80429C38`, and a build flag at `+0x1B8`.
///
/// # Original
/// - Ghidra: `FUN_8001bb90` at `0x8001BB90` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001bb90_FUN_8001bb90.c`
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
/// `SDA_BASE - 0x5A48`, and clears `+0x1B8`.
///
/// # Safety
/// `this` writable through `+0x1B8`, `colour` readable for one word.
///
/// # Confidence
/// medium - same two-operand base-constructor call as [`d_wipe_circle_construct`].
pub unsafe fn d_wipe_dokan_construct(this: usize, colour: usize, status: u32) -> usize {
    let mut copied = crate::platform::GuestLocal::new(platform::read_u32(colour));
    // observed: `r5` (the `EStatus`) passes through to `0x8016DC00` untouched.
    platform::call3(
        FN_8016DC00,
        p32(this),
        p32(copied.as_mut_ptr() as usize),
        status,
    );
    DWipeDokan::at(this).set_unk_0(VT_WIPE_DOKAN);
    platform::call1(FN_800C8950, p32(this + DWipeDokan::OFFSET_UNK_14));
    platform::write_u32(SDA_BASE - 0x5A48, p32(this));
    DWipeDokan::at(this).set_unk_1b8(0);
    this
}

/// Builds the `wipeDokan` layout on first use.
///
/// Loads `wipeDokan/wipeDokan.arc`, selects `wipeDokan_02.brlyt`, binds four
/// animations and four panes, stores and hides the root pane, and sets the state
/// word to `3`.
///
/// # Original
/// - Ghidra: `FUN_8001bc60` at `0x8001BC60` (260 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001bc60_FUN_8001bc60.c`
///
/// # Arguments
/// - `this`: `wipeDokan` scene, layout holder at `+0x14`.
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
/// medium - the layout names and four-element binds are literal, but the
/// `SDA_BASE - 0x7EB8` bind table is unnamed.
pub unsafe fn d_wipe_dokan_create_layout(this: usize) -> u32 {
    let wipe_dokan = DWipeDokan::at(this);
    if wipe_dokan.unk_1b8() != 0 {
        return 1;
    }
    let archive = platform::call3(FN_800C8CB0, p32(this + DWipeDokan::OFFSET_UNK_14), p32(S_WIPE_DOKAN_ARC), 0);
    if archive == 0 {
        return 0;
    }
    let set_layout = vtable_method(this, 0x1C, 0x14);
    platform::call3(
        set_layout,
        p32(this + DWipeDokan::OFFSET_UNK_14),
        p32(S_WIPE_DOKAN_BRLYT),
        0,
    );
    platform::call3(
        FN_800C8FB0,
        p32(this + DWipeDokan::OFFSET_UNK_14),
        p32(TABLE_WIPE_DOKAN_ANIMS),
        4,
    );
    platform::call4(
        FN_800C90F0,
        p32(this + DWipeDokan::OFFSET_UNK_14),
        p32(TABLE_WIPE_DOKAN_PANES),
        p32(TABLE_WIPE_DOKAN_RES),
        4,
    );
    let root = platform::call1(FN_80007220, p32(this + DWipeDokan::OFFSET_UNK_14));
    wipe_dokan.set_unk_1ac(root);
    platform::call4(
        FN_800C8E40,
        p32(this + DWipeDokan::OFFSET_UNK_14),
        p32(TABLE_WIPE_DOKAN_BIND),
        p32(this + DWipeDokan::OFFSET_UNK_1B0),
        1,
    );
    wipe_dokan.set_unk_1b8(1);
    platform::call1(FN_800C9500, p32(this + DWipeDokan::OFFSET_UNK_14));
    let pane = wipe_dokan.unk_1ac() as usize;
    SLytPaneS::at(pane as usize).set_flags(SLytPaneS::at(pane as usize).flags() & 0xFE);
    wipe_dokan.set_unk_20(0x9A);
    wipe_dokan.set_unk_1b4(3);
    1
}

/// Tests whether the current player is still inside a fade window.
///
/// The global at `SDA_BASE - 0x59EC` is dereferenced and its `+0x80` word must
/// be non-negative. The current player record then comes from `0x8005F900`; a
/// null record fails. Otherwise the frame delta returned by `0x800B30E0` must be
/// smaller than the record's `f32` at `+0xB0` for the test to succeed.
///
/// # Original
/// - Ghidra: `FUN_8001bf20` at `0x8001BF20` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001bf20_FUN_8001bf20.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `true` while the delta is below the record's threshold.
///
/// # Side effects
/// Two callee invocations; no writes.
///
/// # Safety
/// The global and the record returned by `0x8005F900` must be readable.
///
/// # Confidence
/// medium - the guard, the delta call and the `f32` compare are literal; the
/// meaning of `+0x80` and `+0xB0` is unknown.
pub unsafe fn d_wipe_dokan_mu_ki_decision() -> bool {
    let global = platform::read_u32(G_SDA_59EC) as usize;
    let index = SPlayerIndexGlobalS::at(global as usize).player_index();
    if index < 0 {
        return false;
    }

    // observed 0x8001BF34..0x8001BF48: the `+0x80` word stays in `r3` for
    // `0x8005F900`, which indexes its player table with it.
    let record = platform::call1(FN_8005F900, index as u32) as usize;
    if record == 0 {
        return false;
    }

    let delta = call_f32_0(FN_800B30E0);
    (delta as f64) < (DBaseActor::at(record as usize).pos().y() as f64)
}
