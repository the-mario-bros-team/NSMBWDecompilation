# Lane J — `# Confidence: medium` bodies in `src/game/`

Scope: `src/game/worldmap.rs`, `src/game/bases.rs`, `src/game/bosses.rs`,
`src/game/enemies.rs`. `src/game/player.rs` was not touched.

Decoding: `main.dol` (`work/dol/main.elf`) for `0x800xxxxx`, and
`work/rels/elf/d_basesNP.elf` / `d_enemiesNP.elf` / `d_en_bossNP.elf` for the
REL bodies. Every body below was walked to its own `blr`/tail branch with
`STOP=0`, and float/immediate constants were read from the ELF data segments
(`work/audit/_elfread.js`). Edits are listing-only.

Verification: `cargo check --lib` -> `Finished`, 0 errors, 24 warnings (baseline).
The worktree also contains other lanes' in-progress edits (`src/menus/*`,
`src/ui/*`, `src/resource/*`, `src/world_map/*`); they were not touched.

Counts: 46 bodies — 4 FIXED, 41 CORRECT, 1 UNSURE.

---

## FIXED

### `0x801430E0` `fn_801430e0` — `src/game/worldmap.rs:11347`
Verdict: **FIXED** (float association).
`0x801431F0` `fdivs f5,f3,f6` = (high-low)/scale; `0x8014320C`
`fadds f1,f3,f4` = owner.y + patch/scale; `0x80143218` `fadds f31,f5,f1`
= (high-low)/scale + (owner.y + patch/scale). The Rust summed
`a + owner.y + patch` (left-associative), which rounds `(a + owner.y)` first.
The owner.y/patch group is now formed before the high-low term. The
int->single conversions (`lfd`/`xoris 0x8000`/`fsubs` against
`0x8042D7A0`) and the `/4096.0f` (`0x8042D798`) division are unchanged
because 4096 is a power of two and the existing f64 division is exact.

### `0x80103410` `fn_80103410` — `src/game/worldmap.rs:11745`
Verdict: **FIXED** (argument shift).
The 16-byte wrapper is `mr r9,r8; mr r8,r7; li r7,0; b 0x80103440`
(`0x80103410..0x80103420`). The target stores `r27`(r5)->+0x08,
`r28`(r6)->+0x0C, `r30`(r8)->+0x10, `r31`(r9)->+0x14, `r29`(r7)->+0x18
(`0x801034A0..0x801034B4`). So the target's `p5` is 0, `p6` is the
wrapper's incoming `r7`, `p7` the wrapper's `r8`, and the incoming `r9` is
dropped. The call was `wm_effect_slot_alloc(base,tag,p3,p4,p5,p6,p7)`; it is
now `(base,tag,p3,p4,0,p5,p6)`, and `p7` is explicitly unused.

### `0x80A3CDD0` `fn_80a3cdd0` — `src/game/enemies.rs:8311`
Verdict: **FIXED** (float association).
`0x80A3CDF4..0x80A3CE08`: `f1 = x*x`, `f0 = y*y`, `f2 = z*z`,
`f0 = fadds(f1,f0)` (x²+y²), then `f1 = fadds(f2,f0)` (z²+(x²+y²)).
The Rust expression `z*z + x*x + y*y` grouped `(z²+x²)+y²`; it now builds
`z*z + (x*x + y*y)` before the f64 widening for `0x802E8868`.

### `0x80B2A360` `fn_80b2a360` — `src/game/enemies.rs:23629`
Verdict: **FIXED** (pointer reload).
The first "player inside band" byte is written through a pointer loaded once
(`0x80B2A3AC` `lwz r4,-0x9DD0(r13)`, `0x80B2A3B8` `addis r3,r4,9`,
`0x80B2A3C8` `stb 0,0x9CB(r3)`). The success store reloads the global:
`0x80B2A46C` `lwz r3,-0x9DD0(r13)` then `0x80B2A470/474`. The Rust reused the
cached `stage`; the second store now re-reads `0x80429DD0`.

---

## CORRECT

