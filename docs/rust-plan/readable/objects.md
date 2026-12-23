# Readability state: objects (`src/objects/`, `src/game/bases.rs`)

Not done: 2,666 raw offset accesses are left, in 727 of 2,493 functions (8,343
accesses at the start of the work).

## Done

- Every class file with its own class header has a layout for the fields its
  functions reach through `this`/`actor`, in `layouts/objects/` (or the class's
  existing file in `layouts/actor/`). Fields without a proven use are
  `unk_<offset>`; a field noted "Inherited field, not yet in the base layout"
  belongs to a base class.
- Base-class fields go through the `fBase_c`, `dBaseActor_c`, `dActor_c` and
  `dEn_c` views; the vtable word is `DBase::OFFSET_VPTR`.
- Every function has a doc comment. The wrong sentences listed for the stock
  item, balloon, object block, barrel and dokan-cannon classes are fixed.
- Rename rows: `docs/rust-plan/renames/objects.tsv` has every function the
  symbol map names, plus names proven from a body.
- Bugs fixed: the player number passed to `dEnCombo_c::setScore` is signed
  (`0x80020910`); `daLiftDownOnNormal_c`'s list walk reuses one stack record
  (`0x806C9940`).

## Raw accesses left

By folder: `lifts/` 690, the root of `objects/` 545, `blocks/` 500, `coins/`
460, `items/` 270, `pipes/` 135, `bases.rs` 70. They go through variables other
than the class object: `actor` where it is a different object, `base`,
`record`, `node`, `manager`, `source`, `owner`, `camera`, `player`, `vtable`.

The accepted list (raw accesses to memory that is not an object) is not made
yet. Only the `vtable` reads (about 140) are certainly in it: they read slots of
virtual tables.

## Next

1. Classify the remaining variables per function: an object of a known class
   (use its view), a record or manager that needs its own layout, or memory that
   is not an object (the accepted list).
2. Wrong doc sentences in `lifts/` and `blocks/`: an analysis pass reported
   about 160; none are applied or checked.
3. `lifts/line_train.rs`: its cart elements (0x180 bytes) need their own
   layout.

## How the last pass decided what `this` is

A script rewrote accesses only through variables that are a parameter, an alias
of one or a fresh allocation, named `this`/`actor` or listed by the analysis
pass, and only when every offset fits the class. Each access keeps its width and
signedness casts, so a wrong choice mislabels a field without changing what runs.
The `coins/`, `pipes/`, root and `items/` files had no analysis pass, so their
choices are the least checked.

## Open questions

- `daPlBase_c` `+0x1090` is named `powerup` by the player session.
- `0x80043EB0` compares an unextended id with a sign-extended slot; no caller
  passes a value where this differs, so it is left as is.
- `0x80022810` (the block's item dispatcher) was transcribed, not re-checked
  line by line.
- `daEnCoin_c` uses `+0x45D` as a yaw-flip flag; `dEn_c`'s layout calls it
  `in_water`.
- `daEnBlockMain_c` starts fields at `+0x524`, inside the `0x528` that
  `dEn_c`'s layout gives as its size.
- Some classes have no row in `phase1-class-bases.tsv`, or a base with no
  layout (`daObjMoveOnBase_c`, `daObjSpinChildBase_c`, `daFlyDokan_c`), so their
  layout names the nearest ancestor that has one.
