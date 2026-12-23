//! `dCharacterChangeSelectBase_c`: 44 functions.
//!
//! Moved from `src/game/bases.rs`, `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_bases::*;

/// The functions that came from `src/game/bases.rs`.
mod from_bases {
    use crate::game::layouts::{CharacterChangeSelectBaseCharactersArray, CharacterChangeSelectBaseChosenArray, CharacterChangeSelectBaseChosenArrayI32, CharacterChangeSelectBaseChosenArrayI324, CharacterChangeSelectBaseStatesArray, CharacterChangeSelectBaseUnk284Array, CharacterChangeSelectBaseUnk284ArrayI32};
    use crate::game::layouts::{CharacterChangeSelectBaseRow4};
    use crate::game::layouts::{UiStateMgr};
    use crate::game::bases::*;
    use crate::game::layouts::{DCharacterChangeSelectBase, FBase, LytPane};
    use crate::game::layouts::{CharacterSelectContents, CharacterSelectModel, CharacterSelectPreview};
    use crate::game::layouts::{CharacterSelectPositions};
    use crate::game::layouts::{UirCharacterChangeSelectBasePlayer2, UirCharacterChangeSelectBaseRecord};


/// Constructs the character-change select screen object.
///
/// Installs the primary vtable at `+0x60`, constructs the NW4R layout at
/// `+0x90`, installs the interface vtables at `+0x228..+0x234`, stores the
/// self pointer, and builds the two embedded helper objects at `+0x240` and
/// `+0x2A4`.
///
/// # Original
/// `FUN_80601D80`, `0x80601D80`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/80601d80_FUN_80601d80.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `object` - newly allocated `0x2F4`-byte object (see [`d_character_change_select_base_c_class_init`]).
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Writes vtables and fields, calls the base constructor `0x8006C420`, the
/// NW4R layout constructor `0x800C8950`, the helper constructor `0x8015FC90`,
/// and the array constructor `0x802DC9A0`.
///
/// # Safety
/// `object` must be writable for `0x2F4` bytes and zero-initialised enough for
/// the constructors.
///
/// # Confidence
/// high - all stores and calls are visible; vtable addresses are raw data
/// pointers.
pub unsafe fn character_change_select_base_construct(object: usize) -> usize {
    let character_change_select_base = DCharacterChangeSelectBase::at(object);
    let fbase = FBase::at(object);
    abi_call1!(0x8006_C420, object);
    platform::write_u32(object + DCharacterChangeSelectBase::OFFSET_VPTR, crate::platform::rel(0x807D_1430));

    abi_call1!(0x800C_8950, object + DCharacterChangeSelectBase::OFFSET_LAYOUT);

    platform::write_u32(character_change_select_base.state_mgr_addr() as usize, crate::platform::rel(0x807D_14B0));
    UiStateMgr::at(object + DCharacterChangeSelectBase::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(object + DCharacterChangeSelectBase::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_14E0));
    UiStateMgr::at(object + DCharacterChangeSelectBase::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_14F8));
    UiStateMgr::at(object + DCharacterChangeSelectBase::OFFSET_STATE_MGR).set_unk_10( object as u32);
    UiStateMgr::at(object + DCharacterChangeSelectBase::OFFSET_STATE_MGR).set_unk_14( 0);

    // unknown: 0x8015FC90 constructs a helper object from two interface
    // pointers and the shared context at 0x80822A58.
    abi_call4!(
        0x8015_FC90,
        object + DCharacterChangeSelectBase::OFFSET_STATE_MGR + 0x18,
        object + DCharacterChangeSelectBase::OFFSET_STATE_MGR + 0x4,
        object + DCharacterChangeSelectBase::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_2A58u32),
    );

    platform::write_u32(character_change_select_base.state_mgr_addr() as usize, crate::platform::rel(0x807D_1480));
    character_change_select_base.set_unk_294(0);

    // unknown: 0x802DC9A0 constructs a 12-element array of 4-byte elements;
    // the callbacks are 0x80601E60 and 0x80601CD0.
    abi_call5!(
        0x802D_C9A0,
        object + 0x2A4,
        crate::platform::rel(0x8060_1E60u32),
        crate::platform::rel(0x8060_1CD0u32),
        0x0C,
        4,
    );

    let flags = fbase.params() & 0xF;
    character_change_select_base.set_unk_2dc(flags);
    object
}

/// Loads the character-change select layout and binds its widgets.
///
/// # Original
/// `FUN_80602160`, `0x80602160`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602160_FUN_80602160.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// `true` when the load flag at `+0x114` is set, `false` otherwise.
///
/// # Side effects
/// Calls a virtual function on `screen + 0x90` (vtable reached through
/// `+0x98`), then `0x800C8FB0`, `0x800C90F0`, `0x800C8D60`, and `0x80007220`
/// to install the layout, bind button animations/widgets, and fetch the
/// animation id into `+0x264`.
///
/// # Safety
/// `screen` must be a live select-screen with an initialised interface object.
///
/// # Confidence
/// high - the call sequence and field offsets are explicit.
pub unsafe fn load_char_select_layout_80602160(screen: usize) -> bool {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let active = character_change_select_base.layout().resource_accessor() != 0;
    if active {
        // observed: vtable lives at [screen+0x98] but `this` is screen+0x90.
        let function = ptr_at(ptr_at(screen + DCharacterChangeSelectBase::OFFSET_LAYOUT + 0x8) + 0x14);
        abi_call3!(function, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_1408u32), 0);

        // unknown: 0x800C8FB0 binds/replaces an NW4R layout resource.
        abi_call3!(0x800C_8FB0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_1354u32), 5);
        // unknown: 0x800C90F0 binds an animation to a pane; 0x807C6658 is a
        // shared animation table.
        abi_call4!(0x800C_90F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_1380u32), crate::platform::rel(0x807C_6658u32), 5);

        // unknown: 0x80007220 reads the current animation id.
        let animation = abi_call1!(0x8000_7220, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT);
        character_change_select_base.set_unk_264(animation);

        // unknown: 0x800C8D60 binds a widget and writes its handle to +0x268.
        abi_call4!(
            0x800C_8D60,
            screen + DCharacterChangeSelectBase::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_13F0u32),
            screen + 0x268,
            6,
        );
    }
    active
}

// ---------------------------------------------------------------------------
// Character-change select: slot choice (0x806023C0..0x80602A10)
// ---------------------------------------------------------------------------

/// Clears the currently selected player slot.
///
/// The slot id at `+0x2D8` is searched in the four-entry chosen-slot array at
/// `[+0x284]`; the matching entry is replaced by `0xFFFFFFFF`. If the slot id is
/// non-negative, the corresponding actor is hidden (`+0xBB` bit 0) and the
/// player manager's fields `+0x24C` and `+0x234` are reset from `+0x2EC`.
/// Finally `+0x2D8` becomes `0xFFFFFFFF`, unless the global game-mode word
/// `0x80428732` equals 3.
///
/// # Original
/// `FUN_806023C0`, `0x806023C0`, 152 bytes,
/// `work/ghidra/rel-d_basesNP/export/806023c0_FUN_806023c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the chosen-slot array, an actor visibility byte, and player-manager
/// fields; may leave `+0x2D8` unchanged in game mode 3.
///
/// # Safety
/// `screen` and the pointers at `+0x7C`/`+0x284` must be valid.
///
/// # Confidence
/// high - every branch and store is visible.
pub unsafe fn character_change_select_base_clear_player_no(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let selected = character_change_select_base.unk_2d8() as i32;
    let chosen = character_change_select_base.unk_284() as usize;

    let mut index = 0usize;
    let mut offset = 0usize;
    let mut remaining = 4;
    while remaining != 0 {
        if selected == CharacterChangeSelectBaseChosenArrayI32::at(chosen).unk_0(offset as usize) {
            CharacterChangeSelectBaseChosenArray::at(chosen).set_unk_0(index as usize, 0xFFFF_FFFF);
            break;
        }
        offset += 4;
        index += 1;
        remaining -= 1;
    }

    if selected >= 0 {
        let manager = character_change_select_base.unk_7c() as usize;
        let contents = CharacterSelectContents::at(manager);
        let actor = CharacterChangeSelectBaseRow4::at(manager + selected as usize * 4).unk_20c() as usize;
        let flags = LytPane::at(actor as usize).flags_bb();
        LytPane::at(actor as usize).set_flags_bb(flags & 0xFE);

        let saved = character_change_select_base.unk_2ec();
        contents.set_unk_24c(0);
        contents.set_unk_234(saved);
    }

    // observed: game mode 3 keeps the selection index for the caller.
    if platform::read_u16(0x8042_8732) as u32 == 3 {
        return;
    }
    character_change_select_base.set_unk_2d8(0xFFFF_FFFF);
}