### `0x801025D0` `fn_801025d0` — `worldmap.rs`
Four global stores: `0x80321404 <- r2-0x6114` (`0x801025F8/600`), and the
three singles at `r6+0x18/0x1C/0x20` = `0x80321410/14/18` from
`r2-0x5F3C/38/34` (`0x801025DC/5E8/5F0`, stores `0x80102618..620`). Call
`0x802DC780(0, 0x80102640, 0x80373D70)` at `0x80102624`, then
`SDA_54C0 <- r2-0x60FC` at `0x80102628`. The Rust's `read_u32`/`write_u32`
around the `lfs`/`stfs` pairs is bit-identical.

### `0x80114AC0` `fn_80114ac0` — `worldmap.rs`
Constructor: `0x801628C0(0x6B8)`, `0x80066FC0(object)`, vtable
`0x80323890` at +0x60, then the +0x3D0/+0x3F0/+0x440/+0x460/+0x58C
sub-objects in the listed order (`0x80114AEC..B64`); `0x802D7AA0` and
`0x80329958` at `0x80114B58/B64`; zero stores to +0x6A0..+0x6B0
(`0x80114B68..B7C`). All match.

### `0x801232B0` `fn_801232b0` — `worldmap.rs`
`0x801628C0(0x430)`, `0x80066FC0(object)` (r3 preserved), vtable
`0x80324770` at +0x60 (`0x801232D8/E4`), `0x80069020(+0x3F0)`, vtable
`0x80317860` at +0x40C, `stfs` of `r2-0x5A10` (0.0) at +0x41C, zero words
+0x420/+0x424 (`0x801232EC..308`). The `stfs`/`write_u32` difference keeps the
same bits.

### `0x801432F0` `fn_801432f0` — `worldmap.rs`
`0x8013AAA0(object)`; `0x80056BD0(found)` only when found != 0; `0x9C0001`
stored to `layout` when it returns 0 (`0x80143314..334`); `0xFF` at +0x285;
`0x80056CB0(object,0x47)`; `0x8012DBE0(object)`; vtable+0x6C call then
`lbz 0(r3)` -> +0x285 (`0x8014335C..374`); the `10`/`0x48` chain at
`0x80143378..3AC` selects the `1` vs `0` arm exactly as the Rust `if/else`;
the `0x801430E0(object,second,layout)` call and conditional
`0x80056C70(object,0x47)` are literal (`0x801433B4..3E8`).

### `0x80125D90` `fn_80125d90` — `worldmap.rs`
`0x80125F10(object)` -> `player`; `0x80125F70`/`0x80056CF0(player,0x4B)`
select `kind`; the `0x1090` switch produces 1/0/3 (`0x80125DBC..E10`).
Table at `r1+0x10`: constants read from `0x8042D728` (6), `0x8042D72C` (7),
`0x8042D6F4` (1), `0x8042D730` (3), `0x8042D734` (12), `0x8042D738` (15),
repeated 6/15; `rlwinm r0,r0,3` and the two `lfsx` bases
`0x80125E14..E5C` match `table[kind*2]`/`[+1]`. Index 1 does
`x *= -1; y = 0.0` and index 2 `x = 0.0; y *= -1`
(`0x80125E8C/EA8`, constants `0x8042D73C` = -1, `0x8042D6E0` = 0); the final
`obj+0x3A0/3A4/3A8` adds are `0x80125EBC..EE8`. Table values verified in the
ELF.

### `0x801468D0` `fn_801468d0` — `worldmap.rs`
The `0x1090 == 3` short circuit is `0x801468EC..90C`; the flag tests run
`0x36,0x33,0x34,0x37,0x35` and set `blocked` (`0x80146914..978`); the
forward is vtable(+0x60)+0x400 with `r3=actor, r4..r6`, `f1=f30`, `f2=f31`
(`0x80146988..9AC`). Matches.

### `0x8012F6D0` `fn_8012f6d0` — `worldmap.rs`
Guard `0x80056CF0(actor,0x3B)` (`0x8012F700`); scale by
`0x802F5784` and immediate `stfs` (`0x8012F710..724`); the
`< 0` / `|arg2| <= 0x802F578C` gate (`0x8012F728..750`); the second
`< 0` gate (`0x8012F754..770`); `arg2*arg1 > 0` then `|arg2| > 0.5`
(`0x8012F768..788`); multiply by `0x802F5788` (`0x8012F78C..79C`); clamp to
`0x802F5774 - 0x5890` with sign preserved (`0x8012F7A0..7E0`). All branches,
`fabs`/`frsp` and constants match.

