# Readable Rust: Bluetooth stack and runtime files

Files: `src/runtime/bt.rs`, `cpp.rs`, `link.rs`, `init.rs`, `ids.rs`. Earlier batches are also in
[`sdk.md`](sdk.md).

## Done

- Pointers to SDK structures read through views in `layouts/sdk/`: `Bte*` for the Bluetooth
  stack, `EGG*` for EGG classes, `Sdk*` for nw4r, IOS and OS records, and the C runtime records.
  Field names come from the offset constants the files already had; other fields are
  `unk_<offset>`.
- What stays raw is listed with a reason in [`sdk-bt-raw.md`](sdk-bt-raw.md): byte streams,
  addresses and other byte arrays, out-parameters, single words at a pointer, offsets chosen at run
  time, and addresses handed to callees. Fixed addresses keep their named constants.
- No call target or code pointer inside the files' address spans lacks a Rust body.
- 63 functions of `bt.rs`, 4 of `cpp.rs` and 1 of `init.rs` are still `fn_<address>`: the name
  table has no symbol for them.

## Treat with care

- Which structure a pointer is was decided by helpers from the symbol name and body, and only
  sampled. Addresses, widths and order were compared per function with the source from before (no
  differences), so a wrong choice gives a wrong view name, not a changed access. Signedness is what
  the Rust already had.

## Variable-plus-offset pass

`rawkinds.py`'s "variable + offset" accesses in these files and `src/stage`, `src/game/stage.rs`
are on views except 30 function-and-pointer pairs:

- stack locals used as records (`bc.rs` break-block records, `le16`'s scratch block in
  `process_l2cap_cmd`, the frame and rectangle buffers in `bt.rs` and `cpp.rs`);
- HCI, L2CAP and SDP packet bytes read one at a time (`btu_hcif_*`, `l2cap_link_chk_pkt_*`,
  `l2c_rcv_acl_data`, `sdp_server_handle_client_req`, `bta_hh_tod_spt`,
  `btm_return_link_keys_evt`);
- virtual-table slots (`nw4r_ut_char_writer_*`, `actor_defeat_step`);
- matrices and arrays (`egg_screen_calc_matrix_for_draw_quad`, `egg_exp_audio_mgr_initialize`,
  `actor_death_spin_submit_draws`, `sdpu_sort_attr_list`, `bg_unit_tile_probe`);
- `nw4r_ut_font_get_char_strm_reader`'s source words, which no name explains.

New view names come from the function's symbol name; only `SdkBinaryFileHeader`'s two fields are
named beyond offsets.
