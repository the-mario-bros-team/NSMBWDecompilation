# Lane U - `src/ui/lyt.rs` medium-confidence audit (continuation of lane E)

File: `src/ui/lyt.rs` (main.dol, `work/dol/main.elf`). Scope: medium/low bodies
not settled by lane E, chosen for NW4R risk: text-writer character loops,
printf clones, pane/TextBox/Window constructors, animation state, GX state,
count-packed work-buffer arithmetic and int/float conversions.

Result: **25 bodies decoded; 3 FIXED (5 edits), 22 CORRECT, 0 UNSURE.**
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### `fn_8018d540` - `0x8018D540` (measure/draw one char of a line)
- Verdict: FIXED (two independent differences).
- (a) Tag-4 return. The char==4 branch at `0x8018D7D8`/`0x8018D7E0` jumps to
  `0x8018D7E4`, which is `mr r3,r30` (`r30` = the `length` argument, set at
  `0x8018D58C`), then `b 0x8018D8E4` (epilogue). The Rust broke out and
  returned `cursor - text`. Changed to `return length;`.
- (b) Glyph advance rounding. `0x8018D874` `xoris`, `0x8018D884` `fsubs`
  (signed int -> f32), `0x8018D888` `fmuls f0,f0,f29`, `0x8018D88C`
  `fadds f31,f31,f0`. The Rust computed `x += (glyph as i32) as f64 *
  letter_scale` in f64, so the product was never rounded to single before the
  add. Changed to `x = (x as f32 + ((glyph as i32) as f32) * (letter_scale as
  f32)) as f64`.

### `fn_8018ff00` - `0x8018FF00` (wide twin of `fn_8018d540`)
- Verdict: FIXED. Same two differences, same proofs:
  `0x80190198`/`0x801901A0` -> `0x801901A4 mr r3,r30` (`r30` = `length` set at
  `0x8018FF4C`); `0x80190234` `xoris`, `0x80190244` `fsubs`, `0x80190248`
  `fmuls`, `0x8019024C` `fadds`.

### `fn_80185870` - `0x80185870` (width-limited line measure, wide)
- Verdict: FIXED (glyph rounding only). `0x80185B60` `xoris`,
  `0x80185B70` `fsubs`, `0x80185B74` `fmuls f0,f0,f28`, `0x80185B78`
  `fadds f31,f31,f0`; the Rust did the product in f64. Same edit as above.
- The tag-4 path was already correct here: `0x80185AC4` tests `r29 == 4` and
  `0x80185AD0` branches to `0x80185C74` with `r3 = r27` (`r27` = `length`,
  set at `0x801858C8`), matching the existing `finished -> return length`.

## CORRECT

### `fn_801820a0` - `0x801820A0` (indirect-material section start)
- All nine masks match: `0x801820A8 rlwinm 8,28,31` + `mulli 20` =
  `(packed>>24 & 0xF)*0x14`; `0x801820AC` = `>>6 &4`; `0x801820B4` = `>>6 &4`
  (bit-8 form); `0x801820B8` = `>>12 &4`; `0x801820BC` = `>>5 &4`;
  `0x801820C0 rlwinm 14,26,29` = `>>18 &0x3C`; `0x801820C4 rlwinm 9,23,26` =
  `>>23 &0x1E0`; `0x801820CC rlwinm 19,27,29` = `>>13 &0x1C`;
  `0x801820D0 rlwinm 29,29,29` = `>>3 &4`; base `0x801820A4 lwz 0x58`.

### `fn_80182100` - `0x80182100` (grow 0x20-byte records)
- Count `0x80182138 rlwinm 4,28,31` (`>>28`), start
  `0x80182134 rlwinm 9,23,26` (`>>23 &0x1E0`) + `0x58`; loop
  `0x80182144-0x80182160` (`memset 0x20`, `cmpl`); final
  `0x80182168 rlwimi r0,r29,28,0,3` = `(count<<28) | (old & 0x0FFFFFFF)`.

### `fn_80182190` - `0x80182190` (grow 4-byte records with 01 04 3C 00)
- Base `0x801821A0` (`(4c>>24 &0xF)*0x14`) + `0x801821B0`
  (`(4c>>23)&0x1E0`) + `0x58`; old count `0x801821AC rlwinm 12,28,31`
  (`>>20 &0xF`); `0x801821B4 cmpl r12,r4` / `0x801821C0 bc 4,4` = grow only;
  bulk guard `0x801821CC-0x801821D4` (`count-old > 8`, `old <= count`) and
  `0x80182200-0x80182204` (`old < count-8`); ctr = `((count-1)-old)>>3`
  `0x801821E0-0x801821FC`; 8 unrolled `stb` groups `0x80182208-0x80182290`;
  tail `0x80182294-0x801822D0`; store `0x801822D8 rlwimi 20,8,11`.

