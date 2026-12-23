# Readability state: SDK (`src/runtime/os.rs`, `input.rs`, `dvd.rs`)

Not finished. Batches 1 and 2 are done.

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
| `os.rs` | 3042 |
| `input.rs` | 1785 |
| `dvd.rs` | 2431 |

Batch 2 typed the WPAD channel block (`WPADControlBlock`), the KPAD channel
block (`KPADChannel`) and the BTA HID device block (`BTAHHDeviceCB`) in
`input.rs`. Most of their fields are `unk_<offset>`. Which pointer is which came
from how each variable is obtained; widths and signedness are unchanged.

Next: indexed accesses into those blocks, the WUD/BTA records in `input.rs`, the
contexts and the NW4R object layer (`0x8024xxxx`) in `os.rs`, then `dvd.rs`.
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
