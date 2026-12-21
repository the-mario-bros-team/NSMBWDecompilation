# Lane BG - hud / framework / game_data audit (continuation of L, T, AI, AQ)

Scope: the last `# Confidence: medium`/`low` bodies in `src/hud/`,
`src/framework/` and `src/game_data/` not settled by lanes L, T, AI or AQ.
Those four reports were read first; their bodies were not re-audited. The
`0x806..`/`0x807..` bodies come from `work/rels/elf/d_basesNP.elf`, the rest
from `work/dol/main.elf`. Every listing was decoded with `STOP=0` over the
whole function.

Result: **1 FIXED**, 19 newly audited CORRECT, plus one cross-check of the
AQ-settled `0x800B3E50` (entry 14 below, not counted as new), 0 UNSURE.
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### 0x8061B890 - `fn_8061b890` - src/hud/game_over.rs

Verdict: FIXED.

The palette write-back passes a **sign-extended** byte, not a zero-extended one:
- `0x8061BA60 lbz r0,0x0(r27)` reloads the saved palette byte.
- `0x8061BA6C extsb r5,r0` sign-extends it into the third argument.
- `0x8061BA70 bl 0x800CE310` then receives `r5` in the range `-128..127`.
The Rust wrote `palette[i] as u32`, i.e. `0..255`. Changed to
`palette[i] as i8 as i32 as u32`.

Everything else in the 628-byte body matches: `0x8061B8A4..0x8061B8C4`
`0x8042A040`/`0x8042A040` manager and `0x80429F7C` players loads,
`0x8061B8B8` the `0x800E0380(manager,-1)` call, `0x8061B8C0` the
`extsb` of `+0x26`, `0x8061B8D4..0x8061B8F0` the four-entry palette loop,
`0x8061B90C..0x8061B940` the 10x42 body loop through `0x800CE2C0`,
`0x8061B944..0x8061B954` the special `(2,3,1)` read, `0x8061B958..0x8061B99C`
the four id loads and `0x80354E90` pointer lookups, `0x8061B99C` the
`0x800B2FB0` call, `0x8061B9A0..0x8061B9C4` `0x800E1840(manager,slot)` and the
seven `0x800BB3C0(players,i)` calls, `0x8061B9C8..0x8061BA58` the four table
restores (`+0x4E90`, `+0x4EA0`, `+0x4E70`, `+0x4E80`) plus the unchanged
id write-back, `0x8061BA5C` the `0x80429CC0` restore, `0x8061BA60..0x8061BA80`
the palette loop, `0x8061BA94..0x8061BAC8` the 10x42 write-back (this one uses
`lbz`, so the Rust zero-extension is right), `0x8061BACC..0x8061BAE0` the
special `(2,3,1)` write-back with `rlwinm r7,r29,0,24,31`, and
`0x8061BAE4..0x8061BAE8` the `0x800FBD30(1)` call.

## CORRECT

HUD:

1. `0x80015200` `fn_80015200` src/hud/small_score.rs - `0x80015200
   lwz r3,0x1e4(r3)` then `0x80015204 b 0x800B4730`: a tail call that leaves the
   incoming `r4` (digit) untouched; `call2(FN, [this+0x1E4], digit)` matches.
2. `0x800B15D0` `fn_800b15d0` src/hud/dfukidashi_info.rs - `0x800B15D8`
   null guard, `0x800B15EC..0x800B15F0` `r4 <= 0` skip, `0x800B15F4` the
   `0x802B9280` call with `r3` still `this`, `0x800B15F8` return `this`.
3. `0x800B1760` `fn_800b1760` src/hud/dfukidashi_info.rs - guard
   `0x800B1780..0x800B1790`; constants `0x803152E8`/`0x803151F4`/`0x80315230`/
   `0x802F09A0`/`0x803152B8`/`r13-0x7BE0` at `0x800B1798..0x800B180C`;
   pane bit set/clear `0x800B1820..0x800B182C` and `0x800B1898..0x800B18AC`;
   the three float self/zero stores `0x800B1854..0x800B186C`; the final
   `+0x1D8..+0x23A` block `0x800B18B0..0x800B18EC`.
