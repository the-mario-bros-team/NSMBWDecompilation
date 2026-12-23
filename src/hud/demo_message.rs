//! `dDemoMessage_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DDemoMessage};
use crate::game::layouts::{DemoMessageLabel};
use crate::game::layouts::{UirDemoMessageThis};


/// Constructs a `dDateFile_c` screen object in place.
///
/// Installs class vtable `0x807D4E68` at `+0x60` and the interface vtable
/// `0x807D4EB8` at `+0x74`, builds the NW4R wrapper at `+0x8C`, initialises
/// the layout at `+0xB0`, and clears the byte at `+0x258`.
///
/// # Original
/// `FUN_80610f40`, `0x80610F40`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80610f40_FUN_80610f40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes two vtables, the NW4R interface fields at `+0x78..+0x88`, and two
/// flags/pointers at `+0xB0`/`+0x258`.
///
/// # Safety
/// `actor` must point to the full writable object.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dDateFile_c` table.
pub unsafe fn demo_message_construct(actor: usize) -> usize {
    let demo_message = DDemoMessage::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DDemoMessage::OFFSET_VPTR, crate::platform::rel(0x807D_4E68));
    platform::write_u32(demo_message.state_mgr_addr() as usize, crate::platform::rel(0x807D_4EE8));
    UiStateMgr::at(actor + DDemoMessage::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DDemoMessage::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_4F18));
    UiStateMgr::at(actor + DDemoMessage::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_4F30));
    UiStateMgr::at(actor + DDemoMessage::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DDemoMessage::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DDemoMessage::OFFSET_STATE_MGR + 0x18,
        actor + DDemoMessage::OFFSET_STATE_MGR + 0x4,
        actor + DDemoMessage::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_3B28u32)
    );
    platform::write_u32(demo_message.state_mgr_addr() as usize, crate::platform::rel(0x807D_4EB8));
    abi_call1!(0x800C_8950, actor + DDemoMessage::OFFSET_LAYOUT);
    demo_message.set_unk_258(0);
    actor
}

// ---------------------------------------------------------------------------
// Demo-message screen tail (0x80610FF0..0x80611790)
//
// The screen is the one constructed by [`demo_message_construct`]: layout at `+0xB0`,
// interface vtable at `+0x74`, art pane at `+0x248`, two textboxes at
// `+0x24C`/`+0x250`, page latch `+0x25C` and page state word `+0x260`. Its
// loader [`load_demo_message_layout_80611270`] takes `demoMessage/demoMessage.arc`, and the state
// table registered by [`register_demo_message_states_80611960`] carries the matching `dDemoMessage_c`
// names, so the class attribution is `// inferred:` (wave 53 had filed
// `demo_message_construct` under `dDateFile_c`).
// ---------------------------------------------------------------------------

