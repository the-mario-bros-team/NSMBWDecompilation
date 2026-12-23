//! `dEventOpeningTitle_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DEventOpeningTitle};
use crate::game::layouts::LytPane;


/// Constructs a `dEasyPairing_c` screen object in place.
///
/// Installs class vtable `0x807D5C40` at `+0x60`, builds the layout at `+0x70`
/// and the NW4R interface at `+0x220`, clears the bytes at `+0x274`/`+0x276`,
/// and replaces the interface vtable at `+0x208` with `0x807D5C90`.
///
/// # Original
/// `FUN_80614330`, `0x80614330`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/80614330_FUN_80614330.c`.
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
/// the adjacent `dEasyPairing_c` table.
pub unsafe fn event_opening_title_construct(actor: usize) -> usize {
    let event_opening_title = DEventOpeningTitle::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DEventOpeningTitle::OFFSET_VPTR, crate::platform::rel(0x807D_5C40));
    abi_call1!(0x800C_8950, actor + DEventOpeningTitle::OFFSET_LAYOUT);
    platform::write_u32(event_opening_title.state_mgr_addr() as usize, crate::platform::rel(0x807D_5CC0));
    UiStateMgr::at(actor + DEventOpeningTitle::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DEventOpeningTitle::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_5CF0));
    UiStateMgr::at(actor + DEventOpeningTitle::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_5D08));
    UiStateMgr::at(actor + DEventOpeningTitle::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DEventOpeningTitle::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DEventOpeningTitle::OFFSET_STATE_MGR + 0x18,
        actor + DEventOpeningTitle::OFFSET_STATE_MGR + 0x4,
        actor + DEventOpeningTitle::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_3EF0u32)
    );
    event_opening_title.set_unk_274(0);
    platform::write_u32(event_opening_title.state_mgr_addr() as usize, crate::platform::rel(0x807D_5C90));
    event_opening_title.set_unk_276(0);
    actor
}

// ---------------------------------------------------------------------------
// Opening-title tail (0x80614680..0x80614D40)
//
// `dEventOpeningTitle_c`: layout `+0x70` with its vtable word at `+0x78`,
// interface at `+0x208`, `T_E3verCheck` textbox at `+0x248`, animation pane at
// `+0x24C`, and the two latches `+0x275`/`+0x276`.
// ---------------------------------------------------------------------------

/// Loads `openingTitle/openingTitle.arc` with its animations and text panes.
///
/// # Original
/// - Ghidra: `FUN_80614680` at `0x80614680` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614680_FUN_80614680.c`
///
/// # Arguments
/// * `screen` - opening-title screen; layout `+0x70` with its vtable word at
///   `+0x78`.
///
/// # Returns
/// `true` when `0x800C8CC0` reported the archive as loaded.
///
/// # Side effects
/// Mounts `openingTitle/openingTitle.arc` (`0x807D5C00`) and
/// `openingTitle_US_00.brlyt` (`0x807D5C20`), binds the
/// `openingTitle_US_00_inTitle` animation group (`0x807D5B78`, 4 entries) and
/// the `A00_title` pane group (`0x807D5BA0` + table `0x807C6AE0`, 4 entries),
/// stores the animation in `+0x244`, binds `T_E3verCheck` (`0x807D5BC0`) into
/// `+0x248`, adds the `T_2009nintendo` (`0x807D5BD4`, header `0x807C6AF0`,
/// row `0x3E9`) and `T_Press_00` (`0x807D5BE4`, header `0x807C6AF4`, row
/// `0x32`) lines, and binds `N_proportionC_00` (`0x807D5BFC`) into `+0x24C`.
///
/// # Safety
/// `screen` and its layout must be live and the NW4R archive API available.
///
/// # Confidence
/// high - every string, count, table and store is literal.
pub unsafe fn event_opening_title_create_layout(screen: usize) -> bool {
    let event_opening_title = DEventOpeningTitle::at(screen);
    let loaded = abi_call2!(0x800C_8CC0, screen + DEventOpeningTitle::OFFSET_LAYOUT, crate::platform::rel(0x807D_5C00u32));
    if loaded != 0 {
        let load_layout = ptr_at(ptr_at(screen + DEventOpeningTitle::OFFSET_LAYOUT + 0x8) + 0x14);
        abi_call3!(load_layout, screen + DEventOpeningTitle::OFFSET_LAYOUT, crate::platform::rel(0x807D_5C20u32), 0);
        abi_call3!(0x800C_8FB0, screen + DEventOpeningTitle::OFFSET_LAYOUT, crate::platform::rel(0x807D_5B78u32), 4);
        abi_call4!(0x800C_90F0, screen + DEventOpeningTitle::OFFSET_LAYOUT, crate::platform::rel(0x807D_5BA0u32), crate::platform::rel(0x807C_6AE0u32), 4);
        let animation = abi_call1!(0x8000_7220, screen + DEventOpeningTitle::OFFSET_LAYOUT);
        event_opening_title.set_unk_244(animation);
        abi_call4!(0x800C_8EB0, screen + DEventOpeningTitle::OFFSET_LAYOUT, crate::platform::rel(0x807D_5BC0u32), screen + 0x248, 1);
        abi_call5!(
            0x800C_8F20,
            screen + DEventOpeningTitle::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_5BD4u32),
            crate::platform::rel(0x807C_6AF0u32),
            0x3E9,
            1
        );
        abi_call5!(
            0x800C_8F20,
            screen + DEventOpeningTitle::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_5BE4u32),
            crate::platform::rel(0x807C_6AF4u32),
            0x32,
            1
        );
        abi_call4!(0x800C_8D60, screen + DEventOpeningTitle::OFFSET_LAYOUT, crate::platform::rel(0x807D_5BFCu32), screen + 0x24C, 1);
    }
    loaded != 0
}

