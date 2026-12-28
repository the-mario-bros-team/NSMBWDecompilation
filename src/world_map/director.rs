//! `daWmDirector_c`: the map actor that runs scripted map events, such as the
//! cloud interaction, 27 functions.
//!
//! Start at [`build_director_members_8078db80`] (it builds the director's members). The fields are
//! typed by the [`DaWmDirector`] view of guest memory
//! (`layouts/worldmap/daWmDirector_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::CourseSelectManagerUnk534;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::{DBaseActor, DCourseSelectManager, DInfo, DWmDemoActor, DaWmDirector, Obj80429C30, Rec8078dac0Player, Rec8078dc70Course, Rec8078dc70Player, Rec8078e690Player, Rec8078edf0World, Rec8078eee0Arena, Rec8078eee0World, Rec8078f1f0Board, RetDsChrLibGetChildNode, WmDirectorUnk1c0, WmDirectorUnk1c4};
use super::engine::*;

/// `"cobKinoko1up"`
const STR_COBKINOKO1UP: usize = 0x8081_A824;
/// `"daWmDirector::m_allocator"`
const STR_DAWMDIRECTOR_M_ALLOCATOR: usize = 0x8081_A564;
/// `daWmDirector_c`'s vtable.
const VTABLE: u32 = 0x8081_A838;


/// Constructs the `0x8081A838` actor variant.
///
/// # Original
/// - Ghidra: `FUN_8078d8f0` at `0x8078D8F0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078d8f0_FUN_8078d8f0.c`
///
/// # Arguments
/// * `actor` - writable actor storage; vtable `+0x60`, model instance
///   `+0x188`, flag byte `+0x1D0`.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs `0x800F5FD0`, installs vtable `0x8081A838`, builds the model instance at
/// `+0x188` with `0x80069020` and clears `+0x1D0`.
///
/// # Safety
/// `actor` must provide the full object size and be aligned.
///
/// # Confidence
/// high - the vtable, offsets and call target are literal.
pub unsafe fn da_wm_director_ctor(actor: usize) -> usize {
    let director = DaWmDirector::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    platform::write_u32(actor + DaWmDirector::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, director.heap_allocator_addr());
    director.set_unk_1d0(0);
    actor
}


/// Latches the "effect running" pair on the object.
///
/// Writes byte 1 to `+0x1A8` and word 1 to `+0x1AC`.
///
/// # Original
/// - Ghidra: `FUN_8078e680` at `0x8078E680` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e680_FUN_8078e680.c`
///
/// # Arguments
/// * `this` - object receiving the latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two field writes.
///
/// # Safety
/// `this + 0x1A8` and `this + 0x1AC` must be writable.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn set_unk_1a8_and_1ac_8078e680(this: usize) {
    let director = DaWmDirector::at(this);
    director.set_unk_1a8(1);
    director.set_unk_1ac(1);
}

/// Clears the "effect running" pair on the object and on the active player.
///
/// Writes byte 0 to `+0x1A8` and byte 0 to `+0x394` of the player object
/// reached through the global at `0x80429F7C`.
///
/// # Original
/// - Ghidra: `FUN_8078e690` at `0x8078E690` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e690_FUN_8078e690.c`
///
/// # Arguments
/// * `this` - object whose latch is cleared.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two byte writes, the second into a player object.
///
/// # Safety
/// The global at `0x80429F7C` must hold a valid player pointer.
///
/// # Confidence
/// high - both stores and the global dereference are literal.
pub unsafe fn clear_capture_active_flags_8078e690(this: usize) {
    let director = DaWmDirector::at(this);
    director.set_unk_1a8(0);
    let player = platform::read_u32(0x8042_9F7C) as usize;
    Rec8078e690Player::at(player).set_unk_394(0);
}

/// Arms a ten-frame delay and clears the "busy" byte.
///
/// # Original
/// - Ghidra: `FUN_8078e6b0` at `0x8078E6B0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e6b0_FUN_8078e6b0.c`
///
/// # Arguments
/// * `this` - object receiving the timer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word 10 to `+0x1B4` and byte 0 to `+0x1B0`.
///
/// # Safety
/// `this` must point to the timer fields.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn set_unk_1b4_and_clear_unk_1b0_8078e6b0(this: usize) {
    let director = DaWmDirector::at(this);
    director.set_unk_1b4((10) as i32);
    director.set_unk_1b0(0);
}

