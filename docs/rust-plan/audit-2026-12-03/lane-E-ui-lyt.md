# Lane E - `src/ui/lyt.rs` medium-confidence audit

File audited: `src/ui/lyt.rs` (main.dol, `work/dol/main.elf`).
Scope: `# Confidence: medium` bodies, picked for risk (NW4R varargs,
virtual calls, struct-by-value, integer/float conversions and packed bit
arithmetic). Only listing-proven differences were edited. No other file was
touched.

Result: **35 bodies decoded; 10 FIXED, 25 CORRECT, 0 UNSURE.**
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### `fn_8017f450` - `0x8017F450` (Group constructor)
- Verdict: FIXED. The 16-byte resource copy at `0x8017F4A8` is
  `bl 0x80004364`, i.e. `memcpy(dst, src, 16)`, not `strncpy`.
- The Rust called `FN_802E19F8_STRNCPY`, which stops at an embedded NUL and
  zero-fills; `memcpy` copies all 16 bytes. Replaced with
  `FN_80004364_MEMCPY` (already defined in this file, line ~3383).
- Proof: `0x8017F4A4 addi r3,r3,0x18`; `0x8017F490 addi r4,r4,8`;
  `0x8017F488 li r5,16`; `0x8017F4A8 bl 0x80004364`.

### `fn_80189b50` - `0x80189B50` (horizontal advance)
- Verdict: FIXED. The font virtual `+0x0C` result in `r3` is converted with
  the **signed** `xoris 0x8000` + `2^52 + 2^31` idiom, then `fmuls` by
  `[record+0x24]`.
- Rust used `call1(..) as f32` (unsigned), which turns a negative metric into
  a large positive float. Changed to `as i32 as f32`.
- Proof: `0x80189B78 xoris r3,r3,0x8000`; `0x80189B7C lis r0,0x4330`;
  `0x80189B88 lfd r2,0x5f08` (ELF `0x4330000080000000`);
  `0x80189BC0 fmuls f1,f0,f1`; `0x80189B90 lfs f0,0x24(r31)`.

### `fn_80189bc0` - `0x80189BC0` (vertical advance)
- Verdict: FIXED. Same signed conversion, `+0x10` slot, `[record+0x28]`.
- Proof: `0x80189BE8 xoris r3,r3,0x8000`; `0x80189BF8 lfd r2,0x5f08`;
  `0x80189C14 fmuls f1,f0,f1`; `0x80189C00 lfs f0,0x28(r31)`.

### `fn_80189c30` - `0x80189C30` (third metric)
- Verdict: FIXED. Same signed conversion, virtual `+0x14`.
- Proof: `0x80189C58 xoris r3,r3,0x8000`; `0x80189C68 lfd r2,0x5f08`;
  `0x80189C84 fmuls f1,f0,f1`; `0x80189C70 lfs f0,0x28(r31)`.

### `fn_80189a80` - `0x80189A80` (install font scales)
- Verdict: FIXED. Both virtual size results (`+0x10` then `+0x0C`) are
  converted with the signed idiom before the `fdivs`.
- Proof: `0x80189AC8 xoris r0,r3,0x8000` and `0x80189AD8 lfd r1,0x5f08`
  (vertical); `0x80189B00 xoris r0,r3,0x8000` and `0x80189B08 lfd r1,0x5f08`
  (horizontal); `0x80189AF4 fdivs f31,f31,f0`; `0x80189B1C fdivs f0,f30,f0`.

### `fn_8018bca0` - `0x8018BCA0` (line height)
- Verdict: FIXED. The virtual `+0x34` metric in `r31` is converted with
  `xoris` + `2^52 + 2^31` at `0x802F5F30`, then `fmuls` by the scale.
- Proof: `0x8018BCE8 xoris r3,r31,0x8000`; `0x8018BCF8 lfd r3,0x5f30`
  (ELF `0x4330000080000000`); `0x8018BD0C fsubs f2,f2,f3`;
  `0x8018BD18 fmuls f1,f2,f1`; `0x8018BD1C fadds f1,f0,f1`.

