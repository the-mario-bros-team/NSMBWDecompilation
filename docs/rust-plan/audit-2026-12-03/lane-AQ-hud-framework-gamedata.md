# Lane AQ - hud / framework / game_data audit (continuation of L, T, AI)

Scope: remaining `# Confidence: medium`/`low` bodies in `src/hud/`,
`src/framework/` and `src/game_data/`, chosen for risk (NW4R layout/DVD/GX
helpers, save/NAND, reset/save managers, effect managers, float widths and
virtual calls).  Bodies already settled by lanes L, T and AI were not re-audited.

Listing source: `work/dol/main.elf` for `0x800..0x802`; `0x806..0x807` bodies
from `work/rels/elf/d_basesNP.elf`.  Every listing decoded with `STOP=0` over
the whole function.  Baseline for each body was the shipped PowerPC, not the
doc note.

Result: **3 FIXED**, 48 CORRECT, 0 UNSURE.  (The CORRECT list is numbered
1..49; entry 20 is a cross-reference to the FIXED `save_read` and is not
double-counted.)  `cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### 0x800B55F0 - `fn_800b55f0` - src/framework/game_com.rs

Verdict: FIXED (two listing-proven differences).

1. Wrong float argument to the wrap helper.
   - `0x800B55F8 lfs f1,0x0(r3)` loads `point[0]`; `0x800B5604 fadds
     f4,f1,f3` only writes `f4`; `0x800B561C fsubs f3,f4,f3` turns `f3` into
     the summed x.  `f1` is never rewritten, so the `0x80082240` call at
     `0x800B5638` receives **`point[0]`**, not the sum.
   - The Rust passed `sum_x`.  Changed to
     `bg_scene_wrap_x(read_f32(point), scene)`.
2. Wrong f32 association for `z`.
   - `0x800B5624 fadds f2,f2,f0` adds `point.y + rect.y` first;
     `0x800B5630 fadds f0,f0,f2` then adds `rect.h`; only then
     `0x800B566C fsubs f4,f4,f6` subtracts `scene+0x3C`.
   - The Rust evaluated `rect.h + point.y + rect.y` left-to-right.  Changed
     the grouping to `(rect.h + (point.y + rect.y)) - origin`.

The rest of the body matches: `0x800B563C..0x800B5690` clamps
(`fcmpo` + `bc 12,0`/`bc 4,1`), `0x800B569C..0x800B56B4` the z clamps and
`0x800B56C4` the return.

### 0x800C9B50 - `fn_800c9b50` - src/framework/lyt_text_box.rs

Verdict: FIXED.

`0x800C9BAC..0x800C9BE0` calls `0x802AC460(this)`, then
`0x800C9BE4 rlwinm rc r0,r3,0,16,31` masks the result to its **low 16 bits**
before `0x800C9BE8 bc 12,2` decides whether to call `0x800C9B00`.  The Rust
tested the full `u32`.  Changed the condition to
`(call1(..) & 0xFFFF) != 0`.

The rest of the body was checked and matches: `0x800C9BA8..0x800C9BF0`
(open/id/store), `0x800C9BF4..0x800C9C20` (`0x802D7860` + `0x800C9E80`),
`0x800C9C24..0x800C9C58` (GQR3 unsigned `0x43300000` id conversion),
`0x800C9C5C..0x800C9C90` (signed vtable `+0xC` width via `xoris`),
`0x800C9C94..0x800C9CC0` (restore + `0x802AF240` passes),
`0x800C9CFC..0x800C9DB0` (fit test, `fdivs`, shrink store) and
`0x800C9DB0..0x800C9DB8` (release `0x802307E0`).

### 0x800CF110 - `save_read` - src/game_data/nand_thread.rs

Verdict: FIXED.

In the decode-error path, the close result is tested and returned with
**inverted polarity** in the Rust:
- `0x800CF20C bl 0x801D9F60` (close), `0x800CF214` stores its result,
  `0x800CF228 rlwinm rc` computes `cntlzw(state)>>5` (1 when `state == 0`),
  `0x800CF22C bc 12,2` branches on `EQ` (i.e. `state != 0`) to
  `0x800CF238 li r3,1`, and only the `state == 0` fall-through reaches
  `0x800CF230 li r3,2`.
- The Rust returned `2` when `state != 0`.  Changed the test to
  `if state == 0 { return 2; }` then `return 1`.

The rest of the body matches: `0x800CF12C..0x800CF160` open/gate,
`0x800CF160..0x800CF1BC` read/gate/close, `0x800CF1C4..0x800CF1F8`
decode + state fold and `0x800CF240..0x800CF270` close/banner.

## CORRECT

Framework:

1. `0x800C8E40` `fn_800c8e40` src/framework/lyt_base.rs - 0x800C8E70-78 loops
   `W59_NODE_FIND_B` (`0x800073D0`); 0x800C8E88 bound.
2. `0x800C8EB0` `fn_800c8eb0` src/framework/lyt_base.rs - 0x800C8EE4 calls the
   0x800C8A90 thunk, whose 0x800C8A90 word is `b 0x80007320` (W59_NODE_FIND_A).
3. `0x800C8F20` `fn_800c8f20` src/framework/lyt_base.rs - 0x800C8F48 kind,
   0x800C8F58-60 src/owner, 0x800C8F64-78 effect args `(child,kind,mode,slot,0)`.
4. `0x800C9560` `fn_800c9560` src/framework/lyt_base.rs - 0x800C958C flag,
   0x800C95A0 channel, 0x800C95A4-5B8 at-limit/step/apply, 0x800C95C0-5D4
   record `+0x28`, 0x800C95D8 offset.
5. `0x800C9930` `fn_800c9930` src/framework/lyt_base.rs - 0x800C994C count,
   0x800C996C finish test, 0x800C9994-99A0 channel delete, 0x800C99AC-99C4
   descriptor delete/free, 0x800C99D8 accessor done.
6. `0x800C90F0` `fn_800c90f0` src/framework/lyt_base.rs - 0x800C9104 size,
   0x800C9118 alloc, 0x800C9120-38 array-new args, 0x800C913C-54 stores,
   0x800C915C-78 bind loop.
7. `0x80088FD0` `stage_aux_object_destroy` src/framework/m3d.rs - 0x80088FE4
   saves size, 0x80088FF4-FFC vtable, 0x80089004 test, 0x80089010 free.
   Note: the original's `r4` at the free is the vtable word (`0x80310A78`),
   but `0x802B9280` starts `li r4,0`, so the Rust's size argument is inert.
8. `0x800892F0` `stage_capture_setup` src/framework/capture_mng.rs -
   0x8008932C-3C allocator args, 0x8008934C special, 0x800894D8-4E8 and
   0x8008951C-538 spawns, 0x80089544-578 colour bytes, 0x800895A4-B0 block
   init, 0x800895DC-600 capture vtables, 0x80089610-58 setup calls,
   0x8008965C-78 texture, 0x80089708-90 DOF arms, 0x80089794-CC kind-0 arm,
   0x800897D0-8 vtable wrapper, 0x80089820-7C effect loop, 0x80089884-98
   buffers, 0x800898D4-928 letterbox, 0x8008992C-9A50 special block,
   0x800899A0-BC resource init, 0x80089A38-94 spawns, 0x80089A98-C8 colour
   and `+0x94` flag.
9. `0x800B6460` `fn_800b6460` src/framework/graph.rs - 0x800B6484/88 call0s,
   0x800B648C-94 `(a2,0x100000)`, 0x800B6498-A0 `(a3,0x300000)`,
   0x800B64A4-B0 `(4,a1,4)`, 0x800B64B4-BC handle guard.
10. `0x80107460` `fn_80107460` src/framework/dvd_err.rs - 0x80107480 manager
    gate, 0x8010748C-4A0 stack setup, 0x801074E8-510 quad/colour,
    0x80107524-64 state/column table, 0x801075A4-B8 text init,
    0x801075C4-F4 colour and `0x80106FA0(24,-24)`, 0x80107608-30 two
    measurements, 0x80107634-5C setter, 0x8010766C-80 draw/reset.
11. `0x801076B0` `fn_801076b0` src/framework/dvd_err.rs - 0x801076C8 state,
    0x801076DC-F0 busy set, 0x801076FC-18 flag/object vcall, 0x8010771C-48
    first arm, 0x80107750-64 latch arm, 0x80107768-78 idle clear, 0x8010777C-98
    controller test, 0x801077A0-B8 counter/threshold, 0x801077BC-28 event.
12. `0x80176410` `fn_80176410` src/framework/homebutton.rs - 0x80176440-80
    gauge conversion, 0x80176498-B8 widget update, 0x801764D4-540 ten-slot
    table walk, 0x80176548-60 activation.
13. `0x80176740` `fn_80176740` src/framework/homebutton.rs - 0x80176780-88
    slot test, 0x8017679C-C8 `N_Trans`, 0x801767D0-2C state `0x11`,
    0x80176898-8F4 state `0x10`, 0x80176940-88 battery panes, 0x8017698C-90
    gauge clear.
14. `0x801786B0` `fn_801786b0` src/framework/homebutton.rs - 0x801786C4 state
    stride, 0x801786E8-724 visibility bit, 0x80178764-70 threshold,
    0x80178788-D4 state `0x15`, 0x80178810-5C state `0x11`, 0x80178878-98
    `+0x7C` and widget.
15. `0x801788C0` `fn_801788c0` src/framework/homebutton.rs - 0x801788DC-F4
    owner vcall, 0x80178900-30 four owners, 0x80178934-48 `(used<<8)-used`
    (the `rlwinm`/`subf` pair is exactly `wrapping_mul(0xFF)`), 0x80178950-90
    colour, 0x80178994-AC GX, 0x801789B0-F8 FIFO.
16. `0x801097F0` `fn_801097f0` src/framework/hbm.rs - 0x80109800-10 fade gate,
    0x80109814-30 alpha, 0x80109834-58 record, 0x8010985C-78 field stores,
    0x8010987C-9C region pair, 0x8010989C-CC rect, 0x801098D0-E0 descriptor,
    0x801098E4-96 transform, 0x8010991C-30 submit.

game_data:

17. `0x801080F0` `fn_801080f0` src/game_data/reset.rs - 0x80108104 call,
    0x80108108-0C child at `+4`, slot `+0x18`.
18. `0x80108130` `fn_80108130` src/game_data/reset.rs - 0x80108130-40 child
    vtable slot `+0x1C`.
19. `0x80108180` `fn_80108180` src/game_data/reset.rs - 0x8010818C-AC `+0x2F`
    gate, 0x801081B8-C8 `+0x1D0 != 2`, 0x801081D4-E4 `r13-0x5640` call,
    0x801081F0-FC `+0x3D`.
20. `0x800CF110` `save_read` - see FIXED; rest of body listed there.

game_com / HUD:

21. `0x800B4FB0` `fn_800b4fb0` src/framework/game_com.rs - 0x800B4FB4 mode bit
    `0x10`, 0x800B4FC0-E0 clamps, 0x800B4FFC bit `0x40`, 0x800B5008-1C
    table/store.
22. `0x800B5040` `fn_800b5040` src/framework/game_com.rs - 0x800B5044 mode
    bit, 0x800B508C bit `0x40`, 0x800B50A4-B8 and 0x800B50CC-E0 `1/3` test
    and decrement.
23. `0x800B53A0` `fn_800b53a0` src/framework/game_com.rs - 0x800B53A0-AC
    manager/slot, 0x800B53B0-B8 `+0x10` priority, 0x800B53C0-F8 vtable `+0x20`.
24. `0x800B3000` `fn_800b3000` src/framework/game_com.rs - 0x800B3040-6C
    `sth`+GQR3 unsigned angle, 0x800B3070-8C four `fmuls` and stores.
25. `0x800B33D0` `fn_800b33d0` src/framework/game_com.rs - 0x800B33F0-F8 x
    divisor, 0x800B33FC-18 subtracts, 0x800B341C-24 wide flag, 0x800B3428-94
    y divisors, 0x800B3494-A8 final divisions.
26. `0x800B3600` `fn_800b3600` src/framework/game_com.rs - 0x800B3620 kind
    table, 0x800B362C-8C four record pairs, 0x800B3690-CC slot/kind gates,
    0x800B36EC-F8 stores, 0x800B3704-0C three-argument start.
27. `0x800B3E50` `fn_800b3e50` src/framework/game_com.rs - 0x800B3E6C bound,
    0x800B3E7C-90 descriptors, 0x800B3EBC-CC vtable `+8`, 0x800B3EE0-F8
    iterator, 0x800B3F14-1C submit kind 3.
28. `0x800B50F0` `fn_800b50f0` src/framework/game_com.rs - 0x800B5104-10
    low-byte `==1` test, 0x800B5114-2C word selects/stores.
29. `0x800B54C0` `fn_800b54c0` src/framework/game_com.rs - 0x800B54C8 fill
    gate, 0x800B5530-74 fill, 0x800B559C-C4 shuffle.
30. `0x800B37E0` `fn_800b37e0` src/framework/game_com.rs - 0x800B37FC-04 wide
    flag, 0x800B3808-28, 0x800B382C-58, 0x800B385C-90, 0x800B3894-A8.
31. `0x800CDC70` `fn_800cdc70` src/hud/message.rs - 0x800CDC78-C94
    `padding-1`, 0x800CDCD0-D28 scale groups, 0x800CDD2C-40 digit, 0x800CDD44-64
    space/digit, 0x800CDD84-8C terminator.
32. `0x800CDDB0` `fn_800cddb0` src/hud/message.rs - 0x800CDDC4-D0 forward and
    full-width rewrite.
33. `0x800B1910` `fn_800b1910` src/hud/dfukidashi_info.rs - 0x800B1924-3C
    `+0x239`/`+0x19C` vtable, 0x800B1950-68 `+0x70` reset and `+0xC` vtable
    receiver.
34. `0x800B19C0` `fn_800b19c0` src/hud/dfukidashi_info.rs - 0x800B19D8-EC
    chain, 0x800B19F0-28 id store/`!=0` fold/event.
35. `0x800B1A50` `fn_800b1a50` src/hud/dfukidashi_info.rs - 0x800B1A50-84
    `row*0x1C+column*4`, both tables and three stores.
36. `0x800B1A90` `fn_800b1a90` src/hud/dfukidashi_info.rs - 0x800B1AAC-BC
    lookup, 0x800B1AC0-DF4 fallback, 0x800B1AFC-48 override, 0x800B1B4C-80
    offsets/transform, 0x800B1B84-B0 pane stores.
37. `0x8060E680` `fn_8060e680` src/hud/course_time_up.rs - 0x8060E6A0-B8
    guards/holder, 0x8060E6BC-C8 positive free.
38. `0x80611330` `fn_80611330` src/hud/demo_message.rs - 0x8061133C-58 scene
    gate and `cntlzw>>5`.
39. `0x806114A0` `fn_806114a0` src/hud/demo_message.rs - 0x806114C8-538 state /
    colour constants, 0x80611538-90 two textbox calls and animation,
    0x80611594-C8 label stores/flag.
40. `0x807A9420` `fn_807a9420` src/hud/otasuke_info.rs - 0x807A9454-A4 button
    4/8 arms, 0x807A94AC-CC stores, 0x807A94D0-F0 special vcall,
    0x807A94F4-38 mode gate, 0x807A953C-88 descriptor arms.
41. `0x80640890` `fn_80640890` src/hud/staff_credit_score.rs - 0x806408B4-F8
    archive/layout/animation, 0x80640914-1C pane, 0x80640920-64 text/rows,
    0x80640968 return.
42. `0x8061B450` `fn_8061b450` src/hud/game_over.rs - 0x8061B464-88 gates,
    0x8061B48C-A8 wrapper/reset/layout/teardown.
43. `0x8061B790` `fn_8061b790` src/hud/game_over.rs - 0x8061B7A8-14 reset and
    `+0x378`.
44. `0x80646180` `fn_80646180` src/hud/time_up.rs - 0x806461B0-D8 four panes,
    0x806461E0-200 flag/transition.
45. `0x8060C000` `fn_8060c000` src/hud/course_clear.rs - 0x8060C01C-30 base
    ctor/vtable, 0x8060C034-40 interface, 0x8060C058-6C five words, 0x8060C070-90
    record clears, 0x8060C09C-B8 ctor args, 0x8060C0B8-C8 final vtable.
46. `0x80600200` `fn_80600200` src/hud/character_change_indicator.rs -
    0x80600208-1C alloc `0x250` + constructor.
47. `0x807A98A0` `fn_807a98a0` src/hud/otasuke_info.rs - 0x807A98B8-C4 layout
    gate, 0x807A98C8-F8 flag/pane/transition, 0x807A9904-08 value from
    `0x8042A2C8`, 0x807A9918-28 value from `0x8042A328`, 0x807A992C-3C mode 4.
48. `0x807A9960` `fn_807a9960` src/hud/otasuke_info.rs - 0x807A9960-6C byte
    clear at `0x80429FE0` (the doc's "word" is a byte store in the listing).
49. `0x800CDA70` `fn_800cda70` src/hud/message.rs - 0x800CDA84 slot ctor,
    0x800CDA8C-94 `+0x14`/`+0x18` clears.

## UNSURE

None.

## Notes

- The `rlwinm r3,r4,8,0,23` + `subf` pair in `fn_801788c0` looks like a masked
  multiply, but algebraically it is `(used * 255) mod 2^32` for every `u32`
  (`((used mod 2^24)<<8) - used`), so the existing `wrapping_mul(0xFF)` is
  exact and was left alone.
- `0x80088FD0`'s free call has a different `r4` from the Rust, but `0x802B9280`
  begins `li r4,0`, so no behaviour changes; left as-is.