/// Steps the object's first interaction state machine.
///
/// While the delay at `+0x1B4` is positive it counts down. Otherwise, in the
/// not-yet-started phase, `0x800B52F0` is polled: a zero result advances the
/// object through its virtual `+0x68`; a nonzero result raises the global
/// notice `0x8042A4A8`, latches the player byte `+0x541`, calls
/// [`set_unk_1a8_and_1ac_8078e680`] and marks the phase started. In the started phase the
/// object waits until the player byte clears, releases the notice, calls
/// [`clear_capture_active_flags_8078e690`] and then advances its own virtual.
///
/// # Original
/// - Ghidra: `FUN_8078e6d0` at `0x8078E6D0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e6d0_FUN_8078e6d0.c`
///
/// # Arguments
/// * `this` - state object (vtable at `+0x60`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Timer writes, global notice calls, player-byte write and one virtual call.
///
/// # Safety
/// `this` must be a live state object and the global player object must be
/// valid.
///
/// # Confidence
/// medium - the branch structure is literal; the notice helper `0x8019CA00`
/// and the poll `0x800B52F0` are unnamed and the latter is printed without
/// arguments.
pub unsafe fn step_first_interaction_state_8078e6d0(this: usize) {
    let director = DaWmDirector::at(this);
    if director.unk_1b4() < 1 {
        if director.unk_1b0() == 0 {
            // observed: Ghidra prints `func_0x800b52f0()` with no arguments.
            if call0_ret(0x800B_52F0) == 0 {
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            } else {
                abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 5);
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj = DCourseSelectManager::at(player);
                player_obj.set_unk_541(1);
                set_unk_1a8_and_1ac_8078e680(this);
                director.set_unk_1b0(1);
            }
        } else {
            let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let player_obj2 = DCourseSelectManager::at(player);
            if player_obj2.unk_541() == 0 {
                abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
                clear_capture_active_flags_8078e690(this);
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
    } else {
        director.set_unk_1b4(director.unk_1b4() - 1);
    }
}

/// Arms a ten-frame delay and clears the "busy" byte (second copy).
///
/// Byte-identical to [`set_unk_1b4_and_clear_unk_1b0_8078e6b0`].
///
/// # Original
/// - Ghidra: `FUN_8078e7c0` at `0x8078E7C0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e7c0_FUN_8078e7c0.c`
///
/// # Arguments
/// * `this` - object receiving the timer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word 10 to `+0x1B4` and byte 0 to `+0x1B0`.
///
/// # Safety
/// `this` must point to the timer fields.
///
/// # Confidence
/// high - the body is byte-identical to [`set_unk_1b4_and_clear_unk_1b0_8078e6b0`].
pub unsafe fn set_unk_1b4_and_clear_unk_1b0_8078e7c0(this: usize) {
    let director = DaWmDirector::at(this);
    director.set_unk_1b4((10) as i32);
    director.set_unk_1b0(0);
}

/// Steps the object's second interaction state machine.
///
/// Same timer/phase shape as [`step_first_interaction_state_8078e6d0`], but the gate polls the manager
/// at `0x8042A1AC` with `0x80101630` and a second predicate `0x807714F0`.
/// Success advances the object's virtual `+0x68`; failure latches the player
/// byte `+0x542`, calls [`set_unk_1a8_and_1ac_8078e680`] and marks the phase started.
///
/// # Original
/// - Ghidra: `FUN_8078e7e0` at `0x8078E7E0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e7e0_FUN_8078e7e0.c`
///
/// # Arguments
/// * `this` - state object (vtable at `+0x60`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Timer writes, player-byte write and one virtual call.
///
/// # Safety
/// `this` must be a live state object and the global manager must be valid.
///
/// # Confidence
/// medium - the condition is reproduced literally, but `0x807714F0` is
/// printed without arguments and its role is inferred.
pub unsafe fn step_second_interaction_state_8078e7e0(this: usize) {
    let director = DaWmDirector::at(this);
    let manager = platform::read_u32(0x8042_A1AC);
    if director.unk_1b4() < 1 {
        if director.unk_1b0() == 0 {
            let first = abi_call1!(0x8010_1630, manager);
            if (first == 0 || (call0_ret(crate::platform::rel(0x8077_14F0)) as u8) == 0)
                && abi_call1!(0x8010_1630, manager) != 0
            {
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            } else {
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj = DCourseSelectManager::at(player);
                player_obj.set_unk_542(1);
                set_unk_1a8_and_1ac_8078e680(this);
                director.set_unk_1b0(1);
            }
        } else {
            let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let player_obj2 = DCourseSelectManager::at(player);
            if player_obj2.unk_542() == 0 {
                clear_capture_active_flags_8078e690(this);
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
    } else {
        director.set_unk_1b4(director.unk_1b4() - 1);
    }
}

/// Maps a mode value to the `+0x1C8`/`+0x1CC`-style selector pair.
///
/// Mode `1` maps to `4`, mode `2` maps to `2`, and every other value maps to
/// `1`. The first argument is unused by the original body.
///
/// # Original
/// - Ghidra: `FUN_8078e8d0` at `0x8078E8D0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e8d0_FUN_8078e8d0.c`
///
/// # Arguments
/// * `_unused` - dropped by the original body.
/// * `mode` - selector value.
///
/// # Returns
/// `4`, `2` or `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - the two comparisons and three returns are literal.
pub unsafe fn map_mode_to_selector_8078e8d0(_unused: u32, mode: i32) -> u32 {
    if mode == 1 {
        return 4;
    }
    if mode != 2 {
        return 1;
    }
    2
}

/// Resets the pad/notice subsystems.
///
/// Releases the notice object at `0x8042A4A8` and, when `0x80101090` reports a
/// live consumer, calls `0x80101110` to flush it.
///
/// # Original
/// - Ghidra: `FUN_8078e910` at `0x8078E910` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e910_FUN_8078e910.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two global calls, the second conditional.
///
/// # Safety
/// The notice global must hold a valid object.
///
/// # Confidence
/// medium - both calls are literal; `0x80101090`/`0x80101110` are printed
/// without arguments and their roles are inferred from the call order.
pub unsafe fn reset_pad_notice_subsystems_8078e910() {
    abi_call1!(0x8019_BC20, platform::read_u32(0x8042_A4A8));
    if call0_ret(0x8010_1090) != 0 {
        platform::call0(0x8010_1110);
    }
}

/// Selects the object's initial mode from the global controller state.
///
/// Clears `+0x1C8` and defaults `+0x1CC` to `2`; the global bytes at
/// `0x8042A19C` and `0x8042A19D` then select `1` or `0` for `+0x1CC`. When
/// neither is set, `+0x1C8` becomes `6`.
///
/// # Original
/// - Ghidra: `FUN_8078e950` at `0x8078E950` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e950_FUN_8078e950.c`
///
/// # Arguments
/// * `this` - object receiving the mode words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three word writes.
///
/// # Safety
/// `this` must point to the two mode words.
///
/// # Confidence
/// high - every branch and store is literal.
pub unsafe fn select_initial_mode_8078e950(this: usize) {
    let director = DaWmDirector::at(this);
    director.set_unk_1c8(0);
    director.set_unk_1cc(2);
    if platform::read_u8(0x8042_A19C) != 0 {
        director.set_unk_1cc(1);
        return;
    }
    if platform::read_u8(0x8042_A19D) != 0 {
        director.set_unk_1cc(0);
        return;
    }
    director.set_unk_1c8(6);
}

/// Latches a computed test result into `+0x1D0` and arms the delay on success.
///
/// # Original
/// - Ghidra: `FUN_8078ecc0` at `0x8078ECC0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078ecc0_FUN_8078ecc0.c`
///
/// # Arguments
/// * `this` - object receiving the latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1D0`, and on a nonzero result writes `+0x1B4`/`+0x1B0`.
///
/// # Safety
/// `this` must be a live object of this family.
///
/// # Confidence
/// medium - the stores are literal; `0x8078EDF0` is printed without its
/// argument, which is re-supplied as `this` from the call site.
pub unsafe fn latch_test_result_8078ecc0(this: usize) {
    let director = DaWmDirector::at(this);
    // observed: Ghidra prints `FUN_8078edf0()` with no argument.
    let flag = abi_call1!(crate::platform::rel(0x8078_EDF0), this) as u8;
    director.set_unk_1d0(flag);
    if flag != 0 {
        director.set_unk_1b4((10) as i32);
        director.set_unk_1b0(0);
    }
}

/// Tests whether the `(2, 3)` game-state combination is active.
///
/// # Original
/// - Ghidra: `FUN_8078f1a0` at `0x8078F1A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078f1a0_FUN_8078f1a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `0x800FAD60(2, 3)` returns zero, otherwise `0`.
///
/// # Side effects
/// Calls one global query.
///
/// # Safety
/// `0x800FAD60` must be initialised.
///
/// # Confidence
/// high - the arguments, the `countLeadingZeros` and the `>> 5` are literal.
pub unsafe fn is_course_2_3_omote_not_clear_8078f1a0() -> u32 {
    let value = abi_call2!(D_WM_LIB_IS_COURSE_OMOTE_CLEAR, 2, 3);
    value.leading_zeros() >> 5
}

/// Arms a ten-frame delay and clears the "busy" byte (third copy).
///
/// Byte-identical to [`set_unk_1b4_and_clear_unk_1b0_8078e6b0`].
///
/// # Original
/// - Ghidra: `FUN_8078f1d0` at `0x8078F1D0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078f1d0_FUN_8078f1d0.c`
///
/// # Arguments
/// * `this` - object receiving the timer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word 10 to `+0x1B4` and byte 0 to `+0x1B0`.
///
/// # Safety
/// `this` must point to the timer fields.
///
/// # Confidence
/// high - the body is byte-identical to [`set_unk_1b4_and_clear_unk_1b0_8078e6b0`].
pub unsafe fn set_unk_1b4_and_clear_unk_1b0_8078f1d0(this: usize) {
    let director = DaWmDirector::at(this);
    director.set_unk_1b4((10) as i32);
    director.set_unk_1b0(0);
}

/// Issues the `0x17`/`0x18` notice and steps the third interaction state.
///
/// In the not-yet-started phase the function latches the player byte `+0x547`
/// and selects notice code `0x17` when the player flag at `+0x380` is set,
/// otherwise `0x18`; it then calls [`set_unk_1a8_and_1ac_8078e680`] and marks the phase
/// started. In the started phase it waits for the player byte to clear, calls
/// [`clear_capture_active_flags_8078e690`] and advances the object's virtual `+0x68`.
///
/// # Original
/// - Ghidra: `FUN_8078f1f0` at `0x8078F1F0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078f1f0_FUN_8078f1f0.c`
///
/// # Arguments
/// * `this` - state object (vtable at `+0x60`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Timer writes, player-byte/notice writes and one virtual call.
///
/// # Safety
/// `this` must be a live state object and the player object must be valid.
///
/// # Confidence
/// medium - the branches and both notice codes are literal; `0x8078E690`
/// is printed without its argument, which is re-supplied as `this`.
pub unsafe fn issue_notice_step_third_state_8078f1f0(this: usize) {
    let director = DaWmDirector::at(this);
    let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
    let select_mng = DCourseSelectManager::at(player);
    if director.unk_1b4() < 1 {
        if director.unk_1b0() == 0 {
            let board = platform::read_u32(0x8042_9F7C) as usize;
            select_mng.set_unk_547(1);
            if Rec8078f1f0Board::at(board).unk_380() == 0 {
                select_mng.set_unk_55c(0x18);
            } else {
                select_mng.set_unk_55c(0x17);
            }
            set_unk_1a8_and_1ac_8078e680(this);
            director.set_unk_1b0(1);
        } else if select_mng.unk_547() == 0 {
            // observed: Ghidra prints `FUN_8078e690()` without its argument.
            clear_capture_active_flags_8078e690(this);
            abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
        }
    } else {
        director.set_unk_1b4(director.unk_1b4() - 1);
    }
}

/// Loads the global at `0x8042A4A8` and tail-calls `0x8019BC30`.
///
/// # Original
/// - Ghidra: `FUN_8078e900` at `0x8078E900` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e900_FUN_8078e900.c`
///
/// # Arguments
/// None; the global is the argument.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `0x8042A4A8` must hold a valid object for `0x8019BC30`.
///
/// # Confidence
/// high - `lis`/`lwz` with the recomputed `-0x5B58` displacement and the
/// tail `b` are literal.
pub unsafe fn forward_to_8019bc30_8078e900() -> u32 {
    abi_call1!(0x8019_BC30, platform::read_u32(0x8042_A4A8))
}

/// Returns whether the current mode unlocks the 1-Up mushroom item check.
///
/// Reads the mode word `world[+0x54]` through `0x800F9840` twice; the two
/// `cntlzw`/`rlwinm` pairs are exact `== 4` and `== 9` tests. Mode `4` walks the
/// scene's item list and reports a hit when an entry's name (offset by the node's
/// own `+0x08` displacement word) compares equal to `cobKinoko1up` over 12 bytes.
/// Mode `9` reports a hit when `world[+0x5C]` is `3` or `6`.
///
/// # Original
/// - Ghidra: `FUN_8078eee0` at `0x8078EEE0` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078eee0_FUN_8078eee0.c`
///
/// # Arguments
/// None. The world object is `*(0x80429F7C)`.
///
/// # Returns
/// `1` when the item check passes, otherwise `0`.
///
/// # Side effects
/// Reads the scene item list through `0x801005C0`/`0x800DFD20`/`0x800DFDD0` and
/// builds a name string in a 20-byte stack buffer with `0x800F9370`. No writes to
/// game state.
///
/// # Safety
/// `0x80429F7C` must hold a live world object with the item lists initialised.
///
/// # Confidence
/// high - the `== 4` / `== 9` folds, the 20-byte name buffer, the 12-byte compare
/// length and the `3`/`6` state pair all decode literally. `0x800F9840` is called
/// twice on the same input exactly as shipped.
pub unsafe fn check_course_has_one_up_item_8078eee0() -> u32 {
    if call0_ret(0x800F_D2E0) != 0 {
        return 0;
    }

    let world = ptr_at(0x8042_9F7C);
    let key = Rec8078eee0World::at(world).unk_54();

    // observed: cntlzw(x - 4) >> 5 is 1 only when x == 4; likewise for 9.
    let is_four = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, key) == 4;
    let is_nine = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, key) == 9;
    if !is_four && !is_nine {
        return 0;
    }

    if is_four {
        let mut name = crate::platform::GuestLocal::new( [0u8; 20]);
        abi_call3!(
            D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO,
            platform::read_u8(0x8042_A24D) as u32,
            key,
            name.as_mut_ptr() as u32,
        );

        let arena = ptr_at(0x8042_A18C);
        let mut handle = crate::platform::GuestLocal::new( abi_call4!(
            0x8010_05C0,
            arena as u32,
            name.as_mut_ptr() as u32,
            Rec8078eee0Arena::at(arena).unk_338c(),
            0,
        ));
        if *handle == 0 {
            return 0;
        }

        let count = abi_call1!(DS_CHR_LIB_COUNT_CHILD_NUM, (handle.as_mut_ptr() as *mut u32) as u32) as i32;
        let mut i = 0i32;
        while i < count {
            let item = abi_call2!(
                DS_CHR_LIB_GET_CHILD_NODE,
                (handle.as_mut_ptr() as *mut u32) as u32,
                i as u32,
            ) as usize;
            let item_obj = RetDsChrLibGetChildNode::at(item);
            if item != 0 {
                let displacement = item_obj.unk_8();
                let entry = if displacement == 0 {
                    0
                } else {
                    (item as i32 + displacement) as u32 as usize
                };
                if abi_call3!(0x802E_1BD0, entry, crate::platform::rel(STR_COBKINOKO1UP), 0x0C) == 0 {
                    return 1;
                }
            }
            i += 1;
        }
    }

    if is_nine {
        let state = Rec8078eee0World::at(world).unk_5c();
        if state == 3 || state == 6 {
            return 1;
        }
    }

    0
}

/// Tests the two id words of the global manager against the fixed id pairs.
///
/// Reads `a = manager[+0x54]` and `b = manager[+0x50]`. The `(7, 0x17)` pair is
/// accepted when either `0x800FB040` or (`0x800FAE40` and the `+0x6D` byte is
/// clear) reports a hit. Every other pair first rejects when `0x800FC970(7)`
/// is non-zero, then accepts the `0x17`/`0x25` special cases when
/// `0x800FC0A0`/the `+0x60` mode word agree, then falls back to the same two
/// accessors as the first arm. All other combinations return `0`.
///
/// # Original
/// - Ghidra: `FUN_8078eb40` at `0x8078EB40` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078eb40_FUN_8078eb40.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the pair is accepted, `0` otherwise.
///
/// # Side effects
/// Reads the global manager pointer `0x8042_9F7C` and calls the two
/// `0x800FB040`/`0x800FAE40` accessors twice (the entry pair is discarded).
///
/// # Safety
/// `0x8042_9F7C` must hold a live manager object.
///
/// # Confidence
/// high - both id tests, the `0x17`/`0x25` cases, the `+0x60 == 2` guard and the
/// `+0x6D` byte test are literal branches in the raw words. The argument of
/// `0x800FC0A0` is the zero left in `r3` by the `0x800FC970(7)` probe, which is
/// forwarded explicitly.
pub unsafe fn test_course_id_pairs_8078eb40() -> u32 {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(manager);
    let a = info.unk_54();
    let b = info.unk_50();

    abi_call2!(D_WM_LIB_IS_COURSE_FIRST_CLEAR, b, a);
    abi_call2!(D_WM_LIB_IS_COURSE_CLEAR, b, a);

    if b == 7 && a == 0x17 {
        if abi_call2!(D_WM_LIB_IS_COURSE_FIRST_CLEAR, b, a) != 0 {
            return 1;
        }
        if abi_call2!(D_WM_LIB_IS_COURSE_CLEAR, b, a) != 0 && info.unk_6d() == 0 {
            return 1;
        }
    } else {
        if abi_call1!(D_WM_LIB_IS_FINAL_COURSE_FOR_WORLD_CLEARED, 7) != 0 {
            return 0;
        }
        // observed: `r3` is still the zero return of the `0x800FC970(7)` probe.
        if a == 0x17
            && abi_call1!(D_WM_LIB_HAS_KOOPA_SHIP_STOP, 0) != 0
            && info.unk_60() == 2
        {
            return 1;
        }
        if a == 0x25 && b == 7 && info.unk_60() == 2 {
            return 1;
        }
        if abi_call2!(D_WM_LIB_IS_COURSE_FIRST_CLEAR, b, a) != 0 {
            return 1;
        }
        if abi_call2!(D_WM_LIB_IS_COURSE_CLEAR, b, a) != 0 && info.unk_6d() == 0 {
            return 1;
        }
    }
    0
}

/// Steps the seven-state cloud interaction machine.
///
/// State `0` arms state `1`. State `1` plays sound `0x76`/`0x77` (selected by
/// `+0x1CC`), calls `0x8079BC10` with that selector and arms state `2`. State
/// `2` waits for `0x8079BD40` to answer nonzero, arms a `0x5A` frame delay and
/// moves to state `3`. State `3` counts the delay down and, at zero, calls
/// [`set_unk_1a8_and_1ac_8078e680`] and arms state `4`. State `4` raises the player latch
/// `+0x547` and writes the player cue `0xE`/`0x15`, then arms state `5`. State
/// `5` waits for the latch to clear, calls [`clear_capture_active_flags_8078e690`] and
/// [`reset_all_player_animations_8079bce0`], then arms state `6`. State `6` advances the object through
/// its virtual `+0x68`.
///
/// # Original
/// - Ghidra: `FUN_8078e9a0` at `0x8078_E9A0` (404 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078e9a0_FUN_8078e9a0.c`
///
/// # Arguments
/// * `this` - state object; phase `+0x1C8`, selector `+0x1CC`, delay `+0x1B4`,
///   position `+0xAC`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Phase/selector/delay writes, two sound calls, the player latch and cue, and
/// one virtual dispatch in the final state.
///
/// # Safety
/// `this` must be a live state object; the sound manager at `0x8042A27C` and the
/// player object at `0x80834470` must be valid.
///
/// # Confidence
/// high - every comparison, store and call target was checked against the raw
/// words `0x8078E9A0..0x8078EB30`; the two `+0x1CC` branches only differ in the
/// sound code (`0x76`/`0x77`) and the cue (`0xE`/`0x15`).
pub unsafe fn step_seven_phase_event_8078e9a0(this: usize) {
    let director = DaWmDirector::at(this);
    let body = DBaseActor::at(this);
    let phase = director.unk_1c8();
    if phase == 0 {
        director.set_unk_1c8(1);
    } else if phase == 1 {
        let selector = director.unk_1cc();
        if selector == 0 {
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x76,
                body.pos().addr,
                1
            );
        } else {
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x77,
                body.pos().addr,
                1
            );
        }
        // observed: 0x8079BC10 has no Rust body yet; its only argument is the
        // word at +0x1CC.
        let selector = director.unk_1cc(); // 8078EA40, read again after the sound call
        crate::platform::in_frame(crate::platform::rel(0x8079_BC10u32), || face_players_and_play_voice_8079bc10(selector));
        director.set_unk_1c8(2);
    } else if phase == 2 {
        if forward_to_8079b1c0_8079bd40() != 0 {
            director.set_unk_1b4((0x5A) as i32);
            director.set_unk_1c8(3);
        }
    } else if phase == 3 {
        if director.unk_1b4() < 1 {
            set_unk_1a8_and_1ac_8078e680(this);
            director.set_unk_1c8(4);
        } else {
            director.set_unk_1b4(director.unk_1b4() - 1);
        }
    } else if phase == 4 {
        let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
        let player_obj = DCourseSelectManager::at(player);
        player_obj.set_unk_547(1);
        if director.unk_1cc() == 0 {
            player_obj.set_unk_55c(0xE);
        } else {
            player_obj.set_unk_55c(0x15);
        }
        director.set_unk_1c8(5);
    } else if phase == 5 {
        let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
        let player_obj2 = DCourseSelectManager::at(player);
        if player_obj2.unk_547() == 0 {
            clear_capture_active_flags_8078e690(this);
            crate::platform::in_frame(crate::platform::rel(0x8079_BCE0u32), || reset_all_player_animations_8079bce0());
            director.set_unk_1c8(6);
        }
    } else if phase == 6 {
        abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
    }
}

