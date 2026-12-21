# Lane AJ - remaining `# Confidence: medium` bodies in `src/game/`

Scope: `src/game/worldmap.rs`, `src/game/bases.rs`, `src/game/bosses.rs`,
`src/game/enemies.rs`. Bodies already settled by lane J were skipped.
`src/game/player.rs` was not touched. Only `bosses.rs` and `worldmap.rs` were
edited.

Decoding: `work/dol/main.elf` for `0x800xxxxx`, `work/rels/elf/d_basesNP.elf`,
`d_enemiesNP.elf` and `d_en_bossNP.elf` for the REL bodies. Every body was
walked to its own `blr`/tail branch with `STOP=0`; float constants were read
from the ELF data segments. Branch polarity uses the confirmed encoding
`0x4082 = bc 4,2 = bne`, `0x4182 = bc 12,2 = beq` (checked against `beqlr`
`0x4d820020` in `0x800AEC90`). Edits are listing-only.

Verification: `cargo check --lib` -> `Finished`, 0 errors, 24 warnings
(baseline). The tree also carried other lanes' in-progress edits; they were not
touched. (One check mid-run failed only in `src/render/gx_band.rs`, another
lane's file; the final run was clean.)

Counts: 36 bodies - 6 FIXED, 30 CORRECT, 0 UNSURE.

---

## FIXED

### `0x80C509B0` `fn_80c509b0` - `src/game/bosses.rs:1493`
Verdict: **FIXED** (inverted valid clear).
`0x80C50A68` `fcmpo cr0,f0,f1` compares `limit` (f0) with the returned
`length` (f1); `0x80C50A6C` `cror 2,1,2` sets EQ to `GT|EQ`, i.e.
`limit >= length`; `0x80C50A78` `4182000C bc 12,2` is `beq` and skips the
store. The byte is therefore cleared only when `limit < length` (and on
unordered). The Rust cleared when `length <= limit`. Changed to
`if !(length <= limit)` so both the normal and NaN cases match.

### `0x80C56390` `fn_80c56390` - `src/game/bosses.rs:2792`
Verdict: **FIXED** (f32 intermediate rounding).
`0x80C56558..0x80C56568`: `lfs f2,+0x54` (second[1]), `lfs f0,+0x60`
(first[1]), `fsubs f0,f2,f0`, `fmuls f0,f1,f0` with f1 = the `0x802BE470`
result, then `fdivs f1,f0,f31` with f31 = the first distance. Every operation
is single precision. The Rust multiplied and divided in `f64` and rounded only
at the end. Now `(distance_b as f32 * (second[1] - first[1])) / distance_a as f32`
then widened.

### `0x80127600` `fn_80127600` - `src/game/worldmap.rs:11586`
Verdict: **FIXED** (wrong pose vector for flag `0xD`).
The `0xD`-set arm is `0x801276C8..0x801276F0`: `0x801276D4`
`addi r5,r5,0x0DA0` makes r5 `0x80370DA0`, and `0x801276E4` `lfs f1,0x350(r5)`
reads `0x803710F0` = `WM_VECTOR_TABLE (0x80370DCC) + 0x43*12`. The Rust read
`WM_VECTOR_TABLE + 0x79*12` (the flag `0x10` vector at `0x8012765C`). Changed to
index `0x43`, the id the same arm passes in r4 (`0x801276DC` `li r4,0x43`).

### `0x801107D0` `fn_801107d0` - `src/game/worldmap.rs:36066`
Verdict: **FIXED** (guard polarity and position base).
`0x801107E8..0x801107F0`: `lbz r0,0x822(r3)`, `cmpi`, `418200B4 bc 12,2`
jumps to `0x801108A4` (`mr r3,r30; bl 0x80064540`) when the byte is **zero**;
the body at `0x801107F4` runs when it is non-zero. The Rust returned on
non-zero and skipped `0x80064540`. On the player-success path the position is
built from r30 = `this` (`0x8011083C` `lfs 0x B4(r30)`, `0x8011084C` `0xB0`,
`0x80110858` `0xAC`), with r31 = player passed only as the first argument to
`0x801386B0` (`0x80110840`). The Rust used `player+0xAC/B0/B4`. Both corrected.

### `0x8011BC30` `fn_8011bc30` - `src/game/worldmap.rs:37376`
Verdict: **FIXED** (wrong float formula).
`0x8011BCD0` loads f3 = `0.5` (`r2-0x5B5C` = `0x8042D524`);
`0x8011BCD8/BCE0` load slope (`+0x5B8`) and height (`+0x5B4`);
`0x8011BCE8/BCF0` compute `f2 = 0.5*slope`, `f0 = 0.5*height`;
`0x8011BCEC` loads f1 = `2.0` (`r2-0x5B58` = `0x8042D528`);
`0x8011BCF4/BCF8` add `2.0`; `0x8011BCFC..BD08` store
`[f0,f2,f0,f2]`. The Rust wrote `[2*h*h, h*h+s*h, ...]`. Changed to
`[2.0+0.5*height, 2.0+0.5*slope, 2.0+0.5*height, 2.0+0.5*slope]`.

### `0x8011BB30` `fn_8011bb30` - `src/game/worldmap.rs:37452`
Verdict: **FIXED** (wrong float formula and immediate width).
`0x8011BB90` loads f2 = `0.5`; `0x8011BBA4` `fmuls f1,f2,f1` (slope),
`0x8011BBAC` `fmuls f0,f2,f0` (height); `0x8011BBB8` stores f0 at `+0x16C`,
`0x8011BBBC` stores f1 at `+0x170`. The Rust stored `height*height` and
`height*slope`; now `0.5*height` and `0.5*slope`. Also `0x8011BBB4`
`64800004 oris r0,r4,0x4` sets `0x00040000`; the Rust used `| 4`. Changed to
`| 0x0004_0000`.

---

## CORRECT

### `0x80C51310` `fn_80c51310` - `bosses.rs`
`0x80103B40(slot)` -> progress (`0x80C5133C`); `0x80103C80(&local,slot)` with
r3 = r1+0x14 (`0x80C51348..368`); the transform is copied to `actor+0xAC/B0/B4`
(`0x80C5136C..38C`); `0x801C1650(previous,current)` (`0x80C51370..3AC`) then
`0x802BE470` (`0x80C513B0`); `fcmpo f1,f0` + `0x80C513C0 bge` skips the delta
block unless `sample > threshold`; the `+0x44/48/4C` stores and
`0x800F6410(actor,+0x44)` are literal (`0x80C51408`). Rust matches.

### `0x80C525A0` `fn_80c525a0` - `bosses.rs`
`mode==4`: staging `0x80C6C81C` zero -> `6`, non-zero -> `0`
(`0x80C525DC..5F0`); `mode==5`: staging `1` -> `6`, otherwise `1`
(`0x80C525F4..608`); all other modes -> `6` (`0x80C5260C`). Rust's nested
`if/else` yields the same.

### `0x80C53C60` `fn_80c53c60` - `bosses.rs`
`0x80C53C90` `fcmpo f0(this+0x68),f4(sample)` + `cror 2,0,2` = `<=`; the
`0x80C53CBC` `beq` skips to false when `this+0x68 > sample`. `0x80C53CC4`
compares `sample` with `this+0x5C` and `0x80C53CCC` skips to false when
`sample > this+0x5C`. Inside is exactly `this+0x68 <= sample <= this+0x5C`,
which is the Rust test (r0 = 1 set only at `0x80C53CD0`).

### `0x80C55220` `fn_80c55220` - `bosses.rs`
Copies `source+0x24/28/2C` (`0x80C55250..264`), overwrites x with `base+0`
(`0x80C55268`), only calls `0x80C566F0` when `blend==0` (`0x80C55270`), then
copies the local and again `base+0`, finally `out += end-start`
(`0x80C552A8..2BC`). Rust order and pointers match.

### `0x80C560B0` `fn_80c560b0` - `bosses.rs`
`+0x78` bit `0x10` (`rlwinm 27,27` at `0x80C560C8`) and `+0x70` bit `0x40`
(`rlwinm 25,25` at `0x80C560D4`); slots `+0x64`, `+0x44`, `+0x68` with r3=this
(`0x80C560DC..110`). Rust guard and slots match (it passes `this` in r4 too,
where the original leaves r4 alone; harmless receiver argument).

### `0x80C52670` `fn_80c52670` - `bosses.rs`
`+0x24/+0x28` += step, `+0x2C` += `scene+0xB4 - scene+0xC0`
(`0x80C52694..6CC`); globals `0x80C71170/74` += step and `0x80C71178` += the
same z delta (`0x80C526D0..708`); `update != 0` forwards slot `+0x4C`
(`0x80C5270C..71C`). Rust matches.

### `0x80C4F280` `fn_80c4f280` - `bosses.rs`
`0x802E1C40(name,0x3A)` then `rhs = result+1` (`0x80C4F2A0..2B0`); virtual
`+0x20` on object (`0x80C4F2B4..2C4`); `0x802E1C40(text,0x3A)+1` and
`0x802E1AB4(...) == 0` (`0x80C4F2D0..2E8`). Rust matches; the extra r4=object
at the virtual call is not set by the original, but the slot is a name getter.

### `0x80A3DB90` `fn_80a3db90` - `enemies.rs`
`0x8016A5D0` owner compare is unsigned `cmpl` (`0x80A3DBAC`); mismatch calls
vtable `+0x10` on `this+0x544` (`0x80A3DBB4..BC4`); returns 1
(`0x80A3DBCC`). Rust matches.

### `0x800AE420` `fn_800ae420` - `enemies.rs`
`record=+0x760`, `name=[record]`, `0x8023A0B0(this+0x600,name)`,
`0x801651F0(this+0x644,this+0x604,&handle,0)`, `0x80169F80(0.0,...)`,
`0x801680E0(1.0,this+0x644)` (`0x800AE434..484`); zero stores
`+0xE8/EC/F0`; `0x80096240(this,this+0xAC)` -> `+0x348`
(`0x800AE494..4A4`); vtable `+0x520`, `+0x794=1`, signed table scale times
the result into `+0x102` (`0x800AE4B0..4DC`). Rust matches; `1.0`/`0.0` are
the SDA constants at `0x80429390/94`, which `W253C_F32_ONE/ZERO` model.

### `0x800AEC90` `fn_800aec90` - `enemies.rs`
`[holder+4]==0` -> `beqlr` (`0x800AEC98..C9C`); else tail `b 0x801662F0`
with r3=`this+0x67C`, r4=0, f1=0.0 (`0x800AECA0..CAC`). Rust calls the same
helper with `(this+0x67C,0,0.0)`.

### `0x800ACA40` `fn_800aca40` - `enemies.rs`
`record=[this+0x758]`, `handle=[record+0x0C]`; `0x8023A0B0(this+0x600,handle)`
stored at r1+8; `0x801651F0(this+0x644,this+0x604,&handle,0)`;
`0x80169F80(0.0,...)`; `0x801680E0([this+0xACC],this+0x644)`
(`0x800ACA54..A9C`); `+0x780=0`, vtable `+0x49C` -> `+0x500`, `+0x360=1`
(`0x800ACAA0..AC4`). Rust matches.

### `0x800AE020` `fn_800ae020` - `enemies.rs`
`record=[this+0x75C]`, `handle=[record+4]`; bind triple as above with rates
`3.0`/`1.0` (`0x800AE034..7C`); vtable `+0x98`; `0x518(&origin,this)` then
`+0xAA4/AA8/AAC` and `+0xDC/E0/E4` (`0x800AE0B8..EC`); `+0x51C` -> `+0x500`,
`+0x360=1` (`0x800AE0F0..108`). Rust matches, including the `r3=&local,r4=this`
order at `0x800AE0B8`.

### `0x80AF4F90` `fn_80af4f90` - `enemies.rs`
`+0x570=0`; `0x8008F1B0(this+0x55C,"Sample_tobira.bti",0,[0x8042A44C])`
(`0x80AF4FB8..FC8`); on non-null `0x800690C0(this+0x524,-1,[0x80377C48],0,0x20)`,
`0x800077A0(this+0x540,texture,-1,0x7F,this+0x524)`, `0x800690E0(this+0x524)`;
returns 1/0 (`0x80AF4FE0..5020`). Rust matches.

### `0x80AF5040` `fn_80af5040` - `enemies.rs`
Controller from `0x80377C88+index*4`; vtable `+0x20` with r4=2
(`0x80AF5060..7C`); guard `pressed==0 || target==0` (`0x80AF5080..8C`);
position x = `this+0xAC`, y = `this+0xB0 - 0.0`, z = `target+0xB4` (the
listing really reloads `0x801C1650`'s second operand from `target+0xB4` at
`0x80AF50C0`); `0x801C1650(target+0xAC,&position)` and `0x802BE470`
(`0x80AF50C8..CC`); `f1 < 0x80B31408` toggles `target+0x38F`
(`0x80AF50D8..FC`). Rust matches.

### `0x80AF5280` `fn_80af5280` - `enemies.rs`
Unsigned `[this+0x538] != 0x8016A5D0()`; mismatch calls vtable `+0x10` on
`this+0x540` and `0x8008F310(this+0x55C)` (`0x80AF5294..2BC`); returns 1
(`0x80AF52C4`). Rust matches.

### `0x80105EE0` `wm_effect_resource_missing` - `worldmap.rs`
`0x801056C0` result in r3/r4; zero -> return 0 (`0x80105EF0..F10`); else
`0x80196600(r13-0x51F8,id)`, `cntlzw` + `rlwinm 27,5,31` yields exactly
`leading_zeros()==32` (`0x80105F04..F08`). Rust matches.

### `0x8010A3E0` `fn_8010a3e0` - `worldmap.rs`
Every GX call `0x801C4070..0x801C8FC0` and its argument words are literal
(`0x8010A404..0x8010A6AC`), including `0x801C8920(0,f1*3,f4,&fog)` where f1/f4
come from `r2-0x5DB4/r2-0x5DB0` and the local at r1+0x18 holds
`[r2-0x3490]` (`0x8010A560..584`), the two colour records
(`0x8010A59C..60C`) and the `mode==0` extra `0x801C86C0(7,0,0,7,0)`
(`0x8010A62C..674`). Rust matches.

### `0x801469D0` `fn_801469d0` - `worldmap.rs`
Guards `0x8004DD00(this)`, flag 4, flags 3+0x53 (`0x80146A14..A68`); half =
`0x8042D764` (0.5) and `+0x410(f1*0.5,f2*0.5)` (`0x80146A74..A88`); `+0x40C`
(`0x80146A9C..AB0`); flag 0x19 -> message `0x80376370`
(`0x80146AB4..AE4`); else the `+0x10C`, `<=0`/bit-0 arm, `+0x2B/+0x0A`,
`+0x0F`, message ids `0x80375CAC/6C`, payload `[0x803089B0,f30,variant,1]`
and `0xAB/0x88` (`0x80146AE8..BF0`); tail `0xA7`, `+0x1569=4`, `+0x10D4&=~1`,
`arg4==0` re-arm `1`, mode `1/2` re-arm `3/4` (`0x80146C64..CD0`). Rust
matches.

### `0x801467B0` `fn_801467b0` - `worldmap.rs`
Previous mode to `+0x14DC`, new mode `+0x1090`; controller slot `+0x30`; calls
`0x801466D0/0x801465D0/0x80146700`; `0x80057650` -> `+0x11C=[+0x20]`;
`0x80146740`, `0x80056CB0(173)` (`0x801467C4..81C`); mode 4 path with
`+0xE0`, `0x80147680`, `0x800B37B0(extsb +0x38D,1)`, `+0x2A58=0`,
`0x8013C380`; mode 5 `0x80056C70(173)` (`0x80146820..890`); `+0x2A8` mask
`0xF7` and OR `8` when mode 3 (`0x80146894..8B0`); tail `0x8004D5A0`.
Rust matches.

### `0x801105E0` `fn_801105e0` - `worldmap.rs`
Timers `0x818` (`lhz`), `0x81B` (`lbz`), `0x7FC/0x800/0x808` (`lwz`) each
decrement only when non-zero (`0x801105F8..658`); `0x80111F90`; manager
`r13-0x51F8` `+0x15C` gate, `+0x394` slot `+0x28`, child slot `+0x14` with
`0x803751C8`, and slot `+0xD4` only when the id is zero
(`0x80110664..6C4`); `0x80111E50==0` block with slots `+0x1C/+0x14/+0x1C`
and the `+0x7EC==1` `+0x1C` call. Rust matches.

### `0x801108D0` `fn_801108d0` - `worldmap.rs`
`+0x7EC==1` -> `lwzu r12,0x6B8` slot `+0x14` (`0x801108E4..8FC`);
position `+0xAC/B0/B4`; `lha` of `+0x100/102/104` packed as `sth`
(`0x8011091C..930`) - same bits as the Rust `u16` copies; `fcmpu` + the
`rlwinm 3,31,31/xori/cntlzw` idiom materialises `lift == 0.0`, then loads
`+0x7C8` (`0x80110934..954`); pivot y uses `0x8042D394` = 16.0
(`0x80110968..974`); `0x80064AF0`, `0x801C0BD0`, `0x8016EDD0/ECB0/EEF0`,
`0x8016A170/150/1A0`. Rust matches.

### `0x80111660` `fn_80111660` - `worldmap.rs`
`+0x394` slot `+0x28`, child slot `+0x14`, `0x80375248`
(`0x80111688..6C0`); `other=[source+4]` (`0x801116C4`); `dx=+0x828-other+0xAC`,
`dz=+0x82C-other+0xB0`, `fadds(dx*dx,dz*dz)` vs `0x8042D3A8` = 1.44 with
`>=` (`0x801116C8..6F8`); `target=[event+4]`, `+0x800==0`
(`0x801116FC..708`); `0x8006CED0(&pos,other)`, name slot `+0x6C`,
`extsb`, `0x801117A0(&out,target,index,&pos)`, stores `+0x7B0/7B4/7B8`;
returns 1. Rust matches.

### `0x80772180` `fn_80772180` - `bases.rs`
Player id `[0x80429F7C]+0x54 & 0xFF`, `0xFF` -> 0 (`0x807721A0..1B8`);
`0x800F9840` kinds 5/7/9 -> 0 (`0x807721BC..1E8`); mode `[this+0x3388]`,
`0x800FD310(mode,player)!=0` -> 0 (`0x807721EC..204`); `mode==7 &&
player==0x25` -> 0 (`0x80772208..220`); `[manager+0x44]` and
`0x800FAE80/0x800FAF70(mode,player,obj)` decide 1 (`0x80772224..258`).
Rust matches.

### `0x80772280` `fn_80772280` - `bases.rs`
`index=[this+0x338C]`; `0x800F56B0(this+index*0x16518+0x3394,node)`
(`0x807722A4..2B4`); `0x800F3270(this+index*0x3F08+0x5C7F4,element,key)`
(`0x807722B8..2D4`); `(-r|r)>>31` (`0x807722D8..2E4`). Rust matches.

### `0x807BFBE0` `fn_807bfbe0` - `bases.rs`
`[this+0x608]==0` calls `0x807BF560(this)` (`0x807BFBF4..C00`); then always
`0x807BF5A0(this)` (`0x807BFC04..C08`). Rust matches.

### `0x807BFFA0` `fn_807bffa0` - `bases.rs`
Sentinels `0x807D0B30/0B34/0A6C` (`0x807BFFD4..44`); area stride `0x16518`,
count `[area+0x33A0]` and the signed loop (`0x807BFFCC..0A8`); per-hit
`0x807C0B20`, `0x80100200(&point,scene,index)`, `0x807C0330`
(`0x807C0058..9C`); camera `0xBF8` stride +0x1A0 with
`0x800F1040/0x800F1160`, display kind 2/4 copies `probe[1]`/`origin[1]`
(`0x807C00C0..128`); `0x807C1410` zeroes them (`0x807C0130..144`); box copy
(`0x807C0148..184`); display slot `+0x28` with 150.0/300.0
(`0x8082158C/90`) and the box (`0x807C0188..1A0`); `+0x6A0=0`, `+0x6A4..6AC`
from `0x80377DC8/CC/D0` (`0x807C01A4..1CC`); `0x807C0C10` clamps at `0x0` and
30/40 as `0x807D0A6C`/`0x808215DC/E0` (`0x807C01D4..2FC`); audio
`0x8019CA00([0x8042A4A8],6)` (`0x807C02FC..308`). Rust matches every branch and
constant.

### `0x807A67D0` / `0x807A8110` - `bases.rs`
`0x801628C0(0x384)` / `(0x29C)`, then `bl 0x807A6800`/`0x807A8140` with r3
still the allocation, or return 0 (`0x807A67DC..7F0`, `0x807A811C..8130`).
Rust's `in_frame` constructors and return match.

### `0x807A6B20` `fn_807a6b20` - `bases.rs`
Camera `[0x80429E00]`, stage `[0x8042A008]`, base `0x807D0580`, scale
`0x807D05A0` (`0x807A6B24..B4C`); y = `stage+0x2C + (camera+0x3C-camera+0x44)
+ scale*(camera+0x44)` (`0x807A6B48..B78`); x = `(camera+0x38+stage+0x28) +
scale*(camera+0x40)` (`0x807A6B58..B84`); lifted `fadds` of base+offset
(`0x807A6B54`); stores `+0x368/364/358/360/354/35C` (`0x807A6B7C..B94`);
`+0x378 = camera+0x38 + scale*camera+0x40`
(`0x807A6B98..BB0`), `+0x380 = lifted`, `+0x37C = camera+0x3C -
scale*camera+0x44` (`0x807A6BB4..BC8`). Rust matches (the f64 add of two f32
rounds to the same f32 as `fadds`).

---

## Not covered / notes
- `fn_807A8440`, `fn_807A84B0`, `fn_80C55DB0`, `fn_800AC850` and the
  remaining world-map state machines were not reached in this lane; they are
  still open medium bodies in these four files.
- `src/game/bases.rs:player_actor` (medium) is a host-side reconstruction of
  the inline expression in `0x80602460`/`0x80602DB0`, not a body of its own;
  proving it needs those two call sites, so it was left unchanged.
- No body in this lane needed `GuestLocal::at_frame`, a PMF `r12` fix, or a
  pointer-global reload beyond the changes above.
