# Lane AU — remaining `# Confidence: medium` bodies in `src/game/`

Scope: `src/game/worldmap.rs`, `src/game/bases.rs`, `src/game/bosses.rs`,
`src/game/enemies.rs`. Bodies already settled by lanes J/AJ (and the earlier
world-map/bases lanes) were skipped. `src/game/player.rs` was not touched. Only
`worldmap.rs` was edited.

Decoding: `work/dol/main.elf` for `0x800xxxxx`, and
`work/rels/elf/d_basesNP.elf` / `d_enemiesNP.elf` / `d_en_bossNP.elf` for the
REL bodies. Each body was walked to its own `blr`/tail branch with `STOP=0`.
Float and word constants were read from the ELF data segments with
`work/audit/_au_elfread.js`. Branch polarity uses the confirmed encoding
`0x4082 = bc 4,2 = bne` (branch if the CR bit is false) and
`0x4182 = bc 12,2 = beq` (branch if true), checked against the bodies below.

Verification: `cargo check --lib` -> `Finished`, 0 errors, 24 warnings
(baseline). The tree also carried other lanes' in-progress edits
(`src/render/gx_band.rs`, `src/resource/archive.rs`, `src/world_map/*`,
`src/game/bosses.rs`); they were not touched.

Counts: 23 bodies — 3 FIXED, 20 CORRECT, 0 UNSURE.

---

## FIXED

### `0x8013AD30` `fn_8013ad30` — `src/game/worldmap.rs:15794`
Verdict: **FIXED** (two float-width bugs).
`0x8013AE24` `bl 0x801396C0` follows `lfs f1,[0x80325340+0x58]` (3.0) and
`fadds`-built `f2`; `0x801396C0` itself does `fmr f31,f2` / `fadds` /
`fmuls`, i.e. it reads f1/f2 as **single**. The call was
`call_f64_f64_u32_ret(.., 3.0f64, sidef64, ..)`, handing doubles to a single-
precision callee. Now `crate::game::bases::call_f32x2_u32(0x801396C0, 3.0,
side, this)`. Likewise `0x8013AEEC..0x8013AF00` loads f1/f2/f3 with `lfs` and
calls `0x801C0BD0`, whose body at `0x801C0BD0` immediately `stfs` f1/f2/f3;
the Rust used `call_f64_f64_f64_u32`. Now `call_f32x3_u32`. The remaining
offset math (`0x8013AF70 ff.`) is single precision and matches.

### `0x8004FFA0` `fn_8004ffa0` — `src/game/worldmap.rs:20010`
Verdict: **FIXED** (probe operands + three float widths + `found` mask).
1. `0x80050084..0x8005011C`: the distance vector is built from the stored new
   position minus the anchor: `fsubs f2,f3,f2` with `f3 = pos.z + dz*k`,
   `f2 = anchor.z`, etc. The Rust used `shift - raw` (algebraically equal but
   not the same rounding). Changed to `(px+shift0)-anchor0`, etc.
2. `0x800501D4` `bl 0x8015F470` takes f1/f2 loaded by `lfs` (height, 0.75);
   the Rust passed f64. Now `call_f32x2_u32`.
3. `0x800501E8` and `0x80050218` call `0x801C0BD0` with f1..f3 from `lfs`;
   now `call_f32x3_u32` (both sites).
4. `0x8005003C/0x80050078` normalise the probe result to 0/1 in r31
   (`li r31,1` only after a nonzero result), and `0x80050158` compares
   `cmpi r31,1`; the Rust kept the raw helper return. `found` is now a
   `bool` (`call3(..) != 0`).

