# Lane R: `# Confidence: medium` bodies in `src/menus/` (not covered by lane K)

Date: 2026-12-03. Scope: `src/menus/*.rs` only. ELFs used:
`work/dol/main.elf` (0x800-0x802), `work/rels/elf/d_profileNP.elf` (0x805),
`work/rels/elf/d_basesNP.elf` (0x806-0x808). Method:
`tools/disasm-ppc.js` with `LEN`/`STOP=0`, recursive reading of each body,
instruction-by-instruction comparison with the Rust. No file outside
`src/menus/` was touched (temporary dumps were deleted).

Verification: `cargo check --lib` -> exit 0, **0 errors, 24 warnings** (baseline).

Result: **2 bodies fixed**, 68 audited as correct.

Reminder on the disassembler, used throughout below: it prints `lfs`/`stfs`/
`fmuls`/`fadds` FPR destinations with `rN` names (e.g. `lfs r3,0x...` is `f3`;
GPR `r3` is unchanged), and `cmpi`/`cmpli` print `crX,<rA>` in the second
field, so `cmpi cr0,3,r3,0` is `cmpwi r3,0`.

## Fixed

### `fn_80613680` - `0x80613680` - `src/menus/easy_pairing.rs`
In the state-`1` slot branch the export reads the second sound cue's argument
from `0x80069530` **after** it has already posted the first cue:

- `0x80613700..0x8061370C` `0x80195380(sound, 0x86+2i, 1)` (first cue)
- `0x80613710..0x80613718` `mr r3,r31` / `bl 0x80069530`, then `mr r5,r3`
- `0x8061371C..0x80613724` `0x80195380(sound, 0x87+2i, value)`

The Rust evaluated `0x80069530` before the first cue. Moved the
`abi_call1!(0x8006_9530, i)` between the two cue calls.

### `fn_8010c510` - `0x8010C510` - `src/menus/select_cursor.rs`
The timer-expiry tail calls the record close routine with the incoming
arguments still live:

- `0x8010C768` `stb r0,0x3A4(r6)`
- `0x8010C76C` `bl 0x8010C780` with **`r3` still `this`** (never written after
  `0x8010C524`/`0x8010C594`/`0x8010C5DC`/`0x8010C730` read it) and **`r4` still
  `index`** (`0x8010C518` `mulli r8,r4,612` is the only read; no GPR `r4` write
  exists in the body).

The Rust emitted `platform::call0(W97_FUN_8010C780)`, which passes no argument
registers. Changed to
`platform::call2(W97_FUN_8010C780, this as u32, index as u32)`.

## Audited, already correct

`continue_.rs` (all `d_basesNP`):
- `0x8060A5A0` `fn_8060a5a0` - `lwz r6,0x2A4`; `(count-1)<<4` (`rlwinm 4,0,27`)
  + `slot<<2` + `0x807C6880`, `lwzx`. Rust arithmetic matches.
- `0x8060A720` `fn_8060a720` - flag at `+0x2D8+i`, pane from `0x807C68D8`,
  `lwz r4,0x284(record+pane*4)`, `0x800B3BE0(handler,+0x2A8+i*4,1)`.
- `0x8060A7B0` `fn_8060a7b0` - same with `0x807C68E8` and `+0x2B8`.
- `0x8060A840` `fn_8060a840` - `+0x2A4=0`; per slot player via `0x80060110`,
  `0x80354E60[player]`, `0x80354E90`; disable when `present==0 || coins>0`
  (signed `bc 4,1`), bit masks `rlwinm 0,24,30`/`ori 1`, `+0x2D8+i`.
- `0x8060AC30` `fn_8060ac30` - two `+0x70` anim calls, `0x800C92F0(+0x70,0,0)`,
  sound `0x7F`.
- `0x8060B020` `fn_8060b020` - table `0x807C6820`, records `0x80354E90+i*4`,
  companion clears at `-0x10`/`-0x20`, cue/dispatch order `0,1,3,2`.
- `0x8060B1E0` `fn_8060b1e0` - timer pair `+0x2D0`/`+0x2CC`, vcall `+0x20`
  with `0x900`, four `0x80196600` cues, `+0x2E0` branch and stores.
- `0x8060B330` `fn_8060b330` - `0x800E0380(...,-1)`, low byte `extsb`, four
  `0x800CE310(save,i,value)`.

`mode_select.rs`:
- `0x80623260` `fn_80623260` - `0x8006C5C0`, `0x800B3B50(-1)`,
  `cntlzw(value)>>5` = `value == 0`.
- `0x806233A0` `fn_806233a0` - `text+0x2C - +0x260`, `fcmpo` + `cror 2,0,2`
  (`<=`), replace with `+0x258`; the two self-stores of `+0x30`/`+0x34` are
  no-ops (stack copies equal the originals).
