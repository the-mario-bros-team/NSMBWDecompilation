# Lane AP: remaining medium bodies in `src/menus/`

Date: 2026-12-03. Scope: `src/menus/*.rs` only. ELFs used:
`work/dol/main.elf` (0x800-0x802), `work/rels/elf/d_basesNP.elf`
(0x806-0x808), `work/rels/elf/d_en_bossNP.elf` (0x80C). Method:
`tools/disasm-ppc.js` with `LEN`/`STOP=0`, body extent by recursive reading,
instruction-by-instruction comparison. Bodies already settled by lanes K, R and
AG were not re-audited. No file outside `src/menus/` was touched.

Verification: `cargo check --lib` -> exit 0, **0 errors, 24 warnings** (baseline).

Result: **1 body fixed**, 33 audited as correct.

Disassembler reminders used below: `lfs`/`stfs`/`fadds` print FPRs with `rN`
names; `cmpi`/`cmpli` print `crX,<rA>` in the second field; `bc 4,b` branches
when CR bit `b` is false (`bc 4,0` = `bge`, `bc 4,1` = `bgt`, `bc 4,2` = `bne`),
`bc 12,b` branches when it is true.

## Fixed

### `fn_8063cd50` - `0x8063CD50` - `src/menus/point_result_multi.rs`
The per-slot record is reached through one more pointer load than the Rust had.
The image does:

- `0x8063CDB8` `lwz r0,0x244(r27)` -> split-screen table pointer;
- `0x8063CDBC..0x8063CDC0` `add r3,r0,r26` / `lwz r3,0x6EC(r3)` -> the record
  word at `table + index*4 + 0x6EC` is itself a **pointer** to the object whose
  `+0xBB` pane byte is read/written at `0x8063CDC4..0x8063CDF8`.

The Rust used `read_u32(screen + 0x244) + index + 0x6EC` as the object address,
i.e. it read/wrote `+0xBB` of the table slot instead of `+0xBB` of the record it
points to. Changed to dereference the `+0x6EC` word. The same shape is already
used correctly by `fn_8063b900` at `0x8063B900` (`read_u32(table + index*4 +
0x6EC)`). The rest of the body (`+0x950` pair from `0x807C8070/74`,
`+0x928/+0x92C` counters, `+0x940`, `+0x8B0 = 1`, tail `0x8063B900`) matches
`0x8063CD64..0x8063CE24`.

## Audited, already correct

### `point_result_date_file.rs` / `point_result_multi.rs` (`d_basesNP`)
- `0x80636900` `fn_80636900` constructor: vtables `0x807DF470/4F0/520/538/4C0`,
  `0x802DC9A0(+0x208, 0x8060F590, 0x8060C0F0, 0x128, 4)`, interface context
  `0x80826AA0` at `+0x6C0..`, `+0x8AC = 0` (`0x80636900..0x806369CC`).
- `0x8063B370` `fn_8063b370` constructor: `0x807E0580/600/630/648`, context
  `0x80826FA0`, final `0x807E05D0`, `+0x91C = 0` (`0x8063B370..0x8063B41C`).
- `0x8063D2B0` `fn_8063d2b0` score write-back: `rlwinm 0,26,26` tests
  `0x80429F80 & 0x20`; both accessors `0x800CE620` / `0x800CE660`; the
  `mulhwu 0x51EB851F` + `>>5` is the u32 `/100` at `0x8063D2F8..0x8063D310`
  and `0x8063D350..0x8063D368`; the `0xA8`/`0x2A`/`10` loops match.

### `model_play_date.rs` / `model_play_manager.rs` (`d_basesNP`)
- `0x80626810` `fn_80626810` constructor: `0x807DB260/2E0/310/328/2B0`,
  context `0x80825A08`, `+0x278 = 0` (`0x80626810..0x806268BC`).
