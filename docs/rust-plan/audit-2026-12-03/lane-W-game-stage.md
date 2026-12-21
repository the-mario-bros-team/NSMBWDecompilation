# Lane W - leftover `medium`/`low` bodies in `game/stage.rs` (and re-check of `scene.rs`/`task.rs`)

Sources: `work/dol/main.elf` (main.dol). Verify: `cargo check --lib` -> 0 errors,
24 warnings (baseline). No arity changed, so `crates/native-hooks/src/generated.rs`
needed no update.

`game/scene.rs` and `game/task.rs` have no medium/low body left after lane I:
`scene.rs`'s only medium body is `scene_manager_query` (lane I: CORRECT) and
`task.rs`'s only medium body is `step_float_clamped` (lane I: FIXED). This lane
therefore took 20 bodies from lane I's "Not settled" list and other risky
`stage.rs` bodies. Counts: **4 FIXED, 16 CORRECT, 0 UNSURE**.

Legend: FIXED = Rust changed to match the listing; CORRECT = decoded and equal.
All `bc` polarities below use BO=12 = branch if the CR bit is true, BO=4 =
branch if it is false.

---

## `fn_800cacb0` - FIXED (`0x800CACB0..0x800CAD1C`)
- `0x800CACD0 mr r28,r3` keeps the entry `texture`; `0x800CACD8 bl 0x800E2D30`
  runs with `r3` still `texture`. The callee reads it
  (`0x800E2D30 lbz r0,0x7(r3)`, `0x800E2D3C lhz r4,0x4(r3)`,
  `0x800E2D40 lbz r0,0x6(r3)`), then `0x800CACE0 mr r3,r28` /
  `0x800CACE4 li r4,0` / `0x800CACE8 bl 0x800E2D60`.
- **Cause:** the body used `call0_r(W85_CAVE_COUNT)`, which sets no `r3`, so the
  callee received the caller's stale register instead of the texture record.
  Changed to `platform::call1(W85_CAVE_COUNT, texture)`.
- The tail `0x800CACEC..0x800CACFC` (`(strip, size, count, flag)` to
  `0x800CAB30`) already matched.

## `fn_8007bd40` - FIXED (`0x8007BD40..0x8007BEC4`)
- `0x8007BD8C mr r30,r4` / `0x8007BD90 mr r29,r3` / `0x8007BD84 mr r31,r5`:
  `(depth=f1, scale=f2, out=r3, this=r4, rect=r5)`.
- Horizontal clamp: `0x8007BE18 fcmpo cr0,f4,f0` (`f0` = 1.0f),
  `0x8007BE1C bc 4,0` (false/GE -> skip), `0x8007BE20 fmr f4,f0`; then
  `0x8007BE28 fcmpo cr0,f4,f30` (`f30` = depth), `0x8007BE2C bc 4,1`
  (false/LE -> skip), `0x8007BE30 fmr f4,f30`.
- **Cause 1:** the body started from 1.0 and only applied the down-clamp inside
  `if horizontal >= 1.0`, so `horizontal < 1.0 && depth < 1.0` kept 1.0 instead
  of `depth`. Now `max(horizontal, 1.0)` then `min(., depth)`.
- Vertical sum `0x8007BE74..0x8007BE84`: `f1 = z0-z1`, `f1 = f6+f1`
  (`f6` = `r2-0x730C` = scene C), `f1 = f7+f1` (`f7` = `r2-0x7314` = scene A),
  i.e. `(top + (z0-z1)) + bottom`.
- **Cause 2:** the body computed `(bottom + top) + (z0-z1)`, a different
  association. Changed to `top + (z0-z1) + bottom` (`0x8007BE74..0x8007BE84`).
  The vertical clamp at `0x8007BE88..0x8007BEA0` has the same down-clamp bug;
  fixed the same way.

