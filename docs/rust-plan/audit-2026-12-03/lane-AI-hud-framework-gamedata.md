# Lane AI - hud / framework / game_data audit (continuation of lanes L and T)

Scope: remaining `# Confidence: medium`/`low` bodies in `src/hud/`,
`src/framework/` and `src/game_data/`, chosen for risk (NW4R/DVD/GX helpers,
save/NAND, effect managers, text writers, float widths, virtual calls).
Bodies already settled in `lane-L-hud-framework-gamedata.md` and
`lane-T-hud-framework-gamedata.md` were not re-audited.

Listing source: `work/dol/main.elf`; every body below is `0x800..0x802` text
(no REL ELF was needed).  Every listing was decoded with `STOP=0` over the
whole function.

Result: **3 FIXED**, 32 CORRECT, 0 UNSURE.
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### 0x800C8BB0 - `fn_800c8bb0` - src/framework/lyt_base.rs

Verdict: FIXED.

The alternate-path template copy starts at **`0x802F1018`**, not at the
`W59_PATH_TEMPLATE` constant (`0x802F1014`).  The bytes at `0x802F1014` are
`00 00 00 1F` (a length word); the string `Layout/` starts at `0x802F1018`.

Proof in the listing:
- `0x800C8BE4 addi r3,r3,4120` sets the source base to `0x802F1018`.
- `0x800C8BEC addi r4,r3,-4` keeps the loop working pointer four bytes low.
- `0x800C8BF8 lwz r3,0x4(r4)` / `0x800C8BFC lwzu r0,0x8(r4)` first read
  `0x802F1018`, `0x802F101C`, then four-byte contiguous words.
- After twelve iterations `0x800C8C0C lwz r0,0x4(r4)` copies the last word
  from `0x802F1078`; the 100 copied bytes are `0x802F1018..0x802F107B`.
- `0x800C8C18 addi r3,r1,8` is the destination later consumed by the
  `0x802E1A68` append at `0x800C8C20`; `0x800C8C2C` builds the path.

Changed the copy to `read_u8(W59_PATH_TEMPLATE + 4 + i)`.

The rest of the body matches: `0x800C8BEC..0x800C8C2C` alternate arm,
`0x800C8C34..0x800C8C60` plain arm (memset 100, prefix at `r13-0x7A88`,
append `name`), `0x800C8C64..0x800C8C70` loader call
`(this+0xAC, path, mode)`, `0x800C8C74..0x800C8C8C` success store
`this+0x84 = this+0xAC` and `1`/`0` return.

### 0x80107FC0 - `fn_80107fc0` - src/game_data/reset.rs

Verdict: FIXED.

The canvas object is reached through **two** loads; the Rust dereferenced the
SDA slot only once.

- `0x80107FFC lwz r7,0xFFFFAE00(r13)` loads the pointer at `r13-0x5200`.
- `0x80108008 lwz r8,0x0(r7)` loads the canvas object from that pointer.
- `0x80108014 lhz r7,0x4(r8)` and `0x8010801C lhz r0,0x6(r8)` read its
  width/height.

Changed `canvas` to `read_u32(read_u32(SDA_5200_OBJECT) as usize)`.

The rest of the body matches: `0x80107FD8..0x80107FE0` allocator
`0x802B9240(0x24, count, 4)`, `0x80107FEC..0x80107FF8` first parameter word
from `r13-0x53D8`, `0x80108004` margin `r2-0x5E10`, `0x80108020` bias
`r2-0x5E08`, the two `0x43300000`/integer double pairs at
`0x8010800C..0x80108038`, `0x8010803C` `0x802BB030` call and
`0x80108040..0x80108050` handle store plus both callback registrations.

### 0x80108420 - `fn_80108420` - src/game_data/reset.rs

Verdict: FIXED.

The five handlers are tail branches.  Mode `0` explicitly zeroes `r3`
(`0x8010842C li r3,0`), but modes `1..4` never touch `r3`, so their tail
targets receive the incoming `this`:

