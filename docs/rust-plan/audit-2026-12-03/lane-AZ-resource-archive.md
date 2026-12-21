# Lane AZ - `src/resource/archive.rs` (remaining medium/low bodies)

Scope: `# Confidence: medium`/`low` bodies in `src/resource/archive.rs` that
lanes G, V, AB and AM did not settle. Chosen for the heap/cache init/free path,
the EGG stream/list records, the EGG `Display`/`AsyncDisplay`/`Video` and
`LookAtCamera` bodies, GX/quad emitters and float stores. Every verdict below is
from `work/dol/main.elf`; only `src/resource/archive.rs` was edited.

`cargo check --lib` -> Finished, 0 errors, 24 warnings (the baseline). Other
lanes have unrelated edits in `src/framework/`, `src/ui/`, `src/render/`,
`src/world_map/` and `src/game_data/`; none were touched.

## FIXED

### `0x802BEA00` - `fn_802bea00` (`EGG::LookAtCamera::doUpdateMatrix`, medium)
The three basis rows were built with `a[0]` and `a[2]` swapped, and the final
`+0x24..+0x30` row was stored in the wrong order:
- `a` lives at `r1+0x50..0x58`, with `a[0] = this[0x64]-this[0x70]`
  (`0x802BEA9C/0x802BEAA0`), `a[1]` at `0x54`, `a[2]` at `0x58`.
- `b0` is `0x80*a2 - 0x84*a1` (`0x802BEAD8`/`0x802BEAE0`/`0x802BEAEC`/
  `0x802BEAF8`), `b1 = 0x84*a0 - 0x7C*a2` (`0x802BEAFC`), `b2 = 0x7C*a1 -
  0x80*a0` (`0x802BEB00`).
- `c0 = a1*b2 - a2*b1` (`0x802BEB54`), `c1 = a2*b0 - a0*b2` (`0x802BEB58`),
  `c2 = a0*b1 - a1*b0` (`0x802BEB5C`).
- The row stores are `+0x24 = a0` (`0x802BEC24`), `+0x28 = a1`
  (`0x802BEC2C`), `+0x2C = a2` (`0x802BEC34`), not the reversed Rust order.
- The translation terms add in the listing order
  `b2*tz + (b0*tx + b1*ty)` (`0x802BEBD0`), likewise for `c`
  (`0x802BEBD4`) and `a` (`0x802BEBFC`), with the negations at
  `0x802BEBE4`/`0x802BEBF4`/`0x802BEC08`.
Fixed the six cross-product lines and the four final stores/groupings.

### `0x802BBF40` - `fn_802bbf40` (`EGG::Video::getTickPerVRetrace`, low)
The divisor branch was inverted and used the wrong set: `0x802BBF4C`
`addi r0,r3,-1`, `0x802BBF50` `cmpli r0,1`, `0x802BBF54` `bc 12,1` branches
to `0x802BBF60` only when `mode-1 < 1` (mode == 1). That target loads
`r2-0x3F24` (SLOW); the fall-through `0x802BBF58` loads `r2-0x3F28` (FAST).
Rust used FAST for `mode.wrapping_sub(1) < 2` and SLOW otherwise, so modes 0 and
2 were wrong too. Changed to `mode == 1 ? SLOW : FAST` and corrected the doc.

### `0x802BB580` - `fn_802bb580` (`EGG::AsyncDisplay::__ct`, medium)
The constructor has an unsigned-byte argument: `0x802BB590` saves `this`,
`0x802BB594` `bl 0x802BAC70` runs with the incoming `r3`/`r4` untouched, and
`0x802BAC70` stores `r4` at `+0x08` (`0x802BACA8`). Rust exported only `this`
and used `call1`, so the base constructor saw a stale `r4`. Added `mode: u8`
and `call2(FN_802BAC70, this, mode)`. There are no in-tree callers and no
address adapter in `crates/native-hooks/src/generated.rs`.

