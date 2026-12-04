# Lane O audit report - resource/registry.rs, resource/bres.rs, resource/course.rs

Scope: `# Confidence: medium`/`low` bodies in the three resource files.
Decoder: `tools/disasm-ppc.js work/dol/main.elf <addr>` with `STOP=0`; all
addresses below are main.dol. `cargo check --lib`: 0 errors, 24 warnings
(baseline), after the edits.

Edits made (3 bodies): `fn_80161180`, `fn_8016e3a0` in `registry.rs`;
`fn_80238930` in `bres.rs`. Everything else below is CORRECT.

## course.rs

### `0x800818E0` - `object_id_table_entry` (src/resource/course.rs:226) - CORRECT
`0x800818e4 rlwinm r0,r3,1,15,30` (index & 0xffff, doubled), `0x800818e8`
base `0x802EF934`, `0x800818ec lhzx`. Rust matches including the 16-bit mask.

### `0x800822E0` - `object_tile_id` (course.rs:476) - CORRECT
`0x800822e8 cmpi r4,0`; `0x800822f4 bl 0x80081ab0` with `r3` still the id;
`0x800822fc rlwinm r3,r3,0,22,31` (& 0x3ff). Rust passes the same id and masks.

### `0x8008E310` - `section1_entry_by_id` (course.rs:516) - CORRECT
`0x8008e310` base `+0x10`, `0x8008e314` count `+0x80`, `0x8008e320 cmpli 0`,
`0x8008e328 lhz +0x10`, `0x8008e32c rlwinm 0,24,31` (low byte), stride `0x18`
at `0x8008e338`, `bdnz` at `0x8008e33c`, exhaustion returns the base at
`0x8008e340`.

### `0x8008E410` - `section4b_entry_by_id` (course.rs:698) - CORRECT
Count `+0x9c` (`0x8008e418`), base `+0x2c` (`0x8008e420`), `lbz +0xc` at
`0x8008e438`, stride `0x18` at `0x8008e4b0`; `out == 0` test at `0x8008e444`.
x/z/w: `lfd` bias `0x4330000000000000` (`0x8008e454/45c`) + `fsubs`
(`0x8008e460/490/4a4`) + `stfs`. y: `neg`/`xoris 0x8000`
(`0x8008e46c/470`), bias `0x4330000080000000` (`0x8008e45c`), `fsubs` at
`0x8008e47c`. Rust reproduces the two different biases and the negated-y XOR.

## bres.rs

### `0x8023A860` - `brres_check_revision` (bres.rs:3301) - CORRECT
Order and revisions: models 11 (`0x8023a944 addi -11`), textures via
`0x8023aa30 bl 0x8023ecb0`, palettes via `0x8023ab18 bl 0x8023eb00`, then
`-5/-4/-4/-4/-5/-4/-5` at `0x8023abfc/ace4/adcc/aeb4/af9c/b084/b16c`. Entry
offset is `(index+1)*0x10 + 0x14` (`0x8023a90c..0x8023a928`); count is
`section+4` (`0x8023a8b8`).

### `0x8023A590` - `brres_bind_all` (bres.rs:3387) - CORRECT
Models tag `0x8034DF60` -> `0x8023bb60`; textures tag `+0x40` ->
`0x8023ece0`; palettes tag `+0x20` -> `0x8023eae0` (with `r4 = 0`). Each call
passes the address of the stack slot holding the entry. Loops at
`0x8023a680/0x8023a758/0x8023a834`.

### `0x8023B1B0` / `0x8023B200` - `mdl_get_node_tree` / `mdl_get_node` - CORRECT
`0x8023b1b0`: model `= *model_ptr`, section `+0x10`, `res_dict_get_named_value`
(`0x80239c40`). `0x8023b200`: same with `+0x14`. Rust offsets match.

### `0x8023B250` - `mdl_get_node_record` (bres.rs:3485) - CORRECT
`+0x14` section, null guard, `r4 = *key_ptr` (`0x8023b278`), then
`res_dict_get_record_value` (`0x80239cc0`, `0x8023b28c`).

### `0x8023B760` / `0x8023B7B0` - `mdl_section_30_by_name` / `_by_record` - CORRECT
Section offset `+0x30`; name path calls `0x80239c40`; record path dereferences
`key_ptr` and calls `0x80239cc0` (both after a zero-section guard).

### `0x8023BB60` - `mdl_model_bind` (bres.rs:4575) - CORRECT
Loop/dictionary order `0x30,0x38,0x18,0x1c,0x20,0x24,0x28,0x2c` with callers
`0x8023e320, 0x8023c280, 0x8023ea20, 0x8023ea40, 0x8023ea60, 0x8023ea80,
0x8023eaa0, 0x8023eac0` at `0x8023bc14/bcbc/bd68/be14/bec0/bf6c/c018/c0c4`.
Entry `= section + index*0x10 + 0x24` (`0x8023bd38`); the six publish calls
pass `r4 = 0` (`0x8023bd64`).

