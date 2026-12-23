# Readability state: SDK (`src/runtime/os.rs`, `input.rs`, `dvd.rs`)

Not finished. Batches 1 to 3 are done.

## Done

- 68 functions that had no body are written (end of each file). They are not in
  the ledger or the gate yet.
- Thread, mutex, message queue, alarm, power callback and EXI control records in
  `os.rs` are typed where the code named their offsets (`layouts/sdk/`,
  `layouts/engine/OSThread.json`). The mutex view is `OSMutex_s`: a layout named
  `OSMutex` would rename accessors `scene.rs` uses.
- Every function in the three files has a doc comment.
- Rename rows from the name table: `docs/rust-plan/renames/sdk-os.tsv`.

## Raw base+offset accesses left

| File | Accesses |
|---|---|
| `os.rs` | 1497 |
| `input.rs` | 886 |
| `dvd.rs` | 885 |

Every (function, pointer variable) pair was sorted by an analysis pass into
record, hardware register, static table, stack buffer or plain array. Record
pointers got views (`layouts/sdk/`); indexed accesses use `View::OFFSET_X` for
their constant. What stays raw:

- plain arrays and byte buffers (matrices, packet payloads, strings), about 1,790;
- static tables, about 590; hardware registers, about 150; stack buffers, 44;
- about 640 accesses through record pointers that the rewrite could not take
  (a width that differs from the field's, overlapping fields, or a pointer kind
  the script does not match), and 14 the pass could not classify.

The record names are analysis results, mostly from doc comments and where each
pointer comes from; the NW4R ones in `os.rs` are the least certain. Fields are
`unk_<offset>`.

Next: the 640 record accesses, then constants for hardware registers and static
tables, then field and record names.

## Without a Rust body (hand-written assembly)

Privileged registers, `rfi` or paired singles; a body that dispatched to its own
address would call itself: `0x801A9D40` (FPU and paired-single register init),
`0x801AD2D0` (FPU context switch), `0x801B18C0` (register save),
`0x801B2740`, `0x801B27C0`, `0x801B28A0`, `0x801B2980`, `0x801B2A30`,
`0x801B2B10` (BAT setup), `0x801B4790` (HID0 write), `0x801BB9B0` (MSR write).

The list of missing bodies came from branch targets, data pointers and code no
known body reaches in `main.elf`; it covers addresses next to these files'
functions only.
