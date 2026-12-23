//! `dMiniGameCannon_c`: 27 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{MiniGameCannonThisArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DMiniGameCannon};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{MiniGamePane};
use crate::game::layouts::{MiniGameCannonRecord};
use crate::game::layouts::{MiniGameCannonPanel};
use crate::game::layouts::{MiniGameCannonRow1, MiniGameCannonRow4};


/// Constructs a `dMessageWindow_c` screen object in place.
///
/// Installs class vtable `0x807D8BE8` at `+0x60`, builds the layout at `+0x70`
/// and the NW4R interface at `+0x220`, clears the flags at `+0x2D8..+0x2E0`,
/// and replaces the interface vtable at `+0x208` with `0x807D8C38`.
///
/// # Original
/// `FUN_8061e610`, `0x8061E610`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061e610_FUN_8061e610.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes vtables, the NW4R interface fields, and four state bytes.
///
/// # Safety
/// `actor` must point to the full writable object.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dMessageWindow_c` table.
pub unsafe fn mini_game_cannon_construct(actor: usize) -> usize {
    let mini_game_cannon = DMiniGameCannon::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DMiniGameCannon::OFFSET_VPTR, crate::platform::rel(0x807D_8BE8));
    abi_call1!(0x800C_8950, actor + DMiniGameCannon::OFFSET_LAYOUT);
    platform::write_u32(mini_game_cannon.state_mgr_addr() as usize, crate::platform::rel(0x807D_8C68));
    UiStateMgr::at(actor + DMiniGameCannon::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DMiniGameCannon::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_8C98));
    UiStateMgr::at(actor + DMiniGameCannon::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_8CB0));
    UiStateMgr::at(actor + DMiniGameCannon::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DMiniGameCannon::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DMiniGameCannon::OFFSET_STATE_MGR + 0x18,
        actor + DMiniGameCannon::OFFSET_STATE_MGR + 0x4,
        actor + DMiniGameCannon::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_4EC0u32)
    );
    mini_game_cannon.set_unk_2d8(0);
    platform::write_u32(mini_game_cannon.state_mgr_addr() as usize, crate::platform::rel(0x807D_8C38));
    mini_game_cannon.set_unk_2d9(0);
    mini_game_cannon.set_unk_2da(0);
    mini_game_cannon.set_unk_2e0(0);
    actor
}

/// Reports whether any of the four cannon player slots is occupied.
///
/// # Original
/// - Ghidra: `FUN_8061ee50` at `0x8061EE50` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061ee50_FUN_8061ee50.c`
///
/// # Arguments
/// * `this` - select screen: slot words at `+0x2C4`, `+0x2C8`, `+0x2CC`, `+0x2D0`.
///
/// # Returns
/// `1` when any slot word is non-zero, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x2C4..0x2D4` must be readable.
///
/// # Confidence
/// high - four loads, four tests and the two return constants.
pub unsafe fn mini_game_cannon_is_win(this: usize) -> u32 {
    let mini_game_cannon = DMiniGameCannon::at(this);
    if mini_game_cannon.unk_2c4() != 0
        || mini_game_cannon.unk_2c8() != 0
        || mini_game_cannon.unk_2cc() != 0
        || mini_game_cannon.unk_2d0() != 0
    {
        1
    } else {
        0
    }
}

