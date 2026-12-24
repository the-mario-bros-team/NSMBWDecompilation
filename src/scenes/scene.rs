//! `dScene_c`: 12 functions.
//!
//! Moved from `src/game/scene.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{GSceneFlag5988Data};
use crate::game::scene::*;
use crate::game::layouts::DResetManage;


// ===========================================================================
// Base scene object.
// ===========================================================================

/// Constructs the base scene object.
///
/// In plain English: run the base-object constructor, install the base vtable
/// at `+0x60`, set the "active/visible" bits in `+0x0F`, clear the state pointer
/// at `+0x70`, and clear the four global scene flags.
///
/// # Original
/// - Ghidra: `FUN_800e19b0` at `0x800E19B0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e19b0_FUN_800e19b0.c`
/// - Caller: `0x8015C130` (the `dScBoot_c` constructor) calls it before
///   overwriting the vtable with the derived one at `+0x60`.
///
/// # Arguments
/// * `this` - scene object; returned unchanged.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable at `+0x60`, ORs `5` into `+0x0F`, clears `+0x70`, clears
/// `0x80429EF9` and `0x80429CF8..0x80429CFB`, and calls the base constructor
/// helper `0x8006C420` plus `0x800B3A20`.
///
/// # Safety
/// `this` must be a writable scene object of at least 0x71 bytes.
///
/// # Confidence
/// high - every store is explicit and the two helper receivers are visible in
/// the instruction stream: `0x8006C420` gets `r3 = this` (saved in `r30` at
/// `0x800E19C4`), and `0x800B3A20` gets `r3 = 0x8031AFC0` (built at
/// `0x800E19D0..D4`, the same word stored at `+0x60`).
pub unsafe fn scene_base_construct(this: usize) -> usize {
    platform::call1(0x8006_C420, this as u32);
    platform::write_u32(this + crate::game::layouts::DScene::OFFSET_VPTR, VTABLE_BASE_SCENE);
    let flags = crate::game::layouts::FBase::at(this as usize).proc_control() | 5;
    crate::game::layouts::FBase::at(this as usize).set_proc_control(flags);
    crate::game::layouts::DScene::at(this as usize).set_unk_70(0);
    platform::write_u8(G_SCENE_FLAG_5787, 0);
    platform::call1(0x800B_3A20, VTABLE_BASE_SCENE);
    platform::write_u8(G_SCENE_FLAG_5988, 0);
    GSceneFlag5988Data::at(G_SCENE_FLAG_5988).set_unk_1(0);
    GSceneFlag5988Data::at(G_SCENE_FLAG_5988).set_unk_2(0);
    GSceneFlag5988Data::at(G_SCENE_FLAG_5988).set_unk_3(0);
    this
}

