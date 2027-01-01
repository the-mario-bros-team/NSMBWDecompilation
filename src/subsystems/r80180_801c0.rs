//! Range lane `r80180_801c0` - main.dol entry addresses `0x80180000..0x801C0000`.
//!
//! # What this module covers
//!
//! Every function this lane translated before Phase 1.5 has been promoted. The
//! file is kept because `src/subsystems/mod.rs` still declares the lane, and it
//! remains the address record for range 12 in `docs/LANES.md`. Its code is the
//! Phase 1.5 untabled staging at the end.
//!
//! The range itself holds 753 eligible functions (872 raw entries minus 111
//! bodies shorter than 16 bytes minus 8 addresses owned by the runtime lane).
//! This lane translated 20 of them, all of which now live in semantic modules.
//!
//! | promoted functions | destination |
//! |---|---|
//! | `0x80192820`, `0x80192880`, `0x801928A0`, `0x801928D0` - 16-slot id/slot table | [`crate::runtime::ids`] |
//! | `0x8019F180`, `0x8019F1A0`, `0x8019F1B0`, `0x8019F1D0` - audio-DMA MMIO | [`crate::audio::ax`] |
//! | `0x80182060`, `0x80182080`, `0x801820A0`, `0x80182100`, `0x80182190`, `0x80183500` - `BRLAN` animation-transform sections | [`crate::ui::lyt`] (`BRLAN` section) |
//! | `0x8018A590`, `0x8018A5C0`, `0x8018A5E0`, `0x8018A650`, `0x8018A6C0`, `0x8018A6E0` - NW4R intrusive lists | [`crate::ui::lyt`] (`list` section) |
//!
//! # Why it exists
//!
//! The DOL is partitioned into disjoint address ranges so several lanes can
//! translate in parallel. A range module keeps the translations until their
//! subsystem is identified and a semantic module owns them. For this lane that
//! is now true for all 20 functions, so the module is empty by design.
//!
//! # What did not move
//!
//! The 20 promoted translations were all classifiable. The Phase 1.5 untabled
//! leaves at the end are staged because they have no `functions.tsv` row. The
//! remaining 733 eligible functions in the range were never translated; the
//! unit inventory and next targets stay in `docs/COVERAGE_r80180_801c0.md`.
//!
//! # Object layouts recovered from the evidence
//!
//! The `BRLAN` transform object and the intrusive-list header are documented in
//! [`crate::ui::lyt`], next to the code that reads them:
//!
//! * transform object `+0x4C`/`+0x50` packed counts, `+0x58` work buffer,
//!   `+0x18`/`+0x1C` embedded list count/head;
//! * list header `{head, tail, u16 count, u16 link_offset}` with two-word node
//!   links (`+0` older, `+4` newer).
//!
//! # Start here
//!
//! For the promoted bodies read [`crate::ui::lyt`]'s `BRLAN` and `list`
//! sections; for the Phase 1.5 leaves read the staging section at the end; for
//! the evidence still attached to this range read
//! `docs/COVERAGE_r80180_801c0.md`.
//!
//! # Dependencies
//!
//! [`crate::platform`] for the Phase 1.5 bodies' calls, guest reads/writes and
//! stack locals.
//!
//! # Glossary (first use)
//!
//! * **DOL** - the Wii executable container (`sys/main.dol`); see
//!   `docs/GLOSSARY.md`.
//! * **NW4R / nw4hbm** - NintendoWare libraries used by the game.
//! * **BRLAN / `RLMC`/`RLTS`/`RLTP`/`RLIM`** - layout animation resource and
//!   its material-colour, texture-SRT, texture-pattern and indirect-material
//!   track tags, observed as big-endian magic words in `0x8017DCC0`.
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! Slice `work/phase15/slices/s14.tsv` adds four verified data-referenced
//! starts (`0x80183FD0`, `0x801847D0`, `0x80194B90`, `0x80194C50`). They have
//! no `functions.tsv` row, so they stay here with `# Original (untabled)` and
//! no ledger row, `generated.rs` adapter or `#[no_mangle]` symbol.
//!
//! Slice `work/phase15/refslices/r17.tsv` (lane P51) adds nine unreferenced
//! `blr` leaves: `0x801F8810`, the seven slots `0x801F9D24`, `0x801F9D44`,
//! `0x801F9D64`, `0x801F9D84`, `0x801F9DA4`, `0x801F9DC4`, `0x801F9DE4` in the
//! trace-guard record, and `0x801FA838`. Each is exactly four bytes and no data
//! word in `main.dol` names it. The other r17 starts in this range are interior
//! jump-table arms, epilogues or state handlers of existing bodies and were
//! skipped; `work/phase15/lane-P51.md` records why.
//!
//! Slice `work/phase15/refslices/r14.tsv` (lane P48) adds this range's
//! unreferenced starts: `0x8018BC00`, `0x8018D080`, `0x8018D1E0`,
//! `0x8018D3D0`, `0x8018E5C0`, `0x8018FD90` and the four-byte leaf
//! `0x80193E30`. The same slice's other starts here are interior early returns,
//! loop-exit epilogues or `stwux`/varargs bodies; `work/phase15/lane-P48.md`
//! records why each was skipped.
//!
//! # Confidence summary
//!
//! Thirteen staged bodies: the two destructors and the init sequence are
//! `high`, the state update is `medium`, and the nine `blr` leaves are `high`;
//! each `# Confidence` block states what is literal and what is inferred.

use crate::game::layouts::{TextRect};
use crate::game::layouts::{RecLaneP48CopyRecordDestination, RecLaneP48CopyRecordSource};
use crate::game::layouts::{Obj80198290, Obj80198fc0, RecLaneP48HeaderDelta};
use crate::game::layouts::{NMSndObjectBase, Nw4hbmlytPicture, Nw4rSndDetailBasicSound, Nw4rSndSoundArchiveSoundInfo, Nw4rUtCharWriter, OSAlarm, OSContext, Obj80180000, Obj80180090, Obj80180090This, Obj80183FD0Arg4, Obj801847D0Child, Obj8018BC00, Obj8018b230, Obj8018bd90, Obj80194B90, Obj80198870, Obj80198870SlotBase, Obj80199E90, Obj80199E90Manager, Obj8019BA20, Obj8019C250, Obj8019C510System, Obj8019C920, Obj8019C920List, Obj801A2EA0, Obj801BDEE0, Obj801FB84C, SndAudioMgr, SndSceneMgr};
use crate::platform::{self, read_f32, read_u8, read_u16, read_u32, write_f32, write_u8, write_u16, write_u32, GuestLocal, call0, call1, call2, call3, call4, call5, call6};

// ===========================================================================
// Lane P50 (unreferenced `.text` slice `r16`) - four starts in
// `0x801B6BD0..0x801BE350`
// ===========================================================================
//
// Four prologue-shaped starts that no data word names. Two are four-byte
// `blr` leaves in 16-byte zero-padded slots; two are full `stwu` functions.
// Each extent below was measured by recursive descent on `work/dol/main.elf`.
// ---------------------------------------------------------------------------
// 0x801B6BD0 - empty leaf in a 16-byte slot
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801B6BD0`.
/// - Address: `0x801B6BD0`, extent 4 bytes, ending at the `blr` at
///   `0x801B6BD0`; the 12 bytes after it are zero alignment.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the `blr` at
///   `0x801B6BCC`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body is exactly one `blr` in a 16-byte zero-padded
/// slot after a real function; no call or data reference proves the slot is a
/// function rather than filler, but the aligned slot pattern matches an
/// out-of-line empty method.
pub unsafe fn noop_801b6bd0() {}

// ---------------------------------------------------------------------------
// 0x801B6BE0 - empty leaf in a 16-byte slot
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801B6BE0`.
/// - Address: `0x801B6BE0`, extent 4 bytes, ending at the `blr` at
///   `0x801B6BE0`; the 12 bytes after it are zero alignment.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is zero.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - same aligned empty-slot shape as `0x801B6BD0`; the body itself is
/// exact, the "function rather than filler" reading is inferred.
pub unsafe fn noop_801b6be0() {}

// ---------------------------------------------------------------------------
// 0x801BDEE0 - DI counter check whose result is XORed with a state bit
// ---------------------------------------------------------------------------

/// Polls the two DI counter halves until the low half is stable, hashes them
/// against the object at `0x8042A834`, and returns a boolean.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801BDEE0`.
/// - Address: `0x801BDEE0`, extent 156 bytes, ending at the `blr` at
///   `0x801BDF78`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: `bl 0x801B1140`; the loop at `0x801BDF00` reloads the low half
///   `0xCC00202C` until two consecutive masked (`0x07FF`) values are equal,
///   taking `0xCC00202E` as the high half in the same iteration;
///   `divwu` of `(high-1)` by `u16[0x8042A834+0x1A]`, added to
///   `(low-1)<<1` and XORed with `u16[+0x18]`; `cntlzw` then `slw` leaves a
///   single bit in `r31`; `bl 0x801B1180`; the result is `(r31^1)` XORed with
///   bit 0 of `u16[0x8038FAEA]`.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// `1`/`0` (`r3`), the check's boolean.
///
/// # Confidence
/// high - every load, mask, division and XOR is literal; only the meaning of
/// the counter and of the two structures is inferred.
pub unsafe fn get_vi_current_field_801bdee0() -> u32 {
    let token = platform::guest_fn!(0x801B_1140, fn() -> u32)();
    let mut low = read_u16(0xCC00_202C) & 0x07FF;
    let mut high = read_u16(0xCC00_202E) & 0x07FF;
    let mut next = read_u16(0xCC00_202C) & 0x07FF;
    while low != next {
        low = next;
        high = read_u16(0xCC00_202E) & 0x07FF;
        next = read_u16(0xCC00_202C) & 0x07FF;
    }
    let frame = read_u32(0x8042_A834);
    let frame_view = Obj801BDEE0::at(frame as usize);
    let base = frame_view.unk_18() as u32;
    let divisor = frame_view.unk_1a() as u32;
    let quotient = (high as u32).wrapping_sub(1).checked_div(divisor).unwrap_or(0);
    let mixed = base ^ (low as u32).wrapping_sub(1).wrapping_shl(1).wrapping_add(quotient);
    let shifted = ((base as u64) << mixed.leading_zeros()) as u32;
    let bit = shifted >> 31;
    platform::call1(0x801B_1180, token);
    let state_bit = (read_u16(0x8038_FAEA) & 1) as u32;
    (bit ^ 1) ^ state_bit
}

// ---------------------------------------------------------------------------
// 0x801BE350 - select an idle timeout for the new value
// ---------------------------------------------------------------------------

/// Stores `value` in the global at `0x8042A858`, picks a timeout from that
/// value and the current state, and returns the previous word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801BE350`.
/// - Address: `0x801BE350`, extent 248 bytes, ending at the `blr` at
///   `0x801BE444`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`).
/// - Observed: the old `0x8042A858` is saved in `r30` and `value` stored
///   there; `bl 0x801B1140`; the state `0x8042A830` indexes the nine-word
///   table at `0x8034059C`, whose entries are `0x801BE394` (0), `0x801BE39C`
///   (1) or `0x801BE3A0` (keep), so the selected flag is `state == 1 ||
///   state == 4`; `bl 0x801B1180`; with the flag set the timeout for mode 1 is
///   `30000`, mode 2 `45000`, else `15000`; without it, `36000`,
///   `54000`, else `18000`; the word is stored at `0x8042A7D4` and `r3` is
///   the old value.
///
/// # Arguments
/// * `value` - the new `0x8042A858` word (r3).
///
/// # Returns
/// The previous `0x8042A858` word.
///
/// # Confidence
/// high - the table entries were read from `work/dol/main.elf`, so the
/// selected flag and all six timeout constants are literal.
pub unsafe fn set_vi_dimming_timeout_801be350(value: u32) -> u32 {
    let previous = read_u32(0x8042_A858);
    write_u32(0x8042_A858, value);
    let token = platform::guest_fn!(0x801B_1140, fn() -> u32)();
    let state = read_u32(0x8042_A830);
    let selected = state == 1 || state == 4;
    platform::call1(0x801B_1180, token);
    let mode = read_u32(0x8042_A858);
    let timeout = if selected {
        match mode {
            // observed 0x801BE3D0, 0x801BE3D4: `lis 1; addi -20536`.
            1 => 30_000,
            2 => 45_000,
            _ => 15_000,
        }
    } else {
        match mode {
            // observed 0x801BE404..0x801BE418: `lis 1` with -29536 and -11536.
            1 => 36_000,
            2 => 54_000,
            _ => 18_000,
        }
    };
    write_u32(0x8042_A7D4, timeout);
    previous
}

// ---------------------------------------------------------------------------
// 0x80183FD0 - guarded version of the 0x8017E420 block hand-off
// ---------------------------------------------------------------------------