### `0x802BE6B0` - `fn_802be6b0` (`EGG::Vector3f::normalise`, medium)
The reciprocal uses `fdivs` at `0x802BE6FC` (single precision), not a `f64`
divide followed by a cast. Changed `scale` to
`scale / length as f32`. The sum order (`0x802BE6DC`/`0x802BE6E0`) already
matched.

### `0x802BE640` - `fn_802be640` (two-component normalise, medium)
Same `fdivs` at `0x802BE680`; changed the scalar to a single-precision divide.

### `0x802BB840` - `fn_802bb840` (`EGG::AsyncDisplay::preVRetrace`, medium)
`0x802BB958..0x802BB968` calls the manager slot `+0x14` with `r3 = manager`;
the immediately following `0x802BB96C bl 0x802BC440` passes the slot's return
value in `r3`, not the manager. (`0x802BC440` is
`EGG::XfbManager::setNextFrameBuffer` and reads that pointer.) Rust discarded
the return and handed `manager` to `fn_802bc440`. Captured the slot result and
passed it.

## CORRECT (decoded, no change)

- `0x80260860` `fn_80260860`: ready byte `0x80260870..0x80260878`, ctor
  `0x80260884`, registration `0x8026089C`, flag `0x802608A4`, return
  `0x802608AC..0x802608B4`.
- `0x802608D0` `fn_802608d0`: null guard `0x802608D8`/`0x802608F0`, `call4`
  args `0x802608F4..0x80260904` (`this+0xB4`, `0x80260800`, `0xC`, `3`),
  `addic.` `0x8026090C`, unlink `0x80260918`, signed free guard
  `0x8026091C..0x80260928`.
- `0x802B8F30` `fn_802b8f30` -> `arc_heap_current`: `0x802B8F44` calls
  `0x801D3CF0` with the untouched address; `0x802B8F50` calls
  `0x802B8E80`, whose body overwrites `r4` before use (`0x802B8E88`), so the
  one-argument call is exact.
- `0x802B99C0`/`0x802B9DE0`/`0x802B9DF0`: `lwz r3,0x10(r3)` + tail branch
  (`0x802B99C0`, `0x802B9DE0`), and `bl 0x801D54A0` + `addi r3,0x3C`
  (`0x802B9DFC`/`0x802B9E04`).
- `0x80269F00` `fn_80269f00`: drain guard `0x80269F14..0x80269F20`, outer
  `0x80269FA4..0x80269FAC`, inner list `0x80269F3C..0x80269F94`, releases
  `0x80269FB0..0x80269FD8`, signed free test `0x80269FDC..0x80269FE8`.
- `0x8026A010` `fn_8026a010`: same drain `0x8026A034..0x8026A0E0`, alignment
  `0x8026A0E4..0x8026A0F4`, allocation `0x8026A108`, `0x14` node
  `0x8026A128`, init/link `0x8026A144..0x8026A178`, result
  `0x8026A180..0x8026A190`.
- `0x8026A2A0` `fn_8026a2a0`: `(size+0x1F)&~0x1F` `0x8026A2B4/0x8026A2BC`,
  allocation `0x8026A2D8`, six header stores `0x8026A2F8..0x8026A310`, link
  `0x8026A314..0x8026A328`, payload return `0x8026A32C`.
- `0x8026A350` `fn_8026a350`: grow `0x8026A36C`, `0x14` node `0x8026A38C`,
  failure free `0x8026A3EC..0x8026A3F8`, init/link `0x8026A3A8..0x8026A3DC`,
  count-1 `0x8026A400`.
- `0x802BAC70` `fn_802bac70`: vtable `0x802BACA0`, stores
  `0x802BACA8..0x802BACC4`, `0x802331A0` at `0x802BACC8` (that callee writes
  `r3` itself, so `call0` is harmless), callback `0x802BACD4`.
- `0x802BBA30` `fn_802bba30`: `x`/`y` unsigned 2^52 conversions
  `0x802BBAC0..0x802BBAF0` and `0x802BBB00..0x802BBB2C`; the second call passes
  `f3=dx`, `f4=dy` because `0x802BBB00` stores `x` at `0x54`; four corners
  `0x802BBD40..0x802BBD94`; tails `0x802BBD9C..0x802BBDAC`.
