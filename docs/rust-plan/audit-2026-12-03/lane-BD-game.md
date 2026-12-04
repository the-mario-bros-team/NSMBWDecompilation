# Lane BD — remaining `# Confidence: medium` bodies in `src/game/`

Scope: `src/game/worldmap.rs`, `src/game/bases.rs`, `src/game/bosses.rs`,
`src/game/enemies.rs`, starting from lane AU's leftover list
(`0x80116D20..0x801177B0` grid rebuilders, `0x8010B890`/`0x8010E830`,
`0x8010C200..0x8010F5C0`, `0x80146D00`, `0x8010FA80`, `0x80C55DB0`,
`0x80C54050`), then un-settled medium bodies in the same files.
Bodies already reported by lanes J/AJ/AU were not re-audited. `player.rs`
was not touched.

Decoding: `work/dol/main.elf` for `0x800xxxxx`, `work/rels/elf/d_basesNP.elf`
for `0x8073xxxx`, and `work/rels/elf/d_en_bossNP.elf` for `0x80C5xxxx`.
Each body was walked with `STOP=0`. Branch polarity uses `0x4082 = bc 4,2`
(branch if CR bit false) and `0x4182 = bc 12,2` (branch if true).

Verification: `cargo check --lib` -> `Finished`, 0 errors, 24 warnings
(baseline). Only `src/game/worldmap.rs` was edited.

Counts: 20 bodies — 4 FIXED, 16 CORRECT, 0 UNSURE.

---

## FIXED

### `0x80116D20` `fn_80116d20` — `src/game/worldmap.rs:8590`
Verdict: **FIXED** (missing column in the Z inset).
The Z inset converts `r21` with `xoris r0,r21,0x8000` at `0x80116E3C`, and
`r21` is `index` at the top of the row (`subf r21,r20,r23` at `0x80116DC4`,
`r23 = rows-1`) but is incremented once per column at `0x80116E7C`. The Y
conversion uses the fixed `r24` captured before the column loop
(`0x80116DD0`, `0x80116E04`). The Rust used `inset * index`; now
`inset * (index + column)`. The `0.1` multiply (`0x80116E5C`) and subtract
(`0x80116E60`) are single precision, as kept.

### `0x80117260` `fn_80117260` — `src/game/worldmap.rs:8770`
Verdict: **FIXED** (same missing column).
`0x801172F4` `subfic r25,r24,1` makes `r25 = 1-row` (the row index), and
`0x801173AC` increments it per column; `0x8011736C` converts that running
`r25` for the Z inset. Y uses the fixed `r27` from `0x80117300`. Rust used
`inset * index`; now `inset * (index + column)`.

### `0x80117410` `fn_80117410` — `src/game/worldmap.rs:8829`
Verdict: **FIXED** (same missing column).
`0x801174B4` `subf r21,r31,r23` makes `r21 = count-row`; `0x80117544`
increments it per column and `0x80117530` converts it for the Z inset. Y uses
the fixed `r24` built from `rows-2-row` (`0x801174B0..C0`). Rust used
`inset * index`; now `inset * (index + column)`. Flag `1` is the literal
`0x80117564` store.

### `0x801175D0` `fn_801175d0` — `src/game/worldmap.rs:8891`
Verdict: **FIXED** (same missing column).
`0x80117684` `subf r26,r23,r28` makes `r26 = count-row`; `0x80117744`
increments it per column and `0x80117704` converts it for the Z inset. Y uses
the fixed `r30` built from `rows-2-row` (`0x80117680..94`). Rust used
`inset * index`; now `inset * (index + column)`. The alternating flag is
correct: `0x80117678`/`0x8011767C` extract the sign and the LSB of the row
counter, `0x80117688` xors, `0x80117690` `subf` yields `counter & 1` for a
non-negative counter, and `0x80117710` compares it with `1`.

---

## CORRECT

### `0x80116EF0` `fn_80116ef0` — worldmap
Rows run forward: `mid` = `256 - 0.5*scale` (`0x80116F64`, `0x80116F7C`),
Y = `fadds(mid, fsubs(lift, f32(row)*scale))` (`0x80116FD8..E0`), Z uses
`column+row` (`add r0,r24,r25` at `0x80117000`, conversion at `0x80117008`),
flag `0` on row 0 (`0x80117014`). Rust matches, including the `0.1` inset.

### `0x801170B0` `fn_801170b0` — worldmap
Fixed two-row version of `0x80116EF0`: same `mid`/Y (`0x80117190..98`), Z uses
`column+row` (`0x801171B8`, `0x801171C0`), flag `row == 0` (`0x801171CC`),
loop bound `2` (`0x80117210`). Rust matches.

