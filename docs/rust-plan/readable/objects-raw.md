# Raw accesses left in the objects system

Offset accesses that stay raw. `vtable` reads slots of virtual tables, `stack` a local
stack block, `data` static tables and global data, `record` plain records and parameter
blocks reached through a pointer (list nodes, out-parameters, waypoints). `object` rows
are NOT accepted: they read past the size another system gives the class.

The category of each variable comes from an analysis pass that was not re-checked row by
row. Total: record 386, vtable 227, data 101, stack 94, object 5.

## `objects/ac_cursor.rs`
- record `position`: `fn_8010f600` (2)

## `objects/big_shell.rs`
- record `angles`: `fn_80650d40` (2)
- record `position`: `fn_80650d40` (2)

## `objects/blocks/big_block.rs`
- vtable `child_vtable`: `fn_80a16f50`
- vtable `controller_vtable`: `fn_80a161b0`
- vtable `slot_vtable`: `fn_80a161b0`
- vtable `vtable`: `fn_80a17030`

## `objects/blocks/block_base.rs`
- stack `position_ptr`: `fn_80022810` (3)

## `objects/blocks/block_hatena_player.rs`
- record `delta`: `fn_80a207e0`
- stack `base`: `fn_80a20900` (6)
- vtable `vtable`: `fn_80a20900`

## `objects/blocks/block_help.rs`
- vtable `holder_vtable`: `fn_80b20f80`
- vtable `vtable`: `fn_80b20e90`

## `objects/blocks/block_mng.rs`
- record `position`: `stage_effect_position`
- record `record`: `bg_unit_effect_spawn_a` (6)

## `objects/blocks/block_staff_roll.rs`
- record `patch`: `fn_80a22710` (3)
- vtable `srt_element`: `fn_80a22820`

## `objects/blocks/block_swich.rs`
- vtable `owner_vtable`: `fn_80a23740` (3)

## `objects/blocks/block_taru.rs`
- record `node`: `fn_80654670` (2), `fn_80654a50`
- record `out`: `fn_80654880` (4)
- vtable `vtable`: `fn_80654600`

## `objects/blocks/coin_block.rs`
- stack `base`: `fn_80036ab0` (6)

## `objects/blocks/da_en_rot_block.rs`
- vtable `vtable`: `fn_80af5be0`

## `objects/blocks/light_block.rs`
- vtable `vtable`: `fn_806e87d0`

## `objects/blocks/line_kinoko_block.rs`
- record `entry`: `fn_806e9f40`, `fn_806ea030` (2)

## `objects/blocks/next_goto_block.rs`
- data `input`: `fn_80701390`

## `objects/blocks/obj_block.rs`
- stack `base`: `fn_80ad3d50` (14), `fn_80ad42e0` (9), `fn_80ad4000` (8)
- vtable `vtable`: `fn_80ad3d50` (2)

## `objects/blocks/obj_clear_block.rs`
- stack `base`: `fn_80708070` (6)

## `objects/blocks/obj_rotation_block.rs`
- vtable `child_vtable`: `fn_80ad83a0`
- vtable `sub_vtable`: `fn_80ad83a0` (2)
- vtable `vtable`: `fn_80ad8a60`

## `objects/blocks/pata_block.rs`
- vtable `holder`: `fn_80addd10`
- vtable `sub_object`: `fn_80ade3a0`
- vtable `vtable`: `fn_80ade300`, `fn_80ade450`, `fn_80addb40`, `fn_80addbd0` (3), `fn_80addd10`, `fn_80adda10`

## `objects/blocks/pow_block.rs`
- record `node`: `fn_80724580` (2)
- record `out`: `fn_80724460` (4)
- vtable `first_vtable`: `fn_807245f0`, `fn_807246d0`
- vtable `iface_vtable`: `fn_80724020`, `fn_807245f0`, `fn_807246d0`
- vtable `second_vtable`: `fn_807245f0`, `fn_807246d0`
- vtable `state_vtable`: `fn_80724020`
- vtable `vtable`: `fn_807247d0` (2)

