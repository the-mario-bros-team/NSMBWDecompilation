//! `dNandThread_c`: 15 functions.
//!
//! Moved from `src/game/stage.rs`, `src/game/scene.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CFBB0
// ---------------------------------------------------------------------------

/// Returns the message-record table at `0x8035DCC0`.
///
/// The twelve-byte body only materialises the address of the record; the
/// contents are filled by the `0x800CE7xx`/`0x800CFCxx` message writers and read
/// through [`fn_800ce7a0`]/[`fn_800ce7d0`].
///
/// # Original
/// - Ghidra: `FUN_800cfbb0` at `0x800CFBB0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfbb0_FUN_800cfbb0.c`
/// - observed: `return &DAT_8035dcc0;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The address `0x8035DCC0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is fixed data.
///
/// # Confidence
/// high - one address, no branches.
pub unsafe fn fn_800cfbb0() -> usize {
    0x8035_DCC0
}
}

pub use from_scene::*;

/// The functions that came from `src/game/scene.rs`.
mod from_scene {
    use crate::game::scene::*;


// ===========================================================================
// Boot/save worker: task object and NAND hand-off.
// ===========================================================================

/// Constructs the save worker task and seeds the global save image.
///
/// In plain English: allocate the task's sync objects, install its vtable, then
/// copy the live save manager's header and its two arrays of three course
/// records into the 0x3FA0-byte global save image.
///
/// # Original
/// - Ghidra: `FUN_800cec10` at `0x800CEC10` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cec10_FUN_800cec10.c`
/// - Caller: `0x800CFAB0` ([`save_task_create`])
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800CEC2C`/`0x800CED14`; `task` is the incoming `r3` and the
///   constructor's fourth argument is the incoming `r4`.
///
/// # Arguments
/// * `memory` - the 0x80-byte task block from `0x802B9210` (`r3`), which the
///   constructor initialises in place.
/// * `priority` - value from [`save_task_create`] (`r4`); forwarded as the
///   fourth argument of the constructor at `0x802BA3B0`.
/// * `arg` - third argument from [`save_task_create`] (`0`); goes to `r6` of the
///   task constructor at `0x802BA3B0`.
///
/// # Returns
/// The task object pointer (the original returns `r3`).
///
/// # Side effects
/// * initialises a sync object at `task + 0x54` and `task + 0x6C`;
/// * stores the task in `0x80429FB8` (`r13 - 0x56C8`);
/// * copies 0x3FA0 bytes of save data into `0x8035DCC0`.
///
/// # Safety
/// Must run once, before any save request.  `G_SAVE_SOURCE` must already point
/// at a live save manager.
///
/// # Confidence
/// high for the field offsets and copies; `medium` for the meaning of the two
/// sync objects (`// inferred:` queue/event pair).
pub unsafe fn save_task_construct(memory: usize, priority: u32, arg: u32) -> usize {
    let task = memory;

    // 0x800CEC18: task constructor.  `0x4000` is the worker stack size.
    platform::call5(
        0x802B_A3B0,
        task as u32,
        0x4000,
        0,
        priority,
        arg,
    );

    // 0x800CEC24..0x800CEC38: vtable plus two sync objects.
    platform::write_u32(task, 0x8031_7A30); // vtable A
    platform::write_u32(task + 0x50, 0x8031_7A54); // vtable B
    platform::call1(0x801B_2E20, (task + 0x54) as u32);
    platform::write_u32(task + 0x50, 0x8031_7A48);
    platform::call1(0x801B_3140, (task + 0x6C) as u32); // thunk_FUN_801b4b20
    platform::write_u32(task + 0x74, 0);

    let source = platform::read_u32(G_SAVE_SOURCE) as usize;
    platform::write_u32(G_SAVE_TASK, task as u32);

    // The original stack layout is one contiguous 0x3FC0-byte image:
    //   +0x000  header (0x6A0)
    //   +0x6A0  three 0x980-byte records from FUN_800E0380
    //   +0x2320 three 0x980-byte records from FUN_800E03B0
    //   +0x3FC0 end
    // Only the first 0x3FA0 bytes are copied to the global buffer (the last
    // 0x20 bytes are stack padding).
    let mut image = crate::platform::GuestLocal::new( [0u8; 0x3FC0]);

    // 0x800CEC4C: header from save manager + 0x20.
    platform::call3(
        0x8000_4364, // memcpy
        image.as_mut_ptr() as u32,
        (source + 0x20) as u32,
        0x6A0,
    );

    // 0x800CEC64..0x800CECB4: two arrays of three records.
    let mut index = 0u32;
    while index < 3 {
        let a = platform::call2(0x800E_0380, source as u32, index);
        platform::call3(
            0x8000_4364,
            image.as_mut_ptr().add(0x6A0 + index as usize * 0x980) as u32,
            a,
            0x980,
        );
        let b = platform::call2(0x800E_03B0, source as u32, index);
        platform::call3(
            0x8000_4364,
            image.as_mut_ptr().add(0x2320 + index as usize * 0x980) as u32,
            b,
            0x980,
        );
        index += 1;
    }

    // 0x800CECC4: publish to the global save image.
    platform::call3(
        0x8000_4364,
        G_SAVE_BUFFER as u32,
        image.as_ptr() as u32,
        0x3FA0,
    );

    task
}

/// Clears the global save-task pointer and destroys the task.
///
/// # Original
/// - Ghidra: `FUN_800cedb0` at `0x800CEDB0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cedb0_FUN_800cedb0.c`
///
/// # Arguments
/// * `task` - task pointer; `0` is accepted.
/// * `free` - `>0` frees the block after teardown.
///
/// # Returns
/// `task`.
///
/// # Side effects
/// * writes `0` to `0x80429FB8` (`r13 - 0x56C8`);
/// * tears the task down through `0x802BA500(task, 0)`;
/// * optionally frees `task`.
///
/// # Safety
/// `task` must be live or `0`.
///
/// # Confidence
/// high - every store is visible.
pub unsafe fn save_task_destroy(task: usize, free: i32) -> usize {
    if task != 0 {
        platform::write_u32(G_SAVE_TASK, 0);
        platform::call2(0x802B_A500, task as u32, 0);
        if free > 0 {
            platform::call1(0x802B_9280, task as u32);
        }
    }
    task
}

/// Wakes the save worker when a request is queued.
///
/// In plain English: if the task's message queue is non-empty, reset the error
/// state, mark the operation "write" (mode 1), drain the queue and resume the
/// worker thread.  This is the hand-off point used by `dScBoot_c` at
/// `0x8015D330`.
///
/// # Original
/// - Ghidra: `FUN_800cee20` at `0x800CEE20` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cee20_FUN_800cee20.c`
/// - Caller: `0x8015D330` in the boot scene (`dScBoot_c`)
///
/// # Arguments
/// * `task` - live save task.
///
/// # Returns
/// `true` when a request was pending and the worker was resumed.
///
/// # Side effects
/// Writes `state = 0` (`+0x78`), `result flag = 0` (`+0x7C`), `mode = 1`
/// (`+0x74`); resets the queue at `+0x54`; resumes the thread at `+0x6C`.
///
/// # Safety
/// `task` must be the live save task.
///
/// # Confidence
/// high for the control flow; `medium` for the field names (inferred from the
/// state steps that read them).
pub unsafe fn save_task_wait_and_start(task: usize) -> bool {
    let queued = platform::call1(0x801B_3080, (task + 0x54) as u32) != 0;
    if queued {
        platform::write_u32(task + 0x78, 0);
        platform::write_u8(task + 0x7C, 0);
        platform::write_u32(task + 0x74, 1);
        platform::call1(0x801B_2F40, (task + 0x54) as u32);
        platform::call1(0x801B_3230, (task + 0x6C) as u32); // thunk_FUN_801b5d80
    }
    queued
}

/// Submits a completed save image to the worker.
///
/// In plain English: if a request is queued, copy the caller's 0x3FA0-byte save
/// image into the global buffer, reset the queue and wake the worker.
///
/// # Original
/// - Ghidra: `FUN_800cf080` at `0x800CF080` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cf080_FUN_800cf080.c`
/// - Caller: `0x800E0540` (save-image builder) passes its stack image.
///
/// # Arguments
/// * `task` - live save task.
/// * `buffer` - source 0x3FA0-byte save image.
///
/// # Returns
/// `true` when a request was queued and the copy happened.
///
/// # Side effects
/// Writes `state = 0`, `mode = 4`; copies to `0x8035DCC0`; drains the queue;
/// resumes the thread.
///
/// # Safety
/// `buffer` must be readable for 0x3FA0 bytes.
///
/// # Confidence
/// high - the copy length and both sync calls are explicit.
pub unsafe fn save_task_submit(task: usize, buffer: usize) -> bool {
    let queued = platform::call1(0x801B_3080, (task + 0x54) as u32) != 0;
    if queued {
        platform::write_u32(task + 0x78, 0);
        platform::write_u32(task + 0x74, 4);
        platform::call3(
            0x8000_4364,
            G_SAVE_BUFFER as u32,
            buffer as u32,
            0x3FA0,
        );
        platform::call1(0x801B_2F40, (task + 0x54) as u32);
        platform::call1(0x801B_3230, (task + 0x6C) as u32); // thunk_FUN_801b5d80
    }
    queued
}

/// Creates the save worker thread and resumes it.
///
/// In plain English: take the task allocator lock, allocate 0x80 bytes, build
/// the task at the calling thread's base priority minus one, release the lock
/// and resume the worker stored at `task + 8`.
///
/// # Original
/// - Ghidra: `FUN_800cfab0` at `0x800CFAB0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfab0_FUN_800cfab0.c`
/// - Caller: `0x800E48D0` (the `dSys` start-up, called from
///   [`crate::engine::startup::game_startup`]).
///
/// # Arguments
/// * `heap` - `r3`: the heap made current while the object is allocated.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates and initialises the save task, publishes it through
/// [`save_task_construct`], and resumes the OS thread.
///
/// # Safety
/// Must run once during engine start-up on the game thread.
///
/// # Confidence
/// high for the call order; `medium` for "thread at `task + 8`" (inferred from
/// the task constructor and the `OSResumeThread`-shaped call).
pub unsafe fn save_task_create(heap: u32) {
    // observed 0x800CFAC4: `0x8016E4F0` (makes a heap current, returns the
    // previous one) gets this function's own `r3`, which Ghidra drops.
    let lock = platform::call1(0x8016_E4F0, heap);
    let memory = platform::call1(0x802B_9210, 0x80);
    let mut task = 0usize;
    if memory != 0 {
        let current = platform::call1(0x801B_4B30, memory); // OSGetCurrentThread; r3 still holds `memory`
        let priority = platform::call1(0x801B_5F70, current);
        task = save_task_construct(memory as usize, priority.wrapping_sub(1), 0);
    }
    platform::call1(0x8016_E4F0, lock); // unlock
    platform::call1(0x801B_5860, platform::read_u32(task + 8));
}

// ===========================================================================
// Boot/save state steps.  These all read/write the state object at +0x78.
// ===========================================================================

/// Maps an SDK/NAND result code to the boot scene's state number.
///
/// The state object stores the mapped value at `+0x78`; `0` means "success,
/// keep going" and non-zero is an error state that the boot scene handles.
///
/// # Original
/// - Ghidra: `FUN_800cfb30` at `0x800CFB30` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfb30_FUN_800cfb30.c`
///
/// # Arguments
/// * `task` - state object.
/// * `result` - raw SDK result (`0`, `-2..-15`).
///
/// # Returns
/// Nothing; the mapped state is written to `task + 0x78`.
///
/// # Side effects
/// One `u32` store at `task + 0x78`.
///
/// # Safety
/// `task` must be writable.
///
/// # Confidence
/// high - the switch is fully visible.  The *names* of the error states are
/// `// unknown:`; only the numeric mapping is observed.
pub unsafe fn save_result_to_state(task: usize, result: u32) {
    let state: u32 = match result as i32 {
        -15 | -5 => 6, // 0xfffffff1 / 0xfffffffb
        -12 | -6 | 0 => 0, // 0xfffffff4 / 0xfffffffa / success
        -11 => 3,      // 0xfffffff5
        -9 => 2,       // 0xfffffff7
        -4 => 1,       // 0xfffffffc
        -3 | -2 => 4,  // 0xfffffffd / 0xfffffffe
        _ => 5,
    };
    platform::write_u32(task + 0x78, state);
}

/// Checks that both save files exist.
///
/// In plain English: ask the NAND API whether `wiimj2d.sav` exists, then whether
/// `banner.bin` exists; when both do, set the "ready" byte at `+0x7C`.
///
/// # Original
/// - Ghidra: `FUN_800cee90` at `0x800CEE90` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cee90_FUN_800cee90.c`
///
/// # Arguments
/// * `task` - state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801DAE70` twice; updates `+0x78` through
/// [`save_result_to_state`]; may write `+0x7C = 1`.
///
/// # Safety
/// `task` must be writable.
///
/// # Confidence
/// high - both path strings and the two-result count are explicit.
pub unsafe fn save_check_files(task: usize) {
    let mut status = crate::platform::GuestLocal::new( [0u8; 12]);
    let mut found = 0u32;

    let mut result = platform::call2(
        0x801D_AE70,
        STR_SAVE_FILE,
        status.as_mut_ptr() as u32,
    );
    save_result_to_state(task, result);

    if platform::read_u32(task + 0x78) == 0 {
        if result == 0 && status[0] == 1 {
            found = 1;
        }

        result = platform::call2(
            0x801D_AE70,
            STR_BANNER_FILE,
            status.as_mut_ptr() as u32,
        );
        save_result_to_state(task, result);

        if platform::read_u32(task + 0x78) == 0 {
            if result == 0 && status[0] == 1 {
                found += 1;
            }
            if found == 2 {
                platform::write_u8(task + 0x7C, 1);
            }
        }
    }
}

/// Checks NAND free space before creating the save file.
///
/// # Original
/// - Ghidra: `FUN_800cefe0` at `0x800CEFE0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cefe0_FUN_800cefe0.c`
///
/// # Arguments
/// * `task` - state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801DB140(3, 2, &out)`; maps the result; sets state `7` when the
/// low-space bit is set (`out & 5`) and state `8` when `out & 10` is set.
///
/// # Safety
/// `task` must be writable.
///
/// # Confidence
/// medium - the call and masks are observed; the meaning of `3`/`2` and of the
/// bit pairs is `// unknown:`.
pub unsafe fn save_check_nand_space(task: usize) {
    // Original local is `uint local_18[4]`, first word preset to -1.
    let mut info = crate::platform::GuestLocal::new( [0xFFFF_FFFFu32; 4]);
    let result = platform::call3(
        0x801D_B140,
        3,
        2,
        info.as_mut_ptr() as u32,
    );
    save_result_to_state(task, result);

    if platform::read_u32(task + 0x78) == 0 && result == 0 {
        if (info[0] & 5) == 0 {
            if (info[0] & 10) != 0 {
                platform::write_u32(task + 0x78, 8);
            }
        } else {
            platform::write_u32(task + 0x78, 7);
        }
    }
}

/// Reads `wiimj2d.sav` into the global save image.
///
/// In plain English: open the save, read it, decode it into `0x8035DCC0`, close
/// it, and on a size/format rejection fall through to the banner step.
///
/// # Original
/// - Ghidra: `FUN_800cf110` at `0x800CF110` (380 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cf110_FUN_800cf110.c`
///
/// # Arguments
/// * `task` - state object.
///
/// # Returns
/// `2` when the close/finish call itself failed, otherwise `1` or the result of
/// [`save_read_banner`].
///
/// # Side effects
/// Opens, reads and closes `wiimj2d.sav`; decodes 0x3FA0 bytes into
/// `0x8035DCC0`; updates `+0x78`.
///
/// # Safety
/// The global save buffer must be writable; this must be the only save
/// operation in flight.
///
/// # Confidence
/// high for the control flow; the `// unknown:` `0x801D9950` mode `2` is the
/// SDK's read mode.
pub unsafe fn save_read(task: usize) -> u32 {
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x90]); // original local auStack_98[144]

    // unknown: 0x3C is the SDK open-mode/argument passed to 0x801D84E0.
    let mut result = platform::call3(0x801D_84E0, STR_SAVE_FILE, 0x3C, 0);
    save_result_to_state(task, result);
    if platform::read_u32(task + 0x78) != 0 {
        return 1;
    }

    result = platform::call5(
        0x801D_9950,
        STR_SAVE_FILE,
        buffer.as_mut_ptr() as u32,
        2,
        0x8035_9CC0, // metadata block (DAT_80359cc0)
        0x4000,      // 16 KiB read buffer
    );
    save_result_to_state(task, result);

    if platform::read_u32(task + 0x78) != 0 {
        if platform::read_u32(task + 0x78) == 6 {
            let close = platform::call1(0x801D_9F60, buffer.as_mut_ptr() as u32);
            save_result_to_state(task, close);
        }
        return 1;
    }

    // Decode the file image into the global buffer.
    let decoded = platform::call3(
        0x801D_8AE0,
        buffer.as_mut_ptr() as u32,
        G_SAVE_BUFFER as u32,
        0x3FA0, // size of the save image
    ) as i32;

    if decoded < 0 {
        save_result_to_state(task, decoded as u32);
        if platform::read_u32(task + 0x78) != 0 {
            if platform::read_u32(task + 0x78) == 6 {
                let close = platform::call1(0x801D_9F60, buffer.as_mut_ptr() as u32);
                save_result_to_state(task, close);
                if platform::read_u32(task + 0x78) == 0 {
                    return 2;
                }
            }
            return 1;
        }
    }

    // Finish the read.
    let finished = platform::call1(0x801D_9D10, buffer.as_mut_ptr() as u32);
    save_result_to_state(task, finished);
    if platform::read_u32(task + 0x78) != 0 {
        return 1;
    }

    // Fall through to the banner read.
    save_read_banner(task)
}

