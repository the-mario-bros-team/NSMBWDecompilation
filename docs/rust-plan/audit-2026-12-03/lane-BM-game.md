# Lane BM — remaining `# Confidence: medium` bodies in `src/game/`

Scope: the medium/low bodies that lane J (`lane-J-game-worldmap-bases.md`),
lane AJ (`lane-AJ-game.md`), lane AU (`lane-AU-game.md`) and lane BD
(`lane-BD-game.md`) did not settle, in `src/game/worldmap.rs`,
`src/game/bases.rs`, `src/game/bosses.rs` and `src/game/enemies.rs`.
That leftover set is 29 bodies: 8 in worldmap (all of worldmap's remainder),
20 in bases, 1 in bosses (`0x80C51520`), and 0 body in enemies (only the
`keronpa_child_is` helper was left, already analysed by lane AU).
`src/game/player.rs` was not touched, and **no file was edited**.

Decoding: `work/dol/main.elf` for `0x800xxxxx`,
`work/rels/elf/d_basesNP.elf` for `0x8066xxxx`/`0x8073..0x807Dxxxx`,
`work/rels/elf/d_en_bossNP.elf` for `0x80C5xxxx`. Every body was walked with
`STOP=0`. Float/word constants were read from the data segments with
`work/audit/_au_elfread.js`. Branch polarity: `0x4082 = bc 4,2` = branch when
the CR bit is **false** (`bne`), `0x4182 = bc 12,2` = branch when **true**
(`beq`); `bc 4,0` = `bge`, `bc 12,0` = `blt`, `bc 4,1` = `ble`, `bc 12,1` =
`bgt`.

Verification: `cargo check --lib` -> `Finished`, 0 errors, 24 warnings
(baseline). No code changed, so the run only re-confirms the baseline.

Counts: 29 bodies — **0 FIXED**, 29 CORRECT, 0 UNSURE (plus the one UNSURE
carried over from lane J, `fn_80141580`, which is not a listing difference).

The audit found no listing-proven difference in these 29 bodies: every
offset, constant, branch, call target and argument register already matches
the shipped code. The notes below record the specific instructions checked so
a later lane does not have to re-walk them.

---

## FIXED

None. The residual medium/low bodies in these four files are all correct
against their listings.

---

## CORRECT — `src/game/worldmap.rs` (8)

### `0x80145E90` `wm_set_sound_by_mode` — worldmap
`r31 = 0x80375C20`; the three lazily-built id tables are `r31+0xE70`
(`0x80376A90`, stores `0xF1/0x109/0x10C` at `0x80145ED8..EE0`), `+0xE7C`
(`0x80376A9C`, `0xF2/0x10A/0x10D` at `0x80145F08..10`) and `+0xE88`
(`0x80376AA8`, `0xF3/0x10B/0x10E` at `0x80145F38..40`); the init flags are
`r13-0x536C/536B/536A` (`0x80145EB8/EE8/F18`). Mode fold `2 -> 0` when
`0x8005E740(+0xEA4)==0` (`0x80145F48..F60`). Mode 1 selects `+0x1090 == 0/3`
to `0x80376A9C`/`0x80376AA8`, else `0x80376A90`, and indexes by `+0x1564`
(`0x80145F78..FE8`); mode 2 uses `0xF6/0xF5/0xF4` by the same `+0x1090`
(`0x80145FF0..603C`). All `0x80057E70(actor,id,1|0)` calls match.

### `0x801092E0` `fn_801092e0` — worldmap
`mr r4,r3; lwz r3,-0x53D0(r13); b 0x80108F70` (`0x801092E0..92E8`): a tail call
with `(display, value)`, matching `call2(FUN_80108F70, display, value)`; the
callee is `void`, so dropping the tail `r3` is correct.

### `0x801079E0` `fn_801079e0` — worldmap
`source = [owner + slot*4 + 0xA8]` (`mulli r30,r4,12` / `lwz 0xa8(r7)` at
`0x801079F4..FA10`), shared `= [0x80322130 + (slot*3+column)*4]`
(`0x801079F8..FA14`). `fn_80107ab0(owner, column)` at `0x80107A18..A24`. The
no-text arm stores `shared` at `owner + slot*12 + column*4`
(`0x80107A84..A88`); the generate arm sums `strlen(source)+strlen(shared)+1`
(`0x80107A2C..A48`), allocates, stores the buffer at the same slot
(`0x80107A4C..A54`), clears it (`0x80107A5C..A64`) and concatenates with
`0x802E16E8(buffer,length,shared,source)` (`0x80107A68..A7C`).

### `0x801092A0` `fn_801092a0` — worldmap
`lwz r3,-0x53D0(r13)`; if zero skip; `bl 0x80108F30` (the four-byte branch to
`0x802D3370`) then `stw 0` back into the slot (`0x801092AC..92C0`). Rust calls
`0x802D3370` directly and clears the global; identical effect.

### `0x80108F70` `fn_80108F70` — worldmap
Scalar setup: `inset = [r2-0x5E00]` (0.0), bias `[r2-0x5DF8]` = `0x4330000000000000`
(2^52), margin `[r2-0x5DFC]` = 1.0 (`0x80108F78..8F98`); the two
`lhz`/`2^52`/`fsubs` conversions (`0x80108FAC..8FD0`) are the single-precision
width/height. Every GX call and immediate matches the Rust:
`0x801C9C10(f1..f6,0x08FD4)`, `0x801C9C60(0,0,w,h)` (`0x8FD8..FE8`),
`0x801C9D20(0,0)`, `0x801C1350(inset,margin)*3,&matrix` (`0x8FF8..9014`),
`0x801C9840(&m,1)`, `0x802C0B60(object,0)`, `0x801C6AC0(0)`, `0x801C4A20(1)`,
`0x801C47D0(0,1,4,0x3C,0,0x7D)`, `0x801C8110(0)`, `0x801C88F0(1)`,
`0x801C8790(0,0,0,0xFF)`, `0x801C82F0(0,0xF,2,8,0xF)`,
`0x801C8370(0,0,0,0,1,0)`, `0x801C8330(0,7,7,7,7)`,
`0x801C83D0(0,0,0,0,1,0)`, `0x801C8EB0(1)`, `0x801C8DC0(0,1,1,0xF)`,
`0x801C8E70(0,7,0)`, `0x801C86C0(7,0,0,7,0)` (`0x80109030..9128`);
`0x801C8920(inset*4,0,&fog)` (`0x8010912C..914C`), `0x801C8CB0(0,0,0)`,
`0x801C5860(0)`, `0x801C8F90(1)`, `0x801C8430(1,&colour)`,
`0x801C9940(0x80377C58,0)`, `0x801C9A60(0)`, `0x801C4070`, `0x801C37C0(9,1)`,
`0x801C37C0(0xD,1)`, `0x801C40B0(0,9,0,0,0)`, `0x801C40B0(0,0xD,1,0,0)`,
`0x801C5570(0x80,0,4)` (`0x80109150..91F4`). FIFO byte run
`0,0,0,0,1,0,1,0,1,1,1,1,0,1,0,1` at `0x80109200..923C` matches the array.

### `0x80147680` `fn_80147680` — worldmap
`flags = [r13-0x5700]`; `rlwinm r0,r0,0,27,27` = bit `0x10`
(`0x8014768C..694`). Guard `[+0x120C]==0 && [+0x120D]==0`
(`0x801476A0..6B8`); `0x800E0380([r13-0x5640],-1)` then
`0x800CE3C0(handle,0,0,0x10)`; returns 1 only when the last call is zero
(`0x801476BC..6E4`).

### `0x80128190` `fn_80128190` — worldmap
`0x8005E7A0(+0xEA4,0)`; zero -> event (`0x801281B4..1BC`). Non-zero:
`f1=[+0x10C]`, `f2=[+0x110]`, `f0=0.0` (`r2-0x5928` = `0x8042D758`),
`fmuls` then `fcmpo`; `4080 0014` (`bc 4,0`) branches to the event when the
product is `>= 0` (LT false, incl. NaN), and only a negative product falls to
`0x80048A60`; a non-zero result returns (`4082` at `0x801281E4`). The Rust's
`query!=0 && product<0 && call!=0 -> return` therefore matches exactly; the
event call is `slot 0x294, 0x80375C2C, arg` (`0x801281E8..8204`).

### `0x80101110` `fn_80101110` — worldmap
`manager=[r13-0x54E0]`; `[manager+0x2F8]`; `4080 0024` (`bc 4,0` = `bge`)
leaves the body when the word is `>= 0` (`0x80101120..12C`). Otherwise
`record=[manager+0x1D0]`, `0x801051C0([r13-0x5404], 12, r13-0x54E2,
byte[record+0x151], byte[record+0x152])`, then stores `r3` back at `+0x2F8`
(`0x80101130..14C`). Matches.

---

## CORRECT — `src/game/bases.rs` (20)

### `0x80677970` `fn_80677970`
`r6 = 0x807C9350`; `[r6+0x24..0x34]` = 1.0, 0.0, 24.0, 32.0, 48.0 (verified
in the ELF). Stores `+0xDC/E0/E4 <- 1.0`, `+0x320 <- 0.0`, `+0x324 <- 24.0`,
`+0x318 <- 32.0`, `+0x31C <- 48.0`, `+0xD0 <- 0.0`, `+0xD4 <- 24.0`,
`+0xD8 <- 0.0` (`0x806779A8..79CC`); `0x8008C3E0(actor+0x148,actor,0x807C9350)`,
`0x8008C330(actor+0x148)`, `0x80677870(actor)` (`0x806779D0..79E4`); returns 1.

### `0x80677A00` `fn_80677A00`
`0x80064F50(actor,0)`: non-zero returns 1 (`0x80677A1C..A2C`). `+0x3F4`
gate (`0x80677A30..A38`). `0x8006A4B0(&pos, actor+0xAC)`;
`0x80198C30([0x80429D60],0x295,&pos,0)` (`0x80677A3C..A60`);
`0x8006CED0(&p2,actor)`, `0x8016C890(0x807EB520,0,&p2,0,0)`
(`0x80677A64..A88`); `0x8006CED0(&p3,actor)`,
`0x80066630([0x80429D40],&p3,0,1,0)`, `0x80064D10(actor,1)`, return 1
(`0x80677A8C..AC4`).

### `0x80668720` `fn_80668720`
`0x801C0BD0(actor+0xAC/B0/B4, actor+0x7C)`; `lhz +0x104` -> `sth r1+8` ->
`0x8016EEF0(actor+0x7C,&angle)`; `0x8016A170(actor+0x40C,actor+0x7C)`;
`0x8016A150(actor+0x40C,actor+0xDC)`; vtable `[actor+0x40C]` slot `0x14`
with `r3=actor+0x40C`; returns 1 (`0x80668734..8798`).

### `0x806687A0` `fn_806687A0`
`[0x807C8D7C]` -> `+0x320/+0x324`; `[0x807C8D80]` -> `+0x318/+0x31C`
(`0x806687B4..7E0`). `rlwinm 24,29,31` is `(flags>>8)&7`, clamped to 0 above 4
(`0x806687D0..7E8`). Row `0x807C8D40+variant*12`: pane `+0`, object table `+4`,
count `+8` (`0x806687EC..804`); `0x80668670(actor,pane)` and
`0x80062600(actor,actor+0x418,actor+count*0xE4+0x418,table)` (`0x80668800..820`).

### `0x806905C0` `fn_806905C0`
Record `+0x20..+0x40` from `position`/`+0xE0`/constants `0x807C9D00` (0.0)
and `0x807C9D18` (1.0); `+0x38 = 0`, `+0x3A = angle` (`0x806905C8..630`).
`lwzu r12,0x1c` slot `0x0C`; `lwz r12,0xb4` slot `0x14`
(`0x80690634..660`). Lazy block `0x8082AF20` gets 1.5/1.5/1.0 (`0x80690664..694`;
constants `0x807C9D1C`/`0x807C9D18`). First matrix uses `pos.x,pos.y,7750.0`
(`0x807C9D20`) and `0x8016EEF0` with `-angle` (`0x80690698..6DC`); second uses
`(scale+[+0xE4],0,0)` and `0x801C0540(m,m2,m)` (`0x806906E0..700`).
`0x8016A170/0x8016A150(actor+0x74,...)`, `0x8000D500(&node,actor+0x74,0,2)`,
then the byte at `+0xE8` overwrites the low byte of `node[0]` and is published
through `0x801685E0(actor+0x74,0,2,&payload,0)` (`0x80690704..758`).

### `0x807482C0` `fn_807482C0`
`li r4,1; bl 0x807481B0; li r3,1` (`0x807482C0..82E4`); matches
`abi_call2(0x807481B0, actor, 1); 1`.

### `0x80745380` `fn_80745380`
`variant = [[0x80429DD8]+0x40]` (`0x807453AC..3B0`); first word
`[0x808107C8+variant*4]` -> `&local` -> `fn_80745490(actor,1,..)`
(`0x807453B4..3C8`); second word `[0x808107DC+variant*4]` ->
`fn_80745490(actor,2,..)` (`0x807453CC..3E4`).

### `0x80745410` `fn_80745410`
`0x80168400(actor+0x144)`; `0x8023B760(&model,0x80810934)`; clears bit
`0x8000` of the material's `+0x1A8` (`rlwinm 0,17,15` at `0x8074544C`);
`[0x808107F0+variant*8]` -> `+0x1F8`, `[0x808107F4+variant*8]` -> `+0x1FC`
(`0x80745454..470`).

### `0x80745490` `fn_80745490`
List `0x80168400(actor+0x144)`; per index, `0x8023B860(&list,index)`, entry
link `+0x3C` (zero -> base 0), node address `base+0x20`; argument = `[value]`;
`0x8023D3C0(&node,slot,&argument)` then `0x8023CA80(&node,0)`; loop re-asks
`0x8023B8C0(&list)` each iteration (`0x807454B4..5524`).

### `0x8078B1D0` `fn_8078B1D0`
`emitter = this+index*56`; two groups (`+0x4BC`, `+0x564`) each
`0x801680E0(b)`, `0x80168FE0(c)`, `0x80168520(host,0)`,
`0x80169F80(a,host,emitter)` (`0x8078B1F8..B290`). `fcmpo b,0.0`;
`bc 4,1` (`0x8078B2A0`) skips the spawn when `b <= 0`, so the spawn runs for
`b > 0` exactly as `0.0 < b`. Spawn `0x80103410([0x8042A26C],25,this+0x610,
0x8081973C,0,0)` and `[this+0x660]=r3` (`0x8078B2A4..2C8`); the
`[this+0x448]` guard forwards `f1..f3=a,b,c`, `r3=handle`, `r4=index-1`
(`0x8078B2CC..2E8`).

### `0x8078B460` `fn_8078B460`
`[0x8042CF6C]` is loaded into **GPR0** (`0x8078B478`) and stored by `stw`
to `0x808195A4` (`0x8078B4B0`); the adjacent `lfs` writes only FR0, so the
integer store is not dead. `0x808195B0/B4/B8` get `[0x807CFB84/B88/B8C]`
(`0x8078B498..4C8`); `0x80600160(0,0x8078B540,0x80832D38)` (`0x8078B4CC`);
`[0x80832D44]=[0x8042CF84]` (`0x8078B4D0..4E0`); the zero-byte arm copies
`0x807CFB48..5C` to `0x808195BC..D0` and sets the flag (`0x8078B4E8..524`).

### `0x807A5230` `fn_807A5230`
`other_actor=[other_record+4]`, `self_actor=[record+4]`; `+0xA1 |= 2`
(`0x807A5250..260`). `(byte[other+0x38C]-1)&0xFF <= 1` gate
(`0x807A5264..274`); first-name bytes compared signed and equal -> clear bit 0
of `+0x98` (`0x807A5278..2C4`); unequal calls other's `+0x3F0`; non-zero clears
`+0x98`, zero checks `[other+0x1090]!=3` and calls `0x807A5410(self_actor)`
(`0x807A52C8..5304`).

### `0x807A6BE0` `fn_807A6BE0`
Nine floats `+0x354..0x374` -> `+0x15C..0x17C` (`0x807A6C2C..C70`); `lwzu`
slot `0x14` on `+0xF8` (`0x807A6C74..C80`). Camera `[0x80429E00]`;
`f31=0.5*cy`, `f29=0.5*-cx`, negations (`0x807A6C84..CAC`); `0x802C6AE0` with
`+0x807D05A0/+8/+0xC` (`0x807A6CB0..CC0`). `0x800E2580` r3 -> `+0x78`, r4 ->
`+0x7C` (`0x807A6CCC..D24`); `0x800E26F0` fills three floats -> `+0x98/9C/A0`;
`0x800E27C0` -> `+0xB4`; `+0xA4 |= 1`; five zero words, `-100.0` at `+0x258`,
plane `+0x36C/370/374` -> `+0x25C/260/264` (`0x807A6CF4..6D68`); slot `0x14`
on `+0x1E0`, then `0x802BF420(fade,0,0,fade,+0x180)` (`0x807A6D6C..D94`).
Lazy `0x808333A0` <- 512/-640/0 (`0x807A6D98..DCC`); cache triple -> `+0x32C..`,
`+0x338/33C`, `c-100` at `+0x340`, plane -> `+0x344/348/34C`, slot `0x14` on
`+0x2C8`, `0x802BF420(fade,0,0,fade,+0x268)` (`0x807A6DD0..6E48`).

### `0x807A6E90` `fn_807A6E90`
`0x80164B20([actor+0x350])` -> `0x802BE880(actor+0xF8,&h1)`; slot `0x10` of
`[actor+0xA8]` with `(actor+0x70,&h1)`; `0x80164B20(1)` -> slot `0x28` of
`+0x180` and `0x802BE880(actor+0x1E0,&h2)`; `0x80164B20(2)` -> slot `0x28` of
`+0x268` and `0x802BE880(actor+0x2C8,&h3)` (`0x807A6EA4..F38`).

### `0x807A8920` `fn_807A8920`
Two-handle variant of `0x807A6E90`: `0x80164B20([actor+0x268])` ->
`0x802BE880(actor+0xF8,&h)` and slot `0x10` of `[actor+0xA8]`;
`0x80164B20(1)` -> slot `0x28` of `+0x180` and `0x802BE880(actor+0x1E0,&h)`
(`0x807A8934..8998`).

### `0x80128E60` `fn_80128E60`
`li r4,0x2C; bl 0x80056C70; stfs f31,0x2528(this)` (`0x80128E68..E84`);
matches `call2(0x80056C70, this, 0x2C); write_f32(this+0x2528, distance)`.

### `0x8073FDD0` `fn_8073FDD0`
Outer tiles `+0x480..+0x680` stride `0x20`; occupied and sign/zero-extended
lane `>= 4` (`0x8073FDE0..DF8`). Inner skip on same tile / empty; compares
`tile+0x18 >= other+0x18` (`cror 2,1,2`, `0x8073FE24..E2C`) and
`tile+0x14 <= other+0x14` (`cror 2,0,2`, `0x8073FE38..E40`); first match is
pushed (`0x8073FE44..E4C`). The final clear loop writes 0 at `+0x1C` of every
collected pointer (8-way unrolled `0x8073FEE0..FF24`, tail `0x8073FF44..FF50`).

### `0x807481B0` `fn_807481B0`
Loop runs while the pre-decrement `frames` is non-zero (`0x80748238..8240`).
Countdown `lhz +0x3A4`, `-1`, store, zero test (`0x807481DC..1EC`). Spawn
`0x80064610(455,[slot],this+0x394,0,0)`, then `0x80691F90(actor,remaining)`
when non-null (`0x807481F0..218`). Ring `0x80831750..0x80831780`, wrap and
reload `256` (`0x8074821C..234`).

### `0x807BF5A0` `fn_807BF5A0`
`reach = [+0x6FC]+[0x80821540]` (2400); `angle = [0x807D0B08]*[0x80821544]`
(28) (`0x807BF5CC..5E8`). `0x80237C40(angle)` feeds the **z** pair
(`+0x4C4`/`+0x63C`, `0x807BF5EC..630`); `0x80237BD0(angle)` feeds the **y**
pair (`+0x4C0`/`+0x638`, `0x807BF600..62C`); x pairs get `+0.0`
(`0x807BF60C..618`). All six stores at `0x807BF640..658` match.

### `0x807BEF60` `fn_807BEF60`
Nine-word rotate `+0x4C8..0x4E8 -> +0x1E8..0x208` starting at `+0x4D4`
(`0x807BEF98..F01C`), six-word copy `+0x628..63C -> +0x2F8..30C`, three-word
copy `+0x4C8..4D0 -> +0x310..318`. `0x80164B20([+0x4A8])`, slot `0x14` on
`+0x184`, `0x802BE880` (`0x807BF024..F04C`). `a,b,c,d` from
`0x803504E0/E2/EC/EE` through the `2^52` idiom (`0x807BF050..F0A8`). Wide arm
(`0x800B54B0==0`): `n = a*(d/c)` via `fdivs/fmuls/fctiwz`
(`0x807BF0B8..F0F8`), `srawi/addze` + `xoris` = `n/4`, `n4=4*(n/4)`,
`f=0.5*(e-n4)` (`0x807BF110..F134`), both `0x802D1210(0,f,a,n4,+0x20C/+0x31C,1)`
(`0x807BF13C..158`). Narrow arm stores `+0x240/350 |= 1`, `+0x214/324=c`,
`+0x218/328=d` (`0x807BF160..18C`). Then `0x802C6C70(16.0,+0x20C)`, clip
slot `0x10`, `0x80164B20(3)`, slot `0x14` on `+0x294`, `0x802BE880`;
`0x802C6C70(16.0,+0x31C)`, clip slot `0x10`; `0x80164B20(1)`;
`scaled = f` or `0x802DCC4C(f*[0x80428750]) as u32 as f32`
(`0x807BF21C..2B0`); `0x802BF420(e,0,0,scaled,+0x3A4)`,
`0x802BFFF0(0,0,f,e,+0x48C)`, colour block 0,0,6000,0,0,0,0,1,0,
`0x802C0150(+0x48C,&h)`, slot `0x28` on `+0x3A4`, slot `0x14` on `+0x404`,
`0x802BE880(+0x404,&h)` (`0x807BF2B4..F378`).
Note: `0x807BF110..114` is `srawi r0,r0,2; addze r0,r0`, i.e. signed
truncating `/4`, while the Rust writes `n >> 2`. `n = a*(d/c)` with `a,c,d`
all `u16`, so `n >= 0` (and `fctiwz` saturation gives `i32::MIN`, where
`MIN>>2 == MIN/4`); over the reachable domain the two are identical, so the
shift was left as is.

---

## CORRECT — `src/game/bosses.rs` (1)

### `0x80C51520` `fn_80C51520`
`scene = [0x8042A18C]`; `0x80100530(scene,route_name,0)`; count nodes via
`+0x60` links (`0x80C51534..580`); only `count > 2` acts (`0x80C51584..588`).
Allocate `0x18` (`0x80C5158C..598`). Animation call
`0x80105FD0(f1=[0x80C6C1A8+index*4], r3=block, r4=count-2,
r5=[0x80C6C390])`; `r6 = 0x80C6C194+index*4` is set by the caller but
`0x80105FD0` overwrites `r6` at its own `0x80106034` before any use, so
omitting it is behaviour-identical (`0x80C515A0..5C0`). Row handle at
`owner+index*4+0x0C` (`0x80C515C4..5D4`). Key track:
`0x80100530`, `[first+8]` -> `0x801006E0`, `0x80106D10`
(`0x80C515D8..610`); per further node `0x801006E0` and either
`0x80106D30` (last) or `0x80106280(anim,frame,&scratch)` with the old frame
(`0x80C51634..698`); finish `0x801062B0(anim)` (`0x80C516BC..6C0`).

---

## UNSURE / not addressable

- `0x80141580` `fn_80141580` (worldmap) — carried from lane J: the slot at
  `+0xE4` is tail-called with `LK=0` at `0x80141594`, so the slot's `r3`/`f1`
  becomes this body's return; the Rust declares `()`. Settling it needs a
  caller that consumes the result. Not a listing difference inside this body;
  left unchanged.
- Host-side ABI wrappers in these files are `# Confidence: medium` but have
  no original address, so they cannot be listing-decoded:
  `worldmap::call_f64_u32_u32_u32`, `worldmap::b244_element_slot_f32`,
  `bases::player_actor`, `bases::call0_f32`, `bases::call_f32_0`,
  `bases::call_f64_f32`, `bases::call_f64x5_u32x5`,
  `bases::call_f64x4_u32x8`, `bases::call_f32x3_u32x5`,
  `bases::call_f64x4_u32x5`. The three `call_f64x*_u32x*` helpers are
  currently unused (only their definitions appear), so no call-site evidence
  exists for their width split. `player_actor` is the inline expression of
  `0x80602460`/`0x80602DB0` per lane AJ and still needs those call sites.

## Remaining count

After this lane, **0 medium/low bodies with a claimed address remain
un-audited** in `src/game/worldmap.rs`, `src/game/bases.rs`,
`src/game/bosses.rs` and `src/game/enemies.rs`. The one open item is the
`fn_80141580` return-value question above; the ten host-side wrappers have no
listing of their own.
