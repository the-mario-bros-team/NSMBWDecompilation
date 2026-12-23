# World map: readability state

Scope: `src/world_map/` and `src/game/worldmap.rs` (the `dAcPy_c` / `daPlBase_c`
functions in `worldmap.rs` belong to the player session).

## Done

- Layouts in `layouts/worldmap/`, engine callees named in `src/world_map/engine.rs`,
  rename rows in `docs/rust-plan/renames/worldmap.tsv`.
- Map manager `daWmMap_c` (`map.rs`) and its model, route-list, CSV and point
  views.
- Every `daWm*` actor class in `src/world_map/`, including `daWmPlayer_c`
  (`player.rs`) and `daWmSubPlayer_c` (`sub_player.rs`).

"Done" here means the object's own fields go through its view. Most field names
are still `unk_<offset>`.

## Next

1. The 27 files with no view yet:
   `course_select_guide`, `course_select_manager`, `course_select_menu`,
   `multi_course_select`, `multi_course_select_contents`, `world_select`,
   `world_select_guide`, `w_camera`, `py_cam0/1/2/3/5`, `py_cam_base`,
   `camera_move`, `kameck_demo_camera`, `cs_seq_mng`, `se_manager`,
   `effect_manager`, `route_manager`, `sc_w_map`, `spline`, `connect`, `rotater`,
   `bgm_sync`, `lib_`, and `src/game/worldmap.rs` (leave its `dAcPy_c` /
   `daPlBase_c` functions to the player session).
2. Accesses through other pointers in the typed files (next section).

## Raw accesses still in the typed files

Not object fields, and meant to stay raw:

- `.rodata` / `.data` tables and floats read through `rel(..)` or a named
  address constant; global instance pointers themselves.
- `nw4r` resource-node data in `map.rs` (`NODE_*` offsets).
- Vtable slots read for virtual calls.
- Three-word vector copies to caller-provided `out` buffers.

Kept raw on purpose:

- `sub_player.rs` `fn_8077dc80`: the byte at `this + 0x124` is copied unchanged,
  and the base view types it `bool`, which would turn it into 0 or 1.
- `player.rs` `fn_8079a310` / `fn_8079a330`: their object comes from the global
  at `0x8042A1AC`, whose class is not proven.

Still to be given views: object fields reached through another pointer (child
objects, scene, HUD, model and animation members, the unnamed globals at
`0x80834470`, `0x8042A284` and `0x80429C30`, and `daWmPlayer_c` / `dInfo_c`
reads from other classes). `player.rs` and `sub_player.rs` hold about half of
these, then `map.rs`, `boss_base.rs`, `koopa_ship.rs` and `director.rs`. Each
variable's class has to be checked before it gets a view.

## Open

- No Rust body exists for these virtuals (listings show code): `daWmItem_c`
  execute `0x80767440`, draws `0x807674B0` / `0x80767520`, doDelete `0x80767590`
  (vtable `0x80815DB8`); `daWmIsland_c` destructor `0x80765E90`, create
  `0x80765F40`, execute `0x807660C0`, draw `0x807661E0`, doDelete `0x80766240`
  (vtable `0x80815BB8`). Other classes are likely to have the same gap; a sweep
  over the actor vtables would list them.
- `src/engine/dsys.rs` describes `0x800F87E0` as a sheet-state test; the symbol
  map names it `dWmEnemy_c::isDead`. One of the two is wrong.
- Vtable `0x8031BF68` looks like a `dWmEnemy_c` layer over `dWmDemoActor_c`
  (its slots hold `doWalk` and `procDemoAnger`); not proven, so no layout yet.
- The symbol name `dMj2dGame_c::getCSEnemyRevivalCnt` for `0x800CE450` does not
  fit its caller in `map.rs`, which passes a save-game object and tests a byte.
- The rewrite keeps every cast the old code had, so a layout's declared
  signedness does not change behaviour; it is taken from how the Rust already
  read the field, not re-proven from `lha`/`lwz` in the listing.
