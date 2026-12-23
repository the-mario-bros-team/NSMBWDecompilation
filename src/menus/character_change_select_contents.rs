//! `dCharacterChangeSelectContents_c`: 18 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DCharacterChangeSelectContents, FBase};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{CharacterSelectContents};
use crate::game::layouts::{CharacterChangeSelectContentsRow4};


/// Constructs a `dCharacterChangeSelectBase_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D1EB0` at `+0x60`, and builds the NW4R layout at `+0x70`. The
/// interface group at `+0x20C..+0x220` is assembled around context
/// `0x80822F60` (the first `dCharacterChangeSelectContents_c` descriptor),
/// then the final interface vtable `0x807D1F00` replaces `+0x20C`. `+0x29C`
/// is cleared and `+0x288` receives the low four bits of the object word at
/// `+0x04`.
///
/// # Original
/// `FUN_80605400`, `0x80605400`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/80605400_FUN_80605400.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`, `+0x20C..+0x220`, `+0x288` and `+0x29C`.
///
/// # Safety
/// `actor` must point to at least 0x2A0 writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dCharacterChangeSelectBase_c` table and vtable family.
pub unsafe fn character_change_select_contents_construct(actor: usize) -> usize {
    let character_change_select_contents = DCharacterChangeSelectContents::at(actor);
    let fbase = FBase::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DCharacterChangeSelectContents::OFFSET_VPTR, crate::platform::rel(0x807D_1EB0));
    abi_call1!(0x800C_8950, actor + DCharacterChangeSelectContents::OFFSET_LAYOUT);
    platform::write_u32(character_change_select_contents.state_mgr_addr() as usize, crate::platform::rel(0x807D_1F30));
    UiStateMgr::at(actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_1F60));
    UiStateMgr::at(actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_1F78));
    UiStateMgr::at(actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR + 0x18,
        actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR + 0x4,
        actor + DCharacterChangeSelectContents::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_2F60u32)
    );
    platform::write_u32(character_change_select_contents.state_mgr_addr() as usize, crate::platform::rel(0x807D_1F00));
    character_change_select_contents.set_unk_29c(0);
    character_change_select_contents.set_unk_288(fbase.params() & 0xF);
    actor
}

// ---------------------------------------------------------------------------
// Wave 116, group 2: `dCharacterChangeSelectContents_c` tail (0x806057B0..0x80606300)
//
// The contents screen owns a layout at `+0x70`, an interface object at `+0x20C`
// and a sibling/base pointer at `+0x208`. Its text objects live at `+0x2A8`,
// `+0x2B0` and `+0x2AC`; the pane handles are bound at `+0x248`, `+0x254` and
// `+0x274`; the cached and live row values are at `+0x284..+0x298`; and the
// dirty/transition flags at `+0x29D..+0x2A0`. The archive name
// `characterChangeSelectContents_05` identifies the screen; the pane names
// `N_cSelectCon_00`, `PbuttonShadow_00` and `T_zanki_01` are passed through
// pointers at `0x807D1DA0`, `0x807D1E18` and `0x807D1E68`.
// Start with [`character_change_select_contents_create_layout`] (the layout) and [`refresh_contents_counter_rows_80606030`] (the row refresh).
// ---------------------------------------------------------------------------

