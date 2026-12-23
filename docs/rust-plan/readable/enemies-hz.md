# Readable Rust: enemies H to Z (`enemies-hz`)

The files `src/enemies/[h-z]*.rs` (128 files) and `src/game/enemies.rs`. The system is **not** done:
50 files are typed, 78 files (about 610 functions) are untouched.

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
| `iga_kuribo.rs` | `daEnIgaKuribo_c` | 29 |
| `remocon_cannon.rs` | `daEnRemoconCannon_c` | 42 |
| `kaiten_houdai.rs` | `daEnKaitenHoudai_c` | 12 |
| `para_bomb.rs` | `daEnParaBomhei_c` | 16 |
| `hammer_bro.rs` | `daEnHammerBros_c` | 19 |
| `mini_goomba.rs` | `daEnBeansKuribo_c` | 29 |
| `manta.rs` | `daManta_c` | 19 |
| `spiny.rs` | `daEnTogezo_c` | 10 |
| `spana.rs` | `daSpana_c` | 10 |
| `spiny_base.rs` | `daEnTogezoBase_c` | 21 |
| `shell.rs` | `daEnShell_c` | 33 |
| `mist_man.rs` | `daEnMistMan_c` | 31 |
| `spike_top.rs` | `daEnTogeMet_c` | 35 |
| `swoop.rs` | `daEnBasa_c` | 33 |
| `waki_ankoh.rs` | `daWakiAnkoh_c` | 14 |
| `wrturn.rs` | `daEnWrturn_c` | 17 |
| `water_stream.rs` | `daEnWaterStream_c` | 9 |
| `urchin.rs` | `daEnUnizoo_c` | 29 |
| `kazan_mgr.rs` | `daKazanMgr_c` | 15 |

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
- `daEnRemoconCannon_c`: guide setup made a model update call the listing does not.
- `daEnKaitenHoudai_c`: side kept the higher facing bits.
- `daEnHammerBros_c`: three NaN branches.
- `daManta_c`: gravity 0.1 for -0.002.
- `daEnTogezoBase_c`: model and clip name strings swapped; NaN step.
- `daEnShell_c`: two inverted gate tests, two wrong clear masks, swapped side operands.
- `daEnMistMan_c`: archive receiver was an address, not the loaded word plus 4.
- `daEnTogeMet_c`: NaN speed branch; two yaw corrections swapped.
- `daEnBasa_c`: two side tests inverted.
- `daWakiAnkoh_c`: NaN gate.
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
- `kopone.rs`: `da_en_kopone_initialize_state_die kopone[0]`, `da_en_kopone_execute_state_attack_revival_wait kopone[0] base[0 4 8]`, `da_en_kopone_execute_state_die kopone[0] target[0] velocity[0]`, `fn_80ab1b10 player[0x60] kind[0]`, `fn_80ab1a80 other[0xAC 0xD0 0xB0 0xD4 0xB4 0xD8] out[0 4 8]`, `fn_80ab1ca0 stage[0x8FEC4]`, `fn_80ab1d60 direction[0 4]`, `fn_80ab1df0 kopone[0] holder[0x1C]`, `fn_80ab1f10 kopone[0]`, `fn_80ab1510 kopone[0]`, `da_en_kopone_create kopone[0]`, `fn_80ab0ee0 record[0 4 8] angles[0 2 4]`, `fn_80ab13e0 kopone[0]`, `fn_80ab12e0 section[0x3C]`
- `kild.rs`: `fn_80aabf70 kild[0]`, `fn_80aac110 kild[0]`, `fn_80aac270 kild[0]`, `fn_80aacc00 kild[0]`, `fn_80aacd50 scene[0x38 0x40 0x3C 0x44]`, `fn_80aace90 kild[0]`, `fn_80aacfa0 kild[0]`, `fn_80aad010 spawned[0] kild[0]`, `fn_80aad6d0 kild[0]`, `fn_80aac360 kild[0]`, `fn_80aac610 kild[0]`, `fn_80aad490 kild[0] handle[0]`
- `wiggler.rs`: `da_en_hanachan_execute_state_angry segment[0]`, `da_en_hanachan_execute_state_walk segment[0]`, `da_en_hanachan_execute_state_dush segment[0]`, `fn_80a70a70 segment[0]`, `da_en_hanachan_normal_vs_yoshi_hit_check collision[4] info[0x18 0x20]`, `fn_80a713b0 collision[4] name[0] counter[0]`, `fn_80a70e20 scene[0x38 0x40]`
- `wiggler_big.rs`: `da_en_big_hanachan_execute_state_dush trail[0x2C] record[0] node[0 0x238]`, `da_en_big_hanachan_post_delete name_object[0]`, `da_en_big_hanachan_post_draw holder[0]`, `fn_80a0f8b0 scales_base[0]`, `da_en_big_hanachan_create_80a0f490 page[0x94 0x98 0] this[0x4FC]`
- `koopa_troopa.rs`: `da_en_noko_execute_state_spit_out_ready byte[0]`, `fn_80ad0690 other[0xAC 0xD0]`, `fn_80ad0900 out_index[0] out_angle[0]`, `fn_80ad0920 this[0x391]`, `fn_80ad0e00 object[0x394]`, `da_en_noko_post_delete object[0]`, `da_en_noko_create_80acf800 actor[0x60 0x7F8 0x83C 0x874 0x878 0x87C 0x880 0x8A0 0x9EC 0x9F0 0x9F4 0x9F5 0x9F8 0x9FC 0x8D8 0xA10 0xA14]`, `da_en_noko_create_80acf950 this[0x4FC 0x391 0x5F4 0x5F8 0x5FC 0x600 0x601 0x604 0x608 0x60C 0x610] koopa[0] effect_mgr[0x28]`, `fn_80acfc20 koopa[0]`
- `snake_block.rs`: `da_en_snake_block_execute_state_move this[c]`, `fn_80b041a0 offset[0 4 8]`, `fn_80b04270 position[0 4 8] follow[0xAC 0xB0]`, `fn_80b04340 follow[0xAC 0xB0]`, `fn_80b043f0 rail[0]`, `fn_80b04580 other[0x38C] kind[0]`, `fn_80b04680 rail[0]`, `fn_80b04740 rail[0]`, `da_en_snake_block_c_class_init actor[0x60 0x2B1C 0x2B20 0x2B24]`, `fn_80b054d0 actor[0x95C 0x960 0x964]`, `fn_80b05620 frame[0x3C 0x44]`, `fn_80b05670 frame[0x38 0x40]`, `fn_80b04a90 area[0x2C 0x3C] section[2] table[0 2] base[0 4 8]`, `fn_80b04e90 section[0x2C 0x3C] entry[4 2] point[0x10 0 0x12 2] buffer[0]`
- `pokey.rs`: `da_en_sanbo_initialize_state_move sanbo[0] actor[0x590 0x594 0x598]`, `da_en_sanbo_execute_state_move counters[0x174]`, `da_en_sanbo_create_80af9ef0 this[0x60 0x6B0 0x6B4 0x6B8 0x6B9 0x6BC 0x6C0 0x59C 0x6D4 0x7E8 0x7EC 0x7F0 0x7F1 0x7F4 0x7F8]`, `fn_80afa570 out[0 2 4]`, `fn_80afa680 other[0x90 0x94] contact[4]`, `fn_80afa720 contact[4 0x94] other[0x18 0x90 0x94] name[0]`, `da_en_sanbo_set_death_info_quake engine[0x154]`, `fn_80afb560 name[0]`, `fn_80afb8f0 node[0x5C4]`, `fn_80afb940 node[0x610 0x614]`, `fn_80afb9a0 node[0x610 0x614]`, `fn_80afbae0 holder[0]`
- `keronpa.rs`: `da_en_keronpa_da_en_keronpa_c actor[c 0x5EC 0x5F0] keronpa[0] slot[0]`, `da_en_keronpa_execute_state_move actor[c] class[0xD4]`, `da_en_keronpa_execute_state_attack_md actor[c] class[0xD4]`, `da_en_keronpa_execute_state_attack_md_boyon actor[c] class[0xD4]`, `fn_80aa3340 keronpa[0]`, `fn_80aa3780 cursor[0 4]`, `fn_80aa37b0 slot[0x614 0x618]`, `fn_80aa38d0 src[0 4]`, `fn_80aa3960 record[0]`, `fn_80aa3a10 slot[0]`, `fn_80aa3b70 slot[0]`, `fn_80aa3e30 slot[0]`, `fn_80aa3ec0 slot[0]`, `fn_80aa4020 point[0 4]`, `da_en_keronpa_post_delete object[0]`, `fn_80aa39d0 this[0]`, `fn_80aa37e0 cursor[0 4]`, `fn_80aa3f50 out[0]`, `fn_80aa3a90 cursor[0] actor[0x614 0x618]`
- `lakitu_body.rs`: `da_en_jugem_body_create_80a93b10 actor[0x60 0x544 0x588 0x5C0 0x6D4 0x6D8 0x6DC 0x6DD 0x6E0 0x6E4 0x748 0x78C]`, `fn_80a947f0 owner[0x6EC 0x6F0 0x6F4]`, `fn_80a949b0 jugem[0]`, `fn_80a94d10 first[0] second[0] table[0] base_ptr[0 4 8]`, `da_en_jugem_body_hit_callback_shell class_pointer[0] base[0 4 8]`
- `monty_mole_manhole.rs`: `da_en_manhole_choropu_post_delete name_object[0]`, `da_en_manhole_choropu_c_class_init actor[0x60 0x544 0x588]`, `fn_80abdc50 node[0xC]`, `fn_80abdcc0 node[0xC]`, `da_en_manhole_choropu_normal_vs_yoshi_hit_check third[4]`, `fn_80abdf80 number[0]`, `fn_80abe130 offset[0 4 8]`
- `podoboo.rs`: `fn_80a2f830 node[0x30]`, `fn_80a2d940 this[0x40 0x44 0x48 0x68]`, `da_en_bubble_normal_vs_pl_hit_check holder[4]`, `da_en_bubble_normal_vs_yoshi_hit_check holder[4]`, `da_en_bubble_hit_callback_ice holder[4] name[0]`, `fn_80a2dfe0 bubble[0]`, `fn_80a2e710 node[0x3C]`, `fn_80a2ec00 stage[0x9002C 0x8FEC4]`, `fn_80a2eb40 stage[0x9002C 0x8FEC4]`
- `pokey_el.rs`: `da_en_sanbo_el_execute_state_move player[0x52C]`, `da_en_sanbo_el_post_draw actor[0x60 0x540 0x5C4 0x5C8 0x5D0]`, `fn_80afcb50 segment[0]`, `fn_80afd280 actor[0x490]`, `fn_80afedd0 node[0x30]`
- `sledge_bro.rs`: `da_en_himan_bros_execute_state_attack effect[0x410 0] target[0x414]`, `da_en_himan_bros_execute_state_jump_st effect[0x410 0]`, `da_en_himan_bros_execute_state_jump_attack target[0x414]`, `da_en_himan_bros_initialize_state_walk list[0]`, `fn_80a73a50 target[0x348]`, `da_en_himan_bros_normal_vs_yoshi_hit_check collision[4]`, `fn_80a73e20 reference[0x3C 0x44 0x38 0x40]`, `fn_80a73ed0 target[0x414]`, `fn_80a740a0 actor[0] player[0x349]`, `fn_80a74140 actor[0]`, `fn_80a74410 point[0 4]`
- `land_barrel.rs`: `da_en_land_barrel_initialize_state_break position[0]`, `da_en_land_barrel_initialize_state_air owner[0]`, `alloc_kuribo_actor base[0x60 0x540 0x55C 0x560]`, `fn_80ab5350 barrel[0]`, `da_en_land_barrel_hit_callback_shell contact[4] target[8]`, `fn_80ab5710 other[0xEC 0xB0 0xE8]`
- `icicle_big.rs`: `da_en_big_icicle_create_80a11560 base[0x60 0x544 0x91C 0x954 0x958 0x95C 0x97C]`, `fn_80a11cb0 other[0x60]`, `fn_80a11ee0 icicle[0]`, `da_en_big_icicle_post_delete name_object[0]`
- `polter.rs`: `da_en_polter_execute_state_wait actor[c]`, `da_en_polter_execute_state_wait_time actor[c]`, `fn_80ae4410 vector[0 4]`, `da_en_polter_create_80ae3540 actor[0x60 0x544 0x5C8 0x600 0x604 0x608 0x628 0x62C 0x630 0x634 0x654 0x658 0x65C 0x660 0x680]`, `da_en_polter_draw_80ae3860 first[0x14] second[0x14]`, `fn_80ae3c60 pol[0]`
- `hnswich.rs`: `da_en_hnswich_execute_state_wait holder[0x14]`, `fn_80a78000 sw[0]`, `da_en_hnswich_execute_state_push_wait actor[0x355 0x35C] masks[0 4] act[0]`, `da_en_hnswich_execute_state_push_on this[0x355]`, `fn_80a77540 id_ptr[0] flag_index[0] multi[0] sub[0]`, `alloc_himan_bros_actor actor[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5E4 0x5E8 0x5EC 0x5F0 0x610 0x614]`, `fn_80a77820 actor[0x8A9 0x894] player[0x60]`, `fn_80a771d0 sw[0]`, `fn_80a77420 clip_table[0] second_table[0]`, `da_en_hnswich_pre_create id_ptr[0] flag_index[0]`, `da_en_hnswich_create_80a77760 owner[4] id_ptr[0] slot[0] actor[0x874 0x89C]`, `fn_80a77c30 pads[0 4]`, `fn_80a77a50 this[0x744 0x164] low_table[0] high_table[0]`, `fn_80a77bb0 step[0]`
- `piranha_plant_water.rs`: `da_en_water_pakkun_execute_state_foo_rise target[0xB0]`, `da_en_water_pakkun_execute_state_foo_fall target[0xB0]`, `da_en_water_pakkun_execute_state_hurry sub[0]`, `fn_80b24960 owner[0]`, `da_en_water_pakkun_hit_callback_yoshi_hip_attk record[4]`, `fn_80b235d0 target[0x550]`, `fn_80b23610 target[0x554]`, `da_en_water_pakkun_create_80b22ba0 actor[0x60 0x540 0x584 0x5BC 0x5BE 0x5E8 0x5F0 0x714 0x718 0x71C 0x71D 0x720 0x724 0x600 0x83C 0x840 0x844 0x845 0x848 0x84C 0x728]`, `fn_80b22e00 pakkun[0]`, `fn_80b23540 effect[0x570 0]`, `fn_80b23650 target[0xB0] sub[0]`
- `koopa_paratroopa.rs`: `da_en_pata_create_80ae15b0 this[0x60 0x7F8 0x83C 0x874 0x878 0x87C 0x880 0x8A0 0x9EC 0x9F0 0x9F4 0x9F5 0x9F8 0x9FC 0x8D8 0xA10 0xA14 0xA18 0xA5C 0xAA0 0xAA4 0xAA8]`
- `lakitu.rs`: `da_en_jugem_initialize_state_entry_block found[2 6]`, `da_en_jugem_initialize_state_move name[0]`, `da_en_jugem_execute_state_move name[0]`, `da_en_jugem_execute_state_cloud_move this[c] player[0xEA8 0x1540]`, `da_en_jugem_post_draw actor[0x60 0x544 0x588 0x5C0 0x6D4 0x6D8 0x6DC 0x6DD 0x6E0 0x6E4]`, `fn_80a920d0 jugem[0]`, `fn_80a92320 first_out[0] second_out[0]`, `fn_80a923b0 actor[0xE8 0x102]`, `fn_80a91da0 name[0]`
- `kazan_rock.rs`: `da_kazan_rock_create_806b1500 actor[0x60 0x3EC 0x430 0x434 0x438 0x458]`
- `spike_ball.rs`: `da_gabon_rock_initialize_state_fall owner[0x348]`, `da_gabon_rock_initialize_state_roll owner[0x348]`, `da_gabon_rock_execute_state_fall listener[0x18]`, `da_gabon_rock_execute_state_bind owner[0x390 0x36C 0xB0]`, `da_gabon_rock_c_class_init object[0x60 0x3EC 0x430 0x468 0x498 0x4A0 0x4A8 0x5C0 0x5C4 0x5C8 0x5C9 0x5CC 0x5D0 0x4AC 0x6F8 0x6FC 0x700 0x701 0x704 0x708 0x5E4]`, `fn_8068c080 scene[0x38 0x40 0x3C 0x44]`, `fn_8068b860 actor[0x7C]`, `fn_8068b9f0 actor[0x468] out[0] target[0x7C]`, `fn_8068bc40 other[0xAC 0xD0] descriptor_ptr[0] actor[0x1D8 0x1DC]`
- `mechakoopa.rs`: `da_en_mecha_koopa_initialize_state_walk multi[0] object[0]`, `da_en_mecha_koopa_execute_state_walk partner[0xAC]`, `da_en_mecha_koopa_execute_state_turn multi[0]`, `da_en_mecha_koopa_post_delete name_object[0]`, `fn_80ac16d0 mecha[0]`, `fn_80ac1920 owner[0] object[0]`, `fn_80ac1bf0 holder[0x60] source[0]`, `fn_80ac2370 other[0x60] source[0]`, `da_en_mecha_koopa_hit_callback_shell this[4] owner[0xAC 0xD0 0x510 0x432 0x414 0x418 0x41C 0x420 0x424 0x428 0x42C 0x430 0x431]`
- `paragoomba.rs`: `da_en_pata_kuribo_post_draw actor[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5C8 0x5E8 0x5F8 0x70C 0x710 0x714 0x715 0x718 0x71C 0x834 0x838 0x83C 0x83D 0x840 0x844 0x85C 0x8A0 0x8D8 0x8DA 0x8E0]`, `fn_80adec50 this[0x391]`, `fn_80adee60 node[0xC]`, `fn_80adeed0 this[0x1A4]`, `fn_80adf030 other[0xAC 0xD0]`, `da_en_pata_kuribo_hit_callback_ice this[0x490 0x480] record[4] owner[0xE8]`
- `toge_tekkyu.rs`: `da_en_toge_tekkyu_create_80b12f80 base[0x60 0x540 0x556 0x670 0x674 0x678 0x679 0x67C 0x680 0x55C]`, `fn_80b13370 toge[0]`
- `huckit_crab.rs`: `fn_80a9c320 kanibo[0]`, `fn_80a9c520 other[0xAC 0xB0]`, `fn_80a9c690 this[0x348 0x63C]`
- `para_beetle.rs`: `fn_80ae0560 met[0]`, `fn_80ae06d0 actor[0x81C]`, `fn_80ae0880 base[0x820] counter[0]`, `fn_80ae0a20 base[0x820]`, `fn_80ae0b30 w89_player_kind[0]`, `alloc_pata_kuribo_actor base[0x60 0x544 0x588 0x6D4 0x7E8 0x7EC 0x7F0 0x7F1 0x7F4 0x7F8]`
- `roulet_block.rs`: `da_en_roulet_block_create_80af77b0 base[0x60 0x6B4 0x738 0x73C 0x740 0x744 0x764 0x768 0x76C 0x770 0x790]`, `fn_80af7ca0 roulet[0]`, `fn_80af8200 actor[0]`, `fn_80af8800 node[0]`, `da_en_roulet_block_post_delete this[0]`
- `waki_kokoopa_fire.rs`: `fn_807498c0 actor[0]`, `fn_80749c00 out[0 4 8]`, `da_waki_kokoopa_fire_post_draw object[0x60]`, `fn_807499d0 actor[0x3D4 0x3DC 0x3E0] slot[0] out[4]`, `fn_80749d00 actor[0]`, `fn_80749de0 actor[0]`, `fn_80749e90 actor[0]`, `fn_80749310 param_2[0x400] desc[0 4 8] object[0]`, `fn_80749c50 out[0 4 8] actor[0xB4]`
- `spike.rs`: `da_en_gabon_execute_state_appear reference[0x38 0x40] field[0x8FEA8]`, `da_en_gabon_execute_state_move reference[0x3C]`, `da_en_gabon_execute_state_attack base[0 4 8]`, `alloc_gabon_rock_actor actor[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5C8 0x5E8]`, `fn_80a5d590 gabon[0]`, `fn_80a5e2c0 point[0 4]`
- `iga_kuribo.rs`: `da_en_iga_kuribo_execute_state_sleep this[c]`, `alloc_icicle_actor actor[0x60 0x540 0x584 0x5BC 0x5F4 0x5F8 0x5FC 0x61C 0x620 0x624 0x628 0x62C 0x64C 0x650 0x66C 0x780 0x784 0x788 0x789 0x78C 0x790]`, `fn_80a7f930 iga[0]`, `fn_80a81b90 owner[0x30]`, `fn_80a803f0 actor[0x164 0x168 0x16C 0x170]`, `fn_80a804d0 owner[0]`, `fn_80a7fb50 owner[0]`
- `remocon_cannon.rs`: `da_en_remocon_cannon_create_model cannon[0]`, `da_en_remocon_cannon_set_body_color player[0x14D4]`, `da_en_remocon_cannon_undef_80a95c00 this[0]`, `fn_80af2ff0 probe[0x778]`, `fn_80af30c0 player[0x1090 0xAC]`, `fn_80af3130 probe[0x778]`, `fn_80af3210 out[0 4 8 12] cursor[0]`, `fn_80af32b0 this[0]`, `fn_80af3950 player[0x38C 0x60] multi[0] owner[0] slot[0]`, `da_en_remocon_cannon_execute_state_wait this[c]`, `da_en_remocon_cannon_execute_state_waken this[c]`, `da_en_remocon_cannon_execute_state_control cannon[0] this[0 c]`, `da_en_remocon_cannon_initialize_state_fire player[0x14D4]`, `da_en_remocon_cannon_execute_state_fire cannon[0] this[c]`, `da_en_remocon_cannon_execute_state_recover this[c]`, `da_en_remocon_cannon_effect_discharge_tail this[0] player[0xAC 0xB0 0x14D4] object[0]`, `da_en_remocon_cannon_fire_player this[4] index[0]`, `da_en_remocon_cannon_setup_guide target[0x14D4]`, `da_en_remocon_cannon_calc_tilt_pos src[0x7A4 0x7A0 0x798 0x79C] out[8 0 4]`, `da_en_remocon_cannon_execute_state_fire_end owner[0x1C]`, `da_en_remocon_cannon_c_class_init this[c 0x584 0x588 0x58C 0x5AC 0x7BC 0x800 0x838 0x83C 0x840 0x844 0x864 0x88C 0x890 0x898 0x89C 0x8A0 0x8C0 0x8C4]`, `fn_80af22f0 this[0]`, `fn_80af45b0 node[0xC]`
- `kaiten_houdai.rs`: `da_en_kaiten_houdai_c_class_init object[0x60 0x540]`, `fn_80a9af50 base[0xA04 0xA08 0xA0C 0xA10 0xA14 0xA18 0xA1C 0xA20]`, `fn_80a9af80 base[0xA04 0xA0C 0xA14 0xA1C]`, `fn_80a9aff0 slot[0xA04]`, `fn_80a9b870 slot_byte[0xC88] angle_address[0]`, `fn_80a9b1b0 actor[0] vector[4 0 8] base[0xB08 0xB0C]`, `fn_80a9b310 actor[0]`, `fn_80a9b3c0 per_slot[0xC88 0xC48 0xC50] this[0 4] manager[0x24] region[0x38 0x40 0x3C 0x44] point[0] word[0] object[0]`
- `para_bomb.rs`: `da_en_para_bomhei_c_class_init actor[0x60 0x544 0x588 0x5C0 0x5C4 0x5C8 0x5E8 0x5EC 0x5F0 0x620 0x638 0x74C 0x750 0x754 0x755 0x758 0x75C 0x760 0x7A4 0x7DC]`, `fn_80adc720 this[0xEC]`, `fn_80adc790 this[add] para[0]`
- `hammer_bro.rs`: `da_en_hammer_bros_execute_state_air_attack this[c]`, `da_en_hammer_bros_c_class_init base[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5C8 0x5E8 0x704 0x706 0x718 0x71C 0x720 0x724 0x838 0x83C 0x840 0x841 0x844 0x848 0x84C]`, `fn_80a6f3b0 other[0x420]`, `da_en_hammer_bros_hit_callback_ice collision[4] name[0]`
- `mini_goomba.rs`: `da_en_beans_kuribo_initialize_state_around player[0xB0] probe[4] this[0]`, `da_en_beans_kuribo_execute_state_around this[0] player[0xAC 0xB0 0xB4] probe[4]`, `da_en_beans_kuribo_c_class_init object[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5E4]`, `fn_80a0f020 object[0x30]`, `da_en_beans_kuribo_post_delete object[0]`, `da_en_beans_kuribo_draw_80a0d5b0 holder[0x14]`, `fn_80a0da30 holder[0] record[0]`, `fn_80a0dcc0 call1[0]`, `fn_80a0ddd0 kuribo[0]`, `fn_80a0def0 holder[0x1C]`
- `manta.rs`: `da_manta_c_class_init actor[0x60 0x3EC 0x4A0 0x4A4 0x4A8 0x4C8 0x4CC 0x4D0 0x4F0 0x4F4 0x608 0x60C 0x957 0x958 0x959 0x74A 0x74C 0x74E 0x750]`, `da_manta_create_806f0140 actor[4] player[0x2C]`, `fn_806f03e0 rider[0]`, `fn_806f1110 slot[0]`, `fn_806f1140 actor[0x954 0x752]`, `fn_806f1170 distance[0] actor[0x752] delta[0]`, `fn_806f0db0 this[0x95C 0x960] actor[0x38C] code[0] flag_out[0]`, `fn_806f0f20 this[0x718]`
- `spiny.rs`: `da_en_togezo_finalize_state_hold_jugem toge[0] this[0x5F4 0x5F8 0x5FC 0x600 0x601 0x604 0x608 0x60C 0x610]`, `alloc_toge_tekkyu_actor base[0x60 0x7F8 0x83C 0x874 0x88C 0x9B0 0x9B4 0x9B8 0x9B9 0x9BC 0x9C0 0x89C 0x9D4]`, `fn_80b14c70 this[0x9D8 0x9D4 0xAC 0xB0 0xB4 0x102] source[0x7F8 0x7FC 0x800 0x102]`, `fn_80b14f70 owner[0]`, `fn_80b147d0 this[4 0x348 0x7C4 0x77C 0xE8 0xEC 0x100 0x238 0xAC]`
- `spana.rs`: `da_spana_execute_state_wait actor[4] rider[0x390]`, `da_spana_initialize_state_move scene[0x3C]`, `da_spana_execute_state_move actor[0] scene[0x3C]`, `da_spana_c_class_init actor[0x60 0x3EC 0x3F4 0x400 0x434 0x444]`, `da_spana_set_death_info_ice_break actor[4]`, `fn_8073be40 actor[0]`
- `spiny_base.rs`: `da_en_togezo_base_create_model tog[0]`, `da_en_togezo_base_create_ice_actor stored[0 4 8]`, `da_en_togezo_base_execute_state_pipo this[0]`, `da_en_togezo_base_initialize_state_change_togezo obj[0x7C4 0xEC 0x100 0x884 0xF4 0x118 0x77C 0x61C 0x614 0x618 0x620 0x624 0x628 0x62C 0x630 0x634 0x638 0x63C 0x168 0x16C]`
- `shell.rs`: `da_en_shell_destruct this[c] actor[0x2A78]`, `da_en_shell_create_shell this[8]`, `da_en_shell_set_kick_slide digit[0] other[0xAC 0xD0] param_2[0x90 0x94]`, `da_en_shell_check_mugen_combo other[0x10D4 0xEC 0xAC 0xB0 0xB4 0x38F 0x1080]`, `da_en_shell_hit_callback_spin param_3[0x04]`, `da_en_shell_hit_callback_yoshi_hip_attk param_3[0x04]`, `da_en_shell_cull_check this[0x390]`, `da_en_shell_cull_check_shell bounds[0x38 0x3C 0x40 0x44] found[0x04] record[0x08]`, `da_en_shell_set_slide_throw_speed source[0xE8 0x38C 0x27E0]`, `da_en_shell_set_slide_kick_speed source[0xE8]`, `da_en_shell_initialize_state_carry player[0x1035 0x1090] this[0x391]`, `da_en_shell_finalize_state_slide holder[0]`, `s_f_state_virtual_id_da_en_shell_super_id node[0x30]`
- `mist_man.rs`: `da_en_mist_man_execute_state_mist_st this[0]`, `da_en_mist_man_execute_state_mist holder[0] this[0] haze_holder[0] float_holder[0]`, `da_en_mist_man_create_80ac8140 this[4 0]`, `fn_80ac8980 other[0xAC 0xD0 0x60] call1[0]`, `fn_80ac8a90 other[0xAC 0xD0 0x60] call1[0]`, `da_en_mist_man_c_class_init object[0x60 0x540 0x584 0x5BC 0x5C0 0x5C4 0x5E4]`, `fn_80ac8850 other[0xAC 0xD0 0xE8] player_ptr[0]`
- `spike_top.rs`: `da_en_toge_met_execute_state_walk entry[0x5EC 0x5F0]`, `da_en_toge_met_initialize_state_die_break this[0x391]`, `da_en_toge_met_post_delete name_object[0]`, `fn_80b10110 holder[0x14]`, `fn_80b10120 holder[0x14]`, `fn_80b10440 actor[0xB] out[0]`, `fn_80b10d50 corner[0 4] dst[0 4]`, `fn_80b10f80 head[0x5EC 0x5F0] tail[0x5EC 0x5F0]`, `fn_80b110f0 this[0x5EC 0x5F0] out[0 4]`, `fn_80b11300 source[0 4]`, `fn_80b11360 this[0x5EC 0x5F4] source[0 4]`, `fn_80b11480 this[0x5F4 0x5EC] source[0 4]`, `fn_80b11a30 actor[0x394]`, `da_en_toge_met_c_class_init object[0x60 0x540 0x584 0x5CA]`, `fn_80b115a0 base[4] desc[0 4 8 0x0C]`
- `swoop.rs`: `da_en_basa_execute_state_wait this[0x391] index[0]`, `da_en_basa_execute_state_group_wait this[0x391] offset[0]`, `fn_80a0d150 object[0x30]`, `da_en_basa_post_delete object[0]`, `da_en_basa_c_class_init object[0x60 0x540 0x544 0x548 0x5CC 0x604 0x63C 0x640 0x644 0x648 0x668 0x66C 0x670 0x674 0x678 0x698 0x6DC 0x714 0x718 0x71C 0x720 0x740 0x74C 0x75C 0x77C 0x890 0x894 0x898 0x899 0x89C 0x8A0]`
- `waki_ankoh.rs`: `da_waki_ankoh_execute_state_waki interface[0x18]`, `da_waki_ankoh_execute_state_wait interface[0x18] camera[0x38 0x40] target[0xAC]`, `fn_80746560 position[0] camera[0x38 0x40] actor[0x3E4] record[4]`, `fn_80746890 actor[0x3E4]`, `fn_80746640 actor[0x3E4] scene[0x38 0x40] list[0] spawned[0]`, `fn_80746910 camera[0x3C 0x44] out[0]`, `fn_80746f90 camera[0x44 0x3C] out[0]`, `fn_80746c20 player[0x120E] stage[0x2C] table[0 c] out[0]`, `fn_80747120 position[0 4 8]`, `fn_80746400 slot[0x2C]`
- `wrturn.rs`: `fn_80b28310 this[0]`, `fn_80b28080 slot[0x6E8]`, `fn_80b281c0 this[0] slot[0x744 0x754 0x764]`, `da_en_wrturn_execute_state_move this[0] player[0x1035]`, `fn_80b28100 this[0]`, `fn_80b27ed0 this[0x6E8 0x884] offset[0x774 0x7B8 0x7FC]`, `da_en_wrturn_c_class_init actor[0x60 0x540 0x584 0x588 0x5A8]`, `fn_80b27980 object[0xAC 0xB0 0xB4 0x1035]`
- `water_stream.rs`: `da_en_water_stream_c_class_init actor[0x60 0x528 0x52C 0x530 0x534 0x538 0x53C 0x650 0x654 0x658 0x659 0x65C 0x660]`, `fn_80b24d90 actor[0x164 0x168 0x16C 0x170]`, `fn_80b24ee0 act[0] actor[0x35C] masks[0 4]`, `fn_80b24f90 actor[0x164 0x168 0x16C 0x170]`, `fn_80b25020 actor[0]`, `fn_80b25130 position[0] angles[0]`, `fn_80b25280 player_ptr[0] slot[0] other[0x1090] rows[0]`, `fn_80b253d0 player_ptr[0] slot[0] other[0x1090] rows[0]`
- `urchin.rs`: `da_en_unizoo_initialize_state_ice_break_fall base[0xF8 0xAC 0xFC 0x100 0x104]`, `da_en_unizoo_post_delete name_object[0]`, `fn_80b175b0 out[0]`, `fn_80b17620 toggle[0] angle[0]`, `da_en_unizoo_c_class_init actor[0x60 0x524 0x528 0x548 0x58C 0x5C4 0x5C8 0x5CC 0x5EC]`, `fn_80b174f0 base[0xB0 0xE8 0xD8]`, `fn_80b173b0 base[0xDC 0xE0 0x9C 0xE4]`, `fn_80b171b0 base[0xD4 0xD8 0x84]`, `da_en_unizoo_create_80b16060 this[8 4]`, `da_en_unizoo_pre_create node[8] this[4] actor[0x5F4 0x5F0 0x628 0x614]`
- `kazan_mgr.rs`: `da_kazan_mgr_initialize_state_wait machine[0]`, `fn_806b04e0 origin[0x38 0x40 0x3C]`, `fn_806b05a0 stage[0x2C] player[0xAC 0xB0]`, `fn_806b06b0 stage[0x2C] position[0] other[0xAC]`

## To do

- The raw fields above.
- Rename rows: many address-named functions in the typed files still have none; they have not been
  judged one by one for a provable name.
- The other 78 files. Run the raw-access count again to pick the next ones.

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
- Left as they are: two effect records in `iga_kuribo.rs` set a fourth word the listing leaves as stale
  stack; `fn_80b179d0` (`urchin.rs`) differs only for a band outside 0..4, which the game routine
  does not return.
- Rename rows that read state-ID vtables as actor vtables were corrected (212 rows: `+0x8` is the
  destructor, `+0x1C` `isSameName`, `+0x2C`/`+0x30`/`+0x34` execute, finalize, initialize; some tables
  were profile records, so the function is the classInit). Check a table is the class's own before
  naming a slot from it.
- Open: 953 `fn_<address>` functions in these files have no proven name.
- Open: `w149_aim` in `src/game/enemies.rs` and `fn_80ab1d60` in `kopone.rs` translate the same
  steps.
