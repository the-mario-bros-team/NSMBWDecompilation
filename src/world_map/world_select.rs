//! `dWorldSelect_c`: the world select screen, 34 functions.
//!
//! Start at [`d_world_select_ctor`] (its first function). The fields are typed by the
//! [`DWorldSelect`] view of guest memory
//! (`layouts/worldmap/dWorldSelect_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecBuildWorldSelectStateObjectsSource;
use crate::game::layouts::Obj80429F50;
use crate::game::layouts::RecBuildWorldSelectStateObjectsDestination;
use crate::game::layouts::RecDWorldSelectInitializeStateIsLandSizeDownScreen;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DWorldSelect, Rec807bb9f0Pane, Rec807bba40Pane, Rec807bbc30Pane, RecDWorldSelectExecuteStateIsLandSizeDownEntry, RecDWorldSelectExecuteStateIslandMovePane, RecDWorldSelectExecuteStateIslandMoveRecord, RecDWorldSelectExecuteStateOnStageWaitPane, RecDWorldSelectExecuteStateOnStageWaitReference, RecDWorldSelectExecuteStateSelectExpandSub, RecDWorldSelectExecuteStateSelectRecord, RecDWorldSelectGetIslandMoveAngleFirst, RecDWorldSelectGetIslandMoveAngleSecond, RecDWorldSelectInitializeStateDecisionAnimeEndWaitPane, RecDWorldSelectInitializeStateIsLandSizeDownPane, RecDWorldSelectInitializeStateOpenAnimeEndWaitSelected, WorldSelectUnk20c, WorldSelectUnk268, WorldSelectUnk26c, WorldSelectUnk26cUnk208, WorldSelectUnk26cUnk220, WorldSelectUnk26cUnk224, WorldSelectUnk270, WorldSelectUnk274, WorldSelectUnk278};
use super::engine::*;

/// `"worldSelectMap/worldSelectMap.arc"`
const STR_WORLDSELECTMAP_WORLDSELECTMAP_ARC: usize = 0x8082_0D0C;
/// `"worldSelectMap_12.brlyt"`
const STR_WORLDSELECTMAP_12_BRLYT: usize = 0x8082_0D30;
/// `"Wm_cs_w9appear"`
const STR_WM_CS_W9APPEAR: usize = 0x8082_0D48;
/// `dWorldSelect_c`'s vtable.
const VTABLE: u32 = 0x8082_0D58;