- `0x806236B0` `fn_806236b0` - flag bits 3/2, `current` bounds, `cmp target`,
  view vcall `+0x20`/`0x900`, descriptors `0x80825600`/`0x80825680`, SE `0x78`.

`yes_no_window.rs` (`d_profileNP`):
- `0x80500860` `fn_80500860` - null guard, `addic. +0x18`, `0x8015F9F0`,
  `free>0` -> `0x802B9280`.
- `0x805008C0` `fn_805008c0` - second redundant null test is unreachable; same
  body.
- `0x80500C70` `refresh_controller_hint` - tables dumped and checked:
  `0x80502138` (29 anim ids), `0x805021AC` (29x3 bytes, all 0/1),
  `0x80502204` (29 default buttons), `0x80503384`; `+0x28C` index, `+0x0E`
  store `(u8[0x8042A24D])+1`, `0x80315B9C/0x80315B9D` variant `7/0x17`,
  four `0x800C9A60(+0x254/+0x258/+0x26C/+0x270/+0x274/+0x278)` calls and the
  `+0x284` button store match.

`event_opening_title.rs`:
- `0x80614330` `fn_80614330` - vtables `0x807D5C40/5CC0/1018/5CF0/5D08`,
  `0x8015FC90(+0x220,+0x20C,+0x210,0x80823EF0)`, `+0x274/+0x276`, final
  `0x807D5C90`.
- `0x806149A0` `fn_806149a0` - singleton slot `+0x10`, `count == 1`,
  descriptor `0x80823F30`.
- `0x80614430` `fn_80614430` - two-guard free, returns `this` (`mr r3,r31`).
- `0x80614BC0` `fn_80614bc0` - `lhz 0x80428730 == 0x2EE` (unsigned `cmpli`),
  pad mask `0x7F1F`, descriptor `0x80823FF0`.
- `0x80614CC0` `fn_80614cc0` - mode `2` + animation wait -> `0x80102260(10,0,2,5)`;
  otherwise `fn_80614d40(0x10)` + `0x801017D0(0,0)`.

`easy_pairing.rs`:
- `0x80612BA0` `fn_80612ba0` - constructor vtables/context `0x80823D30`, `+0x278`.
- `0x80612EC0` `fn_80612ec0` - archive/layout/pane calls and counts
  (`4`, `10`, `0xC`, `2/5`) all literal.
- `0x806131D0` `fn_806131d0` - player chain (`0x8042A028 + i*4`, `+4`,
  `lwzu +0x5C`, vcall `+0x28`, then vcall `+0x10` with `0x80371870`) and the
  `2->3`/`0->1` transitions.
- `0x80613380` `fn_80613380` - open bit `0x40`, 12 seeded words, loop pane/text
  flags, sound `0x83`, descriptor `0x80823D70`.
- `0x80613A30` `fn_80613a30` - clear bit `0x40` (`rlwinm 0,26,24`), pane hide,
  `+0x279`, descriptor `0x80823D30`.
- `0x806135F0`, `0x806138F0`, `0x80613960` - thunk guards
  (`0x801DFAC0/AD0/FB30`), stores and descriptors `0x80823DF0/3E70/3EB0`.
- `0x80613290` `fn_80613290` - `slot-1 < 4` unsigned window, `stride 0x28`
  entry, `+8` float, `0x801637D0(value, *(entry))`, `0x801644D0(entry)`.

`select_player.rs`:
- `0x8063F300` `fn_8063f300` - flag bit 3 -> `current-1` when `>1`; bit 4 ->
  `current+1` when `<3`; `+0x26C/+0x270`, view vcall, `0x800B53A0(0)`, SE
  `0x7A`, descriptors.
- `0x8063E7C0` `fn_8063e7c0` - `+0x70..+0x84` interface block,
  `0x8015FC90(+0x88,+0x74,+0x78,0x808274A0)`, `+0xAC`, `+0x268`.

`copy_right.rs`:
- `0x80652410` `fn_80652410` - `0x80162590` with `r3=actor` unchanged, `lfs`
  `+0x3F8` added to `+0xB0`.
- `0x806520E0` `fn_806520e0` - alloc `0x430`, base ctor, `+0x3D0`/`+0x3EC`/
  `+0x3F0`.
- `0x80652230` `fn_80652230` - `lfs` position/`lha` angles to stack, position
  offset `0x80064AF0`, `0x801C0BD0` with `f1..f3`, angle setter order
  `0x102/0x100/0x104`, adapter calls `+0x7C`/`+0xDC`/`0`.

`date_file.rs`:
- `0x8060F490` `fn_8060f490` - two `0x802DC9A0` arrays at `+0x20C`/`+0x7D4`,
  interface `+0xD9C..`, `+0xE44 = (+4) & 0xF`.