## `objects/blocks/prop_block.rs`
- record `node`: `fn_807268c0`
- record `this`: `fn_807268c0`
- vtable `holder_vtable`: `fn_80726fc0`
- vtable `vtable`: `fn_807263d0`, `fn_80726c90`, `fn_80726fc0`, `fn_80727720`, `fn_80727a30`

## `objects/blocks/question_balloon.rs`
- data `DATA_802F4B70`: `fn_801102d0` (3)
- data `W106_DATA_80377DD4`: `fn_80110fa0` (2)
- data `base`: `fn_801126a0`
- record `event`: `fn_801111b0`, `fn_80111580`
- record `first`: `fn_80110fa0`
- record `out`: `fn_801117a0` (4)
- record `position`: `fn_80111c70` (2), `fn_801121b0` (2)
- record `second`: `fn_80110fa0`
- record `source`: `fn_801111b0` (2), `fn_80111580` (2), `fn_801117a0` (2)
- vtable `vtable`: `fn_801102d0`

## `objects/blocks/slide_block.rs`
- record `node`: `fn_80738d40` (2), `fn_80738db0`
- record `out`: `fn_80738460` (4)
- vtable `vtable`: `fn_807387a0`, `fn_807388a0`

## `objects/blocks/white_block.rs`
- vtable `vtable`: `fn_80b25f40`, `fn_80b26030`, `fn_80b265a0`, `fn_80b266e0`, `fn_80b26a10`, `fn_80b27090`, `fn_80b27170`, `fn_80b25d90` (2)

## `objects/blocks/wood_box.rs`
- vtable `vtable`: `fn_80b28f30`

## `objects/castle_ludwig_blitz.rs`
- record `record`: `fn_806ee8f0` (8)
- record `source`: `fn_806ee8d0` (2)

## `objects/cheep_cheep_team.rs`
- data `base`: `fn_80742470` (6)

## `objects/chenge_block.rs`
- data `masks`: `fn_806741e0`

## `objects/coins/capture_coin.rs`
- data `W31_COLOUR_WORDS`: `stage_block_render_apply`
- data `triple`: `stage_block_coin_models_load` (2)
- vtable `vtable`: `stage_block_actor_setup`

## `objects/coins/coin.rs`
- record `vector`: `fn_80a40630`
- stack `base`: `fn_80a3f360` (2)
- vtable `vtable`: `fn_80a404a0`, `fn_80a40630`, `fn_80a40d90`, `fn_80a41f80`, `fn_80a42060`, `fn_80a3f360`, `fn_80a3f530`

## `objects/coins/coin_angle.rs`
- vtable `holder_vtable`: `fn_80a426f0`
- vtable `inner_vtable`: `fn_80a426f0`
- vtable `vtable`: `fn_80a42bc0`, `fn_80a42300` (2)

## `objects/coins/coin_floor.rs`
- vtable `vtable`: `fn_80a439a0`, `fn_80a435c0`

## `objects/coins/coin_green.rs`
- record `owner`: `fn_80a6be30`
- record `target`: `fn_80a6be30`
- stack `base`: `fn_80a6c2f0` (2), `fn_80a6bd30` (4), `fn_80a6be90` (2)
- stack `position_base`: `fn_80a6bd30` (2)
- vtable `vtable`: `fn_80a6c2f0`, `fn_80a6c3e0` (3), `fn_80a6be30`, `fn_80a6c0e0` (2)

## `objects/coins/coin_jump.rs`
- vtable `owner`: `fn_80a44a40`

## `objects/coins/coin_red.rs`
- data `mask_table`: `fn_80af18b0`, `fn_80af19b0` (4)
- record `event_record`: `fn_80af1200` (4)
- vtable `class_vtable`: `fn_80af18b0`, `fn_80af1200`
- vtable `player_vtable`: `fn_80af15b0`, `fn_80af16a0`

## `objects/coins/collection_coin.rs`
- record `record`: `fn_80607620` (6), `fn_80607c50`

## `objects/coins/collection_coin_base.rs`
- vtable `vtable`: `fn_80608d10`, `fn_80608c40`

## `objects/coins/collection_coin_date.rs`
- record `owner`: `fn_806099a0`
- vtable `vtable`: `fn_80609370`, `fn_80609260`

