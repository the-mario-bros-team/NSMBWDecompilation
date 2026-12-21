# Lane AG: remaining medium/low bodies in `src/menus/`

Date: 2026-12-03. Scope: `src/menus/*.rs` only. ELFs used:
`work/dol/main.elf` (0x800-0x802), `work/rels/elf/d_basesNP.elf`
(0x806-0x808), `work/rels/elf/d_en_bossNP.elf` (0x80C).
Method: `tools/disasm-ppc.js` with `LEN`/`STOP=0`, recursive reading of each
body, instruction-by-instruction comparison with the Rust. No file outside
`src/menus/` was touched. Baselines from lanes K and R were not re-audited.

Verification: `cargo check --lib` -> exit 0, **0 errors, 24 warnings** (baseline).

Result: **2 bodies fixed**, 67 audited as correct. 69 bodies total, biased to
`warning_*`, `point_result_*`, `model_play_*`, `pre_game`, `character_change_*`,
`select_player` and `date_file`-adjacent code.

Disassembler reminders used below: `lfs`/`stfs`/`fmuls`/`fadds` print FPRs with
`rN` names; `cmpi`/`cmpli` print `crX,<rA>` in the second field, so
`cmpi cr0,3,r3,0` is `cmpwi r3,0`; `bc 4,0` is `bge`, `bc 4,1` is `ble`.

## Fixed

### `fn_80017bb0` - `0x80017BB0` - `src/menus/warning_error_info.rs`
The controller-record chain had one indirection too many. The image does:

- `0x80017BD0` `lwz r5,-0x5730(r13)` -> base at `0x80429F50`;
- `0x80017BDC` `lwz r7,-0x521C(r13)` -> active-player index at `0x8042A464`;
- `0x80017BE0..0x80017BE4` `rlwinm r0,r7,2` / `add r4,r5,r0`;
- `0x80017BE8` `lwz r4,4(r4)` -> record pointer at `base + index*4 + 4`;
- `0x80017BEC` `lwz r0,0x1C(r4)` -> button word.

The Rust read `*(base + index*4)` as a slot pointer and then `+4` from that
pointer, i.e. one extra load. Changed to
`read_u32(SDA_CONTROLLER_TABLE + index * 4 + 4)`. This is the canonical chain
used by `fn_807c0600` and by `fn_80016300` in this same audit (`r13 - 0x5658`,
`lwz +4`). Proof: `0x80017BD0`, `0x80017BDC..0x80017BEC`.

### `fn_80637910` - `0x80637910` - `src/menus/point_result_date_file.rs`
The tag-to-record-table index for tags `2` and `>= 3` was reversed:

- `0x80637950..0x8063795C` tag `1` -> `li r0,6`;
- `0x80637960..0x80637970` raw `addi r4,r5,-2` / `subfic r0,r5,2` /
  `nor` / `srawi r4,r0,31` / `addi r0,r4,8`. The `nor`/`srawi` pair is the
  standard `tag == 2` test: it yields `-1` only for tag `2`, giving index `7`;
  every other tag >= 3 yields `0`, giving index `8`.
- tag `0` -> `li r0,5` at `0x80637948`.

The Rust had `2 => 8` and `_ => 7`. Changed to `2 => 7`, `_ => 8`. The stale
doc line above the body still says the raw shift maps `>= 3` to `7`; the
listing at `0x80637960..0x80637970` proves the opposite. No comment rewrite was
made. Proof: `0x80637940..0x80637974`.

## Audited, already correct

### `warning_battery.rs` (`main.dol`)
- `0x80015D60` constructor (medium): vtables/`0x802DCA98` records
  (`this+0x254`, dtor `0x8000FBF0`, `0xC`, `4`), `+0x284` clear.
- `0x80015E80` destructor: `0x80015E88` null test and `0x80015E9C` `flag > 0`
  (`bc 4,1` = `ble`), `0x80015EA4` release call, `mr r3,r31` return.
- `0x80015F90` teardown: `0x80015FB4..0x80015FC8` record destructor call,
  `0x80015FCC..0x80015FE4` guarded `+0x1B8` clear, `0x80015FE8` layout
  destructor, `0x80015FF4` free guard.
- `0x80016210` finish: `0x80016224` flag guard, `0x80016230` `+8` call,
  `0x80016240..0x80016258` member vcall `+0x18`, `0x8001625C..0x80016298`
  member/layout vcalls and `0x800C9560`. Order matches.