/// Latches the one-shot game-mode flag into the actor and clears the global.
///
/// # Original
/// - Ghidra: `FUN_8078f060` at `0x8078F060` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078f060_FUN_8078f060.c`
///
/// # Arguments
/// * `this` - actor; latch byte `+0x1D0`, timer `+0x1B4`, state byte `+0x1B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the main.dol byte `0x8042A258`; when it is set and `0x800FD2E0`
/// returns zero, stores `1` at `+0x1D0`, sets `+0x1B4 = 60` and clears
/// `+0x1B0`; otherwise stores `0` at `+0x1D0`. Always clears `0x8042A258`.
///
/// # Safety
/// `this` must be writable and the main.dol BSS at `0x8042A258` mapped.
///
/// # Confidence
/// high - the branch, both constants and the global byte/clear are literal.
pub unsafe fn latch_game_mode_flag_8078f060(this: usize) {
    let director = DaWmDirector::at(this);
    let mut latch = 0u8;
    if platform::read_u8(0x8042_A258) != 0 && call0_ret(0x800F_D2E0) == 0 {
        latch = 1;
    }
    director.set_unk_1d0(latch);
    if latch != 0 {
        director.set_unk_1b4((0x3C) as i32);
        director.set_unk_1b0(0);
    }
    platform::write_u8(0x8042_A258, 0);
}

