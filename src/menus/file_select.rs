//! `dFileSelect_c`: 77 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FileSelectPadTableArray, FileSelectRelArray, FileSelectTableArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DFileSelect, FBase};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{DateFile};
use crate::game::layouts::{FileSelectWindow};
use crate::game::layouts::{MainGame};
use crate::game::layouts::{FileSelectFrame};
use crate::game::layouts::{FileSelectGame};
use crate::game::layouts::{UirFileSelectSlot};
use crate::game::layouts::{UirFileSelectBase};
use crate::game::layouts::{UirFileSelectSlot2};
use crate::game::layouts::{UirFileSelectSlot4};
use crate::game::layouts::{UirFileSelectPad};
use crate::game::layouts::{UirFileSelectInterface};
use crate::game::layouts::{FileSelectRow4};
use crate::game::layouts::{FileSelectSaveSlot};


/// Constructs a `dEventOpeningTitle_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D6750` at `+0x60`, builds the NW4R layout at `+0x74`, and wraps the
/// interface group at `+0x20C..+0x218`. `+0x2D4` receives the low four bits of
/// the object's `+0x04` word and `+0x2D8` is cleared.
///
/// # Original
/// `FUN_80615460`, `0x80615460`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/80615460_FUN_80615460.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`,
/// `+0x20C..+0x224`, `+0x2D4` and `+0x2D8`.
///
/// # Safety
/// `actor` must point to at least `0x2D9` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dEventOpeningTitle_c` table and vtable family.
pub unsafe fn file_select_construct(actor: usize) -> usize {
    let file_select = DFileSelect::at(actor);
    let fbase = FBase::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DFileSelect::OFFSET_VPTR, crate::platform::rel(0x807D_6750));
    abi_call1!(0x800C_8950, actor + DFileSelect::OFFSET_LAYOUT);
    platform::write_u32(file_select.state_mgr_addr() as usize, crate::platform::rel(0x807D_67D0));
    UiStateMgr::at(actor + DFileSelect::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DFileSelect::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_6800));
    UiStateMgr::at(actor + DFileSelect::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_6818));
    UiStateMgr::at(actor + DFileSelect::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DFileSelect::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DFileSelect::OFFSET_STATE_MGR + 0x18,
        actor + DFileSelect::OFFSET_STATE_MGR + 0x4,
        actor + DFileSelect::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_4030u32)
    );
    platform::write_u32(file_select.state_mgr_addr() as usize, crate::platform::rel(0x807D_67A0));
    file_select.set_unk_2d8(0);
    file_select.set_unk_2d4(fbase.params() & 0xF);
    actor
}

// ---------------------------------------------------------------------------
// Wave 38: dFileSelect state handlers (0x80615800..0x80617700)
//
// Thirty bodies from the `dFileSelect_c` family that follows the
// `fileSelectBase` layout loader. All of them share the screen layout used by
// [`game_over_construct::constructor`]: the NW4R layout object at `+0x74`, the state
// interface at `+0x20C` (whose vtable `+0x18` slot is invoked with a state
// descriptor address), the three slot objects at `+0x24C..+0x254`, and the
// mode/index words at `+0x25C..+0x2DC`. The transition targets are the
// `dFileSelect_c` descriptors registered by [`register_file_select_states_80618d00`]; only the
// descriptor addresses are named here, not their state names.
// ---------------------------------------------------------------------------

/// Loads the `fileSelectBase` NW4R archive, layout, animations and panes.
///
/// # Original
/// - Ghidra: `FUN_80615800` at `0x80615800` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615800_FUN_80615800.c`
///
/// # Arguments
/// * `screen` - constructed `dFileSelect_c` family screen object.
///
/// # Returns
/// `true` when the archive loaded, `false` otherwise.
///
/// # Side effects
/// Loads `fileSelectBase/fileSelectBase.arc`, the `fileSelectBase_18.brlyt`
/// layout and its animations/panes, and writes the pane handle at `+0x268`
/// plus the pane words at `+0x26C..+0x294`.
///
/// # Safety
/// `screen`, its layout at `+0x74`, and the NW4R archive API must be valid.
///
/// # Confidence
/// high - the archive, layout, animation and pane strings are explicit; the
/// names of the NW4R helpers are left as addresses.
pub unsafe fn load_file_select_layout_80615800(screen: usize) -> bool {
    let file_select = DFileSelect::at(screen);
    // observed: vtable word is at +0x7C while `this` is +0x74.
    let loaded = abi_call3!(0x800C_8CB0, screen + DFileSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_6710u32), 0);
    if loaded != 0 {
        let vtable = file_select.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, screen + DFileSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_6738u32), 0);
        abi_call3!(0x800C_8FB0, screen + DFileSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_63D8u32), 0x1D);
        abi_call4!(
            0x800C_90F0,
            screen + DFileSelect::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_64D4u32),
            crate::platform::rel(0x807C_6B04u32),
            0x2D
        );
        let handle = abi_call1!(0x8000_7220, screen + DFileSelect::OFFSET_LAYOUT);
        file_select.set_unk_268(handle);
        abi_call4!(
            0x800C_8D60,
            screen + DFileSelect::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_65CCu32),
            screen + 0x26C,
            5
        );
        abi_call5!(
            0x800C_8F20,
            screen + DFileSelect::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_6660u32),
            crate::platform::rel(0x807C_6BB8u32),
            0x32,
            0xB
        );
        abi_call4!(
            0x800C_8EB0,
            screen + DFileSelect::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_66B0u32),
            screen + 0x280,
            3
        );
        let pane = file_select.unk_288();
        let token = call0_ret(0x800C_DC60);
        abi_call5!(0x800C_9A60, pane, token, 2, 0x1D, 0);
        abi_call4!(
            0x800C_8E40,
            screen + DFileSelect::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_66D8u32),
            screen + 0x28C,
            2
        );
        abi_call4!(
            0x800C_8DD0,
            screen + DFileSelect::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_6708u32),
            screen + 0x294,
            2
        );
    }
    loaded != 0
}

/// Returns the first free slot index of the three slot objects.
///
/// # Original
/// - Ghidra: `FUN_80615B50` at `0x80615B50` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615b50_FUN_80615b50.c`
///
/// # Arguments
/// * `screen` - the family screen object; mode word at `+0x2A4`, slots at
///   `+0x24C..+0x254`.
///
/// # Returns
/// The index `0..2` of the first slot whose `+0xE4A` byte is clear, or `3`
/// when all three are set.
///
/// # Side effects
/// None. Reads only.
///
/// # Safety
/// `screen` must be live and the three slot objects at `+0x24C..+0x254` must
/// be valid.
///
/// # Confidence
/// high - the slot loop and the three literal index returns are explicit.
pub unsafe fn find_free_file_slot_80615b50(screen: usize) -> u32 {
    let file_select = DFileSelect::at(screen);
    let mode = file_select.unk_2a4() as i32;
    if mode < 3 {
        let slot = FileSelectRow4::at(screen + mode as usize * 4).unk_24c() as usize;
        let file_view_2 = DateFile::at(slot);
        if file_view_2.unk_e4a() == 0 {
            return mode as u32;
        }
    }
    for (index, offset) in [0x24Cusize, 0x250, 0x254].iter().enumerate() {
        let slot = platform::read_u32(screen + offset) as usize;
        let file_view = DateFile::at(slot);
        if file_view.unk_e4a() == 0 {
            return index as u32;
        }
    }
    3
}

/// Writes a pane text value selected by an index.
///
/// # Original
/// - Ghidra: `FUN_80615BD0` at `0x80615BD0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615bd0_FUN_80615bd0.c`
///
/// # Arguments
/// * `screen` - the family screen object; pane words at `+0x280..+0x284` and
///   the fallback object pointer at `+0x258` (600).
/// * `index` - selects the value word at `0x807C6BE8 + index * 4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9A60` twice with the text token from `0x800CDC60`, on the two
/// pane words selected by `index < 5`.
///
/// # Safety
/// `screen` must be live and `index` must be a valid table index.
///
/// # Confidence
/// medium - the table address and both call pairs are explicit; the text
/// content role is `// inferred:` from the shared `0x800CDC60` token pattern.
pub unsafe fn write_file_select_text_80615bd0(screen: usize, index: usize) {
    let file_select = DFileSelect::at(screen);
    let token = call0_ret(0x800C_DC60);
    let value = FileSelectRelArray::at(crate::platform::rel(0x807C_6BE8)).unk_0(index as usize);
    if index < 5 {
        let first = file_select.unk_280();
        let second = file_select.unk_284();
        abi_call5!(0x800C_9A60, first, token, 0x32, value, 0);
        abi_call5!(0x800C_9A60, second, token, 0x32, value, 0);
    } else {
        let object = file_select.unk_258() as usize;
        let window_view = FileSelectWindow::at(object);
        let first = window_view.unk_210();
        let second = window_view.unk_214();
        abi_call5!(0x800C_9A60, first, token, 0x32, value, 0);
        abi_call5!(0x800C_9A60, second, token, 0x32, value, 0);
    }
}

/// Derives a two-bit status word from two stored flag bytes.
///
/// # Original
/// - Ghidra: `FUN_80615D20` at `0x80615D20` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615d20_FUN_80615d20.c`
///
/// # Arguments
/// * `screen` - the family screen object; index words at `+0x2B4` and
///   `+0x2B8`.
///
/// # Returns
/// `0`, `1` or `2`: `2` when the byte at `0x807C6C26` survives, else `1`
/// when the byte at `0x807C6C24` survives, else `0`.
///
/// # Side effects
/// None. Works on an eight-byte stack buffer.
///
/// # Safety
/// `screen` must be live; the two index words must be smaller than 8.
///
/// # Confidence
/// high - the buffer setup, the two indexed clears and the result choice are
/// explicit.
pub unsafe fn derive_file_select_status_80615d20(screen: usize) -> u8 {
    let file_select = DFileSelect::at(screen);
    // observed: `lhzu`/`sth` copy the two bytes at `0x807C6C24` to `r1+8`,
    // `lbz`/`stb` the byte at `0x807C6C26` to `r1+0xA`; the two `stbx` clear
    // `r1 + 8 + index` with no bounds check, then bytes 1 and 2 are tested.
    let flags = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u8(crate::platform::rel(0x807C_6C24)),
        platform::read_u8(crate::platform::rel(0x807C_6C25)),
        platform::read_u8(crate::platform::rel(0x807C_6C26)),
    ]);
    let base = flags.as_ptr() as u32;
    let first = file_select.unk_2b4();
    let second = file_select.unk_2b8();
    platform::write_u8(base.wrapping_add(first) as usize, 0);
    platform::write_u8(base.wrapping_add(second) as usize, 0);
    let mut result: u8 = 0;
    if platform::read_u8(base as usize + 1) != 0 {
        result = 1;
    }
    if platform::read_u8(base as usize + 2) != 0 {
        result = 2;
    }
    result
}