## `objects/coins/red_ring.rs`
- vtable `class_vtable`: `fn_80af04a0`, `fn_80af0660`
- vtable `sub_vtable`: `fn_80af04a0`
- vtable `vtable`: `fn_80aefcf0`

## `objects/coins/star_coin.rs`
- data `EN82_DAT_803741B0`: `fn_80b07530` (2)
- record `block`: `fn_80b07c20` (3)
- record `other`: `fn_80b078c0`
- record `own_position`: `fn_80b07c20`
- record `pair`: `fn_80b078c0`
- vtable `class`: `fn_80b07ce0`, `fn_80b07650`, `fn_80b078c0`
- vtable `player_class`: `fn_80b078c0`

## `objects/da_md_actor.rs`
- data `entry`: `fn_806f3350` (4)

## `objects/fire_ball_base.rs`
- stack `box_addr`: `fn_80040de0` (3)
- vtable `class_vtable`: `fn_80040f70`
- vtable `interface_vtable`: `fn_80040f70`
- vtable `vtable`: `fn_80041a00` (2), `fn_80041ae0`

## `objects/fire_ball_pakkun.rs`
- vtable `vtable`: `fn_8067caa0`

## `objects/floor_gyration.rs`
- record `node`: `fn_80681c50` (2)

## `objects/group_id.rs`
- data `record`: `fn_8068f220` (6)
- record `spec`: `fn_8068f220` (7)

## `objects/hand_light.rs`
- record `position`: `fn_806905c0` (3)
- record `this`: `fn_806907d0`
- vtable `vtable`: `fn_80690570`

## `objects/items/fruit.rs`
- data `mode`: `fn_80a5c660` (3)
- record `position`: `fn_80a5c660`
- vtable `holder_vtable`: `fn_80a5c4b0`

## `objects/items/item.rs`
- stack `base`: `fn_80a855a0` (2), `fn_80a85a20` (2), `fn_80a85ad0` (3), `fn_80a85f10` (2), `fn_80a86070` (2), `fn_80a86160`, `fn_80a86330` (2), `fn_80a84a00` (4)
- stack `burst_base`: `fn_80a85ad0` (2)
- vtable `holder`: `fn_80a86750`, `fn_80a86a50`, `fn_80a86ed0`, `fn_80a85590`
- vtable `hook`: `fn_80a85f10` (2), `fn_80a861e0`, `fn_80a86280`, `fn_80a86330`
- vtable `object_vtable`: `fn_80a861e0`, `fn_80a86280`
- vtable `vtable`: `fn_80a861e0`, `fn_80a86280`, `fn_80a85650`, `fn_80a8a770`, `fn_80a8a850`, `fn_80a84a00` (3)

## `objects/items/item_ivy.rs`
- data `player`: `fn_80a8b130`
- vtable `animation_vtable`: `fn_80a8b3f0`, `fn_80a8b4d0`, `fn_80a8b560`
- vtable `sub_vtable`: `fn_80a8b3f0`, `fn_80a8b4d0`, `fn_80a8b560`

## `objects/items/springboard.rs`
- record `extent`: `fn_80a969c0`
- record `other`: `fn_80a96500`
- record `rec_a`: `fn_80a965d0`
- record `rec_b`: `fn_80a965d0` (2)
- stack `base`: `fn_80a96230` (2)
- vtable `controller_vtable`: `fn_80a96050`
- vtable `holder`: `fn_80a96230`
- vtable `state_vtable`: `fn_80a96050`
- vtable `vtable`: `fn_80a95e70` (2), `fn_80a973d0` (2), `fn_80a97650`, `fn_80a96230`, `fn_80a96dc0` (2), `fn_80a969c0` (2), `fn_80a965d0`, `fn_80a98050`, `fn_80a98130`

## `objects/items/stock_item.rs`
- record `record`: `fn_80642ce0` (2)
- vtable `interface`: `fn_80642f30`
- vtable `layout_vtable`: `fn_80642380`
- vtable `vtable`: `fn_80642250`

## `objects/items/stock_item_shadow.rs`
- vtable `vtable`: `fn_80644b30`, `fn_80644c40`, `fn_80644cf0`

