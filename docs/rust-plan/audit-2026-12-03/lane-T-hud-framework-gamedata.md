# Lane T - hud / framework / game_data audit (continuation of lane L)

Scope: `# Confidence: medium`/`low` bodies in `src/hud/`, `src/framework/` and
`src/game_data/` that lane L did not already settle, prioritising NW4R/DVD/GX
helpers, save/NAND code, effect managers, float widths and virtual calls.
Listing source: `work/dol/main.elf` (all bodies below are `0x800..0x802` / REL
placeholders under `0x806..0x808`; none of the audited bodies needed the REL
ELF). Baseline for every body was decoded with
`STOP=0` over the whole function.

Result: **2 FIXED**, 32 CORRECT, 4 UNSURE.
`cargo check --lib`: 0 errors, 24 warnings (baseline).

## FIXED

### 0x800931F0 - `stage_effect_pool_init` - src/framework/effect_manager.rs

Verdict: FIXED.

`0x800932BC stw r4,0xC(r1)` stores the **second** return word of
`0x800E28A0`; `0x800932CC lfs f0,0xC(r1)` then loads those bits as a float,
`0x800932DC fctiwz f0,f0` truncates to int, and
`0x800932F0 lwz r6,0x14(r1)` / `0x800932F4 rlwinm r6,r6,0,16,31` mask the low
16 bits before the `0x80169290` call at `0x800932F8`.  `platform::call_u64`
packs `r3 << 32 | r4` (src/platform.rs:1003-1008), so the Rust `low` variable
is exactly that `r4` word.  The Rust wrote `low as f32` (an integer-to-float
conversion); the listing is `f32::from_bits(low) as i32`.  Changed to
`(f32::from_bits(low) as i32 as u32) & 0xFFFF`.
The rest of the body matches: `0x8009321C..0x80093234` argument setup,
`0x80093250..0x80093284` fourteen-entry pool loop (index 0..13),
`0x80093288..0x800932B4` four name registrations, `0x800932B8` the
`0x800E28A0` call, `0x800932FC..0x80093300` the flag clear.  The extra `r10`
and stack argument the Rust's `call9` passes are not read by `0x80169290`
(its highest parameter test is `0x801692A4 cmpi cr0,9,r9,0`), so they are
harmless.

### 0x801079B0 - `fn_801079b0` - src/framework/dvd_error_wide_msg.rs

Verdict: FIXED.

`0x801079C0 lwz r0,0xE0(r3)` loads the mode word; `0x801079C4 rlwinm
r4,r4,2,0,29` scales the column; `0x801079C8 mulli r0,r0,12`;
`0x801079CC add r0,r3,r0`; `0x801079D0 lwzx r3,r4,r0`.  The address is
`this + mode*0xC + column*4` - the `this` base, **not** `this + 0xE0 + ...`.
This is consistent with the record: the first `0xA8` bytes are exactly
`14 modes * 3 columns * 4 bytes`, and the 14 raw words copied by
`fn_80107920` start at `+0xA8` (`0x80107944..0x8010794C`).  The Rust had an
extra `0xE0` base term; removed.
`SDA_BASE - 0x65D8` for column 4 (`0x801079B8 addi r3,r13,-26072`) is right.

## CORRECT

1. `0x80093530` `fn_80093530` src/framework/effect_manager.rs -
   `0x80093594..0x800935B0` origin copy, `0x800935D0..0x800935F0` 8+4 float
   matrix, `0x800935F4` size/angle from outputs at `r1+0x18/0x1C`, ids
   `3,2,6,[1],0xB..0xE,[0],7..0xA,[5],4` at `0x80093604, 0x8009367C,
   0x800936F4, 0x800936FC, 0x80093780..0x80093898, 0x800938A0..0x800939B4,
   0x800939B8..0x800939B4`, mode gate `&1` (`0x800936FC`, `0x80093818`),
   close/ready `0x80093A30..0x80093A38`.
2. `0x80093A50` `fn_80093a50` src/framework/effect_manager.rs - same shape;
   ids `3,2,[1],0xB..0xE,[0],7..0xA,4` and the `+0x394` owner gates at
   `0x80093B94..0x80093BA0` / `0x80093C1C..0x80093C28`.
3. `0x80107920` `fn_80107920` src/framework/dvd_error_wide_msg.rs - fourteen
   word copies `0x80107944..0x8010794C`, three `0x801079E0` calls per row
   `0x80107950..0x80107968`, mode install `0x80107980..0x8010798C`.
