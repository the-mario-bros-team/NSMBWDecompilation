# Lane Q - `src/render/` (geometry.rs, gx.rs, gx_band.rs)

Scope: `# Confidence: medium`/`low` bodies only. Every verdict below was read
from `work/dol/main.elf` (the `main.dol` image, `0x80000000..0x802FFFFF`), with
`node tools/disasm-ppc.js work/dol/main.elf <addr>` (`LEN`/`STOP=0`). The lockstep
checker does not compare FIFO writes, so each FIFO body was checked against the
store order and component list in the listing itself.

`cargo check --lib`: 0 errors, 24 warnings (baseline unchanged).

## FIXED

### `fn_8000e910` - geometry.rs:2638, `0x8000E910`

Verdict: **FIXED** (r5/r6 roles were swapped).

* `0x8000E92C` `mr r31,r4` (uv_flag), `0x8000E934` `mr r30,r6`,
  `0x8000E93C` `mr r29,r5`.
* The two `(u16)` scale factors are built from **r30 = r6**:
  `0x8000EAC4 lfs f1,0x4(r30)`, `0x8000EAD4 lfs f0,0x0(r30)`, and the products
  at `0x8000EAF8`/`0x8000EB08`.
* The final 2-float translation is **r29 = r5**: `0x8000EB98 lfs f1,0x0(r29)`,
  `0x8000EB9C lfs f2,0x4(r29)`, call `0x801C0C10` at `0x8000EBA8`.
* Rust read `scale` (r5) for the multiply and `offset` (r6) for the last
  translation. Fixed to multiply by `offset` (r6) and translate by `scale`
  (r5); corrected the two `# Arguments` bullets and the two inline comments.

### `fn_802a0660` - gx_band.rs:17373, `0x802A0660`

Verdict: **FIXED** (float read as an integer bit pattern).

* `0x802A06F4 lfs f0,0x14(r1)` loads the first word returned by
  `0x801C9900` as a **float**, then `0x802A06F8 fctiwz f0,f0` truncates it and
  the `stfd`/`lwz 0x34(r1)` pair recovers the i32. So `mode` is
  `(i32)f32_at(projection[0])`.
* Rust switched on `projection[0] as i32` (the raw bits). For `1.0f` that is
  `0x3F800000`, so the mode-1 arm (`0x802A0804`, `dst+0x2C += offset`) was
  unreachable. Fixed to `f32::from_bits(projection[0]) as i32`.
* Also matched the NaN arm of the direction test: `0x802A074C fcmpo` +
  `0x802A0750 cror 2,1,2` + `0x802A0754 bne` takes the subtract arm
  `0x802A07A4` for negative **or unordered** `direction[2]`; Rust now tests
  `!(direction[2] >= zero)`.

### `fn_80282040` - gx_band.rs:16417, `0x80282040`

Verdict: **FIXED** (float add association in the band / lower-right arm).

* In the `x >= 0, d <= 0` arm: `0x802820F4 fadds f1,f4,f1` computes
  `2.0*d + 0.88*x`, then `0x802820FC fadds f0,f2,f1` computes
  `-0.12 + (2.0*d + 0.88*x)`.
* Rust had `(-0.12 + 2.0*d) + 0.88*x`, a different rounding order. Fixed to
  `-0.12 + ((2.0 * d) + (0.88 * x))`. All other arms verified equal
  (`0x8028206C`, `0x80282088`, `0x8028210C`, `0x80282150`, `0x80282194`), and
  the final `+1.0` read-modify-write at `0x802821CC..0x802821D8` is preserved.

### `sincos_table` - gx_band.rs:26491 (`0x80296160`/`0x802961E0` shared body)

Verdict: **FIXED** (fused multiply-add modelled as unfused f64 add + f32 cast).

* `0x802961BC ps_madds0 f1,f0,f2,f3` and (for the separate-output variant)
  `0x8029623C ps_madds0 f0,f0,f2,f3` are fused single-precision
  `sin1*frac + sin0` / `cos1*frac + cos0`.
