# enemies-ag: state

Scope: `src/enemies/` files starting a to g (94 files, plus the shared `common_ag.rs`).

## Done

Every file with a field read or write uses typed layouts (91 files; the other
three have none), and the tree passes the type check. Every function in scope has
a doc comment. Layouts are in `layouts/enemies-ag/`; engine-call names and shared
helpers are in `src/enemies/common_ag.rs`.

Field names beyond the base layouts were proposed from what the code does; many
are still `unk_<offset>`, and the names have not been checked one by one. Views of
other objects whose class is unknown are named after the file and variable.

## Left

- Indexed member arrays still written as offset arithmetic, such as
  `this + 0x90C + index * 0xF0` (about 30 lines on `this` and `actor`), including
  one handle-array read in `cheep_cheep_school.rs`.
- Some offset arithmetic on other pointers (holders, targets, owners, vectors,
  plain `usize` casts, about 90 lines), not yet sorted into member addresses and
  non-object memory.
- Accesses at a computed offset (`this + offset`) in the `big_pile_*`,
  `bullet_bill` and `blooper_nanny` files.
- Rename rows: state functions, overridden virtuals, `classInit` functions and
  the `phase1-name-table.tsv` names are listed.

## Raw on purpose (not object memory)

- Vtable slot reads (`vtable + 0x..`, `*_vtable + 0x..`).
- Float triples passed by pointer (`position + 4`, `point + 4`, `out + 8`,
  `direction + 4` and the like).
- Data tables and local arrays indexed by number (`table`, `row`, `masks`,
  `offsets`, `step`, `limit`, `pair`, `config`, `list`, `ids`).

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