/// Constructs the screen whose interface context is `0x808340F8` in place.
///
/// Runs the actor base constructor, installs class vtable `0x80820D58`, builds
/// the layout at `+0x74`, the interface group at `+0x20C..+0x220`, and the NW4R
/// interface wrapper at `+0x224`. The interface vtable is replaced by
/// `0x80820DA8` and the byte at `+0x2B2` is cleared.
///
/// # Original
/// `FUN_807BB1C0`, `0x807BB1C0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/807bb1c0_FUN_807bb1c0.c`.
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
/// `+0x74`, `+0x20C..+0x224` and `+0x2B2`.
///
/// # Safety
/// `actor` must point to at least `0x2B3` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// unknown:`.
pub unsafe fn d_world_select_ctor(actor: usize) -> usize {
    let select = DWorldSelect::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(D_BASE_CT, actor);
    platform::write_u32(actor + DWorldSelect::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(LYT_BASE_CT, select.layout().addr());
    select.set_unk_20c(crate::platform::rel(0x8082_0DD8));
    select.set_unk_210(crate::platform::rel(0x807D_1018));
    select.set_unk_214(crate::platform::rel(0x8082_0E08));
    select.set_unk_218(crate::platform::rel(0x8082_0E20));
    select.set_unk_21c(actor as u32);
    select.set_unk_220(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        S_STATE_METHOD_USR_FI_CT,
        actor + 0x224,
        actor + 0x210,
        actor + 0x214,
        crate::platform::rel(0x8083_40F8u32)
    );
    select.set_unk_2b2(0);
    select.set_unk_20c(crate::platform::rel(0x8082_0DA8));
    actor
}

/// Releases a world-select pane pointer array.
///
/// # Original
/// - Ghidra: `FUN_807bb270` at `0x807bb270` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb270_FUN_807bb270.c`
///
/// # Arguments
/// * `object` - base of the array; may be null.
/// * `count` - element count; only a positive count frees.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls the allocator free `0x802B9280(object)` under the two guards.
///
/// # Safety
/// `object` must be an allocation owned by the caller, or null.
///
/// # Confidence
/// high - the guards, the free and the return are literal.
pub unsafe fn release_pane_pointer_array_807bb270(object: usize, count: i32) -> usize {
    if object != 0 && count > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Releases a second world-select pane pointer array (twin of
/// [`release_pane_pointer_array_807bb270`]).
///
/// # Original
/// - Ghidra: `FUN_807bb2b0` at `0x807bb2b0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb2b0_FUN_807bb2b0.c`
///
/// # Arguments
/// * `object` - base of the array; may be null.
/// * `count` - element count; only a positive count frees.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls the allocator free `0x802B9280(object)` under the two guards.
///
/// # Safety
/// `object` must be an allocation owned by the caller, or null.
///
/// # Confidence
/// high - byte-for-byte the same body as `FUN_807bb270`.
pub unsafe fn release_second_pane_pointer_array_807bb2b0(object: usize, count: i32) -> usize {
    if object != 0 && count > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Tears down a world-select element and frees it.
///
/// # Original
/// - Ghidra: `FUN_807bb2f0` at `0x807bb2f0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb2f0_FUN_807bb2f0.c`
///
/// # Arguments
/// * `object` - element to release; may be null.
/// * `count` - when positive the storage is freed as well.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` (sub-object teardown) and then
/// `0x802B9280(object)` when `count > 0`.
///
/// # Safety
/// `object` must be a live element of at least `0x1C` bytes, or null.
///
/// # Confidence
/// high - both guards and both calls are literal; the C's redundant
/// `object + 0x18 != 0` test is kept as an `// observed:` note.
pub unsafe fn destroy_world_select_element_807bb2f0(object: usize, count: i32) -> usize {
    if object != 0 {
        // observed: the C also tests `object + 0x18 != 0`, always true here.
        abi_call2!(S_STATE_METHOD_DT, object + 0x18, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Tears down a second world-select element (twin of [`destroy_world_select_element_807bb2f0`]).
///
/// # Original
/// - Ghidra: `FUN_807bb350` at `0x807bb350` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb350_FUN_807bb350.c`
///
/// # Arguments
/// * `object` - element to release; may be null.
/// * `count` - when positive the storage is freed as well.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` and then `0x802B9280(object)` when
/// `count > 0`.
///
/// # Safety
/// `object` must be a live element of at least `0x1C` bytes, or null.
///
/// # Confidence
/// high - the same body as `FUN_807bb2f0`.
pub unsafe fn destroy_second_world_select_element_807bb350(object: usize, count: i32) -> usize {
    if object != 0 {
        abi_call2!(S_STATE_METHOD_DT, object + 0x18, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Loads the `worldSelectMap` layout and binds its panes.
///
/// # Original
/// - Ghidra: `FUN_807bb510` at `0x807bb510` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb510_FUN_807bb510.c`
///
/// # Arguments
/// * `screen` - world-select screen object; layout at `+0x74`, layout vtable
///   pointer at `+0x7C`.
///
/// # Returns
/// `true` when `0x800C8CB0` accepted `worldSelectMap_worldSelectMap.arc`,
/// `false` otherwise.
///
/// # Side effects
/// On success opens `worldSelectMap_12.brlyt`, binds the
/// `worldSelectMap_12_inWindow` animation table, the `A00_Window` pane
/// animation and the `N_wCC_00`/`P_bg_00` panes; stores the animation id at
/// `+0x270` and the two pane handles at `+0x274`/`+0x278`.
///
/// # Safety
/// `screen + 0x74` must be a live layout and the NW4R layout helpers must be
/// usable.
///
/// # Confidence
/// high - every string, table address, pane name and field offset is literal;
/// the helper meanings are the same as in `load_char_select_layout_80602160`.
pub unsafe fn load_world_select_map_layout_807bb510(screen: usize) -> bool {
    let select = DWorldSelect::at(screen);
    let loaded = abi_call3!(LYT_BASE_READ_RESOURCE, select.layout().addr(), crate::platform::rel(STR_WORLDSELECTMAP_WORLDSELECTMAP_ARC), 0) != 0;
    if loaded {
        // observed: the vtable is reached through `+0x7C` but `this` is `+0x74`.
        let open = ptr_at(ptr_at(screen + 0x7C) + 0x14);
        abi_call3!(open, select.layout().addr(), crate::platform::rel(STR_WORLDSELECTMAP_12_BRLYT), 0);

        // unknown: 0x800C8FB0 binds an NW4R animation table.
        abi_call3!(LYT_BASE_ANIME_RES_REGISTER, select.layout().addr(), crate::platform::rel(0x8082_0CD0u32), 2);
        // unknown: 0x800C90F0 binds the `A00_Window` pane animation.
        abi_call4!(LYT_BASE_GROUP_REGISTER, select.layout().addr(), crate::platform::rel(0x8082_0CE8u32), crate::platform::rel(0x807D_09F0u32), 2);

        // unknown: 0x80007220 returns the current animation id.
        let animation = abi_call1!(MULTI_GET_ROOT_PANE, select.layout().addr());
        select.set_unk_270(animation);

        // unknown: 0x800C8D60 binds the `N_wCC_00` pane into `+0x274`.
        abi_call4!(LYT_BASE_N_PANE_REGISTER, select.layout().addr(), crate::platform::rel(0x8082_0CFCu32), screen + 0x274, 1);
        // unknown: 0x800C8E40 binds the `P_bg_00` pane into `+0x278`.
        abi_call4!(LYT_BASE_P_PANE_REGISTER, select.layout().addr(), crate::platform::rel(0x8082_0D08u32), screen + 0x278, 1);
    }
    loaded
}

/// Finalises the world-select screen and republishes the selected pane.
///
/// # Original
/// - Ghidra: `FUN_807bb630` at `0x807bb630` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb630_FUN_807bb630.c`
///
/// # Arguments
/// * `screen` - world-select screen object; ready flag at `+0x2B3`.
///
/// # Returns
/// Always `1`, matching the C's `return 1`.
///
/// # Side effects
/// When `+0x2B3` is set: closes the interface object at `+0x20C`, calls
/// `0x800C9560` on the layout, closes the layout through its `+0x7C` vtable,
/// then runs `0x807BBA40` and `0x807BB710`.
///
/// # Safety
/// The interface at `+0x20C` and the layout at `+0x74` must be live with valid
/// vtables.
///
/// # Confidence
/// medium - the guard, the four calls and the return are literal; the two
/// receiver expressions are `// inferred:` because the export prints the first
/// virtual call without arguments.
pub unsafe fn execute_world_select_screen_807bb630(screen: usize) -> u32 {
    let select = DWorldSelect::at(screen);
    if select.unk_2b3() != 0 {
        // inferred: the interface object at `+0x20C` is the receiver.
        let close_interface = ptr_at(ptr_at(screen + 0x20C) + 0x10);
        abi_call1!(close_interface, screen + 0x20C);
        abi_call1!(LYT_BASE_ANIME_PLAY, select.layout().addr());
        // observed: the layout vtable is reached through `+0x7C`.
        let close_layout = ptr_at(ptr_at(screen + 0x7C) + 0x10);
        abi_call1!(close_layout, select.layout().addr());
        abi_call1!(crate::platform::rel(0x807B_BA40), screen);
        abi_call1!(crate::platform::rel(0x807B_B710), screen);
    }
    1
}

/// Wraps a world index into the pane range.
///
/// # Original
/// - Ghidra: `FUN_807bb840` at `0x807bb840` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb840_FUN_807bb840.c`
///
/// # Arguments
/// * `screen` - world-select screen object; pane count at `+0x294`.
/// * `index` - candidate pane index, possibly out of range.
///
/// # Returns
/// `0` when `index >= count`, `7` when `index < 0`, otherwise `index`.
///
/// # Side effects
/// None; the function only reads `+0x294`.
///
/// # Safety
/// `screen` must be a live screen object.
///
/// # Confidence
/// high - both comparisons and both literals are explicit. `// inferred:` `7`
/// is the last ordinary world index (world 8 is the special star pane).
pub unsafe fn d_world_select_wrap_island(screen: usize, index: i32) -> i32 {
    let select = DWorldSelect::at(screen);
    if select.unk_294() <= index {
        return 0;
    }
    if index < 0 {
        return 7;
    }
    index
}

/// Writes one angle to every world pane's rotation field.
///
/// # Original
/// - Ghidra: `FUN_807bb9f0` at `0x807bb9f0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb9f0_FUN_807bb9f0.c`
///
/// # Arguments
/// * `value` - angle applied to every pane, truncated to a signed halfword.
/// * `screen` - world-select screen object; pane pointers at `+0x248`, count
///   at `+0x294`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `value as i16` at `pane + 0x2C6` for each of the `count` panes.
///
/// # Safety
/// Every pointer in `screen + 0x248 .. +0x248 + 4*count` must be a live pane
/// with at least `0x2C8` bytes.
///
/// # Confidence
/// medium - the loop, the stride and the store are literal; the export types
/// the value as `double` although the callers pass a single-precision angle in
/// `f1` and the body truncates it with `(short)(int)`.
pub unsafe fn set_world_pane_rotation_807bb9f0(value: f32, screen: usize) {
    let select = DWorldSelect::at(screen);
    let count = select.unk_294();
    let mut index = 0;
    let mut slot = screen + 0x248;
    while index < count {
        let pane = platform::read_u32(slot) as usize;
        slot += 4;
        Rec807bb9f0Pane::at(pane).set_unk_2c6(value as i32 as u16);
        index += 1;
    }
}

/// Raises or clears one flag on every world pane.
///
/// # Original
/// - Ghidra: `FUN_807bbc30` at `0x807bbc30` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bbc30_FUN_807bbc30.c`
///
/// # Arguments
/// * `screen` - world-select screen object; pane pointers at `+0x248`, count
///   at `+0x294`.
/// * `flag` - byte written to `pane + 0x275`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For `count + 1` panes: writes the flag, then calls `0x80766F20` once per
/// pane.
///
/// # Safety
/// Every pointer in the pane array must be live; `0x80766F20` must be usable.
///
/// # Confidence
/// medium - the loop bound, the store offset and the per-iteration call are
/// literal; the export prints `0x80766F20` without arguments (`// unknown:`),
/// so it is called with none.
pub unsafe fn set_flag_on_world_islands_807bbc30(screen: usize, flag: u8) {
    let select = DWorldSelect::at(screen);
    let count = select.unk_294();
    let mut slot = screen + 0x248;
    let mut index = 0;
    while index < count + 1 {
        let pane = platform::read_u32(slot) as usize;
        Rec807bbc30Pane::at(pane).set_unk_275(flag);
        // the export shows no arguments for 0x80766F20; r3 holds the pane.
        platform::call1(crate::platform::rel(0x8076_6F20), pane as u32);
        slot += 4;
        index += 1;
    }
}

/// Counts down the back-navigation delay and advances the neighbouring pane.
///
/// # Original
/// - Ghidra: `FUN_807bbca0` at `0x807bbca0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bbca0_FUN_807bbca0.c`
///
/// # Arguments
/// * `screen` - world-select screen object; delay at `+0x290`, selection at
///   `+0x27C`, direction byte at `+0x2B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x290`. When it reaches zero and `0x807BB8D0` reports a move,
/// switches the interface to descriptor `0x80834238` and raises `+0x2B5`.
///
/// # Safety
/// `screen` and its interface object at `+0x20C` must be live.
///
/// # Confidence
/// medium - the counter, the guard, the descriptor and the flag store are
/// literal; the callee and the descriptor names are `// unknown:`.
pub unsafe fn count_down_back_navigation_delay_807bbca0(screen: usize) {
    let select = DWorldSelect::at(screen);
    let frames = select.unk_290() - 1;
    select.set_unk_290(frames);
    if frames < 1 {
        let moved = abi_call3!(
            crate::platform::rel(0x807B_B8D0),
            screen,
            (select.unk_27c() as u32),
            select.unk_2b4(),
        );
        if moved != 0 {
            vmethod1(screen + 0x20C, 0x18, crate::platform::rel(0x8083_4238));
            select.set_unk_2b5(1);
        }
    }
}

/// Spawns the `Wm_cs_w9appear` effect at the selected world object's position.
///
/// # Original
/// - Ghidra: `FUN_807bbd20` at `0x807bbd20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bbd20_FUN_807bbd20.c`
///
/// # Arguments
/// * `screen` - world-select screen object; the selected world object is the
///   pointer at `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the three floats at `world + 0xAC..+0xB4` into a stack vector and
/// passes that vector to the effect spawner `0x8008FB60(0, "Wm_cs_w9appear",
/// 0, &vector, 0, 0)`.
///
/// # Safety
/// The world object at `+0x268` must be live.
///
/// # Confidence
/// high - the three reads, the argument order and the effect name are literal.
pub unsafe fn spawn_world_appear_effect_807bbd20(screen: usize) {
    let select = DWorldSelect::at(screen);
    let world = select.unk_268() as usize;
    let world_obj = WorldSelectUnk268::at(world);
    // observed: the C copies `+0xAC..+0xB4` into `local_18..local_10` in
    // descending order; it is one three-word position vector.
    let position = crate::platform::GuestLocal::new( [
        world_obj.unk_ac(),
        world_obj.unk_b0(),
        world_obj.unk_b4(),
    ]);
    abi_call6!(
        D_EF_CREATE_PLAYER_EFFECT,
        0,
        crate::platform::rel(STR_WM_CS_W9APPEAR), // "Wm_cs_w9appear"
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Leaves the world-select screen and dims the selected world pane.
///
/// # Original
/// - Ghidra: `FUN_807bc090` at `0x807bc090` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bc090_FUN_807bc090.c`
///
/// # Arguments
/// * `screen` - world-select screen object; branch byte at `+0x2B7`,
///   selection at `+0x27C`, pane pointers at `+0x248`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the layout animations (both the screen layout and the sub-layout at
/// `+0x70` of the object at `+0x26C`), clears `+0x2B5`, resets the selected
/// pane's `+0x2A0` word to the float constant at `0x807D0A14`, sets the
/// selected pane's `+0x277` byte when the selection is not `8`, and clears the
/// screen timer `+0x2A0`.
///
/// # Safety
/// `screen`, `+0x26C` and every pane pointer in the array must be live.
///
/// # Confidence
/// high - every guard, offset, constant and store is literal; the constant at
/// `0x807D0A14` is copied as a raw word because the C copies it without a
/// conversion.
pub unsafe fn d_world_select_initialize_state_open_anime_end_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    let sub = select.unk_26c() as usize;
    if select.unk_2b7() == 0 {
        abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 0, 0);
        abi_call3!(LYT_BASE_ANIME_START_SETUP, sub + 0x70, 0, 0);
    } else {
        abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, select.layout().addr(), 1, 0);
    }
    select.set_unk_2b5(0);

    let selection = select.unk_27c();
    let selected = WmWordCell::at(screen + DWorldSelect::OFFSET_UNK_248 + selection as usize * 4).value() as usize;
    if select.unk_2b7() == 0 {
        RecDWorldSelectInitializeStateOpenAnimeEndWaitSelected::at(selected).set_unk_2a0(platform::read_u32(crate::platform::rel(0x807D_0A14)));
    }
    if selection != 8 {
        RecDWorldSelectInitializeStateOpenAnimeEndWaitSelected::at(selected).set_unk_277(1);
    }
    select.set_unk_2a0((0) as i32);
}

/// Waits twenty frames, then hands the screen to the exit state.
///
/// # Original
/// - Ghidra: `FUN_807bc160` at `0x807bc160` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bc160_FUN_807bc160.c`
///
/// # Arguments
/// * `screen` - world-select screen object; timer at `+0x2A0`, branch byte at
///   `+0x2B7`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x2B7` is clear it increments `+0x2A0` and, on reaching `0x14`,
/// switches the interface to descriptor `0x80834178`. It then waits for the
/// layout to go idle and switches to descriptor `0x80834378`.
///
/// # Safety
/// `screen` and its interface object at `+0x20C` must be live.
///
/// # Confidence
/// high - the threshold `0x14`, both descriptors and the idle query are
/// literal.
pub unsafe fn d_world_select_execute_state_open_anime_end_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    if select.unk_2b7() == 0 {
        let frames = select.unk_2a0() + 1;
        select.set_unk_2a0(frames);
        if frames < 0x14 {
            return;
        }
        vmethod1(screen + 0x20C, 0x18, crate::platform::rel(0x8083_4178));
    }
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(screen + 0x20C, 0x18, crate::platform::rel(0x8083_4378));
    }
}

/// Clears the highlight flag on all nine world panes and stops a sound.
///
/// # Original
/// - Ghidra: `FUN_807bc5d0` at `0x807bc5d0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bc5d0_FUN_807bc5d0.c`
///
/// # Arguments
/// * `screen` - world-select screen object; pane pointers at
///   `+0x248..+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80195380(0x8042A488, 0x78, 1)` (a sound-record stop) and writes
/// `0` to `pane + 0x277` for all nine panes.
///
/// # Safety
/// All nine pane pointers must be live.
///
/// # Confidence
/// high - the nine offsets and the nine identical stores are literal.
pub unsafe fn d_world_select_initialize_state_is_land_size_down(screen: usize) {
    abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x78, 1);
    // observed: the pane-pointer array runs from `+0x248` to `+0x268`.
    const PANE_SLOTS: [usize; 9] = [
        0x248, 0x24C, 0x250, 0x254, 0x258, 0x25C, 0x260, 0x264, 0x268,
    ];
    for slot in PANE_SLOTS {
        let pane = WmWordCell::at(screen + RecDWorldSelectInitializeStateIsLandSizeDownScreen::OFFSET_UNK_0 + slot).value() as usize;
        RecDWorldSelectInitializeStateIsLandSizeDownPane::at(pane).set_unk_277(0);
    }
}

/// Restarts the freeze state and both layout animations.
///
/// # Original
/// - Ghidra: `FUN_807bca90` at `0x807bca90` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bca90_FUN_807bca90.c`
///
/// # Arguments
/// * `screen` - world-select screen object; sub-layout at `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8019C9F0(0x8042A4A8)` and starts clip `1` on the screen layout and
/// on the sub-layout at `+0x70` of the object at `+0x26C`.
///
/// # Safety
/// The screen layout and the sub-layout must be live.
///
/// # Confidence
/// high - the three calls and the clip id are literal.
pub unsafe fn d_world_select_initialize_state_exit_anime_end_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    abi_call1!(0x8019_C9F0, platform::read_u32(0x8042_A4A8));
    abi_call3!(LYT_BASE_ANIME_START_SETUP, select.layout().addr(), 1, 0);
    let sub = select.unk_26c() as usize;
    abi_call3!(LYT_BASE_ANIME_START_SETUP, sub + 0x70, 1, 0);
}

/// Clears the screen's ready flag once the layout has finished leaving.
///
/// # Original
/// - Ghidra: `FUN_807bcaf0` at `0x807bcaf0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bcaf0_FUN_807bcaf0.c`
///
/// # Arguments
/// * `screen` - world-select screen object; ready byte at `+0x2B3`, sub-layout
///   pointer at `+0x26C`, pane at `+0x270`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout reports idle: clears `+0x2B3`, clears the sub-layout's
/// `+0x229`, clears bit 0 of the pane's `+0xBB`, calls [`set_flag_on_world_islands_807bbc30`] with
/// flag `0`, and switches the interface to descriptor `0x808340F8`.
///
/// # Safety
/// `screen`, the sub-layout and the pane must be live.
///
/// # Confidence
/// high - the idle guard, the bit clear, the call and the descriptor are
/// literal.
pub unsafe fn d_world_select_execute_state_exit_anime_end_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    if abi_call2!(LYT_BASE_IS_ANIME, select.layout().addr(), 0xFFFF_FFFF) == 0 {
        select.set_unk_2b3(0);
        let sub = select.unk_26c() as usize;
    let sub_obj = WorldSelectUnk26c::at(sub);
        sub_obj.set_unk_229(0);
        let pane = select.unk_270() as usize;
    let pane_obj = WorldSelectUnk270::at(pane);
        pane_obj.set_unk_bb(pane_obj.unk_bb() & 0xFE);
        crate::platform::in_frame(crate::platform::rel(0x807B_BC30u32), || set_flag_on_world_islands_807bbc30(screen, 0));
        vmethod1(screen + 0x20C, 0x18, crate::platform::rel(0x8083_40F8));
    }
}

/// Confirms the selected world once the entry delay has elapsed.
///
/// # Original
/// - Ghidra: `FUN_807bcce0` at `0x807bcce0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bcce0_FUN_807bcce0.c`
///
/// # Arguments
/// * `screen` - world-select screen object; delay at `+0x29C`, selection at
///   `+0x27C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While `+0x29C` is non-zero it just decrements it. At zero it sets mode `4`
/// through `0x800B0DB0`, selects the world through `0x80102690`, and switches
/// the interface to descriptor `0x80834338`.
///
/// # Safety
/// `screen` and its interface object at `+0x20C` must be live.
///
/// # Confidence
/// high - the counter, the mode constant, the selection argument and the
/// descriptor are literal.
pub unsafe fn d_world_select_execute_state_decision_anime_end_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    let delay = select.unk_29c();
    if delay == 0 {
        abi_call1!(D_FADER_SET_FADER, 4);
        let world = (select.unk_27c() as u32) & 0xFF;
        abi_call3!(D_SC_W_MAP_SET_NEXT_WORLD_SCENE, world, 0, 0);
        vmethod1(screen + 0x20C, 0x18, crate::platform::rel(0x8083_4338));
    } else {
        select.set_unk_29c(delay - 1);
    }
}

/// Starts the world-select fade-out and spawns the appearance effect.
///
/// # Original
/// - Ghidra: `FUN_807bce00` at `0x807bce00` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bce00_FUN_807bce00.c`
///
/// # Arguments
/// * `screen` - world-select screen object; the selected world object is the
///   pointer at `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the float constant at `0x807D0A28` at `world + 0x2A4`, starts the
/// fade at `world + 0x184` through `0x801680E0`, plays sound `0x662` through
/// `0x80195380`, and calls [`spawn_world_appear_effect_807bbd20`].
///
/// # Safety
/// The world object at `+0x268` must be live with a fade object at `+0x184`.
///
/// # Confidence
/// medium - the call order, the field offsets and the sound id are literal;
/// the export prints the first argument of `0x801680E0` as a `double`, but the
/// constant is a single-precision value (see `call_f32_u32`).
pub unsafe fn d_world_select_initialize_state_world9_on_stage_anime_end_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    let world = select.unk_268() as usize;
    let world_obj = WorldSelectUnk268::at(world);
    world_obj.set_unk_2a4(platform::read_u32(crate::platform::rel(0x807D_0A28)));
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807D_0A10)),
        (world + 0x184) as u32,
    );
    abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x662, 1);
    crate::platform::in_frame(crate::platform::rel(0x807B_BD20u32), || spawn_world_appear_effect_807bbd20(screen));
}