## `objects/jr_floor_fire.rs`
- record `event`: `fn_806a8b90` (2)
- record `record`: `fn_806a8b90` (3)
- vtable `model`: `fn_806a8ee0` (2)
- vtable `other`: `fn_806a8ee0`
- vtable `other_vtable`: `fn_806a8b90`
- vtable `owner_vtable`: `fn_806a8b90`

## `objects/jr_floor_fire_mgr.rs`
- record `out`: `fn_806a8aa0` (2)

## `objects/ladder.rs`
- record `node`: `fn_806c0ed0`, `fn_806c12f0` (2)
- vtable `model`: `fn_806c12f0`
- vtable `player_model`: `fn_806c12f0` (2)

## `objects/lifts/elastic_kinoko.rs`
- record `actor`: `fn_80678280`
- record `node`: `fn_80678300` (10)

## `objects/lifts/hammer_bro_lift.rs`
- record `handle`: `fn_80ab8d50`

## `objects/lifts/ice_ashiba_water.rs`
- vtable `vtable`: `fn_80691f90`

## `objects/lifts/kinoko_lift.rs`
- record `node`: `fn_806b39b0` (2)
- record `pos`: `fn_806b3770` (2)
- record `record`: `fn_806b3bb0`
- vtable `vtable`: `fn_806b39b0` (3)

## `objects/lifts/lift_all_hit_draw.rs`
- record `point`: `fn_800be390` (2)

## `objects/lifts/lift_balance.rs`
- data `entry`: `fn_806c7c20`
- data `stage_base`: `fn_806c7c20`
- record `node`: `fn_806c7890` (4)

## `objects/lifts/lift_dokan.rs`
- vtable `vtable`: `fn_806c8810` (2)

## `objects/lifts/lift_down_on_base.rs`
- vtable `vtable`: `fn_800435d0` (2), `fn_800436b0`

## `objects/lifts/lift_down_on_normal.rs`
- record `node`: `fn_806c9940` (2), `fn_806c97d0` (2)

## `objects/lifts/lift_fall.rs`
- record `node`: `fn_806ca130` (2)

## `objects/lifts/lift_huriko.rs`
- record `base`: `fn_806cb050` (2)
- record `names`: `fn_806cae40`
- record `node`: `fn_806cb2f0` (2)
- record `position`: `fn_806cad10` (4)
- vtable `vtable`: `fn_806cb270`

## `objects/lifts/lift_line.rs`
- data `masks`: `fn_806cc990`, `fn_806cca70`
- record `node`: `fn_806cc480` (2)
- vtable `vtable`: `fn_806cca70` (2)

## `objects/lifts/lift_main.rs`
- record `out`: `fn_800437d0` (2)

## `objects/lifts/lift_normal_model_draw.rs`
- record `point`: `fn_800c0570` (3)
- stack `base`: `fn_800c0440` (2)
- vtable `vtable`: `fn_800c0440`

## `objects/lifts/lift_objbg_h_move.rs`
- data `masks`: `fn_806cd950`

## `objects/lifts/lift_objbg_v_move.rs`
- data `masks`: `fn_806ce4b0`

## `objects/lifts/lift_remocon_seesaw.rs`
- record `record`: `fn_806d22b0` (2)

## `objects/lifts/lift_remocon_trpln.rs`
- data `entry`: `fn_80ab9af0`
- record `node`: `fn_80ab9fe0` (2)
- record `record`: `fn_80ab9c10`
- vtable `vtable`: `fn_80ab9f10`, `fn_80ab9fe0`, `fn_80aba080`

## `objects/lifts/lift_remocon_xline.rs`
- record `node`: `fn_806d3680` (3)
- record `record`: `fn_806d3ac0` (2)

## `objects/lifts/lift_ride_h_move.rs`
- data `masks`: `fn_806d4b50`, `fn_806d4c10`

## `objects/lifts/lift_ride_move.rs`
- data `masks`: `fn_806d8a40`, `fn_806d8b90`
- record `node`: `fn_806d8860` (2), `fn_806d86e0` (2)
- vtable `vtable`: `fn_806d8b90`

## `objects/lifts/lift_ride_off.rs`
- record `item`: `fn_806d6950` (2)
- record `node`: `fn_806d6890` (2), `fn_806d6b70` (2), `fn_806d62c0` (2)
- record `record`: `fn_806d53f0`, `fn_806d5400` (2), `fn_806d5420`, `fn_806d5450` (8)