/// Checks the `+0x0C` word before calling virtual slot `+0x60` and handing a
/// two-word result plus a `0x00FF00FF` tag to `0x8017F0B0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80183FD0`; reached from the
///   data word at `0x8032B328`.
/// - Address: `0x80183FD0`, extent 124 bytes, ending at the `bclr 20,0` at
///   `0x80184048`.
/// - Table: word at `0x8032B328` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `lwz r0,0x0C(this)` / `cmpi` skips the body when zero;
///   `lbz r0,0x50(r4)` and `rlwinm. r0,r0,29,31,31` require bit `0x04`;
///   `lwz r12,0(r3)` / `lwz r12,0x60(r12)` / `bcctr` with `r3` unchanged;
///   `0x00FF00FF` is stored at `r1+8`; `bl 0x801845A0` stores `r3` at
///   `r1+0x10` and `r4` at `r1+0x14`; `bl 0x8017F0B0` with
///   `(r3,r4,r5) = (r1+0x10, this+0x4C, r1+8)`.
///
/// # Arguments
/// * `this` - object whose `+0x0C` gates the body and whose slot `+0x60` runs
///   (r3).
/// * `arg4` - object whose `+0x50` byte carries the `0x04` gate (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the two guards, the virtual slot, the constant and the stack layout
/// are literal; the `0x801845A0` pair is read through `guest_fn!` as `r3:r4`.
pub unsafe fn call_method60_if_flagged_80183fd0(this: u32, arg4: u32) {
    let nw4hbmlyt_picture = Nw4hbmlytPicture::at(this as usize);
    let arg4_view = Obj80183FD0Arg4::at(arg4 as usize);
    if nw4hbmlyt_picture.unk_c() != 0 && arg4_view.unk_50() & 0x08 != 0 {
        let vtable = read_u32(this as usize);
        let method = read_u32(vtable as usize + 0x60);
        platform::call1(method as usize, this);
        let result = platform::guest_fn!(0x8018_45A0, fn(u32) -> u64)(this);
        let words = GuestLocal::at_frame(0x10, [(result >> 32) as u32, result as u32]);
        let tag = GuestLocal::at_frame(8, 0x00FF_00FFu32);
        platform::call3(
            0x8017_F0B0,
            words.as_ptr() as u32,
            this.wrapping_add(0x4C),
            tag.as_ptr() as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x801847D0 - destructor: release +0x28, reset +0xD4/+0xE4, base teardown
// ---------------------------------------------------------------------------

/// Releases the `+0x28` child, resets the two sub-objects at `+0xE4`/`+0xD4`,
/// runs the base teardown and optionally frees `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801847D0`; reached from the
///   data word at `0x8032B380`.
/// - Address: `0x801847D0`, extent 208 bytes, ending at the `bclr 20,0` at
///   `0x8018489C`.
/// - Table: word at `0x8032B380` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `cmpi r3,0` guards the body; `[this+0x28]` is saved and
///   `0x8032B378` stored at `+0`; when the child is non-zero and its `+0x54`
///   byte is zero, call virtual slot `+0x08` with `r4 = -1`, then
///   `0x801D5550([0x80378008], child)` and store zero at `+0x28`;
///   `0x8017E5F0(this+0xE4)`; `0x802DCA98(this+0xD4,0x8018E490,4,4)`;
///   `0x801837D0(this,0)`; a positive `r4` calls `0x802B9280(this)`; returns
///   `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3).
/// * `deleting` - positive requests the heap release (r4).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the vtable word, child guard, all four calls and the delete flag are
/// literal.
pub unsafe fn teardown_child_then_release_801847d0(this: u32, deleting: i32) -> u32 {
    let nw4hbmlyt_picture = Nw4hbmlytPicture::at(this as usize);
    if this != 0 {
        let child = nw4hbmlyt_picture.unk_28();
        let child_view = Obj801847D0Child::at(child as usize);
        write_u32(this as usize, 0x8032_B378);
        if child != 0 && child_view.unk_54() == 0 {
            let vtable = child_view.unk_0();
            let method = read_u32(vtable as usize + 8);
            platform::call2(method as usize, child, 0xFFFF_FFFF);
            let allocator = read_u32(0x8037_8008);
            platform::call2(0x801D_5550, allocator, child);
            nw4hbmlyt_picture.set_unk_28(0);
        }
        platform::call1(0x8017_E5F0, this.wrapping_add(0xE4));
        platform::call4(0x802D_CA98, this.wrapping_add(0xD4), 0x8017_E490, 4, 4);
        platform::call2(0x8018_37D0, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80194B90 - initialise the subsystem object at this
// ---------------------------------------------------------------------------

/// Runs the ordered start-up sequence of one game object: two sub-object
/// resets, the manager state check, four global resets and the final
/// `0x802610C0` call.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80194B90`; reached from the
///   data word at `0x8032DEF8`.
/// - Address: `0x80194B90`, extent 180 bytes, ending at the `bclr 20,0` at
///   `0x80194C40`.
/// - Table: word at `0x8032DEF8` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `0x802D3920(this+0xF8,4)`; `0x802D48C0(this,r4)`;
///   `0x80260860` then `0x802610B0(manager)`; when `result-1 <= 1`,
///   `0x80260860` again and `0x80260FA0(manager,0)`; `0x8019B440`,
///   `0x8019B180`, `0x8019DDD0` with no arguments; `0x802D6CC0(this,
///   0x80196EA0,0x12)`; `0x802B9210(1)` and, when non-zero,
///   `0x8019EC90(handle)`; the value is stored at `+0x94C`; finally
///   `0x80260860` and `0x802610C0(manager,0,f1 = 1.0)`.
///
/// # Arguments
/// * `this` - object being initialised (r3).
/// * `arg4` - second word forwarded to `0x802D48C0` (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every call target, register argument and the `1.0` constant are
/// literal; the callees' roles are inferred from the sequence.
pub unsafe fn initialize_sound_system_80194b90(this: u32, arg4: u32) {
    let obj80194_b90 = Obj80194B90::at(this as usize);
    platform::call2(0x802D_3920, this.wrapping_add(0xF8), 4);
    platform::call2(0x802D_48C0, this, arg4);
    let manager = platform::guest_fn!(0x8026_0860, fn() -> u32)();
    let state = platform::call1(0x8026_10B0, manager);
    if state.wrapping_sub(1) <= 1 {
        let manager = platform::guest_fn!(0x8026_0860, fn() -> u32)();
        platform::call2(0x8026_0FA0, manager, 0);
    }
    platform::call0(0x8019_B440);
    platform::call0(0x8019_B180);
    platform::call0(0x8019_DDD0);
    platform::call3(0x802D_6CC0, this, 0x8019_6EA0, 0x12);
    let mut handle = platform::call1(0x802B_9210, 1);
    if handle != 0 {
        handle = platform::call1(0x8019_EC90, handle);
    }
    obj80194_b90.set_unk_94c(handle);
    let manager = platform::guest_fn!(0x8026_0860, fn() -> u32)();
    platform::guest_fn!(0x8026_10C0, fn(u32, u32, f32))(manager, 0, 1.0);
}

// ---------------------------------------------------------------------------
// 0x80194C50 - per-frame state update
// ---------------------------------------------------------------------------

/// Updates the `+0x93C` byte from the manager's flags and runs six object
/// callbacks.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80194C50`; reached from the
///   data word at `0x8032DEFC`.
/// - Address: `0x80194C50`, extent 236 bytes, ending at the `bclr 20,0` at
///   `0x80194D38`.
/// - Table: word at `0x8032DEFC` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `0x802D6560`; `[0x8042A4B0]` (the `r13-0x51D0` global) passed
///   to `0x8019DF40`; `0x802D6930`; `0x801955F0(this)`; when `[this+0x910]`
///   is non-zero and `[this+0x8F2]` is non-zero, a zero result from `0x802667D0`
///   sets the flag; the flag or `[this+0x908]` selects `0x8019EA20([0x8042A4B0])`
///   (stored as a byte at `+0x93C`) or a zero store; then `0x80196AF0`,
///   `0x80195990`, `0x80196B90(this,0)`, `0x80195A20`, `0x80196580` and
///   `0x80196470`, each with `this`.
///
/// # Arguments
/// * `this` - object being updated (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, test and store is literal; the `0x802667D0` result is
/// read as the boolean the original's `cmpi 0` makes it.
pub unsafe fn calc_sound_system_80194c50(this: u32) {
    let obj80194_b90 = Obj80194B90::at(this as usize);
    platform::call1(0x802D_6560, this);
    let global = read_u32(0x8042_A4B0);
    platform::call1(0x8019_DF40, global);
    platform::call0(0x802D_6930);
    platform::call1(0x8019_55F0, this);
    let mut enabled = false;
    if obj80194_b90.unk_910() != 0 && obj80194_b90.unk_8f2() != 0 {
        if platform::call1(0x8026_67D0, obj80194_b90.unk_910()) == 0 {
            enabled = true;
        }
    }
    if enabled || obj80194_b90.unk_908() != 0 {
        let global = read_u32(0x8042_A4B0);
        let value = platform::call1(0x8019_EA20, global);
        obj80194_b90.set_unk_93c(value as u8);
    } else {
        obj80194_b90.set_unk_93c(0);
    }
    platform::call1(0x8019_6AF0, this);
    platform::call1(0x8019_5990, this);
    platform::call2(0x8019_6B90, this, 0);
    platform::call1(0x8019_5A20, this);
    platform::call1(0x8019_6580, this);
    platform::call1(0x8019_6470, this);
}

// ===========================================================================
// Lane P34 (leaf slice `l11`) - 3 four-byte leaves in
// `0x80183A40..0x801B4810`
// ===========================================================================
//
// Three pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr`, a branch or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x80183A40 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80183A40`.
/// - Address: `0x80183A40`, extent `4` bytes, the single word `blr` at
///   `0x80183A40`; the preceding word is zero and the following word is zero.
/// - Table: pointer words at `0x8032B120` and `0x8032B338` in slice `l11`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_80183a40() {}

// ---------------------------------------------------------------------------
// 0x80183AC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80183AC0`.
/// - Address: `0x80183AC0`, extent `4` bytes, the single word `blr` at
///   `0x80183AC0`; the preceding word is zero and the following word is zero.
/// - Table: pointer words at `0x8032B130` and `0x8032B348` in slice `l11`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_80183ac0() {}

// ---------------------------------------------------------------------------
// 0x801B4810 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801B4810`.
/// - Address: `0x801B4810`, extent `4` bytes, the single word `blr` at
///   `0x801B4810`; the preceding word is another `blr` (the neighbouring body's epilogue) and the following word is zero.
/// - Table: pointer word at `0x80429530` in slice `l11`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_801b4810() {}

// ===========================================================================
// Lane P48 - `work/phase15/refslices/r14.tsv` unreferenced starts in
// `0x8018xxxx`/`0x8019xxxx` (seven of the slice's twenty-eight starts)
// ===========================================================================
//
// None of these addresses has a `functions.tsv` row or a data word pointing at
// it. They were re-read from `work/dol/main.elf`; extents stop at their own
// `bclr 20,0`. The final `blr` at `0x80193E30` is a four-byte empty leaf.

/// Copies the 0x60-byte record at `source` to `destination`.
///
/// # Original
/// Host-side helper; no binary address. The originals spell this copy out as
/// 24 word, halfword, byte and float loads/stores covering `0x00..0x60`.
///
/// # Safety
/// `source` must be readable and `destination` writable for `0x60` bytes.
///
/// # Confidence
/// high - the copied extent and the raw word copy are literal.
unsafe fn lane_p48_copy_record(destination: usize, source: u32) {
    let mut offset = 0;
    while offset < 0x60 {
        RecLaneP48CopyRecordDestination::at(destination).set_unk_0_by_1(offset, RecLaneP48CopyRecordSource::at(source as usize).unk_0_by_1(offset));
        offset += 4;
    }
}

/// Computes `value - (virtual +0x34 count) * 80189A70` and stores it at `+0x50`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018BC00`.
/// - Address: `0x8018BC00`, extent `160` bytes, ending at the `bclr 20,0` at
///   `0x8018BC9C`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: `fmr f31,f1`; `0x80188DE0(this)` and, when it is non-zero, its
///   virtual slot `+0x34` with `r4` still the second argument, else `0`; then
///   `0x80189A70(this)` (returns `f1`); `xoris r3,count,0x8000` plus the
///   `0x43300000` bias and the `0x802F5F30` double constant convert the count
///   to float; `fmuls` by the returned `f1`, `fsubs` from `f31`, and
///   `stfs` at `this+0x50`.
///
/// # Arguments
/// * `this` - object whose `+0x50` float is written (r3).
/// * `arg4` - forwarded unchanged to virtual slot `+0x34` (r4).
/// * `value` - the float subtracted from the scaled count (f1).
///
/// # Returns
/// Nothing; the result is stored at `this+0x50`.
///
/// # Safety
/// A non-null `0x80188DE0` result must carry the vtable whose `+0x34` method
/// accepts `arg4`.
///
/// # Confidence
/// high - every call, virtual slot, mask, constant and store is literal.
pub unsafe fn lane_p48_scaled_store_thunk_8018bc00(this: u32, arg4: u32, value: f32) {
    lane_p48_scaled_store(this, arg4, value);
}

/// Same body as `0x8018BC00` at the second address.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018E5C0`.
/// - Address: `0x8018E5C0`, extent `160` bytes, ending at the `bclr 20,0` at
///   `0x8018E65C`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: the instruction sequence is identical to `0x8018BC00`:
///   `fmr f31,f1`; `0x80188DE0(this)`; virtual `+0x34` or zero;
///   `0x80189A70(this)`; the `xoris`/`0x43300000`/`0x802F5F30` conversion;
///   `fmuls`/`fsubs`; `stfs` at `this+0x50`.
///
/// # Arguments
/// * `this` - object whose `+0x50` float is written (r3).
/// * `arg4` - forwarded unchanged to virtual slot `+0x34` (r4).
/// * `value` - the float subtracted from the scaled count (f1).
///
/// # Returns
/// Nothing; the result is stored at `this+0x50`.
///
/// # Safety
/// A non-null `0x80188DE0` result must carry the vtable whose `+0x34` method
/// accepts `arg4`.
///
/// # Confidence
/// high - the listing is instruction-for-instruction the same as `0x8018BC00`.
pub unsafe fn lane_p48_scaled_store_thunk_8018e5c0(this: u32, arg4: u32, value: f32) {
    lane_p48_scaled_store(this, arg4, value);
}

/// Shared body of `0x8018BC00`/`0x8018E5C0`.
unsafe fn lane_p48_scaled_store(this: u32, arg4: u32, value: f32) {
    let obj8018_bc00 = Obj8018BC00::at(this as usize);
    // Preserve r4 from the getter through the virtual call.
    let result = platform::guest_fn!(0x8018_8DE0usize, fn(u32, u32) -> u64)(this, arg4);
    let found = (result >> 32) as u32;
    let count = if found != 0 {
        let vtable = read_u32(found as usize);
        let method = read_u32(vtable as usize + 0x34);
        platform::call2(method as usize, found, result as u32)
    } else {
        0
    };
    let scale = platform::guest_fn!(0x8018_9A70, fn(u32) -> f32)(this);
    let converted = f64::from_bits((0x4330_0000u64 << 32) | (count ^ 0x8000_0000) as u64)
        - f64::from_bits(
            ((platform::read_u32(0x802F_5F30) as u64) << 32)
                | platform::read_u32(0x802F_5F34) as u64,
        );
    let product = (converted as f32) * scale;
    obj8018_bc00.set_unk_50(value - product);
}

/// Runs `0x8018DA40` on a stack copy of the 0x60-byte record and commits its
/// `+0x2C`/`+0x30` fields back, returning the call's float.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018D080`.
/// - Address: `0x8018D080`, extent `340` bytes, ending at the `bclr 20,0` at
///   `0x8018D1D0`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: copies `this[0x00..0x60)` to `r1+8`; `0x8018DA40(r1+8,r4,r5)`
///   returns `f30`; `0x80189E60(r1+8)` and `0x80189E50(r1+8)` return the
///   `+0x30`/`+0x2C` floats; `0x80189E00(this,+0x2C,+0x30)` stores them back;
///   `0x80188D90(r1+8,0)`; the epilogue moves `f30` to `f1`.
///
/// # Arguments
/// * `this` - the 0x60-byte record (r3).
/// * `arg4` - forwarded to `0x8018DA40` (r4).
/// * `arg5` - forwarded to `0x8018DA40` (r5).
///
/// # Returns
/// The `f32` returned by `0x8018DA40`.
///
/// # Safety
/// `this` must be readable for 0x60 bytes; the callees require the record's
/// normal field layout.
///
/// # Confidence
/// high - the copy extent, all four calls and the two committed fields are
/// literal.
pub unsafe fn lane_p48_record_update_thunk_8018d080(this: u32, arg4: u32, arg5: u32) -> f32 {
    lane_p48_record_update(this, arg4, arg5)
}

/// Runs `0x8018DA40` with the argument's string and its length.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018D1E0`.
/// - Address: `0x8018D1E0`, extent `368` bytes, ending at the `bclr 20,0` at
///   `0x8018D34C`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: `0x802DC69C(arg4)` computes the length (a `lbzu`/`cmpi 0`
///   loop, returning the count); copies `this[0x00..0x60)` to `r1+8`;
///   `0x8018DA40(r1+8,arg4,length)` returns `f30`; `0x80189E60`/`0x80189E50`
///   read the copied `+0x30`/`+0x2C`; `0x80189E00(this,..)` commits them;
///   `0x80188D90(r1+8,0)`; the epilogue moves `f30` to `f1`.
///
/// # Arguments
/// * `this` - the 0x60-byte record (r3).
/// * `arg4` - NUL-terminated string whose length is taken and which is
///   forwarded to `0x8018DA40` (r4).
///
/// # Returns
/// The `f32` returned by `0x8018DA40`.
///
/// # Safety
/// `this` must be readable for 0x60 bytes and `arg4` must point at a
/// NUL-terminated string.
///
/// # Confidence
/// high - the length loop, copy extent, call order and committed fields are
/// literal.
pub unsafe fn forward_to_lane_p48_record_update_8018d1e0(this: u32, arg4: u32) -> f32 {
    let length = platform::call1(0x802D_C69C, arg4);
    lane_p48_record_update(this, arg4, length)
}

/// Shared body of `0x8018D080`/`0x8018D1E0`.
unsafe fn lane_p48_record_update(this: u32, arg4: u32, arg5: u32) -> f32 {
    let record = GuestLocal::at_frame(8, [0u32; 24]);
    let base = record.as_ptr() as usize;
    lane_p48_copy_record(base, this);
    let result = platform::guest_fn!(0x8018_DA40, fn(u32, u32, u32) -> f32)(
        base as u32,
        arg4,
        arg5,
    );
    let high = platform::guest_fn!(0x8018_9E60, fn(u32) -> f32)(base as u32);
    let low = platform::guest_fn!(0x8018_9E50, fn(u32) -> f32)(base as u32);
    platform::guest_fn!(0x8018_9E00, fn(u32, f32, f32))(this, low, high);
    platform::call2(0x8018_8D90, base as u32, 0);
    result
}

/// Adapts a 0x60-byte record through a zero-filled six-word header and a
/// four-argument helper, returning the difference of two header floats.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018D3D0`.
/// - Address: `0x8018D3D0`, extent `360` bytes, ending at the `bclr 20,0` at
///   `0x8018D534`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: stores four `0.0f` words (the `0x802F5F28` float) at
///   `r1+8..0x14`; copies `this[0x00..0x60)` to `r1+0x18`; `fmr f2,f1`
///   duplicates the zero just loaded, so `0x80189E00(r1+0x18,0.0,0.0)` clears
///   the copy's `+0x2C`/`+0x30`; `0x8018D540(r1+0x18,r1+8,arg4,arg5)`;
///   `lfs r1,0x10(r1)` minus `lfs r0,0x8(r1)` gives `f31`;
///   `0x80188D90(r1+0x18,0)`; the epilogue moves `f31` to `f1`.
///
/// # Arguments
/// * `record` - the 0x60-byte source record (r3).
/// * `arg4` - first integer forwarded to `0x8018D540` (r4).
/// * `arg5` - second integer forwarded to `0x8018D540` (r5).
///
/// # Returns
/// `header[+0x10] - header[+0x08]`, the two floats `0x8018D540` writes.
///
/// # Safety
/// `record` must be readable for 0x60 bytes.
///
/// # Confidence
/// high - the zero header, copy extent, register order and float subtraction
/// are literal; only the header record's meaning is inferred.
pub unsafe fn call_lane_p48_header_delta_8018d3d0(record: u32, arg4: u32, arg5: u32) -> f32 {
    lane_p48_header_delta(0x8018_D540, record, arg4, arg5)
}

/// Same header-delta body as `0x8018D3D0`, with helper `0x8018FF00`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018FD90`.
/// - Address: `0x8018FD90`, extent `360` bytes, ending at the `bclr 20,0` at
///   `0x8018FEF4`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: four `0.0f` stores at `r1+8..0x14`; copies
///   `this[0x00..0x60)` to `r1+0x18`; `0x80189E00(r1+0x18,0.0,0.0)`;
///   `0x8018FF00(r1+0x18,r1+8,arg4,arg5)`; `fsubs` of `r1+8` from `r1+0x10`;
///   `0x80188D90(r1+0x18,0)`; returns the difference.
///
/// # Arguments
/// * `record` - the 0x60-byte source record (r3).
/// * `arg4` - first integer forwarded to `0x8018FF00` (r4).
/// * `arg5` - second integer forwarded to `0x8018FF00` (r5).
///
/// # Returns
/// `header[+0x10] - header[+0x08]`.
///
/// # Safety
/// `record` must be readable for 0x60 bytes.
///
/// # Confidence
/// high - identical shape to `0x8018D3D0`; the only difference is the
/// `0x8018FF00` helper address.
pub unsafe fn call_lane_p48_header_delta_8018fd90(record: u32, arg4: u32, arg5: u32) -> f32 {
    lane_p48_header_delta(0x8018_FF00, record, arg4, arg5)
}

/// Shared body of `0x8018D3D0`/`0x8018FD90`.
unsafe fn lane_p48_header_delta(
    helper: usize,
    record: u32,
    arg4: u32,
    arg5: u32,
) -> f32 {
    let header = GuestLocal::at_frame(8, [0u32; 4]);
    let copy = GuestLocal::at_frame(0x18, [0u32; 24]);
    let copy_base = copy.as_ptr() as usize;
    let header_ptr = header.as_ptr() as u32;
    let header_ptr_view = RecLaneP48HeaderDelta::at(header_ptr as usize);
    lane_p48_copy_record(copy_base, record);
    platform::guest_fn!(0x8018_9E00, fn(u32, f32, f32))(copy_base as u32, 0.0, 0.0);
    platform::call4(helper, copy_base as u32, header_ptr, arg4, arg5);
    let high = header_ptr_view.unk_8();
    let low = header_ptr_view.unk_0();
    let result = high - low;
    platform::call2(0x8018_8D90, copy_base as u32, 0);
    result
}

// ---------------------------------------------------------------------------
// 0x80193E30 - empty leaf after a three-arm compare chain, before zero padding
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80193E30`.
/// - Address: `0x80193E30`, extent `4` bytes, the single `blr` at
///   `0x80193E30`; the preceding word is the tail branch `b 0x80193CF0` at
///   `0x80193E2C` and the following word is zero.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: the whole body is `blr` (`0x4E800020`). It directly follows the
///   three tail branches of the compare chain at `0x80193E00..0x80193E2C`,
///   after that chain's own `blr` default at `0x80193E20`; no branch in the
///   chain targets it.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body is exactly one `blr` and the word before it is a
/// branch; whether it is a separate stub or a dead switch arm cannot be told
/// from this address alone, but both readings execute the same `blr`.
pub unsafe fn noop_80193e30() {}

// ===========================================================================
// Lane P49 (refslice `r15`) - 10 unreferenced `.text` starts in
// `0x80195FA4..0x801B5F94`
// ===========================================================================
//
// The candidates were produced by `work/phase15/scan-text.mjs`: prologue-shaped
// words in the executable segment that no data word names and that have no
// ledger row, `fn_<addr>` definition or staged body. Every start below was
// re-read from `work/dol/main.elf`; the extent follows the fall-through and
// the taken side of each conditional branch and stops at the first `bclr 20,0`
// (or the lone `blr` of an empty leaf). The `b`-then-`blr` pairs in the slice
// are unreachable epilogues of the preceding tail call and are not functions.
// No ledger row, `generated.rs` entry, `Cargo.toml` entry or `#[no_mangle]`
// symbol is added.

// ---------------------------------------------------------------------------
// 0x80196EA0 - empty leaf between 0x80196E94 and 0x80196EB0
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80196EA0`.
/// - Address: `0x80196EA0`, extent `4` bytes, the single word `blr` at
///   `0x80196EA0`; the preceding two words are zero and the following two words
///   are zero, between the `0x80196E94` three-instruction body and
///   `0x80196EB0`.
/// - Table: none - no data word points at `0x80196EA0`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and zero words surround it.
pub unsafe fn noop_80196ea0() {}

// ---------------------------------------------------------------------------
// 0x80196EB0 - clamp a converted integer rate and publish it as event id 10
// ---------------------------------------------------------------------------

/// Converts a signed integer rate, maps it through `0x8019F050` and publishes
/// the result clamped to `0.6..=1.0` to `0x8019E9A0` as id `10`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80196EB0`.
/// - Address: `0x80196EB0`, extent `0x80` bytes, ending at the `blr` at
///   `0x80196F2C`.
/// - Table: none - no data word points at `0x80196EB0`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: the signed-int-to-double idiom `xoris r3,r4,0x8000` / `lfd` of
///   the `2^52+2^31` bias at `r2-0x52C8` / `fsubs`; `bl 0x8019F050` with
///   `f1 = value` and `f2..f5 = 400.0, 0.0, 1.0, 0.3`; the compare ladder
///   against `1.0` (`r2-0x52E8`) and `0.6` (`r2-0x52BC`) picks `1.0` above,
///   the value inside and `0.6` below; finally `0x8019E9A0([0x8042A4B0], 10,
///   f1)`.
///
/// # Arguments
/// * `value` - signed integer rate converted to a float (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every constant, call and branch is literal; the roles of
/// `0x8019F050` and `0x8019E9A0` are inferred from the clamp and the id.
pub unsafe fn set_clamped_level_80196eb0(value: i32) {
    let ratio = platform::guest_fn!(0x8019_F050, fn(f32, f32, f32, f32, f32) -> f32)(
        value as f32,
        400.0,
        0.0,
        1.0,
        0.3,
    );
    let mut clamped = 1.0f32;
    if ratio <= 1.0 {
        if ratio >= 0.6 {
            clamped = ratio;
        } else {
            clamped = 0.6;
        }
    }
    let manager = read_u32(0x8042_A4B0);
    platform::guest_fn!(0x8019_E9A0, fn(u32, u32, f32))(manager, 10, clamped);
}

// ---------------------------------------------------------------------------
// 0x80199E90 - find the first free +0x64 slot and dispatch it
// ---------------------------------------------------------------------------

/// Scans the `+0x54`-counted word table at `this+0x64` for the first zero,
/// registers it with `0x8027B160` and hands it to `0x8019B220` with a key and a
/// mode word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80199E90`.
/// - Address: `0x80199E90`, extent `0x11C` bytes, ending at the `blr` at
///   `0x80199FA8`.
/// - Table: none - no data word points at `0x80199E90`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: `lwz r0,0x54(this)` seeds `mtctr`; the `bdnz` loop reads
///   `this+0x64+i*4` and keeps the address of the first zero word (zero when
///   the table is full); `0x8027B160(this, slot, key, 0)`; a zero at `[slot]`
///   returns `0`; `0x80275760([[*0x8042A488]+0x100], key)` supplies `r6`, and
///   `0x8019B220([0x8042A4A0], slot, arg5 == 0 ? [this+0x58] : arg5, r6)` runs;
///   the slot is returned.
///
/// # Arguments
/// * `this` - object holding the `+0x54` count and the `+0x64` table (r3).
/// * `key` - lookup word passed to `0x8027B160`/`0x80275760` (r4).
/// * `arg5` - explicit mode word; zero means read `[this+0x58]` (r5).
///
/// # Returns
/// The free slot address, or `0` when the table is full or registration
/// cleared it.
///
/// # Confidence
/// medium - the loop bounds, slot arithmetic and all four call targets are
/// literal; the callees' semantics are inferred from the argument flow.
pub unsafe fn acquire_empty_slot_80199e90(this: u32, key: u32, arg5: u32) -> u32 {
    let obj80199_e90 = Obj80199E90::at(this as usize);
    let count = obj80199_e90.unk_54();
    let mut slot = 0u32;
    let mut index = 0u32;
    while index < count {
        if Obj80199E90::at(this as usize).unk_64_by_4(index as usize) == 0 {
            slot = this.wrapping_add(0x64 + index * 4);
            break;
        }
        index += 1;
    }
    if slot == 0 {
        return 0;
    }
    platform::call4(0x8027_B160, this, slot, key, 0);
    if read_u32(slot as usize) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A488);
    let manager_view = Obj80199E90Manager::at(manager as usize);
    let table = manager_view.unk_100();
    let value = platform::call2(0x8027_5760, table, key);
    let mode = if arg5 != 0 {
        arg5
    } else {
        obj80199_e90.unk_58()
    };
    platform::call4(0x8019_B220, read_u32(0x8042_A4A0), slot, mode, value);
    slot
}

// ---------------------------------------------------------------------------
// 0x8019BA20 - select the entry size for state 5
// ---------------------------------------------------------------------------

/// For state `5`, stores the requested word at `+0x28` and calls `0x8019E7E0`
/// with the mode-dependent `(kind, size)` pair; a missing entry is first
/// created with size `40`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019BA20`.
/// - Address: `0x8019BA20`, extent `0xCC` bytes, ending at the `blr` at
///   `0x8019BAE8`.
/// - Table: none - no data word points at `0x8019BA20`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: `cmpi [this+0x14],5` guards everything; when `[this+0x28]` is
///   zero, `0x8019E7E0([0x8042A4B0],0,40,0)` runs and the size starts at `0`;
///   `[this+0x28] = arg4`; `arg4` 1/2/3 select `(2,40)`, `(4,20)`, `(8,140)`;
///   otherwise kind `1` uses size `120` when `(this+0x10)-6 <= 1` and the
///   current size (`40`, or `0` after the creation call) unchanged; finally
///   `0x8019E7E0([0x8042A4B0], kind, size, 0)`.
///
/// # Arguments
/// * `this` - object whose state word is `+0x14` (r3).
/// * `arg4` - value stored at `+0x28` and the selector for the size pair (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every compare, store and call is literal; the meaning of the
/// `kind`/`size` pair is inferred from the three fixed arms.
pub unsafe fn select_bgm_fade_8019ba20(this: u32, arg4: i32) {
    let obj8019_ba20 = Obj8019BA20::at(this as usize);
    if obj8019_ba20.unk_14() != 5 {
        return;
    }
    let existing = obj8019_ba20.unk_28();
    let mut size = 40u32;
    if existing == 0 {
        platform::call4(0x8019_E7E0, read_u32(0x8042_A4B0), 0, 40, 0);
        size = 0;
    }
    obj8019_ba20.set_unk_28(arg4 as u32);
    let (kind, size) = match arg4 {
        1 => (2u32, 40u32),
        2 => (4, 20),
        3 => (8, 140),
        _ => {
            let selector = obj8019_ba20.unk_10();
            let size = if selector.wrapping_sub(6) <= 1 {
                120
            } else {
                size
            };
            (1, size)
        }
    };
    platform::call4(0x8019_E7E0, read_u32(0x8042_A4B0), kind, size, 0);
}

// ---------------------------------------------------------------------------
// 0x8019C250 - report the mode-specific status id for state 17
// ---------------------------------------------------------------------------

/// For state `17`, resets the manager with id `1` and reports one of seven
/// status ids to `0x801954A0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019C250`.
/// - Address: `0x8019C250`, extent `0xDC` bytes, ending at the `blr` at
///   `0x8019C328`.
/// - Table: none - no data word points at `0x8019C250`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: `cmpi [this+0x14],17` guards the body;
///   `0x80195F10([0x8042A488],1)`; the `arg4` compare chain selects `1882`,
///   `1885`, `1904`, `1908`, `1905`, `1909` for `1..6` and `1910` otherwise
///   (`li r4`), each passed with `[0x8042A488]` to `0x801954A0`.
///
/// # Arguments
/// * `this` - object whose state word is `+0x14` (r3).
/// * `code` - selector `1..6`; anything else reports `1910` (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the guard, all seven constant ids and both call targets are
/// literal.
pub unsafe fn play_cue_for_code_8019c250(this: u32, code: i32) {
    let obj8019_c250 = Obj8019C250::at(this as usize);
    if obj8019_c250.unk_14() != 17 {
        return;
    }
    let manager = read_u32(0x8042_A488);
    platform::call2(0x8019_5F10, manager, 1);
    let status = match code {
        1 => 1882u32,
        2 => 1885,
        3 => 1904,
        4 => 1908,
        5 => 1905,
        6 => 1909,
        _ => 1910,
    };
    platform::call2(0x8019_54A0, manager, status);
}

// ---------------------------------------------------------------------------
// 0x8019C510 - apply the two-step audio level ramp for modes 13 and 26
// ---------------------------------------------------------------------------

/// Builds a temporary object from the manager, converts a signed integer to a
/// `0..=1` level and applies it either as one event (mode `13`) or as a pair
/// of complementary channel levels (mode `26`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019C510`.
/// - Address: `0x8019C510`, extent `0x160` bytes, ending at the `blr` at
///   `0x8019C66C`.
/// - Table: none - no data word points at `0x8019C510`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: `[mgr+0x908] != 0` returns (`mgr = [0x8042A488]`);
///   `0x8027FC50(r1+8, mgr+0x910)`; the `xoris`/`2^52+2^31` idiom converts
///   `arg4`, and `0x8019F050(value, 127.0, 0.0, 1.0, 0.0)` maps it; the
///   compare ladder against `1.0` (`r2-0x5280`) and `0.0` (`r2-0x5250`)
///   clamps it; `[0x8042A4B0]+0x10` is `13` (one `0x8019E9A0(system,5,level)`)
///   or `26` (two `0x8027F890(temp,1|2,5,level|1-level)` calls, each after a
///   reload of `[r1+8]`); `0x8027FD50(r1+8)` always runs last.
///
/// # Arguments
/// * `this` - unused object pointer; the body only checks the manager (r3).
/// * `code` - signed integer converted to the source level (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the guard, conversion, clamp, both mode tests and every call are
/// literal; the temporary object's size is bounded by the saved `r31` slot
/// (`r1+0x1C`) and its layout is unknown, so a five-word `GuestLocal` is used.
pub unsafe fn set_scaled_level_8019c510(this: u32, code: i32) {
    let manager = read_u32(0x8042_A488);
    let manager_view = Obj80199E90Manager::at(manager as usize);
    if manager_view.unk_908() != 0 {
        return;
    }
    let mut local = GuestLocal::new([0u32; 5]);
    let local_ptr = local.as_ptr() as u32;
    platform::call2(0x8027_FC50, local_ptr, manager.wrapping_add(0x910));
    let raw = platform::guest_fn!(0x8019_F050, fn(f32, f32, f32, f32, f32) -> f32)(
        code as f32,
        127.0,
        0.0,
        1.0,
        0.0,
    );
    let mut level = 1.0f32;
    if raw <= 1.0 {
        if raw >= 0.0 {
            level = raw;
        } else {
            level = 0.0;
        }
    }
    let system = read_u32(0x8042_A4B0);
    let system_view = Obj8019C510System::at(system as usize);
    let mode = system_view.unk_10();
    if mode == 13 {
        platform::guest_fn!(0x8019_E9A0, fn(u32, u32, f32))(system, 5, level);
    } else if mode == 26 {
        let mut object = local[0];
        if object != 0 {
            platform::guest_fn!(0x8027_F890, fn(u32, u32, u32, f32))(object, 1, 5, level);
            object = local[0];
            if object != 0 {
                platform::guest_fn!(0x8027_F890, fn(u32, u32, u32, f32))(
                    object,
                    2,
                    5,
                    1.0 - level,
                );
            }
        }
    }
    platform::call1(0x8027_FD50, local_ptr);
}

// ---------------------------------------------------------------------------
// 0x8019C920 - reset the manager list and clear this object's flags
// ---------------------------------------------------------------------------

/// Releases every non-head entry of the manager's `+0x5BC` list, runs
/// `0x8019D480` on `this`, then sets `+0x3D`/`+0x3E` and clears bit `0x04` of
/// the `+0x30` flag byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019C920`.
/// - Address: `0x8019C920`, extent `0x94` bytes, ending at the `blr` at
///   `0x8019C9B0`.
/// - Table: none - no data word points at `0x8019C920`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: `0x80195F10([0x8042A488],0)`; the `index < [[mgr+0x5BC]+0x3C]`
///   loop skips index `0`, calls `0x80278780(list,index)` and passes the
///   returned object with `0` to `0x8027A7D0`; then `0x8019D480(this)`,
///   `[this+0x3D]=1`, `[this+0x3E]=1`, `[this+0x30] &= 0xFB`.
///
/// # Arguments
/// * `this` - object whose `+0x30`/`+0x3D`/`+0x3E` bytes are reset (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the loop bounds, call targets and byte stores are literal; the
/// list object is inferred to be the `+0x5BC` manager field because the
/// original loads it there.
pub unsafe fn reset_list_state_8019c920(this: u32) {
    let obj8019_c920 = Obj8019C920::at(this as usize);
    let manager = read_u32(0x8042_A488);
    let manager_view = Obj80199E90Manager::at(manager as usize);
    platform::call2(0x8019_5F10, manager, 0);
    let list = manager_view.unk_5bc();
    let list_view = Obj8019C920List::at(list as usize);
    let count = list_view.unk_3c();
    let mut index = 0u32;
    while index < count {
        if index != 0 {
            let entry = platform::call2(0x8027_8780, list, index);
            platform::call2(0x8027_A7D0, entry, 0);
        }
        index += 1;
    }
    platform::call1(0x8019_D480, this);
    let flags = obj8019_c920.unk_30();
    obj8019_c920.set_unk_3d(1);
    obj8019_c920.set_unk_3e(1);
    obj8019_c920.set_unk_30(flags & 0xFB);
}

// ---------------------------------------------------------------------------
// 0x8019CC70 - release the manager list and reset the mode word
// ---------------------------------------------------------------------------

/// Releases every non-head entry of the manager's `+0x5BC` list, then resets
/// the list at two levels using `30` (or `50` when `[this+0x34] == 3`), clears
/// `[this+0x34]` and bit `0x80` of the `+0x30` flag byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019CC70`.
/// - Address: `0x8019CC70`, extent `0xB4` bytes, ending at the `blr` at
///   `0x8019CD20`.
/// - Table: none - no data word points at `0x8019CC70`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: `r31 = 30`, raised to `50` when `[this+0x34] == 3`; the
///   `index < [[mgr+0x5BC]+0x3C]` loop calls `0x80278780(list,index)` and
///   `0x8027A850(entry,0,10)`; `0x8019E9A0([0x8042A4B0],r31,1.0)`;
///   `0x80196150([0x8042A488],r31,1.0)`; `[this+0x34]=0`; `[this+0x30] =
///   old & 0xFE`.
///
/// # Arguments
/// * `this` - object whose `+0x30`/`+0x34` words are reset (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the loop bounds, both level calls, the `1.0` argument and the
/// byte mask are literal; the level semantics are inferred.
pub unsafe fn fade_list_and_set_level_8019cc70(this: u32) {
    let obj8019_c920 = Obj8019C920::at(this as usize);
    let mut level = 30u32;
    if obj8019_c920.unk_34() == 3 {
        level = 50;
    }
    let manager = read_u32(0x8042_A488);
    let manager_view = Obj80199E90Manager::at(manager as usize);
    let list = manager_view.unk_5bc();
    let list_view = Obj8019C920List::at(list as usize);
    let count = list_view.unk_3c();
    let mut index = 0u32;
    while index < count {
        let entry = platform::call2(0x8027_8780, list, index);
        platform::call3(0x8027_A850, entry, 0, 10);
        index += 1;
    }
    platform::guest_fn!(0x8019_E9A0, fn(u32, u32, f32))(read_u32(0x8042_A4B0), level, 1.0);
    platform::guest_fn!(0x8019_6150, fn(u32, u32, f32))(manager, level, 1.0);
    obj8019_c920.set_unk_34(0);
    let flags = obj8019_c920.unk_30();
    obj8019_c920.set_unk_30(flags & 0xFE);
}

// ---------------------------------------------------------------------------
// 0x8019C4D0 - empty leaf between 0x8019C4C8 and 0x8019C4E0
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019C4D0`.
/// - Address: `0x8019C4D0`, extent `4` bytes, the single word `blr` at
///   `0x8019C4D0`; the preceding two words are zero, the following three words
///   are zero, between the `0x8019C4C8` epilogue and `0x8019C4E0`.
/// - Table: none - no data word points at `0x8019C4D0`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and zero words surround it.
pub unsafe fn noop_8019c4d0() {}

// ---------------------------------------------------------------------------
// 0x801AC698 - empty leaf after the 0x801AC5xx cache-loop padding
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801AC698`.
/// - Address: `0x801AC698`, extent `4` bytes, the single word `blr` at
///   `0x801AC698`; twelve `nop`s precede it (after the `0x801AC65C` `dcbz`
///   loop) and a zero word follows before the 32-byte-aligned `0x801AC6A0`
///   body.
/// - Table: none - no data word points at `0x801AC698`; found by
///   `scan-text.mjs` (unreferenced `.text` start).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the word is one `blr` with zero after it; the twelve-word `nop`
/// run before it is alignment padding, so the start is treated as an empty
/// leaf rather than the tail of the `0x801AC65C` loop.
pub unsafe fn noop_801ac698() {}

// ===========================================================================
// Lane P51 (refslices/r17) - 9 unreferenced `blr` leaves in
// `0x801F8810..0x801FA838`
// ===========================================================================
//
// Nine 4-byte leaves found by `scan-text.mjs` in executable `.text` that no
// data word in `main.dol` names. Each start was re-read from
// `work/dol/main.elf`: the body is exactly one `blr` (`0x4E800020`), the
// preceding word is a branch or the tail branch of the neighbouring body, and
// the following bytes are zero padding or the next function's first word. No
// argument was invented.

// ---------------------------------------------------------------------------
// 0x801F8810 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F8810`.
/// - Address: `0x801F8810`, extent `4` bytes, the single word `blr` at
///   `0x801F8810`; the preceding word is the `b 0x801F9F30` at `0x801F880C`,
///   three zero words follow, and the next body starts at `0x801F8820`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data, and
/// the neighbours are a tail branch and zero padding.
pub unsafe fn noop_801f8810() {}

// ---------------------------------------------------------------------------
// 0x801F9D24 - empty leaf in the trace-guard record
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F9D24`.
/// - Address: `0x801F9D24`, extent `4` bytes, the single word `blr` at
///   `0x801F9D24`; the preceding word is the `b 0x801F9C50` that ends the
///   trace guard at `0x801F9D10`, two zero words follow, and the next guard
///   starts at `0x801F9D30`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`); it is the `+0x14` slot of the 0x20-byte trace-guard
///   record, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbours are a tail
/// branch and zero padding; whether the original source had a named empty
/// function or a release-mode trace stub is not recorded in the binary.
pub unsafe fn noop_801f9d24() {}

// ---------------------------------------------------------------------------
// 0x801F9D44 - empty leaf in the trace-guard record
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F9D44`.
/// - Address: `0x801F9D44`, extent `4` bytes, the single word `blr` at
///   `0x801F9D44`; the preceding word is the `b 0x801F9C50` that ends the
///   trace guard at `0x801F9D30`, two zero words follow, and the next guard
///   starts at `0x801F9D50`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`); it is the `+0x14` slot of the 0x20-byte trace-guard
///   record, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbours are a tail
/// branch and zero padding; whether the original source had a named empty
/// function or a release-mode trace stub is not recorded in the binary.
pub unsafe fn noop_801f9d44() {}

// ---------------------------------------------------------------------------
// 0x801F9D64 - empty leaf in the trace-guard record
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F9D64`.
/// - Address: `0x801F9D64`, extent `4` bytes, the single word `blr` at
///   `0x801F9D64`; the preceding word is the `b 0x801F9C50` that ends the
///   trace guard at `0x801F9D50`, two zero words follow, and the next guard
///   starts at `0x801F9D70`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`); it is the `+0x14` slot of the 0x20-byte trace-guard
///   record, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbours are a tail
/// branch and zero padding; whether the original source had a named empty
/// function or a release-mode trace stub is not recorded in the binary.
pub unsafe fn noop_801f9d64() {}

// ---------------------------------------------------------------------------
// 0x801F9D84 - empty leaf in the trace-guard record
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F9D84`.
/// - Address: `0x801F9D84`, extent `4` bytes, the single word `blr` at
///   `0x801F9D84`; the preceding word is the `b 0x801F9C50` that ends the
///   trace guard at `0x801F9D70`, two zero words follow, and the next guard
///   starts at `0x801F9D90`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`); it is the `+0x14` slot of the 0x20-byte trace-guard
///   record, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbours are a tail
/// branch and zero padding; whether the original source had a named empty
/// function or a release-mode trace stub is not recorded in the binary.
pub unsafe fn noop_801f9d84() {}

// ---------------------------------------------------------------------------
// 0x801F9DA4 - empty leaf in the trace-guard record
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F9DA4`.
/// - Address: `0x801F9DA4`, extent `4` bytes, the single word `blr` at
///   `0x801F9DA4`; the preceding word is the `b 0x801F9C50` that ends the
///   trace guard at `0x801F9D90`, two zero words follow, and the next guard
///   starts at `0x801F9DB0`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`); it is the `+0x14` slot of the 0x20-byte trace-guard
///   record, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbours are a tail
/// branch and zero padding; whether the original source had a named empty
/// function or a release-mode trace stub is not recorded in the binary.
pub unsafe fn noop_801f9da4() {}