/// Waits for the world-select fade to finish.
///
/// # Original
/// - Ghidra: `FUN_807bce70` at `0x807bce70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bce70_FUN_807bce70.c`
///
/// # Arguments
/// * `screen` - world-select screen object; the selected world object is the
///   pointer at `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Polls `0x80169020(world + 0x184)` and, when it reports completion, switches
/// the interface to descriptor `0x808343F8`.
///
/// # Safety
/// The world object at `+0x268` and its fade object must be live.
///
/// # Confidence
/// high - the guard, the poll and the descriptor are literal.
pub unsafe fn d_world_select_execute_state_world9_on_stage_anime_end_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    let world = select.unk_268() as usize;
    if abi_call1!(FANM_IS_STOP, world + 0x184) != 0 {
        vmethod1(screen + 0x20C, 0x18, crate::platform::rel(0x8083_43F8));
    }
}

/// Runs the `dWorldSelect_c` "Select" state body.
///
/// First record of the `{handler, 0, -1}` table at `0x80820F38` (reached from
/// `0x808341B8`, the `StateID_Select` slot). It picks the confirm cue `122` or
/// the reject cue `1631` from the pad word at `+0x1C` of the first pad record,
/// then either commits the highlighted slot (`+0x27C`) into `+0x298`/`+0x280`
/// or toggles the "hold" byte `+0x2B5` through `0x807BB8D0`. Every accepted
/// input sets the state-name pointer at `0x808340E8 + 0x110`.
///
/// # Original
/// - Ghidra: `FUN_807bc310` at `0x807BC310` (684 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bc310_FUN_807bc310.c`
///
/// # Arguments
/// * `this` - the world-select screen; class vtable `+0x60`, state object
///   `+0x20C`, slot `+0x27C`, pending `+0x280`, hold word `+0x284`,
///   confirmed `+0x298`, gates `+0x2B0`/`+0x2B5`/`+0x2B6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts cue `122` or `1631` through `0x8042A488`, writes four state words and
/// calls the `+0x18` slot of the state object at `+0x20C`.
///
/// # Safety
/// `this` must be a live world-select screen; the pad manager at `0x80429F50`
/// and the object at `0x8042A468` must be initialised.
///
/// # Confidence
/// high - both cue ids, all three BSS state-name offsets, the `0x1000`/`1`/`2`/
/// `8`/`4` pad bits and the hold-bit sign extraction are literal. `observed:`
/// the hold byte is `((x ^ 1) >> 1) - ((x ^ 1) & x) < 0`, i.e. `0` only for
/// `x` in `{0, 1}`.
pub unsafe fn d_world_select_execute_state_select(this: usize) {
    let select = DWorldSelect::at(this);
    /// BSS state-name block; `+0x110`/`+0x1D0`/`+0x210` are the three names.
    const STATE_NAMES: usize = 0x8083_40E8;

    let pads = platform::read_u32(0x8042_9F50) as usize;
    let slot = select.unk_27c() as u32;
    select.set_unk_2b6(0);

    // Expansion gate: the object's `+0x20` slot answers for `0x900`.
    let probe = platform::read_u32(0x8042_A468) as usize;
    if vmethod1(probe, 0x20, 0x900) != 0 {
        // Slot compare against the world-map's current selection.
        if slot & 0xFF != call0_ret(crate::platform::rel(0x8077_14F0)) & 0xFF {
            vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x210) as u32);
            abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 1631, 1);
            return;
        }
        abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 122, 1);
        vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x1D0) as u32);
        return;
    }
    if abi_call1!(D_GAME_COM_CHK_CANCEL_BUTTON, 0) != 0 {
        abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 122, 1);
        vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x1D0) as u32);
        return;
    }
    let pad_index = platform::read_u32(0x8042_A464) as usize;
    let record = WmWordCell::at(pads + Obj80429F50::OFFSET_UNK_4 + pad_index * 4).value() as usize;
    let pad_word = RecDWorldSelectExecuteStateSelectRecord::at(record).unk_1c();
    if pad_word & 0x1000 != 0 {
        abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 122, 1);
        vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x1D0) as u32);
        return;
    }

    let mut pending = slot;
    // Slot 8 is the "back" entry and only reacts to the confirm bit.
    if pending == 8 {
        if pad_word & 1 == 0 {
            return;
        }
        select.set_unk_280((select.unk_298()) as i32);
        select.set_unk_2b6(1);
        vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x110) as u32);
        return;
    }
    if pad_word & 2 != 0 && select.unk_2b0() != 0 {
        select.set_unk_298(pending);
        select.set_unk_280((8) as i32);
        select.set_unk_2b6(1);
        vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x110) as u32);
        return;
    }

    // Hold toggle (pad bit 3, mode 0) recomputes the pad word from memory.
    let pad_index = platform::read_u32(0x8042_A464) as usize;
    let record = WmWordCell::at(pads + Obj80429F50::OFFSET_UNK_4 + pad_index * 4).value() as usize;
    let pad_word = RecDWorldSelectExecuteStateSelectRecord::at(record).unk_1c();
    if pad_word & 8 != 0 {
        if abi_call3!(crate::platform::rel(0x807B_B8D0), this, pending, 0) != 0 {
            write_hold_bit(this);
            vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x110) as u32);
            return;
        }
        // observed: the fall-through reloads the slot before the next test.
        pending = select.unk_27c() as u32;
    }

    // Hold toggle, mode 1 (pad bit 2).
    let pad_index = platform::read_u32(0x8042_A464) as usize;
    let record = WmWordCell::at(pads + Obj80429F50::OFFSET_UNK_4 + pad_index * 4).value() as usize;
    if RecDWorldSelectExecuteStateSelectRecord::at(record).unk_1c() & 4 != 0
        && abi_call3!(crate::platform::rel(0x807B_B8D0), this, pending, 1) != 0
    {
        write_hold_bit(this);
        vmethod1(this + 0x20C, 0x18, (crate::platform::rel(STATE_NAMES) + 0x110) as u32);
    }
}

