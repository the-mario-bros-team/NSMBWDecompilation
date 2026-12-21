# Lane AE audit: remaining `# Confidence: medium` bodies in `src/world_map/player.rs` and `src/world_map/sub_player.rs`

Scope: every medium/low body in the two files that neither lane A nor lane X settled.
Cross-checking the 88 medium markers against the two lane reports leaves **9** bodies
(no `low` markers exist), so fewer than the 20-body cap remained and all 9 were audited.
Each body was decoded whole (`STOP=0`) and compared instruction by instruction with the
Rust. Only listing-proven differences were changed.

ELF: `work/rels/elf/d_basesNP.elf` for eight bodies; `0x80101170` is main.dol, so its
listing came from `work/dol/main.elf` (still the shipped image).

## FIXED

### 0x8077FA10 - `fn_8077fa10` (sub_player.rs)
Verdict: FIXED. The alignment-distance call passed the actor base instead of its position.
- `0x8077FA2C mr r30,r3` saves `this`.
- `0x8077FAB4 addi r3,r30,172` sets `r3 = actor + 0xAC` (the `+0xAC..+0xB4` position).
- `0x8077FABC addi r4,r1,8` passes the local target vector; `0x8077FAC4 bl 0x80160AE0`.
- `call_f32x3_u32x2_f64` maps its two word arguments to `r3`/`r4` (verified against the
  sibling `0x807BF760` body: `addi r3,r30,0x4BC` / `addi r4,r1,8`), so the body was
  measuring from `actor` rather than `actor + 0xAC`.
- Now `(actor + 0xAC) as u32`; the stale `// observed:` argument list was corrected.
- The rest matches: floats `0x807CF7A0`/`0x807CF7A4`/`0x807CF69C`
  (`0x8077FAB0/FAB8/FAC0`), `fabs`+`frsp` at `0x8077FAC8/FAD0`, the `cror 2,0,2` +
  `rlwinm.` `<=` test at `0x8077FAD4..E0` against `0x807CF7A8` (`0x8077FACC`), and the
  three `+0x1F4`/`+0x1F8` shifts with `0x8077E680`/`0x8077E760`/`0x80780010`.

## CORRECT (decoded, no listing-proven difference)

### player.rs

- `0x80795620 fn_80795620`: `0x8079563C` board `0x80429F7C`, `0x80795640` mode query,
  `0x80795658/68` four `0x807957B0(actor,slot,0,0)` + `0x80795670` zero presence store,
  `0x80795698` forced slot 0, `0x807956B0..D0` `board+0x384+slot*4 == 3`,
  `0x807956B8` character `0x80354E64+(slot-1)*4`, `0x807956C4` presence store,
  `0x807956C8..E0` mirror `== 3` arms (`r6=0`/`1`), `0x80795710` mode re-query with
  `0x8079571C..30` swap, `0x80795744..7C` mirror writes, `0x80795780..94` three child
  `+0x294 = 0x8031D39C` stores.
- `0x80799F10 fn_80799f10`: `0x80799F3C` scene, `0x80799F44/4C` scene-id compare,
  `0x80799F58..6C` `index*0x16518+0x3394` base, `0x80799F6C/78` name + `memcmp` calls,
  `0x80799F84` handled flag, `0x80799F90..AC` rebuilt base, `0x80799FB0..DC` `F` class
  (`0x80799FC8` `&0xFF`, `0x80799FD0 bc 4,1` = `ble` skip), `0x80799FF4` `W` class,
  `0x80799FE8/4/8` `course+0x48 = id`, `0x8079A00C` `0x8079A040(this)`.
- `0x80101170 wm_model_record_apply` (main.elf): `0x80101184..94` `r13-0x5433 != 3` guard
  and `0x80101230(object,1)`, `0x80101198` `0x800F7970(source)`, `0x801011A0/A8`
  `manager+0x54 = 0x2A`, `0x801011AC..BC` `0x800BBBB0(manager,mode,source[4]&0xF)`,
  `0x801011C0..1F0` the four-word stack block (`0x801011F0` forces the leading 1 byte),
  `0x801011FC` `0x800BBB70`, `0x80101200..10` `0x800FC190(mode,flags,3)`.

