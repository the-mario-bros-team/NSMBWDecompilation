//! `dMiniGameWire_c`: 37 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DMiniGameWire};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{MiniGameIcon};
use crate::game::layouts::{MiniGameCounter};
use crate::game::layouts::{MiniGameColumn};
use crate::game::layouts::{MiniGameWireRow4};


/// Constructs a `dMiniGameCannon_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D98B0` at `+0x60`, builds the NW4R layout at `+0x70`, and wraps the
/// interface group at `+0x208..+0x214`. The final interface vtable is
/// `0x807D9900`; `+0x378`, `+0x379`, `+0x37A` and `+0x37C` are cleared.
///
/// # Original
/// `FUN_806203d0`, `0x806203D0`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/806203d0_FUN_806203d0.c`.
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
/// `+0x208..+0x220` and `+0x378..+0x37C`.
///
/// # Safety
/// `actor` must point to at least `0x37D` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dMiniGameCannon_c` table and vtable family.
pub unsafe fn mini_game_wire_construct(actor: usize) -> usize {
    let mini_game_wire = DMiniGameWire::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DMiniGameWire::OFFSET_VPTR, crate::platform::rel(0x807D_98B0));
    abi_call1!(0x800C_8950, actor + DMiniGameWire::OFFSET_LAYOUT);
    platform::write_u32(mini_game_wire.state_mgr_addr() as usize, crate::platform::rel(0x807D_9930));
    UiStateMgr::at(actor + DMiniGameWire::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DMiniGameWire::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_9960));
    UiStateMgr::at(actor + DMiniGameWire::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_9978));
    UiStateMgr::at(actor + DMiniGameWire::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DMiniGameWire::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DMiniGameWire::OFFSET_STATE_MGR + 0x18,
        actor + DMiniGameWire::OFFSET_STATE_MGR + 0x4,
        actor + DMiniGameWire::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_5140u32)
    );
    mini_game_wire.set_unk_378(0);
    platform::write_u32(mini_game_wire.state_mgr_addr() as usize, crate::platform::rel(0x807D_9900));
    mini_game_wire.set_unk_379(0);
    mini_game_wire.set_unk_37a(0);
    mini_game_wire.set_unk_37c(0);
    actor
}

// ---------------------------------------------------------------------------
// miniGameWire screen: layout loader and state handlers (0x806204D0..0x80621DC0)
//
// These bodies all operate on the object built by [`mini_game_wire_construct`]: NW4R layout
// at `+0x70` (vtable word at `+0x78`), interface group at `+0x208` whose virtual
// slot `+0x18` takes a state descriptor, root pane at `+0x244`, ten pane
// pointers at `+0x248..+0x270`, per-row panes at `+0x2B8..+0x2E4`, digit/pane
// groups at `+0x2E8` and `+0x30C`, four choice panes at `+0x32C..+0x338`, the
// selected choice at `+0x350`, the mode/count word at `+0x354`, seven per-player
// counts at `+0x358..+0x370` and the flag bytes at `+0x378..+0x382`. The
// descriptor addresses handed to the interface slot are the ones registered by
// [`register_mini_game_wire_states_80622010`]; the comments name the state each descriptor starts.
// ---------------------------------------------------------------------------

/// Frees a screen object that has no embedded sub-object to destroy.
///
/// # Original
/// - Ghidra: `FUN_806204d0` at `0x806204d0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806204d0_FUN_806204d0.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls the operator-delete helper `0x802B9280` when `this != 0` and `free > 0`.
///
/// # Safety
/// `this` must be null or a heap block from the matching allocator.
///
/// # Confidence
/// medium - the guard and the return are literal; Ghidra drops the argument of
/// `0x802B9280`, whose identity is inferred from the sibling destructors.
pub unsafe fn free_object_when_flagged_806204d0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        // inferred: 0x802B9280 is the allocator's operator delete; the dropped
        // argument is `this` (same call shape as destroy_mini_game_cannon_state_806202b0).
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the embedded object at `+0x18`, then frees the screen.
///
/// # Original
/// - Ghidra: `FUN_80620510` at `0x80620510` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620510_FUN_80620510.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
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
/// medium - the store order and both calls are literal; the member destructor
/// and delete helpers are identified only by their call shape.
pub unsafe fn destroy_member_then_free_when_flagged_80620510(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the C keeps a null check on `this + 0x18`, which can only
        // fail when the whole object is the null page; the call always runs.
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Loads `miniGameWire` archive, layout, animations and panes.
///
/// Opens the archive through `0x800C8CB0`, loads `miniGameWire_12.brlyt` through
/// virtual slot `+0x14` of the layout vtable, binds the animation, message and
/// pane tables, stores the root pane at `+0x244`, and fills the ten-pane array
/// at `+0x248`, the digit group at `+0x2E8`, the picture group at `+0x30C` and
/// the `W_turnS` group at `+0x348`.
///
/// # Original
/// - Ghidra: `FUN_806207a0` at `0x806207a0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806207a0_FUN_806207a0.c`
///
/// # Arguments
/// * `this` - screen object; layout at `+0x70`, vtable word at `+0x78`.
///
/// # Returns
/// `true` when the archive opened, `false` otherwise.
///
/// # Side effects
/// Creates archive/layout/panes and writes `+0x244`, `+0x248..+0x270`,
/// `+0x2E8..+0x308`, `+0x30C..+0x344` and `+0x348..+0x34C`.
///
/// # Safety
/// `this`, its layout at `+0x70` and the NW4R archive API must be valid.
///
/// # Confidence
/// high - the archive flag, layout name, animation and pane name tables are
/// explicit; the NW4R helpers stay addresses.
pub unsafe fn mini_game_wire_create_layout(this: usize) -> bool {
    let mini_game_wire = DMiniGameWire::at(this);
    // observed: Ghidra prints `s_.._807d9877 + 1`, i.e. the string starts one
    // byte after the label; the label is the `miniGameWire` archive path.
    let loaded = abi_call3!(0x800C_8CB0, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_9878u32), 0);
    if loaded != 0 {
        // observed: vtable word is at +0x78 while `this` is +0x70.
        let vtable = mini_game_wire.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_9898u32), 0);
        abi_call3!(0x800C_8FB0, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_92B8u32), 0xF);
        abi_call4!(0x800C_90F0, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_9390u32), crate::platform::rel(0x807C_6D98u32), 0x1B);
        abi_call5!(
            0x800C_8F20,
            this + DMiniGameWire::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_946Cu32),
            crate::platform::rel(0x807C_6E04u32),
            0x12D,
            9
        );
        let root = abi_call1!(0x8000_7220, this + DMiniGameWire::OFFSET_LAYOUT);
        mini_game_wire.set_unk_244(root);
        abi_call4!(0x800C_8D60, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_9628u32), this + 0x248, 0x28);
        abi_call4!(0x800C_8EB0, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_9734u32), this + 0x2E8, 9);
        abi_call4!(0x800C_8E40, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_9818u32), this + 0x30C, 0xF);
        abi_call4!(0x800C_8DD0, this + DMiniGameWire::OFFSET_LAYOUT, crate::platform::rel(0x807D_9870u32), this + 0x348, 2);
    }
    loaded != 0
}

