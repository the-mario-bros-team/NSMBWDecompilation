# Lane AS review — independent verification of listing-driven edits

Scope: cumulative diff `cd9f615..HEAD` in `src/game/{stage,worldmap,task}.rs`,
`src/world_map/*.rs`, `src/render/*.rs`, `src/scenes/*.rs`, re-decoded from
`work/dol/main.elf` and `work/rels/elf/d_basesNP.elf`.

Note: `src/render/gx_band.rs` was dirty in the working tree (another lane editing
it) while this pass ran; only the **committed** hunks for that file were reviewed
and it was not modified.

Verdicts: 58 statements reviewed, 56 VERIFIED, 2 WRONG (both fixed), 0 UNSURE.
Also one out-of-scope pre-existing bug noted at the end.

## src/game/stage.rs

1. `bg_scene_span` extent test — VERIFIED. `0x800808E8` `fcmpo` + `mfcr`
   `rlwinm 2,31,31` + `cntlzw` + `rlwinm 27,5,31` returns 1 iff CR0[GT]==0,
   i.e. `!(bias+extent > hi)`; matches new `!(.. > hi)`.
2. `fn_800c3b50` counted loop — VERIFIED. `0x800C3B5C..0x800C3B8C` uses
   `mtspr ctr,(v>>14)&3` with the `rlwinm.`/`beq` zero guard; for-loop is
   equivalent (total `count*0x4000`).
3. `fn_800cacb0` cave count — VERIFIED. `0x800CACD8` calls with `r3=texture`.
4. `fn_8007bd40` horizontal clamp — VERIFIED. `0x8007BE18..0x8007BE30`:
   `<1.0 -> 1.0`, then `>depth -> depth`, on the clamped value.
5. `fn_8007bd40` vertical grouping — VERIFIED. `0x8007BE74..0x8007BE84`:
   `(top + (z0-z1)) + bottom`, then `*scale / colour_b`.
6. `fn_800b38d0` `fmuls`/neg/`extsh` — VERIFIED. `0x800B38E4` f31=f1 (scale),
   `0x800B3934 fmuls`, `0x800B394C neg` then `extsh`.
7. `fn_800722c0` double deref — VERIFIED. `0x800722FC lwz r3,0x10(r3)`;
   `0x80072308 lwz r30,0(r3)`.
8. `fn_800bea00` entry f1 height — VERIFIED. `0x800BEA20 fmr f31,f1` and
   `0x800BEAB4 fmr f1,f31` before `bl 0x800be690`.
9. `fn_800bc2e0` `+0xC0` store — VERIFIED. `0x800BC420 stfs f31,0xC0`, f31=f3.
10. `fn_800bc5d0` `+0xC0` store — VERIFIED. `0x800BC66C stfs f31,0xC0`, f31=f2.
11. `fn_800a4c40` signed byte — VERIFIED. `0x800A4C68 extsb` + `0x800A4C70
    xoris ...,0x8000` (XOR of bit 31) is the signed-32 conversion; expression
    matches.
12. `fn_800b7290` two-sided clamp — VERIFIED. `0x800B7330` splits on CR1[LT];
    `0x800B7334 fneg` on the negative path; `0x800B7354`/`0x800B7384` compare
    `angle` vs `extsh(fctiwz(..))` and clamp in the correct direction.
13. `fn_800909a0` state nibble — VERIFIED. `0x800909D4 rlwinm 24,28,31` =
    `(flags>>8)&0xF`.
14. `fn_800909a0` `fn_80078520` slot — VERIFIED. `0x80090C5C` reloads
    `[child+0x16C]` after both relink calls (`0x80090C38/0x80090C58`).
15. `fn_80090cf0` bit gate — VERIFIED. `0x80090DC4 rlwinm 28,31,31` = `(x>>4)&1`.

## src/game/worldmap.rs

16. `wm_landing_gate_release` -> `fn_8013e750` — VERIFIED. `0x8013E750` is
    exactly the slot-0x28/0x10 compare against `0x803767F0`, calls
    `0x8013E5C0` and returns 1/0; canonical body matches.
17. `fn_801430e0` ceiling grouping — VERIFIED. `0x8014320C fadds f1=f3+f4`
    (owner.y + patch/scale) then `0x80143218 fadds f31=f5+f1`.
18. `fn_80103410` argument shuffle — VERIFIED. `0x80103410` `mr r9,r8;
    mr r8,r7; li r7,0` => target gets `(0, p5, p6)`; `p7` dropped.

## src/game/task.rs

19. `step_float_clamped` overshoot — VERIFIED. `0x8015F4C0 fmuls f2,f2,f3`
    (delta * overshoot), single rounding.

## src/render/geometry.rs

20. `fn_8000e910` scale/offset roles — VERIFIED. Prologue `0x8000E934
    mr r30,r6` (offset) and `0x8000E93C mr r29,r5` (scale); u16 fields are
    scaled by r30 (`0x8000EAC4/0x8000EAD4`) and the 2-float translation comes
    from r29 (`0x8000EB98/0x8000EB9C`).

