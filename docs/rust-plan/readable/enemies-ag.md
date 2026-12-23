# enemies-ag: state

Scope: `src/enemies/` files starting a to g (94 files, plus the shared `common_ag.rs`).

## Done

26 files (737 of the 1518 functions) are on typed layouts, each passing the type check:

- `amp`, `cheep_cheep`, `cooligan`, `fire_snake`
- `dokan_pakkun_{down,left,right,up}`, `dokan_f_pakkun_{down,left,right,up}`
- `clampy`, `bramball`, `chain_chomp`, `buku`, `crasher`, `bob_omb`
- `bullet_bill`, `glpole`, `blooper`, `boo`, `banzai_bill`, `bill_blaster`, `cloud`,
  `cheep_cheep_jumping`

Every function in scope already had a doc comment. Layouts are in `layouts/enemies-ag/`;
engine-call names and shared helpers are in `src/enemies/common_ag.rs`.

Field names beyond the base layouts were proposed from what the code does; many
fields are still `unk_<offset>`, and the names have not been checked one by one.

The rename table has 436 rows. The state functions (from the registered
`StateID_` strings) and the overridden virtuals (from vtable slots) are proven;
`classInit` functions and other provable names are not listed yet.

## Raw accesses left in converted files

Not yet sorted into object and non-object memory (count per file): `fire_snake` 56,
`cooligan` 31, `cheep_cheep` 28, `blooper` 17, `cloud` 16, `bullet_bill` 14,
`glpole` 10, `chain_chomp` 8, `bramball` 7, `bob_omb` 6, `amp` 5, `banzai_bill` 3,
`cheep_cheep_jumping` 2, `buku` 1. In the first four files most are on other
objects (segments, the player, other actors).

## Next

The other 68 files. Largest by raw accesses: `blooper_nanny`, `gura_yuka`, `chikuwa`,
`big_kanon`, `big_togetekkyu`, `barrel`, `buzzy_beetle`, `boomerang`.

## Open questions

- `0x80A591E0` (Fire Snake) has no Rust body: it calls
  `dActor_c::deleteActor(this, 1)` when the timer at `+0x500` is 0.
- `dEn_c.json` gives the size as `0x528`, but `daEnBirikyu_c` and
  `daEnFireSnake_c` construct a `dHeapAllocator_c` at `+0x524`. The base size
  looks 4 bytes too large (player/actor session's layout).
- `src/enemies/amp.rs` also holds a second, `0x630`-byte actor's helpers.
- `cloud.rs` is headed `daEnCloud_c` but also constructs a `daEnCliffChikuwa_c`.