/// Returns one word of the static record row selected by `+0x374`.
///
/// The row base is `0x807C6E28 + (row - 1) * 0x1C`; the returned word is
/// `base + slot * 4`. `// unknown:` the record table's role is not recovered,
/// only its stride and address.
///
/// # Original
/// - Ghidra: `FUN_806209d0` at `0x806209d0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806209d0_FUN_806209d0.c`
///
/// # Arguments
/// * `this` - screen object; row index word at `+0x374`.
/// * `slot` - word index inside the 0x1C-byte row.
///
/// # Returns
/// The selected row word.
///
/// # Safety
/// `+0x374` must hold a row index of at least 1 and `slot` must stay inside the
/// row (`< 7`).
///
/// # Confidence
/// medium - the address arithmetic is literal; the table's meaning is unknown.
pub unsafe fn read_mini_game_record_word_806209d0(this: usize, slot: u32) -> u32 {
    let mini_game_wire = DMiniGameWire::at(this);
    let row = (mini_game_wire.unk_374() as i32) - 1;
    let offset = row
        .wrapping_mul(0x1C)
        .wrapping_add((slot as i32).wrapping_mul(4));
    platform::read_u32(crate::platform::rel(0x807C_6E28u32).wrapping_add(offset as u32) as usize)
}

/// Writes the seven per-player counts as decimal text into the digit panes.
///
/// For each of the seven slots it measures the decimal width of the word at
/// `+0x358 + index * 4`, formats it into a 40-byte stack buffer with
/// `0x800CDDB0`, and stamps the string into the pane at `+0x2E8 + index * 4`
/// with `0x800C9A60`.
///
/// # Original
/// - Ghidra: `FUN_80620b60` at `0x80620b60` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620b60_FUN_80620b60.c`
///
/// # Arguments
/// * `this` - screen object; seven count words at `+0x358..+0x370` and the digit
///   panes at `+0x2E8..+0x300`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats seven strings into a stack buffer and rewrites seven text panes.
///
/// # Safety
/// The count words, the digit panes and the text API must be live.
///
/// # Confidence
/// medium - the width loop and both calls are literal; the argument roles of
/// `0x800CDDB0` (value, buffer, capacity, digits, flag) and the six-argument
/// form of `0x800C9A60` are inferred from the buffer reuse.
pub unsafe fn write_mini_game_count_digits_80620b60(this: usize) {
    // unknown: 0x800CDC60 returns the shared text-writer root.
    let writer = call0_ret(0x800C_DC60);
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 40]);

    for index in 0..7usize {
        let value = MiniGameWireRow4::at(this + index * 4).unk_358();
        // observed: Ghidra's sign-corrected division loop counts the decimal
        // digits of `value` (minimum 1).
        let mut digits = 1u32;
        let mut remaining = value;
        while remaining > 9 {
            digits += 1;
            let sign = remaining >> 31;
            remaining = remaining.wrapping_sub(sign) / 10 + sign;
        }

        abi_call5!(
            0x800C_DDB0,
            value,
            buffer.as_mut_ptr() as u32,
            0x10,
            digits,
            0
        );
        abi_call6!(
            0x800C_9A60,
            MiniGameWireRow4::at(this + index * 4).unk_2e8(),
            writer,
            0x12D,
            3,
            1,
            buffer.as_mut_ptr() as u32
        );
    }
}

