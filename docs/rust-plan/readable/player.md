# Readable Rust: player and actor base chain

State of the `player` system (`src/player/`, `src/actors/`, `src/game/player.rs`,
`layouts/actor/`), for whoever picks it up next.

## Done

- Every function in the system has a `Symbol:` line where the name table has one;
  proposed renames are in `../renames/player.tsv`.
- Module headers and one-sentence summaries: `d_base.rs`, `base_actor.rs`,
  `actor.rs`, `stage_actor.rs`, `state.rs`, `actor_state.rs`,
  `actor_multi_state.rs`.
- `actor.rs` reads its own fields through the `dActor_c` / `dBaseActor_c` layouts.
- Layout field `daPlBase_c +0x1090` renamed `terrain_kind` -> `powerup`
  (`isMameAction`, `0x80056BD0`, tests it for 3 = mini).
- Bugs fixed (one commit each, listing lines in the message): `outOfZone`,
  `setLandJumpEffect`, `screenCullCheck`, `preExecute`, `sPhase_c::callMethod`,
  the Yoshi egg's read of the attacker's power-up.

## Next

- `actor_create_manager.rs`, `enemy_base.rs`, `jump_daisy.rs`, the multi-manager
  files in `src/actors/`.
- `src/player/`, then `src/game/player.rs`: summaries and module headers, raw
  accesses past `0x394`, `unk_*` fields.
- `mario_model.rs` and `toad_model.rs` have wrong docs: `0x800CAA10` is
  `dMarioMdl_c::setHeadID`, `0x800BD1E0` is `dKinopioMdl_c::getBodyTexAnm`
  (body type at `+0x770`), and both classes derive from `dPlayerMdl_c`
  (`0x800D2DD0`).

## Open questions

- **Another system's file:** `src/subsystems/r80040_80080.rs` (`fn_8006c1c0`)
  has the same wrong-byte read as the egg: `read_u8(actor + 0x1090) == 0`,
  where the listing is `0x8006C354 lwz` / `0x8006C358 extsb.` (low byte).
- Field renames that other systems' files already use, so not made:
  `dActor_c +0x349` is the area number (`dCdFile_c::getAreaNo` fills it,
  `getAreaDataP` consumes it); `+0x128` is the player shown the carry bubble;
  `+0x34A` selects the sides `HasamareBgCheck` tests.
- `owner_player() as u8` is widened without sign where the original uses `extsb`
  (many places). Player numbers are 0..3 and -1, so only -1 could differ; not
  audited site by site.
- `dActor_c::preDraw` builds its kind mask with a shift that returns 0 from 32 up;
  PowerPC `slw` wraps again from 64. No actor kind is known to reach that.
- The symbol names come from the community-named table
  `../phase1-name-table.tsv`; the licence of its source map was not checked in
  this pass.
