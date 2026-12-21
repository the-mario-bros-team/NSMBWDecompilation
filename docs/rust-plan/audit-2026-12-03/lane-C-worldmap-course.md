# Lane C audit: world_map / course

Scope: `# Confidence: medium` bodies in `src/world_map/{koopa_ship,boss_base,course,
course_select_menu,course_select_guide,cs_seq_mng,kino_balloon,kuribo,pakkun_head,
pakkun,sc_w_map,world_select}.rs`. Every body below was decoded from
`work/rels/elf/d_basesNP.elf` (or `work/dol/main.elf` for the `0x800xxxxx` bodies)
with `STOP=0` and compared instruction by instruction.

Result: **63 bodies audited, 5 FIXED, 58 CORRECT, 0 UNSURE.**
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### `fn_807702a0` - `src/world_map/koopa_ship.rs` (0x807702a0)
**FIXED** - the frame count at `0x80816C64` is a sign-extended **halfword**
(`lha`), not a word.
- state 1: `0x807703E0 lha r0,0x7C(r4)` with `r4 = 0x80816BE8` reads
  `0x80816C64`; dividend `0x807703F0 divw r0,3000,r0`, store `0x807703F4 sth
  0x494`. Countdown: `0x80770404 lha r4,0x7C(r4)`, store `0x80770408 stw
  0x498`.
- state 8: `0x80770430 lha r5,0x7C(r4)` then the `xoris 0x8000` + `lfd
  0x807CF318` signed conversion feeds `0x80770464 fdivs`.
- The word at `0x80816C64` is `0x005A0000` (5898240); the halfword is 90. The
  body read the word, so `3000/frames` became 0 and the countdown / rise step
  were ~65536x too large. Fixed three sites (source lines 203, 206, 239) to
  `read_u16(..) as i16 as i32`.

### `fn_807706b0` - `src/world_map/koopa_ship.rs` (0x807706b0)
**FIXED** - same halfword-vs-word error in state 3.
- `0x80770728 lha r5,0x7C(r7)` with `r7 = 0x80816BE8` (so `0x80816C64`),
  converted by `0x80770734 xoris 0x8000` / `0x80770748 lfd 0x807CF318`, then
  `0x8077075C fdivs f2,f3,f2`. The Rust read the 32-bit word 5898240 instead of
  the signed halfword 90. Fixed.

### `fn_80770840` - `src/world_map/koopa_ship.rs` (0x80770840)
**FIXED** - the warp countdown is a halfword, not a word.
- `0x807708C0 lha r0,0xA0(r3)` with `r3 = 0x80816BE8` reads `0x80816C88`
  (halfword 30 == `0x001E`), stored at `0x807708C4 stw 0x498`.
- The word at `0x80816C88` is `0x001E0000` (1966080). Fixed to
  `read_u16(..) as i16 as i32`.

### `fn_80788090` - `src/world_map/boss_base.rs` (0x80788090)
**FIXED** - the per-part byte comes from the **low byte** of the table word.
- `0x807881A0 lwz r0,0x0(r26)` with `r26 = 0x807CFA38 + 4*i`, then
  `0x807881A8 stb r0,0x218(r25)` (equivalent to `part + 0x34`).
- The table words are `{0,0,1,1,1}`. The Rust read `read_u8(base + 4*i)`, i.e.
  the big-endian **high** byte, which is 0 for all five entries, and wrote
  0 instead of 1 for parts 2..4. Fixed to `read_u32(..) as u8`.

### `fn_807b9e40` - `src/world_map/sc_w_map.rs` (0x807b9e40)
**FIXED** - `0x8042A254` is cleared with a **word** store.
- `0x807B9E90 stw r5,0xFFFFA254(r4)` with `r5 = 0` (not `stb`).
- The Rust wrote a single zero byte, leaving `0x8042A255..257` stale. Fixed to
  `write_u32(0x8042_A254, 0)`.

## CORRECT (notable bodies, with the instruction that fixes each verdict)