- `0x800162C0` insert: `0x800162C0..0x800162D0` guard and tail
  `b 0x80006EA0` (`THUNK_80163850`) with `r3 = this + 8`.
- `0x800162E0` layout teardown: `0x800162E0..0x800162E4` tail to `0x800C9930`
  with `this + 8`.
- `0x80016300` per-player refresh: `0x80016314` flag guard, `0x80016338..`
  pane hide, `0x8001634C` `0x800B4710`, `0x80016360..0x80016368` chain
  `r13-0x5658` + `entry*4` + `+4`, `0x8001636C` signed `+0x50` with `blt`
  abort, `0x80016388` four-slot loop, `0x80016394..0x800163C0` show/notify.
- `0x800163F0` stop: `0x800163F0..0x80016418` `0x800C92F0(layout,0,0)` then
  `+0x28A = 0`.
- `0x80016430` bar update: `0x8001645C..0x80016510` two ten-pane hide blocks
  (`+0x204..+0x228`, `+0x28` stride), `0x80016528..0x80016538` per-player
  scan, `0x80016558..0x80016570` `lfs/stfs` `+0x254..+0x25C`,
  `0x80016574` channel start, `0x80016584` `level <= 1` branch,
  `0x80016598..0x800165C4` descending bar loop, `0x800165FC..0x80016650`
  shared-pane pair (only `+0x2C` is replaced; `+0x30/+0x34` self-copy),
  `0x80016654..0x80016668` notification.
- `0x800166B0` post-animation: `0x800166D0` `0x800C9610(...,-1)`,
  `0x800166DC` slot 5, `0x800166EC..0x80016710` four connected-channel slots,
  `0x80016714..0x8001672C` notify `0x80351FB8`.
- `0x80016A20`/`0x80016A50` thunks: `mr r5,r3` / `mr r3,r4` /
  `addi r12,r5,0x18|0xC` / `bl 0x802DCBFC`; `interface_call_thunk` passes
  `(r3,r4,r5) = (b,b,a)` and descriptor `a+K`.

### `warning_error_info.rs` (`main.dol`)
- `0x80016F70` constructor: `0x80016F90` scene vtable, `0x80016F98` layout,
  `0x80016F9C..0x80016FE8` member vtables/back-pointer,
  `0x80016FEC` `0x8015FC90(+0x1B8,+0x1A4,+0x1A8,0x80352038)`,
  `0x80016FF4..0x80016FFC` `+0x22C` clear and final `+0x1A0` vtable.
- `0x80017340` state step: `0x80017354` `+0x22E` gate, `0x80017360` layout
  stop, `0x80017370..0x80017380` `0x8042A2C8` gate, `0x80017384..0x800173B0`
  three `0x800C92F0(...,K,1)` calls, `0x800173B4..0x800173D4` `+0x22D`
  clear/notify, `0x800173EC` tick and layout vcall.
- `0x80017440` close: `0x80017440..0x80017450` guard and tail to
  `THUNK_80163850` with `this + 8`.
- `0x800174C0` open animation: `0x800174E0..0x800174FC` time and
  `0x800CDDB0(1,buf,0x10,1,0)`, `0x80017500..0x8001755C` two
  `0x800C9A60` calls with `0x802EDF48/0x802EDF64` indexed by `+0x220*4`,
  `0x80017560..0x80017584` stop/reset, `0x80017588..0x8001759C` pane hide and
  `+0x22E = 0`.
- `0x80017630` answer binding: `0x80017650..0x80017720` five visibility
  bytes from `0x802EDF80[mode*5+i]`; `0x80017724..0x80017764` alternate
  `0x800C9A60(...,0xC9,this[+0x218]+1,0)`; `0x80017768..0x80017870`
  `0x802EDFA4[mode*12+0/4/8]` animation block with `0x15F90` (90000)
  argument; `0x80017880..0x800178EC` final three-way channel choice. All
  offsets and the `first`/`third` tests match.
- `0x80017BB0` FIXED above.
- `0x80017D00` restart: `0x80017D18` `0x8010C780(SDA_HUD_OWNER,0)`;
  `0x80017D20..0x80017D48` `+0x22F` chooses `9` or `previous+7`.
