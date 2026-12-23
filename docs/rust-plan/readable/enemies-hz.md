# Readable Rust: enemies H to Z (`enemies-hz`)

The files `src/enemies/[h-z]*.rs` (128 files) and `src/game/enemies.rs`. The system is **not** done:
14 files are typed, 114 files (about 1450 functions) are untouched.

## Typed

| File | Classes | Functions |
|---|---|---|
| `jellybeam.rs` | `daEnJellyFish_c`, `daEnJellyFishLight_c` | 37 |
| `kopone.rs` | `daEnKopone_c` | 38 |
| `kild.rs` | `daEnKild_c` | 24 |
| `wiggler.rs` | `daEnHanachan_c` | 32 |
| `wiggler_big.rs` | `daEnBigHanachan_c` | 24 |
| `koopa_troopa.rs` | `daEnNoko_c` | 44 |
| `snake_block.rs` | `daEnSnakeBlock_c` | 40 |
| `pokey.rs` | `daEnSanbo_c` | 31 |
| `pokey_el.rs` | `daEnSanboEl_c` | 35 |
| `keronpa.rs` | `daEnKeronpa_c` | 42 |
| `lakitu_body.rs` | `daEnJugemBody_c` | 25 |
| `monty_mole_manhole.rs` | `daEnManholeChoropu_c` | 41 |
| `podoboo.rs` | `daEnBubble_c` | 26 |
| `sledge_bro.rs` | `daEnHimanBros_c` | 41 |

Layouts are in `layouts/enemies-hz/`, proposed names in `docs/rust-plan/renames/enemies-hz.tsv`.
Each file passed the type check and was compared with the version before typing by each function's
count of writes and calls (the first three by hand, the rest with no difference). No gate or lockstep
run yet.

## Behaviour fixes

Each in its own commit, with listing lines in the message. They need a gate or lockstep run.

- `daEnKild_c`: Slide shot spawner word, cannon shot offsets, tile column mask, manager pointer re-read.
- `daEnKopone_c`: `fn_80ab1d60` returns its verdict.
- `daEnHanachan_c`: segments after the second were not chained.
- `daEnNoko_c`: spawn wrote `0xC000` for `0xFFFFC000` at `+0x624`.
- `daEnSnakeBlock_c`: shake timer was segment count + 60 instead of 60; rail byte sign; NaN clamp;
  single-precision divide; signed conversions and compares.
- `daEnKeronpa_c`: the trail sample was never appended (four state guards inverted).
- `daEnBubble_c`, `daEnSanboEl_c`: child chain walk recursed on the sixth link, not the fifth; NaN branches.
- `daEnManholeChoropu_c`: collision not released when the actor was below its base and had not landed.
- `daEnHimanBros_c`: NaN kept the walk direction; side byte compared with the full word.

## Raw accesses left in the typed files

Reads of vtable words, state-manager slots and the `+0x30` child-chain links are left raw on purpose
and are not listed. The rest are below, as `function receiver[offsets]`. Some are non-object memory
(vector and angle pointer arguments, table entries, stack records, offset 0 of a sub-object); the
others are real fields still to be given views, mostly constructor initialisation, block records and
fields read from another actor.