### `fn_8018e660` - `0x8018E660` (line height, second copy)
- Verdict: FIXED. Byte-for-byte twin of `fn_8018bca0`.
- Proof: `0x8018E6A8 xoris r3,r31,0x8000`; `0x8018E6B8 lfd r3,0x5f30`;
  `0x8018E6CC fsubs f2,f2,f3`; `0x8018E6D8 fmuls f1,f2,f1`.

### `fn_80193740` - `0x80193740` (percent/minute/second product)
- Verdict: FIXED. Operand order in the positive branch is
  `(minute * second) * percent`; the Rust evaluated `(percent * minute) *
  second`, which can differ by one ULP because each `fmuls` rounds to single.
- Proof: `0x8019379C lfsx f1,r5,r0` (minute table);
  `0x801937BC lfsx f0,r4,r0` (second table);
  `0x801937CC fmuls f1,f1,f0` (minute*second);
  `0x801937D8 lfsx f0,r6,r0` (percent table);
  `0x801937DC fmuls f1,f0,f1` (percent * previous).
- Negative branch `0x80193834-0x8019383C` is `second_neg * percent` and was
  already correct.

### `fn_801938c0` - `0x801938C0` (record timing fields)
- Verdict: FIXED. The flag word at window `+0x1C` is masked by
  `rlwinm r0,r0,0,15,13`, i.e. it clears **bit 14** (`0x4000`), then ORs
  `0x00010001`. The Rust used `0xFFFD_FFFF` (clear bit 17).
- Proof: `0x8019392C rlwinm r0,r0,0,15,13`; `0x80193930 stw r0,0x1c(r3)`;
  `0x8019393C oris r0,r0,0x1`; `0x80193940 ori r0,r0,0x1`.
- Doc sentence "clearing bit 17" corrected to "clearing bit 14".

### `fn_80193ff0` - `0x80193FF0` (stream command decoder, `Q` path)
- Verdict: FIXED. The decoded rate at command `+0x14` is stored with `stfs`,
  i.e. the **float bits**. The Rust did `value as i32 as u32`, storing the
  numeric integer, which changes e.g. `0.5f` from `0x3F000000` to `0`.
- Proof: `0x8019417C fdivs f4,f4,f5`; `0x80194180 stfs f4,0x14(r4)`
  (`r4` = command pointer, `0x80194140 stw r5,0xc(r4)`).
- The separate `+0x1C` store remains an integer conversion of the second
  expression (`0x801941A8 bl 0x802dcc4c`, `0x801941AC stw r3,0x1c(r31)`).

## CORRECT (decoded fully, no change)

### `fn_80186950` - `0x80186950` (glyph box)
- Float arithmetic decoded at `0x801869BC-0x80186A40`: `fsubs`/`fadds` order
  matches the Rust expressions exactly; `pair_a` is `r1+8`, `pair_b` is
  `r1+0x10` (`0x80186A2C`, `0x80186A34`, `0x80186A38`, `0x80186A3C`).
  `call6` gets `r3=pair_b`, `r4=pair_a`, `r5=+0xF5`, `r6=+0xF8`,
  `r7=handle`, `r8=id` (`0x80186A18-0x80186A20`, `0x80186A40`). Correct.

### `fn_801835a0` - `0x801835A0` (texture-SRT width/height)
- Count mask `rlwinm r0,r0,4,28,31` (`0x801835C8`), unsigned compare
  `0x801835CC`; index scale `rlwinm r0,r5,5,19,26` (`0x801835E8`); 8-word
  copy `0x801835F0-0x80183634`; `0x801C7160/7200/71E0` calls
  `0x80183638/640/668`. `stfs` writes height to `+4` at `0x80183680` and width
  to `+0` at `0x80183688`. Fallback zero `0x801835D8-0x801835E0`. Correct.

### `fn_80180440` - `0x80180440` (pane matrix)
- Angle `fmuls f1,f0,f1` at `0x8018047C`; sine/cosine calls
  `0x80180488/49C`; `fneg` at `0x801804A4/4C0/E4`; single products
  `0x801804AC-0x80180508`; all 12 stores `0x801804E0-0x80180530`. The Rust
  rounds each op back to `f32`, matching the `fmuls`/`fadds`. Correct.