## `fn_800a4c40` - FIXED (`0x800A4C40..0x800A4CD4`)
- `0x800A4C58 lbzx r6,r6,r4` from `0x8042C1A0`; `0x800A4C68 extsb r6,r6`;
  `0x800A4C70 xoris r6,r6,0x8000`; `0x800A4C80 lfd f1,0x10(r1)`;
  `0x800A4C88 fsubs f1,f1,f3` with `f3 = [r2-0x6D40]` (`0x4330000080000000`).
  The table is file-backed and signed: `0x8042C1A0` starts
  `01 ff 00 00 20 00 e0 00 04 00 fc ...`.
- **Cause:** the body built `0x4330_0000_8000_0000 | (u8)`, the unsigned idiom,
  so `0xFF` became 255 instead of -1. Changed to `extsb` + `xoris`
  (`(byte as i8) ^ 0x80000000` in the low word).
- The rest matched: `0x800A4C90 fmuls f4,f1,f0` / `0x800A4CA0 fctiwz` /
  `0x800A4CB0 stfs` (`+0xE8` = `[r2-0x6D24] * amount`) /
  `0x800A4CB4 sth` (`+0xD14` = `[r2-0x6D28] * amount`) /
  `0x800A4C98 stw r5,0xD24` / `0x800A4CB8..0x800A4CC4` slot `+0xD4` with
  `r4 = 0x80357EDC`.

## `fn_800909a0` - FIXED (`0x800909A0..0x80090CB8`)
- `0x800909CC lwz r0,0x44(r3)`; `0x800909D4 rlwinm r31,r0,24,28,31`.
  With the PPC mask (bit 0 = MSB) and `SH=24`, this is
  `(flags >> 8) & 0xF`, not `>> 4`. Confirmed against the rest of the body:
  `0x80090AD4 rlwinm r29,r4,0,30,31` = `flags & 3`, and
  `0x80090BF8 rlwinm r0,r20,1,30,30` = `(index << 1) & 2`.
- **Cause 1:** `state` was extracted with `>> 4`. Changed to `>> 8`.
- `0x80090C5C lwz r3,0x16C(r24)` reloads the child slot **after**
  `0x80161800(child+100, slot, child)` (`0x80090C38`) and
  `0x80161750(owner+100, slot, owner)` (`0x80090C58`) have run. Those callees
  write the slot: `0x80161894/0x80161898 stw 0,0/4(r30)` and
  `0x801617D0 stw r31,0(r30)` with `r31 = owner`.
- **Cause 2:** the body passed the pre-relink `child` to `0x80078520`. Changed
  it to `read_u32(child_slot)` (the reloaded word). Everything else matched:
  `0x80090A2C..0x80090A84` counter/timer/count, `0x80090B00..0x80090B40`
  record x/y/z, `0x80090B44..0x80090BAC` variant pairs, `0x80090BB0..0x80090C08`
  jitter, `0x80090C70..0x80090C90` node id/model calls, and the
  `0x80090C90..0x80090CAC` strides.
- The inline doc was updated to the proven bit range (`8..11`) and to the
  slot reload, so it no longer contradicts the code.

## `fn_800980b0` - CORRECT (`0x800980B0..0x80098118`)
- `0x800980C4 lwz r12,0(r3)` / `0x800980C8 lwz r12,0x38(r12)` / bcctr -> state;
  `0x800980D4 cmpi` / `0x800980D8 bc 12,2` (EQ -> child arm);
  `0x800980DC..0x800980F0` slot `+0x34` on `this`;
  `0x800980F4 lwz r3,0x7C(r31)` / `0x800980F8..0x80098104` slot `+0x14`.
  Body matches (manager `this`, double-dereferenced child).

## `fn_800cb430` - CORRECT (`0x800CB430..0x800CB468`)
- `0x800CB444 fmr f31,f1`; `0x800CB448 fsubs f1,f2,f1`; `0x800CB44C bl
  0x80161400`; `0x800CB450 fadds f1,f31,f1`. The body's `as f32` after the
  subtract and after the add reproduces both single-precision steps.

