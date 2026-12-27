//! `dMessageWindow_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DMessageWindow};
use crate::game::layouts::LytPane;
use crate::game::layouts::{UirMessageWindowHead};


/// Constructs a `dLetterWindow_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D84B0` at `+0x60`, and wraps the interface group at
/// `+0x70..+0x7C` with context `0x80824DC0`. The final interface vtable is
/// `0x807D8500`; the NW4R layout at `+0xAC` is constructed last and `+0x254`
/// is cleared.
///
/// # Original
/// `FUN_8061d6e0`, `0x8061D6E0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061d6e0_FUN_8061d6e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x8015FC90` and `0x800C8950`; writes `+0x60`,
/// `+0x70..+0x88`, `+0xAC` and `+0x254`.
///
/// # Safety
/// `actor` must point to at least `0x255` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dLetterWindow_c` table and vtable family.
pub unsafe fn message_window_construct(actor: usize) -> usize {
    let message = DMessageWindow::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DMessageWindow::OFFSET_VPTR, crate::platform::rel(0x807D_84B0));
    platform::write_u32(message.state_mgr_addr() as usize, crate::platform::rel(0x807D_8530));
    UiStateMgr::at(actor + DMessageWindow::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DMessageWindow::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_8560));
    UiStateMgr::at(actor + DMessageWindow::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_8578));
    UiStateMgr::at(actor + DMessageWindow::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DMessageWindow::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DMessageWindow::OFFSET_STATE_MGR + 0x18,
        actor + DMessageWindow::OFFSET_STATE_MGR + 0x4,
        actor + DMessageWindow::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_4DC0u32)
    );
    platform::write_u32(message.state_mgr_addr() as usize, crate::platform::rel(0x807D_8500));
    abi_call1!(0x800C_8950, actor + DMessageWindow::OFFSET_LAYOUT);
    message.set_unk_254(0);
    actor
}

// ---------------------------------------------------------------------------
// dMessageWindow_c: idle transitions and start (0x8061DE40..0x8061DFE0)
// ---------------------------------------------------------------------------

/// Transitions to `dMessageWindow_c::StateID_ExitWait` when the layout is idle.
///
/// # Original
/// - Ghidra: `FUN_8061de40` at `0x8061de40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061de40_FUN_8061de40.c`
///
/// # Arguments
/// * `screen` - `dMessageWindow_c` object; layout `+0xAC`, interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x80824E40`.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn message_window_execute_state_start_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DMessageWindow::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DMessageWindow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4E40));
    }
}

/// Starts message-window clip `1`, immediately followed by clip `2`.
///
/// # Original
/// - Ghidra: `FUN_8061df10` at `0x8061df10` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061df10_FUN_8061df10.c`
///
/// # Arguments
/// * `screen` - `dMessageWindow_c` object; layout `+0xAC`, dirty byte `+0x258`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9490` (clip `1`), `0x800C92F0` (clip `2`) and sets `+0x258`.
///
/// # Safety
/// The layout at `screen + 0xAC` must be live.
///
/// # Confidence
/// high - both clip ids and the store are literal.
pub unsafe fn message_window_initialize_state_exit_anime_end_wait(screen: usize) {
    let message = DMessageWindow::at(screen);
    abi_call2!(0x800C_9490, screen + DMessageWindow::OFFSET_LAYOUT, 1);
    abi_call3!(0x800C_92F0, screen + DMessageWindow::OFFSET_LAYOUT, 2, 0);
    message.set_unk_258(1);
}

/// Restarts the message window at `dMessageWindow_c::StateID_StartWait` when the
/// layout is idle.
///
/// # Original
/// - Ghidra: `FUN_8061df60` at `0x8061df60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061df60_FUN_8061df60.c`
///
/// # Arguments
/// * `screen` - `dMessageWindow_c` object; layout `+0xAC`, interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface virtual `+0x18` with descriptor `0x80824DC0`, the first
/// entry of the `dMessageWindow_c` table.
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard and the descriptor are literal.
pub unsafe fn message_window_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DMessageWindow::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DMessageWindow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4DC0));
    }
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_8061d790` at `0x8061D790` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d790_FUN_8061d790.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - the same two-guard body as `0x80606A10`.
pub unsafe fn free_object_when_flagged_8061d790(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_8061d7d0` at `0x8061D7D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d7d0_FUN_8061d7d0.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - byte-identical to `0x8061D790`.
pub unsafe fn free_object_when_flagged_8061d7d0(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: destroys the `+0x18` member, optionally frees, returns.
///
/// # Original
/// - Ghidra: `FUN_8061d810` at `0x8061D810` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d810_FUN_8061d810.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls the `+0x18` destructor and may free.
///
/// # Safety
/// A non-null `this` must hold a live `+0x18` member.
///
/// # Confidence
/// high - the same body as `0x80606A90`.
pub unsafe fn destroy_member_then_free_when_flagged_8061d810(this: usize, count: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Writes the message text of the current window id into both message panes.
///
/// The id at `+0x25C` selects a text row from `0x807C6CA8`. Ids `5..=12` are
/// first formatted as the decimal `id - 4` into a 16-byte stack buffer and
/// stamped with the six-argument form of `0x800C9A60`; every other id uses the
/// five-argument form and the marker `0`, `0x130` (id `19`) or `0x131`
/// (id `20`). The layout clip is then reset, the root pane is shown, `+0x258`
/// is raised and sound `0x7E` plays.
///
/// # Original
/// - Ghidra: `FUN_8061dc70` at `0x8061_DC70` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061dc70_FUN_8061dc70.c`
///
/// # Arguments
/// * `screen` - window screen; layout `+0xAC`, root pane `+0x244`, message
///   panes `+0x248`/`+0x24C`, dirty byte `+0x258`, window id `+0x25C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats one string, writes both message panes, calls `0x800C92F0` on the
/// layout, sets two panes/flag bytes, and plays sound `0x7E` unless id `4` is
/// already flagged by `0x8042A21E`.
///
/// # Safety
/// `screen`, its layout and the two message panes must be live.
///
/// # Confidence
/// high - both id windows, the table base, the three markers, the buffer
/// capacity, the two call shapes and the sound id are literal. `observed:` the
/// table at `0x807C6CA8` holds `{0x46..0x4F, 0x38, 0}` for ids `1..20`; ids
/// above `20` leave the marker uninitialised in the original (Ghidra prints
/// `unaff_r28`). The single-argument entry defaults that register to zero.
pub unsafe fn message_window_initialize_state_start_anime_end_wait(screen: usize) {
    message_window_initialize_state_start_anime_end_wait_with_r28(screen, 0);
}

