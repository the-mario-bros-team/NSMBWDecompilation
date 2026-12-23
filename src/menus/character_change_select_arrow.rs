//! `dCharacterChangeSelectArrow_c`: 23 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DCharacterChangeSelectArrow, FBase};
use crate::game::layouts::LytPane;


// ---------------------------------------------------------------------------
// Character-change select: arrow state machine (0x80601380..0x80601590)
// ---------------------------------------------------------------------------

/// Advances the left/right arrow state from the layout's current animation.
///
/// If animation id `0xFFFFFFFF` is not finished, nothing happens. Otherwise the
/// function compares the layout's reported animation (`+0x264`) with the cached
/// value (`+0x260`) and moves the left (`+0x250`) or right (`+0x254`) arrow to
/// its next state, notifying state object `0x80822958` on each transition and
/// `0x80822998` when no transition matched.
///
/// # Original
/// `FUN_80601380`, `0x80601380`, 356 bytes,
/// `work/ghidra/rel-d_basesNP/export/80601380_FUN_80601380.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object (layout at `+0x70`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the NW4R layout routines `0x800C9610` and `0x800C9490`, writes the
/// arrow state words, and dispatches through the interface object at `+0x208`.
///
/// # Safety
/// `screen` must be a live select-screen object.
///
/// # Confidence
/// medium - states are explicit; the exact animation names are not recovered.
pub unsafe fn character_change_select_arrow_execute_state_hit_anime_end_wait(screen: usize) {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(screen);
    // unknown: 0x800C9610 queries an NW4R layout animation; 0xFFFFFFFF means
    // "any animation".
    if abi_call2!(0x800C_9610, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 0xFFFF_FFFF) != 0 {
        return;
    }

    let current = character_change_select_arrow.unk_264() as i32;
    if (character_change_select_arrow.unk_260() as i32) != current {
        character_change_select_arrow.set_unk_260(current as u32);

        if current == 1 {
            if (character_change_select_arrow.unk_250() as i32) == 2 {
                // unknown: 0x800C9490 starts an NW4R layout animation by index.
                abi_call2!(0x800C_9490, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 2);
                character_change_select_arrow.set_unk_250(3);
                vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2958));
                return;
            }
        } else if (character_change_select_arrow.unk_254() as i32) == 0 {
            character_change_select_arrow.set_unk_254(1);
            vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2958));
            return;
        }

        if current == 3 {
            if (character_change_select_arrow.unk_254() as i32) == 2 {
                abi_call2!(0x800C_9490, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 3);
                character_change_select_arrow.set_unk_254(3);
                vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2958));
                return;
            }
        } else if (character_change_select_arrow.unk_250() as i32) == 0 {
            character_change_select_arrow.set_unk_250(1);
            vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2958));
            return;
        }
    }

    vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2998));
}

/// Confirms the highlighted arrow choice and starts its out animation.
///
/// When the left arrow is in state 2 it becomes state 3 and, if the current
/// selection is below 3, plays layout animation 7. The right arrow does the
/// same with animation 6 when the selection is above 1. In both cases the
/// "dirty" byte at `+0x26A` is set.
///
/// # Original
/// `FUN_80601500`, `0x80601500`, 144 bytes,
/// `work/ghidra/rel-d_basesNP/export/80601500_FUN_80601500.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes arrow state words, calls `0x800C92F0` (unknown layout animation
/// start), and sets `screen + 0x26A`.
///
/// # Safety
/// `screen` must be a live select-screen object.
///
/// # Confidence
/// high - the short body is fully explicit.
pub unsafe fn character_change_select_arrow_initialize_state_exit_anime_end_wait(screen: usize) {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(screen);
    if (character_change_select_arrow.unk_250() as i32) == 2 {
        character_change_select_arrow.set_unk_250(3);
        if (character_change_select_arrow.unk_260() as i32) < 3 {
            abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 7, 0);
        }
    }
    if (character_change_select_arrow.unk_254() as i32) == 2 {
        character_change_select_arrow.set_unk_254(3);
        if (character_change_select_arrow.unk_260() as i32) > 1 {
            abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 6, 0);
        }
    }
    character_change_select_arrow.set_unk_26a(1);
}

/// Notifies the parent screen when the arrow layout has finished.
///
/// # Original
/// `FUN_80601590`, `0x80601590`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/80601590_FUN_80601590.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9640` (unknown layout query) and dispatches state object
/// `0x80822918` when it returns 0.
///
/// # Safety
/// `screen` must be a live select-screen object.
///
/// # Confidence
/// high - two explicit calls.
pub unsafe fn character_change_select_arrow_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2918));
    }
}

