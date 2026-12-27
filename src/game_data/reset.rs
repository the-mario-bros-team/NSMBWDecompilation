//! `dReset::Manage_c`: soft reset, the HOME button, disc errors and power off.
//!
//! One object, stepped every frame. It is in one mode at a time (the `MODE_*`
//! constants); start here: [`manage_mode_proc`] (`ModeProc`), which picks the mode.
//!
//! 40 functions, `0x80107F20`..`0x80108CF0` and the two error tests after it.
//! Layout: `layouts/ui/dReset_Manage_c.json`.

#![allow(unused_imports)]

use crate::game::layouts::{ResetTableArray};
use crate::game::worldmap::*;
use crate::game_data::nand_thread::{ERROR_CORRUPT, ERROR_FATAL};
use crate::game::layouts::{DHbmManage, DNandThread, DResetManage, GXRenderModeObj};

/// `Mode_e`: the index into the two mode handler tables.
const MODE_NORMAL: u32 = 0;
const MODE_SOFT_RESET: u32 = 1;
const MODE_HBM_WAIT: u32 = 2;
const MODE_DISK_WAIT: u32 = 3;
const MODE_FATAL_ERROR: u32 = 4;
const MODE_SAFETY_WAIT: u32 = 5;
/// `mode_pending` when no change was asked for.
const NO_MODE: u32 = 6;
/// Bytes per record of a mode handler table.
const MODE_RECORD_SIZE: u32 = 12;
/// `exec` value for which `ExecProcMain` does nothing.
const EXEC_NONE: u32 = 5;
/// Bytes allocated for the colour fader (`EGG::ColorFader`).
const FADER_SIZE: u32 = 0x24;

/// Initialises the state-controller fields and registers both callbacks.
///
/// # Original
/// - Ghidra: `FUN_80108070` at `0x80108070` (128 bytes)
/// - Extent: `0x80108070..0x801080F0` (128 bytes), closing `blr` at `0x801080EC`.
/// - Evidence: `work/ghidra/main-gb/export/80108070_FUN_80108070.c`
///
/// # Arguments
/// * `this` - object to initialise.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x08`, `+0x0C`, the five event bytes `+0x18..+0x1C`, the three
/// words `+0x20..+0x28` and the four status bytes `+0x2D..+0x30`; writes mode
/// `5` at `+0x14`; calls `0x80108BE0()` and `0x80108BF0(this)`.
///
/// # Safety
/// `this` must be a live, writable object of at least `0x31` bytes.
///
/// # Confidence
/// high - every store and both calls are literal. `0x80108BF0`'s own export
/// declares no parameters, so the passed word is ignored by the callee.
pub unsafe fn manage_reset(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_mode(MODE_NORMAL);
    manage.set_mode_pending(MODE_NORMAL);
    manage.set_exec(EXEC_NONE);
    platform::call0(FUN_80108BE0);
    platform::call1(FUN_80108BF0, this as u32);
    manage.set_ev_hbm_reset(0);
    manage.set_ev_hbm_return_menu(0);
    manage.set_reset_callback_flag(0);
    manage.set_power_callback_flag(0);
    manage.set_ev_interior_return(0);
    manage.set_unk_20(0);
    manage.set_unk_24(0);
    manage.set_soft_reset_stage(0);
    manage.set_unk_2d(0);
    manage.set_soft_reset_requested(0);
    manage.set_fade_out_requested(0);
    manage.set_unk_30(0);
}

/// Runs the state poll and then slot `+0x18` of the child at `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_801080F0` at `0x801080F0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801080f0_FUN_801080f0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801084E0(this)` and the child's virtual slot `+0x18`.
///
/// # Safety
/// `this` must be live and `+0x04` must hold a readable vtable pointer.
///
/// # Confidence
/// medium - Ghidra prints `0x801084E0()` and the virtual call with no receiver
/// even though both act on `this`; the receiver is restored from the call site.
pub unsafe fn manage_calculate(this: usize) {
    let manage = DResetManage::at(this);
    platform::call1(FUN_801084E0, this as u32);
    let child = manage.child() as usize;
    let _ = vcall0(child, 0x18);
}

/// Forwards to virtual slot `+0x1C` of the child at `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80108130` at `0x80108130` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108130_FUN_80108130.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One indirect call through `child_vtable + 0x1C`.
///
/// # Safety
/// `+0x04` must point at an object whose first word is a readable vtable with a
/// callable entry at `+0x1C`.
///
/// # Confidence
/// medium - the indirect call is literal, but Ghidra could not recover the
/// jumptable and prints no receiver argument.
pub unsafe fn manage_draw(this: usize) {
    let manage = DResetManage::at(this);
    let child = manage.child() as usize;
    let _ = vcall0(child, 0x1C);
}

