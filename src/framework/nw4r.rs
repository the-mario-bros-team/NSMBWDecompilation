//! `nw4r`: 14 functions.
//!
//! Moved from `src/game/player.rs`, `src/game/path.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::layouts::{RecNw4rSndRemoteSpeakerCtorSlot, RecNw4rSndRemoteSpeakerIntervalAlarmHandlerSlot, RecNw4rSndRemoteSpeakerSetupSlot, RecNw4rSndRemoteSpeakerShutdownSlot, RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot, RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot, RecNw4rSndRemoteSpeakerUpdateSlot, RecNw4rSndRemoteSpeakerUpdateStreamDataSlot};
    use crate::game::player::*;
    use crate::game::layouts::Nw4rSndDetailPlayerHeap;


// ===========================================================================
// Pool + four-slot player state machine, 0x80270000..0x80270B80
// ===========================================================================

/// Reserves a window inside a pool header.
///
/// The header keeps three words: `+0x0C` aligned start, `+0x10` end, `+0x14`
/// current cursor. This routine aligns `base` up to 32 bytes and refuses the
/// reservation when the aligned start no longer fits in `base + size`. On
/// success it publishes all three words and returns 1; on refusal it writes
/// nothing.
///
/// # Original
/// - Ghidra: `FUN_80270000` at `0x80270000` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270000_FUN_80270000.c`
///
/// # Arguments
/// - `pool`: pool header address (three writable words).
/// - `base`: requested start offset.
/// - `size`: requested length.
///
/// # Returns
/// `1` when reserved, `0` when the aligned start overflows the window.
///
/// # Side effects
/// writes `pool + 0x0C`, `+0x10`, `+0x14` on success only.
///
/// # Safety
/// `pool` must point to at least `0x18` writable bytes.
///
/// # Confidence
/// high - every operation is a plain store/compare.
pub unsafe fn nw4r_snd_detail_player_heap_create(pool: usize, base: u32, size: u32) -> u32 {
    let pool_view = Nw4rSndDetailPlayerHeap::at(pool);
    let aligned = base.wrapping_add(0x1F) & 0xFFFF_FFE0;
    if size.wrapping_add(base) < aligned {
        return 0;
    }
    pool_view.set_unk_c(aligned);
    pool_view.set_unk_10(size.wrapping_add(base));
    pool_view.set_unk_14(aligned);
    1
}

/// Flushes everything written into the pool since the last call and rewinds the
/// cursor.
///
/// Two range operations run on `[+0x0C, +0x14)` under the manager mutex: a
/// "store" (`0x80268D90`) and a "flush" (`0x80268EC0`), each taking the streaming
/// handle, the start, the length and a 0. The cursor is then set back to the
/// start, so the region can be reused.
///
/// # Original
/// - Ghidra: `FUN_80270060` at `0x80270060` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270060_FUN_80270060.c`
///
/// # Arguments
/// - `pool`: pool header with `+0x0C` start and `+0x14` cursor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - locks/unlocks the mutex at `manager + 0x354`,
/// - two cache operations over the written range,
/// - `pool + 0x14 = pool + 0x0C`.
///
/// # Safety
/// `pool` must be a valid header; the range it describes must be readable.
///
/// # Confidence
/// medium - the two calls and their arguments are explicit, but the roles of
/// `0x80268D90`/`0x80268EC0` are inferred from their identical shape.
pub unsafe fn nw4r_snd_detail_player_heap_clear(pool: usize) {
    let pool_view = Nw4rSndDetailPlayerHeap::at(pool);
    let manager = call0_u32(MANAGER);
    // observed: the manager keeps its mutex at +0x354 (same offset used for the
    // unlock below).
    platform::call1(MUTEX_LOCK, (manager + 0x354) as u32);

    let start = pool_view.unk_c();
    let length = pool_view.unk_14().wrapping_sub(start);
    let handle = call0_u32(STREAM_HANDLE);
    call4(STREAM_STORE, handle, start, length, 0);

    // observed: the header is re-read for the second operation.
    let start = pool_view.unk_c();
    let length = pool_view.unk_14().wrapping_sub(start);
    let handle = call0_u32(STREAM_HANDLE);
    call4(STREAM_FLUSH, handle, start, length, 0);

    pool_view.set_unk_14(pool_view.unk_c());

    let manager = call0_u32(MANAGER);
    platform::call1(MUTEX_UNLOCK, (manager + 0x354) as u32);
}

