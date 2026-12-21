# Lane AX - `src/render/` (gx_band.rs, geometry.rs)

Scope: remaining `# Confidence: medium`/`low` bodies in `src/render/gx_band.rs`
and `src/render/geometry.rs` that lanes Q/Y/AH did not settle. Everything below
was decoded from `work/dol/main.elf` (`0x80000000..0x802FFFFF`) with
`node tools/disasm-ppc.js work/dol/main.elf <addr>` (`LEN` large, `STOP=0`).
`sdata2`/`.data` words were read from the same image with a small ELF vaddr
reader; `r2` is the `0x80433080` sdata2 base in this image, so e.g.
`r2-0x4534` = `0x8042EB4C`.

`geometry.rs` needed no edits: the only genuine medium bodies still listed there
are `fn_8000ca50`/`fn_8000e060`, which lane Q had already left UNSURE and lane AH
confirmed as left; all other geometry medium bodies were settled by Q/Y.

`cargo check --lib`: **0 errors, 24 warnings** (baseline unchanged).

## FIXED

### `fn_80283760` - gx_band.rs:11128, `0x80283760`

Verdict: **FIXED** (NaN skipped the clamp).

* `0x80283768 fcmpo f1,f2` + `0x8028376C bc 4,1` (branch-if-not-GT) takes the
  clamp arm `0x80283774` for `value <= 6.0` **and for unordered**. The inner
  test `0x8028377C bc 4,0` likewise sends unordered to `0x80283784 fmr f2,f1`.
  So NaN comes out of the clamp as NaN; the old `value <= selected` kept `6.0`.
* Fixed the outer test to `!(value > selected)`; the inner
  `if value < -90.4` is unchanged and already matched.

### `fn_80283940` - gx_band.rs:11172, `0x80283940`

Verdict: **FIXED** (two NaN arms: the clamp and the `16000` branch).

* Clamp: `0x8028394C bc 4,1` / `0x8028395C bc 4,0` pass unordered through as
  with `fn_80283760`; fixed to `!(value > selected)`.
* Branching: `0x80283970 bc 4,0` returns `80` only for ordered `< 0.1356`;
  `0x80283980` + `0x80283984 cror 2,1,2` + `0x80283988 bc 4,2` take the
  interpolating arm for `LT|UN`, so `16000` is returned only for
  `selected >= 0.9`. Changed `else if selected < 0.9` to
  `else if !(selected >= 0.9)`.

### `fn_802838a0` - gx_band.rs:15611, `0x802838A0`

Verdict: **FIXED** (output NaN arm only; the index formula already matched).

* `0x802838A8 fcmpo` + `0x802838AC bc 4,1`, then `0x802838B8` + `0x802838BC
  bc 4,0`: NaN passes through both clamp compares.
* `0x80283908 fcmpo f0,f3` (sampled vs `2.0`) + `0x8028390C bc 4,1` and
  `0x80283918` + `0x8028391C bc 4,0` likewise pass NaN to the fmr. Changed both
  tests to `!(.. > ..)`.
* Verified index: `0x802838D8 fmuls f1,f0,f2` (x*0.5), `0x802838DC lfs
  f0=256.0`, `0x802838EC fmuls f0,f0,f1`, `0x802838F0 fadds f0,f2,f0` = the
  existing `0.5 + 256.0 * (x * 0.5)`.

### `fn_802837c0` - gx_band.rs:15669, `0x802837C0`

Verdict: **FIXED** (NaN clamp arms and index association).

* Clamp `0x802837C8 bc 4,1` / `0x802837DC bc 4,0`, and both output windows
  `0x80283854 bc 4,1`/`0x80283864 bc 4,0` and `0x8028387C bc 4,1`/
  `0x8028388C bc 4,0` all include unordered, so NaN passes where the old
  `<=` kept the upper bound. Fixed all four tests to `!(.. > ..)`.