/// Advances a slot index by `step`, skipping occupied slots.
///
/// # Original
/// - Ghidra: `FUN_80615E80` at `0x80615E80` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615e80_FUN_80615e80.c`
///
/// # Arguments
/// * `screen` - the family screen object; slots at `+0x24C..+0x254`.
/// * `slot` - address of the counter word.
/// * `step` - index delta, usually `+1` or `-1`.
///
/// # Returns
/// Nothing. The clamped result is stored through `slot`.
///
/// # Side effects
/// Writes the counter word. Clamps the candidate to `0..=2`, then walks
/// forward by `step` while the slot's `+0xE4A` byte is set.
///
/// # Safety
/// `screen` and `slot` must be live; the slot objects must be valid.
///
/// # Confidence
/// high - the clamp ranges and the walk loop are explicit.
pub unsafe fn advance_file_select_slot_80615e80(screen: usize, slot: usize, step: i32) {
    let slot_fields = UirFileSelectSlot::at(slot);
    let mut value = slot_fields.unk_0().wrapping_add(step as u32);
    if (value as i32) < 0 {
        slot_fields.set_unk_0(0);
        return;
    }
    if (value as i32) > 2 {
        slot_fields.set_unk_0(2);
        return;
    }
    let mut base = screen + value as usize * 4;
    loop {
        if value == slot_fields.unk_0() {
            return;
        }
        let object = UirFileSelectBase::at(base).unk_24c() as usize;
        if FileSelectSaveSlot::at(object).unk_e4a() == 0 {
            break;
        }
        value = value.wrapping_add(step as u32);
        base = base.wrapping_add(step as usize * 4);
        // observed: `cmpli`/`bgtlr`, so the bound is unsigned.
        if value > 2 {
            return;
        }
    }
    slot_fields.set_unk_0(value);
}

/// Rebuilds the three slot states and shows the layout panes.
///
/// # Original
/// - Ghidra: `FUN_80615F00` at `0x80615F00` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615f00_FUN_80615f00.c`
///
/// # Arguments
/// * `screen` - the family screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the `0x800C9500`/`0x800C9560` layout passes, stops animations
/// `0x1F..0x21` and `2/1/0xF/0xD/0`, writes `+0xE49/+0xE4C/+0xE50` for each
/// slot object, clears `+0x2DB/+0x2DC`, sets `+0x2C4` to `2`, and calls the
/// `+0x10` virtual on the `+0x74` layout object.
///
/// # Safety
/// `screen`, the three slot objects and the NW4R layout must be live.
///
/// # Confidence
/// high - every animation id, byte write and call is explicit.
pub unsafe fn file_select_initialize_state_start_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    abi_call1!(0x800C_9500, screen + DFileSelect::OFFSET_LAYOUT);
    for id in [0x1Fu32, 0x20, 0x21, 2, 1, 0xF, 0xD, 0xE, 0] {
        abi_call3!(0x800C_93D0, screen + DFileSelect::OFFSET_LAYOUT, id, 0);
    }
    for offset in [0x24Cusize, 0x250, 0x254] {
        let slot = platform::read_u32(screen + offset) as usize;
        let file_view = DateFile::at(slot);
        file_view.set_unk_e49(0);
        file_view.set_unk_e4c(1);
        file_view.set_unk_e50(1);
    }
    file_select.set_unk_2db(0);
    file_select.set_unk_2dc(0);
    file_select.set_unk_2c4(2);
    let pane = file_select.unk_268() as usize;
    let byte = LytPane::at(pane as usize).flags_bb();
    LytPane::at(pane as usize).set_flags_bb(byte & 0xFE | 1);
    abi_call1!(0x800C_9560, screen + DFileSelect::OFFSET_LAYOUT);
    // observed: vtable word is at +0x7C while `this` is +0x74.
    let vtable = file_select.layout().sub_vtable() as usize;
    let slot = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
    abi_call1!(slot, screen + DFileSelect::OFFSET_LAYOUT);
}

/// Hides the three panes of the window and buttons, then starts animations `0`,
/// `0xD` and `0xE` with which they come in.
///
/// # Original
/// - Ghidra: `FUN_80616110` at `0x80616110` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616110_FUN_80616110.c`
///
/// # Arguments
/// * `screen` - the family screen object; slots at `+0x24C..+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animations `0`, `0xD`, `0xE` of the layout at `+0x74` and clears the
/// low bit of the byte at `+0xBB` of each slot's `+0xDF4` object.
///
/// # Safety
/// `screen` and the three slot objects must be live.
///
/// # Confidence
/// high - the three animation starts and the three byte clears are explicit.
pub unsafe fn file_select_initialize_state_open_wait(screen: usize) {
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0, 0);
    for offset in [0x24Cusize, 0x250, 0x254] {
        let slot = platform::read_u32(screen + offset) as usize;
        let file_view = DateFile::at(slot);
        let object = file_view.unk_df4() as usize;
        let byte = LytPane::at(object as usize).flags_bb();
        LytPane::at(object as usize).set_flags_bb(byte & 0xFE);
    }
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xD, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xE, 0);
}

/// Transitions to descriptor `0x808240F0` when no animation is running.
///
/// # Original
/// - Ghidra: `FUN_806161B0` at `0x806161B0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806161b0_FUN_806161b0.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animations `0`, `0xD` and `0xE` are all idle (`0x800C9610` returns
/// zero), invokes the `+0x18` virtual on `+0x20C` with descriptor
/// `0x808240F0`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the three idle checks and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_open_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0) == 0
        && abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xD) == 0
        && abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xE) == 0
    {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_40F0));
    }
}

/// Hides the panes, then starts animations `0xD` and `0xE`: only the two buttons
/// come in.
///
/// # Original
/// - Ghidra: `FUN_80616270` at `0x80616270` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616270_FUN_80616270.c`
///
/// # Arguments
/// * `screen` - the family screen object; slots at `+0x24C..+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the low bit of the byte at `+0xBB` of each slot's `+0xDF4` object,
/// then stops animations `0xD` and `0xE`.
///
/// # Safety
/// `screen` and the three slot objects must be live.
///
/// # Confidence
/// high - the three byte clears and the two animation stops are explicit.
pub unsafe fn file_select_initialize_state_multi_buttn_on_stage_anime_end_wait(screen: usize) {
    for offset in [0x24Cusize, 0x250, 0x254] {
        let slot = platform::read_u32(screen + offset) as usize;
        let file_view = DateFile::at(slot);
        let object = file_view.unk_df4() as usize;
        let byte = LytPane::at(object as usize).flags_bb();
        LytPane::at(object as usize).set_flags_bb(byte & 0xFE);
    }
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xD, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xE, 0);
}

/// Transitions to descriptor `0x808240F0` when animations `0xD`/`0xE` are idle.
///
/// # Original
/// - Ghidra: `FUN_80616300` at `0x80616300` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616300_FUN_80616300.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animations `0xD` and `0xE` are both idle, invokes the `+0x18` virtual
/// on `+0x20C` with descriptor `0x808240F0`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the two idle checks and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_multi_buttn_on_stage_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xD) == 0
        && abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xE) == 0
    {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_40F0));
    }
}

/// Moves the selected slot to the front/back panes and plays sound `0x78`.
///
/// # Original
/// - Ghidra: `FUN_80616380` at `0x80616380` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616380_FUN_80616380.c`
///
/// # Arguments
/// * `screen` - the family screen object; index words at `+0x2A4` and
///   `+0x2A8`, slots at `+0x24C..+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `4` to the target slot's `+0xDD8` when the index is below `3`,
/// otherwise runs the layout pass and stops animation `0x28` or `0x29`;
/// plays sound `0x78` through the manager at `0x8042A488`; then writes `1`
/// to the `+0x2A4` slot's `+0xDD8`, or stops animation `0x22`/`0x23`.
///
/// # Safety
/// `screen`, the slot objects and the sound manager must be live.
///
/// # Confidence
/// high - both index branches and every stop/sound call are explicit.
pub unsafe fn file_select_initialize_state_button_select_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let mut layout_pass = false;
    let back = file_select.unk_2a8() as i32;
    if back >= 0 {
        if back < 3 {
            let slot = FileSelectRow4::at(screen + back as usize * 4).unk_24c() as usize;
            let slot_fields = UirFileSelectSlot2::at(slot);
            slot_fields.set_unk_dd8(4);
        } else {
            abi_call1!(0x800C_9500, screen + DFileSelect::OFFSET_LAYOUT);
            layout_pass = true;
            if back == 3 {
                abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x28, 0);
            } else {
                abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x29, 0);
            }
        }
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x78,
            1
        );
    }
    let current = file_select.unk_2a4() as i32;
    if current < 3 {
        let slot = FileSelectRow4::at(screen + current as usize * 4).unk_24c() as usize;
        let file_view = DateFile::at(slot);
        file_view.set_unk_dd8(1);
    } else {
        if !layout_pass {
            abi_call1!(0x800C_9500, screen + DFileSelect::OFFSET_LAYOUT);
        }
        if current == 3 {
            abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x22, 0);
        } else {
            abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x23, 0);
        }
        if back < 0 {
            file_select.set_unk_2a8(0);
        }
    }
}

/// Transitions to descriptor `0x80824130` when the slot is armed or idle.
///
/// # Original
/// - Ghidra: `FUN_806164B0` at `0x806164B0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806164b0_FUN_806164b0.c`
///
/// # Arguments
/// * `screen` - the family screen object; mode word at `+0x2A4`, layout at
///   `+0x74`, interface at `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `+0x2A4` slot's `+0xE4D` byte is clear (or, for index `>= 3`,
/// when animation `0xFFFFFFFF` is idle), invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x80824130`.
///
/// # Safety
/// `screen` and the slot objects must be live.
///
/// # Confidence
/// high - the armed/idle branches and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_button_select_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let mode = file_select.unk_2a4() as i32;
    let ready = if mode < 3 {
        let slot = FileSelectRow4::at(screen + mode as usize * 4).unk_24c() as usize;
        let file_view = DateFile::at(slot);
        file_view.unk_e4d() == 0
    } else {
        abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0
    };
    if ready {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4130));
    }
}

