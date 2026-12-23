# Readability state: objects (`src/objects/`, `src/game/bases.rs`)

Every access to an object or a record now goes through a named view. The raw
accesses left (vtables, stack blocks, static and global data) are listed in
[`objects-raw.md`](objects-raw.md). Not finished: field names are mostly
`unk_<offset>`, and most functions have no rename row.

## Done

- Each class file has a layout for the fields its functions reach, in
  `layouts/objects/` or the class's existing file. Fields without a proven use
  are `unk_<offset>`; a field noted "Inherited field, not yet in the base
  layout" belongs to a base class.
- Other objects and records reached through a pointer use their class's view
  (`dBg_c`, `dBgParameter_c`, `daPlBase_c`, `lytPane`), a shared `Unk<address>`
  view for a pointer global, or a per-file record layout named
  `<class>_<variable>`.
- Base-class fields go through the `fBase_c`, `dBaseActor_c`, `dActor_c` and
  `dEn_c` views; the vtable word is `DBase::OFFSET_VPTR`.
- `dEn_c` ends at `0x524` (was `0x528`). The coin's `+0x45D` is `in_water`.
- Every function has a doc comment. Wrong sentences reported for `lifts/`,
  `blocks/` and six other classes are corrected.
- Rename rows: `docs/rust-plan/renames/objects.tsv` has every function the
  symbol map names, plus names proven from a body.
- Bugs fixed: the player number passed to `dEnCombo_c::setScore` is signed
  (`0x80020910`); `daLiftDownOnNormal_c`'s list walk reuses one stack record
  (`0x806C9940`).

## Left

- `Unk80429E00` holds `+0x58`/`+0x7C` of the object behind the pointer global
  `0x80429E00`, which lies past the `0x48` bytes `dBgParameter_c` covers. The
  engine layout's owner can fold the two together.
- Wrong doc sentences in `coins/`, `pipes/`, `items/` and the root of
  `objects/` have not been looked for.
- Field names, and rename rows for functions the symbol map does not name.
- Record layouts made per file may describe the same structure more than once
  (the rider list node `+4` actor, `+0xC` next appears in several lifts).

## How far the classification can be trusted

Which object a variable holds came from rules plus analysis passes that were not
re-checked row by row. Every rewrite keeps the access width and signedness
casts, so a wrong choice mislabels a field without changing what runs. The
`coins/`, `pipes/`, root and `items/` class objects had no analysis pass.

## Open questions

- `0x80043EB0` compares an unextended id with a sign-extended slot; no caller
  passes a value where this differs, so it is left as is.
- `0x80022810` (the block's item dispatcher) was transcribed, not re-checked
  line by line.
- Some classes have no row in `phase1-class-bases.tsv`, or a base with no
  layout (`daObjMoveOnBase_c`, `daObjSpinChildBase_c`, `daFlyDokan_c`), so their
  layout names the nearest ancestor that has one.
