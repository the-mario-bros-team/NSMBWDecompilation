# Lane BC review — d442c07..HEAD (lanes AH / AM / AN / AT + AR/AS corrections)

Independent re-decode of every hunk in `src/render/gx_band.rs`,
`src/resource/archive.rs`, `src/resource/bres.rs`, plus the review corrections in
`src/ui/lyt.rs`, `src/world_map/{player,sub_player}.rs` and `src/game/bosses.rs`.
Disassembly: `tools/disasm-ppc.js` on `work/dol/main.elf`,
`work/rels/elf/d_basesNP.elf`, `work/rels/elf/d_en_bossNP.elf`. `r2 = 0x80433080`.

## Verdicts

### src/render/gx_band.rs (lane AH)

1. `fn_8028e5e0` (0x8028E5E0) — **VERIFIED**. 0x8028E664 `bc 4,1` (bgt→0x670),
   0x8028E670 `bc 4,0` (blt→0x67C): both failure arms are skipped for NaN, so
   NaN passes the middle test; `b>0`/`b<0` return 3. 0x8028E6C8 `bc 4,1` gives
   `1` unless the sum is GT 1.0. Constants 0x8042EC20..EC28 = -1, 1, 0.
2. `fn_8028e6f0` (0x8028E6F0) — **VERIFIED**. Same polarities: 0x8028E774/780,
   later checks 0x8028E798 `bc 12,0` + 0x8028E7A4 `bc 4,1`, 0x8028E7C0 `bc 4,1`.
3. `fn_8028e7e0` (0x8028E7E0) — **VERIFIED**. 0x8028E864 `bc 4,1`→0x870 then
   0x8028E870 `bc 4,0`→0x87C: `>0→2`, `<0→3`, else (0/NaN) `1`.
4. `fn_80292b60` (0x80292B60) — **VERIFIED**. 0x80292B78..BB0: manager+0x20 →
   +0xBC → +0x20 → `*` (0x80292BA8 `lwz r3,0(r3)`) → vtable `*` +0x4C probe;
   0x80292BBC checks the probe, 0x80292C20 loads `+0x1C` then `+0x10` of the
   child, `r3` still the node. Four loads after manager, as documented.
5. `normalize3` (0x802A6530) — **VERIFIED**. 0x802A6564 `bc 4,0` → normalise
   unless ordered LT; NaN normalises. Delta at 0x802A65E0 is the `fn_802a64b0`
   copy (`bc 12,0` skips on LT).
6. `normalize_axis` (0x8029D060) — **VERIFIED**. 0x8029D060 `bc 4,0`; epsilon is
   `r2-0x4140` = 0x8042EF40, matching the Rust address.
7. `fn_80294b30` (0x80294B30) — **VERIFIED**. Array 0 cursor `r12 = vectors+4`
   (0x80294BC4) and first delta at `r31 = vectors+4*count+4` (0x80294BC8/BD8),
   store at 0x80294BF8 with `i<count` at 0x80294C24/28. Array 1 cursor
   `vectors+8*count+8` (0x80294BD4), delta `...+4*extra+8` (0x80294BEC/BF0),
   `i<extra` at 0x80294C60/70. Value base 0x80294BEC.
8. `fn_80296ce0` (0x80296CE0) — **VERIFIED**. 0x80296D5C `bc 4,0` (residual<1 →
   1 at 0x80296D64), 0x80296D80 `bc 4,1` (residual>65535 → 0xFFFF at 0x80296D88),
   else `fctiwz` sub + `rlwinm ..,0,16,31` at 0x80296D94..A4.
9. `fn_8029cfc0` (0x8029CFC0) — **VERIFIED**. 0x8029D128..D140 copies
   +0x6C/+0x7C/+0x8C to the stack and normalises directly (0x8029D15C `bc 4,0`);
   no `bl 0x80238420` on that path (the only transform calls are 0x8029D0F4
   `0x801C1160` and 0x8029D0xx `0x80238420` for the first two columns).
10. `fn_80298720` (0x80298720) — **VERIFIED**. 0x8029888C `fcmpo` + 0x80298890
    `cror 2,0,2` + 0x80298894 `bc 4,2` takes the sqrt arm for GT and unordered.
11. `fn_80298b80` (0x80298B80) — **VERIFIED**. 0x80298CE0 `fmuls`/0x80298CE4
    `fmuls f27` = `2*(pi*frac)`; 0x80298C90 sets f28 = 0.0 and the non-wrap emit
    at 0x80298E24..E64 passes f5=f6=f28 (0.0), f7=f27 (base), f8=0.0; wrap emit
    0x80298DF4/DF8 f5=f28, f6=f22 (step). Code matches; the "no f5 argument in
    this ABI" comment was false (f1-f13 are float arg registers) and is corrected.
