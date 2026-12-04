# Lane S - `src/ui/menu.rs` / `src/ui/hud.rs` (main.dol)

Scope: `# Confidence: medium` bodies not already settled by lane F.
Listing: `work/dol/main.elf`. Verification: `cargo check --lib` -> 0 errors,
24 warnings (baseline). No files outside the two assigned sources were edited.

Counts: 4 bodies FIXED, 25 bodies decoded CORRECT, 1 NOTE outside assignment.

## FIXED

### 0x8017D1D0 `dialog_begin_dismiss` (menu.rs)
Verdict: FIXED. The `+0x458` word is converted with the signed
`xoris 0x8000` + `2^52 + 2^31` idiom, not as an unsigned `u32`:
- 0x8017D334 `lwz r3,0x458(r31)`, 0x8017D344 `xoris r3,r3,0x8000`,
  0x8017D34C `lfd f1,0x5dc0(r4)` (bytes at 0x802F5DC0 are
  `43 30 00 00 80 00 00 00` = `2^52 + 2^31`), 0x8017D368 `fsubs f0,f0,f1`.
- The stored value is that single: 0x8017D374 `stfs f0,0x79c(r31)`.
- The callback argument is `fctiwz f0,f0` then `lwz r4,0xc(r1)`:
  0x8017D384..0x8017D398.
Rust read the word as `u32`/`f64` and converted the `f64` back to `i32`
(saturating for negative-`i32` bit patterns). Now `read_word(..) as i32`,
stored with `as f32`, callback `numeric as u32`.

### 0x801769B0 `fn_801769b0` (menu.rs) - two state arms
Verdict: FIXED. The two progress arms treat `+0x79C` as an integer and divide
in `f64`; the listing loads it with `lfs` and divides with `fdivs`.

State 0x10:
- 0x80177C34 `lfs f0,0xc(r31)`, 0x80177C38 `lfs f1,0x4(r31)`,
  0x80177C40 `fsubs f1,f1,f0`.
- 0x80177C44 `lfs f0,0x79c(r28)`, 0x80177C4C `fdivs f30,f1,f0` (single).
- 0x80177C60 `lfs f0,0x328(r30)`, 0x80177C64 `fmuls f0,f0,f30`,
  0x80177C68 `fctiwz f0,f0`, 0x80177C74 `rlwinm r3,r3,0,16,31`.
Rust read `+0x79C` with `read_i32(..) as f32` and multiplied the constant in
`f64`. Now `read_f32(menu + 0x79C)`, single `f32` product, `progress as f64`
only for the `0x80174CC0` call.

State 0x13 (else arm):
- 0x801782B8 `lwz r4,0x454`, 0x801782BC `lwz r3,0x458`,
  0x801782C4 `subf r3,r4,r3` (signed difference).
- 0x801782CC `xoris r3,r3,0x8000`, 0x801782D4 `lfs f0,0x79c(r28)`,
  0x801782E0 `fsubs f1,f1,f2`, 0x801782E4 `fdivs f30,f1,f0`.
- 0x801782F8 `lfs f0,0x328(r30)`, 0x801782FC `fmuls f0,f0,f30`,
  0x80178300 `fctiwz f0,f0`.
Rust formed the difference as `u32` (so a negative difference became ~2^32),
read `+0x79C` as `i32`, and multiplied in `f64`. Now the difference is `i32`,
the divisor is `read_f32`, and the product is `f32`.
(`r30` is `0x802F5AB0` from 0x801769E0/0x801769F8; `+0x310` is 0x802F5DC0 and
`+0x328` is 0x802F5DD8.)

### `scroll_progress` helper (menu.rs) - four inlined loops
Verdict: FIXED. The helper divided the index in `f64` and cast the result to
`f32`; the listing converts the word with the signed `2^52 + 2^31` idiom and
divides with `fdivs`:
- 0x801795D4 `lis r31,0x802f`, 0x801795D8 `addi r31,r31,0x5ab0`.
- 0x801799E0 `lfd f31,0x310(r31)` (= `2^52 + 2^31`),
  0x801799E8 `lfs f30,0x30c(r31)` (= 0x802F5DBC).
- 0x801799F0 `lwz r0,0x84(r30)`, 0x801799F8 `xoris r0,r0,0x8000`,
  0x801799FC `stw r0,0xc(r1)`, 0x80179A00 `lfd f0,0x8(r1)`,
  0x80179A04 `fsubs f0,f0,f31`, 0x80179A08 `fdivs f1,f0,f30`.
The same sequence is repeated at 0x80179A64..0x80179A8C,
0x80179CC0..0x80179CE8 and 0x80179D44..0x80179D6C. Rust now computes
`value as i32 as f32 / read_f32(DAT_802F5DBC)`.

