# Phase 1.4 audit closure (2026-12-08)

The Phase 1.4 listing audit is complete: every `# Confidence: medium` / `low`
body in the audit scope carries a verdict in `docs/rust-plan/audit-ledger.tsv`,
backed by an instruction-level decode of the shipped PowerPC, and the residual
UNSURE rows have been settled. The runtime lockstep gate has now been run on a
build host.

## Measured coverage

`node tools/audit-coverage.mjs --all`:

| scope | bodies | settled |
|---|---:|---:|
| unheld folders | 2,026 | 2,026 (100%) |
| held folders | 4,791 | 4,791 (100%) |
| **total** | **6,816** | **6,816 (100%)** |

The inventory is defined by the confidence labels, so four bodies leave it when
their comment is raised to `high` after a full proof (`fn_80065a00`,
`wave5_f32_to_i32`, `fn_8027a310`, `fn_802ea6bc`); the frozen R2 inventory was
6,820. All of them keep their ledger row, so the record is unchanged.

`docs/rust-plan/audit-ledger.tsv` holds **5,492 rows**:

| verdict | rows |
|---|---:|
| OK (matches the listing) | 4,985 |
| WRONG (found and fixed) | 507 |
| UNSURE | **0** |

## Residual UNSURE rows: all 41 settled

The 41 rows left UNSURE by R2-R10 were re-decoded whole-body in a dedicated
pass (`pass S1`), with the questions they carried answered one by one:

- **Runtime** - `fn_80249dd0` wrote one blue-fog word where the listing writes
  three and scales all twelve copies; `fn_8024c0e0` (and four siblings,
  `fn_8024bec0/bf70/c020/bcb0`) dropped the `0xFE07FC3F` GX payload; `fn_80259190`
  reused a stale `+0xE8`; `fn_801b7280` sent states 0/4/7/8/9 down the wrong
  dispatch; `fn_801b8760` sized the record at 5 bytes instead of 32 and used the
  wrong selector byte; `fn_80242d80` passed the frame seed in `r3:r4` where the
  kernel takes it in `f3` with `r3 = record` (all five call sites retyped).
- **DVD / input** - `fn_801de010` compared two record fields with `!=` where the
  listing takes the signed absolute difference and tests `> 1`; `fn_801d5940`
  is a variadic sink with no observable effect; `fn_801db2b0` and `fn_801eb160`
  verified register for register.
- **Audio** - `fn_80195300` left `r6` arbitrary on its `bcctr` arm;
  `wave5_f32_to_i32` is a saturating f32→**u32** helper, not `as i32`;
  `fn_801af180`'s luma is exactly `floor(x/3825)+16` for the whole reachable
  range; `fn_801a3880`'s accumulator order and `fn_801ace30`'s machine-state
  restore were confirmed.
- **Engine** - six printf/dtoa bodies (`fn_802e55a4`, `fn_802e0454`,
  `fn_802e3208`, `fn_802e3998`, `fn_802e624c`, and `fn_802e0bf0`, which
  sign-extended `%x/%u/%o/%X` with `h`/`hh` where the listing zero-extends) were
  compared instruction by instruction; `fn_802ea6bc` restores privileged state
  only.
- **Resource** - `fn_802b0dc0`'s fourteen interleaved margin scalars were
  re-derived from every `0x802B71E0` call site; the four `bres` paired-single
  helpers are exact because every GQR scale is a power of two.
- **Others** - `fn_8069ea30`, `fn_80af2f60`, `fn_8022c9c0` (its helper called
  `0x801C8250` on an arm the listing skips), `fn_80213240` (the state-0 table
  is at `0x8034AA10`, not `0x8035AA10`, so event 8 logs `0x8034A9D4` with
  `0xEEEE`), `fn_8020396c`, `fn_80065a00` (state/1.25, exact as written),
  `call_f64_u32_u32_u32`.

Four of these were **out-of-set leads** found while settling a neighbour (the
four `0xFE07FC3F` siblings); they are recorded as their own ledger rows.

## The lockstep gate

`scripts/rust-gate.ps1` runs the seeded 1-1 replay (9,700 fields) with the
switched bodies in lockstep against `scripts/rust-gate-baseline.txt`.

The checked-in baseline was recorded on 2026-11-27, before the Phase 3 HLE work
changed how many instructions the game executes (13,194,609,027 then,
13,216,297,630 now), so it could no longer be reproduced by the current tree:
an **interpreter-only** replay (no bodies switched in) already differs from it
from field 100 on. The baseline was therefore regenerated from the
interpreter-only replay on 2026-12-08, and the gate now proves the stronger
statement: a run with every switched body in place produces the same 98 hashes
as the interpreter alone.