/// Loads the `characterChangeSelectContents_05` layout and binds its panes.
///
/// # Original
/// - Ghidra: `FUN_806057B0` at `0x806057B0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806057b0_FUN_806057b0.c`
///
/// # Arguments
/// - `screen`: contents screen; layout `+0x70`, owner pointer `+0x78`, loaded
///   flag `+0xF4`.
///
/// # Returns
/// `true` when `+0xF4` was non-zero and the layout was built, `false` otherwise.
///
/// # Side effects
/// Dispatches the layout-construction virtual at slot `+0x14`, binds the two
/// named sections, the `0x2`-entry `N_cSelectCon_00` array at `+0x24C`, the
/// `0x8`-entry `PbuttonShadow_00` array at `+0x254` and the `0x4`-entry
/// `T_zanki_01` array at `+0x274`, and stores the layout's owner in `+0x248`.
///
/// # Safety
/// `screen` and the object behind `+0x78` must be live; the layout system must
/// be initialised.
///
/// # Confidence
/// medium - the calls, the binding counts and the two name pointers are
/// literal; the class name is inferred from the neighbouring strings.
pub unsafe fn character_change_select_contents_create_layout(screen: usize) -> bool {
    let character_change_select_contents = DCharacterChangeSelectContents::at(screen);
    let loaded = (character_change_select_contents.layout().resource_accessor() as i32) != 0;
    if loaded {
        // observed: virtual +0x14 receives the layout, the direct class string
        // at 0x807D1E78 and a zero.
        let method = ptr_at(ptr_at(screen + DCharacterChangeSelectContents::OFFSET_LAYOUT + 0x8) + 0x14);
        abi_call3!(method, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, crate::platform::rel(0x807D_1E78u32), 0);

        // unknown: 0x800C8FB0 starts the layout with the class-name pointer.
        abi_call3!(0x800C_8FB0, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, crate::platform::rel(0x807D_1D6Cu32), 1);
        // unknown: 0x800C90F0 binds the A00_Shine pane to the 0x807C66E0 table.
        abi_call4!(0x800C_90F0, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, crate::platform::rel(0x807D_1D7Cu32), crate::platform::rel(0x807C_66E0u32), 1);

        let owner = abi_call1!(0x8000_7220, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT);
        character_change_select_contents.set_unk_248(owner);

        // unknown: 0x800C8D60/8E40/8EB0 collect named pane arrays.
        abi_call4!(0x800C_8D60, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, crate::platform::rel(0x807D_1DA0u32), screen + 0x24C, 2);
        abi_call4!(0x800C_8E40, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, crate::platform::rel(0x807D_1E18u32), screen + 0x254, 8);
        abi_call4!(0x800C_8EB0, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, crate::platform::rel(0x807D_1E68u32), screen + 0x274, 4);
    }
    loaded
}

/// Writes the first counter row and shows its pane.
///
/// # Original
/// - Ghidra: `FUN_80605A20` at `0x80605A20` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605a20_FUN_80605a20.c`
///
/// # Arguments
/// - `screen`: contents screen; values `+0x274`, text object `+0x2A8`, panes
///   `+0x254`.
/// - `index`: row inside the four-entry value array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats `+0x2A8` from `0x807D1EA0` and `+0x274[index]`, then sets the
/// visibility bit of pane `+0x254[index + 2]`.
///
/// # Safety
/// `screen`, its layout and `index` in range must be valid.
///
/// # Confidence
/// medium - the call arguments and offsets are literal; the string at
/// `0x807D1EA0` is passed by address and its content is not in the export.
pub unsafe fn write_contents_counter_row_first_80605a20(screen: usize, index: usize) {
    abi_call4!(
        0x800B_3B60,
        screen + 0x2A8,
        crate::platform::rel(0x807D_1EA0u32),
        CharacterChangeSelectContentsRow4::at(screen + index * 4).unk_274(),
        0
    );
    let pane = ptr_at(screen + (index + 2) * 4 + 0x254);
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);
}

/// Writes the second counter row and shows its pane.
///
/// # Original
/// - Ghidra: `FUN_80605AA0` at `0x80605AA0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605aa0_FUN_80605aa0.c`
///
/// # Arguments
/// - `screen`: contents screen; values `+0x274`, text object `+0x2B0`, panes
///   `+0x254`.
/// - `index`: row inside the four-entry value array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats `+0x2B0` from `0x807D1EA4` and `+0x274[index]`, then sets the
/// visibility bit of pane `+0x254[index + 4]`.
///
/// # Safety
/// `screen`, its layout and `index` in range must be valid.
///
/// # Confidence
/// medium - identical shape to [`write_contents_counter_row_first_80605a20`] with literal offsets.
pub unsafe fn write_contents_counter_row_second_80605aa0(screen: usize, index: usize) {
    abi_call4!(
        0x800B_3B60,
        screen + 0x2B0,
        crate::platform::rel(0x807D_1EA4u32),
        CharacterChangeSelectContentsRow4::at(screen + index * 4).unk_274(),
        0
    );
    let pane = ptr_at(screen + (index + 4) * 4 + 0x254);
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);
}

