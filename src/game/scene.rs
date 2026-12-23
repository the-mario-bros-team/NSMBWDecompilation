//! # Scene and state framework
//!
//! This module is the semantic home for the engine's **scene lifecycle** and for
//! the **boot/save state steps** that run before the title screen.  Everything
//! here was read from the uncovered `main.dol` band `0x800C0000..0x80100000`.
//!
//! ## What is in this file
//!
//! There are two clusters, both owned by `game::scene`:
//!
//! | addresses | size | role |
//! |---|---|---|
//! | `0x800E1840..0x800E1F68` | 14 functions, 1,424 bytes | base scene object (construct/destroy/finished/update), the scene-transition globals (`request -> commit -> construct next`), the lifecycle helpers (`0x800E1D20..0x800E1DD0`) and the scene sound dispatch (`0x800E2220`, `0x800E2340`) |
//! | `0x800CEC10..0x800CFB30` (last function ends `0x800CFBA8`) | 17 functions, 3,632 bytes | the boot/save worker: a task object, a NAND request hand-off, and the save-file state steps `check -> space -> read/write -> verify -> delete` plus the two save-record helpers at `0x800E1840`/`0x800E1940` |
//!
//! The four functions at `0x800C9F10..0x800C9F90` (`game_startup`, `frame_loop`,
//! `game_main`, `start_main_thread`) belong to [`crate::engine::startup`] and are
//! deliberately **not** duplicated here.
//!
//! ## Why it exists
//!
//! `docs/ENGINE_STARTUP.md` ends the boot story at "the game thread runs one
//! frame forever".  That frame body calls a scene update
//! (`FUN_8015F620(r13-0x55E0, 0)`), and the boot scene
//! (`dScBoot_c`, `0x8015DDD0`) drives the NAND/save steps that are translated
//! here.  Without this module the boot-to-title flow stops at a call address.
//!
//! ## Start here
//!
//! 1. [`scene_request`] - ask for a scene id; this is the public transition
//!    entry point used by gameplay code (`0x800BB780`, `0x801017D0`,
//!    `0x80102260`, `0x80102690`).
//! 2. [`scene_transition_step`] - runs once per frame while a requested scene
//!    is waiting to be constructed.
//! 3. [`scene_base_update`] - the base scene's per-frame update; when its state
//!    table returns `2` the scene is finished.
//!
//! For the boot path start at [`save_task_create`], then read
//! [`save_task_wait_and_start`] and [`save_check_files`].
//!
//! ## State-table layout (observed, framework not owned here)
//!
//! `0x8015F620` is the engine's generic state-table runner.  It is called by
//! [`scene_base_update`] and by the frame loop, but it lives outside this band,
//! so it is called by address and not translated:
//!
//! ```text
//! +0x00  u32  state handler table (array of function pointers)
//! +0x04  u16  state count
//! +0x06  u16  current state index
//! ```
//!
//! The runner calls `table[current](arg)`.  A handler returns `1` to advance to
//! the next state and `2` when the whole chain is finished; any other value is
//! returned to the caller.  This is `// observed:` from `8015f620_FUN_8015f620.c`
//! and from the `FUN_8015F600` initialiser (`*table`, `count`, `index = 0`).
//!
//! ## Dependencies
//!
//! * [`crate::platform`] - big-endian volatile loads/stores and indirect calls.
//! * OS/NW4R, called by absolute address, **not** translated here:
//!   `0x801B4B30` current thread, `0x801B5F70` base priority,
//!   `0x801B5860` resume thread, `0x801B3080` queue count,
//!   `0x801B2F40` queue reset, `0x801B2E20`/`0x801B3140` task sync objects,
//!   `0x8015F130` checksum (thunk of `0x801B8620`),
//!   `0x8016E4F0`/`0x802B9210` allocator lock/alloc,
//!   `0x802BA3B0` task constructor, `0x802DCD74` task factory.
//! * NAND/save helpers, called by absolute address, **not** translated here:
//!   `0x801D84E0` open, `0x801D9950` read, `0x801D9F60` close,
//!   `0x801D8AE0` decode, `0x801D9D10` finish, `0x801D9040` size,
//!   `0x801D89F0` compare, `0x801DAE70` file check, `0x801DB140` space check,
//!   `0x801D87E0` delete, `0x801DAA...` banner helpers.
//! * Scene helpers: `0x8015F620` state runner, `0x8006C6C0` request validation
//!   (thunk of `0x80162B20`), `0x80162A20`/`0x80162510` scene flags,
//!   `0x8006A620` global scene id, `0x8006C420`/`0x8006C490`/`0x8006C540`/
//!   `0x8006C5C0` base object.
//!
//! ## Register baseline (why `r13` addresses are absolute here)
//!
//! `0x800041C0` (`__init_registers`) sets:
//!
//! * `r13 = 0x8042F680` - the small-data base; every `r13-offset` below is
//!   resolved against it (see [`SDA_BASE`]).
//! * `r2 = 0x80433080` - the second small-data base.  None of the functions in
//!   this file read `r2`; the neighbouring float-only helpers that do are out of
//!   scope.
//!
//! ## Glossary (first use)
//!
//! * **DOL** - the Wii executable container (`sys/main.dol`); image base
//!   `0x80004000`, so all addresses here are virtual image addresses.
//! * **scene** - one top-level game state (boot, title, world map, course).
//! * **state table** - the `u32 table + u16 count + u16 index` record described
//!   above; each entry is a callback.
//! * **NAND** - the Wii's internal flash, reached through the SDK save-file API.
//! * **MEM1/MEM2** - the Wii's two RAM regions; the save buffer is in BSS in
//!   MEM1 (`0x8035DCC0`).
//! * **r13 / SDA** - see the register baseline above.
//!
//! ## Confidence summary
//!
//! 31 functions, all `translated`.  The three entries that were `partial` after
//! wave 242 (`0x800CF410`, `0x800CF290`, `0x800E19B0`) were settled by reading
//! the dropped operands out of the instruction stream: the preserved `r4`, the
//! error-path `r4 = r3`, and the two helper receivers (`this` and `0x8031AFC0`).
//! All call targets and all observable stores are represented; names are
//! descriptive where the strings/call sites prove the role, and stay
//! `fn_...`-style by address where they do not.
//!
//! The `0x800E1840`/`0x800E1940` pair and the five `0x800E1D20..0x800E2340`
//! helpers were added in the wave-7 pass; see
//! `docs/COVERAGE_WAVE7_SCENE.md` for the per-function table and the open
//! questions (`extraout_r4` on `0x800E1840`, the no-argument vtable/fade calls).