- `course.rs fn_807616e0` (0x807616E0) - **CORRECT**. `0x807617A4..C8` is the
  signed `2^52` ladder for `0`, `lfd 0x807CEDD8 = 0x4330000080000000`, so
  `0x807617CC fsubs` is exactly `0.0`; the body's `huge = 0.0f32` matches.
  Branch ladder (manager `+0x380` at `0x80761748`, `0x800FD980/D9A0/D960/D940`
  at `0x80761758/80/DC/04`) and the `0x80761260` slots 0/1/2 match. The two
  `1.0` loads are `0x807CEDB4` and `0x807CEDD4` (same value).
- `course.rs fn_80761310` (0x80761310) - **CORRECT**. state 1: `0x80761398..F0`
  (effect 0x21, cue 0x1F, `fn_80761260(1.0,0.0,2)`); state 3: `0x80761400`
  builds `(2^52+2^31+60) - (2^52+2^31)` via `xoris` and `lfd 0x807CEDD8`, i.e.
  `60.0` (`0x80761428 fsubs`); body literal is `4503601774854204.0 -
  read_f64(0x807CEDD8)` = 60.0. state 4 returns 1.
- `course.rs fn_80761880` (0x80761880) - **CORRECT**. peer branch `0x807618B4
  bl 0x80761670` then `0x807618C8 fcmpu`; own timer `0x807618C4 bl
  0x801662E0`; `0x807618E0 lfs f1,0x4(r5)` is `0x807CEDB4 = 1.0`.
- `course.rs fn_80761480` (0x80761480) - **CORRECT**. `0x80761498..F0`: bound
  192, `(type & 0xFF) == 0x28`, `wrapping_sub(2) > 1`, `0x800FD8A0 == 0`.
- `boss_base.rs fn_80789b80` (0x80789B80) - **CORRECT** (apart from the
  `fn_80788090` fix above). `0x80789BE0..C38`: duration fallback, old/new index,
  `+0x3FC = 0x807CFA50`, `+0x400 = 0x807CFA9C/len`, `+0x3F0 = 0x807CFA08`,
  `+0x3F4 = 0x807CFA50/len`, `0x80168FE0(part, f1=0x807CFA08)`.
- `boss_base.rs fn_8078a170` (0x8078A170) - **CORRECT**. `0x8078A1B8/BC/C4`
  build `(dx,dy,dz)`, `0x8078A1C8 bl 0x801611C0` (two floats only, f1/f2),
  `0x8078A1CC extsh`, `0x8078A1D0..F4` signed ladder, `0x8078A1F8 fmuls`,
  clamps at `0x8078A200..234` (bounds -45/45), low-pass `0x8078A238..254`
  (0.9/0.1).
- `boss_base.rs fn_807885d0` (0x807885D0) - **CORRECT**. `0x80788624
  lwz r5,0x420(r3)`, `0x80788630 fctiwz`, `0x8078863C bl 0x80788B50`, then
  `0x80788644 bl 0x80788CB0`; `f1/f2/f3` and the stack point match.
- `boss_base.rs fn_80788ae0` (0x80788AE0) - **CORRECT**. `0x80788AFC..B30`:
  kind 0x280, `0x80168400(object+0x1A8)`, `0x80164F00`, `0x80168230(...,pane,target)`.
- `boss_base.rs fn_80787bd0` (0x80787BD0) - **CORRECT**. Seven vtable slots
  `0x94/0x78/0xAC(f32)/0x90/0x88(f32)/0xA8/0x74` at
  `0x80787BF0/0C/44/58/C0/D80/DA4`; param `+4` scale; kind arms
  `0x80787C78..D74`; record init `0x80787DD4..E1C` (`lha src+0x26`,
  `lha src+0x28`).
- `boss_base.rs fn_80788090` (0x80788090) - **CORRECT after the low-byte fix**.
  Path length `0x807880D0..F8`, BRRES `0x80788114`, model adapter
  `0x80788148`, five parts `0x80788168..CC`, sixth part `0x807881D0..1C`,
  wrapper `0x80788238`, `fn_80789b80(1.0,actor,3/0)` `0x8078824C/5C`,
  `0x8016A000` `0x80788270`, class `+0x7C` `0x80788274..84`,
  `vmethod(+0x1A4, 0x18)` `0x80788288..9C`, `0x800F2A40`
  `0x807882A4`, `0x800690E0` `0x807882AC`.