- `jellybeam.rs`: `fn_80a8dae0 target[0xB0 0xAC]`, `fn_80a8db70 target[0xB0 0xAC] candidate[0xB0 0xAC 0x60] name[0]`, `fn_80a8dd20 out[0 4 8] target[0xAC 0xB0 0xB4]`, `fn_80a8e0a0 holder[0] material[0xC] out[0 20 24]`, `fn_80a8e9d0 parent[0]`, `fn_80a8eab0 this[0]`, `fn_80a8bfa0 light[0]`, `fn_80a8c150 light[0]`, `fn_80a8c550 jelly[0]`, `fn_80a8ca50 jelly[0]`, `fn_80a8bd20 light[0]`
- `kopone.rs`: `fn_80ab2840 kopone[0]`, `fn_80ab26a0 kopone[0] base[0 4 8]`, `fn_80ab29c0 kopone[0] target[0] velocity[0]`, `fn_80ab1b10 player[0x60] kind[0]`, `fn_80ab1a80 other[0xAC 0xD0 0xB0 0xD4 0xB4 0xD8] out[0 4 8]`, `fn_80ab1ca0 stage[0x8FEC4]`, `fn_80ab1d60 direction[0 4]`, `fn_80ab1df0 kopone[0] holder[0x1C]`, `fn_80ab1f10 kopone[0]`, `fn_80ab1510 kopone[0]`, `fn_80ab0570 kopone[0]`, `fn_80ab0ee0 record[0 4 8] angles[0 2 4]`, `fn_80ab13e0 kopone[0]`, `fn_80ab12e0 section[0x3C]`
- `kild.rs`: `fn_80aabf70 kild[0]`, `fn_80aac110 kild[0]`, `fn_80aac270 kild[0]`, `fn_80aacc00 kild[0]`, `fn_80aacd50 scene[0x38 0x40 0x3C 0x44]`, `fn_80aace90 kild[0]`, `fn_80aacfa0 kild[0]`, `fn_80aad010 spawned[0] kild[0]`, `fn_80aad6d0 kild[0]`, `fn_80aac360 kild[0]`, `fn_80aac610 kild[0]`, `fn_80aad490 kild[0] handle[0]`
- `wiggler.rs`: `fn_80a71d60 segment[0]`, `fn_80a71aa0 segment[0]`, `fn_80a71f40 segment[0]`, `fn_80a70a70 segment[0]`, `fn_80a71290 collision[4] info[0x18 0x20]`, `fn_80a713b0 collision[4] name[0] counter[0]`, `fn_80a70e20 scene[0x38 0x40]`
- `wiggler_big.rs`: `fn_80a10880 trail[0x2C] record[0] node[0 0x238]`, `fn_80a11440 name_object[0]`, `fn_80a0f220 holder[0]`, `fn_80a0f8b0 scales_base[0]`, `fn_80a0f490 page[0x94 0x98 0] this[0x4FC]`
- `koopa_troopa.rs`: `fn_80ad1920 byte[0]`, `fn_80ad0690 other[0xAC 0xD0]`, `fn_80ad0900 out_index[0] out_angle[0]`, `fn_80ad0920 this[0x391]`, `fn_80ad0e00 object[0x394]`, `fn_80ad2900 object[0]`, `fn_80acf800 actor[0x60 0x7F8 0x83C 0x874 0x878 0x87C 0x880 0x8A0 0x9EC 0x9F0 0x9F4 0x9F5 0x9F8 0x9FC 0x8D8 0xA10 0xA14]`, `fn_80acf950 this[0x4FC 0x391 0x5F4 0x5F8 0x5FC 0x600 0x601 0x604 0x608 0x60C 0x610] koopa[0] effect_mgr[0x28]`, `fn_80acfc20 koopa[0]`
- `snake_block.rs`: `fn_80b058a0 this[c]`, `fn_80b041a0 offset[0 4 8]`, `fn_80b04270 position[0 4 8] follow[0xAC 0xB0]`, `fn_80b04340 follow[0xAC 0xB0]`, `fn_80b043f0 rail[0]`, `fn_80b04580 other[0x38C] kind[0]`, `fn_80b04680 rail[0]`, `fn_80b04740 rail[0]`, `fn_80b03b40 actor[0x60 0x2B1C 0x2B20 0x2B24]`, `fn_80b054d0 actor[0x95C 0x960 0x964]`, `fn_80b05620 frame[0x3C 0x44]`, `fn_80b05670 frame[0x38 0x40]`, `fn_80b04a90 area[0x2C 0x3C] section[2] table[0 2] base[0 4 8]`, `fn_80b04e90 section[0x2C 0x3C] entry[4 2] point[0x10 0 0x12 2] buffer[0]`
- `pokey.rs`: `fn_80afbbe0 sanbo[0] actor[0x590 0x594 0x598]`, `fn_80afbd00 counters[0x174]`, `fn_80af9ef0 this[0x60 0x6B0 0x6B4 0x6B8 0x6B9 0x6BC 0x6C0 0x59C 0x6D4 0x7E8 0x7EC 0x7F0 0x7F1 0x7F4 0x7F8]`, `fn_80afa570 out[0 2 4]`, `fn_80afa680 other[0x90 0x94] contact[4]`, `fn_80afa720 contact[4 0x94] other[0x18 0x90 0x94] name[0]`, `fn_80afb3d0 engine[0x154]`, `fn_80afb560 name[0]`, `fn_80afb8f0 node[0x5C4]`, `fn_80afb940 node[0x610 0x614]`, `fn_80afb9a0 node[0x610 0x614]`, `fn_80afbae0 holder[0]`
- `keronpa.rs`: `fn_80aa49a0 actor[c 0x5EC 0x5F0] keronpa[0] slot[0]`, `fn_80aa4f00 actor[c] class[0xD4]`, `fn_80aa51d0 actor[c] class[0xD4]`, `fn_80aa52c0 actor[c] class[0xD4]`, `fn_80aa3340 keronpa[0]`, `fn_80aa3780 cursor[0 4]`, `fn_80aa37b0 slot[0x614 0x618]`, `fn_80aa38d0 src[0 4]`, `fn_80aa3960 record[0]`, `fn_80aa3a10 slot[0]`, `fn_80aa3b70 slot[0]`, `fn_80aa3e30 slot[0]`, `fn_80aa3ec0 slot[0]`, `fn_80aa4020 point[0 4]`, `fn_80aa6180 object[0]`, `fn_80aa39d0 this[0]`, `fn_80aa37e0 cursor[0 4]`, `fn_80aa3f50 out[0]`, `fn_80aa3a90 cursor[0] actor[0x614 0x618]`
- `lakitu_body.rs`: `fn_80a93b10 actor[0x60 0x544 0x588 0x5C0 0x6D4 0x6D8 0x6DC 0x6DD 0x6E0 0x6E4 0x748 0x78C]`, `fn_80a947f0 owner[0x6EC 0x6F0 0x6F4]`, `fn_80a949b0 jugem[0]`, `fn_80a94d10 first[0] second[0] table[0] base_ptr[0 4 8]`, `fn_80a94100 class_pointer[0] base[0 4 8]`
- `monty_mole_manhole.rs`: `fn_80ac0540 name_object[0]`, `fn_80abd750 actor[0x60 0x544 0x588]`, `fn_80abdc50 node[0xC]`, `fn_80abdcc0 node[0xC]`, `fn_80abdef0 third[4]`, `fn_80abdf80 number[0]`, `fn_80abe130 offset[0 4 8]`
- `podoboo.rs`: `fn_80a2f830 node[0x30]`, `fn_80a2d940 this[0x40 0x44 0x48 0x68]`, `fn_80a2dc00 holder[4]`, `fn_80a2dc30 holder[4]`, `fn_80a2dcc0 holder[4] name[0]`, `fn_80a2dfe0 bubble[0]`, `fn_80a2e710 node[0x3C]`, `fn_80a2ec00 stage[0x9002C 0x8FEC4]`, `fn_80a2eb40 stage[0x9002C 0x8FEC4]`
- `pokey_el.rs`: `fn_80afd910 player[0x52C]`, `fn_80afc990 actor[0x60 0x540 0x5C4 0x5C8 0x5D0]`, `fn_80afcb50 segment[0]`, `fn_80afd280 actor[0x490]`, `fn_80afedd0 node[0x30]`
- `sledge_bro.rs`: `fn_80a74ac0 effect[0x410 0] target[0x414]`, `fn_80a74e20 effect[0x410 0]`, `fn_80a74fc0 target[0x414]`, `fn_80a74600 list[0]`, `fn_80a73a50 target[0x348]`, `fn_80a73b60 collision[4]`, `fn_80a73e20 reference[0x3C 0x44 0x38 0x40]`, `fn_80a73ed0 target[0x414]`, `fn_80a740a0 actor[0] player[0x349]`, `fn_80a74140 actor[0]`, `fn_80a74410 point[0 4]`