### `fn_80183500` - `0x80183500` (insert 0x10-byte descriptor)
- `0x80183510 addi r0,r3,0x1C` stored at `r1+8`, `0x80183514 addi r3,r3,0x18`,
  `0x80183520 bl 0x8018a590`; matches `fn_8018a590(object+0x18,
  &(object+0x1C), node)`.

### `fn_801846a0` - `0x801846A0` (Picture constructor)
- Base ctor `0x801846C8`; vtable `0x801846D4`; `call5(0x802DCA9A0,
  picture+0xD4, 0x80180770, 0x8017E490, 4, 4)` `0x801846E0-0x801846F4`;
  `0x8017E5D0(picture+0xE4)` `0x801846FC`; count clamp
  `0x80184700-0x80184710` (`lbz +0x5E`, `cmpli 8`); `0x8017E640`
  `0x80184714-0x80184720`; four words `0x80184724-0x80184744`; conditional
  `0x8017E7D0` `0x80184748-0x80184760`; alloc/factory
  `0x80184764-0x801847A0` (`lhz +0x5C`, `[table+idx*4+0xC]`).

### `fn_80184c60` - `0x80184C60` (TextBox constructor)
- Base ctor `0x80184C80`; vtable `0x80184C8C`; `call5(0x802DC9A0, +0xD8,
  0x80180770, 0x8017E490, 4, 2)` `0x80184C98-0x80184CAC`; zero floats
  `0x80184CB4`; cells `0x80184CC0 rlwinm 31,16,31` (`lhz +0x4C >> 1`) and
  `0x80184CCC` (`-1`); `+0xD4/+0xF8/+0xFA/+0xE0` zeroed
  `0x80184CF4-0x80184D1C`; `previous/3` via `0x80184CDC 0x55555556` and the
  `&0xFF`/`*4 - &0xFF` = `*3` identity `0x80184CFC-0x80184D18`; step store
  `0x80184D5C-0x80184D60`; `memset(+0xFD,0,1)` `0x80184D64`; zero fields
  `0x80184D34-0x80184D58`; virtual `+0x64` `0x80184D68-0x80184D84`; virtual
  `+0x70` `0x80184D88-0x80184DC8` (`r4 = resource + [resource+0x58]`,
  `r6 = (lhz+0x4E >> 1) - 1`); field copies `0x80184DCC-0x80184E0C`; font
  lookup `0x80184DD4-0x80184E30` (`base = [block+4]+0xC`,
  `[base + lhz(+0x52)*8]`, virtual `+0x10`); `0x666F6E74` fallback
  `0x80184E44-0x80184E64`; alloc 0x18 / `0x8018A730` / `0x8018A7D0`
  `0x80184E74-0x80184EB4`; animation object factory
  `0x80184EB8-0x80184EF4` (`[table+idx*4+0xC]`, `block` in `r5`).

### `fn_801860b0` - `0x801860B0` (Window constructor)
- Base ctor `0x801860D0`; vtable `0x801860DC`; `call5(0x802DC9A0, +0xE4,
  0x80180770, 0x8017E490, 4, 4)` `0x801860E4-0x80186100`;
  `0x8017E5D0(+0xF4)` `0x80186108`; `+0xD4..+0xE0` `0x8018610C-0x80186130`;
  header = `resource + [resource+0x60]` `0x80186134-0x80186138`, four words
  `0x8018613C-0x80186158`; record count `lbz +0x12`
  `0x8018615C-0x80186174` (clamp 8); `0x8017E640` `0x80186178`, conditional
  `0x8017E7D0` `0x80186184-0x8018619C`; animation factory
  `0x801861A0-0x801861D8` (`lhz header+0x10`); glyph table
  `0x801861DC-0x801862A0`: alloc `count<<3` `0x801861F8-0x80186200`,
  `stbx` color byte `0x8018623C-0x80186240`, zero link `0x80186244-0x8018624C`,
  per-glyph factory `0x80186250-0x80186288` (`lhz [resource+code]`,
  `[base+idx*4]`), stride `0x8018628C-0x80186294`.