## src/scenes

21. `sc_multi.rs` `fn_807adc00` raw height — VERIFIED. `0x807ADCD8` call gets
    the possibly-modified f4; `0x807ADD04..0x807ADD24` rebuilds `raw_height`
    from `lhz 4(r3)` for the `0x802BFFF0` call.
22. `sc_stage.rs` `fn_807b8cb0` globals — VERIFIED. `0x807B8D74` r4=0x8042A1C8,
    `0x807B8D78` r3=0x80429E98, `0x807B8DA8` r26=0x8042A038, `0x807B8E28`
    `stb ...,0x8042A225`. The 0x8043 spellings were wrong.

## src/world_map

23. `bgm_sync.rs` `fn_80102db0` — VERIFIED. `0x80102DDC fdivs f1,f31,f1`.
24. `boss_base.rs` `fn_80788090` low byte — VERIFIED (equivalent): the stored
    byte is the low byte of each word either way; `read_u32 as u8` is harmless.
25. `bubble.rs` `fn_8075da30` — VERIFIED. `0x8075DAB0 lha r6,0x3C(r8)` at
    `0x808147D4`.
26. `bubble.rs` `fn_8075dc40` `first` — VERIFIED. `0x8075DCC8/0x8075DD00
    lfs f1,0x4(r3)` with r3=0x80814798 = `record+0x04`; the 2.5 constant is
    `rel(0x8081479C)` (`scale`).
27. `killer.rs` `fn_80768590` — VERIFIED. `0x8076863C bl 0x80768680` runs
    unconditionally; `0x80768640..0x80768654` returns 1 only if carrying==0
    and the probe != 0.
28. `koopa_jr.rs` `fn_8076da30` 0.5 — VERIFIED. `0x8076DBB8` call uses f2 =
    `[0x807CF228]` = 0.5.
29. `koopa_ship.rs` frames 0x80816C64 — VERIFIED. `0x807703EC/0x80770404`,
    `0x80770430`, `0x80770728` are `lha` (signed 16-bit); value 90.
30. `koopa_ship.rs` 0x80816C88 — VERIFIED. `0x807708C0 lha r0,0xA0(r3)` = 30.
31. `map.rs` `fn_80772ad0` half — VERIFIED. `0x80772B88..0x80772B90`
    `rlwinm 1,31,31` (sign) + `add` + `srawi 1` = floor(/2).
32. `multi_course_select.rs` `fn_8062d120` pane — VERIFIED. `0x8062D168
    lwzx r0,r31,r0` indexes with `selector*4`, not the loop counter.
33. `multi_course_select_contents.rs` `fn_806306c0` — VERIFIED. `0x806306FC
    lwzx r4,...` keeps the table word; the else arm `0x8063076C` forwards r4
    unchanged to `0x80630660`.
34. `multi_course_select_contents.rs` `fn_80630e60` frame — VERIFIED.
    `0x80630E84 addi r3,r1,8`; no store to `r1+0x14` (word 3).
35. `note.rs` `fn_80776440` eps — VERIFIED. `0x807765E8 fcmpo`, `cror 2,0,2`
    (LT|EQ), `rlwinm. 3,31,31`, `bc 12,2` -> countdown only for `|d| <= eps`
    (not for NaN).
36. `player.rs` `fn_807986b0` — VERIFIED. `0x807986CC lha r0,0xB8(r5)` with
    r5=0x8031D39C => 0x8031D454, signed.
37. `player.rs` `fn_807987e0` — VERIFIED. `0x8079880C lha r0,0xB8(r4)`.
38. `player.rs` `fn_8079a7d0` — VERIFIED. `0x8079A7F8 lwz r3,[0x8042A18C]`,
    `0x8079A7FC bl 0x80775150`; r4 still holds the entry id (never clobbered),
    so the two-argument forwarding is right.
39. `player.rs` `fn_80798f10` return — **WRONG (fixed)**. `0x807991E0
    mr r3,r31` returns the index, but `0x80798FEC li r31,4` / `0x80799000
    li r31,2` rewrite r31 in the 0x0E remap. The committed edit only changed
    `pose`->`index`, leaving the remap unapplied, so the return (and later
    `index` uses) were stale for index 0x0E. Made `index` mutable and assign
    `key` in that branch.
40. `player.rs` `fn_8079d3c0` — VERIFIED. `0x8079D71C/0x8079D724` two loads,
    then `0x8079D72C lhz 4(r3)`.
41. `puku.rs` `fn_807a0bd0` — VERIFIED. `0x807A0C00 lwz r5,0x688(r30)` then
    `0x807A0C0C lwz r5,0x4(r5)`.
42. `puku.rs` `fn_807a0090` constants — VERIFIED (runtime init, not static
    image): `0x807A017C/188/194` read `0x8081BEA4/A8/AC`, and
    `0x807A0200/214/21C` read `0x8081BEF0/F4/F8`; the init at
    `0x807D02B8=20.0`, `0x807D02BC=-50.0`, `0x807D02C0=200.0` produces
    `0,20,0` and `-50,0,200`.