/// Starts the out animation of whichever select arrow is still in state 2.
///
/// The character-change select screen keeps the left arrow state at `+0x250`
/// and the right arrow state at `+0x254`; see [`character_change_select_arrow_initialize_state_exit_anime_end_wait`], which advances
/// the same two words.
///
/// # Original
/// - Ghidra: `FUN_80601210` at `0x80601210` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601210_FUN_80601210.c`
///
/// # Arguments
/// * `screen` - character-change select object (layout at `+0x70`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9380(screen + 0x70, 2)` and/or `0x800C9380(screen + 0x70, 3)`.
///
/// # Safety
/// `screen` must be a live select screen whose `+0x70` layout context exists.
///
/// # Confidence
/// high - the two `lwz 0x250/0x254` compares, the `li r4,2`/`li r4,3` and both
/// call displacements are literal; `0x800C9380` stays address-only.
pub unsafe fn character_change_select_arrow_initialize_state_exit_wait(screen: usize) {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(screen);
    if (character_change_select_arrow.unk_250() as i32) == 2 {
        // unknown: 0x800C9380 plays an NW4R layout entry animation by index.
        abi_call2!(0x800C_9380, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 2);
    }
    if (character_change_select_arrow.unk_254() as i32) == 2 {
        abi_call2!(0x800C_9380, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 3);
    }
}

/// Dispatches the select screen's exit descriptor once the arrow layout stops.
///
/// When the `+0x26B` byte is clear only the "select confirmed" descriptor
/// `0x80822_9D8` is dispatched, and only if the selection word `+0x258` is
/// non-zero. When `+0x26B` is set the layout is stopped first and the "cancel"
/// descriptor `0x80822_A18` is always dispatched.
///
/// # Original
/// - Ghidra: `FUN_80601270` at `0x80601270` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601270_FUN_80601270.c`
///
/// # Arguments
/// * `screen` - character-change select object: flag byte `+0x26B`, selection
///   word `+0x258`, layout at `+0x70`, interface object at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500(screen + 0x70)` on the set-flag path and dispatches slot
/// `+0x18` of the `+0x208` interface vtable with a descriptor address.
///
/// # Safety
/// `screen` must be a live select screen; `+0x208` must hold a live object with
/// a `+0x18` vtable slot.
///
/// # Confidence
/// high - both descriptors are built literally by `lis 0x8082` +
/// `addi 0x29D8`/`addi 0x2A18`, and the `bcctr` at `0x806012B0` closes the
/// set-flag path with the `b 0x806012DC` epilogue jump confirmed separately.
pub unsafe fn character_change_select_arrow_execute_state_exit_wait(screen: usize) {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(screen);
    if character_change_select_arrow.unk_26b() == 0 {
        if (character_change_select_arrow.unk_258() as i32) != 0 {
            vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_29D8));
        }
    } else {
        // unknown: 0x800C9500 stops the NW4R layout animation state.
        abi_call1!(0x800C_9500, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT);
        vmethod1(screen + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2A18));
    }
}

/// Finishes the select screen by playing the arrow out animation and latching
/// the dirty byte.
///
/// The selection word `+0x258` selects the animation pair: `2` stops arrow
/// animation `2` and starts `4`, `1` stops arrow animation `3` and starts `5`.
///
/// # Original
/// - Ghidra: `FUN_80601300` at `0x80601300` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601300_FUN_80601300.c`
///
/// # Arguments
/// * `screen` - character-change select object: selection word `+0x258`, layout
///   at `+0x70`, dirty byte `+0x26A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9490` and `0x800C92F0` on the layout, then writes
/// `screen + 0x26A = 1`.
///
/// # Safety
/// `screen` must be a live select screen whose `+0x70` layout context exists.
///
/// # Confidence
/// high - both state compares and all four animation indices are literal; the
/// `stb r0,0x26A(r31)` at `0x80601368` is the only store.
pub unsafe fn character_change_select_arrow_initialize_state_hit_anime_end_wait(screen: usize) {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(screen);
    if (character_change_select_arrow.unk_258() as i32) == 2 {
        // unknown: 0x800C9490 stops an NW4R layout animation by index.
        abi_call2!(0x800C_9490, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 2);
        // unknown: 0x800C92F0 starts an NW4R layout animation by index.
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 4, 0);
    }
    if (character_change_select_arrow.unk_258() as i32) == 1 {
        abi_call2!(0x800C_9490, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 3);
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 5, 0);
    }
    character_change_select_arrow.set_unk_26a(1);
}