/// Constructs one `0xA8`-byte player slot: six zero bytes, four zero words,
/// and two initialised `OSAlarm` objects that point back at the slot.
///
/// The slot layout used by the rest of this module is documented on the
/// `SLOT_*` constants. The two alarms live at `+0x40` and `+0x70`; each gets
/// `OSCreateAlarm` (`*p = 0; p[1] = 0`) and `OSSetAlarmUserData(slot)`.
///
/// # Original
/// - Ghidra: `FUN_80270120` at `0x80270120` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270120_FUN_80270120.c`
///
/// # Arguments
/// - `slot`: address of the `0xA8`-byte slot to construct.
///
/// # Returns
/// `slot` (the C returns its first argument).
///
/// # Side effects
/// writes bytes `+0x00..=+0x05`, words `+0x08`, `+0x0C`, `+0x10`, `+0x38`, and
/// initialises both alarm objects.
///
/// # Safety
/// `slot` must be writable for `0xA8` bytes.
///
/// # Confidence
/// high - the field writes and both alarm initialisations are explicit; the
/// `OSAlarm` identification comes from the standard 0x30-byte layout and the
/// set/get/cancel pattern in the sibling functions.
pub unsafe fn nw4r_snd_remote_speaker_ctor(slot: usize) -> usize {
    for offset in 0..6 {
        RecNw4rSndRemoteSpeakerCtorSlot::at(slot).set_unk_0_by_1_u8(offset, 0);
    }
    RecNw4rSndRemoteSpeakerCtorSlot::at(slot).set_unk_0_by_1(SLOT_STATE, 0);
    RecNw4rSndRemoteSpeakerCtorSlot::at(slot).set_unk_0_by_1(SLOT_REQUEST, 0);
    RecNw4rSndRemoteSpeakerCtorSlot::at(slot).set_unk_0_by_1(SLOT_REQUEST_ALT, 0);
    RecNw4rSndRemoteSpeakerCtorSlot::at(slot).set_unk_0_by_1(SLOT_COMPLETION, 0);

    platform::call1(ALARM_INIT, (slot + SLOT_ALARM_A_OBJ) as u32);
    platform::call2(ALARM_SET_USER, (slot + SLOT_ALARM_A_OBJ) as u32, slot as u32);
    platform::call1(ALARM_INIT, (slot + SLOT_ALARM_B_OBJ) as u32);
    platform::call2(ALARM_SET_USER, (slot + SLOT_ALARM_B_OBJ) as u32, slot as u32);

    slot
}

/// Starts a player slot: cancels both alarms, fires the previous completion
/// callback with `0`, and requests state 1.
///
/// The body runs under the interrupt lock so that a timer cannot observe the
/// half-updated slot. Note the ordering: the old callback is told the operation
/// finished with `0` **after** it has been replaced in memory only at the very
/// end, so the callback still sees itself installed.
///
/// # Original
/// - Ghidra: `FUN_802701a0` at `0x802701A0` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/802701a0_FUN_802701a0.c`
///
/// # Arguments
/// - `slot`: player slot.
/// - `completion`: new completion callback address, or 0 for none. It is stored
///   at `+0x38` and receives `(slot_index, result)`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// - cancels alarms A and B (`0x801AB640`),
/// - calls the previous `+0x38` callback with `(*(u32 *)(slot + 0x34), 0)`,
/// - writes `+0x0C = 1`, `+0x38 = completion`, `+0x00 = 1`, and clears the
///   running/callback-enable/flag bytes.
///
/// # Safety
/// `slot` must be a constructed slot; `completion`, when non-zero, must be a
/// function with the `(u32, i32)` signature used by [`nw4r_snd_remote_speaker_speaker_on_callback`].
///
/// # Confidence
/// high - every store is explicit; state numbering is inferred from
/// [`nw4r_snd_remote_speaker_update`], the only consumer of `+0x0C`.
pub unsafe fn nw4r_snd_remote_speaker_setup(slot: usize, completion: u32) -> u32 {
    let token = call0_u32(IRQ_DISABLE);

    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_RUNNING, 0);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_SCAN_ENABLE, 0);
    platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_A_OBJ) as u32);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_A, 0);
    platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_B_OBJ) as u32);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 0);

    // observed: the C clears +6 and +7 a second time before publishing state.
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_A, 0);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_RUNNING, 0);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_SCAN_ENABLE, 1);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 0);

    let callback = RecNw4rSndRemoteSpeakerSetupSlot::at(slot).unk_0_by_1_u32(SLOT_COMPLETION);
    if callback != 0 {
        let index = RecNw4rSndRemoteSpeakerSetupSlot::at(slot).unk_0_by_1_u32(SLOT_INDEX);
        platform::call2(callback as usize, index, 0);
        RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_CALLBACK_ENABLE, 0);
    }

    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1_u32(SLOT_REQUEST, 1);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1_u32(SLOT_COMPLETION, completion);
    RecNw4rSndRemoteSpeakerSetupSlot::at(slot).set_unk_0_by_1(SLOT_STARTED, 1);

    platform::call1(IRQ_RESTORE, token);
    1
}

