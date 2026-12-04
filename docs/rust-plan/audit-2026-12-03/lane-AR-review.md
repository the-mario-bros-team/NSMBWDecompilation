# Lane AR - independent listing review of the session fixes

Scope: commits `f728c98..HEAD`, restricted to the risky float / mask / call-shape
changes in `src/world_map/spline.rs`, `src/resource/{registry,bres,archive}.rs`,
`src/ui/{menu,hud,lyt}.rs`, `src/menus/*.rs`. Every verdict below was decoded from
the shipped ELF (`work/dol/main.elf`, or `work/rels/elf/d_basesNP.elf` for
`0x806...`). No runtime gate on this host.

## WROTE (1)

- `src/ui/lyt.rs` `fn_801938c0` (flag mask). The diff changed
  `& 0xFFFD_FFFF` to `& 0xFFFF_BFFF` ("clearing bit 14"). `0x8019392C` is
  `rlwinm r0,r0,0,15,13`: PPC `MB`/`ME` are MSB-first, so it keeps bits 15..31
  and 0..13, clearing only MSB-bit 14 = value `0x0002_0000`. The correct mask is
  `0xFFFD_FFFF` (bit 17). Reverted the literal and the doc line back.

## VERIFIED (46)

### spline.rs
- `fn_80106620` weights and `p1*w3 / p3*w2` pairing: `0x80106728..0x801067e8`
  build `w0=span*((scale*A-B)-t)`, `w1=C+((scale-span)*B+(span-q)*A)`,
  `w2=span*(B-A)`, `w3=span*t+((span-scale)*B+(q-scale*span)*A)`; the sums are
  `p0*w0+p2*w1` (`0x801067b4`), then `+p1*w3` (`0x801067f4..6804`), then
  `+p3*w2` (`0x801067c0..6824`). Both `frsp` (`0x80106708/718`) round the curve
  values to f32. Matches the new code.

### registry.rs
- `fn_8016e230` folds: `0x8016e240..268` = `a2C+(a28*z+(a20*x+a24*y))`;
  `0x8016e2a8..2d0` lateral, `0x8016e31c..344` vertical - same grouping.
- `fn_80160800`: `0x80160864` loads `r4=[this+0x18]`, guard, then
  `0x80160870..880` calls the `+0x18` vtable slot with `r4` still that object;
  `call2(holder, sticky)` correct.
- `0x80165ae0/666e0/672d0/67e50`: `lfs` slots are `r2-0x5418/-0x5414`,
  `-0x5408/-0x5404`, `-0x53f8/-0x53f4`, `-0x53e8/-0x53e4` (`0x80165b24/b2c`,
  `0x80166724/72c`, `0x80167314/31c`, `0x80167e94/e9c`). The eight new
  `W97_F32_*` constants name exactly those offsets.

### bres.rs
- `fn_80237d10` and `fn_80237ed0`: decoded all 8 leaves of each fold. `small`
  is per-arm (`f3=f2`/`f3=f1` at `0x80237d58/64`, `d88/94`, `dc4/dd4`,
  `dfc/e0c`; `0x80237f18/24/48/58/88/98/fc0/fd0` in the packed variant), with
  the quadrant slot and flag matching each new assignment. Moving `small` into
  the arms is right; the old hoisted `small=p2` gave `ratio=1` in the
  `p1`-smaller arms.

### archive.rs
- `fn_802b2bc0` `0x802B2BFC..C0C`, `fn_802b68b0` `0x802B68D8..EEC`,
  `fn_802b2c70` `0x802B2D3C..D4C`: all set `r4=[this+N]`, `r3=[r13-0x48B8]`,
  then call `0x801D5550`; `call2(root, block)` correct.
- `fn_8026f630`: `0x8026F630 addi r3,r3,8; 0x8026F634 b 0x8026D9B0`; callee
  reads `r4`/`r5` as `start`/`len` (`0x8026D9C0/C8/DC`). 3-arg forwarding right.
- `fn_802b4df0`: `0x802B4E90 lfsx` + `0x802B4E98 fsubs f1,f1,f2`; `value as f32`
  correct.
- `ramp_102`: both sites (`0x80260C04..C20`, `0x80266E70..E8C`) are
  `fsubs`/`fmuls`/`fdivs`/`fadds` around the 2^52 conversion; f32 per step right.

### ui/menu.rs
- `fn_80178c50`: `0x80178D68 lfs [owner+0x30]`, `0x80178D6C fdivs` with
  `f31=[0x802F5DE4]` (`0x80178CFC`), `0x80178D70 fadds` with `f27=[0x802F5DCC]`
  (`0x80178D00`), `fctiwz`. f32 order matches.
- `fn_8017a120`: `0x8017A144 bl 0x8017CF10` with live `r3`/`r4`; `0x8017CF10`
  reads count from `r3+0xC`, name from `r4+0xB4`. New `menu_button_index(menu,
  button_table)` maps `r3=menu`, `r4=button_table` correctly.
- `fn_8017af70` / `fn_8017ba40`: `bl 0x8017CF10` before any `r3`/`r4` clobber
  (`0x8017AF8C`, `0x8017BA7C`), so the added `button_table` (r4) argument is real.
- `fn_80171e10`: `0x80171E9C` guard, `0x80171EB4` slot `0x4C`, `0x80171EC4
  li r30,1` sets `found` regardless of the inner test. Nested-if fix right.

