# Lane G - `src/resource/archive.rs` (main.dol, `work/dol/main.elf`)

Scope: `# Confidence: medium` bodies in `src/resource/archive.rs`, chosen for the
U8/EGG archive path, pointer tables, signed/unsigned widths and integer-to-float
conversions. Every verdict below is from the shipped PowerPC listing, not from
the Ghidra note.

`cargo check --lib` finished with 0 errors and 24 warnings (the baseline). Other
lanes currently have edits in `src/game/{enemies,stage,task,worldmap}.rs`; those
are unrelated and were not touched.

## FIXED

### `0x80269E10` - `fn_80269e10` (medium)
The initial budget/count test is `cmp cr0,r0,r5` (signed) at `0x80269E28`, and
`bc 12,0` at `0x80269E2C` returns 1 when `*this < +0x0C`. Rust used an unsigned
`u32` comparison. Changed to `read_i32(this) < read_i32(this + 0x0C)`.

### `0x8026DBA0` - `fn_8026dba0` (medium)
`0x8026DBD8` is `xoris r4,r4,0x8000` followed by the `0x4330000080000000` bias
at `0x8042E9B0` (loaded at `0x8026DBE0`), i.e. the signed int-to-double idiom.
`amount` was converted with `amount as f32` (unsigned). Changed to
`(amount as i32) as f32`.

### `0x802610C0` - `fn_802610c0` (medium)
Both cursor (`r0`, `+0x28`) and duration (`r6`, `+0x24`) are converted at
`0x802610F8`/`0x80261100` with `xoris ...,0x8000`; the bias is the signed
`0x4330000080000000`. Rust used `cursor as f32` / `duration as f32`. Both now
cast through `i32`.

### `0x80261B20` - `fn_80261b20` (medium)
Same ramp expression as `0x802610C0`; signed conversions at `0x80261B5C` and
`0x80261B64`. Fixed both casts.

### `0x80261BF0` - `fn_80261bf0` (medium)
Same ramp expression; signed conversions at `0x80261C94` and `0x80261C9C`.
Fixed both casts.

### `0x80260000` - `ramp_80260000` file-local helper (used by medium bodies)
The helper behind `0x80266250`, `0x80266440` and `0x802666c0` claimed "unsigned
conversion" but the listing sites (`0x80266318`/`0x80266320`, `0x80266490`/
`0x80266498`, `0x802666F4`/`0x802666FC`) all use `xoris ...,0x8000` with the
`2^52 + 2^31` bias: signed. Fixed the helper and its comment.

### `0x80266250` - `fn_80266250` (medium)
`0x80266354` applies `xoris r0,r30,0x8000` to `duration` (`r30 = r4`) before the
`(int)(duration * first)` store. Fixed `duration as f32` to
`(duration as i32) as f32`.

### `0x80266440` - `fn_80266440` (medium)
`0x802664CC` (fade-in) and `0x802665E8` (fade-out) both apply
`xoris r0,r5,0x8000` to `duration`. Fixed both `duration as f32` casts.

### `0x802666C0` - `fn_802666c0` (medium)
`0x80266730` applies `xoris r0,r4,0x8000` to `duration`. Fixed the
`duration as f32` cast.

### `0x80269740` - `fn_80269740` (medium)
The state-4 and state-2 paths convert `count` at `0x802697F8` and `0x80269864`
with `xoris r0,r4,0x8000`. Rust used `count as f32` (unsigned). Both casts now
go through `i32`.

### `0x802B4EE0` - `fn_802b4ee0` (medium)
The spline tail at `0x802B5000..0x802B5088` fixes the evaluation order:
`t*t` (`0x802B501C`), `inv*(t*t)` (`0x802B5038`), `*inv` (`0x802B503C`),
`t*(inv^2 t^2)` (`0x802B5044`), `*inv` (`0x802B504C`), then
`const4*b` (`0x802B5040`), `t + (d-g)` (`0x802B5050/0x802B5060`),
`d-b` (`0x802B5054`), `const4*e - const1*c` (`0x802B5058/0x802B5064`),
`const0*e + const1*c` (`0x802B505C/0x802B5068`), and the final sum order
`0x802B507C..0x802B5088`. Rust grouped the products differently
(`inv*t*t`, `t*t2*inv`, `3*t2*inv`), which is algebraically equal but rounds
differently. Rewritten to the listing's exact f32 order.

