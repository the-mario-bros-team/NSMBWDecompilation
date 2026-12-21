# Lane Y - `src/render/` (gx_band.rs, geometry.rs)

Scope: `# Confidence: medium`/`low` bodies not settled by lane Q. Twenty bodies
were decoded from `work/dol/main.elf` (`0x80000000..0x802FFFFF`) with
`node tools/disasm-ppc.js work/dol/main.elf <addr>` (`LEN` large, `STOP=0`).
Every store order, register role and branch polarity below comes from the
listing. `src/render/geometry.rs` needed no edits.

`cargo check --lib`: 0 errors, 24 warnings (baseline unchanged).

## FIXED

### `fn_802960f0` - gx_band.rs:20434, `0x802960F0`

Verdict: **FIXED** (fused `ps_madd` modelled as unfused double arithmetic).

* `0x802960F8 ps_mul f6,f3,f3` rounds `x*x`,`y*y`; `0x80296108
  ps_madd f5,f4,f4,f6` is a **fused** `z*z + x*x`; `0x8029610C ps_sum0`
  adds `y*y`.
* Rust used `(z as f64 * z as f64 + xx) as f32`, i.e. a double product and
  double add rounded once to `f32`, which is not the fused operation. Replaced
  the inner term with `platform::fmadds(z, z, xx)`.
* The Newton chain (`0x80296118 frsqrte`, `0x8029611C/20/24/28`), constants
  `0x8042ED18 = 0.5`, `0x8042ED1C = 3.0`, the zero guard and both store
  ladders were verified unchanged.

### `fn_802966f0` - gx_band.rs:20644, `0x802966F0`

Verdict: **FIXED** (same fused `ps_madd` issue).

* `0x80296708 ps_mul f0,f0,f0`, `0x8029670C ps_madd f1,f2,f2,f0`
  (`z*z + x*x`, fused), `0x80296714 ps_sum0` (`+ y*y`).
* Replaced the unfused double expression with `platform::fmadds`.
* Column offsets `0x0/0x10/0x20`, zero test `0x80296710 fsubs` +
  `0x80296718 fcmpu` + `0x8029671C beqlr`, constants `0x80429A80 = 3.0`,
  `0x80429A84 = 0.5`, `ps_muls1`/`fnmsubs`/`fmuls` at
  `0x80296734/38/3C/40` all match.

### `fn_80295a90` - gx_band.rs:15109, `0x80295A90`

Verdict: **FIXED** (single-precision division; NaN arm of the planar test).

* `0x80295B14 lfs f1,0x20(r30)` + `0x80295B1C fneg` + `0x80295B20
  fdivs f1,f1,f29` is a correctly-rounded **single** division. Rust did the
  division in `f64` and rounded afterwards; changed to `-read_f32(m+0x20) /
  len0` (`f32` division).
