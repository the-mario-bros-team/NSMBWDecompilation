# Readability state: objects (`src/objects/`, `src/game/bases.rs`)

Not done: about 5,400 raw offset accesses are left, in 1,200 of 2,493
functions (from about 8,300 at the start of this pass).

## Done

- Classes with their own fields on a layout in `layouts/objects/`:
  `daEnBlockMain_c`, `daObjPipeBase_c` and the five direction pipes,
  `daEnItem_c`, `daEnCoin_c`, `daEnJumpdai_c`, `dStockItem_c`,
  `daEnHatenaBalloon_c`, `daEnObjBlock_c`, `daBlockTaru_c`,
  `daDokanCannon_c`, `daRotDokanCannon_c`, `daLiftRemoconMain_c`,
  `daRemoconBalance_c`, `daIceAshibaBase_c`, `daIceAshiba_c`,
  `daLiftDownOn_c`, `daLiftDownOnNormal_c`.
- In every `da*` class file, `this` and `actor` fields that a base class
  defines go through the `dBaseActor_c`, `dActor_c` or `dEn_c` view; so do
  those of variables named `player`, `other`, `target`, `parent`, `rider`.
- The vtable word is `DBase::OFFSET_VPTR` everywhere.
- Every function has a doc comment except five. Wrong sentences found by the
  analysis pass are fixed for the coin, springboard and balance lift.
- Rename rows: `docs/rust-plan/renames/objects.tsv` has every function the
  symbol map names, plus names proven from a body.
- Bugs fixed: the player number passed to `dEnCombo_c::setScore` is signed
  (`0x80020910`); `daLiftDownOnNormal_c`'s list walk reuses one stack record
  (`0x806C9940`).

## Raw accesses left

By folder: `lifts/` 1,600, `blocks/` 1,380, the root of `objects/` 910,
`coins/` 700, `pipes/` 370, `items/` 360, `bases.rs` 105. Largest files:
`mini_game_wire_mesh_mgr_obj.rs`, `blocks/coin_block.rs`,
`coins/collection_coin.rs`, `game/bases.rs`, `items/stock_item.rs`,
`blocks/bgm_interlocking_dummy_block.rs`, `blocks/slide_block.rs`.

Some of what is left in the typed files is memory that is not the object
(records, panes, stage data, virtual tables); it has not been sorted out from
the object fields yet, so there is no list of accepted raw accesses.

## Next

1. Classes without their own layout: coin block, block, white block, pata
   block, light block, slide block, the other lifts, collection coin, the
   mini-game managers, Tarzan rope.
2. Records and children reached through other variable names in the typed
   files.
3. `items/item.rs` functions 31 to 86 (docs; the constructor's raw
   initialisers).
4. Doc errors listed by the analysis pass for `dStockItem_c`,
   `daEnHatenaBalloon_c`, `daEnObjBlock_c`, `daBlockTaru_c` and the two dokan
   cannons are not applied yet.
5. The five functions without a doc comment.

## Open questions

- `daPlBase_c` `+0x1090` behaves as the power-up mode (player session's file
  calls it `terrain_kind`).
- `0x80043EB0` compares an unextended id with a sign-extended slot; no caller
  passes a value where this differs, so it is left as is.
- `0x80022810` (the block's item dispatcher) was transcribed, not re-checked
  line by line.
- `daEnCoin_c` uses `+0x45D` as a yaw-flip flag; `dEn_c`'s layout calls it
  `in_water`.
- `daEnBlockMain_c` starts fields at `+0x524`, inside the `0x528` that
  `dEn_c`'s layout gives as its size.
