//! `dEasyPairing_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{EasyPairingRelArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DEasyPairing};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{EasyPairingSlot};
use crate::game::layouts::{EasyPairingSystem};
use crate::game::layouts::{EasyPairingState};
use crate::game::layouts::{EasyPairingText};
use crate::game::layouts::{UirEasyPairingObject};
use crate::game::layouts::{UirEasyPairingRecord};
use crate::game::layouts::{UirEasyPairingHolder};
use crate::game::layouts::{EasyPairingRow4};


/// Constructs a `dDrawGame_c` screen object in place.
///
/// Installs class vtable `0x807D5740` at `+0x60`, builds the layout at `+0x70`
/// and the NW4R interface at `+0x220`, clears the byte at `+0x278`, and
/// replaces the interface vtable at `+0x208` with `0x807D5790`.
///
/// # Original
/// `FUN_80612ba0`, `0x80612BA0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80612ba0_FUN_80612ba0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes vtables and the NW4R interface fields.
///
/// # Safety
/// `actor` must point to the full writable object.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dDrawGame_c` table.
pub unsafe fn easy_pairing_construct(actor: usize) -> usize {
    let easy_pairing = DEasyPairing::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DEasyPairing::OFFSET_VPTR, crate::platform::rel(0x807D_5740));
    abi_call1!(0x800C_8950, actor + DEasyPairing::OFFSET_LAYOUT);
    platform::write_u32(easy_pairing.state_mgr_addr() as usize, crate::platform::rel(0x807D_57C0));
    UiStateMgr::at(actor + DEasyPairing::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DEasyPairing::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_57F0));
    UiStateMgr::at(actor + DEasyPairing::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_5808));
    UiStateMgr::at(actor + DEasyPairing::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DEasyPairing::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DEasyPairing::OFFSET_STATE_MGR + 0x18,
        actor + DEasyPairing::OFFSET_STATE_MGR + 0x4,
        actor + DEasyPairing::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_3D30u32)
    );
    easy_pairing.set_unk_278(0);
    platform::write_u32(easy_pairing.state_mgr_addr() as usize, crate::platform::rel(0x807D_5790));
    actor
}

/// Frees the object when both the pointer and the size word are valid.
///
/// # Original
/// - Ghidra: `FUN_80612c50` at `0x80612C50` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612c50_FUN_80612c50.c`
///
/// # Arguments
/// * `this` - the pointer to release.
/// * `count` - the size word; the release only runs when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be a block that `0x802B9280` can release.
///
/// # Confidence
/// medium - the guard and the returned pointer are literal; `0x802B9280` is
/// address-only.
pub unsafe fn free_object_when_flagged_80612c50(this: usize, count: i32) -> u32 {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count as u32);
    }
    this as u32
}