pub(crate) use crate::platform;
use crate::game::layouts::DNandThread;

/// `OSTryLockMutex`.
const OS_TRY_LOCK_MUTEX: usize = 0x801B_3080;
/// `OSUnlockMutex`.
const OS_UNLOCK_MUTEX: usize = 0x801B_2F40;
/// `OSSignalCond`.
const OS_SIGNAL_COND: usize = 0x801B_3230;

/// Small-data anchor: `r13` at the game entry.
///
/// `0x800041C0` loads `0x8042F680` into `r13`; every SDA global in this file is
/// resolved as `SDA_BASE - displacement`.
///
/// # Original
/// - Ghidra: `FUN_800041c0` at `0x800041C0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800041c0_FUN_800041c0.c`
/// - Observed: `0x80004244 lis r13,0x8042` / `0x80004248 ori r13,r13,0xF680`
pub const SDA_BASE: usize = 0x8042_F680;

// ---------------------------------------------------------------------------
// Scene-transition globals (`r13 - 0x6F50 .. r13 - 0x6F44`).
// ---------------------------------------------------------------------------

/// Current scene id (`r13 - 0x6F50` = `0x80428730`), `u16`.
///
/// `0x2EE` is the "no scene / transition slot free" sentinel: [`scene_request`]
/// only accepts a new id while this word is `0x2EE`, and
/// [`scene_transition_step`] swaps the requested id in and stores `0x2EE` back
/// once the scene object exists.
pub(crate) const G_SCENE_CURRENT: usize = SDA_BASE - 0x6F50;

/// Previous scene id (`r13 - 0x6F4E` = `0x80428732`), `u16`.
pub(crate) const G_SCENE_PREVIOUS: usize = SDA_BASE - 0x6F4E;

/// Scene id before the previous one (`r13 - 0x6F4C` = `0x80428734`), `u16`.
pub(crate) const G_SCENE_OLDER: usize = SDA_BASE - 0x6F4C;

/// One-byte "transition in progress / already swapped" flag
/// (`r13 - 0x6F4A` = `0x80428736`).
pub(crate) const G_SCENE_TRANSITION_FLAG: usize = SDA_BASE - 0x6F4A;

/// Auxiliary id A (`r13 - 0x6F48` = `0x80428738`), `u16`.
///
/// Consumed by [`scene_base_update`] when the scene reports finished,
/// together with [`G_SCENE_PREVIOUS`].  `// inferred:` a fade-out scene id;
/// the only caller found in the export, `0x8015C4C0`, writes `0x1E` (30) here.
pub(crate) const G_SCENE_AUX_A: usize = SDA_BASE - 0x6F48;

