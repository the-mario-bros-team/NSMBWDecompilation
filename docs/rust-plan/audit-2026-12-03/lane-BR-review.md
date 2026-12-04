# Lane BR - independent verification of early fixes (f728c98..151ac3d)

Repo state when reviewed: HEAD `001af9c` (the range has since received later
lane fixes). Files: `src/ui/lyt.rs`, `src/menus/*.rs`, `src/hud/*.rs`,
`src/framework/*.rs`, `src/world_map/player.rs`, `src/world_map/sub_player.rs`.
All addresses decoded from `work/dol/main.elf` or
`work/rels/elf/d_basesNP.elf` with
`$env:LEN='...'; $env:STOP='0'; node tools/disasm-ppc.js <elf> <addr>`.
`cargo check --lib` -> 0 errors, 24 warnings (baseline).

Reviewed 32 bodies. No edits made: the two early diffs that the listing
disproves were already corrected in the tree by later commits (AR, AS), and
every other site still matches the shipped instructions.

## src/ui/lyt.rs

1. `fn_8017f450` @0x8017F450 - **VERIFIED**. `0x8017F4A8 bl 0x80004364`
   (`memcpy`), `r3=group+0x18` (0x8017F4A4), `r4=resource+8` (0x8017F490),
   `r5=0x10` (0x8017F488). Not `strncpy`.
2. `fn_80189b50` @0x80189B50 - **VERIFIED**. vtable `+0x0C` (0x80189B6C),
   then `xoris r3,r3,0x8000` (0x80189B78) = signed int->float; loads
   `+0x24` (0x80189B90), `fmuls` 0x80189BA4.
3. `fn_80189bc0` @0x80189BC0 - **VERIFIED**. vtable `+0x10` (0x80189BDC),
   `xoris` 0x80189BE8, source `+0x28` (0x80189C00).
4. `fn_80189c30` @0x80189C30 - **VERIFIED**. vtable `+0x14` (0x80189C4C),
   `xoris` 0x80189C58, source `+0x28` (0x80189C70).
5. `fn_80189a80` @0x80189A80 - **VERIFIED**. first vtable `+0x10`
   (0x80189ABC), `xoris` 0x80189AC8, `fdivs` 0x80189AF4, `stfs +0x28`
   0x80189B14; second vtable `+0x0C` (0x80189AF0), `xoris` 0x80189B00,
   `fdivs` 0x80189B1C, `stfs +0x24` 0x80189B20.
6. `fn_8018bca0` @0x8018BCA0 - **VERIFIED**. vtable `+0x34` (0x8018BCD4),
   `xoris r3,r31,0x8000` 0x8018BCE8 (signed), `fmuls` 0x8018BD18,
   `fadds` 0x8018BD1C.
7. `fn_8018e660` @0x8018E660 - **VERIFIED**. identical copy of the
   `fn_8018bca0` shape (signed metric -> float).
8. `fn_8018d540` @0x8018D540 - **VERIFIED**. tag test `cmpi 25,4`
   0x8018D7D8; `0x8018D7E4 mr r3,r30` with `r30`=`r6`=`length`
   (0x8018D58C) -> returns `length`, not `cursor-text`. Glyph:
   `xoris` 0x8018D874 (signed), `fmuls` 0x8018D888, `fadds` 0x8018D88C.
9. `fn_8018ff00` @0x8018FF00 - **VERIFIED**. wide twin: tag 4 at
   0x80190198, `mr r3,r30` 0x801901A4 returns `length`; glyph `fmuls`
   0x80190248 + `fadds` 0x8019024C.
10. `fn_80193740` @0x80193740 - **VERIFIED**. minute table `+0x190`
    (0x8019379C), second table `+0x1C0` (0x801937BC), `fmuls` 0x801937CC,
    percent table `+0x0` (0x801937D8), `fmuls` 0x801937DC. Shipped grouping
    is `percent * (minute * second)`, exactly the rewritten expression.
11. `fn_80193ff0` @0x80193FF0 - **VERIFIED**. Q branch stores
    `stfs f4,0x14(r4)` at 0x80194180 (not an integer); `fdivs` at
    0x8019417C, ticks bytes 0x8019412C..0x80194168. `0x1C` stays an
    integer store (0x801941AC).