* `0x80295B58 fcmpo` against `0x8042ED08` (FLT_MIN), then `0x80295B60
  cror 2,1,2` + `0x80295B64 bne` takes the `atan2(m[0][1],m[1][1])` arm for
  values that are **not >= FLT_MIN**, including unordered. Rust's `planar <
  FLT_MIN` is false for NaN; changed to `!(planar >= FLT_MIN)`.
* Helper targets: `0x802E860C`/`0x802E8610` are one-word thunks to
  `0x802E496C`/`0x802E4C04` (`4bffc360`, `4bffc5f4`), which Rust calls
  directly. Column lengths, clamps `0x80295B24..0x80295B3C`, output slots and
  the two `frsp`s were verified.

### `fn_80295c20` - gx_band.rs:29688, `0x80295C20`

Verdict: **FIXED** (fused `ps_madd` in the length and dot helpers).

* `squared`: `0x80295C68 ps_mul` rounds the `x`/`y` squares;
  `0x80295C6C ps_madd f1,f0,f0,f2` is fused `z*z + x*x`; `ps_sum0` adds
  `y*y`. Same pattern repeats at `0x80295D28..0x80295D34` and
  `0x80295F78..0x80295F84`. Replaced the unfused double expression with
  `platform::fmadds`.
* `dot`: `0x80295CE8 ps_mul f5,f5,f0` (the `a1*b1`,`a2*b2` pair),
  `0x80295CEC ps_madd f0,f8,f1,f5` (fused `a0*b0 + a1*b1`),
  `ps_sum0` adds `a2*b2`. Replaced the unfused double expression with
  `platform::fmadds`.
* Guards, `0x80237BA0` calls, projections, the `0x801C1530` cross, and the
  `dot < 0` flip were otherwise verified. Residual: `fres` is still modelled
  by the documented exact `1.0/inv` seed (no `fres` helper is available inside
  `src/render/`).

## CORRECT (decoded, no change)

### `vec2_length` - geometry.rs:594, `0x8000F900`

* `0x8000F908..0x8000F934`: `dy = b.y-a.y`, `dx = b.x-a.x`,
  `dx*dx + dy*dy` with `fmuls`/`fadds`; call `0x802BE470`, whose body is
  `bl 0x802E8868` + `frsp` (single-rounded sqrt). Rust's `as f64` argument
  preserves the exact single value and the `f64` return carries the same bits.

### `fn_8000aa70` - geometry.rs:788, `0x8000AA70`

* `0x8000AAA4 bl 0x80007510`, and `0x80007510` is `b 0x80164FD0`, so the Rust
  call of `FN_80164FD0` is equivalent; `r4 = r7` (key), `r5 = 0`.
* Attach call `0x8000AAD8 0x802C7C70` with `owner+8`, one copied word, flags
  `(0,0,1,1)`; state split `0x8000AADC cmpi r30,0` + `0x8000AAE0 bc 12,0`
  selects `(0,state_value)/(6,1)` for negative and
  `(state,0)/(7,1)` otherwise.

### `fn_8000f950` - geometry.rs:2871, `0x8000F950`

* `0x8000FA48 fcmpo f24,f26` (`total` vs `0.1`) + `0x8000FA50 bc 4,0`:
  BO=4 branches when LT is false, so `total >= 0.1` goes to `0x8000FA8C`
  (the interpolating arm) - exactly Rust's `if total >= flat_threshold`.
* `0x8000FA20/28` length loop, `0x8000FA54 fmuls f28,f28,f27` (flat path),
  `0x8000FAB8..0x8000FAF4` fraction formula, `0x8000FAF8..0x8000FB14`
  pivot/base update and `0x8000FB18..0x8000FB34` closing record all match.

### `fn_80296530` - gx_band.rs:20495, `0x80296530`

* Zero scales are replaced by `0x8042ED24 = 1e-5`:
  `0x80296548 ps_cmpu0` + `bc 4,2` (BNE) skips `0x80296550
  ps_merge01 f0,f8,f0` only when the component is non-zero; lane 1 uses
  `0x80296554 ps_cmpu1`/`0x80296564 ps_merge00`. `f8` is the `lfs f8,
  1e-5` at `0x80296534`.
* Six pair loads precede the six `ps_mul`s; `w` is multiplied by the `1.0`
  lane from `0x8029653C psq_l f1,8(r5),1,0`. Store offsets
  `0,0x10,8,0x20,0x18,0x28` match.

### `fn_802965b0` - gx_band.rs:20550, `0x802965B0`

* `0x802965D0..0x80296600` replace each zero row scale with
  `0x8042ED2C = 1e-5` (BNE skip + `fmr`), then `ps_muls0` per row at
  `0x80296604..0x80296620`; store offsets `0,8,0x10,0x18,0x20,0x28` match.

### `fn_802a6f80` - gx_band.rs:17603, `0x802A6F80`

* `psq_l` of `(x,y)` and `z` (W=1) from `r4`/`r5`, two `ps_add`s, two pair
  stores to `r3`; three adds, no fused terms.

### `fn_802a8930` - gx_band.rs:17638, `0x802A8930`

* Same body with `ps_sub` at `0x802A8938`/`0x802A8948`; operands `a-b`.

### `fn_802a8960` - gx_band.rs:17676, `0x802A8960`

* The listing reads `r3` and `r4` only (`0x802A8960/64 psq_l`, `ps_add`,
  store to `r3`), i.e. in-place `dst += arg2`. Rust's `(dst, a, b)` body
  computes `a + b`; both call sites pass `a = dst` (`0x802A8688`,
  `0x802A8694` with `r3 = dst`, `r4 = direction`), so the modelled form is
  exact.

### `fn_802a0e50` - gx_band.rs:12738, `0x802A0E50`

* Mode 0: `d12 = m2*m0` (`0x802A0E98`), `k1 = m3*m4`
  (`0x802A0EA0`), `k2 = m3*((m1+m4)-1)` (`0x802A0E8C/EA4/EBC`), then all
  twelve products/sums (`0x802A0EF0..0x802A0F50`) match Rust store by store.
* Mode 1: `d12`/`d13 = m3*m1` (`0x802A0F5C/64`), truncation sums
  `0x802A0F78..0x802A0FAC`, and every store (`+0x2c,+0xc,+0x28,+0x20,+0x14,
  +8,+4,0,+0x10,+0x18,+0x1c,+0x24`) match.

### `fn_80295860` - gx_band.rs:15046, `0x80295860`

* `0x80295868/70` load `1.0` and `0x8042ED00` (epsilon); guard
  `0x80295890 fsubs` + `0x802958A0 fcmpo` + `0x802958A4 bc 4,0` matches
  `1-|z| >= eps`.
* Normal arm `0x802958B4..0x802958EC`: `first = 1-z*z`, optional
  `divisor = first*0x80237BA0(first)` (guard `cror 2,0,2` at
  `0x802958C4`), `y/divisor`, `x/-divisor`; all twelve stores match,
  including `z*twist` and `-first*z`.

### `fn_802946f0` - gx_band.rs:20246, `0x802946F0`

* Mode 1 `0x80294728..0x802947E4` and the two tint fallbacks are the inline
  `(channel*tint + 128) >> 8` Rust's `rgba_scale(...,8)` performs.
* Mode 2: `0x802947F4` (`fade >= eps`), transformed point
  `0x802948C0..0x802948F4`, length call `0x802948F8`, `distance <= fade`
  test `0x80294900/04`; step `0x802949CC fmuls` + `0x802949EC fdivs` +
  `0x80294A04 fctiwz`; factor `near<<8 + step*(far-near)` masked at
  `0x80294A3C..0x80294A64`; per-byte `>>16` at `0x80294A6C` onward.

### `fn_802a5810` - gx_band.rs:19947, `0x802A5810`

* Mode 7 columns: `0x802A585C/8884/58AC` load the pair columns,
  `0x802A58D4..0x802A5984` sums `(m68+m6c)+m70` left-to-right via two
  `ps_add`s (Rust's left-assoc expression).
* Non-7 arms call `0x80238420(out, matrix+8, 0x804237B0/0x804237C8)` then
  `(out, matrix+0x68, out)` (`0x802A59AC..0x802A5A38`); the `0x18` arm
  builds `[1.0;3]` from `0x8042EFEC` (`0x802A5A10..0x802A5A28`).
* Normaliser `0x802A5A3C..0x802A5A80`: `ps_mul` + fused `ps_madd` +
  `ps_sum0` (Rust's `square_length`), epsilon guard, `0x80237BA0`, three
  `ps_muls0` stores; fallback `matrix+0x98..0xA0`.

### `fn_802aa830` - gx_band.rs:20039, `0x802AA830`

* Byte-for-byte twin of `fn_802A5810` from `0x802AA830` to the normaliser
  (`0x802AAC4C..`); only the `.data` windows differ
  (`0x8042F02C` ones, `0x8042F020` epsilon). Store order and branch polarity
  match; no edit.

### `fn_802925d0` - gx_band.rs:14543, `0x802925D0`

* `0x802925EC lbz` mode, zero returns `255` (`0x802925F8`); period clamp
  `0x80292638..0x80292644`; span/period `divw` `0x8029265C` and remainder
  `0x80292664`.
* Mode arms `0x80292694/26C0/26EC/2710/2730` match the five integer formulas
  (including the `3*w - divw(4*w*phase)` and `128-w + divw(...)` splits).
* Mode 5: `0x8029275C..0x80292798` builds `40.74366*(6.283185*phase/period)`
  in single precision (2^52 idiom, `fdivs`), then `128 + weight*sin`;
  final `extsh`/clamp at `0x802927CC..0x802927E8`.

### `fn_80007de0` - geometry.rs:3393, `0x80007DE0`

* Radius: `0x800080DC` (`index & 7` then signed 2^52 idiom),
  `0x80008100` `this+0x68`, `0x80008108` record `+8`, `0x80008110
  fmuls 0.1`, `0x80008118 fadds`, `0x8000811C fmuls`.
* Mode/record guards `0x80008120/24/64/9C`; radius `150` at
  `0x80008134`, `*4` at `0x800081A4`, `index%3` selection at
  `0x800081B8..0x80008210`.
* Phase `0x8000823C..0x8000831C`: `lha +0x1270`, four wrapped offsets,
  `ang*0.00390625`, `0x80237BD0`/`0x80237C40` (sin/cos). The 200-quad FIFO
  stores (`0x80008320..0x800083C0`) are x,y then uv bytes in the order
  `(0,0),(1,0),(1,1),(0,1)`; loop back-edge `0x800083C4` is `index < 200`.

### `fn_8000c5c0` - geometry.rs:3585, `0x8000C5C0`

* Count `0x8000C8F0`; guard `0x8000C8F4`/`F8` calls `0x801C9D60(0)` for
  `count <= 0`.
* `index % 16` idiom `0x8000C91C..0x8000C938` and `edge = rem<<6 &
  ~0x3F` at `0x8000C93C`; `far = edge+0x3F` at `0x8000C948`.
* Four vertices `0x8000C944..0x8000CA04`: near pair `(edge,0,edge,angle)`
  and `(far,0,far,angle)`, far pair with `y-32` and `v=1023` plus
  `angle+1023`; store order x,y,z then four halfwords matches
  `write_xyz_uv16_vertex`. Loop `0x8000CA1C/24` and final `0x801C9D60(0)`
  match.

## Notes / limitations

* No body was left UNSURE; all twenty were decoded end to end.
* `fn_80295c20`'s `fres` seed remains the documented exact-reciprocal model;
  the fused `ps_madd`/`ps_mul` parts are now literal.
* `fn_802a8960` keeps the three-parameter Rust shape; the listing's two-register
  in-place form is reproduced by every call site (`a = dst`), verified at
  `0x802A8688`/`0x802A8694`.
