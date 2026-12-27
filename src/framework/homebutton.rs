//! `homebutton`: 5 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatTableBatteryPowerPanes, RecHomebuttonHomeButtonInitBatteryPlayers};
use crate::game::layouts::{HbBatteryState, HbLayoutOwner, HbLytPane};
use crate::game::layouts::{HomebuttonHomeButton};
use crate::ui::hud::*;


/// Maps the controller battery level to the ten-segment gauge.
///
/// `0x801E3420()` returns the cached level byte (0..0xFF). It is converted to
/// a gauge value with `bias + scale * (level - offset)`, clamped/stored by
/// `0x801E3460(0x7F)`, and then four per-player widgets receive the normalized
/// value. Finally ten pane slots are shown or hidden depending on whether the
/// slot index is below the gauge value.
///
/// The original is written in paired-single/GQR code; Ghidra renders it with
/// bogus `ldexpf`/`unaff_GQR0` noise. Only the scalar float math is reproduced
/// here.
///
/// # Original
/// - Ghidra: `FUN_80176410` at `0x80176410` (512 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80176410_FUN_80176410.c`
///
/// # Arguments
/// * `this` - home-button menu object (layout owners at `+0x238`, widgets at
///   `+0x2AC`, pane array at `+0x2F0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the cached level (`0x801E3460`), `+0x84`, four widget values, and the
/// `+0x14` word of ten panes. Each pane is activated through `0x80171400`.
///
/// # Safety
/// `this` must be the live menu object; the pane array entries selected by the
/// state table must be writable.
///
/// # Confidence
/// medium - the integer control flow and the two table walks are exact; the
/// float constants are read from `.sdata2` at run time and the paired-single
/// rendering is not literal.
pub unsafe fn homebutton_home_button_init_volume(this: usize) {
    let homebutton_home_button = HomebuttonHomeButton::at(this);
    // observed: `uVar3 = FUN_801e3420();` then `uVar3 & 0xff`.
    let level = (call0_r(FN_801E3420) & 0xFF) as f32;

    // observed: `lfd` of the double 2^52 at 0x802F5D98 / `fsubs` is the unsigned
    // int-to-float conversion of `level` itself, then `fmuls`/`fadds`.
    let gauge = platform::read_f32(DAT_802F5DB4)
        + platform::read_f32(DAT_802F5DB8) * level;
    // observed: the result is truncated to `int` and stored at `+0x84`.
    homebutton_home_button.set_unk_84(((gauge as i32 as u32) as i32));

    platform::call1(FN_801E3460, 0x7F);

    // observed: four widgets, one per controller channel.
    // observed: `lwz 0x84` / `xoris 0x8000` / `lfd` of the double 2^52 + 2^31 at
    // 0x802F5DC0 / `fsubs`: the signed int as f32, then `fdivs`.
    let value = homebutton_home_button.unk_84() as f32;
    let normalized = value / platform::read_f32(DAT_802F5DBC);

    for player in 0..4usize {
        let widget = HomebuttonHomeButton::at(this).unk_2ac_by_4(player);
        call_f64_u32(FN_80173500, normalized as f64, widget);
        platform::call1(FN_801734E0, widget);
    }

    // observed: ten segments; below the gauge value = state 0x0A, else 0x09.
    for slot in 0..10u32 {
        let state = if (slot as i32) < homebutton_home_button.unk_84() {
            0x0A
        } else {
            0x09
        };
        let index = find_ui_state(slot + 0x15, state);
        // observed: no bounds check; `index == -1` addresses `+0x2EC`.
        let slot_addr = (this as isize + 0x2F0 + (index as isize) * 4) as usize;
        let pane = platform::read_u32(slot_addr) as usize;
        let pane_view = HbLytPane::at(pane);
        platform::call1(FN_80171400, p32(pane));
        pane_view.set_unk_14(1);
    }
}

