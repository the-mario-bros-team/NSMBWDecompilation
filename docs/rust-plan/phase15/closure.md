# Phase 1.3 closure — untabled pointer-table map (2026-12-06)

The last documented untabled bodies were resolved by sweeping every address in
`docs/UNTABLED_POINTER_TABLES.md` that had no body or literal in `src`:

- **37 new leaf bodies** were transcribed (all in `src/subsystems/r*.rs`), after
  resolving each doc address through its zero padding to the real start.
- Every other doc address was accounted for in one of three ways: it resolves to
  an already-translated body (`fn_<addr>` present), it is alignment padding
  before that body, or it is an interior instruction / table literal rather
  than a function start. The per-address evidence is in the
  `// SKIPPED` lines of `work/p13*/out*.rs` on the working machine.
- `docs/rust-plan/phase15/untabled-interior.md` records the addresses that are
  interior words, with the start-test rule.

The live `scan.mjs --all` / `scan-text.mjs` residual after the sweep is
dominated by jump-table arms and data words that point into live instruction
streams; the leaf/interior split is the same one the wave-238 accounting
described. The tabled corpus remains complete at 20,250/20,252 (the two
`game::bases` deferrals), and the estimated including-untabled total is now
22,000 / 22,709.

New bodies are listed by the pass ledger in `docs/RUST_PLAN.md`; static gates:
`cargo check --lib` 0 errors, doc-lint 0, check-dupe-bodies 0 failing,
source-integrity 0.