/// Stops a player slot: cancels both alarms, notifies the completion callback,
/// and requests state 3.
///
/// Same lock/notify shape as [`nw4r_snd_remote_speaker_setup`], except that the slot is marked
/// stopped (`+0x00 = 0`) and the new state request is `3` instead of `1`.
///
/// # Original
/// - Ghidra: `FUN_80270260` at `0x80270260` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270260_FUN_80270260.c`
///
/// # Arguments
/// - `slot`: player slot.
/// - `completion`: replacement completion callback, or 0.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - cancels alarms A/B, calls the old `+0x38` callback with `(index, 0)`,
/// - writes `+0x0C = 3`, `+0x38 = completion`, `+0x00 = 0`.
///
/// # Safety
/// As [`nw4r_snd_remote_speaker_setup`].
///
/// # Confidence
/// high - identical structure to [`nw4r_snd_remote_speaker_setup`] with three different constants.
pub unsafe fn nw4r_snd_remote_speaker_shutdown(slot: usize, completion: u32) {
    let token = call0_u32(IRQ_DISABLE);

    RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1(SLOT_RUNNING, 0);
    RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1(SLOT_SCAN_ENABLE, 0);
    platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_A_OBJ) as u32);
    RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_A, 0);
    platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_B_OBJ) as u32);
    RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 0);

    let callback = RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).unk_0_by_1_u32(SLOT_COMPLETION);
    if callback != 0 {
        let index = RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).unk_0_by_1_u32(SLOT_INDEX);
        platform::call2(callback as usize, index, 0);
        RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1(SLOT_CALLBACK_ENABLE, 0);
    }

    RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1_u32(SLOT_REQUEST, 3);
    RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1_u32(SLOT_COMPLETION, completion);
    RecNw4rSndRemoteSpeakerShutdownSlot::at(slot).set_unk_0_by_1(SLOT_STARTED, 0);

    platform::call1(IRQ_RESTORE, token);
}

/// Dispatches a pending start/stop request to the async layer.
///
/// The slot is skipped while `+0x05` (operation in flight) is set. Otherwise the
/// request is taken from `+0x0C`, falling back to `+0x10` when it is zero, and
/// both request words are cleared before dispatch:
///
/// | request | new `+0x08` | async mode | completion |
/// |---|---|---|---|
/// | 1 | 1 | 1 | `0x80270720` |
/// | 2 | 3 | 4 | `0x80270830` |
/// | 3 | 5 | 0 | `0x80270920` |
///
/// It also sets `+0x04` (callback enabled) and `+0x05` (busy) before calling
/// `0x801E1E20(handle, mode, completion)`. Requests other than 1/2/3 are
/// dropped silently.
///
/// # Original
/// - Ghidra: `FUN_80270330` at `0x80270330` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270330_FUN_80270330.c`
///
/// # Arguments
/// - `slot`: player slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - clears `+0x0C` and `+0x10`,
/// - sets `+0x04 = 1`, `+0x05 = 1`, `+0x08` to 1/3/5,
/// - starts an async operation on the handle at `+0x34`.
///
/// # Safety
/// `slot` must be a valid slot; the async layer must accept the handle.
///
/// # Confidence
/// high - the three arms are explicit. The meaning of "mode" 1/4/0 is unknown.
pub unsafe fn nw4r_snd_remote_speaker_update(slot: usize) {
    if RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).unk_0_by_1_u8(SLOT_BUSY) != 0 {
        return;
    }

    let mut request = RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).unk_0_by_1(SLOT_REQUEST);
    if request == 0 {
        request = RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).unk_0_by_1(SLOT_REQUEST_ALT);
    }
    RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1(SLOT_REQUEST, 0);
    RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1(SLOT_REQUEST_ALT, 0);

    let handle = RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).unk_0_by_1(SLOT_INDEX);
    match request {
        1 => {
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1_u8(SLOT_CALLBACK_ENABLE, 1);
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1_u8(SLOT_BUSY, 1);
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1(SLOT_STATE, 1);
            platform::call3(ASYNC_START, handle, 1, 0x8027_0720);
        }
        2 => {
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1_u8(SLOT_CALLBACK_ENABLE, 1);
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1_u8(SLOT_BUSY, 1);
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1(SLOT_STATE, 3);
            platform::call3(ASYNC_START, handle, 4, 0x8027_0830);
        }
        3 => {
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1_u8(SLOT_CALLBACK_ENABLE, 1);
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1_u8(SLOT_BUSY, 1);
            RecNw4rSndRemoteSpeakerUpdateSlot::at(slot).set_unk_0_by_1(SLOT_STATE, 5);
            platform::call3(ASYNC_START, handle, 0, 0x8027_0920);
        }
        _ => {}
    }
}