/// Auxiliary id B (`r13 - 0x6F46` = `0x8042873A`), `u16`.
///
/// Consumed by [`scene_base_update`] on the alternate branch.  `// inferred:`
/// fade duration/id paired with [`G_SCENE_AUX_A`].
pub(crate) const G_SCENE_AUX_B: usize = SDA_BASE - 0x6F46;

/// "A scene has finished" flag (`r13 - 0x6F44` = `0x8042873C`), byte.
pub(crate) const G_SCENE_FINISHED_FLAG: usize = SDA_BASE - 0x6F44;

/// Last argument passed to [`scene_request`] (`r13 - 0x5638` = `0x8042A048`).
pub(crate) const G_SCENE_ARGUMENT: usize = SDA_BASE - 0x5638;

/// Scene-manager singleton pointer (`r13 - 0x5240` = `0x8042A440`).
///
/// The pointee's first word is its vtable; `vtable + 0x10` is the no-argument
/// query used by [`scene_base_update`].
pub(crate) const G_SCENE_MANAGER_PTR: usize = SDA_BASE - 0x5240;

/// Special-case flag (`r13 - 0x5463` = `0x8042A21D`), byte.
///
/// Set when leaving scene `5` for any other scene; `// unknown:` consumer.
pub(crate) const G_SCENE_LEAVE_FIVE_FLAG: usize = SDA_BASE - 0x5463;

/// Scene reference/count word (`r13 - 0x53A0` = `0x8042A2E0`), `s32`.
pub(crate) const G_SCENE_REFCOUNT: usize = SDA_BASE - 0x53A0;

/// Bytes cleared by [`scene_base_construct`] (`r13 - 0x5787`,
/// `r13 - 0x5988..0x5985`).
pub(crate) const G_SCENE_FLAG_5787: usize = SDA_BASE - 0x5787; // 0x80429EF9
pub(crate) const G_SCENE_FLAG_5988: usize = SDA_BASE - 0x5988; // 0x80429CF8

/// `dScBoot_c`'s base-object vtable installed at `this + 0x60`.
///
/// `// observed:` `0x8015C130` calls [`scene_base_construct`] and immediately
/// overwrites this slot with its derived vtable, which proves the base layout.
pub(crate) const VTABLE_BASE_SCENE: u32 = 0x8031_AFC0;

// ---------------------------------------------------------------------------
// Boot/save object globals.
// ---------------------------------------------------------------------------

/// Current save-task object (`r13 - 0x56C8` = `0x80429FB8`).
pub(crate) const G_SAVE_TASK: usize = SDA_BASE - 0x56C8;

/// Source save manager (`r13 - 0x5640` = `0x8042A040`).
///
/// [`save_task_construct`] copies its `+0x20` header and two arrays of three
/// 0x980-byte records out of it.
pub(crate) const G_SAVE_SOURCE: usize = SDA_BASE - 0x5640;

/// Resource manager pointer (`r13 - 0x5648` = `0x8042A038`); the archive handle
/// is `*(ptr) + 4`.
pub(crate) const G_RESOURCE_MANAGER: usize = SDA_BASE - 0x5648;

/// Save-manager value published by [`save_manager_init`]
/// (`r13 - 0x59C0` = `0x80429CC0`).
///
/// `0x800CE110` returns it and the init routine stores it once.  `// unknown:`
/// the producer's role; it is not read anywhere in this band.
pub(crate) const G_SAVE_MANAGER_STATE: usize = SDA_BASE - 0x59C0;

/// Five 0x10-byte lookup tables filled by [`save_manager_init`].
///
/// `// observed:` the loop writes four entries into each table; the first is a
/// word array indexed by the *record* index (`0x800CE070`, `stwx` at
/// `slot * 4`), the other four are word arrays indexed by the loop counter.
pub(crate) const SAVE_TABLE_SLOT_ORDER: usize = 0x8035_4E60;
pub(crate) const SAVE_TABLE_A: usize = 0x8035_4E70;
pub(crate) const SAVE_TABLE_B: usize = 0x8035_4E80;
pub(crate) const SAVE_TABLE_C: usize = 0x8035_4E90;
pub(crate) const SAVE_TABLE_D: usize = 0x8035_4EA0;

/// Scene/sound helper tables (`DAT_802f2f08`, `0x802f2f30`, `0x802f2f58`,
/// `0x802f2f80`).
///
/// Each is indexed by a small scene/sound id; the values are `// unknown:`
/// engine ids forwarded to `0x800B3540`/`0x80060690`.
pub(crate) const SOUND_TABLE_CUE: usize = 0x802F_2F08;
pub(crate) const SOUND_TABLE_SMALL: usize = 0x802F_2F30;
pub(crate) const SOUND_TABLE_REVERB: usize = 0x802F_2F58;
pub(crate) const SOUND_TABLE_CUE_B: usize = 0x802F_2F80;

