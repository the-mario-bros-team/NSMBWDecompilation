# Readability state: SDK (`src/runtime/os.rs`, `input.rs`, `dvd.rs`)

Not finished. Batches 1 to 4 are done.

## Done

- 68 functions that had no body are written (end of each file). They are not in
  the ledger or the gate yet.
- Thread, mutex, message queue, alarm, power callback and EXI control records in
  `os.rs` are typed where the code named their offsets (`layouts/sdk/`,
  `layouts/engine/OSThread.json`). The mutex view is `OSMutex_s`: a layout named
  `OSMutex` would rename accessors `scene.rs` uses.
- Every function in the three files has a doc comment.
- Rename rows from the name table: `docs/rust-plan/renames/sdk-os.tsv`.

## What is still raw

Base plus offset with no named `OFFSET_` constant:

| File | Accesses |
|---|---|
| `os.rs` | 1502 |
| `input.rs` | 886 |
| `dvd.rs` | 885 |

These are plain arrays and byte buffers (matrices, packet payloads, strings),
static tables reached through a named constant or an index, stack buffers, and
a few record accesses whose width overlaps another field.

Static and hardware addresses in `os.rs` and `dvd.rs` accesses are named
constants at the top of each file. Names ending in an address or `_SDA_<hex>`
(`OS_DATA_800030C0`) mean the contents are not known. The other names, and the
record names, are analysis results and have not been reviewed one by one;
the NW4R ones in `os.rs` are the least certain. Record fields are `unk_<offset>`.

Left: constants for the static addresses in `input.rs`, and field and record
names.

## Without a Rust body (hand-written assembly)

Privileged registers, `rfi` or paired singles; a body that dispatched to its own
address would call itself: `0x801A9D40` (FPU and paired-single register init),
`0x801AD2D0` (FPU context switch), `0x801B18C0` (register save),
`0x801B2740`, `0x801B27C0`, `0x801B28A0`, `0x801B2980`, `0x801B2A30`,
`0x801B2B10` (BAT setup), `0x801B4790` (HID0 write), `0x801BB9B0` (MSR write).

The list of missing bodies came from branch targets, data pointers and code no
known body reaches in `main.elf`; it covers addresses next to these files'
functions only.
