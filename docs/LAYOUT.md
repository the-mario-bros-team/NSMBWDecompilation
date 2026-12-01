# Source layout

The Rust in `src/` is organised by **what the code is**: one folder per part of
the game, one file per class. To find something, start at [`MAP.md`](../MAP.md)
(every file, its class and what it is), or go by folder:

| Folder | What is in it |
|---|---|
| `src/actors/base/` | What every object in a course shares: `fBase_c` -> `dBase_c` -> `dBaseActor_c` -> `dActor_c` -> `dActorState_c` -> `dEn_c`, and the state machinery |
| `src/player/` | Mario, Luigi and the Toads (`dAcPy_c`, `daPlBase_c`), their models and power-ups; `player/yoshi/` |
| `src/enemies/` | One file per enemy (`goomba.rs`, `koopa_troopa.rs`, `piranha_plant_pipe.rs`, ...); `enemies/common/` holds stomps, combos, carrying, freezing |
| `src/bosses/` | Bowser, Bowser Jr., the Koopalings (`<name>_tower.rs`, `<name>_castle.rs`), Kamek, their demos and projectiles |
| `src/objects/` | Course objects: `blocks/`, `coins/`, `items/`, `lifts/`, `pipes/`, and the rest |
| `src/stage/` | The course itself: collision (`bc`, `cc`, `rc`), scrolling and backgrounds (`bg*`), water, masks, switches |
| `src/world_map/` | The world map and course select |
| `src/scenes/` | Scenes: boot, title, stage, world map, results |
| `src/hud/` | The in-course display: score, timer, course clear |
| `src/menus/` | File select, pause, windows, warnings, mini-games |
| `src/game_data/` | Saves, course files, game keys, replays |
| `src/framework/` | Game-side services: drawing, resources, fonts, models |
| `src/engine/`, `src/runtime/`, `src/render/`, `src/audio/`, `src/resource/`, `src/ui/` | The engine and the Wii libraries (not reorganised yet) |

## Names

- **Files** are English when the character is certain (Kuribo = Goomba,
  Nokonoko = Koopa Troopa, Pakkun = Piranha Plant, Jugem = Lakitu, ...);
  otherwise the game's internal name in snake case (`bramball.rs`,
  `kopone.rs`). Each file's first line names the internal class(es).
- **Functions** are still `fn_<address>` for now; their doc comment says what
  they do and gives the address. Renaming them to the class's method names
  (`check_ryusa` and so on) is the next step.
- The address in a function's name and doc comment is what ties it to the
  original: the checker (`scripts/rust-gate.ps1`) finds bodies by address, so
  never drop it.

## How the move works (and what is left)

`tools/layout-map.mjs` decides each class's file (rules and the English
names are in it; it writes `docs/rust-plan/layout-map.tsv`).
`tools/reorganize.mjs` moves the functions:

- A function moves when the name table (`docs/rust-plan/phase1-name-table.tsv`)
  gives it an owner class. A REL function with no owner moves with its
  neighbours when the owned functions on both sides (by address) belong to
  the same class, since the compiler emits one source file's functions
  together.
- The constants, statics and helpers the moved functions use **stay in the old
  file** (`src/game/enemies.rs`, `src/game/bases.rs`, ...), made `pub(crate)`;
  each new file `use`s its old file with a glob, and the old file re-exports
  what moved, so every old path still works.
- `docs/rust-plan/MOVED.tsv` lists every moved function: address, name, old
  file, new file. If you had work in progress in an old file, find your
  functions there and move the edits over.

REL functions the symbols give no class (2026-12-01): `tools/rel-owners.py`
places them from the REL vtables, source-file neighbours and the constructor
or `classInit` that opens each class's file (every rule is scored against the
functions the symbols do name, and kept only at 0 wrong), into
`docs/rust-plan/phase1-rel-owners.tsv`; `tools/layout-map.mjs` and
`tools/reorganize.mjs` read that table too. A second run of the tools adds to
existing class files. The run that moved 5,499 of them:

```
python -I tools/rel-owners.py <d_profileNP.elf> <d_basesNP.elf> <d_enemiesNP.elf> <d_en_bossNP.elf>
node tools/layout-map.mjs
node tools/reorganize.mjs --from src/game/bases.rs,src/game/enemies.rs,src/game/bosses.rs,src/game/profile.rs --not-into player,actors/base
```

(the ELFs from `node tools/rel2elf.mjs`; `--from` limits the files moved out
of, `--not-into` leaves functions bound for another worker's folders where
they are, here 15 for `src/player/`). Never delete `layout-map.tsv` to rebuild
it: classes that already moved can't be worked out again from the name table.

Still to do: about 1,000 REL functions in those files have no owner (the tail
of one class's file before a class whose constructor has no name; see the
tool's header for the rules tried and why they were left out). The shared
constants move next to their only user, and the old files shrink to what is
really shared.