/// Picks the first free player slot, or validates the current one.
///
/// When no slot is selected (`+0x2D8 < 0`) it scans the four players in the
/// main.dol table `0x8042A028`; each player must be present (virtual `+0x10`
/// against class `0x80371870`) and not already chosen. The first free slot is
/// recorded in the chosen array and selected. If a slot is already selected it
/// is validated and, when its player disappeared, removed from the array and
/// cleared via [`character_change_select_base_clear_player_no`].
///
/// # Original
/// `FUN_80602460`, `0x80602460`, 404 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602460_FUN_80602460.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object. Ghidra lost this argument after the
///   `0x802DCD70` register-save thunk; it is the incoming `r3`.
///
/// # Returns
/// `1` when a slot was chosen or cleared, `0` otherwise.
///
/// # Side effects
/// Reads the player table, calls virtual methods, writes the chosen-slot array
/// and the selection index.
///
/// # Safety
/// The main.dol player table must be initialised; `screen` must be valid.
///
/// # Confidence
/// medium - slot-array semantics are inferred; the control flow is explicit.
pub unsafe fn character_change_select_base_update_remocon(screen: usize) -> u32 {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    // observed: 0x802DCD70 is a compiler save-register thunk, not a getter.
    let selected = character_change_select_base.unk_2d8() as i32;

    if selected < 0 {
        let mut index = 0usize;
        while index < 4 {
            let player = player_actor(index);
            if vmethod1(player, 0x10, 0x8037_1870) != 0 {
                let chosen = character_change_select_base.unk_284() as usize;

                // observed: the unrolled C compares `index` with all four
                // chosen entries; 4 means "not present".
                let mut position = 4u32;
                for slot in 0..4 {
                    if index as i32 == CharacterChangeSelectBaseChosenArrayI324::at(chosen).unk_0(slot as usize) {
                        position = slot as u32;
                        break;
                    }
                }

                if position > 3 {
                    let mut free_offset = 0usize;
                    let mut free_index = 0usize;
                    let mut remaining = 4;
                    loop {
                        if CharacterChangeSelectBaseUnk284ArrayI32::at(character_change_select_base.unk_284() as usize).unk_0(free_offset as usize) < 0
                        {
                            CharacterChangeSelectBaseUnk284Array::at(character_change_select_base.unk_284() as usize).set_unk_0(free_index as usize, index as u32);
                            character_change_select_base.set_unk_2d8(index as u32);
                            return 1;
                        }
                        free_offset += 4;
                        free_index += 1;
                        remaining -= 1;
                        if remaining == 0 {
                            break;
                        }
                    }
                }
            }
            index += 1;
        }
        return 0;
    }

    let slot_index = selected as usize;
    let player = player_actor(slot_index);
    if vmethod1(player, 0x10, 0x8037_1870) == 0 {
        let slots = character_change_select_base.unk_280() as usize;
        platform::write_u32(slots + slot_index * 4, 0);
        character_change_select_base_clear_player_no(screen);
        return 1;
    }
    0
}

/// Tests whether another player already uses the same character id in a
/// "ready" slot.
///
/// # Original
/// `FUN_80602600`, `0x80602600`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602600_FUN_80602600.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
/// * `character` - character id to search for.
///
/// # Returns
/// `true` when a slot other than `+0x2D8` has state 3 at `[+0x280]` and the
/// same character id at `[+0x28C]`.
///
/// # Side effects
/// None (reads only).
///
/// # Safety
/// The four-entry arrays at `+0x280` and `+0x28C` must be readable.
///
/// # Confidence
/// high - the four comparisons are fully explicit.
pub unsafe fn character_change_select_base_is_character_locked(screen: usize, character: i32) -> bool {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let states = character_change_select_base.unk_280() as usize;
    let characters = character_change_select_base.unk_28c() as usize;
    let selected = character_change_select_base.unk_2d8() as i32;

    for slot in 0..4 {
        if selected != slot as i32
            && CharacterChangeSelectBaseStatesArray::at(states).unk_0(slot as usize) == 3
            && CharacterChangeSelectBaseCharactersArray::at(characters).unk_0(slot as usize) == character
        {
            return true;
        }
    }
    false
}

/// Maps a character id to a preview slot and stores the resulting state.
///
/// The table at `0x807C6670` maps the requested character id to a small index;
/// 0/1/2 become preview characters 2/3/1. If that character is already used by
/// another player, the stored value advances from 3/4/5 to the corresponding
/// "taken" state. The result goes to the owner at `+0x74`, field `+0x290`
/// (`side == 0`) or `+0x298`.
///
/// # Original
/// `FUN_806026F0`, `0x806026F0`, 204 bytes,
/// `work/ghidra/rel-d_basesNP/export/806026f0_FUN_806026f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
/// * `side` - 0 for the left cursor, non-zero for the right cursor.
/// * `character` - index into the mapping table at `0x807C6670`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one word in the owner object at `[screen+0x74]`.
///
/// # Safety
/// `screen` and `character` must select a valid table entry.
///
/// # Confidence
/// medium - table contents are read from REL data; the state numbering is
/// inferred from the surrounding screen code.
pub unsafe fn character_change_select_base_calc_contents_icon(screen: usize, side: i32, character: i32) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let mut mapped = platform::read_u32(crate::platform::rel(0x807C_6670) + character as usize * 4);

    let preview = match mapped {
        2 => 1,
        1 => 3,
        0 => 2,
        _ => side,
    };

    if character_change_select_base_is_character_locked(screen, preview) {
        mapped = match mapped {
            0 => 3,
            1 => 4,
            2 => 5,
            other => other,
        };
    }

    let owner = character_change_select_base.unk_74() as usize;
    let preview_view = CharacterSelectPreview::at(owner);
    if side == 0 {
        preview_view.set_unk_290(mapped);
    } else {
        preview_view.set_unk_298(mapped);
    }
}

/// Copies the preview id for the selected slot into `+0x2D4`.
///
/// # Original
/// `FUN_806027C0`, `0x806027C0`, 28 bytes,
/// `work/ghidra/rel-d_basesNP/export/806027c0_FUN_806027c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads `0x807C6680[+0x2E0]` and writes it to `+0x2D4`.
///
/// # Safety
/// `+0x2E0` must be a valid index into the REL table.
///
/// # Confidence
/// high - one table read and one store.
pub unsafe fn character_change_select_base_init_decided_character(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let index = (character_change_select_base.unk_2e0() as i32) as usize;
    character_change_select_base.set_unk_2d4(platform::read_u32(crate::platform::rel(0x807C_6680) + index * 4));
}

/// Derives the preview id `+0x2E0` from the selected slot.
///
/// # Original
/// `FUN_806027E0`, `0x806027E0`, 44 bytes,
/// `work/ghidra/rel-d_basesNP/export/806027e0_FUN_806027e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the current slot at `+0x2D8`, indexes the main.dol table
/// `0x80354E60`, then the REL table `0x807C6690`, and stores the result at
/// `+0x2E0`.
///
/// # Safety
/// Both tables and the selected index must be valid.
///
/// # Confidence
/// medium - the main.dol table's meaning is unknown.
pub unsafe fn character_change_select_base_init_option(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let slot = (character_change_select_base.unk_2d8() as i32) as usize;
    let main_index = platform::read_i32(0x8035_4E60 + slot * 4) as usize;
    character_change_select_base.set_unk_2e0(platform::read_u32(crate::platform::rel(0x807C_6690) + main_index * 4));
}

/// Hides all four character preview actors.
///
/// Clears bit 0 of the visibility byte `+0xBB` for the four actors at
/// `[screen + 0x7C].+0x20C, +0x210, +0x214, +0x218`.
///
/// # Original
/// `FUN_80602810`, `0x80602810`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602810_FUN_80602810.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four actor visibility bytes.
///
/// # Safety
/// The four actor pointers must be valid.
///
/// # Confidence
/// high - four identical stores.
pub unsafe fn character_change_select_base_reset_indicator(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let view = character_change_select_base.unk_7c() as usize;
    for offset in [0x20Cusize, 0x210, 0x214, 0x218] {
        let actor = platform::read_u32(view + offset) as usize;
        let flags = LytPane::at(actor as usize).flags_bb();
        LytPane::at(actor as usize).set_flags_bb(flags & 0xFE);
    }
}

/// Commits the selected slot as the active preview.
///
/// Reads the preview id for the slot, toggles the two preview cursors, calls
/// [`character_change_select_base_calc_contents_icon`] for the left side, marks the owner dirty, and tells the
/// player manager to enter state 2.
///
/// # Original
/// `FUN_80602860`, `0x80602860`, 156 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602860_FUN_80602860.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes preview ids, cursor visibility, owner flags, and player-manager
/// fields `+0x24C`/`+0x234`.
///
/// # Safety
/// `screen` must be a live select-screen.
///
/// # Confidence
/// high - every store is visible.
pub unsafe fn character_change_select_base_ready_contents(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let slot = (character_change_select_base.unk_2d8() as i32) as usize;
    let preview = platform::read_u32(crate::platform::rel(0x807C_66A0) + slot * 4);
    character_change_select_base.set_unk_2e0(preview);

    let left = character_change_select_base.unk_278() as usize;
    let right = character_change_select_base.unk_27c() as usize;
    LytPane::at(left as usize).set_flags_bb(LytPane::at(left as usize).flags_bb() & 0xFE | 1);
    LytPane::at(right as usize).set_flags_bb(LytPane::at(right as usize).flags_bb() & 0xFE);

    crate::platform::in_frame(crate::platform::rel(0x8060_26F0u32), || character_change_select_base_calc_contents_icon(screen, 0, preview as i32));

    let owner = character_change_select_base.unk_74() as usize;
    let preview_view = CharacterSelectPreview::at(owner);
    preview_view.set_unk_29d(1);
    preview_view.set_unk_284(character_change_select_base.unk_2d8());

    let saved = character_change_select_base.unk_2ec();
    let manager = character_change_select_base.unk_7c() as usize;
    let contents = CharacterSelectContents::at(manager);
    contents.set_unk_24c(2);
    contents.set_unk_234(saved);
}