/// Copies each active player's pane transform into its cannon model.
///
/// For every active slot (`+0x2DB + i`) the body asks `0x8061EBD0` for the
/// player's pane index; unless that returns `0x12` it copies the panel's
/// `+0x90`/`+0xA0`/`+0x84`/`+0x98` floats into the model holder at
/// `+0x280 + 4*id` and mirrors the panel's `+0xB9` byte into both `+0xB8` panes.
///
/// # Original
/// - Ghidra: `FUN_8061ec00` at `0x8061EC00` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061ec00_FUN_8061ec00.c`
///
/// # Arguments
/// * `this` - select screen: active bytes `+0x2DB`, panel pointers `+0x248`,
///   model holders `+0x280`, extra panes `+0x290`/`+0x2A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five floats and two flag bytes per active player and calls
/// `0x8061EBD0`.
///
/// # Safety
/// The panel and holder pointers must be live NW4R pane objects.
///
/// # Confidence
/// medium - every offset is exact, but the panel/index/record roles are inferred
/// from the call shape; the third float is the `0x807C6D90` constant.
pub unsafe fn mini_game_cannon_set_player_pane_positions(this: usize) {
    // unknown: `0x8061EBD0` maps a source slot to a pane index (0x12 = none);
    // the panel records at +0x248 and the model holders at +0x280 are NW4R
    // panes whose element roles are inferred from the copied lanes.
    let mut source = 0usize;
    let mut slot = 0usize;
    while slot < 4 {
        if MiniGameCannonRow1::at(this + slot).unk_2db() != 0 {
            let id = platform::read_i32(0x8035_4E60 + slot * 4) as usize;
            let pane_index = abi_call2!(crate::platform::rel(0x8061_EBD0), this, source);
            if pane_index != 0x12 {
                let panel =
                    MiniGameCannonRow4::at(this + pane_index as usize * 4).unk_248() as usize;
                    let panel_view = MiniGameCannonPanel::at(panel);
                let holder = MiniGameCannonRow4::at(this + id * 4).unk_280() as usize;
                let holder_view = MiniGamePane::at(holder);
                source += 1;
                holder_view.set_unk_2c(LytPane::at(panel as usize).glb_mtx_03());
                holder_view.set_unk_30(LytPane::at(panel as usize).glb_mtx_13());
                holder_view.set_unk_34(platform::read_f32(crate::platform::rel(0x807C_6D90)));
                platform::write_u8(
                    MiniGameCannonRow4::at(this + id * 4).unk_2a4() as usize + 0xB8,
                    panel_view.unk_b9(),
                );
                holder_view.set_unk_44(LytPane::at(panel as usize).glb_mtx_00());
                holder_view.set_unk_48(LytPane::at(panel as usize).glb_mtx_11());
                platform::write_u8(
                    MiniGameCannonRow4::at(this + id * 4).unk_290() as usize + 0xB8,
                    panel_view.unk_b9(),
                );
            }
        }
        slot += 1;
    }
}

/// Shows the cannon player-select panes and resets the player rows.
///
/// Every pane pointer in the launch table gets bit 0 of its `+0xBB` flag byte
/// set for `+0x244`/`+0x2B8` and cleared for the other nine, the `+0x278` pane
/// gets byte `0xFF` at `+0xB8`, then the layout restarts on frame 11 and the
/// screen marks itself dirty.
///
/// # Original
/// - Ghidra: `FUN_8061ef20` at `0x8061EF20` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061ef20_FUN_8061ef20.c`
///
/// # Arguments
/// * `this` - select screen: pane pointers `+0x244`, `+0x270..+0x2BC`, layout
///   `+0x70`, dirty byte `+0x2E1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes twelve pane flag bytes, starts animation 11 and calls `0x800C9500`
/// and `0x800C92F0`.
///
/// # Safety
/// Every pane pointer must be a live NW4R pane.
///
/// # Confidence
/// high - all twelve pointers, the two set/clear cases and the frame id are
/// literal.
pub unsafe fn mini_game_cannon_initialize_state_title_open_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    let set = [0x244usize, 0x2B8];
    for offset in set {
        let pane = platform::read_u32(this + offset) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
    }
    let clear = [0x2B4usize, 0x270, 0x274, 0x27C, 0x2BC, 0x280, 0x284, 0x288, 0x28C];
    for offset in clear {
        let pane = platform::read_u32(this + offset) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }
    platform::write_u8(
        mini_game_cannon.unk_278() as usize + 0xB8,
        0xFF,
    );
    abi_call1!(0x800C_9500, this + DMiniGameCannon::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, this + DMiniGameCannon::OFFSET_LAYOUT, 0x0B, 0);
    mini_game_cannon.set_unk_2e1(1);
}

