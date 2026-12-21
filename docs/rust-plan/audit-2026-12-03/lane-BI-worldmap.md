# Lane BI - remaining world_map medium/low bodies

Repo: `<repo>`.
Scope: the medium/low bodies in `src/world_map/` (excluding `player.rs`/`sub_player.rs`)
that the reports of lanes A, X, AE, AA, AK, B, C and AY leave unsettled.
ELF: `work/rels/elf/d_basesNP.elf` unless marked `main.elf`
(`course_select_guide.rs`). Every body was decoded whole (`STOP=0`) and compared
instruction by instruction with the Rust. Only listing-proven differences would
have been edited; none were found.

Result: **45 bodies decoded, 0 FIXED, 45 CORRECT, 0 UNSURE.**
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## Note on the count: 45, not 47

Lane AY's per-file counts were off in two places. Re-deriving the set from the
actual `# Confidence` headers minus every body named in the settled-lane reports
gives `course_select_menu.rs` **1** remaining (AY said 4) and `course.rs` **4**
(AY said 3); the other twelve files match AY exactly. `fn_80761260`
(`course.rs`) is medium and is only referenced as a *callee* in lane C's
`fn_807616e0` proof, never audited, so it is unsettled and included here.
The seven settled `course_select_menu.rs` constructors (`D100/D1B0/D1F0/D230/
D290/D5E0/D620/D990`) were not re-audited.

## CORRECT (45 decoded, no listing-proven difference)

### multi_course_select.rs (11)

