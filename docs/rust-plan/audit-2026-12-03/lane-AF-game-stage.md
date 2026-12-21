# Lane AF - remaining `medium`/`low` bodies in `game/stage.rs` (+ the high `fn_80090cf0`)

Sources: `work/dol/main.elf` (main.dol). Verify: `cargo check --lib` -> exit 0,
0 errors, 24 warnings (baseline).

Legend: FIXED = Rust changed to match the listing; CORRECT = decoded and equal;
UNSURE = listing cannot settle it. Bodies already reported by lanes I/W were not
re-done. Counts: **4 FIXED, 20 CORRECT, 0 UNSURE** (24 bodies).

`bc` polarities: BO=12 = branch if the CR bit is true, BO=4 = branch if false;
CR0/CR1 bits are LT=0, GT=1, EQ=2, SO=3. `rlwinm SH,MB,ME` with MB>ME wraps
(mask = MB..31 plus 0..ME).

---

## `fn_80090cf0` - FIXED (`0x80090CF0..0x80090EC4`)

- `0x80090DB8 lwz r0,0x44(r31)`; `0x80090DC4 5400e7ff rlwinm rc r0,r0,28,31,31`.
  SH=28 with MB=ME=31 keeps the result LSB, which is source bit 4, i.e.
  `(x >> 4) & 1`; `bc 12,2` at `0x80090DD8` skips the `fmuls` triple
  (`0x80090DDC..0x80090DE4`, multiplier `f31` = `0x8042C0C4` = 0.5f).
- **Cause:** the body and its doc gated the `*0.5f` block on
  `(read_u32(this + 0x44) >> 28) & 1`. Changed to `>> 4 & 1`; the two doc
  mentions now say bit 4. (Raw `5400E7FF` re-decoded by hand: 28/31/31, Rc=1.)
- Rest of the body re-checked: `0x80090D18..0x80090D28` decrement, `0x80090D2C`
  zero latch, `0x80090D44..0x80090D70` frame/yaw (`lha 0x36` only stored and
  forwarded), the six float copies, `0x80090E14 0x80092290`, the record
  write-back, `0x80090E54 0x800146B0` (f1=+4, f2=-+8, f3=+0xC) and
  `0x80090E64 0x800146F0` (it stores only the low half: `sth r4,0x1C(r3)`, so
  `read_u16(this+0x36)` equals the sign-extending `lha`).

## `fn_800bea00` - FIXED (`0x800BEA00..0x800BEB4C`)

- `0x800BEA20 fmr f31,f1` takes the height from the **entry `f1`**, and
  `0x800BEAB4 fmr f1,f31` forwards it to `0x800BE690`. `fn_800BE690` consumes it
  (`0x800BE74C..0x800BE760` commits it through `0x80166EF0` whenever the clip
  word is non-zero), so it is a live argument.
- The only call site in the image is `0x800BFA68` (`fn_800bfa40`), which passes
  its own `f1` straight through.
- **Cause:** the body had no `f1` parameter and substituted
  `read_f32(W100_F_68F0)` (the SDA2 "zero height" constant) for the height.
  Added `height: f64` and pass it. The two `cntlzw` gates, texture-row walk,
  nine `0x800BE690` calls, `+0x228C` store and `0x800BE950` tail (registers
  `r6=flags`, `r7=columns`, `r8=rows`) were verified and left intact.

## `fn_800b38d0` - FIXED (`0x800B38D0..0x800B3970`)

- `0x800B3934 fmuls f0,f0,f31` is the product (multiplier = entry `f1`), then
  `0x800B3938 fctiwz`; `0x800B3940 lwz r4,0x14(r1)` is the full 32-bit word.
  For a negative `sign`, `0x800B394C neg r0,r4` negates **that word** and
  `0x800B3950 extsh r3,r0` truncates afterwards; the non-negative arm is
  `0x800B3944 extsh r3,r4`.
