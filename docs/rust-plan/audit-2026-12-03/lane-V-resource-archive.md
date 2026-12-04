# Lane V - `src/resource/archive.rs` (remaining medium/low bodies)

Scope: `# Confidence: medium`/`low` bodies in `src/resource/archive.rs` that
lane G did not settle. Chosen for the U8 member enumeration, heap/cache lists,
RLYT section tables, LZ decoder wrappers, signed int-to-float conversions,
widths and pointer tables. Every verdict is from `work/dol/main.elf`; only this
file was edited.

`cargo check --lib` -> Finished, 0 errors, 24 warnings (the baseline). Other
lanes have unrelated edits in `src/game/{stage,task}.rs` and
`src/world_map/{bgm_sync,spline}.rs`; none were touched.

## FIXED

### `0x802B78A0` - `arc_get_file_array` (medium)
The wrapper builds `{files, capacity, &count}` in that order, not
`{0, files, capacity}`:
- `0x802B78B0` sets `r0 = r1+8` (the count word),
- `0x802B78B4` stores `capacity` at `r1+0x10`,
- `0x802B78BC` stores `files` at `r1+0xC`,
- `0x802B78C8` zeroes `r1+8`, `0x802B78CC` stores `&count` at `r1+0x14`,
- `0x802B78C4` passes `r5 = r1+0xC` as the callback context,
- `0x802B78D8` returns `*(r1+8)`.

The callback confirms it: `0x802B7874` loads `files` from `context+0`,
`0x802B7878` loads `&count` from `context+8`, `0x802B7888` stores
`files[count]`, and `0x802B7894` writes the incremented count back through
that pointer. Rust had the words in the wrong order and returned `context[0]`.
Fixed to `[files, capacity, &count]` with a separate zeroed count local.

### `0x802BFF70` - `fn_802bff70` (medium)
The flush call is `bl 0x802C0010` at `0x802BFFDC` with `r3` still holding
`out`; the four `stfs` stores at `0x802BFFC8..0x802BFFD8` do not change `r3`.
Rust called it through `call0`, which passes no `r3`. Changed to
`call1(FN_802C0010, out)`.

### `0x8026DC40` - `fn_8026dc40` (low)
The scale product rounds in the listing order:
`0x8026DC78` `fmuls f1,f2,f1` = `SCALE_46C4 * this[0x14]`, then
`0x8026DC7C` `fmuls f0,f0,f1` = `SCALE_46C8 * (that)`.
Rust evaluated `SCALE_46C8 * SCALE_46C4 * this[0x14]` left-to-right.
Regrouped to match the two multiplies. (The arm-4 `neg`+`extsb` also wraps
through `i8` in the listing; the table bytes at `0x802FA780..0x802FA761`
are `0x06..0x7F`, so the Rust expression yields the same value - noted, not
changed.)

### `0x802B8450`/`0x802B84B0`/`0x802B8510`/`0x802B8570` - the four LZ completion wrappers (low)
Each wrapper only adjusts `r3` and calls, leaving `r4`/`r5` untouched:
`0x802B8458`/`0x802B8460`, `0x802B84B8`/`0x802B84C0`,
`0x802B8518`/`0x802B8520`, `0x802B8578`/`0x802B8580`. Their callees read
both registers:
- `0x801D6B60`: `0x801D6B7C` `lbz r6,0(r4)`, `0x801D6BB0` `mr r10,r5`,
  `0x801D6C48` `addic. r10,r10,-1`;
- `0x801D68C0`: `0x801D68D4` `lbz r6,0(r4)`, `0x801D6900` `mr r10,r5`;
- `0x801D6F60`: `0x801D6F74` `mr r25,r5`, `0x801D6F84` `mr r29,r4`;
- `0x801D7D50`: `0x801D7D78` `mr r30,r4`, `0x801D7D80` `mr r29,r5`.

Rust exported only `this` and called through `call1`, so the guest saw stale
`r4`/`r5`. Added `src`/`len`, forwarded via `call3`, and updated the nearby
doc/`# Confidence` text. No in-tree callers, so this only completes the ABI.

## CORRECT (decoded, no change)

- `0x8026F2D0` `fn_8026f2d0` (medium): dispatch `0x8026F2D8..0x8026F308`;
  case 2 `0x8026F328..0x8026F340`; base-128 loop `0x8026F350..0x8026F370`;
  cases 4/5 `0x8026F3C8..0x8026F424` (`extsh` at `0x8026F3F4`/`0x8026F40C`,
  `mullw`/`srawi` at `0x8026F41C`/`0x8026F420`, `lha` at `0x8026F3C0`), and
  the two table calls `0x8026F394`/`0x8026F3AC` all match.
- `0x8026DE90` `fn_8026de90` (medium): `0x8026DE94` `stw r0,0x108(r3)`, then
  `0x8026DE98` tail-branches to `0x802756E0` with `r3` unchanged.
- `0x8026F770` `fn_8026f770` (medium): close/clear `0x8026F794..0x8026F7B4`;
  open `0x8026F7C4`; flag `0x8026F7DC`; header `0x8026F7E4`; cwd copy
  `0x8026F838..0x8026F878`; separator copy `0x8026F888..0x8026F8D0`;
  terminator/store `0x8026F8E4..0x8026F904`. The Rust matches, including the
  listing's "last segment is only stored if a separator follows" shape.
