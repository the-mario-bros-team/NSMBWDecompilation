//! `dLetterWindow_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DLetterWindow};
use crate::game::layouts::LytPane;
use crate::game::layouts::{UirLetterWindowThis};


/// Constructs the screen whose interface context is `0x80824C40` in place.
///
/// Runs the actor base constructor, installs class vtable `0x807D8028`, builds
/// the layout at `+0xAC`, the interface group at `+0x70..+0x84`, and the NW4R
/// interface wrapper at `+0x88`. The class vtable is replaced by the derived
/// `0x807D8078`. The context `0x80824C40` is the first `dLetterWindow_c` state
/// descriptor, so the class is adjacent to that family.
///
/// # Original
/// `FUN_8061C560`, `0x8061C560`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061c560_FUN_8061c560.c`.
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
/// `+0x70..+0x88`, `+0xAC`, `+0x250` and `+0x251`.
///
/// # Safety
/// `actor` must point to at least `0x252` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// unknown:` and only the
/// shared descriptor context is inferred.
pub unsafe fn letter_window_construct(actor: usize) -> usize {
    let letter = DLetterWindow::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DLetterWindow::OFFSET_VPTR, crate::platform::rel(0x807D_8028));
    platform::write_u32(letter.state_mgr_addr() as usize, crate::platform::rel(0x807D_80A8));
    UiStateMgr::at(actor + DLetterWindow::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DLetterWindow::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_80D8));
    UiStateMgr::at(actor + DLetterWindow::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_80F0));
    UiStateMgr::at(actor + DLetterWindow::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DLetterWindow::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DLetterWindow::OFFSET_STATE_MGR + 0x18,
        actor + DLetterWindow::OFFSET_STATE_MGR + 0x4,
        actor + DLetterWindow::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_4C40u32)
    );
    platform::write_u32(letter.state_mgr_addr() as usize, crate::platform::rel(0x807D_8078));
    abi_call1!(0x800C_8950, actor + DLetterWindow::OFFSET_LAYOUT);
    letter.set_unk_250(0);
    letter.set_unk_251(0);
    actor
}

/// Releases an array element that owns no sub-object.
///
/// # Original
/// - Ghidra: `FUN_8061c660` at `0x8061c660` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061c660_FUN_8061c660.c`
///
/// # Arguments
/// * `element` - element pointer, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(element)` when `element != 0 && free > 0`.
///
/// # Safety
/// `element` must be null or a live heap block.
///
/// # Confidence
/// high - the guard and the free call are literal.
pub unsafe fn free_object_when_flagged_8061c660(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Releases an array element after destroying its `+0x18` sub-object.
///
/// # Original
/// - Ghidra: `FUN_8061c6a0` at `0x8061c6a0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061c6a0_FUN_8061c6a0.c`
///
/// # Arguments
/// * `element` - element pointer, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls the `+0x18` destructor `0x8015F9F0(element + 0x18, 0)` and, when
/// `free > 0`, `0x802B9280(element)`.
///
/// # Safety
/// `element` must be null or a live element whose `+0x18` sub-object is valid.
///
/// # Confidence
/// high - the two guards and both calls are literal.
pub unsafe fn destroy_member_then_free_when_flagged_8061c6a0(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x8015_F9F0, element + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Releases an array element after destroying its `+0x18` sub-object.
///
/// This is the second of the two identical variants in the family; the pair is
/// selected by the owning table, not by anything in the body.
///
/// # Original
/// - Ghidra: `FUN_8061c700` at `0x8061c700` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061c700_FUN_8061c700.c`
///
/// # Arguments
/// * `element` - element pointer, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(element + 0x18, 0)` and, when `free > 0`,
/// `0x802B9280(element)`.
///
/// # Safety
/// `element` must be null or a live element whose `+0x18` sub-object is valid.
///
/// # Confidence
/// high - the body is instruction-for-instruction the same as
/// [`destroy_member_then_free_when_flagged_8061c6a0`].
pub unsafe fn destroy_member_then_free_when_flagged_8061c700(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x8015_F9F0, element + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Loads the `letterWindow/letterWindow.arc` layout for `dLetterWindow_c`.
///
/// The layout lives at `+0xAC`. The brlyt is `letterWindow_00.brlyt`; the five
/// clip group `letterWindow_00_inWindow/inBtn/loopBtn/hitBtn/outWindow` is
/// bound as one block, the animation id is cached at `+0x244`, and the message
/// and line panes are written to `+0x248` and `+0x24C`.
///
/// # Original
/// - Ghidra: `FUN_8061c8a0` at `0x8061c8a0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061c8a0_FUN_8061c8a0.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, vtable word `+0xB4`.
///
/// # Returns
/// `true` when the archive loaded, `false` otherwise.
///
/// # Side effects
/// Calls `0x800C8CB0`, the layout virtual `+0x14`, `0x800C8FB0`,
/// `0x800C90F0`, `0x80007220`, `0x800C8EB0` and `0x800C8E40`; writes `+0x244`,
/// `+0x248` and `+0x24C`.
///
/// # Safety
/// `screen` must be a live `dLetterWindow_c` with an initialised layout.
///
/// # Confidence
/// high - the archive names, the clip count and every field offset are literal;
/// the class link is `// inferred:` from the constructor [`letter_window_construct`], which
/// installs this exact vtable family.
pub unsafe fn load_letter_window_layout_8061c8a0(screen: usize) -> bool {
    let letter = DLetterWindow::at(screen);
    let loaded = abi_call3!(0x800C_8CB0, screen + DLetterWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7FECu32), 0);
    if loaded != 0 {
        let function = ptr_at(ptr_at(screen + DLetterWindow::OFFSET_LAYOUT + 0x8) + 0x14);
        abi_call3!(function, screen + DLetterWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_800Cu32), 0);
        // unknown: 0x800C8FB0 binds the five-clip brlan block.
        abi_call3!(0x800C_8FB0, screen + DLetterWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7F88u32), 5);
        // unknown: 0x800C90F0 binds the window pane animations.
        abi_call4!(0x800C_90F0, screen + DLetterWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7FB4u32), crate::platform::rel(0x807C_6C80u32), 5);
        let animation = abi_call1!(0x8000_7220, screen + DLetterWindow::OFFSET_LAYOUT);
        letter.set_unk_244(animation);
        abi_call4!(0x800C_8EB0, screen + DLetterWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7FD8u32), screen + 0x248, 1);
        abi_call4!(0x800C_8E40, screen + DLetterWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_7FE8u32), screen + 0x24C, 1);
    }
    loaded != 0
}

