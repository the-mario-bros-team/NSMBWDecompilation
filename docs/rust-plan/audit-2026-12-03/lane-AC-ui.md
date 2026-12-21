# Lane AC - `src/ui/menu.rs` / `src/ui/hud.rs` (main.dol)

Scope: remaining `# Confidence: medium`/`low` bodies in the two files plus the
`high` `fn_8003a5d0` mask that lane S flagged. Bodies already settled by lanes F
and S were not redone. Listing: `work/dol/main.elf`.

Verification: `cargo check --lib` -> 0 errors, 24 warnings (baseline unchanged).

Counts: 7 bodies FIXED (8 differences), 13 bodies decoded CORRECT.

## FIXED

### 0x8002E020 `fn_8002e020` (hud.rs) - two differences
Verdict: FIXED.
- The burst rewrite `0x800A7C00` is called with `r4 = 0`: 0x8002E0AC
  `li r4,0` then 0x8002E0B0 `bl 0x800A7C00`. Rust used `call1`, leaving `r4`
  stale. Now `call2(FN_800A7C00_A, p32(manager), 0)`.
- The `0x800E23C0` manager operand is `SDA_BASE - 0x5630` (`0x8042A050`):
  0x8002E0D0 `lwz r3,0xffffa9d0(r13)` then 0x8002E0E0 `bl 0x800E23C0`. Rust
  passed the `-0x5770` manager (`0x80429F10`). Now `G_SDA_5630_F`.
(The `-0x5770` global remains correct for the 0x800A7C60/0x8009F6F0 pair at
0x8002E098/0x8002E0B4; `-0x5480` at 0x8002E0F0 matches the side byte.)

### 0x8003A5D0 `fn_8003a5d0` (hud.rs) - two differences
Verdict: FIXED (the mask lane S flagged, plus an adjacent call operand).
- Cell mask: 0x8003A714 `extsb r0,r0`, 0x8003A718 `rlwinm r0,r0,1,0,30`
  (`MB=0,ME=30`, mask `0xFFFFFFFE`, sign bit preserved), 0x8003A71C
  `add r5,r30,r0`, 0x8003A720 `sth r6,0x504(r5)`. Rust masked with
  `0x7FFF_FFFE`, dropping the sign bit for negative digits. Now `0xFFFF_FFFE`.
- Second `0x80070BA0` operand: 0x8003A664 `lfs f2,-0x7AC8(r2)` (bytes at
  `0x8042B5B8` are `41 80 00 00` = `16.0`), 0x8003A66C `lfs f0,0xB0(r30)`,
  0x8003A674 `fadds f2,f2,f0`. Rust used `y + y`. Now `16.0 + y`.

### 0x80171E10 `fn_80171e10` (menu.rs)
Verdict: FIXED. The `found` flag is set whenever the `+0x48` test accepts,
regardless of the second `+0x4C` test:
0x80171E9C `cmpi cr0,3,r3,0`, 0x80171EA0 `bc 12,2` skips only when
`accepted == 0`; on the accepted path 0x80171EB8 `cmpi`, 0x80171EBC
`bc 12,2,0x80171EC4`, and 0x80171EC4 `li r30,1` runs whether or not the
`+0x4C` call answered zero (0x80171EC0 `lwz r29,4(r31)` only sets `selected`).
Return is 0x80171F94 `mr r3,r30`. Rust returned 0 only when both tests passed;
now `found = 1` is set inside the `accepted != 0` arm and only `selected`
depends on `+0x4C`.

### 0x8017A120 `fn_8017a120` (menu.rs)
Verdict: FIXED. `0x8017CF10` is called with `r3 = menu`, `r4 = button_table`:
0x8017A138 `mr r26,r3` (menu), then 0x8017A144 `bl 0x8017CF10` with the incoming
`r4` untouched. The callee reads the count from `r3+0xC` and the name from
`r4+0xB4` (0x8017CF28 `lwz r30,0xC(r3)`, 0x8017CF2C `addi r28,r4,0xB4`).
Rust passed them swapped; now `menu_button_index(menu, button_table)`.

### 0x8017AF70 `fn_8017af70` (menu.rs)
Verdict: FIXED. The same call keeps the incoming `r4`:
0x8017AF84 `mr r30,r3`, 0x8017AF8C `bl 0x8017CF10`. Its only caller passes a
distinct second object: 0x8017D160 `mr r4,r3` (virtual `+0x64` result), then
0x8017D18C/0x8017D190 `mr r3,r5` + `bl 0x8017AF70`. Rust had a one-argument
signature and passed `menu` twice. Added `button_table` and forward it.

### 0x8017BA40 `fn_8017ba40` (menu.rs)
Verdict: FIXED. Identical argument flow: 0x8017BA70 `mr r29,r3`,
0x8017BA7C `bl 0x8017CF10` with the incoming `r4` untouched; its only caller
0x8017D1A4/0x8017D1A8 sets `r3 = menu` and leaves the `+0x64` object in `r4`
(0x8017D160). Added `button_table` and forward it.

### 0x80178C50 `fn_80178c50` (menu.rs)
Verdict: FIXED (frame arithmetic). The frame count is single precision:
0x80178D68 `lfs r0,0x30(frame_owner)`, 0x80178D6C `fdivs f0,f31,f0`
(`f31 = 0x802F5DE4`), 0x80178D70 `fadds f0,f27,f0` (`f27 = 0x802F5DCC`),
0x80178D74 `fctiwz`. Rust divided in `f64`, rounded to `f32`, then added in
`f64`. Now both ops are `f32` before the `as i32` truncation.