/// Initialises the controller-information frame of the home-button menu.
///
/// The body calls the controller-info module (`0x801A18C0..0x801A3450`),
/// stores six float constants and finally enables the frame at `+0x97`.
/// The optional callback at `resource + 0x14` is invoked twice with
/// `(0,0)` before and `(1,0)` after the setup.
///
/// # Original
/// - Ghidra: `FUN_80176610` at `0x80176610` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80176610_FUN_80176610.c`
///
/// # Arguments
/// * `this` - home-button menu object; its `+0x04` resource may carry a
///   callback pointer at `+0x14`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x624..+0x628`, `+0x77C..+0x790`, `+0x97` and many controller-info
/// globals through the calls.
///
/// # Safety
/// `this` must be writable through `+0x798`; the callback, if present, must be
/// valid code.
///
/// # Confidence
/// high for the call sequence and the stores; medium for the callback's role
/// (`// inferred:` a begin/end notification pair).
pub unsafe fn homebutton_home_button_init_sound(this: usize) {
    let homebutton_home_button = HomebuttonHomeButton::at(this);
    let callback = platform::read_u32(homebutton_home_button.unk_4() as usize + 0x14) as usize;
    if callback != 0 {
        platform::call2(callback, 0, 0);
    }

    homebutton_home_button.set_unk_624(call0_r(FN_801A18C0) as u16);
    homebutton_home_button.set_unk_626(call0_r(FN_801A18D0) as u16);
    homebutton_home_button.set_unk_628(call0_r(FN_801A18E0) as u16);

    platform::call2(FN_801A9B00, p32(this + 0x62C), p32(this + 0x630));
    platform::call2(FN_801A0DF0, p32(this + 0x794), p32(this + 0x798));
    platform::call2(FN_801A9AF0, p32(FN_80174DF0), p32(FN_80174E00));

    // observed: the six stores appear in this order in the Ghidra output.
    homebutton_home_button.set_unk_78c(platform::read_u32(DAT_802F5D90));
    homebutton_home_button.set_unk_784(platform::read_u32(DAT_802F5DC8));
    homebutton_home_button.set_unk_77c(platform::read_u32(DAT_802F5DCC));
    homebutton_home_button.set_unk_788(platform::read_u32(DAT_802F5D90));
    homebutton_home_button.set_unk_790(platform::read_u32(DAT_802F5D90));
    homebutton_home_button.set_unk_780(platform::read_u32(DAT_802F5D94));

    platform::call1(FN_801A33B0, p32(this + 0x634));
    platform::call2(FN_801A0CA0, p32(FN_801A3450), p32(this + 0x634));

    platform::call1(FN_801A1910, 0x8000);
    platform::call1(FN_801A1920, 0);
    platform::call1(FN_801A1930, 0);

    if callback != 0 {
        platform::call2(callback, 1, 0);
    }

    let controller_type = call0_r(FN_801DD450) as u8;
    platform::call1(THUNK_80191250, controller_type as u32);
    homebutton_home_button.set_unk_97(1);
}

