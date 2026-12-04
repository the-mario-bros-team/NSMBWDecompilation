# Lane X audit: remaining `# Confidence: medium`/`low` bodies in `src/world_map/player.rs` and `src/world_map/sub_player.rs`

Scope: listing-only correctness audit of the medium/low bodies not settled by lane A
(and skipping `fn_8079d3c0` in `player.rs`, `fn_8077c670` in `sub_player.rs`, which
another lane already fixed). Every body below was decoded whole (`STOP=0`) from
`work/rels/elf/d_basesNP.elf` and compared instruction by instruction with the Rust.
Only listing-proven differences were changed. `cargo check --lib` finishes with
0 errors and 24 warnings (the baseline).

ELF: `work/rels/elf/d_basesNP.elf` for all bodies (both files are REL `d_basesNP`).

## FIXED

### 0x8079A7D0 - `fn_8079a7d0` (player.rs)
Verdict: FIXED. The `0x80775150` probe lost the record id.
- `0x8079A7EC mr r30,r4` saves the `id` argument; `0x8079A7F4 mr r29,r3` saves `this`.
- `0x8079A7F8 lwz r3,0xffffa18c(r5)` loads the scene into `r3`; `r4` still holds `id`.
- `0x8079A7FC bl 0x80775150` is therefore `0x80775150(scene, id)`.
- The callee uses the second argument: `0x80775168 add r3,...`, `0x80775170 bl 0x800F32F0`
  (with `r4` live) and `0x80775178 lwz r3,0x50(r3)`.
- The body called `abi_call1!(0x8077_5150, scene)`, leaving `r4` to host leftovers.
- Now `abi_call2!(0x8077_5150, scene, id)`; the stale Confidence comment was corrected.

### 0x80780010 - `fn_80780010` (sub_player.rs)
Verdict: FIXED. The three stack vector copies were wired to the wrong slots.
- `0x807800B8/BC/C0` store manager `+0xAC/B0/B4` at `r1+0x2C` (call it A, `first`).
- `0x807800D0/D4/D8` store `this+0xAC/B0/B4` at `r1+0x20` (B, `second`).
- `0x807800E8/EC/F0` store the same manager vector (`r28` loaded at `0x80780038`)
  at `r1+0x14` (C, `third`).
- On a non-zero `0x800F57A0` result (`0x8078010C/110`), the original clears
  `0x80780118 stfs f0,0x30(r1)` (A.Y) and `0x80780120 stfs f0,0x18(r1)` (C.Y);
  the body cleared B.Y and A.Y.
- `0x80780134 addi r5,r1,44` passes A to `0x80780BD0`; the body passed C.
- `0x80780144/148 addi r4,r1,32` / `addi r5,r1,20` pass B then C to `0x807813F0`;
  the body passed B then A.
- Net effect of the old code: the zeroed manager copy was never given to `0x80780BD0`,
  and the un-zeroed `this` copy was cleared before `0x807813F0`.

## CORRECT (decoded, no listing-proven difference)

### player.rs
- `0x80795140 fn_80795140`: `0x80795158` ctor call uses only `r3` (callee `0x800F5FD0`
  reads only `r3`); stores `0x80795170..B0`; `0x807951BC/C4/C8` vector words;
  `0x807951E0 stfs f0,0x298` vs `0x807951E4 stw r0,0x2E0` - `lfs` writes FPR f0,
  so GPR `r0` is still `li 2` from `0x807951B0`; `0x807951EC stw r30,0x8042A1A0`.
- `0x807954C0 fn_807954c0`: `0x807954F8 rlwinm ...,24,31` = `& 0xFF`, `0x807954FC`
  four-arg model call, `0x8079550C` three-arg call, `0x8079552C` five-arg layout call.
- `0x80795550 fn_80795550`: `0x8079557C..A8` builds three children (`index 1..3`,
  `0x800F2A00(0x295, this, index, 0, 0)`), links `+0x184`/`+0x188`, final null at
  `0x807955B0`.
- `0x80795850 fn_80795850`: `0x80795878` chain head, `0x80795888` probe, `0x80795894/9C`
  `*(*(child+0x1CC)+4)` interface, vtable slots `0x30`/`0x40`/`0x48`.