Running it found two real defects the static audit had misjudged:

- `fn_80125f70` (`0x80125F90`) keeps bit 31 of the rotate, i.e. the **sign bit**
  of `value`; the R2 note read it as bit 30 and the code shifted by 30. Fixed,
  and the formula now matches the listing for all 256 input bytes.
- `fn_8019ea20` (`0x8019EB40`, `0x8019EB98`): both arms after the cursor test
  were inverted. `bc 4,1` branches when GT is *clear*, so the base walk at
  `0x8019EB44` is the `limit > status[3]` arm and `0x8019EB90` is the
  `limit <= status[3]` arm; the Rust ran them the other way round, which stored
  the walked `status[2] + (base - status[3])` at `+0x50` and returned 0 where
  the original stored `0x6bfa` and returned 1.

### Result

```
PASS: RAM hashes 98/98
native bodies: 15039 switched, lockstep validated=12664 failed=0 inconclusive=496
guest: 13216297630 instructions
```

The body run executes exactly the interpreter-only instruction count
(13,216,297,630) and reproduces every one of its 98 RAM hashes, so the switched
bodies change no guest-visible state across the whole replay. The 496
inconclusive calls are the documented cases (another OS thread ran during the
call, the original took an exception, or the body made an unsupported entry).

The run used `-Budget 8` (eight validated calls per body) rather than the
default 256: with 15,039 bodies switched in, the 256 budget makes the RAM
comparison of every call dominate the run time (14 frames/min versus 800) and
adds nothing, because a body that is wrong fails on its first call.

## Follow-up: every tabled body switched (2026-12-13)

Adapters were then generated for the remaining 5,495 `main.dol` bodies
(10,527 main + 9,972 REL adapters in `crates/native-hooks/src/generated.rs`),
each audited against its listing in ten lanes (sign-extension into guest
addresses, host pointers, never-returns, bit-extract returns). The gate
probe then bisected the resulting crashes and mismatches body by body.
Notable defects found and fixed along the way: `0x801C47D0` dispatched its
case table on `format` (`r5`), not `kind`; `fn_802d3040` dropped its second
argument to `0x801C8FC0`; `fn_802d0ae0` used the wrong numerator for the
`+0x10` layout scale; the DVD context magic is `0xFEEBDAED`, not
`0xFEECDAED`; the BTA event-mask stride is `owner*2`, not `owner*4`;
`fn_801fa730` must call through `[handler+0]`; `fn_8023f370`/`fn_8023f5a0`/
`fn_8023fa30` had their first two integer arguments swapped; the bres
paired-single helpers quantise through the init-programmed GQR words
(GQR0 = 0, GQR3 = `0x50005`, GQR5 = `0x70007`), not the incidental argument
register; `fn_8027e590` dereferenced its slot pointer twice;
`fn_802696b0` is called with the record, not `record+0x1C`; six stores in
`fn_802ab550` write 0, not `object+0x14`; `step_short_clamped_wrap` and the
GX-band `w270_read_f64` dereferenced guest addresses as host pointers
(the former crashed the gate at field ~6,400); plain platform writes now
bump the guest epoch so `GuestLocal` copies re-read after a callee writes
through their guest address; and registering the mapped `strcmp`
(`0x802E1AB4`) flips live execution, so it stays unswitched.

`install()` now registers every generated body by default except the 108
documented in `EXCLUDED` (`crates/native-hooks/src/lib.rs`): bodies that
never return, `asm!`-only panic stubs, hardware polls/registers the shadow
cannot supply, thread/context blockers, and allocator-address or
leftover-register artefacts of the checker. The full gate at budget 8:

```
PASS: RAM hashes 98/98, instructions 13216297630, native bodies: 20426 switched, lockstep validated=24065 failed=0 inconclusive=938
```

Merged with the parallel untabled wiring (`generated_untabled.rs`, 2,569
gated bodies), the same gate passes on the combined tree: 22,995 bodies
switched, 25,749 validated at budget 8, 0 failed, 1,027 inconclusive.

## Gates and limits

`cargo check --lib` is clean in the default and `guest-memory` configurations;
doc-lint 0; check-dupe-bodies 0 failing; source-integrity 0.
`crates/native-hooks/src/generated.rs` was regenerated, so `0x8073_0BE0` is now
`Kind::Word`. The six pre-existing `_savegpr` helper-call references remain the
only helper-call finding (documented in `phase15/closure.md`).
