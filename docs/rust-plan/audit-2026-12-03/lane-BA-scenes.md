# Lane BA audit: remaining `medium`/`low` bodies in `src/scenes/`

Status: re-inventoried the folder, decoded the **7** bodies not covered by
lanes M/P, and found **no listing-proven difference**: 0 FIXED, 0 left
unaudited. No file was edited. `cargo check --lib`: 0 errors, 24 warnings
(baseline).

ELFs: `work/dol/main.elf` (`0x800E2220`, `0x80101AA0`) and
`work/rels/elf/d_basesNP.elf` (`0x807AADD0`, `0x807AAF40`, `0x807AB100`,
`0x807B8B90`, `0x807B6D60`). Decoder: `tools/disasm-ppc.js`, `STOP=0`.

## Re-inventory

A strict scan for blocks whose value line begins `/// medium` or `/// low`
finds **52** blocks (51 medium, 1 low; the mixed `high for code / low for
role` blocks in `scene.rs:380`, `scene.rs:405`, `sc_boot.rs:212`,
`sc_boot.rs:358`, `sc_stage.rs:295` start with `high` and are out of scope).
Lane P settled 45; the remaining 7 are the
bodies below. They are the only `medium`/`low` blocks without a lane-P entry.

## Verdicts

### `score_mng.rs` `scene_play_sound` — `0x800E2220` (medium) — CORRECT

- `0x800E2228` `cmpi cr0,6,r6,-1` + `0x800E2248` `bc 12,2` -> early-out on
  `cue == -1`.
- `0x800E2250` `mr r3,r6`, `0x800E2254` `bl 0x8005FB90`: lookup takes the cue.
- `0x800E2260` `lwz r12,0x60(r3)` / `0x800E2264` `lwz r12,0xE0(r12)` /
  `0x800E2268`+`6C` `bcctr` keeps `r3 = object`, so the virtual receiver is
  the object, as Rust passes it.
- `0x800E2270` `cmpi r3,0` / `0x800E2278` `li r30,0`: a non-zero virtual
  result forces id `0`, matching `resolved = 0`.
- `0x800E227C`+`2284` build table `0x802F2F08`; `0x800E2288` `r3 = r28`
  (receiver), `0x800E228C` `lwzx r4` (entry), `0x800E2290` `r5 = r30`
  (resolved), `0x800E2294` `r6 = 0`, `0x800E2298` `bl 0x800B3540`.
- `0x800E229C` `cmpli r29,5` / `0x800E22A0` `bc 4,0`: unsigned `index < 5`.
  Small path uses table `0x802F2F30` (`0x800E22AC`/`22B0`), `r4 = resolved`
  (`0x800E22A8`), `0x800E22B4` `bl 0x80060690`. Else `0x800E22BC..C8` sets
  `r3 = resolved, r4 = 1, r5 = 1`, `bl 0x80060460`.

### `sc_game_setup.rs` `fn_807aadd0` — `0x807AADD0` (medium) — CORRECT

- Loop is three iterations: `0x807AADD8` `li r0,3`, `0x807AAE00`
  `mtspr ctr,r0`, `0x807AAE70` `bc 16,0`.
- `0x807AADE8` `lfs f2,0x738(r4)` with `r4 = 0x807D0000` -> plane word at
  `0x807D0738`. Rust reads it as `u32`; the only consumers are
  `0x807AAE24`/`0x807AAE3C` `stfs f2`, so the stored bits are identical.
- `0x807AAE08` `lwz r4,0xDC(r6)`, with `r6 = actor` then `+4` at
  `0x807AAE68`; guard `0x807AAE0C` `lbz 0xE49(r4)` / `0x807AAE14` `beq`.
- `0x807AAE18` `lwz r0,0xE8(r3)` (actor still in `r3`), `0x807AAE1C`
  `lwz 0xDDC(r4)` (destination), `0x807AAE20` `add r4,r0,r7` with
  `r7 = i*4` (`0x807AAE6C`), `0x807AAE28` `lwz 0x26C(r4)` (source).
- Stores: `0x807AAE2C`/`30`/`34` -> dest `+0x2C` = src `+0x90`,
  `+0x30` = src `+0xA0`, `+0x34` = plane; `0x807AAE40`/`44`/`48` and
  `0x807AAE64` -> `+0x44` = src `+0x84`, `+0x48` = src `+0x98`.
  The `lfs`/`stfs` pairs are bit-preserving, so the `u32` moves match.

### `sc_game_setup.rs` `fn_807aaf40` — `0x807AAF40` (medium) — CORRECT

- `0x807AAF54..64`: `r4 = [0x8042A028]`, `r3 = [0x80429F7C]`; `0x807AAF6C`
  `r28 = managers+4`, `0x807AAF74` `r27 = screen+4`.