### `0x80111F00` `fn_80111f00` — `worldmap.rs`
`scene = *(r13-0x5880)`, `camera = *(r13-0x58B0)`; `camera+0x8FEA8`
(`0x80111F1C..2C`); `0x80082240(scene, this+0xAC)` (`0x80111F28..30`);
`fsubs`+`fabs` against `scene+0x40` (`0x80111F34..4C`); the two arms return
`camera_x` or call `0x80082240` again (`0x80111F54..68`). The second call keeps
the same `r3=scene` and `f1`, as the Rust does.

### `0x80141580` `fn_80141580` — `worldmap.rs`
Verdict: **UNSURE** (tail-call return). `0x80141580` stores `r4` at +0x14E0,
loads slot `+0xE4` of `vtable=*(object+0x60)`, sets `r4=value`, `r5=0`, and
`bcctr 20,0` at `0x80141594` **with LK=0**: this is a tail call, so the
slot's `r3`/`f1` becomes this function's return. The Rust declares `()`. The
slot's prototype is not recoverable from this body. Question: does any caller
of `0x80141580` consume its `r3`/`f1`? If yes, the body must return the slot
result (and the name table row needs the matching signature). Code left alone.

### `0x80143410` `fn_80143410` — `worldmap.rs`
Guard `0x8012DCC0(object)` (`0x80143434..43C`); `0x80142510(object,
[object+0x1090], 0)` (`0x80143440..450`); signed `shared+0xC < entry+0x2C`
compare (`lwz`/`cmp` at `0x80143450..45C`); stores `entry+0x14`/`+0x18` at
`0x80143464..470`; `+0xC = old+0xC000` (`0x8014347C..488`), `0x9C0001` at
`layout+0`, and `shared+8 += 0xC000` (`0x80143490..49C`). Matches.

### `0x80110170` `fn_80110170` — `worldmap.rs`
Constructor over `0x8A0` bytes: the vtable/field/sub-object sequence at
`0x80110198..102B0` matches every store in the Rust (including the
`0x80303408` vtables at +0x5C4/+0x5FC/+0x6F8, the `0x803295D8`/`5478`/`5478`
pairings at +0x634/+0x660/+0x68C/+0x730, `0x8016A740(+0x834)`, and
`0x80317860` at +0x850). `+0x860` is `stfs` of `0x8042D370` = 0.0
(`0x8011029C..A8`); the Rust copies the same zero bits.

### `0x8014B430` `fn_8014b430` — `worldmap.rs`
`0x8014B438` `cmpi r3,0` skips on null; `0x8014B44C..450` `cmpi r4,0` +
`bc 4,1` skips when `arg <= 0`; call `0x802B9280(this)` at `0x8014B454`;
`mr r3,r31` returns `this`. Matches.

### `0x80145520` `fn_80145520` — `worldmap.rs`
Guard `0x80056CF0(this,1)` (`0x80145528..540`); the two setups and
`0x80056CB0(this,138)` (`0x80145544..55C`); flag `69` gate
(`0x80145560..570`); `0x8013ABA0`; `lha` of +0x100/+0x102/+0x104 and
`sth` at r1+0x10/12/14 (`0x8014557C..594`); `0x80129910(this)` then
`angle_y += offset` (`0x80145598..5B8`); position +0xAC/B0/B4
(`0x801455A4..5C4`); `0x801459B0(scale, this)` (`0x801455C8`); the packed
`0x800D6F40(this+0x2A60, pos, rot, scale)` from `r1+8/18/24`
(`0x801455CC..5F4`); vtable+0x120 and fallback `0x800583A0`
(`0x801455F8..618`); `0x80128FC0(this,0)`, `0x80129220(this,0)`,
`0x800D7000(this+0x2A60)`. Matches; the callee `0x8016EF50` reads the
rotation slots with `lhz` (`0x8016EF78/84/98`), so two-byte locals are enough.

