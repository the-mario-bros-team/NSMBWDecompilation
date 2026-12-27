//! `daWakiPukuPuku_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{CheepPanelStageView, DActor, DBaseActor, DaWakiPukuPuku};

/// Class vtable installed at +0x60 by da_waki_puku_puku_c_class_init.
const CLASS_VT: usize = 0x8081_18B0;
/// Float 0.0, the frame-local X origin of the portrait (cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540).
const ZERO: usize = 0x807C_E624;
/// Float 1500.0, the fixed depth of the portrait quad (cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540, cheep_cheep_spawner_construct_actor_into_slot_8074c3d0).
const PORTRAIT_DEPTH: usize = 0x807C_E628;
/// Float -0.5: a player timer at or below this suppresses the variant draw (cheep_cheep_spawner_construct_actor_into_slot_8074c3d0, cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540).
const DRAW_SUPPRESS_LIMIT: usize = 0x807C_E62C;
/// Float 8.0 added to the camera base position (cheep_cheep_spawner_construct_actor_into_slot_8074c3d0).
const PORTRAIT_OFFSET: usize = 0x807C_E630;
/// Float 16.0, the spacing between the eight random portrait rows (cheep_cheep_spawner_construct_actor_into_slot_8074c3d0).
const ROW_SPACING: usize = 0x807C_E634;
/// Float 32.0, subtracted below the camera floor for the portrait row (cheep_cheep_spawner_construct_actor_into_slot_8074c3d0).
const ROW_BOTTOM_OFFSET: usize = 0x807C_E638;
/// Float 0.0625 scaling the camera +0x44 value into the slot count (cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540).
const SLOT_COUNT_SCALE: usize = 0x807C_E648;
/// Four u16 re-arm delays; one is picked at random into state_delay (da_waki_puku_puku_execute_state_search_waki).
const STATE_DELAY_TABLE: usize = 0x807C_E658;