/// Sets the `+0x3C` enable byte.
///
/// # Original
/// - Ghidra: `FUN_80108150` at `0x80108150` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108150_FUN_80108150.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `1` at `+0x3C`.
///
/// # Safety
/// `this + 0x3C` must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn manage_boot_complete(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_boot_complete(1);
}

/// Stores the `+0x3D` byte.
///
/// # Original
/// - Ghidra: `FUN_80108160` at `0x80108160` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108160_FUN_80108160.c`
///
/// # Arguments
/// * `this` - state-controller object.
/// * `value` - byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `value` at `+0x3D`.
///
/// # Safety
/// `this + 0x3D` must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn manage_active_save_window(this: usize, value: u8) {
    let manage = DResetManage::at(this);
    manage.set_active_save_window(value);
}

/// Stores the `+0x2C` byte.
///
/// # Original
/// - Ghidra: `FUN_80108170` at `0x80108170` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108170_FUN_80108170.c`
///
/// # Arguments
/// * `this` - state-controller object.
/// * `value` - byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `value` at `+0x2C`.
///
/// # Safety
/// `this + 0x2C` must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn manage_permit_soft_reset(this: usize, value: u8) {
    let manage = DResetManage::at(this);
    manage.set_soft_reset_permitted(value);
}

/// Tests whether the controller may leave its idle state.
///
/// # Original
/// - Ghidra: `FUN_80108180` at `0x80108180` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108180_FUN_80108180.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// `1` when `+0x2F` is clear, the global state object's `+0x1D0` is not `2`,
/// the object at `r13 - 0x5640` passes `0x800E0430`, and `+0x3D` is clear;
/// otherwise `0`.
///
/// # Side effects
/// Reads the global state object and calls `0x80109340` and `0x800E0430`.
///
/// # Safety
/// `0x80109340` must return a live object and the `r13 - 0x5640` word must be
/// a valid argument for `0x800E0430`.
///
/// # Confidence
/// medium - the three-way gate is literal; the roles of `+0x1D0` and the
/// `r13 - 0x5640` object are inferred from their consumers.
pub unsafe fn manage_can_exec_soft_reset(this: usize) -> u32 {
    let manage = DResetManage::at(this);
    let mut ready = false;
    if manage.fade_out_requested() == 0 {
        let state = call0_u32(FUN_80109340) as usize;
        if DHbmManage::at(state).state() != 2 {
            ready = true;
        }
    }
    let mut result = 0;
    if ready {
        let arg = platform::read_u32(SDA_5640_OBJECT);
        if platform::call1(FUN_800E0430, arg) == 0 {
            if manage.active_save_window() == 0 {
                result = 1;
            }
        }
    }
    result
}

/// Advances the controller from stage `1` to stage `2`.
///
/// # Original
/// - Ghidra: `FUN_80108230` at `0x80108230` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108230_FUN_80108230.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x08 == 1` and `+0x28 == 1`, writes `2` at `+0x28` and calls
/// `0x80194DA0` with the `r13 - 0x51F8` manager pointer.
///
/// # Safety
/// `this` must be live and the effect/render manager pointer must be non-null.
///
/// # Confidence
/// medium - the guards, store and call are literal; the `+0x08`/`+0x28` roles
/// are inferred as mode and stage.
pub unsafe fn manage_set_soft_reset_finish(this: usize) {
    let manage = DResetManage::at(this);
    if manage.mode() != MODE_SOFT_RESET {
        return;
    }
    if manage.soft_reset_stage() != 1 {
        return;
    }
    manage.set_soft_reset_stage(2);
    let manager = platform::read_u32(EFFECT_RENDER_MANAGER);
    platform::call1(FUN_80194DA0, manager);
}

/// Moves the controller to stage `1` once the idle gate passes.
///
/// # Original
/// - Ghidra: `FUN_80108260` at `0x80108260` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108260_FUN_80108260.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x08 == 1`, `+0x28 == 0` and [`manage_can_exec_soft_reset`] returns non-zero,
/// optionally calls `0x800E1DD0()` (when `+0x3C` is set) and writes `1` at
/// `+0x28`.
///
/// # Safety
/// `this` must be live; `0x800E1DD0` must be safe to call with no arguments.
///
/// # Confidence
/// medium - the sequence is literal; Ghidra drops the `this` argument on the
/// `0x80108180` call, which is restored from the call site.
pub unsafe fn manage_set_soft_reset_scene(this: usize) {
    let manage = DResetManage::at(this);
    if manage.mode() != MODE_SOFT_RESET {
        return;
    }
    if manage.soft_reset_stage() != 0 {
        return;
    }
    if crate::platform::in_frame(0x8010_8180, || manage_can_exec_soft_reset(this)) == 0 {
        return;
    }
    if manage.boot_complete() != 0 {
        platform::call0(FUN_800E1DD0);
    }
    manage.set_soft_reset_stage(1);
}