| body | address | proof |
|---|---|---|
| `fn_8062b2d0` | `0x8062B2D0` | `0x8062B2E8` base ctor; `0x8062B2F4` vtable `0x807DC550`; `0x8062B318/1C/20/24` `0x807DC5D0/807D1018/807DC600/807DC618`; `0x8062B358` 4-arg `0x8015FC90(actor+0x344, +0x330, +0x334, 0x80825F88)`; `0x8062B364` final vtable `0x807DC5A0`; `0x8062B360/370` bytes `+0x50C`/`+0x512`; `0x8062B374..B3C0` 20 words |
| `fn_8062c690` | `0x8062C690` | `0x8062C694 addi r5,r3,0x80`; `0x8062C698 subfic 9-index`; `0x8062C69C bclr 12,1` (`index>8`); `0x8062C6A0` blocks `count>>2`; `0x8062C6AC..C728` four descending `+0x440..0x450` copies (word/word/lhz/sth/word); `0x8062C72C addi r5,-0x40`; `0x8062C734 andi 3`; `0x8062C740..C764` remainder |
| `fn_8062d200` | `0x8062D200` | `0x8062D21C` idle gate; `0x8062D224` return; `0x8062D230/240` `+0x4F8=-1`, `+0x50E=0`; `0x8062D244 mulli 10`; `0x8062D254 rlwinm 0,25,25` (bit `0x40`); `0x8062D268 +0x404` vs `0x8062D278 +0x774`; `0x8062D27C..D288` `1`/`3`; `0x8062D29C 0x80826008` vs `0x8062D2BC 0x80826048` |
| `fn_8062db40` | `0x8062DB40` | `0x8062DB6C` pad; `0x8062DB70` pause; `0x8062DB8C` per-player; `0x8062DB94 rlwinm 0,27,27` bit `0x10`; `0x8062DBC0/BC4` `+0x14&0xF`; `0x8062DBC8` compare `+0x508`; `0x8062DBEC..DC00` delay; `0x8062DC10 0x8062BE20` with `r5` = sample; `0x8062DC18/1C` cursor compare; `0x8062DC20..2C` stores `+0x4F8`/`+0x4F4`; `0x8062DC3C/58/74` `0x80826088/80826288/808260C8`; `0x8062DBA4 0x808263C8` |
| `fn_8062de90` | `0x8062DE90` | `0x8062DEB4 +0x4F8=-1`; `0x8062DEC0` sound `0x78`; `0x8062DED4` clip `0x11`; `0x8062DEE4 lwzu 0x2A8`; `0x8062DEE8 0x801637D0(f1=+0x4F0, r3=channel)`; `0x8062DEF0 0x801644D0(arrows+0x2A8)`; `0x8062DF04/14/20` clip `0x12`/`+0x2D0` |
| `fn_8062df50` | `0x8062DF50` | `0x8062DF84/88` `+0x508 = pad[+0x1C]&0xF`; `0x8062DFB4` bit `0x10`; `0x8062DFDC cmpli 8`; `0x8062DFEC 0x8062BCF0(-1)`; `0x8062E018 cmpli 4`/`0x8062E028 (1)`; `0x8062E054 cmpli 1`; `0x8062E060` cursor 0; `0x8062E074` sound; `0x8062E080 0x80826208`; `0x8062DFC4 0x808263C8`; `0x8062E000 0x80826248` |
| `fn_8062e0e0` | `0x8062E0E0` | `0x8062E130` bit `0x10`; `0x8062E160/164` `+0x14&0xF`; `0x8062E168` compare `+0x508`; `0x8062E18C cmpli 1`; `0x8062E1B8 0x80826208`; `0x8062E1CC..E1DC` delay; `0x8062E1E4..E21C` sample 8 with delay 5; `0x8062E224..E25C` sample 4 with delay 5; `0x8062E26C 0x80826188`; `0x8062E144 0x808263C8` |
| `fn_8062e440` | `0x8062E440` | `0x8062E458` latch `+0x513`; `0x8062E46C` clip `0x0F`; `0x8062E478 lwzu 0x258`; `0x8062E47C 0x801637D0(f1=+0x4F0)`; `0x8062E484 0x801644D0(+0x258)`; `0x8062E498/4A8/4B4` clip `0x10`/`+0x280` |
| `fn_8062e6a0` | `0x8062E6A0` | `0x8062E6B4` dir 1; `0x8062E6C0` clip `0x1C`; `0x8062E6D4 0x8062C4B0(screen,2)`; `0x8062E6E0` dir 2; `0x8062E6EC` clip `0x1B`; `0x8062E6FC (screen,0)`; `0x8062E708/70C` `0x8062C800(screen,10,20)`; `0x8062E718` sound `0x7D` |
| `fn_8062c8e0` | `0x8062C8E0` | `0x8062C8FC..C978` sub-object ids 3,4,5,6,1,0,28 then 30; `0x8062C98C..C9A8` four words `0x80354E60..6C`; `0x8062C990/9A0` signed `extsb` mode; `0x8062C9B0/BC/C0` scene calls; `0x8062C9C4..C9E8` restore; `0x8062C9EC..CA60` ten `{10,42,0}` records; `0x8062CA68/70` seeds `+0x3E4`/`+0x3E8`; `0x8062CA7C..CAD0` 9x38 scan (`0x800CE600`/`0x800CE640`, `rlwinm 16,31`); `0x8062CAFC..CB04` bank `+0x400` and selected bytes; `0x8062CC20/30` `+0x770`; `0x8062CB20..CC18`/`0x8062CC4C..CD44` ten snapshots; `0x8062CD48..CE34` re-baseline when row seed 10; `0x8062CE48..CF20` per-slot value; `0x8062CF3C..CFC0` write-back with per-store `0x8029F80` retest; `0x8062CFD0 0x8062C800(this,0,20)` |
| `fn_8062b5c0` | `0x8062B5C0` | `0x8062B5E8..B6B8` 20-slot null guard (2 x 10); `0x8062B6BC` latch `+0x512`; `0x8062B6D4 0x80006BE0(+0x208, 0x807DBDD8, r5=18)`; `0x8062B6E8..B790` twenty `+0xF4` parent stores; `0x8062B790` latch 1; `0x8062B794` `+0x50C` early return; `0x8062B7AC 0x8062BA50`; `0x8062B7C8 rlwinm 0,26,26` bit `0x20`; `0x8062B7D0..B8F8` the two visibility patterns; `0x8062B90C..B95C` `+0x380..+0x38C` OR `r0`; `0x8062B960..B970` `+0x368` always 1; `0x8062B974..B98C` `+0x7C=11`, `+0x50C=1`, `+0x50D=0`, `+0x510=0`; `0x8062B994..BA10` four `+0x2C` copies to `+0x4E0..+0x4EC`; `0x8062BA14 0x8062C4B0(screen,1)` |

