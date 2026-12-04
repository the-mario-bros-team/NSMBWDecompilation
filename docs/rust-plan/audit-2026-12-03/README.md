# 2026-12-03 unheld-folder audit (DeepSeek V4.1)

Audit of the `# Confidence: medium` / `low` bodies in the folders no other
worker held:

`src/world_map/`, `src/ui/`, `src/resource/`, `src/game/` (not
`player.rs`), `src/menus/`, `src/hud/`, `src/framework/`, `src/game_data/`,
`src/scenes/`, `src/render/`, `src/boot/`.

## Method

Every body was decoded from the shipped PowerPC in `work/dol/main.elf` or the
four REL ELFs (`work/rels/elf/`), whole-body with `STOP=0`, and compared
instruction by instruction with the Rust. A fix was made only where the listing
proves a difference. `BRIEF.md` records the decoder rules and the bug classes
checked; `coverage-inventory.mjs` / `.json` are the inventory used to track
which confidence blocks a lane had settled.

The runtime lockstep gate cannot be built on this host (no MSVC linker or
CMake). The evidence is therefore the instruction-level listing plus
`cargo check --lib` (0 errors, 24 warnings), `doc-lint` 0, the duplicate-body
gate 0 failing, and the helper/page-offset/source-integrity checks. The fixes
still need a `scripts/rust-gate.ps1` run on a build host before they count as
runtime-verified.

## Reports

`lane-*.md` hold one report per audit lane, with the address, verdict and the
proving instructions for each body. `lane-AR`, `lane-AS`, `lane-BC`, `lane-BE`,
`lane-BF`, `lane-BJ`, `lane-BN` are independent review passes; their
corrections are also called out in `../audit-leftovers.md` under
"2026-12-03 second audit wave".

This directory is a snapshot taken while later lanes were still running; the
newest lane reports and the final counts are in the `RUST_PLAN.md` progress row
and `CONTEXT.md`.

No game assets or extracted content are included.