/// Frees one element of a demo-message screen array when the free flag is set.
///
/// # Original
/// - Ghidra: `FUN_80610ff0` at `0x80610FF0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610ff0_FUN_80610ff0.c`
///
/// # Arguments
/// * `element` - array element or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(element)` (the shared operator delete) when both the
/// element and the flag are non-zero.
///
/// # Safety
/// `element` must be null or a heap block from this allocator.
///
/// # Confidence
/// high - the guard and the delete call are literal; `0x802B9280` is the same
/// delete helper used by every other release body in this file.
pub unsafe fn free_demo_message_element_when_flagged_80610ff0(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        // observed: Ghidra prints the delete call with no argument; r3 still
        // holds `element` at the call.
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Second copy of the demo-message element release helper.
///
/// Byte-identical to [`free_demo_message_element_when_flagged_80610ff0`]; only the address differs, so the two are
/// the compiler's element/array delete pair for the screen's inline arrays.
///
/// # Original
/// - Ghidra: `FUN_80611030` at `0x80611030` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611030_FUN_80611030.c`
///
/// # Arguments
/// * `element` - array element or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(element)` when both arguments allow it.
///
/// # Safety
/// `element` must be null or a heap block from this allocator.
///
/// # Confidence
/// high - identical body to [`free_demo_message_element_when_flagged_80610ff0`].
pub unsafe fn free_demo_message_element_when_flagged_80611030(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Releases a demo-message screen element and its `+0x18` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80611070` at `0x80611070` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611070_FUN_80611070.c`
///
/// # Arguments
/// * `element` - array element or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(element + 0x18, 0)` to tear the embedded NW4R holder down,
/// then `0x802B9280(element)` when `free > 0`.
///
/// # Safety
/// `element` must be null or a live element with the holder at `+0x18`.
///
/// # Confidence
/// medium - the two calls and offsets are literal; the role of the `+0x18`
/// holder is `// unknown:`.
pub unsafe fn destroy_demo_message_element_when_flagged_80611070(element: usize, free: i32) -> usize {
    if element != 0 {
        // observed: Ghidra folds the `element + 0x18 != 0` test into this one.
        abi_call2!(0x8015_F9F0, element + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Second copy of [`destroy_demo_message_element_when_flagged_80611070`]'s teardown helper.
///
/// # Original
/// - Ghidra: `FUN_806110d0` at `0x806110D0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806110d0_FUN_806110d0.c`
///
/// # Arguments
/// * `element` - array element or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(element + 0x18, 0)` and then frees when `free > 0`.
///
/// # Safety
/// `element` must be null or a live element with the holder at `+0x18`.
///
/// # Confidence
/// medium - identical body to [`destroy_demo_message_element_when_flagged_80611070`]; the holder role is `// unknown:`.
pub unsafe fn destroy_demo_message_element_when_flagged_806110d0(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x8015_F9F0, element + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Loads the demo-message archive, its layout, animations, pane and textboxes.
///
/// # Original
/// - Ghidra: `FUN_80611270` at `0x80611270` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611270_FUN_80611270.c`
///
/// # Arguments
/// * `screen` - demo-message screen built by [`demo_message_construct`]; NW4R layout at
///   `+0xB0` with its vtable word at `+0xB8`.
///
/// # Returns
/// `true` when `0x800C8CB0` reported the archive as loaded.
///
/// # Side effects
/// Mounts `demoMessage/demoMessage.arc` (`0x807D4E30`) and its
/// `demoMessage_01.brlyt` (`0x807D4E4C`), binds the `demoMessage_01_inWindow`
/// animation group (`0x807D4DE8`, 3 entries) and the `A00_Window` pane group
/// (`0x807D4E00` + table `0x807C6A34`, 3 entries), stores the current animation
/// in `+0x248`, and binds the `T_demoS_00` textboxes (`0x807D4E28`) into
/// `+0x24C` (2 entries).
///
/// # Safety
/// `screen` and its layout must be live and the NW4R archive API available.
///
/// # Confidence
/// high - every string, count and store is literal; the layout launcher is the
/// `+0xB8` vtable slot `+0x14`, as in [`load_file_select_layout_80615800`].
pub unsafe fn load_demo_message_layout_80611270(screen: usize) -> bool {
    let demo_message = DDemoMessage::at(screen);
    let loaded = abi_call3!(0x800C_8CB0, screen + DDemoMessage::OFFSET_LAYOUT, crate::platform::rel(0x807D_4E30u32), 0);
    if loaded != 0 {
        // observed: vtable word is at +0xB8 while `this` is +0xB0.
        let load_layout = ptr_at(ptr_at(screen + DDemoMessage::OFFSET_LAYOUT + 0x8) + 0x14);
        abi_call3!(load_layout, screen + DDemoMessage::OFFSET_LAYOUT, crate::platform::rel(0x807D_4E4Cu32), 0);
        // unknown: 0x800C8FB0 binds/replaces an NW4R animation group.
        abi_call3!(0x800C_8FB0, screen + DDemoMessage::OFFSET_LAYOUT, crate::platform::rel(0x807D_4DE8u32), 3);
        // unknown: 0x800C90F0 binds pane animations from a shared table.
        abi_call4!(0x800C_90F0, screen + DDemoMessage::OFFSET_LAYOUT, crate::platform::rel(0x807D_4E00u32), crate::platform::rel(0x807C_6A34u32), 3);
        let animation = abi_call1!(0x8000_7220, screen + DDemoMessage::OFFSET_LAYOUT);
        demo_message.set_label(animation);
        // unknown: 0x800C8EB0 binds a textbox group and its panes.
        abi_call4!(0x800C_8EB0, screen + DDemoMessage::OFFSET_LAYOUT, crate::platform::rel(0x807D_4E28u32), screen + 0x24C, 2);
    }
    loaded != 0
}

/// Reports whether the demo-message screen has no pending indicator flags.
///
/// # Original
/// - Ghidra: `FUN_80611330` at `0x80611330` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611330_FUN_80611330.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the scene is up and [`check_character_change_available_80600510`] reports a clear indicator
/// pair, otherwise `0`.
///
/// # Side effects
/// Reads the scene state through `0x8006C5C0` and the two indicator bytes
/// `0x8042A2DC`/`0x8042A2DD`.
///
/// # Safety
/// The scene manager and the indicator bytes must be readable.
///
/// # Confidence
/// medium - the flow and the `countLeadingZeros >> 5` fold are literal; the
/// indicator meaning is `// inferred:` from [`check_course_time_up_can_count_8060e900`].
pub unsafe fn check_demo_message_idle_80611330(this: u32) -> u32 {
    if crate::platform::call1(0x8006_C5C0, this) == 0 {
        return 0;
    }
    // observed: countLeadingZeros(bool) >> 5 is 1 only when the bool is 0, so
    // the C returns 1 exactly when both indicator flags are clear.
    if check_character_change_available_80600510() {
        0
    } else {
        1
    }
}

/// Writes the demo-message page text and reveals its label.
///
/// The row index is `0x130` for page state `1` and `0x131` otherwise; the clip
/// index comes from the word table at `0x807C6A40` (index `state - 1`) and the
/// two colour words from `0x807C6A4C..0x807C6A58`.
///
/// # Original
/// - Ghidra: `FUN_806114a0` at `0x806114a0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806114a0_FUN_806114a0.c`
///
/// # Arguments
/// * `screen` - demo-message screen; state word `+0x260`, textboxes at
///   `+0x24C`/`+0x250`, label at `+0x248`, layout at `+0xB0`, latch `+0x25C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sends row `0x130`/`0x131` to both textboxes through `0x800C9A60`, restarts
/// layout animation `0` (`0x800C92F0`), writes the label's fade/accent words at
/// `+0x2C..+0x34`, shows the label (`+0xBB` bit 0) and sets the `+0x25C`
/// latch.
///
/// # Safety
/// `screen`, both textboxes and the label pane must be live.
///
/// # Confidence
/// medium - all calls, table indices and stores are literal; the meaning of the
/// two colour words and of `0x800B54B0` is `// inferred:`.
pub unsafe fn demo_message_initialize_state_start_anime_end_wait(screen: usize) {
    let demo_message = DDemoMessage::at(screen);
    let token = call0_ret(0x800C_DC60);
    let state = demo_message.unk_260();
    let fade = platform::read_u32(crate::platform::rel(0x807C_6A4C));
    let (row, accent) = if state == 1 {
        (0x130u32, platform::read_u32(crate::platform::rel(0x807C_6A50)))
    } else {
        // unknown: 0x800B54B0 is a 4-byte tail thunk; it queries the current
        // select mode and returns 1 for the second colour variant.
        let accent = if call0_ret(0x800B_54B0) == 1 {
            platform::read_u32(crate::platform::rel(0x807C_6A54))
        } else {
            platform::read_u32(crate::platform::rel(0x807C_6A58))
        };
        (0x131u32, accent)
    };
    let clip_at = (crate::platform::rel(0x807C_6A40usize) as isize + (state as isize - 1) * 4) as usize;
    let clip = platform::read_u32(clip_at);
    abi_call5!(
        0x800C_9A60,
        demo_message.unk_24c(),
        token,
        row,
        clip,
        0
    );
    abi_call5!(
        0x800C_9A60,
        demo_message.unk_250(),
        token,
        row,
        clip,
        0
    );
    abi_call3!(0x800C_92F0, screen + DDemoMessage::OFFSET_LAYOUT, 0, 0);
    let label = demo_message.label() as usize;
    let label_view = DemoMessageLabel::at(label);
    label_view.set_unk_2c(fade);
    label_view.set_unk_30(accent);
    label_view.set_unk_34(fade);
    label_view.set_unk_bb(label_view.unk_bb() | 1);
    demo_message.set_latch(1);
}

/// Advances the demo-message page when its animation has finished.
///
/// # Original
/// - Ghidra: `FUN_806115f0` at `0x806115f0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806115f0_FUN_806115f0.c`
///
/// # Arguments
/// * `screen` - demo-message screen; layout `+0xB0`, interface `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(screen + 0xB0, -1)` reports idle, dispatches descriptor
/// `0x80823BA8` through the interface's `+0x18` slot.
///
/// # Safety
/// `screen`, its layout and its interface object must be live.
///
/// # Confidence
/// high - the idle guard, the slot and the descriptor address are literal.
pub unsafe fn demo_message_execute_state_start_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DDemoMessage::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DDemoMessage::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3BA8));
    }
}

/// Restarts the demo-message layout at animation `2` and raises the page latch.
///
/// # Original
/// - Ghidra: `FUN_806116c0` at `0x806116c0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806116c0_FUN_806116c0.c`
///
/// # Arguments
/// * `screen` - demo-message screen; layout `+0xB0`, latch `+0x25C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets layout flag `1` (`0x800C9490`), starts animation `2`
/// (`0x800C92F0`) and writes `1` to `+0x25C`.
///
/// # Safety
/// `screen` and its layout must be live.
///
/// # Confidence
/// high - the three calls/stores are literal.
pub unsafe fn demo_message_initialize_state_exit_anime_end_wait(screen: usize) {
    let demo_message = DDemoMessage::at(screen);
    abi_call2!(0x800C_9490, screen + DDemoMessage::OFFSET_LAYOUT, 1);
    abi_call3!(0x800C_92F0, screen + DDemoMessage::OFFSET_LAYOUT, 2, 0);
    demo_message.set_latch(1);
}

/// Second demo-message idle gate, dispatching descriptor `0x80823B28`.
///
/// # Original
/// - Ghidra: `FUN_80611710` at `0x80611710` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611710_FUN_80611710.c`
///
/// # Arguments
/// * `screen` - demo-message screen; layout `+0xB0`, interface `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `+0xB0` layout is idle, dispatches `0x80823B28` through the
/// interface `+0x18` slot.
///
/// # Safety
/// `screen`, its layout and its interface object must be live.
///
/// # Confidence
/// high - identical shape to [`demo_message_execute_state_start_anime_end_wait`] with a different descriptor.
pub unsafe fn demo_message_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DDemoMessage::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DDemoMessage::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3B28));
    }
}


