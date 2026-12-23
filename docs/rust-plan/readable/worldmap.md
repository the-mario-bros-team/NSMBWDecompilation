# World map: readability state

Scope: `src/world_map/` and `src/game/worldmap.rs` (the `dAcPy_c` / `daPlBase_c`
functions in `worldmap.rs` belong to the player session).

## Done

- Layouts in `layouts/worldmap/`, engine callees named in `src/world_map/engine.rs`.
- The two shared bases have layouts: `dWmActor_c` and `dWmDemoActor_c` (their
  constructors are in `src/engine/dsys.rs`, which the engine session owns).
- Typed: `daWmItem_c`, `daWmIsland_c`, `daWmTower_c`, `daWmAnchor_c`,
  `daWmAntlion_c`, `daWmAntlionMng_c`, `daWmBoard_c`, `daWmCannon_c`,
  `daWmCastle_c`, `daWmCloud_c`, `daWmCourse_c`, `daWmCsW3Palm_c`,
  `daWmDokan_c`, `daWmGrid_c`. Most fields are still `unk_<offset>`.

## Next

1. `daWmMap_c` (`map.rs`): the layout is drafted from the listing notes; its
   size is `0x6C510`, not the `0x5C7F4` the old comments say.
2. The remaining `dWmDemoActor_c` actors, then `daWmPlayer_c` /
   `daWmSubPlayer_c`, the `d*_c` course-select classes and `worldmap.rs`.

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