/// Advances the four panel slots of the `dEasyPairing_c` screen.
///
/// Runs the four-slot pre-pass, then per slot: starts a slot that reached state
/// `1` (clears its `+0x29C` sprite, writes the dDraw channel, plays the
/// `0x86+2i`/`0x87+2i` SE pair and starts the channel), keeps a busy dDraw
/// channel alive, and on the state-`3` edge stops the channel, picks the next
/// sprite, restarts it and sets bit 0 of the `+0xBB` byte. When no slot changed
/// it forwards the `StopStartWait` descriptor `0x80823E30` through the `+0x208`
/// interface after testing input bit `0x10` of the current player record.
///
/// # Original
/// - Ghidra: `FUN_80613680` at `0x80613680` (596 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613680_FUN_80613680.c`
///
/// # Arguments
/// * `this` - the screen object; dDraw set `+0x70`, interface `+0x208`,
///   per-slot arrays `+0x248`, `+0x268`, `+0x27C`, `+0x28C`, `+0x29C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four slot-state arrays, clears `+0xB8` and sets bit 0 of `+0xBB`
/// on the slot objects, drives the dDraw channels and plays up to eight SEs.
///
/// # Safety
/// The dDraw set at `+0x70` and the interface at `+0x208` must be live; the
/// `+0x248`/`+0x268` pointers must be readable.
///
/// # Confidence
/// medium - all 149 words decoded and both tables read; `0x806131D0`,
/// `0x80613290` and `0x80069530` stay address-only, and the export drops the
/// second argument of `0x800C9490`/`0x800C9610` (the raw words keep `r4` set).
pub unsafe fn easy_pairing_execute_state_key_wait(this: usize) {
    abi_call1!(crate::platform::rel(0x8061_31D0), this);

    // observed: 0x807C6AD0 is `{5, 6, 7, 8}`, the per-slot dDraw channel.
    let channels = [5u32, 6, 7, 8];
    let mut changed = false;

    for i in 0..4usize {
        let slot = this + i * 4;
        let slot_view = EasyPairingSlot::at(slot);
        let state = slot_view.unk_27c();
        if state == 1 {
            slot_view.set_unk_27c(2);
            let sprite = slot_view.unk_29c();
            if sprite != 10 {
                abi_call2!(0x800C_9490, this + DEasyPairing::OFFSET_LAYOUT, sprite);
                slot_view.set_unk_29c(10);
            }
            let object = slot_view.unk_268() as usize;
            let object_fields = UirEasyPairingObject::at(object);
            object_fields.set_unk_b8(0);
            slot_view.set_unk_28c((channels[i] as i32) as u32);

            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x86 + 2 * i as u32,
                1
            );
            // observed: the second cue value is fetched after the first cue.
            let value = abi_call1!(0x8006_9530, i as u32);
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x87 + 2 * i as u32,
                value
            );
            let channel = slot_view.unk_28c() as i32;
            abi_call3!(0x800C_92F0, this + DEasyPairing::OFFSET_LAYOUT, channel, 0);
            changed = true;
        } else {
            // observed: the busy test is on the channel word, not on the state.
            let channel = slot_view.unk_28c();
            if channel.wrapping_sub(5) < 4 {
                if abi_call2!(0x800C_9610, this + DEasyPairing::OFFSET_LAYOUT, channel) != 0 {
                    changed = true;
                } else {
                    slot_view.set_unk_28c((10) as u32);
                }
            }

            // observed 0x80613800: the state word is loaded again after 0x800C9610.
            if slot_view.unk_27c() == 3 {
                let channel = slot_view.unk_28c() as i32;
                if channel != 10 {
                    abi_call2!(0x800C_9490, this + DEasyPairing::OFFSET_LAYOUT, channel);
                }
                slot_view.set_unk_27c(0);
                abi_call2!(crate::platform::rel(0x8061_3290), this, i as u32);
                slot_view.set_unk_28c((channels[i] as i32) as u32);
                abi_call3!(0x800C_93D0, this + DEasyPairing::OFFSET_LAYOUT, channels[i], 1);

                let entry = slot_view.unk_248() as usize;
                let bits = LytPane::at(entry as usize).flags_bb();
                LytPane::at(entry as usize).set_flags_bb((bits & 0xFE) | 1);
                changed = true;
            }
        }
    }

    if !changed {
        let frames = platform::read_u32(0x8042_9F50) as usize;
        let player = platform::read_u32(0x8042_A464) as usize;
        let record = EasyPairingRow4::at(frames + player * 4).unk_4() as usize;
        let record_fields = UirEasyPairingRecord::at(record);
        if record_fields.unk_1c() & 0x10 != 0 {
            vmethod1(this + DEasyPairing::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3E30));
        }
    }
}

// ---------------------------------------------------------------------------
// Wave 158: dEasyPairing screen entry/teardown (0x80612D30..0x80613A30)
// ---------------------------------------------------------------------------