/// Shows exactly one of the four choice panes.
///
/// Clears bit 0 of the visibility byte at `pane + 0xBB` on the panes at
/// `+0x32C`, `+0x330`, `+0x334` and `+0x338`, then sets bit 0 on the pane whose
/// index is stored at `+0x350` (indices outside `0..3` leave all four hidden).
///
/// # Original
/// - Ghidra: `FUN_80620c30` at `0x80620c30` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620c30_FUN_80620c30.c`
///
/// # Arguments
/// * `this` - screen object; choice pane pointers at `+0x32C..+0x338`, selected
///   index at `+0x350`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the byte at `+0xBB` of four pane objects.
///
/// # Safety
/// All four pane pointers and the selected pane must be live.
///
/// # Confidence
/// high - the four clears, the index switch and the bit operations are literal.
pub unsafe fn mini_game_wire_set_turn_face_icon(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    for field in [0x32Cusize, 0x330, 0x334, 0x338] {
        let pane = platform::read_u32(this + field) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }

    let selected = mini_game_wire.unk_350() as i32;
    if (0..4).contains(&selected) {
        let pane = MiniGameWireRow4::at(this + selected as usize * 4).unk_32c() as usize;
        let flags = LytPane::at(pane as usize).flags_bb();
        LytPane::at(pane as usize).set_flags_bb(flags & 0xFE | 1);
    }
}

/// Resets every pane group to the neutral `miniGameWire` state.
///
/// Sets the root pane at `+0x244`, hides the panes at `+0x328`, `+0x2B8`,
/// `+0x2BC`, `+0x2C0`, `+0x348`, `+0x34C` and `+0x2CC..+0x2E4`, shows the pane at
/// `+0x33C`, forces the alpha byte at `+0x2C4 + 0xB8` to `0xFF`, restarts the
/// layout and its animation `0x11`, and raises the `+0x37D` busy flag.
///
/// # Original
/// - Ghidra: `FUN_80620d70` at `0x80620d70` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620d70_FUN_80620d70.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fifteen pane visibility bytes, one pane alpha byte, a layout restart,
/// animation `0x11` and the `+0x37D` flag.
///
/// # Safety
/// Every pane pointer in the listed fields must be live.
///
/// # Confidence
/// high - every offset, bit mask and the animation index are literal.
pub unsafe fn mini_game_wire_initialize_state_title_open_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    let root = mini_game_wire.unk_244() as usize;
    let flags = LytPane::at(root as usize).flags_bb();
    LytPane::at(root as usize).set_flags_bb(flags & 0xFE | 1);

    for field in [0x328usize, 0x2B8, 0x2BC, 0x2C0, 0x348, 0x34C] {
        let pane = platform::read_u32(this + field) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }

    let selected = mini_game_wire.unk_33c() as usize;
    let flags = LytPane::at(selected as usize).flags_bb();
    LytPane::at(selected as usize).set_flags_bb(flags & 0xFE | 1);

    for field in [0x2CCusize, 0x2D0, 0x2D4, 0x2D8, 0x2DC, 0x2E0, 0x2E4] {
        let pane = platform::read_u32(this + field) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }

    let counter = mini_game_wire.unk_2c4() as usize;
    let counter_view = MiniGameCounter::at(counter);
    counter_view.set_unk_b8(0xFF);
    abi_call1!(0x800C_9500, this + DMiniGameWire::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, 0x11, 0);
    mini_game_wire.set_unk_37d(1);
}

/// Moves to the title-displayed state when the layout has no running animation.
///
/// # Original
/// - Ghidra: `FUN_80620ec0` at `0x80620ec0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620ec0_FUN_80620ec0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches descriptor `0x808251C0` (`StateID_TitleDisp`) through interface
/// slot `+0x18` when `0x800C9610(layout, -1)` reports "finished".
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard, the slot and the descriptor are literal.
pub unsafe fn mini_game_wire_execute_state_title_open_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DMiniGameWire::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        // 0x808251C0 = dMiniGameWire_c::StateID_TitleDisp
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_51C0));
    }
}

/// Stops the layout and clears the two transition flags.
///
/// # Original
/// - Ghidra: `FUN_80620f30` at `0x80620f30` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620f30_FUN_80620f30.c`
///
/// # Arguments
/// * `this` - screen object; flags at `+0x37B` and `+0x37F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9380(layout, 0x12)` and clears both flag bytes.
///
/// # Safety
/// The layout at `+0x70` must be live.
///
/// # Confidence
/// high - the call, its index and both stores are literal.
pub unsafe fn mini_game_wire_initialize_state_title_disp(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    abi_call2!(0x800C_9380, this + DMiniGameWire::OFFSET_LAYOUT, 0x12);
    mini_game_wire.set_unk_37b(0);
    mini_game_wire.set_unk_37f(0);
}

/// Starts animation `0x13` and raises the busy flag.
///
/// # Original
/// - Ghidra: `FUN_80620fb0` at `0x80620fb0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620fb0_FUN_80620fb0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(layout, 0x13, 0)` and sets `+0x37D` to 1.
///
/// # Safety
/// The layout at `+0x70` must be live.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn mini_game_wire_initialize_state_title_exit_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, 0x13, 0);
    mini_game_wire.set_unk_37d(1);
}

