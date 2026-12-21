# Phase 1.4 audit round R2/R3 - held-folder progress (2026-12-07)

Scope: the medium/low-confidence bodies in the held folders
(`enemies`, `bosses`, `objects`, `stage`, `engine`, `audio`, `runtime`,
`game/player.rs`, `actors/base`), excluding `src/subsystems/` and the player
port files.

## Measured coverage

`node tools/audit-coverage.mjs --held`:

| | bodies |
|---|---:|
| held inventory | 4,794 |
| settled before R2 | 633 |
| settled by R2/R2b/R3 (ledger) | 2,259 |
| **remaining** | **2,535** |

`--all`: 2,026 unheld (complete) + 2,259 held = **4,285 / 6,820 (62.8%)**.

The ledger (`docs/rust-plan/audit-ledger.tsv`) now holds 2,923 rows:
2,040 OK, 855 WRONG (found and fixed), 28 UNSURE. Per-body evidence for this
round is in `audit-r2-notes.tsv`.

## What was audited

- Ten R2 lanes: `runtime/bt|dvd|os|input`, `engine/display|dsys|main_loop`,
  `audio/ax|seq`, `runtime/cpp`, `stage/bc|bg|ice|nice_boat|da_mask`,
  `game/player.rs`, `enemies/bullet_bill|chain_chomp`,
  `actors/base/enemy_base`.
- Twenty R2b lanes over the remaining enemy/object/boss files and several
  stage/engine residues.
- Follow-up passes for every lane that hit its budget: seq/cpp, dvd, bg,
  ice/nice-boat, bc, main_loop, os, player/coin, gx_band, archive, bres.

Representative fixes (all listing-proven; addresses and proving instructions
in `audit-r2-notes.tsv`):

- `audio/seq.rs`: tempo is a signed int→f32 divide; stream destructors take the
  stream in `r3`. `audio/ax.rs`: HID0 hand-off, `fsubs/fmuls/fdivs` rounding.
- `runtime`: 64-bit halves in `fn_801bb680`, re-read-after-call slots, EXI loop,
  `src/runtime/cpp.rs` effect-slot constructor `r3` capture.
- `enemies`: inverted side/height/trigger branches in bullet-bill, chain-chomp,
  toge, pokey, monty-mole and wiggler bodies; `extsb`/`extsh` argument
  truncations; sign-extended player slots; swizzled spawn positions.
- `stage`: single-precision grid/spline math, `y`-march through the caller's
  point, mask bits, `limit - 16` border, `+0x50` lookup lane.
- `engine`: contiguous two-float points, 1.0 speed constant.
- `swoop` matrix word 11 is the `0x80B2AC44` constant (7250.0), not a field.
- `boss_koopa_demo`: sound 6 for `total > 5.0`, sound 7 for `0 < total <= 5.0`.

## Remaining (2,535 bodies)

The bulk is `runtime/bt` (~250), `runtime/os` (~111), `runtime/input`, the
large enemy files, `objects/`, `bosses/` and `stage/` residues. Every one has
been assigned at least once; the remaining bodies were not decoded before the
lane budgets ran out, or need a build-host lockstep check for the hardware
paths. The audit resumed in R4 at the point the provider limit interrupted it;
`docs/rust-plan/audit-r2-notes.tsv` carries the per-body verdicts already
settled.