/// Third banner-name pointer (`r13 - 0x7A18` = `0x80427C68`).
pub(crate) const G_BANNER_NAME_ALT: usize = SDA_BASE - 0x7A18;

/// Byte used by the save-file check (`r13 - 0x7A14..0x7A11` =
/// `0x80427C6C..0x80427C6F`).
///
/// `// unknown:` `0x800CF590` compares these four bytes against the first four
/// bytes of the save buffer, so they are probably a format/version stamp.
pub(crate) const G_SAVE_STAMP: usize = SDA_BASE - 0x7A14;

/// Global 0x3FA0-byte save file image in BSS.
pub(crate) const G_SAVE_BUFFER: usize = 0x8035_DCC0;

/// Banner staging area used by [`save_build_banner_buffer`].
pub(crate) const G_BANNER_WORK: usize = 0x8036_1C60;

/// First banner image destination inside [`G_BANNER_WORK`] (`+0xA0`).
pub(crate) const G_BANNER_IMAGE: usize = 0x8036_1D00;

/// Second banner image destination (`DAT_80367D00`).
pub(crate) const G_BANNER_ICON: usize = 0x8036_7D00;

/// Header field `+0x08` of [`G_BANNER_WORK`] (`DAT_80361C68`).
pub(crate) const G_BANNER_HEADER_FLAGS: usize = 0x8036_1C68;

/// Save-file path strings already in the image.
pub(crate) const STR_SAVE_FILE: u32 = 0x802F_118C; // "wiimj2d.sav"
pub(crate) const STR_BANNER_FILE: u32 = 0x802F_1180; // "banner.bin"
pub(crate) const STR_BANNER_TMP: u32 = 0x802F_1170; // "/tmp/banner.bin"
pub(crate) const STR_SAVE_BANNER: u32 = 0x8031_79E4; // "save_banner"
pub(crate) const STR_SAVE_BANNER_BTI: u32 = 0x8031_79D0; // "save_banner_US.bti"

// ---------------------------------------------------------------------------
// Local signature helper.
//
// `crate::platform` exposes returning variants for 1..7 arguments, but not a
// zero-argument function that returns a value.  The task/allocator locks and
// the base-object queries below return `u32`, so they need one.
// ---------------------------------------------------------------------------

/// Calls a PowerPC function with no arguments and returns its `r3`.
///
/// # Original
/// Not present in the binary: local signature helper for the no-argument
/// calls whose Ghidra prototypes return a value, e.g. `FUN_802B9170` (task
/// allocator lock) at `0x800CFAB0` and `FUN_8006C540` at `0x800E1AA0`.
///
/// # Arguments
/// * `addr` - virtual address of the callee.
///
/// # Returns
/// The callee's `r3`.
///
/// # Side effects
/// Whatever the callee does.
///
/// # Safety
/// `addr` must point at a PowerPC function with this ABI and the caller must be
/// on a PowerPC target.
///
/// # Confidence
/// high - mechanical wrapper, same pattern as `crate::platform::call0`.
#[inline]
pub(crate) unsafe fn call0_ret(addr: usize) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn() -> u32);
    f()
}

// ---------------------------------------------------------------------------
// 0x800CEF70 / 0x800CF520 / 0x800CF8F0 - save-operation selectors
//
// Three identical selectors driven by the worker-side tail stubs
// `0x8015D460`, `0x800E1680` and `0x800180E0`, which load the global save task
// (`0x80429FB8`) and branch here. Each resets the error word `+0x78`, sets the
// operation word `+0x74`, drains the request queue at `+0x54` and resumes the
// worker at `+0x6C`; the value is `1` only when a request was queued.
//
// The operation word is read by the worker dispatcher `0x800CF9D0`, whose arms
// are `1 -> 0x800CEE90` ([`save_check_files`]), `2 -> 0x800CEFE0`
// ([`save_check_nand_space`]), `3 -> 0x800CF960`, `4 -> 0x800CF110`
// ([`save_read`]), `5 -> 0x800CF590` ([`save_verify`]) and
// `6 -> 0x800CFA88` (finish).
// ---------------------------------------------------------------------------