/// Releases the `r13 - 0x53A8` object when stage `1` is finished.
///
/// # Original
/// - Ghidra: `FUN_801082D0` at `0x801082D0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801082d0_FUN_801082d0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x08 == 1`, `+0x2D` is set and `+0x28 == 1`, calls
/// `0x8010E490(r13 - 0x53A8, 0)` and clears `+0x2D`.
///
/// # Safety
/// The `r13 - 0x53A8` word must be a live argument for `0x8010E490`.
///
/// # Confidence
/// medium - the guard and store are literal; the global object's role is
/// inferred from the release callee.
pub unsafe fn manage_post_delete_scene(this: usize) {
    let manage = DResetManage::at(this);
    if manage.mode() != MODE_SOFT_RESET {
        return;
    }
    if manage.unk_2d() == 0 {
        return;
    }
    if manage.soft_reset_stage() != 1 {
        return;
    }
    let object = platform::read_u32(SDA_53A8_OBJECT);
    platform::call2(FUN_8010E490, object, 0);
    manage.set_unk_2d(0);
}

/// Reports whether the child's virtual slot `+0x0C` returns zero.
///
/// # Original
/// - Ghidra: `FUN_80108330` at `0x80108330` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108330_FUN_80108330.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// `1` when slot `+0x0C` returns `0`, else `0`. The export computes this as
/// `countLeadingZeros(result) >> 5`.
///
/// # Side effects
/// One virtual call.
///
/// # Safety
/// `+0x04` must point at an object with a callable slot `+0x0C`.
///
/// # Confidence
/// medium - the virtual call is literal; Ghidra prints no receiver, and the
/// boolean form is derived from the `countLeadingZeros` sequence.
pub unsafe fn manage_is_fader_blank(this: usize) -> u32 {
    let manage = DResetManage::at(this);
    let child = manage.child() as usize;
    if vcall0(child, 0x0C) == 0 {
        1
    } else {
        0
    }
}

/// Sets the `+0x19` event byte.
///
/// # Original
/// - Ghidra: `FUN_80108380` at `0x80108380` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108380_FUN_80108380.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `1` at `+0x19`.
///
/// # Safety
/// `this + 0x19` must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn manage_set_hbm_return_menu(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_ev_hbm_return_menu(1);
}

/// Sets the `+0x18` event byte.
///
/// # Original
/// - Ghidra: `FUN_80108390` at `0x80108390` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108390_FUN_80108390.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `1` at `+0x18`.
///
/// # Safety
/// `this + 0x18` must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn manage_set_hbm_reset(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_ev_hbm_reset(1);
}

/// Sets the `+0x20` counter to `2`.
///
/// # Original
/// - Ghidra: `FUN_801083A0` at `0x801083A0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801083a0_FUN_801083a0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word `2` at `+0x20`.
///
/// # Safety
/// `this + 0x20` must be writable.
///
/// # Confidence
/// high - a single literal word store.
pub unsafe fn manage_set_delay_reset(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_unk_20(2);
}

/// Sets the `+0x24` counter to `2`.
///
/// # Original
/// - Ghidra: `FUN_801083B0` at `0x801083B0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801083b0_FUN_801083b0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word `2` at `+0x24`.
///
/// # Safety
/// `this + 0x24` must be writable.
///
/// # Confidence
/// high - a single literal word store.
pub unsafe fn manage_set_delay_power_off(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_unk_24(2);
}

/// Sets the `+0x1C` event byte.
///
/// # Original
/// - Ghidra: `FUN_801083C0` at `0x801083C0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801083c0_FUN_801083c0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `1` at `+0x1C`.
///
/// # Safety
/// `this + 0x1C` must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn manage_set_interior_return_data_manager(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_ev_interior_return(1);
}

/// Tears the controller down: display reset, optional callback, release.
///
/// # Original
/// - Ghidra: `FUN_801083D0` at `0x801083D0` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801083d0_FUN_801083d0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80108C60()`, invokes the `+0x38` function pointer when non-null and
/// finally calls `0x801AC6E0(this)`.
///
/// # Safety
/// `this` must be live; `+0x38`, when non-null, must be a callable no-argument
/// function.
///
/// # Confidence
/// medium - the three calls are literal, but the `+0x38` callback is printed
/// with no arguments and `0x801AC6E0` is reached through a thunk.
pub unsafe fn manage_exec_proc_pre(this: usize) {
    let manage = DResetManage::at(this);
    let prepare = platform::guest_fn!(FUN_80108C60, fn() -> u32);
    let result = prepare();
    let callback = manage.unk_38() as usize;
    if callback != 0 {
        platform::call1(callback, result);
    }
    platform::call1(0x8010_8CF0, this as u32);
}

