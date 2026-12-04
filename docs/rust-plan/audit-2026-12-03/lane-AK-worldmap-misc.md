# Lane AK - world_map misc remaining `# Confidence: medium`/`low`

Repo: `<repo>`.
Decoded from `work/rels/elf/d_basesNP.elf` (all `0x8075xxxx`-`0x807Cxxxx`
addresses) and `work/dol/main.elf` where noted. `STOP=0` and the whole extent
read by recursive descent. Bodies already settled by lane AA
(`lane-AA-worldmap-misc.md`) and lane N (commit `64319e7`) were not re-audited;
that includes `spline::fn_80106620`.

Verification: `cargo check --lib` -> **0 errors, 24 warnings** (baseline 24).
Only `src/world_map/puku.rs` and `src/world_map/castle.rs` edited.

## FIXED (2)

### 1. `puku::fn_807a0d80` - effect id read as a word where the original uses `lha`
File `src/world_map/puku.rs`.  Letter `FUN_807a0d80` @ `0x807A0D80`.

- `0x807A0DBC`: `a8c8002c lha r6,0x2c(r8)` with `r8 = 0x8081BE40` loads the
  signed halfword at `0x8081BE6C` (data: `u32 = 0x00190000`, `u16 = 0x0019` =
  **25**) into `r6`, which `0x800F69F0` forwards as its fourth word argument.
  The Rust passed `read_u32(0x8081BE6C)` = `0x00190000` = 1638400.
- Fixed to `read_u16(0x8081BE6C) as i16 as i32 as u32`.
- The sibling `fn_807a02c0` already uses the correct `read_u16(..BE B8)` for its
  own `lha` id (`0x807A0310`, id 60), confirming the idiom.

### 2. `castle::fn_8075f270` - wrong float constant (100.0 instead of 1.0)
File `src/world_map/castle.rs`.  Letter `FUN_8075f270` @ `0x8075F270`.

- `0x8075F424`-`0x8075F430`: `lfs r1,0x1E0(r30)` then
  `lfs r0,0x24(r31)` then `fsubs f1,f1,f0`, with
  `r31 = 0x807D0000 - 4888 = 0x807CECE8` (`0x8075F290`/`0x8075F294`).
  `r31+0x24 = 0x807CED0C`, whose data word is `0x3F800000` = **1.0**
  (`0x807CED10` is the separate `0x42C80000` = 100.0 used at
  `0x8075F4D0` / `+0x28(r31)`).
  The Rust subtracted `rel(0x807C_ED10)` (100.0) in the `mode == 0 || mode == 8`
  arm, so the animation rate was 99 low.
- Fixed the `mode == 0/8` arm to `rel(0x807C_ED0C)`; the `state == 0x1C` arm
  (`0x8075F4D0`, Rust line ~509) correctly keeps `0x807C_ED10`.

## CORRECT (29)

