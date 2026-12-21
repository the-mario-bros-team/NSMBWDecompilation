# Lane I - `# Confidence: medium` bodies in `game/stage.rs`, `game/scene.rs`, `game/task.rs`

Sources: `work/dol/main.elf` (main.dol). Verify: `cargo check --lib` -> 0 errors,
24 warnings (baseline).

Legend: FIXED = Rust changed to match the listing; CORRECT = decoded and equal;
UNSURE = listing cannot settle it. Address ranges are the measured extents.

## `src/game/scene.rs`

### `scene_manager_query` - CORRECT
- Model of the inline call at `0x800E1C38..0x800E1C48`:
  `lwz r3,-0x5240(r13)` / `lwz r12,0(r3)` / `lwz r12,0x10(r12)` / `mtctr` /
  `bcctr`. `G_SCENE_MANAGER_PTR = SDA_BASE-0x5240 = 0x8042A440`; `r3` (the
  manager) is kept for the callee, and vtable slot `+0x10` is used.
- `0x800E1BE0`+ is `scene_base_update`; this helper only isolates the same
  double dereference. No argument is dropped.

## `src/game/task.rs`

### `step_float_clamped` - FIXED
- `0x8015F480 lfs f3,0(r3)` (current), `0x8015F484 fcmpu cr0,f3,f1` (eq ->
  `li r3,1` at `0x8015F48C`), `0x8015F494 lfs f0,r2-0x5488` (zero) and
  `0x8015F498 fcmpu cr0,f2,f0` (step == 0 -> return 0 at `0x8015F4DC`).
- Direction: `0x8015F4A0 fcmpo cr0,f3,f1` + `0x8015F4A4 bc 4,1` skips
  `0x8015F4A8 fneg f2,f2` while `current <= target`.
- **Cause:** the final product is `0x8015F4C0 fmuls f2,f2,f3`; the multiplier is
  `f3` (delta = `f2`, overshoot = `f3`). The port computed the product in `f64`
  and cast once, but Broadway's `fmuls` keeps 25 bits of the multiplier
  (`platform::fmuls`, the oracle). Changed to `platform::fmuls(delta, overshoot)`.
- The add/sub steps (`0x8015F4B4 fadds f3,f3,f2`, `0x8015F4BC fsubs f3,f3,f1`)
  already cast to `f32` once, which equals `platform::fadds/fsubs`.

## `src/game/stage.rs`

### `is_current_stage_unit` (`0x80081BE0..0x80081C30`) - CORRECT
- `0x80081BE4 addi r3,r3,-1` compares against `lbz 0x120C`; `0x80081BF8`
  likewise for `stage`/`0x120D`. `0x80081C04 cmpi r5,0` + `0x80081C08 bc 4,0`
  is the signed `area < 0` early `li r3,1`; `0x80081C18 addi r3,r5,-1` compares
  against `+0x120E`. The code is equal (equality ignores signedness).

### `bg_scene_camera_entry` (`0x80081C40..0x80081D1C`) - CORRECT
- `0x80081C60 lbz 0x120E` * `mulli ...,944`; `0x80081C6C lwz 0x2C` nulls the
  stage pointer at `0x80081C7C`. Camera: `addis r5,r5,9` and
  `lfs 0x8FE64/0x8FE6C` at `0x80081C94/0x80081C98`, zero at `0x80081C88`.
  Mode 0 -> `0x8008E650`/`0x8008E350`, mode 1 -> `0x8008E680`/`0x8008E390`
  (`0x80081CAC..0x80081D00`); the `rlwinm 0,24,31` is the byte link id.

### `bg_scene_span` (`0x80080880..0x800808FC`) - FIXED
- **Cause:** the high-extent check was inverted. `0x800808E0 f0=[owner+idx*8+0x60]`,
  `0x800808E4 fadds f0,f3,f0` (bias + extent), `0x800808E8 fcmpo cr0,f0,f2`,
  then `0x800808EC mfcr` / `0x800808F0 rlwinm r0,r0,2,31,31` (CR0.GT) /
  `0x800808F4 cntlzw` / `0x800808F8 rlwinm r3,r0,27,5,31`, which returns 1 only
  when GT is clear, i.e. `bias+extent <= hi`. The body returned `hi < extent`,
  the exact complement. Changed to `(!(bias + extent > hi)) as u32`.
- Low check `0x800808B4..0x800808C0` (`bc 4,0` = not LT -> continue) already
  matched the `return 0` on `extent < lo`. Selector `0x800808A4 rlwinm 20,28,29`
  = `(u16 >> 12) & 0xC` matches the body.