/// Dispatches the mode word at `+0x14` to its five handlers.
///
/// # Original
/// - Ghidra: `FUN_80108420` at `0x80108420` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108420_FUN_80108420.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mode `0` calls `0x801B3790(0)`, mode `1` calls `0x801B3590`, mode `2`
/// calls `0x801B3B00`, mode `3` calls `0x801B3B40`, mode `4` calls
/// `0x801B3670`; any other value does nothing.
///
/// # Safety
/// The selected handler address must be callable.
///
/// # Confidence
/// medium - every branch is literal; the `+0x14` field is treated as a mode
/// because it selects one of five fixed handlers.
pub unsafe fn manage_exec_proc_main(this: usize) {
    let manage = DResetManage::at(this);
    let mode = manage.exec();
    match mode {
        0 => {
            platform::call1(FUN_801B3790, 0);
        }
        1 => {
            platform::call1(FUN_801B3590, this as u32);
        }
        2 => {
            platform::call1(FUN_801B3B00, this as u32);
        }
        3 => {
            platform::call1(FUN_801B3B40, this as u32);
        }
        4 => {
            platform::call1(FUN_801B3670, this as u32);
        }
        _ => {}
    }
}

/// Runs the idle poll or forces the controller into stage `2`.
///
/// # Original
/// - Ghidra: `FUN_80108470` at `0x80108470` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108470_FUN_80108470.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80107860` with the `r13 - 0x53E8` word. When it returns `0` and
/// `+0x2C` is set, calls [`manage_mode_request_soft_reset`]; otherwise calls [`manage_mode_request_safety_wait`] with
/// mode `2`.
///
/// # Safety
/// `this` must be live and the `r13 - 0x53E8` word must be safe for
/// `0x80107860`.
///
/// # Confidence
/// medium - the branch and calls are literal; `0x80107860`'s own export
/// declares no parameters, so its argument is ignored.
pub unsafe fn manage_disk_check_mode_request(this: usize) {
    let manage = DResetManage::at(this);
    let arg = platform::read_u32(SDA_53E8_OBJECT);
    if platform::call1(FUN_80107860, arg) == 0 {
        if manage.soft_reset_permitted() != 0 {
            crate::platform::in_frame(0x8010_86B0, || manage_mode_request_soft_reset(this));
        }
    } else {
        crate::platform::in_frame(0x8010_8670, || manage_mode_request_safety_wait(this, 2));
    }
}

/// Empty virtual hook.
///
/// # Original
/// - Ghidra: `FUN_801084D0` at `0x801084D0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801084d0_FUN_801084d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None - the function consists only of `return`.
///
/// # Safety
/// Safe to call; it touches no memory.
///
/// # Confidence
/// high - the whole export is an empty body.
pub unsafe fn manage_debug_print_mode() {}
/// Stores the `+0x0C` word.
///
/// # Original
/// - Ghidra: `FUN_80108660` at `0x80108660` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108660_FUN_80108660.c`
///
/// # Arguments
/// * `this` - state-controller object.
/// * `value` - word to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `value` at `+0x0C`.
///
/// # Safety
/// `this + 0x0C` must be writable.
///
/// # Confidence
/// high - a single literal word store.
pub unsafe fn manage_mode_request(this: usize, value: u32) {
    let manage = DResetManage::at(this);
    manage.set_mode_pending(value);
}

/// Stores the mode at `+0x14`, sets state `5` and refreshes the controller.
///
/// # Original
/// - Ghidra: `FUN_80108670` at `0x80108670` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108670_FUN_80108670.c`
///
/// # Arguments
/// * `this` - state-controller object.
/// * `mode` - mode word stored at `+0x14`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `mode` at `+0x14`, calls `0x80108660(this, 5)` and
/// `0x80108D00(this)`.
///
/// # Safety
/// `this` must be live and writable through `+0x14`.
///
/// # Confidence
/// high - the store and both calls are literal.
pub unsafe fn manage_mode_request_safety_wait(this: usize, mode: u32) {
    let manage = DResetManage::at(this);
    manage.set_exec(mode);
    manage_mode_request(this, MODE_SAFETY_WAIT);
    crate::platform::in_frame(0x8010_8D00, || manage_motor_cancel_on(this));
}

/// Arms the controller: sets `+0x2E` and state `1`, then refreshes.
///
/// # Original
/// - Ghidra: `FUN_801086B0` at `0x801086B0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801086b0_FUN_801086b0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `1` at `+0x2E`, calls `0x80108660(this, 1)` and
/// `0x80108D00(this)`.
///
/// # Safety
/// `this` must be live and writable through `+0x2E`.
///
/// # Confidence
/// high - the store and both calls are literal.
pub unsafe fn manage_mode_request_soft_reset(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_soft_reset_requested(1);
    manage_mode_request(this, MODE_SOFT_RESET);
    crate::platform::in_frame(0x8010_8D00, || manage_motor_cancel_on(this));
}

