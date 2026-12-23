# SDK audio and render: readability state

Folders: `src/audio/`, `src/render/`. Layouts: `layouts/sdk/`. Rename rows: `renames/audio.tsv`,
`renames/render.tsv`.

## Done

- First round: `this` and pointer parameters whose class the symbol states (member functions and
  typed parameters in `phase1-name-table.tsv`) read and write through layout views. New fields are
  `unk_<offset>`, typed by the widths the code uses; no field names are claimed.
- Rename rows generated from the symbols for every named function in both folders.

## Left

- Raw accesses through locals: pointers loaded from fields, elements of arrays, list nodes.
- Functions with no symbol, and free functions whose parameters are plain integers in the symbol.
- Hardware registers, the GX FIFO and static tables stay raw; they still need named constants.
- Field names: none yet. Name them from what the code does, or from a licensed decompilation of the
  same class.
- Check the two ranges for functions with no Rust body and write any that are missing.