/// Clears the accept flag and returns to `StateID_StartWait` when the animation
/// has finished.
///
/// # Original
/// - Ghidra: `FUN_80620ff0` at `0x80620ff0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620ff0_FUN_80620ff0.c`
///
/// # Arguments
/// * `this` - screen object; flag at `+0x379`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x379` and dispatches descriptor `0x80825240`
/// (`StateID_StartWait`) through interface slot `+0x18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard, the flag clear and the descriptor are literal.
pub unsafe fn mini_game_wire_execute_state_title_exit_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    if abi_call2!(0x800C_9610, this + DMiniGameWire::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        mini_game_wire.set_unk_379(0);
        // 0x80825240 = dMiniGameWire_c::StateID_StartWait
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5240));
    }
}

/// Opens the result/now/panel layout groups according to the mode word `+0x354`.
///
/// Restarts the layout, starts animations `3..9`, starts animation `0`, shows
/// the pane at `+0x328`, hides `+0x33C`, `+0x348` and `+0x34C`, shows `+0x34C`
/// again (see the store order), then selects one of three pane groups: mode
/// `< 2` (with the `+0x340`/`+0x344` choice pair), mode `2` (the seven per-player
/// digit panes, re-stamped through [`write_mini_game_count_digits_80620b60`]) or mode `> 2` (only the
/// `+0x2C0` pane). Finally raises the `+0x37D` busy flag.
///
/// # Original
/// - Ghidra: `FUN_806211e0` at `0x806211e0` (828 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806211e0_FUN_806211e0.c`
///
/// # Arguments
/// * `this` - screen object; mode word at `+0x354`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Layout restart, eight animation starts, about twenty pane visibility bytes,
/// seven digit-pane rewrites in mode `2`, and the `+0x37D` flag.
///
/// # Safety
/// Every pane pointer used by the selected branch must be live.
///
/// # Confidence
/// high - all three mode branches, every offset and the animation ids are
/// literal.
pub unsafe fn mini_game_wire_initialize_state_open_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    abi_call1!(0x800C_9500, this + DMiniGameWire::OFFSET_LAYOUT);
    for animation in 3..10u32 {
        abi_call3!(0x800C_93D0, this + DMiniGameWire::OFFSET_LAYOUT, animation, 0);
    }
    abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, 0, 0);

    let pane = mini_game_wire.unk_328() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
    for field in [0x33Cusize, 0x348] {
        let pane = platform::read_u32(this + field) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }
    let pane = mini_game_wire.unk_34c() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);

    let mode = mini_game_wire.unk_354();
    if mode < 2 {
        let pane = mini_game_wire.unk_2b8() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
        for field in [0x2BCusize, 0x2C0] {
            let pane = platform::read_u32(this + field) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
        for field in [0x2CCusize, 0x2D0, 0x2D4, 0x2D8, 0x2DC, 0x2E0, 0x2E4] {
            let pane = platform::read_u32(this + field) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
        // observed: mode 0 shows the +0x340 pane, mode 1 the +0x344 pane.
        let (shown, hidden) = if mode == 0 {
            (0x340usize, 0x344usize)
        } else {
            (0x344usize, 0x340usize)
        };
        let pane = platform::read_u32(this + shown) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
        let pane = platform::read_u32(this + hidden) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    } else if mode == 2 {
        let pane = mini_game_wire.unk_2b8() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        let pane = mini_game_wire.unk_2bc() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
        let pane = mini_game_wire.unk_2c0() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        for field in [0x2CCusize, 0x2D0, 0x2D4, 0x2D8, 0x2DC, 0x2E0, 0x2E4] {
            let pane = platform::read_u32(this + field) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
        }
        crate::platform::in_frame(crate::platform::rel(0x8062_0B60u32), || write_mini_game_count_digits_80620b60(this));
    } else {
        for field in [0x2B8usize, 0x2BC] {
            let pane = platform::read_u32(this + field) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
        let pane = mini_game_wire.unk_2c0() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
        for field in [0x2CCusize, 0x2D0, 0x2D4, 0x2D8, 0x2DC, 0x2E0, 0x2E4] {
            let pane = platform::read_u32(this + field) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
    }

    mini_game_wire.set_unk_37d(1);
}

/// Chooses the destination state from the mode word once the layout stops.
///
/// # Original
/// - Ghidra: `FUN_80621520` at `0x80621520` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621520_FUN_80621520.c`
///
/// # Arguments
/// * `this` - screen object; mode word at `+0x354`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches `0x808252C0` (`NowDisp`) for mode `< 2`, `0x80825300`
/// (`ResultDispAnimeEndWait`) for mode `2` and `0x80825380`
/// (`BadResultNowDisp`) otherwise.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard, the three descriptors and the mode comparisons are literal.
pub unsafe fn mini_game_wire_execute_state_open_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    if abi_call1!(0x800C_9640, this + DMiniGameWire::OFFSET_LAYOUT) != 0 {
        return;
    }

    let mode = mini_game_wire.unk_354();
    // 0x808252C0 = NowDisp; 0x80825300 = ResultDispAnimeEndWait;
    // 0x80825380 = BadResultNowDisp.
    let descriptor = if mode < 2 {
        crate::platform::rel(0x8082_52C0)
    } else if mode == 2 {
        crate::platform::rel(0x8082_5300)
    } else {
        crate::platform::rel(0x8082_5380)
    };
    vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, descriptor);
}

/// Rebuilds the seven per-player panes from the count words at `+0x358`.
///
/// Calls the colour table refresh `0x80620A00`, then for each of the seven slots
/// either hides the pane at `+0x2CC + index * 4` (count 0) or starts animation
/// `index + 3` and shows it. Finally raises the `+0x37D` bus flag.
///
/// # Original
/// - Ghidra: `FUN_80621630` at `0x80621630` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621630_FUN_80621630.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80620A00`, starts up to seven animations and writes seven pane
/// visibility bytes plus `+0x37D`.
///
/// # Safety
/// `this`, its panes and the colour table used by `0x80620A00` must be live.
///
/// # Confidence
/// medium - the loop and stores are literal; `0x80620A00` is called by address
/// because its paired-single body is not reconstructed in this pass.
pub unsafe fn mini_game_wire_initialize_state_result_disp_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    // observed: Ghidra drops the argument; the original passes `this`.
    platform::call1(crate::platform::rel(0x8062_0A00), this as u32);

    for index in 0..7usize {
        let count = (MiniGameWireRow4::at(this + index * 4).unk_358() as u32);
        let pane = MiniGameWireRow4::at(this + index * 4).unk_2cc() as usize;
        if count == 0 {
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        } else {
            abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, index as u32 + 3, 0);
            let flags = LytPane::at(pane as usize).flags_bb();
            LytPane::at(pane as usize).set_flags_bb(flags & 0xFE | 1);
        }
    }

    mini_game_wire.set_unk_37d(1);
}

