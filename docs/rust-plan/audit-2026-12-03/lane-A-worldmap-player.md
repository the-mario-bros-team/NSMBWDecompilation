# Lane A audit: `# Confidence: medium` bodies in `src/world_map/player.rs` and `src/world_map/sub_player.rs`

Scope: listing-only correctness audit of 39 medium-confidence bodies. Every body below
was decoded from the shipped image with `tools/disasm-ppc.js`, whole-body
(`STOP=0`), and compared instruction by instruction with the Rust. Only listing-proven
differences were changed. `cargo check --lib` finishes with 0 errors and 24 warnings
(the baseline).

ELF: `work/rels/elf/d_basesNP.elf` for all bodies (both files are REL `d_basesNP`).

## FIXED

### 0x807986B0 - `fn_807986b0` (player.rs)
Verdict: FIXED. The timer store is a sign-extended halfword, not a word.
- `0x807986CC lha r0,0xb8(r5)` with `r5 = 0x8031D39C` (built by `0x807986B8 lis 0x8032`,
  `0x807986C0 addi -11364`) reads **s16** at `0x8031D454`; `0x807986D4 stw r0,0x2b4(r3)`.
- The body read `read_u32(0x8031_D454)`, so the high halfword leaked into `+0x2B4`.
- Now `read_u16(0x8031_D454) as i16 as i32 as u32`.

### 0x807987E0 - `fn_807987e0` (player.rs)
Verdict: FIXED. Same store, same cause.
- `0x8079880C lha r0,0xb8(r4)` (`r4 = 0x8031D39C`) then `0x80798814 stw r0,0x2b4(r3)`.
- Now `read_u16(0x8031_D454) as i16 as i32 as u32`.

### 0x80780E20 - `fn_80780e20` (sub_player.rs)
Verdict: FIXED. The two `+0x310` scale arms were swapped.
- Level query `0x800F57A0`: `0x80780E88`; `0x80780E8C cmpi r3,0`;
  `0x80780E90 bc 12,2` jumps to `0x80780EA0` when the result is **zero**.
- `level == 0` path `0x80780E94 lfs r0,0x1c8(r29)` where `r29 = 0x807CF608`, i.e.
  `0x807CF7D0 = 0.95f`, stored at `+0x310` by `0x80780E98`.
- `level != 0` path `0x80780EA0 lfs r0,0x94(r29)` = `0x807CF69C = 1.0f`,
  stored by `0x80780EA4`.
- Rust had `level == 0 -> 1.0`, `else -> 0.95`. Swapped.

### 0x807816B0 - `fn_807816b0` (sub_player.rs)
Verdict: FIXED. The angle quantisation evaluated the factors in a different order.
- `0x80781724 fmuls f4,f2,f4` computes `angle_rate * index`.
- `0x8078173C fdivs f8,f4,f2` divides by `(count - 1)` **first**.
- `0x80781754 fmuls f1,f1,f8` multiplies by `32767.0` (`0x807CF7F8`, loaded at
  `0x80781710`), then `0x80781764 fdivs f0,f1,f0` divides by `180.0`
  (`0x807CF7F0`, loaded at `0x80781718`).
- The body multiplied by 32767 before dividing by `(count - 1)`; rounding could
  change the `fctiwz` result (`0x80781770`). Now
  `(angle_rate * index) / (count - 1) * 32767.0 / 180.0`.

### 0x80798F10 - `fn_80798f10` (player.rs)
Verdict: FIXED. The body returned the pose record but the original returns the index.
- `0x80798F48 mr r31,r3` saves the `0x80775030` result in `r31` (index);
  `0x80798F54 lwz r28,0x298(r4)` is the **pose** in `r28`.
- Epilogue `0x807991E0 mr r3,r31` returns the **index**; `r28` is never moved to `r3`.
- The body ended with `pose`; now returns `index`.

## CORRECT (decoded, no listing-proven difference)

### player.rs
- `0x80798510 fn_80798510`: `0x80798524` id `0x282`, `0x80798548/64` effect vector,
  `0x8079857C lha r6,0x1e(r4)` (`0x8031D3BA`), `0x80798590` effect call.
- `0x80798C30 fn_80798c30`: `0x80798C58` `(this,flag)` call, `0x80798C60/70`
  `index*0x3F08 + 0x5C7F4`, `0x80798C8C lwz r3,0x4470(r3)` dereference.
- `0x80798D40 fn_80798d40`: `0x80798D48 cmpli ...,1` unsigned `slot <= 1`,
  `0x80798D80/90` remaps `0x15/0x16`, `0x80798DFC sth` result.
- `0x8079E4E0 fn_8079e4e0`: `0x8079E4F4` guard call, `0x8079E510/524` four effect
  args, `0x8079E528/530` vtable `+0x60` slot `0x68`.