/// Per-frame update of one player slot (the `state == 4` path only).
///
/// The routine runs from the periodic handler `0x80270C20`, once per slot:
///
/// 1. Return immediately unless `+0x08 == 4`.
/// 2. Decide whether there is work: when `+0x02` is set, scan **20** words at
///    `params` (two unrolled blocks of ten) and treat "any non-zero" as work;
///    when `+0x02` is clear there is never work.
/// 3. If there is work, take the interrupt lock, ask `0x801E35F0` whether the
///    operation can be submitted, build a parameter block
///    (`0x80227EF0(slot + 0x14, flag, params, 0x28, stack)`) and submit it with
///    `0x801E3680(handle, stack, 0x14)`. A successful submit resets the slot to
///    state 0 / request 2 (the "switch to state 2" path) and returns.
/// 4. On a rising edge (`+0x01 == 0` and work) arm alarm A once with a 480 s
///    timeout (`OSSecondsToTicks(480)`) and remember the time base; cancel
///    alarm B.
/// 5. On a falling edge (`+0x01 != 0` and no work) arm alarm B as a one-shot
///    one-second timer (`bus / 4` ticks) and cancel alarm A.
/// 6. Publish `+0x01 = work`.
///
/// # Original
/// - Ghidra: `FUN_80270410` at `0x80270410` (776 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270410_FUN_80270410.c`
/// - The function starts with `bl 0x802DCD6C` and ends with `bl 0x802DCDB8`:
///   the outlined save/restore pair described in the module header. Ghidra
///   models the first call as returning the `r3:r4` it preserved and prints
///   `FUN_80270410(void)`; the real signature is the two arguments below
///   (`// observed:` the only caller, `0x80270CD4`, sets `r3 = slot`,
///   `r4 = stack buffer`).
///
/// # Arguments
/// - `slot`: player slot.
/// - `params`: address of the `0x28`-byte parameter block the caller filled
///   (`// observed:` `0x801A2050(index, buffer, 0x28)`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - may reset the slot to state 0, or arm/disarm both alarms,
/// - may call `0x801E3680` to start an async operation,
/// - writes `+0x01` (and `+0x03 = 0` when a submit is attempted).
///
/// # Safety
/// `slot` must be a live slot; `params` must be readable for the 20 words the
/// scan touches (the caller only copies 0x28 bytes - see `# Confidence`).
///
/// # Confidence
/// high - the flow, constants and locks are explicit. Both former caveats are
/// settled by the instruction stream:
/// (a) the `FUN_801ab5b0`-shaped call in the falling-edge arm passes
/// `extraout_r4`, but `0x801AB540` never reads its second argument: its only
/// `r4` use at `0x801AB57C` (`addc r6,r28,r4; adde r5,r29,r3`) consumes the
/// `r3:r4` pair returned by `0x801B5FB0`, not the incoming register;
/// (b) the work scan really is 20 words. `0x80270458` sets `CTR = 2`, the body
/// at `0x80270460..0x80270514` tests ten words, and `bdnz 0x80270460` at
/// `0x80270530` repeats with `r6 += 0x28`, so the shipped loop covers
/// `params+0x00..+0x4F` (0x50 bytes); the caller's 0x28-byte fill is what the
/// scan over-reads, and the body reproduces that faithfully.
pub unsafe fn nw4r_snd_remote_speaker_update_stream_data(slot: usize, params: usize) {
    // observed: `bl 0x802DCD6C` - outlined save of r25..r31; no data effect.
    if RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).unk_0_by_1_u32(SLOT_STATE) != 4 {
        return;
    }

    // observed: only scan when +0x02 is set; "work" means any non-zero word.
    // Two unrolled blocks of ten words: `mtspr CTR,2`, ten `lwz` at
    // `0x80270460..0x80270514`, then `r6 += 0x28` and `bdnz`.
    let mut has_work = false;
    if RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).unk_0_by_1(SLOT_SCAN_ENABLE) != 0 {
        'scan: for block in 0..2 {
            for word in 0..10 {
                let address = params + (block * 10 + word) * 4;
                if platform::read_u32(address) != 0 {
                    has_work = true;
                    break 'scan;
                }
            }
        }
    }

    let rising_edge = RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).unk_0_by_1(SLOT_RUNNING) == 0 && has_work;
    let falling_edge = RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).unk_0_by_1(SLOT_RUNNING) != 0 && !has_work;

    if has_work {
        let token = call0_u32(IRQ_DISABLE);
        let handle = RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).unk_0_by_1_u32(SLOT_INDEX);
        if platform::call1(ASYNC_READY, handle) == 0 {
            platform::call1(IRQ_RESTORE, token);
            return;
        }

        // observed: `flag = countLeadingZeros(byte) >> 5` - 1 when the byte is
        // 0, else 0 - then the byte is cleared before it is used.
        let flag = (RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).unk_0_by_1(SLOT_PENDING) as u32).leading_zeros() >> 5;
        RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_PENDING, 0);

        let mut built = crate::platform::GuestLocal::new( [0u8; 56]);
        let built_addr = built.as_mut_ptr() as usize;
        call5(
            BUILD_PARAMS,
            (slot + SLOT_PARAMS) as u32,
            flag,
            params as u32,
            0x28,
            built_addr as u32,
        );

        if platform::call3(ASYNC_SUBMIT, handle, built_addr as u32, 0x14) != 0 {
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1_u32(SLOT_REQUEST_ALT, 1);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1_u32(SLOT_STATE, 0);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_RUNNING, 0);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_SCAN_ENABLE, 0);
            platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_A_OBJ) as u32);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_A, 0);
            platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_B_OBJ) as u32);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 0);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_A, 0);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_RUNNING, 0);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_SCAN_ENABLE, 1);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 0);
            platform::call1(IRQ_RESTORE, token);
            return;
        }
        platform::call1(IRQ_RESTORE, token);
    }

    if rising_edge {
        let token = call0_u32(IRQ_DISABLE);
        if RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).unk_0_by_1(SLOT_ALARM_A) == 0 {
            // observed: `(OS_BUS_CLOCK >> 2) * 0x1E0` as a 64-bit tick count.
            // `OSSecondsToTicks(s) = s * (OS_BUS_CLOCK / 4)`, so this is 480 s.
            let bus = platform::read_u32(OS_BUS_CLOCK);
            let delta = ((bus >> 2) as u64) * 0x1E0;
            call5(
                ALARM_SET,
                (slot + SLOT_ALARM_A_OBJ) as u32,
                0,
                (delta >> 32) as u32,
                delta as u32,
                0x8027_0A10,
            );
            // observed: `*(u64 *)(slot + 0xA0) = OSGetTime()`.
            let now = call_u64(OS_GET_TIME);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1_u32(SLOT_TIME, (now >> 32) as u32);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_4_by_1(SLOT_TIME, now as u32);
            RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_A, 1);
        }
        platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_B_OBJ) as u32);
        RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 0);
        platform::call1(IRQ_RESTORE, token);
    }

    if falling_edge {
        let token = call0_u32(IRQ_DISABLE);
        RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 1);
        platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_B_OBJ) as u32);
        // observed: `FUN_801ab540(alarm + 0x70, r4, 0, bus >> 2, 0x80270A60)`
        // - a one-shot alarm of `bus / 4` ticks, i.e. one second
        // (`OSSecondsToTicks(1)`). The `r4` slot is dead: `0x801AB540` never
        // reads its second argument (see `# Confidence`).
        call5(
            ALARM_SET,
            (slot + SLOT_ALARM_B_OBJ) as u32,
            0,
            0,
            platform::read_u32(OS_BUS_CLOCK) >> 2,
            0x8027_0A60,
        );
        platform::call1(IRQ_RESTORE, token);
    }

    RecNw4rSndRemoteSpeakerUpdateStreamDataSlot::at(slot).set_unk_0_by_1(SLOT_RUNNING, has_work as u8);
    // observed: `bl 0x802DCDB8` - outlined restore of r25..r31; no data effect.
}