/// Releases the `dEasyPairing_c` screen's `+0x18` sub-object and optionally frees
/// the object.
///
/// # Original
/// - Ghidra: `FUN_80612d30` at `0x80612D30` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612d30_FUN_80612d30.c`
///
/// # Arguments
/// * `this` - the screen object, or `0`.
/// * `free` - the delete flag; `> 0` releases the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `+0x18` sub-object destructor and, when `free > 0`, the allocator's
/// release.
///
/// # Safety
/// `this` must be `0` or a live object whose `+0x18` sub-object is constructed.
///
/// # Confidence
/// high - the null guard, both calls and the returned receiver are literal.
pub unsafe fn destroy_easy_pairing_screen_80612d30(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the C tests `param_1 + 0x18 != 0`, which only fails for the
        // impossible `-0x18` receiver; the sub-object call is unconditional here.
        if this + 0x18 != 0 {
            // unknown: 0x8015F9F0 destroys the `+0x18` sub-object in mode 0.
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Loads the `easyPairing` screen layout and binds its panes and animations.
///
/// # Original
/// - Ghidra: `FUN_80612ec0` at `0x80612EC0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612ec0_FUN_80612ec0.c`
///
/// # Arguments
/// * `this` - the screen object; NW4R layout at `+0x70`, layout interface at
///   `+0x78`, pane pointer `+0x244` and the text array at `+0x248`.
///
/// # Returns
/// `1` when the archive opened, `0` otherwise.
///
/// # Side effects
/// Opens `easyPairing_easyPairing.arc`, binds `easyPairing_11.brlyt` and the
/// `easyPairing_11_inWindow.brlan` animation, registers the `A00_Window` and
/// `T_title_00` panes and caches the layout pointer in `+0x244`.
///
/// # Safety
/// `this` must be a live screen object whose layout manager is initialised.
///
/// # Confidence
/// medium - every call, string address and constant is literal; the roles of the
/// two panes are `// inferred:` from their names.
pub unsafe fn load_easy_pairing_layout_80612ec0(this: usize) -> u32 {
    let easy_pairing = DEasyPairing::at(this);
    // unknown: 0x800C8CB0 opens a layout archive by name (0x807D5708 is
    // "easyPairing_easyPairing.arc").
    let loaded = abi_call3!(0x800C_8CB0, this + DEasyPairing::OFFSET_LAYOUT, crate::platform::rel(0x807D_5708u32), 0);
    if loaded != 0 {
        // observed: the layout interface is read from `+0x78`, while the callee
        // receiver is `+0x70`; 0x807D5724 is "easyPairing_11.brlyt".
        let vtable = easy_pairing.layout().sub_vtable() as usize;
        let function = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(function, this + DEasyPairing::OFFSET_LAYOUT, crate::platform::rel(0x807D_5724u32), 0);
        // observed: 0x807D5540 is the `easyPairing_11_inWindow.brlan` slot.
        abi_call3!(0x800C_8FB0, this + DEasyPairing::OFFSET_LAYOUT, crate::platform::rel(0x807D_5540u32), 4);
        // observed: 0x807D55D0 is the `A00_Window` pane, 0x807C6A78 its table.
        abi_call4!(0x800C_90F0, this + DEasyPairing::OFFSET_LAYOUT, crate::platform::rel(0x807D_55D0u32), crate::platform::rel(0x807C_6A78u32), 10);
        let pane = abi_call1!(0x8000_7220, this + DEasyPairing::OFFSET_LAYOUT);
        easy_pairing.set_unk_244(pane);
        // observed: 0x807D5688 is the `P_remoS_03` text, 0xC its array length.
        abi_call4!(0x800C_8E40, this + DEasyPairing::OFFSET_LAYOUT, crate::platform::rel(0x807D_5688u32), this + 0x248, 0xC);
        // observed: 0x807D56F4 is the `T_title_00` pane with two extra arguments.
        abi_call5!(0x800C_8F20, this + DEasyPairing::OFFSET_LAYOUT, crate::platform::rel(0x807D_56F4u32), crate::platform::rel(0x807C_6AA0u32), 2, 5);
    }
    if loaded != 0 {
        1
    } else {
        0
    }
}

/// Scans the four player slots and advances the screen's per-player state word.
///
/// # Original
/// - Ghidra: `FUN_806131d0` at `0x806131D0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806131d0_FUN_806131d0.c`
///
/// # Arguments
/// * `this` - the screen object; one state word per player at `+0x27C + i*4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves a state from `2` to `3` when the player no longer reports ready, and
/// from `0` to `1` when it does.
///
/// # Safety
/// `this` must be live and the `0x8042A028` player managers initialised.
///
/// # Confidence
/// medium - the loop bound, both transitions and the `+0x10` slot are literal;
/// the player chain is the one [`player_actor`] reconstructs from
/// `0x80602460`/`0x80602DB0`.
pub unsafe fn scan_pairing_player_slots_806131d0(this: usize) {
    for index in 0..4usize {
        let player = player_actor(index);
        let state = this + 0x27C + index * 4;
        let state_view = EasyPairingState::at(state);
        if vmethod1(player, 0x10, 0x8037_1870) == 0 {
            if state_view.unk_0() == 2 {
                state_view.set_unk_0(3);
            }
        } else if state_view.unk_0() == 0 {
            state_view.set_unk_0(1);
        }
    }
}

/// Applies the screen's initial state and mirrors the player scan into the pane
/// and text tables.
///
/// # Original
/// - Ghidra: `FUN_80613380` at `0x80613380` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613380_FUN_80613380.c`
///
/// # Arguments
/// * `this` - the screen object; layout `+0x70`, pane pointer `+0x244`, pane
///   array `+0x248`, text array `+0x258`, state words `+0x27C + i*4`, animation
///   times `+0x28C..+0x2A8`, bytes `+0x27A`/`+0x27B` and interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the system "screen open" bit, resets the layout, seeds the twelve state
/// and time words, runs [`scan_pairing_player_slots_806131d0`], updates four panes/texts and posts sound
/// event `0x83`.
///
/// # Safety
/// `this` must be live, the `+0x208` interface constructed, and
/// `0x80109340` must return the live system record.
///
/// # Confidence
/// medium - every store, mask, index and call is literal; `0x80109340` and the
/// layout calls stay address-named.
pub unsafe fn easy_pairing_execute_state_disp_wait(this: usize) {
    let easy_pairing = DEasyPairing::at(this);
    // unknown: 0x80109340 returns the system record; bit 0x40 of `+0x1D8` is the
    // "screen open" latch.
    let system = call0_ret(0x8010_9340) as usize;
    let system_view = EasyPairingSystem::at(system);
    system_view.set_unk_1d8(system_view.unk_1d8() | 0x40);

    // observed: the layout is reset before the per-player pass.
    abi_call1!(0x800C_9500, this + DEasyPairing::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, this + DEasyPairing::OFFSET_LAYOUT, 0, 0);

    let pane = easy_pairing.unk_244() as usize;
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);

    easy_pairing.set_unk_27c((0) as u32);
    easy_pairing.set_unk_28c((10) as u32);
    easy_pairing.set_unk_29c((10) as u32);
    easy_pairing.set_unk_280((0) as u32);
    easy_pairing.set_unk_290((10) as u32);
    easy_pairing.set_unk_2a0((10) as u32);
    easy_pairing.set_unk_284((0) as u32);
    easy_pairing.set_unk_294((10) as u32);
    easy_pairing.set_unk_2a4((10) as u32);
    easy_pairing.set_unk_288((0) as u32);
    easy_pairing.set_unk_298((10) as u32);
    easy_pairing.set_unk_2a8((10) as u32);

    crate::platform::in_frame(crate::platform::rel(0x8061_31D0u32), || scan_pairing_player_slots_806131d0(this));

    for index in 0..4usize {
        let state = this + 0x27C + index * 4;
        let state_view = EasyPairingState::at(state);
        let pane = EasyPairingRow4::at(this + index * 4).unk_248() as usize;
        let text = EasyPairingRow4::at(this + index * 4).unk_258() as usize;
        let text_view = EasyPairingText::at(text);
        if state_view.unk_0() == 1 {
            state_view.set_unk_0(2);
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
            text_view.set_unk_b8(0xFF);
            abi_call3!(0x800C_93D0, this + DEasyPairing::OFFSET_LAYOUT, index + 1, 0);
        } else {
            state_view.set_unk_0(0);
            LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);
            text_view.set_unk_b8(0);
            abi_call2!(0x800C_9490, this + DEasyPairing::OFFSET_LAYOUT, index + 1);
            abi_call3!(0x800C_93D0, this + DEasyPairing::OFFSET_LAYOUT, index + 5, 0);
        }
    }

    easy_pairing.set_unk_27a(0);
    easy_pairing.set_unk_27b(0);
    // unknown: 0x80195380 posts a sound/effect event on the 0x8042A488 manager.
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x83, 1);
    // observed: slot `+0x18` of the `+0x208` interface takes the state object.
    vmethod1(this + DEasyPairing::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3D70));
}

