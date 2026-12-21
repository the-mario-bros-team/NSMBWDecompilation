# Lane AM - `src/resource/archive.rs` (remaining medium/low bodies)

Scope: `# Confidence: medium`/`low` bodies left after lanes G, V and AB, plus
`fn_802b6860` (lane AB's note that it is the sibling of the three fixed heap
frees). Chosen for heap/cache wrapping, sub-heap factories, U8/RLYT wrappers,
GX tables, wrapper arity and signed/float conversions. Every verdict is from
`work/dol/main.elf`; only `src/resource/archive.rs` was edited.

`cargo check --lib` -> Finished, 0 errors, 24 warnings (baseline).

## FIXED

### `0x802B6860` - `fn_802b6860` (medium; lane AB's note)
Lane AB was right: `0x802B6874` `lwz r4,4(r3)` loads the guarded block before
`0x802B6884` `lwz r3,root` and `0x802B6888` `bl 0x801D5550`. The call therefore
receives `(root_heap, block)`; Rust passed only the heap through `call1`.
Changed to `call2(root, block)`. (`0x802B6880` repeats the zero test but is dead
after the `0x802B687C` branch.)

### `0x802B9360` - `fn_802b9360` (medium)
`0x802B93B0` `bl 0x801D4380` is reached with the incoming `r5` untouched; there
is no earlier write to `r5` (the only save thunk is `0x802B9370` -> `0x802DCD74`,
which touches r27-r31 only). `0x801D4380` forwards `r5` as `r7` to `0x801D39C0`
(`0x801D43C0`), so `extra` is a live argument. Rust dropped it with `call2`.
Changed to `call3(..., extra)` and removed `let _ = extra`.

### `0x802B9840` - `fn_802b9840` (medium)
Same shape: `0x802B9890` `bl 0x801D4B80` keeps the incoming `r5`, and
`0x801D4B80` forwards it (`0x801D4BC0` `mr r7,r5`) to `0x801D39C0`. Rust used
`call2`. Changed to `call3(..., extra)`.

### `0x802B9B80` - `fn_802b9b80` (medium)
`0x802B9BD8` `bl 0x801D5180` forwards both `r5` and `r6`, not just `r3`/`r4`:
`0x801D51B8..0x801D51C4` uses `r6` as the alignment mask and `r5` as the
allocation offset. `r6` is also the value passed to the constructor
(`0x802B9C0C` `mr r5,r29`). Rust declared them `unused`/`extra` and used
`call2`. Changed to `call4(..., offset, extra)` and renamed the parameter.