/// Ticks the four-slot join panel: travel tracking, re-arm, selection, redraw.
///
/// Ages the `+0x42E` state delay, accumulates each player's backward travel into
/// `+0x408 + slot*4`, advances or reloads the `+0x42A` countdown, and when it
/// reaches zero re-arms a randomised 320/576-frame delay, resets the four travel
/// accumulators, selects the next player whose rectangle test `0x8074C280`
/// succeeds, advances the panel state `1`/`2`/`3`, clears the two slot masks
/// `+0x426`/`+0x428`, randomises `+0x42E` from the four-entry table at
/// `0x807CE658`, and redraws through `0x8074C540`.
///
/// # Original
/// - Ghidra: `FUN_8074cba0` at `0x8074CBA0` (636 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074cba0_FUN_8074cba0.c`
///
/// # Arguments
/// * `this` - the four-slot join panel (draw/commit body [`cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540`]).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3F8`, `+0x408`, `+0x41C`, `+0x420`, `+0x426`, `+0x428`, `+0x42A`
/// and `+0x42E`, and redraws through `0x8074C540`.
///
/// # Safety
/// `this` must be live; every slot object returned by `0x8005F900` must have a
/// readable `+0xAC`.
///
/// # Confidence
/// medium - every store, branch and constant is literal, but the contracts of
/// `0x8074C540` (draw/commit), `0x8074C990` (travel accumulator) and
/// `0x8074C280` (player-in-rectangle) are named by address only.
pub unsafe fn da_waki_puku_puku_execute_state_search_waki(this: usize) {
    // 1. State gate: age +0x42E only while the panel is waiting.
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).state() != 0 {
        let mut aged = false;
        if crate::game::layouts::DaWakiPukuPuku::at(this as usize).state() == 1 {
            let delay = crate::game::layouts::DaWakiPukuPuku::at(this as usize).state_delay();
            if delay != 0 {
                crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_state_delay(delay - 1);
                aged = true;
            }
        }
        if !aged {
            let player = abi_call1!(0x8005_F900, 0);
            abi_call3!(crate::platform::rel(0x8074_C540), this, player, 0);
        }
    }

    // 2. Per-slot travel: backward movement refreshes the +0x3F8 anchor,
    // forward movement is accumulated by 0x8074C990.
    let mut any = false;
    for i in 0..4usize {
        let player = abi_call1!(0x8005_F900, i as u32);
        if player != 0 {
            let x = DBaseActor::at(player as usize).pos().x();
            let d = x - crate::game::layouts::DaWakiPukuPuku::at(this).anchor_0_at_f32(i);
            // observed: `fcmpo` + `cror 2,1,2` + `bne` takes the store when
            // `d < 0.0` (or unordered), which Ghidra prints as `d < 0.0`.
            if !(d >= 0.0) {
                crate::game::layouts::DaWakiPukuPuku::at(this).set_anchor_0_at_f32(i, x);
            } else {
                abi_call2!(crate::platform::rel(0x8074_C990), this, player);
                any = true;
            }
        }
    }

    // 3. Net effect: +0x42A is unchanged when a slot moved, else +1 then -1.
    if !any {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_countdown(crate::game::layouts::DaWakiPukuPuku::at(this as usize).countdown() + 1);
    }
    // observed: the +0x431 byte is loaded and compared with 6 twice at
    // 0x8074CC8C/0x8074CC94 and neither result is used (dead pair).
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).countdown() != 0 {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_countdown(crate::game::layouts::DaWakiPukuPuku::at(this as usize).countdown() - 1);
    }

    // 4. Re-arm when the countdown reaches zero.
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).countdown() == 0 {
        if crate::game::layouts::DaWakiPukuPuku::at(this as usize).mode() != 6 {
            let extra = abi_call1!(0x800B_2EE0, 64) as u16;
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_countdown(extra.wrapping_add(320));
        } else {
            let extra = abi_call1!(0x800B_2EE0, 32) as u16;
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_countdown(extra.wrapping_add(576));
        }

        for k in 0..4usize {
            crate::game::layouts::DaWakiPukuPuku::at(this).set_travel_0_at_f32(k, 0.0);
        }

        let mut found = false;
        let mut candidate = 0usize;
        let mut slot = 0usize;
        loop {
            if slot >= 4 {
                break;
            }
            let player = abi_call1!(0x8005_F900, slot as u32) as usize;
            if player != 0 && abi_call2!(crate::platform::rel(0x8074_C280), this, player) != 0 {
                candidate = player;
                found = true;
                if crate::game::layouts::DaWakiPukuPuku::at(this as usize).selected_slot() != slot as u32 {
                    crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_selected_slot(slot as u32);
                    break;
                }
            }
            slot += 1;
        }
        if !found {
            return;
        }
        // observed: `featured = (slot == 4) ? r26 : r30` at 0x8074CD64 is a
        // no-op because both registers hold the same player.
        let featured = candidate;

        if crate::game::layouts::DaWakiPukuPuku::at(this as usize).mode() != 6 {
            let state = if crate::game::layouts::DaWakiPukuPuku::at(this as usize).frame_counter() & 7 == 5 { 2 } else { 1 };
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_state(state);
        } else {
            let state = if crate::game::layouts::DaWakiPukuPuku::at(this as usize).frame_counter() & 7 == 5 { 2 } else { 3 };
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_state(state);
        }
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_slot_mask_a(0);
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_slot_mask_b(0);
        let index = abi_call1!(0x800B_2EE0, 4) as usize;
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_state_delay(platform::read_u16(crate::platform::rel(STATE_DELAY_TABLE) + index * 2));
        abi_call3!(crate::platform::rel(0x8074_C540), this, featured, 0);
    }
}

