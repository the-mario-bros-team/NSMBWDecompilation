# Lane AT audit report - resource/bres.rs, resource/registry.rs, resource/course.rs

Scope: remaining `# Confidence: medium`/`low` bodies in the three resource
files, avoiding the bodies settled by lanes O, Z and AN. Concentrated on BRRES
model/animation binding, GX emit blocks, registry tree/list walks and
float/angle math.

Decoder: `tools/disasm-ppc.js work/dol/main.elf <addr>` with `STOP=0`; every
address below is main.dol. `cargo check --lib`: 0 errors, 24 warnings
(baseline), after the edit.

Bodies decoded: 30 (1 FIXED, 29 CORRECT, 0 UNSURE). `course.rs` had no
remaining `medium`/`low` bodies: every one was already settled by lane O
(`0x800818E0`, `0x800822E0`, `0x8008E310`, `0x8008E410`), lane Z
(`0x8008E350`, `0x8008E390`, `0x8008E3D0`, `0x8008E770`, `0x8008E800`) or
lane AN (`0x80081900`, `0x80081AB0`, `0x80081BA0`).

## FIXED

### `0x8023CEC0` - `res_palette_table_copy` (bres.rs:5764) - FIXED

The second (byte/matrix) table advances by **0x34** per entry, not 0x0D:

- `0x8023CF60 addi r31,r31,0x14` (source 5-word table, already right)
- `0x8023CF64 addi r30,r30,0x34` (source byte/matrix table)
- `0x8023CF68 addi r29,r29,0x14` (destination 5-word table)
- `0x8023CF6C addi r28,r28,0x34` (destination byte/matrix table)

The entry is 4 copied bytes followed by a 3x4 `PSMTX_COPY`
(`0x8023CF58 bl 0x801C0500`, `r3 = src_bytes+4`, `r4 = dst_bytes+4`), i.e.
4 + 48 = 0x34 bytes, so the Rust's 0x0D stride desynchronised every selection
after the first. Changed `src_bytes += 0x0D` / `dst_bytes += 0x0D` to `0x34`.
Everything else matched: first/second word copies (`0x8023CEC4..EF8`), the
`bits & 0xF` gate (`0x8023CF00 rlwinm rc r0,r26,0,28,31`), the five
`lfs/stfs` word copies (`0x8023CF08..F34`), the four `lbz/stb`
(`0x8023CF38..F54`) and `bits >>= 4`
(`0x8023CF5C rlwinm r26,r26,28,4,31`).

