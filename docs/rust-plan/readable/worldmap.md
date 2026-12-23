# World map: readability state

Scope: `src/world_map/` and `src/game/worldmap.rs` (the `dAcPy_c` / `daPlBase_c`
functions in `worldmap.rs` belong to the player session).

## Done

- Layouts in `layouts/worldmap/`, engine callees named in `src/world_map/engine.rs`,
  rename rows in `docs/rust-plan/renames/worldmap.tsv`.
- Map manager `daWmMap_c` (`map.rs`) and its model, route-list, CSV and point
  views.
- Actors: `daWm{Item,Island,Tower,Anchor,Antlion,AntlionMng,Board,Cannon,Castle,
  Cloud,Course,CsW3Palm,Dokan,Grid,DancePakkun,Director,DokanRoute,Ghost,
  Hanachan,Ibara,Jugem,Killer,KillerBullet,KinokoBase,Kinopio,KinoBalloon,
  KoopaCastle,KoopaJr,BossBase,BossKameck,Bros,Bubble,Kinoko1up,KinokoRed,
  KinokoStar}_c` and the seven Koopaling classes.

"Done" here means the receiver's own fields go through its view. Most field
names are still `unk_<offset>`.

## Next

1. Accesses through other pointers in the files above (next section).
2. The other actors: `koopa_ship`, `kuribo`, `manta`, `note`, `pakkun`,
   `pakkun_head`, `peach`, `peach_castle`, `puku`, `sand_pillar`, `sink_ship`,
   `small_cloud`, `start`, `stop`, `surrender`, `switch`, `teresa`, `test2`,
   `togezo`, `toride`, `treasure_ship`, `yogan_pillar`.
3. `player.rs` (`daWmPlayer_c`), `sub_player.rs`.
4. The `d*_c` classes (course select, world select, cameras, sequence and effect
   managers, `sc_w_map`, and the small helpers), then `worldmap.rs`.

## Raw accesses still in the typed files

Not object fields, and meant to stay raw:

- `.rodata` / `.data` tables and floats read through `rel(..)` or a named
  address constant; global instance pointers themselves.
- `nw4r` resource-node data in `map.rs` (`NODE_*` offsets).
- Vtable slots read for virtual calls.
- Three-word vector copies to caller-provided `out` buffers.

Still to be given views (object fields reached through another pointer, not the
receiver): the unnamed globals at `0x80834470` (`+0x534..0x55C`, director and
Toad), `0x8042A284` (`+0x164`, `+0x5F4`) and `0x80429C30`, spawned child
objects, animation members' inner words (`+4`, `+8`, `+0x28`), and the
`daWmPlayer_c` / `dInfo_c` reads outside `map.rs`. The largest are in
`director.rs`, `boss_base.rs`, `bubble.rs`, `kinopio.rs`, `hanachan.rs`,
`killer.rs` and `killer_bullet.rs`. Each variable's class has to be checked
before it gets a view.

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
