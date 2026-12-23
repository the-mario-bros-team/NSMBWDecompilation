# SDK subsystems (engine session)

Files: `src/subsystems/`, `main_loop.rs`, `homebutton.rs`, `nw4r.rs`, `bres.rs`,
`boot/init_tables.rs`. Layouts in `layouts/sdk/`; rename rows from the symbol
map are in `../renames/engine.tsv`.

## State: SYSTEM DONE

Views are applied to the object pointers of every file listed above. Every
function has a doc, every name-table address in the SDK range has a Rust body,
and every symbol there has a rename row.

What stays raw, on purpose:

- Non-objects: stack records, string and byte buffers, caller output pointers,
  value arrays, global tables, hardware registers and the FIFO.
- Vtable pointer loads, stores and slot reads.
- Arrays walked by a computed address (`this + 0x780 + i * 12`).

What stays unnamed: `src/subsystems/` has no symbols, so most views there are
`Obj_<address>` records with `unk_<offset>` fields. Some shared records are
grouped only by field shape (provisional).

## Trap

- A view named like a field type used elsewhere (`EGGEffect`,
  `dHeapAllocator_c`) changes that field's accessor and breaks other systems.