/// Reads and validates the temporary banner file.
///
/// In plain English: open `/tmp/banner.bin`, read it, build the banner image,
/// then write it back in the format the save file expects.
///
/// # Original
/// - Ghidra: `FUN_800cf290` at `0x800CF290` (376 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cf290_FUN_800cf290.c`
/// - Called by [`save_read`] when the save read succeeds.
///
/// # Arguments
/// * `task` - state object.
///
/// # Returns
/// `1` on success, `0` when the final banner write left an error state.
///
/// # Side effects
/// Opens/reads/writes `/tmp/banner.bin`; builds banner data via
/// [`save_build_banner_buffer`]; updates `+0x78`.
///
/// # Safety
/// `task` must be writable; only one save operation may run.
///
/// # Confidence
/// medium - one error-path call lost its second argument in the decompile
/// (`FUN_800cfb30(param_1)`), so the error code is inferred as
/// the just-computed `0x72A0` mismatch value.
pub unsafe fn save_read_banner(task: usize) -> u32 {
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x90]);

    // unknown: same SDK open mode 0x3C as save_read.
    let mut result = platform::call3(0x801D_84E0, STR_BANNER_TMP, 0x3C, 0);
    save_result_to_state(task, result);
    if platform::read_u32(task + 0x78) != 0 {
        return 1;
    }

    result = platform::call3(
        0x801D_95B0,
        STR_BANNER_TMP,
        buffer.as_mut_ptr() as u32,
        2,
    );
    save_result_to_state(task, result);
    if platform::read_u32(task + 0x78) != 0 {
        return 1;
    }

    let built = save_build_banner_buffer(task, buffer.as_mut_ptr() as usize);
    if built != 0x72A0 {
        // Error path: Ghidra dropped r4 here; the
        // value still in r4 is the just-compared size.  `// partial:`
        save_result_to_state(task, built);
        return 1;
    }

    result = platform::call2(0x801D_9850, buffer.as_mut_ptr() as u32, 0x72A0); // banner block size
    save_result_to_state(task, result);
    if platform::read_u32(task + 0x78) != 0 {
        return 1;
    }

    // 16-word banner header, all zero.
    let mut header = crate::platform::GuestLocal::new( [0u32; 16]);
    result = platform::call1(0x801D_AAF0, header.as_mut_ptr() as u32);
    save_result_to_state(task, result);
    if platform::read_u32(task + 0x78) != 0 {
        return 1;
    }

    result = platform::call2(
        0x801D_8FD0,
        STR_BANNER_TMP,
        header.as_mut_ptr() as u32,
    );
    save_result_to_state(task, result);

    // `(-state | state) >> 31`: 1 when the final state is non-zero.
    (platform::read_u32(task + 0x78) != 0) as u32
}