/// Copies the selected layout widget transform to the player manager.
///
/// # Original
/// `FUN_80602900`, `0x80602900`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602900_FUN_80602900.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x800C9680` fills a 17-byte transform at the stack temporary; the words and
/// trailing byte are then copied to `[screen+0x74] + 0x100..+0x110`.
///
/// # Safety
/// `screen` must be valid and the widget at `+0x274` must exist.
///
/// # Confidence
/// high - call and copy sequence are explicit.
pub unsafe fn copy_select_widget_transform_80602900(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let mut transform = crate::platform::GuestLocal::new( LayoutTransform {
        words: [0; 4],
        tail: 0,
    });
    // unknown: 0x800C9680 reads an NW4R pane transform into a caller buffer.
    abi_call3!(
        0x800C_9680,
        screen + DCharacterChangeSelectBase::OFFSET_LAYOUT,
        character_change_select_base.unk_274(),
        (transform.as_mut_ptr() as *mut LayoutTransform) as u32,
    );

    let owner = character_change_select_base.unk_74() as usize;
    let preview_view = CharacterSelectPreview::at(owner);
    preview_view.set_unk_100(transform.words[0]);
    preview_view.set_unk_104(transform.words[1]);
    preview_view.set_unk_108(transform.words[2]);
    preview_view.set_unk_10c(transform.words[3]);
    preview_view.set_unk_110(transform.tail);
}

/// Confirms the highlighted player slot.
///
/// In game mode 3 the already-selected slot must be in state 3; its actor is
/// shown and the player manager enters state 3. Otherwise the current
/// selection is cleared and [`character_change_select_base_update_remocon`] tries to choose a free slot; on
/// success the slot is marked state 1 then 2, [`character_change_select_base_ready_contents`] runs, and the
/// owner/preview fields are updated.
///
/// # Original
/// `FUN_80602A10`, `0x80602A10`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602a10_FUN_80602a10.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Many stores into the screen, owner, player manager, and actor visibility
/// bytes; calls [`character_change_select_base_reset_indicator`], [`character_change_select_base_update_remocon`], and [`character_change_select_base_ready_contents`].
///
/// # Safety
/// `screen` and all cached pointers must be valid.
///
/// # Confidence
/// high - both game-mode branches are explicit; only the semantic names of the
/// manager fields are inferred.
pub unsafe fn character_change_select_base_finalize_state_on_stage_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    // observed: Ghidra lost the argument of FUN_80602810; it is `screen`.
    character_change_select_base_reset_indicator(screen);

    let left = character_change_select_base.unk_278() as usize;
    let right = character_change_select_base.unk_27c() as usize;
    LytPane::at(left as usize).set_flags_bb(LytPane::at(left as usize).flags_bb() & 0xFE);
    LytPane::at(right as usize).set_flags_bb(LytPane::at(right as usize).flags_bb() & 0xFE | 1);

    if platform::read_u16(0x8042_8732) as u32 == 3 {
        let slot = (character_change_select_base.unk_2d8() as i32) as usize;
        let states = character_change_select_base.unk_280() as usize;
        if platform::read_i32(states + slot * 4) == 3 {
            let manager = character_change_select_base.unk_7c() as usize;
            let contents = CharacterSelectContents::at(manager);
            contents.set_unk_23c(slot as u32);
            contents.set_unk_248(3);

            let actor = CharacterChangeSelectBaseRow4::at(manager + slot * 4).unk_20c() as usize;
            let flags = LytPane::at(actor as usize).flags_bb();
            LytPane::at(actor as usize).set_flags_bb(flags & 0xFE | 1);

            let saved = character_change_select_base.unk_2ec();
            contents.set_unk_24c(1);
            contents.set_unk_234(saved);
        }
        return;
    }

    character_change_select_base.set_unk_2d8(0xFFFF_FFFF);
    if crate::platform::in_frame(crate::platform::rel(0x8060_2460u32), || character_change_select_base_update_remocon(screen)) != 0 {
        let manager = character_change_select_base.unk_7c() as usize;
        let contents_2 = CharacterSelectContents::at(manager);
        let slot = character_change_select_base.unk_2d8();
        contents_2.set_unk_23c(slot);
        contents_2.set_unk_248(3);

        let actor = CharacterChangeSelectBaseRow4::at(manager + slot as usize * 4).unk_20c() as usize;
        let flags = LytPane::at(actor as usize).flags_bb();
        LytPane::at(actor as usize).set_flags_bb(flags & 0xFE | 1);

        let saved = character_change_select_base.unk_2ec();
        contents_2.set_unk_24c(0);
        contents_2.set_unk_234(saved);

        let states = character_change_select_base.unk_280() as usize;
        platform::write_u32(states + slot as usize * 4, 1);

        crate::platform::in_frame(crate::platform::rel(0x8060_2860u32), || character_change_select_base_ready_contents(screen));

        let owner = character_change_select_base.unk_78() as usize;
        let preview_view = CharacterSelectPreview::at(owner);
        preview_view.set_unk_264(character_change_select_base.unk_2e0());
        preview_view.set_unk_269(1);

        let states = character_change_select_base.unk_280() as usize;
        platform::write_u32(states + slot as usize * 4, 2);
    }
}

/// Starts the transition out of the select screen.
///
/// Plays layout animation 2, or animation 0 in game mode 3 when the selected
/// slot is in state 3; otherwise plays animation 4. The cursor actor is shown
/// and the screen becomes dirty.
///
/// # Original
/// `FUN_80602B70`, `0x80602B70`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602b70_FUN_80602b70.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C93D0`, writes the cursor visibility byte, `+0x296`, and
/// `+0x2A0`.
///
/// # Safety
/// `screen` must be a live select-screen.
///
/// # Confidence
/// high - the branch and three stores are explicit.
pub unsafe fn character_change_select_base_initialize_state_on_stage_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    abi_call3!(0x800C_93D0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 2, 0);

    let slot = (character_change_select_base.unk_2d8() as i32) as usize;
    let states = character_change_select_base.unk_280() as usize;
    if platform::read_u16(0x8042_8732) as u32 == 3
        && platform::read_i32(states + slot * 4) == 3
    {
        abi_call3!(0x800C_93D0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0, 0);
    } else {
        abi_call3!(0x800C_93D0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 4, 0);
    }

    let cursor = character_change_select_base.unk_264() as usize;
    LytPane::at(cursor as usize).set_flags_bb(LytPane::at(cursor as usize).flags_bb() & 0xFE | 1);
    character_change_select_base.set_unk_296(1);
    character_change_select_base.set_unk_2a0(0);
}

/// Handles the "decide" input by playing a confirmation sound and, in
/// multiplayer, trying to choose a slot.
///
/// # Original
/// `FUN_80602DB0`, `0x80602DB0`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/80602db0_FUN_80602db0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`character_change_select_base_update_remocon`], sound `0x80195380` with ids `0x79`/`0x7F`, and the
/// interface at `+0x228` with state object `0x80822B98` on success.
///
/// # Safety
/// `screen` and the player table must be valid.
///
/// # Confidence
/// medium - the sound ids and "decide" role are inferred from the call shape.
pub unsafe fn character_change_select_base_execute_state_connect_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let mut accepted = false;

    if platform::read_u16(0x8042_8732) as u32 == 3 {
        let slot = (character_change_select_base.unk_2d8() as i32) as usize;
        let player = player_actor(slot);
        if vmethod1(player, 0x10, 0x8037_1870) == 0 {
            return;
        }
        // unknown: 0x80195380 queues a sound effect; 0x79 is a UI id.
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
        accepted = true;
    } else if crate::platform::in_frame(crate::platform::rel(0x8060_2460u32), || character_change_select_base_update_remocon(screen)) != 0 {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7F, 1);
        accepted = true;
    }

    if accepted {
        let slot = (character_change_select_base.unk_2d8() as i32) as usize;
        let states = character_change_select_base.unk_280() as usize;
        platform::write_u32(states + slot * 4, 1);
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B98));
    }
}