### sub_player.rs

- `0x80780B80 fn_80780b80`: `0x80780B80` head load from `+0x188`, `0x80780B88..90`
  `lbz +0x124` + `bclr 4,2` (= `bnelr`, return on non-zero), `0x80780B94` advance,
  `0x80780B98/9C` null test; returns the node (0 at exit).
- `0x80780BB0 fn_80780bb0`: `0x80780BB4` `0x8042A1A0`, `0x80780BB8 lha +0x102`,
  `0x80780BBC addi +0xAC`, `0x80780BC0` tail `b 0x80780BD0`; `abi_call4` passes
  `(out, actor, manager+0xAC, (i16))`, and `read_u16(..) as i16 as u32` reproduces `lha`.
- `0x8077E150 fn_8077e150`: `0x8077E180/188/18C` low-nibble slot (`rlwinm 2,26,29`) and
  `0x8077E190/198` the `0x80354E60`/`0x80354E70` tables, `0x8077E19C` `0x802B9210(0xC)`,
  `0x8077E1B0/B4` `0x807CF770+slot*4` into `0x800D6CC0`, `0x8077E1B8..C8` `+0x1CC` and
  `0x800D6DF0(view, flags&0xF, variant&0xFF, 1)`, `0x8077E1CC..DC` `0x15`/`0x54`,
  `0x8077E1EC..20C` 21-entry handle loop, `0x8077E210..2C` `0x800F6710` triple string.
- `0x8077F5B0 fn_8077f5b0`: `0x8077F5C8..F0` three `fadds`/`stfs` on `+0xDC..+0xE4`,
  `0x8077F5F4/8` `r3=actor+0xAC`/`f1=*(slot+0xC0)`, `0x8077F5FC` `0x80160D10`
  (`r4=actor+0x2AC` from `0x8077F5B8`), `0x8077F608..30` manager copy and `-1` countdown,
  `0x8077F634 bc 4,0` (`bge`), `0x8077F638..54` ring pop + `0x8077F830`/`0x8077EDE0`.
- `0x8077F670 fn_8077f670`: `0x8077F6A0..B0` `0x80100200(anchor, scene, actor+0x1F8)`,
  `0x8077F6B4..C8` three anchor stores, `0x8077F6CC..EC` selector `+0x200`, the
  `xoris 0x8000` signed conversion + `fmuls` from `0x807CF670` in each arm
  (`0x8077F6F4..724`, `0x8077F728..754`, `0x8077F75C..78C`, `0x8077F790..7BC`), which
  matches `count as f32 * 50.0f` and the `-`/`+` directions.

## Notes / not changed
- `0x80799F10` caches `scene+0x338C`/`base`/`course` across the two `0x800F56B0` calls
  (`0x80799F58` vs the reload at `0x80799F90`, `0x80799FE8` vs `0x8079A004`); the two
  callees are a name lookup and a four-byte compare and cannot rewrite those words, so
  there is no listing-proven behavioural difference (same convention as lanes A/X).
- `0x80101170` reads `r13-0x5433`/`source+4` once where the original reloads at
  `0x801011B4`, `0x801011D4`, `0x801011F4` and `0x80101200`/`0C`; `0x800BBBB0` and
  `0x800BBB70` are record select/submit calls that do not write them.
- `0x8077E150` reloads `+0x28C` inside the handle loop (`0x8077E1F4`); `0x802B9210`
  does not write the actor, so the single Rust read is equivalent.
- `0x8077E150`, `0x8077F5B0` and `0x8077F670` reuse their `+0x294`/`+0x2B8`/`+0x1F8`
  reads across pure calls; no shipped path rewrites them.

## Verify
`cargo check --lib`: 0 errors, 24 warnings (baseline).
