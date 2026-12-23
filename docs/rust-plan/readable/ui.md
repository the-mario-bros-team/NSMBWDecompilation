# Readable Rust: UI, menus, HUD, scenes and save data (`ui`)

State after the second batch (round 1 of all systems merged). Layouts are in
`layouts/ui/`, suggested names in `docs/rust-plan/renames/ui.tsv`. Everything
here is type-checked only; the gate and the game have not been run.

**Not done.** `src/hud/`, `src/menus/` and `src/ui/` are untouched, and
`src/scenes/` still has raw accesses.

## Done

- `src/game_data/`: every class is typed, `dReset::Manage_c` included.
- `src/scenes/`, `src/game/boot_scene.rs`, `src/game/scene.rs`: the scene
  objects' own fields, and accesses through the `dInfo_c`, `dScStage_c`,
  `dReset::Manage_c`, `dNandThread_c` and course-file singletons. Most of these
  fields are still `unk_<offset>`, and the functions keep their long docs.

## Rename table

One row for each function that `docs/rust-plan/phase1-name-table.tsv` names.
1,379 functions in these folders have no entry there; the raw symbol maps have
not been matched against them.

## Raw accesses left

Counted outside comments, excluding array elements addressed through a view.
"Global" is a fixed address (not an object). "Pointer" is through a pointer:
objects still to be typed, plus vtables, tables, stack locals and file data.

| Folder | Global | Pointer |
|---|---|---|
| `src/game_data/` | 77 | 180 |
| `src/scenes/` | 462 | 222 |
| `src/game/` (boot_scene, scene) | 11 | 20 |
| `src/hud/` | 200 | 678 |
| `src/menus/` | 470 | 3205 |
| `src/ui/` | 910 | 4978 |

## Next

1. `src/scenes/`: the objects reached through other objects (layout panes, the
   light manager, goto/area records, state managers at `+0xB0`), and vtable
   calls.
2. `src/hud/` (209 functions), `src/menus/` (828), `src/ui/` (1,267).

## Tools

In the shared scratch folder, `readable/ui/`: `typify_ui.js` (receiver fields
from a per-class spec), `typify_locals.js` (accesses through a singleton
pointer), `gen_renames.js`, and the specs under `spec/`.

## Open questions

- `dInfo_c::startGame` (`0x800BB780`) reads and stores record fields one at a
  time where the original reads them first; only differs on overlap.
- `dReset` `ExecProcPre` (`0x801083D0`) calls `0x801AC6E0` directly; the
  original goes through the branch at `0x80108CF0`.
- `dScStage_c`: the method at `0x807B7740` (stores 0 at `+0x1214`) has no Rust
  body in `sc_stage.rs`.
- `dScWorld9DeMo_c`: `+0x11C`/`+0x120` may sit inside the sub-object at `+0xD4`.
- Several float fields of the scene objects are copied as integer bit patterns.
