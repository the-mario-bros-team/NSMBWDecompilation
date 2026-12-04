# Lane Z audit report - resource/registry.rs, resource/bres.rs, resource/course.rs

Scope: remaining `# Confidence: medium`/`low` bodies in the three resource
files, concentrating on tree walks, BRRES/BRLYT parsers, fused/double-rounded
float math, index wrapping and pointer tables. Decoder:
`tools/disasm-ppc.js work/dol/main.elf <addr>` with `STOP=0`; every address
below is main.dol. `cargo check --lib`: 0 errors, 24 warnings (baseline).

Bodies decoded: 30 (8 FIXED, 22 CORRECT, 0 UNSURE).

## FIXED

### `0x8016E230` - `fn_8016e230` (registry.rs:15233) - FIXED
The three 4-term sums were associated as `((c + z) + x) + y`; the listing
folds `(x + y)`, then `z + (x + y)`, then `c + (z + (x + y))`.
- depth: `0x8016E25C fadds f6,f6,f5`, `0x8016E268 fadds f6,f7,f6`,
  `0x8016E26C fadds f1,f1,f6`.
- lateral: `0x8016E2C0`, `0x8016E2CC`, `0x8016E2D0`.
- vertical: `0x8016E334`, `0x8016E340`, `0x8016E344`.
The comparisons (`0x8016E27C/294`, `0x8016E2E4/308`, `0x8016E358/378`) and
the final `mfcr/rlwinm/cntlzw` test (`0x8016E37C..388`, extracts CR0 GT)
already matched.

### `0x80165AE0` - `fn_80165ae0` (registry.rs:17870) - FIXED
Listing loads the two forwarded floats from `r2 - 0x5418` (`0x80165B24`,
`0x8042DC68`) and `r2 - 0x5414` (`0x80165B2C`, `0x8042DC6C`); the Rust used
the `-0x5428`/`-0x5424` slots. Added `W97_F32_ONE_5418` /
`W97_F32_MINUS_ONE_5414`. Values are currently identical duplicates
(1.0 / -1.0), so behaviour is unchanged, but the load slot now matches.

### `0x801666E0` - `fn_801666e0` (registry.rs:17911) - FIXED
Same defect: `0x80166724` / `0x8016672C` load `r2 - 0x5408` / `-0x5404`.
Added `W97_F32_ONE_5408` / `W97_F32_MINUS_ONE_5404`; `+0x30` count and
`+0x38` leading-zero word were already right.

### `0x801672D0` - `fn_801672d0` (registry.rs:17950) - FIXED
`0x80167314` / `0x8016731C` load `r2 - 0x53F8` / `-0x53F4`; Rust used the
wrong pair. Added `W97_F32_ONE_53F8` / `W97_F32_MINUS_ONE_53F4`.

### `0x80167E50` - `fn_80167e50` (registry.rs:17989) - FIXED
`0x80167E94` / `0x80167E9C` load `r2 - 0x53E8` / `-0x53E4`; Rust used the
wrong pair. Added `W97_F32_ONE_53E8` / `W97_F32_MINUS_ONE_53E4`.
(The `lfd` bias slots also differ per twin - `-0x5420/-0x5410/-0x5400/-0x53F0/
-0x53E0` - but all hold the same `2^52 + 2^31` word and the Rust conversion is
an exact `read_u16 as f64`, so no bias load is modelled.)

### `0x80160800` - `fn_80160800` (registry.rs:15449) - FIXED
The pending `+0x18` object is the *second* argument of the holder virtual
slot `+0x18`: `0x80160864 lwz r4,0x18(r31)`, then `0x80160870 lwz r3,0x30(r31)`,
`0x80160878 lwz r12,0x18(r12)`, `bctrl` with `r4` untouched. Rust called
`call1(discard, holder)`, dropping `r4`; changed to
`call2(discard, holder, sticky)`.

### `0x80237D10` - `fn_80237d10` (bres.rs:13822) - FIXED
The fold's numerator was wrong whenever the second coordinate was the larger
one: Rust set `small = p2` up front and then only changed the denominator
(`p1 = p2`), making the ratio 1. The listing keeps the *old* `p1` as numerator:
- `x>=0,y>=0`, `x>=y`: `0x80237D58 fmr f3,f2` (denominator `x`); `f1` stays
  `y`, so ratio `y/x`. Rust now `small = p1` before `p1 = p2`.
- `x>=0,y<0`, `x>=-y`: numerator is `-y` (`0x80237D78 fneg f1,f1`, kept to
  `0x80237D88`), denominator `x` (`0x80237D88`); Rust now `small = p1`.
- the corresponding `x<y`/`x<-y` branches correctly use `small = p2`.
All quadrant constants/`r0` add/subtract choices re-checked against
`0x80237D68/798/7C8/7D8/7E0/7E10`; the only other change was moving the
assignments into the branches. `psq` index (`0x80237E4C rlwinm ..,3,0,28`),
interpolation and `corner +/- interp` (`0x80237E68..6C`, `0x80237EB8..BC`) match.

### `0x80237ED0` - `fn_80237ed0` (bres.rs:13920) - FIXED
Same numerator defect in the packed-angle twin (`0x80237F18/7F48/7F78`):
`small` must be the old `p1` in the `x>=y` and `x>=-y` arms. Quadrant/turn
values (`TURN = -0x4BC0`, `E = -0x4BC4`, `B = -0x4BCC`, `C = -0x4BD4` at
`0x80237F28/F4C/F5C/F8C/F9C/FC4/FD4`) and the final
`TURN * folded` + `psq_st` + `lhz` (`0x80238084..94`) already matched.

## CORRECT (decoded, no change)

