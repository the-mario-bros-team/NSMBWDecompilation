# Lane F - `src/ui/menu.rs` / `src/ui/hud.rs` (main.dol)

Scope: `# Confidence: medium` bodies only. Listing = `work/dol/main.elf`.
Verification: `cargo check --lib` -> 0 errors, 24 warnings (baseline).

## FIXED

### 0x80170980 `fn_80170980` (menu.rs)
Verdict: FIXED. The Rust kept the return of `0x801C14C0` as `f64` and used an
`f64` division for the scale. The listing loads the numerator with `lfs r0,
-0x5328(r2)` (0x801709B8) and divides with `fdivs f4,f0,f1` (0x801709C0), i.e.
single precision; comparison is `fabs` + `frsp` + `fcmpo`
(0x80170998..0x801709B4). Rust now keeps `f32` and uses `f32 / f32`.

### 0x80173620 `fn_80173620` (menu.rs)
Verdict: FIXED. The `0x801DFB40` result is masked to a byte before the compare:
`rlwinm r0,r3,0,24,31` at 0x801737B0, then `cmpli r0,0x55` at 0x801737B4.
Rust compared the full `u32`; now `& 0xFF`.

### 0x80174CC0 `fn_80174cc0` (menu.rs)
Verdict: FIXED. Association of the speed product: 0x80174D14 loads
`0x802F5AA8` into f1, 0x80174D18 loads `0x802F5AA4` into f0, 0x80174D1C
`fmuls f1,f1,f2` (B*curve) and 0x80174D20 `fmuls f0,f0,f1` (A*(B*curve)).
Rust multiplied `(A*B)*curve`; parenthesised to `A*(B*curve)`.

### 0x8017D520 `fn_8017d520` (menu.rs)
Verdict: FIXED (sum order only). The search arms were re-checked and are
correct: 0x8017D5A4 `rlwinm rc` materialises `value <= mid` and clobbers CR0,
so 0x8017D5A8 `bc 12,2` (EQ set = bool 0) skips `mr r8,r5` (high=mid) for
`value > mid`, and 0x8017D5B4 `bc 4,2` (EQ clear = bool 1) skips `mr r7,r5`
(low=mid) for `value <= mid`; this matches the existing Rust arms.
- Final sum order: listing computes low_value (0x8017D6B8), high_value
  (0x8017D6BC), adds those (0x8017D6C8), adds low_slope (0x8017D6CC), then
  high_slope (0x8017D6D0). Rust summed high_slope, low_slope, low_value,
  high_value. Reordered to the listing.

### 0x8017E380 `fn_8017e380` (menu.rs)
Verdict: FIXED. The base constructor is called with `this`: 0x8017E390
`mr r31,r3` leaves r3 = this, 0x8017E394 `bl 0x801836b0`. Rust used
`call0`, passing no r3. Now `call1(..., p32(this))`.

### 0x80173880 `fn_80173880` (menu.rs)
Verdict: FIXED. The `0x801742E0` record base is `[this + 0x20]`, not `+8`:
0x801738AC `lwz r3,0x20(r3)` (r4 still holds `[this+0]` from 0x80173894),
0x801738B0 `bl 0x801742e0`. Rust read `this + 8`.

### 0x80172840 `fn_80172840` (menu.rs)
Verdict: FIXED. The descriptor compared in the chain walk is `0x80377FD8`:
0x80172854 `lis r29,0x8037`, 0x80172864 `addi r29,r29,32728`
(= 0x80377FD8), compare 0x80172898 `cmpl cr0,r3,r29`. Rust passed
`TYPE_80378018_B273`; added `TYPE_80377FD8_B273` and use it here.