- `fn_8062c8e0`: the Rust caches `0x80429F80` before the grid scan and the
  course pointer before the scene calls; decoded `0x8062C770` and
  `0x800E0380`/`0x800E1840` write neither cell, so the reloads at
  `0x8062CADC`/`0x8062CF3C`/`0x8062CA64` are value-equivalent. The three dead
  frame stores at `0x8062CB20..CB2C` (projectile position) are not passed to
  any callee and are safely omitted.

### koopa_ship.rs (5)

| body | address | proof |
|---|---|---|
| `fn_807700f0` | `0x807700F0` | `0x8077010C/110` `0x80103D90(cursor,r4=target)`; `0x80770118/120` `0x80103B40(cursor)`; `0x80770124/128` `0x80103C80(r1+0x14,cursor)`; `0x80770134/138` `0x801C1650(r1+0x14,actor+0xAC)` then `0x802BE470`; `0x80770144 fcmpo`/`0x80770148 bc 4,1` (skip unless `0 < dist`); `0x80770160/70/78` three `fsubs`; `0x80770174..184` stores at `r1+8` and `0x800F6410(actor,r1+8)`; `0x80770188..A0` copy `r1+0x14..1C` to `+0xAC..+0xB4` |
| `fn_80770970` | `0x80770970` | `0x8077098C 0x800FC040` (body at `0x800FC040` reads only `r13`); `0x80770998` side 0 arm: `0x807709A8 lfs probe+8`, `0x807709AC lfs actor+0xB4`, `0x807709B4 bc 4,1`; `0x807709C0` side 1 arm: `0x807709C0 lfs probe+0`, `0x807709C4 actor+0xAC`, `0x807709CC bc 4,0`; result `r0` |
| `fn_80770b20` | `0x80770B20` | `0x80770B3C` first `0x80162D50(0x284,0)`; `0x80770B48..B58` clear loop with `+0x124=0`; `0x80770B64..B90` five kinds `0x807CF338..0x807CF348`; `0x80770B98 0x8076E660(kind)`; `0x80770BA8` `+0x124=1`; `0x80770BAC` tail call with `r3` = result |
| `fn_8076fe70` | `0x8076FE70` | `0x8076FE9C +0x474=0`; `0x8076FEA0 lfs 0x80816C34 (0.1)` → `+0x3CC`; `0x8076FE8C/EA8` `0x807CF2A4` (0.0) → `+0x3D0` and `f1`; `0x8076FEAC/EB0` `0x80106B40(r1+8, *(0x808327E0))`; `0x8076FEB8..CC` three copies to `+0xAC..0xB4` |
| `fn_8076ff10` | `0x8076FF10` | `0x8076FF34/38` controller/`0x8042A18C`; `0x8076FF3C/48` `*(controller+8)-1`; `0x8076FF40/4C` `0x801004B0(world, *(0x80816D44), count)`; `0x8076FF50..5C` `0x801006C0(world, route, position)` |

### kuribo.rs (5)