/// Builds the save banner image in place.
///
/// In plain English: initialise the banner work area, load two model resources
/// (`save_banner` / `save_banner_US.bti`), copy the 0x6000-byte and 0x1200-byte
/// payloads, set header flags, and encode the 0x72A0-byte banner block into the
/// caller's scratch buffer.
///
/// # Original
/// - Ghidra: `FUN_800cf410` at `0x800CF410` (264 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cf410_FUN_800cf410.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800CF420`/`0x800CF504`.
///
/// # Arguments
/// * `_task` - state object; **not read** by the original body.
/// * `scratch` - the caller's 0x72A0-byte banner buffer (`r4` at entry; Ghidra
///   prints it as `extraout_r4` in the decode call).
///
/// # Returns
/// The value produced by `0x801D8AE0` (the 0x72A0 size on success); this is the
/// value [`save_read_banner`] compares against `0x72A0`.
///
/// # Side effects
/// * writes the banner header at `0x80361C60`;
/// * copies models into `0x80361D00` (0x6000) and `0x80367D00` (0x1200);
/// * ORs `2` into the low nibble of `0x80361C68`;
/// * encodes 0x72A0 bytes into `scratch`.
///
/// # Safety
/// `scratch` must be writable for 0x72A0 bytes.
///
/// # Confidence
/// medium - every store is visible, but Ghidra lost the argument list, so the
/// `scratch`/`r4` binding is `// inferred:` from the caller `0x800CF290`.
pub unsafe fn save_build_banner_buffer(_task: usize, scratch: usize) -> u32 {
    let a = platform::call2(0x800C_DC40, 0x15F91, 1); // unknown: image format id
    let b = platform::call2(0x800C_DC40, 0x15F91, 0);
    platform::call4(0x801D_AFA0, G_BANNER_WORK as u32, 0, a, b);

    let manager = platform::read_u32(G_RESOURCE_MANAGER);
    let model = platform::call3(
        0x800D_F180,
        manager + 4,
        STR_SAVE_BANNER,
        STR_SAVE_BANNER_BTI,
    );
    let data = model + platform::read_u32(model as usize + 0x1C);
    platform::call3(
        0x8000_4364,
        G_BANNER_IMAGE as u32,
        data,
        0x6000, // banner image payload size
    );

    let alt_name = platform::read_u32(G_BANNER_NAME_ALT);
    let icon = platform::call3(0x800D_F180, manager + 4, STR_SAVE_BANNER, alt_name);
    let icon_data = icon + platform::read_u32(icon as usize + 0x1C);
    platform::call3(
        0x8000_4364,
        G_BANNER_ICON as u32,
        icon_data,
        0x1200, // icon payload size
    );

    let flags = platform::read_u16(G_BANNER_HEADER_FLAGS);
    platform::write_u16(G_BANNER_HEADER_FLAGS, (flags & 0xFFF0) | 2); // format field 2

    let encoded = platform::call3(
        0x801D_8AE0,
        scratch as u32,
        G_BANNER_WORK as u32,
        0x72A0,
    );
    encoded
}

