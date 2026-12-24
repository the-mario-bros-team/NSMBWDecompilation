//! `dContinue_c`: 29 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ContinueContextArray, ContinueRelArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DContinue};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{ContinueCard};
use crate::game::layouts::{UirContinueSlot};
use crate::game::layouts::{UirContinueNode};
use crate::game::layouts::{ContinueRow1, ContinueRow4};


/// Constructs the screen whose interface context is `0x808232C0` in place.
///
/// Runs the actor base constructor, installs class vtable `0x807D30F0`, builds
/// the layout at `+0x70`, the interface group at `+0x208..+0x21C`, and the NW4R
/// interface wrapper at `+0x220`. The context `0x808232C0` is the first
/// `dContinue_c` state descriptor, so the class is adjacent to that family but
/// its own name is `// unknown:`.
///
/// # Original
/// `FUN_80609F90`, `0x80609F90`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80609f90_FUN_80609f90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`,
/// `+0x70`, `+0x208..+0x220`, `+0x2D4` and the derived vtable at `+0x208`.
///
/// # Safety
/// `actor` must point to at least `0x2D5` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// unknown:` and only the
/// shared descriptor context is inferred.
pub unsafe fn continue_construct(actor: usize) -> usize {
    let continue_screen = DContinue::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DContinue::OFFSET_VPTR, crate::platform::rel(0x807D_30F0));
    abi_call1!(0x800C_8950, actor + DContinue::OFFSET_LAYOUT);
    platform::write_u32(continue_screen.state_mgr_addr() as usize, crate::platform::rel(0x807D_3170));
    UiStateMgr::at(actor + DContinue::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DContinue::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_31A0));
    UiStateMgr::at(actor + DContinue::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_31B8));
    UiStateMgr::at(actor + DContinue::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DContinue::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DContinue::OFFSET_STATE_MGR + 0x18,
        actor + DContinue::OFFSET_STATE_MGR + 0x4,
        actor + DContinue::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_32C0u32)
    );
    continue_screen.set_unk_2d4(0);
    platform::write_u32(continue_screen.state_mgr_addr() as usize, crate::platform::rel(0x807D_3140));
    actor
}

// ---------------------------------------------------------------------------
// Wave 86, group 2: the `dContinue_c` member bodies (0x8060A350..0x8060B440)
//
// Wave 14 recorded the state table (`0x8060B680`) and the registered destructor
// (`0x8060BEE0`) of `dContinue_c`; this pass adds the bodies those descriptors
// dispatch: the `continue.arc` layout loader, the four per-player availability
// records, the counter and coin-count fields, and the state gates that forward
// to the `+0x208` interface. The layout object is at `+0x70`, its two inner
// panes at `+0x248`, the per-player pane handles at `+0x24C`, the four counts
// at `+0x2A8`, the second counts at `+0x2B8`, the "can continue" flags at
// `+0x2D8`, the cursor at `+0x2CC`, the timer at `+0x2D0` and the "has save"
// flag at `+0x2E0`. Start with [`continue_create_layout`] (the layout) and
// [`continue_execute_state_end_wait`] (the per-frame timer).
// ---------------------------------------------------------------------------

/// Loads the `continue.arc` layout and binds the continue-screen panes.
///
/// # Original
/// - Ghidra: `FUN_8060a350` at `0x8060A350` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a350_FUN_8060a350.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen; layout object at `+0x70`.
///
/// # Returns
/// `true` when the archive and `continue_05.brlyt` load succeeded.
///
/// # Side effects
/// Mounts `continue.arc`, binds `continue_05_inWindow` as a seven-pane
/// animation, the `A00_window` animation, caches the animation id at `+0x244`,
/// and binds `T_conTitle_00` (6 x 8), `P_bg_PContinue` (`+0x248`),
/// `N_4P_Pos_00` (`+0x24C`, 14 handles) and `T_conTime_00` (`+0x284`, 8
/// handles).
///
/// # Safety
/// `screen` must be live and its layout object writable.
///
/// # Confidence
/// high - all eight calls, their counts and every offset are literal.
pub unsafe fn continue_create_layout(screen: usize) -> bool {
    let continue_screen = DContinue::at(screen);
    // observed: 0x800C8CB0 mounts "continue_continue.arc" (0x807D30B0).
    let loaded = abi_call3!(0x800C_8CB0, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_30B0u32), 0);
    if loaded != 0 {
        // observed: the layout vtable is at +0x78 while `this` is +0x70.
        let function = ptr_at(ptr_at(screen + DContinue::OFFSET_LAYOUT + 0x8) + 0x14);
        abi_call3!(function, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_30C8u32), 0); // "continue_05.brlyt"

        // observed: "continue_05_inWindow.brlan", seven panes.
        abi_call3!(0x800C_8FB0, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_2DE0u32), 7);
        // observed: "A00_window" pane animation, seven panes.
        abi_call4!(0x800C_90F0, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_2E48u32), crate::platform::rel(0x807C_6840u32), 7);

        let animation = abi_call1!(0x8000_7220, screen + DContinue::OFFSET_LAYOUT);
        continue_screen.set_unk_244(animation);

        // observed: "T_conTitle_00", 6 columns by 8 rows.
        abi_call5!(0x800C_8F20, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_2ED8u32), crate::platform::rel(0x807C_6860u32), 6, 8);
        // observed: "P_bg_PContinue" picture pane at +0x248.
        abi_call4!(0x800C_8E40, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_2F08u32), screen + 0x248, 1);
        // observed: fourteen "N_4P_Pos_00" handles starting at +0x24C.
        abi_call4!(0x800C_8D60, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_2FC8u32), screen + 0x24C, 0xE);
        // observed: eight "T_conTime_00" handles starting at +0x284.
        abi_call4!(0x800C_8EB0, screen + DContinue::OFFSET_LAYOUT, crate::platform::rel(0x807D_3090u32), screen + 0x284, 8);
    }
    loaded != 0
}