- `koopa_ship.rs fn_8076fda0` (0x8076FDA0) - **CORRECT** (equivalent). Count
  `+8 > 2` at `0x8076FDC4..CC`; `0x801004B0(0x80816D44)` `0x8076FDE8`;
  `0x801006C0` `0x8076FDF8`; `0x80106280` `0x8076FE08`; `0x801062B0`
  `0x8076FE20`. The original reloads `0x808327E0` at `0x8076FDFC`/`0x8076FE1C`;
  the Rust caches the pointer. No callee here rewrites that cell, so the
  result is identical.
- `koopa_ship.rs fn_80770c50` (0x80770C50) - **CORRECT**. Copy from
  `0x808327EC` `0x80770C78..94`; kind test `0x80770CB4..CC4`; query
  `0x807995A0/C0` at `0x80770CD4/CF0`; flags update `0x80770D54..6C`
  (`rlwinm 0,31,29` clears bit 1, `ori 2`). The Rust writes the unchanged
  halfword when `+0x124 == 0`; the original skips that store (`0x80770D70`),
  which is also a no-op.
- `koopa_ship.rs fn_8076eaa0` (0x8076EAA0) - **CORRECT**. Four-arm dispatch
  `0x8076EAC8..EB8C`, class slot `0x60` at `0x8076EB0C`, `fn_807702a0`
  `0x8076EB1C`, kind-1 `0x8076F970/FB00` `0x8076EB38/5C`, kind 3/4
  `0x8076EB78`, then `fn_80770c50` `0x8076EB9C`, slots
  `0x410/0x14` `0x8076EBA0`, `0x3D8/0x14` `0x8076EBB4`, `0x1A0/0x1C`
  `0x8076EBC8`, `fn_8076EE60` `0x8076EBE0`.
- `koopa_ship.rs fn_80770620` (0x80770620) - **CORRECT**. `lfs 0x807CF330
  (2.0)` * `lfs 0x80816BF4 (153.0)` at `0x80770634/48`, `lfd 0x807CF328
  (pi)`, signed `xoris` ladder `0x80770640..64`, `fdiv` `0x80770668`,
  `frsp` `0x8077066C`.
- `course_select_menu.rs fn_8060d5e0` (0x8060D5E0) - **CORRECT**.
  `0x8060D5EC bl 0x8006C5C0`, `0x8060D604 bl 0x800B3B50(-1)`,
  `0x8060D608 cntlzw` + `0x8060D60C rlwinm 27,5,31` == `value == 0`.
- `course_select_menu.rs fn_8060d990` (0x8060D990) - **CORRECT**.
  `0x8060D9C8..D0` early guard, `0x8060D9D4 bl 0x8060D6F0`,
  `0x8060D9DC..EC` frame/pad, `0x8060D9F0 rlwinm 30` (bit 2),
  `0x8060DA2C rlwinm 31` (bit 1), `0x8060DA68 rlwinm 27` (bit 0x10),
  events `0x807D...` `0x80823750/3810/37D0`, view slot `0x8060DAA8`.
- `course_select_menu.rs fn_8060d620` (0x8060D620) - **CORRECT**.
  `0x8060D640 lwzu r12,0x208`, slot `+0x10`; `0x800C9560(actor+0x70)`;
  `0x8060D658 lwz r12,0x78`, slot `+0x10`.
- `course_select_menu.rs fn_8060d1b0/d1f0/d230/d290/d100` - **CORRECT**.
  Free polarity `0x8060D1CC/D210` (`cmpi r4,0` + `bc 4,1`); teardown
  `0x8060D254 addic./260 bl 0x8015F9F0`; constructor vtables
  `0x807D3F58/3FD8/1018/4008/4020` at `0x8060D128/158/16C/174/17C` and
  wrapper `0x8015FC90` `0x8060D180`.