/// Refreshes the `N_Trans` node and battery panes for four player slots.
///
/// `players` points to four words; a zero word means "no controller". For each
/// player the body hides or shows `N_Trans` on the primary player layout,
/// selects the pane for state `0x10`/`0x11` through [`TABLE_UI_STATE_PAIRS`],
/// and records the connected flag at `this + 0x80 + player`. After the four
/// players, every battery-power pane is hidden and the gauge counter at
/// `+0x7C` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80176740` at `0x80176740` (620 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80176740_FUN_80176740.c`
///
/// # Arguments
/// * `this` - home-button menu object.
/// * `players` - pointer to four `u32` controller/player words (the second
///   argument is not printed by Ghidra but is consumed through the
///   `__savegprlr` pair; see the doc comment).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `N_Trans + 0xCF`, five pane `+0x14` words, `+0x80..+0x83` and
/// `+0x7C`; calls the per-player widget update `0x80173920`.
///
/// # Safety
/// `players` must be readable for 16 bytes; `this` must be the live menu.
///
/// # Confidence
/// medium - the loops and pane offsets are exact; the second argument is
/// reconstructed from the register-save prologue.
pub unsafe fn homebutton_home_button_init_battery(this: usize, players: usize) {
    let homebutton_home_button = HomebuttonHomeButton::at(this);
    for player in 0..4usize {
        let connected =
            RecHomebuttonHomeButtonInitBatteryPlayers::at(players).unk_0_by_4(player * 4) != 0;

        // observed: `iVar4` advances by one word per player, so the owner is
        // `this + 0x23C + player * 4`.

        // observed: `N_Trans` is hidden when the slot word is zero.
        let show = if connected { 1u8 } else { 0u8 };

        // observed: the `N_Trans` update is skipped when the resource word at
        // `+0x20` is non-zero.
        if platform::read_u32(homebutton_home_button.unk_4() as usize + 0x20) == 0 {
            let layout_owner = HomebuttonHomeButton::at(this).unk_23c_by_4(player) as usize;
            let layout_owner_view = HbLayoutOwner::at(layout_owner);
            let layout = layout_owner_view.unk_10() as usize;
            let trans = platform::call3(
                vtable_method(layout, 0, 0x3C),
                p32(layout),
                platform::read_u32(S_N_TRANS),
                1,
            ) as usize;
            let trans_view = HbLytPane::at(trans);
            trans_view.set_unk_cf((trans_view.unk_cf() & 0xFE) | show);
        }

        let state = if connected { 0x11 } else { 0x10 };
        let index = find_ui_state(player as u32 + 0x1F, state);
        let slot = (this as isize + 0x2F0 + (index as isize) * 4) as usize;
        let pane = platform::read_u32(slot) as usize;
        platform::call1(FN_80171400, p32(pane));
        HbLytPane::at(pane).set_unk_14(1);

        HomebuttonHomeButton::at(this).set_unk_80_by_1(player, show);

        if connected {
            platform::call2(
                FN_80173920,
                HomebuttonHomeButton::at(this).unk_2ac_by_4(player),
                p32(this + 0x1AC + player * 0x18),
            );
        }
    }

    // observed: four groups of four battery-power panes, all hidden.
    for i in 0..16usize {
        let battery_owner = homebutton_home_button.unk_238() as usize;
        let battery_owner_view = HbLayoutOwner::at(battery_owner);
        let battery_layout = battery_owner_view.unk_10() as usize;
        let name = DatTableBatteryPowerPanes::at(TABLE_BATTERY_POWER_PANES).unk_0_by_4(i);
        let pane = platform::call3(
            vtable_method(battery_layout, 0, 0x3C),
            p32(battery_layout),
            name,
            1,
        ) as usize;
        HbLytPane::at(pane).set_unk_cf(HbLytPane::at(pane).unk_cf() & 0xFE);
    }

    homebutton_home_button.set_unk_7c(0);
}

/// Shows the four battery-power panes of one player according to its segment
/// count, then activates the matching info pane.
///
/// For each of the four names at `TABLE_BATTERY_POWER_PANES + player * 4`, the
/// visibility bit is set while `segment < *(u8 *)(this + player*0x18 + 0x1C0)`.
/// The count also chooses the state (`0x15` for 0/1, `0x11` otherwise) used to
/// find the info pane in [`TABLE_UI_STATE_PAIRS`].
///
/// # Original
/// - Ghidra: `FUN_801786b0` at `0x801786B0` (516 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801786b0_FUN_801786b0.c`
///
/// # Arguments
/// * `this` - home-button menu object.
/// * `player` - controller/player index `0..3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four pane visibility bytes at `+0xCF`, one pane's `+0x14` word,
/// optionally resets `+0x7C` to zero, and finalises the player widget through
/// `0x80173A10`.
///
/// # Safety
/// `this` must be the live menu; `player` must be below 4.
///
/// # Confidence
/// medium - every store is exact; the `0x15`/`0x11` state names and the
/// battery-level meaning are inferred from the table shape.
pub unsafe fn homebutton_home_button_calc_battery(this: usize, player: u32) {
    let homebutton_home_button = HomebuttonHomeButton::at(this);
    let state = this + player as usize * 0x18;
    let state_view = HbBatteryState::at(state);
    let segments = state_view.unk_1c0();

    let layout_owner = homebutton_home_button.unk_238() as usize;
    let layout_owner_view = HbLayoutOwner::at(layout_owner);
    let layout = layout_owner_view.unk_10() as usize;

    for segment in 0..4u32 {
        let name = DatTableBatteryPowerPanes::at(TABLE_BATTERY_POWER_PANES).unk_0_by_4((player as usize * 4 + segment as usize));
        let pane = platform::call3(
            vtable_method(layout, 0, 0x3C),
            p32(layout),
            name,
            1,
        ) as usize;

        // observed: `if (i < *(byte *)(state + 0x1c0))` -> bit 0 set.
        let bit = if (segment as u8) < segments { 1 } else { 0 };
        HbLytPane::at(pane).set_unk_cf((HbLytPane::at(pane).unk_cf() & 0xFE) | bit);
    }

    // observed: 0 or 1 segment -> state 0x15, otherwise 0x11.
    let want = if segments < 2 { 0x15 } else { 0x11 };
    let index = find_ui_state(player + 0x1F, want);
    let slot = (this as isize + 0x2F0 + (index as isize) * 4) as usize;
    let pane = platform::read_u32(slot) as usize;
    platform::call1(FN_80171400, p32(pane));
    HbLytPane::at(pane).set_unk_14(1);

    if (homebutton_home_button.unk_7c() as i32) < 100 {
        homebutton_home_button.set_unk_7c(0);
    }

    platform::call1(
        FN_80173A10,
        HomebuttonHomeButton::at(this).unk_2ac_by_4(player as usize),
    );
}