/// Destroys the base scene object.
///
/// # Original
/// - Ghidra: `FUN_800e1a20` at `0x800E1A20` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1a20_FUN_800e1a20.c`
///
/// # Arguments
/// * `this` - scene object or `0`.
/// * `free` - `>0` asks `0x80162920` to free the object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// * restores the base vtable at `+0x60`;
/// * decrements the global scene reference count (`0x8042A2E0`) when positive;
/// * calls `0x80069C50`, `0x8006C490(this, 0)` and optionally `0x80162920`.
///
/// # Safety
/// `this` must be live or `0`.
///
/// # Confidence
/// high for the stores and the guarded free.
pub unsafe fn scene_base_destroy(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::write_u32(this + crate::game::layouts::DScene::OFFSET_VPTR, VTABLE_BASE_SCENE);
        let count = platform::read_i32(G_SCENE_REFCOUNT);
        if count > 0 {
            platform::write_u32(G_SCENE_REFCOUNT, count.wrapping_sub(1) as u32);
        }
        platform::call0(0x8006_9C50);
        platform::call2(0x8006_C490, this as u32, 0);
        if free > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Reports whether the base scene object has finished.
///
/// # Original
/// - Ghidra: `FUN_800e1aa0` at `0x800E1AA0` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1aa0_FUN_800e1aa0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `true` when `0x8006C540` returns non-zero; also sets the global finished
/// flag at `0x8042873C`.
///
/// # Side effects
/// May write `1` to `0x8042873C`.
///
/// # Safety
/// None beyond the target ABI.
///
/// # Confidence
/// high - two stores/calls, fully visible.
pub unsafe fn scene_base_is_finished() -> bool {
    let finished = call0_ret(0x8006_C540) != 0;
    if finished {
        platform::write_u8(G_SCENE_FINISHED_FLAG, 1);
    }
    finished
}

/// Per-frame update of the base scene object.
///
/// In plain English: if the scene has a sub-state table, run it; when it is
/// finished (runner returned `2`) or there is no sub-state, drive the global
/// transition state.  If no transition is pending (`current == 0x2EE`), either
/// let the manager finish the fade and then start the next scene, or clear the
/// "busy" bits when the scene itself is done.  While a transition *is* pending,
/// this is the code that asks the manager for the next step.
///
/// # Original
/// - Ghidra: `FUN_800e1be0` at `0x800E1BE0` (320 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1be0_FUN_800e1be0.c`
/// - Called from the base scene vtable; the frame loop reaches it through
///   `0x800E4E40` (`FUN_8015F620`).
///
/// # Arguments
/// * `this` - live scene object.
///
/// # Returns
/// `1` when the transition was started/advanced, `0` otherwise.
///
/// # Side effects
/// Reads/writes the transition globals, may call `0x800B0A20`, `0x8006A2B0`,
/// `0x800B0A90`, `0x80162510`, and clears bits `0x05` of `this + 0x0F`.
///
/// # Safety
/// `this` must be live; the scene-manager singleton must be initialised.
///
/// # Confidence
/// medium - every branch is visible, but two vtable helpers are shown by
/// Ghidra as no-argument calls; their receiver is `// unknown:`.
pub unsafe fn scene_base_update(this: usize) -> u32 {
    // `bl 0x8006C5C0` (fBase_c::preExecute) with `this` still in r3.
    if platform::call1(0x8006_C5C0, this as u32) == 0 {
        return 0;
    }

    let substate = crate::game::layouts::DScene::at(this as usize).unk_70() as usize;
    if substate != 0 {
        let state = platform::call2(0x8015_F620, substate as u32, this as u32);
        if state != 2 {
            return 0;
        }
    }

    if platform::read_u16(G_SCENE_CURRENT) == 0x2EE {
        if (crate::game::layouts::FBase::at(this as usize).proc_control() & 1) == 0 {
            let allowed = scene_manager_query();
            // The original tests countLeadingZeros(query) >> 5 != 0, i.e. query == 0.
            if allowed == 0 && platform::read_u8(G_SCENE_FINISHED_FLAG) != 0 {
                platform::call1(
                    0x800B_0A20,
                    platform::read_u16(G_SCENE_AUX_A) as u32,
                );
                platform::call1(
                    0x8006_A2B0,
                    platform::read_u16(G_SCENE_PREVIOUS) as u32,
                );
            }
            1
        } else {
            let done = platform::call1(0x8016_2A20, this as u32);
            if done == 0 {
                let flags = crate::game::layouts::FBase::at(this as usize).proc_control() & 0xFA;
                crate::game::layouts::FBase::at(this as usize).set_proc_control(flags);
            }
            0
        }
    } else {
        let step = scene_manager_query();
        if step != 1 {
            let state = scene_manager_query();
            // countLeadingZeros(state) >> 5 != 0 means state == 0.
            if state == 0 {
                platform::call1(0x8016_2510, this as u32);
            }
        } else {
            platform::call1(
                0x800B_0A90,
                platform::read_u16(G_SCENE_AUX_B) as u32,
            );
        }
        0
    }
}

// ===========================================================================
// Scene transition globals.
// ===========================================================================

/// Resets the transition ids and the global scene id.
///
/// # Original
/// - Ghidra: `FUN_800e1db0` at `0x800E1DB0` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1db0_FUN_800e1db0.c`
/// - Caller: `0x800E48D0` (`dSys` start-up).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears current/previous/older ids and the transition flag, then calls
/// `0x8006A620(0, 0)` to reset the global scene id.
///
/// # Safety
/// Must run during start-up before any scene request.
///
/// # Confidence
/// high - five stores and one call.
pub unsafe fn scene_transition_reset() {
    platform::write_u16(G_SCENE_CURRENT, 0);
    platform::write_u16(G_SCENE_PREVIOUS, 0);
    platform::write_u16(G_SCENE_OLDER, 0);
    platform::write_u8(G_SCENE_TRANSITION_FLAG, 0);
    platform::call2(0x8006_A620, 0, 0);
}

/// Commits a requested scene id and frees the transition slot.
///
/// In plain English: if the transition flag is clear and the current slot holds
/// a requested id, validate it through `0x80162B20` (called at the
/// `0x8006C6C0` thunk); on success, rotate
/// older/previous/current and park the current slot at `0x2EE`.
///
/// # Original
/// - Ghidra: `FUN_800e1de0` at `0x800E1DE0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1de0_FUN_800e1de0.c`
/// - Caller: `0x800E4E40` (one game frame), only when the scene state chain
///   returns `2`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The non-zero value from `0x80162B20` on success, `0` when there was nothing
/// to commit or validation failed.
///
/// # Side effects
/// Rotates the three scene-id globals, sets the flag, updates the current slot.
///
/// # Safety
/// Must run once per frame on the game thread.
///
/// # Confidence
/// high - the rotation and sentinel are explicit.
pub unsafe fn scene_transition_step() -> i32 {
    if platform::read_u8(G_SCENE_TRANSITION_FLAG) != 0
        || platform::read_u16(G_SCENE_CURRENT) == 0x2EE
    {
        return 0;
    }

    let result = platform::call3(
        0x8006_C6C0, // thunk_FUN_80162b20
        platform::read_u16(G_SCENE_CURRENT) as u32,
        platform::read_u32(G_SCENE_ARGUMENT),
        1,
    ) as i32;

    if result == 0 {
        return 0;
    }

    platform::write_u16(G_SCENE_OLDER, platform::read_u16(G_SCENE_PREVIOUS));
    platform::write_u16(G_SCENE_PREVIOUS, platform::read_u16(G_SCENE_CURRENT));
    platform::write_u16(G_SCENE_CURRENT, 0x2EE);
    platform::write_u8(G_SCENE_TRANSITION_FLAG, 1);
    result
}

/// Requests a scene change.
///
/// In plain English: only while the transition slot is free (`current ==
/// 0x2EE`), check whether the fade manager is busy; unless forced, refuse the
/// request while a fade is in progress.  On acceptance, remember the argument,
/// set the global scene id and park the requested id in the current slot so
/// [`scene_transition_step`] can commit it on the next frame.
///
/// # Original
/// - Ghidra: `FUN_800e1e60` at `0x800E1E60` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1e60_FUN_800e1e60.c`
/// - Callers: `0x800BB780`, `0x801017D0`, `0x801018C0`, `0x80102260`,
///   `0x80102690` (gameplay / world-map code).
///
/// # Arguments
/// * `scene_id` - requested scene id (`3`, `6`, `7`, `8`, `9`, `0x2C7`, ... at
///   the observed call sites).
/// * `argument` - value stored at `0x8042A048` for the new scene.
/// * `force` - when non-zero, bypass the fade-busy test.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * may set `0x8042A21D` when leaving scene `5`;
/// * calls `0x8006A620(scene_id, argument)`;
/// * writes current id and argument globals.
///
/// # Safety
/// Must run on the game thread; the fade manager (`0x80107F10`) must be live.
///
/// # Confidence
/// high - every branch and store is visible; the `1`/`5` fade-state values are
/// `// inferred:` from the manager object.
pub unsafe fn scene_request(scene_id: i32, argument: u32, force: i32) {
    if platform::read_u16(G_SCENE_CURRENT) != 0x2EE {
        return;
    }

    let fade = call0_ret(0x8010_7F10) as usize;
    // `0x80107F10` is `dReset::Manage_c::GetInstance`; mode 1 is a soft reset.
    let reset = DResetManage::at(fade);
    let fade_b = reset.mode() as i32;
    let fade_c = reset.mode_pending() as i32;

    let in_fade = if fade_c == 1 || fade_b == 1 {
        true
    } else {
        fade_c == 5 || fade_b == 5
    };

    if !in_fade || force != 0 {
        if platform::read_u16(G_SCENE_PREVIOUS) == 5 && scene_id != 5 {
            platform::write_u8(G_SCENE_LEAVE_FIVE_FLAG, 1);
        }
        platform::call2(0x8006_A620, scene_id as u32, argument);
        platform::write_u16(G_SCENE_CURRENT, scene_id as u16);
        platform::write_u32(G_SCENE_ARGUMENT, argument);
    }
}

/// Sets how long the screen takes to fade in, in frames.
///
/// # Original
/// - Ghidra: `FUN_800e1f50` at `0x800E1F50` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1f50_FUN_800e1f50.c`
/// - Caller: `0x8015C4C0` writes `0x1E`.
///
/// # Arguments
/// * `id` - 16-bit value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80428738`.
///
/// # Safety
/// None beyond the target address space.
///
/// # Confidence
/// high for the store; `low` for the meaning (`// inferred:` fade-out id).
pub unsafe fn scene_set_aux_id_a(id: u16) {
    platform::write_u16(G_SCENE_AUX_A, id);
}

/// Sets how long the screen takes to fade out, in frames.
///
/// # Original
/// - Ghidra: `FUN_800e1f60` at `0x800E1F60` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1f60_FUN_800e1f60.c`
/// - Caller: `0x8015C4C0` writes `0x1E`.
///
/// # Arguments
/// * `id` - 16-bit value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x8042873A`.
///
/// # Safety
/// None beyond the target address space.
///
/// # Confidence
/// high for the store; `low` for the meaning (`// inferred:` fade-in id).
pub unsafe fn scene_set_aux_id_b(id: u16) {
    platform::write_u16(G_SCENE_AUX_B, id);
}

// ===========================================================================
// Scene lifecycle helpers (`0x800E1D20..0x800E1DD0`).
//
// These sit between the base-object methods above and the transition globals:
// they release a scene, report whether a transition request is outstanding and
// ask for the default scene.  They are part of the same scene cluster.
// ===========================================================================

/// Tears a scene object down, optionally finishing the fade first.
///
/// In plain English: when a non-zero second argument is passed, cancel/stop the
/// fade machinery (`0x80107F10`, `0x80108260`); then hand the object and the
/// same flag to the generic scene destructor thunk `0x80162110`.
///
/// # Original
/// - Ghidra: `FUN_800e1d20` at `0x800E1D20` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1d20_FUN_800e1d20.c`
///
/// # Arguments
/// * `this` - scene object.
/// * `free` - `0` skips the fade teardown; non-zero runs it.
///
/// # Returns
/// Nothing (the thunk's result is not used in the C).
///
/// # Side effects
/// Calls `0x80107F10`, `0x80108260` and `0x80162110(this, free)`.
///
/// # Safety
/// `this` must be a live scene object; the fade manager must be initialised.
///
/// # Confidence
/// medium - the branches and calls are explicit, but both fade calls are shown
/// with no arguments, so their receiver is `// unknown:`.
pub unsafe fn scene_teardown(this: usize, free: i32) {
    if free != 0 {
        // observed: the accessor's result is still in r3 for 0x80108260.
        let manager = crate::platform::guest_fn!(0x8010_7F10usize, fn() -> u32)();
        platform::call1(0x8010_8260, manager);
    }
    platform::call2(0x8016_2110, this as u32, free as u32);
}

/// Reports whether `0x8006C610` returned non-zero.
///
/// `// observed:` the original computes `(-value | value) >> 31`, which is `1`
/// exactly when `value != 0`.
///
/// # Original
/// - Ghidra: `FUN_800e1d70` at `0x800E1D70` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1d70_FUN_800e1d70.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `0x8006C610` is non-zero, `0` otherwise.
///
/// # Side effects
/// Only whatever `0x8006C610` does (a scene-manager query).
///
/// # Safety
/// None beyond the target ABI.
///
/// # Confidence
/// high - the bit trick is fully visible; the query's role is `// unknown:`.
pub unsafe fn scene_is_transition_pending(this: u32) -> u32 {
    // observed: `r3` passes straight through to 0x8006C610.
    let value = crate::platform::call1(0x8006_C610, this);
    (value.wrapping_neg() | value) >> 31
}

/// Requests the default scene with `force = 1`.
///
/// # Original
/// - Ghidra: `FUN_800e1dd0` at `0x800E1DD0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e1dd0_FUN_800e1dd0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801017D0(0, 1)` - the engine wrapper that ends in
/// [`scene_request`].
///
/// # Safety
/// Must run on the game thread with the transition slot free.
///
/// # Confidence
/// high - one call, both arguments visible.
pub unsafe fn scene_request_default() {
    platform::call2(0x8010_17D0, 0, 1);
}