/// Completion handler A: applies the result of a "start"/"play" request.
///
/// The callback receives the slot **index** (the `r3` value handed to
/// `0x801E1E20`), so it first resolves `slot = table + index * 0xA8 + 0x38`
/// with [`nw4r_snd_detail_remote_speaker_manager_get_remote_speaker`]. Then:
///
/// * `result == 0`: success - set `+0x03 = 1`, clear the 0x20-byte parameter
///   block at `+0x14`, set state `+0x08 = 2` and `+0x10 = 2`;
/// * `result == -2`: keep the state, set `+0x10 = 1`;
/// * `-1`, `-3` or anything else: `+0x08 = 0`.
///
/// Finally, when the result is not 0 or -2, the callback-enabled byte is set
/// and a completion callback is installed, it invokes `callback(index, result)`
/// once and clears the pointer.
///
/// # Original
/// - Ghidra: `FUN_80270720` at `0x80270720` (268 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270720_FUN_80270720.c`
///
/// # Arguments
/// - `index`: slot index, `0..=3` (the async operation's handle).
/// - `result`: completion code from the async layer (`0`, `-1`, `-2`, `-3`, ...).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - writes the slot state words, clears the parameter block on success,
/// - may call the slot's `+0x38` callback and then clears it,
/// - clears `+0x05` (busy) last.
///
/// # Safety
/// `index` must be `0..=3`; the player table must be initialised
/// (`0x80270AD0` does that lazily).
///
/// # Confidence
/// high - all branches and stores are explicit; the `result` code meanings are
/// inferred from the branches.
pub unsafe fn nw4r_snd_remote_speaker_speaker_on_callback(index: u32, result: i32) {
    let table = call0_u32(PLAYER_TABLE_GET);
    let slot = nw4r_snd_detail_remote_speaker_manager_get_remote_speaker(table, index) as usize;

    if result == 0 {
        RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).set_unk_0_by_1(SLOT_PENDING, 1);
        platform::call3(MEMSET, (slot + SLOT_PARAMS) as u32, 0, 0x20);
        RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_STATE, 2);
        RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_REQUEST_ALT, 2);
    } else if result == -2 {
        RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_REQUEST_ALT, 1);
    } else {
        // observed: -1, -3 and every other code share the same store.
        RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_STATE, 0);
    }

    if result != 0 && result != -2 {
        let callback = RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).unk_0_by_1_u32(SLOT_COMPLETION);
        if RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).unk_0_by_1(SLOT_CALLBACK_ENABLE) != 0 && callback != 0 {
            platform::call2(callback as usize, index, result as u32);
            RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_COMPLETION, 0);
        }
    }

    RecNw4rSndRemoteSpeakerSpeakerOnCallbackSlot::at(slot).set_unk_0_by_1(SLOT_BUSY, 0);
}