/// Registers the four `dDemoMessage_c` states.
///
/// The names are `StartWait`, `StartAnimeEndWait`, `ExitWait` and
/// `ExitAnimeEndWait`. A one-time initialiser copies five words from the REL
/// data block `0x807C6A20..0x807C6A30` to `0x80823B08..0x80823B18`.
///
/// # Original
/// `FUN_80611960`, `0x80611960`, 896 bytes,
/// `work/ghidra/rel-d_basesNP/export/80611960_FUN_80611960.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies five configuration words, writes four descriptors at
/// `0x80823B28..0x80823C14`, and pushes four registry nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings and the shared vtable `0x807D50F8` are explicit.
pub unsafe fn register_demo_message_states_80611960() {
    // observed: one-time copy of five configuration words.
    if platform::read_u8(crate::platform::rel(0x8082_3C18)) == 0 {
        platform::write_u32(crate::platform::rel(0x8082_3B08), platform::read_u32(crate::platform::rel(0x807C_6A20)));
        platform::write_u32(crate::platform::rel(0x8082_3B0C), platform::read_u32(crate::platform::rel(0x807C_6A24)));
        platform::write_u32(crate::platform::rel(0x8082_3B10), platform::read_u32(crate::platform::rel(0x807C_6A28)));
        platform::write_u32(crate::platform::rel(0x8082_3B14), platform::read_u32(crate::platform::rel(0x807C_6A2C)));
        platform::write_u32(crate::platform::rel(0x8082_3B18), platform::read_u32(crate::platform::rel(0x807C_6A30)));
        platform::write_u8(crate::platform::rel(0x8082_3C18), 1);
    }

    register_state_desc(
        crate::platform::rel(0x8082_3B28),
        crate::platform::rel(0x807D_5058), // dDemoMessage_c::StateID_StartWait
        crate::platform::rel(0x807D_50F8),
        crate::platform::rel(0x807D_4FC8),
        crate::platform::rel(0x8061_1CE0),
        crate::platform::rel(0x8082_3B1C),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3B68),
        crate::platform::rel(0x807D_507C), // dDemoMessage_c::StateID_StartAnimeEndWait
        crate::platform::rel(0x807D_50F8),
        crate::platform::rel(0x807D_4FEC),
        crate::platform::rel(0x8061_1CE0),
        crate::platform::rel(0x8082_3B58),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3BA8),
        crate::platform::rel(0x807D_50A8), // dDemoMessage_c::StateID_ExitWait
        crate::platform::rel(0x807D_50F8),
        crate::platform::rel(0x807D_5010),
        crate::platform::rel(0x8061_1CE0),
        crate::platform::rel(0x8082_3B98),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3BE8),
        crate::platform::rel(0x807D_50CC), // dDemoMessage_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_50F8),
        crate::platform::rel(0x807D_5034),
        crate::platform::rel(0x8061_1CE0),
        crate::platform::rel(0x8082_3BD8),
    );
}

