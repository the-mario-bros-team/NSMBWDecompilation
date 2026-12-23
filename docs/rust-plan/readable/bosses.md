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

## Left (raw accesses)

Non-object memory, meant to stay raw:

- virtual slot reads through a local vtable pointer;
- `0x8042_xxxx` engine globals, module constant tables, `GuestLocal` stack buffers.

Object memory still raw, because the class of the pointer is not proven:

- locals such as `other`, `object`, `source`, `record`, `entry`, `child`, `holder`, `target`;
- the list and tree nodes of the parent walks (`node`, `current`);
- offsets past the common actor fields on looked-up actors;
- most of `src/game/bosses.rs` (helpers with no class; only bodies that read an actor position or
  state use the common actor views).

## Next

1. Name `unk_<offset>` fields from what the code does, class by class (Koopaling base first).
2. Prove the classes of the pointers listed above and give them layouts.
3. Name the functions with no table, state or vtable name.

## Open

- The `+0x30` chain walk is copied into many files. Only the four listed above recursed one link
  too far; the copies that probe four links in a loop and then a fifth are correct.
- `checkDownJump` (`0x800AB590`) passes a fourth argument (`0`) that the listing does not set; the
  callee takes three.
- `getDispCenterX` (`0x800B30C0`) returns a double; the Koopaling base reads it as `f32` in two
  places. Not changed.
- `tools/disasm-ppc.js` prints `subf.` without its dot (opcode 31, XO 40), which hides a CR0 write.
  `tools/` is outside this system.