* Index: `0x802837F8 fadds f1,f0,f2` = `1+x`; `0x8028380C fmuls f1,f1,f2`
  = `(1+x)*0.5`; `0x80283818 fmuls f0,f0,f1` = `256*((1+x)*0.5)`;
  `0x8028381C fadds f0,f2,f0`. Rust's `256.0 * (1.0+x) * 0.5` rounds
  `(256*(1+x))*0.5`; changed to `256.0 * ((1.0+x) * 0.5)`.

### `fn_80291a10` - gx_band.rs:14459, `0x80291A10`

Verdict: **FIXED** (division/multiplication association of the phase byte).

* `0x80291BCC fdivs f0,f2,f28` with `f28` = `0x8042EC6C` = pi, then
  `0x80291BD0 fmuls f0,f29,f0` with `f29` = `0x8042EC68` = 128, then
  `0x80291BD4 fsubs f1,f0,f30` (`0.5`). This is `128*(phase/pi) - 0.5`;
  Rust had `(128/pi)*phase - 0.5`.
* Verified the rest: the 0x10-byte `lbz`/`stb` copy, the 0x10..0x28
  `lfs`/`stfs` copy, the LCG pair `0x343FD/0x269EC3`, `hi/65536`,
  `2*unit-1`, `flag*(phase*sweep)/100`, the `0x802E7E44` call, and the
  post-loop copy order (0x68,0x2C,0x30,0x44,0x50,0x54,0x6C, ...).

### `fn_80288490` - gx_band.rs:21282, `0x80288490`

Verdict: **FIXED** (missing `+0xDC` latch clear).

* `0x802888A4 lbz r0,0xDC(r29)` + `0x802888A8 cmpi` + `0x802888AC bc 12,2`
  skip, else `0x802888B0 li r0,0` + `0x802888B4 stb r0,0xDC(r29)`. This is the
  join point reached from both `accumulated < 1.0` (`0x802886B4`) and the
  fractional store (`0x80288878`); the only path that skips it is the `+0xE0`
  early return. Added the conditional clear after the draw block.
* Also verified: `+0xE0` gate/increment, both LCGs, the `0x20000` reload from
  `+0x32`, the `0x100` fade block (matrix, `fn_80288390` args, `offset +
  (1-offset)*factor`), the `+0xDC`/`< 1.0` clamp, the `1.0 <= accumulated` test
  (`0x802886AC fcmpo` + `cror 2,1,2` + `0x802886B4 bc 4,2`), both hook/direct
  draw paths, and the fractional subtraction (2^52 + xoris idiom).
* `0x802886B8 bl 0x80294B20` is omitted in Rust; that callee is a pure
  `lis/ori` accessor returning `0x80423170` (verified at `0x80294B20`), so the
  call has no observable effect.

### `fn_8028e890` - gx_band.rs:24978, `0x8028E890` (shared `sample_shape`)

Verdict: **FIXED** (guard, six-way sign test, and both in-plane clamps treated
unordered differently from the ordered predicates).

* Guard: `0x8028E8D0 bc 4,0` (and `0x8028E8E4 bc 4,0`) continue when
  `|from| >= FLT_EPSILON` **or unordered**; Rust `eps <= abs` is false for NaN.
  Changed to `!(from_axis.abs() < eps) || !(to_axis.abs() < eps)`.
* Sign test, e.g. selector 0 at `0x8028E8F8 bc 4,1` (not GT -> L),
  `0x8028E90C bc 4,0` (not LT -> L), `0x8028E994 bc 4,0` (miss unless `from < 0`),
  `0x8028E9A8 bc 4,1` (miss unless `eps < to`). The exact predicate is
  `+1 iff from>0 && to<eps`, `-1 iff from<0 && eps<to`, else miss; unordered
  always misses. Replaced the `<=`/`<=` form.
* `Square`: `0x8028EDF0 bc 4,0` / `0x8028EE04 bc 4,0` reject when
  `!(|a| < 1+eps)` (unordered included). Changed to the negated ordered test.
* `Disc`: `0x8028F39C fcmpo sum,limit` + `0x8028F3A0 bc 4,0` reject when
  `!(sum < limit)`. Changed to `!(a*a + b*b < limit)`.