### `0x8064B910` `fn_8064b910` — `bases.rs`
`value = 0x8064BAA0(this)`; `span = [this+0x3A0]`; the unsigned
`value < span` arm (`0x8064B938..958`) stores `value` and `span-value`;
`value < span+10` arm (`0x8064B95C..988`) stores `value-span` and
`span+10-value`; the `>= span+10` arm (`0x8064B98C..9B0`) stores
`value-(span+10)` and `span+[this+0x3A4]+10-value`. The Rust's extra
`value < span ||` disjunct is dead in that `else` and does not change the
result; the returned 0/1/2 and all stores match.

### `0x80748510` `fn_80748510` — `bases.rs`
`0x807485D0(actor,player)`; `inside==0` path (`0x80748584..5A4`);
`child=[+0x398]`; `0x80162D00(child)`; `[live+0x438]=1` (`0x8074859C..5A0`);
the reset `+0x398=0`, `+0x39C = lha +0x39E` (`0x807485A8..5B4` and
`0x80748570..57C`); `inside!=0 && child==0`: `lha +0x39C`, signed `<=0` test
(`0x8074853C..544`), `0x80748750(actor)` or decrement (`0x80748548..55C`).
Matches; `sth` of the `lha` low half is the same bits as `read_u16`.

### `0x80748750` `fn_80748750` — `bases.rs`
`relative = [scene+0x38] - [*(0x80429DD0)+0x8FEA8]` (`0x8074876C..788`);
side = `relative >= 0x807CE4A0` (the `mfcr`/`rlwinm 1,31,31`/`cntlzw`
sequence at `0x8074878C..7B4`), 0/1 as in the Rust; spread =
`0x807CE4A8 * [scene+0x40]` (`0x807487BC`); signed byte from
`0x8042C1A0+side` (`0x807487B4..7D4`); the
`0x43300000`/`xoris 0x8000` double minus `0x807CE4B8` (`0x807487D0..7F0`);
position[0] = `(scene+0x38 + spread) + facing*(0x807CE4AC+spread)`,
position[1] = `[actor+0xB0]`, position[2] = `0x807CE4B0`
(`0x807487D8..814`); `0x80064680(0xE0,actor,0,pos,0,0)` (`0x80748818`);
returns `[spawned]` or 0. Matches.

### `0x80740370` `fn_80740370` — `bases.rs`
Outer loop `this+0x680 .. +count*4` (`0x807403AC..3C8`, `0x80740428`);
`lha [entry+2]` and budget `[entry+0x14]` (`0x807403D4..3DC`); budget
`>= budget_base` (`0x80740418..420`) and `slot != 16` (`0x807403E4`);
`lha [scratch+0x74C] -> 0x8015F4F0(&local, angle, 0x200) -> sth`
(`0x807403EC..414`, `budget_base += 8.0`); cursor store/mask
(`0x80740430..44C`); ring2 write (`0x80740454..460`); the `(16-slot)>>3`
8-way unrolled backfill with `source = (source-2)&0x3F`
(`0x80740468..53C`) and the `&7` tail (`0x8074053C..564`). Matches.

### `0x80745270` `fn_80745270` — `bases.rs`
`b 0x80745550` is a direct call (`bl`) in Rust; `li r3,1` at `0x80745284`
before `blr`. The Rust returns nothing, but the original's `1` is dead as the
declared return is void and no caller consumes it; the call itself forwards
`r3=actor`. Correct in effect.