* Rust used `(a as f64 * b as f64 + c as f64) as f32`, which rounds to f64 and
  then f32 (double rounding) and does not use the interpreter's fused path.
  Replaced with `platform::fmadds(..)`, the repository's Broadway oracle.

### `band_table_sincos` - gx_band.rs:28010 (`0x80296260`/`0x802963B0` shared)

Verdict: **FIXED** (same fused issue).

* `0x80296320 ps_madds0 f0,f5,f8,f2` and `0x8029633C ps_madds1 f1,f5,f8,f2`
  are the fused table samples; `0x8029636C`/`0x8029640C` repeat the pattern in
  the matrix builder.
* Replaced the f64-arithmetic emulation with `platform::fmadds`.

### `fn_80296260` - gx_band.rs:28063, `0x80296260`

Verdict: **FIXED** (fused multiply-add only; all operands/offsets correct).

* `0x80296394 ps_madds0 f2,f2,f1,f3` (result pair stored by `0x8029639C`).
* Replaced the f64 expression with `platform::fmadds`. Verified: scaling
  `0x8029628C`, abs/reduce `0x8029629C..0x802962CC`, row masks
  `0x80296300`/`0x80296310`, sign folds `0x80296330/0x80296348/0x80296368`,
  `ps_muls1`/`ps_muls0` at `0x8029637C/0x80296384`, store offsets
  `0x8029639C`(+0)/`0x802963A0`(+8).

### `fn_802963b0` - gx_band.rs:28166, `0x802963B0`

Verdict: **FIXED** (fused multiply-add only; every store offset matches).

* `0x802963F0`-area `ps_madds0 f6,f6,f1,f8` (the two lanes written at +0x04 and
  +0x08), replaced by `platform::fmadds`.
* Verified the whole product chain and the seven stores against the listing
  (`+0x00`, `+0x04`, `+0x08`, `+0x2C`, and later `+0x0C/+0x1C/+0x24`).

## CORRECT (decoded instruction by instruction, no change)

### `fn_8000ebf0` - gx.rs:156, `0x8000EBF0`

* `0x8000EC14 li r3,0x80` + `0x8000EC18 bl 0x801C5570` = `GXBegin(0x80,0,4)`.
* `0x8000EC1C cmpi r30,0` + `0x8000EC20 beq 0x8000ECF0`: fall-through is
  `flip != 0` and is the `(0,0,0),(1,0,0),(1,1,0),(0,1,0)` block
  (`0x8000EC2C..0x8000ECE8`); `0x8000ECF0..0x8000EDB4` is the `flip == 0` block
  `(0,1,0),(1,1,0),(1,0,0),(0,0,0)`. Both UV tables `(0,0),(1,0),(1,1),(0,1)`.
* Store order per vertex is x,y,z then `stb` x2 (`0x8000EC2C..0x8000EC50`,
  etc.). Rust matches, including the per-vertex `r31` UV test.

### `fn_80007520` - geometry.rs:1045, `0x80007520`

* `0x80007528..0x80007558`: r4=1, r5=&sp+0x10 word(0), r6=1000, r7=1000,
  r8=0x80, r9=0x80, r10=2, stack 0x8=2, call `0x801645F0`; zero status returns
  0 (`0x8000755C..0x80007568`).
* `0x80007570 bl 0x80164B20` with r3=0x1F, result stored at sp+0x14; constants
  `r2-0x7FE8/-0x7FE4/-0x7FE0/-0x7FDC` = 0.5/-0.5/0.0/1.0 (image-checked), call
  `0x80253C70(ptr,f1..f6)`; then f1=f2=f3=f4=0.5 (`0x80007598..0x800075AC`),
  `0x80253D00`, `0x801644F0(0)`, return 1.

### `fn_80007610` - geometry.rs:1141, `0x80007610`

