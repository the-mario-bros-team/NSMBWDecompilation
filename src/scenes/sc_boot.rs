//! `dScBoot_c`: 7 functions.
//!
//! Moved from `src/game/boot_scene.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::boot_scene::*;
use crate::game::layouts::{DScBoot, DScene};
use crate::game::layouts::{ScBootSave};
use crate::game::layouts::{UirScBootSaveManager};
use crate::game::layouts::{UirScBootWindow};
use crate::game::layouts::{UirScBootResource};


/// Loads `save_icon.bti`, or routes the boot scene to the error fade.
///
/// # Original
/// - Ghidra: `FUN_8015d480` at `0x8015D480` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015d480_FUN_8015d480.c`
///
/// # Arguments
/// * `boot` - the live `dScBoot_c` object.
///
/// # Side effects
/// Returns immediately while `0x800E0450` reports a busy save manager. When the
/// save manager's `+0x78` slot is zero, tries
/// `0x800DF180(archive+4, "save_banner", "save_icon.bti")`; success requests
/// `CreateFile`, failure is ignored. When `+0x78` is non-zero, requests the
/// `GoToErrorFade` descriptor.
///
/// # Safety
/// `boot + 0x74` must be a live state interface; the archive and save-manager
/// globals must point to live objects.
///
/// # Confidence
/// medium - the flow and strings are exact; `0x800DF180`'s first argument is
/// `archive_manager + 4`, inferred from the stage loader's use of the same
/// global.
pub unsafe fn load_save_icon(boot: usize) {
    let busy = platform::call1(FN_800E0450, read_global_word(G_LOAD_MANAGER));
    if busy != 0 {
        return;
    }

    let save_manager = read_global_word(G_SAVE_MANAGER) as usize;
    let save_manager_fields = UirScBootSaveManager::at(save_manager);
    if save_manager_fields.unk_78() == 0 {
        let loaded = platform::call3(
            FN_800DF180,
            read_global_word(G_ARCHIVE_MANAGER).wrapping_add(4),
            S_SAVE_BANNER_80328170 as u32,
            S_SAVE_ICON_BTI as u32,
        );
        if loaded != 0 {
            change_state(boot + 0x74, BOOT_STATE_CREATE_FILE);
        }
    } else {
        change_state(boot + 0x74, BOOT_STATE_GOTO_ERROR_FADE);
    }
}

// ===========================================================================
// dScBoot_c lifecycle
// ===========================================================================

