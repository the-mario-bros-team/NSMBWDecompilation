# Readable Rust: bosses

## Done

- Every class file in `src/bosses/`: accesses to the object itself (`this`, `actor`, `owner`,
  factory results) go through layout views. Layouts are in `layouts/bosses/`. Fields inherited
  from a base class use the base view's name; the class's own fields are `unk_<offset>`.
- A new field's type is the width the code already used (`lhz`/`lha` casts stay at the use site).
  The ordered list of (offset, width, read/write) per file was compared before and after: equal.
- Other actors reached from a class (players, searched actors) use the common actor views only.
- `dEnBoss_c` and `dEnTorideKokoopa_c`: fields named, constants and engine callees named.
- `../renames/bosses.tsv`: names from the name table, from state registrations
  (`sFStateID_c` name strings) and from base-class vtable slots.
- Bugs fixed (commit `fix(bosses): ...`): the parent-walk recursion in `0x8009AAA0`, `0x800B05B0`,
  `0x8009E830`, `0x8066BC70`; `setFireDead`'s death x speed; `movelimitCheck`'s comparison.

- Second round: `unk_` fields named from engine calls (sub-objects) and from what each class does with
  them. A field the listing reads with `lha` (or compares as signed) was retyped. Of the integer
  fields named this round, 92 have no load in the listing at their own displacement, so their type
  is only the width the code already used.
- `dIggyWanKusari_c` and its 0x8C-byte piece have views; the piece is not an actor.

## Third round

- Single-use virtual-table locals are now `actor_method` / `object_method` calls (both in `boss.rs`).
- Elements of arrays inside an object (`this + index * stride`) name their field offset.
- Looked-up players and actors read existing fields through the player and actor views.
- Helpers that sit in the `dEnBossKoopaJrBase_c` virtual table use that class's layout.
- `dIggyWanKusari_c` has one layout, in `layouts/stage/`.

What stays raw, and why: virtual slot reads from a kept vtable local; engine globals, module
tables and stack buffers; pointers whose class nothing here proves (chain walks through `+0x30`,
records behind a looked-up pointer or a computed element, parameters of helpers that are in no
virtual table and have no caller in the listing).

## Fourth round

- Parameters that every call site passes as its own `this`, objects checked to be players, and
  constructed actors now read existing fields through views.
- The remaining numeric offsets are on pointers whose class nothing in the repository proves:
  chain walks through `+0x30`, the source actor of a chain, searched actors read past
  `dActor_c`, records behind computed elements, SDK resource nodes, scene globals and module
  tables, and helpers reached only through state tables. Typing them needs those classes first.

## Left

About 610 of 1,966 functions still have a raw pointer access, and about 1,150 layout fields are
`unk_`. Non-object memory is meant to stay raw:

- virtual slot reads through a local vtable pointer;
- `0x8042_xxxx` engine globals, module constant tables, `GuestLocal` stack buffers.

Object memory still raw, because the class of the pointer is not proven:

- records and containers (`record`, `element`, the pool in `jr_fire.rs`, the four 0x140-byte
  records Bowser keeps);
- the list and tree nodes of the parent walks (`node`, `current`);
- offsets past the common actor fields on looked-up actors;
- most of `src/game/bosses.rs` (helpers with no class).

## Next

1. Prove the classes of the records above and give them layouts.
2. Name the remaining `unk_` fields, mostly the two Koopa ships, `daObjIggyWanwan_c` and Bowser.
3. Name the functions with no table, state or vtable name.

## Open

- No Rust in `src/` for `0x806B7250` (it advances the ring's `+0x1044` counter) or
  `0x8070B9B0` (it counts down the Iggy wanwan's `+0x794`). Neither is in the name table.

- The `+0x30` chain walk is copied into many files. Only the four listed above recursed one link
  too far; the copies that probe four links in a loop and then a fifth are correct.
- `checkDownJump` (`0x800AB590`) passes a fourth argument (`0`) that the listing does not set; the
  callee takes three.
- `getDispCenterX` (`0x800B30C0`) returns a double; the Koopaling base reads it as `f32` in two
  places. Not changed.
- `tools/disasm-ppc.js` prints `subf.` without its dot (opcode 31, XO 40), which hides a CR0 write.
  `tools/` is outside this system.

## game/enemies.rs

- Helpers whose callers all pass one actor class (from the game's `StateID` strings, the symbols
  or the calling file's class) read through that class's view. New fields are in `layouts/shared/`.
- Stays raw: helpers shared by several classes or with no typed caller, vtable reads held in a
  local, state-table descriptors, static data and module tables.