- `0x8060F6D0` `fn_8060f6d0` - 100-byte destructor (second redundant null test).
- `0x8060FCE0` `fn_8060fce0` - `0x807C6A18/6A1C` float bits to `+0x44/+0x48`,
  `+0xE4E`, animation `5`, `lwzu r3,0xC8(r31)` + `0x801637D0` + `0x801644D0`.

`letter_window.rs`:
- `0x8061C560` `fn_8061c560` - constructor vtables `0x807D8028/80A8/1018/80D8/
  80F0`, context `0x80824C40`, `+0x250/+0x251`.
- `0x8061CAE0` `fn_8061cae0` - row-1 table `0x807C6C94`, players `1..3`
  tested, `0x3E` fallback, `0x800C9A60` five-arg call, sound `0x7E`.
- `0x8061CF40` `fn_8061cf40` - child vcall `+0xC`, header store `+0xC`,
  returns `head+4`/`0`.

`mini_game_cannon.rs`:
- `0x8061E610` `fn_8061e610` - vtables `0x807D8BE8/8C68/1018/8C98/8CB0`,
  context `0x80824EC0`, bytes `+0x2D8/2D9/2DA/2E0`.
- `0x8061EC00` `fn_8061ec00` - slot byte `+0x2DB`, `0x8061EBD0(this,source)`,
  pane `+0x248`/holder `+0x280`, floats `+0x90/+0xA0/const/+0x84/+0x98`, and
  the two `+0x2A4`/`+0x290` `+0xB8` stores.

`mini_game_wire.rs`:
- `0x806209D0` `fn_806209d0` - `(row-1)*0x1C + slot*4 + 0x807C6E28`, `lwzx`.
- `0x80620B60` `fn_80620b60` - signed /10 digit loop (positive only), call
  `0x800CDDB0(value,buf,0x10,digits,0)`, `0x800C9A60(pane,writer,0x12D,3,1,buf)`.
- `0x80621630` `fn_80621630` - `0x80620A00(this)`, per-slot count/pane, anim
  `i+3`, `+0x37D=1`.
- `0x80621DC0` `fn_80621dc0` - `0x807C6EEC` bits to `+0x2C/+0x30/+0x34`, layout
  vcall `+0x10`, `+0x37D=0`, root pane bit clear.

`next.rs` (`main.dol`):
- `0x800CFEA0` `stage_object_tile_lookup` - stage select `stage+0x2C`, 0x14
  stride, bit `0x80` skip, the `class` ladder (extents `f4=32`, `f5=0`,
  `f3=176`; `fsubs` against the `2^52` double is the PPC u16->float idiom),
  `cell_x/cell_y` `u16` compares, sign-extended id byte.
- `0x800CFC10` `fn_800cfc10` - `0x8016E4F0` is a `b 0x802B9170` thunk; alloc
  `0x24`, ctor, token restore.
- `0x800CFCA0` `fn_800cfca0` - guard, `0x800CFD00` with `r3..r6` unchanged,
  `+0x18/+0x1A/+0x20`.

`info_window.rs`:
- `0x8061C1C0` `fn_8061c1c0` - vtable `0x807D7E90`, `+0x220=0`.
- `0x8061C310` `fn_8061c310` - archive `0x807D7E60`, brlyt `0x7E7C`, 2-clip
  block `0x7DE8`, table `0x807C6C70` count 4, panes `0x7E30`/`0x7E58`.

`message_window.rs`:
- `0x8061D6E0` `fn_8061d6e0` - vtables `0x807D84B0/8530/1018/8560/8578`,
  context `0x80824DC0`, `+0xAC`, `+0x254`.
- `0x8061DFE0` `fn_8061dfe0` - child vcall `+0xC`, `head+0xC` store, `head+4`.

`the_end.rs`:
- `0x80644EF0` `fn_80644ef0` - vtables `0x807E2E38/2EB8/1018/2EE8/2F00`,
  context `0x80827B10`, `+0x248`, final `0x807E2E88`.
- `0x80645200` `fn_80645200` - all names/counts `2`, table `0x807C8418`,
  `0x800CDC60` discarded, `0x800C8F20(0x807E2E0C, 0x807C8420, 0x12F, 1)`.

`controller_information.rs`:
- `0x80500210` `create_controller_information` - alloc `0x210`, constructor
  runs with the allocator result in `r3`, return value is that pointer.

`logo_screen.rs`:
- `0x8010F0C0` `fn_8010f0c0` - `0x800C8BB0`, buffer 0x64, both language
  ladders (`SDA_BASE-0x6424/641C/642C` and `-0x6444/6440/643C/6438/6434/6448`,
  plus `0x80322DAC/2DB8/2DC4`), `0x800C90F0` pair
  (`SDA_BASE-0x6430`, `SDA2_BASE-0x3480`), animation `0`.

