# Readable Rust: Bluetooth stack and runtime files

Files: `src/runtime/bt.rs`, `cpp.rs`, `link.rs`, `init.rs`, `ids.rs`. Earlier batches are also in
[`sdk.md`](sdk.md).

## Done

- Pointers to SDK structures read through views in `layouts/sdk/`: `Bte*` for the Bluetooth
  stack, `EGG*` for EGG classes, `Sdk*` for nw4r, IOS and OS records, and the C runtime records.
  Field names come from the offset constants the files already had; other fields are
  `unk_<offset>`.
- What stays raw is listed with a reason in [`sdk-bt-raw.md`](sdk-bt-raw.md): byte streams,
  addresses and other byte arrays, out-parameters, single words at a pointer, offsets chosen at run
  time, and addresses handed to callees. Fixed addresses keep their named constants.
- No call target or code pointer inside the files' address spans lacks a Rust body.
- 63 functions of `bt.rs`, 4 of `cpp.rs` and 1 of `init.rs` are still `fn_<address>`: the name
  table has no symbol for them.

## Treat with care

- Which structure a pointer is was decided by helpers from the symbol name and body, and only
  sampled. Addresses, widths and order were compared per function with the source from before (no
  differences), so a wrong choice gives a wrong view name, not a changed access. Signedness is what
  the Rust already had.
