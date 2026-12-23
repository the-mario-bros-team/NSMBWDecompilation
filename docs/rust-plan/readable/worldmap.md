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

1. Computed addresses through pointers other than the function's own object
   (about 350 in `src/world_map/`, 50 in `worldmap.rs`): not yet sorted into
   object arrays (which need array fields) and data tables (which stay raw).
2. About 80 `pointer + constant` accesses in `worldmap.rs` and 57 in
   `src/world_map/`, mostly templates, work buffers and vectors.
3. Fields whose width differs from the existing layout: about 30 in
   `worldmap.rs` (`+0x100..0x104`, `+0x42C`, `+0x42E`, `+0x1034`, `+0x14B8`
   and others) and some `dInfo_c` bytes. The layout owner has to settle them.
4. Unnamed functions: rows were added only where a vtable slot or the body
   proves the name. The rest stay `fn_<address>`.

Raw on purpose: global words, data tables, vtable loads, stack and caller
buffers, vectors passed by pointer, and helpers whose offset comes from the
caller.

`worldmap.rs` is this system's as of round 12, player functions included.
Views named `Obj<address>`, `<Owner>Unk<offset>`, `ActorProf<n>`, `Ret<callee>`,
`Rec<function><variable>` and `Wm*Cell` claim no class.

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
