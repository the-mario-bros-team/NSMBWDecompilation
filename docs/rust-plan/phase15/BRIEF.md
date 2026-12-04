# Phase 1.5 brief: transcribe untabled main.dol functions

Repo: `<repo>` (branch `rust-guest-memory`). Read `CONTEXT.md` (rules, bug
classes), `docs/RUST_PLAN.md` Phase 1.5 and `docs/UNTABLED_POINTER_TABLES.md`.

## What this is

Wave 226 found function starts in `main.dol` with no `functions.tsv` row. 259
have a body; the rest do not. These bodies **never get a ledger row**; they
carry `# Original (untabled)` and live in the address-partitioned extraction
modules `src/subsystems/r*.rs` until their subsystem is understood (see
`docs/ORGANIZATION.md`). That is the sanctioned staging area for this work.

Your batch: `work/phase15/batchN.tsv` / `batchN-owner.tsv`
(`address`, `word0`, `pointers`, `first_sites`, `runbase`, `slots`, `owner`).
The `owner` column is informational; place bodies by address range instead:

| address | file |
|---|---|
| `0x80005xxx`-`0x80014xxx` | `src/subsystems/r80005_80014.rs` |
| `0x80014xxx`-`0x80040xxx` | `src/subsystems/r80014_80040.rs` |
| `0x80040xxx`-`0x80080xxx` | `src/subsystems/r80040_80080.rs` |
| `0x80080xxx`-`0x800C0xxx` | `src/subsystems/r80080_800c0.rs` |
| `0x80100xxx`-`0x80140xxx` | `src/subsystems/r80100_80140.rs` |
| `0x80140xxx`-`0x80180xxx` | `src/subsystems/r80140_80180.rs` |
| `0x80180xxx`-`0x801C0xxx` | `src/subsystems/r80180_801c0.rs` |
| `0x801C0xxx`-`0x80200xxx` | `src/subsystems/r801c0_80200.rs` |
| `0x80200xxx`-`0x80260xxx` | `src/subsystems/r80200_80260.rs` |
| `0x80260xxx`-`0x802EDxxx` | `src/subsystems/r80260_802ed.rs` |

## Per candidate

1. **Verify it is a function start.** The first word should be `stwu r1`
   (`0x9421xxxx`), `mflr r0` (`0x7C0802A6`), or a `blr` (`0x4E800020`) leaf.
   The word before it should be `blr`, a branch, `nop`, or zero. If not, skip
   and record why. Skip interior labels and jump-table arms.
2. **Measure the extent** by recursive descent:
   - `bcctrl` (`0x4E800421`) is a call and falls through.
   - conditional `bclr`/`bc` fall through; only the taken path matters.
   - unconditional `bclr 20,0`, tail `bcctr` (LK=0) and an unconditional `b`
     out of the body stop the walk.
   - a forward intra-body `b` is followed unless it targets a known start.
3. **Write the body** as `pub unsafe fn fn_<8hex>(...)` in the range module,
   using `platform::read_*`/`write_*`, `platform::callN`, `crate::platform::rel`
   for REL placeholders (none here), and `GuestLocal` for guest buffers. Infer
   the argument registers from the body (`r3` = this/object, `f1` first float,
   ...). If a body is only `blr`, write it as a no-op with `# Returns` noting
   the empty leaf; do not invent arguments.
4. **Doc block** (doc-lint requires it):

```
/// One-line purpose.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0xADDR`, extent `N` bytes, ending at `<terminator>`.
/// - Table: slot `<n>` of `0xRUNBASE` (word at `0xSITE`), `<role if known>`.
/// - Observed: `<the instructions that define the body>`.
///
/// # Arguments
/// * `a` - ...
///
/// # Returns
/// ...
///
/// # Confidence
/// medium - every branch/store is literal; <what is inferred>.
```

5. **Do not** add ledger rows, `Cargo.toml` entries, `generated.rs` adapters, or
   `#[no_mangle]`. Do not touch `docs/`, `CONTEXT.md`, or another lane's file.
6. Run `cargo check --lib`, `node tools/doc-lint.mjs src`,
   `node tools/check-dupe-bodies.mjs`, `node tools/check-source-integrity.mjs`.
   All must pass (24 warnings baseline).

Aim for **10-15 bodies per lane**, chosen from the batch's standard-prologue
candidates; skip false positives. If a candidate's body is too large/oblique to
settle, skip it and note it. Quality over count: a wrong body is worse than a
skipped address, because the runtime gate cannot run on this host.

## Report

`work/phase15/lane-<id>.md`: batch, count written, count skipped by reason, and
one line per written body (address, size, file, evidence). Return <=40 lines.