/// Posts the "waiting for players" message once the intro animation ends.
///
/// # Original
/// - Ghidra: `FUN_8061f030` at `0x8061F030` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f030_FUN_8061f030.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, message group `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610` and, when it reports "finished", posts `0x80824F40`
/// through virtual `+0x18`.
///
/// # Safety
/// `this + 0x70` must be a live layout and `+0x208` a live message group.
///
/// # Confidence
/// high - one query, one guard and one literal string.
pub unsafe fn mini_game_cannon_execute_state_title_open_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DMiniGameCannon::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DMiniGameCannon::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4F40));
    }
}

/// Clears the row-dirty byte and posts `0x80824FC0` after an animation ends.
///
/// # Original
/// - Ghidra: `FUN_8061f130` at `0x8061F130` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f130_FUN_8061f130.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, message group `+0x208`, byte `+0x2D9`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2D9` and posts one message.
///
/// # Safety
/// The layout and message group must be live.
///
/// # Confidence
/// high - the guard, the byte clear and the string are literal.
pub unsafe fn mini_game_cannon_execute_state_title_exit_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    if abi_call2!(0x800C_9610, this + DMiniGameCannon::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        mini_game_cannon.set_unk_2d9(0);
        vmethod1(this + DMiniGameCannon::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4FC0));
    }
}

/// Counts the active cannon players and refreshes their row flags.
///
/// # Original
/// - Ghidra: `FUN_8061f260` at `0x8061F260` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f260_FUN_8061f260.c`
///
/// # Arguments
/// * `this` - select screen: count `+0x2D4`, row flags `+0x2DB + i`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B4710` for each of the four slots and writes one flag byte each.
///
/// # Safety
/// `this + 0x2D4..0x2DF` must be writable.
///
/// # Confidence
/// high - one query per slot and two literal flag values.
pub unsafe fn mini_game_cannon_finalize_state_start_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    mini_game_cannon.set_unk_2d4(0);
    let mut slot = 0u32;
    while slot < 4 {
        if abi_call1!(0x800B_4710, slot) == 0 {
            DMiniGameCannon::at(this).set_unk_2db(slot as usize, 0);
        } else {
            DMiniGameCannon::at(this).set_unk_2db(slot as usize, 1);
            let count = mini_game_cannon.unk_2d4() + 1;
            mini_game_cannon.set_unk_2d4(count);
        }
        slot += 1;
    }
}

/// Selects the cannon message from the row state and occupancy count.
///
/// # Original
/// - Ghidra: `FUN_8061f500` at `0x8061F500` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f500_FUN_8061f500.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, word `+0x2C0`, message group `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9640` and then one of `0x80825040`, `0x80825080` or
/// `0x808250C0` through virtual `+0x18`.
///
/// # Safety
/// The layout and message group must be live.
///
/// # Confidence
/// high - the three strings and the two guards are literal.
pub unsafe fn mini_game_cannon_execute_state_open_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    if abi_call1!(0x800C_9640, this + DMiniGameCannon::OFFSET_LAYOUT) != 0 {
        return;
    }
    if mini_game_cannon.unk_2c0() == 0 {
        vmethod1(this + DMiniGameCannon::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5040));
    } else if mini_game_cannon_is_win(this) == 0 {
        vmethod1(this + DMiniGameCannon::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_50C0));
    } else {
        vmethod1(this + DMiniGameCannon::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5080));
    }
}

