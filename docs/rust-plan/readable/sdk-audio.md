# SDK audio and render: readability state

Folders: `src/audio/`, `src/render/`. Layouts: `layouts/sdk/`. Unapplied rename rows:
`renames/sdk-audio.tsv` (applied ones are in `renames/applied.tsv`).

## Done

- `this` and pointer parameters whose class the symbol states, and pointers passed directly
  between such functions, read and write through layout views.
- AX voice and AXFX effect records, identified by the library function each parameter belongs to.
- All new fields are `unk_<offset>`, typed by the widths the code uses.
- Call targets and function pointers between these files' functions were checked against `src/`:
  none was found without a Rust body (several live in `src/resource/` and `src/runtime/`).

## Left (stays raw until something proves a type)

- Pointers loaded from fields or globals, array elements and list nodes held in locals.
- Vector, matrix and output-buffer parameters of helpers whose symbol names no type.
- Unaligned or mixed-width accesses at an offset that already has a field of another width.
- Hardware registers, the GX FIFO, static tables: raw; the remaining bare literal addresses
  still need named constants.
- Field names.