/// Cancels the pending change or commits it when a slot is already prepared.
///
/// If no slot is selected, or its state is 0, the selection is cleared and the
/// owner is marked for cancel; otherwise [`character_change_select_base_ready_contents`] re-applies the
/// selected preview. In both cases the second layout plays animation 0 and the
/// screen is marked dirty.
///
/// # Original
/// `FUN_80603060`, `0x80603060`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/80603060_FUN_80603060.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - select-screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`character_change_select_base_clear_player_no`] or [`character_change_select_base_ready_contents`], writes cursor flags and owner
/// dirty bytes, then `0x800C92F0(layout, 0, 0)`.
///
/// # Safety
/// `screen` must be a live select-screen.
///
/// # Confidence
/// high - both branches and all stores are explicit.
pub unsafe fn character_change_select_base_initialize_state_button_on_stage_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let selected = character_change_select_base.unk_2d8() as i32;
    let slot_state = if selected >= 0 {
        let states = character_change_select_base.unk_280() as usize;
        platform::read_i32(states + selected as usize * 4)
    } else {
        0
    };

    if selected < 0 || slot_state == 0 {
        character_change_select_base_clear_player_no(screen);

        let left = character_change_select_base.unk_278() as usize;
        let right = character_change_select_base.unk_27c() as usize;
        LytPane::at(left as usize).set_flags_bb(LytPane::at(left as usize).flags_bb() & 0xFE);
        LytPane::at(right as usize).set_flags_bb(LytPane::at(right as usize).flags_bb() & 0xFE | 1);

        platform::write_u8(character_change_select_base.unk_74() as usize + 0x29F, 1);
        platform::write_u8(character_change_select_base.unk_78() as usize + 0x26B, 1);
    } else {
        // observed: Ghidra lost the argument of FUN_80602860; it is `screen`.
        crate::platform::in_frame(crate::platform::rel(0x8060_2860u32), || character_change_select_base_ready_contents(screen));
    }

    abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0, 0);
    character_change_select_base.set_unk_296(1);
}

// ---------------------------------------------------------------------------
// Character-change select: remaining tail handlers (0x80603110..0x80603700)
// ---------------------------------------------------------------------------

/// Plays the "leave preview" sound and marks the screen dirty.
///
/// # Original
/// `FUN_806034D0`, `0x806034D0`, 68 bytes,
/// `work/ghidra/rel-d_basesNP/export/806034d0_FUN_806034d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues sound id `0x78` through `0x80195380` and sets `+0x296`.
///
/// # Safety
/// The sound manager pointer at `0x8042A488` must be valid.
///
/// # Confidence
/// high - one call and one store.
pub unsafe fn character_change_select_base_initialize_state_move_anime_start_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);
    character_change_select_base.set_unk_296(1);
}

/// Applies the side preview after the direction animation.
///
/// Plays sound id `0x78`. When the direction word at `+0x2A0` is 4 it starts
/// layout animation 3; when it is 5 it starts animation 2. It then applies the
/// right-side preview (`side = 1`), copies the preview id to the owner's
/// `+0x264`, and marks the screen dirty.
///
/// # Original
/// `FUN_80603570`, `0x80603570`, 152 bytes,
/// `work/ghidra/rel-d_basesNP/export/80603570_FUN_80603570.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80195380`, `0x800C92F0`, and [`character_change_select_base_calc_contents_icon`]; writes the owner's
/// `+0x264` and `screen + 0x296`.
///
/// # Safety
/// `screen`, its owner pointer at `+0x78`, and the sound manager must be valid.
///
/// # Confidence
/// high - both direction branches, the preview call, and the stores are
/// explicit.
pub unsafe fn character_change_select_base_initialize_state_move_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);

    // observed: the C reloads +0x2A0 for the second test; keep both loads.
    if (character_change_select_base.unk_2a0() as i32) == 4 {
        // unknown: 0x800C92F0 starts an NW4R layout animation by index.
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 3, 0);
    }
    if (character_change_select_base.unk_2a0() as i32) == 5 {
        abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 2, 0);
    }

    crate::platform::in_frame(crate::platform::rel(0x8060_26F0u32), || character_change_select_base_calc_contents_icon(screen, 1, character_change_select_base.unk_2e0() as i32));

    let owner = character_change_select_base.unk_78() as usize;
    let preview_view = CharacterSelectPreview::at(owner);
    preview_view.set_unk_264(character_change_select_base.unk_2e0());
    character_change_select_base.set_unk_296(1);
}

/// Waits for the layout and the parent's dirty byte, then dispatches.
///
/// # Original
/// `FUN_80603610`, `0x80603610`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/80603610_FUN_80603610.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610(screen + 0x90, 0xFFFFFFFF)`; when the owner's `+0x26A`
/// byte is clear and the animation query returns 0, dispatches `0x80822C58`.
///
/// # Safety
/// `screen` and the owner pointer at `+0x78` must be valid.
///
/// # Confidence
/// high - the two guards and the dispatch are explicit.
pub unsafe fn character_change_select_base_execute_state_move_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let owner = character_change_select_base.unk_78() as usize;
    let preview_view = CharacterSelectPreview::at(owner);
    if preview_view.unk_26a() == 0
        && abi_call2!(0x800C_9610, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0
    {
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2C58));
    }
}

/// Undoes the side preview after the direction animation.
///
/// This is the inverse of [`character_change_select_base_initialize_state_move_anime_end_wait`]: direction 4 plays layout animation 3,
/// direction 5 plays animation 2, then it applies the left-side preview
/// (`side = 0`) and clears `+0x296`.
///
/// # Original
/// `FUN_80603680`, `0x80603680`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/80603680_FUN_80603680.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C93D0` and [`character_change_select_base_calc_contents_icon`]; writes `screen + 0x296`.
///
/// # Safety
/// `screen` must be a live select-screen object.
///
/// # Confidence
/// high - both direction branches and the preview call are explicit.
pub unsafe fn character_change_select_base_finalize_state_move_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    // observed: the C reloads +0x2A0 for the second test; keep both loads.
    if (character_change_select_base.unk_2a0() as i32) == 4 {
        // unknown: 0x800C93D0 starts an NW4R layout animation by index.
        abi_call3!(0x800C_93D0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 3, 0);
    }
    if (character_change_select_base.unk_2a0() as i32) == 5 {
        abi_call3!(0x800C_93D0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 2, 0);
    }

    crate::platform::in_frame(crate::platform::rel(0x8060_26F0u32), || character_change_select_base_calc_contents_icon(screen, 0, character_change_select_base.unk_2e0() as i32));
    character_change_select_base.set_unk_296(0);
}

/// Re-applies the selected preview and waits for the layout, then dispatches.
///
/// # Original
/// `FUN_80603110`, `0x80603110`, 144 bytes,
/// `work/ghidra/rel-d_basesNP/export/80603110_FUN_80603110.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`character_change_select_base_calc_contents_icon`] with the preview id at `+0x2E0`, queries the layout
/// animation, then dispatches `0x80822B18` when no slot is selected or
/// `0x80822C18` otherwise.
///
/// # Safety
/// `screen` must be a live select-screen object.
///
/// # Confidence
/// high - the branch and both state addresses are explicit.
pub unsafe fn character_change_select_base_execute_state_button_on_stage_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    crate::platform::in_frame(crate::platform::rel(0x8060_26F0u32), || character_change_select_base_calc_contents_icon(
        screen,
        0,
        character_change_select_base.unk_2e0() as i32,
    ));

    if abi_call2!(0x800C_9610, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        if (character_change_select_base.unk_2d8() as i32) < 0 {
            vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B18));
        } else {
            vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2C18));
        }
    }
}

/// Re-applies the selected preview and waits for the parent's dirty byte.
///
/// # Original
/// `FUN_806031D0`, `0x806031D0`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806031d0_FUN_806031d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`character_change_select_base_calc_contents_icon`] with the preview id, then dispatches `0x80822C58` when
/// the owner at `[+0x78]` has a clear `+0x26A` byte.
///
/// # Safety
/// `screen` and the owner pointer at `+0x78` must be valid.
///
/// # Confidence
/// high - the two operations are explicit.
pub unsafe fn character_change_select_base_execute_state_arrow_disp_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    crate::platform::in_frame(crate::platform::rel(0x8060_26F0u32), || character_change_select_base_calc_contents_icon(
        screen,
        0,
        character_change_select_base.unk_2e0() as i32,
    ));

    let owner = character_change_select_base.unk_78() as usize;
    let preview_view = CharacterSelectPreview::at(owner);
    if preview_view.unk_26a() == 0 {
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2C58));
    }
}