/// Applies the active-player row state to the cannon models.
///
/// # Original
/// - Ghidra: `FUN_8061f620` at `0x8061F620` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f620_FUN_8061f620.c`
///
/// # Arguments
/// * `this` - select screen: model panes `+0x280`, counters `+0x290`, rows
///   `+0x2DB`, layout `+0x70`, dirty byte `+0x2E1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8061EC00`, `0x8061ED70`, `0x800B4730` and `0x800C92F0`, and writes
/// each model pane's `+0xBB` flag plus `+0x2E1`.
///
/// # Safety
/// The model panes and layout must be live.
///
/// # Confidence
/// medium - the calls are literal but `0x800B4730`'s second argument (the object
/// id) and `0x800C92F0`'s frame id `id + 3` are inferred from the table shape.
pub unsafe fn mini_game_cannon_initialize_state_result_disp_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8061_EC00u32), || mini_game_cannon_set_player_pane_positions(this));
    abi_call1!(crate::platform::rel(0x8061_ED70), this);
    let mut slot = 0u32;
    while slot < 4 {
        let id = platform::read_i32(0x8035_4E60 + slot as usize * 4) as usize;
        if DMiniGameCannon::at(this).unk_2db(slot as usize) != 0 {
            abi_call2!(
                0x800B_4730,
                MiniGameCannonRow4::at(this + id * 4).unk_290(),
                id as u32
            );
            abi_call3!(0x800C_92F0, this + DMiniGameCannon::OFFSET_LAYOUT, id as u32 + 3, 0);
            let pane = MiniGameCannonRow4::at(this + id * 4).unk_280() as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
        } else {
            let pane = MiniGameCannonRow4::at(this + id * 4).unk_280() as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
        slot += 1;
    }
    mini_game_cannon.set_unk_2e1(1);
}

/// Posts the cannon completion message after the layout animation finishes.
///
/// # Original
/// - Ghidra: `FUN_8061f6f0` at `0x8061F6F0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f6f0_FUN_8061f6f0.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, message group `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9640` and posts `0x808250C0`.
///
/// # Safety
/// The layout and message group must be live.
///
/// # Confidence
/// high - one query, one guard and one literal string.
pub unsafe fn mini_game_cannon_execute_state_result_disp_anime_end_wait(this: usize) {
    if abi_call1!(0x800C_9640, this + DMiniGameCannon::OFFSET_LAYOUT) == 0 {
        vmethod1(this + DMiniGameCannon::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_50C0));
    }
}

/// Stops the cannon layout animation and clears the dirty byte.
///
/// # Original
/// - Ghidra: `FUN_8061f750` at `0x8061F750` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f750_FUN_8061f750.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, dirty byte `+0x2E1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500` and writes `+0x2E1 = 0`.
///
/// # Safety
/// `this + 0x70` must be a live layout.
///
/// # Confidence
/// high - one call and one store.
pub unsafe fn mini_game_cannon_finalize_state_result_disp_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    abi_call1!(0x800C_9500, this + DMiniGameCannon::OFFSET_LAYOUT);
    mini_game_cannon.set_unk_2e1(0);
}

/// Re-binds every occupied player's cannon row animation when the screen is live.
///
/// # Original
/// - Ghidra: `FUN_8061f790` at `0x8061F790` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f790_FUN_8061f790.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, rows `+0x2DB`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8061EE50` and `0x800C9380` once per occupied row.
///
/// # Safety
/// The layout must be live.
///
/// # Confidence
/// high - the loop bound, the row test and the `id + 7` frame are literal.
pub unsafe fn mini_game_cannon_initialize_state_result_now_disp(this: usize) {
    if mini_game_cannon_is_win(this) == 0 {
        return;
    }
    let mut slot = 0u32;
    while slot < 4 {
        if MiniGameCannonThisArray::at(this).unk_2db(slot as usize) != 0 {
            let id = platform::read_i32(0x8035_4E60 + slot as usize * 4);
            abi_call2!(0x800C_9380, this + DMiniGameCannon::OFFSET_LAYOUT, id as u32 + 7);
        }
        slot += 1;
    }
}

/// Stops the cannon row animation when at least one player is present.
///
/// # Original
/// - Ghidra: `FUN_8061f840` at `0x8061F840` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f840_FUN_8061f840.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8061EE50` and, when it is non-zero, `0x800C9500`.
///
/// # Safety
/// The layout must be live.
///
/// # Confidence
/// high - two calls and one guard.
pub unsafe fn mini_game_cannon_finalize_state_result_now_disp(this: usize) {
    if mini_game_cannon_is_win(this) != 0 {
        abi_call1!(0x800C_9500, this + DMiniGameCannon::OFFSET_LAYOUT);
    }
}