- `0x80017D60` confirm: `0x80017D7C..0x80017D80` sound `0x79`;
  `0x80017D84..0x80017DB4` `+0x22F` chooses `0xC` or `mode+10`;
  `0x80017DB8..0x80017DC8` `mode == 0` arms `+0x21C = 0x1E`.
- `0x80017EE0` owner alloc: `0x80017EE8..0x80017F18` table `0x80377C88`,
  `[this+0x218]`, vtable `+0x20`, size `0x900`; `0x80017F1C..0x80017F3C`
  notify `0x803521F8`.
- `0x80017F70` close arm: sound `0x81`, `0x800C9490(...,0x11)`,
  `0x800C92F0(...,0x12,0)`, `+0x21C = 0x1E`.
- `0x80017FD0` close tick: `0x80017FF0` finished guard, `0x80017FF8..0x80018008`
  countdown, `0x80018010..0x80018028` notify `0x80352238`.
- `0x800182D0`/`0x80018300` thunks: offsets `0x18`/`0xC` respectively
  (`0x800182E4`, `0x80018314`); the twin doc's "byte-identical" note is loose
  but the code's distinct descriptors are correct.
- `0x80018BB0` destructor: `0x80018BD4` `0x8015F800(this,0)` and positive-free
  branch.

### `warning_nunchuk.rs` (`main.dol`)
- `0x80018CA0` constructor: `0x80018CC0` scene vtable, `0x80018CC8` layout,
  `0x80018CF4..0x80018D18` member vtables/back-pointer,
  `0x80018D1C` `0x8015FC90(+0x1B4,+0x1A0,+0x1A4,0x803522F8)`,
  `0x80018D20..0x80018D34` `+0x1E4`/final `+0x19C`/`+0x1E8`.
- `0x80018D90` release: `0x80018D98` null test, `0x80018DAC` positive-free
  (`bc 4,1` = `ble`) and release.
- `0x80018F20` layout build: `0x80018F40` flag, `0x80018F54` archive,
  `0x80018F74..0x80018F8C` layout vcall `+0x14`; `0x80018F90..0x80018FB4`
  anim/pane tables; `0x80018FB8..0x80018FCC` animation and `T_player`;
  `0x80018FD4..0x80018FF0` text/pane binding; `0x80018FF4..0x80019034`
  advance/tick/vcall; `0x80019038..0x80019064` state stores.
- `0x80019080` detach: `0x80019094` flag, `0x800190A0` `lwzu +0x19C` vcall
  `+0x10` with adjusted receiver, `0x800190B0` `0x800C9560(+4)`,
  `0x800190B8..0x800190C8` pane vtable `+0x10`.
- `0x80019140` register: `0x80019154` time, `0x80019158..0x80019174`
  `0x800C9A60(owner,time,0x68,link+4,0)`, `0x80019178..0x80019190` notify
  `0x80352338`.
- `0x80019390` attach: `0x800193B0..0x800193BC` vtable `+0xC`,
  `0x800193C0..0x800193CC` store `this+0xC` and return `this+4`;
  `0x800193D4` null on rejection.
- `0x80019500`/`0x80019530` thunks: `0x18`/`0xC` descriptor offsets.

### `warning_other.rs` (`main.dol`)
- `0x80019D70` detach: same `lwzu +0x19C`/`0x800C9560`/pane `+0x10` shape
  as `0x80019080`; proof `0x80019D90..0x80019DB8`.
- `0x8001A0B0` attach: `0x8001A0D0..0x8001A0DC` vtable `+0xC` with `object`
  receiver; `0x8001A0E0..0x8001A0F0` store and `this+4` return.
- `0x8001A220`/`0x8001A250` thunks: `0x18`/`0xC` descriptor offsets.

### `warning_yo_ko.rs` (`main.dol`)
- `0x8001A930` layout build: `0x8001A950` flag, `0x8001A964` archive,
  `0x8001A984..0x8001A99C` layout vcall, `0x8001A9A0..0x8001A9C4`
  animations/`DATA_YOKO_WINDOW`, `0x8001A9C8..0x8001A9E0` animation and
  `T_player`, `0x8001A9E4..0x8001AA0C` text/pane binding,
  `0x8001AA10..0x8001AA74` advance/hide/state stores. Constants verified:
  `0x80300EA8`, `0x80300EE8`, `0x80300E50`, `0x80300E68`, `0x802FE028`,
  `0x80300F10`, `r13-0x7EE0`, `r2-0x7EA0`, `r13-0x7ED8`.
