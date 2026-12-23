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

Done: object fields go through views. Classes come from the phase-1 name table,
views are in `layouts/resource/`. A function's own object uses its class view;
another pointer in that function uses `<Class><Variable>` (for example
`Nw4rLytMaterialRecord`), and a field used directly as a base uses
`<Class><Unk..>`. These names say where the pointer was seen, not what class it
is. `ArcUnk<addr>` / `ArcUnk<Name>` stand for functions the table does not name.
`Symbol:` lines and rename rows (in `../renames/player.tsv`) added for every
function the table names.

Still raw, and meant to stay: GX FIFO writes, small-data and table constants,
stack blocks and `in_frame` scratch, out-buffers and copy destinations, vtable
reads and calls, computed array slots, and partial reads of a wider field.

About 290 functions keep `fn_<addr>`: the name table has no symbol for them,
and they are not thunks to a named function (thunks were named from the
instructions in the ELF).

Next: real class names for the placeholder views, names for `unk_` fields, and
names for the unnamed functions once their callers or vtables are identified.

## Leftover round: actors, player, game/actors, objects

Typed the own-object and other-pointer accesses in `src/actors`, `src/player`,
`src/game/player.rs`, `src/game/actors` and `src/objects`. New views are in
`layouts/actor/`; names ending in `ActUnk...` are placeholders for classes the
name table does not give.

Still raw, on purpose or not yet:

- Table constants, small-data globals and addresses built from `rel(..)`.
- Stack blocks and out-buffers (`out`, `name`, `position`, `grid`, `masks`,
  `speed_data`, `table`), which are not objects.
- Embedded sub-objects addressed with a named `OFFSET_*` constant where the
  value is a vtable read, a computed index or wider than the declared field.
- `acpy_b_r2(..)` and similar computed addresses, pointer-to-pointer reads and
  computed array slots (`this + index * N + M`).