/// Reads one word of the per-player count table.
///
/// # Original
/// - Ghidra: `FUN_8060a5a0` at `0x8060A5A0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a5a0_FUN_8060a5a0.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen; player count at `+0x2A4`.
/// * `slot` - word inside the selected `0x10`-byte record.
///
/// # Returns
/// The word at `0x807C6880 + (count - 1) * 0x10 + slot * 4`.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// `screen` must be live and `+0x2A4` non-zero.
///
/// # Confidence
/// medium - the arithmetic is literal; the table's role as the per-player
/// layout record is `// inferred:` from its use in [`continue_execute_state_continue_count_up`].
pub unsafe fn continue_get_pane_idx(screen: usize, slot: usize) -> u32 {
    let continue_screen = DContinue::at(screen);
    // observed: `-0x7F839780` is the 32-bit address 0x807C6880. The PowerPC
    // arithmetic wraps at 32 bits, so the index is applied with wrapping ops.
    let address = crate::platform::rel(0x807C_6880u32)
        .wrapping_add((((continue_screen.unk_2a4() as i32) - 1) as u32).wrapping_mul(0x10))
        .wrapping_add((slot as u32).wrapping_mul(4));
    platform::read_u32(address as usize)
}

/// Binds the four count panes' animations from the player-count table.
///
/// # Original
/// - Ghidra: `FUN_8060a720` at `0x8060A720` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a720_FUN_8060a720.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each active player `i` (`+0x2D8 + i`) it binds the animation
/// `*(+0x284 + table[0x807C68D8][i] * 4)` to the `+0x2A8 + i*4` handler.
///
/// # Safety
/// `screen` must be live and the player pane handles bound.
///
/// # Confidence
/// medium - the loop is literal; the `+0x2A8` slots are `// inferred:` as the
/// animation handlers that [`continue_execute_state_rest_count_up`] advances.
pub unsafe fn continue_set_continue(screen: usize) {
    for index in 0..4 {
        if ContinueRow1::at(screen + index).unk_2d8() != 0 {
            let pane = ContinueRelArray::at(crate::platform::rel(0x807C_68D8)).unk_0(index as usize) as usize;
            abi_call3!(
                0x800B_3BE0,
                screen + 0x2A8 + index * 4,
                ContinueRow4::at(screen + pane * 4).unk_284(),
                1
            );
        }
    }
}

/// Binds the four coin-count panes' animations.
///
/// # Original
/// - Ghidra: `FUN_8060a7b0` at `0x8060A7B0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a7b0_FUN_8060a7b0.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`continue_set_continue`] but for the `+0x2B8` handlers and the
/// `0x807C68E8` pane table.
///
/// # Safety
/// `screen` must be live and the coin pane handles bound.
///
/// # Confidence
/// medium - identical to [`continue_set_continue`] except for the offsets and table.
pub unsafe fn continue_set_rest(screen: usize) {
    for index in 0..4 {
        if ContinueRow1::at(screen + index).unk_2d8() != 0 {
            let pane = ContinueRelArray::at(crate::platform::rel(0x807C_68E8)).unk_0(index as usize) as usize;
            abi_call3!(
                0x800B_3BE0,
                screen + 0x2B8 + index * 4,
                ContinueRow4::at(screen + pane * 4).unk_284(),
                1
            );
        }
    }
}

