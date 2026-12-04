# Lane AV - leftover `medium`/`low` bodies in `game/stage.rs` + `boot/init_tables.rs`

Sources: `work/dol/main.elf` (main.dol). Verify: `cargo check --lib` -> exit 0,
0 errors, 24 warnings (baseline).

Legend: FIXED = Rust changed to match the listing; CORRECT = decoded and equal.
`bc` polarities: BO=12 branches on the CR bit being true, BO=4 on it being false;
CR0 bits are LT=0, GT=1, EQ=2. Counts: **8 FIXED, 11 CORRECT, 0 UNSURE**
(15 stage + 4 init_tables).

---

## `src/game/stage.rs`

### `bg_scene_edge_snap` - FIXED (`0x80080900..0x80080D00`)
- `0x8008091C lwz r0,0(r3)` tests the **first** argument for null, and
  `0x80080948 lfs f2,8(r4)` reads the point from the **second**; `0x80080950/58
  lfs 0x5C/0x58(r3)` and `0x80080960 lfs 0x90(r3)` are the area descriptor.
  The Rust signature had `(point, area, ..)`, i.e. the two registers inverted.
  Swapped the declarations to `(area, point, ..)` (there are no callers yet).
- Mode-1 angle: `0x80080A80 addis r3,r3,0x1` + `0x80080A84 addi r0,r3,-0x8000`
  is `angle + 0x8000`, not `angle - 0x8000` (the other arm is
  `0x80080CB0 addi r0,r3,0x4000`). Changed `- 0x8000` to `+ 0x8000`.
- Everything else matched (`0x802394E0`, the quad corner copies at
  `0x80080AC4..0x80080AEC`, `0x802390D0`, the `0x80080C70..0x80080CB4` tail).

### `stage_effect_screen_matrix` - CORRECT (`0x80094660..0x800948E8`)
- No scene: `0x800947E4..0x80094854` builds the four extents
  (`half*height`, `-half*height`, `-half*width`, `half*width`) and the four
  half constants; `0x801C10D0` then writes the twelve words copied at
  `0x80094780..0x800947DC`.
- Scene: `0x800946B0` calls the `0x800B54B0` thunk to `0x801DD1D0`; the inset
  arm (`0x800946C0..0x800946E4`) and the letterbox arm
  (`0x800946EC..0x80094764`) match, including the `quad[3]*scale_x` multiplier
  (`0x80094734` reloads `quad[3]`, then `0x80094748 fmuls f4,f2,f1`).

### `fn_80078860` - CORRECT (`0x80078860..0x80078998`)
- Jump table `0x8030F42C` (24 words) was read and every kind mapped:
  1 -> `-0x733C` (19/14), 2 -> `-0x7334`, 3 -> `-0x7330`, 4 -> `-0x7368 /
  [this+0x90028]`, 5..0x17 exactly as the arms write; kind 0 is the shared
  tail (`0x80078984`) and >0x17 is rejected at `0x80078870`.
- Tail `0x80078984..0x80078998` is `fsubs`, `fmuls`, `fadds`; the Rust f32 add
  and single rounding reproduce it.

### `fn_800c9680` - FIXED (`0x800C9680..0x800C992C`)
- **Cause:** multiply association. `0x800C9804 fmuls f2,f4,f5` is
  `f_4c * width`, then `0x800C9814 fmuls f29,f1,f2` is `f_98 * (...)`;
  likewise `0x800C980C`/`0x800C981C` give `f_98 * (f_50 * height)`. The body
  was `f_98 * f_4c * width` / `f_98 * f_50 * height` (left-associative).
  Parenthesised both. `dh` (`0x800C97FC` then `0x800C982C`) already had the
  right order.
- The `0x801C9CD0` argument mapping (`r3..r6` = the four stack words
  `local_14/local_10/local_0C/local_08`) matches the Rust pointer order, and
  the x/y term order at `0x800C98C0..0x800C98E4` matches.