/// Moves to `StateID_ResultNowDisp` once the layout stops.
///
/// # Original
/// - Ghidra: `FUN_806216d0` at `0x806216d0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806216d0_FUN_806216d0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches descriptor `0x80825340` through interface slot `+0x18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn mini_game_wire_execute_state_result_disp_anime_end_wait(this: usize) {
    if abi_call1!(0x800C_9640, this + DMiniGameWire::OFFSET_LAYOUT) == 0 {
        // 0x80825340 = dMiniGameWire_c::StateID_ResultNowDisp
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5340));
    }
}

/// Stops the layout and clears the busy flag.
///
/// # Original
/// - Ghidra: `FUN_80621730` at `0x80621730` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621730_FUN_80621730.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500(layout)` and clears `+0x37D`.
///
/// # Safety
/// The layout at `+0x70` must be live.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn mini_game_wire_finalize_state_result_disp_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    abi_call1!(0x800C_9500, this + DMiniGameWire::OFFSET_LAYOUT);
    mini_game_wire.set_unk_37d(0);
}

/// Starts animation `index + 10` on every slot that has a non-zero count.
///
/// # Original
/// - Ghidra: `FUN_80621770` at `0x80621770` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621770_FUN_80621770.c`
///
/// # Arguments
/// * `this` - screen object; seven count words at `+0x358..+0x370`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9380(layout, index + 10)` up to seven times.
///
/// # Safety
/// The layout at `+0x70` must be live.
///
/// # Confidence
/// high - the loop bound, the offset and the animation formula are literal.
pub unsafe fn mini_game_wire_initialize_state_result_now_disp(this: usize) {
    for index in 0..7usize {
        if (MiniGameWireRow4::at(this + index * 4).unk_358() as u32) != 0 {
            abi_call2!(0x800C_9380, this + DMiniGameWire::OFFSET_LAYOUT, index as u32 + 10);
        }
    }
}

/// Switches the layout to the turn-over-face state.
///
/// Hides the panes at `+0x328`, `+0x2B8`, `+0x2BC`, `+0x2C0`, `+0x34C` and
/// `+0x33C`, shows `+0x348`, forces the alpha byte at `+0x2C4 + 0xB8` to `0xFF`,
/// starts animation `0x14`, clears `+0x37E` and raises `+0x37D`.
///
/// # Original
/// - Ghidra: `FUN_80621870` at `0x80621870` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621870_FUN_80621870.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven pane visibility bytes, one alpha byte, animation `0x14` and two flags.
///
/// # Safety
/// Every pane pointer in the listed fields must be live.
///
/// # Confidence
/// high - every offset, mask and animation index is literal.
pub unsafe fn mini_game_wire_initialize_state_turn_over_open_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    for field in [0x328usize, 0x2B8, 0x2BC, 0x2C0] {
        let pane = platform::read_u32(this + field) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }

    let pane = mini_game_wire.unk_348() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() | 1);
    for field in [0x34Cusize, 0x33C] {
        let pane = platform::read_u32(this + field) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }

    let counter = mini_game_wire.unk_2c4() as usize;
    let counter_view = MiniGameCounter::at(counter);
    counter_view.set_unk_b8(0xFF);
    abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, 0x14, 0);
    mini_game_wire.set_unk_37e(0);
    mini_game_wire.set_unk_37d(1);
}

/// Moves to the turn-over open state once the layout stops.
///
/// # Original
/// - Ghidra: `FUN_80621940` at `0x80621940` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621940_FUN_80621940.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches descriptor `0x80825400`
/// (`StateID_TurnOverFaceOpenAnimeEndWait`) through interface slot `+0x18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn mini_game_wire_execute_state_turn_over_open_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DMiniGameWire::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        // 0x80825400 = dMiniGameWire_c::StateID_TurnOverFaceOpenAnimeEndWait
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5400));
    }
}

/// Re-applies the choice-pane selection and starts animation `0x16`.
///
/// # Original
/// - Ghidra: `FUN_806219b0` at `0x806219b0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806219b0_FUN_806219b0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`mini_game_wire_set_turn_face_icon`] and `0x800C92F0(layout, 0x16, 0)`.
///
/// # Safety
/// The layout and the four choice panes must be live.
///
/// # Confidence
/// high - both calls and the animation index are literal.
pub unsafe fn mini_game_wire_initialize_state_turn_over_face_open_anime_end_wait(this: usize) {
    mini_game_wire_set_turn_face_icon(this);
    abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, 0x16, 0);
}