### `fn_80188440` - `0x80188440` (picture texture-corner selection)
- Zero fill `0x80188464-0x80188470`; kind dispatch `0x80188448-0x80188488`;
  kind 1 `0x8018848C-0x801884B4` (writes `(x,x,y,y)`); kinds 4/8
  `0x801884B8-0x801884FC` (first record `[block+4]`, second `[block+0x1C]`);
  final copy `0x80188500-0x8018851C`.

### `fn_8018abe0` - `0x8018ABE0` (glyph-range lookup)
- Walk `0x8018ABF8-0x8018AC3C` (`info = [font+0x14]`, first node
  `[info+0x10]`, next `[node+8]`); range compare `0x8018AC08-0x8018AC1C`;
  mapper `0x8018AC20-0x8018AC2C`; sentinel test `0x8018AC48-0x8018AC50`
  (`& 0xFFFF != 0xFFFF`); store `0x8018AC54-0x8018AC5C` (`sth info+2`).

### `fn_8018c3b0` - `0x8018C3B0` (char printf -> measure)
- Global buffer `0x8018C3D0` (`0x80378060`), alloca `0x8018C3E4-0x8018C3FC`;
  `vsnprintf` `0x8018C400-0x8018C40C` with size `[0x8032C938]` (ELF
  `0x00000100`) and unchanged `r5=format`, `r6=args`; 0x60-byte clone
  `0x8018C410-0x8018C4EC`; `0x8018D920(copy,rect,buffer,length)`
  `0x8018C4F0`; release `0x8018C4F4-0x8018C4FC`.

### `fn_8018ed70` - `0x8018ED70` (wide printf -> measure)
- Global buffer `0x8018ED90` (`0x80378068`), alloca `0x8018EDA4-0x8018EDBC`;
  `vsnwprintf` `0x8018EDC0-0x8018EDCC` with size `[0x8032C93C]` (ELF
  `0x00000100`); clone `0x8018EDD0-0x8018EEAC`; `0x80190300(copy,rect,buffer,
  length)` `0x8018EEB0`; release `0x8018EEB4-0x8018EEBC`.

### `fn_8018e500` - `0x8018E500` (material reset fields)
- `0x8018E514 bl 0x80188A00`; `0x8018E520 lfs 0x5F28` (0.0) stored to
  `+0x4C/+0x50` with `stfs` (`0x8018E530/538`, same zero bits as the Rust
  `write_u32(0)`); `+0x54 = 4` `0x8018E53C`; `+0x58 = 0`
  `0x8018E540`; `+0x5C = 0x8037806C` **address** (`0x8018E524 addi r4`).

### `fn_8018a100` - `0x8018A100` (font GX state)
- Lazy init `0x8018A120-0x8018A13C` (byte `0x80378030`, word `0x80378034`);
  `0x801C8920` call `0x8018A140-0x8018A168` (`r3=0`, `f1..f4=0.0`,
  `r4=&selector`); 33 literal GX calls `0x8018A16C-0x8018A3B8` checked
  argument-by-argument against the Rust `callN` lists (including
  `0x801C6AF0` 4/5, `0x801C47D0` 0,1,4,0x3C,0,0x7D, `0x801C8DC0` 1,4,5,0xF,
  both `0x801C8430` colour words from `[first]`/`[second]`); final
  `0x801C4070`/`0x801C37C0(9,11,13,1)` `0x8018A3BC-0x8018A3E0`.

### `fn_8016dc00` - `0x8016DC00` (animation-state constructor)
- vtable `0x8016DC34`; `+8=0` `0x8016DC38`; `+0x0A=0x14` `0x8016DC3C`;
  `+0x0C=0` `0x8016DC40`; `+0x10=0xFFFFFFFF` `0x8016DC44`;
  `fn_8016dcf0(state,colour)` `0x8016DC48` with `r4` still the colour pointer;
  `+8 |= 2` `0x8016DC4C-0x8016DC58`; mode dispatch
  `0x8016DC50-0x8016DC78` (`+4 = mode` for 0/1); return `r3=state`
  `0x8016DC80`.

### `fn_8016e760` - `0x8016E760` (animation resource remainder)
- Null test `0x8016E768-0x8016E77C`; virtual `+0x2C` `0x8016E780-0x8016E790`;
  `fn_8016e7d0(0,4)` `0x8016E794-0x8016E79C` (= `0x80`); `cmpl`
  `0x8016E7A0` / `bc 12,0` `0x8016E7A4`; `subf` `0x8016E7A8`.

