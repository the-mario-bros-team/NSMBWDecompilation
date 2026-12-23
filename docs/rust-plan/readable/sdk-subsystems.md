# SDK subsystems (engine session)

Files: `src/subsystems/`, `main_loop.rs`, `homebutton.rs`, `nw4r.rs`, `bres.rs`,
`boot/init_tables.rs`. Layouts in `layouts/sdk/`; rename rows from the symbol
map are in `../renames/engine.tsv`.

## State

- Views applied to the pointers of `r80080_800c0`, `r800c0_80100`,
  `r80100_80140`, `r80140_80180`, `r80200_80260`, `r80260_802ed`, and to the
  named classes of `bres.rs` and `homebutton.rs`.
- Every function in these files has a doc; every name-table address in the SDK
  range has a Rust body.
- About 3,800 raw accesses left: `r80005_80014`, `r80014_80040`,
  `r80040_80080`, `r80180_801c0`, `r801c0_80200`, `bres.rs`, `main_loop.rs`,
  `init_tables.rs`, and leftovers in the finished files.
- `src/subsystems/` functions have no symbol, so most views are
  `Obj_<address>` records, and some shared ones are grouped by field shape
  only (provisional).

## Trap

- A view named like a field type used elsewhere (`EGGEffect`,
  `dHeapAllocator_c`) changes that field's accessor and breaks other systems.