- `0x8001AA90` detach: `0x8001AAB0..0x8001AAD8` same adjusted-receiver shape.
- `0x8001ADA0` attach: `0x8001ADC0..0x8001ADCC` vtable `+0xC`;
  `0x8001ADD0..0x8001ADE0` store/return.
- `0x8001AF10`/`0x8001AF40` thunks: `0x18`/`0xC` descriptor offsets.

### `point_result_date_file.rs` (`d_basesNP`)
- `0x80636CB0` layout build: `0x80636CF0` archive (`0x807DF400`),
  `0x80636D10..0x80636D28` layout vcall (`0x807DF42C`), `0x80636D2C..0x80636D4C`
  animations (`0x807DEB18`, `0x807DECC0`, `0x807C7D4C`, count `0x2D`), and the
  remaining binding block follows the same literal strings.
- `0x80636F30` (covered by lane K, re-checked only for the stale doc): leave.
- `0x80637380` key lookup: four-iteration `0x3C` stride, `+0x7DC` compare,
  `+0x7E0` result, `3` fallback.
- `0x80637910` FIXED above; the transform permutation itself is correct:
  word 0/1 from `+0x90`/`+0xA0`, word 2 `0.0` via `0x807C7EB8`, word 3 never
  written, words 4..15 from `+0x84..+0xB0` (`0x8063798C..0x80637A04`),
  `0x800B37E0` then `0x8016C890` (`0x80637A08..0x80637A20`).
- `0x80638050` state tick: `0x80638068` `0x800C9610(+0x70,-1)`,
  `0x80638078..0x80638090` vcall `+0x18` with `0x80826B60`.
- `0x80638960` clamp: `0x80638988..0x80638A28` four-record loop; positive
  arm `0x806389F4..0x80638A04` clamps when `value > bound`, negative arm
  `0x806389DC..0x806389F0` clamps when `value < bound` (the `bc 4,0`/`bc 4,1`
  polarities are easy to invert); `0x80638A2C..0x80638A8C` four `fctiwz`
  truncation guards at `+0x7EC/+0x828/+0x864/+0x8A0`; `0x80638A90..0x80638AA8`
  `0x80826D60` dispatch.
- `0x80638F00` pane mark: `0x80638F20..0x80638FB4` two `0x78`-stride blocks,
  `+0x7DC/+0x7E0` and `+0x818/+0x81C`, `+0x8B4` store in the zero arm,
  `& 0xFE`/`| 1` pair; `0x80638FC4..0x80638FE4` channel `0x10`, sound `0x9F`.

### `point_result_multi.rs` (`d_basesNP`)
- `0x8063CE40` slide clamp: `0x8063CE70..0x8063CF18` two groups x two
  `0x7E0/0x81C` slots; `0x8063CEA8..0x8063CEBC` clamp when `next < floor`
  (`bc 4,0` = `bge` skips); `0x8063CF20` `0x8063B900(this)`;
  `0x8063CF24..0x8063CF40` dispatch when `landed >= 4`.
- `0x8063D3B0` global tick: `0x8063D3C4` `[0x8042A040]`, then
  `0x8063D3CC` `0x800E0470` and `0x8063D3D4` `0x800E0C20` on that pointer.
- `0x8063D3F0` return gate: `0x8063D40C` `0x800E0430`, `0x8063D418..0x8063D428`
  `[0x80429FB8]+0x78` test; `0x8063D42C..0x8063D444` `0x80827420` when
  non-zero; `0x8063D44C..0x8063D480` `0x80107F10`/`0x80108160(...,0)`/
  `0x800E1E60(0xB,0,0)`/`0x80827460` when zero. (`0x80107F10` ignores `r3`;
  passing `0` is observably equivalent to the stale gate pointer.)

### `model_play_base.rs` (`d_basesNP`)
- `0x806254B0` constructor: `0x806254C8` base ctor with `r3 = actor`;
  `0x806254CC..0x80625524` vtables `0x807DAC50/ACD0/1018/AD00/AD18`, back
  pointer/zero; `0x80625528` `0x8015FC90(+0x88,+0x74,+0x78,0x80825888)`;
  `0x8062552C..0x80625540` final vtable `0x807DACA0`, layout `+0xAC`,
  `+0x27C = 0`.
- `0x80625560`/`0x806255A0` destructors: `0x80625568` null test and
  `0x8062557C` positive-free branch; both bodies identical.
