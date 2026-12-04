# Lane L - hud / framework / game_data audit

Scope: `# Confidence: medium` bodies in `src/hud/`, `src/framework/` and
`src/game_data/`, chosen for risk (HUD managers, NW4R/DVD/GX helpers,
save/key state).  Listing source: `work/dol/main.elf` except the `0x806...`
bodies, which are in `work/rels/elf/d_basesNP.elf`.

Result: **2 FIXED**, 49 CORRECT, 0 UNSURE.
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### 0x8060EA50 - `fn_8060ea50` - src/hud/course_time_up.rs

Verdict: FIXED.

`0x8060EA60 lfs f0,0x69f4(0x807c)` loads the **float value** at
`0x807C69F4` (the REL bytes there are `00000000`, i.e. `0.0f`);
`0x8060EAF0 stfs f0,0x10(r1)` stores its bits as `record[2]`.  The Rust wrote
`crate::platform::rel(0x807C_69F4)`, i.e. the address `0x807C69F4` as a word.
Changed to `platform::read_u32(crate::platform::rel(0x807C_69F4))`.
The other record fields were checked: `0x8060EA80..0x8060EA8C` (model
`+0x90`/`+0xA0`), `0x8060EA90..0x8060EAB4` (the ten `+0x84..+0xB0` words),
`0x8060EAC0..0x8060EAE4` (stores), `0x8060EB18..0x8060EB20` (interface call).

### 0x800B6274 - `fn_800b6250` - src/game_data/game_key_core.rs

Verdict: FIXED.

`0x800B6274 rlwinm r0,r0,3,31,31` (SH=3, MB=31, ME=31) moves source bit 28
into the result LSB; it is the `(state[+0x64] >> 28) & 1` idiom.  The Rust used
`>> 0x1d` (bit 29).  Changed to `>> 0x1c`, matching the same bit 28 that
`fn_800b5c60` tests with `0x1000_0000` (`0x800B5CFC rlwinm rc r0,r0,0,3,3`).
The rest of the body was checked and is correct: `0x800B625C..0x800B6268`
state lookup, `0x800B6280..0x800B629C` countdown arm, `0x800B62A0..0x800B62E8`
abs/dx test, `0x800B62EC..0x800B6328` settled arm, `0x800B632C..0x800B6350`
step arm, `0x800B6354..0x800B638C` quadrant compare (`bc 4,1` = branch on
`<=`, so the Rust `dz <= dx || dz <= dy` is correct).

## CORRECT

Framework:

1. `0x80270060` `fn_80270060` src/framework/nw4r.rs - `0x80270078` manager,
   `0x80270084` start, `0x80270098` length, `0x8027009C` store, `0x802700B8`
   flush, `0x802700BC` cursor rewind, `0x802700C4` unlock.
2. `0x80270A10` `fn_80270a10` src/framework/nw4r.rs - `0x80270A28` irq
   disable, `0x80270A34` alarm user-data read, `0x80270A3C` restore.
3. `0x80270B80` `fn_80270b80` src/framework/nw4r.rs - `0x80270BA8` time base,
   `0x80270BB4` bus clock, reciprocal sequence `0x80270BC4..0x80270BF8`,
   `0x80270BD4`/`0x80270BDC` pass `now` high/low, `0x80270BFC` call.
4. `0x8008A5E0` `stage_block_bind_pair` src/framework/setup_gx.rs -
   `0x8008A5F4..0x8008A62C` argument binding and `0x8016A2A0` call,
   `0x8008A630`/`0x8008A650` signed selector tests, `0x8008A64C`/`0x8008A66C`
   word stores.
5. `0x80014380` `fn_80014380` src/framework/gx_state_save.rs - masks
   `0x8001438C..0x80014440`, SDA bytes `0x80014414..0x80014450`
   (`0x804248CC`), OR `0x80014454`.
6. `0x80014480` `fn_80014480` src/framework/gx_state_save.rs - reload/test
   sequence, six `lfs` `0x800144F4..0x80014508`, boolean folds
   `0x8001453C/5C/7C`, flag clear `0x80014590`.
7. `0x8000D190` `fn_8000d190` src/framework/d3d.rs - cast
   `0x8000D1B8..0x8000D1F0`, iterator/element/write
   `0x8000D20C..0x8000D234`.
8. `0x8000D0A0` `fn_8000d0a0` src/framework/d3d.rs - `0x8000D0A0 mulli
   0x3390`, `0x8000D0B0 mulli 0xC`, `0x8000D0BC..0x8000D0C4 stfs`; raw-word
   copy is bit-identical.
9. `0x8000D7E0` `fn_8000d7e0` src/framework/d3d.rs - `0x8000D7F4/D7F8`
   zero stores, `0x8000D7FC` word copy, `0x8000D808` call with the `8.0f`
   loaded at `0x8000D7F0`, `r5..r7` untouched.
10. `0x8008F170` `ddyl_slot_delete` src/framework/dvd.rs -
    `0x8008F178..0x8008F194` null/positive guards and free call.
