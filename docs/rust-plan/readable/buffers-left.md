# Stack, buffer and out-parameter accesses left raw

After typing the records in `rawkinds.py`'s "stack/buffer/out" group under `src/runtime`,
`src/render`, `src/audio`, `src/resource` and `src/stage`. Local buffers touched only a byte at a
time are treated as anonymous scratch. Accesses at a pointer itself (no offset) are not listed: they
are single words written to an out-parameter or read through a cursor.

| file | function | address | why |
|---|---|---|---|
| `audio/ax.rs` | `ax_out_init` | `JAS_MIX_BUFFER + block * 9 * 4 + word * 4` | product of three |
| `audio/ax.rs` | `ax_out_init` | `JAS_MIX_CONFIG + block * 8 * 4 + word * 4` | product of three |
| `audio/ax.rs` | `ax_out_init` | `JAS_RING_A + block * 10 * 4 + word * 4` | product of three |
| `audio/ax.rs` | `ax_sync_p_bs` | `DAT_8032E398 + ((bits & 0x1F).wrapping_mul(4)) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `axfx_delay_exp_callback` | `AXFXDelayExp::at(s).unk_0().wrapping_add(offset) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `axfx_delay_exp_callback` | `AXFXDelayExp::at(s).unk_4().wrapping_add(offset) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `axfx_delay_exp_callback` | `AXFXDelayExp::at(s).unk_8().wrapping_add(offset) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `decode_801afef0` | `output as usize + produced as usize` | cannot tell base from index |
| `audio/ax.rs` | `decode_801afef0` | `output as usize + produced as usize` | cannot tell base from index |
| `audio/ax.rs` | `decode_801afef0` | `output.wrapping_add(source).wrapping_sub(1) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `decode_801afef0` | `state.wrapping_add(back) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `decode_801afef0` | `state.wrapping_add(back).wrapping_add(1) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `resample_96` | `table + (index.wrapping_add(1).wrapping_mul(4) & 0x1FC) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `screen_report` | `pixel.wrapping_add(1) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `screen_report` | `pixel.wrapping_add(1) as usize` | wrapping arithmetic |
| `audio/ax.rs` | `utf16_to_arg` | `src + unit` | cannot tell base from index |
| `audio/ax.rs` | `wave104_spawn_player_se` | `(table + best_index as u32 * 0x14 + 0x64) as usize` | sum done in u32 |
| `audio/seq.rs` | `nw4r_snd_seq_player_invalidate_data` | `(this as isize).wrapping_add(offset) as usize + 0x100` | wrapping arithmetic |
| `audio/seq.rs` | `nw4r_snd_sound_actor_get_playing_sound_count` | `this.wrapping_add((index as u32 as usize).wrapping_mul(0x10)) + 8` | wrapping arithmetic |
| `audio/seq.rs` | `nw4r_snd_sound_archive_file_reader_convert_label_string_to_id` | `if take_high { slot + Nw4rSndSoundArchiveStringTreeNode::OFFSET_UNK_10 } else { slot + Nw4rSndSoundArchiveStringTreeNode::OFFSET_UNK_C }` | no separable base |
| `audio/seq.rs` | `nw4r_snd_sound_archive_set_external_file_root` | `this.wrapping_add(len as u32 as usize).wrapping_add(8)` | wrapping arithmetic |
| `audio/seq.rs` | `nw4r_snd_sound_archive_set_external_file_root` | `this.wrapping_add(total as u32 as usize).wrapping_add(8)` | wrapping arithmetic |
| `audio/seq.rs` | `nw4r_snd_strm_player_load_stream_data` | `SEQ_STREAM_BUFFER + param_5 as usize * step as usize` | stride not a constant |
| `audio/seq.rs` | `nw4r_snd_strm_player_load_stream_data` | `this + element + 0x818` | cannot tell base from index |
| `audio/seq.rs` | `nw4r_snd_strm_player_load_stream_data` | `this + element + 0x84a` | cannot tell base from index |
| `audio/seq.rs` | `nw4r_snd_strm_player_set_loop_end_to_zero_buffer` | `element + Nw4rSndDetailStrmPlayerElem38::OFFSET_UNK_B68 + voice as usize` | cannot tell base from index |
| `audio/seq.rs` | `nw4r_snd_strm_player_update_data_loop_address` | `element + Nw4rSndDetailStrmPlayerElem38::OFFSET_UNK_B68 + voice as usize` | cannot tell base from index |
| `audio/seq.rs` | `nw4r_snd_strm_player_update_loop_address` | `element + Nw4rSndDetailStrmPlayerElem38::OFFSET_UNK_B68 + voice as usize` | cannot tell base from index |
| `audio/seq.rs` | `nw4r_snd_strm_player_update_playing_block_index` | `element + Nw4rSndDetailStrmPlayerElem38::OFFSET_UNK_B68 + voice as usize` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_anim_curve_execute_f32` | `at(mid + 1)` | no separable base |
| `render/gx_band.rs` | `nw4r_ef_anim_curve_execute_rotate` | `at(mid + 1)` | no separable base |
| `render/gx_band.rs` | `nw4r_ef_anim_curve_execute_texture` | `entries + address as usize` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_anim_curve_execute_u8` | `at(mid + 1)` | no separable base |
| `render/gx_band.rs` | `nw4r_ef_breff_relocate` | `table + middle` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_particle_manager_calc` | `head + read_u32(head) as usize + 6` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_particle_manager_calc` | `node + Nw4rEfParticleManager::at(this).unk_42() as usize + 4` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_particle_manager_create_particle` | `read_u32(Nw4rEfParticleManagerUnk20::at(holder).unk_bc() as usize + 0x20) as usize` | no separable base |
| `render/gx_band.rs` | `nw4r_ef_particle_parameter_initialize` | `dst + Nw4rEfParticleParameter::OFFSET_UNK_7A + axis` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_particle_parameter_initialize` | `src + Nw4rEfParticleParameterDesc::OFFSET_UNK_79 + axis` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_resource_add` | `entry + read_u32(entry) as usize + 0x04` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_resource_relocate_command` | `node as usize + read_u32(node as usize) as usize + 4` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_resource_remove_effect_project` | `node + (Nw4rEfEffectProject::at(node).unk_0() as u32) as usize + 0x04` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_ef_resource_remove_texture_project` | `node + Nw4rEfTextureProject::at(node).unk_0() as usize + 0x04` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_snd_decode_dsp_adpcm` | `state + sample + 0x02` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_snd_decode_dsp_adpcm` | `state + sample` | cannot tell base from index |
| `render/gx_band.rs` | `nw4r_snd_util_calc_volume_ratio` | `0x802F_ABE0usize.wrapping_add(offset)` | wrapping arithmetic |
| `render/gx_band.rs` | `nw4r_snd_wave_file_reader_read_wave_info` | `offset.wrapping_add(base).wrapping_add(4)` | wrapping arithmetic |
| `resource/archive.rs` | `anim_target_apply_child_tracks_a_802b5620` | `target + at + 0x2C` | cannot tell base from index |
| `resource/archive.rs` | `anim_target_apply_child_tracks_b_802b5800` | `system + at` | cannot tell base from index |
| `resource/archive.rs` | `anim_target_apply_child_tracks_b_802b5800` | `system + at` | cannot tell base from index |
| `resource/archive.rs` | `clear_range_field` | `entry + field` | cannot tell base from index |
| `resource/archive.rs` | `clear_range_field` | `entry + field` | cannot tell base from index |
| `resource/archive.rs` | `egg_core_controller_mgr_get_nth_controller` | `(base + index as isize * 4) as usize` | sum done in u32 |
| `resource/archive.rs` | `egg_draw_gx_create_display_list` | `G_SHAPE_COUNTS_D + (index - 11) as usize` | imported constant |
| `resource/archive.rs` | `egg_draw_gx_create_display_list` | `G_SHAPE_COUNTS_D + (index - 5) as usize` | imported constant |
| `resource/archive.rs` | `egg_draw_gx_create_display_list` | `G_SHAPE_COUNTS_D + (index - 7) as usize` | imported constant |
| `resource/archive.rs` | `egg_draw_gx_create_display_list` | `G_SHAPE_COUNTS_D + (index - 9) as usize` | imported constant |
| `resource/archive.rs` | `egg_draw_gx_create_display_list` | `G_SHAPE_COUNTS_D + (index - 9) as usize` | imported constant |
| `resource/archive.rs` | `egg_light_texture_add_light` | `material_table + style` | cannot tell base from index |
| `resource/archive.rs` | `egg_light_texture_add_light` | `style_table + style` | cannot tell base from index |
| `resource/archive.rs` | `egg_light_texture_ctor` | `this + 0x54 + length as usize` | cannot tell base from index |
| `resource/archive.rs` | `egg_light_texture_manager_get_binary_inner` | `EGGLightTextureManagerOwner::at(owner).unk_8() as usize + index.wrapping_mul(4)` | wrapping arithmetic |
| `resource/archive.rs` | `emitter_node_init_from_records_80291d30` | `far.as_ptr() as usize + 3` | anonymous scratch bytes |
| `resource/archive.rs` | `emitter_node_init_from_records_80291d30` | `far.as_ptr() as usize + 3` | anonymous scratch bytes |
| `resource/archive.rs` | `layout_material_bind_gx_state_802b3b00` | `B292_RLYT_DEFAULTS + i * 2` | imported constant |
| `resource/archive.rs` | `nw4r_lyt_anim_resource_calc_animation_num` | `section + table + index as usize * 4` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_lyt_detail_anim_pane_tree_set` | `section + table + index as usize * 4` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_lyt_detail_anim_pane_tree_set` | `section + table + probe as usize * 4` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_lyt_detail_draw_quad` | `block + colour` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_lyt_unnamed_lyt_animation_cpp_get_hermite_curve_value` | `points + ((count * 3 - 2) * 4) as usize` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_lyt_unnamed_lyt_animation_cpp_get_hermite_curve_value` | `points + last` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_ax_voice_reset_delta` | `this + SOURCES[index]` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_ax_voice_set_mix` | `this + FIELDS[field]` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_ax_voice_set_mix` | `this + FIELDS[index]` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_ax_voice_set_mix` | `this + FIELDS[index]` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_ax_voice_set_mix` | `this + FIELDS[index]` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_ax_voice_set_mix` | `this + FIELDS[index]` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_ax_voice_set_mix` | `this + FIELDS[index]` | cannot tell base from index |
| `resource/archive.rs` | `nw4r_snd_detail_basic_player_get_fx_send` | `(this as isize + (index as isize) * 4 + 0x34) as usize` | sum done in u32 |
| `resource/archive.rs` | `nw4r_snd_detail_basic_player_get_remote_out_volume` | `(this as isize + (index as isize) * 4 + 0x40) as usize` | sum done in u32 |
| `resource/archive.rs` | `nw4r_snd_detail_basic_player_set_fx_send` | `(this as isize + (index as isize) * 4 + 0x34) as usize` | sum done in u32 |
| `resource/archive.rs` | `nw4r_snd_detail_basic_player_set_remote_out_volume` | `(this as isize + (index as isize) * 4 + 0x40) as usize` | sum done in u32 |
| `resource/archive.rs` | `nw4r_snd_detail_basic_sound_set_remote_out_volume` | `(this as isize + (index as isize) * 4 + 0xE0) as usize` | sum done in u32 |
| `resource/archive.rs` | `read_render_object_to_draw_record_802c51d0` | `SDA2_BYTE_TABLE_3D68_F240 + index` | imported constant |
| `resource/archive.rs` | `recompute_child_fields_from_height_802c3980` | `SDA2_BYTES_3D30_E237 + kind as usize` | imported constant |
| `resource/archive.rs` | `row_table_lerp_mode2_blocks_802c9420` | `row + byte` | cannot tell base from index |
| `resource/archive.rs` | `row_table_load_transfer_block_802c8d10` | `row + byte` | cannot tell base from index |
| `resource/archive.rs` | `row_table_load_transfer_block_802c8d10` | `row + byte` | cannot tell base from index |
| `resource/archive.rs` | `row_table_write_transfer_block_802c9310` | `row + byte` | cannot tell base from index |
| `resource/bres.rs` | `arc_append_component` | `out + len as usize` | cannot tell base from index |
| `resource/bres.rs` | `arc_append_component` | `out + next as usize` | cannot tell base from index |
| `resource/bres.rs` | `arc_warning_dir` | `out + len as usize` | cannot tell base from index |
| `resource/bres.rs` | `arc_warning_dir` | `out + len as usize` | cannot tell base from index |
| `resource/bres.rs` | `console_end_row` | `base + row_stride * row as usize + cursor` | stride not a constant |
| `resource/bres.rs` | `egg_search_inside_with_path` | `path + old_len as usize` | cannot tell base from index |
| `resource/bres.rs` | `mdl_section_entry` | `section as usize + index.wrapping_add(1) as usize * RES_DICT_NODE + RES_SECTION_ENTRY_BASE` | wrapping arithmetic |
| `resource/bres.rs` | `nw4r_db_detail_direct_print_setup_fb` | `CONSOLE_COMPONENTS + 0x0A` | imported constant |
| `resource/bres.rs` | `nw4r_db_detail_direct_print_setup_fb` | `CONSOLE_COMPONENTS + 2` | imported constant |
| `resource/bres.rs` | `nw4r_db_detail_direct_print_setup_fb` | `CONSOLE_COMPONENTS + 4` | imported constant |
| `resource/bres.rs` | `nw4r_db_detail_direct_print_setup_fb` | `CONSOLE_COMPONENTS + 6` | imported constant |
| `resource/bres.rs` | `nw4r_db_detail_direct_print_setup_fb` | `CONSOLE_COMPONENTS + 8` | imported constant |
| `resource/bres.rs` | `nw4r_db_detail_direct_print_setup_fb` | `CONSOLE_PALETTE_BYTES + 2` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_COMPONENTS + 0x0A` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_COMPONENTS + 2` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_COMPONENTS + 4` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_COMPONENTS + 6` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_COMPONENTS + 8` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_PALETTE_BYTES + 1` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_PALETTE_BYTES + 2` | imported constant |
| `resource/bres.rs` | `nw4r_db_direct_print_init` | `CONSOLE_PALETTE_BYTES + 3` | imported constant |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 3) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 3) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 3) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 4) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 4) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 4) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 5) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 5) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 6) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 6) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 7) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_anm_tex_srt_get_anm_result` | `out + (row * 5 + 7) * 4` | index may be negative or is a sum |
| `resource/bres.rs` | `nw4r_g3d_res_tev_gxset_tev_order` | `base + *value_out as usize + TEXGEN_RECORD_COMMANDS` | cannot tell base from index |
| `resource/registry.rs` | `delete_children` | `node + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_arc_load_arc_list_delete` | `array.wrapping_add((index as u32) << 2) as usize` | wrapping arithmetic |
| `resource/registry.rs` | `f_arc_load_arc_list_load` | `array.wrapping_add((index as u32) << 2) as usize` | wrapping arithmetic |
| `resource/registry.rs` | `f_base_get_child_process_create_state` | `node as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_base_get_connect_child` | `child as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_base_get_connect_parent` | `parent as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_manager_search_base_by_group_type` | `found as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_manager_search_base_by_prof_name` | `found as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_tr_mg_ba_fu_tree_list_proc` | `node as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_tr_mg_ba_search_node_by_group_type` | `node as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `f_tr_mg_ba_search_node_by_prof_name` | `node as usize + CONNECT_OWNER` | imported constant |
| `resource/registry.rs` | `m2d_anm_res_v2_create` | `m2d_anm_res_v2.unk_14().wrapping_add(offset) as usize` | wrapping arithmetic |
| `resource/registry.rs` | `m3d_remove_fog_mgr` | `table.wrapping_add(byte_offset)` | wrapping arithmetic |
| `resource/registry.rs` | `m_pad_clear_wpad_info` | `SDA_BASE - 0x520C + index` | subtraction or shift |
| `resource/registry.rs` | `m_pad_get_battery_level_ch` | `SDA_BASE - 0x520C + index` | subtraction or shift |
| `resource/registry.rs` | `u_get_atan_table` | `(W93_ANGLE_TABLE as u32).wrapping_add(offset) as usize` | wrapping arithmetic |
| `runtime/bt.rs` | `blend_byte` | `base + at` | cannot tell base from index |
| `runtime/bt.rs` | `blend_byte` | `base + at` | cannot tell base from index |
| `runtime/bt.rs` | `btm_esco_proc_conn_chg` | `slot + CONN_SLOT_BDADDR + byte` | cannot tell base from index |
| `runtime/bt.rs` | `btm_read_local_addr_complete` | `BTM_LOCAL_BDADDR + 5 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_read_remote_features_complete` | `slot + SLOT_FEATURE_BYTES + i` | cannot tell base from index |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 0x15 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 0x15 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 5 - i` | subtraction or shift |
| `runtime/bt.rs` | `btm_return_link_keys_evt` | `entry + 5 - i` | subtraction or shift |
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
| `runtime/bt.rs` | `sdpu_build_uuid_seq` | `cursor + 1 + i` | cannot tell base from index |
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
| `runtime/dvd.rs` | `cb_for_state_getting_error` | `DVD_EVENT_RING - 8 + slot as usize * 0x14` | subtraction or shift |
| `runtime/dvd.rs` | `cb_for_state_open_partition2` | `DVD_EVENT_RING - 8 + slot as usize * 0x14` | subtraction or shift |
| `runtime/dvd.rs` | `create_item_by_id` | `(SETTINGS_DIR_BASE + 8 + count as usize * 2) as usize` | sum done in u32 |
| `runtime/dvd.rs` | `create_item_by_id` | `record + 2 + name_len as usize` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c1` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c1` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c1` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c1` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c1` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c2` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c2` | cannot tell base from index |
| `runtime/dvd.rs` | `de010_debounce` | `ctx + c2` | cannot tell base from index |
| `runtime/dvd.rs` | `delete_item_by_id` | `(SETTINGS_DIR_BASE as isize + 6 + records as isize * 2) as usize` | sum done in u32 |
| `runtime/dvd.rs` | `delete_item_by_id` | `(SETTINGS_DIR_BASE as isize + bias as isize - id as isize * 2) as usize` | sum done in u32 |
| `runtime/dvd.rs` | `dvd_read_completion_801cb010` | `DVD_EVENT_RING - 8 + slot as usize * 0x14` | subtraction or shift |
| `runtime/dvd.rs` | `dvd_tolower` | `table + c as usize` | cannot tell base from index |
| `runtime/dvd.rs` | `gx_calculate_v_lim` | `SDA_GX_TEX_SIZE_A + ((texgen >> 11) & 3) as usize` | imported constant |
| `runtime/dvd.rs` | `gx_calculate_v_lim` | `SDA_GX_TEX_SIZE_A + ((texgen >> 9) & 3) as usize` | imported constant |
| `runtime/dvd.rs` | `gx_calculate_v_lim` | `SDA_GX_TEX_SIZE_B + ((texgen >> 13) & 3) as usize` | imported constant |
| `runtime/dvd.rs` | `gx_calculate_v_lim` | `SDA_GX_TEX_SIZE_B + ((texgen >> 15) & 3) as usize` | imported constant |
| `runtime/dvd.rs` | `gx_calculate_v_lim` | `SDA_GX_TEX_SIZE_C + ((texcoord >> (2 * field)) & 3) as usize` | subtraction or shift |
| `runtime/dvd.rs` | `gx_init_tex_obj_filter` | `SDA_BASE - 0x6088 + index as usize` | subtraction or shift |
| `runtime/dvd.rs` | `gx_set_copy_filter` | `filter + 4 + tap` | cannot tell base from index |
| `runtime/dvd.rs` | `gx_set_copy_filter` | `filter + tap` | cannot tell base from index |
| `runtime/dvd.rs` | `gx_set_copy_filter` | `table + group * 6 + field` | cannot tell base from index |
| `runtime/dvd.rs` | `mem_append_list_object` | `tail + stride + 4` | cannot tell base from index |
| `runtime/dvd.rs` | `mem_get_next_list_object` | `node + stride + 4` | cannot tell base from index |
| `runtime/dvd.rs` | `mem_remove_list_object` | `next + stride` | cannot tell base from index |
| `runtime/dvd.rs` | `mem_remove_list_object` | `prev + stride + 4` | cannot tell base from index |
| `runtime/dvd.rs` | `nand_generate_abs_path` | `out + copied as usize - 1` | subtraction or shift |
| `runtime/dvd.rs` | `nand_generate_abs_path` | `out + copied as usize - 1` | subtraction or shift |
| `runtime/dvd.rs` | `nand_get_type_801dab90` | `buffer.as_ptr() as usize + 9` | anonymous scratch bytes |
| `runtime/dvd.rs` | `nand_get_type_801dab90` | `buffer.as_ptr() as usize + length - 1` | subtraction or shift |
| `runtime/dvd.rs` | `nand_get_type_801dab90` | `buffer.as_ptr() as usize + length - 1` | subtraction or shift |
| `runtime/dvd.rs` | `nand_get_type_801dab90` | `path_buffer + length - 1` | subtraction or shift |
| `runtime/dvd.rs` | `nand_get_type_801dab90` | `path_buffer + length - 1` | subtraction or shift |
| `runtime/dvd.rs` | `psmtx_concat_array` | `b + Mtx34::OFFSET_M10 + o` | cannot tell base from index |
| `runtime/dvd.rs` | `psmtx_concat_array` | `b + Mtx34::OFFSET_M20 + o` | cannot tell base from index |
| `runtime/dvd.rs` | `psmtx_concat_array` | `b + o` | cannot tell base from index |
| `runtime/dvd.rs` | `psmtx_concat` | `b + Mtx34::OFFSET_M10 + o` | cannot tell base from index |
| `runtime/dvd.rs` | `psmtx_concat` | `b + Mtx34::OFFSET_M20 + o` | cannot tell base from index |
| `runtime/dvd.rs` | `psmtx_concat` | `b + o` | cannot tell base from index |
| `runtime/dvd.rs` | `psmtx_mult_vec` | `base + o` | cannot tell base from index |
| `runtime/dvd.rs` | `rc_get_data` | `input + used as usize` | cannot tell base from index |
| `runtime/dvd.rs` | `scf1` | `out + written as usize` | cannot tell base from index |
| `runtime/dvd.rs` | `sda_table_byte` | `(SDA_BASE as isize + offset + index as isize) as usize` | sum done in u32 |
| `runtime/dvd.rs` | `settings_record` | `SETTINGS_DIR_BASE.wrapping_add(slot_offset)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_alloc_index` | `HANDLE_ID_TO_SLOT.wrapping_add(id as usize)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_free_index_by_key` | `HANDLE_SLOT_TO_ID.wrapping_add(slot as usize)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_free_index` | `HANDLE_ID_TO_SLOT.wrapping_add(id as isize as usize)` | wrapping arithmetic |
| `runtime/ids.rs` | `hbm_get_index` | `HANDLE_ID_TO_SLOT.wrapping_add(id as usize)` | wrapping arithmetic |
| `runtime/init.rs` | `os_init` | `sda(SLOT_BOOT_TIME + 4)` | no separable base |
| `runtime/input.rs` | `bta_dm_acl_change` | `payload.as_mut_ptr() as usize + 6` | anonymous scratch bytes |
| `runtime/input.rs` | `bta_dm_pm_cback` | `BTA_DM_HID_HANDLE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_cback` | `BTA_DM_HID_HANDLE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_cback` | `BTA_DM_HID_VALUE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_cback` | `BTA_DM_HID_VALUE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_set_mode` | `BTA_DM_HID_HANDLE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_set_mode` | `BTA_DM_HID_QUALITY + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_set_mode` | `BTA_DM_HID_VALUE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_set_mode` | `BTA_DM_SEC_IN_USE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_pm_set_mode` | `BTA_DM_SEC_IN_USE + offset` | imported constant |
| `runtime/input.rs` | `bta_dm_rm_cback` | `table + entry + 1` | cannot tell base from index |
| `runtime/input.rs` | `bta_dm_rm_cback` | `table + entry + 2` | cannot tell base from index |
| `runtime/input.rs` | `bta_dm_rm_cback` | `table + entry` | cannot tell base from index |
| `runtime/input.rs` | `bta_dm_sdp_result` | `BTA_DM_CLOCK_TABLE + (index.wrapping_sub(1) as usize) * 2` | wrapping arithmetic |
| `runtime/input.rs` | `bta_hh_sm_execute` | `BTA_HH_STATE_TABLE + (state.wrapping_sub(1) as usize) * 4` | wrapping arithmetic |
| `runtime/input.rs` | `bta_hh_sm_execute` | `transition + pair + 1` | cannot tell base from index |
| `runtime/input.rs` | `bta_hh_sm_execute` | `transition + pair` | cannot tell base from index |
| `runtime/input.rs` | `decode_accel_dpd_ext_report_801e8ee0` | `control + centre` | cannot tell base from index |
| `runtime/input.rs` | `decode_accel_dpd_report_801e8700` | `control + centre` | cannot tell base from index |
| `runtime/input.rs` | `decode_accel_ext_report_801e83e0` | `control + centre` | cannot tell base from index |
| `runtime/input.rs` | `decode_accel_report_801e82d0` | `control + centre` | cannot tell base from index |
| `runtime/input.rs` | `decode_status_report_801e6d10` | `SDA_WPAD_4BB0 + channel as usize` | imported constant |
| `runtime/input.rs` | `get_control_block_or_call_with_handle_801e0e10` | `(0x803A_0000 - 0x1CD0 + (channel << 2)) as usize` | sum done in u32 |
| `runtime/input.rs` | `gki_buf_corrupted` | `buf + size` | cannot tell base from index |
| `runtime/input.rs` | `gki_create_pool` | `GKI_POOL_ORDER + cursor - 1` | subtraction or shift |
| `runtime/input.rs` | `gki_init_free_queue` | `block + aligned as usize + 8` | cannot tell base from index |
| `runtime/input.rs` | `gki_send_event` | `GKI_CRITICAL_STACK + ((depth.wrapping_sub(1) as usize * 4) & 0x3FC)` | wrapping arithmetic |
| `runtime/input.rs` | `gki_shutdown` | `GKI_CRITICAL_STACK + ((depth as usize - 1) * 4 & 0x3FC)` | index may be negative or is a sum |
| `runtime/input.rs` | `hcisu_h2_receive_msg` | `HID_RX_HEADER_SIZE + packet_type - 1` | subtraction or shift |
| `runtime/input.rs` | `hcisu_h2_receive_msg` | `HID_RX_HEADER_SIZE + packet_type - 1` | subtraction or shift |
| `runtime/input.rs` | `latch_wpad_mode_byte_801e3980` | `(0x803A_0000 - 0x1CD0 + (channel << 2)) as usize` | sum done in u32 |
| `runtime/input.rs` | `parse_cl_data` | `SDA_WPAD_4BAC + channel as usize` | imported constant |
| `runtime/input.rs` | `parse_dpd_data` | `data + (i & 0xFE) * 2 + shift + 2` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpd_data` | `data + source + 1` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpd_data` | `data + source + 2` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpd_data` | `data + source` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2A` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2A` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2A` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2C` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2C` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2C` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2E` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2E` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x2E` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x30` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x30` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x30` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x32` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x32` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x34` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x34` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x34` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + field + 0x34` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 0x0C` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 0x0C` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 0x0C` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 0x0E` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 10` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 10` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 10` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 8` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 8` | cannot tell base from index |
| `runtime/input.rs` | `parse_dpdex_data` | `block + sample + 8` | cannot tell base from index |
| `runtime/input.rs` | `wpa_di_decode` | `control + WPADControlBlock::OFFSET_UNK_924 + key as usize` | cannot tell base from index |
| `runtime/input.rs` | `wpa_di_decode` | `control + WPADControlBlock::OFFSET_UNK_92C + key as usize` | cannot tell base from index |
| `runtime/input.rs` | `wpa_di_hid_parser` | `KPAD_REPORT_TABLE + (report_id.wrapping_sub(0x20) as usize) * 4` | wrapping arithmetic |
| `runtime/input.rs` | `wpad_abort_init_extension` | `SDA_WPAD_4BB0 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_abort_init_extension` | `SDA_WPAD_4BB0 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_connection_callback` | `SDA_WPAD_4BD0 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_control_init_801df570` | `SDA_WPAD_4C04 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_control_init_801df570` | `SDA_WPAD_4C08 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_control_speaker` | `SDA2_KPAD_TEMPLATE_4DA0 + index` | imported constant |
| `runtime/input.rs` | `wpad_get_dev_config` | `data + start + 10` | cannot tell base from index |
| `runtime/input.rs` | `wpad_get_dev_config` | `data + start + 9` | cannot tell base from index |
| `runtime/input.rs` | `wpad_get_ext_config` | `SDA_WPAD_4BA4 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_get_ext_config` | `SDA_WPAD_4BA8 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_get_ext_config` | `base + start + 0x0E` | cannot tell base from index |
| `runtime/input.rs` | `wpad_get_ext_config` | `base + start + 0x0F` | cannot tell base from index |
| `runtime/input.rs` | `wpad_get_ext_config` | `base + start + byte` | cannot tell base from index |
| `runtime/input.rs` | `wpad_get_ext_type` | `SDA_WPAD_4BA8 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_get_ext_type` | `SDA_WPAD_4BA8 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_get_ext_type` | `SDA_WPAD_4BAC + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_get_ext_type` | `SDA_WPAD_4BAC + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_init_801df7f0` | `SDA_WPAD_4BD0 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_init_801df7f0` | `SDA_WPAD_4C04 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_init_801df7f0` | `SDA_WPAD_4C08 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_retrieve_channel` | `SDA_WPAD_4BD0 + channel as usize` | imported constant |
| `runtime/input.rs` | `wpad_retrieve_channel` | `SDA_WPAD_4BD0 + index` | imported constant |
| `runtime/input.rs` | `wpad_set_auto_sampling_buf` | `buffer as usize + i as usize * length as usize + 0x29` | stride not a constant |
| `runtime/input.rs` | `wud_security_event_stack_callback` | `address + 5 - index` | subtraction or shift |
| `runtime/link.rs` | `add_section_base` | `module + section_field` | cannot tell base from index |
| `runtime/link.rs` | `sub_section_base` | `module + section_field` | cannot tell base from index |
| `runtime/os.rs` | `complete_transfer` | `buffer + (words as usize * 4 + index as usize)` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize + 1` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize + 1` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize + 1` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize + 2` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize + 2` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize + 3` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize + 3` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + here as usize` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + mid as usize + 1` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + mid as usize + 1` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + mid as usize + 2` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + mid as usize + 3` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + mid as usize` | cannot tell base from index |
| `runtime/os.rs` | `expand_font_sheet` | `dst + mid as usize` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_chr_blend_construct` | `block + total + index * 4` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_chr_res_construct` | `(sda(WAVE96_RECORD_TABLE) as isize + NW4RAnmResChr::at(record).unk_24().to_bits() as isize * 4) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_chr_res_construct` | `index_array + offset` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_mat_clr_override_construct` | `block + payload as usize + index as usize * 4` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_mat_clr_res_construct` | `(sda(WAVE96_RECORD_TABLE) as isize + NW4RAnmResMatClr::at(record).unk_24().to_bits() as isize * 4) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_mat_clr_res_construct` | `index_array + offset` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_tex_pat_res_construct` | `(sda(WAVE96_RECORD_TABLE) as isize + NW4RAnmResTexPat::at(record).unk_38() as isize * 4) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_tex_pat_res_construct` | `index_array + offset` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_tex_srt_res_construct` | `(sda(WAVE96_RECORD_TABLE) as isize + NW4RAnmResTexSrt::at(record).unk_28() as isize * 4) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_tex_srt_res_construct` | `index_array + offset` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_anm_obj_vis_res_construct` | `(sda(WAVE96_RECORD_TABLE) as isize + NW4RAnmResVis::at(record).unk_24().to_bits() as isize * 4) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_calc_skinning` | `root_object + NW4RNodeTreeRoot::OFFSET_UNK_4C + NW4RNodeTreeRoot::at(root_object).unk_70() as usize` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_detail_copy32_byte_blocks` | `out + word * 8` | 64-bit access |
| `runtime/os.rs` | `nw4r_g3d_detail_copy32_byte_blocks` | `out + word * 8` | 64-bit access |
| `runtime/os.rs` | `nw4r_g3d_detail_get_ind_mtx_op` | `matrix_ptr + base + 0x10` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_detail_get_ind_mtx_op` | `matrix_ptr + base + 0x10` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_detail_get_ind_mtx_op` | `matrix_ptr + base + 0x20` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_detail_get_ind_mtx_op` | `matrix_ptr + base + 0x20` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_detail_get_ind_mtx_op` | `matrix_ptr + base` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_detail_get_ind_mtx_op` | `matrix_ptr + base` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x60 + component)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x64 + component)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x64 + vertex)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x64 + vertex)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x80 + slot * 4)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x80 + table * 4)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x80 + vertex * 8)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x90 + vertex * 8 + 4)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0x90 + vertex * 8)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0xa0 + vertex * 8 + 4)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_draw1_mat1_shp_directly` | `at(0xa0 + vertex * 8)` | no separable base |
| `runtime/os.rs` | `nw4r_g3d_g3_d_state_unnamed_g3d_state_cpp_light_state_load_light_set` | `group + position` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_g3_d_state_unnamed_g3d_state_cpp_light_state_set_light_setting` | `record + NW4RG3dStateRes::OFFSET_UNK_24 + used as usize` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_g3d_init` | `(sda2(WAVE92_RASTER_INDEX_TABLE) as isize + field_4 as isize) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_res_anm_light_get_anm_result` | `context + table + index + 0x20` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_res_light_set_bind` | `header + NW4RResAnmScn::OFFSET_UNK_1C + entry as usize` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_scn_group_scn_group_g3_dproc_gather_scnobj` | `(list + index * 4) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_scn_group_scn_group_g3_dproc_gather_scnobj` | `(list + index * 4) as usize` | sum done in u32 |
| `runtime/os.rs` | `nw4r_g3d_scn_mdl_construct` | `root + NW4RScnMdl::OFFSET_UNK_4C + NW4RScnMdl::at(root).unk_70() as usize` | cannot tell base from index |
| `runtime/os.rs` | `nw4r_g3d_scn_mdl_simple_scn_mdl_smpl_calc_posture` | `scene + NW4RScnMdlSimple::OFFSET_UNK_4C + NW4RScnMdlSimple::at(scene).unk_70() as usize` | cannot tell base from index |
| `runtime/os.rs` | `os_calc_crc32` | `TABLE + (((crc ^ (byte >> 4) as u32) & 0xf) as usize) * 4` | subtraction or shift |
| `runtime/os.rs` | `os_get_font_texel` | `font + OsFont::OFFSET_UNK_2C + palette as usize` | cannot tell base from index |
| `runtime/os.rs` | `os_get_font_texel` | `font.wrapping_add(*glyph as usize) .wrapping_add(OsFont::at(font).unk_22() as usize)` | wrapping arithmetic |
| `runtime/os.rs` | `os_get_font_texel` | `image_base.wrapping_add(pixel.wrapping_add(page_offset) as usize)` | wrapping arithmetic |
| `runtime/os.rs` | `os_get_play_time` | `source + OsPlayTimeRecord::OFFSET_UNK_98 + last` | cannot tell base from index |
| `runtime/os.rs` | `os_get_play_time` | `source + OsPlayTimeRecord::OFFSET_UNK_9C + last` | cannot tell base from index |
| `runtime/os.rs` | `os_protect_range` | `(index * 4 + 0xCC00_4000) as usize` | sum done in u32 |
| `runtime/os.rs` | `os_protect_range` | `(index * 4 + 0xCC00_4002) as usize` | sum done in u32 |
| `runtime/os.rs` | `os_write_nandboot_info` | `cursor - 0x40 + tail * 4` | subtraction or shift |
| `runtime/os.rs` | `read_font` | `base.wrapping_add(index as usize)` | wrapping arithmetic |
| `runtime/os.rs` | `update_camera_param_group_802539c0` | `object + field` | cannot tell base from index |
| `runtime/os.rs` | `update_camera_param_group_802539c0` | `object + field` | cannot tell base from index |
| `runtime/os.rs` | `update_camera_param_group_802539c0` | `params + source` | cannot tell base from index |
| `runtime/os.rs` | `update_camera_param_group_802539c0` | `params + source` | cannot tell base from index |
| `runtime/os.rs` | `w104_colour` | `context + field` | cannot tell base from index |
| `runtime/os.rs` | `w104_colour` | `context + field` | cannot tell base from index |
| `runtime/os.rs` | `w104_track` | `context + field` | cannot tell base from index |
| `runtime/os.rs` | `w104_track` | `context + field` | cannot tell base from index |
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
| `stage/bg_unit.rs` | `bg_unit_model_resolve_names` | `model + table.2` | cannot tell base from index |
| `stage/eff_wan_chain.rs` | `wanwan_models_load` | `G_WANWAN_NAMES + (index & 1) as usize * 4` | imported constant |
| `stage/far_bg.rs` | `da_far_bg_effect_execute` | `record + clip as usize + DaFarBGCMdlDataT::OFFSET_UNK_12` | cannot tell base from index |
| `stage/far_bg.rs` | `da_far_bg_reserve_model` | `this + class as usize + DaFarBG::OFFSET_UNK_5E8` | cannot tell base from index |
| `stage/ice.rs` | `da_ice_calc_float_angle` | `W106_R2_5AE8_OFFSETS + parity * 2` | imported constant |
| `stage/ice.rs` | `da_ice_check_pl_hasami_wall` | `R2_5AD0_HINT_TABLE + (hint as usize) * 4` | imported constant |
| `stage/ice.rs` | `da_ice_initialize_state_throw` | `W102_R2_5A20 + side` | imported constant |
| `stage/ice.rs` | `da_ice_initialize_state_throw` | `W102_R2_5A28 + side` | imported constant |
| `stage/light.rs` | `d_light_set_far_light` | `W85_F_6854 + 8` | imported constant |
| `stage/ship_cannon.rs` | `ship_cannon_run_highlight_fade` | `this + DaShipCannon::OFFSET_UNK_620 + behind` | cannot tell base from index |
| `stage/ship_gear.rs` | `da_ship_gear_set_ride_on` | `(this as isize + 0x534 + index) as usize` | sum done in u32 |
| `stage/water_move.rs` | `water_move_reevaluate_player_mask` | `(rel(0x807C_E840i64) + slot as i64) as usize` | sum done in u32 |
| `stage/wipe_circle.rs` | `d_wipe_circle_center_pos_set` | `WIPE_CIRCLE_FOLLOW_SRC_A + word * 8` | imported constant |
| `stage/wipe_circle.rs` | `d_wipe_circle_center_pos_set` | `WIPE_CIRCLE_FOLLOW_SRC_B + word * 8` | imported constant |
| `stage/wire_move.rs` | `wire_move_next_float_step` | `table + ((index - 1) * 4) as usize` | cannot tell base from index |
| `stage/yogan_intermittent.rs` | `da_yogan_intermittent_execute_state_splush_mid` | `rel(0x807D_0338) + ((FBase::at(actor).params() >> 10) & 0x1C) as usize` | subtraction or shift |
| `stage/yogan_intermittent.rs` | `da_yogan_intermittent_execute_state_splush` | `rel(0x807D_0338) + ((FBase::at(actor).params() >> 10) & 0x1C) as usize` | subtraction or shift |