/// Cycles the character preview, or accepts the current slot.
///
/// The function first calls [`character_change_select_base_update_remocon`]. A non-zero result clears the
/// selection (`+0x2D8 = -1`) and dispatches `0x80822B98`. Otherwise it
/// re-applies the preview and asks the player actor's virtual `+0x20` with
/// `0x900`. When that answer is zero it treats the record at
/// `0x80429F50[selected + 1]` as the input source: bit 3 advances the preview
/// (2 -> 3), bit 2 rewinds it (3 -> 2), and the dispatch state is
/// `0x80822CD8`. When the virtual answer is non-zero it maps the preview id
/// through table `0x807C66B0`, rejects duplicates with [`character_change_select_base_is_character_locked`],
/// advances the counter at `[+0x288]`, clamps it to `+0x2E8`, plays sound id 3
/// in non-mode-3 games, and dispatches `0x80822D18`.
///
/// # Original
/// `FUN_80603260`, `0x80603260`, 608 bytes,
/// `work/ghidra/rel-d_basesNP/export/80603260_FUN_80603260.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object. Ghidra lost the argument to the
///   first `FUN_80602460` call; it is the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2A0` (direction), `+0x2D8`, `+0x2E0`, the owner's `+0x258`
/// (600), and the counter at `[+0x288]`; dispatches three different state
/// objects and may queue sound id `0x78` or `3`.
///
/// # Safety
/// `screen`, the player table, the four-pointer array at `0x80429F50`, and the
/// counter pointer at `+0x288` must be valid. A negative selected slot is
/// preserved, but the C would then index before the table.
///
/// # Confidence
/// medium - the flow is explicit; the exact meaning of the input bits and the
/// `0x900` virtual argument is inferred.
pub unsafe fn character_change_select_base_execute_state_select_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    if crate::platform::in_frame(crate::platform::rel(0x8060_2460u32), || character_change_select_base_update_remocon(screen)) != 0 {
        character_change_select_base.set_unk_2d8(0xFFFF_FFFF);
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B98));
        return;
    }

    let preview = character_change_select_base.unk_2e0() as i32;
    crate::platform::in_frame(crate::platform::rel(0x8060_26F0u32), || character_change_select_base_calc_contents_icon(screen, 0, preview));

    let selected = character_change_select_base.unk_2d8() as i32;
    let player =
        platform::read_u32(elem(0x8037_7C88, selected, 4)) as usize;

    if vmethod1(player, 0x20, 0x900) == 0 {
        // observed: _DAT_80429F50 is the four-pointer array documented in
        // src/engine/frame.rs; entry +4 is the per-player record.
        let frame_array = platform::read_u32(0x8042_9F50) as usize;
        let record =
            platform::read_u32(elem(frame_array, selected, 4) + 4) as usize;
            let record_fields = UirCharacterChangeSelectBaseRecord::at(record);
        let flags = record_fields.unk_1c();

        // observed: bit 3 advances the preview when it is below 3.
        if flags & 8 != 0 && preview < 3 {
            character_change_select_base.set_unk_2a0(5);
            character_change_select_base.set_unk_2e0((preview + 1) as u32);
            let owner = character_change_select_base.unk_78() as usize;
            let preview_view = CharacterSelectPreview::at(owner);
            preview_view.set_unk_258(1);
            vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2CD8));
            return;
        }

        // observed: bit 2 rewinds the preview when it is above 2.
        if flags & 4 == 0 {
            return;
        }
        if preview < 2 {
            return;
        }
        character_change_select_base.set_unk_2a0(4);
        character_change_select_base.set_unk_2e0((preview - 1) as u32);
        let owner = character_change_select_base.unk_78() as usize;
        let preview_view_2 = CharacterSelectPreview::at(owner);
        preview_view_2.set_unk_258(2);
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2CD8));
        return;
    }

    // observed: 0x807C66B0 maps the preview id to a character id; 0x80602600
    // rejects a character already used by another ready slot.
    let mapped = platform::read_i32(elem(crate::platform::rel(0x807C_66B0), preview, 4));
    let duplicate = match mapped {
        3 => character_change_select_base_is_character_locked(screen, 1),
        2 => character_change_select_base_is_character_locked(screen, 3),
        1 => character_change_select_base_is_character_locked(screen, 2),
        _ => false,
    };
    if duplicate {
        return;
    }

    let counter = character_change_select_base.unk_288() as usize;
    platform::write_u32(counter, platform::read_u32(counter).wrapping_add(1));
    if (character_change_select_base.unk_2e8() as i32) <= platform::read_i32(counter) {
        platform::write_u32(counter, character_change_select_base.unk_2e8());
        if platform::read_u16(0x8042_8732) as u32 != 3 {
            // unknown: 0x8019BA20 is not present in the main.dol export; the
            // first argument is the pointer stored at 0x8042A4A8.
            abi_call2!(0x8019_BA20, platform::read_u32(0x8042_A4A8), 3);
        }
    }

    character_change_select_base.set_unk_2a0(platform::read_u32(elem(crate::platform::rel(0x807C_66B0), preview, 4)));
    vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2D18));
}

/// Commits the current preview as the selected character.
///
/// Copies the preview id through [`character_change_select_base_init_decided_character`], sets the owner/select dirty
/// bytes, plays confirmation sound `0x79`, and records state 3 plus the preview
/// id in the three four-entry arrays at `+0x280`, `+0x28C`, and `+0x290`.
///
/// # Original
/// `FUN_80603700`, `0x80603700`, 148 bytes,
/// `work/ghidra/rel-d_basesNP/export/80603700_FUN_80603700.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - character-change select object. Ghidra lost the argument to
///   `FUN_806027c0`; it is the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two dirty bytes in the owner objects, the state arrays, `+0x296`, and
/// queues a sound through `0x80195380`.
///
/// # Safety
/// `screen`, the owner pointers at `+0x74`/`+0x78`, and the three arrays must be
/// valid; the selected slot and `+0x2DC` must be in range for their arrays.
///
/// # Confidence
/// high - every store and the sound call are explicit.
pub unsafe fn character_change_select_base_initialize_state_hit_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    character_change_select_base_init_decided_character(screen);

    let owner = character_change_select_base.unk_78() as usize;
    let preview_view_2 = CharacterSelectPreview::at(owner);
    preview_view_2.set_unk_26b(1);

    let preview_owner = character_change_select_base.unk_74() as usize;
    let preview_view = CharacterSelectPreview::at(preview_owner);
    preview_view.set_unk_29e(1);
    character_change_select_base.set_unk_296(1);

    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);

    let selected = character_change_select_base.unk_2d8() as i32;
    let preview = character_change_select_base.unk_2d4();

    let states = character_change_select_base.unk_280() as usize;
    platform::write_u32(elem(states, selected, 4), 3);

    let characters = character_change_select_base.unk_28c() as usize;
    platform::write_u32(elem(characters, selected, 4), preview);

    let owners = character_change_select_base.unk_290() as usize;
    let slot = character_change_select_base.unk_2dc() as i32;
    platform::write_u32(elem(owners, slot, 4), preview);
}

// ---------------------------------------------------------------------------
// Wave 116, group 1: character-change select tail (0x80603860..0x80604170)
//
// These ten bodies complete the select screen whose state table, preview
// picker and commit handler were translated in waves 62 and 115. The layout is
// at `+0x90`, the embedded interface object at `+0x228`, the four per-player
// pane records at `+0x80` (one pointer each), the preview id at `+0x2D4`, the
// chosen player slot at `+0x2D8`, the owner slot at `+0x2DC`, the preview id
// source at `+0x2E0`, the counter pointer at `+0x288` and the dirty byte at
// `+0x296`. `0x80354E60` is the shared four-word chosen-slot array.
// Start with [`character_change_select_base_initialize_state_exit_anime_end_for_player_on_stage_wait`] (placement) and [`character_change_select_base_initialize_state_player_on_stage_wait`] (sound + state).
// ---------------------------------------------------------------------------

/// Places the previewed character's model in the selected player slot.
///
/// # Original
/// - Ghidra: `FUN_80603860` at `0x80603860` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80603860_FUN_80603860.c`
///
/// # Arguments
/// - `screen`: character-change select object; preview `+0x2D4`, owner slot
///   `+0x2DC`, position triple `+0x2A4/+0x2A8/+0x2AC` per owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the preview position into the player record's `+0x22C..+0x234` and
/// `+0xAC..+0xB4`, replaces the X component with the scaled value read through
/// `0x8042A480`, sets the record's `+0x267`/`+0x261` flags, starts layout
/// animation `4` and marks the screen dirty.
///
/// # Safety
/// `screen`, the selected player record and the pointer at `0x8042A480` must
/// be live; the preview/owner slots must be in range.
///
/// # Confidence
/// medium - every load, store and call is literal; the `+0x2A4` triple is
/// `// inferred:` as the owner's position from its destination `+0xAC`.
pub unsafe fn character_change_select_base_initialize_state_exit_anime_end_for_player_on_stage_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let preview = character_change_select_base.unk_2d4() as i32;
    let owner = character_change_select_base.unk_2dc() as i32;
    let record = elem(screen, owner, 0x0C);
    let positions_view = CharacterSelectPositions::at(record);
    let position_x = positions_view.unk_2a4();
    let position_y = positions_view.unk_2a8();
    let position_z = positions_view.unk_2ac();

    let player = ptr_at(elem(screen + 0x80, preview, 4));
    let model_view = CharacterSelectModel::at(player);
    model_view.set_unk_22c(position_x);
    model_view.set_unk_230(position_y);
    model_view.set_unk_234(position_z);

    // observed: the C re-reads the player record before the second store block.
    let player = ptr_at(elem(screen + 0x80, preview, 4));
    let model_view_2 = CharacterSelectModel::at(player);
    // observed: the folded 2^52 sequence converts the u16 at
    // `*(0x8042A480) + 4` to a float; `0x807C66C8` is the subtrahend.
    let raw = platform::read_u16(ptr_at(ptr_at(0x8042_A480)) + 4) as u64;
    let converted =
        f64::from_bits(0x4330_0000_0000_0000 | raw) - read_f64(crate::platform::rel(0x807C_66C8));
    let scaled = converted as f32 / platform::read_f32(screen + DCharacterChangeSelectBase::OFFSET_LAYOUT + 0x74)
        + platform::read_f32(crate::platform::rel(0x807C_66C0)) * platform::read_f32(crate::platform::rel(0x807C_7C30));
    model_view_2.set_unk_ac(scaled);
    model_view_2.set_unk_b0(position_y);
    model_view_2.set_unk_b4(position_z);

    let player = ptr_at(elem(screen + 0x80, preview, 4));
    let model_view_3 = CharacterSelectModel::at(player);
    model_view_3.set_unk_267(1);
    model_view_3.set_unk_261(1);

    abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 4, 0);
    character_change_select_base.set_unk_296(1);
}