12. `fn_801938c0` @0x801938C0 - **WRONG at 151ac3d, now correct**. The
    instruction is `rlwinm r0,r0,0,15,13` (0x8019392C). MSB-first MB=15,
    ME=13 gives mask `0xFFFDFFFF` (clears 0x00020000), not `0xFFFFBFFF`.
    HEAD has 0xFFFDFFFF again via `bc4c2eb` (lane AR). `oris 0x1`
    (0x8019393C) + `ori 0x1` (0x80193940) = `| 0x00010001` confirmed.
13. `fn_80185870` @0x80185870 - **VERIFIED** code. glyph `xoris`
    0x80185B60, `fmuls f0,f0,f28` 0x80185B74, `fadds` 0x80185B78.
    Minor note: the copied comment cites 0x8018D888/0x80190248 (the sibling
    bodies), not this body's 0x80185B60/0x80185B74; no code impact.

## src/world_map/player.rs

14. `fn_807986b0` @0x807986B0 - **VERIFIED**. `lis 0x8032` +
    `addi -11364` = 0x8031D39C (0x807986C0), `lha r0,0xB8(r5)` 0x807986CC =
    0x8031D454, `stw 0x2B4` 0x807986D4.
15. `fn_807987e0` @0x807987E0 - **VERIFIED**. `lha 0xB8(r4)` 0x8079880C,
    `stw 0x2B4` 0x80798814 (same 0x8031D454).
16. `fn_8079a7d0` @0x8079A7D0 - **VERIFIED**. `0x8079A7EC mr r30,r4`,
    `0x8079A7F8 lwz r3,[0x8042A18C]`, `0x8079A7FC bl 0x80775150`
    -> `(scene, id)`; both follow-up calls forward `r4=id`.
17. `fn_80798f10` @0x80798F10 - **VERIFIED**. `0x80798F48 mr r31,r3`
    (index from 0x80775030), `0x80798F54 lwz r28` (pose); epilogue
    `0x807991E0 mr r3,r31` returns index, not pose.
18. `fn_8079d3c0` @0x8079D3C0 - **VERIFIED**. `0x8079D71C lwz
    [0x8042A480]`, `0x8079D724 lwz 0(r3)`, `0x8079D72C lhz 4(r3)` =
    two dereferences before `lhz`.

## src/world_map/sub_player.rs

19. `fn_80780010` @0x80780010 - **VERIFIED**. manager vector at
    `r1+0x2C` (0x807800B8), this vector at `r1+0x20` (0x807800D0), second
    manager vector at `r1+0x14` (0x807800E8). Zeroes `r1+0x30`
    (0x80780118) and `r1+0x18` (0x80780120) = both manager copies' y, not
    the this copy. `0x80780134 r5=r1+0x2C` to 0x80780BD0;
    `0x80780144/48 r4=r1+0x20, r5=r1+0x14` to 0x807813F0.
20. `fn_807816b0` @0x807816B0 - **VERIFIED**. `fmuls` rate*index
    0x80781724, `fdivs` by (count-1) 0x8078173C, `fmuls` 32767 0x80781754,
    `fdivs` 180 0x80781764 -> `(rate*index)/(count-1)*32767/180`.
21. `fn_80780e20` @0x80780E20 - **WRONG at 151ac3d, now correct**. `r29`
    = 0x807CF608. `0x80780E90` branch-if-equal to 0x80780EA0, which loads
    `0x94(r29)` = 0x807CF69C = 1.0; nonzero falls through to
    `0x1c8(r29)` = 0x807CF7D0 = 0.95. So `level==0` -> 1.0. ELF data
    checked: F69C=3F800000, F7D0=3F733333. HEAD restored by `1567bb2`
    (lane AS).
22. `fn_8077c670` @0x8077C670 - **VERIFIED**. `0x8077C8D0 lwz
    [0x8042A480]`, `0x8077C8E0 lwz 0(r5)`, `0x8077C8E8 lhz 4(r5)`.
    limit 200.0 from `0x807CF6B4` (0x8077C8F0).

