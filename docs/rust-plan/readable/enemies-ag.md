# enemies-ag: state

Scope: `src/enemies/` files starting a to g (94 files).

## Done

| File | Class | Layout in `layouts/enemies-ag/` |
|---|---|---|
| `amp.rs` | `daEnBirikyu_c` | `daEnBirikyu_c.json` |
| `cheep_cheep.rs` | `daEnPuku_c` | `daEnPuku_c.json` |
| `cooligan.rs` | `daEnSlipPenguin2_c` | `daEnSlipPenguin2_c.json`, `slipPenguinIce_c.json` |
| `fire_snake.rs` | `daEnFireSnake_c` | `daEnFireSnake_c.json` |

"Done" means typed field accessors, named engine calls and data constants, and a
module header. Per-function docs still cite raw offsets as evidence.

Shared helpers and engine-function constants for this system are in
`src/enemies/common_ag.rs`.

## Next

By raw offset accesses: `clampy.rs`, `bramball.rs`, `bob_omb.rs`, `crasher.rs`,
`chain_chomp.rs`, `buku.rs`, `bullet_bill.rs`, `blooper.rs`, `glpole.rs`,
`boo.rs`, `banzai_bill.rs`, `bill_blaster.rs`, `cloud.rs`, then the rest.

## Open questions

- `0x80A591E0` (Fire Snake) has no Rust body: it calls
  `dActor_c::deleteActor(this, 1)` when the timer at `+0x500` is 0. It was left
  alone because this round adds no functions.
- `dEn_c.json` gives the size as `0x528`, but `daEnBirikyu_c` and
  `daEnFireSnake_c` construct a `dHeapAllocator_c` at `+0x524`. The base size
  looks 4 bytes too large (player/actor session's layout).
- `src/enemies/amp.rs` also holds a second, `0x630`-byte actor's helpers.