/// Recomputes which of the four players may continue.
///
/// # Original
/// - Ghidra: `FUN_8060a840` at `0x8060A840` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a840_FUN_8060a840.c`
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`). The prologue `bl` returns no
///   value; `mr r24,r3` right after it is the screen, so `r3` is the incoming
///   argument rather than a getter result.
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x2A4`, then for each of the four players looks up the coin count
/// through the main.dol tables `0x80354E60`/`0x80354E90` into `+0x2B8 + i*4`,
/// sets the pane's `+0xBB` bit 0 and the `+0x2D8 + i` flag, and counts the
/// enabled players in `+0x2A4`.
///
/// # Safety
/// The screen must be live; the main.dol tables must be readable.
///
/// # Confidence
/// medium - every load and store is literal; the meaning of the two main.dol
/// tables is `// inferred:` from the matching reset in [`continue_finalize_state_rest_count_up`].
pub unsafe fn continue_set_player_info(screen: usize) {
    let continue_screen = DContinue::at(screen);
    continue_screen.set_unk_2a4(0);
    for index in 0..4 {
        let player = abi_call1!(0x8006_0110, ContinueRelArray::at(crate::platform::rel(0x807C_6820)).unk_0(index as usize));
        let slot = platform::read_u32(0x8035_4E60 + player as usize * 4) as usize;
        let coins = platform::read_u32(0x8035_4E90 + slot * 4);
        ContinueRow4::at(screen + index * 4).set_unk_2b8(coins);

        let present = abi_call1!(0x800B_4710, player);
        let pane_index = ContinueRelArray::at(crate::platform::rel(0x807C_68F8)).unk_0(index as usize) as usize;
        let pane = ptr_at(screen + pane_index * 4 + 0x24C);
        if present == 0 || coins as i32 > 0 {
            let flags = LytPane::at(pane as usize).flags_bb();
            LytPane::at(pane as usize).set_flags_bb(flags & 0xFE);
            ContinueRow1::at(screen + index).set_unk_2d8(0);
        } else {
            let flags = LytPane::at(pane as usize).flags_bb();
            LytPane::at(pane as usize).set_flags_bb((flags & 0xFE) | 1);
            ContinueRow1::at(screen + index).set_unk_2d8(1);
            let count = continue_screen.unk_2a4() as i32;
            continue_screen.set_unk_2a4((count + 1) as u32);
        }
    }
}

/// Applies the "all players ready" transition of the continue screen.
///
/// # Original
/// - Ghidra: `FUN_8060aae0` at `0x8060AAE0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060aae0_FUN_8060aae0.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen; pending flag at `+0x2D6`.
///
/// # Returns
/// Nothing; returns immediately when the pending flag is clear.
///
/// # Side effects
/// Clears `+0x2D6`/`+0x2D7`, re-runs [`continue_set_player_info`], sets the `+0x248` pane's
/// `+0xBB` bit 0 from `+0x2E0` and dispatches either `0x80823300` or
/// `0x80823340` through the `+0x208` interface.
///
/// # Safety
/// `screen` must be live and the `+0x248` pane bound.
///
/// # Confidence
/// high - both branches and the interface dispatch are literal.
pub unsafe fn continue_execute_state_start_wait(screen: usize) {
    let continue_screen = DContinue::at(screen);
    if continue_screen.unk_2d6() == 0 {
        return;
    }
    continue_screen.set_unk_2d6(0);
    continue_screen.set_unk_2d7(0);
    crate::platform::in_frame(crate::platform::rel(0x8060_A840u32), || continue_set_player_info(screen));

    let pane = ptr_at(screen + 0x248);
    let flags = LytPane::at(pane as usize).flags_bb();
    if continue_screen.unk_2e0() == 0 {
        LytPane::at(pane as usize).set_flags_bb((flags & 0xFE) | 1);
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3300));
    } else {
        LytPane::at(pane as usize).set_flags_bb(flags & 0xFE);
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3340));
    }
}

/// Advances the continue screen once its window animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8060abc0` at `0x8060ABC0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060abc0_FUN_8060abc0.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(+0x70, -1)` reports the last frame, dispatches the
/// `0x80823340` descriptor through `+0x208`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the single gate and call are literal.
pub unsafe fn continue_execute_state_black_in_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DContinue::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3340));
    }
}