/// Handles file-select input and dispatches the matching state.
///
/// # Original
/// - Ghidra: `FUN_80616590` at `0x80616590` (872 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616590_FUN_80616590.c`
///
/// # Arguments
/// * `screen` - the family screen object; mode/index words at
///   `+0x2A4/+0x2A8/+0x2AC/+0x2CC/+0x2D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the pad bits from the frame array at `0x80429F50` (player index at
/// `0x8042A464`) and adjusts the index by bits `1/4/8`: `+1`/`-1` inside
/// `0..2`, jump to `3`/`4` otherwise, back to a slot on bit `2`. When the
/// index is unchanged it probes the view object at `0x8042A468` (`+0x20` slot
/// with `0x900`) and either transitions to `0x80824230`/`0x80824270`,
/// `0x80824170` or `0x808241B0`, or plays sounds `0x7A`/`0x7B`/`0xA0`/`0xA1`
/// through the manager at `0x8042A488`. When the index changed it stores the
/// old index at `+0x2A8` and transitions to `0x808240F0`.
///
/// # Safety
/// `screen`, the frame array, the view object and the sound manager must be
/// live.
///
/// # Confidence
/// medium - flow and all addresses are explicit; the pad-bit roles are
/// `// inferred:` from the shared select-screen input pattern.
pub unsafe fn file_select_execute_state_select_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let player_index = platform::read_u32(0x8042_A464) as usize;
    let record = FileSelectRow4::at(frame_array + player_index * 4).unk_4() as usize;
    let frame_view = FileSelectFrame::at(record);
    let read_flags = || frame_view.unk_1c();

    let mut selected = file_select.unk_2a4() as i32;
    if selected < 3 {
        let flags = read_flags();
        if flags & 1 == 0 {
            if flags & 8 == 0 {
                if flags & 4 != 0 && selected < 2 {
                    selected += 1;
                    file_select.set_unk_2cc(selected as u32);
                }
            } else if selected > 0 {
                selected -= 1;
                file_select.set_unk_2cc(selected as u32);
            }
        } else if selected < 2 {
            selected = 3;
        } else {
            selected = 4;
        }
    } else {
        let flags = read_flags();
        if flags & 2 != 0 {
            file_select.set_unk_2a8(selected as u32);
            if selected != 3 {
                file_select.set_unk_2a4(2);
            } else if (file_select.unk_2cc() as i32) < 2 {
                let back = file_select.unk_2cc() as i32;
                file_select.set_unk_2a4(back as u32);
            } else {
                file_select.set_unk_2a4(0);
            }
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_40F0));
            return;
        }
        if selected == 4 {
            if flags & 8 != 0 {
                selected = 3;
                file_select.set_unk_2d0(3);
            }
        } else if selected == 3 && flags & 4 != 0 {
            selected = 4;
            file_select.set_unk_2d0(4);
        }
    }

    if selected == (file_select.unk_2a4() as i32) {
        if abi_call1!(0x800B_53A0, 0) == 0 {
            let view = platform::read_u32(0x8042_A468) as usize;
            if vmethod1(view, 0x20, 0x900) == 0 {
                let flags = read_flags();
                if flags & 0x10 == 0 {
                    if flags & 0x1000 != 0 {
                        let free = find_free_file_slot_80615b50(screen) as i32;
                        if free == 3 {
                            abi_call3!(
                                0x8019_5380,
                                platform::read_u32(0x8042_A488),
                                0x7B,
                                1
                            );
                        } else {
                            file_select.set_unk_25c(1);
                            file_select.set_unk_2ac(free as u32);
                            if selected < 3 {
                                vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4230));
                            } else {
                                vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4270));
                            }
                            abi_call3!(
                                0x8019_5380,
                                platform::read_u32(0x8042_A488),
                                0xA1,
                                1
                            );
                        }
                    }
                } else {
                    let free = find_free_file_slot_80615b50(screen) as i32;
                    if free == 3 {
                        abi_call3!(
                            0x8019_5380,
                            platform::read_u32(0x8042_A488),
                            0x7B,
                            1
                        );
                    } else {
                        file_select.set_unk_2da(0);
                        file_select.set_unk_25c(0);
                        file_select.set_unk_2ac(free as u32);
                        if selected < 3 {
                            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4230));
                        } else {
                            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4270));
                        }
                        abi_call3!(
                            0x8019_5380,
                            platform::read_u32(0x8042_A488),
                            0xA0,
                            1
                        );
                    }
                }
            } else {
                if selected < 3 {
                    let slot = platform::read_u32(
                        screen + selected as usize * 4 + 0x24C,
                    ) as usize;
                    let slot_fields = UirFileSelectSlot4::at(slot);
                    slot_fields.set_unk_e4e(1);
                }
                vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4170));
            }
        } else {
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x7A,
                1
            );
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_41B0));
        }
    } else {
        file_select.set_unk_2a8(file_select.unk_2a4());
        file_select.set_unk_2a4(selected as u32);
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_40F0));
    }
}

/// Shows pane `0x26`/`0x27` for the selected slot and plays sound `0x79`.
///
/// # Original
/// - Ghidra: `FUN_80616930` at `0x80616930` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616930_FUN_80616930.c`
///
/// # Arguments
/// * `screen` - the family screen object; mode word at `+0x2A4`, layout at
///   `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `2` to the selected slot's `+0xDD8` when the index is below `3`,
/// otherwise stops animation `0x26` or `0x27`; always plays sound `0x79`
/// through the manager at `0x8042A488`.
///
/// # Safety
/// `screen` and the sound manager must be live.
///
/// # Confidence
/// high - the index branches, the stop id and the sound id are explicit.
pub unsafe fn file_select_initialize_state_button_hit_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let mode = file_select.unk_2a4() as i32;
    if mode < 3 {
        let slot = FileSelectRow4::at(screen + mode as usize * 4).unk_24c() as usize;
        let file_view = DateFile::at(slot);
        file_view.set_unk_dd8(2);
    } else if mode == 3 {
        abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x26, 0);
    } else {
        abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x27, 0);
    }
    abi_call3!(
        0x8019_5380,
        platform::read_u32(0x8042_A488),
        0x79,
        1
    );
}

/// Transitions to descriptor `0x808241F0` when the slot is armed or idle.
///
/// # Original
/// - Ghidra: `FUN_806169B0` at `0x806169B0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806169b0_FUN_806169b0.c`
///
/// # Arguments
/// * `screen` - the family screen object; mode word at `+0x2A4`, layout at
///   `+0x74`, interface at `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `+0x2A4` slot's `+0xE4D` byte is clear (or, for index `>= 3`,
/// when animation `0xFFFFFFFF` is idle), invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x808241F0`.
///
/// # Safety
/// `screen` and the slot objects must be live.
///
/// # Confidence
/// high - the armed/idle branches and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_button_hit_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let mode = file_select.unk_2a4() as i32;
    let ready = if mode < 3 {
        let slot = FileSelectRow4::at(screen + mode as usize * 4).unk_24c() as usize;
        let file_view = DateFile::at(slot);
        file_view.unk_e4d() == 0
    } else {
        abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0
    };
    if ready {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_41F0));
    }
}

/// Starts animations `0x2A` and `0x2B`: the two buttons go out.
///
/// # Original
/// - Ghidra: `FUN_80616B80` at `0x80616B80` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616b80_FUN_80616b80.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animations `0x2A` and `0x2B` of the layout.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the two start calls are explicit.
pub unsafe fn file_select_initialize_state_multi_button_exit_anime_end_wait(screen: usize) {
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x2A, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x2B, 0);
}

/// Transitions to descriptor `0x808242B0` when animation `0xFFFFFFFF` is idle.
///
/// # Original
/// - Ghidra: `FUN_80616BD0` at `0x80616BD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616bd0_FUN_80616bd0.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x808242B0`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the idle check and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_multi_button_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_42B0));
    }
}

/// Shows pane `0` or `3` depending on the mode word, then stops `0xF`.
///
/// # Original
/// - Ghidra: `FUN_80616C40` at `0x80616C40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616c40_FUN_80616c40.c`
///
/// # Arguments
/// * `screen` - the family screen object; mode word at `+0x25C`, layout at
///   `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`write_file_select_text_80615bd0`] with index `0` when `+0x25C` is zero, else with
/// index `3`; then stops animation `0xF`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the mode choice and the stop call are explicit.
pub unsafe fn file_select_initialize_state_info_window_on_stage_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    if (file_select.unk_25c() as i32) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 0));
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 3));
    }
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xF, 0);
}

/// Transitions to descriptor `0x808241F0` when animation `0xFFFFFFFF` is idle.
///
/// # Original
/// - Ghidra: `FUN_80616CA0` at `0x80616CA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616ca0_FUN_80616ca0.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x808241F0`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the idle check and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_info_window_on_stage_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_41F0));
    }
}

/// Marks the previous slot back-pane and the current slot front-pane.
///
/// # Original
/// - Ghidra: `FUN_80616DC0` at `0x80616DC0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616dc0_FUN_80616dc0.c`
///
/// # Arguments
/// * `screen` - the family screen object; index words at `+0x2AC` and
///   `+0x2B0`, slots at `+0x24C..+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x2B0 >= 0`, writes `4` to that slot's `+0xDD8` and plays sound
/// `0x78`; always writes `1` to the `+0x2AC` slot's `+0xDD8`.
///
/// # Safety
/// `screen` and the slot objects must be live.
///
/// # Confidence
/// high - both slot writes and the sound call are explicit.
pub unsafe fn file_select_initialize_state_from_copy_or_delete_button_select_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let previous = file_select.unk_2b0() as i32;
    if previous >= 0 {
        let slot = FileSelectRow4::at(screen + previous as usize * 4).unk_24c() as usize;
        let file_view_2 = DateFile::at(slot);
        file_view_2.set_unk_dd8(4);
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x78,
            1
        );
    }
    let current = file_select.unk_2ac() as i32;
    let slot = FileSelectRow4::at(screen + current as usize * 4).unk_24c() as usize;
    let file_view = DateFile::at(slot);
    file_view.set_unk_dd8(1);
}

/// Handles slot-selection input and dispatches the matching state.
///
/// # Original
/// - Ghidra: `FUN_80616EA0` at `0x80616EA0` (468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80616ea0_FUN_80616ea0.c`
///
/// # Arguments
/// * `screen` - the family screen object; mode/index words at
///   `+0x25C/+0x2AC/+0x2B0/+0x2B4/+0x2C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies bits `8` and `4` from the pad record through [`advance_file_select_slot_80615e80`]; when
/// the index is unchanged it probes the view object at `0x8042A468` and
/// transitions to `0x808243F0`/`0x808249B0` (plus `0x80824370` via
/// `0x800B53A0`), or plays sound `0x79`; when changed it stores the old
/// index at `+0x2B0` and transitions to `0x808241F0`.
///
/// # Safety
/// `screen`, the frame array, the view object and the sound manager must be
/// live.
///
/// # Confidence
/// medium - flow and all addresses are explicit; the pad-bit roles are
/// `// inferred:` from the shared select-screen input pattern.
pub unsafe fn file_select_execute_state_from_copy_or_delete_file_select(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let player_index = platform::read_u32(0x8042_A464) as usize;
    let record = FileSelectRow4::at(frame_array + player_index * 4).unk_4() as usize;
    let frame_view = FileSelectFrame::at(record);
    let read_flags = || frame_view.unk_1c();

    let mut selected = file_select.unk_2ac() as i32;
    let mut candidate = crate::platform::GuestLocal::new( selected);
    if read_flags() & 8 != 0 {
        advance_file_select_slot_80615e80(screen, (candidate.as_mut_ptr() as *mut i32) as usize, -1);
    }
    if read_flags() & 4 != 0 {
        advance_file_select_slot_80615e80(screen, (candidate.as_mut_ptr() as *mut i32) as usize, 1);
    }
    selected = *candidate;

    if selected == (file_select.unk_2ac() as i32) {
        if abi_call1!(0x800B_53A0, 0) == 0 {
            let view = platform::read_u32(0x8042_A468) as usize;
            if vmethod1(view, 0x20, 0x900) != 0 {
                abi_call3!(
                    0x8019_5380,
                    platform::read_u32(0x8042_A488),
                    0x79,
                    1
                );
                if (file_select.unk_25c() as i32) == 0 {
                    file_select.set_unk_2b4(selected as u32);
                    let slot = platform::read_u32(
                        screen + selected as usize * 4 + 0x24C,
                    ) as usize;
                    let slot_fields = UirFileSelectSlot4::at(slot);
                    slot_fields.set_unk_dd8(2);
                    vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_43F0));
                } else {
                    file_select.set_unk_2c8(selected as u32);
                    let slot = platform::read_u32(
                        screen + selected as usize * 4 + 0x24C,
                    ) as usize;
                    let slot_fields_2 = UirFileSelectSlot4::at(slot);
                    slot_fields_2.set_unk_dd8(2);
                    vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_49B0));
                }
            }
        } else {
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x7A,
                1
            );
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4370));
        }
    } else {
        file_select.set_unk_2b0(file_select.unk_2ac());
        file_select.set_unk_2ac(selected as u32);
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_42F0));
    }
}