/// Completion handler B: applies the result of the "mode 4" request.
///
/// Same shape as [`nw4r_snd_remote_speaker_speaker_on_callback`] but with the state values of the second async
/// arm: success stores `+0x08 = 4`, `-2` stores `+0x10 = 2`, and every other
/// code stores `+0x08 = 0`. The completion callback fires for every result
/// except `-2`.
///
/// # Original
/// - Ghidra: `FUN_80270830` at `0x80270830` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270830_FUN_80270830.c`
///
/// # Arguments
/// - `index`: slot index `0..=3`.
/// - `result`: completion code (`0`, `-1`, `-2`, `-3`, ...).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`nw4r_snd_remote_speaker_speaker_on_callback`], with different constants; also clears `+0x05`.
///
/// # Safety
/// As [`nw4r_snd_remote_speaker_speaker_on_callback`].
///
/// # Confidence
/// high - the branch table is explicit.
pub unsafe fn nw4r_snd_remote_speaker_speaker_play_callback(index: u32, result: i32) {
    let table = call0_u32(PLAYER_TABLE_GET);
    let slot = nw4r_snd_detail_remote_speaker_manager_get_remote_speaker(table, index) as usize;

    if result == 0 {
        RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_STATE, 4);
    } else if result == -2 {
        RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_REQUEST_ALT, 2);
    } else {
        RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_STATE, 0);
    }

    if result != -2 {
        let callback = RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot::at(slot).unk_0_by_1_u32(SLOT_COMPLETION);
        if RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot::at(slot).unk_0_by_1(SLOT_CALLBACK_ENABLE) != 0 && callback != 0 {
            platform::call2(callback as usize, index, result as u32);
            RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot::at(slot).set_unk_0_by_1_u32(SLOT_COMPLETION, 0);
        }
    }

    RecNw4rSndRemoteSpeakerSpeakerPlayCallbackSlot::at(slot).set_unk_0_by_1(SLOT_BUSY, 0);
}

