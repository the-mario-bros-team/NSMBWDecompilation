# Lane P audit: `src/scenes/` medium/low bodies

Status: 46 bodies decoded against the shipped PowerPC (main.dol for
`0x800..`/`0x8015..`, d_basesNP ELF for `0x807B..`). **2 bodies fixed**
(one medium, one adjacent high-confidence twin). `cargo check --lib`:
0 errors, 24 warnings (baseline). Edits only in `src/scenes/`.

ELF used: `work/dol/main.elf`, `work/rels/elf/d_basesNP.elf`.
Decoder: `tools/disasm-ppc.js` with `LEN`/`STOP=0`; addresses below are
the instruction addresses read from the listing.

## Fixed

### `sc_stage.rs` `fn_807b8cb0` — `0x807B8CB0` (medium) — **FIXED**
Four main.dol pointer/scalar reads used `0x8043_xxxx`, i.e. `0x8043xxxx`,
outside every program segment (main.elf segments end at `0x8042FC3C`). The
listing builds `0x8043` in `lis` and uses *negative* displacements, so the
effective addresses are `0x8042xxxx`:
- `0x807B8D74` `lwz r4,-0x5e38(r4)` (r4=`0x80430000`) -> course `0x8042A1C8`
  (was `0x8043_A1C8`).
- `0x807B8D78` `lwz r3,-0x6168(r3)` -> stage table `0x80429E98`
  (was `0x8043_9E98`).
- `0x807B8DA8` `lwz r26,-0x5fc8(r3)` -> archive manager `0x8042A038`
  (was `0x8043_A038`).
- `0x807B8E28` `stb r3,-0x5ddb(r5)` -> mode byte `0x8042A225`
  (was `0x8043_A225`).
Raw-word check: `0x8084A1C8` decodes as `lwz r4, -0x5E38(r4)`, EA
`0x8042A1C8` (displacement is sign-extended). Doc-comment addresses in the
same block were corrected to match.

### `sc_multi.rs` `fn_807adc00` — `0x807ADC00` (high, adjacent twin of the
audited medium `fn_807b08b0`) — **FIXED**
Second rectangle call passed the possibly scaled `height`; the listing
reloads the raw screen height for it:
- `0x807ADD08` `lhz r4,0x4(r5)` / `0x807ADD18` `lfd r3,0x10(r1)` /
  `0x807ADD20` `fsubs f3,f3,f4` -> `f3` = raw `screen+4`.
- `0x807ADD28` `bl 0x802BFFF0` therefore receives the raw height, while
  `0x807ADCE8` `bl 0x802BF420` (first rect) receives the scaled `f4`.
Rust now keeps `raw_height` and passes it to the second call, matching the
sibling `fn_807b08b0` (`0x807B09B8`/`0x807B09D0`/`0x807B09D8`).

## Correct (no listing-proven difference)

- `scene.rs` `scene_base_update` `0x800E1BE0` (medium): `0x800E1BE0`..`0x800E1CFC`
  matches the two `call1`/`call2` guards, the `0x2EE` compare
  (`0x800E1C64`), `proc_control` bit-1/`0xFA` masks (`0x800E1C9C`,
  `0x800E1CD0`) and the `clz>>5` tests. The `(x^-1)>>1 - (x^(x^-1))`
  fold (`0x800E1CB8`..`0x800E1CC8`) matches.
- `scene.rs` `scene_teardown` `0x800E1D20` (medium): fade getter result
  stays in r3 for `0x80108260` (`0x800E1D3C`..`0x800E1D4C`), then
  `0x80162110(this, free)` (`0x800E1D5C`).
- `sc_boot.rs` `load_save_icon` `0x8015D480` (medium): `r13-0x5640`
  (load mgr), `0x8015D4A4` `r13-0x56C8` (save mgr), `0x8015D4D4`
  `r13-0x5648`+4 (archive), `0x8015D4E8/E4` strings `0x80328170`/
  `0x80328160`, descriptors `0x80377788`/`0x80377808`. First argument is
  proven `[archive_manager]+4`.
- `sc_boot.rs` `dsc_boot_update_controller_info` `0x8015C8D0` (medium):
  `0x8015C8E8`/`0x8015C8EC` (`0x80107F10` result forwarded to
  `0x80108230`), event ids `0x80377548`/`0x80377688`, stores
  `+0x209`/`+0x101`/`+0x108`/`+0x10C`/`+0x104`, descriptors
  `0x80377608`/`0x803776C8`.