## `fn_800cb670` - CORRECT (`0x800CB670..0x800CB730`)
- `0x800CB6A4 bl 0x80007510` (this, resource, 0); null -> 0;
  `0x800CB6C0 stw r28,0xC` (id), `0x800CB6C4 stw r31,8` (texture),
  `0x800CB6C8 stfs f31,0x10` (alpha), `0x800CB6CC stb 0,0x14`;
  `0x800CB6D0 bc 4,0` (width < 0) -> `0x8016A0F0(this,6,1)`,
  `0x800CB6EC bc 4,0` (height < 0) -> `(this,7,1)`;
  `0x800CB710 bl 0x8016A2A0(this,width,height)`; `0x800CB714 li r3,1`.
  Body matches.

## `fn_8007ba70` - CORRECT (`0x8007BA70..0x8007BB9C`)
- `0x8007BA78/84` save point y/x; `0x8007BAB0/BC` test `+0x90079/+0x9007A`
  against 2; the two arms at `0x8007BACC/0x8007BAE4` produce
  `reference = [r2-0x725C] - [scene+0x78]` and `cache = this+0x8FE80`
  (`0x8007BAB4`); `0x8007BAF8 fsubs f30,f2,f0`.
- Clamp `0x8007BB04..0x8007BB28` (`+/-6.0`), then
  `0x80078A70`/`0x80078C10` and `0x8007BB44 fsubs f0,f1,f31` (back-cache);
  `0x8007BB4C bc 12,2` skips the clamp when game mode is 2. Body matches.

## `fn_8007bc40` - CORRECT (`0x8007BC40..0x8007BD3C`)
- `lo = r4[0]` / `hi = r4[1]` (`0x8007BC5C/68`); `fcmpo`+`cror 2,0,2` and
  `bc 4,2` at `0x8007BCB0..0x8007BCB8` assign `near` when
  `lo < front + reference`; `0x8007BCCC..0x8007BCD4` assign `far` when
  `hi > back - reference`. Final `0x8007BCE4 fmuls` (depth*G_BG_COL_A),
  `0x8007BCF0 fsubs`, `0x8007BCF4 fcmpo` + `0x8007BCF8 bc 4,1` give
  `depth*colA - (near+far) < hi-lo`. Body matches.

## `fn_8007c7d0` - CORRECT (`0x8007C7D0..0x8007C940`)
- `0x8007C814 lwz r0,0xffffab88(r13)` (game mode) -> return when != 2;
  `0x8007C818 lfs f29,0x8FEA0` (step); `0x8007C828..0x8007C834` split on
  `scene[0x38]` vs `fn_800789A0`; the two arms at `0x8007C838`/`0x8007C894`
  compute `left/right/span/limit` and apply `value - step` when
  `centre > left + scene[0x40] && value > limit` (first arm) or
  `value + step` when `centre > right - scene[0x40] && centre < right &&
  value < limit` (second arm). Body matches.

## `fn_8007ffa0` - CORRECT (`0x8007FFA0..0x80080168`)
- `0x8007FFBC lwz r0,0xD0(owner)` / `rlwinm 0,30,30` gates the first block;
  `0x8007FFE4..0x80080008` is `dx` with the `+0xD8` scale only for mode 0 and
  the `+0xDC` store; `0x8008000C..0x80080020` is `dz`; `0x80080028..0x80080038`
  selects `actor+0x3C/0x34`; `0x8008003C..0x800800C8` is the sqrt/bearing
  (`802BE470`, `80237ED0`, `80237C40`, `80237BD0`); `0x800800D0..0x800800E8`
  zeroes `dz` for mode 2; `0x800800EC..0x80080110` stores the wrapped x/y;
  `0x80080118..0x80080148` adds dx/dz to `[actor+4]+0x310/0x314`. Constants:
  `r2-0x71F8` = 0.0 (`fn_8007FFA0` seed) and `r2-0x71F0` = 0.00390625.
  Body matches; the `lha` of `owner+0xC2` is only zero-tested and the
  signed->unsigned wrap is preserved.