/// Transitions to descriptor `0x808240B0` when animation `0xFFFFFFFF` is idle.
///
/// # Original
/// - Ghidra: `FUN_80617110` at `0x80617110` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617110_FUN_80617110.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x808240B0`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the idle check and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_info_window_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_40B0));
    }
}

/// Transitions to descriptor `0x80824430` when animation `0xFFFFFFFF` is idle.
///
/// # Original
/// - Ghidra: `FUN_806171C0` at `0x806171C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806171c0_FUN_806171c0.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x80824430`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the idle check and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_from_copy_decision_info_window_exit(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4430));
    }
}

/// Shows pane `1` and stops animation `0xF`.
///
/// # Original
/// - Ghidra: `FUN_80617230` at `0x80617230` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617230_FUN_80617230.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`write_file_select_text_80615bd0`] with index `1`, then stops animation `0xF`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the index and the stop call are explicit.
pub unsafe fn file_select_initialize_state_to_copy_info_window_on_stage(screen: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 1));
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xF, 0);
}

/// Transitions to descriptor `0x80824470` when animation `0xFFFFFFFF` is idle.
///
/// # Original
/// - Ghidra: `FUN_80617270` at `0x80617270` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617270_FUN_80617270.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x80824470`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the idle check and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_to_copy_info_window_on_stage(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4470));
    }
}

/// Marks the previous slot back-pane and the current slot front-pane.
///
/// # Original
/// - Ghidra: `FUN_80617360` at `0x80617360` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617360_FUN_80617360.c`
///
/// # Arguments
/// * `screen` - the family screen object; index words at `+0x2B8` and
///   `+0x2BC` (700), slots at `+0x24C..+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x2BC >= 0`, writes `4` to that slot's `+0xDD8` and plays sound
/// `0x78`; always writes `1` to the `+0x2B8` slot's `+0xDD8`.
///
/// # Safety
/// `screen` and the slot objects must be live.
///
/// # Confidence
/// high - both slot writes and the sound call are explicit.
pub unsafe fn file_select_initialize_state_to_copy_button_select_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let previous = file_select.unk_2bc() as i32;
    if previous >= 0 {
        let slot = FileSelectRow4::at(screen + previous as usize * 4).unk_24c() as usize;
        let file_view_2 = DateFile::at(slot);
        file_view_2.set_unk_dd8(4);
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x78,
            1
        );
    }
    let current = file_select.unk_2b8() as i32;
    let slot = FileSelectRow4::at(screen + current as usize * 4).unk_24c() as usize;
    let file_view = DateFile::at(slot);
    file_view.set_unk_dd8(1);
}

/// Handles slot-selection input and dispatches the matching state.
///
/// # Original
/// - Ghidra: `FUN_80617440` at `0x80617440` (380 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617440_FUN_80617440.c`
///
/// # Arguments
/// * `screen` - the family screen object; index words at `+0x2B4/+0x2B8`
///   and `+0x2BC` (700).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies bits `8` and `4` from the pad record to the `+0x2B8` index with
/// the same guard pattern as [`file_select_execute_state_from_copy_or_delete_file_select`]; when the index is unchanged it
/// probes the view object at `0x8042A468` and transitions to `0x808245B0` or
/// `0x808244F0` (plus sound `0x79`/`0x7A`); when changed it stores the old
/// index at `+0x2BC` and transitions to `0x80824470`.
///
/// # Safety
/// `screen`, the frame array, the view object and the sound manager must be
/// live.
///
/// # Confidence
/// medium - flow and all addresses are explicit; the pad-bit roles are
/// `// inferred:` from the shared select-screen input pattern.
pub unsafe fn file_select_execute_state_to_copy_file_select(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let player_index = platform::read_u32(0x8042_A464) as usize;
    let record = FileSelectRow4::at(frame_array + player_index * 4).unk_4() as usize;
    let frame_view = FileSelectFrame::at(record);
    let flags = frame_view.unk_1c();

    let current = file_select.unk_2b8() as i32;
    let mut candidate = current;
    if flags & 8 != 0 && current > 0 {
        candidate = current - 1;
        if candidate == (file_select.unk_2b4() as i32) {
            candidate = current - 2;
            if candidate < 0 {
                return;
            }
        }
    }
    // observed: iVar3 mirrors the candidate until the +1/+2 growth steps
    // below rewrite it; the outer test uses C short-circuit ordering.
    let mut selected = candidate;
    let enter = if flags & 4 == 0 || candidate > 1 {
        true
    } else {
        selected = candidate + 1;
        if selected != (file_select.unk_2b4() as i32) {
            true
        } else {
            selected = candidate + 2;
            selected < 3
        }
    };
    if !enter {
        return;
    }

    if selected == current {
        if abi_call1!(0x800B_53A0, 0) == 0 {
            let view = platform::read_u32(0x8042_A468) as usize;
            if vmethod1(view, 0x20, 0x900) != 0 {
                abi_call3!(
                    0x8019_5380,
                    platform::read_u32(0x8042_A488),
                    0x79,
                    1
                );
                vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_45B0));
            }
        } else {
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x7A,
                1
            );
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_44F0));
        }
    } else {
        file_select.set_unk_2bc(current as u32);
        file_select.set_unk_2b8(selected as u32);
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4470));
    }
}

/// Transitions to descriptor `0x80824570` when animation `0xFFFFFFFF` is idle.
///
/// # Original
/// - Ghidra: `FUN_80617650` at `0x80617650` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617650_FUN_80617650.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x80824570`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the idle check and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_to_copy_cancel_window_exit(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4570));
    }
}

/// Shows pane `0` and stops animation `0xF`.
///
/// # Original
/// - Ghidra: `FUN_806176C0` at `0x806176C0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806176c0_FUN_806176c0.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`write_file_select_text_80615bd0`] with index `0`, then stops animation `0xF`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the index and the stop call are explicit.
pub unsafe fn file_select_initialize_state_from_copy_info_window_on_stage(screen: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 0));
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xF, 0);
}

/// Transitions to descriptor `0x80824330` when animation `0xFFFFFFFF` is idle.
///
/// # Original
/// - Ghidra: `FUN_80617700` at `0x80617700` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617700_FUN_80617700.c`
///
/// # Arguments
/// * `screen` - the family screen object; layout at `+0x74`, interface at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, invokes the `+0x18` virtual on
/// `+0x20C` with descriptor `0x80824330`.
///
/// # Safety
/// `screen` and the NW4R layout must be live.
///
/// # Confidence
/// high - the idle check and the target descriptor are explicit.
pub unsafe fn file_select_execute_state_from_copy_info_window_on_stage(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4330));
    }
}

// ---------------------------------------------------------------------------
// Wave 53: `dFileSelect_c` confirmation/delete handlers (0x80617860..0x80618AC0)
//
// Continuation of the screen started by the wave-38 pass. The object owns the
// `fileSelectBase` layout at `+0x74`, the message/interface object at `+0x20C`,
// the three per-player sub-object pointers at `+0x24C` (indexed by `+0x2B4`,
// `+0x2B8` and `+0x2C8`), the mode word at `+0x25C`, the menu choice at
// `+0x260` with its previous value at `+0x264`, and the flags `+0x2C0`,
// `+0x2C4`, `+0x2DA`. The descriptor addresses are the entries registered by
// [`register_file_select_states_80618d00`]; their names are quoted from that registration table so the
// transitions are readable. Field roles marked `// inferred:` come from the
// branch targets, not from debug types.
// ---------------------------------------------------------------------------

/// Transitions to `CopyNoSelectButtonOff` when the layout animation finishes.
///
/// # Original
/// - Ghidra: `FUN_80617860` at `0x80617860` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617860_FUN_80617860.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, transitions to descriptor `0x808245F0`
/// (`dFileSelect_c::StateID_CopyNoSelectButtonOff`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_copy_decision_window_exit(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_45F0));
    }
}

/// Recomputes the `+0x2C0` selection byte and refreshes the sub-button state.
///
/// # Original
/// - Ghidra: `FUN_806178d0` at `0x806178D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806178d0_FUN_806178d0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; result cached at `+0x2C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80615D20`, stores its byte in the `+0x2C0` word, then calls
/// [`restart_file_select_pane_anim_80615d90`] with that value and mode `0`.
///
/// # Safety
/// `screen` must be live and `0x80615D20` must receive it as `this`.
///
/// # Confidence
/// medium - the C shows `FUN_80615d20()` without arguments; the screen is
/// `// inferred:` because the byte it returns is derived from the `+0x2B4`/
/// `+0x2B8` fields and the next call passes `screen` explicitly.
pub unsafe fn file_select_initialize_state_copy_no_select_button_off(screen: usize) {
    let file_select = DFileSelect::at(screen);
    // observed: Ghidra drops the `this` argument of 0x80615D20.
    let value = abi_call1!(crate::platform::rel(0x8061_5D20), screen);
    file_select.set_unk_2c0(value);
    abi_call3!(crate::platform::rel(0x8061_5D90), screen, value, 0);
}

/// Transitions to `CopyButtonMoveEndWait` when the layout animation finishes.
///
/// # Original
/// - Ghidra: `FUN_80617910` at `0x80617910` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617910_FUN_80617910.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, transitions to descriptor `0x80824630`
/// (`dFileSelect_c::StateID_CopyButtonMoveEndWait`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_copy_no_select_button_off(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4630));
    }
}

/// Delegates to the two pane-index refreshers `0x80615CC0`/`0x80615CF0`.
///
/// # Original
/// - Ghidra: `FUN_80617980` at `0x80617980` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617980_FUN_80617980.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen passed on to both refreshers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x2A0` pane index twice, once from the `+0x2B4` table and once
/// from the `+0x2B8` table.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// medium - the C prints the first call without arguments, but register `r3`
/// still holds `screen`; the second call names it explicitly.
pub unsafe fn file_select_initialize_state_copy_button_move_end_wait(screen: usize) {
    // observed: Ghidra drops the `this` argument of 0x80615CC0.
    abi_call1!(crate::platform::rel(0x8061_5CC0), screen);
    abi_call1!(crate::platform::rel(0x8061_5CF0), screen);
}

/// Transitions to `CopyArrowConfirmationButtonOnStage` when the clip finishes.
///
/// # Original
/// - Ghidra: `FUN_806179c0` at `0x806179C0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806179c0_FUN_806179c0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout reports no running clip, transitions to descriptor
/// `0x80824670` (`dFileSelect_c::StateID_CopyArrowConfirmationButtonOnStage`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_copy_button_move_end_wait(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DFileSelect::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4670));
    }
}

/// Starts layout animations `0x16`, `1` and `2` for the copy-arrow state.
///
/// # Original
/// - Ghidra: `FUN_80617a30` at `0x80617A30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617a30_FUN_80617a30.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Launches animations `0x16`, `1` and `2`.
///
/// # Safety
/// `screen` and its layout object must be live.
///
/// # Confidence
/// high - the three animation ids are literal.
pub unsafe fn file_select_initialize_state_copy_arrow_confirmation_button_on_stage(screen: usize) {
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x16, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 1, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 2, 0);
}