* Verified unchanged: `axis = (selector+1)%3` (`r6+4/r6+8/r6+0`), `fneg` +
  `fdivs` for `t`, `ps_sub`/`ps_madds0` lerp (`0x8028E92C..0x8028E948`), the
  `state+0x2C & 2` mirror block including the epsilon nudge, the
  `0x801C1160(matrix,sample,out)` call, and the returned `f1 = t`.
* `fn_8028ed30` (25035) and `fn_8028f2d0` (25092) are thin wrappers around this
  shared helper; the same fixes cover them. Spot-checked their clamp operand
  pairs: selector 1 uses sample[0]/sample[1] (`0x8028EFB4`/`0x8028EFC4`,
  `0x8028F07C`/`0x8028F08C`) and selector 2 uses sample[1]/sample[2]
  (`0x8028F178`/`0x8028F188`), matching Rust's plane mapping.

### `fn_80284f30` - gx_band.rs:16871, `0x80284F30`

Verdict: **FIXED** (mode-1 duration multiplicand read from the wrong field).

* `0x80284FD0 lwz r3,0xF4(r29)` is the multiplicand; `0x80284FE0 mullw` +
  `0x80284FE4 mulhw` form the signed 64-bit product with `r0 = state+0x0C`,
  then `0x80284FE8 bl 0x802DCEC4` (signed `__divdi3`, identified by its
  `rlwinm r9,r3,0,0,0` sign test) with divisor `1000`. Rust read `this+0xE8`;
  changed to `this+0xF4`. The mode-0 arm already read `+0xF4` (`0x80284FC0`).
* Verified the rest: the `call8` slot/args (`0x80284F60..0x80284F94`), the
  `limit < duration` check (`0x80284FF4 cmpl` + `0x80284FF8 bc 4,1`), the
  `frames < 3 ? frames : 2` count (`0x8028501C`), `call5(0x80268A50)` with
  `kind+0x40` in `r5` (`0x80284F78`/`0x8028502C`), the five `0x802698xx`
  setters, `animation+0x39 = this+0xD0`, `0x80268620(animation,state,-1,dur)`,
  and the `+0x114`/`+0xCF` stores.

## CORRECT (decoded, no change)

### `fn_802835b0` - gx_band.rs:15739, `0x802835B0`

* `0x802835B0 subfic r5,r3,3071` + `0x802835B8 divwu r5,r5,3072` is
  `-floor(value/3072)` in the `cmpi r3,0` signed-negative arm; the two
  unrolled `r6 -= 8/-1` loops and the second `divwu` block reproduce floor
  division and a remainder in `[0,3072)`, exactly Rust's truncate + adjust.
* Ratio loops `0x8028366C..` (`*2.0` `r6` times) and `0x802836C8..`
  (`*0.5` `-r6` times) match. Semitone `0x80283700 srawi r3,8` /
  `0x80283718 add r3,..` and the `0x802FA7B0` / `0x802FA7E0` tables match;
  remainder is non-negative, so the signed split idiom collapses to Rust's
  `>>8` / `&0xFF`.

### `fn_80286ca0` - gx_band.rs:15807, `0x80286CA0`

* `0x80286CC4 lfs f0,8(r4)`, `0x80286CBC lfs f2,0(r4)`, `0x80286CCC lfs
  f1,4(r4)` read the three plane words; `0x80286CE4/CEC/CF0 stfs` write
  `this+0xC020..0xC028`; `0x80286CE8 addi r4,r4,-16340` is `this+0xC02C`,
  `0x80286CF4 bl 0x801C0500`; `0x80286CFC..0x80286D00` store x at `+0xC060`
  and y at `+0xC05C`. Rust matches (store order across distinct addresses is
  immaterial).

### `fn_80295400` - gx_band.rs:14938, `0x80295400`