/// Draws the battery gauge quad with an alpha derived from `used / total`.
///
/// The body brackets the draw with `0x80175170`, calls the virtual `+0x28`
/// update on the primary layout owner and (when `*(owner + 0x20) == 0`) on the
/// four per-player owners, then computes
/// `alpha = used * 0xFF / total` and emits a `GXColor` through the GX
/// colour/alpha helpers.
///
/// # Original
/// - Ghidra: `FUN_801788c0` at `0x801788C0` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801788c0_FUN_801788c0.c`
///
/// # Arguments
/// * `this` - home-button menu object; `+0x454`/`+0x458` are the used/total
///   gauge values and `+0x461..+0x463` hold the RGB bytes when `+0x460 != 0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls five virtual `+0x28` updates, writes one GX colour and one GX
/// alpha-compare setup, and stores one word to the GX FIFO.
///
/// # Safety
/// `this` must be the live menu; the layout owners and the GX state must be
/// valid.
///
/// # Confidence
/// medium - the arithmetic and call order are exact; the GX helper identities
/// are inferred from their arguments (`// unknown:` exact GX entry points).
pub unsafe fn homebutton_home_button_draw(this: usize) {
    let this_homebutton_home_button = HomebuttonHomeButton::at(this);
    let homebutton_home_button = HomebuttonHomeButton::at(this);
    platform::call0(FN_80175170);

    let owner = homebutton_home_button.unk_238() as usize;
    platform::call2(
        vtable_method(owner, 0, 0x28),
        p32(owner),
        p32(this + 600),
    );

    if platform::read_u32(homebutton_home_button.unk_4() as usize + 0x20) == 0 {
        // observed: offsets 0x248, 0x244, 0x240, 0x23C (four players).
        for offset in [0x248usize, 0x244, 0x240, 0x23C] {
            let player_owner = HomebuttonHomeButton::at(this).unk_0_by_1(offset) as usize;
            platform::call2(
                vtable_method(player_owner, 0, 0x28),
                p32(player_owner),
                p32(this + 600),
            );
        }
    }

    // observed: `(used << 8) - used` then a signed `divw` by `total`, with no
    // guard; `divw` by zero gives -1 for a negative dividend, 0 otherwise.
    let used = homebutton_home_button.unk_454();
    let total = homebutton_home_button.unk_458();
    let scaled = used.wrapping_mul(0xFF) as i32;
    let alpha = scaled
        .checked_div(total as i32)
        .unwrap_or(if scaled < 0 { -1 } else { 0 }) as u32;

    platform::call0(FN_80175170);

    // observed: `CONCAT31(*(undefined3 *)(this + 0x461), (char)alpha)`.
    let color_word = if homebutton_home_button.unk_460() == 0 {
        alpha & 0xFF
    } else {
        ((this_homebutton_home_button.unk_460_u32() & 0x00FF_FFFF) << 8) | (alpha & 0xFF)
    };
    let mut color = crate::platform::GuestLocal::new( [0u32; 5]);
    color[0] = color_word;

    platform::call2(FN_801C8430, 1, color.as_ptr() as u32);
    platform::call3(FN_801C5570, 0x80, 0, 4);
    // observed: eight `stfs` (four `x, y` corners) of the floats at 0x802F5DA8
    // (`a`) and 0x802F5DE0 (`b`): (a, a), (a, b), (b, b), (b, a).
    let a = read_f32(DAT_802F5DA8);
    let b = read_f32(0x802F_5DE0);
    for value in [a, a, a, b, b, b, b, a] {
        platform::write_f32(GX_FIFO, value);
    }
}
