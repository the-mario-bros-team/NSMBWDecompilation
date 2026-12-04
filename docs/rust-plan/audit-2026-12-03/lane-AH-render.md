# Lane AH - `src/render/` (gx_band.rs, geometry.rs)

Scope: remaining `# Confidence: medium`/`low` bodies not settled by lanes Q/Y.
Everything below was decoded from `work/dol/main.elf`
(`0x80000000..0x802FFFFF`) with `node tools/disasm-ppc.js work/dol/main.elf
<addr>` (`LEN` large, `STOP=0`); `sdata2` values were read from the same image
with a small ELF/vaddr reader. Only `src/render/gx_band.rs` was edited.

`geometry.rs`: the remaining medium bodies there are `fn_8000ca50`/`fn_8000e060`
and they were already settled/left by lanes Q/Y; no new geometry edits.

Verification: `cargo check --lib` reached **0 errors, 24 warnings** after every
edit to this file (the very last re-run was blocked by an unrelated,
concurrently edited `src/resource/archive.rs:4794` error from another lane;
see "Verification" at the end).

## FIXED

### `fn_8028e5e0` - gx_band.rs, `0x8028E5E0`

Verdict: **FIXED** (NaN branch polarity in the middle-component test and in the
disc test).

* `0x8028E658 fcmpo b,0` + `0x8028E664 bc 4,1` returns `3` only when `GT`;
  `0x8028E670` + `0x8028E674 bc 4,0` returns `3` only when `LT`. Unordered
  passes both. Rust used `!(b <= 0)` / `!(0 <= b)`, which returns `3` for NaN.
  Replaced with `if b > 0.0` / `if b < 0.0`.
* `0x8028E6C8 fcmpo sum,1.0` + `0x8028E6D0 bc 4,1` returns `1` unless `GT`.
  Rust's `sum <= 1.0` returns `4` for NaN; changed to `!(sum > 1.0)`.
* Permutations themselves were verified equal: mode 0 at `0x8028E600`, mode 1
  at `0x8028E61C` (`(x,z,-y)`), mode 2 at `0x8028E63C` (`(-y,x,z)`).

### `fn_8028e6f0` - gx_band.rs, `0x8028E6F0`

Verdict: **FIXED** (same middle-component NaN polarity).

* `0x8028E770`/`0x8028E780` use the same `bc 4,1`/`bc 4,0` pair as above.
  Replaced `!(b <= 0)`/`!(0 <= b)` with `b > 0.0`/`b < 0.0`; range arms were
  already correct.

### `fn_8028e7e0` - gx_band.rs, `0x8028E7E0`

Verdict: **FIXED** (NaN falls in the `1` arm).

* `0x8028E860 fcmpo v,0` + `0x8028E864 bc 4,1` returns `2` only for `GT`;
  `0x8028E870` + `0x8028E874 bc 4,0` returns `3` only for `LT`; zero and NaN
  fall through to `0x8028E87C li r3,1`. Rust sent NaN to `2`; changed to
  `v > 0.0` / `v < 0.0` / else `1`.

### `fn_80292b60` - gx_band.rs, `0x80292B60`

Verdict: **FIXED** (one missing pointer dereference before the factory virtual
call).

* `0x80292B78 lwz r11,0x20(r3)`; `0x80292B88 lwz r3,0xBC(r11)`;
  `0x80292B98 lwz r3,0x20(r3)`; **`0x80292BA8 lwz r3,0(r3)`**;
  `0x80292BAC lwz r12,0(r3)` is the vtable load; `0x80292BB0 lwz r12,0x4C(r12)`
  the slot; `0x80292BB8 bcctr` uses `r3` = the last loaded object.
* Rust stopped one load early, so both the receiver and the slot base were
  wrong. Added the fourth load to `factory`.

### `fn_80294b30` - gx_band.rs, `0x80294B30`

Verdict: **FIXED** (first pointer array written/read one word too high).

* `0x80294BC4 addi r12,r10,4` (`r10` = `vectors`) is the first cursor;
  `0x80294BF8 stw r4,0(r12)` is the first store, at `vectors+4`, followed by
  `0x80294BFC addi r12,r12,4`.
* `0x80294BD8 addi r31,r10,4` with `r10 = vectors+4*count` is the first delta;
  it is read at `0x80294C04` **after** the first store, then advanced by 4.
* Rust incremented `cursor`/`delta` before the first store, so array 0 started
  at `vectors+8` and read deltas at `vectors+4*count+8`. Rebuilt the loop as
  store -> `cursor += 4` -> read delta -> `delta += 4`.
* Array 1 (`0x80294C38`, `vectors+8*count+8`) was already correct.

### `fn_80296ce0` - gx_band.rs, `0x80296CE0`

Verdict: **FIXED** (unordered branch polarity of the two clamps).

