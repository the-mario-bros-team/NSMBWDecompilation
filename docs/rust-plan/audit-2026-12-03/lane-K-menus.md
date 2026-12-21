# Lane K: `# Confidence: medium` bodies in `src/menus/`

Date: 2026-12-03. Scope: `src/menus/*.rs` only. ELFs used: `work/dol/main.elf`
(main.dol, 0x800-0x802) and `work/rels/elf/d_basesNP.elf` (0x806-0x808).
Method: `tools/disasm-ppc.js` with `LEN`/`STOP=0`, recursive reading of each body,
instruction-by-instruction comparison with the Rust. No file outside `src/menus/`
was touched.

Verification: `cargo check --lib` -> exit 0, **0 errors, 24 warnings** (baseline).

Result: **5 bodies fixed**, 48 audited as correct.

Note on the disassembler: `lfs`/`stfs`/`fmuls` print FPRs with `rN` names
(e.g. `lfs r0,0x2ec` is `f0`), and `cmpi`/`cmpli` print `crX,<rA>` in the
second field, so `cmpi cr0,3,r3,0` is `cmpwi r3,0`. Both were taken into
account below.

## Fixed

### `fn_8010dc80` - `0x8010DC80` - `src/menus/warning_manager.rs`
Two differences.

1. The first indirect call uses the *adjusted* receiver. At `0x8010DD24`
   `lwzu r12,0x5C(r3)` loads the vtable word from `owner+0x5C` **and writes
   `r3 = owner + 0x5C`**; `0x8010DD28..0x8010DD30` then call slot `+0x28` with
   that address. The Rust passed `owner`. Now passes `owner + 0x5C`.
2. The four-word `== 4` check runs on both paths. `0x8010DD10`
   (`cmpli r30,3` + `bc 4,0` = `bge`) jumps to `0x8010DD54`, the four-word
   check, when `previous > 3`; the Rust returned early and skipped the
   `+0xB8E = 0` store at `0x8010DD88`. The vcall block is now guarded by
   `previous < 4` and the four-word check is unconditional.
Proof: `0x8010DD10`, `0x8010DD24`, `0x8010DD4C`, `0x8010DD54..0x8010DD8C`.

### `fn_80615e80` - `0x80615E80` - `src/menus/file_select.rs`
The loop's upper bound is unsigned. `0x80615EE0` is `cmpli r9,2` (opcode 10)
followed by `0x80615EE4` `bclr 12,1` (`bgtlr`), so a wrapped `value`
(0xFFFFFFFF after one `-1` step from 0) must return. The Rust compared
`(value as i32) > 2` (signed), which would loop out of the slot table.
Changed to the `u32` compare. The initial `value < 0` check at `0x80615E84`
(`add.`) and the initial clamp `0x80615E98` (`cmpi` = signed) stay signed.

### `fn_80603860` - `0x80603860` - `src/menus/character_change_select_base.rs`
The `0x8042A480` display-info global is dereferenced twice. `0x806038E0`
`lwz r6,-0x5B80(r8)` loads the pointer, `0x806038E8` `lwz r6,0(r6)` loads the
object, and only then `0x806038F0` `lhz r6,4(r6)` reads the halfword. The Rust
had `ptr_at(0x8042_A480) + 4` (one dereference), i.e. it read the pointer's
`+4` word as a halfword. Changed to `ptr_at(ptr_at(0x8042_A480)) + 4`.
(The surrounding unsigned 2^52 conversion, `fsubs`/`fdivs`/`fmuls`/`fadds`
order and the `+0x104` divisor match `0x806038D8..0x80603930`.)

### `fn_806258d0` - `0x806258D0` - `src/menus/model_play_base.rs`
Only the low byte of `0x800CE210`'s result is tested. `0x80625920`
`rlwinm rc r0,r3,0,24,31` masks to `& 0xFF` and sets CR0 from the masked
value; `0x80625924` branches on zero. The Rust tested the full word.
Now `if abi_call4!(..) & 0xFF != 0`.

### `fn_80625ac0` - `0x80625AC0` - `src/menus/model_play_base.rs`
The stack parameter block is at `r1+8` (frame `0x50`) and has **16** words,
not 15, and the Rust field order was scrambled:

| slot | address | original store |
|---|---|---|
| 0 | `r1+0x08` | `stfs` of `[widget+0x90]` (`0x80625B50`) |
| 1 | `r1+0x0C` | `stfs` of `[widget+0xA0]` (`0x80625B54`) |
| 2 | `r1+0x10` | `stfs` of `0x807C6F80` (`0x80625B58`) |
| 3 | `r1+0x14` | **never written** |
| 4..15 | `r1+0x18..0x44` | `stw` of `widget+0x84,88,8C,90,94,98,9C,A0,A4,A8,AC,B0` (`0x80625B28..0x80625B4C`) |

The old Rust wrote `+0x90/+0xA0/const/+0x84/+0x88/+0x8C/+0x90/+0x94/...` into
indices 0..14, duplicating two words and dropping `widget+0xB0`. Rewritten with
`GuestLocal::at_frame_unwritten(8, [0u32; 16])`, words 0..2 set, 4..15 copied
from `widget+0x84..`, word 3 left as the original's leftover stack bytes.
(The same block shape appears correctly in `fn_806377a0` at `0x8063783C..0x806378AC`,
which confirms the mapping.)