### `0x801177B0` `fn_801177b0` — worldmap
`middle = (remaining + (remaining&1)) >> 1` (`0x8011786C..84`); the dead
`fadds` loop at `0x80117850` only rewrites a scratch `f1`; base =
`origin - object+0x484` (`0x80117870`); the three class arms store `1`/`2`/`0`
and Y `base`, `base-row*delta`, `base+row*delta` (`0x801178C0..7910`); sentinel
`-8000`/`-7000` by `+0x4E4` (`0x80117934..40`); Z step is `column` on the
middle row and `column+1` otherwise (`0x80117944..98`). Rust matches.

### `0x80146D00` `fn_80146d00` — worldmap
Guards `0x8004DD00`, `0x80056CF0(4)` and `(+0x10D4 & 0x4000)==0`
(`0x80146D24..4C`); `kind==0` or `(+0x10D4 & 0x1800_0000)` selects the full
arm (`0x80146D68..7C`); full arm writes `f30`/`f31` (params) and runs slot
`0x294(0x803762F0,1)`, `0x80127F10`, `0x8005E3B0(+0xEA4,3)`, `+0x1569=4`,
clears bit 0 and `0x80056CB0(0xA7)` (`0x80146D7C..DD8`); short arm writes
`f31` and slot `0x294(0x80376230,2)` (`0x80146DDC..DFC`). Rust matches.

### `0x8010B890` `fn_8010b890` — worldmap
Four globals from `r2-0x5D88/5D84/5D80` and `r2-0x6114`
(`0x8010B8D8..F0`, `0x8010B8BC`), the `r2-0x60FC -> r13-0x53C0` publication
(`0x8010B904`, `0x8010B934`), the bootstrap
`0x802DC780(0,0x8010BF10,0x80374C78)` (`0x8010B8F4`), then eight
`0x80374C90+i*0x40` records copying the rotated nine words
(`0x0C..0x14 = template+0x18/1C/20`, `0x18..0x20 = +0x0C/10/14`,
`0x24..0x2C = +0/4/8`), installing `0x8032269C` and registering
`state-0x10` (`0x8010B910..B9C4`). Rust matches store-for-store.

### `0x8010E830` `fn_8010e830` — worldmap
Guard byte `r13-0x539C` and the two SDA copies into `0x80322880/84`
(`0x8010E844..78`); `0x80374EC8+i*0x40` records with template
`0x80322A18+i*0x24`, vtable `0x80322C94`, handler `0x8010EE80`, descriptor
`state-0x10` (`0x8010E87C..E940`). Rust matches; the name array
(`0x80322B38`, `+0x28`/`+0x2C` strides) is the literal pointer list.

### `0x8010C200` `fn_8010c200` — worldmap (`select_cursor` slot 0)
Guard `+0xD38`; `0x80006BE0(this+0x70,0x80322770)` (`0x8010C234..44`); five
`record_i+0x1C8` owner stores (`0x8010C250..80`); per-record
`+0x14` brlyt `0x80322798`, `0x800C8FB0(r13-0x6488,1)`,
`0x800C90F0(r13-0x6484,r2-0x3488,1)`, root to `+0x2DC`,
`0x800C8E40(0x80322740,roots,4)`, `0x800C8D60(0x8032275C,names,5)`,
clear bit 0 of `node+0xBB`, `0x8010C780`, `+0x150 = 0x0E/0x93`,
`0x800C9380` (`0x8010C284..330`); `+0xD38=1`. Rust matches.

### `0x8010C490` `fn_8010c490` — worldmap (`select_cursor` slot 3)
`0x80006BF0(this+0x70)` gate, then five `0x800C9930(record)` calls with the
`0x264` stride, both zero exits and the final `1` (`0x8010C4A8..F0`).
Rust matches; the residual is the `w286_release_layout` model.

### `0x8010F4E0` `fn_8010f4e0` — worldmap (`cursor` slot 0)
`0x80006BE0(this+0x70,0x80322ED0)` (`0x8010F4F4..508`); eight `0x98`-byte
records: layout to `+0x1C8`, brlyt from `0x80322EB0+4*i` via slot `0x14`,
`+0x150=0x99`, slot `0x10` (`0x8010F534..580`); then `0x8010F7A0(this,0)`,
`r13-0x5398 = this`, `+0x608=0` (`0x8010F584..59C`). Rust matches.

### `0x8010F5C0` `fn_8010f5c0` — worldmap (`cursor` slot 3)
`0x80006BF0(this+0x70)` gate, then `r13-0x5398 = 0` and `1`
(`0x8010F5D0..5EC`). Rust matches.

