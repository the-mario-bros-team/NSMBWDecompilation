# Lane D - world_map misc (`# Confidence: medium`) - HALTED

Status: **stopped by the coordinator before any body was settled.**
No files were edited. No body is claimed FIXED, CORRECT or UNSURE-verified.

## What was done

1. Read `work/audit/BRIEF.md`, `CONTEXT.md` (bug classes), `AGENTS.md`.
2. Enumerated every `/// medium` body in the 40 assigned files:
   **121 bodies** (list below with one-based lines).
3. Built a risk triage by pattern (f64 arithmetic, `read_u16`, int-as-f32,
   pointer globals `0x8042*`/`0x8037*`, virtual calls, `call0`, and doc hedges
   such as "inferred"/"partial"/"approximated").
4. Decoded one listing as a smoke test: `fn_8075cd20` (`0x8075CD20`) in
   `work/rels/elf/d_basesNP.elf` - the tool and address mapping work
   (`0x80600000`-range synthetic addresses resolve directly). This body is
   `# Confidence: high` and was **not** changed.
5. OpenCode stopped the lane before instruction-by-instruction comparison, so
   nothing was proven against a listing.

## Verification run

`cargo check --lib`: **0 errors, 24 warnings** (baseline 24). No edits made.

## Top ~22 riskiest medium bodies for the next lane

Ordered by triage score; decode each from `work/rels/elf/d_basesNP.elf`
(all REL addresses here are in the `0x80600000`-`0x808FFFFF` module range).

| # | file | function | line | main risk |
|---|------|----------|------|-----------|
| 1 | puku.rs | fn_807a1170 | 71 | f64 arithmetic, pointer globals, hedge |
| 2 | puku.rs | fn_8079fe20 | 186 | f64 arithmetic, pointer globals, hedge |
| 3 | puku.rs | fn_807a0090 | 562 | f64 arithmetic, pointer globals, virtual call |
| 4 | route_manager.rs | wm_effect_weight | 177 | f64 arithmetic, hedge |
| 5 | spline.rs | fn_80106620 | 290 | f64 arithmetic, hedge |
| 6 | anchor.rs | fn_8075aa50 | 192 | `read_u16` vs `lha`/`lhz`, pointer global |
| 7 | surrender.rs | fn_807a1610 | 140 | pointer global, virtual call, hedge |
| 8 | bubble.rs | fn_8075d300 | 305 | `read_u16`, pointer global, hedge |
| 9 | bubble.rs | fn_8075da30 | 497 | pointer globals, hedge |
| 10 | bubble.rs | fn_8075dc40 | 551 | pointer globals, hedge |
| 11 | bubble.rs | fn_8075e010 | 821 | pointer globals, hedge |
| 12 | manta.rs | fn_807714f0 | 90 | pointer globals, hedge |
| 13 | manta.rs | fn_807712f0 | 179 | pointer globals, hedge |
| 14 | note.rs | fn_80776440 | 106 | pointer globals, hedge |
| 15 | yogan_pillar.rs | fn_80786cf0 | 374 | `read_u16` vs signed halfword |
| 16 | teresa.rs | fn_807839d0 | 415 | `read_u16`, pointer global, virtual call |
| 17 | koopa_castle.rs | fn_80791610 | 215 | `read_u16`, hedge |
| 18 | director.rs | fn_8078e7e0 | 240 | pointer globals, hedge |
| 19 | director.rs | fn_8078e910 | 327 | pointer globals, hedge |
| 20 | peach_castle.rs | fn_80777670 | 567 | pointer globals, hedge |
| 21 | ibara.rs | fn_807901e0 | 179 | pointer globals, hedge |
| 22 | cannon.rs | fn_8075ea40 | 74 | pointer globals, hedge |
| 23 | togezo.rs | fn_80784740 | 302 | f64 arithmetic, pointer global |
| 24 | koopa_jr.rs | fn_8076da30 | 95 | f64 arithmetic, pointer global |
| 25 | dokan_route.rs | fn_807630c0 | 556 | pointer global, virtual call |

Other high-value groups: `se_manager.rs` `wm_effect_record_play_position`
(995) / `wm_effect_record_submit` (1070) / `wm_effect_record_dispatch` (778)
(f64 + record dispatch); `course_select_manager.rs` `fn_807c19d0` (45) and
`fn_807c22c0` (111); `board.rs` `fn_8075c6f0` (240); `item.rs`
`fn_807675a0` (177); `kinopio.rs` `fn_8076c900` (77); `sand_pillar.rs`
`fn_80777fe0` (111); `switch.rs` `fn_807828c0` (78); `bgm_sync.rs`
`fn_80102db0` (33, main.dol `work/dol/main.elf`).