/// Closes the screen once its `-1` animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80613a30` at `0x80613A30` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613a30_FUN_80613a30.c`
///
/// # Arguments
/// * `this` - the screen object; layout `+0x70`, pane pointer `+0x244`, byte
///   `+0x279` and interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the system "screen open" bit when the animation is done, hides the
/// main pane, clears `+0x279` and dispatches the exit state object.
///
/// # Safety
/// `this` must be live, the `+0x208` interface constructed, and `0x80109340`
/// must return the live system record.
///
/// # Confidence
/// medium - the guard, the mask, the two stores and the slot call are literal;
/// the layout query and `0x80109340` stay address-named.
pub unsafe fn easy_pairing_execute_state_exit_anime_end_wait(this: usize) {
    let easy_pairing = DEasyPairing::at(this);
    // unknown: 0x800C9610 queries the layout animation id -1.
    if abi_call2!(0x800C_9610, this + DEasyPairing::OFFSET_LAYOUT, 0xFFFF_FFFF) != 0 {
        return;
    }
    let system = call0_ret(0x8010_9340) as usize;
    let system_view = EasyPairingSystem::at(system);
    system_view.set_unk_1d8(system_view.unk_1d8() & 0xFFFF_FFBF);
    easy_pairing.set_unk_279(0);
    let pane = easy_pairing.unk_244() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    vmethod1(this + DEasyPairing::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3D30));
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80612c90` at `0x80612C90` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612c90_FUN_80612c90.c`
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
pub unsafe fn free_object_when_flagged_80612c90(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor: destroys `+0x18` when present, optionally frees, returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80612cd0` at `0x80612CD0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612cd0_FUN_80612cd0.c`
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
pub unsafe fn destroy_member_then_free_when_flagged_80612cd0(this: usize, count: i32) -> usize {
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

/// Queues sound id `0x84`, resets the layout at `+0x70`, and starts animation 9.
///
/// # Original
/// - Ghidra: `FUN_806139d0` at `0x806139D0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806139d0_FUN_806139d0.c`
///
/// # Arguments
/// * `this` - screen object; the NW4R layout object starts at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8019_5380(sound_manager, 0x84, 1)`, then `0x800C_9500(this + 0x70)`
/// and `0x800C_92F0(this + 0x70, 9, 0)`. The sound manager pointer is the word
/// stored at `0x8042_A488` (`lwz r3,0xffffa488(r4)` with `r4 = 0x80430000`).
///
/// # Safety
/// `this` must be a live screen with a constructed layout at `+0x70`, and the
/// sound manager at `0x8042_A488` must be initialised.
///
/// # Confidence
/// high - three literal calls with literal arguments; the `0x84` id, the `9`
/// animation index and the dereference of `0x8042_A488` all come from the raw
/// words (`li r4,132`, `li r4,9`, `lwz r3,0xffffa488(r4)`).
pub unsafe fn easy_pairing_initialize_state_exit_anime_end_wait(this: usize) {
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x84, 1);
    abi_call1!(0x800C_9500, this + DEasyPairing::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, this + DEasyPairing::OFFSET_LAYOUT, 9, 0);
}

