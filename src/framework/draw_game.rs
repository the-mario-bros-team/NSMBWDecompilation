//! `dDrawGame_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DDrawGame, LytPane};
use crate::game::bases::*;


/// Constructs a `dDemoMessage_c` screen object in place.
///
/// Installs class vtable `0x807D51F8` at `+0x60`, builds the layout at `+0x70`
/// and the NW4R interface at `+0x220`, clears the byte at `+0x24C`, and
/// replaces the interface vtable at `+0x208` with `0x807D5248`.
///
/// # Original
/// `FUN_80611e00`, `0x80611E00`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80611e00_FUN_80611e00.c`.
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
/// the adjacent `dDemoMessage_c` table.
pub unsafe fn d_draw_game_d_draw_game_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    let screen = DDrawGame::at(actor);
    abi_call1!(0x8006_C420, actor);
    DDrawGame::at(actor).set_unk_0_by_1(DDrawGame::OFFSET_VPTR, crate::platform::rel(0x807D_51F8));
    abi_call1!(0x800C_8950, screen.layout_addr() as usize);
    DDrawGame::at(actor).set_unk_0_by_1(DDrawGame::OFFSET_STATE_MGR_VTABLE, crate::platform::rel(0x807D_5278));
    screen.set_state_check_vtable(crate::platform::rel(0x807D_1018));
    screen.set_state_factory_vtable(crate::platform::rel(0x807D_52A8));
    screen.set_state_method_vtable(crate::platform::rel(0x807D_52C0));
    screen.set_state_owner(actor as u32);
    screen.set_unk_21c(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x220, // embedded state method
        actor + DDrawGame::OFFSET_STATE_CHECK_VTABLE,
        actor + DDrawGame::OFFSET_STATE_FACTORY_VTABLE,
        crate::platform::rel(0x8082_3C30u32)
    );
    screen.set_unk_24c(0);
    DDrawGame::at(actor).set_unk_0_by_1(DDrawGame::OFFSET_STATE_MGR_VTABLE, crate::platform::rel(0x807D_5248));
    actor
}

// ---------------------------------------------------------------------------
// Draw screen tail (0x80611EB0..0x806124F0)
//
// The `draw/draw.arc` screen constructed by [`d_draw_game_d_draw_game_c`]: layout `+0x70`
// with its vtable word at `+0x78`, interface at `+0x208`, art pane at `+0x244`,
// number pane at `+0x248`, flags `+0x24D`/`+0x24E`, word `+0x250`.
// ---------------------------------------------------------------------------