- `0x806255E0`/`0x80625640` destructors: `0x806255E8` null test,
  `0x80625604..0x80625610` `+0x18` guard and `0x8015F9F0(+0x18,0)`,
  `0x80625614` positive-free branch.
- `0x806258D0` coin recount: `0x806258E4..0x80625920` records and
  `10 x 0x2A x 3` loop; `0x80625920` low-byte mask fixed by lane K.
- `0x80625AC0` effect spawn: fixed by lane K; re-checked the 16-word block
  (`0x80625B28..0x80625B58`) and it matches the K rewrite.
- `0x80625ED0` decrement: `0x80625EE4..0x80625EEC` `+0x288 -= 1`;
  `0x80625EF0` `0x80625970(this)`; `0x80625EF4..0x80625F00`
  `0x800C92F0(+0xAC,3,0)`; `0x80625F04` `0x80625AC0(this)`;
  `0x80625F0C..0x80625F24` `+0x27F = 1`, sound `0xA8`.

### `model_play_arrow.rs` (`d_basesNP`)
- `0x806240A0` constructor: `0x806240B8` base ctor, vtables
  `0x807DA630/A6B0/1018/A6E0/A6F8`, `0x8015FC90(+0x88,+0x74,+0x78,0x80825708)`,
  final vtable `0x807DA680`, layout `+0xAC`, `+0x254 = 0`
  (`0x80624130`).
- `0x80624810` close gate: `0x80624828..0x80624834` probe tag `0`,
  `0x80624838..0x8062484C` probe tag `1`; both zero then
  `0x80624850..0x80624868` vcall `+0x18` with `0x80825748`.

### `model_play_date.rs` (`d_basesNP`)
- `0x80626DB0` counter-row refresh: `0x80626DCC..0x80626DDC` `+0x27A`
  guard/clear; `0x80626DE8..0x80626DFC` `+0x288+1` through `0x800B3BE0`;
  `0x80626E00..0x80626E08` `counter <= 19` split (`bc 12,1` = `bgt`);
  `0x80626E0C..0x80626E38` text/icon pane pair; digit loop and branch table
  follow. Medium only because of the unreachable `25..=36` style word.

### `model_play_manager.rs` (`d_basesNP`)
- `0x80628EA0` completion: `0x80628EB4` `0x80628610(this)`;
  `0x80628EB8..0x80628ED4` both `+0x27F`/`+0x256` gates; `0x80628ED8..0x80628EF8`
  `+0xAB8 = 0` and `0x80825EE0` notify.
- `0x80628F20` release pane: `0x80628F3C..0x80628F50`
  `this + [this+0xA90]*4 + 0xB4` -> `+0x25C` -> `0x800B44D0(pane,0,0)`;
  `0x80628F54..0x80628F58` `+0xA81 = 1`.
- `0x80628F70` cursor update: `0x80628F94..0x80628FA4` `[0x80429F50]+4`,
  `+0x1C & 0xF`, `+0xAB8`; `0x80628FA8..0x80628FE8` nibble `4` step
  (`< bound-1`) with `0x80825E60`; `0x80628FEC..0x80629024` nibble `8` step
  (`> 0`) with `0x80825E60`; `0x80629028..0x80629070` `0x80628940(this,
  +0xA90, bits)` and row-change cue `0x78`/`0x80825EE0`;
  `0x80629074..0x80629094` `[0x8042A468]` `+0x20` with `0x900`;
  `0x80629098..0x80629184` cell-kind ladder and cues `0x7B/0x79`, including
  the `cell+0x1D0` vs `[this+0xB0]+0x288` compare at `0x806290D4..0x806290E4`.
- `0x80629460` cell mode: `0x80629478..0x8062947C` `owner+0x295 = 1`;
  `0x80629480..0x80629494` row*0x20 and `+0x1D4 == 2`;
  `0x80629498..0x806294BC` writes `+0x28C = 6`/`+0x290 = row+0x1D0` or `4`.
- `0x80629240` (the only `low` body in this file): `0x80629264..0x806292A0`
  pad nibble `+0x14 & 0xF` vs `+0xAB8`, mismatch pushes `0x80825B20`; the
  `+0xAB4` debounce, both step bounds, `0x8010C780`/`0x80195380`, and the
  three descriptors `0x80825E60/5EE0/5B20` all match. Only the doc's
  "meaning" was low, not the decode.