12. `fn_80298ed0` (0x80298ED0) — **VERIFIED**. 0x80298F78 `cmpi r6,1` + 0x80298FA4
    `bc 12,0` = signed `count <= 0 → return`; 0x8029943C `xoris 0x8000` + bias
    = signed `count as f32`; loop test 0x8029945C `cmp` signed.
13. `fn_80296820` (0x80296820) — **WRONG (fixed)**. 0x80296B98 `fmuls f2,f1,f7`
    (f1=pi, f7=r1) then 0x80296BA4 `fmuls f2,f0,f2` (f0=2.0) ⇒ **f2 = 2*(pi*r1)**;
    0x80296B9C `fdivs f1,f4,f5` (r2) then 0x80296BA0 `fmuls f1,f6,f1`
    (f6=*(emitter+0x80)) ⇒ **f1 = 0x80*r2**. The lane-AH hunk had swapped r1/r2.
    Reverted to `0x80 * r2`, `two * (pi * r1)`.
14. `fn_802a64b0` (0x802A64B0) — **VERIFIED**. 0x802A65E4 `bc 12,0` skips the
    normalise only on ordered LT.
15. `fn_802a3160` (0x802A3160) — **VERIFIED**. Second normalise 0x802A3260/64
    `bc 4,0`.
16. `fn_802ac0e0` (0x802AC0E0) — **VERIFIED**. 0x802AC11C `cntlzw r0,r28`,
    0x802AC120 `rlwinm r0,r0,27,5,31`, 0x802AC124 `stb r0,0xe(r3)`: only
    `clz==32` survives ⇒ `(param_3==0) as u8`.

### src/resource/archive.rs (lane AM)

17. `fn_802b9360` (0x802B9360) — **VERIFIED**. 0x802B93A8/B0 sets r3/r4 and
    leaves r5 = incoming `extra`; `bl 0x801D4380` at 0x802B93B0.
18. `fn_802b9840` (0x802B9840) — **VERIFIED**. Same shape; r5 untouched up to
    `bl 0x801D4B80` at 0x802B9890.
19. `fn_802b9b80` (0x802B9B80) — **VERIFIED**. 0x802B9BD8 `bl 0x801D5180` with
    r3/r4 computed and r5=arg3, r6=arg4 untouched; 0x802B9C08..10 forwards
    r4=sub, r5=extra (arg4) to 0x802B9AB0.
20. `fn_802b6860` (0x802B6860) — **VERIFIED**. 0x802B6874 `lwz r4,4(r3)`,
    0x802B6884 `lwz r3,-0x48B8(r13)`, 0x802B6888 `bl 0x801D5550` → (root, block).
21. `fn_802bc670` (0x802BC670) — **VERIFIED**. 0x802BC668 (r3=spanned+0xA0,
    r4=0x20) and 0x802BC6A4 `bl 0x802B8CC0` with r5 untouched = `heap`.
22. `fn_802bc560` (0x802BC560) — **VERIFIED**. 0x802BC5A0 `mr r4,r30` (size),
    0x802BC5A4 `mr r5,r31` (heap), 0x802BC5A8 `bl 0x802BC670`; 0x802BC590
    r5=4 for 0x802B9240.
23. `fn_802b1c90` (0x802B1C90) — **VERIFIED**. 0x802B1CA0 `mr r31,r3`,
    0x802B1CA4 `bl 0x802AB550` with r3=this and r4 = incoming second arg.
24. `fn_802bb030` (0x802BB030) — **VERIFIED**. 0x802BB07C..88 are `stfs` f1/f2/f3/f0
    to +0x14/+0x18/+0x1C/+0x20; f3=x+width (0x802BB03C), f0=y+height (0x802BB044).
25. `fn_802bac30` (0x802BAC30) — **VERIFIED**. 0x802BAC50 `lwz r12,4(r3)` then
    0x802BAC54 `lwz r12,0x1C(r12)`, 0x802BAC5C `bcctr` with r3 still = parent.
26. `fn_802bbfd0` (0x802BBFD0) — **WRONG (fixed)**. Every `third_is_zero` arm was
    inverted (r29 is true when 0x801DD1D0's byte is 0, so `bc 12,2` at
    0x802BC068/70 is the *else*, and the `beq` on `cmpi r29,0` selects the
    `!third_is_zero` load). Correct ladder: inner×wide `third?1:6`, inner×!wide
    `third?4:9`, outer×wide `third?0:5`, outer×second `third?3:8`, else
    `third?2:7` (loads 0x802BC084/8C/9C/A4/BC/C4/DC/E4/F4/FC = 4/18/10/24/0/14/
    C/20/8/1C). Both the new and the pre-d442c07 version were wrong; the fix
    keeps the new structure and repairs the polarities.
27. `fn_802bd4a0` (0x802BD4A0) — **VERIFIED**. 0x802BD4B8 `mr r31,r3`,
    0x802BD4C4 `bl 0x802BA2D0` with r3 still = this.

