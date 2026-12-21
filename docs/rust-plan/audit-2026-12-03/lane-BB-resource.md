# Lane BB audit report - resource/bres.rs, resource/registry.rs

Scope: remaining `# Confidence: medium`/`low` bodies in `bres.rs` and
`registry.rs` (`course.rs` was already exhausted by lanes O/Z/AN/AT). Chosen for
risk: BRRES binding/animation, GX packed matrices, fixed-size block copies,
16-bit entry tables, registry tree/list walks and float/angle math.

Decoder: `tools/disasm-ppc.js work/dol/main.elf <addr>` with `STOP=0`; every
address below is main.dol. `cargo check --lib`: 0 errors, 24 warnings
(baseline), after the edits.

Bodies decoded: 48 (2 FIXED, 46 CORRECT, 0 UNSURE).

## FIXED

### `0x80238C98` plane-4 arguments - `fn_802389f0` (bres.rs:17551) - FIXED

The fourth far-face plane (output at `record + 0xC0`) was built from the wrong
corner triple. The listing loads the inlined plane's base/first/second from
`r23`/`r7`/`r6`:

- `0x80238ED4 addi r23,r1,0x1E0` -> `corners + 0x30` (corner 12)
- `0x80238EDC addi r7,r1,0x1F8` -> `corners + 0x48` (corner 18)
- `0x80238EE4 addi r6,r1,0x204` -> `corners + 0x54` (corner 21)
- `0x80238EF8 addi r29,r31,0xC0` -> the destination plane
- `0x80238F10 psq_l f3,0(r23)` (base), `0x80238F14 psq_l f2,0(r7)` (first),
  `0x80238F1C psq_l f0,0(r6)` (second), `0x80238F20/2C` the two edge
  subtractions.

The Rust called `build_plane(record + 0xC0, corner_ptr, corner_ptr + 0x30,
corner_ptr + 0x48)`, i.e. base `corner0`, first `corner12`, second `corner18`.
Changed to `(record + 0xC0, corner + 0x30, corner + 0x48, corner + 0x54)`.

This makes the plane the far rectangle face (`(r*p3, r*p1, fz)`,
`(r*p4, r*p2, fz)`, `(r*p3, r*p2, fz)`), consistent with the other five planes,
whose offsets were re-checked and match:

- `+0x90`: base origin (`r26=r1+0x170`) `0x80238D60`, first corner0
  (`r28=r1+0x1B0`), second corner9 (`r27=r1+0x1D4`) `0x80238D68..7C`.
- `+0xA0`: origin/corner6/corner3 (`0x80238DEC`, `0x80238E04..10`).
- `+0xB0`: corner0/corner6/corner3 (`0x80238E64`, `0x80238E84..90`).
- `+0xD0`: origin/corner3/corner0 (`0x80238F7C`, `0x80238F90..9C`).
- `+0xE0`: origin/corner9/corner6 (`0x80238FF0`, `0x80239010..1C`).

The rest of the body also matches: the inverse/copy calls `0x801C07A0` /
`0x801C0500` at `0x80238A5C/0x80238A68`, the corner stores
`0x80238AB0..0x80238B10`, `record+0x70/+0x74` at `0x80238B14/18`, the
in-place 8-corner transform loop `0x80238D1C..D3C` calling `0x801C1160`, the
origin transform `0x80238D40..D4C`, `fn_80238690(record+0x78, corners, 8)` at
`0x80238D50..D5C`, and the ten cross/normalize pairs
(`0x801C1530`/`0x801C1470`).

### `0x8023C830` - `fn_8023c830` (bres.rs:8336) - FIXED

The two leading parameters were swapped relative to the ABI. At entry:

- `0x8023C84C mr r29,r5`, `0x8023C848 mr r30,r6`, `0x8023C84C..850` save
  `r7`/`r3`/`r4`; `0x8023C850 mr r28,r3`, `0x8023C854 mr r27,r4`.
- `0x8023C864 bl 0x8023C760` is reached with `r3` and `r4` untouched, and
  `fn_8023C760` uses `lwz r3,0(r3)` (`0x8023C764`) as the record base and
  `r4` as the index. So `r3` is the context pointer and `r4` the index.
- `0x8023C888 lwz r0,0(r28)` dereferences the `r3` argument as the base, and
  the `0x8023C8A0/0x8023C908` stores use it.

The Rust signature was `(index: u32, context: usize, ...)` and used
`read_u32(context)` (i.e. `r4`) as the base while passing `(context, index)`
to `fn_8023C760` - both uses were swapped (a raw-address caller would pass
`r3 = context`; `src/engine/display.rs:15065` does exactly that). Swapped the
two leading parameters to `(context: usize, index: u32, ...)`; the body and
the `fn_8023C760` call are unchanged and now match the registers. The two
doc argument lines were corrected with it.