/// Starts the 30-frame timer or forwards to the class `+0x68` handler.
///
/// # Original
/// - Ghidra: `FUN_8078f2d0` at `0x8078F2D0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078f2d0_FUN_8078f2d0.c`
///
/// # Arguments
/// * `this` - actor; vtable `+0x60`, timer `+0x1B4`, state byte `+0x1B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If `0x800FC970(7) == 0` and `0x800FB040(0, 0x28) != 0`, arms the timer with
/// `0x1E` and clears `+0x1B0`; otherwise calls the virtual slot `+0x68` of the
/// `+0x60` vtable with `this`.
///
/// # Safety
/// `this` and its vtable must be live.
///
/// # Confidence
/// high - both gates, the `0x1E` constant and the virtual dispatch are literal.
pub unsafe fn start_timer_or_forward_handler_8078f2d0(this: usize) {
    let director = DaWmDirector::at(this);
    if abi_call1!(D_WM_LIB_IS_FINAL_COURSE_FOR_WORLD_CLEARED, 7) == 0 && abi_call2!(D_WM_LIB_IS_COURSE_FIRST_CLEAR, 0, 0x28) != 0 {
        director.set_unk_1b4((0x1E) as i32);
        director.set_unk_1b0(0);
    } else {
        actor_method0(this, 0x68);
    }
}

/// Releases the object's two effect handles, or copies one into the other.
///
/// When the "+0x1A8" flag is set, the handle object at `+0x1C0` is released
/// through its virtual `+0x14`. Then, if the player byte `+0x394` is clear, the
/// handle at `+0x1BC` is released when present; otherwise the word at
/// `+0x1C0 + 8` is copied into `+0x1C4 + 8` and the `+0x1C4` object is released
/// through the same slot.
///
/// # Original
/// - Ghidra: `FUN_8078dac0` at `0x8078DA_C0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078dac0_FUN_8078dac0.c`
///
/// # Arguments
/// * `this` - owner object: flag `+0x1A8`, handle words `+0x1BC`/`+0x1C0`/`+0x1C4`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Up to two virtual `+0x14` calls on the handle objects and one word copy.
///
/// # Safety
/// The handles must be null-or-live virtual objects; `0x80429F7C` must hold the
/// live player whose byte `+0x394` is tested.
///
/// # Confidence
/// high - every load, store and branch (including the `beq` at `0x8078DAFC`
/// that keeps the `+0x1BC` path on the "flag clear" side) is literal.
pub unsafe fn draw_director_capture_objects_8078dac0(this: usize) -> u32 {
    let director = DaWmDirector::at(this);
    if director.unk_1a8() != 0 {
        vmethod0(director.unk_1c0() as usize, 0x14);
    }

    let player = platform::read_u32(0x8042_9F7C) as usize;
    if Rec8078dac0Player::at(player).unk_394() == 0 {
        let stale = director.unk_1bc() as usize;
        if stale != 0 {
            vmethod0(stale, 0x14);
        }
    } else {
        // observed: the two handle words are dereferenced before the copy; the
        // word moved is the second of each 8-byte handle.
        let source = director.unk_1c0() as usize;
        let source_obj = WmDirectorUnk1c0::at(source);
        let target = director.unk_1c4() as usize;
        let target_obj = WmDirectorUnk1c4::at(target);
        target_obj.set_unk_8(source_obj.unk_8());
        vmethod0(target, 0x14);
    }

    1
}