- **Cause 1:** the body did the multiply in `f64` with a single cast. Changed
  to `platform::fmuls(remaining as f64, scale)` (the helper models force25 on
  the `f31` multiplier).
- **Cause 2:** the body negated the already-truncated `i16`, so an `fctiwz`
  result of `0x8000` returned `+32768`; the original's `neg`+`extsh` returns
  `-32768`. Now negates the full `i32` (`wrapping_neg`) and truncates with
  `as i16`.
- The unsigned `2^52` bias conversion (`0x800B3914..0x800B3930`) and the
  `sample & 0xffff < count` rejection (`0x800B38FC..0x800B3904`) match.

---

## `collision_area_pair_ellipse_resolve` - CORRECT (`0x8008CDA0..0x8008CF70`)

- Centre helpers: `0x8008C510` reads `+0x20`/`[+4]+0xB0` (= `center_x`),
  `0x8008C570` reads `+0x1C`/`[+4]+0xAC` (= `center_y`).
  `0x8008CE00..0x8008CE14` builds `dx = c510(b)-c510(a)` and
  `dy = c570(b)-c570(a)`; they are spilled at `r1+0x14` (dx) and `r1+0x10` (dy).
  The angle call `0x8008CE7C..0x8008CE90` reloads `f1=dx` (`0x14`) and
  `f2=|dy|` (`0x10`), which is exactly the body's `(dx, dy.abs())`.
- Sum `0x8008CE0C..0x8008CE48`: `((a24+b24)+(a28+b28))*0.5f` (multiplier
  `r2-0x7078`). Rejection `0x8008CE58..0x8008CE60` is `distance > combined`.
  `0x8008CE9C..0x8008CECC` converts the `u16` angle (`sth`+`psq_l ...,1,3`,
  GQR3 = unsigned) and scales by `r2-0x707C`.
- Stores `0x8008CEE8..0x8008CF3C`: `a+b_pair*4+0x50/+0x70 = (push_cos,push_sin)`,
  `a+0x90/+0x94 = (center_y,center_x)`, `b+a_pair*4+0x50/+0x70 =
  (-push_cos,-push_sin)`, `b+0x90/+0x94 = (center_y(b),center_x(b))` (the
  `r1+0x18/0x1C` spills are the b centres).
- The two `fmuls` products have `f32` operands (cos/sin are `frsp`/single), so
  plain `f32` multiply equals the helper.

## `fn_800bb880` - CORRECT (`0x800BB880..0x800BB8F0`)

- `0x800BB8A4..0x800BB8DC` stores `record[5]=0xFF`, `record[6/7]=0`,
  `record[8..0xB]=0`, `record[0xC]=0`, `record[0xD]=0x29`, `record[0xE]=0`,
  `record[0xF]=0x29`, with `record = r1+8`; `record[0..4]` and `+4` are never
  written (documented as stack residue). `bl 0x800B0DB0` gets `r3=1`,
  `stb 1,r13-0x54D0`, then `course_manager_set_course(this, record)`.
  Body matches.

## `bg_tile_run_fill` - CORRECT (`0x80085780..0x800859EC`)

- `0x800857A8..0x800857E4` first scan breaks on `(byte&2)==2 || byte==0xFF`
  and steps `+3` to `0xFE`; `0x800857E8` tests the break byte for `0xFF`.
- Single-run arm `0x80085978..0x800859D0`: coord reset when `coord >= position`,
  count from `+0xC1C`, aux from `+0xC1A`.
- Split arm `0x800857F4..0x800859D4`: separator count in `r7`, `r24` =
  count-separators, first/second/third loops at `0x800858AC`, `0x800858EC`,
  `0x8008593C` with reset to `position`/`end` exactly as the body writes.

## `bg_tile_run_fill_wide` - CORRECT (`0x800859F0..0x80085E30`)

- Pass 1 `0x80085A50..0x80085AD0`: `0xFE` bumps `table[g*3+1]=run` and
  `table[g*3+2]++`; non-command steps `+3`; `0x84`/`0x85` set group 1/2 and
  zero the two words; `0x80085AE4..0x80085B18` set the three base pointers only
  when the matching count is `>0`.