/// Destroys one registered `dDemoMessage_c` state object.
///
/// # Original
/// `FUN_80611ce0`, `0x80611CE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80611ce0_FUN_80611ce0.c`.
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
pub unsafe fn destroy_demo_message_state_80611ce0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Reports a passing child predicate and publishes the child in a slot.
///
/// The predicate is the child's virtual `+0x0C` method. On success the child
/// pointer is stored at `this + 0x0C` and the function returns `this + 4`;
/// otherwise it returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80611790` at `0x80611790` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611790_FUN_80611790.c`
///
/// # Arguments
/// * `this` - writable link record.
/// * `child` - candidate object with a virtual predicate at vtable `+0x0C`.
///
/// # Returns
/// `this + 4` on success, else `0`.
///
/// # Side effects
/// Writes `child` to `this + 0x0C` on success.
///
/// # Safety
/// `this` must be writable and `child` must be a live object with a vtable.
///
/// # Confidence
/// medium - the predicate call, the store and the two return values are
/// literal; the record role is `// inferred:` from the surrounding builder.
pub unsafe fn store_pointer_if_test_zero_80611790(this: usize, child: usize) -> u32 {
    let this_fields = UirDemoMessageThis::at(this);
    if vmethod0(child, 0x0C) == 0 {
        this_fields.set_unk_c(child as u32);
        (this + 4) as u32
    } else {
        0
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80611900` at `0x80611900` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611900_FUN_80611900.c`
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
/// - Ghidra: `FUN_80611900` at `0x80611900` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611900_FUN_80611900.c`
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
pub unsafe fn call_interface_slot_18_80611900(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80611930` at `0x80611930` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611930_FUN_80611930.c`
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
/// - Ghidra: `FUN_80611930` at `0x80611930` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611930_FUN_80611930.c`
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
pub unsafe fn call_interface_slot_c_80611930(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