`number_of_people_change.rs`:
- `0x80634800` `fn_80634800` - dialog bit, descriptor `0x808265C8`, seat
  permutation `0x807C7C20`, mode `1`/`10` gates, four pane flags, `+0x23C/239`,
  statuses `0x690..0x69C` kept only when `==3`, else-path call pair and
  `+0xB8D`, board flush.
- `0x80632AF0` `fn_80632af0` - three 4-byte-apart records; `+0x6B8` seat,
  `+0x5DC[seat]` model; `ptr_at(record+0x78)+0x264/0x270/0x268`, `ptr_at(
  record+0x98)+0x244`, `ptr_at(record+0x88)+0x250/0x24C`, `ptr_at(record+0xA8)
  +0x208`; lift `0x807C7CA4`, zero `0x807C7C9C`.
- `0x80632DC0` `fn_80632dc0` - both mode paths: 12-word block from `+0x84`,
  staging `[block[3], block[7], 0]`, `0x800B32E0` arg order, target
  `+0xAC..+0xB4`, `+0x220/224/228` from source `+0x44/+0x48`, `+0x25C`, and the
  two-pair `+8` loop.
- `0x806333D0` `fn_806333d0` - the overlapped stack matrix: `m[6]`/`m[10]`
  really are `element+0x90`/`element+0xA0`; scatter `*(this+0x74+4*lane) +
  slot*0xC` to `+0x2A4..+0x2AC` even when the selection is `10`.
- `0x80633570` `fn_80633570` - seat copy (`+0x6E0..`), `taken[]` word, free-seat
  scan capped at `3`; see UNSURE for the added `seat < 4` guard.
- `0x806336A0` `fn_806336a0` - mode `3` view/pad branch vs `0x800B53A0(0)`.

`point_result_date_file_free.rs`:
- `0x8063A120` `fn_8063a120` - `0x807DFF60/FFE0/1018/807E0010/0028`,
  context `0x80826EA0`, `+0x33C`, final `0x807DFFB0`.
- `0x8063A960` `fn_8063a960` - record base `this+0x2CC+id*0x1C`, `base+id+0x58`,
  `base+i*4+0x08/0x18/0x28/0x38`, `0x1A`-byte staging permutation from
  `0x807C7F70` (`0,1,3,2`), two `0x1A`-byte copy-backs per `0x38` half,
  descriptors `0x80826EE0`.

`model_play_guide.rs`:
- `0x80627940` `fn_80627940` - `0x807DB4F0`, `+0x70`, `+0x20C`.

`select_cursor.rs`:
- `0x8010C780` `fn_8010c780` - `index*0x264`, `+0x304` clear,
  `0x802E1938(record+0x305, r13-0x6460)`, child `+0x2DC` bit clear.
- `0x8010C7F0` `fn_8010c7f0` - `+0x304=1`, name copy, transform words
  `+0x36C..+0x398`, `cell%3`/`cell/3`, `0xFF` timer, mode branches `0x93` or
  `0x98`, `+0xAE0=0x0E`.

`character_change_select_arrow.rs`:
- `0x80600890` `fn_80600890` - vtables `0x807D0F08/0F88/1018/0FB8/0FD0`,
  context `0x80822918`, final `0x807D0F58`, `+0x268`, `+0x25C = (+4)&0xF`.

Skipped as already covered by lane K: `0x8063A8C0` (`fn_8063a8c0`), and
`0x80601380` in `character_change_select_arrow.rs`.

## Unsure / noted, left untouched

- `0x80633570` (`src/menus/number_of_people_change.rs`): the Rust adds
  `if (seat as usize) < 4` before `taken[seat] = 1`; the original at
  `0x806335A0`/`0x806335B8`/`0x806335D0`/`0x806335E8` executes
  `stbx r0,r4,r5` with no bound test. The seat words are documented as a
  permutation of `0..3`, so the guard only differs for an out-of-range value
  that would corrupt the original's stack anyway. No safe listing-only fix.
- Calls to `0x800C9A60`/`0x800C8F20` in `refresh_controller_hint`,
  `fn_8061cae0`, `fn_80620b60`, `fn_80645200` are variadic; the original sets
  `crxor 6,6,6` (no vector args) before them. The Rust records only the GPR
  arguments. This is invisible to GPR/memory state and no existing helper sets
  CR6, so it was left as is.
- `fn_8060f6d0`, `fn_8061c6a0`-style destructors contain a second, unreachable
  `this == 0` test (`41820014` after the first `beq`); the Rust omits it.
  Observable behaviour is identical.