- Pass 2 `0x80085B30..0x80085BBC` mirrors it (`run<count` guard on the table
  write, group base write on the command byte).
- Jump table `0x80310398` (mode `0x80..0x93`): bodies at `0x80085BE8` (A),
  `0x80085C2C` (B), `0x80085C78` (C), `0x80085CBC` (D), `0x80085D08` (A),
  `0x80085D4C` (C), `0x80085D90` (C), `0x80085DD4` (A) = the four Rust arms.

## `bg_unit_tile_pick_four` - CORRECT (`0x80086D10..0x80086EB8`)

- `0x80086D54..0x80086D7C` up, `0x80086D80..0x80086DB8` down, `0x80086DBC..
  0x80086DF4` left, `0x80086DF8..0x80086E30` right: `x` is `lhz 0xC0C`, `y` is
  `lhz 0xC0E`; halves at `r1+8/+0xA/+0xC/+0xE`.
- Base `0x80086E34..0x80086E54` (2 -> `0x100`, 3 -> `0x200`), random
  `0x80086E68` + `lhzx` table, then the four `cmpl` retries at
  `0x80086E84..0x80086EA0` (vertical high/low, horizontal high/low).

## `stage_camera_defaults` - CORRECT (`0x80089ED0..0x8008A004`)

- Extent `0x80089EE4..0x80089F10` = `(|A|+|B|)*scale`, stored `r13-0x5860`.
- One-shot block `0x80089F18..0x80089FE8`: 12 stores at
  `+0x00 0x4E604E80`, `+0x04 0xFFFF0000`, `+0x0C/+0x18/+0x30/+0x34/+0x38 =
  scale`, `+0x10/+0x1C/+0x20 = r2-0x70E4`, `+0x14 = r2-0x70E0`,
  `+0x3C = r2-0x70DC`; `stb 1, r13-0x5858`. All constants match
  `W_STAGE_CAMERA_A/B/C`.

## `stage_render_mode_a` - CORRECT (`0x8008B830..0x8008B9F4`)

- All 23 calls match `0x8008B838..0x8008B9E0`: the `0x801C6AF0` words
  `4,0,0,0,0,0,2`, `0x801C82F0(0,F,F,F,2)`, `0x801C8330(0,7,7,7,1)`,
  `0x801C8920` with `f1..f4 = r2-0x70D8` and `r4 = &0`, and
  `0x801C8430(1,&0xFFFFFF40)` (`0x8008B9B8..0x8008B9E0`).

## `stage_render_mode_b` - CORRECT (`0x8008BA00..0x8008BBC4`)

- Same sequence with the documented differences: `0x8008BA2C r6=1` in
  `0x801C6AF0`, `0x8008BAA4 r7=0xF` in `0x801C82F0`,
  `0x8008BAD8 r7=5` in `0x801C8330`, and `0x8008BB8C..0x8008BBA4` builds
  `0x000000FF` for `0x801C8430`.

## `bg_unit_effect_spawn_b` - CORRECT (`0x80088030..0x800880FC`)

- `0x80088038..0x80088084`: `y = record[+4] - r2-0x7140`,
  `x = record[0] + r2-0x7144`, `z = r2-0x7148`; word
  `0x8008807C rlwimi` = `(tail<<8)|head`.
- `0x80088088..0x800880A0`: `extsb` index, `0x80060690(10,index)` when >= 0,
  clamp to 0 when negative; `0x800880A4..0x800880B4`
  `0x800925F0(root, &position, packed, index)`.
- `0x800880B8..0x800880E0`: `0x8006A4B0(&effect,&position)` and
  `0x80198C30(manager,0x274,&effect,0)` only when `skip_effect == 0`.

## `bg_unit_contains_point` - CORRECT (`0x80080670..0x80080874`)

