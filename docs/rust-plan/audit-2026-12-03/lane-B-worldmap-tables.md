# Lane B - world-map tables / course select (d_basesNP)

Scope: `# Confidence: medium` bodies in `src/world_map/killer_bullet.rs`,
`src/world_map/killer.rs`, `src/world_map/map.rs`, `src/world_map/island.rs`,
`src/world_map/multi_course_select.rs`,
`src/world_map/multi_course_select_contents.rs`.
ELF: `work/rels/elf/d_basesNP.elf` (main.dol bodies from `work/dol/main.elf`).
Method: full recursive-decode with `STOP=0`; instruction addresses below are the
proof. Edits only where the listing showed a difference.

Result: 36 bodies decoded, **5 FIXED**, 31 CORRECT/UNSURE-with-note.
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### 0x80768590 - `src/world_map/killer.rs` `fn_80768590`
Verdict: FIXED. The original calls the overlap probe at `0x8076863c`
(`bl 0x80768680`) unconditionally, then at `0x80768640` tests the carrying flag
and discards `r3` when carrying. The Rust short-circuited the call on the
carrying path. Hoisted the probe into `overlap` before the test. Same call
order (`0x807995c0`/`0x807995a0` first, probe last) and same in_frame wrapper.

### 0x80772ad0 - `src/world_map/map.rs` `fn_80772ad0`
Verdict: FIXED. Second arm: `0x80772b88` `rlwinm r0,r31,1,31,31` extracts the
span sign bit, `0x80772b8c` `add r0,r0,r31`, `0x80772b90` `srawi r3,r0,1` -- the
signed half-span. The Rust passed `span / 2` (unsigned `u32`) to `0x800B2EE0`.
Changed to `(span as i32 / 2) as u32`; the first arm already used signed `/2`.
(The `divw` arm at `0x80772b64` and its zero-divisor fallback were already
correct; `0x800CE450` really returns a zero-extended byte at `0x800CE45c`, so
the `rlwinm ...&0xFF` test at `0x80772b34` is equivalent to the existing `== 0`.)

### 0x8062d120 - `src/world_map/multi_course_select.rs` `fn_8062d120`
Verdict: FIXED. `0x8062d154` loads `selector` from `0x807C7A00`, then
`0x8062d168` `lwzx r0,r31,r0` indexes the pane table `0x807C7AE0` with that
selector word (`r0 = selector << 2`). The Rust indexed `0x807C7AE0` with the loop
counter. Tables in the ELF are `[0,1,3,2]` and `[2,3,4,5]`, so the old code used
panes `[2,3,4,5]` instead of `[2,3,5,4]` for slots 2/3. Fixed to `selector * 4`.

### 0x806306c0 - `src/world_map/multi_course_select_contents.rs` `fn_806306c0`
Verdict: FIXED. `0x806306fc` `lwzx r4,r3,r0` loads the `0x807C7BF0` table word
(kind), `0x80630700` compares it with 19, and the else arm at `0x8063076c`
calls `0x80630660` while `r4` still holds that kind. `0x806306a4` inside
`0x80630660` subtracts 20 (`addi r0,r4,-20`) to index `0x807C7BA8`. The Rust
passed the course index instead. Now keeps `kind` and passes it.

### 0x80630e60 - `src/world_map/multi_course_select_contents.rs` `fn_80630e60`
Verdict: FIXED. The 64-byte record is `r1+8` (`0x80630e84 addi r3,r1,8`);
words 0,1,2 and 4..15 are written, but word 3 (`r1+0x14`, record `+0x0C`) is
never stored (`0x80630e88`..`0x80630eec`) and is still passed to `0x800B37E0`
and `0x8016C890`. The Rust zero-filled it. Moved the record to
`GuestLocal::at_frame_unwritten(0x8, ..)` so the unwritten word keeps the
original frame's leftover bytes.

## CORRECT (decoded; no edit)

