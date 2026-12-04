//! Range lane `r80180_801c0` - main.dol entry addresses `0x80180000..0x801C0000`.
//!
//! # What this module covers
//!
//! Every function this lane translated before Phase 1.5 has been promoted. The
//! file is kept because `src/subsystems/mod.rs` still declares the lane, and it
//! remains the address record for range 12 in `docs/LANES.md`. Its only code is
//! the Phase 1.5 untabled leaf staging at the end.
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
//! None. The module has no imports, no calls and no constants.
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
//! # Confidence summary
//!
//! Thirteen staged bodies: the two destructors and the init sequence are
//! `high`, the state update is `medium`, and the nine `blr` leaves are `high`;
//! each `# Confidence` block states what is literal and what is inferred.

use crate::platform::{self, read_u8, read_u32, write_u8, write_u32, GuestLocal};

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
pub unsafe fn fn_80183fd0(this: u32, arg4: u32) {
    if read_u32(this as usize + 0x0C) != 0 && read_u8(arg4 as usize + 0x50) & 0x04 != 0 {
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
pub unsafe fn fn_801847d0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let child = read_u32(this as usize + 0x28);
        write_u32(this as usize, 0x8032_B378);
        if child != 0 && read_u8(child as usize + 0x54) == 0 {
            let vtable = read_u32(child as usize);
            let method = read_u32(vtable as usize + 8);
            platform::call2(method as usize, child, 0xFFFF_FFFF);
            let allocator = read_u32(0x8037_8008);
            platform::call2(0x801D_5550, allocator, child);
            write_u32(this as usize + 0x28, 0);
        }
        platform::call1(0x8017_E5F0, this.wrapping_add(0xE4));
        platform::call4(0x802D_CA98, this.wrapping_add(0xD4), 0x8018_E490, 4, 4);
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
pub unsafe fn fn_80194b90(this: u32, arg4: u32) {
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
    write_u32(this as usize + 0x94C, handle);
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
pub unsafe fn fn_80194c50(this: u32) {
    platform::call0(0x802D_6560);
    let global = read_u32(0x8042_A4B0);
    platform::call1(0x8019_DF40, global);
    platform::call0(0x802D_6930);
    platform::call1(0x8019_55F0, this);
    let mut enabled = false;
    if read_u32(this as usize + 0x910) != 0 && read_u8(this as usize + 0x8F2) != 0 {
        if platform::guest_fn!(0x8026_67D0, fn() -> u32)() == 0 {
            enabled = true;
        }
    }
    if enabled || read_u32(this as usize + 0x908) != 0 {
        let global = read_u32(0x8042_A4B0);
        let value = platform::call1(0x8019_EA20, global);
        write_u8(this as usize + 0x93C, value as u8);
    } else {
        write_u8(this as usize + 0x93C, 0);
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
pub unsafe fn fn_80183a40() {}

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
pub unsafe fn fn_80183ac0() {}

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
pub unsafe fn fn_801b4810() {}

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
pub unsafe fn fn_801f8810() {}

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
pub unsafe fn fn_801f9d24() {}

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
pub unsafe fn fn_801f9d44() {}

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
pub unsafe fn fn_801f9d64() {}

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
pub unsafe fn fn_801f9d84() {}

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
pub unsafe fn fn_801f9da4() {}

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
pub unsafe fn fn_801f9dc4() {}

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
pub unsafe fn fn_801f9de4() {}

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
pub unsafe fn fn_801fa838() {}

