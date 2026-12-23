# Readable Rust: stage

State of the `stage` system (`src/stage/`, `src/game/stage.rs`). `dBc_c`, `dCc_c` and `dRc_c`
(`src/stage/bc.rs`, `cc.rs`) belong to the player session.

## Done

| class | file | layout |
|---|---|---|
| `dBg_ctr_c` (25 functions) | `src/stage/bg_ctr.rs` | `layouts/stage/dBg_ctr_c.json` |
| `dBgUnit_c` (start: 9 of 11 functions) | `src/stage/bg_unit.rs` | `layouts/stage/dBgUnit_c.json` |
| `dBg_c` (67 functions: fields named, bodies on the view) | `src/stage/bg.rs` | `layouts/stage/dBg_c.json` (moved from `layouts/actor/`) |

On top of those, two script passes put the field accesses of the other stage files and
`src/game/stage.rs` on named views (`layouts/stage/`, fields `unk_<offset>` where no name is
known). Each rewritten access keeps the width and signedness the Rust already used; they were not
re-proven from the listing. Fields were also added to eight existing layouts in `layouts/actor/`
(additions only). All 1,872 functions of the stage files have a doc comment.

Names for the one later rename pass are in `docs/rust-plan/renames/stage.tsv`.

Bugs fixed, each in its own commit: the BG scene read and scale test in `dBg_isCloudFlyPlayerMulti`
(0x80078670), the first vtable of `CreateBgTex`'s node (0x80077B40), and the angle signedness and
`fdivs` rounding in `calcAutoScroll` (0x80079E80).

## Open in the finished files

- `dBg_c` bodies still use long local names and raw offsets into the player, stage and course records.
- `bg_unit.rs`: `fn_80084690` (object expansion) is still offset arithmetic.
- The zoom tables (`getZoomTarget*`, 0x80078D00 onwards) are copied to the stack by the original, so
  an index past a table's end reads the next stack copy; the Rust reads the next ROM table. Whether
  any course data reaches that is unknown.
- `updateMultiScrollCamera` (0x8007AC40) passes `this` to the zoom helpers where the original passes
  the singleton at `r13-0x58B0`. They are the same object.

## Treat with care

- The class of a pointer in the second pass comes from reading the function, not from the binary.
  The least certain: `dEn_c` on many receivers in `src/game/stage.rs`, `dCamera_c` and
  `dMdCamera_c`, `dAcPy_c` for `getConnectParent` results in `ice.rs`, and `sStageOrigin_s` for
  `0x8042A008`, which another file calls the player global.
- Rename rows with evidence starting `behaviour:` are descriptive names taken from the doc comments
  and only spot-checked. Read them before the rename pass applies them. 145 `fn_<address>`
  functions have no row: nothing but offsets to name them by.
- Layouts made by the script can hold overlapping fields (one offset read at two widths).

## Raw accesses left

- 838 `variable + constant` accesses in 276 functions, 619 of them in `src/game/stage.rs`: vtable
  slot reads, two and three float vectors, small records passed by pointer, and offsets on
  receivers whose layout belongs to another session (`dEn_c`, `dCc_c`, `dBc_c`, `dActorMultiState_c`).
- Accesses through a global pointer plus offset (`read_u32(G_STAGE_INFO) + 0x120e`,
  `0x80429DD0` + `0x9002C`) still need the view on the loaded pointer.
- Array elements indexed from an object (`this + pair * 10 + 0x901d0`) are offset arithmetic.
- Offset 0 accesses through a bare pointer were not rewritten.
- Meant to stay raw: module data and constants, the GX FIFO, byte strings and vtable slots.

## Next

1. Vectors and by-pointer records in `src/game/stage.rs`, then the global-pointer accesses.
2. Indexed arrays and offset 0 fields.
3. Better field and local names, starting with `bg.rs`, `ice.rs`, `far_bg.rs`, `nice_boat.rs`.