- `0x8010843C b 0x801B3590` (mode 1, `r3` still `this`)
- `0x80108448 b 0x801B3B00` (mode 2)
- `0x80108454 b 0x801B3B40` (mode 3)
- `0x80108460 b 0x801B3670` (mode 4)

The Rust used `call0`, dropping the receiver.  Changed modes `1..4` to
`call1(handler, this as u32)`.  (Mode `0`'s `call1(..., 0)` was already right.)

## CORRECT

Text writers / lyt:

1. `0x80106EE0` `fn_80106ee0` src/framework/text_writer.rs - constants
   `0x80106EEC..0x80106F08` (`r2-0x5E38/-0x5E34/-0x5E30`), word/byte stores
   `0x80106F0C..0x80106F38`, `0x80106F40` `0x8022DDE0` call,
   `0x80106F44..0x80106F60` optional `r13-0x53F0` branch and
   `0x8022D2F0(16.0,-16.0,this+0x1C)`.
2. `0x80106FC0` `wm_transform_scene_apply` src/framework/text_writer.rs -
   `0x80106FD4/DC/E4` three constructors on the `r1+8` record,
   `0x80106FEC..0x80106FF4` `0x80424558`/`0`, `0x80106FF8` thunk
   `0x802BE5D0` (= `b 0x801C9940`, verified at `0x802BE5D0`),
   `0x80106FFC` transform commit, `0x80107004..0x80107008` `0x801C5860(0)`.
3. `0x80107020` `wm_render_light_reset` src/framework/text_writer.rs -
   `0x8010702C` `0x802BED10`, `0x80107030..0x8010703C` `0x801C8E70(0,7,1)`.

D3D / layout:

4. `0x8000DE70` `fn_8000de70` src/framework/d3d.rs - `0x8000DEA8/AC`
   speed/zero stores; `0x8000DEB0` call with `r3=this, r4=r7, r5=0`;
   `0x8000DEC4..0x8000DEE4` one-word local and `0x802C7C70(..,1,0,1,1)`;
   `0x8000DEE8` signed pose test; `0x8000DF14..0x8000DF30` negative branch
   `(this,0,r6)` / `(this,6,1)`; `0x8000DEF0..0x8000DF0C` positive branch
   `(this,pose,0)` / `(this,7,1)`.
5. `0x8000E840` `fn_8000e840` src/framework/d3d.rs - `0x8000E878` clear
   `+0x38`; `0x8000E890..0x8000E898` `0x802C7B70(this+8,path)`;
   `0x8000E89C` signed pose test; `0x8000E8C8..0x8000E8E4` negative branch;
   `0x8000E8A4..0x8000E8C0` positive branch.
6. `0x800C8AA0` `fn_800c8aa0` src/framework/lyt_base.rs - `0x800C8ACC`
   null guard; `0x800C8AD0..0x800C8AE0` virtual `+0xC` child query;
   `0x800C8AE8..0x800C8B00` member loop against `r13-0x48A8`;
   `0x800C8B24..0x800C8B3C` slot `+0x74` with `0x1FF`; `0x800C8B48..0x800C8B60`
   slot `+0x7C` with `+0xD8`/`0`; `0x800C8B64..0x800C8B84` recursive
   `node+0x14` list with `link-4`.

Stage / course data:

7. `0x800E3660` `stage_resources_ready` src/framework/stage.rs -
   `0x800E3674` selector byte `r13-0x5617`, `0x800E3688..0x800E36E8`
   header/entry loops, `0x800E36B0` `0x8008F620(id)`, `0x800E36C0`
   failure flag (outer scan continues), `0x800E36DC` `+8`/index advance.
8. `0x8008DFF0` `parse_course_file` src/game_data/cd_file.rs -
   `0x8008E00C` course store; `0x8008E024..0x8008E038` sprintf + archive load;
   `0x8008E06C..0x8008E088` pair A (pointer/count/`divwu`) and
   `0x8008E098..0x8008E0BC` pair B; `0x8008E0E4..0x8008E1B8` three 64-word
   clears at `+0xB0/+0x1B0/+0x2B0`; `0x8008E1BC..0x8008E1FC` per-id count
   pass; `0x8008E200..0x8008E2F4` bucket pointer/index build with `count<<4`.
9. `0x8008EAF0` `section5b_entry_by_index` src/game_data/cd_file.rs -
   `0x8008EAF0` count `+0xA4`, `0x8008EAFC` `mulli 0x14`, `0x8008EB00`
   base `+0x34`, `0x8008EB0C` zero return.
10. `0x800BB780` `course_manager_set_course` src/game_data/info.rs -
    `0x800BB79C..0x800BB7B0` mode bit `0x10` and `+0x380` store;
    `0x800BB7B8..0x800BB7F8` word/byte copies to `0x80315B90`;
    `0x800BB7FC..0x800BB834` mode `0x26` remap (`0x800E0380`,
    `0x800CE250`, `0x802F0D28`, bytes `+0xE`/`+0xF`); `0x800BB838..0x800BB83C`
    load; `0x800BB850..0x800BB85C` `((byte6&0xF)<<8)|byte5` scene argument.
11. `0x800BB8F0` `course_manager_load_course` src/game_data/info.rs -
    `0x800BB910..0x800BB9C8` the fifteen `COURSE_STATE` copies;
    `0x800BB9D0..0x800BBA70` the two-iteration id/order loop (four tables,
    `(-x|x)` boolean, `+0x48`/`+0x58`/`+0x68`/`+0x6C`/`+0x7C`/`+0x8C`);
    `0x800BBA84..0x800BBA90` `r13-0x59C0`; `0x800BBAA0..0x800BBAAC`
    `+0x60/+0x64/+0x68/+0x6C` clears; `0x800BBAB8` `0x8008EE00`;
    `0x800BBAC4..0x800BBAF0` ordinary-mode `+0xAF4`; `0x800BBAF4..0x800BBB3C`
    actor setup with `4` or `+0x20+i*4`; `0x800BBB40..0x800BBB50` the two
    `r13-0x5507/-0x54FF` flag copies.
12. `0x800B2F10` `fn_800b2f10` src/framework/game_com.rs - `0x800B2F28`
    record `r13-0x573C`, `0x800B2F2C` `0x80161490`, `0x800B2F30 fmuls`
    (single-precision product; Rust rounds through `f32` once).
13. `0x800B4650` `fn_800b4650` src/framework/game_com.rs - `0x800B4674..0x800B4688`
    memset 100 + prefix `r13-0x7B28`; mode `3` -> `r13-0x7B18` at
    `0x800B46B8..0x800B46C4`, mode `4` -> `r13-0x7B10` at
    `0x800B46CC..0x800B46D8`, else -> `r13-0x7B20` at `0x800B46A4..0x800B46B0`;
    final append at `0x800B46DC..0x800B46E8`.

Save / reset controller:

14. `0x801084E0` `fn_801084e0` src/game_data/reset.rs - `0x801084F8/0x80108500`
    blocked/idle calls; `0x80108504..0x80108598` four-way ladder;
    `0x8010859C..0x801085D4` pending transition with PMF `0x802DCBFC` and
    `r12 = 0x802F4A38 + pending*12`; `0x801085D8` `0x80108D80`;
    `0x801085E0..0x801085FC` second PMF (`0x802F4A80`); `0x80108600..0x8010863C`
    callback flags and five byte clears.
15. `0x801083D0` `fn_801083d0` src/game_data/reset.rs - `0x801083E4`
    `0x80108C60`, `0x801083E8..0x801083F8` `this+0x38` indirect call,
    `0x801083FC..0x80108400` `0x80108CF0(this)`.
16. `0x80108470` `fn_80108470` src/game_data/reset.rs - `0x80108484..0x8010848C`
    `r13-0x53E8` + `0x80107860`, `0x80108490` zero/non-zero arms,
    `0x80108494..0x8010849C` `fn_80108670(this,2)`, `0x801084A4..0x801084B4`
    `+0x2C` test and `fn_801086b0`.
17. `0x801086F0` `fn_801086f0` src/game_data/reset.rs - `0x801086F8`
    `r4 = r13-0x64A8`, `0x80108708` empty `0x801084D0`, `0x80108710`
    `+0x14 = 5`.
18. `0x80108D00` `fn_80108d00` src/game_data/reset.rs - `0x80108D1C..0x80108D24`
    `r13-0x5658` + `i*4+4`, `0x80108D28` `0x800DC9A0`, loop
    `0x80108D2C..0x80108D38`.
19. `0x80108EA0` `fn_80108ea0` src/game_data/reset.rs - `0x80108EA0`
    `r13-0x56C8`, `0x80108EA8..0x80108ED4` `+0x74 == 0` and `+0x78 in {1,5}`,
    `0x80108EDC..0x80108EE4` boolean fold.
20. `0x80108D80` `fn_80108d80` src/game_data/reset.rs - `0x80108D9C` guard,
    `0x80108DA8..0x80108DC8` forced (`+0x30` or `0x800E0430`),
    `0x80108DD0..0x80108DE4` veto, `0x80108DE8..0x80108E04` second
    (`+0x3E` + `0x80108EF0`), `0x80108E18..0x80108E50` child
    `0x802BB0E0`/slot `+0x14`/hook `+0x34`/clear `+0x2F`.
21. `0x80108E80` `fn_80108e80` src/game_data/reset.rs - `0x80108E80..0x80108E84`
    clear `+0x2F` and load child, `0x80108E90..0x80108E9C` vtable slot `+8`
    tail call with `r4=1`.
22. `0x80108C60` `fn_80108c60` src/game_data/reset.rs - `0x80108C78..0x80108C84`
    setup calls, `0x80108C88..0x80108CAC` current/saved/previous compare and
    conditional `0x801B5490`/`0x801C3760`, `0x80108CB0..0x80108CCC`
    restores (`0x801B1180(saved)`, `0x801C51B0(0)`).

HBM / fade / load machine:

23. `0x80109350` `fn_80109350` src/framework/hbm.rs - `0x8010936C` arg store,
    `0x80109370..0x8010939C` six `0x8008F140(this+4,+0x18,+0x2C,+0x40,+0x54,+0x68)`,
    `0x801093A0..0x801093F4` zero/`8`/`1.0f` field stores,
    `0x801093F8..0x80109410` `0x80109950`/`0x80109A40`/memset `+0x120,0,0xB0`,
    `0x80109414..0x80109440` five name setters, `0x80109444..0x80109458`
    `0x802B9270(0x18700,arg,0x20)` stored at `+0x84`.
24. `0x80109480` `fn_80109480` src/framework/hbm.rs - `0x80109498..0x801094B8`
    handle A (`+0xA0`, `this+4`, name `+0x88`), `0x801094BC..0x801094D8`
    B (`+0xA4`, `this+0x18`, `+0x8C`), `0x801094E0..0x801094FC`
    C (`+0xA8`, `this+0x2C`, `+0x90`), `0x80109504..0x8010952C`
    D (`+0xAC`, `this+0x40`, `+0x94`) plus `+0xC8 = this+0x44`,
    `0x80109530..0x80109570` `+0x7C` builder (`0x8023A010`, `0x8023ECE0`),
    `0x80109574..0x80109594` E (`+0x80`, `this+0x68`, `+0x9C`),
    `0x80109598..0x801095E4` six-handle ready test,
    `0x801095F0..0x80109634` `0x80174E10`/`0x801750E0`/`0x80174FD0`/
    `0x801750A0`/`0x80175040(r13-0x53D8..DA)`/`+0x1D0=1`.
25. `0x80109660` `fn_80109660` src/framework/hbm.rs - `0x80109674..0x80109680`
    state 3; `0x80109684..0x801096E4` state 1 (`0x8010A0F0`, `0x80109C00`,
    `flags == 0` or `flags & 0xD == 0`); `0x801096E8..0x80109710` state 2
    (`0x80107850(r13-0x53E8) == 0`, `0x80109B20`, `0x80109D10`);
    `0x80109714..0x80109718` always `0x80109EC0`.
26. `0x80109950` `fn_80109950` src/framework/hbm.rs -
    `0x80109950..0x801099A0` memset/alloc `(0x80000,tag,4)`;
    `0x801099A8..0x801099E4` handle/`0x80000`/callback clears/`1.0f` stores;
    `0x801099E8..0x80109A1C` region index `r13-0x4778`, table `0x803504E0`,
    `mulli 0xC`, two `2^52` pairs and `fdivs`; `0x80109A20` `+0xD4`.
27. `0x80109A50` `fn_80109a50` src/framework/hbm.rs - `0x80109A68..0x80109A88`
    bank byte and `bank*5` address (`bank<<2 + bank + 0x802F4AC8`);
    `0x80109A90..0x80109AA4` `0x802E16E8(0x80374950,0x20,0x802F4B00,4,..)`;
    `0x80109AA8..0x80109AAC` `+0x88 = 0x80374950`.
28. `0x80109B20` `fn_80109b20` src/framework/hbm.rs - `0x80109B54..0x80109B68`
    `0x801E0F40` + state `2 -> 0`; `0x80109B7C..0x80109B88` handle `-1`;
    `0x80109B8C..0x80109BD0` slot, `+0xB18`, `+0x18` vs `base+0x120`,
    `+0x76` sign and `+0x38`/`+0x3C` copies; `0x80109BD4..0x80109BE4` loop.
29. `0x80109C00` `fn_80109c00` src/framework/hbm.rs - `0x80109C2C..0x80109C40`
    table slot + vtable `+0x20` call with `0x8000`; `0x80109C44..0x80109C50`
    accepted flag/break; `0x80109C54..0x80109C60` four-entry loop.
30. `0x80109D10` `fn_80109d10` src/framework/hbm.rs - `0x80109D28..0x80109D38`
    poll and negative exit; `0x80109D3C..0x80109D70` tricky `+0x1D4` arm;
    `0x80109D78..0x80109D94` progress 0 (`+0x1E8`); `0x80109D98..0x80109DC0`
    progress 1 (`0x80108380`, `+0x1EC`); `0x80109DC4..0x80109E18`
    progress 2 (`0x80108390`, `+0x1EC`, `r13-0x6F4E`, `r13-0x5340 +0xFC +0x209`);
    `0x80109E1C..0x80109E4C` four releases/`0x801092A0`/`0x8016F640(+0x1F0)`/
    `+0x1D0=1`.
31. `0x80109EC0` `fn_80109ec0` src/framework/hbm.rs - `0x80109EE0..0x80109F28`
    elapsed/(bus clock/4000) and the `2^52` integer-to-float pair;
    `0x80109F3C..0x80109F78` below 250; `0x80109F7C..0x80109F90` 250..1250;
    `0x80109F94..0x80109FDC` 1250..1500 (the `1.0 - 0.004*(t-1250)` reload of
    `f3` is at `0x80109FA8`); `0x80109FE0..0x80109FF0` finish + `0x8010A010`.
32. `0x8010A0F0` `fn_8010a0f0` src/framework/hbm.rs - `0x8010A108..0x8010A13C`
    `+0x74 == 0` and `+0x78 in {1,5}`; `0x8010A140..0x8010A160` bit `0x1`;
    `0x8010A164..0x8010A18C` `0x80107850` -> bit `0x2`;
    `0x8010A190..0x8010A208` the two `{1,5}` tests -> bit `0x4`;
    `0x8010A20C..0x8010A248` manager slot `+0x10` -> bit `0x10`;
    `0x8010A24C..0x8010A2A4` mode `6`/`7` -> bit `0x80`.

Note: `0x80109780` was already settled by lane T and was not re-recorded
here.