/// Reveals the title pane and rewinds the title layout.
///
/// # Original
/// - Ghidra: `FUN_80614a30` at `0x80614a30` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614a30_FUN_80614a30.c`
///
/// # Arguments
/// * `screen` - opening-title screen; layout `+0x70`, vtable word `+0x78`,
///   animation pane `+0x244`, latch `+0x275`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x275`, shows the `+0x244` pane, stops animations `3` and `1`
/// (`0x800C93D0`), finalises the current animation (`0x800C9560`), calls the
/// layout's virtual `+0x10` method, and starts animation `0`.
///
/// # Safety
/// `screen`, its layout and its animation pane must be live.
///
/// # Confidence
/// high - the call order and every animation index are literal.
pub unsafe fn event_opening_title_initialize_state_open_anime_end_wait(screen: usize) {
    let event_opening_title = DEventOpeningTitle::at(screen);
    event_opening_title.set_unk_275(1);
    let pane = event_opening_title.unk_244() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
    abi_call3!(0x800C_93D0, screen + DEventOpeningTitle::OFFSET_LAYOUT, 3, 0);
    abi_call1!(0x800C_9560, screen + DEventOpeningTitle::OFFSET_LAYOUT);
    // observed: vtable word is at +0x78 while `this` is +0x70.
    let stop = ptr_at(ptr_at(screen + DEventOpeningTitle::OFFSET_LAYOUT + 0x8) + 0x10);
    abi_call1!(stop, screen + DEventOpeningTitle::OFFSET_LAYOUT);
    abi_call3!(0x800C_93D0, screen + DEventOpeningTitle::OFFSET_LAYOUT, 1, 0);
    abi_call3!(0x800C_92F0, screen + DEventOpeningTitle::OFFSET_LAYOUT, 0, 0);
}

/// Advances the title screen when its layout is idle.
///
/// # Original
/// - Ghidra: `FUN_80614ac0` at `0x80614ac0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614ac0_FUN_80614ac0.c`
///
/// # Arguments
/// * `screen` - opening-title screen; layout `+0x70`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout is idle, dispatches descriptor `0x80823F70`.
///
/// # Safety
/// `screen`, its layout and its interface object must be live.
///
/// # Confidence
/// high - the guard, slot and descriptor are literal.
pub unsafe fn event_opening_title_execute_state_open_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DEventOpeningTitle::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DEventOpeningTitle::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3F70));
    }
}

