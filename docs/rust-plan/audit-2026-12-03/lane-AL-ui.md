# Lane AL - `src/ui/menu.rs` / `src/ui/hud.rs` (main.dol)

Scope: the medium/low bodies that lanes F, S and AC did **not** settle. I
re-inventoried every `/// # Confidence` block in both files (915 blocks, 89 with
a medium/low level, including the two "high for the load; medium for the role"
bodies) and diffed it against the body lists in `lane-F-ui-menu-hud.md`,
`lane-S-ui.md` and `lane-AC-ui.md`. Only four medium bodies were unclaimed.
I also picked up the one unresolved NOTE from lane F (`fn_80173920`, a `high`
body the lane explicitly left untouched). Listing: `work/dol/main.elf`.

Verification: `cargo check --lib` -> 0 errors, 24 warnings (baseline unchanged).
No files outside the two assigned sources were edited.

Counts: 1 body FIXED, 4 bodies decoded CORRECT (one listed NOTE adopted).

## FIXED

### 0x80173920 `fn_80173920` (menu.rs) - lane F's NOTE
Verdict: FIXED. The `0x801742E0` record base is `[this + 0x20]`, not `[this + 8]`:
- 0x8017393C `lwz r0,0x0(r3)` (index; r3 is still `this`),
- 0x80173950 `lwz r3,0x20(r3)` (record base),
- 0x80173954 `mr r4,r0`, 0x80173958 `bl 0x801742E0`.
Rust read `read_word(this, 8)`. Now `read_word(this, 0x20)`, matching the fixed
twin `fn_80173880` (0x801738AC) and `fn_801735b0` (which passes `[this+0x20]`).
The rest of the body was re-decoded and matches: bound 0x80173940, callback
`0x801739B0` built at 0x80173978/0x80173984, three-argument call 0x80173988 with
`r3 = [this+0]`, `r4 = argument`, `r5 = 0x801739B0`, `-2` paths
0x80173948/0x80173970.

## CORRECT (decoded, no change)

### menu.rs

#### `dialog_dismiss_step` (inline block of 0x8017D1D0) - CORRECT
- Block entered at 0x8017D274: `cmpi r4,3` (0x8017D274), `lwz r0,0x18` (0x8017D27C),
  `cmpi r0,5` (0x8017D280), `bc 12,2` to the timer-abort path; else kind==5
  (0x8017D288) and byte `+0x91 == 0` (0x8017D290..0x8017D298). The Rust
  `(kind==3 && [+0x18]==5) || (kind==5 && [+0x91]==0)` matches.
- Abort path 0x8017D29C..0x8017D2AC: `0x801AB640(dialog+0x5E8)`, then
  `lwz r3,0x20C(r31)` + `bl 0x801DFAF0`. 0x801DFAF0 is the one-instruction thunk
  `b 0x801F3630`, so the Rust `call1(FN_801F3630, ..)` is behaviourally exact.
- Middle path 0x8017D2B0..0x8017D2D4: byte `+0x92 == 0` and kind `> 3` (signed
  `cmpi`/`bc 4,1`), `+0x98 = 1` (0x8017D2C8), `bl 0x801DFAD0` (thunk
  `b 0x801F38F0`) and the `r3 == 0` test at 0x8017D2D0.
- Timer re-arm 0x8017D2D8..0x8017D31C: `0x801AB640(timer)`, `0x801ABA70(timer,1)`,
  bus clock 0x800000F8 at 0x8017D2F4, magic 0x10624DD3 at 0x8017D2F8..0x8017D2FC,
  `>>2` (rlwinm 30,2,31) + mulhwu + `>>6` + `*100`, then five-argument
  `0x801AB540(timer, 0x10624DD3, 0, ticks, 0x80178B40)` at 0x8017D31C. The Rust
  `(clock / 4000) * 100` equals the magic sequence because the initial `>>2`
  only drops the two bits the later `/1000` would truncate anyway.
- Else path 0x8017D324/0x8017D328 calls the same thunk with the `+0x20C` word;
  all paths write byte `+0x99 = 1` at 0x8017D32C/0x8017D330, which the helper
  does unconditionally at the end.

#### `list_contains_marker` (inline of 0x8017F7A0) - CORRECT
- Vtable slot: 0x8017F7B4 `lwz r12,0x0(r3)`, 0x8017F7C4 `lwz r12,0xC(r12)`,
  0x8017F7CC `mtspr ctr` / 0x8017F7D0 `bcctr` with `r3 = object`. The Rust
  `vtable_method(object, 0, 0xC)` + `call1(slot, object)` matches.
- Sentinel 0x80378020 built at 0x8017F7B8/0x8017F7C8 (`lis 0x8038` +
  `-32736`). Loop head 0x8017F7EC tests the cursor against zero; 0x8017F7D8
  `cmpl` compares against the sentinel and returns 1; 0x8017F7E8 reloads
  `lwz r3,0x0(r3)`. Rust walks `read_u32(cursor)` until zero and tests the
  sentinel first - identical.

### hud.rs

#### 0x8001D230 `fn_8001d230` - CORRECT
- 0x8001D230 `lwz r3,0x3d8(r3)`, 0x8001D234 `bclr 20,0` (8-byte extent).
  Rust `read_u32(this + 0x3D8)` matches. Next word 0x8001D238 is zero, and the
  neighbouring `0x8001D240` leaf is a bare `bclr`.

#### 0x8001D170 `fn_8001d170` - CORRECT
- 0x8001D170 `lwz r3,0x3d4(r3)`, 0x8001D174 `bclr 20,0` (8-byte extent).
  Rust `read_u32(this + 0x3D4)` matches. The setter twin at 0x8001D220 is
  `stw r4,0x3d8(r3)` and the clear site in `fn_8001d090` is `+0x3D4`, so the
  documented field roles are consistent.

## NOTE

- `fn_80173920`/`fn_80173880` gate the index with a signed `cmpi` (`0x80173940`,
  0x80173898) while the Rust uses `read_word(..) < 4` (unsigned). The word is a
  0..3 menu/channel index in every caller; the boundary only differs for values
  with bit 31 set. Left unchanged, matching lane F's settled `fn_80173880`.
- The two remaining call thunks (`0x801DFAF0` -> `0x801F3630`, `0x801DFAD0` ->
  `0x801F38F0`) are deliberately modelled as their targets, as lane S already
  does elsewhere in this module.