/// Replays the count panes and restarts the window animation.
///
/// # Original
/// - Ghidra: `FUN_8060ac30` at `0x8060AC30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ac30_FUN_8060ac30.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds both count-pane sets, restarts animation `0` and plays sound cue
/// `0x7F`.
///
/// # Safety
/// `screen` must be live and the sound manager at `0x8042A488` valid.
///
/// # Confidence
/// medium - the calls are literal; the first call's argument is dropped by the
/// export and `// inferred:` to be `screen`, which is still in `r3`.
pub unsafe fn continue_initialize_state_open_anime_end_wait(screen: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8060_A720u32), || continue_set_continue(screen));
    crate::platform::in_frame(crate::platform::rel(0x8060_A7B0u32), || continue_set_rest(screen));
    abi_call3!(0x800C_92F0, screen + DContinue::OFFSET_LAYOUT, 0, 0);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7F, 1);
}

/// Advances the continue screen after the "add player" animation.
///
/// # Original
/// - Ghidra: `FUN_8060ac90` at `0x8060AC90` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ac90_FUN_8060ac90.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches the `0x80823380` descriptor when the animation ends.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - identical shape to [`continue_execute_state_black_in_anime_end_wait`] with a different descriptor.
pub unsafe fn continue_execute_state_open_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DContinue::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3380));
    }
}

/// Increments the four player coin counters by one digit.
///
/// # Original
/// - Ghidra: `FUN_8060ad60` at `0x8060AD60` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ad60_FUN_8060ad60.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it is the screen, so `r3` is the incoming
///   argument rather than a getter result.
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each active player clamps `+0x2A8 + i*4` at 99, counts its decimal
/// digits and calls `0x8060A950(screen, i, digits)`, then rebinds the count
/// panes and plays cue `0xA5`.
///
/// # Safety
/// The screen must be live and the sound manager at `0x8042A488` valid.
///
/// # Confidence
/// high - the clamp, the digit loop and the cue are literal; `0x8060A950` is
/// called by address because its own body is deferred (see the coverage doc).
pub unsafe fn continue_execute_state_continue_count_up(screen: usize) {
    for index in 0..4 {
        if ContinueRow1::at(screen + index).unk_2d8() != 0 {
            let slot = screen + index * 4 + 0x2A8;
            let slot_fields = UirContinueSlot::at(slot);
            let mut value = slot_fields.unk_0() + 1;
            slot_fields.set_unk_0(value);
            if value > 99 {
                value = 99;
                slot_fields.set_unk_0(99);
            }
            let mut digits = 1u32;
            while value > 9 {
                digits += 1;
                value /= 10;
            }
            abi_call3!(crate::platform::rel(0x8060_A950), screen, index, digits);
        }
    }
    crate::platform::in_frame(crate::platform::rel(0x8060_A720u32), || continue_set_continue(screen));
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0xA5, 1);
    abi_call3!(0x800C_92F0, screen + DContinue::OFFSET_LAYOUT, 1, 0);
}

/// Advances the "count up" animation of the continue screen.
///
/// # Original
/// - Ghidra: `FUN_8060ae40` at `0x8060AE40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ae40_FUN_8060ae40.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches the `0x80823400` descriptor when the animation ends.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the gate and dispatch are literal.
pub unsafe fn continue_execute_state_continue_count_up_8060ae40(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DContinue::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3400));
    }
}

/// Advances one step of the coin-count count-up animation.
///
/// # Original
/// - Ghidra: `FUN_8060af20` at `0x8060AF20` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060af20_FUN_8060af20.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen; progress at `+0x2C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While `+0x2C8 < 5` and animation `2` has ended, plays cue `0xA4`, bumps each
/// enabled player's `+0x2B8`/`+0x2BC`/`+0x2C0`/`+0x2C4` count, rebinds the
/// coin panes and advances `+0x2C8`; at the fifth step it dispatches
/// `0x80823480`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the five-step gate and the four guarded increments are literal.
pub unsafe fn continue_execute_state_rest_count_up(screen: usize) {
    let continue_screen = DContinue::at(screen);
    if abi_call2!(0x800C_9610, screen + DContinue::OFFSET_LAYOUT, 2) != 0 {
        return;
    }
    if (continue_screen.unk_2c8() as i32) < 5 {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0xA4, 1);
        if continue_screen.unk_2d8() != 0 {
            let value = continue_screen.unk_2b8() as i32;
            continue_screen.set_unk_2b8((value + 1) as u32);
        }
        if continue_screen.unk_2d9() != 0 {
            let value = continue_screen.unk_2bc() as i32;
            continue_screen.set_unk_2bc((value + 1) as u32);
        }
        if continue_screen.unk_2da() != 0 {
            let value = continue_screen.unk_2c0() as i32;
            continue_screen.set_unk_2c0((value + 1) as u32);
        }
        if continue_screen.unk_2db() != 0 {
            let value = continue_screen.unk_2c4() as i32;
            continue_screen.set_unk_2c4((value + 1) as u32);
        }
        crate::platform::in_frame(crate::platform::rel(0x8060_A7B0u32), || continue_set_rest(screen));
        let progress = continue_screen.unk_2c8() as i32;
        continue_screen.set_unk_2c8((progress + 1) as u32);
        abi_call3!(0x800C_92F0, screen + DContinue::OFFSET_LAYOUT, 2, 0);
    } else {
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3480));
    }
}