4. `0x8008F640` `ddyl_resource_complete` src/framework/dynamic_module_callback.rs -
   release `0x8008F654`, path store `0x8008F65C..0x8008F660`, loader slot
   `0xC` `0x8008F664..0x8008F67C`, size slot `0x1C` `0x8008F688..0x8008F698`,
   `(size+0x1F)&~0x1F` `0x8008F6A4..0x8008F6AC`, allocator slot `0x14`
   `0x8008F6A8..0x8008F6C4`, copy slot `0x14` + `0x801B1950`
   `0x8008F6CC..0x8008F6F0`, close slot `0x10` `0x8008F6F4..0x8008F704`,
   poll `0x8008F708..0x8008F724`, ready store `0x8008F728..0x8008F72C`.
5. `0x800CEFE0` `save_check_nand_space` src/game_data/nand_thread.rs - local
   `-1` `0x800CEFF0..0x800CF008`, call `0x800CEFFC..0x800CF00C`, result
   `0x800CF010..0x800CF01C`, `+0x78`/result gate `0x800CF020..0x800CF030`,
   `&5 -> 7` `0x800CF034..0x800CF048`, `&0xA -> 8` `0x800CF04C..0x800CF058`.
6. `0x800CF410` `save_build_banner_buffer` src/game_data/nand_thread.rs -
   two `0x800CDC40` calls `0x800CF42C..0x800CF444`, work init `0x800CF448..
   0x800CF45C`, model loads `0x800CF460..0x800CF478` / `0x800CF498..0x800CF4B4`,
   0x6000/0x1200 copies `0x800CF47C..0x800CF494` / `0x800CF4B8..0x800CF4CC`,
   `(flags & ~3) | 2` with the `0xF0`-clearing `rlwinm` `0x800CF4D0..
   0x800CF4F8`, encode call `0x800CF4FC`.
7. `0x800B58E0` `fn_800b58e0` src/game_data/game_key.rs - lock `0x800B58F0`
   (thunk `0x8016E4F0` -> `0x802B9170`), alloc `0x14`
   `0x800B58F8..0x800B58FC`, constructor on `r3` `0x800B5900..0x800B5908`,
   unlock with saved `r3` `0x800B590C..0x800B5910`.
8. `0x800B5B00` `fn_800b5b00` src/game_data/game_key_core.rs - vtable
   `0x80315610`, `+4 = index`, `+8 = 0`, `0x800B5B90(this)`, return `this`
   (`0x800B5B20..0x800B5B34`).  Its helper `0x800B5B90` constants
   `A/B/C = r2-0x6AD0/-0x6AC8/-0x6ACC` and the 38 stores match
   `0x800B5B90..0x800B5C40`.
9. `0x8000D260` `fn_8000d260` src/framework/d3d.rs - collection handle
   `0x8000D288..0x8000D28C`, type test `0x8000D2A0..0x8000D2C8`, element/
   `+0x3C` relative node `0x8000D2F8..0x8000D31C`, read/write/close
   `0x8000D324..0x8000D374`, count test `0x8000D37C..0x8000D388`.
10. `0x8000D3B0` `fn_8000d3b0` src/framework/d3d.rs - byte-identical to (9)
    with `0x8023D460`/`0x8023D520` (`0x8000D480`, `0x8000D4B8`).
11. `0x8000D5B0` `fn_8000d5b0` src/framework/d3d.rs - collection
    `0x8000D5D4..0x8000D5DC`, key lookup `0x8000D5E0..0x8000D5E8`, node
    `0x8000D5EC..0x8000D608`, four byte stores `0x8000D61C..0x8000D63C`,
    return 1 `0x8000D620`.
12. `0x8000D660` `fn_8000d660` src/framework/d3d.rs - cast
    `0x8000D688..0x8000D6C0`, iterator `0x8000D6DC..0x8000D6E8`,
    `neg/or/rlwinm` selector `0x8000D6EC..0x8000D6F8`, setter `0x8000D6FC`.
    Note: the doc text calls the selector "1 when negative", but `(-x|x)`'s
    sign bit is set for every `x != 0`; the Rust `(wrapping_neg() | x) >> 31`
    is the correct booleanise.