// ---------------------------------------------------------------------------
// 0x801F9DC4 - empty leaf in the trace-guard record
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F9DC4`.
/// - Address: `0x801F9DC4`, extent `4` bytes, the single word `blr` at
///   `0x801F9DC4`; the preceding word is the `b 0x801F9C50` that ends the
///   trace guard at `0x801F9DB0`, two zero words follow, and the next guard
///   starts at `0x801F9DD0`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`); it is the `+0x14` slot of the 0x20-byte trace-guard
///   record, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbours are a tail
/// branch and zero padding; whether the original source had a named empty
/// function or a release-mode trace stub is not recorded in the binary.
pub unsafe fn noop_801f9dc4() {}

// ---------------------------------------------------------------------------
// 0x801F9DE4 - empty leaf in the trace-guard record
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801F9DE4`.
/// - Address: `0x801F9DE4`, extent `4` bytes, the single word `blr` at
///   `0x801F9DE4`; the preceding word is the `b 0x801F9C50` that ends the
///   trace guard at `0x801F9DD0`, two zero words follow, and the next body
///   starts with `lis r4,0x803D` at `0x801F9DF0`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`); it is the `+0x14` slot of the 0x20-byte trace-guard
///   record, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbours are a tail
/// branch and zero padding; whether the original source had a named empty
/// function or a release-mode trace stub is not recorded in the binary.
pub unsafe fn noop_801f9de4() {}

// ---------------------------------------------------------------------------
// 0x801FA838 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801FA838`.
/// - Address: `0x801FA838`, extent `4` bytes, the single word `blr` at
///   `0x801FA838`; the preceding word is the `b 0x801FA95C` that ends
///   `0x801FA81C`, and the next body starts with `lis r5,0x803D` at
///   `0x801FA83C`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data, and
/// the neighbours are a tail branch and the next body.
pub unsafe fn noop_801fa838() {}

// ---------------------------------------------------------------------------
// 0x80184AF0 - rebind the layout picture through the +0x28 child
// ---------------------------------------------------------------------------