/// Moves to the turn-over face display state once the layout stops.
///
/// # Original
/// - Ghidra: `FUN_806219f0` at `0x806219f0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806219f0_FUN_806219f0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches descriptor `0x80825440` (`StateID_TurnOverFaceDisp`) through
/// interface slot `+0x18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn mini_game_wire_execute_state_turn_over_face_open_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DMiniGameWire::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        // 0x80825440 = dMiniGameWire_c::StateID_TurnOverFaceDisp
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5440));
    }
}

/// Starts animations `0x15` and `0x17`.
///
/// # Original
/// - Ghidra: `FUN_80621a60` at `0x80621a60` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621a60_FUN_80621a60.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `0x800C9380` calls on the layout at `+0x70`.
///
/// # Safety
/// The layout at `+0x70` must be live.
///
/// # Confidence
/// high - both calls and the indices are literal.
pub unsafe fn mini_game_wire_initialize_state_turn_over_face_disp(this: usize) {
    abi_call2!(0x800C_9380, this + DMiniGameWire::OFFSET_LAYOUT, 0x15);
    abi_call2!(0x800C_9380, this + DMiniGameWire::OFFSET_LAYOUT, 0x17);
}

/// Advances the face-change sequence from the two pending flags.
///
/// When `+0x37E` is set, dispatches descriptor `0x80825480`
/// (`StateID_FaceChengeWait`). Independently, when `+0x381` is set, stops
/// animations `0x15`/`0x17` and dispatches `0x808254C0`
/// (`StateID_TurnOverFaceExitAnimeEndWait`).
///
/// # Original
/// - Ghidra: `FUN_80621aa0` at `0x80621aa0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621aa0_FUN_80621aa0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two descriptor dispatches and two layout animation stops.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - both guards, both descriptors and the animation indices are literal.
pub unsafe fn mini_game_wire_execute_state_turn_over_face_disp(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    if mini_game_wire.unk_37e() != 0 {
        // 0x80825480 = dMiniGameWire_c::StateID_FaceChengeWait
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5480));
    }
    if mini_game_wire.unk_381() != 0 {
        abi_call2!(0x800C_9490, this + DMiniGameWire::OFFSET_LAYOUT, 0x15);
        abi_call2!(0x800C_9490, this + DMiniGameWire::OFFSET_LAYOUT, 0x17);
        // 0x808254C0 = dMiniGameWire_c::StateID_TurnOverFaceExitAnimeEndWait
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_54C0));
    }
}

/// Re-applies the choice-pane selection and clears the busy flag.
///
/// # Original
/// - Ghidra: `FUN_80621b80` at `0x80621b80` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621b80_FUN_80621b80.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`mini_game_wire_set_turn_face_icon`] and clears `+0x37D`.
///
/// # Safety
/// The four choice panes must be live.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn mini_game_wire_finalize_state_face_chenge_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    mini_game_wire_set_turn_face_icon(this);
    mini_game_wire.set_unk_37d(0);
}

/// Starts animation `0x18` and raises the busy flag.
///
/// # Original
/// - Ghidra: `FUN_80621bc0` at `0x80621bc0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621bc0_FUN_80621bc0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(layout, 0x18, 0)` and sets `+0x37D`.
///
/// # Safety
/// The layout at `+0x70` must be live.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn mini_game_wire_initialize_state_turn_over_face_exit_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, 0x18, 0);
    mini_game_wire.set_unk_37d(1);
}

/// Moves to the turn-over exit state once the layout stops.
///
/// # Original
/// - Ghidra: `FUN_80621c00` at `0x80621c00` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621c00_FUN_80621c00.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches descriptor `0x80825500` (`StateID_TurnOverExitAnimeEndWait`)
/// through interface slot `+0x18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn mini_game_wire_execute_state_turn_over_face_exit_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DMiniGameWire::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        // 0x80825500 = dMiniGameWire_c::StateID_TurnOverExitAnimeEndWait
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5500));
    }
}

/// Chooses the final wait state from the `+0x382` flag once the layout stops.
///
/// # Original
/// - Ghidra: `FUN_80621c80` at `0x80621c80` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621c80_FUN_80621c80.c`
///
/// # Arguments
/// * `this` - screen object; flag at `+0x382`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches `0x80825240` (`StateID_StartWait`) when `+0x382` is clear, or
/// `0x80825540` (`StateID_ExitAnimeEndWait`) when it is set.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard, the flag test and both descriptors are literal.
pub unsafe fn mini_game_wire_execute_state_turn_over_exit_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    if abi_call2!(0x800C_9610, this + DMiniGameWire::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        let descriptor = if mini_game_wire.unk_382() == 0 {
            crate::platform::rel(0x8082_5240) // StateID_StartWait
        } else {
            crate::platform::rel(0x8082_5540) // StateID_ExitAnimeEndWait
        };
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, descriptor);
    }
}