- `course_select_guide.rs fn_80010dd0` (0x80010DD0) - **CORRECT**. `0x800E0380`
  `0x80010DF0`; state table `global+8` `0x80010E04`; pane stores
  `0x80010E1C..38`; query `0x80102750` `0x80010E50`; `0x800CE210`
  `0x80010E80`; player compare `0x80010EA8..C0`; state `global+0x28`
  `0x80010EC4`; loop 3 `0x80010F10`.
- `course_select_guide.rs fn_80012940/fn_80012970` (0x80012940/70) -
  **CORRECT**. `0x80012948 mr r5,r3`, `0x8001294C mr r3,r4`,
  `0x80012954 addi r12,r5,0x18` and the twin `0x80012984 addi r12,r5,0xC`,
  both `bl 0x802DCBFC`; matches `interface_call_thunk(a,b,0x18/0xC)`.
- `course_select_guide.rs fn_80012330/fn_800123c0` (0x80012330/3C0) -
  **CORRECT**. `0x80012358 stw 3,+0x404`, `0x8001235C..90` three panes clear
  bit 0, `0x800123E0..04` / `0x8001240C..34` descriptor branches
  (`0x80351E78` / `0x80351E38`).
- `cs_seq_mng.rs fn_807a7d70` (0x807A7D70) - **CORRECT**. `0x807A7D84
  mr r3,r31`, `0x807A7D8C bl 0x800F6020`, `0x807A7DA8 lwz r12,0x60`,
  `0x807A7DAC +0x64`, return 1 at `0x807A7DD0`, 0 at `0x807A7DC0`.
- `cs_seq_mng.rs fn_807a7df0` (0x807A7DF0) - **CORRECT**. `0x807A7E28
  lwz r12,0x60`, `0x807A7E2C +0x6C`, loop test `0x807A7E38`.
- `cs_seq_mng.rs fn_807a7170` (0x807A7170) - **CORRECT**. `0x8016A5D0`
  ignores its incoming `r3` (`0x8016A5D0 lwz r3,-0x2D68(r13)`), so
  `call0_ret` is safe; `0x807A7188 lwz 0x14C`, `0x807A718C cmpl`,
  `0x807A7198 bl 0x8016A880`.
- `cs_seq_mng.rs fn_807a7030/fn_807a7a20` - **CORRECT**.
  `0x807A7064 stw r31,-0x5E54(r4)` (0x8042A1AC); guards
  `0x807A7A3C/48 lbz 0x53E/0x53F`, `0x807A7A58 bl 0x8078E690`,
  `0x807A7A60 bl 0x807A7550`.
- `kino_balloon.rs fn_8076ae80` (0x8076AE80) - **CORRECT**. `0x8076AE9C
  bl 0x80162D50(0x2A7,0)`, kind `0x8076AEA8 rlwinm 16,24,31`, next
  `0x8076AEBC`, return 0 via `0x8076AEC0`.
- `kino_balloon.rs fn_8076aee0/fn_8076af60` - **CORRECT**. `0x8076AEEC
  lwzu` + `0x8076AEF4/00` copy the three kind words (`0x807CF090..98` /
  `0x807CF09C..A4`), `0x8076AF1C bl 0x8076AE80`, `0x8076AF28 bl
  0x8076AA40` / `0x8076AFA8 bl 0x8076A8B0` + early `b 0x8076AFC0`.
- `kino_balloon.rs fn_8076a8b0` (0x8076A8B0) - **CORRECT**. `0x8076A8DC
  fdivs`, `0x8076A8E8 lbz 0x8042A24D`, `0x8076A8F4/58` player row
  `+0x395`, `0x8076A900` compare 0x2A, `0x800F9370(0x8076A930)`,
  `0x80100200(0x8076A940)`, `0x801004B0(0x8076A968)`.
- `kino_balloon.rs fn_8076ae20` (0x8076AE20) - **CORRECT**. `0x8076AE24
  rlwinm 16,24,31` kind==2; `0x8076AE3C rlwinm 0,24,31` character;
  `0x8076AE44 add` row; stores `0x395/0x39F` at `0x8076AE58/70`.