/// Resets the controller to state `5` through the empty hook.
///
/// # Original
/// - Ghidra: `FUN_801086F0` at `0x801086F0` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801086f0_FUN_801086f0.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801084D0(this, r13 - 0x64A8)` and writes `5` at `+0x14`.
///
/// # Safety
/// `this + 0x14` must be writable.
///
/// # Confidence
/// medium - the literal call passes two words to a callee whose own export is
/// empty, so only the call site and the store are proven.
pub unsafe fn manage_mode_init_normal(this: usize) {
    let manage = DResetManage::at(this);
    platform::call2(FUN_801084D0, this as u32, SDA_64A8_WORD as u32);
    manage.set_exec(EXEC_NONE);
}

/// Notifies the four entries of the `r13 - 0x5658` table.
///
/// # Original
/// - Ghidra: `FUN_80108D00` at `0x80108D00` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108d00_FUN_80108d00.c`
///
/// # Arguments
/// * `this` - context word; the export passes it but the loop itself does not
///   read it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For `i = 0..3`, calls `0x800DC9A0(*(r13 - 0x5658) + i*4 + 4)`.
///
/// # Safety
/// The `r13 - 0x5658` word must point at a table with four readable entries.
///
/// # Confidence
/// medium - the loop is literal; the four-entry table's role is inferred from
/// the fixed bound and the per-player notification callee.
pub unsafe fn manage_motor_cancel_on(_this: usize) {
    let mut i = 0usize;
    while i < 4 {
        let table = platform::read_u32(SDA_5658_ARRAY) as usize;
        let entry = ResetTableArray::at(table).unk_4(i as usize);
        platform::call1(FUN_800DC9A0, entry);
        i += 1;
    }
}

/// Empty virtual hook.
///
/// # Original
/// - Ghidra: `FUN_80108D60` at `0x80108D60` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108d60_FUN_80108d60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None - the function consists only of `return`.
///
/// # Safety
/// Safe to call; it touches no memory.
///
/// # Confidence
/// high - the whole export is an empty body.
pub unsafe fn manage_motor_cancel_off() {}
/// Sets the `+0x2F` trigger byte.
///
/// # Original
/// - Ghidra: `FUN_80108D70` at `0x80108D70` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108d70_FUN_80108d70.c`
///
/// # Arguments
/// * `this` - state-controller object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes byte `1` at `+0x2F`.
///
/// # Safety
/// `this + 0x2F` must be writable.
///
/// # Confidence
/// high - a single literal byte store.
pub unsafe fn manage_fade_out_request(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_fade_out_requested(1);
}

/// Reports whether the global state object is in state `1` or `5`.
///
/// # Original
/// - Ghidra: `FUN_80108EA0` at `0x80108EA0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108ea0_FUN_80108ea0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the object at `r13 - 0x56C8` exists, its `+0x74` word is `0`, and
/// its `+0x78` word is `1` or `5`; otherwise `0`. The export computes the
/// result as `(uint)-flag >> 31`.
///
/// # Side effects
/// Reads the global object only.
///
/// # Safety
/// The `r13 - 0x56C8` word must point at a readable object of at least
/// `0x7C` bytes.
///
/// # Confidence
/// medium - the two comparisons are literal; the field roles are inferred from
/// the state values.
pub unsafe fn manage_is_fatal_error() -> u32 {
    let thread = DNandThread::at(platform::read_u32(SDA_56C8_OBJECT) as usize);
    if thread.command() != 0 {
        return 0;
    }
    let state = thread.nand_error();
    if state == ERROR_CORRUPT || state == ERROR_FATAL {
        1
    } else {
        0
    }
}