- `0x80627080` `fn_80627080`: `+0x27C == 4` gate, 16-word matrix built from
  `+0x90/+0xA0` and `+0x84..+0xB0` with word 3 unwritten, `0x800B37E0(record,0)`,
  `0x8016C890(0x807DB238,0,record,0,0)` (`0x80627080..0x8062715C`).
- `0x80627C40` `fn_80627c40` constructor: `0x807DB5E8/668/698/6B0/638`,
  context `0x80825AA0`, `0x80006AA0(+0xE4)`, bytes `+0xA7C/+0xA80`, thirteen
  words `+0xB0..+0xE0` (`0x80627C40..0x80627D24`).

### `warning_manager.rs` / `warning_other.rs` / `warning_yo_ko.rs` / `warning_battery.rs` (`main.dol`)
- `0x8010DB30` `fn_8010db30`: `stb 1,0xB8C`, `lwzu r12,0xB0C` adjusted
  receiver + slot `+0x18`, event `0x80374FC8` (`0x8010DB30..0x8010DB4C`).
- `0x8001A010` `fn_8001a010`: guard is `bne` (`0x4082`) so the notify runs when
  `0x800C9610(layout,-1)` returns 0; `[this+0x19C]` vtable `+0x18`,
  `r3 = this+0x19C`, `r4 = 0x803523F8` (`0x8001A010..0x8001A064`).
- `0x8001A6B0` `fn_8001a6b0` constructor: `0x80300F1C/0F58/802FEAF8/0F88/0FA0`,
  `0x8015FC90(+0x1B4,+0x1A0,+0x1A4,0x803524F8)`, `+0x1E4`, final `0x80300F28`,
  `+0x1E8` (`0x8001A6B0..0x8001A758`).
- `0x80015D60` `fn_80015d60` constructor: scene `0x802FFADC`, layout `+8`,
  members `0x802FFB18/802FEAF8/802FFB48/802FFB60`, context `0x80351EF8`,
  `0x802DC9A0(+0x254,0x80015E30,0x8000FBF0,0xC,4)`, `+0x284 = 0`
  (`0x80015D60..0x80015E28`).
- `0x800162C0` `fn_800162c0`: `+0x285` guard then tail `0x80006EA0` with `+8`
  (`0x800162C0..0x800162D4`).
- `0x8010E1C0` `fn_8010e1c0`: `0x8010DB50` guard, `+0x25A/+0x446/+0x632`
  ladder to `0x80019D70(+0x74)`/`0x80019080(+0x260)`/`0x8001AA90(+0x44C)`,
  else `+0xB68 = 5` + vcall `+0x18` with `0x80374EC8`
  (`0x8010E1C0..0x8010E25C`).
- `0x8010E310` `fn_8010e310`: `0x80017340(+0x8DC)`, `+0xB09` guard, the
  `+0xB70 -> +0xB6C -> +0xB68` shift, `r13-0x53A4 = 0`, `0x800B45A0` (which
  sets `r3/r4` itself), `+0xB48` event then `+0xB4C -> +0xB48`, four
  `+0xB7C/+0xB80/+0xB84/+0xB88 == 4` tests and `+0xB8E = 0`
  (`0x8010E310..0x8010E3D0`).

### `pre_game.rs` (`d_en_bossNP`)
- `0x80C4FF10` `fn_80c4ff10`: 2x2 snapshot of `+0x294`/`+0x2C8` slots
  (`0x80C4FF44..0x80C4FFF8`), `0x80315B98 != 1` restore loop with tables
  `0x80C59108`/`0x80C59248` and counts `0x80C59258`/`0x80C5926C`
  (`0x80C5003C..0x80C50188`), scene calls `0x800C93D0` (1,3,4..7),
  `0x800C92F0(manager,0,0)`, `+0x2E1 = 1` (`0x80C50188..0x80C501E4`);
  mode-1 block `0x800CDC60`, two `0x800C9A60(..,0x66,0x2D,0)`,
  `0x802AE3D0`, delta `(base-(off2-off0))*[0x80C59280]`, four object x
  updates, `+0x2E3/+0x2E4` (`0x80C501F4..0x80C50328`); final two ten-slot
  `+0x20C..0x230` clears, `0x800C9560`, and the `[manager+8]` vtable
  `+0x10` call with receiver `manager` (`0x80C5032C..0x80C50410`).