### `fn_8016e8f0` - `0x8016E8F0` (animation resource alloc)
- `0x802B9430(param_1,param_2,4)` `0x8016E908-0x8016E914`; null path
  `0x8016E93C-0x8016E940` (`0x802B9070(param_2)`); success path
  `0x8016E924-0x8016E928` (`0x802B9650(object,0)`) and `+0x34` store
  `0x8016E92C-0x8016E934`; return `r3=object` `0x8016E944`.

### `fn_801837d0` - `0x801837D0` (pane destructor)
- vtable `0x801837FC`; list walk `0x801837F8-0x80183860`
  (`fn_8018a540(pane+0x10, &node)`, byte `+0xCC`, child `node-4`, virtual
  `+0x08`, free); virtual `+0x50(pane,0)` `0x80183864-0x80183878`; material
  release `0x8018387C-0x801838B4`; header clears `0x801838B8-0x801838D4`
  (`+0x1C` then `+0x10`); release `0x801838D8-0x801838E4`.

### `fn_80184270` - `0x80184270` (remove children by key)
- Material virtual `+0x14` `0x80184284-0x801842A8`; walk
  `0x801842AC-0x801842F4` (`next` first, key test `0x801842BC-0x801842D4`,
  `fn_8018a540(pane+0x1C, &node)`, clear `+8`/`+0xC`
  `0x801842E8-0x801842EC`).

### `fn_80192c70` - `0x80192C70` (remove message)
- `0x801B1140` `0x80192C88`, saved in `r27` `0x80192C90`; count `+0x404`
  test `0x80192C8C-0x80192C98`; 16x0x4C walk `0x80192CA8-0x80192CEC`
  (`[0x8037873C]`, owner `+8`, `0x80191BB0`, `0x801928D0([window+0x18])`,
  `0x801A0300`, owner clear); `0x80192900` `0x80192CF4`; `0x801B1180(level)`
  `0x80192CFC`.

### `fn_80193960` - `0x80193960` (frame product -> window +0xCE)
- `0x80193740` `0x80193974`; `lfs +0x24` `0x80193978`; `lfs 0x5F70`
  (65536.0) `0x80193980`; `fmuls`/`fmuls` `0x80193984/988`; converter
  `0x8019398C`; store `stw +0xCE` `0x80193994`; flag
  `0x8019399C-0x801939A4` (`oris 0x2` = `|0x00020000`).

### `fn_801942c0` - `0x801942C0` (MTrk command records)
- Constants `0x802F5F78` block: double `0x802F5F90 = 0x4330000080000000`,
  f32 `0x802F5F98 = 16000`, `0x802F5F80 = 96`, `0x802F5F7C = 65536`
  (ELF verified); tag scan `0x80194328-0x8019433C` (`addis 0xB2AC` +
  `cmpli 0x726B` = `"MTrk"`); four record words
  `0x80194340-0x80194350`; rate math `0x80194354-0x80194378`
  (`lha +0x0A`, `xoris` signed conversion, `fdivs` 16000, `fdivs` 96,
  `fmuls` 65536, `0x802DCC4C`); `+0x24 = 0` `0x80194384`; stride/loop
  `0x80194394-0x801943A0`.

### `fn_8018d920` - `0x8018D920` (per-line rectangle accumulator)
- Rect clear `0x8018D94C-0x8018D964`; `fn_80189e00(0,0,writer)`
  `0x8018D954-0x8018D968`; loop `0x8018D970-0x8018D990` calls
  `fn_8018d540(writer, local, cursor, remaining)`; advance
  `0x8018D998 add` / `0x8018D9A0 subf`; min/min/max/max
  `0x8018D9A4-0x8018DA0C`; continue while `remaining > 0`
  `0x8018DA08-0x8018DA10`. This caller confirms the tag-4 `return length`
  semantic: `remaining -= consumed` then loop while positive.

## Notes

- Data constants verified in the ELF: `0x8032C938`/`0x8032C93C` = `0x100`
  (`TEXT_FORMAT_BUFFER`), `0x802F5F90 = 0x4330000080000000`, `0x802F5F7C =
  65536`, `0x802F5F80 = 96`, `0x802F5F98 = 16000`, `0x802F5F70 = 65536`.
- `0x802DCC4C` is the CodeWarrior float->int helper; the Rust `as i32`
  (saturating) model is shared with lane E's accepted bodies and was not
  changed.
- Not attempted (too large for this budget): `fn_801825a0` (3612 B),
  `fn_80180780` (4484 B), `fn_8018dff0`, `fn_801909f0`.
- Only `src/ui/lyt.rs` was edited. Other modified files in `git status` belong
  to concurrent lanes.
