# Lane BL - hud / framework audit (closes lane BG leftovers)

Scope: exactly the 11 `# Confidence: medium` bodies lane BG listed as remaining
in `src/hud/` and `src/framework/`. Reports L, T, AI, AQ and BG were read first;
none of their bodies were re-audited.

Listing source: all eleven are in `work/rels/elf/d_basesNP.elf` (the `0x806..` /
`0x807..` range). Every body was decoded with `STOP=0` over the whole function
and checked instruction by instruction against the Rust.

Result: **0 FIXED**, **11 CORRECT**, **0 UNSURE**.
`cargo check --lib`: 0 errors, 24 warnings (baseline). No files were edited, so
the two modified files in `git status` (`src/game/worldmap.rs`,
`src/resource/bres.rs`) belong to other lanes.

## CORRECT

### 0x80640480 - `fn_80640480` - src/hud/staff_credit_score.rs

Verdict: CORRECT.

Constructor. `0x80640498` `0x8006C420(actor)`; `0x806404A4/A8` `+0x60 =
0x807E1CA8`; `0x806404AC` `0x800C8950(actor+0x70)`; `0x806404C0..0x806404FC` the
interface words `+0x208 = 0x807E1D28`, `+0x20C = 0x807D1018`,
`+0x210 = 0x807E1D58`, `+0x214 = 0x807E1D70`, `+0x218 = actor`, `+0x21C = 0`;
`0x80640500` `0x8015FC90(+0x220, +0x20C, +0x210, 0x808276C0)` (r3/r4/r5/r6
built at `0x806404DC..0x806404EC`); `0x80640508` `stb 0 at +0x278`;
`0x80640510` `+0x208 = 0x807E1CF8`; return r30 at `0x80640514`.

### 0x80640EA0 - `fn_80640ea0` - src/hud/staff_credit_score.rs

Verdict: CORRECT.