/// Starts cannon animation 14 and marks the screen dirty.
///
/// # Original
/// - Ghidra: `FUN_8061f880` at `0x8061F880` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f880_FUN_8061f880.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, dirty byte `+0x2E1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(layout, 14, 0)` and writes `+0x2E1 = 1`.
///
/// # Safety
/// `this + 0x70` must be a live layout.
///
/// # Confidence
/// high - one call and one store, both literal.
pub unsafe fn mini_game_cannon_initialize_state_exit_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    abi_call3!(0x800C_92F0, this + DMiniGameCannon::OFFSET_LAYOUT, 0x0E, 0);
    mini_game_cannon.set_unk_2e1(1);
}

/// Refreshes the player poses and posts the row message when an animation ends.
///
/// # Original
/// - Ghidra: `FUN_8061f8c0` at `0x8061F8C0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f8c0_FUN_8061f8c0.c`
///
/// # Arguments
/// * `this` - select screen: layout `+0x70`, message group `+0x208`, byte `+0x2D9`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8061EC00`, `0x800C9610`, writes `+0x2D9` and posts `0x80824FC0`.
///
/// # Safety
/// The panes, layout and message group must be live.
///
/// # Confidence
/// high - the call order, guard, byte clear and string are literal.
pub unsafe fn mini_game_cannon_execute_state_exit_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8061_EC00u32), || mini_game_cannon_set_player_pane_positions(this));
    if abi_call2!(0x800C_9610, this + DMiniGameCannon::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        mini_game_cannon.set_unk_2d9(0);
        vmethod1(this + DMiniGameCannon::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4FC0));
    }
}

/// Reads one entry of the `0x10`-stride table at `0x807C6D50`.
///
/// The row is `(*(i32*)(this+0x2D4) - 1)` and the column is `index`, so the
/// returned word is `table[(row)*4 + index]` of that row.
///
/// # Original
/// - Ghidra: `FUN_8061ebd0` at `0x8061EBD0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061ebd0_FUN_8061ebd0.c`
///
/// # Arguments
/// * `this` - object holding the row selector at `+0x2D4`.
/// * `index` - column index inside the selected row.
///
/// # Returns
/// The 32-bit table word.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` and `0x807C6D50` must be readable.
///
/// # Confidence
/// high - one `lwz`, two shifts and one `lwzx` in the shipped words.
pub unsafe fn mini_game_cannon_get_pos_pane_idx(this: usize, index: i32) -> u32 {
    let mini_game_cannon = DMiniGameCannon::at(this);
    let row = (mini_game_cannon.unk_2d4() as i32) - 1;
    // observed: `rlwinm r0,r0,4,0,27` and `rlwinm r3,r4,2,0,29` mask both terms.
    let row_bytes = (row as u32).wrapping_mul(0x10) & 0x0FFF_FFF0;
    let column_bytes = (index as u32).wrapping_mul(4) & 0x3FFF_FFFC;
    platform::read_u32(crate::platform::rel(0x807C_6D50) + row_bytes as usize + column_bytes as usize)
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8061e710` at `0x8061E710` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e710_FUN_8061e710.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_object_when_flagged_8061e710(this: usize, count: u32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Starts the `+0x70` animation with id `13` and latches `+0x2E1`.
///
/// # Original
/// - Ghidra: `FUN_8061f0f0` at `0x8061F0F0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061f0f0_FUN_8061f0f0.c`
///
/// # Arguments
/// * `this` - object with the `+0x70` pane.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(this + 0x70, 13, 0)` and sets byte `+0x2E1 = 1`.
///
/// # Safety
/// The pane must be live.
///
/// # Confidence
/// high - the `+0x70` add, the `13`/`0` literals and the byte store are
/// literal.
pub unsafe fn mini_game_cannon_initialize_state_title_exit_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    abi_call3!(0x800C_92F0, this + DMiniGameCannon::OFFSET_LAYOUT, 13, 0);
    mini_game_cannon.set_unk_2e1(1);
}