/// Closes the character-change select interface once four named layout
/// animations are idle.
///
/// # Original
/// - Ghidra: `FUN_806010f0` at `0x8060_10F0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806010f0_FUN_806010f0.c`
///
/// # Arguments
/// * `this` - character-change select screen object; layout `+0x70` and
///   interface object at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Probes `0x800C9610(this+0x70, i)` for `i = 0, 1, 6, 7`; when all four
/// report idle it calls vtable slot `+0x18` of `this+0x208` with the
/// descriptor `0x8082_2998` (the "no transition matched" state used by
/// [`character_change_select_arrow_execute_state_hit_anime_end_wait`]).
///
/// # Safety
/// `this+0x70` must be a live layout handle and `+0x208` a live interface
/// object whose vtable has a valid `+0x18` slot.
///
/// # Confidence
/// high - the four probe indices, the short-circuit order and the descriptor
/// are literal; the descriptor's meaning is inferred from the sibling
/// [`character_change_select_arrow_execute_state_hit_anime_end_wait`].
pub unsafe fn character_change_select_arrow_execute_state_on_stage_anime_end_wait(this: usize) {
    // unknown: 0x800C9610 queries an NW4R layout animation; indices 0/1/6/7
    // are the four arrow animations this screen waits for.
    if abi_call2!(0x800C_9610, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 0) == 0
        && abi_call2!(0x800C_9610, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 1) == 0
        && abi_call2!(0x800C_9610, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 6) == 0
        && abi_call2!(0x800C_9610, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 7) == 0
    {
        vmethod1(this + DCharacterChangeSelectArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2998));
    }
}

/// Finishes the character-change select arrow intro and reveals the panes.
///
/// # Original
/// - Ghidra: `FUN_80601010` at `0x80601010` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601010_FUN_80601010.c`
///
/// # Arguments
/// * `screen` - character-change select object; animation container at `+0x70`,
///   pane handles at `+0x244`/`+0x248`/`+0x24C`, state words at
///   `+0x250`/`+0x254`, ready byte at `+0x26A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts arrow animations (`0x800C92F0`) `0`/`1` when the side state words
/// are `1`, `6`/`7` when they are `3`, sets bit `0` of each pane's `+0xBB`
/// byte, and sets `+0x26A` to `1`.
///
/// # Safety
/// `screen`, its animation container and the three pane objects must be live.
///
/// # Confidence
/// high - the two state tests, the four animation ids, the pane pointers and
/// the `(byte & 0xFE) | 1` stores are literal in the raw words.
pub unsafe fn character_change_select_arrow_initialize_state_on_stage_anime_end_wait(screen: usize) {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(screen);
    let left = character_change_select_arrow.unk_250() as i32;
    if left == 1 {
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 0, 0);
        let pane = character_change_select_arrow.unk_248() as usize;
        let bits = LytPane::at(pane as usize).flags_bb();
        LytPane::at(pane as usize).set_flags_bb((bits & 0xFE) | 1);
    } else if left == 3 {
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 6, 0);
    }

    let right = character_change_select_arrow.unk_254() as i32;
    if right == 1 {
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 1, 0);
        let pane = character_change_select_arrow.unk_24c() as usize;
        let bits = LytPane::at(pane as usize).flags_bb();
        LytPane::at(pane as usize).set_flags_bb((bits & 0xFE) | 1);
    } else if right == 3 {
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectArrow::OFFSET_LAYOUT, 7, 0);
    }

    let base = character_change_select_arrow.unk_244() as usize;
    let bits = LytPane::at(base as usize).flags_bb();
    LytPane::at(base as usize).set_flags_bb((bits & 0xFE) | 1);
    character_change_select_arrow.set_unk_26a(1);
}


// ---------------------------------------------------------------------------
// Wave 15: remaining menu/scene state tables and their lifecycles
// ---------------------------------------------------------------------------