### `0x807BE750` `fn_807be750` — `bases.rs`
`params & 0xF` / `(params>>4)&0xF` (`0x807BE774..79C`); `0x807BEAF0(screen)`
and `0x807BEF60(screen)` (`0x807BE7A0..7A8`); `0x80102660(*(0x8042A234),
[screen+0x4A8], screen)` (`0x807BE7AC..7BC`); the course row at
`0x803504E0 + world*12` (x = `lhz` at +0, z at +2) converted through
`0x807D0AE8` and stored at +0x214/+0x218 (`0x807BE7D0..848`), and repeated at
+0x324/+0x328 (`0x807BE858..898`); +0x224/+0x228 and +0x334/+0x338 get
`0x807D0AC8` (1.0) and `0x807D0ADC` (20000.0) (`0x807BE7EC..854`,
`0x807BE87C..898`); +0x730/+0x734/+0x738 come from
`0x80377DC8/+4/+8` (`0x807BE89C..8B4`); the per-course cameras at
`0x80821540+course*0x40` and `+0xB0` (`0x807BE8D0..8DC`), the
`0x80164B20(5+i)` holder and `0x80253C70`/`0x80253950` (`0x807BE8E0..91C`),
and the 44-byte record (`+0`, `+0x10..0x18`, `+0x28`) at
`0x807BE920..948`. All constants read from the ELF.

### `0x807BEC10` `fn_807bec10` — `bases.rs`
Copies B -> +0x4EC/+0x4F0/+0x4F4 (`0x807BEC94..CB4`); the two target triples
from `0x8082154C..54` (all 0.0) plus +0x6A4/6A8/6AC and +0x730/734/738 with
the exact grouping (`0x807BECB8..CF8`, `0x807BED98..EE04`); lerp
`old*(1-t) + target*t` at +0x4D4..+0x4E8 (`0x807BED0C..E40`,
`0x807BED8C..E40`); `0x801C1650(+0x4EC,+0x4E0)` then `0x802BE470`
(`0x807BEE44..E4C`); threshold `0x807D0AF0` (0.1) compare
(`0x807BEE50..E5C`); the snap-back + effect release with
`[+0x740] >= 0` (`0x807BEE60..EA8`); the `0x807C1470` predicate is exactly
`[+0x6A0] == 3` (`0x807C1470..480`); the else branch's `< 0` test and
`0x80105440(*(0x8042A27C),0x6D,0,this+0x4B0,1,1)` (`0x807BEEAC..EE8`).
Matches.

### `0x8078B120` `fn_8078b120` — `bases.rs`
`neg r0,r4; or r0,r0,r4; rlwinm r4,r0,1,31,31` is exactly the sign-bit
nonzero test (`0x8078B12C..140`); `lfs f1,0x807CFB64` (5.0) then
`0x80789B80(5.0, this, index)` (`0x8078B13C..154`); pointer table
`0x80819658 + 4*index` and `0x8023A0B0(this+0x60C,name)`
(`0x8078B158..16C`); `mulli index,56` target `this+0x44C`
(`0x8078B178..190`); `0x801651F0(target,+0x610,&handle,0)` and
`0x80169F80(5.0,+0x610,target)` (`0x8078B194..1A8`). Matches.

### `0x806E4A00` `fn_806e4a00` — `bases.rs`
Four `stfs` from `0x807CBC88`/`0x807CBC8C` to +0x320/+0x324 and
+0x318/+0x31C (`0x806E4A14..A30`); `0x806E48D0(this)`;
`0x80062600(this, this+0x418, this+0x4FC, 0x8082E1B0)`; returns 1
(`0x806E4A34..A54`). Matches.

### `0x807484C0` `fn_807484c0` — `bases.rs`
`player = 0x807486E0(actor)`; `player != 0` -> `0x80748510(actor,player)`,
else `0x80064D10(actor,0)` (`0x807484D4..4F8`). Matches.

### `0x807485D0` `fn_807485d0` — `bases.rs`
`stage=*(0x8042A1C8)`, `table=*(0x80429E98)`, record =
`table + 944*byte[stage+0x120E]`, record=0 when `[+0x2C]==0`
(`0x80748610..638`); `0x8008E890(record, [this+0x394]&0xFF, &rect)`
(`0x80748638..644`); x0/y0 from rect[0]/[1], x1=x0+w, y1=y0-h
(`0x80748648..660`); `0x80101AA0(other+0xAC)` (`0x80748664..66C`); the four
ordered compares `x0<=x`, `x<=x1`, `y0>=y`, `y>=y1`
(`0x80748668..69C`). Matches.

