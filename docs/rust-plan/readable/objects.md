# Readability state: objects (`src/objects/`, `src/game/bases.rs`)

## Done

- `daEnBlockMain_c` (`blocks/block_base.rs`, 34 functions): layout in
  `layouts/objects/`, named hit arrays, callees and docs.
- `daObjPipeBase_c` and the five direction pipes (`pipes/obj_pipe*.rs`,
  10 functions): layout, typed bodies, docs.
- `daEnItem_c` (`items/item.rs`): all 86 functions use layout accessors where
  offset and width match; the first 30 were checked line by line against the
  listing and their wrong doc comments fixed. Functions 31 to 86 still have
  old docs.
- Bugs fixed: the player number passed to `dEnCombo_c::setScore` is signed
  (`0x80020910`); `daLiftDownOnNormal_c`'s list walk reuses one stack record
  (`0x806C9940`).

## Next

1. `items/item.rs` functions 31 to 86 (docs, names, the constructor's raw
   initialisers).
2. Lift base classes (notes already written by the analysis pass:
   `lift_down_on*`, `lift_remocon_main`, `ice_ashiba*`, 29 functions).
3. Coins (`coins/coin.rs`, 50), block subclasses that use the
   `daEnBlockMain_c` offsets as raw numbers (`question_balloon`, `coin_block`,
   `block`, `pow_block`, ...), then lifts and items.

`src/game/bases.rs` is almost only call helpers; its few game functions are low
priority.

## Open questions

- `daPlBase_c` `+0x1090` behaves as the power-up mode (player session's file
  calls it `terrain_kind`).
- `0x80043EB0` compares an unextended id with a sign-extended slot; no caller
  passes a value where this differs, so it is left as is.
- `0x80022810` (the block's item dispatcher) was transcribed, not re-checked
  line by line in this pass.