/// Registers the five `dCharacterChangeSelectArrow_c` state descriptors.
///
/// The arrow sub-screen is hidden and re-shown during the character-change
/// select flow; the five states are `OnStageWait`, `OnStageAnimeEndWait`,
/// `ExitWait`, `HitAnimeEndWait` and `ExitAnimeEndWait`. All use the shared
/// state vtable `0x807D1230` and the destructor [`destroy_arrow_state_object_80601be0`].
///
/// # Original
/// `FUN_806017e0`, `0x806017E0`, 1,012 bytes,
/// `work/ghidra/rel-d_basesNP/export/806017e0_FUN_806017e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 5 0x30-byte descriptors from `0x80822918` through
/// `0x80822A18` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable
/// are explicit.
pub unsafe fn register_arrow_state_descs_806017e0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_2918),
        crate::platform::rel(0x807D_111C), // dCharacterChangeSelectArrow_c::StateID_OnStageWait
        crate::platform::rel(0x807D_1230),
        crate::platform::rel(0x807D_1068),
        crate::platform::rel(0x8060_1BE0),
        crate::platform::rel(0x8082_2908),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2958),
        crate::platform::rel(0x807D_1150), // dCharacterChangeSelectArrow_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807D_1230),
        crate::platform::rel(0x807D_108C),
        crate::platform::rel(0x8060_1BE0),
        crate::platform::rel(0x8082_2948),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2998),
        crate::platform::rel(0x807D_1190), // dCharacterChangeSelectArrow_c::StateID_ExitWait
        crate::platform::rel(0x807D_1230),
        crate::platform::rel(0x807D_10B0),
        crate::platform::rel(0x8060_1BE0),
        crate::platform::rel(0x8082_2988),
    );
    register_state_desc(
        crate::platform::rel(0x8082_29D8),
        crate::platform::rel(0x807D_11C0), // dCharacterChangeSelectArrow_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_1230),
        crate::platform::rel(0x807D_10D4),
        crate::platform::rel(0x8060_1BE0),
        crate::platform::rel(0x8082_29C8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2A18),
        crate::platform::rel(0x807D_11F8), // dCharacterChangeSelectArrow_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_1230),
        crate::platform::rel(0x807D_10F8),
        crate::platform::rel(0x8060_1BE0),
        crate::platform::rel(0x8082_2A08),
    );
}

/// Destroys one registered `dCharacterChangeSelectArrow_c` state object.
///
/// # Original
/// `FUN_80601be0`, `0x80601BE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80601be0_FUN_80601be0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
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
pub unsafe fn destroy_arrow_state_object_80601be0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Fifth release-only wrapper of the same family.
///
/// # Original
/// - Ghidra: `FUN_80601d10` at `0x80601D10` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601d10_FUN_80601d10.c`
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the calling allocator.
///
/// # Confidence
/// high - identical to [`free_block_when_count_positive_80600a90`] except the `bl` displacement
/// (`0x4BCB754D`).
pub unsafe fn free_object_when_flagged_80601d10(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80601780` at `0x80601780` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601780_FUN_80601780.c`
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
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole body.
pub unsafe fn call_interface_slot_18_80601780(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806017b0` at `0x806017B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806017b0_FUN_806017b0.c`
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
pub unsafe fn call_interface_slot_c_806017b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}


/// Constructs the character-change select screen that owns the arrow family.
///
/// Runs the actor base constructor, installs class vtable `0x807D0F08`, builds
/// the layout at `+0x70`, the interface group at `+0x208..+0x21C`, and the NW4R
/// interface wrapper at `+0x220`. The interface context is `0x80822918`, the
/// first `dCharacterChangeSelectArrow_c` state descriptor. `+0x25C` receives
/// the low four bits of the object id at `+0x04`.
///
/// # Original
/// `FUN_80600890`, `0x80600890`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600890_FUN_80600890.c`.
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
/// `+0x208..+0x220`, `+0x25C` and `+0x268`.
///
/// # Safety
/// `actor` must point to at least `0x269` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the shared arrow descriptor context.
pub unsafe fn construct_char_change_select_80600890(actor: usize) -> usize {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(actor);
    let fbase = FBase::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DCharacterChangeSelectArrow::OFFSET_VPTR, crate::platform::rel(0x807D_0F08));
    abi_call1!(0x800C_8950, actor + DCharacterChangeSelectArrow::OFFSET_LAYOUT);
    platform::write_u32(character_change_select_arrow.state_mgr_addr() as usize, crate::platform::rel(0x807D_0F88));
    UiStateMgr::at(actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_0FB8));
    UiStateMgr::at(actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_0FD0));
    UiStateMgr::at(actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR + 0x18,
        actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR + 0x4,
        actor + DCharacterChangeSelectArrow::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_2918u32)
    );
    platform::write_u32(character_change_select_arrow.state_mgr_addr() as usize, crate::platform::rel(0x807D_0F58));
    character_change_select_arrow.set_unk_268(0);
    character_change_select_arrow.set_unk_25c(fbase.params() & 0x0F);
    actor
}

