# Raw accesses left in the objects system

All of these are to memory that is not an object, and stay raw: `vtable` reads slots of
virtual tables, `stack` a local stack block, `data` static tables, constant vectors, pad
masks and other global data. No layout describes them.

The category of each variable comes from an analysis pass that was not re-checked row by
row. Total: vtable 227, data 101, stack 94.

## `objects/blocks/big_block.rs`
- vtable `child_vtable`: `fn_80a16f50`
- vtable `controller_vtable`: `fn_80a161b0`
- vtable `slot_vtable`: `fn_80a161b0`
- vtable `vtable`: `fn_80a17030`

## `objects/blocks/block_base.rs`
- stack `position_ptr`: `fn_80022810` (3)

## `objects/blocks/block_hatena_player.rs`
- stack `base`: `fn_80a20900` (6)
- vtable `vtable`: `fn_80a20900`

## `objects/blocks/block_help.rs`
- vtable `holder_vtable`: `fn_80b20f80`
- vtable `vtable`: `fn_80b20e90`

## `objects/blocks/block_staff_roll.rs`
- vtable `srt_element`: `fn_80a22820`

## `objects/blocks/block_swich.rs`
- vtable `owner_vtable`: `fn_80a23740` (3)

## `objects/blocks/block_taru.rs`
- vtable `vtable`: `fn_80654600`

## `objects/blocks/coin_block.rs`
- stack `base`: `fn_80036ab0` (6)

## `objects/blocks/da_en_rot_block.rs`
- vtable `vtable`: `fn_80af5be0`

## `objects/blocks/light_block.rs`
- vtable `vtable`: `fn_806e87d0`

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
- vtable `first_vtable`: `fn_807245f0`, `fn_807246d0`
- vtable `iface_vtable`: `fn_80724020`, `fn_807245f0`, `fn_807246d0`
- vtable `second_vtable`: `fn_807245f0`, `fn_807246d0`
- vtable `state_vtable`: `fn_80724020`
- vtable `vtable`: `fn_807247d0` (2)

## `objects/blocks/prop_block.rs`
- vtable `holder_vtable`: `fn_80726fc0`
- vtable `vtable`: `fn_807263d0`, `fn_80726c90`, `fn_80726fc0`, `fn_80727720`, `fn_80727a30`

## `objects/blocks/question_balloon.rs`
- data `DATA_802F4B70`: `fn_801102d0` (3)
- data `W106_DATA_80377DD4`: `fn_80110fa0` (2)
- data `base`: `fn_801126a0`
- vtable `vtable`: `fn_801102d0`

## `objects/blocks/slide_block.rs`
- vtable `vtable`: `fn_807387a0`, `fn_807388a0`

## `objects/blocks/white_block.rs`
- vtable `vtable`: `fn_80b25f40`, `fn_80b26030`, `fn_80b265a0`, `fn_80b266e0`, `fn_80b26a10`, `fn_80b27090`, `fn_80b27170`, `fn_80b25d90` (2)

## `objects/blocks/wood_box.rs`
- vtable `vtable`: `fn_80b28f30`

## `objects/cheep_cheep_team.rs`
- data `base`: `fn_80742470` (6)

## `objects/chenge_block.rs`
- data `masks`: `fn_806741e0`

## `objects/coins/capture_coin.rs`
- data `W31_COLOUR_WORDS`: `stage_block_render_apply`
- data `triple`: `stage_block_coin_models_load` (2)
- vtable `vtable`: `stage_block_actor_setup`

## `objects/coins/coin.rs`
- stack `base`: `fn_80a3f360` (2)
- vtable `vtable`: `fn_80a404a0`, `fn_80a40630`, `fn_80a40d90`, `fn_80a41f80`, `fn_80a42060`, `fn_80a3f360`, `fn_80a3f530`

## `objects/coins/coin_angle.rs`
- vtable `holder_vtable`: `fn_80a426f0`
- vtable `inner_vtable`: `fn_80a426f0`
- vtable `vtable`: `fn_80a42bc0`, `fn_80a42300` (2)

## `objects/coins/coin_floor.rs`
- vtable `vtable`: `fn_80a439a0`, `fn_80a435c0`

## `objects/coins/coin_green.rs`
- stack `base`: `fn_80a6c2f0` (2), `fn_80a6bd30` (4), `fn_80a6be90` (2)
- stack `position_base`: `fn_80a6bd30` (2)
- vtable `vtable`: `fn_80a6c2f0`, `fn_80a6c3e0` (3), `fn_80a6be30`, `fn_80a6c0e0` (2)