| body | address | proof |
|---|---|---|
| `fn_80791e60` | `0x80791E60` | `0x80791E78` base ctor; `0x80791E88` vtable `0x8031BF68`; `0x80791E8C` `0x800F6F40(+0x184)`; `0x80791E9C` vtable `0x8081B170`; `0x80791EA0` `0x80069020(+0x6E8)`; `0x80791EA8` `0x80169CD0(+0x704)`; `0x80791EB8..EC8` `+0x744`/`+0x748`/`+0x74C` and `0x8016A5E0(+0x750)`; `0x80791EDC` vtable `0x80329548`; `0x80791EEC +0x76C=0`; `0x80791EF8 0x802DC9A0(+0x770,..,0x38,1)` |
| `fn_80792110` | `0x80792110` | `0x80792148 0x800690C0(+0x6E8,-1,*(0x80377C48),0,0x20)`; `0x80792150/60` `0x800DF180(manager+4, 0x8081B0DC, 0x8081B0C8)`; `0x80792170/78 0x80239E30(&archive, 0x8081B0DC)`; `0x80792194 0x80169D90(+0x704,&model,+0x6E8,0x224,1,0)`; `0x807921AC 0x8023A0B0(&archive,*(0x8081B0C0))`; `0x807921B4..CC 0x801650D0(+0x770,&model,&clip,+0x6E8,0)`; `0x807921D0..DC +0x7A4=0`, `0x801680E0(f1=0x807CFF58,+0x770)`; `0x807921E8 0x8023A200(&archive,*(0x8081B0C4))`; `0x8079220C 0x80166830(+0x744,..,0,1)`; `0x8079221C/2C` `0x80166F40`/`0x80166F10`; `0x80792244/5C` two `+0x18` vcalls; `0x80792264 0x800F87E0`; `0x8079227C f1=0x807CFF5C`; `0x80792284` `0x800F2A30`; `0x8079228C` `0x800690E0`; `0x807922A4` `0x800F6710(this,0x8081B0E4,0x8081B0F8,0x8081B0E4,1)` |
| `fn_807922c0` | `0x807922C0` | `0x807922D4..E4` vtable `+0x744` slot `0x14`; `0x807922F4 lfs 0x807CFF60`; `0x807922F8/300` `0x807CFEB4`/`0x807CFEB0`; `0x80792308 0x800F8820(f1,f2,f3,this,+0x704)` |
| `fn_80792520` | `0x80792520` | `0x80792538 0x800F84C0(this)`; `0x80792544/4C` `+0x6C8=1`, `+0x6CC=2`; `0x80792550 0x800F8AD0`; `0x80792554 +0x7A8=1` |
| `fn_807923f0` | `0x807923F0` | `0x80792400 lfs 0x807CFEA8`; `0x8079240C 0x800F7CA0(r3=this,f1)`; `0x80792410/414` `+0x6E0 < 0`; `0x80792424..3C 0x80103410(*(0x8042A26C),2,+0x704,0x8081B110,0,0)`; `0x80792440` store `+0x6E0` |

### course_select_menu.rs (1)

| body | address | proof |
|---|---|---|
| `fn_8060d890` | `0x8060D890` | `0x8060D8A8 0x800C9500(+0x70)`; `0x8060D8B4 bc 12,0` (skip when `+0x26C<0`); `0x8060D8C8` sound `0x78`; `0x8060D8D8 addi +0xE`; `0x8060D8E0..E8` `+0x26C=+0x268`; `0x8060D8F0 addi +2` |

### boss_base.rs (3)

| body | address | proof |
|---|---|---|
| `fn_80787990` | `0x80787990` | `0x807879A8` base ctor; `0x807879B8` vtable `0x808192F4`; `0x807879BC 0x80069020(+0x184)`; `0x807879C4 +0x1A0=0`; `0x807879CC 0x80169CD0(+0x1A4)`; `0x807879EC 0x802DC9A0(+0x1E4,..,0x38,6)`; `0x807879F4..A08` `+0x3A0`/`+0x39C`/`+0x3A4` and `0x8016A5E0(+0x3A8)`; `0x80787A14 lfs 0x807CFA08`; `0x80787A28..34` `+0x3EC=0`, `+0x39C=0x807FEF40`, `+0x3F0/+0x3F4`; `0x80787A24..A64` zero-fill (`(0x40F-cursor)/12`); `0x80787A6C..78` `+0x408=actor`, `+0x404=0x808193A8` |
| `fn_8078a280` | `0x8078A280` | `0x8078A298/2D0` `*(0x8042CF6C)` → `0x808191E4`; `0x8078A2B8..E8` three `0x807CFAFC/B00/B04` → `0x808191F0/91F4/91F8`; `0x8078A2EC 0x80600160(0,0x8078A330,0x80832D00)`; `0x8078A2F0/2FC` `0x807CFB08` → `0x80832D10` and `+0x14/+0x18`; `0x8078A300/30C` `*(0x8042CF84)` → `0x80832D0C` |
| `fn_80789c60` | `0x80789C60` | `0x80789C90..A4` two `0x80165780(+0x39C,i)`; `0x80789CB0/B8` `0x807CFA50`(high)/`0x807CFA08`(low); `0x80789CC0..CD8` part `idx*0x38+0x1E4` and slot `0x14`; `0x80789CDC..CE8` `fadds`+`stfs +0x3F0`; `0x80789CEC..CF4` high clamp; `0x80789CF8..D04` low clamp; `0x80789D0C` stride `0xC`; `0x80789D18..34` first `0x801656C0(f1=+0x3F0, +0x39C, 0, part)`; `0x80789D38..54` second (`+0x3FC`, `1`, `+0x3F8`) |