### `0x8011CC80` `fn_8011cc80` — `src/game/worldmap.rs:37658`
Verdict: **FIXED** (wrong operand).
`0x8011CD68` loads `f1 = [object+0xAC]`, `0x8011CD6C` loads
`f0 = [object+0x5A8]`, and `0x8011CD78` `fsubs f1,f1,f0` forms the difference
that selects the range entry (`rlwinm ...,3,29,29` at `0x8011CD90` yields 4 for
LT). The Rust wrote `ground - ground` (always 0); changed to `current - ground`.
All other guards, name constants (`0x803759B8`/`58F8`/`5638`/`5A78`) and stores
match.

---

## CORRECT

### `0x801438A0` `fn_801438a0` — worldmap
Every call (`0x800D1640`, `0x801465D0`, `0x80147560`, `0x80147820`,
`0x801414C0`, `0x800540F0`, `0x80056CF0`, `0x800D6E90`, `0x8004D5C0`,
`0x8013CE00`, `0x801299C0`, `0x801436F0`, `0x80145CC0`, `0x80139950`,
`0x8004DD00`, `0x8004E360`, `0x80141E30`, `0x80143790`, `0x801451F0`,
`0x8005E7A0`, `0x80047440`, `0x80056E40`, `0x80057D70`, `0x80142030`,
`0x80053740`, `0x80142660`, `0x800543E0`, `0x80055EF0`, `0x80056C70`,
`0x8005E3B0`) and the `+0xEC < 0.75` (`0x8042D9BC`) gate match
(`0x801438B4..0x80143A74`). The `0x3D4` slot is `vcall` as modelled.

### `0x80143A90` `fn_80143a90` — worldmap
Masks `0xF`/`0xC`/`0x3`/`0x30` (`0x80143AD0..B14`, `ori 0x800/0x2000/0x8000/
0x4000/0x10000/0x180000`); the `xoris 0x8000` + bias `0x8042D7A0`
(`2^52+2^31`) conversion of `+0x10C0` scaled by `0x8042D7C0` = 0.7
(`0x80143B2C..B90`), the `record[3] < limit` clamp and the four hit-bit
`oris` ladders (`0x80143BA8..C14`) are literal.

### `0x80143C30` `fn_80143c30` — worldmap
The whole ride machine matches: `0x80056BD0`/`193` (`0x80143C44..58`), flags
`0x8000/0x40000/0x2` (`0x80143C5C..8C`), `+0x2A8E = 10` (`lha`), the
`+0xEC < 0` (`0x8042D758`) / `+0x2A8E == 0` arm with `0x1138` copy and
`0x2_0001`, `0x80_0000`, clears `0x4000`/`0x10000` (`0x80143CB8..D2C`), the
`0x0800_0000` arm with `0x1144` and clear `0x3800_0000` (`0x80143D30..74`),
the side-zero block with `0x20`/`0x40` and `+0x24C` model clamp to ±1.0
(`0x8042D784`/`0x8042D7C4`, `0x80143DB4..E84`), the `194` set/clear
(`0x80143E88..B4`), the `blocked` predicate (`0x1`, `0x4000`, `51`+`+0x2B8`,
`83`, `6`, `4`, `75`) behind `!0x4000_0000` (`0x80143EB8..F4C`) and the
teardown (`800533E0`, slot `0x40C(1)`, `0x8013C380`, `8005E460` 3/4)
(`0x80143F50..4018`).

### `0x8013F9E0` `fn_8013f9e0` — worldmap
Slot `+0x128` (`0x8013FA04..10`), stores `value` at `+0x1540`, the three
`lfs`/`stfs` copies of the vector to `+0x3FC..404`, `0x8004E290(actor,
0x80376830, 0)` and `0x294(0x8035421C,0)` (`0x8013FA1C..68`). Word vs float
copies are bit-identical.

### `0x80142F20` `fn_80142f20` — worldmap
`0x8012DBE0(player)`; variant selects `0x80142510(player,[actor+0x1090],0/1)`
(`0x80142F54..84`); the `+0xC < entry+0x2C` clamp (`0x80142F88..98`); the
`+0xE8` slot with `-1` twice and `0x802F4FE8 + (side&0xFF)*4`
(`0x80142F9C..2FF8`); the `0x46` gate, `4096*(actor.y-player.y)` truncating
delta, the two `min` and two bound clamps (`0x80143008..7C`); the six stores
and `0x9C0001` on `0x80056BD0 == 0` (`0x80143080..B8`). All constants read.