- `0x802B6740` `fn_802b6740` (medium): head `0x802B6760`, key `+8`
  `0x802B676C`, compare `0x802B6770`, payload `+0x88` `0x802B677C`.
- `0x802B6860` `fn_802b6860` (medium): guard `0x802B6874/0x802B687C`, root
  heap `0x802B6884`, call `0x802B6888`, clears `0x802B6890..0x802B6898`.
- `0x802B6320` `fn_802b6320` (medium): head `0x802B6334`, owner `0x802B6338`,
  key `0x802B635C`, slot `0x802B6368`, unlink `0x802B6374`, clears
  `0x802B6378..0x802B6380`.
- `0x802B8B80` `fn_802b8b80` (medium): base call `0x802B8B9C` (callee ignores
  `r4`), stores `0x802B8BB0..0x802B8BD0`, lock/append/unlock
  `0x802B8BDC..0x802B8BF4`.
- `0x802B9650`/`0x802B9660`/`0x802B9670` (medium): each loads `+0x10` into
  `r3` and tail-branches (`0x802B9650..0x802B9654`, `0x802B9660..0x802B9664`,
  `0x802B9670..0x802B9674`); `r4`/`r5` are forwarded untouched, matching
  `call1`/`call1`/`call3`.
- `0x802B9730` `fn_802b9730` (medium): drain call `0x802B9744`; second call
  `0x802B9758` with `r3=this`, `r4=0x802C9720`, `r5=this`.
- `0x802B4B50` `fn_802b4b50` (medium): kind `0x802B4B60`; palette call args
  `0x802B4B90..0x802B4BB0`; non-palette `0x802B4BC0..0x802B4BD4`; texel
  conversion `0x802B4BD8..0x802B4C1C`; float order `0x802B4C08..0x802B4C20`.
  Verified the `rlwinm` fields in PPC numbering: `0x802B4BA0` = `(flags>>25)&3`,
  `0x802B4BA8` = `(flags>>23)&3`, `0x802B4BAC` = `(flags>>26)&1`,
  `0x802B4BF4` = `(flags>>20)&7`, `0x802B4BFC..0x802B4C18` = bits 19/18/17 and
  `(flags>>15)&3` - all match.
- `0x802B4D30` `fn_802b4d30` (medium): `lfs` constants at `0x802B4D3C`/
  `0x802B4D48`, vtable `0x802B4D58`, `stfs` at `0x802B4D60..0x802B4D74`,
  `call3` at `0x802B4D80`, GX call `0x802B4D88`. Rust stores the same bits
  through `u32`.
- `0x802B7310` `fn_802b7310` (medium): head `0x802B7324`, listener `+8`
  `0x802B733C`, `r4/r5/r6` `0x802B7340..0x802B7348`, slot `+0x44`
  `0x802B7350`.
- `0x802BE470`/`0x802BE4A0`/`0x802BE4D0`/`0x802BE500` (medium): the
  `frsp f1,f1` narrowing is at `0x802BE484`, `0x802BE4B4`, `0x802BE4E4`,
  `0x802BE504`. `0x802BE470` calls the `0x802E8620` thunk entry
  (`0x802E8868: b 0x802E8620`); calling `0x802E8620` directly is equivalent.
- `0x802B5CC0` `fn_802b5cc0` (medium): section `0x802B5CD4`, table
  `0x802B5CE4`, index stride `0x802B5CF8`, `+0x15` `0x802B5D04`, slots
  `0x802B5D1C`/`0x802B5D44`, 16-bit hit update `0x802B5D58..0x802B5D60`.
  (The 0x3C arm adds without the 16-bit mask, but the count is a `u16`, so the
  maximum 0xFFFF makes both forms identical.)
- `0x802B5DA0` `fn_802b5da0` (medium): head `0x802B5DB4`, node `+8`
  `0x802B5DCC`, call `0x802B5DD8`.
- `0x802B5E50` `fn_802b5e50` (medium): first scan `0x802B5E74..0x802B5EA8`;
  `found` `0x802B5EC8..0x802B5ED0`; hits `0x802B5ED4..0x802B5EE0`; slot
  bound `0x802B5F00`; handle slot `0x802B5F10..0x802B5F28`; second scan
  `0x802B5F3C..0x802B5F64`; window store `0x802B5F84..0x802B5F8C`; hit
  increment `0x802B5F94..0x802B5F98`; four-word copy `0x802B5FB4..0x802B5FD8`;
  window copy `0x802B5FE8..0x802B6094`; hits store `0x802B6094`.
- `0x802B8420` `fn_802b8420` (medium): stores `0x802B842C`/`0x802B8430`,
  `addi r3,r3,12` `0x802B8434`, `bl 0x801D6880` `0x802B8438`. The callee reads
  only `r4` (state cursor), so `call2(state, output)` is exact.
- `0x802B7830` `arc_count_files` (medium): zero at `0x802B7840`/`0x802B784C`,
  callback `0x802B7844`, context `0x802B7848`, return `0x802B7858`.

## UNSURE

None.

## Verification

`cargo check --lib` -> Finished, 0 errors, 24 warnings.
