# Readable Rust: player and actor base chain

State of the `player` system (`src/player/`, `src/actors/`, `src/game/player.rs`,
`layouts/actor/`), for whoever picks it up next.

## Done

- Every function in the system has a `Symbol:` line where the name table has one;
  proposed renames are in `../renames/player.tsv`.
- Module headers and a one-sentence summary on every documented function.
- Layout field `daPlBase_c +0x1090` renamed `terrain_kind` -> `powerup`
  (`isMameAction`, `0x80056BD0`, tests it for 3 = mini).
- Bugs fixed (one commit each, listing lines in the message): `outOfZone`,
  `setLandJumpEffect`, `screenCullCheck`, `preExecute`, `sPhase_c::callMethod`,
  the Yoshi egg's read of the attacker's power-up, and two Yoshi reads of the
  facing byte that had used the decompiler's word index (`+0xD2`) as a byte
  offset (`0x8014EA30`, `initializeState_EatMouth`).
- Object fields go through layout views in the whole system. `+0x2A64` of
  `dAcPy_c` is `model`; `+0xDE8` of `daPlBase_c` is `model_mng` (the player's
  `dPyMdlMng_c`; its `+4` is the `dPyMdlBase_c` model). Fields named
  `unk_<offset>` still need names.
- `PlUnk*` and `PlMember80329958` are views for objects whose class is not
  known; the name carries the global, function or vtable they were found
  through. Earlier reads of non-player objects through `daPlBase_c`,
  `dAcPy_c` and `dBase_c` now use the right class or such a view.

## Still raw, and why

About 1,100 `read_*` / `write_*` calls remain. None is a field of an object of a
known class that could not be named; they are:

- vtable slots and calls through them, state-manager and state-ID plumbing;
- static data: constants reached through `rel()` (`n2_d_player.rs`,
  `yoshi_egg.rs`), tables and records at fixed addresses (`W223*`, `REC_*`,
  `W88_*`, `acpy_*`, `WM_VECTOR_TABLE`, stage and effect tables), the key records
  and frames of `ac_py_key.rs`, and the speed and jump tables that
  `0x80057650` and the virtual slots `+0x3C0` / `+0x3C4` return;
- plain values passed by pointer: points, vectors and rectangles with no view,
  out-parameters, name strings, descriptors and pointers-to-member;
- arrays indexed by number inside an object, written as
  `base + index * stride + View::OFFSET_x`;
- singletons reached through two loads or a relocated address, and offsets the
  original computes at run time.

## Next

- Names for the `unk_<offset>` fields and classes for the `PlUnk*` views.
- `src/game/player.rs` has 135 functions with no symbol, so no rename row; a
  name for them needs their callers traced.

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

## `src/resource/archive.rs` (added to this system)

Done: each function's own object goes through a view (about 500 functions);
classes come from the phase-1 name table, views in `layouts/resource/`. An
`ArcUnk<addr>` view covers a run of neighbouring unnamed functions and
`ArcUnk<Name>` a single one with no address; neither asserts that they share a
class. `Symbol:` lines and rename rows (in `../renames/player.tsv`) added for
every function the table names.

Left: about 4500 `read_*` / `write_*` calls. Most are other pointers than the
function's own object (`record`, `node`, `source`, `entry`, `base`, ...), which
need their classes worked out per function; the rest are GX FIFO writes,
small-data constants, out-buffers, vtables and computed array slots.
