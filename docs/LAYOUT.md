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
places them into `docs/rust-plan/phase1-rel-owners.tsv`, which
`tools/layout-map.mjs` and `tools/reorganize.mjs` read too. It works out each
source file from the binaries. Each profile in `d_profileNP`'s profile list
points to its `classInit`, which opens its class's file. Each `__sinit` in
a REL's `.ctors` comes after its file's code: it loads the names of the states
it builds (`daEnBuku_c::StateID_Swim`) and their state functions. Then come
the file's `sFStateID_c<T>` template functions.

The rules, scored against the functions the symbols do name (each function
left out of its own evidence):

| Rule | Right, wrong | Places |
|---|---|---|
| State functions of the class the `__sinit` names | 1,829, 0 | 22 |
| The `__sinit` itself and the template code after it | - | 142 + 1,360 |
| The class's own vtable slots in its file | 109, 0 | 1,012 |
| Anything before the `__sinit` in a file where every owner is one class and an owned function follows | 1,832, 0 | 2,855 |
| `classInit` (named) | - | 402 |
| Vtable slots | 71, 0 | 15 |
| `between` neighbours (never across a `classInit`) | 1,573, 0 | 1,071 |
| `tail` up to the next file-opening `classInit` or named constructor | 305, 1 | 445 |

That makes 7,324 of 7,649. Until 2026-12-01 `tail` crossed `classInit`s the
symbols don't name, so 191 functions went into the class before an unnamed
file (for example 41 of `WORLD_CAMERA`'s into `dWorldSelectGuide_c`). No class
the symbols name has code on both sides of a `classInit` (738 of 738).
`docs/rust-plan/phase1-rel-profiles.tsv` lists every profile, its `classInit`
and the class it builds. The run that moved 5,499 of them:

```
python -I tools/rel-owners.py <d_profileNP.elf> <d_basesNP.elf> <d_enemiesNP.elf> <d_en_bossNP.elf>
node tools/layout-map.mjs
node tools/reorganize.mjs --from src/game/bases.rs,src/game/enemies.rs,src/game/bosses.rs,src/game/profile.rs --not-into player,actors/base
```

(the ELFs from `node tools/rel2elf.mjs`; `--from` limits the files moved out
of, `--not-into` leaves functions bound for another worker's folders where
they are, here 15 for `src/player/`). Never delete `layout-map.tsv` to rebuild
it: classes that already moved can't be worked out again from the name table.

With the new table (not run yet), in this order:

```
python -I tools/rel-owners.py <d_profileNP.elf> <d_basesNP.elf> <d_enemiesNP.elf> <d_en_bossNP.elf> work/main.elf
node tools/reorganize.mjs --between-classes --not-into player,actors/base
node tools/reorganize.mjs --from src/game/bases.rs,src/game/enemies.rs,src/game/bosses.rs,src/game/profile.rs --not-into player,actors/base
```

`--between-classes` moves the functions an earlier run put in a class file.
- 101 whose owner changed go to the right class's file. Eight classes get a
  new file and a `layout-map.tsv` row: `daBigShell_c`, `daBlockLight_c`,
  `daChoropooShadow_c`, `daEnCannonBullet_c`, `daHandLight_c`,
  `daHouseLight_c`, `daPeachCastleBlock_c` and `daStand_c`.
- 128 that have no owner any more go back to the game file they came from
  (MOVED.tsv).

The second command then moves 840 functions out of the game files into 99
class files. Both accept `--dry`.

Still to do: 273 REL functions have no owner (`bases.rs`, `enemies.rs`,
`bosses.rs`, `profile.rs`). Every signal family has been scored against
the symbols; the remainder bear no class signal at ~100% precision:
- 194 functions of profiles whose class nothing names (`WORLD_CAMERA` 41,
  `TARZAN_TSUTA` 20, `OBJ_SPIN_PARENT` 11, `CAMERA`, `MD_CAMERA`,
  `WM_BOSS_*`, `TAG_*`, `EN_BIGPILE_*` among 49 profiles): their pieces
  carry no named evidence (whole-body __sinit scans recover no names,
  lane L), signature matches are sibling collisions - aliases share the
  exact vtable object, these do not (lanes D/I/S/X) - or the class is in
  no owner vocabulary at all (lane S), and every residual feature family
  fires 0 on them or is rejected (lane AE). The MD_CAMERA pair
  `0x807a80c0`/`0x807a80d0` sits physically in the `dCsSeqMng_c` piece;
  bodies in `src/game/bases.rs` (160), `src/game/enemies.rs` (32) and
  `src/world_map/cs_seq_mng.rs` (2);
- 50 Wendy functions in the TU3-TU5 segments of the `daEnBossWendy_c`
  piece (`0x80c508a0`..`0x80c56ec0`: TU3 13, TU4 20, TU5 17): the segments
  form internal vtable groups (world-map demo/camera classes) whose
  vtables no named profile holds, TU4/TU5 have no strings and TU3's only
  string has no known voter, and alloc/caller construction keys either
  never fire or are impure (lanes J/N/S); bodies in `src/game/bosses.rs`;
- 24 head-of-module glue functions (6 profile, 5 bases, 7 enemies,
  6 boss): word-identical CRT/state-registry templates at the head of
  each REL, before the first classInit and __sinit, shared by every
  module so no class signal can name them - deliberately ownerless, as
  are their main-module equivalents (lanes G/Z); bodies in `profile.rs`,
  `bases.rs`, `enemies.rs` and `bosses.rs` by module;
- 5 functions in mixed-evidence bases pieces: the Lift pair
  `0x806cd6e0`/`0x806cd720`, where both classInits store the same shared
  vtable head so membership cannot separate `daLiftObjbgHMove_c` from
  `daLiftObjbgHMoveBig_c` and the __sinit never references that head
  (lanes Y/T), and the WmMap trio `0x80772280`/`0x80772300`/`0x80772370`,
  in no extracted vtable, PMF or StateID signal at all (lanes P/Y);
  bodies in `src/game/bases.rs`.

The shared constants move next to their only user, and the old files shrink to
what is really shared.