/// Preserves the incoming marker for signed window IDs above 20.
///
/// # Safety
/// The screen and panes must be live as in the single-argument entry.
pub unsafe fn message_window_initialize_state_start_anime_end_wait_with_r28(
    screen: usize,
    r28: u32,
) {
    let message = DMessageWindow::at(screen);
    let token = call0_ret(0x800C_DC60);
    let mode = message.unk_25c() as i32;
    let row = || {
        let offset = message.unk_25c().wrapping_sub(1).wrapping_mul(4);
        platform::read_u32(
            crate::platform::rel(0x807C_6CA8u32).wrapping_add(offset as u32) as usize,
        )
    };

    if (5..=12).contains(&mode) {
        let buffer = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 16]);
        abi_call5!(
            0x800C_DDB0,
            (mode - 4) as u32,
            buffer.as_mut_ptr() as u32,
            0x10,
            1,
            0
        );
        abi_call6!(
            0x800C_9A60,
            message.unk_248(),
            token,
            0,
            row(),
            1,
            buffer.as_ptr() as u32
        );
        abi_call6!(
            0x800C_9A60,
            message.unk_24c(),
            token,
            0,
            row(),
            1,
            buffer.as_ptr() as u32
        );
    } else {
        let marker = match mode {
            19 => 0x130,
            20 => 0x131,
            21.. => r28,
            _ => 0,
        };
        abi_call5!(0x800C_9A60, message.unk_248(), token, marker, row(), 0);
        abi_call5!(0x800C_9A60, message.unk_24c(), token, marker, row(), 0);
    }

    abi_call3!(0x800C_92F0, screen + DMessageWindow::OFFSET_LAYOUT, 0, 0);
    let pane = message.unk_244() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
    message.set_unk_258(1);
    if message.unk_25c() == 4 {
        if platform::read_u8(0x8042_A21E) == 0 {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7E, 1);
        }
    } else {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7E, 1);
    }
}

/// Destroys the embedded `+0x18` sub-object and optionally releases the owner.
///
/// # Original
/// - Ghidra: `FUN_8061d870` at `0x8061D870` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061d870_FUN_8061d870.c`
///
/// # Arguments
/// * `this` - object with a member at `+0x18`; may be null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed `+0x18` member.
///
/// # Confidence
/// high - the nested guard, both receiver addresses and the free test are
/// literal; the body is the same shape as [`destroy_member_then_free_when_flagged_80632180`].
pub unsafe fn destroy_member_then_free_when_flagged_8061d870(this: usize, free: i32) -> usize {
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

/// Loads the `messageWindow/messageWindow.arc` layout of the message window.
///
/// # Original
/// - Ghidra: `FUN_8061da20` at `0x8061DA20` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8061da20_FUN_8061da20.c`
///
/// # Arguments
/// * `this` - `dMessageWindow_c`; layout at `+0xAC` with its vtable pointer at
///   `+0xB4`, animation handle at `+0x244`, pane handles at `+0x248`/`+0x250`.
///
/// # Returns
/// `true` when the archive load succeeded, else `false`.
///
/// # Side effects
/// Loads the archive (`0x800C8CB0`), the `messageWindow_02.brlyt` layout
/// through vtable `+0x14`, the `messageWindow_02_inWindow.brlan` animation
/// (3), the `A00_inWindow` animation (3, constant `0x807C6C98`), stores the
/// `0x80007220` handle at `+0x244`, then binds `T_messageS_00` (2) and
/// `N_proportionC_00` (1) at `+0x248`/`+0x250`.
///
/// # Safety
/// `this` and the layout object at `+0xAC` must be live.
///
/// # Confidence
/// high - every archive/layout/animation/pane address, both counts and the
/// `+0xB4` vtable receiver pair are literal.
pub unsafe fn load_message_window_layout_8061da20(this: usize) -> bool {
    let message = DMessageWindow::at(this);
    let loaded = abi_call3!(0x800C_8CB0, this + DMessageWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_8478u32), 0);
    if loaded == 0 {
        return false;
    }
    // observed: vtable word at +0xB4, receiver at +0xAC.
    let vtable = message.layout().sub_vtable() as usize;
    let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(load_layout, this + DMessageWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_8498u32), 0);
    abi_call3!(0x800C_8FB0, this + DMessageWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_8410u32), 3);
    abi_call4!(0x800C_90F0, this + DMessageWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_842Cu32), crate::platform::rel(0x807C_6C98u32), 3);

    let animation = abi_call1!(0x8000_7220, this + DMessageWindow::OFFSET_LAYOUT);
    message.set_unk_244(animation);
    abi_call4!(0x800C_8EB0, this + DMessageWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_8458u32), this + 0x248, 2);
    abi_call4!(0x800C_8D60, this + DMessageWindow::OFFSET_LAYOUT, crate::platform::rel(0x807D_8474u32), this + 0x250, 1);
    true
}