### course.rs (4)

| body | address | proof |
|---|---|---|
| `fn_80760a80` | `0x80760A80` | `0x80760A9C/AA4` manager/`0x801015E0`; `0x80760AA8/AB8/AC0` dispatch `*(*(door+0x60)+0x60)(door,current,players[+0x164])`; `0x80760AC8 fn_80760ff0`; `0x80760AD0..DF0` `0x8042CF84 != door+4` gate and `0x801006C0`; `0x80760AF8 fn_80760f40`; `0x80760B00 0x80761880`; `0x80760B04..B1C` slot `+0x238*0x2C+0x1B4` slot `0x14`; `0x80760B20..B30` `+0x1A8` slot `0x1C`; return 1 |
| `fn_80760b90` | `0x80760B90` | `0x80760BD0 0x800690C0(+0x188,-1,*(0x80377C48),0,0x20)`; `0x80760BD8/60` `0x800DF180(manager+4,0x80815090,0x80815080)`; `0x80760BEC` store `+0x1A4`; `0x80760BF0..C18` `0x80239E30(+0x1A4,0x80815090)` + `0x8016A3A0(+0x1A8,&model,+0x188,0x128,1,0)`; `0x80760C20 0x80168400`; `0x80760C38..CA8` three slots: `0x8023A190(+0x1A4, *(0x80815070+i*4))`, `0x80165C30(slot,&part,&clip,+0x188,0,1)`, `0x80166310/62F0(f1=0x807CEDD0)`, `0x80166340(slot,*(0x807CEDC4+i*4),0)`; `0x80760CB8 0x800F9840(type)`; `0x80760CD0 +0x238=0xFF`; `0x80760CD4` `*(0x8083267C)==door[4]`; `0x80760E44..E80` `0x800FD8A0` pair; `0x80760CE4..D30` mode 2/3 empty arms; `0x80760D34..E28` `0x800FD800` step ladder; `0x80760E84 0x800FD2E0` (reads only `r13`); `0x80760E98 0x800F9840`+`==4`; `0x80760EB8..EE8` `0x8042A24D==0 && type==0x28`; `0x80760EEC 0x800FC370` (reads only `r13`); `0x80760EFC fn_80761680`; `0x80760F08 0x807616E0(door,0)`; `0x80760F10/18` `0x800F2A20`/`0x800690E0` |
| `fn_80761260` | `0x80761260` | `0x80761298 0x80168520(+0x1A8,2)`; `0x8076129C..B4` slot `+0x2C*slot+0x1B4` as `r4` and `+0x18` vcall on `+0x1A8`; `0x807612C0..CC 0x80166310(f1=f30=rate, slot, 0)`; `0x807612D0..DC 0x801662F0(f1=f31=start, slot, 0)`; `0x807612E0 +0x238=slot` |
| `fn_80761680` | `0x80761680` | `0x80761694/698` type `+4&0xFF`; `0x8076169C cmpli 9`/`0x807616A0 bc 12,1` (skip when `>9`); `0x807616A4 0x800FC470(r3=type)` (body at `0x800FC400` reads `r3`); `0x807616AC` skip when `!=0`; `0x807616B8/6BC` `0x807CEDD0` into `f1` and `f2=f1`; `0x807616C4 fn_80761260(door,0)` |

### killer_bullet.rs (3)