/// Conditionally frees an object and returns it (delete wrapper 1 of 5).
///
/// When `this` is non-null and `count` is positive it calls
/// `0x802B9280(this, count)`. The pointer is returned either way.
///
/// # Original
/// - Ghidra: `FUN_80600990` at `0x80600990` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600990_FUN_80600990.c`
///
/// # Arguments
/// * `this` - object to free; may be null.
/// * `count` - element count passed through to the free entry.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// At most one free call.
///
/// # Safety
/// `this` must be null or an allocation owned by this allocator.
///
/// # Confidence
/// high - the two guards, the call and the `mr r3,r31` return are literal; the
/// callee is the same `0x802B9280` free entry used by [`delete_state_80681480`].
pub unsafe fn free_block_when_count_positive_80600990(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        // unknown: 0x802B9280(this, count) frees the allocation.
        abi_call2!(0x802B_9280, this, count as u32);
    }
    this
}

/// Conditionally frees an object and returns it (delete wrapper 2 of 5).
///
/// Byte-identical to [`free_block_when_count_positive_80600990`] apart from the relocated branch word.
///
/// # Original
/// - Ghidra: `FUN_806009d0` at `0x806009D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806009d0_FUN_806009d0.c`
///
/// # Arguments
/// * `this` - object to free; may be null.
/// * `count` - element count passed through to the free entry.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// At most one free call.
///
/// # Safety
/// `this` must be null or an allocation owned by this allocator.
///
/// # Confidence
/// high - instruction-identical to [`free_block_when_count_positive_80600990`].
pub unsafe fn free_block_when_count_positive_806009d0(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count as u32);
    }
    this
}

/// Conditionally frees an object and returns it (delete wrapper 3 of 5).
///
/// Byte-identical to [`free_block_when_count_positive_80600990`] apart from the relocated branch word.
///
/// # Original
/// - Ghidra: `FUN_80600a10` at `0x80600A10` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600a10_FUN_80600a10.c`
///
/// # Arguments
/// * `this` - object to free; may be null.
/// * `count` - element count passed through to the free entry.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// At most one free call.
///
/// # Safety
/// `this` must be null or an allocation owned by this allocator.
///
/// # Confidence
/// high - instruction-identical to [`free_block_when_count_positive_80600990`].
pub unsafe fn free_block_when_count_positive_80600a10(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count as u32);
    }
    this
}

/// Conditionally frees an object and returns it (delete wrapper 4 of 5).
///
/// Byte-identical to [`free_block_when_count_positive_80600990`] apart from the relocated branch word.
///
/// # Original
/// - Ghidra: `FUN_80600a50` at `0x80600A50` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600a50_FUN_80600a50.c`
///
/// # Arguments
/// * `this` - object to free; may be null.
/// * `count` - element count passed through to the free entry.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// At most one free call.
///
/// # Safety
/// `this` must be null or an allocation owned by this allocator.
///
/// # Confidence
/// high - instruction-identical to [`free_block_when_count_positive_80600990`].
pub unsafe fn free_block_when_count_positive_80600a50(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count as u32);
    }
    this
}

/// Conditionally frees an object and returns it (delete wrapper 5 of 5).
///
/// Byte-identical to [`free_block_when_count_positive_80600990`] apart from the relocated branch word.
///
/// # Original
/// - Ghidra: `FUN_80600a90` at `0x80600A90` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600a90_FUN_80600a90.c`
///
/// # Arguments
/// * `this` - object to free; may be null.
/// * `count` - element count passed through to the free entry.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// At most one free call.
///
/// # Safety
/// `this` must be null or an allocation owned by this allocator.
///
/// # Confidence
/// high - instruction-identical to [`free_block_when_count_positive_80600990`].
pub unsafe fn free_block_when_count_positive_80600a90(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count as u32);
    }
    this
}