### ui/hud.rs
- `fn_8002e020`: `0x8002E0AC li r4,0; 0x8002E0B0 bl 0x800A7C00` -> `call2(..,0)`.
  Third transition arg is `lwz r3,[r13-0x5630]` at `0x8002E0D0` (`G_SDA_5630_F`).
- `fn_8003a5d0`: `0x8003A664 lfs [r2-0x7AC8]` (`=16.0f`, `0x8042B5B8`),
  `0x8003A674 fadds f2,f2,f0` -> `16.0+y`.
- `fn_8003a5d0`/`fn_8002f870` masks: `0x8003A718` and `0x8002F8E8` are
  `rlwinm r0,r0,1,0,30` = `(x<<1)&0xFFFF_FFFE`; the new mask is right.
- `fn_8001cbf0`: `0x8001CC04 lwz r4,[r13-0x5940]` -> `G_SDA_5940`.

### ui/lyt.rs
- `fn_8017f450`: `0x8017F4A8 bl 0x80004364` (memcpy), args `r3=group+0x18`,
  `r4=resource+8`, `r5=16`. Target change correct.
- `fn_80189b50/bc0/c30`, `fn_80189a80`, `fn_8018bca0/e660`: every font metric
  return is consumed by the signed `xoris 0x8000` + `2^52` idiom
  (`0x80189B78`, `0x80189BE8`, `0x80189C58`, `0x80189AC8/B00`,
  `0x8018BCE8`, `0x8018E6A8`), so `as i32` is right.
- `fn_8018d540`/`fn_8018ff00` tag 4: `0x8018D7E4 mr r3,r30` / `0x801901A4`
  where `r30 = r6` (4th arg, e.g. `0x8018D58C`). Returns `length`.
- glyph advance `0x8018D884..D88C`, `0x80190244..24C`, `0x80185B70..78`:
  `fsubs` (bias) then `fmuls` then `fadds`; f32 product then add is right.
- `fn_80193740`: `0x8019379C lfsx` from `r5=r7+0x190` (minute), `0x801937CC
  fmuls` with `f0` from `r4=r7+0x1C0` (second) gives `minute*second`, then
  `0x801937D8 lfsx` from `r6=r7` (percent) and `0x801937DC fmuls f1,f0,f1`.
  So `percent*(minute*second)` (tables `0x8032DA60/DBF0/DC20`). New order right.
- `fn_80193ff0`: `0x80194180 stfs f4,0x14(r4)`; float store is right.

### menus/*.rs
- `character_change_select_base` `fn_80603860`: `0x806038E0 lwz r6,[0x8042A480]`,
  `0x806038E8 lwz r6,0(r6)`, `0x806038F0 lhz r6,4(r6)` -> double deref right.
- `easy_pairing` `fn_80613680`: per arm `bl 0x80195380` (cue), `bl 0x80069530`,
  then `bl 0x80195380` with `r5=value` (`0x8061370C..24`). Order right.
- `file_select` `fn_80615e80`: loop bound `0x80615EE0 cmpli ... 2` +
  `0x80615EE4 bclr 12,1` -> unsigned `value > 2`.
- `model_play_base` `fn_806258d0`: `0x80625920 rlwinm rc r0,r3,0,24,31` ->
  low byte, so `&0xFF`.
- `model_play_base` `fn_80625ac0`: words 4..15 are the twelve consecutive
  widget fields `+0x84..+0xB0` (`0x80625AF8..5B4C`); words 7/11 are the
  `0x90`/`0xA0` temporaries, word 3 (`r1+0x14`) is never written. New block right.
- `point_result_date_file` `fn_80637910`: `0x80637958` tag 1 -> 6;
  `0x80637960..70` gives 7 for tag 2, 8 otherwise.
- `select_cursor` `fn_8010c510`: `0x8010C76C bl 0x8010C780` with `r3=this`,
  `r4=index` untouched since entry -> `call2` right.
- `warning_error_info` `fn_80017bb0`: `0x80017BE4 add r4,r5,index*4`,
  `0x80017BE8 lwz r4,4(r4)` -> one deref at `+4`, not two.
- `warning_manager` `fn_8010dc80`: `0x8010DD08 cmpli r30,3; 0x8010DD10
  bgt 0x8010DD54` keeps the later checks reachable, so the nested `if` (not an
  early return) is right; `0x8010DD24 lwzu r12,0x5C(r3)` makes the call receiver
  `owner+0x5C`, matching the new argument.

## UNSURE (1)

- `src/ui/hud.rs` `fn_8001cbf0`, second animation call (`0x8010CC60`): the diff
  turned `call1(tick, this+0x394)` into `call2(..., W271_WIPE_RECORD_CIRCLE)`.
  The listing really does not load `r4` before `0x8001CC60`, so `r4` is whatever
  the previous slot-`+0x18` call left. Assigning it the same constant is a
  plausible but unproved guess; the callee at `+0x18` would have to preserve
  `r4`. Left as is because the value cannot be settled from this body.
  (Pre-existing note, unchanged: the earlier call does set `r4=0x80352670`.)

## Out-of-scope observations (not edited)

- `registry.rs` `fn_8016e230` final boolean and `fn_80165ae0` register `r4` were
  already as committed before this session's diffs; not part of the reviewed
  changes.