/// Verifies the save file against the global image.
///
/// In plain English: open the save, check its size is 0x3FA0, decode it, compare
/// the decode result with the global image, then compare the four-byte format
/// stamp and the per-slot checksums.
///
/// # Original
/// - Ghidra: `FUN_800cf590` at `0x800CF590` (644 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cf590_FUN_800cf590.c`
///
/// # Arguments
/// * `task` - state object.
///
/// # Returns
/// `2` if the final close failed, `1` for most outcomes, `0` when the slot
/// comparison found a mismatch.
///
/// # Side effects
/// Opens/reads/closes `wiimj2d.sav`; decodes into `0x8035DCC0`; may set state
/// `6`; calls [`save_compare_slots`].
///
/// # Safety
/// `task` must be writable; only one save operation may run.
///
/// # Confidence
/// high for the control flow; `medium` for the stamp/checksum meaning
/// (`// inferred:` format stamp).
pub unsafe fn save_verify(task: usize) -> u32 {
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x90]);
    let mut size = crate::platform::GuestLocal::<i32>::new( 0);

    let mut result = platform::call5(
        0x801D_9950,
        STR_SAVE_FILE,
        buffer.as_mut_ptr() as u32,
        1,
        0x8035_9CC0,
        0x4000,
    );
    save_result_to_state(task, result);

    if platform::read_u32(task + 0x78) != 0 {
        if platform::read_u32(task + 0x78) == 6 {
            let close = platform::call1(0x801D_9F60, buffer.as_mut_ptr() as u32);
            save_result_to_state(task, close);
        }
        return 1;
    }

    result = platform::call2(
        0x801D_9040,
        buffer.as_mut_ptr() as u32,
        (size.as_mut_ptr() as *mut i32) as u32,
    );
    save_result_to_state(task, result);

    if platform::read_u32(task + 0x78) != 0 {
        if platform::read_u32(task + 0x78) == 6 {
            let close = platform::call1(0x801D_9F60, buffer.as_mut_ptr() as u32);
            save_result_to_state(task, close);
        }
        return 1;
    }

    if *size == 0x3FA0 {
        let compared = platform::call3(
            0x801D_89F0,
            buffer.as_mut_ptr() as u32,
            G_SAVE_BUFFER as u32,
            0x3FA0,
        ) as i32;

        if compared < 0 {
            save_result_to_state(task, compared as u32);
            if platform::read_u32(task + 0x78) != 0 {
                if platform::read_u32(task + 0x78) == 6 {
                    let close = platform::call1(0x801D_9F60, buffer.as_mut_ptr() as u32);
                    save_result_to_state(task, close);
                    if platform::read_u32(task + 0x78) == 0 {
                        return 2;
                    }
                }
                return 1;
            }
        }

        let finished = platform::call1(0x801D_9D10, buffer.as_mut_ptr() as u32);
        save_result_to_state(task, finished);
        if platform::read_u32(task + 0x78) != 0 {
            return 1;
        }

        // Four-byte format stamp.
        let stamp_a = platform::read_u8(G_SAVE_STAMP);
        let stamp_b = platform::read_u8(G_SAVE_STAMP + 1);
        let stamp_c = platform::read_u8(G_SAVE_STAMP + 2);
        let stamp_d = platform::read_u8(G_SAVE_STAMP + 3);
        let save_a = platform::read_u8(G_SAVE_BUFFER);
        let save_b = platform::read_u8(G_SAVE_BUFFER + 1);
        let save_c = platform::read_u8(G_SAVE_BUFFER + 2);
        let save_d = platform::read_u8(G_SAVE_BUFFER + 3);

        if save_a == stamp_a && save_b == stamp_b && save_c == stamp_c {
            if save_d == stamp_d {
                let same = save_compare_slots();
                if same == 0 {
                    platform::write_u32(task + 0x78, 6);
                    return 1;
                }
                return 0;
            }
            platform::write_u32(task + 0x78, 6);
            return 1;
        }
        platform::write_u32(task + 0x78, 6);
        return 1;
    }

    // Wrong size.
    let finished = platform::call1(0x801D_9D10, buffer.as_mut_ptr() as u32);
    save_result_to_state(task, finished);
    if platform::read_u32(task + 0x78) == 0 {
        platform::write_u32(task + 0x78, 6);
    }
    1
}

