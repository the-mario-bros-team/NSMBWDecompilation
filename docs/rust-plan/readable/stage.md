# Readable Rust: stage

State of the `stage` system (`src/stage/`, `src/game/stage.rs`). `bc.rs` and `cc.rs` (`dBc_c`,
`dCc_c`) were typed last; their classes' base layouts stay in `layouts/actor/`.

## Done

- All 1,872 functions of the stage files have a doc comment.
- Object field accesses go through named views (`layouts/stage/`, plus the classes' own layouts
  where another session had one). Unknown fields are `unk_<offset>`. `dBg_ctr_c`, `dBg_c` and
  most of `dBgUnit_c` were typed by hand, the rest by script.
- Where a stage function uses a field past what another session's layout holds, the field is on a
  `<class>StageFields_s` view in `layouts/stage/`. The owning session can fold those into its class.
- Scripted accesses keep the width and signedness the Rust already had; they were not re-proven
  from the listing. Each function's accesses (address, width, order) were compared with the source
  from before the scripts ran.
- Names for the one later rename pass are in `docs/rust-plan/renames/stage.tsv`.

Bugs fixed, each in its own commit: the BG scene read and scale test in `dBg_isCloudFlyPlayerMulti`
(0x80078670), the first vtable of `CreateBgTex`'s node (0x80077B40), the angle signedness and
`fdivs` rounding in `calcAutoScroll` (0x80079E80), and six `line_mng.rs` functions that a script
pass had made write one pointer's vector through the other (`eacb451c`).

## Left

- No object field is left as an unexplained raw offset in the stage files. The 278
  function-and-pointer pairs that still use `read_*`/`write_*` on an address are listed with their
  reason in [`stage-raw.md`](stage-raw.md).
- 145 `fn_<address>` functions have no rename row: nothing but offsets to name them by.
- Local names and `unk_` fields: `bg.rs`, `ice.rs`, `far_bg.rs` and `nice_boat.rs` have the most.

## Treat with care

- Some docs in `bc.rs` call a `dBc_c` a "scroll layer" (`fn_80075070`, `fn_800751c0`, `fn_80075230`).
- The class of a pointer in the scripted passes comes from reading the function, not from the
  binary. The least certain: `dEn_c` on receivers in `src/game/stage.rs`, `dCamera_c` and
  `dMdCamera_c`, `dAcPy_c` for `getConnectParent` results in `ice.rs`, and `sStageOrigin_s` for
  `0x8042A008`, which another file calls the player global.
- Rename rows with evidence starting `behaviour:` are descriptive names taken from the doc comments
  and only spot-checked. Read them before the rename pass applies them.
- `dBgParameter_c`: the kept layout names `+0x40` width and `+0x44` height. The stage code's
  earlier reading had them the other way round.
- Layouts made by the script can hold overlapping fields (one offset read at two widths).

## Open in the hand-typed files

- `bg_unit.rs`: `fn_80084690` (object expansion) is still offset arithmetic.
- The zoom tables (`getZoomTarget*`, 0x80078D00 onwards) are copied to the stack by the original, so
  an index past a table's end reads the next stack copy; the Rust reads the next ROM table. Whether
  any course data reaches that is unknown.
- `updateMultiScrollCamera` (0x8007AC40) passes `this` to the zoom helpers where the original passes
  the singleton at `r13-0x58B0`. They are the same object.
