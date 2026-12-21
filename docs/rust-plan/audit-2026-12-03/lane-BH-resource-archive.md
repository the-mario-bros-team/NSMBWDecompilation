# Lane BH - `src/resource/archive.rs` (EGG/NW4R display band)

Scope: the remaining `# Confidence: medium`/`low` bodies in the EGG/NW4R display
band (`0x802B1D60`, `0x802BAF70..0x802BFF70`, plus the two child-list starts and
the controller hook). Lanes G, V, AB, AM and AZ had already settled their picked
bodies; every verdict below is from `work/dol/main.elf`, and none of their bodies
were re-opened except the two they left UNSURE (`0x802BAC30`, `0x802BC9E0`).
Only `src/resource/archive.rs` was edited.

`cargo check --lib` -> Finished, 0 errors, 24 warnings (the baseline).

> **Concurrent edit notice:** while this lane was running, another process
> changed `0x802BBF40` and `0x802BBFD0` in the same file (both were committed
> correct by lane AZ/AM). The working tree now has
> `if mode.wrapping_sub(1) < 2 { FAST } else { SLOW }` at `0x802BBF40`, which
> contradicts the listing at `0x802BBF4C..0x802BBF58` (mode == 1 -> SLOW,
> otherwise FAST). I did **not** touch those bodies (out of lane); flagging for
> the coordinator.

## FIXED

### `0x802BAC30` - `fn_802bac30` (medium; lane AM's UNSURE)
The callback pointer is read directly at `receiver + 0x1C`, not through a
vtable. `0x802BAC3C` loads the manager, `0x802BAC40/44` read the first slot
(`*(manager)` then `+0x10`), `0x802BAC4C` calls it. Then:
- `0x802BAC50` `lwz r12,4(r3)` - `receiver = *(parent + 4)`;
- `0x802BAC54` `lwz r12,0x1C(r12)` - the slot is `*(receiver + 0x1C)`;
- `0x802BAC5C` `bcctr` with `r3` still `parent` (no `lwz` touches `r3`).

Rust evaluated `*(*(receiver) + 0x1C)`, an extra dereference. Changed to
`read_u32(receiver + 0x1C)`. The first slot and both receivers already matched.
No in-tree caller and no adapter in `crates/native-hooks/src/generated.rs`.

### `0x802BC9E0` - `fn_802bc9e0` (medium; lane AZ's UNSURE)
The two basis-selection magnitudes did not match the listing's expression:
- `0x802BCB88..0x802BCBC4` computes `first_mix = f2*t2 + (f0*t0 + f1*t1)`
  (`0x802BCB9C` `fmuls f3,f4,f3` uses `third[2]`, not `third[1]`), then
  `0x802BCBA8` compares with zero and `0x802BCBB4` negates when `<= 0`.
- `0x802BCBC8..0x802BCBE4` computes
  `second_mix = f2*s2 + (f1*s1 + f0*s0)` from the actual `second` components,
  then the same absolute-value ladder.

Rust had `first[2]*third[1]` and `first[2]*second[2] + first[0]*zero +
first[1]*zero`. Both were value-identical only because `third[1]`,
`second[0]` and `second[1]` are zero on entry; corrected the index/terms to the
listing. The guard (`0x802BC9E8..0x802BCA10`), the three normalise calls
(`0x802BCA60`, `0x802BCC58`/`0x802BCCB4` and `0x802BCCB4`/`0x802BCD70`), the
two cross-product branches (`0x802BCC00` vs `0x802BCCBC`) and the nine output
stores (`0x802BCD74..0x802BCDB8`) all matched.

## CORRECT (decoded, no change)

- `0x802BAF70` `fn_802baf70` (medium): `mftb` helper `0x801B5FA0` ignores its
  arguments (`0x801B5FA0` `mftb r3,tbl`); old tick `0x802BAF88`, delta
  `0x802BAF98`, store `0x802BAF9C`; bus clock at `0x800000F8`
  (`0x802BAFA8`); the `>>2` + `0x431BDE83`/`>>15` magic at
  `0x802BAFB4..0x802BAFC8` is exactly `floor(bus / 500000)`; `delta*8`
  `0x802BAFAC`, `divwu` `0x802BAFC8`; the `2^52` conversion and
  `fsubs`/`fdivs` at `0x802BAFD0..0x802BAFDC` match `scale / (u32 as f32)`.