### `fn_801885b0` - `0x801885B0` (sine table)
- `fabs f2,f1` (`0x801885B4`); reduction `fsubs f2,f2,f0`
  (`0x801885C8`); quantized index/fraction `0x801885DC-0x80188600`; table
  `lfsx` (`0x80188614`), slope `0x8018860C`, `fmuls` `0x80188618`, `fadds`
  `0x8018861C`, sign `fneg` `0x80188624`. Rust rounds each subtraction to
  `f32` exactly as the `fsubs` loop. Correct (Rust `f64` signature is
  value-equivalent because every operand is single-exact).

### `fn_80188630` - `0x80188630` (cosine table)
- Same reduction (`0x80188634-0x80188654`), cosine column `0x80188684`,
  slope `0x80188688`, `fmuls` `0x8018868C`, `fadds` `0x80188690`. Correct.

### `fn_801886a0` - `0x801886A0` (atan2 table)
- Zero test `0x801886B0/B8`; quadrant dispatch `0x801886D0-0x801887B0`
  (all six base/minor/major/subtract cases match the Rust tuples); scaling
  `fdivs` `0x801887BC`, `fmuls *32` `0x801887C8`; index `rlwinm r0,r0,3,0,28`
  at `0x80188834` (`*8` byte offset); table `lfsx` `0x80188844`; add/sub
  `0x80188854`. Correct.

### `fn_8018b470` - `0x8018B470` (cursor from first metric)
- `0x8018B490 lwz r31,0(r4)`, `0x8018B494 lfs f30,8(r4)`;
  `0x8018B49C bl 0x8018bca0`; `0x8018B4A8 bl 0x80189e60`;
  `0x8018B4AC fadds f2,f1,f31`; `0x8018B4B8 bl 0x80189e00`. Correct.

### `fn_8018b9d0` - `0x8018B9D0` (twin with `0x8018E660`)
- `0x8018B9FC bl 0x8018e660`; `0x8018BA08 bl 0x80189e60`;
  `0x8018BA0C fadds`; `0x8018BA18 bl 0x80189e00`. Correct.

### `fn_8018b4e0` - `0x8018B4E0` (whole-step advance)
- `0x8018B50C bl 0x8018bd80`; advance selection `0x8018B520-0x8018B544`
  (`+0x0C` vs `+0x10`); position `0x8018B54C`; step `fmuls f4,f0,f31`
  `0x8018B580`; quotient `fdivs` `0x8018B584`, `fctiwz` `0x8018B588`;
  `whole_steps+1` `0x8018B594`; product/add `0x8018B5A8-0x8018B5AC`; store
  `0x8018B5B0`. Signed step conversion is safe: the body only runs for
  `steps > 0` (`0x8018B514/518`). Correct.

### `fn_8018ba40` - `0x8018BA40`
- Twin: `0x8018BA6C bl 0x8018e740`; same step/quotient sequence
  `0x8018BAA0-0x8018BB0C`. Correct.

### `fn_8018b0d0` - `0x8018B0D0` (key modes 9/10)
- Mode dispatch `0x8018B100/108`; mode 10 `0x8018B11C-0x8018B138`
  (`fadds f2,f1,f31`, return `3`); mode 9 `0x8018B14C` step count,
  `0x8018B160-0x8018B184` advance, `0x8018B1C0-0x8018B1F0` step/quotient,
  return `1`/`0`. Correct.

### `fn_8018b630` - `0x8018B630`
- Twin: `0x8018B67C bl 0x8018e660`; `0x8018B6AC bl 0x8018e740`;
  `0x8018B6C0/6D0/6E0/6EC` accessor selection; `0x8018B720/724`
  `fmuls`/`fdivs`. Correct.

### `fn_80189cc0` - `0x80189CC0` (one glyph advance)
- Vtable `+0x50` call `0x80189CE8-0x80189D00`; glyph bytes loaded with
  `lbz`+`extsb` at `0x80189D10-0x80189D30` (offset `+0x04`) and
  `0x80189D70-0x80189D84`; vertical branch `fsubs` `0x80189D58`,
  `0x80189D64 fmuls`, `0x80189D68 fadds`; horizontal `0x80189DAC/DB0`;
  emit `0x80189DCC`; cursor advance `0x80189DD0-D8`. Correct.

