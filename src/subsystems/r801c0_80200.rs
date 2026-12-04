//! Staging range `0x801C0000-0x80200000` - promoted out.
//!
//! This address-range lane translated two SDK clusters and has now handed all
//! 20 functions to semantic modules:
//!
//! * **DVD / FST** (`0x801CA650`-`0x801CB2E0`) → [`crate::runtime::dvd`]:
//!   FST caching, path lookup, open/read/close, disc-change and completion
//!   callbacks.
//! * **WPAD / KPAD** (`0x801DF570`-`0x801E1060`) → [`crate::runtime::input`]:
//!   Wii Remote control-block reset/bring-up, locked field accessors,
//!   connection/reset callbacks and the public callback setters.
//!
//! # Remaining staging
//!
//! **None.** Every translated function had evidence for its subsystem, so none
//! was left behind. The low-confidence entries are field-semantics gaps, not
//! role gaps: the DVD event-ring helpers and the WPAD/KPAD accessors still
//! share the FST globals or the 0x9C0-byte control blocks named in their docs.
//!
//! This file is retained only because [`crate::subsystems`] still declares
//! the range module; that declaration and this header can be retired by the
//! range owner. Per-function promotion records live in
//! `docs/COVERAGE_r801c0_80200.md` and `ledger/agents/r801c0_80200.csv`.

// ===========================================================================
// Lane P34 (leaf slice `l11`) - 2 four-byte leaves in
// `0x801CAD20..0x801D5500`
// ===========================================================================
//
// Two pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr`, a branch or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x801CAD20 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801CAD20`.
/// - Address: `0x801CAD20`, extent `4` bytes, the single word `blr` at
///   `0x801CAD20`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x80429620` in slice `l11`, role unknown.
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
pub unsafe fn fn_801cad20() {}

// ---------------------------------------------------------------------------
// 0x801D5500 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801D5500`.
/// - Address: `0x801D5500`, extent `4` bytes, the single word `blr` at
///   `0x801D5500`; the preceding word is `b 0x801D4C40`
///   (the neighbouring body's tail branch) and the following word is zero.
/// - Table: pointer word at `0x8042E2D4` in slice `l11`, role unknown.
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
pub unsafe fn fn_801d5500() {}

