# Readable Rust: stage

State of the `stage` system (`src/stage/`, `src/game/stage.rs`). `dBc_c`, `dCc_c` and `dRc_c`
(`src/stage/bc.rs`, `cc.rs`) belong to the player session.

## Done

| class | file | layout |
|---|---|---|
| `dBg_ctr_c` (25 functions) | `src/stage/bg_ctr.rs` | `layouts/stage/dBg_ctr_c.json` |
| `dBgUnit_c` (start: 9 of 11 functions) | `src/stage/bg_unit.rs` | `layouts/stage/dBgUnit_c.json` |
| `dBg_c` (67 functions: fields named, bodies on the view) | `src/stage/bg.rs` | `layouts/stage/dBg_c.json` (moved from `layouts/actor/`) |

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

## Next

`bg_tex_mng.rs`, `bg_tex.rs`, `bg_actor_manager.rs`, `bg_parameter.rs`, `camera.rs`, `md_camera.rs`,
then `line_mng.rs`, `ice.rs`, `far_bg.rs`, `nice_boat.rs`, `b_gpolygon.rs`, and `src/game/stage.rs`.