### `0x8010FA80` `fn_8010fa80` — worldmap (coin collect)
Slot `+0x6C` of `owner+0x60`, `lbz`+`extsb` of the result
(`0x8010FA9C..FAB4`); `0x80060250`, `0x80060690(100)`, `0x80069530`
(`0x8010FAB8..CC`); `r13-0x5920`; `0x8006A4B0(r1+8,this+0xAC)`;
`0x80198C30(owner,0x237,point,value)`; `0x80162510(this)`; return 1
(`0x8010FAD0..F04`). Rust matches, including the signed byte widening.

### `0x80C55DB0` `fn_80c55db0` — bosses
vtable `0x80C6C820` at `+4`, owner at `+8`, zero floats
`+0x0C/10/14/24/28/2C`, zero words `+0x70/74/78`, three `0x80C508A0`
sub-objects, `9999.0` at `+0x190`, two `0x802DC9A0(+0x1BC/+0x21C, ... 0xC,8)`
and the two `0x80C508F0` interval setups (`0x80C55DE4..F04`). Rust matches
every offset, source address and argument.

### `0x80C54050` `fn_80c54050` — bosses
Six copies to `+0x128..+0x13C`; `enabled==0 || from.z==to.z`
(`0x80C540B8..C8`); reset triples at `0x80C540D0` and `0x80C540F8`; mode
`5`/`4` gates against `+0x2C` (`0x80C5411C..150`); point equality
(`0x80C54154..190`) selects the `+0x140=1` or vtable `+0x24` verdict
(`0x80C54194..BC`); six zero stores and `0x800FA1D0(from)`
(`0x80C541C8..208`); the `+0x44`/`+0x2C` Z fallback (`0x80C54214..3C`);
the second equality test drives `dx` (`0x80C54240..7C`); `0x801C14C0` length
and the three `+0x10C..114` accumulations (`0x80C542DC..380`). Rust matches;
the second equality test uses the same polarity as the first (`r0==1` means
same point here), so the `same_point` selection is correct.

### `0x8073FAA0` `fn_8073faa0` — bases
Tile loop `+0x480..+0x680` stride `0x20`; `0x800DF860(tile,0x40,0x200,1,
0x200,0,0x40,8,0x20)`; `+0x14/+0x18 = 0.0` (`0x807CDFC0`), `+0x1C=0`,
`+0x1D=0xFF` (`0x8073FAE0..B18`). Rust matches.

### `0x8073FB90` `fn_8073fb90` — bases
Lane records `+0x450`, tiles `+0x480..+0x680`; lane `<4` and `+0x0A != +0x0B`
(`0x8073FBD8..BF4`); first free tile gets `+0x1C=1`, `+0x1D=lane`; the Y
coordinate is `fctiwz(record[+4]*128.0 + 0.0)` (`0x8073FC14..20`), sign test of
the 16-bit truncation (`0x8073FC2C`), `+/-0x40` bias and `extsh`
(`0x8073FC30..40`); `0x800DF860(...,lha record+8,y,8,0x20)`
(`0x8073FC48..64`); both `+0x14/+0x18` get the record's leading float word
(`0x8073FC68..70`). The Rust `i16` wrapping `+/-0x40` is the same ring
operation as the listing's 32-bit add followed by `extsh`.

### `0x8073FCE0` `fn_8073fce0` — bases
Occupied-byte guard (`0x8073FD00..08`); lane `<4` clamps `+0x14` by `2.0`
toward the lane record at `+0x450` (`0x8073FD20..54`); other lanes subtract
`2.0` and, below `0.0`, copy the `0x14` bytes as eight `lha`/`sth` pairs plus
one `lwz`/`stw` into `+0x43C` and clear `+0x1C` (`0x8073FD5C..DB0`); the new
value is stored at `+0x14` in both cases (`0x8073FDB4`). Rust matches; the
`read_u32/write_u32` five-word copy is bit-identical to the listing's mix of
sign-extended halfword and word copies.

---

## Notes

- In `0x801175D0` the flag expression is *not* a mod-4 test: `rlwinm` with
  `SH=1,MB=ME=31` extracts the **sign** bit (the LSB of `x<<1` is the MSB of
  `x`), so `r3` is 0 for the non-negative row counter, `r0` is `counter&1`,
  and `subf r25,r3,r0` yields `counter&1`; the existing `counter & 1` is right.
- The four grid fixes all come from the same compiler shape: the row index is
  copied into a second register before the column loop (for Y) and the same
  register is then incremented per column (for Z), so Z is
  `row_index + column`, not `row_index`.
- No body in `bases.rs`/`bosses.rs`/`enemies.rs` needed a `GuestLocal`,
  PMF `r12`, pointer-global reload or argument-register change.