- `0x80795920 fn_80795920`: `0x8079593C/944` player and board globals, `0x80795948`
  gate, `0x807959BC` `board+0x384+slot*4 == 3`, `0x807959E8` `& 1`, `0x807959EC`
  forwards `(actor, character, next, flag)`.
- `0x80795FE0 fn_80795fe0`: `0x80795FFC..024` scene/group, `0x80796028/04C` two
  `0x800F56B0` lookups, `0x80796084..0C0` signed `> 10000` reversal with the saved
  `r25`/`r24` pair passed to `0x800F5A90` at `0x807960D4..E8`, `0x8079614C` tail apply.
- `0x80798B10 fn_80798b10`: `0x80798B44/5C` two probes, `0x80798B70` `0x8079A690`,
  `0x80798BAC `lbz 0`==`'W'`, `0x80798BB8 lbz 2`!=`'S'`, `0x80798BD8 or.` of the two
  player bytes, `0x80798BF0/F4/F8` stores.
- `0x807995A0 fn_807995a0`: `0x807995AC lwz r4,0x22C` then tail `b 0x80775100`
  with `r3`/`r4`; body forwards `(scene, id)`.
- `0x80799750 fn_80799750`: `0x80799794/798` name probe, `0x807997C4/7D8/7EC/800`
  four tests, `0x8079981C/830` the `result == 1` downgrade arm.
- `0x80799860 fn_80799860`: `0x807998C8` `0x400` probe, `0x807998E0/8EC` `Fk`,
  `0x80799908/914` `Ka` (with the `extsb` at `0x80799900`), return `r30`.
- `0x807999D0 fn_807999d0`: `0x807999F8/9FC` virtual slot `0x5C`, `f1=0x8031D638`,
  `f2=0x8031D63C`, `f3=0x807D0160`, `r4=0x8031D634` loaded at `0x807999F0..A18`
  (object itself is `r3`, matching `call_f32x3_u32x2`'s `d` parameter);
  `0x80799A20/30` child walk.
- `0x80799A50 fn_80799a50`: `0x80799A84` first `0x80772300(scene,dropped,key)`,
  `0x80799AA0..AD4` six-slot scan (`r4=dropped`, `r5=slot`), `+0x4C` record,
  `0x80799AD8` `-1`.
- `0x80799C90 fn_80799c90`: `0x80799CBC..CCC` course base, `0x80799CD8` `0x278`
  spawn from `+0x230`, `0x80799CE4/E8` `+0x214` inverted test.
- `0x8079B120 fn_8079b120`: `0x8079B130` `0x8079B160(this)`, `0x8079B138`
  `0x800F9080(r3=first)`, `0x8079B13C..14C` `first & mask` non-zero test.
- `0x8079B160 fn_8079b160`: `0x8079B174..190` `+0x2B8` gate and clear,
  `0x8079B19C/A0` `cntlzw` zero test.
- `0x8079BAC0 fn_8079bac0`: `0x8079BAEC..B10` five halfword ids at `0x807D00B8`,
  `0x8079BB1C/28` `& 0xF`, `0x8079BB2C` `0x800FC140`, `0x8079BB38` clear.
- `0x8079B060 fn_8079b060`: `0x8079B07C..088` `state-5 < 2` unsigned gate,
  `0x8079B08C lfs f1,0x4(r5)`, `0x8079B094` fallback call with `r3..r6`,
  `0x8079B0A0` `0x800F6C40(this, arg)`.
- `0x8079AFB0 fn_8079afb0`: `0x8079AFE4` node transform, `0x8079AFF8..B004` three
  float copies to the second stack block, `0x8079AFEC` `kind == 6`, `0x8079B008`
  `+0x23C` arm, `0x8079B028` fallback, `0x8079B03C` submit with `(this, copy, source, arg)`.
- `0x80798CC0 fn_80798cc0`: `0x80798CD4` forwards `(this, index)`, `0x80798CD8..CEC`
  three `lha`/`sth` halfword copies (`index` is `r4`).
- `0x80797D30 fn_80797d30`: `0x80797D78/7C` name probe equality, `0x80797D94..DA8`
  two area flags, `0x80797E80` `& 0x40`, `0x80797E88..E9C` position copy,
  `0x80797EAC` `0x80C561E0(controller,0x40,0)`, `0x80797EC0/EEC` the
  `a4b0 == 0 || 0x400-probe != 0` split, `0x80797F58..FC8` accept arm
  (`0x80774FA0`, `+0x230`, `0x80798C30`, `0x80799200`, `0x80797810`),
  `0x80798044..78` retry arm, `0x8079807C..D4` kind/selection test and angle copy.
- `0x807995E0 fn_807995e0`: `0x80799628` `0x800F3330` on the `0x3F08` table,
  `0x80799648/660` `> 0x29` and link probes, `0x80799678..6B8` six-slot count,
  `0x807996D4/6DC` next link, `0x80799718/71C` the `0x14` budget (`bgt` = loop
  while positive), `0x80799720..72C` found/`-1` result.
- `0x8079ED20 fn_8079ed20`: `0x8079ED3C/44` `0x800FC370` gate (callee only reads
  `r13`), `0x8079ED50..68` variant 2 table `0x807D0218`, `0x8079ED74..8C` variant 1
  table `0x807D0228`, `0x8079EDA0/AC` `variant << 16` five-arg effect.

### sub_player.rs
- `0x80782100 fn_80782100`: `0x80782124/12C` `heap==0 -> *(0x8042AE10)`,
  `0x8078213C` `capacity << 3`, `0x80782140` `0x802B9270(size, arena, 4)`,
  `0x80782150/54` vtable slot `0x14` with `(ring, arena)`.
- `0x8077F4A0 fn_8077f4a0`: `0x8077F4DC/E0` `lha/stw` of `slot+0xB8`,
  `0x8077F4E4/8` zero scale, `0x8077F528` `0x3F08`-table query, `0x8077F538`
  spawn `0x282`, `0x8077F568..580` `fadds` height, `0x8077F574/57C` `fsubs`/`fdivs`
  for `+0x30C`.
- `0x80781D10 fn_80781d10`: `0x80781D38` `*(0x8042A1A0)`, `0x80781D3C..50` three
  `lha/sth` pairs, `0x80781D54` `0x800F6410(this,0x80377DEC)`, `0x80781D6C` state
  helper, `0x80781D8C` camera call.
- `0x80781C80 fn_80781c80`: `0x80781C88/8C` tail `0x800F6D60(this,0x807CF608,6)`.
- `0x807812D0 fn_807812d0`: `0x807812D0 b 0x80100940`; the callee reads only the
  `r13` global and returns a count (`0x80100940..968`), so the one-argument wrapper
  is equivalent.
- `0x8077C440 fn_8077c440`: `0x8077C470..490` two `0x80780A40` calls giving
  `(n1-1)*4 + 15*n2` into `+0x210`, `0x8077C4E0..578` selection 0/1/3/2/5 arms,
  `0x8077C5F0..648` signed `fcmpo` direction ladder (2/5/4/2/3), `0x8077C650` `+0x18C`.
- `0x80780BD0 fn_80780bd0`: `0x80780C08/10` gate `0x80775800(manager, +0x1F8)`,
  `0x80780C1C..34` straight copy, `0x80780C3C/48` height/angle, `0x80780C5C..6C`
  vector `{0,0,height}` and `sth` angle, `0x80780C70/80` rotation pair,
  `0x80780C84..BC` `fadds` per component, `0x80780CC0..C8` stores.

## Notes / not changed
- Several bodies cache a vtable/interface pointer that the original reloads between
  slots (`0x80795920`, `0x80795850`); the shipped paths cannot change the word
  between the calls, so no listing-proven difference.
- `0x807812D0` and `0x80781C80` are tail branches; the Rust uses `abi_callN`, which
  sets exactly the register set the shipped callees read.
- `0x80799A50` depends on `0x80772300` leaving its last query pointer in `r3`
  (`0x8079AAB0/ABC`); that is already documented in the body.

## Verify
`cargo check --lib`: 0 errors, 24 warnings (baseline).
