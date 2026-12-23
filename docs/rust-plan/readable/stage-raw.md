# Raw accesses left in the stage files

One row per function and base pointer that is still read or written with `read_*`/`write_*` on an
address rather than a view accessor, apart from module data, constants and hardware at fixed
addresses. Each row says why: virtual-call slots, tables, buffers, out-parameters, whole-record
copies, fills, and offsets chosen at run time (named where the offset is a field).

| file | function | base | why |
|---|---|---|---|
| `game/stage.rs` | `actor_death_spin_submit_draws` | `base` | matrix template, 12 words |
| `game/stage.rs` | `actor_defeat_step` | `inner` | vtable receiver, class not shown |
| `game/stage.rs` | `actor_reset_death_motion_block` | `this` | loop over a list of named field offsets |
| `game/stage.rs` | `actor_select_action_timer_from_state` | `address` | u16 field table inside actor at +0x504, indexed by slot |
| `game/stage.rs` | `actor_select_action_timer_from_state` | `state` | byte state read through pointer returned by vtable call |
| `game/stage.rs` | `actor_store_nearest_player_slot` | `record` | byte name string, NUL-terminated |
| `game/stage.rs` | `bg_cell_table_insert_sorted_vertical` | `cell` | word-by-word copy of a whole record |
| `game/stage.rs` | `bg_cell_table_insert_sorted_vertical` | `dst` | word-by-word copy of a whole record |
| `game/stage.rs` | `bg_cell_table_insert_sorted_vertical` | `src` | word-by-word copy of a whole record |
| `game/stage.rs` | `bg_cell_table_insert_sorted` | `cell` | word-by-word copy of a whole record |
| `game/stage.rs` | `bg_cell_table_insert_sorted` | `dst` | word-by-word copy of a whole record |
| `game/stage.rs` | `bg_cell_table_insert_sorted` | `src` | word-by-word copy of a whole record |
| `game/stage.rs` | `bg_scene_edge_snap` | `angle_out` | u16 out-param angle word |
| `game/stage.rs` | `bg_scene_edge_snap` | `owner` | s16 angle word read from the area angle pointer; scalar, not object |
| `game/stage.rs` | `bg_scene_layer_draw_tile_window` | `index` | u16 tile-id table cell |
| `game/stage.rs` | `bg_tile_run_fill_wide` | `data` | byte command stream walked by index |
| `game/stage.rs` | `bg_tile_run_fill` | `data` | byte command stream walked by index |
| `game/stage.rs` | `bg_tile_run_fill` | `scan` | byte command stream cursor |
| `game/stage.rs` | `bg_unit_tile_command` | `table` | byte command table walked by offset |
| `game/stage.rs` | `bg_unit_tile_pick_four` | `cell` | u16 tile cell word returned by TILE_CELL_LOOKUP |
| `game/stage.rs` | `bg_unit_tile_pick_four` | `table` | u16 tile id table indexed by random index |
| `game/stage.rs` | `bg_unit_tile_pick_left_right` | `cell` | u16 tile cell word returned by TILE_CELL_LOOKUP |
| `game/stage.rs` | `bg_unit_tile_pick_left_right` | `table` | u16 tile id table indexed by random index |
| `game/stage.rs` | `bg_unit_tile_pick_up_down` | `cell` | u16 tile cell word returned by TILE_CELL_LOOKUP |
| `game/stage.rs` | `bg_unit_tile_pick_up_down` | `table` | u16 tile id table indexed by random index |
| `game/stage.rs` | `bg_unit_tile_probe` | `entry` | byte tile table at model+0x408, indexed by cell index |
| `game/stage.rs` | `bg_unit_tile_write_cell` | `cell_table` | u16 cell table indexed by cell offset*2 |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `coord` | i32 cell-offset scalar, run cursor in place |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data` | byte command stream |
| `game/stage.rs` | `bind_760_resource_w229` | `set` | resource cell chosen by a run-time slot offset |
| `game/stage.rs` | `contact_record_fill_event_17b` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `contact_record_fill_from_contacted_position` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `contact_record_fill_pair_callback_158` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `contact_state_record_fill_and_notice` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `count_decimal_digits_and_dispatch` | `value` | i32 scalar read through pointer |
| `game/stage.rs` | `fn_800aab80` | `handles` | u32 effect handle word |
| `game/stage.rs` | `fn_800bd6a0` | `source` | u32 id word read through pointer |
| `game/stage.rs` | `gx_point_size_program_and_push` | `p` | vertex positions sent to the write-gather pipe, 12 bytes apart |
| `game/stage.rs` | `hanachan_burst_big_destruct` | `this` | vtable object, class not shown |
| `game/stage.rs` | `kinopio_resolve_and_play_anim` | `out` | u32 out-param handle word |
| `game/stage.rs` | `kinopio_variant_resolve_anim_id` | `out` | u32 out-param handle word |
| `game/stage.rs` | `lift_build_3x3_sprite_block` | `names` | u32 guest string pointer pair table |
| `game/stage.rs` | `lift_build_3x3_sprite_block` | `words` | u32 word table indexed by column |
| `game/stage.rs` | `lift_build_three_animated_draw_nodes` | `names` | entry of a static name table |
| `game/stage.rs` | `lift_build_three_plain_draw_nodes` | `names` | entry of a static name table |
| `game/stage.rs` | `lift_copy_matrix_template_masked_cells` | `record` | matrix template, 0x30 bytes copied as 12 words |
| `game/stage.rs` | `lift_copy_matrix_template_to_all_cells` | `record` | matrix template, 0x30 bytes copied as 12 words |
| `game/stage.rs` | `lift_draw_toge_sprites_masked` | `names` | u32 guest string pointer table |
| `game/stage.rs` | `lift_refresh_3x3_cell_block_prune_corners` | `record` | matrix template, 0x30 bytes copied as 12 words |
| `game/stage.rs` | `luigi_anim_id_to_lb_name` | `out` | u32 out-param handle word |
| `game/stage.rs` | `panel_build_six_model_switch_pairs` | `records` | u32 guest name-pointer table |
| `game/stage.rs` | `read_f32` | `addr` | guest address scalar, reads an f32 bit pattern at addr; no object |
| `game/stage.rs` | `read_f64` | `addr` | guest address scalar, reads two u32 words forming an f64 |
| `game/stage.rs` | `sample_s16_scale_with_sign` | `table` | u32 pointer table of sample objects, indexed by slot |
| `game/stage.rs` | `side_height_record_fill_default` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `side_height_record_fill_pair_callback_160` | `name` | byte name string, NUL-terminated |
| `game/stage.rs` | `stage_anim_entry_init` | `frames` | byte duration table, NUL-terminated |
| `game/stage.rs` | `stage_effect_set_build_fragments` | `child_slot` | u32 child slot array, 8-byte stride |
| `game/stage.rs` | `stage_effect_set_build_fragments` | `counter` | u16 global counter |
| `game/stage.rs` | `stage_effect_set_release_fragments` | `child_slot` | u32 child slot array, 8-byte stride |
| `game/stage.rs` | `stage_effect_set_release_fragments` | `counter` | u16 global counter |
| `game/stage.rs` | `strip_model_rebind_if_stream_changed` | `model` | vtable model handle, function pointer at +0x10 |
| `game/stage.rs` | `submit_emitter_w229` | `this` | vtable receiver, embedded emitter at this+offset, class not shown |
| `game/stage.rs` | `swap_two_words_by_pointer` | `a` | u32 word swapped |
| `game/stage.rs` | `swap_two_words_by_pointer` | `b` | u32 word swapped |
| `game/stage.rs` | `w100_init_lift_node` | `node` | loop over a list of named field offsets |
| `game/stage.rs` | `w101_name_eq` | `ptr` | byte string, NUL-terminated game string |
| `game/stage.rs` | `w101_word` | `bias` | f64 bias constant read through read_f64 |
| `game/stage.rs` | `w106_bind_model` | `this` | vtable child model object at this+model, class not shown |
| `game/stage.rs` | `w109_read_s16` | `addr` | guest address s16 scalar |
| `game/stage.rs` | `w111_emit_lift_row` | `draw` | 12-word draw block, same layout as matrix template |
| `game/stage.rs` | `w112_write_f64` | `addr` | guest address scalar, writes an f64 bit pattern |
| `game/stage.rs` | `w113_copy_quad` | `dst` | word-by-word copy of a whole record |
| `game/stage.rs` | `w117_layer_word` | `layer` | u32 blit descriptor words, nine words |
| `game/stage.rs` | `w117_section_cell` | `base` | u32 descriptor section table, indexed by byte offset |
| `game/stage.rs` | `w33_write_i32` | `addr` | guest address scalar, writes a word at addr |
| `game/stage.rs` | `w59_resolve_ids` | `dst` | u32 result array |
| `game/stage.rs` | `w59_resolve_ids` | `src` | u32 id array |
| `game/stage.rs` | `water_wave_block_destruct` | `this` | vtable object, class not shown |
| `game/stage.rs` | `wm_burst_big_head_destruct` | `sub` | vtable sub object at this+0x2B0, class not shown |
| `game/stage.rs` | `wm_burst_big_head_destruct` | `this` | vtable object, class not shown |
| `game/stage.rs` | `write_f32` | `addr` | guest address scalar, writes an f32 bit pattern at addr; no object |
| `stage/balloon_mng.rs` | `d_balloon_mng_item_max_check` | `slot` | u32 id word in a five-entry table inside the balloon manager |
| `stage/balloon_mng.rs` | `d_balloon_mng_set_item_id` | `slot` | u32 id word in a five-entry table inside the balloon manager |
| `stage/bc.rs` | `d_bc_attr_numa` | `vector` | y of a vector passed by address |
| `stage/bc.rs` | `d_bc_check_break_unit_d770` | `base` | local stack record being built |
| `stage/bc.rs` | `d_bc_check_cancel_wall` | `entry` | static float pair table |
| `stage/bc.rs` | `d_bc_check_foot_saka_type` | `out_a` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_foot_saka_type` | `out_b` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_foot_saka` | `a1_addr` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_foot_saka` | `a2_addr` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_foot_saka` | `b1_addr` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_foot_saka` | `b2_addr` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_foot_saka` | `pair` | static float pair table |
| `stage/bc.rs` | `d_bc_check_foot` | `block` | first word of a block reached through node+0x08 |
| `stage/bc.rs` | `d_bc_check_ground_angle` | `kind` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_ground_angle` | `out_tile` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_ground_angle` | `out_value` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_head_saka` | `entry` | static float pair table |
| `stage/bc.rs` | `d_bc_check_many_point` | `value` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_roof_player` | `out_floor` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_saka_fly` | `normal` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_tenjou` | `out_floor` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_vine` | `position` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_wall_5fd0` | `flag` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_wall_5fd0` | `out` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_wall_5fd0` | `table` | static float table |
| `stage/bc.rs` | `d_bc_check_wall_enm` | `position` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_wall_player` | `out` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_wall` | `height` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_water_depth` | `out` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_water_face` | `out` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_check_water` | `out` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_clear_bgc_save_all` | `layer` | loop over five named field offsets |
| `stage/bc.rs` | `d_bc_get_air_water_hit_angle` | `out` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_get_air_water_hit_pos` | `out` | out-parameter or caller buffer |
| `stage/bc.rs` | `d_bc_get_bg_coin` | `base` | local stack record being built |
| `stage/bc.rs` | `d_bc_set_break_block_hit` | `base` | local stack record being built |
| `stage/bc.rs` | `d_bc_set_hatena_block_hit` | `base` | local stack record being built |
| `stage/bc.rs` | `d_bc_set_obj_bg_check_func` | `first` | static member-function table |
| `stage/bc.rs` | `d_bc_set_obj_bg_check_func` | `second` | static member-function table |
| `stage/bc.rs` | `d_bc_set_obj_bg_check_func` | `third` | static member-function table |
| `stage/bc.rs` | `d_bc_set` | `source` | byte returned by a virtual call |
| `stage/belt_needle.rs` | `belt_needle_recompute_grid_extents` | `table` | float constant table at 0x807C8678 |
| `stage/bg.rs` | `d_bg_bg_unit_change` | `cell` | u16 tile cell |
| `stage/bg.rs` | `d_bg_c_smooth_scroll_bounds` | `dst` | word-by-word copy of a whole record |
| `stage/bg.rs` | `d_bg_c_smooth_scroll_bounds` | `src` | word-by-word copy of a whole record |
| `stage/bg.rs` | `d_bg_calc_auto_scroll` | `tile` | course tile table of 0x10-byte entries walked by index |
| `stage/bg.rs` | `d_bg_coin_get_common` | `out_index` | u16 out-parameter |
| `stage/bg.rs` | `d_bg_coin_get_common` | `out_mask` | u16 out-parameter |
| `stage/bg.rs` | `d_bg_coin_get_common` | `out_tile` | u16 out-parameter |
| `stage/bg.rs` | `d_bg_construct` | `base` | u32 word row inside dBg_c |
| `stage/bg.rs` | `d_bg_construct` | `this` | loop over a list of named field offsets |
| `stage/bg.rs` | `d_bg_create_bg_check_buffer` | `name` | byte string (BG unit name) |
| `stage/bg.rs` | `d_bg_create_bg_tex_80077eb0` | `name` | byte string (BG unit name) |
| `stage/bg.rs` | `d_bg_get_bg_check_data` | `cell` | u16 BG cell (tile id halfword) |
| `stage/bg.rs` | `d_bg_get_unit_number` | `cell` | u16 BG cell (tile id halfword) |
| `stage/bg.rs` | `d_bg_get_zoom_target_min_common` | `table` | float constant table |
| `stage/bg.rs` | `d_bg_init_scroll` | `cell` | zero-fill of a run of words |
| `stage/bg.rs` | `d_bg_remove_bg_tex` | `slot` | u32 handle cell |
| `stage/bg.rs` | `d_bg_set_water_in_wave` | `used` | byte flag array inside dBg_c |
| `stage/bg_actor_manager.rs` | `d_bg_actor_manager_bg_obj_create_actor` | `handle` | u32 actor handle cell |
| `stage/bg_ctr.rs` | `add_rider` | `slot` | u32 rider handle slot in a four-entry array |
| `stage/bg_ctr.rs` | `d_bg_ctr_set_angle_y3` | `tile` | u16 angle halfword |
| `stage/bg_global.rs` | `bg_manager_construct` | `name` | byte string |
| `stage/bg_global.rs` | `bg_unit_u16` | `table` | u16 table |
| `stage/bg_global.rs` | `create_bg_unit_models` | `layer_slot` | u32 handle slot |
| `stage/bg_global.rs` | `create_bg_unit_models` | `model_slot` | u32 handle slot |
| `stage/bg_global.rs` | `create_bg_unit_models` | `res_slot` | u32 handle slot |
| `stage/bg_global.rs` | `load_bg_units` | `base` | u32 handle row for one stage in dBgGlobal_c |
| `stage/bg_global.rs` | `load_bg_units` | `mesh_slot` | u32 handle slot |
| `stage/bg_global.rs` | `load_bg_units` | `name` | byte string |
| `stage/bg_global.rs` | `load_bg_units` | `tex_slot` | u32 handle slot |
| `stage/bg_parameter.rs` | `alloc_tile_buffers` | `cursor` | u16 tile buffer cursor |
| `stage/bg_parameter.rs` | `create_bg_scene` | `scene` | zero-fill of a run of words |
| `stage/bg_parameter.rs` | `free_tile_buffer` | `slot` | u32 handle slot |
| `stage/bg_parameter.rs` | `free_tile_buffers` | `slot` | u32 handle slot |
| `stage/bg_tex.rs` | `bg_tilemap_release` | `tilemap` | loop over a list of named field offsets |
| `stage/bg_tex.rs` | `bg_tilemap_set_at` | `cell` | u16 BG cell |
| `stage/bg_tex.rs` | `bg_tilemap_set` | `data` | u16 BG cell array |
| `stage/bg_tex_mng.rs` | `bg_unit_tile_blit` | `dst_cursor` | u16 texture cursor |
| `stage/bg_tex_mng.rs` | `bg_unit_tile_blit` | `source` | u16 source tile block |
| `stage/bg_tex_mng.rs` | `stage_anim_entry_step` | `frames` | byte frame table |
| `stage/bg_tex_mng.rs` | `stage_tex_anim_add` | `name` | byte string |
| `stage/bg_tex_mng.rs` | `stage_tex_manager_destroy` | `this` | loop over a list of named field offsets |
| `stage/bg_tex_mng.rs` | `stage_tex_manager_init` | `name` | byte string |
| `stage/bg_unit.rs` | `bg_unit_model_alloc_palette` | `block` | u16 palette block |
| `stage/bg_unit.rs` | `bg_unit_model_clear` | `cursor` | u32 words inside dBgUnit_c |
| `stage/bg_unit.rs` | `bg_unit_model_clear` | `table` | byte table inside dBgUnit_c |
| `stage/bg_unit.rs` | `bg_unit_model_resolve_names` | `model` | store at the field offset held in the name table |
| `stage/bg_unit.rs` | `bg_unit_model_tile_at` | `out_index` | out-parameter |
| `stage/bg_unit.rs` | `bg_unit_tile_layer_upload` | `layer` | u16 layer command stream |
| `stage/bg_unit.rs` | `bg_unit_tile_layer_upload` | `mesh` | byte mesh data |
| `stage/big_hana_mgr.rs` | `big_hana_mgr_create_actor_from_sprite` | `created` | u32 handle slot |
| `stage/big_pile_mng.rs` | `big_pile_mng_entry` | `slot` | u32 handle slot |
| `stage/big_pile_mng.rs` | `big_pile_mng_remove` | `slot` | u32 handle slot |
| `stage/block_wind_tag.rs` | `block_wind_tag_capture_profile_word` | `record` | u32 handle slot |
| `stage/cc.rs` | `collision_area_reset` | `this` | loop over a list of named field offsets |
| `stage/chukan_point.rs` | `chukan_point_begin_capture_anim` | `slot_pointer` | byte player slot |
| `stage/chukan_point.rs` | `chukan_point_run_capture_sequence` | `actor_slot` | byte actor slot |
| `stage/chukan_point.rs` | `chukan_point_run_capture_sequence` | `slot_pointer` | byte player slot |
| `stage/chukan_point.rs` | `chukan_point_switch_player_pose` | `slot_pointer` | byte player slot |
| `stage/da_mask.rs` | `da_mask_calc_cave_size` | `addr` | float constant table |
| `stage/da_mask.rs` | `da_mask_calc_player_dark_mask` | `out_x` | out-parameter |
| `stage/da_mask.rs` | `da_mask_calc_player_dark_mask` | `out_z` | out-parameter |
| `stage/da_mask.rs` | `da_mask_calc_player_dark_mask` | `pose` | out-parameter |
| `stage/eff_ice_frag.rs` | `stage_block_four_segment_angles_clear` | `cursor` | u16 angle table |
| `stage/eff_wan_chain.rs` | `stage_block_six_segment_angles_clear` | `cursor` | u16 angle table |
| `stage/far_bg.rs` | `da_far_bg_create_heap` | `controller` | loop over a list of named field offsets |
| `stage/far_bg.rs` | `da_far_bg_create_heap` | `slot` | u32 handle slot |
| `stage/far_bg.rs` | `da_far_bg_create_model` | `effect` | vtable handle effect model |
| `stage/far_bg.rs` | `da_far_bg_get_model_num_xy` | `columns` | out-parameter |
| `stage/far_bg.rs` | `da_far_bg_get_model_num_xy` | `rows` | out-parameter |
| `stage/far_bg.rs` | `da_far_bg_set_scroll_flag` | `name` | byte string |
| `stage/far_bg_hio.rs` | `da_far_bg_hio_construct` | `record` | zero-fill of a run of bytes |
| `stage/flag_ctrl.rs` | `d_flag_ctrl_get_flag_data` | `table` | u16 table |
| `stage/flag_obj.rs` | `da_flag_obj_execute_state_if_swich_move` | `info` | vtable handle byte |
| `stage/flag_obj.rs` | `flag_obj_find_player_by_mask` | `handle` | vtable handle byte |
| `stage/gear_gyration.rs` | `da_gear_gyration_execute_state_search_id` | `offset` | u16 stream |
| `stage/gear_gyration.rs` | `gear_gyration_unpack_spawn_word` | `flags` | u32 row |
| `stage/gear_gyration.rs` | `gear_gyration_unpack_spawn_word` | `link` | u16 row |
| `stage/ice.rs` | `da_ice_calc_land_line` | `out` | out-parameter |
| `stage/ice.rs` | `da_ice_call_back_foot` | `other_name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_call_back_foot` | `own_name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_call_back_head` | `other_name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_call_back_head` | `own_name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_call_back_wall` | `other_name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_call_back_wall` | `own_name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_check_pl_attach_foot` | `id_out` | out-parameter |
| `stage/ice.rs` | `da_ice_check_pl_attach_foot` | `name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_check_pl_attach_foot` | `out` | out-parameter |
| `stage/ice.rs` | `da_ice_check_pl_attach_head` | `out` | out-parameter |
| `stage/ice.rs` | `da_ice_check_pl_attach_wall` | `out` | out-parameter |
| `stage/ice.rs` | `da_ice_check_under_break` | `name` | vtable handle byte |
| `stage/ice.rs` | `da_ice_initialize_state_hop` | `object` | loop over a list of named field offsets |
| `stage/ice.rs` | `da_ice_set_info` | `source` | u32 row |
| `stage/intermittent.rs` | `sand_pillar_target_not_recorded` | `target` | u32 handle slot |
| `stage/intermittent.rs` | `sand_pillar_teardown_sub_object` | `part` | vtable handle part |
| `stage/ka_dr.rs` | `d_ka_dr_node_callback_timing_b` | `matrix` | u32 row |
| `stage/ka_dr.rs` | `d_ka_dr_node_callback_timing_b` | `slot` | u32 handle slot |
| `stage/kinoko_kasa_draw.rs` | `d_kinoko_kasa_draw_draw` | `source` | u32 row |
| `stage/light.rs` | `d_light_init` | `flags` | u32 handle slot |
| `stage/light.rs` | `d_light_set_far_light` | `key` | out-parameter |
| `stage/line_mng.rs` | `d_line_mng_init_term_ck_pos` | `source` | u32 table |
| `stage/line_mng.rs` | `d_line_mng_is_unit_circle2x2` | `cursor` | u32 table |
| `stage/line_mng.rs` | `d_line_mng_is_unit_circle4x4` | `cursor` | u32 table |
| `stage/line_mng.rs` | `d_line_mng_line_cross_chk2` | `out` | out-parameter |
| `stage/line_mng.rs` | `d_line_mng_line_cross_slope_check` | `intercept` | out-parameter |
| `stage/line_mng.rs` | `d_line_mng_line_cross_slope_check` | `slope` | out-parameter |
| `stage/mask_mng.rs` | `camera_value_store` | `out` | out-parameter |
| `stage/md_camera.rs` | `md_camera_rebuild_help_backdrop` | `holder` | u32 handle slot |
| `stage/md_camera.rs` | `md_camera_rebuild_help_backdrop` | `table` | u32 table |
| `stage/multi_mng.rs` | `d_multi_mng_add_score` | `entry` | u32 row |
| `stage/multi_mng.rs` | `d_multi_mng_inc_coin` | `entry` | u32 row |
| `stage/multi_mng.rs` | `d_multi_mng_inc_enemy_down` | `entry` | u32 row |
| `stage/multi_mng.rs` | `d_multi_mng_set_collection_coin` | `offset` | u8 row |
| `stage/nice_boat.rs` | `da_nice_boat_calc_lamp_angle` | `table` | u32 table |
| `stage/nice_boat.rs` | `da_nice_boat_calc_player_on_ride` | `p` | u8 row |
| `stage/nice_boat.rs` | `da_nice_boat_execute_state_rail` | `byte` | byte string |
| `stage/nice_boat.rs` | `nice_boat_build_player_mask` | `out` | out-parameter |
| `stage/nice_boat.rs` | `nice_boat_build_player_mask` | `text` | vtable handle byte |
| `stage/nice_boat.rs` | `nice_boat_destroy_inline_arrays` | `member` | vtable handle member |
| `stage/nice_boat.rs` | `nice_boat_layout_switch_segments` | `pane` | byte string |
| `stage/nice_boat.rs` | `nice_boat_rebuild_five_light_records` | `id` | byte string |
| `stage/nice_boat.rs` | `nice_boat_start_switch_sound` | `record` | u8 row |
| `stage/nice_boat.rs` | `nice_boat_stop_switch_sound` | `record` | u8 row |
| `stage/rail_scn_group.rs` | `d_rail_scn_group_construct_f4b0` | `size_out` | out-parameter (u32 size written to size_out) |
| `stage/rail_scn_group.rs` | `d_rail_scn_group_g3d_proc` | `array` | u32 handle slot (entry pointer array at +0xDC) |
| `stage/remo_door.rs` | `da_remo_door_execute_state_open_ready` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/remo_door.rs` | `da_remo_door_execute_state_open` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/remo_slide_door.rs` | `da_remo_slide_door_execute_state_open_ready` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/remo_slide_door.rs` | `da_remo_slide_door_execute_state_open` | `read_u32(0x8042_9F50)` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/rot_cannon.rs` | `rot_cannon_start_overshoot` | `yaw_slot` | u16 angle halfword (yaw slot in daRotCannon) |
| `stage/rot_cannon.rs` | `rot_cannon_step_arm_value` | `value` | out-parameter (f32 in/out) |
| `stage/rotarion_ghost_parent.rs` | `rotarion_ghost_parent_spawn_child` | `record` | u32 handle record (factory return; first word is the actor handle) |
| `stage/ship_cannon.rs` | `ship_cannon_step_float_bounce` | `value` | out-parameter (f32 in/out) |
| `stage/ship_gear.rs` | `da_ship_gear_set_ride_on` | `slot_ptr` | u8 slot index (child slot byte from actor_method0 0x6C) |
| `stage/spin_child_base.rs` | `da_spin_child_base_set_parent_info` | `source` | u32 handle slot (source word stored at +0x3D0) |
| `stage/strong_box.rs` | `da_strong_box_initialize_state_kinopio_appear` | `record` | u32 handle record (factory return; first word is the actor handle) |
| `stage/tarzan_ivy.rs` | `da_tarzan_ivy_node_callback_timing_b` | `out` | u32 handle slot (out-parameter cell) |
| `stage/tarzan_ivy.rs` | `tarzan_ivy_advance_angle_tape` | `dst` | u16 angle tape halfword (table at +0x7E0) |
| `stage/tarzan_ivy.rs` | `tarzan_ivy_advance_point_token` | `players` | u32 handle slot (controller pointer table at 0x80429F50) |
| `stage/tarzan_ivy.rs` | `tarzan_ivy_collect_active_records` | `out` | u32 out-parameter array of record pointers |
| `stage/tarzan_ivy.rs` | `tarzan_ivy_step_record_timers` | `record` | halfwords of one ivy record, copied in a loop |
| `stage/water_all_rail.rs` | `water_all_rail_store_owner_handle` | `source` | u32 handle slot (owner handle word at +0x1A484) |
| `stage/water_bubble_cannon.rs` | `water_bubble_cannon_advance_and_release` | `state` | vtable handle released through state+0x10 |
| `stage/water_bubble_cannon.rs` | `water_bubble_cannon_store_handle` | `source` | u32 handle slot (word stored at +0x520) |
| `stage/water_move.rs` | `water_move_reevaluate_player_mask` | `source` | u8 slot index (child slot byte from actor_method0 0x6C) |
| `stage/wipe_circle.rs` | `d_wipe_circle_construct` | `colour` | u32 colour word |
| `stage/wipe_dokan.rs` | `d_wipe_dokan_construct` | `colour` | u32 colour word |
| `stage/wipe_kuppa.rs` | `d_wipe_kuppa_construct` | `colour` | u32 colour word |
| `stage/wipe_mario.rs` | `d_wipe_mario_construct` | `colour` | u32 colour word |
| `stage/wire_move.rs` | `wire_move_next_float_step` | `table` | float constant table |
| `stage/wire_remocon.rs` | `da_wire_remocon_execute_state_move` | `table_entry` | byte table (rider slot mask table at 0x807CE9D0) |
| `stage/wire_remocon.rs` | `remo_kanaami_release` | `state` | vtable handle released through state+0x10 |
| `stage/wire_remocon.rs` | `wire_remocon_build_availability_mask` | `out` | out-parameter (u8 mask byte) |
| `stage/wire_remocon.rs` | `wire_remocon_init_actor` | `state` | vtable handle dispatched through state+0x18 |