### `0x8023D240` - `anm_frame_ratio` (bres.rs:6068) - CORRECT
Mode switch `0x8023d264..278`; mode 0 ratio at `0x8023d280..2a4` (unsigned
`2^52` conversion, `fdivs`); mode 1 repeats with `f3`, calls `0x802e861c`
(`0x8023d2d0`) then `frsp` (`0x8023d2d4`); fallback `lfs` at
`0x8023d2dc/2e4`. The Rust `as f32` results model the single rounding.

### `0x8023D520` - `res_color_emit` (bres.rs:6250) - CORRECT
`0x8023d528 rlwinm r8,r4,1,0,30` (index*2), `0x8023d530 mulli r7,r4,10`,
`0x8023d534/56c` `+0xE1`/`+0xE0`; byte packing with `oris ..,0x80` and
`rlwimi ..,12,12,19` at `0x8023d544..578`; two `0x80239980` calls with
`record+0x40` and `+0x45` (`0x8023d57c/588`).

### `0x80238130` - `fn_80238130` (bres.rs:13277) - CORRECT
Six `psq_l` pairs at `0,8,...`, `ps_add` and `psq_st` (all `W=0,I=0`); the
scalar lane model is equivalent because every lane is independent.

### `0x802381A0` - `fn_802381a0` (bres.rs:13315) - CORRECT
`0x802381a0` scale pair, `0x802381b8 psq_l ..,8(r5),1,0` (single sz), columns
`(s0,s1,sz,1)` repeated three times; stores `0,8,10,18,20,28`. Rust matches.

### `0x80238200` - `fn_80238200` (bres.rs:14066) - CORRECT
`ps_mul`/`ps_madd`/`ps_sum0` order at `0x80238210..264`; the three translation
lanes are written twice (`0x80238240/250/264` after `0x8023822c/238/24c`).
`ps_sum0`'s lane is `f9.0 + f9.1`, i.e. the Rust `first + second`.

### `0x802382B0` - `fn_802382b0` (bres.rs:16950) - CORRECT
Inline reduction: table `0x802F74A0` (`0x802382c4`), index low byte*16
(`0x80238338/348/37c`), `ps_madds0/1` at `0x80238358/374`, z at `0x802383a4`.
Twelve terms at `0x802383cc..0x8023840c` are exactly `cy*cz`,
`sx*cz*sy-cx*sz`, `cx*cz*sy+sx*sz`, `sz*cy`,
`sx*sz*sy+cx*cz`, `cx*sz*sy-sx*cz`, `-sy`, `sx*cy`, `cx*cy` with zeros in
column 4. Calling `fn_80237ca0` per angle is equivalent (verified below).

### `0x80237CA0` - `fn_80237ca0` (bres.rs:13762) - CORRECT
Store W=1 GQR3 `0x80237cb0`, reduction loop `0x80237cc0..cc8`, index
`lhz`/`rlwinm 4,20,27` at `0x80237cd0/d8`, table pair `0x80237ce4/ef0`,
fused `ps_madds0` `0x80237cf4`, `merge10` to `out_b` `0x80237cf8/fc`, sign
`0x80237d00..d08`. Matches the inline copy in `0x802382B0`.

### `0x80238930` - `fn_80238930` (bres.rs:16837) - FIXED
The body loads its degree factor from `r2 - 0x4B94` (`0x8023896c`), but the
Rust read `SDA2_MTX_SCALE` (`r2 - 0x4B34`). Both rodata words are currently
`0x3F360B61`, so behaviour was unchanged, but the load slot was wrong; added
`SDA2_BEAM_DEGREE_SCALE = SDA2_BASE - 0x4B94` and used it. Multiplication
order `half*angle` (`0x80238940`), `*degree_scale` (`0x80238978`),
`*table_radian` (`0x80238984`), `tan` `0x80238988`, `frsp` `0x8023898c`,
`fneg`/argument moves `0x802389a0..ac` all match.

### `0x802390D0` - `fn_802390d0` (bres.rs:17110) - CORRECT
Dot products in the listing's `(z*z+x*x)+y*y` order (`0x80239144`,
`0x80239160`, `0x80239180`, `0x802391ac`, `0x802391b4`); `denom` at
`0x80239198..1b0`; epsilon test `0x802391bc`; normal arm
`0x802391d8..21c`, parallel arm `0x802391c4..1d4`; `s`/`t` clamps
`0x802391f8/210/228/260/278/284`; epsilon divides `0x80239298/2b4`; output
stores `0x802392d0..2e4`; distance tail `0x80239300..374`. Every branch and
rounding matches (including `s_num = s_den` on the upper clamp).