## `objects/lifts/lift_ride_v_move.rs`
- data `input`: `fn_806d7c40`
- data `masks`: `fn_806d7b70`

## `objects/lifts/lift_rot_half.rs`
- vtable `vtable`: `fn_80aba630`, `fn_80abaad0`

## `objects/lifts/lift_scales.rs`
- data `mask`: `fn_806da520`
- object `node`: `fn_806da520`

## `objects/lifts/lift_scales_step.rs`
- record `node`: `fn_806db6e0` (3)

## `objects/lifts/lift_seesaw.rs`
- record `node`: `fn_806dc660` (2)

## `objects/lifts/lift_slide_kinoko.rs`
- record `node`: `fn_806dda70`, `fn_806ddba0` (18), `fn_806ddd40` (4)
- vtable `vtable`: `fn_806dd1a0`

## `objects/lifts/lift_spin_rotation.rs`
- record `child`: `fn_806df820` (2)
- record `node`: `fn_806dfa60` (4)
- record `record`: `fn_806df770` (2)
- vtable `vtable`: `fn_806df820` (2)

## `objects/lifts/lift_water_wheel.rs`
- data `mask`: `fn_806e3090`
- record `node`: `fn_806e2950` (2)
- record `point`: `fn_806e2430`
- record `src`: `fn_806e3380` (2)
- stack `occupied`: `fn_806e2830` (3)

## `objects/lifts/lift_zen_shiro.rs`
- record `source`: `fn_806e6450`
- vtable `vtable`: `fn_806e6450`

## `objects/lifts/lift_zen_shiro_yogan.rs`
- vtable `vtable`: `fn_806e7010` (2)

## `objects/lifts/lift_zen_toge.rs`
- data `record`: `fn_80abb950` (7)
- vtable `vtable`: `fn_80abb8e0`, `fn_80abbb40`, `fn_80abbba0`

## `objects/lifts/line_spin_lift.rs`
- record `entry`: `fn_806eae50` (2), `fn_806eaf80` (2)

## `objects/lifts/line_train.rs`
- record `from`: `fn_806ed4e0` (2)
- record `node`: `fn_806ed160` (2)
- record `position`: `fn_806ec2b0` (2)
- record `target`: `fn_806ec6d0` (2), `fn_806ec780` (2), `fn_806ec5f0` (3)
- record `to`: `fn_806ed4e0` (2)
- vtable `holder_vtable`: `fn_806ec4a0`
- vtable `interface`: `fn_806edcd0`, `fn_806edd80`, `fn_806ed080`
- vtable `own_interface`: `fn_806edd80`
- vtable `target_vtable`: `fn_806ede70`, `fn_806ec4a0`
- vtable `vtable`: `fn_806ed4e0`, `fn_806edd80`, `fn_806ede70`, `fn_806ec4a0` (2), `fn_806ec560`, `fn_806ec830`

## `objects/lifts/nut.rs`
- record `other`: `fn_80706280`
- record `record`: `fn_807067f0` (2)
- record `this`: `fn_80706850` (2), `fn_80706280`
- vtable `interface`: `fn_80706510`, `fn_80706690`

## `objects/lifts/rail_poly.rs`
- data `player_table`: `fn_80aef130`
- data `rec_tbl`: `fn_80aef130` (2)
- record `obj`: `fn_80aef130` (2)
- record `rec`: `fn_80aef130` (3)

## `objects/lifts/rail_poly_child.rs`
- record `child`: `fn_80aec610` (2)
- vtable `vtable`: `fn_80aec610`

## `objects/lifts/rail_poly_parent.rs`
- data `player_table`: `fn_80aedd40`
- data `rec_tbl`: `fn_80aedd40` (2)
- record `obj`: `fn_80aedd40` (2)
- record `rec`: `fn_80aedd40` (4)
- vtable `object`: `fn_80aedc90`

## `objects/lifts/remo_line_lift.rs`
- record `link`: `fn_80728fe0` (2), `fn_807290d0` (2)