### 0x8002F870 `fn_8002f870` (hud.rs)
Verdict: FIXED. The cooldown index is a sign-extended class byte doubled with
only the least-significant bit cleared:
- 0x8002F8E0 `lbz r0,0x0(r3)`, 0x8002F8E4 `extsb r0,r0`,
  0x8002F8E8 `rlwinm r0,r0,1,0,30`.
`rlwinm` `MB=0,ME=30` keeps bits 0..30, i.e. clears the LSB; the mask is
`0xFFFFFFFE`. Rust used `0x7FFF_FFFE`, which also clears the sign bit, so a
negative class byte produced a different `+0x504` slot. Now `0xFFFF_FFFE`
(0x8002F8EC `add r3,r29,r0`, 0x8002F8F0 `sth r31,0x504(r3)`).

## CORRECT (decoded, no change)

menu.rs:
- 0x8017CFE0 `menu_set_button_layout`: bool at 0x8017CFE0..0x8017CFEC,
  bit 26 set/clear 0x8017CFF4/0x8017CFF8, byte 0x8017CFFC; nonzero loads
  `lfs +0x34/+0x38` and stores 0x8017D018..0x8017D024; `+0x20` test
  0x8017D02C..0x8017D03C; constant path 0x8017D08C..
- 0x8017E210 `dialog_node_construct`: vtable `0x8032B080` at
  0x8017E228/0x8017E238, stores 0x8017E234..0x8017E24C.
- 0x8017CCA0 `menu_confirm_pending`: entry loop 0x8017CCD0..0x8017CD20,
  pane `+0x2C0` 0x8017CD24..0x8017CD3C, slot8 0x8017CD54..0x8017CD90,
  slot9/table scans 0x8017CD94..0x8017CE58 and 0x8017CE60..0x8017CEF0.
- 0x8017D700 `dialog_panel_construct`: `lfs 0x5e28` at 0x8017D708, `stw`
  zeroes 0x8017D714..0x8017D71C, `stfs` 0x8017D720, vtable 0x8017D724,
  `stw`/`sth` 0x8017D728..0x8017D730.
- 0x8017DFE0 `dialog_find_named_entry`: iterator setup 0x8017DFE8..0x8017E014,
  node branches 0x8017E020..0x8017E058, recursion operand 0x8017E038..0x8017E040,
  `strcmp` arm 0x8017E060..0x8017E078, teardown 0x8017E090.
- 0x80174240 `fn_80174240`: guard 0x80174254, handle calls
  0x80174270..0x8017429C, record stores 0x801742A0..0x801742BC.
- 0x80174F60 `fn_80174f60`: getter 0x80174F74, `0x801769B0` 0x80174F7C,
  second getter 0x80174F80, `0x8017CFC0` 0x80174F84.
- 0x80174E10 `fn_80174e10`: mode 0x80174E1C..0x80174E4C, `0x801D4380`
  0x80174E58..0x80174E64, viewport copy/publish 0x80174E68..0x80174E84,
  mode 1/2 stores 0x80174ECC..0x80174F04, boot calls 0x80174F08..0x80174F14.
- 0x80174F30 `fn_80174f30`: `[0x8032A300]` load 0x80174F38/0x80174F40,
  `0x801AB1C0` 0x80174F44, getter + `0x80175F70` 0x80174F48/0x80174F4C.
- 0x801707E0 `fn_801707e0`: `r7=8`/save `r31=r6`/`r6=8` 0x801707E8..0x801707F8,
  `0x80170670` 0x80170804, `[this+0x24]=value` 0x80170808.
- 0x801704D0 `fn_801704d0`: argument map 0x801704E8..0x80170508, allocator
  mode 0x80170514..0x80170520, lock/alloc 0x80170524..0x8017053C, record
  stores 0x8017054C..0x80170570, `memset`/`memcpy`/link 0x80170574..0x80170594.
- 0x80172370 `fn_80172370`: clear 0x80172378, payload `+0x10` 0x8017237C/0x80172384,
  vtable slot 0x5C 0x80172380/0x80172388, tail `bcctr` 0x80172390.
- 0x80172910 `fn_80172910`: pane guard 0x80172940/0x8017294C, slot `0x50`
  0x80172958..0x80172964, matrix `0x801C07A0` 0x8017297C..0x80172988, point
  0x8017298C..0x801729AC, bounds `0x80183960` 0x801729B0..0x801729BC, four
  `fcmpo`/`cror` tests 0x801729C0..0x80172A04.
- 0x80172BE0 `fn_80172be0`: five unrolled enabled tests 0x80172BF0..0x80172C74,
  getters `0x80172CE0`/`0x80172CF0` 0x80172C90/0x80172CAC, second getter
  0x80172CC4 and recursion 0x80172CC8.