- `sc_crsin.rs` `fn_807b1800` `0x807B1800` / `fn_807b1840` `0x807B1840`
  (medium): `cmpi r3,0`+`cmpi r4,0`/`bc 4,1` then `0x802B9280(r3)`;
  `0x807B1818`..`0x807B1824`, `0x807B1858`..`0x807B1864`.
- `sc_crsin.rs` `fn_807b1af0` `0x807B1AF0` (medium): pause query
  `0x80600510` (`0x807B1B04`), `+0x390` gate, `+0x3B4` decrement,
  `0x800C9560(+0xB0)`, vtable `*(+0xB8)+0x10` (`0x807B1B38`..`0x807B1B48`),
  final `0x800E1BE0` fold (bit-30 test equals 0/1 result here).
- `sc_crsin.rs` `fn_807b1c20` `0x807B1C20` (medium): archive-2 block,
  `0x80374188` loop bounded by `0x8042A218` (`0x807B1CDC`), player fold
  `0x807B1CF0`..`0x807B1D00`, `0x800DF130(manager+4,0x80373D7C)`, name
  loops `0x8042A210`/`0x8042A20C`, `0x8008EBE0`.
- `sc_crsin.rs` `fn_807b22e0` `0x807B22E0` (medium): `0x8008EB20([0x80377C48])`,
  `0x8008EC40([0x80429E98])`, `+0x2C`, `+0xC`->`+0x12`/`+0xC`, descriptor
  `0x80833D68` (`0x807B235C`..`0x807B2374`).
- `sc_crsin.rs` `fn_807b29a0` `0x807B29A0` (medium): four `0x801024A0`
  probes (`0x807B29D8`..`0x807B2A10`), `0x80429F80` bit-2 update
  (`0x807B2A4C`..`0x807B2A68`), three descriptor arms `0x80833EA8`/
  `0x80833E68` (`0x807B2A88`..`0x807B2AF4`).
- `sc_crsin.rs` `fn_807b2b10` `0x807B2B10` (medium): full jump-tree decoded
  at `0x807B2B70`..`0x807B2C60`; every id->call arm matches, including
  `0x150`->5, `0x16D`->9, `0x197`->none, `0x198`->0x0B, `0x188`->3/4/6.
- `sc_crsin.rs` `fn_807b2d40` `0x807B2D40` (medium): `0x80092FD0`/
  `0x800930A0`/`0x80093440` per id (`0x807B2D70`..`0x807B2DB4`), archive 2
  (`0x807B2DDC`..), archive 0 only when `0x8005FFB0()!=1` (`0x807B2E24`),
  descriptor `0x80833EE8` (`0x807B2E78`).
- `sc_crsin.rs` `fn_807b23b0` `0x807B23B0` (medium): `packed>>8 & 0xF` /
  `packed & 0xFF` (`0x807B23D4`/`D8`), `+0xAF4` gate, `0x3B0` entry,
  `row==0xFF` head `+0x10`, bank/layer masks (`0x807B2440`/`54`/`64`),
  four `+0x9C`/`+0x16` loops, descriptor `0x80833DA8`.
- `sc_crsin.rs` `fn_807b27a0` `0x807B27A0` (medium): all sixteen fixed mode
  words (`0x807B27E8`..`0x807B2840`) and the two-slot rebuild
  (`0x807B28A0`..`0x807B292C`) match, descriptor `0x80833E28`.
- `sc_crsin.rs` `fn_807b2050` `0x807B2050` (medium): `0x803741D0` probes,
  `0x80101FF0`, `0x800DDEA0`, `+0xCD` fold, `+0xBC`/`+0xC0`/`+0xC4` stores,
  the four unrolled swap arms (`0x807B21E0`..`0x807B2250`), `0x80429CC0`,
  descriptor `0x80833EA8`.
- `sc_crsin.rs` `fn_807b2550` `0x807B2550` (medium): four 32-byte names,
  four rail compares, `0x8031A834` registry walk, two `0x800DF7D0`
  requests, descriptor `0x80833DE8`.