/// Writes the letter text and starts the window loop clip.
///
/// The text row is chosen from `+0x254` through the table at `0x807C6C94`, but
/// becomes `0x3E` as soon as any of the player objects `1..3` is present
/// (`0x800B4710`). The text is written to the `+0x248` pane, the first clip is
/// started, the layout's visibility byte `+0xBB` bit 0 is set, the dirty byte
/// `+0x252` is set, and sound `0x7E` is played.
///
/// # Original
/// - Ghidra: `FUN_8061cae0` at `0x8061cae0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cae0_FUN_8061cae0.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, row `+0x254`,
///   message pane `+0x248`, interface handle `+0x244`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800CDC60`, `0x800B4710`, `0x800C9A60`, `0x800C92F0` and
/// `0x80195380`; writes the layout `+0xBB` byte and the screen `+0x252` flag.
///
/// # Safety
/// `screen` and its layout must be live.
///
/// # Confidence
/// medium - the loop bound, table, text call and sound id are literal; the
/// `+0x254` row meaning is `// inferred:` from the adjacent table.
pub unsafe fn letter_window_initialize_state_start_anime_end_wait(screen: usize) {
    let letter = DLetterWindow::at(screen);
    let token = call0_ret(0x800C_DC60);
    let row = letter.unk_254() as i32;
    let slot = crate::platform::rel(0x807C_6C94u32).wrapping_add(((row - 1) * 4) as u32) as usize;
    let mut value = platform::read_u32(slot);

    let mut player = 1u32;
    loop {
        // unknown: 0x800B4710 reports whether a player object is active.
        if abi_call1!(0x800B_4710, player) != 0 {
            value = 0x3E;
            break;
        }
        player += 1;
        if player >= 4 {
            break;
        }
    }

    abi_call5!(
        0x800C_9A60,
        letter.unk_248(),
        token,
        0,
        value,
        0
    );
    abi_call3!(0x800C_92F0, screen + DLetterWindow::OFFSET_LAYOUT, 0, 0);
    let handle = letter.unk_244() as usize;
    LytPane::at(handle as usize).set_flags_bb(LytPane::at(handle as usize).flags_bb() & 0xFE | 1);
    letter.set_unk_252(1);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7E, 1);
}

/// Transitions to `dLetterWindow_c::StateID_ButtonOnStageAnimeEndWait` when the
/// layout is idle.
///
/// # Original
/// - Ghidra: `FUN_8061cbd0` at `0x8061cbd0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cbd0_FUN_8061cbd0.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x80824CC0`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn letter_window_execute_state_start_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DLetterWindow::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DLetterWindow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4CC0));
    }
}

/// Starts the first letter-window clip and marks the screen dirty.
///
/// # Original
/// - Ghidra: `FUN_8061cc40` at `0x8061cc40` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cc40_FUN_8061cc40.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, flag `+0x252`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays clip `1` and sets `+0x252` to 1.
///
/// # Safety
/// The layout at `screen + 0xAC` must be live.
///
/// # Confidence
/// high - the clip id and the store are literal.
pub unsafe fn letter_window_initialize_state_button_on_stage_anime_end_wait(screen: usize) {
    let letter = DLetterWindow::at(screen);
    abi_call3!(0x800C_92F0, screen + DLetterWindow::OFFSET_LAYOUT, 1, 0);
    letter.set_unk_252(1);
}

