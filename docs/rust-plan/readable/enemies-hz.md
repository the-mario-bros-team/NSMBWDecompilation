# Readable Rust: enemies H to Z (`enemies-hz`)

The files `src/enemies/[h-z]*.rs` (128 files) and `src/game/enemies.rs`.

## Done

| File | Class | Functions |
|---|---|---|
| `jellybeam.rs` | `daEnJellyFish_c`, `daEnJellyFishLight_c` | 37 |
| `kopone.rs` | `daEnKopone_c` | 38 |
| `kild.rs` | `daEnKild_c` | 24 |

Field layouts are in `layouts/enemies-hz/`, proposed names in
`docs/rust-plan/renames/enemies-hz.tsv`. The three files were checked with the type check and by
comparing each function's writes and calls with the file before the change (no difference). No gate
or lockstep run yet.

Behaviour fixes, each in its own commit with listing lines:

- `daEnKild_c`: the Slide shot stored the spawner's pointer instead of the word it points at; the
  cannon shot moved both shot variants behind the actor (the listing moves only one); the falling
  cannon's tile column used a 32-bit mask (listing: `0xFFF0`); the manager pointer was read once
  instead of before each tile call.
- `daEnKopone_c`: `fn_80ab1d60` returned nothing although its callers test the result.

## To do

- **Regenerate the native adapters** (`tools/gen-native-adapters.mjs`): `fn_80ab1d60` now returns
  `u32`, so the hook for `0x80AB1D60` must become a word hook. Until then the callers still see 0.
  The function is in the gated list.
- Next classes, by raw offset accesses left: `wiggler`, `snake_block`, `koopa_troopa`, `pokey`,
  `wiggler_big`, `keronpa`, `lakitu_body`, `monty_mole_manhole`, `podoboo`, `land_barrel`.

## Notes for the next batch

- `src/game/enemies.rs` has helpers for this system: `ro_f32`, `ro_u32`, `change_actor_state`,
  `actor_state_is`, `play_body_clip`.
- State tables in the REL data hold one triple of records per state, in the order finalize,
  execute, initialize; the `daEnX_c::StateID_Y` strings give the state names.
- Open: `daEnKild_c`'s `initializeState_Wait` (`0x80AAD730`) is not in `kild.rs`.
- Open: `w149_aim` in `src/game/enemies.rs` and `fn_80ab1d60` in `kopone.rs` translate the same
  steps.