13. `0x8010A2C0` `fn_8010a2c0` src/framework/nitro.rs - 16 palette A bytes
    `0x8010A2E8..0x8010A324`, ready byte `0x8010A328`, index `&0xFF*4` and
    store `0x8010A32C..0x8010A340`.
14. `0x8010A350` `fn_8010a350` src/framework/nitro.rs - 16 palette B bytes
    `0x8010A374..0x8010A3B0`, ready byte `0x8010A3B4`, index/store
    `0x8010A3B8..0x8010A3CC`.
15. `0x8010AAA0` `fn_8010aaa0` src/framework/nitro.rs - `0x43300000` GPR
    blocks `0x8010AAB4..0x8010AAF4`, four `fsubs` `0x8010AB0C..0x8010AB2C`,
    `0x801C1350` `0x8010AB30`, second `fsub` set `0x8010AB40..0x8010AB78`,
    GX sequence `0x8010AB80..0x8010AC94`.  The `0x4330000000000000/20`
    f64 constants are the zero/`0x20` halves, not int-to-float values.
16. `0x8008A380` `stage_capture_render` src/framework/capture.rs - 16:9
    block `0x8008A40C..0x8008A478`, rounding `0x8008A49C..0x8008A4D8`,
    split 2/1 remaps `0x8008A4E4..0x8008A510`, target `0x8008A514..0x8008A52C`,
    viewports `0x8008A530..0x8008A55C`, colour `0x8008A574..0x8008A590`,
    pane `0x8008A594..0x8008A5A0`.
17. `0x8008B030` `stage_block_spawn` src/framework/draw_screen.rs - create
    call `0x8008B060..0x8008B06C` (thunk `0x80007510` -> `0x80164FD0`),
    stores `0x8008B078..0x8008B08C` (`stfs f31` is f1, `stb r31` is r8),
    selector call `0x8008B090`, signed arms `0x8008B094..0x8008B0C0`.
18. `0x800E1840` `save_manager_init` src/game_data/save_mng.rs - header reset
    `0x800E1858..0x800E1860`, record `0x800E1864..0x800E1870`, shared value
    `0x800E1874..0x800E188C`, tables `0x80354E60/70/80/90/A0`
    `0x800E1890..0x800E18A0`, loop `0x800E18AC..0x800E191C`, hooks
    `0x800E1920..0x800E1924`.
19. `0x800B12D0` `fn_800b12d0` src/framework/font_mng.rs -
    `(index & 0xFF) * 4` `0x800B12E4`, base `0x80358848+0xC0` `0x800B12E0..
    0x800B12F4`.
20. `0x800B1410` `fn_800b1410` src/framework/font_mng.rs - slot table
    `0x80315038` `0x800B1420..0x800B143C`, `entry != 0` gate
    `0x800B1440..0x800B1444`, `0x802E1AB4(name, entry)` `0x800B1448..0x800B1450`,
    bound `0x800B1460..0x800B1468`.
21. `0x800C8D60` `fn_800c8d60` src/framework/lyt_base.rs - owner `r3`,
    id array `r4`, out `r5`, count `r6` (`0x800C8D74..0x800C8D80`);
    `0x80007300(owner, *id)` `0x800C8D8C..0x800C8D94`, store `0x800C8D98`,
    loop bound `0x800C8DA8..0x800C8DAC`.  The doc's "ids in r3" wording is
    wrong, but the code's parameter order is right.
22. `0x800C8DD0` `fn_800c8dd0` src/framework/lyt_base.rs - same loop with
    `0x80007470` at `0x800C8E04`.
23. `0x800C9270` `fn_800c9270` src/framework/lyt_base.rs - record
    `index*0x28` `0x800C9280..0x800C929C`, active call `0x800C92A0`,
    channel/value `0x800C92A4..0x800C92B0`, descriptor `0x800C92B4..0x800C92B8`,
    flag table store `0x800C92BC..0x800C92C4`, cursor `0x800C92C8`.
24. `0x800C92F0` `fn_800c92f0` src/framework/lyt_base.rs - `0x800C9314`
    call, offset arm `0x800C9318..0x800C9344` (`channel+4 - r2-0x677C`),
    final `+0x14 = 1` `0x800C9348..0x800C9358`.
