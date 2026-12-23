# Readable Rust: bosses

## Done

- `dEnBoss_c` (`src/bosses/boss.rs`, 16 functions): layout in `layouts/bosses/dEnBoss_c.json`
  (moved from `layouts/actor/`), vtable slots and constants named, docs rewritten.
- `dEnTorideKokoopa_c` (`src/bosses/koopaling_tower_base.rs`, 33 functions): layout in
  `layouts/bosses/dEnTorideKokoopa_c.json`, bodies typed, engine callees named.
- Candidate names for both classes: `../renames/bosses.tsv`.
- Bugs fixed (commit `fix(bosses): ...`): the parent-walk recursion in `0x8009AAA0`, `0x800B05B0`,
  `0x8009E830`, `0x8066BC70`; `setFireDead`'s death x speed; `movelimitCheck`'s comparison.

## Next

1. Bowser Jr. base (`bowser_jr_base.rs`) and Bowser Jr. (`bowser_jr_a/b/c.rs`).
2. The Koopalings (`larry_*`, `lemmy_*`, `wendy_*`, `iggy_*`, `morton_*`, `roy_*`, `ludwig_*`);
   the tower classes derive from `dEnTorideKokoopa_c`, so their layouts should too.
3. Bowser (`bowser.rs`), Kamek, the demos and the projectiles; then `src/game/bosses.rs`.

## Open

- The `+0x30` chain walk is copied into many files. Only the four listed above recursed one link
  too far; the copies that probe four links in a loop and then a fifth are correct.
- `checkDownJump` (`0x800AB590`) passes a fourth argument (`0`) that the listing does not set; the
  callee takes three.
- `getDispCenterX` (`0x800B30C0`) returns a double; the Koopaling base reads it as `f32` in two
  places. Not changed.
- `tools/disasm-ppc.js` prints `subf.` without its dot (opcode 31, XO 40), which hides a CR0 write.
  `tools/` is outside this system.
