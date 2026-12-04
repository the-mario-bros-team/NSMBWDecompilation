# Lane AD - `src/ui/lyt.rs` medium/low audit (remaining bodies)

File: `src/ui/lyt.rs` (main.dol, `work/dol/main.elf`). Scope: medium/low bodies
not settled by lanes E/U, chosen for text-writer/printf clones, pane
bookkeeping, animation state and float widths. The two large alignment
wrappers `fn_8018dff0`/`fn_801909f0` were decoded in full. Only
`src/ui/lyt.rs` was edited.

Result: **28 bodies decoded; 4 FIXED, 24 CORRECT, 0 UNSURE.**
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### `fn_80189e70` - `0x80189E70` (glyph quad emitter)
- Verdict: FIXED (body was a stub for the FIFO half of the function).
- The original saves x/y/z (`f1..f3`) into `f27..f29` at
  `0x80189F00/0x80189F08/0x80189F18` and uses them: it emits **four**
  vertices, each `position (3 floats), colour (1 word), u16 u, u16 v`, at
  `0x8018A044-0x8018A0B0`. The Rust discarded x/y/z and wrote a single word.
- x/y of the quad are shifted by the glyph's byte extents:
  `0x80189EAC lbz r25,5(r4)`, `0x80189EBC lbz r24,7(r4)`,
  `0x80189F38 fsubs` (unsigned-byte -> single via the `2^52` bias at
  `0x802F5F18`), `0x80189F40 fmuls` by `writer+0x24`,
  `0x80189F58 fadds f31,f1,f4`; the y twin is
  `0x80189F60/0x80189F6C/0x80189F74` with `writer+0x28`.
- u/v values: `0x80189ED0 rlwinm r6,r6,15,0,16` + `0x80189EDC divwu` by
  `glyph+0x0C`; `0x80189ED8/0x80189EF4` the `glyph+0x12 / glyph+0x0E` twin;
  `0x80189EE4/0x80189F0C/0x80189F28` add `glyph+0x05`/`glyph+0x07` then
  divide; `0x80189F34/0x80189F48/0x80189F4C/0x80189F54 rlwinm ...,0,16,31`
  truncate all four to 16 bits.
- Vertex colours are `writer+0x08`, `+0x0C`, `+0x14`, `+0x10`
  (`0x8018A050/0x8018A06C/0x8018A088/0x8018A0A4`); vertex order is
  `(x,y), (x1,y), (x1,y1), (x,y1)` with `(u0,v0),(u1,v0),(u1,v1),(u0,v1)`.
- The texture-init/lod/teardown calls and cache words were already right.

### `fn_8018da40` - `0x8018DA40` (char print loop)
- Verdict: FIXED (three differences).
- (a) Tag context size. The original builds a five-word context at `r1+0x50`:
  `0x8018DAE8-0x8018DB14` store `writer`, `text`, the aligned `start_x`
  (`0x8018DAF0 lfs f2,0xc(r1)`) and `start_y` (`0x8018DB00 lfs f0,8(r1)`);
  `0x8018DB88 stw r3,0x54(r1)` updates the cursor and
  `0x8018DB8C/0x8018DB94` store `(wrap == 0)` at `+0x10`. The Rust passed an
  8-byte `{writer,text}` block, leaving the start position and wrap word
  unwritten.
- (b) Width update. `0x8018DE48 fsubs f0,f1,f0` (single), `0x8018DE50
  fcmpo`, `0x8018DE5C fmr`/`0x8018DE60 fmr`: the diff is computed and
  compared in `f32`. The Rust computed both in `f64`.
- (c) Glyph advance. `0x8018DF00 neg`, `0x8018DF04 xoris 0x8000`,
  `0x8018DF10 lfd`/`0x8018DF14 fsubs` (signed int -> **single**),
  `0x8018DF18 fmuls` rounds the product before `0x80189E40`. The Rust
  multiplied in `f64` and rounded once at the store.

### `fn_80190420` - `0x80190420` (wide twin of `fn_8018da40`)
- Verdict: FIXED (same three differences; wide u/v path).
- Tag context: `0x801904D0 lfs r2,0xc(r1)` (start_x) and
  `0x801904E0 lfs r0,8(r1)` (start_y), stored by
  `0x801904F0/0x801904F4`; cursor at `0x80190568 stw r5,0x54(r1)`,
  wrap word at `0x80190574 stw r0,0x60(r1)`.