* `0x80007634 bl 0x80164770` forwards r3..r8; `0x8000764C` resolves r3=p6 via
  `0x80164B70`; `0x80007664 lwz r30,0x14(r3)` is the table.
* `0x80007668/0x80007768` call `0x8016E4F0`, which is a one-word tail thunk
  `b 0x802B9170` (verified at `0x8016E4F0`: `4814ac80 b 0x802b9170`), so the
  Rust call of `0x802B9170` is equivalent.
* Twenty `0x802CD050(table, r13-0x7FF8-8i)` calls at
  `0x8000767C..0x80007760`; final `r4=*(r31+8)`, `stfs 1.0` at `+0x30`
  (`0x8000776C..0x80007778`).

### `fn_8000d740` - geometry.rs:2545, `0x8000D740`

* `0x8000D75C addi r31,r4,0x4000`, `0x8000D76C sth`, `0x8000D770
  psq_l f1,0(r4),1,3` (unsigned 16-bit; Rust's `u16` wrapping add),
  `0x8000D778 fmuls` by `0x8042B0E0` = 0.00390625 (checked), evaluators
  `0x80237C40` then `0x80237BD0` (`0x8000D77C`/`0x8000D79C`).
* Stores: `+0xD0C = scale*first` (`0x8000D788`), `+0xD1C = 0` (`0x8000D7AC`,
  `0x8042B0E4` = 0.0), `+0xD10 = scale*second` (`0x8000D7B0`),
  `+0xD20 = -scale` (`0x8000D7A8/0x8000D7B4`), `+0xD24`/`+0xD28 = scale`.

### `fn_80296160` - gx_band.rs:26562, `0x80296160`

* `0x80296160..0x802961C8` is the table sampler: scale `r2-0x4388` =
  `256/(2*pi)` (checked), `fabs`, reduction loop `0x8029617C..0x80296194`
  (branch-if-not-GT enters when `t > 65536`, `bge` repeats), `psq_st ...,1,3`
  saturation, `lhz`/`rlwinm 4,20,27`, row stride 0x10, `ps_madds0` at
  `0x802961BC`, `ps_neg`+`ps_merge01` at `0x802961C4/0x802961C8`, final
  `psq_st ...,0,0`. Rust (with the fused fix) reproduces this.

### `fn_802961e0` - gx_band.rs:26599, `0x802961E0`

* Same sampler; `0x80296240 ps_merge10` + `0x80296244 psq_st f2,0(r4),1,0`
  stores the cosine to `r4` **before** the conditional `ps_neg`/`psq_st` of the
  sine to `r3` (`0x8029624C..0x80296250`). Rust stores cos then sin, so aliasing
  behaves identically.

### `fn_802a3160` - gx_band.rs:29897, `0x802A3160`

* Node resolution `0x802A31B0..0x802A31F8` (r6==0, `*(ctx)`, `+0x3C`,
  `u16[desc+0x42]` stride, loop while `*(node+0xC) != 1`) matches.
* Cross/normalise: `0x802A3220/0x802A3234` `0x801C1530(reference, bias, axis0)`
  with bias = node+0xCC when `flags&8==0` else ctx+0xC8 (`0x802A3214` mask 28);
  fallback `ctx+0xBC..+0xC4` at `0x802A3298`; second cross/normalise at
  `0x802A32B0..0x802A32FC` (epsilon compare is `blt` there, i.e. skip when
  below).
* Matrix slots `0x802A3300..0x802A3374`: stored order is
  `axis0[0],ref[0],axis2[0],vec[0], axis0[1],...` matching Rust's twelve
  assignments; node `+0xCC..+0xD4` get `axis2`.
* Side matrix `0x802A3488..0x802A34F0` matches every one of the twelve stores
  (including `side[3] = f1 - c*f1`, `side[11] = -s*f1`).
* `0x801C0540(r3=matrix sp+0x88, r4=side sp+0x58, r5=composed sp+0xB8)` at
  `0x802A34F4` matches `call3(matrix, side, composed)`; the two
  `0x801C1160(composed, point, out)` calls at `0x802A3504/0x802A3514` match.
* FIFO: `0x802A352C..0x802A3534` out_a x,y,z; bit-0 `(1.0, f2)` at
  `0x802A353C..0x802A3544`; out_b at `0x802A355C..0x802A3564`; bit-0
  `(0.0, f2)` at `0x802A356C..0x802A3574`.

### `fn_802a3a20` - gx_band.rs:30128, `0x802A3A20`

* Guard `0x802A3AA0 cmpi r26,0` + `blt`; vertex count `0x802A3A50 rlwinm 1,0,30`
  + `addi 2` + `0x802A3A78 rlwinm 0,16,31` = `(2*count+2)&0xFFFF`; GXBegin
  `0x802A3A7C..0x802A3A94` with `(0x98,0,count)`.
* Reciprocal `0x802A3A84 fres` + `ps_add`/`ps_mul`/`ps_nmsub`
  (`0x802A3A88..0x802A3A90`) = `2e - n*e*e`, matching `refine`.
* Weights: `0x802A3AE4 lfs f6,0(r31)` (=w0), `0x802A3AF0 lfs f7,4(r31)`
  (=w1); P2*w0 (`0x802A3AF4`), P1*w1 (`0x802A3B00`), sum, then `+P0`
  (`0x802A3B34`), FIFO stores `0x802A3B4C/0x802A3B58/0x802A3B64`. Texture
  `index*inv` (`0x802A3B6C..0x802A3B88`). Index increments once per pair
  (`0x802A3C34`), weights advance 8 (`0x802A3C30`), `bdnz` over `count+1`.

### `fn_802a08a0` - gx_band.rs:17445, `0x802A08A0`

* `0x802A08B8..0x802A08C8` `ps_mul`/`ps_madd`/`ps_sum0` = `x*x+y*y+z*z`
  (same as `square_length`); epsilon `r2-0x4104` = `0x8042EF7C`; `0x802A08D0
  bc 4,0` = normalise when `length2 >= epsilon`; scale via `0x80237BA0`
  (`0x802A08DC`); stores x,y pair then z (`0x802A08F0/0x802A08F8`); returns 1.

### `fn_802a0910` - gx_band.rs:17485, `0x802A0910`

* `0x802A0910..0x802A0928`: `ps_mul` (y*y,z*z), `ps_madd` (x*x+y*y),
  `ps_sum0` (+z*z). Rust reproduces with `fmuls`/`fmadds`/`fadds` in that
  order.

### `fn_802a09f0` - gx_band.rs:17524, `0x802A09F0`

* `0x802A09F4/0x802A09FC` load (+0xAC,+0xB0) and (+0xB8,+0xBC); `ps_sub`
  (`0x802A0A00`); then (+0xB4) and (+0xC0) singles, `ps_sub`
  (`0x802A0A14`). Both results spill to sp+8/sp+0x10, then x,y,z at
  `0x802A0A28..0x802A0A30`. Rust reads all six first and stores x,y,z.

### `fn_802a71d0` - gx_band.rs:32295, `0x802A71D0`

* Guard `0x802A74D4`; weights `0x802A7564` (`t*i/count`), `0x802A7574`
  (`t*t`), `0x802A7588` (`half*t2` = w2), `0x802A759C` (`w2-t`, +half = w0),
  `0x802A75A0` (`-t2+t`, +half = w1). Prologue record at `t=0`
  (`0x8042F028` = 0.0, checked).
* Emit: `0x802A7928 lfs f5,4(ramp)` / `0x802A7938 lfs f6,0(ramp)`; the three
  record vectors are combined `A*f5 + B*f6 + C` (`0x802A793C..0x802A7998`),
  which is Rust's `P1*ramp0 + P2*ramp1 + P0` (same grouping). FIFO
  `0x802A79A0/0x802A79A8/0x802A79B0`; texture `sample*inv_samples`
  (`0x802A79C8/0x802A79CC`) and `rec+0x24`.
* Inner guard `0x802A790C` (`blt` on samples) and `count+1` ctr loop; GXBegin
  count `(2*samples+2)&0xFFFF`.

### `fn_80283420` - gx_band.rs:16220, `0x80283420`

* Save/restore nesting: first `0x801B1140` -> r31, second -> r30; restore r30
  at `0x80283478`, r31 at `0x80283508`.
* List ops: remove `owner+4` (`0x80283454`), insert into `owner+0x10` with the
  `owner+0x14` sentinel (`0x8028345C..0x80283470`), remove `owner+0x10`
  (`0x8028348C`), then walk from `owner+8` while `*(next-0x54) > level`
  (`0x80283498..0x802834B8`), insert at `owner+4` (`0x802834C0..0x802834CC`).
* Tail walk `0x802834DC..0x80283504`: stop at `owner+8`, break on level <= 1,
  skip `0x802818C0` when level == 0xFF, advance by `lwz r29,0(r29)`.

### `fn_80287930` - gx_band.rs:16502, `0x80287930`

* Flag bits: `0x802879B8` mask 24 -> bit 0x80 -> node byte 1; `0x802879D0`
  mask 23 -> 0x100 -> bit 2; `0x802879F4` mask 20 -> 0x800 -> bit 4.
  Node `+0x65 = *(*(this+0xB8)+0x23)` (`0x802879E4`).
* Counter `lhz r4,0xE8` + `add credit` + `sth` (`0x80287990..0x8028799C`);
  `node+0xF4 = this`; `this+0x10++`.
* Matrix chain exactly as Rust: `0x801C04D0`, `0x802963B0`, `0x80296530`,
  `0x80289070`, `0x801C07A0`, `0x801C0540(local,world,local)`,
  `0x80294440(*(param4+0xC8),world)` + concat (`0x80287A94..0x80287AAC`),
  `0x80238200(local,local,param6)` (`0x80287AD4..0x80287AE0`), repeat and sum
  the translation column `+0x0C/+0x1C/+0x2C` (`0x80287B24..0x80287B54`).
* Record guard `0x80287B5C..0x80287B94` (`lha track[0]`, bytes +2,+3,+4,
  `track[7]&2`) and the ten-byte copy `0x80287BA8..0x80287BEC`.

### `fn_802abf50` - gx_band.rs:33733, `0x802ABF50`

* `0x802ABF50 lwz r12,0(r4)`, `mr r0,r3`, `mr r3,r4`, `lwz r12,0x14(r12)`,
  `mr r4,r0`, `bcctr` -> `slot(other, this)`. Rust `call2(slot, other, this)`.

### `fn_802a3140` - gx_band.rs:12876, `0x802A3140`

* `fres f0,f1`; `ps_add f2,f0,f0`; `ps_mul f0,f0,f0`;
  `ps_nmsub f0,f1,f0,f2`; `fmr f1,f0`. Rust `inv = 1/x`, `fmuls(inv,inv)`,
  `fnmsubs(x, square, inv+inv)` with the repository's `fres` convention.

## UNSURE / not reached (left untouched)

These medium bodies were inspected but are too large to certify in this pass or
hinge on opaque GX-attribute semantics; no edits made:

* `fn_80007de0` (geometry.rs:3393), `fn_8000c5c0` (3585), `fn_8000ca50` (3775),
  `fn_8000e060` (4010): 200-quad / strip emitters; GX component lists and
  phase/record mapping not exhaustively cross-checked.
* `fn_802821e0` (gx_band.rs:23252), `fn_8029bab0` (23988),
  `fn_80292c90` (31461), `fn_802ae430` (35385): multi-thousand-byte bodies
  whose guards/offsets were sampled but not proven end to end.
