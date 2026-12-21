# Phase 1.4 audit round R1 - unheld-folder completion (2026-12-06/07)

Scope: every `# Confidence: medium` / `low` body in the eleven folders no
other worker holds (`src/world_map`, `src/ui`, `src/resource`, `src/game` except
`player.rs`, `src/menus`, `src/hud`, `src/framework`, `src/game_data`,
`src/scenes`, `src/render`, `src/boot`).

## Inventory and coverage

`tools/audit-coverage.mjs` rebuilds the inventory from the source tree and
compares it with `docs/rust-plan/audit-ledger.tsv`:

| | bodies |
|---|---:|
| inventory (medium/low, unheld folders) | 2,026 |
| already settled by the 2026-12-03 lane reports | 1,375 |
| audited in this round (651 distinct bodies) | 651 |
| **remaining** | **0** |

The round deliberately excluded bodies that the lane reports had already
decoded; the rest were split into ten disjoint file sets and audited against
the shipped ELF (`work/dol/main.elf` or the matching REL ELF), whole-body with
`STOP=0`, per `BRIEF.md`.

## Result

`C:\NSMBW-rust\work\p14w\out*.tsv` records one row per body. Merged into the
ledger: **651 rows** (plus 4 upgrades from an earlier UNSURE), of which
**~600 OK** and **~50 listing-proven fixes**. The per-body evidence (address,
proving instruction, fix) is committed in `audit-r1-notes.tsv`.

Representative fixes:

- `resource/archive.rs`: archive `+0x1C` size/total calls and decoder `+0x10`
  read length were missing; 13 bodies read `lfs`/`stfs` slots as `u32`; the
  link reloads after the vtable call; a signed `lha`; the `w270_rlyt_quad`
  corners and the `0x801C7D90` argument rotation; unsigned int-to-float
  ladders in `fn_802cbe70`.
- `resource/bres.rs`: signed span/rows, Shift-JIS width `c > 0x80`, single
  `fdivs` ratios, `0x0000FFF0` width mask, the queue header order
  `{tag, flag, direction, len}`, the `psq_st` lane, five-word cursor/probe
  blocks and per-step `f32` rounding in the two large executors.
- `render/gx_band.rs`: 22 fixes - strip seam/closing-triple slots, `0.01f`
  single-precision steps, signed step conversion, `0xFE` change mask,
  reload-after-call links, `vtable_get` + indirect calls, table/record argument
  order, paired-single lanes.
- `game/bases.rs`, `game/stage.rs`, `game/actors/dokan.rs`: truncated `/4`
  for negative counts, a fifth float argument, widened anchor/edge blocks
  (4 and 6 floats), the per-part radial offset.
- `runtime`-adjacent and menu bodies: 16-bit banner flags, the battery
  sentinel `-0x1A0`, sound-arm polarity, splitter output registers.
- `framework/m3d.rs`: the delete call passes `r3` only.

## Remaining UNSURE

- `resource/archive.rs` `fn_802b0dc0` (3,624 B): eight `w270_rlyt_facet`
  `(first, second)` margin pairs are built with interleaved register
  allocation across `0x802B0E50..0x802B1B00`; the byte-level listing does not
  settle them. Left untouched; a lockstep run on a build host is the next
  evidence.
- Four host-only `psq_*` helpers in `bres.rs` have no guest address and no
  single listing to compare; they are marked UNSURE with that reason.

## Gates

`cargo check --lib` clean in the default and `guest-memory` configurations;
doc-lint 0; check-dupe-bodies 0 failing; source-integrity 0. The six
`_savegpr` helper references are pre-existing (documented in
`phase15/closure.md`), and the runtime lockstep gate still needs a build host.