/// Runs the second interaction phase machine of the object.
///
/// Returns `1` immediately while the "disabled" byte `+0x1D0` is clear. While
/// the delay `+0x1B4` is positive it counts down and the phase is not finished.
/// Once it reaches zero, the not-yet-started branch raises the global player's
/// `+0x547` byte, writes `0x11` to `+0x55C`, calls [`set_unk_1a8_and_1ac_8078e680`] and marks
/// `+0x1B0`; the started branch waits for the player byte to clear, then calls
/// [`clear_capture_active_flags_8078e690`] and reports completion.
///
/// # Original
/// - Ghidra: `FUN_8078f0e0` at `0x8078F0_E0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078f0e0_FUN_8078f0e0.c`
///
/// # Arguments
/// * `this` - state object: `+0x1B0` byte, `+0x1B4` word, `+0x1D0` byte.
///
/// # Returns
/// `1` when the phase is finished (or disabled), `0` while it is running.
///
/// # Side effects
/// Writes the player object at `0x80834470` (`+0x547`, `+0x55C`), the phase
/// byte/word of `this`, and calls the two latch helpers.
///
/// # Safety
/// `0x80834470` must hold the live player object.
///
/// # Confidence
/// high - the branch at `0x8078F114` is `bc 4,1` on the signed
/// `cmpwi r4,0` (`BI=1` is GT), so `count <= 0` takes the zero branch exactly
/// as Ghidra's `< 1` prints.
pub unsafe fn run_second_interaction_phase_8078f0e0(this: usize) -> u32 {
    let director = DaWmDirector::at(this);
    if director.unk_1d0() == 0 {
        return 1;
    }

    let mut finished = 0u32;
    let count = director.unk_1b4();
    if count > 0 {
        director.set_unk_1b4(count - 1);
    } else if director.unk_1b0() == 0 {
        let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
        let player_obj = DCourseSelectManager::at(player);
        player_obj.set_unk_547(1);
        player_obj.set_unk_55c(0x11);
        set_unk_1a8_and_1ac_8078e680(this);
        director.set_unk_1b0(1);
    } else {
        // observed: the global is reloaded here, not reused from the branch above.
        let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
        let player_obj2 = DCourseSelectManager::at(player);
        if player_obj2.unk_547() == 0 {
            clear_capture_active_flags_8078e690(this);
            finished = 1;
        }
    }

    finished
}

/// Builds the `daWmDirector` layout, resource and interface members.
///
/// Opens the layout range block at `+0x188` with the `daWmDirector::m_allocator`
/// name, creates the two `0x0C`-byte handles at `+0x1C0`/`+0x1C4`, allocates the
/// eight-byte object at `+0x1BC` with vtable `0x8031162C`, and runs its virtual
/// `+0x20` initialiser.
///
/// # Original
/// - Ghidra: `FUN_8078db80` at `0x8078db80` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078db80_FUN_8078db80.c`
///
/// # Arguments
/// * `this` - director object; members `+0x188`, `+0x1BC`, `+0x1C0`, `+0x1C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the `+0x188` range block, allocates three sub-objects, calls the
/// `+0x1BC` virtual `+0x20` with `(obj, this+0x188, -1, 0x80, -1)`, and closes
/// the range block.
///
/// # Safety
/// `this` must be a live, writable director; `0x8042AE10` must hold the
/// allocator argument and the object factory chain must be initialised.
///
/// # Confidence
/// high - all six `0x8016A960` arguments, both `0x0C` allocations, the
/// `0x8031162C` vtable store, the five-argument virtual call and the closing
/// `0x8016A9B0` are literal. `0x8016A960` is the same NW4R range-block opener
/// already used by [`init_rot_dokan_models_8072f370`] and [`build_ship_prop_actor_8076ecf0`]. The virtual call is kept
/// unconditional, as shipped.
pub unsafe fn build_director_members_8078db80(this: usize) {
    let director = DaWmDirector::at(this);
    // unknown: 0x8016A960 opens an NW4R layout range block; the string is
    // `daWmDirector::m_allocator` and 0x20 is the alignment.
    abi_call6!(
        M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT,
        director.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8042_AE10),
        crate::platform::rel(STR_DAWMDIRECTOR_M_ALLOCATOR),
        0x20,
        0,
    );

    let storage = abi_call1!(0x802B_9210, 0xC) as usize;
    let mut first = 0u32;
    if storage != 0 {
        first = abi_call1!(D_SIMPLE_CAPTURE_CT, storage as u32);
    }
    director.set_unk_1c0(first);
    abi_call4!(
        0x8001_4A30,
        first,
        director.heap_allocator_addr(),
        0xFFFF_FFFF,
        0x82,
    );

    let storage = abi_call1!(0x802B_9210, 0xC) as usize;
    let mut second = 0u32;
    if storage != 0 {
        second = abi_call1!(0x8001_4B30, storage as u32);
    }
    director.set_unk_1c4(second);
    abi_call2!(0x8001_4BE0, second, director.heap_allocator_addr());

    let object = abi_call1!(0x802B_9210, 8) as usize;
    if object != 0 {
        abi_call1!(SCN_LEAF_CT, object as u32);
        platform::write_u32(object, 0x8031_162C);
    }
    director.set_unk_1bc(object as u32);

    let vtable = platform::read_u32(object) as usize;
    let method = platform::read_u32(vtable + 0x20) as usize;
    abi_call5!(
        method,
        object as u32,
        director.heap_allocator_addr(),
        0xFFFF_FFFF,
        0x80,
        0xFFFF_FFFF,
    );

    abi_call1!(M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT, director.heap_allocator_addr());
}

/// Runs the director's `0x9C`-class phase machine with two finish codes.
///
/// Returns `1` while the disabled byte `+0x1D0` is clear. While `+0x1B4` is
/// positive it counts down and returns `0`. Once it reaches zero, the
/// not-yet-started branch raises the player latch, requests state `0x12` or
/// `0x1C` depending on [`check_course_has_one_up_item_8078eee0`], calls [`set_unk_1a8_and_1ac_8078e680`] and marks
/// `+0x1B0`; the started branch waits for the player latch to clear, calls
/// [`clear_capture_active_flags_8078e690`] and reports completion.
///
/// # Original
/// - Ghidra: `FUN_8078ed10` at `0x8078ED10` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078ed10_FUN_8078ed10.c`
///
/// # Arguments
/// * `this` - state object: byte `+0x1D0`, word `+0x1B4`, byte `+0x1B0`.
///
/// # Returns
/// `1` when finished (or disabled), `0` while the phase is running.
///
/// # Side effects
/// Writes the global player's `+0x547`/`+0x55C` and the object's `+0x1B0`/
/// `+0x1B4`, and calls the two latch helpers.
///
/// # Safety
/// `0x80834470` must hold the live player object.
///
/// # Confidence
/// high - the branch senses, the `0x12`/`0x1C` pair and the call order
/// (`0x8078EEE0` runs before the latch write) are literal. This is the same
/// shape as [`run_second_interaction_phase_8078f0e0`] with codes `0x12`/`0x1C` instead of `0x11`.
pub unsafe fn run_0x9c_phase_machine_8078ed10(this: usize) -> u32 {
    let director = DaWmDirector::at(this);
    if director.unk_1d0() == 0 {
        return 1;
    }

    let count = director.unk_1b4();
    if count > 0 {
        director.set_unk_1b4(count - 1);
        return 0;
    }

    if director.unk_1b0() == 0 {
        let code = if crate::platform::in_frame(crate::platform::rel(0x8078_EEE0u32), || check_course_has_one_up_item_8078eee0()) == 0 { 0x12 } else { 0x1C };
        let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
        let player_obj = DCourseSelectManager::at(player);
        player_obj.set_unk_547(1);
        player_obj.set_unk_55c(code);
        set_unk_1a8_and_1ac_8078e680(this);
        director.set_unk_1b0(1);
        return 0;
    }

    let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
    let player_obj2 = DCourseSelectManager::at(player);
    if player_obj2.unk_547() == 0 {
        clear_capture_active_flags_8078e690(this);
        return 1;
    }

    0
}