## `objects/lifts/remocon_balance.rs`
- data `table`: `fn_806cfe60` (2)
- record `config`: `fn_806cf400` (2)
- record `entry`: `fn_806cfd00` (2)
- record `node`: `fn_806cfb30` (3)
- record `record`: `fn_806d0780` (2)

## `objects/mini_game_balloon.rs`
- record `entry`: `fn_806f6a50`

## `objects/mini_game_balloon_stick.rs`
- record `entry`: `fn_806f80d0`

## `objects/mini_game_gun_battery_mgr_obj.rs`
- data `records`: `fn_806f8f70`
- record `record`: `fn_806f8f70`

## `objects/mini_game_wire_mesh_mgr_obj.rs`
- data `manager`: `fn_806fdc50`

## `objects/net_enemy.rs`
- vtable `vtable`: `fn_80044ff0` (2), `fn_800450d0`

## `objects/noboribou_obake.rs`
- record `holder`: `fn_80705600` (3)
- record `position`: `fn_807057c0` (2)

## `objects/obj_kinoko.rs`
- record `node`: `fn_80712130` (2)
- vtable `vtable`: `fn_80712130` (3)

## `objects/obj_move_on_ghost.rs`
- vtable `interface`: `fn_80717ef0`

## `objects/obj_snow.rs`
- vtable `interface`: `fn_8071ad90`

## `objects/obj_spin_ashiba.rs`
- data `base`: `fn_8071b990` (4)

## `objects/obj_spin_child.rs`
- data `table`: `fn_8071bc50` (15)

## `objects/obj_spin_parent.rs`
- record `child`: `fn_8071c180` (2)
- record `this`: `fn_8071bf20` (2), `fn_8071bf70` (2), `fn_8071bfe0` (6)

## `objects/palm_tree.rs`
- record `node`: `fn_8071f390` (2)
- record `position`: `fn_8071eee0` (2)
- record `source`: `fn_8071ed20`

## `objects/pipes/floor_dokan_eight.rs`
- data `table`: `fn_8067fc80` (2)
- record `node`: `fn_80680cd0` (2)

## `objects/pipes/floor_hole_dokan.rs`
- data `table`: `fn_806822b0` (4)
- record `node`: `fn_80682f40` (2)

## `objects/pipes/rot_dokan.rs`
- data `corner`: `fn_8072fe10` (3)

## `objects/pipes/rot_dokan_cannon.rs`
- record `state`: `fn_80731380` (7)

## `objects/pipes/warp_cannon.rs`
- object `manager`: `fn_8074fa80`
- object `scene`: `fn_80750090` (2)
- vtable `vtable`: `fn_8074f600`

## `objects/tag_scroll.rs`
- object `scene`: `fn_8073f000`

## `objects/tag_wind.rs`
- vtable `vtable`: `fn_8073f440`

## `objects/tarzan_tsuta.rs`
- record `node`: `fn_8073f9e0` (4)
- record `pad`: `fn_8073ff60`
- record `pointer`: `fn_80740370` (2)

## `objects/toride_kokoopa_demo.rs`
- vtable `vtable`: `fn_80744910`, `fn_807449f0`

## `objects/unit_chikuwa.rs`
- vtable `animation`: `fn_80744c50`
- vtable `model`: `fn_80744c50`
- vtable `vtable`: `fn_80744dc0`

## `objects/untei_rope.rs`
- record `point`: `fn_80745c40` (2)

## `game/bases.rs`
- data `W284_VEC_80377DC8`: `fn_800cd710` (2)
- data `view`: `stage_view`
- record `addr`: `read_f64`
- record `base`: `scan_collision_flags` (3), `advance_collision_flags` (4)
- record `cell`: `course_cell_present` (2)
- record `desc`: `register_state_desc` (9)
- record `dst`: `copy_player_record_short` (2)
- record `node`: `fn_80600160` (2), `fn_80600180` (2)
- record `params`: `register_state_desc` (8)
- record `record`: `course_ramp_mean`, `fn_807c2a_like`
- record `src`: `copy_player_record_short` (2)
- record `sub`: `fn_807c2a_like` (8)
- vtable `interface`: `set_actor_state`, `actor_state_is`, `actor_state_leave`
- vtable `vtable`: `actor_state_is`, `actor_kind_byte`