- `sc_crsin.rs` `fn_807b15d0` `0x807B15D0` (medium): five-argument
  `0x800DF7D0(manager, 0x8081EE38, 0x8081EDAC, 0x23, 0)`, returns 1.
- `sc_multi.rs` `fn_807ad000` `0x807AD000` (medium): all six vtable words,
  callback table `0x8081E038`/10, sub-objects `+0xD8`/`+0x1C0`, vector
  words `0x807D0768/6C/70/74/78`, global `0x80833890`.
- `sc_multi.rs` `fn_807ad420` `0x807AD420` (medium): 10x10 loops
  (`0x807AD4B8`/`C4`), `0x8062ED90(holder, r1+9, r1+8, col)`, `0x40`
  branch selecting `+0x400` vs `+0x770`, restore `+0x500`.
- `sc_multi.rs` `fn_807ad4f0` `0x807AD4F0` (medium): slot `0x10` on
  `0x8042A440`, `cntlzw(x-1)>>5`, descriptor `0x808338E0`.
- `sc_multi.rs` `fn_807ad720` `0x807AD720` (medium): `+0x295`/`+0x297`
  gates, pad `+0x1C` bits `4`/`8` (`0x807AD77C`/`0x807AD7B4`), confirm
  `0x900`, `0x800B53A0`, `+0x296`/`+0x298`/`+0x299`, descriptors
  `0x808338E0`/`0x80833960`.
- `sc_game_over.rs` `fn_807b3c70` `0x807B3C70` (medium): all vtable words,
  `0x8015F600(+0x84, 0x8081F338, 6)`, `0x8015FC90`,
  `0x8081F3A0`/`+0x70`.
- `sc_game_over.rs` `fn_807b3d70` `0x807B3D70` (medium): guard
  `obj!=0 && free>0` then `0x802B9280(obj)` (`0x807B3D88`..`94`).
- `sc_game_over.rs` `fn_807b4230` `0x807B4230` (medium): `0x80102A40`
  result moved to r4, `0x800E1E60(3,handle,0)` (`0x807B423C`..`4C`).
- `sc_game_over.rs` `fn_807b3f50` `0x807B3F50` (**low**): `r3` is not
  rewritten before `0x800E1BE0` (`0x807B3F5C`), so passing `this` is right;
  fold equals a non-zero test for the 0/1 return.
- `sc_world9_de_mo.rs` `fn_807b0280` `0x807B0280` (medium): one
  `[0x8042A040]` load forwarded to `0x800E1690`/`0x800E04B0`/`0x800E0540`.
- `sc_world9_de_mo.rs` `fn_807b02d0` `0x807B02D0` (medium): `0x800E0450`
  gate, `[0x80429FB8]+0x78`, zero -> `0x80833BA0`, non-zero ->
  `0x80833C20` (`0x807B0304`..`0x807B0344`).
- `sc_world9_de_mo.rs` `fn_807b03b0` `0x807B03B0` (medium): `+0x297` gate,
  `0x1D8 & ~0x20` (`0x807B03DC` `rlwinm 0,27,25`), `0x80108160(obj,0)`,
  `0x8042A468` slot `0x20` with `0x900`, descriptor `0x80833BE0`.
- `sc_world9_de_mo.rs` `fn_807b0840` `0x807B0840` (medium): six arguments
  `[0x8042AE10],0x24,8,2,1,1`, then `0x807B0780(this,1)`.
- `sc_world9_de_mo.rs` `fn_807b08b0` `0x807B08B0` (medium): width `+6`,
  height `+4` (`0x807B0910`/`938`), `0x800B54B0` branch, `0x802DCC4C`
  path, first rect `0x802BF420` (`0x807B0998`), second rect `0x802BFFF0`
  re-reads raw height (`0x807B09B8`..`0x807B09D8`), nine stores, both
  virtual slots, `0x802BE880`. **UNSURE (not changed):** `record` is
  `[0u32;2]` but the original writes only `r1+8` (`0x807B08FC`) before
  passing `r1+8`; the second word is unwritten in the original and zero in
  Rust. No listing proof that a callee reads it, so left alone.
- `sc_stage.rs` `fn_807b65c0` `0x807B65C0` / `fn_807b6660` `0x807B6660`
  (medium): `+0xD0` `0x13`/`0x15`, `+0xD1` `0`/`1`/`3`/`4` via
  `addi -3`+`cmpli 1`, vtable slot `+0x20` with `(6,1)` / `(6,0)`.