11. `0x8008F1B0` `ddyl_slot_acquire` src/framework/dvd.rs -
    `0x8008F1D4..0x8008F1E4` cached value, `0x8008F1F4` heap test,
    `0x8008F214..0x8008F224` loader args, `0x8008F240..0x8008F260` field moves
    and release, `0x8008F264` callback `(name, this+0xC)`.
12. `0x8010AD00` `fn_8010ad00` src/framework/nitro.rs - `0x8010AD3C` source
    address `x+y*0x800`, `0x8010ADB8`/`0x8010ADDC`/`0x8010AE08` seed the
    `32` double, `0x8010ADEC..0x8010AE7C` the sixteen `stfs`,
    `0x8010ADE8`/`0x8010ADFC` the two `fctiwz`, `0x8010AE84` scissor,
    `0x8010AEB0..0x8010AEC8` tile address.

HUD:

13. `0x8010B1F0` `fn_8010b1f0` src/hud/goal_manager.rs - `0x8010B1FC lwzu
    +0x74`, `0x8010B200` slot `+0x10`.
14. `0x8010B2C0` `fn_8010b2c0` src/hud/goal_manager.rs - `0x8010B2E0` state,
    `0x8010B2EC..0x8010B2FC` loop test, `0x8010B30C..0x8010B320` owner/timeout,
    `0x8010B324..0x8010B330` event.
15. `0x8010B370` `fn_8010b370` src/hud/goal_manager.rs - `0x8010B390..0x8010B3AC`
    mirrored test, `0x8010B3BC..0x8010B3D4` event.
16. `0x8010B420` `fn_8010b420` src/hud/goal_manager.rs - `0x8010B444` skip
    index 1, `0x8010B454` query, `0x8010B464` non-zero exit, `0x8010B474`
    exhaust flag, `0x8010B47C` transition.
17. `0x8010B570` `fn_8010b570` src/hud/goal_manager.rs - `0x8010B584..0x8010B590`
    owner `+0x376`, `0x8010B594..0x8010B5C0` reset/flag/event.
18. `0x8010B5F0` `fn_8010b5f0` src/hud/goal_manager.rs - `0x8010B60C..0x8010B62C`
    mode 3/1, `0x8010B630..0x8010B674` four pane binds.
19. `0x80015210` `fn_80015210` src/hud/small_score.rs - `0x80015228..0x800152B0`
    table A, `0x800152B0..0x80015338` table B, `0x80015338..0x80015390`
    two pointer-argument slot calls.
20. `0x800153B0` `fn_800153b0` src/hud/small_score.rs - `0x800153C8..0x80015450`
    table, `0x80015454..0x80015464` slot `+0x68`, `0x80015468..0x800154C4`
    four signed halfword stores (bytes are zero-extended first).
21. `0x800156B0` `fn_800156b0` src/hud/small_score.rs - `0x800156F4` loads
    `+0x1C8` into f0 and `0x8001571C` stores it to local `+0x14`, so the Rust
    `local_1c = this[+0x1C8]` is right; `0x80015704 lhz`, `0x80015708..0x80015734`
    the 2^52 conversion and `0.5 *`, `0x80015750..0x80015760` stores.
22. `0x80015C10` `fn_80015c10` src/hud/small_score.rs - `0x80015C24..0x80015C2C`
    visibility guard, `0x80015C34..0x80015C44` step test, `0x80015C50..0x80015C64`
    step add/sub, `0x80015C68..0x80015C90` point build and clamp,
    `0x80015C94` projection, `0x80015CA4..0x80015CC8` stores.
23. `0x8010CEF0` `fn_8010cef0` src/hud/small_score_manager.rs - `0x8010CF04..0x8010CF14`
    record `index*0x224+0x148`, `0x8010CF18..0x8010CF20` low-byte test,
    `0x8010CF70..0x8010CF88` cursor advance/wrap `>=30`.
24. `0x8061B630` `fn_8061b630` (d_basesNP) src/hud/game_over.rs -
    `0x8061B648..0x8061B664` the `cntlzw(r-1)>>5` is `count==1`,
    `0x8061B66C..0x8061B684` wrapper slot `+0x18`.
25. `0x8061B6D0` `fn_8061b6d0` (d_basesNP) src/hud/game_over.rs -
    `0x8061B6E8..0x8061B704` reset call and pane bit 0 set.
26. `0x8060E5E0` `fn_8060e5e0` (d_basesNP) src/hud/course_time_up.rs -
    `0x8060E5E8..0x8060E604` null/positive guards and free.
27. `0x8060E620` `fn_8060e620` (d_basesNP) src/hud/course_time_up.rs -
    `0x8060E628..0x8060E660` sub-object `+0x18` teardown then free.
28. `0x8060E900` `fn_8060e900` (d_basesNP) src/hud/course_time_up.rs -
    `0x8060E90C..0x8060E940` scene/controller/flag gates and
    `cntlzw(fn_80600510())>>5`.
29. `0x80635B10` `fn_80635b10` (d_basesNP) src/hud/otehon_clear.rs -
    `0x80635B28..0x80635B34` owner gate, `0x80635B48..0x80635B70` two mask
    probes, `0x80635B88..0x80635BE4` view query/flag/event.
