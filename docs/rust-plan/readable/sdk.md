# Readable Rust: SDK runtime (`src/runtime/`)

Files: `bt.rs`, `cpp.rs`, `link.rs`, `init.rs`, `ids.rs`.

## Done

- `cpp.rs`: accesses through `this` of the EGG classes and through the C runtime records (`FILE`,
  allocator blocks, destructor chain, printf spec and so on) go through views in `layouts/sdk/`.
  Unknown fields are `unk_<offset>`. The class of each pointer comes from the symbol name or from
  reading the function; widths and signedness are what the Rust already had.
- Every function of the five files has a doc comment (`bt.rs` not re-checked yet).
- Rename rows for `cpp.rs`, `link.rs`, `init.rs`, `ids.rs` are in `../renames/sdk.tsv`.
- No call target or code pointer inside the files' address spans lacks a Rust body.

## Left

- `bt.rs`: not started (795 functions).
- `cpp.rs`, `link.rs`, `init.rs`, `ids.rs`: local pointers with no provable record type, byte
  buffers and strings, tables, hardware registers. Not yet listed one by one.
- `EGGEffect` is named `EGGEffectObject` here: the plain name is already a field type in
  `daEnSanbo_c`, whose accessor `pokey.rs` uses.
