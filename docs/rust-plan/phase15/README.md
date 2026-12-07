# Phase 1.5 — untabled `main.dol` transcription

Wave 226 found **2,457** function starts in `main.dol` with no `functions.tsv`
row. 259 already have a body; the rest are Phase 1.5. This directory is the
reproducible inventory for finishing them.

## Inventory

Rather than trust the frozen 2,457 count (waves 228–238 added 259 bodies), the
inventory is re-derived from the shipped image:

- `scan.mjs` walks every data word in `work/dol/main.elf`, keeps pointers into
  an executable segment, and drops addresses that are in
  `ledger/functions.csv`, have an `fn_<addr>` definition, or already carry
  `# Original (untabled)`.
- It finds **3,409** candidate bodyless targets; **560** have a standard
  `stwu r1` / `mflr r0` prologue and the preceding word is a terminator, `nop`
  or zero (the transcription pool). **348** are `blr` leaf stubs.
- `candidates-stwu.tsv` / `candidates-leaf.tsv` are those lists
  (`address`, `word0`, `pointers`, `first_sites`).
- `pick.mjs <table> <slots>` lists bodyless targets in one vtable/pointer table;
  `locate.mjs` expands a pointer site to its run base and looks for an owner
  file in `src`.
- `BRIEF.md` is the lane contract: entry verification, extent rules, doc block,
  and the address-range module table.

The 560 pool is split into 20 slices of 28 (`work/phase15/slices/s00..s19` on
the working machine); slices are disjoint, so lanes can run in parallel.

## Staging

Bodies go to `src/subsystems/r*.rs` (address-partitioned extraction modules,
`docs/ORGANIZATION.md`), never to `ledger/functions.csv`, and carry
`# Original (untabled)` with address, measured extent, pointer site and observed
instructions. They are promoted to semantic modules once their subsystem is
understood.

## Progress

- First committed batch: **14 bodies**, slice s02, `r80014_80040.rs`
  (commit `f7f7505`).
- The first-pass 560/348 pools are exhausted. Re-running `scan.mjs` and
  `scan-text.mjs` after each wave shrank the live set from 807 starts to 419
  (118 data-referenced + 301 unreferenced) and finally to the current residual
  sweep; the large/oblique deferrals are collected in
  `work/phase15/deferred/d00..d07`.
- **1,450 untabled bodies** are staged in `src/subsystems/r*.rs` (about
  96.7% of the 22,709-row corpus when combined with the 20,509 already
  transcribed): **560 / 560** in `candidates-stwu.tsv` (first pool complete), **348 / 348** in
  `candidates-leaf.tsv`, **511 / 693** in `candidates-unreferenced.tsv`, plus
  31 outside those three lists. Three `stwu` starts have no list row and remain
  (`0x8029D340`, `0x8029DD40`, `0x8029E5B0`); `0x80278AD0` is transcribed in
  `src/audio/seq.rs`, and `0x801D9960` is covered inside `fn_801d9950` in
  `src/runtime/dvd.rs`, and the 177 remaining `blr` entries in
  `candidates-unreferenced.tsv` are interior returns audited in lanes P101–P111.
  Every body carries `# Original (untabled)` with address, measured extent and
  observed instructions; there are no ledger rows.
- Later batches are appended here and to the `RUST_PLAN.md` progress table.

The runtime lockstep gate cannot be built on this host (no MSVC linker/CMake),
so the evidence for each body is the instruction-level listing plus
`cargo check --lib` and the static gate tools. A build host must run
`scripts/rust-gate.ps1` before these count as runtime-verified.


## Unreferenced starts

`scan-text.mjs` adds the prologue-shaped starts in executable `.text` that no
data word names: **693** more (25 slices), after excluding the ledger,
`fn_<addr>` definitions, staged `# Original (untabled)` bodies and the
data-referenced list. Together the live pool is 3,409 data-referenced
candidates + 693 unreferenced = **4,102 candidate starts**; the 560 + 348 split
above is the first-pass subset.