/// Selects save operation `2` (the NAND-space check).
///
/// In plain English: when the task's queue at `+0x54` is non-empty, clear the
/// error word, mark operation `2`, drain the queue and resume the worker.
///
/// # Original (untabled)
/// - Ghidra: none - no functions.tsv row for 0x800CEF70.
/// - Extent: `0x800CEF70..0x800CEFDC` (108 bytes, 25 instructions), ending at
///   the `blr` at `0x800CEFD8`; one zero word follows at `0x800CEFDC` and the
///   next prologue is at `0x800CEFE0`.
/// - Reach: the four-byte main-image tail branch `b 0x800CEF70` at
///   `0x8015D464` (`lwz r3,-0x56C8(r13)` immediately before it); no data word
///   names it.
/// - Table: none.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `mr r31,r3`;
///   `addi r3,r3,0x54`; `bl 0x801B3080`; `neg r0,r3`; `or r0,r0,r3`;
///   `rlwinm. r0,r0,1,31,31`; `bc 12,2` (`bt cr0.eq`) to the `li r3,0` exit;
///   `li r3,0`; `li r0,2`; `stw r3,0x78(r31)`; `addi r3,r31,0x54`;
///   `stw r0,0x74(r31)`; `bl 0x801B2F40`; `addi r3,r31,0x6C`;
///   `bl 0x801B3230`; `li r3,1`; `b`; the other arm `li r3,0`; epilogue;
///   `4E800020 bclr 20,0` (blr).
/// - Polarity: `neg`/`or`/`rlwinm ...,1,31,31` is the unsigned non-zero idiom
///   `(x | -x) >> 31`, and `4182002C` is `bt cr0.eq` - so a **zero** queue
///   result takes the `return 0` arm and a non-zero queue takes the work arm.
///
/// # Arguments
/// - `task`: the global save task (`0x80429FB8`).
///
/// # Returns
/// `1` when a request was queued and operation `2` was armed, else `0`.
///
/// # Side effects
/// Writes `+0x74`/`+0x78`, drains `+0x54` and resumes the worker at `+0x6C`.
///
/// # Safety
/// `task` must be the live save task; `+0x54` and `+0x6C` must be live
/// synchronisation objects.
///
/// # Confidence
/// high - the queue test, both stores and the two sync calls are literal; the
/// operation number is the dispatcher's arm index.
pub unsafe fn queue_nand_space_check_800cef70(task: usize) -> u32 {
    let thread = DNandThread::at(task);
    if platform::call1(OS_TRY_LOCK_MUTEX, thread.mutex_addr()) == 0 {
        return 0;
    }
    thread.set_nand_error(ERROR_NONE);
    thread.set_command(CMD_SPACE_CHECK);
    platform::call1(OS_UNLOCK_MUTEX, thread.mutex_addr());
    platform::call1(OS_SIGNAL_COND, thread.cond_addr());
    1
}

/// Selects save operation `5` (the verification step).
///
/// The byte-for-byte twin of [`queue_nand_space_check_800cef70`] with operation `5`, whose handler
/// is `0x800CF590` ([`save_verify`]).
///
/// # Original (untabled)
/// - Ghidra: none - no functions.tsv row for 0x800CF520.
/// - Extent: `0x800CF520..0x800CF58C` (108 bytes, 25 instructions), ending at
///   the `blr` at `0x800CF588`; one zero word follows at `0x800CF58C` and the
///   next prologue is at `0x800CF590`.
/// - Reach: the four-byte main-image tail branch `b 0x800CF520` at
///   `0x800E1684` (preceded by `lwz r3,-0x56C8(r13)`); no data word names it.
/// - Table: none.
/// - Observed: the body of [`queue_nand_space_check_800cef70`] with `li r0,5` instead of `li r0,2`
///   (the compare at `0x800CF544`, the `bt cr0.eq` exit at `0x800CF548` and the
///   two sync calls are identical).
/// - Polarity: identical to [`queue_nand_space_check_800cef70`] - a zero queue result returns `0`.
///
/// # Arguments
/// - `task`: the global save task (`0x80429FB8`).
///
/// # Returns
/// `1` when a request was queued and operation `5` was armed, else `0`.
///
/// # Side effects
/// Writes `+0x74`/`+0x78`, drains `+0x54` and resumes the worker at `+0x6C`.
///
/// # Safety
/// Same contract as [`queue_nand_space_check_800cef70`].
///
/// # Confidence
/// high - identical structure to [`queue_nand_space_check_800cef70`], operation number aside.
pub unsafe fn queue_nand_load_command_800cf520(task: usize) -> u32 {
    let thread = DNandThread::at(task);
    if platform::call1(OS_TRY_LOCK_MUTEX, thread.mutex_addr()) == 0 {
        return 0;
    }
    thread.set_nand_error(ERROR_NONE);
    thread.set_command(CMD_LOAD);
    platform::call1(OS_UNLOCK_MUTEX, thread.mutex_addr());
    platform::call1(OS_SIGNAL_COND, thread.cond_addr());
    1
}