/// Ticks the current entry's `+0x2A0` timer and advances the four-slot frame index.
///
/// Subtracts `0.2` (`0x807D0A18`) from the current entry's `+0x2A0` float. While
/// the result is above `1.0` (`0x807D0A10`) it is stored back and the call ends.
/// Otherwise the timer is held at `1.0` and, when `+0x2B6` is set, the frame index
/// `+0x27C` is copied from `+0x280`, the holder at `+0x26C` gets `index + 1` at its
/// `+0x230`, and the object at `+0x20C` receives a virtual `+0x18` call with the
/// REL-BSS label `0x80834178`; when `+0x2B6` is clear the same virtual runs with
/// the label `0x80834238` and the timer is re-stored as `1.0`.
///
/// # Original
/// - Ghidra: `FUN_807bc660` at `0x807BC660` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bc660_FUN_807bc660.c`
///
/// # Arguments
/// * `this` - owner; frame index `+0x27C`, next index `+0x280`, entry array
///   `+0x248`, holder `+0x26C`, interface object `+0x20C`, flag `+0x2B6`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live and `+0x27C` a valid index into the four-entry array.
///
/// # Confidence
/// medium - the whole arithmetic and both branch nests are literal, but the two
/// labels at `0x80834178`/`0x80834238` are runtime-built REL BSS (they read as
/// empty at file level), so only their role as message arguments is provable.
/// `observed:` `lwzu r12,0x20C(r3)` makes the receiver `this + 0x20C`, not `this`.
pub unsafe fn d_world_select_execute_state_is_land_size_down(this: usize) {
    let select = DWorldSelect::at(this);
    let index = select.unk_27c() as u32;
    let entry_offset = (index.wrapping_mul(4) & 0xFFFF_FFFC) as usize;
    let entry = WmWordCell::at(this + DWorldSelect::OFFSET_UNK_248 + entry_offset).value() as usize;
    let value = RecDWorldSelectExecuteStateIsLandSizeDownEntry::at(entry).unk_2a0() - 0.2;
    // observed: `fcmpo` + `cror 2,0,2` + `bne` runs the block only when
    // `value <= 1.0`, so an unordered value takes the store path.
    if !(value <= 1.0) {
        RecDWorldSelectExecuteStateIsLandSizeDownEntry::at(entry).set_unk_2a0(value);
        return;
    }

    if select.unk_2b6() != 0 {
        RecDWorldSelectExecuteStateIsLandSizeDownEntry::at(entry).set_unk_2a0(1.0);
        let next = select.unk_280() as u32;
        select.set_unk_27c((next) as i32);
        let holder = select.unk_26c() as usize;
    let holder_obj = WorldSelectUnk26c::at(holder);
        holder_obj.set_unk_230(next.wrapping_add(1));
        let receiver = this + 0x20C;
        let vtable = platform::read_u32(receiver) as usize;
        let slot = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(slot, receiver, crate::platform::rel(0x8083_4178u32));
        return;
    }

    let receiver = this + 0x20C;
    let vtable = platform::read_u32(receiver) as usize;
    let slot = platform::read_u32(vtable + 0x18) as usize;
    abi_call2!(slot, receiver, crate::platform::rel(0x8083_4238u32));
    let index = select.unk_27c() as u32;
    let entry_offset = (index.wrapping_mul(4) & 0xFFFF_FFFC) as usize;
    let entry = WmWordCell::at(this + DWorldSelect::OFFSET_UNK_248 + entry_offset).value() as usize;
    RecDWorldSelectExecuteStateIsLandSizeDownEntry::at(entry).set_unk_2a0(1.0);
}