(The doc block still calls it a "0xD-byte entry table"; the code is now the
listing's 0x34. The prose was left alone per the no-comment-rewrite rule.)

## CORRECT (decoded, no change)

### bres.rs - BRRES model/animation binding

- `0x8023F720` `anm_tex_pat_bind`: fields `0x14/0x18/0x1c/0x20` at
  `0x8023F73C/75C/774/78C`, counts `0x34/0x36` at `0x8023F740/748`, name
  lookups `0x8023F7C8..7E0`/`0x8023F828..840`, slot tests `0x8023F7B4`/
  `0x8023F814`, final `cntlzw` test `0x8023F868..878`.
- `0x8023BA50` `mdl_bind_check`: `+0x30` section `0x8023BA74`, count
  `*(section+4)` `0x8023BA94`, entry offset `section + i*0x10 + 0x24`
  `0x8023BAD8..BAEC`, stack copy of `*brres_ptr` `0x8023BAFC..BB10`, call
  `0x8023E250` `0x8023BB14`, `&&` accumulation `0x8023BB20..BB2C`.
- `0x8023E250` `mdl_material_bind_check`: count `+0x2c` `0x8023E274`, table
  `+0x30` `0x8023E288`, tex/plt bitsets `+0x40` / `+0x144` at
  `0x8023E2C0/2A0`, stride `0x34` `0x8023E2E4`, call `0x8023E390`
  `0x8023E2D4`, `bound == count` `0x8023E2F4..300`.
- `0x8023F370` `fn_8023f370`: entry walk `0x8023F394..3D0`, mask `+4`
  `0x8023F3E0`, clamp `0x8023F3FC..44C`, loop `0x8023F45C..4A4`, five-word
  present bits `0x8023F464..474`, key call `0x8023F49C`, `>>= 2`
  `0x8023F4AC`.
- `0x8023F5A0` `fn_8023f5a0`: entry walk `0x8023F5C4..610`, mask `+4`
  `0x8023F618`, tables `+0x1c/+0x20` `0x8023F61C/634`, four-bit loop
  `0x8023F664..700`, `>>= 4` `0x8023F6F4`.
- `0x8023E390` `fn_8023e390`: texture cache `slot*0x20+4`
  `0x8023E434..448`; `root+4 == 0` selects descriptor `0x8023EB30`
  (`0x8023E4D4`) + 8-argument GX `0x801C6D90` (`0x8023E4F8`), while
  `root+4 != 0` selects descriptor `0x8023EBF0` (`0x8023E480`) + 9-argument
  GX `0x801C6FA0` (`0x8023E4AC`) with `root+0x14` pushed at
  `0x8023E484..48C`; LOD arguments `0x8023E4FC..520`,
  palette cache `slot*0x0c+4` `0x8023E5C4..5CC`, TLUT call `0x8023E5FC`,
  present-bit ORs `0x8023E538..548` / `0x8023E614..624`.

### bres.rs - GX emit blocks / packed matrices

- `0x8023D8B0` `fn_8023d8b0`: stage slots `0x8023D8E0/E8/F0`, presence byte
  `0x8023D900`, group packing `0x8023D914..990` (exponent
  `(g0>>22)|((g1>>22)<<2)|((g2>>22)<<4)` via `0x8023D980/988/98C`), bias
  `-0x11` `0x8023D994`, twelve stores `0x8023D9A4..DA88`.
- `0x8023DAA0` `fn_8023daa0`: stage tag bases `0x8023DAE0/EC/F8`, bias
  `+0x11` `0x8023DB0C`, word 0 `0x8023DB40..B50`, word 1 exponent shift
  `0x8023DB60` and packing `0x8023DB90..B9C`, word 2 `0x8023DBAC` and
  `0x8023DBDC..BE8`.
- `0x8023E6C0` / `0x8023E7A0` `mdl_material_emit_texture_9` / `_10`: null
  guard and `+8` pointer `0x8023E6C0..E6E0` / `0x8023E7A0..E7C0`, `li 9` /
  `li 10` at `0x8023E6D0` / `0x8023E7B0`, byte `+0x1d` `0x8023E6E8` /
  `0x8023E7C8`, tail `0x801C4780` `0x8023E6EC` / `0x8023E7CC`.
- `0x8023E740` `mdl_material_publish`: size `*record` `0x8023E764`, memcpy
  `0x8024A530` `0x8023E774`, cache store `0x801AC4A0` `0x8023E780`.
- `0x8023D1B0` `res_texcoord_pair`: null guard `0x8023D1B4`, `1..=3` range
  `0x8023D1BC..1C4`, `record[index+3]` word store `0x8023D1D0..1D8`,
  `record[index+7]` byte store `0x8023D1E4..1EC`.

### bres.rs - float / angle math

- `0x802308D0` `fn_802308d0`: `+0x48` source `0x802308DC`, virtual `+0x34`
  `0x802308F4..900`, `xoris 0x8000` + `2^52+2^31` at `0x8042E450`
  (`0x8023090C..924`), `fsubs`/`fmuls`/`fadds`
  `0x80230920..93C`.
- `0x80239380` `fn_80239380`: differences `0x80239388..3AC`, `|d|^2`
  `0x802393B8..3E0`, `n.d` `0x802393C0..3EC` (normal is `+0x10/+0x14`, `nx`
  at `+0xc`), `2*n.d` `0x80239400`, discriminant `0x80239410..41C`,
  `frsqrte` root `0x80239440`, roots `0x80239450..47C`, tangent
  `0x80239488..4A8`.
- `0x802322C0` `fn_802322c0`: seed load `-0x4C34` `0x802322D8`, limit
  `start + 2*count` `0x802322CC/2E0`, layout call with `count` as 4th arg
  `0x8023232C`, `(limit-cursor)/2` `0x80232330..34C`, min/max merges
  `0x80232348..3B0`.

### registry.rs - tree / list walks

- `0x80161EF0` `fn_80161ef0`: `+0x50` queue `0x80161F04`, call
  `0x80161A70` `0x80161F14`, `0x801625B0` `0x80161F2C`.
- `0x80162B00` `fn_80162b00`: null -> 0 `0x80162B04..B0C`, tail
  `0x80162A70(this, node+0x10)` `0x80162B10..B14`.
- `0x80163850` `fn_80163850`: list head `0x80377AB0` `0x80163864..870`,
  next `0x80228FF0` `0x80163874`, key compare `0x80163880..88C`, insert
  `0x80228E60` `0x80163894..89C`, append `0x80228DF0` `0x801638BC..8C4`.
- `0x801651F0` `fn_801651f0`: virtual `+0x0c` `0x8016521C..228`, install
  `0x80168520` `0x80165230..234`, descriptor word + rebuild
  `0x80165238..250`.
- `0x80161920` `fn_80161920`: array `+4`/state `+0` guard
  `0x80161934..94C`, decrement `0x80161950..958`, pop loop
  `0x80161960..994`.
- `0x801619B0` `fn_801619b0`: array/state guard `0x801619D0..9E8`, force
  loop `0x801619F4..1A48`, `extsh` state `0x80161A0C`, cursor bump and
  `+0x0E` clear `0x80161A1C..A2C`, return `lha +0` `0x80161A4C`.
- `0x8016CFD0` `fn_8016cfd0`: two `0x802967B0` predicates
  `0x8016CFE4..D010`, `0x802967E0` + `+0x0c` state `0x8016D014..D030`,
  `1/2` test `0x8016D030..D054`, second lookup and copy `0x802DA6F0`
  `0x8016D058..D078`.

### registry.rs - draw / element helpers and angles

- `0x801685E0` `fn_801685e0`: child cast `0x801685F4..864`, child branch
  `0x80168648..6A4`, element branch `0x801686A8..6F4` (bias `+0x3C`,
  target `+0x20`, tint from `color`).
- `0x80163A90` `fn_80163a90`: query `0x802AD520` `0x80163AAC`, four float
  stores `+0x64..0x70` `0x80163AB0..AD4`, virtual `+0x30` with
  `(this+0x10, this+0x30)` `0x80163AD8..AE4`.
- `0x80163FB0` `fn_80163fb0`: release `0x802B9290` `0x80163FC8`, clear
  `+0x14` `0x80163FD0`.
- `0x8016E8E0` `fn_8016e8e0`: single `b 0x802B9DF0` (`0x4814B510` at
  `0x8016E8E0`), forwarding `r3..r5`.
- `0x8016ED10` `fn_8016ed10`: `lha`/`sth`/`psq_l` unsigned widen
  `0x8016ED38..D44`, cosine `0x80237C40` `0x8016ED4C`, sine
  `0x8016ED6C`, `fneg` `0x8016ED70`, twelve stores `0x8016ED7C..DA8`
  (`cos,0,sin,0, 0,1,0,0, -sin,0,cos,0`).
- `0x8016EE30` `fn_8016ee30`: same conversion `0x8016EE58..E64`,
  `fneg` of sine `0x8016EE90`, stores `0x8016EE9C..EC8`
  (`cos,-sin,0,0, sin,cos,0,0, 0,0,1,0`).

## Notes

- `fn_8023daa0` and `fn_8023d8b0` are exact encoder/decoder twins: the
  exponent occupies bits 22/23 of each packed group and the decoder's
  `rlwinm ..,10,30,31` / `rlwinm ..,12,28,29` / `rlwinm ..,14,26,27` at
  `0x8023D980/988/98C` recover the same three fields.
- `fn_8023f370`/`fn_8023f5a0` read the entry mask from `entry+4` even when
  `entry == 0` (address 4), exactly as the Rust does; not "fixed".
- No versions of `res_palette_table_copy`'s 0x0D stride are left elsewhere in
  bres.rs: the only two occurrences of `0x0D` in the file are now gone from
  that body.