/// Second title-screen idle gate, dispatching descriptor `0x80823FB0`.
///
/// # Original
/// - Ghidra: `FUN_80614b40` at `0x80614b40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614b40_FUN_80614b40.c`
///
/// # Arguments
/// * `screen` - opening-title screen; layout `+0x70`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout is idle, dispatches descriptor `0x80823FB0`.
///
/// # Safety
/// `screen`, its layout and its interface object must be live.
///
/// # Confidence
/// high - identical shape to [`event_opening_title_execute_state_open_anime_end_wait`] with another descriptor.
pub unsafe fn event_opening_title_execute_state_press_button_disp_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DEventOpeningTitle::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DEventOpeningTitle::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3FB0));
    }
}

/// Skips the title once the scene reached frame `0x2EE` and a pad probe fires.
///
/// # Original
/// - Ghidra: `FUN_80614bc0` at `0x80614bc0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614bc0_FUN_80614bc0.c`
///
/// # Arguments
/// * `screen` - opening-title screen; interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the scene word `0x80428730` equals `0x2EE` and the pad view at
/// `0x8042A468` reports mask `0x7F1F` (vtable `+0x20`), dispatches descriptor
/// `0x80823FF0`.
///
/// # Safety
/// The scene word, the pad view and the interface object must be live.
///
/// # Confidence
/// medium - the two guards and the descriptor are literal; `0x7F1F` is
/// `// inferred:` to be a button mask.
pub unsafe fn event_opening_title_execute_state_press_button_exit_wait(screen: usize) {
    if platform::read_u16(0x8042_8730) == 0x2EE {
        let view = platform::read_u32(0x8042_A468) as usize;
        if vmethod1(view, 0x20, 0x7F1F) != 0 {
            vmethod1(screen + DEventOpeningTitle::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3FF0));
        }
    }
}

/// Closes the title screen with sound cue `0x77` and the mode-`2` driver.
///
/// # Original
/// - Ghidra: `FUN_80614c50` at `0x80614c50` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614c50_FUN_80614c50.c`
///
/// # Arguments
/// * `screen` - opening-title screen; layout `+0x70`, latch `+0x276`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x276`, plays cue `0x77` through the sound manager `0x8042A488`
/// (`0x80195380`), sets layout flag `2`, starts animation `3`, and calls
/// `0x800B0DB0(0)`.
///
/// # Safety
/// `screen`, its layout and the sound manager must be live.
///
/// # Confidence
/// high - the cue, flags, animation index and call are literal.
pub unsafe fn event_opening_title_initialize_state_press_button_exit_anime_end_wait(screen: usize) {
    let event_opening_title = DEventOpeningTitle::at(screen);
    event_opening_title.set_unk_276(1);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x77, 1);
    abi_call2!(0x800C_9490, screen + DEventOpeningTitle::OFFSET_LAYOUT, 2);
    abi_call3!(0x800C_92F0, screen + DEventOpeningTitle::OFFSET_LAYOUT, 3, 0);
    // unknown: 0x800B0DB0 releases a scene-screen argument.
    abi_call1!(0x800B_0DB0, 0);
}