## `objects/coins/coin_jump.rs`
- vtable `owner`: `fn_80a44a40`

## `objects/coins/coin_red.rs`
- data `mask_table`: `fn_80af18b0`, `fn_80af19b0` (4)
- vtable `class_vtable`: `fn_80af18b0`, `fn_80af1200`
- vtable `player_vtable`: `fn_80af15b0`, `fn_80af16a0`

## `objects/coins/collection_coin_base.rs`
- vtable `vtable`: `fn_80608d10`, `fn_80608c40`

## `objects/coins/collection_coin_date.rs`
- vtable `vtable`: `fn_80609370`, `fn_80609260`

## `objects/coins/red_ring.rs`
- vtable `class_vtable`: `fn_80af04a0`, `fn_80af0660`
- vtable `sub_vtable`: `fn_80af04a0`
- vtable `vtable`: `fn_80aefcf0`

## `objects/coins/star_coin.rs`
- data `EN82_DAT_803741B0`: `fn_80b07530` (2)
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

## `objects/group_id.rs`
- data `record`: `fn_8068f220` (6)

## `objects/hand_light.rs`
- vtable `vtable`: `fn_80690570`

## `objects/items/fruit.rs`
- data `mode`: `fn_80a5c660` (3)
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
- stack `base`: `fn_80a96230` (2)
- vtable `controller_vtable`: `fn_80a96050`
- vtable `holder`: `fn_80a96230`
- vtable `state_vtable`: `fn_80a96050`
- vtable `vtable`: `fn_80a95e70` (2), `fn_80a973d0` (2), `fn_80a97650`, `fn_80a96230`, `fn_80a96dc0` (2), `fn_80a969c0` (2), `fn_80a965d0`, `fn_80a98050`, `fn_80a98130`

## `objects/items/stock_item.rs`
- vtable `interface`: `fn_80642f30`
- vtable `layout_vtable`: `fn_80642380`
- vtable `vtable`: `fn_80642250`

## `objects/items/stock_item_shadow.rs`
- vtable `vtable`: `fn_80644b30`, `fn_80644c40`, `fn_80644cf0`

## `objects/jr_floor_fire.rs`
- vtable `model`: `fn_806a8ee0` (2)
- vtable `other`: `fn_806a8ee0`
- vtable `other_vtable`: `fn_806a8b90`
- vtable `owner_vtable`: `fn_806a8b90`

## `objects/ladder.rs`
- vtable `model`: `fn_806c12f0`
- vtable `player_model`: `fn_806c12f0` (2)

## `objects/lifts/ice_ashiba_water.rs`
- vtable `vtable`: `fn_80691f90`

## `objects/lifts/kinoko_lift.rs`
- vtable `vtable`: `fn_806b39b0` (3)

## `objects/lifts/lift_balance.rs`
- data `entry`: `fn_806c7c20`
- data `stage_base`: `fn_806c7c20`

## `objects/lifts/lift_dokan.rs`
- vtable `vtable`: `fn_806c8810` (2)

## `objects/lifts/lift_down_on_base.rs`
- vtable `vtable`: `fn_800435d0` (2), `fn_800436b0`

## `objects/lifts/lift_huriko.rs`
- vtable `vtable`: `fn_806cb270`

## `objects/lifts/lift_line.rs`
- data `masks`: `fn_806cc990`, `fn_806cca70`
- vtable `vtable`: `fn_806cca70` (2)

## `objects/lifts/lift_normal_model_draw.rs`
- stack `base`: `fn_800c0440` (2)
- vtable `vtable`: `fn_800c0440`

## `objects/lifts/lift_objbg_h_move.rs`
- data `masks`: `fn_806cd950`

## `objects/lifts/lift_objbg_v_move.rs`
- data `masks`: `fn_806ce4b0`

## `objects/lifts/lift_remocon_trpln.rs`
- data `entry`: `fn_80ab9af0`
- vtable `vtable`: `fn_80ab9f10`, `fn_80ab9fe0`, `fn_80aba080`

## `objects/lifts/lift_ride_h_move.rs`
- data `masks`: `fn_806d4b50`, `fn_806d4c10`

## `objects/lifts/lift_ride_move.rs`
- data `masks`: `fn_806d8a40`, `fn_806d8b90`
- vtable `vtable`: `fn_806d8b90`