/// Starts animation `0x1A` and raises the busy flag.
///
/// # Original
/// - Ghidra: `FUN_80621d20` at `0x80621d20` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621d20_FUN_80621d20.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(layout, 0x1A, 0)` and sets `+0x37D`.
///
/// # Safety
/// The layout at `+0x70` must be live.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn mini_game_wire_initialize_state_exit_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    abi_call3!(0x800C_92F0, this + DMiniGameWire::OFFSET_LAYOUT, 0x1A, 0);
    mini_game_wire.set_unk_37d(1);
}

/// Clears the accept flag and returns to `StateID_StartWait`.
///
/// # Original
/// - Ghidra: `FUN_80621d60` at `0x80621d60` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621d60_FUN_80621d60.c`
///
/// # Arguments
/// * `this` - screen object; flag at `+0x379`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x379` and dispatches descriptor `0x80825240`
/// (`StateID_StartWait`) through interface slot `+0x18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the guard, the flag clear and the descriptor are literal.
pub unsafe fn mini_game_wire_execute_state_exit_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    if abi_call2!(0x800C_9610, this + DMiniGameWire::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        mini_game_wire.set_unk_379(0);
        // 0x80825240 = dMiniGameWire_c::StateID_StartWait
        vmethod1(this + DMiniGameWire::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5240));
    }
}

/// Resets the counter pane colour and hides the root pane.
///
/// Copies the shared word `0x807C6EEC` into the three colour words at
/// `+0x2C`..`+0x34` of the pane stored at `+0x2C4`, runs virtual slot `+0x10`
/// of the layout vtable, clears the busy flag and hides the root pane at
/// `+0x244`.
///
/// # Original
/// - Ghidra: `FUN_80621dc0` at `0x80621dc0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621dc0_FUN_80621dc0.c`
///
/// # Arguments
/// * `this` - screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three colour stores, one virtual layout call, `+0x37D = 0` and one pane
/// visibility byte.
///
/// # Safety
/// The counter pane, the root pane and the layout vtable must be live.
///
/// # Confidence
/// medium - the stores, the slot and the flag are literal; the role of
/// `0x807C6EEC` (a colour or 1.0 constant) is not recovered.
pub unsafe fn mini_game_wire_finalize_state_exit_anime_end_wait(this: usize) {
    let mini_game_wire = DMiniGameWire::at(this);
    let word = platform::read_u32(crate::platform::rel(0x807C_6EEC));
    let counter = mini_game_wire.unk_2c4() as usize;
    let counter_view = MiniGameCounter::at(counter);
    counter_view.set_unk_2c(word);
    counter_view.set_unk_30(word);
    counter_view.set_unk_34(word);

    // observed: vtable word is at +0x78 while `this` is +0x70.
    let vtable = mini_game_wire.layout().sub_vtable() as usize;
    let update = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
    abi_call1!(update, this + DMiniGameWire::OFFSET_LAYOUT);

    mini_game_wire.set_unk_37d(0);
    let root = mini_game_wire.unk_244() as usize;
    LytPane::at(root as usize).set_flags_bb(LytPane::at(root as usize).flags_bb() & 0xFE);
}