/// Writes the third counter row and shows its pane.
///
/// # Original
/// - Ghidra: `FUN_80605B20` at `0x80605B20` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605b20_FUN_80605b20.c`
///
/// # Arguments
/// - `screen`: contents screen; values `+0x274`, text object `+0x2AC`, panes
///   `+0x254`.
/// - `index`: row inside the four-entry value array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats `+0x2AC` from `0x807D1EA8` and `+0x274[index]`, then sets the
/// visibility bit of pane `+0x254[index + 6]`.
///
/// # Safety
/// `screen`, its layout and `index` in range must be valid.
///
/// # Confidence
/// medium - identical shape to [`write_contents_counter_row_first_80605a20`] with literal offsets.
pub unsafe fn write_contents_counter_row_third_80605b20(screen: usize, index: usize) {
    abi_call4!(
        0x800B_3B60,
        screen + 0x2AC,
        crate::platform::rel(0x807D_1EA8u32),
        CharacterChangeSelectContentsRow4::at(screen + index * 4).unk_274(),
        0
    );
    let pane = ptr_at(screen + (index + 6) * 4 + 0x254);
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);
}

/// Seventh release-only wrapper of the same family.
///
/// # Original
/// - Ghidra: `FUN_80605500` at `0x80605500` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605500_FUN_80605500.c`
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
/// (`0x4BCB3D5D`).
pub unsafe fn free_object_when_flagged_80605500(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Fourth copy of [`destroy_arrow_member_block_80600b10`], without the redundant outer null test.
///
/// 96-byte body for the registration site next to [`free_object_when_flagged_80605500`].
///
/// # Original
/// - Ghidra: `FUN_80605540` at `0x80605540` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605540_FUN_80605540.c`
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
/// high - instruction-for-instruction the same as [`destroy_arrow_member_block_80600b10`] (displaced
/// `bl 0x8015F9F0` and `bl 0x802B9280` words only).
pub unsafe fn destroy_member_then_free_when_flagged_80605540(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Fifth copy of [`destroy_arrow_member_block_80600b10`], with the redundant outer null test.
///
/// Closes the same registration block as [`destroy_member_then_free_when_flagged_80605540`]; 100-byte body,
/// identical to [`destroy_member_then_free_when_flagged_80600b70`] apart from the `bl` displacements.
///
/// # Original
/// - Ghidra: `FUN_806055a0` at `0x806055A0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806055a0_FUN_806055a0.c`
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
/// high - the duplicate `cmpi cr0,3,r3,0` at `0x806055C0` matches
/// [`destroy_member_then_free_when_flagged_80600b70`] and the rest of the body is the same sequence.
pub unsafe fn destroy_member_then_free_when_flagged_806055a0(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Clears the visibility bit of the pane rows one bank at a time, then shows
/// the row selected by `mode`.
///
/// The compiler emitted two "hide" sweeps with an 8-byte (two-slot) stride:
/// the first visits the pane pointers at `+0x254 + index*4` for
/// `index, index+2, ... < 8`; the second visits `+0x274 + index*4` for
/// `index, index+2, ... < 4`. Both clear bit 0 of the pane's `+0xBB` byte.
/// After that `mode` picks a row builder (or shows one row directly and then
/// runs the builder), and finally the two pane slots `+0x274[index]` and
/// `+0x274[index+2]` are shown again.
///
/// # Original
/// - Ghidra: `FUN_80605ba0` at `0x8060_5BA0` (1164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605ba0_FUN_80605ba0.c`
/// - Raw words: the two sweeps are the `lwz ...,0x254(r8)` /
///   `lwz ...,0x274(r8)` sequences with `addi r8,r8,0x40` (16 slots) plus a
///   `bdnz` tail that steps `r7` by 8 bytes; `rlwinm r0,r0,31,1,31` on
///   `9-index` / `5-index` is the iteration count.
///
/// # Arguments
/// * `screen` - contents screen; pane pointer banks `+0x254` (8 slots) and
///   `+0x274` (4 slots), text objects `+0x2A8`/`+0x2AC`/`+0x2B0`.
/// * `mode` - selects the row builder: `0` -> `write_contents_counter_row_second_80605aa0`, `1` ->
///   `write_contents_counter_row_third_80605b20`, `2` -> `write_contents_counter_row_first_80605a20`, `3`/`4`/`5` show
///   `+0x254[index]` and then call those three; other values do nothing.
/// * `index` - signed row index in the 4-byte slot space.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0xBB` visibility bit of up to eight `+0x254` panes and four
/// `+0x274` panes, and calls one of the three row builders.
///
/// # Safety
/// `screen` and every referenced pane must be valid; `index` outside the
/// banks' range is the caller's responsibility (the original indexes blindly).
///
/// # Confidence
/// high - both sweep bounds, the two-slot stride, the `& 0xFE` clear, the
/// `mode` ladder (`cmpi` against 2/0/1/5/3/4 in that order) and the two final
/// `| 1` stores are literal. The `mode` ladder's compiler-generated
/// signed-overflow guards were proved dead and elided.
pub unsafe fn character_change_select_contents_disp_next_con_picture(screen: usize, mode: u32, index: i32) {
    // Hide bank 0 (pane pointers at +0x254), two slots per step.
    if index < 8 {
        let mut slot = index;
        while slot < 8 {
            let offset = (slot as u32).wrapping_mul(4) as usize;
            let pane = platform::read_u32(screen.wrapping_add(offset) + 0x254) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
            slot += 2;
        }
    }

    // Hide bank 1 (pane pointers at +0x274), two slots per step, four rows.
    if index < 4 {
        let mut slot = index;
        while slot < 4 {
            let offset = (slot as u32).wrapping_mul(4) as usize;
            let pane = platform::read_u32(screen.wrapping_add(offset) + 0x274) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
            slot += 2;
        }
    }

    let row = (index as u32).wrapping_mul(4) as usize;
    match mode {
        2 => crate::platform::in_frame(crate::platform::rel(0x8060_5A20u32), || write_contents_counter_row_first_80605a20(screen, index as usize)),
        0 => crate::platform::in_frame(crate::platform::rel(0x8060_5AA0u32), || write_contents_counter_row_second_80605aa0(screen, index as usize)),
        1 => crate::platform::in_frame(crate::platform::rel(0x8060_5B20u32), || write_contents_counter_row_third_80605b20(screen, index as usize)),
        5 => {
            let pane = platform::read_u32(screen.wrapping_add(row) + 0x254) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
            crate::platform::in_frame(crate::platform::rel(0x8060_5A20u32), || write_contents_counter_row_first_80605a20(screen, index as usize));
        }
        3 => {
            let pane = platform::read_u32(screen.wrapping_add(row) + 0x254) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
            crate::platform::in_frame(crate::platform::rel(0x8060_5AA0u32), || write_contents_counter_row_second_80605aa0(screen, index as usize));
        }
        4 => {
            let pane = platform::read_u32(screen.wrapping_add(row) + 0x254) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
            crate::platform::in_frame(crate::platform::rel(0x8060_5B20u32), || write_contents_counter_row_third_80605b20(screen, index as usize));
        }
        _ => {}
    }

    // Reveal the two rows that the selected builder needs.
    let pair = (index as u32).wrapping_add(2).wrapping_mul(4) as usize;
    let next = platform::read_u32(screen.wrapping_add(pair) + 0x274) as usize;
    LytPane::at(next as usize).set_flags_bb(LytPane::at(next as usize).flags_bb() & 0xFE | 1);
    let current = platform::read_u32(screen.wrapping_add(row) + 0x274) as usize;
    LytPane::at(current as usize).set_flags_bb(LytPane::at(current as usize).flags_bb() & 0xFE | 1);
}


/// Registers the three `dCharacterChangeSelectContents_c` state descriptors.
///
/// The contents sub-screen cycles between `OnStageWait`, `AnimeWait` and
/// `HitAnimeEndWait`. All three use the shared state vtable `0x807D2124` and
/// the destructor [`destroy_contents_state_806067c0`].
///
/// # Original
/// `FUN_80606540`, `0x80606540`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/80606540_FUN_80606540.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 3 0x30-byte descriptors from `0x80822F60` through
/// `0x80822FE0` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all three state strings, the parameter blocks and the
/// shared vtable are explicit.
pub unsafe fn register_contents_states_80606540() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_2F60),
        crate::platform::rel(0x807D_207C), // dCharacterChangeSelectContents_c::StateID_OnStageWait
        crate::platform::rel(0x807D_2124),
        crate::platform::rel(0x807D_2010),
        crate::platform::rel(0x8060_67C0),
        crate::platform::rel(0x8082_2F50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2FA0),
        crate::platform::rel(0x807D_20B4), // dCharacterChangeSelectContents_c::StateID_AnimeWait
        crate::platform::rel(0x807D_2124),
        crate::platform::rel(0x807D_2034),
        crate::platform::rel(0x8060_67C0),
        crate::platform::rel(0x8082_2F90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_2FE0),
        crate::platform::rel(0x807D_20E8), // dCharacterChangeSelectContents_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_2124),
        crate::platform::rel(0x807D_2058),
        crate::platform::rel(0x8060_67C0),
        crate::platform::rel(0x8082_2FD0),
    );
}