/// Selects save operation `3` (the `0x800CF960` reporting arm).
///
/// The third copy of [`queue_nand_space_check_800cef70`], with operation `3`, whose handler is
/// `0x800CF960` (it reports through `0x800CFB30`).
///
/// # Original (untabled)
/// - Ghidra: none - no functions.tsv row for 0x800CF8F0.
/// - Extent: `0x800CF8F0..0x800CF95C` (108 bytes, 25 instructions), ending at
///   the `blr` at `0x800CF958`; one zero word follows at `0x800CF95C` and the
///   next prologue is at `0x800CF960`.
/// - Reach: the four-byte main-image tail branch `b 0x800CF8F0` at
///   `0x800180E4` (preceded by `lwz r3,-0x56C8(r13)`); no data word names it.
/// - Table: none.
/// - Observed: the body of [`queue_nand_space_check_800cef70`] with `li r0,3` instead of `li r0,2`.
/// - Polarity: identical to [`queue_nand_space_check_800cef70`] - a zero queue result returns `0`.
///
/// # Arguments
/// - `task`: the global save task (`0x80429FB8`).
///
/// # Returns
/// `1` when a request was queued and operation `3` was armed, else `0`.
///
/// # Side effects
/// Writes `+0x74`/`+0x78`, drains `+0x54` and resumes the worker at `+0x6C`.
///
/// # Safety
/// Same contract as [`queue_nand_space_check_800cef70`].
///
/// # Confidence
/// high - identical structure to [`queue_nand_space_check_800cef70`], operation number aside.
pub unsafe fn queue_nand_delete_command_800cf8f0(task: usize) -> u32 {
    let thread = DNandThread::at(task);
    if platform::call1(OS_TRY_LOCK_MUTEX, thread.mutex_addr()) == 0 {
        return 0;
    }
    thread.set_nand_error(ERROR_NONE);
    thread.set_command(CMD_DELETE);
    platform::call1(OS_UNLOCK_MUTEX, thread.mutex_addr());
    platform::call1(OS_SIGNAL_COND, thread.cond_addr());
    1
}

/// Calls the scene manager's no-argument query at `vtable + 0x10`.
///
/// # Original
/// Not present in the binary: local model of the indirect call repeated at
/// `0x800E1BE0` (`(**(code **)(**(int **)(r13-0x5240) + 0x10))()`).
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `0x8042A440` must hold a live scene-manager pointer.
///
/// # Confidence
/// medium - the double dereference is observed; whether the callee takes the
/// manager as `r3` is not visible (`// unknown:`).
#[inline]
pub(crate) unsafe fn scene_manager_query() -> u32 {
    let manager = platform::read_u32(G_SCENE_MANAGER_PTR) as usize;
    let vtable = platform::read_u32(manager) as usize;
    // `this` = the manager in r3 (0x800E1C38: `lwz r3,-0x5240(r13)`).
    platform::call1(platform::read_u32(vtable + 0x10) as usize, manager as u32)
}


// ===========================================================================
// Wave 277 lane E (`_E277`) - gap batch 7, scene-band body
// ===========================================================================
//
// One untabled gap body from the wave-266 candidate set, re-verified against
// `work/dol/main.elf` with the current documented extents. Selection:
// `work/wave277/e_pick.mjs`; ELF re-walk and disassembly: `e_verify.mjs` and
// `e_verify_rest.txt`.

/// Releases a task's factory allocation (third release slot of the array).
///
/// Same body as [`save_task_release`] (`0x800CED70`, which this file already
/// documents). `0x800CED30` is the third 12-byte `{code, 0, 0}` descriptor of
/// the array at `0x80317A44`; the entries are `0x800CFBC0`, `0x800CED70`,
/// `0x800CED30` and `0x800D09D0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800CED30`.
/// - Extent: `0x800CED30..0x800CED70` (64 bytes, 15 instructions), ending at
///   the `blr` at `0x800CED6C`; two zero words precede it at
///   `0x800CED28..0x800CED30` and [`save_task_release`] starts at `0x800CED70`.
/// - Reach: no `b` or `bl` in the executable segments targets it. The one data
///   word naming it, `0x80317A5C`, is a descriptor word (`{code, 0, 0}`), not a
///   pointer-run interior.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpi cr0,0,r3,0`;
///   `stw r0,0x14(r1)`; `stw r31,0x0C(r1)`; `mr r31,r3`;
///   `bc 12,2,+0x10` (beq); `cmpi cr0,0,r4,0`; `bc 4,1,+0x08` (ble);
///   `bl 0x802B9280`; `mr r3,r31`; `lwz r31,0x0C(r1)`; `lwz r0,0x14(r1)`;
///   `mtlr r0`; `addi r1,r1,0x10`; `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `task`: task pointer; `0` is accepted and returns immediately.
/// - `free`: `>0` asks `0x802B9280` to free the block.
///
/// # Returns
/// `task`, so the caller can chain the release.
///
/// # Side effects
/// Possible `0x802B9280(task)` free.
///
/// # Safety
/// `task` must be a live task or `0`.
///
/// # Confidence
/// high - the body is byte-identical to [`save_task_release`] apart from the
/// `bl` displacement, and the descriptor slot proves the release role.
pub unsafe fn free_task_factory_allocation_when_flagged_800ced30(task: usize, free: i32) -> usize {
    if task != 0 && free > 0 {
        platform::call1(0x802B_9280, task as u32);
    }
    task
}