/// Rebuilds the `+0x4C` picture binding: calls virtual slot `+0x60`, resolves
/// the `+0xCE` picture through `0x8017E870`, forwards it to the `+0x28` child's
/// virtual slot `+0x0C`, runs `0x8017E920`, then hands the `0x801845A0` pair
/// and four selector words to `0x8017EF70`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80184AF0`.
/// - Address: `0x80184AF0`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x80184BC8`; the preceding word is zero.
/// - Table: slot `4` of the run at `0x8032B380` (word at `0x8032B390`), role
///   unknown.
/// - Observed: the body is gated on `[this+0x28] != 0`; `lwz r12,0(r3)` /
///   `lwz r12,0x60(r12)` / `bcctr` runs slot `+0x60`; `0x8017E870(this+0xD4,
///   lbz +0xCE)`; the child at `+0x28` gets slot `+0x0C` with `(r4, r5) =
///   (result, lbz +0xCE)`; `0x8017E920(result, lbz +0xE5)`; `r30` is
///   `this+0xD4` when that result is non-zero else `0`; `0x801845A0(this)`
///   returns two words stored at `r1+8`/`r1+0xC`; `0x8017EF70(r1+8,
///   this+0x4C, lbz +0xE5, [this+0xE8], r30, lbz +0xCE)`.
///
/// # Arguments
/// * `this` - layout object with the `+0x28` child, `+0x4C` binding,
///   `+0xCE`/`+0xE5` selectors and the `+0xD4` picture block (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, slot and selector is literal; the named picture roles
/// are inferred from the `+0xD4`/`+0x4C` offsets.
pub unsafe fn draw_layout_picture_80184af0(this: u32) {
    let nw4hbmlyt_picture = Nw4hbmlytPicture::at(this as usize);
    if nw4hbmlyt_picture.unk_28() == 0 {
        return;
    }
    let vtable = read_u32(this as usize);
    let method = read_u32(vtable as usize + 0x60);
    platform::call1(method as usize, this);

    let selector = nw4hbmlyt_picture.unk_ce() as u32;
    let picture = platform::call2(0x8017_E870, this.wrapping_add(0xD4), selector);
    let child = nw4hbmlyt_picture.unk_28();
    let child_vtable = read_u32(child as usize);
    let child_method = read_u32(child_vtable as usize + 0x0C);
    let handle = platform::call3(child_method as usize, child, picture, selector);

    let part = nw4hbmlyt_picture.unk_e5() as u32;
    platform::call2(0x8017_E920, handle, part);

    let texture = if handle != 0 { this.wrapping_add(0xD4) } else { 0 };
    let extra = nw4hbmlyt_picture.unk_e8();
    let pair = platform::guest_fn!(0x8018_45A0, fn(u32) -> u64)(this);
    let words = GuestLocal::at_frame(8, [(pair >> 32) as u32, pair as u32]);
    platform::call6(
        0x8017_EF70,
        words.as_ptr() as u32,
        this.wrapping_add(0x4C),
        part,
        extra,
        texture,
        nw4hbmlyt_picture.unk_ce() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x801FB84C - notify the 0x803D1798 hook and allocate a 0x110-byte record
// ---------------------------------------------------------------------------

/// Calls the global hook at `0x803D1798` with `(2, this+8)`, allocates
/// `0x110` bytes through `0x801F6FB0`, tags the record with `0x207` and runs
/// its initialiser `0x801FA850`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801FB84C`.
/// - Address: `0x801FB84C`, extent `80` bytes, ending at the `bclr 20,0` at
///   `0x801FB898`; the preceding word is the tail `bcctr 20,0` at
///   `0x801FB848`.
/// - Table: slot `8` of the run at `0x802F6EF0` (word at `0x802F6F10`), role
///   unknown.
/// - Observed: `lis r4,0x803D` / `lwz r12,0x1798(r4)` / `addi r4,r3,8` /
///   `li r3,2` / `bcctr`; `li r3,0x110` / `bl 0x801F6FB0`; when non-zero,
///   `li r0,0x207` / `sth r0,0(r3)` / `bl 0x801FA850` with `r3` unchanged.
///
/// # Arguments
/// * `this` - owner whose `+8` block is passed to the hook (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both calls, the `(2, this+8)` argument pair, the size and the
/// `0x207` tag are literal.
pub unsafe fn send_bta_message_0207_801fb84c(this: u32) {
    let hook = read_u32(0x803D_1798);
    platform::call2(hook as usize, 2, this.wrapping_add(8));
    let record = platform::call1(0x801F_6FB0, 0x110);
    let record_view = Obj801FB84C::at(record as usize);
    if record != 0 {
        record_view.set_unk_0(0x207);
        platform::call1(0x801F_A850, record);
    }
}

// ===========================================================================
// Lane P82 (unreferenced `.text` slice `v12`) - seven empty leaves and one
// pool initialiser in `0x80195FA4..0x801B50E4`
// ===========================================================================
//
// The slice's 28 prologue-shaped words are mostly interior labels: six
// compare-chain default arms, eight loop-exit epilogues and one unreachable
// slot. Seven lone `blr` words sit after a tail branch in a zero-padded slot
// and are written as empty leaves. One `stwu` start initialises three pools;
// the remaining five starts are formatter/exception bodies too oblique to
// settle (see `work/phase15/lane-P82.md`). Each extent below was measured by
// recursive descent on `work/dol/main.elf`.
// ---------------------------------------------------------------------------
// 0x80195FA4 - empty leaf after the `0x80266440` tail branch
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80195FA4`.
/// - Address: `0x80195FA4`, extent 4 bytes, ending at the `blr` at
///   `0x80195FA4`; the following eight bytes are zero alignment and the next
///   body starts at `0x80195FB0`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the tail
///   `b 0x80266440` at `0x80195FA0`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the four bytes are exactly one `blr` and the neighbouring words are
/// a tail branch and zero padding.
pub unsafe fn noop_80195fa4() {}

// ---------------------------------------------------------------------------
// 0x80196578 - empty leaf after the `0x80267420` tail branch
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80196578`.
/// - Address: `0x80196578`, extent 4 bytes, ending at the `blr` at
///   `0x80196578`; the following word is zero and the leaf body at
///   `0x80196580` starts next.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the tail
///   `b 0x80267420` at `0x80196574`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the four bytes are exactly one `blr` and the neighbouring words are
/// a tail branch and zero.
pub unsafe fn noop_80196578() {}

// ---------------------------------------------------------------------------
// 0x801965AC - empty leaf between two bodies
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801965AC`.
/// - Address: `0x801965AC`, extent 4 bytes, ending at the `blr` at
///   `0x801965AC`; there is no alignment padding - the next body's first
///   instruction (`li r0,0`) is at `0x801965B0`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the tail
///   `b 0x80267420` at `0x801965A8`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the four bytes are exactly one `blr` and it is bounded by a tail
/// branch and the next body.
pub unsafe fn noop_801965ac() {}

// ---------------------------------------------------------------------------
// 0x8019C500 - empty leaf after the `0x80196550` tail branch
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019C500`.
/// - Address: `0x8019C500`, extent 4 bytes, ending at the `blr` at
///   `0x8019C500`; the following twelve bytes are zero alignment and the next
///   body starts at `0x8019C510`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the tail
///   `b 0x80196550` at `0x8019C4FC`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the four bytes are exactly one `blr` and the neighbouring words are
/// a tail branch and zero padding.
pub unsafe fn noop_8019c500() {}

// ---------------------------------------------------------------------------
// 0x8019D2C0 - empty leaf after the `0x80266250` tail branch
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019D2C0`.
/// - Address: `0x8019D2C0`, extent 4 bytes, ending at the `blr` at
///   `0x8019D2C0`; the following twelve bytes are zero alignment and the next
///   body starts at `0x8019D2D0`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the tail
///   `b 0x80266250` at `0x8019D2BC`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the four bytes are exactly one `blr` and the neighbouring words are
/// a tail branch and zero padding.
pub unsafe fn noop_8019d2c0() {}

// ---------------------------------------------------------------------------
// 0x801A1CD0 - empty leaf after the `0x801B5D80` tail branch
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801A1CD0`.
/// - Address: `0x801A1CD0`, extent 4 bytes, ending at the `blr` at
///   `0x801A1CD0`; the following twelve bytes are zero alignment and the next
///   body starts at `0x801A1CE0`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the tail
///   `b 0x801B5D80` at `0x801A1CCC`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the four bytes are exactly one `blr` and the neighbouring words are
/// a tail branch and zero padding.
pub unsafe fn noop_801a1cd0() {}

// ---------------------------------------------------------------------------
// 0x801B50E4 - empty leaf after the `0x801B4EA0` tail branch
// ---------------------------------------------------------------------------

/// Empty `blr` leaf; returns immediately and reads no argument register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801B50E4`.
/// - Address: `0x801B50E4`, extent 4 bytes, ending at the `blr` at
///   `0x801B50E4`; the following eight bytes are zero alignment and the next
///   body starts at `0x801B50F0`.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the preceding word is the tail
///   `b 0x801B4EA0` at `0x801B50E0`.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the four bytes are exactly one `blr` and the neighbouring words are
/// a tail branch and zero padding.
pub unsafe fn noop_801b50e4() {}

// ---------------------------------------------------------------------------
// 0x801A2EA0 - initialise three linked pools and flush the first
// ---------------------------------------------------------------------------

/// Clears three fixed-stride pools and links one record per entry, then
/// flushes the first pool through `0x801AC470`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801A2EA0`.
/// - Address: `0x801A2EA0`, extent 652 bytes, ending at the `blr` at
///   `0x801A3128` after `addi r1,r1,0x30`; the preceding word is the
///   alignment branch `b 0x801A2EA0` at `0x801A2E9C` and the word after the
///   body is zero.
/// - Table: none - no data word names the address (found by
///   `work/phase15/scan-text.mjs`); the file is reached by the self-branch at
///   `0x801A2E9C` only.
/// - Observed: `__savegprlr_25` (`0x802DCD6C`, removed); reads the bus clock
///   at `0x800000F8`, forms `hi = mulhwu(0x8904FD51, clock)`, stores
///   `((clock-hi)>>1)+hi >> 9` at `0x8042A620`, zeroes `0x8042A61C`; clears
///   `count*80`, `count*16` and `count*90` **words** at `0x8042A608`,
///   `0x8042A60C`, `0x8042A610` with `count = [0x8042A614]`; for each entry
///   stores `+0x18=0`, `+0x24=pool B+0x40*i`, `+0x1C=0x18A824`,
///   `+0x0C=1`, zero halfwords `+0x38`,`+0x6C`,`+0xE2`,`+0xEA`,`+0xFE`,
///   `+0x132..+0x13C`, the record's `+0x28/+0x2A` next-pointer halves (zero
///   on the last entry), `+0x2C/+0x2E` pool-A halves, `+0x6E/+0x70` pool-B
///   halves, the matching halves at pool A `+0/+2/+4/+6/+46/+48`, then
///   `0x801A0240(record)`; finally `0x801AC470(pool A, count*0x140)`.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every loop count, stride, offset and call is literal; the pool
/// roles (three parallel arrays of 0x140/0x40/0x168-byte records) are inferred
/// from the strides and from `0x801AC470` only flushing the first.
pub unsafe fn init_record_pools_801a2ea0() {
    let bus_clock = read_u32(0x8000_00F8);
    let count = read_u32(0x8042_A614);
    let hi = ((0x8904_FD51u64 * bus_clock as u64) >> 32) as u32;
    let seed = (bus_clock.wrapping_sub(hi) >> 1).wrapping_add(hi) >> 9;
    write_u32(0x8042_A61C, 0);
    write_u32(0x8042_A620, seed);

    let pool_a = read_u32(0x8042_A608);
    let pool_b = read_u32(0x8042_A60C);
    let pool_c = read_u32(0x8042_A610);
    let words_a = count.wrapping_mul(80);
    let words_b = count.wrapping_mul(16);
    let words_c = count.wrapping_mul(90);
    let mut i = 0u32;
    while i < words_a {
        write_u32(pool_a.wrapping_add(i.wrapping_mul(4)) as usize, 0);
        i += 1;
    }
    i = 0;
    while i < words_b {
        write_u32(pool_b.wrapping_add(i.wrapping_mul(4)) as usize, 0);
        i += 1;
    }
    i = 0;
    while i < words_c {
        write_u32(pool_c.wrapping_add(i.wrapping_mul(4)) as usize, 0);
        i += 1;
    }

    let mut index = 0u32;
    while index < read_u32(0x8042_A614) {
        let pool_a = read_u32(0x8042_A608);
        let pool_b = read_u32(0x8042_A60C);
        let pool_c = read_u32(0x8042_A610);
        let record = pool_c.wrapping_add(index.wrapping_mul(0x168));
        let elems = pool_a.wrapping_add(index.wrapping_mul(0x140));
        let elems_view = Obj801A2EA0::at(elems as usize);
        let pairs = pool_b.wrapping_add(index.wrapping_mul(0x40));

        write_u32(record.wrapping_add(0x18) as usize, index);
        write_u32(record.wrapping_add(0x24) as usize, pairs);
        write_u16(record.wrapping_add(0x38) as usize, 0);
        write_u16(record.wrapping_add(0x6C) as usize, 0);
        write_u32(record.wrapping_add(0x1C) as usize, 0x18a8_0024);
        for offset in [
            0xE2u32, 0xEA, 0xFE, 0x13C, 0x132, 0x134, 0x136, 0x138, 0x13A,
        ] {
            write_u16(record.wrapping_add(offset) as usize, 0);
        }

        if index == read_u32(0x8042_A614).wrapping_sub(1) {
            elems_view.set_unk_0(0);
            write_u16(elems.wrapping_add(2) as usize, 0);
            write_u16(record.wrapping_add(0x28) as usize, 0);
            write_u16(record.wrapping_add(0x2A) as usize, 0);
        } else {
            let next = elems.wrapping_add(0x140);
            let next_hi = (next >> 16) as u16;
            write_u16(record.wrapping_add(0x28) as usize, next_hi);
            write_u16(record.wrapping_add(0x2A) as usize, next as u16);
            elems_view.set_unk_0(next_hi);
            write_u16(elems.wrapping_add(2) as usize, next as u16);
        }

        let elems_hi = (elems >> 16) as u16;
        write_u16(record.wrapping_add(0x2C) as usize, elems_hi);
        write_u16(record.wrapping_add(0x2E) as usize, elems as u16);
        write_u16(elems.wrapping_add(4) as usize, elems_hi);
        write_u16(elems.wrapping_add(6) as usize, elems as u16);

        let pairs_hi = (pairs >> 16) as u16;
        write_u16(record.wrapping_add(0x6E) as usize, pairs_hi);
        write_u16(record.wrapping_add(0x70) as usize, pairs as u16);
        write_u16(elems.wrapping_add(0x46) as usize, pairs_hi);
        write_u16(elems.wrapping_add(0x48) as usize, pairs as u16);

        write_u32(record.wrapping_add(0x0C) as usize, 1);
        platform::call1(0x801A_0240, record);
        index += 1;
    }

    platform::call2(
        0x801A_C470,
        read_u32(0x8042_A608),
        read_u32(0x8042_A614).wrapping_mul(0x140),
    );
}

// ===========================================================================
// Lane P95 (deferred slice `work/phase15/deferred/d06.tsv`) - two 452-byte
// record formatters in `0x8018CEB0..0x8018FA30`
// ===========================================================================
//
// Both bodies format one argument pair into a small buffer, copy the 0x60-byte
// record at `this` onto the original's `r1+8` stack slot, run one of the two
// record-update routines on the copy, and commit the returned `+0x2C`/`+0x30`
// floats back. They differ only in the formatter and update addresses. Extents
// were walked to each body's own `bclr 20,0` on `work/dol/main.elf`.

// ---------------------------------------------------------------------------
// 0x8018CEB0 - format `arg4`/`arg5`, update the record through 0x8018DA40
// ---------------------------------------------------------------------------

/// Formats `arg4`/`arg5` into a 256-byte buffer, updates a stack copy of the
/// `0x60`-byte record through `0x8018DA40` and commits its two floats.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018CEB0`.
/// - Address: `0x8018CEB0`, extent 452 bytes, ending at the `bclr 20,0` at
///   `0x8018D070`.
/// - Table: none - no data word names the address; `work/phase15/deferred/d06.tsv`
///   lists it as a deferred start, and the preceding word is zero.
/// - Observed: `[0x80378060]` selects the buffer (when zero, `stwux` reserves
///   `[0x8032C938]` = `0x100` bytes and the buffer is `r1+8`);
///   `bl 0x802E15DC(buffer, 0x100, arg4, arg5)` returns the formatted length;
///   the body copies `this[0x00..0x60)` to `r1+8`; `bl 0x8018DA40(copy, buffer,
///   length)` returns the update float; `0x80189E60`/`0x80189E50` read the
///   copy's `+0x30`/`+0x2C`, `0x80189E00(this,low,high)` commits them, and
///   `0x80188D90(copy,0)` releases the copy; the update float is returned.
///
/// # Arguments
/// * `this` - the `0x60`-byte record (r3).
/// * `arg4` - format/string argument forwarded to the formatter (r4).
/// * `arg5` - value argument forwarded to the formatter (r5).
///
/// # Returns
/// The `f32` returned by `0x8018DA40`.
///
/// # Confidence
/// medium - the buffer selection, `0x100` size, copy extent, all call targets
/// and the committed fields are literal; when the global slot is zero the
/// formatted buffer is host-managed instead of the original's `stwux` stack
/// area, and the two record methods' field names are inferred.
pub unsafe fn call_lane_p95_formatted_record_8018ceb0(this: u32, arg4: u32, arg5: u32) -> f32 {
    lane_p95_formatted_record(0x802E_15DC, 0x8018_DA40, 0x8037_8060, 0x8032_C938, this, arg4, arg5)
}

// ---------------------------------------------------------------------------
// 0x8018F870 - format `arg4`/`arg5`, update the record through 0x80190420
// ---------------------------------------------------------------------------

/// Twin of `0x8018CEB0`: same formatted-string/record-copy/commit shape, with
/// the formatter `0x802E4390`, update `0x80190420` and buffer slot
/// `0x80378068`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018F870`.
/// - Address: `0x8018F870`, extent 452 bytes, ending at the `bclr 20,0` at
///   `0x8018FA30`.
/// - Table: none - no data word names the address; `work/phase15/deferred/d06.tsv`
///   lists it as a deferred start, and the preceding word is zero.
/// - Observed: identical shape to `0x8018CEB0`; the buffer comes from
///   `[0x80378068]` (or `stwux` of `[0x8032C93C]` = `0x100` bytes);
///   `bl 0x802E4390(buffer, 0x100, arg4, arg5)`; the `this[0x00..0x60)` copy;
///   `bl 0x80190420(copy, buffer, length)`; `0x80189E60`/`0x80189E50` read
///   `+0x30`/`+0x2C`; `0x80189E00` commits them; `0x80188D90(copy,0)`.
///
/// # Arguments
/// * `this` - the `0x60`-byte record (r3).
/// * `arg4` - format/string argument forwarded to the formatter (r4).
/// * `arg5` - value argument forwarded to the formatter (r5).
///
/// # Returns
/// The `f32` returned by `0x80190420`.
///
/// # Confidence
/// medium - instruction-for-instruction the twin of `0x8018CEB0`; only the two
/// helper addresses and the buffer slot differ, and the buffer placement has
/// the same host-managed fallback.
pub unsafe fn call_lane_p95_formatted_record_8018f870(this: u32, arg4: u32, arg5: u32) -> f32 {
    lane_p95_formatted_record(0x802E_4390, 0x8019_0420, 0x8037_8068, 0x8032_C93C, this, arg4, arg5)
}

/// Shared body of `0x8018CEB0`/`0x8018F870`.
unsafe fn lane_p95_formatted_record(
    formatter: usize,
    update: usize,
    buffer_slot: usize,
    size_slot: usize,
    this: u32,
    arg4: u32,
    arg5: u32,
) -> f32 {
    let scratch = GuestLocal::new([0u8; 0x100]);
    let stored = read_u32(buffer_slot);
    let buffer = if stored != 0 {
        stored
    } else {
        scratch.as_ptr() as u32
    };
    let size = read_u32(size_slot);
    let length = platform::guest_fn!(formatter, fn(u32, u32, u32, u32) -> u32)(
        buffer, size, arg4, arg5,
    );
    let record = GuestLocal::at_frame(8, [0u32; 24]);
    let copy = record.as_ptr() as u32;
    lane_p48_copy_record(copy as usize, this);
    let result = platform::guest_fn!(update, fn(u32, u32, u32) -> f32)(copy, buffer, length);
    let high = platform::guest_fn!(0x8018_9E60, fn(u32) -> f32)(copy);
    let low = platform::guest_fn!(0x8018_9E50, fn(u32) -> f32)(copy);
    platform::guest_fn!(0x8018_9E00, fn(u32, f32, f32))(this, low, high);
    platform::call2(0x8018_8D90, copy, 0);
    result
}

// ===========================================================================
// Lane P99 - data-referenced slice `work/phase15/w2/w03.tsv` - sound-slot
// dispatchers `0x80198870` and `0x801995A0`
// ===========================================================================
//
// Both starts begin with the standard `stwu r1` prologue, are preceded by a
// zero word, and are named by the 11-word table at `0x8030F0C0`/`0x8030F128`.
// They are byte-identical apart from the `1.0f` slot they read for a new
// record (`SDA2-0x52B8` vs `SDA2-0x52B0`), so the body is shared.

/// Finds or allocates a 20-byte sound-event slot for `id` and runs the
/// `0x80197400` dispatcher on it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80198870`.
/// - Address: `0x80198870`, extent 620 bytes, ending at the `bclr 20,0` at
///   `0x80198AD8`; the next start is `0x80198AE0`.
/// - Table: slot `10` of `0x8030F128` (word at `0x8030F150`), role unknown; a
///   second data word names it at `0x8032E030`.
/// - Observed: `0x8019DC90([SDA1-0x51D8])` must be non-zero; a `+0x54`-count
///   loop over 20-byte records at `+0x64` matches `id` at `[rec+0x9C]`, a
///   non-zero kind, and `[rec+0x68]`; when nothing matches it reads the
///   `0x80275760` mask, counts matching ids up to that mask, allocates the first
///   empty record (`[rec+0x68]=kind`, `[rec+0x70]=1.0f`), then calls
///   `0x8027B1C0`, `0x80196190`, and, when `0x80275770` returns `1`, builds and
///   releases a `0x80272C40` handle around two `0x80272A10` calls; finally
///   `0x80197400(this, slot, id, arg6)` runs.
///
/// # Arguments
/// * `this` - sound manager/record block (r3).
/// * `id` - slot id compared against `[rec+0x9C]` (r4).
/// * `kind` - non-zero kind stored at `[rec+0x68]` (r5).
/// * `arg4` - handle argument forwarded to `0x80196190` (r6).
/// * `arg5` - value forwarded to the first `0x80272A10` (r7).
/// * `arg6` - word forwarded to `0x80197400` (r8).
///
/// # Returns
/// The selected 20-byte record address, or zero.
///
/// # Side effects
/// May allocate a slot, run the `0x80197400` dispatcher and issue the
/// `0x80272C40`/`0x80272A10`/`0x80272D40` note update.
///
/// # Safety
/// `this` must be the live sound block; every non-zero `[rec+0x64]` must expose
/// `+0x9C`, and the callees must be callable.
///
/// # Confidence
/// medium - every count, offset, helper address and store is literal; the
/// record roles are inferred from the `+0x54`/`+0x64`/20-byte layout.
pub unsafe fn start_common_enemy_object_sound_80198870(
    this: u32,
    id: u32,
    kind: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
) -> u32 {
    lane_p99_sound_slot_event(
        this,
        id,
        kind,
        arg4,
        arg5,
        arg6,
        crate::boot::entry::SDA2_BASE - 0x52B8,
    )
}

/// Twin of [`start_common_enemy_object_sound_80198870`], allocating with the `SDA2-0x52B0` `1.0f` slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801995A0`.
/// - Address: `0x801995A0`, extent 620 bytes, ending at the `bclr 20,0` at
///   `0x80199808`; the next start is `0x80199810`.
/// - Table: slot `10` of `0x8030F0C0` (word at `0x8030F0E8`), role unknown; a
///   second data word names it at `0x8032E0A8`.
/// - Observed: instruction-for-instruction the body of `0x80198870`; the only
///   differing word is the new-record constant at `0x80199714` (`SDA2-0x52B0`
///   instead of `SDA2-0x52B8`).
///
/// # Arguments
/// * `this` - sound manager/record block (r3).
/// * `id` - slot id compared against `[rec+0x9C]` (r4).
/// * `kind` - non-zero kind stored at `[rec+0x68]` (r5).
/// * `arg4` - handle argument forwarded to `0x80196190` (r6).
/// * `arg5` - value forwarded to the first `0x80272A10` (r7).
/// * `arg6` - word forwarded to `0x80197400` (r8).
///
/// # Returns
/// The selected 20-byte record address, or zero.
///
/// # Safety
/// Same contract as [`start_common_enemy_object_sound_80198870`].
///
/// # Confidence
/// medium - see [`start_common_enemy_object_sound_80198870`]; the twin was checked word-for-word against its
/// own listing, with only the constant address differing.
pub unsafe fn start_common_map_object_sound_801995a0(
    this: u32,
    id: u32,
    kind: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
) -> u32 {
    lane_p99_sound_slot_event(
        this,
        id,
        kind,
        arg4,
        arg5,
        arg6,
        crate::boot::entry::SDA2_BASE - 0x52B0,
    )
}

/// Shared body of `0x80198870`/`0x801995A0`.
unsafe fn lane_p99_sound_slot_event(
    this: u32,
    id: u32,
    kind: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    new_record_value: usize,
) -> u32 {
    let nm_snd_object_base = NMSndObjectBase::at(this as usize);
    let sound_object = read_u32(crate::boot::entry::SDA1_BASE - 0x51D8);
    if platform::call2(0x8019_DC90, sound_object, id) != 0 {
        return 0;
    }

    let count = nm_snd_object_base.unk_54() as i32;
    let mut found = 0u32;
    if count > 0 {
        for index in 0..count as u32 {
            let base = this.wrapping_add(index.wrapping_mul(20));
            let record = Obj80198870::at(base as usize).unk_64();
            if record != 0
                && id == Nw4rSndDetailBasicSound::at(record as usize).unk_9c()
                && kind != 0
                && kind == Obj80198870::at(base as usize).unk_68()
            {
                found = base.wrapping_add(0x64);
                break;
            }
        }
    }

    if found == 0 {
        let sound_system = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
        let mut limit = platform::call2(
            0x8027_5760,
            SndAudioMgr::at(sound_system as usize).unk_100(),
            id,
        ) & 0x0F;
        if limit == 0 {
            limit = 4;
        }
        limit &= 0xFF;

        let mut aborted = false;
        if count > 0 {
            let mut matched = 0u32;
            for index in 0..count as u32 {
                let base = this.wrapping_add(index.wrapping_mul(20));
                let record = Obj80198870::at(base as usize).unk_64();
                if record != 0 && id == Nw4rSndDetailBasicSound::at(record as usize).unk_9c() {
                    matched = matched.wrapping_add(1);
                    if matched >= limit {
                        aborted = true;
                        break;
                    }
                }
            }
        }
        if !aborted && count > 0 {
            for index in 0..count as u32 {
                let base = this.wrapping_add(index.wrapping_mul(20));
                if Obj80198870::at(base as usize).unk_64() == 0 {
                    if kind != 0 {
                        Obj80198870::at(base as usize).set_unk_68(kind);
                    }
                    Obj80198870::at(base as usize).set_unk_70(read_f32(new_record_value));
                    found = base.wrapping_add(0x64);
                    break;
                }
            }
        }
    }

    if found == 0 {
        return 0;
    }

    platform::call4(0x8027_B1C0, this, found, id, 0);
    if read_u32(found as usize) == 0 {
        return 0;
    }
    let sound_system = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
    platform::call3(0x8019_6190, sound_system, found, arg4);

    let sound_system = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
    let handle = SndAudioMgr::at(sound_system as usize).unk_100();
    if platform::call2(0x8027_5770, handle, id) == 1 {
        let scratch = GuestLocal::at_frame(8, [0u32; 1]);
        let scratch_ptr = scratch.as_ptr() as u32;
        platform::call2(0x8027_2C40, scratch_ptr, found);
        let note = read_u32(scratch_ptr as usize);
        if note != 0 {
            platform::call3(0x8027_2A10, note, 0, arg5);
        }
        let note = read_u32(scratch_ptr as usize);
        if note != 0 {
            let key = (kind as u16 as i16) as u32;
            platform::call3(0x8027_2A10, note, 1, key);
        }
        platform::call1(0x8027_2D40, scratch_ptr);
    }

    platform::call4(0x8019_7400, this, found, id, arg6);
    found
}

/// Selects a sound slot by id/countdown, emits the `0x8019ECE0` record and
/// applies the `0x80196660` flag-controlled field updates.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80198FC0`.
/// - Address: `0x80198FC0`, extent 972 bytes, ending at the `bclr 20,0` at
///   `0x80199388`; the next start is `0x80199390`.
/// - Table: slot `7` of `0x8030F0C0` (word at `0x8030F0DC`), role unknown; a
///   second data word names it at `0x8032E09C`.
/// - Observed: `0x8019DC90([SDA1-0x51D8])` gates the body; two
///   `0x80275760(manager+0x100,id)` reads give the low nibble and the `0xF0`
///   flag; `0x80275780` fills `r1+0x20`; a `[this+0x54]` loop over 20-byte
///   records at `+0x64` counts id matches at `[rec+0x9C]`, tracks the first
///   empty record and the smallest `+0x74`; the selected record gets
///   `[+0x70]=1.0f` and `[+0x74]=[r1+0x2C]`; `0x8027B160` opens it,
///   `0x8019ECE0([this+0x5C],{1,0,1,0},arg3,0)` runs, and the bitwise
///   `0x80196660` result drives `[+0x6C]`/`0x80267420`, the `0x80199288`
///   `0x80275780`/`0x80267390` pair and the `0x802674C0` call; finally
///   `0x80197400` and the `0x80275770`/`0x80272C40`/`0x80272A10`/`0x80272D40`
///   block run.
///
/// # Arguments
/// * `this` - sound manager/record block (r3).
/// * `id` - slot id compared against `[rec+0x9C]` (r4).
/// * `arg3` - word forwarded to `0x8019ECE0` and `0x80196660` (r5).
/// * `arg4` - word forwarded to the final `0x80272A10` (r6).
/// * `arg5` - word forwarded to `0x80197400` (r7).
///
/// # Returns
/// The selected slot address, or zero.
///
/// # Safety
/// `this` must be the live sound block; every reached record/pointer must be
/// readable and the callees callable.
///
/// # Confidence
/// medium - every count, mask, offset and call is literal; the record and
/// flag roles are inferred from the selection/update shape.
pub unsafe fn start_sound_in_slot_80198fc0(
    this: u32,
    id: u32,
    arg3: u32,
    arg4: u32,
    arg5: u32,
) -> u32 {
    let nm_snd_object_base = NMSndObjectBase::at(this as usize);
    let sound_object = read_u32(crate::boot::entry::SDA1_BASE - 0x51D8);
    if platform::call2(0x8019_DC90, sound_object, id) != 0 {
        return 0;
    }

    let manager = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
    let handle = SndAudioMgr::at(manager as usize).unk_100();
    let low = match platform::call2(0x8027_5760, handle, id) & 0x0F {
        0 => 2,
        nibble => nibble,
    };
    let manager = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
    let handle = SndAudioMgr::at(manager as usize).unk_100();
    let high = platform::call2(0x8027_5760, handle, id) & 0xF0;
    let high_nonzero = high != 0;

    let first_buffer = GuestLocal::at_frame_unwritten(0x20, [0u32; 8]);
    let first_ptr = first_buffer.as_ptr() as u32;
    let first_ptr_view = Nw4rSndSoundArchiveSoundInfo::at(first_ptr as usize);
    let manager = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
    let handle = SndAudioMgr::at(manager as usize).unk_100();
    platform::call3(0x8027_5780, handle, id, first_ptr);

    let count = nm_snd_object_base.unk_54();
    let mut matched = 0u32;
    let mut first_empty: i32 = -1;
    let mut best: i32 = -1;
    let mut best_count = first_ptr_view.base_priority();
    let mut index = 0u32;
    while index < count {
        let base = this.wrapping_add(index.wrapping_mul(20));
        let record = Obj80198870::at(base as usize).unk_64();
        if record != 0 && id == Nw4rSndDetailBasicSound::at(record as usize).unk_9c() {
            matched = matched.wrapping_add(1);
            let next = Obj80198870::at(base as usize).unk_74().wrapping_sub(1);
            Obj80198870::at(base as usize).set_unk_74(next);
            // `cmp` at 0x801990A4 is signed.
            if (best_count as i32) > (next as i32) {
                best_count = next;
                best = index as i32;
            }
        } else if first_empty < 0 && record == 0 {
            first_empty = index as i32;
        }
        index = index.wrapping_add(1);
    }

    if (matched & 0xFFFF) < (low & 0xFF) {
        best = first_empty;
    } else if high_nonzero {
        best = -1;
    } else if best >= 0 {
        let record = read_u32(this.wrapping_add(best as u32 * 20) as usize + 0x64);
        if record != 0 {
            platform::call2(0x8026_6250, record, 0);
        }
        best = best as i16 as i32;
    }

    if best >= 0 && (best as u32) < count {
        let base = this.wrapping_add(best as u32 * 20);
        Obj80198870::at(base as usize).set_unk_70(read_f32(crate::boot::entry::SDA2_BASE - 0x52B0));
        Obj80198870::at(base as usize).set_unk_74(first_ptr_view.base_priority());
    } else {
        best = -1;
    }
    if best < 0 {
        return 0;
    }

    let slot = this.wrapping_add(best as u32 * 20).wrapping_add(0x64);
    platform::call4(0x8027_B160, this, slot, id, 0);
    if read_u32(slot as usize) == 0 {
        return 0;
    }

    let record = GuestLocal::at_frame(0x10, [0u32; 4]);
    let record_ptr = record.as_ptr() as u32;
    let record_ptr_view = Obj80198fc0::at(record_ptr as usize);
    record_ptr_view.set_unk_0(read_f32(crate::boot::entry::SDA2_BASE - 0x52B0));
    record_ptr_view.set_unk_4(0);
    record_ptr_view.set_unk_8(read_f32(crate::boot::entry::SDA2_BASE - 0x52B0));
    record_ptr_view.set_unk_c(read_f32(crate::boot::entry::SDA2_BASE - 0x52AC));
    platform::call4(
        0x8019_ECE0,
        nm_snd_object_base.unk_5c(),
        record_ptr,
        arg3,
        0,
    );

    // observed: 0x801991F0 skips to the 0x80197400 call when 0x8019ECE0
    // left the slot empty.
    if read_u32(slot as usize) != 0 {
        let inner = read_u32(slot as usize);
        let record_id = if inner == 0 {
            0xFFFF_FFFF
        } else {
            Nw4rSndDetailBasicSound::at(inner as usize).unk_9c()
        };
        let manager = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
        let flags = !platform::call3(0x8019_6660, manager, record_id, arg3);

        let state_object = read_u32(crate::boot::entry::SDA1_BASE - 0x51D8);
        let state_object_view = SndSceneMgr::at(state_object as usize);
        let state = (state_object_view.unk_14() as u32);
        let common = (flags & 1) != 0
            || state == 3
            || (state == 2 && state_object_view.unk_10() == 3);
        if common {
            write_f32(
                this.wrapping_add(best as u32 * 20) as usize + 0x6C,
                record_ptr_view.unk_0(),
            );
            let inner = read_u32(slot as usize);
            if inner != 0 {
                crate::platform::guest_fn!(0x8026_7420, fn(u32, u32, f32) -> u32)(
                    inner,
                    0,
                    record_ptr_view.unk_0(),
                );
            }
        }

        if flags & 8 != 0 {
            let inner = read_u32(slot as usize);
            let record_id = if inner == 0 {
                0xFFFF_FFFF
            } else {
                Nw4rSndDetailBasicSound::at(inner as usize).unk_9c()
            };
            let second_buffer = GuestLocal::at_frame_unwritten(0x40, [0u32; 8]);
            let second_ptr = second_buffer.as_ptr() as u32;
            let second_ptr_view = Nw4rSndSoundArchiveSoundInfo::at(second_ptr as usize);
            let manager = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
            let handle = SndAudioMgr::at(manager as usize).unk_100();
            platform::call3(0x8027_5780, handle, record_id, second_ptr);
            let extra = record_ptr_view.unk_4();
            let inner = read_u32(slot as usize);
            if inner != 0 {
                let base = second_ptr_view.base_priority();
                let value = if (extra as i32) < 0 {
                    base.wrapping_add(extra)
                } else {
                    base
                };
                platform::call2(0x8026_7390, inner, value);
            }
        }

        if flags & 2 != 0 {
            let inner = read_u32(slot as usize);
            if inner != 0 {
                crate::platform::guest_fn!(0x8026_74C0, fn(u32, f32) -> u32)(
                    inner,
                    record_ptr_view.unk_c(),
                );
            }
        }
    }

    platform::call4(0x8019_7400, this, slot, id, arg5);

    let manager = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8);
    let handle = SndAudioMgr::at(manager as usize).unk_100();
    if platform::call2(0x8027_5770, handle, id) == 1 {
        let deferred = GuestLocal::at_frame(8, [0u32; 1]);
        let deferred_ptr = deferred.as_ptr() as u32;
        platform::call2(0x8027_2C40, deferred_ptr, slot);
        let object = read_u32(deferred_ptr as usize);
        if object != 0 {
            platform::call3(0x8027_2A10, object, 0, arg4);
        }
        platform::call1(0x8027_2D40, deferred_ptr);
    }

    slot
}

// ===========================================================================
// Lane P107 (unreferenced slice `work/phase15/x2/x06.tsv`) - six text-writer
// `printf` wrappers in `0x8018BDE0..0x8018ED6C`
// ===========================================================================
//
// The six starts share one shape: build the writer's `va_list`, run
// `vsnprintf`/`vsnwprintf` into the shared 0x100-byte scratch (or the global
// buffer slot), clone the 0x60-byte writer state, pass the clone to the
// char/wide line accumulator, release the clone and either return one
// rectangle extent or leave the rectangle with the caller. The original
// bodies also build the `va_list` from the saved `r3..r10`/`f1..f8`; Rust
// cannot forward C varargs, so the descriptor is an explicit argument (same
// convention as `subsystems::r80200_80260::register_formatted_debug_print_802364d0`). The `stwux` frame is
// replaced by a `GuestLocal` scratch buffer, exactly as
// `subsystems::r80180_801c0::call_lane_p95_formatted_record_8018ceb0` already does.

/// Copies the 0x60-byte text-writer state, leaving the `+0x41` pad byte alone.
///
/// Mirrors the inline copy at the head of every wrapper: words `+0x00..0x40`,
/// the halfword at `+0x40`, bytes `+0x42`/`+0x43` and words `+0x44..0x60`.
unsafe fn lane_p107_copy_text_state(destination: usize, source: usize) {
    let destination_view = Nw4rUtCharWriter::at(destination);
    let source_view = Nw4rUtCharWriter::at(source);
    let mut offset = 0;
    while offset < 0x40 {
        Nw4rUtCharWriter::at(destination).set_unk_0_by_1(offset, Nw4rUtCharWriter::at(source).unk_0_by_1(offset));
        offset += 4;
    }
    destination_view.set_unk_40(source_view.unk_40());
    destination_view.set_unk_42(source_view.unk_42());
    destination_view.set_unk_43(source_view.unk_43());
    offset = 0x44;
    while offset < 0x60 {
        Nw4rUtCharWriter::at(destination).set_unk_0_by_1(offset, Nw4rUtCharWriter::at(source).unk_0_by_1(offset));
        offset += 4;
    }
}

/// Formats one line and returns one rectangle extent.
///
/// `high` is the rectangle word subtracted-from: `0x08` returns
/// `rect[2] - rect[0]` (width) and `0x0C` returns `rect[3] - rect[1]`
/// (height). Every call target, buffer slot and buffer size is a parameter so
/// the four address pairs share one literal body.
unsafe fn lane_p107_format_measure(
    buffer_slot: usize,
    size_slot: usize,
    formatter: usize,
    measure: usize,
    high: usize,
    writer: u32,
    format: u32,
    args: u32,
) -> f32 {
    let rect = GuestLocal::at_frame(0x78, [0.0f32; 4]);
    let rect_ptr = rect.as_mut_ptr() as u32;
    let scratch = GuestLocal::at_frame_unwritten(
        8u32.wrapping_sub(read_u32(size_slot).wrapping_add(7) & !7),
        [0u8; 0x100],
    );
    let stored = read_u32(buffer_slot);
    let buffer = if stored != 0 {
        stored
    } else {
        scratch.as_mut_ptr() as u32
    };
    let size = read_u32(size_slot);
    let stack_size = if stored == 0 && formatter == 0x802E_4390 {
        size
    } else {
        0
    };
    let length: u32 = crate::ui::lyt::text_buffer_call(
        formatter,
        [buffer, size, format, args],
        buffer,
        stack_size,
    );

    let state = GuestLocal::at_frame_unwritten(0x88, [0u8; 0x60]);
    let state_ptr = state.as_mut_ptr() as usize;
    lane_p107_copy_text_state(state_ptr, writer as usize);

    crate::ui::lyt::text_buffer_call::<()>(
        measure,
        [state_ptr as u32, rect_ptr, buffer, length],
        buffer,
        stack_size,
    );
    platform::call2(0x8018_8D90, state_ptr as u32, 0);

    read_f32(rect.as_ptr() as usize + high) - read_f32(rect.as_ptr() as usize + high - 8)
}

/// Formats one line and measures it into the caller's rectangle.
unsafe fn lane_p107_format_into_rect(
    buffer_slot: usize,
    size_slot: usize,
    formatter: usize,
    measure: usize,
    writer: u32,
    rect: u32,
    format: u32,
    args: u32,
) {
    let scratch = GuestLocal::at_frame_unwritten(
        8u32.wrapping_sub(read_u32(size_slot).wrapping_add(7) & !7),
        [0u8; 0x100],
    );
    let stored = read_u32(buffer_slot);
    let buffer = if stored != 0 {
        stored
    } else {
        scratch.as_mut_ptr() as u32
    };
    let size = read_u32(size_slot);
    let stack_size = if stored == 0 && formatter == 0x802E_4390 {
        size
    } else {
        0
    };
    let length: u32 = crate::ui::lyt::text_buffer_call(
        formatter,
        [buffer, size, format, args],
        buffer,
        stack_size,
    );

    let state = GuestLocal::at_frame_unwritten(0x78, [0u8; 0x60]);
    let state_ptr = state.as_mut_ptr() as usize;
    lane_p107_copy_text_state(state_ptr, writer as usize);
    crate::ui::lyt::text_buffer_call::<()>(
        measure,
        [state_ptr as u32, rect, buffer, length],
        buffer,
        stack_size,
    );
    platform::call2(0x8018_8D90, state_ptr as u32, 0);
}

/// Rebuilds, from a hook's entry registers, the `va_list` that the six
/// variadic formatted-text prologues (`0x8018BDE0`, `0x8018BFE0`,
/// `0x8018C1E0`, `0x8018E7A0`, `0x8018E9A0`, `0x8018EBA0`) build, and runs
/// `body` with its address (the `args` of those bodies).
///
/// # Original (untabled)
/// - Observed (`main.dol`, all six): `r3`..`r10` stored at `r1+0x08..0x24`;
///   `f1`..`f8` at `r1+0x28..0x60` only behind `bc 4,6` (caller set `cr1`
///   bit 6); then `stw` of `{fixed << 24, entry sp + 8, r1+8}` at
///   `r1+0x68`/`0x6C`/`0x70` (`lis r12,0x200` for the width/height pair,
///   `lis r11,0x300` for the two rect forms, which also take `rect` in `r4`).
/// - Every direct `bl` to these and to the same-shaped `0x8022DFB0`,
///   `0x8022E1C0`, `0x8022EAF0`, `0x8022F010` and `0x800C9A60` clears `cr1`
///   bit 6 first (`crxor 6,6,6`), so the FPR half is left as it is here.
///
/// # Arguments
/// - `gprs`: the hook's entry registers (`gprs[1]` is the entry `sp`).
/// - `fixed`: named GPR arguments before the `...` (2 or 3).
/// - `body`: receives the `va_list` address.
///
/// # Safety
/// Must run inside the hooked call, so the frame slots are the original's.
///
/// # Confidence
/// high - the save-area and `va_list` stores are literal.
pub unsafe fn lane_p107_with_va_list<R>(
    gprs: &[u32; 32],
    fixed: u32,
    body: impl FnOnce(u32) -> R,
) -> R {
    let mut save = [0u32; 8];
    save.copy_from_slice(&gprs[3..11]);
    let save_area = GuestLocal::at_frame(0x08, save);
    let va_list = GuestLocal::at_frame(
        0x68,
        [
            fixed << 24,
            gprs[1].wrapping_add(8),
            save_area.as_ptr() as u32,
        ],
    );
    body(va_list.as_ptr() as u32)
}

/// [`lane_p107_with_va_list`] that also homes `f1..f8` at `r1+0x28..0x60`, for
/// the variadic bodies no `bl` reaches directly (`0x80230950`, `0x80230B60`,
/// `0x80230D70`, `0x8022E3D0`): with no caller to show `cr1` bit 6 clear, the
/// whole save area the original can write is kept.
///
/// # Safety
/// As [`lane_p107_with_va_list`].
pub unsafe fn lane_p107_with_full_va_list<R>(
    gprs: &[u32; 32],
    fprs: &[[f64; 2]; 32],
    fixed: u32,
    body: impl FnOnce(u32) -> R,
) -> R {
    let mut save = [0u32; 24];
    save[..8].copy_from_slice(&gprs[3..11]);
    for (index, fpr) in fprs[1..9].iter().enumerate() {
        let bits = fpr[0].to_bits();
        save[8 + index * 2] = (bits >> 32) as u32;
        save[9 + index * 2] = bits as u32;
    }
    let save_area = GuestLocal::at_frame(0x08, save);
    let va_list = GuestLocal::at_frame(
        0x68,
        [
            fixed << 24,
            gprs[1].wrapping_add(8),
            save_area.as_ptr() as u32,
        ],
    );
    body(va_list.as_ptr() as u32)
}

// ---------------------------------------------------------------------------
// 0x8018BDE0 - char format + width
// ---------------------------------------------------------------------------

/// Formats `format`/`args` with `vsnprintf` and returns the measured width.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018BDE0`.
/// - Address: `0x8018BDE0`, extent 504 bytes, ending at the `bclr 20,0` at
///   `0x8018BFD4`; the preceding word is zero.
/// - Table: none - no data word names the address (`work/phase15/x2/x06.tsv`,
///   `unreferenced`).
/// - Observed: `stwu r1,-0x130(r1)`; `bl 0x802DCD44`; the `va_list`
///   `{0x02000000, r1+0x138, r1+8}` at `r1+0x68`; four `0.0f` at
///   `r1+0x78..0x84`; buffer = `[0x80378060]`, else a `stwux` carve of
///   `[0x8032C938]` (0x100) bytes; `bl 0x802E15DC(buffer,0x100,r4,va_list)`;
///   the writer clone is copied to `r1+0x88` (skipping `+0x41`); `bl
///   0x8018D920(clone,r1+0x78,buffer,length)`; `bl 0x80188D90(clone,0)`;
///   the epilogue returns `rect[+0x08] - rect[+0x00]`.
///
/// # Arguments
/// * `writer` - source text-writer state (r3).
/// * `format` - `printf` format string (r4).
/// * `args` - the caller-built `va_list` descriptor (original `r5..` varargs).
///
/// # Returns
/// The measured width as `f32`.
///
/// # Safety
/// `writer` must be readable for 0x60 bytes and `format`/`args` must satisfy
/// the `vsnprintf` contract.
///
/// # Confidence
/// medium - every call, offset and extent is literal; the `va_list` is an
/// explicit argument and the width meaning is inferred from the rectangle pair.
pub unsafe fn calc_formatted_string_width_8018bde0(writer: u32, format: u32, args: u32) -> f32 {
    lane_p107_format_measure(
        0x8037_8060,
        0x8032_C938,
        0x802E_15DC,
        0x8018_D920,
        0x08,
        writer,
        format,
        args,
    )
}

// ---------------------------------------------------------------------------
// 0x8018BFE0 - char format + height
// ---------------------------------------------------------------------------

/// Twin of `0x8018BDE0` returning the measured height (`rect[+0x0C] -
/// rect[+0x04]`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018BFE0`.
/// - Address: `0x8018BFE0`, extent 504 bytes, ending at the `bclr 20,0` at
///   `0x8018C1D4`; the preceding word is zero.
/// - Table: none - no data word names the address (unreferenced slice `x06`).
/// - Observed: word-for-word `0x8018BDE0` with the same `[0x80378060]`
///   buffer, `0x802E15DC` formatter and `0x8018D920` accumulator; only the
///   final loads differ (`0x84(r31)`/`0x7C(r31)` instead of
///   `0x80(r31)`/`0x78(r31)`), so the returned extent is the height.
///
/// # Arguments
/// As [`calc_formatted_string_width_8018bde0`].
///
/// # Returns
/// The measured height as `f32`.
///
/// # Safety
/// As [`calc_formatted_string_width_8018bde0`].
///
/// # Confidence
/// medium - instruction-for-instruction the twin of `0x8018BDE0`; only the
/// returned rectangle pair differs.
pub unsafe fn calc_formatted_string_height_8018bfe0(writer: u32, format: u32, args: u32) -> f32 {
    lane_p107_format_measure(
        0x8037_8060,
        0x8032_C938,
        0x802E_15DC,
        0x8018_D920,
        0x0C,
        writer,
        format,
        args,
    )
}

// ---------------------------------------------------------------------------
// 0x8018C1E0 - char format into the caller's rectangle
// ---------------------------------------------------------------------------

/// Formats `format`/`args` with `vsnprintf` and measures the line into the
/// caller's rectangle; returns nothing.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018C1E0`.
/// - Address: `0x8018C1E0`, extent 464 bytes, ending at the `bclr 20,0` at
///   `0x8018C3AC`; the preceding word is zero.
/// - Table: none - no data word names the address (unreferenced slice `x06`).
/// - Observed: `stwu r1,-0x120(r1)`; `bl 0x802DCD44`; the same
///   `{0x02000000, r1+0x128, r1+8}` `va_list` at `r1+0x68`; buffer =
///   `[0x80378060]` or a `stwux` carve of `[0x8032C938]`; `bl
///   0x802E15DC(buffer,0x100,r4,va_list)`; the writer clone is copied to
///   `r1+0x78`; `bl 0x8018D920(clone,orig_r4,buffer,length)`; `bl
///   0x80188D90(clone,0)`; no rectangle loads follow.
///
/// # Arguments
/// * `writer` - source text-writer state (r3).
/// * `rect` - four-float output rectangle (r4).
/// * `format` - `printf` format string (r5).
/// * `args` - the caller-built `va_list` descriptor (original `r6..` varargs).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `writer`/`rect` must be writable as the original expects and
/// `format`/`args` must satisfy the `vsnprintf` contract.
///
/// # Confidence
/// medium - the clone/format/measure/release flow is literal; the `va_list` is
/// an explicit argument because Rust cannot forward C varargs.
pub unsafe fn calc_formatted_string_rect_8018c1e0(writer: u32, rect: u32, format: u32, args: u32) {
    lane_p107_format_into_rect(
        0x8037_8060,
        0x8032_C938,
        0x802E_15DC,
        0x8018_D920,
        writer,
        rect,
        format,
        args,
    )
}

// ---------------------------------------------------------------------------
// 0x8018E7A0 - wide format + width
// ---------------------------------------------------------------------------

/// Wide-character twin of `0x8018BDE0`: formats with `vsnwprintf` and returns
/// the measured width.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018E7A0`.
/// - Address: `0x8018E7A0`, extent 504 bytes, ending at the `bclr 20,0` at
///   `0x8018E994`; the preceding word is zero.
/// - Table: none - no data word names the address (unreferenced slice `x06`).
/// - Observed: the `0x8018BDE0` shape with the wide buffer slot `0x80378068`,
///   the size slot `0x8032C93C` (0x100), formatter `0x802E4390` and accumulator
///   `0x80190300`; returns `rect[+0x08] - rect[+0x00]`.
///
/// # Arguments
/// As [`calc_formatted_string_width_8018bde0`].
///
/// # Returns
/// The measured width as `f32`.
///
/// # Safety
/// As [`calc_formatted_string_width_8018bde0`].
///
/// # Confidence
/// medium - the only differences from the char width twin are the four
/// addresses above, all literal.
pub unsafe fn calc_formatted_wstring_width_8018e7a0(writer: u32, format: u32, args: u32) -> f32 {
    lane_p107_format_measure(
        0x8037_8068,
        0x8032_C93C,
        0x802E_4390,
        0x8019_0300,
        0x08,
        writer,
        format,
        args,
    )
}

// ---------------------------------------------------------------------------
// 0x8018E9A0 - wide format + height
// ---------------------------------------------------------------------------

/// Wide-character twin of `0x8018BFE0`: formats with `vsnwprintf` and returns
/// the measured height.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018E9A0`.
/// - Address: `0x8018E9A0`, extent 504 bytes, ending at the `bclr 20,0` at
///   `0x8018EB94`; the preceding word is zero.
/// - Table: none - no data word names the address (unreferenced slice `x06`).
/// - Observed: word-for-word `0x8018E7A0` with the same `[0x80378068]` slot,
///   `0x802E4390` formatter and `0x80190300` accumulator; the final loads are
///   `0x84(r31)`/`0x7C(r31)`, so the returned extent is the height.
///
/// # Arguments
/// As [`calc_formatted_string_width_8018bde0`].
///
/// # Returns
/// The measured height as `f32`.
///
/// # Safety
/// As [`calc_formatted_string_width_8018bde0`].
///
/// # Confidence
/// medium - twin of `0x8018E7A0`; only the returned rectangle pair differs.
pub unsafe fn calc_formatted_wstring_height_8018e9a0(writer: u32, format: u32, args: u32) -> f32 {
    lane_p107_format_measure(
        0x8037_8068,
        0x8032_C93C,
        0x802E_4390,
        0x8019_0300,
        0x0C,
        writer,
        format,
        args,
    )
}

// ---------------------------------------------------------------------------
// 0x8018EBA0 - wide format into the caller's rectangle
// ---------------------------------------------------------------------------

/// Wide-character twin of `0x8018C1E0`: formats with `vsnwprintf` and measures
/// the line into the caller's rectangle.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018EBA0`.
/// - Address: `0x8018EBA0`, extent 464 bytes, ending at the `bclr 20,0` at
///   `0x8018ED6C`; the preceding word is zero.
/// - Table: none - no data word names the address (unreferenced slice `x06`).
/// - Observed: the `0x8018C1E0` shape with the wide buffer slot `0x80378068`,
///   size slot `0x8032C93C`, formatter `0x802E4390` and accumulator
///   `0x80190300`; measures into the original `r4` and returns nothing.
///
/// # Arguments
/// As [`calc_formatted_string_rect_8018c1e0`].
///
/// # Returns
/// Nothing.
///
/// # Safety
/// As [`calc_formatted_string_rect_8018c1e0`].
///
/// # Confidence
/// medium - the clone/format/measure/release flow is literal; only the char
/// addresses are replaced by their wide twins.
pub unsafe fn calc_formatted_wstring_rect_8018eba0(writer: u32, rect: u32, format: u32, args: u32) {
    lane_p107_format_into_rect(
        0x8037_8068,
        0x8032_C93C,
        0x802E_4390,
        0x8019_0300,
        writer,
        rect,
        format,
        args,
    )
}

// ===========================================================================
// Lane P116 - deferred2 slice `work/phase15/deferred2/e02.tsv` -
// `0x8018B230` and `0x8018B790`
// ===========================================================================
//
// Two char/wide twins of the same text-writer routine. Extents are
// recursive-descent measurements on `work/dol/main.elf`; both starts are
// standard `stwu` prologues preceded by a zero word.

// ---------------------------------------------------------------------------
// 0x8018B230 - char text-writer line/tab rectangle update
// ---------------------------------------------------------------------------

/// Handles the newline (`kind == 10`) and tab (`kind == 9`) cases of a char
/// text writer, updating the four-float output rectangle.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018B230`.
/// - Address: `0x8018B230`, extent 564 bytes, ending at the `bclr 20,0` at
///   `0x8018B460`; the three words after it are zero.
/// - Table: none - no data word points at `0x8018B230` (deferred2 pool).
/// - Observed: `kind == 10` reads `0x80189E50` (CharWriter::GetCursorX) into
///   `out+8` and `0x80189E60` (GetCursorY) into `out+4`, calls
///   `0x8018BCA0` (TextWriterBase<char>::GetLineHeight), then
///   `0x80189E00` (SetCursor) with `f1 = [source+8]` and
///   `f2 = GetCursorY + lineHeight`; it stores `GetCursorX` at `out+0`,
///   adds `0x80189BC0` (GetFontHeight) to `GetCursorY` and clamps the four
///   corners with four `fsel` pairs, storing `out+0/+4/+8/+0xC` and returning
///   `3`. `kind == 9` stores `GetCursorX(record)` at `out+0`, reads
///   `0x8018BD80` (GetTabWidth), and when that is positive selects the width
///   with `0x80189CA0` (IsWidthFixed) -> `0x80189CB0` (GetFixedWidth) or
///   `0x80189B50` (GetFontWidth), computes
///   `trunc((cursorX-[source+8])/(tab*width))`, advances the cursor with
///   `0x80189E10` (SetCursorX) to
///   `[source+8] + (tab*width)*(n+1)`, then stores the updated cursor and font
///   height and the same four `fsel` corners, returning `1`. Other kinds
///   return `0`.
///
/// # Arguments
/// * `_this` - unused context word (r3).
/// * `out` - four-float rectangle at `+0`, `+4`, `+8`, `+0xC` (r4).
/// * `kind` - `9` or `10` (r5).
/// * `source` - pointer to the writer pointer and the float at `+8` (r6).
///
/// # Returns
/// `3` for kind `10`, `1` for kind `9`, `0` otherwise.
///
/// # Confidence
/// medium - every call, branch, float operation and `fsel` order is literal;
/// the rectangle field meanings and the `+8` source float are inferred from
/// the cursor arithmetic.
pub unsafe fn compute_text_bounds_8018b230(_this: u32, out: u32, kind: u32, source: u32) -> u32 {
    let out_view = TextRect::at(out as usize);
    let source_view = Obj8018b230::at(source as usize);
    let fsel = |a: f32, b: f32, c: f32| if a >= 0.0 { b } else { c };
    let get_cursor_x = crate::platform::guest_fn!(0x8018_9E50, fn(u32) -> f32);
    let get_cursor_y = crate::platform::guest_fn!(0x8018_9E60, fn(u32) -> f32);
    let set_cursor = crate::platform::guest_fn!(0x8018_9E00, fn(u32, f32, f32));
    let get_font_height = crate::platform::guest_fn!(0x8018_9BC0, fn(u32) -> f32);
    let get_line_height = crate::platform::guest_fn!(0x8018_BCA0, fn(u32) -> f32);

    if kind == 10 {
        let record = source_view.unk_0();
        out_view.set_right(get_cursor_x(record));
        out_view.set_top(get_cursor_y(record));
        let line_record = source_view.unk_0();
        let target = source_view.unk_8();
        let line = get_line_height(line_record);
        let y = get_cursor_y(line_record);
        set_cursor(line_record, target, y + line);
        out_view.set_left(get_cursor_x(record));
        let height = get_font_height(source_view.unk_0());
        let y1 = get_cursor_y(record) + height;
        let y0 = out_view.top();
        let x0 = out_view.left();
        let x1 = out_view.right();
        let dy = y1 - y0;
        let dx = x1 - x0;
        out_view.set_top(fsel(dy, y0, y1));
        out_view.set_left(fsel(dx, x0, x1));
        out_view.set_right(fsel(dx, x1, x0));
        out_view.set_bottom(fsel(dy, y1, y0));
        3
    } else if kind == 9 {
        let record = source_view.unk_0();
        out_view.set_left(get_cursor_x(record));
        let tab_record = source_view.unk_0();
        let get_tab_width = crate::platform::guest_fn!(0x8018_BD80, fn(u32) -> u32);
        let tab = get_tab_width(tab_record) as i32;
        if tab > 0 {
            let is_width_fixed = crate::platform::guest_fn!(0x8018_9CA0, fn(u32) -> u32);
            let width = if is_width_fixed(tab_record) != 0 {
                let get_fixed_width = crate::platform::guest_fn!(0x8018_9CB0, fn(u32) -> f32);
                get_fixed_width(tab_record)
            } else {
                let get_font_width = crate::platform::guest_fn!(0x8018_9B50, fn(u32) -> f32);
                get_font_width(tab_record)
            };
            let cursor_x = get_cursor_x(tab_record);
            let base = source_view.unk_8();
            let step = tab as f32 * width;
            let q = (cursor_x - base) / step;
            let n = if q.is_nan() { i32::MIN } else { q as i32 };
            let set_cursor_x = crate::platform::guest_fn!(0x8018_9E10, fn(u32, f32));
            set_cursor_x(tab_record, base + step * (n.wrapping_add(1) as f32));
        }
        out_view.set_right(get_cursor_x(record));
        out_view.set_top(get_cursor_y(record));
        let height = get_font_height(record);
        let y0 = out_view.top();
        let y1 = y0 + height;
        let x0 = out_view.left();
        let x1 = out_view.right();
        let dy = y1 - y0;
        let dx = x1 - x0;
        out_view.set_left(fsel(dx, x0, x1));
        out_view.set_right(fsel(dx, x1, x0));
        out_view.set_top(fsel(dy, y0, y1));
        out_view.set_bottom(fsel(dy, y1, y0));
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8018B790 - wide text-writer line/tab rectangle update
// ---------------------------------------------------------------------------

/// Wide-character twin of [`compute_text_bounds_8018b230`]: the same newline/tab rectangle
/// update with `TextWriterBase<wchar_t>::GetLineHeight`/`GetTabWidth`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018B790`.
/// - Address: `0x8018B790`, extent 564 bytes, ending at the `bclr 20,0` at
///   `0x8018B9C0`; the three words after it are zero.
/// - Table: none - no data word points at `0x8018B790` (deferred2 pool).
/// - Observed: byte-for-byte the `0x8018B230` flow with
///   `0x8018E660` (TextWriterBase<wchar_t>::GetLineHeight) and
///   `0x8018E740` (GetTabWidth); the CharWriter helpers
///   `0x80189E50`/`9E60`/`9E00`/`9E10`/`9BC0`/`9CA0`/`9CB0`/`9B50` and the
///   four `fsel` corner stores are identical.
///
/// # Arguments
/// As [`compute_text_bounds_8018b230`].
///
/// # Returns
/// `3` for kind `10`, `1` for kind `9`, `0` otherwise.
///
/// # Confidence
/// medium - every call, branch and float operation is the char body with only
/// the two line/tab callees replaced by their wide twins.
pub unsafe fn compute_text_bounds_8018b790(_this: u32, out: u32, kind: u32, source: u32) -> u32 {
    let out_view = TextRect::at(out as usize);
    let source_view = Obj8018b230::at(source as usize);
    let fsel = |a: f32, b: f32, c: f32| if a >= 0.0 { b } else { c };
    let get_cursor_x = crate::platform::guest_fn!(0x8018_9E50, fn(u32) -> f32);
    let get_cursor_y = crate::platform::guest_fn!(0x8018_9E60, fn(u32) -> f32);
    let set_cursor = crate::platform::guest_fn!(0x8018_9E00, fn(u32, f32, f32));
    let get_font_height = crate::platform::guest_fn!(0x8018_9BC0, fn(u32) -> f32);
    let get_line_height = crate::platform::guest_fn!(0x8018_E660, fn(u32) -> f32);

    if kind == 10 {
        let record = source_view.unk_0();
        out_view.set_right(get_cursor_x(record));
        out_view.set_top(get_cursor_y(record));
        let writer = source_view.unk_0();
        let target = source_view.unk_8();
        let line = get_line_height(writer);
        let y = get_cursor_y(writer);
        set_cursor(writer, target, y + line);
        out_view.set_left(get_cursor_x(record));
        let height = get_font_height(source_view.unk_0());
        let y1 = get_cursor_y(record) + height;
        let y0 = out_view.top();
        let x0 = out_view.left();
        let x1 = out_view.right();
        let dy = y1 - y0;
        let dx = x1 - x0;
        out_view.set_top(fsel(dy, y0, y1));
        out_view.set_left(fsel(dx, x0, x1));
        out_view.set_right(fsel(dx, x1, x0));
        out_view.set_bottom(fsel(dy, y1, y0));
        3
    } else if kind == 9 {
        let record = source_view.unk_0();
        out_view.set_left(get_cursor_x(record));
        let writer = source_view.unk_0();
        let get_tab_width = crate::platform::guest_fn!(0x8018_E740, fn(u32) -> u32);
        let tab = get_tab_width(writer) as i32;
        if tab > 0 {
            let is_width_fixed = crate::platform::guest_fn!(0x8018_9CA0, fn(u32) -> u32);
            let width = if is_width_fixed(writer) != 0 {
                let get_fixed_width = crate::platform::guest_fn!(0x8018_9CB0, fn(u32) -> f32);
                get_fixed_width(writer)
            } else {
                let get_font_width = crate::platform::guest_fn!(0x8018_9B50, fn(u32) -> f32);
                get_font_width(writer)
            };
            let cursor_x = get_cursor_x(writer);
            let base = source_view.unk_8();
            let step = tab as f32 * width;
            let quotient = (cursor_x - base) / step;
            let n = if quotient.is_nan() {
                i32::MIN
            } else {
                quotient as i32
            };
            let set_cursor_x = crate::platform::guest_fn!(0x8018_9E10, fn(u32, f32));
            set_cursor_x(writer, base + step * (n.wrapping_add(1) as f32));
        }
        out_view.set_right(get_cursor_x(record));
        out_view.set_top(get_cursor_y(record));
        let height = get_font_height(record);
        let y0 = out_view.top();
        let y1 = y0 + height;
        let x0 = out_view.left();
        let x1 = out_view.right();
        let dy = y1 - y0;
        let dx = x1 - x0;
        out_view.set_left(fsel(dx, x0, x1));
        out_view.set_right(fsel(dx, x1, x0));
        out_view.set_top(fsel(dy, y0, y1));
        out_view.set_bottom(fsel(dy, y1, y0));
        1
    } else {
        0
    }
}

// ===========================================================================
// Phase 1.5 transcription lane - 4 bodies in `0x80180090..0x801AD8A0`
// ===========================================================================

// ---------------------------------------------------------------------------
// 0x80180090 - walk pane subtree and write +0xF4 on matching RTTI nodes
// ---------------------------------------------------------------------------

/// Walks the pane tree rooted at `this+0x10` (three levels unrolled, then
/// `0x8017F7A0` recursively) and stores `value` at `+0xF4` of every node whose
/// runtime type chain contains `0x80378020`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80180090`.
/// - Address: `0x80180090`, extent `424` bytes, ending at the `bclr 20,0` at
///   `0x80180234`.
/// - Table: data-ref site `0x8032B268`, role unknown.
/// - Observed: loads root pane from `this+0x10`; checks `vtable+0x0C`
///   (`GetRuntimeTypeInfo`) parent chain against `0x80378020` (`lis 0x8038` /
///   `addi -32736`) and writes `r4` to `node+0xF4` when matched; unrolls child
///   intrusive-list walks (`node+0x14` sentinel, link at `child+0x04`) for
///   depths 1 and 2 and calls `0x8017F7A0(child, value)` at depth 3.
///
/// # Arguments
/// * `this` - layout wrapper whose `+0x10` holds the root pane pointer (r3).
/// * `value` - word stored at `+0xF4` of each matching pane (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every virtual slot, RTTI pointer, list sentinel offset, store and
/// recursive call target is literal.
pub unsafe fn apply_value_to_typed_nodes_80180090(this: u32, value: u32) {
    let obj80180090_this = Obj80180090This::at(this as usize);
    let apply_if_match = |node: u32| {
        let vtable = Obj80180090::at(node as usize).unk_0();
        let get_rtti = read_u32(vtable as usize + 0x0C);
        let mut rtti = platform::call1(get_rtti as usize, node);
        let mut matched = false;
        while rtti != 0 {
            if rtti == 0x8037_8020 {
                matched = true;
                break;
            }
            rtti = read_u32(rtti as usize);
        }
        if matched && node != 0 {
            Obj80180090::at(node as usize).set_unk_f4(value);
        }
    };

    let root = obj80180090_this.unk_10();
    apply_if_match(root);

    let sentinel1 = root.wrapping_add(0x14);
    let mut link1 = read_u32(sentinel1 as usize);
    while link1 != sentinel1 {
        let child1 = link1.wrapping_sub(4);
        apply_if_match(child1);

        let sentinel2 = child1.wrapping_add(0x14);
        let mut link2 = read_u32(sentinel2 as usize);
        while link2 != sentinel2 {
            let child2 = link2.wrapping_sub(4);
            apply_if_match(child2);

            let sentinel3 = child2.wrapping_add(0x14);
            let mut link3 = read_u32(sentinel3 as usize);
            while link3 != sentinel3 {
                platform::call2(0x8017_F7A0, link3.wrapping_sub(4), value);
                link3 = read_u32(link3 as usize);
            }
            link2 = read_u32(link2 as usize);
        }
        link1 = read_u32(link1 as usize);
    }
}

// ---------------------------------------------------------------------------
// 0x80198290 - allocate/steal sound handle slot and start sound with overrides
// ---------------------------------------------------------------------------

/// Selects a free or lowest-priority sound slot in `this`, starts `sound_id`
/// via `0x8027B160`, applies optional volume/priority/pitch overrides, and
/// returns the slot's handle pointer (or `0` on failure).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80198290`.
/// - Address: `0x80198290`, extent `972` bytes, ending at the `bclr 20,0` at
///   `0x80198658`.
/// - Table: data-ref sites `0x8030F144` and `0x8032E024`, role unknown.
/// - Observed: returns `0` if `0x8019DC90([0x8042A4A8]) != 0`; reads user
///   params from `0x80275760` (`r31 = low nibble`, defaulting to `2` when zero;
///   `r29 = (bits 4..7) != 0`) and sound info into `r1+0x20` via `0x80275780`;
///   scans `this+0x54` 20-byte slots starting at `this+0x64` to count active
///   matches, decrement their `+0x74` priority, track the lowest priority slot
///   and first free slot; stops the victim via `0x80266250` when stealing;
///   writes `1.0f` (`0x8042DDC8`) to `+0x70` and initial priority to `+0x74`;
///   calls `0x8027B160`, `0x8019ECE0` with `[1.0, 0, 1.0, 0.0]` at `r1+0x10`,
///   `0x80196660` (inverted flags gating `0x80267420`, `0x80267390` and
///   `0x802674C0`), `0x80197400`, and if `0x80275770 == 1` configures a
///   sequence handle at `r1+0x08` via `0x80272C40`/`0x80272A10`/`0x80272D40`.
///
/// # Arguments
/// * `this` - sound actor/emitter object (r3).
/// * `sound_id` - sound archive entry id (r4).
/// * `arg5` - parameter passed to `0x8019ECE0` (r5).
/// * `arg6` - parameter passed to `0x80272A10` for sequence sounds (r6).
/// * `arg7` - parameter passed to `0x80197400` (r7).
///
/// # Returns
/// Pointer to the chosen slot's sound handle (`this + slot*20 + 0x64`), or `0`
/// if suppressed or no slot could be started.
///
/// # Confidence
/// high - every global (`r13`/`r2`), stack buffer layout, flag mask, signed
/// comparison and call sequence is literal.
pub unsafe fn start_sound_in_slot_80198290(this: u32, sound_id: u32, arg5: u32, arg6: u32, arg7: u32) -> u32 {
    let nm_snd_object_base = NMSndObjectBase::at(this as usize);
    if platform::call2(0x8019_DC90, read_u32(0x8042_A4A8), sound_id) != 0 {
        return 0;
    }

    let archive = read_u32(read_u32(0x8042_A488) as usize + 0x100);
    let mut max_voices = platform::call2(0x8027_5760, archive, sound_id) & 0x0F;

    let archive = read_u32(read_u32(0x8042_A488) as usize + 0x100);
    let hi_nibble = platform::call2(0x8027_5760, archive, sound_id) & 0xF0;
    let no_steal = (hi_nibble.wrapping_neg() | hi_nibble) >> 31;

    let sound_info = GuestLocal::at_frame(0x20, [0u32; 8]);
    let sound_info_ptr = sound_info.as_ptr() as usize;
    let sound_info_ptr_view = Nw4rSndSoundArchiveSoundInfo::at(sound_info_ptr);
    let archive = read_u32(read_u32(0x8042_A488) as usize + 0x100);
    platform::call3(0x8027_5780, archive, sound_id, sound_info_ptr as u32);

    if max_voices == 0 {
        max_voices = 2;
    }

    let mut best_prio = sound_info_ptr_view.base_priority() as i32;
    let mut slot_ptr = this;
    let mut same_count = 0u32;
    let mut best_slot = -1i16;
    let mut free_slot = -1i16;
    let mut idx = 0i16;

    while (idx as i32 as u32) < nm_snd_object_base.unk_54() {
        let handle = Obj80198870::at(slot_ptr as usize).unk_64();
        let handle_view = Nw4rSndDetailBasicSound::at(handle as usize);
        let matched = if handle != 0 {
            let cur_id = handle_view.unk_9c();
            sound_id == cur_id
        } else {
            false
        };
        if matched {
            let dec = Obj80198870::at(slot_ptr as usize).unk_74().wrapping_sub(1);
            same_count = same_count.wrapping_add(1);
            Obj80198870::at(slot_ptr as usize).set_unk_74(dec);
            if best_prio > dec as i32 {
                best_prio = dec as i32;
                best_slot = idx;
            }
        } else if free_slot < 0 && handle == 0 {
            free_slot = idx;
        }
        slot_ptr = slot_ptr.wrapping_add(20);
        idx = idx.wrapping_add(1);
    }

    let mut chosen: i32 = if (same_count & 0xFFFF) < (max_voices & 0xFF) {
        free_slot as i32
    } else if no_steal != 0 {
        -1
    } else {
        let s = best_slot as i32;
        if s >= 0 {
            let victim = read_u32(this.wrapping_add((s * 20) as u32) as usize + 0x64);
            if victim != 0 {
                platform::call2(0x8026_6250, victim, 0);
            }
        }
        s
    };

    if chosen >= 0 && (chosen as u32) < nm_snd_object_base.unk_54() {
        let slot_base = this.wrapping_add((chosen * 20) as u32);
        let slot_base_view = Obj80198870SlotBase::at(slot_base as usize);
        slot_base_view.set_unk_70(read_f32(0x8042_DDC8));
        slot_base_view.set_unk_74(sound_info_ptr_view.base_priority());
    } else {
        chosen = -1;
    }

    if chosen < 0 {
        return 0;
    }

    let slot_offset = (chosen * 20) as u32;
    let handle_ptr = this.wrapping_add(slot_offset).wrapping_add(0x64);
    if handle_ptr == 0 {
        return 0;
    }

    platform::call4(0x8027_B160, this, handle_ptr, sound_id, 0);
    if read_u32(handle_ptr as usize) == 0 {
        return 0;
    }

    let info = GuestLocal::at_frame(0x10, [0u32; 4]);
    let info_ptr = info.as_ptr() as usize;
    let info_ptr_view = Obj80198290::at(info_ptr);
    let one = read_f32(0x8042_DDC8);
    let zero = read_f32(0x8042_DDCC);
    info_ptr_view.set_unk_0(one);
    info_ptr_view.set_unk_4(0);
    info_ptr_view.set_unk_8(one);
    info_ptr_view.set_unk_c(zero);
    platform::call4(
        0x8019_ECE0,
        nm_snd_object_base.unk_5c(),
        info_ptr as u32,
        arg5,
        0,
    );

    if chosen >= 0 {
        let h = read_u32(handle_ptr as usize);
        let h_view = Nw4rSndDetailBasicSound::at(h as usize);
        if h != 0 {
            let mgr = read_u32(0x8042_A488);
            let id = h_view.unk_9c();
            let inv_flags = !platform::call2(0x8019_6660, mgr, id);

            let apply_vol = if (inv_flags & 0x01) != 0 {
                true
            } else {
                let state_obj = read_u32(0x8042_A4A8);
                let state_obj_view = SndSceneMgr::at(state_obj as usize);
                let mode = (state_obj_view.unk_14() as u32);
                mode == 3 || (mode == 2 && state_obj_view.unk_10() == 3)
            };
            if apply_vol {
                let vol = info_ptr_view.unk_0();
                write_f32(this.wrapping_add(slot_offset) as usize + 0x6C, vol);
                let h2 = read_u32(handle_ptr as usize);
                let vol2 = info_ptr_view.unk_0();
                if h2 != 0 {
                    platform::guest_fn!(0x8026_7420, fn(u32, u32, f32))(h2, 0, vol2);
                }
            }

            if (inv_flags & 0x08) != 0 {
                let h2 = read_u32(handle_ptr as usize);
                let archive = read_u32(read_u32(0x8042_A488) as usize + 0x100);
                let id2 = if h2 != 0 {
                    Nw4rSndDetailBasicSound::at(h2 as usize).unk_9c()
                } else {
                    0xFFFF_FFFF
                };
                let sound_info2 = GuestLocal::at_frame(0x40, [0u32; 8]);
                let sound_info2_ptr = sound_info2.as_ptr() as usize;
                let sound_info2_ptr_view = Nw4rSndSoundArchiveSoundInfo::at(sound_info2_ptr);
                platform::call3(0x8027_5780, archive, id2, sound_info2_ptr as u32);
                let delta = info_ptr_view.unk_4() as i32;
                let h3 = read_u32(handle_ptr as usize);
                let base_prio = sound_info2_ptr_view.base_priority();
                if h3 != 0 {
                    let prio = if delta < 0 {
                        base_prio.wrapping_add(delta as u32)
                    } else {
                        base_prio
                    };
                    platform::call2(0x8026_7390, h3, prio);
                }
            }

            if (inv_flags & 0x02) != 0 {
                let h3 = read_u32(handle_ptr as usize);
                let pitch = info_ptr_view.unk_c();
                if h3 != 0 {
                    platform::guest_fn!(0x8026_74C0, fn(u32, f32))(h3, pitch);
                }
            }
        }
    }

    platform::call4(0x8019_7400, this, handle_ptr, sound_id, arg7);

    let archive = read_u32(read_u32(0x8042_A488) as usize + 0x100);
    if platform::call2(0x8027_5770, archive, sound_id) == 1 {
        let seq_handle = GuestLocal::at_frame(0x08, 0u32);
        let seq_ptr = seq_handle.as_ptr() as u32;
        platform::call2(0x8027_2C40, seq_ptr, handle_ptr);
        let seq = read_u32(seq_ptr as usize);
        if seq != 0 {
            platform::call3(0x8027_2A10, seq, 0, arg6);
        }
        platform::call1(0x8027_2D40, seq_ptr);
    }

    handle_ptr
}

// ---------------------------------------------------------------------------
// 0x801AB760 - OSAlarm decrementer exception callback
// ---------------------------------------------------------------------------

/// Handles a decrementer exception by firing the head alarm in the global
/// queue at `0x8042A680`, re-inserting periodic alarms, re-arming the
/// decrementer, and running the alarm handler on a temporary stack context.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801AB760`.
/// - Address: `0x801AB760`, extent `556` bytes, ending at the `bclr 20,0` at
///   `0x801AB988` (followed by zero padding and the separate
///   `DecrementerExceptionHandler` stub at `0x801AB990`).
/// - Table: none - unreferenced by data tables (tail-branched from
///   `0x801AB9DC`).
/// - Observed: queries `0x801B5FB0` (`__OSGetSystemTime`) and loads head
///   alarm from `0x8042A680` (`r13-0x5000`); if null or `now < alarm.fire`,
///   re-arms decrementer via `0x801A9B80` (clamped to `[0, 0x7FFFFFFF]`) and
///   calls `0x801ACE30(context)`; otherwise dequeues the alarm, re-inserts it
///   via `0x801AB2F0` when `period > 0`, re-arms the decrementer for the new
///   head, disables scheduling (`0x801B4B70`), sets up a 712-byte stack
///   context at `r1+0x08` (`0x801ACF80`/`0x801ACD40`), invokes
///   `handler(alarm, context)`, restores `context`, re-enables scheduling
///   (`0x801B4BB0`), calls `0x801B50D0`, and loads `context` via `0x801ACE30`.
///
/// # Arguments
/// * `_exception` - exception number (r3, unused).
/// * `context` - interrupted `OSContext` pointer (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every 64-bit signed comparison, queue update, decrementer clamp and
/// context switch call is literal; early `OSLoadContext` paths return because
/// `0x801ACE30` never returns on hardware.
pub unsafe fn run_due_alarm_801ab760(_exception: u32, context: u32) {
    let get_time = || platform::guest_fn!(0x801B_5FB0, fn() -> u64)() as i64;
    let set_timer = |alarm: u32| {
        let now = get_time();
        let fire = ((OSAlarm::at(alarm as usize).fire_hi() as i64) << 32)
            | (OSAlarm::at(alarm as usize).fire_lo() as u64 as i64);
        let diff = fire.wrapping_sub(now);
        if diff < 0 {
            platform::call1(0x801A_9B80, 0);
        } else if diff < 0x8000_0000 {
            platform::call1(0x801A_9B80, diff as u32);
        } else {
            platform::call1(0x801A_9B80, 0x7FFF_FFFF);
        }
    };

    let now = platform::guest_fn!(0x801B_5FB0, fn(u32, u32) -> u64)(_exception, context) as i64;
    let alarm = read_u32(0x8042_A680);
    if alarm == 0 {
        // Like the later OSLoadContext, a returning call falls through (0x801AB7A0).
        platform::call1(0x801A_CE30, context);
    }

    let fire = ((OSAlarm::at(alarm as usize).fire_hi() as i64) << 32)
        | (OSAlarm::at(alarm as usize).fire_lo() as u64 as i64);
    if now < fire {
        set_timer(alarm);
        // OSLoadContext normally transfers control. If it returns, the DOL
        // falls through from 0x801AB838 to the dequeue at 0x801AB83C.
        platform::call1(0x801A_CE30, context);
    }

    let next = OSAlarm::at(alarm as usize).next();
    let next_view = OSAlarm::at(next as usize);
    write_u32(0x8042_A680, next);
    if next == 0 {
        write_u32(0x8042_A684, 0);
    } else {
        next_view.set_prev(0);
    }

    let handler = OSAlarm::at(alarm as usize).handler();
    OSAlarm::at(alarm as usize).set_handler(0);

    let period = ((OSAlarm::at(alarm as usize).period_hi() as i64) << 32)
        | (OSAlarm::at(alarm as usize).period_lo() as u64 as i64);
    if period > 0 {
        platform::call5(0x801A_B2F0, alarm, 1, 0, 0, handler);
    }

    let head = read_u32(0x8042_A680);
    if head != 0 {
        set_timer(head);
    }

    platform::call0(0x801B_4B70);
    let alarm_ctx = GuestLocal::at_frame_unwritten(0x08, [0u32; 178]);
    let alarm_ctx_ptr = alarm_ctx.as_ptr() as u32;
    platform::call1(0x801A_CF80, alarm_ctx_ptr);
    platform::call1(0x801A_CD40, alarm_ctx_ptr);
    platform::call2(handler as usize, alarm, context);
    platform::call1(0x801A_CF80, alarm_ctx_ptr);
    platform::call1(0x801A_CD40, context);
    platform::call0(0x801B_4BB0);
    platform::call0(0x801B_50D0);
    platform::call1(0x801A_CE30, context);
}

// ---------------------------------------------------------------------------
// 0x801AD8A0 - __OSUnhandledException dispatcher and crash reporter
// ---------------------------------------------------------------------------

/// Dispatches recoverable exceptions to the error handler table at
/// `0x8038E590` (with special handling for FPU program exceptions) and
/// otherwise prints a diagnostic report and halts via `0x801A9BA0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801AD8A0`.
/// - Address: `0x801AD8A0`, extent `764` bytes, ending at the `bclr 20,0` at
///   `0x801ADB98`.
/// - Table: none - unreferenced by data tables.
/// - Observed: queries `0x801B5F80` (`OSGetTime`); tests `SRR1 & 0x02`
///   (`context+0x19C`) for recoverability; for `exception == 6` with
///   `SRR1 & 0x00100000` and non-null `0x8038E5D0`, promotes to exception `16`,
///   saves `__OSFPUContext` (`0x800000D8`) via `0x801ACD30`, clears FPSCR bits
///   with `& 0x6005F8FF`, invokes slot 16 if the context matches, clears
///   `MSR_FP` (`& 0xFFFFDFFF`) and `__OSFPUContext`, and calls `0x801ACE30`;
///   otherwise dispatches `0x8038E590[(exception & 0xFF) * 4]` or returns on
///   `exception == 8`; unhandled/non-recoverable paths report via `0x8015F730`
///   and `0x801AD070`, print exception-specific details (`2`, `3`, `5`, `6`,
///   `15` reading MMIO `0xCC005030..5032`/`0xCC005020..5022`/`0xCD006014`) and
///   last-interrupt state at `0x8042A6C8..0x8042A6D4`, then call `0x801A9BA0`.
///
/// # Arguments
/// * `exception` - exception vector index (r3).
/// * `context` - saved `OSContext` pointer (r4).
/// * `dsisr` - DSISR value at fault time (r5).
/// * `dar` - DAR value at fault time (r6).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every bitmask, exception-table address, format-string pointer, MMIO
/// load and `r13`-relative global is literal. `OSLoadContext` transfers control
/// on hardware. A returning guest stub continues at the next instruction.
pub unsafe fn dispatch_exception_801ad8a0(exception: u32, context: u32, dsisr: u32, dar: u32) {
    let mut exception = exception;
    let context_view = OSContext::at(context as usize);
    let time = platform::guest_fn!(0x801B_5F80, fn() -> u64)();
    let time_hi = (time >> 32) as u32;
    let time_lo = time as u32;
    let srr1 = context_view.srr1();

    if (srr1 & 0x02) == 0 {
        platform::call2(0x8015_F730, 0x8033_2C64, exception);
    } else {
        if exception == 6 && (srr1 & 0x0010_0000) != 0 && read_u32(0x8038_E5D0) != 0 {
            exception = 16;
            let msr = platform::guest_fn!(0x801A_9B20, fn() -> u32)();
            platform::call1(0x801A_9B30, msr | 0x2000);
            let fp_ctx = read_u32(0x8000_00D8);
            if fp_ctx != 0 {
                platform::call1(0x801A_CD30, fp_ctx);
            }
            let fpscr = platform::guest_fn!(0x801A_9C20, fn() -> u32)();
            platform::call1(0x801A_9C40, fpscr & 0x6005_F8FF);
            platform::call1(0x801A_9B30, msr);

            if read_u32(0x8000_00D8) == context {
                platform::call0(0x801B_4B70);
                let handler = read_u32(0x8038_E5D0);
                platform::call4(handler as usize, 16, context, dsisr, dar);
                let srr1_now = context_view.srr1();
                context_view.set_srr1(srr1_now & 0xFFFF_DFFF);
                write_u32(0x8000_00D8, 0);
                let ctx_fpscr = context_view.fpscr();
                context_view.set_fpscr(ctx_fpscr & 0x6005_F8FF);
                platform::call0(0x801B_4BB0);
                platform::call0(0x801B_50D0);
            } else {
                let srr1_now = context_view.srr1();
                context_view.set_srr1(srr1_now & 0xFFFF_DFFF);
                write_u32(0x8000_00D8, 0);
            }
            platform::call1(0x801A_CE30, context);
        }

        // OSLoadContext normally transfers control. If the guest call returns,
        // the next instruction resumes dispatch with the current exception.
        let handler_addr = 0x8038_E590usize + (((exception & 0xFF) << 2) as usize);
        if read_u32(handler_addr) != 0 {
            platform::call0(0x801B_4B70);
            let handler = read_u32(handler_addr);
            platform::call4(handler as usize, exception, context, dsisr, dar);
            platform::call0(0x801B_4BB0);
            platform::call0(0x801B_50D0);
            platform::call1(0x801A_CE30, context);
        }

        if exception == 8 {
            platform::call1(0x801A_CE30, context);
        }

        platform::call2(0x8015_F730, 0x8033_2C84, exception);
    }

    platform::call1(0x8015_F730, 0x8042_950C);
    platform::call1(0x801A_D070, context);
    platform::call3(0x8015_F730, 0x8033_2C9C, dsisr, dar);
    platform::call4(0x8015_F730, 0x8033_2CD0, 0, time_hi, time_lo);

    match exception {
        2 => {
            platform::call3(0x8015_F730, 0x8033_2CE0, context_view.unk_198(), dar);
        }
        3 => {
            platform::call2(0x8015_F730, 0x8033_2D40, context_view.unk_198());
        }
        5 => {
            platform::call3(0x8015_F730, 0x8033_2D8C, context_view.unk_198(), dar);
        }
        6 => {
            platform::call3(0x8015_F730, 0x8033_2DF0, context_view.unk_198(), dar);
        }
        15 => {
            platform::call1(0x8015_F730, 0x8042_950C);
            platform::call3(
                0x8015_F730,
                0x8033_2E50,
                read_u16(0xCC00_5030) as u32,
                read_u16(0xCC00_5032) as u32,
            );
            platform::call3(
                0x8015_F730,
                0x8033_2E70,
                read_u16(0xCC00_5020) as u32,
                read_u16(0xCC00_5022) as u32,
            );
            platform::call2(0x8015_F730, 0x8033_2E90, read_u32(0xCD00_6014));
        }
        _ => {}
    }

    platform::call6(
        0x8015_F730,
        0x8033_2EAC,
        read_u16(0x8042_A6CC) as i16 as i32 as u32,
        read_u32(0x8042_A6C8),
        0,
        read_u32(0x8042_A6D0),
        read_u32(0x8042_A6D4),
    );
    platform::call0(0x801A_9BA0);
}


/// Stores `value` at `+0x58` of the text-layout record.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018BD90`.
/// - Address: `0x8018BD90`, extent `8` bytes (2 words), ending at the
///   `bclr 20,0` at `0x8018BD94`; the two preceding words
///   `0x8018BD88`/`0x8018BD8C` are zero (after the `+0x54` getter
///   `text_writer_base_get_tab_width`) and the two following words `0x8018BD98`/`0x8018BD9C` are
///   zero before the `+0x58` getter `0x8018BDA0`.
/// - Table: none - no data word and no `b`/`bl` in `main.elf` names
///   `0x8018BD90`; it sits in the gap `0x8018BD88` of
///   `docs/UNTABLED_POINTER_TABLES.md` (row 28), whose prologue entries are
///   `0x8018BDE0`/`0x8018BFE0`/`0x8018C1E0`.
/// - Observed: `9083_0058 stw r4,0x58(r3)` then `bclr 20,0` - one store, no
///   load, no call.
///
/// # Arguments
/// * `record` - text-layout record (`r3`); `+0x58` must be writable.
/// * `value` - stored word (`r4`); it is the same `+0x58` slot that
///   [`crate::ui::lyt::init_lyt_material_record_8018bb40`] zeroes when it seeds `+0x4C..+0x5C` and
///   that the still-untranslated getter `0x8018BDA0` returns.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `record + 0x58` must be writable guest memory.
///
/// # Confidence
/// high - one store at an explicit offset plus one return.
pub unsafe fn set_unk_58_8018bd90(record: usize, value: u32) {
    let record_view = Obj8018bd90::at(record);
    record_view.set_unk_58(value);
}

/// Installs a caller-supplied buffer and size as the wide-character `printf`
/// scratch pair and returns the previous buffer pointer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8018FD10`.
/// - Address: `0x8018FD10`, extent `28` bytes (7 words), ending at the
///   `bclr 20,0` at `0x8018FD28`; the preceding word `0x8018FD0C` is a `bclr`
///   and the following word `0x8018FD2C` is zero.
/// - Table: none - no data word and no `b`/`bl` in `main.elf` names
///   `0x8018FD10`; it is the first of the three-function cluster
///   `0x8018FD10`/`0x8018FD30`/`0x8018FD50` in the gap `0x8018FD10` of
///   `docs/UNTABLED_POINTER_TABLES.md` (row 265), whose only prologue entry is
///   `0x8018FD90`.
/// - Observed: `3C608038 lis r6,0x8038` + `8066_8068 lwz r3,-0x7F98(r6)`
///   (`0x80378068`, the stored buffer word) is read into `r3` **after**
///   `7C60_1B78 mr r0,r3`, so the incoming buffer survives in `r0`;
///   `3CA08033 lis r5,0x8033` + `9085_C93C stw r4,-0x36C4(r5)` stores the
///   incoming size at `0x8032C93C`; `9006_8068 stw r0,-0x7F98(r6)` then
///   stores the incoming buffer at `0x80378068`; `bclr 20,0`.
///
/// # Arguments
/// * `buffer` - guest pointer stored at `0x80378068` (`r3`).
/// * `size` - word stored at `0x8032C93C` (`r4`); the shipped value is `0x100`.
///
/// # Returns
/// The buffer word that was in `0x80378068` before the call.
///
/// # Safety
/// No incoming pointer is dereferenced; the two guest globals
/// `0x80378068`/`0x8032C93C` must be writable. A returned non-null pointer is
/// owned by whoever installed it, not by this function.
///
/// # Confidence
/// high - both stores, both `lis`/negative-offset global addresses and the
/// returned old word are literal; the "wide scratch" role is inferred from the
/// consumers (`call_lane_p95_formatted_record_8018f870` reads `0x80378068` and takes its size from
/// `0x8032C93C`, the char twin `call_lane_p95_formatted_record_8018ceb0` reads `0x80378060` and
/// `0x8032C938`).
pub unsafe fn swap_buffer_pointer_8018fd10(buffer: u32, size: u32) -> u32 {
    let previous = crate::platform::read_u32(0x8037_8068);
    crate::platform::write_u32(0x8032_C93C, size);
    crate::platform::write_u32(0x8037_8068, buffer);
    previous
}

/// Stores the low byte of `value` at `+0x964` of the sound system.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80196E90`.
/// - Address: `0x80196E90`, extent `8` bytes (2 words), ending at the
///   `bclr 20,0` at `0x80196E94`; the three preceding words
///   `0x80196E84..0x80196E8C` are zero and the two following words
///   `0x80196E98`/`0x80196E9C` are zero before the empty leaf `noop_80196ea0`.
/// - Table: none - no data word and no `b`/`bl` in `main.elf` names
///   `0x80196E90`; it sits in the gap `0x80196E84` of
///   `docs/UNTABLED_POINTER_TABLES.md` (row 266) whose prologue entry is
///   `0x80196EB0`.
/// - Observed: `9883_0964 stb r4,0x964(r3)` then `bclr 20,0` - a single
///   byte store, no load, no call, `r3` is only used as the base.
///
/// # Arguments
/// * `manager` - sound system object (`r3`); `+0x964` must be writable.
/// * `value` - stored as a byte, only the low 8 bits are used (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `manager + 0x964` must be writable guest memory.
///
/// # Confidence
/// high for the body (one store, one return). medium for the role: the object
/// is identified as the sound system by `src/audio/ax.rs::snd_speaker_mgr_set_remote_send`, which
/// reads the same `+0x964` byte and, when it is set, zeroes the first pan
/// field of a stream record.
pub unsafe fn set_field_964_80196e90(manager: usize, value: u32) {
    let manager_view = SndAudioMgr::at(manager);
    manager_view.set_unk_964(value as u8);
}

/// Computes a sign mask from `value` without a branch and returns it in bit 31.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8019BA00`.
/// - Address: `0x8019BA00`, extent `28` bytes (7 words), ending at the
///   `bclr 20,0` at `0x8019BA18`; the two preceding words
///   `0x8019B9F8`/`0x8019B9FC` are zero (after the `li r3,1; blr` leaf at
///   `0x8019B9F0`) and the following word `0x8019BA1C` is zero before
///   `select_bgm_fade_8019ba20`.
/// - Table: none - no data word names `0x8019BA00`; the only reference is the
///   `b 0x8019BA00` tail call at `0x8006A758` (inside the body at
///   `0x8006A750`, which loads `[0x8042AE28]` = `r13-0x51D8` into `r3` and the
///   caller's `r3` into `r4`). It sits in the gap `0x8019B9F8` of
///   `docs/UNTABLED_POINTER_TABLES.md` (row 268) whose prologue entry is
///   `0x8019BA20`.
/// - Observed: `2004_001D subfic r0,r4,29`; `3860_001D li r3,29`;
///   `7C63_2338 orc r3,r3,r4`; `5400_F87E rlwinm r0,r0,31,1,31` (`x >> 1`);
///   `7C00_1850 subf r0,r0,r3`; `5403_0FFE rlwinm r3,r0,1,31,31` (bit 31 of
///   `r0` moved to bit 0); `bclr 20,0`. Incoming `r3` is overwritten by
///   `li r3,29` before any read.
/// - Decoder note: the result is bit 31 of
///   `(29 | !value) - ((29 - value) >> 1)`, i.e. `0` or `1`.
///
/// # Arguments
/// * `value` - the tested word (`r4`); `r3` is not part of the signature
///   because the body overwrites it before any read.
///
/// # Returns
/// Bit 31 of `(29 | !value) - ((29 - value) >> 1)` (`0` or `1`).
///
/// # Safety
/// None - the body reads no memory and calls nothing.
///
/// # Confidence
/// high for the bit-exact body (all six instructions are literal); medium for
/// the purpose, which is inferred from the sole caller's argument order.
pub unsafe fn is_value_at_most_29_8019ba00(value: u32) -> u32 {
    let difference = 29u32.wrapping_sub(value); // subfic r0,r4,29
    let combined = 29u32 | !value; // li r3,29 ; orc r3,r3,r4
    let halved = difference >> 1; // rlwinm r0,r0,31,1,31
    let gathered = combined.wrapping_sub(halved); // subf r0,r0,r3
    gathered >> 31 // rlwinm r3,r0,1,31,31
}

/// `li r3,0; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x801bc590`, extent 8 bytes, ending at `0x801bc594`; no `functions.tsv` row.
/// - Observed: `li r3,0` / `blr`.
///
/// # Returns
/// `0` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_0_801bc590() -> u32 { 0 }

/// `lwz r3,-0x4E6C(r13); blr` small-data-area load.
///
/// # Original (untabled)
/// - Address: `0x801bc588`, extent 8 bytes, ending at `0x801bc58c`; no `functions.tsv` row.
/// - Observed: `lwz r3,0xffffb194(r13)` / `blr`.
///
/// # Returns
/// The word at `SDA_BASE - 0x4E6C` (`0x8042a814`) in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn get_global_8042a814_801bc588() -> u32 {
    crate::platform::read_u32(0x8042_a814)
}

/// `lis`/`addi` sequence returning the literal `0x80340194`.
///
/// # Original (untabled)
/// - Address: `0x801bc518`, extent 16 bytes, ending at `0x801bc524`; no `functions.tsv` row.
/// - Observed: `lis r3,0x8034` / `addi r3,r3,0xb0` / `addi r3,r3,0xe4` / `blr`.
///
/// # Returns
/// `0x80340194` in `r3`.
///
/// # Confidence
/// high - the address arithmetic is literal.
pub unsafe fn return_data_80340194_801bc518() -> usize { 0x8034_0194 }

/// Clears the first word of the object.
///
/// # Original (untabled)
/// - Address: `0x80183A30`, extent 12 bytes, ending at `blr` at `0x80183A38`.
/// - Observed: `li r0,-1`; `stw r0,0x0(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - literal store of `0xFFFFFFFF`.
pub unsafe fn set_unk_0_80183a30(this: usize) {
    write_u32(this, 0xFFFF_FFFF);
}

/// Returns the constant `255`.
///
/// # Original (untabled)
/// - Address: `0x80183AB0`, extent 8 bytes, ending at `blr` at `0x80183AB4`.
/// - Observed: `li r3,255`; `blr`.
/// # Returns
/// `255`.
/// # Confidence
/// high - single literal.
pub unsafe fn return_255_80183ab0() -> u32 {
    255
}

/// Copies the `index`-th word of the record table at `+0xD4` to `out`.
///
/// # Original (untabled)
/// - Extent: `0x80184A60..0x80184A74` (20 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm r0,r5,2,0,29` (index * 4) / `add r4,r4,r0` /
///   `lwz r0,0xD4(r4)` / `stw r0,0(r3)`.
///
/// # Arguments
/// - `out`: destination word (`r3`).
/// - `table`: record base (`r4`), stride 4 from `+0xD4`.
/// - `index`: record index (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - four instructions.
pub unsafe fn read_table_word_80184a60(out: usize, table: usize, index: u32) {
    let offset = (index << 2) & !3u32;
    let value = read_u32(table.wrapping_add(offset as usize) + 0xD4);
    write_u32(out, value);
}

/// Copies four bytes from `src` into the `index`-th 4-byte record of the table
/// at `+0xD4`.
///
/// # Original (untabled)
/// - Extent: `0x80184A80..0x80184AAC` (44 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm r0,r4,2,0,29` / `add r4,r3,r0`, then four `lbz` from
///   `src` interleaved with four `stb` to `+0xD4..+0xD7` - one big-endian word
///   move.
///
/// # Arguments
/// - `table`: record base (`r3`).
/// - `index`: record index (`r4`).
/// - `src`: four source bytes (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the eight byte accesses form one contiguous word copy.
pub unsafe fn write_table_word_80184a80(table: usize, index: u32, src: usize) {
    let offset = (index << 2) & !3u32;
    let base = table.wrapping_add(offset as usize) + 0xD4;
    write_u32(base, read_u32(src));
}

/// Reads the `index`-th byte of the table at `+0xD4`.
///
/// # Original (untabled)
/// - Extent: `0x80184AB0..0x80184AC8` (24 bytes), ends at `bclr 20,0`.
/// - observed: `rlwinm r5,r4,0,0,29` (index & ~3) / `rlwinm r0,r4,0,30,31`
///   (index & 3) / `add` twice / `lbz r3,0xD4(r3)`. The two halves recombine to
///   a byte index.
///
/// # Arguments
/// - `table`: byte-table base (`r3`).
/// - `index`: byte index (`r4`).
///
/// # Returns
/// The byte at `table + 0xD4 + index`.
///
/// # Confidence
/// high - the split index is an artefact of the original `(i & ~3) + (i & 3)`.
pub unsafe fn read_table_byte_80184ab0(table: usize, index: u32) -> u8 {
    let aligned = index & !3u32;
    let low = index & 3;
    read_u8(table.wrapping_add(aligned as usize) + low as usize + 0xD4)
}

/// Writes the `index`-th byte of the table at `+0xD4`.
///
/// # Original (untabled)
/// - Extent: `0x80184AD0..0x80184AE8` (24 bytes), ends at `bclr 20,0`.
/// - observed: the same `(index & ~3) + (index & 3)` address split as
///   [`read_table_byte_80184ab0`], then `stb r5,0xD4(r3)`.
///
/// # Arguments
/// - `table`: byte-table base (`r3`).
/// - `index`: byte index (`r4`).
/// - `value`: byte to store (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - only the final store differs from [`read_table_byte_80184ab0`].
pub unsafe fn write_table_byte_80184ad0(table: usize, index: u32, value: u8) {
    let aligned = index & !3u32;
    let low = index & 3;
    write_u8(
        table.wrapping_add(aligned as usize) + low as usize + 0xD4,
        value,
    );
}

/// Returns the static address `0x80378018`.
///
/// # Original (untabled)
/// - Extent: `0x80184BD0..0x80184BDC` (12 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8038` / `addi r3,r3,-0x7FE8`.
///
/// # Returns
/// `0x80378018`.
///
/// # Confidence
/// high - two address instructions.
pub unsafe fn return_data_80378018_80184bd0() -> u32 {
    0x8037_8018
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x80184C50..0x80184C58` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_80184c50() -> u32 {
    0
}

/// Forwards an argument word to `0x801ABBF0` on the SDA1 singleton.
///
/// # Original (untabled)
/// - Extent: `0x801A9AD0..0x801A9ADC` (12 bytes); ends at `b 0x801ABBF0`.
/// - observed: `mr r4,r3` / `lwz r3,-0x6188(r13)` / `b`.
///
/// # Arguments
/// - `arg`: the caller's `r3`, moved to `r4`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - three instructions.
pub unsafe fn forward_to_801abbf0_801a9ad0(arg: u32) -> u32 {
    let singleton = read_u32(crate::boot::entry::SDA1_BASE - 0x6188);
    platform::call2(0x801A_BBF0, singleton, arg)
}

/// Forwards an argument word to `0x801ABCF0` on the SDA1 singleton.
///
/// # Original (untabled)
/// - Extent: `0x801A9AE0..0x801A9AEC` (12 bytes); ends at `b 0x801ABCF0`.
/// - observed: `mr r4,r3` / `lwz r3,-0x6188(r13)` / `b`.
///
/// # Arguments
/// - `arg`: the caller's `r3`, moved to `r4`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - three instructions.
pub unsafe fn forward_to_osfreetoheap_801a9ae0(arg: u32) -> u32 {
    let singleton = read_u32(crate::boot::entry::SDA1_BASE - 0x6188);
    platform::call2(0x801A_BCF0, singleton, arg)
}

/// Returns the static address `0x803400B0 + 0x26`.
///
/// # Original (untabled)
/// - Extent: `0x801BC4AC..0x801BC4BC` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x26`.
///
/// # Returns
/// `0x803400D6`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_803400d6_801bc4ac() -> u32 {
    0x8034_00D6
}

/// Returns the static address `0x803400B0 + 0x4C`.
///
/// # Original (untabled)
/// - Extent: `0x801BC4BC..0x801BC4CC` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x4C`.
///
/// # Returns
/// `0x803400FC`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_803400fc_801bc4bc() -> u32 {
    0x8034_00FC
}

/// Returns the static address `0x803400B0 + 0x72`.
///
/// # Original (untabled)
/// - Extent: `0x801BC4CC..0x801BC4DC` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x72`.
///
/// # Returns
/// `0x80340122`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_80340122_801bc4cc() -> u32 {
    0x8034_0122
}