## 0x8001CBF0 `fn_8001cbf0` (hud.rs) - FIXED
Two differences:
- Singleton offset: 0x8001CC04 `lwz r4,0xffffa6c0(r13)` = `SDA_BASE - 0x5940`
  (0x80429D40), not `-0x59EC` (that is `fn_8001d090`'s pointer). Rust used
  `G_SDA_59EC`; added `G_SDA_5940`.
- Second virtual call keeps r4 from the previous post: 0x8001CC44
  `addi r4,r4,9840` (0x80352670) is never reloaded; 0x8001CC50..0x8001CC60
  calls slot `+0x1C` with r3 = this+0x394 and r4 = 0x80352670. Rust used
  `call1`; now `call2(..., W271_WIPE_RECORD_CIRCLE)`.

## CORRECT (decoded, no change)

menu.rs:
- 0x8017CF10 `menu_button_index`: both loops/index arithmetic and the
  `-1`/`count+j` results match 0x8017CF24..0x8017CFA0.
- 0x80170C50 `fn_80170c50`: call3 r3..r5 (0x80170C68), stores
  0x80170C78..0x80170C8C, mode==1 selects `-0x5320` (0x80170CA0) else
  `-0x531C` (0x80170CAC); f32 store.
- 0x801715D0 `fn_801715d0`: r29 = 1 only on the mode==1 path
  (0x801715F8/0x80171610/0x80171620), word-copy of `+0xC` to `+0x10`
  preserves stfs bits, list walk 0x80171624..0x8017165C.
- 0x80173A30 `fn_80173a30`: signed `lha` sample reads (0x80173AD8), /10
  magic 0x80173AE0..0x80173B48, zero fill 0x80173B88, argv at
  0x80173BEC..0x80173C18; frames `extsb` at 0x80173C5C only differs for
  unreachable >=0x80 values.
- 0x80173CD0 `fn_80173cd0`: pointer/table stores 0x80173CE4..0x80173CFC,
  nonzero test 0x80173D10..0x80173D1C, record loop 0x80173D48..0x80173D6C.
- 0x801701A0 `fn_801701a0`: guards 0x801701E8..0x8017020C, colour/scale
  stores 0x80170264..0x801702A4, coordinate halves 0x801702B4..0x801702F8,
  retire test 0x8017039C..0x801703B4.
- 0x80175F70 `fn_80175f70`: div-by-scale 0x80175FF4..0x80176028, sound
  releases 0x80176030..0x80176068, rectangle 0x80176154..0x80176184,
  player/control loops 0x80176198..0x80176250, widget loop
  0x80176254..0x801762A8, pane tables 0x801762B0..0x80176394, timer
  0x801763AC..0x801763E4. Constants match (0x8032AC08/0x8032AE48/
  0x8032ACA8/0x8032ACEC).
- 0x80174FA0 `fn_80174fa0`, 0x80175010 `fn_80175010`,
  0x80175140 `fn_80175140`: forward the `0x80175500` result unchanged
  (0x80174FAC..0x80174FB0, 0x8017501C..0x80175020, 0x8017514C..0x80175150).
- 0x80172000 `fn_80172000`: `lhz +0x10` bound, `0x8018A6E0(this+8,index)`,
  slot `+0x10` with r3=object (0x80172020..0x8017203C).
- 0x80170630 `fn_80170630`: r3=a, r4=b, r5=0 into 0x801D4380,
  store at 0x80170654.
- 0x80171C60 `fn_80171c60`: slots 0x20/0x54, heap/allocator 16-byte pair,
  key/child stores and list append (0x80171C80..0x80171D00).
- 0x80173870 `fn_80173870`: one `blr` at 0x80173870.

hud.rs:
- 0x80015A50 `fn_80015a50`: flag at 0x80015A64, +0x204=120 (0x80015A70),
  `fcmpu`/`bc 4,2` at 0x80015A88..0x80015A90, signed `cmpi` 21 at
  0x80015AA0.
- 0x8001CEE0 `fn_8001cee0`: SDA2 `-0x34A0` (0x8001CEEC), mode 1 at
  0x8001CF1C, bytes `+0x120C/+0x120D` and `0x800FAE40` equality
  (0x8001CF18..0x8001CF34).
- 0x80021470 `fn_80021470`: `extsb` player 0x8002148C, slot `+0x60/0x3FC`
  with f1 = r2-0x7DE4 + r13-0x5370 (0x800214A4..0x800214C4), flag store
  0x800214C8..0x800214D4.
- 0x80032080 `fn_80032080`: double dereference 0x80032080..0x800320A8,
  `0x1D2` equality via `cntlzw >> 5` 0x800320AC..0x800320B8.
- 0x800397B0 `fn_800397b0`: `extsb -1` guard 0x800397CC, blocked call and
  y test 0x800397E4..0x8003980C, x index 0/4 via `cntlzw`/`rlwinm`
  0x80039818..0x80039840, product test 0x80039844..0x8003985C.
- 0x8002D730 `fn_8002d730`: class lookup and `this+0x504+2*class`
  0x8002D750..0x8002D7B0, side 0x8002D7B4..0x8002D7D0, slot `+0x3FC`
  0x8002D7D0..0x8002D7F0, sound 0x8002D7F4..0x8002D818.
- 0x8002D840 `fn_8002d840`: latch 0x8002D864, unused position build
  0x8002D87C..0x8002D8AC, code/class 0x8002D8B0..0x8002D8F4, effect call
  0x8002D8F8..0x8002D90C, point + 0x800954D0 0x8002D910..0x8002D938.
- 0x8002CE30 `fn_8002ce30`: manager prepare 0x8002CE50..0x8002CE60, four
  state queries 0x8002CE64..0x8002CF40, slot `+0x2DC` 0x8002CF44, collision
  0x8002CF58..0x8002CF60.
- 0x80022B10 `fn_80022b10`: latch 0x80022B24, state tables
  0x80022B40..0x80022B7C, state arms 0x80022B80..0x80022BD4, position
  0x80022BD8..0x80022CA8, 8-argument emit 0x80022D14..0x80022D38, per-record
  loop bound 0x80022D3C..0x80022D98.
- 0x8001D090 `fn_8001d090`: manager `r13-0x59EC` (0x8001D0A8), release
  slot `+0x60/+0x2C8` 0x8001D0B0..0x8001D0CC, `+0x3D4=0` 0x8001D0D0.
- 0x8001D110 `fn_8001d110`: gate slot `+0x12C` (0x8001D124..0x8001D134),
  layout `+0x18` post with record 0x80352730 (0x8001D13C..0x8001D154).
- 0x8001CDB0 `fn_8001cdb0`: cached `SDA-0x59E0` vs live count, 3/1, both
  `0x800B4FB0` calls (0x8001CDC0..0x8001CDE4).

## NOTE (outside assignment, not edited)
- `fn_80173920` is `high` and not edited, but its listing calls
  `0x801742E0([this+0x20], [this+0])` at 0x80173950/0x80173958, while the
  Rust body passes `read_word(this, 8)`. Same +0x20 correction as
  `fn_80173880`.