`0x80640EBC` loads `*(0x80429C94)` (lis `0x8043` + `0xFFFF9C94` = `-0x636C`)
and `0x80640EC0` calls `0x8005CB70`; `0x80640EC8` `+0x285 = 1`.
`0x80640ECC..0x80640F3C` the four `cmp`/`bgt` maximum folds into `+0x2B0` with
`+0x288/+0x28C/+0x290/+0x294` and winner `-1,0,1,2,3`, each followed by
`stb 0` at `+0x281..+0x284` (`0x80640EEC`, `0F08`, `0F24`, `0F40`).
`0x80640F44..0x80640F4C` `cmpi r5,0` / `stw +0x2B4` / `blt` gate.
`0x80640F50..0x80641004`: `r28 = 0x80354E60`, loop `slot = 0..3` with
`0x80640F64..0F70` `max == this+slot*4+0x288`, `0x80640F74` the character word,
the `0/1/2/3` arms at `0x80640F9C..0x80640FD4` setting `9/10/12/11` and
`stb 1` at `this+slot+0x281`, and `0x80640FD8..0x80640FF0` the `max != 0` gate
plus `0x800C92F0(this+0x70, sound, 0)`. `0x80641008..0x80641010`
`0x8019C4D0(*(0x8042A4A8))`. `0x80641014..0x80641024` the final `cmp`/`ble`
store of `+0x2B0` into `+0x2AC` (store happens only when `+0x2B0 > +0x2AC`,
matching the Rust `+0x2AC < +0x2B0`).
Note: for character ids outside `0..3` the original reaches the sound call with
`r27` undefined (the export's `unaff_r27`); the Rust's `sound = 0` is the
existing documented model of an unprovable value, not a listing-proven
difference.

### 0x806410D0 - `fn_806410d0` - src/hud/staff_credit_score.rs

Verdict: CORRECT.

`0x806410E4..0x806410F8` `+0x2B4 >= 0` (`bge` from `blt`) and `+0x2B0 != 0`
(`beq`) gates. `0x806410FC` `r5 = *(this+0x258)`; `0x80641100..0x80641110`
`0x800B3B60(this+0x2AC, 0x807E1CA0, *(this+0x258), 1)`; `0x80641114..0x80641120`
`0x800C92F0(this+0x70, 0xD, 0)`. All four register arguments match the Rust
`abi_call4!`.

### 0x806411D0 - `fn_806411d0` - src/hud/staff_credit_score.rs

Verdict: CORRECT.

`0x806411E4..0x806411EC` `+0x2B0 != 0` gate; `0x806411F0..0x806411FC`
`0x800E0380(*(0x8042A040), -1)` (lis `0x8043` + `-0x5FC0`); `0x80641200..0x80641208`
`rlwinm r4,r0,0,16,31` = low 16 bits of `+0x2AC`, then `0x800CE120(player, mask)`;
`0x8064120C..0x80641210` `stb 0 at +0x27F`.

### 0x80641300 - `fn_80641300` - src/hud/staff_credit_score.rs

Verdict: CORRECT.

`0x80641320..0x80641328` `+0x2B4 >= 0` gate. Loop `0x8064132C..0x80641370`:
`slot*1 + this + 0x281` byte test (`0x80641330..0x8064133C`), `0x8005F900(slot)`
at `0x80641340..0x80641348`, null exit `0x80641348..0x8064134C`, then
`0x80641350` `*(player+0xDE8)`, `0x80641354` `*(owner+4)`, `0x80641358`
`*(record+0x154)` and the `0x8064135C..0x80641364` non-zero fold into `r31`.
`0x80641374..0x80641378` `bne` skip; `0x8064137C..0x80641394`
`vmethod1(this+0x208, 0x18, 0x80827880)`. Matches `busy`/`!busy`.

### 0x807A8A90 - `fn_807a8a90` - src/hud/otasuke_info.rs

Verdict: CORRECT.

Constructor, same shape as `0x80640480`. `0x807A8AA8` `0x8006C420`;
`0x807A8AB4/B8` `+0x60 = 0x8081D660`; `0x807A8ABC` `0x800C8950(+0x70)`;
`0x807A8AD0..0x807A8B0C` `+0x208 = 0x8081D6E0`, `+0x20C = 0x807D1018`,
`+0x210 = 0x8081D710`, `+0x214 = 0x8081D728`, `+0x218 = actor`, `+0x21C = 0`;
`0x807A8B10` `0x8015FC90(+0x220, +0x20C, +0x210, 0x808333E0)`;
`0x807A8B18` `stb 0 at +0x268`; `0x807A8B20` `+0x208 = 0x8081D6B0`; return r30.

### 0x807A90E0 - `fn_807a90e0` - src/hud/otasuke_info.rs

Verdict: CORRECT.

`0x807A90F4` `0x801020F0` (that callee rebuilds `r3` from 0 at
`0x80102100..0x80102104`, so the Rust `call0` loses nothing); `0x807A90F8..0x807A9100`
`*(0x80429FD8)` (lis `0x8043` + `-0x6028`); `0x807A9110` `stb 1 at ptr+0x1C`;
`0x807A9114` `stb 1 at +0x26C`; `0x807A9118..0x807A9124`
`vmethod1(this+0x208, 0x18, 0x80833560)` with r3 = `this+0x208` built at
`0x807A9108`.

### 0x80611E00 - `fn_80611e00` - src/framework/draw_game.rs

Verdict: CORRECT.

Constructor. `0x80611E18` `0x8006C420`; `0x80611E24/E28` `+0x60 = 0x807D51F8`;
`0x80611E2C` `0x800C8950(+0x70)`; `0x80611E40..0x80611E7C`
`+0x208 = 0x807D5278`, `+0x20C = 0x807D1018`, `+0x210 = 0x807D52A8`,
`+0x214 = 0x807D52C0`, `+0x218 = actor`, `+0x21C = 0`; `0x80611E80`
`0x8015FC90(+0x220, +0x20C, +0x210, 0x80823C30)`; `0x80611E88`
`stb 0 at +0x24C`; `0x80611E90` `+0x208 = 0x807D5248`; return r30.

### 0x80611F30 - `fn_80611f30` - src/framework/draw_game.rs

Verdict: CORRECT.

`0x80611F38` null gate; `0x80611F54..0x80611F60` `addic. r3,r3,0x18` guard then
`0x8015F9F0(element+0x18, 0)` (the guard can only skip for the impossible
`element == 0xFFFFFFE8`, since `element != 0` was just established); `0x80611F64..0x80611F70`
`free > 0` (`ble` skip) then `0x802B9280(element)`; return r30 at `0x80611F74`.

### 0x80611F90 - `fn_80611f90` - src/framework/draw_game.rs

Verdict: CORRECT.

Identical body. `0x80611FB0` null gate; `0x80611FB4` re-tests the same `r3` null
flag (`beq`), `0x80611FB8..0x80611FC4` the `addic.`/`0x8015F9F0(element+0x18,0)`
pair; `0x80611FC8..0x80611FD4` the positive-free path; return r30. The extra
test is a duplicate of the same condition, so the Rust single guard is exact.

### 0x80612310 - `fn_80612310` - src/framework/draw_game.rs

Verdict: CORRECT.

`0x80612318..0x80612328` `manager = *(0x8042A440)` (lis `0x8043` + `-0x5BC0`);
`0x8061232C..0x80612338` `vmethod0(manager, 0x10)`; `0x8061233C` `addi r0,r3,-1`;
`0x80612340` `cntlzw`; `0x80612344` `rlwinm 27,5,31` = `>> 5`;
`0x80612348` `beq` skip when zero (`value == 1` only); `0x8061234C..0x80612364`
`vmethod1(screen+0x208, 0x18, 0x80823C70)`.

## Notes

- `ab`/`bc` polarity was cross-checked against the already-settled sibling
  `0x80640530`: `0x80640548 bc 12,2` is the null skip and `0x80640550 bc 4,1`
  is the `free <= 0` skip, confirming the `bc 12,x` = branch-on-true /
  `bc 4,x` = branch-on-false reading used above.
- Both `0x80611F30` and `0x80611F90` drop only the `_savegpr_*`-style frame
  calls, which the Rust models as ordinary stack frames everywhere else.
