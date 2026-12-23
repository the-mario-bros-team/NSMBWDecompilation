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

- Field access goes through layout views in the small files: `src/actors/base/`
  and every file of `src/player/` except `player.rs` and `player_base.rs`
  (about 530 functions). Fields named `unk_<offset>` still need names.
- `mario_model.rs` and `toad_model.rs`: docs corrected (`dMarioMdl_c`,
  `dKinopioMdl_c`), head, character and name fields named.
- `player_base.rs` (`daPlBase_c`): own and other objects go through views,
  and every function has a one-sentence summary. `+0xDE8` is now `model_mng`
  (the player's `dPyMdlMng_c`; its `+4` is the `dPyMdlBase_c` model). The wall
  and floor pointers in `dBc_c` (`+0x58..+0x68`) are read as `dBg_ctr_c`, whose
  `angle_ptr`, `shape`, `flags` and `owner` offsets match the use.
- `player.rs` (`dAcPy_c`, 462 functions): own and other objects go through
  views, docs call it the player (not a world-map actor), header added.
  `+0x2A64` is now `model`. Reads of the stage singleton that had been typed as
  `daPlBase_c` now use `dScStage_c`.
- `PlUnk*` and `PlMember80329958` are views for objects whose class is not
  known; the name carries the global or vtable they were found through.

## Still raw

Not object fields, meant to stay raw:

- vtable slots, static tables and records (`W223*`, `REC_*`, `W88_*`, `acpy_*`
  blocks, the `ac_py_key.rs` key records and frames, stage record tables), and
  plain structs passed by pointer (points, rectangles, vectors).
- In `player_base.rs` also the speed and jump tables returned by virtual
  slots (`0x80057650`, `+0x3C0`, `+0x3C4`), the stage records from
  `0x8008E3D0`, and the `superID` chain (`fn_8005b230`, an object field that
  still needs a view).

Object fields that still need a view:

- `player.rs`: `wm_map_child_chain` (`current + 0x30`), `wm_water_effect`
  (`model_mng + 4`, is `DPyMdlMng::model`), `wm_clamp_slide_speed`,
  `wm_spin_release`, the `wm_landing_gate_*` input objects, `fn_80136000`
  (`inner`), `fn_80136650` (computed offset), `fn_8012e1f0` / `fn_8013e850`
  (`candidate`), `fn_8012f0f0` (`holder`), `fn_8013f1c0`, the effect and
  collision records (`record`, `entry`, `slot`), and two arrays inside
  `dAcPy_c` indexed by number (`+0x2798` in `fn_8013b610`, `+0x27E8`/`+0x27F0`
  in `fn_801472f0`).
- Other systems' objects: the `dBg_c` scene and world (`actor.rs`,
  `actor_create_manager.rs`, `actor_manager.rs`, `enemy_base.rs`, `py_mng.rs`),
  camera, the UI, input, notice and page singletons (`py_mng.rs`,
  `py_demo_mng.rs`).
- The `superID` link (`+0x30`) of state IDs (`actor_state.rs`,
  `actor_multi_state.rs`, `enemy_base.rs`).
- Yoshi's objects behind `+0x14D8` (`yoshi.rs`), the collision results from
  `0x800D9900` (`ice_ball.rs`, `fire_ball_player.rs`), the group-ID records
  (`actor_group_id_manager.rs`), the pane owner records (`n2_d_player.rs`).

## Next

- `src/game/player.rs` (417 functions, about 370 raw accesses): a sound-library
  sequence player, `daPlBase_c` queries and the character-select objects, so
  each pointer needs its class traced first. 135 of its functions have no
  symbol and no row in the rename table.
- The views listed above.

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