/// Loads the cannon minigame layout and caches its node handles.
///
/// # Original
/// - Ghidra: `FUN_8061e980` at `0x8061E980` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e980_FUN_8061e980.c`
///
/// # Arguments
/// * `this` - layout owner with the `+0x70` archive and `+0x78` vtable.
///
/// # Returns
/// `1` when the archive loaded, otherwise `0`.
///
/// # Side effects
/// Runs the `0x800C8CB0`..`0x800C8DD0` layout calls and stores the
/// `+0x244`/`+0x248`/`+0x290`/`+0x2A4`/`+0x2BC` handles.
///
/// # Safety
/// The `0x807D8BAC` archive names and the `+0x70` context must be valid.
///
/// # Confidence
/// high - the archive name, the `0x12D`/`7` sound pair and the handle
/// destinations are literal.
pub unsafe fn mini_game_cannon_create_layout(this: usize) -> u32 {
    let mini_game_cannon = DMiniGameCannon::at(this);
    if abi_call3!(0x800C_8CB0, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_8BACu32), 0) == 0 {
        return 0;
    }
    let vtable = mini_game_cannon.layout().sub_vtable() as usize;
    let function = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(function, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_8BD0u32), 0);
    abi_call3!(0x800C_8FB0, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_88C4u32), 9);
    abi_call4!(0x800C_90F0, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_8940u32), crate::platform::rel(0x807C_6CF8u32), 0xF);
    abi_call5!(
        0x800C_8F20,
        mini_game_cannon.layout().addr,
        crate::platform::rel(0x807D_89C8u32),
        crate::platform::rel(0x807C_6D38u32),
        300,
        6
    );
    mini_game_cannon.set_unk_244(abi_call1!(0x8000_7220, mini_game_cannon.layout().addr));
    abi_call4!(0x800C_8D60, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_8AB0u32), (this + 0x248) as u32, 0x12);
    abi_call4!(0x800C_8EB0, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_8B34u32), (this + 0x290) as u32, 5);
    let sound = call0_ret(0x800C_DC60);
    abi_call5!(
        0x800C_9A60,
        mini_game_cannon.unk_2a0(),
        sound,
        0x12D,
        7,
        0
    );
    abi_call4!(0x800C_8E40, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_8B80u32), (this + 0x2A4) as u32, 6);
    abi_call4!(0x800C_8DD0, mini_game_cannon.layout().addr, crate::platform::rel(0x807D_8BA8u32), (this + 0x2BC) as u32, 1);
    1
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_8061d870`] at a second registration site.
///
/// # Original
/// - Ghidra: `FUN_8061e750` at `0x8061E750` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e750_FUN_8061e750.c`
///
/// # Arguments
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Confidence
/// high - the raw words are the `destroy_member_then_free_when_flagged_8061d870` body with the compiler's
/// redundant second null test folded away; the behaviour is identical.
pub unsafe fn destroy_member_then_free_when_flagged_8061e750(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_8061d870`] at a third registration site.
///
/// # Original
/// - Ghidra: `FUN_8061e7b0` at `0x8061E7B0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e7b0_FUN_8061e7b0.c`
///
/// # Arguments
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Confidence
/// high - the export body matches `0x8061D870` statement for statement.
pub unsafe fn destroy_member_then_free_when_flagged_8061e7b0(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Formats and draws the five row counters of the select-contents screen.
///
/// # Original
/// - Ghidra: `FUN_8061ed70` at `0x8061ED70` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8061ed70_FUN_8061ed70.c`
///
/// # Arguments
/// * `this` - select-contents screen: active-row bytes at `+0x2DB`, row
///   records indexed through `0x80354E60[i]*4`, count at `+0x2C4`, pane at
///   `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the five rows with a non-zero `+0x2DB` byte, counts the decimal
/// digits of the `+0x2C4` count, formats it with `0x800CDDB0` into a 16-byte
/// stack buffer (max width `0x10`) and draws it through `0x800C9A60` with the
/// `0x800CDC60` token, message `300`, style `4` and flag `1`.
///
/// # Safety
/// `this`, all five row records and every `+0x290` pane must be live.
///
/// # Confidence
/// high - the five-iteration loop, the `+0x2DB` gate, the `0x80354E60` index
/// table, the signed `/10` digit loop and both callees' arguments are literal;
/// `_savegpr`/`_restgpr` thunks are omitted. The screen class is
/// `// inferred:` from [`mini_game_cannon_initialize_state_result_disp_anime_end_wait`].
pub unsafe fn mini_game_cannon_set_all_text(this: usize) {
    let token = call0_ret(0x800C_DC60);
    for index in 0..5usize {
        if MiniGameCannonRow1::at(this + index).unk_2db() == 0 {
            continue;
        }
        let record_index = platform::read_u32(0x8035_4E60 + index * 4) as usize;
        let record = this + record_index * 4;
        let record_view = MiniGameCannonRecord::at(record);
        let value = record_view.unk_2c4();
        let pane = record_view.unk_290();

        // observed: the export counts digits with a signed divide-by-ten loop.
        let mut digits = 1u32;
        let mut rest = value;
        while rest >= 10 {
            rest /= 10;
            digits += 1;
        }

        let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x10]);
        abi_call5!(0x800C_DDB0, value as u32, buffer.as_mut_ptr(), 0x10, digits, 0);
        abi_call6!(0x800C_9A60, pane, token, 300, 4, 1, buffer.as_ptr());
    }
}