* `0x80296D5C fcmpo residual,1.0` + `0x80296D60 bc 4,0` enters the `>= 1` arm
  unless ordered `LT`; `0x80296D80 fcmpo residual,65535` + `0x80296D84 bc 4,1`
  takes the truncate arm unless ordered `GT`. Both therefore also handle NaN.
  Rust's ordered `<=` tests sent NaN to the `1` / `0xFFFF` arms differently.
  Changed to `!(residual < 1.0)` and `!(residual > 65535.0)`.
* `0x80296D30 rlwinm seed,16,16,31` fraction, `0x80296D38..D50` `2^52` idiom,
  `0x80296D54 fmuls scale`, `0x80296D94 fctiwz` truncation verified.

### `fn_8029cfc0` - gx_band.rs, `0x8029CFC0`

Verdict: **FIXED** (extra inverse-matrix transform removed from the mode 5/7
column; NaN normalise polarity in `normalize_axis`).

* First axis: `0x8029D03C lfs` / `0x8029D040 bl 0x80238420(axis,+0x68,axis)`
  matches Rust. The mode 5/7 column `0x8029D128..0x8029D14C` builds
  `[this+0x6C, this+0x7C, this+0x8C]` and goes **straight** to the squared
  length at `0x8029D144`; there is no `0x80238420` call in that arm.
* `normalize_axis` guard: `0x8029D060 fcmpo` + `0x8029D064 bc 4,0` normalises
  unless ordered `LT`; changed from `epsilon <= length2` to
  `!(length2 < epsilon)`. Fallback `[0,1,0]` from `0x8042EF1C`/`0x8042EF18`
  (image-checked) is unchanged.

### `fn_80298720` - gx_band.rs, `0x80298720`

Verdict: **FIXED** (sqrt-ramp guard includes unordered).

* `0x8029888C fcmpo ramp,0` + `0x80298890 cror 2,0,2` + `0x80298894 bc 4,2`
  take the `0x80237BA0` arm unless `LT|EQ`; NaN takes it too. Rust's
  `zero < ramp` sent NaN to the zero arm. Changed to `!(ramp <= zero)`.
* Register roles re-verified: `0x802987C4/C8/D0/D4/D8/DC/E0/E4` map f1..f8 to
  f24..f31; `0x80298830/38` extract `0x01000000`/`0x00020000`; the ring/axis/
  middle stores and the `0x802989DC..F8` `0x80296820` call match Rust.

### `fn_80298b80` - gx_band.rs, `0x80298B80`

Verdict: **FIXED** (angle rounding association; live-in `f28` documented).

* `0x80298CE0 fmuls f1,pi,frac` then `0x80298CE4 fmuls f27,2.0,f1` is
  `2*(pi*frac)`, not Rust's `(2*pi)*frac`. Fixed. (The same body at
  `0x80298D...` has no other `f2`/`f3` issue.)
* `0x80298E44/0x80298E4C` and `0x80298DF4` forward `f28` for angle offset/step.
  This ABI has no f5 argument; `f28` is a live-in non-volatile register with no
  call sites in `main.elf`, so it stays modelled as zero (UNSURE below).

### `fn_80298ed0` - gx_band.rs, `0x80298ED0`

Verdict: **FIXED** (signed count/guard and angle association).

* Guard `0x80298F78 cmpi r6,1` + `0x80298FA4 bc 12,0` is a signed `< 1` return.
  Signature changed `count: u32` -> `i32`, guard `count <= 0`, loop index and
  `total` signed. Ring step `0x8029943C..0x80299454` uses `xoris` (signed
  conversion) of `count`, now matched by `count as f32`.
* `0x80299068..74` and `0x802991D4..E0` compute `(pi*frac)` then `*2`; changed
  both from `two*pi*frac` to `two*(pi*frac)`.
* All vector stores, `0x80296820` argument order, ellipse `ratio`, and the
  `fres` Newton chain (`0x8029D680..9C`) were checked and match.

### `fn_80296820` - gx_band.rs, `0x80296820`

Verdict: **FIXED** (first/second random draw swapped in the spin matrix).

* `0x80296B8C..B9C`: `f7` = second-draw fraction, `f1` = first-draw fraction.
  `0x80296BA0 fmuls f1,f6,f1` = `emitter+0x80 * r1`;
  `0x80296B98/B A4` = `2*(pi*r2)`. Rust passed `0x80*r2` and `2*(pi*r1)`;
  swapped to `r1`/`r2`.
* The three-draw spin term `0x802969B4..80296A3C` (cross/sin/cos combination)
  and the one-draw percentage term `0x80296C18..CA4` were verified unchanged.

### `fn_802ac0e0` - gx_band.rs, `0x802AC0E0`

Verdict: **FIXED** (missing byte store after the `+0x54` virtual call).

* `0x802AC11C cntlzw r0,r28` + `0x802AC120 rlwinm r0,r0,27,5,31` +
  `0x802AC124 stb r0,0x0E(r3)`. The rotate/mask keeps only the `clz == 32`
  bit, i.e. it stores `(param_3 == 0) as u8`; Rust previously left the byte
  untouched. Added the store.

### `fn_802a64b0` - gx_band.rs, `0x802A64B0`

