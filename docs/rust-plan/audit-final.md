# Phase 1.4 audit closure (2026-12-08)

The Phase 1.4 listing audit is complete over its defined inventory: every
`# Confidence: medium` / `low` body in the audit scope now carries a verdict
in `docs/rust-plan/audit-ledger.tsv`, backed by an instruction-level decode of
the shipped PowerPC.

## Measured coverage

`node tools/audit-coverage.mjs --all`:

| scope | bodies | settled |
|---|---:|---:|
| unheld folders | 2,026 | 2,026 (100%) |
| held folders | 4,794 | 4,794 (100%) |
| **total** | **6,820** | **6,820 (100%)** |

`docs/rust-plan/audit-ledger.tsv` holds **5,489 rows**:

| verdict | rows |
|---|---:|
| OK (matches the listing) | 4,960 |
| WRONG (found and fixed) | 488 |
| UNSURE (documented, concrete reason) | 41 |

The unheld-folder scope was closed in R1; the held-folder scope was closed in
R2-R10 (ten lanes per wave, each body decoded whole-body with `STOP=0` against
the correct `main.dol`/REL ELF, fixing only listing-proven differences).

## What the rounds fixed (representative)

- **Runtime**: 64-bit halves, EXI/SI port commands, callback tables, HCI packet
  byte order, L2CAP little-endian fields, DVD callback receivers, context
  dereferences, 64-bit sign extension.
- **Audio**: signed tempo conversion, accumulator tap order, stream destructor
  receivers, HID2 paired-single guards, AX command fields.
- **Enemies/objects/bosses**: inverted branch polarity, `extsb`/`extsh`
  argument truncation, sign-extended player slots, swapped spawn positions,
  vtable-at-`+0x60` receivers, bubble-sort pass restarts, effect-id tables,
  missing store/argument sets.
- **Stage/engine**: single-precision grid math, `limit - 16` borders, `+0x50`
  lookups, two-float/three-float argument blocks, contiguous point buffers,
  libm sqrt/log/atan rounding fixes.
- **Resource**: archive `+0x1C`/`+0x10` calls, float-vs-int slots,
  `w270_rlyt_quad` corners, text/queue headers, `psq_st` lanes.

## Residual UNSURE (41 rows)

Each row carries the exact question, e.g.:

- four `boss.rs` 16-byte virtual tail jumps whose vtable targets are not
  decodable from the stub;
- seven multi-KB `main_loop` libm/state bodies where only the prologue and
  call graph were proven;
- `archive.rs fn_802b0dc0` (3.6 KB interleaved margin pairs);
- four host-only `psq_*` helpers with no guest address;
- hardware-context bodies whose full behaviour needs a lockstep run.

## Gates and limits

`cargo check --lib` is clean in the default and `guest-memory` configurations;
doc-lint 0; check-dupe-bodies 0 failing; source-integrity 0. The runtime
lockstep gate (`scripts/rust-gate.ps1`) still needs a build host with the MSVC
linker/CMake; this host cannot run it. The six pre-existing `_savegpr`
references remain the only helper-call finding (documented in
`phase15/closure.md`). `crates/native-hooks/src/generated.rs` still lists
`0x8073_0BE0` as `Kind::Void` after the body gained its `u32` return; rerunning
`tools/gen-native-adapters.mjs` on a build host will refresh it.