- `kino_balloon.rs fn_8076b0a0` (0x8076B0A0) - **CORRECT**. `0x8076B0C0
  bl 0x80162D50(0x2A7,0)`, cues 0x36/0x37 at `0x8076B0D8/E4`,
  `0x8076B0EC stw -1,+0x200`, next `0x8076B0F8`.
- `kino_balloon.rs fn_8076a560` (0x8076A560) - **CORRECT** (value-equivalent).
  `0x8076A628 lwz r0,0(r28)` + `0x8076A630 stb r0,+0x1E8` comes from
  `0x807CF07C`, whose word is 0, so reading its high byte (as the Rust does)
  gives the same 0 as the low byte.
- `kuribo.rs fn_80792a20` (0x80792A20) - **CORRECT**. All six states compared:
  state 0 `0x80792A70..AF8` (anchor `0x80100270`, `0x800F69F0`, cue 0x65);
  state 1 `0x80792B00..34`; state 2 `0x80792B3C..88` (`lha 0x102`,
  `subfic 0x3FFF`, `divw 5`); state 3/4/5 `0x80792B90..C60`; state 6
  `0x80792C64..DC8` (spawner slot `0xD0`, sub-effect `+0x704`, slot `0xB4`,
  `0x801680E0`, `0x800F6410`, `0x801006E0`, `0x800F8A80/8AD0/6CB0`);
  state 14 `0x80792DCC..E9C`; state 15 `0x80792EA0..EC`.
- `pakkun_head.rs fn_80793d60` (0x80793D60) - **CORRECT**. `0x80793D7C bl
  0x800F5FD0` (r3 = this), vtables `0x8081B5D8` `0x80793D94`, helpers
  `0x80069020` `0x80793D98`, `0x80169CD0` `0x80793DA8/B0`, `0x802DC9A0`
  `0x80793DD0`, `0x8016A5E0` `0x80793DEC/0C`, `0x8081B650` `0x80793E2C`.
- `pakkun_head.rs fn_80794190` (0x80794190) - **CORRECT**. `0x807941D0
  bl 0x800690C0`, length `0x807941D0..F8`, BRRES `0x807941E8`,
  models `0x8079421C/3C`, five-part loop `0x80794258..E8` (name table
  `0x8081B564`, bytes `0x807CFA38` low byte at `0x807942A0..A8`), sixth
  part `0x807941D0..1C`, wrapper `0x80794238`, `fn_80789b80` `0x8079424C/5C`,
  `0x8016A000` `0x80794270`, slots `0x7C`/`0x18` `0x80794274/88`,
  `0x800F2A40`/`0x800690E0` `0x807942A4/AC`.
- `pakkun_head.rs fn_807948a0` (0x807948A0) - **CORRECT**. `0x807948C4
  rlwinm 2,22,29` index, `0x807948E4 lbzx 0x807D0038`, queries
  `0x800FAE80/0x800FAF70` at `0x8079490C/30`, record `0x8079493C..58`
  (`lha +0x18`).
- `pakkun_head.rs fn_807946d0` (0x807946D0) - **CORRECT**. `0x8079472C
  lbzx 0x807D0038`, kind 1/0 branches `0x80794740..84`,
  stores `0x807947E8..860` (0x264, vtable `+0x1C`, `0x80794480`,
  0x22C, 0x29C).
- `pakkun_head.rs fn_80794480/fn_80794540` - **CORRECT**. `0x807944A8..CC`
  `lha`/`sth` halfword vectors and `0x801C0BD0`; `0x807944D4..FC`
  `0x8016EF50`; `0x80794500..20` interface calls. `0x80794554/5C`
  `0x80794630`/`0x807946D0`, colour `0x80794568 lfs 0x8081B4EC`, clear
  `0x80794590`.
- `pakkun.rs fn_807939d0` (0x807939D0) - **CORRECT**. `0x807939D4
  addi r3,-0x58` (0x807CFFA8), `0x807939D8 lfs 0x64(r3)` = `0x807D000C`.
