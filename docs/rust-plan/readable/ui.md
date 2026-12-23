# Readable Rust: UI, menus, HUD, scenes and save data (`ui`)

State after the first batch. Layouts are in `layouts/ui/`, suggested names in
`docs/rust-plan/renames/ui.tsv`. Everything below is type-checked only; the
gate and the game have not been run.

## Done: `src/game_data/`

| File | Class |
|---|---|
| `game_key.rs`, `game_key_core.rs` | `dGameKey_c`, `dGameKeyCore_c` |
| `mj2d_game.rs`, `mj2d_header.rs` | `dMj2dGame_c`, `dMj2dHeader_c` (the save records) |
| `save_mng.rs`, `center_save_mng.rs` | `dSaveMng_c`, `dCenterSaveMng_c` |
| `nand_thread.rs` | `dNandThread_c` |
| `cd.rs`, `cd_file.rs` | `dCd_c`, `dCdFile_c` |
| `info.rs` | `dInfo_c` |

`start_info.rs` is one thunk and needs nothing.

## Next

1. `src/game_data/reset.rs` (`dReset::Manage_c`, 40 functions, object size 0x40).
   All 40 match symbol names. `+0x00` is the EGG heap, not an element count, so
   the `count` name and doc in Configure (`0x80107FC0`) are wrong. Two doc
   sizes are wrong: `0x80108230` is 44 bytes, `0x80108420` is 72.
2. `src/hud/`, `src/menus/`, `src/scenes/`, `src/ui/`, `src/game/boot_scene.rs`,
   `src/game/scene.rs`: roughly 2,500 functions.

## Open questions

- `dInfo_c::startGame` (`0x800BB780`): the original reads the record fields
  before it stores them; the Rust reads and stores one at a time. This only
  differs if the record overlaps `0x80315B90..0x80315B9F`, so it was left.
- `dReset` `ExecProcPre` (`0x801083D0`) calls `0x801AC6E0` directly; the
  original goes through the branch at `0x80108CF0`.
- `dInfo_c`: whether the enemy grid really has 12 columns. The ibara tables and
  several flags lie inside it.
- `dInfo_c::getWorldNo` / `getCourseNo` are matched by symbol size and by how
  the bytes are used, not by address alone.