/// Returns the static address `0x803400B0`.
///
/// # Original (untabled)
/// - Extent: `0x801BC4DC..0x801BC4E8` (12 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0`.
///
/// # Returns
/// `0x803400B0`.
///
/// # Confidence
/// high - two address instructions.
pub unsafe fn return_data_803400b0_801bc4dc() -> u32 {
    0x8034_00B0
}

/// Returns the static address `0x803400B0 + 0x26` (second slot with this id).
///
/// # Original (untabled)
/// - Extent: `0x801BC4E8..0x801BC4F8` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x26`.
///
/// # Returns
/// `0x803400D6`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_803400d6_801bc4e8() -> u32 {
    0x8034_00D6
}

/// Returns the static address `0x803400B0 + 0x98`.
///
/// # Original (untabled)
/// - Extent: `0x801BC4F8..0x801BC508` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x98`.
///
/// # Returns
/// `0x80340148`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_80340148_801bc4f8() -> u32 {
    0x8034_0148
}

/// Returns the static address `0x803400B0 + 0xBE`.
///
/// # Original (untabled)
/// - Extent: `0x801BC508..0x801BC518` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0xBE`.
///
/// # Returns
/// `0x8034016E`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_8034016e_801bc508() -> u32 {
    0x8034_016E
}

/// Returns the static address `0x803400B0 + 0x10A`.
///
/// # Original (untabled)
/// - Extent: `0x801BC528..0x801BC538` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x10A`.
///
/// # Returns
/// `0x803401BA`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_803401ba_801bc528() -> u32 {
    0x8034_01BA
}