/// Reports whether the layout finished and clears the system screen-open bit.
///
/// # Original
/// - Ghidra: `FUN_80613180` at `0x80613180` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613180_FUN_80613180.c`
///
/// # Arguments
/// * `this` - the `dEasyPairing_c` screen; layout at `+0x70`.
///
/// # Returns
/// `true` when `0x800C_9930(this + 0x70)` reports non-zero, `false` otherwise.
/// The raw words return `li r3,0` / `li r3,1`, so the value is a real bool.
///
/// # Side effects
/// On success clears bit `0x40` of `*(0x8010_9340() + 0x1D8)`, the latch
/// [`easy_pairing_execute_state_disp_wait`] sets and [`easy_pairing_execute_state_exit_anime_end_wait`] clears.
///
/// # Safety
/// `this` must be live and `0x8010_9340` must return the live system record.
///
/// # Confidence
/// high - both returns are `li` immediates, `rlwinm r0,r0,0,26,24` is the
/// `& 0xFFFF_FFBF` mask, and the guard callee keeps its address name.
pub unsafe fn check_pairing_layout_done_80613180(this: usize) -> bool {
    // unknown: 0x800C9930 is the layout/animation-done query used at `+0x70`.
    if abi_call1!(0x800C_9930, this + DEasyPairing::OFFSET_LAYOUT) == 0 {
        return false;
    }
    // unknown: 0x80109340 returns the system record; bit 0x40 of `+0x1D8` is the
    // "screen open" latch.
    let system = call0_ret(0x8010_9340) as usize;
    let system_view = EasyPairingSystem::at(system);
    system_view.set_unk_1d8(system_view.unk_1d8() & 0xFFFF_FFBF);
    true
}

