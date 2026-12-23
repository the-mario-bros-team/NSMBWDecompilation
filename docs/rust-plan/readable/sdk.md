# Readability state: SDK (`src/runtime/os.rs`, `input.rs`, `dvd.rs`)

Not finished. Batch 1 is done.

## Done

- 68 functions that had no body are written (end of each file). They are not in
  the ledger or the gate yet.
- Thread, mutex, message queue, alarm, power callback and EXI control records in
  `os.rs` are typed where the code named their offsets (`layouts/sdk/`,
  `layouts/engine/OSThread.json`). The mutex view is `OSMutex_s`: a layout named
  `OSMutex` would rename accessors `scene.rs` uses.
- Every function in the three files has a doc comment.
- Rename rows from the name table: `docs/rust-plan/renames/sdk.tsv`.

## Raw base+offset accesses left

| File | Accesses |
|---|---|
| `os.rs` | 3042 |
| `input.rs` | 2839 |
| `dvd.rs` | 2431 |

Next: the other records in `os.rs` (contexts, the NW4R object layer at
`0x8024xxxx`), then `input.rs` (WPAD and KPAD control blocks) and `dvd.rs`.
Hardware registers (`0xCCxxxxxx`, `0xCDxxxxxx`), FIFO writes and static tables
stay raw; naming them as constants is also still to do.

## Without a Rust body (hand-written assembly)

Privileged registers, `rfi` or paired singles; a body that dispatched to its own
address would call itself: `0x801A9D40` (FPU and paired-single register init),
`0x801AD2D0` (FPU context switch), `0x801B18C0` (register save),
`0x801B2740`, `0x801B27C0`, `0x801B28A0`, `0x801B2980`, `0x801B2A30`,
`0x801B2B10` (BAT setup), `0x801B4790` (HID0 write), `0x801BB9B0` (MSR write).

The list of missing bodies came from branch targets, data pointers and code no
known body reaches in `main.elf`; it covers addresses next to these files'
functions only.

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