/// Compares the three save slots against the checksums embedded in the image.
///
/// # Original
/// - Ghidra: `FUN_800cf820` at `0x800CF820` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cf820_FUN_800cf820.c`
/// - Called by [`save_verify`] when the size is `0x3FA0`.
///
/// # Arguments
/// None; it reads the global `0x8035DCC0` image.
///
/// # Returns
/// `1` when the header checksum and all six slot checksums match, `0` otherwise.
///
/// # Side effects
/// Only reads and calls the checksum function `0x8015F130` (the
/// `thunk_FUN_801b8620` wrapper around `0x801B8620`).
///
/// # Safety
/// The global save image must be initialised.
///
/// # Confidence
/// high - the layout is proven by [`save_task_construct`]:
/// `+0x000` header (0x6A0), `+0x6A0` and `+0x2320` two arrays of three
/// 0x980-byte records, each with a 0x97C-byte payload and a `u32` checksum.
pub unsafe fn save_compare_slots() -> u32 {
    let base = G_SAVE_BUFFER;

    // Header checksum: +4 for 0x698 bytes, stored at +0x69C.
    let header_checksum = platform::call2(0x8015_F130, (base + 4) as u32, 0x698); // thunk_FUN_801b8620
    if header_checksum != platform::read_u32(base + 0x69C) {
        return 0;
    }

    let mut index = 0usize;
    while index < 3 {
        let offset = index * 0x980;
        let a = platform::call2(
            0x8015_F130,
            (base + 0x6A0 + offset) as u32,
            0x97C,
        );
        if a != platform::read_u32(base + 0x101C + offset) {
            return 0;
        }

        let b = platform::call2(
            0x8015_F130,
            (base + 0x2320 + offset) as u32,
            0x97C,
        );
        if b != platform::read_u32(base + 0x2C9C + offset) {
            return 0;
        }
        index += 1;
    }
    1
}

/// Deletes the save and banner files.
///
/// # Original
/// - Ghidra: `FUN_800cf960` at `0x800CF960` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cf960_FUN_800cf960.c`
///
/// # Arguments
/// * `task` - state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801D87E0` for `banner.bin` and, if the first delete did not set an
/// error state, for `wiimj2d.sav`; updates `+0x78`.
///
/// # Safety
/// `task` must be writable.
///
/// # Confidence
/// high - both path strings are explicit.
pub unsafe fn save_delete_files(task: usize) {
    let mut result = platform::call1(0x801D_87E0, STR_BANNER_FILE);
    save_result_to_state(task, result);
    if platform::read_u32(task + 0x78) == 0 {
        result = platform::call1(0x801D_87E0, STR_SAVE_FILE);
        save_result_to_state(task, result);
    }
}
}