/// Constructs the controller object and its display child.
///
/// # Original
/// - Ghidra: `FUN_80107F20` at `0x80107F20` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107f20_FUN_80107f20.c`
///
/// # Arguments
/// * `this` - object to initialise.
/// * `heap` - the EGG heap the manager allocates from.
///
/// # Returns
/// `this`, so the allocator at `0x80107EC0` can store it in the global slot.
///
/// # Side effects
/// Clears the state words, writes mode `5` at `+0x14`, and calls
/// [`manage_configure`] to allocate and register the display child.
///
/// # Safety
/// `this` must be writable for `0x40` bytes and the allocator used by
/// [`manage_configure`] must be initialised.
///
/// # Confidence
/// high - every store and the constructor call are literal.
pub unsafe fn manage_ct(this: usize, heap: u32) -> usize {
    let manage = DResetManage::at(this);
    manage.set_heap(heap);
    manage.set_child(0);
    manage.set_mode(MODE_NORMAL);
    manage.set_mode_pending(MODE_NORMAL);
    manage.set_mode_prev(0);
    manage.set_exec(EXEC_NONE);
    manage.set_ev_hbm_reset(0);
    manage.set_ev_hbm_return_menu(0);
    manage.set_reset_callback_flag(0);
    manage.set_power_callback_flag(0);
    manage.set_ev_interior_return(0);
    manage.set_unk_20(0);
    manage.set_unk_24(0);
    manage.set_soft_reset_stage(0);
    manage.set_soft_reset_permitted(0);
    manage.set_unk_2d(0);
    manage.set_soft_reset_requested(0);
    manage.set_fade_out_requested(0);
    manage.set_unk_30(0);
    manage.set_unk_34(0);
    manage.set_unk_38(0);
    manage.set_boot_complete(0);
    manage.set_active_save_window(0);
    manage.set_unk_3e(0);
    crate::platform::in_frame(0x8010_7FC0, || manage_configure(this));
    this
}

/// Allocates the display child and registers both load callbacks.
///
/// # Original
/// - Ghidra: `FUN_80107FC0` at `0x80107FC0` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80107fc0_FUN_80107fc0.c`
///
/// # Arguments
/// * `this` - the reset manager; `+0x00` is the heap to allocate from.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the `0x24`-byte fader from the heap, creates it with the
/// canvas width/height from `(*r13 - 0x5200)`, stores its handle at `+0x04`,
/// then registers [`manage_reset_callback`] and [`manage_power_callback`].
///
/// # Safety
/// The allocator and the canvas object must be live; `this` must be writable.
///
/// # Confidence
/// medium - the allocation, calls and stores are literal; the two `r2`
/// constants are read at runtime and the `0x43300000` halves are the compiler's
/// unsigned-to-double idiom, reproduced by [`zero_extended_to_double`].
pub unsafe fn manage_configure(this: usize) {
    let manage = DResetManage::at(this);
    let buffer = platform::call3(FUN_802B9240, FADER_SIZE, manage.heap(), 4) as usize;
    let mut handle = 0u32;
    if buffer != 0 {
        let mut params = crate::platform::GuestLocal::new([0u32; 1]);
        params[0] = platform::read_u32(SDA_53D8_WORD);
        let canvas =
            platform::read_u32(platform::read_u32(SDA_5200_OBJECT) as usize) as usize;
        let canvas = GXRenderModeObj::at(canvas);
        let width = canvas.fb_width() as u32;
        let height = canvas.efb_height() as u32;
        let margin = platform::read_f32(SDA2_5E10_FLOAT);
        let bias = read_f64(SDA2_5E08_DOUBLE);
        handle = call_f64x4_u32_u32_u32(
            FUN_802BB030,
            margin as f64,
            margin as f64,
            ((zero_extended_to_double(width) - bias) as f32) as f64,
            ((zero_extended_to_double(height) - bias) as f32) as f64,
            buffer as u32,
            params.as_ptr() as u32,
            1,
        );
    }
    manage.set_child(handle);
    manage_set_reset_callback(this);
    manage_set_power_callback(this);
}