### `0x802B8F70` - `arc_heap_free` (high-confidence body, decoded while auditing)
The free hook's context is three words: `0x802B8FC0` stores the argument at
`r1+8`, `0x802B8FC8` stores `block` at `r1+12`, and `0x802B8FCC` stores the
resolved heap (`r31`) at `r1+16`; `0x802B8FD0` calls with `r3 = r1+8`. Rust
built only a two-word `GuestLocal`. Added the target heap as the third word and
corrected the safety note.

## CORRECT (decoded, no change)

- `0x8026FDB0` `fn_8026fdb0`: clamp condition `cmpl`/`bc 4,1` at
  `0x8026FDE4..0x8026FDF4`, read at `0x8026FE00`, cache store at `0x8026FE10`.
- `0x8026F480` `fn_8026f480`: base ctor keeps `r3 = this` at `0x8026F494`;
  vtable store at `0x8026F4A4`.
- `0x8026F690` `fn_8026f690`: base call `0x8026F6A4`, block init with
  `r3 = this+0x108` (`0x8026F6AC`), open byte at `0x8026F6C0`.
- `0x8026FF30` `fn_8026ff30`: manager lock `0x8026FF68`, both flushes
  `0x8026FF88`/`0x8026FFA4`, reset/unlock `0x8026FFAC..0x8026FFB8`.
- `0x802B7ED0` `arc_object_open_entry`: construct/open/destroy at
  `0x802B7F00`, `0x802B7F10`, fail path `0x802B7F24`, success read
  `0x802B7F4C`, destroy `0x802B7F5C`.
- `0x802B7F80` `arc_object_read_entry`: hook context `0x802B7FD0..0x802B7FE8`,
  size slot `0x802B7FF4`, allocate `0x802B8030`, probe/read/free
  `0x802B8074..0x802B80C0`, full read `0x802B80DC`, return `0x802B812C`.
- `0x802B8150` `arc_object_load_member`: size query `0x802B81D4`, decoder size
  `0x802B8200`, temporary allocation `0x802B8220`, read/free
  `0x802B8260..0x802B82C0`, destination/chunk allocation
  `0x802B8300`/`0x802B8334`, feed loop `0x802B8364..0x802B83C4`, tail
  `0x802B83D8..0x802B8400`.
- `0x802B7B50` `arc_object_destroy`: vtable `0x802B7B68`, indirect base dtor
  `0x802B7B70`, free guard `0x802B7B78`.
- `0x802B6410` `fn_802b6410`: dir/file split `0x802B6444..0x802B644C`,
  recurse/restore `0x802B6458..0x802B6474`, compare `0x802B648C`, index
  `0x802B6498`.
- `0x802B6620`, `0x802B6680`, `0x802B6740`: stores at
  `0x802B6644..0x802B665C`; handle/name bounds `0x802B66AC..0x802B66D8`;
  list walk `0x802B6760..0x802B6790`.
- `0x802B6860` `fn_802b6860`: guard `0x802B6878`, root-heap load
  `0x802B6884`, three clears `0x802B6890..0x802B6898`.
- `0x802B68B0` `fn_802b68b0`: unsigned capacity test `0x802B68D0`, free
  `0x802B68EC`, `(count & 0xff) << 5` allocation `0x802B6904`, stores
  `0x802B691C..0x802B6928`.
- `0x802B6A40` `fn_802b6a40`: count max `0x802B6A44`, signed early return
  `0x802B6A5C`, eight-word copy loop `0x802B6A64..0x802B6ACC`.
- `0x802B9360`/`0x802B9840`/`0x802B9B80`/`0x802B9F30`: alignment
  `0x...374..0x...39C` (and siblings), sub-heap call, holder, `+0x14`/`+0x18`
  stores and optional hook all match; `arc_heap_current(aligned)` is fed `r3 =
  aligned` at `0x802B93C0`, `0x802B98A0`, `0x802B9BE8`, `0x802B9F94`.
- `0x802B9430` `fn_802b9430`: `-1` test `0x802B9460`, default-size slot
  `0x802B9478`, allocate `0x802B9498`, free-on-factory-failure
  `0x802B94C0..0x802B94DC`.
- `0x802BA000` `fn_802ba000`: `-1`/`0` default selection
  `0x802BA034..0x802BA06C`, allocate/free `0x802BA084..0x802BA0C0`.
- `0x802BA870` `fn_802ba870`: arena gets/sets `0x802BA890..0x802BA904`,
  MEM2 split `0x802BA924..0x802BA940`, heap creations `0x802BA94C..0x802BA998`,
  system heap `0x802BA9A8`, exchange `0x802BA9C4`.