Verdict: **FIXED** (NaN normalize polarity only; matrix chain otherwise exact).

* `0x802A65E0 fcmpo len2,epsilon` + `0x802A65E4 bc 12,0` skips only ordered
  `LT`; changed the inline axis2 guard to `!(length2 < epsilon)`.
* `normalize3` (`epsilon <= length2`) used by the axis0 arm was changed to the
  same `!(length2 < epsilon)` rule; this is also the listing rule at
  `0x802A6564` (`bc 4,0`) and at the other callers (`0x802A367C`,
  `0x802A36F8`, `0x802A32xx`).
* Everything else in the 928-byte body matches: callback `0x802A6514`, bias
  select `0x802A6518..44`, matrix slots `0x802A6624..6678`, node phases
  `0x802A667C..6734`, `0x802961E0` at `0x802A6788`, side matrix
  `0x802A679C..67F4`, concat `0x802A67F8`, two transforms
  `0x802A67FC..6818`, and `stfs f2,0x18(out)` at `0x802A681C`.

## CORRECT (decoded, no change)

### `fn_8029ed70` - gx_band.rs, `0x8029ED70`

* `0x8029ED78..94`: `r4=param_3`, `r5=*(param_3+0x24)+0x9C`, `r6=param_2`
  forwarded to `0x8029B340`; state sequence `0x8029ED98..D C`
  (`0x801C5820(0,1,1)`, `0x801C4780(0xD,0x80429AA0,2)`, `0x801C4070`,
  `0x801C37C0(9,1)`, conditional `(0xD,2)`), arrays
  `0x801C40B0(0,9,1,4,0)` / `(0,0xD,1,0,0)`, 52-byte matrix at `r1+8`,
  `0x801C9940(...,0)`, `0x801C9A60(0)`.

### `fn_802a16d0` - gx_band.rs, `0x802A16D0`

* Same sequence minus the local matrix, with the table `r13-0x5BC0 =
  0x80429AC0`; every constant and call matches.

### `fn_802a1050` - gx_band.rs, `0x802A1050`

* `0x802A1060 mr r31,r3`, `r3=r4`, `r4=r5`, `r5=r31`, call `0x801C1530`, return
  `r31`; exactly `call3(FN_801C1530, a, b, dst); dst`.

### `fn_802ac2e0` - gx_band.rs, `0x802AC2E0`

* `0x802AC2F0 rlwinm 25,31,31` tests `descriptor+0x50 & 0x80`;
  set -> `0x801C0540(descriptor+4, object+0x84, local)` at `0x802AC308`;
  clear -> `object+0x84`; then `0x801C9940(matrix,0)` and `0x801C9A60(0)`.

### `fn_802aefa0` - gx_band.rs, `0x802AEFA0`

* `0x802AEFC0` buffer null check; `0x802AEFD4..F4` the `cntlzw` mask reduces to
  `(u16[+0xFC] >> 1) - 1` (the mask only zeroes it when the word is zero);
  `0x802AEFF8/FFFC` `start >= capacity`; `0x802AF008..18` `min(length, room)`;
  `0x802AF01C..28` copy at `buffer + (start<<1) & 0x1FFFE`; `0x802AF02C..44`
  cursor store at `+0xFE`, zero terminator, and return `count & 0xFFFF`.

### `fn_802ab4f0` - gx_band.rs, `0x802AB4F0`

* Call `0x801AB1C0(*(r13-0x5B88))` and the returned `0x00070007` are correct.
  The listing also programs IABR/DABR/SPRG4/SPRG5 at `0x802AB504..B530`
  (`0x00040004`, `0x00050005`, `0x00060006`, `0x00070007`); those debug-SPR
  writes are not modelled (no runtime helper), so this is CORRECT for the
  observable call/return and UNSURE for the SPR side effects.

## UNSURE / limitations

* `fn_80298b80` (`0x80298B80`): the original forwards `f28` (a live-in
  non-volatile register) as `f5`/`f6`; there is no f5 in this ABI and no
  branch to `0x80298B80` exists in `main.elf`, so the value is modelled as
  zero. The angle rounding fix above is independent of that.
* `fn_802aeda0` (`0x802AEDA0`): the zero-fill loop at `0x802AEE18..EE38` runs
  `wanted+1` times only when `wanted+1 > 0`; Rust's `while i <= wanted as u32`
  would run a huge count for a negative `wanted` (the earlier `cmpl` against
  the capacity would almost always allocate/fail first). Left as is; no
  observable caller passes a negative count.
* `fn_8029f900` (`0x8029F900`, 3392 bytes) was sampled (inlined `fn_802a16d0`,
  bias arm, mode-7 matrix branches) but not proven end to end; no edit.

## Verification

`cargo check --lib` was run after each batch and again at the end: **0 errors,
24 warnings** (`Finished dev profile`). One intermediate run was blocked by an
unrelated concurrent edit in `src/resource/archive.rs:4794` from another lane;
that edit was fixed by its owner before the final run.