/// Runs one poll of the pending state and dispatches the state change.
///
/// # Original
/// - Ghidra: `FUN_801084E0` at `0x801084E0` (376 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801084e0_FUN_801084e0.c`
///
/// # Arguments
/// * `this` - controller; `+0x08` is the current state, `+0x0C` the pending
///   state and `+0x10` the previous state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Chooses pending state `2`, `3` or `4` from [`manage_is_fatal_error`],
/// [`manage_is_disk_error`] and the global object's `+0x1D0`, inserts the state history,
/// calls [`manage_fade_out_calc`] and the two post-update records, then runs the two
/// deferred callbacks when their flags are set.
///
/// # Safety
/// `this` must be live for `0x40` bytes; the global state object and both
/// callback registrations must be valid.
///
/// # Confidence
/// medium - all guards, stores and calls are literal; the state values `2..6`
/// and the two data records are inferred roles.
pub unsafe fn manage_mode_proc(this: usize) {
    let manage = DResetManage::at(this);
    let blocked = manage_is_fatal_error();
    let idle = manage_is_disk_error();
    if blocked == 0 {
        if idle == 0 {
            if manage.mode() == MODE_NORMAL {
                let global = call0_u32(FUN_80109340) as usize;
                if DHbmManage::at(global).state() == 2 {
                    manage_mode_request(this, MODE_HBM_WAIT);
                }
            }
        } else {
            let current = manage.mode();
            let pending = manage.mode_pending();
            let already_handled = current == MODE_DISK_WAIT
                || current == MODE_SAFETY_WAIT
                || (current == MODE_HBM_WAIT && pending == MODE_SOFT_RESET)
                || pending == MODE_SAFETY_WAIT;
            if !already_handled {
                manage_mode_request(this, MODE_DISK_WAIT);
            }
        }
    } else if manage.mode() != MODE_FATAL_ERROR {
        manage_mode_request(this, MODE_FATAL_ERROR);
    }
    if manage.mode_pending() != NO_MODE {
        let pending = manage.mode_pending();
        manage.set_mode_prev(manage.mode());
        manage.set_mode(pending);
        manage.set_mode_pending(NO_MODE);
        let _ = interface_call2::<u32>(
            DATA_802F4A38,
            this as u32,
            pending.wrapping_mul(MODE_RECORD_SIZE),
            DATA_802F4A38 as u32,
        );
    }
    crate::platform::in_frame(0x8010_8D80, || manage_fade_out_calc(this));
    let _ = interface_call2::<u32>(
        DATA_802F4A80,
        this as u32,
        manage.mode().wrapping_mul(MODE_RECORD_SIZE),
        DATA_802F4A80 as u32,
    );
    if manage.reset_callback_flag() != 0 {
        manage_set_reset_callback(this);
    }
    if manage.power_callback_flag() != 0 {
        manage_set_power_callback(this);
    }
    manage.set_ev_hbm_reset(0);
    manage.set_ev_hbm_return_menu(0);
    manage.set_reset_callback_flag(0);
    manage.set_power_callback_flag(0);
    manage.set_ev_interior_return(0);
}

/// Registers the event-A load callback.
///
/// # Original
/// - Ghidra: `FUN_80108BE0` at `0x80108BE0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108be0_FUN_80108be0.c`
///
/// # Arguments
/// * `_this` - ignored by the export; callers pass the controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801B6640` with the address of [`manage_reset_callback`].
///
/// # Safety
/// The event registry must accept a function pointer.
///
/// # Confidence
/// high - one literal call with a literal function address.
pub unsafe fn manage_set_reset_callback(_this: usize) {
    platform::call1(FUN_801B6640, FUN_80108C00 as u32);
}

/// Registers the event-B load callback.
///
/// # Original
/// - Ghidra: `FUN_80108BF0` at `0x80108BF0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108bf0_FUN_80108bf0.c`
///
/// # Arguments
/// * `_this` - ignored by the export; callers pass the controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801B6730` with the address of [`manage_power_callback`].
///
/// # Safety
/// The event registry must accept a function pointer.
///
/// # Confidence
/// high - one literal call with a literal function address.
pub unsafe fn manage_set_power_callback(_this: usize) {
    platform::call1(FUN_801B6730, FUN_80108C30 as u32);
}

/// Marks the event-A flag on the controller.
///
/// # Original
/// - Ghidra: `FUN_80108C00` at `0x80108C00` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108c00_FUN_80108c00.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the controller through `0x80107F10` and sets its `+0x1A` byte.
///
/// # Safety
/// `0x80107F10` must return a live controller.
///
/// # Confidence
/// high - the getter, byte store and constant `1` are literal.
///
/// `+0x1A` set means RESET was pressed.
pub unsafe fn manage_reset_callback() {
    let controller = call0_u32(FUN_80107F10) as usize;
    DResetManage::at(controller).set_reset_callback_flag(1);
}

/// Marks the event-B flag on the controller.
///
/// # Original
/// - Ghidra: `FUN_80108C30` at `0x80108C30` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108c30_FUN_80108c30.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the controller through `0x80107F10` and sets its `+0x1B` byte.
///
/// # Safety
/// `0x80107F10` must return a live controller.
///
/// # Confidence
/// high - the getter, byte store and constant `1` are literal.
///
/// `+0x1B` set means POWER was pressed.
pub unsafe fn manage_power_callback() {
    let controller = call0_u32(FUN_80107F10) as usize;
    DResetManage::at(controller).set_power_callback_flag(1);
}