/// Transitions to `ConfirmationWindowOsStage` when the layout animation finishes.
///
/// # Original
/// - Ghidra: `FUN_80617a90` at `0x80617A90` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617a90_FUN_80617a90.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout reports no running clip, transitions to descriptor
/// `0x808246B0` (`dFileSelect_c::StateID_ConfirmationWindowOsStage`, spelled
/// with the typo present in the REL string table).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_copy_arrow_confirmation_button_on_stage(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DFileSelect::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_46B0));
    }
}

/// Shows the copy/delete button pane and restarts animation `0x17`.
///
/// # Original
/// - Ghidra: `FUN_80617b00` at `0x80617B00` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617b00_FUN_80617b00.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, mode word `+0x25C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`write_file_select_text_80615bd0`] with index `2` when `+0x25C` is 0 and with index `4`
/// otherwise, resumes animation `0x17`, then starts animation `0xF`.
///
/// # Safety
/// `screen` and its layout object must be live.
///
/// # Confidence
/// medium - the mode test and all three calls are literal; `+0x25C` is
/// `// inferred:` to select the copy versus delete button pane.
pub unsafe fn file_select_initialize_state_confirmation_window_os_stage(screen: usize) {
    let file_select = DFileSelect::at(screen);
    if (file_select.unk_25c() as i32) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 2));
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 4));
    }
    abi_call2!(0x800C_9380, screen + DFileSelect::OFFSET_LAYOUT, 0x17);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xF, 0);
}

/// Transitions to `ConfirmationButtonAnimeEndWait` when the animation finishes.
///
/// # Original
/// - Ghidra: `FUN_80617b70` at `0x80617B70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617b70_FUN_80617b70.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, transitions to descriptor `0x808246F0`
/// (`dFileSelect_c::StateID_ConfirmationButtonAnimeEndWait`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_confirmation_window_os_stage(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_46F0));
    }
}

/// Starts the confirmation button animations and plays sound `0x78`.
///
/// # Original
/// - Ghidra: `FUN_80617bf0` at `0x80617BF0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617bf0_FUN_80617bf0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, menu choice `+0x260`,
///   previous choice `+0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animations `9`, `10`, `3` and `4`; when `+0x264` is non-zero starts
/// `9` or `10` again and plays sound `0x78`; finally starts `3` when
/// `+0x260 == 1` and `4` otherwise.
///
/// # Safety
/// `screen`, its layout and the sound manager must be live.
///
/// # Confidence
/// high - every animation id, branch and the sound id are literal.
pub unsafe fn file_select_initialize_state_confirmation_button_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    abi_call2!(0x800C_9490, screen + DFileSelect::OFFSET_LAYOUT, 9);
    abi_call2!(0x800C_9490, screen + DFileSelect::OFFSET_LAYOUT, 10);
    abi_call2!(0x800C_9490, screen + DFileSelect::OFFSET_LAYOUT, 3);
    abi_call2!(0x800C_9490, screen + DFileSelect::OFFSET_LAYOUT, 4);
    if (file_select.unk_264() as i32) != 0 {
        if (file_select.unk_264() as i32) == 1 {
            abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 9, 0);
        } else {
            abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 10, 0);
        }
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);
    }
    if (file_select.unk_260() as i32) == 1 {
        abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 3, 0);
    } else {
        abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 4, 0);
    }
}

/// Transitions to `ConfirmationButtonSelect` when the layout animation finishes.
///
/// # Original
/// - Ghidra: `FUN_80617cd0` at `0x80617CD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617cd0_FUN_80617cd0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, transitions to descriptor `0x80824730`
/// (`dFileSelect_c::StateID_ConfirmationButtonSelect`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_confirmation_button_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4730));
    }
}

/// Updates the top-level menu choice from the pad and dispatches confirmation.
///
/// # Original
/// - Ghidra: `FUN_80617d70` at `0x80617D70` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617d70_FUN_80617d70.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; menu choice `+0x260`, previous choice
///   `+0x264`, copy/delete flag `+0x2DA`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the pad word at `0x80429F50 + i*4 + 4`; bit `0x8` moves the choice to
/// `1` and bit `0x4` to `2`. A changed choice stores the old value at `+0x264`,
/// the new one at `+0x260` and transitions to `0x808246F0`. An unchanged choice
/// queries the global allocator at `0x8042A468` for `0x900` bytes: on failure,
/// a non-zero `0x800B53A0(0)` starts the exit state `0x808247B0` and plays sound
/// `0x7A`; on success it optionally sets the game flag (`0x8042A2D8 + 0xB90`)
/// and transitions to `0x80824770`.
///
/// # Safety
/// The pad manager, allocator and game-manager globals must be initialised.
///
/// # Confidence
/// medium - the bit masks, allocator call and descriptors are literal; the
/// `+0x260` values are `// inferred:` to be the start/copy/delete menu rows.
pub unsafe fn file_select_execute_state_confirmation_button_select(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let current = file_select.unk_260() as i32;
    let mut choice = current;
    let pad_table = platform::read_u32(0x8042_9F50) as usize;
    let pad_index = platform::read_u32(0x8042_A464) as usize;
    let pad = FileSelectPadTableArray::at(pad_table).unk_4(pad_index as usize) as usize;
    let pad_fields = UirFileSelectPad::at(pad);
    let buttons = pad_fields.unk_1c();
    if buttons & 8 != 0 && current != 1 {
        choice = 1;
    }
    if buttons & 4 != 0 && choice != 2 {
        choice = 2;
    }
    if choice == (file_select.unk_260() as i32) {
        let allocator = platform::read_u32(0x8042_A468) as usize;
        let allocated = vmethod1(allocator, 0x20, 0x900);
        if allocated == 0 {
            if abi_call1!(0x800B_53A0, 0) != 0 {
                file_select.set_unk_260(1);
                file_select.set_unk_2da(1);
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
                vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_47B0));
            }
        } else {
            if choice == 2 {
                let game = abi_call1!(0x8010_9340, 0) as usize;
                let game_view = MainGame::at(game);
                game_view.set_unk_1d8(game_view.unk_1d8() | 0x20);
                let system = abi_call1!(0x8010_7F10, 0) as usize;
                abi_call2!(0x8010_8160, system, 1);
                platform::write_u8(platform::read_u32(0x8042_A2D8) as usize + 0xB90, 1);
            }
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4770));
        }
    } else {
        file_select.set_unk_264((current) as u32);
        file_select.set_unk_260((choice) as u32);
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_46F0));
    }
}

/// Starts the selected confirmation button animation and plays sound `0x79`.
///
/// # Original
/// - Ghidra: `FUN_80617f10` at `0x80617F10` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617f10_FUN_80617f10.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, menu choice `+0x260`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animation `7` when `+0x260 == 1` and animation `8` otherwise, then
/// plays sound `0x79`.
///
/// # Safety
/// `screen`, its layout and the sound manager must be live.
///
/// # Confidence
/// high - the branch, both animation ids and the sound id are literal.
pub unsafe fn file_select_initialize_state_confirmation_button_hit_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    if (file_select.unk_260() as i32) == 1 {
        abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 7, 0);
    } else {
        abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 8, 0);
    }
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
}

/// Finishes the confirmation exit and branches on the copy/delete flag.
///
/// # Original
/// - Ghidra: `FUN_80617f70` at `0x80617F70` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80617f70_FUN_80617f70.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`,
///   menu choice `+0x260`, copy/delete flag `+0x2DA`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle and `+0x260 == 1`, sets `+0x2DA` and
/// transitions to `0x808247B0`; otherwise transitions to `0x808248B0`
/// (`dFileSelect_c::StateID_NowCopyOrDeleteDispWait`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard, the flag store and both descriptors are literal.
pub unsafe fn file_select_execute_state_confirmation_button_hit_anime_end_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        if (file_select.unk_260() as i32) == 1 {
            file_select.set_unk_2da(1);
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_47B0));
        } else {
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_48B0));
        }
    }
}

/// Resumes animation `0x17` and starts the exit animations `0x18`, `0xB`, `0xC`.
///
/// # Original
/// - Ghidra: `FUN_80618010` at `0x80618010` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618010_FUN_80618010.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resumes animation `0x17` and launches `0x18`, `0xB` and `0xC`.
///
/// # Safety
/// `screen` and its layout object must be live.
///
/// # Confidence
/// high - the four animation ids are literal.
pub unsafe fn file_select_initialize_state_confirmation_button_exit(screen: usize) {
    abi_call2!(0x800C_9490, screen + DFileSelect::OFFSET_LAYOUT, 0x17);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0x18, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xB, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 0xC, 0);
}

/// Transitions to `ConfirmationWindowExit` when the layout clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80618080` at `0x80618080` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618080_FUN_80618080.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout reports no running clip, transitions to descriptor
/// `0x808247F0` (`dFileSelect_c::StateID_ConfirmationWindowExit`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_confirmation_button_exit(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DFileSelect::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_47F0));
    }
}

/// Leaves the copy confirmation or hands the delete file centre back.
///
/// # Original
/// - Ghidra: `FUN_80618100` at `0x80618100` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618100_FUN_80618100.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`,
///   mode word `+0x25C`, current player `+0x2C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the animation is idle and `+0x25C == 0`, transitions to `0x80824830`
/// (`dFileSelect_c::StateID_CopyConfirmationButtonReturn`). Otherwise writes
/// mode `4` to the current player sub-object's `+0xDD8` and transitions to
/// `0x80824AB0` (`dFileSelect_c::StateID_DeleteFileCenterToBack`).
///
/// # Safety
/// `screen`, its layout and the player sub-object array must be live.
///
/// # Confidence
/// medium - all stores are literal; `+0x25C == 0` as the copy branch is
/// `// inferred:` from the two descriptor names.
pub unsafe fn file_select_execute_state_confirmation_window_exit(screen: usize) {
    let file_select = DFileSelect::at(screen);
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        if (file_select.unk_25c() as i32) == 0 {
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4830));
        } else {
            let index = (file_select.unk_2c8() as i32) as usize;
            let player = FileSelectRow4::at(screen + index * 4).unk_24c() as usize;
            let file_view = DateFile::at(player);
            file_view.set_unk_dd8(4);
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4AB0));
        }
    }
}

/// Transitions to `CopyConfirmationOffButtonReturn` when the clip finishes.
///
/// # Original
/// - Ghidra: `FUN_806181f0` at `0x806181F0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806181f0_FUN_806181f0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout reports no running clip, transitions to descriptor
/// `0x80824870` (`dFileSelect_c::StateID_CopyConfirmationOffButtonReturn`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_copy_confirmation_button_return(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DFileSelect::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4870));
    }
}

/// Branches from the game-start wait to the info window or the multi-button state.
///
/// # Original
/// - Ghidra: `FUN_80618280` at `0x80618280` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618280_FUN_80618280.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`,
///   flag `+0x2DA`, player index `+0x2B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the animation is idle and `+0x2DA` is clear, transitions to `0x80824430`
/// (`dFileSelect_c::StateID_ToCopyInfoWindowOnStage`); otherwise writes mode
/// `4` to the player sub-object's `+0xDD8` and transitions to `0x808240B0`
/// (`dFileSelect_c::StateID_MultiButtnOnStageAnimeEndWait`).
///
/// # Safety
/// `screen`, its layout and the player sub-object array must be live.
///
/// # Confidence
/// high - the flag test, the sub-object store and both descriptors are literal.
pub unsafe fn file_select_execute_state_copy_confirmation_off_button_return(screen: usize) {
    let file_select = DFileSelect::at(screen);
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        if file_select.unk_2da() == 0 {
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4430));
        } else {
            let index = (file_select.unk_2b4() as i32) as usize;
            let player = FileSelectRow4::at(screen + index * 4).unk_24c() as usize;
            let file_view = DateFile::at(player);
            file_view.set_unk_dd8(4);
            vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_40B0));
        }
    }
}