### `0x8011B500` `fn_8011b500` — worldmap
Constructor matches store-for-store: `0x801628C0(0xE70)`, `0x80066FC0`,
vtable `0x80323FD8` at `+0x60`, `0x80069020(+0x3D0)`, `0x80169CD0(+0x3F0)`,
`VT 0x803295D8`/`0x80329578` at `+0x434`, `0x8016A5E0(+0x440)`,
`0x8007F7A0(+0x460)`, `1.0f` (`0x8042D518`) triples, the eight child vtables
`0x80324130/120/110/100/0F0/0E0/0D0/0C0`, `0x80308A80` tails, `+0xE68 =
object` and the `+0xE48..E64` pointer table (`0x8011B514..750`).

### `0x80103090` `fn_80103090` — worldmap
`lwz r3,[r13-0x5414]`, null return, the (unreachable) duplicate `beq`, vtable
`+0x08(table,1)` and the slot clear (`0x8010309C..C4`); `SDA_5414_WORD`
matches `r13-0x5414`.

### `0x80111370` `fn_80111370` — worldmap
Actor `[source+4]`, receiver `[event+4]`; `+0x394` slot `0x28` then slot
`0x14(0x80352DB4)` with the `neg/or/rlwinm` nonzero test (`0x80111394..CC`);
name `+0x6C` and `extsb == -1` (`0x801113D8..400`); `+0x800`/`+0x808` guards
and `+0x808 = 40` (`0x80111404..30`); `+0x87C <= 0 && +0x880 == 0` with two
`0x8006CED0` snapshots, `0x801117A0`, `+0x7B0..7B8`, `+0x870..878`, `+0x86C`
(`0x80111434..DC`); the `-8000` sentinel (`0x8042D39C`) and
`entry <= 8.0+this.x` (`0x8042D390`) clamp to `entry-16.0` (`0x8042D394`)
(`0x801114E0..514`).

### `0x80772370` `fn_80772370` — bases
Sentinel `0x800F56B0(this+0x3394+count*0x16518,node)`, key `0x800F3270(
this+0x5C7F4+count*0x3F08,end,key_a)` (`0x80772384..C8`). Pass 1's
`element+1`/`element+5` word compares and swapped order (`0x80772400..A4`);
pass 2's `0x800F5930 > 1`, `flags |= 1/2`, `flags == 3` (`0x807724F0..BC`);
pass 3's two independent guards and loops (`0x80772604..7278`) all match,
including the `0x80774BD0`/`0x80774D00` predicates.

### `0x807405A0` `fn_807405a0` — bases
`+0x43E` (`lha`), `+0x440/+0x444 = 0x200`, the `direction < 0`/`> 0` flag
store at `+0x442` (`0x807405C4..618`); `0x800DF890(+0x43C)` with `extsh.`;
both `previous <= 0`/`> 0` arms, the `returned` sign tests, the
`+0x44A`/`-+0x44A` clamps and `0x80740370(actor)` (`0x8074061C..74`).

### `0x8073F9E0` `fn_8073f9e0` — bases
`fn_8073f9b0(lanes)`; `+0x40C` list walk, `[node+4]`, `+0x38C == 1`, the
`+0x60` slot `+0x6C`, `extsb` lane `< 4` (`cmpli`), `lane*0xC`, the
`stb lane` at `+0x0A`, `stfsx` of `[node+0x1C]` to record+0, `[node+0x24]` to
`+4`, `0x800D2270(node)` -> `sth +8`, `[node+8]` next
(`0x8073F9E0..FA78`).