Everything else in the body was re-checked: the `value_out`/`flag_out` clears
(`0x8023C870..894`), the `slot` byte store (`0x8023C89C..8A8`), the signed
`index/2` (`0x8023C8AC..C4`), `(slot&7)<<3 | value&7` (`0x8023C8DC..8F8`),
the `0x8034E0C0` source byte (`0x8023C8CC..D4`), `present = value!=0xFF &&
!(value&0x100)` (`0x8023C8E0..914`) shifted by `(index&1)*0xC`
(`0x8023C8B4/8E4/8EC/928`), `((index/2)+0x28)<<24` (`0x8023C918..924`), mask
`(0x3FF<<shift)|0xFF000000` (`0x8023C8E8..900`), and the command
`base + (index/2)*0x30 + 0x8A` (`0x8023C8F4`) to `0x802399B0`.

## CORRECT (decoded, no change)

### bres.rs - fixed-size copies and cache thunks

- `0x8023C9B0` `res_block_copy_200` (6750): `li r5,0x200` `0x8023C9B8`,
  `memcpy` `0x8023C9D8`, `subf r4,r31,r30` `0x8023C9E0`, `lwz 4(dst)`
  `0x8023C9DC`, store `0x8023C9EC`, `0x801AC500(dst,*dst)` `0x8023C9F4`.
- `0x8023CBA0` / `0x8023CBE0` / `0x8023CC20` `res_block_copy_80/40/a0`: same
  tail, sizes `0x80`/`0x40`/`0xA0` at `0x8023CBA8`/`0x8023CBE8`/`0x8023CC28`.
- `0x8023EA20`, `0x8023EA40`, `0x8023EA60`, `0x8023EA80`, `0x8023EAA0`,
  `0x8023EAC0` `res_entry_cache_sync_0..5`: identical bodies
  `lwz r3,0(r3); lwz r4,0(r3); b 0x801AC4A0 / 0x801AC500`.
- `0x8023E320` `mdl_entry_clear_draw_cache`: `lwz r3,0(r3)`,
  `lwz r0,0x3C(r3)`, add-or-zero `0x8023E328..338`, `li r4,0x180`,
  `0x801AC500` `0x8023E340`.
- `0x8023E350` `mdl_entry_section_28`: `lwz r0,0x28(r3)` + conditional add
  `0x8023E354..36C`.
- `0x8023E370` `mdl_entry_section_34`: `lwz r0,0x34(r3)` + conditional add
  `0x8023E374..38C`.
- `0x8023D100` `res_record_first_byte`: `lwz r3,0(r3)`, null test,
  `lbz r3,0(r3)`, else 0 (`0x8023D100..118`).

### bres.rs - GX packed matrices / lanes

- `0x802380A0`: `lfs f0,-0x4BB8` / `lfs f1,-0x4BBC` (`0x802380A0/A4`),
  `psq_st f0,+8`, `ps_merge00 f2,f1,f0` (`0x802380AC`), stores at
  `+0x18`, `+0/+0x10` and `stfs f1,+0x20` (`0x802380B0..BC`) - Rust's
  `a`/`b` order matches.
- `0x802380D0`: loads `0/8/0x10/0x18/0x20/0x28` and stores
  `0/8/0xC/0x14/0x18/0x20` (`0x802380D0..100`); the three 0x10-strided
  triples are exactly the nine lanes.
- `0x80238110`: six `psq_st f0` at `0/8/0x10/0x18/0x20/0x28`
  (`0x80238114..128`).
- `0x802384B0`: `ps_merge01 f2,f0,f1` (`0x802384BC`), `ps_merge10 f1,f1,f0`
  (`0x802384C0`), eight stores at `+8/18/20/10/0/28/30/38`
  (`0x802384B8..DC`); the Rust pair order matches.
- `0x802384F0`: eight paired loads then eight paired stores at
  `0x00..0x38` (`0x802384F0..52C`), all `W=0`.

### bres.rs - BRRES record encoders

- `0x8023C760` `fn_8023c760`: signed `index/2` via
  `rlwinm r0,r4,1,31,31` (sign) + `srawi` (`0x8023C760..76C`), present
  byte `+0x8A` (`0x8023C778`), even/odd field extraction
  (`0x8023C7BC..7F0`), the three optional stores and `0xFF` default
  (`0x8023C7F4..828`).