## registry.rs

### `0x80162930` - `fn_80162930` (registry.rs:6021) - CORRECT
`0x80162944 bl 0x80161e40`; then `lbz +0xb/+0xc/+0xa` (`0x80162948..968`);
`r13-0x6228 == 2` (`0x8016296c/970`); `stb 1,+0xd` (`0x80162978`);
else `0x80160fe0(0x80377a20, this+0x24)` (`0x80162984..990`).

### `0x80162B40` - `fn_80162b40` (registry.rs:6136) - CORRECT
Null node -> 0 (`0x80162b40..b50`); empty list tail-calls append
`0x80160fe0` (`0x80162b5c`); first-key compare (`0x80162b60..b74`); loop
continues while `next_key <= node_key` (`0x80162b90..b9c`); insert
`0x80160f10` with predecessor `r5` (`0x80162ba0`). Argument order matches.

### `0x80162D00` - `fn_80162d00` (registry.rs:6292) - CORRECT
`0x80162d14 rlwinm r0,r3,3,26,28` is `(id & 7) * 8`; base `0x80377A70`
(`0x80162d18`); payload `+8` (`0x80162d2c`).

### `0x80163FF0` - `fn_80163ff0` (registry.rs:14212) - CORRECT
Count `+0x18` (`0x80164004`), array `+0x14` (`0x80164020`), word-table
`lwzx` (`0x80164028`), `strcmp` `0x802e1ab4` against `entry+0x18`
(`0x80164028..30`), result `array + index*8` (`0x8016403c..40`), signed loop
test `0x80164050`.

### `0x80165EE0` - `fn_80165ee0` (registry.rs:12905) - CORRECT
Cast slot `*(this+4)` via vtable `+8` and type word `0x80308588`
(`0x80165f10..f38`); array `+0x28`; count `+0x18` (`0x80165f64`); stride
`0x38` (`0x80165f8c`); virtual slot `+0x10` (`0x80165f80`); clear `+0x28`
(`0x80165f9c`); `0x80167f30` call (`0x80165fa8`). (The count compare is a
signed `cmp` in the listing and `u32` in Rust; counts are non-negative, no
listing-proven caller with a high-bit count.)

### `0x8016A010` - `fn_8016a010` (registry.rs:8514) - CORRECT
`lis 0x8033 / addi -0x6990` = `0x80329670` (`0x8016a010..18`), stored at
`+0`, zero at `+4`.

### `0x80161180` - `fn_80161180` (registry.rs:15501) - FIXED
`0x80161180 fdivs f1,f1,f2`, `0x80161194 fmuls` by `r2-0x546C`,
`0x80161198 fctiwz`, `0x801611a4 rlwinm r0,r0,1,0,30`,
`0x801611a8 lhzx` from `0x80328B48`. The Rust formed a 64-bit address
(`index as usize` sign-extends, so negative indices produced `0xFFFFFFFF...`
and the guest-memory loader panics on >32-bit addresses). Fixed to wrap the
doubled index and the base add in 32 bits.

### `0x8016EBF0` - `fn_8016ebf0` (registry.rs:18560) - CORRECT
`0x8016ec18 lha` + `sth` + `psq_l ..,1,3` (GQR3 = 0x00050005, type 5 u16),
scale `r2-0x5360` = 1/256 (`0x8016ec24`), cosine `0x80237c40`
(`0x8016ec2c`), sine `0x80237bd0` (`0x8016ec4c`), `fneg` of sine
(`0x8016ec58`), twelve stores `+0x00..0x2C` with 1.0 at `+0` and 0.0 elsewhere
(`0x8016ec50..c88`). Signed-vs-unsigned 16-bit is GQR3 type 5 = u16, matching
the Rust zero-extension.

### `0x8016E3A0` - `fn_8016e3a0` (registry.rs:19860) - FIXED
`0x8016e450 psq_l f2,4(plane)`, `0x8016e458 psq_l f4,0(plane),1`,
`0x8016e45c ps_mul`, `0x8016e468 ps_madd`, `0x8016e46c ps_sum0`,
`0x8016e470 fadds` with the plane offset. The dot's first term is a fused
`ps_madd`; the Rust computed `nx*x + yy` in `f64` then rounded, which can
double-round differently. Replaced with `platform::fmadds`. Corner selection
(`0x8016e3f0..448`) and threshold `0x8042DD1C` match.

## Notes / not settled

- `fn_80161180` still models `fdivs` as `(f64/f64) as f32`; that is the same
  single-rounding convention the rest of the repo uses.
- `fn_80165ee0` uses an unsigned `u32` loop bound where the listing uses a
  signed `cmp`; no caller with a negative count was found, so left as-is.
- No REL (0x806-0x808) addresses were involved in this lane.