/// Alarm A handler: takes the interrupt lock and reads the alarm's user data.
///
/// `// observed:` the handler calls `OSGetAlarmUserData(alarm)` and discards the
/// result. The only effect is the lock/unlock pair around it. This is
/// reproduced verbatim rather than "simplified away": the call is present in
/// the instruction stream at `0x80270A34`.
///
/// # Original
/// - Ghidra: `FUN_80270a10` at `0x80270A10` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270a10_FUN_80270a10.c`
///
/// # Arguments
/// - `alarm`: address of the `OSAlarm` that fired (slot `+0x40`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - disables/restores interrupts,
/// - performs one user-data read from `alarm + 0x28`.
///
/// # Safety
/// `alarm` must be a live `OSAlarm` (0x30 bytes) whose `+0x28` word is set.
///
/// # Confidence
/// medium - the two calls are explicit, but the purpose of the discarded read
/// is unknown; it may be a debug build leftover.
pub unsafe fn nw4r_snd_remote_speaker_continue_alarm_handler(alarm: u32) {
    let token = call0_u32(IRQ_DISABLE);
    platform::call1(ALARM_GET_USER, alarm);
    platform::call1(IRQ_RESTORE, token);
}

/// Alarm B handler: cancels alarm A and clears both alarm flags.
///
/// Resolves the slot from the alarm's user data, then, if the slot still thinks
/// alarm A is armed, cancels it and clears `+0x06`. It always clears `+0x07`
/// (alarm B) and restores the interrupt state.
///
/// # Original
/// - Ghidra: `FUN_80270a60` at `0x80270A60` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270a60_FUN_80270a60.c`
///
/// # Arguments
/// - `alarm`: address of the alarm that fired (slot `+0x70`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - possibly `OSCancelAlarm(slot + 0x40)`,
/// - writes `slot + 0x06 = 0`, `slot + 0x07 = 0`.
///
/// # Safety
/// `alarm` must be a live `OSAlarm` with its `+0x28` user data pointing at a
/// valid slot.
///
/// # Confidence
/// high - every branch and store is explicit; the handler/flag pairing comes
/// from [`nw4r_snd_remote_speaker_update_stream_data`].
pub unsafe fn nw4r_snd_remote_speaker_interval_alarm_handler(alarm: u32) {
    let token = call0_u32(IRQ_DISABLE);
    let slot = platform::call1(ALARM_GET_USER, alarm) as usize;

    if RecNw4rSndRemoteSpeakerIntervalAlarmHandlerSlot::at(slot).unk_0_by_1(SLOT_ALARM_A) != 0 {
        platform::call1(ALARM_CANCEL, (slot + SLOT_ALARM_A_OBJ) as u32);
        RecNw4rSndRemoteSpeakerIntervalAlarmHandlerSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_A, 0);
    }
    RecNw4rSndRemoteSpeakerIntervalAlarmHandlerSlot::at(slot).set_unk_0_by_1(SLOT_ALARM_B, 0);

    platform::call1(IRQ_RESTORE, token);
}

/// Computes the address of player slot `index`.
///
/// `table` is the value returned by `0x80270AD0` (`0x803FC990`); the first slot
/// sits at `+0x38` and the stride is `0xA8`. This 16-byte function is called by
/// all three completion handlers, so it is translated rather than inlined.
///
/// # Original
/// - Ghidra: `FUN_80270b70` at `0x80270B70` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270b70_FUN_80270b70.c`
///
/// # Arguments
/// - `table`: player-table base (`0x803FC990`).
/// - `index`: slot index; not range-checked here.
///
/// # Returns
/// `table + index * 0xA8 + 0x38`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory access; the caller is responsible for a valid index.
///
/// # Confidence
/// high - a single `mulli`/`add` sequence, and the caller passes
/// `0x803FC9C8 = 0x803FC990 + 0x38` as the loop start.
pub unsafe fn nw4r_snd_detail_remote_speaker_manager_get_remote_speaker(table: u32, index: u32) -> u32 {
    table
        .wrapping_add(index.wrapping_mul(SLOT_STRIDE as u32))
        .wrapping_add(SLOT_FIRST as u32)
}