## `fn_800bfa40` - CORRECT (`0x800BFA40..0x800BFA94`)
- `0x800BFA50 mr r31,r7`, `0x800BFA54 mr r7,r8`, then `bl 0x800BEA00` with
  `r3..r6 = a1..a4`, `r7 = a6`, `f1` unchanged; then
  `0x800BFA6C..0x800BFA78 bl 0x800BEB50` with `(a1,a2,a5)`. The body passes
  exactly those registers (the 5-word + f64 call skips `a5`, which is only the
  later `r5`).

## `fn_800bec00` - CORRECT (`0x800BEC00..0x800BEEF4`)
- `0x800BEC34 bl 0x800BE910` (columns), `0x800BEC7C bl 0x800BE930` (rows);
  start-x `0x800BEC38..0x800BEC78` is `(columns_raw-2)%3*8 + 0x10` as an
  unsigned remainder; `0x800BEC80..0x800BECC4` builds `-(8*(rows&1)+0x10)`;
  `0x800BED00..0x800BED40` writes `[table0,table1,table2,start_x,y,0.0]` at
  `+0x6C..+0x80`; the unrolled cells (`0x800BED48..0x800BEE50`) step x by
  `[r2-0x68EC]`=48 and the row tails (`0x800BEEB8..0x800BEEC4`) step y by
  `[r2-0x68E8]`=32. Table words are `f32` at `0x80358DF0`, kept bit-exact by
  `read_u32`.

## `fn_800be950` - CORRECT (`0x800BE950..0x800BE9F4`)
- `0x800BE974 mr r3,r7` / `0x800BE97C bl 0x800BE910` (columns from the 5th
  arg), `0x800BE984 mr r3,r27` / `0x800BE988 bl 0x800BE930` (rows from the
  6th); cell base `0x800BE98C this+0x4A4`; per cell `0x800BE9A4 lfs f1,
  r2-0x68F0`, `0x800BE9AC..0x800BE9BC (owner, archive, name, 0x20, 0)` to
  `0x800BE690`; stride `0x800BE9C4 +0x84`. Body matches.

## `fn_800be690` - CORRECT (`0x800BE690..0x800BE7A8`)
- `0x800BE6C8 bl 0x80239E30` (archive, name) -> model;
  `0x800BE6CC/6D8` `clip != 0` -> `flags |= 3`;
  `0x800BE6F8 bl 0x80169D90(node, &model, owner, flags, 1, 0)`;
  `0x800BE704 bl 0x80064BF0(node)`;
  `0x800BE718 bl 0x8023A200` (clip), `0x800BE740 bl 0x80166830`
  `(node+0x40, &model, &anim, owner, 0, 1)`,
  `0x800BE760 bl 0x80166BD0` `(node+0x40, node, &anim, 0, 1)`,
  `0x800BE764..0x800BE778` vtable slot `+0x18` on `node` with `r4=node+0x40`,
  `0x800BE77C..0x800BE788` `0x80166EF0(node+0x40, 0, f1=height)`. Body matches.

## `fn_800beb50` - CORRECT (`0x800BEB50..0x800BEBF8`)
- `0x800BEB78 lwz r3,r13-0x5648` (archive manager) +4,
  `0x800BEB7C..0x800BEB90 (archive+4, 0x803165F0, 0x803165DC)` to
  `0x800DF180`; `0x800BEB9C/0x800BEBA0` set cell `this+0x207C` and end
  `this+0x228C`; `0x800BEBA8 rlwinm. r0,r28,0,31,31` is the mask bit;
  `0x800BEBB0 lwz r6,(name table)`, `0x800BEBB8 lfs f1,r2-0x68F0`,
  `0x800BEBC4 li r7,0x25`, `0x800BEBC8 li r8,0`; strides `+0x84`, `>>1`,
  `+4`. Body matches.