/// Destroys one registered `dCharacterChangeSelectContents_c` state object.
///
/// # Original
/// `FUN_806067c0`, `0x806067C0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806067c0_FUN_806067c0.c`.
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
pub unsafe fn destroy_contents_state_806067c0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Rebuilds the two counter rows when their live values changed.
///
/// # Original
/// - Ghidra: `FUN_80606030` at `0x80606030` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606030_FUN_80606030.c`
///
/// # Arguments
/// - `screen`: contents screen; cached/live pairs `+0x28C`/`+0x290` and
///   `+0x294`/`+0x298`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Relatches each changed pair and calls the shared row builder `0x80605BA0`
/// with row `0` or `1`.
///
/// # Safety
/// `screen` and the row builder's pane arrays must be valid.
///
/// # Confidence
/// medium - the two guards and the two calls are literal; `0x80605BA0` is an
/// untranslated local helper, so its parameters are taken from the export.
pub unsafe fn refresh_contents_counter_rows_80606030(screen: usize) {
    let character_change_select_contents = DCharacterChangeSelectContents::at(screen);
    let live = character_change_select_contents.unk_290();
    if character_change_select_contents.unk_28c() != live {
        character_change_select_contents.set_unk_28c(live);
        abi_call3!(crate::platform::rel(0x8060_5BA0), screen, live, 0);
    }

    let live = character_change_select_contents.unk_298();
    if character_change_select_contents.unk_294() != live {
        character_change_select_contents.set_unk_294(live);
        abi_call3!(crate::platform::rel(0x8060_5BA0), screen, live, 1);
    }
}