- `0x80268C60` `fn_80268c60`: lazy list init `0x80268C7C..0x80268CBC`,
  `IRQ_RESTORE` `0x80268CCC`, return head `0x80268CD0`.
- `0x80268CF0`, `0x80268D50`: unlink/free guards `0x80268D10..0x80268D30`;
  link word `0x80268D60`, remove call `0x80268D6C`.
- `0x80268D90`/`0x80268EC0`: lock `0x80268DB4`, guarded list check
  `0x80268E50`, slot `[node+8]+0xC`/`+0x10` at `0x80268E40`,
  unlock `0x80268EA0`.
- `0x802690D0` `fn_802690d0`: path convert `/` open `/` header read
  `0x802690F4..0x8026916C`; basename search/copy `0x80269184..0x802691E8`
  (the index used for `strncpy` and the `> 0xFF` rejection match). Only note
  below.
- `0x80269A50`/`0x80269AF0`/`0x80269DC0`: ring walks and `node-0x108`
  arithmetic `0x80269A...`, insert at `0x80269DC0` matches.
- `0x8026A1B0` `fn_8026a1b0`: descriptor ring `0x8026A204..0x8026A238`,
  release `0x8026A244`, list relink `0x8026A250`, handle tail
  `0x8026A264..0x8026A27C`.
- `0x8026D770` `fn_8026d770`: `cntlzw(x-2)>>5` at `0x8026D78C..0x8026D798`,
  slot order `+0x10` then `+0x0C` at `0x8026D7A4..0x8026D7C8`.
- `0x8026D7E0` `fn_8026d7e0`: vtable `0x8034EC08` at `0x8026D804..0x8026D80C`,
  slot `0x8034EC18` (= `0x8026D330`, which uses only `r3`) at
  `0x8026D810..0x8026D818`, `+0x20` slot `0x8026D824..0x8026D82C`.
- `0x8026D860` `fn_8026d860`: count arithmetic `0x8026D8...`, unrolled and
  remainder loops match the count/stride handling.
- `0x8026DD60` `fn_8026dd60`: base `0x8026DD74`, `+0x108 = 0`
  `0x8026DD8C`, block init at `r31+0x10C` `0x8026DD90`.
- `0x802B4C60` `fn_802b4c60`: `+0x08` gate `0x802B4C8C`, pair call
  `0x802B4CA4`, top-nibble `rlwimi` `0x802B4CCC`, low-two-bit `rlwimi`
  `0x802B4CEC`, masks `0x802B4D04`.
- `0x802B4DF0` `fn_802b4df0`: endpoints `0x802B4DF4..0x802B4E2C`, binary search
  `0x802B4E30..0x802B4E88`, delta/bounds `0x802B4E88..0x802B4ED4`.
- `0x802B5B10` `fn_802b5b10`: magic `0x802B5B4C`, byte gate `0x802B5B58..`
  (requires `+0x06 == 0`, `+0x07` in 8..10 - matches the Rust), section tags
  `0x802B5BAC..0x802B5BDC`, stride `0x802B5BE0`.
- `0x802B6B90` `fn_802b6b90`: enable loops `0x802B6BDC..0x802B6BF0`,
  format calls `0x802B6C08`, `0x802B6C28`, `0x802B6C48` all match.

## UNSURE / not changed

- `0x802690D0` (`fn_802690d0`): the original aligns the 0x40-byte header read
  buffer to 32 bytes (`addi r0,r1,39` / `rlwinm r31,r0,0,0,26` at
  `0x80269120..0x80269128`). The Rust `GuestLocal<[u8;80]>` is only guaranteed
  1-byte alignment. The bytes read are unchanged under memcpy-style DVD reads,
  and no guest-visible address is published, so I left it as-is rather than
  change the stack layout.
- `0x8026DC40` (`fn_8026dc40`, low): `0x8026DC78` computes
  `const46C4 * this[0x14]` then `const46C8 * (that)`; Rust evaluates
  `const46C8 * const46C4 * this[0x14]`. Same values, different f32 rounding
  order. Low-confidence body, outside the medium assignment; not changed.
- `0x8026FDB0`: `stream_offset + len` is compared with wrapping `add`; the
  listing's `add` also wraps, so the Rust matches. No change.

## Verification

`cargo check --lib` -> Finished, 0 errors, 24 warnings.