// ---------------------------------------------------------------------------
// Wave 281 lane B - the `dScene_c` base slots of the `dScBoot_c` vtable
// (`_B281`)
//
// `0x80328180` is the `dScBoot_c` primary vtable installed at `+0x60` by
// `dsc_boot_construct` (`0x8015C130`). Slots 2, 4, 5 and 11 of that table still
// point at the base scene table `0x8031AFC0`, and those base bodies were the
// four open words in the wave-281 census of `0x80328188`. They are translated
// here, next to the rest of the `0x800E18xx..0x800E1Fxx` scene cluster.
// ---------------------------------------------------------------------------

/// `r13 - 0x6F4A` -> `0x80428736`: scene byte cleared by [`detach_scene_stage_banks_800e1b80`].
///
/// It sits two bytes below the finished flag (`0x8042873C`); `// inferred:` it
/// is a second scene-state latch because the same block is cleared by the base
/// scene's teardown path.
pub(crate) const G_SCENE_FLAG_6F4A: usize = SDA_BASE - 0x6F4A;

/// Prepares the scene banks and enters the stage-bank transition.
///
/// In plain English: when the caller passes mode `2`, cancel the current fade,
/// build the scene's three effect objects and create scene resource `0x2ED`
/// with `this` as owner; every mode then forwards to `0x8006C570`, which is a
/// tail jump to the stage-bank transition `0x80161DA0`.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row and no export file for
///   `0x800E1AE0`; the body was read from `work/dol/main.elf`.
/// - Extent: `0x800E1AE0..0x800E1B48` (104 bytes, 26 instructions), ending at
///   the `blr` at `0x800E1B44`. The preceding word at `0x800E1ADC` is zero and
///   `0x800E1AD0..0x800E1AD8` is the previous function's epilogue.
/// - Table: `0x80328188` slot 2 (`0x80328190`), the `dScBoot_c` vtable; the
///   same word is slot 2 of the base table `0x8031AFC0` (`0x8031AFD0`).
/// - Observed: `cmpi cr0,0,r4,2`; `bc 4,2` (`bne`) around `bl 0x80107F10`,
///   `bl 0x80108230`, `bl 0x80069820`, `li r3,749`, `mr r4,r30`, `li r5,0`,
///   `li r6,0`, `bl 0x80162B00`; then `mr r3,r30`; `mr r4,r31`;
///   `bl 0x8006C570`.
///
/// # Arguments
/// * `this` - the scene object (`r3`).
/// * `mode` - change mode; `2` selects the resource/bank creation branch.
///
/// # Returns
/// The value returned by `0x8006C570` (`b 0x80161DA0`).
///
/// # Side effects
/// On mode `2`: one fade-context read, one fade phase advance, three effect
/// objects created, and one resource `0x2ED` creation with `this` as owner.
/// Then the stage-bank transition always runs.
///
/// # Safety
/// `this` must be a live scene object and the fade/resource/task systems must
/// be initialised.
///
/// # Confidence
/// high - the mode test, the two fade calls, the resource id `749`, the owner
/// register and the tail call are literal. `// inferred:` `749` is a resource
/// id because `0x80162B00` is the resource creator.
pub unsafe fn prepare_scene_banks_800e1ae0(this: usize, mode: i32) -> u32 {
    if mode == 2 {
        // 0x800E1B04: the fade context is returned in r3, then consumed by
        // 0x80108230 (it loads `r3 + 8`).
        let fade = call0_ret(0x8010_7F10);
        let _ = platform::call1(0x8010_8230, fade);
        platform::call0(0x8006_9820);
        // 0x800E1B20: resource creator `(id, owner, 0, 0)`; r4 = r30 = this.
        let _ = platform::call4(0x8016_2B00, 0x2ED, this as u32, 0, 0);
    }
    // 0x800E1B2C: `bl 0x8006C570`, itself a `b 0x80161DA0`.
    platform::call2(0x8006_C570, this as u32, mode as u32)
}

