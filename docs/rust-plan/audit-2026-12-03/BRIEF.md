# Audit brief (Phase 1.4, unheld folders)

Repo: `<repo>` (branch `rust-guest-memory`).
Read first: `CONTEXT.md` (rules and "Bug classes found so far"), `docs/RUST_PLAN.md`
(Phase 1.4 and the Progress table), `docs/rust-plan/audit-leftovers.md` (what is
already known; its "Deferred" entries are partly stale - always re-check a body
against its own listing before believing a note).

## The job

Audit `# Confidence: medium` and `# Confidence: low` bodies in the files you are
assigned. For every body: decode the shipped PowerPC from the real ELF, compare
it instruction by instruction with the Rust, and fix the Rust only where the
listing proves a difference. This is a correctness audit, not a refactor: no
renames, no comment rewrites, no formatting churn.

Target roughly 15-25 bodies per report, chosen for risk. Good candidates:
`read_u32(..) as f32`, `read_i32(..) as f32`, `call0`/`call_u8`/`call_u32`,
`read_u16` where the original uses `lha`/`lhz`, raw `this + 0xNNN` offsets in
actor code, pointer globals (`0x8042A...`, `0x8037...`) that may need a load
rather than the address, float arithmetic that may be `f32` or `f64`,
branch polarity, missing stores, and any body whose doc says "inferred",
"not modelled" or "partial".

## Decoding

EFLs are already generated:

| address range | ELF |
|---|---|
| `0x80000000`-`0x802FFFFF` (main.dol) | `work/dol/main.elf` |
| `0x80500000`-`0x805FFFFF` (d_profileNP) | `work/rels/elf/d_profileNP.elf` |
| `0x80600000`-`0x808FFFFF` (d_basesNP) | `work/rels/elf/d_basesNP.elf` |
| `0x80A00000`-`0x80BFFFFF` (d_enemiesNP) | `work/rels/elf/d_enemiesNP.elf` |
| `0x80C00000`-`0x80DFFFFF` (d_en_bossNP) | `work/rels/elf/d_en_bossNP.elf` |

```powershell
$env:LEN='120'; $env:STOP='0'
node tools/disasm-ppc.js work/rels/elf/d_basesNP.elf 0x807630c0
```

`STOP=0` is important: the tool otherwise stops at the first `blr`/`bctr`/`b`.
Read the whole body; establish its extent by recursive descent:

- `bcctrl` (`0x4E800421`) is a call and falls through.
- conditional `bclr`/`bc` fall through; only the taken path leaves.
- unconditional `bclr 20,0`, tail `bcctr` (LK=0) and an unconditional `b` out of
  the body stop the walk.
- a forward intra-body `b` is followed unless it targets a known function start.

Cross-check tricky registers with the raw words if the disassembler looks wrong.

## Bug classes to check (from `CONTEXT.md`)

- Fewer argument registers than the original sets (`r4`..`r10`, `f1`/`f2`).
- `call_u64(..) as u32` passes no arguments and reads `r4`.
- Signed 16-bit `r2`/`r13` offsets read as unsigned.
- Integers read as floats and vice versa; `lwz` passed where `lfs` was meant.
- `f64` arithmetic where the original uses `fadds`/`fmuls` (round every op).
- Swapped arguments, inverted tests, wrong masks, missing `extsh`/`extsb`,
  signed vs unsigned compares.
- Wrong call targets (a neighbour or a thunk vs its target).
- PMF calls need `r12` (`runtime::cpp::fn_802dcbfc_target` /
  `game::bases::interface_call_thunk`).
- Host pointers handed to the game: use `platform::GuestLocal`.
- Virtual calls: actors keep their vtable at `+0x60`; an embedded object's
  vtable is at `this + K`, not `*(this + K)`.
- Word tables (`lwzx`, index `<< 2`) read as byte tables.
- Pointer tables read as inline arrays.
- Tail calls forward every argument register (`r4`/`r5`/`f1`).
- Structs by value travel as pointers; struct returns use a hidden `r3` pointer.
- Floats stored with a numeric cast where the bits were meant (`.to_bits()`).
- The signed `xoris 0x8000` + `2^52 + 2^31` idiom is `as i32 as f32`; the
  unsigned one (no `xoris`, bias `2^52`) is `as u32 as f32`.
- Uninitialised stack bytes a callee reads: `GuestLocal::at_frame(offset, ..)`.
- Nested Rust-to-Rust calls whose original callee has a frame: wrap in
  `platform::in_frame(<original address>, || ..)`.

## Hard limits

- **Edit only the files assigned to you.** Do not edit `CONTEXT.md`,
  `docs/RUST_PLAN.md`, `docs/rust-plan/audit-leftovers.md`, `README.md`,
  `layouts/`, `src/game/layouts.rs`, `crates/`, `ledger/`, `generated.rs`, or
  any other agent's files.
- **Do not commit or push.** The coordinator commits.
- **Do not copy names, field names or layouts from the unlicensed NSMBW-Decomp.**
  Field names follow `docs/rust-plan/FIELD_NAMES.md`.
- If a body cannot be settled from the listing, leave the code alone and list it
  as UNSURE with the specific question.
- Never "fix" a body to match a stale doc note without decoding it yourself.

## Verify

From the repo root, after your edits:

```powershell
cargo check --lib
```

It must finish with 0 errors. The baseline is 24 warnings, so keep it at 24.
(The runtime lockstep gate cannot be built on this machine: there is no MSVC
linker or CMake. Listing proof + `cargo check` is the available evidence.)

## Report

Write a detailed report to `work/audit/<your-agent-name>.md` with one section per
body: address, file, verdict (FIXED / CORRECT / UNSURE), and the exact
instruction addresses that prove it. Then return a compact summary (<= 40 lines):
counts and the FIXED list with one-line causes.