/// Frees one element of a draw-screen array when the free flag is set.
///
/// # Original
/// - Ghidra: `FUN_80611eb0` at `0x80611EB0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611eb0_FUN_80611eb0.c`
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
/// high - the guard and the delete call are literal.
pub unsafe fn release_element_80611eb0(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Second copy of [`release_element_80611eb0`]'s release helper.
///
/// # Original
/// - Ghidra: `FUN_80611ef0` at `0x80611EF0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611ef0_FUN_80611ef0.c`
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
/// high - identical body to [`release_element_80611eb0`].
pub unsafe fn release_element_80611ef0(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Releases a draw-screen element and its `+0x18` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80611f30` at `0x80611F30` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611f30_FUN_80611f30.c`
///
/// # Arguments
/// * `element` - array element or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(element + 0x18, 0)`, then frees when `free > 0`.
///
/// # Safety
/// `element` must be null or a live element with the holder at `+0x18`.
///
/// # Confidence
/// medium - the calls are literal; the `+0x18` holder role is `// unknown:`.
pub unsafe fn release_with_slot_80611f30(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x8015_F9F0, element + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Second copy of [`release_with_slot_80611f30`]'s teardown helper.
///
/// # Original
/// - Ghidra: `FUN_80611f90` at `0x80611F90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80611f90_FUN_80611f90.c`
///
/// # Arguments
/// * `element` - array element or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(element + 0x18, 0)`, then frees when `free > 0`.
///
/// # Safety
/// `element` must be null or a live element with the holder at `+0x18`.
///
/// # Confidence
/// medium - identical body to [`release_with_slot_80611f30`]; the holder role is `// unknown:`.
pub unsafe fn release_with_slot_80611f90(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x8015_F9F0, element + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Loads the `draw/draw.arc` archive, its animations, art pane and text panes.
///
/// # Original
/// - Ghidra: `FUN_80612130` at `0x80612130` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612130_FUN_80612130.c`
///
/// # Arguments
/// * `screen` - draw screen built by [`d_draw_game_d_draw_game_c`]; layout `+0x70` with its
///   vtable word at `+0x78`.
///
/// # Returns
/// `true` when the archive loaded.
///
/// # Side effects
/// Mounts `draw/draw.arc` (`0x807D51D8`) and `draw_00.brlyt` (`0x807D51E8`),
/// binds the `draw_00_inDraw` animation group (`0x807D5180`, 3 entries) and the
/// `A00_draw` pane group (`0x807D5198` + table `0x807C6A60`, 3 entries),
/// stores the animation in `+0x244`, binds the `N_draw_00` pane
/// (`0x807D51B0`) into `+0x248` (1 entry) and the `T_draw_00` text group
/// (`0x807D51D0` + table `0x807C6A70`, `0x66`, 2 entries).
///
/// # Safety
/// `screen` and its layout must be live and the NW4R archive API available.
///
/// # Confidence
/// high - every string, count, table and store is literal.
pub unsafe fn load_draw_layout_80612130(screen: usize) -> bool {
    let this = DDrawGame::at(screen);
    let layout = this.layout_addr() as usize;
    let loaded = abi_call3!(0x800C_8CB0, layout, crate::platform::rel(0x807D_51D8u32), 0);
    if loaded != 0 {
        let load_layout = ptr_at(this.layout_vtable() as usize + 0x14);
        abi_call3!(load_layout, layout, crate::platform::rel(0x807D_51E8u32), 0);
        abi_call3!(0x800C_8FB0, layout, crate::platform::rel(0x807D_5180u32), 3);
        abi_call4!(0x800C_90F0, layout, crate::platform::rel(0x807D_5198u32), crate::platform::rel(0x807C_6A60u32), 3);
        let animation = abi_call1!(0x8000_7220, layout);
        this.set_root_pane(animation);
        abi_call4!(0x800C_8D60, layout, crate::platform::rel(0x807D_51B0u32), this.unk_248_addr() as usize, 1);
        abi_call5!(
            0x800C_8F20,
            layout,
            crate::platform::rel(0x807D_51D0u32),
            crate::platform::rel(0x807C_6A70u32),
            0x66,
            2
        );
    }
    loaded != 0
}

/// Empty draw-screen hook.
///
/// The body is a bare `return`, so the compiler emitted four bytes. The slot is
/// kept so the class vtable layout stays verifiable against the export.
///
/// # Original
/// - Ghidra: `FUN_806122f0` at `0x806122f0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806122f0_FUN_806122f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - the export is an empty body.
pub unsafe fn noop_806122f0() {}

/// Transitions the draw screen when exactly one player-status value is active.
///
/// # Original
/// - Ghidra: `FUN_80612310` at `0x80612310` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612310_FUN_80612310.c`
///
/// # Arguments
/// * `screen` - draw screen; interface at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the manager at `0x8042A440` through vtable slot `+0x10`; when the
/// result is exactly `1` (`countLeadingZeros(value - 1) >> 5 != 0`) it sends
/// descriptor `0x80823C70` to the interface's `+0x18` slot.
///
/// # Safety
/// The manager and the interface object must be live.
///
/// # Confidence
/// medium - the count-leading-zeros fold is literal; the queried value's
/// meaning is `// inferred:` from [`da_battle_game_execute_state_demo_start_wait`].
pub unsafe fn d_draw_game_execute_state_fade_in_end_wait(screen: usize) {
    let manager = platform::read_u32(0x8042_A440) as usize;
    let value = vmethod0(manager, 0x10) as i32;
    // observed: Ghidra spells the test `countLeadingZeros(value - 1) >> 5`,
    // which is true only when `value == 1`.
    if value.wrapping_sub(1).leading_zeros() >> 5 != 0 {
        vmethod1(screen + DDrawGame::OFFSET_STATE_MGR_VTABLE, 0x18, crate::platform::rel(0x8082_3C70));
    }
}

/// Restarts the draw layout and shows the art pane.
///
/// # Original
/// - Ghidra: `FUN_806123a0` at `0x806123a0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806123a0_FUN_806123a0.c`
///
/// # Arguments
/// * `screen` - draw screen; layout `+0x70`, art pane `+0x244`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts layout animation `0` and sets bit 0 of the art pane's `+0xBB` byte.
///
/// # Safety
/// `screen`, its layout and its art pane must be live.
///
/// # Confidence
/// high - the call and the bit set are literal.
pub unsafe fn d_draw_game_initialize_state_on_stage_anime_end_wait(screen: usize) {
    abi_call3!(0x800C_92F0, DDrawGame::at(screen).layout_addr() as usize, 0, 0);
    let pane = LytPane::at(DDrawGame::at(screen).root_pane() as usize);
    pane.set_flags_bb(pane.flags_bb() | 1);
}

/// Advances the draw screen when its layout is idle.
///
/// # Original
/// - Ghidra: `FUN_806123f0` at `0x806123f0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806123f0_FUN_806123f0.c`
///
/// # Arguments
/// * `screen` - draw screen; layout `+0x70`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout is idle, dispatches descriptor `0x80823CB0` through the
/// interface `+0x18` slot.
///
/// # Safety
/// `screen`, its layout and its interface object must be live.
///
/// # Confidence
/// high - the guard, slot and descriptor are literal.
pub unsafe fn d_draw_game_execute_state_on_stage_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, DDrawGame::at(screen).layout_addr() as usize, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DDrawGame::OFFSET_STATE_MGR_VTABLE, 0x18, crate::platform::rel(0x8082_3CB0));
    }
}

/// Restarts the draw layout at animation `1` and clears the `+0x250` word.
///
/// # Original
/// - Ghidra: `FUN_80612460` at `0x80612460` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612460_FUN_80612460.c`
///
/// # Arguments
/// * `screen` - draw screen; layout `+0x70`, word `+0x250`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts layout animation `1` and writes `0` to `+0x250`.
///
/// # Safety
/// `screen` and its layout must be live.
///
/// # Confidence
/// high - the call and the store are literal; the `+0x250` role is
/// `// unknown:`.
pub unsafe fn d_draw_game_initialize_state_disp_end_wait(screen: usize) {
    abi_call2!(0x800C_9380, DDrawGame::at(screen).layout_addr() as usize, 1);
    DDrawGame::at(screen).set_unk_250(0);
}

/// Advances the draw screen and raises both of its flags.
///
/// # Original
/// - Ghidra: `FUN_806124f0` at `0x806124f0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806124f0_FUN_806124f0.c`
///
/// # Arguments
/// * `screen` - draw screen; layout `+0x70`, interface `+0x208`, flags
///   `+0x24D`/`+0x24E`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout is idle, dispatches descriptor `0x80823C70` through the
/// interface, then writes `1` to `+0x24D` and `0` to `+0x24E`.
///
/// # Safety
/// `screen`, its layout and its interface object must be live.
///
/// # Confidence
/// high - the guard, descriptor and both stores are literal.
pub unsafe fn d_draw_game_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, DDrawGame::at(screen).layout_addr() as usize, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DDrawGame::OFFSET_STATE_MGR_VTABLE, 0x18, crate::platform::rel(0x8082_3C70));
        DDrawGame::at(screen).set_exit_done(1);
        DDrawGame::at(screen).set_visible(0);
    }
}


