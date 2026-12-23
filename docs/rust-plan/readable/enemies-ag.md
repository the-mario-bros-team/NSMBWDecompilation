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

No typeable object field access is known to remain.

## Raw on purpose

- A state-method object's member at `+0x18` (`chain_chomp.rs`, `bullet.rs`),
  whose class is not known.
- One table inside an unknown owner (`blooper_nanny.rs`, `+0x74C`) and one
  member of an unknown object (`bramball.rs`, `+0x61C`).
- End bounds and strides of element loops (`group + 0x334`, `left + 0x10`).
- Stack frame offsets (`frame + 0x40`) and plain arithmetic on values.
- Accesses at a computed offset (`this + offset`).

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

## Unnamed functions

627 `fn_<address>` functions have no rename row. No state table, vtable slot with
a known name, `classInit` symbol, name-table entry or identical `main` template
method names them. They are mostly file-local helpers that the game calls
directly, and per-class template or embedded-member code whose method has no
named counterpart. Their owning class is in `phase1-rel-owners.tsv`, and each
has a doc comment saying what it does.

## r to z (taken over from `enemies-hz`)

All 56 files `src/enemies/[r-z]*.rs` are on typed layouts. Rename rows for them
are in `renames/enemies-ag.tsv`; 346 of 369 `fn_<address>` functions have no
row because nothing named matches them.

Raw on purpose:

- vtable reads and writes through `DActor::OFFSET_VPTR` / `VPTR`;
- `urchin.rs` `base + N` reads of its constant float table, and other data tables;
- float and word triples through `out`, `base`, `desc` and `position` pointers;
- array elements, written as `<Layout>::OFFSET_<FIELD> + index * stride`;
- members of objects whose class is not identified (`node + 8`, `node + 0xC`,
  `zoom.rs` `player + 0x152C`, manager byte `+0x120E`).

`layouts/actor/daPlBase_c.json` and `layouts/engine/daPlBase_c.json` both
describe `daPlBase_c`; regenerate and check after editing either.