- `0x802BBDD0` `fn_802bbdd0`: `call0 0x801BC7A0` `0x802BBDF4`, restore
  `r3/r4/r5` `0x802BBDF8..0x802BBE00`, `bl 0x802BBE30` `0x802BBE04`.
- `0x802BBE30` `fn_802bbe30`: default table `0x802BBE64/0x802BBE68`, mode
  resolve `0x802BBE74..0x802BBE7C`, compare/store `0x802BBE80..0x802BBE8C`,
  GX chain `0x802BBEB8..0x802BBF08`; the `f64` modelling preserves the low 32
  bits of `f1` between `0x801C5BC0`/`0x801C5B30`/`0x801C5DF0`.
- `0x802BB9A0` `fn_802bb9a0`: slot `+0x08` `0x802BB9B4..0x802BB9C4`, holder
  load `0x802BB9C8`, halfwords `0x802BB9E4/0x802BB9E8`, eight-argument call
  `0x802BB9F4`.
- `0x802BD8C0` `fn_802bd8c0`: signed loop `0x802BD940..0x802BD948`, in-range
  guard `0x802BD8E8..0x802BD904`, slot `0x802BD908..0x802BD918`, child
  `0x802BD91C..0x802BD934`.
- `0x802BE580` `fn_802be580`: stack loads `0x802BE580..0x802BE58C` and twelve
  stores `0x802BE590..0x802BE5BC`; `f1..f8` -> `+0x00..+0x1C`, stack ->
  `+0x20..+0x2C`, `r3` = destination.
- `0x802BED10` `fn_802bed10`: every call/argument from `0x802BED38` to
  `0x802BEEB4`, including the `0x10`-iteration `0x801C8130` loop.
- `0x802BF080` `fn_802bf080`: frame slot `0x802BF0A0..0x802BF0B0`, helper
  calls `0x802BF0BC`/`0x802BF0E0`/`0x802BF104`, basis slot
  `0x802BF108..0x802BF134`, combine order `0x802BF144..0x802BF1C4`.
- `0x802BFE90` `fn_802bfe90`: `bl 0x802BF060` `0x802BFEAC`, `fmuls` scale
  `0x802BFEBC`, argument loads `0x802BFEB0..0x802BFEC4`, call `0x802BFEC8`.
- `0x802B60B0` `fn_802b60b0`: collector slot `0x802B60E0`, child slot
  `0x802B6100`, tag path `0x802B6104..0x802B6188`, unsigned limit
  `0x802B618C..0x802B61B4`, window loop `0x802B61C0..0x802B6278`.
- `0x802BDD60` `fn_802bdd60`: save prologue `0x802BDD70`, loop comparison
  `0x802BDDC4/0x802BDDCC`, allocation `0x802BDD98`, ctor `0x802BDDB0`,
  append `0x802BDDBC`, owner `0x802BDDD0`. The listing compares the byte
  counter (`rlwinm ...,0,24,31`) with the full `count`; the Rust `count & 0xFF`
  is identical for the documented byte count.
- `0x802BE880` `fn_802be880`: vtable slot `+0x08` `0x802BE894..0x802BE8A0`
  with `r3 = this`, then `0x80253BE0(target, result)` `0x802BE8A4..0x802BE8AC`.
  (The listing leaves `r4 = target` in the slot call, but the export shows no
  argument and no caller supplies one, so it is not changed.)

## UNSURE / not changed

- `0x802BC9E0` `fn_802bc9e0`: the first constant block matches
  (`0x802BCA88..0x802BCB14`), but the two-buffer choice and the final three
  `fn_802be6b0` + basis stores span ~1 KB (`0x802BCB18..0x802BCCxx`). I did not
  settle whether the Rust `second`/`third` aliases the four stack copies; left
  as written rather than guessing.

## Verification

`cargo check --lib` -> Finished, 0 errors, 24 warnings (baseline).