4. `0x800B1BD0` `fn_800b1bd0` src/hud/dfukidashi_info.rs - three guarded
   colour-table initialisers `0x800B1BE4..0x800B1CCC` (bytes match the Rust
   words at `0x80358918`/`+0x10`/`+0x20`), row lookup
   `0x800B1CD0..0x800B1CFC`, the four-pane loop `0x800B1D1C..0x800B1DA8`
   (`bc 4,1` = `<= 3`, so four iterations), and the `+0x20C` getter plus
   four `sth` stores `0x800B1E20..0x800B1E8C` (the `lha`/`sth` pair is a no-op
   for byte-range values).
5. `0x8060E4B0` `fn_8060e4b0` src/hud/course_time_up.rs - constructor:
   `0x8060E4CC..0x8060E4EC` base ctor/vtable/`0x800C8950`/`0x802D7AA0`;
   `0x8060E520..0x8060E55C` the zero fields and five vtable words at
   `+0x320..+0x348`; `0x8060E564` the `0x8015FC90` call with
   `r3=+0x34C, r4=+0x338, r5=+0x33C, r6=0x80823850`; `0x8060E56C..0x8060E574`
   `+0x378=0` and the final `+0x334`.
6. `0x80610F40` `fn_80610f40` src/hud/demo_message.rs - `0x80610F58..0x80610F8C`
   base ctor and vtable words `+0x60/+0x74/+0x78/+0x7C/+0x80`; `0x80610F90..0x80610FB0`
   `+0x84=this`, `+0x88=0`; `0x80610FB8` the `0x8015FC90` call
   (`+0x8C`, `+0x78`, `+0x7C`, `0x80823B28`); `0x80610FBC..0x80610FD0`
   `+0x74`, `0x800C8950(+0xB0)`, `+0x258=0`.
7. `0x80611070` `fn_80611070` src/hud/demo_message.rs - `0x80611090` null gate,
   `0x80611094..0x806110A0` `addic. r3,r3,0x18` guard then
   `0x8015F9F0(element+0x18,0)`, `0x806110A4..0x806110B0` `free > 0` delete.
8. `0x806110D0` `fn_806110d0` src/hud/demo_message.rs - same shape; the extra
   `0x806110F4` `bc 12,2` re-tests the same `r3` null flag, so the Rust
   single guard is exact (`0x806110F8..0x80611114`).
9. `0x80611790` `fn_80611790` src/hud/demo_message.rs - `0x806117B0..0x806117BC`
   vtable `+0xC` call on `child`; `0x806117C0..0x806117D0` store `child` at
   `this+0xC` and return `this+4` when the predicate is zero, else `0`.
10. `0x8061AEC0` `fn_8061aec0` src/hud/game_over.rs - constructor:
    `0x8061AEDC..0x8061AF00` base ctor and vtable; `0x8061AF30..0x8061AF70`
    `+0x208=0x80329958`, six zero fields and five vtable words
    (`0x807D7B58/1018/7B88/7BA0`, `this`, `0`); `0x8061AF74` the `0x8015FC90`
    call (`+0x348`, `+0x334`, `+0x338`, `0x80824B40`); `0x8061AF7C..0x8061AF84`
    `+0x374=0` and final `+0x330=0x807D7B28`.
11. `0x807A9150` `fn_807a9150` src/hud/otasuke_info.rs - `0x807A9158..0x807A9174`
    the `+0x208` vtable `+0x18` call with `0x808335A0`; `0x807A9178..0x807A9188`
    `0x80315B90` colour word and its second word; `0x807A91A8 lbz 0xc(r1)` reads
    the stored word's **top** byte (big-endian), i.e. `>> 24`; stores
    `0x80373D60..0x80373D6C` at `0x807A91D0..0x807A91E8`; `0x807A91EC` the
    `0x80102260(6,0,2,1)` call.

Framework:

12. `0x800B3A30` `fn_800b3a30` src/framework/game_com.rs - `0x800B3A40..0x800B3A44`
    `0x8006A830(old)`; ready-flag AND `0x800B3A48..0x800B3A74`; bit 2
    `0x800B3A78..0x800B3A84`; bit 4 from `0x800D14E0` `0x800B3A88..0x800B3AA0`
    and from `+0xB8` `0x800B3AA4..0x800B3ABC`; bit 8 `0x800B3AC0..0x800B3AD0`;
    the `0x800B3AD4..0x800B3B08` three-way store (including the
    `0x8006A9A0` gate).