| file | body | address | proof |
|---|---|---|---|
| bubble.rs | `fn_8075cef0` | `0x8075CEF0` | `0x8075CF08` loader, `0x8075CF0C-24` position copies, `0x8075CF40` `0x807CEC48`, `0x8075CF54` 0x40 alloc, `0x8075CF70` `0x807CEC4C`, `0x8075CF84-98` vtable `0x80814A34` + `0x808147C4` (r5+0x2C), `0x8075CFA0-08` interface and `0x8075D5C0`, `0x8075CFB4-D0` 3x `0x8016A2A0` stride 0x40 |
| bubble.rs | `fn_8075dd60` | `0x8075DD60` | `0x8075DD74-AC` spawn-finished guard, `cntlzw/rlwinm` latch; arm A at `0x8075DDC4` (`below > rise` via `bc 4,1` at `0x8075DE00`, `above <= rise` via `cror 2,0,2` + `bc 4,2` at `0x8075DE10`, id 0x5F at `0x8075DE3C`); arm B at `0x8075DE4C` (mirror tests, id 0x5E at `0x8075DE98`); Rust arm mapping and ids match; clamp `0x8000` at `0x8075DDE0`, timer `0x808147BE` at `0x8075DECC` |
| bubble.rs | `fn_8075e430` | `0x8075E430` | `0x8075E444-64` stride 0x7C position copy, `0x8075E48C-4C4` unsigned `2^52` ladder for `0x800B2EE0(8)`, `0x8075E4CC-EC` `lha 0x808147C0` + signed ladder stored at slot+0x0C, `0x8075E4F0-510` signed `%10` |
| hanachan.rs | `fn_80765c10` | `0x80765C10` | `0x80765C28-60` `0x8042CF6C` at `0x8081593C`, `0x80765C64-78` three `0x807CEF24/28/2C` at `0x80815948/4C/50`, `0x80765C7C` `0x80600160(0,0x80765D40,0x808326E0)` (r6 `0x80815930` is only the store base), `0x80765C80-94` guard + `0x808326EC`, `0x80765CC8-5D1C` all twelve later stores match |
| hanachan.rs | `fn_807649b0` | `0x807649B0` | `0x807649F8-4A08` archive+names, `0x80764A38-86` 4-iteration model/clip bind (`0x1A4`, `0x1A8+0x40`, `0x2A8+0x38`, `0x808159C8`), `0x80764A94-C8` byte/rate/vcall, `0x80764B04-BC` second model and clip, `0x80764BC4-D0` cleanups |
| puku.rs | `fn_807a02c0` | `0x807A02C0` | `0x807A02D4-DC` node sample, `0x807A02F0-318` effect args (`0x7C/0x4/0x80/0x78/0x74(r8)` = 1.0/1.5 x2/id 60/10.0), `0x807A0328-4C` moved test, `0x807A035C-394` moved record, `0x807A0398-3C8` facing pair, `0x807A03D4-440` aim record, `0x807A0448-54` `+0x6B0/+0x77C` |
| teresa.rs | `fn_80783400` | `0x80783400` | `0x80783420-2C` colour, `0x80783430-3C` `0x80162D50(0x281,0)`, `0x80783440-44` low nibble dispatch, `0x8078345C-6C` arm 0, `0x80783470-CC` arm 1 (`0x808187AC/B0/B4`, `lha 0x808187CE`, `0x800F6410(this,0x80377DEC)`), `0x807834D0-500` arm 2 (`0x807CF878`, `+0x124` byte=0, `+0x428`=0) |
| toride.rs | `fn_80784a30` | `0x80784A30` | `0x80784A48-78` reset/copy/`0x80784E50`/`0x80784F00`, `0x80784A80-90` `0x800FB2D0`, `0x80784AF4-B38` `B2D0==0` arm (D8A0==0, `0x807856E0`!=0, `0x80162D50(0x284,0)`==0, variant 2), `0x80784A94-B38` else arm (variant from `0x800FD820`, r3 leftover to `0x807856E0` is unused) |
| treasure_ship.rs | `fn_80785e50` | `0x80785E50` | `0x80785E5C-74`: flag guard, `lwzu r12,0x1A0(r3)` makes the receiver `this+0x1A0`, slot `+0x14`; return 1 |
| bros.rs | `fn_8078c260` | `0x8078C260` | `0x8078C278-2C8` base/vtables/`0x184`/`0x6E8`/`0x704`, `0x8078C2AC-F8` `0x803295D8`/`0x80329548`, `0x74C`, `0x8016A5E0`, `0x802DC9A0(0x770,0x806F0060,0x8064B270,0x38,1)` |
| director.rs | `fn_8078f1f0` | `0x8078F1F0` | `0x8078F204-18` timer, `0x8078F21C-24` byte guard, `0x8078F228-6C` board `+0x380` selects 0x18/0x17 and writes player `+0x547`/`+0x55C`, `0x8078F270-80` `0x8078E680` and latch, `0x8078F284-B0` `0x8078E690(this)` + slot `+0x68` |
| koopa_castle.rs | `fn_80791c60` | `0x80791C60` | `0x80791C74-84` latch, `0x80791C8C-98` `0x800FC4F0(r1+8,this+0x1AC,"Koopa0")`, `0x80791C9C-CC8` three-word copy at `r1+0x14` and `0x800F2A00(0x29D,this,[this+4],r1+0x14,0)` |
| jugem.rs | `fn_80790470` | `0x80790470` | `0x8079048C-4B4` base/vtables/`0x184`/`0x6E8`, `0x807904D4` `0x802DC9A0(0x704,..,0x38,1)`, `0x807904D8-E4` both pane holders, `0x807904FC` `0x802DC9A0(0x7BC,..)`, `0x80790500-0C` `0x807CFE38` |
| surrender.rs | `fn_807a18a0` | `0x807A18A0` | `0x807A18BC-E8` first triple (`D840`!=0, `D820`==2, `D860`==0), `0x807A18EC-0C` second pair (`D8E0`!=0, `D960`==0) |
| togezo.rs | `fn_80784410` | `0x80784410` | `0x8078442C-5C` position + `lha` angles staged at `r1+0x8/0xC/0x10`, `0x80784460` `0x801C0BD0`, `0x80784464-8C` `0x8016EF50`, `0x80784490-B0` three model writers |
| togezo.rs | `fn_807844d0` | `0x807844D0` | `0x807844D8-0C` zero triple, `0x807844F0-0C` camera copy from `[0x8042A1A0]+0xAC..0xB4`, `fsubs` with `0x807CF8D8` at `0x80784504`, `+0x224` at `0x80784520` |
| cloud.rs | `fn_80760070` | `0x80760070` | `0x80760084-A8` open block, `0x807600B0-C4` `0x800DF180(archive+4,0x80814EE0,0x80814ED0)`, `0x807600C8-F4` model bind, `0x807600FC-130` clip via `[0x80814EC8]`, `0x80760134-50` byte `0x807CED98` and two `0x807CED9C`, `0x80760154-78` vcall/cleanup |
| dance_pakkun.rs | `fn_80762000` | `0x80762000` | `lwzu r12,0x1AC(r3); lwz r12,0x1C(r12); bcctr` (receiver `this+0x1AC`) |
| ibara.rs | `fn_8078f880` | `0x8078F880` | `0x8078F8A8-D8` open + `0x800DF180(...,0x8081A950/0x8081A960)`, `0x8078F8E0-8C` model and `0x8016A3A0(..,0x224,..)`, `0x8078F910-44` table `0x8081A938` + clip, `0x8078F948-80` bind, `0x8078F984-BB8` second clip/texture blocks, `0x8078FA18-58` rate/zero arms (`0x218==0` selects rate), tail `0x8078FA98-AA4` `0x800F2A10` + `0x800690E0` |
| peach_castle.rs | `fn_80777350` | `0x80777350` | `0x80777384-9C` -1/guard, `0x807773A0-3C4` dispatch (`0x11/0x13` -> `0x31` with `0x807CF4E0/F4E4`; `0x4E/0x14` -> `0x32` with `0x807CF4E0/F4E8`), `0x80777448-88` poll of `0x80169020(this+0x220/0x258)`, `0x807774A4` default latch |
| yogan_pillar.rs | `fn_807866a0` | `0x807866A0` | `0x807866A8-BC` `object != 0 && size > 0`, `0x807866C4` `0x802B9280(object)`, return `object` |
| antlion_mng.rs | `fn_8075bd20` | `0x8075BD20` | `0x8075BD38-60` ids `0x807CEBF0/F4`, scene/name globals, `0x8075BD78-94` `fn_8075bb60(this,&r1+8,2,id,flag)` + skip, `0x8075BDA8-B8` flag clear and `0x8006C500(0x28E,0)`, `0x8075BDB0-D4` id sign test and `0x800F56B0(scene+[scene+0x338C]*0x16518+0x3394,id)`, `0x8075BDD8-F4` `0x800BBBD0`, `0x8075BDF8-14` `0x800EF570`, `0x8075BE18-50` `0x80100200` + cue 0x58 |
| course_select_manager.rs | `fn_807c22c0` | `0x807C22C0` | `0x807C22D4-344` state flags `0x541/0x542/0x544/0x53E/0x53F/0x547/0x548/0x54D` with records `0x808344C0/46C0/4B80/4580/49C0/4C40/4600/4D00`, `0x807C2374-E4` `0x53E` arm (`0x271/0x268/0x273`, `0x80195380(..,0x7C,1)`, `0x8019CA00(..,2)`, `0x807C3AF0/3A70`), `0x807C2494-E4` 4-slot resync `[0x80354E60+i*4]` / `[0x80354E70+slot*4]` |
| dokan_route.rs | `fn_80762ce0` | `0x80762CE0` | `0x80762D0C` zero `0x807CEE5C`, `0x80762D18-54` record stride 0x18 and three position sums, `0x80762D58` `lha +0x1A`, `0x80762DA4-E58` facing cases 0-3 (rate 2.0/1.0 and the `0x80377DD4/DC` pairs), `0x80762E58-78` facing + rate store |
| ghost.rs | `fn_80764270` | `0x80764270` | `0x8076428C-C C` `0x807CEEAC/B0/B4` to `0x80815690/94/98`, `0x807642A0-C8` `[0x8042CF6C]` at `0x80815684`, `0x807642D0` `0x80600160(0,0x80764300,0x808326C0)`, `0x807642D4-E0` `0x808326CC` |
| note.rs | `fn_807760b0` | `0x807760B0` | `0x807760C4-D8` base, `0x808173C8` at `+0x60` and second arg of `0x80069020(this+0x184)`, `0x807760E0` `0x8016A2F0(this+0x1A0)`, return `this` |
| start.rs | `fn_8077ac30` | `0x8077AC30` | `0x8077AC44-60` -1/manager, `0x8077AC64-84` command dispatch, `0x8077AC88-D24` cmd 0x60 virtual `+0x29C` + manager `0x604/5F4/5F0/624/608/71C`/`0x1FC=0x1E`, `0x8077AD28-7C` cmd 0x61, `0x8077AD80-BC` cmd 0x3C, `0x8077ADC0-AE0C` cmd 0x62, `0x8077AE24-B000` poll phases (timer and `0x800F1710` flag 1/0), default `0x8077B004` latch |
| tower.rs | `fn_80785bb0` | `0x80785BB0` | `0x80785BCC-E0` `0x807CF924/28/2C` to `0x80818CA8/AC/B0`, `0x80785BE8` `[0x8042CF6C]` at `0x80818C9C`, `0x80785C10` `0x80600160(0,0x80785C40,0x80832C50)`, `0x80785C1C-20` `0x80832C5C` |
| sink_ship.rs | `fn_80779820` | `0x80779820` | `0x8077983C-78` `0x807CF59C/A0/A4` to `0x80817DA8/AC/B0`, `0x80779858` `[0x8042CF6C]` at `0x80817D9C`, `0x80779880` `0x80600160(0,0x807798B0,0x80832B90)`, `0x8077988C-90` `0x80832B9C` |

## UNSURE / not fully traced

- `kinopio::fn_8076c900` @ `0x8076C900`: states 0-2 and 4-6 partially traced
  (state 0 `0x8076C990-D00`, state 1 `0x8076CA64-B38`, state 2 `0x8076CAFC-B34`,
  state 4 `0x8076CB38-B60`, state 5 `0x8076CB64-CC14`, state 6 `0x8076CC18-CC7C`
  all match the Rust); states 3, 7-0x13 were not register-traced, so no verdict.
- `spline::fn_801068b0` @ `0x801068B0` (`main.elf`): not decoded in this lane.
- `effect_manager::wm_effect_spawn_named`: a host-side reconstruction of a
  call pattern, not a single shipped body; the call sites were not decoded, so
  the confidence note remains.
- `bubble::fn_8075d5c0` (1080-byte GQR-damaged body) was not fully traced.

## Not edited outside the assigned set
No changes to `CONTEXT.md`, docs, `generated.rs`, `layouts/`, `ledger/`, or any
other lane's files. The two earlier `git status` modifications in other folders
are other lanes' work in progress, untouched.