### `0x807452A0` `fn_807452a0` — `bases.rs`
`rlwinm r0,r0,3,21,28` = `(word & 0xFF)*8` (`0x807452BC..C4`); table base
`0x808107C4`, x from `+0x54`, y from `+0x58` (= `0x80810818/1C + v*8`)
added to `actor+0xAC/0xB0` (`0x807452D8..2F0`); z = `[+0xB4]`
(`0x807452C0`); `0x801C0BD0(x,y,z,actor+0x7C)` (`0x8074530C`); `lha` of
+0x100/+0x102/+0x104 repacked into `r1+8/0xC/0x10` and
`0x8016EF50(actor+0x7C, &x, &y, &z)` (`0x80745310..338`) — the callee reads
`lhz` from each pointer, so the two-byte locals match; then
`0x8016A170(+0x144,+0x7C)`, `0x8016A150(+0x144,+0xDC)`,
`0x8016A1A0(+0x144,0)` (`0x8074533C..35C`). Matches.

### `0x8073F810` `fn_8073f810` — `bases.rs`
`key -> 0x8023B300`; `offset=[resolved+8]` (`0x8073F82C..840`); 16-entry
loop over `base+0x74C`, `lha`, delta, table `0x807CDF28+4*i`, compare via
`0x802E1AB4` (`0x8073F848..8C0`); on match `0x801C0500(target,&0x50 buf)`,
`sth delta` and `0x8016EEF0(buf,&delta)`, then copy back
(`0x8073F880..8AC`). Matches; `i16` wrapping subtraction is the `sth` of the
32-bit `subf`.

