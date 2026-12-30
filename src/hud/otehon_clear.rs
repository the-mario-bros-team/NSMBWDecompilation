//! `dOtehonClear_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DOtehonClear};
use crate::game::layouts::DYesNoWindow;
use crate::game::layouts::{UirOtehonClearFrameArray};


/// Constructs the `dNumberOfPeopleChange_c` screen object.
///
/// Installs the class vtable at `+0x60`, the four interface vtables at
/// `+0x70..+0x7C`, stores the self pointer at `+0x80`, builds the interface
/// object at `+0x88`, replaces the `+0x70` vtable, clears the two state bytes,
/// and publishes the object at `0x80826890`.
///
/// # Original
/// `FUN_806356A0`, `0x806356A0`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/806356a0_FUN_806356a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - zeroed storage for the screen object.
///
/// # Returns
/// The same `screen` pointer.
///
/// # Side effects
/// Writes the vtables and fields listed above, calls `0x8006C420`,
/// `0x8015FC90`, and publishes the global at `0x80826890`.
///
/// # Safety
/// `screen` must be writable for at least `0xB8` bytes and zeroed enough for
/// the interface constructor.
///
/// # Confidence
/// high - every store and both constructor calls are explicit. The class name
/// comes from the registration strings in [`register_number_of_people_states_80634cf0`].
pub unsafe fn otehon_clear_construct(screen: usize) -> usize {
    let otehon_clear = DOtehonClear::at(screen);
    // observed: Ghidra drops the `this` argument of 0x8006C420; the sibling
    // screen constructors pass the new object.
    abi_call1!(0x8006_C420, screen);
    platform::write_u32(screen + DOtehonClear::OFFSET_VPTR, crate::platform::rel(0x807D_E588));
    platform::write_u32(otehon_clear.state_mgr_addr() as usize, crate::platform::rel(0x807D_E608));
    UiStateMgr::at(screen + DOtehonClear::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(screen + DOtehonClear::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_E638));
    UiStateMgr::at(screen + DOtehonClear::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_E650));
    UiStateMgr::at(screen + DOtehonClear::OFFSET_STATE_MGR).set_unk_10( screen as u32);
    UiStateMgr::at(screen + DOtehonClear::OFFSET_STATE_MGR).set_unk_14( 0);

    // unknown: 0x8015FC90 builds the interface/helper object at +0x88 from the
    // two interface vtables and the shared context at 0x808268A0.
    abi_call4!(
        0x8015_FC90,
        screen + DOtehonClear::OFFSET_STATE_MGR + 0x18,
        screen + DOtehonClear::OFFSET_STATE_MGR + 0x4,
        screen + DOtehonClear::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_68A0u32),
    );

    otehon_clear.set_unk_b4(0);
    platform::write_u32(otehon_clear.state_mgr_addr() as usize, crate::platform::rel(0x807D_E5D8));
    otehon_clear.set_unk_b5(0);
    platform::write_u32(crate::platform::rel(0x8082_6890), screen as u32);
    screen
}