/// Registers the four `dDrawGame_c` states.
///
/// The names are `FadeInEndWait`, `OnStageAnimeEndWait`, `DispEndWait` and
/// `ExitAnimeEndWait`.
///
/// # Original
/// `FUN_80612740`, `0x80612740`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/80612740_FUN_80612740.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four descriptors at `0x80823C30..0x80823D1C` and four nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings and shared vtable `0x807D5484` are explicit.
pub unsafe fn register_draw_states_80612740() {
    register_state_desc(
        crate::platform::rel(0x8082_3C30),
        crate::platform::rel(0x807D_53E8), // dDrawGame_c::StateID_FadeInEndWait
        crate::platform::rel(0x807D_5484),
        crate::platform::rel(0x807D_5358),
        crate::platform::rel(0x8061_2A80),
        crate::platform::rel(0x8082_3C20),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3C70),
        crate::platform::rel(0x807D_540C), // dDrawGame_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807D_5484),
        crate::platform::rel(0x807D_537C),
        crate::platform::rel(0x8061_2A80),
        crate::platform::rel(0x8082_3C60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3CB0),
        crate::platform::rel(0x807D_5438), // dDrawGame_c::StateID_DispEndWait
        crate::platform::rel(0x807D_5484),
        crate::platform::rel(0x807D_53A0),
        crate::platform::rel(0x8061_2A80),
        crate::platform::rel(0x8082_3CA0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3CF0),
        crate::platform::rel(0x807D_545C), // dDrawGame_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_5484),
        crate::platform::rel(0x807D_53C4),
        crate::platform::rel(0x8061_2A80),
        crate::platform::rel(0x8082_3CE0),
    );
}

/// Destroys one registered `dDrawGame_c` state object.
///
/// # Original
/// `FUN_80612a80`, `0x80612A80`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80612a80_FUN_80612a80.c`.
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
pub unsafe fn destruct_and_free_when_flagged_80612a80(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806126e0` at `0x806126E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806126e0_FUN_806126e0.c`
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
/// - Ghidra: `FUN_806126e0` at `0x806126E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806126e0_FUN_806126e0.c`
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
pub unsafe fn call_interface_slot_18_806126e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80612710` at `0x80612710` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612710_FUN_80612710.c`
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
/// - Ghidra: `FUN_80612710` at `0x80612710` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80612710_FUN_80612710.c`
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
pub unsafe fn call_interface_slot_c_80612710(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