/// Runs the display/graphics initialisation chain.
///
/// # Original
/// - Ghidra: `FUN_80108C60` at `0x80108C60` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108c60_FUN_80108c60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `0x801B..`/`0x801C..` display setup functions, conditionally
/// restores the previous display list when `0x801C37B0` and `0x801B4B30`
/// disagree, and saves/restores the value from `0x801B1140`.
///
/// # Safety
/// The scene and display lists must be initialised; the three `r13` bytes read
/// by `0x80175040` must be valid.
///
/// # Confidence
/// medium - every call is literal; the individual display-list roles belong to
/// the scene module and are not inferred here.
pub unsafe fn manage_clean_up_gx() {
    platform::call1(FUN_801BDE50, 1);
    platform::call0(FUN_801BDCB0);
    platform::call0(FUN_801BCCF0);
    platform::call0(FUN_801BCCF0);
    let current = call0_u32(FUN_801C37B0);
    let saved = call0_u32(FUN_801B1140);
    let previous = call0_u32(FUN_801B4B30);
    if current != previous {
        platform::call1(FUN_801B5490, current);
        platform::call0(FUN_801C3760);
    }
    platform::call0(FUN_801C4AD0);
    platform::call0(FUN_801C4CE0);
    platform::call0(FUN_801C4EA0);
    platform::call1(FUN_801B1180, saved);
    platform::call1(FUN_801C51B0, 0);
    platform::call0(FUN_801BCCF0);
}

/// Invalidates the 16 KiB block-cache range used by the overlay.
///
/// # Original
/// - Ghidra: `thunk_FUN_801AC6E0` at `0x80108CF0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108cf0_thunk_FUN_801ac6e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Branches to `0x801AC6E0`, which invalidates `0x200` cache blocks starting at
/// `0xE0000000` and clears one `HID2` bit.
///
/// # Safety
/// Cache maintenance must be legal in the current context.
///
/// # Confidence
/// high - the entry is a four-byte unconditional branch; the export prints the
/// target body.
pub unsafe fn manage_clean_up_lc() {
    platform::call0(FUN_801AC6E0);
}

/// Completes the pending request through the child object.
///
/// # Original
/// - Ghidra: `FUN_80108D80` at `0x80108D80` (244 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108d80_FUN_80108d80.c`
///
/// # Arguments
/// * `this` - controller; `+0x04` is the child, `+0x2F` the pending-request
///   byte, `+0x30`/`+0x3E` the two force flags, `+0x34` an optional completion
///   hook and `+0x3D` the local veto byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x2F` is set and either the local force flags or the global tests
/// agree, posts `0x1E` to the child, calls the child's virtual slot `+0x14`,
/// calls the `+0x34` hook with `0x1E`, and clears `+0x2F`.
///
/// # Safety
/// The child vtable, the optional hook and the `r13 - 0x5640` object must be
/// valid.
///
/// # Confidence
/// medium - the guards, calls and stores are literal; the `0x1E` event code and
/// the `+0x2F` role are inferred.
pub unsafe fn manage_fade_out_calc(this: usize) {
    let manage = DResetManage::at(this);
    if manage.fade_out_requested() == 0 {
        return;
    }
    let mut veto = false;
    let mut forced = false;
    if manage.unk_30() != 0 {
        forced = true;
    } else {
        let object = platform::read_u32(SDA_5640_OBJECT);
        if platform::call1(FUN_800E0430, object) != 0 {
            forced = true;
        }
    }
    if !forced && manage.active_save_window() == 0 {
        veto = true;
    }
    let mut second = false;
    if manage.unk_3e() != 0 && manage_is_disk_error() != 0 {
        second = true;
    }
    if veto || second {
        let child = manage.child() as usize;
        platform::call2(FUN_802BB0E0, child as u32, 0x1E);
        let _ = vcall0(child, 0x14);
        let hook = manage.unk_34();
        if hook != 0 {
            platform::call1(hook as usize, 0x1E);
        }
        manage.set_fade_out_requested(0);
    }
}

/// Cancels the pending request and hides the child.
///
/// # Original
/// - Ghidra: `FUN_80108E80` at `0x80108E80` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108e80_FUN_80108e80.c`
///
/// # Arguments
/// * `this` - controller; `+0x04` is the child.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x2F` and calls the child's virtual slot `+0x08` with argument `1`.
///
/// # Safety
/// `+0x04` must point at an object with a callable `+0x08` slot.
///
/// # Confidence
/// medium - the byte store is literal; the virtual receiver is restored from
/// the call site because Ghidra prints it as an indirect jump.
pub unsafe fn manage_fade_out_cancel(this: usize) {
    let manage = DResetManage::at(this);
    manage.set_fade_out_requested(0);
    let child = manage.child() as usize;
    let _ = vcall1(child, 0x08, 1);
}

/// Reads the global load byte through the overlay accessor.
///
/// # Original
/// - Ghidra: `FUN_80108EF0` at `0x80108EF0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80108ef0_FUN_80108ef0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The `+0x04` byte of the object stored at `r13 - 0x53E8`, widened to a word.
///
/// # Side effects
/// None.
///
/// # Safety
/// The `r13 - 0x53E8` word must point at a readable object.
///
/// # Confidence
/// high - one load through one literal `r13` slot and one call.
pub unsafe fn manage_is_disk_error() -> u32 {
    let object = platform::read_u32(SDA_53E8_OBJECT);
    platform::call1(FUN_80107850, object)
}