/// Releases a `dNumberOfPeopleChange_c` state without running the interface
/// destructor.
///
/// This is the short destructor shape used by the two adjacent registered
/// callbacks: it only calls the allocator release helper.
///
/// # Original
/// `FUN_806357A0`, `0x806357A0`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806357a0_FUN_806357a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state/descriptor object, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(state)` when both arguments are non-null/positive.
///
/// # Safety
/// `state` must be null or a live allocation.
///
/// # Confidence
/// high - one condition and one call; Ghidra drops the pointer argument at the
/// call, but its role is the same release helper used by the other destructors.
pub unsafe fn free_object_when_flagged_806357a0(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        // observed: Ghidra prints `func_0x802b9280()` with no argument.
        abi_call1!(0x802B_9280, state);
    }
    state
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// `FUN_806357E0`, `0x806357E0`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806357e0_FUN_806357e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - two visible conditions and two calls.
pub unsafe fn destroy_member_then_free_when_flagged_806357e0(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_806357e0`].
///
/// The REL keeps both entries even though their bodies match; the second one is
/// registered as a separate state callback. The Rust deliberately keeps both
/// bodies so the original call targets still resolve.
///
/// # Original
/// `FUN_80635840`, `0x80635840`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/80635840_FUN_80635840.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_806357e0`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_806357e0`].
///
/// # Confidence
/// high - the export body is identical to `0x806357E0`.
pub unsafe fn destroy_member_then_free_when_flagged_80635840(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Handles the player-count screen's confirm input.
///
/// The function only runs while the owner's `+0x297` byte is clear. It queries
/// the per-frame record at `0x80429F50[0] + 4` for button masks 8 and 4, then
/// asks the current view object for virtual slot `+0x20` with `0x900`. On a
/// non-zero answer it marks `+0x296`, optionally sets the exit flag `+0x298`
/// when the selected count is not 1, and dispatches the state object at
/// `0x80826960`. The two mask checks store the pending count at `+0x284`.
///
/// # Original
/// `FUN_80635B10`, `0x80635B10`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/80635b10_FUN_80635b10.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `handler` - the `dOtehonClear_c` screen; `+0xAC` holds its yes/no window.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the owner's `+0x284`, `+0x296` and `+0x298`; may dispatch through the
/// vtable at `handler + 0x70`.
///
/// # Safety
/// `handler`, the owner at `+0xAC`, the frame array at `0x80429F50` and the
/// view object at `0x8042A468` must be live.
///
/// # Confidence
/// medium - the flow and addresses are explicit; the exact input-bit and
/// `0x900` meanings are inferred from the neighbouring select-screen code.
pub unsafe fn otehon_clear_execute_state_yes_no_window_select_wait(handler: usize) {
    let otehon_clear = DOtehonClear::at(handler);
    let owner = otehon_clear.yes_no_window() as usize;
    if DYesNoWindow::at(owner).unk_297() != 0 {
        return;
    }

    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let frame_array_fields = UirOtehonClearFrameArray::at(frame_array);
    let record = frame_array_fields.unk_4() as usize;

    if abi_call2!(0x800B_63A0, record, 8) == 0 {
        if abi_call2!(0x800B_63A0, record, 4) == 0 {
            let view = platform::read_u32(0x8042_A468) as usize;
            if vmethod1(view, 0x20, 0x900) != 0 {
                DYesNoWindow::at(owner).set_unk_296(1);
                if (DYesNoWindow::at(owner).unk_284() as i32) != 1 {
                    DYesNoWindow::at(owner).set_unk_298(1);
                }
                vmethod1(handler + DOtehonClear::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6960));
            }
        } else {
            DYesNoWindow::at(owner).set_unk_284(0);
        }
    } else {
        DYesNoWindow::at(owner).set_unk_284(1);
    }
}

/// Handles the player-count screen's alternate confirm input.
///
/// This is the larger sibling of [`otehon_clear_execute_state_yes_no_window_select_wait`]. In addition to the same two
/// button-mask probes and the `0x900` view query, it consults the handler's
/// `+0xB0` pointer and `+0xB9` byte before setting the exit flag, and it
/// dispatches state `0x80826A20`.
///
/// # Original
/// `FUN_80635D00`, `0x80635D00`, 280 bytes,
/// `work/ghidra/rel-d_basesNP/export/80635d00_FUN_80635d00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `handler` - the `dOtehonClear_c` screen; `+0xAC` holds its yes/no window.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the owner's `+0x284`, `+0x296` and `+0x298`; may dispatch through the
/// vtable at `handler + 0x70`.
///
/// # Safety
/// `handler`, the owner at `+0xAC`, the frame array at `0x80429F50` and the
/// view object at `0x8042A468` must be live.
///
/// # Confidence
/// medium - flow and addresses are explicit; the `+0xB0`/`+0xB9` roles and the
/// input-bit meanings are inferred from the surrounding screen code.
pub unsafe fn otehon_clear_execute_state_clear_confirmation_select_wait(handler: usize) {
    let otehon_clear = DOtehonClear::at(handler);
    let owner = otehon_clear.yes_no_window() as usize;
    if DYesNoWindow::at(owner).unk_297() != 0 {
        return;
    }

    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let frame_array_fields = UirOtehonClearFrameArray::at(frame_array);
    // observed 0x80635D34, 0x80635D54: the record is loaded for each test, and
    // 0x80635D44, 0x80635D68, 0x80635D9C load the window again after the calls.
    if abi_call2!(0x800B_63A0, frame_array_fields.unk_4() as usize, 8) == 0 {
        if abi_call2!(0x800B_63A0, frame_array_fields.unk_4() as usize, 4) == 0 {
            let view = platform::read_u32(0x8042_A468) as usize;
            if vmethod1(view, 0x20, 0x900) != 0 {
                let owner = otehon_clear.yes_no_window() as usize;
                DYesNoWindow::at(owner).set_unk_296(1);
                if otehon_clear.unk_b0() == 0 {
                    DYesNoWindow::at(owner).set_unk_298(1);
                } else if (DYesNoWindow::at(owner).unk_284() as i32) == 1
                    || otehon_clear.unk_b9() == 0
                {
                    DYesNoWindow::at(owner).set_unk_298(1);
                }
                vmethod1(handler + DOtehonClear::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6A20));
            }
        } else {
            DYesNoWindow::at(otehon_clear.yes_no_window() as usize).set_unk_284(0);
        }
    } else {
        DYesNoWindow::at(otehon_clear.yes_no_window() as usize).set_unk_284(1);
    }
}