### `0x807C0D30` `fn_807c0d30` — bases
`0x80105240([0x8042A27C],0x6B,zero3,1)`; `[0x808215E4]` -> `+0x6F8 = -600.0`
(`0x80821594`); `+0x66C == +0x660` copy path; `0x807C0C10` -> `+0x6B8`; the
`[0x808215E4] == 0` distance block with three `0x801C1650`/`0x802BE470`
pairs, `first > second` selecting 1.0 (`0x807D0AC8`) else -1.0
(`0x807D0B38`), `+0x700 = 1`, `+0x6F8 = factor*distance`; the
`0x807C3A70`/`0x807C3B00`/`0x807C3AF0` re-arm with the `[0x80834470]`
pointer re-loaded each time (`0x807C0D30..E84`).

### `0x807A8440` `fn_807a8440` — bases
`source=[0x8042A1B8]`, `stage=[0x8042A008]`, depth `[0x807D0670]`,
`lifted = depth+offset` (`fadds`), `x = source.x+stage.x`,
`y = source.y+stage.y`; stores `+0x278/+27C/+280`, `+0x26C/+270/+274`, and
depth/depth/lifted `+0x290/+294/+298` (`0x807A8440..A4`). The f64 add of two
f32 values is exact before the single rounding, so it matches `fadds`.

### `0x807A84B0` `fn_807a84b0` — bases
`depth=[camera+0x18C]`, `w=depth*(0.5*K1)`, `h=depth*(0.5*K2)` with
`0x8042A0F0/EC`; nine-word `+0x26C..28C -> +0x15C..17C` copy; `+0xF8` slot
`0x14`; `0x802C6AE0(w,-w,-h,h,1.0,20000.0,+0x70)` (`0x807A84FC..A8`). The
`0x803504E0/E2/EC/EE` u16 pair conversions give a,b,c,d
(`0x807A85B8..604`). `0x800B54B0 != 0` selects the narrow arm
(`+0x807A87D8`): `s58=c, s5c=d, s60=|2h|/c, s64=|2w|/d`. The wide arm
(`0x807A8614..7D4`) computes `e=[frame+4]`, `ratio=e/c`, `n=int(d*ratio)`,
`m=int(0.5*(b-b*ratio))`, `n_even=n&~1`, adds
`table[value&3]` from `0x807D0690` to `a`/`n_even`, uses those as the two
counts, the two quotients as the UV steps, and `+0xB4 = m+(m&1)` — exactly
the Rust. Converge block (`0x807A883C..8D8`) stores counts/UVs/1.0, sets bits
`+0xA4 |= 1`, zeroes five `+0x244..254`, writes `-100.0` at `+0x258`, copies
`+0x284..28C` to `+0x25C..264`, calls `+0x1E0` slot `0x14`, then
`0x802BF420(K1,0,0,K1,+0x180)`.

### `0x80C52730` `fn_80c52730` — bosses
`enabled==0` or `from_x==to_x` continues (no reset); otherwise the
`0x80377DC8/CC/D0` reset and return (`0x80C52738..C8`). The mode gate
(`mode==0 -> from_x<=actor.x`, `mode==1 -> from_x>=actor.x`) and
`+4` vtable slot `+0x24`, `stb +0x140` (`0x80C527F4..854`); six zero stores;
`0x800FA150(from)`, the `+0x3C`/`+0x24` edge selection for dx, `dy`, the
`+0xD0/D4/D8` contact vector and `+0xF8=1` (`0x80C52894..918`); the
`(dx,dy,0-0xE4)` delta to `0x801C14C0`, `+0xF4` length, and the three
accumulator adds (`0x80C52934..74`). The `+0xDC/E0/E4` operands are the
just-zeroed fields, so the Rust's reads are equivalent.

