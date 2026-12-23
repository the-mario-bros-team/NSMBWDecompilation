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

"Variable + offset" accesses left in `os.rs`, `dvd.rs`, `input.rs`,
`src/objects` and `bases.rs`: 118.

- Hardware registers reached through a pointer (GX CP, PE, PI and VI blocks in
  `dvd.rs`, `read_stm_register`).
- Wire-format report bytes (`parse_vs_data` and the report decoders in
  `input.rs`) and varargs save areas.
- Static float tables indexed by row (`obj_spin_child`, `obj_spin_ashiba`,
  `cheep_cheep_team`, `GX_TEXCOORD_TABLE`).
- Byte writes into the middle of a wider field in `KPADChannel`,
  `CxUncompContext` and a few other records.
- Three odd cases: a read through a null base in `draw1_mat1_shp_directly`, an
  integer used as a base in `gx_set_tex_coord_gen2`, and a matrix entry in the
  billboard calculation.

Elsewhere, "base plus offset" still also covers byte arrays, computed strides
and a few record accesses whose width overlaps a field. Record and constant
names are analysis results and have not been reviewed; most fields are
`unk_<offset>`. Matrices, vectors and quaternions use the SDK field names.

## Indexed accesses

Array fields (`stride`) now cover indexed accesses whose address is a base,
constants and one `index * literal` term with an unsigned index. By the counts
of `rawkinds.py` over these files and `src/objects`: variable + offset 118,
computed 132, named constant + offset 12. The indexed ones left raw have an
expression as base or index, a signed or unknown index, two indices, or a base
with no view.

## Without a Rust body (hand-written assembly)

Privileged registers, `rfi` or paired singles; a body that dispatched to its own
address would call itself: `0x801A9D40` (FPU and paired-single register init),
`0x801AD2D0` (FPU context switch), `0x801B18C0` (register save),
`0x801B2740`, `0x801B27C0`, `0x801B28A0`, `0x801B2980`, `0x801B2A30`,
`0x801B2B10` (BAT setup), `0x801B4790` (HID0 write), `0x801BB9B0` (MSR write).

The list of missing bodies came from branch targets, data pointers and code no
known body reaches in `main.elf`; it covers addresses next to these files'
functions only.