/// Registers the four `dMessageWindow_c` states.
///
/// The names are `StartWait`, `StartAnimeEndWait`, `ExitWait` and
/// `ExitAnimeEndWait`.
///
/// # Original
/// `FUN_8061e1b0`, `0x8061E1B0`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061e1b0_FUN_8061e1b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four descriptors at `0x80824DC0..0x80824EAC` and four nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings and shared vtable `0x807D8740` are explicit.
pub unsafe fn register_message_window_states_8061e1b0() {
    register_state_desc(
        crate::platform::rel(0x8082_4DC0),
        crate::platform::rel(0x807D_86A0), // dMessageWindow_c::StateID_StartWait
        crate::platform::rel(0x807D_8740),
        crate::platform::rel(0x807D_8610),
        crate::platform::rel(0x8061_E4F0),
        crate::platform::rel(0x8082_4DB0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4E00),
        crate::platform::rel(0x807D_86C4), // dMessageWindow_c::StateID_StartAnimeEndWait
        crate::platform::rel(0x807D_8740),
        crate::platform::rel(0x807D_8634),
        crate::platform::rel(0x8061_E4F0),
        crate::platform::rel(0x8082_4DF0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4E40),
        crate::platform::rel(0x807D_86F0), // dMessageWindow_c::StateID_ExitWait
        crate::platform::rel(0x807D_8740),
        crate::platform::rel(0x807D_8658),
        crate::platform::rel(0x8061_E4F0),
        crate::platform::rel(0x8082_4E30),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4E80),
        crate::platform::rel(0x807D_8714), // dMessageWindow_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_8740),
        crate::platform::rel(0x807D_867C),
        crate::platform::rel(0x8061_E4F0),
        crate::platform::rel(0x8082_4E70),
    );
}

/// Destroys one registered `dMessageWindow_c` state object.
///
/// # Original
/// `FUN_8061e4f0`, `0x8061E4F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061e4f0_FUN_8061e4f0.c`.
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
pub unsafe fn destroy_message_window_state_8061e4f0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Appends a child to a small intrusive list when the child reports "ready".
///
/// The child's virtual slot `+0x0C` decides whether it can be inserted. On
/// success the child pointer is stored at `head + 0x0C` and the next free slot
/// `head + 4` is returned; on refusal the body returns 0 and stores nothing.
///
/// # Original
/// - Ghidra: `FUN_8061dfe0` at `0x8061dfe0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061dfe0_FUN_8061dfe0.c`
///
/// # Arguments
/// * `head` - container record whose `+0x0C` word receives the child.
/// * `child` - candidate child object.
///
/// # Returns
/// `head + 4` when the child accepted the insert, `0` otherwise.
///
/// # Side effects
/// Calls `child`'s virtual slot `+0x0C` and, on success, writes `head + 0x0C`.
///
/// # Safety
/// Both pointers must be live objects with valid vtables.
///
/// # Confidence
/// medium - the call slot, store and return values are literal; the container
/// layout is `// inferred:` from the two word offsets.
pub unsafe fn store_pointer_if_test_zero_8061dfe0(head: usize, child: usize) -> usize {
    let head_fields = UirMessageWindowHead::at(head);
    if vmethod0(child, 0xC) == 0 {
        head_fields.set_unk_c(child as u32);
        head + 4
    } else {
        0
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8061e150` at `0x8061E150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e150_FUN_8061e150.c`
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
/// - Ghidra: `FUN_8061e150` at `0x8061E150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e150_FUN_8061e150.c`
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
pub unsafe fn call_interface_slot_18_8061e150(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8061e180` at `0x8061E180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e180_FUN_8061e180.c`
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
/// - Ghidra: `FUN_8061e180` at `0x8061E180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061e180_FUN_8061e180.c`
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
pub unsafe fn call_interface_slot_c_8061e180(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