/// Dispatches the next state once layout animation `-1` has finished.
///
/// # Original
/// - Ghidra: `FUN_80603990` at `0x80603990` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80603990_FUN_80603990.c`
///
/// # Arguments
/// - `screen`: character-change select object; layout `+0x90`, interface
///   `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues state object `0x80822DD8` through the interface's virtual `+0x18`.
///
/// # Safety
/// `screen` must be live and the layout queryable.
///
/// # Confidence
/// high - the query, the guard and the dispatch are literal.
pub unsafe fn character_change_select_base_execute_state_exit_anime_end_for_player_on_stage_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2DD8));
    }
}

/// Plays the preview-selection sound and applies the chosen slot.
///
/// The sound id depends on the preview id and on whether the corresponding
/// player record is in state `3`: preview `1` uses `0x366`/`0x365`, preview `2`
/// uses `0x3AD`/`0x3AC` and the remaining previews use `0x3F3`/`0x3F2`. The
/// preview id is then written to the shared chosen-slot array, the record's
/// default animation is seeded (`+0x23C = 2`, `+0x240 = 1`, `+0x250`, `+0x265`)
/// and the screen is marked dirty.
///
/// # Original
/// - Ghidra: `FUN_80603A10` at `0x80603A10` (400 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80603a10_FUN_80603a10.c`
///
/// # Arguments
/// - `screen`: character-change select object; preview `+0x2D4`, selected slot
///   `+0x2D8`, owner setting `+0x2F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues one of six sound ids through `0x80195380`, writes
/// `0x80354E60 + selected * 4`, seeds the player record's animation fields and
/// sets `+0x296`.
///
/// # Safety
/// `screen`, the player records at `+0x80`, the sound manager `0x8042A488` and
/// the chosen-slot array must be valid; the preview id indexes the records.
///
/// # Confidence
/// high - all six sound ids, the two guards and every store are literal.
pub unsafe fn character_change_select_base_initialize_state_player_on_stage_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let preview = character_change_select_base.unk_2d4() as i32;

    if preview == 1 {
        if platform::read_i32(ptr_at(screen + 0x84) + 0x238) == 3 {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x366, 1);
        } else {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x365, 1);
        }
    } else if preview == 2 {
        if platform::read_i32(ptr_at(screen + 0x88) + 0x238) == 3 {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x3AD, 1);
        } else {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x3AC, 1);
        }
    } else if platform::read_i32(ptr_at(elem(screen + 0x80, preview, 4)) + 0x238) == 3 {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x3F3, 1);
    } else {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x3F2, 1);
    }

    let selected = character_change_select_base.unk_2d8() as i32;
    platform::write_u32(elem(0x8035_4E60, selected, 4), preview as u32);

    let player = ptr_at(elem(screen + 0x80, preview, 4));
    let model_view = CharacterSelectModel::at(player);
    if model_view.unk_262() == 0 && model_view.unk_263() == 0 {
        model_view.set_unk_263(1);
        model_view.set_unk_23c(2);
        model_view.set_unk_240(1);
        model_view.set_unk_250(platform::read_u32(crate::platform::rel(0x807C_66D0)));
        model_view.set_unk_265(1);
    }

    let player = ptr_at(elem(
        screen + 0x80,
        character_change_select_base.unk_2d4() as i32,
        4,
    ));
    let player_fields = UirCharacterChangeSelectBasePlayer2::at(player);
    player_fields.set_unk_25c(character_change_select_base.unk_2f0());
    character_change_select_base.set_unk_296(1);
}

/// Cancels or accepts the current player slot after the slot scan.
///
/// When [`character_change_select_base_update_remocon`] reports no change, the function checks player slot
/// `+0x2D8` through `0x800B53A0`; a live player plays sound `0x7A`, decrements
/// the counter behind `+0x288` (clamped at zero) and queues `0x80822E58`.
/// Otherwise the function marks `+0x299`, the preview record's `+0x269`, the
/// preview owner's `+0x29F`, clears the selected slot to `-1` and queues
/// `0x80822ED8`.
///
/// # Original
/// - Ghidra: `FUN_80603C60` at `0x80603C60` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80603c60_FUN_80603c60.c`
///
/// # Arguments
/// - `screen`: character-change select object; preview `+0x2D4`, selected slot
///   `+0x2D8`, counter pointer `+0x288`, owners `+0x74`/`+0x78`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May queue a sound, decrement the counter, write three flags and dispatch one
/// of two state objects.
///
/// # Safety
/// `screen`, the counter pointer, the owners and the player table must be
/// valid.
///
/// # Confidence
/// medium - the calls and stores are literal; the counter's unit and the two
/// state objects' meaning are inferred from the surrounding handlers.
pub unsafe fn character_change_select_base_execute_state_player_disp(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    if crate::platform::in_frame(crate::platform::rel(0x8060_2460u32), || character_change_select_base_update_remocon(screen)) == 0 {
        let slot = character_change_select_base.unk_2d8();
        if abi_call1!(0x800B_53A0, slot) != 0 {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
            let counter = ptr_at(screen + 0x288);
            let value = platform::read_i32(counter) - 1;
            platform::write_i32(counter, value);
            if value < 0 {
                platform::write_i32(counter, 0);
            }
            vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2E58));
        }
    } else {
        character_change_select_base.set_unk_299(1);
        let preview = character_change_select_base.unk_2d4() as i32;
        platform::write_u8(ptr_at(elem(screen + 0x80, preview, 4)) + 0x269, 1);
        platform::write_u8(ptr_at(screen + 0x74) + 0x29F, 1);
        character_change_select_base.set_unk_2d8(0xFFFF_FFFF);
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2ED8));
    }
}

/// Switches the centre panes to the empty selection and restarts animation `0`.
///
/// # Original
/// - Ghidra: `FUN_80603EB0` at `0x80603EB0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80603eb0_FUN_80603eb0.c`
///
/// # Arguments
/// - `screen`: character-change select object; panes `+0x278`/`+0x27C`,
///   interface record `+0x7C`, setting `+0x2EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the `+0x278` pane's visible bit, sets the `+0x27C` pane's, starts
/// layout animation `0`, sets `+0x296`, and writes `+0x24C = 0` and
/// `+0x234 = +0x2EC` in the interface record.
///
/// # Safety
/// `screen` and both panes must be live.
///
/// # Confidence
/// high - both visibility updates, the animation and the two stores are
/// literal.
pub unsafe fn character_change_select_base_initialize_state_player_exit_end_clear_wa_ku(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let pane = ptr_at(screen + 0x278);
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    let pane = ptr_at(screen + 0x27C);
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);

    abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0, 0);

    let setting = character_change_select_base.unk_2ec();
    character_change_select_base.set_unk_296(1);
    let record = ptr_at(screen + 0x7C);
    let contents = CharacterSelectContents::at(record);
    contents.set_unk_24c(0);
    contents.set_unk_234(setting);
}

/// Dispatches the empty-selection state once animation `-1` has finished.
///
/// # Original
/// - Ghidra: `FUN_80603F30` at `0x80603F30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80603f30_FUN_80603f30.c`
///
/// # Arguments
/// - `screen`: character-change select object; layout `+0x90`, interface
///   `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues state object `0x80822B58` through the interface's virtual `+0x18`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the query, guard and dispatch are literal.
pub unsafe fn character_change_select_base_execute_state_player_exit_end_clear_wa_ku(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B58));
    }
}