/// Re-scans the four player slots for an overlap and advances the
/// `+0x42A` countdown that re-tests the selected slot's rectangle.
///
/// # Original
/// - Ghidra: `FUN_8074ca70` at `0x8074CA70` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ca70_FUN_8074ca70.c`
///
/// # Arguments
/// * `this` - owning panel; cached slot `+0x41C`, countdown `+0x42A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x8005F900` lookups and four `cheep_cheep_spawner_player_in_view_rect_8074c280` rectangle tests. When
/// the first overlapping slot changes, it is latched at `+0x41C` and the scan
/// stops. On any overlap the `+0x42A` countdown decrements (reloaded from `0x1F`
/// at zero) and, while `cheep_cheep_spawner_count_live_child_slots_8074c350` reports slot `< 2`, `cheep_cheep_spawner_construct_actor_into_slot_8074c3d0` is called
/// with the overlapping player.
///
/// # Safety
/// `this` must be live and every non-zero player returned by `0x8005F900` valid.
///
/// # Confidence
/// high - the scan, the `+0x41C` latch compare, the two `+0x42A` halfword
/// accesses and the `0x1F` reload are literal. The export's
/// `func_0x802dcd74()`/`func_0x802dcdc0()` pair is the `_savegpr_27` /
/// `_restgpr_27` helper, so `this` is the surviving `r3`; its
/// `if (iVar5 == 4) iVar3 = unaff_r30` collapse just means "last overlapping
/// player", which `last` already holds.
pub unsafe fn da_waki_puku_puku_execute_state_normal_waki(this: usize) {
    let mut found = false;
    let mut last = 0usize;
    let mut index = 0u32;
    while index < 4 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 && platform::in_frame(crate::platform::rel(0x8074_C280u32), || cheep_cheep_spawner_player_in_view_rect_8074c280(this, player)) != 0 {
            found = true;
            last = player;
            if crate::game::layouts::DaWakiPukuPuku::at(this as usize).selected_slot() != index {
                crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_selected_slot(index);
                break;
            }
        }
        index += 1;
    }

    if !found {
        return;
    }

    let countdown = crate::game::layouts::DaWakiPukuPuku::at(this as usize).countdown();
    if countdown != 0 {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_countdown(countdown - 1);
    }
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).countdown() == 0 {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_countdown(0x1F);
        let slot = platform::in_frame(crate::platform::rel(0x8074_C350u32), || cheep_cheep_spawner_count_live_child_slots_8074c350(this));
        if slot < 2 {
            platform::in_frame(crate::platform::rel(0x8074_C3D0u32), || cheep_cheep_spawner_construct_actor_into_slot_8074c3d0(this, last, slot as u32));
        }
    }
}


/// Allocates and constructs a member of the `0x438`-byte family.
///
/// Requests `0x438` bytes from `0x801628C0`, runs `0x80066FC0` and installs
/// vtable `0x808118B0` at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8074c0b0` at `0x8074C0B0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c0b0_FUN_8074c0b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when allocation fails.
///
/// # Side effects
/// Allocates memory; calls `0x80066FC0`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - size, vtable and the null guard are explicit.
pub unsafe fn da_waki_puku_puku_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x438) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + VPTR, crate::platform::rel(CLASS_VT as u32));
    }
    object
}

