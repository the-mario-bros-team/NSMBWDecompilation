# Lane AO - `src/ui/lyt.rs` remaining medium/low audit

File: `src/ui/lyt.rs` (main.dol, `work/dol/main.elf`). Scope: the medium/low
bodies not settled by lanes E/U/AD, plus the three bodies whose confidence line
is `high for <part>; medium for <part>` (`fn_80182080`, `fn_8016ecb0`,
`fn_801823e0`). Only `src/ui/lyt.rs` was edited.

At the time of this lane only 9 strict `medium`/`low` bodies were still
unaudited; E/U/AD had taken the rest. All 9 plus the 3 split-confidence bodies
were decoded instruction-by-instruction. Result:

**12 bodies decoded; 2 FIXED (18 edits), 10 CORRECT, 0 UNSURE.**
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### `fn_80180780` - `0x80180780` (material constructor)
- Verdict: FIXED (two independent differences).

(a) Post-C cursor. The C-record copy walks a separate source pointer `r21`
(`0x80180D54 lbz`, `0x80180D74 addi r21,r21,4`) while the cursor used by every
later section (`r24`) is computed once as
`0x40 + raw_a*4 + raw_b*0x14 + raw_c*4` (`0x801808EC-0x80180914`). The Rust
advanced `cursor` inside the copy loop *and* by `raw_c*4`, so every later
optional/D/E/F/23/24 copy read `count_c*4` bytes too far when `count_c != 0`.
Changed the loop to read `resource + cursor + record*4` and leave `cursor`
fixed until the `raw_c*4` step.

(b) F default record. The 16-byte default is assembled byte-wise on the stack:
`0x80181528-0x80181550` (bytes `FF AF 00 61` at `r1+0x1C`, `77 57 00 81` at
`r1+0x20`), then stored at `0x80181598/0x8018159C` with `stw`. The Rust wrote
`0x6100AFFF` / `0x81005777` (the little-endian readings). `write_u32` is
big-endian, so the words must be `0xFFAF0061` / `0x77570081`.

### `fn_801825a0` - `0x801825A0` (material GX state from animation tracks)
- Verdict: FIXED (sixteen differences; all from the same body).

1. Flags table index used `0xAAAB`; the original builds `0xAAABAAAB` at
   `0x801827E0 lis 0xaaab` / `0x801827F8 addi r25,r3,-21845` and calls
   `0x80182830 mulhwu`, i.e. `floor((third-30)/3)`. Changed the multiplier.
2. Matrix-loop bound `>>20 &0xF`; `0x801828D8 rlwinm r0,r0,8,28,31` selects
   bits 24..27 (count_b), not 20..23.
3. `0x4000` presence test; `0x80182A64 rlwinm r0,r8,18,31,31` is bit 14, not
   bit 13 (`0x2000`).
4. Same block's record slots are bits 7 and 8
   (`0x80182A70/0x80182A78`), not 5 and 6.
5. `0x801C8640` nibbles: `0x80182AA8-0x80182AB4` feed `v&3`, `(v>>2)&3`,
   `(v>>4)&3`, `(v>>6)&3`; the Rust shifted by 1/2/3.
6. Long-track record group: `0x80182B88 rlwinm r4,r9,28,29,29` is bit 6; the
   Rust used bit 4.
7. Ten-argument `0x801C7D90` argument order (`0x80182C94-0x80182CD4`): the
   registers are `(index, b12, b15&3, b13&7, (b13>>3)&0xF, b14&7,
   (b14>>3)&7, (b15>>2)&1, (b15>>3)&1, (b15>>4)&3)`. The Rust had the middle
   four rotated and used `&0x1F` for the ninth.
8. `bound = 1` after the long-stage loop (`0x80182D0C li r29,1`); the return
   value depends on it.
9. `material_count == 1` must skip the default-colour stage check:
   `0x80182DC0 b 0x80183014` jumps straight to the bound-stage block. Added a
   `skip_default` flag so the bound block still runs.
10. `material_count > 2` arm: `0x80182EB8` keeps `first` in `r7` for the
    `0x801C82F0` call and `0x80182EE4 mr r7,r31` puts `second` in the 5th
    (`r7`) slot of the `0x801C8330` call. The Rust passed literal `0xF` and
    an extra `7` (six-argument call).