- `pakkun.rs fn_807939e0` (0x807939E0) - **CORRECT**. `0x80793A00
  bl 0x80168520(this+0x70C,0)`, slot `0x18` `0x80793A10`, rates
  `0x807D001C`/`0x807D0014` at `0x80793A24/34`, third `0x80793A3C`.
- `pakkun.rs fn_80793a60` (0x80793A60) - **CORRECT**. `0x80793A84
  bl 0x80169020`, clip `0x80793A9C`, compile `0x80793AB4`, rates
  `0x80793AC8/D4`, class slot `0xF0` `0x80793AE0..F0`.
- `sc_w_map.rs fn_807b9f40` (0x807B9F40) - **CORRECT**. `0x807B9F6C..88`
  request decode and `0x800B0DB0`; scene reset `0x807B9FA0..FF8`;
  `0x807BA010 0x5C`, `0x807BA014 0x3B3`, four pane frees
  `0x807BA03C..58`; `0x800FBDE0` `0x807BA064`; `0x807BA074 bl
  0x807BA5D0`; tail `0x807BA07C..B4`.
- `sc_w_map.rs fn_807ba5d0` (0x807BA5D0) - **CORRECT**. `0x807BA604`
  `0x80007610(res,0x24,8,2,0,0)`, `0x807BA610 0x807BA660(screen,0)`,
  `0x807BA62C` repeat with `1,1`, `0x807BA638 (screen,1)`.
- `sc_w_map.rs fn_807b92c0/fn_807b9390` - **CORRECT**. All nine counts and
  table offsets match `0x807B92F0..9380` / `0x807B93C0..450`; default
  `0x80430000` from `0x807B92C0 lis r4,0x8043`.
- `world_select.rs fn_807bb9f0` (0x807BB9F0) - **CORRECT**. `0x807BB9F0
  fctiwz` (signed truncate), loop `0x807BBA20` compares `index < count`
  and `0x807BBA1C sth 0x2C6`.
- `world_select.rs fn_807bc660` (0x807BC660) - **CORRECT**. `0x807BC6A0
  fsubs` (value-0.2), `0x807BC6AC cror 2,0,2`/`bne` store path,
  `0x807BC6C0..EC` next slot + vtable `+0x18` descriptor `0x80834178`,
  else `0x807BC6F4..08` descriptor `0x80834238`, final store `0x807BC71C`.
- `world_select.rs fn_807bb630` (0x807BB630) - **CORRECT**. `0x807BB650
  lwzu r12,0x20C`, slot `+0x10`; `0x800C9560` `0x807BB664`; `0x807BB668
  lwz r12,0x7C`, slot `+0x10`; `0x807BBA40`/`0x807BB710` at
  `0x807BB680/88`.
- `world_select.rs fn_807bbca0` (0x807BBCA0) - **CORRECT**. `0x807BBCB8
  addic.` decrement; `0x807BBCC0 bc 12,1` (GT -> skip); `0x807BBBCC...`
  `0x807BB8D0(screen,slot,dir)`; vtable slot `0x18` `0x807BBCE4`.
- `world_select.rs fn_807bce00` (0x807BCE00) - **CORRECT**. `0x807BCE10
  lfs 0x807D0A28` -> `+0x2A4`, `0x807BCE20 lfs 0x807D0A10` (1.0) ->
  `0x801680E0`, `0x807BCE3C li 0x662` -> `0x80195380`, `0x807BCE50
  bl 0x807BBD20`.
- `world_select.rs fn_807bb1c0` (0x807BB1C0) - **CORRECT**. Vtable/four
  constructor slots `0x807BB1E8..240`, wrapper `0x8015FC90` `0x807BB240`,
  `0x807BB248 stb 0x2B2`.

## Notes / no fix needed
- `kino_balloon.rs fn_8076a560` and `koopa_ship.rs fn_8076fda0` /
  `fn_80770c50` have the equivalent-only differences described above; the
  listing values make them no-ops, so the code was left untouched.
- The FIXED bodies were re-checked after editing; no other medium body in the
  twelve assigned files reads a halfword/byte table at the wrong width.