- `0x802B1D60` `fn_802b1d60` (medium): constants are `-0x3FC8` = 0.5 (wrap),
  `-0x3FC4` = 0.7111111 (angle), `-0x3FC0` = 0.0 (flat), `-0x3FBC` = 1.0
  (limit) at `0x8042F0B8..0x8042F0C4`, read at `0x802B1D68`, `0x802B1D78`,
  `0x802B1DC4`, `0x802B1DEC`. The two `fmuls` angles (`0x802B1D80`,
  `0x802B1DAC`), the sine/cosine products `0x802B1DC0..0x802B1E28` and the
  `+0x0C`/`+0x1C` sums `fadds`-first at `0x802B1E10..0x802B1E28` match the Rust
  `f32` order, including `dst+0x24..+0x2C = flat, flat, limit`.
- `0x802BC6F0` `fn_802bc6f0` (medium): bounds `-0x3F20` = -0.25,
  `-0x3F1C` = +0.25, `-0x3F18` = -0.5, `-0x3F14` = +0.5. The
  `cror 2,0,2` / `cror 2,1,2` ladders at `0x802BC6F8..0x802BC73C` and
  `0x802BC748..0x802BC790` produce exactly `0x40000`/`0x80000` for the first
  float and `0x20000`/`0x10000` for the second (`oris 4`/`8`/`2`/`1`).
- `0x802BC920` `fn_802bc920` (medium): `0x802B9210(0x20)` at `0x802BC93C`,
  the zero test `0x802BC944..0x802BC94C`, `0x802BDD00` returning `r3`
  (`0x802BDD1C`/`0x802BDD40`), the `+0xB48` store `0x802BC950`, and
  `0x802BDD60(child, source, this)` with `r4 = r31`/`r5 = r30` at
  `0x802BC954..0x802BC95C` match.
- `0x802BC980` `fn_802bc980` (medium): `lwz r3,0xB48(r3)`, zero test and
  `bclr 12,2` at `0x802BC980..0x802BC988`, then a tail `b 0x802BDF70`
  (`0x802BC98C`) with `r4..r6` untouched. `0x802BDF70` reads `r4` (`0x802BDF88`),
  `r5` (`0x802BDF80`) and `r6` (`0x802BDF8C`), so the `call4` mapping is exact.
- `0x802BC9A0` `fn_802bc9a0` (low): same guard (`0x802BC9A0..0x802BC9A8`) and
  tail `b 0x802BDFC0` (`0x802BC9AC`). `0x802BDFC0` reads `r4` (`0x802BDFD8`)
  and `r5` (`0x802BDFDC`) and `f1` (`0x802BDFD0`); it never reads `r6`, so the
  `guest_fn!(fn(u32,u32,u32,f32))` forwarding is complete.
- `0x802BDE60` `fn_802bde60` (medium): `lhz 0x0C` gate `0x802BDE94..0x802BDE9C`;
  `0x80228FF0(this+4, 0)` `0x802BDEA0..0x802BDEA8`; `lfs -0x3F10` = 0.0
  `0x802BDEAC`; per node `0x802BDC10` (`0x802BDEC0`), next
  `0x80228FF0(this+4,node)` (`0x802BDED0`), `fcmpo f30,f31` + `bc 4,0`
  (`0x802BDED4..0x802BDEDC`) accumulate when `value >= total`;
  `fadds f29,f29,f30` (`0x802BDEFC`), removal pair `0x802BDEE8..0x802BDEF4`;
  final `total >= 1.0` test `0x802BDF0C..0x802BDF18` selects
  `0x802BC900` when `>=` and `0x802BC910` when `<`, matching the Rust polarity.
