# Readable Rust: enemies H to Z (`enemies-hz`)

The files `src/enemies/[h-z]*.rs` and `src/game/enemies.rs`. This system was split: `enemies-hz` finished
the h to q files; r to z and `src/game/enemies.rs` were handed to other sessions, so the figures below
cover h to q only.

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
| `hammer.rs` | `daHammer_c` | 9 |
| `hana_big_body.rs` | (uses other classes' views) | 1 |
| `hana_body.rs` | (uses other classes' views) | 2 |
| `hana_body_base.rs` | `dHanaBodyBase_c` | 4 |
| `hana_head.rs` | `dHanaHead_c` | 3 |
| `helpos.rs` | `daEnHelpos_c` | 1 |
| `ice_bro.rs` | `daEnIceBros_c` | 7 |
| `icicle.rs` | `daEnIcicle_c` | 19 |
| `iga_puku.rs` | `daEnIgaPuku_c` | 28 |
| `iwao.rs` | `daEnIwao_c` | 1 |
| `jimen_big_fpakkun.rs` | `daEnJimenBigFpakkun_c` | 4 |
| `jimen_big_pakkun.rs` | `daEnJimenBigPakkun_c` | 2 |
| `jimen_pakkun.rs` | `daEnJimenPakkun_c` | 10 |
| `kanitama.rs` | `daEnKanitama_c` | 7 |
| `keronpa_fire.rs` | `daKeronpaFire_c` | 11 |
| `koopa_door.rs` | `daEnKoopaDoor_c` | 8 |
| `lakitu_spawner.rs` | `daEnWakiJugem_c` | 12 |
| `large_barnar.rs` | `daEnLargeBarnar_c` | 12 |
| `large_kuribo.rs` | `daEnLargeKuribo_c` | 5 |
| `lw.rs` | `daEnLw_c` | 10 |
| `madopu.rs` | `daEnMadopu_c` | 1 |
| `magnum_kild.rs` | `daEnMagnumKild_c` | 1 |
| `magnum_killer.rs` | `daEnKiller_c` | 1 |
| `manta_mgr.rs` | `daMantaMgr_c` | 9 |
| `manta_mgr2.rs` | `daMantaMgr2_c` | 12 |
| `maruta.rs` | `daEnMaruta_c` | 9 |
| `mega_hammer.rs` | `daMegaHammer_c` | 8 |
| `monty_mole.rs` | `daEnChoropu_c` | 32 |
| `mouse.rs` | `daEnMouse_c` | 35 |
| `muncher.rs` | `daEnBlackPakkun_c` | 10 |
| `obake_door.rs` | `daEnObakeDoor_c` | 6 |
| `obj_pol_toride.rs` | `daEnObjPolToride_c` | 1 |
| `oneway_gate.rs` | `daEnOnewayGate_c` | 16 |
| `op.rs` | `daEnOP_c` | 18 |
| `op_needle_d.rs` | `daEnOPNeedleD_c` | 1 |
| `op_needle_l.rs` | `daEnOPNeedleL_c` | 1 |
| `op_needle_ud.rs` | `daEnOPNeedleUD_c` | 6 |
| `para_bomb_spawner.rs` | `daWakiParabom_c` | 9 |
| `piranha_plant_ground_base.rs` | `daEnJimenPakkunBase_c` | 19 |
| `piranha_plant_pipe.rs` | `daEnDpakkun_c` | 7 |
| `piranha_plant_pipe_base.rs` | `daEnDpakkunBase_c` | 20 |

Layouts are in `layouts/enemies-hz/`, proposed names in `docs/rust-plan/renames/enemies-hz.tsv`.
Each batch passed the type check. No gate or lockstep run yet.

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
- `large_barnar`, `piranha_plant_pipe`: chain walk recursed on the sixth link, not the fifth.
- `daMantaMgr_c`: record count read once; the listing re-reads it each pass.
- `daKeronpaFire_c`: clamp tested the word's sign, not the low halfword's.
- `daEnWakiJugem_c`: helper dropped the spawned marker it returns.
- `daEnMouse_c`: claimed word written to an indexed slot instead of the fixed head.
- `daEnIgaPuku_c`: NaN speed took the wrong aim path.
- `daEnJimenPakkunBase_c`: quake death stored a table word instead of the call result; ice break
  stored the fall limit at `+0x274` instead of 0.
- `daEnDpakkunBase_c`: a NaN corner counted as inside.
- `daEnIcicle_c`: vtable word not re-read after the first call.
- `daEnMaruta_c`: NaN reach skipped the square root.
- `daEnKanitama_c`: dropped return value.

## Raw accesses left in h to q

868 offset accesses. None is a field of an object whose class and layout are proven:

- 307: pointers computed locally: array elements, stack records, scene blocks, objects of unproven class
- 217: pointer parameters: vectors, angles, records, or objects whose class is not proven
- 147: vtable slot reads
- 104: fixed global addresses (no object)
- 93: constructor writes into embedded sub-objects that have no layout of their own

Per file: `kaiten_houdai` 39, `keronpa` 38, `hnswich` 36, `koopa_troopa` 31, `monty_mole` 31, `mechakoopa` 29, `jellybeam` 28, `pokey` 28, `large_barnar` 26, `mist_man` 25, `kopone` 23, `manta_mgr` 23, `mouse` 23, `hana_body_base` 21, `lakitu` 21, `op` 21, `op_needle_ud` 21, `mini_goomba` 20, `podoboo` 20, `polter` 20, `manta_mgr2` 19, `manta` 18, `piranha_plant_water` 17, `paragoomba` 16, `iga_kuribo` 15, `kazan_mgr` 15, `para_beetle` 15, `lakitu_body` 14, `kazan_rock` 13, `kild` 13, `land_barrel` 13, `icicle_big` 12, `monty_mole_manhole` 12, `hammer_bro` 11, `hana_head` 10, `icicle` 10, `iga_puku` 10, `mega_hammer` 10, `maruta` 8, `para_bomb_spawner` 8, `piranha_plant_ground_base` 8, `huckit_crab` 7, `lakitu_spawner` 6, `lw` 6, `obj_pol_toride` 6, `para_bomb` 6, `piranha_plant_pipe_base` 6, `hammer` 5, `ice_bro` 5, `op_needle_d` 5, `op_needle_l` 5, `keronpa_fire` 3, `muncher` 3, `pokey_el` 3, `jimen_pakkun` 2, `kanitama` 2, `koopa_door` 2, `hana_body` 1, `jimen_big_fpakkun` 1, `jimen_big_pakkun` 1, `koopa_paratroopa` 1, `large_kuribo` 1.

Not proven, so not typed: `dHanaBodyBase_c` in `hana_body_base.rs` (its layout is shared with `stage.rs`
and `wiggler.rs` and was left alone), and the class behind some functions in `op_needle_ud.rs` and
`koopa_troopa.rs`.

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
- Open: 537 `fn_<address>` functions in the h to q files have no proven name.
- Open: `w149_aim` in `src/game/enemies.rs` and `fn_80ab1d60` in `kopone.rs` translate the same
  steps.

## Pointer-origin pass (h to q)

The `variable + offset` accesses in the h to q files went from 392 to 283 after tracing each pointer to
its caller or allocator. The `Raw accesses left` section above predates this pass. What is left:

- Words inside a sized sub-object field (mostly constructor writes) whose class has no layout.
- Caller-supplied or searched-by-id pointers whose class the code does not prove.
- Module data, the stage and scene blocks and material nodes, which have no layout.
- A field that exists with another shape: a byte read of a `bool` or wider field, a computed
  index into an array (`mouse`, `manta`), or a field missing from a layout another system owns
  (`daPlBase_c`, the `0x80429E00` scene views).