- Circle `0x800806AC..0x80080708`: offset vector `(cx-px, cy-py, -pz)`,
  `0x801C14C0`, then `distance <= object[0x90]` (`mfcr`/`rlwinm 3,31,31`
  extracts CR0.EQ after `cror 2,0,2`).
- Rect `0x80080724..0x80080770`: `y <= +0x64`, `+0x74 <= y`,
  `x <= base+0x70`, `base+0x60 <= x`.
- Rotated `0x8008077C..0x80080850`: `neg r0` of the `lha` angle, `0x8016EE30`,
  `(dx,dy,dz)` to `0x801C0BD0` at `0x800807D0..0x800807E0`, `0x801C0540`,
  `0x8016F130`, then the four `local[0]/[1]` bounds. The `base + f32` sums are
  `fadds`, but every caller passes the f32-valued `r2-0x7440` zero, so the
  double-add-then-`f32` form is exact.

## `stage_block_model_dispatch` + `polygon_node` - CORRECT (`0x8008BBD0..0x8008BE5C`, `0x8008BCF0`)

- Gate `0x8008BBE4 lbz 0xD0 != 0x7F`; descriptor `0x80308FD8`
  (`lis 0x8030`/`addi -0x7028`), vtable slot `+8`; `has_interface` from
  `r3 != 0`; `state == 0` early return at `0x8008BC5C`.
- object slot `0x8008BC64..0x8008BC88`, base from `[object+0x48]`,
  mode `[state+8]`, `0x802DF098(base,"block_",6)` (string `r13-0x7C80` =
  `0x80427A00`), the `MH/SMH/LH/SLH` cascade at `0x8008BCDC..0x8008BDE4`,
  the two `polygon3` arms, and `polygon_node`'s variant pick at
  `0x8008BCF0..0x8008BD28` (flag `|= 2`).
- Setter `0x8008BDE8..0x8008BE0C` = vtable `+0xC` with `(this,6,0,&{12})`;
  the `rlwinm 0,31,29` at `0x8008BE1C` is MB>ME and clears only bit 1
  (`& 0xFFFFFFFD`), matching the body; `changed` then
  `0x801C8640(0,0,1,2,3)`.

## `fn_800cb740` / `fn_800cb760` / `fn_800cb780` - CORRECT

- `0x800CB740`: `f1=r2-0x6738`, `r8=r6`, `r6=4`, `r7=-1`, tail `b
  0x800CB670`. `0x800CB760`: same with `r6=8` and `f1=r2-0x670C`. The body
  forwards the incoming `r6` into the `texture` (r8) slot, matching.
- `0x800CB780`: `r8=r6`, `f1=r2-0x6738`, `r6=-1`, `r7=0x89`, `bl
  0x800CB670`; success path `0x800CB7B8..0x800CB7C0` writes byte `+0x14=1` and
  returns 1. The body's `in_frame` wrapper does not change registers.

## `fn_800bfaa0` - CORRECT (`0x800BFAA0..0x800BFB04`)

- `0x800BFAB0 mr r31,r6` / `0x800BFAB4 mr r6,r7`: the first callee
  `0x800BEF00` gets `(a1,a2,a3,a5)`; the second `0x800BF3F0` gets
  `(a1,a2,a3,a4)` as restored at `0x800BFAD4..0x800BFAE4`. Body matches.

## `fn_8007bba0` - CORRECT (`0x8007BBA0..0x8007BBE0`)

- `0x8007BBA8..0x8007BBC8`: `value = record[8]+64.0` (`fadds`), snap to
  `scene+0x8FE94 - 6.0` when `(value-base) < -6.0`; tail
  `0x8007BBCC..0x8007BBDC` returns `min(value, scene+0x90038)`.

## `fn_8007bbf0` - CORRECT (`0x8007BBF0..0x8007BC3C`)

- `0x8007BBF0..0x8007BC14`: `value = record[0xC] + (scene[0x44]-32.0)`; snap
  to `6.0+scene+0x8FE94` when `(value-base) > 6.0`; tail
  `0x8007BC24..0x8007BC38` returns `max(value, scene[0x44]+scene+0x9003C)`.

