# Readable Rust: Bluetooth stack and runtime files

Files: `src/runtime/bt.rs`, `cpp.rs`, `link.rs`, `init.rs`, `ids.rs`. Earlier batches are also in
[`sdk.md`](sdk.md).

## Done

- `cpp.rs`: EGG classes and C runtime records read through views in `layouts/sdk/`.
- `bt.rs`, first batch (the first 400 functions with raw accesses, by file order): pointers to
  control blocks and message buffers read through `Bte*` views, nw4r and IOS records through `Sdk*`
  views. Field names come from the offset constants the file already had (`HID_REC_STATE` ->
  `state`); other fields are `unk_<offset>`.
- Which structure each pointer is was classified from the function's symbol name and body by
  helpers and only sampled. Widths, order and offsets were compared per function with the source
  from before (no differences); signedness is what the Rust already had.

## Left

- `bt.rs`: the remaining functions with raw accesses, and pointers in the first batch that were not
  classified (byte cursors, BD_ADDR and device-class bytes, out-parameters).
- Accesses at fixed addresses keep their named constants.
- `bt.rs` functions that are still `fn_<address>` have no symbol in the name table.