### `fn_800cab30` - CORRECT (`0x800CAB30..0x800CACAC`)
- `0x800CAB6C xoris` + `0x800CAB7C` bias `0x4330000080000000` is the signed
  count conversion; `0x800CABC0/BC4` is `(count+1)&0xffff`;
  `0x800CAC24..0x800CAC58` is the cos/sin pair with `attribute + attribute*cos`
  and `angle += step` after the second call, exactly as written.

### `fn_80073290` - FIXED (`0x80073290..0x80073668`)
- **Cause:** the four kind-0 bounds used inclusive compares; the listing is
  strict. `0x800733D4..D8` (`cror 2,0,2`) branches away unless
  `point.z < [entry+0x64]`; `0x800733E4..E8` (`cror 2,1,2`) unless
  `point.z > [entry+0x74]`; `0x800733FC..400` unless
  `point.x < bias+[entry+0x70]`; `0x80073414..418` unless
  `point.y > bias+[entry+0x60]`. Changed the four `<=`/`>=` forms to the strict
  forms.
- The circle arm (`0x800732DC..0x800733B8`), the slope table
  (`0x800734AC..0x80073530`) and the final interpolation
  (`0x800735B0..0x80073630`) were re-checked and match.

### `fn_800963b0` - CORRECT (`0x800963B0..0x8009645C`)
- `0x800963B8` uses `r2-0x6EE0`; `0x800963E4..F4` is the signed byte->f32
  conversion; `0x80096404..44` builds the layer byte from `0x8042BB18` and the
  three sums; the `0x800709C0` call at `0x80096448` gets
  `(this+0x38F, layer, 0x819, +0xAC+0xD0, +0xB0+0xD4)`.

### `fn_80081960` - FIXED (`0x80081960..0x80081AA8`)
- **Cause:** the epilogue `0x802DCDC0` is `_restgpr_27` (restores
  `r27..r31`, then `blr`), so it preserves the two result words in `r3`/`r4`.
  Every arm sets `r4` (`li r4,0/4/3`) and the no-match path restores the old
  handle (`0x80081A8C mr r4,r27`). The Rust returned only `new_status`.
  Changed the return to `u64` and returned `(new_status << 32) | new_id`.
- All branch targets and the `0x800D87D0`/`0x800D87B0`/`0x80078510` order
  (`0x80081984..0x80081AA8`) were re-checked and match.

### `fn_80082be0` - CORRECT (`0x80082BE0..0x80082ECC`)
- Entry mapping `r3=desc, r4=mode, r6=block, r7=columns, r8=rows, r9=tiles,
  r10=offset_x, stack=offset_y` matches the signature; the layer mode is
  `lha 0x9C8(r31)` with `r31=camera+0x90000`.
- All four index forms (`0x80082D44..0x80082E10`) match, including the
  `divwu` remainder and the `0x4E/0x10E/0x1CA` offsets. `0x8010AA60` is a thunk
  to `0x8010A6C0`, so the call target is equivalent.
- Limitation (unchanged): for a layer mode outside 0..3 the listing leaves the
  tile in stale `r25`; the Rust uses `raw = 0`. The reachable modes are 0..3.

### `fn_80082ed0` - CORRECT (`0x80082ED0..0x80083374`)
- Entry map (`f1=x`, `f2=z`, `r3=desc`, `r4=mode`, `r5=matrix`;
  `0x80082F4C lfs scene+0x44`, `0x80082F58 fsubs`) matches; the four GX state
  calls at `0x80082F60..0x80082FA8` match.
- Node filter: `0x80082FF0..0x80083020` is the mode-0 band and
  `0x80083000..0x80083014` the stripe/tile test; the four kind arms
  (`0x80083070`, `0x800830F0`, `0x80083194`, `0x80083270`) match, including
  the kind-3 variant table at `0x800831C8..0x800831F0` and the two
  `0x8010AA80`/`0x8010AA70` thunks.
- Limitation (unchanged): `0x80014690`/`0x80014710` are read as `f64` because
  the listing only shows `f1`; the doc records this.