/// Transitions to `dLetterWindow_c::StateID_ButtonInputWait` when the layout is
/// idle.
///
/// # Original
/// - Ghidra: `FUN_8061cc80` at `0x8061cc80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cc80_FUN_8061cc80.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x80824D00`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn letter_window_execute_state_button_on_stage_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DLetterWindow::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DLetterWindow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4D00));
    }
}

/// Stops the second clip and clears the screen's dirty flag.
///
/// # Original
/// - Ghidra: `FUN_8061cce0` at `0x8061cce0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cce0_FUN_8061cce0.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, flag `+0x252`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9380(layout, 2)` and clears `+0x252`.
///
/// # Safety
/// The layout at `screen + 0xAC` must be live.
///
/// # Confidence
/// high - the clip id and the store are literal.
pub unsafe fn letter_window_finalize_state_button_on_stage_anime_end_wait(screen: usize) {
    let letter = DLetterWindow::at(screen);
    abi_call2!(0x800C_9380, screen + DLetterWindow::OFFSET_LAYOUT, 2);
    letter.set_unk_252(0);
}

/// Transitions to `dLetterWindow_c::StateID_HitAnimeEndWait` when the global
/// view allocator can supply `0x900` bytes.
///
/// # Original
/// - Ghidra: `FUN_8061cd30` at `0x8061cd30` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cd30_FUN_8061cd30.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x20` on the global `0x8042A468` object with size
/// `0x900` and, on success, the interface virtual `+0x18` with descriptor
/// `0x80824D40`.
///
/// # Safety
/// The global allocator object and the screen interface must be live.
///
/// # Confidence
/// high - the allocator call, the size and the descriptor are literal.
pub unsafe fn letter_window_execute_state_button_input_wait(screen: usize) {
    let allocator = platform::read_u32(0x8042_A468) as usize;
    if vmethod1(allocator, 0x20, 0x900) != 0 {
        vmethod1(screen + DLetterWindow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4D40));
    }
}

/// Plays sound `0x79`, starts clip `2` and then clip `3`.
///
/// The two-step start re-arms the loop clip before the hit clip, which is why
/// the body calls both `0x800C9490` and `0x800C92F0`.
///
/// # Original
/// - Ghidra: `FUN_8061cdb0` at `0x8061cdb0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cdb0_FUN_8061cdb0.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, flag `+0x252`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80195380` (sound `0x79`), `0x800C9490` (clip `2`),
/// `0x800C92F0` (clip `3`) and sets `+0x252` to 1.
///
/// # Safety
/// The layout and the sound manager must be live.
///
/// # Confidence
/// high - all three ids and the store are literal.
pub unsafe fn letter_window_initialize_state_hit_anime_end_wait(screen: usize) {
    let letter = DLetterWindow::at(screen);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
    abi_call2!(0x800C_9490, screen + DLetterWindow::OFFSET_LAYOUT, 2);
    abi_call3!(0x800C_92F0, screen + DLetterWindow::OFFSET_LAYOUT, 3, 0);
    letter.set_unk_252(1);
}

/// Transitions to `dLetterWindow_c::StateID_ExitAnimeEndWait` when the layout
/// is idle.
///
/// # Original
/// - Ghidra: `FUN_8061ce10` at `0x8061ce10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061ce10_FUN_8061ce10.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x80824D80`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn letter_window_execute_state_hit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DLetterWindow::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DLetterWindow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4D80));
    }
}

/// Starts the fourth letter-window clip and marks the screen dirty.
///
/// # Original
/// - Ghidra: `FUN_8061ce80` at `0x8061ce80` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061ce80_FUN_8061ce80.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, flag `+0x252`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays clip `4` and sets `+0x252` to 1.
///
/// # Safety
/// The layout at `screen + 0xAC` must be live.
///
/// # Confidence
/// high - the clip id and the store are literal.
pub unsafe fn letter_window_initialize_state_exit_anime_end_wait(screen: usize) {
    let letter = DLetterWindow::at(screen);
    abi_call3!(0x800C_92F0, screen + DLetterWindow::OFFSET_LAYOUT, 4, 0);
    letter.set_unk_252(1);
}

/// Restarts the letter-window state at
/// `dLetterWindow_c::StateID_StartWait` when the layout is idle.
///
/// # Original
/// - Ghidra: `FUN_8061cec0` at `0x8061cec0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cec0_FUN_8061cec0.c`
///
/// # Arguments
/// * `screen` - `dLetterWindow_c` object; layout `+0xAC`, interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x80824C40`, the first
/// entry of the `dLetterWindow_c` table.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn letter_window_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DLetterWindow::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DLetterWindow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4C40));
    }
}