13. `0x800B3B60` `fn_800b3b60` src/framework/game_com.rs - `0x800B3B68..0x800B3B7C`
    `alternate` test and the two pointer moves; `0x800B3B80..0x800B3B98`
    (`alternate != 0`) `0x800CDDB0(first, buf, 0x10, second, 0)` and
    `0x800B3B9C..0x800B3BB0` (`alternate == 0`) `0x800CDC70`; `0x800B3BB4..0x800B3BC4`
    `0x800C9DF0(target, buf, 0)`.
14. `0x800B3E50` `fn_800b3e50` src/framework/game_com.rs - `0x800B3E6C..0x800B3E90`
    `0x80168400(owner)` and the two `0x80164C50(r13-0x7BC8/-0x7BC0, owner, token)`
    registrations; `0x800B3EA4..0x800B3ED8` the `+4` object and vtable `+8` test;
    `0x800B3EDC..0x800B3F1C` iterator/submit with kind `3`;
    `0x800B3F24..0x800B3F30` unsigned bound test.
15. `0x800B3F50` `fn_800b3f50` src/framework/game_com.rs - identical body,
    descriptors `r13-0x7BB8`/`r13-0x7BB0` at `0x800B3F7C..0x800B3F90`, kind `1`
    at `0x800B4018`.
16. `0x800B4050` `fn_800b4050` src/framework/game_com.rs - four descriptors
    `r13-0x7BA8/-0x7BA0/-0x7B98/-0x7B90` at `0x800B407C..0x800B40B0`, kind `5`
    at `0x800B4138`.
17. `0x800B4170` `fn_800b4170` src/framework/game_com.rs - six descriptors
    `r13-0x7B88..-0x7B60` at `0x800B419C..0x800B41F0`, kind `4` at
    `0x800B4278`.
18. `0x800B42B0` `fn_800b42b0` src/framework/game_com.rs - four descriptors
    `r13-0x7B58..-0x7B40` at `0x800B42DC..0x800B4310`, kind `2` at
    `0x800B4398`.
19. `0x80107AD0` `fn_80107ad0` src/framework/lang_loc_string.rs - the 45
    `addi r, r13, -N` constants `0x80107AE4..0x80107B50` and the 45 word stores
    `0x80107B54..0x80107C4C`; the sequence is `0x65D0..0x64F8` step 8 then
    `0x64F0..0x64B0` step 4, exactly the Rust array.
20. `0x80109C80` `fn_80109c80` src/framework/hbm.rs - `0x80109C98..0x80109C9C`
    the two no-argument calls; `0x80109CA0..0x80109CB0` the `+0x1E4` callback
    (called only when non-zero); `0x80109CB4..0x80109CC8` four
    `0x801EE170(index)` calls; `0x80109CCC..0x80109CF4` the
    `0x8010A010`/`0x80109260`/`0x8016F660`/`0x8016F640(0)`/`0x801BE2F0(1)`
    sequence and `+0x1D0 = 2`.

## Notes

- Already-settled body `0x800B6250` (lane L, fixed at `0x800B6274`) appears in
  the raw remaining list only because the lane-L heading uses the fixed
  address; it was not re-audited.
- `0x800B3E50` was already settled by lane AQ (its entry 27). It was decoded
  again only as the template for the kind-1/2/4/5 siblings and is counted as a
  cross-check, not as a new body.
- In `0x800B1BD0` the original stores each colour byte through `sth` and then
  reloads it with `lha` before the pane store (`0x800B1E48..0x800B1E8C`).
  Because the stored halfword is `0x00XX`, sign-extension cannot change the
  written value; the Rust `as u16` is exact.
- No files outside `src/hud/game_over.rs` were edited.

## Remaining (not audited by this lane, 11 bodies)

- hud: `0x80640480`, `0x806410D0`, `0x806411D0`, `0x80641300`
  (staff_credit_score), `0x807A8A90`, `0x807A90E0` (otasuke_info),
  `0x80640EA0` (staff_credit_score).
- framework: `0x80611E00`, `0x80611F30`, `0x80611F90`, `0x80612310`
  (draw_game).

That is 11 of the 31 medium/low bodies still outstanding in these three
folders after lanes L, T, AI, AQ and this lane.
