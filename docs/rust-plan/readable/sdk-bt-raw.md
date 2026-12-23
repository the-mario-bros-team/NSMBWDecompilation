# Raw accesses left in the runtime files

One row per function and pointer that is still read or written with `read_*`/`write_*` rather than a
view accessor, apart from fixed addresses with named constants (globals, static tables, hardware
registers). The reasons for byte buffers come from the helpers that classified each pointer.

| file | function | pointer | why |
|---|---|---|---|
| `bt.rs` | `btm_acl_created` | `bd_addr` | BD_ADDR bytes 0..5 |
| `bt.rs` | `btm_acl_created` | `device` | structure BtmDevRec: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_delete_stored_key` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_delete_stored_key` | `bd_addr` | BD_ADDR byte written into command params |
| `bt.rs` | `btsnd_hcic_write_dev_class` | `value` | device class bytes |
| `bt.rs` | `btsnd_hcic_write_cur_iac_lap` | `dst` | LAP bytes written by index |
| `bt.rs` | `btsnd_hcic_write_cur_iac_lap` | `cursor` | LAP byte cursor |
| `bt.rs` | `port_find_mcb_dlci_port` | `chan` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `rfc_calc_fcs` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_detail_res_write_cp_cmd` | `dst` | GX command bytes |
| `bt.rs` | `btm_is_acl_connection_up` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `btsnd_hcic_switch_role` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_switch_role` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `btsnd_hcic_set_event_filter` | `dst` | BD_ADDR bytes copied into params |
| `bt.rs` | `btsnd_hcic_set_event_filter` | `src` | BD_ADDR bytes reversed |
| `bt.rs` | `btsnd_hcic_set_event_filter` | `cursor` | byte cursor |
| `bt.rs` | `btsnd_hcic_change_name` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_change_name` | `src` | name string bytes |
| `bt.rs` | `btsnd_hcic_set_afh_channels` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_vendor_spec_cmd` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_vendor_spec_cmd` | `src` | vendor payload bytes |
| `bt.rs` | `btm_set_link_policy` | `mask` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_set_link_policy` | `features` | local feature byte array |
| `bt.rs` | `btm_read_link_policy_complete` | `report` | HCI event report bytes |
| `bt.rs` | `btm_read_remote_version_complete` | `report` | HCI event report bytes |
| `bt.rs` | `btm_read_remote_features_complete` | `report` | HCI event report bytes |
| `bt.rs` | `btm_read_remote_features_complete` | `slot` | structure BtmAclConn: offset computed at run time or passed on as an address |
| `bt.rs` | `l2c_link_sec_comp` | `bd_addr` | BD_ADDR byte |
| `bt.rs` | `forward_peer_data` | `header` | L2CAP header bytes written inside frame body |
| `bt.rs` | `l2cu_send_peer_config_req` | `option` | option TLV bytes |
| `bt.rs` | `l2cu_send_peer_config_req` | `cfg` | structure L2cCfgInfo: offset computed at run time or passed on as an address |
| `bt.rs` | `l2cu_send_peer_config_req` | `at` | option TLV bytes |
| `bt.rs` | `l2cu_send_peer_config_rsp` | `option` | option TLV bytes |
| `bt.rs` | `l2cu_send_peer_config_rsp` | `cfg` | structure L2cCfgInfo: offset computed at run time or passed on as an address |
| `bt.rs` | `l2cu_send_peer_config_rsp` | `at` | option TLV bytes |
| `bt.rs` | `l2cu_process_peer_cfg_req` | `channel` | structure L2cCcb: offset computed at run time or passed on as an address |
| `bt.rs` | `l2cu_process_peer_cfg_rsp` | `channel` | structure L2cCcb: offset computed at run time or passed on as an address |
| `bt.rs` | `l2cu_process_our_cfg_req` | `channel` | structure L2cCcb: offset computed at run time or passed on as an address |
| `bt.rs` | `l2cu_process_our_cfg_rsp` | `channel` | structure L2cCcb: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_g3d_detail_res_write_bp_cmd_80239980` | `dst` | GX command bytes |
| `bt.rs` | `nw4r_g3d_detail_res_write_bp_cmd_802399b0` | `dst` | GX command bytes |
| `bt.rs` | `nw4r_g3d_detail_res_write_xf_cmd` | `dst` | GX command bytes |
| `bt.rs` | `nw4r_g3d_res_tex_obj_get_tex_obj` | `holder` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_res_tex_obj_is_valid_tex_obj` | `holder` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_res_tex_obj_is_valid_tex_obj` | `base` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_res_tlut_obj_get_tlut` | `holder` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_anm_obj_mat_clr_release` | `data` | u16 array written at an offset |
| `bt.rs` | `nw4r_g3d_anm_obj_chr_node_detach_all` | `table` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_set_perspective` | `holder` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_get_viewport` | `holder` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_get_viewport` | `out0` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_get_viewport` | `out1` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_get_viewport` | `out2` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_get_viewport` | `out3` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_get_viewport` | `out4` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_camera_get_viewport` | `out5` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_fog_copy_to` | `holder` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_g3d_fog_copy_to` | `out` | caller out buffer of u32 pairs |
| `bt.rs` | `nw4r_g3d_fog_copy_to` | `source` | structure G3dFog: offset computed at run time or passed on as an address |
| `bt.rs` | `read_le16` | `addr` | byte pair read at address |
| `bt.rs` | `btm_read_hci_buf_size_complete` | `event` | HCI event parameter bytes |
| `bt.rs` | `btm_read_local_version_complete` | `event` | HCI event parameter bytes |
| `bt.rs` | `btm_read_local_features_complete` | `features` | local feature bytes |
| `bt.rs` | `btm_read_local_name_complete` | `event` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_read_local_addr_complete` | `event` | HCI event parameter bytes |
| `bt.rs` | `btm_read_local_version` | `out` | out-parameter u16s |
| `bt.rs` | `btm_read_stored_link_key_complete` | `base` | stored-link-key event built as byte stream |
| `bt.rs` | `btm_read_stored_link_key_complete` | `reply` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_write_stored_link_key_complete` | `base` | stored-link-key event built as byte stream |
| `bt.rs` | `btm_write_stored_link_key_complete` | `reply` | command-complete parameter bytes |
| `bt.rs` | `btm_delete_stored_link_key_complete` | `base` | stored-link-key event built as byte stream |
| `bt.rs` | `btm_delete_stored_link_key_complete` | `reply` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_return_link_keys_evt` | `event` | HCI event parameter bytes |
| `bt.rs` | `btm_return_link_keys_evt` | `entry` | HCI event entry bytes |
| `bt.rs` | `nw4r_ut_list_get_next` | `base` | caller object base; offset supplied at runtime |
| `bt.rs` | `nw4r_ut_list_get_prev` | `base` | caller object base; offset supplied at runtime |
| `bt.rs` | `nw4r_ut_dvd_file_stream_destruct` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `ipc_read_reg` | `addr` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `ipc_write_reg` | `addr` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `strnlen` | `text` | string bytes |
| `bt.rs` | `nw4r_ut_nand_file_stream_destruct` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_nand_file_stream_open_8022ab50` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_font_init_reader_func` | `word12` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_font_init_reader_func` | `word4` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_font_init_reader_func` | `word8` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btsnd_hcic_pin_code_neg_reply` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_pin_code_neg_reply` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `btsnd_hcic_rmt_name_req` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_rmt_name_req` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `btsnd_hcic_rmt_name_req_cancel` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_rmt_name_req_cancel` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `btsnd_hcic_inquiry` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_inquiry` | `id` | LAP id bytes |
| `bt.rs` | `btsnd_hcic_accept_conn` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_accept_conn` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `btsnd_hcic_reject_conn` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_reject_conn` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `wbt_ext_create_record` | `base` | wbt record frame; struct not identified |
| `bt.rs` | `gap_conn_init` | `table` | GAP connection static table |
| `bt.rs` | `hid_host_get_sdp_record` | `record_addr` | SDP record address word |
| `bt.rs` | `rfc_set_port_state` | `flags_src` | 9-byte port-state source parameter block |
| `bt.rs` | `rfc_set_port_state` | `dst` | 9-byte port-state destination block |
| `bt.rs` | `rfcomm_start_rsp` | `addr` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_send_buf_uih` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_send_buf_uih` | `start` | structure RfcFrame: offset computed at run time or passed on as an address |
| `bt.rs` | `rfc_send_msc` | `src` | MSC parameter bytes |
| `bt.rs` | `rfc_send_rpn` | `src` | RPN parameter bytes |
| `bt.rs` | `rfc_check_fcs` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_check_mcb_active` | `port` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `rfc_sec_check_complete` | `addr` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_add_uuid_sequence` | `base` | UUID element bytes |
| `bt.rs` | `sdp_add_uuid_sequence` | `source` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_add_service_class_id_list` | `base` | service class byte buffer |
| `bt.rs` | `sdp_add_service_class_id_list` | `source` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdpu_build_uuid_seq` | `dst` | UUID sequence destination bytes |
| `bt.rs` | `sdpu_build_uuid_seq` | `record` | UUID record data words |
| `bt.rs` | `sdpu_build_uuid_seq` | `cursor` | UUID sequence byte cursor |
| `bt.rs` | `sdp_snd_service_search_req` | `cursor` | SDP request byte cursor |
| `bt.rs` | `sdp_disc_server_rsp` | `header` | SDP PDU header bytes |
| `bt.rs` | `process_service_search_rsp` | `source` | SDP PDU payload bytes |
| `bt.rs` | `process_service_search_rsp` | `this` | structure SdpCcb: offset computed at run time or passed on as an address |
| `bt.rs` | `process_service_attr_rsp` | `continuation` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_attr_rsp` | `this` | structure SdpCcb: offset computed at run time or passed on as an address |
| `bt.rs` | `process_service_attr_rsp` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_search_attr_rsp` | `data` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_search_attr_rsp` | `cursor` | SDP attribute cursor bytes |
| `bt.rs` | `save_attr_seq` | `start` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `save_attr_seq` | `cursor` | SDP attribute cursor bytes |
| `bt.rs` | `sdp_config_cfm` | `result` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_server_handle_client_req` | `header` | SDP PDU header bytes |
| `bt.rs` | `btsnd_hcic_reject_esco_conn` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_reject_esco_conn` | `bd_addr` | BD_ADDR bytes |
| `bt.rs` | `btsnd_hcic_read_stored_key` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_read_stored_key` | `bd_addr` | BD_ADDR byte array read backwards |
| `bt.rs` | `btm_sec_register` | `src` | caller-supplied 6-word table copied into BTM_SEC_APP |
| `bt.rs` | `btm_sec_add_rmt_name_notify_callback` | `slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_sec_delete_rmt_name_notify_callback` | `slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_inq_db_read` | `bd_addr` | BD_ADDR bytes, logged and compared |
| `bt.rs` | `btm_pm_register` | `slot` | 8-byte service slot in static table BTM_SERVICE_SLOTS, layout not named |
| `bt.rs` | `btm_pm_register` | `out` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_find_lcid_mcb` | `slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfcomm_connect_ind` | `slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_find_attribute_in_rec` | `list` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `find_uuid_in_seq` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_delete_record` | `dst` | structure SdpRecord: offset computed at run time or passed on as an address |
| `bt.rs` | `sdp_delete_record` | `src` | structure SdpRecord: offset computed at run time or passed on as an address |
| `bt.rs` | `sdpu_sort_attr_list` | `pair` | u16 pair inside an unnamed array at +0x4E/+0x50 |
| `bt.rs` | `ios_open` | `end` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `tpl_get` | `ring` | ring header with count and base; no named struct fits |
| `bt.rs` | `db_init_comm` | `out_object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_read_rssi_complete` | `event` | HCI event payload bytes (status, handle, rssi) |
| `bt.rs` | `btm_read_link_quality_complete` | `event` | HCI event payload bytes |
| `bt.rs` | `btm_pm_sm_alloc` | `record` | SCO_POOL entry with state at +0x20 (named SCO but used for pm state machine); unsure |
| `bt.rs` | `btu_hcif_connection_comp_evt` | `base` | HCI event payload bytes |
| `bt.rs` | `btu_hcif_connection_request_evt` | `base` | HCI event payload bytes |
| `bt.rs` | `btu_hcif_qos_setup_comp_evt` | `base` | HCI event payload bytes |
| `bt.rs` | `btu_hcif_esco_connection_comp_evt` | `base` | HCI event payload bytes |
| `bt.rs` | `btu_hcif_command_complete_evt` | `base` | HCI command-complete event bytes |
| `bt.rs` | `btu_hcif_command_status_evt` | `base` | HCI command-status event bytes |
| `bt.rs` | `btu_hcif_hdl_command_status` | `payload` | command parameter bytes passed as pointer |
| `bt.rs` | `btu_hcif_link_key_notification_evt` | `base` | HCI event payload bytes |
| `bt.rs` | `btsnd_hcic_link_key_neg_reply` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_link_key_neg_reply` | `bd_addr` | BD_ADDR byte array |
| `bt.rs` | `l2cap_link_chk_pkt_end` | `payload` | payload bytes at packet+offset (length bytes read) |
| `bt.rs` | `l2c_link_segments_xmitted` | `payload` | payload bytes (handle read at +8, +9) |
| `bt.rs` | `rfc_send_test` | `dst` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_send_test` | `src` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_send_test` | `cursor` | byte cursor for control and length bytes |
| `bt.rs` | `sdpu_build_attrib_seq` | `out` | output byte stream |
| `bt.rs` | `sdpu_build_attrib_seq` | `cursor` | output byte cursor |
| `bt.rs` | `sdpu_build_attrib_seq` | `ids` | u16 attribute id array |
| `bt.rs` | `sdpu_build_attrib_entry` | `out` | output byte stream |
| `bt.rs` | `sdpu_build_attrib_entry` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdpu_build_attrib_entry` | `value` | value bytes pointer |
| `bt.rs` | `sdpu_build_n_send_error` | `message` | NUL-terminated message bytes |
| `bt.rs` | `sdpu_extract_uid_seq` | `entries` | output array of 0x12-byte entries |
| `bt.rs` | `sdpu_extract_uid_seq` | `input` | SDP data-element byte stream |
| `bt.rs` | `sdpu_extract_uid_seq` | `cursor` | byte cursor in SDP stream |
| `bt.rs` | `sdpu_extract_uid_seq` | `value` | value bytes pointer |
| `bt.rs` | `sdpu_extract_attr_seq` | `entries` | output array of attribute id pairs |
| `bt.rs` | `sdpu_extract_attr_seq` | `input` | SDP data-element byte stream |
| `bt.rs` | `sdpu_extract_attr_seq` | `cursor` | byte cursor in SDP stream |
| `bt.rs` | `sdpu_extract_attr_seq` | `value` | value bytes pointer |
| `bt.rs` | `sdpu_get_len_from_type` | `value_out` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdpu_get_len_from_type` | `cursor` | byte cursor |
| `bt.rs` | `sdpu_is_base_uuid` | `uuid` | UUID bytes compared to base UUID |
| `bt.rs` | `sdpu_compare_uuid_arrays` | `a` | UUID byte array |
| `bt.rs` | `sdpu_compare_uuid_arrays` | `b` | UUID byte array |
| `bt.rs` | `ipc_reply_handler` | `entry` | 8-byte (pointer, length) array entry |
| `bt.rs` | `ios_open_async` | `end` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `ios_ioctlv_80225770` | `entry` | 8-byte (pointer, length) iovec entry array |
| `bt.rs` | `isfs_func_cb` | `destination` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_func_cb` | `source` | byte data inside completion block read at fixed offsets |
| `bt.rs` | `isfs_func_cb` | `out0` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_func_cb` | `out1` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_func_cb` | `out2` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_func_cb` | `out3` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_func_cb` | `out4` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_func_cb` | `out5` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_read_rssi` | `base` | BD_ADDR bytes logged |
| `bt.rs` | `btm_read_link_quality` | `base` | BD_ADDR bytes logged |
| `bt.rs` | `btm_sec_add_device` | `name` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_sec_add_device` | `values` | two-word value array read from caller |
| `bt.rs` | `btm_inq_find_bdaddr` | `record` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_initiate_rem_name` | `params` | caller parameter block (clock offset, page mode bytes) read at fixed offsets |
| `bt.rs` | `btm_change_e_sco_link_parms` | `params` | caller parameter block with packet-type word at +2 |
| `bt.rs` | `btm_cback` | `value` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `gap_find_addr_name_cb` | `block` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `gap_find_addr_inq_cb` | `block` | HCI inquiry event bytes (status, field at +1) |
| `bt.rs` | `hidh_l2cif_data_ind` | `base` | structure BtHdr: offset computed at run time or passed on as an address |
| `bt.rs` | `l2_ca_register` | `table` | caller-supplied callback table copied into the PSM slot |
| `bt.rs` | `l2cu_send_peer_connect_req` | `remote` | remote 16-bit field read at +2; no named struct fits |
| `bt.rs` | `l2cu_send_peer_echo_req` | `data` | echo payload bytes |
| `bt.rs` | `l2cu_send_peer_echo_rsp` | `data` | echo payload bytes |
| `bt.rs` | `l2cu_create_conn_after_switch` | `features` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `port_rfc_closed` | `dlc` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `port_release_port` | `dlc` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_append` | `tail` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_insert` | `tail` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_insert` | `anchor` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_insert` | `node` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_insert` | `previous` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_insert` | `head` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_remove` | `previous` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_list_remove` | `next` | structure Nw4rNode: offset computed at run time or passed on as an address |
| `bt.rs` | `dbexi_read_reg` | `out` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `dbexi_write_reg` | `src` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `dbexi_read_ram` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `dbexi_write_ram` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_detail_res_font_base_find_glyph_index` | `table` | font resource table (format at +4, base at +0); no named struct fits |
| `bt.rs` | `nw4r_ut_detail_res_font_base_find_glyph_index` | `candidate` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_detail_res_font_base_find_glyph_index` | `probe` | pointer into font table entries (binary search) |
| `bt.rs` | `nw4r_ut_detail_res_font_base_get_glyph_from_index` | `model` | font model resource; no named struct fits |
| `bt.rs` | `nw4r_ut_detail_res_font_base_get_glyph_from_index` | `image` | font image resource (sheet pointer at +8) |
| `bt.rs` | `nw4r_ut_detail_res_font_base_get_glyph_from_index` | `sheet` | font sheet descriptor (width, height, base at +0x14) |
| `bt.rs` | `nw4r_ut_detail_res_font_base_get_glyph_from_index` | `cell` | caller glyph output buffer |
| `bt.rs` | `nw4r_ut_detail_res_font_base_get_glyph_from_index` | `source` | font width-data bytes |
| `bt.rs` | `nw4r_ut_detail_res_font_base_get_glyph_from_index` | `node` | font width-table node (low/high range, next at +4) |
| `bt.rs` | `isfs_read_dir` | `count` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_read_dir` | `aligned` | pointer to aligned data area inside the IPC block |
| `bt.rs` | `isfs_read_dir_async` | `count` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_read_dir_async` | `aligned` | pointer to aligned data area inside the IPC block |
| `bt.rs` | `isfs_get_attr` | `out_word` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_get_attr` | `tail` | aligned data area inside the IPC block |
| `bt.rs` | `isfs_get_attr` | `out_half` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_get_attr` | `out_49` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_get_attr` | `out_46` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_get_attr` | `out_47` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_get_attr` | `out_48` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_get_usage` | `out0` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `isfs_get_usage` | `aligned` | aligned data area inside the IPC block |
| `bt.rs` | `isfs_get_usage` | `out1` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `clear_owner` | `owner` | owner pointer with state word 3 and callback slot at +4; no named struct fits |
| `bt.rs` | `btm_sec_link_key_notification` | `bd_addr` | BD_ADDR bytes logged and matched |
| `bt.rs` | `btm_sec_link_key_request` | `bd_addr` | 6-byte BD_ADDR read by byte index |
| `bt.rs` | `btm_sec_pin_code_request` | `bd_addr` | 6-byte BD_ADDR read by byte index |
| `bt.rs` | `btm_sec_update_clock_offset` | `inquiry` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btsnd_hcic_per_inq_mode` | `lap` | 3-byte LAP array read by offset |
| `bt.rs` | `btsnd_hcic_create_conn` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_create_conn` | `bd_addr` | 6-byte BD_ADDR read in reverse order |
| `bt.rs` | `btsnd_hcic_link_key_req_reply` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_link_key_req_reply` | `bd_addr` | 6-byte BD_ADDR read in reverse order |
| `bt.rs` | `btsnd_hcic_link_key_req_reply` | `link_key` | 16-byte link key read in reverse order |
| `bt.rs` | `btsnd_hcic_pin_code_req_reply` | `packet` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_pin_code_req_reply` | `bd_addr` | 6-byte BD_ADDR read in reverse order |
| `bt.rs` | `btsnd_hcic_pin_code_req_reply` | `pin` | PIN code bytes copied by length |
| `bt.rs` | `btsnd_hcic_accept_esco_conn` | `buf` | structure HciCmd: offset computed at run time or passed on as an address |
| `bt.rs` | `btsnd_hcic_accept_esco_conn` | `bd_addr` | 6-byte BD_ADDR read in reverse order |
| `bt.rs` | `btsnd_hcic_write_stored_key` | `out` | byte cursor into the command parameter area |
| `bt.rs` | `btsnd_hcic_write_stored_key` | `address` | 6-byte BD_ADDR read in reverse order |
| `bt.rs` | `btsnd_hcic_write_stored_key` | `key` | 16-byte link key read in reverse order |
| `bt.rs` | `port_par_neg_ind` | `chan` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `port_dlc_establish_ind` | `chan` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `port_control_ind` | `frame` | 5-byte modem-status descriptor buffer |
| `bt.rs` | `port_data_ind` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_port_closed` | `chan` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `rfc_process_rpn` | `port` | structure Port: offset computed at run time or passed on as an address |
| `bt.rs` | `sdp_init_discovery_db` | `uuid_list` | caller UUID array, 0x14-byte entries read by offset |
| `bt.rs` | `sdp_init_discovery_db` | `attr_list` | caller u16 attribute-ID array read by offset |
| `bt.rs` | `sdp_set_local_di_record` | `out_handle` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_db_service_search` | `search` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_db_service_search` | `wanted_entry` | caller search-UUID list entries read by offset |
| `bt.rs` | `sdp_add_attribute` | `candidate` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_add_attribute` | `value` | caller value bytes copied by length |
| `bt.rs` | `read_f64` | `addr` | memory address read as a double |
| `bt.rs` | `blend_byte` | `base` | generic byte-offset helper; no struct layout in its body |
| `bt.rs` | `nw4r_ut_res_font_rebuild` | `header` | binary font resource header (RFNU/RFNT) |
| `bt.rs` | `nw4r_ut_res_font_rebuild` | `node` | chunk node inside a binary font resource blob |
| `bt.rs` | `nw4r_ut_res_font_set_resource` | `header` | binary font resource header |
| `bt.rs` | `nw4r_ut_res_font_set_resource` | `node` | chunk node inside a binary font resource blob |
| `bt.rs` | `nw4r_ut_res_font_set_resource` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_construct` | `object` | structure CharWriter: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_char_writer_construct` | `source` | 4-byte colour array |
| `bt.rs` | `nw4r_ut_char_writer_get_font_width` | `read_u32(inner)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_char_writer_get_font_width` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_get_font_height` | `read_u32(inner)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_char_writer_get_font_height` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_get_font_ascent` | `read_u32(inner)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_char_writer_get_font_ascent` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_get_font_descent` | `read_u32(inner)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_char_writer_get_font_descent` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_update_vertex_color` | `source` | 4-byte colour array |
| `bt.rs` | `nw4r_ut_char_writer_setup_gx_with_color_mapping` | `first` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_setup_gx_with_color_mapping` | `second` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_get_line_height` | `read_u32(inner)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_text_writer_base_char_get_line_height` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_string_width` | `base` | float rect buffer (4 floats) used as output |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_string_width` | `object` | structure CharWriter: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_string_width` | `source` | structure CharWriter: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_font_get_char_strm_reader` | `source` | source words read at +4/+8/+0x0C; no class evident |
| `bt.rs` | `write_uartn` | `at` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `write_uartn` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `wenc_get_encode_data` | `state` | ADPCM encoder state block (6 words) |
| `bt.rs` | `wenc_get_encode_data` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `wenc_get_encode_data` | `at` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `tpl_bind` | `header` | texture resource header |
| `bt.rs` | `tpl_bind` | `entry` | 8-byte table entry of pointers |
| `bt.rs` | `tpl_bind` | `at` | resource object; flag +0x23 and pointer +8, class not named |
| `bt.rs` | `nw4r_ut_dvd_file_stream_construct_80229ff0` | `source` | DVD file info copied as 15 words; class not named |
| `bt.rs` | `nw4r_ut_nand_file_stream_open_8022ac40` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_nand_file_stream_open_8022ac40` | `source` | NAND file info copied by offset |
| `bt.rs` | `nw4r_ut_rom_font_load` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sco_range_copy` | `dst` | u16 SCO range array |
| `bt.rs` | `sco_range_copy` | `src` | u16 SCO range array |
| `bt.rs` | `bta_hh_tod_spt` | `table` | static packet-type table pointer; count and entries read by offset |
| `bt.rs` | `bta_hh_tod_spt` | `entries` | static table of byte pairs read by offset |
| `bt.rs` | `bta_hh_tod_spt` | `packet` | HID packet byte written at +0x15 only; no struct named |
| `bt.rs` | `btm_qos_setup_complete` | `setup` | caller QoS setup block read at fixed offsets |
| `bt.rs` | `btm_start_inquiry` | `request` | caller inquiry request bytes (mode, id, limit, filter, address) |
| `bt.rs` | `btm_read_remote_device_name` | `bd_addr` | 6-byte BD_ADDR compared bytewise |
| `bt.rs` | `btm_set_inq_event_filter` | `addr` | caller 6-byte filter address read by offset |
| `bt.rs` | `btm_event_filter_complete` | `status` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_read_power_mode` | `state` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_esco_conn_rsp` | `slot` | structure BtmSco: offset computed at run time or passed on as an address |
| `bt.rs` | `btm_esco_conn_rsp` | `params` | caller bandwidth words read by offset |
| `bt.rs` | `btm_sco_conn_req` | `bd_addr` | 6-byte BD_ADDR copied by offset |
| `bt.rs` | `btm_sco_conn_req` | `token` | 3-byte token read by offset |
| `bt.rs` | `btm_sco_connected` | `slot` | structure BtmSco: offset computed at run time or passed on as an address |
| `bt.rs` | `btm_sco_connected` | `params` | caller parameter words read by offset |
| `bt.rs` | `btm_esco_proc_conn_chg` | `slot` | structure BtmSco: offset computed at run time or passed on as an address |
| `bt.rs` | `btm_pin_code_reply` | `params` | caller 8-byte parameter block read by offset |
| `bt.rs` | `btm_device_authorized` | `bd_addr` | 6-byte BD_ADDR compared bytewise |
| `bt.rs` | `btm_device_authorized` | `callback` | caller 8-byte callback payload copied to device record |
| `bt.rs` | `l2_ca_connect_req` | `addr` | 6-byte BD_ADDR read by byte index |
| `bt.rs` | `l2_ca_connect_rsp` | `bd_addr` | 6-byte BD_ADDR read by byte index |
| `bt.rs` | `l2c_link_process_num_completed_pkts` | `credits` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `l2c_link_process_num_completed_pkts` | `cursor` | HCI completed-packets event bytes read by offset |
| `bt.rs` | `l2cap_link_chk_pkt_start` | `header` | ACL/L2CAP header bytes read at offsets inside the packet |
| `bt.rs` | `l2cap_link_chk_pkt_start` | `held_header` | header bytes inside the held packet payload |
| `bt.rs` | `l2c_rcv_acl_data` | `header` | ACL/L2CAP header bytes read at offsets inside the packet |
| `bt.rs` | `l2cu_send_peer_config_rej` | `src` | caller config-option bytes read by kind and size |
| `bt.rs` | `rfc_parse_data` | `start` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_parse_data` | `cursor` | local byte cursor over the frame bytes |
| `bt.rs` | `rfc_parse_data` | `next` | local byte cursor over the frame bytes |
| `bt.rs` | `sdp_copy_blob` | `out` | caller output byte buffer written at an offset |
| `bt.rs` | `sdp_copy_blob` | `src` | attribute value bytes read by index |
| `bt.rs` | `sdp_get_local_di_record` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_get_local_di_record` | `src` | attribute value bytes read at offsets |
| `bt.rs` | `sdp_read_be16` | `addr` | big-endian byte address read |
| `bt.rs` | `sdp_read_be32` | `addr` | big-endian byte address read |
| `bt.rs` | `sdp_copy_bytes` | `dst` | caller byte buffer copied by index |
| `bt.rs` | `sdp_copy_bytes` | `src` | caller byte buffer copied by index |
| `bt.rs` | `sdp_store_integer` | `payload` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `sdp_delete_attribute` | `field` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `add_attr` | `value` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `add_attr` | `payload` | SDP PDU payload bytes read by offset |
| `bt.rs` | `add_attr` | `at` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `add_attr` | `record` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `add_attr` | `link` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_search` | `record` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_search` | `cursor` | byte cursor into the request PDU returned by sdpu_extract_uid_seq |
| `bt.rs` | `process_service_search` | `at` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_search` | `out` | byte cursor writing into the response packet |
| `bt.rs` | `process_service_attr_req` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_attr_req` | `at` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_attr_req` | `out` | byte cursor writing into the response packet |
| `bt.rs` | `nw4r_ut_tag_processor_base_char_process` | `context` | tag-processor context with an object pointer and offset; no class named |
| `bt.rs` | `nw4r_ut_tag_processor_base_wchar_t_process` | `context` | tag-processor context with an object pointer and offset; no class named |
| `bt.rs` | `fn_802296d0` | `context` | tag-processor context with an object pointer and offset; no class named |
| `bt.rs` | `fn_80229b80` | `context` | tag-processor context with an object pointer and offset; no class named |
| `bt.rs` | `nw4r_ut_tag_processor_base_wchar_t_calc_rect` | `context` | tag-processor context with an object pointer and offset; no class named |
| `bt.rs` | `nw4r_ut_tag_processor_base_wchar_t_calc_rect` | `out` | float rect output buffer (4 floats) |
| `bt.rs` | `nw4r_ut_char_writer_setup_gx` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_setup_gx` | `table` | vtable of the inner font object read at offsets |
| `bt.rs` | `nw4r_ut_char_writer_set_font_size_8022d2f0` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_set_font_size_8022d2f0` | `table` | vtable of the inner font object read at offsets |
| `bt.rs` | `nw4r_ut_char_writer_set_font_size_8022d3c0` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_set_font_size_8022d3c0` | `table` | vtable of the inner font object read at offsets |
| `bt.rs` | `nw4r_ut_char_writer_print` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_char_writer_print` | `table` | vtable of the inner font object read at offsets |
| `bt.rs` | `copy_bd_addr` | `dst` | 6-byte BD_ADDR copied in reverse |
| `bt.rs` | `copy_bd_addr` | `src` | 6-byte BD_ADDR copied in reverse |
| `bt.rs` | `bta_hh_add_device_to_list` | `descriptor` | caller descriptor: length u16 at +0 and data pointer at +4 |
| `bt.rs` | `btm_set_discoverability` | `features` | 3-byte class-of-device bytes read by offset |
| `bt.rs` | `btm_process_inq_results` | `src` | HCI inquiry-results buffer: count byte then fixed records |
| `bt.rs` | `btm_process_inq_results` | `cursor` | byte cursor into the inquiry-results buffer |
| `bt.rs` | `btm_set_power_mode` | `features` | local-features byte array read by bit index |
| `bt.rs` | `btm_set_power_mode` | `range` | structure PmModeRange: offset computed at run time or passed on as an address |
| `bt.rs` | `btm_sec_bond` | `bd_addr` | 6-byte BD_ADDR read by byte index |
| `bt.rs` | `btm_sec_bond` | `key_block` | caller key block read as two words |
| `bt.rs` | `btm_sec_bond` | `features` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `btm_sec_execute_procedure` | `record` | structure BtmDevRec: offset computed at run time or passed on as an address |
| `bt.rs` | `event_u8` | `payload` | HCI event payload bytes read by offset |
| `bt.rs` | `event_le16` | `payload` | HCI event payload bytes read by offset |
| `bt.rs` | `btu_hcif_process_event` | `header` | HCI event header bytes read at +8/+9 inside the packet |
| `bt.rs` | `hidh_search_callback` | `list` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `hid_host_add_dev` | `base` | structure HhDevCb: offset computed at run time or passed on as an address |
| `bt.rs` | `hid_host_add_dev` | `slot_out` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `hidh_conn_snd_data` | `cursor` | byte cursor into the packet payload |
| `bt.rs` | `hidh_conn_snd_data` | `payload` | byte cursor for report payload bytes |
| `bt.rs` | `port_port_neg_ind` | `frame` | 9-byte RPN parameter buffer copied by index |
| `bt.rs` | `port_port_neg_ind` | `chan` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `port_port_neg_ind` | `port` | structure Port: offset computed at run time or passed on as an address |
| `bt.rs` | `rfcomm_buf_data_ind` | `slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfcomm_buf_data_ind` | `mcb` | structure RfcMcb: offset computed at run time or passed on as an address |
| `bt.rs` | `rfc_mx_sm_execute` | `frame` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `rfc_process_mx_message` | `start` | byte cursor inside the packet header |
| `bt.rs` | `rfc_process_mx_message` | `data` | first eight payload bytes read by index |
| `bt.rs` | `process_service_search_attr_req` | `attribute` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_search_attr_req` | `record_header` | three-byte record header read by offset |
| `bt.rs` | `process_service_search_attr_req` | `at` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `process_service_search_attr_req` | `out` | byte cursor writing into the response packet |
| `bt.rs` | `nw4r_ut_char_writer_print_glyph` | `descriptor` | glyph descriptor: texture pointer +0, cell size +5/+7, UV origin +0x10/+0x12; no class named |
| `bt.rs` | `nw4r_ut_char_writer_print_glyph` | `object` | structure CharWriter: offset computed at run time or passed on as an address |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `out` | float rect output buffer |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `read_u32(inner)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `read_u32(font)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `font` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `trial_ptr` | float pair buffer (trial position) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_line_rect_impl` | `rect_ptr` | float rect buffer (4 floats) |
| `bt.rs` | `copy_text_state` | `dst` | u32 word array copied by index |
| `bt.rs` | `copy_text_state` | `src` | u32 word array copied by index |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_string_rect_impl` | `out` | float rect output buffer |
| `bt.rs` | `nw4r_ut_text_writer_base_char_calc_string_rect_impl` | `base` | float rect buffer (4 floats) |
| `bt.rs` | `l2c_csm_execute` | `payload` | L2CAP event payload bytes read by offset |
| `bt.rs` | `le16` | `base` | byte base read by helper offset; generic little-endian reader |
| `bt.rs` | `le16` | `cur` | byte cursor over the L2CAP signalling command bytes |
| `bt.rs` | `le16` | `conn` | structure L2cLcb: offset computed at run time or passed on as an address |
| `bt.rs` | `le16` | `ccb` | structure L2cCcb: offset computed at run time or passed on as an address |
| `bt.rs` | `le16` | `s` | mixed scratch block: connect-result fields and option fields; no single struct |
| `bt.rs` | `le16` | `opt` | option cursor over the L2CAP configuration option bytes |
| `bt.rs` | `le16` | `body` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_print_impl` | `read_u32(font)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_text_writer_base_char_print_impl` | `font` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `nw4r_ut_text_writer_base_char_print_impl` | `rect_ptr` | float rect pointer |
| `bt.rs` | `nw4r_ut_text_writer_base_char_print_impl` | `read_u32(inner)` | through a pointer loaded from a global |
| `bt.rs` | `nw4r_ut_text_writer_base_char_print_impl` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `exi2_imm` | `src` | caller byte buffer read and written by index |
| `bt.rs` | `exi2_imm` | `dst` | caller byte buffer read and written by index |
| `bt.rs` | `d283_vcall1` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `fn_8022b6d0` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b740` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b750` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b760` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b770` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b780` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b790` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b7c0` | `inner` | binary font resource block; u16 metrics read at fixed offsets |
| `bt.rs` | `fn_8022b7f0` | `source` | three-byte colour source read by offset |
| `bt.rs` | `fn_8022b8a0` | `inner` | binary font resource block; u16 metric at +0x0E |
| `bt.rs` | `fn_8022b990` | `out` | caller glyph-info output block; fields written at fixed offsets, no struct named |
| `bt.rs` | `fn_8022b990` | `inner` | binary font resource block; u16 fields read at +0x12/+0x1E/+0x20 |
| `bt.rs` | `b289_vcall1` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `b289_select` | `model` | font model block (B289 model, fields at +1..+0x16); no class named |
| `bt.rs` | `b289_select` | `node` | range-list node read by low/high u16 and next pointer |
| `bt.rs` | `b289_cell_source` | `model` | font model block read at its cell-list offset |
| `bt.rs` | `b289_cell_source` | `node` | cell-list node read by low/high u16 and next pointer |
| `bt.rs` | `fn_8022bc30` | `model` | font model block; byte at +0x15 |
| `bt.rs` | `fn_8022bc40` | `model` | font model block; byte at +0x14 |
| `bt.rs` | `fn_8022bc50` | `model` | font model block; byte at +0x16 |
| `bt.rs` | `fn_8022bc60` | `model` | font model block; bytes at +0x14 and +0x16 |
| `bt.rs` | `fn_8022bc80` | `model` | font model block; sheet pointer at +0x08 |
| `bt.rs` | `fn_8022bc80` | `sheet` | sheet block read at fixed offsets |
| `bt.rs` | `fn_8022bca0` | `model` | font model block; sheet pointer at +0x08 |
| `bt.rs` | `fn_8022bca0` | `sheet` | sheet block read at offset +1 |
| `bt.rs` | `fn_8022bcb0` | `model` | font model block; sheet pointer at +0x08 |
| `bt.rs` | `fn_8022bcb0` | `sheet` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `bt.rs` | `fn_8022bcc0` | `model` | font model block; sheet pointer at +0x08 |
| `bt.rs` | `fn_8022bcc0` | `sheet` | sheet block read at offset +3 |
| `bt.rs` | `fn_8022bce0` | `model` | font model block; sheet pointer at +0x08 |
| `bt.rs` | `fn_8022bce0` | `sheet` | sheet block read at offset +0x0A |
| `bt.rs` | `fn_8022bcf0` | `model` | font model block; byte at +1 |
| `bt.rs` | `fn_8022bd00` | `model` | font model block; u16 at +4 and byte at +6 |
| `bt.rs` | `fn_8022bd20` | `model` | font model block; bytes written at +4..+6 |
| `bt.rs` | `fn_8022bd20` | `source` | three-byte source read by offset |
| `bt.rs` | `fn_8022be00` | `model` | font model block; byte at +1 |
| `bt.rs` | `fn_8022be60` | `model` | font model block; B289_CURRENT u16 at +2 |
| `bt.rs` | `fn_8022be60` | `source` | cell source bytes read by offset |
| `bt.rs` | `fn_8022bf80` | `model` | font model block; B289_CURRENT u16 at +2 |
| `bt.rs` | `fn_8022c110` | `model` | font model block; byte at +7 |
| `cpp.rs` | `s_f_state_virtual_id_super_id` | `first` | polymorphic object; +0x30 link, no class name known |
| `cpp.rs` | `s_f_state_virtual_id_super_id` | `node` | polymorphic node with vtable at +0; class unknown |
| `cpp.rs` | `s_f_state_id_is_same_name` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `s_lib_calc_timer` | `counter` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `strlen` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `block_link` | `bin` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `block_link` | `read_u32(bin)` | through a pointer loaded from a global |
| `cpp.rs` | `free` | `next_arena` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `flush_buffer` | `out_count` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `ftell` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `memchr` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `memrchr` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `memcmp` | `a` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `memcmp` | `b` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_aligned` | `destination` | byte/word copy destination |
| `cpp.rs` | `copy_longs_aligned` | `source` | byte/word copy source |
| `cpp.rs` | `copy_longs_rev_aligned` | `destination` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_rev_aligned` | `source` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_unaligned` | `destination` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_unaligned` | `source` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_unaligned` | `base` | word-aligned source buffer |
| `cpp.rs` | `copy_longs_rev_unaligned` | `destination` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_rev_unaligned` | `source` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_rev_unaligned` | `x` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `copy_longs_rev_unaligned` | `base` | word-aligned source buffer |
| `cpp.rs` | `egg_screen_construct` | `param_1` | structure EGGScreen: offset computed at run time or passed on as an address |
| `cpp.rs` | `egg_screen_get_global_pos` | `param_2` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_get_global_pos` | `param_3` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_convert_to_efb` | `param_4` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_convert_to_efb` | `param_5` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_state_efb_release_efb` | `entry` | static 12-byte table entry at 0x80424820 |
| `cpp.rs` | `egg_state_efb_push_work_buffer` | `mode` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_state_gx_get_scissor_safe_param` | `src` | float array {x,y,w,h} |
| `cpp.rs` | `egg_state_gx_get_scissor_safe_param` | `out` | u32 array {x,y,w,h} output |
| `cpp.rs` | `egg_texture_buffer_construct` | `param_1` | structure EGGTextureBuffer: offset computed at run time or passed on as an address |
| `cpp.rs` | `egg_texture_buffer_free` | `total` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_texture_buffer_initialize` | `bank` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_texture_buffer_initialize` | `node` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `set_display_state_bit` | `cell` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_ex_effect_reset` | `target` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `va_arg` | `index_slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `va_arg` | `result` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `sub_block_merge_next` | `bin` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `deallocate_from_fixed_pools` | `node` | chunk control node; class unknown |
| `cpp.rs` | `deallocate_from_fixed_pools` | `tail_slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `deallocate_from_fixed_pools` | `head_slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `deallocate_from_fixed_pools` | `tail` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `deallocate_from_fixed_pools` | `read_u32(node)` | through a pointer loaded from a global |
| `cpp.rs` | `deallocate_from_fixed_pools` | `read_u32(node + 4)` | through a pointer loaded from a global |
| `cpp.rs` | `deallocate_from_fixed_pools` | `next` | chunk control node read from ring |
| `cpp.rs` | `deallocate_from_fixed_pools` | `pointer` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `deallocate_from_fixed_pools` | `pool` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `deallocate_from_fixed_pools` | `next_page` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `timesdec` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `str2dec` | `text` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `str2dec` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `two_exp` | `result` | char buffer receiving decimal digits |
| `cpp.rs` | `mbtowc_noconv_802ded94` | `input` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `mbtowc_noconv_802ded94` | `out` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `wctomb_noconv` | `out` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `mbstowcs_802dedfc` | `source` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `mbstowcs_802dedfc` | `destination` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `mbstowcs_802dedfc` | `locale` | locale record; converter at +0x20; no name |
| `cpp.rs` | `wcstombs_802deebc` | `source` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `wcstombs_802deebc` | `locale` | locale record; converter at +0x24; no name |
| `cpp.rs` | `long2str_802dfa74` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `longlong2str_802dfcb4` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_effect_manager_construct` | `pointers` | array of pointers allocated per width |
| `cpp.rs` | `egg_effect_manager_construct` | `manager` | singleton from 0x80286630; no class name |
| `cpp.rs` | `egg_effect_resource_construct` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_ex_emitter_set_emitter_size` | `source` | three u32 words copied from a caller buffer |
| `cpp.rs` | `egg_ex_effect_param_construct` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_ex_effect_param_set_color` | `source` | 4-byte colour buffer |
| `cpp.rs` | `ull2dec` | `low` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `ull2dec` | `high` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `mbtowc` | `locale` | locale record; converter at +0x20 |
| `cpp.rs` | `parse_format_802df4b8` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `parse_format_802df4b8` | `value` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `parse_format_802df4b8` | `scan` | format string bytes |
| `cpp.rs` | `is_decimal_digit` | `locale` | locale record; class table at +8 |
| `cpp.rs` | `is_decimal_digit` | `classes` | u16 class table |
| `cpp.rs` | `egg_ex_effect_param_set_vel_spec_dir` | `source` | three f32 vector |
| `cpp.rs` | `egg_ex_effect_param_set_vel_spec_dir_add` | `source` | three f32 vector |
| `cpp.rs` | `egg_ex_effect_param_set_register_color` | `first` | byte colour source |
| `cpp.rs` | `egg_ex_effect_param_set_register_color` | `second` | byte colour source |
| `cpp.rs` | `egg_ex_effect_param_reset` | `object` | structure EGGExEffectParam: offset computed at run time or passed on as an address |
| `cpp.rs` | `num2dec` | `digits` | digit bytes inside the decimal record |
| `cpp.rs` | `num2dec` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `num2dec` | `offset` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_effect_reset` | `child` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_effect_creator_destruct` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_effect_manager_create_memory_manager` | `request` | allocator handle plus four counts; no name |
| `cpp.rs` | `egg_effect_manager_create_memory_manager` | `pool` | list pool with vtable 0x80350890; no class name |
| `cpp.rs` | `egg_effect_manager_create_memory_manager` | `payload` | 32-byte aligned element payload |
| `cpp.rs` | `egg_effect_manager_create_memory_manager` | `platform_manager` | singleton from 0x80286630; no class name |
| `cpp.rs` | `egg_effect_manager_draw` | `table` | array of entry pointers |
| `cpp.rs` | `egg_effect_manager_draw` | `entry` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_effect_manager_change_texture` | `entry` | registry list node |
| `cpp.rs` | `egg_effect_manager_change_texture` | `target` | texture target written at +4/+6/+0xC/+0x1C; no name |
| `cpp.rs` | `egg_effect_manager_change_texture` | `descriptor` | byte/u16 descriptor read |
| `cpp.rs` | `egg_effect_manager_create_effect` | `table` | array of entry pointers |
| `cpp.rs` | `egg_effect_manager_create_effect` | `entry` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `memory_manager_garbage_collection` | `node` | list node with count at +0xC and owner at +0x20 |
| `cpp.rs` | `memory_manager_garbage_collection` | `child` | child record linked by stride; no name |
| `cpp.rs` | `build_element_list` | `owner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `build_element_list` | `vtable_ptr` | vtable of the owner; no class name |
| `cpp.rs` | `build_element_list` | `list` | list header with vtable at +0x20; no name |
| `cpp.rs` | `build_element_list` | `element` | array element with index at +8 |
| `cpp.rs` | `read_f64_be` | `addr` | absolute address of big-endian double |
| `cpp.rs` | `egg_sound_heap_mgr_create_sound_heap` | `provider` | provider object; vtable slot 0x0C; no name |
| `cpp.rs` | `egg_simple_audio_mgr_destruct` | `inner` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_simple_audio_mgr_initialize` | `desc` | init parameter record; no class name |
| `cpp.rs` | `egg_audio_rmt_speaker_mgr_disconnect_all_by_force` | `ctx` | audio context returned by 0x80270AD0; no name |
| `cpp.rs` | `egg_audio_utility_hbm_enter` | `main` | AX gate object; no class name |
| `cpp.rs` | `egg_audio_utility_hbm_enter` | `list` | voice list; count at +0x3C |
| `cpp.rs` | `egg_audio_utility_hbm_enter` | `second` | AX gate object with count at +0xFC; no name |
| `cpp.rs` | `egg_audio_utility_hbm_exit` | `main` | AX gate object; no class name |
| `cpp.rs` | `egg_audio_utility_hbm_exit` | `list` | voice list; count at +0x3C |
| `cpp.rs` | `egg_audio_utility_hbm_exit` | `second` | AX gate object with count at +0xFC; no name |
| `cpp.rs` | `egg_msg_res_analyze_tag` | `src` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_msg_res_analyze_tag` | `out_type` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_msg_res_analyze_tag` | `out_size` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_msg_res_analyze_tag` | `out_payload` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_msg_res_get_msg_id` | `table` | u32 array at object+0x10 |
| `cpp.rs` | `egg_effect_construct` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_construct_0e50` | `source` | structure EGGScreen: offset computed at run time or passed on as an address |
| `cpp.rs` | `egg_screen_construct_0e50` | `this` | structure EGGScreen: offset computed at run time or passed on as an address |
| `cpp.rs` | `egg_screen_copy_from_another` | `this` | structure EGGScreen: offset computed at run time or passed on as an address |
| `cpp.rs` | `egg_screen_copy_from_another` | `source` | structure EGGScreen: offset computed at run time or passed on as an address |
| `cpp.rs` | `egg_screen_get_canvas_scale_offset` | `out_x` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_get_canvas_scale_offset` | `out_y` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_get_canvas_scale_offset` | `out_z` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_get_canvas_scale_offset` | `out_w` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_arc_player_open_archive` | `this` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_audio_fx_destruct` | `loaded` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_audio_fx_destroy` | `record` | list record {object, next, kind}; no name |
| `cpp.rs` | `egg_audio_fx_destroy` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_audio_fx_mgr_initialize_fx` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_state_gx_frame_init` | `device` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_arc_player_for_each_sound` | `handle` | sound handle; count at +0x3C |
| `cpp.rs` | `egg_arc_player_for_each_sound` | `head` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_arc_player_for_each_sound` | `node` | ring node {next}; no name |
| `cpp.rs` | `egg_arc_player_for_each_sound` | `list` | ring list head at +4 |
| `cpp.rs` | `build_effect_slot` | `node` | four-word node; no name |
| `cpp.rs` | `build_effect_slot` | `engine` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_exception_construct` | `storage` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_exception_construct` | `device` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_exception_construct` | `name_slot` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_exception_construct` | `voice` | sound voice handle; no name |
| `cpp.rs` | `egg_exception_destruct` | `record` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_initialize` | `primary` | u16 width/height pair |
| `cpp.rs` | `egg_screen_initialize` | `secondary` | u16 width/height pair |
| `cpp.rs` | `egg_screen_initialize` | `entry` | layout table entry {u16, u16} |
| `cpp.rs` | `egg_texture_buffer_alloc_3700` | `node` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_exception_exception_callback` | `sequence` | u16 key sequence |
| `cpp.rs` | `egg_exception_exception_callback` | `view` | exception view; no class name |
| `cpp.rs` | `egg_msg_res_construct` | `this` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_msg_res_construct` | `entry` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_ex_one_emitter_create` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_ex_one_emitter_create` | `source` | object from 0x802D87C0; no class name |
| `cpp.rs` | `egg_ex_one_emitter_set_pos` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_ex_one_emitter_set_pos` | `values` | three f32 vector |
| `cpp.rs` | `egg_ex_one_emitter_update` | `object` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_ex_one_emitter_update` | `source` | object from 0x802D87C0; no class name |
| `cpp.rs` | `egg_ex_one_emitter_update` | `this` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_set_projection_gx` | `vector` | f32 quad array |
| `cpp.rs` | `egg_screen_copy_to_g3_d` | `out` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_copy_to_g3_d` | `vector` | f32 vector output |
| `cpp.rs` | `egg_screen_calc_matrix_for_draw_quad` | `target` | f32 submit block at +0xC/+0x1C/+0x2C |
| `cpp.rs` | `egg_screen_fill_buffer_gx` | `base` | local scratch frame |
| `cpp.rs` | `egg_screen_fill_buffer_gx` | `descriptor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_state_gx_initialize` | `attributes` | 4-byte attribute array |
| `cpp.rs` | `egg_state_gx_initialize` | `device` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_exp_audio_mgr_initialize` | `matrix` | record+0x24 float block; no name |
| `cpp.rs` | `egg_exp_audio_mgr_initialize` | `source` | same float block read at +4/+0x14/+0x24 |
| `cpp.rs` | `egg_effect_manager_calc_group` | `array` | pointer array at row+0x2C |
| `cpp.rs` | `egg_effect_manager_calc_group` | `entry` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_screen_get_pos_size_in_efb` | `cell` | u16 axis table entry |
| `cpp.rs` | `egg_state_efb_shift_work_space_viewport_gx` | `record` | panel record read as f32 at +8..+0x14 |
| `cpp.rs` | `egg_msg_res_get_msg_entry` | `section` | message section header; no class name |
| `cpp.rs` | `egg_msg_res_get_msg_entry` | `entries` | entry table; stride u16 at +10 |
| `cpp.rs` | `egg_msg_res_get_msg` | `entry` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `egg_state_efb_capture_efb` | `slot` | panel slot pair from table |
| `cpp.rs` | `egg_state_efb_capture_efb` | `panel` | f32 panel rectangle |
| `cpp.rs` | `egg_state_efb_capture_efb` | `handle` | handle from 0x802D3700; byte flags at +0x18 |
| `cpp.rs` | `egg_state_efb_pop_work_buffer` | `slot` | panel slot pair from table |
| `cpp.rs` | `egg_state_efb_pop_work_buffer` | `handle` | panel handle; byte fields at +0xC/+0xD |
| `cpp.rs` | `egg_post_effect_mask_dof_draw` | `sub` | sub-object at +0x28 with hook at +0x10 |
| `cpp.rs` | `egg_ex_emitter_set_vel_spec_dir_add` | `state` | sub-object with f32 at +0x5C..+0x64 |
| `cpp.rs` | `egg_ex_emitter_set_vel_spec_dir_add` | `source` | three f32 vector |
| `cpp.rs` | `egg_ex_emitter_set_vel_spec_dir_add` | `vector_ptr` | three f32 vector |
| `cpp.rs` | `double2hex_802dff64` | `read_u32(DECIMAL_POINT_SLOT)` | through a pointer loaded from a global |
| `cpp.rs` | `double2hex_802dff64` | `start` | byte cursor into output buffer |
| `cpp.rs` | `double2hex_802dff64` | `cursor` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `cpp.rs` | `save_fpr_run` | `addr` | stack save window of f64 words |
| `cpp.rs` | `load_fpr_run` | `addr` | stack restore window of f64 words |
| `cpp.rs` | `fn_802dc310` | `source` | three f32 vector |
| `cpp.rs` | `fn_802dc380` | `source` | three f32 vector |
| `cpp.rs` | `fn_802dc490` | `source` | three f32 vector |
| `link.rs` | `find_import_entry` | `entry` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `link.rs` | `apply_relocation` | `place` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `link.rs` | `undo_relocation` | `place` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `link.rs` | `add_section_base` | `module` | structure OSModuleHeader: offset computed at run time or passed on as an address |
| `link.rs` | `sub_section_base` | `module` | structure OSModuleHeader: offset computed at run time or passed on as an address |
| `link.rs` | `link` | `p` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `init.rs` | `os_get_exec_params` | `dest` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `init.rs` | `os_init` | `read_u32(sda(SLOT_BOOT_PARAMS))` | through a pointer loaded from a global |
| `init.rs` | `os_init` | `read_u32(sda(SLOT_BOOT_INFO))` | through a pointer loaded from a global |
| `init.rs` | `os_init` | `params` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `ids.rs` | `hbm_alloc_index` | `forward` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `ids.rs` | `hbm_free_index` | `forward` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
| `ids.rs` | `hbm_free_index_by_key` | `inverse` | single word, byte or halfword at the pointer itself (out-parameter, cursor, list head or vtable) |