### `0x80C53860` `fn_80c53860` — bosses
Scene/table strides `0xBF8 + 0x1A0` and `0x16518 + 0x3394`; the two
`0x800F1040/1160` copies; `+0x54..68` and `+0x24..2C` stores with 130.0
(`0x80C592D8`) and -100.0 (`0x80C592DC`) (`0x80C538B8..914`); staging `4`.
`[0x80429F7C]+0x60` selects the phase chain: masks `4/8/0x10/0x20` with
scene ids `0/1`, `2`, `3`, `4` (`0x80C53944..AB8`); phase != 5 copies
`0x800F10D0`'s point and calls slot `0x6C`, setting flag=1
(`0x80C53ABC..B0C`); `0x8079A350(other) != 0` zeroes the nine
`0x80C71158..178` and stores staging `5` (`0x80C53B24..B7C`); otherwise with
flag==0 (phase 5) `0x8079A4B0(other,slot)`: nonzero copies the actor base
`+0x3C..44`, zero runs slot `0x78` (`0x80C53B84..BEC`); the other staging-6
arm and the final `0x80C508F0(0.2,15.0,1.0,0.05,+0x7C)` (`0x80C592E0..EC`)
match.

### `0x80C536F0` `fn_80c536f0` — bosses
`out = source+0x24/28/2C`, then `out+8 = a[8]` (`0x80C53720..3C`); `blend==0`
calls `0x80C566F0(local,source,a,b,c)` and re-copies, then `out+8 = a[8]`
again (`0x80C53740..74`); final `out+8 += c[8]-b[8]`
(`0x80C53778..8C`). The Rust signature maps out/source/blend/a/b/c to
r3..r8 correctly.

### `0x80C51460` `fn_80c51460` — bosses
Guard byte `0x80C71130`; init from `0x80C6C148`/`0x80C6C15C` into
`0x80C71128/112C` (`0x80C51484..B4`); two-slot loop reading
`0x80C71128+4*i` for `0x80C51520(this,i,path)` and `this+0x0C+4*i` for
`0x80C516E0(this,i,value)` (`0x80C514B8..F8`). Loop bound 2.

### `0x80C56EC0` `fn_80c56ec0` — bosses
`r3` is the actor (flags `+0x194`, bytes `+0x1B4`) and `r4` the table
(`+0x0C` rows, `+0x10` count), which matches the Rust parameter names.
`fn_80c56B20(actor,mask)` (return unused) and `fn_80c56B90` bit index
(`0x80C56EEC..F0C`); row `[table+0x0C] + index*5` through `0x801002C0`;
`index == [actor+bit*4+0x194]` clears the flag (`0x80C56F1C..38`); the
`0x800F57A0(world+0x338C*0x16518+0x3394, tile, mask)` gate and the
`next+1 .. [table+0x10]` scan that skips rows where `0x800F9970 == 1` and
always breaks after the first non-skipped row (`0x80C56F4C..7000`). Returns
`actor+bit+0x1B4`.

### `0x80AA5790` `keronpa_child_is` — enemies (helper, no own address)
The call sites (`0x80AA4358..90`, `0x80AA43A0`) do exactly: vtable `+0x28`
on `actor+0x394` -> child; child vtable `+0x14` with `(child,name)`; the
`neg/or/rlwinm 1,31,31` result is tested nonzero by the caller, so returning
`== 0` from the helper is the matching "name equal" predicate. No Rust caller
uses it yet, so nothing else could be proved.

---

## Notes / not covered
- No body in `bases.rs`, `bosses.rs` or `enemies.rs` in this lane needed an
  edit; every listing check above was bit-identical.
- Still open medium/low bodies in these files include the world-map grid
  rebuilders (`0x80116D20..0x801177B0`), the goal/warning manager builders
  (`0x8010B890`, `0x8010E830`), the cursor-arc loaders
  (`0x8010C200..0x8010F5C0`), `0x80146D00`, `0x8010FA80` and the untranslated
  `0x80C55DB0`/`0x80C54050`; they were outside the 23-body budget.
- The `f64` helpers `call_f64_*` remain used elsewhere in `worldmap.rs`, so
  removing the three wrong sites does not change the warning baseline.