### `0x802BC670` - `fn_802bc670` (medium), with `0x802BC560` caller
`0x802BC6A4` `bl 0x802B8CC0` leaves `r5` as the incoming argument; the function
has always taken the heap in `r5` (Ghidra's export dropped it). Rust hard-coded
`0` and had no parameter. Added `heap: usize` and passed it as the third
allocation word. `0x802BC560` is the only caller and already receives the heap:
`0x802BC5A0` `mr r4,r30` / `0x802BC5A4` `mr r5,r31` / `0x802BC5A8` `bl`.
Updated its call. No adapter for either address in
`crates/native-hooks/src/generated.rs`.

### `0x802BAC30` - `fn_802bac30` (medium)
`0x802BAC50` loads the slot from `parent+4` (`lwz r12,0x4(r3)` then
`lwz r12,0x1c(r12)`) but does not change `r3`; the call at `0x802BAC5C` still
passes the object returned by the first call. Rust called the slot with the
`*(parent+4)` child instead. Changed the receiver to `parent`.

### `0x802BB030` - `fn_802bb030` (medium)
The four rectangle stores are `stfs`, not fixed-point stores:
`0x802BB07C`, `0x802BB080`, `0x802BB084`, `0x802BB088` write `f1`, `f2`,
`f1+f3` (`0x802BB03C` `fadds f3,f1,f3`) and `f2+f4` (`0x802BB044`) directly.
Rust did `x as i32` etc. Changed to the float bit patterns. Ghidra's
`(int)(float)` note was wrong.

### `0x802BD4A0` - `fn_802bd4a0` (medium)
`0x802BD4C4` `bl 0x802BA2D0` is called with `r3 = this` (set at `0x802BD4B8`)
and only after `0x802BD4C0` stores the vtable. Rust used `call0`, so the base
constructor ran on a stale `r3`. Changed to `call1(FN_802BA2D0, this)`.
`0x802BA2D0` overwrites `r4` immediately, so the stale `r4` is harmless.

### `0x802B1C90` - `fn_802b1c90` (medium)
`0x802B1CA4` `bl 0x802AB550` keeps both incoming `r3` and `r4`; the base
constructor reads `r4` (descriptor) at `0x802AB5C8` (`lbz r0,0x9(r4)`) and
`0x802AB5D8`/`0x802AB5EC`. Rust passed neither. Added the `r4` parameter and
switched to `call2(this, arg)`. The in-tree caller
`render/gx_band.rs` calls the raw address with `call3` and is unaffected; no
adapter in `crates/native-hooks/src/generated.rs`.

### `0x802BBFD0` - `fn_802bbfd0` (medium)
The selection ladder was rotated between the four groups and its zero tests
were inverted. From the branches (`beq` = condition true):
- `0x802BC064..0x802BC070`: `count_is_one || first_is_one` -> fall through,
  otherwise `0x802BC0AC`.
- A wide: `0x802BC07C` zero -> `0x802BC08C` slot index 6, else `0x802BC084` 1.
- A narrow: `0x802BC098` zero -> `0x802BC0A4` index 9, else `0x802BC09C` 4
  (there is no `second_is_one` test on this path).
- C wide: `0x802BC0B8` zero -> `0x802BC0C4` index 5, else `0x802BC0BC` 0.
- C narrow + `second_is_one`: `0x802BC0D8` zero -> `0x802BC0E4` 8, else
  `0x802BC0DC` 3.
- C narrow + otherwise: `0x802BC0F0` zero -> `0x802BC0FC` 7, else
  `0x802BC0F4` 2.
Rewrote the index expression to this mapping.

## CORRECT (decoded, no change)

- `0x802B9210`/`0x802B9230`/`0x802B9240`/`0x802B9250`/`0x802B9260`/`0x802B9270`
  (medium): the six trampolines forward `(size, align, heap)` in the documented
  order (`0x802B9214..0x802B9218`, `0x802B9230..0x802B9234`,
  `0x802B9240..0x802B924C`, and siblings).
- `0x802B92A0`, `0x802B9780`, `0x802B9AB0`, `0x802B9E70` (medium): the base
  constructor call keeps `r3 = this` and `r4 = user` (`0x802B92B4`,
  `0x802B9794`, `0x802B9ACC`, `0x802B9E84`); `fn_802b8b80` stores `r4` at
  `+0x10` (`0x802B8BBC`) and ignores its own `r4` into `0x802BA2D0`.
- `0x802B9F30` (medium): `0x802B9F80` explicitly `li r5,0` before
  `0x801D4B80`, so the `call3(..., 0)` is exact.
- `0x802BE100` (medium): `0x802BE124` calls `0x802B9280` with `r3` unchanged
  (`this`); the guarded block is the receiver, no dropped argument.
- `0x802BF3D0` (medium): `0x802BF3F8` calls `0x802BF540` with `r3 = this`.
- `0x802BF930` (medium): `0x802BF974`/`0x802BF980` keep `r3 = this` and load
  the three `r2` defaults (`0x802BF93C..0x802BF954`); `0x802BFE10` has no frame
  and only stores `f1` at `+0x60` (`0x802BFE10`).
- `0x802BFDA0` (medium): the `fmuls` order is `SCALE_3EB0 * value` then
  `* SCALE_3E9C` (`0x802BFDB0`, `0x802BFDC0`), matching the two-step Rust
  expression; the three `in_frame` calls are `0x802BFDD4`, `0x802BFDE0`,
  `0x802BFDEC`.
- `0x802BC9C0` (medium): `0x802BC9CC` tail-branches to `0x802BDDF0` with
  `r3 = child`; that callee reads only `r3` (`0x802BDE04`).
- `0x802B35E0` (medium): `0x802B35F8` `addi r3,r3,0x44`, `0x802B35E8`
  `li r5,0x14`, `0x802B35FC` call, then `0x802B3604` `stb 0x58`.
- `0x802B49E0` (medium): `0x802B49E8` `mr r5,r4`, `0x802B49F0..0x802B49FC`
  build the one-word link at `r1+8`; Rust's `GuestLocal` shape matches.
- `0x802BAED0` (medium): `0x802BAF1C..0x802BAF30` pass `lbz 0x19`, `record+0x1A`,
  `(clz >> 5) & 0xFF` and `record+0x32`; the second slot call keeps `manager` in
  `r3` (`0x802BAF38..0x802BAF4C`). Rust's `leading_zeros() >> 5` matches the
  `rlwinm ...,27,24,31` extraction.
- `0x802BC120`/`0x802BC1A0` (medium): `0x802BC160` `li r5,0x20` then
  `0x802BC164` `bl 0x802B9270`; `0x802BC1DC..0x802BC1E4` read `lhz +4/+8` and
  call `0x802BC120` with `r6 = heap`.
- `0x802BC7A0`/`0x802BC800` (medium): stores and call order match
  (`0x802BC7C4..0x802BC7DC`, `0x802BC820..0x802BC898`); the `stfs` words at
  `0x802BC820..0x802BC830` are value-preserving in the Rust `u32` loop.
- `0x802BD310` (medium): `0x802BD338` calls `0x802BD4A0` with `r3 = block` from
  `0x802B9210`; both SDA stores are at `0x802BD33C`/`0x802BD340`.
- `0x802BD370` (medium): the guard (`0x802BD378..0x802BD3AC`) calls vtable slot
  `+0x18` with `r3 = this+0x14`; the positive/negative index addressing wraps
  identically in 32-bit.
- `0x802BBDD0` (medium): `0x802BBDF4` `call0 0x801BC7A0`, then `0x802BBDF8..0x802BBE04`
  restore `r3/r4/r5` from r29/r30/r31 before `0x802BBE30`.
- `0x802BC270` (medium): insertion cases `0x802BC2C4..0x802BC304` and counter
  bytes `0x802BC308..0x802BC320` match exactly.
- `0x802BC350` (medium): guards `0x802BC36C..0x802BC390`, mode calls
  `0x802BC3A0..0x802BC3BC`, cursor update `0x802BC3DC..0x802BC418`.
- `0x802BC440` (medium): pending branch `0x802BC460..0x802BC474`; three-call
  release `0x802BC478..0x802BC494`; the `+0x0C` split at `0x802BC498..0x802BC4A0`
  and both relink paths `0x802BC4A4..0x802BC520` match.
- `0x802BF540` (low): the three manager slot calls are `0x802BF590`,
  `0x802BF5AC`, `0x802BF5E8`; the width/height conversions are unsigned
  (`0x4330` bias, no `xoris`) at `0x802BF5B4..0x802BF608`, and the final
  argument order is `f1=f30`, `f4=f31`, `f2=-f30`, `f3=-f31`
  (`0x802BF610..0x802BF624`). The second/third slot calls' `f1` is leftover
  state in the listing; the Rust value is harmless only because those getters
  ignore it.
- `0x802B1E70` (medium): the 45-step shrink loop
  (`0x802B1EFC..0x802B1F90`, cap `cmpi 46`/`bge` at `0x802B1F0C`) and the
  `-16` grow loop (`0x802B1F94..0x802B2038`, `cmpi -17`/`bgt` at
  `0x802B2030`) match the Rust `limit <= abs`, `abs < down` and
  `exponent < -0x10` conditions.
- `0x802C0C70` (medium): `0x802C0D18` `subf r0,r31,r0` computes
  `x - half_w` (subf is `rB-rA`); the source expression and the sign of `dx`
  are correct. Radius and square-root path (`0x802C0D60..0x802C0D84`) match.

## UNSURE / notes

- `0x802BAC30`: the first virtual call has no explicit `r4` in the listing;
  the Rust passes only the receiver. No caller supplies a second argument, so
  this cannot be settled further.
- `0x802BF540`: only the leftover `f1` on the second/third manager getter calls
  is unproven; the callee identities are not exported. Left as written.
- `crates/native-hooks/src/generated.rs` has no adapter for `0x802B1C90`,
  `0x802BC670`, `0x802B9360`, `0x802B9840` or `0x802B9B80`, so no generated
  arity update was needed. `render/gx_band.rs` calls `0x802B1C90` by raw
  address with three arguments; that site is unaffected because the wrapper is
  not used there.

## Verification

`cargo check --lib` -> Finished, 0 errors, 24 warnings (baseline).
