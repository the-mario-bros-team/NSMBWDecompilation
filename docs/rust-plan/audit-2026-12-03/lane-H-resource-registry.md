# Lane H audit report - resource/registry.rs, resource/bres.rs, resource/course.rs

**Status: stopped early by the coordinator.** The stop instruction arrived while
decoding `course.rs`; no edits were made in any file, so the tree is exactly as
found. Only the bodies below were verified against the shipped listing (or had
started). Everything else in the assignment is untouched, for the next lane.

- Files in scope: `src/resource/registry.rs` (168 medium/low bodies),
  `src/resource/bres.rs` (143), `src/resource/course.rs` (12).
- Decoder: `tools/disasm-ppc.js work/dol/main.elf <addr>` with `STOP=0`, `LEN=200`.
- Edits made: **none**.
- Verification run: `cargo check --lib` -> 0 errors, 24 warnings.

## Verified bodies

### `0x80081900` - `object_id_in_list` (`src/resource/course.rs:260`) - CORRECT
Evidence in `main.elf`:
- `0x80081908 sth r7,0(r4)` + `li r7,0`: writes 0 through `cursor`.
- `0x8008193c..0x8008194c`: `lhz r0,0(r4)`; `rlwinm r0,r0,1,0,30` (index*2,
  32-bit); `lhzx` from `0x802ef900`; `cmpli 0xffff`; `bne 0x80081918`.
- `0x80081918..0x80081930`: `lhz r6,0(r4)`; `addi r0,r6,1`; `sth` back
  (`rlwinm r0,r0,1,15,30` = `(u16)(index+1)*2`, i.e. 16-bit wrap); `lhzx`;
  `cmpl r3,r0`; `bne 0x8008193c`, else `li r7,1`.
- `0x80081950 mr r3,r7`, `0x80081954 bclr`.
Rust matches the terminator-first check, the *pre-increment* cursor update and
the `u16` wrap exactly.

### `0x80081AB0` - `object_id_remap` (`src/resource/course.rs:417`) - CORRECT
Evidence:
- `0x80081AC8 lwz r31,-0x5680(r13)` (pointer load, matching
  `read_u32(G_GAME_FLAGS)`); `0x80081AD0 bl 0x800d87d0`.
- `0x80081AE0/0x80081AE4 li r4,0` + `bl 0x800d87b0`; `0x80081AF0 cmpli 0x1e`,
  `0x80081B00 cmpli 0x30`, `0x80081B10 cmpli 0x2e`, returning `0x30/0x1e/0x2f`
  (`0x80081AF8/1B08/1B18`).
- `0x80081B24 li r4,1` + `bl 0x800d87b0`; `0x80081B34/1B44 cmpli 0x3b/0x3c`
  returning `0x37` (`0x80081B3C/1B4C`).
- `0x80081B54 lwz r3,-0x58b0(r13)`; `0x80081B58 bl 0x80078510`;
  `0x80081B64/1B74 cmpli 0x3b/0x3c` -> `0x37`; `0x80081B84 mr r3,r30`
  passthrough.
Rust branch order, early returns and the camera-owner fallback match.

### `0x80081BA0` - `is_special_object_id` (`src/resource/course.rs:301`) - CORRECT
Evidence: `0x80081BA8 li r3,0x2e`; `0x80081BB0 bl 0x80081ab0`;
`0x80081BB4 rlwinm r3,r3,0,16,31` (& 0xffff); `0x80081BB8 addi r0,r3,-47`
(-0x2f); `0x80081BBC cntlzw r0,r0`; `0x80081BC0 rlwinm r3,r0,27,5,31` (>>5).
Matches the Rust exactly, including the mask.

## Not decoded (remaining for the next lane)

- `course.rs`: `object_id_table_entry` (`0x800818E0`, one `read_u16` - matches
  its own evidence line but was not re-decoded), `object_tile_id`
  (`0x800822E0`), and every `section1A/2A/2B/3A/4B` lookup
  (`0x8008E310`, `0x8008E350`, `0x8008E390`, `0x8008E3D0`, `0x8008E410`)
  plus `section4b_entry_at_point`/`_overlapping` (`0x8008E770`/`0x8008E800`).
  Highest-risk items there are the `section4b_entry_by_id` fixed-point float
  conversions (double biases `0x8042C028`/`0x8042C030`, the negated-y
  `^ 0x80000000` and `f32` rounding) and the count tests (`== 0` vs `<= 0`).
- `bres.rs`: none started. Likely hot spots for the next lane: the `psq_*`
  GQR/float lanes (`psq_store`, `psq_load`, `psq_load_i16`, `fn_80238130`,
  `fn_802382b0`), the BRLYT/BRLM tree walks (`mdl_get_node_tree`,
  `mdl_get_node`, `mdl_section_30_*`, `mdl_model_bind`), and
  `brres_check_revision`/`_entries`.
- `registry.rs`: none started. Likely hot spots: mount command bodies
  (`mount_cmd_run`, `mount_execute`, `mount_mem_cmd_execute`,
  `mount_stream_switch`), the object hash/list walks (`fn_80162*`,
  `fn_80163*`, `fn_80164*`) and the virtual-slot readers
  (`fn_80168080`..`fn_801680e0`).

## Notes for the next lane

- The disassembler's raw output is trustworthy here; `rlwinm` masks on the
  index arithmetic were the only place the docs elided detail, and the two
  course walks already matched.
- No blocked/UNSURE listing questions were reached.