### `collision_area_pair_axis_resolve` (`0x8008CBA0..0x8008CC48`) - CORRECT
- `0x8008CBC4 c510(a)` (Y, `+0x20`), `0x8008CBD0 c570(a)` (X, `+0x1C`) are
  stored at `r1+0x24`/`r1+0x20`; the b pair at `r1+8..0xC`. `0x8008CC10`/`0x14`
  pass `(a,b,&a_point,&b_point)` to `0x8008CA50`; the returned `r3` is
  untouched. The body's `[center_y, center_x]` order matches.

### `collision_area_pair_box_circle_resolve` (`0x8008CF80..0x8008D3CC`) - CORRECT
- `0x8008CFB0 lbz 0x9E` selects `r31=box_area`, `r30=circle` (as the body).
  Axis branches: first uses `c510`/`+0x28` (`0x8008D0B8..0x8008D0C8`), second
  uses `c570`/`+0x24` (`0x8008D1B4..0x8008D1C4`). `0x8008D0CC xoris` +
  `0x8008D0E8 fsubs` produce `(float)below` (the oracle's single op subtracts in
  double and rounds once), so `1-2*below` is right. The corner branch
  (`0x8008D2A8..0x8008D2E4`) builds `(circle_y-corner_y, circle_x-corner_x)` and
  the box side uses its **own** `+0x2C` (`0x8008D34C/0x8008D370`), as the body
  comments say.

### `bg_unit_tile_probe` (`0x80083E20..0x80083EB4`) - CORRECT
- `0x80083E38 lhz 0xC0C` / `0x80083E3C cmpli 0x400`, `0x80083E44 lhz 0xC0E` /
  `0x80083E48 cmpli 0x200`; `0x80083E60 rlwinm 2,16,25` is
  `(y & 0x3FF0)<<2` (equal to `(y & 0x1F0)<<2` because `y<0x200`),
  `0x80083E64 rlwinm 28,20,31` is `x>>4`. `0x80083E70 add r31,r3,r4` keeps
  `table_base` in `r3` for `0x80083E80 bl 0x800837D0`; `0x80083E84` re-reads
  `+0x408`; `0x80083E98 rlwimi` builds `((y&0xF)<<4)|(x&0xF)`.

### `bg_unit_tile_collision` (`0x80083EE0..0x80083F80`) - CORRECT
- `0x80083F08 rlwinm 6,18,21` = `(y&0xF0)<<6`, `0x80083F0C rlwinm 0,28,31` =
  `y&0xF`, `0x80083F14 rlwinm 0,23,27` = `x&0x1F0`. `0x80083F1C lwz r13-0x5880`
  is `G_BG_SCENE`; `0x80083F28 lwz 0xC1C` is the slot; the call is
  `(scene, +0xC20, index, palette+0xC1C)` at `0x80083F2C`. Mask table
  `0x802EF998` (`0x80083F38`) indexed by `(x&0xF)*2`; id table `0x802EF9B8`
  (`0x80083F60`) indexed by `id*2` (`0x80083F5C rlwinm 1,15,30`).

