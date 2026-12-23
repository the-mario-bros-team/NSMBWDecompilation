# World map: readability state

Scope: `src/world_map/` and `src/game/worldmap.rs` (the `dAcPy_c` / `daPlBase_c`
functions in `worldmap.rs` belong to the player session).

## Done

- Every file in `src/world_map/` that reaches fields of its own object by offset
  has a view in `layouts/worldmap/`: the map manager, all actors, both player
  classes, the course and world select screens, the cameras, the cutscene,
  sound, effect and route helpers and the map scene. (`bgm_sync`, `lib_`,
  `py_cam0` and `py_cam3` have no offsets.)
- Engine callees are named in `src/world_map/engine.rs`; rename rows are in
  `docs/rust-plan/renames/worldmap.tsv`.

"Done" here means the object's own fields go through its view. Most field names
are still `unk_<offset>`.

## Next

1. `src/world_map/`: about 2,300 accesses still go through a non-global
   pointer. Largest: `player.rs`, `sub_player.rs`, `multi_course_select.rs`,
   `se_manager.rs`, `world_select.rs`, `map.rs`. They are function parameters,
   results of guest calls, vtables, stack buffers and unbound inline reads.
2. `src/game/worldmap.rs`: about 900 accesses through the function's own
   object are left, about 760 of them in `dAcPy_c` / `daPlBase_c` functions
   (player session). Most of the rest are unnamed functions whose class still
   has to be proven from callers. Reads through other pointers there are not
   started.

Pointers typed without a proven class use neutral names: `SceneA18C` (the
object at `0x8042A18C`) and `<Owner>Unk<offset>` for an object held in a member.

Also raw on purpose in `worldmap.rs`: eight `daYoshi_c` accesses whose width or
type differs from the field in that class's layout (`+0x100..0x104` read as
`i16`, `+0xEBD`, `+0x1034`, `+0x1134`).

## Raw accesses still in `src/world_map/`

About 2,700. Not object fields, and meant to stay raw:

- `.rodata` / `.data` tables and floats read through `rel(..)` or a named
  address constant; global instance pointers themselves.
- `nw4r` resource-node data in `map.rs` (`NODE_*` offsets).
- Vtable slots read for virtual calls.
- Vector copies through caller-provided `out` / `source` pointers.

Kept raw on purpose:

- `sub_player.rs` `fn_8077dc80`: the byte at `this + 0x124` is copied unchanged,
  and the base view types it `bool`, which would turn it into 0 or 1.
- `player.rs` `fn_8079a310` / `fn_8079a330`: their object comes from the global
  at `0x8042A1AC`, whose class is not proven here.
- The two `multi_course_select*` files write a byte at `+0x7C`, inside the
  layout member's `u8` array.

Still to be given views: object fields reached through another pointer (child
objects, screen elements, scene, HUD, model and animation members, the unnamed
globals at `0x80834470`, `0x8042A284` and `0x80429C30`, and `daWmPlayer_c` /
`dInfo_c` reads from other classes), and indexed array fields. Most are in
`player.rs`, `sub_player.rs`, `multi_course_select.rs`, `se_manager.rs`,
`map.rs` and `world_select.rs`. Each variable's class has to be checked before
it gets a view.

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