/// Tests whether the current world state should start the director phase.
///
/// Returns `0` unless `0x800FD2E0` is clear and the world key is `4` or `9`.
/// In that case a non-positive `0x800FBF30` result reports `1` immediately;
/// otherwise the per-mode latch `0x8042A25A` (key `4`) or `0x8042A25C`
/// (key `9`) is raised exactly once and reports `1`.
///
/// # Original
/// - Ghidra: `FUN_8078edf0` at `0x8078EDF0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078edf0_FUN_8078edf0.c`
///
/// # Arguments
/// * `this` - forwarded in `r3` to the two no-argument probes, matching the
///   `0x8078ECC0` caller which leaves `r3` as the actor.
///
/// # Returns
/// `1` when the phase should begin, otherwise `0`.
///
/// # Side effects
/// May set one of the two `0x8042A25A`/`0x8042A25C` latch bytes to `1`.
///
/// # Safety
/// `0x80429F7C` must hold a live world object with the key at `+0x54`.
///
/// # Confidence
/// high - the key `4`/`9` folds, the `0x800FBF30 < 1` shortcut and the two
/// separate one-shot latches are literal; `0x800F9840` is called twice on the
/// same key exactly as shipped.
pub unsafe fn test_director_phase_start_8078edf0(this: usize) -> u32 {
    // observed: both probes are declared no-argument in the export; the caller
    // leaves `this` in `r3`, which is why the parameter exists here.
    let _ = this;
    if call0_ret(0x800F_D2E0) != 0 {
        return 0;
    }

    let world = ptr_at(0x8042_9F7C);
    let key = Rec8078edf0World::at(world).unk_54();
    let is_four = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, key) == 4;
    let is_nine = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, key) == 9;
    if !is_four && !is_nine {
        return 0;
    }

    if (call0_ret(0x800F_BF30) as i32) < 1 {
        return 1;
    }

    if crate::platform::in_frame(crate::platform::rel(0x8078_EEE0u32), || check_course_has_one_up_item_8078eee0()) == 0 {
        if platform::read_u8(0x8042_A25A) == 0 {
            platform::write_u8(0x8042_A25A, 1);
            return 1;
        }
    } else if platform::read_u8(0x8042_A25C) == 0 {
        platform::write_u8(0x8042_A25C, 1);
        return 1;
    }

    0
}

/// Runs the director's `0xA8` phase, gated by the actor's virtual `+0x64`.
///
/// Returns immediately unless the virtual reports zero. While `+0x1B4` is
/// positive it counts down. Once it reaches zero, the not-yet-started branch
/// raises the player latch, requests state `0x1B`, calls [`set_unk_1a8_and_1ac_8078e680`] and
/// marks `+0x1B0`; the started branch waits for the latch to clear, calls
/// [`clear_capture_active_flags_8078e690`] and then advances the actor's virtual `+0x68`.
///
/// # Original
/// - Ghidra: `FUN_8078f350` at `0x8078F350` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078f350_FUN_8078f350.c`
///
/// # Arguments
/// * `this` - actor; vtable at `+0x60`, timer `+0x1B4`, byte `+0x1B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player latch words and the object's timing fields, and invokes
/// the virtuals `+0x64`/`+0x68`.
///
/// # Safety
/// `+0x60` must hold a valid vtable and `0x80834470` a live player.
///
/// # Confidence
/// high - both virtual slots (`+0x64` = 100, `+0x68`), the signed countdown and
/// the `0x1B` code are literal; Ghidra's `iVar1` reuse of the player pointer is
/// reproduced by the two separate reloads the raw words perform.
pub unsafe fn run_0xa8_phase_8078f350(this: usize) {
    let director = DaWmDirector::at(this);
    if actor_method0(this, 0x64) != 0 {
        return;
    }

    let count = director.unk_1b4();
    if count > 0 {
        director.set_unk_1b4(count - 1);
        return;
    }

    if director.unk_1b0() == 0 {
        let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
        let player_obj = DCourseSelectManager::at(player);
        player_obj.set_unk_547(1);
        player_obj.set_unk_55c(0x1B);
        set_unk_1a8_and_1ac_8078e680(this);
        director.set_unk_1b0(1);
        return;
    }

    let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
    let player_obj2 = DCourseSelectManager::at(player);
    if player_obj2.unk_547() == 0 {
        clear_capture_active_flags_8078e690(this);
        actor_method0(this, 0x68);
    }
}