### `fn_80193220` - `0x80193220` (frame timing fields)
- Sentinel test `0x80193254-0x8019325C`; `+0x1C` test `0x80193274-0x8019327C`;
  `obj+0x28` test `0x801932A8-0x801932B0`; high path `0x801932B4-0x801932F0`;
  weight path `0x801932F4-0x80193354` (`fmuls`/`fadds`/`fdivs`); divide-by-3
  `0x80193358-0x80193368`; writes `0x80193370-0x801933AC`;
  `+0x30 < 2` test `0x801933B0-0x801933B8`; second conversion
  `0x801933BC-0x8019348C`; `+0x40` division `0x80193490-0x801934BC`; final
  copies `0x801934C0-0x801934D0`. Constants at `0x802F5F40/48/4C/50`
  verified (`2.0`, `78643200`, `1000`, `78642000`). Correct (call uses thunk
  `0x802E861C` -> `0x802E55A4`).

### `fn_801943e0` - `0x801943E0` (track descriptor)
- `0x801943F8 lhz r7,8(r4)` selector, `0x80194414 lha r0,0xc(r4)` (bits only
  stored by `sth` at `0x80194418`); data `0x80194400-0x80194410`;
  selector 0 sets `1` and calls with `r5=1` (`0x8019442C-0x8019443C`);
  selector 1 reuses `r5` loaded from `desc+0x0A` at `0x80194400`
  (`0x80194444-0x80194448`); final count `0x8019444C-0x80194450`. Correct.

### `fn_801946c0` - `0x801946C0` (unlink window)
- Lock `0x801946D8`; list head `0x801946E4-0x801946EC`; loop
  `0x801946F4-0x80194724` with relink `0x80194704-0x8019471C`; unlock
  `0x80194734`; message teardown `0x80194738-0x8019473C`. Correct.

### `fn_80194760` - `0x80194760` (reset window records)
- Mode dispatch `0x80194774-0x80194798` (1/2 walk, 0/3 append); `+0x04`
  guard `0x8019479C-0x801947A4`; walk `0x801947C0-0x80194830`
  (varint `<<7`, `<<16` duration, state 1); `+0x10 = 0` `0x80194838-0x8019483C`;
  append loop `0x80194844-0x80194884`; mode store `0x80194888`. Correct.

### `fn_80183f40` - `0x80183F40` (pane subtree notify)
- Flag `0x80183F60-0x80183F68`; virtual `+0x18` with `r3=pane`
  `0x80183F6C-0x80183F78`; sentinel list `0x80183F7C lwzu r31,0x14(r30)`;
  node vtable at `link-4` and `+0x14` call `0x80183F84-0x80183F98`;
  compare `0x80183FA0`. Correct.

### `fn_8017f610` - `0x8017F610` (group teardown)
- Sentinel `owner+4` `0x8017F634/638`; loop `0x8017F644-0x8017F694`
  (unlink `0x8017F658`, byte `+0x24` test `0x8017F65C`, child vcall
  `0x8017F668-0x8017F680`, free `0x8017F68C`); header clear `0x8017F6A0`;
  `delete_flag > 0` free `0x8017F6AC-0x8017F6B8`. Correct.

### `fn_8017f980` - `0x8017F980` (layout teardown)
- Vtable `0x8032B238` `0x8017F9AC`; group release `0x8017F9B4-0x8017F9D4`;
  pane `+0xD0` test and vcall `0x8017F9D8-0x8017FA10`; list walk
  `0x8017FA14-0x8017FA68`; header clear `0x8017FA74`; free
  `0x8017FA84-0x8017FA88`. Correct.

### `fn_8017f250` - `0x8017F250` (texture bind)
- Fixup `0x8017F278-0x8017F288`; entry `0x8017F294`; mipmap
  `0x8017F2A4-0x8017F2BC`; palette path stack arg `0x8017F2C4`, `r3..r10`
  fill `0x8017F2CC-0x8017F2E8` (`r10`=mipmap), `bl 0x801c6fa0`; palette
  set `0x8017F2EC-0x8017F2F4`; plain path `0x8017F2FC-0x8017F318`;
  LOD `0x8017F31C-0x8017F370` (`f1=+0x21`, `f2=+0x22`, `f3=+0x1C`,
  `r4=+0x14`, `r5=+0x18`, `r6=0`, `r7=+0x20`, `r8=0`). Correct.

