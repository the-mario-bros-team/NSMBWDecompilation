# Indexed and offset accesses left raw

After the array typing pass over `src/runtime` (not os, dvd, input), `src/stage` and
`src/game/stage.rs`. Everything else of the form base + offset + index * stride is a view field, with
`stride` for arrays. New `Rec<Function><Variable>` and `Glb<Constant>` layouts are local labels for one
function's pointer or one fixed address, not SDK types; field names are offsets.

| file | function | address | why |
|---|---|---|---|
| `game/stage.rs` | `actor_die_four_state_stepper` | `W69_SIDE_TABLE + actor.facing() as usize` | imported constant |
| `game/stage.rs` | `actor_die_steer_indexed_step` | `W69_SIDE_TABLE + index as usize` | imported constant |
| `game/stage.rs` | `actor_die_steer_step_gated` | `W69_SIDE_TABLE + DActor::at(this).facing() as usize` | imported constant |
| `game/stage.rs` | `actor_per_frame_step_advance_angle_no_hit` | `W253B_SIDE_TABLE + DActor::at(this).facing() as usize` | imported constant |
| `game/stage.rs` | `actor_push_collision_side_and_position_to_probe` | `W69_SIDE_TABLE + actor.facing() as usize` | imported constant |
| `game/stage.rs` | `actor_select_action_timer_from_state` | `W266_F_6E68 + index` | imported constant |
| `game/stage.rs` | `anim_channel_retarget_to_kind_sound` | `W88_G_SOUND_TABLE + kind * 2` | imported constant |
| `game/stage.rs` | `bg_tile_run_fill` | `data + position` | cannot tell base from index |
| `game/stage.rs` | `bg_unit_priority_check` | `W31_F_PRIORITY_TABLE + index * 4` | imported constant |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data + end as usize` | cannot tell base from index |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data + first as usize` | cannot tell base from index |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data + first as usize` | cannot tell base from index |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data + probe as usize` | cannot tell base from index |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data + probe as usize` | cannot tell base from index |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data + probe as usize` | cannot tell base from index |
| `game/stage.rs` | `bgdat_cell_run_extend_or_trim` | `data + probe as usize` | cannot tell base from index |
| `game/stage.rs` | `get_facing_signed_value_800a3560` | `W69_SIDE_TABLE + DActor::at(this).facing() as usize` | imported constant |
| `game/stage.rs` | `hanachan_big_body_load_bind_assets` | `B278_NAME_TABLE_CLIP + selector as usize * 4` | imported constant |
| `game/stage.rs` | `hanachan_big_body_load_bind_assets` | `B278_NAME_TABLE_MODEL + selector as usize * 4` | imported constant |
| `game/stage.rs` | `hanachan_small_body_load_bind_assets` | `B279_NAME_TABLE_CLIP + selector as usize * 4` | imported constant |
| `game/stage.rs` | `hanachan_small_body_load_bind_assets` | `B279_NAME_TABLE_MODEL + selector as usize * 4` | imported constant |
| `game/stage.rs` | `lift_build_3x3_sprite_block` | `W104_LIFT_TEXTURE_NAMES - 4 + index * 0x58` | subtraction or shift |
| `game/stage.rs` | `lift_build_3x3_sprite_block` | `W104_LIFT_TEXTURE_NAMES - 8 + index * 0x58` | subtraction or shift |
| `game/stage.rs` | `lift_build_three_animated_draw_nodes` | `W110_CLIP_INDEX + slot` | imported constant |
| `game/stage.rs` | `report_size_class_store_mode_and_sizes` | `(W223_BYTE_TABLE_E as u32).wrapping_add(index as u32) as usize` | wrapping arithmetic |
| `game/stage.rs` | `sample_s16_scale_with_sign` | `table + (index as u32).wrapping_mul(4) as usize + 4` | wrapping arithmetic |
| `game/stage.rs` | `scroll_layer_entry_probe_contact_normal` | `W103_EDGE_TABLE + (((group + 1) * 4) & 0xc) as usize` | index may be negative or is a sum |
| `game/stage.rs` | `scroll_layer_entry_probe_contact_normal` | `W103_EDGE_TABLE + (group.wrapping_sub(1) * 4 & 0xc) as usize` | wrapping arithmetic |
| `game/stage.rs` | `short_message_republish_byte_clamped_twin` | `(record as usize).wrapping_add(index as usize).wrapping_add(9)` | wrapping arithmetic |
| `game/stage.rs` | `short_message_republish_byte_clamped` | `(record as usize).wrapping_add(index as usize).wrapping_add(9)` | wrapping arithmetic |
| `game/stage.rs` | `stage_anim_entry_init` | `frames + s_stage_anim_entry_s.value_b() as usize + 1` | cannot tell base from index |
| `game/stage.rs` | `variant_select_tuning_float` | `W88_TBL_KINOPIO + row + index_offset` | two indexes of one stride |
| `game/stage.rs` | `w106_bind_model` | `this + model` | cannot tell base from index |
| `game/stage.rs` | `w117_section_cell` | `base + byte_offset as usize` | index may be negative or is a sum |
| `runtime/bt.rs` | `blend_byte` | `base + at` | cannot tell base from index |
| `runtime/bt.rs` | `blend_byte` | `base + at` | cannot tell base from index |
| `runtime/bt.rs` | `btm_esco_proc_conn_chg` | `slot + CONN_SLOT_BDADDR + byte` | cannot tell base from index |
| `runtime/bt.rs` | `btm_read_local_addr_complete` | `BTM_LOCAL_BDADDR + 5 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_read_remote_features_complete` | `slot + SLOT_FEATURE_BYTES + i` | cannot tell base from index |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 0x15 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 0x15 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 5 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 5 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_set_power_mode` | `SCO_POOL_803D2044 + offset + slot_flag as usize * 0x0A + index * 2` | three indexes |
| `runtime/bt.rs` | `btsnd_hcic_accept_conn` | `bd_addr + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_accept_esco_conn` | `bd_addr + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_create_conn` | `bd_addr + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_delete_stored_key` | `bd_addr + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_link_key_neg_reply` | `bd_addr as usize + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_link_key_req_reply` | `bd_addr + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_link_key_req_reply` | `link_key + 15 - index` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_pin_code_neg_reply` | `bd_addr + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_pin_code_req_reply` | `bd_addr + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_pin_code_req_reply` | `packet + HCI_PARAMS + 7 + copied as usize` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_pin_code_req_reply` | `packet + HCI_PARAMS + 7 + copied as usize` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_pin_code_req_reply` | `pin + copied as usize` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_read_stored_key` | `bd_addr + 5 - i` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_reject_conn` | `bd_addr + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_reject_esco_conn` | `bd_addr + 5 - i` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_rmt_name_req_cancel` | `bd_addr + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_rmt_name_req` | `bd_addr + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_set_event_filter` | `dst + copied as usize` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_set_event_filter` | `src + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_switch_role` | `bd_addr + (5 - i)` | cannot tell base from index |
| `runtime/bt.rs` | `btsnd_hcic_write_stored_key` | `address + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btsnd_hcic_write_stored_key` | `key + 15 - index` | subtraction or shift |
| `runtime/bt.rs` | `btu_hcif_connection_comp_evt` | `base + 8 - index` | subtraction or shift |
| `runtime/bt.rs` | `btu_hcif_connection_request_evt` | `base + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btu_hcif_esco_connection_comp_evt` | `base + 8 - index` | subtraction or shift |
| `runtime/bt.rs` | `btu_hcif_hdl_command_status` | `payload as usize + 6 - index` | subtraction or shift |
| `runtime/bt.rs` | `btu_hcif_link_key_notification_evt` | `base + 0x15 - key` | subtraction or shift |
| `runtime/bt.rs` | `btu_hcif_link_key_notification_evt` | `base + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `btu_hcif_qos_setup_comp_evt` | `block.as_mut_ptr() as usize + targets[slot]` | cannot tell base from index |
| `runtime/bt.rs` | `copy_bd_addr` | `src + 5 - index` | subtraction or shift |
| `runtime/bt.rs` | `exi2_imm` | `dst + j as usize` | index may be negative or is a sum |
| `runtime/bt.rs` | `exi2_imm` | `src + j as usize` | index may be negative or is a sum |
| `runtime/bt.rs` | `hidh_conn_snd_data` | `payload + chunk as usize + 1` | cannot tell base from index |
| `runtime/bt.rs` | `hidh_conn_snd_data` | `payload + chunk as usize` | cannot tell base from index |
| `runtime/bt.rs` | `hidh_conn_snd_data` | `payload + chunk as usize` | cannot tell base from index |
| `runtime/bt.rs` | `l2cu_send_peer_config_req` | `cfg + *src` | cannot tell base from index |
| `runtime/bt.rs` | `l2cu_send_peer_config_req` | `cfg + src` | cannot tell base from index |
| `runtime/bt.rs` | `l2cu_send_peer_config_rsp` | `cfg + *src` | cannot tell base from index |
| `runtime/bt.rs` | `l2cu_send_peer_config_rsp` | `cfg + src` | cannot tell base from index |
| `runtime/bt.rs` | `nw4r_ut_char_writer_print_glyph` | `object + colour` | cannot tell base from index |
| `runtime/bt.rs` | `port_dlc_establish_ind` | `chan + index as usize + RF_CHAN_INDEX_BASE` | cannot tell base from index |
| `runtime/bt.rs` | `port_find_mcb_dlci_port` | `chan + RF_CHAN_INDEX_BASE + index as usize` | cannot tell base from index |
| `runtime/bt.rs` | `port_par_neg_ind` | `chan + index as usize + RF_CHAN_INDEX_BASE` | cannot tell base from index |
| `runtime/bt.rs` | `port_port_neg_ind` | `chan + index as usize + RF_CHAN_INDEX_BASE` | cannot tell base from index |
| `runtime/bt.rs` | `port_port_neg_ind` | `port + RF_PORT_RPN_BLOCK + i` | cannot tell base from index |
| `runtime/bt.rs` | `port_release_port` | `dlc + RF_PORT_INDEX_TABLE + lcid` | cannot tell base from index |
| `runtime/bt.rs` | `port_rfc_closed` | `dlc + RF_PORT_INDEX_TABLE + lcid` | cannot tell base from index |
| `runtime/bt.rs` | `rfc_check_fcs` | `CHECKSUM_TABLE + (state ^ (last as u8)) as usize` | subtraction or shift |
| `runtime/bt.rs` | `rfc_check_mcb_active` | `port + RF_PORT_INDEX_TABLE + index` | cannot tell base from index |
| `runtime/bt.rs` | `rfc_parse_data` | `next + length as usize` | cannot tell base from index |
| `runtime/bt.rs` | `rfc_port_closed` | `chan + index as usize + RF_CHAN_INDEX_BASE` | cannot tell base from index |
| `runtime/bt.rs` | `rfc_process_rpn` | `port + RF_PORT_RPN_BLOCK + index` | cannot tell base from index |
| `runtime/bt.rs` | `rfc_process_rpn` | `port + RF_PORT_RPN_BLOCK + index` | cannot tell base from index |
| `runtime/bt.rs` | `rfc_save_lcid_mcb` | `RF_LCID_TABLE + lcid.wrapping_sub(RF_LCID_BASE) as usize * 4` | wrapping arithmetic |
| `runtime/bt.rs` | `rfc_send_buf_uih` | `start + len as usize + 8` | cannot tell base from index |
| `runtime/bt.rs` | `rfcomm_buf_data_ind` | `mcb + dlci as usize + RF_CHAN_INDEX_BASE` | cannot tell base from index |
| `runtime/bt.rs` | `sdp_add_attribute` | `value + length as usize + 1` | cannot tell base from index |
| `runtime/bt.rs` | `sdp_add_attribute` | `value + length as usize` | cannot tell base from index |
| `runtime/bt.rs` | `sdp_copy_blob` | `out + offset + index as usize` | two indexes of one stride |
| `runtime/bt.rs` | `sdp_create_record` | `SDP_RECORD_TABLE + (index - 1) * SDP_RECORD_LEN` | index may be negative or is a sum |
| `runtime/bt.rs` | `sdpu_build_attrib_seq` | `ids + (written as usize + i as usize) * 2` | index may be negative or is a sum |
| `runtime/bt.rs` | `sdpu_build_uuid_seq` | `cursor + 1 + i` | cannot tell base from index |
| `runtime/bt.rs` | `sdpu_is_base_uuid` | `SDP_UUID_BASE + offset + i` | two indexes of one stride |
| `runtime/bt.rs` | `sdpu_is_base_uuid` | `uuid + offset + i` | two indexes of one stride |
| `runtime/bt.rs` | `wenc_get_encode_data` | `ADPCM_SCALE_TABLE + (bit0 * 4 + bit1 * 2 + bit2) as usize * 8` | index may be negative or is a sum |
| `runtime/cpp.rs` | `block_link` | `previous.wrapping_add(merged as usize).wrapping_sub(4)` | wrapping arithmetic |
| `runtime/cpp.rs` | `build_effect_slot` | `(buffer as usize).wrapping_add(offset + byte)` | wrapping arithmetic |
| `runtime/cpp.rs` | `build_effect_slot` | `(buffer as usize).wrapping_add(offset)` | wrapping arithmetic |
| `runtime/cpp.rs` | `egg_audio_utility_hbm_enter` | `second + offset as usize + SdkHbmSoundSecond::OFFSET_UNK_5C4` | cannot tell base from index |
| `runtime/cpp.rs` | `egg_audio_utility_hbm_exit` | `second + offset as usize + SdkHbmSoundSecond::OFFSET_UNK_5C4` | cannot tell base from index |
| `runtime/cpp.rs` | `egg_effect_manager_create_effect` | `table + index.wrapping_mul(4)` | wrapping arithmetic |
| `runtime/cpp.rs` | `egg_effect_manager_draw` | `table + index.wrapping_mul(4)` | wrapping arithmetic |
| `runtime/cpp.rs` | `egg_effect_manager_reset_creator` | `array.wrapping_add(index.wrapping_mul(4) as u32 as usize)` | wrapping arithmetic |
| `runtime/cpp.rs` | `egg_effect_manager_set_creator` | `array.wrapping_add(index.wrapping_mul(4) as u32 as usize)` | wrapping arithmetic |
| `runtime/cpp.rs` | `egg_msg_res_construct` | `section.wrapping_add(4) as usize` | wrapping arithmetic |
| `runtime/cpp.rs` | `egg_msg_res_construct` | `table.wrapping_add(0x0C) as usize` | wrapping arithmetic |
| `runtime/cpp.rs` | `egg_screen_construct` | `param_1 + *off` | cannot tell base from index |
| `runtime/cpp.rs` | `load_gpr_run` | `frame.wrapping_sub(first_slot).wrapping_add(i * 4)` | wrapping arithmetic |
| `runtime/cpp.rs` | `memmove` | `dst.wrapping_add(index as usize)` | wrapping arithmetic |
| `runtime/cpp.rs` | `memmove` | `dst.wrapping_add(index as usize)` | wrapping arithmetic |
| `runtime/cpp.rs` | `memmove` | `src.wrapping_add(index as usize)` | wrapping arithmetic |
| `runtime/cpp.rs` | `memmove` | `src.wrapping_add(index as usize)` | wrapping arithmetic |
| `runtime/cpp.rs` | `memory_manager_garbage_collection` | `child + stride + 4` | cannot tell base from index |
| `runtime/cpp.rs` | `num2dec` | `digits + exponent as usize` | cannot tell base from index |
| `runtime/cpp.rs` | `num2dec` | `output + Decimal::OFFSET_UNK_4 + exponent as usize` | cannot tell base from index |
| `runtime/cpp.rs` | `num2dec` | `output + Decimal::OFFSET_UNK_5 + count as usize` | index may be negative or is a sum |
| `runtime/cpp.rs` | `ptmf_scall_target` | `(adjusted as u32).wrapping_add(target) as usize` | wrapping arithmetic |
| `runtime/cpp.rs` | `save_gpr_run` | `frame.wrapping_sub(first_slot).wrapping_add(i * 4)` | wrapping arithmetic |
| `runtime/cpp.rs` | `str2dec` | `result + Decimal::OFFSET_UNK_4 + length` | cannot tell base from index |
| `runtime/cpp.rs` | `str2dec` | `result + Decimal::OFFSET_UNK_5 + length` | cannot tell base from index |
| `runtime/cpp.rs` | `sub_block_merge_next` | `block.wrapping_add(merged as usize).wrapping_sub(4)` | wrapping arithmetic |
| `runtime/cpp.rs` | `timesdec` | `left + Decimal::OFFSET_UNK_5 + (left_start + offset) as usize` | cannot tell base from index |
| `runtime/cpp.rs` | `timesdec` | `result + Decimal::OFFSET_UNK_4 + copied` | cannot tell base from index |
| `runtime/cpp.rs` | `timesdec` | `result + Decimal::OFFSET_UNK_5 + copied` | cannot tell base from index |
| `runtime/cpp.rs` | `timesdec` | `right + Decimal::OFFSET_UNK_5 + (right_index - offset) as usize` | cannot tell base from index |
| `runtime/cpp.rs` | `ull2dec` | `out + Decimal::OFFSET_UNK_5 + length as usize` | cannot tell base from index |
| `runtime/cpp.rs` | `wcstombs_802deebc` | `out.wrapping_add(written as usize)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_alloc_index` | `HANDLE_ID_TO_SLOT.wrapping_add(id as usize)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_free_index_by_key` | `HANDLE_SLOT_TO_ID.wrapping_add(slot as usize)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_free_index` | `HANDLE_ID_TO_SLOT.wrapping_add(id as isize as usize)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_get_index` | `HANDLE_ID_TO_SLOT.wrapping_add(id as usize)` | wrapping arithmetic |
| `runtime/init.rs` | `os_init` | `sda(SLOT_BOOT_TIME + 4)` | no separable base |
| `runtime/link.rs` | `add_section_base` | `module + section_field` | cannot tell base from index |
| `runtime/link.rs` | `sub_section_base` | `module + section_field` | cannot tell base from index |
| `stage/bc.rs` | `d_bc_check_bg_plr_lr` | `SDA2_BASE - 0x73c0 + direction as usize * 4` | subtraction or shift |
| `stage/bc.rs` | `d_bc_check_bg_plr_lr` | `SDA2_BASE - 0x73c8 + direction as usize * 4` | subtraction or shift |
| `stage/bc.rs` | `d_bc_check_obj_foot_loop` | `base.wrapping_add(0x9_0000).wrapping_sub(0x160) as usize` | wrapping arithmetic |
| `stage/bc.rs` | `d_bc_check_obj_foot_loop` | `base.wrapping_add(0x9_0000).wrapping_sub(0x160) as usize` | wrapping arithmetic |
| `stage/bc.rs` | `d_bc_check_obj_wall` | `SDA_BASE - 0x7d38 + (lane as usize & 1) * 4` | subtraction or shift |
| `stage/bc.rs` | `d_bc_check_wall_0130` | `W103_MODE_WORDS + param_5 as usize * 4` | imported constant |
| `stage/belt_needle.rs` | `belt_needle_build_grid_outline` | `rel(0x807C_8678u32).wrapping_add((RecBeltNeedleBuildGridOutlineRecord::at(record as usize).index() as u32).wrapping_mul(4)) as usize` | wrapping arithmetic |
| `stage/belt_needle.rs` | `belt_needle_surface_to_path_index` | `rel(0x807C_8678u32).wrapping_add(s_belt_needle_record_s.index().wrapping_mul(4)) as usize` | wrapping arithmetic |
| `stage/bg.rs` | `d_bg_calc_auto_scroll` | `tile + index - 0x0e` | subtraction or shift |
| `stage/bg.rs` | `d_bg_calc_auto_scroll` | `tile + index - 0x10` | subtraction or shift |
| `stage/bg_tex_mng.rs` | `stage_anim_entry_step` | `frames + next as usize` | cannot tell base from index |
| `stage/bg_unit.rs` | `bg_unit_model_alloc_palette` | `model + DBgUnit::OFFSET_BLOCK_TABLE + slot as usize` | index may be negative or is a sum |
| `stage/bg_unit.rs` | `bg_unit_model_resolve_names` | `model + table.2` | cannot tell base from index |
| `stage/eff_wan_chain.rs` | `wanwan_models_load` | `G_WANWAN_NAMES + (index & 1) as usize * 4` | imported constant |
| `stage/far_bg.rs` | `da_far_bg_effect_execute` | `record + clip as usize + DaFarBGCMdlDataT::OFFSET_UNK_12` | cannot tell base from index |
| `stage/far_bg.rs` | `da_far_bg_effect_execute` | `this + DaFarBG::OFFSET_UNK_5F4 + clip as usize * 2` | index may be negative or is a sum |
| `stage/far_bg.rs` | `da_far_bg_mdl_data_t_update_kazan_effect` | `base + index as usize + SFarBgTileS::OFFSET_UNK_12` | index may be negative or is a sum |
| `stage/far_bg.rs` | `da_far_bg_reserve_model` | `this + class as usize + DaFarBG::OFFSET_UNK_5E8` | cannot tell base from index |
| `stage/flag_ctrl.rs` | `d_flag_ctrl_get_flag_data` | `table + ((block * 4 + entry) * 4 + 3) * 2` | index may be negative or is a sum |
| `stage/flag_obj.rs` | `da_flag_obj_execute_state_if_swich_move` | `rel(0x807C_9610) + (flag_obj.unk_3ef() as usize - 1) * 2` | index may be negative or is a sum |
| `stage/flag_obj.rs` | `da_flag_obj_execute_state_if_swich_move` | `rel(0x807C_9610) + (index as usize - 1) * 2` | index may be negative or is a sum |
| `stage/gear_gyration.rs` | `da_gear_gyration_execute_state_search_id` | `actor + DaGearGyration::OFFSET_UNK_C6E + (index as usize - 1) * 2` | index may be negative or is a sum |
| `stage/gear_gyration.rs` | `gear_gyration_unpack_spawn_word` | `rel(0x807C_9BF6) + 2 * (step - 1)` | index may be negative or is a sum |
| `stage/gear_gyration.rs` | `gear_gyration_unpack_spawn_word` | `rel(0x807E_F418) + 12 * (step - 1)` | index may be negative or is a sum |
| `stage/gear_gyration.rs` | `gear_gyration_unpack_spawn_word` | `rel(0x807E_F41C) + 12 * (step - 1)` | index may be negative or is a sum |
| `stage/gear_gyration.rs` | `gear_gyration_unpack_spawn_word` | `rel(0x807E_F420) + 12 * (step - 1)` | index may be negative or is a sum |
| `stage/ice.rs` | `da_ice_calc_float_angle` | `W106_R2_5AE8_OFFSETS + parity * 2` | imported constant |
| `stage/ice.rs` | `da_ice_check_pl_hasami_wall` | `R2_5AD0_HINT_TABLE + (hint as usize) * 4` | imported constant |
| `stage/ice.rs` | `da_ice_execute_state_small_float` | `W102_DAT_802F4CA0 + (DaIce::at(object as usize).unk_618() as i32) as usize * 4` | index may be negative or is a sum |
| `stage/ice.rs` | `da_ice_initialize_state_throw` | `W102_R2_5A20 + side` | imported constant |
| `stage/ice.rs` | `da_ice_initialize_state_throw` | `W102_R2_5A28 + side` | imported constant |
| `stage/light.rs` | `d_light_set_far_light` | `W85_F_6854 + 8` | imported constant |
| `stage/md_camera.rs` | `md_camera_rebuild_help_backdrop` | `table + ((value & 3) as usize) * 4` | index may be negative or is a sum |
| `stage/nice_boat.rs` | `da_nice_boat_calc_lamp_angle` | `table + mode as usize * 4 + 4` | index may be negative or is a sum |
| `stage/rotarion_ghost_parent.rs` | `rotarion_ghost_parent_spawn_child` | `actor + slot as usize * 4 + DaRotarionGhostParent::OFFSET_UNK_3D0` | index may be negative or is a sum |
| `stage/ship_cannon.rs` | `ship_cannon_run_highlight_fade` | `this + DaShipCannon::OFFSET_UNK_620 + behind` | cannot tell base from index |
| `stage/ship_cannon.rs` | `ship_cannon_start_sloped_pedestal` | `rel(0x807C_D7E0) + (mode * 2 + variant) as usize * 2` | index may be negative or is a sum |
| `stage/ship_gear.rs` | `da_ship_gear_set_ride_on` | `(this as isize + 0x534 + index) as usize` | sum done in u32 |
| `stage/tarzan_ivy.rs` | `tarzan_ivy_advance_point_token` | `players + 4 * (slot + 1)` | index may be negative or is a sum |
| `stage/water_move.rs` | `water_move_reevaluate_player_mask` | `(rel(0x807C_E840i64) + slot as i64) as usize` | sum done in u32 |
| `stage/wipe_circle.rs` | `d_wipe_circle_center_pos_set` | `TABLE_WIPE_CIRCLE_FOLLOW + (row * 7 + column) as usize * 4` | index may be negative or is a sum |
| `stage/wipe_circle.rs` | `d_wipe_circle_center_pos_set` | `WIPE_CIRCLE_FOLLOW_SRC_A + word * 8` | imported constant |
| `stage/wipe_circle.rs` | `d_wipe_circle_center_pos_set` | `WIPE_CIRCLE_FOLLOW_SRC_B + word * 8` | imported constant |
| `stage/wire_move.rs` | `wire_move_next_float_step` | `table + ((index - 1) * 4) as usize` | cannot tell base from index |
| `stage/yogan_intermittent.rs` | `da_yogan_intermittent_execute_state_splush_mid` | `rel(0x807D_0338) + ((FBase::at(actor).params() >> 10) & 0x1C) as usize` | subtraction or shift |
| `stage/yogan_intermittent.rs` | `da_yogan_intermittent_execute_state_splush` | `rel(0x807D_0338) + ((FBase::at(actor).params() >> 10) & 0x1C) as usize` | subtraction or shift |