/// Restores the selected player row after the preview animation.
///
/// # Original
/// - Ghidra: `FUN_80603FA0` at `0x80603FA0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80603fa0_FUN_80603fa0.c`
///
/// # Arguments
/// - `screen`: character-change select object; selected slot `+0x2D8`,
///   interface record `+0x7C`, setting `+0x2EC`, owners `+0x74`/`+0x78`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the `+0x264` pane visible, clears `+0x278` and sets `+0x27C`, calls
/// [`character_change_select_base_reset_indicator`], and when a slot is selected marks its row in the interface
/// record (`+0x23C`, `+0x248 = 3`, pane visibility, `+0x24C = 2`,
/// `+0x234 = +0x2EC`). It then sets `+0x296`, clears `+0x2A0`, starts animation
/// `0` and sets the two owner dirty bytes.
///
/// # Safety
/// `screen`, the two owners and the interface record must be live; `+0x2D8`
/// must index the four row pointers when non-negative.
///
/// # Confidence
/// high - the guard and every store are explicit; the "selected row" reading
/// follows the identical store pattern in [`move_contents_selection_marker_806060a0`].
pub unsafe fn character_change_select_base_initialize_state_connect_cut_enter_wait_window_on_stage_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    let pane = ptr_at(screen + 0x264);
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);
    let pane = ptr_at(screen + 0x278);
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    let pane = ptr_at(screen + 0x27C);
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);

    character_change_select_base_reset_indicator(screen);

    let selected = character_change_select_base.unk_2d8() as i32;
    if selected >= 0 {
        let record = ptr_at(screen + 0x7C);
        let contents = CharacterSelectContents::at(record);
        contents.set_unk_23c(selected as u32);
        contents.set_unk_248(3);
        let pane = ptr_at(record + selected as usize * 4 + 0x20C);
        LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);

        let setting = character_change_select_base.unk_2ec();
        let record = ptr_at(screen + 0x7C);
        let contents_2 = CharacterSelectContents::at(record);
        contents_2.set_unk_24c(2);
        contents_2.set_unk_234(setting);
    }

    character_change_select_base.set_unk_296(1);
    character_change_select_base.set_unk_2a0(0);
    abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0, 0);
    platform::write_u8(ptr_at(screen + 0x74) + 0x29F, 1);
    platform::write_u8(ptr_at(screen + 0x78) + 0x26B, 1);
}

/// Dispatches the "no slot selected" or "slot selected" state after the layout
/// finishes.
///
/// # Original
/// - Ghidra: `FUN_80604090` at `0x80604090` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80604090_FUN_80604090.c`
///
/// # Arguments
/// - `screen`: character-change select object; selected slot `+0x2D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues `0x80822B18` when `+0x2D8 < 0`, otherwise `0x80822B58`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the query and both branches are literal.
pub unsafe fn character_change_select_base_execute_state_connect_cut_enter_wait_window_on_stage_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    if abi_call2!(0x800C_9610, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        if (character_change_select_base.unk_2d8() as i32) < 0 {
            vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B18));
        } else {
            vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B58));
        }
    }
}

/// Starts layout animation `4` and marks the screen dirty.
///
/// # Original
/// - Ghidra: `FUN_80604130` at `0x80604130` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80604130_FUN_80604130.c`
///
/// # Arguments
/// - `screen`: character-change select object; layout `+0x90`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animation `4` and sets `+0x296`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - two literal operations.
pub unsafe fn character_change_select_base_initialize_state_exit_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    abi_call3!(0x800C_92F0, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 4, 0);
    character_change_select_base.set_unk_296(1);
}

/// Dispatches the empty-selection prompt after animation `-1` has finished.
///
/// # Original
/// - Ghidra: `FUN_80604170` at `0x80604170` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80604170_FUN_80604170.c`
///
/// # Arguments
/// - `screen`: character-change select object; layout `+0x90`, interface
///   `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues state object `0x80822A58` through the interface's virtual `+0x18`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the query, guard and dispatch are literal.
pub unsafe fn character_change_select_base_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DCharacterChangeSelectBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2A58));
    }
}

/// Sixth release-only wrapper of the same family.
///
/// # Original
/// - Ghidra: `FUN_80601eb0` at `0x80601EB0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601eb0_FUN_80601eb0.c`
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
/// high - identical to [`free_object_when_flagged_80600a90`] except the `bl` displacement
/// (`0x4BCB73AD`).
pub unsafe fn free_object_when_flagged_80601eb0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Third copy of [`destroy_arrow_member_block_80600b10`], with the redundant outer null test.
///
/// Same 100-byte body as [`destroy_member_then_free_when_flagged_80600b70`] for the registration site next to
/// [`free_object_when_flagged_80601eb0`]; only the `bl` displacements differ.
///
/// # Original
/// - Ghidra: `FUN_80601f50` at `0x80601F50` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80601f50_FUN_80601f50.c`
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
/// high - instruction-for-instruction the same as [`destroy_member_then_free_when_flagged_80600b70`] (displaced
/// `bl 0x8015F9F0` and `bl 0x802B9280` words only).
pub unsafe fn destroy_member_then_free_when_flagged_80601f50(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Character-change select: construction and layout (0x80601D50..0x80602160)
// ---------------------------------------------------------------------------

/// Allocates the `0x2F4`-byte character-change select screen and constructs it.
///
/// # Original
/// `FUN_80601D50`, `0x80601D50`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/80601d50_FUN_80601d50.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor's result is discarded, matching the C.
///
/// # Side effects
/// Calls the allocator at `0x801628C0` and, on success, [`character_change_select_base_construct`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - allocation size and constructor call are explicit.
pub unsafe fn d_character_change_select_base_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x2F4) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8060_1D80u32), || character_change_select_base_construct(object))
    } else {
        0
    }
}

/// Registers the twenty `dCharacterChangeSelectBase_c` state descriptors.
///
/// The base screen owns the shared select flow: opening, button select,
/// arrow display, player move/hit/exit and the connect-window states
/// (`initial` is lower-case in the original string). All states use the
/// shared state vtable `0x807D1CF8` and the destructor [`destroy_select_base_state_806052e0`].
///
/// Before the first descriptor a one-time initialiser guarded by the byte
/// `0x80822F48` stores the 16-bit value `0x1E` at `0x80822A48` and sets the
/// guard. The first registry node sits at `descriptor - 0x0C`; the other
/// nineteen sit at `descriptor - 0x10`.
///
/// # Original
/// `FUN_806043c0`, `0x806043C0`, 3,860 bytes,
/// `work/ghidra/rel-d_basesNP/export/806043c0_FUN_806043c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 20 0x30-byte descriptors from `0x80822A58` through
/// `0x80822F18` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
/// The first node is `descriptor - 0x0C` (`0x80822A4C`);
/// the other nodes sit at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block, the guard and the
/// shared vtable are explicit.
pub unsafe fn register_select_base_states_806043c0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    // observed: one-time flag at 0x80822F48; the store at 0x80822A48 is
    // 16 bits wide in the instruction stream.
    if platform::read_u8(crate::platform::rel(0x8082_2F48)) == 0 {
        platform::write_u16(crate::platform::rel(0x8082_2A48), 0x1E);
        platform::write_u8(crate::platform::rel(0x8082_2F48), 1);
    }
    register_state_desc(
        crate::platform::rel(0x8082_2A58),
        crate::platform::rel(0x807D_1860), // dCharacterChangeSelectBase_c::StateID_initial
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1590),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2A4C),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2A98),
        crate::platform::rel(0x807D_1890), // dCharacterChangeSelectBase_c::StateID_OnStageWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_15B4),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2A88),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2AD8),
        crate::platform::rel(0x807D_18C4), // dCharacterChangeSelectBase_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_15D8),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2AC8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2B18),
        crate::platform::rel(0x807D_1900), // dCharacterChangeSelectBase_c::StateID_ConnectWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_15FC),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2B08),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2B58),
        crate::platform::rel(0x807D_1934), // dCharacterChangeSelectBase_c::StateID_SelectStartWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1620),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2B48),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2B98),
        crate::platform::rel(0x807D_196C), // dCharacterChangeSelectBase_c::StateID_ButtonExitAnimeEndWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1644),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2B88),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2BD8),
        crate::platform::rel(0x807D_19B0), // dCharacterChangeSelectBase_c::StateID_ButtonOnStageAnimeEndWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1668),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2BC8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2C18),
        crate::platform::rel(0x807D_19F0), // dCharacterChangeSelectBase_c::StateID_ArrowDispWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_168C),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2C08),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2C58),
        crate::platform::rel(0x807D_1A24), // dCharacterChangeSelectBase_c::StateID_SelectWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_16B0),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2C48),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2C98),
        crate::platform::rel(0x807D_1A58), // dCharacterChangeSelectBase_c::StateID_MoveAnimeStartWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_16D4),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2C88),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2CD8),
        crate::platform::rel(0x807D_1A94), // dCharacterChangeSelectBase_c::StateID_MoveAnimeEndWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_16F8),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2CC8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2D18),
        crate::platform::rel(0x807D_1ACC), // dCharacterChangeSelectBase_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_171C),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2D08),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2D58),
        crate::platform::rel(0x807D_1B04), // dCharacterChangeSelectBase_c::StateID_HitAfterExitWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1740),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2D48),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2D98),
        crate::platform::rel(0x807D_1B3C), // dCharacterChangeSelectBase_c::StateID_ExitAnimeEndForPlayerOnStageWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1764),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2D88),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2DD8),
        crate::platform::rel(0x807D_1B88), // dCharacterChangeSelectBase_c::StateID_PlayerOnStageWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1788),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2DC8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2E18),
        crate::platform::rel(0x807D_1BC0), // dCharacterChangeSelectBase_c::StateID_PlayerDisp
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_17AC),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2E08),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2E58),
        crate::platform::rel(0x807D_1BF4), // dCharacterChangeSelectBase_c::StateID_PlayerExitWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_17D0),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2E48),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2E98),
        crate::platform::rel(0x807D_1C2C), // dCharacterChangeSelectBase_c::StateID_PlayerExitEndClearWaKu
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_17F4),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2E88),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2ED8),
        crate::platform::rel(0x807D_1C6C), // dCharacterChangeSelectBase_c::StateID_ConnectCutEnterWaitWindowOnStageAnimeEndWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_1818),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2EC8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2F18),
        crate::platform::rel(0x807D_1CC0), // dCharacterChangeSelectBase_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_1CF8),
        crate::platform::rel(0x807D_183C),
        crate::platform::rel(0x8060_52E0),
        crate::platform::rel(0x8082_2F08),
    );
}