### `fn_80083fc0` - CORRECT (`0x80083FC0..0x80084680`)
- Three scans: `0x80083FF8..0x80084020` (low bit clear / `0xFE`),
  `0x80084030..0x80084058` (low bit set / `0xFE`), `0x80084068..0x8008407C`
  (`0xFE`); the `first==second==end` test is `0x80084080..0x80084090`.
- Negative path `0x8008409C..0x800842C0`, positive path
  `0x800842C8..0x800844E4`, and the `first!=second` path
  `0x800844E8..0x80084664` were compared loop by loop (emit, cursor +/-
  1 in `+0xC0C`, the `probe`/wrap resets and the `0x80083EC0`/`0x80083E20`/
  `0x80086B20` triple) and match; `0x80084668 stw r31,0(coord)` matches.

### `fn_800883e0` - FIXED (`0x800883E0..0x8008896C`)
- **Cause 1:** `0x8008842C fctiwz f0,f1` + `0x80088444 lwz r26,0x8C(r1)` takes
  the low word of the signed `fctiwz` result; `as u32` in Rust saturates a
  negative double to 0. Changed to `as i32 as u32`.
- **Cause 2:** the epilogue `0x802DCD94` is `_restgpr_16` (preserves `r3`), and
  the two exits explicitly set `r3` (`0x800884C8 li r3,0`,
  `0x80088948/50` set 0/1 from `tile_kind != 0x0F`). The Rust was `-> ()`.
  Changed to `-> u32` and returned `result`.
- Re-checked: the spawn record at `0x80088494..0x800884C4`, the tile/kind
  lookups (`0x80077610`, `0x80088210`), the `0x8005F900`/`+0xE0` chain, the
  `0x80088100` probe, the kind-1/2/3 arms, the packed word at
  `0x800888D4..0x80088938` and the `0x80064610` submission.

### `fn_8008a090` - CORRECT (`0x8008A090..0x8008A228`)
- Entry `r3=dest` (`0x8008A0BC`), `f1=fovy` (`0x8008A0B4 fmr f29,f1`), `r4`
  unused. Block bases: `b=r1+0xB8`, `a=r1+8`, `c=r1+0x48`.
- `0x8008A104/120` fill `b+0x64..+0x78`; `0x8008A148..15C` fill
  `a+4..a+0xC` and `b+0x7C..+0x84`; the `0x802BF930`, `0x802BEA00`,
  `0x802BFDA0`, `0x802BFE10`, `0x80164B20`, `0x802BFE90`, `0x802BE880`
  sequence, the four `0x800890E0` reads (`+0x30/+0x2C/+0x28/+0x24`) and the
  final `0x80253D00`/`0x802541F0`/`0x802540B0`/`0x801C0540` calls all match.

### `fn_800bef00` - FIXED (`0x800BEF00..0x800BF3xx`)
- **Cause 1:** `0x800BF0B0 lfs f0,0x3C(r1)` reloads the height (the slot set
  at `0x800BEFDC`) before `0x800BF0BC fsubs f1,f0,f1`, so
  `size_y = height - (pitch + pitch*columns_f)`, not `-pitch`. Fixed
  `lower_y`.
- **Cause 2:** the five size accumulations were left-associative in Rust but
  the listing is `pitch + (pitch + pitch*rows_f)`:
  `0x800BEF9C/AC/BC` (initial), `0x800BF0B4` (cell 2 x), `0x800BF170`
  (post-cell-3), `0x800BF1E4` (post-cell-4), `0x800BF2C4` (cell 6), and
  `0x800BF37C..0x800BF39C` (post-cell-7). Parenthesised all five.
- Re-checked the nine `+0x6C/+0xF0/.../+0x48C` six-word cells, the five
  `0x800BE7B0` translations with the `0x802F0E4C + variant*0x58` mirror bytes
  (`0x800BF020/F048/F114/F13C/F228/F250`), and the `+0x228C` guard.

