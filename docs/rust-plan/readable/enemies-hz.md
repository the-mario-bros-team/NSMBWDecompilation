# Readable Rust: enemies H to Z (`enemies-hz`)

The files `src/enemies/[h-z]*.rs` (128 files) and `src/game/enemies.rs`. The system is **not** done:
31 files are typed, 97 files (about 1040 functions) are untouched.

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
| `land_barrel.rs` | `daEnLandBarrel_c` | 19 |
| `icicle_big.rs` | `daEnBigIcicle_c` | 30 |
| `polter.rs` | `daEnPolter_c` | 25 |
| `hnswich.rs` | `daEnHnswich_c` | 31 |
| `piranha_plant_water.rs` | `daEnWaterPakkun_c` | 25 |
| `koopa_paratroopa.rs` | `daEnPata_c` | 23 |
| `lakitu.rs` | `daEnJugem_c` | 31 |
| `kazan_rock.rs` | `daKazanRock_c` | 20 |
| `spike_ball.rs` | `daGabonRock_c` | 35 |
| `mechakoopa.rs` | `daEnMechaKoopa_c` | 32 |
| `paragoomba.rs` | `daEnPataKuribo_c` | 15 |
| `toge_tekkyu.rs` | `daEnTogeTekkyu_c` | 22 |
| `huckit_crab.rs` | `daEnKanibo_c` | 23 |
| `para_beetle.rs` | `daEnPataMet_c` | 12 |
| `roulet_block.rs` | `daEnRouletBlock_c` | 17 |
| `waki_kokoopa_fire.rs` | `daWakiKokoopaFire_c` | 22 |
| `spike.rs` | `daEnGabon_c` | 31 |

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
- `daEnTogeTekkyu_c`: four settings-bit positions read wrongly; NaN facing.
- `daEnMechaKoopa_c`: attack record written to the wrong object; signed counter clamp; dropped return.
- `daEnPataKuribo_c`: three float arguments 0.0 for 1.0; turn step read from the wrong halfword.
- `daEnHnswich_c`: animation frame taken from the stored level, not the frame count; NaN gate.
- `daEnBigIcicle_c`: crack frame 1.0 for 0.0; NaN player test.
- `daEnLandBarrel_c`: six state tests read `!= 0` as `< 0`; NaN facing.
- `daEnRouletBlock_c`: whole word tested where the listing tests the low byte.
- `daEnWaterPakkun_c`: threshold additions in the other order (one ulp).
- NaN arms: `daEnJugem_c`, `daGabonRock_c`, `daEnKanibo_c`, `daEnPataMet_c`, `daWakiKokoopaFire_c`.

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
- `land_barrel.rs`: `fn_80ab6430 position[0]`, `fn_80ab6020 owner[0]`, `alloc_kuribo_actor base[0x60 0x540 0x55C 0x560]`, `fn_80ab5350 barrel[0]`, `fn_80ab56d0 contact[4] target[8]`, `fn_80ab5710 other[0xEC 0xB0 0xE8]`
- `icicle_big.rs`: `fn_80a11560 base[0x60 0x544 0x91C 0x954 0x958 0x95C 0x97C]`, `fn_80a11cb0 other[0x60]`, `fn_80a11ee0 icicle[0]`, `fn_80a13830 name_object[0]`
- `polter.rs`: `fn_80ae4530 actor[c]`, `fn_80ae4600 actor[c]`, `fn_80ae4410 vector[0 4]`, `fn_80ae3540 actor[0x60 0x544 0x5C8 0x600 0x604 0x608 0x628 0x62C 0x630 0x634 0x654 0x658 0x65C 0x660 0x680]`, `fn_80ae3860 first[0x14] second[0x14]`, `fn_80ae3c60 pol[0]`
- `hnswich.rs`: `fn_80a77f50 holder[0x14]`, `fn_80a78000 sw[0]`, `fn_80a787d0 actor[0x355 0x35C] masks[0 4] act[0]`, `fn_80a78350 this[0x355]`, `fn_80a77540 id_ptr[0] flag_index[0] multi[0] sub[0]`, `alloc_himan_bros_actor actor[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5E4 0x5E8 0x5EC 0x5F0 0x610 0x614]`, `fn_80a77820 actor[0x8A9 0x894] player[0x60]`, `fn_80a771d0 sw[0]`, `fn_80a77420 clip_table[0] second_table[0]`, `fn_80a77680 id_ptr[0] flag_index[0]`, `fn_80a77760 owner[4] id_ptr[0] slot[0] actor[0x874 0x89C]`, `fn_80a77c30 pads[0 4]`, `fn_80a77a50 this[0x744 0x164] low_table[0] high_table[0]`, `fn_80a77bb0 step[0]`
- `piranha_plant_water.rs`: `fn_80b23960 target[0xB0]`, `fn_80b23be0 target[0xB0]`, `fn_80b23e80 sub[0]`, `fn_80b24960 owner[0]`, `fn_80b232b0 record[4]`, `fn_80b235d0 target[0x550]`, `fn_80b23610 target[0x554]`, `fn_80b22ba0 actor[0x60 0x540 0x584 0x5BC 0x5BE 0x5E8 0x5F0 0x714 0x718 0x71C 0x71D 0x720 0x724 0x600 0x83C 0x840 0x844 0x845 0x848 0x84C 0x728]`, `fn_80b22e00 pakkun[0]`, `fn_80b23540 effect[0x570 0]`, `fn_80b23650 target[0xB0] sub[0]`
- `koopa_paratroopa.rs`: `fn_80ae15b0 this[0x60 0x7F8 0x83C 0x874 0x878 0x87C 0x880 0x8A0 0x9EC 0x9F0 0x9F4 0x9F5 0x9F8 0x9FC 0x8D8 0xA10 0xA14 0xA18 0xA5C 0xAA0 0xAA4 0xAA8]`
- `lakitu.rs`: `fn_80a92450 found[2 6]`, `fn_80a929b0 name[0]`, `fn_80a92a50 name[0]`, `fn_80a92f40 this[c] player[0xEA8 0x1540]`, `fn_80a91640 actor[0x60 0x544 0x588 0x5C0 0x6D4 0x6D8 0x6DC 0x6DD 0x6E0 0x6E4]`, `fn_80a920d0 jugem[0]`, `fn_80a92320 first_out[0] second_out[0]`, `fn_80a923b0 actor[0xE8 0x102]`, `fn_80a91da0 name[0]`
- `kazan_rock.rs`: `fn_806b1500 actor[0x60 0x3EC 0x430 0x434 0x438 0x458]`
- `spike_ball.rs`: `fn_8068ca80 owner[0x348]`, `fn_8068cf90 owner[0x348]`, `fn_8068cb40 listener[0x18]`, `fn_8068c940 owner[0x390 0x36C 0xB0]`, `fn_8068b3e0 object[0x60 0x3EC 0x430 0x468 0x498 0x4A0 0x4A8 0x5C0 0x5C4 0x5C8 0x5C9 0x5CC 0x5D0 0x4AC 0x6F8 0x6FC 0x700 0x701 0x704 0x708 0x5E4]`, `fn_8068c080 scene[0x38 0x40 0x3C 0x44]`, `fn_8068b860 actor[0x7C]`, `fn_8068b9f0 actor[0x468] out[0] target[0x7C]`, `fn_8068bc40 other[0xAC 0xD0] descriptor_ptr[0] actor[0x1D8 0x1DC]`
- `mechakoopa.rs`: `fn_80ac2dc0 multi[0] object[0]`, `fn_80ac2e70 partner[0xAC]`, `fn_80ac3020 multi[0]`, `fn_80ac46b0 name_object[0]`, `fn_80ac16d0 mecha[0]`, `fn_80ac1920 owner[0] object[0]`, `fn_80ac1bf0 holder[0x60] source[0]`, `fn_80ac2370 other[0x60] source[0]`, `fn_80ac2a50 this[4] owner[0xAC 0xD0 0x510 0x432 0x414 0x418 0x41C 0x420 0x424 0x428 0x42C 0x430 0x431]`
- `paragoomba.rs`: `fn_80adeaf0 actor[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5C8 0x5E8 0x5F8 0x70C 0x710 0x714 0x715 0x718 0x71C 0x834 0x838 0x83C 0x83D 0x840 0x844 0x85C 0x8A0 0x8D8 0x8DA 0x8E0]`, `fn_80adec50 this[0x391]`, `fn_80adee60 node[0xC]`, `fn_80adeed0 this[0x1A4]`, `fn_80adf030 other[0xAC 0xD0]`, `fn_80adf160 this[0x490 0x480] record[4] owner[0xE8]`
- `toge_tekkyu.rs`: `fn_80b12f80 base[0x60 0x540 0x556 0x670 0x674 0x678 0x679 0x67C 0x680 0x55C]`, `fn_80b13370 toge[0]`
- `huckit_crab.rs`: `fn_80a9c320 kanibo[0]`, `fn_80a9c520 other[0xAC 0xB0]`, `fn_80a9c690 this[0x348 0x63C]`
- `para_beetle.rs`: `fn_80ae0560 met[0]`, `fn_80ae06d0 actor[0x81C]`, `fn_80ae0880 base[0x820] counter[0]`, `fn_80ae0a20 base[0x820]`, `fn_80ae0b30 w89_player_kind[0]`, `alloc_pata_kuribo_actor base[0x60 0x544 0x588 0x6D4 0x7E8 0x7EC 0x7F0 0x7F1 0x7F4 0x7F8]`
- `roulet_block.rs`: `fn_80af77b0 base[0x60 0x6B4 0x738 0x73C 0x740 0x744 0x764 0x768 0x76C 0x770 0x790]`, `fn_80af7ca0 roulet[0]`, `fn_80af8200 actor[0]`, `fn_80af8800 node[0]`, `fn_80af88e0 this[0]`
- `waki_kokoopa_fire.rs`: `fn_807498c0 actor[0]`, `fn_80749c00 out[0 4 8]`, `fn_80749180 object[0x60]`, `fn_807499d0 actor[0x3D4 0x3DC 0x3E0] slot[0] out[4]`, `fn_80749d00 actor[0]`, `fn_80749de0 actor[0]`, `fn_80749e90 actor[0]`, `fn_80749310 param_2[0x400] desc[0 4 8] object[0]`, `fn_80749c50 out[0 4 8] actor[0xB4]`
- `spike.rs`: `fn_80a5e3e0 reference[0x38 0x40] field[0x8FEA8]`, `fn_80a5e6a0 reference[0x3C]`, `fn_80a5eb00 base[0 4 8]`, `alloc_gabon_rock_actor actor[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5C8 0x5E8]`, `fn_80a5d590 gabon[0]`, `fn_80a5e2c0 point[0 4]`

## To do

- The raw fields above.
- Rename rows: many address-named functions in the typed files still have none; they have not been
  judged one by one for a provable name.
- The other 97 files. Run the raw-access count again to pick the next ones.

## Notes

- `daKazanRock_c`, `daGabonRock_c` and `daWakiKokoopaFire_c` derive from the actor-state class
  (constructor `0x80066FC0`), not `dEn_c`: their own fields start at `0x394`.
- Not changed, caller reads nothing: `fn_807492b0` and `fn_80749310` drop the word the listing
  leaves in r3. `fn_80b23890` builds its clip record without the gap word the listing leaves
  (the callee takes a one-word resource handle).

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
- Open: eight state handlers of `daEnTogeTekkyu_c` have no Rust that names their address:
  `0x80B13C00`, `0x80B13C20`, `0x80B13CB0`, `0x80B13CD0`, `0x80B13D70`, `0x80B13DA0`, `0x80B13E10`,
  `0x80B13E50`.
- Open: `w149_aim` in `src/game/enemies.rs` and `fn_80ab1d60` in `kopone.rs` translate the same
  steps.