/// Returns the static address `0x803400B0 + 0x4C` (second slot with this id).
///
/// # Original (untabled)
/// - Extent: `0x801BC538..0x801BC548` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x4C`.
///
/// # Returns
/// `0x803400FC`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_803400fc_801bc538() -> u32 {
    0x8034_00FC
}

/// Returns the static address `0x803400B0 + 0x72` (second slot with this id).
///
/// # Original (untabled)
/// - Extent: `0x801BC548..0x801BC558` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x72`.
///
/// # Returns
/// `0x80340122`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_80340122_801bc548() -> u32 {
    0x8034_0122
}

/// Returns the static address `0x803400B0 + 0x130`.
///
/// # Original (untabled)
/// - Extent: `0x801BC558..0x801BC568` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x130`.
///
/// # Returns
/// `0x803401E0`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_803401e0_801bc558() -> u32 {
    0x8034_01E0
}

/// Returns the static address `0x803400B0 + 0x156`.
///
/// # Original (untabled)
/// - Extent: `0x801BC568..0x801BC578` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x156`.
///
/// # Returns
/// `0x80340206`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_80340206_801bc568() -> u32 {
    0x8034_0206
}

/// Returns the static address `0x803400B0 + 0x17C`.
///
/// # Original (untabled)
/// - Extent: `0x801BC578..0x801BC588` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8034` / `addi r3,r3,0xB0` / `addi r3,r3,0x17C`.
///
/// # Returns
/// `0x8034022C`.
///
/// # Confidence
/// high - three address instructions.
pub unsafe fn return_data_8034022c_801bc578() -> u32 {
    0x8034_022C
}