### `fn_80192ae0` - `0x80192AE0` (message constructor)
- Six rebased offsets `0x80192B04-0x80192B4C`; bias `0x80192AE8`,
  half `0x80192AF0`, double `0x80192B10`; `+0x68` `0x80192B5C`;
  `fn_80192d80` `0x80192B60`; cursor `0x80192B64-0x80192B7C`;
  zero-fill inner 4x32 words `0x80192B88-0x80192C0C` and outer 16
  `0x80192C10-0x80192C1C`; list push `0x80192C20-0x80192C4C`. Correct.

### `fn_80192d80` - `0x80192D80` (16 unrolled entries)
- `ctr=2` `0x80192D9C`; per pass eight stores of position/`0x8032D860`/
  `0x8032D6D0` and byte `0x40` `0x80192DA0-0x80192E50`, `r9 += 8` `0x80192DB8`,
  `bdnz` `0x80192E54`. The Rust two-pass loop reproduces `+0x20` word and
  `+8` byte strides. Correct.

### `fn_80192e60` - `0x80192E60` (create/clear window cell)
- Clear test `0x80192E74`, clear body `0x8019304C-0x80193070`; element
  `0x80192E8C-0x80192E9C`; text alloc `0x80192EB4-0x80192ECC`; slot
  `0x80192ED4-0x80192EDC`; record fill `0x80192EE8-0x80192F14`; glyph
  `0x80192F18-0x80192F7C`; 0xFFFF cleanup `0x8019301C-0x80193038`;
  helper sequence `0x80192F9C-0x80193018`; final visibility
  `0x80193004-0x80193014`. Correct.

### `fn_80193850` - `0x80193850` (spacing/count)
- `lhz` of `[obj+0x18]+2` `0x80193860-0x80193868`; unsigned conversion
  `0x8019386C-0x8019387C`; `fdivs` by `32000.0` `0x80193888`;
  difference `0x80193890-0x8019389C`; signed `lha` `0x801938A0`;
  `<<16` mask `0x801938A8`. Correct.

### `fn_8018cc80` - `0x8018CC80` (char printf wrapper)
- Varargs prologue `0x8018CCB8-0x8018CD40`; global buffer `0x80378060`
  load `0x8018CCE4`; `vsnprintf` at `0x8018CD58` with `r4=0x100`
  (`0x8018CD4C`, ELF `0x8032C938 = 0x100`), `r5=format`, `r6=va_list`;
  clone `0x8018CD5C-0x8018CE34`; print `0x8018CE38`; cursor copy
  `0x8018CE40-0x8018CE5C`; release `0x8018CE68`. Correct.

### `fn_8018f640` - `0x8018F640` (wide printf wrapper)
- Twin: `0x8018F6A4 lwz r29,0xffff8068` (`0x80378068`);
  `vsnwprintf` `0x8018F718` with `r4` from `0x8032C93C` (`0x100`);
  print `0x8018F7F8`; cursor copy `0x8018F800-0x8018F81C`;
  release `0x8018F828`. Correct.

### `fn_80185f10` - `0x80185F10` (measure whole string)
- Clear `0x80185F3C-0x80185F68`; first measure `0x80185F74-0x80185F9C`;
  overflow byte at `r1+8` and re-measure with `0x8032B430`/length 1
  `0x80185FA0-0x80185FC8`; cursor `consumed*2` `0x80185FD0-0x80185FDC`;
  union min/min/max/max `0x80185FE0-0x80186044`; loop while `remaining > 0`
  `0x80186044-0x8018604C`. Correct.

## Notes / not changed
- `fn_801885b0`, `fn_80188630`, `fn_801886a0` and `fn_80180440` keep `f64`
  Rust signatures. Every leaf operation in the listing is single-precision
  and the Rust rounds each result back to `f32`, so the values are identical;
  a signature change is not listing-proven.
- `fn_801943e0` reads the selector with `lhz` (`0x801943F8`) but the Rust uses
  `read_i16`; only `== 0`/`== 1` are tested, so the signedness is not
  observable. Left as-is.
- Not examined at instruction level (out of the ~20-body budget):
  `fn_80180780` (4484 B), `fn_80185870`, `fn_8018d540` (988 B),
  `fn_8018dff0`, `fn_8018da40`, `fn_80190420`, `fn_801909f0`.