- `0x8023DEA0` `fn_8023dea0`: `r12=(b0E<<24)|(b0F<<16)|(b10<<8)|b11`
  (`0x8023DEC8..F10`); `out_flag = b10&1` (`0x8023DF18 rlwinm 24,31,31`
  -> `(r12>>8)&1`), `out_value = b11+0x40` (`0x8023DF28..30`), family
  `(b8>>4)&7` (`0x8023DF34`), selector `(r11>>7)&31` (`0x8023DF38`), the
  four `family==0` selector arms (`0x8023DF40..A8`), family/selector 2 and
  family 1 (`0x8023DFC8..E38`) all match.
- `0x8023E050` `fn_8023e050`: the `0x8034E0D0` jump table was read from the
  image (21 entries); modes 0..3 -> first 0/1/3/4, 4..11 -> 5..0xC,
  12..18 -> second 0..6, 19/20 -> first 2. Body at `0x8023E08C..E168`;
  kind clamp `0x8023E16C..E1CC`; word packing `0x8023E1D0..208`; the second
  9-byte record `0x8023E20C..224`. Rust matches (including the `colour`
  byte mask and `selector-0x40`).
- `0x8023C280` `fn_8023c280`: material/palette/texture lookups
  `0x8023B3A0` `0x8023C2C0`, `0x8023B4A0` `0x8023C358`, `0x8023B5A0`
  `0x8023C40C`, `0x8023B6A0` `0x8023C4F8`; getters `0x8023E700`
  `0x8023C2D4`, `0x8023E7E0` `0x8023C37C`, `0x8023E8C0` `0x8023C430`,
  `0x8023E960` `0x8023C51C`; display-list offsets `0x32/0x38/0x3E/0x44`
  and `(slot+2/4)*0x0C` (`0x8023C434..4A4`, `0x8023C520..590`); final
  `0x801AC500` calls `0x8023C5C8`/`0x8023C5F0`.
- `0x8023FA30` `fn_8023fa30`: root/node offset chain `0x8023FA5C..AB4`;
  first mask loop `0x8023FAE8..FC68` (flags 0x2/0x10/0x20/0x40/0x4/0x8/0x80/
  0x100/0x200), row stride `dst += 0x14`, `out[0] |= (flags&0xF)<<shift`;
  second mask loop `0x8023FC74..FE10` with `row=counter+8`, base
  `out+(row*5)*4`, stores `+0xC..+0x1C` and `out[1]` OR.

### registry.rs - tree / list walks

- `0x801641B0` `fn_801641b0`: `vtable+0x58(tree,this+4)`
  (`0x801641CC..1E4`), count slot `+0x64` masked to a byte `0x80164208`,
  child loop `0x80164214..258`, recursion `node-4` over `tree+0x14`
  (`0x80164264..294`).
- `0x80163E60` `fn_80163e60`: `0x801636A0(context,0,source)` `0x80163E78..90`,
  `0x802B5B10(this+4,prepared)` `0x80163E94..9C`, mode split
  `0x80163EA0..D4` (mode 0 -> `vtable+0x28`, else `0x80163520`), count
  `0x802B5C20` `0x80163ED8..E4`, table `0x802B9270(count<<3,view+0x14,4)`
  `0x80163EE8..F00`, entry walk `0x80163F1C..F8C` (offset += 8, `+4`
  store).
- `0x80164A40` `fn_80164a40`: table `r13-0x52A4` `0x80164A54`, negative
  index all-slot loop `0x80164AA4..AE0`, `0x802B9280`+clear `0x80164AE4..AF0`,
  single-slot release/clear `0x80164A80..A9C`.
- `0x8016C4A0` `fn_8016c4a0`: queue flush `0x8016C4AC`, tail selection
  `0x8016C4C0..4E4`, unlink cases `0x8016C4F8..558`, zero links
  `0x8016C55C/560`, count decrement `0x8016C568..570`, owner destroy
  `0x8016C580`.
- `0x8016DAE0` `fn_8016dae0`: `+0x10` state called twice `0x8016DB0C..3C`,
  state 2/3 veto `0x8016DB1C..50`, previous-control query
  `0x8016DB64..98`, install + `+0x0C` callback `0x8016DB9C..BE0`.
- `0x8016C5A0` `fn_8016c5a0`: `r13-0x5250`, vtable `+0xC` with
  `(object, a, b)` (`0x8016C5A0..BC`).

### registry.rs - handles / heaps / mounts

- `0x80160020` `fn_80160020`: `lhz 0(r3)` flag, `lwz r12,0xC(r3)` then
  `lwz r12,0x20(r12)` and `bcctr` (`0x80160020..38`), else 1.
- `0x80160190` `fn_80160190`: publish `r13-0x52FC` `0x801601AC`, alloc
  `vtable+0x14(this,0xD0,4)` `0x801601B0..C0`, `0x802B9220(0xD0,buf)`
  `0x801601CC`, `0x802B7B00` `0x801601D8`, `+0x28/+0x24` `0x801601EC..214`.