11. Indirect-stage record slots (`0x801830F8-0x80183148`) are bits
    6, 8, 14, 7, 5 plus bits 15..17; the Rust used bits 0..3/8..10.
12. Indirect-stage loop bound: `0x801831D8 rlwinm r0,r0,14,30,31` is bits
    18..19, not 16..17.
13. `small_count`: `0x801831E8 rlwinm r3,r0,17,29,31` is bits 15..17, not
    12..14.
14. Small-stage record slots (`0x8018320C-0x80183244`) are bits
    6, 8, 14, 7, 5; the Rust reused the long-track expression.
15. `0x801C86C0` block test is bit 6 (`0x8018328C rlwinm rc r0,r7,26,31,31`),
    not 5; its record slots are bits 14, 7, 8
    (`0x80183294-0x801832C8`).
16. `0x801C8DC0` block test is bit 5 (`0x80183308 rlwinm rc r0,r3,27,31,31`),
    not 4; its record slots are bits 6, 8, 14, 7
    (`0x80183314-0x8018334C`).

## CORRECT (decoded fully, no change)

### `fn_80190300` - `0x80190300` (wide per-line rectangle accumulator)
- `0x8019032C-0x80190348` clear rect + `fn_80189e00(0,0,writer)`; loop
  `0x80190370 bl 0x8018FF00`; `0x80190378 rlwinm r0,r3,1,0,30` =
  unsigned `consumed*2`; `0x80190384 subf` remaining; union polarity
  `0x8019038C/0x801903A8 bc 4,1` = min and `0x801903C4/0x801903E0 bc 4,0` =
  max (`BO=4` is branch-if-condition-false); loop-back `0x801903F4 bc 12,1`
  = `remaining > 0`. Matches.

### `layout_set_transform` - `0x8016C9E0`
- `0x8016CA0C` position-null test; `0x8016CA20 bl 0x801C0BD0`,
  `0x8016CA2C bl 0x801C04D0`; rotation `0x8016CA38-0x8016CA60` copies
  `rotation[0]/[2]/[4]` to three separate slots and calls `0x8016EF50` with
  `r4/r5/r6` in that order; scale `0x8016CA6C-0x8016CA8C` calls
  `0x801C0C60(matrix, s)` then `0x801C0540(layout, matrix, layout)`. Matches.

### `layout_init` - `0x8016C960`
- virtual `+0x10` (`0x8016C984-0x8016C990`), `0x802E1938(layout+4, name)`
  (`0x8016C994-0x8016C99C`), `stw id,0x24(layout)` (`0x8016C9A0`), virtual
  `+0x0C` (`0x8016C9A4-0x8016C9B4`). Matches.

### `fn_801819c0` - `0x801819C0` (animation work-buffer rebuild)
- Need buffer OR of eleven `cmpl`/`bc 12,0` tests `0x80181A10-0x80181A88`
  (masks 28,24,20,9,14,15,18,8,7,6,5 all verified). Free path
  `0x80181A8C-0x80181AC0` (heap free, `&0x1F` clears). Size
  `0x80181AC4-0x80181B04`: `(c7&0xFF)<<4 + (c4&0xFF)<<5 + (c10+c5)*0x14 +
  (c14+c12+c9+c6+c13+c8+c11)*4`. Packed write `0x80181B14-0x80181B50`
  (rlwimi fields 28/24/20/18/15/14/9/8/7/6/5). Fill calls with
  `r4=count_a,r5=count_b,r6=count_c,r7=count_f,r8=flag_12,r9=count_e,
  r10=count_d` and stack `flag_25,flag_27,flag_23,flag_24`
  (`0x801809BC-0x801809FC`). `fill_transform_records` writes
  `[0,0,0,1,1]` per 0x14 (`0x802F5E68=0.0`, `0x802F5E6C=1.0` verified in the
  ELF) with the same 8-record batch + tail. All matches; verified the four
  later sections' base offsets and the `0x801C7100`/`0x8017F250` calls.