/// Starts the periodic timer that drives the player table.
///
/// One-time setup: if the byte at `+0x00` is clear, create the `OSAlarm` at
/// `+0x08`, read the time base, compute the period and install
/// `0x80270C20` as a periodic handler. The period is derived from the bus clock:
///
/// ```text
/// ticks  = OS_BUS_CLOCK / 500000            // 486 on a 243 MHz bus
/// period = (ticks * 0x65B9AB) / 8000        // 404813 ticks
/// ```
///
/// `// observed:` the instruction stream implements both divisions with
/// reciprocal multiplies: `0x431BDE83` followed by a right shift for
/// `bus / 500000`, and `0x10624DD3` followed by `>> 9` for `/ 8000`. The C
/// above is the same arithmetic.
///
/// The periodic setter takes (alarm, ticks, start-high, start-low, 0, period,
/// handler); the `0` is the high half of a 64-bit period whose low half is the
/// computed `period`.
///
/// # Original
/// - Ghidra: `FUN_80270b80` at `0x80270B80` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80270b80_FUN_80270b80.c`
///
/// # Arguments
/// - `timer`: address of a small state object: byte `+0x00` = "already
///   started", `OSAlarm` at `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - `OSCreateAlarm(timer + 8)`,
/// - `OSSetPeriodicAlarm(...)` with handler `0x80270C20`,
/// - writes `timer + 0x00 = 1`.
///
/// # Safety
/// `timer` must be writable for `0x38` bytes (alarm at `+8`).
///
/// # Confidence
/// medium - the arithmetic is cross-checked against the machine code, but the
/// semantic meaning of the two scaling constants (`500000`, `0x65B9AB`,
/// `8000`) is unknown.
pub unsafe fn nw4r_snd_detail_remote_speaker_manager_setup(timer: usize) {
    if platform::read_u8(timer) != 0 {
        return;
    }

    platform::call1(ALARM_INIT, (timer + 0x08) as u32);

    let now = call_u64(OS_GET_TIME);
    let bus = platform::read_u32(OS_BUS_CLOCK);
    // observed: `_DAT_800000f8 / 500000` in the C. The machine reaches it with
    // a reciprocal multiply (`0x431BDE83`) and shifts, giving 486 at 243 MHz.
    let ticks = bus / 500_000;
    // observed: `((bus / 500000) * 0x65b9ab) / 8000`.
    let period = ticks.wrapping_mul(0x0065_B9AB) / 8_000;

    call7(
        ALARM_SET_PERIODIC,
        (timer + 0x08) as u32,
        ticks,
        (now >> 32) as u32,
        now as u32,
        0,
        period,
        0x8027_0C20,
    );

    platform::write_u8(timer, 1);
}
}

pub use from_path::*;

/// The functions that came from `src/game/path.rs`.
mod from_path {
    use crate::game::path::*;


/// Returns the object pointed to by virtual slot `+0x14`, advanced by four
/// bytes.
///
/// # Original
/// - Ghidra: `FUN_8000F800` at `0x8000F800` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000f800_FUN_8000f800.c`
///
/// # Arguments
/// * `this` - object whose first word is a vtable with a callable entry at
///   `+0x14`.
///
/// # Returns
/// The callee's `r3` plus 4. The original keeps the virtual receiver in `r3`
/// and only adjusts the returned pointer.
///
/// # Side effects
/// One virtual call through `[this][+0x14]`.
///
/// # Safety
/// `this` must point at a readable vtable whose `+0x14` entry is a valid
/// function returning a usable pointer.
///
/// # Confidence
/// high - the two loads, the `ctr` branch and the `+4` adjustment are exact;
/// only the returned object's type is unknown.
pub unsafe fn nw4r_g3d_scn_group_get_type_name(this: usize) -> u32 {
    // observed 0x8000F80C..0x8000F818: `lwz r12,0(r3); lwz r12,0x14(r12);
    // bcctr` with r3 still holding `this`.
    let result = vslot_call0(this as u32, 0x14);

    // observed 0x8000F820: `addi r3,r3,4`.
    result.wrapping_add(4)
}
}