- `0x801638E0` `fn_801638e0`: byte `0x80` at `+0xC`, vtable `+8`, ctor
  `0x802ACB40(this+0x10)`, vtable `+0x10`, ctor `0x802B4D30(this+0x30)`
  (`0x801638F0..928`); `+0x84..0x94` `0x8016392C..944`; mode==1 stores
  `[r2-0x5438]` (gain) at `+0x74`, `[r2-0x544C]` (1.0) at `+0x78`, byte
  `|=0x20` (`0x80163948..978`).
- `0x801671B0` `fn_801671b0`: `0x80167270(this)` `0x801671DC`,
  `0x80168400(param_2)` `0x801671E0`, `0x80246B00(this+0xC,0,spec,key,0)`
  `0x801671EC..208`, `+0x30` accept `0x80167210..230`, `0x801672D0`
  `0x80167234..240`.
- `0x80168D10` `fn_80168d10`: vtables `0x803295D8`/`0x80329620`, `+4/+8`
  zero, `0x8016A5E0(this+0xC)` `0x80168D40..44`, `r2-0x53D0` to
  `+0x28/+0x30`, byte 0 at `+0x34` (`0x80168D48..64`).
- `0x80168FE0` `fn_80168fe0`: `0x801680A0(target)` `0x80168FFC`,
  `stfs f1,+0x30` `0x80169000`.
- `0x8016A7F0` `fn_8016a7f0`: save r26..r31 (`0x8016A800..818`),
  detach `0x8016A81C`, `0x8016E630(base,heap,name,size,flags)`
  `0x8016A820..834`, attach `0x8016A690(this,heap,size)` `0x8016A84C..854`,
  boolean result `0x8016A838..858`.
- `0x8016A880` `fn_8016a880`: singleton compare `0x8016A898..8A4`, detach
  `vtable+0x1C` `0x8016A8AC..BC`, restore `+0x14` `0x8016A8C0`.
- `0x8016A960` `fn_8016a960`: forwards all six registers to
  `0x8016A7F0` (`0x8016A974`), `0x8016E970` `0x8016A988`, `*(this+0x14)`
  to `0x8016E4F0` `0x8016A98C..990`.
- `0x8016A9B0` `fn_8016a9b0`: `0x8016E980`, kind `!=2` clears, adjust
  `0x8016E760` (`0x8016A9C4..9FC`).
- `0x8016B0F0` / `0x8016B130` `mount_archive_acquire/release`:
  `0x8016B0B0(tag)` then `vtable+0x0C` / `+0x10` with the manager in `r3`
  (`0x8016B0FC..114`, `0x8016B13C..154`).
- `0x8016B730` `mount_cmd_run`: `lwz r3,0(slot); lwz r12,0(r3);
  lwz r12,0xC(r12); bcctr`, returns 0 (`0x8016B73C..760`).
- `0x8016F790` / `0x8016FF20` `fn_8016f790` / `fn_8016ff20`: null test
  `0x8016F798`, `release>0` test `0x8016F7AC..7B0`, `0x802B9280`, return
  `this` (`0x8016F7B8..7CC`; identical at `0x8016FF20..5C`).
- `0x8016FF60` `fn_8016ff60`: constructor `0x80170630` (`0x8016FF7C`),
  which only reads `r4`/`r5` (`0x80170630..68`), so dropping `r6` in the
  Rust `call3` is harmless; `0x8016FFC0(this,arg4)` `0x8016FF80..88`,
  `0x80228DD0(this+8,0x14)`, `+0x14/+0x15 = 1` (`0x8016FF8C..A0`).

## Notes / not settled

- 309 `medium`/`low` tags remain in these two files (143 in `bres.rs`, 166 in
  `registry.rs`); this lane decoded 48 of them and left the rest untouched.
  The decoded bodies keep their confidence tags because this lane does not edit
  them.
- `fn_8023c830`'s typed prototype is now register-correct, but the only
  shipped call sites (`src/engine/display.rs:15065`, `src/resource/archive.rs`
  `FN_8023C760_B`) still call the guest address directly; no typed Rust caller
  existed before or after the swap.
- `fn_8023c830`'s stage word still uses `wrapping_mul(0x0100_0000)` where the
  listing masks `(index/2+0x28)` to a byte at `0x8023C924`. Identical for every
  stage index < 0x1D8; not changed because no shipped caller reaches that.
- `fn_802389f0`'s plane-4 fix changes a geometric plane; the shipped callers
  are [`call_matrix_builder`] paths in the beam/billboard chain, so a visual
  or trace check on a build host would corroborate it. It is listing-proven.