- `0x8079F2C0 fn_8079f2c0`: `0x8079F2D8` call, `0x8079F2E8/2F4` pane `0x10` write.
- `0x8079F320 fn_8079f320`: `0x8079F344/34C` mode 5, `0x8079F358/35C` mode 6,
  `0x8079F368 fcmpo` + `0x8079F36C bc 4,1` (zero only when `+0xB0 > pos+4`).
- `0x8079A350 fn_8079a350`: `0x8079A374` name probe, `0x8079A384` null exit,
  `0x8079A3B4` compare, `0x8079A3C0 cntlzw` equality result.
- `0x8079A3E0 fn_8079a3e0`: `0x8079A3EC/400/40C` triple equality, `0x8079A424/42C`
  state 5/6, `0x8079A440..4A4` six axis tests.
- `0x8079A690 fn_8079a690`: `0x8079A6B4` `0x800FC370`, `0x8079A710/714 lbz/extsb`,
  `0x8079A718` `-0x31`, `0x8079A720 cntlzw`.
- `0x8079A750 fn_8079a750`: `0x8079A76C` event call, `0x8079A770` `-1` guard,
  `0x8079A7AC/7B0/7B4` `neg/or/rlwinm` `!= 0`.
- `0x8079A870 fn_8079a870`: `0x8079A898` table `0x807D01C8..0x1D0`,
  `0x8079A8B8` three `0x8079A930` calls, `0x8079A8E0/8F0` `0x20000000/0x40000000`,
  `0x8079A8F8/900` `+0x234`.
- `0x8079A930 fn_8079a930`: `0x8079A960` bit, `0x8079A9A4` node gate,
  `0x8079AAB8` walk, `0x8079AB24/34` set, `0x8079AB84..943` clear.
- `0x80795AA0 fn_80795aa0`: `0x80795ACC` probe, `0x80795AD8..F0` handler table,
  `0x80795B00` vtable slot `+0x60`, `0x80795BFC frsp` before the three `+0x2E4`
  stores. (The probe tail `0x8079B110` forwards `r3`, but `0x800F6D60` overwrites
  `r3` at `0x800F6D7C`, so `call0_ret` is safe.)
- `0x80795C40 fn_80795c40`: `0x80795C5C/60` table `0x8031D3C0 + char*12`,
  `0x80795C70/74/78` three floats, `0x80795CC0..CD8 lha/sth` halfword rotation.
- `0x807970A0 fn_807970a0`: `0x807970AC..C4` signed halfword differences,
  `0x807970D0/E8/100` `divw ...,r9` with `r9 = 0`, stores `0x807970FC/100/110`.
- `0x807980F0 fn_807980f0`: `0x80798124..178` mask triple, `0x807981AC` gate,
  `0x8079820C..50` stores/flags, `0x80798260` pose call.
- `0x80799340 fn_80799340`: `0x8079937C/488` two resolvers, `0x807993B4/3E4`
  reversed `0x800F3330` argument orders, `0x80799418..24` angle gate.
- `0x8079AE00 fn_8079ae00`: `0x8079AE48` `0x100` gate, `0x8079AEA4/AAC`
  `0x800F56B0/9970`, `0x8079AED4` mask, `0x8079AF20..44` weight arms.
- `0x80795D00 fn_80795d00`: `0x80795D2C/38` kind, `0x80795D68..E28` six factories,
  `0x80795E68..8C` label block, `0x80795EA8..FB4` panel states.
- `0x8079BF00 fn_8079bf00`: `0x8079BF80/BFF0` layer gates, `0x8079BFAC/B1C`
  `cntlzw` zero tests, `0x8079C08C..C130` 192-slot scan.

### sub_player.rs
- `0x807812E0 fn_807812e0`: `0x807812F4` `0x80780A40`, `0x80781300` `0x80781380`,
  `0x80781308/1C` float at `0x807CF63C + index*4`.
- `0x80781330 fn_80781330`: `0x80781344/50`, `0x80781358/64 lhax` at
  `0x807CF628 + index*2`.
- `0x80781380 fn_80781380`: `0x80781394` thunk `0x80100940`, `0x807813A8..D4`
  three-entry table. UNSURE only for modes above 3: the original indexes the
  3-word stack copy out of bounds at `0x807813D0 lwzx`; the body maps that to 0.
  No safe listing-equivalent exists without reading guest stack leftovers.
- `0x8077E570 fn_8077e570`: `0x8077E594` selector, `0x8077E5AC fsubs`,
  `0x8077E5C0/5C4` model vtable `+0x84`.
- `0x8077E5E0 fn_8077e5e0`: `0x8077E62C` slot `+0x5C` with `f1/f2/f3`,
  `0x8077E648 fsubs`, `0x8077E668` `+0x2F8 = 0`.
- `0x8077E6D0 fn_8077e6d0`: `0x8077E6F8` latch, `0x8077E718` branch,
  `0x8077E728` `0x80780010`.