## To do

- The raw fields above.
- Rename rows: 285 of 476 address-named functions in the typed files have none; they have not been
  judged one by one for a provable name.
- The other 114 files. Most raw accesses: `spike_ball`, `lakitu`, `land_barrel`, `hnswich`,
  `spike_top`, `mechakoopa`, `mist_man`, `polter`, `swoop`, `spike`.

## Notes

- `src/game/enemies.rs` has helpers for this system: `ro_f32`, `ro_u32`, `change_actor_state`,
  `actor_state_is`, `play_body_clip`. `keronpa_child_is` is true when the child is **not** in the
  named state.
- State tables in the REL data hold one triple of records per state, in the order finalize,
  execute, initialize; the `daEnX_c::StateID_Y` strings give the state names.
- Child-chain walkers unrolled by the compiler recurse on the **fifth** link; check new ones.
- Small differences from the listing left as they are (no effect for reachable values): re-reads of
  loop bounds and vtable words that Rust caches (`wiggler`, `wiggler_big`, `pokey`, `snake_block`),
  `wrapping_shl` where the listing uses `slw` (`pokey`, `koopa_troopa`), a table of five angles that
  panics past four extra wiggler segments, store order of `+0xE8`/`+0xEC` in `fn_80afbbe0`.
- Open: `daEnKild_c`'s `initializeState_Wait` (`0x80AAD730`) is not in `kild.rs`.
- Open: `w149_aim` in `src/game/enemies.rs` and `fn_80ab1d60` in `kopone.rs` translate the same
  steps.