/// Shows the off-pane of every player sub-object except the current one.
///
/// # Original
/// - Ghidra: `FUN_806187b0` at `0x806187B0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806187b0_FUN_806187b0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; current player `+0x2C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each index `0..3` except `+0x2C8`, calls [`restart_file_select_pane_anim_80615d90`] with mode `0`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the loop bound, the skip test and the mode are literal.
pub unsafe fn file_select_initialize_state_delete_other_disp_off(screen: usize) {
    let file_select = DFileSelect::at(screen);
    for index in 0..3usize {
        if index != (file_select.unk_2c8() as i32) as usize {
            abi_call3!(crate::platform::rel(0x8061_5D90), screen, index as u32, 0);
        }
    }
}

/// Transitions to `DeleteFileCenterMove` when the layout animation finishes.
///
/// # Original
/// - Ghidra: `FUN_80618810` at `0x80618810` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618810_FUN_80618810.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, transitions to descriptor `0x80824A30`
/// (`dFileSelect_c::StateID_DeleteFileCenterMove`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_delete_other_disp_off(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4A30));
    }
}

/// Shows the on-pane of every player sub-object except the current one.
///
/// # Original
/// - Ghidra: `FUN_80618a60` at `0x80618A60` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618a60_FUN_80618a60.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; current player `+0x2C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each index `0..3` except `+0x2C8`, calls [`restart_file_select_pane_anim_80615d90`] with mode `1`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the loop bound, the skip test and the mode are literal.
pub unsafe fn file_select_initialize_state_delete_other_disp_on(screen: usize) {
    let file_select = DFileSelect::at(screen);
    for index in 0..3usize {
        if index != (file_select.unk_2c8() as i32) as usize {
            abi_call3!(crate::platform::rel(0x8061_5D90), screen, index as u32, 1);
        }
    }
}

// ---------------------------------------------------------------------------
// dFileSelect_c: copy/delete result tail (0x806181B0..0x80618AC0)
// ---------------------------------------------------------------------------

/// Runs both copy/delete confirmation animation starters on a screen.
///
/// The export prints both callees without their `this` argument because their
/// own exports were truncated by bad instruction data, but both are ordinary
/// one-argument member functions and receive `screen` in `r3`.
///
/// # Original
/// - Ghidra: `FUN_806181b0` at `0x806181b0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806181b0_FUN_806181b0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, pane animation state
///   `+0x2A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80615E00` and `0x80615E40`, each of which stores one table word at
/// `+0x2A0` and starts it as layout clip `1`.
///
/// # Safety
/// `screen` and its NW4R layout must be live.
///
/// # Confidence
/// medium - both calls are literal; the two callees are `// partial:` in this
/// module because their exports stop at `halt_baddata()`.
pub unsafe fn file_select_initialize_state_copy_confirmation_button_return(screen: usize) {
    // observed: both prototypes in the export omit the implicit first
    // argument; the call sites here pass `screen` in r3.
    abi_call1!(crate::platform::rel(0x8061_5E00), screen);
    abi_call1!(crate::platform::rel(0x8061_5E40), screen);
}

/// Configures the save-file manager for the copy or delete branch.
///
/// The current branch word at `+0x25C` selects the two-character file name used
/// by the manager: branch 0 passes the two player indices at `+0x2B8` and
/// `+0x2B4` and writes text row `5`; the other branch passes the single index at
/// `+0x2C8` twice (with a manager flush in between) and writes text row `7`.
/// The result message is then armed with a 180-frame hold timer.
///
/// # Original
/// - Ghidra: `FUN_80618330` at `0x80618330` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618330_FUN_80618330.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; branch `+0x25C`, player indices
///   `+0x2B4`/`+0x2B8`/`+0x2C8`, window object `+0x258`, timer `+0x2C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the save-file manager routines `0x800E02D0`, `0x800E03E0`,
/// `0x800E0380`, `0x800E03B0`, `0x800E04B0` and `0x800E0540`, the pane writer
/// [`write_file_select_text_80615bd0`], and `0x8019CA00`. Writes the window visibility byte
/// `+0x221`, clears `+0x218` and stores timer `0xB4` at `+0x2C4`.
///
/// # Safety
/// The save-file manager global `0x8042A040`, the sound object `0x8042A4A8`
/// and the screen's window pointer must be live.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the manager routine
/// roles are `// inferred:` from the argument order.
pub unsafe fn file_select_initialize_state_now_copy_or_delete_disp_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let manager = platform::read_u32(0x8042_A040) as usize;
    abi_call1!(0x800E_02D0, manager);
    if (file_select.unk_25c() as i32) == 0 {
        // observed: Ghidra narrows both words to one byte before the call.
        abi_call3!(
            0x800E_03E0,
            manager,
            file_select.unk_2b8() as i8 as u32,
            file_select.unk_2b4() as i8 as u32
        );
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 5));
    } else {
        let first = abi_call2!(
            0x800E_0380,
            manager,
            file_select.unk_2c8() as i8 as u32
        );
        // 0x800CDED0 clears the save record each lookup returns.
        platform::call1(0x800C_DED0, first);
        let second = abi_call2!(
            0x800E_03B0,
            manager,
            file_select.unk_2c8() as i8 as u32
        );
        platform::call1(0x800C_DED0, second);
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 7));
    }
    abi_call1!(0x800E_04B0, manager);
    abi_call1!(0x800E_0540, manager);
    file_select.set_unk_2c4(0xB4);
    let window = file_select.unk_258() as usize;
    let window_view = FileSelectWindow::at(window);
    window_view.set_unk_221(1);
    window_view.set_unk_218(0);
    abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 1);
}

/// Counts down the copy/delete result timer and leaves the end message wait.
///
/// Every frame the 180-frame counter at `+0x2C4` is decremented and sound
/// `0xA2` is requested. When the manager reports that the transfer finished,
/// the game object's `+0x78` word either publishes the game save (`+0xB8F` and
/// `+0xB50` on `0x8042A2D8`) or, once the window's `+0x222` byte is clear and
/// the timer has expired, transitions to descriptor `0x808248F0`
/// (`dFileSelect_c::StateID_NowCopyOrDeleteDispExitAnimeEndWait`).
///
/// # Original
/// - Ghidra: `FUN_80618420` at `0x80618420` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618420_FUN_80618420.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; timer `+0x2C4`, window `+0x258`,
///   interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer, possibly two game flags, and calls the interface virtual
/// `+0x18` with the exit descriptor. Plays sound `0xA2` through `0x801953A0`.
///
/// # Safety
/// The game globals `0x8042A040`/`0x8042A2D8`/`0x80429FB8` and the screen's
/// window pointer must be live.
///
/// # Confidence
/// medium - the timer, sound id, stores and descriptor are literal; the game
/// flag roles are `// inferred:` from the surrounding save flow.
pub unsafe fn file_select_execute_state_now_copy_or_delete_disp_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    abi_call3!(0x8019_53A0, platform::read_u32(0x8042_A488), 0xA2, 1);
    let timer = (file_select.unk_2c4() as i32) - 1;
    file_select.set_unk_2c4((timer) as u32);

    let finished = abi_call1!(0x800E_0450, platform::read_u32(0x8042_A040));
    let game = platform::read_u32(0x8042_A2D8) as usize;
    let game_view = FileSelectGame::at(game);
    if finished == 0 {
        let pending = platform::read_i32(platform::read_u32(0x8042_9FB8) as usize + 0x78);
        if pending == 0 {
            let window = file_select.unk_258() as usize;
            let window_view = FileSelectWindow::at(window);
            if window_view.unk_222() == 0
                && (file_select.unk_2c4() as i32) < 0
            {
                vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_48F0));
            }
        } else {
            game_view.set_unk_b8f(1);
            game_view.set_unk_b50(pending);
        }
    }
}

/// Starts the end-message text of the copy or delete branch.
///
/// `+0x25C == 1` uses text row `8` and player index `+0x2C8`; every other value
/// uses text row `6` and index `+0x2B8`. The selected player's pane is revealed
/// through the byte at `+0xE4C`, the message window is armed, and the 120-frame
/// hold timer is stored at `+0x2C4`.
///
/// # Original
/// - Ghidra: `FUN_80618560` at `0x80618560` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618560_FUN_80618560.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; branch `+0x25C`, player table
///   `+0x24C`, indices `+0x2B8`/`+0x2C8`, window `+0x258`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the pane writer [`write_file_select_text_80615bd0`], sets the player's `+0xE4C` byte,
/// writes the window `+0x221`/`+0x218` pair and stores timer `0x78`.
///
/// # Safety
/// `screen` and every player sub-object pointer in `+0x24C..+0x258` must be
/// valid.
///
/// # Confidence
/// high - both branches, the table index scaling and the stores are literal.
pub unsafe fn file_select_initialize_state_copy_or_delete_end_disp_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    if (file_select.unk_25c() as i32) == 1 {
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 8));
        let index = (file_select.unk_2c8() as i32) as usize;
        let player = FileSelectRow4::at(screen + index * 4).unk_24c() as usize;
        let file_view = DateFile::at(player);
        file_view.set_unk_e4c(1);
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8061_5BD0u32), || write_file_select_text_80615bd0(screen, 6));
        let index = (file_select.unk_2b8() as i32) as usize;
        let player = FileSelectRow4::at(screen + index * 4).unk_24c() as usize;
        let file_view_2 = DateFile::at(player);
        file_view_2.set_unk_e4c(1);
    }
    let window = file_select.unk_258() as usize;
    let window_view = FileSelectWindow::at(window);
    window_view.set_unk_221(1);
    window_view.set_unk_218(0);
    file_select.set_unk_2c4(0x78);
}

/// Finishes the copy/delete end message and restores the play state.
///
/// The hold timer at `+0x2C4` counts down; once the window's `+0x222` byte is
/// clear and the timer is negative, the game object's `+0x1D8` bit `0x20` is
/// cleared, the input system is reset, the `+0xB90` game byte is cleared, and
/// the state machine moves to `0x80824970`
/// (`dFileSelect_c::StateID_CopyOrDeleteEndMessageWindowExitAnimeEndWait`).
///
/// # Original
/// - Ghidra: `FUN_80618600` at `0x80618600` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618600_FUN_80618600.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; window `+0x258`, timer `+0x2C4`,
///   interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer and three game-state fields; calls `0x80109340`,
/// `0x80107F10`, `0x80108160` and the interface virtual `+0x18`.
///
/// # Safety
/// `screen` and the game globals `0x8042A2D8` must be live.
///
/// # Confidence
/// high - the guard, the cleared bit, the store and the descriptor are literal.
pub unsafe fn file_select_execute_state_copy_or_delete_end_disp_wait(screen: usize) {
    let file_select = DFileSelect::at(screen);
    let timer = (file_select.unk_2c4() as i32) - 1;
    file_select.set_unk_2c4((timer) as u32);
    let window = file_select.unk_258() as usize;
    let window_view = FileSelectWindow::at(window);
    if window_view.unk_222() == 0 && timer < 0 {
        let game = abi_call1!(0x8010_9340, 0) as usize;
        let game_view = MainGame::at(game);
        game_view.set_unk_1d8(game_view.unk_1d8() & 0xFFFF_FFDF);
        let system = abi_call1!(0x8010_7F10, 0) as usize;
        abi_call2!(0x8010_8160, system, 0);
        platform::write_u8(platform::read_u32(0x8042_A2D8) as usize + 0xB90, 0);
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4970));
    }
}