/// Registers the six `dLetterWindow_c` state descriptors.
///
/// The states are `StartWait`, `StartAnimeEndWait`,
/// `ButtonOnStageAnimeEndWait`, `ButtonInputWait`, `HitAnimeEndWait` and
/// `ExitAnimeEndWait`. All use the shared state vtable `0x807D8368` and the
/// destructor [`destroy_letter_window_state_8061d5c0`].
///
/// # Original
/// `FUN_8061d110`, `0x8061D110`, 1,200 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061d110_FUN_8061d110.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds six 0x30-byte descriptors from `0x80824C40` through `0x80824D80`
/// (stride 0x40) and pushes each registry node at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit.
pub unsafe fn register_letter_window_states_8061d110() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_4C40),
        crate::platform::rel(0x807D_8260), // dLetterWindow_c::StateID_StartWait
        crate::platform::rel(0x807D_8368),
        crate::platform::rel(0x807D_8188),
        crate::platform::rel(0x8061_D5C0),
        crate::platform::rel(0x8082_4C30),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4C80),
        crate::platform::rel(0x807D_8284), // dLetterWindow_c::StateID_StartAnimeEndWait
        crate::platform::rel(0x807D_8368),
        crate::platform::rel(0x807D_81AC),
        crate::platform::rel(0x8061_D5C0),
        crate::platform::rel(0x8082_4C70),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4CC0),
        crate::platform::rel(0x807D_82B0), // dLetterWindow_c::StateID_ButtonOnStageAnimeEndWait
        crate::platform::rel(0x807D_8368),
        crate::platform::rel(0x807D_81D0),
        crate::platform::rel(0x8061_D5C0),
        crate::platform::rel(0x8082_4CB0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4D00),
        crate::platform::rel(0x807D_82E4), // dLetterWindow_c::StateID_ButtonInputWait
        crate::platform::rel(0x807D_8368),
        crate::platform::rel(0x807D_81F4),
        crate::platform::rel(0x8061_D5C0),
        crate::platform::rel(0x8082_4CF0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4D40),
        crate::platform::rel(0x807D_8310), // dLetterWindow_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_8368),
        crate::platform::rel(0x807D_8218),
        crate::platform::rel(0x8061_D5C0),
        crate::platform::rel(0x8082_4D30),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4D80),
        crate::platform::rel(0x807D_833C), // dLetterWindow_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_8368),
        crate::platform::rel(0x807D_823C),
        crate::platform::rel(0x8061_D5C0),
        crate::platform::rel(0x8082_4D70),
    );
}

/// Destroys one registered `dLetterWindow_c` state object.
///
/// # Original
/// `FUN_8061d5c0`, `0x8061D5C0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061d5c0_FUN_8061d5c0.c`.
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
pub unsafe fn destroy_letter_window_state_8061d5c0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Links `node` into the list at `this` when its `vtable[0x0C]` test passes.
///
/// # Original
/// - Ghidra: `FUN_8061cf40` at `0x8061CF40` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061cf40_FUN_8061cf40.c`
///
/// # Arguments
/// * `this` - list head whose `+0x0C` word receives the node.
/// * `node` - candidate; its vtable slot `+0x0C` is called with the node.
///
/// # Returns
/// `this + 4` on success, `0` when the node rejects the link.
///
/// # Side effects
/// Writes `node` into `this+0x0C`; the virtual call is otherwise read-only here.
///
/// # Safety
/// `node` must point to a live object with a callable vtable slot `+0x0C`.
///
/// # Confidence
/// medium - the store and both returns are literal; the virtual slot's contract
/// (a zero means "accept") is fixed only by this body.
pub unsafe fn store_pointer_if_test_zero_8061cf40(this: usize, node: usize) -> u32 {
    let this_fields = UirLetterWindowThis::at(this);
    let vtable = ptr_at(node);
    if abi_call1!(ptr_at(vtable + 0x0C), node) == 0 {
        this_fields.set_unk_c(node as u32);
        (this + 4) as u32
    } else {
        0
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8061d0b0` at `0x8061D0B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d0b0_FUN_8061d0b0.c`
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
/// - Ghidra: `FUN_8061d0b0` at `0x8061D0B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d0b0_FUN_8061d0b0.c`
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
pub unsafe fn call_interface_slot_18_8061d0b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8061d0e0` at `0x8061D0E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d0e0_FUN_8061d0e0.c`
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
/// - Ghidra: `FUN_8061d0e0` at `0x8061D0E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d0e0_FUN_8061d0e0.c`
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
pub unsafe fn call_interface_slot_c_8061d0e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
