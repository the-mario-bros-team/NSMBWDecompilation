# Lane AW: remaining medium/low bodies in `src/menus/`

Date: 2026-12-03. Scope: `src/menus/*.rs` only. ELFs used:
`work/dol/main.elf` (0x800-0x802), `work/rels/elf/d_basesNP.elf` (0x806-0x808),
`work/rels/elf/d_profileNP.elf` (0x805). Method: `tools/disasm-ppc.js` with
`LEN`/`STOP=0`, body extent by recursive reading, instruction-by-instruction
comparison with the Rust. Bodies already settled by lanes K, R, AG and AP were
not re-audited (the remaining set was computed by subtracting every address and
`fn_` name those four reports mention from the medium/low doc blocks).

Verification: `cargo check --lib` -> exit 0, **0 errors, 24 warnings** (baseline).

Result: **25 remaining bodies decoded; 1 fixed, 24 correct. 0 unsure.**

Disassembler reminders used below: `lfs`/`stfs`/`fmuls`/`fadds` print FPRs with
`rN` names; `cmpi`/`cmpli` print `crX,<L>,<rA>,<SIMM>`; `bc 12,b` branches when
CR bit `b` is true and `bc 4,b` when it is false (`bc 4,0` = `bge`).

## Fixed

### `fn_80616ea0` - `0x80616EA0` - `src/menus/file_select.rs`
The "index changed" transition used the wrong descriptor. The body materialises
`r31 = 0x80824020` (`0x80616EB8` `lis r31,0x8082`, `0x80616EBC`
`addi r31,r31,0x4020`), then at `0x80616F48` `addi r4,r31,0x2D0` passes
`r4 = 0x808242F0` to the `+0x18` virtual. The Rust passed
`rel(0x8082_41F0)`. The same body's other descriptors prove the base:
`0x80616F94` `addi r4,r31,0x350` = `0x80824370` (Rust `0x4370`), `0x80617000`
`addi r4,r31,0x3D0` = `0x808243F0` (Rust `0x43F0`), `0x80617038`
`addi r4,r31,0x990` = `0x808249B0` (Rust `0x49B0`). Changed the literal to
`0x8082_42F0`. (`0x808241F0` is a real, different descriptor used by the
neighbouring `fn_806169b0` at `0x80616A10`, which is why the copy-paste looked
plausible.) Proof: `0x80616EB8..0x80616EBC`, `0x80616F48`, `0x80616F94`,
`0x80617000`, `0x80617038`.

## Audited, already correct

### `easy_pairing.rs` (`d_basesNP`)
- `0x80612C50` `fn_80612c50` - `cmpi r3,0` + `beq` (`0x80612C58..0x80612C68`),
  signed `cmpi r4,0` + `bc 4,1` (`free <= 0` -> skip) at
  `0x80612C6C..0x80612C70`, then `0x802B9280(this,count)` at `0x80612C74`;
  returns `this` (`0x80612C78`). `abi_call2` matches.

### `file_select.rs` (`d_basesNP`)
- `0x80616590` `fn_80616590` - the whole pad/choice ladder matches:
  `selected >= 3` split at `0x806165C4`/`0x806165C8`; flags&2 path
  `0x806165E4` (`rlwinm 30,30` = `0x2`) with `+0x2A8` store `0x806165EC` and
  the `selected==3`/`+0x2CC` choice `0x806165F0..0x80616614`; flags&8/&4
  override `0x8061663C`/`0x80616654`; the `+0x2A4` compare and `+0x2A8/+0x2A4`
  store at `0x806166D4..0x806166F8`; the `0x800B53A0(0)` gate `0x80616700`; the
  view `+0x20`/`0x900` probe `0x80616740..0x80616758`; `selected<3` slot
  `+0xE4E` store `0x80616764..0x80616780`; the `0x10`/`0x1000` flag ladders
  with `+0x25C`, `+0x2AC`, `+0x2DA` and sounds `0x7A/0x7B/0xA0/0xA1`
  (`0x806167A0..0x806168D4`); descriptors `0x808240F0`, `0x80824170`,
  `0x808241B0`, `0x80824230`, `0x80824270`, `0x80824370` all recomputed from
  `r31 = 0x80824020`. The `fn_80615b50` call is direct because that callee is a
  leaf (`0x80615B50..0x80615BC8`, no `stwu`).
- `0x80616EA0` `fn_80616ea0` - FIXED above. The rest matches: candidate word
  from `+0x2AC` at `0x80616ED0`, `fn_80615e80` calls `0x80616EF4`/`0x80616F20`
  (leaf callee), `+0x2B0` store `0x80616F40`, the `0x800B53A0(0)` gate, the
  `+0x25C` split, `+0x2B4`/`+0x2C8` stores and `0x808243F0`/`0x808249B0`
  (`0x80616F68..0x80617054`).
- `0x80617D70` `fn_80617d70` - the `+0x260` choice ladder
  (`0x80617DB8..0x80617DEC`), `+0x264` store `0x80617E00`, allocator probe
  `0x80617E20..0x80617E38`, the `+0x1D8 |= 0x20` / `0x800B53A0` / `+0xB90`
  block `0x80617E44..0x80617E74` (`0x80109340` and `0x80107F10` are zero-arg
  accessors that overwrite `r3`), and descriptors `0x808246F0`, `0x80824770`,
  `0x808247B0` all match.