- `0x807AAF7C` `mr r3,r26` / `0x807AAF80` `bl 0x800B4710`; `0x807AAF88`
  `bc 4,2` skips a non-zero result.
- `0x807AAF8C` `lwz r3,4(r28)` (manager at `managers + 4 + i*4`),
  `0x807AAF90` `lwzu r12,0x5C(r3)` (vtable word at `manager+0x5C`, and
  `r3 = manager+0x5C`), `0x807AAF94` `lwz r12,0x28(r12)`.
- `0x807AAFA0` `lwz r12,0(r3)` (result object vtable), `0x807AAFA4`
  `r4 = 0x80371870`, `0x807AAFA8` `lwz 0x10(r12)`; `0x807AAFB4..BF8`
  select `1`/`0` from the result.
- `0x807AAFD0` `cmpi r26,4` bounds the three iterations; the store
  `0x807AAFBC`/`C4` uses `0x384(r27)` -> `screen+0x388+(i-1)*4`.

### `sc_game_setup.rs` `fn_807ab100` — `0x807AB100` (medium) — CORRECT

- `0x807AB11C` `bl 0x807AADD0` with `r3 = screen`.
- `0x807AB120` `[screen+0xE8]`; `0x807AB124`/`2C` `0x2DB` zero returns.
- `0x807AB130`/`38`: `0x2DC == 0` branches to `0x807AB168` (choice arm).
  The other arm `0x807AB13C..164` calls `0x801017D0(0,0)` and pushes
  `0x80833860` through `screen+0x74` slot `0x18` — matches Rust's `else`.
- `0x807AB168` `lwz r5,0x2A4(r3)`, `0x807AB178` `extsb r29,r5`;
  `0x807AB170`/`17C` store `[screen+0xD0]+0x26C = 0`; `0x807AB184`
  `stb 1,0x108(screen)`.
- `0x807AB180` `cmpi r29,2` + `0x807AB188` `bc 12,1` is the signed
  `selected > 2` test, i.e. Rust's `selected < 3` fallthrough.
- Player path: `0x807AB194..1A0` clears mask `0x70` (`rlwinm 0,28,24`);
  `0x807AB1A4`/`1B0` test `0x2DD`; `0x807AB1B8` `rlwinm r4,r29,0,24,31`
  (low byte) -> `0x800E1940`; `0x807AB1C8` -> `0x800E1840` with the
  sign-extended `r29`.
- Other path: `0x807AB1D0..1E4` writes five `5`s to `0x80354E90/94/9C/98`;
  `0x807AB1E8` `bl 0x80060EF0` (its body `0x80060EF0` starts with
  `lis r3`, so the live `r3` is dead); `0x807AB1F0..1F8` sets bit `0x10`;
  `0x807AB204`/`208` tests `== 3`; `0x807AB20C..214` is
  `(v & ~0x40) | 0x30`, `0x807AB21C..224` is `(v & ~0x20) | 0x50`
  (`& 0xFFFFFFBF | 0x30` / `& 0xFFFFFFDF | 0x50`).
- Both arms reach `0x807AB228..240`, descriptor `0x80833660`.

### `sc_stage.rs` `fn_807b8b90` — `0x807B8B90` (medium) — CORRECT

- `0x807B8BA0` `bl 0x80164B30`, `0x807B8BA4` `stw r3,0x10(r1)`: the frame
  word is the call result.
- `0x807B8BA8` `r3 = r1+0x10` (frame), `0x807B8BAC` `r8 = r1+0x0C`,
  `0x807B8BB0` `r9 = r1+0x08`, `0x807B8BB4..BC0` `r4..r7 = 0`,
  `0x807B8BC4` `bl 0x80253E60`. That callee (`0x80253E60`) writes
  `r8`/`r9` only when non-null (`0x80253EB4/EB8`, `0x80253EC4/EC8`) and
  writes `r4..r7` only when non-null, so the four nulls and the two
  single-word outputs match.
- `0x807B8BD0` `lwz r6,[0x8042A480]`, `0x807B8BE0` `lwz r6,0(r6)` (screen).
- `0x807B8BEC`/`8BF4` `lhz 4(r6)`/`lhz 6(r6)`; `0x807B8BF8` `lfd 2^52`;
  `0x807B8C04`/`8C18` `fsubs` produce `f3`/`f4` (unsigned halfword -> f32).
- `0x807B8BD8` `lfs f1,0x808(r5)` with `r5 = 0x807D0000` -> `0x807D0808`;
  `0x807B8BE8` `fmr f2,f1`. `0x807B8C08` `lfs f5,0xC(r1)` (the
  `r8` output), `0x807B8C10` `lfs f6,0x8(r1)` (the `r9` output).