## Full medium-body inventory (121)

bubble.rs: fn_8075cef0:184, fn_8075d300:305, fn_8075da30:497,
fn_8075dc40:551, fn_8075dd60:633, fn_8075e010:821, fn_8075e430:936,
fn_8075d5c0:1036
hanachan.rs: fn_80765c10:116, fn_807657f0:263, fn_80765860:297,
fn_807649b0:459, fn_80765980:1021, fn_80765a90:1107
puku.rs: fn_807a1170:71, fn_8079fe20:186, fn_807a0bd0:362, fn_807a0d80:474,
fn_807a0090:562, fn_807a02c0:671
teresa.rs: fn_80782b20:37, fn_80783400:286, fn_807836f0:360,
fn_807839d0:415, fn_80783ce0:570, fn_80783300:1059
toride.rs: fn_80784a30:89, fn_80784c70:151, fn_80784e50:257,
fn_80784f00:310, fn_80785580:440, fn_80785640:510
treasure_ship.rs: fn_80785e50:65, fn_80785f50:153, fn_80786000:209,
fn_80786170:286, fn_80786290:316, fn_80786380:423
bros.rs: fn_8078c260:42, fn_8078d1b0:89, fn_8078c6d0:124, fn_8078c790:155,
fn_8078c990:233
director.rs: fn_8078e6d0:159, fn_8078e7e0:240, fn_8078e910:327,
fn_8078ecc0:395, fn_8078f1f0:487
koopa_castle.rs: fn_807911f0:38, fn_807914d0:126, fn_80791610:215,
fn_807916c0:279, fn_80791c60:393
jugem.rs: fn_80790470:41, fn_807907b0:91, fn_80790840:133, fn_80790cb0:278
spline.rs: fn_80106c70:48, fn_80106b40:194, fn_80106620:290, fn_801068b0:365
surrender.rs: fn_807a1610:140, fn_807a17f0:258, fn_807a18a0:307,
fn_807a1a90:347
togezo.rs: fn_80784410:143, fn_807844d0:193, fn_80784650:236,
fn_80784740:302
castle.rs: fn_8075ef20:83, fn_8075f080:155, fn_8075f270:416
cloud.rs: fn_80760070:93, fn_80760340:304, fn_807603d0:347
dance_pakkun.rs: fn_80761eb0:178, fn_80762000:270, fn_80762010:411
ibara.rs: fn_807900b0:93, fn_807901e0:179, fn_8078f880:334
peach_castle.rs: fn_807770b0:111, fn_80777350:327, fn_80777670:567
se_manager.rs: wm_effect_record_dispatch:778,
wm_effect_record_play_position:995, wm_effect_record_submit:1070
yogan_pillar.rs: fn_807866a0:112, fn_80786cf0:374, fn_80786ea0:513
anchor.rs: fn_8075aa50:192, fn_8075ab00:256
antlion_mng.rs: fn_8075b6b0:35, fn_8075bd20:223
course_select_manager.rs: fn_807c19d0:45, fn_807c22c0:111
dokan_route.rs: fn_80762ce0:246, fn_807630c0:556
ghost.rs: fn_80764270:117, fn_80763e50:162
manta.rs: fn_807714f0:90, fn_807712f0:179
note.rs: fn_807760b0:35, fn_80776440:106
sink_ship.rs: fn_807796c0:74, fn_80779820:134
start.rs: fn_8077ac30:245, fn_8077a4b0:421
tower.rs: fn_80785bb0:66, fn_80785b00:153
bgm_sync.rs: fn_80102db0:33
board.rs: fn_8075c6f0:240 (two medium docs on one body)
cannon.rs: fn_8075ea40:74
effect_manager.rs: wm_effect_spawn_named:368
item.rs: fn_807675a0:177
kinopio.rs: fn_8076c900:77
koopa_jr.rs: fn_8076da30:95
route_manager.rs: wm_effect_weight:177
sand_pillar.rs: fn_80777fe0:111
switch.rs: fn_807828c0:78

## Note for the next lane

- `spline.rs` (`fn_80106*`), `se_manager.rs` / `effect_manager.rs` /
  `route_manager.rs` / `bgm_sync.rs` (`0x8010*`/`0x80102DB0`) are **main.dol**
  bodies: decode from `work/dol/main.elf`, not `d_basesNP.elf`.
- Bodies named `fn_8075*`..`fn_807c*` are d_basesNP (`work/rels/elf/d_basesNP.elf`).
- Always `STOP=0` (`$env:STOP='0'`) and read the whole extent by recursive
  descent; the tool otherwise stops at the first `blr`.