- 0x80173E40 `fn_80173e40`: guard 0x80173E54, timer init 0x80173E64/0x80173E68,
  period magic 0x80173E70..0x80173EBC (bus/500000, `*0x65B9AB/8000`), arg
  order 0x80173E98..0x80173EC0, four-record loop 0x80173EC4..0x80173EF8.
- 0x80178A20 `fn_80178a20`: split 0x80178A44/0x80178A4C, channel test
  0x80178A50..0x80178A5C, widget probe 0x80178A60..0x80178A74, timer id
  0x80178A78..0x80178A8C, tick magic 0x80178AA0..0x80178ACC, callback
  0x80178AD4.
- 0x80178B40 `fn_80178b40`: menu load 0x80178B5C, selector 0x80178B60/0x80178B68,
  immediate/deferred queries 0x80178B74..0x80178B9C, timer rearm
  0x80178BA8..0x80178BEC.
- 0x8017DA20 `fn_8017da20`: document/table/count 0x8017DA48..0x8017DA50,
  loop bound 0x8017DAA8..0x8017DAB8, record/index 0x8017DA58..0x8017DA60,
  name test 0x8017DA70..0x8017DA78, slot stores 0x8017DA80..0x8017DA98,
  `0x80183500` 0x8017DAA0.
- 0x8017DCC0 `fn_8017dcc0`: chunk/table 0x8017DCEC..0x8017DD18, tag switch
  0x8017DD34..0x8017DD58, RLMC 0x8017DD5C..0x8017DDD0, RLTS
  0x8017DDE8..0x8017DE48, RLTP 0x8017DE60..0x8017DEC4, RLIM
  0x8017DEE0..0x8017DF3C. (The listing compares only the tag low half via
  `addis r0,r3,0xadb4`; the four known low halves are unique, so the Rust
  full-word match is equivalent for real data.)
- `arm_option_page` helper: state-5 tail 0x80177104..0x801771B8; `5`,
  `+0x1C`, `+0x9C`, `0x80178C10` `0x801F3630`, `+0x20C`, `+0x92/+0x93`, four
  `+0x44` stores, `0x801F3840` at 0x8017715C..0x80177170, timer id 0 and
  callback 0x80178B40 0x80177174..0x801771B8.

hud.rs:
- 0x8002FD50 `fn_8002fd50`: latch 0x8002FD70..0x8002FD88, point
  0x8002FD8C..0x8002FDB0, side `0x3E8` 0x8002FDB4..0x8002FDD8, handle
  0x8002FDDC/0x8002FDE0, class byte 0x8002FDE4..0x8002FE00, `0x800E20A0`
  0x8002FE0C..0x8002FE20, `+0x140` 0x8002FE24..0x8002FE38.
- 0x8002FBE0 `fn_8002fbe0`: point 0x8002FC20..0x8002FC44, class byte
  0x8002FC48..0x8002FC68, `+0x134` apply/clamp 0x8002FC70..0x8002FC98,
  handle 0x8002FC9C..0x8002FCA4, second class probe 0x8002FCA8..0x8002FCDC,
  sound arm 0x8002FCE8..0x8002FD08, `+0x140` 0x8002FD0C..0x8002FD20.
- 0x80033DA0 `fn_80033da0`: contact/manager 0x80033DC0/0x80033DC4, class
  0x80033DC8..0x80033DE4, handle 0x80033DE8, `0x800E20A0`
  0x80033DEC..0x80033E04, virtuals 0x80033E08..0x80033E60.
- 0x80033C50 `fn_80033c50`: `+0xAC` store 0x80033C70/0x80033C74, first class
  0x80033C78..0x80033C98, manager 0x80033C9C/0x80033CA0, second class
  0x80033CA4..0x80033CB8, handle/`0x800E20A0` 0x80033CBC..0x80033CD8,
  virtuals 0x80033CDC..0x80033D14.
- 0x800392F0 `fn_800392f0`: `+0x2DC` guard 0x8003930C..0x80039320,
  speed/add 0x80039324..0x80039338, `fabs`/`frsp`/`fcmpo` clamp
  0x80039340..0x80039354, dispatch 0x80039358..0x80039374, global store
  0x80039378..0x80039380.

## NOTE (outside assignment, not edited)
- `fn_8003a5d0` (0x8003A5D0, `high`) has the same mask bug as the fixed
  `fn_8002f870`: 0x8003A71C `rlwinm r0,r0,1,0,30` (mask `0xFFFFFFFE`) but
  hud.rs:23973 uses `0x7FFF_FFFE`. Left untouched because it is a `high`
  body outside this lane's list.