/// Transitions to `dFileSelect_c::StateID_DeleteOtherDispOff` when the layout
/// is idle.
///
/// # Original
/// - Ghidra: `FUN_80618740` at `0x80618740` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618740_FUN_80618740.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x808249F0` when no clip
/// is running.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_delete_decision_info_window_exit(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_49F0));
    }
}

/// Transitions to `dFileSelect_c::StateID_DeleteConfirmationButtonOnStage` when
/// the layout is idle.
///
/// # Original
/// - Ghidra: `FUN_806188a0` at `0x806188a0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806188a0_FUN_806188a0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x80824A70`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_delete_file_center_move(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4A70));
    }
}

/// Starts layout clips `1` and `2` together.
///
/// # Original
/// - Ghidra: `FUN_80618910` at `0x80618910` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618910_FUN_80618910.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; NW4R layout at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays clip `1`, then clip `2`, through `0x800C92F0`.
///
/// # Safety
/// The layout at `screen + 0x74` must be live.
///
/// # Confidence
/// high - the two calls and both clip ids are literal.
pub unsafe fn file_select_initialize_state_delete_confirmation_button_on_stage(screen: usize) {
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 1, 0);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, 2, 0);
}

/// Transitions to `dFileSelect_c::StateID_ConfirmationWindowOsStage` when the
/// layout reports that its clip finished.
///
/// # Original
/// - Ghidra: `FUN_80618960` at `0x80618960` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618960_FUN_80618960.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Uses the finished-clip query `0x800C9640` and calls the interface virtual
/// `+0x18` with descriptor `0x808246B0`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the query result and the descriptor are literal.
pub unsafe fn file_select_execute_state_delete_confirmation_button_on_stage(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DFileSelect::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_46B0));
    }
}

/// Transitions to `dFileSelect_c::StateID_DeleteOtherDispOn` when the layout
/// reports that its clip finished.
///
/// # Original
/// - Ghidra: `FUN_806189f0` at `0x806189f0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806189f0_FUN_806189f0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Uses the finished-clip query `0x800C9640` and calls the interface virtual
/// `+0x18` with descriptor `0x80824AF0`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the query result and the descriptor are literal.
pub unsafe fn file_select_execute_state_delete_file_center_to_back(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DFileSelect::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4AF0));
    }
}

/// Transitions to `dFileSelect_c::StateID_MultiButtnOnStageAnimeEndWait` when
/// the layout is idle.
///
/// # Original
/// - Ghidra: `FUN_80618ac0` at `0x80618ac0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618ac0_FUN_80618ac0.c`
///
/// # Arguments
/// * `screen` - `dFileSelect_c` screen; layout `+0x74`, interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x808240B0`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn file_select_execute_state_delete_other_disp_on(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DFileSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DFileSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_40B0));
    }
}

/// Selects the animation entry from the `0x807C6C0C` table and starts it.
///
/// # Original
/// - Ghidra: `FUN_80615cc0` at `0x80615CC0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615cc0_FUN_80615cc0.c`
///
/// # Arguments
/// * `this` - screen/actor object with index `+0x2B4`, entry `+0x2A0` and layout
///   at `+0x74`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Loads `0x807C6C0C[index]`, writes it to `+0x2A0`, then tail-calls
/// `0x800C92F0(layout, entry, 0)`.
///
/// # Safety
/// `+0x2B4` must index the table and the layout must be live.
///
/// # Confidence
/// high - the index scale, table base, store and tail branch are literal; the
/// export's `halt_baddata` is the tail branch.
pub unsafe fn start_file_select_anim_slot_2b4_80615cc0(this: usize) -> u32 {
    let file_select = DFileSelect::at(this);
    let index = file_select.unk_2b4() as usize;
    let entry = FileSelectRelArray::at(crate::platform::rel(0x807C_6C0C)).unk_0(index as usize);
    file_select.set_unk_2a0(entry);
    abi_call3!(0x800C_92F0, this + DFileSelect::OFFSET_LAYOUT, entry, 0)
}

/// Selects the animation entry from the `0x807C6C18` table and starts it.
///
/// # Original
/// - Ghidra: `FUN_80615cf0` at `0x80615CF0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615cf0_FUN_80615cf0.c`
///
/// # Arguments
/// * `this` - object with index `+0x2B8`, entry `+0x2A0`, layout `+0x74`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Loads `0x807C6C18[index]`, writes `+0x2A0`, then tail-calls
/// `0x800C92F0(layout, entry, 0)`.
///
/// # Safety
/// `+0x2B8` must index the table and the layout must be live.
///
/// # Confidence
/// high - the exact sibling of `0x80615CC0` with a different table and index.
pub unsafe fn start_file_select_anim_slot_2b8_80615cf0(this: usize) -> u32 {
    let file_select = DFileSelect::at(this);
    let index = file_select.unk_2b8() as usize;
    let entry = FileSelectRelArray::at(crate::platform::rel(0x807C_6C18)).unk_0(index as usize);
    file_select.set_unk_2a0(entry);
    abi_call3!(0x800C_92F0, this + DFileSelect::OFFSET_LAYOUT, entry, 0)
}

/// Applies the `+0x2B4` animation entry with the `1` flag.
///
/// # Original
/// - Ghidra: `FUN_80615e00` at `0x80615E00` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615e00_FUN_80615e00.c`
///
/// # Arguments
/// * `this` - object with layout `+0x74`, entry `+0x2A0`, index `+0x2B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`start_file_select_anim_slot_2b4_80615cc0`], then `0x800C93D0(layout, entry, 1)`.
///
/// # Safety
/// The layout and its animation table must be live.
///
/// # Confidence
/// high - the call chain and the literal `1` are literal.
pub unsafe fn apply_file_select_anim_slot_2b4_80615e00(this: usize) {
    let file_select = DFileSelect::at(this);
    start_file_select_anim_slot_2b4_80615cc0(this);
    abi_call3!(
        0x800C_93D0,
        this + DFileSelect::OFFSET_LAYOUT,
        file_select.unk_2a0(),
        1
    );
}