/// Moves the inner selection marker to the live row when it changed.
///
/// # Original
/// - Ghidra: `FUN_806060A0` at `0x806060A0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806060a0_FUN_806060a0.c`
///
/// # Arguments
/// - `screen`: contents screen; cached/live row `+0x288`/`+0x284`, inner
///   object `+0x208`, setting `+0x2B4`.
///
/// # Returns
/// Nothing; returns early when the cached row already matches.
///
/// # Side effects
/// Clears the four `+0x20C..+0x218` pane visibilities on the inner object,
/// writes its `+0x23C`, sets `+0x248 = 3`, shows pane `+0x20C[row]`, then
/// writes `+0x24C = 2` and `+0x234 = +0x2B4`.
///
/// # Safety
/// `screen`, the inner object and its four row panes must be live; the row
/// must index the four-entry pane array.
///
/// # Confidence
/// high - the early-out, the four clears and every store are literal.
pub unsafe fn move_contents_selection_marker_806060a0(screen: usize) {
    let character_change_select_contents = DCharacterChangeSelectContents::at(screen);
    if (character_change_select_contents.unk_288() as i32) == (character_change_select_contents.unk_284() as i32) {
        return;
    }
    character_change_select_contents.set_unk_288(character_change_select_contents.unk_284());

    let inner = ptr_at(screen + 0x208);
    for row in 0..4 {
        let pane = ptr_at(inner + 0x20C + row * 4);
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }

    let row = character_change_select_contents.unk_288() as i32;
    let inner = ptr_at(screen + 0x208);
    let inner_view = CharacterSelectContents::at(inner);
    inner_view.set_unk_23c(row as u32);
    inner_view.set_unk_248(3);
    let pane = ptr_at(elem(inner + 0x20C, row, 4));
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);

    let setting = character_change_select_contents.unk_2b4();
    let inner = ptr_at(screen + 0x208);
    let inner_view_2 = CharacterSelectContents::at(inner);
    inner_view_2.set_unk_24c(2);
    inner_view_2.set_unk_234(setting);
}