/// Reports whether the scene's resource/detach queue is ready.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800E1B50`.
/// - Extent: `0x800E1B50..0x800E1B7C` (44 bytes, 11 instructions), ending at
///   the `blr` at `0x800E1B78`.
/// - Table: `0x80328188` slot 4 (`0x80328198`), the `dScBoot_c` vtable; the
///   same word is slot 4 of the base table `0x8031AFC0` (`0x8031AFD8`).
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `bl 0x8006C580`; `neg r0,r3`; `or r0,r0,r3`;
///   `rlwinm r3,r0,1,31,31`; epilogue; `blr`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `0x8006C580` returns non-zero, `0` otherwise.
///
/// # Side effects
/// Only whatever `0x8006C580` does (it wraps `0x80161EF0`, the queue gate).
///
/// # Safety
/// None beyond the target ABI; the queue object must be initialised for the
/// callee to read it.
///
/// # Confidence
/// high - the boolean idiom is `(value != 0)` and the body is byte-identical
/// to the already-translated `0x8006C540` wrapper shape.
pub unsafe fn forward_to_d_base_pre_delete_800e1b50() -> u32 {
    // 0x800E1B5C: `bl 0x8006C580`; the callee already returns 0/1.
    call0_ret(0x8006_C580)
}

/// Detaches the scene's stage banks when the scene is being torn down.
///
/// In plain English: when the caller passes mode `2`, clear the scene byte at
/// `0x80428736`, cancel the current fade and release its controller phase; every
/// mode then forwards to `0x8006C5B0`, which is a tail jump to the record detach
/// `0x80161F60`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800E1B80`.
/// - Extent: `0x800E1B80..0x800E1BD8` (88 bytes, 22 instructions), ending at
///   the `blr` at `0x800E1BD4`.
/// - Table: `0x80328188` slot 5 (`0x8032819C`), the `dScBoot_c` vtable; the
///   same word is slot 5 of the base table `0x8031AFC0` (`0x8031AFDC`).
/// - Observed: `cmpi cr0,0,r4,2`; `bc 4,2` (`bne`) around
///   `li r0,0`; `stb r0,-0x6F4A(r13)`; `bl 0x80107F10`; `bl 0x801082D0`;
///   then `mr r3,r30`; `mr r4,r31`; `bl 0x8006C5B0`.
///
/// # Arguments
/// * `this` - the scene object (`r3`).
/// * `mode` - change mode; `2` selects the detach branch.
///
/// # Returns
/// The value returned by `0x8006C5B0` (`b 0x80161F60`).
///
/// # Side effects
/// On mode `2`: clears one SDA byte, reads the fade context and releases its
/// controller phase. Then the record detach always runs.
///
/// # Safety
/// `this` must be a live scene object and the fade system must be initialised.
///
/// # Confidence
/// high - the mode test, the SDA byte store, both calls and the tail call are
/// literal.
pub unsafe fn detach_scene_stage_banks_800e1b80(this: usize, mode: i32) -> u32 {
    if mode == 2 {
        platform::write_u8(G_SCENE_FLAG_6F4A, 0);
        // 0x800E1BAC: r3 is the fade context for 0x801082D0 (`r3 + 8`).
        let fade = call0_ret(0x8010_7F10);
        let _ = platform::call1(0x8010_82D0, fade);
    }
    // 0x800E1BBC: `bl 0x8006C5B0`, itself a `b 0x80161F60`.
    platform::call2(0x8006_C5B0, this as u32, mode as u32)
}

/// Scene virtual slot 11 - a register-transparent no-op.
///
/// In plain English: the original is the three-word jump chain
/// `0x800E1DA0: b 0x8006C650`, `0x8006C650: b 0x80162210`,
/// `0x80162210: blr`. Nothing is stored or called, so the incoming `r3` is
/// returned unchanged and every other register is preserved.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x800E1DA0`.
/// - Extent: `0x800E1DA0..0x800E1DA4` (4 bytes, 1 instruction: `b 0x8006C650`).
/// - Table: `0x80328188` slot 11 (`0x803281B4`), the `dScBoot_c` vtable; the
///   same word is slot 11 of the base table `0x8031AFC0` (`0x8031AFF4`).
/// - Observed: `4BF8A8B0 b 0x8006C650`; the target is `480F5BC0 b 0x80162210`
///   and `0x80162210` is `4E800020 blr`.
///
/// # Arguments
/// * `value` - the incoming `r3`.
///
/// # Returns
/// `value`, unchanged.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the original only jumps and returns.
///
/// # Confidence
/// high - all three instructions were read from the image.
pub unsafe fn return_argument_800e1da0(value: u32) -> u32 {
    value
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::framework::mutex::*;
#[allow(unused_imports)]
pub use crate::game_data::nand_thread::*;
#[allow(unused_imports)]
pub use crate::game_data::save_mng::*;
#[allow(unused_imports)]
pub use crate::scenes::scene::*;
#[allow(unused_imports)]
pub use crate::scenes::score_mng::*;