/// After "Continue": gives 5 lives to everybody who had none and resets the other
/// per-player values.
///
/// # Original
/// - Ghidra: `FUN_8060b020` at `0x8060B020` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b020_FUN_8060b020.c`
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`). The body never reads the
///   incoming `r3`, so the stub carried no value in either direction.
///
/// # Arguments
/// * none - the body only touches main.dol tables and the sound manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four player ids whose record at `0x80354E90 + id*4` is
/// zero, plays that player's cue (`0x331`, `0x378`, `0x405`, `0x3BF`) and sets
/// the record to `5` with its two companion words cleared.
///
/// # Safety
/// The main.dol record array and the sound manager must be live.
///
/// # Confidence
/// medium - the dispatch and stores are literal; the record stride and field
/// roles are `// inferred:` from [`continue_set_player_info`], which reads the same base.
pub unsafe fn continue_finalize_state_rest_count_up() {
    for index in 0..4 {
        let player = ContinueRelArray::at(crate::platform::rel(0x807C_6820)).unk_0(index as usize) as usize;
        if platform::read_u32(0x8035_4E90 + player * 4) != 0 {
            continue;
        }
        let (cue, record) = if player == 0 {
            (0x331, 0x8035_4E90)
        } else if player == 1 {
            (0x378, 0x8035_4E94)
        } else if player == 3 {
            (0x405, 0x8035_4E9C)
        } else if player == 2 {
            (0x3BF, 0x8035_4E98)
        } else {
            continue;
        };
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), cue, 1);
        platform::write_u32(record, 5);
        platform::write_u32(record - 0x10, 0);
        platform::write_u32(record - 0x20, 0);
    }
}

/// Advances the "player joined" gate of the continue screen.
///
/// # Original
/// - Ghidra: `FUN_8060b150` at `0x8060B150` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b150_FUN_8060b150.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches the `0x808234C0` descriptor when the animation ends.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the gate and dispatch are literal.
pub unsafe fn continue_execute_state_color_recover(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DContinue::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_34C0));
    }
}

/// Waits for the four continue cues before starting the screen.
///
/// # Original
/// - Ghidra: `FUN_8060b1e0` at `0x8060B1E0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b1e0_FUN_8060b1e0.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen; timer at `+0x2D0`, delay at `+0x2CC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Counts down `+0x2D0`/`+0x2CC`, consumes input bit `0x900` from the manager at
/// `0x8042A468`, and once all four cues (`0x331`, `0x378`, `0x405`, `0x3BF`)
/// have finished dispatches `0x80823500` or, when `+0x2E0` is set, sets
/// `+0x2D7` and dispatches `0x808232C0`.
///
/// # Safety
/// `screen` must be live and the input manager pointer valid.
///
/// # Confidence
/// medium - the timer arithmetic and the four-cue chain are literal; the
/// `0x900` input bit and the manager's slot `0x20` are `// inferred:` from the
/// surrounding input code.
pub unsafe fn continue_execute_state_end_wait(screen: usize) {
    let continue_screen = DContinue::at(screen);
    if (continue_screen.unk_2d0() as i32) != 0 {
        let timer = continue_screen.unk_2d0() as i32;
        continue_screen.set_unk_2d0((timer - 1) as u32);
        let delay = continue_screen.unk_2cc() as i32;
        continue_screen.set_unk_2cc((delay - 1) as u32);
        return;
    }

    let manager = platform::read_u32(0x8042_A468) as usize;
    let pressed = vmethod1(manager, 0x20, 0x900);
    if pressed != 0 && (continue_screen.unk_2cc() as i32) != 0 {
        continue_screen.set_unk_2cc(0);
    }

    if (continue_screen.unk_2cc() as i32) != 0 {
        let delay = continue_screen.unk_2cc() as i32;
        continue_screen.set_unk_2cc((delay - 1) as u32);
        return;
    }

    let sound = platform::read_u32(0x8042_A488);
    let mut remaining = abi_call2!(0x8019_6600, sound, 0x331);
    if remaining == 0 {
        remaining = abi_call2!(0x8019_6600, sound, 0x378);
    }
    if remaining == 0 {
        remaining = abi_call2!(0x8019_6600, sound, 0x405);
    }
    if remaining == 0 {
        remaining = abi_call2!(0x8019_6600, sound, 0x3BF);
    }
    if remaining == 0 {
        if continue_screen.unk_2e0() == 0 {
            vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3500));
        } else {
            continue_screen.set_unk_2d7(1);
            vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_32C0));
        }
    }
}