- `0x806181B0` `fn_806181b0` - `bl 0x80615E00` then `mr r3,r31` / `bl
  0x80615E40` at `0x806181C4..0x806181CC`; both receive `screen`.

### `mini_game_cannon.rs` (`d_basesNP`)
- `0x8061F620` `fn_8061f620` - `0x8061EC00` under `in_frame`, `0x8061ED70`
  at `0x8061F638..0x8061F640`; loop reads `0x80354E60[slot]` (`0x8061F650`),
  `+0x2DB` byte, `this+id*4+0x290` and `id+3` animation
  (`0x8061F664..0x8061F698`), `+0x280` pane bit set/clear
  (`0x8061F6A0..0x8061F6B4`), and `+0x2E1 = 1` (`0x8061F6CC`).

### `mini_game_wire.rs` (`d_basesNP`)
- `0x806203D0` `fn_806203d0` - base ctor, vtables `0x807D98B0/9930/1018/9960/
  9978/9900`, `+0x218 = actor`, `+0x21C = 0`, `0x8015FC90` block
  `0x80620450`, flag stores `+0x378/379/37A/37C` (`0x806203E8..0x80620470`).
- `0x806204D0` `fn_806204d0` - simple delete guard; `0x802B9280` begins with
  `li r4,0`, so `abi_call1` is observably complete (`0x802B9280..0x802B9284`).
- `0x80620510` `fn_80620510` - `this != 0`, `+0x18` member teardown
  `0x80620534..0x80620540`, positive-free branch `0x80620544..0x80620550`.

### `mode_select.rs` (`d_basesNP`)
- `0x80622E00` `fn_80622e00` - base ctor, vtable `0x807DA178` at `+0x60`,
  `0x800C8950(+0x74)`, vtables `0x807DA1F8/1018/A228/A240`, `+0x21C = actor`,
  `+0x220 = 0`, `0x8015FC90(+0x224,..,0x80825580)`, `+0x26C = 0`, final
  `0x807DA1C8` (`0x80622E18..0x80622E90`).
- `0x80622EB0`/`0x80622EF0` - identical 64-byte delete guards; `abi_call1`
  complete because `0x802B9280` clears `r4`.
- `0x80622F30`/`0x80622F90` - `+0x18` teardown then positive-free branch; the
  extra unreachable `this+0x18` null test at `0x80622FB4` is omitted by the Rust
  and changes nothing.

### `number_of_people_change.rs` (`d_basesNP`)
- `0x80631FE0` `fn_80631fe0` - base ctor, `0x807DDFD0` at `+0x60`, the four
  `0x80006AA0` sub-object calls (`+0xB4/188/25C/330`), `0x800C8950(+0x404)`,
  vtables `0x807DE050/1018/E080/E098`, `0x8015FC90` block with
  `0x808265C8`, `+0x67C/681/682/683/685`, and the 16-word clear order
  `A4,74,84,94,A8,78,88,98,AC,7C,8C,9C,B0,80,90,A0` exactly matches
  `0x80631FF4..0x806320E4`.
- `0x80632950` `fn_80632950` - four `0x80006BF0` gates on `+0xB4/188/25C/330`
  (return 0 on failure) then tail `bl 0x800C9930(+0x404)`,
  `0x80632964..0x806329C8`.
- `0x806331F0` `fn_806331f0` - `[0x8042A028]` player chain (adjusted `+0x5C`
  vcall `+0x28`, then `+0x10` with `0x80371870`), pane `+0x628+slot*4`,
  bit-0 set/clear and `[0x80429F7C]+0x384+slot*4` 0/1 clamp,
  `0x80633204..0x80633308`. Note: after the query vcalls the original re-reads
  the pane pointer and its `+0xBB` byte; the Rust caches both. The callee is a
  player query on a different object, so no listing evidence that the pane word
  can change; left as is.
- `0x80633E90` `fn_80633e90` - the `+0x296` pre-scan (`0x80633EA8..0x80633ED4`),
  `0x806336A0` under `in_frame`, the zero-result path requiring `+0x29A != 0`
  and dispatching `0x80826708` (`0x80633F94..0x8063401C`), and the non-zero path
  with sounds `0x79/0x7A`, `+0x6C8 = 0/1`, `+0x29B` seeds and `0x80826848`
  (`0x80633EE8..0x80633F90`) all match.

### `yes_no_window.rs` (`d_profileNP`)
- `0x805006A0`, `0x805006E0`, `0x80500720`, `0x80500760`, `0x805007A0`,
  `0x805007E0`, `0x80500820` - seven byte-identical 64-byte deleting
  destructors: `cmpi r3,0`/`beq`, `cmpi r4,0`/`bc 4,1` (free `> 0`), then
  `0x802B9280` with `r3 = this` and return `this`
  (`0x805006A8..0x805006DC` and the identical twins). `0x802B9280` discards
  `r4` (`li r4,0`), so `call1` is complete.

## Unsure

None.
