# Lane AB - `src/resource/archive.rs` (remaining medium/low bodies)

Scope: the `# Confidence: medium`/`low` bodies in `src/resource/archive.rs` that
lanes G and V left. Chosen for the archive heap/cache band (`0x802B8Cxx`-
`0x802BA0xx`), the U8/EGG member readers, the RLYT section tables and GX
uploads, the sound buffer cache and the "dropped argument" wrappers. Every
verdict below is from `work/dol/main.elf`; only `src/resource/archive.rs` was
edited.

`cargo check --lib` -> Finished, 0 errors, 24 warnings (the baseline).

## FIXED

### `0x8026F630` - `fn_8026f630` (low)
The body is `addi r3,r3,8` (`0x8026F630`) then `b 0x8026D9B0` (`0x8026F634`):
`r4`/`r5` are forwarded untouched. The callee is the three-argument range
remover and does read both (`0x8026D9C0` `mr r31,r5`, `0x8026D9C8` `mr r30,r4`,
then `0x8026D9DC` `add r4,r30,r31`). Rust exported only `this` and used
`call1`, so the guest saw stale `r4`/`r5`. Added `start`/`len`, forwarded with
`call3`. No in-tree callers (the only user, `audio::seq::fn_80277bc0`, calls the
raw address with `call3`); `crates/native-hooks/src/generated.rs` has no
adapter for it.

### `0x802B68B0` - `fn_802b68b0` (medium)
Before the release the body loads the block into `r4`:
`0x802B68D8` `lwz r4,0x4(r3)`, then `0x802B68E8` `lwz r3,-0x48B8(r13)` and
`0x802B68EC` `bl 0x801D5550`. `0x801D5550` itself is
`heap->vtable[+4](heap, r4)` (`0x801D5550` `lwz r5,0(r3)`, `0x801D5554`
`lwz r12,4(r5)`, `0x801D555C` `bcctr`), so the call is `(root_heap, block)`.
Rust passed only the root heap via `call1`. Fixed to `call2(root, block)`.

### `0x802B2BC0` - `fn_802b2bc0` (medium)
Same shape in the layout-header deleting destructor: `0x802B2BFC`
`lwz r4,0x40(r30)`, `0x802B2C08` `lwz r3,-0x48B8(r13)`, `0x802B2C0C`
`bl 0x801D5550`. Rust released the `+0x40` block with `call1(root)`. Fixed to
`call2(root, block)`. (The other calls in this body - the `+0x18` base-dtor
slot, `0x802DCA98(this+0x28,..)`, `0x80229030(this+4,0)` and the delete - were
checked and match.)

### `0x802B2C70` - `fn_802b2c70` (medium)
The RLYT section-table allocator releases the old table the same way:
`0x802B2D3C` `lwz r4,0x40(r3)`, `0x802B2D48` `lwz r3,-0x48B8(r13)`,
`0x802B2D4C` `bl 0x801D5550`. Rust used `call1(root)`. Fixed to
`call2(root, block)`. The rest of the prologue was decoded and matches: the
eleven field comparisons (`0x802B2C94..0x802B2D38`, `rlwinm` fields 28/24/20/9/
14/15/18/8/7/6/5), the `&0x1F` masks (`0x802B2D5C`/`0x802B2D64`), the size sum
(`0x802B2D70..0x802B2DAC`: `(count12+count18)*0x14 + flags*4 +
state_count*0x1C + count09*0x10`) and the `0x801D5540` allocation.