* Loop bound `0x80295614 lwz r0,0xC(header)` + `0x80295618 cmpl` +
  `0x8029561C bc 12,0`; node walk `0x80295440..0x80295478` with
  `relative < span` -> `0x80294D60(node, relative & 0xFFFF)`; payload
  `found + u32[found+4]`, names at `+0x94`, slots at `+0x74`
  (`0x8029548C..0x80295504`); `(byte+0x55)&0xFF <= 1` filter and the
  `0x802951E0`/`0x80295300` dispatches (`0x80295560..0x802955BC`); flags
  clear/set at `0x802955E8..0x80295608` (beq when `missing == 0` goes to the
  `oris 0x4000` arm). Rust matches all of it.

### `fn_8028dc70` - gx_band.rs:17065, `0x8028DC70`

* The inlined index resolver matches `track_frame_index` arm for arm: count<2
  (`0x8028DCCC`), plain clamp (`0x8028DCF4..0x8028DD14`), reversed
  `0x80` arm (`0x8028DD18..0x8028DD98`), step/`0x20`/`0x40` ping-pong
  (`0x8028DD9C..0x8028DE40`), and the fractional `0x80` arm
  (`0x8028DE44..0x8028DF5C`), including `xoris 0x8000`/`2^52` and
  `0x802DCC4C`.
* Packing `0x8028DF60`: `frame = r0 & 0xFFFF`, source =
  `desc+0x20 + stride*frame` (`mullw`), `bit = 1`, `cmp bit, mask`
  (`0x8028DF94 bc 4,1`), `and key,bit`, one byte copy, dest `+1`,
  `rlwinm bit,1,16,30` (same as `(bit&0x7FFF)<<1` for masks <= 0xFF).

### `fn_8028dfc0` - gx_band.rs:17117, `0x8028DFC0`

* Same resolver; packing at `0x8028E2B0`: source =
  `desc+0x20 + (stride*frame)<<2`, `lfs`/`stfs` per channel (bit-preserving
  vs Rust's `u32` copy), dest `+4`, same bit step.

### `fn_80299510` - gx_band.rs:22890, `0x80299510`

* Two normalisations (`0x80299558`, `0x80299648`, `0x80299714`) and their
  guards: `0x80299598 fcmpo` + `cror 2,0,2` + `0x802995A0 bc 4,2` take the
  jitter arm only for ordered `length2 <= FLT_MIN`. `square_length(&[v2,v0,v1])`
  matches `ps_mul`/`ps_madd`/`ps_sum0` at `0x80299580..0x80299594`.
* Three-draw jitter `0x802995A4..0x80299644` (`2*(hi/65536)-1`), two-draw axis
  jitter `0x8029969C..0x80299710`, `0x80296820(ctx,out,node,vec,dir,offset,axis)`
  at `0x8029973C`, the extra LCG fraction `0x80299740..0x80299794`, and
  `angle = 1 + 0.01*sbyte*fraction` (`0x802997D0..0x80299814`) plus the vtable
  draw arg order `0x802997C4..0x8029981C` all match.

## UNSURE / not reached (left untouched)

These remaining medium bodies were sampled but not proven end to end in this
pass, so no edits were made:

* `fn_8028c7a0` (21610), `fn_8028cee0` (23746), `fn_802a1090` (27715):
  descriptor-resolver/index machines; the first arms were sampled, the
  binary-search addresses and the multi-group emitter were not exhaustively
  cross-checked.
* `fn_80291100` (26147, 2,320 bytes), `fn_8029c820` (22611), `fn_802a1090`,
  `fn_8028a6f0` (29320), `fn_8028b6c0`/`fn_80289410`: large multi-call / ramp
  bodies; not decoded end to end.
* `fn_80286d80` (16318) bubble sort, `fn_80280ba0` (16074) grid rebuild:
  sampled only.
* `geometry.rs`: `fn_8000ca50` (3775) and `fn_8000e060` (4006) remain as lane Q
  left them (UNSURE: GX phase/record mapping). All other geometry medium bodies
  were settled by lanes Q/Y; the `# Confidence` marker at line 1687 in
  `geometry.rs` is text (`low bit of ...`), not a confidence line.