/// Constructs the boot scene and its two state managers.
///
/// # Original
/// - Ghidra: `FUN_8015c130` at `0x8015C130` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015c130_FUN_8015c130.c`
/// - observed: the entry calls `FUN_802dcd6c` (`__savegprlr_25`), so the
///   decompiler prints `void`; `r3` is the first argument and survives the
///   helper. The Rust signature makes it explicit.
///
/// # Arguments
/// * `boot` - storage for the `dScBoot_c` object. The caller owns the memory.
///
/// # Side effects
/// Calls the base scene constructor `0x800E19B0`, writes the two interface
/// groups, builds state managers at `+0x8C` (`FadeOutWait`) and `+0xC8`
/// (`ResetWait`), stores the scene-state global at `+0x70`, and publishes the
/// object at `0x8042A340`.
///
/// # Safety
/// `boot` must point to at least `0x110` writable bytes; the constructors must
/// be callable on the target.
///
/// # Confidence
/// high - every store and both state-manager argument lists are visible.
pub unsafe fn dsc_boot_construct(boot: usize) {
    let boot_view = DScBoot::at(boot);
    let scene_base = DScene::at(boot);
    // observed: iVar1 = FUN_802dcd6c(); FUN_800e19b0(); -- r3 is the object.
    let _ = platform::call1(FN_800E19B0, boot as u32);

    platform::write_u32(boot + DScene::OFFSET_VPTR, VTABLE_BOOT_BASE);

    // First interface group at +0x74 and its state manager at +0x8C.
    boot_view.set_state_iface_vtable(VTABLE_BOOT_IFACE_200);
    boot_view.set_unk_78(VTABLE_SHARED_IFACE);
    boot_view.set_unk_7c(VTABLE_BOOT_IFACE_230);
    boot_view.set_unk_80(VTABLE_BOOT_IFACE_248);
    boot_view.set_unk_84(boot as u32);
    boot_view.set_unk_88(0);
    let _ = platform::call4(
        FN_8015FC90,
        (boot + 0x8C) as u32,
        (boot + 0x78) as u32,
        (boot + 0x7C) as u32,
        BOOT_STATE_FADE_OUT_WAIT,
    );

    // Second interface group at +0xB0 and its state manager at +0xC8.
    boot_view.set_state_iface_vtable(VTABLE_BOOT_IFACE);
    boot_view.set_reset_iface_vtable(VTABLE_BOOT_IFACE_200);
    boot_view.set_unk_b4(VTABLE_SHARED_IFACE);
    boot_view.set_unk_b8(VTABLE_BOOT_IFACE_230);
    boot_view.set_unk_bc(VTABLE_BOOT_IFACE_248);
    boot_view.set_unk_c0(boot as u32);
    boot_view.set_unk_c4(0);
    let _ = platform::call4(
        FN_8015FC90,
        (boot + 0xC8) as u32,
        (boot + 0xB4) as u32,
        (boot + 0xB8) as u32,
        BOOT_STATE_RESET_WAIT,
    );

    boot_view.set_reset_iface_vtable(VTABLE_BOOT_IFACE);
    scene_base.set_unk_70(G_SCENE_STATE as u32);
    write_global_word(G_BOOT_OBJECT, boot as u32);
}

/// Per-frame boot-scene update: run the task list and tick both interfaces.
///
/// # Original
/// - Ghidra: `FUN_8015c5a0` at `0x8015C5A0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015c5a0_FUN_8015c5a0.c`
///
/// # Arguments
/// * `boot` - the live `dScBoot_c` object.
///
/// # Returns
/// Always `1`, matching the original.
///
/// # Side effects
/// Runs the global task list, ticks the interface at `+0xB0`, and ticks the
/// interface at `+0x74` while byte `+0x103` is clear.
///
/// # Safety
/// `boot + 0x74` and `boot + 0xB0` must be live state interfaces and the task
/// list at `0x8042A358` must be initialised.
///
/// # Confidence
/// high - the task-list call and both virtual slots are explicit.
pub unsafe fn dsc_boot_update(boot: usize) -> u32 {
    let boot_view = DScBoot::at(boot);
    // observed: FUN_8015f620(unaff_r13 - 0x5328, param_1);
    let _ = platform::call2(FN_8015F620, G_TASK_LIST as u32, boot as u32);
    let _ = vcall0(boot + 0xB0, 0x10);
    if boot_view.reset_started() == 0 {
        let _ = vcall0(boot + 0x74, 0x10);
    }
    1
}

/// Starts the reset phase: sets the flag, clears the global, and polls.
///
/// # Original
/// - Ghidra: `FUN_8015c710` at `0x8015C710` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015c710_FUN_8015c710.c`
///
/// # Arguments
/// * `boot` - the live `dScBoot_c` object.
///
/// # Side effects
/// Sets byte `+0x103`, clears the byte at `0x8042873C`, calls
/// `0x800B0DB0(0)`, stores the `0x800B0A90(0x1E)` result at `+0x104`, and
/// clears `+0x101`.
///
/// # Safety
/// `boot` must be live; the save/controller globals used by `0x800B0DB0` and
/// `0x800B0A90` must be initialised.
///
/// # Confidence
/// high - four stores and two calls, all observed.
pub unsafe fn dsc_boot_begin_reset(boot: usize) {
    let boot_view = DScBoot::at(boot);
    // +0x103: reset started; +0x101: controller-ready latch.
    boot_view.set_reset_started(1);
    write_global_byte(G_RESET_FLAG, 0);
    let _ = platform::call1(FN_800B0DB0, 0);
    // 0x1E is the 30-frame poll delay passed to the controller helper.
    let polled = platform::call1(FN_800B0A90, 0x1E);
    boot_view.set_poll_result(polled as u8);
    boot_view.set_controller_ready(0);
}