### `0x80C512F0` `fn_80c512f0` — `bosses.rs`
`rlwinm r0,r4,2` -> `word = [this+index*4+0x14]`; `li r4,-1`;
tail `b 0x80103DB0` (`0x80C512F0..300`). The Rust's `call2(0x80103DB0, word,
-1)` returns the tail target's `r3`. Matches.

### `0x80C56B90` `fn_80c56b90` — `bosses.rs`
`0x80C56B20(r3,r4)` then eight `and.` tests of bits 0..7 returning the bit
index, else 8 (`0x80C56B9C..C68`). The disassembler prints `and`; the raw
opcodes end in `...39` (record form) and set CR0. Matches.

### `0x80C517F0` `fn_80c517f0` — `bosses.rs`
Signed `[this+0x5C] < 0` -> end (`0x80C51808..0C`); else
`0x801055D0(*(0x8042A27C), [this+0x5C])` and `-1` (`0x80C51810..20`).
Matches.

### `0x80C55A90` `fn_80c55a90` — `bosses.rs`
16-byte stack block; slot +0x5C of `*(object+4)` with `r3=&block`
(`0x80C55AAC..ABC`); slot +0x70 with `r3=value, r4=object, r5=&block`
(`0x80C55AC0..AD8`). This is exactly `vcall1(object+4,0x5C,block)` and
`vcall3(object+4,0x70,value,object,block)`; the first call fills the block
before the second reads it.

### `0x80C516E0` `fn_80c516e0` — `bosses.rs`
`0x802B9210(0x38)` then `0x80103AC0(allocation)` when nonzero
(`0x80C51704..714`); handle -> `[this+index*4+0x14]` (`0x80C51718..728`);
descriptor words: value at +0, `0x80C6C194/98/9C` at +4/+8/+0xC,
`fctiwz` of `0x80C6C1A4` at +0x10 (`0x80C51738..758`), `0x80C6C1A0` at
+0x14, and `0x80377DC8/CC/D0` at +0x18/+0x1C/+0x20
(`0x80C51750..784`); `0x80103D40(handle,&descriptor)`. Matches.

### `0x80C56E00` `fn_80c56e00` — `bosses.rs`
`ctr=4` double-unrolled 8-iteration loop: `-1` words at +0x194+8n
(`0x80C56E24/70`), zero bytes at +0x1B4/+0x27C, and the three
`0x80377DC8/CC/D0` triples at +0x1BC/+0x21C with a 0xC stride
(`0x80C56E34..6B0`). Matches.

### `0x80A30CB0` `fn_80a30cb0` — `enemies.rs`
`lwzu r12,0x544(r3)` advances `this` and loads the vtable; slot +0x14;
call with `r3=this+0x544`; returns 1 (`0x80A30CBC..CD0`). Matches.

### `0x80A30CE0` `fn_80a30ce0` — `enemies.rs`
`owner=0x8016A5D0()`; unsigned `[this+0x538] != owner`; vtable
`[this+0x544]`, slot +0x10, `r3=this+0x544`; returns 1
(`0x80A30CF4..D1C`). Matches.

### `0x80AEDA60` / `0x80AEDA90` `fn_80aeda60` / `fn_80aeda90` — `enemies.rs`
Both set `r5=r3; r3=r4; r12=r5+K` and `bl 0x802DCBFC` with `r4` still the
incoming `r4` (`0x80AEDA68..A78`, `0x80AEDA98..AA8`), so
`(r3,r4,r5)=(object,object,interface)` with K=0x18/0xC.
`interface_call_thunk(interface, object, K)` matches.

### `0x80B15A50` `fn_80b15a50` — `enemies.rs`
`f4 = -f1`, floats from `0x80B32220/24/28` (2.0, 0.0, 12.0)
(`0x80B15A58..A84`); `r3=this+0x558, r4=this, r5/r6=0, r7=0x80B15AD0,
r8=3, r9/r10=0` and `0x8007FA40` (`0x80B15A7C..AA0`); `[this+0x628]=1`;
`0x8007F900(this+0x558)` (`0x80B15AA4..AB0`). Matches.

### `0x80A9FF20` `fn_80a9ff20` — `enemies.rs`
`0x80096F60(actor)`; flag 1 via `0x80070CB0(actor+0x1EC)` and
`[+0xEC] = 0x80B2F2F4` (`0x80A9FF44..64`); flag 2 via
`0x8006EF40(actor+0x1EC,0)` (`0x80A9FF68..7C`); side from
`actor+0xAC - actor+0x238 < 0x80B2F2F4` (the `mfcr`/`rlwinm` at
`0x80A9FF80..A0`); the signed-byte double ladders at `0x80A9FFA4..3C` and
`0x80A9FFF0..34` with bias `0x80B2F338`; flags 4 and the `+0x274` OR
(`0x80A9FFE0..4C`); `0x80AA0080(0x80B2F2E0, actor, actor+0xAC)`
(`0x80AA003C..54`). Matches. The `+0xEC`/`+0x318` word-vs-float copies keep
identical bits.

### `0x800645E0` `fn_800645e0` — `enemies.rs`
`b 0x8006CA40` -> `b 0x80162210`, and `0x80162210` is `blr`. The collapsed
`call1(0x80162210, this)` therefore returns `this` exactly as the original
does; no intermediate frame or argument change exists.

### `0x80A9FDE0` `fn_80a9fde0` — `enemies.rs`
Box at `r1+8` = `{+0x320, +0x324, 0x80B2F350*+0x318, 0x80B2F350*+0x31C}`
with two `fmuls` (`0x80A9FDF4..E28`); `0x80064DA0(actor, actor+0xAC,
&box, byte[actor+0x349])` (`0x80A9FE2C..E30`); on hit
`0x80064D10(actor, byte[actor+0x390])` and return 1/0
(`0x80A9FE34..E54`). Matches.

### `0x800968E0` `fn_800968e0` — `enemies.rs`
`entry = *(0x802F0490 + [this+0x510]*4)`; `value_sign = srawi value,31`
(0/-1); `entry_sign = rlwinm entry,1,31,31`; `subfc` sets CA for
`value >= entry` (unsigned); `adde r3,r5,r3` adds both and CA
(`0x800968E0..904`). The Rust's three-term wrapping sum matches.

---

## Not changed / notes
- `0x80141580` (`fn_80141580`) is the only UNSURE; see above.
- No bodies in these four files use `read_u32(..) as f32` without the
  bit-preserving intent except where the listing itself is `lfs`; those copies
  are bit-identical and were left as words.
- `fn_801430E0`'s int->single conversions and `fn_80A3CDD0`'s `frsp` were kept
  in the existing helper forms: the bias constants (`0x8042D7A0`) and
  `0x802E8868`'s `f1` return are already modelled.