### src/resource/bres.rs (lanes AN / AT)

28. `res_palette_table_copy` (0x8023CEC0) — **VERIFIED**. 0x8023CF64 `addi r30,
    r30,52` and 0x8023CF6C `addi r28,r28,52`: 0x34 stride for both byte tables;
    word pointers advance 0x14 (0x8023CF60/68). Doc mentions of 0xD corrected.
29. `mdl_buffer_word_emit` (0x8023C610) — **VERIFIED**. Non-sync 0x8023C678
    `stb 0x40`, 0x8023C680 `stw data`, 0x8023C684 `stw count` (skip path
    0x8023C67C/680/684); second path 0x8023C6D8..E0.
30. `mdl_aux_buffer_word_emit` (0x8023C6F0) — **VERIFIED**. 0x8023C744..4C
    `stb 0x40` / `stw block` / `stw size`.
31. `res_gx_word_emit_20` (0x8023CB00) — **VERIFIED**. 0x8023CB1C..28.
32. `res_gx_word_emit_80` (0x8023CB30) — **VERIFIED**. 0x8023CB4C..58.
33. `res_cache_emit_40` (0x8023D5B0) — **VERIFIED**. 0x8023D5D4..DC (block 0x40).
34. `res_cache_publish_counted` (0x8023DDD0) — **VERIFIED**. Thresholds 0x8023DE1C/
    40/60 `cmpli` 2/4/8 (sizes 0x20/0x40/0x80/0xA0), non-sync 0x8023DE2C..38 etc.

### Review corrections

35. `src/ui/lyt.rs` `fn_801938c0` (0x801938C0) — **VERIFIED**. 0x8019392C
    `rlwinm r0,r0,0,15,13` excludes only MSB-bit 14 = 0x00020000, so
    `& 0xFFFDFFFF` is right; 0x8019393C/40 `oris 1`/`ori 1`.
36. `src/world_map/player.rs` `fn_80798f10` (0x80798F10, d_basesNP) — **VERIFIED**.
    Remap only when 0x80100F70 returned 0 (0x80798F60 `beq`→0xFE0) and index==14
    (0x80798FE0); 0x80798FEC `li r31,4` / 0x80799000 `li r31,2` rewrite the
    index register used at 0x807990F0, 0x80799104 and 0x807991B4.
37. `src/world_map/sub_player.rs` `fn_80780e20` (0x80780E20) — **VERIFIED**.
    r29 = 0x807CF608; 0x80780E8C `cmpi r3,0`/`beq`→0x80780EA0 loads
    0x807CF69C (1.0) for level 0, else 0x80780E94 loads 0x807CF7D0 (0.95).
38. `src/game/bosses.rs` `fn_80c509b0` (0x80C509B0) — **VERIFIED**. 0x80C50A68
    `fcmpo` limit,length + 0x80C50A6C `cror 2,1,2` + 0x80C50A74
    `rlwinm ..,3,31,31` extracts CR0.EQ=(limit>=length); 0x80C50A78 `beq` skips
    the store, so unordered does not store.
39. `src/game/bosses.rs` `fn_80c56390` (0x80C56390) — **VERIFIED**. 0x80C56558
    `lfs`/0x80C5655C `lfs`/0x80C56560 `fsubs`/0x80C56564 `fmuls`/0x80C56568
    `fdivs` ⇒ all-single `distance_b*(dy)/distance_a`; the equal branch
    0x80C56548..54 returns `mgr[0xB0]-mgr[0xBC]` as f32.

## Notes (no code change)

- Concurrent edit warning: `fn_802bbf40` (0x802BBF40) in `archive.rs` changed in
  the working tree *during* this review (it was clean at `git status` when the
  review started and is not a lane-BC edit). A quick decode confirms the new
  hunk is right: 0x802BBF50 `cmpli r0(mode-1),1` + 0x802BBF54 `bc 12,1` sends
  modes 1 and 2 to `r2-0x3F28` (0x8042F158 = 50.0) and every other mode to
  `r2-0x3F24` (0x8042F15C = 59.94), i.e. `mode 1|2 → FAST`.
- `fn_80294b30` doc text describing "first delta read one word past the array
  start, reproduced as written" contradicted the repaired code; the Confidence
  paragraph was corrected to the actual offsets.
- `fn_80298b80` inline comment about f5 "not existing in this ABI" was false
  (f1–f13 are float argument registers); corrected to state the 0.0 values.
- `bres.rs` doc statements about a `0xD`-byte palette entry were stale after the
  0x34 fix; corrected in the same function's doc block.

## Verification

`cargo check --lib`: 0 errors, 24 warnings (baseline).

## Tally

39 bodies reviewed: 37 VERIFIED (2 with corrected comments), 2 WRONG (both
fixed), 0 UNSURE.
