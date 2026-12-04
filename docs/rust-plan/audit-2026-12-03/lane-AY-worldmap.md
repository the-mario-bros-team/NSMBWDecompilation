# Lane AY - remaining world_map `# Confidence: medium`/`low`

Repo: `<repo>`.
Scope: the bodies in `src/world_map/` (excluding `player.rs`/`sub_player.rs`, which
lanes A/X/AE exhausted) that no earlier lane report settled. Baseline set after
subtracting every body named in `lane-A`, `lane-X`, `lane-AE`, `lane-AA`,
`lane-AK`, `lane-B`, `lane-C` and `lane-D`: **75 bodies**. This lane fully
decoded and compared **28** of them - more than the 15-25 target - and left 47
untouched.

ELF: `work/rels/elf/d_basesNP.elf` for every body below (all are
`0x806xxxxx`-`0x807xxxxx` module addresses). Whole bodies with `STOP=0`;
extent established by recursive descent. Only listing-proven differences were
edited. `cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED (3 bodies, 5 defects)

### 0x80792570 - `kuribo.rs` `fn_80792570`
Verdict: FIXED. The `0x800F69F0` effect's second float was 10x too large.
- `0x80792650 lfs r1,0x30(r6)` -> f1 = `0x807CFED8` = 1.0;
  `0x80792658 lfs r3,0x4(r6)` -> f3 = `0x807CFEAC` = 3.5;
  `0x80792660 lfs r0,0x34(r6)` -> f0 = `0x807CFEDC` = 1.0 (r6 = `0x807CFEA8`).
- `0x80792668 fmuls f2,f1,f3` = 1.0 * 3.5 = **3.5**;
  `0x8079266C lfs r1,0x28(r6)` = `0x807CFED0` = 10.0; `0x80792670 fmuls f3,f0,f3`
  = 3.5. So `(f1,f2,f3) = (10.0, 3.5, 3.5)`.
- The body passed `(10.0, 35.0, 3.5)` and a comment claimed `fmuls` was
  `10.0*3.5`; `0x80792668` actually multiplies the 1.0 loaded at `0x80792650`
  by 3.5, and 10.0 is loaded only afterwards at `0x8079266C`. Fixed to 3.5 and
  corrected the comment.

### 0x807740D0 - `map.rs` `fn_807740d0`
Verdict: FIXED. Three independent listing-proven defects.

1. **`0x800FCA50` test inverted.** `0x807743E0 bl 0x800FCA50`,
   `0x807743E4 cmpi r3,0`, `0x807743E8 bc 12,2,0x80774488` - `bc 12,2` is
   "branch if EQ", so a **zero** result goes to the `0x800FC9C0` block at
   `0x80774488`, and a non-zero result runs the `+0x395`/`+0x39F` block at
   `0x807743EC`. The body had `if call0_ret(..) == 0 { <non-zero block> } else if
   ..C9C0..`. Changed to `!= 0`.
2. **`W` + `S` fell through to the fallback.** `0x80774348 cmpi r0,0x57` then
   `0x80774350 lbz name[2]`, `0x80774354 cmpi 0x53`, `0x80774358 bc 12,2,
   0x8077457C` jumps straight to the loop tail. The body computed
   `wide_special` but left `handled = false`, so it ran the
   `fn_80774a60` fallback. Initialised `handled` from `wide_special`.
3. **`0x278` spawn flag built wrongly.** `0x807742F4 lbz/extsb name[3]`,
   `0x80774304 addi r4,r7,-48`, `0x8077430C subfic r0,r7,48`,
   `0x80774310 nor`, `0x80774314 srawi 31`, `0x80774318 andc r0,r29,r0`
   with `r29 = 0x0001_0000` (`0x80774140 lis r29,0x1`), `0x8077431C ori 0xFF`.
   The NOR is all-ones only when `name[3] == '0'`, so the OR value is
   `0xFF` for `'0'` and `0x0001_00FF` otherwise. The body produced
   `0xFFFF_FFFF` for digits above `'0'`. Fixed to
   `if digit == 0x30 { 0 } else { 0x1_0000 }`.

### 0x807886E0 - `boss_base.rs` `fn_807886e0`
Verdict: FIXED. Both `+0x88` vtable calls dropped the three position floats.
- Command 0x2A: `0x80788760 lfs f2,0x44(r1)` (pos.x),
  `0x80788768 lfs f1,0x48(r1)` (pos.y), `0x8078876C lfs f0,0x4C(r1)` (pos.z),
  copied to `r1+0x50..0x58`, then `0x8078877C mtspr ctr` / `0x80788780 bcctr`
  with `r3 = this`. The slot therefore receives `(f1=y, f2=x, f3=z, r3=this)`.
  The body called `call_f32_1(.., this)`, which sets only `r3`.
- Command 0x3B: same shape at `0x807888B0`/`0x807888B8`/`0x807888BC` with the
  vcall at `0x807888D0`.
- Replaced both with a `guest_fn!(.., fn(f32,f32,f32,u32) -> f32)` call passing
  `(position[1], position[0], position[2], this)`. The `+= height` on
  `position[1]` (`0x80788784..0x807887A0`, `0x807888D4..0x807888F8`) was
  already right.

## CORRECT (25 decoded, no listing-proven difference)

| file | body | address | proof |
|---|---|---|---|
| koopa_ship.rs | `fn_8076ff80` | `0x8076FF80` | `0x8076FFA4` name word load, `0x80770028..50` signed `xoris`/bias conversion, three `+0xA4/0xA8/0xAC` adds, `0x80770098` latch store |
| pakkun_head.rs | `fn_80794980` | `0x80794980` | state ladder `0x807949B0..DC`; `0x80794A40/48 lha 0x18/0x1A`; `0x80794AA4..B04` t ladder; `0x807D0058` is 0.0 |
| sc_w_map.rs | `fn_807ba750` | `0x807BA750` | `0x807BA784` seven-arg call, `0x807BA7AC/B4 lhz +4/+6`, `0x807BA7B8` bias `0x807D0958` = `0x4330000000000000` (unsigned) |
| killer_bullet.rs | `fn_807696d0` | `0x807696D0` | `0x80769700` zone arg `0x80832740`, `0x8076974C..68` factored point, `0x80769804/08` byte pair, `0x8076980C..60` z/y/x differences |
| course_select_menu.rs | `fn_8060d1f0` | `0x8060D1F0` | `0x8060D1F8/20C/210` element/free guards, `0x8060D214` free, return r31 |
| pakkun.rs | `fn_80793570` | `0x80793570` | `0x80793588` call with r3=this, `0x80793594` zero guard, `0x8079359C/A4` 8AD0 then 8A80 |
| pakkun.rs | `fn_80793630` | `0x80793630` | `0x80793644` call, `0x8079364C/50` stores 1 |
| pakkun_head.rs | `fn_80793e50` | `0x80793E50` | `0x80793E58/6C/70` guards, `0x80793E74` call with r4=count, return r31 |
| kuribo.rs | `fn_80792ee0` | `0x80792EE0` | tail `b 0x80162590`; callee reads only `r3` (`0x80162590 lwz r3,0x10(r3)`) |
| killer_bullet.rs | `fn_80768ff0` | `0x80768FF0` | `0x80768FF0 li 4; stw +0x1B0; b 0x80769F00`; callee sets its own r4..r8 |
| map.rs | `fn_80773a40` | `0x80773A40` | `0x80773A40..4C` zone*10 + `0x3180`, tail `b 0x80773AD0` |
| map.rs | `fn_80773a60` | `0x80773A60` | `0x80773A80` low-bit test, `0x80773A9C/AA8` unpack+submit |
| multi_course_select_contents.rs | `fn_80630560` | `0x80630560` | `0x80630588` style, `0x806305C4..D4` format args, `0x806305F4` six-arg draw |
| multi_course_select_contents.rs | `fn_80630620` | `0x80630620` | `0x8063062C..38` set `+0xBB` bit 0, `0x80630640..48` clear, `0x80630650` tail with `index+1`/`0x2A` |
| multi_course_select_contents.rs | `fn_80630660` | `0x80630660` | `0x80630668` unsigned `-0x17 < 2`, `0x80630694` mode 8 -> `0x2F`, `0x806306A4..B4` `0x807C7BA8` |
| multi_course_select_contents.rs | `fn_80630800` | `0x80630800` | `0x80630800 mulli 40`, `0x80630808` `0x807DD420`, `0x80630814 lwzx` |
| multi_course_select_contents.rs | `fn_806310a0` | `0x806310A0` | `0x806310B8/BC` call `(0x8042A2C8,1)`, `0x806310C8` clear `+0x292` |
| multi_course_select_contents.rs | `fn_80631190` | `0x80631190` | `0x806311AC/B0` call, `0x806311BC/C0` stores 1/0 |
| multi_course_select_contents.rs | `fn_80631300` | `0x80631300` | `0x80631314/18` `+0x28C == 5`, `0x80631320..28` `+0x294 != 0`, `0x80631340` clear `+0x293` |
| kino_balloon.rs | `fn_8076a750` | `0x8076A750` | `0x8076A778` variant, four arms `0x8076A7A0..A864`, `0x807D F080/F084/F088` |
| world_select.rs | `fn_807bbc30` | `0x807BBC30` | `0x807BBC58/5C` count+1, `0x807BBC64..6C` pane store+call, `0x807BBC70/74` stride |
| koopa_ship.rs | `fn_807709f0` | `0x807709F0` | `0x80770A04` guard, `0x80770A14` byte, `0x80770A18..28` three-arg call, `0x80770A48..68` probe y adjust |
| multi_course_select.rs | `fn_8062d8f0` | `0x8062D8F0` | `0x8062D91C..38` pad sample, `0x8062D968..DAC` back/forward ladder, `0x8062DA18..F0` hit/page/sound ladder |
| koopa_ship.rs | `fn_80770d90` | `0x80770D90` | `0x80770DAC..C0` player vector, `0x80770DC4..D0` kind 1, `0x80770DE8..08` probe, `0x80770E4C..50` LT extract |
| cs_seq_mng.rs | `fn_807a7220` | `0x807A7220` | `0x807A7238..50` spawn 0x298, `0x807A72A4` gate, `0x807A72CC..7330` who ladder, `0x807A73BC..7518` cue ladder, `0x807A7518/34` cue 0x35 guard |

- `fn_8062d8f0`: the `page` read at `0x8062D92C` is written back at
  `0x8062D98C`/`0x8062D9AC`; the three-state `hit` ladder at
  `0x8062DA18..F0` matches.
- `fn_807a7220`: `bc 4,1` at `0x807A7460` is "branch if GT false", so the
  `kind-2 <= 3` arm (`0x807A7488`, cue 2) and the `kind == 1/6` (`0x807A7480`,
  cue 3) / `kind == 7` (cue 2) fall-throughs match the Rust.

## UNSURE / not audited in this lane
47 medium/low bodies remain in `src/world_map/` (player/sub_player excluded):
`multi_course_select.rs` 11, `koopa_ship.rs` 5, `kuribo.rs` 5,
`course_select_menu.rs` 4, `boss_base.rs` 3, `course.rs` 3,
`killer_bullet.rs` 3, `multi_course_select_contents.rs` 3,
`course_select_guide.rs` 2, `cs_seq_mng.rs` 2, `map.rs` 2, `pakkun.rs` 2,
`pakkun_head.rs` 1, `sc_w_map.rs` 1. No decoded body was left UNSURE: every
one above is either FIXED or CORRECT.

## Not edited outside the assigned set
Only `src/world_map/kuribo.rs`, `src/world_map/map.rs` and
`src/world_map/boss_base.rs` changed. No edits to `CONTEXT.md`, docs,
`generated.rs`, `layouts/`, `ledger/`, or any other lane's files.
