# enemies-ag: state

Scope: `src/enemies/` files starting a to g (94 files, plus the shared `common_ag.rs`).

## Done

74 files (1432 of the 1513 functions) use typed layouts, and the tree passes the
type check. Every function in scope has a doc comment. Layouts are in
`layouts/enemies-ag/`; engine-call names and shared helpers are in
`src/enemies/common_ag.rs`.

Field names beyond the base layouts were proposed from what the code does; many
fields are still `unk_<offset>`, and the names have not been checked one by one.
Class sizes in the layouts fit the proven ones in `phase1-class-bases.tsv`.

The rename table has state functions (registered `StateID_` strings), overridden
virtuals (vtable slots) and `classInit` functions (symbols). Other provable names
are not listed yet.

## Left

- 20 small files, 81 functions, not yet converted: `bullet_bill_spawner`,
  `cheep_cheep_flying_spawner`, `fixation_icicle`, `eat_jugem`, `big_pile_left`,
  `cloud_light`, `bubble_ctrl`, `castle_door`, `cannon_bullet`, `door_obj`,
  `brick_block`, `big_pile_right`, `big_pile_under`, `big_pile_upper`,
  `fire_bros`, `autoscr`, `blur`, `boyon`, `env`, `ghost_jugem`.
- Raw `variable + offset` accesses in converted files: 733 by a coarse count,
  which includes vtable slots, tables and other non-object memory. Not yet sorted
  into object and non-object memory. Most: `crowber`, `climbing_koopa_ud`,
  `gura_rock`, `bullet`, `climbing_koopa_lr`, `blooper_baby`, `bob_omb`,
  `chain_chomp_stake`, `blooper`, `fire_piranha_plant_pipe`, `chain_chomp`,
  `goomba_middle`.

## Open questions

- `0x80A591E0` (Fire Snake) has no Rust body: it calls
  `dActor_c::deleteActor(this, 1)` when the timer at `+0x500` is 0.
- `dEn_c.json` gives the size as `0x528`, but `daEnBirikyu_c` and
  `daEnFireSnake_c` construct a `dHeapAllocator_c` at `+0x524`. The base size
  looks 4 bytes too large (player/actor session's layout).
- Several layouts name `dEn_c` or `dActor_c` as base where the proven immediate
  base is a class between them with no layout yet.
- `src/enemies/amp.rs` also holds a second, `0x630`-byte actor's helpers.
- `cloud.rs` is headed `daEnCloud_c` but also constructs a `daEnCliffChikuwa_c`.
- Some doc comments name the wrong class or state (`amp_line.rs`,
  `bill_blaster_head.rs`, `boomerangbros.rs`, `ceiling_spiny.rs`).