### `character_change_select_base.rs` / `character_change_select_contents.rs` (`d_basesNP`)
- `0x80602DB0` `fn_80602db0`: `cmpli` mode test, `player_actor` chain
  (`0x8042A028`, `+4`, `+0x5C` vtable `+0x28`), `+0x10` probe with
  `0x80371870`, sound `0x79`/`0x7F`, `states[slot] = 1`, descriptor
  `0x80822B98` (`0x80602DB0..0x80602EB0`).
- `0x80603260` `fn_80603260`: `-1` slot + `0x80822B98`; `0x806026F0`;
  `0x80377C88` player `+0x20/0x900`; flag bit `0x8` -> `+0x2A0=5`,
  `preview+1`, owner `+0x258=1`, `0x80822CD8`; flag `0x4` -> `+0x2A0=4`,
  `preview-1`, owner `0x258=2`; `0x807C66B0` duplicate ladder 3/2/1;
  counter clamp `+0x2E8`, sound `3` via `0x8019BA20`, descriptor `0x80822D18`
  (`0x80603260..0x806034BC`).
- `0x80603C60` `fn_80603c60`: `0x800B53A0` guard, sound `0x7A`, counter
  decrement/clamp at 0, `0x80822E58`; else `+0x299`, `+0x269` via
  `+0x80+preview*4`, `+0x74 -> +0x29F`, slot `-1`, `0x80822ED8`
  (`0x80603C60..0x80603D44`).
- `0x80602C20` `fn_80602c20`: `+0x299` gate, `cmpli` mode, state word `== 3`,
  `0x806027E0`/`0x806027C0`, `(screen + [+0x2DC]*0xC) + 0x2A4..0x2AC`,
  actor vector writes `+0x25C/+0x22C..+0x234/+0xAC..+0xB4`,
  `0x80822E18`; else `mode==3 || slot<0` -> `0x80822B18`, otherwise
  `0x80822C58` (`0x80602C20..0x80602D64`).
- `0x80602EE0` `fn_80602ee0`: `0x80602460 != 0` -> `0x80822B18`; `== 0` ->
  `0x80377C88[slot]` vtable `+0x20/0x900`, sound `0x79`, `0x80822B98`
  (`0x80602EE0..0x80602F90`).
- `0x80605400` `fn_80605400` constructor: `0x807D1EB0/1F30/1F60/1F78/1F00`,
  context `0x80822F60`, `+0x29C = 0`, `+0x288 = [actor+4] & 0xF`
  (`0x80605400..0x806054B8`).
- `0x806057B0` `fn_806057b0`: `+0xF4` gate, vcall `+0x14` with `0x807D1E78`,
  `0x800C8FB0(0x807D1D6C,1)`, `0x800C90F0(0x807D1D7C,0x807C66E0,1)`,
  `0x80007220 -> +0x248`, and `0x800C8D60/8E40/8EB0` with counts `2/8/4`
  (`0x806057B0..0x80605888`).

### `continue_.rs`, `number_of_people_change.rs`, `mode_select.rs`, `file_select.rs`, `sequence_bg.rs` (`d_basesNP`)
- `0x80609F90` `fn_80609f90` constructor: `0x807D30F0/3170/31A0/31B8/3140`,
  context `0x808232C0`, `+0x2D4 = 0` (`0x80609F90..0x8060A03C`).
- `0x80633730` `fn_80633730`: mode block `0x80429F7C`, `0x80429F80 & 0x10`,
  four seat/status pairs from `0x80354E60` and `+0x384..0x390`, `0x80633350`,
  per-record `+0x64C` model lift by `0x807C7CF0`, `+0x25C/+0x2F0` from
  `0x807C7CAC`, `+0x21C/+0x220` panes and the `+0x61C/620/624/604/608`
  mode ladders including `0x800CDC60`/`0x800C9A60(...,2,0x1C,0)`
  (`0x80633730..0x80633AD0`).