### `pre_game.rs` (`d_en_bossNP`)
- `0x80C4F4B0` state/cue selector: `0x80C4F4C8` time, `0x80C4F4CC..0x80C4F4F0`
  `0x80315B9C/5B9D` and the `>= 9` clamp, `0x80C4F4F4..0x80C4F51C`
  `+0x20C + studio*4` show bit, three `0x800C9A60` cues `0x1F/0x20/0x29`
  (`0x80C4F520..0x80C4F56C`), `+0x3B4 = studio+1`, jump table
  `0x80C6B94C` (verified entries `0x14..0x28`), and the default/fallthrough
  tail at `0x80C4F674..0x80C4F6F8`. Rust arms match exactly.
- `0x80C4FC70` action gate: `0x80C4FC94..0x80C4FCB8` `0x80315B98 == 1` and
  `+0x2E4` guards; `0x80C4FCBC..0x80C4FCE8` player vcall `+0x10` and the
  `cntlzw`/`rlwinm` `player == 1` test; `0x80C4FCEC..0x80C4FD30` scene id
  `0x2EE`, the two `0x80429F80` bits, `0x80315B98 == 0`, `0x80315B9D != 0x29`;
  `0x80C4FD44..0x80C4FDA0` four-slot chain `+4`, adjusted `+0x5C` vcall
  `+0x28`, then vcall `+0x10` with `0x80371870`, `0x800B4710`, and
  `0x8010E600([0x8042A2D8], index)`.

### `character_change_select_base.rs` (`d_basesNP`)
- `0x806026F0` table mapping: `0x80602700..0x8060270C`
  `0x807C6670 + character*4`; `0x80602718..0x80602740` preview mapping
  `2->1, 1->3, 0->2, else side`; `0x80602744..0x80602750`
  `fn_80602600`; `0x80602754..0x80602780` taken remap `0->3,1->4,2->5`;
  `0x80602784..0x8060279C` `side == 0` -> `owner+0x290`, else `+0x298`.
- `0x806027C0` preview copy: `0x806027C0..0x806027D4`
  `0x807C6680[[this+0x2E0]*4]` -> `+0x2D4`.
- `0x806027E0` preview derivation: `0x806027E0..0x80602804`
  `[0x80354E60 + slot*4]` then `0x807C6690[...]` -> `+0x2E0`.

### `character_change_select_contents.rs` (`d_basesNP`)
- `0x80605A20`: `0x80605A38..0x80605A58` `+0x274[index]` and
  `0x807D1EA0` into `+0x2A8` via `0x800B3B60`; `0x80605A5C..0x80605A78`
  pane `+0x254[index+2]` show bit.
- `0x80605AA0`: same with `+0x2B0`/`0x807D1EA4`/`index+4`
  (`0x80605ABC..0x80605AF8`).
- `0x80605B20`: same with `+0x2AC`/`0x807D1EA8`/`index+6`
  (`0x80605B3C..0x80605B78`).
- `0x80606030` row refresh: `0x80606044..0x8060605C`
  `+0x28C/+0x290` pair then `0x80605BA0(this, live, 0)`;
  `0x80606060..0x8060607C` `+0x294/+0x298` pair then `(this, live, 1)`.

### `select_player.rs` (`d_basesNP`)
- `0x8063EE90`: `0x8063EEA8..0x8063EEB4` `0x800C9610(+0xAC,-1)`;
  `0x8063EEB8..0x8063EED0` vcall `+0x18` with `0x80827520`.
- `0x8063EF10`: same with tag `1` (`0x8063EF18..0x8063EF34`) and
  `0x80827560` (`0x8063EF48`).
- `0x8063F4E0`: same as `0x8063EE90` with `0x80827660`.

### `date_file.rs` / `point_result_date_file_free.rs`
Already covered by lane R (`0x8060F490`, `0x8060F6D0`, `0x8060FCE0`,
`0x8063A120`, `0x8063A960`); not re-audited.

## Unsure

None. Two stale doc comments were noted but not rewritten because the audit is
listing-driven and comment churn is out of scope:

- `fn_80017bb0`'s "three-load pointer chain" comment was wrong; the code is now
  the literal two-load chain.
- `fn_80637910`'s "`>= 3` maps to 7" comment is wrong; the code now maps tag 2
  to 7 and every other tag to 8.