### registry.rs
- `0x80168C10` `fn_80168c10` (14737): branch `0x80168C3C bc 4,2` takes the
  coefficient path when `acc < 1`; `fres`/Newton pair `0x80168C68..C90`,
  stores `+0x10/+0x14/+0x18` and the two constants `-0x53D8/-0x53D4` match.
- `0x80162A70` `fn_80162a70` (19080): `rlwinm ..,2,14,29` (`id & 0xffff)*4`,
  pointer load `0x80162AC8`, `lwz r12,0(r3)`/`bctrl`, stash pair and
  `0x80162930` hand-off all match.
- `0x80169B20` `fn_80169b20` (19552): count `0x8023B360`, `mulli 0x4C`,
  `(out+3)&~3` and `((bytes+aligned)+3)&~3` (`0x80169BA4..BB8`), 1.0 stores
  and `0x801C04D0` loop (`0x80169BC4..BE8`) match.
- `0x8016DEC0` `fn_8016dec0` (20325): corner blocks at `r1+0x48`/`r1+0x78`,
  all ten plane triples (`0x8016DFA0..E080`, `0x8016E034..E080`), the
  `+0x70/+0x74` fneg stores, `fdivs` taper and the extra origin transform
  (`0x8016E14C..158`) match.
- `0x8016F460` `fn_8016f460` (8880): byte at `r13-0x520C`, else `-1`;
  table `0x80377D08 + index*24`, byte `+0x14`, i.e. base `0x80377D1C`.
- `0x8016A1A0` `fn_8016a1a0` (9274): `0x8016A0F0(this,2,0)`, virtual `+0xC`
  with `(object,1,0,0)`, and the conditional `(this,2,1)` all match.
- `0x80162510` `fn_80162510` (11243): guards `+0xB`/`+0xA`, virtual `+0x38`
  with `r3 = this`, child walk `+0x10` then `+0xC` match.
- `0x801605B0` `fn_801605b0` (21702): 0x20 alignment, `802B9700`,
  `needed >= available` unsigned test `0x80160648`, sign test `bc 4,1` on the
  `+0x20` result, both relink paths, format call and `0x8016` lock/parser
  calls match. `W286_SDA_MAP_NAME` is an address (bytes `"/maps"`), as used.
- `0x801654B0` `fn_801654b0` (17825): this twin genuinely uses
  `r2 - 0x5428` / `-0x5424` (`0x801654F4/4FC`) and `+0x20/+0x24`.

### bres.rs
- `0x80237BA0` `fn_80237ba0` (13632): `frsqrte`, `fmuls` square, fused
  `fnmsubs`, final `fmuls`; constants `-0x4BE8/0x4BEC` match.
- `0x80237BD0` `fn_80237bd0` (13672): reducer, `psq_st/lhz/sth/psq_l` index
  scratch, `rlwinm ..,4,20,27`, table `0x802F74A0/+8`, sign test
  (`0x80237C1C fcmpo` against `-0x4BDC`) match.
- `0x80237C40` `fn_80237c40` (13718): same reducer, table `+4/+0xC`, no sign.
- `0x80237B00` `fn_80237b00` (14029): exponent/mantissa split (`0x80237B18/
  B1C/B28`), `psq_l_i16` lane, table `0x8034D640`, weight `-0x4BFC` match.
- `0x802385D0` `fn_802385d0` (14149): edge order `(c-a, b-a)`, cross then
  normalize, `ps_mul`/`ps_madd`/`ps_sum0` plane distance match.
- `0x80239780` `fn_80239780` (14217): six bound tests and the per-axis
  sign-selected corners (x/y/z all the same rule), six-plane loop and the
  `result = 2` second test match.
- `0x8023F000` `fn_8023f000` (14302): key search, `fres`+`ps_nmsub` refined
  reciprocal, and the exact Hermite term order
  (`value + u*(u*((2u-3)*(value-next))) + (t-kt)*v*(v*tangent+u*next_tangent)`)
  match; `SPLINE_ONE/TWO/THREE` slots are `-0x4B28/-0x4B24/-0x4B20`.
- `0x8023F4E0` `fn_8023f4e0` (14388): 8-byte key search and header/last-key
  fallbacks match.

### course.rs
- `0x8008E770` `section4b_entry_at_point` (867): count `+0x9C`, base `+0x2C`,
  stride `0x18`, helper `0x8008E950`, result `+0xC`, miss `0xFF`.
- `0x8008E800` `section4b_entry_overlapping` (916): same walk with
  `0x8008EA20`, miss `0`.
- `0x8008E350` `section2_entry_by_id` (562): count `+0x88`, base `+0x18`,
  `lhz` key, stride `0x18`, `bdnz`.
- `0x8008E390` `section2b_entry_by_id` (599): count `+0x8C`, base `+0x1C`.
- `0x8008E3D0` `section3_entry_by_id` (641): count `+0x90`, base `+0x20`,
  `lbz +8`, stride `0x14`, signed `<= 0` guard.

## Notes

- The four `W97_F32_*` slot fixes are behaviour-neutral today because the SDA
  duplicates hold identical words; they restore the exact load the original
  performs (same class as lane O's `fn_80238930` beam-scale slot).
- `fn_8023f000` models `fres` as `1.0f32/span`; the repo's emulator
  `guest_cpu::fp::reciprocal_estimate` is also an exact reciprocal rounded to
  single, so this is consistent.
- `psq_store`/`psq_load` retain their documented f32-vs-f64 and 8-bit-scratch
  modelling caveats; the shipped callers audited here all use the 16-bit GQR3
  format, where the model is exact.
- Working tree was concurrently reset once during this lane (bres.rs reverted);
  the bres edits above were re-applied and verified in the final tree.