/// Reset-phase update: waits for the controller, then fades or finishes.
///
/// # Original
/// - Ghidra: `FUN_8015c770` at `0x8015C770` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015c770_FUN_8015c770.c`
///
/// # Arguments
/// * `boot` - the live `dScBoot_c` object.
///
/// # Side effects
/// * While `+0x104` is zero, re-polls `0x800B0A90(0x1E)`.
/// * Once polled, waits for `0x80108330` to report the controller ready and
///   sets `+0x101`.
/// * When the player manager reports no player, `+0xFC` is live and its `+0x208`
///   byte is set: optionally resets the save-progress object, then either
///   requests `ResetFadeIn` (`+0x105 == 0`) or runs `0x8015CB20`, requests
///   `ProcEnd`, clears the save handle and returns to `ResetWait`.
///
/// # Safety
/// `boot + 0xFC` must be a live save/controller object; the player-manager and
/// save-progress globals must be live when the branch is taken.
///
/// # Confidence
/// high - the control flow is complete. The call to `0x8015CB20` is kept by
/// address because its body is not translated in this pass.
pub unsafe fn dsc_boot_update_reset(boot: usize) {
    let boot_view = DScBoot::at(boot);
    if boot_view.poll_result() == 0 {
        // 0x1E is the 30-frame poll delay; +0x104 holds the polled value.
        let polled = platform::call1(FN_800B0A90, 0x1E);
        boot_view.set_poll_result(polled as u8);
        return;
    }

    if boot_view.controller_ready() == 0 {
        let system = call0_r(FN_80107F10);
        if platform::call1(FN_80108330, system) != 0 {
            boot_view.set_controller_ready(1);
        }
    }

    if boot_view.controller_ready() == 0 {
        return;
    }

    let manager = read_global_word(G_PLAYER_MANAGER) as usize;
    let players = vcall0(manager, 0x10);
    let save_object = boot_view.unk_fc() as usize;
    let save_view = ScBootSave::at(save_object);

    if players == 0
        && save_object != 0
        && save_view.unk_208() != 0
    {
        let progress = read_global_word(G_SAVE_PROGRESS) as usize;
        // +0xB00: pending save-progress counter.
        if read_i32(progress, 0xB00) > 0 {
            let _ = platform::call2(FN_8010E490, progress as u32, 0);
        }

        if boot_view.unk_105() == 0 {
            change_state(boot + 0xB0, BOOT_STATE_RESET_FADE_IN);
        } else {
            // unknown: 0x8015CB20 body is not translated here.
            let _ = platform::call1(FN_8015CB20, boot as u32);
            change_state(boot + 0x74, BOOT_STATE_PROC_END);

            let window = boot_view.unk_f4() as usize;
            let window_fields = UirScBootWindow::at(window);
            let _ = platform::call2(
                FN_8010C780,
                read_global_word(G_SAVE_BANNER_HANDLE),
                0,
            );
            // +0x295: window-open flag; +0x209: save/controller busy flag.
            window_fields.set_unk_295(0);
            save_view.set_unk_209(0);
            change_state(boot + 0xB0, BOOT_STATE_RESET_WAIT);
        }
    }
}