/// Arms the key wait and dispatches `keyWait`.
///
/// # Original
/// - Ghidra: `FUN_806135f0` at `0x806135F0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806135f0_FUN_806135f0.c`
///
/// # Arguments
/// * `this` - the `dEasyPairing_c` screen; bytes `+0x27A`/`+0x27B` and
///   interface vtable `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x801D_FAC0` returns non-zero, sets `+0x27A = 1`, `+0x27B = 0` and
/// dispatches `0x8082_3DF0` (`dEasyPairing_c::StateID_keyWait`).
///
/// # Safety
/// `this`, the `+0x208` interface and the main.dol thunk target must be live.
///
/// # Confidence
/// medium - the two byte stores, both immediates and the slot are literal, but
/// `0x801D_FAC0` is a four-byte main.dol thunk whose reconstructed target
/// (`0x801F3840`) is `void`; the test is therefore exactly the post-call `r3`
/// that the raw `cmpi`/`beq` pair performs, with no semantics inferred.
pub unsafe fn easy_pairing_execute_state_start_wait(this: usize) {
    let easy_pairing = DEasyPairing::at(this);
    // unknown: 0x801DFAC0 is a four-byte thunk; r3 is tested after the call.
    if call0_ret(0x801D_FAC0) != 0 {
        easy_pairing.set_unk_27a(1);
        easy_pairing.set_unk_27b(0);
        // observed: slot +0x18 of the `+0x208` interface takes the state object.
        vmethod1(this + DEasyPairing::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3DF0));
    }
}

/// Dispatches `StopEndWait` when the deferred query reports completion.
///
/// # Original
/// - Ghidra: `FUN_806138f0` at `0x806138F0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806138f0_FUN_806138f0.c`
///
/// # Arguments
/// * `this` - the `dEasyPairing_c` screen; interface vtable at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x801D_FAD0` returns non-zero, dispatches `0x8082_3E70`
/// (`dEasyPairing_c::StateID_StopEndWait`).
///
/// # Safety
/// `this` and the `+0x208` interface must be live.
///
/// # Confidence
/// medium - the guard, the `addi r4,r4,15984` descriptor and the `+0x18` slot
/// are literal; the callee is an address-named main.dol thunk, so only its
/// non-zero `r3` is modelled.
pub unsafe fn easy_pairing_execute_state_stop_start_wait(this: usize) {
    // unknown: 0x801DFAD0 is a four-byte thunk; r3 is tested after the call.
    if call0_ret(0x801D_FAD0) != 0 {
        // observed: slot +0x18 of the `+0x208` interface takes the state object.
        vmethod1(this + DEasyPairing::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3E70));
    }
}

/// Clears `+0x27A` and dispatches `ExitAnimeEndWait` when the guard reports `3`.
///
/// # Original
/// - Ghidra: `FUN_80613960` at `0x80613960` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613960_FUN_80613960.c`
///
/// # Arguments
/// * `this` - the `dEasyPairing_c` screen; byte `+0x27A` and interface vtable
///   `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x801D_FB30` reports `3`, clears `+0x27A` and dispatches `0x8082_3EB0`
/// (`dEasyPairing_c::StateID_ExitAnimeEndWait`).
///
/// # Safety
/// `this` and the `+0x208` interface must be live.
///
/// # Confidence
/// medium - `cmpi cr0,3,r3,3` + `bne` and the single byte store are literal;
/// `0x801D_FB30` stays address-named, so the meaning of state `3` is not claimed.
pub unsafe fn easy_pairing_execute_state_stop_end_wait(this: usize) {
    let easy_pairing = DEasyPairing::at(this);
    // unknown: 0x801DFB30 is a four-byte thunk returning a small state word.
    if call0_ret(0x801D_FB30) == 3 {
        easy_pairing.set_unk_27a(0);
        // observed: slot +0x18 of the `+0x208` interface takes the state object.
        vmethod1(this + DEasyPairing::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3EB0));
    }
}