/// Leaves the title screen, either through the demo player or the normal path.
///
/// # Original
/// - Ghidra: `FUN_80614cc0` at `0x80614cc0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614cc0_FUN_80614cc0.c`
///
/// # Arguments
/// * `screen` - opening-title screen; layout `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In game mode `2` it waits for the layout to finish and then calls
/// `0x80102260(10, 0, 2, 5)` (a demo/attract-mode request). In any other mode
/// it calls [`info_clear_course_mode_bits`] with mask `0x10` and `0x801017D0(0, 0)`.
///
/// # Safety
/// `screen` and its layout must be live.
///
/// # Confidence
/// medium - the branch and both call sequences are literal; the meaning of
/// `0x80102260` is `// inferred:` from the game-mode word.
pub unsafe fn event_opening_title_execute_state_press_button_exit_anime_end_wait(screen: usize) {
    if platform::read_i32(0x8042_A204) != 2
        || abi_call2!(0x800C_9610, screen + DEventOpeningTitle::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0
    {
        if platform::read_i32(0x8042_A204) == 2 {
            abi_call4!(0x8010_2260, 10, 0, 2, 5);
        } else {
            info_clear_course_mode_bits(0x10);
            abi_call2!(0x8010_17D0, 0, 0);
        }
    }
}

/// Shows the `+0x208` interface wrapper when the singleton reports one entry.
///
/// The `+0x10` vtable slot of `[0x8042A440]` returns a count; when it is exactly
/// one the body calls `(+0x208)->vtable[0x18]` with the block `0x80823F30`.
///
/// # Original
/// - Ghidra: `FUN_806149a0` at `0x806149A0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806149a0_FUN_806149a0.c`
///
/// # Arguments
/// * `this` - screen object whose `+0x208` is the interface wrapper.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual `+0x18` call on `this+0x208`.
///
/// # Safety
/// `[0x8042A440]` and `this+0x208` must hold live objects with the used slots.
///
/// # Confidence
/// medium - the `cntlzw` pair is `count == 1`; the block address and slot are
/// literal, their meaning stays `// unknown:`.
pub unsafe fn event_opening_title_execute_state_wipe_out_end_wait(this: usize) {
    let event_opening_title = DEventOpeningTitle::at(this);
    let singleton = platform::read_u32(0x8042_A440) as usize;
    let vtable = ptr_at(singleton);
    let count = abi_call1!(ptr_at(vtable + 0x10), singleton) as i32;
    if count == 1 {
        let wrapper = event_opening_title.state_mgr_addr() as usize;
        let wrapper_vtable = ptr_at(wrapper);
        abi_call2!(ptr_at(wrapper_vtable + 0x18), wrapper, crate::platform::rel(0x8082_3F30u32));
    }
}

/// Frees the object when both the pointer and the size word are valid.
///
/// The twin of [`free_block_when_count_positive_80612c50`] on the same release helper.
///
/// # Original
/// - Ghidra: `FUN_80614430` at `0x80614430` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614430_FUN_80614430.c`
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
pub unsafe fn free_block_when_count_positive_80614430(this: usize, count: i32) -> u32 {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count as u32);
    }
    this as u32
}