## src/menus

23. `fn_80603860` @0x80603860 (`character_change_select_base.rs`) -
    **VERIFIED**. `0x806038E0 lwz [0x8042A480]`, `0x806038E8 lwz 0(r6)`,
    `0x806038F0 lhz 4(r6)`; 2^52 bias at 0x80603874 and subtrahend
    0x807C66C8 at 0x80603878.
24. `fn_80613680` @0x80613680 (`easy_pairing.rs`) - **VERIFIED**.
    `0x8061370C bl 0x80195380(_,0x86,1)`, then `0x80613714 bl
    0x80069530(i)`, then `0x80613724 bl 0x80195380(_,0x87,value)`.
25. `fn_80615e80` @0x80615E80 (`file_select.rs`) - **VERIFIED**.
    `0x80615EE0 cmpli r9,2` + `0x80615EE4 bclr 12,1` = unsigned `> 2`.
26. `fn_806258d0` @0x806258D0 (`model_play_base.rs`) - **VERIFIED**.
    `0x8062591C bl 0x800CE210`; `0x80625920 rlwinm rc r0,r3,0,24,31` =
    low-byte test; loops 10/42/3 at 0x80625930/3C/48.
27. `fn_80625ac0` @0x80625AC0 (`model_play_base.rs`) - **VERIFIED**.
    Words 4..15 (`r1+0x18..0x44`) are `widget+0x84..0xB0`
    (0x80625B28..0x80625B4C); floats `r1+8/0xC/0x10` from `+0x90`,
    `+0xA0`, 0x807C6F80 (0x80625B50..0x80625B58); `r1+0x14` untouched.
28. `fn_8010c510` @0x8010C510 (`select_cursor.rs`) - **VERIFIED**.
    `0x8010C76C bl 0x8010C780`; GPR `r3` is never rewritten (float loads
    only touch FPRs), `r4` only read at 0x8010C518 -> `call2(this,index)`.
29. `fn_8010dc80` @0x8010DC80 (`warning_manager.rs`) - **VERIFIED**.
    `0x8010DD08 cmpli r30,3` + `0x8010DD10 bgt` gives `previous < 4`;
    `0x8010DD24 lwzu r12,0x5C(r3)` leaves `r3=owner+0x5C`, `0x8010DD28
    +0x28`, `0x8010DD30 bcctr`; child vtable `+0x10` at 0x8010DD34/40,
    arg 0x80371870 at 0x8010DD3C.

## src/hud and src/framework

30. `fn_8060ea50` @0x8060EA50 (`hud/course_time_up.rs`) - **VERIFIED**.
    `0x8060EA58 lis r4,0x807c`, `0x8060EA60 lfs 0x69F4(r4)` = load from
    0x807C69F4, stored to `r1+0x10` (record[2]) at 0x8060EAF0.
31. `fn_801079b0` @0x801079B0 (`framework/dvd_error_wide_msg.rs`) -
    **VERIFIED**. `0x801079C0 lwz 0xE0(r3)` (mode), `0x801079C8 mulli 12`,
    `0x801079CC add r3`, `0x801079D0 lwzx` from `r4=column*4`; no extra
    `+0xE0` in the address.
32. `stage_effect_pool_init` @0x800931F0 (`framework/effect_manager.rs`) -
    **VERIFIED**. `0x800932B8 bl 0x800E28A0`, `0x800932BC stw r4`, then
    `0x800932CC lfs r0,0xC(r1)` reinterprets the low return word as f32,
    `fctiwz` 0x800932DC, `0x800932F4 rlwinm r6,0,16,31` = `& 0xFFFF`.

## Summary

- 32 bodies reviewed across 12 files.
- VERIFIED: 30.
- WRONG (early diff; already re-fixed later in the tree): 2
  - `fn_801938c0` mask (`0xFFFDFFFF`, fixed by lane AR `bc4c2eb`).
  - `fn_80780e20` scale order (level==0 -> 1.0, fixed by lane AS `1567bb2`).
- UNSURE: 0.
- One minor documentation nit only: `fn_80185870`'s copied comment cites the
  sibling bodies' instruction addresses.
