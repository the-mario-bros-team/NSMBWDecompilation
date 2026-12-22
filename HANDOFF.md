# NSMBWDecompilation Handoff

## Overview
This repository is the decompilation of the Nintendo Switch Mario game **NSMBW**. The goal is to achieve full translation coverage, clean build, and a functional Windows port.

## Current Status
- **Translated rows**: 20,225 / 20,250 (99.99%)
- **Partial rows**: 23 (defensible residue – bodies exist but require ABI/contract changes)
- **Stub rows**: 2 (`sdk_panic`, `set_exception_handler`)
- **Deferred functions**: 2 in `game::bases` (`0x806E2BF0`, `0x80697090`)
- **Uncovered prologue targets**: 0 (all 441 previously uncovered targets have been resolved)
- **Remaining tabled functions**: 0
- **Coverage**: 99.99% (20,250 rows accounted for)

## Remaining Tasks
1. **Implement the two `game::bases` deferrals**
   - Addresses: `0x806E2BF0` and `0x80697090`
   - Reason: read state that no shipped code writes.
   - Action: write full Rust bodies or formally mark as no‑op if appropriate.

2. **Complete the 23 partial implementations**
   - Provide full, idiomatic Rust bodies for each partial row.
   - Ensure the ledger status changes from `partial` to `translated`.

3. **Finalize the 2 stubs**
   - `sdk_panic` (`0x801AD4E0`)
   - `set_exception_handler` (`0x801AD610`)
   - Add proper documentation and, if needed, minimal functional bodies.

4. **Advance the Windows port**
   - Abstract away absolute Wii addresses.
   - Implement a memory/host‑bus layer.
   - Begin P0‑P4 milestones once core translation is verified.

5. **Refresh documentation**
   - Update `docs/COVERAGE_FINAL.md` and `docs/NEXT_STEPS.md` to reflect current coverage, remaining tasks, and next milestones.

6. **Verification**
   - Run `cargo check` – must be clean.
   - Ensure all gate tools report green.
   - Verify ledger counts match the target (20,248 translated rows + 2 stubs).

## Immediate Next Steps
- **Start with the `game::bases` deferrals** – they are the smallest remaining functional gaps and will bring the ledger closer to the target count.
- After implementing the deferrals, move to the 23 partials, focusing on those with the highest confidence (high/medium) to maximize translation efficiency.

*All further work should follow the lane template described in `docs/NEXT_STEPS.md` and keep the documentation standards outlined in `docs/RUST_STYLE.md`."
