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

- Address arithmetic: about 460 lines still pass `object + 0x..` (the address of
  a member) to a call instead of a view's `_addr()` accessor.
- A few typeable reads and writes: `this + 0x394` and `actor + 0x60` in
  `ending_main.rs`, `base + 0x60` in `amp.rs`, the handle array at
  `actor + 0x3D0` in `cheep_cheep_school.rs`, stage and report globals in
  `crowber.rs`, `cheep_cheep_flying.rs` and `bounce_ball.rs`.
- Rename rows: state functions, overridden virtuals and `classInit` functions are
  listed; other provable names (such as `phase1-name-table.tsv`) are not.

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