/// Destroys one registered `dCharacterChangeSelectBase_c` state object.
///
/// # Original
/// `FUN_806052e0`, `0x806052E0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806052e0_FUN_806052e0.c`.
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
pub unsafe fn destroy_select_base_state_806052e0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80604360` at `0x80604360` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80604360_FUN_80604360.c`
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
/// - Ghidra: `FUN_80604360` at `0x80604360` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80604360_FUN_80604360.c`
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
pub unsafe fn call_interface_slot_18_80604360(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80604390` at `0x80604390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80604390_FUN_80604390.c`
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
/// - Ghidra: `FUN_80604390` at `0x80604390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80604390_FUN_80604390.c`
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
pub unsafe fn call_interface_slot_c_80604390(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
}

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::player::*;
    use crate::game::layouts::{DCharacterChangeSelectBase};
    use crate::game::layouts::{CharacterSelectModel};
    use crate::game::layouts::{CharacterSelectPositions};


// ---------------------------------------------------------------------------
// 0x80602C20 - selected-preview application
// ---------------------------------------------------------------------------

/// Applies the selected character preview to the player actor, or dispatches
/// one of the two "cannot apply" state objects.
///
/// The body runs only when the `+0x299` dirty byte is set. In game mode `3`
/// with a selected slot whose state is `3`, it:
/// 1. refreshes the preview tables through [`crate::game::bases::character_change_select_base_init_option`]
///    and [`crate::game::bases::character_change_select_base_init_decided_character`];
/// 2. reads three words at `+0x2A4 + preview_slot * 0xC` (a per-player color
///    or transform block);
/// 3. copies `+0x2F0`, those three words into the actor's `+0x25C`,
///    `+0x22C..+0x234`, and `+0xAC..+0xB4`;
/// 4. dispatches state object `0x80822E18` through the `+0x228` interface.
///
/// Otherwise it dispatches `0x80822B18` when the game is in mode `3` or no
/// slot is selected, and `0x80822C58` for a valid slot in another mode.
///
/// # Original
/// - Ghidra: `FUN_80602C20` at `0x80602C20` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80602c20_FUN_80602c20.c`
/// - Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// - `screen`: character-change select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes actor transform/visibility fields and dispatches interface state
/// objects. Calls two functions already translated in `game::bases`.
///
/// # Safety
/// `screen`, its `+0x280` state array, its `+0x80` actor array, and the
/// selected actor must all be live.
///
/// # Confidence
/// medium - the flow is explicit; the exact meaning of the color/transform
/// block at `+0x2A4` and the `+0x25C` field is inferred from the copies.
pub unsafe fn character_change_select_base_execute_state_on_stage_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    if character_change_select_base.unk_299() == 0 {
        return;
    }

    let mode = platform::read_u16(0x8042_8732) as i32;
    let slot = character_change_select_base.unk_2d8() as i32;
    let states = character_change_select_base.unk_280() as isize;
    // observed: the slot index is a signed int (-1 means "none"), so the
    // element address is formed with signed arithmetic exactly as in the C.
    let state_entry = states.wrapping_add((slot as isize).wrapping_mul(4)) as usize;
    if mode == 3 && platform::read_i32(state_entry) == 3 {
        crate::game::bases::character_change_select_base_init_option(screen);
        crate::game::bases::character_change_select_base_init_decided_character(screen);

        let block_offset = ((character_change_select_base.unk_2dc() as i32) as isize).wrapping_mul(0x0C);
        let block = (screen as isize).wrapping_add(block_offset) as usize;
        let positions_view = CharacterSelectPositions::at(block);
        let x = positions_view.unk_2a4();
        let y = positions_view.unk_2a8();
        let z = positions_view.unk_2ac();

        let preview = (character_change_select_base.unk_2d4() as i32) as isize;
        let actor_address = (screen as isize)
            .wrapping_add(preview.wrapping_mul(4))
            .wrapping_add(0x80) as usize;
        let actor = platform::read_u32(actor_address) as usize;
        let model_view = CharacterSelectModel::at(actor);
        model_view.set_unk_25c(character_change_select_base.unk_2f0());
        model_view.set_unk_22c(x);
        model_view.set_unk_230(y);
        model_view.set_unk_234(z);
        model_view.set_unk_ac(f32::from_bits(x));
        model_view.set_unk_b0(y);
        model_view.set_unk_b4(z);

        call_interface_slot(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2E18));
    } else if mode == 3 || slot < 0 {
        call_interface_slot(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B18));
    } else {
        call_interface_slot(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2C58));
    }
}

// ---------------------------------------------------------------------------
// 0x80602EE0 - final slot confirmation
// ---------------------------------------------------------------------------

/// Confirms the selected player slot, plays the confirmation sound, and
/// dispatches the success or failure state object.
///
/// The function first calls [`crate::game::bases::character_change_select_base_update_remocon`] (first-free /
/// validate slot). If that succeeds it resolves the player object from the
/// global pointer array at `0x80377C88`, calls its vtable slot `+0x20` with
/// `0x900`, and on a non-zero result plays sound `0x79` and dispatches
/// `0x80822B98`. If the slot helper fails, it dispatches `0x80822B18`.
///
/// # Original
/// - Ghidra: `FUN_80602EE0` at `0x80602EE0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80602ee0_FUN_80602ee0.c`
/// - Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// - `screen`: character-change select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call on the player object, one sound call, and one interface
/// dispatch.
///
/// # Safety
/// `screen` must be live; the selected slot must index the `0x80377C88`
/// pointer array; the player object must have a vtable.
///
/// # Confidence
/// medium - the call sequence is explicit; the vtable slot `+0x20` and sound
/// id `0x79` are observed but their semantic roles are inferred.
pub unsafe fn character_change_select_base_execute_state_select_start_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    if crate::platform::in_frame(crate::platform::rel(0x8060_2460u32), || crate::game::bases::character_change_select_base_update_remocon(screen)) == 0 {
        let slot = (character_change_select_base.unk_2d8() as i32) as isize;
        let player_entry = (0x8037_7C88usize as isize)
            .wrapping_add(slot.wrapping_mul(4)) as usize;
        let player = platform::read_u32(player_entry) as usize;
        let vtable = platform::read_u32(player) as usize;
        let method = platform::read_u32(vtable + 0x20) as usize;
        if platform::call2(method, player as u32, 0x900) != 0 {
            // unknown: 0x80195380 queues a sound; 0x79 is an observed UI id.
            platform::call3(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
            call_interface_slot(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B98));
        }
    } else {
        call_interface_slot(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2B18));
    }
}

// ---------------------------------------------------------------------------
// 0x80602FB0 - start the confirm animation
// ---------------------------------------------------------------------------

/// Plays layout animation `4` on the select screen's secondary layout and
/// marks the `+0x296` dirty byte.
///
/// # Original
/// - Ghidra: `FUN_80602FB0` at `0x80602FB0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80602fb0_FUN_80602fb0.c`
/// - Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// - `screen`: character-change select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(screen + 0x90, 4, 0)` and sets `+0x296`.
///
/// # Safety
/// `screen + 0x90` must hold a live layout.
///
/// # Confidence
/// high - two explicit operations.
pub unsafe fn character_change_select_base_initialize_state_button_exit_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    platform::call3(0x800C_92F0, character_change_select_base.layout().addr, 4, 0);
    character_change_select_base.set_unk_296(1);
}

// ---------------------------------------------------------------------------
// 0x80602FF0 - notify when the layout animation finished
// ---------------------------------------------------------------------------

/// Dispatches the state object `0x80822BD8` when the layout animation at
/// `screen + 0x90` has finished.
///
/// # Original
/// - Ghidra: `FUN_80602FF0` at `0x80602FF0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80602ff0_FUN_80602ff0.c`
/// - Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// - `screen`: character-change select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610(screen + 0x90, -1)` and possibly the `+0x228` interface.
///
/// # Safety
/// `screen + 0x90` must be a live layout and `+0x228` a live interface.
///
/// # Confidence
/// high - the query, branch, and dispatch are explicit.
pub unsafe fn character_change_select_base_execute_state_button_exit_anime_end_wait(screen: usize) {
    let character_change_select_base = DCharacterChangeSelectBase::at(screen);
    if platform::call2(0x800C_9610, character_change_select_base.layout().addr, 0xFFFF_FFFF) == 0 {
        call_interface_slot(screen + DCharacterChangeSelectBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2BD8));
    }
}
}