/// Runs the easy-pairing player scan, starts each idle player's arrow intro and
/// posts the `StartWait` state.
///
/// # Original
/// - Ghidra: `FUN_80613530` at `0x8061_3530` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613530_FUN_80613530.c`
///
/// # Arguments
/// * `this` - `dEasyPairing_c` screen object; layout `+0x70`, four state words
///   `+0x27C + i*4` and interface object `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`scan_pairing_player_slots_806131d0`] (the ready-state scan); when the layout's
/// `0xFFFFFFFF` animation has finished it starts `0x80613290(this, i)` for
/// every player whose state word is `0`, then dispatches
/// `dEasyPairing_c::StateID_StartWait` (`0x8082_3DB0`) through slot `+0x18` of
/// `this+0x208`.
///
/// # Safety
/// `this` must be live and the four player records initialised; the interface
/// vtable must have a valid `+0x18` slot.
///
/// # Confidence
/// high - the loop bound, the four state offsets, the guard and both the callee
/// and descriptor are literal in the raw words.
pub unsafe fn easy_pairing_execute_state_open_anime_end_wait(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8061_31D0u32), || scan_pairing_player_slots_806131d0(this));
    // unknown: 0x800C9610 queries an NW4R layout animation; 0xFFFFFFFF means
    // "any animation".
    if abi_call2!(0x800C_9610, this + DEasyPairing::OFFSET_LAYOUT, 0xFFFF_FFFF) != 0 {
        return;
    }
    for index in 0..4usize {
        if EasyPairingRow4::at(this + index * 4).unk_27c() == 0 {
            // unknown: 0x80613290 starts one player's arrow intro animation.
            abi_call2!(crate::platform::rel(0x8061_3290), this, index);
        }
    }
    vmethod1(this + DEasyPairing::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3DB0));
}

/// Starts one arrow slot of the character-change select and copies its height.
///
/// This is the body already called from the select-state code as
/// `abi_call2!(0x8061_3290, this, i as u32)`, so its exact signature is
/// `start_pairing_arrow_slot_80613290(this: usize, slot: u32)` - see the lane coverage note.
///
/// # Original
/// - Ghidra: `FUN_80613290` at `0x80613290` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613290_FUN_80613290.c`
///
/// # Arguments
/// * `this` - arrow/slot owner; layout at `+0x70`, entry table pointer at
///   `+0x1F4` (stride `0x28`), four slot words at `+0x29C`.
/// * `slot` - which of the four slot words is rewritten (`0..3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `{1,2,3,4}[slot]` (table `0x807C6AB8`) into the selected slot word,
/// starts that layout animation with `0x800C9380`, copies the `+0x8` float of
/// the first live entry onto the new entry's object with `0x801637D0`
/// (`f32`, pointer) and finishes it with `0x801644D0`.
///
/// # Safety
/// `this` must be live and `+0x1F4` must point to at least five `0x28`-byte
/// entries; every selected entry's first word must point at a readable object.
///
/// # Confidence
/// high - the unsigned `slot-1 < 4` window, the `1..4` index table, the
/// `stride 0x28`/`+0x8` field and both calls match the raw words; the default
/// `0.0` at `0x807C6AC8` is the no-match value.
pub unsafe fn start_pairing_arrow_slot_80613290(this: usize, slot: u32) {
    let easy_pairing = DEasyPairing::at(this);
    // observed: `_savegpr`/`_restgpr` thunks are compiler helpers and are omitted.
    let new_index = EasyPairingRelArray::at(crate::platform::rel(0x807C_6AB8)).unk_0(slot as usize);
    let mut value = platform::read_f32(crate::platform::rel(0x807C_6AC8));
    for index in 0..4usize {
        let current = EasyPairingRow4::at(this + index * 4).unk_29c();
        if current.wrapping_sub(1) < 4 {
            let entry_index = current as usize;
            let table = easy_pairing.layout().groups() as usize;
            let holder = platform::read_u32(table + entry_index * 0x28) as usize;
            let holder_fields = UirEasyPairingHolder::at(holder);
            value = holder_fields.unk_8();
            break;
        }
    }

    EasyPairingRow4::at(this + slot as usize * 4).set_unk_29c(new_index);
    abi_call2!(0x800C_9380, this + DEasyPairing::OFFSET_LAYOUT, new_index);

    let table = easy_pairing.layout().groups() as usize;
    let entry = table + new_index as usize * 0x28;
    // observed: 0x801637D0 takes (f32 value, u32 holder) - see fn_80612000.
    call_f32_u32(0x8016_37D0, value, platform::read_u32(entry));
    abi_call1!(0x8016_44D0, entry);
}


