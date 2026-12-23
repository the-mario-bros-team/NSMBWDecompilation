# Making one system readable

The shared rules for the per-system sessions that started 2026-12-22. Read `CONTEXT.md` (Holding, "Bug
classes found so far", "Checker notes"), `docs/RUST_STYLE.md` and `docs/rust-plan/FIELD_NAMES.md` too.

## What "readable" means here

The job is Phase 1's steps 3 and 4 (`docs/RUST_PLAN.md`): every function already has Rust, most of it
still looks like a disassembly. For each class in your system:

1. **Layout**: its fields, offsets and types in `layouts/<your-system>/<Class>.json` (same shape as
   `layouts/actor/*.json`, evidence included). Regenerate the views with `node tools/gen-layout-views.mjs`.
   Never edit `src/game/layouts.rs` by hand.
2. **Typed bodies**: `enemy.state_timer()` instead of `read_u32(actor + 0x6B4)`, records and arrays
   instead of offset arithmetic, named constants and enums for magic numbers, meaningful locals and
   parameter names.
3. **Docs**: one plain sentence on what each function does, plus the evidence headings
   `docs/RUST_STYLE.md` asks for. A module header that tells a newcomer where to start.

## Rules that keep it correct

- **Behaviour does not change.** A readability commit makes the same guest reads, writes and calls, in
  the same order, with the same registers, widths and signedness. The lockstep checker compares all of
  it; GX FIFO writes it can't see, so check those against the listing yourself.
- **A bug you find goes in its own commit**, with the listing lines that prove it.
- **Do not rename functions or move them between files.** The checker's adapters call them by path.
  Put the names you would give them in `docs/rust-plan/renames/<your-system>.tsv`
  (`address<TAB>new_name<TAB>evidence`); one later pass applies them all.
- **Field names** only from the sources `FIELD_NAMES.md` allows; otherwise `unk_<offset>`. Never read or
  copy the unlicensed NSMBW-Decomp.
- Stay inside your system's folders (your claim line in `CONTEXT.md`). Do not edit `CONTEXT.md`,
  `docs/RUST_PLAN.md`, `scripts/`, `tools/` or `crates/`.

## How to work

- **Haiku 5.5 does the bulk analysis** (at most 2 helpers at once, Agent tool `model: "haiku"`,
  `effort: "high"`): for one class or file (about 20 to 30 functions) a helper reads the listings and the
  current Rust and writes a notes file: what each function does, the field offsets with widths and
  evidence, names it can prove, and anything that disagrees with the listing. Notes go in
  `<work>/readable/<your-system>/<unit>.md` (`<work>` is the shared scratch folder your brief names). Ask for a reply of under 15 lines.
- **You write the Rust** (Sonnet 5.6, high effort), checking each claim in the notes against the listing
  before relying on it. Helpers never edit `src/`, run cargo or use git.
- **Watch your context**: one class at a time, read the parts of files you need, never a whole large
  listing you won't use.
- Disassembly: `node tools/disasm-ppc.js <elf> 0x<addr>` (`LEN=400 STOP=0` for long ones); ELFs are
  `<work>/main.elf` and, for REL code at analysis addresses,
  `<work>/rel-call0/d_{profile,bases,enemies,en_boss}NP.elf`.

## Checking, committing, reporting

- Type-check with `cmd //c '<work>\check.cmd <your worktree>'` (Git Bash, run in the
  background: checks queue behind each other and take minutes). **No other cargo command, no builds, no
  game runs, no gate**: the orchestrator does those.
- Commit one class or file at a time, only when the check passes, as
  `Jett Irgens` with the repository's email (`git -c user.name="Jett Irgens" -c user.email="$(git log -1 --format=%ae)" commit`),
  message `readable(<system>): <what>`, ending with `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
  **Never push.**
- After a batch of roughly 100 functions (or about 10 commits), end your turn with a short report: what
  is typed now, commits, the branch name, what you found wrong, and what is next. The orchestrator
  merges, gates and pushes, then asks you to continue.
- Write the state of your system (done, next, open questions) at the end of
  `docs/rust-plan/readable/<your-system>.md` in your last commit of each batch.
- No private paths, emails, addresses or machine details in committed files.