/// Runs one action command on the state object, twice.
///
/// The body is a pair of dispatchers over the command word `id`:
///
/// * the first pass only runs when the `gate` argument is nonzero and
///   `id <= 0xA8` (jump table `0x8081A580`, entries numbered `0..0xA8`);
/// * the second pass always runs, re-dispatching on the same `id` through a
///   compare tree (`0x8078E20C`), and its default arm raises `this+0x139`.
///
/// `id == -1` returns immediately and skips both passes. Each first-pass arm
/// is a one-shot side effect (scene request `60`, timer arming, model/HUD
/// updates, player-byte latches, virtual `+0x68`, ...) that then falls into the
/// second pass, so a single call can both start and step one command.
///
/// # Original
/// - Ghidra: `FUN_8078dc70` at `0x8078_DC70` (2576 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078dc70_FUN_8078dc70.c`
///
/// # Arguments
/// * `this` - state object (actor vtable at `+0x60`, timers `+0x1A4`/`+0x1B8`,
///   done byte `+0x139`, payload at `+0xAC`).
/// * `id` - command word (`-1` disables, `0..=0xA8` selects a jump-table arm).
/// * `gate` - when `0`, the first pass is skipped and only the second runs.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the object, the player record `0x80834470`, the course record
/// `0x80429F7C`, the HUD/transition record `0x80429C30`, the globals
/// `0x8042A19E`/`0x8042A1xx`/`0x8081A554`/`0x8042873C`, and calls the virtual
/// slots `+0x64`/`+0x68` of `this+0x60` plus the `0x8078E6xx..0x8078F3xx`
/// helpers.
///
/// # Safety
/// `this` must be a live state object while any arm runs; the global records
/// named above must be live whenever their arm is reached.
///
/// # Confidence
/// high - the entry register map (`r3 = this`, `r4 = id`, `r5 = gate`) is read
/// off the prologue (`mr r30,r3` / `mr r31,r4` / `cmpi r5,0`), the jump table at
/// `0x8081A580` was dumped word by word (`0..0xA8`, everything else to
/// `0x8078E20C`) and the second pass is the literal compare tree at
/// `0x8078E20C..0x8078E300`. All absolute globals were recomputed from their
/// `lis`/negative displacements (`0x80429F7C` `-0x6084`, `0x80429C30` `-0x63D0`,
/// `0x8042A040` `-0x5FC0`, `0x8042A1AC` `-0x5E54`, `0x8042A1A0` `-0x5E60`,
/// `0x8042A24D` `-0x5DB3`, `0x8042A250` `-0x5DB0`, `0x8042A27C` `-0x5D84`,
/// `0x80834470` `+0x4470`, `0x8081A554` `-0x5AAC`). The `sth`/`stb` at
/// `0x8078E05C`/`0x8078E4CC` are the halfword `0x8042A19E` writes that Ghidra
/// prints as overlapping `_DAT_` symbols. Two callees (`0x8078E900`,
/// `0x8078E910`) ignore the `r3`/`r4` pair the caller computes; their Rust
/// bodies are argument-free, so only the argument call `0x80101630` is kept
/// for its own effect.
pub unsafe fn run_action_command_8078dc70(this: usize, id: i32, gate: u32) {
    let director = DaWmDirector::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    if id == -1 {
        return;
    }
    let scheduler = platform::read_u32(0x8042_A1AC);

    if gate != 0 && (id as u32) <= 0xA8 {
        match id {
            0x00 | 0x79 => {
                let value = abi_call1!(0x8010_1630, scheduler);
                director.set_unk_1a4((value) as i32);
            }
            0x08 => {
                platform::write_u8(0x8042_873C, 0);
                let value = abi_call1!(0x8010_1630, scheduler);
                abi_call1!(D_FADER_SET_FADER, value);
                abi_call1!(D_FADER_START_FADE_IN, 0x3C);
                let mut published = crate::platform::GuestLocal::new( [0f32; 2]);
                abi_call2!(
                    0x8010_0D90,
                    published.as_mut_ptr() as u32,
                    platform::read_u32(0x8042_A1A0)
                );
                let transition = platform::read_u32(0x8042_9C30) as usize;
                let transition_obj = Obj80429C30::at(transition);
                transition_obj.set_unk_1b4(published[0]);
                transition_obj.set_unk_1b8(published[1]);
                transition_obj.set_unk_1c2(1);
            }
            0x09 | 0x75 => {
                platform::write_u8(0x8042_873C, 0);
                let value = abi_call1!(0x8010_1630, scheduler);
                // observed: `or r4,r3` / `or r3,r30` then `bl 0x8078E8D0`;
                // the result stays in `r3` for the following `0x800B0DB0`.
                let mode = map_mode_to_selector_8078e8d0(this as u32, value as i32);
                abi_call1!(D_FADER_SET_FADER, mode);
                abi_call1!(D_FADER_START_FADE_OUT, 0x3C);
            }
            0x4F => {
                if abi_call1!(D_WM_LIB_IS_FINAL_COURSE_FOR_WORLD_CLEARED, 7) == 0 {
                    set_unk_1b4_and_clear_unk_1b0_8078e7c0(this);
                } else {
                    abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
                }
            }
            0x50 => {
                set_unk_1b4_and_clear_unk_1b0_8078e6b0(this);
            }
            0x52 => {
                if call0_ret(0x800F_C810) == 0 && call0_ret(0x800F_C830) == 0 {
                    let value = abi_call1!(0x8010_1630, scheduler);
                    director.set_unk_1a4((value) as i32);
                } else {
                    director.set_unk_1a4((0) as i32);
                }
            }
            0x53 => {
                let course = platform::read_u32(0x8042_9F7C) as usize;
                let course_obj = DInfo::at(course);
                let kind = (course_obj.unk_54() as i32);
                if kind == 0x15 || kind == 0x17 || kind == 0x25 {
                    if crate::platform::in_frame(crate::platform::rel(0x8078_EB40u32), || test_course_id_pairs_8078eb40()) == 0 {
                        abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
                    } else {
                        set_unk_1b4_and_clear_unk_1b0_8078e7c0(this);
                    }
                } else {
                    abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
                }
            }
            0x54 => {
                let handle = abi_call2!(
                    D_SAVE_MNG_GET_SAVE_GAME,
                    platform::read_u32(0x8042_A040),
                    0xFFFF_FFFF
                );
                abi_call3!(
                    0x800C_E360,
                    handle,
                    platform::read_u8(0x8042_A24D),
                    1
                );
            }
            0x6D => {
                set_53d_clear_540_807c3b40(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize);
            }
            0x6F => {
                if platform::read_u8(0x8042_A19C) == 0
                    && platform::read_u8(0x8042_A19D) == 0
                {
                    let handle = abi_call2!(
                        D_SAVE_MNG_GET_SAVE_GAME,
                        platform::read_u32(0x8042_A040),
                        0xFFFF_FFFF
                    );
                    director.set_unk_1b4((0) as i32);
                    let limit = platform::read_u32(0x8042_A250) as i32;
                    let index = platform::read_u8(0x8042_A24D);
                    let count = abi_call2!(D_MJ2D_GAME_GET_TOTAL_WORLD_COLLECT_COIN, handle, index) as i32;
                    if limit < count {
                        let capacity = abi_call1!(D_WM_LIB_GET_MAX_COLLECTION_COIN_NUM, index) as i32;
                        let again = abi_call2!(D_MJ2D_GAME_GET_TOTAL_WORLD_COLLECT_COIN, handle, index) as i32;
                        if again < capacity {
                            crate::platform::in_frame(crate::platform::rel(0x807B_AF10u32), || d_sc_w_map_set_prev_collection_coin_num());
                        } else {
                            let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                            let player_obj = DCourseSelectManager::at(player);
                            if index == 8 {
                                player_obj.set_unk_547(1);
                                player_obj.set_unk_55c(0x0E);
                            } else if abi_call1!(D_WM_LIB_IS_FINAL_COURSE_FOR_WORLD_CLEARED, 7) == 0 {
                                player_obj.set_unk_547(1);
                                player_obj.set_unk_55c(7);
                            } else {
                                player_obj.set_unk_547(1);
                                player_obj.set_unk_55c(8);
                            }
                            abi_call4!(
                                D_WM_SE_MANAGER_PLAY_SOUND,
                                platform::read_u32(0x8042_A27C),
                                0x75,
                                body.pos().addr,
                                1
                            );
                            set_unk_1a8_and_1ac_8078e680(this);
                        }
                    }
                }
            }
            0x74 => {
                platform::write_u8(0x8042_873C, 0);
                let value = abi_call1!(0x8010_1630, scheduler);
                abi_call1!(D_FADER_SET_FADER, value);
                abi_call1!(D_FADER_START_FADE_IN, 0x3C);
                let transition = platform::read_u32(0x8042_9C30) as usize;
                let transition_obj2 = Obj80429C30::at(transition);
                let zero = platform::read_f32(crate::platform::rel(0x807C_FD78)); // 0.0
                transition_obj2.set_unk_1b4(zero);
                transition_obj2.set_unk_1b8(zero);
                transition_obj2.set_unk_1c2(1);
            }
            0x7C => {
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj2 = DCourseSelectManager::at(player);
                set_unk_1a8_and_1ac_8078e680(this);
                player_obj2.set_unk_53e(1);
                if player_obj2.unk_546() != 0
                    || CourseSelectManagerUnk534::at(player_obj2.unk_534() as usize).unk_255() != 0
                {
                    player_obj2.set_unk_545(1);
                }
            }
            0x80 => {
                platform::write_u8(crate::platform::rel(0x8081_A554), 0);
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj3 = DCourseSelectManager::at(player);
                Rec8078dc70Player::at(player).set_unk_50a(1);
            }
            0x81 => {
                platform::write_u8(crate::platform::rel(0x8081_A554), 1);
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj4 = DCourseSelectManager::at(player);
                Rec8078dc70Player::at(player).set_unk_50a(0);
                open_guide_state_with_clock_807c39d0(player);
            }
            0x84 => {
                platform::write_u16(0x8042_A19E, 1);
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj5 = DCourseSelectManager::at(player);
                set_unk_1a8_and_1ac_8078e680(this);
                player_obj5.set_unk_548(1);
                if player_obj5.unk_546() != 0
                    || CourseSelectManagerUnk534::at(player_obj5.unk_534() as usize).unk_255() != 0
                {
                    player_obj5.set_unk_545(1);
                }
            }
            0x85 => {
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj6 = DCourseSelectManager::at(player);
                set_unk_1a8_and_1ac_8078e680(this);
                player_obj6.set_unk_53f(1);
                if player_obj6.unk_546() != 0
                    || CourseSelectManagerUnk534::at(player_obj6.unk_534() as usize).unk_255() != 0
                {
                    player_obj6.set_unk_545(1);
                }
            }
            0x86 => {
                crate::platform::in_frame(crate::platform::rel(0x8076_B0A0u32), || da_wm_kino_balloon_undef_808_d8720());
            }
            0x8C => {
                let _ = abi_call1!(0x8010_1630, scheduler);
                forward_to_8019bc30_8078e900();
            }
            0x8D => {
                if call0_ret(0x800B_52F0) == 0 {
                    let _ = abi_call1!(0x8010_1630, scheduler);
                    crate::platform::in_frame(crate::platform::rel(0x8078_E910u32), || reset_pad_notice_subsystems_8078e910());
                }
            }
            0x96 => {
                select_initial_mode_8078e950(this);
            }
            0x99 => {
                if call0_ret(0x800F_CB50) != 0 {
                    let value = abi_call1!(0x8010_1630, scheduler);
                    director.set_unk_1a4((value) as i32);
                } else {
                    director.set_unk_1a4((0) as i32);
                }
            }
            0x9C => {
                crate::platform::in_frame(crate::platform::rel(0x8078_ECC0u32), || latch_test_result_8078ecc0(this));
            }
            0x9D => {
                crate::platform::in_frame(crate::platform::rel(0x8078_F060u32), || latch_game_mode_flag_8078f060(this));
            }
            0xA1 => {
                let course = platform::read_u32(0x8042_9F7C) as usize;
                let course_obj2 = DInfo::at(course);
                let index = platform::read_u8(0x8042_A24D) as usize;
                WmWordCell::at(course + DInfo::OFFSET_UNK_70 + index * 4).set_value(0xFFFF_FFFF);
            }
            0xA5 => {
                director.set_unk_1b8((0x1E) as i32);
            }
            0xA6 => {
                director.set_unk_1a4((0) as i32);
                if call0_ret(0x800B_52F0) != 0 {
                    let value = abi_call1!(0x8010_1630, scheduler);
                    director.set_unk_1a4((value) as i32);
                }
            }
            0xA7 => {
                director.set_unk_1b8((0) as i32);
                if crate::platform::in_frame(crate::platform::rel(0x8078_F1A0u32), || is_course_2_3_omote_not_clear_8078f1a0()) == 0 {
                    abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
                } else {
                    let course = platform::read_u32(0x8042_9F7C) as usize;
                    let course_obj3 = DInfo::at(course);
                    if Rec8078dc70Course::at(course).unk_380() == 0 {
                        director.set_unk_1b8((1) as i32);
                    } else {
                        director.set_unk_1b8((0x3C) as i32);
                    }
                }
            }
            0xA8 => {
                crate::platform::in_frame(crate::platform::rel(0x8078_F2D0u32), || start_timer_or_forward_handler_8078f2d0(this));
            }
            _ => {}
        }
    }

    // Second pass: the compare tree at `0x8078E20C`, which covers exactly the
    // ids listed below and raises `+0x139` for everything else.
    match id {
        0x00 | 0x52 | 0x79 | 0x99 | 0xA6 => {
            let timer = director.unk_1a4();
            if timer > 0 {
                director.set_unk_1a4(timer - 1);
            } else {
                demo.set_unk_139(1);
            }
        }
        0x08 | 0x74 => {
            let value = vmethod0(platform::read_u32(0x8042_A440) as usize, 0x10);
            if (value.wrapping_sub(1).leading_zeros() >> 5) != 0 {
                platform::write_u8(0x8042_873C, 1);
                demo.set_unk_139(1);
            }
        }
        0x09 => {
            let value = vmethod0(platform::read_u32(0x8042_A440) as usize, 0x10);
            if (value.leading_zeros() >> 5) != 0 {
                platform::write_u8(0x8042_873C, 1);
                demo.set_unk_139(1);
            }
        }
        0x50 => {
            if abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x64), this as u32) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8078_E6D0u32), || step_first_interaction_state_8078e6d0(this));
            }
        }
        0x4F | 0x53 => {
            if abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x64), this as u32) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8078_E7E0u32), || step_second_interaction_state_8078e7e0(this));
            }
        }
        0x6F => {
            if platform::read_u8(0x8042_A19C) != 0
                || platform::read_u8(0x8042_A19D) != 0
            {
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            } else {
                let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let player_obj7 = DCourseSelectManager::at(player);
                if player_obj7.unk_547() == 0 {
                    clear_capture_active_flags_8078e690(this);
                    abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
                }
            }
        }
        0x5C => {
            if call0_ret(0x8010_0900) == 0 {
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
        0x7C => {
            let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let player_obj8 = DCourseSelectManager::at(player);
            if player_obj8.unk_53e() == 0 {
                clear_capture_active_flags_8078e690(this);
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
        0x84 => {
            let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let player_obj9 = DCourseSelectManager::at(player);
            if player_obj9.unk_548() == 0 {
                platform::write_u16(0x8042_A19E, 0);
                clear_capture_active_flags_8078e690(this);
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
        0x85 => {
            let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let player_obj10 = DCourseSelectManager::at(player);
            if player_obj10.unk_53f() == 0 {
                clear_capture_active_flags_8078e690(this);
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
        0x96 => {
            if abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x64), this as u32) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8078_E9A0u32), || step_seven_phase_event_8078e9a0(this));
            }
        }
        0x9C => {
            if crate::platform::in_frame(crate::platform::rel(0x8078_ED10u32), || run_0x9c_phase_machine_8078ed10(this)) != 0 {
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
        0x9D => {
            if crate::platform::in_frame(crate::platform::rel(0x8078_F0E0u32), || run_second_interaction_phase_8078f0e0(this)) != 0 {
                abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x68), this as u32);
            }
        }
        0xA5 => {
            let timer = director.unk_1b8();
            if timer > 1 {
                director.set_unk_1b8(timer - 1);
            } else if timer > 0 {
                director.set_unk_1b8(timer - 1);
                select_initial_mode_8078e950(this);
            } else if abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x64), this as u32) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8078_E9A0u32), || step_seven_phase_event_8078e9a0(this));
            }
        }
        0xA7 => {
            let timer = director.unk_1b8();
            if timer > 1 {
                director.set_unk_1b8(timer - 1);
            } else if timer > 0 {
                director.set_unk_1b8(timer - 1);
                set_unk_1b4_and_clear_unk_1b0_8078f1d0(this);
            } else if abi_call1!(ptr_at(ptr_at(this + DaWmDirector::OFFSET_VPTR) + 0x64), this as u32) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8078_F1F0u32), || issue_notice_step_third_state_8078f1f0(this));
            }
        }
        0xA8 => {
            crate::platform::in_frame(crate::platform::rel(0x8078_F350u32), || run_0xa8_phase_8078f350(this));
        }
        _ => {
            demo.set_unk_139(1);
        }
    }
}