- Width update: `0x80190840 fsubs`, `0x80190848 fcmpo`, `0x80190854 fmr`,
  `0x80190858 fmr` — single precision.
- Glyph advance: `0x801908F4 neg`, `0x801908FC xoris`, `0x80190908 lfd`,
  `0x8019090C fsubs`, `0x80190910 fmuls`.
- The `/2` cursor scaling (`0x8019069C-0x801906AC`: `rlwinm` sign bit,
  `add`, `srawi`) already matched the Rust `/ 2`.

### `fn_80183550` - `0x80183550` (animation vtable slot 7)
- Verdict: FIXED. The byte stored at `result+0x0E` is **not** an undefined
  `r0` from the virtual call: `0x80183560 mr r31,r5` saves the third
  argument, and `0x8018357C cntlzw r0,r31` +
  `0x80183580 rlwinm r0,r0,27,5,31` compute `(r5 == 0)`, stored by
  `0x80183584 stb r0,0xe(r3)`. The Rust always wrote `0`.
- Signature changed from `(object)` to `(object, _a4, flag)`; r4 is unused
  by the body, r5 is the flag. No Rust caller exists.

## CORRECT (decoded fully, no change)

### `fn_8016d590` - `0x8016D590`
- `0x8016D5A4 bl 0x8016CEA0` with `r3..r6` forwarded unchanged; success
  stores `1` at `+0x11C` (`0x8016D5BC`) and `+0x11D` (`0x8016D5C4`), returns
  `1`; failure returns `0` (`0x8016D5B0`). Matches.

### `fn_8016cb60` - `0x8016CB60`
- vtable `+0x9C` with `r3=layout` (`0x8016CB7C-90`); on success `+0x8C`
  with `r4 = r6 = data` (`0x8016CB9C-0x8016CBB0`) then `+0x94`
  (`0x8016CBB4-0x8016CBC4`); returns `1` (`0x8016CBC8`). Matches.

### `fn_8016d280` - `0x8016D280`
- `+0x9C` guard; `0x8016D2CC-0x8016D2DC` calls `0x8016C9E0(c1,c2,c3,r1+8)`
  (`r6/r7/r8` saved to `r29/r30/r31`); 56-byte scratch; then `+0x8C` with
  the scratch and `+0x94`. Matches.

### `fn_8016d120` - `0x8016D120`
- `0x8016D138 bl 0x802967B0(object+0x14)`; `+0x0C` word nonzero
  (`0x8016D144`); `0x802967E0` then `0x802862C0(handle, 0x8016D090, object,
  1)` (`0x8016D150-0x8016D168`). Matches.

### `fn_8016d440` - `0x8016D440`
- Same guard with `+0x74` and callback word `+0x120`; registers
  `0x8016D3C0` (`0x8016D470-0x8016D488`); unconditional
  `0x802D85C0(object)` (`0x8016D48C`). Matches.

### `fn_8016d8e0` - `0x8016D8E0`
- `0x8016D90C stw r4,0x24(r3)`; `0x8016D910-0x8016D914` calls
  `0x8016C9E0(c1,c2,c3,r1+0x38)`; `0x802DB6C0(r1+8, object)`,
  `0x802DB750(,0)`, `0x802DB8C0(,c1)`; `+0x8C` with the matrix, `+0x94`,
  `0x802DB970`, `0x802DB710(,-1)`; returns `1`. Matches.

### `fn_8018c520` / `fn_8018c660` / `fn_8018c7b0` / `fn_8018c8f0` (char measure clones)
- Inline 0x60-byte state copy, `0x8018D920(copy,rect,text,len)` then
  `0x80188D90(copy,0)` (e.g. `0x8018C62C/638`); returns
  `fsubs rect[2]-rect[0]` (`0x8018C63C-648`) or `rect[3]-rect[1]`
  (`0x8018C8CC-8D8`). `fn_8018c660`/`c8f0` take the length from
  `0x802DC69C` first (`0x8018C680`). Matches.

### `fn_8018cb50` / `fn_8018ca40` (char rect writers)
- `0x8018CB74 bl 0x802DC69C`, state copy, `0x8018CB58 call d920(copy,rect,
  text,len)`, release. `fn_8018ca40` is the explicit-length twin. Matches.