30. `0x80635D00` `fn_80635d00` (d_basesNP) src/hud/otehon_clear.rs -
    `0x80635D18..0x80635D74` probes, `0x80635D9C..0x80635DFC` `+0xB0`/`+0xB9`
    gate and event.
31. `0x800B1EB0` `fn_800b1eb0` src/hud/dfukidashi_info.rs - `0x800B1EF4`/`0x800B1F1C`
    f0=`+0x1EC` local, `0x800B1F04 lhz`, `0x800B1F20` conversion,
    `0x800B1F34` multiply, `0x800B1F50..0x800B1F60` stores.
32. `0x80645C80` `fn_80645c80` (d_basesNP) src/hud/time_up.rs -
    `0x80645C98..0x80645D18` base ctor, vtable stores, interface wrapper, flags.
33. `0x80645F90` `fn_80645f90` (d_basesNP) src/hud/time_up.rs -
    `0x80645FB4..0x80646034` archive/layout/animation/pane sequence.
34. `0x80646050` `fn_80646050` (d_basesNP) src/hud/time_up.rs -
    `0x8064605C..0x80646078` gates and `cntlzw>>5`.

game_data:

35. `0x800B5C60` `fn_800b5c60` src/game_data/game_key_core.rs - twelve copy
    pairs `0x800B5C7C..0x800B5CE0`; state arm `0x800B5CEC..0x800B5D80` incl.
    bit 28 `0x800B5CFC`; static arm `0x800B5D84..0x800B5E64`; press masks
    `0x800B5EA4..0x800B5ED4`; mode swap `0x800B5ED8..0x800B5EFC`; four input
    bits `0x800B5F18..0x800B5FE0` (ctr=2, bits 0..3); magnitude/sqrt
    `0x800B5FEC..0x800B6028` (`0x802E8868` is a `b 0x802E8620` thunk); tail
    `0x800B602C..0x800B6068`.
36. `0x800B63A0` `fn_800b63a0` src/game_data/game_key_core.rs - `0x800B63C0..0x800B644C`
    descriptor mode, row `+0x1C` translate, mask and sign fold.
37. `0x800CDAB0` `fn_800cdab0` src/hud/message.rs - `0x800CDAD4..0x800CDB0C`
    child slot `+0x1C`/`+8` with `r4=1`, `ddyl_slot_delete(-1)`, positive-size
    free.
38. `0x800CDBF0` `fn_800cdbf0` src/hud/message.rs - `0x800CDBF8..0x800CDC24`
    allocator `(0x20,parent,4)` and cell ctor.
39. `0x800CF290` `save_read_banner` src/game_data/nand_thread.rs -
    `0x800CF2B4..0x800CF3DC` open/read/build/encode/header/write; the
    error-path call at `0x800CF324` receives the just-compared `0x72A0` result
    in r4 (set at `0x800CF31C`), as modelled.
40. `0x8008E950` `rect_contains_point` src/game_data/cd_file.rs -
    `0x8008E96C..0x8008E9FC` camera wrap, truncations, margins and the
    `(mixed>>1)-(mixed&bottom)` sign expression.
41. `0x80108230` `fn_80108230` src/game_data/reset.rs - `0x80108230..0x80108254`
    mode/stage gates, stage 2 store, tail manager call.
42. `0x80108260` `fn_80108260` src/game_data/reset.rs - `0x80108268..0x801082AC`
    gates, `fn_80108180(this)`, optional `0x800E1DD0`, stage 1 store.
43. `0x801082D0` `fn_801082d0` src/game_data/reset.rs - `0x801082E4..0x80108318`
    three gates, release call, `+0x2D=0`.
44. `0x80108330` `fn_80108330` src/game_data/reset.rs - `0x80108330..0x80108364`
    child slot `+0xC` and `cntlzw>>5`.
45. `0x80108E80` `fn_80108e80` src/game_data/reset.rs - `0x80108E80..0x80108E9C`
    `+0x2F=0` and tail slot `+0x08` with `r4=1`.
46. `0x800C93D0` `fn_800c93d0` src/framework/lyt_base.rs - `0x800C93F8..0x800C9438`
    offset-nonzero arm, `0x800C943C..0x800C9458` zero arm, `0x800C945C..0x800C9468`
    final `+0x14=3`.
47. `0x800C9500` `fn_800c9500` src/framework/lyt_base.rs - `0x800C951C..0x800C953C`
    loop bound `+0x190` and cursor store `+0x194`.
48. `0x8010CEF0` already listed (23); `0x8010CFA0` `fn_8010cfa0`
    src/hud/small_score_manager.rs - `0x8010CFBC..0x8010D030` scan, activate,
    `0.8f`/`1.1f` selection, no cursor bump on success.
49. `0x8060EA50` is the FIXED body (above); `0x8060EB50` `fn_8060eb50`
    (d_basesNP) src/hud/course_time_up.rs - `0x8060EB58..0x8060EBBC`
    `0x50`/override store, `+0x37A=0`, animation and event.