/// Resets the contents layout and clears the transition flags.
///
/// # Original
/// - Ghidra: `FUN_80606140` at `0x80606140` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606140_FUN_80606140.c`
///
/// # Arguments
/// - `screen`: contents screen; layout `+0x70`, pane `+0x248`, flags
///   `+0x29F`/`+0x2A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animation `0`, clears the `+0x248` pane's visible bit and clears the
/// two transition bytes.
///
/// # Safety
/// `screen` and the pane must be live.
///
/// # Confidence
/// high - the call, the visibility update and the two clears are literal.
pub unsafe fn character_change_select_contents_initialize_state_on_stage_wait(screen: usize) {
    let character_change_select_contents = DCharacterChangeSelectContents::at(screen);
    abi_call3!(0x800C_93D0, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, 0, 0);
    let pane = ptr_at(screen + 0x248);
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    character_change_select_contents.set_unk_29f(0);
    character_change_select_contents.set_unk_2a0(0);
}

/// Dispatches the contents state from its two transition flags.
///
/// # Original
/// - Ghidra: `FUN_80606260` at `0x80606260` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606260_FUN_80606260.c`
///
/// # Arguments
/// - `screen`: contents screen; flags `+0x29D`, `+0x29E`, `+0x29F`; interface
///   object `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x29F` is clear and `+0x29E` is set, queues `0x80822FE0`; when
/// `+0x29F` is set, queues `0x80822F60` and clears `+0x29D`.
///
/// # Safety
/// `screen` and its interface object must be live.
///
/// # Confidence
/// high - the guards, the two descriptors and the clear are literal.
pub unsafe fn character_change_select_contents_execute_state_anime_wait(screen: usize) {
    let character_change_select_contents = DCharacterChangeSelectContents::at(screen);
    if character_change_select_contents.unk_29f() == 0 {
        if character_change_select_contents.unk_29e() != 0 {
            vmethod1(screen + DCharacterChangeSelectContents::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2FE0));
        }
    } else {
        vmethod1(screen + DCharacterChangeSelectContents::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2F60));
        character_change_select_contents.set_unk_29d(0);
    }
}

/// Dispatches the contents prompt once animation `-1` has finished.
///
/// # Original
/// - Ghidra: `FUN_80606300` at `0x80606300` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606300_FUN_80606300.c`
///
/// # Arguments
/// - `screen`: contents screen; layout `+0x70`, interface object `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues state object `0x80822FA0` through the interface's virtual `+0x18`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the query, guard and dispatch are literal.
pub unsafe fn character_change_select_contents_execute_state_hit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DCharacterChangeSelectContents::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DCharacterChangeSelectContents::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_2FA0));
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806064e0` at `0x806064E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806064e0_FUN_806064e0.c`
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
/// - Ghidra: `FUN_806064e0` at `0x806064E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806064e0_FUN_806064e0.c`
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
pub unsafe fn call_interface_slot_18_806064e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80606510` at `0x80606510` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606510_FUN_80606510.c`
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
/// - Ghidra: `FUN_80606510` at `0x80606510` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606510_FUN_80606510.c`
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
pub unsafe fn call_interface_slot_c_80606510(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