## `fn_800bf7d0` - CORRECT (`0x800BF7D0..0x800BF958`)

- Same gates as `fn_800bea00`: `0x800BF7E4..0x800BF814` (`cntlzw` of
  `columns^2`/`rows^2`, sign bits), the row-1 enable substitution at
  `0x800BF81C..0x800BF828`, the `column==1`/sign test at
  `0x800BF838..0x800BF844`; twelve-word copy to `r1+0x38` and
  `0x800BE880(cursor,r1+0x38)`; `+0x228C` branch copies to `r1+8` and calls
  `0x800BF6E0(this,r1+8,columns,rows)` at `0x800BF8DC..0x800BF94C`.

## `fn_800ca5c0` - CORRECT (`0x800CA5C0..0x800CA78C`)

- `0x800CA5E8..0x800CA604`: `+0x153 == variant` and
  `+0x770 not in {0,1}` early returns; `0x800CA608..0x800CA628` stores the
  byte and picks the pitch `0.0/1.0/2.0` (`r2-0x6748/-0x6744/-0x6740`).
- Three pairs: `0x8023A200(this+0x20C, name)` at `0x800CA62C/68C/710`,
  `0x80166BD0` at `0x800CA650/6C4/734` (`+0x4A8` group for the first,
  `vtable+0x28` for the second, `+0x828` record for the third),
  `0x80166F10` with `0.0`, `0x80166EF0` with the pitch, then the
  `+0x18` virtual calls. The unused pitch compare is correctly dropped.

## `fn_800b7290` - FIXED (`0x800B7290..0x800B7508`)

- `0x800B72D0..0x800B72E4` first call: `r4 = extsh(lha record+0xA)`, `r5=0x250`;
  `0x800B7318 lha r4,0x18` is the angle. The clamp at `0x800B7334..0x800B7390`
  is two-sided: negative angle negates `this+0x234` before `fmuls` by
  `r2-0x53A4`, positive angle does not; both compare `angle` with
  `extsh(fctiwz)`, choosing the limit only when `angle < limit` (negative) or
  `angle > limit` (positive). **Fixed** from the pointer-low comparison plus
  single negative limit.
- `0x800B73C0..0x800B73E0`: `+0x276 = -base` when `[owner+0x348]==1`
  (`r4 - 2*r4`); `0x800B73E4..0x800B7400` saves `+0x275` to `+0x274`, probes
  `(this+0x80, 20.0+this+0x84, side)` at `0x800B7410`, else `0x800B75560`.
  `0x800B7450..0x800B74EC`: changed && `height < 0` -> position
  `(this+0x80, height, r2-0x6A7C)`, motion `(r2-0x6A98)*3`,
  `0x800929F0(root,pos,(side<<16)|6,-1,motion)`, `0x8006A4B0` +
  `0x80198C30(manager,0x283,...)`, `0x80078410(x,height,camera,6)`.

---

## Not decoded (out of this lane's budget)

`bg_scene_edge_snap`, `stage_effect_screen_matrix`, `fn_80078860`,
`fn_800c9680`, `fn_800cab30`, `fn_800c9680`, `fn_800b7290` siblings,
`fn_800883e0`, `fn_8008a090`, `fn_800bef00`, `fn_800a37f0`, `fn_80081960`,
`fn_80082be0`, `fn_80082ed0`, `fn_80083fc0`, `fn_800bf7d0`'s callers,
`fn_800963b0`, `fn_8009...`, `fn_800ca...` (the `0x800C9xxx` bucket), and the
remaining `fn_8007xxxx` medium bodies.

## Verify
```
cargo check --lib   # exit 0, 0 errors, 24 warnings
```
Other lanes' uncommitted edits (`framework/*`, `menus/*`, `resource/registry.rs`,
`world_map/*`) were present and are not mine; they do not change the count.