- `sc_stage.rs` `fn_807b8c50` `0x807B8C50` (medium): `0x80007610` key
  `0x24,8,2,1,0`, then `0x807B8CB0(screen,0)`.
- `sc_stage.rs` `fn_807b84c0` `0x807B84C0` (medium): 10 pane calls, all
  eight global stores, frame selection `base/base+200/base+300` including
  the bit-30 `rlwinm` and `0x40` gate, bookmark `0x20..0x22`, eight owner
  allocations (`0x100/0x98/0x6D0/0x300/0xBDC/1/0x24/1`) and their guards.
- `sc_stage.rs` `fn_807b7080` `0x807B7080` (medium): mode `2..3` cue 699,
  record ids 0x2CD/0x2C0/0x2D7/0x2D8/0x2DE, `+0x11F0` block 0x2D9/0x2DA/
  ten 0x2DB/0x2DC/0xE0, mode-4 0x2DD, `0x2E7`/`0x2E8`; returns 1.
- `sc_movie.rs` `fn_807b4de0` `0x807B4DE0` (medium): callback table
  `0x8081FB00`/8 at `+0x74`, `+0xCC` `0x80197300(...,1,[0x8042A488]+0x5BC)`,
  `0x802DC9A0(+0x130, 0x807B4ED0, 0x807B4EE0, 4, 7)`, `0x80275570`,
  `+0x120`/`+0x124`, vtables `0x8081FD40`/`0x8081FCE0`, `0x8042A1B8`.
- `sc_movie.rs` `fn_807b5bf0` `0x807B5BF0` (medium): `0x80007610` key
  `0x24,8,2,1,0`, then `0x807B5C60(screen,0)`.
- `sc_movie.rs` `fn_807b4cd0` `0x807B4CD0` (medium): archive `0xD`
  `0x80092FD0`/`0x800930A0`/`0x80093440`, short-circuit returns 0, else 1.
- `sc_result.rs` `fn_807ae720` `0x807AE720` (medium): vtable family,
  `0x808339A0`, callback table `0x8081E3A0`/7, `+0xD4`/`+0x1BC`
  sub-objects, constants `0x807D0794/98/9C/A0/A4`, `+0xC0`/`+0xC4`.
- `sc_game_setup.rs` `fn_807ab010` `0x807AB010` (medium): `0x8042A440`
  slot `0x10`, `cntlzw(x-1)>>5`, descriptor `0x80833620`.
- `sc_game_setup.rs` `fn_807ab2d0` `0x807AB2D0` (medium): same with
  `cntlzw(x)>>5`, descriptor `0x808336A0`.
- `sc_effect_proc.rs` `stage_block_bind_buffer_store` `0x80092D50`
  (medium): r7 preserved and stored at `+8` (`0x80092D60`/`74`); r7 is
  overwritten with -1 for `0x80092C00`, whose body (`0x80092C00`) reads
  only r3/r4/r5/r6, so forwarding `resource/fill_a/fill_b` is right.
- `share_bg_tex_proc.rs` `bg_buffer_configure` `0x800833E0` (medium):
  `0x8000F270(owner,r4,r5)` gate, `0x8016A2A0(owner,6,-1)`,
  `0x8016A0F0(owner,7,1)`, returns 1.
- `share_bg_tex_proc.rs` `bg_buffer_release` `0x80083440` (medium):
  `0x8000F2E0(owner)`, `0x801C8E40(0)`, `0x801C8E10(1)`.

## Not fixed / notes

- The `(-v | v) >> 31` folds in `scene_is_transition_pending`, `fn_807b1af0`
  and `fn_807b3f50` are literally `rlwinm r,1,31,31` (bit 30 of the
  expression) in the listings, while Rust uses bit 31. For the shipped
  domain (`v` is 0/1) both are identical; no change.
- `fn_807b08b0`’s `record[1]` is uninitialised in the original but zeroed
  by `GuestLocal::new`; see UNSURE above.

## Verification

- `cargo check --lib`: 0 errors, 24 warnings (baseline), exit 0.
- `git status`: only `src/scenes/sc_stage.rs` and `src/scenes/sc_multi.rs`
  changed inside the assignment; no other file touched.