- `0x807B8C1C` `bl 0x801C9C10`. The `r3 = 0x43300000` left over at
  `0x807B8BCC` is dead: `0x801C9C10` starts `lwz r3,-0x4EF8(r2)`.
  Rust's `0` for that slot is therefore equivalent.
- Second call `0x807B8C20..38`: reloads `[0x8042A480]` and `[.]`, sets
  `r3 = r4 = 0`, `r5 = lhz +4`, `r6 = lhz +6`, `bl 0x801C9C60`. The reload
  cannot see a change: `0x801C9C10` writes only its own GX object.

### `sc_stage.rs` `fn_807b6d60` — `0x807B6D60` (medium) — CORRECT

- `0x807B6D68`/`D70` `r4 = 0x8081FE60`; `0x807B6D78` `r31 = name`;
  `0x807B6D7C` `r5 = name`; `0x807B6D80` `r3 = r1+8`; `0x807B6D84`
  `crxor 6,6,6`; `0x807B6D88` `bl 0x802E17DC` — `(buffer, fmt, name)`.
- `0x807B6D8C` `r3 = r1+8`, `0x807B6D90` `bl 0x8016B410`; `0x807B6D98`
  `bc 12,2` skips when the archive test is false; `0x807B6D9C` `r3 = name`,
  `0x807B6DA0` `bl 0x80101E20`.
- The formatter buffer is `r1+8 .. r1+0x2C` inside the `0x30` frame, i.e.
  the 9-word (`0x24`-byte) `GuestLocal` Rust allocates.

### `sc_stage.rs` `fn_80101aa0` — `0x80101AA0` (medium) — CORRECT

- `0x80101AD0` `lwz r0,-0x5478(r13)` (mode), `0x80101AD4`
  `lwz r31,-0x54B8(r13)` (limit object), `0x80101AD8`/`DC`/`E0`: return
  unchanged unless `mode != 0`.
- `0x80101AE4` `lwz r3,-0x58B0(r13)` (world); `0x80101AEC`
  `lfs f31,-0x5F50(r2)` (margin); `0x80101AF0` `addis r3,r3,9`,
  `0x80101AF4` `lfs f30,-0x160(r3)` -> `world+0x8FEA0` (step).
- Outer do/while: `0x80101B64` call `0x800789A0`, `0x80101B6C`
  `fsubs f0,f1,f31`, `0x80101B70` `fcmpo f29,f0`, `0x80101B74`
  `bc 12,0` (value < lower); `0x80101B78` call `0x80078B40`,
  `0x80101B80` `fadds f0,f31,f1`, `0x80101B84` `fcmpo`, `0x80101B88`
  `bc 12,1` (value > upper); otherwise `0x80101B8C` returns.
- Inner correction: `0x80101AFC` call `0x800789A0`, `0x80101B04`
  `fcmpo`, `0x80101B08` `bc 4,0`; `0x80101B0C` `fadds` (+step);
  else `0x80101B14` call `0x80078B40`, `0x80101B20` `bc 4,1`,
  `0x80101B24` `fsubs` (-step). Matches `lower <= value` /
  `upper < value`.
- `0x80101B28` increment; `0x80101B2C` `cmpi r30,1` + `0x80101B30`
  `bc 4,1` skips the break checks while `iterations <= 1`.
  `0x80101B34`/`3C` `mode == 1`; `0x80101B40`/`48` `0x120C == 1`,
  `0x80101B4C`/`54` `0x120D == 0x17`, `0x80101B58`/`60`
  `0x120E == 0`; `0x80101B8C` returns `f29`.

## Notes / not changed

- `fn_807aadd0` and `fn_807aaf40` only differ from Rust in register width
  choices that are bit-identical (`lfs`/`stfs` vs `read_u32`/`write_u32`),
  so no edit.
- `fn_807b8b90` passes `0` where the original leaves `0x43300000` in the
  ignored `r3`; the callee's first instruction overwrites `r3`, so no edit.
- `fn_80101aa0` keeps the existing `f64` host signature; the body's
  `fadds`/`fsubs` roundings are reproduced by the `as f32 as f64` casts.
  The signature itself is a caller-side choice, not decided in this body.
- Out of scope but noted: the mixed blocks at `scene.rs:380`, `scene.rs:405`,
  `sc_boot.rs:212`, `sc_boot.rs:358`, `sc_stage.rs:295` begin with `high`
  and only qualify a role as `low`/`medium`.

## Verification

- `cargo check --lib`: 0 errors, 24 warnings (baseline), exit 0.
- No edits; `git status --short src/scenes` is empty. The only working-tree
  changes are other lanes' `src/framework/homebutton.rs`, `src/game/worldmap.rs`,
  `src/game_data/nand_thread.rs`.