- `0x80633B20` `fn_80633b20`: `+0x687/+0x688`, clips `1/0`, loop `1..count`
  over `screen+4+slot*4` (`+0x74`/`+0xA4`), zero word `0x807C7C9C`,
  four `[+0x64C]+0x128 -> +4` vcall `+0xAC`, mode-3 `+0x26A`
  (`0x80633B20..0x80633C44`).
- `0x80623860` `fn_80623860`: `0x800C9610(+0x74,-1) == 0` gate, `+0x26D = 0`,
  `+0x26F = 1`, `0x80825580` (`0x80623860..0x806238C4`).
- `0x80615460` `fn_80615460` constructor: `0x807D6750/67D0/6800/6818/67A0`,
  context `0x80824030`, `+0x2D8 = 0`, `+0x2D4 = [actor+4] & 0xF`
  (`0x80615460..0x80615518`).
- `0x80640240` `fn_80640240`: null-terminated `0x807E1970` name table,
  `0x800046B4`, two `0x802E1A68` (`0x807E19F4`, name), `0x800DF180` with
  `[0x8042A038]+4` and `0x807E19E0`, pane index `0x807C81A4`, vcall `+0x68`,
  `0x802B3300`, `0x802B4C60` (`0x80640240..0x80640324`).
- `0x80634090` `fn_80634090`: `count-1` `+0x296` scan from `screen+4` (`+0x74`),
  `0x806336A0` (ignores `r3`), cue `0x79`/`0x7A`, `+0x6C8 = 0`, `1..count`
  `+0x29B` loop, `0x80826848` (`0x80634090..0x80634188`).
- `0x806344E0` `fn_806344e0`: pad record `[0x80429F50]+idx*4+4`, bit `0x8`/`0x4`
  swap of `+0x6C8`, probe `[0x8042A468]+0x20/0x900`, cue ladder
  `0x79/0x7A/0x323/0x324` with `0x80429F80 & 0x10` and `[+0x64C]+0x238`,
  `+0x6CC/+0x6C8` swaps, `0x80826788`/`0x80826808`
  (`0x806344E0..0x80634680`).
- `0x80617440` `fn_80617440`: pad bits `0x8`/`0x4` with the
  `+0x2B4`-skip and `+1/+2` growth guards, `0x800B53A0(0)` and
  `[0x8042A468]+0x20/0x900` probes, `+0x2BC/+0x2B8` stores, descriptors
  `0x80824470`/`0x808244F0`/`0x808245B0` (`0x80617440..0x806175B8`).
- `0x80617B00` `fn_80617b00`: `+0x25C` selects `0x80615BD0(screen,2|4)`,
  `0x800C9380(+0x74,0x17)`, `0x800C92F0(+0x74,0xF,0)`
  (`0x80617B00..0x80617B60`).
- `0x80618420` `fn_80618420`: `0x801953A0(...,0xA2,1)`, timer decrement,
  `0x800E0450` non-zero skip, `+0x78` pending -> `+0xB8F=1`/`+0xB50`, else
  window `+0x222 == 0` and timer `< 0` -> `0x808248F0`
  (`0x80618420..0x806184CC`).
- `0x80633D00` `fn_80633d00`: mode-3 player scan with `0x800B4710` and
  `0x8010E600`, count `<` required -> `0x80826688`, mode-3
  `0x806333D0` + `0x808266C8`, else `0x80826748`
  (`0x80633D00..0x80633E3C`).

## Unsure

None. Only one stale-doc mismatch was seen and it was resolved from the listing
(`fn_8063cd50`'s record is a pointer, not an inline table slot); the doc comments
were left untouched as the audit is listing-driven and comment churn is out of
scope.