/// Updates the seven per-player colour panes from the selected record rows.
///
/// For each of the seven slots whose count word at `+0x358` is non-zero, the
/// static row word at index `kernel(this, counter)` selects a live object from
/// the `+0x248` pointer array. Two `f32` pairs of that object are copied into
/// the pane at `+0x2CC + index * 4`, the pane's Z translation is zeroed, and the
/// object's selector byte is published through the two holders at `+0x30C` and
/// `+0x2E8`.
///
/// # Original
/// - Ghidra: `FUN_80620a00` at `0x80620A00` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620a00_FUN_80620a00.c`
///
/// # Arguments
/// * `this` - course-result screen; count words `+0x358`, panes `+0x2CC`,
///   holders `+0x30C`/`+0x2E8`, row index `+0x374` (used by [`read_mini_game_record_word_806209d0`]).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six fields of each non-empty pane and two selector bytes.
///
/// # Safety
/// `this` must be live and every non-zero count must have a matching pane and
/// record row.
///
/// # Confidence
/// high - the loop, the four `stfs`, the two `stb` and the `0x28` sentinel are
/// literal in `0x80620A00..0x80620B30`. Two corrections against the export:
/// (a) the argument is `this`: it survives `_savegpr` at `0x802DCD6C` and lands
/// in `r28`, but Ghidra prints the body as `void f(void)`; (b) the `+0x2CC`,
/// `+0x2E8`, `+0x30C` and `+0x358` bases all use the per-iteration word pointer
/// `this + index * 4`, not a fixed offset. The `0x28` sentinel *skips* one slot
/// (`bc 12,2` to the loop increment), it does not break the loop. The zero
/// written at `pane + 0x34` is `0x807C6EEC = 0.0`.
pub unsafe fn update_mini_game_player_panes_80620a00(this: usize) {
    // observed: f31 = 0.0 from 0x807C6EEC, stored into every pane at +0x34.
    let zero = platform::read_f32(crate::platform::rel(0x807C_6EEC));
    let mut counter = 0u32;

    for index in 0..7usize {
        let base = this + index * 4;
        let column_view = MiniGameColumn::at(base);
        if column_view.unk_358() == 0 {
            continue;
        }

        // observed: Ghidra drops the `r4 = counter` argument of 0x806209D0.
        let slot = read_mini_game_record_word_806209d0(this, counter);
        if slot == 0x28 {
            continue;
        }
        counter += 1;

        let source = MiniGameWireRow4::at(this + slot as usize * 4).unk_248() as usize;
        let icon = MiniGameIcon::at(source);
        let pane = column_view.unk_2cc() as usize;
        let scale_x = platform::read_f32(source + 0x84);
        let scale_y = icon.unk_98();

        LytPane::at(pane as usize).translate().set_x(icon.unk_90());
        LytPane::at(pane as usize).translate().set_y(icon.unk_a0());
        LytPane::at(pane as usize).translate().set_z(zero);
        platform::write_u8(
            column_view.unk_30c() as usize + 0xB8,
            icon.unk_b9(),
        );

        LytPane::at(pane as usize).scale().set_x(scale_x);
        LytPane::at(pane as usize).scale().set_y(scale_y);
        platform::write_u8(
            column_view.unk_2e8() as usize + 0xB8,
            icon.unk_b9(),
        );
    }
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_8061d870`] at a fourth registration site.
///
/// # Original
/// - Ghidra: `FUN_80620570` at `0x80620570` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80620570_FUN_80620570.c`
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
pub unsafe fn destroy_member_then_free_when_flagged_80620570(this: usize, free: i32) -> usize {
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


/// Registers the seventeen `dMiniGameWire_c` state descriptors.
///
/// The states cover the wire mini-game title, the open/now/result
/// sequence, the bad-result branch, the turn-over face sequence and the
/// final exit. All use the shared state vtable `0x807D9F78` and the
/// destructor [`destroy_mini_game_wire_state_80622ce0`].
///
/// # Original
/// `FUN_80622010`, `0x80622010`, 3,268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80622010_FUN_80622010.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 17 0x30-byte descriptors from `0x80825140` through
/// `0x80825540` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all seventeen state strings, the parameter blocks and the
/// shared vtable are explicit.
pub unsafe fn register_mini_game_wire_states_80622010() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_5140),
        crate::platform::rel(0x807D_9C74), // dMiniGameWire_c::StateID_TitleOpenWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9A10),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5130),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5180),
        crate::platform::rel(0x807D_9C9C), // dMiniGameWire_c::StateID_TitleOpenAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9A34),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5170),
    );
    register_state_desc(
        crate::platform::rel(0x8082_51C0),
        crate::platform::rel(0x807D_9CCC), // dMiniGameWire_c::StateID_TitleDisp
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9A58),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_51B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5200),
        crate::platform::rel(0x807D_9CF0), // dMiniGameWire_c::StateID_TitleExitAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9A7C),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_51F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5240),
        crate::platform::rel(0x807D_9D20), // dMiniGameWire_c::StateID_StartWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9AA0),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5230),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5280),
        crate::platform::rel(0x807D_9D44), // dMiniGameWire_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9AC4),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5270),
    );
    register_state_desc(
        crate::platform::rel(0x8082_52C0),
        crate::platform::rel(0x807D_9D70), // dMiniGameWire_c::StateID_NowDisp
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9AE8),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_52B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5300),
        crate::platform::rel(0x807D_9D98), // dMiniGameWire_c::StateID_ResultDispAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9B0C),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_52F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5340),
        crate::platform::rel(0x807D_9DC8), // dMiniGameWire_c::StateID_ResultNowDisp
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9B30),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5330),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5380),
        crate::platform::rel(0x807D_9DF0), // dMiniGameWire_c::StateID_BadResultNowDisp
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9B54),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5370),
    );
    register_state_desc(
        crate::platform::rel(0x8082_53C0),
        crate::platform::rel(0x807D_9E1C), // dMiniGameWire_c::StateID_TurnOverOpenAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9B78),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_53B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5400),
        crate::platform::rel(0x807D_9E50), // dMiniGameWire_c::StateID_TurnOverFaceOpenAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9B9C),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_53F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5440),
        crate::platform::rel(0x807D_9E88), // dMiniGameWire_c::StateID_TurnOverFaceDisp
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9BC0),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5430),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5480),
        crate::platform::rel(0x807D_9EB8), // dMiniGameWire_c::StateID_FaceChengeWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9BE4),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5470),
    );
    register_state_desc(
        crate::platform::rel(0x8082_54C0),
        crate::platform::rel(0x807D_9EE0), // dMiniGameWire_c::StateID_TurnOverFaceExitAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9C08),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_54B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5500),
        crate::platform::rel(0x807D_9F18), // dMiniGameWire_c::StateID_TurnOverExitAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9C2C),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_54F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5540),
        crate::platform::rel(0x807D_9F4C), // dMiniGameWire_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_9F78),
        crate::platform::rel(0x807D_9C50),
        crate::platform::rel(0x8062_2CE0),
        crate::platform::rel(0x8082_5530),
    );
}

/// Destroys one registered `dMiniGameWire_c` state object.
///
/// # Original
/// `FUN_80622ce0`, `0x80622CE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80622ce0_FUN_80622ce0.c`.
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
pub unsafe fn destroy_mini_game_wire_state_80622ce0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80621fb0` at `0x80621FB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621fb0_FUN_80621fb0.c`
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
/// - Ghidra: `FUN_80621fb0` at `0x80621FB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621fb0_FUN_80621fb0.c`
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
pub unsafe fn call_interface_slot_18_80621fb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80621fe0` at `0x80621FE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621fe0_FUN_80621fe0.c`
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
/// - Ghidra: `FUN_80621fe0` at `0x80621FE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80621fe0_FUN_80621fe0.c`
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
pub unsafe fn call_interface_slot_c_80621fe0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