| body | address | proof |
|---|---|---|
| `fn_80769290` | `0x80769290` | `0x807692A4/2A8` `fn_80769600` + `+0xC` → `+0x10C`; `0x807692B4/2C0` colour `0x8081602C` → `+0xDC/E0/E4`; `0x807692E4..F0` `+0x1B0=2`, `+0x1BC=0`, `+0x1C0=0`, `+0x1CC=0`; `0x807692F4` `projectile+0x20C = door[4]&0xFF`; `0x807692F8 +0x1F8=0`; `0x80769300..38` delta `+0x1F8..0x200 - +0xAC..0xB4`; `0x8076933C 0x800F6410(actor,r1+8)`; `0x80769344 fn_807683e0(projectile)`; `0x80769350/54` `+0x1E8=10`, `+0x1F9=1` |
| `fn_80769640` | `0x80769640` | `0x8076965C..80` ten `0x807683C0(projectile,i,0)`/`0x807683A0(projectile,i)`; `0x80769688/8C` `+0x20C==9`; `0x80769694..9C` wrap to 0 then `0x807683C0(...,0,1)`; `0x807696A4..AC` else `+1` then `0x807683C0(...,1)` |
| `fn_80769ff0` | `0x80769FF0` | `0x8076A010 lha 0x80816074`; `0x8076A014 0x800F64E0(actor,delta,1)`; `0x8076A01C 0x800F6AB0`; `0x8076A02C..48` `+0x1D4=0`, `+0x100=0`, `+0x106=0`; `0x8076A050 0x80103390(*(0x8042A26C),0xE,+0xAC,0,0)`; `0x8076A068 0x80105240(*(0x8042A27C),0x56,+0xAC,1)`; returns 1/0 |

### multi_course_select_contents.rs (3)

| body | address | proof |
|---|---|---|
| `fn_8062fef0` | `0x8062FEF0` | `0x8062FF08` base ctor; `0x8062FF18` vtable `0x807DD650`; `0x8062FF1C` `0x800C8950(+0x70)`; `0x8062FF30..64` `0x807DD6D0/807D1018/807DD700/807DD718`, `+0x218=self`, `+0x21C=0`; `0x8062FF70 0x8015FC90(+0x220,+0x20C,+0x210,0x80826408)`; `0x8062FF80 +0x208=0x807DD6A0`; `0x8062FF88 +0x290=0`; `0x8062FF90 +0x298=[+4]&0x1F` |
| `fn_80631410` | `0x80631410` | `0x80631424 0x80630BF0(this)`; `0x80631430 rlwinm 0,26,26`; `0x80631434` bit-clear arm `0x258` true; `0x80631438..74` mode 1: `0x27C` true, `0x280` false, `0x254` true; `0x80631478..B4` mode 3: `0x27C` false, `0x280` true, `0x258` true; `0x806314BC fn_80630e60`; `0x806314E4 0x800C92F0(+0x70,5,0)`; `0x806314F4..FC +0x293=1`, `+0x2A8=0x4B`, `+0x7C=0x0D` |
| `fn_80630820` | `0x80630820` | `0x80630844..50` `+0x2A0==+0x29C` return; `0x80630854/858` course/`+0x29C=+0x2A0`; `0x8063085C..64` `-10` when `>=10`; `0x80630868..A0` hide arm (`!=0/10`, `+0x2AC==10`/`+0x2B0==42`/`0x80630800==0`); `0x806308C8..D8` both-tenths arm; `0x8063090C..924` memset+prefix `0x80820B90`; `0x80630930..48` `0x40`/`+0x29C==0`/`course<5`; `0x8063094C..78` table `0x807DD5D8` path; `0x8063097C..A8` probe path; `0x806309C0 0x800DF180(manager+4,0x80820BA4,path)`; `0x806309C8..E8` pane `+0x68` vcall, `0x802B3300`, `0x802B4C60`; `0x806309EC..A10` `0x248`/`0x24C`; `0x80630A14..3C` second test and `0x806306C0`; `0x80630A40..8C` big arm (`0x264/268` false, `0x26C/270` true, `0x80630560(this,world+1,0x28,+0x26C)`, `0x800B4F40`, `0x80630620` or `0x800CDC60`+`0x80630660`+`0x800C9A60`); `0x80630AF8..38` four clears; `0x80630B3C 0x80630BF0`; `0x80630B40..4C` modes 2/4; `0x80630B58..94` bit `0x20`/mode ladder; `0x80630BB8 0x800C92F0(+0x70,5,1)`; `0x80630BCC 0x800C93D0(+0x70,5,0)` |