/// Releases the actor when its character byte is no longer used by a player.
///
/// Compares `+0x349` against the same byte of all four player slots returned by
/// `0x8005F900`; when none matches, the actor is marked for removal through
/// `0x80064D10(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_8074c1f0` at `0x8074C1F0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c1f0_FUN_8074c1f0.c`
///
/// # Arguments
/// * `actor` - the owning actor; character byte at `+0x349`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x8005F900` calls and one `0x80064D10` call.
///
/// # Safety
/// The player table and `actor` must be valid.
///
/// # Confidence
/// high - the four-slot scan, the byte compare and the release call are
/// literal.
pub unsafe fn cheep_cheep_spawner_delete_if_no_player_matches_byte_349_8074c1f0(actor: usize) {
    let act = DActor::at(actor);
    let character = act.unk_349();
    let mut duplicate = false;
    for index in 0..4u32 {
        let other = abi_call1!(0x8005_F900, index) as usize;
        let other_act = DActor::at(other as usize);
        if other != 0 && other_act.unk_349() == character {
            duplicate = true;
        }
    }

    if !duplicate {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Tests a player against the rectangle whose player index is at `+0x433`.
///
/// `0x8008E890` rebuilds the rectangle from the byte at `+0x433`; the player's
/// `+0xAC`/`+0xB0` position must satisfy `left <= x <= right` and
/// `bottom <= y <= top`, where `right = left + width` and `bottom = top -
/// height`.
///
/// # Original
/// - Ghidra: `FUN_8074c280` at `0x8074C280` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c280_FUN_8074c280.c`
///
/// # Arguments
/// * `actor` - the owning actor; player index byte at `+0x433`.
/// * `player` - the player actor whose position is tested.
///
/// # Returns
/// `1` when the player is inside, `0` otherwise.
///
/// # Side effects
/// One `0x8008E890` call.
///
/// # Safety
/// The view object, `actor` and `player` must be valid.
///
/// # Confidence
/// medium - all four comparisons are literal; the rectangle field roles are
/// inferred from the twin bodies [`waki_kokoopa_fire_refresh_rect_80749510`] and [`para_bomb_spawner_is_any_player_in_rect_8074b770`].
pub unsafe fn cheep_cheep_spawner_player_in_view_rect_8074c280(actor: usize, player: usize) -> u32 {
    let panel_obj = DaWakiPukuPuku::at(actor);
    let player_body = DBaseActor::at(player);
    let mut rect = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        panel_obj.player_index() as u32,
        rect.as_mut_ptr() as u32
    );

    let x = player_body.pos().x();
    let y = player_body.pos().y();
    u32::from(rect[0] <= x && x <= rect[0] + rect[2] && rect[1] >= y && y >= rect[1] - rect[3])
}

/// Compacts the two-entry slot array at `+0x3D0`, clearing a dead entry.
///
/// Walks at most two words; each non-zero word is resolved through
/// `0x80162D00`. A null resolution clears that slot in place and returns its
/// index; a live resolution advances to the next slot.
///
/// # Original
/// - Ghidra: `FUN_8074c350` at `0x8074C350` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c350_FUN_8074c350.c`
///
/// # Arguments
/// * `actor` - the owning actor; slots at `+0x3D0` and `+0x3D4`.
///
/// # Returns
/// The index of the first empty or dead slot.
///
/// # Side effects
/// May clear one slot word; up to two `0x80162D00` calls.
///
/// # Safety
/// `actor` must be live and the resolved actors valid.
///
/// # Confidence
/// medium - the loop and the clear are literal; the export prints
/// `0x80162D00()` without arguments, so the slot word is passed as the only
/// plausible receiver (it is loaded immediately before the call).
pub unsafe fn cheep_cheep_spawner_count_live_child_slots_8074c350(actor: usize) -> i32 {
    let mut count = 0i32;
    let mut slot = actor;
    loop {
        let stored = platform::read_u32(slot + DaWakiPukuPuku::OFFSET_SPRITE_0);
        if stored == 0 {
            return count;
        }

        let resolved = abi_call1!(0x8016_2D00, stored) as usize;
        if resolved == 0 {
            break;
        }

        count += 1;
        slot += 4;
        if count > 1 {
            return count;
        }
    }

    platform::write_u32(actor + count as usize * 4 + DaWakiPukuPuku::OFFSET_SPRITE_0, 0);
    count
}

/// Draws one "join" portrait per frame: picks a random slot from each 4-bit
/// occupancy mask, walks to the nearest free slot, draws id `159` through
/// `0x80064610`, then commits the three slots into the masks.
///
/// The two LCG reads (`0x800B2EE0`) are pseudo-random byte indices, not scale
/// setters: `0x80161460` advances a `record = record*A + C` generator and
/// returns `high32(record * n)`, and `0x800B2EE0` is a 12-byte tail-call thunk,
/// so `r3` survives. The "draw" flag is only ever set in the mode-6 arm, where
/// it suppresses the draw and returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8074c540` at `0x8074C540` (1,092 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c540_FUN_8074c540.c`
///
/// # Arguments
/// * `this` - the panel: state `+0x420`, confirmed mask `+0x422`, toggle
///   `+0x424`, slot masks `+0x426`/`+0x428`, frame counter `+0x42C`, mode byte
///   `+0x431`.
/// * `player` - the player record: assigned byte `+0x348`, timer `+0x10C`.
///
/// # Returns
/// The leftover `r3` at the epilogue: the pre-decrement `+0x420` state, or the
/// old `+0x42C` frame counter when the state reached zero.
///
/// # Side effects
/// Writes the three masks, `+0x420`, `+0x424` and `+0x42C`, and draws sprite
/// `159` at the computed position.
///
/// # Safety
/// `this`, `player` and `[0x80429E00]` must be live. The draw helper reads a
/// three-float position at `r1+8`.
///
/// # Confidence
/// medium - the mask walks, the LCG indices and both position formulas are
/// literal; `0x80064610` is unclaimed and is named by its five arguments. Two
/// wave-143 prose claims were wrong on the raw words: the draw flag is bit 31 of
/// the draw argument (not bit 0), and the draw path returns `0` after the LCG
/// read rather than before it.
pub unsafe fn cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540(this: usize, player: usize) -> u32 {
    let player_act = DActor::at(player);
    let player_body = DBaseActor::at(player);
    // observed: frame-local position starts at (0.0, 0.0, 1500.0).
    let mut x = platform::read_f32(crate::platform::rel(ZERO)); // 0.0
    // unknown: 0x807CE628 is 1500.0, the fixed depth of the portrait quad.
    let depth = platform::read_f32(crate::platform::rel(PORTRAIT_DEPTH));

    // Slot A: random index into the 4-bit mask at +0x426, walked down to the
    // lowest set bit with a wrap to 3.
    let slot_bit = |slot: u8| 1u16.checked_shl(slot as u32 & 63).unwrap_or(0);
    let mut slot_a = abi_call1!(0x800B_2EE0, 4u32) as u8;
    let mask_a = crate::game::layouts::DaWakiPukuPuku::at(this as usize).slot_mask_a();
    if (mask_a & slot_bit(slot_a)) != 0 {
        for _ in 0..5 {
            slot_a = slot_a.wrapping_sub(1);
            if (slot_a as i8) < 0 {
                slot_a = 3;
            }
            if (mask_a & slot_bit(slot_a)) == 0 {
                break;
            }
        }
    }

    // Slot B: the horizontal count is the camera's +0x44 scaled by 0.0625.
    let screen = platform::read_u32(0x8042_9E00) as usize;
    let screen_stage = CheepPanelStageView::at(screen as usize);
    let count = crate::rel_fill::fctiwz(
        screen_stage.unk_44() * platform::read_f32(crate::platform::rel(SLOT_COUNT_SCALE)),
    ) as i32;
    let mut slot_b = abi_call1!(0x800B_2EE0, count) as u8;
    let mask_b = crate::game::layouts::DaWakiPukuPuku::at(this as usize).slot_mask_b();
    if (mask_b & slot_bit(slot_b)) != 0 {
        slot_b = slot_b.wrapping_sub(1);
        if (slot_b as i8) < 0 {
            slot_b = count.wrapping_sub(1) as u8;
        }
        let mut remaining = count.wrapping_sub(1);
        if remaining > 0 {
            loop {
                if (mask_b & slot_bit(slot_b)) == 0 {
                    break;
                }
                slot_b = slot_b.wrapping_sub(1);
                if (slot_b as i8) < 0 {
                    slot_b = count.wrapping_sub(1) as u8;
                }
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
    }

    let mode_byte = crate::game::layouts::DaWakiPukuPuku::at(this as usize).mode();
    let mut use_base = false;
    let mut draw = false;
    if mode_byte == 6 {
        draw = player_body.forward_speed() <= platform::read_f32(crate::platform::rel(DRAW_SUPPRESS_LIMIT));
        use_base = true;
    } else if player_act.facing() == 0 {
        use_base = true;
    } else {
        x = (screen_stage.unk_38() - 16.0) - 16.0 * slot_a as f32;
    }
    if use_base {
        // observed: `0x8074C770` adds `+0x38 + +0x40` first, then `8.0`
        // (`0x8074C780`), then `16 * slot` (`0x8074C788`).
        x = (screen_stage.unk_38() + screen_stage.unk_40() + 8.0)
            + 16.0 * slot_a as f32;
    }

    // observed: the nine-slot LCG is read before the draw check, so it advances
    // even when the frame is suppressed.
    let mut slot_c = abi_call1!(0x800B_2EE0, 9u32) as u8;
    // observed 0x8074C7A0: a set flag leaves `r3 = 0` (mode 0) and takes the
    // shared tail, it does not return.
    let mut mode = 0u32;
    if !draw {
        mode = 1;
        let state = crate::game::layouts::DaWakiPukuPuku::at(this as usize).state();
        if state == 1 {
            mode = 0;
        } else if state == 2 {
            mode = abi_call1!(0x800B_2EE0, 2u32) as u32;
        }
    }

    // Walk the nine-bit confirmed mask down from two below the random index.
    let confirmed = crate::game::layouts::DaWakiPukuPuku::at(this as usize).confirmed_mask();
    if !draw && (confirmed & slot_bit(slot_c)) != 0 {
        slot_c = slot_c.wrapping_sub(2);
        if (slot_c as i8) < 0 {
            slot_c = 8;
        }
        for _ in 0..9 {
            if (confirmed & slot_bit(slot_c)) == 0 {
                break;
            }
            slot_c = slot_c.wrapping_sub(1);
            if (slot_c as i8) < 0 {
                slot_c = 8;
            }
        }
    }

    let spawner = crate::game::layouts::DaWakiPukuPuku::at(this);
    spawner.set_slot_mask_a(spawner.slot_mask_a() | slot_bit(slot_a));
    spawner.set_slot_mask_b(spawner.slot_mask_b() | slot_bit(slot_b));
    crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_confirmed_mask(confirmed | slot_bit(slot_c));

    let screen_stage = CheepPanelStageView::at(platform::read_u32(0x8042_9E00) as usize);
    let y = (screen_stage.unk_3c() - 16.0 * slot_b as f32) - 32.0;
    let position = crate::platform::GuestLocal::at_frame(8, [x, y, depth]);
    // observed: (mode << 12) | (use_base << 31) | mode byte.
    let draw_arg =
        (mode << 12) | ((use_base as u32) << 31) | crate::game::layouts::DaWakiPukuPuku::at(this as usize).mode() as u32;
    abi_call5!(
        0x8006_4610,
        159u32,
        draw_arg,
        position.as_ptr(),
        0u32,
        0u32
    );

    let state = crate::game::layouts::DaWakiPukuPuku::at(this as usize).state();
    if state != 0 {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_state(state - 1);
    }
    // observed: `r3` is overwritten at `0x8074C924` (the pre-decrement `+0x420`
    // halfword) and, on the zero arm, at `0x8074C948` (the old `+0x42C`); that
    // is what the epilogue returns, not `0x80064610`'s result.
    let mut tail = state as u32;
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).state() == 0 {
        let frame = crate::game::layouts::DaWakiPukuPuku::at(this as usize).frame_counter();
        let toggle = (crate::game::layouts::DaWakiPukuPuku::at(this as usize).toggle().wrapping_add(1)) & 1;
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_frame_counter(frame.wrapping_add(1));
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_toggle(toggle);
        if toggle == 0 {
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_confirmed_mask(0);
        }
        tail = frame as u32;
    }

    tail
}

/// Twin of [`s_f_state_virtual_id_da_waki_parabom_destruct`] (separate REL entry).
///
/// # Original
/// - Ghidra: `FUN_8074d040` at `0x8074D040` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d040_FUN_8074d040.c`
///
/// # Arguments
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Safety
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Confidence
/// high - same instruction sequence as [`s_f_state_virtual_id_da_waki_parabom_destruct`] with only the branch
/// displacements differing.
pub unsafe fn cheep_cheep_spawner_release_state_8074d040(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Places player-pane sprite `159` at the camera-relative portrait slot.
///
/// The X/height base is `8.0 + cam[+0x38] + cam[+0x40]`; the Y is either a
/// random one of eight `16.0`-spaced rows below the camera floor (advancing the
/// `+0x418` no-repeat latch) or `8.0 + player[+0xB0]` when `+0x430` is set.
/// The depth is the fixed `1500.0` used by the neighbouring
/// [`cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540`].
///
/// # Original
/// - Ghidra: `FUN_8074c3d0` at `0x8074C3D0` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d-basesNP/export/8074c3d0_FUN_8074c3d0.c`
///
/// # Arguments
/// * `panel` - the pane owner: random row latch `+0x418`, arm byte `+0x430`,
///   mode byte `+0x431` and the four sprite slots at `+0x3D0`.
/// * `player` - player record: camera distance `+0x10C` and ground Y `+0xB0`.
/// * `slot` - index into the `+0x3D0` word array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the `+0x418` latch on the random arm, may consume one
/// `0x800B2EE0(8)` and one `0x800B2EE0(2)` draw, draws sprite `159` through
/// `0x80064610` with `0x80000000 | (variant << 12) | panel[+0x431]`, and on a
/// non-null return copies the sprite handle to `panel + slot*4 + 0x3D0`.
///
/// # Safety
/// `panel`, `player` and `[0x80429E00]` must be live.
///
/// # Confidence
/// high - every constant (`0.0`, `1500.0`, `8.0`, `16.0`, `32.0`, `-0.5` at
/// `0x807CE624..0x807CE638`), the `(index + 2) & 7` retry, the `16.0 * index`
/// multiply (A-form `fmuls` reads `FRC`, checked on the raw word) and the
/// `cror`/`bc` folding of `player[+0x10C] <= -0.5` are literal; the draw-flag
/// packing was cross-checked against [`cheep_cheep_spawner_spawn_actor_0x9f_at_screen_edge_8074c540`].
pub unsafe fn cheep_cheep_spawner_construct_actor_into_slot_8074c3d0(panel: usize, player: usize, slot: u32) {
    let panel_panel_obj = DaWakiPukuPuku::at(panel);
    let player_body = DBaseActor::at(player);
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let camera_stage = CheepPanelStageView::at(camera as usize);

    // observed: `cror cr0.EQ,cr0.LT,cr0.EQ` folds `player[+0x10C] <= -0.5`;
    // that state suppresses the variant draw.
    let drawn = player_body.forward_speed() <= platform::read_f32(crate::platform::rel(DRAW_SUPPRESS_LIMIT));
    let variant = if drawn {
        0u32
    } else {
        abi_call1!(0x800B_2EE0, 2u32)
    };

    // observed: `fadds` then `fadds`; two rounded adds, not a folded constant.
    let x = platform::read_f32(crate::platform::rel(PORTRAIT_OFFSET))
        + (camera_stage.unk_38() + camera_stage.unk_40());
    let depth = platform::read_f32(crate::platform::rel(PORTRAIT_DEPTH)); // 1500.0

    let y = if panel_panel_obj.armed() == 0 {
        let mut index = abi_call1!(0x800B_2EE0, 8u32);
        if panel_panel_obj.row_latch() == index {
            index = (index + 2) & 7;
        }
        panel_panel_obj.set_row_latch(index);
        // observed: unsigned `index` widens through the `2^52` magic, then
        // `16.0 * index` and a final `- 32.0`.
        (camera_stage.unk_3c() - platform::read_f32(crate::platform::rel(ROW_SPACING)) * index as f32)
            - platform::read_f32(crate::platform::rel(ROW_BOTTOM_OFFSET))
    } else {
        platform::read_f32(crate::platform::rel(PORTRAIT_OFFSET)) + player_body.pos().y()
    };

    let position = crate::platform::GuestLocal::at_frame(8, [x, y, depth]);
    let draw_arg = panel_panel_obj.mode() as u32 | (variant << 12) | 0x8000_0000;
    // observed: `rlwinm r0,r30,12,0,19` + `oris 0x8000` = bit 31 plus bits 12+.
    let created = abi_call5!(
        0x8006_4610,
        0x9Fu32,
        draw_arg,
        position.as_ptr() as u32,
        0u32,
        0u32
    );
    if created != 0 {
        platform::write_u32(
            panel + slot as usize * 4 + DaWakiPukuPuku::OFFSET_SPRITE_0,
            platform::read_u32(created as usize),
        );
    }
}

/// Accumulates one player's x travel into a per-slot odometer.
///
/// Asks the player's virtual slot `+0x6C` for a class byte, and when
/// [`cheep_cheep_spawner_player_in_view_rect_8074c280`] reports an overlap adds `abs(last_x - player_x)` to the
/// accumulator at `+0x408`; the last x is refreshed from `+0xAC` either way.
///
/// # Original
/// - Ghidra: `FUN_8074c990` at `0x8074C990` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8074c990_FUN_8074c990.c`
///
/// # Arguments
/// * `this` - owner of the two five-entry float arrays at `+0x3F8`/`+0x408`.
/// * `player` - player actor whose class byte selects the slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one `+0x3F8` word and possibly one `+0x408` word.
///
/// # Safety
/// `player` must expose a vtable at `+0x60`; the slot byte must be in range.
///
/// # Confidence
/// high - the `lbz`/`extsb` pair at `0x8074C9C4` makes the index a signed byte,
/// and the `fsubs`/`fabs`/`fadds` sequence is literal.
pub unsafe fn cheep_cheep_spawner_accumulate_player_travel_8074c990(this: usize, player: usize) {
    let player_body = DBaseActor::at(player);
    // observed: the byte returned through slot +0x6C is sign-extended by extsb.
    let slot = platform::read_u8(actor_method0(player, 0x6C) as usize) as i8;
    let base = (this as isize + slot as isize * 4) as usize;

    if platform::in_frame(crate::platform::rel(0x8074_C280u32), || cheep_cheep_spawner_player_in_view_rect_8074c280(this, player)) != 0 {
        let travel = (platform::read_f32(base + DaWakiPukuPuku::OFFSET_ANCHOR_0) - player_body.pos().x()).abs();
        platform::write_f32(base + DaWakiPukuPuku::OFFSET_TRAVEL_0, platform::read_f32(base + DaWakiPukuPuku::OFFSET_TRAVEL_0) + travel);
    }

    platform::write_u32(base + DaWakiPukuPuku::OFFSET_ANCHOR_0, player_body.pos().x().to_bits());
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074d160` at `0x8074D160` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d160_FUN_8074d160.c`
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
/// - Ghidra: `FUN_8074d160` at `0x8074D160` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d160_FUN_8074d160.c`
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
pub unsafe fn s_f_state_id_da_waki_puku_puku_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074d190` at `0x8074D190` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d190_FUN_8074d190.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074d190` at `0x8074D190` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d190_FUN_8074d190.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn s_f_state_id_da_waki_puku_puku_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