/// Destroys the `+0x18` sub-object and optionally releases the object itself.
///
/// # Original
/// - Ghidra: `FUN_80614470` at `0x80614470` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614470_FUN_80614470.c`
///
/// # Arguments
/// * `this` - object with a destructible sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged (`mr r3,r30` before the epilogue).
///
/// # Side effects
/// Calls `0x8015_F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B_9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - the shape is identical to the already-translated [`destroy_member_then_free_when_flagged_806357e0`];
/// both guards (`cmpi cr0,3,r3,0`, `addic. r3,r3,24`, `cmpi cr0,31,r31,0`) and
/// both call targets were read from the raw words.
pub unsafe fn destroy_member_then_free_when_flagged_80614470(this: usize, free: i32) -> usize {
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

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_80614470`].
///
/// # Original
/// - Ghidra: `FUN_806144d0` at `0x806144D0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806144d0_FUN_806144d0.c`
///
/// # Arguments
/// * `this` - object with a destructible sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_80614470`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_80614470`].
///
/// # Confidence
/// high - the four extra bytes are a second, redundant null test
/// (`41820014 bc 12,2,0x80614508` on `r3`, already known non-zero at that
/// point); the observable behaviour is `destroy_member_then_free_when_flagged_80614470`'s. Both call targets are
/// literal.
pub unsafe fn destroy_member_then_free_when_flagged_806144d0(this: usize, free: i32) -> usize {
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

/// Dispatches the opening-title exit, either to the demo request or to the
/// normal scene hand-off.
///
/// The body is guarded by the "already left" byte `+0x276`. In game mode `2`
/// it first requires the frame counter `0x8042A200` to pass `0x384` (900) and
/// then branches on the sign of the demo word `0x8042A1F4`: a non-negative
/// value issues the demo request `0x80102260(8, 1, 2, 0)`. In mode `3` it
/// requires `0x8042A200 > 0x960` (2400) and issues `0x801017D0(0, 0)`. Any
/// other mode returns immediately.
///
/// # Original
/// - Ghidra: `FUN_806148f0` at `0x8061_48F0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806148f0_FUN_806148f0.c`
/// - The Ghidra export truncates with "bad instruction data"; the body below
///   is transcribed from the raw words `0x806148F0..0x8061497C`.
///
/// # Arguments
/// * `this` - `dEventOpeningTitle_c` object; `+0x276` is the exit latch
///   written by [`event_opening_title_initialize_state_press_button_exit_anime_end_wait`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the main.dol game-mode word `0x8042A204`, the counter `0x8042A200`
/// and the demo word `0x8042A1F4`; performs one tail call, either
/// `0x80102260` or `0x801017D0`.
///
/// # Safety
/// The three main.dol globals must be readable; the tail-call targets must be
/// the live scene-request routines (they are not entered here).
///
/// # Confidence
/// high - every load, comparison, rotate and both tail-call targets are literal
/// from the raw words. The rotated expression at `0x80614924..0x80614938`
/// reduces to the sign of `0x8042A1F4` (it yields `0` for a non-negative word
/// and `0xFFFFFFFD` for a negative one), which is reproduced exactly rather
/// than folded. The roles of `0x80102260`/`0x801017D0` are `// inferred:` from
/// the sibling [`event_opening_title_execute_state_press_button_exit_anime_end_wait`], which uses the same pair for its demo and
/// normal exits.
pub unsafe fn dispatch_title_exit_806148f0(this: usize) {
    let event_opening_title = DEventOpeningTitle::at(this);
    if event_opening_title.unk_276() != 0 {
        return;
    }
    let mode = platform::read_i32(0x8042_A204);
    if mode == 2 {
        if platform::read_u32(0x8042_A200) <= 0x384 {
            return;
        }
        let value = platform::read_u32(0x8042_A1F4);
        // observed: rlwinm r0,r3,30,0,1 / rlwinm r3,r3,1,31,31 / subf /
        // rlwinm r0,r0,2,0,31 / add. -- exact transcription of the raw words.
        let sign = value >> 31;
        let top = value.rotate_left(30) & 0xC000_0000;
        let residual = top.wrapping_sub(sign);
        let scaled = residual.rotate_left(2);
        if scaled.wrapping_add(sign) == 0 {
            abi_call4!(0x8010_2260, 8, 1, 2, 0);
        } else {
            abi_call2!(0x8010_17D0, 1, 0);
        }
    } else if mode == 3 {
        if platform::read_u32(0x8042_A200) <= 0x960 {
            return;
        }
        abi_call2!(0x8010_17D0, 0, 0);
    }
}


/// Registers the five `dEventOpeningTitle_c` state descriptors.
///
/// The states are `WipeOutEndWait`, `OpenAnimeEndWait`,
/// `PressButtonDispWait`, `PressButtonExitWait` and
/// `PressButtonExitAnimeEndWait`. All use the shared state vtable `0x807D5F58`
/// and the destructor [`destroy_title_state_80615340`].
///
/// # Original
/// `FUN_80614f40`, `0x80614F40`, 1,012 bytes,
/// `work/ghidra/rel-d_basesNP/export/80614f40_FUN_80614f40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds five 0x30-byte descriptors from `0x80823EF0` through `0x80823FF0`
/// (stride 0x40) and pushes each registry node at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit.
pub unsafe fn register_title_states_80614f40() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_3EF0),
        crate::platform::rel(0x807D_5E54), // dEventOpeningTitle_c::StateID_WipeOutEndWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5DA0),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3EE0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3F30),
        crate::platform::rel(0x807D_5E84), // dEventOpeningTitle_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5DC4),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3F20),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3F70),
        crate::platform::rel(0x807D_5EB4), // dEventOpeningTitle_c::StateID_PressButtonDispWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5DE8),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3F60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3FB0),
        crate::platform::rel(0x807D_5EE8), // dEventOpeningTitle_c::StateID_PressButtonExitWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5E0C),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3FA0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3FF0),
        crate::platform::rel(0x807D_5F1C), // dEventOpeningTitle_c::StateID_PressButtonExitAnimeEndWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5E30),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3FE0),
    );
}

/// Destroys one registered `dEventOpeningTitle_c` state object.
///
/// # Original
/// `FUN_80615340`, `0x80615340`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80615340_FUN_80615340.c`.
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
pub unsafe fn destroy_title_state_80615340(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80614ee0` at `0x80614EE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614ee0_FUN_80614ee0.c`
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
pub unsafe fn call_interface_slot_18_80614ee0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80614f10` at `0x80614F10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614f10_FUN_80614f10.c`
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
pub unsafe fn call_interface_slot_c_80614f10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
