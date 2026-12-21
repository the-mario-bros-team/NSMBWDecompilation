# Phase 1.3 closure - untabled pointer-table and data-referenced sweep (2026-12-06)

Two sweeps closed the untabled `main.dol` map:

1. **Documented pointer tables** - every address in
   `docs/UNTABLED_POINTER_TABLES.md` without a body or literal in `src` was
   resolved: 37 new leaf bodies, and every other address proved to be padding,
   an interior instruction or an already-translated body.
2. **Live data-referenced scan** - `scan.mjs --all` was re-run and every
   start-shaped address transcribed: **904 bodies** across
   `src/subsystems/r*.rs`, plus `fn_80278ad0` (2,612 B), `fn_8008b520` (784 B)
   and the three constant-return leaves `0x80121FA0`, `0x80242B90`,
   `0x802B9AA0` that the `b`-predecessor review uncovered (data words at
   `0x803240CC`, `0x8034E1DC`/`0x8034E220` and `0x8034FD9C`). A second pass
transcribed **206 data-referenced short leaves and vtable thunks** (8-24 B
constant returns, `lwz` getters, `lwzu`/`bcctr` forwarders and small stores);
the only candidates left out were two duplicates of semantic bodies
(`0x8015F930`, `0x800D4660`) and eleven interior epilogues/arms, all proved
against the listing.

The final scan residual is **0 start-like bodyless targets**. The remaining
1,192 data words still point into executable memory, but each is preceded by a
live instruction: 1,029 jump-table arms after a forward `b` to the switch join,
17 continuations after `bl`, 7 fall-through continuations after `bc`, and 138
mid-expression interior targets. They are listed in `data-interior.md`;
`0x80010138` is two zero pad words before the `stwu` start `0x80010140`.

Measured state: 24,787 `fn_` definitions; 20,250 / 20,252 tabled rows
(99.99%, the two `game::bases` deferrals); 5,657 untabled bodies carrying
`# Original (untabled)` evidence. Static gates: `cargo check --lib` clean in the
default and `guest-memory` configurations, doc-lint 0, check-dupe-bodies 0
failing, source-integrity 0.

The runtime lockstep gate still needs a build host (`scripts/rust-gate.ps1`);
this machine has no MSVC linker/CMake.

Known pre-existing residual outside this sweep: `tools/check-helper-calls.mjs`
reports six live `_savegpr` references (band `0x802DCD40..0x802DCDD4`) in
`src/subsystems/r80005_80014.rs` (`fn_80008c50`, `fn_80009400`, `fn_80009bd0`,
`fn_8000b530`, `fn_8000ba70`, `fn_8000c020`). Those bodies predate commit
`eed305a` and are a Phase 1.4 re-transcription item; none of the 909 bodies in
this sweep introduced a helper reference.