### `fn_80188df0` - `0x80188DF0` (default font GX state)
- Cache words `0x80188E18/0x80188E1C`; colour test
  `0x80188E20-0x80188E38` (`first==0 && second==0xFFFFFFFF`); colour path
  `0x80188E3C-0x80188E54` calls `0x8018A100(&first,&second)`. Texture path
  `0x80188E5C` and format dispatch `0x80188E78-0x80188E98`: 4..6 ->
  `0x80189240`, 0..1 -> `0x80188E9C`, 2..3 -> `0x8018909C`, else ->
  `0x801893E4`. All four arms match `gx_font_state_prefix`,
  `0x801C8250`/the four TEV calls and `gx_font_state_tail`; the 0..1 arm
  inserts `0x801C82F0/8330/8370/83D0` and no `0x801C8250`
  (`0x80188FD4-0x80189024`). Matches.

### `gx_font_state_prefix` / `gx_font_state_tail`
- Verified as the inlined blocks of `fn_80188df0`: lazy init
  `0x80188E9C-0x80188EB0`, selector/`0x801C8920` `0x80188EB4-0x80188ED8`,
  then `0x801C8640(0,0,1,2,3)`, `0x801C8700(0,0x11,0)`,
  `0x801C6AC0(1)`, `0x801C6AF0(4,...)`/`(5,...)`, `0x801C4A20(1)`,
  `0x801C47D0(0,1,4,0x3C,0,0x7D)`, `0x801C8110(0)`,
  `0x801C8DC0(1,4,5,0xF)`, `0x801C88F0(1)`, `0x801C8130(0)`,
  `0x801C8600(0,0,0)`, `0x801C8790(0,0,0,4)`. Tail:
  `0x801C40B0` x3, `0x801C4070`, `0x801C37C0(9/0xB/0xD,1)`
  (`0x80189028-0x80189098` etc.). Matches.

### `fn_80182080` - `0x80182080` (start of the texture-pattern section)
- `0x80182088 rlwinm 8,28,31` = bits24..27, `0x80182090 mulli 0x14`,
  `0x8018208C rlwinm 9,23,26` = bits28..31<<5; return
  `base + count*0x14 + count_a*0x20`. Matches.

### `fn_8016ecb0` - `0x8016ECB0` (one-axis rotation concat)
- `lha` zero test `0x8016ECC4-0x8016ECCC`; `lhz` copy to `r1+8`
  `0x8016ECD0-0x8016ECD8`; `0x8016EBF0(r1+0x10, &angle)`
  `0x8016ECE0`; `0x801C0540(transform, matrix, transform)`
  `0x8016ECE4-0x8016ECF0`. Matches.

### `fn_801823e0` - `0x801823E0` (RLMC material-colour byte)
- 16..31 path `0x80182508-0x801825A0`: clamp `srawi`/`andc`
  (`0x80182508-0x80182510`), `extsh`/`cmpi 0xFF` (`0x80182518-0x80182524`),
  index `rlwinm 30,2,31` (`0x8018250C`) and byte stores `+0x3C..+0x3F`.
  4..15 path `0x801824A0-0x80182504`: `index*8 + 0x24/0x26/0x28/0x2A`,
  `sth` with no clamp. 0..3 path `0x801823F8-0x8018249C`: `>3` return,
  `+0x50` bit 7 (`0x80182404 rlwinm 25,31,31`), record =
  `buffer + (p>>6&4) + (p>>24&0xF)*0x14 + (p>>18&0x3C) + (p>>23&0x1E0)`
  (`0x80182410-0x8018244C`), byte store at `record + selector&3`. Matches.

## Notes / not changed
- `fn_801825a0` flags-table write keeps a Rust bounds check on
  `flags[scaled]`; the original `stbx` at `0x80182838` is unguarded. For every
  `third` in `30..59` the index is `0..9`, so the guard is inert on valid
  data; removing it would make malformed resources corrupt the host stack.
- `fn_80182080`'s and `fn_801823e0`'s "medium" caveats are semantic names only;
  the instruction streams match.
- Only `src/ui/lyt.rs` was edited. `CONTEXT.md`, docs, layouts, ledger and
  `generated.rs` were left alone. Nothing was committed.