25. `0x800CB0F0` `fn_800cb0f0` src/framework/spline.rs - vtable
    `0x803177E0`, three source copies `0x800CB110..0x800CB124`, floats
    `+0x64/+0x68` `0x800CB128..0x800CB12C`, child build
    `0x800CB130..0x800CB14C`, 20 zero stores `0x800CB158..0x800CB1A8`
    (raw word stores reproduce the `stfs` of the same single).
26. `0x800CB1C0` `fn_800cb1c0` src/framework/spline.rs - save/draw/restore
    `0x800CB1E4..0x800CB1F4`, `+4` handle and `+8` vector arguments.
27. `0x80109780` `fn_80109780` src/framework/hbm.rs - constructor
    `0x8010978C..0x80109790`, `+4`/`+0x34` flag update `0x80109794..0x801097B0`,
    `+0x18`/`+0x1C` constants `0x801097B4..0x801097CC`, submit `0x801097D0`.
28. `0x800B2070` `fn_800b2070` src/hud/dfukidashi_info.rs - three-float
    snapshot `0x800B2088..0x800B20B8`, kind tree `0x800B20B4..0x800B20F0`,
    hidden arm `0x800B20F4..0x800B2118` (x = `r2-0x6B3C`), visible arm
    `0x800B211C..0x800B2140` (x = `r2-0x6B28`), write-back
    `0x800B2144..0x800B2168`.
29. `0x80014F10` `fn_80014f10` src/hud/small_score.rs - vtable
    `0x80014F1C..0x80014F2C`, embedded ctor `0x80014F30..0x80014F34`, zero
    stores `0x80014F38..0x80014F54`, one stores `0x80014F40..0x80014F5C`,
    byte/word clears `0x80014F60..0x80014F68`.
30. `0x800CE190` `fn_800ce190` src/game_data/mj2d_game.rs - double loop
    `0x800CE1B4..0x800CE1EC`, count return `0x800CE1F0..0x800CE1F8`.
31. `0x800CE020` `fn_800ce020` src/game_data/mj2d_game.rs - `+0` gate
    `0x800CE034..0x800CE03C`, reset `0x800CE040`, store `0x800CE044..0x800CE048`.
32. `0x800CE6C0` `fn_800ce6c0` src/game_data/mj2d_header.rs - `+4` gate
    `0x800CE6D4..0x800CE6E0`, store `0x800CE6E4..0x800CE6E8`.

## UNSURE

1. `0x80089EC0` `stage_block_vtable_call8` src/framework/egg.rs - the original
   (`0x80089EC0 lwz r12,0(r3); lwz r12,8(r12); bcctr`, LK=0) is a **tail**
   call, so it forwards the caller's `r4..r10`/`f1..` untouched.  The Rust
   `call_vtable_slot1(this, 8)` sets only `r3`.  Whether this differs depends
   on the vtable slot's prototype, which is not recoverable from this 16-byte
   thunk alone.  Question: does the slot-`+8` callee read any argument
   register besides `r3`?
2. `0x80107050` `fn_80107050` src/framework/text_writer.rs - all of the body
   matches (`0x8010709C..0x801070D8` descriptor/GPR save, `0x801070E0`
   formatter, `0x801070E4..0x8010710C` head copy, `0x80107114..0x80107134`
   byte/word copies, `0x80107138..0x80107148` commit), except the `va_list`
   overflow pointer: `0x8010709C addi r11,r1,0x498` stores the caller's
   stack-argument base into descriptor word `+4`, while the Rust passes `0`.
   That pointer is not expressible without taking the caller's stack words as
   a parameter; no known caller reads overflow arguments.  Listing-proven but
   intentionally left.
3. `0x80107170` `fn_80107170` src/framework/text_writer.rs - same overflow
   pointer issue (`0x801071C0 addi r11,r1,0x4A8` vs Rust `0`).  The rest
   matches: descriptor `0x801071C8..0x80107200`, two measurements
   `0x80107208..0x80107228`, four clamps `0x8010722C..0x80107288`.
4. `0x80093F10` `fn_80093f10` src/framework/effect_manager.rs - the setup
   (`0x80093F3C..0x80093FD4`), the mode-`0` arm (`0x80093FFC..0x80094074`)
   and the mode-`1` arm (`0x80094078..0x80094120`) match the Rust; the
   remaining mode arms (`0x80094124` onward, ~0x1C0 words) were not fully
   decoded, so the record offsets and the two `0x801C10D0`/`0x802D0CC0`
   blocks are unproven here.
