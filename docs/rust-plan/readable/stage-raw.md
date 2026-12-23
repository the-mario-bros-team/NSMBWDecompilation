# Raw accesses left in the stage files

One row per function and base pointer that is still read or written without a view, apart from
module data, constants and hardware at fixed addresses. 265 rows are not object fields.
63 rows, marked OPEN, address an object in a way the views do not cover yet.

| file | function | base | why |
|---|---|---|---|
| `stage/attention.rs` | `fn_80069240` | `this` | OPEN: offset computed at run time or held in a named constant |
| `stage/balloon_mng.rs` | `fn_8006c0e0` | `slot` | u32 id word in a five-entry table inside the balloon manager |
| `stage/balloon_mng.rs` | `fn_8006c120` | `slot` | u32 id word in a five-entry table inside the balloon manager |
| `stage/battle_kinopio.rs` | `fn_8064c620` | `found` | resource lookup result, only word 0xC is read |
| `stage/belt_needle.rs` | `fn_8064de60` | `table` | float constant table at 0x807C8678 |
| `stage/bg.rs` | `fn_80077020` | `heap` | OPEN: vtable pointer or first word |
| `stage/bg.rs` | `fn_80078410` | `used` | byte flag array inside dBg_c |
| `stage/bg.rs` | `fn_80077d80` | `node` | vtable handle released through vtable+0x08 |
| `stage/bg.rs` | `fn_80077d80` | `slot` | u32 handle cell |
| `stage/bg.rs` | `fn_80077060` | `this` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg.rs` | `fn_80077060` | `base` | u32 word row inside dBg_c |
| `stage/bg.rs` | `fn_80077650` | `cell` | u16 BG cell (tile id halfword) |
| `stage/bg.rs` | `fn_80077a00` | `name` | byte string (BG unit name) |
| `stage/bg.rs` | `fn_80078d00` | `table` | float constant table |
| `stage/bg.rs` | `fn_8007bef0` | `cell` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg.rs` | `fn_800775a0` | `cell` | u16 BG cell (tile id halfword) |
| `stage/bg.rs` | `fn_80077eb0` | `name` | byte string (BG unit name) |
| `stage/bg.rs` | `fn_80077860` | `cell` | u16 tile cell |
| `stage/bg.rs` | `fn_80077730` | `out_tile` | u16 out-parameter |
| `stage/bg.rs` | `fn_80077730` | `out_mask` | u16 out-parameter |
| `stage/bg.rs` | `fn_80077730` | `out_index` | u16 out-parameter |
| `stage/bg.rs` | `fn_80079e80` | `tile` | course tile table of 0x10-byte entries walked by index |
| `stage/bg.rs` | `fn_8007cd70` | `dst` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg.rs` | `fn_8007cd70` | `src` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_actor_manager.rs` | `fn_8007ea80` | `handle` | u32 actor handle cell |
| `stage/bg_ctr.rs` | `bg_scene_follow_layers` | `rider` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_ctr.rs` | `add_rider` | `slot` | u32 rider handle slot in a four-entry array |
| `stage/bg_ctr.rs` | `fn_8007f9b0` | `owner` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_ctr.rs` | `fn_8007fd80` | `tile` | u16 angle halfword |
| `stage/bg_global.rs` | `load_bg_units` | `base` | u32 handle row for one stage in dBgGlobal_c |
| `stage/bg_global.rs` | `load_bg_units` | `name` | byte string |
| `stage/bg_global.rs` | `load_bg_units` | `tex_slot` | u32 handle slot |
| `stage/bg_global.rs` | `load_bg_units` | `mesh_slot` | u32 handle slot |
| `stage/bg_global.rs` | `create_bg_unit_models` | `layer_slot` | u32 handle slot |
| `stage/bg_global.rs` | `create_bg_unit_models` | `model_slot` | u32 handle slot |
| `stage/bg_global.rs` | `create_bg_unit_models` | `res_slot` | u32 handle slot |
| `stage/bg_global.rs` | `bg_unit_u16` | `table` | u16 table |
| `stage/bg_global.rs` | `bg_manager_construct` | `name` | byte string |
| `stage/bg_parameter.rs` | `create_bg_scene` | `scene` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_parameter.rs` | `alloc_tile_buffers` | `cursor` | u16 tile buffer cursor |
| `stage/bg_parameter.rs` | `free_tile_buffers` | `slot` | u32 handle slot |
| `stage/bg_parameter.rs` | `free_tile_buffer` | `slot` | u32 handle slot |
| `stage/bg_tex.rs` | `bg_tilemap_init` | `allocator` | OPEN: vtable pointer or first word |
| `stage/bg_tex.rs` | `bg_tilemap_release` | `tilemap` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_tex.rs` | `bg_tilemap_set` | `data` | u16 BG cell array |
| `stage/bg_tex.rs` | `bg_tilemap_set_at` | `cell` | u16 BG cell |
| `stage/bg_tex_mng.rs` | `stage_anim_entry_step` | `frames` | byte frame table |
| `stage/bg_tex_mng.rs` | `stage_tex_manager_destroy` | `this` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_tex_mng.rs` | `stage_tex_manager_init` | `allocator` | OPEN: vtable pointer or first word |
| `stage/bg_tex_mng.rs` | `stage_tex_manager_init` | `name` | byte string |
| `stage/bg_tex_mng.rs` | `stage_tex_anim_add` | `name` | byte string |
| `stage/bg_tex_mng.rs` | `bg_unit_tile_blit` | `dst_cursor` | u16 texture cursor |
| `stage/bg_tex_mng.rs` | `bg_unit_tile_blit` | `source` | u16 source tile block |
| `stage/bg_unit.rs` | `bg_unit_model_create` | `allocator` | OPEN: vtable pointer or first word |
| `stage/bg_unit.rs` | `bg_unit_model_clear` | `table` | byte table inside dBgUnit_c |
| `stage/bg_unit.rs` | `bg_unit_model_clear` | `cursor` | u32 words inside dBgUnit_c |
| `stage/bg_unit.rs` | `bg_unit_model_alloc_palette` | `block` | u16 palette block |
| `stage/bg_unit.rs` | `bg_unit_model_tile_at` | `out_index` | out-parameter |
| `stage/bg_unit.rs` | `bg_unit_model_resolve_names` | `model` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_unit.rs` | `bg_unit_tile_layer_upload` | `layer` | u16 layer command stream |
| `stage/bg_unit.rs` | `bg_unit_tile_layer_upload` | `desc_ptr` | OPEN: offset computed at run time or held in a named constant |
| `stage/bg_unit.rs` | `bg_unit_tile_layer_upload` | `mesh` | byte mesh data |
| `stage/bg_unit.rs` | `fn_80084690` | `read_u32(desc + DESC_DATA)` | byte mesh data |
| `stage/bg_unit.rs` | `fn_80084690` | `desc` | OPEN: offset computed at run time or held in a named constant |
| `stage/big_hana_mgr.rs` | `fn_806514d0` | `created` | u32 handle slot |
| `stage/big_pile_mng.rs` | `fn_8001f6c0` | `slot` | u32 handle slot |
| `stage/big_pile_mng.rs` | `fn_8001f740` | `slot` | u32 handle slot |
| `stage/block_wind_tag.rs` | `fn_80656570` | `interface` | OPEN: vtable pointer or first word |
| `stage/block_wind_tag.rs` | `fn_80656500` | `record` | u32 handle slot |
| `stage/b_gpolygon.rs` | `fn_806488e0` | `driver` | vtable handle sound driver record |
| `stage/b_gpolygon.rs` | `fn_80648aa0` | `driver` | vtable handle sound driver record |
| `stage/b_gpolygon.rs` | `fn_806485c0` | `driver` | vtable handle sound driver record |
| `stage/chukan_point.rs` | `fn_806751f0` | `target` | vtable handle state target |
| `stage/chukan_point.rs` | `fn_806752a0` | `slot_pointer` | byte player slot |
| `stage/chukan_point.rs` | `fn_806753b0` | `target` | vtable handle state target |
| `stage/chukan_point.rs` | `fn_806753b0` | `slot_pointer` | byte player slot |
| `stage/chukan_point.rs` | `fn_806753b0` | `actor_slot` | byte actor slot |
| `stage/chukan_point.rs` | `fn_80675620` | `slot_pointer` | byte player slot |
| `stage/da_mask.rs` | `fn_80125670` | `addr` | float constant table |
| `stage/da_mask.rs` | `fn_80126310` | `pose` | out-parameter |
| `stage/da_mask.rs` | `fn_80126310` | `out_x` | out-parameter |
| `stage/da_mask.rs` | `fn_80126310` | `out_z` | out-parameter |
| `stage/draw_shadow_model.rs` | `stage_block_render_setup` | `owner` | vtable handle render owner |
| `stage/d_mask.rs` | `fn_800cb5b0` | `object` | OPEN: vtable pointer or first word |
| `stage/ef.rs` | `ddyl_path_vtable_call` | `owner` | vtable handle loader object |
| `stage/ef.rs` | `ddyl_path_vtable_call_b` | `owner` | vtable handle loader object |
| `stage/ef.rs` | `ddyl_loader_vtable_call` | `owner` | vtable handle loader object |
| `stage/ef.rs` | `ddyl_loader_vtable_call_b` | `owner` | vtable handle loader object |
| `stage/eff_ice_frag.rs` | `stage_block_four_segment_angles_clear` | `cursor` | u16 angle table |
| `stage/eff_wan_chain.rs` | `stage_block_six_segment_angles_clear` | `cursor` | u16 angle table |
| `stage/eff_water_splash.rs` | `stage_block_waterwave_step` | `owner` | vtable handle embedded state object |
| `stage/eff_water_splash.rs` | `stage_block_waterwave_effect` | `owner` | vtable handle embedded state object |
| `stage/fader.rs` | `fn_800b0a20` | `scene` | OPEN: vtable pointer or first word |
| `stage/fader.rs` | `fn_800b0a90` | `scene` | OPEN: vtable pointer or first word |
| `stage/fader.rs` | `fn_800b0b00` | `scene` | OPEN: vtable pointer or first word |
| `stage/far_bg.rs` | `fn_80117a10` | `columns` | out-parameter |
| `stage/far_bg.rs` | `fn_80117a10` | `rows` | out-parameter |
| `stage/far_bg.rs` | `fn_801191e0` | `object` | OPEN: vtable pointer or first word |
| `stage/far_bg.rs` | `fn_80117c50` | `name` | byte string |
| `stage/far_bg.rs` | `fn_80116430` | `effect` | vtable handle effect model |
| `stage/far_bg.rs` | `fn_80116430` | `cell` | resource handle (+0x24 i32 count) |
| `stage/far_bg.rs` | `fn_80117dc0` | `slot` | u32 handle slot |
| `stage/far_bg.rs` | `fn_80117dc0` | `controller` | OPEN: offset computed at run time or held in a named constant |
| `stage/far_bg_hio.rs` | `fn_80115a90` | `record` | OPEN: offset computed at run time or held in a named constant |
| `stage/flag_ctrl.rs` | `fn_800b0fd0` | `table` | u16 table |
| `stage/flag_obj.rs` | `fn_8067e640` | `info` | vtable handle byte |
| `stage/flag_obj.rs` | `fn_8067dc50` | `handle` | vtable handle byte |
| `stage/gear_gyration.rs` | `fn_8068eb80` | `offset` | u16 stream |
| `stage/gear_gyration.rs` | `fn_8068e0b0` | `link` | u16 row |
| `stage/gear_gyration.rs` | `fn_8068e0b0` | `flags` | u32 row |
| `stage/ice.rs` | `fn_8011dcf0` | `name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011e020` | `other_name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011e020` | `own_name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011e1a0` | `other_name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011e1a0` | `own_name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011e420` | `own_name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011e420` | `other_name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011ee80` | `out` | out-parameter |
| `stage/ice.rs` | `fn_8011eef0` | `out` | out-parameter |
| `stage/ice.rs` | `fn_8011eef0` | `id_out` | out-parameter |
| `stage/ice.rs` | `fn_8011eef0` | `name` | vtable handle byte |
| `stage/ice.rs` | `fn_8011efe0` | `out` | out-parameter |
| `stage/ice.rs` | `fn_8011f630` | `object` | OPEN: offset computed at run time or held in a named constant |
| `stage/ice.rs` | `fn_8011c040` | `source` | u32 row |
| `stage/ice.rs` | `fn_8011ca90` | `out` | out-parameter |
| `stage/intermittent.rs` | `fn_80694860` | `part` | vtable handle part |
| `stage/intermittent.rs` | `fn_80694eb0` | `entry` | u32 handle slot |
| `stage/intermittent.rs` | `fn_80695170` | `target` | u32 handle slot |
| `stage/ka_dr.rs` | `fn_800bc140` | `slot` | u32 handle slot |
| `stage/ka_dr.rs` | `fn_800bc140` | `matrix` | u32 row |
| `stage/kinoko_kasa_draw.rs` | `fn_800bc4c0` | `node` | vtable handle node |
| `stage/kinoko_kasa_draw.rs` | `fn_800bc6b0` | `source` | u32 row |
| `stage/light.rs` | `fn_800c0ae0` | `flags` | u32 handle slot |
| `stage/light.rs` | `fn_800c0bf0` | `key` | out-parameter |
| `stage/light_base.rs` | `fn_80061a80` | `receiver` | vtable handle receiver |
| `stage/light_base.rs` | `fn_80061ef0` | `child` | vtable handle child |
| `stage/light_base.rs` | `fn_80061fd0` | `object` | OPEN: vtable pointer or first word |
| `stage/line_mng.rs` | `fn_800c1700` | `cursor` | u32 table |
| `stage/line_mng.rs` | `fn_800c1740` | `cursor` | u32 table |
| `stage/line_mng.rs` | `fn_800c19e0` | `slope` | out-parameter |
| `stage/line_mng.rs` | `fn_800c19e0` | `intercept` | out-parameter |
| `stage/line_mng.rs` | `fn_800c1810` | `source` | u32 table |
| `stage/line_mng.rs` | `fn_800c1c80` | `out` | out-parameter |
| `stage/mask_mng.rs` | `camera_value_store` | `out` | out-parameter |
| `stage/mask_mng.rs` | `stage_point_section_code` | `camera` | OPEN: offset computed at run time or held in a named constant |
| `stage/mask_mng.rs` | `fn_800cd610` | `first` | OPEN: vtable pointer or first word |
| `stage/mask_mng.rs` | `fn_800cd610` | `second` | OPEN: vtable pointer or first word |
| `stage/md_camera.rs` | `fn_807a84b0` | `holder` | u32 handle slot |
| `stage/md_camera.rs` | `fn_807a84b0` | `table` | u32 table |
| `stage/multi_mng.rs` | `fn_800ce940` | `this` | OPEN: offset computed at run time or held in a named constant |
| `stage/multi_mng.rs` | `fn_800ce950` | `entry` | u32 row |
| `stage/multi_mng.rs` | `fn_800ce9d0` | `entry` | u32 row |
| `stage/multi_mng.rs` | `fn_800cea20` | `entry` | u32 row |
| `stage/multi_mng.rs` | `fn_800ceb80` | `offset` | u8 row |
| `stage/nice_boat.rs` | `fn_80703dc0` | `p` | u8 row |
| `stage/nice_boat.rs` | `fn_807041b0` | `read_u32(0x8042_9F7C)` | unknown object at global 0x80429F7C (+0xAF4 word) |
| `stage/nice_boat.rs` | `fn_80703a40` | `table` | u32 table |
| `stage/nice_boat.rs` | `fn_80704790` | `byte` | byte string |
| `stage/nice_boat.rs` | `fn_80702470` | `record` | u8 row |
| `stage/nice_boat.rs` | `fn_807024c0` | `record` | u8 row |
| `stage/nice_boat.rs` | `fn_80704860` | `member` | vtable handle member |
| `stage/nice_boat.rs` | `fn_80702ce0` | `id` | byte string |
| `stage/nice_boat.rs` | `fn_80703940` | `text` | vtable handle byte |
| `stage/nice_boat.rs` | `fn_80703940` | `out` | out-parameter |
| `stage/nice_boat.rs` | `fn_80702fd0` | `pane` | byte string |
| `stage/rail_scn_group.rs` | `fn_8000f4b0` | `size_out` | out-parameter (u32 size written to size_out) |
| `stage/rail_scn_group.rs` | `fn_8000f4b0` | `allocator` | OPEN: vtable pointer or first word |
| `stage/rail_scn_group.rs` | `fn_8000f570` | `vtable_owner` | vtable handle (caller-supplied virtual object, slot +0x0C) |
| `stage/rail_scn_group.rs` | `fn_8000f570` | `array` | u32 handle slot (entry pointer array at +0xDC) |
| `stage/rail_scn_group.rs` | `fn_8000f570` | `entry_object` | vtable handle (array entry dispatched through slot +0x0C) |
| `stage/remo_door.rs` | `fn_80728550` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/remo_door.rs` | `fn_80728630` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/remo_slide_door.rs` | `fn_8072a270` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/remo_slide_door.rs` | `fn_8072a310` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/rotarion_ghost_parent.rs` | `fn_80732b90` | `record` | u32 handle record (factory return; first word is the actor handle) |
| `stage/rot_barnar.rs` | `fn_8072c180` | `entry` | resource lookup result, only word 0xC is read |
| `stage/rot_cannon.rs` | `fn_8072dd00` | `yaw_slot` | u16 angle halfword (yaw slot in daRotCannon) |
| `stage/rot_cannon.rs` | `fn_8072e800` | `value` | out-parameter (f32 in/out) |
| `stage/rot_objs_base.rs` | `fn_80062610` | `context` | vtable handle bound through vtable+0x18 (context inside daRotObjsBase) |
| `stage/rot_objs_base.rs` | `fn_80062d00` | `child` | OPEN: vtable pointer or first word |
| `stage/rot_objs_base.rs` | `fn_80062de0` | `object` | OPEN: vtable pointer or first word |
| `stage/ship_cannon.rs` | `fn_80733f10` | `value` | out-parameter (f32 in/out) |
| `stage/ship_gear.rs` | `fn_80734d00` | `slot_ptr` | u8 slot index (child slot byte from actor_method0 0x6C) |
| `stage/spin_child_base.rs` | `fn_80063880` | `source` | u32 handle slot (source word stored at +0x3D0) |
| `stage/strong_box.rs` | `fn_8073dfe0` | `record` | u32 handle record (factory return; first word is the actor handle) |
| `stage/strong_box.rs` | `fn_8073e080` | `target` | actor handle lookup result (state word at +0x498) |
| `stage/tarzan_ivy.rs` | `fn_807412a0` | `record` | OPEN: offset computed at run time or held in a named constant |
| `stage/tarzan_ivy.rs` | `fn_80741510` | `players` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/tarzan_ivy.rs` | `fn_80740a60` | `out` | u32 handle slot (out-parameter cell) |
| `stage/tarzan_ivy.rs` | `fn_80741a30` | `out` | u32 out-parameter array of record pointers |
| `stage/tarzan_ivy.rs` | `fn_80741a70` | `dst` | u16 angle tape halfword (table at +0x7E0) |
| `stage/water_all_rail.rs` | `fn_807546b0` | `source` | u32 handle slot (owner handle word at +0x1A484) |
| `stage/water_bubble_cannon.rs` | `fn_80750d20` | `state` | vtable handle released through state+0x10 |
| `stage/water_bubble_cannon.rs` | `fn_80750e10` | `source` | u32 handle slot (word stored at +0x520) |
| `stage/water_move.rs` | `fn_807529b0` | `source` | u8 slot index (child slot byte from actor_method0 0x6C) |
| `stage/wipe_circle.rs` | `fn_8001b3a0` | `colour` | u32 colour word |
| `stage/wipe_dokan.rs` | `fn_8001bb90` | `colour` | u32 colour word |
| `stage/wipe_kuppa.rs` | `fn_8001c170` | `colour` | u32 colour word |
| `stage/wipe_mario.rs` | `fn_8001c690` | `colour` | u32 colour word |
| `stage/wire_move.rs` | `fn_80755f00` | `table` | float constant table |
| `stage/wire_remocon.rs` | `fn_80757320` | `table_entry` | byte table (rider slot mask table at 0x807CE9D0) |
| `stage/wire_remocon.rs` | `fn_80756830` | `state` | vtable handle dispatched through state+0x18 |
| `stage/wire_remocon.rs` | `fn_80756970` | `state` | vtable handle released through state+0x10 |
| `stage/wire_remocon.rs` | `fn_80756fd0` | `out` | out-parameter (u8 mask byte) |
| `stage/yogan_intermittent.rs` | `fn_807a2450` | `node` | resource lookup result, only word 0xC is read |
| `game/stage.rs` | `read_f32` | `addr` | guest address scalar, reads an f32 bit pattern at addr; no object |
| `game/stage.rs` | `write_f32` | `addr` | guest address scalar, writes an f32 bit pattern at addr; no object |
| `game/stage.rs` | `bg_unit_tile_probe` | `entry` | byte tile table at model+0x408, indexed by cell index |
| `game/stage.rs` | `bg_unit_tile_command` | `table` | byte command table walked by offset |
| `game/stage.rs` | `bg_unit_tile_write_cell` | `owner` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `bg_unit_tile_write_cell` | `cell_table` | u16 cell table indexed by cell offset*2 |
| `game/stage.rs` | `bg_unit_tile_pick_left_right` | `cell` | u16 tile cell word returned by TILE_CELL_LOOKUP |
| `game/stage.rs` | `bg_unit_tile_pick_left_right` | `table` | u16 tile id table indexed by random index |
| `game/stage.rs` | `bg_unit_tile_pick_up_down` | `cell` | u16 tile cell word returned by TILE_CELL_LOOKUP |
| `game/stage.rs` | `bg_unit_tile_pick_up_down` | `table` | u16 tile id table indexed by random index |
| `game/stage.rs` | `stage_anim_entry_init` | `frames` | byte duration table, NUL-terminated |
| `game/stage.rs` | `fn_8008f380` | `holder` | vtable holder object, class not shown |
| `game/stage.rs` | `call_vtable_slot1` | `obj` | vtable receiver, class varies per caller |
| `game/stage.rs` | `call_vtable_slot2` | `obj` | vtable receiver, class varies per caller |
| `game/stage.rs` | `bg_tile_run_fill` | `desc` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `bg_tile_run_fill` | `data` | byte command stream walked by index |
| `game/stage.rs` | `bg_tile_run_fill` | `scan` | byte command stream cursor |
| `game/stage.rs` | `bg_tile_run_fill_wide` | `desc` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `bg_tile_run_fill_wide` | `data` | byte command stream walked by index |
| `game/stage.rs` | `bg_unit_tile_pick_four` | `cell` | u16 tile cell word returned by TILE_CELL_LOOKUP |
| `game/stage.rs` | `bg_unit_tile_pick_four` | `table` | u16 tile id table indexed by random index |
| `game/stage.rs` | `read_f64` | `addr` | guest address scalar, reads two u32 words forming an f64 |
| `game/stage.rs` | `stage_block_model_dispatch` | `this` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `call_vtable_slot4` | `obj` | vtable receiver, class varies per caller |
| `game/stage.rs` | `bg_scene_edge_snap` | `angle_out` | u16 out-param angle word |
| `game/stage.rs` | `bg_scene_edge_snap` | `owner` | s16 angle word read from the area angle pointer; scalar, not object |
| `game/stage.rs` | `w33_write_i32` | `addr` | guest address scalar, writes a word at addr |
| `game/stage.rs` | `w38_transition` | `iface` | vtable interface at obj+0x6c, class not shown |
| `game/stage.rs` | `w59_resolve_ids` | `src` | u32 id array |
| `game/stage.rs` | `w59_resolve_ids` | `dst` | u32 result array |
| `game/stage.rs` | `fn_800b3be0` | `value` | i32 scalar read through pointer |
| `game/stage.rs` | `fn_800980b0` | `this` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800980b0` | `child` | vtable receiver, child state object class not shown |
| `game/stage.rs` | `fn_8007ca70` | `a` | u32 word swapped |
| `game/stage.rs` | `fn_8007ca70` | `b` | u32 word swapped |
| `game/stage.rs` | `fn_8007d5b0` | `dst` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_8007d5b0` | `src` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_8007d5b0` | `cell` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_8007d770` | `dst` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_8007d770` | `src` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_8007d770` | `cell` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_800be7b0` | `node` | vtable effect node, class not shown |
| `game/stage.rs` | `fn_800be880` | `this` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800cad20` | `p` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `w100_init_lift_node` | `node` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_800bf6e0` | `record` | matrix template, 0x30 bytes copied as 12 words |
| `game/stage.rs` | `fn_800bf7d0` | `record` | matrix template, 0x30 bytes copied as 12 words |
| `game/stage.rs` | `fn_800bf970` | `record` | matrix template, 0x30 bytes copied as 12 words |
| `game/stage.rs` | `w101_word` | `bias` | f64 bias constant read through read_f64 |
| `game/stage.rs` | `w101_name_eq` | `ptr` | byte string, NUL-terminated game string |
| `game/stage.rs` | `fn_800b39c0` | `table` | u32 pointer table of sample objects, indexed by slot |
| `game/stage.rs` | `fn_800bea00` | `names` | u32 guest string pointer pair table |
| `game/stage.rs` | `fn_800bea00` | `words` | u32 word table indexed by column |
| `game/stage.rs` | `fn_800beb50` | `names` | u32 guest string pointer table |
| `game/stage.rs` | `w106_bind_model` | `this` | vtable child model object at this+model, class not shown |
| `game/stage.rs` | `fn_80082be0` | `index` | u16 tile-id table cell |
| `game/stage.rs` | `fn_80083fc0` | `coord` | i32 cell-offset scalar, run cursor in place |
| `game/stage.rs` | `fn_80083fc0` | `data` | byte command stream |
| `game/stage.rs` | `w117_layer_word` | `layer` | u32 blit descriptor words, nine words |
| `game/stage.rs` | `w117_section_cell` | `base` | u32 descriptor section table, indexed by byte offset |
| `game/stage.rs` | `w117_cursor_x` | `desc` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `w117_cursor_y` | `desc` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `w109_read_s16` | `addr` | guest address s16 scalar |
| `game/stage.rs` | `fn_800bc2e0` | `names` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_800bc5d0` | `names` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `w111_emit_lift_row` | `draw` | 12-word draw block, same layout as matrix template |
| `game/stage.rs` | `w112_write_f64` | `addr` | guest address scalar, writes an f64 bit pattern |
| `game/stage.rs` | `w113_copy_quad` | `dst` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `call_vtable_slot1_f32_C` | `obj` | vtable receiver, class varies per caller |
| `game/stage.rs` | `submit_emitter_w229` | `this` | vtable receiver, embedded emitter at this+offset, class not shown |
| `game/stage.rs` | `fn_800aab80` | `handles` | u32 effect handle word |
| `game/stage.rs` | `bind_760_resource_w229` | `set` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_800a3600` | `object` | vtable wrapper object, class not shown |
| `game/stage.rs` | `fn_800a3600` | `inner` | vtable receiver, class not shown |
| `game/stage.rs` | `fn_8009f840` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `fn_8009fb50` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `fn_8009ffd0` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `fn_8009fce0` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `fn_800a0150` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `fn_800a08d0` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `fn_800a5bb0` | `motion` | vtable motion object at this+0x544, class not shown |
| `game/stage.rs` | `fn_800a5bb0` | `part` | vtable state-manager object at owner+0x394, class not shown |
| `game/stage.rs` | `fn_800a5bb0` | `child` | vtable child object, class not shown |
| `game/stage.rs` | `fn_800a5b50` | `record` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800a6030` | `record` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800a60f0` | `record` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800a63e0` | `record` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800a6940` | `part` | vtable model wrapper object at this+0x394, class not shown |
| `game/stage.rs` | `fn_800a6940` | `child` | vtable child object, class not shown |
| `game/stage.rs` | `fn_800a4820` | `probe` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800a3430` | `this` | OPEN: offset computed at run time or held in a named constant |
| `game/stage.rs` | `fn_800a37f0` | `base` | matrix template, 12 words |
| `game/stage.rs` | `fn_800a37f0` | `sub` | vtable sub-model object, class not shown |
| `game/stage.rs` | `fn_800a37f0` | `read_u32(sub)` | vtable function table of sub-model |
| `game/stage.rs` | `fn_800923d0` | `scene` | OPEN: vtable pointer or first word |
| `game/stage.rs` | `fn_800950b0` | `holder` | vtable holder object, class not shown |
| `game/stage.rs` | `fn_80097b90` | `state` | byte state read through pointer returned by vtable call |
| `game/stage.rs` | `fn_80097b90` | `address` | u16 field table inside actor at +0x504, indexed by slot |
| `game/stage.rs` | `c267_vcall0` | `this_arg` | vtable receiver, class varies per caller |
| `game/stage.rs` | `c267_vcall1` | `this_arg` | vtable receiver, class varies per caller |
| `game/stage.rs` | `fn_800bd210` | `out` | u32 out-param handle word |
| `game/stage.rs` | `d267_vcall0` | `this_arg` | vtable receiver, class varies per caller |
| `game/stage.rs` | `d267_vcall1` | `this_arg` | vtable receiver, class varies per caller |
| `game/stage.rs` | `d267_vcall2` | `this_arg` | vtable receiver, class varies per caller |
| `game/stage.rs` | `fn_800ca7a0` | `out` | u32 out-param handle word |
| `game/stage.rs` | `fn_800bd580` | `out` | u32 out-param handle word |
| `game/stage.rs` | `fn_800bd6a0` | `source` | u32 id word read through pointer |
| `game/stage.rs` | `fn_800bccd0` | `records` | u32 guest name-pointer table |
| `game/stage.rs` | `fn_800b8000` | `this` | vtable object, class not shown |
| `game/stage.rs` | `fn_800b7ab0` | `node` | vtable sub node at this+0x240, class not shown |
| `game/stage.rs` | `fn_800b7f00` | `sub` | vtable sub object at this+0x2B0, class not shown |
| `game/stage.rs` | `fn_800b7f00` | `this` | vtable object, class not shown |
| `game/stage.rs` | `fn_800b7be0` | `node` | vtable sub node at this+0x278, class not shown |
| `game/stage.rs` | `fn_800b6d50` | `node` | u32 node record from resource lookup, id word at +0xC |
| `game/stage.rs` | `fn_800bc020` | `model` | vtable model handle, function pointer at +0x10 |
| `game/stage.rs` | `fn_800a4d70` | `record` | byte name string, NUL-terminated |
| `game/stage.rs` | `fn_800909a0` | `counter` | u16 global counter |
| `game/stage.rs` | `fn_800909a0` | `child_slot` | u32 child slot array, 8-byte stride |
| `game/stage.rs` | `fn_80090ee0` | `child_slot` | u32 child slot array, 8-byte stride |
| `game/stage.rs` | `fn_80090ee0` | `counter` | u16 global counter |
| `game/stage.rs` | `fn_80091e90` | `this` | vtable object, class not shown |
| `game/stage.rs` | `fn_80091930` | `object` | vtable object in 0xC-byte array, class not shown |
| `game/stage.rs` | `fn_800cd1a0` | `camera` | OPEN: offset computed at run time or held in a named constant |