/// Requests exit from the player-count screen.
///
/// Sets the handler's transition byte `+0xB6`. When the animation object at
/// `+0xB0` is null it clears `+0xB8`; otherwise it either starts the exit
/// animation through virtual slot `+0x114` or polls slot `+0x110`, clears
/// `+0xB8` when that poll succeeds, and sets the global display transition byte
/// at `0x80429F7C + 0xB5A`.
///
/// # Original
/// `FUN_80635EA0`, `0x80635EA0`, 160 bytes,
/// `work/ghidra/rel-d_basesNP/export/80635ea0_FUN_80635ea0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `handler` - state-handler object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB6`, `+0xB8`, the global byte at `0x8042AAD6`, and may run an
/// animation virtual method on the object at `+0xB0`.
///
/// # Safety
/// `handler` and the optional animation object at `+0xB0` must be live.
///
/// # Confidence
/// high - the branch tree and both virtual slots are explicit; the global byte
/// is written at the literal address the C shows.
pub unsafe fn otehon_clear_initialize_state_scene_change_wait(handler: usize) {
    let otehon_clear = DOtehonClear::at(handler);
    let animation = otehon_clear.unk_b0() as usize;
    otehon_clear.set_unk_b6(1);

    if animation == 0 {
        otehon_clear.set_unk_b8(0);
    } else if otehon_clear.unk_b7() == 0 {
        actor_method0(animation, 0x114);
    } else {
        if actor_method0(animation, 0x110) != 0 {
            otehon_clear.set_unk_b8(0);
        }
        // observed: `_DAT_80429F7C + 0xB5A`, i.e. 0x8042AAD6.
        platform::write_u8(platform::read_u32(0x8042_9F7C) as usize + 0xB5A, 1);
    }
}