/// Publishes the four player counts into the save data.
///
/// # Original
/// - Ghidra: `FUN_8060b330` at `0x8060B330` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b330_FUN_8060b330.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen; counts at `+0x2A8..+0x2B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes each count's low byte, sign-extended, through
/// `0x800CE310(save, player, value)`.
///
/// # Safety
/// `screen` must be live and the save handle at `0x8042A040` valid.
///
/// # Confidence
/// medium - the loop is literal; the `(char)` cast is preserved as
/// `as u8 as i8`, and the callee's role is `// unknown:` beyond a save write.
pub unsafe fn continue_finalize_state_end_wait(screen: usize) {
    let save = abi_call2!(
        0x800E_0380,
        platform::read_u32(0x8042_A040),
        0xFFFF_FFFF
    );
    for player in 0..4 {
        let value = ContinueRow4::at(screen + player * 4).unk_2a8();
        abi_call3!(0x800C_E310, save, player, (value as u8 as i8) as u32);
    }
}

/// Starts the final continue-screen transition.
///
/// # Original
/// - Ghidra: `FUN_8060b3c0` at `0x8060B3C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b3c0_FUN_8060b3c0.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches the `0x80823540` descriptor when the animation ends.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the gate and dispatch are literal.
pub unsafe fn continue_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DContinue::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3540));
    }
}

/// Leaves the continue screen once the close animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8060b440` at `0x8060B440` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b440_FUN_8060b440.c`
///
/// # Arguments
/// * `screen` - the `dContinue_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x2D7` and dispatches the `0x808232C0` descriptor (the screen's
/// registered exit callback) through `+0x208`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the store and dispatch are literal.
pub unsafe fn continue_execute_state_black_exit_anime_end_wait(screen: usize) {
    let continue_screen = DContinue::at(screen);
    if abi_call2!(0x800C_9610, screen + DContinue::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        continue_screen.set_unk_2d7(1);
        vmethod1(screen + DContinue::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_32C0));
    }
}