/// Registers the seven `dEasyPairing_c` states.
///
/// The names are `DispWait`, `OpenAnimeEndWait`, `StartWait`, `keyWait`,
/// `StopStartWait`, `StopEndWait` and `ExitAnimeEndWait` (the lower-case `key`
/// prefix is in the original string).
///
/// # Original
/// `FUN_80613ca0`, `0x80613CA0`, 1,388 bytes,
/// `work/ghidra/rel-d_basesNP/export/80613ca0_FUN_80613ca0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes seven descriptors at `0x80823D30..0x80823EDC` and seven nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings and shared vtable `0x807D5AA8` are explicit.
pub unsafe fn register_pairing_states_80613ca0() {
    register_state_desc(
        crate::platform::rel(0x8082_3D30),
        crate::platform::rel(0x807D_599C), // dEasyPairing_c::StateID_DispWait
        crate::platform::rel(0x807D_5AA8),
        crate::platform::rel(0x807D_58A0),
        crate::platform::rel(0x8061_4210),
        crate::platform::rel(0x8082_3D20),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3D70),
        crate::platform::rel(0x807D_59C0), // dEasyPairing_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_5AA8),
        crate::platform::rel(0x807D_58C4),
        crate::platform::rel(0x8061_4210),
        crate::platform::rel(0x8082_3D60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3DB0),
        crate::platform::rel(0x807D_59EC), // dEasyPairing_c::StateID_StartWait
        crate::platform::rel(0x807D_5AA8),
        crate::platform::rel(0x807D_58E8),
        crate::platform::rel(0x8061_4210),
        crate::platform::rel(0x8082_3DA0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3DF0),
        crate::platform::rel(0x807D_5A10), // dEasyPairing_c::StateID_keyWait
        crate::platform::rel(0x807D_5AA8),
        crate::platform::rel(0x807D_590C),
        crate::platform::rel(0x8061_4210),
        crate::platform::rel(0x8082_3DE0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3E30),
        crate::platform::rel(0x807D_5A30), // dEasyPairing_c::StateID_StopStartWait
        crate::platform::rel(0x807D_5AA8),
        crate::platform::rel(0x807D_5930),
        crate::platform::rel(0x8061_4210),
        crate::platform::rel(0x8082_3E20),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3E70),
        crate::platform::rel(0x807D_5A58), // dEasyPairing_c::StateID_StopEndWait
        crate::platform::rel(0x807D_5AA8),
        crate::platform::rel(0x807D_5954),
        crate::platform::rel(0x8061_4210),
        crate::platform::rel(0x8082_3E60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3EB0),
        crate::platform::rel(0x807D_5A7C), // dEasyPairing_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_5AA8),
        crate::platform::rel(0x807D_5978),
        crate::platform::rel(0x8061_4210),
        crate::platform::rel(0x8082_3EA0),
    );
}

/// Destroys one registered `dEasyPairing_c` state object.
///
/// # Original
/// `FUN_80614210`, `0x80614210`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80614210_FUN_80614210.c`.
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
pub unsafe fn destroy_pairing_state_80614210(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80613c40` at `0x80613C40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613c40_FUN_80613c40.c`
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
/// - Ghidra: `FUN_80613c40` at `0x80613C40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613c40_FUN_80613c40.c`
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
pub unsafe fn call_interface_slot_18_80613c40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80613c70` at `0x80613C70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613c70_FUN_80613c70.c`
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
/// - Ghidra: `FUN_80613c70` at `0x80613C70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80613c70_FUN_80613c70.c`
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
pub unsafe fn call_interface_slot_c_80613c70(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