### course_select_guide.rs (2, main.elf)

| body | address | proof |
|---|---|---|
| `fn_80010800` | `0x80010800` | `0x80010838/840` channel table `0x802EDCE0` + `0x80060110`; `0x80010844..4C` state `0x80354E90+channel*4`; `0x80010850/854` cache `root+0x414+index*4`; `0x8001085C/86C` slot table `0x802EDD68`; `0x80010874/878` pane `root+0x3B0+slot*4`; `0x8001087C 0x800B3B60(&state, r2-0x54D0, pane, 1)`; `0x8001089C +0x44E=0` |
| `fn_80010b50` | `0x80010B50` | `0x80010B74` r13-0x5704; `0x80010B78 0x800CDC60`; `0x80010B7C/88` `+0x408+1`; `0x80010B90/94` kind 1 → `+0x40C=-2` and return; `0x80010B9C..BB0` kinds 3/4 → `*(+0x40C)+1`; `0x80010BB4..CC` kind 2 → `+0x410=0xB`, else 5; `0x80010BD0..BEC` publish `+0x3B4`, `0x800C9A60(+0x3B0,handle,4,0x3D,0)`; `0x80010BF4/8` `+0x430=0xFF`; `0x80010BFC..C18` jump table `0x802FE9F8` (codes 0,7,9 → default `0x80010C1C`); `0x80010C1C..60` default arm; `0x80010C64..D14` code bodies (`0x35/0x33/0x34|0x2B/0x36|0x2A|0x29/0x3A/0x39/0x27|0x3B/0x28/code 0xB table`); `0x80010D74..AC` shared tail |

- `fn_80010b50`: code `0xB`'s `0x800FB350`/`0x800FAE40`/`0x800FB3C0`/
  `0x800FB460`/`0x800CDC60` bodies read no incoming `r3` (verified at
  `0x800FB350`, `0x800FB3C0`, `0x800FB460`, `0x800FBFF0`, `0x800CDC60`), so
  `call0_r` is safe; the table words read from `0x802FE9F8` confirm codes
  `0/7/9` map to the default arm.

### cs_seq_mng.rs (2)

| body | address | proof |
|---|---|---|
| `fn_807a7eb0` | `0x807A7EB0` | `0x807A7EC4..D0` `+0x158==+0x15C` → `0x807A7EF8 +0x164=0`; `0x807A7ED4 0x801015E0(owner)`; `0x807A7ED8/EDC fn_807a7df0(owner)`; `0x807A7EE8/EC +0x164=1`, `+0x15C=+0x158` |
| `fn_807a7f10` | `0x807A7F10` | `0x807A7F24 0x801015E0(owner)`; `0x807A7F28/2C` `==5` → `0x807A7F40 fn_807a7550(owner)`; `0x807A7F30/34` `==0x27` skip; `0x807A7F48/4C fn_807a7d70(owner)` (its body `0x807A7D84` overwrites `r3` with 0); `0x807A7F50..60` increment `+0x158` |

### map.rs (2)

| body | address | proof |
|---|---|---|
| `fn_80775100` | `0x80775100` | `0x8077510C/110/114/118/11C` `this+0x60000+idx*0x3F08-0xC80C`; `0x80775120 0x800F32F0(table,node)`; `0x80775128` null → `-1`; `0x80775134 lwz +0x48` |
| `fn_80775150` | `0x80775150` | same table at `0x8077515C..16C`, `0x80775170 0x800F32F0`, `0x80775178 lwz +0x50` (no null check) |

### pakkun.rs (2)