/// Releases a resource owner when it is non-null and the count is positive.
///
/// # Original
/// - Ghidra: `FUN_8060a040` at `0x8060A040` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a040_FUN_8060a040.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is above
///   zero.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be a live owner accepted by `0x802B9280`.
///
/// # Confidence
/// high - the null test, the signed `amount > 0` test and the single callee are
/// literal.
pub unsafe fn free_object_when_flagged_8060a040(this: usize, amount: i32) -> usize {
    if this != 0 && amount > 0 {
        // unknown: 0x802B9280 is the heap release entry used by this family.
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_8060a080` at `0x8060A080` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a080_FUN_8060a080.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - the two guards, the free and the return are literal.
pub unsafe fn free_object_when_flagged_8060a080(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor: destroys `+0x18` when present, optionally frees, returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8060a0c0` at `0x8060A0C0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a0c0_FUN_8060a0c0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and may free.
///
/// # Safety
/// A non-null `this` must hold a live `+0x18` member.
///
/// # Confidence
/// high - the `addic.` guard, the call and the free are literal.
pub unsafe fn destroy_member_then_free_when_flagged_8060a0c0(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Destructor: destroys `+0x18` when present, optionally frees, returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8060a120` at `0x8060A120` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a120_FUN_8060a120.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Same as `0x80606AF0`.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - byte-identical body to `0x80606AF0`.
pub unsafe fn destroy_member_then_free_when_flagged_8060a120(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Copies the four active lane poses into their `0x807C68C0` destination
/// records.
///
/// # Original
/// - Ghidra: `FUN_8060a5d0` at `0x8060A5D0` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a5d0_FUN_8060a5d0.c`
///
/// # Arguments
/// * `this` - lane context with the `+0x2D8` active flags and the `+0x24C`
///   record table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2C`/`+0x30`/`+0x34` and `+0x44`/`+0x48` on the destination
/// records.
///
/// # Safety
/// The `0x802DCD6C` context and both `+0x24C` record tables must be live.
///
/// # Confidence
/// high - the four-entry `0x807C68C0` table (`10, 11, 13, 12`), the `0xE`
/// sentinel and the source/destination offsets are literal.
pub unsafe fn continue_set_card_position(this: usize) {
    let context = this;
    let mut successes = 0u32;
    for index in 0..4u32 {
        if ContinueContextArray::at(context).unk_2d8(index as usize) == 0 {
            continue;
        }
        let lane = abi_call2!(crate::platform::rel(0x8060_A5A0), context, successes) as i32;
        if lane == 0xE {
            continue;
        }
        let source_slot = context + lane as usize * 4 + 0x24C;
        let source = platform::read_u32(source_slot) as usize;
        let card_view = ContinueCard::at(source);
        let table_index = ContinueRelArray::at(crate::platform::rel(0x807C_68C0)).unk_0(index as usize) as usize;
        let target_slot = context + table_index * 4 + 0x24C;
        let target = platform::read_u32(target_slot) as usize;
        successes += 1;
        LytPane::at(target as usize).translate().set_x(f32::from_bits(card_view.unk_90()));
        LytPane::at(target as usize).translate().set_y(f32::from_bits(card_view.unk_a0()));
        LytPane::at(target as usize).translate().set_z(0.0);
        let source = platform::read_u32(source_slot) as usize;
        let card_view_2 = ContinueCard::at(source);
        let target = platform::read_u32(target_slot) as usize;
        LytPane::at(target as usize).scale().set_x(f32::from_bits(card_view_2.unk_44()));
        LytPane::at(target as usize).scale().set_y(f32::from_bits(card_view_2.unk_48()));
    }
}

/// Spawns the `Wm_2d_continue` 2-D effect for one player slot.
///
/// The effect record is a 15-word block: a three-word offset vector followed by
/// a straight copy of the player object's twelve-word transform at
/// `+0x84..+0xB0`. The X offset subtracts `0.5 * 0.16 * node[+0x4C] * count`
/// from `node[+0x90]`; the Y offset is `node[+0xA0]` and Z is `0.0`.
///
/// # Original
/// - Ghidra: `FUN_8060a950` at `0x8060A950` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060a950_FUN_8060a950.c`
///
/// # Arguments
/// * `owner` - the `dContinue_c` screen; the four-way pointer table sits at
///   `owner + 0x284`.
/// * `index` - player slot, indexing the permutation table at `0x807C6908`
///   (`[0, 1, 3, 2]`).
/// * `count` - unsigned count passed to the effect as its animation time.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the stack record and either submits a 3-D effect through `0x8008FB60`
/// (when the main.dol mode word at `0x80428732` is `3`) or `0x8016C890`.
///
/// # Safety
/// `owner` must own four live player nodes at `+0x284`, and the effect system
/// must be initialised.
///
/// # Confidence
/// high - the raw words give the slot mapping directly: `+0x14` = computed,
/// `+0x18` = `+0xA0`, `+0x1C` = `0.0`, `+0x20..+0x4C` = `+0x84..+0xB0`. The
/// earlier wave-86 deferral ("stack slots assigned out of address order") is
/// resolved by that mapping. The product order `0.5 * 0.16 * node[+0x4C] *
/// count` is Ghidra's, and `0x807C6918`/`0x807C691C` are `0.5`/`0.16`.
pub unsafe fn continue_effect_continue_inc(owner: usize, index: u32, count: u32) {
    let slot = ContinueRelArray::at(crate::platform::rel(0x807C_6908)).unk_0(index as usize);
    let node = ContinueRow4::at(owner + slot as usize * 4).unk_284() as usize;
    let node_fields = UirContinueNode::at(node);

    let scale = platform::read_f32(crate::platform::rel(0x807C_6918))
        * platform::read_f32(crate::platform::rel(0x807C_691C))
        * node_fields.unk_4c()
        * (count as f32);

    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[0] = (LytPane::at(node as usize).glb_mtx_03() - scale).to_bits();
    record[1] = LytPane::at(node as usize).glb_mtx_13().to_bits();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_68D0)); // 0.0
    record[3] = LytPane::at(node as usize).glb_mtx_00().to_bits();
    record[4] = LytPane::at(node as usize).glb_mtx_01().to_bits();
    record[5] = LytPane::at(node as usize).glb_mtx_02().to_bits();
    record[6] = LytPane::at(node as usize).glb_mtx_03().to_bits();
    record[7] = LytPane::at(node as usize).glb_mtx_10().to_bits();
    record[8] = LytPane::at(node as usize).glb_mtx_11().to_bits();
    record[9] = LytPane::at(node as usize).glb_mtx_12().to_bits();
    record[10] = LytPane::at(node as usize).glb_mtx_13().to_bits();
    record[11] = LytPane::at(node as usize).glb_mtx_20().to_bits();
    record[12] = LytPane::at(node as usize).glb_mtx_21().to_bits();
    record[13] = LytPane::at(node as usize).glb_mtx_22().to_bits();
    record[14] = LytPane::at(node as usize).glb_mtx_23().to_bits();

    if platform::read_u16(0x8042_8732) == 3 {
        // observed: 0x800B32E0 writes three floats to r1+8 which are then copied
        // back over the record's first three words.
        let mut projected = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(
            0x800B_32E0,
            projected.as_mut_ptr() as u32,
            record.as_ptr() as u32,
        );
        record[0] = projected[0].to_bits();
        record[1] = projected[1].to_bits();
        record[2] = projected[2].to_bits();
        abi_call6!(
            0x8008_FB60,
            0,
            crate::platform::rel(0x807D_30DCu32),
            0,
            record.as_ptr() as u32,
            0,
            0,
        );
    } else {
        abi_call2!(0x800B_37E0, record.as_mut_ptr() as u32, 0);
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807D_30DCu32),
            0,
            record.as_ptr() as u32,
            0,
            0,
        );
    }
}


// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Wave 14: course, menu and result screen state tables, their destructors and
// in-place constructors (0x8060B680..0x8063A120)
// ---------------------------------------------------------------------------

/// Registers the eleven `dContinue_c` state descriptors.
///
/// The states are `StartWait`, `BlackInAnimeEndWait`, `OpenAnimeEndWait`,
/// `ContinueCountUpWait`, `ContinueCountUp`, `RestCountUpWait`, `RestCountUp`,
/// `ColorRecover`, `EndWait`, `ExitAnimeEndWait` and
/// `BlackExitAnimeEndWait`. All use the shared state vtable `0x807D3588` and
/// the destructor [`destroy_continue_state_8060bee0`].
///
/// # Original
/// `FUN_8060b680`, `0x8060B680`, 2,140 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060b680_FUN_8060b680.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds eleven 0x30-byte descriptors from `0x808232C0` through `0x80823540`
/// (stride 0x40) and pushes each registry node at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit in the C.
pub unsafe fn register_continue_states_8060b680() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_32C0),
        crate::platform::rel(0x807D_33DC), // dContinue_c::StateID_StartWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_3250),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_32B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3300),
        crate::platform::rel(0x807D_33FC), // dContinue_c::StateID_BlackInAnimeEndWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_3274),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_32F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3340),
        crate::platform::rel(0x807D_3428), // dContinue_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_3298),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_3330),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3380),
        crate::platform::rel(0x807D_3450), // dContinue_c::StateID_ContinueCountUpWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_32BC),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_3370),
    );
    register_state_desc(
        crate::platform::rel(0x8082_33C0),
        crate::platform::rel(0x807D_347C), // dContinue_c::StateID_ContinueCountUp
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_32E0),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_33B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3400),
        crate::platform::rel(0x807D_34A4), // dContinue_c::StateID_RestCountUpWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_3304),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_33F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3440),
        crate::platform::rel(0x807D_34CC), // dContinue_c::StateID_RestCountUp
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_3328),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_3430),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3480),
        crate::platform::rel(0x807D_34F0), // dContinue_c::StateID_ColorRecover
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_334C),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_3470),
    );
    register_state_desc(
        crate::platform::rel(0x8082_34C0),
        crate::platform::rel(0x807D_3514), // dContinue_c::StateID_EndWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_3370),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_34B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3500),
        crate::platform::rel(0x807D_3534), // dContinue_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_3394),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_34F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3540),
        crate::platform::rel(0x807D_355C), // dContinue_c::StateID_BlackExitAnimeEndWait
        crate::platform::rel(0x807D_3588),
        crate::platform::rel(0x807D_33B8),
        crate::platform::rel(0x8060_BEE0),
        crate::platform::rel(0x8082_3530),
    );
}

/// Destroys one registered `dContinue_c` state object.
///
/// # Original
/// `FUN_8060bee0`, `0x8060BEE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060bee0_FUN_8060bee0.c`.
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
/// high - identical to the other registered-state destructors in this module.
pub unsafe fn destroy_continue_state_8060bee0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8060b620` at `0x8060B620` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b620_FUN_8060b620.c`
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
/// - Ghidra: `FUN_8060b620` at `0x8060B620` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b620_FUN_8060b620.c`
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
pub unsafe fn call_interface_slot_18_8060b620(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8060b650` at `0x8060B650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b650_FUN_8060b650.c`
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
/// - Ghidra: `FUN_8060b650` at `0x8060B650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060b650_FUN_8060b650.c`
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
pub unsafe fn call_interface_slot_c_8060b650(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