/// Registers the eight `dOtehonClear_c` state descriptors.
///
/// The states are `OtehonCheck`, `YesNoWindowOnStageWait`,
/// `YesNoWindowSelectWait`, `YesNoWindowHitAnimeEndWait`,
/// `ClearConfirmationWindowOnStageWait`, `ClearConfirmationSelectWait`,
/// `ClearConfirmationHitAnimeEndWait` and `SceneChangeWait`. All use the shared
/// state vtable `0x807DE998` and the destructor [`destroy_otehon_clear_state_806367e0`].
///
/// The function first copies four shared data words and links the class-name
/// node through `0x806367C0`, then copies one more main.dol word before the
/// first descriptor. The first node sits at `descriptor - 0x0C`; the rest at
/// `descriptor - 0x10`.
///
/// # Original
/// `FUN_80636130`, `0x80636130`, 1,668 bytes,
/// `work/ghidra/rel-d_basesNP/export/80636130_FUN_80636130.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807DE564` and `0x807DE570..0x807DE578`, pushes the class node at
/// `0x80826880`, writes `0x8082688C`, then builds eight descriptors from
/// `0x808268A0`.
///
/// # Safety
/// The REL data and BSS must be writable; run once during boot.
///
/// # Confidence
/// high - all eight state strings, the prelude stores and the shared vtable
/// are explicit.
pub unsafe fn register_otehon_clear_states_80636130() {
    // observed: four shared data words copied from main.dol/REL data.
    platform::write_u32(crate::platform::rel(0x807D_E564), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x807D_E570), platform::read_u32(crate::platform::rel(0x807C_7D08)));
    platform::write_u32(crate::platform::rel(0x807D_E574), platform::read_u32(crate::platform::rel(0x807C_7D0C)));
    platform::write_u32(crate::platform::rel(0x807D_E578), platform::read_u32(crate::platform::rel(0x807C_7D10)));
    // unknown: 0x806367C0 is the class-name node callback; no exported body.
    push_registry_node_80600160(0, crate::platform::rel(0x8063_67C0), crate::platform::rel(0x8082_6880));
    // observed: one main.dol word copied into the shared data block.
    platform::write_u32(crate::platform::rel(0x8082_688C), platform::read_u32(0x8042_CF84));
    register_state_desc(
        crate::platform::rel(0x8082_68A0),
        crate::platform::rel(0x807D_E808), // dOtehonClear_c::StateID_OtehonCheck
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E6E8),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_6894),
    );
    register_state_desc(
        crate::platform::rel(0x8082_68E0),
        crate::platform::rel(0x807D_E82C), // dOtehonClear_c::StateID_YesNoWindowOnStageWait
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E70C),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_68D0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6920),
        crate::platform::rel(0x807D_E85C), // dOtehonClear_c::StateID_YesNoWindowSelectWait
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E730),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_6910),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6960),
        crate::platform::rel(0x807D_E88C), // dOtehonClear_c::StateID_YesNoWindowHitAnimeEndWait
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E754),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_6950),
    );
    register_state_desc(
        crate::platform::rel(0x8082_69A0),
        crate::platform::rel(0x807D_E8C0), // dOtehonClear_c::StateID_ClearConfirmationWindowOnStageWait
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E778),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_6990),
    );
    register_state_desc(
        crate::platform::rel(0x8082_69E0),
        crate::platform::rel(0x807D_E8FC), // dOtehonClear_c::StateID_ClearConfirmationSelectWait
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E79C),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_69D0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6A20),
        crate::platform::rel(0x807D_E930), // dOtehonClear_c::StateID_ClearConfirmationHitAnimeEndWait
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E7C0),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_6A10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6A60),
        crate::platform::rel(0x807D_E970), // dOtehonClear_c::StateID_SceneChangeWait
        crate::platform::rel(0x807D_E998),
        crate::platform::rel(0x807D_E7E4),
        crate::platform::rel(0x8063_67E0),
        crate::platform::rel(0x8082_6A50),
    );
}

/// Destroys one registered `dOtehonClear_c` state object.
///
/// # Original
/// `FUN_806367e0`, `0x806367E0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806367e0_FUN_806367e0.c`.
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
pub unsafe fn destroy_otehon_clear_state_806367e0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806360d0` at `0x806360D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806360d0_FUN_806360d0.c`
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
/// - Ghidra: `FUN_806360d0` at `0x806360D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806360d0_FUN_806360d0.c`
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
pub unsafe fn call_interface_slot_18_806360d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80636100` at `0x80636100` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80636100_FUN_80636100.c`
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
/// - Ghidra: `FUN_80636100` at `0x80636100` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80636100_FUN_80636100.c`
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
pub unsafe fn call_interface_slot_c_80636100(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