| body | address | proof |
|---|---|---|
| `fn_80793030` | `0x80793030` | `0x80793044` base ctor; `0x80793054` vtable `0x8031BF68`; `0x80793058 0x800F6F40(+0x184)`; `0x80793068` vtable `0x8081B350`; `0x80793070/78` `+0x6E8=0x8081B448`, `+0x6EC=self`; `0x8079307C 0x80069020(+0x6F0)`; `0x80793084 0x80169CD0(+0x70C)`; `0x807930A4 0x802DC9A0(+0x74C,..,0x38,5)`; `0x807930AC +0x864=0` |
| `fn_807932f0` | `0x807932F0` | `0x80793328 0x800690C0(+0x6F0,-1,*(0x80377C48),0,0x20)`; `0x80793330/38/40` `0x800DF180(manager+4,0x8081B318,0x8081B300)`; `0x80793344` store `+0x864`; `0x80793350 0x80239E30(+0x864,0x8081B318)`; `0x80793374 0x80169D90(+0x70C,&model,+0x6F0,0x20,1,0)`; `0x80793394..3BC` per-slot `0x8023A0B0(+0x864,*(0x8081B2EC+i*4))` + `0x801650D0(slot,&model,&clip,+0x6F0,0)`; `0x807933C0/CC` low byte of `*(0x807CFF90+i*4)` → `+0x780+i*0x38`; `0x807933D0 0x801680E0(f1=0x807D0014,slot)`; `0x807933F0..404` `+0x18` vcall on `+0x70C`; `0x8079340C/14` `0x800F2A30`/`0x800690E0`; `0x8079342C 0x800F6710(this,0x8081B324,0x8081B338,0x8081B324,1)` |

### pakkun_head.rs (1)

| body | address | proof |
|---|---|---|
| `fn_80794630` | `0x80794630` | `0x80794650/660` index `[+4]&0xFF`; `0x8079465C rlwinm 2,22,29` = index*4 for `0x8081B5BC`; `0x8079466C 0x801006E0(*(0x8042A18C),name,+0xAC)`; `0x80794670 mulli 28`; `0x8079467C` base `0x8081B4EC+4`; `0x80794688/98/6A4` record `+4/+8/+0xC` added to `+0xAC/0xB0/0xB4` |

### sc_w_map.rs (1)

| body | address | proof |
|---|---|---|
| `fn_807bac40` | `0x807BAC40` | `0x807BAC64..84` format `0x802E16E8(name,0x20,0x80820B90,world+1,world+1)`; `0x807BAC98 0x800DF440(archive+4,0x80820BA4,name,&size)`; `0x807BACA4..D8` fallback `0x80820BB0`/`0x800DF1E0`; `0x807BACDC/D0` null return; `0x807BAD00..10` per-world counter `0x803748A8+world*4`; `0x807BAD18..4C` comma scan; `0x807BAD50..64 0x802E19F8(&token,data+at,4)`; `0x807BAD68/10` NUL; `0x807BAD70..7C` `0x800F9970==3` counter; `0x807BAD80..94` `W?W` → `0x801026D0(world,0x23,0x40)`; `0x807BADB0..C8` `0x807BAE90` code != `0x2A` → `0x801026D0(world,code,2)`; `0x807BADCC..DF8` newline skip; `0x807BAE04..14` letter bump/`0x802DC69C==0xE`; `0x807BAE18..30` rename `0x80820BB0`; `0x807BAE34..48` `name[10]+=letter`; `0x807BAE54` reload; `0x807BAE6C 0x80102730(world,hits)` |

## Notes / not changed

- None of the 45 bodies required a listing-proven edit.
- Equivalent-only deviations recorded above: cached globals in
  `fn_8062c8e0`/`fn_80630820`/`fn_80760b90`/`fn_80010b50` (no callee on the
  path writes the reloaded cell) and the three dead frame stores in
  `fn_8062c8e0`/`fn_80769290` (never read by a callee).

## Not edited outside the assigned scope

No `src/` file was modified by this lane. No edits to `CONTEXT.md`, docs,
`generated.rs`, `layouts/`, `ledger/`, or other lanes' files.

## Verify

`cargo check --lib`: 0 errors, 24 warnings (baseline).