### `bg_unit_tile_pick_left_right` (`0x80086EC0..0x80086FD0`) - CORRECT
- `0x80086ED0 bl 0x802DCD70` is `__save_gpr`, which does not touch `r3`, so the
  first `0x80083B40` call keeps `owner`; the second reloads it at
  `0x80086F3C mr r3,r26`. `0x80086F04 rlwinm 4,16,27` is `(x-1)<<4`,
  `0x80086F0C rlwinm 4,16,27` is `(y&0xFFF)<<4`. The neighbour halves are
  written at `0x80086F24 sth 0x8` (high) and `0x80086F60 sth 0xA` (low); the
  tail compares `0x80086FA8..0x80086FB8` against the high then low halves
  (the body's nested retry loops are equivalent).

### `bg_unit_tile_pick_up_down` (`0x80086FE0..0x800870F0`) - CORRECT
- Mirror of the above: `0x80086FF4 lhz 0xC0E`; `0x80087024` = `(y-1)<<4` and
  `0x8008702C` = `(x&0xFFF)<<4`; `0x8008704C cmpli 0x1FF` guards the `y+1` call;
  halves at `0x80087044`/`0x80087080`; comparisons at `0x800870CC`/`0x800870D4`.

### `bg_scene_object_filter` (`0x80080E40..0x80081020`) - CORRECT
- `0x80080E68 lbz 0xDC`, `0x80080E74 lwz 0(r3)`; `0x80080E94 lbz 0xE5`/`0xDD`
  and; `0x80080EA4..0x80080EC4` reject the owner/`+0x38`/`+0x54` matches;
  `0x80080EC8 lwz 0xE8` + `0x80080ED0 lbz 0` vs `+0xDE`.
- `0x80080EE0 rlwinm 2,22,29` = `(lane&0xFF)*4`; mask table `0x802EF8E0`.
  `0x80080F00 bl 0x80070C80` then `0x80080F14` again only when the first result
  was not 1 (`0x80080F0C cmpli 1` / `0x80080F10`). `0x80080F28` table
  `0x802EF8F0`; `0x80080F4C rlwinm 0,5,5` = `0x04000000`.
- Mode arms `0x80080F5C..0x80080FC4`: `0x40`, `0x80`, `(0x10000000|0x100)`,
  `0x200`; final pairs `0x80080FC8..0x80080FF4`: `(layer&0x800 && flags&0x400)`
  and `(layer&0x1000 && flags&0x800)`. Body matches.

### `bg_unit_priority_check` (`0x80088100..0x80088204`) - CORRECT
- `0x80088114 lfs r31,8(r4)` (upper), `0x80088120 lfs r30,4(r4)` (lower);
  `0x8008812C lwz r13-0x5478` == 1 -> two `0x80101AA0` calls
  (`0x80088138..0x8008814C`). Kind `0x80088150 lbz 0xD`, sub-kind `0x80088160
  lbz 0xC`; `0x8008817C fcmpo f30,f31` + `0x80088180 bc 4,0` = reject when
  `lower >= upper`. Owner `0x8008819C lwz 0x1090` + `0x800881A0 extsb.`; index
  `0x800881B4 lbz 0x348`; the limit is added with `0x800881C4 fadds f31,f31,f0`
  and compared with `0x800881C8 fcmpo`, i.e. the body's `f32` narrowing.

### `stage_actor_place_effect` (`0x80088970..0x80088B24`) - CORRECT
- `0x80088984 lwz 0(r4)` + `0x80088994 xoris`/`0x800889AC fsubs` (signed
  int->float), `0x800889B0 bl 0x80101AA0`, `0x800889B4 fctiwz` -> `r28`.
- Selector `0x800889B8 lwz 0xC`: `0` -> shape 3 (`0x800889D8`); `2` ->
  `0x802F0050 + idx*2` (`0x800889F8`) and `idx==4` -> extended (`0x80088A04`).
- Camera call `0x80088A10..0x80088A28` passes `r7=0`; the extended one
  `0x80088A30..0x80088A48` passes `r7=11`. Branch `0x80088A50`/`0x80088A5C`
  selects the `0x80087F40` spawner only when `+0x10 == 2 && +0x8 != 1`;
  `0x80088A80 addi r4,r1,0x18` / `0x80088A78 mr r3,r29`; layouts
  `0x80088AF0..0x80088B08` (+8/+9/+A/+B/+C) and `0x80088A9C..0x80088AAC`
  (+8/+9/+A). The Rust writes exactly those bytes.

### `stage_actor_mirror_effect` (`0x80088B30..0x80088CE0`) - CORRECT
- `0x80088B38 lwz 0(r4)` + `0x80088B70 fsubs` -> `0x80101AA0`; variant
  `0x80088B80 lbz 9` + `0x80088B8C cmpi -1` -> 3; `0x80088B98 lwz 4(r4)` negated
  and converted at `0x80088BC0`. Probes `0x80088BC8`/`0x80088BDC` get
  `(0, x, -y)`; place test `0x80088BE0..0x80088C10` is
  `(a!=0 && a&0x1C==0) || (b&0xFF)!=0`.
- `0x80088C14 fctiwz` + `0x80088C38` pass `(x&0xFFFF, y&0xFFFF, 0, 0)`.
  Position at `r1+8`: `0x80088C68 stfs f31` / `0x80088C74 stfs` / `0x80088C70
  stfs`; class `0x80088C44 lbz 8`; effect 0x197 (`0x80088C88`) with
  `shape|0x10000` or 0x191 with `shape|9` (`0x80088CA8`). Matches.

### `stage_tex_anim_insert` (`0x80087AF0..0x80087B5C`) - CORRECT
- `0x80087B18 li r3,0x18` / `0x80087B1C bl 0x802B9210`; the init call
  `0x80087B38` gets `(r4..r7)` unchanged; `0x80087B3C lwz 0x34(r27)` is stored
  to `0(r3)` and `0x80087B48 stw r3,0x34(r27)` (the body keeps the null path).

### `fn_800c3b50` (`0x800C3B50..0x800C3B94`) - FIXED
- `0x800C3B50 cmpli r3,0x4000` + `0x800C3B58 bc 12,0` skips when `< 0x4000`.
  `0x800C3B5C rlwinm rc r0,r4,29,3,31` + `0x800C3B60 mtspr ctr,r0` +
  `0x800C3B64 bc 12,2` shows the first (`0x8000`) loop is skipped whenever
  `(value>>14)&3 < 8`; the reachable loop is `0x800C3B88` with count
  `r4 &= 7` (`0x800C3B7C andi.`), i.e. exactly `(value>>14)&3` iterations.
- **Cause:** the body decremented the count in a `loop` that ran even when the
  count was 0 (wrapping to `u32::MAX`), while the original's `mtspr ctr,0` +
  `bc 12,2` skips the loop. Replaced with a counted `for _ in 0..count`.

### `fn_8008f070` (`0x8008F070..0x8008F0C0`) - CORRECT
- `0x8008F07C lwz 0x4`/`cmpi -1` -> -1; `0x8008F090 rlwinm 2,0,29` +
  `0x8008F098 lwz 0x2C`; `0x8008F09C cmpi 4` -> -1; `0x8008F0AC bl 0x80060110`
  + `0x8008F0B0 extsb r3`. Body matches.

### `fn_800918d0` (`0x800918D0..0x80091920`) - CORRECT
- `0x800918E4 bl 0x80091D60`; `0x800918E8 lhz 0x48`, `0x800918F0 sth`,
  `0x800918F4 rlwinm rc 0,16,31` tests the low halfword and `0x800918F8 bc 4,2`
  splits the `+0x50 = 1` store (`0x800918FC/0x80091900`) from the
  `0x80091A80` call (`0x8009190C`).

### `fn_800bc020` (`0x800BC020..0x800BC068`) - CORRECT
- `0x800BC034 bl 0x8016A5D0`; `0x800BC038 lwz 0x1C`; `0x800BC03C cmpl` +
  `0x800BC040 bc 12,2` returns on equality; `0x800BC044 lwz 0x28` loads the
  vtable, `0x800BC048 addi r3,r31,0x28` is the `this`, and
  `0x800BC050 lwz 0x10` is the slot. Body matches (the `model` variable is the
  vtable word).

### `fn_800c0210` (`0x800C0210..0x800C0258`) - CORRECT
- `0x800C0220 fmr f31,f1`, `0x800C022C addi r3,r3,4`, `0x800C0230 bl
  0x800BC460` (rate still in `f1`); then `0x800C0234 fmr f1,f31`,
  `0x800C0238 addi r3,r31,0x194`, `0x800C023C li r4,0`, `0x800C0240 bl
  0x80166EF0`. `0x80166EF0` is `element = [this+0x28] + r4*0x38` then
  `b 0x80168FE0`; `0x801680A0` (reached from `0x80168FE0`) reads only `r3`, so
  the inlined `(rate, element)` call with `r4` unset is equivalent.
- `[this+0x194]+0x28 = [this+0x1BC]` is the element base.

### `fn_800a7640` (`0x800A7640..0x800A768C`) - CORRECT
- `0x800A765C lwz 0x168`; `0x800A7664 bc 12,2` skips when zero; otherwise
  `0x800A7668 mr r3` / `0x800A766C li r4,1` / `0x800A7670 bl 0x80064D10`; then
  `0x800A7674 stw r31,0x168`. Body matches (the in_frame wrapper is host-only).

### `fn_800722c0` (`0x800722C0..0x8007243C`) - FIXED
- **Cause:** `0x800722FC lwz r3,0x10(r3)` then `0x80072308 lwz r30,0(r3)` is a
  double dereference; the body passed the single-loaded pointer as the actor
  filter's `r5` (`0x80072390 mr r5,r30`). Fixed to
  `read_u32(read_u32(this + 0x10))`.
- Re-checked the direction window (left intact): `r29` is set at
  `0x8007230C..0x80072314` (`x > limit`); `0x80072328 bc 4,2` sends `r29 != 0`
  to `0x80072358`, which extracts CR0.GT (`0x80072374 rlwinm 2,31,31`) and keeps
  `entry <= x`, while the `r29 == 0` arm extracts LT (`0x80072348 rlwinm
  1,31,31`) and keeps `entry >= x`. The body's two comparisons already encode
  that. `found` is set unconditionally at `0x8007240C` after the `0x80080670`
  test, and returned via `neg/or/rlwinm` at `0x8007241C..0x80072428`.

### `fn_80072790` (`0x80072790..0x800728B4`) - CORRECT
- `0x800727CC lwz 0xC` + `0x800727D0 lwz 0(r3)` double dereference is present.
  Height gate `0x800727E4 fcmpo` + `0x800727F0 cror 2,1,2` + `0x800727F8
  rlwinm 3,31,31` keeps `point[1] <= entry[0xA4]`. The rest matches
  `0x80080E40`/`0x80080900`/`0x80080670` and copies at `0x8007286C..0x80072880`
  followed by the unconditional `li r31,1` at `0x80072884`.

### `fn_800766f0` (`0x800766F0..0x800767E0`) - CORRECT
- `0x80076738 lbz 0xDD` + `and` with `param_3`; `0x80076744 lbz 0xDE` vs
  `param_4`; `0x80076750 lwz 0xD4`; `0x8007675C lwz 0xCC`/`addi -5`/`cmpli 4`;
  `0x8007677C bl 0x80080900` with `(entry,point,token,1)`; `0x80076794 bl
  0x80080670` and the unconditional `0x800767B8 lwz r31,0(r30)`.

### `fn_800bc2e0` (`0x800BC2E0..0x800BC45C`) - FIXED
- **Cause:** entry registers are `f1=f29` (split scale), `f2=f30` (rate),
  `f3=f31` (`0x800BC30C/31C/324`), `r3=this`, `r4=owner`, `r5=archive`,
  `r6=names` (`0x800BC310..0x800BC32C`). The tail is
  `0x800BC41C fmr f1,f29` then `0x800BC420 stfs f31,0xC0(r19)`: the stored
  half-extent is the **third** float, not `scale`. The body declared no third
  float (and an unused `anim_owner: u32` that shifted `archive`/`names` to
  `r6`/`r7`), and stored `scale`. Added `extent: f64` (after `rate`), dropped
  the unused `anim_owner`, and store `extent`.
- Also confirmed: `0x800BC348` name lookup uses `r3=r5` (archive) and `r4=[r6]`
  (names); `0x800BC364 mr r5,r20` (owner) for the node build; bind/attach at
  `0x800BC3A0..0x800BC3D4`; `0x800BC3D8 lwz r12,0(r24)` + `0x800BC3E4 lwz
  0x18(r12)` virtual slot; `0x800BC3F0 fmr f1,f30` + `0x800BC3FC bl 0x80166EF0`
  (rate).

### `fn_800bc5d0` (`0x800BC5D0..0x800BC6A0`) - FIXED
- **Cause:** same pattern: `0x800BC5F4 fmr f30,f1` (split scale) and
  `0x800BC604 fmr f31,f2`; `0x800BC668 fmr f1,f30` then
  `0x800BC66C stfs f31,0xC0(r24)` stores the **second** float. Added
  `extent: f64` and store it at `+0xC0`.
- Register map confirmed at `0x800BC5F8..0x800BC618`: `r3=this`, `r4=owner`,
  `r5=archive`, `r6=names`; the node loop `0x800BC620..0x800BC664` matches the
  body (`0x80239E30`, `0x80169D90`, `0x80064BF0`, `0x802F0D60` flags).

## Not settled
None of the ~27 decoded bodies remains UNSURE. Bodies not decoded (out of the
~20-25 budget, listed for the next lane): `fn_800bb880`, `bg_tile_run_fill_wide`,
`bg_unit_tile_pick_four`, `bg_unit_effect_spawn_b`, `stage_block_model_dispatch`,
`stage_effect_screen_matrix`, `fn_800980b0`, `fn_800cacb0`, `fn_800cb430`,
`fn_8007ba70`, `fn_8007bc40`, `fn_8007bd40`, `fn_8007c7d0`, `fn_800c1e90`,
`fn_800bec00`, `fn_800bfa40`, `fn_800cab30`, `fn_80073290`, `fn_800be690`,
`fn_800be950`, `fn_800beb50`, `fn_800bf3f0`, `fn_800cb670`, `fn_8007ffa0`,
`fn_80082be0`, `fn_80082ed0`, `fn_80083fc0`, `fn_800bc2e0`'s sibling calls,
`fn_800cb490`, `fn_80097170`, `fn_800a4c40`, `fn_800a8fe0`, `fn_800a37f0`,
`fn_800b3980`, `fn_800b6d50`, `fn_800a7640`'s callers, `fn_80089e50`,
`fn_800909a0`, `fn_800918d0`'s sibling `0x80091930`.

## Verify
```
cargo check --lib   # 0 errors, 24 warnings
```
Other lanes' uncommitted edits (`src/resource/archive.rs`,
`src/world_map/bgm_sync.rs`, `src/world_map/spline.rs`) were present and are not
mine; the check error count is unaffected by them.