/// Routes the controller-information states from the two event queries.
///
/// # Original
/// - Ghidra: `FUN_8015c8d0` at `0x8015C8D0` (364 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015c8d0_FUN_8015c8d0.c`
///
/// # Arguments
/// * `boot` - the live `dScBoot_c` object.
///
/// # Side effects
/// Calls `0x80107F10` / `0x80108230`, then asks the interface at `+0x74` for
/// its state object and tests two event ids (`0x80377548`, `0x80377688`). If
/// either is active, clears `+0x101`, updates the save/controller flags and
/// requests `ControllerInfo` or `NandCommandEnd`. Always clears `+0x104` at the
/// end; the early "both events zero" path only clears `+0x104`.
///
/// # Safety
/// `boot + 0x74` must be a live state interface and its returned state object
/// must be live. The save-progress global must be live when the first event is
/// active.
///
/// # Confidence
/// medium - the event addresses and branches are exact, but the two virtual
/// queries return an opaque word that is only tested for zero.
pub unsafe fn dsc_boot_update_controller_info(boot: usize) {
    let boot_view = DScBoot::at(boot);
    let system = call0_r(FN_80107F10);
    let _ = platform::call1(FN_80108230, system);

    // observed: first query on the interface at +0x74, vtable slot +0x28,
    // then event slot +0x14 on the returned object.
    let mut iface = vcall0(boot + 0x74, 0x28) as usize;
    let mut event = vcall1(iface, 0x14, BOOT_STATE_WII_STRAP_DISP_END);

    if event == 0 {
        iface = vcall0(boot + 0x74, 0x28) as usize;
        event = vcall1(iface, 0x14, BOOT_STATE_CONTROLLER_INFO_4);
        if event == 0 {
            boot_view.set_poll_result(0);
            return;
        }
    }

    boot_view.set_controller_ready(0);

    // observed 0x8015C970..0x8015C9A8: the interface is re-opened (+0x74 slot
    // 0x28) and the 0x80377548 event re-queried; that fresh value is tested.
    let iface2 = vcall0(boot + 0x74, 0x28) as usize;
    let save_event = vcall1(iface2, 0x14, BOOT_STATE_WII_STRAP_DISP_END);

    if save_event != 0 {
        let progress = read_global_word(G_SAVE_PROGRESS) as usize;
        let _ = platform::call2(FN_8010E490, progress as u32, 0);
        write_byte(boot_view.unk_fc() as usize, 0x209, 1);
        write_byte(boot_view.unk_f0() as usize, 0x209, 0);
        change_state(boot + 0x74, BOOT_STATE_CONTROLLER_INFO_2);
    } else {
        write_byte(boot_view.unk_fc() as usize, 0x209, 0);
        change_state(boot + 0x74, BOOT_STATE_NAND_COMMAND_END);
    }

    boot_view.set_unk_108(0);
    boot_view.set_unk_10c(0);
    boot_view.set_poll_result(0);
}

/// Clears the reset latch and rebinds scale `f32` on the save/controller
/// object reached through `+0xF0`.
///
/// The object pointer is the word at `(*(boot + 0xF0)) + 0x1F4`; the original
/// passes its first word to `0x801637D0` together with the r2 float at
/// `-0x5490`, then commits it with `0x801644D0`.
///
/// # Original
/// - Ghidra: `FUN_8015C630` at `0x8015C630` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8015c630_FUN_8015c630.c`
///
/// # Arguments
/// * `boot` - the `dScBoot_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x103`; calls `0x801637D0(scale, *object)` and `0x801644D0(object)`.
///
/// # Safety
/// `boot+0xF0` must point at a live resource object whose `+0x1F4` word points
/// at a live save/controller object.
///
/// # Confidence
/// high for the flow and addresses; medium for the object role
/// (`+0x1F4` is only described by this call site).
pub unsafe fn sc_boot_initialize_state_reset_wait(boot: usize) {
    let boot_view = DScBoot::at(boot);
    let scale = read_f32_abs(F32_SDA2_5490) as f64;

    boot_view.set_reset_started(0);

    let resource = boot_view.unk_f0() as usize;
    let resource_fields = UirScBootResource::at(resource);
    // observed: 500 decimal = 0x1F4.
    let object = resource_fields.unk_1f4() as usize;
    call_f64_u32(FN_801637D0, scale, read_word(object, 0));
    let _ = platform::call1(FN_801644D0, object as u32);
}