### killer_bullet.rs
- **0x80768a80** `fn_80768a80`: variant = `(word>>16)` at `0x80768aa4`
  (`rlwinm 16,16,31`); `0x80768ab4/abc` v0; `0x80768ad8/0x800F6410` v1/2;
  pos/colour at `0x80768adc..0x80768b0c`; index `0x80832738` * 0x18 + 0x80816088
  at `0x80768b60..b70`; `0x80768b80` `0x80769170`.
- **0x80768e40** `fn_80768e40`: `0x80768e50` `fmuls` const*model+0xC;
  `0x80768e68..70` `lha 0x100/102/104` (bits same as `read_u16`); colour
  `+0xDC..+0xE4` at `0x80768e74..e80`; `0x80768ee4` `0x801C0BD0`;
  `0x80768f10` `0x8016EF50`; `0x80768f1c..34`.
- **0x80769040** `fn_80769040`: `0x80769054` probe; `0x80769084` `lfs`/
  `0x80769090` `fctiwz` countdown; `0x80769098` `cmpi +0x1E4`; `0x807690c4`
  `0x800F6CB0`.
- **0x807691e0** `fn_807691e0`: `0x807691f8` `cmpi +0x1B8`; `0x80769228`
  `fabs/frsp`; `0x80769238` `fcmpo`, `0x8076923c` `bc 4,1` skips when `<=`
  (Rust's `threshold < abs` matches); `0x8076926c` `0x807699D0`.
- **0x807698a0** `fn_807698a0`: `0x807698b0` `fcmpu`/`beq` for the x-equality
  split; `0x807698bc` `bc 4,1`; `0x80769988` and `0x807699bc` `bc 4,0` reject
  when `abs >= tol` (Rust `<` matches); constants `0x80816030/34` at
  `0x8076991c/20`; center uses record `0/3` and `2/5` at `0x80769918/4c`.
- **0x807699d0** `fn_807699d0`: dispatch `0x807699ec`; state 1 clamp
  `0x80769a5c` and gate `0x80769a9c/aac` (`bc 4,1` = skip when `<=`, Rust
  `const < count` matches); state 2 `0x80769ad4/8`; state 3 `0x80769b2c/30`;
  state 4 clamps `0x80769ba8`, `0x80769c14`, and transitions `0x80769bd8`,
  `0x80769c44`. All widths/signs (`lha`, `extsh`, `divwu` absent) match.
- **0x80769cb0** `fn_80769cb0`: `0x80769cdc` vtable `+0x60` slot `+0x64`;
  `0x80769d18` 0x56 block; `0x80769d58` 0x59; `0x80769d8c` `neg`/`or`/`rlwinm`
  nonzero test (Rust's top-byte OR reproduces it); `0x80769dbc..e60` second
  block; `0x80769e20` variant-1 probe.
- **0x80769f00** `fn_80769f00`: `0x80769f30` x bias `0x80816058`, `0x80769f34`
  y bias `0x8081605C`, `0x80769f50` raw z; `0x80769f54` `lha 0x40(r8)` =
  `0x80816068`; `0x80769f68/6c` `fmuls`; `0x80769f70` `0x800F69F0`;
  `0x80769f74..94` save `0x106..0x10A`; `0x80769f98` `0x800F6410`.
- **0x80769520** `fn_80769520`: `0x80769550` `fsubs` of `+0xAC`; both
  components use `0x807CEFF4` at `0x80769554/68`; `0x80769570` `0x800F6410`.

### killer.rs
- **0x80767e20** `fn_80767e20`: arena `0x800690C0` at `0x80767e5c`; variant 0
  names `0x80815EB8`/`0x80815EA8` at `0x80767e70/78`, clip `0x80815E8C` at
  `0x80767eb8`; variant 1 `0x80815EC4`/`0x80815EA8`/`0x80815EA0` at
  `0x80767f30/38/78`; vmethod `+0x18` at `0x80767f08..1c`; tail calls
  `0x80767fe4/fec`.
- **0x807680a0** `fn_807680a0`: `0x807680c0..c8` `lha 0x100/102/104` (halfword
  stores round-trip identically); `0x807680e8` `0x801C0BD0`;
  `0x80768114` `0x8016EF50`; `0x80768120..38`.
- **0x807682b0** `fn_807682b0`: `0x807682d4` `lwz` pointer at `0x80815E6C` +
  `0x807682dc` memcpy 4; `0x807682f8` `extsb` type byte; `0x80768310`
  `0x801006E0`; `0x80768314..28` copy out.
- **0x80768590** - see FIXED above (call presence was the only difference; the
  first `0x38` return, the `type==0` sphere test and `0x8042A1A0` carries all
  match `0x807685b0..630`).

### map.rs
- **0x80772eb0** `fn_80772eb0`: `which`: mode 2 -> 1 at `0x80772f04`, mode 3 ->
  0 at `0x80772f0c`; `0x800F9370` `0x80772f28`; `0x801002D0` `0x80772f38`;
  pass 1 `0x800F5770/5730` at `0x80772f60/80`; pass 2 `0x80772fbc/0x80772fec`
  with `0x800F0CC0` `0x80773008`; pass 3 `0x8077304c/0x8077307c` with
  `0x800F0C10` `0x80773098`; lists `+0x3180/+0x32D0/+0x3228`.
- **0x80773120** `fn_80773120`: `0x80773154` f1 = `0x807CF390`,
  `0x8077315c` f2 = `0x807CF3B0`; `0x80773160` model `+0xBF8+0x1A0`;
  `0x80773168` `0x800F0630`; record `+0x32D0`, stride 10 at `0x8077316c`.
- **0x80774750** `fn_80774750`: name bytes `0x80774764..94` (`W`, mode+0x31,
  `S`, 0); `0x80100530` at `0x80774798`; `0x801005C0` at `0x807747b4`;
  `0x801006C0` at `0x807747e0`; strlen `0x80774804`; spawn `0x279` with
  `flag|len<<16|0x8042CF84` at `0x80774828`; `+0x184`/`0x14` writes
  `0x80774844..54`.
- **0x80775190** `fn_80775190`: digit scan `0x807751f0` `cmpli r0,9` /
  `0x807751f4 bc 12,1` (continue while digit) matches
  `wrapping_sub(0x30) > 9`; `0x800F0090`/`0x800F0630` constants are
  `0x807CF38C`=1.0 and `0x807CF390`=0.0, `0x807CF3B0`=-1.0 (`0x80775234`,
  `0x80775298`); saturating decrement `0x807753ec..404`; "Rstone" `0x80775408`;
  midpoint `0x80775448..a8` (`0x807CF458`=0.5, effect 30).
- **0x80774df0** `fn_80774df0`: `0x800E0380` at `0x80774e18`;
  `0x800F5770/5730` and `0x802E1AB4` at `0x80774e48..58`; id via
  `0x800F56B0`->`0x800F9530` at `0x80774e6c/70`; `-1`/own test
  `0x80774e74..84`; pass-2 predicate `0x800FADB0` at `0x80774f24`.
- **0x80775030** `fn_80775030`: stride `0x3F08`/base `0x5C7F4` at
  `0x80775044..54`; `r4` untouched into `0x800F32F0` at `0x80775058`;
  `+0x30 + index*4` at `0x8077505c..6c`.
- **0x80775080** `fn_80775080`: `0x800F32F0` then the six `cmpi -1` steps over
  `+0x30..+0x44` (matches the Rust fall-through chain).
- **0x80775800** `fn_80775800`: `0x8077581c` byte `0x8042A24D`;
  `0x80775820` `lwzu` word `0x80817050`; `0x8077582c` `lwz 0x80817054`;
  `0x80775830` `0x801002C0`; compare with `r31` at `0x80775834`.

### island.rs
- **0x80766430** `fn_80766430`: rate chain `0x80766510..550` gives 2/7/8/3,
  default 1; `xoris 0x8000` + `0x4330` int-to-float at `0x80766554..78`;
  `0x8076657c` `0x80166EF0`.
- **0x807669b0** `fn_807669b0`: ABI is (f1 scale, r3 ignored, r4 out, r5
  angle) -- the generated adapter passes `gprs[3..5]`, and the caller at
  `0x80766f2c/f50` sets `r4=r1+0x58`, `r5=extsh(angle)`; `psq_l ... ,1,3` is
  the unsigned angle at `0x807669ec`; `0x80237BD0/0x80237C40` at
  `0x807669fc/0x80766a18`; out `{s*a, 0, s*b}` at `0x80766a2c..34`.
- **0x80766a70** `fn_80766a70`: same helpers; vertical weight at
  `0x80766ae8` (`r31+0x28` = `0x807CEF78`); out `{0, k*(s*a), s*b}` at
  `0x80766af0..fc`.
- **0x80766b70** `fn_80766b70`: `0x80766b94` `lha 0x2C8`; `0x80766bac`
  sine; `0x80766bc0/bcc` `(dist - scale*sin)/dist`.
- **0x80766be0** `fn_80766be0`: variant `1/5/6/8` -> `0x80167B30`/`0x80167B40`
  (`0x80766c2c/44`); `7` -> `0x80166300`/`0x80166310`
  (`0x80766ca4/cbc`); `+0x184` frame `0x801680C0`/`0x801680E0`.
- **0x80766f20** `fn_80766f20`: `0x80766f50` `extsh` of the two angle halves;
  calls `0x807669B0`/`0x80766A70` at `0x80766f64/78`; variant-8 and ratio
  branches at `0x8076707c..f0`; yaw `0x8016ECB0/EDD0/EEF0` at
  `0x807671b8/cd/e0`; `0x8016A1A0(actor+0x144,0)` at `0x807671f8`.
- **0x807667c0** `fn_807667c0`: latch test `0x807667e8`; target 0 ->
  `0x80168FE0` + `+0x270=2` at `0x80766804..0c`; pane tables
  `0x80815BA4`/`0x807CEF60` at `0x80766824/48`; `0x801651F0` at
  `0x8076684c`; final `0x801680E0` arms at `0x8076686c..94`.
- **0x807668b0** `fn_807668b0`: material loop with `0x8023B8C0` (re-evaluated
  each iteration at `0x8076698c`), vtable slot `+8` with token `0x802F8FF0`
  at `0x80766910..20`, iterator `0x8025C660/C510`, handle
  `0x8023D190/D170` at `0x8076696c..80`. Note: the Rust hoists the (pure)
  `0x8023B8C0` count out of the loop; no observable difference.

### multi_course_select.rs
- **0x8062d370** `fn_8062d370`: first gate `0x8062d388..398`; `+0x520`
  mirrored branches at `0x8062d3a8`, `0x8062d3fc`, `0x8062d47c`, `0x8062d4d0`;
  clip ids 3/5/0x17/0x19/4/6/0x18/0x1A and pane bytes `+0xB8=0xFF` all match.
- **0x8062d120** - see FIXED above.
- **0x8062e830** `fn_8062e830`: `+0x43C` 1/2 clip calls at `0x8062e84c/868`;
  `0x8062C4B0`/`0x8062C800(screen,0,0xA)` at `0x8062e88c/89c`; backward scan
  `0x8062e8b8..d8` reads `+0x304`, `+0x248`, `+0x24C`, tests LSB of
  `+0xBB`, writes `+0x4F4`.

### multi_course_select_contents.rs
- **0x806306c0** - see FIXED above.
- **0x80630e60** - see FIXED above.
- **0x80631520** `fn_80631520`: `0x80631540` `addic.` countdown, sound `0xA6`
  only at zero (`0x8063155c`); `0x800C9610(+0x70,-1)` at `0x80631568`; vtable
  `+0x18` of `+0x208` with `0x80826448` at `0x80631574..8c`.

## UNSURE / notes
- **0x807668b0** (`fn_807668b0`): only difference is the loop-bound call being
  hoisted; `0x8023B8C0` has no side effects, so it is not listed as a fix.
- **0x8062d120**: `selector` values are assumed to index a 4-word pane table;
  the ELF words confirm `[0,1,3,2]` -> `[2,3,5,4]`.
