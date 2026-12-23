# SDK audio and render: readability state

Folders: `src/audio/`, `src/render/`. Layouts: `layouts/sdk/`. Unapplied rename rows:
`renames/sdk-audio.tsv` (applied ones are in `renames/applied.tsv`).

## Done

- `this` and pointer parameters whose class the symbol states, and pointers passed directly
  between such functions, read and write through layout views.
- AX voice and AXFX effect records, identified by the library function each parameter belongs to.
- Pointers loaded from typed fields or named globals, list walks and table elements have their own
  records, named after where the pointer comes from.
- Bare literal addresses are constants. No symbol names these globals, so most are
  `GLOBAL_<address>` with their access widths.
- All new fields are `unk_<offset>`, typed by the widths the code uses.
- Call targets and function pointers between these files' functions were checked against `src/`:
  none was found without a Rust body (several live in `src/resource/` and `src/runtime/`).

## Stays raw or unnamed

- Vector, matrix, output-buffer and descriptor parameters of helpers whose symbol names no type.
- Pointers chosen by a branch, returned by a call, or computed from a global table with a runtime
  offset: the code does not say which record they are.
- Accesses whose width differs from the field already at that offset (packed or reused words).
- Hardware registers, the GX FIFO and static tables: raw by design.
- Field, record and global names: unproven, so `unk_<offset>`, origin-based and address-based.

## Structure pass (gx_band.rs, ax.rs, seq.rs)

The "variable + offset" accesses in these three files are typed per structure. Field names come
from function names and what the code does; they are inferred, and fields without that evidence
stay `unk_<offset>`. Left raw in these files (93 accesses): indexed aliases into per-channel
arrays and matrices, cursors that do not start at a structure, stack blocks, variables that hold
vtables of several kinds, two offsets whose width clashes with an existing field, and a few
pointers nothing identifies.