/// Runs one frame of `dWorldSelect_c::StateID_OnStageWait`.
///
/// Refreshes the ten course-unlock bytes of the current save image, marks the
/// selected pane visible, re-centres the pane row through the `0x807BB870`
/// spacing, writes each pane's state word `+0x284` (`0` selected, `2` locked,
/// `3` unlocked), copies the selected pane's `+0x294` float to every `+0x298`,
/// forces `+0x2A0 = 1.0` and dispatches the next state record `0x80834138`.
///
/// # Original
/// - Ghidra: `FUN_807bbe20` at `0x807BBE20` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bbe20_FUN_807bbe20.c`
///
/// # Arguments
/// * `screen` - the world-select screen; panes `+0x248`, pane count `+0x294`,
///   selection `+0x27C`, unlock bytes `+0x2A8`, mode byte `+0x2B7`, finish byte
///   `+0x2B0`, sub-objects `+0x268`/`+0x26C`/`+0x270`/`+0x274`, dDraw owner
///   `+0x74`, state interface `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes ten unlock bytes and every pane's state/position/scale words, updates
/// the pane spacing, plays the sound-state group and switches the state record.
///
/// # Safety
/// Every pane pointer must be a live pane actor (it must expose `+0x2C4`,
/// `+0x284`, `+0x294`, `+0x298`, `+0x2A0`), `0x8042A040` must hold the save
/// image and `0x8042A4A8` a live sound state object.
///
/// # Confidence
/// high - all 146 words decode, both tables and all four floats are read, and
/// the state identity is documented by `docs/SPEC_WAVE141_BASES.md`.
pub unsafe fn d_world_select_execute_state_on_stage_wait(screen: usize) {
    let select = DWorldSelect::at(screen);
    // 1. the ten course-unlock bytes of the current save image.
    let save = abi_call2!(D_SAVE_MNG_GET_SAVE_GAME, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    for i in 0..10usize {
        let unlock = abi_call3!(D_MJ2D_GAME_IS_WORLD_DATA_FLAG, save, i as u32, 1);
        WmByteCell::at(screen + DWorldSelect::OFFSET_UNK_2A8 + i).set_value((unlock & 0xFF != 0) as u8);
    }

    // 2. mark the `+0x270` object visible and set sound group state 3.
    let visible = select.unk_270() as usize;
    let visible_obj = WorldSelectUnk270::at(visible);
    visible_obj.set_unk_bb((visible_obj.unk_bb() & 0xFE) | 1);
    abi_call1!(0x8019_C9E0, platform::read_u32(0x8042_A4A8));

    // 3. pane row spacing; the clamped index is only used for the product.
    let spacing = call_f32_1(crate::platform::rel(0x807B_B870), screen as u32);
    let mut sel = (select.unk_27c() as u32) as i32;
    if sel > 7 {
        sel = 0;
    }
    set_world_pane_rotation_807bb9f0(spacing * sel as f32, screen);
    crate::platform::in_frame(crate::platform::rel(0x807B_BC30u32), || set_flag_on_world_islands_807bbc30(screen, 1));
    select.set_unk_298(0);

    // 4. the selected pane object.
    let pane0 = select.unk_268() as usize;
    let pane0_obj = WorldSelectUnk268::at(pane0);
    if select.unk_2b7() == 0 {
        pane0_obj.set_unk_275(select.unk_2b0());
        crate::platform::in_frame(crate::platform::rel(0x8076_6F20u32), || da_wm_island_calc_model(pane0));
    } else {
        let mode_obj = select.unk_274() as usize;
    let mode_obj_obj = WorldSelectUnk274::at(mode_obj);
        mode_obj_obj.set_unk_b8(0);
        pane0_obj.set_unk_26c(4);
        pane0_obj.set_unk_275(1);
        crate::platform::in_frame(crate::platform::rel(0x8076_6F20u32), || da_wm_island_calc_model(pane0));
        // 807BBF3C: the pane word is loaded again after the call.
        let pane0_obj = WorldSelectUnk268::at(select.unk_268() as usize);
        pane0_obj.set_unk_2a4((platform::read_f32(crate::platform::rel(0x807D_0A0C))).to_bits());
    }

    // 5. per-pane state. `raw_sel` is the unclamped selection; the reference
    // float comes from the clamped pane's `+0x294` and is taken before the loop.
    let raw_sel = select.unk_27c() as u32;
    let reference = WmWordCell::at(screen + DWorldSelect::OFFSET_UNK_248 + sel as usize * 4).value() as usize;
    let ref_pos = RecDWorldSelectExecuteStateOnStageWaitReference::at(reference).unk_294();
    let count = select.unk_294() + 1;
    for i in 0..count {
        let pane = WmWordCell::at(screen + DWorldSelect::OFFSET_UNK_248 + i as usize * 4).value() as usize;
        let state = if i as u32 == raw_sel {
            if select.unk_2b7() != 0 {
                3
            } else {
                0
            }
        } else {
            // `bit31((-b) | b)` is 1 exactly when the unlock byte is non-zero.
            2 + (WmByteCell::at(screen + DWorldSelect::OFFSET_UNK_2A8 + i as usize).value() != 0) as u32
        };
        RecDWorldSelectExecuteStateOnStageWaitPane::at(pane).set_unk_284(state);
        RecDWorldSelectExecuteStateOnStageWaitPane::at(pane).set_unk_298(ref_pos);
        RecDWorldSelectExecuteStateOnStageWaitPane::at(pane).set_unk_2a0(platform::read_f32(crate::platform::rel(0x807D_0A10)));
    }

    // 6. tail.
    let pane0_obj = WorldSelectUnk268::at(select.unk_268() as usize); // 807BC000, 807BC010
    if select.unk_2b7() != 0 {
        pane0_obj.set_unk_284(0);
    }
    pane0_obj.set_unk_2a0(platform::read_f32(crate::platform::rel(0x807D_0A10)));
    let count_obj = select.unk_26c() as usize;
    let count_obj_obj = WorldSelectUnk26c::at(count_obj);
    count_obj_obj.set_unk_230((raw_sel as i32 + 1) as u32);
    abi_call1!(LYT_BASE_ALL_ANIME_END_SETUP, select.layout().addr());
    vmethod1(screen + 0x20C, 0x18, crate::platform::rel(0x8083_4138));
}

/// Copies the `+0x274` pose into the renderer and applies the `+0x234`
/// vertical offset.
///
/// # Original
/// - Ghidra: `FUN_807bb710` at `0x807BB710` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb710_FUN_807bb710.c`
///
/// # Arguments
/// * `this` - owner of `+0x26C`, `+0x274`, `+0x278` and the `+0x2B7` flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two floats into the `+0x208` slot, one visibility byte into `+0x220`
/// and the shifted vertical position into `+0x224`.
///
/// # Safety
/// All four member objects must be live.
///
/// # Confidence
/// high - the `+0x84`/`+0x98` copies, the `+0xB8` visibility byte, the `+0x2B7`
/// override and the `+0x30 + +0x234` sum are literal.
pub unsafe fn copy_pose_and_apply_vertical_offset_807bb710(this: usize) {
    let select = DWorldSelect::at(this);
    let pose = select.unk_274() as usize;
    let pose_obj = WorldSelectUnk274::at(pose);
    let owner = select.unk_26c() as usize;
    let owner_obj = WorldSelectUnk26c::at(owner);
    let source = select.unk_278() as usize;
    let source_obj = WorldSelectUnk278::at(source);
    let mut visible = source_obj.unk_b8();
    let target = owner_obj.unk_208() as usize;
    let target_obj = WorldSelectUnk26cUnk208::at(target);
    target_obj.set_unk_44(pose_obj.unk_84());
    target_obj.set_unk_48(pose_obj.unk_98());
    if select.unk_2b7() != 0 {
        visible = 0;
    }
    let flag_holder = owner_obj.unk_220() as usize;
    let flag_holder_obj = WorldSelectUnk26cUnk220::at(flag_holder);
    flag_holder_obj.set_unk_b8(visible);
    let motion = owner_obj.unk_224() as usize;
    let motion_obj = WorldSelectUnk26cUnk224::at(motion);
    motion_obj.set_unk_30(pose_obj.unk_30() + owner_obj.unk_234());
}

/// Places every world pane from the shared `+0x274` pose matrix.
///
/// The export copies twelve words (`+0x84..+0xB0`) of the pose matrix but only
/// consumes `+0x90` and `+0xA0`, which it hands to `0x800B32E0` together with a
/// zero third component; the resulting three-word position is stored at
/// `pane + 0xAC..+0xB4`. Each of the `+0x294 + 1` panes also gets the constant
/// triad `(0.0, -73.0, 0.0)` at `+0x244..+0x24C` and a `+0x2C0` value of `16.0`
/// when the byte at `*(this + 0x268) + 0x275` is zero, `0.0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_807BBA40` at `0x807BBA40` (484 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bba40_FUN_807bba40.c`
///
/// # Arguments
/// * `this` - world-select screen; flag owner `+0x268`, pose matrix `+0x274`,
///   pane pointer array `+0x248`, pane count `+0x294`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position, the `0x2C0` value and the three rotation words of every
/// pane. Ghidra's `in_f25..in_f31` arguments are the saved `f25..f31` registers
/// (`stfd`/`psq_st` prologue), not inputs; the raw words read `r3` as `this`.
///
/// # Safety
/// `this + 0x248 .. +0x250 + 4 * (count + 1)` must hold live pane pointers,
/// `+0x268` and `+0x274` must be live objects, and `0x800B32E0` must be usable.
///
/// # Confidence
/// high - the `+0x90`/`+0xA0`/zero input vector, the `count + 1` bound, the
/// `0x00AC`/`0x00B0`/`0x00B4` stores, the `(0.0, -73.0, 0.0)` triad and the
/// `16.0`/`0.0` selection all come from the raw words; the input shape matches
/// [`spawn_column_effect`], which uses `0x800B32E0` the same way.
pub unsafe fn place_world_panes_from_pose_807bba40(this: usize) {
    let select = DWorldSelect::at(this);
    let pose = select.unk_274() as usize;
    let pose_obj = WorldSelectUnk274::at(pose);
    let flag = WorldSelectUnk268::at(select.unk_268() as usize).unk_275();
    let scale = if flag == 0 {
        platform::read_f32(crate::platform::rel(0x807D_0A08))
    } else {
        platform::read_f32(crate::platform::rel(0x807D_0A00))
    };

    // observed: only the two matrix words at `+0x90`/`+0xA0` survive the dead
    // twelve-word copy; the third component is the `0.0` constant.
    let input = crate::platform::GuestLocal::new( [
        pose_obj.unk_90(),
        pose_obj.unk_a0(),
        platform::read_f32(crate::platform::rel(0x807D_0A00)).to_bits(),
    ]);

    // observed: `+0x294 + 1` iterations; the raw compare also skips the loop
    // when that sum is not positive.
    let count = select.unk_294() + 1;
    let mut index = 0i32;
    while index < count {
        let pane = WmWordCell::at(this + DWorldSelect::OFFSET_UNK_248 + index as usize * 4).value() as usize;

        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(
            0x800B_32E0,
            position.as_mut_ptr() as u32,
            input.as_ptr() as u32
        );
        Rec807bba40Pane::at(pane).set_unk_ac(position[0]);
        Rec807bba40Pane::at(pane).set_unk_b0(position[1]);
        Rec807bba40Pane::at(pane).set_unk_b4(position[2]);
        Rec807bba40Pane::at(pane).set_unk_2c0(scale);
        Rec807bba40Pane::at(pane).set_unk_244(platform::read_f32(crate::platform::rel(0x807D_0A00)));
        Rec807bba40Pane::at(pane).set_unk_248(platform::read_f32(crate::platform::rel(0x807D_0A04)));
        Rec807bba40Pane::at(pane).set_unk_24c(platform::read_f32(crate::platform::rel(0x807D_0A00)));

        index += 1;
    }
}

/// Steps the world-select pane carousel and the pending-selection handover.
///
/// Every call first nudges the rotation of each world pane by the signed
/// halfword at `+0x2A6`, then every fifth call recomputes the pane index ring
/// through [`d_world_select_wrap_island`], publishes the angle through [`set_world_pane_rotation_807bb9f0`] and
/// decrements the hold counter at `+0x284`. When that counter reaches zero the
/// pending slot `+0x280` becomes the selection `+0x27C`; if the hold byte
/// `+0x2B5` is set the screen either hands back to [`count_down_back_navigation_delay_807bbca0`] (confirm
/// pad bit `0x8` for direction byte `0`, `0x4` otherwise) or re-arms the
/// `0x80834278` state descriptor with a four-frame delay.
///
/// # Original
/// - Ghidra: `FUN_807bc7e0` at `0x807BC7E0` (484 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bc7e0_FUN_807bc7e0.c`
///
/// # Arguments
/// * `this` - the world-select screen; pane pointers `+0x248`, pane count
///   `+0x294`, selection `+0x27C`, pending `+0x280`, hold counter `+0x284`,
///   wrap index `+0x288`, frame counter `+0x28C`, delay `+0x290`,
///   angle step `+0x2A4`, rotation delta `+0x2A6`, direction `+0x2B4`,
///   hold byte `+0x2B5`, state object `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the pane angle words, four state words, the hold byte and the pad
/// cue `1632`; may call [`count_down_back_navigation_delay_807bbca0`] or the `+0x18` slot of the state
/// object.
///
/// # Safety
/// `this` must be a live world-select screen, every pane pointer in the array
/// must be live, and the pad manager at `0x8042_9F50` must be initialised.
///
/// # Confidence
/// high - the cue id `1632` (`li r4,0x660`), the five-frame period, the `0x2A4`
/// step and `0x2A6` delta halfwords, the sign split, both `exths` truncations,
/// the `0x8`/`0x4` pad masks and the `0x80834278` descriptor are literal in
/// `0x807BC7E0..0x807BC9C0`. The `extsh`/`neg` order in the two arms
/// (`0x807BC89C` vs `0x807BC8C4`) is read from the words.
pub unsafe fn d_world_select_execute_state_island_move(this: usize) {
    let select = DWorldSelect::at(this);
    if select.unk_2b5() != 0 {
        abi_call3!(SND_AUDIO_MGR_HOLD_SYSTEM_SE, platform::read_u32(0x8042_A488), 1632, 1);
    }

    let count = select.unk_294();
    let mut index = 0;
    while index < count {
        let pane = WmWordCell::at(this + DWorldSelect::OFFSET_UNK_248 + index as usize * 4).value() as usize;
        let angle = RecDWorldSelectExecuteStateIslandMovePane::at(pane).unk_2c6() as i16;
        let delta = select.unk_2a6() as i16;
        RecDWorldSelectExecuteStateIslandMovePane::at(pane).set_unk_2c6(angle.wrapping_add(delta) as u16);
        index += 1;
    }

    let frame = select.unk_28c() + 1;
    select.set_unk_28c(frame);
    if frame < 5 {
        return;
    }

    select.set_unk_28c(0);
    select.set_unk_284(select.unk_284() - 1);

    let direction = select.unk_2a6() as i16;
    let mut wrap = select.unk_288();
    if direction < 0 {
        wrap += 1;
    } else {
        wrap -= 1;
    }
    select.set_unk_288(wrap);

    let wrapped = d_world_select_wrap_island(this, wrap);
    select.set_unk_288(wrapped);

    let step = (select.unk_2a4() as i16 as i32).wrapping_mul(wrapped);
    let angle = if direction < 0 {
        step as i16
    } else {
        step.wrapping_neg() as i16
    };
    set_world_pane_rotation_807bb9f0(angle as f32, this);

    if select.unk_284() != 0 {
        return;
    }

    select.set_unk_27c((select.unk_280() as u32) as i32);
    if select.unk_2b5() != 0 {
        select.set_unk_2b5(0);
        select.set_unk_290(0);
        let pads = platform::read_u32(0x8042_9F50) as usize;
        let slot = platform::read_u32(0x8042_A464) as usize;
        let record = WmWordCell::at(pads + Obj80429F50::OFFSET_UNK_4 + slot * 4).value() as usize;
        let pad_word = RecDWorldSelectExecuteStateIslandMoveRecord::at(record).unk_14();
        let confirmed = if select.unk_2b4() == 0 {
            pad_word & 8 != 0
        } else {
            pad_word & 4 != 0
        };
        if confirmed {
            crate::platform::in_frame(crate::platform::rel(0x807B_BCA0u32), || count_down_back_navigation_delay_807bbca0(this));
            return;
        }
    }
    select.set_unk_290(4);
    vmethod1(this + 0x20C, 0x18, crate::platform::rel(0x8083_4278));
}

/// Returns the horizontal spacing between the first two world panes.
///
/// # Original
/// - Ghidra: `FUN_807bb870` at `0x807B_B870` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bb870_FUN_807bb870.c`
///
/// # Arguments
/// * `screen` - world-select screen; pane pointers at `+0x248` and `+0x24C`.
///
/// # Returns
/// `(f32)(s16)pane0[+0x2C4] - (f32)(s16)pane1[+0x2C4]`, in `f1`.
///
/// # Side effects
/// None; leaf, no stores.
///
/// # Safety
/// Both pane pointers must be live and expose `+0x2C4`.
///
/// # Confidence
/// high - the two `lha` loads, the `xoris 0x8000`/`0x4330`/`fsubs` ladder and
/// the final `fsubs f1,f1,f0` are literal; the export types the result `double`
/// because the prototype is missing, but the arithmetic is single precision and
/// the caller (`d_world_select_execute_state_on_stage_wait`) consumes `f1`. Same decode as
/// `docs/SPEC_WAVE155_BASES.md` §4.
pub unsafe fn d_world_select_get_island_move_angle(screen: usize) -> f32 {
    let first = ptr_at(screen + 0x248);
    let second = ptr_at(screen + 0x24C);
    let a = RecDWorldSelectGetIslandMoveAngleFirst::at(first).unk_2c4() as i16;
    let b = RecDWorldSelectGetIslandMoveAngleSecond::at(second).unk_2c4() as i16;
    // observed: `xoris`/`0x4330` ladder is a plain signed int -> f32 conversion.
    a as f32 - b as f32
}

/// Steps the selected sub-object's `+0x2A0` timer by `0.2` and clamps it to
/// `1.6`, notifying the owner when the clamp fires.
///
/// # Original
/// - Ghidra: `FUN_807bc220` at `0x807BC220` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bc220_FUN_807bc220.c`
///
/// # Arguments
/// * `this` - object with a sub-object pointer array at `+0x248`, a selector
///   word at `+0x27C`, and a notification interface vtable at `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads `[0x807D0A14]` (`1.6`) and `[0x807D0A18]` (`0.2`), adds the step to
/// `sub[+0x2A0]`, and when the sum is `>= 1.6` invokes the `+0x20C` vtable slot
/// `+0x18` with `this + 0x20C` and the message block `0x808341B8`, then stores
/// exactly `1.6`. Otherwise the unclamped sum is stored.
///
/// # Safety
/// `this` must be live and `[this+0x27C]` must index inside the `+0x248`
/// pointer array; every pointer there must be valid and the `+0x20C` vtable's
/// `+0x18` slot must accept `(this + 0x20C, 0x808341B8)`.
///
/// # Confidence
/// high - both operands are `lfs`/`fadds` singles, the clamp branch is
/// `fcmpo f31,f2` folded by `cror` into `GT|EQ` and then `bne`-skipped, so the
/// call happens on `sum >= 1.6` and the stored value becomes the `fmr f31,f2`
/// copy; the selector is `lwz`/`rlwinm ...,2,0,29` and the vtable is loaded with
/// `lwzu r12,0x20C(r3)` so the receiver is the embedded interface, not `this`.
pub unsafe fn d_world_select_execute_state_select_expand(this: usize) {
    let select = DWorldSelect::at(this);
    let limit = platform::read_f32(crate::platform::rel(0x807D_0A14)); // 1.6
    let step = platform::read_f32(crate::platform::rel(0x807D_0A18)); // 0.2

    let index = (select.unk_27c() as u32) as usize;
    let sub = WmWordCell::at(this + DWorldSelect::OFFSET_UNK_248 + index * 4).value() as usize;
    let mut value = RecDWorldSelectExecuteStateSelectExpandSub::at(sub).unk_2a0() + step;
    if limit <= value {
        let vtable = select.unk_20c() as usize;
    let vtable_obj = WorldSelectUnk20c::at(vtable);
        abi_call2!(
            vtable_obj.unk_18() as usize,
            this + 0x20C,
            crate::platform::rel(0x8083_41B8u32)
        );
        value = limit;
    }
    RecDWorldSelectExecuteStateSelectExpandSub::at(sub).set_unk_2a0(value);
}

/// Steps the world-select cursor to the next unlocked pane.
///
/// Stores the direction byte at `+0x2B4`, wraps `index - 1` (or `index + 1`
/// when `direction != 0`) through `0x807BB840`, and keeps stepping while the
/// `+0x2A8` flag byte at the candidate pane is zero, counting the steps in
/// `+0x284`. If the walk lands back on the current selection (`+0x27C`) it
/// reports `0`; otherwise it records the target in `+0x280`, bumps `+0x284` by
/// one, truncates `0x807BB870()` into the signed halfword at `+0x2A4` (negated
/// when `direction == 0`) and stores `angle / 5` at `+0x2A6`.
///
/// # Original
/// - Ghidra: `FUN_807bb8d0` at `0x807BB8D0` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb8d0_FUN_807bb8d0.c`
/// - Raw words: `addi r0,r4,-1` / `addi r0,r4,1`; `bl 0x807BB840`;
///   `stw r0,0x284(r31)`; the `add r3,r31,r5` + `lbz r0,0x2A8(r3)` loop;
///   `lwz r0,0x27C(r31)`; `bl 0x807BB870` + `fctiwz` + `stfd`/`lwz r0,0xC(r1)`;
///   `sth r0,0x2A4(r31)`; `extsh`/`rlwinm`/`subf` negation; the
///   `lis 0x6666` / `addi 0x6667` / `mulhw` / `srawi 1` / `rlwinm 31` /
///   `add` signed-divide-by-5 sequence; `sth r0,0x2A6(r31)`.
///
/// # Arguments
/// * `this` - world-select screen object.
/// * `index` - current selection (the `+0x27C` value at the call site).
/// * `direction` - non-zero steps forward, zero steps backward; also stored at
///   `+0x2B4`.
///
/// # Returns
/// `1` when the cursor moved to a new pane, `0` when it landed on the current
/// selection.
///
/// # Side effects
/// Writes `+0x2B4`, `+0x284`, `+0x280`, `+0x2A4` and `+0x2A6`.
///
/// # Safety
/// `this` must be live and `0x807BB840`/`0x807BB870` must follow their
/// translated bodies.
///
/// # Confidence
/// high - every field, the `-1`/`+1` walk and the `+0x2A8` flag test are
/// literal. The `mulhw 0x66666667`/`srawi 1`/sign-add sequence is the canonical
/// signed divide-by-5, so `+0x2A6` is `(i16)(angle / 5)` with C truncation;
/// the source-order double round-trip of `0x807BB870` is kept as
/// `fctiwz -> i16 -> lha -> negate -> i16`.
pub unsafe fn d_world_select_check_island_move(this: usize, index: i32, direction: u32) -> u32 {
    let select = DWorldSelect::at(this);
    select.set_unk_2b4(direction as u8);

    let step = if direction != 0 {
        index.wrapping_add(1)
    } else {
        index.wrapping_sub(1)
    };
    let mut current = abi_call2!(crate::platform::rel(0x807B_B840), this, step) as i32;
    select.set_unk_284(0);

    while WmByteCell::at(this + DWorldSelect::OFFSET_UNK_2A8 + current as usize).value() == 0 {
        let next = if direction != 0 {
            current.wrapping_add(1)
        } else {
            current.wrapping_sub(1)
        };
        current = abi_call2!(crate::platform::rel(0x807B_B840), this, next) as i32;
        let steps = select.unk_284().wrapping_add(1);
        select.set_unk_284(steps);
    }

    if current == select.unk_27c() {
        return 0;
    }

    select.set_unk_280(current);
    let steps = select.unk_284().wrapping_add(1);
    select.set_unk_284(steps);

    let truncated = call_f32_1(crate::platform::rel(0x807B_B870), this as u32) as i32;
    select.set_unk_2a4(truncated as u16);
    if direction == 0 {
        let signed = select.unk_2a4() as i16 as i32;
        select.set_unk_2a4((-signed) as u16);
    }
    let angle = select.unk_2a4() as i16 as i32;
    select.set_unk_2a6((angle / 5) as u16);

    1
}

/// Opens the selected island pane and arms its travel timer.
///
/// For every slot `0..=+0x294`, the pane descriptor at `+0x248 + i*4` gets its
/// `+0x26C` state word set to `3` for the selected index `+0x27C` and `2` for
/// all others. The timer `+0x29C` is set to `60` and the selected pane's
/// `+0x2B0`/`+0x2A8` receive the travel speed and the speed divided by `25`:
/// `-150.0` for island `8`, `25.0` when the byte `[[+0x268] + 0x275]` is set,
/// otherwise `9.0`.
///
/// # Original
/// - Ghidra: `FUN_807bcc00` at `0x807B_CC00` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bcc00_FUN_807bcc00.c`
/// - Raw words: `lwz r9,0x27C(r3)`; the loop reloads `lwz r4,0x294(r3)` and
///   compares `r10 < r4+1`, indexing `lwz r4,0x248(r8)` with `addi r8,r8,4`;
///   `stw r6=3` / `stw r5=2` at `+0x26C`; `li r4,60` -> `+0x29C`; the constant
///   base is `0x807D0980`, so the three speeds are `+0xA4` (`0x807D0A24`),
///   `+0x9C` (`0x807D0A1C`) and `+0xA0` (`0x807D0A20`). The divisor is the
///   `xoris 0x8000`/`0x4330`/`fsubs` ladder with `li r0,25` and the double at
///   `0x807D09F8` (`2^52 + 2^31`), i.e. the signed-int-to-float conversion of
///   `25`.
///
/// # Arguments
/// * `this` - world-select object; slot count `+0x294`, selected index
///   `+0x27C`, pane array `+0x248`, owner `+0x268`, timer `+0x29C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one state word per slot, `+0x29C`, and two floats on the selected
/// pane.
///
/// # Safety
/// Every pane pointer in `+0x248` must be live.
///
/// # Confidence
/// high - the loop bounds, both state ids, the `60` timer, the three speed
/// constants (`-150.0`, `25.0`, `9.0`) and the `25` divisor are literal. The
/// z/`+0x2A8` value is the speed divided by `25.0`; Ghidra's
/// `4503601774854169.0 - dVar2` is the established int-to-float ladder (see
/// [`d_world_select_get_island_move_angle`]), not a real `2^52` subtraction.
pub unsafe fn d_world_select_initialize_state_decision_anime_end_wait(this: usize) {
    let select = DWorldSelect::at(this);
    let selected = select.unk_27c();
    let count = select.unk_294() + 1;
    for index in 0..count {
        let pane = WmWordCell::at(this + DWorldSelect::OFFSET_UNK_248 + index as usize * 4).value() as usize;
        RecDWorldSelectInitializeStateDecisionAnimeEndWaitPane::at(pane).set_unk_26c(if index == selected { 3 } else { 2 });
    }

    select.set_unk_29c(60);

    let speed = if selected == 8 {
        platform::read_f32(crate::platform::rel(0x807D_0A24)) // -150.0
    } else if WorldSelectUnk268::at(select.unk_268() as usize).unk_275() != 0 {
        platform::read_f32(crate::platform::rel(0x807D_0A1C)) // 25.0
    } else {
        platform::read_f32(crate::platform::rel(0x807D_0A20)) // 9.0
    };

    let pane = WmWordCell::at(this + DWorldSelect::OFFSET_UNK_248 + selected as usize * 4).value() as usize;
    RecDWorldSelectInitializeStateDecisionAnimeEndWaitPane::at(pane).set_unk_2b0(speed);
    RecDWorldSelectInitializeStateDecisionAnimeEndWaitPane::at(pane).set_unk_2a8(speed / 25.0);
}


/// Stops a sub-object and releases the element when it is non-empty.
///
/// # Original
/// - Ghidra: `FUN_807bdc70` at `0x807bdc70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bdc70_FUN_807bdc70.c`
///
/// # Arguments
/// * `object` - element to release; may be null.
/// * `count` - when positive the storage is freed as well.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and then `0x802B9280(object)` when
/// `count > 0`.
///
/// # Safety
/// `object` must be a live element of the family it belongs to, or null.
///
/// # Confidence
/// high - both calls, the guard and the return are literal; the C uses the
/// comma operator, which is written here as two statements.
pub unsafe fn stop_and_release_sub_object_807bdc70(object: usize, count: i32) -> usize {
    if object != 0 {
        abi_call2!(S_STATE_ID_DT, object, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Builds the thirteen `dWorldSelect_c` state objects and registers them.
///
/// The body has two phases. The first is a one-time `f32`/`u16` layout block at
/// `0x80820C20..0x80820C75` guarded by the flag byte at `0x80834428`. The second
/// runs the same two-call block thirteen times: the state constructor
/// `0x8015F7C0(obj, name)`, a nine-word payload copy from
/// `0x80820EB8 + 0x24*i`, and the list registration
/// `0x80600160(obj, dtor, obj - 0x10)`.
///
/// # Original
/// - Ghidra: `FUN_807bd110` at `0x807BD110` (2,908 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bd110_FUN_807bd110.c`
///
/// # Arguments
/// None. `r3` is never read: the prologue only calls `_savegpr_28_31` and then
/// loads `r28 = 0x808340E8`, so the routine is a parameterless global
/// constructor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 17 `f32` and 9 `u16` globals at `0x80820C20..0x80820C75`, the
/// one-time flag `0x80834428`, and 13 state objects of 0x40 bytes each at
/// `0x808340F8 + 0x40*i` (BSS). Each state object is registered into the list
/// header at `0x808340E8` through `0x80600160`.
///
/// # Safety
/// Must run once before any `dWorldSelect_c` state is looked up; the BSS list
/// header and the thirteen objects must be writable.
///
/// # Confidence
/// high - the two phases, all 17 floats, all 9 halfwords, the 13 names, the
/// nine-word payload rotation and both call shapes are literal in the export
/// and were re-read from `work/rels/elf/d_basesNP.elf`.
pub unsafe fn build_world_select_state_objects_807bd110() {
    if platform::read_u8(crate::platform::rel(0x8083_4428)) == 0 {
        // The three values built with the 2^52 magic number in the export are
        // plain `int` -> `float` conversions of 3500, 5300 and 5.
        platform::write_f32(crate::platform::rel(0x8082_0C20), 165.0);
        platform::write_f32(crate::platform::rel(0x8082_0C24), 5300.0);
        platform::write_f32(crate::platform::rel(0x8082_0C28), 100.0 * 1.2);
        platform::write_f32(crate::platform::rel(0x8082_0C2C), 100.0 * 0.9);
        platform::write_f32(crate::platform::rel(0x8082_0C30), 0.0);
        platform::write_f32(crate::platform::rel(0x8082_0C34), -73.0);
        platform::write_f32(crate::platform::rel(0x8082_0C38), 3500.0);
        platform::write_f32(crate::platform::rel(0x8082_0C3C), 190.0);
        platform::write_f32(crate::platform::rel(0x8082_0C40), 0.2);
        platform::write_f32(crate::platform::rel(0x8082_0C44), 1.6);
        platform::write_f32(crate::platform::rel(0x8082_0C48), 5.0);
        platform::write_f32(crate::platform::rel(0x8082_0C4C), 138.0);
        platform::write_f32(crate::platform::rel(0x8082_0C50), 25.0);
        platform::write_f32(crate::platform::rel(0x8082_0C54), 9.0);
        platform::write_f32(crate::platform::rel(0x8082_0C58), -150.0);
        platform::write_f32(crate::platform::rel(0x8082_0C5C), 0.0);
        platform::write_f32(crate::platform::rel(0x8082_0C60), 16.0);
        // observed: nine `u16` fields written with `sth`.
        platform::write_u16(crate::platform::rel(0x8082_0C64), 4);
        platform::write_u16(crate::platform::rel(0x8082_0C66), 60);
        platform::write_u16(crate::platform::rel(0x8082_0C68), 25);
        platform::write_u16(crate::platform::rel(0x8082_0C6A), 25);
        platform::write_u16(crate::platform::rel(0x8082_0C6C), 25);
        platform::write_u16(crate::platform::rel(0x8082_0C6E), 80);
        platform::write_u16(crate::platform::rel(0x8082_0C70), 3);
        platform::write_u16(crate::platform::rel(0x8082_0C72), 30);
        platform::write_u16(crate::platform::rel(0x8082_0C74), 180);
        platform::write_u8(crate::platform::rel(0x8083_4428), 1);
    }

    for index in 0..13usize {
        let object = crate::platform::rel(0x8083_40F8) + index * 0x40;
        abi_call2!(S_STATE_ID_CT, object, crate::platform::rel(WORLD_SELECT_STATE_NAMES[index]));
        // observed: the type descriptor `{ 0, 0, 0x807BDC70 }` at 0x808212B0.
        platform::write_u32(object, crate::platform::rel(0x8082_12B0));
        // observed: the source block is three `{ 0, -1, handler }` triples and
        // the compiler stores them into `+0x0C..+0x2C` in reverse triple order
        // (word 6 -> +0x0C, word 3 -> +0x18, word 0 -> +0x24).
        for triple in 0..3usize {
            let source = crate::platform::rel(0x8082_0EB8) + index * 0x24 + (2 - triple) * 0x0C;
            let destination = object + 0x0C + triple * 0x0C;
            platform::write_u32(destination, platform::read_u32(source));
            RecBuildWorldSelectStateObjectsDestination::at(destination).set_unk_4(RecBuildWorldSelectStateObjectsSource::at(source).unk_4());
            RecBuildWorldSelectStateObjectsDestination::at(destination).set_unk_8(RecBuildWorldSelectStateObjectsSource::at(source).unk_8());
        }
        abi_call3!(crate::platform::rel(0x8060_0160), object, crate::platform::rel(0x807B_DC70u32), object - 0x10);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807bd0b0` at `0x807BD0B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bd0b0_FUN_807bd0b0.c`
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
/// - Ghidra: `FUN_807bd0b0` at `0x807BD0B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bd0b0_FUN_807bd0b0.c`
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
pub unsafe fn call_interface_slot_18_807bd0b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807bd0e0` at `0x807BD0E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bd0e0_FUN_807bd0e0.c`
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
/// - Ghidra: `FUN_807bd0e0` at `0x807BD0E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bd0e0_FUN_807bd0e0.c`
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
pub unsafe fn call_interface_slot_c_807bd0e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