/// Fourth release-only wrapper, registered in the `0x807D0FC0` table block.
///
/// # Original
/// - Ghidra: `FUN_80600ad0` at `0x80600AD0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600ad0_FUN_80600ad0.c`
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the calling allocator.
///
/// # Confidence
/// high - identical to [`free_block_when_count_positive_80600a90`] except the `bl` displacement
/// (`0x4BCB878D`); the data word at `0x807D0FC0` opens the record
/// `{0x80600AD0, 0x80601610, 0x80601670, 0}`.
pub unsafe fn free_object_when_flagged_80600ad0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the embedded member at `+0x18`, then optionally releases the block.
///
/// Belongs to the same registration family as the release-only wrappers
/// [`free_block_when_count_positive_80600990`]..[`free_object_when_flagged_80600ad0`]; unlike those it first runs the `+0x18`
/// sub-object teardown.
///
/// # Original
/// - Ghidra: `FUN_80600b10` at `0x80600B10` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600b10_FUN_80600b10.c`
///
/// # Arguments
/// * `this` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged (the epilogue reloads `r3` from `r30`).
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// high - both guards, both call targets and the `li r4,0` are literal in the
/// raw words at `0x80600B18..0x80600B50`.
pub unsafe fn destroy_arrow_member_block_80600b10(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: `addic. r3,r3,24` only null-checks `this + 0x18`, which can
        // only fail when the whole object is the null page; the call always runs.
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Second copy of [`destroy_arrow_member_block_80600b10`] with a redundant outer null test.
///
/// The raw body repeats the `this != 0` compare (`0x80600B90`, `0x80600B94`)
/// before the `addic.`; the extra compare is the only difference, and it is
/// what makes the body 100 bytes instead of 96.
///
/// # Original
/// - Ghidra: `FUN_80600b70` at `0x80600B70` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600b70_FUN_80600b70.c`
///
/// # Arguments
/// * `this` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// high - the same instruction sequence as [`destroy_arrow_member_block_80600b10`] plus the duplicate
/// `cmpi cr0,3,r3,0`.
pub unsafe fn destroy_member_then_free_when_flagged_80600b70(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Mounts `charaChangeSelectArrow_02.brlyt` and binds the four arrow
/// animations, the two arrow panes and the two pane-animation groups.
///
/// # Original
/// - Ghidra: `FUN_80600d40` at `0x8060_0D40` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80600d40_FUN_80600d40.c`
///
/// # Arguments
/// * `this` - character-change select arrow object; archive latch `+0xF4`,
///   layout `+0x70` with its vtable word at `+0x78`, animation handle `+0x244`
///   and pane array `+0x248`.
///
/// # Returns
/// `true` when `+0xF4` is non-zero; `false` otherwise (the whole load is
/// skipped and the raw words return `0`).
///
/// # Side effects
/// Calls vtable slot `+0x14` of `*(this+0x78)` with
/// `charaChangeSelectArrow_02.brlyt` (`0x807D_0EE8`); binds the four
/// `*_inArrow`/`_loopArrow`/`_hitArrow`/`_outArrow` `.brlan` pointers through
/// the table at `0x807D_0E80` (count 4); binds the `A00_arrowR`/`A01_arrowL`
/// pane table at `0x807D_0EA8` with header `0x807C_6620` (count 8); stores the
/// returned animation in `+0x244`; binds the `P_arrowR_00`/`P_arrowL_01` table
/// at `0x807D_0EE0` (count 2) into `+0x248`.
///
/// # Safety
/// `this` must be live and the layout at `+0x70` plus the vtable word at
/// `+0x78` must be initialised.
///
/// # Confidence
/// high - the guard, every string table, both counts and all five call targets
/// are literal in the raw words; the `+0x14` slot is the same layout loader
/// used by [`event_opening_title_create_layout`].
pub unsafe fn mount_arrow_layout_80600d40(this: usize) -> bool {
    let character_change_select_arrow = DCharacterChangeSelectArrow::at(this);
    if character_change_select_arrow.layout().resource_accessor() == 0 {
        return false;
    }
    // observed: `lwz r12,0x78(r3)` + `lwz r12,0x14(r12)` + `bcctr`; the vtable
    // word lives at `+0x78`, not at offset 0, so the slot is loaded by hand.
    let load_layout = ptr_at(ptr_at(this + DCharacterChangeSelectArrow::OFFSET_LAYOUT + 0x8) + 0x14);
    abi_call3!(load_layout, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_0EE8u32), 0);
    abi_call3!(0x800C_8FB0, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_0E80u32), 4);
    abi_call4!(0x800C_90F0, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_0EA8u32), crate::platform::rel(0x807C_6620u32), 8);
    let animation = abi_call1!(0x8000_7220, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT);
    character_change_select_arrow.set_unk_244(animation);
    abi_call4!(0x800C_8E40, this + DCharacterChangeSelectArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_0EE0u32), this + 0x248, 2);
    true
}