### `fn_800a37f0` - CORRECT (`0x800A37F0..0x800A3AB4`)
- `0x8016A1A0(this+0x544,0)` + `0x80168180` block, the axis copies
  `0x800A3830/38/3C` (`+0x5C/+0x6C/+0x7C`), the normaliser `0x80170980`, the
  three negations, the descriptor `0x600/0/`(+0x104)`, the `+0x2FC`/`+0x300`
  virtual scale, the `0.2 * (|+0x740|/30.0)` blend and the `0.02` threshold all
  match. The `+0x790` toggle at `0x800A3A1C..0x800A3A34` is `(index+1)&1`; the
  two `+0xB0` submissions and the final `+0x2C(blend,3)` match.

---

## `src/boot/init_tables.rs`

### `fn_8001d2c0` - FIXED (`0x8001D2C0..0x8001D680`)
- **Cause 1:** `0x8001D360 lwz r12,r2-0x60FC` + `stw r12,r13-0x5A30`
  (`0x80429C50`) is a store the Rust omitted. Added it after the
  `0x802DC780` registry call (same order as the listing).
- **Cause 2:** the nine-word copy is rotated: `0x8001D328..D3D4` reads the
  blocks `SRC+0x178`, `SRC+0x16C`, `SRC+0x160` and stores them at
  `state+0x0C..0x2C` in that order (the same pattern repeats at
  `0x8001D408..D4C4`, `0x8001D4DC..D598`, `0x8001D5B0..D664`). The shared
  `w229b_build_state` copies linearly. Added
  `w229b_build_state_reversed_groups` (reads source words
  `6,7,8,3,4,5,0,1,2`) and used it here.

### `fn_80028150` - CORRECT (`0x80028150..0x800281C0`)
- `0x80028160/68/6C/70/74` load the five SDA floats from
  `-0x7D1C/-0x7CF8/-0x7CEC/-0x7CE8/-0x7D0C`; the eight `stfs` at
  `0x80028180..0x800281B4` write `{f4,f3,f3,f2}` and `{f4,f1,f3,f0}` exactly.

### `fn_8024da70` - FIXED (`0x8024DA70..0x8024DCE0`)
- **Cause:** `0x8024DB0C li r0,251` + `0x8024DB84 mtspr ctr,r0` +
  `0x8024DB98 bdnz` writes **251** records; the Rust used 252. The 252nd
  write would land on the `0x8024DB9C/DBA8` zero/sentinel (`base+0xA40=0`,
  `base+0xA44=-1`) and be overwritten, so the fix is behaviour-preserving but
  matches the listing. Changed the loop bound to 251 and corrected the four
  "252 records" doc mentions.
- Everything else matched: the header words at `0x8024DB5C..DB80`, the
  `0x8025F2B0`/`0x8025F2C0` 32-element loop, the `0x8025F6D0`/`0x802DC9A0`
  setup, the `0x8024B610` call and the `0x803E4428` vtable object.

### `fn_802bb000` - CORRECT (`0x802BB000..0x802BB028`)
- `0x802BB010 rlwinm 30,2,31` is `clock>>2`; `0x802BB014 mulhwu` by
  `0x431BDE83`; `0x802BB018 rlwinm 17,15,31` = `>>15 & 0x1FFFF`;
  `0x802BB01C mulli 300`; `0x802BB020 rlwinm 29,3,31` = `>>3`. The Rust
  `((ticks * 0x431BDE83) >> 47) & 0x1FFFF`, `*300`, `>>3` is equal.

---

## Notes / limitations left in place
- `fn_80082be0`: invalid `+0x909C8` modes use stale `r25` in the original; the
  Rust uses 0. Reachable modes 0..3 were verified.
- `fn_80082ed0`: `0x80014690`/`0x80014710` return `f1`; the Rust reads them as
  `f64` (pre-existing, documented assumption).
- `fn_80078860`: all 23 jump-table targets were cross-checked against the table
  words at `0x8030F42C`; no difference.

## Verify
```
cargo check --lib   # exit 0, 0 errors, 24 warnings
```