- `0x8077E760 fn_8077e760`: `0x8077E784` `(members-1)*8`, `0x8077E7C4/7D4`
  rebind, `0x8077E7F8..E85C` selector arms.
- `0x8077C670 fn_8077c670`: `0x8077C690` countdown, `0x8077C6C4 bcctr` jump table,
  `0x8077C8B0..C9C8` states 9/11 including the unsigned `2^52` ladder
  (`0x8077C8E0 lhz`, `0x8077C8EC stw`, `0x8077C8F4 lfd`, `0x8077C8FC fsubs`),
  `0x8077C9CC` common vtable `+0x64` tail.
- `0x807805C0 fn_807805c0`: `0x807805CC` range test, `0x807805F0/614` `fmuls`,
  `0x80780640/60` the two 0.95 comparison constants.
- `0x807806B0 fn_807806b0`: `0x807806E8/710` anchors, `0x80780738..750` anim 0x15,
  `0x80780764..780` anim 0x16, `0x8078079C..B4` second-minus-first.
- `0x8077CD80 fn_8077cd80`: `0x8077CDC0..DC` stores, `0x8077CDE0` slot-4 selector,
  `0x8077CDF4` spawn. `0x8077CDF8/DFC` count-1.
- `0x8077CE20 fn_8077ce20`: `0x8077CE34/CE54` predicate slot `+0x64`,
  `0x8077CE70` countdown, `0x8077CE7C/84` step slot `+0x6C`.
- `0x8077CF60 fn_8077cf60`: `0x8077CF74` guard, `0x8077CFAC` effect,
  `0x8077CFB8..DC` scale copies.
- `0x8077CFE0 fn_8077cfe0`: `0x8077D004..0C` members*15, `0x8077D01C` anchor,
  `0x8077D0A8/0C0` mode, `0x8077D144` creation call.
- `0x8077D170 fn_8077d170`: `0x8077D188` countdown, `0x8077D1B4` sample,
  `0x8077D1C8` apply, `0x8077D1D0/1DCC` tail.
- `0x8077D340 fn_8077d340`: `0x8077D36C` counter, `0x8077D3F0..400` mode-6 effect,
  `0x8077D49C/4A0` state guard, `0x8077D520..52C` tail.
- `0x8077D680 fn_8077d680`: `0x8077D6A4` gate, `0x8077D6D4/6F0` sounds,
  `0x8077D70C..D0` record, `0x8077D760/768` effect, `0x8077D784` `+0x2C0`.
- `0x80780D00 fn_80780d00`: `0x80780D50` type table, `0x80780D88` threshold,
  `0x80780DE0/DE4` effect `f2 = f3 = source+0x18`.
- `0x80780A90 fn_80780a90`: `0x80780AC8/ADC/0AF0` three distances,
  `0x80780B0C..B18` count-1 test, `0x80780B30..B50` selection.
- `0x80781B60 fn_80781b60`: `0x80781B88` mode, `0x80781BA8/1BBC` and
  `0x80781BE4/1BF8` the `0x7FFF`/`0x3FFF` arms.
- `0x8077EDE0 fn_8077ede0`: `0x8077EE1C/20` `0x80780D00` args, `0x8077EE44/68`
  two sounds.
- `0x8077F0C0 fn_8077f0c0`: `0x8077F0DC` record, `0x8077F0F8` target,
  `0x8077F124` `+0x2B8 = 10`.
- `0x8077F270 fn_8077f270`: `0x8077F29C..2A0` height, `0x8077F2D0` effect,
  `0x8077F2F8` sound, `0x8077F2FC` state 9.
- `0x8077F910 fn_8077f910`: `0x8077F93C/940` slots, `0x8077F974` gate,
  `0x8077F994..9C8`, stores `0x8077F9D4..E8`.
- `0x8077DC80 fn_8077dc80`: `0x8077DCAC` short path, `0x8077DD00..28` gate,
  `0x8077DD2C..40` dispatch, `0x8077DDB4..DE1C` mode-2 block,
  `0x8077DE38..E70` submit, `0x8077DEC8..DF20` loop sound,
  `0x8077DFA0..DB4` transform, `0x8077DFE8` model call.

## Notes / not changed
- `fn_80781380` modes above 3 read past the three-entry table in the original
  (`0x807813D0 lwzx`); mapping them to 0 is a deliberate host-safe choice, not a
  listing-proven equivalent. Marked UNSURE only for that out-of-range case.
- `fn_8077ce20` reloads the vtable before each slot in the original
  (`0x8077CE34`, `0x8077CE7C`); the body caches `*(this+0x60)` once. Same value
  in every shipped path, so no listing-proven behavioural difference.
- `fn_8077dc80` dispatch uses the documented `0x802DCBFC` `index < 0` reduction;
  the eight descriptors at `0x807CF6C8` carry `-1`, so `handler(this, state*12)`
  matches `0x8077DD2C..40`.

## Verify
`cargo check --lib`: 0 errors, 24 warnings (baseline).