43. `sc_w_map.rs` `fn_807b9e40` — VERIFIED. `0x807B9E90 stw r5,0x8042A254`
    with r5=0.
44. `spline.rs` `fn_80106620` weights — VERIFIED. `0x80106728..0x801067E8`:
    w0=`span*((scale*wa-wb)-t)`, w1=`W54+((scale-span)*wb+(span-q)*wa)`,
    w2=`span*(wb-wa)`, w3=`span*t+((span-scale)*wb+(q-scale*span)*wa)`.
45. `spline.rs` `fn_80106620` combination — VERIFIED. Products pair
    w0 with point 0x50, w1 with 0x5C, w2 with 0x74, w3 with 0x68; stores
    out = p0*w0 + p2*w1 + p1*w3 + p3*w2 (`0x80106818/1C/24/4C..54`).
46. `sub_player.rs` `fn_8077fa10` — VERIFIED. `0x8077FAB4 addi r3,r30,0xAC`
    (r30 = actor) as the first integer arg to `0x80160AE0`.
47. `sub_player.rs` `fn_80780010` vectors — VERIFIED. Stack objects at
    `r1+0x2C`/`+0x20`/`+0x14` are first/second/third; `0x80780134` passes
    `r1+0x2C` to `0x80780BD0` and `0x80780144/48/4C` pass `r1+0x20`,`+0x14`,`+8`
    to `0x807813F0`.
48. `sub_player.rs` `fn_807816b0` angle order — VERIFIED. `0x80781724 fmuls`
    (rate*index), `0x8078173C fdivs /(count-1)`, then `*32767`, `/180`.
49. `sub_player.rs` `fn_80780e20` level constants — **WRONG (fixed)**.
    `0x80780E90 bc 12,2` branches to `0x80780EA0` when `level==0`, which loads
    `0x94(r29)` = 0x807CF69C = **1.0**; the non-zero path loads
    `0x1C8(r29)` = 0x807CF7D0 = **0.95**. The committed edit swapped them;
    restored `level==0 -> 1.0`, else `0.95`.
50. `sub_player.rs` `fn_8077c670` — VERIFIED. `0x8077C8D0/0x8077C8E0` two
    loads, then `0x8077C8E8 lhz 4(r5)`.

## src/render/gx_band.rs (committed hunks only)

51. `fn_80295a90` ratio — VERIFIED. `0x80295B20 fdivs f1,-[m+0x20],len0`.
52. `fn_80295a90` planar — VERIFIED. `0x80295B5C fcmpo`, `cror 2,1,2`
    (GT|EQ), `bc 4,2` -> sqrt only for ordered `>= eps`; `!(x>=eps)` matches.
53. `fn_80282040` grouping — VERIFIED. `0x802820F4 fadds (2d + 0.88x)` then
    `0x802820FC fadds -0.12 + that`.
54. `fn_802a0660` mode — VERIFIED. `0x802A06F4 lfs` + `fctiwz`, truncation.
55. `fn_802a0660` unordered arm — VERIFIED. `0x802A0750 cror 2,1,2` + `bc 4,2`
    sends LT/unordered to the subtract arm.
56. fused `ps_madd` lengths/dots — VERIFIED for `fn_802960F0`
    (`0x80296108 ps_madd f5,f4,f4,f6` + `ps_sum0`); the identical
    `sincos_table`/`band_table_sincos`/`fn_80296260`/`fn_802963b0`/
    `fn_80295c20` edits use the same one-rounding idiom.
57. `fn_80298720` ramp sqrt — VERIFIED. `0x8029888C fcmpo`, `cror 2,0,2`
    (LT|EQ), `bc 4,2` -> `!(ramp <= 0)`.
58. `fn_80298ed0` count type — VERIFIED. `0x80298F78 cmpi r6,1` (signed) and
    `0x80298FA4 bc 12,0` exits for `count < 1`; `i32` is right.

## Out of scope / observations (not changed by this diff, not edited)

- `bubble.rs` `fn_8075dc40`: the `if actor.z <= position[2]` arm selector is
  inverted versus `0x8075DCC0 bc 4,0` (first arm is `position[2] < actor.z`).
  This predates `cd9f615`; flagging only.
- `koopa_ship.rs:236`: `0x80770498 lha r4,0x9E(r4)` = `0x80816C86` is read
  with `read_u16(..) as i32` (no sign extension). Pre-existing, values are
  positive so behaviour is unchanged.
- `src/render/gx_band.rs` was dirty while this pass ran (other lane); the
  working-tree edits there (e.g. `fn_80296ce0` ordering, normalise guards) were
  not reviewed or modified. The committed `fn_80298b80` emit still passes
  `zero, zero` while `0x80298E44/0x80298E4C` show `fmr f5,f28`/`fmr f6,f28`;
  that predates this diff and is being addressed elsewhere.