## `objects/lifts/lift_ride_v_move.rs`
- data `input`: `fn_806d7c40`
- data `masks`: `fn_806d7b70`

## `objects/lifts/lift_rot_half.rs`
- vtable `vtable`: `fn_80aba630`, `fn_80abaad0`

## `objects/lifts/lift_scales.rs`
- data `mask`: `fn_806da520`

## `objects/lifts/lift_slide_kinoko.rs`
- vtable `vtable`: `fn_806dd1a0`

## `objects/lifts/lift_spin_rotation.rs`
- vtable `vtable`: `fn_806df820` (2)

## `objects/lifts/lift_water_wheel.rs`
- data `mask`: `fn_806e3090`
- stack `occupied`: `fn_806e2830` (3)

## `objects/lifts/lift_zen_shiro.rs`
- vtable `vtable`: `fn_806e6450`

## `objects/lifts/lift_zen_shiro_yogan.rs`
- vtable `vtable`: `fn_806e7010` (2)

## `objects/lifts/lift_zen_toge.rs`
- data `record`: `fn_80abb950` (7)
- vtable `vtable`: `fn_80abb8e0`, `fn_80abbb40`, `fn_80abbba0`

## `objects/lifts/line_train.rs`
- vtable `holder_vtable`: `fn_806ec4a0`
- vtable `interface`: `fn_806edcd0`, `fn_806edd80`, `fn_806ed080`
- vtable `own_interface`: `fn_806edd80`
- vtable `target_vtable`: `fn_806ede70`, `fn_806ec4a0`
- vtable `vtable`: `fn_806ed4e0`, `fn_806edd80`, `fn_806ede70`, `fn_806ec4a0` (2), `fn_806ec560`, `fn_806ec830`

## `objects/lifts/nut.rs`
- vtable `interface`: `fn_80706510`, `fn_80706690`

## `objects/lifts/rail_poly.rs`
- data `player_table`: `fn_80aef130`
- data `rec_tbl`: `fn_80aef130` (2)

## `objects/lifts/rail_poly_child.rs`
- vtable `vtable`: `fn_80aec610`

## `objects/lifts/rail_poly_parent.rs`
- data `player_table`: `fn_80aedd40`
- data `rec_tbl`: `fn_80aedd40` (2)
- vtable `object`: `fn_80aedc90`

## `objects/lifts/remocon_balance.rs`
- data `table`: `fn_806cfe60` (2)

## `objects/mini_game_gun_battery_mgr_obj.rs`
- data `records`: `fn_806f8f70`

## `objects/mini_game_wire_mesh_mgr_obj.rs`
- data `manager`: `fn_806fdc50`

## `objects/net_enemy.rs`
- vtable `vtable`: `fn_80044ff0` (2), `fn_800450d0`

## `objects/obj_kinoko.rs`
- vtable `vtable`: `fn_80712130` (3)

## `objects/obj_move_on_ghost.rs`
- vtable `interface`: `fn_80717ef0`

## `objects/obj_snow.rs`
- vtable `interface`: `fn_8071ad90`

## `objects/obj_spin_ashiba.rs`
- data `base`: `fn_8071b990` (4)

## `objects/obj_spin_child.rs`
- data `table`: `fn_8071bc50` (15)

## `objects/pipes/floor_dokan_eight.rs`
- data `table`: `fn_8067fc80` (2)

## `objects/pipes/floor_hole_dokan.rs`
- data `table`: `fn_806822b0` (4)

## `objects/pipes/rot_dokan.rs`
- data `corner`: `fn_8072fe10` (3)

## `objects/pipes/warp_cannon.rs`
- vtable `vtable`: `fn_8074f600`

## `objects/tag_wind.rs`
- vtable `vtable`: `fn_8073f440`

## `objects/toride_kokoopa_demo.rs`
- vtable `vtable`: `fn_80744910`, `fn_807449f0`

## `objects/unit_chikuwa.rs`
- vtable `animation`: `fn_80744c50`
- vtable `model`: `fn_80744c50`
- vtable `vtable`: `fn_80744dc0`

## `game/bases.rs`
- data `W284_VEC_80377DC8`: `fn_800cd710` (2)
- data `view`: `stage_view`
- vtable `interface`: `set_actor_state`, `actor_state_is`, `actor_state_leave`
- vtable `vtable`: `actor_state_is`, `actor_kind_byte`