/// Resets the winner panes of the results screen and re-arms the spin.
///
/// Starts the `+0x70` animation, shows `+0x244`, then branches on the
/// `+0x2C0` sheet pointer: when it is null the `+0x270` pane is shown and
/// `+0x274`/`+0x27C`/`+0x280`/`+0x284`/`+0x288`/`+0x28C` are hidden
/// (`+0x27C` excluded from the hide on this arm). When it is non-null, `+0x270`
/// is hidden and either the "any player present" arm
/// ([`mini_game_cannon_is_win`] == 0: hide `+0x274`, show `+0x27C`, hide the rest) or the
/// multi-player arm (show `+0x280..+0x28C`, play animation frames 3..6, show
/// `+0x274`, hide `+0x27C`) runs. Finally frame 0 is set, and `+0x2E1 = 1`.
///
/// # Original
/// - Ghidra: `FUN_8061f2f0` at `0x8061_F2F0` (516 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8061f2f0_FUN_8061f2f0.c`
/// - Raw words: `bl 0x800C9500` on `r3+0x70`; the `lwz r0,0x2C0(r30)` /
///   `cmpi` / `bc 4,2` gate; `bl 0x8061EE50`; the `addi r4,r31,3` frame loop
///   calling `0x800C93D0`; closing `bl 0x800C92F0` with `(0,0)`; and
///   `stb 1,0x2E1(r30)`.
///
/// # Arguments
/// * `this` - results screen; animation at `+0x70`, sheet pointer `+0x2C0`,
///   panes `+0x244..+0x28C`, flag `+0x2E1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts/stops the NW4R animation, shows/hides up to eight panes and sets the
/// `+0x2E1` ready flag.
///
/// # Safety
/// `this`, the animation object and all pane pointers seen on the taken arm
/// must be valid.
///
/// # Confidence
/// high - every offset, both `mini_game_cannon_is_win` arms, the four frame ids (`3..6`)
/// and the final flag store are literal; the pane bit helpers are the same
/// `& 0xFE`/`| 1` shape used by the neighbouring row builders.
pub unsafe fn mini_game_cannon_initialize_state_open_anime_end_wait(this: usize) {
    let mini_game_cannon = DMiniGameCannon::at(this);
    abi_call1!(0x800C_9500, this + DMiniGameCannon::OFFSET_LAYOUT);

    let pane = mini_game_cannon.unk_244() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);

    if mini_game_cannon.unk_2c0() == 0 {
        let pane = mini_game_cannon.unk_270() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
        for slot in [0x274usize, 0x27C, 0x280, 0x284, 0x288, 0x28C] {
            let pane = platform::read_u32(this + slot) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
    } else {
        let pane = mini_game_cannon.unk_270() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);

        if mini_game_cannon_is_win(this) == 0 {
            for (slot, visible) in [
                (0x274usize, false),
                (0x27C, true),
                (0x280, false),
                (0x284, false),
                (0x288, false),
                (0x28C, false),
            ] {
                let pane = platform::read_u32(this + slot) as usize;
                let flags = LytPane::at(pane as usize).flags_bb() & 0xFE;
                LytPane::at(pane as usize).set_flags_bb(if visible { flags | 1 } else { flags });
            }
        } else {
            for slot in [0x280usize, 0x284, 0x288, 0x28C] {
                let pane = platform::read_u32(this + slot) as usize;
                LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
            }
            let mut frame = 0u32;
            while frame < 4 {
                abi_call3!(0x800C_93D0, this + DMiniGameCannon::OFFSET_LAYOUT, frame + 3, 0);
                frame += 1;
            }
            let pane = mini_game_cannon.unk_274() as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
            let pane = mini_game_cannon.unk_27c() as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
    }

    abi_call3!(0x800C_92F0, this + DMiniGameCannon::OFFSET_LAYOUT, 0, 0);
    mini_game_cannon.set_unk_2e1(1);
}