### `fn_8018eee0` / `fn_8018f020` / `fn_8018f170` / `fn_8018f2b0` (wide measure clones)
- `0x8018EFEC bl 0x80190300`, release `0x8018EFF8`, width
  `0x8018EFFC-0x8018F008`; height `0x8018F28C-0x8018F298`; NUL-length via
  `0x802E441C` (`0x8018F040`, `0x8018F2D0`). Matches.

### `fn_8018f510` / `fn_8018f400` (wide rect writers)
- `0x8018F534 bl 0x802E441C`, `r4=rect`, `r5=text`, `r6=len`,
  `0x8018F618 bl 0x80190300`, release. `fn_8018f400` is the explicit-length
  twin (`0x8018F4E8`). Matches.

### `fn_8018fa40` / `fn_8018fba0` (wide print + cursor restore)
- `0x8018FB38 bl 0x80190420(copy,text,len)`; `0x8018FB44 bl 0x80189E60`
  (saved `f31`), `0x8018FB50 bl 0x80189E50` (returned in `f1`), then
  `0x80189E00(f1, f31, writer)` (`0x8018FB54-5C`). Rust calls the two
  getters in the opposite order; both are pure single loads, so no
  observable difference. `fba0` takes the length first (`0x8018FBD0`).

### `fn_8018dff0` - `0x8018DFF0` (char alignment wrapper, decoded in full)
- `0x8018E014` flags; `andi. 0x333` (`0x8018E024`), skip on `0x300`/`0`;
  `0x8018E050-68` calls `0x8018D920(copy,rect,text,len)`;
  `0x8018E148-15C` width/height are `fadds` of `rect[0]+rect[2]` and
  `rect[1]+rect[3]`. x/y shifts: `0x8018E160` (`&0x30`) `fmuls` by
  `0x802F5F38` (`0x8018E17C`) then `fsubs`; `0x8018E1A0` (`&0x300`)
  the same for height. Per-line alignment `0x8018E1E0` (`&3`): branch 1
  calls `0x8018D540` (`0x8018E2F0`), computes `fsubs`/`fmuls`/`fadds`
  (`0x8018E30C-328`); branch 2 `0x8018E43C-464`; default `0x8018E46C`.
  Final y `0x8018E478-4AC` (`0x80189C30` add). Matches.

### `fn_801909f0` - `0x801909F0` (wide twin of `fn_8018dff0`)
- Same instruction-for-instruction shape with `0x80190300` (`0x80190B38`)
  and `0x8018FF00` (`0x80190CF0`); flags/shifts at `0x80190A14-0x80190BE0`;
  width/height `0x80190B48-0x80190B5C`; per-line branches
  `0x80190BF0-0x80190E64`; final y `0x80190E78`. Matches.

### `fn_801949b0` - `0x801949B0` (window-manager constructor)
- Base ctor `0x801949C8`; vtables `0x8032DEF0`/`0x8032DF00`/`0x8032DF14`
  (`0x801949D4-0x801949EC`, `lis 0x8033` + negative `addi`); child ctor
  `0x801949F0` with `manager+0x8DC`; child vtable `0x8032DFC4`
  (`0x80194A08`); `lfs` default at `0x801949F4`; all ~40 scalar stores
  `0x80194A10-0x80194A8C` match the Rust offsets/order. Returns manager.

### `fn_801944a0` - `0x801944A0` (window command advance)
- Ready guard `0x801944C4`; list head `0x801944C8`; mode test
  `(mode-1) < 2` (`0x801944DC-0x801944E8`); `count = lhz +8`
  (`0x801945B0`); per-command state test `0x801944F8-0x80194504`; step >
  remaining path `0x8019450C-0x8019451C`; loop `0x80194590-0x80194598`
  (`remaining >= step`), subtraction before the call
  `0x80194528-0x80194534`; early `state==0` exit `0x80194538-0x80194540`;
  varint `<<7` parse `0x80194544-0x8019458C`; final
  `0x8019459C-0x801945A4`; reset calls `0x801945BC-0x801945F8`.

## Notes / not changed
- `fn_80189e70` now uses `write_u16(0xCC00_8000, ..)` for the `sth` FIFO
  writes; `runtime/os.rs` already models halfword FIFO writes the same way.
- Skipped as too large for a single-pass, instruction-by-instruction audit:
  `fn_80180780` (4484 B), `fn_801825a0` (3612 B), `fn_80188df0` (2384 B,
  GX font state), `fn_801819c0` (work-buffer builder). These remain
  unverified here.
- Lane E/U bodies were not re-audited. Only `src/ui/lyt.rs` was edited.