/// Returns `0` when the handle at `this + 0x10` is null, otherwise
/// tail-dispatches that object's vtable entry `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80180000`, extent 28 bytes, ending at the `bcctr 20,0` at
///   `0x80180018`; no `functions.tsv` row.
/// - Data word: `0x8032B264` (third of the four entries at
///   `0x8032B25C..0x8032B268`: `0x8017FFC0, 0x8017FFE0, 0x80180000,
///   0x80180090`; the type name `nw4hbm::lyt::Layout` starts at
///   `0x8032B26C`).
/// - Observed: `lwz r3,0x10(r3)`; `cmpi cr0,3,r3,0`; `bclr 12,2` (`beqlr`,
///   the null return); `lwz r12,0(r3)`; `lwz r12,0x1C(r12)`;
///   `mtspr ctr,r12`; `bcctr 20,0`. The `bclr 20,0` at `0x8018001C` is
///   unreachable from this path and is a separate four-byte leaf.
///
/// # Arguments
/// * `this` - object whose `+0x10` handle is tested (r3).
///
/// # Returns
/// `0`, or the callee's `r3` from the `+0x1C` virtual.
///
/// # Side effects
/// At most one virtual tail call on the handle.
///
/// # Confidence
/// high - the null test, the double indirection and the slot offset are
/// literal.
pub unsafe fn call_object_vslot1c_80180000(this: usize) -> u32 {
    let obj80180000 = Obj80180000::at(this);
    let object = obj80180000.unk_10() as usize;
    if object == 0 {
        return 0;
    }
    let vt = crate::platform::read_u32(object) as usize;
    let f = crate::platform::read_u32(vt + 0x1C) as usize;
    crate::platform::call1(f, object as u32)
}