### `ramp_102` helper (used by `fn_80260AF0`, `fn_80260FA0`, `fn_802612F0`,
`fn_80261740`, `fn_80266DC0`; all medium/low)
The shipped interpolation is single precision. `0x80260C04` `fsubs f3,f1,f31`
(signed index), `0x80260C0C` `fsubs f1,f0,f2`, `0x80260C14` `fmuls`,
`0x80260C1C` `fdivs`, `0x80260C20` `fadds`; the identical sequence is at
`0x80266E70`/`0x80266E84`/`0x80266E88`/`0x80266E8C`, `0x802612F0`->`0x80261370`
and `0x80261378..0x80261390`. Rust evaluated the whole expression in `f64`.
Rewrote it to round every step in `f32` (the result is widened only for the
callers' `fcmpo` limits). `0x80260C44`/`0x80260CB8` show the callers then mix
the result with `f32` constants through `fmuls`.

### `0x802B4DF0` - `fn_802b4df0` (medium)
The binary search itself matches (bounds `0x802B4DF8..0x802B4E2C`, midpoint
`0x802B4E3C..0x802B4E70`, window `0x802B4E98..0x802B4EB8`, both return sites
`0x802B4EC0`/`0x802B4ED0`). The one precision difference is the window delta:
`0x802B4E98` `fsubs f1,f1,f2` rounds the probe value to `f32` before the
subtraction, while Rust subtracted in `f64` and cast afterwards. Fixed to
`value as f32 - read_f32(entry)`.

## CORRECT (decoded, no change)

- `0x802B9080` `fn_802b9080` (medium): lock `0x802B90A8`, walk head
  `0x802B9128..0x802B913C`, `<0x90000000` split `0x802B90B8..0x802B9100`
  (both arms call `slot(node,4)`; the `r30`/`r31` sums are dead), inner search
  `0x802B9104..0x802B9124`. The duplicated arms and dead sums are harmless.
- `0x802B9360` `fn_802b9360` (medium): `addi`/mask `0x802B9374..0x802B9388`,
  span check `0x802B938C..0x802B939C`, `0x801D4380` `0x802B93B0`, previous
  `0x802B93C4`, ctor `0x802B93D8..0x802B93E0`, `+0x14`/`+0x18`
  `0x802B93E4..0x802B93EC`, hook `0x802B93F0..0x802B9404`.
- `0x802B9430` `fn_802b9430` (medium): `-1` test `0x802B9460..0x802B9484`
  (`addis 1`/`cmpli 0xFFFF`), allocate `0x802B9488..0x802B94A0`, factory
  `0x802B94B0..0x802B94B8`, free-on-failure `0x802B94C8..0x802B94DC`.
- `0x802B9840` `fn_802b9840` (medium): same factory shape with `0x801D4B80`
  `0x802B9890`, `0x802B9220(0x38,aligned)` `0x802B98AC..0x802B98B4`,
  `+0x14`/`+0x18` `0x802B98C8..0x802B98D0`.
- `0x802B9B80` `fn_802b9b80` (medium): fourth operand is `r6` (`0x802B9BA8`
  `mr r29,r6`), span `0x802B9BBC..0x802B9BC4` (`0x40`), `0x801D5180`
  `0x802B9BD8`, ctor `0x802B9C08..0x802B9C10`, only `+0x18` stored
  `0x802B9C14`.
- `0x802B4AE0` `fn_802b4ae0` (medium): count `0x802B4AE4..0x802B4AEC`,
  default pair `0x802B4AF4..0x802B4AFC`, entry `0x802B4B04..0x802B4B14`,
  `lhz` at `+0x0A`/`+0x08` `0x802B4B1C..0x802B4B28`, stores
  `0x802B4B3C`/`0x802B4B44`.
- `0x802B4C60` `fn_802b4c60` (medium): prepare call `0x802B4C88..0x802B4C98`,
  pair lookup `0x802B4CA4`, first descriptor fields `0x802B4CB0..0x802B4CD0`,
  `rlwimi` mode fields `0x802B4CEC`/`0x802B4D04..0x802B4D10`, second
  descriptor `0x802B4CE0..0x802B4CF8`.
- `0x802B5B10` `fn_802b5b10` (medium): four clears `0x802B5B34..0x802B5B44`,
  `0x802B6810(header,'RLAN')` `0x802B5B48`, revision gate
  `0x802B5B58..0x802B5B8C`, base store `0x802B5B94`, node walk
  `0x802B5BA8..0x802B5BF8`; `pat1`->`+8`, `pah1`->`+0xC`, `pai1`->`+4` match.
- `0x802B6B90` `fn_802b6b90` (medium): reset `0x802B6BB0`, `(9,1)` `0x802B6BBC`,
  optional `0xB` `0x802B6BC8`, extra loop `0x802B6BDC..0x802B6BF0`, formats
  `0x802B6C08`, `0x802B6C28`, `0x802B6C48..0x802B6C54`. All five-argument forms
  match.
- `0x802B6950` `fn_802b6950` (medium): guards `0x802B6954..0x802B6964`,
  one-shot defaults `0x802B6968..0x802B69A8` (`[a,a,b,a,a,b,b,b]`), fill loop
  `0x802B69AC..0x802B6A30`, count store `0x802B6A34`. Rust keeps the
  `lfs`/`stfs` bits through `u32`, which is value-preserving here.
- `0x802B2BC0` base-destructor slot: `0x802B2BE4..0x802B2BF8`
  (`vtable[+0x18](this)`); Rust's `PTR_BASE_DESTRUCTOR` call matches.
- `0x8026D860` `fn_8026d860` (medium): align `0x8026D890..0x8026D8A4`,
  `divwu` `0x8026D8AC`, `count > 8` unroll `0x8026D8B4..0x8026D954`, remainder
  `0x8026D958..0x8026D978`. The Rust `count > 8` / `groups=(count-1)>>3`
  reproduces the `ctr` loops.
- `0x8026D9B0` `fn_8026d9b0` (medium): range `0x8026D9DC`, compare/unlink
  `0x8026D9E8..0x8026DA00`, non-match link update `0x8026DA04`, next
  `0x8026DA08`. The `link = link_addr` branch matches.
- `0x8026D770` `fn_8026d770` (medium): getter chain `0x8026D784..0x8026D788`,
  `cntlzw` count `0x8026D78C..0x8026D798`, slot `+0x10`/`+0x0C`
  `0x8026D7A4..0x8026D7C8`.
- `0x8026D7E0` `fn_8026d7e0` (medium): vtable store `0x8026D804..0x8026D80C`,
  `0x8034EC18` slot `0x8026D810..0x8026D818` (`r3` is still `this`), `+0x20`
  slot `0x8026D81C..0x8026D82C`, delete `0x8026D830..0x8026D83C`.
- `0x8026FF30` `fn_8026ff30` (medium): lock `0x8026FF64..0x8026FF6C`,
  two flushes `0x8026FF70..0x8026FFA4` (the extra `r6=0` is ignored by
  `0x80268D90`/`0x80268EC0`), publish `0x8026FFA8..0x8026FFAC`, unlock
  `0x8026FFB0..0x8026FFB8`, clear `+0x14` and delete `0x8026FFBC..0x8026FFD0`.
- `0x80268C60` `fn_80268c60` (medium): mask `0x80268C74`, one-shot init
  `0x80268C78..0x80268CBC` (`head=0`, `next=prev=&head+4`, register
  `0x802DC780`), restore and return `&head` `0x80268CC0..0x80268CD0`.
- `0x80268D50` `fn_80268d50` (medium): `r5=r4`, `r0=this+4` stored in the
  one-word link (`0x80268D58..0x80268D68`), `0x80229160(this,&link,arg)`
  `0x80268D6C`.
- `0x80268D90` `fn_80268d90` (medium): lock `0x80268DB0..0x80268DB4`, guarded
  init `0x80268DBC..0x80268E00`, first node `0x80268E14`, compare
  `0x80268E90`, slot `[[node+8]+0xC]` with `(node,start,start+len)`
  `0x80268E30..0x80268E4C`, unlock `0x80268E98..0x80268EA0`.
- `0x802BD970` `fn_802bd970` (low): loop bound `0x802BDB10`, lock check
  `0x802BD99C..0x802BD9CC`, element vcall `0x802BD9D0..0x802BD9E4`,
  `0x801E0F40` `0x802BD9E8`, `-1` -> `0xFD` `0x802BDA04..0x802BDA0C`, notifier
  gate and change record `0x802BDA10..0x802BDAC4`, final lock+store
  `0x802BDAC8..0x802BDB04`.
- `0x802688E0` `fn_802688e0` (medium): `stfs f1,+0x84`, `stw r4,+0x8C`,
  `stb r5,+0x38`, `stw 0,+0x88` at `0x802688E4..0x802688F0`. Signature
  `(f32, r3, r4, r5)` matches.
- `0x80268900` `fn_80268900` (medium): `stb r4,+0x3B`, `stfs f1,+0x54`
  `0x80268900..0x80268904`.
- `0x80269660`/`0x802696B0` (medium): the two initialisers differ exactly as
  Rust models them - `80269660` loads both `r2` constants before `fmuls`
  (`0x80269660..0x80269678`), while `802696B0` loads the `f0` constant first and
  multiplies by the incoming `f1` before reloading `f1` (`0x802696B0..0x802696C0`).
- `0x80263110` `fn_80263110` (medium): outer mask `0x80263130`, empty handle
  path `0x80263134..0x80263148`, mode-3 copy `0x8026314C..0x80263170`, inner
  mask `0x80263184`, `0x80004364(handle+0xDC,&block,6)` `0x802631A0..0x802631AC`,
  `|0x40000` `0x802631B0..0x802631BC`, both restores `0x802631C0..0x802631C8`.
- `0x8026A670` `fn_8026a670` (medium): five-word default block
  `[a,b,c,d,c]` -> `+0x18..+0x28`, then `0x8026A880(this,&block)`; matches.
- `0x802B6680` `fn_802b6680` (medium): U8 handle build, `+0x20` image store,
  `strncpy(+0x30,name,0x7F)`, `+0xAF` terminator; matches.
- `0x8026D7E0` (above), `0x80267760` (medium): `0x80267760` stores
  `+0x9C`, calls `vtable[+0x24]` with `r3=this` unchanged `0x80267774..0x80267784`,
  then stores the result's `+0xB0` `0x80267788`; matches.
- The three EGG member readers `arc_object_open_entry` (`0x802B7ED0`),
  `arc_object_read_entry` (`0x802B7F80`) and `arc_object_load_member`
  (`0x802B8150`) were decoded argument-by-argument (`0x802B7EE4..0x802B7F64`,
  `0x802B7F94..0x802B8144`, `0x802B8164..0x802B841C`). The 7/10-argument
  orders, the DVD retry loops, the two alignment choices, the chunk loop and
  the produced-size stores all match.

## UNSURE / notes (not changed)

- `0x802B7F80` `arc_object_read_entry`: the read hook receives a six-word
  context at `r1+8`; the listing only stores `r1+0xC..0x1C`
  (`0x802B7FCC..0x802B7FE4`), leaving the first word (`r1+8`) unwritten. Rust's
  `GuestLocal` zero-fills it. The hook body is not exported, so whether the
  guest reads that word cannot be settled; left as is (the doc's observed
  `{0,0,0,1,0,scratch}` agrees with zero).
- `0x802B6860` `fn_802b6860` (lane V's "CORRECT"): it is the exact sibling of
  `0x802B68B0` - `0x802B6874` `lwz r4,4(r3)`, `0x802B6884` `lwz r3,root`,
  `0x802B6888` `bl 0x801D5550`, i.e. the block is forwarded in `r4`. This was
  outside my assignment (lane V settled it), so it was not edited; noting it
  for the coordinator.

## Verification

`cargo check --lib` -> Finished, 0 errors, 24 warnings.