/// Registers the ten `dMiniGameCannon_c` state descriptors.
///
/// The states are `TitleOpenWait`, `TitleOpenAnimeEndWait`, `TitleDisp`,
/// `TitleExitAnimeEndWait`, `StartWait`, `OpenAnimeEndWait`, `NowDisp`,
/// `ResultDispAnimeEndWait`, `ResultNowDisp` and `ExitAnimeEndWait`. All use
/// the shared state vtable `0x807D9070` and the destructor [`destroy_mini_game_cannon_state_806202b0`].
///
/// # Original
/// `FUN_8061fb10`, `0x8061FB10`, 1,952 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061fb10_FUN_8061fb10.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds ten 0x30-byte descriptors from `0x80824EC0` through `0x80825100`
/// (stride 0x40) and pushes each registry node at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit.
pub unsafe fn register_mini_game_cannon_states_8061fb10() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_4EC0),
        crate::platform::rel(0x807D_8EB0), // dMiniGameCannon_c::StateID_TitleOpenWait
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8D48),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_4EB0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4F00),
        crate::platform::rel(0x807D_8EDC), // dMiniGameCannon_c::StateID_TitleOpenAnimeEndWait
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8D6C),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_4EF0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4F40),
        crate::platform::rel(0x807D_8F10), // dMiniGameCannon_c::StateID_TitleDisp
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8D90),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_4F30),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4F80),
        crate::platform::rel(0x807D_8F38), // dMiniGameCannon_c::StateID_TitleExitAnimeEndWait
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8DB4),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_4F70),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4FC0),
        crate::platform::rel(0x807D_8F6C), // dMiniGameCannon_c::StateID_StartWait
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8DD8),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_4FB0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5000),
        crate::platform::rel(0x807D_8F94), // dMiniGameCannon_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8DFC),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_4FF0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5040),
        crate::platform::rel(0x807D_8FC0), // dMiniGameCannon_c::StateID_NowDisp
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8E20),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_5030),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5080),
        crate::platform::rel(0x807D_8FE4), // dMiniGameCannon_c::StateID_ResultDispAnimeEndWait
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8E44),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_5070),
    );
    register_state_desc(
        crate::platform::rel(0x8082_50C0),
        crate::platform::rel(0x807D_9018), // dMiniGameCannon_c::StateID_ResultNowDisp
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8E68),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_50B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5100),
        crate::platform::rel(0x807D_9044), // dMiniGameCannon_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_9070),
        crate::platform::rel(0x807D_8E8C),
        crate::platform::rel(0x8062_02B0),
        crate::platform::rel(0x8082_50F0),
    );
}

/// Destroys one registered `dMiniGameCannon_c` state object.
///
/// # Original
/// `FUN_806202b0`, `0x806202B0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806202b0_FUN_806202b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_mini_game_cannon_state_806202b0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8061fab0` at `0x8061FAB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061fab0_FUN_8061fab0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8061fab0` at `0x8061FAB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061fab0_FUN_8061fab0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_8061fab0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8061fae0` at `0x8061FAE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061fae0_FUN_8061fae0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8061fae0` at `0x8061FAE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061fae0_FUN_8061fae0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_8061fae0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
