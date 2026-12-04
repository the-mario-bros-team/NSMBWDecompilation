# Lane BJ — independent review of lane AV (commit 4cf23ce)

Scope: the eight bodies listed in the task, all decoded from `work/dol/main.elf`
with `tools/disasm-ppc.js` (`LEN=160`, `STOP=0`). `cargo check --lib` finishes
with 0 errors and the baseline 24 warnings.

Artifact note: AV's work is committed as `4cf23ce`. At review time the work tree
also carries an **uncommitted** one-hunk change to `fn_80073290` (someone
corrected the bounds back to `<=`); the rest of the work tree is other lanes'
files. I did not edit anything.

| # | Body | Verdict |
|---|---|---|
| 1 | `bg_scene_edge_snap` 0x80080900 | CORRECT |
| 2 | `fn_800c9680` 0x800C9680 | CORRECT |
| 3 | `fn_80073290` 0x80073290 | DISPROVED (AV's `<` is wrong; work tree already restored to `<=`) |
| 4 | `fn_80081960` 0x80081960 | CORRECT |
| 5 | `fn_800883e0` 0x800883E0 | CORRECT |
| 6 | `fn_800bef00` 0x800BEF00 | CORRECT |
| 7 | `fn_8001d2c0` store 0x8001D360 | CORRECT |
| 8 | `fn_8001d2c0` 9-word copy + `fn_8024da70` count | CORRECT |

---

## 1. `bg_scene_edge_snap` — signature and angle offset — CORRECT

- Argument registers: `0x8008091C lwz r0,0(r3)` and `0x8008093C lwz r0,0xC8(r3)`
  read `area` from `r3`; `0x80080948 lfs f?,0x8(r4)` and `0x80080950/58
  lfs 0x5C/0x58(r3)` use `r4` as the point and `r3` as the area; `0x80080920
  mr r20,r4`, `0x80080924 mr r21,r5`, `0x80080928 mr r22,r6`, and
  `0x80080A88 sth r0,0(r21)` prove `r4=point`, `r5=angle_out`, `r6=mode`. The
  new `(area, point, angle_out, mode)` order is right; the old
  `(point, area, …)` was swapped.
- Angle: `0x80080A7C bl 0x801611C0`, then `0x80080A80 addis r3,r3,0x1` and
  `0x80080A84 addi r0,r3,-0x8000`. Net `+0x10000-0x8000 = +0x8000`; `sth` keeps
  the low 16, so `(angle as i32 + 0x8000) as u16` is exact. The other angle
  store at `0x80080CB0 addi r0,r3,0x4000` is untouched and correct.

## 2. `fn_800c9680` — f32 association — CORRECT

- `0x800C97C0 lfs f4,0x4C(frame)`, `0x800C97C4 lfs f3,0x50(frame)`.
- `0x800C97BC lwz r0,0x98(frame)` → `0x800C97C8 stw r0,0x5C(r1)` →
  `0x800C9808 lfs f1,0x5C(r1)`, so `f1 = f_98`.
- `0x800C9804 fmuls f2,f4,f5` (`f_4c*width`) and `0x800C980C fmuls f0,f3,f6`
  (`f_50*height`) happen **before** `0x800C9814 fmuls f29,f1,f2` and
  `0x800C9818 fmuls f28,f1,f0`. That is `f_98*(f_4c*width)` /
  `f_98*(f_50*height)`, exactly the new grouping; the old left-associative
  `(f_98*f_4c)*width` is disproved.
- Consumers `0x800C987C fadds f1,f7,f29` / `0x800C9890 fadds f0,f7,f28`
  (out+8/out+12) use those products.

## 3. `fn_80073290` — strict bounds — DISPROVED

The `kind == 0` box test is **inclusive**:

| test | compare | cror | branch | proceed when |
|---|---|---|---|---|
| z lower | `0x800733D4 fcmpo f0,f2` (point+8, entry+0x64) | `0x800733D8 cror 2,0,2` (LT\|EQ) | `0x800733DC bc 4,2` | `<=` |
| z upper | `0x800733E4 fcmpo f0,f2` (point+8, entry+0x74) | `0x800733E8 cror 2,1,2` (GT\|EQ) | `0x800733EC bc 4,2` | `>=` |
| x lower | `0x800733FC fcmpo f2,f0` (point, bias+0x70) | `0x80073400 cror 2,0,2` | `0x80073404 bc 4,2` | `<=` |
| x upper | `0x80073414 fcmpo f2,f0` (point+4, bias+0x60) | `0x80073418 cror 2,1,2` | `0x8007341C bc 4,2` | `>=` |

All four branch to `0x80073634 li r3,0` (the not-found return); success is
`0x80073420 li r0,0; sth r0,0xBE(r3); li r3,1`. `cror 2,0,2` puts `LT|EQ` in
CR0's EQ bit, and `bc 4,2` is `bf` on that bit, so it exits when `a>b`, i.e. the
guard is `<=`; `cror 2,1,2` gives `>=`. AV's `<` excludes the boundary and is
wrong. **No edit made**: the current work tree already has the original `<=`
form (uncommitted `git diff HEAD` hunk on `src/game/stage.rs:15397-15400`), which
matches the listing. The coordinator should keep that hunk.

## 4. `fn_80081960` — two-word return — CORRECT

- Default path `0x80081A8C mr r4,r27` (handle) and `0x80081A90 mr r3,r28`
  (status), then `0x80081A94` epilogue; `_restgprlr` (`0x802DCDC0`) restores
  r14–r31 only, so the pair survives.
- Fixed paths set the pair with `li r4,0/3/4` + `li r3,0x10/2/8` at
  `0x800819BC/C0`, `0x800819E0/E4`, `0x800819FC/A00`, `0x80081A2C/30`,
  `0x80081A40/44`, `0x80081A6C/70`, `0x80081A80/84` — all match the Rust
  `new_status`/`new_id` assignments. Returning `(status<<32)|id` is correct.

## 5. `fn_800883e0` — `fctiwz` and `-> u32` — CORRECT

- `0x8008842C fctiwz f0,f1` then `0x8008843C stfd r0,0x88(r1)` and
  `0x80088444 lwz r26,0x8C(r1)`: the call result is the **signed** conversion's
  raw 32-bit word. `call1_f64(..) as i32 as u32` matches; `as u32` alone did not.
- Return: `0x80088938 bl 0x80064610`, then `0x80088940 cmpli cr0,29,0xF`,
  `0x80088948 li r3,0` / `0x80088950 li r3,1` (`0x80088954` epilogue). The
  added `-> u32` + `result` is correct; `result` starts 0 and the
  `break 'done` paths reproduce `li r3,0`.

## 6. `fn_800bef00` — size_y / size_x — CORRECT

- Initial `size_x`: `0x800BEF9C fmuls f0,f3,f0` (`pitch*rows_f`),
  `0x800BEFAC fadds f0,f3,f0`, `0x800BEFBC fadds f1,f3,f0` →
  `pitch + (pitch + pitch*rows_f)`, stored to `0xFC` at `0x800BF010`.
- Cell-2 X: `0x800BF090 fmuls f1,f5,f1`, `0x800BF0A0 fadds f4,f5,f1`,
  `0x800BF0B4 fadds f4,f2,f4`, store `0x800BF0C8 stfs f4,0x180`.
- `lower_y`: `0x800BF0B0 lfs f0,0x3C(r1)` reloads **height** (0x3C held
  `height`, saved at `0x800BEFDC`), then `0x800BF0BC fsubs f1,f0,f1` with
  `f1 = pitch + pitch*cols` → `height - (pitch+pitch*cols)`; new form correct,
  the old `pitch*cols - …` was wrong.
- `size_x +=`: `0x800BF168 fmuls f1,f2,f1`, `0x800BF16C fadds f1,f2,f1`,
  `0x800BF170 fadds f3,f0,f1` (also `0x800BF1DC/E0/E4`) →
  `size_x + (pitch+pitch*rows_f)`.
- `size_y -=`: `0x800BF2A8 fadds f4,f5,f2` (`pitch+pitch*cols`),
  `0x800BF2BC fsubs f3,f3,f4` where `f3` is the running size_y at `0x3C` →
  `size_y - (pitch+pitch*cols)`.
- Cell-6 `size_x = pitch + (…): `0x800BF2B8 fadds f0,f5,f0`,
  `0x800BF2C4 fadds f1,f5,f0`, store `0x800BF2D8 stfs f1,0x38`.

## 7. `fn_8001d2c0` — missing SDA store — CORRECT

`0x8001D334 lwz r12,0xFFFF9F04(r2)` (r2−0x60FC) and
`0x8001D360 stw r12,0xFFFFA5D0(r13)` (r13−0x5A30 = 0x80429C50). With
`SDA2_BASE=0x80433080`, `SDA1_BASE=0x8042F680` the Rust
`write_u32(SDA1_BASE-0x5A30, read_u32(SDA2_BASE-0x60FC))` is exact, and it sits
between the `0x802DC780` preamble call (`0x8001D324`) and the first builder
(`0x8001D388`), matching its placement.

## 8. `fn_8001d2c0` reversed copy + `fn_8024da70` count — CORRECT

- `r29 = 0x803014E0`. Block 1 loads `0x160(r29)` (+0x00), `0x16C(r29)` (+0x0C),
  `0x178(r29)` (+0x18) at `0x8001D334..0x8001D35C`, stores to the stack in
  straight order (`0x74..0x94`), then writes `state+0x0C..0x2C` from
  `0x8C/0x90/0x94` (C = data+0x18), `0x80/0x84/0x88` (B = data+0x0C),
  `0x74/0x78/0x7C` (A = data+0x00) at `0x8001D3A0..0x8001D3F8`. So the state
  gets `data[0x18..0x20], data[0x0C..0x14], data[0x00..0x08]` — group-reversed
  but word order within a group preserved. The helper's
  `group = 2 - index/3`, `source = group*3 + index%3` reproduces exactly.
- Blocks at `0x8001D478`, `0x8001D544`, `0x8001D610` use the same pattern for
  data bases +0x24 (`0x184/0x190/0x19C`), +0x48 (`0x1A8/0x1B4/0x1C0`) and +0x6C
  (`0x1CC/0x1D8/0x1E4`), all reversed.
- `fn_8024da70`: `0x8024DB0C li r0,251`, `0x8024DB84 mtspr ctr,r0`,
  `0x8024DB88 stwx r8,r7,r3` (r7=base+0x240, r3 starts 0x28 → base+0x268),
  `0x8024DB90 addi r3,r3,8`, `0x8024DB98 bc 16,0` (`bdnz`) = 251 iterations,
  last at base+0x268+250*8 = base+0xA38. Then `0x8024DBA8 stw r3,0xA40` (0) and
  `0x8024DBB4 stw r0,0x4(r29)` (−1) at base+0xA44. The `while record < 251`
  loop and the header (10 words at `0x240..0x264`) are correct.

## Counts

8/8 bodies decoded; 7 CORRECT, 1 DISPROVED (AV's `fn_80073290` strict bounds).
No source edit was needed because the work tree already carries the inclusive
form; the remaining AV changes are believed correct.