## CORRECT (decoded, no change)

### hud.rs
- 0x8002CBD0 `fn_8002cbd0`: buffer reset 0x8002CBE4, flag OR 0x8002CBFC,
  `-2500`/`1.0`/`0.0` stores 0x8002CC18..0x8002CC2C, byte `+0x36D=2`
  0x8002CC30, position copies 0x8002CC38..0x8002CC44, collision 0x8002CC48,
  nine `sth` 0x8002CC50..0x8002CC78, model attach 0x8002CC7C, virtuals
  0x8002CC80..0x8002CCDC.
- 0x8002FE60 `fn_8002fe60`: latch 0x8002FE80..0x8002FE98, point build
  0x8002FE9C..0x8002FEC0, `0x800954D0` 0x8002FEC0, contact `+4`/`+0x134`
  0x8002FEC4..0x8002FEF0, `0x8009F710` 0x8002FEFC, class byte 0x8002FF18,
  `> 3` skip 0x8002FF20..0x8002FF24, effect 0x8002FF28..0x8002FF3C,
  `+0x140` tail 0x8002FF40..0x8002FF54.
- 0x80034D30 `fn_80034d30`: raw words `81 83 00 60 / 81 8c 01 18 / 7d 89 03 a6 /
  4e 80 04 20` = `lwz r12,0x60(r3); lwz r12,0x118(r12); mtctr; bcctr`.
- 0x80025AA0 `fn_80025aa0`: raw words `80 63 00 7c / 81 83 00 00 / 81 8c 00 2c /
  7d 89 03 a6 / 4e 80 04 20`.
- `a262_call_2f_4u` helper: emit site 0x80034480..0x80034498 sets
  `r3=other`, `r4=1`, `r5=1`, `r6=2`, `f1=weight`, `f2=+0x10C`, i.e. two
  floats plus four integers; the helper's `(f32,f32,u32,u32,u32,u32)` matches.
- 0x80029C20 `fn_80029c20`: three model slots 0x80029C3C..0x80029C74,
  `+0x6B0=1` 0x80029C80, six-way state chain 0x80029C84..0x80029CB0, state 1
  0x80029CB8..0x80029D14, state 2 0x80029D18..0x80029DAC, state 3
  0x80029DB0..0x80029E3C, state 4 0x80029E40..0x80029EC0, state 5
  0x80029EC4..0x80029F5C, state 6 0x80029F60..0x80029FB0. The `lhax` table
  index `(class<<1)&0x1FE` (0x80029CD0) is equivalent to `class*2` for the
  byte-valued class.
- 0x800129A0 `fn_800129a0`: preamble copies 0x800129CC..0x80012A00,
  `0x802DC780` 0x80012A04, guarded SDA pair 0x80012A08..0x80012A34. For the
  first descriptor the nine sources load in order 0..8 (0x80012A44..0x80012A6C)
  and are stored in the `6,7,8,3,4,5,0,1,2` permutation
  0x80012AD4..0x80012AF8, matching the Rust loop; constructor 0x80012A94,
  vtable 0x80012AD4, link/event call 0x80012AFC. The same template repeats at
  0x80012B00 for entry 1.

### menu.rs
- 0x8017F7A0 `fn_8017f7a0`: marker walks 0x8017F7D4..0x8017F808 and
  0x8017F82C..0x8017F88C, recursive `+0x10` list 0x8017F8F0..0x8017F910,
  outer `<->` sentinel loop 0x8017F918..0x8017F924.
- 0x80171BC0 `fn_80171bc0`: `lhz +0x10` bound 0x80171C04, lookup
  0x80171BE0..0x80171BE8, `entry+4`, slot `+0xC` 0x80171BF0..0x80171BFC.
- 0x80172080 `fn_80172080`: identical loop, slot `+0x18` at 0x801720B4.
- 0x801723C0 `fn_801723c0`: heap/non-heap allocations 0x8017240C..0x80172434
  and 0x8017248C..0x801724D8, init stores 0x80172444..0x80172470, pair stores
  0x8017247C..0x80172488, list append 0x801724F8, serial bump
  0x801724FC..0x8017250C, `+0x60`/type `0x80378018`/`0x80378028`/`+0x20`/`+0x5C`
  sequence 0x80172514..0x80172630.
- 0x80175510 `fn_80175510`: byte clears 0x80175538..0x8017554C, parse/split
  0x80175550/0x80175558, node build 0x8017555C..0x80175574, message bind
  0x80175578..0x80175588, four-group loop 0x8017558C..0x80175610, root group
  0x80175614..0x80175668, child list walk 0x8017566C..0x801756B4, first pane
  loop 0x801756B8..0x80175808.
- 0x801795B0 `fn_801795b0`: state guard 0x801795F0..0x80179600, widget/record
  0x80179604..0x80179610, single-precision slide 0x80179614..0x80179658,
  `+0x30` call 0x8017965C..0x80179684, status tests 0x80179688..0x80179814,
  increment/decrement arms 0x8017981C..0x80179AEC.

## NOTE
`fn_8017af70`/`fn_8017ba40` gained a `button_table` parameter. No Rust caller
exists (only the untranslated 0x8017D110 passes the second object), so no call
site needed updating.