## Audited, already correct

`main.dol` (`warning_manager.rs`):
- `0x8010D760` `fn_8010d760` - `0x8010D7E8` (`bge`, id <= 1 -> mask),
  `0x8010D818` (`bge`, `missing >= 4` -> skip install); the doc wording
  "missing" is just a name.
- `0x8010D8C0` `fn_8010d8c0`, `0x8010D970` `fn_8010d970`,
  `0x8010DA20` `fn_8010da20` - release loop `0x8010D8EC..0x8010D914`,
  offsets `+0x260/+0x440`, `+0x44C/+0x62C`, `+0x74/+0x254`, events
  `0x80374F48/F88/F08` all match.
- `0x8010DAD0` `fn_8010dad0` - `andi. 0x7F1F` at `0x8010DAF4`, sound `0x81`.
- `0x8010DB50` `fn_8010db50` - `0x8010DB5C..0x8010DB78`.
- `0x8010DB90` `fn_8010db90` - jump table `0x80322890` read: 0->0, 1->4,
  2->1, 3->2, 4->6, 5->5, 6->3, 7->1, 8->2 (>8 unchanged), matches the Rust
  match.
- `0x8010DE30` `fn_8010de30` - loop/slots/handler ladder.
- `0x8010DFE0`, `0x8010E0A0`, `0x8010E130`, `0x8010E1C0` - handler shape.
- `0x8010E280`, `0x8010E310`, `0x8010E400` - copies/events, four-word check.

`d_basesNP` (`file_select.rs`):
- `0x80615B50` `fn_80615b50` (mode slot then 3 slot scan).
- `0x80615BD0` `fn_80615bd0` (both table branches, `0x32` format arg).
- `0x80615D20` `fn_80615d20` (2-byte `lhzu` + byte at `0x807C6C26`,
  `stbx` clears, result 0/1/2).
- `0x80615F00` `fn_80615f00` (9 animation ids, three slot triples, `0x2C4=2`,
  pane `+0xBB` set).
- `0x80616110`, `0x806161B0`, `0x806178D0`, `0x80617980`, `0x80618100`,
  `0x80618330`.

`d_basesNP` (`character_change_select_base.rs`, `character_change_select_arrow.rs`):
- `0x80601380` `fn_80601380` (two animation ladders, `0x80822958/2998`).
- `0x806023C0` `fn_806023c0` - the `+0x24C` word really is an immediate
  `li r0,0` from `0x80602414` (the `lfs` prints as `r0`); `stfs` at
  `0x80602438` carries the `+0x2EC` float to `+0x234`. (Same immediate
  pattern at sibling bodies storing 1/2.)
- `0x80602460` `fn_80602460` (selected/free/validate).

`d_basesNP` (`point_result_multi.rs`, `point_result_date_file*.rs`):
- `0x8063BC90` `fn_8063bc90` (10-entry pair scan, `10-index`).
- `0x8063C160` `fn_8063c160` (u16 clamp, `*95`/`*100`).
- `0x8063B8D0`, `0x8063BBA0`, `0x8063BBD0`, `0x8063C520`.
- `0x8063CA70` `fn_8063ca70` (four-slot descent from `0x80354E6C`,
  `0x244+0x6EC` / `0x248+0x24C`, `0x924=0x1E/0x28`).
- `0x8063A8C0` `fn_8063a8c0` - `rlwimi` `SH` 0/31/30 with
  `MB=ME=31` do select flags bits 0/1/2.
- `0x8063A740` `fn_8063a740`, `0x8063ABE0` `fn_8063abe0`.
- `0x80636F30` `fn_80636f30` (two 3-word vectors `[a,b,a]`/`[b,a,b]`,
  nodes `+0x2C/0x30/0x34`, `11.0`).
- `0x806377A0` `fn_806377a0` (index clamp, 16-word block, `+0xA0` slot).
- `0x80637050` `fn_80637050` (score/star clamps at 999, panel words
  `+0x70C/0x71C/0x72C/0x73C`). It models the two stack words with separate
  `GuestLocal::new`s; the values are correct, and `0x800B3BE0` only reads the
  pointed-to word.

`d_basesNP` (`model_play_manager.rs`, `model_play_base.rs`):
- `0x80628EA0` `fn_80628ea0` (`+0xB0/+0x27F`, `+0xDC/+0x256`).
- `0x80629460` `fn_80629460` (`+0xE0/+0x295`, row `+0x1D4`).
- `0x80629A30` `fn_80629a30` (packed `[1B8,1BC,1B8,1BC]`, `0x80373D60` block).
- `0x80625560`/`0x806255A0`/`0x806255E0`/`0x80625640` (delete wrappers).

## Unsure

None. `fn_80637050`'s 9-word `GuestLocal` is larger than the two stack words
the original uses (`r1+8`, `r1+0xC`); it is functionally equivalent because
`0x800B3BE0` reads one word, so it was left untouched.