/// Reads the big-endian `u16` through the cursor word at `this` and advances
/// that word by 2.
///
/// # Original (untabled)
/// - Address: `0x80188960`, extent 28 bytes, ending at the `blr` at
///   `0x80188978`; no `functions.tsv` row.
/// - Data word: `0x8032C6F4` (pointer word `+0x8` of the 12-byte record at
///   `0x8032C6EC`: `0, 0xFFFFFFFF, 0x80188960`); the record at `0x8032C704`
///   holds `0x80188980` in the same slot.
/// - Observed: `lwz r5,0(r3)` / `mr r6,r3` / `lwz r4,0(r3)` / `lhz r3,0(r5)` /
///   `addi r0,r4,2` / `stw r0,0(r6)` / `blr`. The cursor word is loaded twice
///   before the store, and `lhz` zero-extends.
///
/// # Arguments
/// * `this` - cursor holder; `[this]` is the byte address to read (r3).
///
/// # Returns
/// The zero-extended `u16` read at the old cursor in `r3`.
///
/// # Side effects
/// Stores `old + 2` back to `[this]`.
///
/// # Confidence
/// high - all seven instructions are literal; endianness follows `lhz`.
pub unsafe fn read_u16_cursor_80188960(this: usize) -> u32 {
    let cursor = crate::platform::read_u32(this) as usize;
    let value = crate::platform::read_u16(cursor) as u32;
    crate::platform::write_u32(this, cursor.wrapping_add(2) as u32);
    value
}

/// Reads the byte through the cursor word at `this` and advances that word
/// by 1.
///
/// # Original (untabled)
/// - Address: `0x80188980`, extent 28 bytes, ending at the `blr` at
///   `0x80188998`; no `functions.tsv` row.
/// - Data word: `0x8032C70C` (pointer word `+0x8` of the record at
///   `0x8032C704`) and `0x8032C7F8` (the record at `0x8032C7F0`); both records
///   read `0, 0xFFFFFFFF, 0x80188980`.
/// - Observed: `lwz r5,0(r3)` / `mr r6,r3` / `lwz r4,0(r3)` / `lbz r3,0(r5)` /
///   `addi r0,r4,1` / `stw r0,0(r6)` / `blr`. Same double cursor load as the
///   `u16` sibling `0x80188960`.
///
/// # Arguments
/// * `this` - cursor holder; `[this]` is the byte address to read (r3).
///
/// # Returns
/// The byte read at the old cursor in `r3`.
///
/// # Side effects
/// Stores `old + 1` back to `[this]`.
///
/// # Confidence
/// high - all seven instructions are literal.
pub unsafe fn read_u8_cursor_80188980(this: usize) -> u32 {
    let cursor = crate::platform::read_u32(this) as usize;
    let value = crate::platform::read_u8(cursor) as u32;
    crate::platform::write_u32(this, cursor.wrapping_add(1) as u32);
    value
}

/// Returns the constant address `0x803400B0`.
///
/// # Original (untabled)
/// - Address: `0x801BC4A0`, extent 12 bytes, ending at the `blr` at
///   `0x801BC4A8`; no `functions.tsv` row.
/// - Data word: `0x80340374` (slot 0 of the jump table at `0x80340374`; the
///   dispatcher at `0x801BC484..0x801BC49C` builds the base with
///   `addi r4,r4,884` and indexes it with `lwzx r4,r4,r0`).
/// - Observed: `lis r3,0x8034` / `addi r3,r3,176` / `blr`; the returned
///   address lands in a data run whose first word is `0x060000F0`.
///
/// # Returns
/// `0x803400B0` in `r3`.
///
/// # Confidence
/// high - the two address-forming instructions are literal.
pub unsafe fn return_data_803400b0_801bc4a0() -> u32 {
    0x8034_00B0
}