/// Applies the `+0x2B8` animation entry with the `1` flag.
///
/// # Original
/// - Ghidra: `FUN_80615e40` at `0x80615E40` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615e40_FUN_80615e40.c`
///
/// # Arguments
/// * `this` - object with layout `+0x74`, entry `+0x2A0`, index `+0x2B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`start_file_select_anim_slot_2b8_80615cf0`], then `0x800C93D0(layout, entry, 1)`.
///
/// # Safety
/// The layout and its animation table must be live.
///
/// # Confidence
/// high - the exact sibling of `0x80615E00`.
pub unsafe fn apply_file_select_anim_slot_2b8_80615e40(this: usize) {
    let file_select = DFileSelect::at(this);
    start_file_select_anim_slot_2b8_80615cf0(this);
    abi_call3!(
        0x800C_93D0,
        this + DFileSelect::OFFSET_LAYOUT,
        file_select.unk_2a0(),
        1
    );
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80615560` at `0x80615560` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615560_FUN_80615560.c`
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
pub unsafe fn free_object_when_flagged_80615560(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor: destroys `+0x18` when present, optionally frees, returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806155a0` at `0x806155A0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806155a0_FUN_806155a0.c`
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
pub unsafe fn destroy_member_then_free_when_flagged_806155a0(this: usize, count: i32) -> usize {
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

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_80614470`] from the file-select family.
///
/// # Original
/// - Ghidra: `FUN_80615600` at `0x80615600` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615600_FUN_80615600.c`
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
/// high - same redundant second null test as [`destroy_member_then_free_when_flagged_806144d0`]
/// (`41820014 bc 12,2,0x80615638`); both call targets are literal.
pub unsafe fn destroy_member_then_free_when_flagged_80615600(this: usize, free: i32) -> usize {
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

/// Sets or clears bit 0 of the pane's `+0xBB` byte and restarts its animation.
///
/// Used by the `dFileSelect_c` show/hide helpers: [`file_select_initialize_state_copy_no_select_button_off`] calls it with
/// mode `0`, [`file_select_initialize_state_delete_other_disp_off`] with mode `0` for the off panes and
/// [`file_select_initialize_state_delete_other_disp_on`] with mode `1` for the on panes.
///
/// # Original
/// - Ghidra: `FUN_80615d90` at `0x80615D90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615d90_FUN_80615d90.c`
///
/// # Arguments
/// * `screen` - screen object; the pane pointer is at `+0x27C`, the layout at
///   `+0x74`.
/// * `index` - pane slot `0..3`, used to pick an animation id.
/// * `mode` - `0` clears the flag, any other value sets it.
///
/// # Returns
/// Nothing; the animation call is a tail branch (`b 0x800C92F0`), so the
/// callee's result is discarded.
///
/// # Side effects
/// Writes the low bit of `*(*(screen + 0x27C) + 0xBB)` and calls
/// `0x800C_92F0(screen + 0x74, animation, 0)`.
///
/// # Safety
/// `screen` and its `+0x27C` pane pointer must be live.
///
/// # Confidence
/// high - the Ghidra export stops on bad instruction data, so the body was
/// decoded from the raw words: `rlwinm r0,r6,0,24,30` keeps bits 1..7
/// (mask `0xFE`), `ori r0,r0,1` sets bit 0, and the two halves differ only in
/// the table base (`0x807C_6C28` = `[13, 14, 15]` for the fall-through
/// "on" path at `0x80615D98`, `0x807C_6C34` = `[10, 11, 12]` for the
/// `mode == 0` path at `0x80615DC8`). Both tables were read from
/// `work/rels/elf/d_basesNP.elf`. The index scale is `rlwinm r0,r4,2,0,29`.
pub unsafe fn restart_file_select_pane_anim_80615d90(screen: usize, index: u32, mode: u32) {
    let file_select = DFileSelect::at(screen);
    let pane = file_select.unk_27c() as usize;
    // observed: the original reloads +0x27C and +0xBB in each half.
    let (flags, table) = if mode == 0 {
        (LytPane::at(pane as usize).flags_bb() & 0xFE, crate::platform::rel(0x807C_6C34usize))
    } else {
        (LytPane::at(pane as usize).flags_bb() & 0xFE | 1, crate::platform::rel(0x807C_6C28usize))
    };
    LytPane::at(pane as usize).set_flags_bb(flags);
    // observed: `rlwinm r0,r4,2,0,29` - index * 4 with the low two bits cleared.
    let index = (index.wrapping_shl(2) & 0xFFFF_FFFC) as usize;
    let animation = FileSelectTableArray::at(table).unk_0(index as usize);
    abi_call3!(0x800C_92F0, screen + DFileSelect::OFFSET_LAYOUT, animation, 0);
}

/// Picks the first non-negative slot height and applies it to all three slots.
///
/// # Original
/// - Ghidra: `FUN_80615a80` at `0x80615A80` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80615a80_FUN_80615a80.c`
///
/// # Arguments
/// * `this` - arrow owner; chosen height at `+0x29C`, three slot objects at
///   `+0x24C..+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts at `0.0` (`0x807C6B00`); for each slot whose `+0x74` object answers
/// animation query `5`, reads `[[slot+0x1F8]+0xC8]+0x8` (default `-1.0`,
/// `0x807C6BE4`) and keeps the first value that is `>= 0.0`. Writes the result
/// to `this+0x29C` and to each slot object's `+0xE40`.
///
/// # Safety
/// The three slot objects at `+0x24C..+0x254` and their `+0x74`/`+0x1F8`
/// handles must be live.
///
/// # Confidence
/// high - the three-iteration loop, the `5` query id, the `+0xE40` stores and
/// both REL constants are literal; `_savegpr`/`_restgpr` are omitted.
pub unsafe fn apply_file_select_slot_height_80615a80(this: usize) {
    let file_select = DFileSelect::at(this);
    let mut value = platform::read_f32(crate::platform::rel(0x807C_6B00));
    file_select.set_unk_29c(value);

    for index in 0..3usize {
        let slot = FileSelectRow4::at(this + index * 4).unk_24c() as usize;
        let file_view = DateFile::at(slot);
        let mut candidate = platform::read_f32(crate::platform::rel(0x807C_6BE4));
        if abi_call2!(0x800C_9610, slot + 0x74, 5) != 0 {
            let interface = file_view.unk_1f8() as usize;
            let interface_fields = UirFileSelectInterface::at(interface);
            let field = interface_fields.unk_c8() as usize;
            candidate = platform::read_f32(field + 8);
        }
        // observed: `fcmpo` + `cror` fold the `0.0 <= candidate` window test.
        if value <= candidate {
            value = candidate;
            break;
        }
    }

    file_select.set_unk_29c(value);
    for index in 0..3usize {
        let slot = FileSelectRow4::at(this + index * 4).unk_24c() as usize;
        let file_view_2 = DateFile::at(slot);
        file_view_2.set_unk_e40(value);
    }
}


/// Registers the forty-four `dFileSelect_c` state descriptors.
///
/// This is the largest remaining table in the module. It covers the file-
/// select screen: open/select/hit, the copy and delete sub-flows, the
/// confirmation windows, the copy/delete progress display and the final
/// exit (`StartWait` through `DeleteOtherDispOn`; the individual names are
/// in the calls below). All forty-four use the shared state vtable
/// `0x807D7780` and the destructor [`destroy_file_select_state_8061ada0`].
///
/// # Original
/// `FUN_80618d00`, `0x80618D00`, 8,344 bytes,
/// `work/ghidra/rel-d_basesNP/export/80618d00_FUN_80618d00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 44 0x30-byte descriptors from `0x80824030` through
/// `0x80824AF0` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable
/// are explicit; the table is mechanical but large.
pub unsafe fn register_file_select_states_80618d00() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_4030),
        crate::platform::rel(0x807D_6EE0), // dFileSelect_c::StateID_StartWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_68B0),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4020),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4070),
        crate::platform::rel(0x807D_6F08), // dFileSelect_c::StateID_OpenWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_68D4),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4060),
    );
    register_state_desc(
        crate::platform::rel(0x8082_40B0),
        crate::platform::rel(0x807D_6F28), // dFileSelect_c::StateID_MultiButtnOnStageAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_68F8),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_40A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_40F0),
        crate::platform::rel(0x807D_6F60), // dFileSelect_c::StateID_ButtonSelectAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_691C),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_40E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4130),
        crate::platform::rel(0x807D_6F90), // dFileSelect_c::StateID_SelectWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6940),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4120),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4170),
        crate::platform::rel(0x807D_6FB4), // dFileSelect_c::StateID_ButtonHitAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6964),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4160),
    );
    register_state_desc(
        crate::platform::rel(0x8082_41B0),
        crate::platform::rel(0x807D_6FE4), // dFileSelect_c::StateID_ReturnTitle
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6988),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_41A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_41F0),
        crate::platform::rel(0x807D_7008), // dFileSelect_c::StateID_GameStartWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_69AC),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_41E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4230),
        crate::platform::rel(0x807D_7030), // dFileSelect_c::StateID_FromCopyOrDeleteBeforeButtonReturn
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_69D0),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4220),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4270),
        crate::platform::rel(0x807D_706C), // dFileSelect_c::StateID_MultiButtonExitAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_69F4),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4260),
    );
    register_state_desc(
        crate::platform::rel(0x8082_42B0),
        crate::platform::rel(0x807D_70A0), // dFileSelect_c::StateID_InfoWindowOnStageAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6A18),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_42A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_42F0),
        crate::platform::rel(0x807D_70D8), // dFileSelect_c::StateID_FromCopyOrDeleteButtonSelectAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6A3C),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_42E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4330),
        crate::platform::rel(0x807D_7118), // dFileSelect_c::StateID_FromCopyOrDeleteFileSelect
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6A60),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4320),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4370),
        crate::platform::rel(0x807D_714C), // dFileSelect_c::StateID_FromCopyOrDeleteButtonReturn
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6A84),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4360),
    );
    register_state_desc(
        crate::platform::rel(0x8082_43B0),
        crate::platform::rel(0x807D_7180), // dFileSelect_c::StateID_InfoWindowExitAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6AA8),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_43A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_43F0),
        crate::platform::rel(0x807D_71B4), // dFileSelect_c::StateID_FromCopyDecisionInfoWindowExit
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6ACC),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_43E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4430),
        crate::platform::rel(0x807D_71EC), // dFileSelect_c::StateID_ToCopyInfoWindowOnStage
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6AF0),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4420),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4470),
        crate::platform::rel(0x807D_721C), // dFileSelect_c::StateID_ToCopyButtonSelectAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6B14),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4460),
    );
    register_state_desc(
        crate::platform::rel(0x8082_44B0),
        crate::platform::rel(0x807D_7258), // dFileSelect_c::StateID_ToCopyFileSelect
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6B38),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_44A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_44F0),
        crate::platform::rel(0x807D_7280), // dFileSelect_c::StateID_ToCopyButtonReturn
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6B5C),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_44E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4530),
        crate::platform::rel(0x807D_72AC), // dFileSelect_c::StateID_ToCopyCancelWindowExit
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6B80),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4520),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4570),
        crate::platform::rel(0x807D_72DC), // dFileSelect_c::StateID_FromCopyInfoWindowOnStage
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6BA4),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4560),
    );
    register_state_desc(
        crate::platform::rel(0x8082_45B0),
        crate::platform::rel(0x807D_7310), // dFileSelect_c::StateID_CopyDecisionWindowExit
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6BC8),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_45A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_45F0),
        crate::platform::rel(0x807D_7340), // dFileSelect_c::StateID_CopyNoSelectButtonOff
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6BEC),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_45E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4630),
        crate::platform::rel(0x807D_7370), // dFileSelect_c::StateID_CopyButtonMoveEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6C10),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4620),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4670),
        crate::platform::rel(0x807D_73A0), // dFileSelect_c::StateID_CopyArrowConfirmationButtonOnStage
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6C34),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4660),
    );
    register_state_desc(
        crate::platform::rel(0x8082_46B0),
        crate::platform::rel(0x807D_73DC), // dFileSelect_c::StateID_ConfirmationWindowOsStage
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6C58),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_46A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_46F0),
        crate::platform::rel(0x807D_7410), // dFileSelect_c::StateID_ConfirmationButtonAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6C7C),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_46E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4730),
        crate::platform::rel(0x807D_7448), // dFileSelect_c::StateID_ConfirmationButtonSelect
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6CA0),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4720),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4770),
        crate::platform::rel(0x807D_7478), // dFileSelect_c::StateID_ConfirmationButtonHitAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6CC4),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4760),
    );
    register_state_desc(
        crate::platform::rel(0x8082_47B0),
        crate::platform::rel(0x807D_74B4), // dFileSelect_c::StateID_ConfirmationButtonExit
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6CE8),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_47A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_47F0),
        crate::platform::rel(0x807D_74E4), // dFileSelect_c::StateID_ConfirmationWindowExit
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6D0C),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_47E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4830),
        crate::platform::rel(0x807D_7514), // dFileSelect_c::StateID_CopyConfirmationButtonReturn
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6D30),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4820),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4870),
        crate::platform::rel(0x807D_7548), // dFileSelect_c::StateID_CopyConfirmationOffButtonReturn
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6D54),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4860),
    );
    register_state_desc(
        crate::platform::rel(0x8082_48B0),
        crate::platform::rel(0x807D_7580), // dFileSelect_c::StateID_NowCopyOrDeleteDispWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6D78),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_48A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_48F0),
        crate::platform::rel(0x807D_75B0), // dFileSelect_c::StateID_NowCopyOrDeleteDispExitAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6D9C),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_48E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4930),
        crate::platform::rel(0x807D_75EC), // dFileSelect_c::StateID_CopyOrDeleteEndDispWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6DC0),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4920),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4970),
        crate::platform::rel(0x807D_761C), // dFileSelect_c::StateID_CopyOrDeleteEndMessageWindowExitAnimeEndWait
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6DE4),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4960),
    );
    register_state_desc(
        crate::platform::rel(0x8082_49B0),
        crate::platform::rel(0x807D_7660), // dFileSelect_c::StateID_DeleteDecisionInfoWindowExit
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6E08),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_49A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_49F0),
        crate::platform::rel(0x807D_7694), // dFileSelect_c::StateID_DeleteOtherDispOff
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6E2C),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_49E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4A30),
        crate::platform::rel(0x807D_76C0), // dFileSelect_c::StateID_DeleteFileCenterMove
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6E50),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4A20),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4A70),
        crate::platform::rel(0x807D_76EC), // dFileSelect_c::StateID_DeleteConfirmationButtonOnStage
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6E74),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4A60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4AB0),
        crate::platform::rel(0x807D_7724), // dFileSelect_c::StateID_DeleteFileCenterToBack
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6E98),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4AA0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4AF0),
        crate::platform::rel(0x807D_7754), // dFileSelect_c::StateID_DeleteOtherDispOn
        crate::platform::rel(0x807D_7780),
        crate::platform::rel(0x807D_6EBC),
        crate::platform::rel(0x8061_ADA0),
        crate::platform::rel(0x8082_4AE0),
    );
}

/// Destroys one registered `dFileSelect_c` state object.
///
/// # Original
/// `FUN_8061ada0`, `0x8061ADA0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061ada0_FUN_8061ada0.c`.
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
pub unsafe fn destroy_file_select_state_8061ada0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80618ca0` at `0x80618CA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618ca0_FUN_80618ca0.c`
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
/// - Ghidra: `FUN_80618ca0` at `0x80618CA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618ca0_FUN_80618ca0.c`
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
pub unsafe fn call_interface_slot_18_80618ca0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80618cd0` at `0x80618CD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618cd0_FUN_80618cd0.c`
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
/// - Ghidra: `FUN_80618cd0` at `0x80618CD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80618cd0_FUN_80618cd0.c`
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
pub unsafe fn call_interface_slot_c_80618cd0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
