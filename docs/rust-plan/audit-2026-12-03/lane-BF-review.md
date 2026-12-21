# Lane BF - independent review of lane AO (`src/ui/lyt.rs`)

Target: commit `ac24f61` ("lyt audit lane AO ... 18 edits").
Diff reviewed: `git show ac24f61 -- src/ui/lyt.rs` (61 insertions / 63 deletions, 18 hunks).
Listing: `work/dol/main.elf` via `tools/disasm-ppc.js` (`LEN=900`, `STOP=0`),
`fn_80180780` = `0x80180780..0x80181900`, `fn_801825A0` = `0x801825A0..0x801833B0`.

Result: **all 18 edits are CORRECT. No code changed** (nothing disprovable).
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## fn_80180780 (2 edits)

### B/C cursor copy loop - CORRECT
- `0x801808F0` `mulli r4,r6,20` (raw_b<<4 -> *0x14), `0x80180900` `r22 = r16+r24`,
  `0x80180908` `r24 += raw_b*0x14`, `0x80180910` `r21 = r16+r24`,
  `0x80180914` `r24 += raw_c*4` (rlwinm 26,26,29) prove the fixed source base
  `raw_a*4+0x40+raw_b*0x14`; `r24` is the post-section resource cursor.
- `0x80180D54..0x80180D7C`: loop copies 4 bytes to `r3` (dst_c = buffer+a+b,
  set at `0x80180C14`) and advances only `r21` and `r3`, never `r24`.
- `0x80180D80..0x80180D8C`: bound `rlwinm r0,r0,12,28,31` = `(packed50>>20)&0xF`.
- Rust `read_u32(resource + cursor + record*4)` without moving `cursor`, then
  `cursor += raw_c*4`, matches the two independent pointers exactly.

### F-record fill words - CORRECT
- Template at `0x80181528..0x80181574`: bytes `18..1B = FF 04 FF 00`,
  `1C..1F = FF AF 00 61`, `20..23 = 77 57 00 81`, `24..27 = 0`.
- Stores at `0x80181588..0x801815A0` (and the 4x unrolled copies) emit words
  `0xFF04FF00`, `0xFFAF0061`, `0x77570081`, `0` at +0/+4/+8/+0xC.
- Rust `0xFFAF_0061` / `0x7757_0081` are the big-endian equivalents; the old
  `0x6100_AFFF` / `0x8100_5777` were byte-reversed.

## fn_801825A0 (16 edits)

3. **Divisor** - `0x801827E0` `lis r3,0xaaab` + `0x801827F8` `addi r25,r3,-21845`
   = `0xAAAAAAAB` (== `0xAAABAAAB`); `0x80182830` `mulhwu`, `0x80182834`
   `rlwinm ...,31,1,31` = `>>32 >>1`. CORRECT.
4. **Matrix loop bound** - `0x801828D8` `rlwinm r0,r0,8,28,31` = `(packed50>>24)&0xF`. CORRECT.
5. **Gate 0x4000** - `0x80182A64` `rlwinm rc r0,r8,18,31,31` tests bit 14. CORRECT.
6. **Record for (5)** - `0x80182A70` bit7, `0x80182A78` bit8, `0x80182A8C` sum,
   `0x80182A9C` dest = `buffer+a+b+c+(bit7+bit8)*4`. CORRECT.
7. **GX nibbles** - `0x80182AA8` `v&3`, `0x80182AAC` `(v>>2)&3`, `0x80182AB0`
   `(v>>4)&3`, `0x80182AB4` `(v>>6)&3`, `0x80182AB8` `bl 0x801C8640`. CORRECT.
8. **Indirect record** - `0x801830F8..0x80183148`: bits 6,8,14,7,5 (four
   `rlwinm ...,29,29` + one `20,29,29`) plus `rlwinm 19,27,29` = bits 15..17
   (`(x>>13)&0x1C`). Rust terms match one-for-one. CORRECT.
9. **Indirect loop bound** - `0x801831D8` `rlwinm 14,30,31` = `(packed50>>18)&3`. CORRECT.
10. **Long-arm bound** - `0x80182D0C` `li r29,1` then `b 0x801830E0`. CORRECT.
11. **skip_default (material_count==1)** - `0x80182DC0` branch to `0x80183014`
    (bound block), bypassing the default-colour test at `0x80182F30`. CORRECT.
12. **FN_801C82F0 5th arg = first** - `0x80182EB0/EB4/EB8` produce 15 for
    index 0 else 0 in `r7`; `0x80182ED0..EDC` calls `(stage,15,8,14,first)`. CORRECT.
13. **FN_801C8330 becomes call5** - `0x80182EE0..EF4` sets r3..r7 =
    `(stage,7,4,6,second)` and calls; only 5 register args. CORRECT.
14. **0x801C7D90 order** - `0x80182C94..CD4`: r3=index, r4=b12, r5=b15&3,
    r6=b13&7, r7=(b13>>3)&0xF scale, r8=b14&7, r9=(b14>>3)&7,
    r10=(b15>>2)&1, stack 0x8=(b15>>3)&1, stack 0xC=(b15>>4)&3. Rust order
    identical; the old `&0x1F` on the 9th arg is now `&1`. CORRECT.
15. **small_count** - `0x801831E8` `rlwinm 17,29,31` = `(packed50>>15)&7`. CORRECT.
16. **Small record** - `0x80183208..0x80183248`: `b_size` then `+c+a` then the
    bits 6,8,14,7,5; Rust drops the old bogus `(>>18&3)+(>>24&0xF)` and uses
    `b*0x14` + the five bits. CORRECT.
17. **Gate 0x40** - `0x8018328C` `rlwinm 26,31,31` tests bit 6; record
    `0x80183294..0x801832C8` bits 14,7,8; five args `(v&0xF, b2, b1, (v>>4)&0xF, b3)
    at `0x801832CC..E4`. CORRECT.
18. **Gate 0x20** - `0x80183308` `rlwinm 27,31,31` tests bit 5; record
    `0x80183310..0x8018334C` bits 6,8,14,7; args `(b0,b1,b2,b3)` at
    `0x80183350..360`. CORRECT.

Also checked (unchanged, still correct): material arms 0/2/general at
`0x80182D20..0x80182F2C`, default-colour test `0x80182F30..0x80182FC4`, bound
block `0x80183014..0x80183064`, final loop `0x80183068..0x801830DC`, return
predicate `0x8018337C..0x80183394`.

## Observation outside the diff (not edited, lane scope)

`fn_801825a0` counts E from `(descriptor>>15)&7` in Rust, but the call site
`0x80180994` extracts only 2 bits (`rlwinm 17,29,31`) -> `&3`, while the cursor
advance `0x8018148C` (`rlwinm 19,27,29`) really is 3 bits. Pre-existing, not
part of the 18 edits; left alone per "correct only a disprovable diff".

## Verification

- Raw-word cross-checks done for `0x801828D8` (5400473E), `0x80182A64` (550097FF),
  `0x8018328C` (54E0D7FF), `0x80183308` (5460DFFF).
- `cargo check --lib`: 0 errors, 24 warnings.
- No files edited; no commits.