- `0x802BE420` `fn_802be420` (medium): `0x802BE434` calls `0x802BE450` with
  `r3 = this`, `0x802BE438` restores `r3 = this`; the callee's four `stfs` at
  `0x802BE454..0x802BE464` match the quad fill.
- `0x802BE8D0` / `0x802BE930` / `0x802BE990` (medium): virtual `+0x08` call at
  `0x802BE8E8..0x802BE8F4`, `0x802BE948..0x802BE954`, `0x802BE9A8..0x802BE9B4`;
  the three `lfs`/`stfs` pairs read `+0x20/+0x24/+0x28`,
  `+0x00/+0x04/+0x08`, `+0x10/+0x14/+0x18` at `0x802BE8F8..0x802BE90C`,
  `0x802BE958..0x802BE96C`, `0x802BE9B8..0x802BE9CC`. The Rust `u32` copies
  preserve the float bits.
- `0x802BF060` `fn_802bf060` (medium): `lbz r13-0x47D8` (`SDA_BASE - 0x47D8`)
  `0x802BF060`, value `lfs r13-0x5B48` `0x802BF06C`, fallback `lfs -0x3ED0`
  = 1.0 `0x802BF074`. The `lfs` value is a double-format single, so
  `f64::from(f32)` is exact.
- `0x802BF650` `fn_802bf650` (medium): `0x802BF664` calls `0x802BF060`;
  `fmr f4,f1` `0x802BF668`; the six arguments are `+0x50,+0x54,
  (+0x58)*scale, (+0x5C)*scale, +0x48, +0x4C` at `0x802BF66C..0x802BF68C`
  with the two `fmuls` at `0x802BF67C/0x802BF680`; `r3 = r1+8` at
  `0x802BF674`; `0x801C1350` then `0x801C9840(record,1)` at
  `0x802BF690/0x802BF69C`. `0x801C1350` writes at most `+0x3C`, so the 0x44-byte
  record is large enough.
- `0x802BFF30` `fn_802bff30` (medium): `0x802BFF44` calls `0x802BE420`;
  `lfs -0x3E98` = 0.0 at `0x802BFF48`, three `stfs` at
  `0x802BFF50..0x802BFF58`, `r3 = this` at `0x802BFF4C`. The Rust `u32` zero
  stores preserve the float bits and the constant address matches.

## UNSURE / not changed

- `0x802BF540` `fn_802bf540` (low): everything literal was verified -
  `+0x48 = [0x3ECC]` / `+0x4C = [0x3ED0]` (`0x802BF548..0x802BF57C`), the
  manager vtable `+0x08` call (`0x802BF580..0x802BF590`), the gate
  (`0x802BF594`), the `0x4330` conversions at `0x802BF5B4..0x802BF5D8` and
  `0x802BF5F0..0x802BF608`, the two `fmuls` scales
  (`0x802BF5E0`/`0x802BF60C`) and the final `f1=f30, f2=-f30, f3=-f31,
  f4=f31` (`0x802BF610..0x802BF624`). The only unresolved point is that Rust's
  two `call_ptr_from_double` calls pass an `f1` value, while the listing sets
  none at `0x802BF5AC`/`0x802BF5E8` (the slot is called with `r3` alone). The
  slot is the same render-mode getter used by the gate; the listing never gives
  it a purposeful `f1`, so it almost certainly ignores it. Left as written, as
  lane AM did.
- `0x802BE8D0`/`0x802BE930`/`0x802BE990`: the virtual `+0x08` call also leaves
  `r4 = object` in the listing; Rust passes only the receiver. The slot returns
  a pointer in `r3` and is exported as a one-argument getter, so no second
  argument is modelled.

## Not audited (outside this pass)

The two large display-side medium bodies `0x802B0680` (1844 B strip emitter) and
`0x802B20B0` (1636 B `.brlyt` header parser) were not taken in this lane.

## Verification

`cargo check --lib` -> Finished, 0 errors, 24 warnings (baseline).
`crates/native-hooks/src/generated.rs` has no adapter for any address in this
lane, and no signature/arity changed.