## `fn_800bf3f0` - CORRECT (`0x800BF3F0..0x800BF6D4`)
- Four flag arms, each selected by `rlwinm rc r0,flags,N,31,31`
  (`0x800BF3FC`, `0x800BF4DC`, `0x800BF580`, `0x800BF628`) and `bc 12,2`:
  - bit 0: stores `+0x20E8=table0`, `+0x20EC=second`, `+0x20F0=table2`,
    vector `(second,table1,table2)` to `0x800BE7B0(this+0x207C)`,
    `+0x20F4 = [r2-0x68C0]*first`, `+0x20F8 = [r2-0x68D4]*second`,
    `+0x20FC = 0`.
  - bit 1: same with `+0x216C..`, vector base `this+0x2100`.
  - bit 2: uses `first` for the vector and `[r2-0x68D8]`/`[r2-0x68BC]`.
  - bit 3: uses `first`, `[r2-0x68D8]`, zeros.
  The body's offsets and constants match; the `word_b/word_c as f32` reads are
  the same `lfs` bit patterns.

## `fn_800cb490` - CORRECT (`0x800CB490..0x800CB5A4`)
- `0x800CB4B4 mr r3,r7` / `0x800CB4B8 bl 0x800CAB10` (texture index);
  `0x800CB4BC/4C8/4D0` select variant 0/1/other; variant 0
  (`0x800CB4D4..0x800CB548`) allocates twice, installs `0x803177BC`/`0x80317798`,
  stores `+4`/`+8` and calls `0x800CB740`/`0x800CB760`; variant 1
  (`0x800CB550..0x800CB588`) installs `0x80317774` and calls `0x800CB780`.
  The wrappers' `r8 = r6` tail (checked at `0x800CB744/0x800CB764/0x800CB788`)
  makes the extra trailing Rust arguments unused, as in the original.

## `fn_80097170` - CORRECT (`0x80097170..0x800971E0`)
- `0x80097184 lbz 0x45A` -> return; `0x80097190 bl 0x80097250` runs with the
  entry `f1`/`r3`/`r4`; `0x80097194 cmpi r3,3` -> `0x800A0DC0(this,0)` and
  `+0x45A=1`; `0x800971B4..0x800971CC` tests `r3 != 0 && +0x390 != 0` then
  `+0x45A=1`. Body matches.

## `fn_800c1e90` - CORRECT (`0x800C1E90..0x800C1F1C`)
- `0x800C1E98/1EA0` copy `a[0]/a[1]` via `r1+0x10/+0x14`;
  `0x800C1EB0/1EC0` copy `b[0]/b[1]` via `r1+8/+0xC`;
  `0x800C1EC4 mr r3,r7` (target), `0x800C1EC8..0x800C1ED8` set the four stack
  words, `0x800C1EDC bl 0x800C1A90(target, &a, &b, r1+0x18, f1, f2)`;
  `0x800C1EE8..0x800C1F04` store `contact[0/1]` at `+0x40/+0x44` and
  `point[0/1]` at `+0x50/+0x54`. Body matches.

---

## Cross-check finding (not edited - outside this lane's audited set)

`fn_80090cf0` (`0x80090CF0`, marked `high`) gates its `*0.5f` block with
`0x80090DC4 rlwinm rc r0,r0,28,31,31` (raw `5400E7FF`). With the same PPC mask
semantics used above this extracts **bit 4** (`(x >> 4) & 1`), but the Rust body
at `src/game/stage.rs:37428` reads `(this+0x44) >> 28 & 1`. The doc line above it
("bit-28 scale gate") repeats the same reading. If accepted, that body needs the
test changed to `(x >> 4) & 1`; I left it for the coordinator because it is a
`high` body outside this lane's 20.

## Verify
```
cargo check --lib   # exit 0, 0 errors, 24 warnings
```
Other lanes' uncommitted edits (`src/resource/registry.rs`, `src/ui/lyt.rs`,
`src/world_map/player.rs`, `src/world_map/puku.rs`, `src/world_map/sub_player.rs`,
and lane I's `task.rs`/`bgm_sync.rs`/`spline.rs` edits seen at start) are not mine
and do not change the warning count.
